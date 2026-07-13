//! Caller-bound hardware-preflight lifecycle orchestration.

use std::sync::Arc;

use authgate_protocol::{HardwarePreflightReport, TransactionHandle};

use crate::caller::{authorize_self_service, AuthorizedCaller, ResolvedCaller};
use crate::monotonic_clock::MonotonicClock;
use crate::preflight::{
    HardwarePreflightAdapters, HardwarePreflightCoordinator, HardwarePreflightRequest,
    HardwarePreflightTransaction,
};
use crate::transaction_registry::{RegistrationError, TransactionKind, TransactionRegistry};

#[cfg(test)]
use crate::transaction_registry::CancellationFlag;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeginHardwarePreflightError {
    Refused,
    InvalidDeadline,
    Busy,
}

/// Requested account for an in-process hardware-preflight start.
///
/// A future D-Bus member will populate this only after it resolves the actual
/// message sender. This internal value deliberately carries no caller facts,
/// timeout, camera identity, or biometric data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreflightStartRequest {
    pub target_uid: u32,
}

/// Owns one registered preflight and its process-local camera-operation lease.
///
/// Dropping this object is an abandonment: the shared cancellation flag is set
/// before the underlying coordinator transaction releases its lease. A normal
/// run removes the registry entry without marking completed work as canceled.
#[derive(Debug)]
pub struct BoundHardwarePreflight {
    handle: TransactionHandle,
    owner: AuthorizedCaller,
    registry: Arc<TransactionRegistry>,
    transaction: Option<HardwarePreflightTransaction>,
    #[cfg(test)]
    cancellation: CancellationFlag,
    clock: Arc<dyn MonotonicClock>,
    finished: bool,
}

impl BoundHardwarePreflight {
    pub fn handle(&self) -> &TransactionHandle {
        &self.handle
    }

    #[cfg(test)]
    pub(crate) fn cancellation_flag(&self) -> CancellationFlag {
        self.cancellation.clone()
    }

    pub fn run<A: HardwarePreflightAdapters>(
        mut self,
        adapters: &mut A,
    ) -> HardwarePreflightReport {
        let transaction = self
            .transaction
            .take()
            .expect("a bound preflight can only be run once");
        let report = transaction.run(adapters);
        self.finish(report)
    }

    /// Commits a terminal preflight report only while this caller still owns
    /// the registered transaction.
    ///
    /// Registry removal by cancellation, expiry, session loss, or caller loss
    /// wins over a just-computed report and fails closed to the redacted
    /// canceled outcome.
    pub(crate) fn finish(mut self, report: HardwarePreflightReport) -> HardwarePreflightReport {
        let completed = self.registry.complete_preflight_owned_with_now(
            &self.handle.id,
            &self.owner,
            || self.clock.now_monotonic_ms(),
            &report,
        );
        self.finished = true;
        if completed {
            report
        } else {
            crate::preflight::terminal_report(authgate_protocol::PreflightOutcome::Canceled)
        }
    }
}

impl Drop for BoundHardwarePreflight {
    fn drop(&mut self) {
        if !self.finished {
            self.registry
                .cancel_owned_with_now(&self.handle.id, &self.owner, || {
                    self.clock.now_monotonic_ms()
                });
        }
    }
}

pub(crate) fn begin_hardware_preflight(
    coordinator: &HardwarePreflightCoordinator,
    registry: Arc<TransactionRegistry>,
    clock: Arc<dyn MonotonicClock>,
    caller: &ResolvedCaller,
    request: PreflightStartRequest,
    timeout_ms: u64,
) -> Result<BoundHardwarePreflight, BeginHardwarePreflightError> {
    let owner = authorize_self_service(caller, request.target_uid)
        .map_err(|_| BeginHardwarePreflightError::Refused)?;
    let coordinator_timeout_ms = u32::try_from(timeout_ms)
        .ok()
        .filter(|timeout| *timeout != 0)
        .ok_or(BeginHardwarePreflightError::InvalidDeadline)?;
    let registered = registry
        .register_with_now(
            &owner,
            request.target_uid,
            TransactionKind::HardwarePreflight,
            || clock.now_monotonic_ms(),
            timeout_ms,
        )
        .map_err(|error| match error {
            RegistrationError::InvalidDeadline => BeginHardwarePreflightError::InvalidDeadline,
        })?;
    let request = HardwarePreflightRequest {
        owner_uid: owner.uid,
        timeout_ms: coordinator_timeout_ms,
    };
    let transaction = match coordinator
        .start_with_cancellation(request, registered.cancellation.clone())
    {
        Ok(transaction) => transaction,
        Err(_) => {
            registry
                .cancel_owned_with_now(&registered.handle.id, &owner, || clock.now_monotonic_ms());
            return Err(BeginHardwarePreflightError::Busy);
        }
    };

    Ok(BoundHardwarePreflight {
        handle: registered.handle,
        owner,
        registry,
        transaction: Some(transaction),
        #[cfg(test)]
        cancellation: registered.cancellation,
        clock,
        finished: false,
    })
}
