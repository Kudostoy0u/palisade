//! KEELWING: an upturned clinker-built dinghy that flies keel up. Its two oars are the wing spars, each with a laced lugsail; the rudder stands up
//! behind like a tail fin and steers with the player. Our own design.
//! Opening: the hull drops out of the pack, the oars swing out of the rowlocks from back to side, the sails unfurl along them, the rudder flips up.
use super::common::*;
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI};

pub const HULL: &str = "gear/glider_keelwing_hull"; const LINES: &str = "gear/glider_keelwing_lines"; const WING_L: &str = "gear/glider_keelwing_wing_l"; const WING_R: &str = "gear/glider_keelwing_wing_r"; const RUDDER: &str = "gear/glider_keelwing_rudder"; const GRIPS: &str = "gear/glider_keelwing_bar"; const TELL_L: &str = "gear/glider_keelwing_tell_l"; const TELL_R: &str = "gear/glider_keelwing_tell_r";
pub const GLIDER: Glider = Glider { name: "keelwing", whole: "gear/glider_keelwing", pieces: &[HULL, LINES, WING_L, WING_R, RUDDER, TELL_L, TELL_R, GRIPS], build, pose };
pub fn entries() -> Vec<Entry> { vec![entry!("gear/glider_keelwing"), entry!(HULL), entry!(LINES), entry!(WING_L), entry!(WING_R), entry!(RUDDER), entry!(TELL_L), entry!(TELL_R), entry!(GRIPS)] }

// ---------- paints (the baker recognises them by colour) ----------
pub const CORAL: Pt = pt(Mat::MetalPainted, 0xDE5A3E, 0.22); pub const CREAM: Pt = pt(Mat::MetalPainted, 0xE9DDC3, 0.22); pub const INK: Pt = pt(Mat::MetalPainted, 0x2E406C, 0.24);
/// Bare timber: ribs and inside, oars, keel.
pub const RIB: Pt = pt(Mat::WoodPainted, 0xA9774A, 0.22); pub const OAR: Pt = pt(Mat::WoodPainted, 0xBF8E5A, 0.24); pub const KEEL: Pt = pt(Mat::WoodPainted, 0x7A5236, 0.24);
pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.40); pub const IRON: Pt = pt(Mat::GunMetal, 0x4B535E, 0.30);
/// Sailcloth: main cloth, pale cloth, the mend; bolt rope; lines.
pub const SAIL: Pt = pt(Mat::Fabric, 0x34497C, 0.0); pub const PALE: Pt = pt(Mat::Fabric, 0xEDE2C9, 0.0); pub const MEND: Pt = pt(Mat::Fabric, 0xD9993A, 0.0); pub const ROPE: Pt = pt(Mat::Fabric, 0xDCCBA2, 0.0); pub const TARRED: Pt = pt(Mat::Fabric, 0x8A6B45, 0.0); pub const TELL: Pt = pt(Mat::Fabric, 0xF0684A, 0.0);
const COLLAR: Pt = pt(Mat::Leather, 0x74482F, 0.2);
const BAR: Bar = Bar { ring: BRASS, strap: pt(Mat::Fabric, 0x26345A, 0.0), tail: TELL, buckle: BRASS, bar: OAR, grip: COLLAR, cap: BRASS };

// ---------- the hull ----------
/// Planks per side, from the keel outwards; sheets of 14 mm that overlap like slates: the seams must still read from the player's camera.
pub const STRAKES: usize = 5; const PLANK: f32 = 0.014; const Z0: f32 = -1.06; pub const Z1: f32 = 0.20; // far forward: the transom must not cover the place where the player wants to land
/// Paint per strake: ranging band 3:1:1 from the gunwale to the keel.
const BAND: [Pt; STRAKES] = [INK, CREAM, CORAL, CORAL, CORAL];
/// Half beam, height of the gunwale and height of the keel at `s`, 0 stem .. 1 transom.
fn section(s: f32) -> (f32, f32, f32) { let bow = (s / 0.62).min(1.0); let beam = 0.43 * (1.0 - (1.0 - bow).powf(2.1)).powf(0.80) * (1.0 - 0.16 * smoothstep(0.62, 1.0, s)); let rail = 1.345 - 0.060 * (1.0 - s).powi(2); let fore = (1.0 - s / 0.30).max(0.0); (beam, rail, lerp(1.765 - 0.020 * s, rail + 0.02, fore * fore)) }
/// Point of the skin: `s` along the boat, `t` 0 keel .. 1 gunwale, right side.
pub fn skin_at(s: f32, t: f32) -> Vec3 { let (b, r, k) = section(s); let a = t * FRAC_PI_2; vec3(b * a.sin().max(0.0).powf(0.86), r + (k - r) * a.cos().max(0.0).powf(0.78), lerp(Z0, Z1, s)) }
fn skin_n(s: f32, t: f32) -> Vec3 { let (s, t) = (s.clamp(0.03, 0.97), t.clamp(0.04, 0.96)); let n = (skin_at(s, t + 0.03) - skin_at(s, t - 0.03)).cross(skin_at(s + 0.03, t) - skin_at(s - 0.03, t)).normalize_or(Vec3::Y); if n.dot(vec3(0.6, 1.0, 0.0)) < 0.0 { -n } else { n } }
fn flip(p: Vec3, side: f32) -> Vec3 { vec3(p.x * side, p.y, p.z) }
fn hull() -> Asm {
    let mut a = Asm::default();
    for side in [-1.0f32, 1.0] {
        for (k, paint) in BAND.iter().enumerate() { let (t0, t1) = (k as f32 / STRAKES as f32, (k as f32 + 1.16).min(STRAKES as f32) / STRAKES as f32);
            // the edge towards the keel stands on the neighbour, the other one tucks under the next plank
            let g = grid(14, 2, |u, v| { let t = lerp(t0, t1, v); flip(skin_at(u, t) + skin_n(u, t) * (0.004 + (PLANK + 0.004) * (1.0 - v)), side) }); a.add(cloth(&g, PLANK, vec3(side * 0.6, 1.0, 0.0)).pt(*paint)); }
        // rope fender along the gunwale with leather chafing sleeves, and copper rivets along the laps
        let rail: Vec<Vec3> = (0..=16).map(|i| { let s = i as f32 / 16.0; flip(skin_at(s, 1.0) + vec3(0.014, -0.004, 0.0), side) }).collect(); a.add(tube(&rail, &[0.021], 6).pt(ROPE)); for i in [3usize, 8, 13] { a.add(tube(&[rail[i].lerp(rail[i + 1], 0.2), rail[i].lerp(rail[i + 1], 0.9)], &[0.0245], 8).pt(COLLAR)); }
        // bilge runner: the plank she slides on up the beach, now a fin on her back
        let run: Vec<Vec3> = (3..=14).map(|i| { let s = i as f32 / 16.0; flip(skin_at(s, 0.50) + skin_n(s, 0.50) * 0.030, side) }).collect(); a.add(strap(&run, vec3(side, 0.7, 0.0), 0.034, 0.020).pt(KEEL));
        // rowlock: a brass fork on a block where the oar turns
        let p = flip(LOCK, side); a.add(block(0.070, 0.050, 0.130, 0.006).at(p + vec3(-side * 0.030, -0.036, 0.0)).pt(KEEL)); for z in [-1.0f32, 1.0] { a.add(tube(&[p + vec3(0.0, -0.036, 0.0), p + vec3(0.0, -0.030, z * 0.024), p + vec3(0.0, -0.004, z * 0.038), p + vec3(0.0, 0.034, z * 0.040)], &[0.0085, 0.0085, 0.0085, 0.0065], 6).pt(BRASS)); }
    }
    // inside: steamed ribs, a bench and a stringer, seen by everybody below
    for i in 0..6 { let s = 0.21 + i as f32 * 0.138; let p: Vec<Vec3> = (-5..=5i32).map(|k| { let t = k.unsigned_abs() as f32 / 5.0; let q = skin_at(s, t); flip(q - skin_n(s, t) * 0.020, if k < 0 { -1.0 } else { 1.0 }) }).collect(); a.add(strap(&p, Vec3::Z, 0.030, 0.018).pt(RIB)); }
    for (s, w) in [(0.42f32, 0.13f32), (0.74, 0.16)] { let q = skin_at(s, 0.86); a.add(block(q.x * 2.0 - 0.02, 0.022, w, 0.004).at(vec3(0.0, q.y, q.z)).pt(RIB.hue(0xB98A5A))); }
    // keel with a brass shoe, and the stem it turns into
    let k: Vec<Vec3> = (0..=16).map(|i| { let s = i as f32 / 16.0; skin_at(s, 0.0) + vec3(0.0, 0.020 + 0.012 * s, if i == 0 { -0.020 } else { 0.0 }) }).collect(); a.add(strap(&k, Vec3::X, 0.040, 0.058).pt(KEEL)); let shoe: Vec<Vec3> = k.windows(2).map(|w| { let d = (w[1] - w[0]).normalize_or(Vec3::Z); w[0] + vec3(0.0, d.z, -d.y) * 0.031 }).collect(); a.add(strap(&shoe, Vec3::X, 0.026, 0.007).pt(BRASS));
    // transom: one clipped corner, two iron pintles, its number painted by the baker
    let mut o: Vec<Vec2> = (0..=10).map(|i| { let q = skin_at(1.0, 1.0 - i as f32 / 10.0); vec2(q.x, q.y) }).collect(); o.extend((1..=10).map(|i| { let q = skin_at(1.0, i as f32 / 10.0); vec2(-q.x, q.y) })); let (b, r, _) = section(1.0); let cut = 0.085; let n = o.len(); o[n - 1] = vec2(-b, r + cut * 0.6); o.push(vec2(-b + cut, r - 0.012)); o.push(vec2(b * 0.98, r - 0.012));
    a.add(slab(&o, &[], 0.026, 0.004).at(vec3(0.0, 0.0, Z1 + 0.004)).pt(CREAM)); for y in [1.44f32, 1.64] { a.add(block(0.060, 0.026, 0.050, 0.004).at(vec3(0.0, y, Z1 + 0.034)).pt(IRON)); }
    a
}
/// The bar with its straps never shrinks: the hands are on it.
fn grips() -> Asm { let mut a = Asm::default(); bar(&mut a, &BAR); a }

// ---------- the wings ----------
/// Where the right oar turns, and where its blade ends.
const LOCK: Vec3 = Vec3::new(0.452, 1.375, -0.45); const TIP: Vec3 = Vec3::new(1.850, 1.560, -0.32); const RIBS: usize = 4;
/// Eyelets where the sail is laced to the oar (painted by the baker): place `i` along the sail.
pub const EYES: usize = 9; pub fn eye(i: usize) -> f32 { 0.03 + 0.94 * i as f32 / (EYES - 1) as f32 }
/// Point on the oar's axis: 0 rowlock .. 1 end of the blade.
fn oar(t: f32) -> Vec3 { LOCK.lerp(TIP, t) }
/// Point of the right sail: `u` 0 root .. 1 tip, `c` 0 at the oar .. 1 at the free edge. The cloth hangs between the battens and bellies upwards.
pub fn sail(u: f32, c: f32) -> Vec3 {
    let p = oar(0.045 + 0.700 * u); let chord = lerp(0.70, 0.36, u.powf(0.9)); let bay = ((u * RIBS as f32).fract() * PI).sin(); let belly = (c.powf(0.7) * PI).sin().max(0.0);
    let free = 1.0 - 0.055 * bay * smoothstep(0.55, 1.0, c); // the free edge is cut hollow between the battens
    p + vec3(0.05 * c * (1.0 - u), -0.016 - 0.215 * c.powf(1.25) * lerp(1.0, 0.75, u) + 0.085 * belly + 0.034 * bay * (c * PI).sin().max(0.0).powf(0.6), chord * c * free)
}
fn wing(side: f32) -> Asm {
    let mut a = Asm::default(); let at = |u: f32, c: f32| flip(sail(u, c), side);
    // four cloths, the third pale; a wide hem at the free edge
    for k in 0..RIBS { let (u0, u1) = (k as f32 / RIBS as f32, (k + 1) as f32 / RIBS as f32); let cloths = if k == 2 { [PALE, SAIL] } else { [SAIL, PALE] };
        a.add(cloth(&grid(5, 7, |u, v| at(lerp(u0, u1, u), v * 0.90)), 0.007, Vec3::Y).pt(cloths[0])); a.add(cloth(&grid(5, 1, |u, v| at(lerp(u0, u1, u), 0.90 + 0.10 * v)), 0.011, Vec3::Y).pt(cloths[1])); }
    // battens on top of the seams in sewn pockets, brass ends
    for k in 0..=RIBS { let u = (k as f32 / RIBS as f32).clamp(0.004, 0.996); let p: Vec<Vec3> = (0..=8).map(|i| at(u, 0.02 + 1.03 * i as f32 / 8.0) + Vec3::Y * 0.007).collect(); a.add(strap(&p, Vec3::X, 0.030, 0.012).pt(if k == 0 || k == RIBS { TARRED } else { SAIL.hue(0x2A3B66) })); let e = p[8]; a.add(tube(&[e - Vec3::Z * 0.020, e + Vec3::Z * 0.016], &[0.013, 0.010], 8).pt(BRASS)); }
    // bolt rope round the root, the free edge and the tip
    let mut edge: Vec<Vec3> = (0..=6).map(|i| at(0.0, i as f32 / 6.0)).collect(); edge.extend((1..=24).map(|i| at(i as f32 / 24.0, 1.0))); edge.extend((0..6).rev().map(|i| at(1.0, i as f32 / 6.0))); a.add(tube(&edge, &[0.0100], 5).pt(ROPE));
    // the oar: loom, leather collar with its stop ring, long blade feathered flat with a painted tip
    let o = |t: f32| flip(oar(t), side); let axis = (o(1.0) - o(0.0)).normalize(); a.add(tube(&[o(-0.10), o(0.0), o(0.45), o(0.76)], &[0.0245, 0.0245, 0.0215, 0.0185], 9).pt(OAR)); a.add(tube(&[o(-0.055), o(0.055)], &[0.0285], 10).pt(COLLAR)); a.add(tube(&[o(-0.062), o(-0.048)], &[0.036], 10).pt(COLLAR));
    let blade = |t0: f32, t1: f32| -> MeshData { let n = 5; let rows: Vec<Vec<Vec3>> = (0..=n).map(|i| { let t = lerp(t0, t1, i as f32 / n as f32); let q = saturate((t - 0.70) / 0.30); let w = 0.019 + 0.078 * smoothstep(0.0, 0.45, q) * (1.0 - 0.10 * q); let th = lerp(0.017, 0.008, q); let c = o(t); vec![c + vec3(0.0, 0.004, -w), c + vec3(0.0, th, 0.0), c + vec3(0.0, 0.004, w), c + vec3(0.0, -0.004, w), c + vec3(0.0, -th, 0.0), c + vec3(0.0, -0.004, -w)] }).collect(); skin(&rows, 35.0) };
    // (2 mm apart: touching parts would become one part, with one colour, in the bake)
    a.add(blade(0.70, 0.879).pt(OAR)); a.add(blade(0.8805, 0.921).pt(CREAM)); a.add(blade(0.9225, 1.0).pt(CORAL));
    // laced to the oar: a turn of rope at every eyelet
    for i in 0..EYES { a.add(lashing(o(0.045 + 0.700 * eye(i)), axis, 0.0225, 2, 0.0056).pt(ROPE)); }
    // one mend, sewn on by hand, only on the left
    if side < 0.0 { let g = grid(3, 3, |u, v| at(lerp(0.300, 0.420, u), lerp(0.44, 0.66, v)) + Vec3::Y * 0.005); a.add(cloth(&g, 0.006, Vec3::Y).pt(MEND)); }
    a
}
/// Pennant at the end of the free edge.
fn tell(side: f32) -> Asm { let mut a = Asm::default(); let p = flip(sail(1.0, 1.0), side); let path: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; p + vec3(0.020 * side * (t * 6.0).sin(), -0.05 * t + 0.026 * t * (t * 9.0).sin(), 0.62 * t) }).collect(); a.add(strap(&path, Vec3::X, 0.046, 0.003).pt(TELL)); a.add(lashing(p + Vec3::Z * 0.012, Vec3::Z, 0.010, 3, 0.0042).pt(ROPE)); a }

// ---------- rudder and lines ----------
const PINTLE: Vec3 = Vec3::new(0.0, 1.54, Z1 + 0.058);
fn rudder() -> Asm {
    let mut a = Asm::default(); let (z, t) = (PINTLE.z, 0.030); let blade = |y0: f32, y1: f32, w0: f32, w1: f32, cut: f32| { let o = [(-(z + w0), y0), (-z, y0), (-z, y1), (-(z + w1 - cut), y1), (-(z + w1), y1 - cut)]; plate(&pts(&if cut > 0.0 { o.to_vec() } else { vec![o[0], o[1], o[2], (-(z + w1), y1)] }), &[], t, 0.005) };
    a.add(blade(1.36, 1.719, 0.16, 0.215, 0.0).pt(CORAL)); a.add(blade(1.721, 1.799, 0.215, 0.230, 0.0).pt(CREAM)); a.add(blade(1.801, 2.02, 0.230, 0.250, 0.085).pt(INK));
    for y in [1.44f32, 1.64] { a.add(block(t + 0.014, 0.030, 0.150, 0.004).at(vec3(0.0, y, z + 0.060)).pt(IRON)); a.add(rod(0.013, 0.050, 0.002, 10).at(vec3(0.0, y - 0.025, z - 0.006)).pt(IRON)); }
    a
}
/// Eyebolts under the gunwale and becket eyes under the sails, right side; the ropes go from here to the ring.
fn pins() -> Vec<Vec3> { let g = |s: f32| skin_at(s, 1.0) + vec3(-0.012, -0.024, 0.0); vec![g(0.30), g(0.86), oar(0.34) - Vec3::Y * 0.022, oar(0.70) - Vec3::Y * 0.020, sail(0.5, 0.94) - Vec3::Y * 0.012, sail(1.0, 0.94) - Vec3::Y * 0.012] }
fn lines() -> Asm { let mut a = Asm::default(); for side in [-1.0f32, 1.0] { for p in pins() { let p = flip(p, side); line(&mut a, p, 0.0052, ROPE, TARRED); a.add(torus(0.013, 0.0036, 8, 4).rx(FRAC_PI_2).at(p + Vec3::Y * 0.006).pt(BRASS)); } } a }

fn build() -> Vec<Asm> { vec![hull(), lines(), wing(-1.0), wing(1.0), rudder(), tell(-1.0), tell(1.0), grips()] }

// ---------- movement ----------
/// Point the folded boat shrinks to: just above the ring.
const HEART: Vec3 = Vec3::new(0.0, 0.05, 0.0);
fn pose(i: usize, f: &Flight) -> Mat4 {
    // in the pack she is a toy boat over the bar; the hull springs to size once the hands are on, everything else hangs on the hull
    let k = f.stage(0.42, 0.72); let hull = gather(HEART, Vec3::splat(lerp(0.20, 1.0, k))); if i == 0 { return hull } if i == 1 { return hull * slack(f, 0.30) } if i == 7 { return Mat4::IDENTITY }
    if i == 4 { return hull * hinge(PINTLE, Vec3::X, 1.75 * (1.0 - f.stage(0.66, 1.0))) * hinge(PINTLE, Vec3::Y, -0.50 * f.bank + 0.05 * f.flutter(5.0, 0.0)) }
    let side = if i == 2 || i == 5 { -1.0 } else { 1.0 }; let lock = flip(LOCK, side);
    // oars from astern to abeam; the sail runs out along them a moment later; brake lifts the free edge, bank loads the outer wing
    let swing = f.stage(0.50, 0.92); let cloth = lerp(0.10, 1.0, f.stage(0.62, 1.0)); let sweep = hinge(lock, Vec3::Y, -side * 1.42 * (1.0 - swing)); let load = 0.035 * f.speed + 0.05 * f.brake + 0.03 * f.bank * side + 0.010 * f.flutter(3.1, 0.3 * side);
    let wing = hull * sweep * hinge(lock, Vec3::Z, side * load) * hinge(lock, flip(oar(1.0) - oar(0.0), side), -side * (0.16 * f.brake + 0.012 * f.flutter(6.3, 0.5 * side))) * gather(lock, vec3(1.0, 1.0, cloth)); if i < 4 { return wing }
    let p = flip(sail(1.0, 1.0), side); wing * hinge(p, Vec3::X, 0.22 * f.flutter(3.7, 0.2 * side) - 0.5 * f.brake) * hinge(p, Vec3::Y, 0.20 * f.flutter(2.9, 0.6 + 0.2 * side) + 0.25 * f.bank)
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn wings_fold_behind_and_rudder_steers() { let tip = flip(TIP, 1.0); let folded = GLIDER.at(3, &Flight::opening(0.3)).transform_point3(tip); assert!(folded.z > 0.1 && folded.x < 0.4, "{folded:?}"); let l = GLIDER.at(2, &Flight::opening(0.3)).transform_point3(flip(TIP, -1.0)); assert!((l.x + folded.x).abs() < 1e-3 && (l.z - folded.z).abs() < 1e-3);
        let back = PINTLE + Vec3::Z * 0.2; let turned = GLIDER.at(4, &Flight { bank: 1.0, ..Flight::REST }).transform_point3(back); assert!(turned.x.abs() > 0.05); }
}
