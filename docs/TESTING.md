# Lumen — Testing

## Every milestone

- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo build --release --workspace`
- Launch nested mode from XFCE (when available).
- Launch a terminal and a basic GTK Wayland app.
- Check keyboard, mouse, focus, window movement, close and resize.
- Test missing optional services.
- Check logs for panics, repeated warnings and busy polling.
- Measure idle RSS and CPU.
- Confirm XFCE can still be selected and launched.
- Inspect the `.deb` contents before installation.

## Add tests for any bug fixed.

Never merely say "fixed" without reproducing the original issue or adding a
regression test where possible.
