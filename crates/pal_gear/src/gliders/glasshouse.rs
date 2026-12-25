//! GLASSHOUSE: the gable roof of a small greenhouse, spread to a wide shallow V. Broad glazing bars in old garden green (pale panes melt into river and sky without a dark frame), rows of old overlapping panes with gaps for
//! the sky, a ventilator propped open on its toothed stay, a crimson cast finial, and loose panes on hooks along the lower edge. Our own design.
//! Opening: both halves stand folded like a book, open out, the ventilator knocks up, then the hanging panes drop one after the other.
use super::common::*;
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI};

pub const RIDGE: &str = "gear/glider_glasshouse_ridge"; const HALF_L: &str = "gear/glider_glasshouse_half_l"; const HALF_R: &str = "gear/glider_glasshouse_half_r"; const VENT: &str = "gear/glider_glasshouse_vent"; const LINES: &str = "gear/glider_glasshouse_lines"; const GRIPS: &str = "gear/glider_glasshouse_bar";
const STAY: &str = "gear/glider_glasshouse_stay"; const HANG: [&str; 5] = ["gear/glider_glasshouse_hang_a", "gear/glider_glasshouse_hang_b", "gear/glider_glasshouse_hang_c", "gear/glider_glasshouse_hang_d", "gear/glider_glasshouse_hang_e"];
pub const GLIDER: Glider = Glider { name: "glasshouse", whole: "gear/glider_glasshouse", pieces: &[RIDGE, HALF_L, HALF_R, VENT, HANG[0], HANG[1], HANG[2], HANG[3], HANG[4], STAY, LINES, GRIPS], build, pose };
pub fn entries() -> Vec<Entry> { vec![entry!("gear/glider_glasshouse"), entry!(RIDGE), entry!(HALF_L), entry!(HALF_R), entry!(VENT), entry!(HANG[0]), entry!(HANG[1]), entry!(HANG[2]), entry!(HANG[3]), entry!(HANG[4]), entry!(STAY), entry!(LINES), entry!(GRIPS)] }

// ---------- paints (the baker recognises them by colour) ----------
/// Glass is painted, not see-through: the pack of a glider has no transparent pass. Clear, older and greener, limewashed against the sun, and one crimson pane.
pub const GLASS: Pt = pt(Mat::Plastic, 0xA2C6C4, 0.0); pub const OLD: Pt = pt(Mat::Plastic, 0x6C9EA0, 0.0); pub const LIME: Pt = pt(Mat::Plastic, 0xDDE3DA, 0.0); pub const RUBY: Pt = pt(Mat::Plastic, 0xB23A48, 0.0);
/// Glazing bars in dark garden green, the grey board that replaces a pane, cast iron in deep teal, finial and lever in crimson, lead, brass, plain iron.
pub const BARS: Pt = pt(Mat::WoodPainted, 0x34555A, 0.10); pub const BOARD: Pt = pt(Mat::WoodPainted, 0xA98257, 0.20); pub const TEAL: Pt = pt(Mat::MetalPainted, 0x245860, 0.24); pub const CRIMSON: Pt = pt(Mat::MetalPainted, 0xA62F3C, 0.24);
pub const LEAD: Pt = pt(Mat::GunMetal, 0x7E878C, 0.20); pub const IRON: Pt = pt(Mat::GunMetal, 0x43474D, 0.30); pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.40);
pub const ROPE: Pt = pt(Mat::Fabric, 0xDCD0B0, 0.0); pub const TARRED: Pt = pt(Mat::Fabric, 0x5C6B6B, 0.0);
const BAR: Bar = Bar { ring: BRASS, strap: pt(Mat::Fabric, 0x234E57, 0.0), tail: pt(Mat::Fabric, 0xB03A44, 0.0), buckle: BRASS, bar: BARS, grip: pt(Mat::Leather, 0x74482F, 0.2), cap: TEAL };

// ---------- the roof as a surface ----------
/// Middle of the ridge; the whole roof leans back towards the player so that he sees its panes from behind.
const TOP: Vec3 = Vec3::new(0.0, 1.930, -0.140); const LEAN: f32 = 0.30; const DROP: f32 = 0.205; // slope of the halves, radians
/// Length of a half along the slope, half depth of the roof, where a half begins beside the ridge.
pub const LONG: f32 = 1.745; pub const DEEP: f32 = 0.460; const EAVE_X: f32 = 0.050;
/// Bays between glazing bars and rows of panes; `ROW` is what one pane leaves uncovered of the next.
pub const BAYS: usize = 4; pub const ROWS: usize = 6; pub const ROW: f32 = 0.281; pub const FIRST: f32 = 0.030; pub const BAY: f32 = 2.0 * DEEP / BAYS as f32;
/// Frame of a half: x runs down the slope from the ridge, y along the ridge (backwards on the left, forwards on the right), z stands on the glass.
pub fn half(side: f32) -> Mat4 {
    let q = Quat::from_rotation_x(LEAN) * Quat::from_rotation_z(-DROP * side); let u = q * Vec3::X * side; let n = q * Vec3::Y; let o = TOP + Quat::from_rotation_x(LEAN) * vec3(EAVE_X * side, -0.012, 0.0);
    Mat4::from_cols(u.extend(0.0), n.cross(u).extend(0.0), n.extend(0.0), o.extend(1.0))
}
/// Point on a half: `u` metres from the ridge, `d` metres from the middle towards the player, `h` above the glass.
fn on(side: f32, u: f32, d: f32, h: f32) -> Vec3 { half(side).transform_point3(vec3(u, -side * d, h)) }
/// Flat piece laid on a half: outline in (u, d), `t` thick, its middle `h` above the glass, its lower end lifted by `lift` radians.
fn lay(side: f32, o: &[(f32, f32)], t: f32, h: f32, lift: f32) -> MeshData { let p: Vec<Vec2> = o.iter().map(|q| vec2(q.0, -side * q.1)).collect(); let a = p.iter().fold(f32::MAX, |m, q| m.min(q.x)); slab(&p, &[], t, 0.0).at(vec3(-a, 0.0, 0.0)).rot(Quat::from_rotation_y(-lift)).at(vec3(a, 0.0, h)).transform(half(side)) }
/// Where a point lies on the glazed roof: side, bay, row, metres down the pane and across it. None away from the glass (ventilator, loose panes). For the painter.
pub fn pane_at(p: Vec3) -> Option<(f32, usize, usize, f32, f32)> { let side = if p.x < 0.0 { -1.0 } else { 1.0 }; let l = half(side).inverse().transform_point3(p); let (u, d) = (l.x - FIRST, -side * l.y + DEEP); if l.z.abs() > 0.032 || u < 0.0 || !(0.0..2.0 * DEEP).contains(&d) { return None } let (r, k) = ((u / ROW) as usize, (d / BAY) as usize); (r < ROWS + 1 && k < BAYS).then(|| (side, k, r.min(ROWS - 1), u - r.min(ROWS - 1) as f32 * ROW, d - k as f32 * BAY)) }
/// Bar on a half between two points (u, d), `w` wide on the glass, from `h0` to `h1`.
fn rail(side: f32, p: (f32, f32), q: (f32, f32), w: f32, h0: f32, h1: f32, bevel: f32) -> MeshData { let h = (h0 + h1) * 0.5; let along = on(side, q.0, q.1, h) - on(side, p.0, p.1, h); let n = half(side).transform_vector3(Vec3::Z); beam(on(side, p.0, p.1, h), on(side, q.0, q.1, h), n.cross(along), w, h1 - h0, bevel) }

/// What fills each place, from the front bay to the one next to the player, from the ridge down.
#[derive(Clone, Copy, PartialEq)] pub enum Slot { Sky, Clear, Old, Lime, Broken, Board }
use Slot::*;
/// Left and right roof. The two bays under the ventilator start open.
const PANES: [[[Slot; ROWS]; BAYS]; 2] = [
    [[Clear, Old, Clear, Sky, Clear, Sky], [Clear, Lime, Sky, Clear, Broken, Old], [Old, Clear, Sky, Clear, Sky, Clear], [Clear, Sky, Broken, Old, Lime, Clear]],
    [[Clear, Sky, Old, Clear, Sky, Sky], [Sky, Sky, Clear, Clear, Lime, Clear], [Sky, Sky, Old, Board, Sky, Broken], [Lime, Clear, Clear, Sky, Clear, Old]]];
fn half_roof(side: f32) -> Asm {
    let mut a = Asm::default(); let s = (side > 0.0) as usize;
    // glazing bars: a deep rib under the glass, a narrow cap above it; the outer two are heavier and run on past the eave to sawn ends of their own length
    for k in 0..=BAYS { let d = -DEEP + k as f32 * BAY; let outer = k == 0 || k == BAYS; let end = LONG + [0.022, 0.010, 0.030, 0.014, 0.026][(k * 2 + s) % 5]; let w = if outer { 0.072 } else { 0.050 };
        a.add(rail(side, (0.0, d), (end, d), w, if outer { -0.050 } else { -0.040 }, 0.002, 0.004).pt(BARS)); a.add(rail(side, (0.0, d), (end - 0.012, d), w * 0.74, 0.0, 0.024, 0.004).pt(BARS)); }
    // plate at the ridge, purlin under the middle, eave plate; a brass strap where purlin and bars cross
    a.add(rail(side, (0.014, -DEEP - 0.02), (0.014, DEEP + 0.02), 0.050, -0.040, 0.030, 0.004).pt(BARS)); a.add(rail(side, (LONG * 0.52, -DEEP - 0.03), (LONG * 0.52, DEEP + 0.03), 0.034, -0.082, -0.036, 0.004).pt(BARS)); a.add(rail(side, (LONG - 0.020, -DEEP - 0.03), (LONG - 0.020, DEEP + 0.03), 0.064, -0.066, -0.010, 0.004).pt(BARS));
    for k in 0..=BAYS { let d = -DEEP + k as f32 * BAY; let p: Vec<Vec3> = [(-0.030, -0.036), (-0.030, -0.086), (0.030, -0.086), (0.030, -0.036)].iter().map(|q| on(side, LONG * 0.52 + q.0, d + 0.020, q.1)).collect(); a.add(strap(&p, on(side, 0.0, 1.0, 0.0) - on(side, 0.0, 0.0, 0.0), 0.016, 0.004).pt(IRON)); }
    // panes: each lies with its lower end on the next one, held by two clips; no two at quite the same angle
    for (k, bay) in PANES[s].iter().enumerate() { for (r, fill) in bay.iter().enumerate() { if *fill == Sky { continue }
        let odd = ((k * 5 + r * 3 + s * 2) % 7) as f32 / 6.0 - 0.5; let (u0, u1) = (FIRST + r as f32 * ROW, FIRST + (r + 1) as f32 * ROW + 0.022); let (d0, d1) = (-DEEP + k as f32 * BAY + 0.010, -DEEP + (k + 1) as f32 * BAY - 0.010); let lift = 0.026 + 0.010 * odd;
        let clear = [(u0, d0), (u1 + 0.006 * odd, d0), (u1 - 0.006 * odd, d1), (u0, d1)];
        match fill {
            // a jagged corner is gone, the outer one of the pane towards the player
            Broken => { let (w, l) = (d1 - d0, u1 - u0); a.add(lay(side, &[(u0, d0), (u1, d0), (u1, d0 + w * 0.30), (u1 - l * 0.22, d0 + w * 0.42), (u1 - l * 0.18, d0 + w * 0.55), (u1 - l * 0.56, d0 + w * 0.70), (u1 - l * 0.50, d1), (u0, d1)], 0.0060, 0.005, lift).pt(GLASS)); }
            Board => { for (i, (x0, x1)) in [(0.0f32, 0.49f32), (0.51, 1.0)].into_iter().enumerate() { let e = 0.010 * i as f32; a.add(lay(side, &[(u0 + e, lerp(d0, d1, x0)), (u1 + 0.030 - e, lerp(d0, d1, x0)), (u1 + 0.022 + e, lerp(d0, d1, x1)), (u0 + e, lerp(d0, d1, x1))], 0.014, 0.012, lift).pt(BOARD)); } for u in [u0 + 0.05, u1 - 0.05] { a.add(rail(side, (u, d0 - 0.004), (u, d1 + 0.004), 0.030, 0.020, 0.032, 0.002).pt(BOARD)); } }
            _ => { a.add(lay(side, &clear, 0.0060, 0.005, lift).pt(match fill { Old => OLD, Lime => LIME, _ => GLASS })); } }
        if *fill != Board { for x in [0.22f32, 0.78] { a.add(rail(side, (u1 - 0.016, lerp(d0, d1, x)), (u1 + 0.008, lerp(d0, d1, x)), 0.012, 0.006, 0.018, 0.0).pt(LEAD)); } } } }
    // gutter at the eave: half a pipe on three brackets, with a cut in the middle where it was once shortened
    let e = LONG + 0.056; for (d0, d1) in [(-DEEP - 0.050, 0.090), (0.105, DEEP + 0.030)] { let g = grid(6, 1, |x, y| { let t = (x - 0.5) * PI * 1.04; on(side, e + 0.036 * t.sin(), lerp(d0, d1, y), -0.024 - 0.036 * t.cos()) }); a.add(cloth(&g, 0.0045, half(side).transform_vector3(Vec3::NEG_Z)).pt(TEAL)); }
    for d in [-DEEP + 0.02, 0.02, DEEP - 0.04] { let p: Vec<Vec3> = [(-0.056, -0.040), (-0.044, -0.052), (-0.022, -0.066), (0.0, -0.070), (0.026, -0.060), (0.040, -0.034), (0.040, -0.014)].iter().map(|q| on(side, e + q.0, d, q.1)).collect(); a.add(strap(&p, on(side, 0.0, 1.0, 0.0) - on(side, 0.0, 0.0, 0.0), 0.020, 0.006).pt(IRON)); }
    if side > 0.0 { // curb of the ventilator opening
        a.add(rail(side, (VENT_B, VENT_D0), (VENT_B, VENT_D1), 0.026, -0.030, 0.022, 0.003).pt(BARS)); }
    a
}

// ---------- the ventilator ----------
/// The flap covers two bays of the right half from the ridge to VENT_B, stands open by VENT_UP.
const VENT_B: f32 = FIRST + 2.0 * ROW; const VENT_D0: f32 = -BAY; const VENT_D1: f32 = BAY; const VENT_UP: f32 = 0.62;
/// Hinge line of the flap: a point and its direction.
fn vent_pin() -> (Vec3, Vec3) { (on(1.0, 0.040, 0.0, 0.040), (on(1.0, 0.0, 1.0, 0.0) - on(1.0, 0.0, 0.0, 0.0)).normalize()) }
fn vent() -> Asm {
    let mut a = Asm::default(); let (u0, u1) = (0.046, VENT_B + 0.034); let (d0, d1) = (VENT_D0 - 0.012, VENT_D1 + 0.012); let h = 0.034;
    // frame, one middle bar, one cross bar; the panes lie in the rebate
    for d in [d0 + 0.016, 0.0, d1 - 0.016] { a.add(rail(1.0, (u0, d), (u1, d), if d == 0.0 { 0.040 } else { 0.058 }, h, h + 0.034, 0.003).pt(BARS)); } for u in [u0 + 0.018, (u0 + u1) * 0.5, u1 - 0.018] { a.add(rail(1.0, (u, d0), (u, d1), if (u - (u0 + u1) * 0.5).abs() < 0.01 { 0.036 } else { 0.056 }, h - 0.001, h + 0.032, 0.003).pt(BARS)); }
    for (i, p) in [LIME, GLASS, GLASS, OLD].into_iter().enumerate() { let (x, y) = ((i % 2) as f32, (i / 2) as f32); let (l, w) = ((u1 - u0) * 0.5, (d1 - d0) * 0.5); a.add(lay(1.0, &[(u0 + x * l + 0.01, d0 + y * w + 0.01), (u0 + (x + 1.0) * l - 0.01, d0 + y * w + 0.01), (u0 + (x + 1.0) * l - 0.01, d0 + (y + 1.0) * w - 0.01), (u0 + x * l + 0.01, d0 + (y + 1.0) * w - 0.01)], 0.006, h + 0.016, 0.0).pt(p)); }
    // iron corner plates, two strap hinges, the lifting ring
    for (u, d) in [(u1 - 0.020, d0 + 0.018), (u1 - 0.020, d1 - 0.018)] { a.add(rail(1.0, (u - 0.030, d), (u + 0.018, d), 0.040, h + 0.030, h + 0.037, 0.0).pt(IRON)); } for d in [-0.150f32, 0.150] { a.add(rail(1.0, (0.020, d), (0.190, d), 0.022, h + 0.028, h + 0.038, 0.002).pt(TEAL)); a.add(tube(&[on(1.0, 0.040, d - 0.022, 0.040), on(1.0, 0.040, d + 0.022, 0.040)], &[0.0115], 8).pt(TEAL)); }
    let (p, d) = vent_pin(); Asm(a.0.transform(hinge(p, d, vent_way() * VENT_UP)))
}
/// Sense in which the flap opens about its hinge line.
fn vent_way() -> f32 { let (p, d) = vent_pin(); let q = on(1.0, 0.5, 0.0, 0.0); let n = half(1.0).transform_vector3(Vec3::Z); if (hinge(p, d, 0.1).transform_point3(q) - q).dot(n) > 0.0 { 1.0 } else { -1.0 } }
/// Lower and upper end of the stay: on the curb, and under the free edge of the open flap.
fn props() -> (Vec3, Vec3) { let (p, d) = vent_pin(); (on(1.0, VENT_B - 0.016, 0.030, 0.012), hinge(p, d, vent_way() * VENT_UP).transform_point3(on(1.0, VENT_B - 0.030, 0.030, 0.030))) }
/// The stay: a toothed crimson lever that stands on the curb and holds the flap. A piece of its own, because it appears only when the flap is up.
fn stay() -> MeshData {
    let (_, d) = vent_pin(); let (foot, top) = props(); let l = foot.distance(top) + 0.075;
    // outline along the lever: teeth on one side, a ball grip at the lower end
    let mut o: Vec<(f32, f32)> = vec![(0.0, -0.010), (l, -0.010), (l, 0.004)]; for i in (0..9).rev() { let x = 0.045 + (l - 0.070) * i as f32 / 9.0; let w = (l - 0.070) / 9.0; o.push((x + w, 0.008)); o.push((x + w * 0.55, 0.019)); } o.push((0.030, 0.010)); o.push((0.0, 0.010));
    let y = (top - foot).normalize_or(Vec3::Y); let z = (d - y * d.dot(y)).normalize_or(Vec3::Z); let m = Mat4::from_cols(y.extend(0.0), z.cross(y).extend(0.0), z.extend(0.0), (foot - y * 0.030).extend(1.0));
    slab(&pts(&o), &[], 0.012, 0.0).transform(m).pt(CRIMSON).with(turn(&[(0.0, -0.016), (0.012, -0.011), (0.016, 0.0), (0.012, 0.011), (0.0, 0.016)], 0.0, 8).at(foot - y * 0.040).pt(BRASS))
}

// ---------- the ridge ----------
fn lean() -> Mat4 { hinge(TOP, Vec3::X, LEAN) }
/// Turned finial, standing on the ridge at `z`, `k` times its full size.
fn finial(z: f32, k: f32) -> MeshData { turn(&[(0.0, 0.0), (0.050, 0.0), (0.050, 0.016), (0.030, 0.026), (0.020, 0.052), (0.034, 0.070), (0.034, 0.078), (0.018, 0.092), (0.030, 0.112), (0.047, 0.140), (0.044, 0.172), (0.026, 0.200), (0.014, 0.226), (0.018, 0.236), (0.011, 0.250), (0.0, 0.300)], 0.0, 14).scaled(Vec3::splat(k)).at(TOP + vec3(0.0, 0.052, z)) }
fn ridge() -> Asm {
    let mut a = Asm::default(); let at = |x: f32, y: f32, z: f32| TOP + vec3(x, y, z); let e = DEEP + 0.060;
    // ridge tree under a rolled lead cap that is dressed down on both sides
    a.add(block(0.052, 0.105, e * 2.0, 0.006).at(at(0.0, -0.030, 0.0)).pt(BARS)); let cap = grid(8, 6, |x, y| { let t = (x - 0.5) * 2.0; let roll = (1.0 - (t / 0.36).powi(2)).max(0.0).sqrt() * 0.026; at(t * 0.100, 0.044 - 0.024 * t.abs() + roll + 0.0025 * (y * 19.0 + t * 3.0).sin(), lerp(-e + 0.010, e - 0.010, y)) }); a.add(cloth(&cap, 0.006, Vec3::Y).pt(LEAD));
    // cresting: a cast comb of loops and points, one point broken off
    a.add(block(0.014, 0.018, e * 1.72, 0.002).at(at(0.0, 0.074, -0.030)).pt(TEAL)); for i in 0..9 { let z = -e * 0.80 + i as f32 * 0.094; a.add(torus(0.030, 0.0068, 10, 4).rz(FRAC_PI_2).at(at(0.0, 0.106, z)).pt(TEAL)); if i != 5 { a.add(turn(&[(0.0, 0.0), (0.0095, 0.0), (0.0125, 0.016), (0.0, 0.050)], 0.0, 6).at(at(0.0, 0.130, z)).pt(TEAL)); } }
    // cast end plates with a scroll knee under each side, and the finials: a tall one towards the player, a small one in front
    for z in [-e - 0.004, e + 0.004] { a.add(slab(&rnd(&[(-0.082, -0.030, 0.0), (0.0, -0.150, 0.030), (0.082, -0.030, 0.0), (0.066, 0.040, 0.012), (-0.066, 0.040, 0.012)], 3), &[], 0.018, 0.004).at(at(0.0, 0.0, z)).pt(TEAL)); a.add(bolt(at(0.0, -0.010, z + 0.009 * z.signum()), Vec3::Z * z.signum(), 0.0120).pt(BRASS)); a.add(bolt(at(0.0, -0.075, z + 0.009 * z.signum()), Vec3::Z * z.signum(), 0.0120).pt(BRASS)); }
    a.add(finial(e - 0.045, 1.0).pt(CRIMSON)); a.add(finial(-e + 0.045, 0.62).pt(CRIMSON));
    Asm(a.0.transform(lean()))
}
/// Hexagon bolt standing on `p` along `n`.
fn bolt(p: Vec3, n: Vec3, r: f32) -> MeshData { rod(r, r * 0.8, 0.0, 6).rot(Quat::from_rotation_arc(Vec3::Y, n)).at(p) }

// ---------- hanging panes ----------
/// side, metres down the slope, width, height, length of the hooks, paint: all different, none in the middle of the view.
const LOOSE: [(f32, f32, f32, f32, f32, Pt); 5] = [(-1.0, 1.585, 0.200, 0.250, 0.060, GLASS), (-1.0, 1.130, 0.235, 0.215, 0.120, OLD), (-1.0, 0.600, 0.190, 0.200, 0.050, LIME), (1.0, 1.020, 0.185, 0.270, 0.085, RUBY), (1.0, 1.530, 0.240, 0.205, 0.045, OLD)];
/// Where pane `i` hangs: middle between its two hooks under the edge bar next to the player.
fn nail(i: usize) -> Vec3 { let l = LOOSE[i]; on(l.0, l.1, DEEP, -0.050) }
fn hanging(i: usize) -> Asm {
    let mut a = Asm::default(); let (side, u, w, h, drop, paint) = LOOSE[i]; let t = on(side, u + 0.5, DEEP, 0.0) - on(side, u - 0.5, DEEP, 0.0); let across = vec3(t.x, 0.0, t.z).normalize_or(Vec3::X); let c = nail(i);
    // the pane hangs upright; one lower corner is clipped, and it is a little out of level
    let tilt = Quat::from_rotation_arc(Vec3::X * across.x.signum(), across) * Quat::from_rotation_z([0.05, -0.04, 0.03, 0.02, 0.05][i]); let y = -drop - h * 0.5; let k = 0.22 * h.min(w);
    a.add(slab(&pts(&[(-w * 0.5, -h * 0.5), (w * 0.5 - k, -h * 0.5), (w * 0.5, -h * 0.5 + k), (w * 0.5, h * 0.5), (-w * 0.5, h * 0.5)]), &[], 0.0065, 0.0).rot(tilt).at(c + Vec3::Y * y).pt(paint));
    // lead binding along the top with two loops, wire hooks up to the bar
    a.add(block(w + 0.008, 0.024, 0.014, 0.0).rot(tilt).at(c + Vec3::Y * y + tilt * (Vec3::Y * (h * 0.5 - 0.008))).pt(LEAD));
    for s in [-0.32f32, 0.32] { let p = c + Vec3::Y * y + tilt * vec3(s * w, h * 0.5 + 0.002, 0.0); let q = on(side, u + s * w * side, DEEP, -0.046); a.add(tube(&[p - Vec3::Y * 0.004, p + vec3(0.0, 0.012, 0.010), p + Vec3::Y * 0.026, q - Vec3::Y * 0.012, q + vec3(0.0, 0.006, 0.012)], &[0.0042], 5).pt(IRON)); a.add(torus(0.0095, 0.0030, 7, 3).rx(FRAC_PI_2).at(q).pt(BRASS)); }
    a
}
fn build() -> Vec<Asm> { let mut v = vec![ridge(), half_roof(-1.0), half_roof(1.0), vent()]; v.extend((0..LOOSE.len()).map(hanging)); v.push(Asm(stay())); v.push(lines()); let mut g = Asm::default(); bar(&mut g, &BAR); v.push(g); v }
/// Eyes for the lines, right side: ridge ends, purlin ends, eave.
fn pins(side: f32) -> [Vec3; 4] { let e = lean().transform_point3(TOP + vec3(0.0, -0.140, if side < 0.0 { -DEEP } else { DEEP })); [e, on(side, LONG * 0.52, -DEEP + 0.03, -0.094), on(side, LONG * 0.52, DEEP - 0.03, -0.094), on(side, LONG - 0.02, 0.02, -0.078)] }
fn lines() -> Asm { let mut a = Asm::default(); for side in [-1.0f32, 1.0] { for p in pins(side) { line(&mut a, p, 0.0052, ROPE, TARRED); a.add(torus(0.0140, 0.0040, 8, 3).rx(FRAC_PI_2).at(p + Vec3::Y * 0.008).pt(BRASS)); } } a }

// ---------- movement ----------
/// Point the folded roof shrinks to: just above the ring.
const HEART: Vec3 = Vec3::new(0.0, 0.10, 0.0);
fn pose(i: usize, f: &Flight) -> Mat4 {
    // a shut book of glass over the bar; it springs to size once the hands are on
    let body = gather(HEART, Vec3::splat(lerp(0.17, 1.0, f.stage(0.42, 0.68)))); if i == 0 { return body } if i == 10 { return body * slack(f, 0.22) } if i >= 11 { return Mat4::IDENTITY }
    let side = if i == 1 || (4..=6).contains(&i) { -1.0 } else { 1.0 }; let axis = lean().transform_vector3(Vec3::Z); let root = on(side, 0.0, 0.0, -0.030);
    // the pages open; load bends the ends up a little, brake lifts the edge towards the player
    let load = 0.018 * f.speed + 0.040 * f.brake + 0.026 * f.bank * side + 0.007 * f.flutter(3.7, 0.3 * side); let page = body * hinge(root, axis, side * (1.60 * (1.0 - f.stage(0.50, 0.88)) + load)) * hinge(root, on(side, 1.0, 0.0, 0.0) - on(side, 0.0, 0.0, 0.0), -side * 0.06 * f.brake); if i < 3 { return page }
    // the ventilator lies shut on the glass, knocks up at the end, rattles in the wind and opens wider under brake
    let (p, d) = vent_pin(); let flap = hinge(p, d, vent_way() * (VENT_UP * (f.stage(0.80, 0.94) - 1.0) + 0.16 * f.brake + 0.030 * f.flutter(6.1, 0.2))); if i == 3 { return page * flap }
    // the stay grows out of the curb once the flap is nearly up; its head follows the flap
    if i == 9 { let (foot, top) = props(); let (a, b) = (top - foot, flap.transform_point3(top) - foot); let out = smoothstep(0.86, 0.97, f.open); let k = lerp(1.0, b.length() / a.length().max(1e-3), out); return page * Mat4::from_translation(foot) * Mat4::from_quat(Quat::from_rotation_arc(a.normalize_or(Vec3::Y), b.normalize_or(Vec3::Y))) * Mat4::from_translation(-foot) * gather(foot, Vec3::splat(k * out)) }
    // a loose pane is stowed up under the roof, drops when its turn comes and then swings from its hooks
    let k = i - 4; let c = nail(k); let turn = [2.0f32, 1.0, 0.0, 1.5, 2.5][k]; let out = f.stage(0.66 + 0.06 * turn, 0.84 + 0.06 * turn); let along = on(side, 1.0, DEEP, 0.0) - on(side, 0.0, DEEP, 0.0); let along = vec3(along.x, 0.0, along.z) * side;
    page * hinge(c, along, 1.45 * (1.0 - out) - 0.26 * f.speed + 0.30 * f.brake + 0.16 * f.flutter(1.6 + 0.23 * k as f32, 0.17 * k as f32)) * hinge(c, Vec3::Z, 0.22 * f.bank + 0.05 * f.flutter(1.1, 0.3 * k as f32))
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn halves_fold_like_a_book_and_the_view_stays_free() {
        for (i, side) in [(1, -1.0f32), (2, 1.0)] { let end = GLIDER.at(i, &Flight::opening(0.3)).transform_point3(on(side, LONG, 0.0, 0.0)); assert!(end.x.abs() < 0.12 && end.y > 0.5, "{end:?}"); }
        // the crosshair looks through under the ridge, in every swing of the loose panes
        for f in [Flight::REST, Flight { speed: 1.0, time: 0.7, ..Flight::REST }, Flight { bank: 1.0, ..Flight::REST }, Flight { bank: -1.0, brake: 1.0, ..Flight::REST }] { for i in 0..10 { let m = GLIDER.at(i, &f); for v in &(GLIDER.build)()[i].0.verts { let p = m.transform_point3(v.p()); assert!(p.x.abs() > 0.44 || p.y > 1.27, "piece {i} hangs into the view: {p:?}") } } }
    }
}
