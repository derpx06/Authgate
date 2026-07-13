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

#[derive(Debug, Serialize, Type)]
struct UncheckedPreflightCheck {
    state: PreflightCheckState,
    reason: Option<SafeReason>,
}

fn assert_wire_check(
    check: &PreflightCheck,
    expected_state: PreflightCheckState,
    expected_reason: Option<SafeReason>,
) {
    assert_eq!(check.state(), expected_state);
    assert_eq!(check.reason(), expected_reason);
}

fn report_with_distinguishable_checks() -> HardwarePreflightReport {
    HardwarePreflightReport {
        rgb_camera: CheckResult::Fail {
            reason: SafeReason::NoFaceDetected,
        },
        ir_camera: CheckResult::Fail {
            reason: SafeReason::MultipleFacesDetected,
        },
        model_pack: CheckResult::Fail {
            reason: SafeReason::MoveCloser,
        },
        detector: CheckResult::Fail {
            reason: SafeReason::MoveBack,
        },
        exactly_one_face: CheckResult::Fail {
            reason: SafeReason::ImproveLighting,
        },
        framing: CheckResult::Fail {
            reason: SafeReason::HoldStill,
        },
        lighting: CheckResult::Fail {
            reason: SafeReason::IrCameraUnavailable,
        },
        sharpness: CheckResult::Fail {
            reason: SafeReason::LivenessCheckFailed,
        },
        face_size: CheckResult::Pass,
        passive_liveness: CheckResult::Unavailable,
        recognition_pipeline: CheckResult::NotConfigured,
        challenge_tracking: CheckResult::NotRequired,
        overall: PreflightOutcome::NotReady,
    }
}

#[test]
fn invalid_state_reason_pairs_are_rejected_from_json_and_dbus() {
    for unchecked in [
        UncheckedPreflightCheck {
            state: PreflightCheckState::Pass,
            reason: Some(SafeReason::MoveCloser),
        },
        UncheckedPreflightCheck {
            state: PreflightCheckState::Unavailable,
            reason: Some(SafeReason::RecognitionObservationUnavailable),
        },
        UncheckedPreflightCheck {
            state: PreflightCheckState::Fail,
            reason: None,
        },
    ] {
        let json = serde_json::to_string(&unchecked).expect("unchecked test value serializes");
        assert!(
            serde_json::from_str::<PreflightCheck>(&json).is_err(),
            "invalid JSON check must be rejected: {json}"
        );

        let context = Context::new_dbus(LE, 0);
        let encoded = to_bytes(context, &unchecked).expect("unchecked D-Bus value serializes");
        assert!(
            encoded.deserialize::<PreflightCheck>().is_err(),
            "invalid D-Bus check must be rejected"
        );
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
        (CheckResult::Pass, PreflightCheckState::Pass, None),
        (
            CheckResult::Fail {
                reason: SafeReason::MoveCloser,
            },
            PreflightCheckState::Fail,
            Some(SafeReason::MoveCloser),
        ),
        (
            CheckResult::Unavailable,
            PreflightCheckState::Unavailable,
            None,
        ),
        (
            CheckResult::NotConfigured,
            PreflightCheckState::NotConfigured,
            None,
        ),
        (
            CheckResult::NotRequired,
            PreflightCheckState::NotRequired,
            None,
        ),
    ];

    for (domain, expected_state, expected_reason) in cases {
        let wire = PreflightCheck::from(domain);
        assert_wire_check(&wire, expected_state, expected_reason);
        assert_dbus_round_trip(&wire);
    }

    for reason in [
        SafeReason::NoFaceDetected,
        SafeReason::MultipleFacesDetected,
        SafeReason::MoveCloser,
        SafeReason::MoveBack,
        SafeReason::ImproveLighting,
        SafeReason::HoldStill,
        SafeReason::IrCameraUnavailable,
        SafeReason::LivenessCheckFailed,
        SafeReason::RecognitionObservationUnavailable,
    ] {
        let wire = PreflightCheck::from(CheckResult::Fail { reason });
        assert_wire_check(&wire, PreflightCheckState::Fail, Some(reason));
        assert_dbus_round_trip(&wire);
    }
}

#[test]
fn reports_convert_every_named_check_without_mutating_safe_results() {
    let report = report_with_distinguishable_checks();
    let wire = PreflightReport::from(&report);

    assert_wire_check(
        &wire.rgb_camera,
        PreflightCheckState::Fail,
        Some(SafeReason::NoFaceDetected),
    );
    assert_wire_check(
        &wire.ir_camera,
        PreflightCheckState::Fail,
        Some(SafeReason::MultipleFacesDetected),
    );
    assert_wire_check(
        &wire.model_pack,
        PreflightCheckState::Fail,
        Some(SafeReason::MoveCloser),
    );
    assert_wire_check(
        &wire.detector,
        PreflightCheckState::Fail,
        Some(SafeReason::MoveBack),
    );
    assert_wire_check(
        &wire.exactly_one_face,
        PreflightCheckState::Fail,
        Some(SafeReason::ImproveLighting),
    );
    assert_wire_check(
        &wire.framing,
        PreflightCheckState::Fail,
        Some(SafeReason::HoldStill),
    );
    assert_wire_check(
        &wire.lighting,
        PreflightCheckState::Fail,
        Some(SafeReason::IrCameraUnavailable),
    );
    assert_wire_check(
        &wire.sharpness,
        PreflightCheckState::Fail,
        Some(SafeReason::LivenessCheckFailed),
    );
    assert_wire_check(&wire.face_size, PreflightCheckState::Pass, None);
    assert_wire_check(
        &wire.passive_liveness,
        PreflightCheckState::Unavailable,
        None,
    );
    assert_wire_check(
        &wire.recognition_pipeline,
        PreflightCheckState::NotConfigured,
        None,
    );
    assert_wire_check(
        &wire.challenge_tracking,
        PreflightCheckState::NotRequired,
        None,
    );
    assert_eq!(wire.overall, PreflightOutcome::NotReady);
    assert_dbus_round_trip(&wire);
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
