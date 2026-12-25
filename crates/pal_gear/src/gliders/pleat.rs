//! PLEAT: two fans of folded sailcloth left and right of a short mast, deep knife pleats with a light and a shaded side, the outer edge cut like a flight
//! of stairs. Every crease is straight and every face flat. Signature: the brass pivot, a surveyor's quadrant with rivets. Our own design.
//! Opening: both fans stand shut and upright against the mast, then sweep out about the pivot, one sector after the other.
use super::common::*;
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::FRAC_PI_2;

const MAST: &str = "gear/glider_pleat_mast"; const L0: &str = "gear/glider_pleat_l0"; const L1: &str = "gear/glider_pleat_l1"; const L2: &str = "gear/glider_pleat_l2"; const R0: &str = "gear/glider_pleat_r0"; const R1: &str = "gear/glider_pleat_r1"; const R2: &str = "gear/glider_pleat_r2";
const LINES_L: &str = "gear/glider_pleat_lines_l"; const LINES_R: &str = "gear/glider_pleat_lines_r"; const STAY: &str = "gear/glider_pleat_stay"; const TAG: &str = "gear/glider_pleat_tag"; const GRIPS: &str = "gear/glider_pleat_bar";
pub const GLIDER: Glider = Glider { name: "pleat", whole: "gear/glider_pleat", pieces: &[MAST, L0, L1, L2, R0, R1, R2, LINES_L, LINES_R, STAY, TAG, GRIPS], build, pose };
pub fn entries() -> Vec<Entry> { vec![entry!("gear/glider_pleat"), entry!(MAST), entry!(L0), entry!(L1), entry!(L2), entry!(R0), entry!(R1), entry!(R2), entry!(LINES_L), entry!(LINES_R), entry!(STAY), entry!(TAG), entry!(GRIPS)] }

// ---------- paints (the baker recognises them by colour) ----------
/// Folded sailcloth, the one fold cut from an old sea chart, hem tape on the cut edge.
pub const SAIL: Pt = pt(Mat::Fabric, 0xF1EBDD, 0.0); pub const CHART: Pt = pt(Mat::Fabric, 0xCFE0DC, 0.0); pub const HEM: Pt = pt(Mat::Fabric, 0x22305A, 0.0); pub const TAGGED: Pt = pt(Mat::Fabric, 0xF3B62E, 0.0);
/// Laminated ribs, the dark mast with its yellow line.
pub const RIB: Pt = pt(Mat::WoodPainted, 0xB98652, 0.24); pub const DARK: Pt = pt(Mat::WoodPainted, 0x4A3226, 0.24); pub const YELLOW: Pt = pt(Mat::WoodPainted, 0xF2B62A, 0.24);
pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.40); pub const CORD: Pt = pt(Mat::Fabric, 0xD9C79C, 0.0); pub const TARRED: Pt = pt(Mat::Fabric, 0x4B3A2A, 0.0); pub const STEEL: Pt = pt(Mat::GunMetal, 0x59616C, 0.20);
const BAR: Bar = Bar { ring: BRASS, strap: pt(Mat::Fabric, 0x24345E, 0.0), tail: TAGGED, buckle: BRASS, bar: DARK, grip: pt(Mat::Leather, 0x5E3B2A, 0.2), cap: BRASS };

// ---------- the plane of the fans ----------
/// Middle of the pivot; the plane rises towards the front by this angle.
pub const PIVOT: Vec3 = Vec3::new(0.0, 1.39, 0.11); const RAKE: f32 = 0.62;
/// Axes of the plane: up along the mast, and out of the cloth towards the sky.
fn axes() -> (Vec3, Vec3) { let (s, c) = RAKE.sin_cos(); (vec3(0.0, s, -c), vec3(0.0, c, s)) }
/// Each fan is lifted a little about the mast, so that both together form a shallow V.
const LIFT: f32 = 0.13;
/// Glider space from the plane of the right fan: `x` out, `y` along the mast, `n` above the cloth.
fn at(x: f32, y: f32, n: f32) -> Vec3 { let (up, sky) = axes(); let (s, c) = LIFT.sin_cos(); PIVOT + Vec3::X * (x * c - n * s) + sky * (x * s + n * c) + up * y }
/// Plane coordinates of a point, both fans mirrored to the right one.
pub fn local(p: Vec3) -> Vec3 { let (up, sky) = axes(); let (s, c) = LIFT.sin_cos(); let q = vec3(p.x.abs(), p.y, p.z) - PIVOT; let (a, b) = (q.x, q.dot(sky)); vec3(a * c + b * s, q.dot(up), b * c - a * s) }

/// The same for things that lie flat on the mast and do not share the V: x to the right, up along the mast, out towards the sky.
pub fn flat(p: Vec3) -> Vec3 { let (up, sky) = axes(); let q = p - PIVOT; vec3(q.x, q.dot(up), q.dot(sky)) }

// ---------- stairs and pleats ----------
/// The flight of stairs: treads end at these x, risers at these heights. One stair = one sector = one stiff piece.
pub const STEPS: usize = 3; const TREAD: [f32; STEPS + 1] = [0.20, 0.78, 1.33, 1.835]; const RISER: [f32; STEPS + 1] = [1.34, 0.95, 0.57, 0.20];
/// Pleats of a sector: creases on its outer edge, in turn valley and ridge. Ridge 5 is the corner of the stair.
pub const CREASES: usize = 9; const CORNER: usize = 5;
/// Depth of the pleats where they are deepest, half of it up and half down. There, a hand before the outer edge, the hem begins: it is pressed flat, or the
/// folds would turn the stairs into saw teeth.
const DEEP: f32 = 0.034; const BEND: f32 = 0.90; const FLAT: f32 = 0.22;
fn depth(t: f32) -> f32 { if t < BEND { lerp(0.12, 1.0, t / BEND) } else { lerp(1.0, FLAT, (t - BEND) / (1.0 - BEND)) } }
/// Crease `k` of sector `i` at the outer edge, plane coordinates; the sign of `n` tells ridge from valley.
pub fn edge(i: usize, k: usize) -> Vec3 {
    let i = i.min(STEPS - 1); let (x0, x1, y0, y1) = (TREAD[i], TREAD[i + 1], RISER[i], RISER[i + 1]); let (w, h) = (x1 - x0, y0 - y1);
    // wide faces look inwards and catch the light, narrow ones fall away steeply
    let p = match k { 0 => vec2(x0, y0), 1 => vec2(x0 + w * 0.25, y0), 2 => vec2(x0 + w * 0.37, y0), 3 => vec2(x0 + w * 0.63, y0), 4 => vec2(x0 + w * 0.75, y0), CORNER => vec2(x1, y0), 6 => vec2(x1, y0 - h * 0.20), 7 => vec2(x1, y0 - h * 0.76), _ => vec2(x1, y1) };
    vec3(p.x, p.y, if k % 2 == 1 { DEEP } else { -DEEP })
}
/// Point on a crease, `t` 0 at the pivot .. 1 at the outer edge. The creases do not meet: the cloth ends on a ring round the pivot.
const INNER: f32 = 0.150;
fn crease(i: usize, k: usize, t: f32) -> Vec3 { let e = edge(i, k); let r = vec2(e.x, e.y).length(); let s = lerp(INNER / r, 1.0, t); at(e.x * s, e.y * s, e.z * depth(t)) }
/// Angle of the middle of a sector from the mast.
fn middle(i: usize) -> f32 { let e = edge(i, CORNER); e.x.atan2(e.y) }

fn sector(side: f32, i: usize) -> Asm {
    let mut a = Asm::default(); let (_, sky) = axes(); let left = side < 0.0;
    // cloth: eight flat faces; on the left the middle stair was replaced by a piece of an old sea chart
    let rows: Vec<Vec<Vec3>> = [0.0f32, 0.45, 0.9, 1.0].iter().map(|t| (0..CREASES).map(|k| crease(i, k, *t)).collect()).collect(); a.add(cloth(&rows, 0.009, sky).pt(if left && i == 1 { CHART } else { SAIL }));
    // hem: tape folded over the cut edge, it follows the zigzag
    let zig: Vec<Vec3> = (0..CREASES).map(|k| crease(i, k, 1.0) - sky * 0.004).collect(); for w in zig.windows(2) { a.add(beam(w[0], w[1], sky, 0.017, 0.012, 0.0).pt(HEM)); }
    // ribs: laminated slats, on the ridges above the cloth, in the valleys below it from a third of the way on, or the pivot would be all wood; brass shoes at the ridges
    for k in 0..CREASES { if k == 0 && i > 0 { continue } let ridge = k % 2 == 1; let n = if ridge { sky * 0.006 } else { sky * -0.016 }; let main = i == 0 && k == 0 || i == STEPS - 1 && k == CREASES - 1; let (p, m, q) = (crease(i, k, if ridge || main { -0.02 } else { 0.30 }) + n, crease(i, k, BEND) + n, crease(i, k, 1.0) + n); let q = q + (q - m).normalize_or(Vec3::X) * if ridge { 0.012 } else { 0.002 };
        let w = if main { 0.030 } else if ridge { 0.018 } else { 0.014 }; let round = if ridge || main { 0.002 } else { 0.0 }; a.add(beam(p, m, sky, 0.012, w * 0.88, round).pt(RIB)); a.add(beam(m, q, sky, 0.012, w, 0.0).pt(RIB));
        if ridge { let d = (q - m).normalize_or(Vec3::X); a.add(beam(q - d * 0.038, q + d * 0.006, sky, 0.019, w + 0.007, 0.003).pt(BRASS)); } }
    // cord threaded through the pleats, twice: over the ridges, down into the valleys, knotted round every ridge
    for t in [0.52f32, 0.86] { let mut v = vec![]; for k in 0..CREASES { v.push(crease(i, k, t) + sky * if k % 2 == 1 { 0.021 } else { 0.010 }); } a.add(tube(&v, &[0.0055], 4).pt(CORD)); for k in [1usize, 3, 5, 7] { let (c, d) = (crease(i, k, t) + sky * 0.007, (crease(i, k, 1.0) - crease(i, k, 0.0)).normalize_or(Vec3::X)); a.add(tube(&[c - d * 0.013, c - d * 0.006, c + d * 0.006, c + d * 0.013], &[0.0120, 0.0155, 0.0155, 0.0120], 6).pt(CORD)); } }
    if left { a.0 = std::mem::take(&mut a.0).scaled(vec3(-1.0, 1.0, 1.0)); } a
}
/// Mast with the yellow line, the quadrant of the pivot and the masthead.
fn mast() -> Asm {
    let mut a = Asm::default(); let (up, sky) = axes(); let p = |y: f32, n: f32| PIVOT + up * y + sky * n; let lay = Quat::from_mat3(&Mat3::from_cols(Vec3::X, up, sky)); // XY outlines lie in the plane of the fans, their front looks at the sky
    // two dark cheeks and the yellow batten between them, standing a little proud
    for s in [-1.0f32, 1.0] { a.add(beam(p(-0.15, 0.0) + Vec3::X * 0.024 * s, p(1.46, 0.0) + Vec3::X * 0.020 * s, Vec3::X, 0.024, 0.050, 0.004).pt(DARK)); }
    a.add(beam(p(-0.14, 0.012), p(1.50, 0.012), Vec3::X, 0.024, 0.068, 0.003).pt(YELLOW));
    // brass bands, masthead with a sheave
    for y in [-0.135f32, 0.46, 0.90, 1.36] { a.add(beam(p(y, 0.008), p(y + 0.034, 0.008), Vec3::X, 0.080 - y * 0.006, 0.084, 0.004).pt(BRASS)); }
    a.add(slab(&[vec2(-0.034, 0.0), vec2(0.034, 0.0), vec2(0.034, 0.055), vec2(0.0, 0.092), vec2(-0.034, 0.055)], &[ngon(0.0, 0.045, 0.013, 8, 0.5)], 0.030, 0.003).rot(lay).at(p(1.48, 0.008)).pt(BRASS));
    // quadrant: a brass sector plate above and below the fans, a boss, seven rivets
    let arc = |r: f32| { let mut v = vec![vec2(-0.045, -0.100), vec2(0.045, -0.100)]; for j in 0..=16 { let b = lerp(1.62, -1.62, j as f32 / 16.0); v.push(vec2(b.sin() * r, b.cos() * r)); } v };
    a.add(slab(&arc(0.185), &[], 0.008, 0.002).rot(lay).at(p(0.0, 0.056)).pt(BRASS)); a.add(slab(&arc(0.165), &[], 0.010, 0.002).rot(lay).at(p(0.0, -0.052)).pt(STEEL));
    a.add(turn(&[(0.0, -0.075), (0.040, -0.075), (0.040, 0.064), (0.058, 0.064), (0.058, 0.076), (0.040, 0.086), (0.024, 0.088), (0.020, 0.098), (0.0, 0.100)], 0.0, 16).rot(Quat::from_rotation_arc(Vec3::Y, sky)).at(PIVOT).pt(BRASS));
    for j in 0..7 { let b = lerp(-1.35, 1.35, j as f32 / 6.0); a.add(turn(&[(0.0, 0.0), (0.0125, 0.0), (0.0105, 0.006), (0.0, 0.009)], 0.0, 8).rot(Quat::from_rotation_arc(Vec3::Y, sky)).at(PIVOT + Vec3::X * b.sin() * 0.132 + up * b.cos() * 0.132 + sky * 0.060).pt(STEEL)); }
    // stay from the masthead to the foot, tight behind the mast
    a.add(rope(p(1.50, -0.02), p(-0.12, -0.045), 0.0, 0.0045, 5).pt(CORD)); a
}
/// Points where the lines are tied, right side: two on the lowest rib, two on the middle stair.
fn pins() -> [Vec3; 4] { let low = |i: usize, k: usize, t: f32| crease(i, k, t) - axes().1 * 0.026; [low(2, 8, 0.96), low(2, 8, 0.55), low(1, 4, 0.92), low(1, 0, 0.62)] }
fn lines(s: f32) -> Asm { let mut a = Asm::default(); for p in pins() { let p = vec3(p.x * s, p.y, p.z); line(&mut a, p, 0.0050, CORD, TARRED); a.add(torus(0.0165, 0.0050, 8, 4).rx(FRAC_PI_2).at(p + Vec3::Y * 0.010).pt(TARRED)); } a }
/// The two lines from the mast to the ring: they carry the shut fans before the others are out, so they move by themselves.
fn stay() -> Asm { let mut a = Asm::default(); let (up, sky) = axes(); for y in [0.55f32, 1.12] { line(&mut a, PIVOT + up * y - sky * 0.034, 0.0060, CORD, TARRED); } a }
/// Yellow streamer at the masthead with a folded end.
pub fn tie() -> Vec3 { let (up, sky) = axes(); PIVOT + up * 1.52 - sky * 0.004 }
fn tag() -> Asm { let mut a = Asm::default(); let p = tie(); let path: Vec<Vec3> = (0..=9).map(|j| { let t = j as f32 / 9.0; p + vec3(0.012 * (j % 2) as f32, 0.010 + 0.16 * t - 0.018 * (j % 2) as f32, 0.02 + 0.46 * t) }).collect(); a.add(strap(&path, Vec3::X, 0.046, 0.003).pt(TAGGED)); a }
fn grips() -> Asm { let mut a = Asm::default(); bar(&mut a, &BAR); a }

fn build() -> Vec<Asm> { let mut v = vec![mast()]; for s in [-1.0f32, 1.0] { for i in 0..STEPS { v.push(sector(s, i)) } } v.extend([lines(-1.0), lines(1.0), stay(), tag(), grips()]); v }

// ---------- movement ----------
/// Shut fan: its sectors stand one behind the other beside the mast at this angle; each is squeezed to this share of its width, its folds close up.
const SHUT: f32 = 0.035; const SQUEEZE: f32 = 0.10;
/// The four lines of one side: held by the ring, drawn along by the pivot, the lowest and the middle stair wherever those are, as if they were elastic.
fn tug(s: f32, f: &Flight) -> Mat4 {
    let own = |p: Vec3| vec3(p.x * s, p.y, p.z); let [low, _, mid, _] = pins().map(own); let first = if s < 0.0 { 1 } else { 1 + STEPS }; let from = [PIVOT, low, mid].map(|p| p - HUB);
    let [a, b, mut c] = [(0, PIVOT), (first + 2, low), (first + 1, mid)].map(|(k, p)| pose(k, f).transform_point3(p) - HUB);
    // shut fans lie in one plane with the ring: keep a hand's breadth of room, or the lines would be turned inside out
    let hand = Mat3::from_cols(from[0], from[1], from[2]); let n = a.cross(b); if n.length_squared() < 1e-9 { return gather(HUB, Vec3::splat(0.05)) } let n = n.normalize() * hand.determinant().signum(); c += n * (0.03 - c.dot(n)).max(0.0);
    Mat4::from_translation(HUB) * Mat4::from_mat3(Mat3::from_cols(a, b, c) * hand.inverse()) * Mat4::from_translation(-HUB)
}
fn pose(i: usize, f: &Flight) -> Mat4 {
    if i == 11 { return Mat4::IDENTITY }
    // in the pack the shut fans lie as a short staff across the ring; with the hands on the bar the staff swings upright and grows
    let k = smoothstep(0.42, 0.62, f.open); let (up, sky) = axes(); let c = PIVOT + up * 0.66; let lie = 1.0 - smoothstep(0.42, 0.60, f.open);
    let body = Mat4::from_translation((HUB + Vec3::Y * 0.050).lerp(c, k)) * Mat4::from_axis_angle(sky, FRAC_PI_2 * lie) * Mat4::from_scale(Vec3::splat(lerp(0.27, 1.0, k))) * Mat4::from_translation(-c);
    match i {
        0 => body,
        // the side lines run from the ring to the fans, shut or open; the two from the mast hold it from the start
        7 => tug(-1.0, f), 8 => tug(1.0, f), 9 => gather(HUB, vec3(1.0, lerp(0.06, 1.0, k), lerp(0.20, 1.0, k))),
        10 => body * hinge(tie(), Vec3::X, 0.16 * f.flutter(3.7, 0.2) - 0.4 * f.brake) * hinge(tie(), Vec3::Y, 0.22 * f.flutter(2.9, 0.5) + 0.25 * f.bank),
        _ => {
            let (s, j) = if i <= STEPS { (-1.0f32, i.saturating_sub(1)) } else { (1.0, i - STEPS - 1) }; let (ls, lc) = LIFT.sin_cos(); let out = Vec3::X * lc * s + sky * ls; let n = out.cross(up).normalize_or(sky) * s; // axis of the pivot, out of the cloth
            // the lowest sector leaves the mast first and draws the others after it, the left fan a blink behind the right one
            let from = 0.52 + 0.09 * (STEPS - 1 - j) as f32 + if s < 0.0 { 0.02 } else { 0.0 }; let o = smoothstep(from, from + 0.27, f.open); let over = (f.open - 1.0).max(0.0);
            let turn = (SHUT + 0.012 * j as f32 - middle(j)) * (1.0 - o) + over * 0.16 * (j as f32 + 1.0) / STEPS as f32;
            // the fans give upwards under load, the outer sectors most; brake cups them
            let load = (0.018 * f.speed + 0.050 * f.brake + 0.030 * f.bank * s + 0.020 * f.flutter(2.7, 0.2 * j as f32 + 0.08 * s)) * (j as f32 + 1.0) / STEPS as f32;
            let (sa, ca) = middle(j).sin_cos(); let along = out * sa + up * ca; let across = out * ca - up * sa; let to = Mat4::from_cols(across.extend(0.0), along.extend(0.0), n.extend(0.0), PIVOT.extend(1.0)); let fold = Mat4::from_translation(n * (0.030 * (j as f32 - 1.0) * (1.0 - o))) * (to * Mat4::from_scale(vec3(lerp(SQUEEZE, 1.0, o), 1.0, lerp(1.25, 1.0, o))) * to.inverse());
            body * hinge(PIVOT, up, -s * load) * hinge(PIVOT, n, -s * turn) * fold
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn fans_are_straight_stairs_and_shut_upright() {
        for i in 0..STEPS { assert!((edge(i, CORNER).x - TREAD[i + 1]).abs() < 1e-6 && (edge(i, CORNER).y - RISER[i]).abs() < 1e-6); let mut last = -1.0f32; for k in 0..CREASES { let e = edge(i, k); let b = e.x.atan2(e.y); assert!(b > last, "creases cross at {i} {k}"); last = b; let p = at(e.x, e.y, e.z); assert!(local(p).distance(e) < 1e-4) } }
        // the side lines stay tied while the fans open and while the air bends them
        let ps = pins(); for k in 0..=24 { let f = Flight { bank: 0.8, brake: 0.5, time: 1.0, speed: 0.7, ..Flight::opening(0.46 + 0.028 * k as f32) }; for (n, first, s) in [(7usize, 1usize, -1.0f32), (8, 4, 1.0)] { for (p, j, most) in [(ps[0], 2, 0.04f32), (ps[1], 2, 0.04), (ps[2], 1, 0.04), (ps[3], 1, 0.30)] { let p = vec3(p.x * s, p.y, p.z); let d = GLIDER.at(n, &f).transform_point3(p).distance(GLIDER.at(first + j, &f).transform_point3(p)); assert!(d < if f.open >= 1.0 { 0.04 } else { most }, "line off by {d} at {}", f.open) } } }
        let f = Flight::opening(0.50); for (i, s) in [(3usize, -1.0f32), (6, 1.0)] { let e = edge(2, CORNER); let p = at(e.x, e.y, 0.0); let q = (GLIDER.at(0, &f).inverse() * GLIDER.at(i, &f)).transform_point3(vec3(p.x * s, p.y, p.z)); assert!(q.x.abs() < 0.30, "sector {i} is not beside the mast: {q:?}") }
    }
}
