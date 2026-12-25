//! ODDMENT: a beach deck chair, far too big, pressed into service. It flies sideways, so that the player sees its profile from behind: two wooden frames that
//! cross in a flat X, a sheet of striped canvas hanging between the head rail and the front rail, the prop resting in its row of notches, a valance along the
//! canvas and somebody's towel left on the rail. Our own design.
//! Opening: folded it stands upright like a bundle of sticks. The two frames open like scissors, the prop clacks down through three notches, and only then
//! the canvas runs out from the head rail to the front rail and drops into its hang: frame first, cloth second, so that the chair is read at once.
use super::common::*;
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI};

const FRAME_A: &str = "gear/glider_oddment_back"; const FRAME_B: &str = "gear/glider_oddment_seat"; const PROP: &str = "gear/glider_oddment_prop"; const CANVAS: &str = "gear/glider_oddment_canvas"; const TOWEL: &str = "gear/glider_oddment_towel"; const LINES: &str = "gear/glider_oddment_lines"; const GRIPS: &str = "gear/glider_oddment_bar";
pub const GLIDER: Glider = Glider { name: "oddment", whole: "gear/glider_oddment", pieces: &[FRAME_A, FRAME_B, PROP, CANVAS, TOWEL, LINES, GRIPS], build, pose };
pub fn entries() -> Vec<Entry> { vec![entry!("gear/glider_oddment"), entry!(FRAME_A), entry!(FRAME_B), entry!(PROP), entry!(CANVAS), entry!(TOWEL), entry!(LINES), entry!(GRIPS)] }

// ---------- paints (the baker recognises them by colour) ----------
/// Beech, once varnished; the feet dipped in boat paint.
pub const BEECH: Pt = pt(Mat::WoodPainted, 0xC08A54, 0.24); pub const POLE: Pt = pt(Mat::WoodPainted, 0xA8713F, 0.24); pub const DIPPED: Pt = pt(Mat::MetalPainted, 0x2F6A93, 0.22);
pub const CORAL: Pt = pt(Mat::Fabric, 0xE2543D, 0.0); pub const CREAM: Pt = pt(Mat::Fabric, 0xF1E5CB, 0.0); pub const MEND: Pt = pt(Mat::Fabric, 0x3F78A8, 0.0); pub const LEMON: Pt = pt(Mat::Fabric, 0xF0C63E, 0.0); pub const TRIM: Pt = pt(Mat::Fabric, 0x6A3F38, 0.0);
pub const ROPE: Pt = pt(Mat::Fabric, 0xDCCBA2, 0.0); pub const TARRED: Pt = pt(Mat::Fabric, 0x8A6B45, 0.0); pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.40); pub const IRON: Pt = pt(Mat::GunMetal, 0x4B535E, 0.30);
const BAR: Bar = Bar { ring: BRASS, strap: pt(Mat::Fabric, 0x26345A, 0.0), tail: LEMON.hue(0xE9BF3A), buckle: BRASS, bar: POLE, grip: pt(Mat::Leather, 0x74482F, 0.2), cap: BRASS };

// ---------- the profile, seen from behind ----------
/// Back frame from the head rail to its feet; seat frame from its feet to the front rail; the bolt where they cross.
const HEAD: Vec2 = Vec2::new(-1.74, 2.27); const FOOT_A: Vec2 = Vec2::new(1.16, 1.455); const FOOT_B: Vec2 = Vec2::new(-1.26, 1.450); const FRONT: Vec2 = Vec2::new(1.77, 1.985);
/// Planes of the side rails: back frame outside, seat frame inside; the canvas between them.
const REAR: f32 = -0.03; const FORE: f32 = -1.05; const NEST: f32 = 0.064; const CLOTH: (f32, f32) = (FORE + 0.115, REAR - 0.115);
/// Half height and thickness of a rail; how far the canvas hangs.
const HALF: f32 = 0.046; const THICK: f32 = 0.050; const SAG: f32 = 0.60;
fn on(p: Vec2, q: Vec2, x: f32) -> f32 { p.y + (q.y - p.y) * (x - p.x) / (q.x - p.x) }
fn back(x: f32) -> f32 { on(HEAD, FOOT_A, x) }
fn seat(x: f32) -> f32 { on(FOOT_B, FRONT, x) }
fn bolt() -> Vec3 { let (m, n) = ((FOOT_A.y - HEAD.y) / (FOOT_A.x - HEAD.x), (FRONT.y - FOOT_B.y) / (FRONT.x - FOOT_B.x)); let x = (FOOT_B.y - n * FOOT_B.x - HEAD.y + m * HEAD.x) / (m - n); vec3(x, back(x), 0.0) }
/// Where the prop hangs on the back frame, and the walls of the notches in the seat frame; it rests in the third.
const HANG: f32 = -1.10; const NOTCHES: [f32; 5] = [-0.95, -0.84, -0.73, -0.62, -0.51]; const DEEP: f32 = 0.040;
fn rest() -> Vec2 { let x = NOTCHES[2] + 0.018; vec2(x, seat(x) + HALF - DEEP + 0.020) }
/// Outline of a side rail from `p` (left) to `q` (right), ends rounded, with notches in its upper edge.
fn outline(p: Vec2, q: Vec2, h: f32, round: (bool, bool), notches: &[f32]) -> Vec<Vec2> {
    let d = (q - p).normalize_or(Vec2::X); let n = vec2(-d.y, d.x); let mut o = vec![]; let cap = |o: &mut Vec<Vec2>, c: Vec2, a: f32| for i in 0..=4 { let t = a + i as f32 / 4.0 * PI; o.push(c + (d * t.cos() + n * t.sin()) * h) };
    if round.1 { cap(&mut o, q - d * h, -FRAC_PI_2) } else { o.extend([q - n * h, q + n * h]) }
    for x in notches.iter().rev() { let top = |x: f32| p + d * ((x - p.x) / d.x) + n * h; let w = top(*x); o.extend([top(x + 0.088), w - n * DEEP + d * 0.012, w - n * DEEP, w]) }
    if round.0 { cap(&mut o, p + d * h, FRAC_PI_2) } else { o.extend([p + n * h, p - n * h]) } o
}
/// Side rail at depth `z` with its foot end dipped in paint: `foot` 0 left, 1 right.
fn side(a: &mut Asm, p: Vec2, q: Vec2, z: f32, foot: usize, notches: &[f32]) {
    let cut = 0.20; let d = (q - p).normalize_or(Vec2::X); let m = if foot == 0 { p + d * cut } else { q - d * cut }; let (wood, tip) = if foot == 0 { ((m, q), (p, m)) } else { ((p, m), (m, q)) };
    a.add(slab(&outline(wood.0, wood.1, HALF, (foot == 1, foot == 0), notches), &[], THICK, 0.006).at(Vec3::Z * z).pt(BEECH)); a.add(slab(&outline(tip.0, tip.1, HALF + 0.003, (foot == 0, foot == 1), &[]), &[], THICK + 0.006, 0.006).at(Vec3::Z * z).pt(DIPPED));
}
/// Round pole across the chair.
fn across(p: Vec2, z0: f32, z1: f32, r: f32, n: u32) -> MeshData { rod(r, z1 - z0, 0.004, n).rx(FRAC_PI_2).at(vec3(p.x, p.y, z0)) }
fn stud(p: Vec3, r: f32, out: f32) -> MeshData { turn(&[(0.0, 0.0), (r, 0.0), (r, 0.007), (r * 0.62, 0.009), (r * 0.55, 0.020), (0.0, 0.026)], 0.0, 12).rx(FRAC_PI_2 * out).at(p) }

fn frame_a() -> Asm {
    let mut a = Asm::default(); for z in [REAR, FORE] { side(&mut a, HEAD - vec2(0.045, -0.0126), FOOT_A, z, 1, &[]); }
    a.add(across(HEAD, FORE - 0.075, REAR + 0.075, 0.034, 12).pt(POLE)); wrap(&mut a, HEAD); a.add(across(vec2(FOOT_A.x - 0.34, back(FOOT_A.x - 0.34)), FORE, REAR, 0.024, 10).pt(POLE));
    let c = bolt(); for (z, out) in [(REAR + THICK * 0.5, 1.0f32), (FORE - THICK * 0.5, -1.0)] { a.add(stud(c + Vec3::Z * z, 0.040, out).pt(BRASS)); a.add(stud(vec3(HANG, back(HANG), z), 0.026, out).pt(IRON)); }
    // the brass disc every hired chair carries, number painted by the baker
    a.add(rod(0.066, 0.008, 0.002, 20).rx(FRAC_PI_2).at(DISC).pt(BRASS)); a.add(screw(0.008).rx(FRAC_PI_2).at(DISC + vec3(0.0, 0.050, 0.009)).pt(IRON)); a
}
/// Centre of the number disc on the rear rail.
pub const DISC: Vec3 = Vec3::new(-0.62, 1.960, REAR + THICK * 0.5);
fn frame_b() -> Asm {
    let mut a = Asm::default(); for z in [REAR - NEST, FORE + NEST] { side(&mut a, FOOT_B, FRONT + vec2(0.045, 0.0079), z, 0, &NOTCHES); }
    a.add(across(FRONT, FORE - 0.030, REAR + 0.030, 0.034, 12).pt(POLE)); wrap(&mut a, FRONT); a.add(across(vec2(FOOT_B.x + 0.12, seat(FOOT_B.x + 0.12)), FORE + NEST, REAR - NEST, 0.024, 10).pt(POLE)); a
}
fn prop() -> Asm {
    let mut a = Asm::default(); let r = rest(); for z in [REAR + 0.052, FORE - 0.052] { let (p, q) = (vec3(HANG, back(HANG), z), vec3(r.x, r.y, z)); let d = (q - p).normalize_or(Vec3::X); a.add(beam(p - d * 0.045, q + d * 0.050, Vec3::Z, 0.034, 0.062, 0.006).pt(BEECH)); }
    a.add(across(r, FORE - 0.085, REAR + 0.085, 0.017, 10).pt(IRON)); for (z, out) in [(REAR + 0.069, 1.0f32), (FORE - 0.069, -1.0)] { a.add(stud(vec3(HANG, back(HANG), z), 0.024, out).pt(BRASS)); } a
}

// ---------- the canvas ----------
/// Stripes across the canvas: broad coral, narrower cream. Edges as shares of its width.
pub const EDGES: [f32; 8] = [0.0, 0.16, 0.28, 0.44, 0.56, 0.72, 0.84, 1.0]; pub fn stripe(k: usize) -> Pt { if k % 2 == 0 { CORAL } else { CREAM } }
/// Place across the canvas of a depth `z`: 0 front edge .. 1 rear edge.
pub fn across_at(z: f32) -> f32 { (z - CLOTH.0) / (CLOTH.1 - CLOTH.0) }
/// Place along the canvas of an `x`: 0 head rail .. 1 front rail.
pub fn along_at(x: f32) -> f32 { (x - HEAD.x) / (FRONT.x - HEAD.x) }
/// Point of the canvas: `u` 0 head rail .. 1 front rail, `v` 0 front edge .. 1 rear edge. The edges are drawn tight, the middle hangs deeper; folds run from
/// the nailed ends into the seat.
pub fn canvas_at(u: f32, v: f32) -> Vec3 {
    let hang = 4.0 * u * (1.0 - u); let belly = 1.0 + 0.10 * (v * PI).sin(); let end = (2.0 * u - 1.0).abs(); let folds = 0.016 * (v * 23.0 + 2.0 * u).sin() * smoothstep(0.35, 0.80, end) * smoothstep(1.0, 0.90, end) + 0.010 * (u * 17.0 + v * 5.0).sin() * hang * (v * PI).sin();
    vec3(lerp(HEAD.x, FRONT.x, u), lerp(HEAD.y, FRONT.y, u) + 0.036 * (2.0 * u - 1.0).powi(4) - SAG * hang * belly + folds, lerp(CLOTH.0, CLOTH.1, v))
}
/// Canvas carried round a pole and tacked down, in its stripes.
fn wrap(a: &mut Asm, p: Vec2) { for k in 0..7 { let z = |v: f32| lerp(CLOTH.0, CLOTH.1, v); a.add(tube(&[vec3(p.x, p.y, z(EDGES[k])), vec3(p.x, p.y, z(EDGES[k + 1]))], &[0.0425], 10).pt(stripe(k))); } }
const SCALLOPS: usize = 15;
fn canvas() -> Asm {
    let mut a = Asm::default(); for k in 0..7 { let (v0, v1) = (EDGES[k], EDGES[k + 1]); a.add(cloth(&grid(26, 2, |u, v| canvas_at(u, lerp(v0, v1, v))), 0.009, Vec3::Y).pt(stripe(k))); }
    for (v, out) in [(1.0f32, 1.0f32), (0.0, -1.0)] {
        // valance: scallops in turn coral and cream, blown back a little, under a cocoa cord with a knot between two scallops
        let at = |u: f32| canvas_at(u, v) + Vec3::Z * 0.008 * out; let span = |t: f32| lerp(0.035, 0.965, t / SCALLOPS as f32);
        for i in 0..SCALLOPS { a.add(cloth(&grid(6, 1, |s, d| { let drop = 0.030 + 0.105 * (s * PI).sin().max(0.0).powf(0.7); at(span(i as f32 + s)) + vec3(0.0, -drop * d, 0.030 * d * (s * PI).sin()) }), 0.006, Vec3::Z * out).pt(if i % 2 == 0 { CREAM } else { CORAL })); }
        a.add(tube(&(0..=28).map(|i| at(span(i as f32 / 28.0 * SCALLOPS as f32)) + Vec3::Y * 0.002).collect::<Vec<_>>(), &[0.0125], 5).pt(TRIM));
        if out > 0.0 { for i in 0..=SCALLOPS { let p = at(span(i as f32)); a.add(turn(&[(0.0, -0.066), (0.017, -0.052), (0.020, -0.036), (0.008, -0.018), (0.008, 0.0)], 0.0, 6).at(p + Vec3::Z * 0.010).pt(TRIM)); } }
    }
    // the mend: a square of blue ticking, sewn on in big stitches
    let at = |u: f32, v: f32, d: f32| canvas_at(lerp(0.185, 0.285, u) + 0.012 * v, lerp(0.52, 0.83, v) - 0.035 * u) + Vec3::Y * d; a.add(cloth(&grid(4, 4, |u, v| at(u, v, 0.012)), 0.009, Vec3::Y).pt(MEND));
    for k in 0..14 { let t = (k as f32 + 0.5) / 14.0 * 4.0; let (e, f) = (t as i32, t.fract()); let (p, q) = match e { 0 => (vec2(f, 0.10), vec2(f + 0.05, -0.09)), 1 => (vec2(0.92, f), vec2(1.07, f + 0.05)), 2 => (vec2(1.0 - f, 0.90), vec2(0.95 - f, 1.09)), _ => (vec2(0.08, 1.0 - f), vec2(-0.07, 0.95 - f)) }; a.add(tube(&[at(p.x, p.y, 0.015), at(q.x, q.y, 0.006)], &[0.0055], 4).pt(ROPE)); }
    a
}
/// The towel, thrown over the rear seat rail near the front rail.
const PEG: f32 = 1.36;
fn towel() -> Asm {
    let mut a = Asm::default(); let z = REAR - NEST; let path: Vec<Vec3> = [(-0.560, 0.075), (-0.420, 0.070), (-0.280, 0.062), (-0.140, 0.050), (-0.030, 0.040), (0.040, 0.030), (0.060, 0.0), (0.040, -0.030), (-0.050, -0.036)].iter().map(|q| vec3(0.0, q.0, z + q.1)).collect();
    let at = |s: f32, t: f32| { let x = t * (path.len() - 1) as f32; let i = (x as usize).min(path.len() - 2); let p = path[i].lerp(path[i + 1], x - i as f32); let low = smoothstep(0.10, -0.50, p.y); let x = PEG + (s - 0.5) * lerp(0.36, 0.44, low) + 0.030 * low; vec3(x, p.y + seat(x) - 0.030 * low * s, p.z + (0.022 * (s * 13.0).sin() + 0.012 * (s * 27.0 + 1.0).sin()) * low) };
    for (t0, t1, c, n, out) in [(0.0f32, 0.05f32, CREAM, 1, Vec3::Z), (0.05, 0.12, LEMON, 1, Vec3::Z), (0.12, 0.17, CREAM, 1, Vec3::Z), (0.17, 0.22, LEMON, 1, Vec3::Z), (0.22, 0.27, CREAM, 1, Vec3::Z), (0.27, 0.625, LEMON, 5, Vec3::Z), (0.625, 1.0, LEMON, 4, vec3(0.0, 1.0, -1.0))] { a.add(cloth(&grid(18, n, |s, t| at(s, lerp(t0, t1, t))), 0.010, out).pt(c)); } a
}

// ---------- lines ----------
/// Behind the canvas from the upper halves of the rails, before it from the lower ones: no line goes through the cloth.
fn pins() -> Vec<Vec3> { let mut v = vec![]; for x in [-1.50f32, -0.36] { v.push(vec3(x, back(x) - 0.062, REAR)); } for x in [0.80f32, 1.60] { v.push(vec3(x, seat(x) - 0.062, REAR - NEST)); } for x in [-1.14f32, -0.40] { v.push(vec3(x, seat(x) - 0.062, FORE + NEST)); } for x in [0.62f32, 1.04] { v.push(vec3(x, back(x) - 0.062, FORE)); } v }
fn lines() -> Asm { let mut a = Asm::default(); for p in pins() { line(&mut a, p, 0.0056, ROPE, TARRED); a.add(torus(0.017, 0.0050, 9, 5).rx(FRAC_PI_2).at(p + Vec3::Y * 0.008).pt(BRASS)); } a }
fn grips() -> Asm { let mut a = Asm::default(); bar(&mut a, &BAR); a }
fn build() -> Vec<Asm> { vec![frame_a(), frame_b(), prop(), canvas(), towel(), lines(), grips()] }

// ---------- movement ----------
/// Point the folded chair shrinks to, so that its feet stand on the ring.
const HEART: Vec3 = Vec3::new(0.0, 0.12, 0.0);
/// Value at `x` between keys, eased from one to the next.
fn keys(x: f32, k: &[(f32, f32)]) -> f32 { let mut v = k[0].1; for w in k.windows(2) { v = lerp(v, w[1].1, smoothstep(w[0].0, w[1].0, x)) } v }
/// Angles of the back frame, the seat frame and the prop, away from the open chair.
fn angles(o: f32) -> (f32, f32, f32) {
    let more = (o - 1.0).max(0.0);
    (keys(o, &[(0.45, -1.17), (0.70, 0.0)]) + 0.35 * more, keys(o, &[(0.45, 1.22), (0.70, 0.15), (0.73, 0.15), (0.75, 0.09), (0.78, 0.09), (0.80, 0.04), (0.83, 0.04), (0.85, 0.0)]) - 0.55 * more, keys(o, &[(0.56, 0.72), (0.70, 0.16), (0.73, 0.16), (0.75, 0.10), (0.78, 0.10), (0.80, 0.05), (0.83, 0.05), (0.85, 0.0)]))
}
/// The canvas knows three points: both rails and the lowest one between them. `deep` = how far it hangs, 1 at rest.
fn hung(h: Vec3, f: Vec3, deep: f32) -> Mat3 { let d = f - h; let open = d.length() / HEAD.distance(FRONT); let n = vec3(d.y, -d.x, 0.0).normalize_or(Vec3::NEG_Y); let low = (h + f) * 0.5 + n * SAG * deep * lerp(1.25, 1.0, open); Mat3::from_cols(h - low, f - low, Vec3::Z) }
/// How much of the canvas has run out from the roll on the head rail to the front rail, 1 = tied to both.
fn unrolled(o: f32) -> f32 { lerp(0.06, 1.0, smoothstep(0.70, 0.90, o)) }
fn pose(i: usize, f: &Flight) -> Mat4 {
    if i == 6 { return Mat4::IDENTITY } // lines: a bundle that runs up to the chair first, then spreads out to its eyes
    if i == 5 { let (up, out) = (lerp(0.05, 1.0, f.stage(0.46, 0.70)), lerp(0.05, 1.0, f.stage(0.48, 0.74))); return gather(HUB, vec3(out, up, out)) }
    let all = gather(HEART, Vec3::splat(lerp(0.21, 1.0, f.stage(0.42, 0.70)))) * hinge(bolt(), Vec3::Z, 0.010 * f.flutter(1.6, 0.2)); let (ta, tb, tp) = angles(f.open); let (ma, mb) = (hinge(bolt(), Vec3::Z, ta), hinge(bolt(), Vec3::Z, tb));
    match i {
        0 => all * ma, 1 => all * mb,
        2 => all * ma * hinge(vec3(HANG, back(HANG), 0.0), Vec3::Z, tp),
        // canvas: breathes with the wind, fills under brake, swings to the outer side of a turn
        3 => { let (h, g) = (HEAD.extend(0.0), FRONT.extend(0.0)); let was = hung(h, g, 1.0); let h1 = ma.transform_point3(h); let out = unrolled(f.open); let g1 = h1.lerp(mb.transform_point3(g), out); let deep = (smoothstep(0.80, 1.0, f.open) * 0.90 + 0.10 * out + 0.018 * f.flutter(2.4, 0.0) + 0.010 * f.flutter(5.3, 0.3) - 0.05 * f.brake).max(0.08); let mut now = hung(h1, g1, deep); let push = vec3(0.045 * f.bank, 0.0, 0.0); now.x_axis -= push; now.y_axis -= push;
            all * Mat4::from_translation(h1) * Mat4::from_mat3(now * was.inverse()) * Mat4::from_translation(-h) }
        // the towel hangs from the rail and flaps, plumb even while the frame turns
        _ => { let p = vec3(PEG, seat(PEG), REAR - NEST); all * mb * hinge(p, Vec3::Z, -tb * 0.85 - 0.12 * f.bank) * hinge(p, Vec3::X, -0.10 * f.speed.min(1.0) + 0.10 * f.flutter(3.3, 0.1) + 0.05 * f.flutter(6.1, 0.7)) }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn the_frame_opens_before_the_cloth_drops() {
        // folded: both rails stand up; then the front rail swings straight to its place on the right
        let at = |i: usize, o: f32, p: Vec2| GLIDER.at(i, &Flight::opening(o)).transform_point3(p.extend(0.0)); let mid = |o: f32| GLIDER.at(0, &Flight::opening(o)).transform_point3(bolt());
        let folded = at(1, 0.3, FRONT) - mid(0.3); assert!(folded.y > folded.x.abs() * 3.0, "{folded:?}"); assert!((at(1, 0.72, FRONT) - mid(0.72)).x > 1.4); assert!(at(3, 0.70, FRONT).distance(at(0, 0.70, HEAD)) < 0.4);
        // the canvas stays tied to the head rail all the way, to the front rail once it has run out, and always hangs on the same side
        for k in 0..=60 { let o = k as f32 / 60.0 * 1.12; let f = Flight { speed: 0.7, time: o * 3.0, bank: 0.4, ..Flight::opening(o) }; let c = GLIDER.at(3, &f); for (i, p) in [(0, HEAD), (1, FRONT)] { if i == 1 && o < 0.9 { continue } let d = c.transform_point3(p.extend(0.0)).distance(GLIDER.at(i, &f).transform_point3(p.extend(0.0))); assert!(d < 0.02, "{o}: {d}"); } assert!(c.determinant() > 1e-7, "{o}: {}", c.determinant()); /* rolled up it is thin, never inside out */ }
        // the prop rests in its notch, over the crosshair nothing hangs low
        let r = rest(); assert!((r.y - seat(r.x) - 0.026).abs() < 0.004); for i in 0..=20 { let p = canvas_at(i as f32 / 20.0, 1.0); if p.x.abs() < 0.45 { assert!(p.y > 1.42, "{p:?}"); } }
    }
}
