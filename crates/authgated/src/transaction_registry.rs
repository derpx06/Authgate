use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use authgate_protocol::{dbus::PreflightReport, HardwarePreflightReport, TransactionHandle};

use crate::caller::AuthorizedCaller;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionKind {
    HardwarePreflight,
    Preview,
    Enrollment,
    CandidateTest,
    SavedEnrollmentTest,
    Verification,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionBinding {
    pub unique_name: String,
    pub uid: u32,
    pub pid: u32,
    pub session_id: String,
    pub seat_id: String,
    pub target_uid: u32,
    pub kind: TransactionKind,
    pub expires_monotonic_ms: u64,
}

impl TransactionBinding {
    fn belongs_to(&self, caller: &AuthorizedCaller) -> bool {
        self.unique_name == caller.unique_name
            && self.uid == caller.uid
            && self.pid == caller.pid
            && self.session_id == caller.session_id
            && self.seat_id == caller.seat_id
    }
}

#[derive(Debug, Clone, Default)]
pub struct CancellationFlag {
    canceled: Arc<AtomicBool>,
}

impl CancellationFlag {
    pub fn is_canceled(&self) -> bool {
        self.canceled.load(Ordering::SeqCst)
    }

    pub(crate) fn cancel(&self) {
        self.canceled.store(true, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone)]
pub struct RegisteredTransaction {
    pub handle: TransactionHandle,
    pub cancellation: CancellationFlag,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationError {
    InvalidDeadline,
}

#[derive(Debug, Clone)]
struct Entry {
    binding: TransactionBinding,
    cancellation: CancellationFlag,
}

/// A completed preflight report waiting for its exact owner to consume it.
///
/// This deliberately retains the D-Bus-safe projection only. Domain reports
/// may carry implementation-only detail in later work, so they must never be
/// retained by this registry after completion.
#[derive(Debug, Clone)]
struct CompletedPreflightEntry {
    binding: TransactionBinding,
    #[allow(dead_code)] // Read by the future owner-bound D-Bus delivery seam.
    report: PreflightReport,
}

#[derive(Debug, Default)]
struct RegistryState {
    entries: BTreeMap<String, Entry>,
    completed_preflights: BTreeMap<String, CompletedPreflightEntry>,
}

/// Owns the lifecycle and caller binding of daemon transactions.
///
/// Handle IDs are identifiers, not bearer secrets. Every owner operation must
/// still match the caller's D-Bus name, UID, PID, logind session, and seat.
#[derive(Debug, Default)]
pub struct TransactionRegistry {
    next_id: AtomicU64,
    state: Mutex<RegistryState>,
}

impl TransactionRegistry {
    pub fn register(
        &self,
        owner: &AuthorizedCaller,
        target_uid: u32,
        kind: TransactionKind,
        now_monotonic_ms: u64,
        timeout_ms: u64,
    ) -> Result<RegisteredTransaction, RegistrationError> {
        self.register_with_now(owner, target_uid, kind, || now_monotonic_ms, timeout_ms)
    }

    /// Registers while sampling trusted time under the registry state lock.
    ///
    /// The closure is deliberately evaluated after the lock is acquired so a
    /// preempted caller cannot use a stale pre-lock timestamp to shift the
    /// transaction deadline.
    pub(crate) fn register_with_now(
        &self,
        owner: &AuthorizedCaller,
        target_uid: u32,
        kind: TransactionKind,
        now: impl FnOnce() -> u64,
        timeout_ms: u64,
    ) -> Result<RegisteredTransaction, RegistrationError> {
        if timeout_ms == 0 {
            return Err(RegistrationError::InvalidDeadline);
        }
        let mut state = self.lock_state();
        let now_monotonic_ms = now();
        let expires_monotonic_ms = now_monotonic_ms
            .checked_add(timeout_ms)
            .ok_or(RegistrationError::InvalidDeadline)?;
        let id = self.next_handle_id(&state);
        let handle = TransactionHandle {
            id: id.clone(),
            owner_uid: owner.uid,
            expires_monotonic_ms,
        };
        let cancellation = CancellationFlag::default();
        let binding = TransactionBinding {
            unique_name: owner.unique_name.clone(),
            uid: owner.uid,
            pid: owner.pid,
            session_id: owner.session_id.clone(),
            seat_id: owner.seat_id.clone(),
            target_uid,
            kind,
            expires_monotonic_ms,
        };
        state.entries.insert(
            id,
            Entry {
                binding,
                cancellation: cancellation.clone(),
            },
        );

        Ok(RegisteredTransaction {
            handle,
            cancellation,
        })
    }

    pub fn binding_owned(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now_monotonic_ms: u64,
    ) -> Option<TransactionBinding> {
        let mut state = self.lock_state();
        Self::remove_if_expired(&mut state, transaction_id, now_monotonic_ms);
        state
            .entries
            .get(transaction_id)
            .filter(|entry| entry.binding.belongs_to(caller))
            .map(|entry| entry.binding.clone())
    }

    pub fn cancel_owned(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now_monotonic_ms: u64,
    ) -> bool {
        self.cancel_owned_with_now(transaction_id, caller, || now_monotonic_ms)
    }

    pub(crate) fn cancel_owned_with_now(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now: impl FnOnce() -> u64,
    ) -> bool {
        self.remove_owned_with_now(transaction_id, caller, now, true)
    }

    pub fn finish_owned(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now_monotonic_ms: u64,
    ) -> bool {
        self.remove_owned(transaction_id, caller, now_monotonic_ms, false)
    }

    /// Atomically completes an owned hardware preflight and saves its
    /// redacted result for a single later owner-bound read.
    ///
    /// Completion loses if cancellation, expiry, a caller mismatch, or a
    /// non-preflight transaction has already won. The active entry and the
    /// terminal mailbox live behind one lock so a ready result cannot be
    /// published after a lifecycle cancellation removes its transaction.
    #[allow(dead_code)] // Direct-time seam retained for registry-level tests.
    pub(crate) fn complete_preflight_owned(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now_monotonic_ms: u64,
        report: &HardwarePreflightReport,
    ) -> bool {
        self.complete_preflight_owned_with_now(transaction_id, caller, || now_monotonic_ms, report)
    }

    /// Atomically completes while sampling trusted time under the same lock.
    pub(crate) fn complete_preflight_owned_with_now(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now: impl FnOnce() -> u64,
        report: &HardwarePreflightReport,
    ) -> bool {
        let wire_report = PreflightReport::from(report);
        let mut state = self.lock_state();
        let now_monotonic_ms = now();
        Self::remove_if_expired(&mut state, transaction_id, now_monotonic_ms);

        let can_complete = state.entries.get(transaction_id).is_some_and(|entry| {
            entry.binding.belongs_to(caller)
                && entry.binding.kind == TransactionKind::HardwarePreflight
                && !state.completed_preflights.contains_key(transaction_id)
        });
        if !can_complete {
            return false;
        }

        let entry = state
            .entries
            .remove(transaction_id)
            .expect("the checked active preflight entry must remain present while locked");
        state.completed_preflights.insert(
            transaction_id.to_string(),
            CompletedPreflightEntry {
                binding: entry.binding,
                report: wire_report,
            },
        );
        true
    }

    /// Consumes a completed preflight's redacted report for its exact owner.
    ///
    /// Terminal reports are not bearer values: the unique bus name, UID, PID,
    /// logind session, and seat must all still match. A successful read removes
    /// the report, preventing replay through this in-process seam.
    #[allow(dead_code)] // No production D-Bus result endpoint exists yet.
    pub(crate) fn take_preflight_report_owned(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now_monotonic_ms: u64,
    ) -> Option<PreflightReport> {
        self.take_preflight_report_owned_with_now(transaction_id, caller, || now_monotonic_ms)
    }

    /// Consumes a report while sampling trusted time under the same lock.
    pub(crate) fn take_preflight_report_owned_with_now(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now: impl FnOnce() -> u64,
    ) -> Option<PreflightReport> {
        let mut state = self.lock_state();
        let now_monotonic_ms = now();
        Self::remove_if_expired(&mut state, transaction_id, now_monotonic_ms);

        let belongs_to_caller =
            state
                .completed_preflights
                .get(transaction_id)
                .is_some_and(|entry| {
                    entry.binding.belongs_to(caller)
                        && entry.binding.kind == TransactionKind::HardwarePreflight
                });
        if !belongs_to_caller {
            return None;
        }

        state
            .completed_preflights
            .remove(transaction_id)
            .map(|entry| entry.report)
    }

    pub fn expire(&self, now_monotonic_ms: u64) -> usize {
        self.cancel_where(|binding| binding.expires_monotonic_ms <= now_monotonic_ms)
    }

    pub fn cancel_disconnected(&self, unique_name: &str) -> usize {
        self.cancel_where(|binding| binding.unique_name == unique_name)
    }

    pub fn cancel_session(&self, session_id: &str) -> usize {
        self.cancel_where(|binding| binding.session_id == session_id)
    }

    pub fn cancel_seat(&self, seat_id: &str) -> usize {
        self.cancel_where(|binding| binding.seat_id == seat_id)
    }

    pub fn active_count(&self) -> usize {
        self.lock_state().entries.len()
    }

    fn remove_owned(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now_monotonic_ms: u64,
        cancel: bool,
    ) -> bool {
        self.remove_owned_with_now(transaction_id, caller, || now_monotonic_ms, cancel)
    }

    fn remove_owned_with_now(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now: impl FnOnce() -> u64,
        cancel: bool,
    ) -> bool {
        let mut state = self.lock_state();
        let now_monotonic_ms = now();
        Self::remove_if_expired(&mut state, transaction_id, now_monotonic_ms);
        let belongs_to_caller = state
            .entries
            .get(transaction_id)
            .is_some_and(|entry| entry.binding.belongs_to(caller));
        if !belongs_to_caller {
            return false;
        }

        if let Some(entry) = state.entries.remove(transaction_id) {
            if cancel {
                entry.cancellation.cancel();
            }
            true
        } else {
            false
        }
    }

    fn remove_if_expired(state: &mut RegistryState, transaction_id: &str, now_monotonic_ms: u64) {
        let active_expired = state
            .entries
            .get(transaction_id)
            .is_some_and(|entry| entry.binding.expires_monotonic_ms <= now_monotonic_ms);
        if active_expired {
            if let Some(entry) = state.entries.remove(transaction_id) {
                entry.cancellation.cancel();
            }
        }

        let completed_expired = state
            .completed_preflights
            .get(transaction_id)
            .is_some_and(|entry| entry.binding.expires_monotonic_ms <= now_monotonic_ms);
        if completed_expired {
            state.completed_preflights.remove(transaction_id);
        }
    }

    fn cancel_where(&self, predicate: impl Fn(&TransactionBinding) -> bool) -> usize {
        let mut state = self.lock_state();
        let matching_active: Vec<String> = state
            .entries
            .iter()
            .filter(|(_, entry)| predicate(&entry.binding))
            .map(|(id, _)| id.clone())
            .collect();
        let matching_completed: Vec<String> = state
            .completed_preflights
            .iter()
            .filter(|(_, entry)| predicate(&entry.binding))
            .map(|(id, _)| id.clone())
            .collect();

        for id in &matching_active {
            if let Some(entry) = state.entries.remove(id) {
                entry.cancellation.cancel();
            }
        }
        for id in &matching_completed {
            state.completed_preflights.remove(id);
        }

        matching_active.len() + matching_completed.len()
    }

    fn next_handle_id(&self, state: &RegistryState) -> String {
        loop {
            let value = self.next_id.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
            let candidate = format!("tx-{value:016x}");
            if !state.entries.contains_key(&candidate)
                && !state.completed_preflights.contains_key(&candidate)
            {
                return candidate;
            }
        }
    }

    fn lock_state(&self) -> MutexGuard<'_, RegistryState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
