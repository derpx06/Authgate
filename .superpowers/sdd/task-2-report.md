# Task 2 Report: Candidate and Saved-Enrollment Test Protocols

Status: DONE

## Commit hash(es)

- `990cf2d37e68fdff792ff88453f1e20b81853fbb` — candidate and saved-enrollment
  protocol schemas, tests, and verified implementation record.

## Files changed and why

- `crates/authgate-protocol/src/lib.rs`: added the required public enrollment
  pose, candidate disposition, candidate-test report, and saved-enrollment-test
  report types plus serialization, round-trip, representative report,
  password-fallback, and redaction tests.
- `docs/implementation/phase-1/candidate-test-protocol-contract.md`: recorded
  the delivered interface, absence of persistent data and live behavior,
  security/recovery semantics, verification evidence, limitations, and next
  gate.
- `.superpowers/sdd/task-2-report.md`: recorded this task handoff.

## RED evidence

- Command: `cargo test -p authgate-protocol`
- Result: expected failure, exit 101. Compilation stopped with 20 unresolved
  type errors (`E0422`, `E0425`, and `E0433`) because `EnrollmentPose`,
  `CandidateDisposition`, `CandidateTestReport`, and
  `SavedEnrollmentTestReport` did not exist; no tests ran.

## GREEN and full verification evidence

- Command: `cargo test -p authgate-protocol`
- Result: passed; 17 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 44 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; the `authgate` GTK crate completed the dev-profile check.

## Self-review findings

- The four required public types and every required field match the Task 2
  contract exactly.
- Every `EnrollmentPose` and `CandidateDisposition` variant has an asserted
  stable kebab-case JSON representation and round trip.
- Tests cover ready-to-commit and needs-recapture candidate reports, plus
  verified and rejected saved-enrollment reports.
- The rejected saved-enrollment report proves its unchanged `VerifyOutcome`
  continues the password path; the existing exhaustive test still proves that
  only `Verified` stops password fallback.
- Candidate and saved-enrollment report debug and serialized forms are checked
  against every required forbidden term. Allowed `face_detected` and
  `face_recognized` fields contain booleans only.
- `VerifyRequest` was not refactored, no policy-inventing constructor was
  added, and no D-Bus or Zvariant representation was introduced.
- The implementation record does not duplicate or broaden the Task 1 PRD and
  architecture updates.
- `git diff --check` passed before the implementation commit.

## Remaining limitations / concerns

- This is schema vocabulary only. Live daemon coordination, D-Bus wire types,
  camera/model adapters, vault persistence, UI, CLI, helper, and PAM behavior
  remain outside this slice.
- No unresolved concern blocks this scoped task.
