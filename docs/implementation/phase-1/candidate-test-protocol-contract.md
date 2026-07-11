# Candidate and Saved-Enrollment Test Protocol Contract

Status: verified
PRD: FACEUNLOCK-001 sections: Privilege separation and public interfaces; Enrollment, template format, and privacy; PAM and recovery integration
Plan: Phase 1 public protocol vocabulary; `.superpowers/sdd/task-2-brief.md`

## Delivered behavior

`authgate-protocol` now defines the closed, Serde-enabled vocabulary for guided
enrollment poses, live candidate-test disposition, and testing an already saved
enrollment: `EnrollmentPose`, `CandidateDisposition`, `CandidateTestReport`, and
`SavedEnrollmentTestReport`.

Every pose and disposition has a tested stable kebab-case JSON representation.
The report tests cover a ready-to-commit candidate, a candidate that needs
recapture, a verified saved enrollment, and a rejected saved enrollment.

## Interfaces and persistent data

The Rust types in `crates/authgate-protocol/src/lib.rs` are the public schema for
this slice. They carry redacted check results, booleans, bounded-duration values,
and closed outcomes only. This slice adds no constructor or policy that decides
when a candidate is commit-ready.

No D-Bus method, Zvariant wire representation, coordinator, camera/model
adapter, vault schema, template record, file, or system configuration is added.
The reports create no persistent data, and `VerifyRequest` is unchanged.

## Security and recovery behavior

Candidate and saved-enrollment report tests reject debug and serialized output
containing landmarks, tensors, confidence values, scores, thresholds, plaintext,
secrets, keys, embeddings, profiles, or face names. The schema contains no raw
biometric value, image/frame data, challenge secret, or identifying face/profile
label.

`SavedEnrollmentTestReport::overall` reuses the unchanged `VerifyOutcome`
semantics: only `Verified` stops the password path, while the representative
failed report continues it. This protocol-only slice does not commit or replace
an enrollment, open a camera, run liveness or recognition, enable PAM, or alter
password authentication.

## Verification evidence

- Command: `cargo test -p authgate-protocol`
- Result: passed; 17 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo fmt --all --check`
- Result: passed with no formatting differences.
- Command: `cargo test -p authgate-protocol -p authgate-camera -p authgate-vision -p authgate-vault -p authgate-test-support -p authgated -p authgate-helper -p authgatectl -p pam-authgate`
- Result: passed; 44 unit tests and 0 doc tests passed, 0 failed.
- Command: `cargo check -p authgate`
- Result: passed; the `authgate` GTK crate completed the dev-profile check.

## Documentation updates made

This implementation record documents the schema-only delivery. The PRD,
architecture guide, threat model, roadmap, ADR-001, and `AGENTS.md` remain
unchanged because Task 1 already recorded the governing enrollment gates and
this slice does not change those decisions.

## Known limitations / next gate

No live camera, model, D-Bus, enrollment coordinator, persistence, GUI, CLI,
helper, or PAM behavior is delivered here. A later separately reviewed slice
must define and test coordination and wire behavior before these reports can
describe a real daemon operation.
