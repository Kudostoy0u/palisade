//! BELLCANOPY: a bell sewn from eight padded gores. It has what a bell has and a parachute has not: a timber headstock on a brass crown, a shoulder, a
//! narrow waist, a lip that flares into a heavy scalloped rim with a brass band, and a clapper on a rope that swings inside. Our own design.
//! Opening: a closed, twisted bud on the crown grows to full height, then the gores snap outward one after the other round the rim.
use super::common::*;
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const GORES: usize = 8;
const NAMES: [&str; GORES + 4] = ["gear/glider_bellcanopy_gore_0", "gear/glider_bellcanopy_gore_1", "gear/glider_bellcanopy_gore_2", "gear/glider_bellcanopy_gore_3", "gear/glider_bellcanopy_gore_4", "gear/glider_bellcanopy_gore_5", "gear/glider_bellcanopy_gore_6", "gear/glider_bellcanopy_gore_7", "gear/glider_bellcanopy_crown", "gear/glider_bellcanopy_clapper", "gear/glider_bellcanopy_lines", "gear/glider_bellcanopy_bar"];
pub const GLIDER: Glider = Glider { name: "bellcanopy", whole: "gear/glider_bellcanopy", pieces: &NAMES, build, pose };
pub fn entries() -> Vec<Entry> { vec![entry!("gear/glider_bellcanopy"), entry!(NAMES[0]), entry!(NAMES[1]), entry!(NAMES[2]), entry!(NAMES[3]), entry!(NAMES[4]), entry!(NAMES[5]), entry!(NAMES[6]), entry!(NAMES[7]), entry!(NAMES[8]), entry!(NAMES[9]), entry!(NAMES[10]), entry!(NAMES[11])] }

// ---------- paints (the baker recognises them by colour) ----------
pub const PLUM: Pt = pt(Mat::Fabric, 0x5C2039, 0.0); pub const GOLD: Pt = pt(Mat::Fabric, 0xD79A32, 0.0); pub const LINING: Pt = pt(Mat::Fabric, 0xC98F6C, 0.0); pub const MEND: Pt = pt(Mat::Fabric, 0x4D5468, 0.0);
/// Padded hem and seam tapes; ropes and their splices; loose ends of the straps.
pub const HEM: Pt = pt(Mat::Fabric, 0x33303C, 0.0); pub const TAPE: Pt = pt(Mat::Fabric, 0x34162B, 0.0); pub const ROPE: Pt = pt(Mat::Fabric, 0xDCCBA2, 0.0); pub const TARRED: Pt = pt(Mat::Fabric, 0x8A6B45, 0.0); pub const TAIL: Pt = pt(Mat::Fabric, 0xD08F2C, 0.0);
pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.40); pub const OAK: Pt = pt(Mat::WoodPainted, 0x8C6242, 0.24); pub const RIB: Pt = pt(Mat::WoodPainted, 0xB98A5A, 0.22); pub const IRON: Pt = pt(Mat::GunMetal, 0x4B535E, 0.30);
const COLLAR: Pt = pt(Mat::Leather, 0x5A2F38, 0.2);
const BAR: Bar = Bar { ring: BRASS, strap: pt(Mat::Fabric, 0x3E2A44, 0.0), tail: TAIL, buckle: BRASS, bar: OAK, grip: COLLAR, cap: BRASS };

// ---------- the bell ----------
/// Half axes of the rim, across and along the flight: a round one would hide too much of the ground. Height of the crown and of the rim's seams.
pub const HALF_X: f32 = 1.35; pub const HALF_Z: f32 = 0.70; pub const TOP: f32 = 2.58; pub const RIM: f32 = 1.52;
/// The bell is modelled upright over the hands. It flies ahead of them, its crown leaning into the pull of the lines: so the player looks out under its raised
/// rear edge, ahead and down at his landing place, and sees the lining and the clapper.
fn set() -> Mat4 { Mat4::from_translation(vec3(0.0, RIM, -0.60)) * Mat4::from_rotation_x(-0.17) * Mat4::from_translation(vec3(0.0, -RIM, 0.0)) }
/// A point of the finished glider in the upright bell's space.
pub fn local(p: Vec3) -> Vec3 { set().inverse().transform_point3(p) }
fn placed(a: Asm) -> Asm { let mut b = Asm::default(); b.0.append(&a.0.transform(set())); b }
/// Profile from the crown to the rim: radius as a share of the rim's, height as a share of the bell's.
const PROFILE: [(f32, f32); 9] = [(0.13, 1.0), (0.285, 0.972), (0.415, 0.885), (0.478, 0.745), (0.492, 0.575), (0.520, 0.400), (0.605, 0.225), (0.770, 0.088), (1.0, 0.0)];
/// Radius (share) and height (metres) at `t`, 0 crown .. 1 rim.
pub fn profile(t: f32) -> (f32, f32) { let n = PROFILE.len() - 1; let x = saturate(t) * n as f32; let i = (x as usize).min(n - 1); let f = x - i as f32; let g = |k: i32| PROFILE[(i as i32 + k).clamp(0, n as i32) as usize]; let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
    let h = |a: f32, b: f32, c: f32, d: f32| b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a))); (h(a.0, b.0, c.0, d.0), lerp(RIM, TOP, h(a.1, b.1, c.1, d.1))) }
/// The seams do not stand symmetrically behind the crown: turned by this much.
pub const TWIST: f32 = -0.20;
/// Direction of place `w` 0..1 in gore `i`: 0 is straight behind, +90 degrees to the right.
fn round(i: usize, w: f32) -> f32 { TWIST + (i as f32 + w) / GORES as f32 * TAU }
/// Point of the outer cloth: gore `i`, `w` 0..1 across, `t` 0 crown .. 1 rim. The gores swell between their seams and hang in scallops at the rim.
pub fn skin_at(i: usize, w: f32, t: f32) -> Vec3 { hull_at(i, w, t, 0.22 * (1.0 - smoothstep(0.80, 0.90, t))) }
/// The same with the two quilted channels drawn in by `pinch`: brass, cords and rim lie over them without following.
fn hull_at(i: usize, w: f32, t: f32, pinch: f32) -> Vec3 {
    let (r, y) = profile(t); let a = round(i, w); let bow = (w.clamp(0.0, 1.0) * PI).sin().max(0.0); let quilt = 1.0 - pinch * ((-((w - 1.0 / 3.0) / 0.06).powi(2)).exp() + (-((w - 2.0 / 3.0) / 0.06).powi(2)).exp()); let swell = quilt * bow.powf(0.62) * (0.018 + 0.075 * smoothstep(0.05, 0.36, t) - 0.028 * smoothstep(0.38, 0.62, t) + 0.040 * smoothstep(0.70, 1.0, t)); let lip = smoothstep(0.80, 1.0, t);
    vec3(a.sin() * (HALF_X * r + swell), y - 0.095 * bow.powf(0.8) * lip + 0.30 * swell * (1.0 - smoothstep(0.0, 0.35, t)), a.cos() * (HALF_Z * r + swell))
}
/// Outward direction of the cloth inside gore `i`.
fn out_at(i: usize, w: f32, t: f32) -> Vec3 { let (w, t) = (w.clamp(0.04, 0.96), t.clamp(0.02, 0.97)); let n = (skin_at(i, w + 0.03, t) - skin_at(i, w - 0.03, t)).cross(skin_at(i, w, t + 0.02) - skin_at(i, w, t - 0.02)).normalize_or(Vec3::Y); let a = round(i, w); if n.dot(vec3(a.sin(), 0.6, a.cos())) < 0.0 { -n } else { n } }
/// Point `d` above the cloth. On the seams both neighbours use the mean of their directions, so that brass and cords of two gores meet.
fn off(i: usize, w: f32, t: f32, d: f32) -> Vec3 { let n = if w < 1e-3 { out_at(i, 0.04, t) + out_at((i + GORES - 1) % GORES, 0.96, t) } else if w > 0.999 { out_at(i, 0.96, t) + out_at((i + 1) % GORES, 0.04, t) } else { out_at(i, w, t) }; skin_at(i, w, t) + n.normalize_or(Vec3::Y) * d }
fn over(i: usize, w: f32, t: f32, d: f32) -> Vec3 { off(i, w, t, d) - skin_at(i, w, t) + hull_at(i, w, t, 0.0) }
/// The brass band lies between these two; rivets in every gore's part of it.
pub const BAND: (f32, f32) = (0.880, 0.978); const RIVETS: usize = 5;
/// For the baker, a point of the brass band in the upright bell's space: place across the band 0 upper edge .. 1 lower edge, the band's width there in metres,
/// distance to the nearest rivet in metres.
pub fn band(p: Vec3) -> (f32, f32, f32) {
    let g = (((p.x / HALF_X).atan2(p.z / HALF_Z) - TWIST) / TAU).rem_euclid(1.0) * GORES as f32; let (i, w) = ((g as usize).min(GORES - 1), g.fract()); let (a, b) = (over(i, w, BAND.0, 0.016), over(i, w, BAND.1, 0.016)); let d = b - a; let wide = d.length();
    let near = (0..RIVETS).map(|k| over(i, (k as f32 + 0.5) / RIVETS as f32, (BAND.0 + BAND.1) * 0.5, 0.019).distance(p)).fold(f32::MAX, f32::min); ((p - a).dot(d) / d.length_squared().max(1e-6), wide, near)
}
/// The golden gore, left behind the crown, and the one with the mend.
const GOLDEN: usize = 7; const MENDED: usize = 1;
fn gore(i: usize) -> Asm {
    let mut a = Asm::default(); let c = round(i, 0.5); let out = vec3(c.sin(), 0.6, c.cos()); let (nu, nv) = (9, 14);
    a.add(patch(&grid(nu, nv, |w, t| skin_at(i, w, t)), 50.0, |_| out).pt(if i == GOLDEN { GOLD } else { PLUM }));
    a.add(patch(&grid(6, 10, |w, t| off(i, w, t, -0.012)), 50.0, |_| -out).pt(LINING));
    // tape on the seam, a bent rib under it: both belong to the gore on their right
    let s = round(i, 0.0); let side = vec3(s.cos(), 0.0, -s.sin()); let away = vec3(s.sin(), 0.35, s.cos());
    let seam: Vec<Vec3> = (0..=12).map(|k| skin_at(i, 0.0, 0.02 + 0.96 * k as f32 / 12.0) + away * 0.006).collect(); a.add(strap(&seam, side, 0.038, 0.012).pt(TAPE));
    let rib: Vec<Vec3> = (0..=10).map(|k| skin_at(i, 0.0, 0.05 + 0.93 * k as f32 / 10.0) - away * 0.020).collect(); a.add(strap(&rib, side, 0.030, 0.018).pt(RIB));
    // brass: the broad band above the rim, and two mouldings where a cast bell has them
    a.add(cloth(&grid(12, 2, |w, v| over(i, w, lerp(BAND.0, BAND.1, v), 0.014 + 0.005 * (v * PI).sin())), 0.014, out).pt(BRASS));
    for (t, r) in [(0.355f32, 0.0125f32), (0.690, 0.0155)] { a.add(tube(&(0..=nu).map(|k| over(i, k as f32 / nu as f32, t, 0.010)).collect::<Vec<_>>(), &[r], 5).pt(BRASS)); }
    // the padded rim
    a.add(tube(&(0..=12).map(|k| skin_at(i, k as f32 / 12.0, 1.0)).collect::<Vec<_>>(), &[0.031], 6).pt(HEM));
    // where two scallops meet: a brass shackle plate over the rim, with the eye for the line below
    a.add(block(0.072, 0.082, 0.078, 0.008).ry(s).at(skin_at(i, 0.0, 1.0) + vec3(s.sin(), 0.0, s.cos()) * 0.004).pt(BRASS));
    if i == MENDED {
        let at = |u: f32, v: f32, d: f32| off(i, lerp(0.20, 0.60, u) + 0.05 * v, lerp(0.44, 0.60, v) + 0.020 * u, d); a.add(cloth(&grid(4, 4, |u, v| at(u, v, 0.009)), 0.009, out).pt(MEND));
        // sewn on by hand: big uneven stitches over its edge
        for k in 0..14 { let t = (k as f32 + 0.5) / 14.0 * 4.0; let (e, f) = (t as i32, t.fract()); let (p, q) = match e { 0 => (vec2(f, 0.10), vec2(f + 0.05, -0.09)), 1 => (vec2(0.92, f), vec2(1.07, f + 0.05)), 2 => (vec2(1.0 - f, 0.90), vec2(0.95 - f, 1.09)), _ => (vec2(0.08, 1.0 - f), vec2(-0.07, 0.95 - f)) }; a.add(tube(&[at(p.x, p.y, 0.012), at(q.x, q.y, 0.004)], &[0.0050], 4).pt(ROPE)); }
    }
    a
}

// ---------- crown, clapper, lines ----------
fn crown() -> Asm {
    let mut a = Asm::default();
    a.add(turn(&[(0.0, -0.020), (0.200, -0.020), (0.226, -0.004), (0.222, 0.016), (0.190, 0.030), (0.150, 0.034), (0.132, 0.056), (0.0, 0.060)], 0.004, 24).at(Vec3::Y * TOP).pt(BRASS));
    // cannons: the four loops that hold a bell to its headstock
    for s in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { a.add(tube(&spline(&[vec3(0.060 * s, TOP + 0.045, 0.080 * z), vec3(0.092 * s, TOP + 0.100, 0.088 * z), vec3(0.075 * s, TOP + 0.150, 0.064 * z), vec3(0.030 * s, TOP + 0.160, 0.040 * z)], 3), &[0.019], 7).pt(BRASS)); } }
    // headstock of oak, arched, with two brass straps and iron gudgeons at the ends; the left end is cut off square where it once split, and bound with rope
    let o = pts(&[(-0.400, 0.105), (0.350, 0.105), (0.470, 0.128), (0.480, 0.178), (0.330, 0.232), (0.110, 0.262), (-0.110, 0.262), (-0.330, 0.232), (-0.400, 0.210)]); a.add(slab(&o, &[], 0.130, 0.010).at(Vec3::Y * TOP).pt(OAK));
    for x in [-0.215f32, 0.215] { a.add(block(0.052, 0.166, 0.150, 0.006).rz(-x * 0.55).at(vec3(x, TOP + 0.176, 0.0)).pt(BRASS)); for y in [0.130f32, 0.215] { a.add(screw(0.012).rx(FRAC_PI_2).at(vec3(x, TOP + y, 0.076)).pt(IRON)); } }
    a.add(rod(0.026, 0.075, 0.004, 10).right().at(vec3(0.476, TOP + 0.152, 0.0)).pt(IRON)); a.add(rod(0.026, 0.060, 0.004, 10).right().at(vec3(-0.455, TOP + 0.157, 0.0)).pt(IRON)); a.add(lashing(vec3(-0.345, TOP + 0.165, 0.0), Vec3::X, 0.092, 4, 0.0075).pt(ROPE));
    a
}
/// Where the clapper hangs. It hangs plumb, whatever the bell does.
fn pivot() -> Vec3 { set().transform_point3(Vec3::Y * (TOP - 0.04)) }
fn clapper() -> Asm {
    let mut a = Asm::default(); let p = pivot(); let at = |y: f32| vec3(p.x, y, p.z); a.add(tube(&[p, at(2.05), at(1.54)], &[0.016], 7).pt(ROPE)); a.add(torus(0.030, 0.009, 10, 5).rx(FRAC_PI_2).at(p).pt(IRON));
    a.add(turn(&[(0.0, 0.0), (0.024, 0.004), (0.030, 0.030), (0.026, 0.056), (0.060, 0.078), (0.088, 0.120), (0.092, 0.150), (0.078, 0.190), (0.044, 0.222), (0.030, 0.262), (0.034, 0.290), (0.022, 0.300), (0.0, 0.300)], 0.0, 16).at(at(1.300)).pt(BRASS)); a.add(lashing(at(1.630), Vec3::Y, 0.016, 5, 0.0060).pt(TARRED)); a
}
/// The eye under the seam on the left of gore `i`.
fn eye(i: usize) -> Vec3 { set().transform_point3(skin_at(i, 0.0, 1.0) - Vec3::Y * 0.055) }
fn lines() -> Asm { let mut a = Asm::default(); for i in 0..GORES { let p = eye(i); line(&mut a, p, 0.0056, ROPE, TARRED); a.add(torus(0.017, 0.0050, 9, 5).rx(FRAC_PI_2).ry(round(i, 0.0)).at(p + Vec3::Y * 0.006).pt(BRASS)); } a }
fn grips() -> Asm { let mut a = Asm::default(); bar(&mut a, &BAR); a }
fn build() -> Vec<Asm> { let mut v: Vec<Asm> = (0..GORES).map(|i| placed(gore(i))).collect(); v.extend([placed(crown()), clapper(), lines(), grips()]); v }

// ---------- movement ----------
/// Point the folded bell shrinks to, so that it stands on the ring; its size there.
const HEART: Vec3 = Vec3::ZERO; const BUD: f32 = 0.24;
/// Order in which the gores snap out: round the rim, starting with the golden one.
fn turn_of(i: usize) -> f32 { ((i + GORES - GOLDEN) % GORES) as f32 / GORES as f32 }
/// How far gore `i` has snapped out: 0 closed .. 1 open, more while it overshoots.
fn snap(i: usize, f: &Flight) -> f32 { let s = turn_of(i); f.stage(0.60 + 0.24 * s, 0.76 + 0.24 * s) }
/// Share of the open radius at `snap`.
fn spread(snap: f32) -> f32 { lerp(0.30, 1.0, snap.min(1.0)) + 0.9 * (snap - 1.0).max(0.0) }
fn pose(i: usize, f: &Flight) -> Mat4 {
    if i == GORES + 3 { return Mat4::IDENTITY }
    // a bud no longer than an arm, then the closed bell at full height
    let k = lerp(BUD, 1.0, f.stage(0.42, 0.68)); let all = gather(HEART, Vec3::splat(k)); let set = set(); let sway = hinge(vec3(0.0, RIM, 0.0), Vec3::Z, 0.012 * f.flutter(1.3, 0.1)); let bell = |own: Mat4| all * set * sway * own * set.inverse();
    if i == GORES { return bell(Mat4::IDENTITY) }
    if i == GORES + 1 { let p = pivot(); let swing = 0.20 * f.bank + 0.10 * f.flutter(1.1, 0.4) * f.stage(0.8, 1.0).min(1.0); return all * hinge(p, Vec3::Z, -swing.clamp(-0.26, 0.26)) * hinge(p, Vec3::X, (0.10 * f.brake + 0.06 * f.flutter(0.9, 0.0)).clamp(-0.18, 0.18)) }
    if i == GORES + 2 { // the lines hold the ring below and the rim above, however far that is open: one matrix that moves the middle of the rim and its two directions
        let mean = (0..GORES).map(|g| snap(g, f)).sum::<f32>() / GORES as f32; let wide = Mat4::from_rotation_y(0.95 * (1.0 - mean.min(1.0))) * Mat4::from_scale(Vec3::splat(spread(mean))); let mid = set.transform_point3(Vec3::Y * (RIM - 0.055));
        let from = Mat3::from_cols(set.transform_vector3(Vec3::X), mid - HUB, set.transform_vector3(Vec3::Z)); let to = Mat3::from_cols(k * set.transform_vector3(wide.transform_vector3(Vec3::X)), all.transform_point3(mid) - HUB, k * set.transform_vector3(wide.transform_vector3(Vec3::Z)));
        return Mat4::from_translation(HUB) * Mat4::from_mat3(to * from.inverse()) * Mat4::from_translation(-HUB) }
    // the cloth breathes, every gore a little later than its neighbour; brake opens the bell, the outer side fills in a turn
    let snap = snap(i, f); let shut = 1.0 - snap.min(1.0); let more = (snap - 1.0).max(0.0); let a = round(i, 0.5); let r = spread(snap) + 0.010 * f.flutter(2.6, i as f32 * 0.37) + 0.035 * f.brake + 0.020 * f.bank * a.sin();
    bell(Mat4::from_rotation_y(0.95 * shut) * gather(vec3(0.0, TOP, 0.0), vec3(r, 1.0 + 0.10 * shut - 0.25 * more, r)))
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn a_bell_with_a_waist_that_opens_gore_by_gore() {
        let (r, y): (Vec<f32>, Vec<f32>) = (0..=20).map(|i| profile(i as f32 / 20.0)).unzip(); assert!(r[20] > 1.5 * r[10] && r[11] <= r[8] + 0.03 && y.windows(2).all(|w| w[1] < w[0] + 1e-3), "{r:?} {y:?}");
        let rim = |i: usize, open: f32| { let p = skin_at(i, 0.5, 1.0); let q = vec3(0.0, p.y, 0.0); let m = GLIDER.at(i, &Flight::opening(open)) * set(); m.transform_point3(p).distance(m.transform_point3(q)) / p.distance(q) };
        for i in 0..GORES { assert!(rim(i, 0.3) < 0.12 && rim(i, 1.12) > 1.02, "{i}: {} {}", rim(i, 0.3), rim(i, 1.12)); } assert!(rim(GOLDEN, 0.78) > 0.95 && rim((GOLDEN + 7) % 8, 0.78) < 0.45);
        // the clapper stays inside, the lines stay tied to ring and rim
        for b in [-1.0, 1.0] { let p = GLIDER.at(GORES + 1, &Flight { bank: b, ..Flight::REST }).transform_point3(pivot() - Vec3::Y * 0.95); assert!(p.x.abs() < 0.45); }
        for open in [0.0, 0.45, 0.6, 0.75, 1.0, 1.12] { let f = Flight::opening(open); let m = GLIDER.at(GORES + 2, &f); assert!(m.transform_point3(HUB).distance(HUB) < 1e-3); let gap = (0..GORES).map(|i| m.transform_point3(eye(i)).distance(GLIDER.at(i, &f).transform_point3(eye(i)))).sum::<f32>() / GORES as f32; assert!(gap < 0.36, "{open}: {gap}"); }
    }
}
