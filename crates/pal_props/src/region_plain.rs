//! Props that only region `plain` uses (Windsock Field, the wind plains). Registered as `plain/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
//! The Windflower is three meshes so that it can turn: `windflower_frame` stands, `windflower_rotor` (origin = hub, axle along Z, front -Z looks into the wind) turns in steps of
//! 22.5 degrees, `windflower_gondola` (origin = pivot) hangs from the 16 pivots at radius WHEEL_R. At every step the wheel looks and collides exactly the same.
use crate::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

/// Hub height over the pad and pivot radius of the wheel; the layout uses them too.
pub const WHEEL_HUB: f32 = 20.0;
pub const WHEEL_R: f32 = 14.4;
/// Drop of a lee wall from turf to foot, and the length of one panel.
pub const LEE_H: f32 = 1.5;
pub const LEE_W: f32 = 2.5;

const POPPY: S = s(Mat::Fabric, 0xE2523C);
const LAVENDER: S = s(Mat::Fabric, 0x9C8AD2);
const CANVAS: S = s(Mat::Fabric, 0xF4ECDA);
const AMBER_C: S = s(Mat::Fabric, 0xE8B64A);
const INK_C: S = s(Mat::Fabric, 0x33447A);
const WHITE_W: S = s(Mat::WoodPainted, 0xF1E8D4);
const CHALK: S = s(Mat::StoneBlock, 0xF6F1E4);
const TURF: S = s(Mat::Grass, 0xC7D6A6);
fn h2(a: i32, b: i32) -> f32 { hash2(a, b, 29) }
fn j2(a: i32, b: i32) -> f32 { h2(a, b) * 2.0 - 1.0 }
/// Box edges nudged so that stones and hewn timber are never square.
fn lump(size: Vec3, bev: f32, amt: f32, seed: i32) -> MeshData { cbox(size, bev, false).map(|v| { let p = v.p(); let c = (p.x > 0.0) as i32 | ((p.y > 0.0) as i32) << 1 | ((p.z > 0.0) as i32) << 2; v.pos = (p + vec3(j2(seed, c), j2(seed, c + 8), j2(seed, c + 16)) * amt).into() }).smooth_normals(40.0) }
/// Gives every vertex of a cloth its share of wind.
fn blown(m: MeshData, w: impl Fn(Vec3) -> f32) -> MeshData { m.map(|v| v.wind = (w(v.p()) * 255.0).clamp(0.0, 255.0) as u8) }

/// Cloth seen from both sides, front and back a hand apart so that they never fight for the same pixel.
pub(crate) fn cloth(m: MeshData) -> MeshData { let b = m.clone().map(|v| { let n = v.n(); v.pos = (v.p() - n * 0.03).into(); v.set_n(-n) }); let mut b = b; for c in b.idx.chunks_mut(3) { c.swap(1, 2) } m.with(b) }

// ---------- the lee: a wall that faces away from the wind ----------
/// One panel. y = 0 is the foot, the wall faces -Z (downwind), the turf of the bank lies behind it at LEE_H.
fn lee(k: &mut K, v: i32) {
    let (w, h) = (LEE_W, LEE_H); k.jit = 0.07;
    k.sb(vec3(0.0, (h - 0.65) * 0.5, 1.43), vec3(w, h + 0.75, 2.9));
    let stone = v == 1; // chalk blocks where the timber was replaced
    if stone { let rows = if k.lod == 2 { 1 } else { 4 }; let rh = (h + 0.35) / rows as f32; for r in 0..rows { let n = if k.lod == 2 { 1 } else { 4 + (r % 2) }; let mut x = -w * 0.5; for i in 0..n { let bw = w / n as f32 * if n > 1 { 1.0 + 0.24 * j2(r, i) } else { 1.0 }; let e = (x + bw).min(w * 0.5); let e = if i == n - 1 { w * 0.5 } else { e }; let sz = vec3(e - x - 0.018, rh - 0.018, 0.4);
        let m = lump(sz, k.bev(0.035), if k.hi() { 0.018 } else { 0.0 }, r * 9 + i); k.put(m.at(vec3((x + e) * 0.5, -0.35 + (r as f32 + 0.5) * rh, 0.2 + 0.03 * j2(r, i + 5))), if h2(r, i + 20) > 0.72 { s(Mat::StoneBlock, 0xD9CDB6) } else { CHALK }); x = e } } }
    else { let n = if k.lod == 2 { 1 } else { 5 }; let bh = (h + 0.35) / n as f32; k.b(vec3(0.0, (h - 0.35) * 0.5, 0.2), vec3(w, h + 0.33, 0.1), 0.0, TIMBER_D.k(0.55));
        for i in 0..n { let y = -0.35 + (i as f32 + 0.5) * bh; let c = [TIMBER_G, TIMBER, TIMBER_G.k(0.9), TIMBER_G, TIMBER_D.k(1.2)][((i + v) % 5) as usize]; let cut = if i == 3 && v == 2 { 0.5 } else { 0.0 }; k.br(vec3(-cut * 0.5, y, 0.1 + 0.02 * j2(i, v)), vec3(w - 0.01 - cut, bh - 0.024, 0.075), 0.012, Quat::from_rotation_z(0.012 * j2(i, v + 3)), c) }
        if v == 2 && k.lod < 2 { k.br(vec3(0.5, -0.35 + 3.4 * bh, 0.03), vec3(1.7, bh * 0.8, 0.05), 0.01, Quat::from_rotation_z(0.05), s(Mat::WoodPainted, 0xA9B4A4)) }
        // driven posts lean into the bank
        for (i, x) in [-0.86f32, 0.36].into_iter().enumerate() { let x = x + 0.1 * j2(v, i as i32); let top = h + 0.05 + 0.07 * h2(v, i as i32 + 7); k.cone(vec3(x, -0.6, -0.09), vec3(x + 0.02, top, 0.05), 0.105, 0.09, 9, TIMBER_D.k(1.05)); if k.hi() { k.rod(vec3(x, h - 0.32, -0.02), vec3(x, h - 0.32, 0.45), 0.018, 6, STEEL); k.b(vec3(x, h - 0.32, -0.085), vec3(0.11, 0.11, 0.02), 0.004, STEEL) } } }
    // coping, then the turf rolled over it
    let cw = if stone { CHALK.k(1.02) } else { TIMBER.k(1.05) }; k.br(vec3(0.0, h + 0.035, 0.14), vec3(w + 0.02, 0.085, 0.38), 0.014, Quat::from_rotation_x(0.03), cw);
    let n = if k.lod == 0 { 8 } else { 3 }; let sod = grid(&lin(-w * 0.5 - 0.02, w * 0.5 + 0.02, n), &[1.0, 0.82, 0.35, 0.10, 0.0], 70.0, |x, q| { let e = 1.0 - (x.abs() / (w * 0.5)).powi(6) * 0.3; let lip = 0.05 * (x * 3.1 + v as f32).sin() + 0.03 * (x * 7.7).sin(); vec3(x, h + [(0.0f32, 0.02f32), (0.10, 0.08), (0.35, 0.07), (0.82, 0.04), (1.0, -0.07)].iter().rev().fold(0.0, |a, p| if (q - p.0).abs() < 1e-3 { p.1 } else { a }) * e, lerp(0.2 + lip, 3.0, q)) }); k.put(sod, TURF);
    if k.lod < 2 { let n = if k.hi() { 4 } else { 0 }; for i in 0..n { let x = -w * 0.5 + (i as f32 + 0.5 + 0.8 * j2(i, v + 70)) * w / n as f32; let hh = 0.05 + 0.10 * h2(i, v + 30); let g = mix_rgb([128, 150, 74], [196, 184, 104], h2(i, v + 40)); k.raw(card(if k.hi() { 0.34 } else { 0.6 }, hh).card_paint(Mat::Fern, g, 90).ry(0.5 * j2(i, 9)).rx(-0.35).at(vec3(x, h + 0.09, 0.27 + 0.1 * j2(i, 12)))) }
        // rank grass where the mower cannot reach the foot
        let n = if k.hi() { 10 } else { 4 }; for i in 0..n { let x = -w * 0.5 + (i as f32 + 0.5) * w / n as f32 + 0.1 * j2(i, 51); let hh = 0.2 + 0.24 * h2(i, v + 60); k.raw(card(if k.hi() { 0.42 } else { 0.7 }, hh).card_paint(Mat::Fern, mix_rgb([92, 124, 62], [150, 156, 84], h2(i, v + 44)), 70).ry(0.6 * j2(i, 19)).at(vec3(x, -0.05, -0.1 - 0.12 * h2(i, 13)))) } }
}
fn lee_a(k: &mut K) { lee(k, 0) }
fn lee_b(k: &mut K) { lee(k, 1) }
/// The way a lee ends: a tight palisade that turns back into the bank and steps down with it. The wall joins at -X.
fn lee_end(k: &mut K) {
    k.jit = 0.08; let n = if k.lod == 2 { 6 } else { 11 }; let r = 2.3f32; let rl = if k.lod == 2 { 0.24 } else { 0.145 };
    for i in 0..n { let f = (i as f32 + 0.5) / n as f32; let a = f * PI * 0.5; let c = vec3(-1.25 + a.sin() * r, 0.0, 0.14 + (1.0 - a.cos()) * r); let top = LEE_H * (1.0 - f * f * 0.62) + 0.1 + 0.09 * j2(i, 2);
        k.cone(vec3(c.x, -0.6, c.z), vec3(c.x + 0.02 * j2(i, 4), top, c.z + 0.02), rl * 1.06, rl, if k.hi() { 9 } else { 6 }, [TIMBER_D.k(1.05), TIMBER_G, TIMBER_D.k(1.2), TIMBER][(i * 5 + 1) as usize % 4]); if i % 2 == 0 { let q = Quat::from_rotation_y(-a); k.sbr(vec3(c.x, (top - 0.6) * 0.5, c.z) + q * vec3(0.16, 0.0, 0.2), vec3(0.68, top + 0.6, 0.6), q) } }
    // the turf behind the logs, one fan
    let m = grid(&lin(0.0, PI * 0.5, if k.lod == 0 { 7 } else { 3 }), &[1.0, 0.55, 0.0], 70.0, |a, q| { let f = a / (PI * 0.5); let rr = r - 0.12; let e = vec3(-1.25 + a.sin() * rr, LEE_H * (1.0 - f * f * 0.62) + 0.07, 0.2 + (1.0 - a.cos()) * rr); let c = vec3(-1.27, LEE_H + 0.0, 3.0); e.lerp(c, q) }); k.put(m, TURF); k.put(grid(&[-1.75, -1.2], &[3.0, 0.3], 70.0, |x, z| vec3(x, LEE_H + 0.05 - 0.02 * z, z)), TURF); // laps under the last panel
    if k.lod < 2 { for i in 0..8 { let a = (i as f32 + 0.5) / 8.0 * PI * 0.5; let x = vec3(-1.25 + a.sin() * (r + 0.24), -0.05, 0.14 + r - a.cos() * (r + 0.24)); k.raw(card(0.4, 0.2 + 0.2 * h2(i, 3)).card_paint(Mat::Fern, mix_rgb([92, 124, 62], [150, 156, 84], h2(i, 5)), 70).ry(-a + 0.4 * j2(i, 6)).at(x)) } }
}
fn lee_end_b(k: &mut K) { k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), lee_end) }

// ---------- small things ----------
/// Four metres of mown-in chalk, laid on the turf.
fn chalk_line(k: &mut K) { let n = 6; let m = grid(&lin(-2.0, 2.0, n), &[0.075, -0.075], 60.0, |x, z| vec3(x, 0.035, z * (1.0 + 0.22 * (x * 5.3).sin()) + 0.012 * (x * 2.1).sin())); k.put(m, s(Mat::Flat, 0xF4EEDF)) }
/// A handful of single flowers, for where a bed gives out. Petals take the instance tint.
fn loose_flowers(k: &mut K) { let n = if k.hi() { 9 } else { 4 }; for i in 0..n { let a = i as f32 * 2.4; let r = 0.22 + 0.62 * h2(i, 3); let (b, h) = (vec3(a.cos() * r, -0.03, a.sin() * r), 0.3 + 0.24 * h2(i, 5)); let tip = b + vec3(0.07 * j2(i, 7), h, 0.07 * j2(i, 8)); if k.hi() { k.rod(b, tip, 0.008, 3, s(Mat::Flat, 0x7C9A4E)) }
    let w = if k.hi() { 0.075 } else { 0.12 }; let m = grid(&[0.0, 1.57, 3.14, 4.71, TAU], &[0.0, 1.0], 60.0, |g, q| tip + vec3(g.cos() * w * q, 0.035 * q, g.sin() * w * q)); k.put(blown(two_sided(m), |_| 0.35), s(Mat::Flat, 0xFFFFFF).tint()) }
    if k.lod < 2 { for i in 0..3 { k.raw(card(0.36, 0.2).card_paint(Mat::Fern, [112, 142, 74], 60).ry(i as f32 * 1.1).at(vec3(0.2 * j2(i, 31), -0.03, 0.2 * j2(i, 32)))) } } }
/// Slung canvas chair, looks to -Z. Canvas takes the instance tint.
fn deck_chair(k: &mut K) {
    let f = TIMBER.k(1.05); let tn = CANVAS.tint(); k.mir(|k| { k.beam(vec3(0.27, 0.0, -0.42), vec3(0.27, 0.98, 0.46), 0.032, 0.055, 0.006, f); k.beam(vec3(0.235, 0.0, 0.42), vec3(0.235, 0.46, -0.38), 0.032, 0.05, 0.006, f) });
    for (a, z) in [(0.98f32, 0.46f32), (0.03, -0.4)] { k.rod(vec3(-0.29, a, z), vec3(0.29, a, z), 0.018, 6, f) } for (a, z) in [(0.46f32, -0.38f32), (0.03, 0.41)] { k.rod(vec3(-0.25, a, z), vec3(0.25, a, z), 0.018, 6, f) }
    let path = [(0.98f32, 0.46f32), (0.72, 0.27), (0.46, 0.1), (0.29, -0.06), (0.27, -0.2), (0.35, -0.31), (0.46, -0.38)]; let strips: &[(f32, f32, S)] = if k.lod == 2 { &[(-0.24, 0.24, CANVAS)] } else { &[(-0.24, -0.15, tn), (-0.15, -0.05, CANVAS), (-0.05, 0.05, tn), (0.05, 0.15, CANVAS), (0.15, 0.24, tn)] };
    let ys: Vec<f32> = (0..path.len()).map(|i| i as f32).collect(); for (a, b, p) in strips { let m = grid(&[*a, *b], &ys, 80.0, |x, i| { let q = path[i as usize]; vec3(x, q.0 - 0.02 * (1.0 - (x / 0.24).powi(2)), q.1) }); k.put(cloth(m), *p) }
    k.sb(vec3(0.0, 0.36, 0.05), vec3(0.56, 0.72, 0.8)); // clearly higher than a step (0.5): otherwise he walks up on it and stands with his shins in the cloth
}
/// Windsock on a 6.4 m mast. The sleeve streams to -Z: turn -Z downwind.
fn windsock(k: &mut K) {
    k.c(vec3(0.0, -0.15, 0.0), 0.34, 0.28, 0.32, 10, 0.04, CONC); k.cone(vec3(0.0, 0.1, 0.0), vec3(0.0, 6.4, 0.0), 0.075, 0.05, 9, CREAM); k.bands(vec3(0.0, 1.2, 0.0), vec3(0.0, 2.7, 0.0), 0.082, 9); k.ball(vec3(0.0, 6.46, 0.0), 0.09, 8, AMBER);
    if k.lod < 2 { for i in 0..3 { let a = i as f32 * TAU / 3.0 + 0.5; let p = vec3(a.cos() * 1.5, 0.0, a.sin() * 1.5); k.rod(vec3(0.0, 4.4, 0.0), p, 0.011, 4, STEEL); k.beam(p - Vec3::Y * 0.2, p + Vec3::Y * 0.18, 0.05, 0.05, 0.0, TIMBER_D) } }
    let axis = |t: f32| vec3(0.0, 6.05 - 0.55 * t * t, -0.2 - 2.9 * t); let rad = |t: f32| lerp(0.42, 0.17, t); k.at(t(0.0, 6.05, -0.2) * rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.42, 0.022, 18, INK)); k.rod(vec3(0.0, 6.05, 0.0), vec3(0.0, 6.47, -0.2), 0.02, 5, INK);
    for (a, b, p) in [(0.0, 0.42, POPPY), (0.42, 0.58, CANVAS), (0.58, 0.72, LAVENDER), (0.72, 1.0, POPPY)] { let n = k.segs(16) as usize; let m = grid(&lin(0.0, TAU, n), &lin(a, b, if k.hi() { 3 } else { 1 }), 70.0, |u, q| { let r = rad(q) * (1.0 + 0.05 * (u * 3.0 + q * 14.0).sin()); axis(q) + vec3(u.cos() * r, u.sin() * r, 0.0) }); let m = blown(cloth(m), |p| 0.7 * saturate(-p.z / 3.0)); k.put(m, p) }
    k.sc(vec3(0.0, -0.15, 0.0), 0.12, 6.5);
}

/// Survey kite on 24 m of line, streaming to -Z: turn -Z downwind. The sail takes the instance tint.
fn kite(k: &mut K) {
    k.beam(vec3(0.0, -0.3, 0.08), vec3(0.0, 0.62, -0.06), 0.09, 0.09, 0.01, TIMBER_D); k.at(t(0.0, 0.34, 0.0) * rz(PI * 0.5), |k| k.c(vec3(0.0, -0.16, 0.0), 0.11, 0.11, 0.32, 8, 0.02, AMBER)); k.sb(vec3(0.0, 0.2, 0.0), vec3(0.2, 0.9, 0.2));
    let c = vec3(0.0, 15.5, -18.0); let n = if k.lod == 2 { 3 } else { 9 }; let l: Vec<Vec3> = (0..=n).map(|i| { let f = i as f32 / n as f32; vec3(0.0, 0.4, -0.05).lerp(c, f) - Vec3::Y * (f * (1.0 - f) * 4.2) }).collect(); k.tube(&l, &[0.008], 3, CREAM);
    // two trapezoid wings with a lift: broad above, clipped below, open in the middle
    k.at(Mat4::from_translation(c) * rx(-0.55), |k| { for sd in [-1.0f32, 1.0] { let pt = |a: f32, b: f32| { let w = lerp(0.95, 2.1, b); vec3(sd * a * w, lerp(-1.35, 1.35, b) - 0.25 * a * b, 0.55 * a * a * -0.8) }; let m = |b0: f32, b1: f32| { let g = grid(&[0.0, 0.5, 1.0], &[b0, b1], 60.0, pt); blown(cloth(if sd < 0.0 { let mut g = g; for c in g.idx.chunks_mut(3) { c.swap(1, 2) } for v in &mut g.verts { let n = -v.n(); v.set_n(n) } g } else { g }), |_| 0.8) }; k.put(m(0.0, 0.30), CANVAS); k.put(m(0.30, 0.42), INK_C); k.put(m(0.42, 1.0), CANVAS.tint()); if k.lod < 2 { k.rod(pt(0.0, 0.98), pt(1.0, 0.98), 0.025, 4, TIMBER); k.rod(pt(0.0, 0.02), pt(1.0, 0.02), 0.025, 4, TIMBER) } } k.rod(vec3(0.0, -1.5, 0.0), vec3(0.0, 1.5, 0.0), 0.03, 4, TIMBER) });
    let tail = |f: f32| c + vec3(0.35 * (f * 7.0).sin(), -1.2 - 1.6 * f + 0.3 * (f * 9.0).sin(), -6.5 * f); let q: Vec<Vec3> = (0..=8).map(|i| tail(i as f32 / 8.0)).collect(); k.tube(&q, &[0.009], 3, CREAM); if k.lod < 2 { for i in 1..=7 { let o = tail(i as f32 / 7.0); let m = grid(&[-0.3, 0.0, 0.3], &[-1.0, 1.0], 60.0, |x, y| o + vec3(x, y * x.abs() * 0.55, 0.0)); k.put(blown(cloth(m), |_| 1.0), [CANVAS.tint(), CANVAS.tint(), CANVAS.tint(), CANVAS, INK_C][i % 5]) } }
}

// ---------- the Windflower ----------
/// Two trestles, axle, platform with a stair at each end, brake lever. Stands on a level pad, axle along Z.
fn windflower_frame(k: &mut K) {
    k.jit = 0.03; let hub = WHEEL_HUB; let paint = CREAM; let bracing = s(Mat::MetalPainted, 0xB8A9DC); // white frame, lavender bracing
    for z in [-2.3f32, 2.3] { let leg = |sd: f32, y: f32| vec3(sd * lerp(7.2, 0.35, y / hub), y, z * lerp(1.25, 0.62, y / hub));
        for sd in [-1.0f32, 1.0] { k.b(leg(sd, 0.0) + vec3(0.0, 0.1, 0.0), vec3(1.5, 0.7, 1.3), 0.08, CONC); k.sb(leg(sd, 0.0) + vec3(0.0, 0.1, 0.0), vec3(1.5, 0.7, 1.3)); // a box girder that tapers
            for (a, b, w) in [(0.4f32, 7.0f32, 0.5f32), (7.0, 13.5, 0.42), (13.5, hub, 0.34)] { let (p, q) = (leg(sd, a), leg(sd, b)); k.beam(p, q, w, w, 0.03, paint); let d = q - p; let zz = d.normalize(); let x = Vec3::Y.cross(zz).normalize(); k.sbr((p + q) * 0.5, vec3(w, w, d.length()), Quat::from_mat3(&Mat3::from_cols(x, zz.cross(x), zz))); if k.lod < 2 { k.beam(q - zz * 0.22, q + zz * 0.22, w + 0.12, w + 0.12, 0.0, INK) } }
            if k.lod < 2 { let (p, q) = (leg(sd, 1.2), leg(sd, 3.3)); k.beam(p, q, 0.56, 0.56, 0.0, CORAL); let q2 = p.lerp(q, 0.62); k.beam(q2, q, 0.57, 0.57, 0.0, INK) } }
        for (i, y) in [4.6f32, 9.4, 14.2].into_iter().enumerate() { let (a, b) = (leg(-1.0, y), leg(1.0, y)); k.beam(a, b, 0.2, 0.26, 0.0, paint); let y1 = [9.4f32, 14.2, 18.0][i]; if k.lod < 2 { let (c, d) = (leg(-1.0, y1), leg(1.0, y1)); k.beam(a, d, 0.11, 0.11, 0.0, bracing); k.beam(b, c, 0.11, 0.11, 0.0, bracing) } }
        k.at(t(0.0, hub, z * 0.62) * rx(PI * 0.5), |k| k.c(vec3(0.0, -0.3, 0.0), 0.62, 0.62, 0.6, 14, 0.06, INK)); }
    k.rod(vec3(0.0, hub, -2.1), vec3(0.0, hub, 2.1), 0.26, 12, STEEL); k.sb(vec3(0.0, hub, 0.0), vec3(0.8, 0.8, 4.0));
    // platform: 8 x 3.4 m at 3.1 m, striped valance, rails with gaps for the stairs
    let (y, hx, hz) = (3.1f32, 4.0f32, 1.7f32); let deck = s(Mat::WoodPlanks, 0xC9AD82); k.b(vec3(0.0, y - 0.09, 0.0), vec3(hx * 2.0, 0.18, hz * 2.0), 0.02, deck); k.sb(vec3(0.0, y - 0.09, 0.0), vec3(hx * 2.0, 0.18, hz * 2.0));
    for x in [-3.8f32, -1.3, 1.3, 3.8] { for z in [-1.55f32, 1.55] { k.b(vec3(x, y * 0.5 - 0.1, z), vec3(0.2, y + 0.1, 0.2), 0.0, WHITE_W); k.sb(vec3(x, y * 0.5 - 0.1, z), vec3(0.2, y + 0.1, 0.2)) } if k.hi() { k.beam(vec3(x, 0.5, -1.5), vec3(x, y - 0.3, 1.5), 0.08, 0.1, 0.0, TIMBER_G) } }
    for z in [-1.0f32, 1.0] { let zz = z * (hz + 0.02); if k.lod < 2 { let n = 15; for i in 0..n { let w = hx * 2.0 / n as f32; let x = -hx + (i as f32 + 0.5) * w; let q = [vec2(-w * 0.5, 0.0), vec2(w * 0.5, 0.0), vec2(w * 0.5, -0.38), vec2(0.0, -0.56), vec2(-w * 0.5, -0.38)]; k.ex(&q, 0.03, 0.0, t(x, y - 0.02, zz), [LAVENDER, LAVENDER, LAVENDER, CANVAS, INK_C][i as usize % 5]) } } else { k.b(vec3(0.0, y - 0.25, zz), vec3(hx * 2.0, 0.45, 0.03), 0.0, LAVENDER) }
        for x in [-4.0f32, -2.0, 0.0, 2.0, 4.0] { k.b(vec3(x, y + 0.5, z * 1.62), vec3(0.09, 1.0, 0.09), 0.0, WHITE_W) } for q in [0.55f32, 1.02] { k.b(vec3(0.0, y + q, z * 1.62), vec3(hx * 2.0, 0.08, 0.07), 0.0, if q > 1.0 { TIMBER } else { WHITE_W }) } k.sb(vec3(0.0, y + 1.02, z * 1.62), vec3(hx * 2.0, 0.1, 0.08)); k.sb(vec3(0.0, y + 0.55, z * 1.62), vec3(hx * 2.0, 0.1, 0.08)) }
    for sd in [-1.0f32, 1.0] { let (a, b) = (vec3(sd * hx, y, 0.0), vec3(sd * (hx + 4.6), 0.0, 0.0)); k.sramp(a, b, 1.9, 0.2); let n = if k.lod == 2 { 0 } else { 13 }; for i in 0..n { let f = (i as f32 + 0.5) / n as f32; k.b(a.lerp(b, f) + vec3(0.0, 0.02, 0.0), vec3(0.4, 0.05, 1.8), 0.0, deck) } for z in [-0.95f32, 0.95] { k.beam(a + vec3(0.0, -0.12, z), b + vec3(0.0, -0.05, z), 0.07, 0.28, 0.0, WHITE_W); k.beam(a + vec3(0.0, 0.95, z), b + vec3(sd * -0.2, 1.0, z), 0.07, 0.07, 0.0, TIMBER); for f in [0.0f32, 0.48, 0.94] { let q = a.lerp(b, f); k.b(q + vec3(0.0, 0.48, z), vec3(0.07, 0.96, 0.07), 0.0, WHITE_W) } } if k.lod == 2 { k.beam(a, b, 1.8, 0.1, 0.0, deck) } }
    // the deck ends beside the stairs are closed
    for sx in [-1.0f32, 1.0] { for z in [-1.29f32, 1.29] { for q in [0.55f32, 1.02] { k.b(vec3(sx * hx, y + q, z), vec3(0.07, 0.08, 0.68), 0.0, WHITE_W); } k.sb(vec3(sx * hx, y + 0.55, z), vec3(0.1, 1.1, 0.68)) } }
    // the vane behind the hub: seen from the side the wheel has a body
    let (va, vb) = (vec3(0.0, hub + 0.3, 1.8), vec3(0.0, hub + 1.0, 10.4)); k.beam(va, vb, 0.2, 0.26, 0.0, paint); if k.lod < 2 { for (a, b) in [(vec3(0.0, hub + 3.2, 1.6), 0.55f32), (vec3(0.0, hub + 3.2, 1.6), 0.95)] { k.rod(a, va.lerp(vb, b), 0.03, 4, INK) } k.rod(vec3(0.0, hub, 1.6), vec3(0.0, hub + 3.3, 1.6), 0.09, 6, paint) }
    for (z0, z1, c) in [(6.0f32, 7.5f32, LAVENDER), (7.5, 9.0, CANVAS), (9.0, 10.6, POPPY)] { let top = |z: f32| hub + 3.4 + 0.42 * (z - 6.0); let low = |z: f32| hub - 0.5 - 0.30 * (z - 6.0); let m = grid(&[z0, (z0 + z1) * 0.5, z1], &if k.hi() { vec![0.0, 0.5, 1.0] } else { vec![0.0, 1.0] }, 60.0, |z, q| vec3(0.16 * (z * 2.1).sin() * (q * PI).sin(), lerp(low(z), top(z) - if z > 10.0 { 1.1 } else { 0.0 }, q), z)); k.put(blown(cloth(m), |p| 0.4 * saturate((p.z - 6.0) / 4.6)), c) }
    // brake: a cream drum, a band and a lever as tall as a person
    k.at(t(2.9, y, 1.05), |k| { k.c(Vec3::ZERO, 0.3, 0.26, 0.5, 14, 0.04, CREAM); k.at(t(0.0, 0.46, 0.0), |k| k.ring(Vec3::ZERO, 0.28, 0.03, 16, INK)); k.beam(vec3(0.0, 0.3, 0.0), vec3(-0.55, 1.55, -0.1), 0.08, 0.1, 0.012, CORAL); k.ball(vec3(-0.58, 1.62, -0.1), 0.1, 10, CREAM); k.sb(vec3(0.0, 0.3, 0.0), vec3(0.6, 0.6, 0.6)) });
}
/// Wheel with two rings of sixteen canvas sails. Origin = hub, front -Z looks into the wind.
fn windflower_rotor(k: &mut K) {
    k.jit = 0.02; let n = 16; let a1 = TAU / n as f32; let at = |a: f32, r: f32, z: f32| vec3(a.sin() * r, a.cos() * r, z); let zr = 1.5f32; let lo = k.lod == 2;
    for i in 0..n { let (a, b) = (i as f32 * a1, (i + 1) as f32 * a1); for z in if lo { vec![0.0] } else { vec![-zr, zr] } { let rim = if i % 5 < 3 { CREAM } else if i % 5 == 3 { INK } else { CORAL }; k.beam(at(a, WHEEL_R, z), at(b, WHEEL_R, z), 0.2, 0.24, 0.0, rim); if !lo { k.beam(at(a, 6.95, z), at(b, 6.95, z), 0.12, 0.12, 0.0, CREAM) } k.rod(at(a, 0.6, z * 0.75), at(a, WHEEL_R, z), 0.07, 5, CREAM) }
        if k.lod < 2 { k.rod(at(a, WHEEL_R, -zr), at(a, WHEEL_R, zr), 0.06, 7, STEEL); k.rod(at(a, 6.95, -zr), at(b, WHEEL_R, zr), 0.022, 4, STEEL) }
        let m = at(a + a1 * 0.5, WHEEL_R * 0.995, 0.0); k.sbr(m, vec3(WHEEL_R * a1, 0.26, zr * 2.0), Quat::from_rotation_z(-(a + a1 * 0.5)));
        // sails: laced to one spoke, the free edge drawn back so that the wind slides off it
        for (r0, r1, cols) in [(7.3f32, 11.9f32, [LAVENDER, CANVAS, POPPY, AMBER_C]), (2.2, 6.6, [POPPY, LAVENDER, AMBER_C, CANVAS])] { let main = cols[(i % 4) as usize]; let hem = if main.c == CANVAS.c { AMBER_C } else if main.c == POPPY.c || main.c == AMBER_C.c { INK_C } else { CANVAS };
            let f = |u: f32, q: f32| { let r = lerp(r0, r1, q); let w = a1 * lerp(0.50, 0.80, q) * (1.0 - 0.10 * (q * PI).sin()); let belly = (u * PI).sin() * (0.22 + 0.62 * (q * PI).sin()); let hemr = 0.22 * (u * PI).sin() * (q - 0.5) * -1.0; at(a + 0.008 + u * w, r + hemr, lerp(-zr * 0.94, zr * 0.55, u.powf(0.9)) + belly) };
            let (nu, nv) = [(3, 4), (2, 2), (1, 1)][k.lod as usize]; for (u0, u1, nn, p) in if lo { vec![(0.0f32, 1.0f32, nu, main)] } else { vec![(0.0, 0.80, nu, main), (0.80, 1.0, 1, hem)] } { let m = grid(&lin(u0, u1, nn), &lin(0.0, 1.0, nv), 80.0, f); let m = blown(cloth(m), |p| { let g = p.x.atan2(p.y).rem_euclid(TAU) - a; 0.62 * saturate(g / (a1 * 0.8)) }); k.put(m, p) }
            if k.hi() { k.rod(f(1.0, 1.0), at(b, r1, zr * 0.8), 0.014, 3, INK); k.rod(f(1.0, 0.0), at(b, r0 + 0.3, zr * 0.6), 0.014, 3, INK) } } }
    k.at(rx(-PI * 0.5), |k| { k.lathe(vec3(0.0, 0.7, 0.0), &[(1.5, 0.0), (1.55, 0.25), (1.3, 0.55), (0.7, 0.85), (0.0, 0.98)], 20, AMBER); k.lathe(vec3(0.0, -1.0, 0.0), &[(0.0, 0.0), (1.0, 0.02), (1.15, 0.4), (1.5, 1.7)], 20, INK) }); // the eye of the flower
}
/// A round tub under a striped parasol, hanging from its pivot. Parasol takes the instance tint.
fn windflower_gondola(k: &mut K) {
    let tn = CANVAS.tint(); let y0 = -2.25f32; let tub = s(Mat::WoodPainted, 0xF1E8D4); k.rod(vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, 1.0), 0.05, 7, INK);
    let far = k.lod == 2; if far { k.lathe(vec3(0.0, y0, 0.0), &[(0.0, 0.0), (0.62, 0.0), (0.92, 0.88)], 8, tub); k.rod(vec3(0.0, y0 + 0.3, 0.0), vec3(0.0, 0.0, 0.0), 0.06, 3, INK); k.lathe(vec3(0.0, -0.8, 0.0), &[(0.7, 0.05), (1.12, 0.0), (0.0, 0.5)], 8, tn) } else {
    k.lathe(vec3(0.0, y0, 0.0), &[(0.0, 0.0), (0.62, 0.0), (0.80, 0.12), (0.90, 0.5), (0.92, 0.86), (0.86, 0.88), (0.82, 0.5), (0.0, 0.42)], 12, tub); k.at(t(0.0, y0 + 0.88, 0.0), |k| k.ring(Vec3::ZERO, 0.89, 0.045, 12, TIMBER)); k.lathe(vec3(0.0, y0 + 0.44, 0.0), &[(0.905, 0.0), (0.925, 0.16)], 12, tn);
    for i in 0..4 { let a = i as f32 * PI * 0.5 + PI * 0.25; k.rod(vec3(a.cos() * 0.84, y0 + 0.86, a.sin() * 0.84), vec3(a.cos() * 0.7, -0.62, a.sin() * 0.7), 0.024, 4, INK) } k.rod(vec3(0.0, -0.34, 0.0), vec3(0.0, 0.0, 0.0), 0.05, 6, INK) }
    let n = if far { 0 } else { 10 }; for i in 0..n { let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU); let rows: Vec<f32> = if k.hi() { vec![1.12, 1.1, 0.0] } else { vec![1.1, 0.0] }; let m = grid(&[b, a], &rows, 50.0, |g, r| { let skirt = r > 1.11; vec3(g.cos() * r.min(1.1), if skirt { -0.86 } else { -0.66 + 0.36 * (1.0 - (r / 1.1).powf(1.5)) }, g.sin() * r.min(1.1)) }); k.put(cloth(m), if i % 2 == 0 { tn } else { CANVAS }) }
    k.sc(vec3(0.0, y0, 0.0), 0.88, 0.9); k.sb(vec3(0.0, -0.5, 0.0), vec3(1.5, 0.25, 1.5));
}

// ---------- the fair and the airfield ----------
/// Five metres of canvas hall on arched ribs, 14 m wide, 7 m high, open along Z. Canvas takes the instance tint; put bays of two tints side by side for stripes.
fn canvas_bay(k: &mut K) {
    let n = [14usize, 8, 5][k.lod as usize]; let arc = |a: f32, r: f32| vec3(a.cos() * r, 0.6 + a.sin().max(0.0).powf(0.8) * (r - 0.6), 0.0); let r = 7.0f32;
    let m = grid(&lin(0.0, PI, n), &lin(-2.5, 2.5, if k.hi() { 4 } else { 1 }), 60.0, |a, z| { let sag = 0.16 * (1.0 - (z / 2.5).powi(2)) * a.sin(); arc(a, r - sag) + Vec3::Z * z }); k.put(cloth(m), CANVAS.tint());
    for z in if k.lod == 2 { vec![2.42f32] } else { vec![-2.42f32, 2.42] } { for i in 0..n { let (a, b) = (i as f32 / n as f32 * PI, (i + 1) as f32 / n as f32 * PI); k.beam(arc(a, r - 0.12) + Vec3::Z * z, arc(b, r - 0.12) + Vec3::Z * z, 0.12, 0.2, 0.0, TIMBER) } if k.lod < 2 { k.beam(arc(0.62, r - 0.2) + Vec3::Z * z, arc(PI - 0.62, r - 0.2) + Vec3::Z * z, 0.1, 0.16, 0.01, TIMBER_G) } }
    k.mir(|k| { k.b(vec3(r, 0.3, 0.0), vec3(0.5, 0.75, 5.0), 0.03, WHITE_W); if k.lod < 2 { k.b(vec3(r + 0.26, 0.42, 0.0), vec3(0.04, 0.16, 4.96), 0.0, INK); for z in [-1.7f32, 0.0, 1.7] { k.rod(vec3(r + 0.02, 1.1, z), vec3(r + 1.5, 0.02, z), 0.014, 4, CREAM); k.beam(vec3(r + 1.45, -0.2, z), vec3(r + 1.6, 0.25, z), 0.06, 0.06, 0.0, TIMBER_D) } } });
    let q = 6; for i in 0..q { let (a, b) = (arc(i as f32 / q as f32 * PI, r - 0.08), arc((i + 1) as f32 / q as f32 * PI, r - 0.08)); let d = b - a; k.sbr((a + b) * 0.5, vec3(d.length() + 0.1, 0.24, 5.0), Quat::from_rotation_z(d.y.atan2(d.x))) } k.mir(|k| k.sb(vec3(r, 0.3, 0.0), vec3(0.5, 0.75, 5.0)));
}
/// A long sheet drying between two poles, 4 m wide. Hides, does not stop much. Takes the instance tint.
fn cloth_sheet(k: &mut K) {
    k.mir(|k| { k.cone(vec3(2.0, -0.4, 0.0), vec3(2.0, 2.75, 0.0), 0.06, 0.045, 7, TIMBER); if k.lod < 2 { k.rod(vec3(2.0, 2.65, 0.0), vec3(2.0, 0.02, 1.2), 0.01, 3, CREAM) } }); k.rod(vec3(-2.0, 2.62, 0.0), vec3(2.0, 2.62, 0.0), 0.012, 4, CREAM); let (nu, nv) = [(10, 4), (5, 2), (1, 1)][k.lod as usize];
    for (a, b, p) in if k.lod == 2 { vec![(-1.85f32, 1.85f32, CANVAS.tint())] } else { vec![(-1.85, -0.75, CANVAS.tint()), (-0.75, 0.75, CANVAS), (0.75, 1.85, CANVAS.tint())] } { let m = grid(&lin(a, b, (nu / 3).max(1)), &lin(0.32, 2.62, nv), 70.0, |x, y| { let f = 1.0 - (y - 0.32) / 2.3; vec3(x, y, 0.10 * (x * 3.7).sin() * f - 0.22 * f * f) }); k.put(blown(cloth(m), |q| 0.75 * saturate((2.6 - q.y) / 2.3)), p) }
    k.sb(vec3(0.0, 1.45, -0.05), vec3(3.7, 2.3, 0.08)); k.mir(|k| k.sb(vec3(2.0, 1.3, 0.0), vec3(0.12, 2.7, 0.12)));
}
/// Booth, 3.4 x 2.6 m, counter towards -Z. `kind` 0 = ring toss, 1 = kettles and buns, 2 = paper windmills. The awning takes the instance tint.
fn booth(k: &mut K, kind: i32) {
    let (w, d) = (3.4f32, 2.6f32); k.mir(|k| { for z in [-1.0f32, 1.0] { let h = if z < 0.0 { 2.9 } else { 2.45 }; k.b(vec3(w * 0.5 - 0.08, h * 0.5 - 0.1, z * (d * 0.5 - 0.08)), vec3(0.1, h + 0.2, 0.1), 0.012, WHITE_W) } k.b(vec3(w * 0.5 - 0.08, 0.6, 0.0), vec3(0.05, 1.1, d - 0.2), 0.008, TIMBER.k(1.05)); k.sb(vec3(w * 0.5 - 0.08, 0.6, 0.0), vec3(0.08, 1.2, d)) });
    let n = if k.lod == 2 { 1 } else { 7 }; let ww = w + 0.5; for i in 0..n { let (a, b) = (-ww * 0.5 + ww * i as f32 / n as f32, -ww * 0.5 + ww * (i + 1) as f32 / n as f32); let p = if i % 2 == 0 { CANVAS.tint() } else { CANVAS }; let hang = if i % 2 == 0 { 0.36 } else { 0.28 }; let vs: Vec<f32> = if k.lod == 2 { vec![0.0, 2.0] } else { vec![0.0, 1.0, 2.0, 3.0] };
        let m = grid(&[a, b], &vs, 40.0, |x, v| [vec3(x, 2.42, d * 0.5 + 0.12), vec3(x, 2.66, 0.1), vec3(x, 2.92, -d * 0.5 - 0.55), vec3(x, 2.92 - hang, -d * 0.5 - 0.6)][v as usize]); k.put(blown(cloth(m), |q| if q.z < -1.8 { 0.3 } else { 0.0 }), p) } k.sbr(vec3(0.0, 2.7, -0.2), vec3(ww, 0.1, d + 0.7), Quat::from_rotation_x(0.155));
    k.b(vec3(0.0, 0.98, -d * 0.5 + 0.18), vec3(w - 0.1, 0.07, 0.62), 0.012, TIMBER); let pn = if k.lod == 2 { 1 } else { 5 }; for i in 0..pn { let x = -w * 0.5 + 0.1 + (w - 0.2) * (i as f32 + 0.5) / pn as f32; k.b(vec3(x, 0.47, -d * 0.5 + 0.02), vec3((w - 0.2) / pn as f32 - 0.02, 0.94, 0.05), 0.008, if k.lod < 2 && i % 5 == 3 { s(Mat::WoodPainted, 0x33447A) } else if i % 5 == 4 { WHITE_W } else { s(Mat::WoodPainted, 0x9C8AD2) }) } k.sb(vec3(0.0, 0.5, -d * 0.5 + 0.18), vec3(w, 1.02, 0.62));
    k.b(vec3(0.0, 1.25, d * 0.5 - 0.06), vec3(w - 0.2, 2.3, 0.05), 0.0, s(Mat::WoodPainted, 0xCFC3E4)); k.sb(vec3(0.0, 1.25, d * 0.5 - 0.06), vec3(w - 0.2, 2.4, 0.1)); if k.lod == 2 { return }
    k.b(vec3(0.0, 1.5, d * 0.5 - 0.26), vec3(w - 0.3, 0.05, 0.34), 0.006, TIMBER); match kind {
        0 => { for i in 0..9 { let (x, z) = (-1.2 + (i % 3) as f32 * 1.2, 0.1 + (i / 3) as f32 * 0.32); let h = 0.45 + 0.16 * (i / 3) as f32; k.cone(vec3(x, 0.0, z), vec3(x, h + 0.35, z), 0.05, 0.03, 7, [CORAL, CREAM, INK][i % 3]); if i % 4 == 1 { k.at(t(x + 0.02, h + 0.1, z) * rx(0.2), |k| k.ring(Vec3::ZERO, 0.13, 0.014, 12, AMBER)) } } for i in 0..5 { k.at(t(-1.1 + i as f32 * 0.17, 1.03, -1.05) * rz(0.08 * i as f32), |k| k.ring(Vec3::ZERO, 0.13, 0.014, 12, AMBER)) } }
        1 => { k.lathe(vec3(-0.9, 1.02, -1.1), &[(0.0, 0.0), (0.24, 0.0), (0.3, 0.12), (0.27, 0.3), (0.1, 0.36), (0.0, 0.37)], 14, s(Mat::MetalBare, 0xD39A5E)); k.pipe(&[vec3(-0.62, 1.14, -1.1), vec3(-0.45, 1.2, -1.1), vec3(-0.4, 1.34, -1.1)], 0.05, 0.025, 6, s(Mat::MetalBare, 0xD39A5E)); for i in 0..8 { k.ball(vec3(0.1 + (i % 4) as f32 * 0.2, 1.07 + 0.1 * (i / 4) as f32, -1.12 + 0.06 * (i % 2) as f32), 0.085, 8, s(Mat::Flat, 0xD8A25C)) } for i in 0..6 { k.c(vec3(-1.2 + i as f32 * 0.45, 1.53, 1.05), 0.09, 0.08, 0.2, 9, 0.01, [CREAM, TEAL, AMBER][i % 3]) } }
        _ => { for i in 0..8 { let (x, y) = (-1.3 + i as f32 * 0.37, 1.75 + 0.25 * h2(i, 3)); k.rod(vec3(x, 1.5, 1.02), vec3(x, y + 0.2, 0.92), 0.01, 4, TIMBER); let c = [POPPY, LAVENDER, AMBER_C, CANVAS][i as usize % 4]; for j in 0..4 { let a = j as f32 * PI * 0.5 + i as f32 * 0.4; let u = vec3(a.cos(), a.sin(), 0.0) * 0.17; let v = vec3(-a.sin(), a.cos(), 0.0) * 0.1; let o = vec3(x, y + 0.2, 0.9); let m = grid(&[0.0, 1.0], &[0.0, 1.0], 60.0, |a, b| o + u * a + v * b * a + Vec3::Z * (-0.03 * b)); k.put(cloth(m), c) } } }
    }
    if k.hi() { for i in 0..14 { let (x, z) = (1.9 * j2(i, 21), -1.42 - 0.9 * h2(i, 22).powi(2)); let q = Quat::from_rotation_y(6.0 * h2(i, 23)); let m = grid(&[-0.07, 0.07], &[0.045, -0.045], 60.0, |a, b| q * vec3(a, 0.0, b) + vec3(x, 0.02 + 0.03 * h2(i, 24), z)); k.put(two_sided(m), [CANVAS, AMBER_C, LAVENDER, POPPY][i as usize % 4]) } }
    if k.hi() { k.board(vec3(0.0, 2.22, -d * 0.5 - 0.02), 2.1, 0.36, 0.04, INK, Some(CREAM)); k.text(vec3(0.0, 2.22, -d * 0.5 - 0.05), ["RINGS", "TEA AND BUNS", "WINDMILLS"][kind as usize], 0.17, 0.01, CREAM) }
}
fn booth_rings(k: &mut K) { booth(k, 0) }
/// Windbreak of stitched cloth, 5 m wide and 1.35 m high, one corner torn loose, with seven children's windmills on top. Front -Z looks into the wind. Takes the instance tint.
fn mills(k: &mut K) {
    for i in 0..5 { let x = -2.5 + i as f32 * 1.25; if k.lod < 2 || i % 2 == 0 { k.cone(vec3(x, -0.4, 0.0), vec3(x, 1.42, -0.05), 0.045, 0.035, 6, TIMBER) } } let n = [4usize, 2, 1][k.lod as usize];
    for i in 0..4 { let x0 = -2.5 + i as f32 * 1.25; let torn = i == 3; let m = grid(&lin(0.0, 1.0, n), &lin(0.0, 1.0, n), 70.0, |u, v| { let low = 0.08 + if torn { 0.75 * u * u } else { 0.0 }; vec3(x0 + 1.25 * u * if torn { 1.0 - 0.12 * (1.0 - v) } else { 1.0 }, lerp(low, 1.35, v), (u * PI).sin() * 0.16 * (0.4 + (v * PI).sin()) + if torn { 0.5 * u * (1.0 - v) } else { 0.0 }) }); k.put(blown(cloth(m), |_| if torn { 0.6 } else { 0.15 }), if i % 2 == 0 { CANVAS.tint() } else { CANVAS }) }
    k.sb(vec3(0.0, 0.7, 0.05), vec3(5.0, 1.35, 0.12)); if k.lod == 2 { return }
    for i in 0..7 { let x = -2.3 + i as f32 * 0.77; let y = 1.62 + 0.3 * h2(i, 3); k.rod(vec3(x, 1.0, 0.03), vec3(x, y, 0.0), 0.012, 4, TIMBER); let c = [POPPY, LAVENDER, AMBER_C, CANVAS][i as usize % 4]; for j in 0..4 { let a = j as f32 * PI * 0.5 + i as f32 * 0.5; let (u, v) = (vec3(a.cos(), a.sin(), 0.0) * 0.21, vec3(-a.sin(), a.cos(), 0.0) * 0.13); let o = vec3(x, y, -0.06); let m = grid(&[0.0, 1.0], &[0.0, 1.0], 60.0, |a, b| o + u * a + v * b * a + Vec3::Z * (-0.04 * b)); k.put(two_sided(m), c) } }
}
/// Ten metres of pennants between two poles, 4.4 m up: walk under it.
fn pennants(k: &mut K) {
    k.mir(|k| { k.cone(vec3(5.0, -0.4, 0.0), vec3(5.0, 4.6, 0.0), 0.075, 0.05, 7, WHITE_W); k.ball(vec3(5.0, 4.66, 0.0), 0.08, 7, AMBER); if k.lod < 2 { k.bands(vec3(5.0, 0.9, 0.0), vec3(5.0, 1.9, 0.0), 0.085, 7) } k.sc(vec3(5.0, -0.3, 0.0), 0.09, 4.9) }); let y = |x: f32| 4.5 - 0.7 * (1.0 - (x / 5.0).powi(2)); let n = 12; let l: Vec<Vec3> = (0..=6).map(|i| { let x = -5.0 + i as f32 * 10.0 / 6.0; vec3(x, y(x), 0.0) }).collect(); k.tube(&l, &[0.012], 3, CREAM); if k.lod == 2 { return }
    for i in 0..n { let x = -5.0 + (i as f32 + 0.5) * 10.0 / n as f32; let m = grid(&[-0.26, 0.26], &[0.0, 1.0], 60.0, |u, v| vec3(x + u * (1.0 - 0.75 * v), y(x + u * (1.0 - v)) - 0.5 * v, 0.1 * v)); k.put(blown(cloth(m), |q| if q.z > 0.05 { 0.9 } else { 0.0 }), [POPPY, LAVENDER, AMBER_C, CANVAS, INK_C][i % 5]) }
}
/// Showman's waggon, 5.4 x 2.3 m, hollow: door and steps at -Z, a window you can climb out of at +Z. Body takes the instance tint.
fn waggon(k: &mut K, broken: bool) {
    let (l, w, y0, h) = (5.4f32, 2.3f32, 0.75f32, 2.15f32); let body = s(Mat::WoodPainted, 0xF4F1EA).tint(); let trim = WHITE_W; let (x0, z0) = (l * 0.5, w * 0.5); k.b(vec3(0.0, y0 - 0.08, 0.0), vec3(l, 0.16, w), 0.02, TIMBER_D); k.sb(vec3(0.0, y0 - 0.08, 0.0), vec3(l, 0.16, w));
    let side = |k: &mut K, a: f32, b: f32, lo: f32, hi: f32, z: f32| { let c = vec3((a + b) * 0.5, y0 + (lo + hi) * 0.5, z); let q = vec3(b - a, hi - lo, 0.08); k.b(c, q, 0.0, body); k.sb(c, q); if k.lod < 2 && hi - lo > 1.0 { let n = ((b - a) / 0.5).round().max(1.0) as i32; for i in 0..=n { let x = lerp(a + 0.03, b - 0.03, i as f32 / n as f32); k.b(vec3(x, c.y, z + z.signum() * 0.05), vec3(0.045, hi - lo, 0.03), 0.0, trim) } } };
    side(k, -x0, 0.55, 0.0, h, -z0); side(k, 1.55, x0, 0.0, h, -z0); side(k, 0.55, 1.55, 2.0, h, -z0); side(k, -x0, -0.7, 0.0, h, z0); side(k, 0.7, x0, 0.0, h, z0); side(k, -0.7, 0.7, 0.0, 0.8, z0); side(k, -0.7, 0.7, 1.9, h, z0);
    k.mir(|k| { k.b(vec3(x0, y0 + h * 0.5, 0.0), vec3(0.08, h, w), 0.0, body); k.sb(vec3(x0, y0 + h * 0.5, 0.0), vec3(0.08, h, w)); if k.lod < 2 { for z in [-z0, z0] { k.b(vec3(x0 + 0.02, y0 + h * 0.5, z), vec3(0.1, h + 0.1, 0.1), 0.012, trim) } } });
    let n = [9usize, 5, 3][k.lod as usize]; let top = grid(&lin(-1.0, 1.0, n), &[l * 0.5 + 0.35, -l * 0.5 - 0.35], 60.0, |u, x| vec3(x, y0 + h + 0.55 * (1.0 - u * u), u * (z0 + 0.22))); k.put(cloth(top), s(Mat::WoodPainted, 0xE9DDC3)); k.sb(vec3(0.0, y0 + h + 0.22, 0.0), vec3(l + 0.4, 0.42, w * 0.8)); k.sb(vec3(0.0, y0 + h + 0.05, 0.0), vec3(l + 0.4, 0.12, w + 0.3));
    for x in [-1.75f32, 1.75] { for z in [-0.95f32, 0.95] { if broken && x < 0.0 && z < 0.0 { continue } k.at(t(x, 0.46, z) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.41, 0.045, 18, INK); if k.lod < 2 { for i in 0..5 { let a = i as f32 / 5.0 * PI; let d = vec3(a.cos(), 0.0, a.sin()) * 0.4; k.beam(-d, d, 0.05, 0.05, 0.0, AMBER) } } k.c(vec3(0.0, -0.07, 0.0), 0.09, 0.09, 0.14, 9, 0.01, CORAL) }) } k.b(vec3(x, 0.52, 0.0), vec3(0.12, 0.12, 1.8), 0.01, TIMBER_D) } k.sb(vec3(0.0, 0.35, 0.0), vec3(4.4, 0.7, 1.5));
    k.sramp(vec3(1.05, y0, -z0), vec3(1.05, 0.0, -z0 - 1.25), 1.0, 0.12); for i in 0..3 { let f = (i as f32 + 0.5) / 3.0; k.b(vec3(1.05, y0 * (1.0 - f) - 0.02, -z0 - 1.25 * f), vec3(0.95, 0.06, 0.4), 0.01, TIMBER) } if k.lod == 2 { return }
    // inside: a bunk, a stove, a shelf with cups; outside: a lamp, shutters, a chimney
    k.b(vec3(-1.95, y0 + 0.42, 0.0), vec3(1.2, 0.12, 2.0), 0.02, TIMBER); k.rb(vec3(-1.95, y0 + 0.54, 0.0), vec3(1.15, 0.16, 1.95), 0.05, 2, LAVENDER); k.sb(vec3(-1.95, y0 + 0.3, 0.0), vec3(1.2, 0.6, 2.0)); k.c(vec3(2.3, y0, 0.75), 0.24, 0.24, 0.7, 10, 0.02, DARK); k.rod(vec3(2.3, y0 + 0.7, 0.75), vec3(2.3, y0 + h + 0.95, 0.75), 0.06, 8, DARK); k.c(vec3(2.3, y0 + h + 0.9, 0.75), 0.1, 0.12, 0.1, 8, 0.01, DARK); k.b(vec3(2.5, y0 + 1.5, -0.2), vec3(0.25, 0.04, 1.1), 0.0, TIMBER);
    for x in [-0.86f32, 0.86] { k.b(vec3(x, y0 + 1.35, z0 + 0.08), vec3(0.3, 1.1, 0.04), 0.01, s(Mat::WoodPainted, 0x33447A)) } k.ball(vec3(0.35, y0 + 1.75, -z0 - 0.16), 0.09, 8, LAMP); k.rod(vec3(0.35, y0 + 1.9, -z0), vec3(0.35, y0 + 1.85, -z0 - 0.16), 0.015, 5, INK);
}

/// Turns a sheet so that it faces up.
pub(crate) fn outward_up(mut m: MeshData) -> MeshData { if m.verts.iter().map(|v| v.n().y).sum::<f32>() < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } for v in &mut m.verts { let n = -v.n(); v.set_n(n) } } m }
/// Turns a closed shell right side out.
pub(crate) fn outward(mut m: MeshData) -> MeshData { let v: f32 = m.idx.chunks(3).map(|t| { let p = |i: u32| m.verts[i as usize].p(); p(t[0]).dot(p(t[1]).cross(p(t[2]))) }).sum(); if v < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } for v in &mut m.verts { let n = -v.n(); v.set_n(n) } } m }
/// Loft through elliptic sections (z, y, half width, half height).
fn loft(sec: &[(f32, f32, f32, f32)], n: usize, hard: f32) -> MeshData { let id: Vec<f32> = (0..sec.len()).map(|i| i as f32).collect(); grid(&lin(0.0, TAU, n), &id, hard, |a, i| { let q = sec[i as usize]; let sq = |v: f32| v.signum() * v.abs().powf(0.8); vec3(sq(a.cos()) * q.2, q.1 + sq(a.sin()) * q.3, q.0) }) }
/// The field's own type of mail plane: tubby body, one wing above it, two fins. Nose -Z, wheels on the ground at y = 0. What is missing has fallen off.
struct Plane { body: Option<S>, wings: [Option<S>; 2], tail: Option<S>, prop: bool, wheels: bool }
fn plane(k: &mut K, p: &Plane) {
    let n = [16usize, 9, 6][k.lod as usize]; let by = 1.55f32; k.at(t(0.0, by, 0.0), |k| {
    if let Some(c) = p.body { let sec: &[(f32, f32, f32, f32)] = if k.lod == 2 { &[(-3.0, 0.0, 0.62, 0.62), (-0.6, 0.1, 0.8, 0.95), (4.2, 0.25, 0.14, 0.2)] } else { &[(-3.0, 0.0, 0.6, 0.6), (-2.2, 0.02, 0.76, 0.8), (-1.0, 0.1, 0.82, 0.98), (0.4, 0.12, 0.8, 0.96), (2.0, 0.16, 0.5, 0.62), (4.2, 0.25, 0.14, 0.2)] }; k.put(outward(loft(sec, n, 50.0)), c);
        k.at(t(0.0, 0.0, -3.0) * rx(-PI * 0.5), |k| k.lathe(Vec3::ZERO, &[(0.62, 0.0), (0.58, 0.14), (0.3, 0.2), (0.0, 0.2)], 14, INK)); if k.lod < 2 { k.b(vec3(0.0, 0.80, -1.35), vec3(1.12, 0.46, 1.0), 0.14, GLASS_D); k.b(vec3(0.0, 1.14, -0.35), vec3(0.62, 0.34, 1.35), 0.05, CREAM); k.mir(|k| { for z in [0.0f32, 0.75] { k.b(vec3(0.775, 0.42, z), vec3(0.06, 0.34, 0.42), 0.02, GLASS_D) } k.b(vec3(0.78, 0.0, 0.36), vec3(0.05, 0.12, 2.4), 0.0, INK) }) } k.sb(vec3(0.0, 0.05, -1.0), vec3(1.5, 1.7, 4.0)); k.sbr(vec3(0.0, 0.2, 2.6), vec3(0.8, 0.8, 3.2), Quat::from_rotation_x(-0.04)) }
    for (sd, w) in [(-1.0f32, p.wings[0]), (1.0, p.wings[1])] { if let Some(c) = w { let f = |u: f32, a: f32| { let ch = lerp(1.75, 1.25, u); let (x, zz) = (0.3 + u * 5.4, -1.15 + u * 0.18); let th = 0.13 * ch * a.sin().max(-0.35); vec3(sd * x, 1.28 + u * 0.32 + th, zz + ch * 0.5 * (1.0 - a.cos())) }; let nn = [10usize, 6, 4][k.lod as usize]; let m = grid(&lin(0.0, TAU, nn), &if k.lod == 0 { vec![0.0, 0.3, 0.72, 1.0] } else { vec![0.0, 1.0] }, 50.0, |a, u| f(u, a)); k.put(cloth(m), c); k.b(f(1.0, 0.0) + vec3(sd * 0.03, 0.02, 0.62), vec3(0.08, 0.2, 1.25), 0.02, INK);
        if k.lod < 2 { let q = f(0.5, 0.0); k.beam(vec3(sd * 0.72, -0.25, -0.5), q + vec3(0.0, -0.06, 0.35), 0.06, 0.1, 0.0, CREAM); k.beam(vec3(sd * 0.72, -0.25, 0.2), q + vec3(0.0, -0.06, 0.95), 0.06, 0.1, 0.0, CREAM); let (a, b) = (f(0.62, 1.4), f(0.78, 1.4)); k.b((a + b) * 0.5 + vec3(0.0, 0.05, 0.0), vec3(0.75, 0.02, 1.0), 0.0, CREAM) } k.sbr(vec3(sd * 3.0, 1.48, -0.3), vec3(5.5, 0.24, 1.6), Quat::from_rotation_z(sd * 0.06)) } }
    if let Some(c) = p.tail { k.b(vec3(0.0, 0.42, 3.95), vec3(3.0, 0.09, 0.95), 0.03, c); k.mir(|k| k.ex(&[vec2(-0.55, -0.35), vec2(0.5, -0.35), vec2(0.55, 0.55), vec2(0.2, 0.95), vec2(-0.2, 0.95)], 0.08, 0.02, t(1.5, 0.45, 4.0) * ry(PI * 0.5), c)); k.sb(vec3(0.0, 0.42, 3.95), vec3(3.0, 0.12, 0.95)); k.mir(|k| k.sb(vec3(1.5, 0.75, 4.0), vec3(0.12, 1.3, 1.1))) }
    if p.prop { k.at(t(0.0, 0.0, -3.24), |k| { k.at(rx(-PI * 0.5), |k| k.lathe(vec3(0.0, 0.0, 0.0), &[(0.16, 0.0), (0.13, 0.16), (0.0, 0.26)], 10, CORAL)); for a in [0.35f32, 0.35 + PI] { let q = Quat::from_rotation_z(a) * Quat::from_rotation_y(0.35); k.br(Quat::from_rotation_z(a) * vec3(0.62, 0.0, 0.0), vec3(1.15, 0.17, 0.035), 0.014, q, TIMBER) } }) }
    if p.wheels { k.mir(|k| { k.beam(vec3(0.5, -0.55, -1.5), vec3(0.95, -1.2, -1.6), 0.09, 0.12, 0.01, CREAM); k.at(t(0.98, -1.2, -1.6) * rz(PI * 0.5), |k| { k.c(vec3(0.0, -0.1, 0.0), 0.34, 0.34, 0.2, 14, 0.05, BLACK); k.c(vec3(0.0, -0.12, 0.0), 0.16, 0.16, 0.24, 10, 0.01, CORAL) }); k.sb(vec3(0.95, -1.15, -1.6), vec3(0.3, 0.75, 0.75)) }) } })
}
const P_CORAL: S = s(Mat::MetalPainted, 0xE8735A); const P_LAV: S = s(Mat::MetalPainted, 0xA596D6); const P_TEAL: S = s(Mat::MetalPainted, 0x5FA9A6); const P_AMB: S = s(Mat::MetalPainted, 0xE2B050); const P_CRM: S = s(Mat::MetalPainted, 0xE9DDC3);
/// Five into one: every part from another wreck.
fn plane_five(k: &mut K) { plane(k, &Plane { body: Some(P_CRM), wings: [Some(P_CORAL), Some(P_TEAL)], tail: Some(P_AMB), prop: true, wheels: true }) }
/// Carousel, standing part: plinth, drum with the organ, king post. Origin on the ground.
fn carousel_base(k: &mut K) {
    k.c(vec3(0.0, -0.1, 0.0), 6.5, 6.35, 0.28, 32, 0.03, s(Mat::WoodPainted, 0x33447A)); k.sc(vec3(0.0, -0.1, 0.0), 6.4, 0.28); let n = if k.lod == 2 { 8 } else { 16 }; k.lathe(vec3(0.0, 0.18, 0.0), &[(1.75, 0.0), (1.75, 0.3), (1.6, 0.36), (1.6, 2.9), (1.8, 3.0), (1.8, 3.3), (0.0, 3.3)], n, s(Mat::WoodPainted, 0xE9DDC3)); k.sc(vec3(0.0, 0.18, 0.0), 1.7, 3.3); k.rod(vec3(0.0, 3.3, 0.0), vec3(0.0, 6.9, 0.0), 0.16, 9, INK); if k.lod == 2 { return }
    k.around(8, |k, i| { if i % 2 == 0 { for j in 0..7 { let x = (j as f32 - 3.0) * 0.13; let h = 1.5 - 0.13 * (j as f32 - 3.0).abs(); k.c(vec3(x, 1.0, -1.66), 0.05, 0.05, h, 8, 0.006, s(Mat::MetalBare, 0xD8B06A)); } k.b(vec3(0.0, 0.95, -1.66), vec3(1.1, 0.14, 0.26), 0.02, CORAL) } else { k.board(vec3(0.0, 1.9, -1.62), 0.8, 1.5, 0.05, [P_LAV, P_CORAL, P_TEAL, P_AMB][(i / 2) as usize % 4], Some(CREAM)) } });
}
/// Carousel, turning part (60 degree steps look the same): floor, twelve mounts, canopy. Same origin as the base.
fn carousel_ring(k: &mut K) {
    let lo = k.lod == 2; let n = 12u32; let ann = grid(&lin(0.0, TAU, [36usize, 24, 12][k.lod as usize]), &[1.85, 6.1], 60.0, |a, r| vec3(a.cos() * r, 0.36, -a.sin() * r)); k.put(cloth(ann), s(Mat::WoodPlanks, 0xD0B48A)); let sk = grid(&lin(0.0, TAU, [36usize, 24, 12][k.lod as usize]), &[0.2, 0.38], 60.0, |a, y| vec3(a.cos() * 6.1, y, a.sin() * 6.1)); k.put(cloth(sk), P_CRM); k.sc(vec3(0.0, 0.18, 0.0), 6.1, 0.18);
    // canopy: twelve gores, scalloped edge
    for i in 0..n { let (a, b) = (i as f32 / 12.0 * TAU, (i + 1) as f32 / 12.0 * TAU); let c = [POPPY, CANVAS, LAVENDER, CANVAS, AMBER_C, CANVAS][i as usize % 6]; let rows: Vec<f32> = if lo { vec![0.0, 1.0] } else { vec![0.0, 0.5, 1.0, 1.01] }; let m = grid(&if k.hi() { vec![a, (a + b) * 0.5, b] } else { vec![a, b] }, &rows, 40.0, |g, q| { let mid = 1.0 - ((g - a) / (b - a) * 2.0 - 1.0).abs(); if q > 1.0 { vec3(g.cos() * 6.45, 3.75 - 0.42 * mid - 0.1, g.sin() * 6.45) } else { let r = 6.45 * q; vec3(g.cos() * r, 6.7 - 2.55 * q.powf(0.75) - 0.4 * q * q * q + 0.0, g.sin() * r) } }); k.put(cloth(m), c) }
    k.ball(vec3(0.0, 6.95, 0.0), 0.3, 12, AMBER); k.sc(vec3(0.0, 3.85, 0.0), 6.2, 0.4); k.sc(vec3(0.0, 4.2, 0.0), 3.4, 1.2);
    k.around(n, |k, i| { let r = if i % 2 == 0 { 5.2f32 } else { 3.7 }; let y = 1.35 + 0.22 * (i as f32 * PI / 3.0).sin().abs(); k.rod(vec3(0.0, 0.36, -r), vec3(0.0, 4.2, -r), 0.04, 6, s(Mat::MetalBare, 0xD8B06A)); k.at(t(0.0, y, -r) * ry(PI * 0.5), |k| { let c = [P_CORAL, P_LAV, P_TEAL][(i / 2) as usize % 3];
        if i % 2 == 0 { // a little boat, bow -Z
            let sec: &[(f32, f32, f32, f32)] = &[(-0.95, 0.16, 0.03, 0.14), (-0.5, 0.0, 0.26, 0.26), (0.3, 0.0, 0.3, 0.27), (0.8, 0.06, 0.2, 0.2)]; k.put(outward(loft(sec, if k.hi() { 10 } else { 5 }, 45.0)), c); if !lo { k.b(vec3(0.0, 0.26, 0.05), vec3(0.42, 0.06, 0.9), 0.01, TIMBER); k.b(vec3(0.0, 0.42, 0.55), vec3(0.4, 0.3, 0.06), 0.02, CREAM) } }
        else { let sec: &[(f32, f32, f32, f32)] = &[(-0.7, 0.0, 0.17, 0.17), (-0.1, 0.03, 0.23, 0.24), (0.85, 0.08, 0.05, 0.07)]; k.put(outward(loft(sec, if k.hi() { 10 } else { 5 }, 45.0)), c); if !lo { k.b(vec3(0.0, 0.16, -0.2), vec3(1.5, 0.05, 0.36), 0.015, CREAM); k.b(vec3(0.0, 0.12, 0.78), vec3(0.55, 0.04, 0.2), 0.01, CREAM); k.br(vec3(0.0, 0.0, -0.74), vec3(0.6, 0.07, 0.03), 0.01, Quat::from_rotation_z(0.5), TIMBER); k.b(vec3(0.0, 0.26, 0.78), vec3(0.04, 0.3, 0.2), 0.01, CREAM) } } k.sb(vec3(0.0, 0.0, 0.0), vec3(0.5, 0.55, 1.7)) }) });
}
/// Two planks and a rope over the Drain, 8.4 m along X.
fn plank_bridge(k: &mut K) {
    let n = if k.lod == 2 { 1 } else { 18 }; for z in [-0.55f32, 0.55] { k.b(vec3(0.0, 0.02, z), vec3(8.4, 0.2, 0.16), 0.015, TIMBER_D) } for i in 0..n { let w = 8.4 / n as f32; let x = -4.2 + (i as f32 + 0.5) * w; k.br(vec3(x, 0.15, 0.03 * j2(i, 2)), vec3(w - 0.03, 0.06, 1.55), 0.01, Quat::from_rotation_y(0.02 * j2(i, 5)), if h2(i, 8) > 0.6 { TIMBER_G } else { TIMBER }) } k.sb(vec3(0.0, 0.04, 0.0), vec3(8.4, 0.28, 1.55)); k.mir(|k| k.sramp(vec3(4.15, 0.18, 0.0), vec3(5.0, -0.1, 0.0), 1.5, 0.1));
    if k.lod < 2 { for x in [-3.9f32, 0.0, 3.9] { k.cone(vec3(x, -0.5, 0.74), vec3(x, 1.0, 0.78), 0.06, 0.05, 7, TIMBER_D) } let l: Vec<Vec3> = (0..=8).map(|i| { let x = -3.9 + i as f32 * 0.975; vec3(x, 0.92 - 0.12 * (x * PI / 3.9).sin().abs(), 0.77) }).collect(); k.tube(&l, &[0.022], 5, s(Mat::Fabric, 0xC9B083)) }
}
/// The kite-maker's store: a turfed dugout, 6 x 5 m inside, door at -Z, a way out through the back.
fn kite_store(k: &mut K) {
    let (w, d, h) = (6.6f32, 5.4f32, 2.5f32); let st = CHALK; let wall = |k: &mut K, c: Vec3, q: Vec3| { k.b(c, q, 0.03, st); k.sb(c, q) }; k.b(vec3(0.0, -0.1, 0.0), vec3(w, 0.24, d), 0.0, s(Mat::WoodPlanks, 0xB79A70)); k.sb(vec3(0.0, -0.1, 0.0), vec3(w, 0.24, d)); wall(k, vec3(-2.05, h * 0.5, -d * 0.5), vec3(2.5, h, 0.4)); wall(k, vec3(2.05, h * 0.5, -d * 0.5), vec3(2.5, h, 0.4)); wall(k, vec3(0.0, h - 0.15, -d * 0.5), vec3(1.6, 0.3, 0.4)); wall(k, vec3(-2.6, h * 0.5, d * 0.5), vec3(1.4, h, 0.4)); wall(k, vec3(1.2, h * 0.5, d * 0.5), vec3(4.2, h, 0.4)); wall(k, vec3(-1.4, h - 0.15, d * 0.5), vec3(1.0, 0.3, 0.4)); k.mir(|k| { let c = vec3(w * 0.5, h * 0.5, 0.0); let q = vec3(0.4, h, d); k.b(c, q, 0.03, st); k.sb(c, q) });
    // roof: beams, then turf with a soft edge
    if k.lod < 2 { for i in 0..5 { let z = -2.2 + i as f32 * 1.1; k.b(vec3(0.0, h - 0.08, z), vec3(w - 0.4, 0.18, 0.18), 0.01, TIMBER_D) } } k.sb(vec3(0.0, h + 0.2, 0.0), vec3(w + 0.8, 0.5, d + 0.8)); let n = [8usize, 4, 2][k.lod as usize]; let roof = grid(&lin(-1.0, 1.0, n), &lin(1.0, -1.0, n), 60.0, |u, v| { let e = 1.0 - (u.abs().max(v.abs())).powi(6); vec3(u * (w * 0.5 + 0.55), h + 0.02 + 0.42 * e + 0.05 * (u * 5.0).sin() * (v * 4.0).cos() * e, v * (d * 0.5 + 0.55)) }); k.put(roof, TURF); k.b(vec3(0.0, h + 0.02, 0.0), vec3(w + 0.95, 0.12, d + 0.95), 0.03, s(Mat::Dirt, 0x8A6B48)); if k.lod == 2 { return }
    // turf banked up against both sides: from the ridge it is a hump, from the front a door in a hill
    k.mir(|k| { let (x0, x1, zz) = (w * 0.5 + 0.1, w * 0.5 + 3.4, d * 0.5 + 0.35); let m = grid(&lin(0.0, 1.0, if k.hi() { 4 } else { 2 }), &lin(zz, -zz, if k.hi() { 5 } else { 2 }), 60.0, |u, z| vec3(lerp(x0, x1, u), lerp(h + 0.2, -0.7, u.powf(1.25)), z)); k.put(outward_up(m), TURF); for e in [-zz, zz] { let m = grid(&lin(0.0, 1.0, 3), &[0.0, 1.0], 60.0, |u, q| vec3(lerp(x0, x1, u), lerp(-0.7, lerp(h + 0.2, -0.7, u.powf(1.25)), q), e)); k.put(two_sided(m), TURF.k(1.12)) } k.sramp(vec3(x0, h + 0.1, 0.0), vec3(x1, -0.7, 0.0), d + 0.6, 0.3) });
    // the seventh string: a reel 26 m up the ridge like the other six, but its line is a wire and runs dead straight into this roof
    k.at(t(0.0, 3.05, 26.0), |k| { k.beam(vec3(0.0, -0.6, 0.05), vec3(0.0, 0.85, 0.0), 0.12, 0.12, 0.01, TIMBER_D); k.at(t(0.0, 0.62, 0.0) * rz(PI * 0.5), |k| k.c(vec3(0.0, -0.18, 0.0), 0.15, 0.15, 0.36, 10, 0.02, STEEL)); k.rod(vec3(0.0, 0.66, -0.1), vec3(0.0, -0.25, -23.4), 0.011, 4, GALV) });
    // workbench, half-made kites on the wall, reels of line
    k.b(vec3(2.4, 0.85, 0.3), vec3(1.0, 0.08, 3.2), 0.01, TIMBER); for z in [-1.1f32, 1.7] { k.b(vec3(2.4, 0.42, z), vec3(0.9, 0.84, 0.1), 0.01, TIMBER_G) } k.sb(vec3(2.4, 0.45, 0.3), vec3(1.0, 0.9, 3.2)); for i in 0..4 { let z = -1.7 + i as f32 * 1.15; let c = [POPPY, LAVENDER, AMBER_C, CANVAS][i]; let m = grid(&[-1.0, 1.0], &[0.0, 0.3, 1.0], 60.0, |u, v| vec3(-w * 0.5 + 0.26, 0.9 + 1.0 * v, z + u * lerp(0.22, 0.48, v))); k.put(cloth(m), c) } for i in 0..5 { k.at(t(2.35, 0.99, -0.9 + i as f32 * 0.5) * rx(PI * 0.5), |k| k.c(vec3(0.0, -0.09, 0.0), 0.1, 0.1, 0.18, 9, 0.01, [AMBER, CORAL, CREAM][i % 3])) }
}
/// Tethered instrument balloon, streaming to -Z. Origin = winch. Nothing hangs under it but a small box of instruments.
fn balloon(k: &mut K) {
    let c = vec3(0.0, 44.0, -20.0); let n = [18usize, 12, 8][k.lod as usize]; let prof = [(0.0f32, -5.4f32), (0.9, -4.9), (2.9, -2.9), (4.2, 0.0), (3.7, 2.4), (2.1, 4.0), (0.0, 4.6)]; for i in 0..n { let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU); let p = match i * 6 / n { 0 | 3 => LAVENDER, 1 | 4 => CANVAS, _ => AMBER_C }; let id: Vec<f32> = (0..7).map(|i| i as f32).collect(); let m = grid(&[b, a], &id, 70.0, |g, q| { let r = prof[q as usize]; c + vec3(g.cos() * r.0, r.1, g.sin() * r.0) }); k.put(m, p) }
    k.b(c - Vec3::Y * 7.4, vec3(0.7, 0.6, 0.7), 0.05, P_CRM); if k.lod < 2 { for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { k.rod(c + vec3(x * 0.3, -7.1, z * 0.3), c + vec3(x * 1.6, -4.0, z * 1.6), 0.02, 3, CREAM) } } let l: Vec<Vec3> = (0..=8).map(|i| { let f = i as f32 / 8.0; vec3(0.0, 1.0, 0.0).lerp(c - Vec3::Y * 7.7, f) - Vec3::Y * (f * (1.0 - f) * 7.0) }).collect(); k.tube(&l, &[0.022], 3, INK);
    k.at(t(0.0, 0.62, 0.0) * rz(PI * 0.5), |k| { k.c(vec3(0.0, -0.6, 0.0), 0.36, 0.36, 1.2, 14, 0.02, s(Mat::Fabric, 0xB9A07A)); for y in [-0.72f32, 0.6] { k.c(vec3(0.0, y, 0.0), 0.55, 0.55, 0.12, 16, 0.02, CORAL) } }); k.mir(|k| k.b(vec3(0.85, 0.35, 0.0), vec3(0.16, 0.9, 0.7), 0.02, INK)); k.b(vec3(0.0, -0.05, 0.0), vec3(2.4, 0.2, 1.8), 0.03, CONC); k.sb(vec3(0.0, 0.5, 0.0), vec3(1.9, 1.2, 1.1)); k.sb(c, vec3(6.0, 7.0, 6.0));
}
/// The wind-watcher's lookout on the west crest: small and tall. Store below (door +Z, window -X), two flights outside, a gallery all round, a room of windows with flap shutters, a great vane and cups on the roof, wind signals on a mast beside it.
/// Local +Z looks into the wind and at the sea, so place it with the downwind yaw. Gallery at 6.4 m.
fn lookout(k: &mut K) {
    let (w, f) = (2.2f32, 6.4f32); let boards = WHITE_W; let ink = s(Mat::WoodPainted, 0x33447A); let lav = s(Mat::WoodPainted, 0x9C8AD2); let lo = k.lod == 2;
    let seg = |k: &mut K, a: f32, b: f32, y0: f32, y1: f32, p: S| { let (c, q) = (vec3((a + b) * 0.5, (y0 + y1) * 0.5, -w), vec3(b - a, y1 - y0, 0.26)); k.b(c, q, 0.0, p); k.sb(c, q) };
    for j in 0..4 { k.at(ry(j as f32 * PI * 0.5), |k| { let e = w + 0.13;
        match j { 1 => { seg(k, -e, -0.55, -0.8, 3.2, CHALK); seg(k, 0.55, e, -0.8, 3.2, CHALK); seg(k, -0.55, 0.55, -0.8, 1.0, CHALK); seg(k, -0.55, 0.55, 2.2, 3.2, CHALK) } 2 => { seg(k, -e, -0.6, -0.8, 3.2, CHALK); seg(k, 0.6, e, -0.8, 3.2, CHALK); seg(k, -0.6, 0.6, 2.25, 3.2, CHALK) } _ => seg(k, -e, e, -0.8, 3.2, CHALK) }
        // boarded shaft with one lavender band, battens, struts under the gallery
        if !lo { for i in 0..6 { let x = -2.1 + i as f32 * 0.84; k.b(vec3(x, 4.75, -w - 0.12), vec3(0.07, 3.05, 0.05), 0.0, ink) } for x in [-1.9f32, 1.9] { k.beam(vec3(x, 4.7, -w - 0.1), vec3(x, f - 0.14, -3.45), 0.12, 0.14, 0.0, TIMBER_D) } }
        // room of windows, a door gap towards the stairs' head and one towards the sea
        k.b(vec3(-w, 7.65, -w), vec3(0.24, 2.5, 0.24), 0.0, ink); seg(k, -e, e, 8.55, 8.92, ink);
        for sx in [-1.0f32, 1.0] { let (a, b) = if sx < 0.0 { (-w, -0.65) } else { (0.65, w) }; seg(k, a, b, f, 7.25, boards); k.b(vec3((a + b) * 0.5, 7.9, -w), vec3(b - a, 1.3, 0.05), 0.0, GLASS); k.sb(vec3((a + b) * 0.5, 7.9, -w), vec3(b - a, 1.3, 0.1)); if !lo { k.b(vec3(sx * 0.65, 7.5, -w), vec3(0.12, 2.2, 0.2), 0.0, ink); k.b(vec3((a + b) * 0.5, 7.9, -w), vec3(0.06, 1.3, 0.1), 0.0, ink) } }
        if j == 0 || j == 3 { seg(k, -0.65, 0.65, f, 7.25, boards) }
        k.br(vec3(0.0, 8.86, -w - 0.62), vec3(1.25, 0.05, 1.2), 0.0, Quat::from_rotation_x(-0.32), P_CORAL);
        let m = grid(&[-1.0, 0.0, 1.0], &[0.0, 1.0], 40.0, |u, v| vec3(u * 3.0 * (1.0 - v), 8.95 + 2.0 * v, -3.0 * (1.0 - v))); k.put(cloth(m), P_LAV); k.beam(vec3(-3.0, 8.97, -3.0), vec3(0.0, 11.0, 0.0), 0.14, 0.1, 0.0, CREAM) }) }
    k.b(vec3(0.0, 4.75, 0.0), vec3(w * 2.0 + 0.2, 3.1, w * 2.0 + 0.2), 0.0, boards); k.sb(vec3(0.0, 4.75, 0.0), vec3(w * 2.0 + 0.2, 3.1, w * 2.0 + 0.2)); k.b(vec3(0.0, 5.05, 0.0), vec3(w * 2.0 + 0.27, 0.8, w * 2.0 + 0.27), 0.0, lav); k.b(vec3(0.0, -0.05, 0.0), vec3(4.3, 0.16, 4.3), 0.0, TIMBER); k.sb(vec3(0.0, -0.05, 0.0), vec3(4.3, 0.16, 4.3)); k.sb(vec3(0.0, 9.4, 0.0), vec3(4.6, 0.8, 4.6)); k.sb(vec3(0.0, 10.2, 0.0), vec3(2.2, 0.9, 2.2));
    // gallery floor
    for (x0, x1, z0, z1) in [(-2.35f32, 2.35f32, -2.35f32, 2.35f32), (-3.6, 3.6, 2.35, 3.6), (-3.6, -2.35, -3.6, 2.35), (2.35, 3.6, -2.35, 2.35)] { let (c, q) = (vec3((x0 + x1) * 0.5, f - 0.08, (z0 + z1) * 0.5), vec3(x1 - x0, 0.16, z1 - z0)); k.b(c, q, 0.0, TIMBER); k.sb(c, q) }
    let rail = |k: &mut K, a: Vec3, b: Vec3| { let d = b - a; let n = (d.length() / 1.3).ceil().max(1.0) as i32; if !lo { for i in 0..=n { let q = a.lerp(b, i as f32 / n as f32); k.b(q + Vec3::Y * 0.5, vec3(0.08, 1.0, 0.08), 0.0, boards) } k.beam(a + Vec3::Y * 0.5, b + Vec3::Y * 0.5, 0.05, 0.08, 0.0, boards) } k.beam(a + Vec3::Y * 1.02, b + Vec3::Y * 1.02, 0.1, 0.07, 0.0, ink); if d.y.abs() < 0.01 { k.sb((a + b) * 0.5 + Vec3::Y * 0.52, vec3(d.x.abs().max(0.1), 1.04, d.z.abs().max(0.1))) } };
    for (a, b) in [((-3.55f32, 3.55f32), (3.55f32, 3.55f32)), ((-3.55, -3.55), (-3.55, 3.55)), ((3.55, -2.35), (3.55, 3.55)), ((-3.55, -3.55), (-2.45, -3.55)), ((2.4, -2.35), (3.55, -2.35))] { rail(k, vec3(a.0, f, a.1), vec3(b.0, f, b.1)) }
    // two flights with a landing on the corner; the lower one runs under the gallery's side, 3.1 m of headroom at the landing
    for (a, b) in [(vec3(4.25, -0.1, 3.05), vec3(4.25, 3.2, -2.3)), (vec3(3.6, 3.2, -2.95), vec3(-2.35, f, -2.95))] {
        k.sramp(a, b, 1.15, 0.14); let d = b - a; let flat = vec3(d.x, 0.0, d.z).normalize(); let side = vec3(-flat.z, 0.0, flat.x) * 0.56; for sd in [-1.0f32, 1.0] { k.beam(a + side * sd - Vec3::Y * 0.08, b + side * sd - Vec3::Y * 0.08, 0.07, 0.24, 0.0, TIMBER_D) }
        if !lo { for i in 0..13 { let q = a + d * ((i as f32 + 0.5) / 13.0); let sz = vec3(1.1 * flat.z.abs() + 0.34 * flat.x.abs(), 0.05, 1.1 * flat.x.abs() + 0.34 * flat.z.abs()); k.b(q, sz, 0.0, TIMBER) } }
        let o = if d.x.abs() > d.z.abs() { vec3(0.0, 0.0, -0.56) } else { vec3(0.56, 0.0, 0.0) }; rail(k, a + o, b + o) }
    k.b(vec3(4.2, 3.12, -2.95), vec3(1.3, 0.16, 1.3), 0.0, TIMBER); k.sb(vec3(4.2, 3.12, -2.95), vec3(1.3, 0.16, 1.3)); for (x, y, z) in [(4.75f32, 3.1f32, -3.5f32), (3.5, f, 3.5), (-3.5, f, -3.5), (-3.5, f, 3.5)] { k.b(vec3(x, (y - 0.8) * 0.5, z), vec3(0.16, y + 0.8, 0.16), 0.0, boards); k.sb(vec3(x, (y - 0.8) * 0.5, z), vec3(0.16, y + 0.8, 0.16)) }
    // the great vane, 4.6 m long, points into the wind; cups above it
    k.rod(vec3(0.0, 10.8, 0.0), vec3(0.0, 14.0, 0.0), 0.07, 7, INK); k.beam(vec3(0.0, 12.5, -2.3), vec3(0.0, 12.5, 2.2), 0.09, 0.12, 0.0, CREAM); k.ex(&[vec2(-0.5, -0.42), vec2(0.62, 0.0), vec2(-0.5, 0.42)], 0.07, 0.0, t(0.0, 12.5, 2.4) * ry(-PI * 0.5), P_CORAL); for (i, c) in [P_CORAL, P_CRM, INK].into_iter().enumerate() { k.b(vec3(0.0, 12.55, -1.45 - i as f32 * 0.42), vec3(0.06, 0.9 + 0.2 * i as f32, 0.42), 0.0, c) }
    for i in 0..3 { let a = i as f32 * TAU / 3.0 + 0.4; let q = vec3(a.cos() * 0.85, 13.9, a.sin() * 0.85); k.rod(vec3(0.0, 13.9, 0.0), q, 0.03, 4, INK); k.ball(q, 0.24, 9, P_AMB) }
    // wind signals: cone, ball, drum on a yard. Which one hangs highest says how hard it will blow
    let m = vec3(-7.0, 0.0, 1.2); k.cone(m - Vec3::Y * 0.6, m + Vec3::Y * 10.2, 0.13, 0.08, 9, boards); k.sc(m - Vec3::Y * 0.5, 0.16, 10.6); k.rod(m + vec3(-2.0, 8.6, 0.0), m + vec3(2.0, 8.6, 0.0), 0.05, 6, boards); k.ball(m + Vec3::Y * 10.3, 0.16, 8, AMBER);
    if !lo { for x in [-1.8f32, -0.7, 1.7] { k.rod(m + vec3(x, 8.6, 0.0), m + vec3(x * 0.4, 0.9, 0.0), 0.012, 3, CREAM) } } k.cone(m + vec3(-1.7, 7.0, 0.0), m + vec3(-1.7, 8.1, 0.0), 0.42, 0.04, 12, P_CORAL); k.ball(m + vec3(-0.65, 5.9, 0.0), 0.36, 10, INK); k.c(m + vec3(1.6, 6.6, 0.0), 0.34, 0.34, 0.8, 12, 0.02, P_AMB);
}
/// The waggon that did not make it: one wheel off, sunk on that corner, the wheel in the grass beside it.
fn caravan_broken(k: &mut K) {
    k.at(t(0.0, -0.12, 0.0) * rz(0.075) * rx(-0.09), |k| waggon(k, true));
    k.at(t(-3.1, 0.07, -2.0) * rz(0.05), |k| { k.c(vec3(0.0, -0.07, 0.0), 0.09, 0.09, 0.14, 9, 0.01, CORAL); k.ring(Vec3::ZERO, 0.41, 0.045, 18, INK); if k.lod < 2 { for i in 0..5 { let a = i as f32 / 5.0 * PI; let d = vec3(a.cos(), 0.0, a.sin()) * 0.4; k.beam(-d, d, 0.05, 0.05, 0.0, AMBER) } } });
    k.b(vec3(-1.75, 0.12, -0.7), vec3(0.5, 0.3, 0.4), 0.02, TIMBER_G)
}
fn caravan(k: &mut K) { waggon(k, false) }

pub const PROPS: &[Prop] = &[
    px("lee_a", lee_a, 1.6, 0.9, true, false), px("lee_b", lee_b, 1.6, 0.9, true, false), px("lee_end", lee_end, 1.4, 0.8, true, false), px("lee_end_b", lee_end_b, 1.4, 0.8, true, false),
    px("chalk_line", chalk_line, 2.0, 2.0, false, false), px("loose_flowers", loose_flowers, 0.7, 0.7, false, false), px("deck_chair", deck_chair, 0.6, 0.5, true, false), px("windsock", windsock, 3.6, 1.4, true, false), px("kite", kite, 9.0, 2.0, true, false),
    px("windflower_frame", windflower_frame, 14.0, 3.0, true, true), px("windflower_rotor", windflower_rotor, 15.0, 4.0, false, true), px("windflower_gondola", windflower_gondola, 1.6, 1.0, false, true),
    px("canvas_bay", canvas_bay, 7.5, 2.5, false, true), px("cloth_sheet", cloth_sheet, 2.2, 1.2, true, false), px("booth_rings", booth_rings, 2.4, 1.2, true, false),
    px("mills", mills, 2.6, 1.0, true, false), px("pennants", pennants, 5.0, 1.5, false, false), px("caravan", caravan, 3.0, 1.4, true, false), px("caravan_broken", caravan_broken, 3.4, 1.4, true, false), px("lookout", lookout, 8.0, 2.4, true, true), px("carousel_base", carousel_base, 6.4, 2.0, true, false), px("carousel_ring", carousel_ring, 6.4, 2.5, false, true),
    px("plane_five", plane_five, 5.5, 2.0, true, false), 
    px("plank_bridge", plank_bridge, 4.2, 1.5, true, false), px("kite_store", kite_store, 6.0, 1.6, true, false), px("balloon", balloon, 9.0, 3.0, true, true),
];
