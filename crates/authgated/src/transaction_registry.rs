use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use authgate_protocol::TransactionHandle;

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

#[derive(Debug, Default)]
struct RegistryState {
    entries: BTreeMap<String, Entry>,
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
        if timeout_ms == 0 {
            return Err(RegistrationError::InvalidDeadline);
        }
        let expires_monotonic_ms = now_monotonic_ms
            .checked_add(timeout_ms)
            .ok_or(RegistrationError::InvalidDeadline)?;
        let mut state = self.lock_state();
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
        self.remove_owned(transaction_id, caller, now_monotonic_ms, true)
    }

    pub fn finish_owned(
        &self,
        transaction_id: &str,
        caller: &AuthorizedCaller,
        now_monotonic_ms: u64,
    ) -> bool {
        self.remove_owned(transaction_id, caller, now_monotonic_ms, false)
    }

    pub fn expire(&self, now_monotonic_ms: u64) -> usize {
        self.cancel_where(|entry| entry.binding.expires_monotonic_ms <= now_monotonic_ms)
    }

    pub fn cancel_disconnected(&self, unique_name: &str) -> usize {
        self.cancel_where(|entry| entry.binding.unique_name == unique_name)
    }

    pub fn cancel_session(&self, session_id: &str) -> usize {
        self.cancel_where(|entry| entry.binding.session_id == session_id)
    }

    pub fn cancel_seat(&self, seat_id: &str) -> usize {
        self.cancel_where(|entry| entry.binding.seat_id == seat_id)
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
        let mut state = self.lock_state();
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
        let expired = state
            .entries
            .get(transaction_id)
            .is_some_and(|entry| entry.binding.expires_monotonic_ms <= now_monotonic_ms);
        if expired {
            if let Some(entry) = state.entries.remove(transaction_id) {
                entry.cancellation.cancel();
            }
        }
    }

    fn cancel_where(&self, predicate: impl Fn(&Entry) -> bool) -> usize {
        let mut state = self.lock_state();
        let matching: Vec<String> = state
            .entries
            .iter()
            .filter(|(_, entry)| predicate(entry))
            .map(|(id, _)| id.clone())
            .collect();
        for id in &matching {
            if let Some(entry) = state.entries.remove(id) {
                entry.cancellation.cancel();
            }
        }
        matching.len()
    }

    fn next_handle_id(&self, state: &RegistryState) -> String {
        loop {
            let value = self.next_id.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
            let candidate = format!("tx-{value:016x}");
            if !state.entries.contains_key(&candidate) {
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
