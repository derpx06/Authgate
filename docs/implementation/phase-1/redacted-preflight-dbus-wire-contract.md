# Redacted Preflight D-Bus Wire Contract

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Enrollment, template format, and privacy; Testing decisions
Plan: Phase 1 daemon verification transaction kernel; `.superpowers/sdd/task-13-brief.md`

## Delivered behavior

`authgate-protocol` now provides a typed, D-Bus-serializable projection for a
hardware-preflight result. It converts each domain `CheckResult` to one closed
wire state: `pass`, `fail`, `unavailable`, `not-configured`, or
`not-required`. Only `fail` carries its existing safe corrective reason; every
other state carries no reason.

`PreflightReport` preserves all twelve named checks and the terminal preflight
outcome without changing the existing domain/JSON report. `TransactionHandle`
now has the tested D-Bus structure shape `(sut)`: identifier, owner UID, and
monotonic expiry. The identifier is not a bearer credential.

The wire check validates its own state/reason relationship during both JSON and
D-Bus deserialization: `fail` requires a safe reason, and every other state
rejects one. Its fields are private; consumers inspect a validated check through
read-only accessors.

## Interfaces and persistent data

The projection lives in `authgate_protocol::dbus` as `PreflightCheckState`,
`PreflightCheck`, and `PreflightReport`. It is intentionally separate from the
mixed-shape domain `CheckResult`, which is retained unchanged for the existing
Serde schema.

This adds no D-Bus proxy member, daemon interface method, signal, policy grant,
service metadata, protocol-version change, or persistent data. The Authgate
application interface remains only `GetProtocolVersion` and `GetStatus`; its
existing standard D-Bus peer and introspection members are unchanged.

## Security and recovery behavior

The wire projection contains only closed states, safe corrective reasons, the
existing terminal outcome, and a non-secret transaction identifier/ownership
context. It contains no camera frames or paths, landmarks, tensors, scores,
thresholds, embeddings, templates, plaintext data, or keys.

Malformed state/reason combinations are rejected rather than becoming a
client-visible diagnostic oracle. The report conversion tests use distinct
values for all twelve named fields, so field swaps cannot silently pass.

Future result observation, cancellation, completion, or enrollment paths must
still resolve and exactly match the caller bound in the transaction registry.
No camera, model, vault, PAM, helper, or package behavior is added, so password
fallback and recovery behavior are unchanged.

## Verification evidence

- Command: `cargo test -p authgate-protocol task13_tests`
- Result: RED before implementation; exited 101 because the projection types
  and `TransactionHandle` D-Bus `Type` implementation did not exist.
- Command: `cargo fmt --all && cargo test -p authgate-protocol task13_tests`
- Result: passed; 5 focused serialization/redaction and invariant tests passed,
  0 failed.
- Command: `cargo test -p authgate-protocol task13_tests::invalid_state_reason_pairs_are_rejected_from_json_and_dbus -- --exact`
- Result: RED during review follow-up; failed because a malformed `pass` check
  with a safe reason was accepted. After validated deserialization was added,
  the same regression test passed for JSON and D-Bus input.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 95 unit tests passed, 0 failed, and 2 documented live-host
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

The architecture guide distinguishes the domain report from the unexported
wire projection without claiming a callable member. Earlier Phase 1 records
now point to this projection while retaining the limitation that no public
preflight operation exists.

## Known limitations / next gate

There is no public `BeginHardwarePreflight`, owner-bound result query,
completion signal, or cancellation member. A later internal mailbox slice now
uses this projection for a one-shot exact-owner result handoff, but it adds no
callable surface. A future callable operation must bind its real D-Bus caller,
apply an evidence-backed timeout/expiry policy, enforce exact-owner lifecycle
checks, and prove private-bus authorization and cancellation behavior before
it can open a camera.
