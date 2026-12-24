//! EAVES: a glider made from the torn-off roof of a town house: slates, terracotta ridge, a chimney with a crooked pot, battens snapped at the left end.
//! Our own design. Origin at the hand grips, front -Z, same hub, risers and bar as `gear/glider`, so hands and pose fit unchanged.
//! Meshes: `gear/glider_eaves` (everything at rest) or, for the player's own, `_body` + `_gutter` at `gutter()` + one `_slate` at each of `loose()`. Never both.
//! Measures are final (tested in the engine, 23 Dec 20:55): it may not grow in depth or downwards, it would cover the landing spot.
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI, TAU};


/// Half width, height of the roof above the first draft, run and drop of one slope.
pub const HALF: f32 = 1.78; const LIFT: f32 = 0.45; const RUN: f32 = 0.495; const DROP: f32 = 0.375; const ROWS: usize = 5; const COLS: usize = 11;
/// Ridge line above the hands: a little crooked, as on an old house.
pub fn ridge(x: f32) -> f32 { 1.40 + LIFT + 0.035 * (x * 1.6 + 0.5).sin() }
fn slope() -> (f32, f32, f32) { let l = DROP.hypot(RUN); (DROP / l, RUN / l, l) }
/// Slates: five blue-greys as they came from the quarry, one that was replaced later, a mossy and a rust-stained one.
pub const SLATE: [u32; 8] = [0x4A535F, 0x424B56, 0x525C67, 0x3B434D, 0x4C555D, 0x65707B, 0x4A5247, 0x514F4C];
/// Tone of a slate: mostly quarry greys, never two of the odd ones by plan.
fn tone(side: usize, row: usize, col: usize) -> u32 { let h = pal_core::math::hash2((col * 5 + row) as i32, (row * 3 + side * 17) as i32, 11); SLATE[if h < 0.72 { (h / 0.72 * 5.0) as usize } else if h < 0.80 { 5 } else if h < 0.92 { 6 } else { 7 }.min(7)] }
 const TERRA: [u32; 3] = [0x763E2D, 0x7E4633, 0x67382A]; const BRICK: [u32; 3] = [0x60382A, 0x693E2F, 0x583126];
const LEAD: Pt = pt(Mat::MetalPainted, 0x61666E, 0.24); const IRON: Pt = pt(Mat::GunMetal, 0x3C4149, 0.26); const WOOD_OLD: Pt = pt(Mat::WoodPainted, 0x6F6356, 0.24); const WOOD_NEW: Pt = pt(Mat::WoodPainted, 0xC79A66, 0.10);
const CORD: Pt = pt(Mat::Fabric, 0xCDBD96, 0.0); const WEBBING: Pt = pt(Mat::Fabric, 0x434653, 0.06); const fn slate(c: u32) -> Pt { pt(Mat::MetalPainted, c, 0.20) }

/// Places of slates as (slope: 0 front, 1 rear; row from the ridge; column). Holes show battens and sky; loose ones flap on one nail.
const HOLES: [(usize, usize, usize); 7] = [(1, 1, 3), (1, 3, 8), (1, 4, 8), (1, 2, 6), (0, 2, 4), (0, 3, 9), (0, 1, 7)];
const LOOSE: [(usize, usize, usize); 7] = [(1, 1, 4), (1, 3, 2), (1, 2, 9), (1, 4, 5), (0, 2, 2), (0, 3, 6), (0, 4, 8)];
/// How far the slates have gone at the torn end, per slope and row.
const TORN: [[f32; ROWS]; 2] = [[0.12, 0.44, 0.26, 0.58, 0.34], [0.30, 0.10, 0.52, 0.22, 0.46]];
fn cell(row: usize, col: usize) -> (f32, f32) { let w = 2.0 * HALF / COLS as f32; let o = if row % 2 == 1 { 0.5 } else { 0.0 }; ((-HALF + w * (col as f32 - o)).max(-HALF), (-HALF + w * (col as f32 + 1.0 - o)).min(HALF)) }
/// Frame of the roof surface at `x`, `d` metres down the slope: local +Z runs down the slope, +Y stands on it.
fn on_roof(side: usize, x: f32, d: f32) -> (Quat, Vec3) { let (sn, cs, _) = slope(); let s = if side == 1 { 1.0 } else { -1.0 }; let (y, z) = (vec3(0.0, cs, s * sn), vec3(0.0, -sn, s * cs)); (Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)), vec3(x, ridge(x) - d * sn, s * d * cs)) }
/// One slate, hanging from its nail at the origin.
fn tile(w: f32) -> MeshData { let h = slope().2 / ROWS as f32 * 1.18; block(w - 0.008, 0.016, h, 0.003).at(vec3(0.0, 0.004, h * 0.5)) }
fn nail(side: usize, row: usize, col: usize) -> (Quat, Vec3) { let (a, b) = cell(row, col); let (q, p) = on_roof(side, (a + b) * 0.5, slope().2 * row as f32 / ROWS as f32); (q * Quat::from_rotation_x(-0.050), p) }

/// Number of loose slates.
pub const FLAPS: usize = LOOSE.len();
/// Matrix of `gear/glider_eaves_slate` number `i`, in glider space (the mesh lies at the place of number 0, so that it shares the roof's textures). `open` 0 lies flat, 1 stands up in the wind; both ends are safe.
pub fn loose(i: usize, open: f32) -> Mat4 { stand(i, open) * stand(0, 0.0).inverse() }
/// The same from the nail: what stands at the origin and hangs along +Z goes to its place.
fn stand(i: usize, open: f32) -> Mat4 { let (s, r, c) = LOOSE[i % FLAPS]; let (q, p) = nail(s, r, c); let k = if open.is_finite() { open.clamp(0.0, 1.0) } else { 0.0 }; let lean = if i % 2 == 0 { 0.16 } else { -0.12 }; Mat4::from_rotation_translation(q * Quat::from_rotation_y(lean * k) * Quat::from_rotation_x(-0.95 * k), p) }
/// Matrix of `gear/glider_eaves_gutter`: `swing` radians around its hooks, held within 0.5.
pub fn gutter(swing: f32) -> Mat4 { let k = if swing.is_finite() { swing.clamp(-0.5, 0.5) } else { 0.0 }; let p = hooks(); Mat4::from_translation(p) * Mat4::from_rotation_x(k) * Mat4::from_translation(-p) }
fn hooks() -> Vec3 { vec3(0.0, 1.40 + LIFT - DROP + 0.004, RUN + 0.012) }
/// Half-round gutter along one edge, in four lengths that follow the roof, with collars and one stop end.
fn trough(s: f32) -> Asm {
    let mut a = Asm::default(); let n = 4; let at = |i: usize| { let x = -HALF + 0.10 + (2.0 * HALF - 0.10) * i as f32 / n as f32; vec3(x, ridge(x) - DROP + 0.002, s * (RUN + 0.012)) }; let arc = |r: f32, back: bool| (0..=6).map(move |i| { let t = i as f32 / 6.0; let u = PI + PI * if back { 1.0 - t } else { t }; vec2(u.cos() * r, u.sin() * r) });
    let ring: Vec<Vec2> = arc(0.034, false).chain(arc(0.0285, true)).collect(); let col: Vec<Vec2> = arc(0.038, false).chain(arc(0.032, true)).collect();
    for i in 0..n { let (p, q) = (at(i), at(i + 1)); let d = (q - p).normalize(); let r = Quat::from_rotation_arc(Vec3::X, d) * Quat::from_rotation_y(FRAC_PI_2); a.add(slab(&ring, &[], (q - p).length() + 0.004, 0.0).rot(r).at((p + q) * 0.5).pt(LEAD)); if i > 0 { a.add(slab(&col, &[], 0.034, 0.001).rot(r).at(p).pt(LEAD.hue(0x555A61))); } }
    a.add(rod(0.034, 0.006, 0.001, 14).right().at(at(n) - Vec3::X * 0.003 - Vec3::Y * 0.004).pt(LEAD.hue(0x555A61))); a
}
/// Outline of a half-round ridge tile, open below, its feet drawn down onto the slates.
fn arch(ro: f32, ri: f32) -> Vec<Vec2> { let f = |r: f32, i: i32| { let u = -0.35 + (PI + 0.70) * i as f32 / 8.0; vec2(u.cos() * r, u.sin() * r) }; (0..=8).map(|i| f(ro, i)).chain((0..=8).rev().map(|i| f(ri, i))).collect() }
/// Timber between two points, `w` wide and `h` high, sawn square.
fn beam(p: Vec3, q: Vec3, w: f32, h: f32) -> MeshData { let d = q - p; block(d.length(), h, w, 0.0).rot(Quat::from_rotation_arc(Vec3::X, d.normalize())).at((p + q) * 0.5) }
/// Splintered end: three fresh, pointed slivers out of the break.
fn splinter(p: Vec3, r: f32, len: f32, k: usize) -> MeshData { let mut m = MeshData::new(); for i in 0..3 { let t = (i * 2 + k) as f32; let o = vec3(0.0, (t * 2.1).sin() * r * 0.45, (t * 2.1).cos() * r * 0.45); m.append(&tube(&[p + o + Vec3::X * 0.02, p + o * 0.8 - Vec3::X * len * [1.0, 0.6, 0.78][(i + k) % 3]], &[r * 0.42, 0.0015], 4)); } m }

/// `parts` true: without the gutter and slates that move on their own.
fn level(parts: bool) -> Asm {
    let mut a = Asm::default(); let (sn, cs, len) = slope(); let up = |side: usize| vec3(0.0, cs, if side == 1 { sn } else { -sn });
    for side in 0..2usize { let s = if side == 1 { 1.0 } else { -1.0 };
        for row in 0..ROWS { for col in 0..=COLS { let (x0, x1) = cell(row, col); let x0 = if x0 < -HALF + TORN[side][row] { if x1 - (-HALF + TORN[side][row]) < 0.10 { continue } -HALF + TORN[side][row] } else { x0 }; if x1 - x0 < 0.05 || HOLES.contains(&(side, row, col)) || LOOSE.contains(&(side, row, col)) { continue }
            let (q, p) = nail(side, row, col); let j = ((col * 7 + row * 13 + side * 5) % 9) as f32 / 9.0 - 0.45; a.add(tile(x1 - x0).rot(q * Quat::from_rotation_y(j * 0.030)).at(vec3((x0 + x1) * 0.5, p.y, p.z) + up(side) * j.abs() * 0.004).pt(slate(tone(side, row, col)))); } }
        // battens under every row, each snapped at another length; rafters every half metre; the last one closes the right gable
        for row in 0..=ROWS { let d = len * (row as f32 + 0.12).min(ROWS as f32 - 0.06) / ROWS as f32; let out = [0.05f32, -0.06, 0.07, -0.16, 0.02, -0.10][(row + side * 2) % 6]; let y = |x: f32| on_roof(side, x, d).1 - up(side) * 0.016; let xs = [-HALF - out + 0.02, -0.60, 0.60, HALF - 0.01]; for k in 0..3 { a.add(beam(y(xs[k]), y(xs[k + 1]), 0.032, 0.020).pt(WOOD_OLD)); } a.add(splinter(y(xs[0]), 0.018, 0.075, row + side).pt(WOOD_NEW)); }
        for k in 0..8 { let x = -HALF + 0.27 + k as f32 * 0.46; let (p, q) = (on_roof(side, x, 0.01).1 - up(side) * 0.046, on_roof(side, x, len * 0.985).1 - up(side) * 0.046); a.add(beam(p, q, 0.046, 0.044).pt(WOOD_OLD.hue(0x685D51))); }
        let gx = HALF + 0.010; let (p, q) = (on_roof(side, gx, -0.02).1, on_roof(side, gx, len + 0.012).1); a.add(beam(p - up(side) * 0.018, q - up(side) * 0.018, 0.026, 0.082).pt(WOOD_OLD.hue(0x7A6D5E)));
        if !(parts && side == 1) { a.add(trough(s).0); } for k in 0..5 { let x = -1.45 + k as f32 * 0.75; let c = vec3(x, ridge(x) - DROP, s * (RUN + 0.012)); a.add(tube(&[c + vec3(0.0, 0.022, -s * 0.050), c + vec3(0.0, 0.026, -s * 0.010), c + vec3(0.0, 0.014, s * 0.036), c + vec3(0.0, -0.022, s * 0.032), c + vec3(0.0, -0.038, 0.0)], &[0.0055], 4).pt(IRON)); }
    }
    // ridge: capping tiles that overlap like cups and stand clear of the slates
    let n = 10; let x0 = -HALF + 0.24; let l = (HALF + 0.03 - x0) / n as f32; for i in 0..n { let x = x0 + l * i as f32; let (p, q) = (vec3(x, ridge(x) + 0.018, 0.0), vec3(x + l, ridge(x + l) + 0.018, 0.0)); let j = ((i * 5) % 7) as f32 / 7.0 - 0.4;
        let r = Quat::from_rotation_arc(Vec3::X, (q - p).normalize()) * Quat::from_rotation_z(j * 0.030) * Quat::from_rotation_y(FRAC_PI_2); let at = p + Vec3::Y * j * 0.006; let c = pt(Mat::MetalPainted, TERRA[(i * 5) % 3], 0.24);
        a.add(slab(&arch(0.066, 0.053), &[], l + 0.012, 0.0).at(Vec3::Z * (l * 0.5 + 0.006)).rot(r).at(at).pt(c)); a.add(slab(&arch(0.077, 0.060), &[], 0.046, 0.003).at(Vec3::Z * 0.023).rot(r).at(at).pt(c)); }
    // chimney astride the ridge: lead skirt, brick courses, stepped cap, crooked pot
    let (cx, cy) = (0.95, ridge(0.95)); let (bw, bd) = (0.30, 0.27); a.add(block(bw + 0.050, 0.150, bd + 0.050, 0.006).at(vec3(cx, cy - 0.060, 0.0)).pt(LEAD));
    for i in 0..6 { let h = 0.050; let y = cy + 0.005 + h * (i as f32 + 0.5); let off = if i % 2 == 0 { 0.003 } else { -0.003 }; let parts = if i % 2 == 0 { [0.5f32, 0.5] } else { [0.34, 0.66] }; let mut x = cx - bw * 0.5; for (k, f) in parts.into_iter().enumerate() { let e = bw * f; a.add(block(e - 0.006, h - 0.007, bd + off, 0.0035).at(vec3(x + e * 0.5 + off, y, 0.0)).pt(pt(Mat::MetalPainted, BRICK[(i + k * 2) % 3], 0.24))); x += e; } }
    a.add(block(bw - 0.020, 0.300, bd - 0.020, 0.0).at(vec3(cx, cy + 0.155, 0.0)).pt(pt(Mat::MetalPainted, 0x61584D, 0.0))); a.add(block(bw + 0.045, 0.032, bd + 0.045, 0.006).at(vec3(cx, cy + 0.321, 0.0)).pt(pt(Mat::MetalPainted, 0x676055, 0.24))); a.add(block(bw + 0.010, 0.026, bd + 0.010, 0.006).at(vec3(cx, cy + 0.350, 0.0)).pt(pt(Mat::MetalPainted, 0x5C564E, 0.24)));
    a.add(turn(&[(0.066, -0.010), (0.084, -0.010), (0.080, 0.030), (0.068, 0.050), (0.062, 0.170), (0.076, 0.186), (0.076, 0.216), (0.056, 0.216), (0.048, 0.090), (0.0, 0.090)], 0.003, 14).rz(-0.21).rx(0.07).at(vec3(cx + 0.012, cy + 0.360, 0.0)).pt(pt(Mat::MetalPainted, 0x7E4633, 0.28)));
    // eight ropes on iron hooks round the rafters, knotted below the hook, gathered at the stock ring
    let hub = vec3(0.0, 0.235, 0.0); for s in [-1.0f32, 1.0] { for rafter in if s < 0.0 { [2.0f32, 0.0] } else { [5.0, 7.0] } { for side in 0..2 { let rx = -HALF + 0.27 + 0.46 * rafter;
        let c = on_roof(side, rx, len * 0.80).1 - up(side) * 0.046; let z = if side == 1 { 1.0 } else { -1.0 }; a.add(tube(&[c + vec3(0.0, 0.026, -z * 0.030), c + vec3(0.0, 0.030, z * 0.024), c + vec3(0.0, -0.010, z * 0.038), c + vec3(0.0, -0.044, z * 0.012), c + vec3(0.0, -0.062, 0.0), c + vec3(0.0, -0.082, -z * 0.012), c + vec3(0.0, -0.090, z * 0.006)], &[0.0065], 5).pt(IRON));
        let p = c + vec3(0.0, -0.080, 0.0); let d = (hub - p).normalize(); let end = hub - d * 0.036; a.add(tube(&[p, p.lerp(hub, 0.5) - Vec3::Y * 0.012, end], &[0.0052], 5).pt(CORD)); a.add(tube(&[p + d * 0.004, p + d * 0.018, p + d * 0.034, p + d * 0.046], &[0.006, 0.0125, 0.0115, 0.006], 5).pt(CORD.hue(0xAC9970))); a.add(tube(&[end - d * 0.040, end], &[0.0085], 6).pt(CORD.hue(0xAC9970))); } } }
    // hub, risers and bar on the stock glider's points: grips at x 0.115 to 0.255; an oak batten with iron ferrules
    a.add(torus(0.036, 0.0070, 16, 6).rx(FRAC_PI_2).at(hub).pt(IRON)); for s in [-1.0f32, 1.0] { a.add(crate::items::ribbon(&[hub + vec3(0.014 * s, -0.030, 0.0), vec3(0.160 * s, 0.112, 0.0), vec3(0.296 * s, 0.016, 0.0)], Vec3::Z, 0.036, 0.0050).pt(WEBBING)); }
    a.add(rod(0.0165, 0.65, 0.003, 14).right().at(vec3(-0.325, 0.0, 0.0)).pt(WOOD_OLD.hue(0x6F4E30))); a.add(turn(&[(0.0, 0.0), (0.0225, 0.0), (0.0235, 0.010), (0.0205, 0.018), (0.0205, 0.122), (0.0235, 0.130), (0.0225, 0.140), (0.0, 0.140)], 0.0, 12).right().at(vec3(0.115, 0.0, 0.0)).both().pt(LEATHER)); a.add(band_x(0.0245, 0.034).at(vec3(0.296, 0.0, 0.0)).both().pt(IRON)); a.add(band_x(0.0205, 0.020).at(vec3(0.316, 0.0, 0.0)).both().pt(IRON));
    a
}
/// Ring about +Y.
fn torus(big: f32, r: f32, segs: u32, n: u32) -> MeshData { let p: Vec<(f32, f32)> = (0..=n).map(|i| { let a = (i % n) as f32 / n as f32 * TAU; (big + a.cos() * r, a.sin() * r) }).collect(); turn(&p, 0.0, segs) }
fn band_x(r: f32, h: f32) -> MeshData { rod(r, h, 0.003, 12).right().at(vec3(-h * 0.5, 0.0, 0.0)) }
fn done(a: Asm) -> Built { (a.done(1.2, 0.35, false), vec![]) }
pub fn asm() -> Asm { let mut a = level(false); for i in 0..FLAPS { a.add(flap(i)); } a }
/// The same roof in the pieces of the four meshes: body, gutter, loose slate 0, the other loose slates.
pub fn pieces() -> [(&'static str, Asm); 4] { let mut rest = Asm::default(); for i in 1..FLAPS { rest.add(flap(i)); } [("body", level(true)), ("gutter", trough(1.0)), ("flap", Asm(flap(0))), ("flaps", rest)] }
/// Loose slate at rest in its place.
fn flap(i: usize) -> MeshData { let (_, q, p) = stand(i, 0.0).to_scale_rotation_translation(); let (s, r, c) = LOOSE[i % FLAPS]; tile(2.0 * HALF / COLS as f32).pt(slate(tone(s, r, c))).rot(q).at(p) }
/// The whole roof is the body, which costs the most, with the gutter and the loose slates put on.
pub fn build() -> Built { let mut m = build_body().0; m.append(&build_gutter().0); for i in 0..FLAPS { m.append(&done(Asm(flap(i))).0); } (m, vec![]) }
pub fn build_body() -> Built { (kept("glider_eaves_body", || done(level(true)).0), vec![]) }
pub fn build_gutter() -> Built { done(trough(1.0)) }
pub fn build_slate() -> Built { done(Asm(flap(0))) }
/// True for gliders that bring their own painted colours: the player's canvas tint must stay white on them. False for `gear/glider` and unknown names.
pub fn own_colours(mesh_name: &str) -> bool { mesh_name == "gear/glider_eaves" || mesh_name.starts_with("gear/glider_eaves_") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "writes shots/pal_gear/eaves.png"]
    fn eaves_picture() {
        use pal_preview::*; let m = build().0; let mut open = build_body().0; let put = |m: MeshData, x: Mat4| { let (_, q, p) = x.to_scale_rotation_translation(); m.rot(q).at(p) }; open.append(&put(build_gutter().0, gutter(0.3))); for i in 0..FLAPS { open.append(&put(build_slate().0, loose(i, 0.35 + 0.1 * i as f32))); }
        let mut o = Image::new(1800, 1700); let shot = |m: &MeshData, eye: Vec3, t: Vec3, f: f32, size: (u32, u32)| render(std::slice::from_ref(m), &Shot { eye, target: t, fov_deg: f, size, ground: false, transparent: false });
        o.blit(&shot(&m, vec3(1.2, 5.6, 7.6), vec3(0.0, 1.35, 0.0), 26.0, (900, 600)), 0, 0); o.blit(&shot(&m, vec3(0.7, 1.9, 8.4), vec3(0.0, 1.35, 0.0), 26.0, (900, 600)), 900, 0);
        o.blit(&shot(&m, vec3(-3.4, -2.4, 6.4), vec3(0.0, 1.30, 0.0), 28.0, (900, 550)), 0, 600); o.blit(&shot(&open, vec3(-2.2, 4.6, 6.6), vec3(0.0, 1.50, 0.0), 26.0, (900, 550)), 900, 600);
        o.blit(&shot(&m, vec3(-2.9, 2.9, 2.3), vec3(-1.35, 1.72, 0.1), 26.0, (900, 550)), 0, 1150); o.blit(&shot(&m, vec3(2.0, 3.1, 2.4), vec3(0.95, 1.95, 0.0), 26.0, (900, 550)), 900, 1150); o.save_png("../../shots/pal_gear/eaves.png").expect("saved");
    }
    #[test]
    fn eaves_keep_their_measures() {
        let m = build().0; let (lo, hi) = m.bounds(); let l: Vec<usize> = crate::tk::part_lods(&m).iter().map(|l| l.0.tris()).collect(); println!("eaves tris {} lods {l:?} lo {lo:?} hi {hi:?} body {} gutter {} slate {}", m.tris(), build_body().0.tris(), build_gutter().0.tris(), build_slate().0.tris());
        assert!((3_000..=15_000).contains(&m.tris()), "{}", m.tris()); assert!(lo.x > -1.92 && hi.x < 1.86 && lo.z > -0.58 && hi.z < 0.58, "{lo:?} {hi:?}");
        // nothing of the roof hangs lower than the gutter: only ropes, hub and bar are below
        let floor = 1.40 + LIFT - 0.035 - DROP - 0.16; assert!(m.verts.iter().filter(|v| v.p().y < floor).all(|v| v.p().z.abs() < 0.50 && v.p().x.abs() < 1.5)); assert!(m.verts.iter().filter(|v| (0.115..=0.255).contains(&v.p().x.abs()) && v.p().y.abs() < 0.03).count() > 40, "no grips");
        for i in 0..FLAPS { for k in [-1.0, 0.0, 1.0, f32::NAN] { assert!(loose(i, k).is_finite()); } } assert!(gutter(f32::NAN).is_finite() && gutter(9.0).is_finite());
        assert!(own_colours("gear/glider_eaves") && own_colours("gear/glider_eaves_slate") && !own_colours("gear/glider") && !own_colours("gear/glider_eavesdrop") && !own_colours(""));
    }
}
