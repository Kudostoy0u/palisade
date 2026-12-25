//! The first floor on open ground (QA-048), on the real island: how often it goes, where it hangs, that it stands, and that nobody is caught in it or under it.
mod common;
use common::*;
use pal_build::{BuildWorld, SlotKey};
use pal_core::*;
use pal_sim::*;
use std::sync::Arc;

/// Open places: nothing solid within 10 m, slope up to 31 degrees, above the beach. (feet, yaw)
fn places(s: &Sim, w: &WorldData, n: usize) -> Vec<(Vec3, f32)> {
    let mut g = math::Rng::new(41); let mut out = vec![]; let h = |x: f32, z: f32| s.phys.ground(x, z);
    while out.len() < n { let p = g.in_disc() * 900.0; let y = h(p.x, p.y); if y < 1.2 { continue }
        let slope = vec2(h(p.x + 1.0, p.y) - h(p.x - 1.0, p.y), h(p.x, p.y + 1.0) - h(p.x, p.y - 1.0)).length() * 0.5; if slope > 0.6 { continue }
        if w.objects.iter().any(|o| o.solid && vec2(o.pos.x - p.x, o.pos.z - p.y).length_squared() < 100.0) { continue } out.push((vec3(p.x, y, p.y), g.range(-3.14, 3.14))) } out }
fn island() -> (Sim, Arc<WorldData>) { let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = Arc::new(pal_world::generate(7, &r)); let mut s = Sim::new(w.clone(), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; (s, w) }

/// He stands at `at` when these pieces are built. How far from there does he get in two seconds, in the best of eight directions; and where was he just before.
fn walks(s: &mut Sim, at: Vec3, yaw: f32, pieces: &[pal_build::Placement]) -> (f32, Vec3) {
    s.actors[1].mv = pal_move::MoveState::spawn(vec3(at.x + 200.0, 200.0, at.z), 0.0, MoveMode::Ground); s.actors[1].health = 100.0; let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(at, yaw, MoveMode::Ground); a.mv.grounded = true; a.health = 100.0; run(s, 10, |_, _, _| {});
    let ids: Vec<u32> = pieces.iter().filter_map(|p| s.build.place(p, Resource::Wood, 0, &mut s.phys)).collect(); assert_eq!(ids.len(), pieces.len(), "all of them can be built"); run(s, 30, |_, _, _| {}); let from = s.actors[0].mv.clone(); let mut best = 0.0f32;
    for d in 0..8 { s.actors[0].mv = from.clone(); s.actors[0].health = 100.0; let a = d as f32 * std::f32::consts::FRAC_PI_4; run(s, 120, |_, _, i| { i[0].yaw = a; i[0].mv = Vec2::Y; }); best = best.max(vec2(s.actors[0].mv.pos.x - from.pos.x, s.actors[0].mv.pos.z - from.pos.z).length()); }
    for id in ids { s.build.destroy(id, &mut s.phys); } (best, from.pos) }

#[test] fn the_first_floor_on_open_ground() {
    let (mut s, w) = island(); let all = places(&s, &w, 2000); let n = all.len(); let (mut raised, mut caught, mut fell, mut wrong) = (vec![], vec![], 0, 0); let (mut near, mut side, mut far, mut own, mut high, mut steep, mut head) = (0, 0, 0, 0, 0, 0, 0); let mut after = [0u32; 2]; let mut over = vec![]; let mut tried = 0;
    for &(c, yaw) in &all { let eye = c + Vec3::Y * 1.62; let see = |s: &Sim, pitch: f32| s.build.target_moving(None, eye, yaw, pitch, c, Vec3::ZERO, PieceKind::Floor, 0, &s.phys);
        let t = see(&s, 0.0); let level = ((c.y + 0.5) / GRID_H).floor() as i32; let cell = ivec3((c.x / GRID).floor() as i32, 0, (c.z / GRID).floor() as i32);
        if !t.valid { // what is left: would the floor in his own cell have come near the ground, or does the one in front hang too high?
            let up = |x: IVec3| SlotKey::flat(PieceKind::Floor, ivec3(x.x, level + 1, x.z)); let gap = |x: &SlotKey| pal_build::edge_gaps(x, &s.phys).into_iter().fold(f32::MAX, f32::min);
            if gap(&up(cell)) <= pal_build::HANG { own += 1 } else if gap(&up(t.key.cell)) > pal_build::HANG { high += 1 } else { steep += 1 }
            let wall = s.build.target_moving(None, eye, yaw, 0.0, c, Vec3::ZERO, PieceKind::Wall, 0, &s.phys); if let Some(id) = s.build.place(&wall, Resource::Wood, 0, &mut s.phys) { after[0] += 1; let goes = see(&s, 0.0).valid; after[1] += goes as u32; if goes && after[1] <= 5 { println!("RED, and after a wall it goes: feet {c:.2} yaw {yaw:.2}") } if !goes && after[0] - after[1] <= 2 { println!("RED also after a wall: feet {c:.2} yaw {yaw:.2}") } let s = &mut s; s.build.destroy(id, &mut s.phys); }
            continue }
        if t.key.cell.y <= level { continue }
        let m = BuildWorld::placement_xform(&t).w_axis.truncate(); let gaps = pal_build::edge_gaps(&t.key, &s.phys); let dir = (cell - ivec3(t.key.cell.x, 0, t.key.cell.z)).as_vec3(); let edge = |d: Vec3| if d.z < -0.5 { 0 } else if d.x > 0.5 { 1 } else if d.z > 0.5 { 2 } else { 3 };
        let on = |e: usize| gaps[e] <= pal_build::HANG; let e = edge(dir); if on(e) { near += 1 } else if on((e + 1) % 4) || on((e + 3) % 4) { side += 1; over.push((gaps[e], c, yaw, m.y - c.y, gaps)) } else { far += 1; over.push((gaps[e], c, yaw, m.y - c.y, gaps)) }
        head += (gaps[e] > 1.0) as u32;
        raised.push((c, yaw, t)); }
    over.sort_by(|a: &(f32, Vec3, f32, f32, [f32; 4]), b| b.0.total_cmp(&a.0)); for o in over.iter().take(3).chain(over.iter().skip(over.len() / 2).take(3)) { println!("OVER near edge {:.2} m above the ground: feet {:.2} yaw {:.2}, floor {:.2} m above the feet, edges N E S W {:.2?}", o.0, o.1, o.2, o.3, o.4) }
    // built, it stands by itself, and stays when a wall beside it falls
    for (i, &(_, yaw, t)) in raised.iter().enumerate() { let id = s.build.place(&t, Resource::Wood, 0, &mut s.phys).expect("what is shown can be built"); let gone = |s: &Sim| !s.build.pieces.contains_key(&id) || s.build.is_falling(id); wrong += (s.build.pieces[&id].key != t.key) as u32;
        let mut u = t; u.key = SlotKey::wall(t.key.cell, (i % 4) as u8); u.rot = (i % 4) as u8; if let Some(wall) = s.build.place(&u, Resource::Wood, 0, &mut s.phys) { let s = &mut s; s.build.destroy(wall, &mut s.phys); } fell += gone(&s) as u32;
        // somebody stands anywhere in that cell or at its edge when the floor comes: can he walk away?
        let s2 = &mut s; s2.build.destroy(id, &mut s2.phys); if i % 2 == 1 { continue }
        let m = BuildWorld::placement_xform(&t).w_axis.truncate(); let mut g = math::Rng::new(i as u64); let (x, z) = (m.x + g.range(-2.9, 2.9), m.z + g.range(-2.9, 2.9)); let at = vec3(x, s.phys.ground(x, z), z);
        let (best, p) = walks(&mut s, at, yaw, &[t]); tried += 1; if best < 5.0 || p.y < s.phys.ground(p.x, p.z) - 0.3 { caught.push((at, m, p, best)) } }
    // the same question with four walls around him has to say: caught
    let c = all[0].0; let cell = ivec3((c.x / GRID).floor() as i32, ((c.y + 0.3) / GRID_H).floor() as i32, (c.z / GRID).floor() as i32); let mid = (cell.as_vec3() + 0.5) * GRID;
    let box4: Vec<_> = (0..4).map(|d| pal_build::Placement { key: SlotKey::wall(cell, d), rot: d, valid: true }).collect(); let at = mid.with_y(s.phys.ground(mid.x, mid.z)); let boxed = walks(&mut s, at, 0.0, &box4).0; println!("FIRST control, boxed in: gets {boxed:.1} m far");
    let refused = own + high + steep; println!("FIRST of {n}: refused {refused} ({:.1} %), raised {}: near edge touches {near}, only a side {side}, only the far one {far}; the near edge hangs over 1 m at {head}", 100.0 * refused as f32 / n as f32, raised.len());
    println!("FIRST refused: only the floor in his own cell would come near the ground {own}, a level above hangs more than {} m {high}, the edge next to him hangs more than {} m {steep}; after a wall the floor goes at {} of {}", pal_build::HANG, pal_build::HANG_NEAR, after[1], after[0]);
    println!("FIRST fell {fell}, wrong place {wrong}, caught {} of {}: {:.2?}", caught.len(), tried, &caught[..caught.len().min(8)]);
    assert_eq!((fell, wrong, caught.len()), (0, 0, 0)); assert!(tried > 200 && boxed < 5.0); assert!(refused * 100 < n * 37, "{refused} of {n} refused");
}
