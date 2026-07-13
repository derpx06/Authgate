//! `authgated` daemon orchestration scaffold.
//!
//! The daemon will become the only owner of camera access, biometric
//! verification, template vault access, and redacted health status.

use authgate_protocol::{Readiness, SystemStatus};

pub mod caller;
mod camera_operation;
pub mod dbus;
pub mod lifecycle;
pub mod logind;
pub(crate) mod monotonic_clock;
pub mod preflight;
pub mod preflight_session;
pub mod service;
pub mod transaction;
pub mod transaction_registry;

#[cfg(test)]
mod task3_tests;

#[cfg(test)]
mod task5_tests;

#[cfg(test)]
mod task7_tests;

#[cfg(test)]
mod task8_tests;

#[cfg(test)]
mod task9_tests;

#[cfg(test)]
mod task10_tests;

#[cfg(test)]
mod task12_tests;

#[cfg(test)]
mod task14_tests;

#[cfg(test)]
mod task15_tests;

#[cfg(test)]
mod task16_tests;

#[derive(Debug, Default, Clone, Copy)]
pub struct FakeHealthProvider;

impl FakeHealthProvider {
    pub fn system_status(self) -> SystemStatus {
        let mut status = SystemStatus::fresh_install();
        status.daemon.state = Readiness::Ready;
        status.daemon.version = Some(env!("CARGO_PKG_VERSION").to_string());
        status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use authgate_protocol::{CameraState, EnrollmentState, Readiness};

    #[test]
    fn scaffold_daemon_crate_is_available() {
        assert_eq!("authgated", env!("CARGO_PKG_NAME"));
    }

    #[test]
    fn fake_health_reports_safe_fresh_install() {
        let provider = FakeHealthProvider::default();
        let status = provider.system_status();

        assert_eq!(status.daemon.state, Readiness::Ready);
        assert_eq!(status.runtime.state, Readiness::Missing);
        assert_eq!(status.model_pack.state, Readiness::Missing);
        assert_eq!(status.camera.state, CameraState::Unconfigured);
        assert_eq!(status.enrollment.state, EnrollmentState::Missing);
        assert!(status.pam_services.iter().all(|service| !service.enabled));
    }

    #[test]
    fn fake_health_debug_output_is_redacted() {
        let status = FakeHealthProvider::default().system_status();
        let debug = format!("{status:?}").to_lowercase();

        for forbidden in [
            "frame",
            "embedding",
            "secret",
            "raw_score",
            "plaintext",
            "key",
        ] {
            assert!(!debug.contains(forbidden));
        }
    }
}
