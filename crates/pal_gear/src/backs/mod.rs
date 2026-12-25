//! Back pieces for the locker, one file each. Worn on a plain back, they fit any outfit.
//!
//! Like the gliders (`crate::gliders`) each is a list of stiff pieces modelled in their places at rest: the body, and one that moves. The wearer's own is drawn
//! piece by piece with `Back::at`; everybody else's, and everything far away, is the one whole mesh `gear/back_<name>`. Never both at once.
//!
//! Pack space, the one of `gear/backpack_*`: x right, y up, +Z away from the back, metres; the origin is 1.31 m above the ground, the back lies at z 0.
//! Room (docs/WARDROBE.md, rule 6): x -0.36 to 0.32, above y 0.05 only to 0.14 (the launcher lies on the right shoulder), y -0.37 to 0.40, z to 0.175.
use crate::gliders::common::strap;
use crate::tk::*;
use crate::{Built, Entry};
use pal_core::math::{lerp, saturate, smoothstep};
use pal_core::*;
pub mod birdbox;
pub mod boxkite;
pub mod lantern;
pub mod platecam;

/// What the wearer does right now. Any value is safe: `calm` limits them before a piece sees them.
#[derive(Clone, Copy, Debug)]
pub struct Carry {
    /// Seconds, counted by the caller, never read from a clock here.
    pub time: f32,
    /// 0 standing .. 1 sprinting.
    pub speed: f32,
    /// Seconds he has been standing or crouching still. Count it with `Carry::still_after`: when he moves it runs out within 0.2 s, so that nothing jumps.
    pub still: f32,
    /// Where up is, in pack space: +Y as he stands, tilted as he leans or runs.
    pub up: Vec3,
}
impl Carry {
    /// Every pose is the identity.
    pub const REST: Carry = Carry { time: 0.0, speed: 0.0, still: 0.0, up: Vec3::Y };
    /// The next value of `still`, once a frame: counts up while he stands, runs back from fully out (2.5 s) to hidden (2.0 s) within 0.2 s when he moves, then is 0.
    pub fn still_after(still: f32, moving: bool, dt: f32) -> f32 {
        let (still, dt) = (if still.is_finite() { still.max(0.0) } else { 0.0 }, if dt.is_finite() { dt.max(0.0) } else { 0.0 }); if !moving { return (still + dt).min(1e5) }
        let left = still.min(STILL_OUT) - dt * (STILL_OUT - STILL_IN) / 0.2; if left <= STILL_IN { 0.0 } else { left }
    }
    fn calm(self) -> Carry { let c = |v: f32, hi: f32| if v.is_finite() { v.clamp(0.0, hi) } else { 0.0 }; Carry { time: c(self.time, 1e5), speed: c(self.speed, 1.0), still: c(self.still, 1e5), up: if self.up.is_finite() { self.up.normalize_or(Vec3::Y) } else { Vec3::Y } } }
    /// How a thing on a hook hangs: turns from the pack's down to the real down, not further than `most` radians, plus the swing of his steps (`step` radians at a sprint).
    fn hang(&self, most: f32, step: f32) -> Quat {
        let (axis, angle) = Quat::from_rotation_arc(Vec3::Y, if self.up.y < -0.99 { Vec3::X } else { self.up }).to_axis_angle(); let k = self.speed * step; let t = self.time * std::f32::consts::TAU * 1.45; // one swing to each side in two steps
        Quat::from_axis_angle(axis, most * (angle / most).tanh()) * Quat::from_rotation_z(k * t.sin()) * Quat::from_rotation_x(0.35 * k * (2.0 * t + 0.6).sin())
    }
}

/// Seconds of standing still after which a shy thing begins to show itself, and after which it is fully out.
pub const STILL_IN: f32 = 2.0; pub const STILL_OUT: f32 = 2.5;

/// One design.
pub struct Back {
    /// Name of the design, as in `gear/back_<name>` and in the pack `back_<name>_0`.
    pub name: &'static str, pub title: &'static str,
    /// One sentence for the shelf.
    pub line: &'static str,
    /// The whole thing at rest: for other players, the menu and the far view.
    pub whole: &'static str,
    /// Mesh names of the stiff pieces, in the order of `build` and `pose`.
    pub pieces: &'static [&'static str],
    /// Unfinished pieces in their places at rest. The baker paints them.
    pub build: fn() -> Vec<Asm>,
    /// Where piece `i` is now, relative to its place at rest. The identity at `Carry::REST`.
    pub pose: fn(usize, &Carry) -> Mat4,
}
impl Back {
    pub fn asm(&self) -> Asm { let mut a = Asm::default(); for p in (self.build)() { a.0.append(&p.0); } a }
    /// Matrix of piece `i` in pack space. Safe for every number.
    pub fn at(&self, i: usize, c: &Carry) -> Mat4 { let m = (self.pose)(i.min(self.pieces.len() - 1), &c.calm()); if m.is_finite() { m } else { Mat4::IDENTITY } }
}

/// Every design. Only ever add at the end: a player's choice is saved as the place in this list, counted from 1.
pub const ALL: &[&Back] = &[&birdbox::BACK, &lantern::BACK, &platecam::BACK, &boxkite::BACK];
/// The design a mesh belongs to, whole or piece.
pub fn find(mesh: &str) -> Option<&'static Back> { ALL.iter().copied().find(|b| b.whole == mesh || b.pieces.contains(&mesh)) }

/// Cushions towards the back between `y0` and `y1`, `w` wide, and two straps that run over the shoulders.
fn harness(a: &mut Asm, w: f32, y0: f32, y1: f32, pad: Pt, strap_paint: Pt) {
    let h = (y1 - y0) / 3.0; for i in 0..3 { a.add(slab(&rrect(0.0, y0 + h * (i as f32 + 0.5), w, h - 0.010, 0.018, 1), &[], 0.024, 0.008).at(Vec3::Z * 0.010).pt(pad)); }
    for x in [-0.064f32, 0.064] {
        a.add(strap(&[vec3(x, y1 - 0.060, 0.022), vec3(x, y1 - 0.004, 0.018), vec3(x * 1.02, y1 + 0.014, 0.004), vec3(x * 1.04, y1 + 0.013, -0.012), vec3(x * 1.06, y1 + 0.006, -0.026)], Vec3::X, 0.038, 0.007).pt(strap_paint));
        a.add(strap(&[vec3(x.signum() * (w * 0.5 - 0.016), y0 + 0.030, 0.012), vec3(x.signum() * (w * 0.5 + 0.008), y0 + 0.022, 0.004), vec3(x.signum() * (w * 0.5 + 0.018), y0 + 0.018, -0.016)], Vec3::Y, 0.024, 0.006).pt(strap_paint));
    }
}
/// Flat buckle, `w` = width of the strap it holds; its face looks out of the back, the strap runs up and down.
fn buckle(w: f32) -> MeshData { crate::gliders::common::buckle(w).scaled(vec3(0.40, 1.0, 1.0)).ry(-std::f32::consts::FRAC_PI_2) }
/// Plain round stick from `p` to `q`.
fn stick(p: Vec3, q: Vec3, r: f32, sides: u32) -> MeshData { rod(r, p.distance(q), 0.0, sides).rot(Quat::from_rotation_arc(Vec3::Y, (q - p).normalize_or(Vec3::Y))).at(p) }
/// Nail or screw head at `p` that looks out of the back.
fn nail(p: Vec3, r: f32) -> MeshData { turn(&[(r, -0.001), (r, r * 0.30), (0.0, r * 0.60)], 0.0, 7).rx(std::f32::consts::FRAC_PI_2).at(p) }
/// Ellipsoid with half axes `r`, `rows` from pole to pole, poles at +-Y.
fn ball(r: Vec3, rows: u32, segs: u32) -> MeshData { let p: Vec<(f32, f32)> = (0..=rows).map(|i| { let a = i as f32 / rows as f32 * std::f32::consts::PI; (a.sin().max(0.0) * if i == 0 || i == rows { 0.0 } else { 1.0 }, -a.cos()) }).collect(); turn(&p, 0.0, segs).scaled(r) }
/// A side board: outline in (z, y), `t` thick across x, in the middle of `x`.
fn side(outline: &[(f32, f32)], x: f32, t: f32, bevel: f32) -> MeshData { slab(&pts(outline), &[], t, bevel).ry(-std::f32::consts::FRAC_PI_2).at(Vec3::X * x) }
/// Metres up to which the pieces are drawn (show the whole beyond) and up to which the coarsest whole is: far enough that nothing vanishes in a scope.
pub const NEAR: f32 = 40.0; pub const FAR: f32 = 260.0;

/// Plain meshes with their distances: the whole in three steps, a piece in one. The baked pack replaces the first step only, the app keeps the others.
pub fn lods(mesh: &str) -> Option<Vec<(MeshData, f32)>> {
    let b = find(mesh)?; if b.whole == mesh { let mut l = part_lods(&b.asm().done(1.0, 0.06, false)); if let Some(e) = l.last_mut() { e.1 = FAR } return Some(l) }
    let i = b.pieces.iter().position(|p| *p == mesh)?; (b.build)().into_iter().nth(i).map(|a| vec![(a.done(1.0, 0.06, false), NEAR)])
}
pub fn list() -> Vec<Entry> { fn none() -> Built { (MeshData::default(), vec![]) } ALL.iter().flat_map(|b| std::iter::once(b.whole).chain(b.pieces.iter().copied())).map(|n| (n, none as fn() -> Built)).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps_reach_far_enough() {
        for b in ALL { let l = lods(b.whole).unwrap_or_default(); println!("STEPS {}: {:?}", b.name, l.iter().map(|s| (s.0.tris(), s.1)).collect::<Vec<_>>()); assert!(l.len() == 3 && l[2].1 == FAR && l.windows(2).all(|w| w[0].1 < w[1].1 && w[0].0.tris() > w[1].0.tris()), "{}", b.name);
            for p in b.pieces { assert_eq!(lods(p).map(|l| (l.len(), l[0].1)), Some((1, NEAR)), "{p}") } }
    }
    /// The bird slips back: hidden again within 0.2 s of the first step at any frame rate, and in steps, not at once.
    #[test]
    fn shy_things_slip_back() {
        for hz in [30.0f32, 60.0, 144.0] { let dt = 1.0 / hz; let mut s = 0.0; for _ in 0..(5.0 * hz) as i32 { s = Carry::still_after(s, false, dt) } assert!((s - 5.0).abs() < 0.05);
            let at = |s: f32| birdbox::BACK.at(1, &Carry { still: s, ..Carry::REST }).w_axis.truncate(); let (out, mut last, mut t, mut most) = (at(s).length(), at(s), 0.0, 0.0f32); while s > 0.0 { s = Carry::still_after(s, true, dt); t += dt; most = most.max(at(s).distance(last)); last = at(s); assert!(t < 0.2 + dt * 1.5, "{hz} Hz: still out after {t} s") }
            assert!(last.length() < 1e-5 && (hz < 59.0 || most < out * 0.45), "{hz} Hz: jumps {most} of {out}") }
        assert_eq!(Carry::still_after(1.0, true, 0.01), 0.0); for x in [f32::NAN, f32::INFINITY, -3.0] { for m in [true, false] { assert!(Carry::still_after(x, m, 0.1).is_finite() && Carry::still_after(1.0, m, x).is_finite()) } }
    }
    #[test]
    fn backs_keep_the_rules() {
        for b in ALL {
            let built = (b.build)(); assert_eq!(built.len(), b.pieces.len(), "{}", b.name); let m = b.asm().0; let (lo, hi) = m.bounds(); println!("{} {} tris in {:?}, {lo:?} {hi:?}", b.name, m.tris(), built.iter().map(|p| p.0.tris()).collect::<Vec<_>>());
            assert!(m.verts.iter().all(|v| v.p().is_finite() && v.n().is_finite()), "{}: not a number", b.name); assert!((2_500..=5_000).contains(&m.tris()), "{}: {} triangles", b.name, m.tris());
            // the room on the back, at rest and in every pose
            let mut cs = vec![Carry::REST]; for t in 0..40 { for speed in [0.0f32, 0.5, 1.0] { let a = t as f32 * 0.7; cs.push(Carry { time: t as f32 * 0.17, speed, still: if speed == 0.0 { t as f32 * 0.12 } else { 0.0 }, up: vec3(a.sin() * 0.5, 1.0, a.cos() * 0.6) }) } }
            for c in cs { for (i, p) in built.iter().enumerate() { let q = b.at(i, &c); for v in &p.0.verts { let p = q.transform_point3(v.p()); assert!(p.x > -0.36 && p.x < if p.y > 0.05 { 0.14 } else { 0.32 } && p.y > -0.37 && p.y < 0.40 && p.z < 0.1755 && p.z > -0.045, "{} piece {i} sticks out at {p:?}, {c:?}", b.name) } } }
            for i in 0..b.pieces.len() { assert!(b.at(i, &Carry::REST).abs_diff_eq(Mat4::IDENTITY, 1e-4), "{} piece {i} does not rest in its place", b.name); for x in [-9.0, 0.0, 1.0, 9.0, f32::NAN, f32::INFINITY] { for up in [Vec3::splat(x), Vec3::NEG_Y, Vec3::ZERO] { let q = b.at(i, &Carry { time: x, speed: x, still: x, up }); assert!(q.is_finite() && q.determinant() > 0.5, "{} piece {i} at {x}", b.name) } } }
            for n in b.pieces.iter().chain([&b.whole]) { assert!(n.starts_with(&format!("gear/back_{}", b.name)) && crate::entries().iter().any(|e| e.0 == *n) && lods(n).is_some_and(|l| l[0].0.tris() > 0), "{n}") } assert!(!b.title.is_empty() && !b.line.is_empty());
        }
    }
}
