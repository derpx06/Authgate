---
name: maintaining-faceunlock-docs
description: Use when implementing, changing, reviewing, or repairing Face Unlock and the work changes requirements, architecture, security posture, interfaces, supported hardware/services, delivery status, tests, or recovery behavior.
---

# Maintain Face Unlock Documentation

Keep the canonical decision record aligned with code and evidence. An unrecorded PAM, model, threshold, key, or recovery change is incomplete work.

## Proportionality

A no-op development scaffold, static UI shell, or other change that introduces no authentication behavior, public interface, persistent data, privileged operation, security decision, supported-service claim, or recovery behavior does not need an implementation record or canonical-document update. Verify it in code and report it briefly. Create documentation only when the change meets one of those triggers or the user explicitly requests it.

## Read before editing

Read `AGENTS.md`, the PRD, architecture guide, threat model, roadmap, and relevant accepted ADRs. Treat code and verified test output as evidence; do not document intended behavior as delivered behavior.

## Classify the change

| Change observed | Update required |
|---|---|
| Requirement, user promise, support boundary | PRD |
| Component ownership, data flow, public contract | Architecture guide |
| Asset, trust boundary, threat, mitigation, assurance claim | Threat model |
| Evidence-gated technical choice (IPC, crypto, model, PAM profile) | New or superseding ADR |
| Phase scope, dependency, exit gate, or completion | Roadmap |
| Durable agent convention or verified command | `AGENTS.md` |
| Completed implementation slice that changes delivered product behavior or a security/integration boundary | Implementation record |

Update every applicable row. Reconcile conflicts before describing work as complete.

## Implementation record

For each completed vertical slice, create or update `docs/implementation/<phase>/<slice>.md`. Use this shape:

```markdown
# <Slice name>

Status: planned | in-progress | verified | blocked
PRD: FACEUNLOCK-001 sections: <references>
Plan: <roadmap phase and scoped plan>

## Delivered behavior

## Interfaces and persistent data

## Security and recovery behavior

## Verification evidence

- Command: `<actual command>`
- Result: `<actual outcome>`

## Documentation updates made

## Known limitations / next gate
```

State facts. Link tests, ADRs, and exact files; never paste secrets, biometric data, raw scores, images, templates, or keys. Mark a slice `verified` only with passing tests and phase-gate evidence.

## Update workflow

1. Inspect the changed code, configuration, package artifacts, and test output.
2. List changed observable behavior and failure/recovery behavior.
3. Apply the classification table; update the smallest canonical documents that own those facts.
4. Add or amend an ADR before recording an evidence-gated choice as accepted.
5. Write the implementation record with only verified commands/results.
6. Cross-check terminology, supported-service claims, security modes, fallback behavior, and package names.
7. Search touched docs for stale contradictions and placeholders. Commit with implementation when a Git root exists.

## Never do this

- Do not mark a roadmap phase complete because code compiles or a happy path works.
- Do not claim support for a distro, display manager, camera, model, or security mode without evidence.
- Do not change PRD invariants silently through an implementation record.
- Do not weaken password fallback, local-seat policy, camera exclusivity, signed-pack policy, or PAM rollback requirements without a reviewed PRD/ADR change.
- Do not turn implementation records into chronological diaries; record the final behavior, evidence, limitations, and next gate.

## Final check

Confirm: docs describe what is true now; the record links evidence; each security decision has an owner; `AGENTS.md` contains durable facts only.
