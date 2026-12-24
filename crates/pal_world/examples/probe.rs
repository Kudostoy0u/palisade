//! Prints terrain heights on a lattice: `cargo run -p pal_world --example probe -- x0 x1 z0 z1 step [more groups of 5]` (authoring aid; terrain only)
use pal_core::*;
use pal_world::*;
fn main() { let a: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let mut plan = pois::author(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64)); if std::env::var_os("NOPADS").is_some() { plan.pads.clear() } let g = terrain::build(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64), &plan);
    for c in a.chunks_exact(5) { println!("\nx {} .. {}  z {} .. {}  step {}", c[0], c[1], c[2], c[3], c[4]); print!("   z\\x"); let mut x = c[0]; while x <= c[1] { print!("{x:6.0}"); x += c[4] } println!(); let mut z = c[2]; while z <= c[3] { print!("{z:6.0}"); let mut x = c[0]; while x <= c[1] { print!("{:6.1}", g.h(vec2(x, z))); x += c[4] } println!(); z += c[4] } } }
