# Domain Documentation Rules

Read in this order before Face Unlock implementation work:

1. `AGENTS.md` for non-negotiable rules and documentation map.
2. `.scratch/faceunlock/PRD.md` for product requirements and decision record.
3. `docs/architecture/faceunlock-v1.md` for boundaries and flows.
4. `docs/security/threat-model-v1.md` for assets, threats, and mitigations.
5. `docs/superpowers/plans/2026-06-26-faceunlock-v1-roadmap.md` for phase ordering and exit gates.
6. Relevant accepted ADRs under `docs/adr/`.

Terms are used precisely: **template** means a versioned encrypted per-user record containing multiple embeddings; **vault** is the only plaintext-template boundary; **verification transaction** is one bounded daemon request; **password fallback** means PAM continues to the established password path on every biometric non-success; and **Convenience Mode** means explicit RGB passwordless opt-in with weaker assurance than IR/depth.
