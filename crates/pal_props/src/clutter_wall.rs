//! Things that hang on interior walls (docs/ART_REVIEW.md, "Interior walls: brief"). Placement contract:
//! origin = centre of the object ON the finished wall face; the object grows toward -Z into the room (rotate it with the wall); no colliders.
//! [`ITEMS`] gives size, room group and the usual height of the centre above the floor. No words, nothing glows.
//! The three flat patches are plaster, for plaster walls: their rim is [`WALL`], the hall's upper wall, with a white tint. On another plaster wall the tint is
//! that wall's colour * 255 / WALL per channel. Keep them clear of the tile band and of the hall's dark line.
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Room { Bedroom, Study, Kitchen, Hall, Workshop, /// flat traces of age, at most two per room
    History }
/// `w`, `h` full size, `d` how far it stands into the room, `y` usual height of its centre above the floor (metres).
#[derive(Clone, Copy, Debug)]
pub struct Item { pub name: &'static str, pub room: Room, pub w: f32, pub h: f32, pub d: f32, pub y: f32 }
const fn it(name: &'static str, room: Room, w: f32, h: f32, d: f32, y: f32) -> Item { Item { name, room, w, h, d, y } }
pub const ITEMS: &[Item] = &[
    it("wall_pic_wide", Room::Bedroom, 1.1, 0.74, 0.06, 1.95), it("wall_pic_tall", Room::Bedroom, 0.56, 0.78, 0.06, 1.95), it("wall_pic_oval", Room::Bedroom, 0.6, 0.74, 0.07, 1.95), it("wall_pic_clip", Room::Bedroom, 0.34, 0.34, 0.05, 1.85),
    it("wall_clock_round", Room::Bedroom, 0.52, 0.52, 0.09, 2.05), it("wall_mirror", Room::Hall, 0.7, 1.16, 0.18, 1.78),
    it("wall_shelf_books", Room::Study, 1.2, 0.54, 0.24, 1.85), it("wall_chart_sea", Room::Study, 1.26, 1.08, 0.06, 1.78), it("wall_chart_plan", Room::Study, 0.98, 0.7, 0.03, 1.8), it("wall_lamp", Room::Study, 0.3, 0.52, 0.34, 1.95), it("wall_clock_case", Room::Study, 0.34, 0.92, 0.15, 1.85),
    it("wall_shelf_tins", Room::Kitchen, 1.2, 0.62, 0.24, 1.85), it("wall_plates", Room::Kitchen, 1.1, 0.78, 0.2, 1.85), it("wall_pans", Room::Kitchen, 1.3, 0.72, 0.16, 1.8),
    it("wall_coats", Room::Hall, 1.42, 1.27, 0.3, 1.7), it("wall_hats", Room::Hall, 1.02, 1.03, 0.24, 1.78), it("wall_notices", Room::Hall, 1.16, 0.8, 0.05, 1.75),
    it("wall_tools", Room::Workshop, 1.4, 0.92, 0.09, 1.75), it("wall_ropes", Room::Workshop, 1.0, 1.0, 0.19, 1.75),
    it("wall_ghost", Room::History, 0.62, 0.78, 0.03, 1.95), it("wall_damp", Room::History, 1.1, 0.7, 0.003, 1.95), it("wall_scuffs", Room::History, 0.9, 0.35, 0.003, 1.75),
    it("wall_coats_b", Room::Hall, 1.42, 1.27, 0.3, 1.7), it("wall_pic_field", Room::Bedroom, 0.86, 0.6, 0.06, 1.95), it("wall_pic_birds", Room::Bedroom, 0.42, 0.64, 0.05, 1.95), it("wall_pic_snow", Room::Bedroom, 0.68, 0.52, 0.06, 1.95)];
const fn q(name: &'static str, f: fn(&mut K), r: f32) -> Prop { px(name, f, r, 0.9, false, false) }
pub static PROPS: &[Prop] = &[q("wall_pic_wide", pic_wide, 0.6), q("wall_pic_tall", pic_tall, 0.45), q("wall_pic_oval", pic_oval, 0.45), q("wall_pic_clip", pic_clip, 0.35), q("wall_clock_round", clock_round, 0.35), q("wall_mirror", mirror, 0.65),
    q("wall_shelf_books", shelf_books, 0.65), q("wall_chart_sea", chart_sea, 0.75), q("wall_chart_plan", chart_plan, 0.6), q("wall_lamp", lamp, 0.35), q("wall_clock_case", clock_case, 0.55), q("wall_shelf_tins", shelf_tins, 0.65), q("wall_plates", plates, 0.65),
    q("wall_pans", pans, 0.7), q("wall_coats", coats, 0.9), q("wall_hats", hats, 0.65), q("wall_notices", notices, 0.7), q("wall_tools", tools, 0.8), q("wall_ropes", ropes, 0.7),
    px("wall_ghost", ghost, 0.5, 9.0, false, false), px("wall_damp", damp, 0.6, 9.0, false, false), px("wall_scuffs", scuffs, 0.5, 9.0, false, false),
    q("wall_coats_b", coats_b, 0.9), q("wall_pic_field", pic_field, 0.5), q("wall_pic_birds", pic_birds, 0.38), q("wall_pic_snow", pic_snow, 0.42)];

/// sRGB of the bare plaster the flat patches melt into.
pub const WALL: [u8; 3] = [255, 240, 212];
const fn pt(hex: u32) -> S { s(Mat::Flat, hex) }
const PAPER: S = pt(0xEFE4C6);
const WALNUT: S = s(Mat::WoodRough, 0x7A5236);
const OAK: S = s(Mat::WoodRough, 0xB98A56);
const NAVY: S = s(Mat::WoodPainted, 0x33456E);
const BRASS: S = s(Mat::MetalPainted, 0xB98F4A);
const IRON: S = s(Mat::MetalPainted, 0x4A5160);
/// Everything below is drawn in reader coordinates: u to the right as you look at the wall, v up, z negative toward you.
fn at(u: f32, v: f32, z: f32) -> Vec3 { vec3(-u, v, z) }
/// Frame that turns K's +Z-facing ribbons toward the room, in reader coordinates.
fn rd(z: f32) -> Mat4 { t(0.0, 0.0, z) * ry(PI) }
fn quad(m: &mut MeshData, q: [Vec3; 4]) { let n = (q[1] - q[0]).cross(q[2] - q[0]) + (q[2] - q[0]).cross(q[3] - q[0]); if n.length_squared() < 1e-14 { return } let o = m.verts.len() as u32; for v in q { m.verts.push(Vertex::new(v, n.normalize(), Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) }
/// Flat convex shape, outline counter-clockwise in reader coordinates.
fn flat(k: &mut K, p: &[Vec2], z: f32, s: S) { let mut m = MeshData::new(); for v in p { m.verts.push(Vertex::new(at(v.x, v.y, z), -Vec3::Z, vec2(v.x, -v.y))) } for i in 1..p.len() as u32 - 1 { m.idx.extend([0, i, i + 1]) } k.put(m, s) }
fn rect(k: &mut K, u: f32, v: f32, w: f32, h: f32, a: f32, z: f32, s: S) { let r = Vec2::from_angle(a); let p = [vec2(-w, -h), vec2(w, -h), vec2(w, h), vec2(-w, h)].map(|q| vec2(u, v) + r.rotate(q * 0.5)); flat(k, &p, z, s) }
fn disc(k: &mut K, u: f32, v: f32, r: f32, n: u32, z: f32, s: S) { let n = k.segs(n).max(6) as usize; let p: Vec<Vec2> = circle(r, n).into_iter().map(|q| q + vec2(u, v)).collect(); flat(k, &p, z, s) }
/// Mitred moulding round a convex outline: profile points are (inset, z), from the wall to the inner edge.
fn mould(k: &mut K, o: &[Vec2], prof: &[(f32, f32)], s: S) {
    let n = o.len(); let nrm = |a: Vec2, b: Vec2| (b - a).normalize_or(Vec2::X).perp(); let mi: Vec<Vec2> = (0..n).map(|i| { let (a, b) = (nrm(o[(i + n - 1) % n], o[i]), nrm(o[i], o[(i + 1) % n])); (a + b) / (1.0 + a.dot(b)).max(0.3) }).collect();
    let mut m = MeshData::new(); for w in prof.windows(2) { for i in 0..n { let j = (i + 1) % n; let f = |i: usize, p: (f32, f32)| { let c = o[i] + mi[i] * p.0; at(c.x, c.y, p.1) }; let l = o[i].distance(o[j]); let (a, b) = (w[0].0 - w[0].1, w[1].0 - w[1].1); let e = m.verts.len(); quad(&mut m, [f(i, w[0]), f(j, w[0]), f(j, w[1]), f(i, w[1])]); for (v, c) in m.verts[e..].iter_mut().zip([[a, 0.0], [a, l], [b, l], [b, 0.0]]) { v.uv = c } } } let m = if n > 8 { m.smooth_normals(38.0) } else { m }; k.put(m, s)
}
fn rc(w: f32, h: f32) -> Vec<Vec2> { let (x, y) = (w * 0.5, h * 0.5); vec![vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x, y)] }
/// Rounded picture-frame profile of width `w` standing `d` off the wall.
fn frame(k: &mut K, o: &[Vec2], w: f32, d: f32, s: S) { if k.lod == 2 { mould(k, o, &[(0.0, -0.012), (0.0, -d), (w, -d * 0.7)], s) } else { mould(k, o, &[(0.0, -0.012), (0.0, -d * 0.86), (w * 0.14, -d), (w * 0.52, -d), (w * 0.7, -d * 0.74), (w, -d * 0.7), (w, -0.018)], s) } }

type F<'a> = &'a dyn Fn(f32) -> f32;
/// Painted layers inside a picture opening of half width `hw`, whose half height at u is `lim(u)`.
struct Scene<'a> { hw: f32, n: usize, lim: F<'a>, z: f32 }
impl Scene<'_> {
    /// Fill between two curves, colour running from `lo` at the bottom to `hi` at the top; every layer lies 1.5 mm nearer.
    fn band(&mut self, k: &mut K, bot: F, top: F, lo: S, hi: S) { let n = k.segs(self.n as u32) as usize; let mut m = MeshData::new(); for i in 0..n { let u = |i: usize| lerp(-self.hw, self.hw, i as f32 / n as f32); let (a, b) = (u(i), u(i + 1)); let c = |x: f32| { let l = (self.lim)(x); (bot(x).clamp(-l, l), top(x).clamp(-l, l)) }; let (p, r) = (c(a), c(b)); if p.1 - p.0 < 1e-4 && r.1 - r.0 < 1e-4 { continue }
            let o = m.verts.len() as u32; for (x, y, s) in [(a, p.0, lo), (b, r.0, lo), (b, r.1.max(r.0), hi), (a, p.1.max(p.0), hi)] { let mut v = Vertex::new(at(x, y, self.z), -Vec3::Z, vec2(x, -y)); v.col = [s.c[0], s.c[1], s.c[2], 255]; v.mat = Mat::Flat as u8; m.verts.push(v) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } k.raw(m); self.z -= 0.0015 }
    fn fill(&mut self, k: &mut K, top: F, s: S) { self.band(k, &|_| -9.0, top, s, s) }
    fn up(&mut self) -> f32 { self.z -= 0.0015; self.z + 0.0015 }
}
fn hump(u: f32, c: f32, w: f32, h: f32) -> f32 { let x = ((u - c) / w).abs().min(1.0); h * (1.0 - x * x) }

/// Long view over a bay: evening sky, two far islands, near headland with stakes, a small sail.
fn pic_wide(k: &mut K) {
    frame(k, &rc(1.1, 0.74), 0.075, 0.05, WALNUT); mould(k, &rc(0.955, 0.595), &[(0.0, -0.02), (0.06, -0.022)], PAPER); let mut c = Scene { hw: 0.4175, n: 16, lim: &|_| 0.2375, z: -0.017 };
    c.band(k, &|_| -0.05, &|_| 0.24, pt(0xF1D9AE), pt(0x8DB9CC)); let z = c.up(); disc(k, 0.17, 0.075, 0.034, 12, z, pt(0xFBF0CF)); c.band(k, &|_| -0.24, &|_| -0.02, pt(0x3C7F93), pt(0x8FC0C2));
    c.band(k, &|_| -0.02, &|u| -0.021 + hump(u, 0.2, 0.2, 0.05).max(hump(u, 0.33, 0.12, 0.075)), pt(0x9FB2C2), pt(0x8AA0B8)); c.band(k, &|_| -0.035, &|u| -0.036 + hump(u, -0.08, 0.16, 0.085).max(hump(u, 0.04, 0.12, 0.05)), pt(0x7E9C8C), pt(0x6A8C80));
    if k.lod < 2 { for (y, a, b) in [(-0.075, 0.02, 0.3), (-0.105, -0.12, 0.1), (-0.14, 0.12, 0.38)] { let z = c.up(); rect(k, (a + b) * 0.5, y, b - a, 0.007, 0.0, z, pt(0xB9DAD4)) } let z = c.up(); flat(k, &[vec2(0.085, -0.1), vec2(0.155, -0.1), vec2(0.17, -0.083), vec2(0.075, -0.083)], z, pt(0x7A3F34)); flat(k, &[vec2(0.12, -0.08), vec2(0.165, -0.08), vec2(0.12, 0.012)], z, pt(0xF4EBD3)); flat(k, &[vec2(0.114, -0.08), vec2(0.114, -0.005), vec2(0.085, -0.08)], z, pt(0xDD7355)) }
    c.fill(k, &|u| -0.09 - (u + 0.42) * 0.22 + hump(u, -0.33, 0.2, 0.05), pt(0x7C9A55)); c.fill(k, &|u| -0.165 - (u + 0.42) * 0.1 + (u * 23.0).sin() * 0.006, pt(0xC9A66B));
    if k.lod < 2 { let z = c.up(); for (u, h) in [(-0.34, 0.09), (-0.28, 0.07), (-0.21, 0.085), (-0.13, 0.06)] { rect(k, u, -0.13 - u * 0.1 + h * 0.3, 0.011, h, 0.03, z, pt(0x5B4438)) } }
}
/// One tall sail close up.
fn pic_tall(k: &mut K) {
    frame(k, &rc(0.56, 0.78), 0.058, 0.045, OAK); let mut c = Scene { hw: 0.223, n: 10, lim: &|_| 0.333, z: -0.017 }; c.band(k, &|_| -0.2, &|_| 0.34, pt(0xEAD9B4), pt(0x5F9FB2)); c.band(k, &|_| -0.16, &|u| -0.15 + hump(u, -0.17, 0.2, 0.05), pt(0x8FA6A6), pt(0x7E98A2)); c.band(k, &|_| -0.34, &|u| -0.155 + (u * 30.0).sin() * 0.004, pt(0x1F5A74), pt(0x4E9AA4));
    let z = c.up(); flat(k, &[vec2(0.012, -0.12), vec2(0.15, -0.12), vec2(0.115, 0.03), vec2(0.012, 0.25)], z, pt(0xF4EBD3)); flat(k, &[vec2(0.0, -0.105), vec2(0.0, 0.19), vec2(-0.1, 0.0), vec2(-0.135, -0.105)], z, pt(0xDD7355)); let z = c.up(); rect(k, 0.006, 0.055, 0.01, 0.42, 0.0, z, pt(0x5B4438)); if k.lod < 2 { rect(k, 0.078, 0.02, 0.105, 0.03, 0.0, z, pt(0x33456E)) }
    flat(k, &[vec2(-0.14, -0.14), vec2(-0.105, -0.205), vec2(0.115, -0.205), vec2(0.17, -0.13)], z, pt(0x9C4338)); if k.lod < 2 { let z = c.up(); rect(k, 0.014, -0.141, 0.27, 0.012, 0.02, z, pt(0xF4EBD3)); for (u, v, w) in [(0.02, -0.235, 0.2), (-0.05, -0.265, 0.14), (0.08, -0.297, 0.12)] { rect(k, u, v, w, 0.011, 0.0, z, pt(0xA9D3CD)) } for (u, v) in [(-0.13, 0.24), (-0.07, 0.275)] { flat(k, &[vec2(u - 0.03, v + 0.008), vec2(u, v - 0.006), vec2(u, v + 0.002)], z, pt(0xF4EBD3)); flat(k, &[vec2(u, v - 0.006), vec2(u + 0.03, v + 0.008), vec2(u, v + 0.002)], z, pt(0xF4EBD3)) } }
}
/// Oval: two sea stacks at dusk under a low moon.
fn pic_oval(k: &mut K) {
    let n = k.segs(32) as usize; let e: Vec<Vec2> = circle(1.0, n).into_iter().map(|p| p * vec2(0.3, 0.37)).collect(); frame(k, &e, 0.055, 0.055, BRASS); let (a, b) = (0.248f32, 0.318f32); let lim = move |u: f32| b * (1.0 - (u / a).powi(2)).max(0.0).sqrt(); let mut c = Scene { hw: a, n: 22, lim: &lim, z: -0.017 };
    c.band(k, &|_| -0.1, &|_| 0.33, pt(0xE9A98A), pt(0x5C5A88)); let z = c.up(); disc(k, -0.08, 0.13, 0.042, 12, z, pt(0xF6E8C6)); c.band(k, &|_| -0.33, &|_| -0.06, pt(0x33456E), pt(0xB08C97));
    let z = c.up(); flat(k, &[vec2(0.0, -0.09), vec2(0.13, -0.09), vec2(0.115, 0.06), vec2(0.075, 0.12), vec2(0.03, 0.09)], z, pt(0x514A68)); flat(k, &[vec2(-0.13, -0.085), vec2(-0.06, -0.085), vec2(-0.075, 0.0), vec2(-0.105, 0.012)], z, pt(0x6A6080)); if k.lod < 2 { let z = c.up(); flat(k, &[vec2(0.03, 0.09), vec2(0.075, 0.105), vec2(0.105, 0.08), vec2(0.075, 0.12)], z, pt(0x7C9A55)); flat(k, &[vec2(0.0, -0.09), vec2(0.045, -0.09), vec2(0.05, 0.07), vec2(0.03, 0.09)], z, pt(0x8A7288)); for (u, v, w) in [(-0.08, -0.12, 0.09), (-0.075, -0.155, 0.06), (0.06, -0.13, 0.12)] { rect(k, u, v, w, 0.008, 0.0, z, pt(0xF0CDAE)) } }
    c.fill(k, &|u| -0.215 + hump(u, -0.2, 0.25, 0.06) + (u * 40.0).sin() * 0.004, pt(0x2F3A50));
}
/// Small square with our one clipped corner: a dinghy tied to a post.
fn pic_clip(k: &mut K) { k.at(Mat4::from_scale(Vec3::splat(0.739)), pic_clip_1) }
fn pic_clip_1(k: &mut K) {
    let o: Vec<Vec2> = vec![vec2(-0.23, -0.23), vec2(0.23, -0.23), vec2(0.23, 0.13), vec2(0.13, 0.23), vec2(-0.23, 0.23)]; frame(k, &o, 0.045, 0.045, NAVY); let lim = |_: f32| 0.187; let mut c = Scene { hw: 0.187, n: 8, lim: &lim, z: -0.017 }; let cut = |u: f32| 0.187 - (u - 0.111).max(0.0);
    c.band(k, &|_| -0.19, &cut, pt(0x7FB7B4), pt(0xDDE6D2)); c.fill(k, &|u| -0.05 + (u * 26.0).sin() * 0.004, pt(0x5C9FA6)); let z = c.up(); rect(k, 0.125, -0.02, 0.026, 0.23, 0.04, z, pt(0x6B4B39)); flat(k, &[vec2(-0.15, -0.02), vec2(-0.12, -0.085), vec2(0.03, -0.085), vec2(0.075, -0.01), vec2(-0.04, -0.03)], z, pt(0xD9993A));
    if k.lod < 2 { let z = c.up(); flat(k, &[vec2(-0.15, -0.02), vec2(-0.143, -0.035), vec2(-0.035, -0.045), vec2(0.066, -0.026), vec2(0.075, -0.01), vec2(-0.04, -0.03)], z, pt(0xF4EBD3)); k.line(&[vec2(0.07, -0.015), vec2(0.098, -0.03), vec2(0.122, 0.03)], 0.006, 0.0, rd(z), pt(0xEFE4C6)); for (u, v, w) in [(-0.05, -0.115, 0.16), (0.03, -0.145, 0.11)] { rect(k, u, v, w, 0.009, 0.0, z, pt(0xB9DAD4)) } }
}
/// Harvest: straw field in rows, a red barn, a line of poplars.
fn pic_field(k: &mut K) {
    frame(k, &rc(0.86, 0.6), 0.06, 0.045, s(Mat::WoodPainted, 0xDDD0B2)); let mut c = Scene { hw: 0.374, n: 14, lim: &|_| 0.244, z: -0.017 }; c.band(k, &|_| -0.02, &|_| 0.25, pt(0xF3E3BC), pt(0x86B6C4)); c.band(k, &|_| -0.05, &|u| 0.012 + hump(u, -0.24, 0.3, 0.075) + hump(u, 0.3, 0.26, 0.05), pt(0x8FA878), pt(0x86A08C));
    let z = c.up(); if k.lod < 2 { for i in 0..6 { let u = 0.02 + i as f32 * 0.052; let h = 0.13 - 0.012 * i as f32; flat(k, &[vec2(u - 0.013, 0.0), vec2(u + 0.013, 0.0), vec2(u + 0.016, h * 0.55), vec2(u, h), vec2(u - 0.016, h * 0.5)], z, pt(if i % 2 == 0 { 0x4F6E4A } else { 0x5C7C50 })) } }
    c.band(k, &|_| -0.25, &|u| 0.006 + hump(u, -0.05, 0.5, 0.02), pt(0xC58F3E), pt(0xE8CB78)); let z = c.up(); flat(k, &[vec2(-0.25, -0.035), vec2(-0.09, -0.035), vec2(-0.09, 0.055), vec2(-0.25, 0.055)], z, pt(0x94403A)); let z = c.up(); flat(k, &[vec2(-0.27, 0.05), vec2(-0.07, 0.05), vec2(-0.115, 0.115), vec2(-0.225, 0.115)], z, pt(0x5B4F52)); rect(k, -0.17, -0.008, 0.05, 0.055, 0.0, z, pt(0xF1E8D0));
    if k.lod < 2 { let z = c.up(); for i in 0..7 { let a = (i as f32 - 3.0) * 0.105; flat(k, &[vec2(a * 1.12 - 0.007, -0.242), vec2(a * 1.12 + 0.007, -0.242), vec2(a * 0.55 + 0.003, -0.05), vec2(a * 0.55 - 0.003, -0.05)], z, pt(0xA8752F)) } let z = c.up(); for (u, v, r) in [(0.17, -0.12, 0.036), (0.28, -0.075, 0.026)] { rect(k, u, v - r * 0.95, r * 2.0, 0.008, 0.0, z, pt(0x8E6430)); disc(k, u, v, r, 12, z - 0.0005, pt(0xD9AE57)); disc(k, u, v, r * 0.5, 9, z - 0.001, pt(0xB98A3E)) } }
}
/// Three waders in the morning shallows, narrow format.
fn pic_birds(k: &mut K) {
    frame(k, &rc(0.42, 0.64), 0.045, 0.04, WALNUT); mould(k, &rc(0.338, 0.558), &[(0.0, -0.02), (0.035, -0.022)], PAPER); let mut c = Scene { hw: 0.134, n: 8, lim: &|_| 0.244, z: -0.017 }; c.band(k, &|_| -0.25, &|_| 0.25, pt(0xE9C9A6), pt(0xA9C6C4)); let z = c.up(); disc(k, 0.05, 0.15, 0.03, 12, z, pt(0xF7E9C8)); c.band(k, &|_| -0.25, &|u| -0.06 + (u * 25.0).sin() * 0.004, pt(0x5F9AA0), pt(0xB9D2C6));
    let z = c.up(); for (u, v, q) in [(-0.06, -0.09, 1.0f32), (0.055, -0.045, -1.0), (0.025, -0.165, 1.0)] { let p = |x: f32, y: f32| vec2(u + x * q, v + y); let sh = |k: &mut K, mut o: Vec<Vec2>, s: S| { if q < 0.0 { o.reverse() } flat(k, &o, z, s) }; sh(k, vec![p(-0.045, 0.03), p(-0.01, 0.018), p(0.022, 0.03), p(0.03, 0.048), p(0.005, 0.06)], pt(0xF4EBD3)); if k.lod < 2 { sh(k, vec![p(0.018, 0.045), p(0.03, 0.045), p(0.036, 0.1), p(0.026, 0.1)], pt(0xF4EBD3)); sh(k, vec![p(0.026, 0.092), p(0.036, 0.09), p(0.066, 0.094), p(0.036, 0.106), p(0.027, 0.105)], pt(0x33456E)); for x in [-0.004, 0.008] { rect(k, u + x * q, v - 0.005, 0.004, 0.055, 0.0, z, pt(0xC96A4A)) } rect(k, u, v - 0.036, 0.075, 0.005, 0.0, z, pt(0xE4EDE2)) } }
}
/// Snow country: a hut with a lit gable under two peaks.
fn pic_snow(k: &mut K) {
    frame(k, &rc(0.68, 0.52), 0.055, 0.05, OAK); let mut c = Scene { hw: 0.289, n: 14, lim: &|_| 0.209, z: -0.017 }; c.band(k, &|_| -0.1, &|_| 0.21, pt(0xDCE0DC), pt(0x55779C)); let z = c.up(); flat(k, &[vec2(-0.289, -0.06), vec2(0.06, -0.06), vec2(-0.03, 0.05), vec2(-0.115, 0.15), vec2(-0.2, 0.045)], z, pt(0x7088A4)); let z = c.up(); flat(k, &[vec2(-0.03, -0.06), vec2(0.289, -0.06), vec2(0.23, 0.02), vec2(0.155, 0.1), vec2(0.06, 0.02)], z, pt(0x8299B0));
    if k.lod < 2 { let z = c.up(); flat(k, &[vec2(-0.165, 0.09), vec2(-0.12, 0.075), vec2(-0.07, 0.098), vec2(-0.115, 0.15)], z, pt(0xF4F1E6)); flat(k, &[vec2(0.115, 0.066), vec2(0.155, 0.055), vec2(0.19, 0.066), vec2(0.155, 0.1)], z, pt(0xF4F1E6)) }
    c.band(k, &|_| -0.21, &|u| -0.06 + hump(u, 0.12, 0.3, 0.035), pt(0xC3D3DC), pt(0xF4F1E6)); let z = c.up(); rect(k, 0.09, -0.045, 0.11, 0.07, 0.0, z, pt(0x6B4B39)); let z = c.up(); flat(k, &[vec2(0.015, -0.015), vec2(0.165, -0.015), vec2(0.11, 0.05), vec2(0.07, 0.05)], z, pt(0xFBF8EE)); rect(k, 0.09, -0.043, 0.024, 0.026, 0.0, z, AMBER.mat(Mat::Flat));
    if k.lod < 2 { let z = c.up(); for (u, v, h) in [(-0.2, -0.12, 0.13), (-0.13, -0.1, 0.1), (0.235, -0.1, 0.12)] { for (y, w) in [(0.0, 0.034), (0.35, 0.025)] { flat(k, &[vec2(u - w, v + h * y), vec2(u + w, v + h * y), vec2(u, v + h * (y + 0.62))], z - y * 0.002, pt(0x3F6A5E)) } } rect(k, 0.0, -0.165, 0.42, 0.006, 0.05, z, pt(0xA9BFCC)) }
}
fn dial(k: &mut K, r: f32, z: f32, hour: f32, face: S) {
    disc(k, 0.0, 0.0, r, 28, z, face); if k.lod < 2 { for i in 0..12 { let a = i as f32 / 12.0 * TAU; let big = i % 3 == 0; let c = vec2(a.sin(), a.cos()) * r * if big { 0.8 } else { 0.85 }; rect(k, c.x, c.y, r * if big { 0.075 } else { 0.035 }, r * if big { 0.22 } else { 0.12 }, -a, z - 0.002, INK) } }
    for (a, l, w, s) in [(hour / 12.0, 0.52, 0.09, INK), (hour.fract(), 0.78, 0.06, INK)] { let a = a * TAU; let c = vec2(a.sin(), a.cos()) * r * (l * 0.5 - 0.07); rect(k, c.x, c.y, r * w, r * (l + 0.14), -a, z - 0.006, s) } if k.lod < 2 { disc(k, 0.0, 0.0, r * 0.07, 8, z - 0.008, CORAL) }
}
fn clock_round(k: &mut K) { let n = k.segs(24) as usize; let o = circle(0.26, n); if k.lod == 2 { mould(k, &o, &[(0.0, -0.01), (0.0, -0.07), (0.05, -0.05)], TEAL) } else { mould(k, &o, &[(0.012, -0.012), (0.0, -0.03), (0.004, -0.068), (0.02, -0.082), (0.038, -0.076), (0.05, -0.045)], TEAL) } dial(k, 0.217, -0.060, 10.2, pt(0xFBF5E4)) }
/// Tall case clock with a swinging bob behind a window; clipped corner on the crown.
fn clock_case(k: &mut K) { k.at(Mat4::from_scale(Vec3::splat(0.85)), clock_case_1) }
fn clock_case_1(k: &mut K) {
    k.b(vec3(0.0, -0.02, -0.075), vec3(0.32, 0.84, 0.13), 0.012, WALNUT); k.ex(&clipped(0.4, 0.09, 0.05), 0.165, 0.01, t(0.0, 0.44, -0.085), OAK); k.b(vec3(0.0, -0.46, -0.08), vec3(0.38, 0.06, 0.155), 0.012, OAK); if k.lod < 2 { k.ex(&[vec2(-0.12, 0.0), vec2(0.12, 0.0), vec2(0.06, 0.055), vec2(-0.06, 0.055)], 0.1, 0.0, t(0.0, 0.485, -0.06), WALNUT); k.cone(vec3(0.0, -0.49, -0.075), vec3(0.0, -0.54, -0.075), 0.05, 0.02, 8, OAK) }
    k.at(t(0.0, 0.225, 0.0), |k| { let n = k.segs(20) as usize; let o = circle(0.142, n); mould(k, &o, &[(0.0, -0.138), (0.004, -0.158), (0.02, -0.158), (0.026, -0.146)], BRASS); dial(k, 0.118, -0.147, 4.6, pt(0xF1E8D0)) });
    k.at(t(0.0, -0.17, 0.0), |k| { rect(k, 0.0, 0.0, 0.2, 0.42, 0.0, -0.1405, pt(0x2E3142)); mould(k, &rc(0.235, 0.455), &[(0.0, -0.138), (0.004, -0.152), (0.018, -0.152), (0.02, -0.142)], OAK); rect(k, 0.012, 0.05, 0.01, 0.31, 0.1, -0.143, BRASS); disc(k, 0.028, -0.115, 0.042, 12, -0.147, AMBER); if k.lod < 2 { disc(k, 0.028, -0.115, 0.02, 8, -0.149, BRASS) } })
}
/// Arched mirror over a narrow ledge.
fn mirror(k: &mut K) {
    let n = if k.hi() { 16 } else { 7 }; let mut o = vec![vec2(-0.32, -0.5), vec2(0.32, -0.5)]; o.extend((0..=n).map(|i| { let a = i as f32 / n as f32 * PI; vec2(a.cos() * 0.32, 0.25 + a.sin() * 0.32) })); frame(k, &o, 0.055, 0.05, OAK);
    let inner: Vec<Vec2> = o.iter().map(|p| if p.y < 0.0 { vec2(p.x * 0.83, -0.446) } else { vec2(p.x * 0.83, 0.25 + (p.y - 0.25) * 0.83) }).collect(); let mut m = MeshData::new(); for v in &inner { let mut x = Vertex::new(at(v.x, v.y, -0.02), -Vec3::Z, vec2(v.x, -v.y)); let c = mix_rgb([158, 178, 186], [226, 234, 232], smoothstep(-0.5, 0.6, v.y + v.x * 0.35)); x.col = [c[0], c[1], c[2], 255]; x.mat = Mat::Plastic as u8; m.verts.push(x) } for i in 1..inner.len() as u32 - 1 { m.idx.extend([0, i, i + 1]) } k.raw(m);
    k.b(vec3(0.0, -0.52, -0.085), vec3(0.7, 0.035, 0.17), 0.008, OAK); for x in [-0.24, 0.24] { k.ex(&[vec2(-0.012, -0.54), vec2(-0.012, -0.58), vec2(-0.13, -0.54)], 0.03, 0.0, t(x, 0.0, 0.0) * ry(-PI * 0.5) , WALNUT) }
    k.lathe(vec3(0.21, -0.503, -0.09), &[(0.03, 0.0), (0.042, 0.03), (0.034, 0.07), (0.02, 0.085), (0.024, 0.1)], 9, TEAL); if k.lod < 2 { k.br(vec3(-0.17, -0.492, -0.1), vec3(0.17, 0.022, 0.045), 0.006, Quat::from_rotation_y(0.3), WALNUT) }
}
fn shelf(k: &mut K, w: f32, y: f32, d: f32, p: S) { k.b(vec3(0.0, y, -d * 0.5), vec3(w, 0.035, d), 0.008, p); for x in [-w * 0.36, w * 0.36] { k.b(vec3(x, y - 0.075, -0.014), vec3(0.045, 0.15, 0.024), 0.0, IRON); if k.lod < 2 { k.beam(vec3(x, y - 0.13, -0.022), vec3(x, y - 0.024, -d * 0.72), 0.026, 0.016, 0.0, IRON) } } }
/// Cloth bindings: navy, oxblood, cream, ochre, sage. `RUN` is the order on the shelf; neighbours often share a colour, like sets do.
const SP: [u32; 5] = [0x33456E, 0x7C3833, 0xE0D3B4, 0xC08B3C, 0x7F9173];
const RUN: [u8; 14] = [0, 0, 2, 1, 4, 4, 2, 1, 1, 3, 0, 2, 4, 1];
fn shelf_books(k: &mut K) { k.at(t(0.0, 0.055, 0.0), shelf_books_1) }
fn shelf_books_1(k: &mut K) {
    shelf(k, 1.2, -0.17, 0.24, OAK); let y = -0.152; let mut u = -0.55; let col = |i: usize| s(Mat::Fabric, SP[RUN[i % RUN.len()] as usize]);
    let book = |k: &mut K, u: f32, w: f32, h: f32, d: f32, i: usize| { k.b(at(u + w * 0.5, y + h * 0.5, -0.025 - d * 0.5), vec3(w - 0.003, h, d), 0.0, col(i)); if k.hi() { let z = -0.0265 - d; let g = if RUN[i % RUN.len()] == 2 { s(Mat::Fabric, 0x94403A) } else { PAPER.k(0.92) }; if i % 3 != 1 { rect(k, u + w * 0.5, y + h * 0.78, w * 0.86, 0.018, 0.0, z, g) } if i % 2 == 0 { rect(k, u + w * 0.5, y + h * 0.18, w * 0.86, 0.009, 0.0, z, g) } } };
    // a leaning book rests its top edge against the neighbour that ends at `u`
    let lean = |k: &mut K, u: f32, w: f32, h: f32, a: f32, i: usize| { let (sn, c) = a.sin_cos(); k.br(at(u + w * 0.5 * c + h * 0.5 * sn, y + w * 0.5 * sn + h * 0.5 * c, -0.11), vec3(w, h, 0.165), 0.0, Quat::from_rotation_z(a), col(i)); u + w * c + h * sn };
    for i in 0..13usize { let r = |s| hash2(i as i32, s, 9); let w = 0.028 + 0.036 * r(1); let h = [0.31, 0.3, 0.215, 0.335, 0.255, 0.25, 0.19, 0.29, 0.325, 0.23, 0.275, 0.2, 0.3][i] + 0.012 * r(2); let d = 0.12 + 0.075 * r(3);
        if u + w > 0.215 { break } if k.lod == 2 { if i % 3 == 0 { k.b(at(u + 0.06, y + 0.13, -0.11), vec3(0.12, 0.26, 0.17), 0.0, col(i)) } } else { book(k, u, w, h, d, i) } u += w; if i == 5 { u = lean(k, u, 0.034, 0.27, 0.3, 9) + 0.045 } }
    lean(k, u, 0.04, 0.245, 0.21, 10);
    for (j, (w, c)) in [(0.23, 0), (0.2, 3), (0.17, 2)].iter().enumerate() { k.br(at(0.45, y + 0.021 + j as f32 * 0.04, -0.12), vec3(*w, 0.038, 0.16), 0.0, Quat::from_rotation_y(j as f32 * 0.16 - 0.1), s(Mat::Fabric, SP[*c])) }
    k.lathe(at(0.45, y + 0.12, -0.12), &[(0.035, 0.0), (0.055, 0.035), (0.05, 0.08), (0.03, 0.1), (0.036, 0.115)], 12, s(Mat::Plaster, 0xC97D5B)); if k.lod < 2 { for j in 0..5 { let a = j as f32 * 1.3; k.rod(at(0.45, y + 0.22, -0.12), at(0.45 + a.cos() * 0.05, y + 0.36 - 0.02 * (j % 3) as f32, -0.12 - a.sin() * 0.03), 0.005, 4, s(Mat::Flat, 0xCDB06E)) } }
}
/// Our own island, north up: the outline of `pal_world::terrain::COAST` thinned to about 30 m, as (x, z) in metres, clockwise. Follow it if the coast moves.
const SHOALS: [(i16, i16); 55] = [(-150, -850), (-30, -945), (40, -820), (180, -712), (300, -850), (450, -785), (665, -905), (700, -880), (660, -715), (890, -480), (868, -320), (952, -215), (700, -38), (490, 10), (427, 130), (470, 252), (705, 280), (805, 185), (762, 50), (815, 15), (895, 125), (930, 450), (840, 560), (820, 750), (530, 762), (400, 832), (205, 520), (-45, 945), (-110, 955),
    (-370, 795), (-515, 590), (-770, 500), (-905, 370), (-930, 290), (-880, 150), (-705, 50), (-688, -10), (-692, -70), (-872, -196), (-838, -262), (-868, -300), (-935, -318), (-956, -392), (-812, -500), (-906, -652), (-862, -718), (-778, -690), (-690, -778), (-622, -716), (-612, -806), (-540, -862), (-452, -838), (-428, -760), (-352, -838), (-250, -770)];
/// Flat shape that may have bays, counter-clockwise in reader coordinates.
fn flat_any(k: &mut K, p: &[Vec2], z: f32, s: S) { let mut m = MeshData::new(); for v in p { m.verts.push(Vertex::new(at(v.x, v.y, z), -Vec3::Z, vec2(v.x, -v.y))) } m.idx = triangulate(p); k.put(m, s) }
/// Roller chart of the island: shallows, sand, land, the river and the hills. No lettering, no course, no star: nobody should take it for a clue.
fn chart_sea(k: &mut K) {
    let w = 1.1; for y in [0.4, -0.5] { k.rod(vec3(-0.6, y, -0.028), vec3(0.6, y, -0.028), 0.019, 8, WALNUT); if k.lod < 2 { for x in [-0.6, 0.6] { k.ball(vec3(x, y, -0.028), 0.028, 7, OAK) } } }
    let z = |v: f32| -0.02 - 0.016 * ((v + 0.05) * PI / 0.9).cos().powi(2) + 0.006; // the sheet bellies away from the wall
    let n = if k.hi() { 5 } else { 2 }; let mut m = MeshData::new(); for i in 0..n { let (a, b) = (lerp(-0.5, 0.4, i as f32 / n as f32), lerp(-0.5, 0.4, (i + 1) as f32 / n as f32)); quad(&mut m, [at(-w * 0.5, a, z(a)), at(w * 0.5, a, z(a)), at(w * 0.5, b, z(b)), at(-w * 0.5, b, z(b))]) } k.put(m.uv_box(), PAPER); let f = -0.034;
    rect(k, 0.0, -0.05, 0.98, 0.76, 0.0, f, pt(0x8FBCC0)); let c = vec2(0.08, -0.05); let e = 0.000345; let on = |x: f32, z: f32| c + vec2(x, -z) * e;
    let step = [1, 2, 3][k.lod as usize]; let coast = |g: f32| -> Vec<Vec2> { SHOALS.iter().rev().step_by(step).map(|p| on(p.0 as f32 * g, p.1 as f32 * g)).collect() };
    for (i, (g, p)) in [(1.09, 0xBBD8D0u32), (1.0, 0xDCC48C), (0.93, 0xA3B072)].into_iter().enumerate() { flat_any(k, &coast(g), f - 0.0012 * (i + 1) as f32, pt(p)) }
    if k.lod > 1 { return } let top = f - 0.0048;
    for (x, z, r) in [(-715.0, 775.0, 54.0), (-790.0, 735.0, 30.0), (765.0, -865.0, 34.0), (808.0, -790.0, 24.0), (930.0, -50.0, 28.0), (-905.0, -735.0, 30.0)] { let q = on(x, z); disc(k, q.x, q.y, r * e * 1.25, 7, f - 0.0036, pt(0xDCC48C)) }
    // hills: two tones of high ground on the ridge in the north-west, one on the eastern upland
    let blob = |k: &mut K, x: f32, z: f32, r: Vec2, sd: i32, zz: f32, p: u32| { let n = k.segs(11) as usize; let o: Vec<Vec2> = (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; on(x, z) + Vec2::from_angle(a) * r * e * (0.88 + 0.24 * hash2(i as i32, sd, 4)) }).collect(); flat(k, &o, zz, pt(p)) };
    blob(k, -455.0, -470.0, vec2(225.0, 175.0), 3, top, 0x8C9463); blob(k, -440.0, -470.0, vec2(130.0, 95.0), 8, top - 0.0012, 0xB9A888); blob(k, -430.0, -470.0, vec2(58.0, 40.0), 5, top - 0.0024, 0xF1ECDD); blob(k, 350.0, -390.0, vec2(190.0, 120.0), 6, top, 0x8C9463);
    let river = [(-95.0, -292.0), (-95.0, -110.0), (-70.0, 90.0), (110.0, 385.0), (205.0, 560.0)].map(|(x, z)| on(x, z)); k.line(&river, 0.013, 0.0, rd(top - 0.0006), pt(0x8FBCC0));
    if k.hi() { for v in [-0.28, 0.18] { rect(k, 0.0, v, 0.98, 0.003, 0.0, f - 0.0004, pt(0x73A3AA)) } for u in [-0.32, 0.0, 0.32] { rect(k, u, -0.05, 0.003, 0.76, 0.0, f - 0.0004, pt(0x73A3AA)) } }
    for i in 0..4 { rect(k, -0.435 + i as f32 * 0.04, -0.39, 0.04, 0.012, 0.0, f - 0.002, if i % 2 == 0 { INK.mat(Mat::Flat) } else { PAPER }) } // scale bar
    k.tube(&[vec3(-0.5, 0.415, -0.03), vec3(0.0, 0.53, -0.012), vec3(0.5, 0.415, -0.03)], &[0.006], 4, s(Mat::Fabric, 0xD8C7A0)); k.rod(vec3(0.0, 0.53, 0.0), vec3(0.0, 0.535, -0.03), 0.009, 5, BRASS)
}
/// Three pinned drawings: a hull in white line on blue, a hill section and a tide curve.
fn chart_plan(k: &mut K) {
    let sheet = |k: &mut K, u: f32, v: f32, w: f32, h: f32, a: f32, z: f32, p: S| { let r = Vec2::from_angle(a); let g = |x: f32, y: f32, q: f32| { let c = vec2(u, v) + r.rotate(vec2(x * w * 0.5, y * h * 0.5)); at(c.x, c.y, z - q) }; let mut m = MeshData::new(); quad(&mut m, [g(-1.0, -0.62, 0.0), g(1.0, -0.62, 0.0), g(1.0, 1.0, 0.0), g(-1.0, 1.0, 0.0)]); quad(&mut m, [g(-1.0, -1.0, 0.018), g(1.0, -1.0, 0.01), g(1.0, -0.62, 0.0), g(-1.0, -0.62, 0.0)]); k.put(m.uv_box(), p); if k.lod < 2 { for x in [-0.9, 0.9] { let c = g(x, 0.9, 0.0); k.b(c - Vec3::Z * 0.006, Vec3::splat(0.018), 0.0, CORAL) } } };
    let ln = |k: &mut K, p: &[Vec2], w: f32, z: f32, s: S| if k.lod < 2 { for q in p.windows(2) { let (c, d) = ((q[0] + q[1]) * 0.5, q[1] - q[0]); rect(k, c.x, c.y, d.length() + w * 0.6, w, d.y.atan2(d.x), z, s) } }; let wh = pt(0xE8EEE6);
    sheet(k, -0.16, 0.06, 0.66, 0.5, 0.015, -0.006, pt(0x35608A)); let hull = [vec2(-0.42, 0.06), vec2(-0.38, -0.06), vec2(-0.28, -0.1), vec2(-0.02, -0.1), vec2(0.07, -0.02), vec2(0.11, 0.09), vec2(-0.15, 0.04), vec2(-0.42, 0.06)]; ln(k, &hull, 0.009, -0.008, wh); for (a, b) in [(vec2(-0.3, -0.095), vec2(-0.3, 0.05)), (vec2(-0.15, -0.1), vec2(-0.15, 0.27)), (vec2(-0.02, -0.1), vec2(-0.02, 0.06)), (vec2(-0.4, -0.14), vec2(0.1, -0.13))] { ln(k, &[a, b], 0.006, -0.0085, wh) } ln(k, &[vec2(-0.15, 0.26), vec2(0.06, 0.09)], 0.005, -0.0085, wh); ln(k, &[vec2(-0.15, 0.26), vec2(-0.38, 0.08)], 0.005, -0.0085, wh);
    sheet(k, 0.31, -0.1, 0.34, 0.44, -0.05, -0.012, PAPER); if k.lod < 2 { for (i, c) in [0xB98A56u32, 0xC9A66B, 0x9FAE6A].iter().enumerate() { let o = i as f32 * 0.045; flat(k, &[vec2(0.18, -0.2 + o), vec2(0.44, -0.21 + o), vec2(0.44, -0.165 + o), vec2(0.35, -0.12 + o), vec2(0.27, -0.13 + o), vec2(0.18, -0.165 + o)], -0.0145 - i as f32 * 0.0012, pt(*c)) } } ln(k, &[vec2(0.2, 0.05), vec2(0.42, 0.04)], 0.008, -0.0145, INK.mat(Mat::Flat));
    sheet(k, 0.28, 0.23, 0.3, 0.2, 0.06, -0.016, PAPER.k(0.94)); let p: Vec<Vec2> = (0..=8).map(|i| vec2(0.17 + i as f32 * 0.027, 0.23 + (i as f32 * 1.1).sin() * 0.045)).collect(); ln(k, &p, 0.009, -0.0185, CORAL.mat(Mat::Flat)); ln(k, &[vec2(0.16, 0.22), vec2(0.4, 0.235)], 0.004, -0.018, INK.mat(Mat::Flat));
}
/// Unlit bracket lamp with a linen shade.
fn lamp(k: &mut K) {
    k.ex(&clipped(0.13, 0.24, 0.035), 0.024, 0.006, t(0.0, -0.1, -0.012), BRASS); k.pipe(&[vec3(0.0, -0.12, -0.02), vec3(0.0, -0.16, -0.2), vec3(0.0, 0.02, -0.2)], 0.07, 0.011, 7, BRASS); k.lathe(vec3(0.0, 0.0, -0.2), &[(0.0, 0.0), (0.03, 0.004), (0.036, 0.018), (0.02, 0.03)], 9, BRASS); let sh = s(Mat::Fabric, 0xE6D3AC);
    let n = k.segs(16); let a = lathe(&[vec2(0.135, 0.035), vec2(0.138, 0.05), vec2(0.082, 0.235), vec2(0.078, 0.245)], n).at(vec3(0.0, 0.0, -0.2)); let mut b = lathe(&[vec2(0.13, 0.036), vec2(0.076, 0.244)], n).at(vec3(0.0, 0.0, -0.2)); for c in b.idx.chunks_mut(3) { c.swap(1, 2) } for v in &mut b.verts { let q = -v.n(); v.set_n(q) } k.put(a, sh); k.put(b, sh.k(0.8)); if k.lod < 2 { k.ring(vec3(0.0, 0.046, -0.2), 0.137, 0.006, 16, CORAL.mat(Mat::Fabric)); k.ring(vec3(0.0, 0.238, -0.2), 0.081, 0.005, 16, CORAL.mat(Mat::Fabric)); k.ball(vec3(0.0, 0.1, -0.2), 0.036, 8, s(Mat::Plastic, 0xEFE8D8)); k.rod(vec3(0.03, 0.0, -0.2), vec3(0.03, -0.12, -0.2), 0.003, 4, BRASS); k.ball(vec3(0.03, -0.125, -0.2), 0.011, 6, CORAL) }
}
fn tin(k: &mut K, u: f32, y: f32, z: f32, r: f32, h: f32, body: S, lab: S) { let c = at(u, y, z); k.c(c, r, r, h, 10, 0.004, body); if k.lod < 2 { let m = cyl(r * 1.02, r * 1.02, h * 0.56, k.segs(10), 0.0, 0); k.put(m.at(c + Vec3::Y * h * 0.2), lab) } }
fn shelf_tins(k: &mut K) {
    shelf(k, 1.2, -0.05, 0.24, s(Mat::WoodPainted, 0x6FA3A0)); let y = -0.032; let c = |h| s(Mat::MetalPainted, h);
    tin(k, -0.49, y, -0.12, 0.066, 0.2, c(0xE4D7BA), c(0xA8443A)); tin(k, -0.35, y, -0.13, 0.058, 0.16, c(0xE4D7BA), c(0xCB923B)); tin(k, -0.22, y, -0.11, 0.05, 0.13, c(0xE4D7BA), c(0x33456E)); k.br(at(-0.08, y + 0.12, -0.12), vec3(0.13, 0.24, 0.1), 0.006, Quat::from_rotation_y(0.12), c(0x6E8B52)); if k.lod < 2 { k.br(at(-0.08, y + 0.13, -0.12) , vec3(0.1, 0.1, 0.106), 0.0, Quat::from_rotation_y(0.12), c(0xE4D7BA)) }
    for (u, r, h, f) in [(0.09, 0.052, 0.17, 0xB9573A), (0.215, 0.052, 0.15, 0xD9B45E)] { k.c(at(u, y, -0.12), r, r * 0.96, h * 0.8, 10, 0.0, s(Mat::Plastic, f)); k.c(at(u, y + h * 0.8, -0.12), r * 0.9, r * 0.9, h * 0.22, 10, 0.0, s(Mat::WoodRough, 0xC29562)) }
    k.lathe(at(0.43, y, -0.12), &[(0.06, 0.0), (0.085, 0.05), (0.08, 0.12), (0.05, 0.165), (0.056, 0.185), (0.0, 0.2)], 12, s(Mat::Plaster, 0xE9DDC3)); if k.lod < 2 { k.ring(at(0.43, y + 0.075, -0.12), 0.085, 0.005, 12, c(0x33456E)) }
    // mugs under the board
    for (i, (u, p)) in [(-0.3, CORAL), (-0.02, CREAM), (0.27, TEAL)].iter().enumerate() { let o = at(*u, -0.2, -0.13); if k.lod < 2 { k.rod(at(*u, -0.066, -0.13), at(*u, -0.105, -0.13), 0.004, 4, IRON); let a: Vec<Vec3> = (0..=5).map(|j| { let a = j as f32 / 5.0 * PI; o + vec3(0.0, 0.045 + a.sin() * 0.045, a.cos() * 0.033) }).collect(); k.tube(&a, &[0.008], 4, *p) } k.at(Mat4::from_translation(o - Vec3::Y * 0.03) * rx(0.1 + i as f32 * 0.06), |k| k.c(vec3(0.0, -0.05, 0.0), 0.04, 0.046, 0.1, 9, 0.0, *p)) }
}
/// Plate seen from the room, axis along -Z.
fn plate(k: &mut K, u: f32, v: f32, z: f32, r: f32, tilt: f32, p: S, rim: S) { k.at(Mat4::from_translation(at(u, v, z)) * rx(tilt), |k| { let n = k.segs(24) as usize; let o = circle(r, n); mould(k, &o, &[(0.0, -0.004), (r * 0.13, -0.012)], rim); mould(k, &o, &[(r * 0.13, -0.012), (r * 0.42, 0.004)], p); disc(k, 0.0, 0.0, r * 0.59, 24, 0.0035, p) }) }
fn plates(k: &mut K) {
    let w = OAK; for x in [-0.53, 0.53] { k.ex(&[vec2(0.012, -0.38), vec2(0.17, -0.38), vec2(0.17, -0.3), vec2(0.1, -0.2), vec2(0.1, 0.33), vec2(0.06, 0.38), vec2(0.012, 0.38)], 0.03, 0.005, t(x, 0.0, 0.0) * ry(PI * 0.5), w) } for (y, d) in [(-0.31, 0.16), (0.02, 0.095)] { k.b(vec3(0.0, y, -d * 0.5 - 0.01), vec3(1.05, 0.026, d), 0.005, w) } for y in [0.115, -0.215] { k.b(vec3(0.0, y, -0.095), vec3(1.05, 0.026, 0.014), 0.0, w) } k.b(vec3(0.0, 0.3, -0.02), vec3(1.05, 0.06, 0.018), 0.0, w);
    let cr = s(Mat::Plastic, 0xEFE6D2); for (u, r, c) in [(-0.38, 0.115, 0x33456E), (-0.13, 0.125, 0x2B9A98), (0.135, 0.125, 0x33456E), (0.385, 0.11, 0xDD7355)] { plate(k, u, 0.035 + r, -0.06, r, 0.12, cr, s(Mat::Plastic, c)) }
    plate(k, -0.35, -0.175, -0.07, 0.125, 0.12, cr, s(Mat::Plastic, 0xCB923B)); for (i, c) in [0x2B9A98u32, 0xEFE6D2, 0xDD7355].iter().enumerate() { let u = -0.06 + i as f32 * 0.2; k.c(at(u, -0.297, -0.11), 0.045, 0.058, 0.085, 9, 0.0, s(Mat::Plastic, *c)); if k.lod < 2 { let a: Vec<Vec3> = (0..=4).map(|j| { let a = (j as f32 / 4.0 - 0.5) * PI; at(u + 0.05 + a.cos() * 0.032, -0.252 + a.sin() * 0.026, -0.11) }).collect(); k.tube(&a, &[0.007], 4, s(Mat::Plastic, *c)) } }
}
/// Pan hanging by its handle, base toward the room.
fn pan(k: &mut K, u: f32, r: f32, d: f32, l: f32, body: S) {
    let y = 0.255 - l - r; let n = k.segs(24) as usize; let o: Vec<Vec2> = circle(r, n).into_iter().map(|p| p + vec2(u, y)).collect(); mould(k, &o, &[(0.0, -0.03), (0.008, -0.03 - d), (0.03, -0.042 - d)], body); disc(k, u, y, r - 0.03, 24, -0.042 - d, body.k(0.88)); if k.lod < 2 { mould(k, &o.iter().map(|p| (*p - vec2(u, y)) * 0.6 + vec2(u, y)).collect::<Vec<_>>(), &[(0.0, -0.0435 - d), (0.016, -0.0435 - d)], body.k(1.12)) }
    k.beam(at(u, y + r - 0.01, -0.045), at(u, y + r + l * 0.45, -0.052), 0.03, 0.012, 0.0, IRON); k.beam(at(u, y + r + l * 0.4, -0.052), at(u, 0.24, -0.05), 0.036, 0.022, 0.006, WALNUT); hook(k, u, 0.29, IRON)
}
fn hook(k: &mut K, u: f32, y: f32, p: S) { if k.lod < 2 { k.tube(&[at(u, y + 0.014, -0.05), at(u, y - 0.02, -0.066), at(u, y - 0.055, -0.058), at(u, y - 0.05, -0.04)], &[0.005], 4, p) } }
fn pans(k: &mut K) {
    k.rod(vec3(-0.64, 0.29, -0.05), vec3(0.64, 0.29, -0.05), 0.012, 8, IRON); for x in [-0.55, 0.0, 0.55] { k.beam(vec3(x, 0.29, -0.004), vec3(x, 0.29, -0.055), 0.024, 0.024, 0.0, IRON); k.b(vec3(x, 0.29, -0.008), vec3(0.06, 0.13, 0.014), 0.004, IRON) }
    let cu = s(Mat::MetalPainted, 0xB9683F); pan(k, -0.48, 0.16, 0.05, 0.2, cu); pan(k, -0.15, 0.13, 0.05, 0.19, cu.k(1.06)); pan(k, 0.13, 0.1, 0.06, 0.18, cu.k(0.94));
    // ladle and strainer
    let u = 0.34; hook(k, u, 0.29, IRON); k.beam(at(u, 0.25, -0.052), at(u, -0.1, -0.04), 0.018, 0.008, 0.0, STEEL); k.at(Mat4::from_translation(at(u, -0.14, -0.075)) * rx(-0.5), |k| k.lathe(vec3(0.0, -0.03, 0.0), &[(0.0, 0.0), (0.035, 0.008), (0.052, 0.035), (0.054, 0.05), (0.04, 0.036), (0.0, 0.02)], 10, STEEL));
    let u = 0.52; hook(k, u, 0.29, IRON); k.beam(at(u, 0.25, -0.052), at(u, 0.03, -0.045), 0.022, 0.01, 0.0, WALNUT); let n = k.segs(14) as usize; let o: Vec<Vec2> = circle(0.095, n).into_iter().map(|p| p + vec2(u, -0.06)).collect(); mould(k, &o, &[(0.0, -0.03), (0.0, -0.045), (0.012, -0.045), (0.03, -0.075), (0.06, -0.09)], STEEL.k(1.1)); disc(k, u, -0.06, 0.035, 12, -0.09, STEEL)
}
fn peg(k: &mut K, u: f32, y: f32) { k.beam(at(u, y, -0.03), at(u, y + 0.025, -0.11), 0.024, 0.024, 0.004, OAK); if k.lod < 2 { k.ball(at(u, y + 0.028, -0.115), 0.021, 7, OAK) } }
/// Hanging cloth, front half only: (y, half width, depth) from the top down, folds deepen toward the hem.
fn drape(k: &mut K, u: f32, tab: &[(f32, f32, f32)], folds: f32, amp: f32, p: S) {
    let n = if k.hi() { 10 } else { 6 }; let rows: Vec<f32> = (0..tab.len()).map(|i| i as f32).collect(); let l = tab.len() as f32 - 1.0;
    let m = grid(&lin(0.0, 1.0, n), &rows, 70.0, |a, j| { let (y, w, d) = tab[j.round() as usize]; let g = a * PI; let f = 1.0 + amp * (j / l) * (a * folds * TAU + j * 0.35).sin(); at(u - g.cos() * w, y - 0.012 * (a * folds * TAU).cos() * (j / l), -0.02 - d * (0.25 + 0.75 * g.sin().max(0.0).sqrt()) * f) }); let m = MeshData { idx: m.idx.chunks(3).flat_map(|c| [c[0], c[2], c[1]]).collect(), ..m }; k.put(m.smooth_normals(70.0), p)
}
fn coats(k: &mut K) { k.at(t(0.0, -0.059, 0.0), |k| coats_1(k, [0xC98F35, 0x5C5A78, 0x8E5636, 0x4F7F86])) }
/// The house next door: sage oilskin, straw-brown hat, dark satchel, oxblood jacket.
fn coats_b(k: &mut K) { k.at(t(0.0, -0.059, 0.0), |k| coats_1(k, [0x7F9173, 0x9A7446, 0x5E4334, 0x94403A])) }
/// Colours: long coat, hat, satchel, short jacket.
fn coats_1(k: &mut K, col: [u32; 4]) {
    let hat = s(Mat::Fabric, col[1]);
    k.b(vec3(0.0, 0.56, -0.016), vec3(1.3, 0.14, 0.028), 0.006, s(Mat::WoodPainted, 0x6FA3A0)); for u in [-0.5, -0.17, 0.17, 0.5] { peg(k, u, 0.56) }
    // oilskin coat
    let oil = s(Mat::Fabric, col[0]); let c = -0.4; drape(k, c, &[(0.55, 0.035, 0.05), (0.49, 0.09, 0.09), (0.4, 0.2, 0.12), (0.2, 0.2, 0.13), (-0.05, 0.19, 0.13), (-0.33, 0.225, 0.15), (-0.56, 0.25, 0.16)], 3.0, 0.13, oil); for q in [-1.0, 1.0] { k.tube(&[at(c + q * 0.16, 0.42, -0.07), at(c + q * 0.235, 0.28, -0.08), at(c + q * 0.25, 0.05, -0.085), at(c + q * 0.235, -0.17, -0.1)], &[0.05, 0.062, 0.055, 0.052], 6, oil.k(0.94)); if k.lod < 2 { k.rod(at(c + q * 0.236, -0.14, -0.098), at(c + q * 0.233, -0.185, -0.101), 0.057, 8, s(Mat::Fabric, 0x33456E)) } }
    if k.lod < 2 { k.tube(&[at(c - 0.1, 0.43, -0.13), at(c - 0.07, 0.5, -0.1), at(c, 0.54, -0.06), at(c + 0.07, 0.5, -0.1), at(c + 0.1, 0.43, -0.13)], &[0.02, 0.026, 0.026, 0.026, 0.02], 6, s(Mat::Fabric, 0x33456E)); k.tube(&[at(c, 0.4, -0.142), at(c + 0.004, 0.1, -0.152), at(c, -0.25, -0.17), at(c + 0.01, -0.55, -0.185)], &[0.009], 4, oil.k(0.74)); if k.hi() { for y in [0.32, 0.17, 0.02, -0.13] { disc(k, c + 0.035, y, 0.016, 7, -0.166, IRON) } } }
    // felt hat on the next peg, satchel by its strap, short jacket at the end
    k.at(Mat4::from_translation(at(-0.02, 0.55, -0.125)) * rx(-1.05), |k| k.lathe(Vec3::ZERO, &[(0.0, -0.004), (0.165, -0.02), (0.17, -0.01), (0.1, 0.0), (0.093, 0.03), (0.08, 0.1), (0.05, 0.12), (0.0, 0.105)], 24, hat));
    let le = s(Mat::Leather, col[2]); let u = 0.17; k.tube(&[at(u - 0.13, -0.02, -0.07), at(u - 0.05, 0.35, -0.08), at(u, 0.585, -0.09), at(u + 0.05, 0.35, -0.08), at(u + 0.13, -0.02, -0.07)], &[0.011], 4, le.k(0.8)); k.b(at(u, -0.12, -0.07), vec3(0.32, 0.25, 0.09), 0.02, le); k.b(at(u, -0.07, -0.118), vec3(0.33, 0.17, 0.014), 0.006, le.k(1.14)); if k.lod < 2 { for q in [-0.08, 0.08] { k.b(at(u + q, -0.13, -0.127), vec3(0.028, 0.12, 0.008), 0.0, le.k(0.72)); k.b(at(u + q, -0.165, -0.133), vec3(0.036, 0.03, 0.006), 0.0, BRASS) } }
    // short jacket: hangs open a hand's width, so the dark lining shows between two knitted edges under a rolled collar
    let wo = s(Mat::Knit, col[3]); let c = 0.49; let tab = [(0.555, 0.03, 0.05), (0.5, 0.075, 0.09), (0.42, 0.145, 0.11), (0.2, 0.15, 0.115), (-0.08, 0.16, 0.12)]; drape(k, c, &tab, 2.5, 0.12, wo); if k.lod > 1 { return }
    for q in [-1.0, 1.0] { k.tube(&[at(c + q * 0.12, 0.42, -0.07), at(c + q * 0.155, 0.2, -0.08), at(c + q * 0.15, -0.09, -0.09)], &[0.045, 0.05, 0.042], 7, wo.k(0.94)); k.rod(at(c + q * 0.151, -0.05, -0.0885), at(c + q * 0.15, -0.095, -0.0903), 0.046, 8, wo.k(0.68)) }
    let front = |y: f32| { let mut z = 0.0; for w in tab.windows(2) { if y <= w[0].0 && y >= w[1].0 { z = lerp(w[0].2, w[1].2, (w[0].0 - y) / (w[0].0 - w[1].0)) } } -0.02 - z * (1.0 + 0.12 * ((0.555 - y) / 0.635)) - 0.004 };
    let ys = [0.44, 0.3, 0.12, -0.082]; let open = [0.006, 0.02, 0.031, 0.045]; let mut m = MeshData::new(); for i in 0..3 { let (a, b) = (i, i + 1); quad(&mut m, [at(c - open[b], ys[b], front(ys[b])), at(c + open[b], ys[b], front(ys[b])), at(c + open[a], ys[a], front(ys[a])), at(c - open[a], ys[a], front(ys[a]))]) } k.put(m.uv_box(), wo.k(0.42));
    for q in [-1.0, 1.0] { let e: Vec<Vec3> = (0..4).map(|i| at(c + q * open[i], ys[i], front(ys[i]) - 0.002)).collect(); k.tube(&e, &[0.011], 5, wo.k(0.8)); k.tube(&[at(c + q * 0.075, 0.5, -0.06), at(c + q * 0.07, 0.475, -0.105), at(c + q * 0.012, 0.425, front(0.425) - 0.006)], &[0.024, 0.027, 0.016], 6, wo.k(0.68)) }
    if k.hi() { for y in [0.3, 0.16, 0.02] { disc(k, c + 0.05 + (0.3 - y) * 0.05, y, 0.012, 7, front(y) - 0.006, BRASS) } }
}
fn hats(k: &mut K) {
    k.b(vec3(0.0, 0.4, -0.016), vec3(0.95, 0.13, 0.028), 0.006, OAK); for u in [-0.33, 0.0, 0.33] { peg(k, u, 0.4) }
    let st = s(Mat::Flat, 0xDDBB72); k.at(Mat4::from_translation(at(-0.32, 0.33, -0.09)) * rx(-1.3), |k| { k.lathe(Vec3::ZERO, &[(0.0, -0.004), (0.185, -0.012), (0.19, 0.0), (0.1, 0.006), (0.094, 0.02)], 26, st); k.lathe(vec3(0.0, 0.02, 0.0), &[(0.097, 0.0), (0.095, 0.03)], 26, s(Mat::Fabric, 0xA8443A)); k.lathe(vec3(0.0, 0.05, 0.0), &[(0.092, 0.0), (0.082, 0.05), (0.05, 0.065), (0.0, 0.068)], 26, st) });
    // scarf doubled over the middle peg
    let sc = s(Mat::Knit, 0x7C4A6B); for (u, y1, z, p) in [(-0.045, -0.33, 0.0, sc), (0.05, -0.2, 0.012, sc.k(1.1))] { let f = |a: f32, j: f32| { let v = lerp(0.425, y1, j); let w = 0.055 * (0.45 + 0.55 * smoothstep(0.0, 0.25, j)); at(u * (0.4 + 0.6 * smoothstep(0.0, 0.3, j)) + (a - 0.5) * 2.0 * w, v, -0.05 - z - 0.04 * (a * PI).sin() - 0.012 * (a * 9.0 + j * 5.0).sin() * j - 0.045 * (1.0 - j).powi(3)) };
        let (cr, am) = (s(Mat::Knit, 0xE9DDC3), s(Mat::Knit, 0xCB923B)); let bands: [(f32, f32, usize, S); 5] = [(0.0, 0.72, 4, p), (0.72, 0.78, 1, cr), (0.78, 0.84, 1, p), (0.84, 0.9, 1, am), (0.9, 1.0, 1, p)]; let hi = &bands[..]; let lo = [(0.0, 1.0, 3, p)]; for (a, b, n, p) in if k.hi() { hi } else { &lo[..] } { k.put(two_sided(grid(&lin(0.0, 1.0, if k.hi() { 6 } else { 3 }), &lin(*a, *b, *n), 80.0, f)), *p) } if k.hi() { for i in 0..5 { rect(k, u - 0.044 + i as f32 * 0.022, y1 - 0.02, 0.008, 0.05, 0.0, -0.066 - z, p) } } }
    // rolled umbrella by its crook
    let u = 0.33; let a: Vec<Vec3> = (0..=7).map(|i| { let a = i as f32 / 7.0 * PI * 1.1; at(u + 0.045 - a.cos() * 0.045, 0.41 + a.sin() * 0.045, -0.1) }).collect(); k.tube(&a, &[0.013], 6, WALNUT); k.rod(at(u + 0.0, 0.42, -0.1), at(u - 0.0, 0.18, -0.085), 0.012, 6, WALNUT); k.cone(at(u, 0.2, -0.085), at(u, 0.08, -0.08), 0.02, 0.048, 9, NAVY.mat(Mat::Fabric)); k.cone(at(u, 0.08, -0.08), at(u, -0.4, -0.05), 0.048, 0.014, 9, NAVY.mat(Mat::Fabric)); k.rod(at(u, -0.4, -0.05), at(u, -0.47, -0.046), 0.006, 5, IRON); if k.lod < 2 { k.rod(at(u, -0.02, -0.073), at(u, -0.045, -0.072), 0.046, 9, CORAL.mat(Mat::Fabric)) }
}
fn notices(k: &mut K) {
    frame(k, &rc(1.16, 0.8), 0.05, 0.036, OAK); rect(k, 0.0, 0.0, 1.07, 0.71, 0.0, -0.016, s(Mat::Flat, 0xAD7F52)); let l = INK.mat(Mat::Flat).k(1.35);
    for (i, (u, v, w, h, a, c)) in [(-0.38, 0.14, 0.22, 0.3, 0.04, 0xEFE4C6u32), (-0.37, -0.2, 0.26, 0.18, -0.06, 0xDDE3DC), (-0.1, 0.12, 0.2, 0.26, -0.03, 0xE8C56A), (-0.08, -0.17, 0.24, 0.28, 0.05, 0xEFE4C6), (0.17, 0.17, 0.24, 0.18, 0.03, 0xF1E8D0), (0.18, -0.12, 0.17, 0.22, -0.08, 0xE39A7E), (0.41, 0.08, 0.18, 0.36, 0.02, 0xEFE4C6), (0.4, -0.24, 0.2, 0.13, 0.07, 0xA9CDC8)].into_iter().enumerate() {
        let z = -0.0185 - (i % 3) as f32 * 0.002; rect(k, u, v, w, h, a, z, pt(c)); if k.lod > 1 { continue } let r = Vec2::from_angle(a); let g = |x: f32, y: f32| vec2(u, v) + r.rotate(vec2(x * w, y * h));
        if i == 4 { let c = g(0.0, -0.1); rect(k, c.x, c.y, w * 0.84, h * 0.6, a, z - 0.001, pt(0x6FA8B4)); flat(k, &[g(-0.42, -0.4), g(0.42, -0.4), g(0.3, -0.1), g(0.0, 0.08), g(-0.2, -0.15)], z - 0.002, pt(0x7C9A55)) } else { let n = if h > 0.2 { 5 } else { 3 }; for j in 0..n { let f = 0.55 + 0.3 * hash2(i as i32, j, 2); let c = g(-0.42 + f * 0.42, 0.26 - j as f32 * 0.6 / n as f32); rect(k, c.x, c.y, w * f * 0.84, 0.0085, a, z - 0.001, l) } }
        let p = g(0.0, 0.42); k.b(at(p.x, p.y, z - 0.008), vec3(0.02, 0.02, 0.016), 0.0, [CORAL, TEAL, AMBER][i % 3]) }
}
fn tools(k: &mut K) {
    for i in 0..4 { k.b(vec3(0.0, -0.345 + i as f32 * 0.23, -0.014), vec3(1.4, 0.222, 0.022), 0.005, s(Mat::WoodPlanks, 0x9C7449).k(if i % 2 == 0 { 1.0 } else { 0.92 })) } let sh = pt(0xCDB58A); let z = -0.0262;
    // panel saw over its painted outline
    let saw = [vec2(-0.6, 0.05), vec2(-0.1, 0.18), vec2(-0.1, 0.33), vec2(-0.6, 0.12)]; if k.lod < 2 { let c = saw.iter().sum::<Vec2>() * 0.25; flat(k, &saw.map(|p| c + (p - c) * 1.1), z, sh) } k.ex(&saw.map(|p| vec2(-p.x, p.y)).into_iter().rev().collect::<Vec<_>>(), 0.006, 0.0, t(0.0, 0.0, -0.036), STEEL.k(1.2)); k.ex(&[vec2(0.13, 0.165), vec2(0.13, 0.34), vec2(0.03, 0.38), vec2(-0.03, 0.33), vec2(-0.01, 0.2), vec2(0.04, 0.15)], 0.03, 0.007, t(0.0, 0.0, -0.045), OAK); if k.lod < 2 { let n = k.segs(8); let m = cyl(0.028, 0.028, 0.034, n, 0.0, 3); k.put(m.rot(Quat::from_rotation_x(PI * 0.5)).at(vec3(0.035, 0.265, -0.062)), DARK) }
    // hammer
    if k.lod < 2 { rect(k, 0.23, 0.09, 0.055, 0.5, 0.0, z, sh); rect(k, 0.23, 0.33, 0.24, 0.09, 0.0, z, sh) } k.b(at(0.23, 0.07, -0.05), vec3(0.034, 0.45, 0.026), 0.008, TIMBER); k.b(at(0.21, 0.325, -0.05), vec3(0.13, 0.055, 0.046), 0.008, IRON); k.ex(&[vec2(-0.27, 0.3), vec2(-0.27, 0.35), vec2(-0.355, 0.3)], 0.036, 0.0, t(0.0, 0.0, -0.05), IRON); if k.lod < 2 { k.b(at(0.13, 0.325, -0.05), vec3(0.035, 0.068, 0.056), 0.006, IRON.k(1.2)) }
    // try square, spanner, three drivers, pincers
    k.b(at(0.46, 0.15, -0.045), vec3(0.05, 0.3, 0.03), 0.006, WALNUT); k.b(at(0.56, 0.285, -0.04), vec3(0.22, 0.045, 0.006), 0.0, STEEL.k(1.15)); k.at(Mat4::from_translation(at(-0.47, -0.22, -0.04)) * rz(-0.22), |k| { k.b(Vec3::ZERO, vec3(0.034, 0.3, 0.012), 0.004, STEEL); for (y, r) in [(0.18f32, 0.045f32), (-0.18, 0.036)] { let q = [vec2(-0.6, -1.0), vec2(0.6, -1.0), vec2(1.0, -0.3), vec2(0.85, 0.9), vec2(0.35, 0.9), vec2(0.35, 0.1), vec2(-0.35, 0.1), vec2(-0.35, 0.9), vec2(-0.85, 0.9), vec2(-1.0, -0.3)].map(|p| p * r * y.signum() + vec2(0.0, y)); k.ex(&q, 0.016, 0.0, Mat4::IDENTITY, STEEL) } });
    k.b(at(-0.13, -0.16, -0.052), vec3(0.36, 0.035, 0.05), 0.005, OAK); for (i, (c, l)) in [(CORAL, 0.2), (TEAL, 0.17), (AMBER, 0.23)].iter().enumerate() { let u = -0.25 + i as f32 * 0.12; k.c(at(u, -0.142, -0.052), 0.016, 0.02, 0.1, 7, 0.004, *c); k.rod(at(u, -0.178, -0.052), at(u, -0.178 - l * 0.7, -0.052), 0.006, 5, STEEL.k(1.15)) }
    for q in [-1.0, 1.0] { k.tube(&[at(0.36 + q * 0.012, -0.12, -0.05), at(0.36 - q * 0.02, -0.17, -0.05), at(0.36 - q * 0.05, -0.27, -0.05), at(0.36 - q * 0.035, -0.38, -0.05)], &[0.012, 0.015, 0.011, 0.011], 6, IRON) } if k.lod < 2 { k.bolt(at(0.36, -0.155, -0.06), -Vec3::Z, 0.015, STEEL) }
    // tape hoop on a nail
    let n = k.segs(14) as usize; let o: Vec<Vec2> = circle(0.095, n).into_iter().map(|p| p + vec2(0.57, -0.2)).collect(); mould(k, &o, &[(0.0, -0.025), (0.0, -0.05), (0.03, -0.05), (0.03, -0.025)], CORAL.mat(Mat::Fabric)); if k.lod < 2 { k.rod(at(0.57, -0.135, -0.02), at(0.57, -0.13, -0.07), 0.007, 5, IRON) }
}
fn ropes(k: &mut K) {
    let coil = |k: &mut K, u: f32, y: f32, w: f32, h: f32, r: f32, p: S| { let n = if k.hi() { 28 } else { 12 }; for i in 0..if k.lod == 2 { 1 } else { 2 } { let f = i as f32; let a: Vec<Vec3> = (0..=n).map(|j| { let a = j as f32 / n as f32 * TAU; let e = 1.0 - 0.15 * f; at(u + a.sin() * w * e * (1.0 - 0.45 * a.cos().max(0.0)) + 0.012 * (f - 1.0), y - h + a.cos() * h * (e + 0.03) , -0.05 - r * 1.3 * (f % 2.0) - 0.05 * a.cos().max(0.0)) }).collect(); k.tube(&a, &[if k.lod == 2 { r * 1.6 } else { r * 1.15 }], 5, p.k(1.0 - 0.06 * f)) } };
    let cleat = |k: &mut K, u: f32, y: f32| { k.b(at(u, y, -0.02), vec3(0.09, 0.14, 0.03), 0.006, WALNUT); k.beam(at(u, y + 0.01, -0.03), at(u, y + 0.03, -0.13), 0.035, 0.035, 0.006, OAK) }; let he = s(Mat::Fabric, 0xC9A873);
    cleat(k, -0.24, 0.4); coil(k, -0.24, 0.45, 0.2, 0.36, 0.021, he); if k.lod < 2 { k.tube(&[at(-0.3, 0.14, -0.1), at(-0.24, 0.15, -0.125), at(-0.17, 0.12, -0.1)], &[0.024], 5, he.k(0.85)); k.tube(&[at(-0.17, 0.12, -0.1), at(-0.125, 0.08, -0.105), at(-0.1, -0.02, -0.1), at(-0.088, -0.2, -0.085), at(-0.085, -0.42, -0.07)], &[0.02, 0.02, 0.02, 0.02, 0.023], 5, he) }
    cleat(k, 0.27, 0.4); coil(k, 0.27, 0.45, 0.15, 0.24, 0.016, s(Mat::Fabric, 0x4F8E96)); // float on a short line
    k.tube(&[at(0.3, 0.43, -0.12), at(0.36, 0.1, -0.13), at(0.35, -0.12, -0.1)], &[0.009], 4, he.k(0.8)); k.at(Mat4::from_translation(at(0.35, -0.22, -0.1)), |k| { k.lathe(vec3(0.0, -0.13, 0.0), &[(0.0, 0.0), (0.05, 0.01), (0.085, 0.06), (0.092, 0.1)], 20, CORAL); k.lathe(vec3(0.0, -0.03, 0.0), &[(0.092, 0.0), (0.092, 0.035)], 20, CREAM); k.lathe(vec3(0.0, 0.005, 0.0), &[(0.092, 0.0), (0.085, 0.045), (0.045, 0.1), (0.022, 0.12), (0.0, 0.122)], 20, CORAL) })
}
/// Patch painted into the wall: concentric rings of tint-coloured plaster, brightness per ring, the outer ring exactly the wall colour.
fn patch(k: &mut K, c: Vec2, o: &[Vec2], rings: &[(f32, [f32; 3])]) {
    let n = o.len() as u32; let mut m = MeshData::new(); for (f, col) in rings { for p in o { let p = c + *p * *f; let mut v = Vertex::new(at(p.x, p.y, -0.003), -Vec3::Z, vec2(p.x, -p.y) / Mat::Plaster.info().tile_m); let c = [0, 1, 2].map(|i| (WALL[i] as f32 * col[i]).min(255.0) as u8); v.col = [c[0], c[1], c[2], 255]; v.mat = Mat::Plaster as u8; v.flags = 1; m.verts.push(v) } }
    for j in 0..rings.len() as u32 - 1 { for i in 0..n { let (a, b) = (j * n + i, j * n + (i + 1) % n); m.idx.extend([a, a + n, b + n, a, b + n, b]) } } for i in 1..n - 1 { m.idx.extend([0, i, i + 1]) } k.raw(m)
}
/// Where a picture hung: a paler rectangle with dusty edges, and its nail.
fn ghost(k: &mut K) { let o = rc(0.62, 0.78); patch(k, Vec2::ZERO, &o, &[(0.955, [1.0, 1.04, 1.1]), (0.972, [0.86, 0.82, 0.77]), (1.0, [1.0; 3])]); if k.lod < 2 { k.rod(at(0.0, 0.33, 0.0), at(0.0, 0.337, -0.026), 0.006, 5, IRON); rect(k, 0.0, 0.29, 0.007, 0.06, 0.03, -0.0045, pt(0x8A7F78)) } }
/// Damp that came in at the top and ran down in tongues: darkest under its upper edge, paler on the way down, with a tide line only here and there.
/// Its rim is the wall colour, like the other patches.
fn damp(k: &mut K) {
    let n = [34usize, 17, 9][k.lod as usize]; let g = |u: f32, c: f32, w: f32| (-((u - c) / w).powi(2)).exp(); let rows = [0.0f32, 0.07, 0.2, 0.45, 0.72, 0.9, 0.95, 1.0]; let mut m = MeshData::new();
    for i in 0..=n { let u = lerp(-0.55, 0.55, i as f32 / n as f32); let e = (1.0 - (u / 0.55).abs().powi(4)).max(0.0); let hi = 0.35 - 0.05 * (1.0 - e) - 0.018 * (u * 17.0 + 1.0).sin().abs(); let run = 0.26 + 0.34 * g(u, -0.2, 0.17) + 0.09 * g(u, -0.4, 0.07) + 0.19 * g(u, 0.1, 0.11) + 0.12 * g(u, 0.34, 0.09) + 0.015 * (u * 41.0).sin(); let lo = hi - run * (0.15 + 0.85 * e);
        let vein = 0.82 + 0.18 * (u * 53.0 + 0.7).sin() * (u * 19.0).cos(); let tide = smoothstep(0.1, 0.65, (u * 14.0 + 2.1).sin() + 0.4 * (u * 37.0).sin());
        for r in rows { let v = lerp(hi, lo, r); let wet = if r <= 0.0 || r >= 1.0 { 0.0 } else { ((1.0 - r).powf(1.35) * 0.85 * vein + if r > 0.85 && r < 0.94 { 0.2 * tide } else { 0.03 }) * e }.clamp(0.0, 1.0);
            let mut q = Vertex::new(at(u, v, -0.003), -Vec3::Z, vec2(u, -v) / Mat::Plaster.info().tile_m); let c = [0.27f32, 0.35, 0.47]; let c = [0, 1, 2].map(|j| (WALL[j] as f32 * (1.0 - c[j] * wet)) as u8); q.col = [c[0], c[1], c[2], 255]; q.mat = Mat::Plaster as u8; q.flags = 1; m.verts.push(q) } }
    let w = rows.len() as u32; for i in 0..n as u32 { for j in 0..w - 1 { let a = i * w + j; m.idx.extend([a + 1, a + w + 1, a + w, a + 1, a + w, a]) } } k.raw(m)
}
/// Scuffs from carried furniture and shouldered bags.
fn scuffs(k: &mut K) { for (i, (u, v, w, a)) in [(-0.2, 0.04, 0.34, 0.06), (-0.05, -0.03, 0.42, -0.03), (0.2, 0.06, 0.26, 0.1), (0.24, -0.08, 0.18, -0.12), (-0.3, -0.1, 0.16, 0.02)].into_iter().enumerate() { let r = Vec2::from_angle(a); let h = 0.012 + 0.006 * (i % 3) as f32; let o: Vec<Vec2> = [vec2(-0.5, 0.0), vec2(-0.3, -1.0), vec2(0.25, -0.8), vec2(0.5, 0.0), vec2(0.3, 0.9), vec2(-0.2, 1.0)].iter().map(|p| r.rotate(vec2(p.x * w, p.y * h))).collect(); patch(k, vec2(u, v), &o, &[(0.55, [0.76, 0.71, 0.66]), (1.0, [1.0; 3])]) } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn sizes_faces_and_budgets() { let mut bad = vec![]; assert_eq!(ITEMS.len(), PROPS.len());
        for q in PROPS { let Some(i) = ITEMS.iter().find(|i| i.name == q.name) else { bad.push(format!("{} has no ITEMS row", q.name)); continue }; let (l, sh) = super::super::build(q); assert!(sh.is_empty()); let m = &l[0].0; let (a, b) = m.bounds();
            if i.y - i.h * 0.5 < 1.05 || i.y + i.h * 0.5 > 2.365 { bad.push(format!("{} does not fit between chair rail and picture rail", i.name)) } if b.z > 0.0125 { bad.push(format!("{} goes {} m into the wall", i.name, b.z)) } if -a.z > i.d + 0.006 || b.x.max(-a.x) > i.w * 0.5 + 0.012 || b.y.max(-a.y) > i.h * 0.5 + 0.012 { bad.push(format!("{} is {:?}..{:?}, table says {i:?}", i.name, a.to_array(), b.to_array())) } 
            // limit: 1750 for ropes, coats and hats only: rounder shapes, Art director 17:38, QA yes 23 Dec
            let limit = if matches!(i.name, "wall_ropes" | "wall_coats" | "wall_coats_b" | "wall_hats") { 1750 } else { 1250 };
            if m.tris() > limit { bad.push(format!("{}: {} triangles", i.name, m.tris())) }
            // the renderer culls back faces: what a person in the room looks at must be a front face
            for (lod, (m, _)) in l.iter().enumerate() { let bvh = TriBvh::new(m); let key = |t: usize| { let mut a = [0, 1, 2].map(|j| (m.verts[m.idx[t * 3 + j] as usize].p() * 1e4).round().as_ivec3().to_array()); a.sort(); a }; let mut twice = std::collections::HashMap::new(); for t in 0..m.tris() { *twice.entry(key(t)).or_insert(0) += 1 } /* cloth is two sheets back to back */ let mut g = Rng::new(5); let (mut hit, mut wrong) = (0, 0); for _ in 0..3000 { let p = vec3(g.range(a.x, b.x), g.range(a.y, b.y), -0.03); let d = vec3(g.range(-0.7, 0.7), g.range(-0.6, 0.6), 1.0).normalize(); if let Some((_, t)) = bvh.hit_tri(p - d * 3.0, d, 9.0) { hit += 1; let w = [0, 1, 2].map(|j| m.verts[m.idx[t as usize * 3 + j] as usize].p()); if (w[1] - w[0]).cross(w[2] - w[0]).dot(d) > 0.0 && twice[&key(t as usize)] < 2 { wrong += 1 } } } if wrong * 100 > hit { bad.push(format!("{} lod{lod}: {wrong} of {hit} rays meet a back face", i.name)) } } } assert!(bad.is_empty(), "{}", bad.join("\n")) }
}
