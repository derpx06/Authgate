# Task 1 Report: Redacted Hardware Preflight Protocol

Status: DONE

## Commit hash(es)

- `05ebd2b1fef816e22c0d69a6d1eccd82d4539a33` — protocol contract, tests,
  canonical documentation reconciliation, and verified implementation record.

## Files changed and why

- `crates/authgate-protocol/src/lib.rs`: added the required public preflight
  types and behavior-focused serialization, round-trip, report, handle, and
  redaction tests.
- `crates/authgate-protocol/Cargo.toml`: added `serde_json` as a test-only
  dependency.
- `Cargo.lock`: locked the test-only JSON dependency graph.
- `.scratch/faceunlock/PRD.md`: reconciled Strict/password fallback semantics
  and recorded the approved enrollment preflight/candidate/live-test gates.
- `docs/architecture/faceunlock-v1.md`: aligned the security-mode wording and
  enrollment state machine with the canonical requirements.
- `AGENTS.md`: removed the stale Strict password-plus-face summary so project
  instructions no longer contradict the PRD and architecture.
- `docs/implementation/phase-1/preflight-protocol-contract.md`: recorded the
  delivered interface, absence of persistent data/live integration, security
  behavior, verification evidence, limitations, and next gate.
- `.superpowers/sdd/task-1-report.md`: recorded this task handoff.

## RED evidence

- Command: `cargo test -p authgate-protocol`
- Result: expected failure, exit 101. Compilation stopped with 60 unresolved
  type errors (`E0422`, `E0425`, and `E0433`) because `SafeReason`,
  `CheckResult`, `PreflightOutcome`, `HardwarePreflightReport`, and
  `TransactionHandle` did not exist; no tests ran.
- Note: the first test-only draft also exposed one generic-helper inference
  error. The helper received an explicit decoded type, and RED was rerun before
  any production code so the captured failure was exclusively missing types.

## GREEN and full verification evidence

- Command: `cargo test -p authgate-protocol`
- Result: passed; 10 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 37 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; dev-profile check completed successfully.

## Self-review findings

- The required type and field names match the task contract, including
  `recognition_pipeline`; `embedding_pipeline` is absent.
- Every variant of all three enums has an asserted stable kebab-case JSON form,
  including structured `CheckResult::Fail`, and all tested values round-trip.
- Ready and representative failed reports plus a transaction handle are
  covered. Debug and serialized public values are checked against every
  required forbidden term.
- `VerifyRequest` is unchanged and no `zvariant::Type` implementation was
  added.
- Documentation describes requirements and this protocol-only delivery without
  claiming live camera, model, D-Bus, helper, CLI, enrollment, or PAM behavior.
- `git diff --check` passed before the implementation commit.

## Remaining limitations / concerns

- This is schema vocabulary only. Live D-Bus wire representation and
  fake-backed preflight coordination remain the next reviewed gate.
- No persistent data, camera/model access, enrollment commit, privileged
  mutation, CLI behavior, helper behavior, or PAM behavior is implemented.
- No unresolved concern blocks this scoped slice.
