# Lumen — Agent Rules

Read `Lumen_Desktop_Nemotron_Build_Spec.md` for the full specification.

## Safety (non-negotiable)

1. Never remove, overwrite, or disable XFCE.
2. Never replace the current display manager or login manager automatically.
3. Never change the default boot target, init system, PAM config, `/etc/fstab`, kernel, or bootloader.
4. Never run the compositor as root. Use libseat/seat management.
5. Never invent a new password database or authentication protocol. Use PAM.
6. Never run destructive shell commands, recursive deletes, system-wide cleanup, or broad permission changes without explaining and receiving explicit approval.
7. Never edit the user's existing XFCE configuration. Store Lumen settings under its own XDG config directory.
8. Package installation must be reversible. The first `.deb` must not change the active login session or make Lumen the default.
9. Do not claim a feature works unless it was built and tested. Mark mockups, stubs, unsupported protocols, and untested hardware paths.
10. Do not copy Windows 11 proprietary assets, icons, sounds, branding, or code.

## Engineering rules

1. Read the full specification before changing files.
2. Inspect the current repository and system. Do not assume init system, display manager, GPU, driver, or available services.
3. Verify current Smithay APIs and Debian 13 package names from official documentation. Do not invent crate features, protocol interfaces, or dependencies.
4. Start with M0, then M1. Do not attempt M2–M7 until the previous milestone passes acceptance.
5. Use real, compiling Rust code. No placeholder functions, fake system state, empty event handlers, or nonfunctional buttons.
6. Before adding a dependency, explain what it does and why it is needed. Prefer mature, small dependencies.
7. Keep `Cargo.lock` committed. Pin the working Smithay version and avoid unreviewed upgrades.
8. Keep code formatted, documented, and divided into clear modules. Use typed errors; do not hide errors with `.unwrap()` in runtime paths.
9. Keep the project buildable after each small change. Run formatting, tests, clippy and the relevant build after each milestone.
10. When a build fails, diagnose the first root error before changing unrelated code.
11. Never use `sudo` or modify the host system unless the user explicitly approves the exact action.
12. Build first for the nested X11 backend. Do not start the native DRM session until M1 and M2 are tested.
13. Generate the `.deb` through CI or a clean Debian 13 build environment.
14. Maintain `PLAN.md` with completed work, exact test results, known bugs, and the next single task.
15. Do not claim full Windows 11 feature parity. Be exact about what is implemented and what is not.
16. If a requirement is too large, split it into a testable milestone and implement the smallest complete slice.

## Technical direction

- Compositor: Rust + Smithay (nested X11 first, DRM/udev later).
- Shell/settings: Rust + GTK4 (gtk4-rs), GTK4 Layer Shell.
- No Electron, Chromium embedding, Java runtime, or always-running web server.
- No Vulkan requirement.
- Plugin architecture: separate user-level processes, TOML manifests, JSON over private Unix socket.
- Store Lumen settings under `~/.config/lumen/` (XDG config path).
- Use mature Linux services (NetworkManager, PipeWire, BlueZ, UPower, polkit, xdg-desktop-portal). Never build replacements.