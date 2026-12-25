//! Whole-island checks on the generated world.
use pal_core::*;
use pal_world::*;
use std::sync::OnceLock;
fn reg() -> &'static MeshRegistry { static R: OnceLock<MeshRegistry> = OnceLock::new(); R.get_or_init(proxy::dev_registry) }
fn ground(w: &WorldData) -> phys::HeightField { let h = &w.terrain.hf; phys::HeightField { n: h.n, spacing: h.spacing, origin: h.origin, h: h.h.clone() } }
fn world() -> &'static Generated { static W: OnceLock<Generated> = OnceLock::new(); W.get_or_init(|| generate_full(1, reg())) }

/// A building stands on its ground: the terrain meets the ground floor, neither burying it nor leaving it in the air.
#[test]
fn buildings_stand_on_the_ground() {
    let g = world(); let hf = &g.world.terrain.hf; let mut bad = vec![];
    for b in &g.plan.blds { let (lo, hi) = b.rect(); let mut m = (f32::MAX, f32::MIN); for i in 0..=8 { for j in 0..=8 { let p = lo + (hi - lo) * vec2(i as f32, j as f32) / 8.0; let e = hf.height(p.x, p.y) - b.y; m = (m.0.min(e), m.1.max(e)) } } let decked = b.piles || g.plan.decks.iter().any(|d| lo.cmpge(d.0 - 0.1).all() && hi.cmple(d.1 + 0.1).all()); if m.1 > 0.05 || (m.0 < -1.3 && !decked) { let c = (lo + hi) * 0.5; let poi = g.world.pois.iter().min_by(|a, q| a.pos.distance(c).total_cmp(&q.pos.distance(c))).map_or("", |p| p.name.as_str()); bad.push(format!("{poi}: {} {:?} at {c} floor {} ground {:+.1}..{:+.1}", b.style, b.usage, b.y, m.0, m.1)) } }
    assert!(bad.is_empty(), "{} of {} buildings:\n{}", bad.len(), g.plan.blds.len(), bad.join("\n"));
}

/// A place that is authored in world metres still stands in the list where it is, not in the middle of the map.
#[test]
fn no_place_is_listed_at_zero() { let g = world(); let bad: Vec<_> = g.world.pois.iter().filter(|p| p.pos.length() < 1.0).map(|p| p.name.clone()).collect(); assert!(bad.is_empty(), "{bad:?}") }

/// Food stops stand where one can see them from the road, not in the maize.
#[test]
fn food_stops_are_free_of_crops() { let g = world(); let name = |o: &WorldObject| reg().asset(o.mesh).name.as_str(); let mut n = 0; for o in &g.world.objects { let m = &reg().asset(o.mesh).name; if !m.starts_with("clutter/food_truck_") { continue } n += 1; println!("{m} at {}", o.pos); let c = vec2(o.pos.x, o.pos.z); let pump = g.world.objects.iter().filter(|q| name(q) == "clutter/gas_pump").map(|q| vec2(q.pos.x, q.pos.z).distance(c)).fold(f32::MAX, f32::min); assert!(pump > 18.0, "{m} at {} stands {pump:.0} m from a fuel pump", o.pos); assert!(!g.plan.crops.iter().any(|f| f.depth(c) > -5.0), "{m} at {} stands in a field", o.pos) } assert_eq!(n, if pal_world::places::roadside::ROADSIDE { 6 } else { 0 }) }

/// Beach things lie on dry sand: above the water, below the dunes, and no ball or towel inside something solid.
#[test]
fn beach_things_lie_on_the_beach() {
    if !places::beaches::BEACHES { return }
    let g = world(); let w = &g.world; let small = ["beach_ball", "football", "bucket", "towel", "sand_castle", "sand_heap", "parasol"]; let (mut n, mut bad) = (0, vec![]); let name = |o: &WorldObject| reg().asset(o.mesh).name.trim_start_matches("clutter/").to_string();
    for o in &w.objects { let m = name(o); if !small.contains(&m.as_str()) { continue } /* the towel beside the tub of a ruin is no beach thing */ let at = vec2(o.pos.x, o.pos.z); if g.plan.claims.iter().any(|c| matches!(c.key, "ruin" | "roadside") && at.cmpge(c.lo).all() && at.cmple(c.hi).all()) { continue } n += 1; let h = w.terrain.hf.height(o.pos.x, o.pos.z); if !(0.15..4.5).contains(&h) || (o.pos.y - h).abs() > 0.4 { bad.push(format!("{m} at {}: ground {h:.2}", o.pos)) }
        if let Some(q) = w.objects.iter().find(|q| q.solid && !small.contains(&name(q).as_str()) && !name(q).starts_with("world/") && vec2(q.pos.x - o.pos.x, q.pos.z - o.pos.z).length() < 0.5) { bad.push(format!("{m} at {} stands in {}", o.pos, name(q))) } }
    println!("{n} beach things"); if n == 0 { println!("NOT CHECKED: no cache of the real meshes"); return } assert!(n > 100 && bad.is_empty(), "{n} things, bad:\n{}", bad.join("\n"));
}

mod common;
use building::Use;
use common::Nav;
use pal_core::phys::{HeightField, Near, Owner, PhysWorld};
use rayon::prelude::*;
/// From the open ground outside, through a door, to every outside door, room, chest and floor item of every building, with yards, fences and dressing in place.
#[test]
fn every_chest_is_a_walk_from_a_door() {
    let mut bad = vec![]; let (mut chests, mut spots) = (0, 0);
    for seed in 1..=10u64 { let g = generate_full(seed, reg()); let w = &g.world; let r: Vec<(usize, usize, Vec<String>)> = g.plan.blds.par_iter().zip(&g.buildings).map(|(b, f)| {
        let (lo, hi) = b.rect(); let up = Vec3::Y * (0.1 - b.y); let mut p = PhysWorld::new(HeightField::flat(513, 4.0, 0.0)); let near = |q: Vec3, r: f32| q.x > lo.x - r && q.z > lo.y - r && q.x < hi.x + r && q.z < hi.y + r;
        for (i, o) in w.objects.iter().enumerate() { if o.solid && near(o.pos, 14.0) { p.add_all(&reg().asset(o.mesh).shapes, o.pos + up, o.rot, o.scale, Owner::Object(i as u32)); } }
        for (i, l) in w.loot.iter().enumerate() { if matches!(l.kind, LootKind::Chest | LootKind::Bonded) && near(l.pos, 8.0) { p.add(&Shape::boxy(vec3(0., 0.37, 0.), vec3(1.1, 0.74, 0.65)), l.pos + up, Quat::from_rotation_y(l.yaw), 1.0, Owner::Prop(i as u32)); } }
        let nav = Nav::new(&p, lo, hi, 0.1 + f.top as f32 * 4.0 + 1.0); let mut e = vec![]; let tag = format!("seed {seed} {} {:?}", b.style, b.usage);
        if b.usage != Use::Ruin { for d in f.doors.iter().filter(|d| d.exterior) { if !nav.reached(d.pos + up, 0.45) { e.push(format!("{tag}: outside door blocked at {}", d.pos)) } } }
        for q in &f.rooms { if !nav.reached(q.anchor + up, 0.45) { e.push(format!("{tag}: room {:?} unreachable at {}", q.kind, q.anchor)) } }
        let (mut c, mut n) = (0, 0); for l in &w.loot[f.loot.clone()] { n += 1; c += matches!(l.kind, LootKind::Chest | LootKind::Bonded) as usize; if !nav.reached(l.pos + up, if l.kind == LootKind::Floor { 0.4 } else { 1.3 }) { let by: Vec<String> = w.objects.iter().filter(|o| o.solid && o.pos.distance(l.pos) < 2.6).map(|o| format!("{} {}", reg().asset(o.mesh).name, o.pos - l.pos)).collect(); e.push(format!("{tag}: {:?} unreachable at {} near {by:?}", l.kind, l.pos)) } } (c, n, e) }).collect(); for (c, n, e) in r { chests += c; spots += n; bad.extend(e) } }
    println!("{chests} chests, {spots} spots in buildings over 10 seeds, {} failures", bad.len()); assert!(bad.is_empty(), "{} failures:\n{}\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"), proxy::cache_note().unwrap_or_default());
}
/// QA-009: no loot under the terrain or hanging over nothing, and a player can stand beside every piece of it, outdoors too.
#[test]
fn loot_is_above_ground_and_in_reach() {
    let mut bad = vec![]; let mut n = 0; for seed in 1..=10u64 { let g = generate_full(seed, reg()); let w = &g.world; let mut p = PhysWorld::new(ground(w)); for (i, o) in w.objects.iter().enumerate() { if o.solid { p.add_all(&reg().asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } } n += w.loot.len();
        bad.par_extend(w.loot.par_iter().filter_map(|l| { let h = w.terrain.hf.height(l.pos.x, l.pos.z); let what = |s: String| Some(format!("seed {seed} {:?} at {}: {s}", l.kind, l.pos)); if h > l.pos.y + 0.12 { return what(format!("{:.1} m under the ground", h - l.pos.y)) }
            let top = |x: f32, z: f32, y: f32| { let mut near: Vec<Near> = vec![]; let mut t = w.terrain.hf.height(x, z); p.gather(vec3(x - 0.1, y - 1.2, z - 0.1), vec3(x + 0.1, y + 0.1, z + 0.1), &mut near); for q in &near { if q.hi.y <= y + 0.35 { t = t.max(q.hi.y) } } t };
            let t = top(l.pos.x, l.pos.z, l.pos.y); if l.pos.y - t > 0.5 { return what(format!("{:.1} m over its support", l.pos.y - t)) }
            { let mut near = vec![]; p.gather(l.pos - 0.5, l.pos + vec3(0.5, 0.8, 0.5), &mut near); for q in &near { if let Owner::Object(i) = q.owner { if phys::capsule_shape(&q.shape, l.pos + Vec3::Y * 0.35, l.pos + Vec3::Y * 0.6, 0.12).is_some_and(|h| h.1 > 0.0) { return what(format!("inside {}", reg().asset(w.objects[i as usize].mesh).name)) } } } }
            let ok = (0..32).any(|k| { let r = [0.75f32, 1.1][k / 16]; let a = k as f32 * 0.3927; let (x, z) = (l.pos.x + r * a.cos(), l.pos.z + r * a.sin()); let y = top(x, z, l.pos.y + 0.3).max(w.terrain.hf.height(x, z)) + 0.05; let mut near = vec![]; let c = vec3(x, y, z); p.gather(c - vec3(0.4, 0.0, 0.4), c + vec3(0.4, 1.8, 0.4), &mut near); (y - l.pos.y).abs() < 0.9 && !near.iter().any(|q| q.hi.y > y + 0.1 && phys::capsule_shape(&q.shape, c + Vec3::Y * 0.46, c + Vec3::Y * 1.44, 0.34).is_some_and(|h| h.1 > 0.02)) }); if ok { None } else { what(format!("no room to stand beside it, near {:?}", w.objects.iter().filter(|o| o.solid && o.pos.distance(l.pos) < 5.0).map(|o| format!("{} {:.1}", reg().asset(o.mesh).name, o.pos - l.pos)).collect::<Vec<_>>())) } })) }
    println!("{n} loot spots over 10 seeds, {} failures", bad.len()); assert!(bad.is_empty(), "{} failures:\n{}\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"), proxy::cache_note().unwrap_or_default());
}
/// Meshes that hang on purpose, whole names only, each with its reason. A region that hangs something new adds a line here.
const HANGS: &[(&str, &str)] = &[("crane/load", "hangs from the crane's trolley; the rope is part of the jib"), ("clutter/dock", "a pier's deck, carried by posts that are pieces of their own"), ("high/cable_cabin", "hangs from the cable-car rope; the rope is drawn without a collider"), ("high/cable_cabin_steep", "the same cabin on the steep part of the rope"), ("clutter/dock_inner", "the same deck without fender and cleats, for the inside of wide decks"), ("clutter/dock_post", "stands on the bed under water or mud, which the check does not see")];
/// QA-011: nothing hangs in the air. The lowest point of every object is at the terrain, on another object, or on water.
#[test]
fn nothing_floats() {
    let g = world(); let w = &g.world; let mut p = PhysWorld::new(ground(w)); for (i, o) in w.objects.iter().enumerate() { if o.solid { p.add_all(&reg().asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } }
    let bad: Vec<(String, String)> = w.objects.par_iter().enumerate().filter_map(|(i, o)| { let a = reg().asset(o.mesh); if a.name.starts_with("kit/") || a.name.starts_with("world/") || HANGS.iter().any(|h| h.0 == a.name) { return None } let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN); for k in 0..8 { let c = vec3(if k & 1 == 0 { a.min.x } else { a.max.x }, if k & 2 == 0 { a.min.y } else { a.max.y }, if k & 4 == 0 { a.min.z } else { a.max.z }); let q = o.pos + o.rot * (c * o.scale); lo = lo.min(q); hi = hi.max(q) }
        let mut t = f32::MIN; for u in 0..5 { for v in 0..5 { let (x, z) = (lo.x + (hi.x - lo.x) * u as f32 / 4.0, lo.z + (hi.z - lo.z) * v as f32 / 4.0); t = t.max(w.terrain.hf.height(x, z)) } } if w.water.iter().any(|q| (vec2(o.pos.x, o.pos.z) - q.center).abs().cmplt(q.half).all() && lo.y < q.level + 0.6) || lo.y < 0.6 { return None } if lo.y - t < 0.15 { return None }
        let mut near: Vec<Near> = vec![]; p.gather(vec3(lo.x, lo.y - 0.3, lo.z) - 0.08, vec3(hi.x, hi.y, hi.z) + 0.08, &mut near); if near.iter().any(|q| q.owner != Owner::Object(i as u32)) { return None } Some((a.name.clone(), format!("{} at {} {:.1} m up", a.name, o.pos, lo.y - t))) }).collect();
    let mut by = std::collections::BTreeMap::new(); for b in &bad { *by.entry(&b.0).or_insert(0) += 1 } assert!(bad.is_empty(), "{} floating: {by:?}\n{}", bad.len(), bad.iter().take(40).map(|b| b.1.clone()).collect::<Vec<_>>().join("\n"));
}

/// Planned versus placed: every fixture a place asks for stands on the island, and next to nothing else goes missing without a trace.
#[test]
fn planned_props_are_placed() {
    let author = pois::author(ISLAND_SEED); let g = world(); let count = |m: &str| g.world.objects.iter().filter(|o| reg().asset(o.mesh).name == m).count(); let mut want = std::collections::BTreeMap::new(); for p in &author.props { *want.entry(p.mesh.clone()).or_insert(0usize) += 1 }
    let mut bad = vec![]; let mut line = vec![]; for (m, n) in &want { let have = count(m); let known = reg().get(m).is_some(); if have < *n { line.push(format!("{m} {have}/{n}")) } if known && dress::fixture(m) && have < *n { bad.push(format!("{m}: planned {n}, placed {have}")) } } println!("fewer than planned (fences open for paths): {line:?}"); println!("lost {} of {}: {:?}", g.plan.lost.len(), author.props.len(), g.plan.lost);
    assert_eq!(count("clutter/gas_pump"), 12); assert!(bad.is_empty(), "{bad:?}"); assert!(!g.plan.lost.iter().any(|l| dress::fixture(&l.0)), "{:?}", g.plan.lost); assert!(g.plan.lost.len() * 50 < author.props.len(), "{} of {} lost", g.plan.lost.len(), author.props.len());
}

/// Asphalt never just stops: at every end that meets no other road or paving it is gone, and it thins out over at least 6 m before that.
#[test]
fn roads_never_just_stop() {
    let reg = proxy::dev_registry(); let (w, _, plan) = generate_timed(1, &reg); let ends = terrain::open_ends(&plan); let n = w.terrain.hf.n; let mut bad = vec![]; let mut seen = 0;
    let hard = |q: Vec2| { let (x, z) = ((q.x + WORLD_HALF).round() as usize, (q.y + WORLD_HALF).round() as usize); w.terrain.splat_b[z.min(n - 1) * n + x.min(n - 1)][2] as f32 / 255.0 }; let earth = |q: Vec2| { let (x, z) = ((q.x + WORLD_HALF).round() as usize, (q.y + WORLD_HALF).round() as usize); w.terrain.splat_a[z.min(n - 1) * n + x.min(n - 1)][2] as f32 / 255.0 };
    for &(i, p, start, _) in &ends { let r = &plan.roads[i]; if r.cover != plan::Cover::Asphalt || plan.roads.iter().enumerate().any(|(j, o)| j != i && o.cover == plan::Cover::Asphalt && terrain::road_line(o).iter().any(|q| q.distance(p) < o.half + 4.0)) { continue } seen += 1;
        let mut l = terrain::road_line(r); if !start { l.reverse() } let mut s = 0.0; let mut at_end = 0.0f32; let mut mixed = 0.0; for q in l.windows(2) { let d = q[0].distance(q[1]); let v = hard(q[0]); if s < 3.0 { at_end = at_end.max(v) } if s < 26.0 && ((0.03..0.93).contains(&v) || earth(q[0]) > 0.4) { mixed += d } s += d }
        /* the tar breaks off, then gravel or earth for some metres */ if at_end > 0.5 || (s > 60.0 && mixed < 6.0) { bad.push((r.name.clone(), p, at_end, mixed)) } }
    println!("open road ends: {} ({seen} asphalt)", ends.len()); for (i, p, _, to) in &ends { if plan.roads[*i].cover == plan::Cover::Asphalt { println!("  asphalt ends: {:?} at {p}, beyond {to}", plan.roads[*i].name) } } assert!(bad.is_empty(), "{} road ends stop dead (name, where, asphalt at the end, metres of gravel or earth): {bad:?}", bad.len());
}
/// The lobby stands at The Slipway, whatever the order of the regions.
#[test]
fn lobby_is_at_the_slipway() { let g = world(); let p = g.world.pois.iter().find(|p| p.name == LOBBY).expect("the lobby's place exists"); assert!(vec2(g.world.lobby.x, g.world.lobby.z).distance(p.pos) < 1.0, "{} but {}", g.world.lobby, p.pos) }
#[test]
fn crops_can_be_asked_for() {
    let reg = proxy::dev_registry(); let (w, _, plan) = generate_timed(1, &reg); let m = CropMap::new(&w, &reg); let (mut n, mut hit) = (0, 0);
    for f in &plan.crops { let (lo, hi) = f.bounds(); for k in 0..400 { let p = lo + (hi - lo) * vec2(math::hash2(k, 1, 5), math::hash2(k, 2, 5)); if f.depth(p) > 4.0 && f.at(p) > 0.0 { n += 1; if (m.height(p) - f.height).abs() < 0.35 * f.height + 0.1 { hit += 1 } } } }
    println!("crops: {} fields, {hit} of {n} samples answered", plan.crops.len()); assert!(plan.crops.is_empty() || hit as f32 > 0.8 * n as f32, "{hit} of {n}");
}
/// Footways are drawn only: nobody trips over a kerb, hides behind it or sinks in, and no grass grows through.
/// Footway pieces in front of each town's houses, counted on 24 Dec. A town with fewer has a gap in a street: look before you change a number.
/// A region's own footways (`city/pavement`) count for its town as well.
// limit: Quillhaven 129 -> 30, the new town has one street with seven houses; counted 24 Dec 00:43, World agreed
// Lanternmouth: slate from wall to wall since 24 Dec, no kerbed streets, QA yes
// Port Ballast: new port, three houses on the bank street, seen from above 24 Dec, QA yes
// Port Ballast 30: the ballast road meets the bank street at x 640 since 03:03, its tar covers two pieces (QA yes 24 Dec 03:30).
const FOOTWAYS: &[(&str, usize)] = &[("Carillon", 164), ("Copperleaf", 86), ("Glasswort Co-op", 38), ("Gritstone Cut", 2), ("Port Ballast", 31), ("Quillhaven", 30), ("Sluicegate", 5), ("The Slipway", 18), ("Windsock Field", 0), ("Zenith Station", 3)];
#[test]
fn footways_lie_flat() {
    let g = world(); let w = &g.world; let mut n = 0; let mut bad = vec![]; let mut tris = std::collections::BTreeMap::new();
    for o in &w.objects { let a = reg().asset(o.mesh); if !a.name.contains("/pavement") { continue } n += 1; let own = !a.name.starts_with("world/"); if !own && (o.solid || !a.shapes.is_empty()) { bad.push(format!("{} is solid", a.name)) }
        let c = vec2(o.pos.x, o.pos.z); if let Some(p) = g.plan.pois.iter().filter(|p| p.named).min_by(|a, b| a.pos.distance(c).total_cmp(&b.pos.distance(c))) { let e: &mut (usize, usize) = tris.entry(p.name.clone()).or_default(); e.0 += 1; e.1 += a.lods[0].tris() }
        if own { continue } // a region's own slabs are solid and carry themselves
        for v in &a.lods[0].verts { let q = o.pos + o.rot * v.p(); let h = q.y - w.terrain.hf.height(q.x, q.z); if h > 0.075 { bad.push(format!("{} at {} stands {:.3} m proud", a.name, o.pos, h)); break } }
        for (x, z) in [(-1.0f32, -0.6f32), (0.0, -1.2), (-1.0, -1.8)] { let q = o.pos + o.rot * vec3(x, 0.0, z); let h = q.y + 0.03 - w.terrain.hf.height(q.x, q.z); if h < 0.0 { bad.push(format!("{} at {}: ground comes through by {:.3} m", a.name, o.pos, -h)) } } }
    println!("{n} footway pieces, (pieces, triangles close up) by town: {tris:?}"); let gaps: Vec<String> = FOOTWAYS.iter().filter_map(|(t, k)| { let have = tris.get(*t).map_or(0, |e| e.0); (have < *k).then(|| format!("{t}: {have}, there were {k}")) }).collect(); assert!(gaps.is_empty(), "some street has a gap now; look before you change a number: {gaps:?}"); assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}
/// Ruts, broken tar and road repairs lie on the ground like paint: nothing solid, nowhere more than a few centimetres proud, hardly ever cut by the terrain; wear covers at most a fifth of the tar.
#[test]
fn road_strips_lie_flat() {
    let g = world(); let w = &g.world; let mut n = std::collections::BTreeMap::<String, usize>::new(); let mut bad = vec![]; let (mut under, mut all) = (0usize, 0usize); let mut wear = 0.0f32;
    for o in &w.objects { let a = reg().asset(o.mesh); if !["world/rut", "world/wear", "world/tar_end"].iter().any(|p| a.name.starts_with(p)) { continue } *n.entry(a.name.clone()).or_default() += 1; if o.solid || !a.shapes.is_empty() { bad.push(format!("{} is solid", a.name)) } if (o.rot * Vec3::Y).y < 0.95 { bad.push(format!("{} at {} is steep or upside down", a.name, o.pos)) }
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN); for v in &a.lods[0].verts { lo = lo.min(v.p()); hi = hi.max(v.p()); let q = o.pos + o.rot * (v.p() * o.scale); let h = q.y - w.terrain.hf.height(q.x, q.z); all += 1; if h < 0.0 { under += 1 } if h > 0.13 { bad.push(format!("{} at {} stands {h:.3} m proud", a.name, o.pos)); break } } if a.name.starts_with("world/wear") { wear += (hi.x - lo.x) * (hi.z - lo.z) } }
    let tar: f32 = g.plan.roads.iter().filter(|r| r.cover == plan::Cover::Asphalt).map(|r| terrain::road_line(r).windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() * r.half * 2.0).sum(); let cuts = terrain::breaks(&g.plan); println!("road strips {n:?}; {under} of {all} corners under the ground; wear on {:.1} % of the tar; {} broken ends", wear / tar * 100.0, cuts.len());
    for s in 0..terrain::BREAKS { for i in -20..20 { let t = i as f32 / 20.0; let k = (terrain::break_curve(s, t + 0.05) - terrain::break_curve(s, t)) / 0.05 / 3.6; assert!(k.abs() < 0.72, "outline {s} is too steep: {k}") } }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n")); assert!(wear < tar * 0.2); assert!(under * 50 < all, "{under} of {all} corners under the ground"); assert!(n.get("world/rut_a").copied().unwrap_or(0) > 40, "{n:?}");
}
/// One fixed island: the land is the same whatever seed is passed, and the game's seed gives the same objects and loot spots every time (a match seed never gets here).
#[test]
fn the_island_is_fixed() {
    assert_eq!(ISLAND_SEED, 1); let a = world(); let plan = &a.plan; let (g, h) = (terrain::build(1, plan), terrain::build(4711, plan)); assert!(g.t.hf.h == h.t.hf.h && g.t.splat_a == h.t.splat_a && g.t.splat_b == h.t.splat_b && g.t.tint == h.t.tint && g.road == h.road, "the land depends on the seed");
    let b = generate_full(ISLAND_SEED, reg()); let bits = |v: Vec3| v.to_array().map(f32::to_bits); assert!(a.world.terrain.hf.h == b.world.terrain.hf.h && a.world.terrain.splat_a == b.world.terrain.splat_a); assert_eq!(a.world.objects.len(), b.world.objects.len()); assert!(a.world.objects.iter().zip(&b.world.objects).all(|(p, q)| p.mesh == q.mesh && bits(p.pos) == bits(q.pos) && p.rot == q.rot && p.scale == q.scale && p.tint == q.tint));
    assert_eq!(a.world.loot.len(), b.world.loot.len()); assert!(a.world.loot.iter().zip(&b.world.loot).all(|(p, q)| bits(p.pos) == bits(q.pos) && p.yaw == q.yaw && p.kind == q.kind));
}
/// The land without any plan, sampled: if this fails, terrain.rs has moved the ground under every region. Do not accept new numbers without the Island director.
#[test]
fn natural_ground_stays() {
    let g = terrain::build(ISLAND_SEED, &plan::Plan::default()); let got: Vec<f32> = (0..25).map(|k| g.h(vec2((k % 5) as f32 * 310.0 - 620.0, (k / 5) as f32 * 310.0 - 620.0))).collect(); let was = [36.548298f32, 58.904865, 26.649275, 20.478346, 15.51489, 34.720177, 59.999794, 46.167633, 45.772827, 35.061234, 8.658727, 42.248863, 25.27499, 22.676413, -1.1774303, 26.126047, 18.999514, 0.7585809, 27.05922, 6.4389005, 0.7334231, 17.734894, 15.306463, 2.4881537, 17.081217];
    assert!(got.iter().zip(&was).all(|(a, b)| (a - b).abs() < 1e-3), "the natural ground has moved: {got:?}");
}
/// The stone block under a house goes into the ground: its underside (1.5 m down) is nowhere above the lowest ground under its corners.
#[test]
fn foundations_reach_the_ground() {
    let g = world(); let w = &g.world; let all: Vec<_> = w.objects.iter().filter(|o| { let n = &reg().asset(o.mesh).name; n.starts_with("kit/") && n.contains("/foundation") }).collect(); let n = all.len(); let mut bad = vec![];
    for o in &all { let r = 2.4 * o.scale; let low = [(-r, -r), (r, -r), (-r, r), (r, r)].iter().map(|(x, z)| w.terrain.hf.height(o.pos.x + x, o.pos.z + z)).fold(f32::MAX, f32::min); let gap = o.pos.y - 1.5 * o.scale - low; if gap <= 0.02 { continue }
        // the piers of a bridge are such blocks one on top of the other: only the lowest has to stand in the ground
        if all.iter().any(|q| (q.pos.x - o.pos.x).abs() < 0.05 && (q.pos.z - o.pos.z).abs() < 0.05 && (0.1..1.5 * o.scale + 0.02).contains(&(o.pos.y - q.pos.y))) { continue } bad.push(format!("{} at {} hangs {gap:.2} m clear", reg().asset(o.mesh).name, o.pos)) }
    for o in &w.objects { let n = &reg().asset(o.mesh).name; let p = vec2(o.pos.x, o.pos.z); if n.contains("/stairs_ext") && g.plan.decks.iter().any(|d| p.cmpge(d.0).all() && p.cmple(d.1).all()) { bad.push(format!("{n} at {} stands on a deck", o.pos)) } }
    println!("{n} foundations"); assert!(bad.is_empty(), "{} of {n}:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}
/// The tar breaks off once: no loose scrap of it lies in the dirt beyond the end of a road.
#[test]
fn no_loose_tar() {
    let g = world(); let t = &g.world.terrain; let n = t.hf.n; let ends = terrain::open_ends(&g.plan); let mut bad = vec![]; let mut seen_ends = 0;
    for (i, e, _, _) in ends.iter().filter(|e| g.plan.roads[e.0].cover == plan::Cover::Asphalt) { seen_ends += 1; let r = 26i32; let at = |x: i32, z: i32| { let (x, z) = ((e.x + WORLD_HALF) as i32 + x, (e.y + WORLD_HALF) as i32 + z); if x < 0 || z < 0 || x >= n as i32 || z >= n as i32 { return false } t.splat_b[z as usize * n + x as usize][2] > 46 };
        let w = (2 * r + 1) as usize; let mut done = vec![false; w * w]; for z0 in -r..=r { for x0 in -r..=r { let id = |x: i32, z: i32| (z + r) as usize * w + (x + r) as usize; if done[id(x0, z0)] || !at(x0, z0) { continue } let (mut st, mut c, mut rim) = (vec![(x0, z0)], 0, false); done[id(x0, z0)] = true;
            while let Some((x, z)) = st.pop() { c += 1; for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let (q, s) = (x + a, z + b); if q.abs() > r || s.abs() > r { rim = true; continue } if !done[id(q, s)] && at(q, s) { done[id(q, s)] = true; st.push((q, s)) } } }
            if !rim && c < 60 { bad.push(format!("{c} m2 of tar at ({}, {}) beyond the end of {:?}", e.x as i32 + x0, e.y as i32 + z0, g.plan.roads[*i].name)) } } } }
    println!("{seen_ends} ends of tar"); assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Bonded lockers: one place in every region, never two, and enough distance that a match finds three of them.
#[test]
fn one_bonded_place_in_every_region() {
    for seed in 1..=3u64 { let g = generate_full(seed, reg()); let mut r: Vec<&str> = g.world.loot.iter().filter(|l| l.kind == LootKind::Bonded).map(|l| places::bonded::region(vec2(l.pos.x, l.pos.z))).collect(); let n = r.len(); r.sort_unstable(); r.dedup(); println!("seed {seed}: {r:?}"); assert!(r.len() == n && n >= 9, "seed {seed}: {n} places in {} regions", r.len()) }
}
/// The pieces laid along the tar touch tar one can see: the band at a broken end is no stripe in the dirt, and no earth shows between a road and its gravel strip.
#[test]
fn strips_touch_the_tar() {
    let g = world(); let t = &g.world.terrain; let n = t.hf.n; let shows = |q: Vec2| { let f = (q + WORLD_HALF).clamp(Vec2::ZERO, Vec2::splat(n as f32 - 1.001)); let (x, z) = (f.x as usize, f.y as usize); let k = f.fract(); let at = |a: usize, b: usize| t.splat_b[(z + b) * n + x + a][2] as f32; let v = math::lerp(math::lerp(at(0, 0), at(1, 0), k.x), math::lerp(at(0, 1), at(1, 1), k.x), k.y); v >= terrain::TAR_SHOWS as f32 };
    let mut bad = vec![]; let cuts = terrain::breaks(&g.plan); let mut worst = 1.0f32; for b in &cuts { let v = b.u.perp(); let (mut hit, mut all, mut loose) = (0, 0, 0); for i in -7..=7 { let q = b.c + v * (i as f32 / 10.0 * b.half); let edge = q - b.u * b.past(q); for back in [0.0f32, 0.6, 1.2, 1.8] { all += 1; hit += shows(edge - b.u * back) as i32 } loose += shows(edge + b.u * 2.6) as i32 } let part = hit as f32 / all as f32; worst = worst.min(part); if part < 0.9 || loose > 0 { bad.push(format!("the end at {} of {:?}: {:.0} % of the tar before the band shows, {loose} of 15 points beyond it", b.c, g.plan.roads[b.road].name, part * 100.0)) } }
    let (mut strips, mut gaps) = (0usize, vec![]); for o in &g.world.objects { let name = &reg().asset(o.mesh).name; if !name.starts_with("world/edge_tar") { continue } strips += 1; /* whole tar already under its straight side, along the whole length: earth wins in the shader until about 240 of 255 */ let full = |x: f32| { let p = o.pos + o.rot * vec3(x, 0.0, 0.1); let k = terrain::Ground::idx(vec2(p.x, p.z)); t.splat_b[k][2] >= 240 }; if ![-1.7, 0.0, 1.7].into_iter().all(full) { gaps.push(o.pos) } }
    println!("{} broken ends, least tar before the band {:.0} %; {} of {strips} strips with earth between them and the tar", cuts.len(), worst * 100.0, gaps.len()); assert!(bad.is_empty(), "{} of {}:\n{}", bad.len(), cuts.len(), bad.join("\n")); assert!(strips > 100, "{strips}"); assert!(gaps.len() * 50 < strips, "{} of {strips} strips do not touch the tar, e.g. {:?}", gaps.len(), &gaps[..gaps.len().min(8)]);
}
/// Regions cross over at a border instead of switching: one alone in the middle of an area, about half and half on the line, never a jump.
#[test]
fn regions_cross_over() {
    use places::*; for a in AREAS { let c = vec2((a.1 + a.2) * 0.5, (a.3 + a.4) * 0.5); assert!(REGIONS.iter().any(|r| r.0 == a.0), "{} is no region", a.0); let w = region_weights(c); assert!(w[0].1 + w[1].1 > 0.999 && region_of(c) == w[0].0) }
    assert_eq!(region_weights(vec2(170., 0.))[0], ("city", 1.0)); let share = |x: f32, k: &str| region_weights(vec2(x, 500.)).iter().find(|w| w.0 == k).map_or(0.0, |w| w.1);
    let mut last = share(-40., "water"); assert_eq!(last, 0.0); for i in 1..=80 { let s = share(-40. + i as f32, "water"); assert!((s - last).abs() < 0.12, "jump at {i}"); last = s } assert!(last > 0.999 && (0.35..0.65).contains(&share(0., "water")));
}
/// Banks beside level ground in the places: how much of them is steeper than grass holds (35 degrees) and than bare rock starts (45).
#[test]
fn banks_beside_pads() {
    let g = world(); let hf = &g.world.terrain.hf; let mut rows = vec![]; for q in g.plan.pois.iter().filter(|q| q.named) { let r = q.radius + 40.0; let near: Vec<_> = g.plan.pads.iter().filter(|a| (a.c - q.pos).abs().cmplt(a.half + r).all()).collect(); let (mut a35, mut a45, mut worst) = (0usize, 0usize, (0.0f32, Vec2::ZERO)); let n = r as i32;
        for z in -n..=n { for x in -n..=n { let p = q.pos + vec2(x as f32, z as f32); let h = hf.height(p.x, p.y); if h < 0.5 { continue } let d = near.iter().map(|a| ((p - a.c).abs() - a.half).max(Vec2::ZERO).length()).fold(f32::MAX, f32::min); if !(0.5..24.0).contains(&d) { continue } let s = vec2(hf.height(p.x + 1.0, p.y) - hf.height(p.x - 1.0, p.y), hf.height(p.x, p.y + 1.0) - hf.height(p.x, p.y - 1.0)).length() * 0.5; if s > 0.7 { a35 += 1 } if s > 1.0 { a45 += 1 } if s > worst.0 { worst = (s, p) } } }
        rows.push(format!("BANK {:<18} {a35:5} m2 over 35 deg, {a45:5} over 45, steepest {:.0} deg at ({:.0}, {:.0})", q.name, worst.0.atan().to_degrees(), worst.1.x, worst.1.y)) } println!("{}", rows.join("\n"));
}

/// Loot inside open containers stands on their floor. It used to be planned at ground level, below that floor, and was then pushed out through the wall.
#[test]
fn containers_hold_their_loot() {
    let g = world(); let boxes: Vec<_> = g.world.objects.iter().filter(|o| { let n = &reg().asset(o.mesh).name; n.starts_with("clutter/container_open") || n == "south/box_open" }).collect();
    let (mut full, mut below) = (vec![false; boxes.len()], vec![]);
    for l in &g.world.loot { for (i, b) in boxes.iter().enumerate() { let q = b.rot.inverse() * (l.pos - b.pos); if q.x.abs() > 1.1 || q.z.abs() > 2.9 || q.y.abs() > 1.0 { continue } if q.y > 0.1 { full[i] = true } else { below.push(l.pos) } } }
    let inside = full.iter().filter(|f| **f).count(); println!("{} open containers, {inside} with loot on their floor", boxes.len()); assert!(below.is_empty(), "loot below the floor of a container: {below:?}"); assert!(boxes.len() >= 20, "only {} open containers on the island", boxes.len()); // limit: 40 % is what 10 of 24 was, QA yes 24 Dec
    assert!(inside * 5 >= boxes.len() * 2, "only {inside} of {} containers hold loot: the others were pushed out, see `into_containers` in place.rs", boxes.len());
}

/// A car gets up every road: no made road is steeper than a mountain pass, least of all right before a bridge.
#[test]
fn roads_can_be_driven() {
    let g = world(); let hf = &g.world.terrain.hf; let mut bad = vec![];
    for r in g.plan.roads.iter().filter(|r| matches!(r.cover, plan::Cover::Asphalt | plan::Cover::Gravel)) {
        let bridge = |p: Vec2| r.bridges.iter().any(|b| { let (d, t) = terrain::seg_dist(p, b.0, b.1); d < 1.5 && t > 0.001 && t < 0.999 });
        let l = terrain::road_line(r); let mut worst = (0.0f32, Vec2::ZERO); let mut long = 0.0;
        for i in 3..l.len() { let (a, b) = (l[i - 3], l[i]); if bridge(a) || bridge(b) || bridge(l[i - 1]) { continue } let d = a.distance(b); if d < 1.0 { continue } let k = (hf.height(b.x, b.y) - hf.height(a.x, a.y)).abs() / d; if k > 0.20 { long += l[i].distance(l[i - 1]) } if k > worst.0 { worst = (k, b) } }
        if worst.0 > 0.20 { println!("STEEP {:<30} {:?} {:.0} % at ({:.0}, {:.0}), {long:.0} m over 20 %, bridges {:?}", r.name, r.cover, worst.0 * 100.0, worst.1.x, worst.1.y, r.bridges) }
        if worst.0 > MAX_GRADE { bad.push(format!("{} rises {:.0} % at {}", r.name, worst.0 * 100.0, worst.1)) } }
    assert!(bad.is_empty(), "{} roads too steep to drive:\n{}", bad.len(), bad.join("\n"));
}
/// Steepest grade of a made road, over six metres.
const MAX_GRADE: f32 = 0.30;

/// Behind the storm houses the ground stands a storey higher than their floor. The step belongs inside the walls: open, it is a face nobody can stand on (QA-058).
#[test]
fn steps_stay_inside_the_storm_houses() {
    let hf = &world().world.terrain.hf;
    let mut bad = vec![];
    for o in &world().world.objects {
        let name = &reg().asset(o.mesh).name;
        if !["high/storm_house", "high/storm_window", "high/storm_blind"].contains(&name.as_str()) { continue }
        let (mut lowest, mut highest) = (f32::MAX, f32::MIN);
        for iz in -4..18 {
            for ix in -9..=9 {
                let at = |x: f32, z: f32| { let p = o.pos + o.rot * vec3(x, 0.0, z); hf.height(p.x.round(), p.z.round()) };
                let (x, z) = (ix as f32, iz as f32);
                let y = at(x, z);
                lowest = lowest.min(y);
                highest = highest.max(y);
                for (nx, nz) in [(x + 1.0, z), (x, z + 1.0)] {
                    let mid = vec2((x + nx) * 0.5, (z + nz) * 0.5);
                    // walls: 9.6 m wide, 10.6 m deep, 0.6 m thick, plus half a metre of ground vertices around them
                    let in_wall = mid.x.abs() < 5.4 && mid.y < 11.2 && (mid.x.abs() > 3.7 || mid.y > 9.4);
                    if (at(nx, nz) - y).abs() > 2.6 && !in_wall { bad.push(format!("{name}: {:.1} m at {mid:.1} before the house", at(nx, nz) - y)) }
                }
            }
        }
        println!("{name}: ground from {lowest:.1} to {highest:.1}");
        assert!(highest - lowest > 3.0, "{name}: no high ground behind it any more, the hatch hangs in the air");
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Whether blades of grass grow at a point: the rule of `grass_vs` in pal_render (density times share of grass and meadow in the ground).
fn grassy(t: &Terrain, q: Vec2) -> bool {
    let k = terrain::Ground::idx(q);
    t.tint[k][3] > 12 && t.splat_a[k][0] as u32 + t.splat_a[k][1] as u32 > 72 && t.hf.h[k] > 0.35
}
/// No grass comes through a floor: a point with a floor at most 45 cm above the ground and a roof or a storey over it has no blades.
#[test]
fn no_grass_indoors() {
    let g = world();
    let t = &g.world.terrain;
    let mut p = phys::PhysWorld::new(ground(&g.world));
    for (i, o) in g.world.objects.iter().enumerate().filter(|o| o.1.solid) { p.add_all(&reg().asset(o.mesh).shapes, o.pos, o.rot, o.scale, phys::Owner::Object(i as u32)); }
    let what = |o: phys::Owner| if let phys::Owner::Object(i) = o { reg().asset(g.world.objects[i as usize].mesh).name.as_str() } else { "" };
    let mut rooms: std::collections::BTreeMap<String, (usize, Vec2)> = Default::default();
    for z in -1000..1000 { for x in -1000..1000 {
        let q = vec2(x as f32, z as f32);
        if !grassy(t, q) { continue }
        let h = t.hf.height(q.x, q.y);
        let Some(floor) = p.raycast(vec3(q.x, h + 0.9, q.y), Vec3::NEG_Y, 1.0, |_| false) else { continue };
        let up = h + 0.9 - floor.t;
        if what(floor.owner).is_empty() || !(0.005..0.45).contains(&(up - h)) { continue }
        let Some(roof) = p.raycast(vec3(q.x, h + 0.9, q.y), Vec3::Y, 9.0, |_| false) else { continue };
        let e = rooms.entry(format!("{} under {}", what(floor.owner), what(roof.owner))).or_insert((0, q)); e.0 += 1;
    } }
    let n: usize = rooms.values().map(|r| r.0).sum();
    for (k, r) in &rooms { println!("GRASS {:5} m2 on {k}, e.g. {}", r.0, r.1); }
    assert!(n == 0, "{n} square metres of floor with grass coming through");
}
