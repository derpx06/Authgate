# Task 11 Report: Core System-Service Metadata

Status: DONE

## Commit hash(es)

- `ec1940e` — hardened systemd D-Bus unit, narrow system-bus activation/policy,
  PAM-inert install manifest, validator, and canonical documentation.

## RED evidence

- `sh packaging/tests/validate-core-service.sh` failed because all four core
  service artifacts were absent.

## GREEN evidence

- XML and systemd syntax validation passed; read-only methods are member-scoped,
  unrestricted destination access is rejected, and no PAM path appears in the
  install manifest.
- The staged unit measured 5.0 MEDIUM exposure under systemd 260; this is host
  evidence rather than a distro certification threshold.
- The full suite passed with 82 tests, 2 host-dependent tests ignored by
  default, and 0 failures. GTK and both metadata validators passed.

## Boundary

- These are distro-neutral package inputs, not signed `.deb`, RPM, or Arch
  packages and repositories.
- The installed policy exposes only the current redacted read-only methods; no
  PAM or camera operation is enabled.
