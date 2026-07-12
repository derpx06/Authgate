use crate::caller::{authorize_self_service, CallerRefusal, ResolvedCaller, SessionClass};

fn local_active_user() -> ResolvedCaller {
    ResolvedCaller {
        unique_name: ":1.42".to_string(),
        bus_uid: 1_000,
        pid: 4_242,
        session_id: "3".to_string(),
        session_uid: 1_000,
        seat_id: "seat0".to_string(),
        class: SessionClass::User,
        active: true,
        remote: false,
    }
}

#[test]
fn local_active_same_user_is_authorized_for_self_service() {
    let caller = local_active_user();

    let authorized = authorize_self_service(&caller, 1_000).unwrap();

    assert_eq!(authorized.uid, 1_000);
    assert_eq!(authorized.pid, 4_242);
    assert_eq!(authorized.seat_id, "seat0");
    assert_eq!(authorized.unique_name, ":1.42");
}

#[test]
fn bus_and_logind_uid_mismatch_is_refused() {
    let caller = ResolvedCaller {
        session_uid: 1_001,
        ..local_active_user()
    };

    assert_eq!(
        authorize_self_service(&caller, 1_000).unwrap_err(),
        CallerRefusal::IdentityMismatch
    );
}

#[test]
fn another_target_uid_is_refused() {
    assert_eq!(
        authorize_self_service(&local_active_user(), 1_001).unwrap_err(),
        CallerRefusal::WrongTargetUser
    );
}

#[test]
fn remote_session_is_refused() {
    let caller = ResolvedCaller {
        remote: true,
        ..local_active_user()
    };

    assert_eq!(
        authorize_self_service(&caller, 1_000).unwrap_err(),
        CallerRefusal::RemoteSession
    );
}

#[test]
fn inactive_session_is_refused() {
    let caller = ResolvedCaller {
        active: false,
        ..local_active_user()
    };

    assert_eq!(
        authorize_self_service(&caller, 1_000).unwrap_err(),
        CallerRefusal::InactiveSession
    );
}

#[test]
fn session_without_physical_seat_is_refused() {
    let caller = ResolvedCaller {
        seat_id: String::new(),
        ..local_active_user()
    };

    assert_eq!(
        authorize_self_service(&caller, 1_000).unwrap_err(),
        CallerRefusal::NoPhysicalSeat
    );
}

#[test]
fn greeter_lock_screen_and_background_classes_are_not_self_service() {
    for class in [
        SessionClass::Greeter,
        SessionClass::LockScreen,
        SessionClass::Background,
    ] {
        let caller = ResolvedCaller {
            class,
            ..local_active_user()
        };

        assert_eq!(
            authorize_self_service(&caller, 1_000).unwrap_err(),
            CallerRefusal::UnsupportedSessionClass
        );
    }
}

#[test]
fn unknown_logind_class_maps_to_background() {
    assert_eq!(SessionClass::from_logind("user"), SessionClass::User);
    assert_eq!(SessionClass::from_logind("greeter"), SessionClass::Greeter);
    assert_eq!(
        SessionClass::from_logind("lock-screen"),
        SessionClass::LockScreen
    );
    assert_eq!(
        SessionClass::from_logind("manager-early"),
        SessionClass::Background
    );
    assert_eq!(SessionClass::from_logind(""), SessionClass::Background);
}
