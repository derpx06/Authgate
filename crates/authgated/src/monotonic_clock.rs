//! Daemon-owned monotonic time for transaction lifecycles.
//!
//! Transaction timestamps are sampled inside `authgated`; callers never
//! provide a clock value that can extend or shorten their own deadline.

use std::fmt::Debug;
use std::time::Instant;

#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};

/// Process-local source of monotonic milliseconds.
///
/// This deliberately has no wall-clock representation and is injected only
/// inside the daemon so lifecycle code and tests share one time authority.
pub(crate) trait MonotonicClock: Debug + Send + Sync {
    fn now_monotonic_ms(&self) -> u64;
}

#[derive(Debug)]
pub(crate) struct ProcessMonotonicClock {
    origin: Instant,
}

impl Default for ProcessMonotonicClock {
    fn default() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl MonotonicClock for ProcessMonotonicClock {
    fn now_monotonic_ms(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// Deterministic daemon clock used only by in-crate lifecycle tests.
#[cfg(test)]
#[derive(Debug)]
pub(crate) struct TestMonotonicClock {
    now_ms: AtomicU64,
}

#[cfg(test)]
impl TestMonotonicClock {
    pub(crate) fn new(now_ms: u64) -> Self {
        Self {
            now_ms: AtomicU64::new(now_ms),
        }
    }

    pub(crate) fn set(&self, now_ms: u64) {
        self.now_ms.store(now_ms, Ordering::SeqCst);
    }
}

#[cfg(test)]
impl MonotonicClock for TestMonotonicClock {
    fn now_monotonic_ms(&self) -> u64 {
        self.now_ms.load(Ordering::SeqCst)
    }
}
