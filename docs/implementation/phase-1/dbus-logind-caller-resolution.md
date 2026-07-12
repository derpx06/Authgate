# D-Bus and logind Caller Resolution

Status: verified
PRD: FACEUNLOCK-001 sections: Product and support boundary; Privilege separation and public interfaces; Authentication transaction; Testing decisions
Plan: Phase 1 production caller-fact adapter before camera-owning D-Bus methods

## Delivered behavior

`authgated::logind::ZbusCallerFacts` now resolves a D-Bus caller through two
authoritative system services. It asks `org.freedesktop.DBus` for the sender's
Unix UID and PID, asks `org.freedesktop.login1.Manager.GetSessionByPID` for the
PID's session object, and reads the session's `Id`, `User`, `Seat`, `Class`,
`Active`, and `Remote` properties.

`resolve_message_caller` accepts the zbus method header and connection and
produces the `ResolvedCaller` consumed by the self-service policy. The exact
wire spelling `GetSessionByPID` is pinned explicitly; relying on automatic
acronym capitalization produced `GetSessionByPid` and was correctly rejected
by the system bus during hardware-in-the-loop testing.

## Interfaces and persistent data

`CallerFactsSource` separates fact lookup from orchestration. Deterministic
tests cover missing sender, peer-credential failure, session failure, lookup
ordering, and complete caller assembly. The zbus adapter implements that seam
with generated login1 proxies.

The adapter reads transient system-bus facts only. It creates no file, cache,
session, enrollment, template, or configuration.

## Security and recovery behavior

Missing message sender, invalid/unknown bus name, unavailable UID/PID,
unregistered process session, login1 failure, or any missing/malformed session
property maps to a closed `ResolveError`; no partial `ResolvedCaller` is
returned. The resolver does not consult environment variables, trust a UID
alone, search for another session belonging to the same user, or silently pick
the active desktop session.

This matters for background services: the development harness process does not
belong to a logind session, and the real adapter refused it rather than
borrowing the user's graphical session. No live camera-owning Authgate method
uses the adapter yet, so camera and persistent state remain untouched.

## Verification evidence

- Command: `cargo test -p authgated task8_tests`
- Result: passed; 4 deterministic resolver orchestration tests passed and 0 failed.
- Command: `AUTHGATE_TEST_SESSION_PID=2617 cargo test -p authgated logind::tests::live_system_bus_and_logind_read_active_session -- --ignored --exact`
- Result: passed on the development Manjaro/GNOME host; real system D-Bus peer credentials and active logind session properties were read successfully.
- Diagnostic: `GetSessionByPID` for the development harness process returned “does not belong to any known session.”
- Result: expected fail-closed environment finding; the resolver returned `SessionUnavailable` and did not substitute another session.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 71 unit tests passed, 1 host-dependent test was ignored by default, and 0 tests failed.
- Command: `cargo check -p authgate`
- Result: passed; the GTK crate completed the dev-profile check.
- Command: `sh Authgate/tests/validate-install-metadata.sh`
- Result: passed; the GNOME application identity and install metadata remain consistent.

## Documentation updates made

The architecture guide now records the authoritative fact sources and closed
failure behavior. The implementation follows ADR-001 and systemd's published
login1 interface: <https://www.freedesktop.org/software/systemd/man/org.freedesktop.login1.html>.
The PRD and threat model already require these checks, and no roadmap phase or
support claim is complete.

## Known limitations / next gate

The read-only Authgate D-Bus service does not yet call this resolver because no
camera-owning method is exported. The next gate must bind the resulting unique
name, UID, PID, seat, and expiry to a registered transaction and cancel it on
caller disconnect or seat loss.

The one host-dependent login1 test requires an explicitly supplied PID from an
active local session and remains ignored in the portable default suite. More
distribution/session-class coverage belongs in VM and hardware matrices.
