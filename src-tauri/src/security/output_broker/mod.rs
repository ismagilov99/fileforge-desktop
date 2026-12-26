//! Durable transaction journal primitives for the future native Output Broker.
//!
//! This module is intentionally not wired to a Tauri command and does not create,
//! write, rename or delete user files. The journal must be opened only beneath a
//! separately verified, owner-private application-data directory. A path-based
//! SQLite open is not an acceptable substitute for the future handle-relative
//! database open/ACL gate; see the module documentation and final backlog.

mod journal;
mod recovery;

pub(crate) use journal::{
    JournalCleanupState, JournalInput, JournalOperationKind, JournalOperationState, JournalPlan,
    JournalSnapshot, OperationJournal,
};
pub(crate) use recovery::{plan_recovery, RecoveryAction, RecoveryObservation};
