# Authgate production implementation ledger

Baseline: `0548686` on `main`; implementation branch `codex/authgate-production`.

Task 0: complete (`a8eb3b4`, `5d2340a`; imported GTK formatting and lockfile normalized; full baseline verification passed)

Task 1: complete (`5d2340a..40272f4`; redacted preflight protocol and canonical docs; spec PASS, quality APPROVED)

Task 2: complete (`40272f4..d1a9811`; candidate and saved-enrollment test protocols; spec PASS, quality APPROVED)

Task 3: complete (`885837b`; shared camera-operation gate and fake-backed hardware-preflight coordinator; full verification passed)

Task 4: complete (`974bb66`; production GTK identity, metadata validation, Meson build/install staging, and canonical docs; full verification passed)

Task 5: complete (`9446f6b`; live read-only protocol-v1 D-Bus service and private wire round-trip; full verification passed)

Task 6: complete (`50a9df3`; authgatectl status/doctor use versioned D-Bus proxy with generic password-safe failure; full verification passed)

Task 7: complete (`9e5cb49`; fail-closed self-service caller/seat policy over resolved D-Bus and logind facts; full verification passed)

Task 8: complete (`27455c0`; system-D-Bus peer credentials and logind session facts resolve fail-closed, with deterministic and live host evidence; full verification passed)

Task 9: complete (`fb2603f`; caller-bound transaction registry with owner-only lifecycle, expiry/disconnect/session/seat cancellation, and shared capture cancellation token; full verification passed)

Task 10: complete (`d95192a`; fail-stop D-Bus caller and logind session/seat lifecycle monitors share the daemon transaction registry, with live subscription evidence; full verification passed)

Task 11: complete (`ec1940e`; hardened systemd/D-Bus daemon package inputs, member-scoped read-only policy, and PAM-inert manifest; full verification passed)

Task 12: complete (`08ebf90`; caller-bound hardware-preflight lifecycle with fail-closed start cleanup, cancellation propagation, canonical docs, full verification, and a review-fixed completion race)

Task 13: complete (`e89d837`, `5793139`; typed, validated redacted D-Bus preflight value projection with zvariant round trips, unchanged installed D-Bus surface, canonical docs, review fixes, and full verification)

Task 14: complete (`3c4ec8d`; explicit target UID authorization at the in-process preflight start seam, exact registry binding, generic refusal before lease/registration, canonical docs, and full verification)

Task 15: complete (`378b7cd`, `413ce7a`; owner-bound one-shot redacted
preflight result mailbox, atomic completion/cancellation arbitration, lifecycle
purging, canonical docs, full verification, and review-driven pre-completion
lifecycle regression coverage)
