//! Props that only region `rig` uses: "Soundings", the salvage rig in the sea. Registered as `rig/<name>`. This file belongs to the region's designer.
//!
//! ALL PARTS SHARE ONE FRAME: x east, z south, y = 0 at sea level, origin in the middle of the moon pool. Every part is placed at (0, 0) with yaw 0 unless its
//! comment says otherwise. Floors: landing 1.3, stage in the pool 1.2, diving deck 6, main deck 10, roofs and helipad 14, crane walk 22, crane head 27.
//! Story: the depth surveyors of the Shoals lift their own first rig out of the sea. This one is SOUNDINGS 2, the catch on the rope is SOUNDINGS 1.
use crate::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::PI;

const SALT: S = s(Mat::MetalPainted, 0xEFE7D6);
/// Deck paint: sea green gone chalky; its darker brother for frames under the decks.
const GREY: S = s(Mat::MetalPainted, 0x6E958D);
const GREY_D: S = s(Mat::MetalPainted, 0x4E6A70);
const ROOM: S = s(Mat::MetalPainted, 0xEBE3D0);
const CLOTH: S = s(Mat::Fabric, 0xD9A23A); const COPPER: S = s(Mat::MetalPainted, 0xB8683C); const PLANK: S = s(Mat::WoodPlanks, 0xB08A5E);
/// Where the rope of the crane ends and the shackle of the wreck begins.
const HOOK: f32 = 11.93;
/// Floors.
pub const LAND: f32 = 1.3; pub const DIVE: f32 = 6.0; pub const MAIN: f32 = 10.0; pub const ROOF: f32 = 14.0; pub const WALK: f32 = 22.0;
/// Middle of a leg, middle of the crane, half the pool.
pub const LEG: f32 = 16.2; pub const CRANE: f32 = 9.5; const PH: f32 = 5.0;

// ---------- small tools ----------
type Hole = [f32; 4];
fn bb(k: &mut K, lo: Vec3, hi: Vec3, bev: f32, p: S) { k.b((lo + hi) * 0.5, hi - lo, bev, p) }
fn sbb(k: &mut K, lo: Vec3, hi: Vec3) { k.sb((lo + hi) * 0.5, hi - lo) }
/// Solid box: seen and felt.
fn so(k: &mut K, lo: Vec3, hi: Vec3, bev: f32, p: S) { bb(k, lo, hi, bev, p); sbb(k, lo, hi) }
fn along(a: Vec3, b: Vec3) -> Quat { let z = (b - a).normalize_or(Vec3::Z); let x = Vec3::Y.cross(z).normalize_or(Vec3::X); Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) }
/// Turn a sheet so that it looks towards `out`.
fn facing(mut m: MeshData, out: Vec3) -> MeshData { let n: Vec3 = m.idx.chunks(3).map(|c| { let [a, b, d] = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); (b - a).cross(d - a) }).sum(); if n.dot(out) < 0.0 { for v in &mut m.verts { let n = -v.n(); v.set_n(n) } for c in m.idx.chunks_mut(3) { c.swap(1, 2) } } m }
fn quad(k: &mut K, q: [Vec3; 4], out: Vec3, p: S) { let m = facing(grid(&[0.0, 1.0], &[0.0, 1.0], 30.0, |u, v| q[0].lerp(q[1], u).lerp(q[3].lerp(q[2], u), v)), out); k.put(m, p) }
/// Bar without end faces (its ends sit inside something else): 10 vertices instead of a box's 24, or 16 with hard edges. The light bake costs per vertex.
fn bar(k: &mut K, a: Vec3, b: Vec3, w: f32, h: f32, hard: bool, p: S) { let q = along(a, b); let c = [vec2(-w, -h), vec2(w, -h), vec2(w, h), vec2(-w, h), vec2(-w, -h)]; let m = grid(&[0.0, 1.0, 2.0, 3.0, 4.0], &[0.0, 1.0], if hard { 30.0 } else { 100.0 }, |u, v| { let e = c[u as usize] * 0.5; a.lerp(b, v) + q * vec3(e.x, e.y, 0.0) }); k.put(m, p) }
/// Rod of a few centimetres: three sides, no ends, 8 vertices.
fn wire(k: &mut K, a: Vec3, b: Vec3, w: f32, p: S) { let q = along(a, b); let m = grid(&[0.0, 1.0, 2.0, 3.0], &[0.0, 1.0], 130.0, |u, v| { let e = Vec2::from_angle(u.round() * 2.0944 + 0.5236) * w * 0.62; a.lerp(b, v) + q * vec3(e.x, e.y, 0.0) }); k.put(m, p) }
/// Turn a closed section so that its first face looks towards `out`.
fn first(mut m: MeshData, out: Vec3) -> MeshData { let n = m.idx.chunks(3).next().map_or(out, |c| { let [a, b, d] = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); (b - a).cross(d - a) }); if n.dot(out) < 0.0 { for v in &mut m.verts { let n = -v.n(); v.set_n(n) } for c in m.idx.chunks_mut(3) { c.swap(1, 2) } } m }
/// Hand rail from a to b (feet on the floor or on a slope), one bar in the middle, solid.
fn rail(k: &mut K, a: Vec3, b: Vec3) {
    let l = a.distance(b); let n = (l / 2.2).ceil().max(1.0) as i32; let u = Vec3::Y; if k.lod < 2 { let st = if k.lod == 1 && n > 3 { 2 } else { 1 }; for i in (0..=n).filter(|i| i % st == 0 || *i == n) { let p = a.lerp(b, i as f32 / n as f32); wire(k, p, p + u * 1.02, 0.045, INK) } wire(k, a + u * 0.52, b + u * 0.52, 0.035, INK) } { // hand rail: flat on top, wedge below, closed at the ends
        let q = along(a, b); let c = [vec2(-0.04, 1.065), vec2(0.04, 1.065), vec2(0.0, 1.0), vec2(-0.04, 1.065)]; let at = |i: usize, p: Vec3| p + q * vec3(c[i].x, 0.0, 0.0) + u * c[i].y; let m = grid(&[0.0, 1.0, 2.0, 3.0], &[0.0, 1.0], 10.0, |i, v| at(i.round() as usize, a.lerp(b, v))); k.put(first(m, u), SALT);
        if k.hi() { for (p, o) in [(a, a - b), (b, b - a)] { let o = o.normalize_or(Vec3::Z); let mut m = MeshData::new(); for i in 0..3 { let v = at(i, p); m.verts.push(Vertex::new(v, o, vec2(v.x + v.z, -v.y))) } m.idx.extend([0, 1, 2]); let n = (m.verts[1].p() - m.verts[0].p()).cross(m.verts[2].p() - m.verts[0].p()); if n.dot(o) < 0.0 { m.idx.swap(1, 2) } k.put(m, SALT) } } }
    let over = 1.06 * (b.y - a.y).abs() / l.max(0.01); k.sbr((a + b) * 0.5 + u * 0.53, vec3(0.07, 1.06, (l - over).max(0.1)), along(a, b)); // a tilted box would stick out past foot and head
}
/// Steel stair from foot to head, `w` wide. Rails on the left and right of somebody climbing.
fn stair(k: &mut K, a: Vec3, b: Vec3, w: f32, rails: (bool, bool), p: S) {
    let d = b - a; let run = vec2(d.x, d.z).length(); let yaw = (-d.x).atan2(-d.z); let n = (d.y / 0.27).round().max(2.0) as i32;
    k.at(t(a.x, a.y, a.z) * ry(yaw), |k| { let (dy, dz) = (d.y / n as f32, run / n as f32); let top = vec3(0.0, d.y, -run);
        if k.lod < 2 { for i in 0..n { let (y, z) = ((i + 1) as f32 * dy, -(i as f32 + 0.5) * dz); if k.lod == 1 && n > 8 && i % 2 == 0 { continue } let e = w * 0.5 - 0.02; let nose = k.hi() && w > 1.15; let (zf, zb) = (z + dz * 0.5 + 0.015, z - dz * 0.5 - 0.015); let c = [vec2(y, zb), vec2(y, zf), vec2(y - 0.06, zf), vec2(y, zb)];
            // folded plate: top, front, underside running up to the back edge; behind a painted nosing no front
            if nose { quad(k, [vec3(-e, y, zb), vec3(-e, y, zf), vec3(e, y, zf), vec3(e, y, zb)], Vec3::Y, p); quad(k, [vec3(-e, y - 0.002, zb), vec3(-e, y - 0.06, zf), vec3(e, y - 0.06, zf), vec3(e, y - 0.002, zb)], -Vec3::Y, p) } else { let m = grid(&[0.0, 1.0, 2.0, 3.0], &[-e, e], 10.0, |u, x| { let q = c[u.round() as usize]; vec3(x, q.x, q.y) }); k.put(first(m, Vec3::Y), p) }
            if nose { let (f, g, y1) = (z + dz * 0.5 + 0.022, z + dz * 0.5 - 0.03, y + 0.004); quad(k, [vec3(-e, y1, g), vec3(-e, y1, f), vec3(e, y1, f), vec3(e, y1, g)], Vec3::Y, AMBER); quad(k, [vec3(-e, y - 0.062, f), vec3(-e, y1, f), vec3(e, y1, f), vec3(e, y - 0.062, f)], Vec3::Z, AMBER) } } } else { k.beam(Vec3::Y * -0.05, top - Vec3::Y * 0.05, w, 0.1, 0.0, p) }
        for x in [-w * 0.5, w * 0.5] { bar(k, vec3(x, -0.02, 0.05), top + vec3(x, -0.06, 0.0), 0.05, 0.24, true, INK) }
        k.sramp(Vec3::ZERO, top, w, 0.2); if rails.0 { rail(k, vec3(-w * 0.5, 0.0, 0.0), top + vec3(-w * 0.5, 0.0, 0.0)) } if rails.1 { rail(k, vec3(w * 0.5, 0.0, 0.0), top + vec3(w * 0.5, 0.0, 0.0)) } });
}
/// Upright wall x0..x1, y0..y1: outer face at z = 0 looking -Z, `th` deep. Holes are (x0, x1, y0, y1). `bands`: paint up to a height.
fn wall(k: &mut K, x: (f32, f32), y: (f32, f32), th: f32, holes: &[Hole], bands: &[(f32, S)], inner: S) {
    let cut = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); v.dedup_by(|a, b| (*a - *b).abs() < 1e-3) }; let inside = |cx: f32, cy: f32| holes.iter().any(|h| cx > h[0] && cx < h[1] && cy > h[2] && cy < h[3]);
    let mut xs = vec![x.0, x.1]; for h in holes { xs.extend([h[0], h[1]].map(|v| v.clamp(x.0, x.1))) } cut(&mut xs); let mut ys = vec![y.0, y.1]; for h in holes { ys.extend([h[2], h[3]].map(|v| v.clamp(y.0, y.1))) } cut(&mut ys);
    let mut yb = ys.clone(); for b in bands { if b.0 > y.0 && b.0 < y.1 { yb.push(b.0) } } cut(&mut yb); let col = |cy: f32| bands.iter().find(|b| cy < b.0).or(bands.last()).map_or(inner, |b| b.1);
    // seen: a run of columns without a hole becomes one plate
    for (list, solid) in [(&yb, false), (&ys, true)] { for r in list.windows(2) { let cy = (r[0] + r[1]) * 0.5; let mut s0: Option<f32> = None; for i in 0..xs.len() { let open = i + 1 == xs.len() || inside((xs[i] + xs[i + 1]) * 0.5, cy); if !open { if s0.is_none() { s0 = Some(xs[i]) } continue }
        if let Some(a) = s0.take() { let (lo, hi) = (vec3(a, r[0], 0.0), vec3(xs[i], r[1], th)); if solid { sbb(k, lo, hi) } else {
            // only what can be seen: outer skin, lining, and the cut edges at an opening or a free end
            let v = |x: f32, y: f32, z: f32| vec3(x, y, z); quad(k, [v(lo.x, lo.y, 0.0), v(lo.x, hi.y, 0.0), v(hi.x, hi.y, 0.0), v(hi.x, lo.y, 0.0)], -Vec3::Z, col(cy)); quad(k, [v(lo.x, lo.y, th), v(lo.x, hi.y, th), v(hi.x, hi.y, th), v(hi.x, lo.y, th)], Vec3::Z, inner);
            for (x, o) in [(lo.x, -Vec3::X), (hi.x, Vec3::X)] { quad(k, [v(x, lo.y, 0.0), v(x, hi.y, 0.0), v(x, hi.y, th), v(x, lo.y, th)], o, col(cy)) } } } } } }
    for h in holes { for (y, o) in [(h[2], Vec3::Y), (h[3], -Vec3::Y)] { if y > ys[0] + 0.01 && y < ys[ys.len() - 1] - 0.01 { quad(k, [vec3(h[0], y, 0.0), vec3(h[1], y, 0.0), vec3(h[1], y, th), vec3(h[0], y, th)], o, inner) } } }
}
/// Raised frame round a hole of `wall`.
fn frame(k: &mut K, h: Hole, th: f32, w: f32, p: S) { if k.lod > 0 { let z = -0.05; let (x0, x1, y0, y1, e) = (h[0], h[1], h[2], h[3], w * 0.5); for (a, b, c, d) in [(x0 - e, x0 + e, y0, y1 + e), (x1 - e, x1 + e, y0, y1 + e), (x0, x1, y1 - e, y1 + e)] { quad(k, [vec3(a, c, z), vec3(b, c, z), vec3(b, d, z), vec3(a, d, z)], -Vec3::Z, p) } if y0 > 0.0 { quad(k, [vec3(x0, y0 - e, z), vec3(x1, y0 - e, z), vec3(x1, y0 + 0.02, z), vec3(x0, y0 + 0.02, z)], -Vec3::Z, p) } return } let (a, b) = (-0.05, th + 0.05); let mid = (a + b) * 0.5; for x in [h[0], h[1]] { let (e, y) = (w * 0.5, h[3] + w * 0.5); bar(k, vec3(x, h[2], mid), vec3(x, y, mid), w, b - a, true, p); quad(k, [vec3(x - e, y, a), vec3(x - e, y, b), vec3(x + e, y, b), vec3(x + e, y, a)], Vec3::Y, p) } bar(k, vec3(h[0], h[3], mid), vec3(h[1], h[3], mid), b - a, w, true, p); if h[2] > 0.0 { let (y0, y1) = (h[2] - w * 0.4, h[2] + 0.02); bar(k, vec3(h[0], (y0 + y1) * 0.5, mid), vec3(h[1], (y0 + y1) * 0.5, mid), b - a, y1 - y0, true, p) } }
/// Floor plate with its top at `y`, following a half breadth along x. Holes are (x0, x1, z0, z1). `step` = longest slice where the outline is curved.
fn floor(k: &mut K, y: f32, th: f32, x: (f32, f32), step: f32, hb: &dyn Fn(f32) -> f32, holes: &[Hole], top: S, under: S) {
    let mut xs = vec![x.0, x.1]; for h in holes { xs.extend([h[0], h[1]]) } let mut v = x.0 + step; while v < x.1 - 0.2 { xs.push(v); v += step } xs.retain(|v| *v >= x.0 && *v <= x.1); xs.sort_by(f32::total_cmp); xs.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    for w in xs.windows(2) { let c = (w[0] + w[1]) * 0.5; let mut hs: Vec<&Hole> = holes.iter().filter(|h| c > h[0] && c < h[1]).collect(); hs.sort_by(|a, b| a[2].total_cmp(&b[2])); let mut from: Option<f32> = None;
        for i in 0..=hs.len() { let to = hs.get(i).map(|h| h[2]); let a = |x: f32| from.unwrap_or(-hb(x)); let b = |x: f32| to.unwrap_or(hb(x)); if b(c) - a(c) > 0.05 {
            quad(k, [vec3(w[0], y, a(w[0])), vec3(w[0], y, b(w[0])), vec3(w[1], y, b(w[1])), vec3(w[1], y, a(w[1]))], Vec3::Y, top); quad(k, [vec3(w[0], y - th, a(w[0])), vec3(w[0], y - th, b(w[0])), vec3(w[1], y - th, b(w[1])), vec3(w[1], y - th, a(w[1]))], -Vec3::Y, under);
            sbb(k, vec3(w[0] - 0.01, y - th, a(c)), vec3(w[1] + 0.01, y, b(c))) } from = hs.get(i).map(|h| h[3]); } }
    for h in holes { let (y, d) = (y - (th + 0.015) * 0.5, th + 0.045); for z in [h[2], h[3]] { bar(k, vec3(h[0] - 0.04, y, z), vec3(h[1] + 0.04, y, z), 0.08, d, true, AMBER.k(0.8)) } for x in [h[0], h[1]] { bar(k, vec3(x, y, h[2]), vec3(x, y, h[3]), 0.08, d, true, AMBER.k(0.8)) } }
}
/// Round plate on a wall, `n` = away from the wall: no back.
fn disc(k: &mut K, c: Vec3, n: Vec3, r: f32, h: f32, segs: u32, p: S) { let m = cyl(r, r, h, k.segs(segs), k.bev(h * 0.4), 2); k.put(m.rot(Quat::from_rotation_arc(Vec3::Y, n)).at(c), p) }
/// Flat round pane.
fn pane(k: &mut K, c: Vec3, n: Vec3, r: f32, segs: u32, p: S) { let sg = k.segs(segs); let mut m = MeshData::new(); for i in 0..sg { let a = i as f32 / sg as f32 * 2.0 * PI; let v = vec3(a.cos() * r, 0.0, a.sin() * r); m.verts.push(Vertex::new(v, Vec3::Y, vec2(v.x, v.z))) } for i in 1..sg - 1 { m.idx.extend([0, i + 1, i]) } k.put(m.rot(Quat::from_rotation_arc(Vec3::Y, n)).at(c), p) }
/// Something flat stuck on a plate whose outside is -Z: front, and the two long edges. 12 vertices, no back, no ends.
fn stick(k: &mut K, a: Vec3, b: Vec3, w: f32, th: f32, p: S) { let d = (b - a).normalize_or(Vec3::X); let side = d.cross(Vec3::Z).normalize_or(Vec3::Y) * w * 0.5; let o = -Vec3::Z * th; let c = [-side, -side + o, side + o, side]; let m = grid(&[0.0, 1.0, 2.0, 3.0], &[0.0, 1.0], 30.0, |u, v| a.lerp(b, v) + c[u as usize]); k.put(facing(m, -Vec3::Z), p) }

// ---------- the rig ----------
/// Ranging pole from the sea bed (-14.7) to 24 m, 2.6 m thick. Origin on its own axis; the north-east one stands lower and carries the helipad.
fn leg(k: &mut K) {
    let (n, y0, h) = (5, -17.5f32, 8.3f32); for i in 0..n { let y = y0 + h * i as f32; k.bands(Vec3::Y * y, Vec3::Y * (y + h), 1.3, 16) }
    k.c(Vec3::Y * 24.0, 1.3, 0.9, 0.4, 16, 0.05, INK); k.sc(Vec3::Y * y0, 1.3, 41.9);
}
/// Bracing of one side, all of it under water and below every swimmer and keel. Stands on the north side; turned by quarters for the others.
fn brace(k: &mut K) {
    let z = -LEG; for (a, b) in [(vec3(-LEG, -4.0, z), vec3(LEG, -13.0, z)), (vec3(-LEG, -13.0, z), vec3(LEG, -4.0, z)), (vec3(-LEG, -3.8, z), vec3(LEG, -3.8, z))] { k.rod(a, b, 0.3, 8, GREY_D); k.sbr((a + b) * 0.5, vec3(0.5, 0.5, a.distance(b)), along(a, b)) }
}
/// Arms that hold a deck on the four legs, top flush with the deck.
fn arms(k: &mut K, y: f32, from: f32, th: f32) { for (x, z) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] { let (a, b) = (vec3(from * x, y - th * 0.5, from * z), vec3((LEG - 0.4) * x, y - th * 0.5, (LEG - 0.4) * z)); k.beam(a, b, 1.6, th, 0.0, GREY_D); k.sbr((a + b) * 0.5, vec3(1.6, th, a.distance(b)), along(a, b)) } }
/// Diving deck round the moon pool, with its hangers and the stage in the pool: a swimmer climbs onto the stage and takes the stair.
fn deck_dive(k: &mut K) {
    let h = |_: f32| 13.0f32; floor(k, DIVE, 0.4, (-13.0, 13.0), 99.0, &h, &[[-PH, PH, -PH, PH]], GREY, GREY_D); arms(k, DIVE - 0.02, 12.6, 0.6);
    for x in [-12.6f32, 12.6] { for z in [-12.6f32, 12.6] { so(k, vec3(x - 0.2, DIVE, z - 0.2), vec3(x + 0.2, MAIN - 0.4, z + 0.2), 0.0, GREY_D) } }
    let y = Vec3::Y * DIVE; let e = 12.9; let r = |k: &mut K, x0: f32, z0: f32, x1: f32, z1: f32| rail(k, vec3(x0, 0.0, z0) + y, vec3(x1, 0.0, z1) + y);
    r(k, -e, -e, e, -e); r(k, -e, e, e, e); r(k, -e, -e, -e, -0.9); r(k, -e, 0.2, -e, e); r(k, e, -e, e, -0.2); r(k, e, 0.9, e, e);
    let q = PH + 0.1; r(k, -q, -q, q, -q); r(k, -q, q, -3.4, q); r(k, -1.4, q, q, q); r(k, -q, -q, -q, -2.7); r(k, -q, -1.3, -q, q); r(k, q, -3.2, q, q);
    // stage and stair in the pool
    so(k, vec3(3.3, 0.95, 2.0), vec3(5.0, 1.2, 5.0), 0.0, GREY); so(k, vec3(3.3, DIVE - 0.3, -5.0), vec3(5.02, DIVE, -3.0), 0.0, GREY); stair(k, vec3(4.2, 1.2, 2.0), vec3(4.2, DIVE, -3.0), 1.3, (true, true), GREY); rail(k, vec3(3.36, DIVE, -5.0), vec3(3.36, DIVE, -3.0));
    for z in [2.2f32, 4.8] { wire(k, vec3(4.95, 1.2, z), vec3(4.95, DIVE - 0.4, z), 0.12, GREY_D) }
    seams(k, DIVE, 13.0, &[[-PH, PH, -PH, PH]]); wear(k, DIVE, &EDGE_DIVE, s(Mat::MetalPainted, 0x7A5A47)); wear(k, DIVE, &[(-0.6, -7.0, 2.4, 1.5), (6.4, -10.9, 2.3, 0.9), (-7.0, -2.0, 1.6, 0.9), (6.6, -3.9, 1.2, 0.9), (-6.6, 6.6, 1.7, 0.9), (-2.4, 6.4, 1.1, 0.9)], s(Mat::MetalPainted, 0x5F8580));
    // the place to land: a line of floats on the water, where a walker or runner comes down; no colliders
    { let c = vec3(-2.5, 0.05, 3.1); let r = 1.6f32; k.ring(c, r, 0.035, 28, INK); let n = if k.lod == 0 { 14 } else { 8 }; for i in 0..n { let a = i as f32 / n as f32 * 2.0 * PI; k.ball(c + vec3(a.cos() * r, 0.03, a.sin() * r), 0.17, 8, if i % 2 == 0 { CORAL } else { SALT }) } }
    // plank to the wreck
    so(k, vec3(-5.02, DIVE - 0.12, -2.6), vec3(-4.12, DIVE, -1.4), 0.0, TIMBER);
}
/// Stair out of the water, stair and ship's ladder to the diving deck, and gallery of the west landing. Turned by half a circle for the east one. The landing itself is three `clutter/dock`.
fn landing(k: &mut K) {
    stair(k, vec3(-15.0, LAND, 5.2), vec3(-15.0, DIVE, 0.2), 1.3, (true, true), GREY); stair(k, vec3(-15.0, LAND, -5.1), vec3(-15.0, DIVE, -0.9), 1.1, (true, true), GREY_D);
    stair(k, vec3(-15.0, -1.75, -12.3), vec3(-15.0, LAND, -7.52), 1.4, (true, true), GREY); // out of the sea on foot: its lowest step lies below a swimmer's feet
    so(k, vec3(-15.7, DIVE - 0.25, -0.9), vec3(-12.98, DIVE, 0.2), 0.0, GREY); rail(k, vec3(-15.64, DIVE, -0.9), vec3(-15.64, DIVE, 0.2));
    for z in [-7.2f32, 7.2] { let (a, b) = (vec3(-13.0, DIVE - 0.5, z), vec3(-18.6, LAND, z)); k.rod(a, b, 0.09, 6, GREY_D); bb(k, vec3(-19.0, 0.8, z - 0.15), vec3(-14.0, 1.04, z + 0.15), 0.0, GREY_D); bb(k, vec3(-14.3, 0.9, z - 0.12), vec3(-14.06, DIVE - 0.4, z + 0.12), 0.0, GREY_D); k.beam(vec3(-14.2, DIVE - 0.5, z), vec3(-12.9, DIVE - 0.2, z), 0.24, 0.24, 0.0, GREY_D); sbb(k, vec3(-14.3, 0.9, z - 0.12), vec3(-14.06, DIVE - 0.4, z + 0.12)) }
}
/// Rust that comes in from the edges: patches along the rails.
const EDGE_MAIN: [(f32, f32, f32, f32); 14] = [(14.2, -2.6, 0.7, 1.6), (14.3, 6.0, 0.6, 1.2), (14.1, 11.4, 0.8, 1.9), (10.4, 14.3, 2.0, 0.6), (2.2, 14.4, 1.5, 0.5), (-1.8, 14.2, 1.1, 0.7), (-3.2, -14.3, 1.4, 0.6), (4.8, -14.2, 1.7, 0.7), (11.0, -14.2, 1.6, 0.7), (14.2, -11.0, 0.7, 1.7), (5.7, -4.6, 0.6, 1.0), (5.6, 4.6, 0.6, 1.1), (3.4, -5.7, 1.3, 0.5), (3.6, 5.7, 1.2, 0.5)];
const EDGE_DIVE: [(f32, f32, f32, f32); 12] = [(12.3, -8.0, 0.6, 1.8), (12.2, 5.0, 0.7, 1.4), (12.3, 10.6, 0.6, 1.2), (7.0, 12.3, 1.9, 0.6), (-1.4, 12.3, 2.2, 0.6), (-9.0, 12.2, 1.6, 0.7), (-12.2, 9.0, 0.7, 1.7), (-12.3, 2.4, 0.6, 1.2), (-12.2, -11.4, 0.7, 1.1), (-6.0, -12.3, 2.2, 0.6), (2.0, -12.3, 1.8, 0.6), (11.0, -12.2, 1.5, 0.7)];
/// Joints of the deck plates every 5 m, left out over holes.
fn seams(k: &mut K, y: f32, h: f32, holes: &[Hole]) { if k.lod > 0 { return } let n = (h * 2.0 / 5.0) as i32; for i in 1..=n { let v = -h + 5.0 * i as f32; if v >= h { break } for along_x in [true, false] { for q in 0..(h * 2.0) as i32 { let (a, b) = (-h + q as f32, -h + q as f32 + 1.0); let m = (a + b) * 0.5; let (x, z) = if along_x { (m, v) } else { (v, m) }; if holes.iter().any(|o| x > o[0] - 0.6 && x < o[1] + 0.6 && z > o[2] - 0.6 && z < o[3] + 0.6) { continue } let w = 0.02; let e = if along_x { [vec3(a, y + 0.004, v - w), vec3(a, y + 0.004, v + w), vec3(b, y + 0.004, v + w), vec3(b, y + 0.004, v - w)] } else { [vec3(v - w, y + 0.004, a), vec3(v - w, y + 0.004, b), vec3(v + w, y + 0.004, b), vec3(v + w, y + 0.004, a)] }; quad(k, e, Vec3::Y, GREY.k(0.62)) } } } }
/// Main deck with the well over the pool and two ways up from the diving deck.
fn deck_main(k: &mut K) {
    let h = |_: f32| 15.0f32; let (wa, wb): (Hole, Hole) = ([10.9, 12.7, -5.6, -1.4], [-3.6, 0.6, 10.7, 12.5]); floor(k, MAIN, 0.4, (-15.0, 15.0), 99.0, &h, &[[-PH, PH, -PH, PH], wa, wb], GREY, GREY_D); arms(k, MAIN - 0.02, 14.6, 0.8);
    stair(k, vec3(11.8, DIVE, -6.0), vec3(11.8, MAIN, -1.4), 1.5, (true, true), GREY); stair(k, vec3(-4.0, DIVE, 11.6), vec3(0.6, MAIN, 11.6), 1.5, (true, true), GREY);
    let y = Vec3::Y * MAIN; let e = 14.9; let r = |k: &mut K, x0: f32, z0: f32, x1: f32, z1: f32| rail(k, vec3(x0, 0.0, z0) + y, vec3(x1, 0.0, z1) + y);
    r(k, -5.0, -e, e, -e); r(k, -e, e, e, e); r(k, -e, 12.7, -e, e); r(k, e, -e, e, -1.0); r(k, e, 1.0, e, e); // gate in the east rail, over the landing
    let q = PH + 0.1; r(k, -4.9, -q, q, -q); r(k, -4.9, q, -3.4, q); r(k, -1.4, q, q, q); r(k, q, -q, q, q); // gate over the open water of the pool
    for (x, z, a) in [(-1.0f32, -15.04f32, 0.0f32), (15.04, 8.6, -PI * 0.5), (-15.04, -9.0, PI * 0.5), (4.0, 15.04, PI)] { k.at(t(x, MAIN - 1.05, z) * ry(a), |k| { k.board(Vec3::ZERO, 7.6, 1.25, 0.08, SALT, Some(INK)); k.text(vec3(0.0, 0.0, -0.05), "SOUNDINGS 2", 0.72, 0.03, CORAL); if k.lod < 2 { for x in [-3.2f32, 3.2] { wire(k, vec3(x, 0.5, 0.0), vec3(x, 1.0, 0.1), 0.09, INK) } } }) }
    seams(k, MAIN, 15.0, &[[-PH, PH, -PH, PH], wa, wb]); wear(k, MAIN, &EDGE_MAIN, s(Mat::MetalPainted, 0x7A5A47)); wear(k, MAIN, &[(6.5, 12.6, 1.5, 1.0), (9.0, 6.4, 1.7, 0.9), (11.8, -0.4, 1.0, 0.8), (1.7, 11.6, 0.9, 0.8), (-3.6, 8.6, 1.0, 0.8), (-3.6, -10.2, 1.0, 0.8), (5.9, -5.0, 0.8, 1.0)], GREY.k(0.76));
    r(k, 10.8, -5.7, 10.8, -1.4); r(k, 12.8, -5.7, 12.8, -1.4); r(k, 10.8, -5.7, 12.8, -5.7); r(k, -3.7, 10.6, 0.6, 10.6); r(k, -3.7, 12.6, 0.6, 12.6); r(k, -3.7, 10.6, -3.7, 12.6);
}
/// Square lattice mast, half width `m`: four posts, and per bay a girt and one diagonal on every side, the diagonals running round it like the stair.
fn lattice(k: &mut K, m: f32, y0: f32, y1: f32, col: S) {
    let e = m - 0.14; for (x, z) in [(-e, -e), (e, -e), (-e, e), (e, e)] { bar(k, vec3(x, y0, z), vec3(x, y1, z), 0.28, 0.28, true, col) }
    let n = (((y1 - y0) / (2.0 * m)).round() as i32 / if k.lod == 2 { 2 } else { 1 }).max(1); let h = (y1 - y0) / n as f32; for f in 0..4 { k.at(ry(PI * 0.5 * f as f32), |k| for i in 0..n { let (a, b) = (y0 + h * i as f32, y0 + h * (i + 1) as f32); bar(k, vec3(-e, a + 0.1, -e), vec3(e, b - 0.1, -e), 0.13, 0.13, false, col); if k.lod < 2 { bar(k, vec3(-e, b - 0.08, -e), vec3(e, b - 0.08, -e), 0.15, 0.15, false, col) } }) }
    k.b(Vec3::Y * (y1 + 0.06), vec3(2.0 * m + 0.1, 0.16, 2.0 * m + 0.1), 0.0, INK);
}
/// Four walls and a roof: x0..x1, z0..z1, inner height to the roof slab. Holes per side in world numbers: (from, to, bottom, top).
fn room(k: &mut K, x: (f32, f32), z: (f32, f32), north: &[Hole], east: &[Hole], south: &[Hole], west: &[Hole]) {
    let y = (MAIN, ROOF - 0.3); let c = &[(MAIN + 0.95, TEAL.k(0.8)), (MAIN + 1.05, INK), (99.0f32, ROOM)]; let flip = |v: &[Hole]| -> Vec<Hole> { v.iter().map(|h| [-h[1], -h[0], h[2], h[3]]).collect() };
    let side = |k: &mut K, m: Mat4, u: (f32, f32), holes: &[Hole]| k.at(m, |k| { wall(k, u, y, 0.2, holes, c, ROOM); for h in holes { frame(k, *h, 0.2, 0.14, if h[2] > MAIN { INK } else { CORAL }); if h[2] > MAIN && k.lod < 2 { let m = (h[0] + h[1]) * 0.5; bar(k, vec3(m, h[2], 0.1), vec3(m, h[3], 0.1), 0.07, 0.07, false, INK) } }
        // rust runs down from the coping
        if k.lod == 0 { let n = ((u.1 - u.0) / 1.7) as i32; for q in 0..n { let x = u.0 + 0.5 + 1.7 * (q as f32 + 0.7 * hash2(q, n, 41)); if holes.iter().any(|h| x > h[0] - 0.2 && x < h[1] + 0.2) { continue } let (w, l) = (0.025 + 0.035 * hash2(q, n, 42), 0.4 + 1.2 * hash2(q, n, 43)); quad(k, [vec3(x - w, ROOF - 0.32, -0.006), vec3(x + w, ROOF - 0.32, -0.006), vec3(x + w * 0.3, ROOF - 0.32 - l, -0.006), vec3(x - w * 0.3, ROOF - 0.32 - l, -0.006)], -Vec3::Z, s(Mat::MetalPainted, 0xCDB294)) } } });
    side(k, t(0.0, 0.0, z.0), x, north); side(k, t(x.1, 0.0, 0.0) * ry(-PI * 0.5), z, east); side(k, t(0.0, 0.0, z.1) * ry(PI), (-x.1, -x.0), &flip(south)); side(k, t(x.0, 0.0, 0.0) * ry(PI * 0.5), (-z.1, -z.0), &flip(west));
    let e = 0.07; for (a, b) in [(vec3(x.0, 0.0, z.0), vec3(x.1, 0.0, z.0)), (vec3(x.0, 0.0, z.1), vec3(x.1, 0.0, z.1)), (vec3(x.0, 0.0, z.0), vec3(x.0, 0.0, z.1)), (vec3(x.1, 0.0, z.0), vec3(x.1, 0.0, z.1))] { let u = Vec3::Y * (ROOF - 0.15); let d = (b - a).normalize() * e; bar(k, a + u - d, b + u + d, 2.0 * e, 0.36, true, CORAL) }
    so(k, vec3(x.0, ROOF - 0.3, z.0), vec3(x.1, ROOF, z.1), 0.0, GREY);
}
const DOOR: f32 = MAIN + 2.4;
/// Crew room: doors east, south (to the pumps) and west (gallery over the landing); windows on the pool.
fn crew(k: &mut K) {
    room(k, (-15.0, -5.0), (-15.0, 5.0), &[[-12.0, -8.0, 11.1, 12.7]], &[[-11.0, -9.5, MAIN, DOOR], [-3.6, -0.6, 11.1, 12.7], [0.6, 3.6, 11.1, 12.7]], &[[-11.0, -9.5, MAIN, DOOR]], &[[0.0, 1.5, MAIN, DOOR], [-9.0, -5.0, 11.1, 12.7]]);
    so(k, vec3(-16.7, MAIN - 0.25, -1.0), vec3(-14.98, MAIN, 2.5), 0.0, GREY); let y = Vec3::Y * MAIN; rail(k, vec3(-16.64, 0.0, -1.0) + y, vec3(-16.64, 0.0, 1.0) + y); rail(k, vec3(-16.64, 0.0, -0.95) + y, vec3(-15.0, 0.0, -0.95) + y); // open towards the south: step off, 8.7 m to the landing
}
/// Pump room: doors north (the crew's), east and south; the stair to the roofs climbs along its south side.
fn pump(k: &mut K) {
    room(k, (-15.0, -5.0), (5.0, 12.6), &[[-11.0, -9.5, MAIN, DOOR]], &[[7.9, 9.4, MAIN, DOOR]], &[[-14.1, -12.6, MAIN, DOOR]], &[[7.0, 10.0, 11.1, 12.7]]);
    stair(k, vec3(-5.6, MAIN, 14.15), vec3(-10.2, ROOF, 14.15), 1.15, (true, true), GREY); so(k, vec3(-11.8, ROOF - 0.25, 12.58), vec3(-10.2, ROOF, 14.8), 0.0, GREY); rail(k, vec3(-11.74, ROOF, 12.6), vec3(-11.74, ROOF, 14.74)); rail(k, vec3(-11.8, ROOF, 14.74), vec3(-10.2, ROOF, 14.74));
}
/// Helipad on the short leg, a catwalk from the crew's roof, a stair from the main deck.
fn helipad(k: &mut K) {
    so(k, vec3(7.0, ROOF - 0.35, -21.0), vec3(21.0, ROOF, -7.0), 0.0, GREY); // ours: the plate with one clipped corner, in it the four stakes and the rail
    let flat = t(14.0, ROOF + 0.004, -14.0) * rx(-PI * 0.5); for (w, p) in [(10.6f32, SALT), (9.9, CORAL), (9.0, SALT)] { let m = facing({ let c = clipped(w, w, w * 0.22); let mut m = MeshData::new(); for v in &c { m.verts.push(Vertex::new(vec3(v.x, v.y, 0.0), Vec3::Z, *v)) } for i in 1..c.len() as u32 - 1 { m.idx.extend([0, i, i + 1]) } m }.transform(flat).at(Vec3::Y * (0.003 * (11.0 - w))), Vec3::Y); k.put(m, p) }
    for (i, h) in [5.0f32, 7.0, 4.0, 6.0].into_iter().enumerate() { let x = 14.0 + (i as f32 - 1.5) * 1.5; let l = h * 0.86; quad(k, [vec3(x - 0.36, ROOF + 0.016, -11.0), vec3(x + 0.36, ROOF + 0.016, -11.0), vec3(x + 0.36, ROOF + 0.016, -11.0 - l + if i % 2 == 0 { 0.5 } else { 0.0 }), vec3(x - 0.36, ROOF + 0.016, -11.0 - l + if i % 2 == 0 { 0.0 } else { 0.5 })], Vec3::Y, INK) } quad(k, [vec3(10.9, ROOF + 0.019, -13.0), vec3(17.1, ROOF + 0.019, -13.0), vec3(17.1, ROOF + 0.019, -13.6), vec3(10.9, ROOF + 0.019, -13.6)], Vec3::Y, INK);
    for (a, b) in [(vec3(7.0, 0.0, -21.0), vec3(21.0, 0.0, -21.0)), (vec3(21.0, 0.0, -21.0), vec3(21.0, 0.0, -7.0)), (vec3(21.0, 0.0, -7.0), vec3(7.0, 0.0, -7.0))] { let u = Vec3::Y * (ROOF - 0.17); bar(k, a + u, b + u, 0.12, 0.4, true, AMBER) }
    so(k, vec3(-5.02, ROOF - 0.25, -12.0), vec3(7.02, ROOF, -10.6), 0.0, GREY); rail(k, vec3(-5.0, ROOF, -11.94), vec3(7.0, ROOF, -11.94)); rail(k, vec3(-5.0, ROOF, -10.66), vec3(5.2, ROOF, -10.66));
    stair(k, vec3(5.9, MAIN, -6.0), vec3(5.9, ROOF, -10.6), 1.3, (true, true), GREY); so(k, vec3(8.3, MAIN, -8.5), vec3(8.7, ROOF - 0.35, -8.1), 0.0, GREY_D); so(k, vec3(14.3, MAIN, -8.5), vec3(14.7, ROOF - 0.35, -8.1), 0.0, GREY_D);
    k.beam(vec3(14.8, MAIN - 0.4, -12.0), vec3(20.4, ROOF - 0.4, -12.0), 0.3, 0.3, 0.0, GREY_D); k.beam(vec3(11.0, MAIN - 0.4, -14.8), vec3(11.0, ROOF - 0.4, -20.4), 0.3, 0.3, 0.0, GREY_D);
}
/// The rig's crane mast. Origin on its axis at sea level: stands at (CRANE, CRANE).
fn crane_mast(k: &mut K) { mast(k, MAIN, 6, AMBER) }
/// CRANE KIT, shared with the city's tower crane. Mast on the Y axis from `base`, `flights` of 2 m wound round it (each a quarter turn, 5 m across in all), then
/// the walk ring with its hatch on the +Z side, a cab on +X, a gap in the rail on the corner (-X, -Z) for the jib's walk, and 5 m more of mast.
pub fn mast(k: &mut K, base: f32, flights: usize, col: S) {
    let walk = base + 2.0 * flights as f32; let first = (4 - flights % 4) % 4; let c = 1.9f32; let m = 1.2f32; lattice(k, m, base, walk + 5.0, col); sbb(k, vec3(-m, base, -m), vec3(m, walk + 5.0, m));
    let corner = [vec2(-c, c), vec2(-c, -c), vec2(c, -c), vec2(c, c)]; let e = 0.6;
    for i in 0..flights { let (a, b) = (corner[(i + first) % 4], corner[(i + first + 1) % 4]); let d = (b - a).normalize(); let (y0, y1) = (base + 2.0 * i as f32, base + 2.0 * (i + 1) as f32); let (p, q) = (a + d * e, b - d * e);
        stair(k, vec3(p.x, y0, p.y), vec3(q.x, y1, q.y), 1.15, (true, true), GREY); if i + 1 < flights { so(k, vec3(b.x - e - 0.01, y1 - 0.2, b.y - e - 0.01), vec3(b.x + e + 0.01, y1, b.y + e + 0.01), 0.0, GREY); let o = b + d * e; let s = d.perp() * e; let w = |v: Vec2| vec3(v.x, y1, v.y); rail(k, w(o + s), w(o - s)); let n = if s.dot(b) > 0.0 { s } else { -s }; rail(k, w(b + n - d * e), w(b + n + d * e)) } }
    // ring with a hatch on its south side, long enough that nobody going up the last flight but one meets the ring with his head
    let h = 2.5f32; floor(k, walk, 0.25, (-h, h), 99.0, &|_| 2.5, &[[-m, m, -m, m], [-1.3, 1.3, 1.3, h], [1.3, h, 0.2, h]], GREY, GREY_D); let y = Vec3::Y * walk; let r = |k: &mut K, x0: f32, z0: f32, x1: f32, z1: f32| rail(k, vec3(x0, 0.0, z0) + y, vec3(x1, 0.0, z1) + y); let f = 2.44;
    r(k, -f, -1.3, -f, f); r(k, -1.3, -f, f, -f); r(k, f, -f, f, -1.2); r(k, -f, f, -1.3, f); r(k, m, 0.14, f, 0.14);
    // cab: open towards the ring, a window all round
    let (x0, x1) = (2.5f32, 4.7f32); so(k, vec3(x0 - 0.02, walk - 0.2, -1.2), vec3(x1, walk, 1.2), 0.0, GREY); so(k, vec3(x0, walk + 2.3, -1.2), vec3(x1, walk + 2.5, 1.2), 0.0, ROOM); so(k, vec3(x1 - 0.12, walk, -1.2), vec3(x1, walk + 1.0, 1.2), 0.0, ROOM); so(k, vec3(x0, walk, 0.2), vec3(x0 + 0.12, walk + 1.0, 1.2), 0.0, ROOM); for z in [-1.2f32, 1.08] { so(k, vec3(x0, walk, z), vec3(x1, walk + 1.0, z + 0.12), 0.0, ROOM); for x in [x0, x1 - 0.12] { so(k, vec3(x, walk + 1.0, z), vec3(x + 0.12, walk + 2.3, z + 0.12), 0.0, ROOM) } }
}
/// The rig's jib: over the pool, its walk ends over open water. Placed turned by 45 degrees, so that it points north-west.
fn crane_jib(k: &mut K) { jib(k, WALK, 19.0, 10.0, true, AMBER); // trolley under the two chords, the rope from it down to the shackle of the wreck
    k.b(vec3(0.0, WALK + 2.72, -16.26), vec3(1.6, 0.2, 0.9), 0.03, INK); for x in [-0.62f32, 0.62] { for z in [-0.3f32, 0.3] { k.rod(vec3(x - 0.13, WALK + 2.83, z - 16.26), vec3(x + 0.13, WALK + 2.83, z - 16.26), 0.1, 8, GALV) } } wire(k, vec3(0.0, WALK + 2.64, -16.26), vec3(0.0, HOOK, -16.26), 0.1, INK) }
/// CRANE KIT. Jib along -Z from the mast's axis, `len` long, its underside 2.8 m above the ring at `walk`; below it hangs a walk to `end`. `board`: the walk is
/// railed at its end and a diving board leaves it 45 degrees to the left; without it the end is open.
pub fn jib(k: &mut K, walk: f32, len: f32, end: f32, board: bool, col: S) {
    // three chords, zigzag between them, ties from the mast's head; the walk's wires hang from the two lower chords
    let (u, d, back) = (walk + 4.1, walk + 2.9, 7.0f32); let tip = vec3(0.0, d + 0.35, -len); let w = 0.62f32; for x in [-w, w] { bar(k, vec3(x, d, back), vec3(x, d, -len), 0.18, 0.18, false, col) } bar(k, vec3(0.0, u, back - 0.8), vec3(0.0, u, -3.0), 0.2, 0.2, false, col); bar(k, vec3(0.0, u, -3.0), tip, 0.2, 0.2, false, col);
    let n = [16, 8, 4][k.lod.min(2) as usize]; let top = |z: f32| if z > -3.0 { u } else { lerp(u, tip.y, (-3.0 - z) / (len - 3.0)) }; for i in 0..n { let (z0, z1) = (lerp(back - 0.8, -len, i as f32 / n as f32), lerp(back - 0.8, -len, (i + 1) as f32 / n as f32)); let m = (z0 + z1) * 0.5; for x in [-w, w] { wire(k, vec3(x, d, z0), vec3(0.0, top(m), m), 0.1, col); wire(k, vec3(0.0, top(m), m), vec3(x, d, z1), 0.1, col) } if k.lod < 2 { wire(k, vec3(-w, d, z0), vec3(w, d, z1), 0.08, col) } }
    for z in [-len * 0.68, back - 1.0] { for x in [-0.5f32, 0.5] { wire(k, vec3(x, walk + 5.1, 0.0), vec3(x * 0.4, top(z), z), 0.09, INK) } }
    k.sb(vec3(0.0, walk + 3.45, (back - len) * 0.5), vec3(1.3, 1.3, back + len)); so(k, vec3(-1.0, walk + 1.6, 5.2), vec3(1.0, walk + 3.7, 7.2), 0.0, INK);
    so(k, vec3(-0.6, walk - 0.2, -end), vec3(0.6, walk, -3.0), 0.0, GREY); for x in [-0.56f32, 0.56] { let e = if board && x < 0.0 { 1.6 - end } else { 0.1 - end }; rail(k, vec3(x, walk, e), vec3(x, walk, -4.4)); for z in [e, (e - 3.0) * 0.5] { wire(k, vec3(x, walk, z), vec3(x, walk + 2.9, z), 0.09, GREY_D) } }
    if board { rail(k, vec3(-0.56, walk, 0.06 - end), vec3(0.56, walk, 0.06 - end)); let q = Quat::from_rotation_y(PI * 0.25); let c = vec3(-0.72, walk - 0.06, -end + 0.53); k.br(c, vec3(1.0, 0.12, 1.2), 0.01, q, PLANK); k.sbr(c, vec3(1.0, 0.12, 1.2), q);
        // everything points to the board: worn mat where one turns, coral tip, arrow, and on the end rail the word
        let f = q * -Vec3::Z; let sd = q * Vec3::X; let at = |a: f32, b: f32, h: f32| vec3(c.x, walk + h, c.z) + f * a + sd * b; quad(k, [at(-1.2, -0.34, 0.012), at(-1.2, 0.34, 0.012), at(-0.5, 0.34, 0.012), at(-0.5, -0.34, 0.012)], Vec3::Y, s(Mat::Fabric, 0x6B4B3A)); quad(k, [at(0.36, -0.5, 0.006), at(0.36, 0.5, 0.006), at(0.605, 0.5, 0.006), at(0.605, -0.5, 0.006)], Vec3::Y, CORAL);
        for q in [-1.0f32, 1.0] { quad(k, [at(0.26, 0.0, 0.007), at(-0.02, 0.34 * q, 0.007), at(-0.2, 0.34 * q, 0.007), at(0.08, 0.0, 0.007)], Vec3::Y, SALT) }
        k.at(t(0.0, walk + 1.42, 0.06 - end) * ry(PI), |k| { k.board(Vec3::ZERO, 1.3, 0.62, 0.05, CORAL, Some(INK)); k.text(vec3(0.0, 0.12, -0.03), "DIVERS", 0.2, 0.01, SALT); k.line(&[vec2(-0.4, -0.16), vec2(0.36, -0.16)], 0.06, 0.012, t(0.0, 0.0, -0.035), SALT); k.line(&[vec2(0.2, -0.04), vec2(0.38, -0.16), vec2(0.2, -0.27)], 0.06, 0.012, t(0.0, 0.0, -0.035), SALT) }) }
}
/// The catch: a corner of the first rig after thirty years under water: a piece of deckhouse, the deck above it bent down like a dog's ear, and a stump of its
/// ranging pole. Origin on the rope's axis at sea level: hangs at (-2, -2). A chamber with two holes. Complete standing still; the fall belongs to Living world.
fn wreck(k: &mut K) {
    let h = 2.2f32; let f = DIVE - 0.3; let top = 8.2f32; let old = SALT.k(0.62); let weed = s(Mat::Fabric, 0x4F7A45); let wet = RUST.k(0.58);
    sbb(k, vec3(-h, 2.9, -h), vec3(h, f, h)); sbb(k, vec3(-h, top - 0.2, -h), vec3(h, top, h)); for x in [-h, h - 0.2] { for (a, b) in [(-h, -0.8f32), (0.8, h)] { sbb(k, vec3(x, f, a), vec3(x + 0.2, top - 0.2, b)) } } for z in [-h, h - 0.2] { sbb(k, vec3(-h, f, z), vec3(h, top, z + 0.2)) }
    // four sides: plates down to a torn lower edge, a belt of old paint, ribs, wet streaks, weed
    for i in 0..4 { let door = i % 2 == 1; k.at(ry(PI * 0.5 * i as f32) * t(0.0, 0.0, -h), |k| { let hole: &[Hole] = if door { &[[-0.8, 0.8, f, top - 0.2]] } else { &[] };
        let n = k.shapes.len(); wall(k, (-h, h), (f - 1.0, top), 0.2, hole, &[(DIVE + 0.7, RUST), (DIVE + 1.55, old), (99.0, RUST.k(0.9))], RUST.k(0.6)); k.shapes.truncate(n);
        let n = if k.lod == 0 { 9 } else { 4 }; for q in 0..n { let (a, b) = (lerp(-h, h, q as f32 / n as f32), lerp(-h, h, (q + 1) as f32 / n as f32)); let l = |v: i32| f - 1.7 - 1.2 * hash2(v + i * 9, 3, 7); let (la, lb) = (if q == 0 { f - 2.0 } else { l(q) }, if q + 1 == n { f - 2.0 } else { l(q + 1) }); let p = if q % 3 == 1 { RUST.k(0.8) } else { RUST }; for (z, o) in [(0.0f32, -Vec3::Z), (0.05, Vec3::Z)] { quad(k, [vec3(a, la, z), vec3(a, f - 1.0, z), vec3(b, f - 1.0, z), vec3(b, lb, z)], o, p) } }
        for q in 0..if k.lod == 0 { 18 } else { 6 } { let x = -2.05 + 4.1 * (q as f32 + 0.8 * hash2(q, i, 21)) / if k.lod == 0 { 18.0 } else { 6.0 }; if door && x.abs() < 1.05 { continue } let (w, y0, l) = (0.018 + 0.03 * hash2(q, i, 22), if door { top - 0.1 - 1.3 * hash2(q, i, 23) } else { 6.72 - 0.9 * hash2(q, i, 23) }, 0.7 + 1.5 * hash2(q, i, 24)); quad(k, [vec3(x - w, y0, -0.012), vec3(x + w, y0, -0.012), vec3(x + w * 0.4, y0 - l, -0.012), vec3(x - w * 0.4, y0 - l, -0.012)], -Vec3::Z, wet) }
        if k.lod < 2 { for x in [-h + 0.06, h - 0.06] { stick(k, vec3(x, f - 1.6, 0.0), vec3(x, top, 0.0), 0.16, 0.05, RUST.k(0.7)) } stick(k, vec3(-h, f - 0.1, 0.0), vec3(h, f - 0.1, 0.0), 0.12, 0.05, RUST.k(0.7)); for q in 0..5 { let x = -1.9 + 0.95 * q as f32 + 0.3 * hash2(q, i, 11); let l = 0.7 + 1.3 * hash2(q, i, 12); let (y, w) = (f - 0.16, 0.1); quad(k, [vec3(x - w, y, -0.055), vec3(x + w, y, -0.055), vec3(x + w * 0.3, y - l, -0.075), vec3(x - w * 0.3, y - l, -0.075)], -Vec3::Z, weed) } }
        if !door { k.text(vec3(0.0, 7.0, -0.014), "SOUNDINGS 1", 0.4, 0.02, SALT.k(0.9)); for x in [-1.2f32, 1.2] { disc(k, vec3(x, 6.15, 0.0), -Vec3::Z, 0.3, 0.07, 12, COPPER.k(0.7)); pane(k, vec3(x, 6.15, -0.085), -Vec3::Z, 0.2, 10, BLACK) } } }) }
    bb(k, vec3(-h + 0.05, f - 0.12, -h + 0.05), vec3(h - 0.05, f, h - 0.05), 0.0, PLANK.k(0.55));
    // its deck, twice bent, sticking out to the north and hanging down there, with what is left of a rail
    let prof = [(2.5f32, 8.26f32), (-2.3, 8.26), (-3.0, 7.7), (-3.25, 6.5)]; for w in prof.windows(2) { let (a, b) = (vec3(0.0, w[0].1, w[0].0), vec3(0.0, w[1].1, w[1].0)); let u = (b - a).normalize(); k.beam(a - u * 0.04, b + u * 0.04, 4.9, 0.12, 0.0, GREY.k(0.62)) } if k.lod < 2 { for (i, x) in [-2.3f32, -1.2, -0.1].iter().enumerate() { let l = 0.45 * i as f32; wire(k, vec3(*x, 8.3, 2.35), vec3(x + 0.2, 9.2 - l * 0.5, 2.5 + l), 0.06, INK.k(0.8)) } wire(k, vec3(-2.1, 9.2, 2.5), vec3(0.2, 8.75, 3.35), 0.06, INK.k(0.8)) }
    // stump of its ranging pole: the same bands, faded, broken off at the top; leans out to the north-east, where the beach is
    let (a, b) = (vec3(1.75, 1.9, -1.8), vec3(2.55, 13.4, -2.3)); for (q0, q1, p) in [(0.0f32, 0.1f32, INK.k(0.9)), (0.1, 0.55, CORAL.k(0.74)), (0.55, 0.7, CREAM.k(0.72)), (0.7, 0.85, INK.k(0.95)), (0.85, 1.0, CORAL.k(0.7))] { k.tube(&[a.lerp(b, q0), a.lerp(b, q1)], &[0.55], 16, p) } let n = if k.lod == 0 { 16 } else { 8 }; let m = along(a, b); let q = b - (b - a).normalize() * 0.02; let ed = |i: i32| { let an = i as f32 / n as f32 * 2.0 * PI; (vec3(an.cos() * 0.55, an.sin() * 0.55, 0.0), 0.75 + 0.65 * (an + 0.7).sin() + 0.28 * hash2(i % n, 5, 3)) }; let u = (b - a).normalize(); // broken off slantwise, the plate torn
    for i in 0..n { let ((p0, h0), (p1, h1)) = (ed(i), ed(i + 1)); let (v0, v1) = (q + m * p0, q + m * p1); let o = ((v0 + v1) * 0.5 - q).normalize(); let e = [v0, v1, v1 + u * h1 + o * 0.05, v0 + u * h0 + o * 0.05]; quad(k, e, o, CORAL.k(0.66)); quad(k, e.map(|p| p - o * 0.02), -o, RUST.k(0.55)) }
    k.sbr((a + b) * 0.5, vec3(0.9, 0.9, a.distance(b)), along(a, b));
    // sling, short of the deck's well
    for x in [-1.9f32, 1.9] { for z in [-1.9f32, 1.9] { wire(k, vec3(x, 8.3, z), vec3(0.0, 11.6, 0.0), 0.08, INK) } } k.b(vec3(0.0, HOOK - 0.23, 0.0), vec3(0.24, 0.5, 0.24), 0.04, AMBER);
}

// ---------- what people do here ----------
/// Rust and dirt on a deck: flat patches, thickest along the edges. Every patch: middle, half sizes.
fn wear(k: &mut K, y: f32, spots: &[(f32, f32, f32, f32)], p: S) {
    if k.lod > 1 { return } let n = if k.lod == 0 { 22u32 } else { 9 }; for (i, (x, z, a, b)) in spots.iter().enumerate() { let i = i as i32; for (ring, size, tone) in [(0, 1.0f32, 1.18f32), (1, 0.62, 1.0)] { let mut m = MeshData::new(); let c = vec3(*x, y + 0.006 + 0.001 * (i % 4) as f32 + 0.005 * ring as f32, *z); m.verts.push(Vertex::new(c, Vec3::Y, vec2(c.x, c.z)));
        for q in 0..n { let an = q as f32 / n as f32 * 2.0 * PI; let r = size * (0.55 + 0.35 * hash2(q as i32 / 3, i, 31 + ring) + 0.3 * hash2(q as i32, i, 33 + ring)); let v = c + vec3(an.cos() * a * r, 0.0, an.sin() * b * r); m.verts.push(Vertex::new(v, Vec3::Y, vec2(v.x, v.z))) } for q in 0..n { m.idx.extend([0, 1 + (q + 1) % n, 1 + q]) } k.put(m, p.k(tone)) } }
}
/// A hose on its reel, axis along x.
fn reel(k: &mut K, c: Mat4, hose: S) { k.at(c, |k| { for x in [-0.34f32, 0.34] { k.at(t(x, 0.62, 0.0) * rz(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.52, 0.035, 16, CORAL); for a in 0..2 { let d = Vec2::from_angle(a as f32 * PI * 0.5 + 0.4) * 0.52; wire(k, vec3(-d.x, 0.0, -d.y), vec3(d.x, 0.0, d.y), 0.045, CORAL) } }); bar(k, vec3(x * 1.25, 0.0, -0.35), vec3(x * 1.25, 0.62, 0.0), 0.06, 0.06, false, INK); bar(k, vec3(x * 1.25, 0.0, 0.35), vec3(x * 1.25, 0.62, 0.0), 0.06, 0.06, false, INK) } k.rod(vec3(-0.45, 0.62, 0.0), vec3(0.45, 0.62, 0.0), 0.12, 8, INK); for i in 0..6 { k.at(t(-0.26 + 0.104 * i as f32, 0.62, 0.0) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.36, 0.055, 14, hose)) } k.sb(vec3(0.0, 0.58, 0.0), vec3(0.95, 1.16, 1.0)) }) }
/// Life ring, four quarters in two colours, lying in the local x-y plane.
fn life(k: &mut K, x: f32, h: f32, z: f32, a: f32) { k.at(t(x, h, z) * ry(a) * rx(PI * 0.5), |k| for q in 0..4 { let v: Vec<Vec3> = (0..=4).map(|i| { let a = PI * 0.5 * (q as f32 + i as f32 / 4.0); vec3(a.cos() * 0.32, 0.0, a.sin() * 0.32) }).collect(); k.tube(&v, &[0.075], 8, if q % 2 == 0 { CORAL } else { SALT }) }) }
/// Diving gear on the diving deck: the bell under its gantry north of the pool, four suits drying on a line, compressor and gas bottles that feed them, hose reels,
/// the board with the count.
fn dive_gear(k: &mut K) {
    let y = DIVE; k.at(t(-0.6, y, -7.1), |k| {
        k.lathe(Vec3::Y * 0.34, &[(0.0, 0.0), (0.98, 0.0), (1.08, 0.08), (1.08, 0.3), (0.98, 0.36), (1.02, 1.1), (0.94, 1.6), (0.7, 1.98), (0.36, 2.18), (0.0, 2.22)], 18, AMBER); k.ring(vec3(0.0, 0.5, 0.0), 1.12, 0.07, 18, INK); k.ring(vec3(0.0, 1.2, 0.0), 1.05, 0.035, 18, INK);
        for i in 0..5 { let a = i as f32 * PI * 0.4 + 0.3; let n = vec3(a.sin(), 0.0, -a.cos()); disc(k, vec3(0.0, 1.62, 0.0) + n * 0.93, n, 0.24, 0.1, 12, COPPER); pane(k, vec3(0.0, 1.62, 0.0) + n * 1.035, n, 0.16, 10, s(Mat::Plastic, 0x5E9AA6)) }
        for x in [-0.6f32, 0.6] { k.b(vec3(x, 0.17, 0.0), vec3(0.24, 0.34, 2.1), 0.02, TIMBER) } k.ring(vec3(0.0, 2.68, 0.0), 0.13, 0.035, 10, INK); k.sc(Vec3::ZERO, 1.15, 2.5);
        for x in [-1.7f32, 1.7] { for z in [-0.9f32, 0.9] { bar(k, vec3(x, 0.0, z), vec3(x, 3.3, z * 0.15), 0.14, 0.14, true, INK) } } bar(k, vec3(-1.9, 3.36, 0.0), vec3(1.9, 3.36, 0.0), 0.2, 0.26, true, INK); wire(k, vec3(0.0, 3.3, 0.0), vec3(0.0, 2.8, 0.0), 0.06, GALV); for x in [-1.7f32, 1.7] { k.sb(vec3(x, 1.65, 0.0), vec3(0.2, 3.3, 1.5)) } });
    // suits of rubberised canvas, boots below, helmets on the shelf above
    k.at(t(6.6, y, -11.6), |k| { for x in [-2.0f32, 2.0] { bar(k, vec3(x, 0.0, 0.0), vec3(x, 2.35, 0.0), 0.09, 0.09, true, INK) } k.b(vec3(0.0, 2.36, 0.0), vec3(4.3, 0.06, 0.5), 0.0, PLANK); bar(k, vec3(-2.0, 2.0, 0.0), vec3(2.0, 2.0, 0.0), 0.05, 0.05, false, GALV); k.sb(vec3(0.0, 1.2, 0.0), vec3(4.3, 2.4, 0.45));
        for (i, c) in [CLOTH, s(Mat::Fabric, 0xA8443A), CLOTH.k(0.9), s(Mat::Fabric, 0x2F7F80)].into_iter().enumerate() { let x = -1.45 + 0.97 * i as f32; k.at(t(x, 0.0, 0.0) * ry([0.5f32, -0.35, 0.7, 0.3][i]), |k| { // empty and flat, on a wooden hanger; the collar is an open copper ring
                k.pipe(&[vec3(0.0, 2.04, 0.0), vec3(0.05, 1.98, 0.0), vec3(0.0, 1.9, 0.0), vec3(0.0, 1.8, 0.0)], 0.03, 0.012, 6, GALV); wire(k, vec3(0.0, 1.8, 0.0), vec3(-0.27, 1.69, 0.0), 0.05, TIMBER); wire(k, vec3(0.0, 1.8, 0.0), vec3(0.27, 1.69, 0.0), 0.05, TIMBER); k.ring(vec3(0.0, 1.74, 0.0), 0.15, 0.028, 14, COPPER); disc(k, vec3(0.0, 1.735, 0.0), Vec3::Y, 0.14, 0.01, 12, BLACK);
                let d = 0.06; k.ex(&[vec2(-0.13, 1.73), vec2(-0.3, 1.67), vec2(-0.47, 0.98), vec2(-0.35, 0.94), vec2(-0.25, 1.3), vec2(-0.25, 0.5), vec2(-0.27, 0.3), vec2(-0.05, 0.27), vec2(0.0, 0.88), vec2(0.06, 0.24), vec2(0.28, 0.28), vec2(0.25, 0.5), vec2(0.25, 1.3), vec2(0.36, 0.97), vec2(0.48, 1.0), vec2(0.3, 1.67), vec2(0.13, 1.73)], d * 2.0, 0.02, Mat4::IDENTITY, c);
                for (y0, y1) in [(1.0f32, 1.05f32), (1.38, 1.42)] { k.b(vec3(0.0, (y0 + y1) * 0.5, 0.0), vec3(0.5, y1 - y0, d * 2.0 + 0.03), 0.0, c.k(0.7)) } k.b(vec3(0.0, 1.22, -d - 0.015), vec3(0.2, 0.2, 0.02), 0.0, c.k(0.82)); if k.lod == 0 { for q in [-1.0f32, 1.0] { k.rb(vec3(0.15 * q, 0.05, -0.05), vec3(0.15, 0.1, 0.32), 0.03, 1, BLACK); k.c(vec3(0.15 * q, 0.08, 0.04), 0.075, 0.085, 0.24, 10, 0.02, BLACK) } } });
            // helmet: flange, dome, a window in front and one on each side, valve
            k.at(t(x, 2.39, 0.0) * ry(0.3 - 0.2 * i as f32), |k| { k.c(Vec3::ZERO, 0.21, 0.21, 0.05, 14, 0.01, COPPER.k(0.8)); k.lathe(Vec3::Y * 0.05, &[(0.0, 0.0), (0.16, 0.0), (0.2, 0.08), (0.205, 0.2), (0.15, 0.32), (0.06, 0.37), (0.0, 0.38)], 14, COPPER); for (a, r) in [(0.0f32, 0.095f32), (1.25, 0.065), (-1.25, 0.065)] { let n = vec3(a.sin(), 0.0, -a.cos()); let c = vec3(0.0, 0.22, 0.0) + n * 0.17; disc(k, c, n, r, 0.06, 12, COPPER.k(0.7)); pane(k, c + n * 0.066, n, r * 0.72, 10, s(Mat::Plastic, 0x35606B)) } k.c(vec3(0.0, 0.42, 0.0), 0.03, 0.03, 0.05, 8, 0.0, GALV) }) } });
    // compressor on skids against the west rail, bottles beside it, one hose over the rail into the pool
    k.at(t(-11.6, y, -6.0) * ry(PI * 0.5), |k| { for z in [-0.42f32, 0.42] { k.b(vec3(0.0, 0.08, z), vec3(2.5, 0.16, 0.14), 0.02, INK); k.rod(vec3(-1.05, 0.5, z), vec3(1.05, 0.5, z), 0.3, 12, TEAL) } k.b(vec3(0.35, 1.02, 0.0), vec3(0.95, 0.5, 0.62), 0.05, CORAL); for x in [0.1f32, 0.6] { k.c(vec3(x, 1.24, 0.0), 0.15, 0.13, 0.36, 10, 0.02, INK) } k.at(t(-0.5, 1.08, -0.12) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.4, 0.05, 16, AMBER); k.c(Vec3::Y * -0.06, 0.1, 0.1, 0.12, 8, 0.0, INK) }); for x in [-0.12f32, 0.35, 0.8] { disc(k, vec3(x, 1.1, -0.31), -Vec3::Z, 0.09, 0.05, 10, SALT) } k.sb(vec3(0.0, 0.7, 0.0), vec3(2.5, 1.4, 1.2)) });
    k.at(t(-12.35, y, -8.6) * ry(PI * 0.5), |k| { for i in 0..5 { let x = -0.72 + 0.36 * i as f32; let c = [TEAL, TEAL, SALT, CORAL, TEAL][i % 5]; k.lathe(vec3(x, 0.03, 0.0), &[(0.0, 0.0), (0.15, 0.0), (0.155, 1.2), (0.11, 1.36), (0.05, 1.42), (0.05, 1.54), (0.0, 1.55)], 10, c) } for h in [0.45f32, 1.05] { k.b(vec3(0.0, h, -0.17), vec3(1.9, 0.07, 0.04), 0.0, INK) } k.sb(vec3(0.0, 0.76, 0.0), vec3(1.85, 1.52, 0.36)) });
    let hose: Vec<Vec3> = [(-10.7f32, 0.5f32, -5.4f32), (-9.2, 0.05, -4.6), (-7.4, 0.05, -5.2), (-6.0, 0.06, -4.2), (-5.35, 0.7, -3.9), (-5.05, 1.12, -3.8), (-4.8, 0.7, -3.75), (-4.7, -1.5, -3.8), (-4.6, -6.3, -3.9)].iter().map(|p| vec3(p.0, y + p.1, p.2)).collect(); k.pipe(&hose, 0.4, 0.045, 6, s(Mat::Rubber, 0xC9812F));
    reel(k, t(-7.4, y, 6.4) * ry(0.3), s(Mat::Rubber, 0xC9812F)); reel(k, t(-5.9, y, 6.5) * ry(-0.1), s(Mat::Rubber, 0x3B5C6B));
    // the board everybody passes
    k.at(t(8.8, y, 12.2) * ry(PI), |k| { for x in [-0.95f32, 0.95] { bar(k, vec3(x, 0.0, 0.05), vec3(x, 2.1, 0.05), 0.08, 0.08, true, TIMBER) } k.board(vec3(0.0, 1.45, 0.0), 2.3, 1.2, 0.06, s(Mat::Flat, 0x2E3B45), Some(TIMBER)); for (i, l) in ["SEA BED  14", "WRECK  NO. 1", "DIVERS  0 LOST"].iter().enumerate() { k.text(vec3(0.0, 1.78 - 0.33 * i as f32, -0.035), l, 0.17, 0.006, SALT) } k.sb(vec3(0.0, 1.05, 0.03), vec3(2.3, 2.1, 0.16)) });
}
/// Crew room: two double bunks, the table with the chart, galley by the west door, tally of lifts on the wall.
fn crew_kit(k: &mut K) {
    let y = MAIN; for (x, z, a) in [(-14.25f32, -11.0f32, 0.0f32), (-5.75, -7.4, PI)] { k.at(t(x, y, z) * ry(a), |k| { for q in [-1.0f32, 1.0] { for w in [-0.45f32, 0.45] { bar(k, vec3(w, 0.0, q), vec3(w, 1.85, q), 0.07, 0.07, true, INK) } } for (i, h) in [0.42f32, 1.38].into_iter().enumerate() { k.b(vec3(0.0, h, 0.0), vec3(0.94, 0.08, 2.06), 0.0, PLANK); k.rb(vec3(0.0, h + 0.12, 0.0), vec3(0.88, 0.16, 1.96), 0.05, 1, SALT); k.rb(vec3(0.02, h + 0.2, 0.32), vec3(0.93, 0.12, 1.32), 0.05, 1, s(Mat::Fabric, if i == 0 { 0x2F7F80 } else { 0xC9573F })); k.rb(vec3(0.0, h + 0.26, -0.74), vec3(0.62, 0.13, 0.36), 0.05, 1, SALT) } k.sb(vec3(0.0, 0.95, 0.0), vec3(1.0, 1.9, 2.1)) }) }
    k.at(t(-10.2, y, -7.6), |k| { k.b(vec3(0.0, 0.8, 0.0), vec3(2.6, 0.07, 1.3), 0.015, PLANK); for x in [-1.15f32, 1.15] { for z in [-0.52f32, 0.52] { bar(k, vec3(x, 0.0, z), vec3(x, 0.78, z), 0.08, 0.08, true, TIMBER_D) } } k.sb(vec3(0.0, 0.42, 0.0), vec3(2.6, 0.84, 1.3));
        // chart: contour lines, soundings in figures, the place of number one ringed in coral
        k.b(vec3(-0.15, 0.838, 0.0), vec3(1.7, 0.006, 1.05), 0.0, s(Mat::Flat, 0xBFD9D6)); let ln = |k: &mut K, p: &[(f32, f32)], w: f32, c: S| { let v: Vec<Vec2> = p.iter().map(|q| vec2(q.0 - 0.15, q.1)).collect(); k.line(&v, w, 0.004, t(0.0, 0.846, 0.0) * rx(PI * 0.5), c) }; for i in 0..3 { let o = 0.17 * i as f32; ln(k, &[(-0.75, -0.3 + o), (-0.3, -0.12 + o * 0.8), (0.15, -0.26 + o), (0.72, -0.05 + o * 0.9)], 0.018, INK) } k.ring(vec3(0.2, 0.85, 0.1), 0.12, 0.012, 12, CORAL); if k.lod == 0 { for (n, x, z) in [("4", -0.8f32, -0.36f32), ("9", -0.35, 0.32), ("12", 0.45, -0.3), ("14", 0.2, 0.32), ("13", -0.1, -0.05)] { k.at(t(x, 0.846, z) * rx(-PI * 0.5), |k| k.text(Vec3::ZERO, n, 0.11, 0.004, INK)) } }
        k.c(vec3(0.95, 0.835, 0.3), 0.045, 0.045, 0.1, 8, 0.0, CORAL); k.c(vec3(0.85, 0.835, -0.35), 0.045, 0.045, 0.1, 8, 0.0, SALT); k.b(vec3(-0.8, 0.86, 0.5), vec3(0.5, 0.03, 0.05), 0.0, AMBER) });
    for (x, z) in [(-11.0f32, -6.5f32), (-9.4, -6.5), (-10.2, -8.75)] { k.c(vec3(x, y, z), 0.05, 0.05, 0.44, 6, 0.0, INK); k.c(vec3(x, y + 0.44, z), 0.2, 0.2, 0.06, 12, 0.02, CORAL); k.sc(vec3(x, y, z), 0.2, 0.5) }
    k.at(t(-13.4, y, 4.45), |k| { k.b(vec3(0.0, 0.44, 0.0), vec3(2.4, 0.88, 0.62), 0.02, TEAL); k.b(vec3(0.0, 0.91, 0.0), vec3(2.5, 0.06, 0.68), 0.01, GALV); for x in [-0.6f32, 0.0, 0.6] { k.b(vec3(x, 0.46, -0.32), vec3(0.52, 0.68, 0.03), 0.0, TEAL.k(1.12)) } k.lathe(vec3(0.75, 0.94, 0.0), &[(0.0, 0.0), (0.14, 0.0), (0.15, 0.06), (0.1, 0.17), (0.03, 0.2), (0.0, 0.23)], 12, CORAL); k.b(vec3(0.0, 1.62, 0.2), vec3(2.2, 0.05, 0.26), 0.0, PLANK); for i in 0..6 { k.c(vec3(-0.9 + 0.34 * i as f32, 1.645, 0.18), 0.05, 0.05, 0.11, 8, 0.0, [CORAL, SALT, TEAL][i % 3]) } k.sb(vec3(0.0, 0.47, 0.0), vec3(2.5, 0.94, 0.68)) });
    k.at(t(-14.78, y + 1.75, -2.4) * ry(-PI * 0.5), |k| { k.board(Vec3::ZERO, 2.2, 1.15, 0.05, SALT, Some(INK)); k.text(vec3(0.0, 0.34, -0.03), "LIFTED THIS YEAR", 0.14, 0.006, INK); for i in 0..11 { let x = -0.8 + 0.13 * i as f32 + 0.1 * (i / 5) as f32; if i % 5 == 4 { bar(k, vec3(x - 0.55, -0.28, -0.035), vec3(x - 0.05, 0.08, -0.035), 0.02, 0.01, true, CORAL) } else { bar(k, vec3(x, -0.3, -0.03), vec3(x, 0.1, -0.03), 0.02, 0.01, true, CORAL) } } });
    bb(k, vec3(-14.78, y - 0.02, -14.78), vec3(-5.22, y + 0.022, 4.78), 0.0, PLANK.k(0.82)); for i in 1..if k.lod == 0 { 16 } else { 0 } { let x = -14.8 + 0.6 * i as f32; quad(k, [vec3(x, y + 0.026, -14.78), vec3(x, y + 0.026, 4.78), vec3(x + 0.025, y + 0.026, 4.78), vec3(x + 0.025, y + 0.026, -14.78)], Vec3::Y, PLANK.k(0.55)) }
    for (a, c) in [(0.0f32, TEAL), (0.14, SALT), (0.26, TEAL)] { bb(k, vec3(-12.0 + a, y, -9.4 + a), vec3(-8.4 - a, y + 0.034 + a * 0.02, -5.9 - a), 0.0, c.mat(Mat::Fabric).k(0.9)) }
    k.at(t(-6.6, y, -14.7) * ry(PI), |k| { k.b(vec3(0.0, 1.86, -0.03), vec3(2.6, 0.12, 0.06), 0.01, TIMBER); for (i, c) in [CLOTH, CLOTH, s(Mat::Fabric, 0xA8443A), CLOTH].into_iter().enumerate() { let x = -0.96 + 0.64 * i as f32; k.rbr(vec3(x, 1.32, -0.15), vec3(0.46, 0.94, 0.17), 0.07, 2, Quat::from_rotation_z(0.03 * (i as f32 - 1.5)), c); for q in [-1.0f32, 1.0] { k.rbr(vec3(x + 0.25 * q, 1.4, -0.15), vec3(0.13, 0.66, 0.13), 0.05, 1, Quat::from_rotation_z(0.1 * q), c.k(0.93)); k.rb(vec3(x + 0.11 * q, 0.15, -0.24), vec3(0.15, 0.3, 0.3), 0.05, 1, if i == 2 { CORAL } else { BLACK }) } } });
    wire(k, vec3(-10.2, ROOF - 0.3, -7.6), vec3(-10.2, y + 2.35, -7.6), 0.025, INK); k.lathe(vec3(-10.2, y + 2.05, -7.6), &[(0.3, 0.0), (0.33, 0.0), (0.12, 0.24), (0.05, 0.32), (0.0, 0.32)], 14, CORAL); k.ball(vec3(-10.2, y + 2.1, -7.6), 0.09, 8, LAMP);
    k.at(t(-14.6, y, -13.5) * ry(-PI * 0.5), |k| { k.b(vec3(0.0, 0.9, 0.0), vec3(1.3, 1.8, 0.36), 0.02, TIMBER_D); for h in [0.3f32, 0.8, 1.3] { for i in 0..9 { let c = [CORAL, TEAL, SALT, INK, AMBER][(i * 2 + (h * 3.0) as usize) % 5]; let t0 = 0.24 + 0.08 * hash2(i as i32, (h * 10.0) as i32, 9); k.b(vec3(-0.5 + 0.12 * i as f32, h + t0 * 0.5, -0.2), vec3(0.09, t0, 0.05), 0.0, c) } } k.sb(vec3(0.0, 0.9, 0.0), vec3(1.3, 1.8, 0.4)) });
    k.at(t(-5.8, y, 3.9), |k| { k.c(vec3(0.0, 0.12, 0.0), 0.36, 0.34, 0.75, 14, 0.04, BLACK); k.b(vec3(-0.32, 0.45, 0.0), vec3(0.06, 0.26, 0.3), 0.01, s(Mat::Emissive, 0xF07A2E).glow(40)); k.c(vec3(0.0, 0.87, 0.0), 0.09, 0.09, 2.9, 10, 0.0, BLACK); for a in 0..3 { let d = Vec2::from_angle(a as f32 * 2.0944) * 0.26; bar(k, vec3(d.x, 0.0, d.y), vec3(d.x, 0.16, d.y), 0.06, 0.06, true, BLACK) } k.sc(Vec3::ZERO, 0.36, 1.0) });
    wear(k, y + 0.026, &[(-6.0, -10.2, 1.2, 0.9), (-10.2, 4.0, 0.9, 1.1), (-14.0, 0.8, 1.1, 0.9), (-9.6, -2.0, 1.6, 0.7)], PLANK.k(0.62));
    for z in [-9.0f32, 0.0] { k.b(vec3(-10.0, ROOF - 0.35, z), vec3(1.2, 0.08, 0.3), 0.01, INK); k.b(vec3(-10.0, ROOF - 0.4, z), vec3(1.1, 0.05, 0.22), 0.0, LAMP) }
}
/// Pump room: two pumps along the west wall, a manifold with wheels and gauges.
fn pump_kit(k: &mut K) {
    let y = MAIN; for z in [6.7f32, 9.0] { k.at(t(-13.7, y, z), |k| { k.b(vec3(0.0, 0.1, 0.0), vec3(1.9, 0.2, 1.2), 0.02, INK); k.rod(vec3(0.05, 0.72, 0.0), vec3(0.88, 0.72, 0.0), 0.4, 14, CORAL); for i in 0..4 { k.at(t(0.16 + 0.2 * i as f32, 0.72, 0.0) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.42, 0.025, 14, CORAL.k(0.8))) } k.at(t(-0.42, 0.72, 0.0) * rz(PI * 0.5), |k| k.c(Vec3::Y * -0.18, 0.5, 0.5, 0.36, 16, 0.04, TEAL)); k.pipe(&[vec3(-0.42, 1.1, 0.0), vec3(-0.42, 2.3, 0.0), vec3(-1.0, 2.3, 0.0)], 0.25, 0.14, 10, TEAL); k.sb(vec3(0.0, 0.62, 0.0), vec3(1.9, 1.24, 1.1)) }) }
    k.rod(vec3(-14.6, y + 2.3, 5.6), vec3(-14.6, y + 2.3, 10.4), 0.17, 10, TEAL); k.pipe(&[vec3(-14.6, y + 2.3, 5.6), vec3(-11.6, y + 2.75, 5.55), vec3(-8.6, y + 2.75, 5.55), vec3(-5.7, y + 2.75, 5.55), vec3(-5.7, y, 5.55)], 0.3, 0.14, 10, TEAL);
    for (i, x) in [-8.6f32, -7.6, -6.6].into_iter().enumerate() { k.pipe(&[vec3(x, y + 2.75, 5.55), vec3(x, y, 5.55)], 0.0, 0.09, 8, [CORAL, SALT, AMBER][i]); k.at(t(x, y + 1.15, 5.82) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.2, 0.025, 14, CORAL); for a in 0..3 { let d = Vec2::from_angle(a as f32 * PI / 3.0) * 0.2; wire(k, vec3(-d.x, 0.0, -d.y), vec3(d.x, 0.0, d.y), 0.03, CORAL) } }); disc(k, vec3(x + 0.02, y + 1.75, 5.66), Vec3::Z, 0.13, 0.05, 12, SALT) } k.sb(vec3(-7.2, y + 1.1, 5.6), vec3(3.4, 2.2, 0.5));
    wear(k, y, &[(-12.4, 6.8, 0.9, 0.7), (-12.3, 9.2, 0.8, 0.9), (-6.2, 8.6, 1.0, 0.7), (-7.4, 6.4, 1.3, 0.4)], s(Mat::Flat, 0x4A4640));
    k.b(vec3(-10.0, ROOF - 0.35, 9.0), vec3(1.2, 0.08, 0.3), 0.01, INK); k.b(vec3(-10.0, ROOF - 0.4, 9.0), vec3(1.1, 0.05, 0.22), 0.0, LAMP);
}
/// On the open decks: the winch that holds the rope, spare rods, coils, a reel, bottles, life rings on the rails, wind bag at the helipad, on the pump room's roof the
/// bell with the amber lamp that announces the Squall, washing on the crew's roof.
fn deck_kit(k: &mut K) {
    let y = MAIN; k.at(t(5.6, y, 13.2), |k| { for x in [-0.75f32, 0.75] { k.ex(&[vec2(-0.6, 0.0), vec2(0.6, 0.0), vec2(0.3, 1.15), vec2(-0.3, 1.15)], 0.1, 0.0, t(x, 0.0, 0.0) * ry(PI * 0.5), INK) } k.rod(vec3(-0.7, 0.72, 0.0), vec3(0.7, 0.72, 0.0), 0.34, 14, INK.k(1.4)); for i in 0..6 { k.at(t(-0.55 + 0.22 * i as f32, 0.72, 0.0) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.36, 0.05, 14, GALV)) } k.b(vec3(1.2, 0.5, 0.0), vec3(0.7, 0.8, 0.7), 0.05, AMBER); k.sb(vec3(0.2, 0.6, 0.0), vec3(2.6, 1.2, 1.2)) });
    k.at(t(0.2, y, -14.3), |k| { for x in [-1.8f32, 1.8] { k.b(vec3(x, 0.3, 0.0), vec3(0.14, 0.6, 0.8), 0.02, TIMBER) } for (q, h, z) in [(0.0f32, 0.7f32, -0.22f32), (0.15, 0.7, 0.02), (-0.1, 0.7, 0.26), (0.05, 0.9, -0.1), (-0.05, 0.9, 0.14)] { k.bands(vec3(-2.6 + q, h, z), vec3(2.6 + q, h, z), 0.1, 8) } k.sb(vec3(0.0, 0.5, 0.0), vec3(5.2, 1.0, 0.8)) });
    for (x, z) in [(2.8f32, 8.0f32), (13.9, -4.2)] { for i in 0..4 { k.ring(vec3(x + 0.03 * (i % 2) as f32, y + 0.06 + 0.1 * i as f32, z), 0.46 - 0.03 * i as f32, 0.055, 16, s(Mat::Fabric, 0xD8C08E)) } }
    reel(k, t(10.4, y, 0.7) * ry(PI * 0.5), s(Mat::Rubber, 0x3B5C6B)); k.at(t(10.4, y, 3.6), |k| { for (x, z, h) in [(0.0f32, 0.0f32, 0.0f32), (1.1, 0.15, 0.0), (0.5, 0.05, 0.62)] { k.b(vec3(x, h + 0.31, z), vec3(0.95, 0.6, 0.7), 0.03, PLANK.k(0.9 + 0.1 * x)); for q in [-0.36f32, 0.36] { k.b(vec3(x + q, h + 0.31, z), vec3(0.08, 0.63, 0.74), 0.0, INK) } } k.sb(vec3(0.55, 0.31, 0.07), vec3(2.1, 0.62, 0.86)); k.sb(vec3(0.5, 0.93, 0.05), vec3(0.95, 0.62, 0.72)) });
    life(k, 3.6, y + 0.62, -14.76, 0.0); life(k, 5.24, y + 0.62, 3.6, PI * 0.5); life(k, 14.76, y + 0.62, 7.0, PI * 0.5); life(k, -12.76, DIVE + 0.62, 4.0, PI * 0.5); life(k, 12.76, DIVE + 0.62, -4.0, PI * 0.5); life(k, -5.24, DIVE + 0.62, 2.0, PI * 0.5);
    k.at(t(20.6, ROOF, -7.4), |k| { k.rod(Vec3::ZERO, Vec3::Y * 3.2, 0.05, 6, INK); for (i, c) in [CORAL, SALT, CORAL, SALT].into_iter().enumerate() { let p = |i: usize| vec3(0.08 + 0.48 * i as f32, 3.05 - 0.05 * (i * i) as f32, 0.0); k.cone(p(i), p(i + 1), 0.24 - 0.035 * i as f32, 0.205 - 0.035 * i as f32, 10, c.mat(Mat::Fabric)) } k.sc(Vec3::ZERO, 0.08, 3.2) });
    k.at(t(-7.4, ROOF, 11.4), |k| { for x in [-0.5f32, 0.5] { bar(k, vec3(x, 0.0, 0.0), vec3(x, 1.9, 0.0), 0.12, 0.12, true, INK) } k.b(vec3(0.0, 1.95, 0.0), vec3(1.3, 0.12, 0.3), 0.02, INK); k.lathe(vec3(0.0, 1.08, 0.0), &[(0.0, 0.05), (0.36, 0.0), (0.38, 0.03), (0.27, 0.3), (0.23, 0.56), (0.13, 0.7), (0.0, 0.73)], 16, COPPER.k(1.15)); k.c(vec3(0.0, 2.01, 0.0), 0.17, 0.17, 0.1, 12, 0.0, INK); k.c(vec3(0.0, 2.11, 0.0), 0.14, 0.11, 0.26, 12, 0.03, s(Mat::Emissive, 0xF2A93B).glow(60)); k.c(vec3(0.0, 2.37, 0.0), 0.16, 0.1, 0.07, 12, 0.0, INK); k.sb(vec3(0.0, 1.0, 0.0), vec3(1.2, 2.0, 0.24)) });
    // washing between two posts on the crew's roof
    k.at(t(-13.6, ROOF, -4.0), |k| { for z in [-3.0f32, 3.0] { bar(k, vec3(0.0, 0.0, z), vec3(0.0, 2.0, z), 0.09, 0.09, true, TIMBER); k.sb(vec3(0.0, 1.0, z), vec3(0.12, 2.0, 0.12)) } wire(k, vec3(0.0, 1.92, -3.0), vec3(0.0, 1.8, 0.0), 0.025, SALT); wire(k, vec3(0.0, 1.8, 0.0), vec3(0.0, 1.92, 3.0), 0.025, SALT); for (i, (w, h)) in [(0.7f32, 0.85f32), (0.5, 0.6), (1.0, 1.1), (0.45, 0.8), (0.7, 0.7)].into_iter().enumerate() { let z = -2.3 + 1.15 * i as f32; let c = [SALT, CORAL, TEAL, CLOTH, SALT][i].mat(Mat::Fabric); let m = grid(&[-0.5, 0.0, 0.5], &[0.0, 0.5, 1.0], 60.0, |u, v| vec3(0.06 + 0.14 * v * (1.0 + (u * 5.0 + i as f32).sin()), 1.83 - v * h, z + u * w)); k.put(two_sided(m), c) } });
}
/// The signal on the north-west pole, the highest point of the rig: mast with an amber lamp and a long pennant. Seen from inland, above the trees. Origin on the pole's axis at sea level.
fn beacon(k: &mut K) {
    k.c(Vec3::Y * 24.3, 0.5, 0.4, 0.3, 12, 0.03, INK); k.rod(Vec3::Y * 24.5, Vec3::Y * 34.0, 0.13, 8, SALT); for a in 0..3 { let d = Vec2::from_angle(a as f32 * 2.0944) * 1.0; wire(k, vec3(d.x, 24.3, d.y), Vec3::Y * 29.5, 0.06, INK) }
    k.c(Vec3::Y * 34.0, 0.42, 0.42, 0.14, 12, 0.02, INK); k.c(Vec3::Y * 34.14, 0.36, 0.3, 0.75, 14, 0.04, s(Mat::Emissive, 0xF2A93B).glow(90)); k.c(Vec3::Y * 34.89, 0.44, 0.12, 0.26, 12, 0.0, INK);
    // pennant with the wind from the west: coral, cream, ink in the lengths of the ranging band
    for (a, b, c) in [(0.0f32, 0.6f32, CORAL), (0.6, 0.8, CREAM), (0.8, 1.0, INK)] { let n = ((b - a) * 10.0) as usize; let m = grid(&lin(a, b, n.max(1)), &[-0.5, 0.5], 60.0, |u, v| vec3(0.14 + 6.0 * u, 32.4 - 0.7 * u * u + v * 2.0 * (1.0 - 0.75 * u), 0.35 * u * (u * 9.0).sin())); k.put(two_sided(m), c.mat(Mat::Fabric)) }
}

pub const PROPS: &[Prop] = &[
    px("leg", leg, 20.0, 4.0, false, true), px("brace", brace, 17.0, 6.0, false, false), px("deck_dive", deck_dive, 20.0, 4.0, false, true), px("landing", landing, 17.0, 3.0, false, false), px("deck_main", deck_main, 22.0, 4.0, false, true), px("crew", crew, 20.0, 4.0, false, true), px("pump", pump, 18.0, 4.0, false, true),
    px("helipad", helipad, 24.0, 4.0, false, true), px("crane_mast", crane_mast, 26.0, 4.0, false, true), px("crane_jib", crane_jib, 26.0, 5.0, false, true), px("wreck", wreck, 7.0, 2.0, false, true), px("dive_gear", dive_gear, 5.0, 0.0, false, false), px("crew_kit", crew_kit, 4.0, 0.0, false, false), px("pump_kit", pump_kit, 4.0, 0.0, false, false), px("deck_kit", deck_kit, 9.0, 0.0, false, true), px("beacon", beacon, 12.0, 0.0, false, true),
];

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::phys::*;
    use pal_move::*;
    use rayon::prelude::*;
    /// Everything solid, where `places/r_rig.rs` puts it: name, x, y, z, yaw.
    const PARTS: &[(&str, f32, f32, f32, f32)] = &[("leg", -LEG, 0.0, -LEG, 0.0), ("leg", -LEG, 0.0, LEG, 0.0), ("leg", LEG, 0.0, LEG, 0.0), ("leg", LEG, -10.75, -LEG, 0.0), ("brace", 0.0, 0.0, 0.0, 0.0), ("brace", 0.0, 0.0, 0.0, PI * 0.5), ("brace", 0.0, 0.0, 0.0, PI), ("brace", 0.0, 0.0, 0.0, -PI * 0.5),
        ("deck_dive", 0.0, 0.0, 0.0, 0.0), ("deck_main", 0.0, 0.0, 0.0, 0.0), ("crew", 0.0, 0.0, 0.0, 0.0), ("pump", 0.0, 0.0, 0.0, 0.0), ("helipad", 0.0, 0.0, 0.0, 0.0), ("dive_gear", 0.0, 0.0, 0.0, 0.0), ("crew_kit", 0.0, 0.0, 0.0, 0.0), ("pump_kit", 0.0, 0.0, 0.0, 0.0), ("deck_kit", 0.0, 0.0, 0.0, 0.0), ("landing", 0.0, 0.0, 0.0, 0.0), ("landing", 0.0, 0.0, 0.0, PI), ("crane_mast", CRANE, 0.0, CRANE, 0.0), ("crane_jib", CRANE, 0.0, CRANE, PI * 0.25), ("wreck", -2.0, 0.0, -2.0, 0.0),
        ("dock", -16.5, LAND, -5.0, 0.0), ("dock", -16.5, LAND, 0.0, 0.0), ("dock", -16.5, LAND, 5.0, 0.0), ("dock", 16.5, LAND, -5.0, 0.0), ("dock", 16.5, LAND, 0.0, 0.0), ("dock", 16.5, LAND, 5.0, 0.0)];
    fn rig() -> PhysWorld { let mut w = PhysWorld::new(HeightField::flat(129, 4.0, -14.7)); for (i, (n, x, y, z, a)) in PARTS.iter().enumerate() { let q = PROPS.iter().find(|q| q.name == *n).or_else(|| crate::clutter::all().into_iter().find(|q| q.name == *n)).unwrap(); let mut k = K::new(0, 10.0); (q.f)(&mut k); w.add_all(&k.shapes, vec3(*x, *y, *z), Quat::from_rotation_y(*a), 1.0, Owner::Object(i as u32)); } w }
    fn standing(pos: Vec3, yaw: f32) -> MoveState { let mut m = MoveState::default(); m.pos = pos; m.yaw = yaw; m.grounded = true; m.ground_nrm = Vec3::Y; m.fall_from = pos.y; m }
    fn release_edges(i: &mut InputFrame) { i.jump_pressed = false; i.crouch_pressed = false; i.jump = false }
    #[derive(Clone, Copy)] enum G { /// go there, at this height
        To(f32, f32, f32), /// swim or run there and jump until standing at this height
        Out(f32, f32, f32), /// run over the edge towards there and end afloat or on something at about this height
        Drop(f32, f32, f32) }
    use G::*;
    /// Follow a list of places with the controller. Returns seconds and the largest fall damage, or where it failed.
    fn route(p: &PhysWorld, from: Vec3, g: &[G]) -> Result<(f32, f32), String> {
        let mut s = standing(from, 0.0); if from.y < 0.0 { s.swimming = true } let mut n = 0; let mut hurt = 0.0f32; let mut ev = vec![];
        for (i, g) in g.iter().enumerate() { let (To(x, y, z) | Out(x, y, z) | Drop(x, y, z)) = *g; let t0 = n; let limit = 1500 + (vec2(x - s.pos.x, z - s.pos.z).length() * 48.0) as i32; loop { let q = s.pos; let d = vec2(x - q.x, z - q.z); let level = (q.y - y).abs() < 0.45; if level && match g { Drop(..) => s.grounded || s.swimming, Out(..) => s.grounded && !s.swimming && d.length() < 1.6, To(..) => d.length() < 0.35 } { break }
            if n - t0 > limit { return Err(format!("leg {i} to ({x}, {y}, {z}): stuck at {q:.2}{}", if s.swimming { " swimming" } else { "" })) }
            let on = d.length() > 0.12 || matches!(g, Out(..)); let mut f = InputFrame { yaw: (-d.x).atan2(-d.y), mv: vec2(0.0, if on { 1.0 } else { 0.0 }), ..Default::default() }; if matches!(g, Out(..)) && n % 25 == 0 { f.jump = true; f.jump_pressed = true }
            ev.clear(); step(&mut s, &f, p, &MoveMods::default(), 1.0 / 60.0, &mut ev); for e in &ev { if let MoveEvent::Landed { fall_height, .. } = e { hurt = hurt.max(fall_damage(*fall_height)) } } n += 1 } }
        Ok((n as f32 / 60.0, hurt)) }
    #[test] fn ways() { let p = rig(); let mut bad = 0; let v = Vec3::new;
        let list: Vec<(&str, Vec3, Vec<G>)> = vec![
            ("skiff side W: water to landing", v(-22.0, -1.1, 0.0), vec![Out(-17.0, 1.3, 0.0)]), ("skiff side E: water to landing", v(22.0, -1.1, 0.0), vec![Out(17.0, 1.3, 0.0)]),
            ("landing W, stair, diving deck", v(-17.5, 1.3, 0.0), vec![To(-17.0, 1.3, 6.4), To(-15.0, 1.3, 6.4), To(-15.0, 6.0, -0.3), To(-11.0, 6.0, -0.35)]), ("landing W, ladder, diving deck", v(-17.5, 1.3, 0.0), vec![To(-17.0, 1.3, -6.4), To(-15.0, 1.3, -6.4), To(-15.0, 6.0, -0.4), To(-11.0, 6.0, -0.35)]),
            ("landing E, stair, diving deck", v(17.5, 1.3, 0.0), vec![To(17.0, 1.3, -6.4), To(15.0, 1.3, -6.4), To(15.0, 6.0, 0.3), To(11.0, 6.0, 0.35)]), ("landing E, ladder, diving deck", v(17.5, 1.3, 0.0), vec![To(17.0, 1.3, 6.4), To(15.0, 1.3, 6.4), To(15.0, 6.0, 0.4), To(11.0, 6.0, 0.35)]),
            ("sea to the landing W on foot, no jump, on to the main deck", v(-15.0, -1.1, -20.0), vec![To(-18.4, -1.1, -14.5), To(-15.0, -1.1, -12.9), To(-15.0, 1.3, -6.9), To(-16.6, 1.3, -5.9), To(-16.6, 1.3, 6.2), To(-15.0, 1.3, 6.0), To(-15.0, 6.0, -0.3), To(-12.0, 6.0, -0.3)]),
            ("sea to the landing E on foot, no jump", v(15.0, -1.1, 20.0), vec![To(18.4, -1.1, 14.5), To(15.0, -1.1, 12.9), To(15.0, 1.3, 6.9)]), ("pool to the stair W, no jump", v(-2.0, -1.1, 3.0), vec![To(-11.0, -1.1, -14.0), To(-15.0, -1.1, -12.9), To(-15.0, 1.3, -6.9)]),
            ("swim from the north under the rig into the pool, stage, stair, diving deck", v(0.0, -1.1, -30.0), vec![To(2.0, -1.1, -6.0), To(2.0, -1.1, 3.4), Out(4.2, 1.2, 3.6), To(4.2, 1.2, 2.9), To(4.2, 6.0, -3.9), To(7.0, 6.0, -4.0)]),
            ("swim from the south under the rig into the pool, stage", v(0.0, -1.1, 30.0), vec![To(1.0, -1.1, 3.4), Out(4.2, 1.2, 3.6)]), ("pool to the open sea, west", v(1.0, -1.1, 3.0), vec![To(-30.0, -1.1, 9.5)]),
            ("diving deck, east stair, main deck", v(9.0, 6.0, -8.0), vec![To(11.8, 6.0, -7.2), To(11.8, 10.0, -0.4)]), ("diving deck, south stair, main deck", v(-8.0, 6.0, 9.0), vec![To(-5.6, 6.0, 11.6), To(1.6, 10.0, 11.6)]), ("round the diving deck", v(-9.0, 6.0, -9.0), vec![To(9.0, 6.0, -9.0), To(9.0, 6.0, 9.0), To(-9.0, 6.0, 9.0), To(-9.0, 6.0, -9.0)]),
            ("round the pool on the main deck", v(3.5, 10.0, -9.0), vec![To(8.0, 10.0, -5.0), To(8.0, 10.0, 5.0), To(5.5, 10.0, 7.0), To(-3.0, 10.0, 8.0)]),
            ("crew, east door", v(-10.0, 10.0, -8.0), vec![To(-6.5, 10.0, -10.25), To(-3.0, 10.0, -10.25)]), ("crew, south door, pumps", v(-10.25, 10.0, 0.0), vec![To(-10.25, 10.0, 7.0)]), ("crew, west door, gallery and back", v(-12.0, 10.0, 0.75), vec![To(-15.9, 10.0, 0.75), To(-12.0, 10.0, 0.75)]),
            ("gallery, step off to the landing", v(-15.9, 10.0, 0.75), vec![Drop(-18.5, 1.3, 4.0)]), ("east gate, step off to the landing", v(13.0, 10.0, 0.0), vec![Drop(18.0, 1.3, 0.0)]),
            ("pumps, east door", v(-10.0, 10.0, 8.6), vec![To(-3.5, 10.0, 8.65)]), ("pumps, south door, past the stair to the deck", v(-12.0, 10.0, 9.0), vec![To(-13.35, 10.0, 11.0), To(-13.35, 10.0, 13.1), To(-4.4, 10.0, 13.07)]),
            ("main deck, south stair, roofs", v(-3.5, 10.0, 14.15), vec![To(-11.0, 14.0, 14.1), To(-11.0, 14.0, 10.0), To(-8.0, 14.0, -11.3)]), ("crew roof, catwalk, helipad", v(-8.0, 14.0, -11.3), vec![To(12.0, 14.0, -11.3), To(19.0, 14.0, -19.0)]), ("main deck, stair, helipad", v(5.9, 10.0, -4.5), vec![To(5.9, 14.0, -11.3), To(14.0, 14.0, -14.0)]), ("helipad to main deck", v(14.0, 14.0, -14.0), vec![To(5.9, 14.0, -11.3), To(5.9, 10.0, -4.5)]),
            ("crane, stair to the ring and the cab", v(11.4, 10.0, 6.6), vec![To(11.4, 12.0, 11.4), To(7.6, 14.0, 11.4), To(7.6, 16.0, 7.6), To(11.4, 18.0, 7.6), To(11.4, 20.0, 11.4), To(7.6, 22.0, 11.4), To(7.6, 22.0, 7.6), To(11.35, 22.0, 7.65), To(11.4, 22.0, 9.5), To(13.2, 22.0, 9.5)]),
            ("crane, back down", v(7.6, 22.0, 11.4), vec![To(11.4, 20.0, 11.4), To(11.4, 18.0, 7.6), To(7.6, 16.0, 7.6), To(7.6, 14.0, 11.4), To(11.4, 12.0, 11.4), To(11.4, 10.0, 6.4)]),
            ("crane walk, jump 22 m into the pool", v(7.6, 22.0, 7.6), vec![To(3.2, 22.0, 3.2), To(1.9, 22.0, 3.25), Drop(-1.5, -1.1, 3.2)]), ("gate on the main deck, jump into the pool", v(-2.4, 10.0, 7.0), vec![Drop(-2.4, -1.1, 3.0)]),
            ("diving deck, plank, wreck and back", v(-8.0, 6.0, -2.0), vec![To(-3.4, 5.7, -2.0), To(-2.0, 5.7, -2.0), To(-8.0, 6.0, -2.0)]), ("wreck, other hole, water", v(-2.0, 5.7, -2.0), vec![Drop(3.0, -1.1, -1.6)]), ("beach to landing, 130 m swim", v(130.0, -1.1, -40.0), vec![To(22.0, -1.1, 0.0), Out(17.0, 1.3, 0.0)]),
        ];
        for (n, a, g) in &list { match route(&p, *a, g) { Ok((t, h)) => println!("  ok   {t:5.1} s  damage {h:3.0}  {n}"), Err(e) => { bad += 1; println!("  FAIL {n}: {e}") } } } println!("{} of {} ways", list.len() - bad, list.len()); assert_eq!(bad, 0) }
    /// Players who wander about on and under the rig for a minute: nobody may be held anywhere.
    #[test] fn wanderers() { let p = rig(); let n = 1000u64; let name = |q: Vec3| { let mut b = vec![]; p.capsule_contacts(q + Vec3::Y * (RADIUS + 0.05), q + Vec3::Y * (HEIGHT - RADIUS), RADIUS + 0.15, &mut b, |_| false); let mut v: Vec<&str> = b.iter().map(|c| match c.owner { Owner::Object(i) => PARTS[i as usize].0, _ => "ground" }).collect(); v.sort(); v.dedup(); v.join(" + ") };
        let free = |s: &MoveState| (0..96).any(|k| { let mut t = s.clone(); let mut ev = vec![]; let mut i = InputFrame { yaw: (k % 48 / 2) as f32 * std::f32::consts::TAU / 24.0, crouch_pressed: k >= 48, mv: vec2(0., 1.), sprint: true, ..Default::default() }; for n in 0..120 { release_edges(&mut i); if k % 2 == 1 && n % 20 == 0 { i.jump_pressed = true; i.jump = true } step(&mut t, &i, &p, &MoveMods::default(), 1.0 / 60.0, &mut ev); if t.pos.distance(s.pos) > 1.5 { return true } } false });
        let res: Vec<(usize, u32, Option<(Vec3, String)>)> = (0..n).into_par_iter().map(|k| { let mut r = Rng::new(k ^ 0x5017); let lv = (k % 7) as usize; let y = [-1.1f32, 1.3, 6.0, 10.0, 14.0, 22.0, 5.7][lv]; let mut s = standing(Vec3::ZERO, 0.0); let mut found = false; let mut b = vec![];
            for _ in 0..200 { let (hx, c) = match lv { 5 => (2.4, vec2(CR, CR)), 6 => (1.9, vec2(-2.0, -2.0)), _ => (21.0, Vec2::ZERO) }; let q = vec3(c.x + r.range(-hx, hx), y + 0.02, c.y + r.range(-hx, hx)); if lv > 0 && p.raycast(q + Vec3::Y * 0.4, -Vec3::Y, 0.5, |_| false).is_none() { continue } p.capsule_contacts(q + Vec3::Y * (RADIUS + 0.12), q + Vec3::Y * (HEIGHT - RADIUS), RADIUS, &mut b, |_| false); if b.iter().any(|c| c.depth > 0.0) { continue } s = standing(q, r.range(-3., 3.)); s.swimming = lv == 0; found = true; break } if !found { return (lv, 0, None) }
            let mut i = InputFrame { yaw: s.yaw, mv: vec2(0., 1.), sprint: true, ..Default::default() }; let mut an = (s.pos, 0); let mut seen = 0u32; let mut ev = vec![];
            for tick in 0..3600 { release_edges(&mut i); if r.chance(0.02) { i.yaw += r.range(-1.6, 1.6) } if r.chance(0.02) { i.jump_pressed = true; i.jump = true } step(&mut s, &i, &p, &MoveMods::default(), 1.0 / 60.0, &mut ev); ev.clear(); let h = s.pos.y; for (b, l) in [-1.1f32, 1.3, 6.0, 10.0, 14.0, 22.0].iter().enumerate() { if (h - l).abs() < 0.3 && (s.grounded || s.swimming) { seen |= 1 << b } }
                let d = s.pos; if vec2(d.x, d.z).length() > 45.0 { let a = vec2(-d.x, -d.z); i.yaw = (-a.x).atan2(-a.y) } if s.pos.distance(an.0) > 0.6 { an = (s.pos, tick) } else if tick - an.1 > 480 { if free(&s) { an = (s.pos, tick) } else { return (lv, seen, Some((s.pos, name(s.pos)))) } } } (lv, seen, None) }).collect();
        for l in 0..7 { let v: Vec<_> = res.iter().filter(|r| r.0 == l && r.1 > 0).collect(); println!("  start {}: {} walkers, floors reached {:?}", ["water", "landing", "diving deck", "main deck", "roofs", "crane", "wreck"][l], v.len(), (0..6).map(|b| v.iter().filter(|r| r.1 >> b & 1 == 1).count()).collect::<Vec<_>>()) }
        let held: Vec<_> = res.iter().filter_map(|r| r.2.clone()).collect(); for h in held.iter().take(20) { println!("  HELD at {:.2}: {}", h.0, h.1) } println!("{} of {n} held", held.len()); assert!(held.is_empty()) }
    const CR: f32 = 9.5;
    /// Everything somebody can do wrong at the diving board: from the end of the walk, any heading, walking off, running, sprinting, with and without a jump, keys held or let go.
    #[test] fn jumps() { let p = rig(); let start = vec3(3.2, WALK, 3.2); let tip = vec3(2.1, WALK, 3.3); let deg = |a: f32| (a as f32).to_radians(); let mut worst = 0.0f32;
        for (from, what, heads) in [(tip, "board, ahead (west, 25 degrees to both sides)", [65.0f32, 78.0, 90.0, 102.0, 115.0]), (tip, "board, to the wreck", [0.0, 15.0, 30.0, 45.0, 55.0]), (tip, "board, to the south rim", [130.0, 145.0, 160.0, 175.0, 180.0]), (tip, "board, to the stair", [-30.0, -50.0, -70.0, -90.0, -110.0]), (start, "over the end rail", [20.0, 32.0, 45.0, 58.0, 70.0])] {
            let mut into: std::collections::BTreeMap<String, (usize, f32)> = Default::default(); for h in heads { for (speed, sprint) in [(0.45f32, false), (1.0, false), (1.0, true)] { for jump in [false, true] { for hold in [true, false] { let mut s = standing(from, deg(h)); let mut ev = vec![]; let mut air = false; let mut hit = None;
                for n in 0..600 { let j = jump && (n == 6 || from == start && n % 30 == 6); let f = InputFrame { yaw: deg(h), mv: vec2(0.0, if air && !hold { 0.0 } else { speed }), sprint, jump: j, jump_pressed: j, ..Default::default() }; ev.clear(); step(&mut s, &f, &p, &MoveMods::default(), 1.0 / 60.0, &mut ev); if s.pos.y < WALK - 1.5 { air = true } for e in &ev { if let MoveEvent::Landed { fall_height, .. } = e { if *fall_height > 3.0 || s.swimming { hit = Some((fall_damage(*fall_height), s.pos)) } } } if hit.is_some() || s.swimming { break } }
                let (d, q) = hit.unwrap_or((0.0, s.pos)); let on = if s.pos.y > WALK - 1.0 { "stays up" } else if s.swimming { "water" } else { let r = p.raycast(q + Vec3::Y * 0.4, -Vec3::Y, 1.2, |_| false); match r.map(|r| r.owner) { Some(Owner::Object(i)) => PARTS[i as usize].0, _ => "edge" } }; if on == "water" && !sprint && !jump && h == 90.0 { println!("    lands at {:.1} {:.1}, speed {speed}, key {}", q.x, q.z, if hold { "held" } else { "let go" }) } let e = into.entry(format!("{} {on}", if sprint || jump { "running jump or sprint:" } else if hold { "walked, key held:" } else { "walked, key let go:" })).or_insert((0, 0.0)); e.0 += 1; e.1 = e.1.max(d); worst = worst.max(d) } } } } println!("  {what}: {}", into.iter().map(|(k, v)| format!("{k} {} (damage up to {:.0})", v.0, v.1)).collect::<Vec<_>>().join(", ")) } println!("worst {worst:.0} of 100"); assert!(worst < 100.0) }
    #[test] fn budgets() { let mut all = 0.0f32; for q in PROPS { let c = std::time::Instant::now(); let (l, s) = crate::clutter::build(q); let c = c.elapsed().as_secs_f32(); all += c; let v: Vec<String> = l.iter().map(|(m, d)| format!("{} to {d:.0} m", m.tris())).collect(); println!("{:<12} {:<44} {} colliders, {c:.2} s", q.name, v.join(", "), s.len()); assert!(l[0].0.verts.iter().all(|v| v.p().is_finite()), "{}", q.name) } println!("all meshes {all:.2} s") }
}
