//! The Shoals: a hand-directed island. `generate` = plan (places, roads, buildings) -> buildings assembled -> dressing (paths from real doors, lamps, planting) -> terrain shaped around all of it -> props -> scatter -> map.
//!
//! **Start with** [`Site`](plan::Site) (one place being laid out: roads, houses, props, loot), [`Plan`](plan::Plan) (the whole drawing),
//! [`Generated`] (the finished island). The places are in `places/`, one file for each region.
//!
//! **Not here:** meshes (pal_props), what happens to the things during a match (pal_living, pal_sandbox), heights patched after the plan: the ground
//! is shaped around it.
pub mod biome;
pub mod building;
mod dam;
pub mod debug;
pub mod dress; pub mod floors;
pub mod halls;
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
pub fn register(reg: &mut MeshRegistry) { place::register(reg); dam::register(reg); places::landmarks::register(reg) }
/// The one island of the game. The match seed never reaches this crate: what lies in a locker, the Courier's route, the Squall and the bots come from it elsewhere.
/// `generate` with another seed keeps the land and varies buildings, plants, dressing and loot spots; only tests and tools do that.
pub const ISLAND_SEED: u64 = 1;
/// Where everybody waits for the Courier, by name: the order of the regions must never move it.
pub const LOBBY: &str = "The Slipway";
/// Sorted indices into `world.objects` of everything that stands or hangs inside a house: furniture, fittings, room linings, whatever was added after `generate` too. Not the house itself.
/// "Inside" = above a kit floor and under a kit floor or roof of the same 5 m cell, so it also works on a world read from a cache.
pub fn indoor_objects(w: &WorldData, reg: &MeshRegistry) -> Vec<u32> {
    let part = |o: &WorldObject| reg.asset(o.mesh).name.strip_prefix("kit/").and_then(|n| n.split_once('/')).map(|(_, p)| p.split('.').next().unwrap_or(p)); let cell = |p: Vec3| ((p.x / 5.0).floor() as i32, (p.z / 5.0).floor() as i32);
    let mut at: std::collections::HashMap<(i32, i32), Vec<(f32, bool)>> = Default::default(); // height, can be stood on
    for o in &w.objects { if let Some(p) = part(o) { let floor = matches!(p, "floor" | "floor_stairwell" | "foundation"); if floor || p.starts_with("roof_flat") || p.starts_with("roof_slope") || p.starts_with("gable_end") { at.entry(cell(o.pos)).or_default().push((o.pos.y, floor)) } } }
    w.objects.iter().enumerate().filter(|(_, o)| part(o).is_none_or(|p| p.starts_with("lining_")) && { let p = o.pos; // a lining sits on the cell edge: ask the cell it faces
        let p = if part(o).is_some() { p + o.rot * vec3(0.0, 0.0, 1.0) } else { p }; at.get(&cell(p)).is_some_and(|v| v.iter().any(|(y, floor)| *floor && (-0.3..3.95).contains(&(p.y - y)) && v.iter().any(|(t, _)| (3.4..4.6).contains(&(t - y))))) }).map(|(i, _)| i as u32).collect() }
/// Everything `generate` knows: the island plus the plan it came from and, per building, rooms, doors with hinges, and furniture indices into `world.objects`.
pub struct Generated { pub world: WorldData, pub timing: Timing, pub plan: plan::Plan, pub buildings: Vec<building::BldInfo>, /// every mesh name the island asked for and `reg` does not know, sorted
    pub missing: Vec<String>, /// the big halls that `halls` furnished
    pub halls: Vec<halls::Bay> }
/// Deterministic island. `reg` must already contain props/kit meshes; missing names are skipped with a warning.
pub fn generate(seed: u64, reg: &MeshRegistry) -> WorldData { generate_timed(seed, reg).0 }
/// As `generate`, also returning stage timings and the plan it was built from (debug tools, tests).
pub fn generate_timed(seed: u64, reg: &MeshRegistry) -> (WorldData, Timing, plan::Plan) { let g = generate_full(seed, reg); (g.world, g.timing, g.plan) }
/// As `generate`, with doors, rooms and plan for systems that bring places to life.
pub fn generate_full(seed: u64, reg: &MeshRegistry) -> Generated { generate_layout(seed, reg, places::NEW_ON) }
/// As `generate_full`, with the new version of exactly the regions named in `on` (keys of `places::NEW`), for previews and tests.
pub fn generate_layout(seed: u64, reg: &MeshRegistry, on: &[&str]) -> Generated {
    let mut tm = Timing::default(); let mut t0 = std::time::Instant::now(); let mut lap = |n: &'static str| { tm.0.push((n, t0.elapsed().as_secs_f32() * 1000.0)); t0 = std::time::Instant::now() };
    let mut plan = pois::author_with(seed, on); for q in &mut plan.props { if q.r == 0.0 && places::regional(&q.mesh) { if let Some(i) = reg.get(&q.mesh) { let a = reg.asset(i); q.r = a.max.x.max(a.max.z).max(-a.min.x).max(-a.min.z).max(0.1) } } } for f in &mut plan.crops { let h = f.kind.full(); f.height = if h > 1.0 { h } else { f.height.min(h) } } /* S15: whoever stands shows above every tall crop except Crop::Maze, whoever crouches is hidden, whatever height a place asks for; patches also leave bare strips below their own scale */ plan.crops.retain(|f| reg.get(&format!("nature/crop_{}_a", f.kind.mesh())).is_some()); /* no plant mesh, no planted look */ lap("plan");
    let mut out = out::Out::new(reg); let mut infos = building::assemble_info(&plan.blds, &mut out); lap("buildings");
    let keep = dress::dress(&mut plan, &infos, seed); let paths = std::mem::take(&mut plan.paths); plan.roads.extend(paths);
    { // planting made way for paths that came later
        let ways: Vec<(Vec<Vec2>, f32)> = plan.roads.iter().map(|r| (terrain::road_line(r), r.half + 0.35)).collect(); let plant = |m: &str| m.strip_prefix("nature/").is_some_and(|n| veg::class(m).is_some() && !["rock", "cliff", "log", "stump", "crop"].iter().any(|k| n.starts_with(k)));
        plan.props.retain(|q| !plant(&q.mesh) || !ways.iter().any(|(l, h)| l.windows(2).any(|w| terrain::seg_dist(q.p, w[0], w[1]).0 < *h))) }
    place::kerbside(&mut plan); lap("dressing");
    let mut g = terrain::build(seed, &plan); lap("terrain");
    let placed = out.objs.len(); place::props(&plan, &g, &mut out); place::crops(&plan, &g, &mut out); lap("props");
    let halls = halls::furnish(&mut out, &infos.iter().flat_map(|b| b.rooms.iter().map(|r| r.anchor)).collect::<Vec<_>>(), placed); lap("halls");
    let mut occ = Occ::new(); for (k, r) in g.road.iter().enumerate() { let (i, j) = (k % terrain::NV, k / terrain::NV); if *r > 40 && i < 2048 && j < 2048 { occ.m[j * 2048 + i] |= ROAD } }
    for p in &plan.pads { occ.mark_rect(p.c - p.half, p.c + p.half, YARD) } for (c, r) in &plan.clear { occ.mark_disc(*c, *r, YARD) }
    for b in &plan.blds { let (lo, hi) = b.rect(); occ.mark_rect(lo - 1.0, hi + 1.0, SOLID) } for o in &out.objs { occ.mark_obj(o, reg, 0.3, SOLID) } for l in &out.loot { occ.mark_disc(vec2(l.pos.x, l.pos.z), 1.0, SOLID) }
    for (a, b, r) in &keep { let n = (a.distance(*b) / 0.8).ceil() as i32; for k in 0..=n { occ.mark_disc(a.lerp(*b, k as f32 / n.max(1) as f32), r + 0.4, SOLID) } } for (a, b) in &plan.decks { occ.mark_rect(*a - 2.0, *b + 2.0, SOLID) } for r in &plan.ramps { for k in 0..=20 { occ.mark_disc(r.0.lerp(r.1, k as f32 / 20.0), 4.0, SOLID) } } lap("occupancy");
    place::finds(seed, &plan, &g, &mut occ, &mut out); lap("finds");
    veg::scatter(seed, &g, &plan, &mut occ, &mut out); lap("vegetation");
    place::settle_loot(&g, &mut infos, &mut out); places::bonded::choose(&mut out.loot); places::littles::lay_tables(&mut out.objs, reg, seed); lap("loot settled");
    let slabs = place::edges(&plan, &g, &mut out); terrain::under_flags(&mut g, &slabs); place::road_wear(&plan, &g, &mut out); place::power_lines(&g, &mut out); lap("edges");
    { let walls: Vec<(Vec2, Vec2)> = plan.blds.iter().filter(|b| b.usage != building::Use::Ruin && !b.piles).map(|b| b.rect()).collect();
        let trees: Vec<(Vec2, f32)> = out.objs.iter().filter_map(|o| { let n = &reg.asset(o.mesh).name; (veg::class(n) == Some(veg::Class::Tree) && n.starts_with("nature/")).then(|| (vec2(o.pos.x, o.pos.z), o.scale * if n.ends_with("_old") { 3.6 } else if n.contains("palm") || n.ends_with("_young") { 1.3 } else { 2.3 })) }).collect(); terrain::worn(&mut g, &walls, &trees) } lap("wear");
    floors::clear_grass(&mut g, &out.objs, reg); lap("floors");
    let map = map::paint(&g, &plan, &out.objs, reg); lap("map");
    if !out.missing.is_empty() { eprintln!("pal_world: {} mesh names missing ({} objects skipped), e.g. {:?}", out.missing.len(), out.missing.values().sum::<u32>(), out.missing.keys().take(8).collect::<Vec<_>>()) }
    let lobby = plan.pois.iter().find(|p| p.name == LOBBY).or_else(|| plan.pois.iter().find(|p| p.named)).map_or(Vec3::ZERO, |p| vec3(p.pos.x, g.h(p.pos), p.pos.y));
    Generated { world: WorldData { terrain: g.t, objects: out.objs, loot: out.loot, pois: plan.pois.clone(), water: g.water, map, lobby }, timing: tm, plan, buildings: infos, missing: out.missing.into_keys().collect(), halls }
}
