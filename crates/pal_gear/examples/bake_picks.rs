//! The wardrobe pickaxes: checked, baked, and photographed on the CPU.
//!   tools/remote.sh cargo run --release -p pal_gear --example bake_picks -- [--check] [--draft] [name ...]
//! Without --draft the packs land in shots/hero/, the pictures always in shots/picks/. One that fails does not stop the others.
#[path = "../bake/picks.rs"] mod paint;
use pal_gear::picks::{kit, ALL};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (options, names): (Vec<&String>, Vec<&String>) = args.iter().partition(|a| a.starts_with("--"));
    let check = options.iter().any(|a| *a == "--check");
    let mut failed = vec![];
    for pick in ALL {
        let name = pick.mesh.trim_start_matches("gear/pickaxe_");
        if !names.is_empty() && !names.iter().any(|n| *n == name) { continue }
        if check && std::panic::catch_unwind(|| kit::check(pick)).is_err() { failed.push(name) }
        paint::run(name, pick, paint::recipe(name), if name == "sieve" { 1 } else { 2 }); // only Oddment carries the sieve
    }
    if !failed.is_empty() { eprintln!("outside the rules: {}", failed.join(", ")); std::process::exit(1) }
}
