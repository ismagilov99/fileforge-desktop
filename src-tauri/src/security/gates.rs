//! Replacement for Stage 01 gates.rs. Bound blocking task fan-out and scans.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const MAX_CONCURRENT_PICKERS: usize = 1;
const MAX_CONCURRENT_HASHES: usize = 2;
const MAX_CONCURRENT_DIRECTORY_SCANS: usize = 1;

#[derive(Clone)]
pub struct AdmissionGates {
    pickers: Arc<AtomicUsize>,
    hashes: Arc<AtomicUsize>,
    directory_scans: Arc<AtomicUsize>,
}

impl Default for AdmissionGates {
    fn default() -> Self {
        Self {
            pickers: Arc::new(AtomicUsize::new(0)),
            hashes: Arc::new(AtomicUsize::new(0)),
            directory_scans: Arc::new(AtomicUsize::new(0)),
        }
    }
}

#[must_use = "dropping the permit releases the bounded-operation slot"]
pub struct GatePermit { counter: Arc<AtomicUsize> }
impl Drop for GatePermit { fn drop(&mut self) { self.counter.fetch_sub(1, Ordering::Release); } }

impl AdmissionGates {
    pub fn try_picker(&self) -> Option<GatePermit> { acquire(&self.pickers, MAX_CONCURRENT_PICKERS) }
    pub fn try_hash(&self) -> Option<GatePermit> { acquire(&self.hashes, MAX_CONCURRENT_HASHES) }
    pub fn try_directory_scan(&self) -> Option<GatePermit> { acquire(&self.directory_scans, MAX_CONCURRENT_DIRECTORY_SCANS) }
}

fn acquire(counter: &Arc<AtomicUsize>, limit: usize) -> Option<GatePermit> {
    let mut current = counter.load(Ordering::Relaxed);
    loop {
        if current >= limit { return None; }
        match counter.compare_exchange_weak(current, current + 1, Ordering::Acquire, Ordering::Relaxed) {
            Ok(_) => return Some(GatePermit { counter: Arc::clone(counter) }),
            Err(observed) => current = observed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directory_scan_gate_is_singleton_and_released_by_drop() {
        let gates = AdmissionGates::default();
        let first = gates.try_directory_scan();
        assert!(first.is_some());
        assert!(gates.try_directory_scan().is_none());
        drop(first);
        assert!(gates.try_directory_scan().is_some());
    }
}
