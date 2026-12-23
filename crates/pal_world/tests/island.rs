//! Whole-island checks on the generated world.
use pal_core::*;
use pal_world::*;
use std::sync::OnceLock;
fn reg() -> &'static MeshRegistry { static R: OnceLock<MeshRegistry> = OnceLock::new(); R.get_or_init(proxy::dev_registry) }
fn ground(w: &WorldData) -> phys::HeightField { let h = &w.terrain.hf; phys::HeightField { n: h.n, spacing: h.spacing, origin: h.origin, h: h.h.clone() } }
fn world() -> &'static Generated { static W: OnceLock<Generated> = OnceLock::new(); W.get_or_init(|| generate_full(7, reg())) }

/// A building stands on its ground: the terrain meets the ground floor, neither burying it nor leaving it in the air.
#[test]
fn buildings_stand_on_the_ground() {
    let g = world(); let hf = &g.world.terrain.hf; let mut bad = vec![];
    for b in &g.plan.blds { let (lo, hi) = b.rect(); let mut m = (f32::MAX, f32::MIN); for i in 0..=8 { for j in 0..=8 { let p = lo + (hi - lo) * vec2(i as f32, j as f32) / 8.0; let e = hf.height(p.x, p.y) - b.y; m = (m.0.min(e), m.1.max(e)) } } let decked = g.plan.decks.iter().any(|d| lo.cmpge(d.0 - 0.1).all() && hi.cmple(d.1 + 0.1).all()); if m.1 > 0.05 || (m.0 < -1.3 && !decked) { let c = (lo + hi) * 0.5; let poi = g.world.pois.iter().min_by(|a, q| a.pos.distance(c).total_cmp(&q.pos.distance(c))).map_or("", |p| p.name.as_str()); bad.push(format!("{poi}: {} {:?} at {c} floor {} ground {:+.1}..{:+.1}", b.style, b.usage, b.y, m.0, m.1)) } }
    assert!(bad.is_empty(), "{} of {} buildings:\n{}", bad.len(), g.plan.blds.len(), bad.join("\n"));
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
        for (i, l) in w.loot.iter().enumerate() { if l.kind == LootKind::Chest && near(l.pos, 8.0) { p.add(&Shape::boxy(vec3(0., 0.37, 0.), vec3(1.1, 0.74, 0.65)), l.pos + up, Quat::from_rotation_y(l.yaw), 1.0, Owner::Prop(i as u32)); } }
        let nav = Nav::new(&p, lo, hi, 0.1 + f.top as f32 * 4.0 + 1.0); let mut e = vec![]; let tag = format!("seed {seed} {} {:?}", b.style, b.usage);
        if b.usage != Use::Ruin { for d in f.doors.iter().filter(|d| d.exterior) { if !nav.reached(d.pos + up, 0.45) { e.push(format!("{tag}: outside door blocked at {}", d.pos)) } } }
        for q in &f.rooms { if !nav.reached(q.anchor + up, 0.45) { e.push(format!("{tag}: room {:?} unreachable at {}", q.kind, q.anchor)) } }
        let (mut c, mut n) = (0, 0); for l in &w.loot[f.loot.clone()] { n += 1; c += (l.kind == LootKind::Chest) as usize; if !nav.reached(l.pos + up, if l.kind == LootKind::Floor { 0.4 } else { 1.3 }) { let by: Vec<String> = w.objects.iter().filter(|o| o.solid && o.pos.distance(l.pos) < 2.6).map(|o| format!("{} {}", reg().asset(o.mesh).name, o.pos - l.pos)).collect(); e.push(format!("{tag}: {:?} unreachable at {} near {by:?}", l.kind, l.pos)) } } (c, n, e) }).collect(); for (c, n, e) in r { chests += c; spots += n; bad.extend(e) } }
    println!("{chests} chests, {spots} spots in buildings over 10 seeds, {} failures", bad.len()); assert!(bad.is_empty(), "{} failures:\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
/// QA-009: no loot under the terrain or hanging over nothing, and a player can stand beside every piece of it, outdoors too.
#[test]
fn loot_is_above_ground_and_in_reach() {
    let mut bad = vec![]; let mut n = 0; for seed in 1..=10u64 { let g = generate_full(seed, reg()); let w = &g.world; let mut p = PhysWorld::new(ground(w)); for (i, o) in w.objects.iter().enumerate() { if o.solid { p.add_all(&reg().asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } } n += w.loot.len();
        bad.par_extend(w.loot.par_iter().filter_map(|l| { let h = w.terrain.hf.height(l.pos.x, l.pos.z); let what = |s: String| Some(format!("seed {seed} {:?} at {}: {s}", l.kind, l.pos)); if h > l.pos.y + 0.12 { return what(format!("{:.1} m under the ground", h - l.pos.y)) }
            let top = |x: f32, z: f32, y: f32| { let mut near: Vec<Near> = vec![]; let mut t = w.terrain.hf.height(x, z); p.gather(vec3(x - 0.1, y - 1.2, z - 0.1), vec3(x + 0.1, y + 0.1, z + 0.1), &mut near); for q in &near { if q.hi.y <= y + 0.35 { t = t.max(q.hi.y) } } t };
            let t = top(l.pos.x, l.pos.z, l.pos.y); if l.pos.y - t > 0.5 { return what(format!("{:.1} m over its support", l.pos.y - t)) }
            { let mut near = vec![]; p.gather(l.pos - 0.5, l.pos + vec3(0.5, 0.8, 0.5), &mut near); for q in &near { if let Owner::Object(i) = q.owner { if phys::capsule_shape(&q.shape, l.pos + Vec3::Y * 0.35, l.pos + Vec3::Y * 0.6, 0.12).is_some_and(|h| h.1 > 0.0) { return what(format!("inside {}", reg().asset(w.objects[i as usize].mesh).name)) } } } }
            let ok = (0..32).any(|k| { let r = [0.75f32, 1.1][k / 16]; let a = k as f32 * 0.3927; let (x, z) = (l.pos.x + r * a.cos(), l.pos.z + r * a.sin()); let y = top(x, z, l.pos.y + 0.3).max(w.terrain.hf.height(x, z)) + 0.05; let mut near = vec![]; let c = vec3(x, y, z); p.gather(c - vec3(0.4, 0.0, 0.4), c + vec3(0.4, 1.8, 0.4), &mut near); (y - l.pos.y).abs() < 0.9 && !near.iter().any(|q| q.hi.y > y + 0.1 && phys::capsule_shape(&q.shape, c + Vec3::Y * 0.46, c + Vec3::Y * 1.44, 0.34).is_some_and(|h| h.1 > 0.02)) }); if ok { None } else { what("no room to stand beside it".into()) } })) }
    println!("{n} loot spots over 10 seeds, {} failures", bad.len()); assert!(bad.is_empty(), "{} failures:\n{}", bad.len(), bad.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
/// QA-011: nothing hangs in the air. The lowest point of every object is at the terrain, on another object, or on water.
#[test]
fn nothing_floats() {
    let g = world(); let w = &g.world; let mut p = PhysWorld::new(ground(w)); for (i, o) in w.objects.iter().enumerate() { if o.solid { p.add_all(&reg().asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } }
    let bad: Vec<(String, String)> = w.objects.par_iter().enumerate().filter_map(|(i, o)| { let a = reg().asset(o.mesh); if a.name.starts_with("kit/") || a.name.starts_with("world/") || a.name.contains("dock") { return None } let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN); for k in 0..8 { let c = vec3(if k & 1 == 0 { a.min.x } else { a.max.x }, if k & 2 == 0 { a.min.y } else { a.max.y }, if k & 4 == 0 { a.min.z } else { a.max.z }); let q = o.pos + o.rot * (c * o.scale); lo = lo.min(q); hi = hi.max(q) }
        let mut t = f32::MIN; for u in 0..5 { for v in 0..5 { let (x, z) = (lo.x + (hi.x - lo.x) * u as f32 / 4.0, lo.z + (hi.z - lo.z) * v as f32 / 4.0); t = t.max(w.terrain.hf.height(x, z)) } } if w.water.iter().any(|q| (vec2(o.pos.x, o.pos.z) - q.center).abs().cmplt(q.half).all() && lo.y < q.level + 0.6) || lo.y < 0.6 { return None } if lo.y - t < 0.15 { return None }
        let mut near: Vec<Near> = vec![]; p.gather(vec3(lo.x, lo.y - 0.3, lo.z) - 0.08, vec3(hi.x, hi.y, hi.z) + 0.08, &mut near); if near.iter().any(|q| q.owner != Owner::Object(i as u32)) { return None } Some((a.name.clone(), format!("{} at {} {:.1} m up", a.name, o.pos, lo.y - t))) }).collect();
    let mut by = std::collections::BTreeMap::new(); for b in &bad { *by.entry(&b.0).or_insert(0) += 1 } assert!(bad.is_empty(), "{} floating: {by:?}\n{}", bad.len(), bad.iter().take(40).map(|b| b.1.clone()).collect::<Vec<_>>().join("\n"));
}

/// Planned versus placed: every fixture a place asks for stands on the island, and next to nothing else goes missing without a trace.
#[test]
fn planned_props_are_placed() {
    let author = pois::author(7); let g = world(); let count = |m: &str| g.world.objects.iter().filter(|o| reg().asset(o.mesh).name == m).count(); let mut want = std::collections::BTreeMap::new(); for p in &author.props { *want.entry(p.mesh.clone()).or_insert(0usize) += 1 }
    let mut bad = vec![]; let mut line = vec![]; for (m, n) in &want { let have = count(m); let known = reg().get(m).is_some(); if have < *n { line.push(format!("{m} {have}/{n}")) } if known && dress::fixture(m) && have < *n { bad.push(format!("{m}: planned {n}, placed {have}")) } } println!("fewer than planned (fences open for paths): {line:?}"); println!("lost {} of {}: {:?}", g.plan.lost.len(), author.props.len(), g.plan.lost);
    assert_eq!(count("clutter/gas_pump"), 10); assert!(bad.is_empty(), "{bad:?}"); assert!(!g.plan.lost.iter().any(|l| dress::fixture(&l.0)), "{:?}", g.plan.lost); assert!(g.plan.lost.len() * 50 < author.props.len(), "{} of {} lost", g.plan.lost.len(), author.props.len());
}

/// Asphalt never just stops: at every end that meets no other road or paving it is gone, and it thins out over at least 6 m before that.
#[test]
fn roads_never_just_stop() {
    let reg = proxy::dev_registry(); let (w, _, plan) = generate_timed(7, &reg); let ends = terrain::open_ends(&plan); let n = w.terrain.hf.n; let mut bad = vec![]; let mut seen = 0;
    let hard = |q: Vec2| { let (x, z) = ((q.x + WORLD_HALF).round() as usize, (q.y + WORLD_HALF).round() as usize); w.terrain.splat_b[z.min(n - 1) * n + x.min(n - 1)][2] as f32 / 255.0 };
    for &(i, p, start, _) in &ends { let r = &plan.roads[i]; if r.cover != plan::Cover::Asphalt || plan.roads.iter().enumerate().any(|(j, o)| j != i && o.cover == plan::Cover::Asphalt && terrain::road_line(o).iter().any(|q| q.distance(p) < o.half + 4.0)) { continue } seen += 1;
        let mut l = terrain::road_line(r); if !start { l.reverse() } let mut s = 0.0; let mut at_end = 0.0f32; let mut mixed = 0.0; for q in l.windows(2) { let d = q[0].distance(q[1]); let v = hard(q[0]); if s < 3.0 { at_end = at_end.max(v) } if s < 26.0 && (0.03..0.93).contains(&v) { mixed += d } s += d }
        /* gravel itself is 0.46 of this layer, so an end on a gravel yard reads 0.46 */ if at_end > 0.5 || (s > 60.0 && mixed < 6.0) { bad.push((r.name.clone(), p, at_end, mixed)) } }
    println!("open road ends: {} ({seen} asphalt)", ends.len()); assert!(bad.is_empty(), "{} road ends stop dead (name, where, asphalt at the end, metres of fade): {bad:?}", bad.len());
}
#[test]
fn crops_can_be_asked_for() {
    let reg = proxy::dev_registry(); let (w, _, plan) = generate_timed(7, &reg); let m = CropMap::new(&w, &reg); let (mut n, mut hit) = (0, 0);
    for f in &plan.crops { let (lo, hi) = f.bounds(); for k in 0..400 { let p = lo + (hi - lo) * vec2(math::hash2(k, 1, 5), math::hash2(k, 2, 5)); if f.depth(p) > 4.0 && f.at(p) > 0.0 { n += 1; if (m.height(p) - f.height).abs() < 0.35 * f.height + 0.1 { hit += 1 } } } }
    println!("crops: {} fields, {hit} of {n} samples answered", plan.crops.len()); assert!(plan.crops.is_empty() || hit as f32 > 0.8 * n as f32, "{hit} of {n}");
}
