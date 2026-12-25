//! Consumables, ammo and resource pickups, build plan, grenade, rocket, backpacks.
//! Shared motifs from the art bible: one clipped corner on made things, unequal 3:1:1 ranging bands, the four-stake mark.
//! Held items keep the right palm at the origin; pickups stand on y = 0; packs grow from the upper back towards +Z.
use crate::style::*;
use crate::tk::*;
use crate::{Built, Entry};
use pal_core::mesh::tube;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub fn list() -> Vec<Entry> { vec![
    ("gear/grenade", crate::stores::frag), ("gear/bandage", crate::aid::bandage), ("gear/medkit", crate::aid::medkit), ("gear/shield_small", crate::cells::small), ("gear/shield_big", crate::cells::big), ("gear/build_plan", crate::stores::plan),
    ("gear/ammo_light", crate::ammo::light), ("gear/ammo_medium", crate::ammo::medium), ("gear/ammo_heavy", crate::ammo::heavy), ("gear/ammo_shells", crate::ammo::shells), ("gear/ammo_rockets", crate::ammo::rockets),
    ("gear/res_wood", crate::stores::wood), ("gear/res_brick", crate::stores::brick), ("gear/res_metal", crate::stores::metal), ("gear/rocket", rocket),
    ("gear/backpack_a", backpack_a), ("gear/backpack_b", backpack_b), ("gear/backpack_c", backpack_c),
] }

/// Painted items bring their own steps, which start with the finished model.
pub fn chain(name: &str) -> Option<Vec<(MeshData, f32)>> { Some(match name { "gear/medkit" => crate::aid::medkit_lods(), "gear/bandage" => crate::aid::bandage_lods(), "gear/shield_small" => crate::cells::small_lods(), "gear/shield_big" => crate::cells::big_lods(), "gear/ammo_light" => crate::ammo::light_lods(), "gear/ammo_medium" => crate::ammo::medium_lods(), "gear/ammo_heavy" => crate::ammo::heavy_lods(), "gear/ammo_shells" => crate::ammo::shells_lods(), "gear/ammo_rockets" => crate::ammo::rockets_lods(), "gear/res_wood" => crate::stores::wood_lods(), "gear/res_brick" => crate::stores::brick_lods(), "gear/res_metal" => crate::stores::metal_lods(), "gear/build_plan" => crate::stores::plan_lods(), "gear/grenade" => crate::stores::frag_lods(), _ => return None }) } // chains

// ---------- local paint (candidates for style.rs) ----------
const ENAMEL: Pt = pt(Mat::MetalPainted, 0xF1E7D0, 0.35);
const CORAL_M: Pt = pt(Mat::MetalPainted, 0xEE6345, 0.34);
const INK: Pt = pt(Mat::GunPolymer, 0x2A3757, 0.26);
const GAUZE_DK: Pt = pt(Mat::Fabric, 0xD5C8AC, 0.2);
const TIDE: Pt = pt(Mat::Fabric, 0x2F9396, 0.24);
const TIDE_DK: Pt = pt(Mat::Fabric, 0x1F6A73, 0.2);
const CANVAS: Pt = pt(Mat::Fabric, 0xD9BE8E, 0.3);
const CREAM_F: Pt = pt(Mat::Fabric, 0xF0E4CB, 0.3);
const CORAL_F: Pt = pt(Mat::Fabric, 0xEA6446, 0.25);
const INK_F: Pt = pt(Mat::Fabric, 0x2A3757, 0.2);
const WEB: Pt = pt(Mat::Fabric, 0x333C4A, 0.2);
const ROPE: Pt = pt(Mat::Knit, 0xE8D3A4, 0.2);
const TIMBER: Pt = pt(Mat::WoodPainted, 0xC79557, 0.3);

// ---------- local shapes ----------
fn bx(w: f32, h: f32, d: f32, b: f32, x: f32, y: f32, z: f32) -> MeshData { block(w, h, d, b).at(vec3(x, y, z)) }
/// Rounded rectangle losing its (+x, +y) corner: the house signature.
pub(crate) fn clip1(cx: f32, cy: f32, w: f32, h: f32, r: f32, c: f32) -> Vec<Vec2> { let (a, b) = (w * 0.5, h * 0.5); rnd(&[(cx - a, cy - b, r), (cx + a, cy - b, r), (cx + a, cy + b - c, r * 0.5), (cx + a - c, cy + b, r * 0.5), (cx - a, cy + b, r)], 2) }
/// Flat webbing swept along a path; `side` is the width direction.
pub(crate) fn ribbon(p: &[Vec3], side: Vec3, w: f32, t: f32) -> MeshData {
    let n = p.len(); let r: Vec<Vec<Vec3>> = (0..n).map(|i| { let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y); let s = (side - d * side.dot(d)).normalize_or(Vec3::X) * w * 0.5; let u = s.cross(d).normalize_or(Vec3::Z) * t * 0.5; vec![p[i] + s + u, p[i] - s + u, p[i] - s - u, p[i] + s - u] }).collect();
    skin(&r, 40.0)
}
/// Band around a cylinder about +Y, centred on y = 0. Solid: the inside is always buried in what it wraps.
fn band(r: f32, h: f32, b: f32, segs: u32) -> MeshData { turn(&[(0.0, -h * 0.5), (r, -h * 0.5), (r, h * 0.5), (0.0, h * 0.5)], b, segs) }
/// Webbing buckle facing +Z.
fn buckle(w: f32, h: f32, t: f32) -> MeshData { slab(&rrect(0.0, 0.0, w, h, h * 0.18, 1), &[rrect(0.0, 0.0, w * 0.62, h * 0.42, h * 0.06, 1)], t, t * 0.22) }
/// Four stakes 5:7:4:6 with alternating raked tops and one rail, `h` tall, lying in XY.
fn stakes(h: f32, t: f32) -> MeshData {
    let mut m = MeshData::new(); let w = h * 0.15; for (i, k) in [5.0f32, 7.0, 4.0, 6.0].iter().enumerate() { let x = (i as f32 - 1.5) * h * 0.27; let y = h * k / 7.0; let (l, r) = if i % 2 == 0 { (y, y - w) } else { (y - w, y) }; m.append(&slab(&pts(&[(x - w * 0.5, 0.0), (x + w * 0.5, 0.0), (x + w * 0.5, r), (x - w * 0.5, l)]), &[], t, 0.0)); }
    m.append(&block(h * 1.08, h * 0.11, t * 0.7, 0.0).at(vec3(0.0, h * 0.4, 0.0))); m
}
/// Thin drawn line in XY.
pub(crate) fn line(a: Vec2, b: Vec2, w: f32) -> MeshData { let d = (b - a).normalize_or_zero(); let s = d.perp() * w * 0.5; let e = d * w * 0.5; slab(&[a - e - s, b + e - s, b + e + s, a - e + s], &[], 0.0014, 0.0) }
/// Open-topped box standing on y0: walls and floor.
pub(crate) fn tub(w: f32, d: f32, h: f32, t: f32, y0: f32, b: f32, r: f32) -> MeshData { deck(&rrect(0.0, 0.0, w, d, r, 2), &[rrect(0.0, 0.0, w - t * 2.0, d - t * 2.0, (r - t).max(0.002), 1)], h, b.min(t * 0.36)).at(vec3(0.0, y0 + h * 0.5, 0.0)).with(deck(&rrect(0.0, 0.0, w - t * 1.4, d - t * 1.4, r * 0.7, 1), &[], t, 0.0).at(vec3(0.0, y0 + t * 0.6, 0.0))) }
pub(crate) fn poly_prism(n: u32, r: f32, h: f32, b: f32, round: f32) -> MeshData { let p: Vec<(f32, f32, f32)> = ngon(0.0, 0.0, r, n, 0.5).iter().map(|q| (q.x, q.y, round)).collect(); deck(&rnd(&p, 1), &[], h, b) }

// ---------- rocket ----------
fn rocket() -> Built { crate::guns::rocket_launcher::flying() }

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
