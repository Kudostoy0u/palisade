//! Garments of the house. The survey cape and coat tails of outfit 0, and helpers to hang cloth on any body.
use crate::{body::*, rig::Rig, fabric::Fabric, look::*, pattern::*};
use glam::*;
use pal_core::{math::*, mesh::*, skeleton::J, Mat};
use std::{f32::consts::TAU, sync::Arc};

/// Signed distance to the body capsules and the way out.
pub fn outside(body: &[Capsule], p: Vec3, skip: u64) -> (f32, Vec3) { let mut o = (1e9f32, Vec3::Z); for c in body { if skip >> c.joint.min(63) & 1 == 1 || c.gear && skip & GEAR != 0 { continue } let ab = c.b - c.a; let t = ((p - c.a).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0); let d = p - (c.a + ab * t); let l = d.length(); let s = l - (c.ra + (c.rb - c.ra) * t); if s < o.0 { o = (s, d.normalize_or(Vec3::Z)) } } o }
/// Move a point to `gap` outside the body if it is closer.
pub fn clear(body: &[Capsule], mut p: Vec3, gap: f32, skip: u64) -> Vec3 { for _ in 0..12 { let (d, n) = outside(body, p, skip); if d >= gap - 1e-4 { break } p += n * (gap - d) } p }
/// Pin line around the waist (or any height): from angle `a` to `b`, 0 = centre back, positive toward the character's right.
pub fn ring(body: &[Capsule], y: f32, a: f32, b: f32, n: usize, gap: f32) -> Vec<Vec3> { (0..n).map(|i| { let t = lerp(a, b, i as f32 / (n - 1).max(1) as f32); let d = vec3(t.sin(), 0.0, t.cos()); let mut r = 0.45; for _ in 0..60 { let s = outside(body, vec3(0.0, y, 0.0) + d * r, ARMS).0 - gap; if s < 0.0005 { break } r -= s * 0.8 } vec3(0.0, y, 0.0) + d * r }).collect() }
/// Point and tangent at fraction `u` of a polyline's length, and that length.
pub fn along(line: &[Vec3], u: f32) -> (Vec3, Vec3, f32) { if line.len() < 2 { return (line.first().copied().unwrap_or(Vec3::ZERO), Vec3::X, 0.1) } let total: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum(); let mut s = u.clamp(0.0, 1.0) * total; for w in line.windows(2) { let l = w[0].distance(w[1]); if s <= l + 1e-5 { return (w[0].lerp(w[1], s / l.max(1e-6)), (w[1] - w[0]).normalize_or(Vec3::X), total) } s -= l } let k = line.len(); (line[k - 1], (line[k - 1] - line[k - 2]).normalize_or(Vec3::X), total) }

/// Outfit 0's folded survey tripod.
pub const TRIPOD: Over = Over { joint: J::Chest as u8, a: vec2(0.194, 1.0235), b: vec2(-0.205, 1.640), half: 0.060, za: 0.172, zb: 0.223 };

/// Outfit 0's field book on the left hip: add to the fitted body so the cape rides over it.
pub const FIELD_BOOK: [Capsule; 2] = [Capsule::gear(J::Hips, vec3(-0.212, 0.958, 0.028), vec3(-0.212, 1.022, 0.028), 0.050), Capsule::gear(J::Hips, vec3(-0.212, 0.958, 0.084), vec3(-0.212, 1.022, 0.084), 0.050)];

/// Outfit 0's gauge, strapped to the outside of the left forearm.
pub const GAUGE: Capsule = Capsule::gear(J::ForeArmL, vec3(-0.485, 1.262, -0.015), vec3(-0.530, 1.232, -0.015), 0.062);
/// The two straps below the elbow that hold it: they stand off the sleeve.
pub const ELBOW_STRAPS: Capsule = Capsule::gear(J::ForeArmL, vec3(-0.415, 1.249, 0.012), vec3(-0.475, 1.199, 0.010), 0.106);
/// The coat over the left shoulder blade, and the small of the back, where it bulges over belt and sling: 15 to 30 mm outside the fitted trunk.
pub const COAT_BACK: [Capsule; 4] = [Capsule::gear(J::Chest, vec3(-0.140, 1.340, 0.058), vec3(0.020, 1.340, 0.058), 0.118), Capsule::gear(J::Chest, vec3(-0.140, 1.240, 0.058), vec3(0.020, 1.240, 0.058), 0.118),
    Capsule::gear(J::Spine, vec3(-0.095, 1.112, 0.046), vec3(0.095, 1.112, 0.046), 0.100), Capsule::gear(J::Hips, vec3(-0.100, 1.005, 0.040), vec3(0.100, 1.005, 0.040), 0.096)];
/// Everything outfit 0 wears that moves, ready to simulate and draw: coat hem and survey cape. Build once while loading, before mesh data is dropped.
/// `mesh`: the outfit's nearest skinned mesh. `shoulder`, `waist`: `Datum::cape_pins` and `Datum::tail_pins`. `stand`: palette of a relaxed standing pose.
/// The outfit itself must be built without its stand-ins, `Datum::kit(false, false)`.
pub fn datum(mesh: &MeshData, shoulder: &[Vec3], waist: &[Vec3], stand: &[Mat4]) -> Rig {
    let mut body = fit(mesh, |p| p.z > 0.24 || p.x < -0.165 && (0.80..1.08).contains(&p.y) && p.x > -0.27); body.extend(FIELD_BOOK); body.extend([GAUGE, ELBOW_STRAPS]); body.extend(COAT_BACK);
    Rig::new(vec![coat_hem(waist, &body), survey_cape(shoulder, &body, Some(TRIPOD))], body, stand)
}

/// Waxed survey canvas: heavier than a coat, stiffer than wool, so it hangs in few broad folds.
pub const WAXED: Fabric = Fabric { mass: 0.80, air: 0.18, bend: 24.0, pleat: 40.0, shear: 120.0, damp: 20.0, calm: 60.0, friction: 0.38, gap: 0.017, flutter: 0.16, hem: 1.3 };
pub const IVORY: [u8; 3] = [0xE9, 0xDC, 0xC2]; pub const DEEP: [u8; 3] = [0x26, 0x34, 0x5A]; pub const INK: [u8; 3] = [0x34, 0x46, 0x6F]; pub const CORAL: [u8; 3] = [0xEE, 0x63, 0x45]; pub const BRASS: [u8; 3] = [0xD9, 0x99, 0x3A];
/// How far the wind lifts the hem of the survey cape off its place, metres.
const LIFT: f32 = 0.16;
/// Uneven folds: phase in turns at `u`, five of them, no two the same width.
fn folds(u: f32) -> f32 { 0.10 + u * 5.0 + 0.16 * (u * 9.0 + 0.6).sin() + 0.09 * (u * 17.0).sin() }

/// The survey cape: left shoulder only, hem at mid-thigh, lower right corner cut at 45 degrees. `pins`: left end first, hidden under the coral yoke.
pub fn survey_cape(pins: &[Vec3], body: &[Capsule], over: Option<Over>) -> (Cloth, Look) {
    const HEM_Y: f32 = 0.745; let hem = 1.02f32; // it ends behind the arm: an elbow that swings back passes beside it and does not lift it
    let pins: Arc<Vec<Vec3>> = Arc::new(pins.to_vec()); let top = along(&pins, 0.0).2; let l0 = pins.iter().map(|p| p.y).sum::<f32>() / pins.len().max(1) as f32 - HEM_Y + 0.030;
    let len = move |u: f32| l0 - (0.17 - (1.0 - u) * hem).max(0.0); let cut = sector(top, hem, l0, vec3(-0.08, 1.36, 0.24), len);
    let pn = Panel::new(25, 9, cut, |u, v| {
        let (t, _, _) = along(&pins, u); let l = len(u) * v; let open = smoothstep(0.0, 0.55, v); let own = 0.75 + 0.45 * (folds(u).floor() * 2.3 + 0.8).sin().abs(); let wave = (folds(u) * TAU).sin() * own;
        let out = Vec3::Z;
        let x = lerp(t.x, lerp(-0.265, 0.165, u.powf(0.92)), v.powf(0.8)); let back = t.z.max(0.165) + 0.035 + 0.045 * v; let p = vec3(x, t.y - l * 0.985, lerp(t.z, back, smoothstep(0.0, 0.4, v))) + out * (0.030 * wave * open); let p = over.map_or(p, |o| p.with_z(p.z.min((o.limit(p) - 0.012).max(0.12)))); let p = clear(body, p, 0.014, ARMS);
        // how far wind may lift it: it lies on the shoulder blades, stands off about 30 degrees at the hem, and the folds stay in it
        let lift = LIFT * smoothstep(0.30, 1.0, v) * (1.0 + 0.28 * wave) + 0.016 + 0.02 * v;
        let front = over.map_or(lift, |o| (o.limit(p) - 0.006 - p.z).clamp(0.004, lift));
        let follow = if v == 0.0 { Follow::mix(J::Chest as usize, J::UpArmL as usize, 0.30 * smoothstep(0.46, 0.0, u)) } else { Follow::mix(J::Chest as usize, STEADY, smoothstep(0.0, 0.6, v)) };
        Node { pose: p, out, follow, pin: v == 0.0, back: 0.03 + 0.37 * v, front, side: (0.03 + 0.15 * v) * lerp(1.0, 0.35, u), open: lerp(0.35, 1.0, v) }
    });
    let mut look = Look { thick: 0.0105, hem: 0.028, ..Look::plain(Mat::Fabric, IVORY, DEEP) }; look.quads = [4, 2];
    // the free edge on the right is a ranging rod: coral blocks, one decimetre apart
    let e = len(1.0); let n = (e / 0.10) as usize; for k in (0..n).step_by(2) { let (a, b) = ((k as f32 * 0.10 + 0.03) / e, (k as f32 * 0.10 + 0.13) / e); look.trims.push(Trim::Strip { panel: 0, path: (0..=8).map(|i| vec2(0.982, lerp(a, b.min(0.985), i as f32 / 8.0))).collect(), width: 0.024, lift: 0.0016, mat: Mat::Fabric, col: CORAL }) }
    // double seam 15 mm inside the hem
    for d in [0.015f32, 0.023] { look.trims.push(Trim::Strip { panel: 0, path: (2..=126).map(|i| { let u = i as f32 / 128.0; vec2(u, 1.0 - d / len(u)) }).collect(), width: 0.0028, lift: 0.0011, mat: Mat::Fabric, col: [0xB4, 0xA0, 0x7C] }) }
    let eye = || { let p: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; vec3(a.cos() * 0.0095, a.sin() * 0.0095, 0.0015) }).collect(); tube(&p, &[0.0032], 8).paint(Mat::MetalBare, BRASS) }; for u in [0.86, 0.905, 0.95] { look.trims.push(Trim::Stud { panel: 0, at: vec2(u, 1.0 - 0.045 / len(u)), mesh: eye() }) }
    (Cloth { name: "cloth/survey_cape".into(), fabric: WAXED, panels: vec![pn], layer: 2, touch: !0, lift: 0.0, web: false }, look)
}
/// The free part of the short coat: one piece round the waist, closed in front, split at the centre back.
/// `waist`: closed line starting and ending at the front centre, going round the character's right first.
pub fn coat_hem(waist: &[Vec3], body: &[Capsule]) -> (Cloth, Look) {
    const HEM_Y: f32 = 0.865; let n = waist.len().max(3) - 1; let line: Arc<Vec<Vec3>> = Arc::new((0..=n).map(|i| waist[(n / 2 + i) % n]).collect()); let top = along(&line, 0.0).2; let y = line[0].y; let len = y - HEM_Y + 0.006;
    let cut = sector(top, top * 1.75, len, vec3(0.0, 1.03, 0.0), move |_| len); let front = vec3(0.0, 0.0, -1.0);
    let pn = Panel::new(41, 5, cut, |u, v| { let (t, _, _) = along(&line, u); let out = vec3(t.x, 0.0, t.z).normalize_or(Vec3::Z); let wave = (u * 7.0 * TAU + 0.8 * (u * 13.0).sin()).sin(); let p = t - Vec3::Y * (len * v * 0.985) + out * (0.030 * v + 0.010 * wave * v); let pin = v < 0.10; let p = if pin { p } else { clear(body, p, 0.011, ARMS | GEAR) }; let leg = if p.x < 0.0 { J::ThighL } else { J::ThighR } as usize; let ahead = out.dot(front).max(0.0);
        // where the cape lies on it, behind and on the left, the hem stays flat; elsewhere it flies as it likes
        let covered = smoothstep(0.35, 0.85, out.z) * smoothstep(0.17, 0.10, p.x); let free = lerp(0.16, 0.030 + 0.015 * v, covered);
        Node { pose: p, out, follow: if pin { Follow::one(J::Hips as usize) } else { Follow::mix(J::Hips as usize, leg, smoothstep(0.00, 0.13, p.x.abs()) * (0.25 + 0.65 * ahead) * v.sqrt()) }, pin, back: 0.012 + 0.07 * v * (1.0 - 0.5 * ahead), front: free, side: 0.05 + 0.10 * v, open: lerp(0.3, 0.8, v) } });
    let mut look = Look { thick: 0.0085, hem: 0.024, ..Look::plain(Mat::Fabric, INK, CORAL) }; look.quads = [3, 2];
    look.trims.push(Trim::Strip { panel: 0, path: (1..=159).map(|i| vec2(i as f32 / 160.0, 0.905)).collect(), width: 0.0026, lift: 0.0010, mat: Mat::Fabric, col: [0x7C, 0x8C, 0xB4] });
    (Cloth { name: "cloth/coat_hem".into(), fabric: Fabric { gap: 0.010, friction: 0.10, ..Fabric::CANVAS }, panels: vec![pn], layer: 1, touch: TRUNK | LEGS, lift: 0.0, web: true }, look)
}
