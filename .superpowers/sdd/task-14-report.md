# Task 14 report: explicit-target preflight start authorization

Status: DONE
Implementation commit: `3c4ec8d` (`feat(authgated): bind explicit preflight target`)

## Implemented

- Added the Rust-only `PreflightStartRequest { target_uid }` to the in-process
  preflight lifecycle.
- Changed `AuthgateDaemon::begin_hardware_preflight` and its lifecycle seam to
  authorize that explicit target before registration or shared camera-gate
  acquisition.
- Bound the exact requested target UID into the transaction registry after the
  existing self-service policy verifies that it equals the local caller UID.
- Preserved deadline validation, busy cleanup, cancellation, completion
  linearization, and all existing Task 12 lifecycle behavior.
- Kept the D-Bus proxy/service, policy, protocol version, packages, camera,
  model, vault, PAM, helper, CLI, and GTK behavior unchanged.

## TDD evidence

### RED

Command: `cargo test -p authgated task14_tests`

Result before implementation: exit 101. `PreflightStartRequest` did not exist,
and the in-process daemon method still accepted no explicit target request.
This was the expected missing-target-contract failure.

### GREEN

Command: `cargo fmt --all && cargo test -p authgated task14_tests`

Result after implementation: exit 0; 3 focused target-binding/refusal tests
passed, 0 failed.

Command: `cargo test -p authgated task12_tests`

Result: exit 0; 8 existing lifecycle tests passed, 0 failed.

## Full verification

The final pre-commit run used formatting, the specified selected-workspace test
suite, the GTK check, both metadata validators, and `git diff --check`.

Result: exit 0. The selected workspace suite passed 98 unit tests with 0
failures and 2 explicitly ignored live-host tests; all doc tests passed. GTK
check, application metadata validation, core service/PAM-inert validation,
formatting, and whitespace validation passed.

## Files changed

- `crates/authgated/src/dbus.rs`
- `crates/authgated/src/lib.rs`
- `crates/authgated/src/preflight_session.rs`
- `crates/authgated/src/task12_tests.rs`
- `crates/authgated/src/task14_tests.rs`
- `docs/architecture/faceunlock-v1.md`
- `docs/implementation/phase-1/caller-bound-hardware-preflight-lifecycle.md`
- `docs/implementation/phase-1/explicit-target-preflight-start-authorization.md`

## Self-review

- Another target UID fails before a registry entry or camera-operation lease is
  created, and a valid replacement can start immediately afterward.
- Every non-self-service caller class maps to the same generic `Refused`
  result; no detailed caller policy reason is returned.
- The registry's target binding receives the authorized explicit request, not
  an implicit caller UID.
- No D-Bus `BeginHardwarePreflight`, policy permission, systemd change, or
  camera/model action exists in this slice.

## Remaining concerns / next gate

- The future service still needs an authoritative D-Bus message-sender bridge,
  an evidence-backed timeout/clock policy, and private-bus authorization tests.
- There is no owner-bound terminal-result mailbox/query or completion signal.
  That delivery state must atomically arbitrate completion versus cancellation
  before a public D-Bus preflight operation is exposed.

## Review

Independent spec/security and standards reviews both returned `APPROVED`.
