//! Does a wall built on real ground cover whoever builds it? Measured on the generated island, outside buildings.
mod common;
use common::*;
use pal_core::{phys::Owner, *};
use pal_sim::*;
use std::sync::Arc;

/// The eye of someone 20 m ahead at the same height. Where a hill is in that place he stands on it, not in it: a line that starts below the ground
/// does not meet the ground, and counted as open at 41 of 2,000 spots on 24 Dec (QA-069).
fn enemy(s: &Sim) -> Vec3 { let a = &s.actors[0]; let o = a.mv.pos + math::yaw_dir(a.mv.yaw) * 20.0 + Vec3::Y * 1.62; o.with_y(o.y.max(s.phys.ground(o.x, o.z) + 1.62)) }
/// Body points of a standing player that someone 20 m ahead at the same height can hit (0 = fully covered), split into (upper, lower).
fn seen(s: &Sim) -> (u32, u32) { let a = &s.actors[0]; let f = math::yaw_dir(a.mv.yaw); let r = vec3(-f.z, 0.0, f.x); let o = enemy(s); let mut n = (0, 0);
    for y in [0.15f32, 0.5, 0.9, 1.3, 1.7] { for x in [-0.22f32, 0.0, 0.22] { let t = a.mv.pos + Vec3::Y * y + r * x; let d = t - o; let l = d.length(); if s.phys.raycast(o, d / l, l, |w| !matches!(w, Owner::Piece(_) | Owner::Terrain)).is_none_or(|h| h.t > l) { if y > 1.0 { n.0 += 1 } else { n.1 += 1 } } } } n }
/// Why a body point is seen: 0 the line passes beside every wall, 1 over the top, 2 under the foot (above the ground there).
fn why(s: &Sim) -> [bool; 3] { let a = &s.actors[0]; let f = math::yaw_dir(a.mv.yaw); let r = vec3(-f.z, 0.0, f.x); let o = enemy(s); let mut out = [false; 3];
    for y in [0.15f32, 0.5, 0.9, 1.3, 1.7] { for x in [-0.22f32, 0.0, 0.22] { let t = a.mv.pos + Vec3::Y * y + r * x; let d = t - o; let l = d.length(); if s.phys.raycast(o, d / l, l, |w| !matches!(w, Owner::Piece(_) | Owner::Terrain)).is_some_and(|h| h.t <= l) { continue }
        let (mut hit, mut over, mut under) = (false, false, false); for p in s.build.pieces.values() { let k = p.key; let (ax, base) = if k.edge == 0 { (2, k.cell.z as f32 * 5.0) } else { (0, k.cell.x as f32 * 5.0) }; let u = (base - o[ax]) / d[ax]; if !(0.0..=1.0).contains(&u) { continue } let q = o + d * u; let lat = if k.edge == 0 { q.x / 5.0 - k.cell.x as f32 } else { q.z / 5.0 - k.cell.z as f32 }; if !(0.0..=1.0).contains(&lat) { continue } hit = true; if q.y > (k.cell.y + 1) as f32 * 4.0 { over = true } else if q.y < k.cell.y as f32 * 4.0 { under = true } }
        if !hit { out[0] = true } else if under { out[2] = true } else if over { out[1] = true } } } out }
#[test] fn walls_cover_a_standing_player() {
    let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = Arc::new(pal_world::generate(7, &r)); let mut s = Sim::new(w.clone(), &r, &SimConfig { seed: 3, bots: 0, ground_start: true }); s.storm.active = false;
    let mut g = math::Rng::new(41); let mut n = 0; let names = ["click", "two clicks", "hold 0.25 s", "hold 0.4 s"]; let mut open = [0; 4]; let mut low = [0; 4]; let mut under = [0; 4]; let mut none = [0; 4]; let mut walls = [0usize; 4]; let mut bins = [[0u32; 2]; 8]; let mut top_low = 0; let mut ws = [[0; 3]; 4]; let mut ex = (0, 0, 0, 0); let (mut gaps, mut wide, mut okgaps) = (vec![], vec![], vec![]);
    while n < 2000 { let p = g.in_disc() * 900.0; let y = s.phys.ground(p.x, p.y); if y < 1.2 { continue } let slope = vec2(s.phys.ground(p.x + 1.0, p.y) - s.phys.ground(p.x - 1.0, p.y), s.phys.ground(p.x, p.y + 1.0) - s.phys.ground(p.x, p.y - 1.0)).length() * 0.5; if slope > 0.6 { continue }
        let c = vec3(p.x, y, p.y); if w.objects.iter().any(|o| o.solid && vec2(o.pos.x - p.x, o.pos.z - p.y).length_squared() < 100.0) { continue } let yaw = g.range(-3.14, 3.14); n += 1;
        { let ids: Vec<u32> = { let mut v: Vec<u32> = s.build.pieces.keys().copied().collect(); v.sort(); v }; for i in ids { s.build.destroy(i, &mut s.phys); }
            let eye = c + Vec3::Y * 1.62; let t = s.build.target_moving(None, eye, yaw, 0.0, c, Vec3::ZERO, PieceKind::Wall, 0, &s.phys); let rel = (t.key.cell.y + 1) as f32 * 4.0 - y;
            if t.valid && rel < 0.9 { ex.0 += 1; let mut up = t; up.key.cell.y += 1; let ok = s.build.refusal(&up, true, &s.phys).is_none(); let e = pal_build::BuildWorld::placement_xform(&up); let foot = (0..=10).map(|i| { let q = e.transform_point3(vec3(i as f32 * 0.5 - 2.5, 0.0, 0.0)); q.y - s.phys.ground(q.x, q.z) }).fold((f32::MAX, f32::MIN), |a, g| (a.0.min(g), a.1.max(g)));
                gaps.push(rel); wide.push(foot.1); if ok { ex.1 += 1; okgaps.push(foot.1) } else if ex.0 - ex.1 < 4 { println!("cover example refused: feet {c}, {:?}, foot {:.2} to {:.2} m above the ground", s.build.refusal(&up, true, &s.phys), foot.0, foot.1) }
                if let Some(id) = s.build.place(&pal_build::Placement { valid: true, ..up }, Resource::Wood, 0, &mut s.phys) { let a = &mut s.actors[0]; a.mv.pos = c; a.mv.yaw = yaw; let (hi, lo) = seen(&s); if hi > 0 { ex.2 += 1 } if lo > 0 { ex.3 += 1 } s.build.destroy(id, &mut s.phys); } } }
        for (k, _) in names.iter().enumerate() { let ids: Vec<u32> = { let mut v: Vec<u32> = s.build.pieces.keys().copied().collect(); v.sort(); v }; for i in ids { s.build.destroy(i, &mut s.phys); }
            let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(c, yaw, MoveMode::Ground); a.mv.grounded = true; a.alive = true; a.health = 100.0; a.res = [900; 3]; a.build_piece = None; a.placement = None; s.events.clear();
            run(&mut s, 12, |_, t, i| if t == 0 { i[0].build_piece = Some(PieceKind::Wall) }); let ev = run(&mut s, 45, |_, t, i| i[0].fire = match k { 0 => t < 6, 1 => t < 6 || (14..20).contains(&t), 2 => t < 15, _ => t < 24 });
            let m = count(&ev, |e| matches!(e, GameEvent::PiecePlaced { .. })); walls[k] += m; if k == 0 && m != 1 { let mut v: Vec<_> = s.build.pieces.values().map(|p| (p.id, p.key.cell, p.key.edge)).collect(); v.sort_by_key(|p| p.0); println!("cover {m} walls from one click: spot {n}, feet {c:?}, yaw {yaw}, now at {:?}, walls {v:?}", s.actors[0].mv.pos) }
            let (hi, lo) = seen(&s); if hi + lo > 0 { open[k] += 1 } if hi > 0 { low[k] += 1 } if lo > 0 { under[k] += 1 } if m == 0 { none[k] += 1 } for (c, b) in ws[k].iter_mut().zip(why(&s)) { *c += b as i32 }
            if k == 0 { let feet = s.actors[0].mv.pos.y; let b = ((feet / 4.0).rem_euclid(1.0) * 8.0) as usize; bins[b.min(7)][0] += 1; if hi + lo > 0 { bins[b.min(7)][1] += 1 } let top = s.build.pieces.values().map(|p| (p.key.cell.y + 1) as f32 * 4.0).fold(-99.0, f32::max); if top < feet + 2.1 { top_low += 1 } } } }
    let pc = |v: i32| v as f32 * 100.0 / n as f32; for k in 0..4 { println!("cover {:<12} not covered {:.1} %  (upper body seen {:.1} %, legs seen {:.1} %), nothing built {:.1} %, {:.2} walls", names[k], pc(open[k]), pc(low[k]), pc(under[k]), pc(none[k]), walls[k] as f32 / n as f32) }
    for k in 0..4 { println!("cover {:<12} seen past the side {:.1} %, over the top {:.1} %, under the foot {:.1} %", names[k], pc(ws[k][0]), pc(ws[k][1]), pc(ws[k][2])) }
    let q = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); if v.is_empty() { return "none".to_string() } format!("median {:.2}, p90 {:.2}, max {:.2} m", v[v.len() / 2], v[v.len() * 9 / 10], v[v.len() - 1]) };
    println!("cover exception: lower wall hides less than half at {} spots = {:.1} %; upper wall supported alone at {} of them; placed alone, upper body seen at {}, legs seen at {}", ex.0, pc(ex.0), ex.1, ex.2, ex.3); println!("cover exception: foot above the feet {}; widest gap to the ground along the wall {}; where supported {}", q(&mut gaps), q(&mut wide), q(&mut okgaps));
    println!("cover first wall ends below feet + 2.1 m: {:.1} %", pc(top_low)); println!("cover by feet height within the 4 m level (spots, not covered by one click): {bins:?}");
    // holding the key or clicking twice leaves nobody visible over the top or under the foot; one click still builds one wall
    for k in 1..4 { assert!(pc(ws[k][1]) < 0.5, "{}: seen over the top at {:.1} %", names[k], pc(ws[k][1])); assert!(pc(ws[k][2]) < 2.0, "{}: seen under the foot at {:.1} %", names[k], pc(ws[k][2])) } assert_eq!(walls[0], n as usize, "one click, one wall");
}
