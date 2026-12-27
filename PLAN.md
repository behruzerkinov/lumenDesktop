# Lumen — Plan

## Current milestone: M0 (Environment inspection and project scaffold) ✓ Complete

## Status

- M0: Complete
- M1–M7: Not started

## Completed work

- System inspected: Debian 13 (Trixie), amd64, runit init, XFCE session, Intel Celeron N3060, 2 GB RAM, Intel i915 GPU.
- Rust stable toolchain installed via rustup (1.101.0).
- Cargo workspace created with 6 crates: lumen-common, lumen-compositor, lumen-shell, lumen-settings, lumen-session, lumen-daemon.
- `cargo check --workspace` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- README.md, AGENTS.md, PLAN.md created.
- CI workflow created.

## Known bugs

None yet.

## Missing dependencies

Development packages needed for M1 (compositor) and M2 (shell):
- libwayland-dev, wayland-protocols, libxkbcommon-dev
- libinput-dev, libudev-dev, libgbm-dev, libdrm-dev, libseat-dev
- libegl-dev, libgles2-mesa-dev, libpixman-1-dev
- libgtk-4-dev, libgtk4-layer-shell-dev
- xwayland, dbus-user-session, build-essential, pkg-config

These need user approval before installing on the host system.

## Next single task

Begin M1: Implement Smithay nested X11 compositor that runs as a window inside the existing XFCE session.

## M1 Acceptance Criteria

- Small Smithay compositor that launches as a nested X11 window from XFCE
- Can display at least one ordinary Wayland client window
- Basic pointer and keyboard input works
- Basic focus, move, resize and close operations work
- `--backend winit` or `--backend x11` explicit development mode
- Useful `--version` and `--help` output
- Tested from the user's existing XFCE session
- Does not need root
- Does not take over the physical display or TTY
- Logs identify the backend and renderer
- Failed startup exits cleanly with an actionable error