//! Lumen shell — GTK4 panel, start menu, overview and quick settings.
//!
//! Milestone M2 will implement the panel and layer-shell surfaces.
//! This is the M0 scaffold.

use lumen_common::{PROJECT_NAME, VERSION};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} shell {}", PROJECT_NAME, VERSION);
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Usage: lumen-shell [--version] [--help]");
        return;
    }

    println!("{} shell {} — M0 scaffold", PROJECT_NAME, VERSION);
    println!("Shell not yet implemented. See PLAN.md for milestones.");
}
