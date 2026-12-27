# Lumen Desktop

A polished, original Linux desktop environment, built with Rust and GTK4.

## Overview

Lumen is a staged project to build a complete Wayland-based desktop environment
that runs as a nested session from XFCE in early milestones, with native
DRM/udev backend support in later milestones.

The goal is a responsive desktop on modest hardware (2 GB RAM target), not a
feature-heavy environment. All code runs without AI, internet connection, or
external services.

## Milestones

M0 — Environment inspection and project scaffold
M1 — Nested Wayland compositor proof of concept
M2 — Basic Lumen shell (panel, start menu, quick settings)
M3 — Essential window management (focus, stacking, maximize/minimize, workspaces)
M4 — System integration (audio, network, bluetooth, notifications)
M5 — Overview, quick settings and settings app
M6 — Native session and installable Debian package
M7 — Polish and extension ecosystem

## Quick Start

```
cargo check --workspace
cargo build --release --workspace
```

For Debian 13 development dependencies, see the build specification.

## License

MIT OR Apache-2.0
