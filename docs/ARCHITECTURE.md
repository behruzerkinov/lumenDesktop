# Lumen — Architecture

## Overview

Keep the compositor and shell as separate processes. A compositor crash must not
require a complete rewrite of shell components, and shell panels should be
restartable independently.

## Components

- **lumen-compositor** — Rust + Smithay; display server and window manager.
- **lumen-shell** — Rust + GTK4; panel, start menu, overview, quick settings.
- **lumen-settings** — Rust + GTK4; settings application.
- **lumen-session** — Session startup and environment setup.
- **lumen-daemon** — Small background integration service, only where needed.
- **lumen-common** — Shared types and constants.

## Communication

Compositor and shell communicate via a versioned Lumen IPC contract (Unix-domain
socket with strict user ownership, or D-Bus). To be defined in M1.

## System integration

Reuse mature Linux services: NetworkManager, PipeWire, BlueZ, UPower, polkit,
xdg-desktop-portal. Never build replacements. Show a clear unavailable state
when a service is missing.
