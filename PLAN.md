# Lumen — Plan

## Current milestone: M1 (Nested Wayland compositor proof of concept) — in progress

## Status

- M0: Complete
- M1: Compositor builds and runs nested (winit backend). Tested locally on 2026-12-27.
- M2–M7: Not started

## Completed work

- System inspected: Debian 13 (Trixie), amd64, runit init, XFCE session, Intel Celeron N3060, 2 GB RAM, Intel i915 GPU.
- Rust stable toolchain installed via rustup (1.101.0).
- Cargo workspace created with 6 crates: lumen-common, lumen-compositor, lumen-shell, lumen-settings, lumen-session, lumen-daemon.
- `cargo check --workspace` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- README.md, AGENTS.md, PLAN.md created.
- CI workflow created.
- M1 compositor: winit nested backend, keyboard/pointer input, XDG toplevel, Wayland socket lumen-0. Tested locally: compositor starts, EGL/GLES2 on Intel HD Graphics 400, accepts Wayland clients (alacritty connected and created toplevel).
- M1 x11 backend: returns clear unimplemented error.
- lumen-session: now launches compositor instead of being a stub.
- Greeter theme: configured slick-greeter with Yaru-dark theme, user list shown (greeter-hide-users=false).

## Known bugs

- M1 compositor: weston-terminal test client not installed; compositor logs a warning (non-fatal).
- Native Lumen session (M6) not implemented; lumen-session launches compositor in nested (winit) mode which needs an X display. Selecting Lumen from the greeter will not yet provide a full native desktop.

## Missing dependencies

M1 build dependencies: all installed. libudev-dev and pkg-config were reported missing earlier but the workspace builds without them.

M2 (shell) dependencies still needed: libgtk-4-dev and libgtk4-layer-shell-dev are installed.

## Next single task

M1 acceptance: verify keyboard/pointer input, focus, move, resize, close manually in the nested window. Then begin M2 (GTK4 shell with layer-shell).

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