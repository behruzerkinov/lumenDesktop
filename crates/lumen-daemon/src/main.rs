//! Lumen daemon — Small background integration service.
//!
//! Added only when a real background service is needed (M4+).
//! This is the M0 scaffold.

use lumen_common::{PROJECT_NAME, VERSION};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} daemon {}", PROJECT_NAME, VERSION);
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Usage: lumen-daemon [--version] [--help]");
        return;
    }

    println!("{} daemon {} — M0 scaffold", PROJECT_NAME, VERSION);
    println!("Daemon not yet implemented. See PLAN.md for milestones.");
}
