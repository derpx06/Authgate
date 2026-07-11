# D-Bus Daemon Skeleton

Status: verified
PRD: FACEUNLOCK-001 sections: daemon-owned verification, public daemon
interface, password fallback, no automatic PAM enablement
Plan: Phase 1 D-Bus daemon skeleton

## Delivered behavior

- Added `zbus` to `authgated` so daemon D-Bus names and object paths are
  validated with the same crate planned for system D-Bus integration.
- Added `authgated::dbus` identity constants:
  - bus name: `org.authgate.Authgate1`
  - object path: `/org/authgate/Authgate1`
  - interface: `org.authgate.Authgate1`
- Added an in-process `AuthgateDaemon` wrapper with fake health and the
  existing transaction coordinator.
- Added `AuthgateDaemon::status()` returning redacted fake system health.
- Added `AuthgateDaemon::verify_with()` delegating one request to the daemon
  transaction kernel.
- Added `AuthgateDaemon::cancel()` with conservative unknown-transaction
  behavior.
- Added a test-only transaction starter to prove busy behavior while one
  verification is active.

## Interfaces and persistent data

- New interface: `AuthgateDaemon::new(FakeHealthProvider)`.
- New interface: `AuthgateDaemon::status() -> SystemStatus`.
- New interface:
  `AuthgateDaemon::verify_with(VerifyRequest, &mut impl VerificationAdapters) -> VerifyOutcome`.
- New interface: `AuthgateDaemon::cancel(u64) -> bool`.
- No persistent data was introduced.
- No live D-Bus registration, system service, peer credential lookup, logind
  active-seat lookup, camera access, model runtime, vault access, PAM mutation,
  or enrollment behavior was introduced in this slice.

## Security and recovery behavior

- The skeleton keeps biometric ownership inside `authgated`; callers can only
  ask for redacted status or one transaction outcome.
- Verification still uses the transaction kernel, so `Busy`, `TimedOut`,
  `Canceled`, `Rejected`, `Unavailable`, `NotEnrolled`, and `Refused` remain
  non-success outcomes that continue to password fallback.
- The package install state remains inert: no selected camera, no enrollment,
  and no enabled PAM service.
- Cancellation is not claimed as a live D-Bus feature yet; unknown
  cancellation returns `false`.

## Verification evidence

- Command: `cargo test -p authgated`
- Result: passed; 16 unit tests passed, doctests had 0 tests
- Command: `cargo fmt --all --check`
- Result: passed
- Command:
  `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed
- Command: `cargo check -p authgate`
- Result: passed

## Documentation updates made

- Added this implementation record.

## Known limitations / next gate

- Real system D-Bus registration and caller authorization are not implemented.
- Real PAM behavior, Polkit helper behavior, camera access, ONNX/model-pack
  runtime, encrypted vault, enrollment, and face verification remain separate
  gated slices.
- The next gate should add the live D-Bus service boundary with fake peer and
  active-seat adapters before wiring PAM or GUI callers to it.
