//! Lumen session — Session startup and environment setup.
//!
//! Launches the Lumen compositor and waits for it to exit.
//! Currently uses the nested (winit) backend; native DRM backend is M6.

use std::process::Command;

use lumen_common::{PROJECT_NAME, VERSION};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} session {}", PROJECT_NAME, VERSION);
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Usage: lumen-session [--version] [--help]");
        println!();
        println!("Starts the Lumen desktop session (compositor + shell).");
        return;
    }

    println!("{} session {} starting", PROJECT_NAME, VERSION);

    // Set up the Wayland display name.
    let wayland_display =
        std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "lumen-0".to_string());
    std::env::set_var("WAYLAND_DISPLAY", &wayland_display);

    // Set desktop environment variables.
    std::env::set_var("XDG_CURRENT_DESKTOP", "Lumen");
    std::env::set_var("XDG_SESSION_DESKTOP", "lumen");
    std::env::set_var("XDG_SESSION_TYPE", "wayland");

    // Launch the compositor.
    let mut compositor = match Command::new("lumen-compositor").spawn() {
        Ok(child) => child,
        Err(e) => {
            eprintln!("Failed to start lumen-compositor: {e}");
            std::process::exit(1);
        }
    };

    // Wait for the compositor to exit.
    let status = compositor.wait();
    match status {
        Ok(s) => {
            if !s.success() {
                eprintln!("lumen-compositor exited with status: {s}");
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("Error waiting for lumen-compositor: {e}");
            std::process::exit(1);
        }
    }

    println!("{} session ended", PROJECT_NAME);
}
