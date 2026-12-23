//! Consumables, ammo and resource pickups, build plan, grenade, rocket, backpacks.
//! Shared motifs from the art bible: one clipped corner on made things, unequal 3:1:1 ranging bands, the four-stake mark.
//! Held items keep the right palm at the origin; pickups stand on y = 0; packs grow from the upper back towards +Z.
use crate::style::*;
use crate::tk::*;
use crate::{Built, Entry};
use pal_core::math::{lerp, Rng};
use pal_core::mesh::{mix_rgb, tube};
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub fn list() -> Vec<Entry> { vec![
    ("gear/grenade", grenade), ("gear/bandage", bandage), ("gear/medkit", medkit), ("gear/shield_small", shield_small), ("gear/shield_big", shield_big), ("gear/build_plan", build_plan),
    ("gear/ammo_light", ammo_light), ("gear/ammo_medium", ammo_medium), ("gear/ammo_heavy", ammo_heavy), ("gear/ammo_shells", ammo_shells), ("gear/ammo_rockets", ammo_rockets),
    ("gear/res_wood", res_wood), ("gear/res_brick", res_brick), ("gear/res_metal", res_metal), ("gear/rocket", rocket),
    ("gear/backpack_a", backpack_a), ("gear/backpack_b", backpack_b), ("gear/backpack_c", backpack_c),
] }

// ---------- local paint (candidates for style.rs) ----------
const ENAMEL: Pt = pt(Mat::MetalPainted, 0xF1E7D0, 0.35);
const CORAL_M: Pt = pt(Mat::MetalPainted, 0xEE6345, 0.34);
const CORAL_DK: Pt = pt(Mat::MetalPainted, 0xA83F2E, 0.2);
const INK: Pt = pt(Mat::GunPolymer, 0x2A3757, 0.26);
const PLUM: Pt = pt(Mat::GunPolymer, 0x68405A, 0.30);
const ZINC: Pt = pt(Mat::MetalPainted, 0xA3B1B7, 0.42);
const GAUZE: Pt = pt(Mat::Fabric, 0xF3EBD8, 0.3);
const GAUZE_DK: Pt = pt(Mat::Fabric, 0xD5C8AC, 0.2);
const TIDE: Pt = pt(Mat::Fabric, 0x2F9396, 0.24);
const TIDE_DK: Pt = pt(Mat::Fabric, 0x1F6A73, 0.2);
const CANVAS: Pt = pt(Mat::Fabric, 0xD9BE8E, 0.3);
const CREAM_F: Pt = pt(Mat::Fabric, 0xF0E4CB, 0.3);
const CORAL_F: Pt = pt(Mat::Fabric, 0xEA6446, 0.25);
const INK_F: Pt = pt(Mat::Fabric, 0x2A3757, 0.2);
const WEB: Pt = pt(Mat::Fabric, 0x333C4A, 0.2);
const ROPE: Pt = pt(Mat::Knit, 0xE8D3A4, 0.2);
const PAPER: Pt = pt(Mat::Flat, 0xEFE6D0, 0.0);
const BLUEPRINT: Pt = pt(Mat::Flat, 0x2C62B0, 0.0);
const CHALKLINE: Pt = pt(Mat::Flat, 0xF7F0E1, 0.0);
const TIMBER: Pt = pt(Mat::WoodPainted, 0xC79557, 0.3);
const COPPER: Pt = pt(Mat::MetalPainted, 0xB9632F, 0.3);
/// Charge glow: pale and hot when `k` = 0, deep and dim at 1.
fn cell(k: f32) -> Pt { let c = mix_rgb([0x7F, 0xF0, 0xFA], [0x12, 0x8F, 0xC4], k); pt(Mat::Emissive, (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32, 0.0).glow(lerp(48.0, 22.0, k) as u8) }

// ---------- local shapes ----------
fn bx(w: f32, h: f32, d: f32, b: f32, x: f32, y: f32, z: f32) -> MeshData { block(w, h, d, b).at(vec3(x, y, z)) }
/// Rounded rectangle losing its (+x, +y) corner: the house signature.
fn clip1(cx: f32, cy: f32, w: f32, h: f32, r: f32, c: f32) -> Vec<Vec2> { let (a, b) = (w * 0.5, h * 0.5); rnd(&[(cx - a, cy - b, r), (cx + a, cy - b, r), (cx + a, cy + b - c, r * 0.5), (cx + a - c, cy + b, r * 0.5), (cx - a, cy + b, r)], 2) }
/// Flat webbing swept along a path; `side` is the width direction.
pub(crate) fn ribbon(p: &[Vec3], side: Vec3, w: f32, t: f32) -> MeshData {
    let n = p.len(); let r: Vec<Vec<Vec3>> = (0..n).map(|i| { let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y); let s = (side - d * side.dot(d)).normalize_or(Vec3::X) * w * 0.5; let u = s.cross(d).normalize_or(Vec3::Z) * t * 0.5; vec![p[i] + s + u, p[i] - s + u, p[i] - s - u, p[i] + s - u] }).collect();
    skin(&r, 40.0)
}
/// Torus about +Y.
fn hoop(big: f32, r: f32, segs: u32, n: u32) -> MeshData { let p: Vec<(f32, f32)> = (0..=n).map(|i| { let a = (i % n) as f32 / n as f32 * TAU; (big + a.cos() * r, a.sin() * r) }).collect(); turn(&p, 0.0, segs) }
/// Band around a cylinder about +Y, centred on y = 0. Solid: the inside is always buried in what it wraps.
fn band(r: f32, h: f32, b: f32, segs: u32) -> MeshData { turn(&[(0.0, -h * 0.5), (r, -h * 0.5), (r, h * 0.5), (0.0, h * 0.5)], b, segs) }
/// Webbing buckle facing +Z.
fn buckle(w: f32, h: f32, t: f32) -> MeshData { slab(&rrect(0.0, 0.0, w, h, h * 0.18, 1), &[rrect(0.0, 0.0, w * 0.62, h * 0.42, h * 0.06, 1)], t, t * 0.22) }
/// Coarser `cable` for handles and rails: `sub` steps per span, six sides.
fn bail(p: &[Vec3], r: f32, sub: u32) -> MeshData { tube(&spline(p, sub), &[r], 6) }
/// Four stakes 5:7:4:6 with alternating raked tops and one rail, `h` tall, lying in XY.
fn stakes(h: f32, t: f32) -> MeshData {
    let mut m = MeshData::new(); let w = h * 0.15; for (i, k) in [5.0f32, 7.0, 4.0, 6.0].iter().enumerate() { let x = (i as f32 - 1.5) * h * 0.27; let y = h * k / 7.0; let (l, r) = if i % 2 == 0 { (y, y - w) } else { (y - w, y) }; m.append(&slab(&pts(&[(x - w * 0.5, 0.0), (x + w * 0.5, 0.0), (x + w * 0.5, r), (x - w * 0.5, l)]), &[], t, 0.0)); }
    m.append(&block(h * 1.08, h * 0.11, t * 0.7, 0.0).at(vec3(0.0, h * 0.4, 0.0))); m
}
/// Thin drawn line in XY.
fn line(a: Vec2, b: Vec2, w: f32) -> MeshData { let d = (b - a).normalize_or_zero(); let s = d.perp() * w * 0.5; let e = d * w * 0.5; slab(&[a - e - s, b + e - s, b + e + s, a - e + s], &[], 0.0014, 0.0) }
/// Open-topped box standing on y0: walls and floor.
fn tub(w: f32, d: f32, h: f32, t: f32, y0: f32, b: f32, r: f32) -> MeshData { deck(&rrect(0.0, 0.0, w, d, r, 2), &[rrect(0.0, 0.0, w - t * 2.0, d - t * 2.0, (r - t).max(0.002), 1)], h, b.min(t * 0.36)).at(vec3(0.0, y0 + h * 0.5, 0.0)).with(deck(&rrect(0.0, 0.0, w - t * 1.4, d - t * 1.4, r * 0.7, 1), &[], t, 0.0).at(vec3(0.0, y0 + t * 0.6, 0.0))) }
fn poly_prism(n: u32, r: f32, h: f32, b: f32, round: f32) -> MeshData { let p: Vec<(f32, f32, f32)> = ngon(0.0, 0.0, r, n, 0.5).iter().map(|q| (q.x, q.y, round)).collect(); deck(&rnd(&p, 1), &[], h, b) }

// ---------- held items ----------
/// HAGSTANE-style "Thumper": hex cast drum on a rubber striker foot, nut-headed fuse, back lever, side ring, amber telltale.
fn grenade() -> Built {
    let mut a = Asm::default();
    // striker foot: rubber ring with lugs, steel plunger
    a.add(turn(&[(0.0, -0.058), (0.029, -0.058), (0.037, -0.050), (0.037, -0.038), (0.030, -0.034), (0.0, -0.034)], 0.002, 18).pt(RUBBER));
    for i in 0..6 { let t = i as f32 / 6.0 * TAU; a.add(bx(0.010, 0.017, 0.016, 0.002, 0.0, -0.047, 0.0345).ry(t).pt(CHAR)); }
    a.add(turn(&[(0.0, -0.064), (0.017, -0.064), (0.017, -0.056), (0.0, -0.056)], 0.002, 12).pt(STEEL_LT));
    // cast body, swelling upwards
    let swell = |p: Vec3| { let k = 0.93 + 0.10 * ((p.y + 0.036) / 0.062).clamp(0.0, 1.0); vec3(p.x * k, p.y, p.z * k) };
    a.add(poly_prism(6, 0.0385, 0.060, 0.005, 0.006).at(vec3(0.0, -0.006, 0.0)).warp(swell).pt(MUSTARD));
    // waist strap with screw clamp
    a.add(poly_prism(6, 0.0405, 0.011, 0.0016, 0.006).at(vec3(0.0, 0.010, 0.0)).pt(ACCENT));
    let sc = |m: MeshData| m.ry(-PI / 6.0); a.add(sc(bx(0.018, 0.016, 0.010, 0.002, 0.0, 0.010, 0.0385)).pt(STEEL)); a.add(sc(rod(0.0045, 0.026, 0.0008, 8).right().at(vec3(-0.013, 0.010, 0.0395))).pt(STEEL_LT));
    // cast plates on the six flats, leaning with the swell
    for i in 0..6 { a.add(slab(&clip1(0.0, 0.0, 0.0215, 0.032, 0.002, 0.007), &[], 0.0044, 0.0014).rx(0.054).at(vec3(0.0, -0.014, 0.0325)).ry((i as f32 + 0.5) / 6.0 * TAU).pt(if i % 2 == 0 { CHAR } else { MUSTARD.hue(0xBF7D1C) })); }
    // fuse head
    a.add(turn(&[(0.0, 0.022), (0.034, 0.022), (0.030, 0.031), (0.0, 0.031)], 0.0018, 16).pt(CHAR)); a.add(turn(&[(0.0, 0.030), (0.0205, 0.030), (0.0205, 0.0395), (0.0, 0.0395)], 0.0, 16).pt(AMBER));
    a.add(band(0.0235, 0.0022, 0.0, 16).at(Vec3::Y * 0.0350).pt(CHAR));
    a.add(poly_prism(6, 0.0235, 0.014, 0.0022, 0.0).at(vec3(0.0, 0.046, 0.0)).pt(STEEL));
    a.add(turn(&[(0.0, 0.052), (0.0165, 0.052), (0.0165, 0.064), (0.010, 0.071), (0.0, 0.071)], 0.002, 16).pt(CORAL_M));
    // lever over the head and down the back
    a.add(plate(&rnd(&[(0.013, 0.068, 0.0), (0.013, 0.0745, 0.002), (-0.026, 0.0745, 0.010), (-0.050, 0.044, 0.010), (-0.049, -0.026, 0.004), (-0.056, -0.034, 0.002), (-0.0515, -0.037, 0.001), (-0.0445, -0.027, 0.006), (-0.0455, 0.040, 0.010), (-0.024, 0.068, 0.006)], 3), &[], 0.017, 0.0014).pt(STEEL_LT));
    a.add(plate(&rnd(&[(-0.0440, -0.018, 0.0), (-0.0440, 0.028, 0.0), (-0.0515, 0.028, 0.001), (-0.0515, -0.018, 0.001)], 1), &[], 0.0115, 0.001).pt(CHAR));
    // pin and pull ring on the right
    a.add(rod(0.0032, 0.056, 0.0006, 8).right().at(vec3(-0.026, 0.047, 0.0)).pt(BRASS)); a.add(hoop(0.0165, 0.0026, 20, 6).rx(FRAC_PI_2).ry(FRAC_PI_2).rz(0.18).at(vec3(0.0315, 0.031, 0.0)).pt(BRASS));
    (a.done(0.06, 0.035, false), vec![])
}

/// Gauze roll cradled in half a coral tin, tail loose in front, tinted wrap and toothed clip.
fn bandage() -> Built {
    let mut a = Asm::default(); let r = 0.043;
    // wound layers: stepped faces read as the wrap edge
    a.add(turn(&[(0.0, -0.034), (0.018, -0.034), (0.019, -0.0365), (0.026, -0.0365), (0.027, -0.0345), (0.034, -0.0345), (0.035, -0.037), (r, -0.037), (r, 0.037), (0.035, 0.037), (0.034, 0.0345), (0.027, 0.0345), (0.026, 0.0365), (0.019, 0.0365), (0.018, 0.034), (0.0, 0.034)], 0.0, 20).right().pt(GAUZE));
    a.add(bored(0.0125, 0.008, 0.078, 0.006, 0.001, 14).right().at(vec3(-0.039, 0.0, 0.0)).pt(CORAL_M));
    // tail peeling off the top towards the front and hanging down
    let tail = spline(&[vec3(0.0, 0.036, 0.027), vec3(0.0, 0.0445, 0.004), vec3(0.0, 0.040, -0.026), vec3(0.002, 0.020, -0.050), vec3(0.003, -0.012, -0.057), vec3(0.001, -0.042, -0.052), vec3(-0.002, -0.066, -0.060)], 3); a.add(ribbon(&tail, Vec3::X, 0.066, 0.0022).pt(GAUZE));
    for x in [-0.027f32, 0.027] { let t: Vec<Vec3> = tail.iter().map(|p| *p + Vec3::X * x).collect(); a.add(ribbon(&t, Vec3::X, 0.0045, 0.0042).pt(GAUZE_DK)); }
    for k in [12, 14] { a.add(ribbon(&[tail[k].lerp(tail[k + 1], 0.1), tail[k].lerp(tail[k + 1], if k == 12 { 0.95 } else { 0.45 })], Vec3::X, 0.0672, 0.0052).pt(CORAL_F)); }
    let e = tail[tail.len() - 1]; for i in 0..7 { a.add(bx(0.0042, 0.011 + 0.004 * (i * 5 % 3) as f32, 0.0018, 0.0, e.x - 0.0294 + 0.0098 * i as f32, e.y - 0.005, e.z - 0.0012).pt(GAUZE)); }
    // half tin below, tinted spring cuff over the back with a toothed clip biting the tail
    let arc = |r0: f32, r1: f32, d0: f32, d1: f32, n: usize| { let q = |r: f32, i: usize| { let t = (d0 + (d1 - d0) * i as f32 / n as f32).to_radians(); vec2(t.cos() * r, t.sin() * r) }; let mut o: Vec<Vec2> = (0..=n).map(|i| q(r0, i)).collect(); o.extend((0..=n).rev().map(|i| q(r1, i))); o };
    a.add(plate(&arc(0.0500, 0.0440, 178.0, 338.0, 12), &[], 0.084, 0.0016).pt(CORAL_M)); for x in [-0.0385, 0.0385] { a.add(plate(&arc(0.0525, 0.0480, 186.0, 330.0, 10), &[], 0.007, 0.001).at(Vec3::X * x).pt(CORAL_DK)); }
    a.add(plate(&arc(0.0505, 0.0425, 84.0, 196.0, 9), &[], 0.026, 0.0012).pt(ACCENT));
    a.add(bx(0.040, 0.0065, 0.013, 0.0015, 0.0, 0.0505, -0.004).pt(STEEL_LT)); for x in [-0.015, 0.0, 0.015] { a.add(bx(0.005, 0.0045, 0.012, 0.0008, x, 0.0485, -0.0135).rx(0.0).pt(STEEL_LT)); }
    (a.done(0.075, 0.03, false), vec![])
}

/// Reef knot: two linked bights, our first-aid mark. Lies in XY facing +Z.
fn knot(s: f32) -> [MeshData; 2] {
    let half = |m: f32| { let p: Vec<Vec3> = [(-0.056, 0.0115, 0.0), (-0.028, 0.0115, -0.0022), (-0.002, 0.0185, 0.001), (0.018, 0.0205, 0.0026), (0.030, 0.011, 0.0032), (0.030, -0.011, 0.0032), (0.018, -0.0205, 0.0026), (-0.002, -0.0185, 0.001), (-0.028, -0.0115, -0.0022), (-0.056, -0.0115, 0.0)].iter().map(|q| vec3(q.0 * m, q.1, q.2) * s).collect(); tube(&spline(&p, 2), &[0.0060 * s], 6) }; [half(1.0), half(-1.0)]
}
/// Cream enamel case hanging from its handle, coral knot on the lid, one clipped shoulder.
fn medkit() -> Built {
    let mut a = Asm::default(); let (cy, w, h) = (-0.138, 0.312, 0.200); let out = |g: f32| clip1(0.0, cy, w + g * 2.0, h + g * 2.0, 0.020 + g, 0.052 + g * 0.6);
    a.add(slab(&out(0.0), &[], 0.056, 0.008).at(vec3(0.0, 0.0, 0.032)).pt(ENAMEL)); a.add(slab(&out(0.0), &[], 0.050, 0.010).at(vec3(0.0, 0.0, -0.029)).pt(ENAMEL)); a.add(slab(&out(-0.004), &[], 0.014, 0.0).pt(INK));
    // lid: tinted frame, inner panel, knot
    a.add(slab(&out(-0.016), &[out(-0.023)], 0.004, 0.0012).at(vec3(0.0, 0.0, -0.0545)).pt(ACCENT));
    a.add(turn(&[(0.0, 0.0), (0.062, 0.0), (0.062, 0.005), (0.0, 0.005)], 0.0015, 22).rx(-FRAC_PI_2).at(vec3(0.0, cy, -0.053)).pt(CHALK));
    let [k0, k1] = knot(0.92); let set = |m: MeshData| m.ry(PI).at(vec3(0.0, cy, -0.0595)); a.add(set(k0).pt(CORAL_M)); a.add(set(k1).pt(CORAL_DK));
    // corner bumpers on the three square corners
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0)] { let (x, y) = (sx * w * 0.5, cy + sy * h * 0.5); let q = |u: f32, v: f32, r: f32| (x - sx * u, y - sy * v, r); a.add(slab(&rnd(&[q(-0.005, -0.005, 0.022), q(0.046, -0.005, 0.003), q(0.040, 0.010, 0.003), q(0.010, 0.040, 0.004), q(-0.005, 0.046, 0.003)], 2), &[], 0.123, 0.006).pt(INK)); }
    // latches on top, hinges below
    for x in [-0.092, 0.078] { a.add(bx(0.034, 0.010, 0.036, 0.0025, x, cy + h * 0.5 + 0.003, 0.0).pt(BRASS)); a.add(bx(0.026, 0.034, 0.007, 0.002, x, cy + h * 0.5 - 0.014, -0.0555).pt(BRASS)); a.add(bx(0.018, 0.005, 0.005, 0.001, x, cy + h * 0.5 - 0.026, -0.0595).pt(STEEL_DK)); }
    for x in [-0.075, 0.075] { a.add(rod(0.006, 0.050, 0.001, 10).right().at(vec3(x - 0.025, cy - h * 0.5 - 0.001, 0.002)).pt(STEEL)); }
    // handle through the palm
    for x in [-0.062, 0.062] { a.add(slab(&rnd(&[(x - 0.012, -0.040, 0.0), (x + 0.012, -0.040, 0.0), (x + 0.009, 0.010, 0.006), (x - 0.009, 0.010, 0.006)], 2), &[], 0.022, 0.003).pt(STEEL)); }
    a.add(turn(&[(0.0, -0.066), (0.010, -0.066), (0.010, -0.050), (0.014, -0.046), (0.0155, 0.0), (0.014, 0.046), (0.010, 0.050), (0.010, 0.066), (0.0, 0.066)], 0.0015, 12).right().pt(CORAL_M)); for x in [-0.03, -0.015, 0.0, 0.015, 0.03] { a.add(band(0.0172, 0.006, 0.0, 10).right().at(vec3(x, 0.0, 0.0)).pt(INK)); }
    // back: stiffening ribs and maker plate
    for x in [-0.10, -0.05, 0.05] { a.add(bx(0.016, 0.130, 0.008, 0.003, x, cy, 0.060).pt(ENAMEL.hue(0xDDD0B4))); } a.add(slab(&clip1(0.0, 0.0, 0.060, 0.060, 0.004, 0.014), &[], 0.004, 0.001).at(vec3(0.0, cy, 0.0608)).pt(INK)); a.add(stakes(0.036, 0.002).at(vec3(0.0, cy - 0.018, 0.0634)).pt(CHALK));
    (a.done(0.22, 0.06, false), vec![])
}

/// Stack of glowing hex plates between dark spacers, `p` apart: brightest at the bottom, so charge visibly rises.
fn cell_stack(a: &mut Asm, at: Vec3, r: f32, p: f32, n: u32) {
    let h = p * n as f32; a.add(poly_prism(6, r * 0.80, h, 0.0, 0.0).at(at + Vec3::Y * h * 0.5).pt(INK));
    for i in 0..n { a.add(poly_prism(6, r, p * 0.70, p * 0.12, 0.0).at(at + Vec3::Y * p * (i as f32 + 0.5)).pt(cell(i as f32 / (n - 1) as f32))); }
}

/// Pocket charge cell: squat hex stack, bakelite caps, three zinc guards, two unequal terminals.
fn shield_small() -> Built {
    let mut a = Asm::default(); cell_stack(&mut a, vec3(0.0, -0.036, 0.0), 0.034, 0.0175, 4);
    for (y, s) in [(-0.045f32, -1.0f32), (0.043, 1.0)] { a.add(poly_prism(6, 0.0455, 0.020, 0.005, 0.005).at(vec3(0.0, y, 0.0)).pt(PLUM)); a.add(poly_prism(6, 0.0405, 0.006, 0.001, 0.004).at(vec3(0.0, y - s * 0.012, 0.0)).pt(ZINC)); }
    for i in 0..3 { let t = i as f32 / 3.0 * TAU + PI / 6.0 + PI / 3.0; a.add(slab(&rnd(&[(-0.008, -0.040, 0.0), (0.008, -0.040, 0.0), (0.005, -0.022, 0.004), (0.005, 0.022, 0.004), (0.008, 0.040, 0.0), (-0.008, 0.040, 0.0), (-0.005, 0.022, 0.004), (-0.005, -0.022, 0.004)], 1), &[], 0.007, 0.0018).at(vec3(0.0, 0.0, 0.0405)).ry(t).pt(ZINC)); }
    a.add(poly_prism(6, 0.0470, 0.006, 0.0012, 0.005).at(vec3(0.0, 0.043, 0.0)).pt(ACCENT));
    a.add(turn(&[(0.0, 0.052), (0.013, 0.052), (0.013, 0.058), (0.008, 0.060), (0.008, 0.072), (0.0, 0.072)], 0.0015, 12).at(vec3(-0.017, 0.0, 0.0)).pt(BRASS)); a.add(poly_prism(6, 0.0125, 0.010, 0.0015, 0.0).at(vec3(0.017, 0.056, 0.0)).pt(STEEL)); a.add(rod(0.006, 0.006, 0.001, 10).at(vec3(0.017, 0.060, 0.0)).pt(COPPER));
    a.add(poly_prism(6, 0.036, 0.008, 0.002, 0.004).at(vec3(0.0, -0.058, 0.0)).pt(RUBBER));
    (a.done(0.05, 0.035, false), vec![])
}

/// Field charge pack: twin tall stacks in a zinc yoke, D-grip behind, ribbed insulators and a looped jumper on top.
fn shield_big() -> Built {
    let mut a = Asm::default(); let z = -0.062; let cap = |g: f32| rnd(&[(-0.057 - g, 0.016 - g, 0.006), (0.057 + g, 0.016 - g, 0.006), (0.083 + g, 0.062, 0.008), (0.057 + g, 0.108 + g, 0.006), (-0.057 - g, 0.108 + g, 0.006), (-0.083 - g, 0.062, 0.008)], 1);
    for x in [-0.036, 0.036] { cell_stack(&mut a, vec3(x, -0.090, z), 0.0315, 0.0222, 8); }
    a.add(deck(&cap(0.0), &[], 0.030, 0.006).at(vec3(0.0, -0.105, 0.0)).pt(PLUM)); a.add(deck(&cap(0.0), &[], 0.024, 0.006).at(vec3(0.0, 0.099, 0.0)).pt(PLUM));
    for y in [-0.0885, 0.0855] { a.add(deck(&cap(-0.007), &[], 0.006, 0.001).at(vec3(0.0, y, 0.0)).pt(ZINC)); } a.add(deck(&cap(-0.006), &[], 0.008, 0.002).at(vec3(0.0, -0.122, 0.0)).pt(RUBBER));
    // tinted waist hoop, corner guards and front keel
    a.add(deck(&cap(0.001), &[cap(-0.006)], 0.016, 0.002).at(vec3(0.0, -0.001, 0.0)).pt(ACCENT));
    for (x, zz, t) in [(0.0815, z, FRAC_PI_2), (-0.0815, z, FRAC_PI_2), (0.0, -0.1085, 0.0)] { a.add(slab(&rnd(&[(-0.012, -0.105, 0.002), (0.012, -0.105, 0.002), (0.0055, -0.070, 0.006), (0.0055, 0.066, 0.006), (0.012, 0.100, 0.002), (-0.012, 0.100, 0.002), (-0.0055, 0.066, 0.006), (-0.0055, -0.070, 0.006)], 1), &[], 0.009, 0.002).ry(t).at(vec3(x, 0.0, zz)).pt(ZINC)); }
    // D-grip through the palm
    a.add(grip(&[(vec3(0.0, -0.082, 0.0), 0.012, 0.014), (vec3(0.0, -0.045, 0.0), 0.0145, 0.0165), (vec3(0.0, 0.0, 0.0), 0.0155, 0.018), (vec3(0.0, 0.045, 0.0), 0.0145, 0.0165), (vec3(0.0, 0.080, 0.0), 0.012, 0.014)], Vec3::Z, 3.0, 10).pt(RUBBER));
    for i in 0..5 { a.add(bx(0.026, 0.006, 0.006, 0.0015, 0.0, -0.040 + 0.020 * i as f32, 0.0175).pt(CHAR)); }
    for (y, s) in [(-0.092f32, 1.0f32), (0.092, -1.0)] { a.add(plate(&rnd(&[(-0.018, y - 0.011, 0.006), (0.030, y - 0.011, 0.0), (0.030, y + 0.011, 0.0), (-0.018, y + 0.011, 0.006)], 2), &[], 0.032, 0.004).pt(PLUM)); a.add(rod(0.0050, 0.037, 0.001, 8).right().at(vec3(-0.0185, y - 0.0005 * s, -0.002)).pt(STEEL_LT)); }
    // insulated terminals and jumper
    for x in [-0.040, 0.040] { a.add(turn(&[(0.0, 0.110), (0.017, 0.110), (0.017, 0.115), (0.011, 0.117), (0.015, 0.119), (0.015, 0.124), (0.009, 0.126), (0.009, 0.136), (0.0, 0.136)], 0.0, 10).at(vec3(x, 0.0, z)).pt(CHALK)); a.add(poly_prism(6, 0.0088, 0.007, 0.0012, 0.0).at(vec3(x, 0.137, z)).pt(BRASS)); }
    a.add(bail(&[vec3(-0.040, 0.1315, z), vec3(-0.018, 0.133, z + 0.018), vec3(0.018, 0.128, z + 0.018), vec3(0.040, 0.1315, z)], 0.0048, 3).pt(CORAL));
    (a.done(0.24, 0.045, false), vec![])
}

/// Clipboard seen from behind the hand: blueprint with a curled corner, wall-and-ramp drawing, brass clip, pencil in its loop.
fn build_plan() -> Built {
    let mut a = Asm::default(); let o = vec3(-0.050, 0.085, -0.014); let zt = 0.0058; // paper top
    a.add(slab(&clip1(0.0, 0.0, 0.236, 0.316, 0.010, 0.034), &[rrect(0.0, -0.137, 0.050, 0.014, 0.006, 2)], 0.009, 0.0025).at(o).pt(TIMBER));
    for y in [-0.09, 0.07] { a.add(bx(0.190, 0.014, 0.006, 0.002, 0.0, y, -0.006).at(o).pt(TIMBER.hue(0x9A6B3C))); }
    // sheet with the lower right corner rolled up
    let (hw, y0, y1, l) = (0.101f32, -0.120f32, 0.128f32, 0.060f32); let c = vec2(hw, y0); let dn = vec2(1.0, -1.0).normalize(); let td = vec2(1.0, 1.0).normalize(); let k = l * std::f32::consts::SQRT_2;
    a.add(slab(&[vec2(-hw, y0), vec2(hw - k, y0), vec2(hw, y0 + k), vec2(hw, y1), vec2(-hw, y1)], &[], 0.0016, 0.0).at(o + Vec3::Z * (zt - 0.0008)).pt(BLUEPRINT));
    a.add(slab(&rrect(0.001, 0.003, 0.207, 0.256, 0.002, 1), &[], 0.0012, 0.0).rz(0.012).at(o + Vec3::Z * 0.0046).pt(PAPER));
    for (side, p) in [(1.0f32, BLUEPRINT), (-1.0, PAPER)] { let mut m = MeshData::new(); let n = 9; let r = 0.0125;
        for i in 0..=n { let d = l * 0.985 * i as f32 / n as f32; let t = d / r; let b = (c - dn * l).extend(zt - 0.0008) + dn.extend(0.0) * (t.sin() * r) + Vec3::Z * (r * (1.0 - t.cos())); let nn = (Vec3::Z * t.cos() - dn.extend(0.0) * t.sin()) * side; for s in [-1.0f32, 1.0] { let w = (td * (l - d) * s).extend(0.0); m.verts.push(Vertex::new(b + w + nn * 0.0008 + o, nn, vec2(s * (l - d), d))); } }
        for i in 0..n as u32 { let q = i * 2; if side > 0.0 { m.idx.extend([q, q + 2, q + 1, q + 1, q + 2, q + 3]) } else { m.idx.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]) } } a.add(m.pt(p)); }
    // drawing: pale module grid, then a gated wall, a stepped ramp and a small cutaway
    let mut faint = MeshData::new(); let mut bold = MeshData::new();
    for i in 0..6 { let x = -0.0825 + 0.033 * i as f32; let lo = (y0 + 0.006).max(y0 + (x - hw) + k + 0.004); faint.append(&line(vec2(x, lo), vec2(x, 0.092), 0.0009)); }
    for i in 0..7 { let y = -0.106 + 0.033 * i as f32; let hi = (hw - 0.006).min(hw + (y - y0) - k - 0.004); faint.append(&line(vec2(-hw + 0.006, y), vec2(hi, y), 0.0009)); }
    let mut path = |p: &[(f32, f32)], closed: bool, w: f32| { let q = pts(p); let n = q.len(); for i in 0..if closed { n } else { n - 1 } { bold.append(&line(q[i], q[(i + 1) % n], w)); } };
    path(&[(-0.0825, 0.026), (-0.0165, 0.026), (-0.0165, 0.092), (-0.0825, 0.092)], true, 0.0030); path(&[(-0.0605, 0.048), (-0.0385, 0.048), (-0.0385, 0.070), (-0.0605, 0.070)], true, 0.0022);
    path(&[(0.0165, 0.026), (0.0825, 0.026), (0.0825, 0.092)], true, 0.0030); for i in 1..4 { let t = 0.0165 * i as f32; path(&[(0.0165 + t, 0.026 + t), (0.0165 + t, 0.026)], false, 0.0018); }
    path(&[(-0.0825, 0.012), (-0.0165, 0.012)], false, 0.0016); for x in [-0.0825, -0.0165] { path(&[(x, 0.017), (x, 0.007)], false, 0.0016); }
    let iso = |x: f32, y: f32, z: f32| (-0.036 + (x - z) * 0.046, -0.100 + (x + z) * 0.023 + y * 0.048);
    path(&[iso(0.0, 0.0, 1.0), iso(0.0, 0.0, 0.0), iso(1.0, 0.0, 0.0), iso(1.0, 1.0, 1.0), iso(0.0, 1.0, 1.0)], true, 0.0026); path(&[iso(0.0, 0.0, 0.0), iso(0.0, 1.0, 1.0)], false, 0.0026);
    for i in 1..4 { let t = i as f32 * 0.25; path(&[iso(0.0, t, t), iso(1.0, t, t)], false, 0.0014); }
    a.add(faint.at(o + Vec3::Z * zt).pt(CHALKLINE.hue(0x6F9FE0))); a.add(bold.at(o + Vec3::Z * (zt + 0.0006)).pt(CHALKLINE));
    // spring clip
    a.add(slab(&rnd(&[(-0.058, 0.108, 0.003), (0.058, 0.108, 0.003), (0.050, 0.140, 0.006), (0.022, 0.148, 0.008), (0.018, 0.168, 0.008), (-0.018, 0.168, 0.008), (-0.022, 0.148, 0.008), (-0.050, 0.140, 0.006)], 2), &[ngon(0.0, 0.155, 0.0065, 10, 0.0)], 0.007, 0.002).at(o + Vec3::Z * 0.0110).pt(ACCENT));
    a.add(rod(0.0062, 0.092, 0.001, 10).right().at(o + vec3(-0.046, 0.136, 0.0150)).pt(BRASS)); a.add(bx(0.118, 0.007, 0.010, 0.0018, 0.0, 0.108, 0.0110).at(o).pt(BRASS));
    // pencil in a canvas loop on the right edge
    let px = 0.124; a.add(poly_prism(6, 0.0062, 0.118, 0.0, 0.0).at(o + vec3(px, 0.010, 0.004)).pt(MUSTARD)); a.add(turn(&[(0.0, 0.0), (0.0062, 0.0), (0.0018, 0.019), (0.0, 0.019)], 0.0, 6).rx(PI).at(o + vec3(px, -0.049, 0.004)).pt(PAPER.hue(0xE8C995))); a.add(turn(&[(0.0, 0.0), (0.0022, 0.0), (0.0, 0.006)], 0.0, 6).rx(PI).at(o + vec3(px, -0.0635, 0.004)).pt(CHAR));
    a.add(rod(0.0068, 0.012, 0.001, 10).at(o + vec3(px, 0.068, 0.004)).pt(BRASS)); a.add(rod(0.0062, 0.012, 0.002, 10).at(o + vec3(px, 0.080, 0.004)).pt(CORAL)); a.add(bx(0.026, 0.026, 0.019, 0.005, px - 0.003, 0.022, 0.003).at(o).pt(WEB));
    (a.done(0.12, 0.05, false), vec![])
}

// ---------- ammunition ----------
/// Finished cartridge pointing +Y from its base. `lean` drops the hidden base detail for rounds standing in a box.
fn round(r: f32, hc: f32, ht: f32, blunt: f32, tip: Pt, lean: bool) -> MeshData {
    let neck = r * lerp(0.70, 0.94, blunt); let mut c = if lean { vec![(0.0, 0.0), (r, 0.0)] } else { vec![(0.0, 0.0), (r, 0.0), (r, hc * 0.05), (r * 0.82, hc * 0.07), (r * 0.82, hc * 0.10), (r, hc * 0.12)] }; c.extend([(r, hc * 0.84), (neck, hc * 0.92), (neck, hc), (0.0, hc)]);
    let b = neck * 0.9; turn(&c, 0.0, if lean { 7 } else { 9 }).pt(BRASS).with(turn(&[(0.0, hc - 0.002), (b, hc - 0.002), (b, hc + ht * 0.35), (b * lerp(0.62, 0.86, blunt), hc + ht * 0.72), (b * lerp(0.16, 0.50, blunt), hc + ht), (0.0, hc + ht)], 0.0, if lean { 7 } else { 9 }).pt(tip))
}
/// Teal flip-lid tin: neat ranks of stubby copper-nosed rounds.
fn ammo_light() -> Built {
    let mut a = Asm::default(); let (w, d) = (0.210, 0.136);
    a.add(tub(w, d, 0.078, 0.007, 0.0, 0.004, 0.014).pt(TEAL)); a.add(bx(w - 0.012, 0.010, d - 0.012, 0.0, 0.0, 0.060, 0.0).pt(CHAR)); for y in [0.010, 0.074] { a.add(deck(&rrect(0.0, 0.0, w + 0.006, d + 0.006, 0.016, 2), &[rrect(0.0, 0.0, w - 0.006, d - 0.006, 0.012, 2)], 0.009, 0.0025).at(vec3(0.0, y, 0.0)).pt(TEAL_DK)); }
    for i in 0..4 { for j in 0..3 { if (i, j) == (3, 0) { continue } a.add(round(0.0172, 0.062, 0.030, 1.0, COPPER, true).at(vec3(-0.0705 + 0.047 * i as f32, 0.030, -0.040 + 0.040 * j as f32))); } }
    // lid thrown back on its hinge
    let lid = |m: MeshData| m.rx(0.30).at(vec3(0.0, 0.082, d * 0.5 + 0.006)); a.add(lid(slab(&clip1(0.0, 0.066, w + 0.004, 0.126, 0.012, 0.030), &[], 0.014, 0.004)).pt(TEAL)); a.add(lid(slab(&clip1(0.0, 0.066, w - 0.022, 0.102, 0.008, 0.026), &[], 0.004, 0.001).at(vec3(0.0, 0.0, -0.0075))).pt(ENAMEL)); a.add(lid(stakes(0.062, 0.003).ry(PI).at(vec3(0.0, 0.036, -0.0100))).pt(TEAL_DK));
    a.add(rod(0.0062, 0.150, 0.001, 10).right().at(vec3(-0.075, 0.080, d * 0.5 + 0.006)).pt(STEEL_LT));
    // front: enamel label and hasp
    a.add(slab(&clip1(0.0, 0.0, 0.074, 0.036, 0.003, 0.010), &[], 0.005, 0.0012).ry(PI).at(vec3(-0.048, 0.042, -d * 0.5 - 0.001)).pt(ENAMEL)); for i in 0..3 { a.add(bx(0.010, 0.020, 0.003, 0.0, -0.064 + 0.016 * i as f32, 0.042, -d * 0.5 - 0.0035).pt(CORAL_M)); }
    a.add(bx(0.032, 0.036, 0.007, 0.002, 0.052, 0.064, -d * 0.5 - 0.004).pt(BRASS)); (a.done(0.22, 0.08, true), vec![])
}
/// Tall sand-coloured crate with two charger strips of long pointed rounds and rope handles.
fn ammo_medium() -> Built {
    let mut a = Asm::default(); let (w, d, h) = (0.220, 0.140, 0.150); let taper = |p: Vec3| { let k = 1.05 - 0.08 * p.y / 0.15; vec3(p.x * k, p.y, p.z * k) };
    a.add(tub(w, d, h, 0.009, 0.0, 0.005, 0.010).warp(taper).pt(SAND)); a.add(bx(w - 0.018, 0.010, d - 0.018, 0.0, 0.0, 0.128, 0.0).pt(CHAR));
    for i in 0..5 { for z in [-0.029, 0.029] { a.add(round(0.0165, 0.085, 0.052, 0.0, INK, true).at(vec3(-0.076 + 0.038 * i as f32, 0.110, z))); } }
    for z in [-0.029, 0.029] { a.add(bx(0.192, 0.012, 0.040, 0.003, 0.0, 0.151, z).pt(STEEL_DK)); }
    // battens, corner irons, handles
    for y in [0.026, 0.124] { a.add(deck(&rrect(0.0, 0.0, w + 0.016, d + 0.016, 0.012, 2), &[rrect(0.0, 0.0, w - 0.004, d - 0.004, 0.008, 1)], 0.018, 0.003).at(vec3(0.0, y, 0.0)).warp(taper).pt(OLIVE)); }
    for x in [-1.0f32, 1.0] { let e = x * 0.118; a.add(bail(&[vec3(e, 0.100, -0.030), vec3(e + x * 0.022, 0.084, -0.026), vec3(e + x * 0.028, 0.070, 0.0), vec3(e + x * 0.022, 0.084, 0.026), vec3(e, 0.100, 0.030)], 0.0062, 3).pt(ROPE)); for z in [-0.030, 0.030] { a.add(rod(0.0105, 0.010, 0.002, 8).right().at(vec3(e - 0.005, 0.100, z)).pt(STEEL_DK)); } }
    a.add(slab(&clip1(0.0, 0.0, 0.110, 0.050, 0.004, 0.015), &[], 0.006, 0.0015).ry(PI).at(vec3(0.0, 0.075, -d * 0.5 - 0.003)).pt(ENAMEL)); a.add(slab(&pts(&[(-0.036, -0.010), (0.014, -0.010), (0.036, 0.0), (0.014, 0.010), (-0.036, 0.010)]), &[], 0.003, 0.0).at(vec3(0.0, 0.075, -d * 0.5 - 0.0068)).pt(INK));
    (a.done(0.24, 0.09, true), vec![])
}
const OLIVE: Pt = pt(Mat::GunPolymer, 0x8A7448, 0.3);
/// Raised primer cup on a cartridge base.
fn primer(r: f32) -> MeshData { turn(&[(0.0, -0.0022), (r * 0.36, -0.0022), (r * 0.42, 0.001), (0.0, 0.001)], 0.0, 8).pt(COPPER).with(band(r * 0.62, 0.003, 0.0, 10).pt(STEEL_DK)) }
/// Low charcoal cradle: five very large rounds lying in notched saddles under a mustard strap.
fn ammo_heavy() -> Built {
    let mut a = Asm::default(); let r = 0.0255; let lie = |m: MeshData, y: f32, z: f32, flip: bool| if flip { m.rz(FRAC_PI_2).at(vec3(0.158, y, z)) } else { m.right().at(vec3(-0.158, y, z)) };
    for x in [-0.110, 0.095] { let mut o = vec![vec2(-0.098, 0.006), vec2(0.098, 0.006), vec2(0.098, 0.070)]; for c in [0.056f32, 0.0, -0.056] { for i in 0..=6 { let t = i as f32 / 6.0 * PI; o.push(vec2(c + t.cos() * r, 0.062 - t.sin() * r * 0.98)); } } o.push(vec2(-0.098, 0.070)); a.add(slab(&o, &[], 0.028, 0.003).ry(FRAC_PI_2).at(vec3(x, 0.0, 0.0)).pt(CHAR)); }
    a.add(deck(&rrect(0.0, 0.0, 0.330, 0.190, 0.018, 3), &[], 0.022, 0.005).at(vec3(0.0, 0.016, 0.0)).pt(CHAR)); for z in [-0.062, 0.062] { a.add(bx(0.300, 0.014, 0.030, 0.003, 0.0, 0.007, z).pt(RUBBER)); }
    for (i, z) in [-0.056f32, 0.0, 0.056].iter().enumerate() { a.add(lie(round(r, 0.225, 0.092, 0.1, SLATE, false), 0.062, *z, i == 1)); a.add(lie(primer(r), 0.062, *z, i == 1)); } for (i, z) in [-0.028f32, 0.028].iter().enumerate() { a.add(lie(round(r, 0.225, 0.092, 0.1, SLATE, false), 0.062 + r * 1.66, *z, i == 0)); a.add(lie(primer(r), 0.062 + r * 1.66, *z, i == 0)); }
    // strap over the stack
    let half = [(0.016f32, 0.0975f32), (0.040, 0.0930), (0.062, 0.0860), (0.0777, 0.0800), (0.1197, 0.0520), (0.1290, 0.0420), (0.1330, 0.0280)]; let mut s: Vec<Vec3> = half.iter().map(|q| vec3(-0.008, q.0, -q.1)).collect(); s.extend(half.iter().rev().map(|q| vec3(-0.008, q.0, q.1))); a.add(ribbon(&s, Vec3::X, 0.036, 0.005).pt(MUSTARD)); a.add(slab(&rrect(0.0, 0.0, 0.052, 0.030, 0.004, 1), &[], 0.010, 0.002).rx(0.588).at(vec3(-0.008, 0.099, -0.0665)).pt(STEEL_LT));
    for x in [-1.0f32, 1.0] { a.add(bx(0.014, 0.020, 0.090, 0.004, x * 0.170, 0.018, 0.0).pt(MUSTARD)); }
    (a.done(0.24, 0.09, true), vec![])
}
/// Coral stair-step dispenser: three terraces of fat shells, brass up.
fn ammo_shells() -> Built {
    let mut a = Asm::default(); let step = |g: f32| rnd(&[(0.084 + g, 0.0, 0.003), (0.084 + g, 0.038 + g, 0.004), (0.028 + g, 0.038 + g, 0.0), (0.028 + g, 0.076 + g, 0.004), (-0.028 + g, 0.076 + g, 0.0), (-0.028 + g, 0.114 + g, 0.004), (-0.084 - g, 0.114 + g, 0.004), (-0.084 - g, 0.0, 0.003)], 2);
    a.add(plate(&step(0.0), &[], 0.200, 0.003).pt(CORAL_M)); for x in [-0.105, 0.105] { a.add(plate(&step(0.007), &[], 0.012, 0.003).at(vec3(x, 0.0, 0.0)).pt(INK)); }
    for k in 0..3 { for i in 0..4 { let (x, y, z) = (-0.0720 + 0.048 * i as f32, 0.038 + 0.038 * k as f32, -0.056 + 0.056 * k as f32); if (k, i) == (0, 3) { a.add(turn(&[(0.0, 0.0), (0.0225, 0.0), (0.0225, 0.002), (0.0, 0.002)], 0.0, 10).at(vec3(x, y - 0.0008, z)).pt(VOID)); continue }
        a.add(turn(&[(0.0, -0.004), (0.0195, -0.004), (0.0195, 0.026), (0.0, 0.026)], 0.0, 9).at(vec3(x, y, z)).pt(CORAL.hue(0xFF7A58))); a.add(turn(&[(0.0, 0.024), (0.0200, 0.024), (0.0200, 0.040), (0.0220, 0.041), (0.0220, 0.045), (0.0085, 0.045), (0.0080, 0.0430), (0.0, 0.0430)], 0.0, 9).at(vec3(x, y, z)).pt(BRASS)); } }
    a.add(slab(&clip1(0.0, 0.0, 0.120, 0.024, 0.003, 0.009), &[], 0.005, 0.0012).ry(PI).at(vec3(0.0, 0.020, -0.0855)).pt(ENAMEL)); for i in 0..3 { a.add(turn(&[(0.0, 0.0), (0.0068, 0.0), (0.0068, 0.003), (0.0, 0.003)], 0.0, 10).rx(-FRAC_PI_2).at(vec3(-0.028 + 0.028 * i as f32, 0.020, -0.0875)).pt(CORAL_M)); }
    a.add(bail(&[vec3(-0.060, 0.110, 0.084), vec3(-0.052, 0.126, 0.100), vec3(0.0, 0.132, 0.106), vec3(0.052, 0.126, 0.100), vec3(0.060, 0.110, 0.084)], 0.0065, 3).pt(INK));
    (a.done(0.22, 0.08, true), vec![])
}
/// Three finned rockets standing in a slate two-tier rack with end hoops.
fn ammo_rockets() -> Built {
    let mut a = Asm::default();
    a.add(tub(0.360, 0.140, 0.062, 0.009, 0.012, 0.004, 0.014).pt(SLATE)); for x in [-0.115, 0.115] { a.add(bx(0.040, 0.016, 0.160, 0.004, x, 0.008, 0.0).pt(RUBBER)); }
    let holes: Vec<_> = [-0.112f32, 0.0, 0.112].iter().map(|x| ngon(*x, 0.0, 0.0420, 8, 0.5)).collect(); a.add(deck(&rrect(0.0, 0.0, 0.352, 0.120, 0.016, 1), &holes, 0.018, 0.004).at(vec3(0.0, 0.180, 0.0)).pt(SLATE)); a.add(bx(0.340, 0.008, 0.120, 0.0, 0.0, 0.040, 0.0).pt(CHAR));
    for (i, x) in [-0.112f32, 0.0, 0.112].iter().enumerate() { a.add(rocket_body(8, false).scaled(Vec3::splat(0.74)).ry(0.4 * i as f32).at(vec3(*x, 0.228, 0.0))); }
    for x in [-1.0f32, 1.0] { let q = |y: f32, z: f32, k: f32| vec3(x * k, y, z); a.add(bail(&[q(0.030, -0.046, 0.180), q(0.180, -0.046, 0.180), q(0.232, -0.040, 0.180), q(0.254, 0.0, 0.180), q(0.232, 0.040, 0.180), q(0.180, 0.046, 0.180), q(0.030, 0.046, 0.180)], 0.0082, 1).pt(STEEL_LT)); a.add(band(0.0125, 0.040, 0.002, 10).rx(FRAC_PI_2).at(vec3(x * 0.180, 0.2535, 0.0)).pt(CORAL_M)); }
    a.add(slab(&clip1(0.0, 0.0, 0.130, 0.036, 0.003, 0.012), &[], 0.006, 0.0015).ry(PI).at(vec3(0.0, 0.043, -0.0715)).pt(ENAMEL)); a.add(slab(&pts(&[(-0.040, -0.008), (0.022, -0.008), (0.040, 0.0), (0.022, 0.008), (-0.040, 0.008)]), &[], 0.003, 0.0).at(vec3(0.0, 0.043, -0.0755)).pt(ORANGE));
    (a.done(0.26, 0.10, true), vec![])
}

// ---------- rocket ----------
/// Painted rocket along +Y, centred, 0.5 m: blunt drum warhead with a plunger nose, slim motor, four folded blades, flared nozzle.
fn rocket_body(n: u32, full: bool) -> MeshData {
    let mut a = MeshData::new(); let b = if full { 0.0022 } else { 0.0 };
    a.append(&turn(&[(0.0, 0.055), (0.034, 0.055), (0.047, 0.078), (0.047, 0.166), (0.041, 0.184), (0.0, 0.184)], b, n).pt(ORANGE));
    a.append(&turn(&[(0.0, 0.180), (0.0375, 0.180), (0.0375, 0.190), (0.018, 0.228), (0.0, 0.228)], b, n).pt(CHAR)); a.append(&turn(&[(0.0, 0.224), (0.0125, 0.224), (0.0125, 0.244), (0.009, 0.250), (0.0, 0.250)], b * 0.5, if full { 9 } else { 7 }).pt(CORAL_M));
    a.append(&turn(&[(0.0, -0.185), (0.030, -0.185), (0.030, 0.060), (0.0, 0.060)], 0.0, n).pt(SLATE));
    // ranging bands 3:1:1 on the motor
    for (y, h, p) in [(0.026f32, 0.036f32, ENAMEL), (0.002, 0.012, CORAL_M), (-0.010, 0.012, INK)] { a.append(&band(0.0325, h, b * 0.4, n).at(Vec3::Y * y).pt(p)); }
    for y in if full { vec![0.092, 0.146] } else { vec![0.092] } { a.append(&band(0.0500, 0.011, b, n).at(Vec3::Y * y).pt(CHAR)); }
    if full { for i in 0..4 { let t = (i as f32 + 0.5) * FRAC_PI_2; a.append(&slab(&rrect(0.0, 0.119, 0.014, 0.026, 0.002, 1), &[], 0.004, 0.001).at(Vec3::Z * 0.0465).ry(t).pt(STEEL_DK)); } }
    // folded blades: hinge block, swept leaf lying back along the motor, coral tip
    for i in 0..4 { let t = i as f32 * FRAC_PI_2; let set = |m: MeshData| m.ry(t + 0.785); if !full { a.append(&set(slab(&pts(&[(0.028, -0.054), (0.041, -0.056), (0.062, -0.176), (0.062, -0.214), (0.047, -0.200)]), &[], 0.007, 0.0)).pt(ZINC)); a.append(&set(slab(&pts(&[(0.0556, -0.176), (0.0632, -0.178), (0.0635, -0.2165), (0.0500, -0.2040)]), &[], 0.0095, 0.0)).pt(CORAL_M)); continue }
        a.append(&set(slab(&rnd(&[(0.026, -0.052, 0.0), (0.041, -0.056, 0.003), (0.062, -0.176, 0.004), (0.062, -0.214, 0.003), (0.047, -0.200, 0.003), (0.036, -0.120, 0.0), (0.026, -0.090, 0.0)], 1), &[], 0.007, b * 0.8)).pt(ZINC));
        a.append(&set(slab(&pts(&[(0.0556, -0.176), (0.0632, -0.178), (0.0635, -0.2165), (0.0500, -0.2040)]), &[], 0.0095, b * 0.6)).pt(CORAL_M)); { a.append(&set(block(0.016, 0.020, 0.015, 0.003).at(vec3(0.034, -0.050, 0.0))).pt(STEEL_DK)); a.append(&set(rod(0.004, 0.019, 0.0008, 8).rx(FRAC_PI_2).at(vec3(0.037, -0.050, -0.0095))).pt(BRASS)); } }
    if !full { a.append(&turn(&[(0.0, -0.250), (0.036, -0.250), (0.025, -0.200), (0.0, -0.176)], 0.0, n).pt(STEEL)); return a }
    a.append(&turn(&[(0.0, -0.215), (0.018, -0.215), (0.030, -0.250), (0.037, -0.250), (0.024, -0.200), (0.032, -0.190), (0.032, -0.176), (0.0, -0.176)], b * 0.5, n).pt(STEEL)); a.append(&turn(&[(0.0, -0.2165), (0.0165, -0.2165), (0.0165, -0.214), (0.0, -0.214)], 0.0, n).pt(VOID)); a
}
fn rocket() -> Built { let mut a = Asm::default(); a.add(rocket_body(12, true).fwd()); (a.done(0.26, 0.06, false), vec![]) }

// ---------- resources ----------
/// Salvaged boards on two bearers, rope-lashed, a coral-painted end on some.
fn res_wood() -> Built {
    let mut a = Asm::default(); let mut rng = Rng::new(5);
    for x in [-0.150, 0.150] { a.add(bx(0.050, 0.034, 0.270, 0.005, x, 0.017, 0.0).ry(0.0).pt(TIMBER.hue(0x80573A))); }
    let hues = [0xC08F56, 0x8C6240, 0xD3AC74, 0xA3937C, 0xA8733F]; let rows: [&[(f32, f32)]; 3] = [&[(-0.090, 0.084), (0.002, 0.092), (0.092, 0.080)], &[(-0.073, 0.112), (0.056, 0.128)], &[(-0.056, 0.076), (0.034, 0.094)]]; let mut k = 0;
    for (j, row) in rows.iter().enumerate() { for (z, w) in row.iter() { let l = 0.46 + rng.range(-0.02, 0.04); let (dx, yaw) = (rng.range(-0.018, 0.018), rng.range(-0.022, 0.022)); let y = 0.034 + 0.021 + 0.043 * j as f32; let put = |m: MeshData| m.ry(yaw).at(vec3(dx, y, *z));
        a.add(put(block(l, 0.040, *w, 0.006)).pt(TIMBER.hue(hues[k % 5]))); for s in [-1.0f32, 1.0] { a.add(put(bx(0.004, 0.027, w - 0.014, 0.0, s * (l * 0.5 - 0.0008), 0.0, 0.0)).pt(TIMBER.hue(0xEBCB94))); }
        if k == 1 || k == 3 || k == 6 { a.add(put(bx(0.052, 0.0424, w + 0.0024, 0.006, if k == 3 { -l * 0.5 + 0.050 } else { l * 0.5 - 0.050 }, 0.0, 0.0)).pt(CORAL_M)); } k += 1; } }
    for x in [-0.118f32, 0.118] { for (q, dx) in [(0u32, 0.0f32), (1, 0.017)] { let xx = x + dx; let e = 0.0065; let y = [0.030, 0.082, 0.124, 0.166 + e]; let _ = q;
        let p = [vec3(xx, y[0], -0.141), vec3(xx, y[1], -0.140), vec3(xx, y[2], -0.134), vec3(xx, y[3], -0.090), vec3(xx, y[3], 0.078), vec3(xx, y[2], 0.127), vec3(xx, y[1], 0.140), vec3(xx, y[0], 0.139)]; a.add(tube(&p, &[0.0085], 6).pt(ROPE)); } a.add(bx(0.044, 0.024, 0.030, 0.008, x + 0.008, 0.176, -0.012).pt(ROPE.hue(0xD2B47C))); }
    (a.done(0.26, 0.10, true), vec![])
}
/// Clay and cream blocks in running bond on a steel hod with a carry hoop.
fn res_brick() -> Built {
    let mut a = Asm::default(); let mut rng = Rng::new(9); let clay = pt(Mat::Flat, 0xC9714F, 0.3); let hues = [0xC9714F, 0xB85F42, 0xD68560, 0xC36A4A, 0xEAD3AC];
    a.add(deck(&rrect(0.0, 0.0, 0.390, 0.246, 0.012, 2), &[], 0.014, 0.004).at(vec3(0.0, 0.031, 0.0)).pt(SLATE)); for z in [-0.085, 0.085] { a.add(bx(0.420, 0.026, 0.036, 0.006, 0.0, 0.013, z).pt(TIMBER.hue(0x80573A))); }
    let (h, g) = (0.056, 0.060); let mut k = 0usize;
    for j in 0..3 { let y = 0.038 + h * 0.5 + g * j as f32; for z in [-0.057f32, 0.057] { let xs: &[(f32, f32)] = match j { 0 | 2 => &[(-0.090, 0.172), (0.090, 0.172)], _ => &[(-0.135, 0.084), (0.0, 0.172), (0.135, 0.084)] };
        for (x, l) in xs { k += 1; if j == 2 && z < 0.0 && *x > 0.0 { continue } let c = hues[if matches!(k, 2 | 8 | 13) { 4 } else { (k * 3) % 4 }]; a.add(block(*l, h, 0.106, 0.007).ry(rng.range(-0.03, 0.03)).at(vec3(*x + rng.range(-0.003, 0.003), y, z)).pt(clay.hue(c))); if j == 2 { a.add(bx(*l * 0.62, 0.003, 0.050, 0.0012, *x, y + h * 0.5, z).pt(clay.hue(0x8E4632))); } } } }
    a.add(block(0.172, h, 0.106, 0.007).rz(0.0).ry(0.42).at(vec3(0.098, 0.038 + g * 2.0 + h * 0.5, -0.050)).pt(clay.hue(0xEAD3AC)));
    // mortar smears between courses
    for y in [0.096, 0.156] { a.add(bx(0.336, 0.006, 0.206, 0.0, 0.0, y, 0.0).pt(clay.hue(0xE3D6BC))); }
    for x in [-1.0f32, 1.0] { a.add(slab(&rnd(&[(-0.122, 0.021, 0.004), (0.122, 0.021, 0.004), (0.122, 0.090, 0.010), (0.096, 0.112, 0.010), (-0.096, 0.112, 0.010), (-0.122, 0.090, 0.010)], 2), &[rrect(0.0, 0.074, 0.120, 0.034, 0.010, 2)], 0.012, 0.003).ry(FRAC_PI_2).at(vec3(x * 0.194, 0.0, 0.0)).pt(SLATE)); }
    (a.done(0.26, 0.10, true), vec![])
}
/// Salvaged stock: lapped teal and zinc plates, an I-beam, two pipes, banded together.
fn res_metal() -> Built {
    let mut a = Asm::default(); let sheet = |w: f32, d: f32, y: f32, yaw: f32, dx: f32, p: Pt| deck(&clip1(0.0, 0.0, w, d, 0.006, 0.040), &[], 0.013, 0.003).ry(yaw).at(vec3(dx, y, 0.0)).pt(p);
    for x in [-0.130, 0.130] { a.add(bx(0.044, 0.030, 0.250, 0.005, x, 0.015, 0.0).pt(TIMBER.hue(0x80573A))); }
    a.add(sheet(0.450, 0.270, 0.0375, 0.0, 0.0, ZINC)); a.add(sheet(0.440, 0.262, 0.0515, 0.03, -0.008, TEAL_M)); a.add(sheet(0.445, 0.266, 0.0655, -0.025, 0.006, ZINC)); a.add(sheet(0.430, 0.262, 0.0795, 0.015, 0.0, TEAL_M));
    let top = 0.086; let (bw, bh, t) = (0.088, 0.092, 0.013); let i = pts(&[(-bw * 0.5, 0.0), (bw * 0.5, 0.0), (bw * 0.5, t), (t * 0.5, t + 0.006), (t * 0.5, bh - t - 0.006), (bw * 0.5, bh - t), (bw * 0.5, bh), (-bw * 0.5, bh), (-bw * 0.5, bh - t), (-t * 0.5, bh - t - 0.006), (-t * 0.5, t + 0.006), (-bw * 0.5, t)]);
    a.add(slab(&i, &[], 0.490, 0.003).ry(FRAC_PI_2).at(vec3(0.0, top, 0.052)).pt(ORANGE.hue(0xC95F3C)));
    for (y, z, l) in [(top + 0.030, -0.030f32, 0.44f32), (top + 0.030, -0.092, 0.47)] { a.add(turn(&[(0.0, 0.010), (0.022, 0.010), (0.022, 0.0), (0.030, 0.0), (0.030, l), (0.022, l), (0.022, l - 0.010), (0.0, l - 0.010)], 0.002, 12).right().at(vec3(-l * 0.5 + 0.01, y, z)).pt(STEEL_LT)); a.add(rod(0.0215, l - 0.018, 0.0, 12).right().at(vec3(-l * 0.5 + 0.019, y, z)).pt(VOID)); }
    for x in [-0.110, 0.120] { let s = [vec3(x, 0.030, -0.140), vec3(x, 0.090, -0.139), vec3(x, 0.122, -0.128), vec3(x, 0.148, -0.098), vec3(x, 0.166, -0.030), vec3(x, 0.181, 0.012), vec3(x, 0.181, 0.092), vec3(x, 0.172, 0.103), vec3(x, 0.090, 0.139), vec3(x, 0.030, 0.140)]; a.add(ribbon(&s, Vec3::X, 0.026, 0.004).pt(STEEL_DK)); a.add(bx(0.036, 0.012, 0.030, 0.003, x, 0.184, 0.052).pt(BRASS)); }
    (a.done(0.26, 0.10, true), vec![])
}
const TEAL_M: Pt = pt(Mat::MetalPainted, 0x2F9296, 0.4);

// ---------- backpacks ----------
/// Quilted back panel and short strap roots, common to all packs. `y0..y1` = pad span.
fn harness(a: &mut Asm, w: f32, y0: f32, y1: f32, pad: Pt, strap: Pt) {
    let n = 3; let h = (y1 - y0) / n as f32; for i in 0..n { a.add(slab(&rrect(0.0, y0 + h * (i as f32 + 0.5), w, h - 0.010, 0.018, 2), &[], 0.026, 0.008).at(Vec3::Z * 0.006).pt(pad)); }
    for x in [-0.072f32, 0.072] { a.add(ribbon(&[vec3(x, y1 - 0.055, 0.004), vec3(x, y1 - 0.006, 0.006), vec3(x * 1.01, y1 + 0.010, -0.002), vec3(x * 1.02, y1 + 0.013, -0.012), vec3(x * 1.03, y1 + 0.009, -0.024)], Vec3::X, 0.044, 0.010).pt(strap)); a.add(ribbon(&[vec3(x.signum() * (w * 0.5 - 0.020), y0 + 0.032, 0.008), vec3(x.signum() * (w * 0.5 + 0.006), y0 + 0.024, 0.002), vec3(x.signum() * (w * 0.5 + 0.018), y0 + 0.018, -0.018)], Vec3::Y, 0.026, 0.008).pt(strap)); }
}
/// Ranger roll-top: teal tide bag, rolled mouth with end buckles, flapped pocket, striped bedroll underneath.
fn backpack_a() -> Built {
    let mut a = Asm::default(); harness(&mut a, 0.230, -0.240, 0.050, WEB, WEB);
    let st: [(f32, f32, f32, f32); 9] = [(-0.258, 0.118, 0.030, 0.130), (-0.248, 0.140, 0.016, 0.160), (-0.190, 0.152, 0.012, 0.182), (-0.110, 0.154, 0.012, 0.186), (-0.030, 0.148, 0.012, 0.176), (0.030, 0.142, 0.014, 0.156), (0.064, 0.140, 0.030, 0.124), (0.084, 0.140, 0.048, 0.096), (0.100, 0.140, 0.056, 0.086)];
    let rings: Vec<Vec<Vec3>> = st.iter().map(|(y, w, z0, z1)| ring(vec3(0.0, *y, (z0 + z1) * 0.5), Vec3::X * *w, Vec3::Z * (z1 - z0) * 0.5, 3.6, 28)).collect(); a.add(skin(&rings, 60.0).pt(TIDE));
    // rolled mouth: spiral-stepped roll with a sand stiffener lip
    a.add(turn(&[(0.0, 0.004), (0.012, 0.004), (0.012, 0.0), (0.022, 0.0), (0.022, 0.004), (0.031, 0.004), (0.031, 0.292), (0.022, 0.292), (0.022, 0.296), (0.012, 0.296), (0.012, 0.292), (0.0, 0.292)], 0.003, 16).right().at(vec3(-0.148, 0.105, 0.074)).pt(TIDE_DK));
    a.add(ribbon(&[vec3(0.0, 0.132, 0.052), vec3(0.0, 0.1385, 0.074), vec3(0.0, 0.128, 0.101), vec3(0.0, 0.106, 0.1085), vec3(0.0, 0.088, 0.106)], Vec3::X, 0.262, 0.005).pt(CANVAS));
    // compression straps from the roll down both sides, tinted buckles
    for x in [-1.0f32, 1.0] { a.add(ribbon(&[vec3(x * 0.151, 0.108, 0.074), vec3(x * 0.156, 0.070, 0.080), vec3(x * 0.153, 0.0, 0.090), vec3(x * 0.159, -0.090, 0.098), vec3(x * 0.157, -0.170, 0.098), vec3(x * 0.146, -0.242, 0.096)], Vec3::Z, 0.028, 0.006).pt(WEB)); a.add(buckle(0.042, 0.040, 0.014).ry(FRAC_PI_2).at(vec3(x * 0.158, 0.010, 0.089)).pt(ACCENT)); }
    // front pocket with flap
    a.add(slab(&rrect(0.0, -0.150, 0.216, 0.138, 0.024, 3), &[], 0.052, 0.012).at(Vec3::Z * 0.190).pt(TIDE)); a.add(slab(&rnd(&[(-0.114, -0.150, 0.014), (0.0, -0.166, 0.030), (0.114, -0.150, 0.014), (0.112, -0.074, 0.018), (-0.112, -0.074, 0.018)], 3), &[], 0.062, 0.010).at(Vec3::Z * 0.189).pt(CANVAS));
    a.add(bx(0.026, 0.092, 0.006, 0.002, 0.0, -0.140, 0.2215).pt(WEB)); a.add(buckle(0.042, 0.034, 0.012).at(vec3(0.0, -0.166, 0.226)).pt(ACCENT));
    // two vertical web runs over the upper face
    for x in [-0.076, 0.076] { a.add(ribbon(&[vec3(x, 0.088, 0.106), vec3(x, 0.060, 0.132), vec3(x, 0.028, 0.160), vec3(x, -0.030, 0.1795), vec3(x, -0.080, 0.188)], Vec3::X, 0.022, 0.005).pt(CANVAS)); }
    // bedroll: 3:1:1 stripes, stepped spiral ends, two straps
    let (by, bz, r) = (-0.306, 0.112, 0.052); let mut x = -0.172; for (w, p) in [(0.012f32, CREAM_F), (0.075, CORAL_F), (0.025, CREAM_F), (0.025, INK_F), (0.195, CREAM_F), (0.012, CREAM_F)] { a.add(rod(r, w, 0.0, 18).right().at(vec3(x, by, bz)).pt(p)); x += w; }
    for s in [-1.0f32, 1.0] { a.add(turn(&[(0.0, 0.0), (0.014, 0.0), (0.014, -0.003), (0.026, -0.003), (0.026, 0.0), (0.038, 0.0), (0.038, -0.003), (0.048, -0.003), (0.0515, 0.002), (0.0, 0.002)], 0.0, 18).rz(if s < 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 }).at(vec3(s * 0.1715, by, bz)).pt(GAUZE_DK)); }
    for x in [-0.052, 0.078] { a.add(band(r + 0.0035, 0.024, 0.001, 18).right().at(vec3(x, by, bz)).pt(WEB)); a.add(buckle(0.034, 0.028, 0.010).at(vec3(x, by + 0.004, bz + r + 0.0045)).pt(STEEL_LT)); }
    (a.done(0.13, 0.09, false), vec![])
}
/// Surveyor's hard case: cream shell with one clipped shoulder, coral plate, bubble level, and a banded chart tube standing proud.
fn backpack_b() -> Built {
    let mut a = Asm::default(); harness(&mut a, 0.200, -0.320, 0.030, INK, INK); let cx = -0.034; let sh = |g: f32| { let mut p = clip1(-cx, -0.140, 0.264 + g * 2.0, 0.400 + g * 2.0, 0.026 + g, 0.074 + g * 0.6); for q in &mut p { q.x = -q.x } p.reverse(); p };
    a.add(slab(&sh(0.0), &[], 0.070, 0.010).at(Vec3::Z * 0.053).pt(INK)); a.add(slab(&sh(-0.005), &[], 0.016, 0.0).at(Vec3::Z * 0.092).pt(CHAR)); a.add(slab(&sh(0.0), &[], 0.090, 0.018).at(Vec3::Z * 0.143).pt(ENAMEL)); a.add(slab(&sh(-0.026), &[], 0.012, 0.004).at(Vec3::Z * 0.190).pt(ENAMEL.hue(0xDCCBA6)));
    // coral lot plate with the stakes, level vial above, ribs below
    a.add(slab(&clip1(cx, -0.170, 0.150, 0.118, 0.008, 0.028), &[], 0.008, 0.002).at(Vec3::Z * 0.198).pt(CORAL_M)); a.add(stakes(0.080, 0.005).at(vec3(cx, -0.210, 0.2025)).pt(ENAMEL));
    a.add(slab(&rrect(cx, -0.052, 0.124, 0.036, 0.014, 3), &[], 0.012, 0.003).at(Vec3::Z * 0.198).pt(BRASS)); a.add(rod(0.0105, 0.090, 0.004, 12).right().at(vec3(cx - 0.045, -0.052, 0.202)).pt(pt(Mat::Plastic, 0xB9DE5A, 0.0))); for x in [-0.016, 0.016] { a.add(band(0.0118, 0.003, 0.0, 12).right().at(vec3(cx + x, -0.052, 0.202)).pt(INK)); }
    for i in 0..3 { a.add(bx(0.190, 0.010, 0.008, 0.003, cx, -0.258 - 0.020 * i as f32, 0.197).pt(ENAMEL)); }
    // latches on the free side, feet, carry handle
    for y in [-0.070, -0.250] { a.add(bx(0.014, 0.046, 0.056, 0.003, cx - 0.134, y, 0.095).pt(BRASS)); a.add(bx(0.010, 0.018, 0.030, 0.002, cx - 0.142, y - 0.006, 0.100).pt(STEEL_DK)); } for x in [-0.090, 0.060] { a.add(bx(0.044, 0.016, 0.130, 0.004, cx + x, -0.344, 0.110).pt(RUBBER)); }
    a.add(cable(&[vec3(-0.040, 0.052, 0.080), vec3(-0.036, 0.082, 0.080), vec3(-0.010, 0.090, 0.080), vec3(0.030, 0.090, 0.080), vec3(0.056, 0.082, 0.080), vec3(0.060, 0.052, 0.080)], 0.0085, 8).pt(INK));
    // chart tube
    let (tx, tz, r) = (0.140, 0.118, 0.036); a.add(rod(r, 0.420, 0.003, 18).at(vec3(tx, -0.322, tz)).pt(TIMBER.hue(0xB98453))); for (y, h, p) in [(0.040f32, 0.066f32, CORAL_M), (-0.004, 0.022, ENAMEL), (-0.026, 0.022, INK)] { a.add(band(r + 0.0015, h, 0.0006, 18).at(vec3(tx, y, tz)).pt(p)); }
    a.add(turn(&[(0.0, 0.0), (0.040, 0.0), (0.040, 0.042), (0.028, 0.054), (0.0, 0.054)], 0.003, 18).at(vec3(tx, 0.084, tz)).pt(ACCENT)); a.add(turn(&[(0.0, 0.0), (0.034, 0.0), (0.040, 0.010), (0.040, 0.034), (0.0, 0.034)], 0.003, 18).at(vec3(tx, -0.350, tz)).pt(INK));
    for y in [-0.090, -0.260] { a.add(band(r + 0.006, 0.028, 0.002, 18).at(vec3(tx, y, tz)).pt(INK)); a.add(bx(0.030, 0.028, 0.050, 0.003, 0.104, y, tz).pt(INK)); a.add(bx(0.018, 0.020, 0.012, 0.003, tx + 0.004, y, tz + r + 0.008).pt(BRASS)); }
    (a.done(0.20, 0.09, false), vec![])
}
/// Salvager's frame: bent steel ladder, ribbed amber creel, coiled rope, glowing lantern and tarp on the top shelf.
fn backpack_c() -> Built {
    let mut a = Asm::default(); harness(&mut a, 0.190, -0.250, 0.020, WEB, WEB); let fz = 0.034;
    a.add(cable(&[vec3(-0.128, -0.345, fz), vec3(-0.128, -0.200, fz), vec3(-0.128, 0.040, fz), vec3(-0.108, 0.112, fz), vec3(-0.060, 0.128, fz), vec3(0.060, 0.128, fz), vec3(0.108, 0.112, fz), vec3(0.128, 0.040, fz), vec3(0.128, -0.200, fz), vec3(0.128, -0.345, fz)], 0.0095, 6).pt(STEEL_LT)); for y in [-0.300, 0.010] { a.add(rod(0.0075, 0.256, 0.0, 8).right().at(vec3(-0.128, y, fz)).pt(STEEL)); }
    for x in [-0.128, 0.128] { a.add(rod(0.0125, 0.030, 0.002, 10).at(vec3(x, -0.356, fz)).pt(RUBBER)); }
    // creel
    let rg = |y: f32, w: f32, d: f32| ring(vec3(0.0, y, 0.042 + d), Vec3::X * w, Vec3::Z * d, 4.0, 16); a.add(skin(&[rg(-0.288, 0.128, 0.064), rg(-0.280, 0.138, 0.070), rg(-0.160, 0.148, 0.077), rg(-0.036, 0.152, 0.080)], 50.0).pt(MUSTARD)); for (y, g) in [(-0.262f32, 0.143f32), (-0.216, 0.147), (-0.170, 0.151), (-0.124, 0.153), (-0.078, 0.155)] { let d = 0.073 + (y + 0.262) * 0.04; a.add(skin(&[rg(y - 0.009, g - 0.004, d - 0.002), rg(y - 0.005, g, d + 0.0015), rg(y + 0.005, g, d + 0.0015), rg(y + 0.009, g - 0.004, d - 0.002)], 40.0).pt(MUSTARD.hue(0xC8892A))); }
    a.add(skin(&[rg(-0.040, 0.156, 0.083), rg(-0.034, 0.160, 0.086), rg(-0.014, 0.160, 0.086), rg(-0.004, 0.148, 0.080)], 40.0).pt(INK)); a.add(bx(0.050, 0.044, 0.012, 0.003, 0.0, -0.034, 0.215).pt(ACCENT)); a.add(bx(0.024, 0.016, 0.008, 0.002, 0.0, -0.044, 0.222).pt(BRASS));
    // rope: long uneven loops hung from a peg, gathered by a whipped neck, one loose tail
    let lp = |w: f32, h: f32, dx: f32, z: f32, lean: f32| -> Vec<Vec3> { (0..=16).map(|i| { let t = i as f32 / 16.0 * TAU; let y = t.cos(); let k = 0.42 + 0.58 * ((1.0 - y) * 0.5).powf(0.7); vec3(dx + t.sin() * w * k + lean * (y - 1.0) * h, -0.078 + (y - 1.0) * h, z + 0.004 * (t * 2.0).sin()) }).collect() };
    for (w, h, dx, z, lean) in [(0.066f32, 0.088f32, 0.0f32, 0.216f32, 0.05f32), (0.054, 0.080, -0.003, 0.229, -0.05), (0.043, 0.069, 0.004, 0.217, 0.0), (0.060, 0.094, 0.003, 0.235, -0.02)] { a.add(tube(&lp(w, h, dx, z, lean), &[0.0088], 6).pt(ROPE)); }
    for i in 0..4 { a.add(band(0.026, 0.0105, 0.003, 10).rz(0.10).scaled(vec3(1.25, 1.0, 0.85)).at(vec3(0.0, -0.092 - 0.0105 * i as f32, 0.224)).pt(ROPE.hue(if i % 2 == 0 { 0xD9BE88 } else { 0xE8D3A4 }))); }
    a.add(tube(&spline(&[vec3(0.020, -0.128, 0.238), vec3(0.036, -0.160, 0.246), vec3(0.030, -0.205, 0.246), vec3(0.040, -0.232, 0.240)], 3), &[0.0080], 6).pt(ROPE)); a.add(rod(0.0105, 0.016, 0.002, 8).at(vec3(0.0405, -0.247, 0.240)).pt(CORAL_M)); a.add(rod(0.0085, 0.052, 0.002, 8).rx(FRAC_PI_2).at(vec3(0.0, -0.078, 0.196)).pt(STEEL_DK));
    // shelf load: tarp roll left, lantern right
    a.add(rod(0.036, 0.158, 0.006, 16).right().at(vec3(-0.150, 0.033, 0.112)).pt(TIDE)); for x in [-0.118, -0.036] { a.add(band(0.0385, 0.018, 0.001, 16).right().at(vec3(x, 0.033, 0.112)).pt(CANVAS)); }
    let l = vec3(0.078, -0.004, 0.120); let lan = |p: &[(f32, f32)], b: f32| turn(p, b, 12).at(l); a.add(lan(&[(0.0, 0.0), (0.040, 0.0), (0.040, 0.016), (0.030, 0.024), (0.0, 0.024)], 0.002).pt(CHAR)); a.add(lan(&[(0.0, 0.022), (0.025, 0.022), (0.029, 0.046), (0.025, 0.074), (0.0, 0.074)], 0.0).pt(AMBER.glow(80))); a.add(lan(&[(0.0, 0.072), (0.034, 0.072), (0.034, 0.080), (0.020, 0.094), (0.014, 0.102), (0.0, 0.102)], 0.002).pt(CORAL_M));
    for i in 0..4 { a.add(rod(0.0034, 0.054, 0.0, 6).at(vec3(0.032, 0.020, 0.0)).ry(i as f32 * FRAC_PI_2 + 0.785).at(l).pt(CHAR)); } a.add(cable(&[l + vec3(-0.032, 0.080, 0.0), l + vec3(-0.030, 0.108, 0.0), l + vec3(0.0, 0.130, 0.0), l + vec3(0.030, 0.108, 0.0), l + vec3(0.032, 0.080, 0.0)], 0.0036, 6).pt(STEEL));
    (a.done(0.20, 0.09, false), vec![])
}
