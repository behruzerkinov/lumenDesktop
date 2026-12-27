# Lumen Desktop — Build Specification for Nemotron 3.5 Lightning

**Status:** project specification and staged implementation instructions  
**Codename:** Lumen (temporary; easy to rename before a public release)  
**Initial target:** Debian 13 (Trixie), amd64, low-memory Intel laptop  
**Architecture:** native Wayland compositor + separately running desktop shell  
**Priority:** balanced appearance, responsiveness, compatibility and low resource use

---

## 0. Read this before coding

We are building a real Linux desktop environment, not an XFCE theme, not a panel replacement, and not a mockup. The long-term product has its own Wayland compositor/window manager, desktop shell, panel, launcher, overview, settings, notifications, keyboard shortcuts, session startup, and plugin API.

However, this is a staged project. Do not try to implement every feature in one generation. A reliable, installable first milestone is more important than a huge amount of unfinished code.

### Target machine constraints

The primary test machine is:

- Debian GNU/Linux 13 (Trixie), amd64.
- Intel Celeron N3060, 1.60 GHz.
- 2 GB RAM.
- Older integrated Intel graphics; identify the exact GPU and driver from the machine rather than assuming.
- XFCE is currently installed and must remain usable as a fallback.
- The init/service environment may not be systemd. Detect it. Do not assume systemd, logind, or a particular display manager.
- The user is not a Linux systems programmer. Commands and explanations must be simple and explicit.

The user may have a stronger computer or GitHub Actions available for compiling. Prefer remote CI builds because compiling a large Rust dependency graph on a 2 GB machine can exhaust memory.

### Non-negotiable safety rules

1. Never remove, overwrite, or disable XFCE.
2. Never replace the current display manager or login manager automatically.
3. Never change the default boot target, init system, PAM configuration, `/etc/fstab`, kernel, or bootloader.
4. Never run the compositor as root. Use libseat/seat management for device access.
5. Never invent a new password database or authentication protocol. Use PAM through a mature login manager. A future Lumen greeter may provide the visual login experience, but authentication remains PAM-backed.
6. Never run destructive shell commands, recursive deletes, system-wide cleanup, or broad permission changes without explaining the exact effect and receiving explicit approval.
7. Never edit the user's existing XFCE configuration. Store Lumen settings under its own XDG config directory.
8. Package installation must be reversible. The first `.deb` must not change the active login session or make Lumen the default.
9. Do not claim a feature works unless it was built and tested. Clearly mark mockups, stubs, unsupported protocols, and untested hardware paths.
10. Do not copy Windows 11 proprietary assets, icons, sounds, branding, or code. Use an original visual identity inspired by familiar desktop ergonomics.

---

## 1. Product direction

Create a polished, Windows-inspired but original desktop:

- Bottom taskbar with application launcher, pinned apps, running-app indicators, clock and system tray.
- Start menu with search, pinned applications, recent items and power/session actions.
- Quick settings panel for Wi-Fi, Bluetooth, audio, brightness, night light (only if supported), battery and power profile.
- Notification center with actionable notifications.
- Window overview/task switcher, virtual workspaces, snapping and keyboard shortcuts.
- Modern settings app with search, appearance, display, keyboard, mouse/touchpad, sound, network, Bluetooth, power and about pages.
- Desktop wallpaper and desktop icons as a later milestone.
- Light, dark and system themes; scale/layout settings; reduced-motion option.
- Smooth but restrained transitions. Motion must never delay input or make the interface feel slow.
- Plugin API for extensions such as clocks, weather, media controls and custom quick-setting modules.
- Internationalization structure from the start. English first; Uzbek and Russian can follow.

The goal is a coherent desktop environment, not a pixel-perfect Windows clone. Prioritize familiar workflow and visual quality over copying every Windows detail.

## 2. Technical architecture

### 2.1 Overall structure

Keep the compositor and shell separate processes. A compositor crash must not require a complete rewrite of shell components, and shell panels should be restartable independently.

```text
Lumen Wayland Session
├── lumen-compositor       Rust + Smithay; display server and window manager
├── lumen-shell            Rust + GTK4; panel, start menu, overview, quick settings
├── lumen-settings         Rust + GTK4; settings application
├── lumen-session          session startup and environment setup
├── lumen-daemon           small background integration service, only where needed
├── lumen-notifications    notification service (later milestone)
├── lumen-plugin-host      isolated plugin processes (later milestone)
└── system services        PAM, D-Bus, NetworkManager, PipeWire, BlueZ, UPower, portals
```

Use a Rust Cargo workspace. Keep crates small and responsibilities clear, but do not split every widget into a separate crate.

Suggested initial repository layout:

```text
lumen/
├── Cargo.toml                 # workspace
├── Cargo.lock
├── rust-toolchain.toml        # stable toolchain, pinned once CI is green
├── README.md
├── AGENTS.md                  # this document or a concise copy of its rules
├── PLAN.md                    # milestones, status, known issues
├── docs/
│   ├── ARCHITECTURE.md
│   ├── TESTING.md
│   └── PACKAGING.md
├── crates/
│   ├── lumen-compositor/
│   ├── lumen-shell/
│   ├── lumen-settings/
│   ├── lumen-session/
│   ├── lumen-common/
│   └── lumen-daemon/          # only add when a real background service is needed
├── data/
│   ├── applications/
│   ├── icons/
│   ├── themes/
│   └── wayland-sessions/
├── packaging/
│   └── debian/                # Debian packaging metadata, if using debhelper
├── scripts/
└── .github/workflows/
    └── build-deb.yml
```

### 2.2 Compositor and window manager

**Primary framework: Smithay (Rust).** Start with the stable Smithay 0.7 API as a known baseline, check its current release and migration notes before creating the project, and pin the exact working version in `Cargo.lock`. Do not update Smithay casually after implementation starts.

Smithay is a compositor framework. It provides low-level Wayland, input, graphics, session and backend helpers; it does not provide our finished window management policy or desktop shell. We must implement window placement, focus, stacking, workspaces, decorations, shortcuts and overview behavior.

Use the Smithay Anvil example as a learning/reference implementation, not as Lumen's UI or product identity. Study smallvil/Anvil examples and upstream API documentation before writing compositor code.

Initial backend strategy:

1. **Nested X11 backend first.** Run Lumen inside the existing XFCE session as an ordinary window. This is the safe development mode. It avoids taking over the physical display while basic Wayland behavior is still unstable.
2. **Native DRM/udev backend second.** Add direct VT/seat operation only after nested mode passes its tests. Use libseat and supported session management; detect whether seatd or elogind/logind is available.
3. **Winit backend only as an optional debugging route**, not the production backend.

Renderer strategy:

- Primary: Smithay GLES2/OpenGL ES renderer using Mesa where available.
- Optional fallback: Pixman/software renderer for recovery and compatibility, if the selected Smithay backend supports the required path.
- Do not require Vulkan. Do not create a Vulkan-only compositor.
- Query real renderer capabilities at startup and provide a readable diagnostic command.
- Keep GPU work event-driven. Avoid continuous redraw loops when nothing changes.

Required compositor functionality, implemented incrementally:

- Wayland core display and `xdg-shell` toplevels.
- Keyboard, pointer, touchpad and seat handling through libinput.
- Focus, raise/lower, move, resize, close, maximize, minimize and fullscreen.
- Server-side or client-side decoration support with a clear fallback.
- Workspaces and predictable keyboard shortcuts.
- Layer-shell support for panels, OSDs and desktop-shell surfaces.
- XWayland support for legacy X11 apps after the basic Wayland session is stable.
- Output hotplug and display mode handling.
- Screenshots/screencopy and presentation-time support as needed for portals and diagnostics.
- Graceful handling of client crashes, GPU reset, missing optional services and compositor exit.

Do not advertise unsupported Wayland protocols. Publish only protocols that are implemented and tested.

### 2.3 Desktop shell and UI toolkit

**Use Rust with GTK4 bindings (`gtk4-rs`) for shell and settings UI.** Use GTK4 Layer Shell bindings/library for panels, notification surfaces and anchored quick panels. Debian 13 provides the GTK4 layer-shell development/runtime packages.

Why this choice:

- It avoids Electron and its bundled browser runtime.
- It provides mature accessibility, text input, CSS styling, internationalization and widget behavior.
- GTK4 is already common in Linux application ecosystems.
- The layer-shell protocol is designed for desktop components such as panels and notifications.

Keep the UI lean: do not pull in libadwaita or additional UI frameworks unless a concrete feature requires them. Use GTK CSS and reusable Lumen widgets for the original appearance.

The compositor must implement the layer-shell protocol needed by our shell. A GTK panel using layer-shell will not work correctly on a compositor that does not advertise and implement that protocol.

Initial shell process:

- One panel process with taskbar, launcher button, clock and tray area.
- Start menu as a separate layer-shell surface/window.
- Quick settings as a separate layer-shell surface/window.
- Overview as a separate compositor-controlled view or shell surface.
- Use D-Bus or a documented local IPC interface to request compositor actions.
- Avoid polling every few milliseconds. Subscribe to events and refresh only when data changes.

Visual direction:

- Original dark/light design, restrained rounded corners, consistent spacing and typography.
- Motion duration generally 120–220 ms; respect reduced-motion and low-power settings.
- No mandatory blur, heavy shadows, continuously animated backgrounds or large transparency layers.
- Prefer subtle opacity and solid/translucent surfaces over expensive backdrop blur.
- Use native resolution and logical scaling correctly; don't hardcode 1920×1080.

### 2.4 Shell ↔ compositor communication

Define a versioned Lumen IPC contract before adding many features.

- Use a local Unix-domain socket with strict user ownership and permissions for compositor commands/events, or D-Bus if the API is naturally service-oriented. Choose one primary mechanism and document it; do not create two competing control APIs.
- Use typed Rust request/response structures and version the protocol.
- Validate every message and handle a disconnected shell gracefully.
- Never expose an unauthenticated control socket to other users.
- Required actions: list windows, focus window, move/resize window, close window, change workspace, launch overview, change layout and query outputs.

### 2.5 System integration: reuse mature Linux services

Do not build replacements for these services in the first release:

| Function | Integrate with |
|---|---|
| User authentication | PAM through the installed display/login manager |
| Device/session access | libseat with the available seat backend; detect seatd/elogind/logind |
| Networking | NetworkManager over D-Bus when installed; otherwise show a clear unsupported state |
| Audio | Existing PipeWire/WirePlumber or PulseAudio-compatible service |
| Bluetooth | BlueZ over D-Bus |
| Battery and power | UPower where available; sysfs fallback only where safe |
| Privileged actions | Existing polkit service and a compatible authentication agent |
| Screen sharing/portals | xdg-desktop-portal plus a compatible backend, configured only after validation |
| File browsing | Use the installed file manager (Thunar on the initial test system) |
| Legacy apps | XWayland, optional and packaged as a recommended dependency |
| Session bus | Existing D-Bus user/session bus; do not start duplicate buses blindly |

For missing services, show a useful message instead of crashing or pretending the toggle works. Do not run shell commands by interpolating user-provided strings. Prefer D-Bus APIs; use safe argument arrays for unavoidable subprocess calls.

### 2.6 Login and session management

The first release must **not** install or replace a display manager.

- Provide `/usr/share/wayland-sessions/lumen.desktop` only when the session reaches a safe native test stage.
- Keep the current XFCE session entry untouched.
- Detect the current display manager and init system; do not assume LightDM, SDDM, GDM, systemd or runit.
- The session launcher should set the standard Wayland desktop environment variables, start only required Lumen processes, and terminate child processes cleanly when the session ends.
- For development, launch the compositor in nested X11 mode from the existing XFCE session.
- Later, an optional Lumen-themed greeter may be built on greetd or another established login manager, but it must continue using PAM. This is a separate milestone and must never be enabled automatically.

A visually custom login screen is acceptable later. A custom authentication database, password manager, PAM replacement or root-running greeter written from scratch is not.

### 2.7 Plugin architecture

Do not load arbitrary Rust `.so` libraries into the shell or compositor. That creates ABI fragility and lets a plugin crash the desktop.

First plugin design:

- Separate user-level plugin processes.
- A TOML manifest with plugin id, name, version, entry point, minimum Lumen API version and declared permissions.
- JSON messages over a private Unix socket.
- Explicit permissions for reading selected settings, showing a panel widget, sending notifications or launching an application.
- Plugin crash isolation, startup timeout, rate limits, logs and easy disable/uninstall.
- No root permissions and no direct compositor memory access.

Consider WASM sandboxing only after the basic plugin API is stable and measured. Do not add a heavy plugin runtime to the initial install.

---

## 3. Performance targets and measurement

The target is a responsive desktop on 2 GB RAM, not a feature-heavy desktop that merely launches.

### Design rules

- No Electron, Chromium embedding, Java runtime or always-running web server for the desktop shell.
- No Vulkan requirement.
- Keep GTK widgets/process count modest; do not launch a process for every widget.
- No busy polling. Use event-driven D-Bus/Wayland/IPC subscriptions.
- No continuous animation when nothing is moving.
- Lazy-load application icons, search results and thumbnails.
- Limit thumbnail caches and provide a low-memory mode.
- Keep compositor and shell responsive when optional services are unavailable.
- Provide a reduced-effects mode: no blur, shorter/no transitions and less animation.
- Build with release optimizations, but don't choose LTO/codegen settings that make CI or the target machine exhaust memory.

### Measure; do not guess

Record baseline system memory and idle CPU before Lumen starts. Then record the same measurements with the compositor and shell running. Report RSS/PSS if available, idle CPU, startup time, frame pacing and logs.

Provisional targets (targets, not claims):

- Compositor + shell at idle: aim for no more than roughly 250 MiB combined RSS on the target laptop; if GTK4 or graphics drivers exceed this, measure and redesign before adding features.
- Idle CPU: close to zero when no work is happening.
- Animations: remain responsive without blocking clicks or keyboard input; aim for stable 30–60 FPS depending on GPU/resolution.
- Memory pressure: graceful low-memory behavior; no unbounded icon, thumbnail or notification caches.
- Startup: report measured time from session start to usable panel; optimize after measuring.

Use `hyperfine` only if installed; otherwise use simple shell timing. For process measurements use tools already installed (`ps`, `/usr/bin/time`, `top`, `htop`, `smem` if available). Do not add dependencies merely to collect a one-time metric.

---

## 4. Debian development dependencies

Before installing anything, inspect the machine:

```bash
cat /etc/os-release
uname -m
lscpu
free -h
lspci -nnk | grep -A3 -Ei 'VGA|3D|Display'
ls -l /dev/dri 2>/dev/null || true
printf 'Init: '; ps -p 1 -o comm=
printf 'Session: %s\n' "$XDG_CURRENT_DESKTOP"
printf 'Display manager: '; systemctl status display-manager 2>/dev/null | head -n 2 || true
```

If a command is missing, say so; do not install a large diagnostic suite automatically.

On Debian 13, ask the user before installing development packages. A likely starting set is:

```bash
sudo nala update
sudo nala install build-essential pkg-config git curl ca-certificates \
  libwayland-dev wayland-protocols libxkbcommon-dev \
  libinput-dev libudev-dev libgbm-dev libdrm-dev libseat-dev \
  libegl-dev libgles2-mesa-dev libpixman-1-dev \
  libgtk-4-dev libgtk4-layer-shell-dev \
  xwayland dbus-user-session
```

Package names and availability must be confirmed against the actual Debian 13 repositories before running the full command. Omit optional packages that are not needed by the selected Smithay features. Do not install a replacement display manager, seat daemon or init system as part of this step.

Install the Rust stable toolchain using the official rustup instructions if it is not already installed. Do not run a downloaded installer as root. Verify:

```bash
rustc --version
cargo --version
rustup show active-toolchain
```

Use the stable toolchain and commit `Cargo.lock`. Pin direct dependencies and avoid unreviewed automatic major-version upgrades.

---

## 5. Build and delivery strategy

### Build on GitHub Actions where possible

The 2 GB laptop should primarily install and test prebuilt packages, not compile the full desktop. Add CI on Debian 13 (amd64) that:

1. Installs build dependencies.
2. Installs a pinned Rust stable toolchain.
3. Runs `cargo fmt --check`.
4. Runs `cargo clippy --workspace --all-targets -- -D warnings` (fix justified warnings; do not silence broadly).
5. Runs `cargo test --workspace`.
6. Builds optimized binaries.
7. Builds an amd64 `.deb` package.
8. Uploads the `.deb` as a GitHub Actions artifact.
9. Does not publish a GitHub Release or push code unless the user explicitly asks.

Use the simplest reliable Debian packaging approach. `cargo-deb` is acceptable for an early internal test package. Move to Debian `debhelper`/`dh-cargo` packaging when maintainer scripts, dependency substitution, multi-binary packaging or policy compliance require it.

The first `.deb` should contain only Lumen-owned files:

- `/usr/bin/lumen-compositor`
- `/usr/bin/lumen-shell`
- `/usr/bin/lumen-session`
- `/usr/share/applications/` desktop entry for Lumen Settings, when implemented
- `/usr/share/wayland-sessions/lumen.desktop` only for a tested native session
- `/usr/share/lumen/` default themes/assets
- documentation and licenses

Declare real runtime dependencies. Do not bundle duplicate copies of system GTK, Mesa, Wayland, GLib or other shared libraries into the `.deb`.

Package maintainer scripts must not enable services, replace the login manager, alter PAM files, change default sessions, modify user files, or remove XFCE.

### Safe installation test

Before installation:

```bash
ls -lh ./lumen-desktop_*_amd64.deb
sha256sum ./lumen-desktop_*_amd64.deb
```

Inspect package metadata:

```bash
dpkg-deb -I ./lumen-desktop_*_amd64.deb
```

After the package has been reviewed and the user approves installation:

```bash
sudo nala install ./lumen-desktop_VERSION_amd64.deb
```

Use the actual generated filename. Do not use a guessed version number.

Initially test the nested compositor from the existing XFCE desktop. Do not log out into the native Lumen session until the nested test passes and a recovery path is documented.

Uninstall path:

```bash
sudo nala remove lumen-desktop
```

Use the actual package name reported by `dpkg-deb -I`. Removing Lumen must leave XFCE and the existing login manager intact.

---

## 6. Milestones and release gates

Do these in order. Do not skip ahead because a visual mockup looks impressive.

### M0 — Environment inspection and project scaffold

Deliver:

- A short hardware/system report: Debian version, architecture, init system, display manager, GPU/driver, session type, available RAM and disk space.
- A Rust workspace that builds on Debian 13.
- README, architecture notes, test plan and an initial CI workflow.
- A list of verified packages and missing dependencies.

Acceptance:

- XFCE untouched.
- No system configuration changed.
- `cargo check --workspace` succeeds in CI.

### M1 — Nested Wayland compositor proof of concept

Deliver:

- A small Smithay compositor that launches as a nested X11 window from XFCE.
- It can display at least one ordinary Wayland client window.
- Basic pointer and keyboard input works.
- Basic focus, move, resize and close operations work.
- A `--backend x11` or similarly explicit development mode.
- A useful `--version` and `--help` output.

Acceptance:

- Tested from the user's existing XFCE session.
- Does not need root.
- Does not take over the physical display or TTY.
- Logs identify the backend and renderer.
- Failed startup exits cleanly with an actionable error.

### M2 — Basic Lumen shell

Deliver:

- A GTK4 Rust panel using the layer-shell protocol.
- Original taskbar design, app launcher button and clock.
- Start menu that reads `.desktop` applications and launches them correctly.
- Basic theme and responsive layout.
- Compositor and shell communicate through the documented IPC.

Acceptance:

- The compositor advertises the required layer-shell protocol.
- Panel stays anchored and does not cover maximized application content incorrectly.
- Keyboard navigation works in the launcher.
- Shell can be restarted without restarting the compositor.
- No fake buttons: every visible control either works or is clearly disabled/labeled unfinished.

### M3 — Essential window management

Deliver:

- Focus and stacking rules.
- Maximize, minimize, fullscreen, move and resize.
- Close-window action.
- At least two workspaces.
- Alt+Tab/task switcher and core keyboard shortcuts.
- Window snapping, first simple version.

Acceptance:

- Tested with GTK, terminal and at least one XWayland application where possible.
- Multiple windows do not lose focus or become inaccessible.
- Keyboard shortcuts do not conflict with common application shortcuts without documentation.

### M4 — System integration

Deliver real integrations for available services:

- Audio output and volume control.
- NetworkManager Wi-Fi status and connection controls.
- Bluetooth status and controls through BlueZ.
- Battery and power status through UPower where available.
- Brightness control only when supported by the hardware and permissions.
- Notifications, polkit authentication agent and portal configuration.

Acceptance:

- Missing services produce a clear unavailable state.
- No controls pretend to succeed.
- Authentication prompts use existing PAM/polkit infrastructure.
- D-Bus errors and service restarts are handled.

### M5 — Overview, quick settings and settings app

Deliver:

- Window overview with workspace navigation.
- Quick settings panel.
- Searchable settings application.
- Light, dark and system theme options.
- Display scaling and keyboard shortcut settings.
- Reduced-motion and low-memory settings.

Acceptance:

- Settings persist under `~/.config/lumen/` or the correct XDG config path.
- Malformed config falls back safely and is not destructive.
- UI remains usable at the target machine's actual screen resolution.

### M6 — Native session and installable Debian package

Deliver:

- Native DRM/udev backend using libseat where supported.
- A Lumen Wayland session desktop file.
- A versioned amd64 `.deb` with runtime dependencies.
- Upgrade and uninstall tests.
- A short recovery guide showing how to return to XFCE.

Acceptance:

- Native session tested only after nested mode is stable.
- Existing display manager remains installed and unchanged.
- XFCE remains selectable.
- Uninstall restores the pre-Lumen state except for user data deliberately retained under Lumen's own config directory.

### M7 — Polish and extension ecosystem

Deliver:

- Smooth transitions, consistent spacing, icons and visual states.
- Accessibility and keyboard-only operation.
- Plugin API with isolated processes and permissions.
- Crash recovery and structured logs.
- Optional custom greeter based on an established PAM login manager.
- Localization infrastructure for Uzbek Latin, Russian and English.

Acceptance:

- No plugin can gain root access or crash the compositor by design.
- Plugins can be disabled without removing the desktop.
- Reduced-motion mode is respected everywhere.
- Performance measurements are published with the release.

---

## 7. Testing checklist

At every milestone, run the relevant subset:

- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo build --release --workspace`
- Launch nested mode from XFCE.
- Launch a terminal and a basic GTK Wayland app.
- Check keyboard, mouse, focus, window movement, close and resize.
- Test missing optional services.
- Check logs for panics, repeated warnings and busy polling.
- Measure idle RSS and CPU.
- Confirm XFCE can still be selected and launched.
- Inspect the `.deb` contents before installation.

Add tests for any bug fixed. Never merely say “fixed” without reproducing the original issue or adding a regression test where possible.

---

## 8. Instructions to Nemotron 3.5 Lightning / the coding agent

You are the senior Linux desktop engineer implementing Lumen. You have permission to inspect and modify files **inside the project directory only**. You may run safe, read-only inspection commands. Ask before installing OS packages, using sudo, changing system configuration, replacing services, or modifying anything outside the project directory.

Work like a careful systems engineer, not a code generator:

1. Read this entire specification before changing files.
2. Inspect the current repository and system. Do not assume the init system, display manager, GPU, driver, session manager or available system services.
3. Verify current Smithay APIs and Debian 13 package names from official documentation. Do not invent crate features, protocol interfaces or dependencies.
4. Start with M0. Then implement M1. Do not attempt M2–M7 until the previous milestone passes its acceptance tests.
5. Use real, compiling Rust code. Do not create placeholder functions that report success, hardcoded fake system state, empty event handlers or nonfunctional buttons.
6. Before adding a dependency, explain what it does and why it is needed. Prefer mature, small dependencies.
7. Keep `Cargo.lock` committed. Pin the working Smithay version and avoid unreviewed upgrades.
8. Keep code formatted, documented and divided into clear modules. Use typed errors; do not hide errors with `.unwrap()` in runtime paths.
9. Keep the project buildable after each small change. Run formatting, tests, clippy and the relevant build after each milestone.
10. When a build fails, diagnose the first root error before changing unrelated code. Do not randomly change versions until it compiles.
11. Never use `sudo` or modify the host system unless the user explicitly approves the exact action.
12. Never replace XFCE, its session files, the current display manager, PAM, the init system, or boot configuration.
13. Build first for the nested X11 backend. Do not start the native DRM session until M1 and M2 have been tested.
14. Generate the `.deb` through CI or a clean Debian 13 build environment. Do not exhaust the 2 GB laptop by compiling everything locally.
15. Maintain `PLAN.md` with completed work, exact test results, known bugs and the next single task.
16. Do not claim full Windows 11 feature parity. Be exact about what is implemented and what is not.
17. If a requirement is too large, split it into a testable milestone and implement the smallest complete slice. Do not ask the user broad design questions; use sensible defaults and ask only when a decision is genuinely irreversible or required.

### First task — do this now

Implement **M0 only**, then start M1 if M0 is fully complete and the verified dependencies are available without changing the host system.

At the end, report in simple language:

- What files were created.
- What actually builds.
- Which commands/tests passed and failed.
- What dependencies are still missing.
- Whether the project can safely launch nested inside XFCE yet.
- The exact next step.

Do not produce a fake `.deb` just to satisfy the request. A package is ready only when it contains working binaries and has been inspected.

---

## 9. Useful official references

- NVIDIA Nemotron 3.5 Lightning model card: https://build.nvidia.com/nvidia/nemotron-3.5-lightning-30b-a3b/modelcard
- Smithay crate documentation: https://docs.rs/smithay/latest/smithay/
- Smithay backend documentation: https://docs.rs/smithay/latest/smithay/backend/
- Smithay Anvil example and build notes: https://github.com/Smithay/smithay/tree/master/anvil
- GTK4 Layer Shell project: https://github.com/wmww/gtk4-layer-shell
- Debian 13 `greetd` package information (reference only; do not install/enable automatically): https://packages.debian.org/trixie/greetd
- Debian 13 GTK4 Layer Shell development package: https://packages.debian.org/trixie/libgtk4-layer-shell-dev

**Important model note:** Nemotron 3.5 Lightning is a hosted coding/reasoning model in this workflow, not the desktop runtime. Its 30B total / 3B active parameter design does not mean the desktop itself needs a 30B model or that only 3B parameters consume resources on every inference setup. The resulting Lumen desktop must run without any AI model, internet connection or AI service.
