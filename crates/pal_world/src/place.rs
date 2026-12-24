//! Turns the authored plan's props, docks, bridges and loose loot into objects once terrain heights are known.
use crate::occ::*;
use crate::out::Out;
use crate::plan::*;
use crate::terrain::Ground;
use pal_core::math::Rng;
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
    let n = (l / 10.0).round().max(1.0) as i32; let step = l / n as f32; for i in 0..n { let p = a + u * (i as f32 + 0.5) * step; out.yaw("clutter/bridge_segment", vec3(p.x, y, p.y), yaw, WHITE); if i > 0 { let q = a + u * i as f32 * step; let gh = [(-1.5f32, -1.5f32), (1.5, -1.5), (-1.5, 1.5), (1.5, 1.5)].iter().map(|(x, z)| g.h(q + vec2(*x, *z))).fold(g.h(q), f32::min); let k = 0.62; let mut t = y - 0.7; while t > gh - 0.3 { out.put("kit/brick/foundation", vec3(q.x, t, q.y), Quat::from_rotation_y(yaw), k, WHITE); t -= 1.5 * k } } } }

/// How deep a log has to lie so that neither end hangs over a dip.
fn log_sink(out: &Out, g: &Ground, m: &str, q: Vec2, yaw: f32, k: f32) -> f32 {
    let Some((lo, hi)) = out.bounds(m) else { return 0.03 }; let rot = Quat::from_rotation_arc(Vec3::Y, g.n(q)) * Quat::from_rotation_y(yaw); let h = g.h(q);
    [(0.15f32, 0.5f32), (0.85, 0.5), (0.5, 0.15), (0.5, 0.85)].iter().map(|(a, b)| { let e = rot * (vec3(math::lerp(lo.x, hi.x, *a), 0.0, math::lerp(lo.z, hi.z, *b)) * k); h + e.y - g.h(q + vec2(e.x, e.z)) }).fold(0.0f32, f32::max).min(0.6) + 0.03
}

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

/// A ground strip of half length `e.x` and depth `e.y` (touching line z = 0, ragged side -Z) that narrows to nothing towards `to` (-1: -X, 1: +X). Texture `u` along, `v` from the touching line outwards.
fn closing(mat: Mat, e: Vec2, u: Vec2, v: Vec2, to: f32) -> MeshData { const N: u32 = 8; let mut m = MeshData::new(); for k in 0..=N { let t = k as f32 / N as f32; let w = math::smoothstep(0.0, 1.0, if to > 0.0 { 1.0 - t } else { t }).max(0.02); for q in 0..2 { let q = q as f32; let mut x = Vertex::new(vec3((t * 2.0 - 1.0) * e.x, 0.0, -q * e.y * w), Vec3::Y, vec2(math::lerp(u.x, u.y, t), math::lerp(v.x, v.y, q))); x.mat = mat as u8; x.col = [255, 255, 255, x.col[3]]; m.verts.push(x) } }
    for k in 0..N { let i = k * 2; m.idx.extend([i, i + 2, i + 3, i, i + 3, i + 1]) } m }

/// Ragged strips that lie on the ground where it meets walls and roads. 5 m long; `_b` continues the pattern of `_a` so alternating pieces run on without a break.
pub fn register(reg: &mut MeshRegistry) { for (n, m) in [("soil", Mat::EdgeSoil), ("gravel", Mat::EdgeGravel), ("scree", Mat::EdgeScree)] { for (s, u0) in [("a", 0.0f32), ("b", 2.5)] { let name = format!("world/edge_{n}_{s}"); if reg.get(&name).is_some() { continue }
    // touching line along z = 0, breaking up toward -Z
    let mut d = MeshData::new(); for k in 0..=2 { for q in 0..2 { let t = k as f32 / 2.0; let mut v = Vertex::new(vec3(t * 5.0 - 2.5, 0.0, -(q as f32)), Vec3::Y, vec2(u0 + t * 2.5, q as f32)); v.mat = m as u8; v.col = [255, 255, 255, v.col[3]]; d.verts.push(v) } } for k in 0..2u32 { let i = k * 2; d.idx.extend([i, i + 2, i + 3, i, i + 3, i + 1]) } reg.add_lods(&name, vec![(d, 60.0)], vec![]); } }
    // the last piece of a run: its ragged outer line comes in until it meets the road, so no strip stops with a square end
    for (s, u0) in [("a", 0.0f32), ("b", 2.5)] { for (e, to) in [("l", -1.0f32), ("r", 1.0)] { let name = format!("world/edge_gravel_end_{s}{e}"); if reg.get(&name).is_none() { reg.add_lods(&name, vec![(closing(Mat::EdgeGravel, vec2(2.5, 1.0), vec2(u0, u0 + 2.5), vec2(0.0, 1.0), to), 60.0)], vec![]); } } }
    for (n, sd) in [("a", 1u64), ("b", 2)] { let name = format!("world/pavement_{n}"); if reg.get(&name).is_none() { reg.add_lods(&name, vec![(pavement(sd, 0), 22.0), (pavement(sd, 1), 70.0), (pavement(sd, 2), 420.0)], vec![]); } }
    if reg.get("world/pavement_corner").is_none() { reg.add_lods("world/pavement_corner", vec![(corner(0), 22.0), (corner(1), 70.0), (corner(2), 420.0)], vec![]); } }
/// One stone seen from above: top, chamfer and short sides, nothing underneath. `lod` 1 leaves the chamfer out, 2 the sides too.
fn stone(m: &mut MeshData, lo: Vec2, hi: Vec2, top: f32, tip: (f32, f32), lod: u8) { let j = 0.008; let (lo, hi) = (lo + j, hi - j); let mid = (lo + hi) * 0.5; let b = if lod == 0 { 0.014 } else { 0.0 }; let y = |q: Vec2| top + (q.x - mid.x) * tip.0 + (q.y - mid.y) * tip.1;
    let mut quad = |v: [Vec3; 4]| { let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(Vec3::Y); let i = m.verts.len() as u32; let side = n.y < 0.3; for q in v { m.verts.push(Vertex::new(q, n, if side { vec2(q.x + q.z, q.y) } else { vec2(q.x, q.z) })) } m.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3]) };
    let ring = |g: f32, d: f32| [vec2(lo.x + g, lo.y + g), vec2(lo.x + g, hi.y - g), vec2(hi.x - g, hi.y - g), vec2(hi.x - g, lo.y + g)].map(|q| vec3(q.x, y(q) - d, q.y)); let (t, e, f) = (ring(b, 0.0), ring(0.0, b * 0.7), ring(0.0, 0.10)); quad(t);
    for k in 0..4 { let n = (k + 1) % 4; if lod == 0 { quad([t[k], e[k], e[n], t[n]]) } if lod < 2 { quad([e[k], f[k], f[n], e[n]]) } } }
/// `kerbs` and flag `rows` on a dark bed that shows in the joints; `lo..hi` is the whole piece.
fn flags(seed: u64, lod: u8, lo: Vec2, hi: Vec2, kerbs: &[(Vec2, Vec2)], rows: &[(Vec2, Vec2, u32)]) -> MeshData { let mut r = Rng::new(0x9a7e ^ seed); let mut col: Vec<[u8; 3]> = vec![]; let mut m = MeshData::new();
    let mut one = |a: Vec2, b: Vec2, top: f32, c: u32, tip: f32, l: u8| { let k = if tip > 0.0 { r.range(0.88, 1.08) } else { 1.0 }; let t = (tip * r.range(-0.005, 0.005), tip * r.range(-0.006, 0.006)); let top = top + tip * r.range(-0.003, 0.003); let n = m.verts.len(); stone(&mut m, a, b, top, t, l); col.extend(std::iter::repeat_n(mesh::mul_rgb(mesh::rgb(c), k), m.verts.len() - n)) };
    if lod > 1 { one(lo, hi, 0.030, 0x968E81, 0.0, 1) } else { for (a, b) in kerbs { one(*a, *b, 0.040, 0xADA596, 0.6, lod) } for (a, b, c) in rows { one(*a, *b, 0.030, *c, 1.0, lod) } one(lo, hi, 0.012, 0x5E574B, 0.0, 2) }
    let mut m = m.paint(Mat::Concrete, [255; 3]); for (v, c) in m.verts.iter_mut().zip(col) { v.col = [c[0], c[1], c[2], v.col[3]] } m }
/// Five metres of footway, 2.4 m deep: kerb stones along z = 0, worn flags of uneven length behind them (-Z). Tops at 3 to 4 cm: thin enough for feet that stand on the terrain below.
fn pavement(seed: u64, lod: u8) -> MeshData { let kerbs: Vec<(Vec2, Vec2)> = (0..5).map(|i| (vec2(i as f32 - 2.5, -0.20), vec2(i as f32 - 1.5, 0.0))).collect(); let mut rows = vec![];
    for (q, (z0, z1, xs)) in [(0.20f32, 0.95f32, [0.0f32, 0.9, 2.1, 3.0, 4.2, 5.0]), (0.95, 1.62, [0.0, 1.3, 2.2, 3.5, 4.3, 5.0]), (1.62, 2.40, [0.0, 0.7, 1.8, 2.7, 3.9, 5.0])].into_iter().enumerate() { let flip = (q as u64 + seed) % 2 == 0; for w in xs.windows(2) { let (a, b) = if flip { (5.0 - w[1], 5.0 - w[0]) } else { (w[0], w[1]) }; rows.push((vec2(a - 2.5, -z1), vec2(b - 2.5, -z0), [0x9C9384u32, 0x928B7F, 0xA39885][q])) } } flags(seed, lod, vec2(-2.5, -2.4), vec2(2.5, 0.0), &kerbs, &rows) }
/// Outer corner, 2.4 x 2.4 m: origin at the outer kerb corner, kerbs towards +Z and +X, flags to (-2.4, -2.4).
fn corner(lod: u8) -> MeshData { let mut kerbs = vec![(vec2(-0.2, -0.2), Vec2::ZERO)]; for (a, b) in [(-2.4f32, -1.3f32), (-1.3, -0.2)] { kerbs.push((vec2(a, -0.2), vec2(b, 0.0))); kerbs.push((vec2(-0.2, a), vec2(0.0, b))) } let mut rows = vec![];
    for (z0, z1, xs) in [(-0.95f32, -0.2f32, [-2.4f32, -1.5, -0.2]), (-1.62, -0.95, [-2.4, -1.0, -0.2]), (-2.4, -1.62, [-2.4, -1.3, -0.2])] { for w in xs.windows(2) { rows.push((vec2(w[0], z0), vec2(w[1], z1), [0x9C9384u32, 0x928B7F][(w[0] < -2.0) as usize])) } } flags(7, lod, Vec2::splat(-2.4), Vec2::ZERO, &kerbs, &rows) }
/// Footways: along both sides of town streets with real corners at the crossings, and before every shop, inn and office. No collider: feet stand on the terrain, so the flags may only stand 3 cm proud of it.
fn footways(plan: &Plan, g: &Ground, out: &mut Out) -> Vec<(Vec2, Vec2, Vec2)> {
    if out.reg.get("world/pavement_a").is_none() { return vec![] } let rects: Vec<(Vec2, Vec2)> = plan.blds.iter().map(|b| b.rect()).collect(); let inside = |p: Vec2, r: &(Vec2, Vec2), k: f32| p.cmpgt(r.0 - k).all() && p.cmplt(r.1 + k).all();
    let taken = |p: Vec2| { rects.iter().any(|r| inside(p, r, 0.15)) || g.water_at(p).is_some() || g.h(p) < 0.4 || plan.decks.iter().any(|r| inside(p, r, 1.0)) || plan.crop_at(p).is_some() || plan.claimed(p) }; let hard = |p: Vec2| { let k = Ground::idx(p); g.road[k] > 120 && g.t.splat_b[k][2] > 150 };
    struct Slab { m: Vec2, u: Vec2, e: Vec2 } let mut laid: Vec<Slab> = vec![];
    let over = |a: &Slab, b: &Slab| { let d = b.m - a.m; [(a, b), (b, a)].iter().all(|(p, q)| [(p.u, p.e.x), (p.u.perp(), p.e.y)].iter().all(|(x, e)| d.dot(*x).abs() < e + q.e.x * q.u.dot(*x).abs() + q.e.y * q.u.perp().dot(*x).abs() - 0.04)) };
    // `p`: origin on the kerb line, `f`: from the kerb over the flags, `m`: middle of the piece
    let mut put = |out: &mut Out, mesh: &str, p: Vec2, f: Vec2, m: Vec2, e: Vec2| { let s = Slab { m, u: f.perp(), e }; if laid.iter().any(|q| q.m.distance(m) < 1.3) { return } for a in [-0.9f32, 0.0, 0.9] { for b in [-0.8f32, 0.0, 0.8] { let q = m + s.u * (a * e.x) + f * (b * e.y); if taken(q) || ((if e.x < 2.0 { a == 0.0 && b == 0.0 } else { b > -0.5 }) && hard(q)) { return } } }
        let n = g.n(m); if n.y < 0.995 { return } for a in [-1.0f32, 0.0, 1.0] { for b in [-1.0f32, 0.0, 1.0] { let q = s.u * (a * e.x) + f * (b * e.y); let plane = g.h(m) - (n.x * q.x + n.z * q.y) / n.y; if !(-0.03..0.018).contains(&(g.h(m + q) - plane)) { return } } }
        let rot = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y((-f.x).atan2(-f.y)); let d = m - p; let low = if laid.iter().any(|q| over(q, &s)) { 0.012 } else { 0.0 }; out.put(mesh, vec3(p.x, g.h(m) + (n.x * d.x + n.z * d.y) / n.y - low, p.y), rot, 1.0, WHITE); laid.push(s) };
    let segs: Vec<(Vec2, Vec2, f32, bool)> = plan.roads.iter().filter(|r| r.street && r.half > 2.0 /* foot paths end at the kerb */).flat_map(|r| r.pts.windows(2).map(move |w| (w[0], w[1], r.half, r.cover == Cover::Asphalt))).filter(|s| s.0.distance(s.1) > 1.0).collect(); let dist = |p: Vec2, s: &(Vec2, Vec2, f32, bool)| crate::terrain::seg_dist(p, s.0, s.1).0;
    let mut runs: Vec<(Vec2, Vec2, Vec2, f32, bool)> = vec![];
    for (i, me) in segs.iter().enumerate().filter(|s| s.1.3) { let len = me.0.distance(me.1); let u = (me.1 - me.0) / len; let h = me.2 + 0.05; for side in [-1.0f32, 1.0] { let o = u.perp() * side; let n = (len / 0.1) as usize; let at = |k: usize| me.0 + u * (k as f32 * 0.1) + o * (h + 1.2);
        let cross: Vec<&(Vec2, Vec2, f32, bool)> = segs.iter().enumerate().filter(|(j, s)| *j != i && (0..=(len / 2.0) as usize).any(|k| dist(at(k * 20), s) < s.2 + 2.0)).map(|s| s.1).collect(); let stop = |k: usize| cross.iter().find(|s| dist(at(k), s) < s.2 + 0.05);
        // exact place where the kerb of a street that crosses at a right angle meets ours
        let edge = |s: &(Vec2, Vec2, f32, bool), t: f32, back: f32| { let v = (s.1 - s.0).normalize(); if s.3 && v.dot(u).abs() < 0.05 { Some((s.0 - me.0).dot(u) + back * (s.2 + 0.05)).filter(|q| (q - t).abs() < 0.4) } else { None } };
        let mut k = 0; while k <= n { if stop(k).is_some() { k += 1; continue } let a = k; while k <= n && stop(k).is_none() { k += 1 } let (mut t0, mut t1) = (a as f32 * 0.1, (k - 1) as f32 * 0.1); let ends = [a > 0, k <= n];
            for (q, back) in [(0usize, 1.0f32), (1, -1.0)] { if !ends[q] { continue } let (s, t) = if q == 0 { (stop(a - 1), t0) } else { (stop(k), t1) }; let Some(x) = s.and_then(|s| edge(s, t, back)) else { continue }; if t1 - t0 < 2.4 { continue }
                let c = me.0 + u * x + o * h; let d = u * back; let f = if vec2(d.y, -d.x).dot(o) > 0.5 { d } else { o }; put(out, "world/pavement_corner", c, f, c + (d + o) * 1.2, Vec2::splat(1.2)); if q == 0 { t0 = x + 2.4 } else { t1 = x - 2.4 } }
            let l = t1 - t0; if l < 2.6 { continue } let (s0, dir) = if ends[0] || !ends[1] { (me.0 + u * t0 + o * h, u) } else { (me.0 + u * t1 + o * h, -u) }; runs.push((s0, dir, o, l, ends[0] && ends[1])) } } }
    let mut i = 0; for (s, u, o, l, closed) in runs { let n = (l / 5.0 + 0.02).floor() as i32; let mut t: Vec<f32> = (0..n).map(|k| k as f32 * 5.0 + 2.5).collect(); if closed && l - n as f32 * 5.0 > 0.25 { t.push(if n == 0 { l * 0.5 } else { l - 2.5 }) } for t in t { let p = s + u * t; i += 1; if rects.iter().any(|q| inside(p + o * 1.2, q, 24.0)) { put(out, ["world/pavement_a", "world/pavement_b"][i % 2], p, o, p + o * 1.2, vec2(2.5, 1.2)) } } }
    for b in plan.blds.iter().filter(|b| matches!(b.usage, crate::building::Use::Shop | crate::building::Use::Inn | crate::building::Use::Office) && !b.porch && matches!(b.style, "brick" | "suburb" | "modern")) { let (lo, hi) = b.rect(); let f = math::yaw_dir(b.face as f32 * std::f32::consts::FRAC_PI_2); let o = vec2(f.x, f.z); let c = (lo + hi) * 0.5; let u = o.perp(); let (hw, hd) = (((hi - lo) * 0.5).dot(u.abs()), ((hi - lo) * 0.5).dot(o.abs()));
        for k in 0..(hw / 2.5).round() as i32 { let p = c + u * ((k as f32 + 0.5) * 5.0 - hw) + o * (hd + 2.62); i += 1; if laid_near(&plan.roads, p) { continue } put(out, ["world/pavement_a", "world/pavement_b"][i % 2], p, -o, p - o * 1.2, vec2(2.5, 1.2)) } }
    laid.into_iter().map(|s| (s.m, s.u, s.e)).collect()
}
/// The strip would reach into a street.
fn laid_near(roads: &[Road], p: Vec2) -> bool { roads.iter().filter(|r| r.street && r.cover == Cover::Asphalt).any(|r| r.pts.windows(2).any(|w| crate::terrain::seg_dist(p, w[0], w[1]).0 < r.half + 0.3)) }
/// Cars left at the side of a town street stand on the tar, wheels to the kerb, not on the footway.
pub fn kerbside(plan: &mut Plan) { let segs: Vec<(Vec2, Vec2, f32)> = plan.roads.iter().filter(|r| r.street && r.cover == Cover::Asphalt).flat_map(|r| r.pts.windows(2).map(move |w| (w[0], w[1], r.half))).filter(|s| s.0.distance(s.1) > 6.0).collect(); let claims = plan.claims.clone();
    let mut stood: Vec<Vec2> = vec![]; for q in plan.props.iter_mut().filter(|q| ["clutter/car_sedan", "clutter/car_pickup", "clutter/van"].contains(&q.mesh.as_str())) { if claims.iter().any(|c| q.p.cmpge(c.lo).all() && q.p.cmple(c.hi).all()) { continue } let d = math::yaw_dir(q.yaw); let d = vec2(d.x, d.z);
        for (i, s) in segs.iter().enumerate() { let u = (s.1 - s.0).normalize(); let t = (q.p - s.0).dot(u); let v = (q.p - s.0).dot(u.perp()); if d.dot(u).abs() < 0.94 || t < 3.0 || t > s.0.distance(s.1) - 3.0 || !(s.2 - 1.2..s.2 + 3.6).contains(&v.abs()) || s.2 < 3.0 { continue }
            let n = s.0 + u * t + u.perp() * (s.2 - 1.12) * v.signum(); if stood.iter().any(|w| w.distance(n) < 5.2) || segs.iter().enumerate().any(|(j, w)| j != i && crate::terrain::seg_dist(n, w.0, w.1).0 < w.2 + 4.0) { continue } q.p = n; stood.push(n); break } } }
/// Returns the footways: (middle, direction along the kerb, half size).
pub fn edges(plan: &Plan, g: &Ground, out: &mut Out) -> Vec<(Vec2, Vec2, Vec2)> { if out.reg.get("world/edge_soil_a").is_none() { return vec![] }
    let rects: Vec<(Vec2, Vec2)> = plan.blds.iter().map(|b| b.rect()).collect(); let inside = |p: Vec2, r: &(Vec2, Vec2), k: f32| p.cmpgt(r.0 - k).all() && p.cmplt(r.1 + k).all(); let decked = |p: Vec2| plan.decks.iter().any(|r| inside(p, r, 1.0));
    let lay = |out: &mut Out, kind: &str, k: usize, p: Vec2, o: Vec2, lift: f32| { let m = p + o * 0.5; let rot = Quat::from_rotation_arc(Vec3::Y, g.n(m)) * Quat::from_rotation_y((-o.x).atan2(-o.y)); out.put(&format!("world/edge_{kind}_{}", ["a", "b"][k % 2]), vec3(p.x, g.h(m) - (rot * vec3(0.0, 0.0, -0.5)).y + lift, p.y), rot, 1.0, WHITE) };
    let close = |out: &mut Out, kind: &str, k: usize, p: Vec2, o: Vec2, end: &str| { let m = p + o * 0.5; let rot = Quat::from_rotation_arc(Vec3::Y, g.n(m)) * Quat::from_rotation_y((-o.x).atan2(-o.y)); out.put(&format!("world/edge_{kind}_end_{}{end}", ["a", "b"][k % 2]), vec3(p.x, g.h(m) - (rot * vec3(0.0, 0.0, -0.5)).y + 0.03, p.y), rot, 1.0, WHITE) };
    for (n, r) in rects.iter().enumerate() { if plan.blds[n].piles { continue } let mut k = 0; for (a, u, o, l) in [(vec2(r.0.x, r.0.y), Vec2::X, -Vec2::Y, r.1.x - r.0.x), (vec2(r.1.x, r.0.y), Vec2::Y, Vec2::X, r.1.y - r.0.y), (vec2(r.1.x, r.1.y), -Vec2::X, Vec2::Y, r.1.x - r.0.x), (vec2(r.0.x, r.1.y), -Vec2::Y, -Vec2::X, r.1.y - r.0.y)] { for i in 0..(l / 5.0).round() as i32 { k += 1; let p = a + u * (i as f32 * 5.0 + 2.5); if rects.iter().enumerate().any(|(q, r)| q != n && inside(p + o * 0.5, r, 0.0)) || decked(p) { continue } lay(out, "soil", k, p + o * 0.12, o, 0.025) } } }
    let slabs = footways(plan, g, out); let walk: Vec<Vec2> = slabs.iter().map(|s| s.0).collect();
    // road shoulders: only where the strip really borders open ground
    let open: Vec<Vec2> = crate::terrain::open_ends(plan).into_iter().map(|e| e.1).collect(); let hard = |p: Vec2| g.road[Ground::idx(p)] > 150; for r in plan.roads.iter().filter(|r| r.half > 2.0 && r.cover == Cover::Asphalt) { let l = crate::terrain::road_line(r); for side in [-1.0f32, 1.0] { let (mut s, mut k) = (2.5f32, 0usize); let mut run: Vec<Option<(Vec2, Vec2, usize)>> = vec![]; for w in l.windows(2) { let d = w[1] - w[0]; let len = d.length(); if len < 1e-3 { continue } let u = d / len; while s <= len { let c = w[0] + u * s; s += 5.0; k += 1; let o = u.perp() * side; let p = c + o * (r.half - 0.1); if r.bridges.iter().any(|b| crate::terrain::seg_dist(c, b.0, b.1).0 < 8.0) || [-2.0f32, 0.0, 2.0].iter().any(|t| hard(p + o * 1.3 + u * *t)) || rects.iter().any(|q| inside(p + o * 0.6, q, 0.3)) || g.h(p) < 0.4 || open.iter().any(|e| e.distance(c) < 21.0) || walk.iter().any(|m| m.distance(p + o * 1.2) < 3.0)  || !(-2..=2).all(|t| g.t.splat_b[Ground::idx(p - o * 0.9 + u * (t as f32 * 3.0))][2] > 170) { run.push(None); continue } run.push(Some((p, o, k))) } s -= len }
            // a run of strips begins and ends with a closing piece; a single one between two gaps stays out
            for i in 0..run.len() { let Some((p, o, k)) = run[i] else { continue }; let has = |j: usize| run.get(j).is_some_and(|x| x.is_some()); let (back, on) = (i > 0 && has(i - 1), has(i + 1)); let kind = "gravel"; match (back, on) { (true, true) => lay(out, kind, k, p, o, 0.03), (false, false) => {} _ => { /* +X of a piece points against the road on its right side */ let e = if back == (side > 0.0) { "l" } else { "r" }; close(out, kind, k, p, o, e) } } } } }
    slabs
}

/// Standing crops as 4 m patches in rows (`nature/crop_<kind>_a`), 2 m ones (`_s`) along the edges and lanes. Never solid.
pub fn crops(plan: &Plan, g: &Ground, out: &mut Out) {
    for (n, f) in plan.crops.iter().enumerate() { if f.poly.len() < 3 { continue } let (lo, hi) = f.bounds(); let rot = Quat::from_rotation_y(f.rows); let (u, v) = (rot * Vec3::X, rot * Vec3::Z); let (u, v) = (vec2(u.x, u.z), vec2(v.x, v.z));
        // shifted by a metre where that brings the last row closer to the edge: never more than one bare metre
        let off = |d: Vec2| if (((hi - lo) * 0.5).dot(d.abs()) + 0.12).rem_euclid(2.0) >= 1.0 { 1.0 } else { 0.0 }; let c = (lo + hi) * 0.5 + u * off(u) + v * off(v); let m = ((hi - lo).length() * 0.5 / 4.0).ceil().min(200.0) as i32; let k = f.height / f.kind.full(); let name = f.kind.mesh();
        // one patch fits when its corners do; what does not fit whole is tried in quarters
        let fits = |q: Vec2, r: f32| [(0., 0.), (-1., -1.), (1., -1.), (-1., 1.), (1., 1.), (0., 1.), (0., -1.), (1., 0.), (-1., 0.)].iter().all(|(a, b)| { let w = q + (u * *a + v * *b) * r; f.at(w) > 0.0 && w.abs().max_element() < WORLD_HALF - 4.0 && g.road[Ground::idx(w)] < 60 && g.water_at(w).is_none() });
        let put = |out: &mut Out, q: Vec2, s: &str, i: i32, j: i32| { let h = math::hash2(i, j, 611 + n as u32); let nrm = g.n(q); let t = (232.0 + 23.0 * h) as u8; let half = if math::hash2(i, j, 612) < 0.5 { 0.0 } else { std::f32::consts::PI }; out.put_info(&format!("nature/crop_{name}_{s}"), vec3(q.x, g.h(q) - 0.03, q.y), Quat::from_rotation_arc(Vec3::Y, nrm) * Quat::from_rotation_y(f.rows + half), k * (1.0 + 0.06 * h), [t, t, t], crate::out::Info { harvest: None, surface: Surface::Foliage, solid: false }) };
        for j in -m..=m { for i in -m..=m { let q = c + u * (i as f32 * 4.0) + v * (j as f32 * 4.0); if fits(q, 1.9) { put(out, q, "a", i, j) } else { for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] { let w = q + u * a + v * b; if fits(w, 0.85) { put(out, w, "s", i * 2 + a as i32, j * 2 + b as i32) } } } } } } }

/// Little scenes wherever a walk would otherwise pass nothing: one glance, one reason to turn aside, sometimes something to take.
pub fn finds(seed: u64, plan: &Plan, g: &Ground, occ: &mut Occ, out: &mut Out) {
    const GAP: f32 = 60.0; let n = (2.0 * WORLD_HALF / GAP).ceil() as usize; let tile = |p: Vec2| { let q = ((p + WORLD_HALF) / GAP).clamp(Vec2::ZERO, Vec2::splat(n as f32 - 1.0)); (q.x as i32, q.y as i32) }; let mut near: Vec<Vec<Vec2>> = vec![vec![]; n * n]; let add = |near: &mut Vec<Vec<Vec2>>, p: Vec2| { let t = tile(p); near[t.1 as usize * n + t.0 as usize].push(p) };
    for b in &plan.blds { let (a, c) = b.rect(); add(&mut near, (a + c) * 0.5) } for l in &out.loot { add(&mut near, vec2(l.pos.x, l.pos.z)) } for p in &plan.pois { add(&mut near, p.pos) }
    let mut cand: Vec<(u32, Vec2)> = vec![]; let m = (2.0 * WORLD_HALF / 9.0) as i32; for j in 0..m { for i in 0..m { let h = |k| math::hash2(i, j, seed as u32 ^ k); cand.push(((h(901) * 4e9) as u32, vec2(i as f32 + h(902), j as f32 + h(903)) * 9.0 - WORLD_HALF)) } } cand.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.x.total_cmp(&b.1.x)));
    for (key, p) in cand { let h = g.h(p); if !(0.6..118.0).contains(&h) || g.n(p).y < 0.955 || occ.disc(p, 4.0) != 0 || plan.claimed(p) || plan.no_wild(p, 4.0) || g.water.iter().any(|w| (p - w.center).abs().cmplt(w.half + 3.0).all()) { continue } let t = tile(p); let mut ok = true; for b in -1..=1 { for a in -1..=1 { let (x, y) = (t.0 + a, t.1 + b); if ok && x >= 0 && y >= 0 && x < n as i32 && y < n as i32 { ok = !near[y as usize * n + x as usize].iter().any(|q| q.distance(p) < GAP) } } } if !ok { continue } add(&mut near, p);
        let mut r = math::Rng::new(key as u64 ^ seed); let yaw = r.f() * std::f32::consts::TAU; let rot = Quat::from_rotation_y(yaw); let col = CAR[r.below(8)]; let put = |out: &mut Out, m: &str, x: f32, z: f32, y: f32, k: f32, tint: [u8; 3]| { let o = rot * vec3(x, 0.0, z); let q = p + vec2(o.x, o.z); let nrm = g.n(q); out.put(m, vec3(q.x, g.h(q) - if m.starts_with("nature/rock") { 0.45 } else if m.starts_with("nature/log") { log_sink(out, g, m, q, yaw + y, k) } else { 0.03 }, q.y), Quat::from_rotation_arc(Vec3::Y, nrm) * Quat::from_rotation_y(yaw + y), k, tint) }; let shore = h < 2.6; let before = out.objs.len();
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

/// Last word on loot, after everything solid stands: a spot that overlaps a collider, or that nobody could stand beside, moves to the nearest clear place at its own level within reach of where it was meant to be. A spot with no clear place near is dropped, and `BldInfo::loot` of every building moves up with the list.
pub fn settle_loot(g: &Ground, infos: &mut [crate::building::BldInfo], out: &mut Out) {
    use pal_core::phys::*; use rayon::prelude::*; let inside = infos.iter().map(|f| f.loot.end).max().unwrap_or(0); let xz = |v: Vec3| vec2(v.x, v.z);
    let mut w = PhysWorld::new(HeightField::flat(513, 4.0, -500.0)); for (i, o) in out.objs.iter().enumerate() { if o.solid { w.add_all(&out.reg.asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } }
    let done: Vec<Option<LootSpot>> = out.loot.par_iter().enumerate().map(|(k, l)| {
        let mut sh: Vec<Near> = vec![]; w.gather(l.pos - vec3(4.0, 1.0, 4.0), l.pos + vec3(4.0, 2.6, 4.0), &mut sh);
        let hit = |c: Vec3, r: f32, lo: f32, hi: f32| sh.iter().any(|s| { let (a, b) = (s.lo, s.hi); a.x < c.x + r && b.x > c.x - r && a.z < c.z + r && b.z > c.z - r && b.y > c.y + lo + 0.02 && a.y < c.y + hi && capsule_shape(&s.shape, c + Vec3::Y * (lo + r), c + Vec3::Y * (hi - r).max(lo + r + 0.01), r).is_some_and(|h| h.1 > 0.0) });
        let (half, high) = match l.kind { LootKind::Chest => (0.28, 0.80), LootKind::AmmoBox => (0.16, 0.78), _ => (0.15, 0.78) }; let room = k < inside; let level = |c: Vec3| { let h = g.h(xz(c)); if room || (l.pos.y - g.h(xz(l.pos))).abs() > 0.4 { l.pos.y.max(h) } else { h + 0.04 } };
        let clear = |c: Vec3, yaw: f32| { let side = Quat::from_rotation_y(yaw) * Vec3::X; let ends: &[f32] = if l.kind == LootKind::Chest { &[-0.28, 0.0, 0.28] } else { &[0.0] }; if ends.iter().any(|e| hit(c + side * *e, half, 0.06, high)) { return false }
            // outdoors the whole body must fit on the slope, feet included
            let (turns, reach, feet) = if room { (12, 1.0, 0.3) } else { (16, 1.1, 0.08) }; (0..turns).any(|a| { let d = math::yaw_dir(a as f32 * std::f32::consts::TAU / turns as f32); let s = c + d * reach; let y = level(s); (y - c.y).abs() < 0.7 && !hit(vec3(s.x, y, s.z), 0.36, feet, 1.8) && !hit(c + d * 0.62 + Vec3::Y * 0.3, 0.12, 0.3, 0.9)
                // the player aims from eye height: nothing may hang into that line
                && { let (e, t) = (vec3(s.x, y + 1.6, s.z), c + Vec3::Y * 0.25); (1..12).all(|q| { let p = t.lerp(e, q as f32 / 12.0); !hit(p, 0.05, -0.05, 0.05) }) } }) }; let door = |c: Vec3| infos.iter().flat_map(|f| &f.doors).any(|q| (q.pos.y - c.y).abs() < 1.0 && q.pos.distance(c) < 1.6);
        if clear(l.pos, l.yaw) { return Some(LootSpot { pos: l.pos, yaw: l.yaw, kind: l.kind }) }
        for ring in 1..=if room { 6 } else { 12 } { for a in 0..12 { let d = math::yaw_dir(a as f32 * std::f32::consts::FRAC_PI_6 + ring as f32 * 0.26); let c = l.pos + d * ring as f32 * 0.3; let c = vec3(c.x, level(c), c.z); if g.water_at(xz(c)).is_some() || c.y < 0.3 { continue } if room { // never into a doorway or through a wall
                if door(c) { continue }
                let m = (l.pos + c) * 0.5; if hit(m, 0.05, 0.5, 1.6) || hit(c, 0.05, 0.5, 1.6) || !sh.iter().any(|s| { let (a, b) = (s.lo, s.hi); a.x < c.x && b.x > c.x && a.z < c.z && b.z > c.z && b.y < c.y + 0.1 && b.y > c.y - 0.3 }) { continue } } if clear(c, l.yaw) { return Some(LootSpot { pos: c, yaw: l.yaw, kind: l.kind }) } } }
        None /* no place a player can use: better no spot than a buried one */ }).collect();
    let mut kept = vec![0usize; done.len() + 1]; for (k, d) in done.iter().enumerate() { kept[k + 1] = kept[k] + d.is_some() as usize } for f in infos.iter_mut() { f.loot = kept[f.loot.start.min(done.len())]..kept[f.loot.end.min(done.len())] }
    out.loot = done.into_iter().flatten().collect();
}
