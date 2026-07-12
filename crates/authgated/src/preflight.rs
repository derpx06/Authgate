use authgate_protocol::{CheckResult, HardwarePreflightReport, PreflightOutcome};

use crate::camera_operation::{CameraOperationGate, CameraOperationPermit};
use crate::transaction::{Authorization, CameraStep};
use crate::transaction_registry::CancellationFlag;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HardwarePreflightRequest {
    pub owner_uid: u32,
    pub timeout_ms: u32,
}

pub trait HardwarePreflightAdapters {
    fn elapsed_ms(&self) -> u32;
    fn authorize(&mut self, request: &HardwarePreflightRequest) -> Authorization;
    fn acquire_camera(&mut self) -> CameraStep;
    fn inspect_hardware(&mut self) -> HardwarePreflightReport;
}

#[derive(Debug, Clone)]
pub(crate) struct HardwarePreflightCoordinator {
    camera_gate: CameraOperationGate,
}

impl HardwarePreflightCoordinator {
    pub(crate) fn with_camera_gate(camera_gate: CameraOperationGate) -> Self {
        Self { camera_gate }
    }

    pub(crate) fn start(
        &self,
        request: HardwarePreflightRequest,
    ) -> Result<HardwarePreflightTransaction, PreflightBusy> {
        self.start_with_cancellation(request, CancellationFlag::default())
    }

    pub(crate) fn start_with_cancellation(
        &self,
        request: HardwarePreflightRequest,
        cancellation: CancellationFlag,
    ) -> Result<HardwarePreflightTransaction, PreflightBusy> {
        let camera_permit = self.camera_gate.try_acquire().ok_or(PreflightBusy)?;

        Ok(HardwarePreflightTransaction {
            request,
            cancellation,
            _camera_permit: camera_permit,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PreflightBusy;

#[derive(Debug)]
pub struct HardwarePreflightTransaction {
    request: HardwarePreflightRequest,
    cancellation: CancellationFlag,
    _camera_permit: CameraOperationPermit,
}

impl HardwarePreflightTransaction {
    pub fn cancel(&self) {
        self.cancellation.cancel();
    }

    pub fn run<A: HardwarePreflightAdapters>(self, adapters: &mut A) -> HardwarePreflightReport {
        if self.is_canceled() {
            return terminal_report(PreflightOutcome::Canceled);
        }
        if adapters.authorize(&self.request) == Authorization::Refused {
            return terminal_report(PreflightOutcome::Refused);
        }
        if self.expired(adapters) {
            return terminal_report(PreflightOutcome::TimedOut);
        }
        if self.is_canceled() {
            return terminal_report(PreflightOutcome::Canceled);
        }

        if adapters.acquire_camera() == CameraStep::Unavailable {
            return terminal_report(PreflightOutcome::NotReady);
        }
        if self.expired(adapters) {
            return terminal_report(PreflightOutcome::TimedOut);
        }
        if self.is_canceled() {
            return terminal_report(PreflightOutcome::Canceled);
        }

        let report = adapters.inspect_hardware();
        if self.expired(adapters) {
            return terminal_report(PreflightOutcome::TimedOut);
        }
        if self.is_canceled() {
            return terminal_report(PreflightOutcome::Canceled);
        }

        report
    }

    fn expired<A: HardwarePreflightAdapters>(&self, adapters: &A) -> bool {
        adapters.elapsed_ms() >= self.request.timeout_ms
    }

    fn is_canceled(&self) -> bool {
        self.cancellation.is_canceled()
    }
}

pub(crate) fn terminal_report(overall: PreflightOutcome) -> HardwarePreflightReport {
    HardwarePreflightReport {
        rgb_camera: CheckResult::Unavailable,
        ir_camera: CheckResult::Unavailable,
        model_pack: CheckResult::Unavailable,
        detector: CheckResult::Unavailable,
        exactly_one_face: CheckResult::Unavailable,
        framing: CheckResult::Unavailable,
        lighting: CheckResult::Unavailable,
        sharpness: CheckResult::Unavailable,
        face_size: CheckResult::Unavailable,
        passive_liveness: CheckResult::Unavailable,
        recognition_pipeline: CheckResult::Unavailable,
        challenge_tracking: CheckResult::Unavailable,
        overall,
    }
}
