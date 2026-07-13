# Task 13 report: typed redacted D-Bus preflight wire values

Status: DONE
Implementation commits: `e89d837` (`feat(protocol): add redacted preflight D-Bus values`), `5793139` (`fix(protocol): validate preflight wire checks`)

## Implemented

- Added `authgate_protocol::dbus::PreflightCheckState`, `PreflightCheck`, and `PreflightReport` as a uniform, typed, D-Bus-serializable preflight result projection.
- Preserved all twelve domain report checks and the terminal outcome. `Fail` maps to the same safe reason; every other state has no optional reason.
- Made the wire-check fields private and validated every JSON/D-Bus decode: only `Fail` may carry a reason, and `Fail` must carry one.
- Added `zvariant::Type` to the existing `TransactionHandle`, `SafeReason`, and `PreflightOutcome`; the handle's tested shape is `(sut)`.
- Kept `HardwarePreflightReport`, `CheckResult`, and the existing JSON/Serde protocol schema unchanged.
- Kept the live system-D-Bus interface, proxy methods, policy, service metadata, protocol version, camera/model/vault/PAM/helper behavior, and package state unchanged.
- Added a verified Phase 1 record and reconciled earlier Phase 1 documents so they do not incorrectly claim that no typed preflight wire vocabulary exists.

## TDD evidence

### RED

Command: `cargo test -p authgate-protocol task13_tests`

Result before implementation: exit 101. The new test module could not import `PreflightCheck`, `PreflightCheckState`, or `PreflightReport`, and `TransactionHandle` did not implement `zvariant::Type`. This was the expected missing-wire-contract failure; no production projection existed at that time.

### GREEN

Command: `cargo fmt --all && cargo test -p authgate-protocol task13_tests`

Result after implementation: exit 0; 5 focused D-Bus serialization, redaction, report-mapping, and invariant tests passed, 0 failed.

### Review regression

Command: `cargo test -p authgate-protocol task13_tests::invalid_state_reason_pairs_are_rejected_from_json_and_dbus -- --exact`

Result before the review fix: exit 101; a malformed `pass` check with a safe reason was accepted. The validation regression now passes for both JSON and D-Bus input.

## Full verification

The final pre-commit run used formatting, the specified selected-workspace test suite, the GTK check, both metadata validators, and `git diff --check`.

Result: exit 0. The selected workspace suite passed 95 unit tests with 0 failures and 2 explicitly ignored live-host tests; all doc tests passed. GTK check, application metadata validation, core service/PAM-inert validation, formatting, and whitespace validation passed.

## Files changed

- `crates/authgate-protocol/src/lib.rs`
- `crates/authgate-protocol/src/task13_tests.rs`
- `docs/architecture/faceunlock-v1.md`
- `docs/implementation/phase-1/caller-bound-hardware-preflight-lifecycle.md`
- `docs/implementation/phase-1/hardware-preflight-coordinator.md`
- `docs/implementation/phase-1/preflight-protocol-contract.md`
- `docs/implementation/phase-1/redacted-preflight-dbus-wire-contract.md`

## Self-review

- The generated proxy trait still exposes exactly `GetProtocolVersion` and `GetStatus`; no new method or completion signal is callable.
- `CheckResult` remains a domain-only mixed-shape enum. The D-Bus projection is deliberately separate and supplies an optional reason only for `Fail`.
- Malformed wire pairs cannot be constructed externally or accepted during JSON/D-Bus deserialization; all twelve report fields use distinguishable test values.
- Public debug, JSON, and D-Bus serialized values are checked for biometric data, raw scores, raw camera paths, template/key material, and other forbidden diagnostics.
- The transaction ID remains a non-secret identifier. Future observe, finish, cancel, commit, and discard paths must still apply exact-owner registry checks.

## Remaining concerns / next gate

- There is no callable `BeginHardwarePreflight`, owner-bound query or completion delivery, cancellation member, production timeout policy, expiry driver, or private-bus authorization round trip.
- The next daemon slice must make a real D-Bus message sender flow through the existing caller policy and registry before it invokes the in-process lifecycle; it cannot trust client-supplied caller facts or use the handle as a bearer credential.

## Review follow-up

- Independent spec review found an important invariant gap: public fields plus derived deserialization accepted invalid state/reason pairs. The review fix made fields private, added validated conversion, and added JSON/D-Bus regression coverage.
- Independent standards review found an important test-strength gap: shared source values could hide a report field swap. The report test now makes all twelve field results distinguishable. It also identified a wording precision issue about standard D-Bus peer/introspection members, which was corrected in the implementation record.
