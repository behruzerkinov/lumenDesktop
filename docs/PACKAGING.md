# Lumen — Packaging

## Debian packaging

Generate the `.deb` through CI or a clean Debian 13 build environment. Do not
exhaust the 2 GB laptop by compiling everything locally.

### First .deb contents

- `/usr/bin/lumen-compositor`
- `/usr/bin/lumen-shell`
- `/usr/bin/lumen-session`
- `/usr/share/applications/` desktop entry for Lumen Settings (when implemented)
- `/usr/share/wayland-sessions/lumen.desktop` only for a tested native session
- `/usr/share/lumen/` default themes/assets
- Documentation and licenses

### Safety

- Package maintainer scripts must not enable services, replace the login manager,
  alter PAM files, change default sessions, modify user files, or remove XFCE.
- Uninstall must leave XFCE and the existing login manager intact.