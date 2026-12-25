//! BIRD BOX: a weathered nest box with a slate roof, carried off its tree with the tenant still in it. One board was replaced in coral, one slate has slipped.
//! The bird looks out when its bearer has stood still for two seconds; when he moves it slips back within a fifth of a second.
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::FRAC_PI_2;
pub const BACK: Back = Back { name: "birdbox", title: "Bird Box", line: "The tenant has a lease.", whole: "gear/back_birdbox", pieces: &["gear/back_birdbox_box", "gear/back_birdbox_bird"], build, pose };

pub const BOARD: Pt = pt(Mat::WoodRough, 0x9A8466, 0.12); /// Side boards: the same wood, but it runs front to back.
pub const CHEEK: Pt = pt(Mat::WoodRough, 0x988264, 0.12); pub const MEND: Pt = pt(Mat::WoodPainted, 0xD9604A, 0.22); pub const POST: Pt = pt(Mat::WoodRough, 0x6E5A44, 0.12); pub const SLATE: Pt = pt(Mat::Rock, 0x56616E, 0.14); pub const LEAD: Pt = pt(Mat::MetalPainted, 0x8C939A, 0.16);
pub const ZINC: Pt = pt(Mat::MetalBare, 0xA9B0B4, 0.24); pub const PLATE: Pt = pt(Mat::MetalPainted, 0xEDE6D4, 0.10); pub const NAIL: Pt = pt(Mat::GunMetal, 0x4E4A48, 0.20); pub const HAY: Pt = pt(Mat::Fabric, 0xD8B65C, 0.0); pub const DARK: Pt = pt(Mat::WoodRough, 0x2A211B, 0.0);
pub const PAD: Pt = pt(Mat::Fabric, 0x3E4657, 0.08); pub const STRAP: Pt = pt(Mat::Leather, 0x6A4630, 0.18);
pub const DOWN: Pt = pt(Mat::Fabric, 0x8A5F3C, 0.0); pub const THROAT: Pt = pt(Mat::Fabric, 0xEBD9B8, 0.0); pub const BEAK: Pt = pt(Mat::Plastic, 0x2B2422, 0.0); pub const EYE: Pt = pt(Mat::Plastic, 0x14100F, 0.0);

/// Middle of the box, its width, floor, front face; middle and radius of the hole.
pub const X: f32 = -0.010; const W: f32 = 0.180; const FLOOR: f32 = -0.262; const FRONT: f32 = 0.142; pub const HOLE: Vec3 = Vec3::new(X, -0.092, FRONT); pub const HOLE_R: f32 = 0.0285;
/// Nails of the front boards, measured from the middle of the box. Rain draws rust from each.
pub const NAILS: [(f32, f32); 8] = [(-0.080, -0.178), (-0.082, -0.236), (0.084, -0.176), (0.086, -0.232), (-0.079, -0.056), (0.079, -0.138), (0.078, 0.008), (-0.080, 0.010)];
/// Upper end of the roof, its slope and length.
pub const TOP: Vec3 = Vec3::new(X, 0.112, 0.022); const SLOPE: f32 = 0.50; const LONG: f32 = 0.166;
/// From the flat roof (x across, y up the slope from its upper end, z out of the slates) to its place.
fn roof(m: MeshData) -> MeshData { let (s, c) = SLOPE.sin_cos(); m.rot(Quat::from_mat3(&Mat3::from_cols(Vec3::X, vec3(0.0, s, -c), vec3(0.0, c, s)))).at(TOP) }

fn case() -> Asm {
    let mut a = Asm::default(); harness(&mut a, 0.170, -0.250, 0.040, PAD, STRAP); let b = |w: f32, h: f32, d: f32, x: f32, y: f32, z: f32| block(w, h, d, 0.0022).at(vec3(x, y, z));
    // the batten it hung on, sawn off by hand, longer than the box; a wire loop and its nail at the top
    a.add(slab(&rnd(&[(-0.031, -0.352, 0.004), (0.028, -0.346, 0.003), (0.031, 0.140, 0.012), (0.012, 0.162, 0.010), (-0.014, 0.164, 0.010), (-0.031, 0.142, 0.012)], 2), &[ngon(0.0, 0.138, 0.0075, 8, 0.5)], 0.017, 0.0025).at(vec3(X, 0.0, 0.0285)).pt(POST));
    a.add(tube(&spline(&[vec3(X - 0.002, 0.136, 0.037), vec3(X - 0.013, 0.150, 0.041), vec3(X - 0.009, 0.168, 0.038), vec3(X + 0.006, 0.172, 0.036), vec3(X + 0.014, 0.156, 0.041), vec3(X + 0.003, 0.135, 0.040)], 2), &[0.0021], 5).pt(NAIL));
    // back board, sloped side boards, floor
    a.add(b(W - 0.024, 0.330, 0.012, X, -0.096, 0.040).pt(BOARD)); let cheek = [(0.036, FLOOR), (FRONT - 0.012, FLOOR), (FRONT - 0.012, 0.030), (0.036, 0.088)]; for s in [-1.0f32, 1.0] { a.add(side(&cheek, X + s * (W * 0.5 - 0.006), 0.012, 0.002).pt(CHEEK)); } a.add(b(W - 0.020, 0.012, FRONT - 0.050, X, FLOOR + 0.007, 0.090).pt(BOARD));
    // dark inside: a lining, so that the hole looks deep
    a.add(block(W - 0.030, 0.250, 0.004, 0.0).at(vec3(X, -0.120, 0.050)).pt(DARK));
    // front: three boards, none quite in line; the lowest is the new one, and a little too wide
    let hole: Vec<Vec2> = ngon(0.0, HOLE.y + 0.098, HOLE_R, 18, 0.5); a.add(slab(&rrect(0.0, 0.0, W, 0.112, 0.002, 1), &[hole], 0.012, 0.002).at(vec3(X, -0.098, FRONT - 0.006)).pt(BOARD));
    a.add(b(W, 0.064, 0.012, 0.0, 0.0, 0.0).rz(-0.012).at(vec3(X + 0.001, -0.0085, FRONT - 0.0075)).pt(BOARD)); a.add(b(W + 0.022, 0.108, 0.013, 0.0, 0.0, 0.0).rz(0.030).at(vec3(X + 0.003, -0.206, FRONT - 0.004)).pt(MEND));
    for (x, y) in NAILS { a.add(nail(vec3(X + x, y, FRONT + if y < -0.15 { 0.0025 } else { 0.0 }), 0.0042).pt(NAIL)); }
    // zinc ring against woodpeckers, perch, enamel house number
    a.add(hoop(HOLE_R - 0.001, HOLE_R + 0.0115, 0.0036, 0.0008, 22).rx(FRAC_PI_2).at(HOLE + Vec3::Z * 0.0016).pt(ZINC)); for k in 0..4 { let t = 0.785 + k as f32 * FRAC_PI_2; a.add(nail(HOLE + vec3(t.cos(), t.sin(), 0.0) * (HOLE_R + 0.006) + Vec3::Z * 0.0035, 0.0021).pt(NAIL)); }
    a.add(rod(0.0048, 0.036, 0.0012, 9).rx(FRAC_PI_2 + 0.10).at(vec3(X - 0.004, -0.143, FRONT - 0.004)).pt(POST));
    a.add(slab(&rrect(0.0, 0.0, 0.034, 0.030, 0.005, 2), &[], 0.0030, 0.0010).rz(-0.07).at(NUMBER).pt(PLATE)); for y in [-0.0105f32, 0.0105] { a.add(nail(NUMBER + vec3(0.0, y, 0.0015), 0.0018).pt(NAIL)); }
    // hook and eye on the right, a strap round the foot of the box with its buckle left of the middle
    a.add(tube(&[vec3(X + W * 0.5 + 0.002, -0.020, 0.070), vec3(X + W * 0.5 + 0.006, -0.040, 0.090), vec3(X + W * 0.5 + 0.005, -0.050, 0.118), vec3(X + W * 0.5 + 0.003, -0.044, 0.126)], &[0.0022], 5).pt(NAIL));
    let (h, z) = (W * 0.5 + 0.018, FRONT + 0.0062); a.add(strap(&[vec3(X - h + 0.012, -0.224, 0.030), vec3(X - h, -0.228, 0.134), vec3(X - h + 0.004, -0.229, z), vec3(X, -0.230, z + 0.001), vec3(X + h + 0.002, -0.229, z), vec3(X + h + 0.006, -0.228, 0.134), vec3(X + h - 0.012, -0.224, 0.030)], Vec3::Y, 0.022, 0.0045).pt(STRAP));
    a.add(buckle(0.022).rz(FRAC_PI_2).at(vec3(X - 0.050, -0.229, z + 0.004)).pt(ZINC)); a.add(strap(&[vec3(X - 0.030, -0.2295, z + 0.004), vec3(X + 0.004, -0.232, z + 0.006), vec3(X + 0.022, -0.240, z + 0.009)], Vec3::Y, 0.020, 0.0035).pt(STRAP));
    // roof boards, three and a half rows of slates, lead over the upper edge
    a.add(roof(block(0.232, LONG - 0.006, 0.012, 0.002).at(vec3(0.0, -LONG * 0.5, -0.006))).pt(POST));
    for r in 0..4 { let y = -LONG + 0.026 + r as f32 * 0.040; let off = if r % 2 == 1 { 0.0245 } else { 0.0 }; for k in 0..6 { let x = -0.1225 + off + k as f32 * 0.049; if x.abs() > 0.118 { continue } let j = ((r * 7 + k * 5) % 9) as f32 / 9.0 - 0.45; let slipped = r == 1 && k == 3; let q = if slipped { (0.013, 0.24, 0.003) } else { (0.0, 0.05 * j, 0.0) };
        a.add(roof(slab(&pts(&[(-0.0238, -0.018), (-0.016, -0.027), (0.016, -0.027), (0.0238, -0.018), (0.0238, 0.027), (-0.0238, 0.027)]), &[], 0.0052 + 0.0012 * j, 0.0011).rx(0.105).rz(q.1).at(vec3(x.clamp(-0.094, 0.094) + 0.001 * j, y - q.0 + 0.002 * j, 0.0042 + q.2))).pt(SLATE)); } }
    a.add(roof(slab(&rrect(0.0, -0.006, 0.238, 0.030, 0.004, 1), &[], 0.004, 0.0012).at(Vec3::Z * 0.0095)).pt(LEAD)); a.add(block(0.238, 0.024, 0.004, 0.0012).at(TOP + vec3(0.0, -0.006, 0.000)).pt(LEAD));
    // hay that never fitted in
    let mut r = pal_core::math::Rng::new(41); for k in 0..9 { let t = k as f32 / 8.0; let x = X + lerp(-0.018, 0.019, t) + r.range(-0.002, 0.002); let y = HOLE.y - 0.0250 + 0.011 * (2.0 * t - 1.0).powi(2); let l = r.range(0.010, 0.034); let lean = 0.020 * (t - 0.5) + r.range(-0.014, 0.014);
        a.add(tube(&spline(&[vec3(x - lean * 0.4, y + 0.003, FRONT - 0.026), vec3(x, y + 0.0035, FRONT + 0.001), vec3(x + lean * 0.5, y - l * 0.30, FRONT + 0.010), vec3(x + lean, y - l, FRONT + r.range(0.005, 0.014))], 2), &[0.0011], 3).pt(HAY)); }
    a
}
/// Middle of the house number.
pub const NUMBER: Vec3 = Vec3::new(X + 0.056, -0.004, FRONT + 0.0012);
/// Middle of the bird's head as it sits in the dark, below and behind the hole.
pub const HEAD: Vec3 = Vec3::new(X, -0.160, 0.098);
fn bird() -> Asm {
    let mut a = Asm::default(); let at = |x: f32, y: f32, z: f32| HEAD + vec3(x, y, z);
    // round and without a neck: head and breast, a pale bib, a short beak that is a little open, two eyes set to the sides
    a.add(ball(vec3(0.0165, 0.0160, 0.0170), 8, 14).at(HEAD).pt(DOWN)); a.add(ball(vec3(0.0225, 0.0240, 0.0210), 7, 14).at(at(0.0, -0.0225, -0.0150)).pt(DOWN)); a.add(ball(vec3(0.0135, 0.0165, 0.0125), 7, 12).at(at(0.0, -0.0125, 0.0045)).pt(THROAT));
    a.add(turn(&[(0.0038, 0.0), (0.0030, 0.004), (0.0004, 0.0125), (0.0, 0.0127)], 0.0, 7).rx(FRAC_PI_2 - 0.06).at(at(0.0, 0.0008, 0.0145)).pt(BEAK)); a.add(turn(&[(0.0034, 0.0), (0.0022, 0.004), (0.0, 0.0090)], 0.0, 7).rx(FRAC_PI_2 + 0.14).at(at(0.0, -0.0014, 0.0145)).pt(BEAK));
    for s in [-1.0f32, 1.0] { a.add(ball(Vec3::splat(0.0033), 5, 8).at(at(s * 0.0112, 0.0046, 0.0098)).pt(EYE)); }
    // a tuft that stands up
    for k in 0..3 { a.add(tube(&[at(0.0, 0.0145, -0.002 - 0.004 * k as f32), at(0.0015 * (k as f32 - 1.0), 0.0195, -0.007 - 0.004 * k as f32)], &[0.0022, 0.0006], 4).pt(DOWN)); }
    a
}
fn build() -> Vec<Asm> { vec![case(), bird()] }
fn pose(i: usize, c: &Carry) -> Mat4 {
    if i == 0 { return Mat4::IDENTITY }
    // up to the hole, then out; there it looks round in jerks, as small birds do, and never for long to the same side
    let rise = smoothstep(STILL_IN, 2.28, c.still); let out = smoothstep(2.20, STILL_OUT, c.still); if rise <= 0.0 { return Mat4::IDENTITY }
    let jerk = |hz: f32, phase: f32| { let t = c.time * hz + phase; let hold = |n: f32| (n * 12.9898).sin() * 0.5 + (n * 4.1414).sin() * 0.5; let n = t.floor(); lerp(hold(n), hold(n + 1.0), smoothstep(0.0, 0.14, t - n)) };
    let look = Quat::from_rotation_y(0.62 * out * jerk(0.9, 0.3)) * Quat::from_rotation_x(0.14 * out * jerk(0.7, 0.8)) * Quat::from_rotation_z(0.30 * out * jerk(0.6, 0.1)); let neck = HEAD - Vec3::Z * 0.010;
    Mat4::from_translation(vec3(0.0, (HOLE.y - HEAD.y + 0.003) * rise, 0.042 * out)) * Mat4::from_translation(neck) * Mat4::from_quat(look) * Mat4::from_translation(-neck)
}
