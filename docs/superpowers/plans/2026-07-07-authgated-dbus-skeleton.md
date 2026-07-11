# Authgated D-Bus Skeleton Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the first D-Bus-facing `authgated` module around the verified transaction kernel without requiring a live system bus in tests.

**Architecture:** `authgated::dbus` is the external daemon interface seam. It exposes stable D-Bus identity constants and in-process methods matching planned D-Bus behavior, while the transaction kernel remains the deep module behind the seam. Real peer credentials, logind active-seat checks, camera, vision, vault, and challenge adapters are still fake/injected.

**Tech Stack:** Rust, `zbus` name/path validation, existing `authgate-protocol`, existing `authgated::transaction`.

## Global Constraints

- Keep password authentication permanently available; never remove or bypass `pam_unix`.
- Restrict verification to the active local seat; reject remote, background, inactive-seat, and concurrent requests.
- The daemon is the only camera owner and opens it only during a bounded authorized operation.
- Every verification has a whole-request timeout and fails closed to the existing PAM password path.
- Keep all biometric processing local. Never store raw images by default; never log frames, embeddings, scores, or keys.
- No real PAM service, camera access, model runtime, vault storage, or system mutation is introduced in this slice.
- Do not modify `human/`.

---

### Task 1: D-Bus Identity and In-Process Daemon Interface

**Files:**
- Modify: `crates/authgated/Cargo.toml`
- Modify: `crates/authgated/src/lib.rs`
- Create: `crates/authgated/src/dbus.rs`
- Test: `crates/authgated/src/dbus.rs`

**Interfaces:**
- Consumes: `authgate_protocol::{SystemStatus, VerifyRequest, VerifyOutcome}` and `authgated::transaction`.
- Produces: `BUS_NAME`, `OBJECT_PATH`, `INTERFACE_NAME`, `AuthgateDaemon::status`, `AuthgateDaemon::verify_with`, `AuthgateDaemon::cancel`.

- [ ] Write tests that validate D-Bus constants with `zbus` types.
- [ ] Write tests that `status` returns redacted fake daemon health.
- [ ] Write tests that `verify_with` delegates to the transaction kernel and returns `Busy` for a concurrent request.
- [ ] Implement the minimal in-process daemon interface.
- [ ] Run `cargo test -p authgated`.

### Task 2: Documentation and Verification

**Files:**
- Create: `docs/implementation/phase-1/dbus-daemon-skeleton.md`

**Interfaces:**
- Consumes: passing test output.
- Produces: verified implementation record.

- [ ] Record delivered behavior, interfaces, security/recovery behavior, commands, and limitations.
- [ ] Run `cargo fmt --all --check`.
- [ ] Run the expanded system crate test command from `AGENTS.md`.
- [ ] Run `cargo check -p authgate`.
