# Task 3 Report: Fake-Backed Hardware Preflight Coordinator

Status: DONE

## Commit hash(es)

- `885837bc3af67e498f9051b25714ce0797be965a` — shared camera-operation gate,
  fake-backed preflight coordinator, daemon facade, tests, and verified
  implementation record.

## Files changed and why

- `crates/authgated/src/camera_operation.rs`: added the process-local RAII gate
  shared by all camera-owning transaction coordinators.
- `crates/authgated/src/preflight.rs`: added the request, adapter seam,
  coordinator, transaction, deadline/cancellation ordering, and closed terminal
  report construction.
- `crates/authgated/src/transaction.rs`: migrated verification from a private
  active flag to the shared camera-operation permit without changing outcome or
  password-fallback behavior.
- `crates/authgated/src/dbus.rs`: made one daemon instance own the shared gate
  and added the fake-backed preflight facade with a closed busy result.
- `crates/authgated/src/lib.rs`: registered the new coordinator modules and
  focused task tests.
- `crates/authgated/src/task3_tests.rs`: exercises successful, refused,
  canceled, timed-out, unavailable, busy, dropped, completed, and cross-operation
  behavior.
- `docs/implementation/phase-1/hardware-preflight-coordinator.md`: records the
  delivered behavior, security boundary, evidence, limitations, and next gate.

## RED evidence

- Command: `cargo test -p authgated`
- Result: expected compilation failure. The focused tests could not import
  `crate::camera_operation` or `crate::preflight`, proving the coordinator and
  shared gate were absent before implementation.

## GREEN and full verification evidence

- Command: `cargo test -p authgated`
- Result: passed; 27 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 55 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; the `authgate` GTK crate completed the dev-profile check.
- Command: `git diff --check`
- Result: passed with no whitespace errors.

## Self-review findings

- Authorization, cancellation, and expiry are checked before camera
  acquisition, and deadline/cancellation checks repeat between later steps.
- Preflight and verification cannot hold concurrent camera transactions in one
  daemon instance.
- RAII releases the shared slot after success, terminal failure, or an abandoned
  transaction.
- Terminal reports expose no partial model/camera observation; every component
  is `Unavailable` and only the closed overall outcome varies.
- No live D-Bus export, real camera/model access, enrollment persistence,
  privileged mutation, or PAM behavior was accidentally introduced.

## Remaining limitations / concerns

- Synchronous adapters must themselves bound I/O. The coordinator cannot
  preempt a call that blocks indefinitely; this must be resolved before real
  camera or model adapters are accepted.
- Caller identity/seat ownership, caller disconnect, live system-bus transport,
  real hardware/model inspection, preview, and enrollment remain later slices.
