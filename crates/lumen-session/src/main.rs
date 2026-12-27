//! Lumen session — Session startup and environment setup.
//!
//! Milestone M6 will implement the native session launcher.
//! This is the M0 scaffold.

use lumen_common::{PROJECT_NAME, VERSION};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} session {}", PROJECT_NAME, VERSION);
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Usage: lumen-session [--version] [--help]");
        return;
    }

    println!("{} session {} — M0 scaffold", PROJECT_NAME, VERSION);
    println!("Session launcher not yet implemented. See PLAN.md for milestones.");
}
