# Architecture Decision Records

Use this directory for decisions that narrow an evidence-gated choice already constrained by FACEUNLOCK-001. An ADR changes or makes concrete an implementation decision; it does not weaken the PRD’s security invariants.

## Required before the affected implementation phase

1. **IPC and caller authorization** — choose D-Bus or Unix socket; define peer identity, active-seat binding, request ownership, cancellation, and authorization checks.
2. **Template cryptography** — choose the maintained Rust AEAD crate/primitive, record nonce/key lifecycle, record format, error handling, migration, and key-provider interface.
3. **Model-pack trust format** — choose manifest fields, signing algorithm/key rotation, install locations, compatibility checks, and offline-bundle validation.
4. **Rust-to-PAM boundary** — choose the C ABI/FFI strategy, ABI compatibility, memory/UTF-8/error rules, and safe PAM control mapping.
5. **Per-distro PAM integration** — one ADR per supported PAM-management mechanism/service profile after disposable-VM validation proves backup, rollback, and repair.
6. **Selected model pack and thresholds** — record model license/provenance, preprocessing contract, hardware benchmark, liveness attack evidence, mode-specific thresholds, limitations, and replacement/migration path.

## ADR template

```markdown
# ADR-NNN: Title

Status: proposed | accepted | superseded
Date: YYYY-MM-DD
PRD reference: FACEUNLOCK-001

## Context

## Decision

## Evidence

## Security and recovery impact

## Consequences

## Validation plan
```

Never place credentials, biometric samples, keys, raw scores, or private camera imagery in an ADR.
