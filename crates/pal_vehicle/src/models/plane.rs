//! "Turnstone": two-seat biplane of the salvage service, our own shape. Slab-sided body, one leaning stake a side, twin fins, radiators under the upper wing, fat tyres on a cart spring.
//! The engine shows through open cheeks with four sooty stubs and a hinged panel; the wings are doped cloth over ribs, patched; the guns sit in the roots of the lower wing, clear of the propeller.
use super::kit::*;
use super::PLANE;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const FAR: [f32; 3] = [34.0, 110.0, 1400.0];
pub const PARTS: &[Part] = &[
    part("vehicle/plane/rescue", rescue, 5.5, FAR),
    part("vehicle/plane/rotor", rotor, 5.6, FAR),
    part("vehicle/plane/fan", fan, 1.1, FAR),
    part("vehicle/plane/body", body, 4.8, FAR), part("vehicle/plane/body_worn1", body, 4.8, FAR).dmg(1), part("vehicle/plane/body_worn2", body, 4.8, FAR).dmg(2), part("vehicle/plane/wreck", wreck, 4.8, FAR).dmg(3),
    part("vehicle/plane/wheel_f", wheel_f, 0.6, FAR), part("vehicle/plane/wheel_r", wheel_r, 0.3, FAR), part("vehicle/plane/motor", motor, 0.9, FAR), part("vehicle/plane/motor_worn", motor, 0.9, FAR).dmg(2),
    part("vehicle/plane/screw", screw, 1.2, FAR), part("vehicle/plane/lights", lights, 4.8, FAR), part("vehicle/plane/brake", glow, 4.8, FAR), part("vehicle/plane/glass", glass, 4.8, [34.0, 110.0, 160.0]),
];
/// Cloth in the main paint, and cream; the ranging band; steel of the guns; soot.
const CLOTH: S = s(Mat::Fabric, 0xD6D3CD).tint(); const LINEN: S = s(Mat::Fabric, 0xE9DDC3); const BAND: [S; 3] = [s(Mat::Fabric, 0xE86044), s(Mat::Fabric, 0xEFE6D2), s(Mat::Fabric, 0xE86044)]; // two colours, like a ranging pole: any third one reads as a flag
const GUN: S = s(Mat::MetalPainted, 0x4A5247).wear(2); const STEEL: S = s(Mat::MetalBare, 0x5B636B); const BRASS: S = s(Mat::MetalBare, 0xC79A4B); const SOOT: S = s(Mat::MetalPainted, 0x2A2624); const INSIDE: S = s(Mat::WoodRough, 0x8A6B4A);
const HOT: S = s(Mat::Emissive, 0xFF8A3A).glow(110); const LAMP: S = s(Mat::Emissive, 0xFFE9BE).glow(95); const CELL: S = s(Mat::Emissive, 0xFFB547).glow(60);

// ---------------------------------------------------------------- body
/// z, half width, bottom, top, lower chamfer, upper right chamfer
const SEC: [[f32; 6]; 8] = [[-3.15, 0.34, 1.20, 1.84, 0.06, 0.20], [-2.95, 0.42, 1.08, 1.96, 0.10, 0.36], [-1.75, 0.48, 0.96, 2.04, 0.10, 0.36], [-1.55, 0.50, 0.95, 2.05, 0.10, 0.12], [-0.30, 0.53, 0.92, 2.05, 0.10, 0.12], [1.90, 0.48, 1.02, 1.98, 0.10, 0.10], [3.00, 0.30, 1.28, 1.92, 0.08, 0.08], [4.00, 0.13, 1.54, 1.84, 0.04, 0.04]];
fn sec(z: f32) -> [f32; 6] { let i = SEC[1..7].iter().take_while(|r| r[0] < z).count(); let (a, b) = (SEC[i], SEC[i + 1]); let t = saturate((z - a[0]) / (b[0] - a[0])); std::array::from_fn(|k| lerp(a[k], b[k], t)) }
/// Corner `i` of the eight-sided section, from the lower left round to the right.
fn rim(z: f32, i: usize) -> Vec3 { let [_, w, lo, hi, c, r] = sec(z); let q = [(-w, lo + c), (-w + c, lo), (w - c, lo), (w, lo + c), (w, hi - r), (w - r, hi), (-w + c, hi), (-w, hi - c)][i % 8]; vec3(q.0, q.1, z) }
fn mid(z: f32) -> Vec3 { let q = sec(z); vec3(0.0, (q[2] + q[3]) * 0.5, z) }
/// Side faces `a`..`b` of the body between two stations.
fn hull(a: usize, b: usize, z0: f32, z1: f32, lod: u8) -> MeshData {
    let mut zs: Vec<f32> = SEC.iter().map(|s| s[0]).filter(|z| *z > z0 + 0.01 && *z < z1 - 0.01).collect(); let step = [0.65, 0.9, 9.0][lod.min(2) as usize]; let n = ((z1 - z0) / step).ceil().max(1.0) as usize; zs.extend((0..=n).map(|i| lerp(z0, z1, i as f32 / n as f32))); zs.sort_by(f32::total_cmp); zs.dedup_by(|p, q| (*p - *q).abs() < 0.04);
    let m = sheet(b - a + 1, zs.len(), 25.0, |i, j| rim(zs[j], a + i)); face(m, 25.0, |p| { let c = mid(p.z); vec3(p.x - c.x, p.y - c.y, 0.0) })
}
fn end(z: f32, out: f32) -> MeshData { let mut m = MeshData::new(); for i in 0..8 { let p = rim(z, i); m.verts.push(Vertex::new(p, Vec3::Z * out, vec2(p.x, -p.y))) } m.idx = (1..7).flat_map(|i| [0, i, i + 1]).collect(); face(m, 25.0, |_| Vec3::Z * out) }

fn shell(k: &mut K) {
    k.keep = true; let l = k.lod;
    cowl(k);
    // middle: doped cloth in the main paint below, cream above; two openings for the crew
    k.put(two_sided(hull(0, 3, -1.60, 2.05, l)), CLOTH); k.put(two_sided(hull(3, 5, -1.60, 2.05, l)), LINEN); k.put(two_sided(hull(6, 8, -1.60, 2.05, l)), LINEN); for (a, b) in [(-1.60, -0.20), (0.55, 0.95), (1.95, 2.05)] { k.put(two_sided(hull(5, 6, a, b, l)), LINEN) }
    // the ranging band before the tail
    for (a, b, p) in [(2.05, 2.59, BAND[0]), (2.59, 2.77, BAND[1]), (2.77, 2.95, BAND[2])] { k.put(hull(0, 8, a, b, l), p) } k.put(hull(0, 8, 2.95, 4.0, l), LINEN); k.put(end(4.0, 1.0), LINEN);
    // firewall, floor, seats
    k.b(vec3(0.0, 1.50, -1.62), vec3(0.88, 0.94, 0.03), 0.0, ZINC_D); if l < 2 { k.b(vec3(0.0, 1.07, 0.70), vec3(0.84, 0.03, 2.5), 0.0, INSIDE); k.b(vec3(0.0, 1.50, 0.75), vec3(0.90, 0.86, 0.03), 0.0, INSIDE); k.b(vec3(0.0, 1.50, 2.00), vec3(0.86, 0.80, 0.03), 0.0, INSIDE); k.b(vec3(0.0, 1.46, 0.28), vec3(0.50, 0.06, 0.42), 0.0, TAN); k.b(vec3(0.0, 1.60, 1.48), vec3(0.50, 0.06, 0.42), 0.0, TAN); k.b(vec3(0.0, 1.78, -0.16), vec3(0.80, 0.34, 0.03), 0.0, DASH) }
    k.keep = false; if l > 1 { return }
    // padded rims, handrail for the passenger, step and grip in amber with bare metal where boots go
    for (a, b) in [(-0.20f32, 0.55f32), (0.95, 1.95)] { let w = |z: f32| sec(z)[1] - 0.10; let y = |z: f32| sec(z)[3] + 0.012; let p = [vec3(-w(a), y(a), a), vec3(w(a), y(a), a), vec3(w(b), y(b), b), vec3(-w(b), y(b), b), vec3(-w(a), y(a), a)]; k.pipe(&p, 0.05, 0.026, 5, TAN) }
    k.both(|k, _| { k.pipe(&[vec3(0.40, 2.00, 1.02), vec3(0.45, 2.14, 1.10), vec3(0.44, 2.13, 1.86), vec3(0.39, 1.98, 1.94)], 0.05, 0.016, 5, AMBER) });
    for (y, z) in [(1.12, 0.62), (1.44, 0.72)] { k.b(vec3(-0.56, y, z), vec3(0.11, 0.025, 0.24), 0.006, ZINC); k.b(vec3(-0.525, y + 0.12, z), vec3(0.012, 0.18, 0.22), 0.0, ZINC_D) }
    // datum line, stringers under the cloth, stitched patches
    k.both(|k, _| { for (a, b) in [(-1.55, -0.30), (-0.30, 1.90)] { k.beam(vec3(sec(a)[1] + 0.004, 1.42, a), vec3(sec(b)[1] + 0.004, 1.42, b), 0.012, 0.045, 0.0, INK) } if k.hi() && k.dmg < 2 { for y in [1.18, 1.64] { for (a, b) in [(-1.55, -0.30), (-0.30, 1.90)] { k.beam(vec3(sec(a)[1] + 0.002, y, a), vec3(sec(b)[1] + 0.002, y, b), 0.010, 0.014, 0.0, LINEN.k(0.88)) } } } });
    if k.hi() { for (x, y, z, w, h, p) in [(1.0f32, 1.75, 1.1, 0.30, 0.20, TIMBER), (1.0, 1.22, 0.2, 0.22, 0.24, LINEN.k(0.82)), (-1.0, 1.70, 1.45, 0.24, 0.24, CLOTH.k(0.8)), (-1.0, 1.20, -0.9, 0.34, 0.18, LINEN.k(0.8))] { if k.dmg > 0 { break } let q = S { m: Mat::Fabric, ..p }; k.b(vec3(x * (sec(z)[1] + 0.003), y, z), vec3(0.008, h, w), 0.0, q); for i in 0..5 { let u = (i as f32 / 4.0 - 0.5) * w; for e in [-0.5, 0.5] { k.patch(vec3(x * (sec(z)[1] + 0.009), y + h * e, z + u), Vec3::Y * 0.03, Vec3::Z * x * 0.008, INK) } } }
        // no number on the hull: all planes share this mesh, so each would carry the same one
        streaks(k) }
}


// ---------------------------------------------------------------- cowl
/// Round at the propeller, squarer towards the firewall. z, half width, bottom, top, exponent of the section (2 = an ellipse)
const COWL: [[f32; 5]; 9] = [[-3.20, 0.215, 1.305, 1.735, 2.0], [-3.215, 0.265, 1.255, 1.785, 2.0], [-3.19, 0.318, 1.200, 1.838, 2.0], [-3.10, 0.385, 1.125, 1.912, 2.2], [-2.92, 0.437, 1.058, 1.972, 2.6], [-2.45, 0.486, 0.992, 2.034, 3.4], [-1.84, 0.510, 0.950, 2.064, 5.0], [-1.66, 0.517, 0.938, 2.070, 7.0], [-1.55, 0.517, 0.936, 2.070, 8.0]];
/// Point `out` above the skin: `z` behind the front lip, `a` in degrees from the right side upwards.
fn skin_at(z: f32, a: f32, out: f32) -> Vec3 { let i = COWL[1..8].iter().take_while(|r| r[0] < z).count(); let (p, q) = (COWL[i], COWL[i + 1]); let t = saturate((z - p[0]) / (q[0] - p[0])); on_cowl(std::array::from_fn(|k| lerp(p[k], q[k], t)), a, out) }
fn on_cowl(r: [f32; 5], a: f32, out: f32) -> Vec3 { let (s, c) = a.to_radians().sin_cos(); let e = 2.0 / r[4]; vec3((r[1] + out) * c.signum() * c.abs().powf(e), (r[2] + r[3]) * 0.5 + ((r[3] - r[2]) * 0.5 + out) * s.signum() * s.abs().powf(e), r[0]) }
fn round(p: Vec3) -> Vec3 { vec3(p.x, p.y - 1.51, if p.z < -3.12 { -0.5 } else { 0.0 }) }
/// The flat head of a screw: at this size nobody sees more of it.
fn head(k: &mut K, c: Vec3, n: Vec3, r: f32, p: S) { let n = n.normalize_or(Vec3::Y); let u = n.cross(Vec3::Z).normalize_or(Vec3::X); let v = n.cross(u); let mut m = MeshData::new(); for i in 0..6 { let a = i as f32 * TAU / 6.0; let q = Vec2::from_angle(a) * r; m.verts.push(Vertex::new(c + n * 0.003 + u * q.x + v * q.y, n, q)) } m.idx = (1..5).flat_map(|i| [0, i, i + 1]).collect(); k.put(m, p) }
/// A strip of the cowl between two angles, for plates, seams and dirt.
fn strip(z: &[f32], a0: f32, a1: f32, n: usize, out: f32) -> MeshData { face(sheet(n + 1, z.len(), 35.0, |i, j| skin_at(z[j], lerp(a0, a1, i as f32 / n as f32), out)), 35.0, round) }
fn cowl(k: &mut K) {
    let q = k.pick(15.0f32, 30.0, 30.0); let n = |a: f32, b: f32| ((b - a) / q).ceil().max(1.0) as usize;
    // rolled lip round the opening behind the propeller, dark inside
    let front = k.pick(5, 5, 4); k.put(face(sheet(n(0.0, 360.0) + 1, front, 60.0, |i, j| on_cowl(COWL[if front == 4 && j > 0 { j + 1 } else { j }], i as f32 * q, 0.0)), 60.0, round), ZINC);
    k.rod(vec3(0.0, 1.52, -3.10), vec3(0.0, 1.52, -3.185), 0.27, 16, INK_D);
    // plates above and below; the cheeks stay open over the engine, the left one higher because its side is folded up
    let z: &[f32] = k.pick(&[-2.92, -2.68, -2.45, -2.14, -1.84], &[-2.92, -2.45, -1.84], &[-2.92, -1.84]); for (a, b, p) in [(15.0, 150.0, PAINT), (210.0, 330.0, ZINC)] { k.put(two_sided(strip(z, a, b, n(a, b), 0.0)), p) }
    k.put(strip(&[-1.84, -1.66, -1.55], 0.0, 360.0, n(0.0, 360.0), 0.0), ZINC);
    // the scoop below the propeller: a round mouth that runs back into the belly
    let scoop = |j: usize, a: f32, d: f32| { let r = [(-3.02f32, 0.150f32, 0.085f32, 1.055f32), (-3.035, 0.172, 0.105, 1.055), (-2.98, 0.188, 0.118, 1.055), (-2.60, 0.180, 0.105, 1.030), (-2.05, 0.11, 0.050, 0.985)][j]; let (s, c) = a.sin_cos(); vec3((r.1 - d) * c, r.3 + (r.2 - d) * s, r.0) };
    let m = k.pick(14, 8, 6); k.put(face(sheet(m + 1, 5, 60.0, |i, j| scoop(j, i as f32 / m as f32 * TAU, 0.0)), 60.0, |p| vec3(p.x, p.y - 1.04, if p.z < -3.0 { -0.3 } else { 0.0 })), PAINT);
    let mut dark = MeshData::new(); for i in 0..m { let p = scoop(0, i as f32 / m as f32 * TAU, -0.002) + Vec3::Z * 0.004; dark.verts.push(Vertex::new(p, Vec3::NEG_Z, vec2(p.x, -p.y))) } dark.idx = (1..m as u32 - 1).flat_map(|i| [0, i, i + 1]).collect(); k.put(face(dark, 25.0, |_| Vec3::NEG_Z), INK_D);
    k.keep = false; if !k.mid() { return }
    // seams between the plates, a rolled edge round the cheeks, screws beside the seams
    k.put(strip(&[-2.955, -2.905], 0.0, 360.0, n(0.0, 360.0), 0.006), ZINC_D); k.put(strip(&[-1.85, -1.81], 0.0, 360.0, n(0.0, 360.0), 0.006), ZINC_D);
    for (a, b) in [(-30.0f32, 15.0f32), (150.0, 210.0)] { for e in [a, b] { let p: Vec<Vec3> = [-2.92, -2.45, -1.84].iter().map(|z| skin_at(*z, e, 0.0)).collect(); k.pipe(&p, 0.0, 0.013, 5, ZINC_D) } }
    if !k.hi() { return }
    k.put(strip(&[-2.90, -2.45, -1.86], 89.0, 91.0, 1, 0.005), INK_D); for a in [60.0, 120.0] { k.put(strip(&[-2.90, -2.45, -1.86], a - 0.8, a + 0.8, 1, 0.005), CORAL.k(0.6)) }
    let whole = k.dmg == 0; let mut screws = |z: f32, a: f32, p: S| { if !whole { return } let c = skin_at(z, a, 0.004); head(k, c, round(c), 0.014, p) };
    for i in 0..12 { let a = i as f32 * 30.0 + 7.5; screws(-3.00, a, ZINC_D); screws(-1.74, a, ZINC_D) } for z in [-2.75, -2.45, -2.15] { for a in [22.0, 142.0, 220.0, 320.0] { screws(z, a, BRASS) } }
    // louvres that let the heat out, on the shoulder
    for a in [38.0, 142.0 - 4.0] { for i in 0..4 { let c = skin_at(-2.62 + i as f32 * 0.16, a, 0.004); let up = round(c).normalize_or(Vec3::Y); k.br(c, vec3(0.16, 0.022, 0.05), 0.0, Quat::from_rotation_arc(Vec3::Y, up), INK_D) } }
    // the folded side with its stay and two hinges
    let fold = |i: usize, j: usize| { let u = i as f32 / 4.0; let a = 1.05 - 0.5 * u; let l = 0.46 * u; vec3(-0.455 - l * a.cos(), 1.885 + l * a.sin(), lerp(-2.90, -1.86, j as f32)) }; let m = sheet(5, 2, 40.0, fold); k.put(face(m.clone(), 40.0, |_| vec3(-0.6, 1.0, 0.0)), PAINT); k.put(face(m.map(|v| v.pos[1] -= 0.012), 40.0, |_| vec3(0.6, -1.0, 0.0)), PAINT_IN);
    k.rod(vec3(-0.46, 1.60, -1.90), vec3(-0.74, 2.17, -1.92), 0.009, 5, ZINC); for z in [-2.7, -2.1] { k.rod(vec3(-0.455, 1.885, z - 0.06), vec3(-0.455, 1.885, z + 0.06), 0.017, 6, BRASS) }
}
/// Soot from the four stubs of a side, drawn out by the wind: pale and wide below, dark and short on top.
fn streaks(k: &mut K) {
    k.both(|k, x| for i in 0..4 { let z = -1.52 + i as f32 * 0.03; let y = 1.33 + i as f32 * 0.045; let l = 1.25 - 0.17 * i as f32 + 0.1 * x; for (j, (w, r, p)) in [(1.0f32, 1.0f32, s(Mat::Fabric, 0xC4B49E)), (0.60, 0.50, s(Mat::Fabric, 0x857565))].into_iter().enumerate() { let q = [vec2(0.0, -0.055 * w), vec2(0.0, 0.055 * w), vec2(-0.45 * l * r, 0.040 * w), vec2(-l * r, 0.004), vec2(-0.6 * l * r, -0.030 * w)]; let side = sec(z + 0.4)[1] + 0.0085 + 0.0022 * (i + 4 * j) as f32; let mut m = MeshData::new(); for v in q { m.verts.push(Vertex::new(vec3(side, y + v.y, z - v.x), Vec3::X, v)) } m.idx = vec![0, 1, 2, 0, 2, 4, 4, 2, 3]; k.put(face(m, 25.0, |_| Vec3::X), p) } });
}

// ---------------------------------------------------------------- wings
/// One half of a wing to the right: `y` at the root, `rise` to the tip; the rear outer corner is cut away.
#[derive(Clone, Copy)]
struct Wing { y: f32, half: f32, z0: f32, z1: f32, rise: f32, from: f32 }
const UPPER: Wing = Wing { y: 2.74, half: 4.8, z0: -1.62, z1: -0.12, rise: 0.0, from: 0.0 }; const LOWER: Wing = Wing { y: 1.10, half: 3.7, z0: -1.50, z1: -0.20, rise: 0.16, from: 0.44 };
impl Wing {
    fn back(&self, x: f32) -> f32 { self.z1 - (x - (self.half - 0.62)).max(0.0) * 0.95 }
    fn h(&self, x: f32) -> f32 { self.y + self.rise * x / self.half }
    /// Share of the depth, 0 at the nose, for a place `z`.
    fn u(&self, x: f32, z: f32) -> f32 { saturate((z - self.z0) / (self.back(x) - self.z0)) }
    /// Upper and lower side at `u`: a round nose, the thickest place at a third, a tail as thin as two cloths.
    fn top(&self, x: f32, u: f32) -> Vec3 { vec3(x, self.h(x) + along(&TOP, u), lerp(self.z0, self.back(x), u)) }
    fn low(&self, x: f32, u: f32) -> Vec3 { vec3(x, self.h(x) + along(&LOW, u), lerp(self.z0, self.back(x), u)) }
    fn skin(&self, k: &mut K, a: f32, b: f32, top: S, under: S) {
        // two spans per rib, so that the cloth can sink between them
        let step = k.pick(RIB * 0.5, RIB * 2.0, 9.0); let mut xs = vec![a]; let mut i = (a / step).floor() + 1.0; while i * step < b - 0.04 { if i * step > a + 0.04 { xs.push(i * step) } i += 1.0 } xs.push(b); let c = self.half - 0.62; if a < c - 0.04 && b > c + 0.04 { xs.retain(|x| (x - c).abs() > 0.04); xs.push(c); xs.sort_by(f32::total_cmp) }
        let sag = |x: f32, u: f32| if k.lod == 0 && u > 0.10 && u < 0.98 { 0.022 * (x / RIB * PI).sin().abs() * ((u - 0.10) / 0.88 * PI).sin() } else { 0.0 };
        let (ut, ul): (&[f32], &[f32]) = k.pick((&[0.0, 0.008, 0.035, 0.10, 0.22, 0.36, 0.58, 0.80, 1.0], &[0.0, 0.03, 0.28, 0.60, 1.0]), (&[0.0, 0.035, 0.22, 0.58, 1.0], &[0.0, 0.28, 1.0]), (&[0.0, 0.10, 0.36, 1.0], &[0.0, 1.0]));
        let up = sheet(ut.len(), xs.len(), 50.0, |i, j| self.top(xs[j], ut[i]) - Vec3::Y * sag(xs[j], ut[i])); let dn = sheet(ul.len(), xs.len(), 50.0, |i, j| self.low(xs[j], ul[i]) + Vec3::Y * sag(xs[j], ul[i]) * 0.5);
        k.put(face(up, 50.0, |_| vec3(0.0, 1.0, -0.4)), top); k.put(face(dn, 50.0, |_| vec3(0.0, -1.0, -0.2)), under);
    }
    fn cap(&self, k: &mut K, x: f32, out: f32, p: S) { let mut m = MeshData::new(); for i in 0..9 { let q = self.top(x, TOP[i].0); m.verts.push(Vertex::new(q, Vec3::X * out, vec2(q.z, -q.y))) } for i in (1..5).rev() { let q = self.low(x, LOW[i].0); m.verts.push(Vertex::new(q, Vec3::X * out, vec2(q.z, -q.y))) } m.idx = (1..12).flat_map(|i| [0, i, i + 1]).collect(); k.put(face(m, 25.0, |_| Vec3::X * out), p) }
    /// Tapes over the ribs, flat strips on the cloth.
    fn ribs(&self, k: &mut K, a: f32, b: f32) { if !k.hi() { return } let n = ((b - a) / RIB) as usize; let us = [0.02, 0.10, 0.22, 0.36, 0.58, 0.80, 0.985]; for i in 0..=n { let x = a + i as f32 * RIB; if x > b - 0.05 { break } let m = sheet(2, us.len(), 50.0, |i, j| self.top(x + (i as f32 - 0.5) * 0.034, us[j]) + Vec3::Y * 0.005); k.put(face(m, 50.0, |_| Vec3::Y), LINEN.k(0.88)) } }
}
/// Distance between ribs, m; heights of the upper and lower side over the share of the depth.
const RIB: f32 = 0.45;
const TOP: [(f32, f32); 9] = [(0.0, 0.0), (0.008, 0.030), (0.035, 0.057), (0.10, 0.085), (0.22, 0.105), (0.36, 0.107), (0.58, 0.080), (0.80, 0.040), (1.0, 0.003)];
const LOW: [(f32, f32); 6] = [(0.0, 0.0), (0.018, -0.022), (0.08, -0.036), (0.28, -0.038), (0.60, -0.022), (1.0, -0.003)];
fn along(t: &[(f32, f32)], u: f32) -> f32 { let i = t[1..t.len() - 1].iter().take_while(|p| p.0 < u).count(); let (a, b) = (t[i], t[i + 1]); lerp(a.1, b.1, saturate((u - a.0) / (b.0 - a.0))) }
/// One strut in a single shape: a drop-shaped section, slimmer at both ends. `ends` and `mid` = its depth along Z, `thick` across; bands = (up to this share, paint).
fn strut(k: &mut K, a: Vec3, b: Vec3, ends: f32, mid: f32, thick: f32, bands: &[(f32, S)]) {
    let half: &[(f32, f32)] = k.pick(&[(-0.5, 0.0), (-0.44, 0.26), (-0.30, 0.46), (-0.08, 0.50), (0.20, 0.32), (0.5, 0.03)], &[(-0.5, 0.0), (-0.30, 0.46), (0.5, 0.03)], &[(-0.5, 0.0), (-0.1, 0.5), (0.5, 0.0)]); let mut sec: Vec<Vec2> = half.iter().map(|p| vec2(p.0, p.1)).collect(); sec.extend(half[1..].iter().rev().map(|p| vec2(p.0, -p.1)));
    if k.lod > 1 { sec.remove(2); } let d = (b - a).normalize_or(Vec3::Y); let side = d.cross(Vec3::Z).normalize_or(Vec3::X); let mut from = 0.0;
    for &(to, p) in bands { let n = if k.hi() { ((to - from) / 0.12f32).ceil().max(1.0) as usize } else { 1 }; let m = skin(n + 1, &sec, true, false, 40.0, |i| { let u = lerp(from, to, i as f32 / n as f32); let q = (u * PI).sin(); (a.lerp(b, u), Vec3::Z * lerp(ends, mid, q), side * thick * lerp(0.7, 1.0, q)) }); k.put(m, p); from = to }
}
fn wings(k: &mut K) {
    k.keep = true;
    k.both(|k, _| {
        // the last 1.25 m of the upper wing carry the ranging band
        UPPER.skin(k, 0.0, 3.55, CLOTH, LINEN); for (a, b, p) in [(3.55, 3.80, BAND[2]), (3.80, 4.05, BAND[1]), (4.05, 4.8, BAND[0])] { UPPER.skin(k, a, b, p, p) } UPPER.cap(k, 4.8, 1.0, BAND[2]);
        LOWER.skin(k, LOWER.from, 3.7, CLOTH, LINEN); LOWER.cap(k, 3.7, 1.0, CLOTH);
        // one leaning stake, banded like a surveyor's, in one shape from wing to wing
        strut(k, vec3(2.62, 1.20, -0.88), vec3(3.28, 2.74, -0.88), 0.34, 0.47, 0.085, &[(0.30, LINEN), (0.55, BAND[0]), (0.64, BAND[1]), (0.72, BAND[2]), (1.0, LINEN)].map(|b| (b.0, S { m: Mat::WoodPainted, ..b.1 })));
        // two slim struts carry the middle of the upper wing: nothing stands before the pilot
        for z in [-1.24, -0.52] { strut(k, vec3(0.45, 2.00, z), vec3(0.80, 2.73, z), 0.10, 0.13, 0.040, &[(1.0, S { m: Mat::WoodPainted, ..TIMBER })]) }
        // the radiators hang flat under the wing outside them, face to the wind
        k.b(vec3(1.32, 2.565, -0.98), vec3(0.60, 0.27, 0.15), 0.02, ZINC); if k.mid() { for i in 0..6 { k.b(vec3(1.32, 2.462 + i as f32 * 0.041, -1.062), vec3(0.52, 0.018, 0.018), 0.0, INK_D) } k.pipe(&[vec3(1.02, 2.50, -0.96), vec3(0.86, 2.48, -1.10), vec3(0.62, 2.10, -1.30), vec3(0.47, 1.94, -1.42)], 0.08, 0.024, 6, BRASS) }
    });
    k.keep = false; if !k.mid() { return }
    k.both(|k, _| { UPPER.ribs(k, 0.45, 3.5); LOWER.ribs(k, 0.9, 3.6);
        // wires, hinge line of the aileron with its horn, bolts of the stake
        for (p, q) in [(vec3(0.50, 1.96, -0.98), vec3(3.20, 2.70, -0.98)), (vec3(0.42, 2.70, -0.78), vec3(2.62, 1.24, -0.78)), (vec3(0.50, 1.00, -0.98), vec3(2.60, 1.16, -0.98))] { k.rod(p, q, 0.007, 4, STEEL) }
        k.b(vec3(3.10, 2.792, -0.47), vec3(1.7, 0.012, 0.022), 0.0, INK_D); k.b(vec3(2.4, 2.66, -0.44), vec3(0.02, 0.16, 0.06), 0.0, BRASS); });
    if k.hi() && k.dmg == 0 { for (x, z, w, d, p) in [(1.7f32, -0.55, 0.36, 0.30, LINEN.k(0.85)), (-2.5, -0.70, 0.28, 0.38, S { m: Mat::Fabric, ..TIMBER }), (-0.9, -0.45, 0.24, 0.22, LINEN.k(0.85))] { let y = UPPER.top(x.abs(), UPPER.u(x.abs(), z)).y + 0.004; k.b(vec3(x, y, z), vec3(w, 0.010, d), 0.0, p); for i in 0..6 { let u = (i as f32 / 5.0 - 0.5) * w; for e in [-0.5, 0.5] { k.patch(vec3(x + u, y + 0.008, z + d * e), Vec3::Z * 0.032, Vec3::X * 0.008, INK) } } } }
}

// ---------------------------------------------------------------- guns, tail, wheels
/// A gun in the root of the lower wing: olive housing with a clipped corner, three long barrels in a slotted sleeve far before the wing, a flash cone, and a belt of brass out of a case beside it.
fn gun(k: &mut K) {
    let c = vec3(1.34, 1.22, 0.0); let [sleeve, clamp, cone, end] = BARREL; k.keep = true; k.ex(&poly(&clip_rect(0.30, 0.27, 0.02, 0.07, 1.0), 2), 1.05, 0.012, t(c.x, c.y, -1.38), GUN); k.rod(c + Vec3::Z * -1.88, c + Vec3::Z * sleeve, 0.078, 12, STEEL);
    let core = k.pick(0.018, 0.018, 0.05); k.rod(c + Vec3::Z * sleeve, c + Vec3::Z * cone, core, 6, SOOT); k.cone(c + Vec3::Z * cone, c + Vec3::Z * end, 0.052, 0.074, 12, STEEL.k(0.55)); if k.mid() { head(k, c + Vec3::Z * (end - 0.002), Vec3::NEG_Z, 0.060, SOOT.k(0.35)) }
    // the case beside the housing, with its lid strap
    k.b(vec3(1.76, 1.31, -1.10), vec3(0.30, 0.25, 0.46), 0.02, GUN.k(1.12)); k.keep = false; if !k.mid() { return }
    for i in 0..3 { let a = FRAC_PI_2 + i as f32 * TAU / 3.0; let o = vec3(a.cos() * 0.038, a.sin() * 0.038, 0.0); k.rod(c + o + Vec3::Z * sleeve, c + o + Vec3::Z * cone, 0.024, 7, STEEL) }
    for z in [sleeve, clamp] { k.rod(c + Vec3::Z * (z + 0.03), c + Vec3::Z * (z - 0.03), if z == clamp { 0.074 } else { 0.090 }, 10, BRASS) } if k.hi() { for i in 0..6 { let a = i as f32 * TAU / 6.0; for z in [-2.00, -2.18] { { let o = vec3(a.cos(), a.sin(), 0.0); k.patch(c + o * 0.0795 + Vec3::Z * z, Vec3::Z.cross(o) * 0.030, Vec3::Z * 0.12, SOOT) } } } }
    k.b(vec3(1.76, 1.36, -1.10), vec3(0.312, 0.028, 0.472), 0.0, AMBER); k.b(vec3(1.915, 1.36, -1.10), vec3(0.016, 0.07, 0.06), 0.0, BRASS);
    // belt: rounds side by side, up out of the case and over into the housing
    let path = |u: f32| vec3(lerp(1.70, 1.37, u), 1.385 + 0.095 * (u * PI).sin(), -1.10); let n = k.pick(7, 4, 0); for i in 0..n { let p = path((i as f32 + 0.5) / n as f32); k.rod(p + Vec3::Z * 0.10, p + Vec3::Z * -0.05, 0.022, 5, BRASS); k.cone(p + Vec3::Z * -0.05, p + Vec3::Z * -0.12, 0.016, 0.005, 5, CORAL) }
    k.b(c + vec3(0.02, 0.145, -1.10), vec3(0.20, 0.03, 0.30), 0.0, STEEL);
    // cells that drive it, and the port the empty cases leave by
    for z in [-1.72, -1.56] { k.b(c + vec3(0.152, 0.0, z), vec3(0.012, 0.09, 0.10), 0.0, STEEL); k.b(c + vec3(0.157, 0.0, z), vec3(0.010, 0.06, 0.07), 0.0, CELL) } k.b(c + vec3(-0.152, 0.03, -1.30), vec3(0.012, 0.08, 0.20), 0.0, SOOT);
    if k.hi() { for z in [-1.84, -0.90] { for y in [-0.10, 0.05] { k.bolt(c + vec3(0.150, y, z), Vec3::X, 0.013, ZINC_D) } } }
}
/// Along the barrels, z: end of the sleeve, the clamp, start and end of the flash cone. The end is where `guns::MUZZLES` lets the shots go.
const BARREL: [f32; 4] = [-2.30, -2.50, -2.70, crate::guns::MUZZLES[1].z];
fn tail(k: &mut K) {
    k.keep = true; k.b(vec3(0.0, 1.79, 3.46), vec3(3.24, 0.06, 0.52), 0.02, CLOTH); k.b(vec3(0.0, 1.79, 3.935), vec3(3.12, 0.045, 0.37), 0.015, LINEN);
    k.both(|k, _| { let out = |p: &[(f32, f32)]| -> Vec<Vec2> { p.iter().map(|q| vec2(-q.1, q.0)).collect() }; let x = t(1.62, 0.0, 0.0) * ry(FRAC_PI_2);
        k.ex(&out(&[(1.38, 3.12), (1.38, 3.78), (1.75, 3.78), (1.75, 3.12)]), 0.06, 0.0, x, CLOTH); k.ex(&out(&[(1.75, 3.12), (1.75, 3.78), (2.62, 3.78), (2.62, 3.50), (2.30, 3.12)]), 0.06, 0.0, x, LINEN);
        for (a, b, p) in [(1.45, 2.05, BAND[0]), (2.05, 2.11, INK), (2.11, 2.55, BAND[0])] { k.b(vec3(1.62, (a + b) * 0.5, 4.03), vec3(0.055, b - a, 0.42), 0.0, p) } });
    k.keep = false; if k.mid() { k.both(|k, _| { k.rod(vec3(0.22, 1.42, 3.30), vec3(1.55, 1.76, 3.40), 0.013, 5, ZINC); k.rod(vec3(1.62, 2.0, 3.80), vec3(1.70, 2.0, 3.90), 0.01, 4, BRASS); k.rod(vec3(0.42, 1.80, 1.98), vec3(1.0, 1.84, 3.72), 0.004, 3, STEEL) }) }
}
fn legs(k: &mut K) {
    k.keep = true; for (l, lim) in [1.0f32, 0.72, 0.45].into_iter().enumerate() { if k.lod > 1 && l > 0 { break } let y = |u: f32| 0.90 - 0.46 * u * u - l as f32 * 0.048; let n = k.pick(5, 3, 2); for i in 0..2 * n { let (a, b) = (lerp(-lim, lim, i as f32 / (2 * n) as f32), lerp(-lim, lim, (i + 1) as f32 / (2 * n) as f32)); k.beam(vec3(a * 1.0, y(a), -1.30), vec3(b * 1.0, y(b), -1.30), 0.22, 0.042, 0.0, if l == 1 { INK } else { ZINC }) } }
    k.both(|k, _| k.rod(vec3(0.96, 0.44, -1.30), vec3(1.16, 0.44, -1.30), 0.045, 8, STEEL)); 
    // the tail wheel hangs in a sheath of the body, on a stout leg with a stay to each side
    strut(k, vec3(0.0, 1.56, 3.22), vec3(0.0, 1.13, 3.37), 0.50, 0.46, 0.24, &[(1.0, CLOTH)]); k.b(vec3(0.0, 1.135, 3.36), vec3(0.13, 0.015, 0.32), 0.0, CLOTH); k.cone(vec3(0.0, 1.22, 3.35), vec3(0.0, 0.86, 3.44), 0.062, 0.048, 8, ZINC); k.keep = false; if k.mid() { k.both(|k, _| k.rod(vec3(0.21, 1.42, 2.98), vec3(0.05, 0.96, 3.40), 0.022, 5, INK)) } if k.mid() { k.both(|k, _| k.b(vec3(0.075, 0.76, 3.45), vec3(0.016, 0.22, 0.08), 0.0, ZINC)); k.b(vec3(0.0, 0.88, -1.30), vec3(0.42, 0.10, 0.28), 0.0, INK) }
}
fn body(k: &mut K) { shell(k); wings(k); k.both(|k, _| gun(k)); tail(k); legs(k); if k.dmg > 0 { holes(k) } }
/// Torn cloth and bare ribs.
fn holes(k: &mut K) {
    if !k.mid() || k.dmg > 2 { return } let n = if k.dmg == 1 { 5 } else { 12 };
    for i in 0..n { let (a, b, c) = (hash2(i, 1, 9), hash2(i, 2, 9), hash2(i, 3, 9)); let x = lerp(-3.4, 3.4, a); let z = lerp(-1.1, -0.35, b); let y = UPPER.top(x.abs(), UPPER.u(x.abs(), z)).y + 0.004; let r = 0.06 + 0.14 * c * k.dmg as f32 * 0.6; let q: Vec<Vec2> = (0..7).map(|j| { let t = j as f32 / 7.0 * TAU; Vec2::from_angle(t) * r * (0.6 + 0.6 * hash2(i, j, 5)) }).collect(); k.ex(&q, 0.012, 0.0, t(x, y, z) * rx(-FRAC_PI_2), SOOT); k.b(vec3(x, y + 0.008, z), vec3(0.03, 0.012, r * 1.5), 0.0, TIMBER) }
    if k.dmg > 1 { k.both(|k, _| k.b(vec3(0.505, 1.60, -1.2), vec3(0.02, 0.5, 0.7), 0.0, SOOT)) }
}
fn wreck(k: &mut K) {
    shell(k); tail(k); legs(k); k.keep = true; k.at(t(0.3, -0.35, 0.1) * rz(-0.16), |k| UPPER.skin(k, 0.0, 3.2, CLOTH, LINEN)); k.at(t(-0.3, -1.3, 0.2) * rz(0.30) * Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| UPPER.skin(k, 0.2, 4.1, CLOTH, LINEN)); LOWER.skin(k, 0.44, 2.1, CLOTH, LINEN); k.both(|k, _| strut(k, vec3(0.46, 2.0, -1.22), vec3(0.50, 2.55, -1.30), 0.13, 0.13, 0.04, &[(1.0, TIMBER)])); k.keep = false; k.both(|k, _| gun(k));
}
/// Around the pivot at the middle of the engine: a block with a finned head on each side, stubs with soot, a chain of brass pipes.
fn motor(k: &mut K) {
    k.at(t(0.0, 0.0, -0.94), hub); k.keep = true; k.raw(vec3(0.0, -0.10, 0.0), vec3(0.46, 0.46, 1.12), IRON); k.raw(vec3(0.0, 0.22, 0.0), vec3(0.30, 0.22, 1.02), ZINC_D); k.keep = false; if !k.mid() { return }
    k.both(|k, _| for i in 0..4 { let z = -0.40 + i as f32 * 0.265; k.c_x(vec3(0.20, 0.06, z), 0.088, 0.16, ZINC); if k.hi() { for f in 0..2 { k.rod(vec3(0.245 + f as f32 * 0.06, 0.06, z), vec3(0.265 + f as f32 * 0.06, 0.06, z), 0.108, 8, ZINC_D) } } k.pipe(&[vec3(0.36, 0.0, z), vec3(0.45, -0.06, z + 0.03), vec3(0.55, -0.12, z + 0.13)], 0.0, 0.032, 6, RUST); k.rod(vec3(0.53, -0.108, z + 0.112), vec3(0.565, -0.128, z + 0.145), 0.036, 6, SOOT); k.rod(vec3(0.33, 0.14, z), vec3(0.16, 0.30, z), 0.010, 4, SEAM) });
    k.rod(vec3(0.17, 0.33, -0.46), vec3(0.17, 0.33, 0.46), 0.022, 6, BRASS); k.c_z(vec3(0.0, -0.02, -0.62), 0.16, 0.16, ZINC_D); k.raw(vec3(-0.12, 0.30, 0.30), vec3(0.16, 0.12, 0.22), CORAL);
}
impl K { /// short cylinders along Z and X around `c`
    fn c_z(&mut self, c: Vec3, r: f32, l: f32, p: S) { self.rod(c - Vec3::Z * l * 0.5, c + Vec3::Z * l * 0.5, r, 12, p) }
    fn c_x(&mut self, c: Vec3, r: f32, l: f32, p: S) { self.rod(c, c + Vec3::X * l, r, 10, p) }
}
/// The turned hub in front of the engine, in the space of the propeller. It belongs to the engine part: a hub looks the same at every angle, and it must stay solid while fast blades fade into a disc.
fn hub(k: &mut K) {
    k.keep = true; let ring: &[(f32, f32)] = k.pick(&[(0.150, -0.11), (0.172, -0.09), (0.172, 0.03), (0.158, 0.055)], &[(0.172, -0.11), (0.172, 0.03), (0.158, 0.055)], &[(0.172, -0.11), (0.158, 0.055)]); let dome: &[(f32, f32)] = k.pick(&[(0.158, 0.055), (0.150, 0.11), (0.122, 0.165), (0.075, 0.205), (0.035, 0.218)], &[(0.158, 0.055), (0.122, 0.165), (0.035, 0.218)], &[(0.158, 0.055), (0.0, 0.21)]);
    k.at(rx(-FRAC_PI_2), |k| { k.lathe(Vec3::ZERO, ring, 18, INK); k.lathe(Vec3::ZERO, dome, 18, ZINC) }); k.rod(vec3(0.0, 0.0, -0.20), vec3(0.0, 0.0, -0.255), 0.038, 6, BRASS); k.keep = false;
}
/// Four blades of laminated wood with coral tips, twisted and round at the end, in brass collars on a turned hub; turns about Z.
fn screw(k: &mut K) { // only the blades: fast ones are drawn faint, the hub never
    // radius, depth of the blade
    const B: [(f32, f32); 9] = [(0.14, 0.085), (0.26, 0.135), (0.45, 0.225), (0.70, 0.245), (0.92, 0.215), (0.95, 0.210), (1.05, 0.175), (1.12, 0.115), (1.15, 0.045)];
    k.keep = true;
    let sec = match k.lod { 0 => vec![vec2(-0.5, 0.0), vec2(-0.3, 0.42), vec2(0.0, 0.5), vec2(0.5, 0.0), vec2(0.0, -0.3)], 1 => vec![vec2(-0.5, 0.0), vec2(0.0, 0.5), vec2(0.5, 0.0), vec2(0.0, -0.3)], _ => vec![vec2(-0.5, 0.0), vec2(0.0, 0.5), vec2(0.5, 0.0)] };
    for i in 0..4 { k.at(rz(FRAC_PI_2 * i as f32 + 0.785), |k| {
        for (a, b, p) in [(0usize, 1usize, TIMBER_D), (1, 5, TIMBER), (5, 8, S { m: Mat::WoodPainted, ..CORAL })] { let ids: Vec<usize> = if k.lod == 0 { (a..=b).collect() } else { vec![a, b] }; let far = k.lod > 0; let m = skin(ids.len(), &sec, true, b == 8, 40.0, |i| { let (r, c) = B[ids[i]]; let c = if far { c.max(0.13) } else { c }; let (s, q) = lerp(0.85, 0.30, r).sin_cos(); (vec3(r, 0.0, -0.02), vec3(0.0, q, s) * c, vec3(0.0, s, -q) * lerp(0.075, 0.022, r)) }); k.put(m, p) }
        if k.mid() { k.rod(vec3(0.13, 0.0, -0.02), vec3(0.215, 0.0, -0.02), 0.052, 8, BRASS) } }) }
    k.keep = false;
}
fn wheel_f(k: &mut K) { k.wheel(0.44, 0.28, 8, 0.21, CREAM, INK) }
fn wheel_r(k: &mut K) { k.keep = true; for (r, w, p) in [(0.17f32, 0.10f32, S { m: Mat::Rubber, ..INK_D }), (0.10, 0.112, CREAM), (0.035, 0.15, INK)] { if k.lod > 1 && r < 0.17 { break } k.rod(Vec3::X * w * -0.5, Vec3::X * w * 0.5, r, 16, p) } }
fn lights(k: &mut K) { k.keep = true; k.both(|k, _| k.b(vec3(2.0, 1.17, -1.51), vec3(0.16, 0.07, 0.03), 0.0, LAMP)) }
/// The barrels glow when they are hot.
fn glow(k: &mut K) { k.keep = true; let [_, clamp, cone, end] = BARREL; k.both(|k, _| { for i in 0..3 { let a = FRAC_PI_2 + i as f32 * TAU / 3.0; let c = vec3(1.34 + a.cos() * 0.038, 1.22 + a.sin() * 0.038, 0.0); k.rod(c + Vec3::Z * (clamp - 0.03), c + Vec3::Z * cone, 0.0255, 7, HOT) } k.rod(vec3(1.34, 1.22, end + 0.03), vec3(1.34, 1.22, end - 0.002), 0.055, 10, HOT) }) }
fn glass(k: &mut K) { k.keep = true; let q = [vec2(-0.34, 0.0), vec2(0.34, 0.0), vec2(0.34, 0.20), vec2(0.22, 0.33), vec2(-0.34, 0.33)]; k.ex(&q, 0.012, 0.0, t(0.0, 2.04, -0.20) * rx(0.32), GLASS); let _ = PLANE.name; }

/// Kestrel 07. Longitudinal stations of the stamped shell, in metres.
/// Skin, windscreen, door glazing and the waterline stripe share the frames.
const KEEL:[[f32;5];15] = [
    [-2.64,0.008,1.14,1.16,2.],[-2.60,0.32,0.95,1.38,2.],
    [-2.45,0.60,0.74,1.67,2.],[-2.15,0.85,0.54,1.94,2.1],
    [-1.74,1.00,0.39,2.13,2.3],[-1.28,1.07,0.31,2.24,2.65],
    [-0.78,1.10,0.28,2.28,3.0],[-0.24,1.11,0.27,2.30,3.25],
    [0.22,1.09,0.28,2.28,3.1],[0.63,1.04,0.34,2.21,2.8],
    [0.97,0.94,0.52,2.11,2.55],[1.29,0.76,0.77,2.04,2.3],
    [1.58,0.56,1.03,1.97,2.1],[1.96,0.37,1.27,1.93,2.],
    [2.34,0.26,1.44,1.92,2.],
];
fn rescue(k: &mut K) {
    let glass = s(Mat::MetalPainted,0x21445D);
    let white = s(Mat::MetalPainted,0xFFF0CC);
    let saffron = s(Mat::MetalPainted,0xFFAF29);
    let gasket = s(Mat::Rubber,0x182231);
    let n = k.pick(40,28,16);
    let outside = |p:Vec3| vec3(p.x,p.y-1.28,0.0);
    let shell=sheet(n+1,KEEL.len(),70.,|i,j|on_cowl(KEEL[j],360.*i as f32/n as f32,0.));
    k.put(face(shell,70.,outside),CORAL);
    // Panels follow the curvature of each station. The stripe sweeps up the aft fairing.
    for side in [-1.0f32,1.] {
        let v = |x:f32,y,z| vec3(side*x,y,z);
        let skin = |j:usize,a:f32,h:f32|on_cowl(KEEL[j],if side>0. {a} else {180.-a},h);
        let mut panel = |from:usize,to:usize,lo:f32,hi:f32,lift:f32,paint:S| {
            let steps = k.pick(10,7,4);
            let m=sheet(steps+1,to-from+1,70.,|i,j|{
                let a=lerp(lo,hi,i as f32/steps as f32);
                skin(j+from,a,lift)
            });
            k.put(face(m,70.,outside),paint);
        };
        panel(1,13,-90.,-32.,0.009,INK);
        panel(2,13,-22.,-14.,0.013,white);
        panel(2,12,-27.,-24.,0.014,saffron);
        panel(0,5,-6.,87.,0.017,glass);
        panel(5,7,-6.,43.,0.017,glass);
        panel(7,9,1.,40.,0.017,glass);
        panel(9,10,8.,36.,0.017,glass);
        // Curved glazing seals, split windscreen and sliding cabin door.
        for (j,a,b) in [(5,-6.,87.),(7,-6.,43.),(9,0.,40.),(10,8.,36.)] {
            let line:Vec<_>=(0..=8).map(|i|skin(j,lerp(a,b,i as f32/8.),0.029)).collect();
            k.pipe(&line,0.,0.046,8,gasket);
            if k.hi() { k.pipe(&line.iter().map(|p|*p+v(0.025,0.009,0.)).collect::<Vec<_>>(),0.,0.028,7,white); }
        }
        for (i,j,a) in [(0,5,87.),(1,7,-6.),(5,7,43.),(7,9,1.),(7,9,40.),(9,10,36.),(9,10,8.)] {
            let pts:Vec<_>=(i..=j).map(|j|skin(j,a,0.03)).collect();
            k.pipe(&pts,0.,0.03,7,gasket);
        }
        k.pipe(&[v(0.97,0.035,1.55),v(1.09,0.035,0.94),v(1.09,0.035,-1.60),v(1.07,0.13,-1.98),v(1.02,0.29,-2.17)],0.18,0.067,10,INK_D);
        for z in [-1.10,0.76] {
            k.pipe(&[v(1.09,0.07,z),v(1.01,0.34,z),v(0.43,0.57,z)],0.14,0.066,10,ZINC);
            k.rod(v(1.10,0.04,z-0.14),v(1.10,0.04,z+0.14),0.084,10,STEEL);
        }
        k.b(v(1.11,0.34,-0.18),vec3(0.23,0.054,1.12),0.018,STEEL);
        // Turboshaft cowls with a screened intake, louvres and twin exhaust collars.
        k.rbr(v(0.52,2.21,0.31),vec3(0.65,0.62,2.25),0.29,4,Quat::IDENTITY,CORAL);
        k.rod(v(0.52,2.25,-0.83),v(0.52,2.25,-0.62),0.235,16,INK_D);
        k.rod(v(0.52,2.25,1.18),v(0.52,2.25,1.77),0.253,16,STEEL);
        k.cone(v(0.52,2.25,1.77),v(0.52,2.25,1.96),0.263,0.22,16,ZINC);
        k.rod(v(0.52,2.25,1.96),v(0.52,2.25,1.974),0.186,16,gasket);
        if k.lod<2 {
            k.pipe(&[v(1.10,1.14,-0.44),v(1.17,1.14,-0.44),v(1.17,1.14,-0.68),v(1.10,1.14,-0.68)],0.03,0.023,7,STEEL);
            k.plate(t(side*1.123,1.08,0.08)*ry(-side*FRAC_PI_2),0.52,0.21,"07",INK,white);
            for i in 0..7 {
                k.br(v(0.845,2.235,0.18+i as f32*0.104),vec3(0.022,0.22,0.048),0.009,Quat::from_rotation_x(0.34),INK_D);
                k.b(v(1.11,0.376,0.27-i as f32*0.154),vec3(0.19,0.018,0.055),0.004,gasket);
            }
            for i in 0..5 {
                k.rod(v(0.52,2.095+i as f32*0.072,-0.832)-Vec3::X*0.154,v(0.52,2.095+i as f32*0.072,-0.832)+Vec3::X*0.154,0.013,6,STEEL);
            }
            for i in 4..11 { k.bolt(skin(i,-29.,0.017),v(1.,-0.4,0.),0.018,ZINC); }
            k.pipe(&[v(0.92,1.05,-1.63),v(1.22,1.16,-1.80),v(1.23,1.42,-1.79)],0.055,0.022,7,STEEL);
            k.rb(v(1.23,1.42,-1.79),vec3(0.21,0.14,0.063),0.03,3,INK_D);
            k.b(v(1.23,1.42,-1.751),vec3(0.17,0.094,0.014),0.005,ZINC);
        }
        // Outriggers with stub wings, flotation canisters and tip lights.
        k.br(v(1.13,0.81,0.42),vec3(1.06,0.11,0.63),0.04,Quat::from_rotation_z(side*0.12),INK);
        k.rb(v(1.52,0.69,0.4),vec3(0.34,0.34,1.33),0.166,4,saffron);
        for z in [0.05,0.75] { k.rod(v(1.52,0.69,z),v(1.52,0.69,z+0.076),0.181,12,INK_D); }
        k.ball(v(1.63,0.91,0.42),0.065,8,if side>0. {CELL} else {HOT});
    }
    k.rod(vec3(0.,2.23,0.),vec3(0.,2.96,0.),0.098,12,ZINC);
    for (y,r) in [(2.4,0.34),(2.53,0.22),(2.72,0.19)] {
        k.rod(Vec3::Y*y,Vec3::Y*(y+0.085),r,12,STEEL);
    }
    // Belly searchlight in a gimbal.
    k.ball(vec3(0.,0.54,-1.90),0.24,12,INK_D);
    k.rod(vec3(0.,0.54,-2.05),vec3(0.,0.54,-2.13),0.17,16,ZINC);
    k.rod(vec3(0.,0.54,-2.13),vec3(0.,0.54,-2.15),0.136,16,LAMP);
    let boom=|u:f32| vec3(0.,1.66,2.22).lerp(vec3(0.,1.97,5.14),u);
    for (a,b,col) in [(0.,0.38,CORAL),(0.38,0.45,white),(0.45,0.50,INK),(0.50,0.57,white),(0.57,0.92,CORAL),(0.92,1.,INK)] {
        k.cone(boom(a),boom(b),lerp(0.28,0.11,a),lerp(0.28,0.11,b),16,col);
    }
    k.ex(&[vec2(4.58,1.87),vec2(4.9,1.3),vec2(5.18,1.28),vec2(5.12,2.05),vec2(5.49,2.79),vec2(5.10,2.79)],0.12,0.025,ry(-FRAC_PI_2),CORAL);
    k.ball(vec3(0.,2.81,5.30),0.082,8,HOT);
    k.b(vec3(0.,1.85,4.03),vec3(2.74,0.09,0.55),0.035,INK);
    for side in [-1.,1.] {
        k.br(vec3(side*1.33,1.95,4.06),vec3(0.077,0.49,0.52),0.031,Quat::from_rotation_x(0.32),saffron);
        k.ball(vec3(side*1.33,2.21,4.12),0.053,7,LAMP);
    }
}
fn rotor(k:&mut K) {
    k.ball(Vec3::ZERO,0.195,10,STEEL);
    for i in 0..4 { k.at(ry(i as f32*FRAC_PI_2),|k| {
        k.rod(Vec3::X*0.08,Vec3::X*0.72,0.073,10,ZINC);
        k.rod(vec3(0.14,-0.18,0.),vec3(0.58,0.,0.),0.024,7,STEEL);
        k.b(vec3(0.46,0.,0.),vec3(0.15,0.18,0.21),0.035,INK);
        k.br(vec3(2.74,0.,0.),vec3(4.28,0.052,0.26),0.018,Quat::from_rotation_x(0.12),INK_D);
        for (x,col) in [(4.96,CREAM),(5.12,AMBER)] { k.b(vec3(x,0.,0.),vec3(0.16,0.054,0.26),0.015,col); }
    }); }
}
fn fan(k:&mut K) {
    k.rod(Vec3::NEG_X*0.18,Vec3::X*0.09,0.112,10,ZINC);
    for i in 0..4 { k.at(rx(i as f32*FRAC_PI_2), |k| {
        k.b(vec3(0.,0.37,0.),vec3(0.06,0.71,0.124),0.02,INK);
        k.b(vec3(0.,0.78,0.),vec3(0.062,0.11,0.124),0.018,AMBER);
    }); }
}
