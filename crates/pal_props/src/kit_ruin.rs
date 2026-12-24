//! What is left of a brick house: two panels broken along the top and a heap of fallen bricks to lie under the break.
//! `kit/brick/wall_ruin_a` falls from full height at local -X to 1.25 m at +X, `wall_ruin_b` has a bite out of the middle. Same frame as `wall`, all four finishes.
//! The break is laid out twice: [`Break::steps`] in runs of three bricks, which is also the collider, and brick by brick on top of that for the eye.
use super::geo::*;
use super::style::{pal, Pal, St};
use super::wall::{self, band, H, T};
use pal_core::material::Mat;
use pal_core::math::{self, *};
use pal_core::*;

pub const PARTS: [&str; 3] = ["wall_ruin_a", "wall_ruin_b", "ruin_heap"];
const BRICK: f32 = 5.0 / 18.0;
const COURSE: f32 = 0.125;
/// Runs of three bricks across the panel.
const STEPS: usize = 6;
const RUN: f32 = 5.0 / STEPS as f32;

struct Break { steps: [f32; STEPS], seed: u32 }
const FALLING: Break = Break { steps: [4.0, 3.625, 3.0, 2.5, 1.625, 1.25], seed: 11 };
const BITE: Break = Break { steps: [3.875, 3.25, 1.75, 1.5, 2.75, 3.5], seed: 29 };
fn broken(part: &str) -> Option<&'static Break> { match part { "wall_ruin_a" => Some(&FALLING), "wall_ruin_b" => Some(&BITE), _ => None } }

impl Break {
    /// Top edge over brick number `i`, at most one course off the run it belongs to. The outer bricks stay level so a neighbour or corner post meets a clean joint.
    fn top(&self, i: usize, fine: bool) -> f32 {
        let h = self.steps[i / 3]; if !fine || i == 0 || i == 17 { return h }
        let k = math::hash2(i as i32, self.seed as i32, 91); h - if k < 0.42 { COURSE } else { 0.0 }
    }
    /// Runs of equal height: (x0, x1, top).
    fn runs(&self, fine: bool) -> Vec<(f32, f32, f32)> {
        let mut out: Vec<(f32, f32, f32)> = vec![];
        for i in 0..18 { let (x, h) = (-2.5 + i as f32 * BRICK, self.top(i, fine)); match out.last_mut() { Some(l) if (l.2 - h).abs() < 1e-3 => l.1 = x + BRICK, _ => out.push((x, x + BRICK, h)) } }
        out
    }
}

/// Upright face of the wall between two heights, in rows that match the ends of a whole panel.
fn face(g: &mut G, side: f32, z: f32, x: [f32; 2], y: [f32; 2], p: Paint) {
    let mut rows = vec![y[0]]; rows.extend([0.4, 3.35].into_iter().filter(|r| *r > y[0] + 0.05 && *r < y[1] - 0.05)); rows.push(y[1]);
    for w in rows.windows(2) { let n = g.m.verts.len(); g.quad([vec3(x[0], w[0], side * z), vec3(x[1], w[0], side * z), vec3(x[1], w[1], side * z), vec3(x[0], w[1], side * z)], Vec3::Z * side, p); if side < 0.0 { wall::on_grid(g, n, -2.5) } }
}
/// Plaster of the inside with a ragged upper edge; the brick shows above it.
fn plaster(g: &mut G, b: &Break, p: &Pal) {
    const DADO: f32 = 1.1; let low = |i: usize| { let h = b.top(i.min(17), true).min(b.top(i.saturating_sub(1), true)); (h - 0.16 - math::hash2(i as i32, b.seed as i32, 92) * 0.62).clamp(0.35, 3.6) };
    for i in 0..18 { let (x0, x1) = (-2.5 + i as f32 * BRICK, -2.5 + (i + 1) as f32 * BRICK); let (h0, h1) = (low(i), low(i + 1)); let z = T;
        let q = |g: &mut G, a: [f32; 2], b: [f32; 2], p: Paint| if b[0].max(b[1]) - a[0].min(a[1]) > 1e-3 { g.quad([vec3(x0, a[0], z), vec3(x1, a[1], z), vec3(x1, b[1], z), vec3(x0, b[0], z)], Vec3::Z, p) };
        q(g, [0.0; 2], [h0.min(DADO), h1.min(DADO)], p.low_in); if h0 > DADO || h1 > DADO { q(g, [DADO.min(h0), DADO.min(h1)], [h0, h1], p.wall_in) }
        let n = vec3(h0 - h1, BRICK, 0.3).normalize(); g.quad([vec3(x0, h0, z), vec3(x1, h1, z), vec3(x1, h1, z - 0.02), vec3(x0, h0, z - 0.02)], n, p.wall_in.k(0.62)) }
}

fn panel(b: &Break, lod: u8) -> MeshData {
    let p = pal(St::Brick); let core = p.raw.k(0.92); let mut g = G::new(lod); let runs = b.runs(lod < 2); let inner = if lod < 2 { T - 0.02 } else { T };
    for &(x0, x1, h) in &runs {
        face(&mut g, -1.0, T, [x0, x1], [0.0, h], p.ext); face(&mut g, 1.0, inner, [x0, x1], [0.0, h], if lod < 2 { core } else { p.wall_in });
        g.quad([vec3(x0, h, -T), vec3(x1, h, -T), vec3(x1, h, T), vec3(x0, h, T)], Vec3::Y, core.k(0.94));
    }
    let mut cut = |x: f32, y0: f32, y1: f32, n: f32| g.quad([vec3(x, y0, -T), vec3(x, y1, -T), vec3(x, y1, T), vec3(x, y0, T)], Vec3::X * n, core.k(0.8));
    for w in runs.windows(2) { let (l, r) = (w[0], w[1]); if l.2 > r.2 { cut(l.1, r.2, l.2, 1.0) } else { cut(l.1, l.2, r.2, -1.0) } }
    if let (Some(a), Some(z)) = (runs.first(), runs.last()) { cut(-2.496, 0.0, a.2, -1.0); cut(2.496, 0.0, z.2, 1.0) }
    g.quad([vec3(-2.5, 0.01, -T), vec3(2.5, 0.01, -T), vec3(2.5, 0.01, T), vec3(-2.5, 0.01, T)], -Vec3::Y, core);
    if lod < 2 { plaster(&mut g, b, &p) } band(&mut g, -1.0, -2.5, 2.5, 0.0, 0.24, T, 0.036, 0.014, &[], 0.0, p.base);
    if lod == 0 { teeth(&mut g, &runs, b.seed, &p) }
    for v in &mut g.m.verts { if v.nrm[2].unsigned_abs() > 118 { v.col[3] = if v.pos[1] < 0.2 { 205 } else { 250 } } }
    if lod < 2 { wall::even_front(&mut g.m); weather(&mut g.m, &[], 0.1, 2.0 * H, 0.24) } g.m
}
/// Half bricks left standing in every other course of a high step, and loose ones on top.
fn teeth(g: &mut G, runs: &[(f32, f32, f32)], seed: u32, p: &Pal) {
    let r = |a: i32, b: i32| math::hash2(a, b, seed + 93);
    for (k, w) in runs.windows(2).enumerate() { let (l, r2) = (w[0], w[1]); let (s, lo, hi) = if l.2 > r2.2 { (1.0f32, r2.2, l.2) } else { (-1.0, l.2, r2.2) }; let n = ((hi - lo) / COURSE).round() as i32; if n < 2 { continue }
        for j in (0..n - 1).step_by(2) { let y = lo + j as f32 * COURSE; let d = 0.07 + r(k as i32, j) * 0.075; let (a, b) = if s > 0.0 { (l.1, l.1 + d) } else { (l.1 - d, l.1) }; g.board(vec3(a, y + 0.004, -T + 0.004 + r(j, 3) * 0.02), vec3(b, y + COURSE - 0.008, T - 0.03), 0.0, if s > 0.0 { NX } else { PX }, 0, single(p, r(j, k as i32 + 5))) } }
    for (k, &(x0, x1, h)) in runs.iter().enumerate() { if r(k as i32, 7) > 0.55 || h > 3.9 { continue } let c = vec3(lerp(x0, x1, 0.5), h + 0.05, (r(k as i32, 8) - 0.5) * 0.08);
        let m = Mat4::from_translation(c) * Mat4::from_rotation_y((r(k as i32, 9) - 0.5) * 1.1); g.xf(m, |g| g.board(vec3(-0.12, -0.05, -0.06), vec3(0.12, 0.05, 0.06), 0.0, NY, 0, single(p, r(k as i32, 10)))) }
}
/// Colour of one brick by itself: the wall texture has joints and cannot be used on it. Takes the finish of the house on some of them.
fn single(p: &Pal, k: f32) -> Paint { let bare = fixed(Mat::Concrete, 196, 112, 86); if k < 0.3 { Paint { mat: Mat::Brick, ..p.ext }.k(0.9) } else { bare.k(0.78 + k * 0.32) } }

/// Fallen bricks, 2.5 x 1.2 m and 0.6 m high, origin on the ground in the middle.
fn heap(lod: u8) -> MeshData {
    let p = pal(St::Brick); let mut g = G::new(lod); let (hx, hz, top) = (1.25f32, 0.6f32, 0.46f32); let (nu, nv) = if lod == 0 { (10usize, 6usize) } else { (5, 3) }; let r = |a: i32, b: i32| math::hash2(a, b, 97);
    let at = |i: usize, j: usize| { let (u, v) = (i as f32 / nu as f32 * 2.0 - 1.0, j as f32 / nv as f32 * 2.0 - 1.0); let e = (1.0 - u * u).max(0.0) * (1.0 - v * v).max(0.0); let rim = 0.93 + r(i as i32 + 40, j as i32) * 0.07; vec3(u * (1.0 - v * v * 0.5).sqrt() * hx * rim, e.powf(0.7) * top * (0.8 + r(i as i32, j as i32) * 0.35) - 0.03, v * (1.0 - u * u * 0.5).sqrt() * hz * rim) };
    let dust = fixed(Mat::Gravel, 188, 128, 102); for i in 0..nu { for j in 0..nv { let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]; let n = (q[2] - q[0]).cross(q[1] - q[3]).normalize_or(Vec3::Y); g.quad(q, if n.y < 0.0 { -n } else { n }, dust.k(0.86 + r(i as i32 + 20, j as i32) * 0.2)) } }
    if lod < 2 { let n = if lod == 0 { 44 } else { 14 }; for k in 0..n { let (u, v) = ((r(k, 1) * 2.0 - 1.0) * 0.92, (r(k, 2) * 2.0 - 1.0) * 0.86); let y = ((1.0 - u * u) * (1.0 - v * v)).powf(0.7) * top; let half = if r(k, 6) < 0.4 { 0.07 } else { 0.125 };
        let m = Mat4::from_translation(vec3(u * (1.0 - v * v * 0.5).sqrt() * hx, y + 0.015, v * (1.0 - u * u * 0.5).sqrt() * hz)) * Mat4::from_rotation_y(r(k, 3) * 6.28) * Mat4::from_rotation_x((r(k, 4) - 0.5) * 1.0) * Mat4::from_rotation_z((r(k, 5) - 0.5) * 0.9); g.xf(m, |g| g.board(vec3(-half, -0.05, -0.06), vec3(half, 0.05, 0.06), 0.0, NY, 0, single(&p, r(k, 7)))) } g.bake(0.35, &MeshData::new()) } else { g.m }
}

pub fn mesh(part: &str, lod: u8) -> MeshData { match broken(part) { Some(b) => panel(b, lod), None => heap(lod) } }
pub fn shapes(part: &str) -> Vec<Shape> {
    let Some(b) = broken(part) else { return [(1.1f32, 0.5f32, 0.2f32), (0.72, 0.34, 0.42)].map(|(x, z, h)| Shape::boxy(vec3(0.0, h * 0.5, 0.0), vec3(x * 2.0, h, z * 2.0))).to_vec() };
    b.steps.iter().enumerate().map(|(i, h)| Shape::boxy(vec3(-2.5 + (i as f32 + 0.5) * RUN, h * 0.5, 0.0), vec3(RUN, *h, T * 2.0))).collect()
}
pub fn register(reg: &mut MeshRegistry) {
    for part in PARTS { let plain: Vec<MeshData> = (0..3).map(|l| mesh(part, l)).collect(); let far = if part == "ruin_heap" { [24.0, 70.0, 260.0] } else { [32.0, 95.0, 1600.0] };
        for f in 0..super::style::FINISHES { let l = plain.iter().zip(far).map(|(m, d)| { let mut m = super::style::repaint(m, St::Brick, f).unwrap_or_else(|| m.clone()); super::style::strip_roles(&mut m); (m, d) }).collect(); reg.add_lods(&format!("kit/brick/{part}{}", ["", ".b", ".c", ".d"][f as usize % 4]), l, shapes(part)); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panels_stay_in_budget_and_get_lighter() {
        for part in PARTS { let t: Vec<usize> = (0..3).map(|l| mesh(part, l).tris()).collect(); println!("{part}: {t:?}"); assert!(t[0] <= 900 && t[1] < t[0] && t[2] < t[1], "{part}: {t:?}") }
    }
    /// Nobody stands on air: under every collider top there is brick at most one course lower, and a gap between two steps is never narrower than a player.
    #[test]
    fn colliders_follow_the_break() {
        for b in [&FALLING, &BITE] {
            for i in 0..18 { let d = b.steps[i / 3] - b.top(i, true); assert!((0.0..=COURSE + 1e-4).contains(&d), "brick {i}: {d}") }
            assert!(b.steps.iter().all(|h| (h / COURSE).fract() == 0.0 && *h <= H)); assert!(RUN >= 0.6);
        }
    }
    #[test]
    fn roof_units_are_light() { for k in 1..4u8 { let t: Vec<usize> = (0..3).map(|l| super::super::extra::roof_unit(St::Brick, k, l).tris()).collect(); println!("roof unit {k}: {t:?}"); assert!(t[0] <= 700 && t[1] <= t[0] && t[2] <= t[1], "{k}: {t:?}") } }
    #[test]
    fn heap_keeps_its_size() { let (a, b) = heap(0).bounds(); assert!(b.x - a.x < 2.8 && b.z - a.z < 1.5 && b.y < 0.7 && b.y > 0.4, "{a} {b}") }
}
