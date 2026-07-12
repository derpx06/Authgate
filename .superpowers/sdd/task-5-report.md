# Task 5 Report: Live Read-Only D-Bus Service

Status: DONE

## Commit hash(es)

- `9446f6b88e42004122f1f71b25edc28fc8179215` — protocol-v1 zbus proxy,
  native status wire types, live read-only daemon interface, executable system
  bus service, private peer round-trip tests, and implementation record.

## RED evidence

- `cargo test -p authgated task5_tests` failed with unresolved
  `authgate_protocol::dbus` and `crate::service` imports before the client/server
  wire contract existed.

## GREEN evidence

- Both focused service tests pass, including a real Unix peer-to-peer D-Bus
  round trip for `GetProtocolVersion` and `GetStatus`.
- The 57-test system-component suite, GTK check, GNOME metadata validation,
  formatter, and whitespace validation pass.

## Boundary

- Only protocol version and redacted status are live.
- No camera-owning or state-changing method is exported before peer credential,
  active-seat, ownership, disconnect, and bounded-I/O enforcement exists.
- Systemd/D-Bus packaging policy and installed system-bus activation are not
  claimed by this slice.
