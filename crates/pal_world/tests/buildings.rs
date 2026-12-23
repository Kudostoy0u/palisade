//! Structural and walkability checks of the building assembler over uses, styles, footprints, storeys, roofs and seeds.
use pal_core::math::Rng;
use pal_core::phys::{HeightField, Owner, PhysWorld};
use pal_core::*;
use pal_world::building::*;
use pal_world::{out::Out, proxy};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

mod common;
use common::*;
const STYLES: [&str; 6] = ["suburb", "brick", "barn", "modern", "industrial", "cabin"];
const USES: [Use; 10] = [Use::House, Use::Shop, Use::Office, Use::Warehouse, Use::Barn, Use::Cabin, Use::Lab, Use::Garage, Use::Inn, Use::Ruin];
const Y0: f32 = 0.1;
/// One test at a time: each uses every core, and one of them measures time.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn turn() -> std::sync::MutexGuard<'static, ()> { TURN.lock().unwrap_or_else(|e| e.into_inner()) }

fn registry() -> MeshRegistry { if std::env::var_os("PAL_REAL").is_some() { let p = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/pal_world_props.bin")); let r = MeshRegistry::load(p).expect("PAL_REAL is set but target/pal_world_props.bin is missing or unreadable: run example cache_props first"); assert!(r.get("kit/suburb/wall_bay").is_some() && r.get("clutter/clock_tower").is_some(), "stale props cache: run example cache_props again"); return proxy::dev_registry() } let mut r = MeshRegistry::new(); proxy::fill(&mut r); r }
fn b(style: &'static str, u: Use, w: i32, d: i32, s: i32, r: Roof, seed: u64) -> Bld { Bld { gx: -(w / 2), gz: -(d / 2), y: Y0, seed, face: (seed % 4) as u8, ..Bld::new(style, u, w, d, s, r) } }
fn phys(o: &Out) -> PhysWorld { let mut p = PhysWorld::new(HeightField::flat(65, 4.0, 0.0)); for (i, q) in o.objs.iter().enumerate() { if q.solid { p.add_all(&o.reg.asset(q.mesh).shapes, q.pos, q.rot, q.scale, Owner::Object(i as u32)); } }
    for (i, l) in o.loot.iter().enumerate() { if l.kind == LootKind::Chest { p.add(&Shape::boxy(vec3(0., 0.37, 0.), vec3(1.1, 0.74, 0.65)), l.pos, Quat::from_rotation_y(l.yaw), 1.0, Owner::Prop(i as u32)); } } p }

fn inside(s: &Shape, p: Vec3) -> bool { match *s { Shape::Box { c, h, rot } => (rot.inverse() * (p - c)).abs().cmplt(h - 1e-3).all(), Shape::Cyl { c, r, h } => p.y > c.y + 1e-3 && p.y < c.y + h - 1e-3 && vec2(p.x - c.x, p.z - c.z).length() < r - 1e-3, Shape::Sphere { c, r } => p.distance(c) < r - 1e-3 } }
fn name<'a>(o: &'a Out, n: u32) -> &'a str { &o.reg.asset(o.objs[n as usize].mesh).name }
fn who(o: &Out, w: Owner) -> String { match w { Owner::Object(i) => name(o, i).to_string(), q => format!("{q:?}") } }

/// All per-scene checks; returns readable failures.
fn check(tag: &str, blds: &[Bld], o: &Out, info: &[BldInfo]) -> Vec<String> {
    let mut e = vec![]; let p = phys(o); let mut near = vec![]; if !o.missing.is_empty() { e.push(format!("{tag}: missing meshes {:?}", o.missing)) }
    let mut seen: HashSet<(MeshId, [i32; 3])> = HashSet::new(); let mut panels: HashMap<[i32; 3], u32> = HashMap::new();
    for (i, q) in o.objs.iter().enumerate() { let k = (q.pos * 20.0).round().as_ivec3().to_array(); if !seen.insert((q.mesh, k)) { e.push(format!("{tag}: duplicate {} at {}", name(o, i as u32), q.pos)) } let n = name(o, i as u32); let part = n.rsplit('/').next().unwrap_or(n); if n.starts_with("kit/") && (part.starts_with("wall") || part.starts_with("inner") || part.starts_with("gable") || part == "parapet") { if let Some(j) = panels.insert(k, i as u32) { e.push(format!("{tag}: {} and {} share a wall line at {}", name(o, j), n, q.pos)) } } }
    for (b, f) in blds.iter().zip(info) { let (lo, hi) = b.rect(); let nav = Nav::new(&p, lo, hi, b.y + f.top as f32 * 4.0 + 1.0);
        for d in f.doors.iter().filter(|d| d.exterior && b.usage != Use::Ruin) { if !nav.reached(d.pos, 0.45) { e.push(format!("{tag}: outside door unusable at {}", d.pos)) } }
        for r in &f.rooms { if !nav.reached(r.anchor, 0.45) { e.push(format!("{tag}: room {:?} on storey {} unreachable at {}", r.kind, r.storey, r.anchor)) } }
        for l in &o.loot[f.loot.clone()] { if !nav.reached(l.pos, if l.kind == LootKind::Floor { 0.4 } else { 1.3 }) { e.push(format!("{tag}: {:?} unreachable at {}", l.kind, l.pos)) }
            let h = match l.kind { LootKind::Chest => vec3(0.5, 0.33, 0.3), LootKind::AmmoBox => vec3(0.2, 0.15, 0.15), _ => Vec3::splat(0.12) }; let c = l.pos + Vec3::Y * (h.y + 0.04); p.gather(c - 1.0, c + 1.0, &mut near); let r = Quat::from_rotation_y(l.yaw); for q in near.iter().filter(|q| !matches!(q.owner, Owner::Prop(_))) { let hit = (0..125).any(|k| { let g = vec3((k % 5) as f32, (k / 5 % 5) as f32, (k / 25) as f32) * 0.5 - 1.0; inside(&q.shape, c + r * (g * h)) }); if hit { e.push(format!("{tag}: {:?} at {} inside {}", l.kind, l.pos, who(o, q.owner))) } } }
        for d in &f.doors { let q = Quat::from_rotation_y(d.yaw); let c = d.pos + Vec3::Y; p.gather(c - 2.5, c + 2.5, &mut near); let mut bad: HashSet<Owner> = HashSet::new(); for n in &near { for i in 0..=10 { for j in 0..=20 { for k in 0..=6 { let v = vec3((i as f32 / 5.0 - 1.0) * (d.half - 0.05), 0.12 + k as f32 * 0.3, (j as f32 / 10.0 - 1.0) * 1.35); if inside(&n.shape, d.pos + q * v) { bad.insert(n.owner); } } } } } for w in bad { e.push(format!("{tag}: {} blocks the doorway at {}", who(o, w), d.pos)) } }
        for &(i, r) in &f.furniture { let q = &o.objs[i]; let a = o.reg.asset(q.mesh); for x in [a.min.x, a.max.x] { for z in [a.min.z, a.max.z] { let w = q.pos + q.rot * vec3(x, 0.0, z); let w2 = vec2(w.x, w.z); if !f.rooms[r].cells.iter().any(|c| w2.cmpge(c.0 - 0.01).all() && w2.cmple(c.1 + 0.01).all()) { e.push(format!("{tag}: {} leaves its {:?} at {}", a.name, f.rooms[r].kind, q.pos)) } } } }
        for (i, r) in f.rooms.iter().enumerate().filter(|r| r.1.kind == Room::Kitchen) { if !f.furniture.iter().any(|q| q.1 == i && matches!(name(o, q.0 as u32), "clutter/stove" | "clutter/fridge" | "clutter/counter" | "clutter/sink")) { e.push(format!("{tag}: kitchen without appliances at {}", r.anchor)) } }
        if b.usage != Use::Ruin && b.w * b.d >= 3 && !o.loot[f.loot.clone()].iter().any(|l| l.kind == LootKind::Chest) { e.push(format!("{tag}: no chest")) }
        if b.usage != Use::Ruin { if !f.doors.iter().any(|d| d.exterior) { e.push(format!("{tag}: no way in")) } if b.w * b.d >= 4 && blds.len() == 1 && f.doors.iter().filter(|d| d.exterior && d.pos.y < b.y + 1.0).count() < 2 { e.push(format!("{tag}: single exit")) }
            if b.w.max(b.d) >= 3 && b.w.min(b.d) >= 2 && !b.hall && f.top < b.storeys - 1 { e.push(format!("{tag}: top storey {} not served, stairs reach {}", b.storeys - 1, f.top)) } if b.w.max(b.d) >= 3 && b.storeys > 1 && !b.hall && f.top < 1 { e.push(format!("{tag}: no stairs")) } }
    } e }
fn run(blds: &[Bld], reg: &MeshRegistry) -> Vec<String> { let mut o = Out::new(reg); let i = assemble_info(blds, &mut o); let b = &blds[0]; let tag = format!("{} {:?} {}x{}x{} {:?} seed {}{}", b.style, b.usage, b.w, b.d, b.storeys, b.roof, b.seed, if b.hall { " hall" } else { "" }); let e = check(&tag, blds, &o, &i);
    let mut o2 = Out::new(reg); assemble(blds, &mut o2); let key = |o: &Out| (o.objs.iter().map(|q| (q.mesh, q.pos.to_array().map(f32::to_bits), q.rot.to_array().map(f32::to_bits), q.tint)).collect::<Vec<_>>(), o.loot.iter().map(|l| (l.pos.to_array().map(f32::to_bits), l.yaw.to_bits(), l.kind)).collect::<Vec<_>>()); if key(&o) != key(&o2) { return vec![format!("{tag}: not deterministic")] } e }
fn report(n: usize, e: Vec<String>) { println!("{n} scenes, {} failures", e.len()); for l in e.iter().take(std::env::var("PAL_ALL").map_or(40, |_| 100000)) { println!("  {l}") } assert!(e.is_empty(), "{} failures, first: {}", e.len(), e[0]) }

#[test] fn every_use_style_and_footprint() { let _turn = turn();
    let reg = registry(); let mut v = vec![]; let mut seed = 1;
    for u in USES { for (si, st) in STYLES.iter().enumerate() { for (fi, (w, d, s, r)) in [(1, 1, 1, Roof::Flat), (3, 1, 1, Roof::Shed), (2, 2, 1, Roof::Gable), (2, 2, 2, Roof::Gable), (3, 2, 2, Roof::Gable), (2, 3, 2, Roof::Flat), (3, 3, 3, Roof::Flat), (4, 2, 1, Roof::Gable), (4, 3, 2, Roof::Gable), (3, 4, 2, Roof::Gable), (5, 4, 2, Roof::Gable), (1, 3, 2, Roof::Flat), (6, 4, 1, Roof::Flat)].into_iter().enumerate() {
        seed += 1; let q = b(st, u, w, d, s, r, seed * 7919); v.push(if (si + fi) % 3 == 0 && r == Roof::Flat { q.roof_access() } else if (si + fi) % 4 == 0 && s > 1 && w > 2 && matches!(u, Use::Barn | Use::Warehouse | Use::Garage | Use::Shop) { q.hall(1) } else if (si + fi) % 2 == 0 { q.porch() } else { q.front_gable() }) } } }
    let e: Vec<String> = v.par_iter().flat_map(|q| run(&[*q], &reg)).collect(); report(v.len(), e) }
#[test] fn many_seeds() { let _turn = turn(); let reg = registry(); let v: Vec<Bld> = (0..1200u64).map(|i| { let mut g = Rng::new(i + 900); let u = USES[i as usize % 10]; let r = *g.pick(&[Roof::Flat, Roof::Gable, Roof::Gable]); let (w, d, s) = (2 + g.below(4) as i32, 2 + g.below(3) as i32, 1 + g.below(3) as i32); let q = b(STYLES[g.below(6)], u, w, d, s, r, i * 31 + 5); let q = if g.chance(0.4) { q.roof_access() } else { q }; if g.chance(0.2) { q.hall(g.below(3) as i32) } else { q } }).collect(); let e: Vec<String> = v.par_iter().flat_map(|q| run(&[*q], &reg)).collect(); report(v.len(), e) }
/// Rows and blocks of touching buildings with mixed heights and roofs.
#[test] fn terraces_share_walls() { let _turn = turn(); let reg = registry(); let v: Vec<Vec<Bld>> = (0..200u64).map(|i| { let mut g = Rng::new(i + 77); let mut x = -8; let mut row = vec![]; let face = (i % 2) as u8 * 2; for _ in 0..4 { let (w, d) = (2 + g.below(3) as i32, 2 + g.below(3) as i32); let r = *g.pick(&[Roof::Flat, Roof::Gable, Roof::Gable]); let q = Bld { gx: x, gz: if face == 0 { 0 } else { -d }, y: Y0, seed: g.u32() as u64, face, ..Bld::new(*g.pick(&STYLES), *g.pick(&USES[..9]), w, d, 1 + g.below(3) as i32, r) }; row.push(if g.chance(0.3) { q.roof_access() } else { q }); x += w } if i % 3 == 0 { row.push(Bld { gx: -8, gz: if face == 0 { -2 } else { 0 }, y: Y0, seed: i, face: 1, ..Bld::new("brick", Use::Shop, 2, 3, 2, Roof::Gable) }) } row }).collect(); let e: Vec<String> = v.par_iter().flat_map(|q| run(q, &reg)).collect(); report(v.len(), e) }
/// Totals and speed over an island-sized mix (~150 buildings, ~14 floor cells each).
#[test] fn island_totals_and_speed() { let _turn = turn(); let reg = registry(); let mut v = vec![]; for i in 0..150i32 { let mut g = Rng::new(i as u64 + 5); let (u, w, d, s, st): (Use, i32, i32, i32, &str) = *g.pick(&[(Use::House, 3, 2, 2, "suburb"), (Use::House, 3, 2, 2, "suburb"), (Use::House, 4, 2, 2, "suburb"), (Use::Shop, 3, 3, 2, "brick"), (Use::Shop, 3, 2, 2, "brick"), (Use::Cabin, 2, 2, 1, "cabin"), (Use::Cabin, 3, 2, 1, "cabin"), (Use::Inn, 4, 3, 2, "brick"), (Use::Office, 4, 3, 2, "modern"), (Use::Barn, 4, 4, 1, "barn"), (Use::Warehouse, 6, 4, 1, "industrial"), (Use::Garage, 3, 2, 1, "industrial"), (Use::Lab, 4, 3, 1, "modern"), (Use::House, 3, 3, 2, "suburb")]); v.push(Bld { gx: (i % 15) * 9 - 60, gz: (i / 15) * 8 - 40, y: Y0, seed: i as u64 * 97, face: 0, ..Bld::new(st, u, w, d, s, if d % 2 == 0 { Roof::Gable } else { Roof::Flat }) }) }
    let mut o = Out::new(&reg); assemble(&v[..4], &mut o); let mut o = Out::new(&reg); let mut ms = f32::MAX; for _ in 0..5 { o = Out::new(&reg); let t = std::time::Instant::now(); assemble(&v, &mut o); ms = ms.min(t.elapsed().as_secs_f32() * 1e3) } let cells: i32 = v.iter().map(|b| b.w * b.d * b.storeys).sum(); let c = |k| o.loot.iter().filter(|l| l.kind == k).count(); let (ch, fl, am) = (c(LootKind::Chest), c(LootKind::Floor), c(LootKind::AmmoBox)); println!("{} buildings, {cells} cells: {} objects, {ch} chests, {fl} floor, {am} ammo, {ms:.0} ms", v.len(), o.objs.len());
    let k = cells as f32 / 2100.0; let near = |n: usize, want: f32| (n as f32 / (want * k) - 1.0).abs() < 0.15; assert!(near(ch, 163.0) && near(fl, 560.0) && near(am, 115.0)); assert!(ms < 100.0, "too slow: {ms} ms") }
