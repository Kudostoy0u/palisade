//! Turns the authored plan's props, docks, bridges and loose loot into objects once terrain heights are known.
use crate::occ::*;
use crate::out::Out;
use crate::plan::*;
use crate::terrain::Ground;
use pal_core::*;

pub const DOCK_Y: f32 = 1.3;
pub fn props(plan: &Plan, g: &Ground, out: &mut Out) {
    for p in &plan.props { let h = g.h(p.p); let ry = Quat::from_rotation_y(p.yaw);
        let (y, rot) = match p.y { Y::Ground => (h, ry), Y::Up(d) => (h + d, ry), Y::Abs(a) => (a, ry), Y::Floor(n) => (plan.blds.iter().rev().find(|b| { let (lo, hi) = b.rect(); p.p.cmpge(lo).all() && p.p.cmple(hi).all() }).map_or(h, |b| b.y + n as f32 * 4.0), ry), Y::Tilt => (h, Quat::from_rotation_arc(Vec3::Y, g.n(p.p)) * ry),
            Y::Span => { let half = out.bounds(&p.mesh).map_or(2.5, |b| b.1.x) * p.scale; let d = ry * Vec3::X * half; let (a, b) = (g.h(p.p - vec2(d.x, d.z)), g.h(p.p + vec2(d.x, d.z))); ((a + b) * 0.5, ry * Quat::from_rotation_z(((b - a) / (2.0 * half)).atan())) } };
        out.put(&p.mesh, vec3(p.p.x, y, p.p.y), rot, p.scale, p.tint); }
    for d in &plan.docks { dock(d, g, out) }
    for r in &plan.roads { for b in &r.bridges { bridge(*b, g, out) } }
    decks(plan, out); for r in &plan.ramps { ramp(*r, out) } if let Some(d) = plan.dam { dam(&d, g, out) }
    for l in &plan.loot { out.loot.push(LootSpot { pos: vec3(l.p.x, l.y.unwrap_or_else(|| g.h(l.p)) + 0.05, l.p.y), yaw: l.yaw, kind: l.kind }) }
}
fn dock(d: &Dock, g: &Ground, out: &mut Out) { let u = d.dir.normalize_or(Vec2::X); let mut s = 0.0; while s < 80.0 && g.h(d.from + u * s) > DOCK_Y - 0.12 { s += 0.5 } let yaw = (-u.x).atan2(-u.y); let at = |a: f32, b: f32| d.from + u * a + u.perp() * b;
    let mut cells = vec![]; for i in 0..d.len { cells.push(at(s + 2.0 + 5.0 * i as f32, 0.0)) } let end = s + 2.0 + 5.0 * (d.len - 1) as f32; for k in 1..=d.tee { cells.push(at(end, 5.0 * k as f32)); cells.push(at(end, -5.0 * k as f32)) }
    for (i, c) in cells.iter().enumerate() { out.yaw("clutter/dock", vec3(c.x, DOCK_Y, c.y), yaw, WHITE); if i > 0 { for q in [-2.3f32, 2.3] { let e = *c + u.perp() * q; out.yaw("clutter/dock_post", vec3(e.x, DOCK_Y, e.y), yaw, WHITE) } } }
    if d.len > 2 { let e = at(end, 0.0); out.loot.push(LootSpot { pos: vec3(e.x, DOCK_Y + 0.05, e.y), yaw, kind: LootKind::Floor }) }
    for i in 0..d.boats { let q = at(s + 9.0 + 7.0 * (i / 2) as f32, if i % 2 == 0 { 4.3 } else { -4.3 }); if g.h(q) < -0.7 { out.yaw("clutter/boat_small", vec3(q.x, -0.25, q.y), yaw + 0.04 * (i as f32 - 1.0), CAR[(i as usize * 3 + 1) % 8]) } } }
fn bridge(b: (Vec2, Vec2, f32), g: &Ground, out: &mut Out) { let (a, e, y) = b; let l = a.distance(e); let u = (e - a) / l; let Some((lo, hi)) = out.bounds("clutter/bridge_segment") else { return }; let along_x = hi.x - lo.x > hi.z - lo.z; let yaw = if along_x { (-u.y).atan2(u.x) } else { (-u.x).atan2(-u.y) };
    let n = (l / 10.0).round().max(1.0) as i32; let step = l / n as f32; for i in 0..n { let p = a + u * (i as f32 + 0.5) * step; out.yaw("clutter/bridge_segment", vec3(p.x, y, p.y), yaw, WHITE); if i > 0 { let q = a + u * i as f32 * step; let gh = g.h(q); let k = 0.62; let mut t = y - 0.7; while t > gh - 0.3 { out.put("kit/brick/foundation", vec3(q.x, t, q.y), Quat::from_rotation_y(yaw), k, WHITE); t -= 1.5 * k } } } }

/// Height of every raised deck (building floor of the stilt village).
pub const DECK_Y: f32 = 4.0;
fn decks(plan: &Plan, out: &mut Out) { let mut cells = std::collections::BTreeSet::new(); for (a, b) in &plan.decks { let q = |v: f32| (v / 5.0).round() as i32; for j in q(a.y)..q(b.y) { for i in q(a.x)..q(b.x) { cells.insert((j, i)); } } }
    for (j, i) in cells { let c = vec2(i as f32 + 0.5, j as f32 + 0.5) * 5.0; let under = plan.blds.iter().any(|b| { let (lo, hi) = b.rect(); c.cmpgt(lo).all() && c.cmplt(hi).all() }); out.yaw("clutter/dock", vec3(c.x, DECK_Y - if under { 0.4 } else { 0.0 }, c.y), if (i + j) % 2 == 0 { 0.0 } else { S }, WHITE) } }
/// Inclined timber way: pitched deck segments, posts dropped into the bed.
fn ramp(r: (Vec2, Vec2, f32, f32), out: &mut Out) { let (a, b, ya, yb) = r; let d = b - a; let run = d.length().max(0.1); let u = d / run; let l = run.hypot(yb - ya); let n = (l / 5.0).ceil().max(1.0) as i32; let yaw = (-u.x).atan2(-u.y); let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x((yb - ya).atan2(run));
    for i in 0..n { let t = (i as f32 + 0.5) / n as f32; let p = a.lerp(b, t); out.put("clutter/dock", vec3(p.x, ya + (yb - ya) * t, p.y), rot, 1.0, WHITE) } }
/// Masonry skin over the downstream face, parapets on both sides of the crest road.
fn dam(d: &Dam, g: &Ground, out: &mut Out) { let n = ((d.x1 - d.x0) / 5.0).round() as i32; for i in 0..n { let x = d.x0 + 5.0 * (i as f32 + 0.5); let lo = g.h(vec2(x - 2.4, d.z + 1.2)).min(g.h(vec2(x + 2.4, d.z + 1.2))); let mut y = d.crest - 4.0; while y + 4.0 > lo { out.yaw("kit/brick/wall", vec3(x, y, d.z + 0.15), S, WHITE); y -= 4.0 }
        out.yaw("kit/brick/parapet", vec3(x, d.crest, d.z - 0.1), S, WHITE); if i % 4 != 1 { out.yaw("kit/brick/parapet", vec3(x, d.crest, d.z - 11.0), N, WHITE) } } }

/// Ragged strips that lie on the ground where it meets walls and roads. 5 m long; `_b` continues the pattern of `_a` so alternating pieces run on without a break.
pub fn register(reg: &mut MeshRegistry) { for (n, m) in [("soil", Mat::EdgeSoil), ("gravel", Mat::EdgeGravel), ("scree", Mat::EdgeScree)] { for (s, u0) in [("a", 0.0f32), ("b", 2.5)] { let name = format!("world/edge_{n}_{s}"); if reg.get(&name).is_some() { continue }
    // touching line along z = 0, breaking up toward -Z
    let mut d = MeshData::new(); for k in 0..=2 { for q in 0..2 { let t = k as f32 / 2.0; let mut v = Vertex::new(vec3(t * 5.0 - 2.5, 0.0, -(q as f32)), Vec3::Y, vec2(u0 + t * 2.5, q as f32)); v.mat = m as u8; v.col = [255, 255, 255, v.col[3]]; d.verts.push(v) } } for k in 0..2u32 { let i = k * 2; d.idx.extend([i, i + 2, i + 3, i, i + 3, i + 1]) } reg.add_lods(&name, vec![(d, 60.0)], vec![]); } } }
pub fn edges(plan: &Plan, g: &Ground, out: &mut Out) { if out.reg.get("world/edge_soil_a").is_none() { return }
    let rects: Vec<(Vec2, Vec2)> = plan.blds.iter().map(|b| b.rect()).collect(); let inside = |p: Vec2, r: &(Vec2, Vec2), k: f32| p.cmpgt(r.0 - k).all() && p.cmplt(r.1 + k).all(); let decked = |p: Vec2| plan.decks.iter().any(|r| inside(p, r, 1.0));
    let lay = |out: &mut Out, kind: &str, k: usize, p: Vec2, o: Vec2, lift: f32| { let m = p + o * 0.5; let rot = Quat::from_rotation_arc(Vec3::Y, g.n(m)) * Quat::from_rotation_y((-o.x).atan2(-o.y)); out.put(&format!("world/edge_{kind}_{}", ["a", "b"][k % 2]), vec3(p.x, g.h(m) - (rot * vec3(0.0, 0.0, -0.5)).y + lift, p.y), rot, 1.0, WHITE) };
    for (n, r) in rects.iter().enumerate() { let mut k = 0; for (a, u, o, l) in [(vec2(r.0.x, r.0.y), Vec2::X, -Vec2::Y, r.1.x - r.0.x), (vec2(r.1.x, r.0.y), Vec2::Y, Vec2::X, r.1.y - r.0.y), (vec2(r.1.x, r.1.y), -Vec2::X, Vec2::Y, r.1.x - r.0.x), (vec2(r.0.x, r.1.y), -Vec2::Y, -Vec2::X, r.1.y - r.0.y)] { for i in 0..(l / 5.0).round() as i32 { k += 1; let p = a + u * (i as f32 * 5.0 + 2.5); if rects.iter().enumerate().any(|(q, r)| q != n && inside(p + o * 0.5, r, 0.0)) || decked(p) { continue } lay(out, "soil", k, p + o * 0.12, o, 0.025) } } }
    // road shoulders: only where the strip really borders open ground
    let open: Vec<Vec2> = crate::terrain::open_ends(plan).into_iter().map(|e| e.1).collect(); let hard = |p: Vec2| g.road[Ground::idx(p)] > 150; for r in plan.roads.iter().filter(|r| r.half > 2.0 && matches!(r.cover, Cover::Asphalt | Cover::Gravel)) { let l = crate::terrain::road_line(r); for side in [-1.0f32, 1.0] { let (mut s, mut k) = (2.5f32, 0usize); for w in l.windows(2) { let d = w[1] - w[0]; let len = d.length(); if len < 1e-3 { continue } let u = d / len; while s <= len { let c = w[0] + u * s; s += 5.0; k += 1; let o = u.perp() * side; let p = c + o * (r.half - 0.1); if r.bridges.iter().any(|b| crate::terrain::seg_dist(c, b.0, b.1).0 < 8.0) || [-2.0f32, 0.0, 2.0].iter().any(|t| hard(p + o * 1.3 + u * *t)) || rects.iter().any(|q| inside(p + o * 0.6, q, 0.3)) || g.h(p) < 0.4 || open.iter().any(|e| e.distance(c) < 21.0) { continue } lay(out, "gravel", k, p, o, 0.03) } s -= len } } } }

/// Standing crops as 4 m patches in rows (`nature/crop_<kind>_a`), 2 m ones (`_s`) along the edges and lanes. Never solid.
pub fn crops(plan: &Plan, g: &Ground, out: &mut Out) {
    for (n, f) in plan.crops.iter().enumerate() { if f.poly.len() < 3 { continue } let (lo, hi) = f.bounds(); let c = (lo + hi) * 0.5; let rot = Quat::from_rotation_y(f.rows); let (u, v) = (rot * Vec3::X, rot * Vec3::Z); let (u, v) = (vec2(u.x, u.z), vec2(v.x, v.z)); let m = ((hi - lo).length() * 0.5 / 4.0).ceil().min(200.0) as i32; let k = f.height / f.kind.full(); let name = f.kind.mesh();
        // one patch fits when its corners do; what does not fit whole is tried in quarters
        let fits = |q: Vec2, r: f32| [(0., 0.), (-1., -1.), (1., -1.), (-1., 1.), (1., 1.), (0., 1.), (0., -1.), (1., 0.), (-1., 0.)].iter().all(|(a, b)| { let w = q + (u * *a + v * *b) * r; f.at(w) > 0.0 && w.abs().max_element() < WORLD_HALF - 4.0 && g.road[Ground::idx(w)] < 60 && g.water_at(w).is_none() });
        let put = |out: &mut Out, q: Vec2, s: &str, i: i32, j: i32| { let h = math::hash2(i, j, 611 + n as u32); let nrm = g.n(q); let t = (232.0 + 23.0 * h) as u8; let half = if math::hash2(i, j, 612) < 0.5 { 0.0 } else { std::f32::consts::PI }; out.put_info(&format!("nature/crop_{name}_{s}"), vec3(q.x, g.h(q) - 0.03, q.y), Quat::from_rotation_arc(Vec3::Y, nrm) * Quat::from_rotation_y(f.rows + half), k * (0.96 + 0.08 * h), [t, t, t], crate::out::Info { harvest: None, surface: Surface::Foliage, solid: false }) };
        for j in -m..=m { for i in -m..=m { let q = c + u * (i as f32 * 4.0) + v * (j as f32 * 4.0); if fits(q, 1.9) { put(out, q, "a", i, j) } else { for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] { let w = q + u * a + v * b; if fits(w, 0.85) { put(out, w, "s", i * 2 + a as i32, j * 2 + b as i32) } } } } } } }

/// Little scenes wherever a walk would otherwise pass nothing: one glance, one reason to turn aside, sometimes something to take.
pub fn finds(seed: u64, plan: &Plan, g: &Ground, occ: &mut Occ, out: &mut Out) {
    const GAP: f32 = 60.0; let n = (2.0 * WORLD_HALF / GAP).ceil() as usize; let tile = |p: Vec2| { let q = ((p + WORLD_HALF) / GAP).clamp(Vec2::ZERO, Vec2::splat(n as f32 - 1.0)); (q.x as i32, q.y as i32) }; let mut near: Vec<Vec<Vec2>> = vec![vec![]; n * n]; let add = |near: &mut Vec<Vec<Vec2>>, p: Vec2| { let t = tile(p); near[t.1 as usize * n + t.0 as usize].push(p) };
    for b in &plan.blds { let (a, c) = b.rect(); add(&mut near, (a + c) * 0.5) } for l in &out.loot { add(&mut near, vec2(l.pos.x, l.pos.z)) } for p in &plan.pois { add(&mut near, p.pos) }
    let mut cand: Vec<(u32, Vec2)> = vec![]; let m = (2.0 * WORLD_HALF / 9.0) as i32; for j in 0..m { for i in 0..m { let h = |k| math::hash2(i, j, seed as u32 ^ k); cand.push(((h(901) * 4e9) as u32, vec2(i as f32 + h(902), j as f32 + h(903)) * 9.0 - WORLD_HALF)) } } cand.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.x.total_cmp(&b.1.x)));
    for (key, p) in cand { let h = g.h(p); if !(0.6..118.0).contains(&h) || g.n(p).y < 0.955 || occ.disc(p, 4.0) != 0 || plan.claimed(p) || plan.no_wild(p, 4.0) || g.water.iter().any(|w| (p - w.center).abs().cmplt(w.half + 3.0).all()) { continue } let t = tile(p); let mut ok = true; for b in -1..=1 { for a in -1..=1 { let (x, y) = (t.0 + a, t.1 + b); if ok && x >= 0 && y >= 0 && x < n as i32 && y < n as i32 { ok = !near[y as usize * n + x as usize].iter().any(|q| q.distance(p) < GAP) } } } if !ok { continue } add(&mut near, p);
        let mut r = math::Rng::new(key as u64 ^ seed); let yaw = r.f() * std::f32::consts::TAU; let rot = Quat::from_rotation_y(yaw); let col = CAR[r.below(8)]; let put = |out: &mut Out, m: &str, x: f32, z: f32, y: f32, k: f32, tint: [u8; 3]| { let o = rot * vec3(x, 0.0, z); let q = p + vec2(o.x, o.z); let nrm = g.n(q); out.put(m, vec3(q.x, g.h(q) - if m.starts_with("nature/rock") { 0.45 } else { 0.03 }, q.y), Quat::from_rotation_arc(Vec3::Y, nrm) * Quat::from_rotation_y(yaw + y), k, tint) }; let shore = h < 2.6; let before = out.objs.len();
        let pick = r.below(9); match if shore { 6 + pick % 3 } else { pick } {
            0 => { put(out, "clutter/campfire", 0., 0., 0., 1., WHITE); put(out, "nature/log_a", 0., 2.1, 0., 0.62, WHITE); put(out, "clutter/crate_wood", -2.2, -0.4, 0.4, 0.9, WHITE) }
            1 => { put(out, "clutter/car_pickup", 0., 0., 0., 1., col); put(out, "clutter/crate_wood", 1.9, 2.0, 0.3, 1., WHITE); put(out, "clutter/barrel", -1.8, 1.6, 0., 1., WHITE) }
            2 => { put(out, "clutter/picnic_table", 0., 0., 0., 1., WHITE); put(out, "clutter/planter", 2.4, 0.6, 1.5, 1., WHITE) }
            3 => { put(out, "nature/rock_l_a", 0., 0., 0., 0.8, WHITE); put(out, "clutter/tent", 0.4, -3.2, 0.2, 1., col); put(out, "clutter/barrel", 2.6, -2.2, 0., 1., WHITE) }
            4 => { put(out, "clutter/crate_stack", 0., 0., 0., 1., WHITE); put(out, "clutter/pallet", 1.9, 0.8, 0.5, 1., WHITE); put(out, "clutter/barrel", -1.6, 0.6, 0., 1., WHITE) }
            5 => { put(out, "clutter/hay_round", 0., 0., 0., 1., WHITE); put(out, "clutter/hay_round", 1.7, 0.9, 1.1, 1., WHITE); put(out, "clutter/fence_wood", 0., 2.4, 0., 1., WHITE) }
            6 => { put(out, "clutter/boat_small", 0., 0., 0., 1.1, col); put(out, "clutter/crate_wood", 1.9, 0.7, 0.5, 0.9, WHITE) }
            7 => { put(out, "nature/log_a", 0., 0., 0., 0.9, WHITE); put(out, "clutter/crate_wood", 1.2, 1.7, 0.2, 1., WHITE); put(out, "clutter/crate_wood", 0.2, 2.2, 0.8, 0.8, WHITE) }
            _ => { put(out, "clutter/bench", 0., 0., 0., 1., WHITE); put(out, "clutter/sign_road", 1.8, 0.6, 0.2, 1., WHITE); put(out, "nature/stump_a", -1.9, 0.2, 0., 0.9, WHITE) } }
        if r.chance(0.55) { let o = rot * vec3(-0.3, 0.0, -1.9); let q = p + vec2(o.x, o.z); let kind = if r.chance(0.16) { LootKind::Chest } else { LootKind::Floor }; out.loot.push(LootSpot { pos: vec3(q.x, g.h(q) + 0.05, q.y), yaw, kind }); occ.mark_disc(q, 1.2, SOLID) } for o in &out.objs[before..] { occ.mark_obj(o, out.reg, 0.4, SOLID) } } }

/// Last word on loot, after everything solid stands: a spot that overlaps a collider, or that nobody could stand beside, moves to the nearest clear place at its own level within reach of where it was meant to be. Loot of a building keeps its index so `BldInfo::loot` stays valid; a spot outdoors with no clear place near is dropped.
pub fn settle_loot(g: &Ground, infos: &[crate::building::BldInfo], out: &mut Out) {
    use pal_core::phys::*; use rayon::prelude::*; let inside = infos.iter().map(|f| f.loot.end).max().unwrap_or(0); let xz = |v: Vec3| vec2(v.x, v.z);
    let mut w = PhysWorld::new(HeightField::flat(513, 4.0, -500.0)); for (i, o) in out.objs.iter().enumerate() { if o.solid { w.add_all(&out.reg.asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } }
    let done: Vec<Option<LootSpot>> = out.loot.par_iter().enumerate().map(|(k, l)| {
        let mut sh: Vec<Near> = vec![]; w.gather(l.pos - vec3(4.0, 1.0, 4.0), l.pos + vec3(4.0, 2.6, 4.0), &mut sh);
        let hit = |c: Vec3, r: f32, lo: f32, hi: f32| sh.iter().any(|s| { let (a, b) = (s.lo, s.hi); a.x < c.x + r && b.x > c.x - r && a.z < c.z + r && b.z > c.z - r && b.y > c.y + lo + 0.02 && a.y < c.y + hi && capsule_shape(&s.shape, c + Vec3::Y * (lo + r), c + Vec3::Y * (hi - r).max(lo + r + 0.01), r).is_some_and(|h| h.1 > 0.0) });
        let (half, high) = match l.kind { LootKind::Chest => (0.28, 0.80), LootKind::AmmoBox => (0.16, 0.78), _ => (0.15, 0.78) }; let room = k < inside; let level = |c: Vec3| { let h = g.h(xz(c)); if room || (l.pos.y - g.h(xz(l.pos))).abs() > 0.4 { l.pos.y.max(h) } else { h + 0.04 } };
        let clear = |c: Vec3, yaw: f32| { let side = Quat::from_rotation_y(yaw) * Vec3::X; let ends: &[f32] = if l.kind == LootKind::Chest { &[-0.28, 0.0, 0.28] } else { &[0.0] }; if ends.iter().any(|e| hit(c + side * *e, half, 0.06, high)) { return false }
            (0..12).any(|a| { let d = math::yaw_dir(a as f32 * std::f32::consts::FRAC_PI_6); let s = c + d * 1.0; let y = level(s); (y - c.y).abs() < 0.7 && !hit(vec3(s.x, y, s.z), 0.36, 0.3, 1.8) && !hit(c + d * 0.62 + Vec3::Y * 0.3, 0.12, 0.3, 0.9)
                // the player aims from eye height: nothing may hang into that line
                && { let (e, t) = (vec3(s.x, y + 1.6, s.z), c + Vec3::Y * 0.25); (1..12).all(|q| { let p = t.lerp(e, q as f32 / 12.0); !hit(p, 0.05, -0.05, 0.05) }) } }) }; let door = |c: Vec3| infos.iter().flat_map(|f| &f.doors).any(|q| (q.pos.y - c.y).abs() < 1.0 && q.pos.distance(c) < 1.6);
        if clear(l.pos, l.yaw) { return Some(LootSpot { pos: l.pos, yaw: l.yaw, kind: l.kind }) }
        for ring in 1..=if room { 6 } else { 12 } { for a in 0..12 { let d = math::yaw_dir(a as f32 * std::f32::consts::FRAC_PI_6 + ring as f32 * 0.26); let c = l.pos + d * ring as f32 * 0.3; let c = vec3(c.x, level(c), c.z); if g.water_at(xz(c)).is_some() || c.y < 0.3 { continue } if room { // never into a doorway or through a wall
                if door(c) { continue }
                let m = (l.pos + c) * 0.5; if hit(m, 0.05, 0.5, 1.6) || hit(c, 0.05, 0.5, 1.6) || !sh.iter().any(|s| { let (a, b) = (s.lo, s.hi); a.x < c.x && b.x > c.x && a.z < c.z && b.z > c.z && b.y < c.y + 0.1 && b.y > c.y - 0.3 }) { continue } } if clear(c, l.yaw) { return Some(LootSpot { pos: c, yaw: l.yaw, kind: l.kind }) } } }
        if room { Some(LootSpot { pos: l.pos, yaw: l.yaw, kind: l.kind }) } else { None } }).collect(); out.loot = done.into_iter().flatten().collect();
}
