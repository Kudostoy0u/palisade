//! SNOWKITE: a survey box kite of three open cells, the middle one a step higher and further forward, flown nose up. Every cell has a cloth band in front
//! and one behind on both decks: from behind that is four strips with sky between them, ink and off-white like a ranging pole. Our own design.
//! Opening: a flat bundle of poles; the middle cell racks upright, the side cells slide out and rack up after it, the cloth is drawn tight along the poles last.
use super::common::*;
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const FRAME: &str = "gear/glider_snowkite_frame"; const CLOTH: &str = "gear/glider_snowkite_cloth"; const FRAME_L: &str = "gear/glider_snowkite_frame_l"; const CLOTH_L: &str = "gear/glider_snowkite_cloth_l"; const FRAME_R: &str = "gear/glider_snowkite_frame_r"; const CLOTH_R: &str = "gear/glider_snowkite_cloth_r";
const LINES: &str = "gear/glider_snowkite_lines"; const CUPS: &str = "gear/glider_snowkite_cups"; const TELL: &str = "gear/glider_snowkite_tell"; const GRIPS: &str = "gear/glider_snowkite_bar";
pub const GLIDER: Glider = Glider { name: "snowkite", whole: "gear/glider_snowkite", pieces: &[FRAME, CLOTH, FRAME_L, CLOTH_L, FRAME_R, CLOTH_R, LINES, CUPS, TELL, GRIPS], build, pose };
pub fn entries() -> Vec<Entry> { vec![entry!("gear/glider_snowkite"), entry!(FRAME), entry!(CLOTH), entry!(FRAME_L), entry!(CLOTH_L), entry!(FRAME_R), entry!(CLOTH_R), entry!(LINES), entry!(CUPS), entry!(TELL), entry!(GRIPS)] }

// ---------- paints (the baker recognises them by colour) ----------
/// Cloth: ink and off-white bands, orange side panels, the mend, the streamer.
pub const INK: Pt = pt(Mat::Fabric, 0x263A6E, 0.0); pub const PALE: Pt = pt(Mat::Fabric, 0xEEE8DA, 0.0); pub const ORANGE: Pt = pt(Mat::Fabric, 0xEC6A2C, 0.0); pub const MEND: Pt = pt(Mat::Fabric, 0xD8B06A, 0.0); pub const TELLTALE: Pt = pt(Mat::Fabric, 0xF07A38, 0.0);
/// Poles of ash; the four tall posts at the steps are painted like ranging poles.
pub const ASH: Pt = pt(Mat::WoodPainted, 0xC9A06A, 0.24); pub const POST: Pt = pt(Mat::WoodPainted, 0xE8E0D0, 0.24);
pub const CORD: Pt = pt(Mat::Fabric, 0xDCCFAE, 0.0); pub const TARRED: Pt = pt(Mat::Fabric, 0x5A4630, 0.0); pub const WIRE: Pt = pt(Mat::GunMetal, 0x7A828C, 0.20); pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.40);
/// Frost that grew into the wind, and the enamelled number plate.
pub const RIME: Pt = pt(Mat::Fabric, 0xF2F7FB, 0.0); pub const PLATE: Pt = pt(Mat::MetalPainted, 0xF0E9D8, 0.25);
const COLLAR: Pt = pt(Mat::Leather, 0x5E3B2A, 0.2);
const BAR: Bar = Bar { ring: WIRE, strap: pt(Mat::Fabric, 0x24345E, 0.0), tail: TELLTALE, buckle: WIRE, bar: ASH, grip: COLLAR, cap: WIRE };

// ---------- the frame's own space ----------
/// Nose up by this angle; origin of the frame: lower deck of the side cells, front edge. `h` is height above that deck, `d` metres aft of the edge.
const TILT: f32 = 0.27; const Y0: f32 = 1.30; const Z0: f32 = -0.36;
/// Side cells rise towards the tips, from this distance outwards.
const STEP_X: f32 = 0.60; const RISE: f32 = 0.075;
/// Height and depth of a cell; how far its sides splay out towards the rear, metres per metre: that shows the orange panels to the player.
pub const H: f32 = 0.46; pub const D: f32 = 0.72; const SPLAY: f32 = 0.19;
/// Front and rear band: where they begin and end, metres aft.
pub const BANDS: [(f32, f32); 2] = [(0.015, 0.255), (0.475, 0.705)];
fn axes() -> (Vec3, Vec3, Vec3) { let (s, c) = TILT.sin_cos(); (vec3(0.0, Y0, Z0), vec3(0.0, c, s), vec3(0.0, -s, c)) }
/// Glider space from frame space.
fn at(x: f32, h: f32, d: f32) -> Vec3 { let (o, up, aft) = axes(); o + Vec3::X * x + up * (h + RISE * (x.abs() - STEP_X).max(0.0)) + aft * d }
/// Frame space (x, h, d) from glider space.
pub fn local(p: Vec3) -> Vec3 { let (o, up, aft) = axes(); let q = p - o; vec3(p.x, q.dot(up) - RISE * (p.x.abs() - STEP_X).max(0.0), q.dot(aft)) }
/// A cell: x of its two ends at the front, height of its lower deck, distance of its front edge, and which way each end splays.
pub struct Cell { x: [f32; 2], pub h: f32, pub d: f32, splay: [f32; 2] }
/// Middle, left, right.
pub const CELLS: [Cell; 3] = [Cell { x: [-0.53, 0.53], h: 0.250, d: -0.28, splay: [-1.0, 1.0] }, Cell { x: [-1.680, -0.60], h: 0.0, d: 0.0, splay: [-1.0, -1.0] }, Cell { x: [0.60, 1.680], h: 0.0, d: 0.0, splay: [1.0, 1.0] }];
impl Cell {
    /// x at `u` 0 left .. 1 right end, `d` metres aft of the cell's front edge.
    pub fn x(&self, u: f32, d: f32) -> f32 { let e = |i: usize| self.x[i] + self.splay[i] * SPLAY * d; lerp(e(0), e(1), u) }
    fn at(&self, u: f32, h: f32, d: f32) -> Vec3 { at(self.x(u, d), self.h + h, self.d + d) }
}
/// Cloths per band: the seam between them lies on the middle rib.
pub const BAYS: usize = 2;
/// Tall posts at the steps, right side: frame-space x and d. They stand between the side panels of two cells and carry both.
const POSTS: [(f32, f32); 2] = [(0.592, 0.035), (0.672, 0.416)];

// ---------- cloth ----------
/// Colour of a band: `deck` 0 lower, 1 upper; `band` 0 front, 1 rear.
fn dye(deck: usize, band: usize) -> Pt { if (deck + band) % 2 == 1 { INK } else { PALE } }
fn cloths(c: &Cell, k: usize) -> Asm {
    let mut a = Asm::default(); let (_, up, _) = axes();
    for deck in 0..2 { for (b, (d0, d1)) in BANDS.iter().enumerate() { for bay in 0..BAYS {
        // the wind fills every bay from below; its free edges are cut hollow between the ribs
        let f = |u: f32, v: f32| { let s = (u * PI).sin().max(0.0); let hollow = 0.016 * s; let fill = 0.052 * s.powf(0.8) * (0.35 + 0.65 * (v * PI).sin().max(0.0)); c.at((bay as f32 + u) / BAYS as f32, deck as f32 * H + 0.012 + fill, lerp(d0 + hollow, d1 - hollow, v)) };
        // one bay was sewn new from an old tent: rear upper band of the left cell
        a.add(cloth(&grid(6, 3, f), 0.008, up).pt(if k == 1 && deck == 1 && b == 1 && bay == 0 { MEND } else { dye(deck, b) }));
    } } }
    // side panels between the decks, bulging outwards
    for e in 0..2 { let out = if e == 0 { -1.0f32 } else { 1.0 }; for (d0, d1) in BANDS { let f = |u: f32, v: f32| { let s = (v * PI).sin().max(0.0); let p = c.at(e as f32, lerp(0.004, H + 0.004, v), lerp(d0 + 0.014 * s, d1 - 0.014 * s, u)); p + Vec3::X * out * (0.007 + 0.024 * s * (0.4 + 0.6 * (u * PI).sin().max(0.0))) }; a.add(cloth(&grid(3, 5, f), 0.007, Vec3::X * out).pt(ORANGE)); } }
    a
}

// ---------- poles, lashings, wires ----------
/// Cord wound round a joint: two fat coils, the turns themselves are painted; the end of the knot hangs out.
fn joint(a: &mut Asm, p: Vec3, dir: Vec3) { let d = dir.normalize_or(Vec3::Y) * 0.021; a.add(tube(&[p - d, p - d * 0.5, p, p + d * 0.5, p + d], &[0.0175, 0.0240, 0.0195, 0.0240, 0.0175], 7).pt(CORD)); let s = if p.x < 0.0 { -1.0 } else { 1.0 }; a.add(tube(&[p + vec3(0.016 * s, 0.0, 0.014), p + vec3(0.032 * s, -0.004, 0.026), p + vec3(0.036 * s, -0.040, 0.032)], &[0.0045, 0.0045, 0.0065], 3).pt(CORD)); }
/// Bracing wire with its turnbuckle a third of the way along.
fn wire(a: &mut Asm, p: Vec3, q: Vec3) { a.add(tube(&[p, q], &[0.0030], 4).pt(WIRE)); let (m, d) = (p.lerp(q, 0.34), (q - p).normalize_or(Vec3::Y)); a.add(tube(&[m - d * 0.034, m - d * 0.024, m + d * 0.024, m + d * 0.034], &[0.005, 0.0105, 0.0105, 0.005], 6).pt(BRASS)); }
/// Frost feathers on the front edge of an upper deck, thicker towards the ribs, blown aft.
fn rime(c: &Cell, seed: f32) -> MeshData {
    let n = 26; let path: Vec<Vec3> = (0..=n).map(|i| { let u = i as f32 / n as f32; c.at(u, H + 0.013 + 0.0035 * (u * 23.0 + seed).sin(), 0.004 + 0.003 * (u * 41.0 + seed).sin()) }).collect();
    let r: Vec<f32> = (0..=n).map(|i| { let u = i as f32 / n as f32; (0.0105 + 0.0060 * (u * 19.0 + seed * 3.0).sin() * (u * 31.0 + seed).sin() + 0.0045 * (u * TAU * 2.0).cos()) * smoothstep(0.0, 0.05, u.min(1.0 - u) + 0.015) }).collect(); tube(&path, &r, 5)
}
fn frame(k: usize) -> Asm {
    let c = &CELLS[k]; let mut a = Asm::default(); let (_, up, aft) = axes();
    for deck in 0..2 { let h = deck as f32 * H - 0.008;
        // ribs fore and aft under the cloth: both ends and the middle, with whittled tips
        for u in [0.0f32, 0.5, 1.0] { let (p, q) = (c.at(u, h, -0.040), c.at(u, h, D + 0.040)); a.add(tube(&[p, p.lerp(q, 0.03), p.lerp(q, 0.97), q], &[0.0085, 0.0130, 0.0130, 0.0085], 7).pt(ASH)); }
        // spars across, in the front hem of every band
        for (d0, d1) in BANDS { let d = if d0 < 0.1 { d0 + 0.004 } else { d1 - 0.004 }; a.add(tube(&[c.at(-0.012, h - 0.016, d), c.at(0.5, h - 0.013, d), c.at(1.012, h - 0.016, d)], &[0.0115], 7).pt(ASH)); }
    }
    // corner posts; at the steps the tall posts of the middle frame take their place
    for e in 0..2usize { let u = e as f32; let inner = (k == 1 && e == 1) || (k == 2 && e == 0); for (j, d) in [0.022f32, D - 0.022].into_iter().enumerate() {
        let shared = if k == 0 { j == 1 } else { inner && j == 0 }; if shared { continue }
        a.add(tube(&[c.at(u, -0.050, d), c.at(u, H + 0.055, d)], &[0.0135], 8).pt(ASH)); for h in [0.0f32, H] { joint(&mut a, c.at(u, h - 0.006, d), (aft + up * 0.6).normalize()) } } }
    if k == 0 { for s in [-1.0f32, 1.0] { for (j, (x, d)) in POSTS.into_iter().enumerate() {
        let top = [0.90f32, 0.80][j]; let p = |h: f32| at(x * s, h, d); a.add(tube(&[p(-0.060), p(top)], &[0.0155], 9).pt(POST)); a.add(turn(&[(0.0, 0.0), (0.0190, 0.0), (0.0190, 0.020), (0.0100, 0.034), (0.0, 0.036)], 0.0, 9).rot(Quat::from_rotation_arc(Vec3::Y, up)).at(p(top - 0.004)).pt(BRASS));
        for h in [0.0f32, c.h, H, c.h + H] { joint(&mut a, p(h - 0.004), (up + Vec3::X * 0.35 * s).normalize()) } } } }
    // crossed wires in the front and rear opening of the cell
    for d in [0.022f32, D - 0.022] { wire(&mut a, c.at(0.012, 0.0, d), c.at(0.988, H, d)); wire(&mut a, c.at(0.988, 0.0, d), c.at(0.012, H, d)); }
    a.add(rime(c, 0.7 + k as f32 * 1.9).pt(RIME));
    if k == 2 { plate_on(&mut a) } if k == 0 { a.0.append(&gauge().0); }
    a
}
/// Enamel plate with the kite's number, one corner clipped, hung by two hooks from the rear spar of the right cell.
pub const SIGN: Vec3 = Vec3::new(1.40, -0.115, 0.735);
fn plate_on(a: &mut Asm) { let p = at(SIGN.x, SIGN.y, SIGN.z); a.add(slab(&clip_rect(0.0, 0.0, 0.250, 0.130, 0.034), &[], 0.008, 0.002).at(p).pt(PLATE)); for x in [-0.085f32, 0.085] { a.add(tube(&[p + vec3(x, 0.048, -0.002), p + vec3(x, 0.075, 0.010), p + vec3(x, 0.105, 0.002), p + vec3(x, 0.110, -0.020)], &[0.0042], 5).pt(WIRE)); } }
/// Wind gauge on the left front post: a fork with a graduated ring; the cups on top are a piece of their own.
const GAUGE: (f32, f32, f32) = (-0.592, 0.93, 0.035);
fn gauge() -> Asm { let mut a = Asm::default(); let (_, up, _) = axes(); let q = Quat::from_rotation_arc(Vec3::Y, up); let p = at(GAUGE.0, GAUGE.1, GAUGE.2); a.add(turn(&[(0.0, 0.0), (0.030, 0.0), (0.034, 0.012), (0.034, 0.040), (0.012, 0.052), (0.008, 0.100), (0.0, 0.100)], 0.0, 12).rot(q).at(p).pt(BRASS)); a }
/// Three pressed cups on arms, hollow sides all facing the same way round.
fn cups() -> Asm {
    let mut a = Asm::default(); let (_, up, _) = axes(); let q = Quat::from_rotation_arc(Vec3::Y, up); let c = at(GAUGE.0, GAUGE.1 + 0.105, GAUGE.2); a.add(turn(&[(0.0, -0.012), (0.014, -0.012), (0.014, 0.010), (0.0, 0.018)], 0.0, 9).rot(q).at(c).pt(BRASS));
    for i in 0..3 { let r = q * Quat::from_rotation_y(i as f32 / 3.0 * TAU + 0.5); a.add(tube(&[c, c + r * (Vec3::X * 0.105)], &[0.0048], 5).pt(WIRE));
        a.add(turn(&[(0.0, 0.0), (0.024, 0.006), (0.038, 0.024), (0.043, 0.046), (0.038, 0.046), (0.032, 0.026), (0.0, 0.010)], 0.0, 9).rot(Quat::from_rotation_arc(Vec3::Y, Vec3::Z)).at(vec3(0.0, 0.0, -0.022)).at(Vec3::X * 0.130).rot(r).at(c).pt(if i == 0 { PLATE.hue(0xE9662C) } else { PLATE })); }
    a
}
/// Streamer at the rear post of the right cell.
fn tie() -> Vec3 { CELLS[2].at(1.0, H + 0.040, D - 0.022) }
/// Its middle line, `t` 0 at the knot .. 1 at the free end, and its length towards the rear.
pub fn streamer(t: f32) -> Vec3 { tie() + vec3(-0.010 - 0.030 * (t * 5.0).sin(), -0.10 * t + 0.030 * t * (t * 10.0).sin(), 0.018 + STREAM * t) }
pub const STREAM: f32 = 0.58;
fn tell() -> Asm { let mut a = Asm::default(); let p = tie(); let path: Vec<Vec3> = (0..=12).map(|i| streamer(i as f32 / 12.0)).collect(); a.add(strap(&path, Vec3::X, 0.050, 0.003).pt(TELLTALE)); a.add(lashing(p, Vec3::Y, 0.0150, 3, 0.0050).pt(CORD)); a }
/// Where the lines are tied, right side: lower ribs of the side cell and of the middle cell.
fn pins() -> [Vec3; 5] { let (c, m) = (&CELLS[2], &CELLS[0]); [c.at(1.0, -0.020, 0.10), c.at(1.0, -0.020, 0.62), c.at(0.5, -0.020, 0.20), c.at(0.5, -0.020, 0.60), m.at(1.0, -0.024, 0.05)] }
fn lines() -> Asm { let mut a = Asm::default(); for s in [-1.0f32, 1.0] { for p in pins() { let p = vec3(p.x * s, p.y, p.z); line(&mut a, p, 0.0050, CORD, TARRED); a.add(torus(0.0165, 0.0050, 8, 4).rx(FRAC_PI_2).at(p + Vec3::Y * 0.010).pt(TARRED)); } } a }
fn grips() -> Asm { let mut a = Asm::default(); bar(&mut a, &BAR); a }

fn build() -> Vec<Asm> { vec![frame(0), cloths(&CELLS[0], 0), frame(1), cloths(&CELLS[1], 1), frame(2), cloths(&CELLS[2], 2), lines(), cups(), tell(), grips()] }

// ---------- movement ----------
/// A folding frame: posts lean forward by `a` about the lower deck at height `h`, both decks stay parallel. 0 = upright, near a quarter turn = flat.
fn rack(h: f32, a: f32) -> Mat4 { let (o, up, aft) = axes(); let to = Mat4::from_cols(Vec3::X.extend(0.0), up.extend(0.0), aft.extend(0.0), (o + up * h).extend(1.0)); let (s, c) = a.sin_cos(); to * Mat4::from_cols(Vec4::X, vec4(0.0, c, -s, 0.0), Vec4::Z, Vec4::W) * to.inverse() }
/// Cloth pushed together towards the front spar of a cell, `k` = 1 drawn tight. It slides along the ribs like a curtain.
fn curtain(d: f32, k: f32) -> Mat4 { let (o, up, aft) = axes(); let to = Mat4::from_cols(Vec3::X.extend(0.0), up.extend(0.0), aft.extend(0.0), (o + aft * d).extend(1.0)); to * Mat4::from_scale(vec3(1.0, 1.0, k.max(0.02))) * to.inverse() }
fn pose(i: usize, f: &Flight) -> Mat4 {
    if i == 9 { return Mat4::IDENTITY }
    // in the pack: a bundle of poles as long as the bar, close above the ring; it shoots up along the lines with the hands on the bar
    let k = f.stage(0.42, 0.66); let body = gather(HUB, vec3(lerp(0.46, 1.0, k), lerp(0.15, 1.0, k), lerp(0.22, 1.0, k))); if i == 6 { return body * gather(HUB, vec3(lerp(0.30, 1.0, smoothstep(0.55, 0.90, f.open)), 1.0, 1.0)) }
    let up = |a: f32, b: f32| 1.42 * (1.0 - f.stage(a, b)); let mid = body * rack(CELLS[0].h, up(0.50, 0.76)); // the overshoot leans the posts a little past upright
    let drawn = |a: f32, b: f32| lerp(0.07, 1.0, smoothstep(a, b, f.open)); let breath = |ph: f32| Mat4::from_translation(axes().1 * (0.007 * f.flutter(5.3, ph) - 0.006 * f.brake));
    match i {
        0 => mid, 1 => mid * breath(0.1) * curtain(CELLS[0].d, drawn(0.70, 0.92)),
        // cups spin all the time; the streamer hangs on the right cell
        7 => { let (_, u, _) = axes(); mid * hinge(at(GAUGE.0, GAUGE.1, GAUGE.2), u, (f.time * 8.3) % TAU) }
        _ => { let s = if i < 4 { -1.0f32 } else { 1.0 }; let out = smoothstep(0.58, 0.84, f.open) + 0.25 * (f.open - 1.0).max(0.0); let dock = at(0.62 * s, 0.0, 0.25);
            // side cells come out of the middle one, then rack up; in flight the outer one carries more and gives a little
            let load = 0.020 * f.speed + 0.045 * f.brake + 0.030 * f.bank * s + 0.022 * f.flutter(2.6, 0.3 * s);
            let side = body * hinge(dock, Vec3::Z, s * load) * hinge(dock, Vec3::X, -0.05 * f.bank * s) * Mat4::from_translation(Vec3::X * (-0.95 * s * (1.0 - out))) * rack(0.0, up(0.70, 0.96));
            match i { 2 | 4 => side, 3 | 5 => side * breath(0.4 + 0.2 * s) * curtain(0.0, drawn(0.80, 1.0)), _ => { let p = tie(); side * hinge(p, Vec3::X, 0.20 * f.flutter(3.9, 0.1) - 0.5 * f.brake) * hinge(p, Vec3::Y, 0.24 * f.flutter(3.1, 0.6) + 0.25 * f.bank) } } }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn cells_rack_flat_in_the_pack() { let c = &CELLS[2]; let (lo, hi) = (c.at(1.0, 0.0, 0.3), c.at(1.0, H, 0.3)); let f = Flight::opening(0.3); let (a, b) = (GLIDER.at(4, &f).transform_point3(lo), GLIDER.at(4, &f).transform_point3(hi)); assert!(a.x.abs() < 0.45 && b.x.abs() < 0.45, "{a:?} {b:?}"); assert!((a - b).dot(axes().1).abs() < 0.05, "{a:?} {b:?}");
        for p in [vec3(0.3, 0.2, 0.4), vec3(-1.4, 0.4, 0.1)] { assert!(local(at(p.x, p.y, p.z)).distance(p) < 1e-5) } assert!(CELLS[0].at(0.5, 0.0, D).y > 1.28, "crosshair"); }
}
