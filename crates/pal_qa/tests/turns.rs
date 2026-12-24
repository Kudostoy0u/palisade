//! QA-004, the quarter turns that fail when Wall is still held on the turn tick: the same 108 cases through the real simulation, sorted by what happens.
#![cfg(feature = "sim")]
use pal_build::*;
use pal_core::*;
use pal_qa::*;
use std::f32::consts::FRAC_PI_2;

const G: f32 = 4.0;
fn climbed(g: &Rig) -> f32 { let a = &g.sim.actors[0].mv; let c = cell_of(a.pos + Vec3::Y * 0.35); let d = ((g.inp[0].yaw / FRAC_PI_2).round() as i32).rem_euclid(4) as u8; let mid = (vec3(c.x as f32, 0.0, c.z as f32) + vec3(0.5, 0.0, 0.5)) * GRID;
    let u = (a.pos - mid).dot(dir_step(d).as_vec3()) / GRID + 0.5; for y in [c.y, c.y - 1] { if (a.pos.y - (y as f32 + u) * GRID_H).abs() < 0.3 && g.sim.build.pieces.values().any(|p| p.key == SlotKey::flat(PieceKind::Ramp, ivec3(c.x, y, c.z)) && p.rot & 3 == d) { return u } } 0.0 }

#[test] #[ignore] fn quarter_turns_with_wall_held() {
    let mut sum = std::collections::BTreeMap::new(); for side in [1.0f32, -1.0] { for at in [0.7f32, 0.75, 0.8, 0.85, 0.9, 0.96] { for jump in [0u32, 1, 5] { for x in [1.8f32, 2.5, 3.2] {
        let mut g = Rig::with(flat_world(), 3, 7); g.put(0, vec3(x, G, 2.5), 0.0); g.stock(0, 200, 500); g.run(10); g.inp[0].mv = vec2(0.0, 1.0); g.inp[0].sprint = true; g.inp[0].fire = true; let (mut last, mut turns, mut due) = (G, 0, 0u32); let mut trail = vec![]; let mut end = 1200;
        for t in 0..1200usize { let y = g.sim.actors[0].mv.pos.y; if y >= G + 24.0 { end = t; break } let before = last; let k = t % 6; if climbed(&g) >= at { last = (last + GRID_H).min(y); g.inp[0].yaw += side * FRAC_PI_2; due = jump; turns += 1 } if due > 0 { due -= 1; if due == 0 { g.inp[0].jump_pressed = true } }
            g.inp[0].build_piece = Some(if y - before > 0.8 && k < 3 { PieceKind::Wall } else { PieceKind::Ramp }); if k % 3 == 0 { g.inp[0].fire_pressed = true } g.sim.actors[0].res = [500; 3]; g.tick(); trail.push(g.sim.actors[0].mv.pos) }
        let p = g.sim.actors[0].mv.pos; let n = trail.len(); let still = n > 180 && trail[n - 180..].iter().all(|q| q.distance(p) < 0.5); let how = if end < 1200 { if end <= 720 { "good" } else { "slow" } } else if still { "stands still" } else { "keeps running, does not rise" };
        *sum.entry((how, jump)).or_insert(0) += 1; if how == "good" { continue }
        println!("side {side} at {at} jump {jump} x {x}: {how}, {:.1} m after {:.1} s, {turns} turns", p.y - G, end as f32 / 60.0);
        if how == "stands still" { let yaw = g.inp[0].yaw; let f = vec3(-yaw.sin(), 0.0, -yaw.cos()); let stop = trail.iter().rposition(|q| q.distance(p) >= 0.5).unwrap_or(0); let c = cell_of(p + Vec3::Y * 0.35); let hit = g.sim.phys.raycast(p + Vec3::Y * 0.9, f, 3.0, |_| false);
            let what = |o: phys::Owner| match o { phys::Owner::Piece(i) => g.sim.build.pieces.get(&i).map_or("gone".into(), |q| format!("{:?} {} edge {} rot {}", q.key.kind, q.key.cell, q.key.edge, q.rot)), _ => format!("{o:?}") };
            let on = g.sim.phys.raycast(p + Vec3::Y * 0.5, -Vec3::Y, 2.0, |_| false); let mut near: Vec<String> = g.sim.build.pieces.values().filter(|q| (q.key.cell - c).abs().max_element() <= 1).map(|q| format!("{:?}{}e{}r{}", q.key.kind, q.key.cell, q.key.edge, q.rot)).collect(); near.sort();
            println!("   since {:.1} s at {p:.2}, cell {c}, facing {}; ahead {:?}; stands on {:?}; near {}", stop as f32 / 60.0, ((yaw / FRAC_PI_2).round() as i32).rem_euclid(4), hit.map(|h| (h.t, what(h.owner))), on.map(|h| (h.t - 0.5, what(h.owner))), near.join(" "));
            // can the player help himself? forward, a jump every half second, no more building for one second, then ramps again
            g.inp[0].fire = false; let y0 = p.y; let mut free = None; for t in 0..600 { if t % 30 == 0 { g.inp[0].jump_pressed = true } if t == 60 { g.inp[0].fire = true; g.inp[0].build_piece = Some(PieceKind::Ramp) } g.sim.actors[0].res = [500; 3]; g.tick(); let q = g.sim.actors[0].mv.pos; if q.y > y0 + 3.0 { free = Some(t); break } } println!("   jumping and building ramps straight on: {}", free.map_or("still stuck after 10 s".into(), |t| format!("climbs on after {:.1} s", t as f32 / 60.0))) } } } } }
    println!("NOTE QA-004 by (what happens, jump delay in ticks), 108 cases: {sum:?}");
}
