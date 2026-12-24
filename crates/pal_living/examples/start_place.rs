//! What stands round the start place, and what of it cannot be broken: `cargo run --release -p pal_living --example start_place -- [seed] [metres]`
use pal_core::*;
use pal_living::furnish;
use std::collections::BTreeMap;

fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let (seed, reach) = (a.first().copied().unwrap_or(1.0) as u64, a.get(1).copied().unwrap_or(40.0));
    let mut reg = MeshRegistry::new();
    pal_props::register(&mut reg);
    pal_living::models::register(&mut reg);
    pal_living::shards::register(&mut reg);
    pal_living::trees::register(&mut reg);
    pal_build::register(&mut reg);
    pal_world::proxy::fill(&mut reg);
    let mut w = pal_world::generate(seed, &reg);
    furnish(&mut w, &reg, seed);
    println!("island {seed}, start place {:.1}, {reach} m", w.lobby);
    // (breaks, solid, name) -> how many, nearest, size, hit points
    let mut by: BTreeMap<(bool, bool, String), (u32, f32, Vec3, f32)> = BTreeMap::new();
    for o in &w.objects {
        let d = vec2(o.pos.x - w.lobby.x, o.pos.z - w.lobby.z).length();
        if d > reach {
            continue;
        }
        let m = reg.asset(o.mesh);
        let e = by.entry((o.harvest.is_some(), o.solid, m.name.clone())).or_insert((0, f32::MAX, (m.max - m.min) * o.scale, 0.0));
        e.0 += 1;
        e.1 = e.1.min(d);
        e.3 = o.harvest.map_or(0.0, |h| h.hp);
    }
    for ((breaks, solid, name), (n, near, size, hp)) in &by {
        let kind = if *breaks { "breaks" } else if *solid { "NEVER, solid" } else { "never, no collider" };
        println!("{kind:20} {name:40} x{n:<4} nearest {near:5.1} m, {:.1} x {:.1} x {:.1} m, {hp:.0} hp", size.x, size.y, size.z);
    }
    let total = |b: bool| by.iter().filter(|e| e.0 .0 == b).map(|e| e.1 .0).sum::<u32>();
    println!("{} break, {} never", total(true), total(false));
}
