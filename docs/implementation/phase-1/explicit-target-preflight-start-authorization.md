# Explicit-Target Preflight Start Authorization

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Authentication transaction; Enrollment, template format, and privacy
Plan: Phase 1 daemon verification transaction kernel; `.superpowers/sdd/task-14-brief.md`

## Delivered behavior

The in-process hardware-preflight start seam now receives a
`PreflightStartRequest` with an explicit target UID. It authorizes that target
against the resolved local active-seat caller before it creates a registry entry
or reserves the shared camera-operation gate. A matching target is bound into
the registered transaction; another account's target returns the existing
generic `Refused` result.

The prior cancellation, deadline, busy-cleanup, completion-linearization, and
shared-gate behavior remains unchanged. Existing callers now supply an explicit
self-service target rather than relying on an implicit substitution.

## Interfaces and persistent data

`PreflightStartRequest` is a Rust-only in-process request in
`crates/authgated/src/preflight_session.rs`. It contains only `target_uid`; it
does not implement a D-Bus wire type and is not added to a proxy or service
member. `AuthgateDaemon::begin_hardware_preflight` receives it alongside the
already resolved caller and daemon-supplied monotonic start/budget.

No persistent state, protocol version, D-Bus policy, systemd metadata, camera,
model, vault, PAM, helper, CLI, or GTK behavior changes. The installed Authgate
application interface remains `GetProtocolVersion` and `GetStatus`.

## Security and recovery behavior

The seam no longer silently replaces a requested target with the caller UID.
It uses the existing self-service policy to require bus UID, logind session UID,
and requested target UID to agree, as well as a local active physical-seat
`user` session. Every refusal remains the same generic error and leaves no
registry entry or camera lease behind.

No biometric material, raw camera data, model detail, score, threshold, key,
template, or caller-refusal detail is added to a client-visible surface.
Password fallback and recovery behavior are unchanged because no authentication
service is enabled or modified.

## Verification evidence

- Command: `cargo test -p authgated task14_tests`
- Result: RED before implementation; exited 101 because
  `PreflightStartRequest` did not exist and the begin seam accepted no explicit
  target request.
- Command: `cargo fmt --all && cargo test -p authgated task14_tests`
- Result: passed; 3 focused target-binding/refusal tests passed, 0 failed.
- Command: `cargo test -p authgated task12_tests`
- Result: passed; 8 lifecycle-regression tests passed, 0 failed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 98 unit tests passed, 0 failed, and 2 documented live-host
  tests were explicitly ignored by the default run; all doc tests passed.
- Command: `cargo check -p authgate`
- Result: passed; the GTK application completed the dev-profile check.
- Command: `sh Authgate/tests/validate-install-metadata.sh`
- Result: passed; application install metadata is internally consistent.
- Command: `sh packaging/tests/validate-core-service.sh`
- Result: passed; core service metadata is valid and PAM-inert.
- Command: `git diff --check`
- Result: passed with no whitespace errors.

## Documentation updates made

The architecture guide now records explicit-target authorization at the
in-process seam. The earlier caller-bound lifecycle record no longer says the
target is derived implicitly from the caller.

## Known limitations / next gate

There is still no callable `BeginHardwarePreflight`, result mailbox/query,
completion signal, cancellation member, production timeout policy, or
private-bus authorization round trip. The next useful daemon-contract slice is
an owner-bound terminal-result delivery seam that atomically resolves
completion versus cancellation before a public D-Bus method is considered.
