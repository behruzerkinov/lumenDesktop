//! Lumen settings — Configuration application.
//!
//! Milestone M5 will implement the full settings app.
//! This is the M0 scaffold.

use lumen_common::{PROJECT_NAME, VERSION};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} settings {}", PROJECT_NAME, VERSION);
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Usage: lumen-settings [--version] [--help]");
        return;
    }

    println!("{} settings {} — M0 scaffold", PROJECT_NAME, VERSION);
    println!("Settings not yet implemented. See PLAN.md for milestones.");
}
