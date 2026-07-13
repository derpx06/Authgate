# Caller-Bound Hardware-Preflight Lifecycle

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Authentication transaction; Enrollment, template format, and privacy
Plan: Phase 1 daemon verification transaction kernel; `.superpowers/sdd/task-12-brief.md`

## Delivered behavior

`AuthgateDaemon::begin_hardware_preflight` now composes the verified
self-service caller policy, transaction registry, cancellation token, shared
camera-operation gate, and fake-backed preflight coordinator. The in-process
start operation receives trusted resolved-caller facts plus a daemon-supplied
monotonic start and budget. A later target-binding slice changes this seam to
receive an explicit target UID, authorize it against the caller, register the
complete caller/session/seat/target binding, and only then reserve the shared
operation slot.

The returned `BoundHardwarePreflight` owns both lifecycles. Running it to a
terminal report finishes the registry entry without marking successful work as
canceled only when it still owns the entry. If cancellation, expiry, caller
loss, session loss, or seat loss removes the entry first, that removal wins and
the just-computed report is replaced with the redacted `Canceled` result.
Dropping the object cancels the registry entry and shared cancellation flag
before its coordinator transaction releases the operation slot. A rejected
caller, invalid/overflowing deadline, or busy coordinator leaves no new entry
or lease behind.

## Interfaces and persistent data

The new Rust-only seam is defined in
`crates/authgated/src/preflight_session.rs`. It returns the existing
`TransactionHandle` and uses the existing `HardwarePreflightAdapters` contract
for immediate pre-camera authorization revalidation, camera acquisition, and a
redacted inspection report.

This slice does not change protocol version 1 or the installed D-Bus policy.
Only `GetProtocolVersion` and `GetStatus` remain exported. It adds no persistent
data, vault record, enrollment, model, camera identity, package action, or PAM
configuration.

## Security and recovery behavior

All self-service refusal variants collapse to `Refused` at the begin seam and
occur before registry or camera-slot ownership. The future public method must
still resolve the real D-Bus message sender and pass its requested `target_uid`
to the begin seam, which validates it; callers cannot supply trusted
`ResolvedCaller` facts or a timeout over the current wire.

Registry disconnect, session, seat, explicit-owner, and expiry cancellation
uses the same token inspected by the coordinator before adapter authorization
or camera acquisition. A canceled preflight returns a terminal report whose
component checks are all `Unavailable`. No biometric content or refusal detail
is logged or added to a client-visible interface. Password behavior and PAM
configuration are unchanged.

## Verification evidence

- Command: `cargo test -p authgated task12_tests`
- Result: passed; 7 focused tests passed, 0 failed, with pristine output.
- Command: `cargo test -p authgated`
- Result: passed; 60 tests passed, 0 failed, and 2 live-host tests remained explicitly ignored by default.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 90 unit tests passed, 0 failed, and 2 live-host tests were explicitly ignored by the default run; all doc tests passed.
- Command: `cargo check -p authgate`
- Result: passed; the GTK application completed the dev-profile check.
- Command: `sh Authgate/tests/validate-install-metadata.sh`
- Result: passed; the application identity/install metadata is internally consistent.
- Command: `sh packaging/tests/validate-core-service.sh`
- Result: passed; core service metadata remains valid and PAM-inert.
- Command: `cargo test -p authgated lifecycle::tests::live_system_bus_allows_required_lifecycle_subscriptions -- --ignored --exact`
- Result: passed against the live system bus and systemd-logind.
- Command: `AUTHGATE_TEST_SESSION_PID=2617 cargo test -p authgated logind::tests::live_system_bus_and_logind_read_active_session -- --ignored --exact`
- Result: passed against the active local logind session visible on the verification host.
- Command: `git diff --check`
- Result: passed with no whitespace errors.

## Documentation updates made

The architecture guide records the in-process start/cleanup ordering without
claiming a public camera operation. The threat model records failed-start and
abandonment cleanup at the request-race boundary. The PRD's stale transport
note now recognizes accepted ADR-001 while retaining evidence gates for exact
long-operation wire contracts and numeric budgets.

## Known limitations / next gate

This slice deliberately does not export `BeginHardwarePreflight`,
`CancelTransaction`, a public result query, or a completion signal. The later
internal mailbox slice stores only the typed, redacted preflight-report
projection and resolves completion versus cancellation atomically, but there
is still no public preflight wire operation, production timeout default,
trusted production clock/expiry driver, or private-bus authorization round trip
for a camera-owning method.

Adapters remain synchronous fakes. The coordinator checks cancellation and
elapsed time between calls but cannot preempt a blocking driver/model call.
Production hardware I/O must be independently bounded and active-seat state
must be revalidated immediately before camera open. No real camera or model is
used and Phase 1 is not complete.
