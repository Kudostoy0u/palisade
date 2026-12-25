//! Fetch, storm signaller: she walks in her own gale. Everything loose on her streams to her left (-X), even at rest.
//! Six torn lengths of one storm sail fly from two hoists, three beside the conductor rod and three from the coat; `pins` gives their fixed lines for the cloth solver.
use crate::body::{face::*, fold::*, form::*, hair::*, rig::*, sculpt::*, wear::*};
use pal_core::math::sdf::{si, ss, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::{J, JN};
use pal_core::*;
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

/// Main cloth.
pub const SLATE: Rgb = [0x6B, 0x78, 0x90];
pub const INK: Rgb = [0x4E, 0x54, 0x69];
pub const BONE: Rgb = [0xDD, 0xD6, 0xC4];
pub const CORAL: Rgb = [0xFF, 0x6B, 0x4A];
pub const HIDE: Rgb = [0x36, 0x37, 0x43];
pub const STEEL: Rgb = [0x70, 0x77, 0x7C];
pub const JET: Rgb = [0x2A, 0x28, 0x2B];
pub const ASH: Rgb = [0xD3, 0xCF, 0xC8];
pub const BOOT: Rgb = [0x4C, 0x38, 0x2D];
pub const IRON: Rgb = [0x4A, 0x4D, 0x52];
const BELT: f32 = 1.045;
/// Hanging folds of the windward coat panel, part of its resting shape: azimuth from the front in degrees, half width in degrees, depth at the hem in metres.
const PLEATS: [(f32, f32, f32); 5] = [(41.0, 9.0, 0.026), (67.0, 9.0, 0.032), (96.0, 7.5, 0.044), (124.0, 7.2, 0.044), (155.0, 7.0, 0.020)];
/// Rows of a coat panel from belt to hem; the last but one is set by the binding.
const ROWS: [f32; 7] = [0.0, 0.07, 0.13, 0.21, 0.30, 0.43, 0.68]; // close together over the hip, where the panel bends most
/// Section of a fold: a narrow round crest between wide valleys.
fn ridge(q: f32) -> f32 { (0.0894 - (q * q + 0.04).powf(0.75)).exp() }
/// Height of those folds at azimuth `a` (degrees), `v` from belt to hem.
fn pleat(a: f32, v: f32) -> f32 { PLEATS.iter().enumerate().map(|(i, (c, w, h))| h * ridge((a - c - if i % 2 == 0 { 2.5 } else { -2.0 } * (v - 0.6)) / (w * lerp(0.70, 1.0, v))) * ((v - 0.07) / 0.93).max(0.0).powf(0.60)).sum() }
/// Flat locks combed back over the skull: azimuth of the root, half width. The first is the white one.
const LOCKS: [(f32, f32); 20] = [(-60.0, 0.0115), (-42.0, 0.0140), (-24.0, 0.0145), (-6.0, 0.0145), (13.0, 0.0140), (31.0, 0.0145), (47.0, 0.0140), (62.0, 0.0130), (77.0, 0.0130), (93.0, 0.0125), (109.0, 0.0130), (126.0, 0.0135), (143.0, 0.0135), (160.0, 0.0135), (178.0, 0.0130), (-163.0, 0.0125), (-144.0, 0.0120), (-124.0, 0.0115), (-103.0, 0.0110), (-80.0, 0.0115)];
/// Locks of the tail: place inside the cord, four points of the middle line, half width. The first is the white one.
const TAIL: [(f32, f32, [(f32, f32, f32); 4], f32); 7] = [
    (0.004, 0.009, [(-0.187, 1.729, 0.118), (-0.261, 1.688, 0.144), (-0.315, 1.660, 0.144), (-0.343, 1.663, 0.130)], 0.0100),
    (-0.008, 0.005, [(-0.183, 1.712, 0.090), (-0.259, 1.667, 0.110), (-0.311, 1.643, 0.112), (-0.337, 1.653, 0.100)], 0.0310),
    (0.007, 0.002, [(-0.185, 1.698, 0.122), (-0.259, 1.639, 0.146), (-0.312, 1.613, 0.143), (-0.346, 1.630, 0.128)], 0.0360),
    (0.008, -0.005, [(-0.178, 1.684, 0.124), (-0.242, 1.620, 0.147), (-0.293, 1.590, 0.143), (-0.331, 1.600, 0.130)], 0.0340),
    (0.001, -0.009, [(-0.168, 1.674, 0.114), (-0.221, 1.605, 0.133), (-0.269, 1.572, 0.131), (-0.301, 1.579, 0.118)], 0.0290),
    (-0.006, -0.007, [(-0.158, 1.670, 0.096), (-0.202, 1.596, 0.110), (-0.238, 1.561, 0.109), (-0.263, 1.568, 0.098)], 0.0220),
    (-0.009, -0.001, [(-0.177, 1.689, 0.070), (-0.246, 1.633, 0.088), (-0.293, 1.612, 0.087), (-0.318, 1.628, 0.077)], 0.0320)];
/// Azimuth and elevation of the hair tie on the skull, degrees.
const TIE: (f32, f32) = (-134.0, 24.0);

/// One torn length of the storm sail: where its hoist sits (x and height at the middle), length, width, rise at the tip, drift backwards, wave phase, width left at the torn end, where along it the half turns sit (0 = none), colour.
#[derive(Clone, Copy)]
pub struct Pennant { pub x: f32, pub y: f32, pub len: f32, pub w: f32, pub up: f32, pub back: f32, pub ph: f32, pub tip: f32, pub turn: [f32; 2], pub ink: bool, /// flown from the coat instead of the jacket
    pub low: bool }
pub const PENNANTS: [Pennant; 6] = [
    Pennant { x: 0.022, y: 1.430, len: 0.424, w: 0.138, up: 0.125, back: 0.090, ph: 0.5, tip: 0.42, turn: [0.66, 0.0], ink: true, low: false },
    Pennant { x: 0.043, y: 1.302, len: 0.120, w: 0.074, up: -0.012, back: 0.026, ph: 2.1, tip: 0.86, turn: [0.0, 0.0], ink: false, low: false }, // torn down to a stump
    Pennant { x: 0.066, y: 1.172, len: 0.325, w: 0.104, up: -0.070, back: 0.080, ph: 3.9, tip: 0.40, turn: [0.58, 0.0], ink: true, low: false },
    Pennant { x: 0.074, y: 0.960, len: 0.215, w: 0.080, up: 0.070, back: 0.045, ph: 1.2, tip: 0.55, turn: [0.66, 0.0], ink: false, low: true },
    Pennant { x: 0.067, y: 0.830, len: 0.394, w: 0.138, up: 0.030, back: 0.085, ph: 1.9, tip: 0.34, turn: [0.48, 0.82], ink: true, low: true },
    Pennant { x: 0.060, y: 0.684, len: 0.185, w: 0.060, up: -0.045, back: 0.002, ph: 2.7, tip: 0.60, turn: [0.62, 0.0], ink: false, low: true }];
/// Rows of a ribbon below BAND and above 1 - BAND are its sewn edge, ten millimetres wide whatever the width of the cloth.
const BAND: f32 = 0.12;

/// Two-sided cloth on a grid of `us` x `vs`, closed at its edges, one colour per cell and side: clean columns for the solver, crisp hems without extra layers.
fn banded(us: &[f32], vs: &[f32], out: Vec3, thick: impl Fn(f32, f32) -> f32, col: impl Fn(f32, f32, bool) -> Rgb, f: impl Fn(f32, f32) -> Vec3) -> MeshData {
    let (nu, nv) = (us.len(), vs.len()); if nu < 2 || nv < 2 { return MeshData::new() } let g: Vec<Vec3> = vs.iter().flat_map(|v| { let f = &f; us.iter().map(move |u| f(*u, *v)) }).collect(); let at = |i: usize, j: usize| g[j * nu + i];
    let mut n: Vec<Vec3> = (0..nu * nv).map(|k| { let (i, j) = (k % nu, k / nu); (at((i + 1).min(nu - 1), j) - at(i.saturating_sub(1), j)).cross(at(i, (j + 1).min(nv - 1)) - at(i, j.saturating_sub(1))).normalize_or(out) }).collect(); if n.iter().map(|n| n.dot(out)).sum::<f32>() < 0.0 { for x in &mut n { *x = -*x } }
    let (mut lu, mut lv) = (vec![0.0f32; nu * nv], vec![0.0f32; nu * nv]); for j in 0..nv { for i in 0..nu { if i > 0 { lu[j * nu + i] = lu[j * nu + i - 1] + at(i, j).distance(at(i - 1, j)) } if j > 0 { lv[j * nu + i] = lv[(j - 1) * nu + i] + at(i, j).distance(at(i, j - 1)) } } }
    let mut m = MeshData::new(); let mut seen: std::collections::BTreeMap<(usize, Rgb, u8), u32> = Default::default(); let pt = |k: usize, s: f32| g[k] + n[k] * s * 0.5 * thick(us[k % nu], vs[k / nu]);
    let mut quad = |k: [usize; 4], s: [f32; 4], c: Rgb, tag: u8, nn: Option<Vec3>, m: &mut MeshData| { let id: Vec<u32> = (0..4).map(|q| *seen.entry((k[q] * 2 + (s[q] > 0.0) as usize, c, tag)).or_insert_with(|| { let mut v = Vertex::new(pt(k[q], s[q]), nn.unwrap_or(n[k[q]] * s[q]), vec2(lu[k[q]], lv[k[q]])); v.col = [c[0], c[1], c[2], 255]; m.verts.push(v); m.verts.len() as u32 - 1 })).collect();
        for t in [[id[0], id[1], id[2]], [id[1], id[3], id[2]]] { let q = t.map(|i| m.verts[i as usize]); let fl = (q[1].p() - q[0].p()).cross(q[2].p() - q[0].p()).dot(q[0].n() + q[1].n() + q[2].n()) < 0.0; if fl { m.idx.extend([t[0], t[2], t[1]]) } else { m.idx.extend(t) } } };
    for j in 0..nv - 1 { for i in 0..nu - 1 { let k = [j * nu + i, j * nu + i + 1, (j + 1) * nu + i, (j + 1) * nu + i + 1]; let (u, v) = ((us[i] + us[i + 1]) * 0.5, (vs[j] + vs[j + 1]) * 0.5); for s in [1.0f32, -1.0] { quad(k, [s; 4], col(u, v, s > 0.0), 0, None, &mut m) } } }
    for i in 0..nu - 1 { for (j, o) in [(0usize, 1usize), (nv - 1, nv - 2)] { let (a, b) = (j * nu + i, j * nu + i + 1); let w = (g[a] - g[o * nu + i]).normalize_or(Vec3::Y); let c = col((us[i] + us[i + 1]) * 0.5, vs[j], true); quad([a, b, a, b], [1.0, 1.0, -1.0, -1.0], c, 1 + (j > 0) as u8, Some(w), &mut m) } }
    for j in 0..nv - 1 { for (i, o) in [(0usize, 1usize), (nu - 1, nu - 2)] { let (a, b) = (j * nu + i, (j + 1) * nu + i); let w = (g[a] - g[j * nu + o]).normalize_or(Vec3::X); let c = col(us[i], (vs[j] + vs[j + 1]) * 0.5, true); quad([a, b, a, b], [1.0, 1.0, -1.0, -1.0], c, 3 + (i > 0) as u8, Some(w), &mut m) } }
    m
}
/// `n` even steps from a to b, both ends included.
fn steps(a: f32, b: f32, n: usize) -> Vec<f32> { (0..=n).map(|i| lerp(a, b, i as f32 / n.max(1) as f32)).collect() }
/// Dye that keeps the colours already on the mesh.
fn weave(m: MeshData, seed: u32) -> MeshData { let c: Vec<[u8; 4]> = m.verts.iter().map(|v| v.col).collect(); let mut m = dye(m, Mat::Fabric, SLATE); for (v, c) in m.verts.iter_mut().zip(c) { let q = mul_rgb([c[0], c[1], c[2]], 1.0 + 0.16 * fbm3(v.p() * 9.0, 2, seed)); v.col = [q[0], q[1], q[2], 255] } m }
/// Plain rectangular frame buckle, facing +Z.
fn frame(w: f32, h: f32, c: Rgb) -> MeshData { let z = 0.0030; let p: Vec<Vec3> = [(0.5f32, 0.5f32), (0.5, -0.5), (-0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].iter().map(|(x, y)| vec3(x * w, y * h, z)).collect(); let mut m = cord(&p, 0.0024, 4); m.append(&cord(&[vec3(-w * 0.5, 0.0, z), vec3(w * 0.52, 0.0, z + 0.0012)], 0.0016, 3)); dye(m, Mat::GunMetal, c) }

/// Flat cast button, facing +Z: a third of the triangles of the shared one.
fn stud(r: f32) -> MeshData { dye(lathe(&[vec2(r, -0.001), vec2(r, 0.0022), vec2(r * 0.72, 0.0036), vec2(0.0, 0.0030)], 8).rx(PI * 0.5), Mat::MetalBare, STEEL) }
/// Strap over the left shoulder that takes the weight of the rod.
fn sling() -> Vec<Vec3> { curve(&[vec3(0.150, 1.075, -0.03), vec3(0.075, 1.180, -0.20), vec3(-0.060, 1.360, -0.20), vec3(-0.118, 1.470, -0.06), vec3(-0.120, 1.505, 0.02), vec3(-0.085, 1.410, 0.18), vec3(0.030, 1.240, 0.20), vec3(0.120, 1.105, 0.17), vec3(0.160, 1.062, 0.06)], 28) }
fn dir(a: f32) -> Vec3 { vec3(a.sin(), 0.0, -a.cos()) }
/// Height of the very top of the conductor rod, low enough to pass under a launcher on the right shoulder. The one number to change: steel, clamps, grip, rings and the far levels all follow; the glass keeps its length, foot and lean stay.
const ROD_TOP: f32 = 1.500;
const ROD_K: f32 = (ROD_TOP - 0.185 - 0.915) / 0.560;
/// Centre line of the steel, foot to glass.
const ROD: [Vec3; 2] = [Vec3::new(0.158, 0.915, 0.156), Vec3::new(0.158 - 0.0930 * ROD_K, 0.915 + 0.560 * ROD_K, 0.156 + 0.0397 * ROD_K)];
/// Heights of the lower and upper clamp, then start and number of the grip rings: between the clamps if there is room, otherwise below them.
fn clamps() -> (f32, f32, f32, usize) { let hi = ROD[1].y - 0.125; let lo = (hi - 0.085).min(1.118); let (a, b) = if hi - lo > 0.17 { (lo + 0.044, hi - 0.043) } else { (0.975, lo - 0.036) }; (lo, hi, a, (((b - a) / 0.029 + 1.01).max(0.0) as usize).min(6)) }
/// Chin a little down: the turn of everything the head carries, about the top of the neck.
const NOD: f32 = -0.070;
fn nod(p: Vec3, w: f32) -> Vec3 { let c = vec3(0.0, 1.600, 0.020); c + Quat::from_rotation_x(NOD * w) * (p - c) }
/// Share of a vertex that the head carries.
fn held(s: &SkinAttr) -> f32 { s.joints.iter().zip(&s.weights).filter(|(j, _)| **j == J::Head as u8 || **j == J::HairA as u8).map(|(_, w)| *w as f32).sum::<f32>() / 255.0 }
fn rod(y: f32) -> Vec3 { ROD[0].lerp(ROD[1], (y - ROD[0].y) / (ROD[1].y - ROD[0].y)) }

/// Radius of the dressed body by angle and height, and how far back it reaches at x, y: cast once, read by every cloth sheet.
struct Hull { r: Vec<f32>, z: Vec<f32> }
const HA: usize = 97; const HY: usize = 13; const HX: usize = 34; const HZ: usize = 76;
fn grid(t: &[f32], nx: usize, x: f32, y: f32) -> f32 { let ny = t.len() / nx.max(1); if nx < 2 || ny < 2 { return 0.0 } let (x, y) = (x.clamp(0.0, nx as f32 - 1.001), y.clamp(0.0, ny as f32 - 1.001)); let (i, j) = (x as usize, y as usize); let g = |i: usize, j: usize| t.get(j * nx + i).copied().unwrap_or(0.0); lerp(lerp(g(i, j), g(i + 1, j), x.fract()), lerp(g(i, j + 1), g(i + 1, j + 1), x.fract()), y.fract()) }
impl Hull {
    fn new(f: &Field) -> Self {
        let r = (0..HA * HY).into_par_iter().map(|i| { let d = dir((i % HA) as f32 / (HA - 1) as f32 * TAU - PI); let c = vec3(0.0, 0.90 + (i / HA) as f32 * 0.0125, 0.010); cast(f, c + d * 0.40, -d, 0.40, 0.0035).map(|q| vec2(q.x, q.z - 0.010).length()).unwrap_or(0.15) }).collect();
        let z = (0..HX * HZ).into_par_iter().map(|i| over(f, (i % HX) as f32 * 0.0125 - 0.310, 0.560 + (i / HX) as f32 * 0.0125, 1.0, 0.0).z).collect(); Hull { r, z }
    }
    fn radius(&self, a: f32, y: f32) -> f32 { grid(&self.r, HA, (a + PI) / TAU * (HA - 1) as f32, (y - 0.90) / 0.0125) }
    fn back(&self, x: f32, y: f32) -> f32 { grid(&self.z, HX, (x + 0.310) / 0.0125, (y - 0.560) / 0.0125) }
}
pub struct Fetch { fr: Form, head: Head, dr: Drape, boot: Boot, hull: Hull }
impl Default for Fetch { fn default() -> Self { Self::new() } }
impl Fetch {
    pub fn new() -> Self {
        let face = Face { width: 0.95, long: 0.955, angle: 0.04, jaw: 0.81, chin: 0.79, chin_f: -0.0035, chin_y: 0.001, cheek: 0.50, bone: 0.29, brow: 0.0, nose_w: 0.68, nose_len: 0.95, nose_f: -0.0030, bridge: -0.10, lip: 1.28, mouth_w: 0.95, smile: 0.003, eye_open: 1.065, eye_tilt: 0.0016, eye_w: 1.06, age: 0.14, neck: 0.74, lash: 0.58, brow_w: 0.50, brow_tilt: -0.58, skin: rgb(0xD6B08C), lips: rgb(0xBE8A74), blush: rgb(0xBE7E62), iris: rgb(0x64807C), hair: rgb(0x4A413F), ..Default::default() };
        let mut s = Fetch { hull: Hull { r: vec![], z: vec![] }, fr: Form::new(Build { fem: 1.0, bulk: 0.88, belly: 0.0, hand: 1.08 }), head: Head::new(face), dr: Drape::new(&DrapeCfg { seed: 73, depth: 0.45, cuff: 0.0, ankle: 0.0, waist: 1.02, noise: 0.0012 }), boot: Boot { top: 0.300, shaft: 1.02, wide: 1.06, sole: 0.040, toe: 1.04 } }; let h = Hull::new(&|p| s.under(p)); s.hull = h;
        let mut z = s.hull.z.clone(); for lee in [false, true] { for i in 0..64 * 64 { let p = s.panel(lee, (i % 64) as f32 / 63.0, (i / 64) as f32 / 63.0, 0.006); let (x, y) = (((p.x + 0.310) / 0.0125).round(), ((p.y - 0.560) / 0.0125).round()); if x >= 0.0 && y >= 0.0 && (x as usize) < HX { if let Some(q) = z.get_mut(y as usize * HX + x as usize) { *q = q.max(p.z) } } } }
        s.hull.z = (0..z.len()).map(|k| { let (i, j) = (k % HX, k / HX); let mut m = 0.0f32; for y in j.saturating_sub(1)..=j + 1 { for x in i.saturating_sub(1)..=(i + 1).min(HX - 1) { m = m.max(z.get(y * HX + x).copied().unwrap_or(0.0)) } } m }).collect(); s
    }
    // ---------- garments as fields
    /// Cloth pulled over the shoulder: three creases each side that run out of the armpit and die on the shoulder, with a soft roll between them.
    fn armhole(q: Vec3) -> f32 {
        let (o, back) = (vec2(0.168, 1.318), q.z > 0.0); let side = smoothstep(0.012, 0.045, (q.z - 0.008).abs()); if side <= 0.0 || q.x < 0.06 { return 0.0 } let p = vec2(q.x, q.y); let e = p - o; let l = e.length(); if l > 0.20 { return 0.0 } let a = e.y.atan2(-e.x).to_degrees(); let bend = 60.0 * l;
        let mut s = 0.0; for (at, len, h) in if back { [(30.0f32, 0.140f32, 0.0055f32), (64.0, 0.190, 0.0085), (104.0, 0.190, 0.0085)] } else { [(38.0, 0.130, 0.0070), (66.0, 0.170, 0.0105), (95.0, 0.150, 0.0085)] } {
            let t = (a - at - bend * 0.25).to_radians() * l; let env = smoothstep(0.02, 0.055, l) * smoothstep(len, len * 0.45, l); s += h * env * (bump(t, 0.0145) - 0.35 * bump(t - 0.029, 0.019)) }
        s * side
    }
    fn arm_folds(&self, p: Vec3) -> f32 {
        let uv = arm_uv(p); let r = p.x >= 0.0; let sd = if r { 211 } else { 223 }; let k = if r { 1.0 } else { 1.12 }; let f = |d: f32| d.to_radians() * 0.055; let c = ARM_CIRC;
        Fan { at: vec2(f(92.0), ELBOW - 0.005), dir: vec2(-1.0, -0.70), spread: 0.95, len: 0.165, n: 4.0, h: 0.0090 * k, seed: sd }.at(uv, c)
        + Fan { at: vec2(f(150.0), 0.070), dir: vec2(-1.0, 0.35), spread: 0.80, len: 0.190, n: 3.0, h: 0.0105, seed: sd + 2 }.at(uv, c)
        + Fan { at: vec2(f(-150.0), 0.070), dir: vec2(1.0, 0.45), spread: 0.80, len: 0.200, n: 3.0, h: 0.0110 * k, seed: sd + 3 }.at(uv, c)
        + Fan { at: vec2(f(128.0), 0.030), dir: vec2(-1.0, 0.10), spread: 0.55, len: 0.130, n: 2.0, h: 0.0120, seed: sd + 6 }.at(uv, c) + Fan { at: vec2(f(-128.0), 0.030), dir: vec2(1.0, 0.10), spread: 0.55, len: 0.130, n: 2.0, h: 0.0120, seed: sd + 7 }.at(uv, c)
        + Buckle { y0: 0.222, y1: 0.352, pitch: 0.038, corners: 3.0, zig: 0.012, h: 0.0100, phase: if r { 0.9 } else { 2.4 }, seed: sd + 4 }.at(uv, c)
    }
    fn body_folds(&self, p: Vec3) -> f32 {
        let uv = torso_uv(p); let f = |d: f32| d.to_radians() * 0.15; let wy = 1.44 - BELT; let mut s = 0.0;
        for (i, sd) in [(1.0f32, 241u32), (-1.0, 257)] {
            s += Fan { at: vec2(i * f(80.0), 0.110), dir: vec2(-i, 0.85), spread: 0.60, len: 0.250, n: 3.0, h: 0.0095, seed: sd }.at(uv, TORSO_CIRC);
            s += Fan { at: vec2(i * f(106.0), 0.120), dir: vec2(i, 0.95), spread: 0.62, len: 0.290, n: 3.0, h: 0.0070, seed: sd + 1 }.at(uv, TORSO_CIRC);
        }
        s + Buckle { y0: wy - 0.125, y1: wy - 0.014, pitch: 0.046, corners: 5.0, zig: 0.016, h: 0.0095, phase: 1.7, seed: 271 }.at(uv, TORSO_CIRC)
    }
    /// Storm yoke across the shoulders: lower edge, negative inside.
    pub fn yoke(p: Vec3) -> f32 { let e = if p.z > 0.0 { 1.318 + 0.22 * p.x.abs() } else { 1.392 + 0.10 * p.x.abs() }; (e - p.y).max(arm_co(ax(p)).x - 0.085) }
    /// Leather chest panel, wider and higher towards the windward (right) shoulder.
    pub fn chest(p: Vec3) -> f32 { let y = p.y; let top = 1.374 + 0.13 * p.x; let w = lerp(0.092, 0.124, smoothstep(1.06, 1.34, y)); if p.z > 0.02 { return 0.2 } let (a, b) = ((p.x - 0.008).abs() - w, (y - top).max(1.072 - y)); vec2((a + 0.016).max(0.0), (b + 0.016).max(0.0)).length() + (a + 0.016).max(b + 0.016).min(0.0) - 0.016 }
    pub fn jacket(&self, p: Vec3) -> f32 {
        let q = ax(p); let c = arm_co(q); let y = p.y; let fr = &self.fr;
        let blouse = 0.006 * bump(y - 1.105, 0.040); let peplum = 0.007 * smoothstep(1.02, 0.95, y);
        let mut b = fr.torso(p) - 0.0120 - blouse - peplum + 0.005 * bump(y - BELT, 0.022); let on = smoothstep(-0.03, 0.07, c.x) * smoothstep(-0.16, -0.09, c.y);
        let slack = 0.006 + 0.0085 * bump(c.x - 0.285, 0.055);
        let mut a = fr.arm(p) - 0.012 - slack + 0.0050 * bump(c.x - 0.065, 0.090) * smoothstep(-0.01, 0.045, c.y); if a < 0.035 { a -= self.arm_folds(p) * smoothstep(-0.02, 0.045, c.x) * smoothstep(0.360, 0.335, c.x) } { let rad = vec2(c.y * 1.03, c.z * 0.95).length(); if c.x > 0.29 { a = si(a, rad - lerp(0.068, 0.0440, smoothstep(0.305, 0.352, c.x)), 0.005) } } a = si(a, c.x - 0.385, 0.004);
        if b < 0.035 { b -= self.body_folds(p) * (1.0 - on) * smoothstep(1.46, 1.36, y) * smoothstep(BELT + 0.006, BELT + 0.03, y) * (1.0 - 0.75 * smoothstep(0.01, -0.02, Self::chest(p))) }
        let mut d = su(b, a, 0.045); if d > 0.04 { return d.max(0.940 - y) }
        d += Self::armhole(q); d -= 0.0022 * smoothstep(0.0060, -0.0020, Self::yoke(p)); d -= 0.0050 * smoothstep(0.0030, -0.0015, Self::chest(p));
        let r = vec2(p.x, p.z - 0.012).length(); let ny = 1.500 + 0.024 * ((p.z - 0.012) / r.max(0.02)).max(0.0) - 0.012 * ((0.012 - p.z) / r.max(0.02)).max(0.0);
        d = ss(d, (r - 0.060).max(ny - 0.03 - y), 0.006); d = si(d, y - ny - (r - 0.060).max(0.0) * 1.6 - 0.010, 0.008);
        if c.x > 0.12 && c.y > -0.15 && y < 0.99 { return d } si(d, 0.945 - y, 0.006)
    }
    pub fn trousers(&self, p: Vec3) -> f32 {
        let mut d = Trousers { f: &self.fr, d: &self.dr, top: 1.000, hem: 0.360, loose: 0.0035, flare: 0.0 }.sdf(p) + 0.005 * smoothstep(0.480, 0.450, p.y); if d < 0.03 && p.y > 0.47 { let uv = leg_uv(p); let sd = if p.x > 0.0 { 311 } else { 331 }; let f = |a: f32| a.to_radians() * 0.08;
            d -= Fan { at: vec2(f(-80.0), 0.10), dir: vec2(1.0, 0.55), spread: 0.75, len: 0.200, n: 3.0, h: 0.0065, seed: sd }.at(uv, LEG_CIRC) + Fan { at: vec2(f(178.0), 0.430), dir: vec2(1.0, -0.35), spread: 0.85, len: 0.150, n: 3.0, h: 0.0085, seed: sd + 1 }.at(uv, LEG_CIRC) + Fan { at: vec2(f(-178.0), 0.430), dir: vec2(-1.0, 0.25), spread: 0.85, len: 0.150, n: 3.0, h: 0.0085, seed: sd + 2 }.at(uv, LEG_CIRC);
            d -= 0.0040 * smoothstep(0.003, -0.002, Self::knee(p)) }
        d
    }
    pub fn knee(p: Vec3) -> f32 { let q = ax(p); let c = (q.x - leg_x(p.y)).atan2(-p.z).abs() * 0.075; vec2(c / 0.060, (p.y - 0.520) / 0.085).length() * 0.060 - 0.060 }
    /// Tall boot: close shaft with a dipped top, over the ordinary boot foot.
    pub fn boots(&self, p: Vec3) -> f32 {
        let q = ax(p); let top = 0.440 + 0.030 * smoothstep(0.03, -0.06, p.z); let cuff = smoothstep(top - 0.045, top - 0.035, p.y);
        let mut s = self.fr.leg(p) - 0.0130 - 0.0050 * smoothstep(0.38, 0.44, p.y) - 0.0040 * cuff - 0.004 * smoothstep(0.22, 0.14, p.y); let uv = leg_uv(p); let sd = if p.x > 0.0 { 411 } else { 431 };
        if s < 0.03 { s -= Buckle { y0: 0.670, y1: 0.845, pitch: 0.036, corners: 3.0, zig: 0.010, h: 0.0080, phase: 0.7 + sd as f32, seed: sd }.at(uv, LEG_CIRC) }
        s = si(s, (p.y - top).max(0.085 - p.y), 0.005); let mut d = su(s, self.boot.upper(p).max(p.y - 0.20), 0.026);
        if p.z > 0.0 { d -= 0.0032 * smoothstep(0.013, 0.011, (q.x - leg_x(p.y)).abs()) * smoothstep(0.10, 0.12, p.y) } d // back stay
    }
    /// Forearm guard: a stiff leather shell with a raised spine on the outside.
    pub fn guard(&self, p: Vec3) -> f32 {
        let c = arm_co(ax(p)); let u = (c.x - 0.345) / 0.170; let r = lerp(0.0525, 0.0425, u.clamp(0.0, 1.0)); let a = c.z.atan2(c.y); let rad = vec2(c.y * 1.03, c.z * 0.95).length();
        let flare = 0.0065 * smoothstep(0.10, 0.0, u) + 0.0035 * smoothstep(0.92, 1.0, u); let spine = 0.0050 * smoothstep(0.42, 0.30, a.abs()); let d = si(rad - r - flare - spine, (c.x - 0.430).abs() - 0.085, 0.004); ss(d, (rad - r + 0.0060).max(c.x - 0.360), 0.002)
    }
    fn under(&self, p: Vec3) -> f32 { self.jacket(p).min(self.trousers(p)) }

    // ---------- cloth sheets
    /// Split coat panel. `lee` = the short left one that the wind lifts; the windward one is pressed to the leg. u runs from the front edge round to the back, v from belt to hem.
    pub fn panel(&self, lee: bool, u: f32, v: f32, lift: f32) -> Vec3 {
        let a = if lee { lerp(-34.0, -168.0, u) } else { lerp(24.0, 187.0, u) }.to_radians(); let d = dir(a); let w = v.powf(1.3);
        // deep folds hang from the belt: round crests, open valleys, each with its own reach
        let ph = a * if lee { 1.62 } else { 1.60 } + if lee { 0.30 } else { 0.05 } + 0.10 * noise3(vec3(a * 1.3, v * 1.4, 0.0), 91) + 0.10 * v; let own = 0.75 + 0.5 * noise3(vec3(ph.floor() * 2.3, 0.0, 0.5), 97); let fold = (0.5 - 0.5 * (ph * 2.0 * PI).cos()).powf(0.95) * own * 0.92;
        let pl = if lee { 0.0 } else { pleat(a.to_degrees(), v) }; let end = if lee { lerp(0.790, 0.742, u) + 0.008 * (fold - 0.4) } else { lerp(0.672, 0.630, smoothstep(0.1, 0.9, u)) + 0.012 - 0.80 * pl }; let y = lerp(BELT + 0.004, end, v); // a crest hangs lower than a valley: the hem runs in a wave
        let c = vec3(0.0, y.max(0.905), 0.010); let b = c + d * if lee { self.hull.radius(a, c.y) + 0.002 * smoothstep(0.0, 0.25, v) } else { [-0.030f32, 0.0, 0.030].iter().map(|h| self.hull.radius(a, (c.y + h).max(0.905))).sum::<f32>() / 3.0 + 0.005 * smoothstep(0.0, 0.15, v) }; /* averaged over six centimetres, so the hip is a curve and not a corner */ let flute = if lee { 0.074 * v.powf(1.25) * fold } else { 0.021 * v.max(0.0).powf(0.90) + pl } + 0.003 * v * (a * 11.0 + 2.0).sin();
        let mut p = b + d * (flute + 0.012 * v * v + w * if lee { 0.016 } else { 0.002 }); p.y = y; if lee { p.x -= 0.086 * w; p.y += 0.070 * w * smoothstep(0.0, 0.7, u); p.z += 0.030 * w } else { p.x -= 0.048 * w; p.y += 0.030 * w * smoothstep(0.55, 0.0, u); p.z += 0.016 * w * smoothstep(0.4, 1.0, u) }
        let t = |p: Vec3| self.trousers(p); if t(p) < 0.013 { p = project(&t, p, 0.013).0 } let n = d; p + n * lift
    }
    /// Skin weights of the coat panels; the pennants on the lower hoist start from the same ones, so their pins never part from the coat.
    fn panel_w(p: Vec3) -> [f32; JN] {
        let mut w = dangle(p, Mask::Coat, 0.30 * smoothstep(0.96, 0.68, p.y) * smoothstep(0.190, 0.090, p.x)); let k = 0.45 * smoothstep(0.03, 0.13, p.z) * smoothstep(0.170, 0.085, p.x); // the back hangs from the hips, so a stride never drags the hoist round the legs
        for j in [J::ThighR, J::ThighL, J::ShinR, J::ShinL] { let t = w[j as usize] * k; w[j as usize] -= t; w[J::Hips as usize] += t * 0.65; w[J::Back2 as usize] += t * 0.35 }
        let z = p.z.clamp(-0.09, 0.10); let l = weigh(vec3(p.x, p.y, z), Mask::Leg); let side = 0.94 * smoothstep(0.058, 0.150, p.x) * smoothstep(1.02, 0.94, p.y) * (1.0 - 0.60 * smoothstep(0.03, 0.19, p.z)); // over the windward thigh it moves as the trousers do, or the leg would cut through it
        let b = std::array::from_fn(|j| lerp(w[j], l[j], side)); Self::front(p, w, b)
    }
    /// The bend over the raised thigh, one law for the trousers and the coat above them: with the same weights at the same height the cloth stays outside the leg at any angle.
    /// The thigh swings up to 105 degrees under cloth that hangs f = 0.12 m before the joint. Such a sheet folds over itself unless its weight grows by less than (w^2 + (1-w)^2) / f per metre;
    /// the tangent grows exactly like that, spread over 40 cm and the same across the whole panel, or neighbouring columns twist. `hang` = weights the cloth has above the bend, `rest` = its weights elsewhere.
    fn front(p: Vec3, hang: [f32; JN], rest: [f32; JN]) -> [f32; JN] {
        let lap = smoothstep(0.17, -0.10, p.z) * smoothstep(0.0, 0.03, p.x.abs()) * smoothstep(0.42, 0.24, -p.x); if lap <= 0.0 { return rest }
        let mut h = hang; for j in [J::ThighR, J::ThighL, J::ShinR, J::ShinL] { h[J::Hips as usize] += h[j as usize]; h[j as usize] = 0.0 }
        let t = weigh(vec3(p.x, p.y.min(0.79), p.z.clamp(-0.09, 0.10)), Mask::Leg); let bend = 0.5 + 0.5 * ((((1.05 - p.y) / 0.40).clamp(0.0, 1.0) - 0.5) * PI * 0.5).tan();
        std::array::from_fn(|j| lerp(rest[j], lerp(h[j], t[j], bend), lap))
    }
    /// Fixed point on hoist `i` at `v` (0 = lower corner, 1 = upper).
    pub fn pin(&self, i: usize, v: f32) -> Vec3 {
        let s = &PENNANTS[i]; let y = s.y + (v - 0.5) * s.w; let x = s.x + (s.y - y) * if s.low { 0.06 } else { 0.19 };
        if s.low { // on the windward coat panel: march down its back edge
            let q = self.on_coat(x, y, 0.013); vec3(x, y, q.z) }
        else { let f = |p: Vec3| self.jacket(p); over(&f, x, y, 1.0, 0.012) }
    }
    /// Point on the windward coat panel at a given x and height.
    fn on_coat(&self, x: f32, y: f32, lift: f32) -> Vec3 { let (mut lo, mut hi) = (0.0f32, 1.0f32); let mut q = Vec3::ZERO; for _ in 0..14 { let m = (lo + hi) * 0.5; let u = self.panel_u(x, m); q = self.panel(false, u, m, lift); if q.y > y { lo = m } else { hi = m } } q }
    fn panel_u(&self, x: f32, v: f32) -> f32 { let (mut lo, mut hi) = (0.45f32, 1.0f32); for _ in 0..12 { let m = (lo + hi) * 0.5; if self.panel(false, m, v, 0.0).x > x { lo = m } else { hi = m } } (lo + hi) * 0.5 }
    /// Surface of a ribbon: u from the hoist to the torn end, v from the lower to the upper edge. `pin` is the hoist sampled by v. The width turns about the middle line at each half turn, so the reverse shows.
    fn fly(s: &Pennant, pin: &dyn Fn(f32) -> Vec3, clear: &Hull, u: f32, v: f32) -> Vec3 {
        let torn = smoothstep(0.84, 1.0, u) * 0.055 * (noise3(vec3(v * 7.0, s.ph * 5.0, 0.5), 61) + 0.6 * noise3(vec3(v * 19.0, s.ph * 5.0, 3.5), 62)) / s.len * 0.55; let t = u.max(0.0) + torn; let mid = pin(0.5);
        let small = (s.len / 0.40).min(1.0); let c = |t: f32| { let g = smoothstep(0.0, 0.30, t) * small; vec3(mid.x - s.len * 0.90 * t - 0.012 * t * (9.0 * t + s.ph).sin(), mid.y + s.up * t.powf(1.4) + g * (0.030 * (5.0 * t + s.ph).sin() - 0.030 * s.ph.sin() * (1.0 - t)), mid.z + s.back * t.powf(0.9) + 0.044 * small * (6.6 * t + s.ph).sin() * smoothstep(0.02, 0.45, t)) };
        let half = |t: f32| 0.5 * s.w * lerp(1.0, s.tip, t.clamp(0.0, 1.0).powf(1.15)) * (1.0 + 0.05 * (11.0 * t + s.ph).sin() * t); let across = |h: f32| { let b = 0.010f32.min(h * 0.45); if v < BAND { -h + b * v / BAND } else if v > 1.0 - BAND { h - b * (1.0 - v) / BAND } else { lerp(b - h, h - b, (v - BAND) / (1.0 - 2.0 * BAND)) } };
        let o = c(t); let tan = (c(t + 0.02) - c((t - 0.02).max(0.0))).normalize_or(Vec3::NEG_X); let up = (Vec3::Y - tan * tan.y).normalize_or(Vec3::Y); let side = tan.cross(up); let th: f32 = s.turn.iter().filter(|c| **c > 0.0).map(|c| PI * smoothstep(c - 0.15, c + 0.15, t)).sum(); let sw = 0.34 * (7.0 * t + s.ph).sin() * smoothstep(0.1, 0.4, t);
        let h = across(half(t)); let free = o + (up * (th + sw).cos() + side * (th + sw).sin()) * h + side * 0.006 * (h / s.w * 9.0 + 14.0 * t + s.ph).sin() * smoothstep(0.05, 0.30, t);
        let r = pin(across(0.5 * s.w) / s.w + 0.5); let mut p = r.lerp(free, smoothstep(0.0, 0.26, t)); p.x = lerp(r.x - s.len * 0.90 * t, p.x, smoothstep(0.0, 0.26, t)); p.z += 0.0075 * (h / s.w * 15.0 + s.ph).sin() * bump(t - 0.10, 0.13); // pleats fan out of the hoist lashings
        if t > 0.0 && p.x > -0.30 { let q = clear.back(p.x, p.y) + 0.013; let d = q - p.z; if d > -0.02 { p.z += 0.5 * (d + (d * d + 0.0004).sqrt()) * smoothstep(0.0, 0.06, t) } } p
    }
    /// Pinned lines for the cloth solver, all in bind pose: six ribbon hoists (lower to upper corner), then the belt edge of the windward and the lee coat panel (front to back).
    pub fn pins(&self) -> Vec<Vec<Vec3>> {
        let mut o: Vec<Vec<Vec3>> = (0..PENNANTS.len()).map(|i| (0..5).map(|j| self.pin(i, j as f32 / 4.0)).collect()).collect();
        for lee in [false, true] { o.push((0..12).map(|j| self.panel(lee, j as f32 / 11.0, 0.0, 0.0)).collect()) } o
    }

    // ---------- hair
    /// The shared neck with its cords and the muscle at the back standing out only half as far.
    fn throat(&self, m: MeshData) -> MeshData { m.map(|v| { let p = v.p(); let (on, o) = self.cords(p); if on <= 0.0 { return } let d = vec3(p.x, 0.0, p.z - 0.022).normalize_or(Vec3::Z); v.pos = (p - d * o * 0.5 * on).into(); let n = v.n().lerp(d, 0.5 * on * smoothstep(0.0, 0.006, o)).normalize_or(d); v.set_n(n) }) }
    /// Where the neck is softened (0..1, the chin stays out) and how far `p` stands above a plain round neck.
    fn cords(&self, p: Vec3) -> (f32, f32) { let k = self.head.f.neck; (smoothstep(1.645, 1.610, p.y) * smoothstep(1.465, 1.520, p.y) * smoothstep(-0.050, -0.040, p.z), cone_f(p, vec3(0.0, 1.655, 0.018), vec3(0.0, 1.47, 0.026), 0.0455 * k, 0.0590 * k).clamp(0.0, 0.016)) }
    /// Thirty-five years, most of them outdoors, laid over the shared head: a soft line from nose to mouth corner and one below it, fans at the eyes, sun on the high places.
    fn weather(&self, m: MeshData) -> MeshData {
        let scalp = cap(&self.head, Line([0.080, 0.062, -0.004, -0.008, -0.060]), 0.0070, |_| 0.0); let m = m.map(|v| { let d = scalp(v.p() - Vec3::Y * Self::temple(v.p())); let q = Head::local(v.p()); if q.z > -0.02 && q.y > -0.02 && v.n().z < 0.6 { let c = mix_rgb([v.col[0], v.col[1], v.col[2]], mul_rgb(JET, 1.3), 0.50 * smoothstep(0.0120, 0.0, d.max(0.0))); v.col[..3].copy_from_slice(&c) } if d < -0.0012 { v.pos = (v.p() - v.n() * 0.0070 * smoothstep(-0.0012, -0.0040, d)).into() } }); // sunk under the hair, so a coarser level never shows a bald spot
        let seg = |p: Vec2, a: Vec2, b: Vec2| { let d = b - a; p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-8)).clamp(0.0, 1.0)) };
        m.map(|v| { let q = Head::local(v.p()); if q.z < 0.0 || q.y < -0.13 { return } let p = vec2(q.x.abs(), q.y); let n = v.n(); if n.z > 0.35 { return } let mut c = [v.col[0], v.col[1], v.col[2]];
            let fold = bump(seg(p, vec2(0.0175, -0.034), vec2(0.0285, -0.062)), 0.0042);
            let fan = [vec2(0.064, 0.008), vec2(0.066, -0.002), vec2(0.063, -0.011)].iter().map(|e| bump(seg(p, vec2(0.0530, -0.001), *e), 0.0022)).fold(0.0, f32::max); let pinch = bump(q.y + 0.004, 0.020) * smoothstep(0.017, 0.007, p.x) * smoothstep(0.070, 0.084, q.z); let bag = bump(seg(p, vec2(0.020, -0.0135), vec2(0.043, -0.0165)), 0.0040);
            v.pos = (v.p() - n * (0.00015 * fold)).into(); v.pos[0] *= 1.0 - 0.20 * pinch; c = mul_rgb(c, 1.0 - 0.03 * fold - 0.07 * fan - 0.02 * bag);
            let sun = (0.80 * bump(p.x, 0.058) * bump(p.y + 0.022, 0.015)).max(0.5 * bump(p.x, 0.045) * bump(p.y - 0.050, 0.018)); let c = mix_rgb(c, rgb(0xB06A4C), 0.19 * sun * (0.8 + 0.4 * noise3(q * 90.0, 23))); v.col[..3].copy_from_slice(&c); })
    }
    /// Where every line of the hair runs to: a point on the skull at the back left of the crown, and the direction in which the tail leaves it.
    fn tie(&self) -> (Vec3, Vec3) { (scalp(&self.head, TIE.0, TIE.1, 0.013), vec3(-0.80, 0.06, 0.60).normalize()) }
    /// Elevation of the hairline at an azimuth, degrees.
    /// How far the hair at the right temple is drawn back, metres.
    fn temple(p: Vec3) -> f32 { let q = Head::local(p); 0.0125 * bump(q.x.atan2(q.z).to_degrees() - 60.0, 20.0) }
    fn brink(az: f32) -> f32 { let k = [(0.0f32, 30.0f32), (38.0, 27.0), (58.0, 12.0), (76.0, -8.0), (92.0, -22.0), (120.0, -24.0), (150.0, -32.0), (181.0, -36.0)]; let back = 9.0 * bump(az - 60.0, 20.0); let a = az.abs(); let i = (0..7).rev().find(|i| a >= k[*i].0).unwrap_or(0); lerp(k[i].1, k[i + 1].1, smoothstep(0.0, 1.0, (a - k[i].0) / (k[i + 1].0 - k[i].0))) + back }
    /// Point at `t` on the shortest way over the skull from the hairline to the tie.
    fn comb(&self, az: f32, el: f32, t: f32, lift: f32) -> Vec3 {
        let d = |az: f32, el: f32| { let (a, e) = (az.to_radians(), el.to_radians()); vec3(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos()) }; let (a, b) = (d(az, el), d(TIE.0, TIE.1)); let w = a.dot(b).clamp(-0.999, 0.999).acos(); let q = (a * ((1.0 - t) * w).sin() + b * (t * w).sin()) / w.sin().max(1e-3);
        scalp(&self.head, q.x.atan2(-q.z).to_degrees(), q.y.clamp(-1.0, 1.0).asin().to_degrees(), lift)
    }
    /// Close cap under the locks; its lower edge is the hairline.
    fn rim(&self) -> impl Fn(Vec3) -> f32 + Sync + '_ { let edge = cap(&self.head, Line([0.083, 0.064, -0.004, -0.008, -0.060]), 0.0085, |_| 0.0); move |p: Vec3| { let q = Head::local(p); edge(p + Vec3::Y * (-Self::temple(p) + 0.0030 * noise3(vec3(q.x * 60.0, 0.0, q.z * 40.0), 8) * smoothstep(-0.02, 0.03, q.z))) } }
    fn locks(&self) -> Vec<Sweep> { LOCKS.iter().map(|(az, w)| { let e = Self::brink(*az) + 7.0; let q: Vec<Vec3> = [(0.0f32, -0.0035f32), (0.12, 0.0045), (0.32, 0.0105), (0.56, 0.0125), (0.80, 0.0125), (1.0, 0.0115)].iter().map(|(t, l)| self.comb(*az, e, *t, *l)).collect(); Sweep::new(&q, *w, &[0.55, 1.0, 1.10, 0.95, 0.70, 0.45], 0.0060) }).collect() }
    fn combed_f(base: &(impl Fn(Vec3) -> f32 + Sync), sw: &[Sweep], p: Vec3) -> f32 { let mut d = base(p); if d > 0.05 { return d } for s in sw { let e = s.sdf(p); if e < d + 0.002 { d = su(d, e, 0.0026) } } d }

    // ---------- for the texture baker: the same surfaces as fields, in the pose of the finished mesh
    /// Hair on the skull, without the tail and the loose strands.
    pub fn hair_f(&self) -> impl Fn(Vec3) -> f32 + Sync + '_ { let base = self.rim(); let sw = self.locks(); move |p: Vec3| Self::combed_f(&base, &sw, nod(p, -1.0)) }
    /// Lie of the hair at a point of the finished mesh: direction from root to tip, place along the strand (0 root, 0.5 at the cord, 1 tip of the tail), metres across it, number of the strand.
    pub fn hair_flow(&self) -> impl Fn(Vec3) -> (Vec3, f32, f32, u32) + Sync + '_ {
        let (tie, out) = self.tie(); let hc = Head::world(vec3(0.0, 0.020, 0.0)); let (rx, ry) = { let x = Vec3::Y.cross(out).normalize_or(Vec3::Z); (x, out.cross(x)) };
        let mut set: Vec<(Vec<Vec3>, f32)> = LOCKS.iter().map(|(az, w)| { let e = Self::brink(*az); ((0..12).map(|i| self.comb(*az, e, i as f32 / 11.0, 0.010)).collect(), *w) }).collect();
        set.extend(TAIL.iter().map(|(x, y, b, w)| { let o = rx * *x + ry * *y; let mut q = vec![tie + o * 0.8 - out * 0.016, tie + o + out * 0.014]; q.extend(b.iter().map(|(x, y, z)| vec3(*x, *y, *z))); (curve(&q, 14), *w) }));
        move |p: Vec3| { let p = nod(p, -1.0); let mut best = (f32::MAX, out, 0.0f32, 0.0f32, 0u32);
            for (k, (q, w)) in set.iter().enumerate() { let n = (q.len() - 1) as f32; for i in 0..q.len() - 1 { let e = q[i + 1] - q[i]; let t = ((p - q[i]).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0); let c = p - q[i] - e * t; let d = c.length() / w; if d >= best.0 { continue }
                let u = e.normalize_or(out); let near = if t > 0.5 { q[(i + 2).min(q.len() - 1)] - q[i + 1] } else { q[i] - q[i.saturating_sub(1)] }; let dir = u.lerp(near.normalize_or(u), (t - 0.5).abs()).normalize_or(out); let side = dir.cross((p - hc).normalize_or(Vec3::Y)).normalize_or(Vec3::Y); let along = (i as f32 + t) / n; best = (d, dir, if k < LOCKS.len() { 0.5 * along } else { 0.5 + 0.5 * along }, c.dot(side), k as u32) } }
            (Quat::from_rotation_x(NOD) * best.1, best.2, best.3, best.4) }
    }
    /// Skin of head and neck.
    pub fn skin_f(&self, p: Vec3) -> f32 { let mut q = p; for _ in 0..3 { q = nod(p, -held(&attr(q, Mask::Neck))) } let (o, h) = self.cords(q); self.head.sdf(q) + h * (0.5 * o) / (1.0 - 0.5 * o) }
    /// Hair: combed back from the hairline in flat locks that all gather under one coral cord, then streaming left as a tail. The white streak is a run of the same strands, from the left temple through the cord to the tips.
    fn hair(&self, k: &mut Kit) {
        let h = &self.head; let mut r = Rng::new(1907); let hc = Head::world(vec3(0.0, 0.020, 0.0)); let (tie, out) = self.tie();
        let set = LOCKS;
        let base = self.rim(); let sw = self.locks(); let near = |a: usize, b: usize, p: Vec3| sw[a..b].iter().map(|s| s.sdf(p)).fold(1.0f32, f32::min); let f = |p: Vec3| Self::combed_f(&base, &sw, p);
        let (lo, hi) = head_box(); let m = reduce(&nets(lo, hi, 0.0044, 0.0024, &f), 900, &|_| 0.28);
        let m = paint_zones(m, Mat::Hair, JET, &[zone(Mat::Hair, mul_rgb(ASH, 0.72), |p: Vec3| near(0, 1, p) - near(1, 20, p).min(base(p)) + 0.0010)]);
        let shade = |c: Rgb, lift: f32, p: Vec3, up: f32| { let c = mul_rgb(c, lift * (1.0 + 0.14 * noise3(vec3(p.x * 12.0, p.y * 100.0, p.z * 70.0), 9))); if c[0] < 0x70 { mix_rgb(c, rgb(0x5A575E), 0.50 * smoothstep(0.30, 0.95, up)) } else { c } };
        let m = m.map(|v| { let (p, n) = (v.p(), v.n()); let x = n.any_orthonormal_vector(); let y = n.cross(x); let e = 0.0055; let lap = (f(p + x * e) + f(p - x * e) + f(p + y * e) + f(p - y * e)) * 0.25 / e; let c = shade([v.col[0], v.col[1], v.col[2]], 1.0 + ((lap - 0.06) * 1.6).clamp(-0.45, 0.30), p, n.y); v.col[..3].copy_from_slice(&c); });
        // Anchor the tail at the cord. Distance from the skull centre
        // used to leave a rigid upper section on the shorter locks.
        let loose = |p: Vec3| {
            let d = p.distance(tie);
            sway(0.30 * smoothstep(0.022, 0.078, d) + 0.70 * smoothstep(0.060, 0.205, d))
        };
        wear(k, m, 2.6, 3);
        let lay = |q: &[Vec3], n: usize, w: &[f32], flat: f32, roll: f32, segs: u32, c: Rgb, lift: f32, m: &mut MeshData| { let o = lock(&curve(q, n), w, flat, |p| { let e = p - hc; e.normalize_or(Vec3::Z).lerp(vec3(-0.15, roll, 1.0).normalize(), smoothstep(0.11, 0.18, e.length())).normalize_or(Vec3::Z) }, segs); m.append(&set_paint(o, Mat::Hair, c).map(|v| { v.uv = [v.uv[0] / 0.3, v.uv[1] / 0.3]; let (p, n) = (v.p(), v.n()); let c = shade(c, lift * lerp(0.90, 1.12, smoothstep(-0.3, 0.8, n.y)), p, n.y); v.col[..3].copy_from_slice(&c) })); };
        // the tail: six broad flat locks and the white strands, all starting under the cord; one curve that dips and swings up at the end. The first two numbers place a lock inside the cord
        let (rx, ry) = { let x = Vec3::Y.cross(out).normalize_or(Vec3::Z); (x, out.cross(x)) }; let mut m = MeshData::new(); let mut over = vec![];
        let tail = TAIL;
        for (n, (x, y, b, w)) in tail.iter().enumerate() { let white = n == 0; let c = if white { ASH } else { JET }; let roll = r.range(-0.25, 0.30); let lift = if white { 0.95 } else { r.range(0.92, 1.18) }; let w = *w; let o = rx * *x + ry * *y;
            let mut q = vec![tie + o * 0.8 - out * 0.016, tie + o + out * 0.014]; q.extend(b.iter().map(|(x, y, z)| vec3(*x, *y, *z))); let w0 = if white { 0.0060 } else { 0.0110 };
            lay(&q, 11, &[w0 * 0.85, w0, w * 0.72, w * 1.02, w * 1.10, w * 1.04, w * 0.86, w * 0.55, w * 0.07], 0.26, roll, 4, c, lift, &mut m);
            let sides: &[(f32, f32)] = if white { &[(0.95, 1.0), (-1.00, 1.0), (-2.1, 1.0), (1.8, 0.2)] } else { &[(0.46, 1.0), (-0.30, -1.0)] };
            for (side, z) in sides { let d = r.range(-0.012, 0.012); let g: Vec<Vec3> = q[1..].iter().enumerate().map(|(k, p)| { let t = k as f32 / 4.0; let g = smoothstep(0.0, 0.45, t); *p + vec3(-0.012 * t * t, side * w * (0.9 + 0.35 * t) * g + d * t * t, z * g * (0.0045 + 0.22 * w * bump(t - 0.5, 0.5))) }).collect(); over.push((g, w * if white { r.range(0.40, 0.75) } else { r.range(0.24, 0.44) }, roll, c, lift * r.range(0.86, 1.14))) } }
        for (y, e) in [(1.703f32, -0.008f32), (1.685, -0.006), (1.636, -0.006)] { let a = vec3(-0.190, y, 0.110); lay(&[a, a + vec3(-0.10, -0.022, 0.012), a + vec3(-0.165, e - 0.020, 0.010), a + vec3(-0.190, e, 0.0)], 7, &[0.0026, 0.0036, 0.0026, 0.0005], 0.6, 0.0, 3, JET, 1.2, &mut m) }
        k.custom(std::mem::take(&mut m), false, loose, 1.6, 3);
        for (g, w, roll, c, lift) in &over { lay(g, 6, &[w * 0.30, w * 0.90, *w, w * 0.92, w * 0.62, w * 0.06], 0.30, *roll, 3, *c, *lift, &mut m) } k.custom(std::mem::take(&mut m), false, loose, 0.7, 1);
        // the coral cord: three turns round the root of the tail, and its short end
        let g = 0.0042f32; let mut pr = vec![vec2(0.0165, -3.0 * g)]; for i in 0..3 { let y = (i as f32 - 1.0) * 2.0 * g; pr.extend([vec2(0.0205, y - g * 0.75), vec2(0.0222, y), vec2(0.0205, y + g * 0.75)]) } pr.push(vec2(0.0165, 3.0 * g)); let mut c = lathe(&pr, 11).rot(Quat::from_rotation_arc(Vec3::Y, out)).at(tie + out * 0.004);
        let e = tie + out * 0.006 - ry * 0.021; c.append(&cord(&curve(&[e, e + vec3(-0.018, -0.016, 0.006), e + vec3(-0.046, -0.022, 0.012), e + vec3(-0.072, -0.012, 0.014)], 6), 0.0030, 4)); k.bone(dye(c, Mat::Fabric, CORAL), J::Head, 1.2, 2);
        // narrow strands combed over the locks from the hairline to the cord; the points of the front ones are the hairline
        let on = |p: Vec3, l: f32| { let g = |p: Vec3| f(p).min(h.skull(p)); let mut p = p; for _ in 0..6 { let n = grad(&g, p, 0.0015); p -= n.normalize_or(Vec3::Y) * (g(p) - l).clamp(-0.008, 0.008) } p };
        for i in 0..33 { let az = -82.0 + i as f32 * 164.0 / 32.0 + r.range(-1.2, 1.2); let w = r.range(0.0022, 0.0040); let far = r.range(0.30, 0.52); let e = Self::brink(az) + r.range(-1.6, 1.2); let white = (az + 60.0).abs() < 6.0; let q: Vec<Vec3> = [(0.0f32, 0.0001f32), (0.18, 0.0008), (0.5, 0.0012), (1.0, -0.0012)].iter().map(|(t, l)| on(self.comb(az, e, t * far, 0.004), *l)).collect(); lay(&q, 4, &[w * 0.10, w * 0.8, w, w * 0.8, w * 0.15], 0.30, 0.0, 3, if white { ASH } else { JET }, r.range(0.88, 1.14), &mut m) }
        for (i, (az, w)) in set.iter().enumerate() { let e = Self::brink(*az) + 7.0; let a = az + r.range(-5.0, 5.0); let q: Vec<Vec3> = [(0.16f32, -0.0010f32), (0.34, 0.0010), (0.56, 0.0014), (0.78, 0.0010), (0.97, -0.0004)].iter().map(|(t, l)| on(self.comb(a, e, *t, 0.014), *l)).collect(); let w = w * r.range(0.22, 0.40); if i != 0 { lay(&q, 5, &[w * 0.05, w * 0.8, w, w * 0.8, w * 0.4], 0.30, 0.0, 3, JET, r.range(0.88, 1.16), &mut m) } }
        for a in [-76.0f32, -70.0, -47.0, -39.0, -27.0, -15.0, -4.0, 9.0, 21.0, 33.0, 44.0, 53.0, 61.0, 70.0] { let a = a + r.range(-2.0, 2.0); let e = Self::brink(a) - r.range(1.5, 6.5); let w = r.range(0.0015, 0.0019); let far = r.range(0.10, 0.18); let q: Vec<Vec3> = [(0.0f32, 0.0001f32), (0.45, 0.0005), (1.0, 0.0006)].iter().map(|(t, l)| on(self.comb(a, e, t * far, 0.002), *l)).collect(); lay(&q, 3, &[w * 0.10, w * 0.7, w], 0.30, 0.0, 3, mul_rgb(JET, 1.35), r.range(0.95, 1.20), &mut m) }
        for (a, w, c) in [(-67.0f32, 0.0024f32, ASH), (-64.0, 0.0036, ASH), (-61.0, 0.0024, ASH), (-58.0, 0.0038, ASH), (-55.0, 0.0028, ASH), (-52.0, 0.0022, ASH), (-62.5, 0.0016, JET), (-56.4, 0.0018, JET)] { let e = Self::brink(a) + r.range(-1.0, 2.0); let q: Vec<Vec3> = [(0.0f32, 0.0002f32), (0.16, 0.0012), (0.40, 0.0018), (0.70, 0.0018), (0.99, 0.0006)].iter().map(|(t, l)| on(self.comb(a, e, *t, 0.014), *l)).collect(); lay(&q, 9, &[w * 0.15, w * 0.9, w, w, w * 0.8, w * 0.7], 0.45, 0.0, 3, c, r.range(0.84, 1.06), &mut m) }
        k.bone(m, J::Head, 0.4, 0);
    }

    // ---------- assembly
    pub fn kit(&self) -> Kit { let mut k = self.base(); self.flags(&mut k); k }
    /// The kit and the name of each of its parts, for the texture baker. Parts of one name share one look.
    pub fn named(&self) -> (Kit, Vec<&'static str>) { let mut n = vec![]; let mut k = self.build(&mut n); self.flags(&mut k); n.resize(k.parts.len(), "flags"); (k, n) }
    /// Everything but the ribbons.
    fn base(&self) -> Kit { self.build(&mut vec![]) }
    fn build(&self, names: &mut Vec<&'static str>) -> Kit {
        let mut tag = |k: &Kit, n: &[&'static str]| { let at = names.len(); while names.len() < k.parts.len() { names.push(n[(names.len() - at).min(n.len() - 1)]) } };
        let mut k = Kit::default(); let hd = &self.head; let rub = rgb(0xA9B9DA); let jf = |p: Vec3| self.jacket(p); let tf = |p: Vec3| self.trousers(p);
        let (rim, sw) = (self.rim(), self.locks()); let scalp = cull_inside(hd.mesh(1.46, 2260), &|p: Vec3| Self::combed_f(&rim, &sw, p), 0.008); // the skull deep under her hair is never seen
        k.cloth(self.throat(self.weather(scalp)), Mask::Neck, 2.2, 3); tag(&k, &["head"]); hd.features(&mut k); tag(&k, &["eyes"]); self.hair(&mut k); tag(&k, &["hair", "locks", "locks", "cord", "strands"]);
        // ---- jacket
        let m = nets(vec3(-0.56, 0.93, -0.22), vec3(0.56, 1.56, 0.22), 0.0076, 0.0042, &jf); let m = cull_inside(m, &|p: Vec3| self.guard(p).max(arm_co(ax(p)).x - 1.0) , 0.012); let m = reduce(&m, 2260, &|p: Vec3| { let c = arm_co(ax(p)); 0.20 + 0.60 * bump(c.x - 0.150, 0.100) * smoothstep(-0.02, 0.03, p.z) + 0.95 * bump(c.x - ELBOW, 0.080) * (c.x > 0.12) as i32 as f32 + 0.22 * smoothstep(0.02, 0.06, p.z) * bump(p.y - 1.32, 0.10) * bump(ax(p).x - 0.16, 0.06) });
        let m = paint_zones(m, Mat::Fabric, SLATE, &[zone(Mat::Fabric, mul_rgb(SLATE, 0.86), Self::yoke), zone(Mat::Leather, HIDE, Self::chest)]); k.cloth(worn(m, &jf, 5, 0.15, rub), Mask::Body, 1.1, 3); tag(&k, &["jacket"]);
        let dk = mul_rgb(SLATE, 0.90); let back = |f: &dyn Fn(f32) -> (f32, f32), n: usize, z: f32| -> Vec<Vec3> { (0..n).map(|i| { let (x, y) = f(i as f32 / (n - 1) as f32); over(&jf, x, y, z, 0.0) }).collect() };
        welt(&mut k, &jf, &back(&|t| { let x = lerp(-0.165, 0.165, t); (x, 1.319 + 0.22 * x.abs()) }, 20, 1.0), 0.010, 0.0022, false, Mat::Fabric, dk, Mask::Body);
        for s in [1.0f32, -1.0] { welt(&mut k, &jf, &back(&|t| (s * lerp(0.108, 0.078, smoothstep(0.0, 1.0, t)), lerp(1.346, 1.030, t)), 13, 1.0), 0.010, 0.0022, false, Mat::Fabric, dk, Mask::Body); welt(&mut k, &jf, &back(&|t| (s * lerp(0.128, 0.112, t), lerp(1.408, 1.030, t)), 13, -1.0), 0.010, 0.0022, false, Mat::Fabric, dk, Mask::Body); }
        // the seam that sets in the sleeve is in the paint: a raised one breaks up where the shoulder bends
         welt(&mut k, &jf, &back(&|t| { let x = lerp(-0.150, 0.150, t); (x, 1.392 + 0.10 * x.abs()) }, 18, -1.0), 0.010, 0.0022, false, Mat::Fabric, dk, Mask::Body);
        { let mut p = vec![]; for i in 0..44 { let a = i as f32 / 44.0 * TAU; let c = vec3(0.008, 1.232, -0.25); let o = vec3(a.sin(), a.cos(), 0.0); let (mut lo, mut hi) = (0.0f32, 0.30f32); for _ in 0..18 { let m = (lo + hi) * 0.5; if Self::chest(vec3(c.x + o.x * m, c.y + o.y * m, -0.1)) < 0.0 { lo = m } else { hi = m } } let q = c + o * lo; p.push(over(&jf, q.x, q.y, -1.0, 0.0)) } welt(&mut k, &jf, &p, 0.0095, 0.0046, true, Mat::Leather, BONE, Mask::Body); }
        welt(&mut k, &jf, &back(&|t| (0.052 + 0.014 * t, lerp(1.385, 1.085, t)), 12, -1.0), 0.0085, 0.0028, false, Mat::Leather, mul_rgb(HIDE, 0.70), Mask::Body); for i in 0..4 { stick(&mut k, &jf, stud(0.0092), vec3(0.076 + 0.003 * i as f32, 1.350 - 0.078 * i as f32, -0.2), Vec3::NEG_Z, Vec3::Y, Mask::Body, 0) }
        tag(&k, &["piping"]); self.collar(&mut k); tag(&k, &["collar"]);
        // ---- sleeves end in guards and gloves
        let gf = |p: Vec3| self.guard(p); let a = arm_pt(0.33, 0.0, 0.0); let b = arm_pt(0.53, 0.0, 0.0); let m = reduce(&nets(vec3(a.x - 0.07, b.y - 0.07, -0.085), vec3(b.x + 0.07, a.y + 0.07, 0.085), 0.0046, 0.0026, &gf), 330, &|_| 0.25);
        let m = paint_zones(m, Mat::Leather, mul_rgb(INK, 1.02), &[zone(Mat::Leather, HIDE, |p: Vec3| { let c = arm_co(ax(p)); 0.115 - (c.x - 0.430).abs() - 0.042 })]); let fore = |p: Vec3| { let mut w = [0.0; JN]; w[if p.x >= 0.0 { J::ForeArmR } else { J::ForeArmL } as usize] = 1.0; w }; k.custom(both(worn(m, &gf, 8, 0.18, rgb(0x8C9ABF))), true, fore, 1.0, 3); tag(&k, &["guards"]);
        for x in [1.0f32, -1.0] { let ad = vec3(AD.x * x, AD.y, 0.0); for s in [0.392f32, 0.470] { let c = arm_pt(s, 0.0, 0.0); let g = girdle(&gf, vec3(c.x * x, c.y, c.z), ad, 0.09, 14); k.custom(dye(strap(&gf, &g, &Strap { width: 0.017, thick: 0.0042, lift: 0.0, closed: true, taut: 0.6 }), Mat::Leather, mul_rgb(HIDE, 0.72)), false, fore, 0.6, 1); if s > 0.45 { continue } let h = |p: Vec3| self.guard(p) - 0.003; stick(&mut k, &h, buckle(0.016, STEEL).rz(PI * 0.5), vec3(c.x * x, c.y, c.z) + vec3(AP.x * x, AP.y, 0.0) * 0.03 + Vec3::Z * 0.05, vec3(AP.x * x, AP.y, 0.9), ad, Mask::Hand, 0); } }
        tag(&k, &["straps"]); gloves(&mut k, self.fr.b.hand, Mat::Leather, HIDE, Some(mul_rgb(HIDE, 1.35)), 0.030, mul_rgb(HIDE, 0.75), 510); tag(&k, &["gloves"]);
        // ---- legs
        let bf = |p: Vec3| self.boots(p); let m = nets(vec3(-0.24, 0.35, -0.20), vec3(0.24, 1.02, 0.22), 0.0080, 0.0042, &tf); let m = cull_inside(cull_inside(m, &jf, 0.010), &bf, 0.007); let m = reduce(&m, 880, &|_| 0.22);
        let tc = rgb(0x7A7F8A); let m = paint_zones(m, Mat::Fabric, tc, &[zone(Mat::Leather, mul_rgb(tc, 0.74), Self::knee)]); let m = worn(m, &tf, 4, 0.18, rgb(0x93A2C8)).map(|v| { let p = v.p(); let a = p.x.atan2(-(p.z - 0.010)).to_degrees(); v.pos = (p - v.n() * 0.011 * smoothstep(30.0, 46.0, a) * smoothstep(182.0, 165.0, a) * smoothstep(0.76, 0.86, p.y)).into() }); k.custom(m, true, |p| { let w = weigh(p, Mask::Body); Self::front(p, w, w) }, 1.0, 3); tag(&k, &["trousers"]);
        let m = reduce(&nets(vec3(0.02, 0.0, -0.250), vec3(0.23, 0.49, 0.14), 0.0056, 0.0030, &bf), 440, &|_| 0.24); let dark = mul_rgb(BOOT, 0.72);
        let m = paint_zones(m, Mat::Leather, BOOT, &[zone(Mat::Leather, dark, |p: Vec3| (p.z + 0.118).max(p.y - 0.12)), zone(Mat::Leather, dark, |p: Vec3| (0.034 - p.z).max(p.y - 0.105)), zone(Mat::Leather, mul_rgb(BOOT, 1.22), |p: Vec3| 0.402 + 0.030 * smoothstep(0.03, -0.06, p.z) - p.y)]); k.cloth(both(worn(m, &bf, 3, 0.2, rgb(0xA08A74))), Mask::Boot, 1.0, 3); tag(&k, &["boots"]);
        let m = reduce(&nets(vec3(0.030, -0.008, -0.250), vec3(0.215, 0.066, 0.130), 0.0044, 0.0022, &|p| self.boot.sole_f(p)), 145, &|_| 0.12); k.cloth(both(set_paint(m, Mat::Rubber, rgb(0x2B2A33))), Mask::Boot, 0.8, 3); tag(&k, &["soles"]);
        for x in [1.0f32, -1.0] { for (y, t) in [(0.330f32, 0.10f32), (0.205, 0.14)] { let c = vec3(leg_x(y) * x, y, 0.010); let r = girdle(&bf, c, vec3(0.0, 1.0, t), 0.13, 11); let on = |p: Vec3| self.boots(p) - 0.0045; // worn steel over a wider leather strap
            k.gear(dye(strap(&bf, &r, &Strap { width: 0.0290, thick: 0.0050, lift: 0.0, closed: true, taut: 0.8 }), Mat::Leather, mul_rgb(BOOT, 0.80)), Mask::Boot, 0.6, 0); let r2 = girdle(&on, c, vec3(0.0, 1.0, t), 0.13, 11); k.gear(dye(strap(&on, &r2, &Strap { width: 0.0180, thick: 0.0034, lift: 0.0, closed: true, taut: 0.8 }), Mat::MetalPainted, IRON).map(|v| { let q = v.p(); let c = mix_rgb(IRON, rgb(0x6A5444), smoothstep(0.05, 0.45, fbm3(q * 60.0, 2, 51)) * 0.6); v.col[..3].copy_from_slice(&c) }), Mask::Boot, 3.0, 1);
            let h = |p: Vec3| self.boots(p) - 0.0085; stick(&mut k, &h, frame(0.028, 0.033, mul_rgb(STEEL, 0.72)), c + vec3(0.10 * x, 0.0, -0.035), vec3(x, 0.0, -0.40), Vec3::Y, Mask::Boot, 0); } }
        tag(&k, &["boot_straps"]); self.coat(&mut k); tag(&k, &["coat_right", "coat_left", "straps"]); self.rigging(&mut k); tag(&k, &["straps", "rod", "rod", "sling", "straps", "mark", "mend"]);
        // chin a little down: turn everything the head carries about the top of the neck, by its own weight
        for p in &mut k.parts { for (v, s) in p.m.verts.iter_mut().zip(&p.m.skin) { let w = held(s); if w > 0.0 { let (p, n) = (v.p(), v.n()); v.pos = nod(p, w).into(); v.set_n(Quat::from_rotation_x(NOD * w) * n) } } } k
    }
    /// Stand collar: a low band all round that climbs to the ear on the windward side only.
    fn collar(&self, k: &mut Kit) {
        let hd = &self.head; let nk = |p: Vec3| hd.neck(p); let rise = |a: f32| { let s = (a + 0.28).sin().max(0.0); 0.038 + 0.120 * smoothstep(0.0, 0.95, s) }; const B: f32 = 0.90; // v above B is the bound edge, 12 mm wide
        let f = |u: f32, v: f32| { let a = lerp(-PI, PI, u) + 0.16; let top = rise(a); let h = if v <= B { (top - 0.012) * v / B } else { top - 0.012 * (1.0 - v) / (1.0 - B) }; let d = dir(a); let y = 1.484 + 0.024 * (0.5 - 0.5 * a.cos()) + h; let c = vec3(0.0, y, 0.014); let r = cast(&nk, c + d * 0.16, -d, 0.16, 0.0).map(|q| vec2(q.x, q.z - 0.014).length()).unwrap_or(0.055); let r = if y > 1.56 { r.min(0.060) } else { r }; let tall = smoothstep(0.07, 0.13, top);
            let fold = 0.0060 * bump(v - 0.50 - 0.16 * (a - 1.2), 0.13); let r = r.max(0.050) + 0.0125 + 0.0080 * (h / 0.17).powf(1.5) * tall + fold * tall; vec3(d.x * r, y, 0.014 + d.z * r) + 0.0015 * (a * 7.0).sin() * v * d };
        let us = steps(0.0, 1.0, 34); let m = banded(&us, &[0.0, 0.24, 0.46, 0.68, B, 1.0], Vec3::X, |_, v| if v > B - 0.01 { 0.0060 } else { 0.0075 }, |_, v, out| if v > B { if out { CORAL } else { mul_rgb(CORAL, 0.80) } } else if out { SLATE } else { mul_rgb(INK, 0.92) }, f); k.gear(weave(m, 23), Mask::Collar, 1.6, 3);
    }
    /// Dense coat panels for the baker: the same sheet with every fold round, and a second layer of narrow creases that start under the belt.
    pub fn coat_fine(&self, lee: bool) -> MeshData {
        let set: &[(f32, f32, f32, f32)] = if lee { &[(0.22, 0.05, 0.014, 0.0022), (0.47, -0.04, 0.017, 0.0026), (0.76, 0.05, 0.015, 0.0022)] } else { &[(0.235, 0.020, 0.011, 0.0022), (0.485, -0.025, 0.012, 0.0028), (0.655, 0.020, 0.011, 0.0028), (0.835, -0.015, 0.010, 0.0020)] };
        let crease = |u: f32, v: f32| set.iter().map(|(c, slip, w, h)| { let d = u - c - slip * v; let w = w * lerp(0.55, 1.5, v); h * (bump(d, w) - 0.4 * bump(d - 1.9 * w, w)) }).sum::<f32>() * smoothstep(0.02, 0.14, v) * lerp(1.0, 0.55, smoothstep(0.5, 1.0, v));
        let (us, vs) = (steps(0.0, 1.0, 240), steps(0.0, 1.0, 130)); banded(&us, &vs, dir(if lee { -1.76 } else { 1.86 }), |_, _| 0.0034, |_, _, _| SLATE, |u, v| self.panel(lee, u, v, crease(u, v)))
    }
    /// Top-stitching just inside the coral binding of a coat panel: along the hem and up the front edge.
    pub fn coat_seams(&self, lee: bool) -> Vec<Vec<Vec3>> { let (v, u) = if lee { (0.940, 0.046) } else { (0.954, 0.036) }; vec![steps(u, 1.0, 120).into_iter().map(|a| self.panel(lee, a, v, 0.0017)).collect(), steps(0.02, v, 60).into_iter().map(|b| self.panel(lee, u, b, 0.0017)).collect()] }
    /// A point of the finished mesh in the axes of the head, chin level: x to her right, y up from the eyes, z forward.
    pub fn face_at(p: Vec3) -> Vec3 { Head::local(nod(p, -1.0)) }
    /// Both edges of the shoulder sling, for its stitching.
    pub fn sling_seams(&self) -> Vec<Vec<Vec3>> { let jf = |p: Vec3| self.jacket(p); let q: Vec<(Vec3, Vec3)> = sling().iter().map(|p| project(&jf, *p, 0.006)).collect(); [-0.0125f32, 0.0125].iter().map(|s| (0..q.len()).map(|i| { let t = q[(i + 1).min(q.len() - 1)].0 - q[i.saturating_sub(1)].0; q[i].0 + t.cross(q[i].1).normalize_or(Vec3::X) * *s }).collect()).collect() }
    /// Columns and rows of a coat panel, and between which columns the dark mast strip lies. Columns stand on crests, flanks and valleys.
    fn coat_grid(&self, lee: bool) -> (Vec<f32>, Vec<f32>, (f32, f32)) {
        let e = if lee { 0.034 } else { 0.026 }; let mut us = vec![0.0, e]; let mut vs = ROWS.to_vec(); vs.extend([if lee { 0.958 } else { 0.969 }, 1.0]); if lee { us.extend(steps(e, 1.0, 16).into_iter().skip(1)); return (us, vs, (2.0, 2.0)) }
        let at = |d: f32| (d - 24.0) / 163.0; for (i, (c, w, _)) in PLEATS.iter().enumerate() { let set: &[f32] = match i { 2 | 3 => &[-1.35, -0.80, -0.30, 0.0, 0.30, 0.80, 1.35], 4 => &[-0.9, 0.0], _ => &[-1.15, -0.50, 0.0, 0.50, 1.15] }; us.extend(set.iter().map(|k| at(c + k * w))) } us.extend([at(82.0), at(110.0), at(139.0), at(177.0), 1.0]);
        let mast = (self.panel_u(0.098, 0.5), self.panel_u(0.046, 0.5)); us.retain(|u| (u - mast.0).abs() > 0.012 && (u - mast.1).abs() > 0.012); us.extend([mast.0, mast.1]); us.sort_by(f32::total_cmp); (us, vs, mast)
    }
    #[cfg(test)]
    fn faces(m: &MeshData) -> Vec<[Vec3; 3]> { m.idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| m.verts[t[k] as usize].p())).collect() }
    #[cfg(test)]
    /// Closest point of a triangle.
    fn on_face(t: &[Vec3; 3], p: Vec3) -> Vec3 {
        let seg = |a: Vec3, b: Vec3| { let d = b - a; a + d * ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0) }; let [a, b, c] = *t; let n = (b - a).cross(c - a); let l = n.length_squared();
        if l > 1e-16 { let q = p - n * ((p - a).dot(n) / l); if [(a, b), (b, c), (c, a)].iter().all(|(a, b)| (*b - *a).cross(q - *a).dot(n) >= 0.0) { return q } }
        [seg(a, b), seg(b, c), seg(c, a)].into_iter().fold(Vec3::splat(9.0), |o, q| if q.distance_squared(p) < o.distance_squared(p) { q } else { o })
    }
    #[cfg(test)]
    fn nearest(f: &[[Vec3; 3]], p: Vec3) -> Option<(Vec3, Vec3)> { let mut o: Option<(f32, Vec3, Vec3)> = None; for t in f { if t[0].distance_squared(p) > 0.0225 { continue } let q = Self::on_face(t, p); let d = q.distance_squared(p); if o.map_or(true, |b| d < b.0) { o = Some((d, q, (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y))) } } o.map(|(_, q, n)| (q, n)) }
    /// Belt and the two split panels with bound hems; lining inside is ink.
    fn coat(&self, k: &mut Kit) {
        let jf = |p: Vec3| self.jacket(p);
        for lee in [false, true] { let mid = dir(if lee { -1.76 } else { 1.86 }); let e = if lee { 0.034 } else { 0.026 }; let (us, vs, mast) = self.coat_grid(lee); let hem = vs[vs.len() - 2];
            let seat: Vec<(Vec3, [f32; JN])> = vs.iter().flat_map(|v| us.iter().map(move |u| (*u, *v))).map(|(u, v)| { let p = self.panel(lee, u, v, 0.0); (p, Self::panel_w(p)) }).collect(); // cloth and lining share the weights of the sheet between them, or a stride pulls the lining through the cloth
            let m = banded(&us, &vs, mid, |u, v| if v >= hem || u <= e { 0.0038 } else { 0.0030 }, |u, v, out| if v > hem || u < e { if out { CORAL } else { mul_rgb(CORAL, 0.80) } } else if out && u > mast.0 && u < mast.1 { HIDE } else if out { SLATE } else { mul_rgb(INK, 0.86) }, |u, v| self.panel(lee, u, v, 0.0)); k.custom(weave(m, 17).map(|v| { if v.col[0] < 0xA0 && v.col[..3] != HIDE { let q = v.p(); let v1 = saturate((BELT - q.y) / 0.405); let w1 = v1.powf(1.3); let deg = (q.x + if lee { 0.112 } else { 0.048 } * w1).atan2(-(q.z - 0.010)).to_degrees(); let deep = if lee { 0.0 } else { (1.0 - pleat(deg, v1) / (0.038 * ((v1 - 0.07) / 0.93).max(0.03).powf(0.60))).clamp(0.0, 1.0) * smoothstep(0.08, 0.32, v1) * smoothstep(28.0, 38.0, deg) }; let c = mul_rgb([v.col[0], v.col[1], v.col[2]], 1.04 - 0.10 * smoothstep(0.85, 0.62, q.y) - 0.36 * deep); v.col[..3].copy_from_slice(&c) } }), false, |p| { let (_, w) = seat.iter().fold((f32::MAX, [0.0; JN]), |b, (q, w)| { let d = q.distance_squared(p); if d < b.0 { (d, *w) } else { b } }); w }, 1.5, 3); }
        let wf = |p: Vec3| jf(p) - 0.0075; let g = girdle(&wf, vec3(0.0, BELT, 0.0), Vec3::Y, 0.30, 24); k.gear(dye(strap(&wf, &g, &Strap { width: 0.054, thick: 0.0050, lift: 0.0, closed: true, taut: 0.6 }), Mat::Leather, mul_rgb(HIDE, 0.86)), Mask::Torso, 1.2, 2);
        let h = |p: Vec3| wf(p) - 0.0120; stick(k, &h, frame(0.048, 0.066, STEEL), vec3(0.010, BELT, -0.13), Vec3::NEG_Z, Vec3::Y, Mask::Torso, 1);
        for a in [-52.0f32, 48.0, 96.0, -110.0] { let d = dir(a.to_radians()); let h = |p: Vec3| wf(p) - 0.0035; stick(k, &h, dye(bbox(vec3(0.016, 0.070, 0.0080), 0.0, 1).at(Vec3::Z * 0.004), Mat::Leather, mul_rgb(HIDE, 0.62)), vec3(0.0, BELT, 0.0) + d * 0.17, d, Vec3::Y, Mask::Torso, 0); }
    }
    /// Weights along a pennant: the hoist moves with what it is lashed to, the rest swings. The whole lower set shares one swing, so its pennants keep their order.
    fn flag_w(s: &Pennant, pin: &dyn Fn(f32) -> Vec3, p: Vec3) -> [f32; JN] {
        let k = smoothstep(0.0, 0.50, ((s.x - p.x) / s.len).clamp(0.0, 1.0)); let q = pin((p.y - s.y) / s.w + 0.5); let a = if s.low { Self::panel_w(q) } else { calm(weigh(q, Mask::Torso), 0.8) };
        let b = if s.low { let mut b = [0.0; JN]; b[J::Hips as usize] = 0.55; b[J::Back2 as usize] = 0.45; b } else { dangle(vec3(p.x, s.y, p.z), Mask::Torso, 1.0) }; std::array::from_fn(|j| lerp(a[j], b[j], k))
    }
    /// The ribbons as plain two-sided strips for the lower levels: reducing cloth this thin would push one side through the other.
    fn strips(&self, nu: usize, vs: &[f32], thick: f32, hoist: bool) -> MeshData {
        let mut o = MeshData::new(); let mut us = steps(0.0, 1.0, nu); if hoist { us = steps(0.048, 1.0, nu); us.insert(0, 0.0) } let faces = (us.len() - 1) * (vs.len() - 1) * 12;
        for (i, s) in PENNANTS.iter().enumerate() { let ps: Vec<Vec3> = (0..9).map(|j| self.pin(i, j as f32 / 8.0)).collect(); let pin = |v: f32| { let t = v.clamp(0.0, 1.0) * 8.0; let j = (t as usize).min(7); ps[j].lerp(ps[j + 1], t - j as f32) }; let col = if s.ink { INK } else { SLATE };
            let mut f = banded(&us, vs, Vec3::Z, |_, _| thick, |u, v, out| { let c = if hoist && u < 0.045 { BONE } else if vs.len() > 2 && !(BAND..=1.0 - BAND).contains(&v) { CORAL } else { col }; if out { c } else { mul_rgb(c, 0.80) } }, |u, v| Self::fly(s, &pin, &self.hull, u, v)); f.idx.truncate(faces);
            let mut f = weave(f.compact(), 31); f.skin = f.verts.iter().map(|v| pack(&Self::flag_w(s, &pin, v.p()))).collect(); o.append(&f); }
        o
    }
    /// The two coat panels for the far levels, laid the same way, clear of the shell round the legs. In the shell itself the back of so thin a sheet breaks through its front as dark gaps.
    fn skirts(&self, near: bool) -> MeshData {
        let mut o = MeshData::new(); for lee in [false, true] { let mast = self.coat_grid(lee).2; let us = match (near, lee) { (true, false) => vec![0.0, 0.24, 0.48, mast.0, mast.1, 1.0], (true, true) => steps(0.0, 1.0, 5), _ => vec![0.0, 0.35, 0.70, 1.0] }; let vs = if near { vec![0.0, 0.30, 0.94, 1.0] } else if lee { vec![0.0, 1.0] } else { vec![0.0, 0.5, 1.0] }; let faces = (us.len() - 1) * (vs.len() - 1) * 12;
            let mut f = banded(&us, &vs, dir(if lee { -1.76 } else { 1.86 }), |_, _| 0.006, |u, v, out| { let c = if near && v > 0.94 { mix_rgb(SLATE, CORAL, 0.75) } else if !lee && near && u > mast.0 && u < mast.1 { HIDE } else { SLATE }; if out { c } else { mul_rgb(c, 0.72) } }, |u, v| self.panel(lee, u, v, if near { 0.012 } else { 0.024 })); f.idx.truncate(faces);
            let mut f = weave(f.compact(), 17); f.skin = f.verts.iter().map(|v| pack(&Self::panel_w(v.p()))).collect(); o.append(&f); }
        o
    }
    /// Chest panel, guards and boots of a far shell. Its triangles have one colour each, so a border that runs across them comes out in teeth. The corner nearer to the border is moved onto it,
    /// at most 45 mm along its edge, and both sides are coloured anew: the border then runs along edges and costs no triangle.
    fn borders(mut m: MeshData) -> MeshData {
        type Side = (f32, Mat, Rgb, Mat, Rgb); // below zero = inside; material and colour inside, the same outside
        let chest = |p: Vec3| -> Option<Side> { (p.z < 0.0 && p.x.abs() < 0.20 && (0.98..1.46).contains(&p.y)).then(|| (Self::chest(p.with_y(p.y.max(1.10))).max(1.005 - p.y), Mat::Leather, HIDE, Mat::Fabric, SLATE)) }; // it runs on into the belt, which is lower than a triangle here
        let guard = |p: Vec3| -> Option<Side> { let c = arm_co(ax(p)); (p.x.abs() > 0.28 && (0.24..0.46).contains(&c.x)).then(|| (0.345 - c.x, Mat::Leather, HIDE, Mat::Fabric, SLATE)) };
        let boot = |p: Vec3| -> Option<Side> { (p.x.abs() < 0.24 && (0.24..0.66).contains(&p.y)).then(|| (p.y - 0.440 - 0.030 * smoothstep(0.03, -0.06, p.z), Mat::Leather, BOOT, Mat::Fabric, rgb(0x7A7F8A))) };
        let zones: [&dyn Fn(Vec3) -> Option<Side>; 3] = [&guard, &chest, &boot]; let key = |v: &Vertex| v.pos.map(f32::to_bits);
        for zone in zones {
            let d = |p: Vec3| zone(p).map(|s| s.0); let mut cross: Vec<(f32, Vec3, Vec3)> = vec![];
            for t in m.idx.chunks_exact(3) { for (a, b) in [(0, 1), (1, 2), (2, 0)] { let (a, b) = (m.verts[t[a] as usize].p(), m.verts[t[b] as usize].p()); if let (Some(x), Some(y)) = (d(a), d(b)) { if x * y < 0.0 { cross.push(if x.abs() < y.abs() { (x.abs(), a, b) } else { (y.abs(), b, a) }) } } } }
            cross.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.x.total_cmp(&b.1.x)).then(a.1.y.total_cmp(&b.1.y)).then(a.2.x.total_cmp(&b.2.x)));
            let mut to: std::collections::BTreeMap<[u32; 3], Vec3> = Default::default(); let bits = |p: Vec3| p.to_array().map(f32::to_bits);
            for (_, a, b) in cross { if to.contains_key(&bits(a)) || to.contains_key(&bits(b)) { continue } let inside = d(a).unwrap_or(0.0) < 0.0; let (mut lo, mut hi) = (0.0f32, 1.0f32); for _ in 0..14 { let t = (lo + hi) * 0.5; if (d(a.lerp(b, t)).unwrap_or(0.0) < 0.0) == inside { lo = t } else { hi = t } } let q = a.lerp(b, lo); if q.distance(a) < 0.045 { to.insert(bits(a), q); } }
            for v in &mut m.verts { if let Some(q) = to.get(&key(v)) { v.pos = (*q).into() } }
        }
        let mut o = MeshData::new(); let mut seen: std::collections::BTreeMap<(u32, u8, [u8; 4]), u32> = Default::default();
        for t in m.idx.chunks_exact(3) { let c = t.iter().map(|i| m.verts[*i as usize].p()).sum::<Vec3>() / 3.0; let side = zones.iter().find_map(|z| z(c)).filter(|s| s.0.abs() < 0.12);
            for i in t { let mut v = m.verts[*i as usize]; if let Some((d, a, ca, b, cb)) = side { let (mat, col, other) = if d < 0.0 { (a, ca, b) } else { (b, cb, a) }; if v.mat == other as u8 { v.mat = mat as u8; v.col[..3].copy_from_slice(&col) } }
                let id = *seen.entry((*i, v.mat, v.col)).or_insert_with(|| { o.verts.push(v); o.skin.push(m.skin[*i as usize]); o.verts.len() as u32 - 1 }); o.idx.push(id) } }
        o
    }
    /// All four levels. The two far ones wrap the body in a shell and carry the coat panels, the pennants and the rod as plain hand-laid strips: a shell cannot hold cloth this thin.
    pub fn lods(&self) -> Vec<MeshData> {
        let mut names = vec![]; let mut k = self.build(&mut names); let n = k.parts.len();
        let copy = |far: bool| { let mut o = Kit::default(); for (p, _) in k.parts.iter().zip(&names).filter(|(p, n)| !far || !(p.last < 2 || ["rod", "coat_right", "coat_left"].contains(*n))) { o.parts.push(p.clone()) } o }; let (near, far) = (copy(false), copy(true)); debug_assert_eq!(near.parts.len(), n); self.flags(&mut k);
        let mut o = k.finish(&[]); o.truncate(1); let mut mid = near.finish(&[3920]).pop().unwrap_or_default(); mid.append(&self.strips(11, &[0.0, BAND, 1.0 - BAND, 1.0], 0.0045, true)); o.push(mid); let body = far.finish(&[]); let w = crate::body::shell::wrap(&body[0], 0.0165);
        for (body, nu, vs) in [(670usize, 5usize, vec![0.0f32, BAND, 1.0 - BAND, 1.0]), (234, 2, vec![0.0, 1.0])] { let mut m = Self::borders(crate::body::shell::shell_lod(&w, body)); { let c = mix_rgb(SLATE, CORAL, if vs.len() < 3 { 0.0 } else { 0.30 }); m = m.map(|v| if v.col[0] as i32 - v.col[1] as i32 > 60 { v.col[..3].copy_from_slice(&c) }) } // one trim vertex would smear over a whole panel here
            m.append(&self.skirts(vs.len() > 2)); m.append(&self.strips(nu, &vs, 0.006, false).map(|v| v.pos[2] += 0.016)); // clear of the shell, which stands 16 mm outside the body: ribbons that dip into it flicker as dark gaps
            let sg = if vs.len() > 2 { 4 } else { 3 }; let up = ROD[1] + vec3(-0.016, 0.185, 0.002); let mut r = dye(tube(&[ROD[0], ROD[1]], &[0.011], sg), Mat::MetalBare, STEEL); r.append(&dye(tube(&[ROD[1], ROD[1] + vec3(-0.009, 0.09, 0.004), up], &[0.013, 0.013, 0.003], sg), Mat::Emissive, CORAL).emissive(24)); r.skin = vec![attr(vec3(0.05, 1.300, 0.12), Mask::Torso); r.verts.len()]; m.append(&r); o.push(m); }
        o
    }
    /// The ribbons: slate and ink by turns, a flat coral band sewn along each long edge, bone canvas at the hoist, torn ends that fray. The first one was ripped once and is darned with bone thread.
    fn flags(&self, k: &mut Kit) {
        let mut r = Rng::new(4211);
        for (i, s) in PENNANTS.iter().enumerate() {
            let ps: Vec<Vec3> = (0..9).map(|j| self.pin(i, j as f32 / 8.0)).collect(); let pin = |v: f32| { let t = v.clamp(0.0, 1.0) * 8.0; let j = (t as usize).min(7); ps[j].lerp(ps[j + 1], t - j as f32) }; let f = |u: f32, v: f32| Self::fly(s, &pin, &self.hull, u, v); let w = |p: Vec3| Self::flag_w(s, &pin, p);
            let nrm = |u: f32, v: f32| { let n = (f(u + 0.01, v) - f(u - 0.01, v)).cross(f(u, v + 0.02) - f(u, v - 0.02)).normalize_or(Vec3::Z); if n.z < 0.0 { -n } else { n } };
            let col = if s.ink { INK } else { SLATE }; let hoist = 0.026 / s.len; let mut us = vec![0.0, hoist]; us.extend(steps(hoist, 1.0, if s.len > 0.45 { 16 } else if s.len > 0.15 { 10 } else { 6 }).into_iter().skip(1));
            let mut m = banded(&us, &[0.0, BAND, 0.50, 1.0 - BAND, 1.0], Vec3::Z, |u, v| if u < hoist * 1.1 { 0.0050 } else if v < BAND + 0.01 || v > 0.99 - BAND { 0.0032 } else { 0.0024 }, |u, v, out| { let c = if u < hoist { BONE } else if v < BAND || v > 1.0 - BAND { CORAL } else { mix_rgb(col, BONE, 0.22 * smoothstep(0.86, 1.0, u)) }; if out { c } else { mul_rgb(c, 0.78) } }, f);
            let lone = |q: &[Vec3], w: f32, c: Rgb, o: &mut MeshData| { let a = o.verts.len() as u32; let n = q.len() as u32; for (j, p) in q.iter().enumerate() { let t = (q[(j + 1).min(q.len() - 1)] - q[j.saturating_sub(1)]).normalize_or(Vec3::NEG_X); let y = (Vec3::Y - t * t.y).normalize_or(Vec3::Y); let e = y * w * (1.0 - 0.85 * j as f32 / (n - 1) as f32); for (sg, side) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] { let mut v = Vertex::new(*p + e * sg, t.cross(y) * side, vec2(j as f32 * 0.01, 0.0)); v.col = [c[0], c[1], c[2], 255]; o.verts.push(v) } }
                for j in 0..n - 1 { let b = a + j * 4; for (x, y, back) in [(0u32, 1u32, false), (2, 3, true)] { for t in [[b + x, b + y, b + x + 4], [b + y, b + y + 4, b + x + 4]] { let g = t.map(|i| o.verts[i as usize].p()); let nn = o.verts[t[0] as usize].n(); if (g[1] - g[0]).cross(g[2] - g[0]).dot(nn) < 0.0 { o.idx.extend([t[0], t[2], t[1]]) } else { o.idx.extend(t) } let _ = back; } } } }; // a loose thread, two flat sides
            for j in 0..7 { let v = lerp(0.06, 0.94, j as f32 / 6.0) + r.range(-0.05, 0.05); let a = f(0.985, v); let d = (a - f(0.90, v)).normalize_or(Vec3::NEG_X); let l = r.range(0.010, 0.026); let sag = vec3(0.0, r.range(-0.35, 0.25), r.range(-0.3, 0.3)); let c = if !(BAND..=1.0 - BAND).contains(&v) { mul_rgb(CORAL, 0.92) } else { mix_rgb(col, BONE, r.range(0.10, 0.40)) }; lone(&[a - d * 0.004, a + (d + sag * 0.3) * l * 0.55, a + (d + sag) * l], r.range(0.0012, 0.0026), c, &mut m) }
            k.custom(weave(m, 31 + i as u32), false, w, 1.3, 3);
            for v in [0.20f32, 0.80] { let q = f(0.012 / s.len, v) + Vec3::Z * 0.0026; let m = dye(lathe(&[vec2(0.0074, -0.001), vec2(0.0064, 0.0018), vec2(0.0, 0.0022)], 6).rx(PI * 0.5).at(q), Mat::GunMetal, STEEL); k.custom(m, false, w, 0.2, 0); }
            if i == 0 { let at = |t: f32, o: f32| { let (u, v) = (0.335 + 0.055 * t + 0.012 * (t * 14.0).sin() + o, 0.02 + 0.64 * t); f(u, v) + nrm(u, v) * 0.0030 }; let rip: Vec<Vec3> = (0..8).map(|j| at(j as f32 / 7.0, 0.0)).collect(); let mut m = dye(cord(&rip, 0.0016, 3), Mat::Fabric, mul_rgb(INK, 0.45));
                for j in 0..7 { let t = (j as f32 + 0.5) / 7.0; let e = 0.018 + 0.006 * (j as f32 * 2.1).sin(); m.append(&dye(cord(&[at(t - 0.02, -e), at(t, 0.0) + Vec3::Z * 0.0012, at(t + 0.02, e)], 0.0015, 3), Mat::Fabric, BONE)); } k.custom(m, false, w, 0.5, 1); }
        }
    }
    /// Hoist battens, conductor rod, carrying strap, mark and mend.
    fn rigging(&self, k: &mut Kit) {
        let jf = |p: Vec3| self.jacket(p); let chest = vec3(0.05, 1.300, 0.12);
        let p: Vec<Vec3> = (0..13).map(|i| { let y = lerp(1.498, 1.148, i as f32 / 12.0); over(&jf, 0.022 + (1.438 - y) * 0.19 + 0.012, y, 1.0, 0.0) }).collect(); k.gear(dye(strap(&jf, &p, &Strap { width: 0.040, thick: 0.0062, lift: 0.0, closed: false, taut: 0.6 }), Mat::Leather, mul_rgb(HIDE, 0.90)), Mask::Torso, 1.0, 2);
        // ---- rod
        let up = (ROD[1] - ROD[0]).normalize(); let qd = Quat::from_rotation_arc(Vec3::Y, up); let mut m = dye(tube(&[ROD[0], (ROD[0] + ROD[1]) * 0.5, ROD[1]], &[0.0098, 0.0098, 0.0085], 9), Mat::MetalBare, STEEL); let turn = |pr: &[Vec2], y: f32| lathe(pr, 6).rot(qd).at(rod(y));
        m.append(&dye(turn(&[vec2(0.0, -0.030), vec2(0.0060, -0.026), vec2(0.0135, -0.004), vec2(0.0145, 0.018), vec2(0.0100, 0.022)], 0.925), Mat::GunMetal, IRON));
        m.append(&dye(turn(&[vec2(0.0080, -0.0050), vec2(0.0165, -0.0040), vec2(0.0172, 0.0030), vec2(0.0090, 0.0050)], ROD[1].y - 0.0135), Mat::Plastic, BONE)); // cream ring: parts the coral from the cloth in the shade
        let (lo, hi, grip, n) = clamps(); for i in 0..n { m.append(&dye(turn(&[vec2(0.0100, -0.0150), vec2(0.0164, -0.0110), vec2(0.0170, 0.0100), vec2(0.0100, 0.0150)], grip + 0.0290 * i as f32), Mat::Leather, mul_rgb(HIDE, if i % 2 == 0 { 0.80 } else { 0.95 }))); }
        for i in 0..4 { let r = 0.0290 - 0.0036 * i as f32; m.append(&dye(turn(&[vec2(0.0080, -0.0072), vec2(r * 0.80, -0.0062), vec2(r, -0.0015), vec2(r * 0.90, 0.0030), vec2(0.0090, 0.0072)], ROD[1].y - 0.092 + 0.0205 * i as f32), Mat::Plastic, BONE)); }
        for y in [lo, hi] { let r = rod(y); let b = over(&jf, r.x, y, 1.0, -0.004); let c = (r + b) * 0.5; let l = (r.z - b.z).abs() + 0.020; m.append(&dye(bbox(vec3(0.030, 0.022, l), 0.003, 1).at(c), Mat::MetalPainted, mul_rgb(HIDE, 0.95))); m.append(&dye(turn(&[vec2(0.0098, -0.014), vec2(0.0175, -0.012), vec2(0.0175, 0.012), vec2(0.0098, 0.014)], y), Mat::MetalPainted, mul_rgb(HIDE, 1.15))); }
        // the tip: a lit glass core held in a coral cage
        let g = curve(&[ROD[1] - up * 0.004, ROD[1] + up * 0.045, ROD[1] + vec3(-0.012, 0.120, 0.004), ROD[1] + vec3(-0.016, 0.172, 0.002)], 8); m.append(&dye(tube(&g[..7], &[0.0070, 0.0078, 0.0080, 0.0080, 0.0076, 0.0068, 0.0050], 7), Mat::Emissive, rgb(0xFFC6A2)).emissive(70)); k.stiff(std::mem::take(&mut m), chest, Mask::Torso, 1.6, 3);
        for j in 0..3 { let q: Vec<Vec3> = g.iter().enumerate().map(|(i, p)| { let t = i as f32 / 7.0; let a = j as f32 / 3.0 * TAU + 0.5 + 0.9 * t; let e = 0.0112 * (1.0 - t * t * t * 0.95) + 0.0004; *p + vec3(a.cos(), 0.0, a.sin()) * e }).collect(); m.append(&dye(tube(&q, &[0.0036, 0.0040, 0.0040, 0.0038, 0.0036, 0.0034, 0.0032, 0.0024], 4), Mat::Plastic, CORAL)); }
        for (i, e) in [(0usize, 0.0145f32), (3, 0.0140)] { let u = (g[i + 1] - g[i]).normalize_or(Vec3::Y); m.append(&dye(lathe(&[vec2(0.0075, -0.008), vec2(e, -0.006), vec2(e, 0.005), vec2(0.0075, 0.008)], 9).rot(Quat::from_rotation_arc(Vec3::Y, u)).at(g[i]), Mat::Plastic, CORAL)); } m.append(&dye(tube(&[g[6], g[7], g[7] + (g[7] - g[6]) * 0.35], &[0.0066, 0.0058, 0.0012], 7), Mat::Plastic, CORAL)); k.stiff(m, chest, Mask::Torso, 6.0, 2);
        // ---- strap over the left shoulder that takes its weight
        let p = sling(); k.gear(dye(strap(&jf, &p, &Strap { width: 0.034, thick: 0.0055, lift: 0.0008, closed: false, taut: 0.7 }), Mat::Leather, mul_rgb(HIDE, 0.80)), Mask::Torso, 1.0, 2);
        let h = |p: Vec3| jf(p) - 0.006; stick(k, &h, buckle(0.032, STEEL).rz(0.95), vec3(-0.050, 1.345, -0.2), Vec3::NEG_Z, Vec3::Y, Mask::Torso, 1);
        { let (p, n) = touch(&jf, vec3(0.134, 1.378, 0.100), vec3(0.14, 0.12, 1.0)); k.stiff(mark(0.046, BONE).rot(facez(n, Vec3::Y)).at(p + n * 0.0025), p, Mask::Body, 0.1, 0) }
        // ---- mend: a square of newer cloth on the windward panel, darned with bone thread
        { let (u, v) = ((PLEATS[2].0 - 24.0) / 163.0, 0.58f32); let (us, vs, _) = self.coat_grid(false); let nw: Vec<[f32; JN]> = vs.iter().flat_map(|v| us.iter().map(move |u| (*u, *v))).map(|(u, v)| Self::panel_w(self.panel(false, u, v, 0.0))).collect(); let cell = |s: &[f32], x: f32| { let i = s.iter().rposition(|a| *a <= x).unwrap_or(0).min(s.len() - 2); (i, ((x - s[i]) / (s[i + 1] - s[i]).max(1e-6)).clamp(0.0, 1.0)) }; let mix = |u: f32, v: f32| -> [f32; JN] { let ((i, a), (j, b)) = (cell(&us, u), cell(&vs, v)); let n = us.len(); std::array::from_fn(|q| lerp(lerp(nw[j * n + i][q], nw[j * n + i + 1][q], a), lerp(nw[(j + 1) * n + i][q], nw[(j + 1) * n + i + 1][q], a), b)) }; let bed: Vec<(Vec3, f32, f32)> = (0..=36).flat_map(|i| (0..=24).map(move |j| (u - 0.066 + 0.132 * i as f32 / 36.0, v - 0.115 + 0.23 * j as f32 / 24.0))).map(|(u, v)| (self.panel(false, u, v, 0.0145), u, v)).collect(); let at = |a: f32, b: f32, l: f32| self.panel(false, u + a, v + b, l); let mut m = dye(sheet(8, 4, 0.0042, dir(1.7), |a, b| at((a - 0.5) * 0.104 + 0.010 * b, (b - 0.5) * 0.190, 0.0145)), Mat::Fabric, mix_rgb(SLATE, BONE, 0.30));
            let mut st = MeshData::new(); for i in 0..4 { let t = (i as f32 + 0.5) / 4.0; for (a, b, h) in [(t - 0.5, -0.5f32, false), (t - 0.5, 0.5, false), (-0.5, t - 0.5, true), (0.5, t - 0.5, true)] { let (dx, dy) = if h { (0.012, 0.0) } else { (0.0, 0.020) }; let c = |s: f32| at(a * 0.104 + 0.010 * (b + 0.5) + dx * s, b * 0.190 + dy * s, 0.0168); st.append(&cord(&[c(-1.0), c(1.0)], 0.0017, 3)); } } m.append(&dye(st, Mat::Fabric, BONE)); k.custom(m, false, |p| { let q = bed.iter().fold((f32::MAX, 0.0, 0.0), |b, (q, u, v)| { let d = q.distance_squared(p); if d < b.0 { (d, *u, *v) } else { b } }); mix(q.1, q.2) }, 0.5, 1); }
    }
}
/// The finished outfit.
pub fn fetch() -> Kit { Fetch::new().kit() }
/// Its four levels of detail, near to far; use this instead of `Kit::finish`.
pub fn lods() -> Vec<MeshData> { Fetch::new().lods() }

#[cfg(test)]
mod tests {
    use super::*;
    /// Budgets, reach and skin in one build. Arms are left out of the reach: the bind pose holds them away from the body.
    #[test]
    fn fetch_fits_her_limits() {
        let f = Fetch::new(); let l = f.lods(); let t: Vec<usize> = l.iter().map(|m| m.tris()).collect(); assert!(t.len() == 4 && (15000..=25000).contains(&t[0]) && t[1] <= 5000 && t[2] <= 1200 && t[3] <= 350, "{t:?}");
        for m in &l { assert_eq!(m.skin.len(), m.verts.len()); assert!(m.skin.iter().all(|s| s.weights.iter().map(|w| *w as u32).sum::<u32>() == 255)); assert!(m.verts.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite()))) }
        let (mut a, mut b) = (Vec3::splat(9.0), Vec3::splat(-9.0)); for (v, s) in l[0].verts.iter().zip(&l[0].skin) { let arm = s.joints.iter().zip(&s.weights).any(|(j, w)| *w > 20 && (*j >= J::UpArmL as u8 && *j <= J::ThumbL as u8 || *j >= J::UpArmR as u8 && *j <= J::ThumbR as u8 || *j == J::IndexR as u8 || *j == J::Index2R as u8)); if !arm { a = a.min(v.p()); b = b.max(v.p()) } }
        println!("triangles {t:?}, reach {a:.3} to {b:.3}"); assert!(a.x > -0.50 && b.x < 0.42 && b.y < 1.90 && b.z < 0.36, "{a} {b}");
        let h = l[0].verts.iter().filter(|v| v.mat == Mat::Hair as u8).map(|v| v.pos[0]).fold(0.0, f32::min); println!("hair left {h:.3}"); assert!(h > -0.50); reach_in_moves(&l[0]);
    }
    /// Three limits in eleven moves, each against Datum at the same moment: cloth and hair to her left at most 13 cm more than his, cloth, hair and trunk without arms and lower legs at most 0.50 m from the middle, and nothing of head or hair more than 4 cm above the bare skull.
    fn reach_in_moves(m: &MeshData) {
        use crate::Animator; let datum = crate::body::build(0).finish(&[]).swap_remove(0); let crown = crate::body::hair::scalp(&crate::body::hero::Datum::new().head, 0.0, 90.0, 0.0); let share = |s: &SkinAttr, f: &dyn Fn(u8) -> bool| s.joints.iter().zip(&s.weights).filter(|(j, _)| f(**j)).map(|(_, w)| *w as u32).sum::<u32>();
        let arm = |j: u8| j >= J::UpArmL as u8 && j <= J::ThumbL as u8 || j >= J::UpArmR as u8 && j <= J::ThumbR as u8 || j == J::IndexR as u8 || j == J::Index2R as u8; let limb = |j: u8| arm(j) || [J::ShinL, J::ShinR, J::FootL, J::FootR, J::ToeL, J::ToeR].iter().any(|k| *k as u8 == j); let head = |j: u8| j == J::Head as u8 || j == J::HairA as u8;
        let st = |x: f32, y: f32, z: f32, hold: Hold, ads: f32, crouch: bool, sprint: bool, air: bool| AnimInput { grounded: !air, vel_local: vec3(x, y, z), hold, ads, crouch, sprint, time_in_air: if air { 0.3 } else { 0.0 }, ..Default::default() }; let (r, k) = (Hold::Rifle, Hold::Pickaxe); let mut bad = vec![];
        for (name, mut inp, spin) in [("stand", st(0., 0., 0., r, 0., false, false, false), 0.0f32), ("aim", st(0., 0., 0., r, 1., false, false, false), 0.), ("pickaxe", st(0., 0., 0., k, 0., false, false, false), 0.), ("turning", st(0., 0., 0., r, 0., false, false, false), 3.), ("run", st(0., 0., 5.6, r, 0., false, false, false), 0.), ("sprint", st(0., 0., 7.8, k, 0., false, true, false), 0.), ("strafe", st(4., 0., 0., r, 0., false, false, false), 0.), ("jump", st(0., 3., 5.6, r, 0., false, false, true), 0.), ("crouch", st(0., 0., 0., r, 0., true, false, false), 0.), ("crouch aim", st(0., 0., 0., r, 1., true, false, false), 0.), ("crouch walk", st(0., 0., 3., r, 0., true, false, false), 0.)] {
            let mut an = Animator::new(); for _ in 0..90 { an.update(&inp, 1.0 / 60.0, 0, &|_, _| 0.0) } /* a turn is measured from its first moment, when cloth and hair lag most */ let mut w = [(-9.0f32, Vec3::ZERO); 3];
            for fr in 0..64 { inp.yaw += spin / 60.0; an.update(&inp, 1.0 / 60.0, 0, &|_, _| 0.0); if fr % 4 > 0 { continue } let at = |v: &Vertex, s: &SkinAttr| -> Vec3 { (0..4).map(|i| an.palette[s.joints[i] as usize].transform_point3(v.p()) * (s.weights[i] as f32 / 255.0)).sum() };
                let his = datum.verts.iter().zip(&datum.skin).map(|(v, s)| -at(v, s).x).fold(-9.0f32, f32::max); let top = an.palette[J::Head as usize].transform_point3(crown).y;
                for (v, s) in m.verts.iter().zip(&m.skin) { let p = at(v, s); let mut put = |i: usize, x: f32| if x > w[i].0 { w[i] = (x, v.p()) }; put(0, -p.x - his); if share(s, &limb) <= 20 { put(1, -p.x) } if share(s, &head) > 127 { put(2, p.y - top) } } }
            println!("moves {name:11} left of Datum {:+.3} from {:.2}, left {:.3} from {:.2}, over the skull {:+.3} from {:.2}", w[0].0, w[0].1, w[1].0, w[1].1, w[2].0, w[2].1); for (i, lim) in [0.130f32, 0.500, 0.040].into_iter().enumerate() { if w[i].0 > lim { bad.push(format!("{name}: {:.3} over {lim}", w[i].0)) } }
        } assert!(bad.is_empty(), "{bad:?}")
    }
    /// The fixed lines sit on the outfit and fit one garment of 255 nodes.
    #[test]
    fn every_part_has_a_name() { let f = Fetch::new(); let (k, n) = f.named(); assert_eq!(k.parts.len(), n.len()); for w in ["head", "hair", "jacket", "trousers", "boots", "soles", "gloves", "guards", "coat_right", "coat_left", "mend", "flags"] { assert!(n.contains(&w), "{w}") } for w in ["head", "jacket", "trousers", "boots", "hair"] { let i = n.iter().position(|x| *x == w).unwrap(); let hf = f.hair_f(); let g = |p: Vec3| match w { "head" => f.skin_f(p), "jacket" => f.jacket(p), "trousers" => f.trousers(p), "boots" => f.boots(p), _ => hf(p) }; let v = &k.parts[i].m.verts; let off = v.iter().filter(|v| g(v.p()).abs() > 0.010).count(); assert!(off * 100 < v.len() * 12, "{w}: {off} of {} lie more than 10 mm off the sculpt", v.len()) } }
    #[test]
    fn hair_flows_to_the_tips() { let f = Fetch::new(); let g = f.hair_flow(); let tip = g(vec3(-0.35, 1.67, 0.12)); assert!(tip.0.x < -0.5 && tip.1 > 0.85 && tip.3 >= 20, "{tip:?}"); let brow = g(Head::world(vec3(0.02, 0.085, 0.080))); assert!(brow.1 < 0.30 && brow.0.z > 0.0 && brow.3 < 20, "{brow:?}"); assert!((tip.0.length() - 1.0).abs() < 1e-3) }
    #[test]
    fn dense_coat_follows_the_coat() { let f = Fetch::new(); let (k, n) = f.named(); for (lee, w) in [(false, "coat_right"), (true, "coat_left")] { let Some(i) = n.iter().position(|x| *x == w) else { panic!("{w}") }; let d = f.coat_fine(lee); let m = &k.parts[i].m; let mut ring: Vec<Vec<u32>> = vec![vec![]; d.verts.len()]; for (t, c) in d.idx.chunks_exact(3).enumerate() { for v in c { ring[*v as usize].push(t as u32) } }
        let (mut far, mut at) = (0.0f32, Vec3::ZERO); for t in Fetch::faces(m) { let q = (t[0] + t[1] + t[2]) / 3.0; let near = d.verts.iter().enumerate().fold((f32::MAX, 0usize), |b, (i, v)| { let e = v.p().distance_squared(q); if e < b.0 { (e, i) } else { b } }).1; // the faces round the nearest point: distance to the surface, not to the points on it
            let e = ring[near].iter().map(|t| { let c = [0, 1, 2].map(|k| d.verts[d.idx[*t as usize * 3 + k] as usize].p()); Fetch::on_face(&c, q).distance(q) }).fold(f32::MAX, f32::min); if e > far { far = e; at = q } } println!("{w}: at most {:.1} mm from the dense panel, at {at:.3}", far * 1000.0); assert!(far < 0.013, "{w}: {far} at {at}") } }
    /// In every stride the cloth stays outside its own lining. Measures cloth only: the strips that close the sheet at its edges are 3 mm wide and tip over in any bend, they are counted and printed apart. Fails on turned faces a player could see, those outside jacket and trousers (Director, 23 Dec 21:35); the total is always printed, and above 1037 (run 3's 943 plus a tenth) somebody looks before the bake. Also names the part that reaches farthest to her left.
    #[test]
    fn lining_stays_inside() {
        use crate::Animator; let f = Fetch::new(); let (k, n) = f.named(); let posed = |m: &MeshData, pal: &[Mat4]| -> Vec<Vec3> { m.verts.iter().zip(&m.skin).map(|(v, s)| (0..4).map(|i| pal[s.joints[i] as usize].transform_point3(v.p()) * (s.weights[i] as f32 / 255.0)).sum()).collect() };
        let (mut bad, mut open) = (0, 0); for (name, z, crouch, sprint, ads, hold) in [("run", 5.6f32, false, false, 0.0f32, Hold::Rifle), ("sprint", 7.8, false, true, 0.0, Hold::Pickaxe), ("crouch walk", 3.0, true, false, 0.0, Hold::Rifle), ("crouch aim", 0.0, true, false, 1.0, Hold::Rifle)] {
            let inp = AnimInput { grounded: true, vel_local: vec3(0.0, 0.0, z), hold, ads, crouch, sprint, ..Default::default() }; let mut an = Animator::new(); for _ in 0..90 { an.update(&inp, 1.0 / 60.0, 0, &|_, _| 0.0) }
            let mut left: std::collections::BTreeMap<&str, (f32, Vec3)> = Default::default(); let mut worst = [(1.0f32, Vec3::ZERO, 0usize); 2]; let (mut thin, mut back, mut seen) = (0usize, 0usize, 0usize); let mut wb = (1.0f32, Vec3::ZERO); let mut sunk = (0usize, 0.0f32, Vec3::ZERO);
            for fr in 0..64 { an.update(&inp, 1.0 / 60.0, 0, &|_, _| 0.0); if fr % 4 > 0 { continue } let body: Vec<[Vec3; 3]> = k.parts.iter().zip(&n).filter(|(_, w)| **w == "jacket" || **w == "trousers").flat_map(|(p, _)| { let q = posed(&p.m, &an.palette); p.m.idx.chunks_exact(3).map(|t| [q[t[0] as usize], q[t[1] as usize], q[t[2] as usize]]).collect::<Vec<_>>() }).collect(); let legs: Vec<[Vec3; 3]> = k.parts.iter().zip(&n).filter(|(_, w)| **w == "trousers").flat_map(|(p, _)| { let q = posed(&p.m, &an.palette); p.m.idx.chunks_exact(3).filter(|t| p.m.verts[t[0] as usize].pos[1] > 0.55).map(|t| [q[t[0] as usize], q[t[1] as usize], q[t[2] as usize]]).collect::<Vec<_>>() }).collect();
                for (p, _) in k.parts.iter().zip(&n).filter(|(_, w)| **w == "coat_right" || **w == "coat_left") { let q = posed(&p.m, &an.palette); let deep: Vec<(f32, Vec3)> = p.m.idx.par_chunks_exact(3).filter_map(|t| { let c = (q[t[0] as usize] + q[t[1] as usize] + q[t[2] as usize]) / 3.0; let at = p.m.verts[t[0] as usize].p(); if at.y > 0.99 { return None } Fetch::nearest(&legs, c).map(|(a, n)| ((c - a).dot(n), (c - a).length(), at)).filter(|(d, l, _)| *d < -0.002 && *d > -0.05 && *d < -0.95 * l).map(|(d, _, at)| (d, at)) }).collect(); sunk.0 += deep.len(); for (d, at) in deep { if d < sunk.1 { sunk.1 = d; sunk.2 = at } } } // below the belt, more than 2 mm straight under a face of the trousers: there the leg shows through
                for (p, w) in k.parts.iter().zip(&n) { let q = posed(&p.m, &an.palette); let e = left.entry(*w).or_insert((-9.0, Vec3::ZERO)); for (a, v) in q.iter().zip(&p.m.verts) { if -a.x > e.0 { *e = (-a.x, v.p()) } }
                let Some(c) = ["coat_right", "coat_left"].iter().position(|x| x == w) else { continue }; for t in p.m.idx.chunks_exact(3) { let v = [0, 1, 2].map(|i| t[i] as usize); let b = v.map(|i| p.m.verts[i].p()); let nb = (b[1] - b[0]).cross(b[2] - b[0]).normalize_or_zero(); let g = v.map(|i| q[i]); let ng = (g[1] - g[0]).cross(g[2] - g[0]).normalize_or_zero(); if p.m.verts[v[0]].n().dot(nb) < 0.5 { continue } // how a step of 3 mm along the old normal stands on the new face
                    let s = p.m.skin[v[0]]; let o: Vec3 = (0..4).map(|i| an.palette[s.joints[i] as usize].transform_vector3(nb) * (s.weights[i] as f32 / 255.0)).sum(); let d = o.dot(ng); let long = (0..3).map(|i| b[i].distance(b[(i + 1) % 3])).fold(0.0f32, f32::max); if (b[1] - b[0]).cross(b[2] - b[0]).length() / long.max(1e-6) < 0.005 { if d < 0.0 { thin += 1 } continue } /* the closing strips, 3 mm wide, are counted apart */ if d < 0.0 && b[0].z > 0.0 { back += 1; if d < wb.0 { wb = (d, b[0]) } } if d < 0.0 { let c = (g[0] + g[1] + g[2]) / 3.0; if Fetch::nearest(&body, c).map_or(true, |(q, n)| (c - q).dot(n) > 0.0) { seen += 1 } } if d < worst[c].0 { worst[c].0 = d; worst[c].1 = b[0] } if d < 0.0 { worst[c].2 += 1 } } } }
            bad += worst[0].2 + worst[1].2; open += seen; let mut l: Vec<_> = left.into_iter().collect(); l.sort_by(|a, b| b.1.0.total_cmp(&a.1.0)); println!("{name}: thinnest right {:.2} at {:.3} ({} faces turned), left {:.2} at {:.3} ({}), of these {back} behind (worst {:.2} at {:.3}), {seen} outside jacket and trousers; closing strips {thin}; {} faces under the trousers, worst {:.1} mm at {:.3}; farthest left {}", worst[0].0, worst[0].1, worst[0].2, worst[1].0, worst[1].1, worst[1].2, wb.0, wb.1, sunk.0, sunk.1 * 1000.0, sunk.2, l.iter().take(4).map(|(w, (x, p))| format!("{w} {x:.3} from {p:.2}")).collect::<Vec<_>>().join(", ")) } println!("faces turned in all: {bad}{}, outside jacket and trousers: {open}", if bad > 1037 { " (LOOK before the bake)" } else { "" }); assert!(open < 12, "{open} in sight, {bad} in all")
    }
    #[test]
    fn pins_are_ordered_lines() { let p = Fetch::new().pins(); assert_eq!(p.len(), 8); for l in &p[..6] { assert!(l.windows(2).all(|w| w[1].y > w[0].y && w[0].distance(w[1]) < 0.06)) } assert!(p.iter().flatten().all(|q| q.is_finite())) }
}
