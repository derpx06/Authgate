# AuthGate GTK Starter Design

## Purpose

Create the first runnable native desktop shell for **AuthGate**, a future modular local-authentication application for Linux. This slice establishes only the GTK application foundation; it does not authenticate users or modify the operating system.

## Scope

The starter is a Rust, GTK4, and libadwaita desktop application in a Cargo workspace. It uses application ID `org.authgate.AuthGate` and opens one adaptive libadwaita window titled **AuthGate**.

The window is a first-run status page containing:

- status: “Authentication service not configured”;
- short explanatory copy: “Set up local authentication methods securely.”;
- one primary **Start setup** action.

The action is deliberately inert with a user-visible “not available yet” response. It must not imply that setup, enrollment, or privileged changes happened.

## Architecture

Keep application startup, application/window construction, resources, and UI presentation in separate focused modules. The UI layer owns no system-authentication policy and no privileged operation. Future setup flows will call a narrow daemon/client contract, but no such contract is introduced in this slice.

Use libadwaita native widgets and adaptive layout rather than custom-styled controls. The starter should use standard keyboard focus behavior, readable text, and one clear primary action.

## Explicit exclusions

This slice includes none of the following:

- camera access, preview, face or fingerprint support;
- daemon, D-Bus/Unix-socket interface, systemd service, PAM module, Polkit helper, CLI, model pack, or cryptographic/template code;
- root privileges, package installation, configuration edits, network requests, telemetry, logging of biometric data, or background activity.

## Error handling

If GTK resources cannot load or the app cannot start, the process must exit with a clear error. The setup action must not fail silently: it presents a non-destructive informational response. No action in this starter can affect system authentication.

## Verification

- `cargo check` validates Rust code and GTK bindings.
- `cargo test` validates the small testable UI/application surface, including resource availability where practical.
- `cargo run -p authgate` opens the AuthGate window on a Linux desktop with GTK4 and libadwaita runtime dependencies installed.
- The README lists install prerequisites for Debian/Ubuntu, Fedora/RHEL, and Arch, and the exact run command.

## Success criteria

An ordinary unprivileged Linux user can install the documented development dependencies, run one Cargo command, see the AuthGate window, and click **Start setup** without camera access, PAM edits, root prompts, or persistent system changes.
