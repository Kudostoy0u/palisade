//! Brick wall panels whose window is closed: the panel has no opening (furniture or a stair stands behind it), but the street sees a real window with
//! frame, sill, lintel and curtain or shutter. Same size and collider as `kit/brick/wall`, which itself shows closed shutters.
//! World picks one with `pal_world::building`; a bricked-up window is the rare exception (BASICS 133).
use super::geo::*;
use super::style::*;
use super::wall::{self, Op, H, K, T};
use pal_core::*;
use rayon::prelude::*;

/// What fills the window of a panel without an opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill { /// both shutters closed; what `kit/brick/wall` shows
    Shut, /// curtains drawn behind the glass
    Drapes, /// roller blind most of the way down, a net below it
    Blind, /// one shutter closed, the other folded back on the wall, curtain behind the glass
    Ajar, /// walled up long ago
    Bricked, /// bare brickwork, for retaining walls
    Plain }
/// The panels beside `wall`, all of them `kit/brick/<name>` with every finish.
pub const PANELS: [(&str, Fill); 5] = [("wall_drapes", Fill::Drapes), ("wall_blind", Fill::Blind), ("wall_ajar", Fill::Ajar), ("wall_bricked", Fill::Bricked), ("wall_plain", Fill::Plain)];
/// Off switch: false registers none of [`PANELS`], and World falls back to `wall`.
const CLOSED: bool = true;

/// How far the sash stands in front of the one in an open panel. The collider stays flat, so the pane must not lie deep behind it.
const FORWARD: f32 = 0.03;
/// Plane of the cloth behind the glass, and the back of the opening behind that.
const CLOTH_Z: f32 = 0.004 - FORWARD;
const BACK: f32 = 0.01;

/// Frame, sash and shutters of a closed window in the opening `r` of the outer skin.
pub(super) fn window(g: &mut G, r: Rect, p: &Pal, fill: Fill) {
    let o = Op { r, k: K::Win, mx: 2, my: 3, shut: 0 }; let shut = fill == Fill::Shut; let back = if shut { -T + 0.06 } else { BACK };
    for (x, n) in [(r.x0, 1.0), (r.x1, -1.0)] { g.quad([vec3(x, r.y0, -T), vec3(x, r.y1, -T), vec3(x, r.y1, back), vec3(x, r.y0, back)], Vec3::X * n, p.frame) }
    for (y, n) in [(r.y0, 1.0), (r.y1, -1.0)] { g.quad([vec3(r.x0, y, -T), vec3(r.x1, y, -T), vec3(r.x1, y, back), vec3(r.x0, y, back)], Vec3::Y * n, p.frame) }
    g.quad([vec3(r.x0, r.y0, back), vec3(r.x1, r.y0, back), vec3(r.x1, r.y1, back), vec3(r.x0, r.y1, back)], -Vec3::Z, DARK.k(0.6));
    wall::casing_ext(g, &o, p); let c = r.cx();
    if !shut { let mut s = G::new(g.lod); wall::sash(&mut s, &o, 0.065, p); g.m.append(&s.m.at(Vec3::Z * -FORWARD)); }
    // closed leaves sit in the opening, their face a hand's breadth in front of the wall; an open one lies flat on the bricks
    if shut { for q in [rect(r.x0 + 0.01, c - 0.006, r.y0 + 0.01, r.y1 - 0.01), rect(c + 0.006, r.x1 - 0.01, r.y0 + 0.01, r.y1 - 0.01)] { leaf(g, q, p, 0.02) } if g.lod == 0 { let y = (r.y0 + r.y1) * 0.5; wall::tb(g, -1.0, rect(c - 0.2, c + 0.2, y - 0.03, y + 0.03), T + 0.03, 0.03, 0.0, 0, DARK) } }
    if fill == Fill::Ajar { leaf(g, rect(r.x0 + 0.01, c - 0.01, r.y0 + 0.01, r.y1 - 0.01), p, 0.02); leaf(g, rect(r.x1 + 0.03, r.x1 + r.w() * 0.5 + 0.01, r.y0 + 0.01, r.y1 - 0.01), p, 0.0) }
}
/// Louvred shutter, let into the wall by `sink`, with its two strap hinges at the outer edge.
fn leaf(g: &mut G, r: Rect, p: &Pal, sink: f32) {
    let mut s = G::new(g.lod); wall::shutter(&mut s, r, p);
    if g.lod == 0 { let left = r.cx() < 0.0; for y in [r.y0 + 0.12, r.y1 - 0.18] { let (a, b) = if left { (r.x0, r.x0 + 0.24) } else { (r.x1 - 0.24, r.x1) }; wall::tb(&mut s, -1.0, rect(a, b, y, y + 0.05), T + 0.045, 0.012, 0.0, 0, DARK) } }
    g.m.append(&s.m.at(Vec3::Z * sink));
}
/// Cloth behind the glass. It keeps its own colour through the repaint of a finish, so it is added afterwards.
fn cloth(fill: Fill, finish: u8, lod: u8) -> MeshData {
    let mut g = G::new(lod); let r = wall::window(St::Brick)[0].r; let (a, b, top) = (r.x0 + 0.02, r.x1 - 0.02, r.y1 - 0.04); let dye = |k: u8| { let c = super::dress::CLOTH[(finish as usize + k as usize) % super::dress::CLOTH.len()]; fixed(Mat::Fabric, c[0], c[1], c[2]).k(0.9) };
    let face = |g: &mut G, q: Rect, z: f32, p: Paint| g.quad([vec3(q.x0, q.y0, z), vec3(q.x1, q.y0, z), vec3(q.x1, q.y1, z), vec3(q.x0, q.y1, z)], -Vec3::Z, p);
    match fill {
        Fill::Drapes => { let p = dye(1); let c = r.cx(); pleats(&mut g, rect(a, c - 0.03, r.y0 + 0.03, top - 0.12), 7, p); pleats(&mut g, rect(c + 0.03, b, r.y0 + 0.03, top - 0.12), 7, p); face(&mut g, rect(a, b, top - 0.15, top), CLOTH_Z - 0.008, p.k(0.86)) }
        Fill::Ajar => { let p = dye(3); pleats(&mut g, rect(r.cx() - 0.02, b, r.y0 + 0.03, top), 7, p) }
        Fill::Blind => { let low = r.y0 + 0.66; pleats(&mut g, rect(a, b, r.y0 + 0.03, low + 0.05), 12, fixed(Mat::Fabric, 206, 204, 196)); face(&mut g, rect(a, b, low, top), CLOTH_Z - 0.009, fixed(Mat::Fabric, 222, 194, 146)); if lod < 2 { g.board(vec3(a, low - 0.035, CLOTH_Z - 0.013), vec3(b, low, CLOTH_Z - 0.005), 0.0, PZ | NX | PX, 0, fixed(Mat::WoodPainted, 120, 84, 60)) } }
        Fill::Shut | Fill::Bricked | Fill::Plain => {}
    }
    g.m
}
/// Cloth hanging in `n` soft folds: each strip leans to the other side, and so catches the light differently. Flat from a distance.
fn pleats(g: &mut G, r: Rect, n: usize, p: Paint) {
    let n = if g.lod == 0 { n } else { 1 }; let d = if n > 1 { 0.007 } else { 0.0 }; let w = r.w() / n as f32;
    for i in 0..n { let (x0, x1) = (r.x0 + w * i as f32, r.x0 + w * (i + 1) as f32); let s = if i % 2 == 0 { d } else { -d }; let nrm = vec3(s * 2.0, 0.0, -w).normalize() * if w > 0.0 { 1.0 } else { -1.0 };
        g.quad([vec3(x0, r.y0, CLOTH_Z - s), vec3(x1, r.y0, CLOTH_Z + s), vec3(x1, r.y1, CLOTH_Z + s), vec3(x0, r.y1, CLOTH_Z - s)], nrm, p.k(if n == 1 { 0.95 } else if i % 2 == 0 { 1.0 } else { 0.86 })) }
}

/// One panel in one finish, ready to register.
pub fn mesh(fill: Fill, finish: u8, lod: u8) -> MeshData {
    let m = wall::closed(St::Brick, lod, -2.5, 2.5, &[], None, fill); let mut m = if finish == 0 { m } else { repaint(&m, St::Brick, finish).unwrap_or(m) }; strip_roles(&mut m); m.append(&cloth(fill, finish, lod)); m
}
pub fn register(reg: &mut MeshRegistry) {
    if !CLOSED { return } let jobs: Vec<(&str, Fill, u8)> = PANELS.iter().flat_map(|&(n, f)| (0..FINISHES).map(move |k| (n, f, k))).collect();
    let built: Vec<_> = jobs.par_iter().map(|&(n, f, k)| (super::part_name("brick", n, k), [32.0f32, 95.0, 1600.0].into_iter().enumerate().map(|(l, d)| (mesh(f, k, l as u8), d)).collect::<Vec<_>>())).collect();
    for (name, l) in built { reg.add_lods(&name, l, wall::wall_shapes(-2.5, 2.5, H, T, &[])); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_windows_fit_the_wall_and_the_budget() {
        for (n, f) in PANELS.iter().copied().chain([("wall", Fill::Shut)]) { let t: Vec<usize> = (0..3u8).map(|l| mesh(f, 1, l).tris()).collect(); println!("  {n}: {t:?} triangles"); assert!(t[0] <= 900 && t[2] < t[1] && t[1] < t[0], "{n} {t:?}");
            for l in 0..3u8 { let m = mesh(f, 0, l); let (a, b) = m.bounds(); assert!((a.x + 2.5).abs() < 1e-3 && (b.x - 2.5).abs() < 1e-3 && a.z > -T - 0.13, "{n} lod{l} {a} {b}");
                let wrong = m.idx.chunks(3).filter(|t| { let v = |i: usize| m.verts[t[i] as usize]; let c = (v(1).p() - v(0).p()).cross(v(2).p() - v(0).p()); c.length() > 1e-9 && c.dot(v(0).n() + v(1).n() + v(2).n()) < 0.0 }).count(); assert_eq!(wrong, 0, "{n} lod{l} flipped") } }
    }
}
