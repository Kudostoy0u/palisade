//! Props that only region `east` uses (Meridian, Cape Light and the lagoon). Registered as `east/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
//!
//! This file holds what the places share (palette, sheets, floors, stairs, railings) and the list `PROPS`. Each place has a file of its own:
//! `region_east_wreck` and `_wreck_inside` (the freighter), `_beach`, `_dish`, `_passage`, `_town` (the ring on the hill), `_cave`, `_bird_shelf`.
//! Their names must begin with `region_`, or the key of the mesh cache does not see them.
use crate::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

#[path = "region_east_wreck.rs"]
mod wreck;
#[path = "region_east_wreck_inside.rs"]
mod wreck_inside;
#[path = "region_east_beach.rs"]
mod beach;
#[path = "region_east_dish.rs"]
mod dish;
#[path = "region_east_passage.rs"]
mod passage;
#[path = "region_east_town.rs"]
mod town;
#[path = "region_east_cave.rs"]
mod cave;
#[path = "region_east_bird_shelf.rs"]
mod bird_shelf;
use wreck::*;
use wreck_inside::*;
use beach::*;
use dish::*;
use passage::*;
use town::*;
use cave::*;
use bird_shelf::*;

// ---------------------------------------------------------------- palette: limestone, turquoise, shell pink
const LIME: S = s(Mat::Concrete, 0xEEE3CB);
const LIME_D: S = s(Mat::Concrete, 0xCDBE9F);
const HULL: S = s(Mat::MetalPainted, 0xEFE5CF);
const BOOT: S = s(Mat::MetalPainted, 0x2FA5A2);
const PINK: S = s(Mat::MetalPainted, 0xDD9384);
const LINING: S = s(Mat::MetalPainted, 0x8FB3AE);
const DECK: S = s(Mat::WoodPlanks, 0xC9B08A);
const PLATE: S = s(Mat::MetalPainted, 0x9AA9A6);
const WHITE: S = s(Mat::MetalPainted, 0xF6F1E6);
const ROPE: S = s(Mat::Fabric, 0xD9C28F);

// ---------------------------------------------------------------- what all places are built with
type Hole = (f32, f32, f32, f32);
fn inside(h: &[Hole], a: f32, b: f32) -> bool { h.iter().any(|h| a > h.0 && a < h.1 && b > h.2 && b < h.3) }
/// Ascending breakpoints: every value of `must`, steps no longer than `step`.
fn cuts(a: f32, b: f32, step: f32, must: &[f32]) -> Vec<f32> { let mut v: Vec<f32> = must.iter().copied().filter(|x| *x > a + 0.05 && *x < b - 0.05).chain([a, b]).collect(); v.sort_by(f32::total_cmp); v.dedup_by(|x, y| (*x - *y).abs() < 0.05);
    let mut o = vec![v[0]]; for w in v.windows(2) { let n = ((w[1] - w[0]) / step - 0.01).ceil().max(1.0) as usize; for i in 1..=n { o.push(lerp(w[0], w[1], i as f32 / n as f32)) } } o }
/// Turns every triangle so that its normal agrees with `out(centre)`.
fn face(mut m: MeshData, out: impl Fn(Vec3) -> Vec3) -> MeshData { let MeshData { verts, idx, .. } = &mut m; for c in idx.chunks_mut(3) { let [a, b, d] = [0, 1, 2].map(|i| verts[c[i] as usize].p()); if (b - a).cross(d - a).dot(out((a + b + d) / 3.0)) < 0.0 { c.swap(1, 2) } } m }
/// Grid of cells with some left out.
fn sheet(us: &[f32], vs: &[f32], cut: impl Fn(f32, f32) -> bool, f: impl Fn(f32, f32) -> Vec3) -> MeshData {
    let mut m = MeshData::new(); let w = us.len() as u32; for v in vs { for u in us { m.verts.push(Vertex::new(f(*u, *v), Vec3::Y, Vec2::ZERO)) } }
    for j in 0..vs.len() - 1 { for i in 0..us.len() - 1 { if cut((us[i] + us[i + 1]) * 0.5, (vs[j] + vs[j + 1]) * 0.5) { continue } let a = j as u32 * w + i as u32; m.idx.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]) } } m }
/// Smooth noise 0..1 on a unit lattice, for patches on the plating.
fn spots(x: f32, y: f32, seed: u32) -> f32 { let (i, j) = (x.floor(), y.floor()); let (f, g) = (x - i, y - j); let h = |a: f32, b: f32| hash2((i + a) as i32, (j + b) as i32, seed); lerp(lerp(h(0.0, 0.0), h(1.0, 0.0), f), lerp(h(0.0, 1.0), h(1.0, 1.0), f), g) }
/// Level slab between s-breaks that follows the hull, minus holes (s0, s1, x0, x1). Top at y.
fn floor(k: &mut K, y: f32, a: f32, b: f32, holes: &[Hole], step: f32, wide: impl Fn(f32) -> f32, p: S) {
    let ms: Vec<f32> = holes.iter().flat_map(|h| [h.0, h.1]).collect(); let ss = cuts(a, b, if k.lod == 0 { step } else { step * 3.0 }, &ms); let th = 0.22;
    for w in ss.windows(2) { let (a, b) = (w[0], w[1]); let mid = (a + b) * 0.5; let (wa, wb) = (wide(a), wide(b)); if wa.min(wb) < 0.35 { continue } let mut h: Vec<(f32, f32)> = holes.iter().filter(|h| mid > h.0 && mid < h.1).map(|h| (h.2, h.3)).collect(); h.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut e: Vec<(Option<f32>, Option<f32>)> = vec![]; let mut l = None; for q in h { e.push((l, Some(q.0))); l = Some(q.1) } e.push((l, None));
        for (l, r) in e { let (la, lb, ra, rb) = (l.unwrap_or(-wa), l.unwrap_or(-wb), r.unwrap_or(wa), r.unwrap_or(wb)); if ra - la < 0.05 && rb - lb < 0.05 { continue }
            prism(k, [vec3(la, y, a), vec3(lb, y, b), vec3(rb, y, b), vec3(ra, y, a)], th - 0.03, p); if k.lod < 2 { let q = [vec3(la, y - th, a), vec3(ra, y - th, a), vec3(rb, y - th, b), vec3(lb, y - th, b)]; let mut m = MeshData::new(); for v in q { m.verts.push(Vertex::new(v, -Vec3::Y, Vec2::ZERO)) } m.idx.extend([0, 1, 2, 0, 2, 3]); k.put(face(m, |_| -Vec3::Y).uv_box(), LINING.k(1.12)) } if k.lod == 0 && y > HOLD + 0.1 { let n = ((b - a) / 2.4).round().max(1.0) as i32; for i in 0..n { let f = (i as f32 + 0.5) / n as f32; let (l, r) = (lerp(la, lb, f), lerp(ra, rb, f)); if r - l > 0.5 { k.b(vec3((l + r) * 0.5, y - th - 0.08, lerp(a, b, f)), vec3(r - l, 0.17, 0.12), 0.0, LINING) } } } if k.lod == 0 { let (x0, x1) = ((la + lb) * 0.5, (ra + rb) * 0.5); k.sb(vec3((x0 + x1) * 0.5, y - th * 0.5, mid), vec3(x1 - x0, th, b - a)) } } } }
/// Slab with the given upper corners, counter-clockwise from above.
fn prism(k: &mut K, q: [Vec3; 4], th: f32, p: S) { let c = (q[0] + q[1] + q[2] + q[3]) * 0.25 - Vec3::Y * th * 0.5; let lo = q.map(|v| v - Vec3::Y * th); let mut m = MeshData::new(); let mut quad = |v: [Vec3; 4]| { let n = (v[1] - v[0]).cross(v[2] - v[0]); let o = m.verts.len() as u32; for p in v { m.verts.push(Vertex::new(p, n, Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) };
    quad(q); quad([lo[3], lo[2], lo[1], lo[0]]); for i in 0..4 { let j = (i + 1) % 4; quad([q[i], lo[i], lo[j], q[j]]) } k.put(face(m, |p| p - c).smooth_normals(1.0).uv_box(), p) }
/// Upright wall from a to b (x, s) with openings (from, to, sill, head) in metres along it. An opening with a sill above 0.4 is glazed.
fn wall(k: &mut K, a: (f32, f32), b: (f32, f32), y0: f32, h: f32, open: &[Hole], th: f32, p: S) {
    let open = if k.lod > 1 { &[][..] } else { open }; // from 360 m off an opening is a pixel wide
    let (a, b) = (vec3(a.0, y0, a.1), vec3(b.0, y0, b.1)); let d = b - a; let len = d.length(); let q = Quat::from_rotation_arc(Vec3::X, d / len); let q = if (d / len).dot(Vec3::X) < -0.999 { Quat::from_rotation_y(PI) } else { q }; let m = Mat4::from_rotation_translation(q, a);
    k.at(m, |k| { let mut put = |x0: f32, x1: f32, y0: f32, y1: f32| if x1 - x0 > 0.02 && y1 - y0 > 0.02 { let (c, z) = (vec3((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.0), vec3(x1 - x0, y1 - y0, th)); k.b(c, z, 0.0, p); if k.lod == 0 { k.sb(c, z) } };
        let mut x = 0.0; for o in open { put(x, o.0, 0.0, h); put(o.0, o.1, 0.0, o.2); put(o.0, o.1, o.3, h); x = o.1 } put(x, len, 0.0, h);
        for o in open { if k.lod > 1 { continue } let g = o.2 > 0.4; for (c, z) in [(vec3(o.0, (o.2 + o.3) * 0.5, 0.0), vec3(0.09, o.3 - o.2, th + 0.1)), (vec3(o.1, (o.2 + o.3) * 0.5, 0.0), vec3(0.09, o.3 - o.2, th + 0.1)), (vec3((o.0 + o.1) * 0.5, o.3, 0.0), vec3(o.1 - o.0 + 0.09, 0.09, th + 0.1))] { k.b(c, z, 0.0, BOOT) } if g { k.b(vec3((o.0 + o.1) * 0.5, o.2, 0.0), vec3(o.1 - o.0 + 0.16, 0.08, th + 0.16), 0.0, BOOT); k.b(vec3((o.0 + o.1) * 0.5, (o.2 + o.3) * 0.5, 0.0), vec3(o.1 - o.0, o.3 - o.2, 0.03), 0.0, GLASS_D); if k.lod == 0 { k.sb(vec3((o.0 + o.1) * 0.5, (o.2 + o.3) * 0.5, 0.0), vec3(o.1 - o.0, o.3 - o.2, 0.05)) } } } }) }
/// Steel stair, 1.4 m wide, from (s0, y0) up to (s1, y1) around x.
fn stair(k: &mut K, x: f32, s0: f32, y0: f32, s1: f32, y1: f32) { if k.lod == 0 { k.sramp(vec3(x, y0, s0), vec3(x, y1, s1), 1.4, 0.2) } if k.lod > 1 { return } let n = ((y1 - y0) / 0.25).round() as i32; if k.lod == 0 { for i in 0..n { let f = (i as f32 + 0.5) / n as f32; k.b(vec3(x, lerp(y0, y1, f) + 0.02, lerp(s0, s1, f)), vec3(1.36, 0.05, (s1 - s0).abs() / n as f32 + 0.04), 0.0, PLATE) } }
    for q in [-0.7f32, 0.7] { k.beam(vec3(x + q, y0 - 0.05, s0), vec3(x + q, y1 - 0.05, s1), 0.06, 0.26, 0.0, BOOT); if k.lod == 0 { k.beam(vec3(x + q, y0 + 0.95, s0), vec3(x + q, y1 + 0.95, s1), 0.05, 0.05, 0.0, CREAM); for f in [0.02f32, 0.5, 0.98] { let c = vec3(x + q, lerp(y0, y1, f), lerp(s0, s1, f)); k.b(c + Vec3::Y * 0.47, vec3(0.05, 0.95, 0.05), 0.0, CREAM) } } } }
/// Open rail along points, posts every 1.6 m. A thin collider keeps people from stepping off by accident.
fn railing(k: &mut K, pts: &[Vec3], p: S) { if k.lod > 1 { return } for w in pts.windows(2) { let d = w[1] - w[0]; let l = d.length(); if l < 0.05 { continue } for y in if k.lod == 0 { &[0.55f32, 1.02][..] } else { &[1.02][..] } { k.beam(w[0] + Vec3::Y * *y, w[1] + Vec3::Y * *y, 0.05, 0.05, 0.0, p) } if k.lod == 0 { let n = (l / 1.6).ceil() as i32; for i in 0..=n { k.b(w[0] + d * (i as f32 / n as f32) + Vec3::Y * 0.5, vec3(0.055, 1.02, 0.055), 0.0, p) } k.sbr((w[0] + w[1]) * 0.5 + Vec3::Y * 0.5, vec3(0.08, 1.0, l), Quat::from_rotation_arc(Vec3::Z, d / l)) } } }
/// A sheet with a back of its own `th` behind it: two faces in one place flicker.
fn thin(m: MeshData, th: f32) -> MeshData { let mut b = m.clone(); for v in &mut b.verts { let n = v.n(); for q in 0..3 { v.pos[q] -= n[q] * th } v.set_n(-n) } for c in b.idx.chunks_mut(3) { c.swap(1, 2) } m.with(b) }
/// The head turns by this much (about +Y, so clockwise from above) from the ship to the launch slip on the west shore; only then the drum's opening meets the door of the screen wall at +Z.
pub const DRUM_TURN: f32 = -0.8244;
/// Yaw both parts of the dish are placed with; `passage` turns it back and works along the world's axes.
pub const DISH_YAW: f32 = 3.38815;
/// Height of the passage floor under the promenade, metres from the plinth's foot, at `x` metres east of the dish.
pub fn low(x: f32) -> f32 { let p = [(13.0f32, -3.3f32), (21.5, -3.3), (40.0, -4.1), (51.0, -5.0), (62.0, -5.6)]; if x <= p[0].0 { return p[0].1 } for w in p.windows(2) { if x < w[1].0 { return lerp(w[0].1, w[1].1, (x - w[0].0) / (w[1].0 - w[0].0)) } } p[4].1 }
fn k_bev(hi: bool) -> f32 { if hi { 0.05 } else { 0.0 } }

pub const PROPS: &[Prop] = &[
    px("wreck_stern", wreck_stern, 10.0, 3.6, false, true), px("wreck_aft", wreck_aft, 10.0, 3.6, false, true), px("wreck_house", wreck_house, 9.0, 1.9, false, true), px("wreck_fore", wreck_fore, 10.0, 3.6, false, true), px("wreck_bow", wreck_bow, 10.0, 3.0, false, true),
    px("wreck_mast", wreck_mast, 8.0, 5.0, false, true), px("wreck_plate", wreck_plate, 7.0, 4.0, false, true),
    px("petal_side", petal_side, 3.6, 2.0, true, false), px("petal_stand", petal_stand, 3.6, 2.0, true, false), px("petal_sledge", petal_sledge, 3.8, 2.0, true, false), px("petal_hut", petal_hut, 4.0, 2.4, true, false), px("petal_hut_one", petal_hut_one, 4.0, 2.4, true, false),
    px("clint_a", clint_a, 3.0, 1.4, true, false), px("clint_b", clint_b, 2.2, 1.3, true, false), px("clint_c", clint_c, 2.2, 1.4, true, false), px("agave", agave, 1.0, 9.0, true, false), px("tideline", tideline, 1.4, 9.0, true, false),
    px("wreck_mess", wreck_mess, 5.0, 6.0, false, false), px("wreck_spill", wreck_spill, 5.0, 6.0, false, false),
    px("way_boards", way_boards, 1.4, 9.0, false, false), px("steps_sand", steps_sand, 1.4, 9.0, false, false),
    px("dish_base", dish_base, 9.0, 3.6, true, true), px("drum", drum, 12.0, 4.0, false, true),
    px("ring_seat", ring_seat, 4.0, 3.0, false, true), px("ring_map", ring_map, 12.0, 4.0, false, false), px("hark", hark, 5.0, 2.6, false, true), px("cave", cave, 10.0, 3.0, false, false),
];
