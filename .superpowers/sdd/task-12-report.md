# Task 12 report: caller-bound hardware-preflight orchestration

Status: DONE
Implementation commit: `08ebf90` (`feat(authgated): bind hardware preflight lifecycle`)

## Implemented

- Added `preflight_session`, which authorizes resolved local active-seat
  callers, validates a daemon-provided budget, registers the exact caller and
  transaction binding, and starts the existing preflight coordinator with the
  registry cancellation token.
- Added `BoundHardwarePreflight`, whose terminal run finishes registry state
  without cancellation and whose drop path cancels registry state before its
  camera-operation permit is released.
- Added generic `Refused`, `InvalidDeadline`, and `Busy` begin outcomes. No
  detailed caller-refusal reason is propagated by this seam.
- Busy, refused, zero/overflow-deadline, completion, abandonment, and
  exact-owner cancellation paths are covered by behavior tests.
- Reconciled the PRD's stale transport note with accepted ADR-001 and updated
  the architecture guide, threat model, and a verified Phase 1 implementation
  record.
- Kept the system D-Bus surface and policy unchanged. No real camera, model,
  enrollment, vault, PAM, helper, or package mutation was added.

## TDD evidence

### RED

Command:

```text
cargo test -p authgated task12_tests
```

Result before implementation: exit 101. The new seven behavior tests could
not compile because `BeginHardwarePreflightError` and
`AuthgateDaemon::begin_hardware_preflight` did not exist. Representative
output:

```text
error[E0432]: unresolved import `crate::preflight_session::BeginHardwarePreflightError`
error[E0599]: no method named `begin_hardware_preflight` found for struct `dbus::AuthgateDaemon`
error: could not compile `authgated` (lib test) due to 12 previous errors
```

This was the expected failure at the missing orchestration seam; no production
implementation existed at the time of the run.

### GREEN

Command:

```text
cargo test -p authgated task12_tests
```

Result after implementation and formatting: exit 0; 7 passed, 0 failed, with
no warnings.

Command:

```text
cargo test -p authgated
```

Result: exit 0; 60 passed, 0 failed, 2 explicitly ignored host-only tests.

## Full verification

The final pre-commit run used:

```text
cargo fmt --all --check
cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate
cargo check -p authgate
sh Authgate/tests/validate-install-metadata.sh
sh packaging/tests/validate-core-service.sh
git diff --check
```

Result: exit 0. The selected workspace suite passed 90 unit tests with 0
failures and 2 host-only ignores; all doc tests passed. GTK check, application
metadata validation, core service/PAM-inert validation, formatting, and
whitespace validation passed.

The ignored tests were also run explicitly:

- Live lifecycle subscription: 1 passed, 0 failed.
- Live D-Bus/logind caller facts using active session leader PID 2617: 1
  passed, 0 failed.

An initial optional logind invocation using the non-login tool shell PID failed
with `SessionUnavailable`. `loginctl` showed that PID was not owned by a logind
session; the same unchanged test passed against the active local session
leader. No code change was made for this environment-only setup error.

## Files changed

- `.scratch/faceunlock/PRD.md`
- `crates/authgated/src/dbus.rs`
- `crates/authgated/src/lib.rs`
- `crates/authgated/src/preflight_session.rs`
- `crates/authgated/src/task12_tests.rs`
- `docs/architecture/faceunlock-v1.md`
- `docs/security/threat-model-v1.md`
- `docs/implementation/phase-1/caller-bound-hardware-preflight-lifecycle.md`

## Self-review

- Authorization precedes registry creation and camera-slot reservation.
- The target binding is self-service and comes from the resolved caller in this
  internal seam. The future user-approved
  `BeginHardwarePreflight(target_uid)` wire method remains documented and must
  validate that target against the authoritative caller UID.
- Every failed start path leaves no new registry entry or lease.
- Normal completion and abandonment have distinct finish/cancel behavior.
- No numeric production timeout, raw biometric field, detailed refusal, or
  broadened D-Bus permission was introduced.

## Remaining concerns / next gate

- There is still no public `BeginHardwarePreflight`, owner-bound
  `CancelTransaction`, result retrieval, or unicast completion signal.
- A trusted production clock, evidence-backed preflight budget, and expiry
  driver remain undecided.
- Synchronous fake adapters cannot preempt blocking hardware I/O. Production
  camera/model adapters must be independently bounded and must revalidate the
  active session immediately before opening the selected camera.

## Review follow-up

The independent spec review returned `APPROVED`. The standards review found an
important completion race: `BoundHardwarePreflight::run` ignored a failed
`finish_owned` result, so lifecycle cancellation that removed the entry after
the coordinator's final check could have returned `Ready`.

The follow-up adds `BoundHardwarePreflight::finish`. Registry finalization is
now the completion linearization point: if the bound caller no longer owns the
entry, it returns the redacted `Canceled` report rather than a just-computed
ready report. The regression test first failed because `finish` did not exist,
then passed under:

```text
cargo test -p authgated task12_tests::cancellation_that_wins_finalization_overrides_a_ready_report -- --exact
```

The follow-up full daemon run passed: 60 passed, 0 failed, 2 host-only ignores.
