# Task 8 Report: D-Bus and logind Caller Resolution

Status: DONE

## Commit hash(es)

- `27455c0941cb1deacb697916edfe54d0ab0c410b` — production system-bus caller
  fact adapter, fail-closed resolver, deterministic tests, live host test, and
  canonical documentation.

## RED evidence

- The resolver tests initially could not compile because no caller-fact source
  or orchestration seam existed.
- The first live host check correctly refused the Codex harness PID because it
  belongs to no logind session.
- The first active-session host check exposed an incorrectly generated
  `GetSessionByPid` member. Pinning the exact `GetSessionByPID` wire name fixed
  the system-bus denial.

## GREEN evidence

- Four deterministic tests prove lookup order, closed failure for missing
  sender/credentials/session, and complete caller assembly.
- The ignored hardware-in-the-loop test passed against the active Manjaro/GNOME
  session using real system D-Bus and logind properties.
- The full suite passed with 71 tests, 1 host-dependent test ignored by default,
  and 0 failures. GTK and install-metadata checks also passed.

## Boundary

- This resolves authoritative caller facts but does not yet expose a
  camera-owning D-Bus operation.
- The next gate is a caller-bound transaction registry with owner-only access,
  expiry, disconnect cancellation, and seat-loss cancellation.
