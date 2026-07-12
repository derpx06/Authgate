use std::cell::Cell;

use crate::caller::{
    resolve_caller, CallerFactsSource, PeerFacts, ResolveError, SessionClass, SessionFacts,
};

#[derive(Debug)]
struct FakeFactsSource {
    peer: Result<PeerFacts, ResolveError>,
    session: Result<SessionFacts, ResolveError>,
    peer_calls: Cell<u32>,
    session_calls: Cell<u32>,
}

impl CallerFactsSource for FakeFactsSource {
    async fn peer_facts(&self, _unique_name: &str) -> Result<PeerFacts, ResolveError> {
        self.peer_calls.set(self.peer_calls.get() + 1);
        self.peer.clone()
    }

    async fn session_facts(&self, _pid: u32) -> Result<SessionFacts, ResolveError> {
        self.session_calls.set(self.session_calls.get() + 1);
        self.session.clone()
    }
}

fn complete_source() -> FakeFactsSource {
    FakeFactsSource {
        peer: Ok(PeerFacts {
            uid: 1_000,
            pid: 4_242,
        }),
        session: Ok(SessionFacts {
            id: "3".to_string(),
            uid: 1_000,
            seat_id: "seat0".to_string(),
            class: SessionClass::User,
            active: true,
            remote: false,
        }),
        peer_calls: Cell::new(0),
        session_calls: Cell::new(0),
    }
}

#[test]
fn missing_dbus_sender_fails_before_fact_lookup() {
    let source = complete_source();

    let result = zbus::block_on(resolve_caller(None, &source));

    assert_eq!(result.unwrap_err(), ResolveError::MissingSender);
    assert_eq!(source.peer_calls.get(), 0);
    assert_eq!(source.session_calls.get(), 0);
}

#[test]
fn unavailable_peer_credentials_fail_before_logind_lookup() {
    let source = FakeFactsSource {
        peer: Err(ResolveError::PeerCredentialsUnavailable),
        ..complete_source()
    };

    let result = zbus::block_on(resolve_caller(Some(":1.42"), &source));

    assert_eq!(
        result.unwrap_err(),
        ResolveError::PeerCredentialsUnavailable
    );
    assert_eq!(source.peer_calls.get(), 1);
    assert_eq!(source.session_calls.get(), 0);
}

#[test]
fn unavailable_logind_session_fails_closed() {
    let source = FakeFactsSource {
        session: Err(ResolveError::SessionUnavailable),
        ..complete_source()
    };

    let result = zbus::block_on(resolve_caller(Some(":1.42"), &source));

    assert_eq!(result.unwrap_err(), ResolveError::SessionUnavailable);
    assert_eq!(source.peer_calls.get(), 1);
    assert_eq!(source.session_calls.get(), 1);
}

#[test]
fn complete_bus_and_logind_facts_build_resolved_caller() {
    let source = complete_source();

    let caller = zbus::block_on(resolve_caller(Some(":1.42"), &source)).unwrap();

    assert_eq!(caller.unique_name, ":1.42");
    assert_eq!(caller.bus_uid, 1_000);
    assert_eq!(caller.pid, 4_242);
    assert_eq!(caller.session_id, "3");
    assert_eq!(caller.session_uid, 1_000);
    assert_eq!(caller.seat_id, "seat0");
    assert_eq!(caller.class, SessionClass::User);
    assert!(caller.active);
    assert!(!caller.remote);
}
