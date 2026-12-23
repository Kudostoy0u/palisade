//! What stands on the island, by mesh: count, harvest hp, solid, size.
use pal_core::*;
fn main() {
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg); let w = pal_world::generate(1, &reg); let mut m: std::collections::BTreeMap<&str, (u32, f32, u32, bool)> = Default::default();
    let pre = std::env::args().nth(1).unwrap_or("clutter/".into());
    for o in &w.objects { let n = reg.asset(o.mesh).name.as_str(); if n.starts_with(&pre) { let e = m.entry(n).or_default(); e.0 += 1; if let Some(h) = o.harvest { e.1 = h.hp; e.2 = h.yield_ as u32 } e.3 = o.solid } }
    for (n, (c, hp, y, s)) in m { let a = reg.asset(reg.id(n)); println!("{n:32} {c:5}  hp {hp:4} yield {y:3} solid {s:5} box {:.2} .. {:.2} shapes {}", a.min, a.max, a.shapes.len()) }
    let k = |k: LootKind| w.loot.iter().filter(|l| l.kind == k).count(); println!("loot: floor {}, chest {}, ammo {}", k(LootKind::Floor), k(LootKind::Chest), k(LootKind::AmmoBox));
}
