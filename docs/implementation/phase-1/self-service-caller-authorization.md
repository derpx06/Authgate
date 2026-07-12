# Self-Service Caller Authorization Kernel

Status: verified
PRD: FACEUNLOCK-001 sections: Product and support boundary; Privilege separation and public interfaces; Authentication transaction; Testing decisions
Plan: Phase 1 caller and active-seat authorization policy before camera methods

## Delivered behavior

`authgated::caller` now defines the resolved facts and authorization policy for
a logged-in user performing setup or testing for their own UID. Authorization
requires all of the following:

- D-Bus peer UID equals the logind session UID.
- The requested target UID equals that UID.
- The logind session is not remote.
- The session is active.
- The session has a non-empty physical seat ID.
- The logind session class is `user`.

The policy returns only an authorized caller's unique bus name, UID, PID, and
seat. Greeter, lock-screen, and every unrecognized/background class are refused
by self-service and remain available only to later service-specific PAM policy.

## Interfaces and persistent data

`ResolvedCaller` is the complete policy input. `AuthorizedCaller` is the
reduced identity that future transactions may bind to. `CallerRefusal` is an
internal closed enum for tests and audit-safe control flow; it must never be
serialized as a detailed public denial reason.

The fact model follows systemd-logind's documented `GetSessionByPID` method and
session `User`, `Seat`, `Remote`, `Class`, and `Active` properties:
<https://www.freedesktop.org/software/systemd/man/org.freedesktop.login1.html>.

This slice creates no persistent data and performs no system-bus lookup itself.

## Security and recovery behavior

Tests independently refuse mismatched bus/session identity, another target UID,
remote sessions, inactive sessions, seatless sessions, greeter sessions,
lock-screen sessions, and unknown/background classes. Unknown logind class
strings fail closed to `Background` rather than inheriting user privileges.

No live D-Bus method consumes this policy yet, so this slice cannot open a
camera or alter any state. Password authentication and PAM configuration are
unchanged.

## Verification evidence

- Command: `cargo test -p authgated task7_tests`
- Result: passed; 8 focused authorization tests passed and 0 failed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 67 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; the GTK crate completed the dev-profile check.
- Command: `sh Authgate/tests/validate-install-metadata.sh`
- Result: passed; the GNOME application identity and install metadata remain consistent.

## Documentation updates made

The architecture guide now owns the exact self-service policy and the explicit
separation from greeter/lock-screen PAM policies. The PRD and threat model
already require local active-seat authorization and generic refusal, so they
remain unchanged. No roadmap phase or support claim is complete.

## Known limitations / next gate

No resolver yet obtains a sender unique name, bus UID/PID, logind session path,
or session properties. The policy trusts `ResolvedCaller` only because tests
construct it; production must populate every field from D-Bus and logind and
fail closed on missing/malformed facts.

Caller disconnect tracking, transaction registration, seat-loss cancellation,
bounded hardware adapters, and camera-owning public methods also remain absent.
