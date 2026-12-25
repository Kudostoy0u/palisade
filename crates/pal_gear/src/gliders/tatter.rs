//! TATTER: the head of a storm sail that lost the argument. A laminated bow, sprung like an archer's, and eight long torn strips of heavy cloth that stream
//! from it, all blown one way; sky between them. Long at the tips, short in the middle, so the view stays free. Our own design.
//! Opening: the bow hinges out of a closed V, then the strips run out one after the other from the middle to the tips.
use super::common::*;
use super::*;
use pal_core::math::hash2;
use pal_core::mesh::tube;
use std::f32::consts::TAU;

pub const STRIPS: usize = 8;
const NAMES: [&str; STRIPS + 4] = ["gear/glider_tatter_bow_l", "gear/glider_tatter_bow_r", "gear/glider_tatter_strip_0", "gear/glider_tatter_strip_1", "gear/glider_tatter_strip_2", "gear/glider_tatter_strip_3", "gear/glider_tatter_strip_4", "gear/glider_tatter_strip_5", "gear/glider_tatter_strip_6", "gear/glider_tatter_strip_7", "gear/glider_tatter_lines", "gear/glider_tatter_bar"];
pub const GLIDER: Glider = Glider { name: "tatter", whole: "gear/glider_tatter", pieces: &NAMES, build, pose };
pub fn entries() -> Vec<Entry> { vec![entry!("gear/glider_tatter"), entry!(NAMES[0]), entry!(NAMES[1]), entry!(NAMES[2]), entry!(NAMES[3]), entry!(NAMES[4]), entry!(NAMES[5]), entry!(NAMES[6]), entry!(NAMES[7]), entry!(NAMES[8]), entry!(NAMES[9]), entry!(NAMES[10]), entry!(NAMES[11])] }

// ---------- paints ----------
/// The three glued layers of the bow: ash, walnut, ash.
pub const ASH: Pt = pt(Mat::WoodPainted, 0xC39A68, 0.22); pub const WALNUT_LAY: Pt = pt(Mat::WoodPainted, 0x6F4630, 0.20);
pub const INDIGO: Pt = pt(Mat::Fabric, 0x2E3E74, 0.0); pub const FADED: Pt = pt(Mat::Fabric, 0x5B72B0, 0.0); pub const CORAL: Pt = pt(Mat::Fabric, 0xE9623F, 0.0); pub const MEND: Pt = pt(Mat::Fabric, 0xD9A441, 0.0); pub const HEMP: Pt = pt(Mat::Fabric, 0xD6C499, 0.0); pub const TARRED: Pt = pt(Mat::Fabric, 0x7C603D, 0.0); pub const WRAP: Pt = pt(Mat::Fabric, 0xEADFC8, 0.0);
pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.40);
const BAR: Bar = Bar { ring: BRASS, strap: pt(Mat::Fabric, 0x26345A, 0.0), tail: CORAL, buckle: BRASS, bar: ASH, grip: pt(Mat::Leather, 0x74482F, 0.2), cap: BRASS };

// ---------- the bow ----------
/// The bow, `u` -1..1 from tip to tip: arched, its tips swept back and turned up a little at the very end.
pub fn bow(u: f32) -> Vec3 { let s = u.abs(); vec3(1.80 * (u - 0.045 * u * u * u) / 0.955, 1.80 - 0.40 * s.powf(1.9) + 0.10 * smoothstep(0.86, 1.0, s), -0.34 + 0.36 * s.powf(1.7)) }
fn along(u: f32) -> Vec3 { (bow((u + 0.01).min(1.0)) - bow((u - 0.01).max(-1.0))).normalize_or(Vec3::X) }
/// Half of the bow, `side` -1 left or 1 right.
fn half(side: f32) -> Asm {
    let mut a = Asm::default(); let n = 11; let at = |t: f32| bow(side * t);
    // three layers, each thinner towards the tip, the middle one a little narrower so that the joints show
    for (k, (paint, w)) in [(ASH, 0.052f32), (WALNUT_LAY, 0.045), (ASH, 0.052)].into_iter().enumerate() {
        let rows: Vec<Vec<Vec3>> = (0..=n).map(|i| { let t = 0.012 + 0.988 * i as f32 / n as f32; let d = along(side * t) * side; let back = (Vec3::Z - d * d.z).normalize(); let up = back.cross(d) * side; let thin = lerp(1.0, 0.50, t); let c = at(t) + up * (k as f32 - 1.0) * 0.0175 * thin; let (b, h) = (back * w * 0.5 * lerp(1.0, 0.62, t), up * 0.0088 * thin); vec![c + b + h, c - b + h, c - b - h, c + b - h] }).collect(); a.add(skin(&rows, 35.0).pt(paint)); }
    // whippings that keep the layers from opening, brass ferrule and nock at the tip, half of the hinge in the middle
    for t in [0.30f32, 0.56, 0.80] { a.add(lashing(at(t), along(side * t), 0.036 * lerp(1.0, 0.70, t), 3, 0.0060).pt(HEMP)); }
    // ranging band on the right half only: coral, cream, coral cloth wrapped round and glued, 3 to 1 to 1
    if side > 0.0 { for (t0, t1, p) in [(0.075f32, 0.165f32, CORAL), (0.165, 0.195, WRAP), (0.195, 0.225, INDIGO)] { let q: Vec<Vec3> = (0..=3).map(|i| at(lerp(t0, t1, i as f32 / 3.0))).collect(); a.add(tube(&q, &[0.0405], 10).pt(p)); } }
    a.add(tube(&[at(0.965), at(0.985), at(1.0)], &[0.030, 0.028, 0.022], 9).pt(BRASS)); a.add(tube(&[at(1.0), at(1.0) + vec3(side * 0.020, 0.026, 0.004)], &[0.013, 0.009], 7).pt(BRASS));
    a.add(block(0.070, 0.074, 0.070, 0.006).at(at(0.022)).pt(BRASS)); if side < 0.0 { a.add(rod(0.016, 0.092, 0.002, 12).rx(std::f32::consts::FRAC_PI_2).at(vec3(0.0, 1.80, -0.386)).pt(TARRED.hue(0x4B535E))); }
    a
}

// ---------- the strips ----------
/// Where strip `i` hangs, from left to right: its two corners on the bow, its length in metres, its tone. The right side is not the mirror of the left:
/// other widths and lengths, and the coral one off centre.
const CUT: [(f32, f32, f32, Pt); STRIPS] = [(-0.985, -0.800, 1.34, INDIGO), (-0.755, -0.565, 1.02, FADED), (-0.515, -0.320, 0.80, INDIGO), (-0.275, -0.055, 0.58, FADED), (0.055, 0.262, 0.62, INDIGO), (0.310, 0.500, 0.90, CORAL), (0.560, 0.770, 1.12, INDIGO), (0.800, 0.960, 1.22, FADED)];
fn cut(i: usize) -> (f32, f32, f32, Pt) { CUT[i.min(STRIPS - 1)] }
/// Point of strip `i`: `v` 0..1 across, `t` 0 at the bow .. 1 at the longest thread. The wind comes from the front left: everything leans to the right.
pub fn strip(i: usize, v: f32, t: f32) -> Vec3 {
    let (u0, u1, len, _) = cut(i); let k = i as f32; let p = bow(lerp(u0, u1, v)); let mid = bow((u0 + u1) * 0.5); let narrow = 1.0 - 0.22 * t; let x = mid.x + (p.x - mid.x) * narrow;
    let (y0, z0) = (lerp(p.y, mid.y, 0.6 * t), lerp(p.z, mid.z, 0.6 * t)); let fall = if len > 1.0 { 0.62 } else { 0.40 }; let s = t * len;
    // flying nearly flat behind the bow, then falling off in a long S; folds run lengthwise and grow towards the end; the lee edge curls over
    let wave = 0.085 * (s * 5.2 + k * 1.9).sin() * smoothstep(0.05, 0.6, t); let folds = 0.040 * (v * TAU * 1.35 + k * 2.3 + t * 1.6).sin() * smoothstep(0.0, 0.35, t) + 0.016 * (v * TAU * 3.0 + k + t * 4.0).sin() * smoothstep(0.1, 0.7, t); let curl = 0.075 * smoothstep(0.72, 1.0, v) * smoothstep(0.35, 1.0, t);
    // the outermost cloth gathers inside the tip instead of blowing past it (half span limit)
    let x = x + 0.15 * s * s + 0.045 * (s * 4.1 + k).sin() * t; let x = if x > 1.66 { 1.66 + 0.17 * ((x - 1.66) / 0.17).tanh() } else { x };
    vec3(x, y0 - 0.020 - fall * s * (0.45 + 0.55 * t) + wave + folds + curl, z0 + 0.030 + s * (0.86 - 0.10 * t))
}
/// How much of the length is left at `v` across: two tongues with a rip between them, broken zigzag at both ends.
fn torn(i: usize, v: f32) -> f32 { let split = 0.42 + 0.20 * hash2(i as i32, 3, 5); let tongue = if v < split { 1.0 } else { 0.76 + 0.12 * hash2(i as i32, 8, 5) }; tongue - 0.10 * hash2((v * 9.0) as i32, i as i32, 21) - 0.05 * ((v * 9.0).fract() - 0.5).abs() }
fn rag(i: usize) -> Asm {
    let mut a = Asm::default(); let (u0, u1, len, paint) = cut(i); let split = 0.42 + 0.20 * hash2(i as i32, 3, 5); let rip = 0.52 + 0.16 * hash2(i as i32, 6, 5); let (nl, nt) = (if len > 0.95 { 8 } else { 6 }, 4);
    // whole cloth down to the rip, then the two tongues, each a sheet of its own
    a.add(cloth(&grid(7, nl, |v, t| strip(i, v, t * rip)), 0.008, Vec3::Y).pt(paint)); for (v0, v1) in [(0.0, split - 0.012), (split + 0.012, 1.0)] { a.add(cloth(&grid(4, nt, |v, t| { let v = lerp(v0, v1, v); strip(i, v, lerp(rip, torn(i, v), t)) }), 0.008, Vec3::Y).pt(paint)); }
    // the head: doubled cloth in the other tone, hung on the bow by three sewn loops, so that the wood shows between them
    let other = if paint.col == INDIGO.col { FADED } else { INDIGO }; let thin = 0.043 * lerp(1.0, 0.72, ((u0 + u1) * 0.5).abs());
    a.add(cloth(&grid(7, 1, |v, t| strip(i, v, t * 0.10 / len) + Vec3::Y * 0.007), 0.006, Vec3::Y).pt(other)); for v in [0.20f32, 0.50, 0.80] { let u = lerp(u0, u1, v); let half = along(u) * 0.021; a.add(tube(&[bow(u) - half, bow(u) + half], &[thin * 0.98], 9).pt(other)); }
    // bolt rope down the weather side, longer than the cloth, opening into strands
    let end = torn(i, 0.0) + 0.05; let edge: Vec<Vec3> = (0..=10).map(|k| strip(i, 0.0, end * k as f32 / 10.0) - Vec3::X * 0.008).collect(); a.add(tube(&edge, &[0.0105], 5).pt(HEMP)); let (p, d) = (edge[10], (edge[10] - edge[9]).normalize_or(Vec3::Z)); a.add(lashing(p - d * 0.03, d, 0.0105, 3, 0.0036).pt(TARRED)); for k in 0..3 { let o = Quat::from_axis_angle(d, k as f32 * TAU / 3.0) * d.any_orthonormal_vector(); a.add(tube(&[p, p + d * 0.11 + o * 0.030], &[0.0060, 0.0024], 4).pt(HEMP)); }
    // loose threads out of the torn edges
    for k in 0..4 { let v = 0.12 + 0.25 * k as f32 + 0.06 * hash2(k, i as i32, 31); let t = torn(i, v); let (p, q) = (strip(i, v, t - 0.02), strip(i, v, t)); let d = (q - p).normalize_or(Vec3::Z); let l = 0.07 + 0.09 * hash2(k, i as i32, 32); a.add(tube(&[p, q + d * l * 0.45, q + d * l * 0.75 - Vec3::Y * l * 0.45], &[0.0040, 0.0032, 0.0018], 3).pt(paint)); }
    // one mend: a square of ochre canvas on the longest strip, not quite straight
    // it lies on the same points as the cloth below, so that no fold cuts through it
    if i == 0 { a.add(cloth(&grid(3, 3, |v, t| strip(0, (1.0 + 3.0 * v) / 7.0, (2.0 + 3.0 * t) / nl as f32 * rip) + vec3(0.0, 0.007, 0.004)), 0.006, Vec3::Y).pt(MEND)); }
    // both corners lashed to the bow
    for u in [u0, u1] { a.add(lashing(bow(u), along(u), thin * 0.98, 2, 0.0066).pt(HEMP)); }
    a
}
fn lines() -> Asm { let mut a = Asm::default(); for u in [0.085f32, 0.535, 0.79] { for s in [-1.0f32, 1.0] { line(&mut a, bow(s * u) - Vec3::Y * 0.030, 0.0052, HEMP, TARRED); a.add(lashing(bow(s * u), along(s * u), 0.034, 2, 0.0060).pt(HEMP)); } } a }
fn grips() -> Asm { let mut a = Asm::default(); bar(&mut a, &BAR); a }
fn build() -> Vec<Asm> { let mut v = vec![half(-1.0), half(1.0)]; v.extend((0..STRIPS).map(rag)); v.push(lines()); v.push(grips()); v }

// ---------- movement ----------
const PIN: Vec3 = Vec3::new(0.0, 1.80, -0.34); const HEART: Vec3 = Vec3::new(0.0, 0.02, 0.0);
fn pose(i: usize, f: &Flight) -> Mat4 {
    if i == STRIPS + 3 { return Mat4::IDENTITY } // the bar
    let small = gather(HEART, Vec3::splat(lerp(0.20, 1.0, f.stage(0.42, 0.72)))); if i == STRIPS + 2 { return small * slack(f, 0.25) }
    let strip_no = i.checked_sub(2); let side = match strip_no { None => i as f32 * 2.0 - 1.0, Some(k) => if k < 4 { -1.0 } else { 1.0 } };
    // both halves stand up like a V and fall open; at speed and when braking the bow bends a little further
    let bend = 0.030 * f.speed + 0.035 * f.brake + 0.008 * f.flutter(2.3, 0.1 * side); let half = small * hinge(PIN, Vec3::Z, side * (1.20 * (1.0 - f.stage(0.45, 0.82).min(1.03)) + bend * 0.5)); let Some(k) = strip_no else { return half };
    // strips leave the bow from the middle outwards, whip once and stream, each a little later than its neighbour
    let (u0, u1, len, _) = cut(k); let mid = (u0 + u1) * 0.5; let root = bow(mid); let late = 0.16 * mid.abs(); let out = f.stage(0.60 + late, 0.84 + late); let axis = along(mid); let beat = k as f32 * 0.17;
    half * hinge(root, axis, (0.10 * f.flutter(2.6, -beat) + 0.05 * f.flutter(5.9, -beat * 1.7)) / len.max(0.6) + 0.30 * f.brake + 0.7 * (1.0 - out)) * hinge(root, Vec3::Y, 0.12 * f.flutter(1.9, -beat) / len.max(0.6) + 0.18 * f.bank) * gather(root, vec3(lerp(0.35, 1.0, out), lerp(0.15, 1.0, out), lerp(0.05, 1.0, out)))
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn strips_leave_the_middle_free_and_never_touch_the_bow_again() { for i in 0..STRIPS { let (u0, u1, len, _) = cut(i); assert!(u1 > u0 && len > 0.5); for v in [0.0, 0.5, 1.0] { let p = strip(i, v, 1.0); assert!(p.z > bow((u0 + u1) * 0.5).z + 0.3 && p.x.abs() < 1.86, "strip {i}: {p:?}"); if p.x.abs() < 0.45 { assert!(p.y > 1.28, "strip {i} hangs into the view: {p:?}"); } } } }
}
