# Packaging

This directory will hold native packaging metadata for Face Unlock.

Planned package families:

- `authgate`: GTK/libadwaita setup and diagnostics app.
- `authgate-core`: daemon, helper, CLI, PAM module, systemd unit, Polkit policy, configuration, and repair tooling.
- `authgate-runtime`: ONNX Runtime and shared camera/preprocessing runtime libraries.
- `authgate-model-pack-basic`: signed detector, recognizer, liveness models, manifest, hashes, and compatibility metadata.
- `authgate-hardware-ir`: optional future IR/depth support.

Package installation must remain inert: no PAM service is enabled, no camera is
selected, and no user is enrolled merely because files were installed.

## Core system-service metadata

`packaging/core/` contains the distro-neutral daemon inputs for
`authgate-core`: a hardened systemd D-Bus unit, system-bus activation
descriptor, member-scoped system-bus policy, and PAM-inert install manifest.

Validate them with `sh packaging/tests/validate-core-service.sh`.

These are package inputs, not finished Debian, RPM, or Arch recipes. Installing
them may make the read-only daemon D-Bus-activatable, but it does not enable a
PAM service, select a camera, install a model, or enroll a face.
