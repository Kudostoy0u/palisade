//! The Shoals: a hand-directed island. `generate` = plan (places, roads, buildings) -> buildings assembled -> dressing (paths from real doors, lamps, planting) -> terrain shaped around all of it -> props -> scatter -> map.
pub mod biome;
pub mod building;
pub mod debug;
pub mod dress;
pub mod map;
pub mod occ;
pub mod out;
pub mod place;
pub mod places;
pub mod plan;
pub mod pois;
#[doc(hidden)]
pub mod proxy;
pub mod terrain;
pub mod veg;
use occ::*;
use pal_core::*;

/// Milliseconds spent per stage, for budgets.
#[derive(Default, Clone, Debug)]
pub struct Timing(pub Vec<(&'static str, f32)>);
/// Meshes this crate makes itself: ragged ground skirts (`world/edge_*`). Call once, next to the other `register` functions, before `generate`; without them the skirts are left out.
pub fn register(reg: &mut MeshRegistry) { place::register(reg) }
/// Everything `generate` knows: the island plus the plan it came from and, per building, rooms, doors with hinges, and furniture indices into `world.objects`.
pub struct Generated { pub world: WorldData, pub timing: Timing, pub plan: plan::Plan, pub buildings: Vec<building::BldInfo> }
/// Deterministic island. `reg` must already contain props/kit meshes; missing names are skipped with a warning.
pub fn generate(seed: u64, reg: &MeshRegistry) -> WorldData { generate_timed(seed, reg).0 }
/// As `generate`, also returning stage timings and the plan it was built from (debug tools, tests).
pub fn generate_timed(seed: u64, reg: &MeshRegistry) -> (WorldData, Timing, plan::Plan) { let g = generate_full(seed, reg); (g.world, g.timing, g.plan) }
/// As `generate`, with doors, rooms and plan for systems that bring places to life.
pub fn generate_full(seed: u64, reg: &MeshRegistry) -> Generated {
    let mut tm = Timing::default(); let mut t0 = std::time::Instant::now(); let mut lap = |n: &'static str| { tm.0.push((n, t0.elapsed().as_secs_f32() * 1000.0)); t0 = std::time::Instant::now() };
    let mut plan = pois::author(seed); for q in &mut plan.props { if q.r == 0.0 && places::regional(&q.mesh) { if let Some(i) = reg.get(&q.mesh) { let a = reg.asset(i); q.r = a.max.x.max(a.max.z).max(-a.min.x).max(-a.min.z).max(0.1) } } } plan.crops.retain(|f| reg.get(&format!("nature/crop_{}_a", f.kind.mesh())).is_some()); /* no plant mesh, no planted look */ lap("plan");
    let mut out = out::Out::new(reg); let infos = building::assemble_info(&plan.blds, &mut out); lap("buildings");
    let keep = dress::dress(&mut plan, &infos, seed); let paths = std::mem::take(&mut plan.paths); plan.roads.extend(paths); lap("dressing");
    let g = terrain::build(seed, &plan); lap("terrain");
    place::props(&plan, &g, &mut out); place::crops(&plan, &g, &mut out); lap("props");
    let mut occ = Occ::new(); for (k, r) in g.road.iter().enumerate() { let (i, j) = (k % terrain::NV, k / terrain::NV); if *r > 40 && i < 2048 && j < 2048 { occ.m[j * 2048 + i] |= ROAD } }
    for p in &plan.pads { occ.mark_rect(p.c - p.half, p.c + p.half, YARD) } for (c, r) in &plan.clear { occ.mark_disc(*c, *r, YARD) }
    for b in &plan.blds { let (lo, hi) = b.rect(); occ.mark_rect(lo - 1.0, hi + 1.0, SOLID) } for o in &out.objs { occ.mark_obj(o, reg, 0.3, SOLID) } for l in &out.loot { occ.mark_disc(vec2(l.pos.x, l.pos.z), 1.0, SOLID) }
    for (a, b, r) in &keep { let n = (a.distance(*b) / 0.8).ceil() as i32; for k in 0..=n { occ.mark_disc(a.lerp(*b, k as f32 / n.max(1) as f32), r + 0.4, SOLID) } } for (a, b) in &plan.decks { occ.mark_rect(*a - 2.0, *b + 2.0, SOLID) } for r in &plan.ramps { for k in 0..=20 { occ.mark_disc(r.0.lerp(r.1, k as f32 / 20.0), 4.0, SOLID) } } lap("occupancy");
    place::finds(seed, &plan, &g, &mut occ, &mut out); lap("finds");
    veg::scatter(seed, &g, &plan, &mut occ, &mut out); lap("vegetation");
    place::settle_loot(&g, &infos, &mut out); lap("loot settled");
    place::edges(&plan, &g, &mut out); lap("edges");
    let map = map::paint(&g, &plan, &out.objs, reg); lap("map");
    if !out.missing.is_empty() { eprintln!("pal_world: {} mesh names missing ({} objects skipped), e.g. {:?}", out.missing.len(), out.missing.values().sum::<u32>(), out.missing.keys().take(8).collect::<Vec<_>>()) }
    let lobby = plan.pois.iter().find(|p| p.named).map_or(Vec3::ZERO, |p| vec3(p.pos.x, g.h(p.pos), p.pos.y));
    Generated { world: WorldData { terrain: g.t, objects: out.objs, loot: out.loot, pois: plan.pois.clone(), water: g.water, map, lobby }, timing: tm, plan, buildings: infos }
}
