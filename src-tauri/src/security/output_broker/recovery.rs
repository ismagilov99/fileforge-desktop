//! Pure, conservative crash-recovery decision planner.
//!
//! This module never touches the filesystem. The executor must first reopen the
//! selected destination through the verified directory handle and prove parent
//! identity, then inspect each leaf handle-relative and supply these observations.
//! Any mismatch or ambiguity is quarantine, never a path-based cleanup guess.

use super::journal::{JournalCleanupState, JournalOperationState, JournalSnapshot};
use super::super::secure_path::FileIdentity;

#[derive(Debug, Clone, Default)]
pub(crate) struct RecoveryObservation {
    pub parent_identity: Option<FileIdentity>,
    pub temp_identity: Option<FileIdentity>,
    pub temp_size_bytes: Option<u64>,
    pub temp_prefix_sha256: Option<[u8; 32]>,
    pub final_identity: Option<FileIdentity>,
    pub final_size_bytes: Option<u64>,
    pub final_sha256: Option<[u8; 32]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RecoveryAction {
    /// No staging or final artifact exists. The executor must acknowledge any
    /// pending cleanup as absent, then transition recovery-required to failed.
    FinalizeWithoutOutput,
    /// A matching temporary object exists. Truncate only after identity and
    /// prefix verification, then resume at this durable checkpoint.
    ResumeFromCheckpoint { truncate_to_bytes: u64 },
    /// A complete staging object needs a fresh read-back hash check before it
    /// can be promoted to the verified state.
    VerifyStagingAndContinue,
    /// The output was verified and publication intent was durable; retry a
    /// handle-relative no-replace rename using the verified temporary handle.
    RetryNoReplacePublish,
    /// The temp name is gone, but the final name identifies the exact staged file.
    AcceptRenameAndVerify,
    /// The final object is already published and matches recorded identity/size/hash.
    CompletePublishedOutput,
    /// Delete only a temporary object whose identity matches the journal and
    /// whose destination parent identity was independently verified.
    CleanupOwnedTemporary,
    /// Evidence is insufficient. Preserve all artifacts and require human recovery.
    Quarantine(&'static str),
    /// A terminal record has no remaining artifacts.
    LeaveTerminal,
}

pub(crate) fn plan_recovery(
    snapshot: &JournalSnapshot,
    observation: &RecoveryObservation,
) -> RecoveryAction {
    if observation.parent_identity != Some(snapshot.destination_identity) {
        return RecoveryAction::Quarantine("destination parent identity is missing or changed");
    }
    if snapshot.staging_cleanup_state == JournalCleanupState::Quarantined {
        return RecoveryAction::Quarantine("staging artifact was already quarantined for manual recovery");
    }

    let temp_matches = match (snapshot.temp_identity, observation.temp_identity) {
        (Some(expected), Some(actual)) => expected == actual,
        (None, None) => false,
        _ => false,
    };
    let final_matches_temp = match (snapshot.temp_identity, observation.final_identity) {
        (Some(expected), Some(actual)) => expected == actual,
        _ => false,
    };
    let final_is_recorded = snapshot.final_identity.is_some()
        && snapshot.final_identity == observation.final_identity;

    match snapshot.state {
        JournalOperationState::Planned => {
            if snapshot.temp_identity.is_none() && snapshot.final_identity.is_none()
                && observation.temp_identity.is_none() && observation.final_identity.is_none()
            {
                RecoveryAction::FinalizeWithoutOutput
            } else {
                RecoveryAction::Quarantine("an artifact identity exists before the journal recorded temp creation")
            }
        }
        JournalOperationState::TempCreated | JournalOperationState::Writing => {
            if temp_matches && observation.final_identity.is_none() {
                return checkpoint_action(snapshot, observation);
            }
            if observation.temp_identity.is_none() && observation.final_identity.is_none() {
                // The state transition to temp_created persisted a concrete staging
                // identity. Missing names after that point are not proof that no
                // output was ever created; silently finalizing would erase evidence
                // of an unexpected deletion or namespace/volume change.
                return RecoveryAction::Quarantine("journal-recorded staging object is missing from both temporary and final names");
            }
            RecoveryAction::Quarantine("temporary or final object identity is ambiguous during writing")
        }
        JournalOperationState::Flushed => {
            if temp_matches && observation.final_identity.is_none() && temp_matches_checkpoint(snapshot, observation) {
                RecoveryAction::VerifyStagingAndContinue
            } else {
                RecoveryAction::Quarantine("flushed staging object is missing, replaced, or does not match the durable checkpoint")
            }
        }
        JournalOperationState::Verified => {
            if temp_matches && observation.final_identity.is_none() && temp_matches_verified(snapshot, observation) {
                RecoveryAction::RetryNoReplacePublish
            } else {
                RecoveryAction::Quarantine("verified staging object cannot be proven safe to publish")
            }
        }
        JournalOperationState::Publishing => {
            match (temp_matches, final_matches_temp, observation.temp_identity.is_some(), observation.final_identity.is_some()) {
                (true, false, true, false) if temp_matches_verified(snapshot, observation) => RecoveryAction::RetryNoReplacePublish,
                (false, true, false, true) if final_name_matches_checkpoint(snapshot, observation) => RecoveryAction::AcceptRenameAndVerify,
                (true, false, true, true) => RecoveryAction::Quarantine("both staging and final names exist; no-clobber publication is ambiguous"),
                _ => RecoveryAction::Quarantine("publication intent exists but file identity does not prove either side of rename"),
            }
        }
        JournalOperationState::Published => {
            if final_is_recorded && final_name_matches_checkpoint(snapshot, observation) {
                RecoveryAction::CompletePublishedOutput
            } else {
                RecoveryAction::Quarantine("published file identity, length, or read-back hash no longer matches journal")
            }
        }
        JournalOperationState::Completed => {
            if final_is_recorded && final_name_matches_checkpoint(snapshot, observation) {
                RecoveryAction::LeaveTerminal
            } else {
                RecoveryAction::Quarantine("completed output is missing or no longer matches recorded identity/hash")
            }
        }
        JournalOperationState::Cancelled | JournalOperationState::Failed => {
            if snapshot.staging_cleanup_state == JournalCleanupState::Quarantined {
                return RecoveryAction::Quarantine("terminal staging artifact remains quarantined for manual recovery");
            }
            if observation.temp_identity.is_none() && observation.final_identity.is_none() {
                if snapshot.staging_cleanup_state == JournalCleanupState::Pending {
                    RecoveryAction::FinalizeWithoutOutput
                } else {
                    RecoveryAction::LeaveTerminal
                }
            } else if temp_matches && observation.final_identity.is_none()
                && snapshot.staging_cleanup_state == JournalCleanupState::Pending
            {
                RecoveryAction::CleanupOwnedTemporary
            } else {
                RecoveryAction::Quarantine("terminal operation has an unexpected, replaced, or already-cleaned filesystem artifact")
            }
        }
        JournalOperationState::RecoveryRequired => {
            let full_output_was_verified = snapshot.output_sha256.is_some()
                && snapshot.bytes_verified == snapshot.bytes_written
                && snapshot.expected_bytes.is_none_or(|expected| expected == snapshot.bytes_written);
            if observation.temp_identity.is_none()
                && final_matches_temp
                && full_output_was_verified
                && final_name_matches_checkpoint(snapshot, observation)
            {
                return RecoveryAction::AcceptRenameAndVerify;
            }
            if final_matches_temp && !full_output_was_verified {
                return RecoveryAction::Quarantine("final-name object exists but the journal never recorded a complete read-back verification");
            }
            if temp_matches && observation.final_identity.is_some() {
                return RecoveryAction::Quarantine("both staging and final names exist during recovery; no-replace publication is ambiguous");
            }
            if temp_matches && observation.final_identity.is_none() {
                if snapshot.output_sha256.is_some() && snapshot.bytes_verified == snapshot.bytes_written
                    && temp_matches_verified(snapshot, observation)
                {
                    return RecoveryAction::RetryNoReplacePublish;
                }
                return checkpoint_action(snapshot, observation);
            }
            if observation.temp_identity.is_none() && observation.final_identity.is_none()
                && snapshot.bytes_written == 0
            {
                // A zero-byte operation can be finalized without output only when
                // the journal proves that no staging/final object was ever created.
                // A persisted staging identity is evidence that an object existed;
                // its disappearance is ambiguous and must be quarantined even if
                // no content bytes were written yet.
                if snapshot.output_sha256.is_some()
                    || snapshot.temp_identity.is_some()
                    || snapshot.final_identity.is_some()
                {
                    return RecoveryAction::Quarantine(
                        "a previously created or verified zero-byte output is missing from both staging and final names",
                    );
                }
                return RecoveryAction::FinalizeWithoutOutput;
            }
            RecoveryAction::Quarantine("recovery-required record has no unambiguous identity-matched artifact")
        }
    }
}

fn checkpoint_action(snapshot: &JournalSnapshot, observation: &RecoveryObservation) -> RecoveryAction {
    let checkpoint = snapshot.checkpoint_bytes;
    let actual_size = match observation.temp_size_bytes {
        Some(size) => size,
        None => return RecoveryAction::Quarantine("temporary file size is unavailable"),
    };
    if actual_size < checkpoint {
        return RecoveryAction::Quarantine("temporary file is shorter than its durable checkpoint");
    }
    if checkpoint > 0 && observation.temp_prefix_sha256 != snapshot.checkpoint_sha256 {
        return RecoveryAction::Quarantine("temporary file prefix hash differs from durable checkpoint");
    }
    RecoveryAction::ResumeFromCheckpoint { truncate_to_bytes: checkpoint }
}

fn temp_matches_checkpoint(snapshot: &JournalSnapshot, observation: &RecoveryObservation) -> bool {
    if snapshot.bytes_written != snapshot.checkpoint_bytes
        || observation.temp_size_bytes != Some(snapshot.checkpoint_bytes)
    {
        return false;
    }
    match (snapshot.checkpoint_bytes, snapshot.checkpoint_sha256, observation.temp_prefix_sha256) {
        (0, None, Some(actual)) => actual == EMPTY_SHA256,
        (0, None, None) => true,
        (bytes, Some(expected), Some(actual)) if bytes > 0 => expected == actual,
        _ => false,
    }
}

// SHA-256 of an empty byte sequence. Empty files have no non-zero checkpoint in the
// schema, so the file identity and zero length are sufficient; when a read-back hash
// is supplied it is checked against this constant as an additional consistency check.
pub(super) const EMPTY_SHA256: [u8; 32] = [
    0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14,
    0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9, 0x24,
    0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c,
    0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52, 0xb8, 0x55,
];

fn temp_matches_verified(snapshot: &JournalSnapshot, observation: &RecoveryObservation) -> bool {
    snapshot.output_sha256.is_some()
        && observation.temp_size_bytes == Some(snapshot.bytes_verified)
        && observation.temp_prefix_sha256 == snapshot.output_sha256
}

fn final_name_matches_checkpoint(snapshot: &JournalSnapshot, observation: &RecoveryObservation) -> bool {
    let expected_hash = snapshot.output_sha256.or(snapshot.checkpoint_sha256);
    let expected_bytes = if snapshot.bytes_verified > 0 || snapshot.output_sha256.is_some() {
        snapshot.bytes_verified
    } else {
        snapshot.checkpoint_bytes
    };
    observation.final_size_bytes == Some(expected_bytes)
        && expected_hash.is_some()
        && observation.final_sha256 == expected_hash
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(state: JournalOperationState) -> JournalSnapshot {
        JournalSnapshot {
            operation_id: "0123456789abcdef0123456789abcdef".to_owned(),
            owner_window: "main".to_owned(),
            kind: super::super::journal::JournalOperationKind::Copy,
            state,
            destination_identity: identity(1, 1),
            destination_name_utf16: "result.bin".encode_utf16().collect(),
            staging_name_utf16: ".stage".encode_utf16().collect(),
            temp_identity: Some(identity(1, 2)),
            final_identity: Some(identity(1, 2)),
            expected_bytes: Some(4),
            bytes_written: 4,
            checkpoint_bytes: 4,
            checkpoint_sha256: Some([7; 32]),
            bytes_verified: 4,
            output_sha256: Some([7; 32]),
            terminal_error_code: None,
            staging_cleanup_state: JournalCleanupState::Pending,
            revision: 5,
        }
    }

    fn identity(volume: u64, byte: u8) -> FileIdentity {
        FileIdentity { volume_serial_number: volume, file_id: [byte; 16] }
    }

    #[test]
    fn missing_staging_object_in_temp_created_or_writing_state_is_quarantined() {
        for state in [JournalOperationState::TempCreated, JournalOperationState::Writing] {
            let snapshot = fixture(state);
            let observation = RecoveryObservation {
                parent_identity: Some(identity(1, 1)),
                temp_identity: None,
                final_identity: None,
                ..Default::default()
            };
            assert!(matches!(
                plan_recovery(&snapshot, &observation),
                RecoveryAction::Quarantine(_)
            ), "missing staging object must be quarantined for state {state:?}");
        }
    }

    #[test]
    fn recovery_required_missing_zero_byte_staging_is_quarantined_if_identity_was_recorded() {
        let mut snapshot = fixture(JournalOperationState::RecoveryRequired);
        snapshot.expected_bytes = Some(0);
        snapshot.bytes_written = 0;
        snapshot.checkpoint_bytes = 0;
        snapshot.checkpoint_sha256 = None;
        snapshot.bytes_verified = 0;
        snapshot.output_sha256 = None;
        snapshot.final_identity = None;
        // `temp_identity` remains Some: the journal recorded a staging object.
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: None,
            final_identity: None,
            ..Default::default()
        };
        assert!(matches!(
            plan_recovery(&snapshot, &observation),
            RecoveryAction::Quarantine(_)
        ));
    }

    #[test]
    fn cancelled_operation_with_missing_staging_object_requires_cleanup_acknowledgement() {
        let mut snapshot = fixture(JournalOperationState::Cancelled);
        snapshot.temp_identity = None;
        snapshot.final_identity = None;
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            ..Default::default()
        };
        assert_eq!(plan_recovery(&snapshot, &observation), RecoveryAction::FinalizeWithoutOutput);
        snapshot.staging_cleanup_state = JournalCleanupState::Complete;
        assert_eq!(plan_recovery(&snapshot, &observation), RecoveryAction::LeaveTerminal);
    }

    #[test]
    fn recovery_required_does_not_accept_a_final_object_without_full_verification() {
        let mut snapshot = fixture(JournalOperationState::RecoveryRequired);
        snapshot.output_sha256 = None;
        snapshot.bytes_verified = 0;
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            final_identity: Some(identity(1, 2)),
            final_size_bytes: Some(4),
            final_sha256: Some([7; 32]),
            ..Default::default()
        };
        assert!(matches!(plan_recovery(&snapshot, &observation), RecoveryAction::Quarantine(_)));
    }

    #[test]
    fn recovery_required_quarantines_when_temp_and_final_names_both_resolve_to_same_file_id() {
        let snapshot = fixture(JournalOperationState::RecoveryRequired);
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: Some(identity(1, 2)),
            temp_size_bytes: Some(4),
            temp_prefix_sha256: Some([7; 32]),
            final_identity: Some(identity(1, 2)),
            final_size_bytes: Some(4),
            final_sha256: Some([7; 32]),
        };
        assert!(matches!(plan_recovery(&snapshot, &observation), RecoveryAction::Quarantine(_)));
    }

    #[test]
    fn quarantined_staging_artifact_is_never_retried_or_deleted_automatically() {
        let mut snapshot = fixture(JournalOperationState::Failed);
        snapshot.staging_cleanup_state = JournalCleanupState::Quarantined;
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: Some(identity(1, 2)),
            temp_size_bytes: Some(4),
            temp_prefix_sha256: Some([7; 32]),
            ..Default::default()
        };
        assert!(matches!(plan_recovery(&snapshot, &observation), RecoveryAction::Quarantine(_)));
    }

    #[test]
    fn recovery_required_after_persisted_publish_accepts_only_the_final_name() {
        let mut snapshot = fixture(JournalOperationState::RecoveryRequired);
        snapshot.staging_cleanup_state = JournalCleanupState::Complete;
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: None,
            final_identity: Some(identity(1, 2)),
            final_size_bytes: Some(4),
            final_sha256: Some([7; 32]),
            ..Default::default()
        };
        assert_eq!(plan_recovery(&snapshot, &observation), RecoveryAction::AcceptRenameAndVerify);
    }

    #[test]
    fn quarantined_recovery_record_stays_quarantined_even_when_names_are_absent() {
        let mut snapshot = fixture(JournalOperationState::RecoveryRequired);
        snapshot.staging_cleanup_state = JournalCleanupState::Quarantined;
        snapshot.temp_identity = None;
        snapshot.final_identity = None;
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            ..Default::default()
        };
        assert!(matches!(plan_recovery(&snapshot, &observation), RecoveryAction::Quarantine(_)));
    }

    #[test]
    fn recovery_never_touches_a_changed_destination_parent() {
        let snapshot = fixture(JournalOperationState::Publishing);
        let observation = RecoveryObservation { parent_identity: Some(identity(1, 9)), ..Default::default() };
        assert!(matches!(plan_recovery(&snapshot, &observation), RecoveryAction::Quarantine(_)));
    }

    #[test]
    fn crash_after_rename_is_recognized_by_file_identity_not_temp_name() {
        let snapshot = fixture(JournalOperationState::Publishing);
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: None,
            temp_size_bytes: None,
            temp_prefix_sha256: None,
            final_identity: Some(identity(1, 2)),
            final_size_bytes: Some(4),
            final_sha256: Some([7; 32]),
        };
        assert_eq!(plan_recovery(&snapshot, &observation), RecoveryAction::AcceptRenameAndVerify);
    }

    #[test]
    fn crash_before_rename_retries_no_replace_publish() {
        let snapshot = fixture(JournalOperationState::Publishing);
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: Some(identity(1, 2)),
            temp_size_bytes: Some(4),
            temp_prefix_sha256: Some([7; 32]),
            final_identity: None,
            final_size_bytes: None,
            final_sha256: None,
        };
        assert_eq!(plan_recovery(&snapshot, &observation), RecoveryAction::RetryNoReplacePublish);
    }

    #[test]
    fn flushed_state_requires_exact_durable_checkpoint_and_hash() {
        let mut snapshot = fixture(JournalOperationState::Flushed);
        let good = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: Some(identity(1, 2)),
            temp_size_bytes: Some(4),
            temp_prefix_sha256: Some([7; 32]),
            ..Default::default()
        };
        assert_eq!(plan_recovery(&snapshot, &good), RecoveryAction::VerifyStagingAndContinue);

        let mut stale_checkpoint = good.clone();
        stale_checkpoint.temp_prefix_sha256 = Some([8; 32]);
        assert!(matches!(plan_recovery(&snapshot, &stale_checkpoint), RecoveryAction::Quarantine(_)));

        snapshot.bytes_written = 5;
        assert!(matches!(plan_recovery(&snapshot, &good), RecoveryAction::Quarantine(_)));
    }

    #[test]
    fn flushed_empty_file_is_recoverable_only_at_zero_length() {
        let mut snapshot = fixture(JournalOperationState::Flushed);
        snapshot.expected_bytes = Some(0);
        snapshot.bytes_written = 0;
        snapshot.checkpoint_bytes = 0;
        snapshot.checkpoint_sha256 = None;
        snapshot.bytes_verified = 0;
        snapshot.output_sha256 = None;
        let good = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: Some(identity(1, 2)),
            temp_size_bytes: Some(0),
            temp_prefix_sha256: Some(EMPTY_SHA256),
            ..Default::default()
        };
        assert_eq!(plan_recovery(&snapshot, &good), RecoveryAction::VerifyStagingAndContinue);
        let oversized = RecoveryObservation { temp_size_bytes: Some(1), ..good };
        assert!(matches!(plan_recovery(&snapshot, &oversized), RecoveryAction::Quarantine(_)));
    }

    #[test]
    fn missing_verified_zero_byte_output_is_quarantined_not_finalized_as_empty() {
        let mut snapshot = fixture(JournalOperationState::RecoveryRequired);
        snapshot.expected_bytes = Some(0);
        snapshot.bytes_written = 0;
        snapshot.checkpoint_bytes = 0;
        snapshot.checkpoint_sha256 = None;
        snapshot.bytes_verified = 0;
        snapshot.output_sha256 = Some(EMPTY_SHA256);
        // Isolate the persisted full-hash proof: neither identity remains recorded.
        snapshot.temp_identity = None;
        snapshot.final_identity = None;
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: None,
            final_identity: None,
            ..Default::default()
        };
        assert!(matches!(
            plan_recovery(&snapshot, &observation),
            RecoveryAction::Quarantine(_)
        ));
    }

    #[test]
    fn missing_zero_byte_output_with_persisted_final_identity_is_quarantined() {
        let mut snapshot = fixture(JournalOperationState::RecoveryRequired);
        snapshot.expected_bytes = Some(0);
        snapshot.bytes_written = 0;
        snapshot.checkpoint_bytes = 0;
        snapshot.checkpoint_sha256 = None;
        snapshot.bytes_verified = 0;
        snapshot.output_sha256 = None;
        snapshot.temp_identity = None;
        // Keep only the persisted final identity as evidence that an artifact existed.
        snapshot.final_identity = Some(identity(1, 2));
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: None,
            final_identity: None,
            ..Default::default()
        };
        assert!(matches!(
            plan_recovery(&snapshot, &observation),
            RecoveryAction::Quarantine(_)
        ));
    }

    #[test]
    fn missing_uncreated_zero_byte_operation_can_be_finalized_without_output() {
        let mut snapshot = fixture(JournalOperationState::RecoveryRequired);
        snapshot.expected_bytes = Some(0);
        snapshot.bytes_written = 0;
        snapshot.checkpoint_bytes = 0;
        snapshot.checkpoint_sha256 = None;
        snapshot.bytes_verified = 0;
        snapshot.output_sha256 = None;
        snapshot.temp_identity = None;
        snapshot.final_identity = None;
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: None,
            final_identity: None,
            ..Default::default()
        };
        assert_eq!(plan_recovery(&snapshot, &observation), RecoveryAction::FinalizeWithoutOutput);
    }

    #[test]
    fn replaced_temp_file_is_quarantined_not_deleted() {
        let snapshot = fixture(JournalOperationState::Writing);
        let observation = RecoveryObservation {
            parent_identity: Some(identity(1, 1)),
            temp_identity: Some(identity(1, 99)),
            temp_size_bytes: Some(4),
            temp_prefix_sha256: Some([7; 32]),
            ..Default::default()
        };
        assert!(matches!(plan_recovery(&snapshot, &observation), RecoveryAction::Quarantine(_)));
    }
}
