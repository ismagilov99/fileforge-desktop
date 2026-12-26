//! Window-bound cancellation for long-running directory scans.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const MAX_ACTIVE_OPERATIONS: usize = 8;

#[derive(Clone, Default)]
pub struct DirectoryOperationRegistry {
    operations: Arc<Mutex<HashMap<String, Operation>>>,
}

struct Operation {
    owner_window: String,
    cancellation: Arc<AtomicBool>,
}

impl DirectoryOperationRegistry {
    pub fn begin(&self, owner_window: &str, operation_id: &str) -> Result<Arc<AtomicBool>, String> {
        validate_owner(owner_window)?;
        validate_operation_id(operation_id)?;
        let mut operations = self.operations.lock().map_err(|_| "Operation registry is unavailable".to_owned())?;
        if operations.len() >= MAX_ACTIVE_OPERATIONS { return Err("Native operation capacity is full".to_owned()); }
        if operations.contains_key(operation_id) { return Err("Operation ID is already active".to_owned()); }
        let cancellation = Arc::new(AtomicBool::new(false));
        operations.insert(operation_id.to_owned(), Operation { owner_window: owner_window.to_owned(), cancellation: Arc::clone(&cancellation) });
        Ok(cancellation)
    }

    pub fn cancel(&self, owner_window: &str, operation_id: &str) -> Result<bool, String> {
        validate_owner(owner_window)?;
        validate_operation_id(operation_id)?;
        let operations = self.operations.lock().map_err(|_| "Operation registry is unavailable".to_owned())?;
        let Some(operation) = operations.get(operation_id) else { return Ok(false); };
        if operation.owner_window != owner_window { return Ok(false); }
        operation.cancellation.store(true, Ordering::Release);
        Ok(true)
    }

    /// Atomically close an operation's cancellation window.
    /// Returns false when cancellation won the race; after true, later cancel
    /// calls return false because the operation has already completed.
    pub fn complete(&self, owner_window: &str, operation_id: &str) -> Result<bool, String> {
        validate_owner(owner_window)?;
        validate_operation_id(operation_id)?;
        let mut operations = self.operations.lock().map_err(|_| "Operation registry is unavailable".to_owned())?;
        let Some(operation) = operations.get(operation_id) else { return Ok(false); };
        if operation.owner_window != owner_window { return Ok(false); }
        let cancelled = operation.cancellation.load(Ordering::Acquire);
        operations.remove(operation_id);
        Ok(!cancelled)
    }

    pub fn finish(&self, owner_window: &str, operation_id: &str) {
        if let Ok(mut operations) = self.operations.lock() {
            if operations.get(operation_id).is_some_and(|operation| operation.owner_window == owner_window) {
                operations.remove(operation_id);
            }
        }
    }

    pub(crate) fn cancel_all(&self) -> Result<usize, String> {
        let operations = self.operations.lock().map_err(|_| "Operation registry is unavailable".to_owned())?;
        let mut cancelled = 0usize;
        for operation in operations.values() {
            operation.cancellation.store(true, Ordering::Release);
            cancelled += 1;
        }
        Ok(cancelled)
    }

    pub fn cancel_window(&self, owner_window: &str) -> Result<usize, String> {
        let operations = self.operations.lock().map_err(|_| "Operation registry is unavailable".to_owned())?;
        let mut cancelled = 0usize;
        for operation in operations.values() {
            if operation.owner_window == owner_window {
                operation.cancellation.store(true, Ordering::Release);
                cancelled += 1;
            }
        }
        Ok(cancelled)
    }
}

fn is_lower_hex(byte: u8) -> bool {
    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
}

fn validate_owner(owner: &str) -> Result<(), String> {
    if owner.is_empty() || owner.len() > 64 || !owner.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')) {
        return Err("Invalid native window owner".to_owned());
    }
    Ok(())
}

fn validate_operation_id(id: &str) -> Result<(), String> {
    if id.len() != 32 || !id.bytes().all(is_lower_hex) {
        return Err("Operation ID must be 32 lowercase hexadecimal characters".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_is_owner_bound() {
        let registry = DirectoryOperationRegistry::default();
        let token = registry.begin("main", "0123456789abcdef0123456789abcdef").unwrap();
        assert!(!registry.cancel("other", "0123456789abcdef0123456789abcdef").unwrap());
        assert!(!token.load(Ordering::Acquire));
        assert!(registry.cancel("main", "0123456789abcdef0123456789abcdef").unwrap());
        assert!(token.load(Ordering::Acquire));
    }

    #[test]
    fn operation_id_requires_exact_lowercase_hex() {
        let valid = "0123456789abcdef0123456789abcdef";
        assert!(validate_operation_id(valid).is_ok());
        assert!(validate_operation_id("0123456789ABCDEF0123456789ABCDEF").is_err());
        assert!(validate_operation_id("0123456789abcdef0123456789abcdeg").is_err());
        assert!(validate_operation_id("0123456789abcdef").is_err());
    }

    #[test]
    fn completion_atomically_closes_the_cancellation_window() {
        let registry = DirectoryOperationRegistry::default();
        let id = "0123456789abcdef0123456789abcdef";
        registry.begin("main", id).unwrap();
        assert!(registry.complete("main", id).unwrap());
        assert!(!registry.cancel("main", id).unwrap());
    }

    #[test]
    fn cancellation_wins_when_it_precedes_completion() {
        let registry = DirectoryOperationRegistry::default();
        let id = "0123456789abcdef0123456789abcdef";
        registry.begin("main", id).unwrap();
        assert!(registry.cancel("main", id).unwrap());
        assert!(!registry.complete("main", id).unwrap());
    }

    #[test]
    fn cancel_all_signals_every_active_operation() {
        let registry = DirectoryOperationRegistry::default();
        let first = registry.begin("main", "0123456789abcdef0123456789abcdef").unwrap();
        let second = registry.begin("settings", "fedcba9876543210fedcba9876543210").unwrap();
        assert_eq!(registry.cancel_all().unwrap(), 2);
        assert!(first.load(Ordering::Acquire));
        assert!(second.load(Ordering::Acquire));
    }

    #[test]
    fn duplicate_operation_id_is_rejected() {
        let registry = DirectoryOperationRegistry::default();
        registry.begin("main", "0123456789abcdef0123456789abcdef").unwrap();
        assert!(registry.begin("main", "0123456789abcdef0123456789abcdef").is_err());
    }

    #[test]
    fn active_operation_capacity_is_bounded_across_windows() {
        let registry = DirectoryOperationRegistry::default();
        let mut ids = Vec::new();

        for index in 0..MAX_ACTIVE_OPERATIONS {
            let id = format!("{index:032x}");
            let owner = if index % 2 == 0 { "main" } else { "settings" };
            registry.begin(owner, &id).unwrap();
            ids.push((owner, id));
        }

        assert!(registry
            .begin("main", "ffffffffffffffffffffffffffffffff")
            .is_err());

        let (owner, first_id) = &ids[0];
        assert!(registry.complete(owner, first_id).unwrap());
        registry
            .begin("main", "ffffffffffffffffffffffffffffffff")
            .expect("a completed operation must release one capacity slot");
    }

    #[test]
    fn cancel_window_only_signals_operations_owned_by_that_window() {
        let registry = DirectoryOperationRegistry::default();
        let main = registry
            .begin("main", "0123456789abcdef0123456789abcdef")
            .unwrap();
        let settings = registry
            .begin("settings", "fedcba9876543210fedcba9876543210")
            .unwrap();

        assert_eq!(registry.cancel_window("main").unwrap(), 1);
        assert!(main.load(Ordering::Acquire));
        assert!(!settings.load(Ordering::Acquire));
    }

    #[test]
    fn finish_is_owner_bound_and_releases_only_the_matching_operation() {
        let registry = DirectoryOperationRegistry::default();
        let id = "0123456789abcdef0123456789abcdef";
        registry.begin("main", id).unwrap();

        registry.finish("settings", id);
        assert!(registry.begin("main", id).is_err());

        registry.finish("main", id);
        assert!(registry.begin("main", id).is_ok());
    }

    #[test]
    fn completed_operation_id_can_be_reused_after_registry_removal() {
        let registry = DirectoryOperationRegistry::default();
        let id = "0123456789abcdef0123456789abcdef";
        registry.begin("main", id).unwrap();

        assert!(registry.complete("main", id).unwrap());
        assert!(registry.begin("main", id).is_ok());
    }
}
