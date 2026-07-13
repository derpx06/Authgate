use serde::{de::DeserializeOwned, Serialize};
use zvariant::{serialized::Context, to_bytes, Type, LE};

use crate::dbus::{PreflightCheck, PreflightCheckState, PreflightReport};
use crate::{
    CheckResult, HardwarePreflightReport, PreflightOutcome, SafeReason, TransactionHandle,
};

fn assert_dbus_round_trip<T>(value: &T)
where
    T: std::fmt::Debug + PartialEq + Serialize + DeserializeOwned + Type,
{
    let context = Context::new_dbus(LE, 0);
    let encoded = to_bytes(context, value).expect("wire value serializes");
    let decoded: T = encoded.deserialize().expect("wire value deserializes").0;
    assert_eq!(&decoded, value);
}

fn ready_domain_report() -> HardwarePreflightReport {
    HardwarePreflightReport {
        rgb_camera: CheckResult::Pass,
        ir_camera: CheckResult::NotRequired,
        model_pack: CheckResult::Pass,
        detector: CheckResult::Pass,
        exactly_one_face: CheckResult::Pass,
        framing: CheckResult::Pass,
        lighting: CheckResult::Pass,
        sharpness: CheckResult::Pass,
        face_size: CheckResult::Pass,
        passive_liveness: CheckResult::Pass,
        recognition_pipeline: CheckResult::Pass,
        challenge_tracking: CheckResult::NotRequired,
        overall: PreflightOutcome::Ready,
    }
}

#[test]
fn transaction_handle_has_dbus_shape_and_round_trips() {
    let handle = TransactionHandle {
        id: "tx-0000000000000001".to_string(),
        owner_uid: 1_000,
        expires_monotonic_ms: 42_000,
    };

    assert_eq!(TransactionHandle::SIGNATURE, "(sut)");
    assert_dbus_round_trip(&handle);
}

#[test]
fn every_domain_check_has_a_redacted_wire_projection() {
    let cases = [
        (
            CheckResult::Pass,
            PreflightCheck {
                state: PreflightCheckState::Pass,
                reason: None,
            },
        ),
        (
            CheckResult::Fail {
                reason: SafeReason::MoveCloser,
            },
            PreflightCheck {
                state: PreflightCheckState::Fail,
                reason: Some(SafeReason::MoveCloser),
            },
        ),
        (
            CheckResult::Unavailable,
            PreflightCheck {
                state: PreflightCheckState::Unavailable,
                reason: None,
            },
        ),
        (
            CheckResult::NotConfigured,
            PreflightCheck {
                state: PreflightCheckState::NotConfigured,
                reason: None,
            },
        ),
        (
            CheckResult::NotRequired,
            PreflightCheck {
                state: PreflightCheckState::NotRequired,
                reason: None,
            },
        ),
    ];

    for (domain, expected) in cases {
        let wire = PreflightCheck::from(domain);
        assert_eq!(wire, expected);
        assert_dbus_round_trip(&wire);
    }
}

#[test]
fn reports_convert_every_named_check_without_mutating_safe_results() {
    let ready = ready_domain_report();
    let ready_wire = PreflightReport::from(&ready);

    assert_eq!(ready_wire.rgb_camera.state, PreflightCheckState::Pass);
    assert_eq!(ready_wire.ir_camera.state, PreflightCheckState::NotRequired);
    assert_eq!(ready_wire.overall, PreflightOutcome::Ready);
    assert_dbus_round_trip(&ready_wire);

    let mut failed = ready_domain_report();
    failed.exactly_one_face = CheckResult::Fail {
        reason: SafeReason::MultipleFacesDetected,
    };
    failed.framing = CheckResult::Fail {
        reason: SafeReason::MoveBack,
    };
    failed.passive_liveness = CheckResult::Fail {
        reason: SafeReason::LivenessCheckFailed,
    };
    failed.overall = PreflightOutcome::NotReady;
    let failed_wire = PreflightReport::from(&failed);

    assert_eq!(
        failed_wire.exactly_one_face,
        PreflightCheck {
            state: PreflightCheckState::Fail,
            reason: Some(SafeReason::MultipleFacesDetected),
        }
    );
    assert_eq!(
        failed_wire.framing,
        PreflightCheck {
            state: PreflightCheckState::Fail,
            reason: Some(SafeReason::MoveBack),
        }
    );
    assert_eq!(
        failed_wire.passive_liveness,
        PreflightCheck {
            state: PreflightCheckState::Fail,
            reason: Some(SafeReason::LivenessCheckFailed),
        }
    );
    assert_eq!(failed_wire.overall, PreflightOutcome::NotReady);
    assert_dbus_round_trip(&failed_wire);
}

#[test]
fn public_dbus_preflight_values_stay_redacted() {
    let values = (
        TransactionHandle {
            id: "tx-0000000000000002".to_string(),
            owner_uid: 1_000,
            expires_monotonic_ms: 84_000,
        },
        PreflightCheck::from(CheckResult::Fail {
            reason: SafeReason::RecognitionObservationUnavailable,
        }),
        PreflightReport::from(&ready_domain_report()),
    );
    let context = Context::new_dbus(LE, 0);
    let encoded = to_bytes(context, &values).expect("wire values serialize");
    let visible = format!(
        "{values:?} {} {}",
        serde_json::to_string(&values).expect("wire values serialize to JSON"),
        String::from_utf8_lossy(encoded.bytes())
    )
    .to_lowercase();

    for forbidden in [
        "landmark",
        "tensor",
        "confidence",
        "score",
        "threshold",
        "frame",
        "embedding",
        "plaintext",
        "secret",
        "key",
        "template",
        "/dev/video0",
    ] {
        assert!(
            !visible.contains(forbidden),
            "public D-Bus preflight value leaked forbidden word {forbidden}"
        );
    }
}
