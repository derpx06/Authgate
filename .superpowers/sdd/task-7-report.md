# Task 7 Report: Self-Service Caller Authorization

Status: DONE

## Commit hash(es)

- `9e5cb498bc70fe01c2bcbd15ef5dcc2cf7aa0e03` — resolved caller domain,
  fail-closed self-service policy, eight denial/acceptance tests, architecture,
  and implementation evidence.

## RED evidence

- `cargo test -p authgated task7_tests` failed because the `caller` policy
  module did not exist.

## GREEN evidence

- Eight focused tests prove same-user local active-seat acceptance and refusal
  for UID mismatch, other target, remote, inactive, seatless, greeter,
  lock-screen, and unknown/background sessions.
- The full 67-test suite and all established GTK/metadata checks pass.

## Boundary

- This is authorization policy over resolved facts, not live D-Bus/logind fact
  resolution.
- No camera or state-changing D-Bus method consumes it yet.
