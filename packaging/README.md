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
