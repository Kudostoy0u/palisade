//! No start without a way out: from where a truck or buggy stands at the start of a match one can drive to the rest of the island.
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{bot::DriveMap, *};
use std::{collections::BTreeMap, sync::Arc};

/// Matches looked at: where vehicles stand varies with them, the island does not.
const MATCHES: std::ops::RangeInclusive<u64> = 1..=24;

#[test] fn no_start_without_a_way_out() {
    let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = Arc::new(pal_world::generate(1, &r)); let mut s = Sim::new(w.clone(), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; let map = DriveMap::build(&s);
    let goals: Vec<Vec3> = w.pois.iter().map(|p| vec3(p.pos.x, s.phys.ground(p.pos.x, p.pos.y), p.pos.y)).filter(|p| s.water_level(p.x, p.z).is_none()).collect();
    // every start once, with the matches it is used in and how many named places can be reached from it
    let mut all: BTreeMap<[i32; 3], (VehicleKind, Vec3, Vec<u64>, usize)> = BTreeMap::new(); for m in MATCHES { for a in spawn::plan(m, &s, &r).into_iter().filter(|a| !matches!(a.kind, VehicleKind::Skiff | VehicleKind::Plane)) { all.entry([a.pos.x as i32, a.pos.z as i32, a.kind as i32]).or_insert_with(|| (a.kind, a.pos, vec![], goals.iter().filter(|g| map.reaches(a.pos, **g)).count())).2.push(m) } }
    let best = all.values().map(|a| a.3).max().unwrap_or(0); let shut: Vec<_> = all.values().filter(|a| a.3 * 2 < best).collect(); println!("{} starts in {} matches, the best reaches {best} of {} places, {} are shut in", all.len(), MATCHES.count(), goals.len(), shut.len());
    for (kind, p, m, n) in &shut { let near = w.pois.iter().min_by(|a, b| a.pos.distance(vec2(p.x, p.z)).total_cmp(&b.pos.distance(vec2(p.x, p.z)))).map_or("nowhere", |p| p.name.as_str()); println!("  {kind:?} at [{:.0}, {:.0}, {:.0}] near {near}: reaches {n} places, part {} of the island, matches {m:?}", p.x, p.y, p.z, map.part_at(*p)) }
    assert!(best * 10 >= goals.len() * 8, "the island falls apart: {best} of {} places", goals.len()); assert!(shut.is_empty(), "{} starts are shut in", shut.len());
}
