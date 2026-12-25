//! VANEWHEEL: two sheet-metal wheels of old farm wind pumps, side by side on the axle housings of one cast gearbox. The pump's own tail stands behind it
//! and steers. One vane is cut out of an old red plate, others are painted amber, and an oil can hangs under the left arm. Our own design.
//! Opening: the wheels stand face to face with the tail between them, swing out and down, the tail drops, then they spin up, one against the other.
use super::common::*;
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const BOX: &str = "gear/glider_vanewheel_box"; const ARM_L: &str = "gear/glider_vanewheel_arm_l"; const ARM_R: &str = "gear/glider_vanewheel_arm_r"; const WHEEL_L: &str = "gear/glider_vanewheel_wheel_l"; const WHEEL_R: &str = "gear/glider_vanewheel_wheel_r"; const TAIL: &str = "gear/glider_vanewheel_tail"; const CAN: &str = "gear/glider_vanewheel_can"; const LINES: &str = "gear/glider_vanewheel_lines"; const GRIPS: &str = "gear/glider_vanewheel_bar";
pub const GLIDER: Glider = Glider { name: "vanewheel", whole: "gear/glider_vanewheel", pieces: &[BOX, ARM_L, ARM_R, WHEEL_L, WHEEL_R, TAIL, CAN, LINES, GRIPS], build, pose };
pub fn entries() -> Vec<Entry> { vec![entry!("gear/glider_vanewheel"), entry!(BOX), entry!(ARM_L), entry!(ARM_R), entry!(WHEEL_L), entry!(WHEEL_R), entry!(TAIL), entry!(CAN), entry!(LINES), entry!(GRIPS)] }

// ---------- paints (the baker recognises them by colour) ----------
/// Galvanised sheet of three ages.
pub const ZINC: Pt = pt(Mat::MetalBare, 0x99A1A2, 0.25); pub const ZINC_D: Pt = pt(Mat::MetalBare, 0x757E83, 0.25); pub const ZINC_L: Pt = pt(Mat::MetalBare, 0xBEC2BE, 0.25);
/// Painted sheet: amber vanes, the vane cut out of an old red plate, the cream tail, the ember covers.
pub const AMBER: Pt = pt(Mat::MetalPainted, 0xDD9A34, 0.22); pub const PLATE: Pt = pt(Mat::MetalPainted, 0xE8674A, 0.22); pub const CREAM: Pt = pt(Mat::MetalPainted, 0xE9DDC3, 0.22); pub const EMBER: Pt = pt(Mat::MetalPainted, 0xA9432B, 0.24);
/// Forged iron (hoops, spokes, frame) and rough cast iron (gearbox, housings, hubs).
pub const IRON: Pt = pt(Mat::GunMetal, 0x3F4650, 0.30); pub const CAST: Pt = pt(Mat::GunMetal, 0x5F6166, 0.30);
pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.40); pub const COPPER: Pt = pt(Mat::MetalBare, 0xB4663C, 0.40); pub const STEEL: Pt = pt(Mat::MetalBare, 0xC9C8C2, 0.40);
pub const ROPE: Pt = pt(Mat::Fabric, 0xD2C096, 0.0); pub const TARRED: Pt = pt(Mat::Fabric, 0x6B5038, 0.0);
const BAR: Bar = Bar { ring: IRON, strap: pt(Mat::Fabric, 0x3B3134, 0.0), tail: pt(Mat::Fabric, 0xD9862F, 0.0), buckle: BRASS, bar: STEEL.hue(0x6F757C), grip: pt(Mat::Leather, 0x6B3F2B, 0.2), cap: EMBER };

// ---------- the wheels ----------
pub const VANES: usize = 10; const STEP: f32 = TAU / VANES as f32;
/// Outer radius of the hoop, reach and root of the vanes, radius of the inner hoop that carries them.
const RIM: f32 = 0.785; pub const REACH: f32 = 0.752; const ROOT: f32 = 0.235; const INNER: f32 = 0.330;
/// Middle of the right wheel, and how it lies: tilted back towards the player, the outer side a little high.
const HEAD: Vec3 = Vec3::new(1.066, 1.786, -0.14); const TILT: f32 = 0.52; const ROLL: f32 = 0.085;
/// Middle and turn of a wheel: its axis is local +Y. `side` -1 left, 1 right.
pub fn seat(side: f32) -> (Vec3, Quat) { (flip(HEAD, side), Quat::from_rotation_z(ROLL * side) * Quat::from_rotation_x(TILT)) }
fn flip(p: Vec3, side: f32) -> Vec3 { vec3(p.x * side, p.y, p.z) }
/// Width of the sheet at radius `r`, and which part of it lies before the spoke.
pub fn chord(r: f32) -> f32 { lerp(0.125, 0.315, saturate((r - ROOT) / (REACH - ROOT)).powf(0.85)) } pub const AHEAD: f32 = 0.36;
/// Pitch of the sheet at radius `r`: steep at the hub, flat at the hoop. That is the twist.
fn pitch(r: f32) -> f32 { lerp(0.78, 0.22, saturate((r - ROOT) / (REACH - ROOT)).powf(0.8)) }
/// Directions of vane `i`: along the spoke and across it, against the turning. The two wheels are mirror images.
fn spoke(i: f32, side: f32) -> (Vec3, Vec3) { let (s, c) = (i * STEP).sin_cos(); (vec3(c, 0.0, s), vec3(-s, 0.0, c) * side) }
/// Point of vane `i` in the wheel: `u` 0 root .. 1 hoop, `v` 0 leading .. 1 trailing edge. The trailing corner of every sheet is clipped wide, the leading one
/// a little: both stand off the plane of the hoop and would else reach over it from most sides.
fn vane(i: usize, side: f32, u: f32, v: f32) -> Vec3 {
    let odd = ((i * 7 + if side > 0.0 { 3 } else { 0 }) % 5) as f32 / 4.0 - 0.5; let r = lerp(ROOT, REACH - 0.105 * saturate((v - 0.64) / 0.36) - 0.030 * saturate((0.25 - v) / 0.25), u); let w = chord(r); let a = pitch(r) + 0.06 * odd; let x = (v - AHEAD) * w; let (e, t) = spoke(i as f32 + 0.05 * odd, side);
    let hollow = 0.15 * w * (1.0 - (2.0 * v - 1.0).powi(2)); let mut y = x * a.sin() + hollow * a.cos() - 0.10 * w; let x = x * a.cos() - hollow * a.sin() * 0.5;
    if i == 4 && side < 0.0 { y -= 0.075 * smoothstep(0.62, 1.0, u) * smoothstep(0.45, 1.0, v) } // she once met a gatepost
    e * (r * r - x * x).max(0.0).sqrt() + t * x + Vec3::Y * y
}
/// Where a point of the glider lies on a wheel: side, number of the vane, radius, metres across its spoke (positive = trailing). For the painter.
pub fn vane_at(p: Vec3) -> (f32, usize, f32, f32) { let side = if p.x < 0.0 { -1.0 } else { 1.0 }; let (c, q) = seat(side); let l = q.inverse() * (p - c); let r = l.x.hypot(l.z); let a = l.z.atan2(l.x) / STEP; let i = a.round(); (side, i.rem_euclid(VANES as f32) as usize % VANES, r, (a - i) * STEP * r * side) }
/// Paint of the ten sheets: left and right differ, so the spinning accents never line up.
pub const SHEETS: [[Pt; VANES]; 2] = [[ZINC, ZINC_L, AMBER, ZINC, ZINC_D, ZINC_L, ZINC, AMBER, ZINC_D, ZINC], [ZINC_D, AMBER, ZINC, ZINC_L, ZINC, PLATE, ZINC, ZINC_D, ZINC_L, ZINC]];
/// Ring about +Y with the given section (radius, height), inner lower corner first.
fn hoop(o: &[(f32, f32)], segs: u32) -> MeshData { let mut o = o.to_vec(); o.push(o[0]); turn(&o, 0.0, segs) }
fn wheel(side: f32) -> Asm {
    let mut a = Asm::default();
    for i in 0..VANES { let (e, t) = spoke(i as f32, side);
        a.add(cloth(&grid(4, 5, |v, u| vane(i, side, u, v)), 0.0065, Vec3::Y).pt(SHEETS[(side > 0.0) as usize][i]));
        // round spoke under the sheet, a lug on the hoop with its nut outside
        a.add(tube(&[e * 0.085 - Vec3::Y * 0.030, e * INNER - Vec3::Y * 0.024, e * (RIM - 0.012) - Vec3::Y * 0.016], &[0.0115, 0.0100, 0.0085], 6).pt(IRON));
        let lie = Quat::from_mat3(&Mat3::from_cols(t * side, Vec3::Y, -e)); a.add(block(0.052, 0.012, 0.050, 0.0).rot(lie).at(e * (RIM - 0.034) + t * 0.004 - Vec3::Y * 0.002).pt(IRON));
        a.add(rod(0.0105, 0.011, 0.0, 6).rot(Quat::from_rotation_arc(Vec3::Y, e)).at(e * (RIM - 0.002)).pt(STEEL.hue(0x8B9094))); }
    // the outer hoop: broad flat iron with a rolled lip; the inner hoop under the sheets
    a.add(hoop(&[(RIM - 0.012, -0.030), (RIM, -0.030), (RIM, 0.020), (RIM + 0.006, 0.031), (RIM - 0.024, 0.031), (RIM - 0.012, 0.018)], 60).pt(IRON)); a.add(hoop(&[(INNER - 0.014, -0.040), (INNER + 0.014, -0.040), (INNER + 0.014, -0.026), (INNER - 0.014, -0.026)], 26).pt(IRON));
    // five long stays over every second gap: from the nose down to the hoop, as on every wind wheel
    for i in 0..VANES / 2 { let (e, _) = spoke(i as f32 * 2.0 + 0.60, side); let (p, q) = (e * 0.062 + Vec3::Y * 0.088, e * (RIM - 0.010) + Vec3::Y * 0.020); a.add(tube(&[p, q], &[0.0062], 5).pt(IRON)); a.add(tube(&[p.lerp(q, 0.44), p.lerp(q, 0.52)], &[0.0125], 6).pt(BRASS)); }
    // hub: rear flange, barrel, front flange; grease cap with a nipple; shaft down into the housing
    a.add(turn(&[(0.0, -0.046), (0.108, -0.046), (0.112, -0.020), (0.066, -0.012), (0.054, 0.010), (0.054, 0.056), (0.078, 0.066), (0.078, 0.094), (0.0, 0.094)], 0.0, 18).pt(CAST)); a.add(turn(&[(0.050, 0.092), (0.056, 0.100), (0.056, 0.122), (0.046, 0.142), (0.022, 0.154), (0.0, 0.156)], 0.0, 14).pt(EMBER)); a.add(turn(&[(0.0, 0.150), (0.013, 0.150), (0.013, 0.162), (0.007, 0.164), (0.008, 0.174), (0.0, 0.178)], 0.0, 8).pt(BRASS));
    a.add(rod(0.030, 0.062, 0.0, 12).at(Vec3::Y * -0.104).pt(STEEL));
    let (c, q) = seat(side); Asm(a.0.rot(q).at(c))
}

// ---------- gearbox and arms ----------
/// Middle of the gearbox, where the right arm swings, and where it ends under the wheel.
const MID: Vec3 = Vec3::new(0.0, 1.555, -0.12); const JOINT: Vec3 = Vec3::new(0.165, 1.555, -0.12);
fn foot(side: f32) -> Vec3 { let (c, q) = seat(side); c - q * Vec3::Y * 0.150 }
/// Hexagon bolt standing on `p` along `n`.
fn bolt(p: Vec3, n: Vec3, r: f32) -> MeshData { rod(r, r * 0.9, 0.0, 6).rot(Quat::from_rotation_arc(Vec3::Y, n)).at(p) }
fn gearbox() -> Asm {
    let mut a = Asm::default(); let at = |x: f32, y: f32, z: f32| MID + vec3(x, y, z);
    // two halves with a bolted joint; ribs on the face the player sees
    a.add(slab(&rnd(&[(-0.115, -0.125, 0.045), (0.115, -0.125, 0.045), (0.150, -0.060, 0.030), (0.150, 0.085, 0.030), (0.120, 0.118, 0.020), (-0.120, 0.118, 0.020), (-0.150, 0.085, 0.030), (-0.150, -0.060, 0.030)], 2), &[], 0.330, 0.018).at(MID).pt(CAST));
    a.add(block(0.340, 0.030, 0.372, 0.006).at(at(0.0, -0.012, 0.0)).pt(CAST)); for z in [-0.176f32, 0.176] { for x in [-0.130f32, -0.052, 0.052, 0.130] { a.add(bolt(at(x, 0.003, z * 0.96), Vec3::Y, 0.0115).pt(STEEL.hue(0x8B9094))); } }
    for x in [-0.085f32, -0.050, 0.050, 0.085] { a.add(block(0.014, 0.090, 0.030, 0.0).at(at(x, 0.062, 0.170)).pt(CAST)); a.add(block(0.014, 0.078, 0.026, 0.0).at(at(x, -0.066, 0.170)).pt(CAST)); }
    // ember cover with one clipped corner, five bolts, a brass filler cap and a breather pipe
    a.add(slab(&pts(&[(-0.118, -0.138), (0.118, -0.138), (0.118, 0.092), (0.072, 0.138), (-0.118, 0.138)]), &[], 0.026, 0.005).rx(-FRAC_PI_2).at(at(0.0, 0.129, 0.0)).pt(EMBER)); for (x, z) in [(-0.098, -0.118), (0.098, -0.072), (-0.098, 0.118), (0.098, 0.118), (0.052, -0.118)] { a.add(bolt(at(x, 0.141, z), Vec3::Y, 0.0105).pt(STEEL.hue(0x8B9094))); }
    a.add(turn(&[(0.0, 0.0), (0.042, 0.0), (0.042, 0.014), (0.033, 0.018), (0.033, 0.040), (0.026, 0.048), (0.0, 0.050)], 0.002, 12).at(at(-0.030, 0.141, 0.030)).pt(BRASS)); a.add(tube(&[at(0.070, 0.135, 0.050), at(0.070, 0.205, 0.050), at(0.070, 0.232, 0.066), at(0.070, 0.226, 0.094), at(0.070, 0.204, 0.100)], &[0.0125], 8).pt(COPPER));
    // cheeks the arms turn in, and the hinge of the tail
    for s in [-1.0f32, 1.0] { let d = Quat::from_rotation_z(-FRAC_PI_2 * s); a.add(turn(&[(0.0, 0.0), (0.098, 0.0), (0.098, 0.020), (0.080, 0.028), (0.0, 0.028)], 0.004, 18).rot(d).at(at(0.142 * s, 0.0, 0.0)).pt(CAST)); }
    for y in [-0.074f32, 0.074] { a.add(block(0.052, 0.024, 0.070, 0.004).at(at(0.0, y, 0.196)).pt(CAST)); } a.add(rod(0.011, 0.200, 0.002, 8).at(PIN - Vec3::Y * 0.100).pt(STEEL)); a.add(turn(&[(0.0, 0.0), (0.017, 0.0), (0.017, 0.012), (0.0, 0.016)], 0.0, 8).at(PIN + Vec3::Y * 0.096).pt(BRASS));
    // a nose at the front with the hand crank's square, and four lifting eyes for the lines
    a.add(turn(&[(0.0, 0.0), (0.070, 0.0), (0.070, 0.016), (0.044, 0.026), (0.040, 0.060), (0.0, 0.066)], 0.003, 14).fwd().at(at(0.0, 0.020, -0.160)).pt(EMBER)); a.add(block(0.030, 0.030, 0.050, 0.003).at(at(0.0, 0.020, -0.238)).pt(STEEL));
    a
}
fn arm(side: f32) -> Asm {
    let mut a = Asm::default(); let (p, q) = (flip(JOINT, side), foot(side)); let d = (q - p).normalize(); let l = p.distance(q); let to = Quat::from_rotation_arc(Vec3::Y, d); let n = seat(side).1;
    // axle housing: a bell at the gearbox, a long taper, a riveted sleeve in the middle, a neck at the head
    a.add(turn(&[(0.0, 0.0), (0.086, 0.0), (0.086, 0.022), (0.060, 0.032), (0.046, 0.064), (0.040, 0.150), (0.036, l * 0.50), (0.032, l - 0.10), (0.046, l - 0.03), (0.0, l)], 0.002, 12).rot(to).at(p).pt(CAST));
    a.add(turn(&[(0.030, l * 0.44), (0.045, l * 0.44), (0.045, l * 0.56), (0.030, l * 0.56)], 0.0, 14).rot(to).at(p).pt(EMBER)); for k in 0..6 { let t = k as f32 / 6.0 * TAU; a.add(bolt(p + d * 0.022 + to * vec3(t.cos() * 0.074, 0.0, t.sin() * 0.074), d, 0.0100).pt(STEEL.hue(0x8B9094))); }
    // the head: a bevel-gear case under the wheel, its axis is the wheel's
    a.add(turn(&[(0.0, -0.075), (0.034, -0.075), (0.062, -0.056), (0.072, -0.030), (0.072, 0.020), (0.090, 0.024), (0.090, 0.042), (0.058, 0.050), (0.046, 0.078), (0.0, 0.078)], 0.0, 16).rot(n).at(q).pt(CAST)); a.add(turn(&[(0.0, -0.094), (0.016, -0.094), (0.016, -0.074), (0.0, -0.074)], 0.0, 8).rot(n).at(q).pt(BRASS));
    // stay under the housing with its turnbuckle
    let (s, e) = (flip(MID + vec3(0.150, -0.100, 0.0), side), p + d * l * 0.50 - Vec3::Y * 0.040); a.add(tube(&[s, e], &[0.0090], 6).pt(IRON)); a.add(tube(&[s.lerp(e, 0.38), s.lerp(e, 0.62)], &[0.0165], 6).pt(BRASS));
    a
}
/// The bar with its straps never shrinks: the hands are on it.
fn grips() -> Asm { let mut a = Asm::default(); bar(&mut a, &BAR); a }

// ---------- tail and oil can ----------
/// Hinge pin of the tail.
const PIN: Vec3 = Vec3::new(0.0, 1.555, 0.096);
/// A wind pump that is half furled: the tail stands a little to the right, so the player sees its sheet and not only its edge.
const FURL: f32 = 0.70;
/// The tail sweeps upwards by this much per metre: it stands against the sky and leaves the player's view of his landing free.
const SWEEP: f32 = 0.55;
/// The tail is drawn level in x = 0 with its pin at DRAWN; this puts it where it flies.
const DRAWN: Vec3 = Vec3::new(0.0, 1.530, 0.216); fn tail_seat() -> Mat4 { let up = Mat4::from_cols(Vec4::X, Vec4::Y, vec4(0.0, SWEEP, 1.0, 0.0), Vec4::W); Mat4::from_translation(PIN) * Mat4::from_rotation_y(FURL) * up * Mat4::from_translation(-DRAWN) }
/// From the flying tail back to its drawing. For the painter.
pub fn tail_flat() -> Mat4 { tail_seat().inverse() }
/// Sheet of the tail: from `z` TAIL_A to TAIL_B; the baker paints band, number and mark on it.
pub const TAIL_A: f32 = 0.520; pub const TAIL_B: f32 = 1.000;
fn tail() -> Asm {
    let mut a = Asm::default(); let p = |y: f32, z: f32| vec3(0.0, y, z);
    // collar on the pin, two angle irons that spread, and their lattice
    a.add(turn(&[(0.0, -0.058), (0.027, -0.058), (0.027, 0.058), (0.0, 0.058)], 0.003, 12).at(DRAWN).pt(IRON)); let (hi, lo) = ([p(1.572, 0.225), p(1.690, 0.620)], [p(1.488, 0.225), p(1.500, 0.620)]);
    for w in [hi, lo] { a.add(beam(w[0], w[1], Vec3::X, 0.030, 0.022, 0.003).pt(IRON)); } let at = |w: [Vec3; 2], t: f32| w[0].lerp(w[1], t);
    for (s, e) in [(at(hi, 0.06), at(lo, 0.30)), (at(lo, 0.30), at(hi, 0.52)), (at(hi, 0.52), at(lo, 0.74))] { a.add(beam(s, e, Vec3::X, 0.012, 0.016, 0.0).pt(IRON)); }
    // fishtail sheet, one corner clipped, in a frame of flat iron on both sides
    let o = pts(&[(-TAIL_A, 1.525), (-TAIL_A, 1.675), (-0.900, 1.835), (-0.965, 1.835), (-TAIL_B, 1.800), (-0.930, 1.620), (-TAIL_B, 1.405)]); a.add(plate(&o, &[], 0.0090, 0.002).pt(CREAM));
    for (s, e) in [(p(1.668, 0.525), p(1.829, 0.905)), (p(1.530, 0.525), p(1.412, 0.990)), (p(1.500, 0.62), p(1.690, 0.62)), (p(1.445, 0.860), p(1.806, 0.860))] { a.add(beam(s, e, Vec3::X, 0.026, 0.018, 0.0).pt(IRON)); }
    Asm(a.0.transform(tail_seat()))
}
/// Hook of the oil can under the left arm.
const HOOK: Vec3 = Vec3::new(-0.570, 1.546, -0.165);
fn can() -> Asm {
    let mut a = Asm::default(); let c = HOOK - Vec3::Y * 0.235;
    a.add(tube(&[HOOK + vec3(0.0, 0.0, -0.016), HOOK + vec3(0.0, 0.014, 0.0), HOOK + vec3(0.0, 0.0, 0.016), HOOK - Vec3::Y * 0.030], &[0.0042], 5).pt(STEEL)); // wire hook
    a.add(turn(&[(0.0, 0.0), (0.060, 0.0), (0.063, 0.008), (0.060, 0.050), (0.040, 0.082), (0.016, 0.104), (0.016, 0.122), (0.0, 0.124)], 0.0, 14).at(c).pt(COPPER)); a.add(turn(&[(0.012, 0.116), (0.021, 0.116), (0.021, 0.134), (0.012, 0.136)], 0.002, 10).at(c).pt(BRASS));
    a.add(tube(&[c + vec3(-0.008, 0.128, 0.0), c + vec3(-0.060, 0.172, 0.0), c + vec3(-0.142, 0.196, 0.0)], &[0.0105, 0.0075, 0.0045], 7).pt(BRASS)); // spout
    a.add(tube(&[c + vec3(0.050, 0.060, 0.0), c + vec3(0.088, 0.090, 0.0), c + vec3(0.074, 0.150, 0.0), c + vec3(0.020, 0.196, 0.0), HOOK - Vec3::Y * 0.028], &[0.0060], 6).pt(COPPER)); a
}
/// Eyes for the lines, right side: under the head, under the sleeve, one under the gearbox. A second one there crossed the middle of the player's view.
fn pins() -> [Vec3; 3] { let q = foot(1.0); [q - seat(1.0).1 * Vec3::Y * 0.104, JOINT.lerp(q, 0.50) - Vec3::Y * 0.058, MID + vec3(0.112, -0.138, -0.100)] }
fn lines() -> Asm { let mut a = Asm::default(); for side in [-1.0f32, 1.0] { for p in pins() { let p = flip(p, side); line(&mut a, p, 0.0047, ROPE, TARRED); a.add(torus(0.0155, 0.0046, 8, 3).rx(FRAC_PI_2).at(p + Vec3::Y * 0.010).pt(IRON)); } } a }

fn build() -> Vec<Asm> { vec![gearbox(), arm(-1.0), arm(1.0), wheel(-1.0), wheel(1.0), tail(), can(), lines(), grips()] }

// ---------- movement ----------
/// Point the folded glider shrinks to: just above the ring.
const HEART: Vec3 = Vec3::new(0.0, 0.10, 0.0);
/// How far the right wheel has turned. Time alone drives it at an even rate, so no change of speed can make it jump; speed and opening add a bounded push.
fn spin(f: &Flight) -> f32 { (f.time as f64 * 0.58).fract() as f32 * TAU + 1.4 * f.speed + 5.0 * (f.stage(0.74, 1.0) - 1.0) }
fn pose(i: usize, f: &Flight) -> Mat4 {
    // a clam of two small wheels over the bar; it springs to size once the hands are on
    let body = gather(HEART, Vec3::splat(lerp(0.18, 1.0, f.stage(0.42, 0.68)))); if i == 0 { return body } if i == 7 { return body * slack(f, 0.22) } if i == 8 { return Mat4::IDENTITY }
    // the tail lies upright between the wheels, drops behind them and then steers; the faster he dives, the further it furls out of his view
    if i == 5 { let k = f.stage(0.62, 0.96); return body * hinge(PIN, Vec3::Y, 0.22 * f.speed * k - 0.32 * f.bank + 0.05 * f.flutter(4.1, 0.0) - FURL * (1.0 - k)) * hinge(PIN, Quat::from_rotation_y(FURL) * Vec3::X, -1.05 * (1.0 - k)) }
    // arms from standing to lying; load bends them up, brake turns the wheels against the air
    let side = if i == 1 || i == 3 || i == 6 { -1.0 } else { 1.0 }; let joint = flip(JOINT, side); let load = 0.020 * f.speed + 0.045 * f.brake + 0.030 * f.bank * side + 0.008 * f.flutter(3.3, 0.3 * side);
    let arm = body * hinge(joint, Vec3::Z, side * (1.36 * (1.0 - f.stage(0.50, 0.90)) + load)) * hinge(joint, Vec3::X, 0.13 * f.brake); if i < 3 { return arm }
    if i == 6 { return arm * hinge(HOOK, Vec3::Z, 0.34 * f.bank + 0.10 * f.flutter(1.3, 0.4)) * hinge(HOOK, Vec3::X, -0.30 * f.speed + 0.10 * f.flutter(1.7, 0.1) + 0.25 * f.brake) }
    // the wheels run against each other; the left one is a little out of true, like every old wheel
    let (c, q) = seat(side); let turned = spin(f) * side; let out = if side < 0.0 { 0.016 * turned.sin() } else { 0.0 }; arm * hinge(c, Vec3::X, out) * hinge(c, q * Vec3::Y, turned)
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn wheels_fold_up_and_turn_against_each_other() {
        // folded: both middles stand over the gearbox, faces towards each other
        for side in [-1.0f32, 1.0] { let i = if side < 0.0 { 3 } else { 4 }; let (c, q) = seat(side); let m = GLIDER.at(i, &Flight::opening(0.3)); let at = m.transform_point3(c); let face = m.transform_vector3(q * Vec3::Y).normalize(); assert!(at.x.abs() < 0.12 && at.y > 0.35 && at.y < 0.9, "{at:?}"); assert!(face.x * side < -0.5, "{face:?}"); }
        // turning: opposite ways, and never a jump, also where the turn begins again
        let turn = |i: usize, t: f32| { let (c, q) = seat(if i == 3 { -1.0 } else { 1.0 }); let r = q * Vec3::X * 0.5; (q.inverse() * GLIDER.at(i, &Flight { time: t, speed: 0.5, ..Flight::REST }).transform_vector3(r), c).0 };
        let mut t = 0.0f32; while t < 6.0 { for i in [3, 4] { let d = turn(i, t).distance(turn(i, t + 1.0 / 120.0)); assert!(d < 0.03, "wheel {i} jumps {d} at {t}") } t += 1.0 / 120.0 }
        let way = |i: usize| { let (a, b) = (turn(i, 1.0), turn(i, 1.02)); a.cross(b).y }; assert!(way(3) * way(4) < 0.0);
    }
    #[test] fn nothing_touches_the_turning_wheels() {
        // every corner of a turning wheel against the axle housing, the gearbox and the tail in both its end positions
        for side in [-1.0f32, 1.0] { let (w, c, q) = (wheel(side).0, seat(side).0, seat(side).1); let (p, e) = (flip(JOINT, side), foot(side)); let l = p.distance(e); let d = (e - p) / l; let mut least = (9.0f32, 9.0f32, 9.0f32);
            for step in 0..12 { let r = hinge(c, q * Vec3::Y, step as f32 / 12.0 * STEP); for v in &w.verts { let v = r.transform_point3(v.p()); let o = q.inverse() * (v - c); if o.x.hypot(o.z) < 0.20 { continue }
                let t = (v - p).dot(d); let near = v.distance(p + d * t.clamp(0.0, l)); least.0 = least.0.min(near - if t < 0.034 { 0.086 } else { 0.047 }); if (v.z - MID.z).abs() < 0.19 { least.1 = least.1.min(v.x.abs() - 0.170) }
                for turned in [-0.37f32, 0.0, 0.59] { let u = (tail_flat() * hinge(PIN, Vec3::Y, -turned)).transform_point3(v); if u.z > 0.22 && u.z < 1.0 && u.y > 1.39 && u.y < 1.84 { least.2 = least.2.min(u.x.abs() - 0.015) } } } }
            println!("wheel {side}: housing {:.3}, gearbox {:.3}, tail {:.3} m free", least.0, least.1, least.2); assert!(least.0 > 0.004 && least.1 > 0.02 && least.2 > 0.01, "{least:?}") }
    }
    #[test] fn sheets_stay_inside_the_hoop() { for side in [-1.0f32, 1.0] { for i in 0..VANES { for (u, v) in [(1.0, 0.0), (1.0, 0.36), (1.0, 1.0)] { let p = vane(i, side, u, v); assert!(p.x.hypot(p.z) < RIM - 0.020 && p.y.abs() < 0.075, "side {side} vane {i} at {v}: {p:?}") } } } }
    #[test] fn painter_finds_every_vane() { for side in [-1.0f32, 1.0] { let (c, q) = seat(side); for i in 0..VANES { for (u, v) in [(0.1, 0.2), (0.5, 0.5), (0.9, 0.9), (0.95, 0.1)] { let p = c + q * vane(i, side, u, v); let (s, k, r, x) = vane_at(p); assert!(s == side && k == i && r > 0.2 && r < RIM && x.abs() < 0.25, "side {side} vane {i} at {u} {v}: {k} {r} {x}") } } } }
}
