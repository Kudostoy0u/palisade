//! Props that only region `lantern` uses (Lanternmouth, the lantern quarter). Registered as `lantern/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
//! Exceptions: walls, stilts, stair, bridge leaf: y = 0 is the walking level at the top, the rest hangs below. `fan`: origin at the mast's foot.
use crate::clutter::{p, px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::PI;

const PLASTER: S = s(Mat::Plaster, 0xE6D9BE);
const WOOD: S = s(Mat::WoodPainted, 0x5A4236);
const DECK: S = s(Mat::WoodRough, 0x8A6E56);
const TILE: S = s(Mat::RoofTile, 0x3F8F7C);
const RIDGE: S = s(Mat::Concrete, 0x2F6E63);
const PERS: S = s(Mat::Flat, 0xE0682C);
const STONE: S = s(Mat::Concrete, 0x8E8F8A);
const FLAG: S = s(Mat::Concrete, 0x737A7C);
const SLATE: S = s(Mat::Concrete, 0x5F6A77);
const WEED: S = s(Mat::Concrete, 0x5A6B5E);
const IRON: S = s(Mat::MetalPainted, 0x343B49);
const ROPE: S = s(Mat::Fabric, 0xD8C6A0);
const GLAZE: S = s(Mat::Flat, 0x3A8472);

/// Middle of the wheel on the mast, measured from the mast's foot, and its radius.
const HUB: Vec3 = vec3(0.0, 32.0, -0.85);
const WHEEL: f32 = 3.4;
/// House ends of the twelve lines, measured from the mast's foot (560, 4, 0): x, y, z, sag at mid-span, length of the post below. Each stands on its house's ridge or on a pole in its yard.
/// 1 Kettle, 2 Night Kitchen, 3 Moon Garden, 4 Net Loft, 5 Ice Hall, 6 Paper Yard, 7 Apothecary, 8 Water-keeper, 9 Boat in the Well, 10 Table, 11 Captains' Row, 12 the slack one.
const LINES: [(f32, f32, f32, f32, f32); 12] = [(0.0, 21.0, -75.0, 2.2, 2.3), (-55.0, 14.0, -80.0, 1.0, 3.3), (-45.0, 8.0, -40.0, 1.6, 8.2), (-48.0, 13.0, -15.0, 1.4, 2.3), (57.5, 17.1, -27.5, 1.6, 2.3), (112.0, 10.0, -88.0, 3.0, 10.25), (45.0, 13.0, -100.0, 2.4, 2.3), (-30.0, 21.3, -140.0, 3.2, 2.6), (25.0, 13.2, -17.5, 0.7, 2.3), (50.0, 13.0, -80.0, 1.8, 2.3), (-15.0, 30.2, -170.0, 4.6, 2.5), (-15.0, 13.4, -100.0, 5.4, 2.7)];

fn wire(a: Vec3, b: Vec3, sag: f32, t: f32) -> Vec3 { a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t) }
/// A paper lantern shaped like a net float: hangs from y = 0 downwards.
fn float_lamp(segs: u32, rings: usize, sz: f32, body: [u8; 3]) -> MeshData {
    let prof: Vec<Vec2> = (0..=rings).map(|i| { let a = i as f32 / rings as f32; vec2((0.17 + 0.27 * (a * PI).sin().max(0.0).powf(0.75)) * sz, (-1.02 + 0.86 * a) * sz) }).collect();
    let mut m = lathe(&prof, segs).paint(Mat::Flat, body);
    for (y, r, caps) in [(-1.09f32, 0.19f32, 1), (-0.18, 0.2, 2)] { m.append(&cyl(r * sz, r * sz, 0.09 * sz, segs, 0.0, caps).at(vec3(0.0, y * sz, 0.0)).paint(Mat::Flat, [70, 52, 44])); }
    m
}

fn mast(k: &mut K) {
    k.jit = 0.03; let hi = k.hi();
    // stepped plinth in slate and pale stone; every step can be climbed
    for (i, (w, h)) in [(5.6f32, 0.4f32), (4.6, 0.8), (3.6, 1.2)].into_iter().enumerate() { k.b(vec3(0.0, h - 0.2, 0.0), vec3(w, 0.4, w), 0.05, if i == 1 { SLATE } else { STONE }); k.sb(vec3(0.0, h * 0.5, 0.0), vec3(w, h, w)) }
    // four raking knees
    k.around(4, |k, _| k.at(ry(PI * 0.25), |k| { k.beam(vec3(0.0, 1.15, -2.05), vec3(0.0, 5.6, -0.42), 0.34, 0.42, 0.04, WOOD); if hi { k.beam(vec3(0.0, 2.3, -1.6), vec3(0.0, 2.3, -0.5), 0.2, 0.26, 0.02, WOOD.k(0.9)); k.bolt(vec3(0.0, 2.3, -1.84), -Vec3::Z, 0.06, IRON) } }));
    // lower mast, banded like a ranging pole high above the heads
    k.lathe(Vec3::ZERO, &[(0.66, 1.1), (0.64, 6.0), (0.57, 14.0), (0.48, 24.4), (0.0, 24.4)], 16, WOOD.k(1.12)); k.sc(vec3(0.0, 1.0, 0.0), 0.62, 24.0);
    k.bands(vec3(0.0, 8.0, 0.0), vec3(0.0, 16.0, 0.0), 0.66, 16);
    for y in [6.4f32, 7.6, 16.4, 18.2, 20.0] { k.c(vec3(0.0, y, 0.0), 0.7 - y * 0.004, 0.7 - y * 0.004, 0.2, 16, 0.02, IRON) }
    // lamplighter's platform at the doubling
    let y = 21.6; k.b(vec3(0.0, y, -0.4), vec3(3.4, 0.16, 3.6), 0.03, DECK); for x in [-0.75f32, 0.75] { k.b(vec3(x, y - 0.24, -0.4), vec3(0.24, 0.34, 4.2), 0.03, WOOD) } k.sb(vec3(0.0, y, -0.4), vec3(3.4, 0.2, 3.6));
    let c = [(-1.6f32, -2.1f32), (1.6, -2.1), (1.6, 1.3), (-1.6, 1.3)]; for i in 0..4 { let (a, b) = (c[i], c[(i + 1) % 4]); k.rod(vec3(a.0, y, a.1), vec3(a.0, y + 1.1, a.1), 0.05, 6, WOOD); for h in [0.55f32, 1.08] { k.rod(vec3(a.0, y + h, a.1), vec3(b.0, y + h, b.1), 0.035, 5, WOOD) } }
    // topmast in front of it, held by two caps
    k.lathe(vec3(0.0, 0.0, HUB.z), &[(0.0, 19.4), (0.36, 19.4), (0.34, 26.0), (0.24, 35.2), (0.0, 35.2)], 12, WOOD.k(1.2)); for y in [20.0f32, 23.6] { k.b(vec3(0.0, y, -0.42), vec3(1.35, 0.4, 2.1), 0.05, IRON) }
    // the wheel: rim, six spokes, twelve sheaves, stays, and a small tiled cap that keeps the rain off
    k.at(t(HUB.x, HUB.y, HUB.z), |k| {
        k.ring(Vec3::ZERO, WHEEL, 0.17, 36, WOOD); k.ring(Vec3::Y * 0.2, WHEEL + 0.02, 0.07, 36, IRON);
        k.around(6, |k, _| { k.beam(vec3(0.0, 0.0, -0.2), vec3(0.0, 0.0, -WHEEL), 0.17, 0.22, 0.02, WOOD); k.rod(vec3(0.0, 0.08, -WHEEL + 0.1), vec3(0.0, 2.5, -0.2), 0.035, 5, IRON) });
        for (x, _, z, ..) in LINES { let d = vec3(x, 0.0, z - HUB.z).normalize_or(-Vec3::Z); let c = d * (WHEEL + 0.18); if hi { k.at(Mat4::from_translation(c) * ry((-d.x).atan2(-d.z)), |k| { k.b(vec3(0.0, -0.1, 0.0), vec3(0.14, 0.42, 0.34), 0.03, WOOD.k(0.8)); k.rod(vec3(-0.1, -0.1, 0.0), vec3(0.1, -0.1, 0.0), 0.12, 10, IRON) }) }
            k.rod(c - d * 0.7 - Vec3::Y * 0.1, c - d * 0.7 - Vec3::Y * 0.62, 0.03, 4, IRON) }
        k.lathe(vec3(0.0, 2.35, 0.0), &[(0.0, 0.1), (1.5, 0.12), (1.52, 0.2), (0.95, 0.42), (0.42, 0.86), (0.12, 1.35), (0.0, 1.4)], 12, TILE); k.rod(vec3(0.0, 3.6, 0.0), vec3(0.0, 4.6, 0.0), 0.05, 6, IRON);
        // vane with one clipped corner
        k.ex(&[vec2(0.06, 0.0), vec2(1.7, 0.0), vec2(1.7, 0.4), vec2(1.4, 0.72), vec2(0.06, 0.72)], 0.05, 0.0, t(0.0, 3.85, 0.0), CREAM) });
    k.around(4, |k, _| k.at(ry(PI * 0.25), |k| k.rod(vec3(0.0, 1.2, -2.2), vec3(0.0, 21.4, -0.5), 0.03, 4, ROPE)));
    // belaying rail with twelve pins and twelve painted tallies; the last one is bare wood and hangs upside down
    k.b(vec3(0.0, 2.05, -1.72), vec3(3.5, 0.14, 0.24), 0.02, WOOD); for x in [-1.62f32, 1.62] { k.b(vec3(x, 1.6, -1.72), vec3(0.16, 0.85, 0.18), 0.02, WOOD) } k.sb(vec3(0.0, 1.65, -1.72), vec3(3.5, 0.95, 0.24));
    if hi { for i in 0..12 { let x = -1.5 + i as f32 * 0.2727; k.c(vec3(x, 1.86, -1.72), 0.022, 0.03, 0.44, 6, 0.0, IRON); let last = i == 11; k.ex(&clipped(0.2, 0.28, 0.06), 0.02, 0.004, t(x, 1.72, -1.86) * rz(if last { PI } else { 0.0 }), if last { WOOD.k(0.8) } else { s(Mat::WoodPainted, TALLY[i % 6]) }) } for i in 0..4 { k.ring(vec3(-1.2 + i as f32 * 0.8, 1.42 - 0.05 * i as f32, -1.66), 0.17, 0.035, 12, ROPE) } }
}
/// House tallies are plain painted tags, told apart by colour alone: small line marks in a row read as invented letters from a few metres off.
const TALLY: [u32; 6] = [0x3F8F7C, 0xE6D9BE, 0x4C5F86, 0xE3A44C, 0xC4593A, 0xB9CDBF];

/// The floats of all twelve lines in one mesh, the ropes and posts that carry them in another: one sight, seen whole or not at all. Apart because long slanting ropes make the shading bake of the floats three times as slow.
/// No colliders: it hangs above the roofs.
fn fan(k: &mut K) { lines(k, true) }
fn fan_lines(k: &mut K) { lines(k, false) }
fn lines(k: &mut K, floats: bool) {
    let (seg, rings) = match k.lod { 0 => (8, 5), 1 => (5, 3), _ => (4, 2) }; let step = 5.0f32; let mut ropes = MeshData::new(); let mut posts = MeshData::new();
    for (i, (x, y, z, sag, post)) in LINES.into_iter().enumerate() { let slack = i == 11; let b = vec3(x, y, z); let d = vec3(b.x, 0.0, b.z - HUB.z).normalize_or(-Vec3::Z); let a = HUB + d * (WHEEL + 0.18) - Vec3::Y * 0.1; let len = a.distance(b); let n = if k.lod == 2 { 6 } else { 14 };
        // the carrying rope, and above it the running line on which a lit lantern travels; the slack one has lost its running line
        for (dy, r) in [(0.0f32, 0.045f32), (0.42, 0.03)] { if floats || dy > 0.0 && (slack || k.lod == 2) { continue } let pts: Vec<Vec3> = (0..=n).map(|j| { let t = j as f32 / n as f32; wire(a, b, sag, t) + Vec3::Y * dy }).collect(); ropes.append(&tube(&pts, &[r], 4)); }
        // hung by hand over the years: no two gaps and no two lanterns alike, three hooks empty
        if floats && !slack { let mut m = 4.0 + 1.5 * hash2(i as i32, 77, 3); let mut j = 0; while m < len - 3.0 { let t = m / len; let q = wire(a, b, sag, t); let (h1, h2) = (hash2(i as i32, j, 9), hash2(j, i as i32, 4)); m += step * (0.74 + 0.56 * hash2(i as i32 * 3, j, 6)); j += 1; if matches!((i, j), (1, 5) | (6, 8) | (9, 4)) { continue } let sw = Quat::from_rotation_x(0.16 * (h2 - 0.5)) * Quat::from_rotation_y(j as f32); k.raw(float_lamp(seg, rings, 0.8 + 0.4 * h2, mul_rgb(PERS.c, 0.84 + 0.28 * h1)).rot(sw).at(q)) } }
        // house end: a post with a bracket
        if floats { continue } posts.append(&cyl(0.12, 0.08, post + 0.4, 6, 0.0, 2).at(b - Vec3::Y * post)); posts.append(&cbox(vec3(0.16, 0.16, 0.9), 0.0, true).ry(d.x.atan2(d.z)).at(b - d * 0.2 + Vec3::Y * 0.1)); }
    if floats { return } k.raw(ropes.paint(Mat::Fabric, ROPE.k(0.8).c)); k.raw(posts.paint(Mat::WoodPainted, WOOD.c));
}

/// A house's own lantern: bamboo ribs, oiled paper, the family's tally below. Hangs from y = 1.45.
fn house_lantern(k: &mut K) {
    k.at(t(0.0, 1.38, 0.0), |k| { let hi = k.hi(); let n = if hi { 9 } else { 5 }; let r = |a: f32| 0.17 + 0.27 * (a * PI).sin().max(0.0).powf(0.75);
        k.lathe(Vec3::ZERO, &(0..=n).map(|i| { let a = i as f32 / n as f32; (r(a), -1.02 + 0.86 * a) }).collect::<Vec<_>>(), 16, PERS); if hi { for i in 1..n { let a = i as f32 / n as f32; k.ring(vec3(0.0, -1.02 + 0.86 * a, 0.0), r(a) + 0.004, 0.009, 12, PERS.k(0.72)) } }
        for y in [-1.1f32, -0.18] { k.c(vec3(0.0, y, 0.0), 0.2, 0.19, 0.1, 14, 0.015, WOOD) } k.rod(vec3(0.0, -0.1, 0.0), vec3(0.0, 0.07, 0.0), 0.015, 5, IRON); if hi { k.rod(vec3(0.0, -1.24, 0.0), vec3(0.0, -1.1, 0.0), 0.008, 4, ROPE); k.ex(&clipped(0.16, 0.2, 0.05), 0.015, 0.003, t(0.0, -1.27, 0.0), CREAM) } });
}

/// Flat-bottomed harbour boat, bow at -Z, water at y = 0. Hooped mat shelter amidships, one long scull over the stern. The gunwale takes the tint.
fn work_boat(k: &mut K) {
    k.jit = 0.04; let hi = k.hi(); let hull = s(Mat::WoodRough, 0x6B4E3C); let inner = s(Mat::WoodRough, 0xA98A66); let gw = s(Mat::WoodPainted, 0xF4F1EA).tint();
    let bm = |z: f32| keys(&[(-3.9, 0.5), (-2.6, 0.84), (0.0, 1.02), (2.4, 0.94), (3.8, 0.7)], z); let bt = |z: f32| keys(&[(-3.9, 0.5), (-2.4, -0.18), (0.0, -0.3), (2.4, -0.2), (3.8, 0.2)], z); let sh = |z: f32| keys(&[(-3.9, 1.22), (-2.0, 0.76), (0.0, 0.62), (2.2, 0.74), (3.8, 1.05)], z);
    let n = match k.lod { 0 => 16, 1 => 8, _ => 4 }; let zs = lin(-3.9, 3.8, n); let sec = |u: f32, z: f32, o: f32| { let (b, y0, y1) = (bm(z) - o, bt(z) + o, sh(z)); let c = b * 0.74; if u < 1.0 { vec3(lerp(-b, -c, u), lerp(y1, y0, u), z) } else if u < 2.0 { vec3(lerp(-c, c, u - 1.0), y0, z) } else { vec3(lerp(c, b, u - 2.0), lerp(y0, y1, u - 2.0), z) } };
    k.put(two_sided(grid(&[0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0], &zs, 30.0, |u, z| sec(u, z, 0.0))), hull); if k.lod < 2 { k.put(two_sided(grid(&[0.0, 1.0, 2.0, 3.0], &zs, 30.0, |u, z| sec(u, z, 0.07))), inner.k(0.9)) }
    for z in [-3.88f32, 3.78] { let (b, y0, y1) = (bm(z), bt(z), sh(z)); k.ex(&[vec2(-b, y1), vec2(-b * 0.74, y0), vec2(b * 0.74, y0), vec2(b, y1)], 0.1, 0.01, t(0.0, 0.0, z), hull.k(0.9)) }
    let m = if hi { 12 } else { 5 }; for sg in [-1.0f32, 1.0] { let g: Vec<Vec3> = (0..=m).map(|i| { let z = lerp(-3.95, 3.85, i as f32 / m as f32); vec3(sg * (bm(z) + 0.02), sh(z) + 0.03, z) }).collect(); for w in g.windows(2) { k.beam(w[0], w[1], 0.13, 0.09, 0.0, gw) } if hi { let g: Vec<Vec3> = (0..=m).map(|i| { let z = lerp(-3.7, 3.7, i as f32 / m as f32); sec(if sg < 0.0 { 0.42 } else { 2.58 }, z, 0.0) + Vec3::X * sg * 0.02 }).collect(); for w in g.windows(2) { k.beam(w[0], w[1], 0.05, 0.07, 0.0, hull.k(0.8)) } } }
    // floor boards and thwarts
    if k.lod < 2 { for i in 0..5 { let x = -0.56 + i as f32 * 0.28; k.b(vec3(x, 0.05, 0.1), vec3(0.25, 0.04, 5.6), 0.0, inner.k(0.94 + 0.03 * (i % 3) as f32)) } for z in [-2.5f32, 2.7] { k.b(vec3(0.0, 0.5, z), vec3(bm(z) * 1.9, 0.06, 0.32), 0.01, inner) } }
    // shelter: woven mat over five hoops
    let arch = |u: f32, r: f32| vec3((u * PI).cos() * r, 0.6 + (u * PI).sin().max(0.0).powf(0.8) * (r + 0.22), 0.0); let nu = match k.lod { 0 => 12, 1 => 8, _ => 5 };
    for (a, b, c) in [(-1.0f32, 0.72f32, 0xB9A282u32), (0.66, 2.1, 0xA89070)] { let r = if a < 0.0 { 1.0 } else { 0.95 }; k.put(two_sided(grid(&lin(0.0, 1.0, nu), &[a, b], 60.0, |u, z| arch(u, r) + Vec3::Z * z)), s(Mat::Fabric, c)) }
    if k.lod < 2 { for z in [-1.0f32, -0.15, 0.7, 1.4, 2.1] { let pts: Vec<Vec3> = (0..=nu).map(|i| arch(i as f32 / nu as f32, 1.02) + Vec3::Z * z).collect(); k.tube(&pts, &[0.028], 5, WOOD) } }
    // scull, mooring post, cargo
    k.rod(vec3(0.15, 1.25, 2.7), vec3(0.5, -0.35, 6.3), 0.045, 6, inner); k.beam(vec3(0.42, 0.0, 5.5), vec3(0.54, -0.5, 6.7), 0.24, 0.05, 0.01, inner.k(0.85)); k.c(vec3(0.0, 0.5, -3.3), 0.08, 0.07, 0.95, 8, 0.01, WOOD); if hi { k.ring(vec3(0.0, 1.0, -3.3), 0.1, 0.03, 10, ROPE); k.ring(vec3(0.35, 0.12, -1.7), 0.22, 0.04, 14, ROPE); k.ring(vec3(0.35, 0.19, -1.7), 0.2, 0.04, 14, ROPE) }
    if k.lod < 2 { for (x, z, r) in [(-0.35f32, -1.75f32, 0.3f32), (0.3, 2.45, 0.24)] { k.lathe(vec3(x, 0.07, z), &[(r * 0.75, 0.0), (r, 0.3), (r * 1.04, 0.42), (r * 0.92, 0.42), (r * 0.8, 0.3), (0.0, 0.3)], 12, s(Mat::Hay, 0xC8A468)) } }
    k.sb(vec3(0.0, -0.08, 0.0), vec3(1.6, 0.3, 6.6)); k.mir(|k| k.sb(vec3(0.95, 0.3, 0.0), vec3(0.14, 0.7, 6.2))); for z in [-3.6f32, 3.6] { k.sb(vec3(0.0, 0.6, z), vec3(1.3, 0.9, 0.4)) } k.sb(vec3(0.0, 1.78, 0.55), vec3(1.2, 0.1, 3.1)); k.mir(|k| k.sbr(vec3(0.88, 1.3, 0.55), vec3(0.1, 0.8, 3.1), Quat::from_rotation_z(0.42)));
}

/// Little tiled roof over a wall: along X, ridge at `y + 0.4`, eaves 0.46 out, ends lifted a hand's breadth.
fn tiled_cap(k: &mut K, half: f32, y: f32) {
    let n = if k.hi() { 10 } else { 3 }; let lift = |x: f32| 0.16 * (x.abs() / half).powi(4); let xs = lin(-half, half, n); let f = |x: f32, v: f32| vec3(x, y + lift(x) + 0.40 - 0.40 * v - 0.06 * (v * PI).sin(), v * 0.46);
    for a in [0.0f32, PI] { k.at(ry(a), |k| { k.put(two_sided(grid(&xs, &[0.0, 0.5, 1.0], 50.0, f)), TILE); if k.hi() { let m = (half * 2.0 / 0.24) as i32; for i in 0..=m { let x = -half + 2.0 * half * i as f32 / m as f32; let p: Vec<Vec3> = [0.02f32, 0.5, 1.03].iter().map(|v| f(x, *v) + Vec3::Y * 0.02).collect(); k.tube(&p, &[0.045], 6, TILE.k(1.08)) } } else if k.lod == 1 { k.beam(f(-half, 1.0), f(half, 1.0), 0.06, 0.08, 0.0, TILE) } }) }
    let r: Vec<Vec3> = xs.iter().map(|x| f(*x, 0.0) + Vec3::Y * 0.05).collect(); k.tube(&r, &[0.1], 7, RIDGE);
}
/// Screen wall that stands just inside an entrance: breaks the wind and the view. A lattice window in the middle can be seen and shot through.
fn screen_wall(k: &mut K) {
    k.jit = 0.02; let (w, h, d) = (4.4f32, 2.5f32, 0.36f32); let (ww, y0, y1) = (1.3f32, 1.05f32, 1.95f32); k.b(vec3(0.0, 0.2, 0.0), vec3(w + 0.16, 0.4, d + 0.16), 0.03, SLATE); k.sb(vec3(0.0, 0.2, 0.0), vec3(w + 0.16, 0.4, d + 0.16)); let side = (w - ww) * 0.5;
    for (c, sz) in [(vec3(-(ww + side) * 0.5, (h + 0.4) * 0.5, 0.0), vec3(side, h - 0.4, d)), (vec3((ww + side) * 0.5, (h + 0.4) * 0.5, 0.0), vec3(side, h - 0.4, d)), (vec3(0.0, (0.4 + y0) * 0.5, 0.0), vec3(ww, y0 - 0.4, d)), (vec3(0.0, (y1 + h) * 0.5, 0.0), vec3(ww, h - y1, d))] { k.b(c, sz, 0.0, PLASTER); k.sb(c, sz) }
    for y in [y0, y1] { k.b(vec3(0.0, y, 0.0), vec3(ww + 0.24, 0.1, d + 0.08), 0.01, WOOD) } for x in [-ww * 0.5, ww * 0.5] { k.b(vec3(x, (y0 + y1) * 0.5, 0.0), vec3(0.1, y1 - y0, d + 0.08), 0.01, WOOD) } if k.lod < 2 { for i in 1..6 { let x = -ww * 0.5 + ww * i as f32 / 6.0; k.b(vec3(x, (y0 + y1) * 0.5, 0.0), vec3(0.035, y1 - y0, 0.05), 0.0, WOOD) } for y in [1.28f32, 1.72] { k.b(vec3(0.0, y, 0.0), vec3(ww, 0.035, 0.06), 0.0, WOOD) } }
    k.b(vec3(0.0, h + 0.03, 0.0), vec3(w + 0.05, 0.1, 0.62), 0.02, WOOD); tiled_cap(k, w * 0.5 + 0.2, h + 0.06); k.sb(vec3(0.0, h + 0.25, 0.0), vec3(w + 0.3, 0.4, 0.7));
}

/// Dressed stone face 5 m long, `h` deep below y = 0; the exposed side looks along -Z at z = 0, the coping covers 1.25 m of ground behind it.
/// A block set in a wall or a floor. Far versions keep every block in its place and shade and draw only the sides that show (`dirs`), so nothing changes where they take over.
fn block(k: &mut K, c: Vec3, size: Vec3, bev: f32, dirs: &[Vec3], p: S) {
    if k.hi() { return k.b(c, size, bev, p) } let mut m = cbox(size, 0.0, false); let v = std::mem::take(&mut m.idx); for f in v.chunks(3) { let q = [0, 1, 2].map(|i| m.verts[f[i] as usize].p()); let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y); if dirs.iter().any(|d| n.dot(*d) > 0.9) { m.idx.extend_from_slice(f) } }
    let mut o = MeshData::new(); for i in std::mem::take(&mut m.idx) { o.idx.push(o.verts.len() as u32); o.verts.push(m.verts[i as usize]) } k.put(o.at(c), p)
}
fn masonry(k: &mut K, h: f32, tide: f32) {
    k.jit = 0.05; let c = 0.3; k.b(vec3(0.0, -c * 0.5, 0.7), vec3(5.0, c, 1.7), 0.03, SLATE.k(1.12)); k.sb(vec3(0.0, -h * 0.5, 0.6), vec3(5.0, h, 1.2)); k.sb(vec3(0.0, -0.15, 0.55), vec3(5.0, 0.3, 1.4));
    let tone = |y: f32| if y < tide { WEED } else { STONE.k(lerp(0.82, 1.0, saturate((y - tide) / 1.6))) };
    k.b(vec3(0.0, -(h + c) * 0.5, 0.4), vec3(5.0, h - c, 0.6), 0.0, SLATE.k(0.62)); let ch = 0.62; let n = ((h - c) / ch).ceil() as i32;
    for j in 0..n { let y = -c - j as f32 * ch - ch * 0.5; let m = 5; let odd = j % 2; let off = odd as f32 * 0.5; let w = 5.0 / m as f32; for i in 0..m + odd { let (a, b) = ((-2.5 + (i as f32 - off) * w).max(-2.5), (-2.5 + (i as f32 + 1.0 - off) * w).min(2.5)); if b - a < 0.05 { continue } let q = hash2(i + 7 * j, 3, 8); block(k, vec3((a + b) * 0.5, y, 0.12 + 0.03 * q), vec3(b - a - 0.035, ch - 0.035, 0.3), 0.0, &[-Vec3::Z], tone(y).k(0.88 + 0.2 * q)) } }
}
/// Quay face with a mooring ring; `quay_fender` has two rubbing posts as well and stands where boats lie.
fn quay_wall(k: &mut K) {
    masonry(k, 5.4, -3.1);
    if k.hi() { k.at(t(0.0, -1.1, -0.1) * rx(PI * 0.5 - 0.15), |k| k.ring(Vec3::ZERO, 0.17, 0.03, 14, IRON)); k.b(vec3(0.0, -0.93, -0.04), vec3(0.14, 0.16, 0.08), 0.01, IRON) }
}
fn quay_fender(k: &mut K) { quay_wall(k); for x in [-1.5f32, 1.5] { k.b(vec3(x, -2.3, -0.14), vec3(0.28, 3.4, 0.24), 0.03, DECK.k(0.7)); k.b(vec3(x, -0.75, -0.15), vec3(0.34, 0.14, 0.28), 0.0, IRON); k.sb(vec3(x, -2.3, -0.12), vec3(0.28, 3.4, 0.24)) } }
/// Five metres of the mole's paving, 10 m wide (x = along, z = across): big worn slabs with a kerb on both sides.
fn mole_deck(k: &mut K) {
    k.jit = 0.05; k.sb(vec3(0.0, -0.15, 0.0), vec3(5.0, 0.3, 10.0)); k.sb(vec3(0.0, -2.65, 0.0), vec3(5.0, 4.7, 9.6)); /* the mole is solid down to the sea bed: nobody gets in under the slabs */ k.b(vec3(0.0, -0.2, 0.0), vec3(5.0, 0.3, 9.96), 0.0, SLATE.k(0.6));
    let rows = 7; let d = 8.8 / rows as f32; for j in 0..rows { let z = -4.4 + (j as f32 + 0.5) * d; let odd = j % 2; let n = 3; let w = 5.0 / n as f32; for i in 0..n + odd { let (a, b) = ((-2.5 + (i as f32 - 0.5 * odd as f32) * w).max(-2.5), (-2.5 + (i as f32 + 1.0 - 0.5 * odd as f32) * w).min(2.5)); let q = hash2(i * 5 + j, 2, 4); block(k, vec3((a + b) * 0.5, -0.1 - 0.012 * q, z), vec3(b - a - 0.03, 0.2, d - 0.03), 0.02, &[Vec3::Y], FLAG.k(0.84 + 0.24 * q)) } }
    k.at(Mat4::IDENTITY, |k| for z in [-4.72f32, 4.72] { k.b(vec3(0.0, -0.09, z), vec3(4.98, 0.22, 0.56), 0.03, SLATE.k(1.12)) });
}
/// Breast-high wall along the seaward side of the mole, 5 m: cover for whoever walks out to the mast. Gaps to look through, a tiled cap.
fn parapet(k: &mut K) {
    k.jit = 0.03; k.b(vec3(0.0, 0.14, 0.0), vec3(5.0, 0.28, 0.5), 0.03, SLATE); for x in [-2.1f32, 0.0, 2.1] { k.b(vec3(x, 0.62, 0.0), vec3(0.8, 0.72, 0.36), 0.0, PLASTER); k.sb(vec3(x, 0.62, 0.0), vec3(0.8, 0.72, 0.36)) } for x in [-1.05f32, 1.05] { k.b(vec3(x, 0.42, 0.0), vec3(1.32, 0.3, 0.3), 0.0, PLASTER.k(0.94)); if k.lod < 2 { for i in 0..4 { k.b(vec3(x - 0.5 + i as f32 * 0.333, 0.77, 0.0), vec3(0.1, 0.42, 0.1), 0.0, GLAZE) } } } k.sb(vec3(0.0, 0.28, 0.0), vec3(5.0, 0.56, 0.4)); k.sb(vec3(0.0, 1.06, 0.0), vec3(5.0, 0.18, 0.6));
    k.b(vec3(0.0, 1.0, 0.0), vec3(5.0, 0.08, 0.5), 0.0, WOOD); let n = if k.hi() { 20 } else { 1 }; for a in [0.0f32, PI] { k.at(ry(a), |k| { k.beam(vec3(-2.5, 1.12, 0.16), vec3(2.5, 1.12, 0.16), 0.36, 0.06, 0.0, TILE); if n > 1 { for i in 0..n { let x = -2.375 + i as f32 * 0.25; k.rod(vec3(x, 1.2, 0.04), vec3(x, 1.13, 0.37), 0.045, 5, TILE.k(1.08)) } } }) } k.b(vec3(0.0, 1.2, 0.0), vec3(5.0, 0.12, 0.16), 0.02, RIDGE);
}
/// Lantern on a raked bamboo pole, for quays and bridges. The lantern hangs towards -Z, its lowest point 2.6 m up.
fn lantern_stand(k: &mut K) {
    let cane = s(Mat::Flat, 0xB79A5A); k.b(vec3(0.0, 0.2, 0.0), vec3(0.62, 0.4, 0.62), 0.05, SLATE); k.sb(vec3(0.0, 0.2, 0.0), vec3(0.62, 0.4, 0.62)); let p = [vec3(0.0, 0.3, 0.0), vec3(0.0, 2.0, 0.05), vec3(0.0, 3.6, 0.0), vec3(0.0, 4.35, -0.3), vec3(0.0, 4.55, -0.85)]; k.tube(&p, &[0.085, 0.078, 0.07, 0.055, 0.04], 7, cane); k.sc(vec3(0.0, 0.3, 0.0), 0.07, 3.6); if k.hi() { for y in [0.9f32, 1.5, 2.1, 2.7, 3.3] { k.c(vec3(0.0, y, 0.035), 0.092, 0.092, 0.035, 8, 0.0, cane.k(0.7)) } }
    k.rod(vec3(0.0, 4.54, -0.82), vec3(0.0, 4.05, -0.82), 0.012, 4, IRON); let (sg, r) = if k.hi() { (14, 8) } else { (8, 5) }; k.raw(float_lamp(sg, r, 1.15, PERS.c).at(vec3(0.0, 4.2, -0.82))); if k.lod < 2 { k.ex(&clipped(0.2, 0.3, 0.06), 0.02, 0.0, t(0.0, 2.62, -0.82), CREAM) }
}
/// Net hung to dry on two trestles, 5 m along X.
fn net_rack(k: &mut K) {
    for x in [-2.4f32, 2.4] { for z in [-0.55f32, 0.55] { k.rod(vec3(x, 0.0, z), vec3(x * 0.98, 2.75, -z * 0.1), 0.05, 6, DECK) } k.sb(vec3(x, 1.3, 0.0), vec3(0.14, 2.6, 0.5)) } k.rod(vec3(-2.8, 2.6, 0.0), vec3(2.8, 2.6, 0.0), 0.055, 7, DECK.k(1.1));
    let n = match k.lod { 0 => 16, 1 => 8, _ => 4 }; let net = s(Mat::Fabric, 0x9C4A2E); for sg in [1.0f32, -1.0] { let len = if sg > 0.0 { 2.0 } else { 1.35 }; k.put(two_sided(grid(&lin(-2.2, 2.2, n), &lin(0.0, 1.0, 4), 50.0, |x, v| { let w = (x * 4.2).sin() * 0.09 * v; vec3(x * (1.0 - 0.05 * v), 2.66 - len * v - 0.12 * (x * 1.9 + sg).sin() * v, sg * (0.06 + 0.26 * v + w)) })), net.k(if sg > 0.0 { 1.0 } else { 0.9 })); if k.lod < 2 { for i in 0..9 { let x = -2.05 + i as f32 * 0.51; k.ball(vec3(x, 2.62 - len - 0.12 * (x * 1.9 + sg).sin(), sg * (0.34 + (x * 4.2).sin() * 0.09)), 0.085, 6, PERS) } } }
}
/// Stall roof: a patched boat sail on four canes, 4.4 x 3.2 m. The cloth takes the tint.
fn sail_awning(k: &mut K) {
    let cane = s(Mat::Flat, 0xB79A5A); let y = |x: f32, z: f32| 2.45 + (z + 1.6) * 0.22 - 0.28 * (1.0 - (x / 2.2) * (x / 2.2)) * (1.0 - (z / 1.6) * (z / 1.6)); for x in [-2.1f32, 2.1] { for z in [-1.5f32, 1.5] { k.rod(vec3(x, 0.0, z), vec3(x, y(x, z) + 0.25, z), 0.075, 7, cane); if k.lod < 2 { for h in [0.7f32, 1.5, 2.2] { k.c(vec3(x, h, z), 0.088, 0.088, 0.04, 7, 0.0, cane.k(0.72)) } }; k.sc(vec3(x, 0.0, z), 0.06, 2.5) } } let n = if k.hi() { 8 } else { 4 }; let cl = s(Mat::Fabric, 0xF4F1EA).tint();
    k.put(two_sided(grid(&lin(-2.2, 2.2, n), &lin(-1.6, 1.6, n), 60.0, |x, z| vec3(x, y(x, z), z))), cl); k.put(two_sided(grid(&lin(-2.2, 2.2, n * 2), &[0.0, 1.0], 60.0, |x, v| vec3(x, y(x, -1.6) - v * (0.26 + 0.05 * (x * 7.0).cos()), -1.62 - 0.03 * v))), cl.k(0.9)); if k.lod < 2 { for z in [-1.6f32, 1.6] { k.rod(vec3(-2.3, y(-2.2, z), z), vec3(2.3, y(2.2, z), z), 0.055, 5, cane) } }
}
/// Eight metres of bank held back, with a buttress and a rain spout.
fn high_wall(k: &mut K) {
    masonry(k, 8.3, -99.0); k.ex(&[vec2(0.0, -8.2), vec2(-0.95, -8.2), vec2(-0.3, -0.9), vec2(0.0, -0.9)], 0.9, 0.04, t(-2.5, 0.0, 0.05) * ry(-PI * 0.5), SLATE.k(1.2)); k.sb(vec3(-2.5, -5.0, -0.3), vec3(0.9, 6.4, 0.7));
    if k.lod < 2 { k.b(vec3(0.8, -1.5, -0.25), vec3(0.24, 0.16, 0.6), 0.02, SLATE); k.b(vec3(0.8, -1.41, -0.27), vec3(0.12, 0.04, 0.6), 0.0, SLATE.k(0.5)) }
}
/// Stone stair along a quay wall, 2 m wide: down 4.6 m from the landing at -X to +X (`_l`: from +X to -X). The wall is behind it (+Z).
fn quay_stair(k: &mut K) { stair(k, 1.0) }
fn quay_stair_l(k: &mut K) { stair(k, -1.0) }
fn stair(k: &mut K, s: f32) {
    let n = 17; let (x0, run, rise) = (-3.6f32, 0.43f32, 4.6 / 17.0); k.b(vec3(-4.4 * s, -2.5, -1.0), vec3(1.6, 5.0, 2.0), 0.04, STONE); k.sb(vec3(-4.4 * s, -2.5, -1.0), vec3(1.6, 5.0, 2.0));
    for i in 0..n { let y = -(i as f32 + 1.0) * rise; let x = x0 + (i as f32 + 0.5) * run; k.b(vec3(x * s, (y - 5.0) * 0.5, -1.0), vec3(run, 5.0 + y, 2.0), 0.02, if y < -3.1 { WEED.k(1.1) } else { STONE.k(0.92 + 0.05 * (i % 3) as f32) }) }
    k.sramp(vec3(x0 * s, 0.0, -1.0), vec3((x0 + n as f32 * run) * s, -4.6, -1.0), 2.0, 1.0); k.b(vec3(-5.1 * s, 0.45, -1.9), vec3(0.24, 0.9, 0.24), 0.03, SLATE); k.sb(vec3(-5.1 * s, 0.45, -1.9), vec3(0.24, 0.9, 0.24));
}
/// Broad open flight: top edge at the origin (y = 0), going down towards -Z between two low cheeks.
fn flight(k: &mut K, w: f32, h: f32, run: f32) {
    k.jit = 0.05; let n = if k.lod == 2 { (h / 0.75) as i32 } else { (h / 0.25).round() as i32 }; let (r, d) = (h / n as f32, run / n as f32); for i in 0..n { let y = -(i as f32 + 1.0) * r; let q = hash2(i, 4, 2); k.b(vec3(0.0, (y - h) * 0.5 - 0.2, -(i as f32 + 0.5) * d), vec3(w, (h + y).max(0.02) + 0.4, d), 0.0, STONE.k(0.86 + 0.2 * q)) } k.sramp(Vec3::ZERO, vec3(0.0, -h, -run), w, 0.6);
    for sg in [-1.0f32, 1.0] { let x = sg * (w * 0.5 + 0.25); let (a, b) = (vec3(x, 0.18, 0.2), vec3(x, -h + 0.18, -run - 0.1)); k.beam(a - Vec3::Y * 0.55, b - Vec3::Y * 0.55, 0.5, 1.5, 0.0, STONE.k(0.72)); k.beam(a + Vec3::Y * 0.2, b + Vec3::Y * 0.2, 0.6, 0.16, 0.02, SLATE.k(1.1)); k.sramp(a + Vec3::Y * 0.28, b + Vec3::Y * 0.28, 0.6, 1.6); for q in [a, b] { k.b(q + Vec3::Y * 0.2, vec3(0.7, 1.3, 0.7), 0.05, SLATE); k.sb(q + Vec3::Y * 0.2, vec3(0.7, 1.3, 0.7)) } }
}
fn great_stair(k: &mut K) { flight(k, 9.0, 8.02, 14.0) }
fn upper_stair(k: &mut K) { flight(k, 4.0, 5.0, 8.75) }
/// Slate paving, `w` x 10 m, top at y = 0: courses of uneven width, laid by eye. `drain` cuts a gutter with iron bars through the middle.
fn slate(k: &mut K, w: f32, drain: bool) {
    k.jit = 0.03; k.sb(vec3(0.0, -0.1, 0.0), vec3(w, 0.2, 10.0)); k.b(vec3(0.0, -0.085, 0.0), vec3(w, 0.12, 10.0), 0.0, SLATE.k(0.55)); let mut z = -5.0f32; let mut j = 0; while z < 4.99 { let d = (0.8 + 0.55 * hash2(j, 3, w as u32)).min(5.0 - z); let d = if 5.0 - z - d < 0.5 { 5.0 - z } else { d }; let cut = drain && z.abs() < 0.26 && z < 0.0; let d = if cut { 0.5 } else if drain && z < -0.25 && z + d > -0.75 { -0.25 - z } else { d };
        if !cut { let mut x = -w * 0.5; let mut i = 0; let half = w * 0.5; while x < half - 0.01 { let l = 1.1 + 1.0 * hash2(i, j, 5); let l = if half - x - l < 0.6 { half - x } else { l }; let q = hash2(i, j, 8); let c = if q > 0.86 { SLATE.k(1.12) } else { FLAG.k(0.82 + 0.26 * q) }; block(k, vec3(x + l * 0.5, -0.05 - 0.012 * q, z + d * 0.5), vec3(l - 0.03, 0.1, d - 0.03), 0.0, &[Vec3::Y], c); x += l; i += 1 } } else { k.b(vec3(0.0, -0.016, z + d * 0.5), vec3(w, 0.022, d - 0.02), 0.0, SLATE.k(0.62)); if k.hi() { let m = (w / 0.14) as i32; for i in 0..m { k.b(vec3(-w * 0.5 + (i as f32 + 0.5) * w / m as f32, -0.002, z + d * 0.5), vec3(0.06, 0.014, d * 0.8), 0.0, IRON) } } } z += d; j += 1 }
}
fn slate_10(k: &mut K) { slate(k, 10.0, false) }
fn slate_5(k: &mut K) { slate(k, 5.0, false) }
fn slate_drain(k: &mut K) { slate(k, 10.0, true) }
/// Flat slatted fish boxes, two stacks and one open box with the morning's catch.
fn fish_boxes(k: &mut K) {
    k.jit = 0.1; let wood = s(Mat::WoodRough, 0xB59A74); let bx = |k: &mut K, c: Vec3, yaw: f32, open: bool| k.at(Mat4::from_translation(c) * ry(yaw), |k| { let (w, d, h) = (0.78f32, 0.5f32, 0.22f32); if k.lod == 2 { k.b(vec3(0.0, h * 0.5, 0.0), vec3(w, h, d), 0.0, wood); return } k.b(vec3(0.0, 0.02, 0.0), vec3(w, 0.03, d), 0.0, wood.k(0.7)); for sg in [-1.0f32, 1.0] { for y in [0.07f32, 0.17] { k.b(vec3(0.0, y, sg * (d * 0.5 - 0.01)), vec3(w, 0.085, 0.022), 0.004, wood) } k.b(vec3(sg * (w * 0.5 - 0.015), 0.11, 0.0), vec3(0.03, 0.22, d - 0.04), 0.0, wood.k(0.9)) }
        if open { k.b(vec3(0.0, 0.1, 0.0), vec3(w - 0.06, 0.06, d - 0.05), 0.0, s(Mat::Flat, 0xDCE8EA)); for i in 0..6 { let x = -0.3 + i as f32 * 0.12; let f = [vec2(-0.17, 0.0), vec2(-0.08, -0.045), vec2(0.06, -0.035), vec2(0.13, 0.0), vec2(0.19, -0.045), vec2(0.19, 0.045), vec2(0.13, 0.0), vec2(0.06, 0.035), vec2(-0.08, 0.045)]; let body: Vec<Vec2> = f.iter().take(4).chain(f.iter().skip(7)).copied().collect(); let m = Mat4::from_translation(vec3(x, 0.15, 0.02 * (i % 2) as f32)) * ry(PI * 0.5 + 0.12 * (i % 3) as f32) * rx(-PI * 0.5); k.ex(&body, 0.035, 0.008, m, s(Mat::MetalPainted, 0x8FA3AE).k(0.9 + 0.05 * i as f32)); k.ex(&[vec2(0.12, 0.0), vec2(0.19, -0.05), vec2(0.19, 0.05)], 0.015, 0.0, m, s(Mat::MetalPainted, 0x6E828E)) } } else if k.hi() { for z in [-0.14f32, 0.0, 0.14] { k.b(vec3(0.0, 0.225, z), vec3(w - 0.02, 0.018, 0.11), 0.003, wood.k(1.05)) } } });
    for i in 0..4 { bx(k, vec3(-0.45, i as f32 * 0.235, 0.05), 0.05 * (i % 3) as f32 - 0.04, false) } for i in 0..2 { bx(k, vec3(0.45, i as f32 * 0.235, -0.05), 0.09 - 0.12 * i as f32, false) } bx(k, vec3(0.45, 0.47, -0.05), 0.1, true); k.sb(vec3(-0.45, 0.47, 0.05), vec3(0.8, 0.94, 0.54)); k.sb(vec3(0.45, 0.35, -0.05), vec3(0.82, 0.7, 0.56));
}
/// A flaked-down mooring rope beside a short iron bollard. Origin at the bollard.
fn bollard(k: &mut K) {
    k.lathe(Vec3::ZERO, &[(0.3, 0.0), (0.3, 0.06), (0.19, 0.1), (0.17, 0.42), (0.27, 0.5), (0.27, 0.6), (0.2, 0.66), (0.0, 0.67)], 14, IRON); k.sc(Vec3::ZERO, 0.24, 0.66); let sg = if k.hi() { 6 } else { 4 }; for i in 0..3 { k.ring(vec3(0.0, 0.2 + 0.075 * i as f32, 0.0), 0.215, 0.038, if k.hi() { 14 } else { 8 }, ROPE) }
    let n = if k.hi() { 84 } else { 30 }; let pts: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * 6.0 * 2.0 * PI; let ring = (t * 6.0) % 3.0; let r = 0.2 + 0.1 * ring; vec3(0.78 + a.cos() * r, 0.04 + 0.075 * (t * 6.0 / 3.0).floor().min(1.0), a.sin() * r) }).collect(); k.tube(&pts, &[0.04], sg, ROPE.k(0.95)); k.tube(&[vec3(0.21, 0.22, 0.0), vec3(0.4, 0.06, 0.15), vec3(0.6, 0.045, 0.3)], &[0.038], sg, ROPE);
}
/// Slanted rack with round split-cane trays, persimmons set out to dry.
fn drying_trays(k: &mut K) {
    let cane = s(Mat::Flat, 0xB79A5A); let tilt = 0.42f32; for x in [-1.6f32, 1.6] { k.rod(vec3(x, 0.0, -0.55), vec3(x, 0.72, -0.5), 0.05, 6, cane); k.rod(vec3(x, 0.0, 0.5), vec3(x, 1.22, 0.45), 0.05, 6, cane) } for (y, z) in [(0.68f32, -0.5f32), (1.12, 0.44)] { k.rod(vec3(-1.8, y, z), vec3(1.8, y, z), 0.045, 6, cane) } k.sb(vec3(0.0, 0.55, 0.0), vec3(3.4, 1.1, 0.9));
    for (i, x) in [-1.14f32, 0.0, 1.14].into_iter().enumerate() { k.at(Mat4::from_translation(vec3(x, 0.95, -0.03)) * rx(-tilt), |k| { let sg = if k.hi() { 18 } else { 9 }; k.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.52, 0.0), (0.55, 0.07), (0.52, 0.07), (0.5, 0.02), (0.0, 0.02)], sg, s(Mat::Hay, 0xC9A768)); if k.lod < 2 { for (n, r) in [(1, 0.0f32), (6, 0.18), (12, 0.37)] { for j in 0..n { if hash2(j + n, i as i32, 3) > 0.9 { continue } let a = j as f32 * 2.0 * PI / n as f32 + i as f32; k.c(vec3(a.cos() * r, 0.02, a.sin() * r), 0.072, 0.06, 0.05, 7, 0.0, PERS.k(0.86 + 0.26 * hash2(j, i as i32, n as u32))) } } } }) }
}
/// One 5 x 5 m bay of piles under a house that stands in the water; the floor above is y = 0. Piles on one side only, so bays in a row never double them and people can wade through.
fn stilts(k: &mut K) {
    k.jit = 0.06; for x in [-2.0f32, 1.0] { let z = -2.2; k.c(vec3(x, -5.2, z), 0.21, 0.18, 4.9, 9, 0.0, DECK.k(0.72)); k.c(vec3(x, -5.2, z), 0.235, 0.225, 1.95, 9, 0.0, WEED); k.sc(vec3(x, -5.2, z), 0.21, 5.0) }
    k.b(vec3(0.0, -0.5, -2.2), vec3(5.0, 0.32, 0.26), 0.02, WOOD); if k.lod < 2 { for (a, b) in [(-1.95f32, -1.05f32), (-2.05, -2.45), (1.05, 1.95), (0.95, 0.05)] { k.beam(vec3(a, -1.35, -2.2), vec3(b, -0.55, -2.2), 0.1, 0.16, 0.0, DECK.k(0.8)) } } for x in [-2.2f32, 0.0, 2.2] { k.b(vec3(x, -0.25, 0.0), vec3(0.2, 0.24, 5.0), 0.02, WOOD.k(0.9)) }
}
/// Half of the bridge at the harbour mouth: hinge at x = 0, deck out to x = 7.5 at y = 0, frame and counterweight on the hinge side.
fn bridge_leaf(k: &mut K) {
    k.jit = 0.05; let n = match k.lod { 0 => 22, 1 => 8, _ => 1 }; let w = 7.5 / n as f32; for i in 0..n { k.b(vec3((i as f32 + 0.5) * w, -0.05, 0.0), vec3(w - if n > 1 { 0.02 } else { 0.0 }, 0.1, 4.0), 0.008, DECK.k(0.92 + 0.16 * hash2(i, 5, 2))) } for z in [-1.7f32, 0.0, 1.7] { k.b(vec3(3.75, -0.24, z), vec3(7.4, 0.28, 0.2), 0.02, WOOD) } k.sb(vec3(3.75, -0.1, 0.0), vec3(7.5, 0.2, 4.0));
    for sg in [-1.0f32, 1.0] { let z = sg * 1.93; for x in [0.9f32, 3.0, 5.1, 7.2] { k.b(vec3(x, 0.5, z), vec3(0.1, 1.0, 0.1), 0.01, WOOD) } k.b(vec3(4.05, 1.0, z), vec3(6.5, 0.09, 0.12), 0.015, WOOD); k.b(vec3(4.05, 0.52, z), vec3(6.5, 0.07, 0.06), 0.01, WOOD); k.sb(vec3(4.05, 0.98, z), vec3(6.5, 0.14, 0.12)); k.sb(vec3(4.05, 0.5, z), vec3(6.5, 0.1, 0.1));
        let zp = sg * 2.3; k.b(vec3(-0.5, 1.55, zp), vec3(0.36, 3.5, 0.36), 0.03, WOOD); k.sb(vec3(-0.5, 1.55, zp), vec3(0.36, 3.5, 0.36)); k.beam(vec3(-1.75, 2.75, zp), vec3(2.7, 3.6, zp), 0.22, 0.26, 0.03, WOOD); k.rod(vec3(2.6, 3.55, zp), vec3(6.9, 0.0, z), 0.035, 5, ROPE); k.b(vec3(-1.6, 2.42, zp), vec3(0.5, 0.62, 0.46), 0.04, SLATE) }
    k.b(vec3(-0.5, 3.32, 0.0), vec3(0.28, 0.28, 5.2), 0.03, WOOD); k.bands(vec3(-0.5, 3.32, -0.9), vec3(-0.5, 3.32, 0.9), 0.19, 8);
}
/// Glazed tub: rim, foot ring, dark earth.
fn tub(k: &mut K, r: f32, h: f32) { k.lathe(Vec3::ZERO, &[(r * 0.62, 0.0), (r * 0.7, 0.04), (r * 0.98, h * 0.6), (r, h * 0.86), (r * 1.1, h * 0.9), (r * 1.1, h), (r * 0.94, h), (r * 0.9, h * 0.88), (0.0, h * 0.88)], 16, GLAZE); k.sc(Vec3::ZERO, r, h) }
fn bamboo_tub(k: &mut K) {
    tub(k, 0.42, 0.55); let (n, leaves) = match k.lod { 0 => (11, 15), 1 => (8, 9), _ => (4, 4) }; let mut lf = MeshData::new();
    for i in 0..n { let a = i as f32 * 2.4; let r = 0.06 + 0.026 * i as f32; let top = 2.9 + 1.5 * hash2(i, 2, 6); let lean = vec3(a.cos(), 0.0, a.sin()) * (0.35 + 0.4 * hash2(i, 9, 1)) + Vec3::X * 0.25; let at = |t: f32| vec3(a.cos() * r, 0.45, a.sin() * r) + lean * t * t + Vec3::Y * (top * t - 0.25 * t * t);
        let pts: Vec<Vec3> = (0..=5).map(|j| at(j as f32 / 5.0)).collect(); k.tube(&pts, &[0.032, 0.031, 0.029, 0.025, 0.018, 0.008], 5, s(Mat::Flat, 0x8FA14C).k(0.9 + 0.2 * hash2(i, 4, 4))); if k.hi() { for j in 1..7 { let q = at(j as f32 / 8.0); k.c(q, 0.036, 0.036, 0.02, 6, 0.0, s(Mat::Flat, 0xC9CB8A)) } }
        for j in 0..leaves { let t = 0.38 + 0.62 * (j as f32 + 0.5) / leaves as f32; let q = at(t); let b = j as f32 * 2.1 + a; let l = if k.lod == 0 { 0.36 } else { 0.5 }; let w = l * if k.lod == 0 { 0.15 } else { 0.24 }; let d = (vec3(b.cos(), -0.25 - 0.5 * hash2(i, j, 3), b.sin())).normalize(); let u = d.cross(Vec3::Y).normalize_or(Vec3::X); let o = lf.verts.len() as u32; let c = mul_rgb([0x7F, 0xA8, 0x45], 0.75 + 0.45 * t * hash2(j, i, 8).max(0.4));
            for p in [q, q + d * l * 0.35 + u * w, q + d * l, q + d * l * 0.35 - u * w] { let mut v = Vertex::new(p, (Vec3::Y + d * 0.4).normalize(), Vec2::ZERO); v.col = [c[0], c[1], c[2], 255]; v.mat = Mat::Flat as u8; v.wind = 40; lf.verts.push(v) } lf.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } }
    k.raw(two_sided(lf));
}
/// One pointed leaf, two triangles, bent along its rib by the normal only.
fn leaf(m: &mut MeshData, q: Vec3, d: Vec3, n: Vec3, l: f32, w: f32, c: [u8; 3], wind: u8) {
    let u = d.cross(n).normalize_or(Vec3::X) * w; let o = m.verts.len() as u32; for (p, t) in [(q, -d), (q + d * l * 0.45 + u, u.normalize_or(Vec3::X)), (q + d * l, d), (q + d * l * 0.45 - u, -u.normalize_or(Vec3::X))] { let mut v = Vertex::new(p, (n + t * 0.35).normalize_or(Vec3::Y), Vec2::ZERO); v.col = [c[0], c[1], c[2], 255]; v.mat = Mat::Flat as u8; v.wind = wind; m.verts.push(v) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3])
}
fn camellia_tub(k: &mut K) {
    tub(k, 0.4, 0.5); k.rod(vec3(0.0, 0.4, 0.0), vec3(0.03, 1.1, 0.0), 0.05, 6, s(Mat::Bark, 0x8A7260)); let blobs = [(vec3(0.0, 1.45, 0.0), 0.5f32), (vec3(0.27, 1.2, 0.12), 0.36), (vec3(-0.27, 1.24, -0.1), 0.37), (vec3(0.02, 1.84, 0.02), 0.31)]; for (c, r) in blobs { k.ball(c, r * 0.86, if k.hi() { 10 } else { 7 }, s(Mat::Flat, 0x1E4632)) }
    let (n, l) = match k.lod { 0 => (420, 0.17), 1 => (150, 0.27), _ => (48, 0.42) }; let mut lf = MeshData::new(); for i in 0..n { let (c, r) = blobs[(i % 4) as usize]; let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32; let a = i as f32 * 2.39996; let q = (1.0 - y * y).max(0.0).sqrt(); let d = vec3(q * a.cos(), y, q * a.sin()); let h = hash2(i, 7, 3); let along = (d.cross(Vec3::Y).normalize_or(Vec3::X) * (h - 0.5) * 2.0 - Vec3::Y * 0.5 + d * 0.45).normalize(); let col = mul_rgb([0x47, 0x86, 0x50], (0.62 + 0.5 * (y * 0.5 + 0.5)) * (0.85 + 0.3 * h)); leaf(&mut lf, c + d * r * 0.88, along, d, l, l * 0.27, col, 16);
        if i % 38 == 5 && k.lod < 2 { for e in 0..5 { let b = e as f32 * 1.2566; let t1 = d.cross(Vec3::Y).normalize_or(Vec3::X); let t2 = d.cross(t1); leaf(&mut lf, c + d * r * 1.06, (t1 * b.cos() + t2 * b.sin() + d * 0.4).normalize(), d, 0.085, 0.036, [0xF2, 0xC9, 0xBE], 16) } k.ball(c + d * r * 1.09, 0.022, 5, s(Mat::Flat, 0xE8B64A)) } } k.raw(two_sided(lf));
}
/// Green that hangs up to 2.4 m over the edge of a quay, 3.4 m wide: stems with paired leaves, thick at the top. Origin on the edge, water side -Z.
fn creeper(k: &mut K) {
    let (n, gap, l) = match k.lod { 0 => (19, 0.105, 0.17), 1 => (13, 0.2, 0.3), _ => (8, 0.4, 0.52) }; let mut lf = MeshData::new(); for i in 0..n { let u = i as f32 / (n - 1) as f32; let x = (u - 0.5) * 3.2; let h = hash2(i, 3, 5); let len = 0.55 + (0.4 + 1.5 * (0.5 + 0.5 * (x * 2.6 + 0.7).sin())) * (1.0 - (x / 1.8).powi(2)).max(0.0) * (0.75 + 0.4 * h);
        let at = |v: f32| if v < 0.55 { vec3(x + 0.12 * (h - 0.5), 0.07 + 0.07 * (v * 5.7).sin(), 0.42 - v) } else { vec3(x + 0.12 * (h - 0.5) + 0.07 * ((v - 0.55) * 3.0 + h * 6.0).sin(), 0.05 - (v - 0.55), -0.17 - 0.05 * (v * 4.0 + h * 5.0).sin()) }; let tot = len + 0.55; if k.lod < 2 { let pts: Vec<Vec3> = (0..=7).map(|j| at(tot * j as f32 / 7.0)).collect(); k.tube(&pts, &[0.016, 0.006], 4, s(Mat::Flat, 0x5C5A36)) }
        let m = (tot / gap) as i32; for j in 0..=m { let v = j as f32 * gap; let q = at(v); let side = if j % 2 == 0 { 1.0 } else { -1.0 }; for e in 0..2 { let hh = hash2(i * 7 + e, j, 2); let nm = (if v < 0.55 { Vec3::Y } else { vec3(0.0, 0.45, -1.0) } + vec3((hh - 0.5) * 0.8, 0.0, 0.0)).normalize(); let sd = if e == 0 { side } else { -side }; let d = (vec3(sd * (0.75 + 0.4 * hh), -0.65, 0.0) + if v < 0.55 { vec3(0.0, 0.6, -0.3) } else { vec3(0.0, 0.0, -0.3) }).normalize(); let c = mul_rgb([0x55, 0x8C, 0x48], 0.62 + 0.42 * hh + 0.16 * (v / tot)); leaf(&mut lf, q + nm * 0.02, d, nm, l * (0.8 + 0.4 * hh), l * 0.36, c, 20) } if j % 5 == 3 && h > 0.45 { leaf(&mut lf, q - Vec3::Z * 0.05, vec3(side * 0.3, -1.0, -0.2).normalize(), -Vec3::Z, l * 0.55, l * 0.26, [0xEB, 0x9B, 0x58], 20) } } } k.raw(two_sided(lf));
}
/// A plain lugsail hoisted half up to dry on a short mast, to stand in a boat. The cloth takes the tint.
fn drying_sail(k: &mut K) {
    k.c(Vec3::ZERO, 0.09, 0.055, 6.4, 8, 0.0, WOOD.k(1.15)); k.rod(vec3(-0.08, 4.3, -0.95), vec3(-0.08, 6.1, 1.9), 0.045, 6, DECK); let n = if k.hi() { 10 } else { 5 }; let cl = s(Mat::Fabric, 0xF4F1EA).tint(); k.put(two_sided(grid(&lin(0.0, 1.0, n), &lin(0.0, 1.0, n), 60.0, |u, v| { let top = vec3(-0.08, 4.27, -0.93).lerp(vec3(-0.08, 6.05, 1.86), u); let bot = vec3(-0.1, 1.55, -0.8).lerp(vec3(-0.35, 1.9, 1.7), u); top.lerp(bot, v) + Vec3::X * (0.3 * (u * PI).sin() * (v * 2.6).sin() + 0.07 * (u * 14.0).sin() * v) })), cl);
    if k.lod < 2 { for (u, z) in [(1.55f32, -0.8f32), (1.9, 1.7)] { k.rod(vec3(-0.1, u, z), vec3(0.0, 0.4, z * 1.5), 0.015, 4, ROPE) } k.rod(vec3(0.0, 6.3, 0.0), vec3(0.0, 0.4, -3.2), 0.014, 4, ROPE); k.rod(vec3(0.0, 6.3, 0.0), vec3(0.0, 0.4, 2.6), 0.014, 4, ROPE) } k.sc(Vec3::ZERO, 0.1, 6.2);
}

const CLAY: S = s(Mat::RoofTile, 0xB06A48);
/// Gate at the end of a street: two frames of timber on stone feet under a plain clay roof, as on a farmyard or a market hall. Street along Z, clear way 5.4 m, wall stubs close the sides to 9.8 m.
fn street_gate(k: &mut K) {
    k.jit = 0.04; for x in [-3.0f32, 3.0] { for z in [-1.1f32, 1.1] { k.b(vec3(x, 0.2, z), vec3(0.62, 0.6, 0.62), 0.05, SLATE); k.b(vec3(x, 2.35, z), vec3(0.34, 3.7, 0.34), 0.03, WOOD); k.sb(vec3(x, 2.1, z), vec3(0.4, 4.2, 0.4)); if k.lod < 2 { for sg in [-1.0f32, 1.0] { k.beam(vec3(x, 3.1, z), vec3(x + sg * 0.85, 4.05, z), 0.16, 0.18, 0.02, WOOD.k(1.08)) } } } k.b(vec3(x, 4.02, 0.0), vec3(0.28, 0.3, 3.5), 0.02, WOOD); if k.lod < 2 { k.b(vec3(x, 1.2, 0.0), vec3(0.14, 0.2, 2.0), 0.01, WOOD.k(1.1)) } }
    for z in [-1.1f32, 1.1] { k.b(vec3(0.0, 4.3, z), vec3(8.4, 0.3, 0.26), 0.03, WOOD) } k.b(vec3(0.0, 5.2, 0.0), vec3(8.4, 0.22, 0.22), 0.02, WOOD); for x in [-3.0f32, 0.0, 3.0] { k.b(vec3(x, 4.72, 0.0), vec3(0.2, 0.85, 0.2), 0.02, WOOD) }
    let (y0, y1, d) = (4.28f32, 5.42f32, 1.95f32); for a in [0.0f32, PI] { k.at(ry(a), |k| { k.beam(vec3(0.0, y1, 0.0), vec3(0.0, y0, d), 8.8, 0.1, 0.0, CLAY.k(0.9)); if k.lod < 2 { let m = if k.hi() { 38 } else { 14 }; for i in 0..=m { let x = lerp(-4.3, 4.3, i as f32 / m as f32); k.rod(vec3(x, y1 + 0.08, 0.05), vec3(x, y0 + 0.06, d + 0.04), if k.hi() { 0.065 } else { 0.1 }, 6, CLAY.k(0.92 + 0.16 * hash2(i, 3, 9))) } } }) } k.b(vec3(0.0, y1 + 0.12, 0.0), vec3(8.9, 0.24, 0.3), 0.04, PLASTER); k.sb(vec3(0.0, 4.85, 0.0), vec3(8.8, 0.9, 3.0));
    for sg in [-1.0f32, 1.0] { let x = sg * 4.05; k.b(vec3(x, 1.05, 0.0), vec3(1.7, 2.1, 0.36), 0.0, PLASTER.k(0.96)); k.b(vec3(x, 0.18, 0.0), vec3(1.72, 0.36, 0.46), 0.02, SLATE); k.b(vec3(x, 2.16, 0.0), vec3(1.76, 0.12, 0.56), 0.02, SLATE.k(1.1)); k.sb(vec3(x, 1.1, 0.0), vec3(1.7, 2.2, 0.4)) }
}
/// Garden wall of field stones, 5 m along X, 1.5 m high, flat coping.
fn yard_wall(k: &mut K) {
    k.jit = 0.08; k.sb(vec3(0.0, 0.7, 0.0), vec3(5.0, 1.6, 0.42)); k.b(vec3(0.0, 0.6, 0.0), vec3(4.98, 1.4, 0.3), 0.0, SLATE.k(0.6)); let (rows, m) = (4, 7); let h = 1.36 / rows as f32;
    for j in 0..rows { for i in 0..m { let w = 5.0 / m as f32; let q = hash2(i + 9 * j, 5, 3); let off = if j % 2 == 0 { 0.0 } else { 0.16 }; let (a, b) = ((-2.5 + i as f32 * w + off * (i > 0) as i32 as f32), (-2.5 + (i + 1) as f32 * w + off * (i + 1 < m) as i32 as f32)); block(k, vec3((a + b) * 0.5, (j as f32 + 0.5) * h, 0.0), vec3(b - a - 0.04, h - 0.03, 0.4 + 0.05 * q), 0.03, &[Vec3::Z, -Vec3::Z], STONE.k(0.74 + 0.34 * q)) } } for i in 0..5 { k.b(vec3(-2.0 + i as f32, 1.44, 0.0), vec3(0.98, 0.13, 0.54), 0.02, SLATE.k(1.02 + 0.12 * hash2(i, 1, 1))) }
}
/// Paving that runs out, 5 x 5 m: whole slabs at -X, single ones sunk askew towards +X, grass in the joints.
fn slate_broken(k: &mut K) {
    k.jit = 0.04; let n = 5; let mut lf = MeshData::new(); for j in 0..n { for i in 0..n { let (u, q, r) = ((i as f32 + 0.5) / n as f32, hash2(i, j, 21), hash2(j, i, 22)); if q < (u - 0.18) * 1.15 { continue } let c = vec3(-2.5 + 5.0 * u + (r - 0.5) * 0.5 * u, -0.05 - 0.07 * u * r, -2.5 + 5.0 * (j as f32 + 0.5) / n as f32 + (q - 0.5) * 0.5 * u); let z = lerp(0.97, 0.55 + 0.35 * r, u); k.br(c, vec3(z, 0.12, z * (0.8 + 0.2 * q)), 0.02, Quat::from_euler(EulerRot::YXZ, (r - 0.5) * 1.3 * u, (q - 0.5) * 0.1 * u, (r - 0.5) * 0.1 * u), FLAG.k(0.8 + 0.28 * r)) } }
    let m = match k.lod { 0 => 150, 1 => 60, _ => 0 }; for i in 0..m { let (a, b, h) = (hash2(i, 1, 31), hash2(i, 2, 31), hash2(i, 3, 31)); let u = a.sqrt(); let p = vec3(-2.5 + 5.0 * u, -0.08, (b - 0.5) * 5.0); let y = h * 6.3; let d = vec3(y.cos() * 0.4, 1.0, y.sin() * 0.4).normalize(); leaf(&mut lf, p, d, vec3(y.sin(), 0.3, -y.cos()).normalize(), if k.hi() { 0.16 + 0.14 * h } else { 0.3 }, if k.hi() { 0.022 } else { 0.05 }, mul_rgb([0x86, 0xA0, 0x4C], 0.7 + 0.45 * b), 30) } if m > 0 { k.raw(two_sided(lf)) }
}
/// Hand crane for barrels and bales: turning post on a stone foot, jib over the water side (-Z), winch with two cranks.
fn hand_crane(k: &mut K) {
    k.jit = 0.04; k.b(vec3(0.0, 0.25, 0.0), vec3(1.5, 0.5, 1.5), 0.05, SLATE); k.sb(vec3(0.0, 0.25, 0.0), vec3(1.5, 0.5, 1.5)); k.c(vec3(0.0, 0.5, 0.0), 0.34, 0.34, 0.12, 14, 0.02, IRON); k.b(vec3(0.0, 2.3, 0.0), vec3(0.36, 3.5, 0.36), 0.03, WOOD); k.sb(vec3(0.0, 2.2, 0.0), vec3(0.4, 3.6, 0.4)); let tip = vec3(0.0, 4.5, -3.1); k.beam(vec3(0.0, 3.75, 0.5), tip, 0.24, 0.28, 0.03, WOOD); k.beam(vec3(0.0, 1.5, -0.15), vec3(0.0, 4.2, -2.1), 0.18, 0.2, 0.02, WOOD.k(1.1)); k.bands(vec3(0.0, 1.0, 0.0), vec3(0.0, 2.0, 0.0), 0.27, 8);
    k.at(t(0.0, 1.45, 0.46), |k| { k.at(rz(PI * 0.5), |k| { k.c(vec3(0.0, -0.32, 0.0), 0.16, 0.16, 0.64, 12, 0.0, ROPE.k(0.9)); for y in [-0.36f32, 0.32] { k.c(vec3(0.0, y, 0.0), 0.27, 0.27, 0.05, 14, 0.0, IRON) } }); for sg in [-1.0f32, 1.0] { k.b(vec3(sg * 0.22, -0.1, -0.16), vec3(0.06, 0.5, 0.5), 0.0, IRON); k.rod(vec3(sg * 0.36, 0.0, 0.0), vec3(sg * 0.58, 0.0, 0.0), 0.025, 6, IRON); k.rod(vec3(sg * 0.58, 0.0, 0.0), vec3(sg * 0.58, 0.36 * sg, 0.1), 0.025, 6, IRON); k.rod(vec3(sg * 0.58, 0.36 * sg, 0.1), vec3(sg * 0.82, 0.36 * sg, 0.1), 0.03, 6, WOOD) } });
    k.rod(vec3(0.0, 1.6, 0.46), vec3(0.0, 4.02, 0.3), 0.02, 5, ROPE); k.rod(vec3(0.0, 4.02, 0.3), tip + Vec3::Y * 0.12, 0.02, 5, ROPE); k.rod(tip, vec3(0.0, 2.35, -3.1), 0.02, 5, ROPE); k.b(tip, vec3(0.3, 0.34, 0.34), 0.03, IRON); k.b(vec3(0.0, 2.2, -3.1), vec3(0.16, 0.3, 0.2), 0.02, WOOD); if k.lod < 2 { let h: Vec<Vec3> = (0..=6).map(|i| { let a = -0.4 + i as f32 * 0.72; vec3(a.sin() * 0.1, 1.94 + a.cos() * 0.1, -3.1) }).collect(); k.tube(&h, &[0.022], 5, IRON) }
}
/// Five tied bales on two skids, waist to chest high.
fn bale_stack(k: &mut K) {
    k.jit = 0.07; let jute = s(Mat::Fabric, 0xBFA57C); for z in [-0.45f32, 0.45] { k.b(vec3(0.0, 0.06, z), vec3(2.5, 0.12, 0.14), 0.01, DECK) } for (c, a) in [(vec3(-0.62, 0.44, 0.0), 0.02f32), (vec3(0.62, 0.44, 0.02), -0.03), (vec3(-0.58, 1.06, -0.02), -0.05), (vec3(0.64, 1.06, 0.0), 0.07)] { k.at(Mat4::from_translation(c) * ry(a), |k| { k.rb(Vec3::ZERO, vec3(1.18, 0.6, 0.98), 0.12, 3, jute); if k.lod < 2 { for x in [-0.34f32, 0.0, 0.34] { for sg in [-1.0f32, 1.0] { k.b(vec3(x, 0.0, sg * 0.492), vec3(0.03, 0.42, 0.02), 0.0, ROPE.k(0.7)); k.b(vec3(x, sg * 0.302, 0.0), vec3(0.03, 0.02, 0.8), 0.0, ROPE.k(0.7)) } } } }) } k.sb(vec3(0.0, 0.7, 0.0), vec3(2.45, 1.38, 1.0));
}
/// Boat laid keel up on two trestles for tarring, 5 m along X, with the pot and brush beside it.
fn hull_upturned(k: &mut K) {
    k.jit = 0.03; let n = match k.lod { 0 => 16, 1 => 8, _ => 5 }; let hull = s(Mat::WoodRough, 0x5C4436); let f = |u: f32, a: f32| { let w = (1.0 - (u * 2.0 - 1.0).abs().powf(2.6)).max(0.0).sqrt(); let b = 0.78 * w + 0.02; vec3((u - 0.5) * 5.0, 0.62 + 0.62 * (a.sin()).max(0.0).powf(0.7) * (0.35 + 0.65 * w) - 0.1 * (u * 2.0 - 1.0).powi(2), a.cos() * b) }; k.put(two_sided(grid(&lin(0.0, 1.0, n), &lin(0.0, PI, if k.hi() { 8 } else { 4 }), 40.0, f)), hull);
    if k.lod < 2 { let keel: Vec<Vec3> = (0..=8).map(|i| f(0.03 + 0.94 * i as f32 / 8.0, PI * 0.5) + Vec3::Y * 0.03).collect(); for w in keel.windows(2) { k.beam(w[0], w[1], 0.07, 0.1, 0.0, hull.k(1.35)) } for a in [0.0f32, PI] { let g: Vec<Vec3> = (0..=10).map(|i| f(0.02 + 0.96 * i as f32 / 10.0, a)).collect(); for w in g.windows(2) { k.beam(w[0], w[1], 0.07, 0.09, 0.0, s(Mat::WoodPainted, 0x3F8F7C)) } } for a in [0.75f32, 2.39] { let g: Vec<Vec3> = (0..=8).map(|i| f(0.06 + 0.88 * i as f32 / 8.0, a)).collect(); for w in g.windows(2) { k.beam(w[0], w[1], 0.03, 0.04, 0.0, hull.k(0.75)) } } }
    for x in [-2.5f32, 2.5] { k.b(vec3(x * 0.985, 0.72, 0.0), vec3(0.09, 0.42, 0.12), 0.01, hull.k(1.2)) }
    for x in [-1.4f32, 1.4] { k.b(vec3(x, 0.58, 0.0), vec3(0.14, 0.12, 1.7), 0.01, DECK); for z in [-0.6f32, 0.6] { k.rod(vec3(x - 0.2, 0.0, z * 1.15), vec3(x, 0.56, z), 0.045, 6, DECK); k.rod(vec3(x + 0.2, 0.0, z * 1.15), vec3(x, 0.56, z), 0.045, 6, DECK) } } k.lathe(vec3(2.1, 0.0, -1.05), &[(0.16, 0.0), (0.2, 0.05), (0.2, 0.3), (0.17, 0.3), (0.0, 0.24)], 12, IRON); if k.hi() { k.rod(vec3(2.1, 0.2, -1.05), vec3(2.28, 0.55, -0.95), 0.02, 5, DECK) } k.sb(vec3(0.0, 0.62, 0.0), vec3(4.7, 1.2, 1.4));
}
/// Builder's scaffold before a wall, 5 x 1.3 m, two lifts of planks at 2.0 and 4.1 m. Stands in front of the wall face (wall at +Z = 0.8).
fn scaffold(k: &mut K) {
    let cane = s(Mat::Flat, 0xB79A5A); for x in [-2.3f32, 0.0, 2.3] { for z in [-0.6f32, 0.6] { k.rod(vec3(x, 0.0, z), vec3(x + 0.03, 6.1, z), 0.06, 7, cane); k.sc(vec3(x, 0.0, z), 0.06, 6.1) } } for y in [1.9f32, 4.0, 5.1] { for z in [-0.6f32, 0.6] { k.rod(vec3(-2.6, y, z), vec3(2.6, y, z), 0.05, 6, cane.k(0.92)) } if k.lod < 2 { for x in [-2.3f32, 0.0, 2.3] { k.rod(vec3(x, y - 0.06, -0.8), vec3(x, y - 0.06, 0.75), 0.045, 6, cane.k(0.85)) } } }
    k.rod(vec3(-2.3, 0.1, -0.66), vec3(2.3, 4.0, -0.66), 0.045, 6, cane); for y in [1.97f32, 4.07] { let m = if k.lod == 2 { 1 } else { 4 }; let w = 1.12 / m as f32; for i in 0..m { k.b(vec3(0.03 * (i % 2) as f32, y, -0.56 + (i as f32 + 0.5) * w), vec3(5.0, 0.05, w - 0.02), 0.0, DECK.k(0.9 + 0.08 * (i % 3) as f32)) } k.sb(vec3(0.0, y, 0.0), vec3(5.0, 0.08, 1.12)) } if k.hi() { for x in [-2.3f32, 0.0, 2.3] { for y in [1.9f32, 4.0, 5.1] { k.ring(vec3(x, y, -0.6), 0.07, 0.022, 8, ROPE) } } }
}
/// Plank way past a taller house, from one drying deck to the next roof. Origin: edge between deck and tall house, front wall face, terrace level; runs to -X (`_r`: to +X). Up over the deck's rail, level on brackets, down to the tiles.
fn walk(k: &mut K, s0: f32) {
    let p = [vec3(2.35, 0.24, -0.78), vec3(0.15, 1.12, -0.78), vec3(-5.1, 1.12, -0.78), vec3(-6.7, 0.72, -0.78)]; let v = |q: Vec3| vec3(q.x * s0, q.y, q.z); for w in p.windows(2) { let (a, b) = (v(w[0]), v(w[1])); let m = if k.lod == 2 { 1 } else { 3 }; for i in 0..m { let z = if m == 1 { 0.0 } else { (i as f32 - 1.0) * 0.31 }; k.beam(a + Vec3::Z * z - Vec3::Y * 0.04, b + Vec3::Z * z - Vec3::Y * 0.04, if m == 1 { 0.92 } else { 0.29 }, 0.07, 0.0, DECK.k(1.0 + 0.09 * i as f32)) } let (hi, lo) = if a.y >= b.y { (a, b) } else { (b, a) }; k.sramp(hi, lo, 0.94, 0.1) }
    for x in [-0.4f32, -2.5, -4.7] { let x = x * s0; k.b(vec3(x, 0.98, -0.64), vec3(0.12, 0.13, 1.28), 0.01, WOOD); k.beam(vec3(x, 0.12, -0.06), vec3(x, 0.94, -1.05), 0.1, 0.12, 0.0, WOOD.k(1.1)) } if k.lod < 2 { for i in 0..5 { let u = (i as f32 + 0.5) / 5.0; let q = v(p[0].lerp(p[1], u)); k.b(q + Vec3::Y * 0.01, vec3(0.06, 0.04, 0.9), 0.0, WOOD) } }
}
fn roof_walk(k: &mut K) { walk(k, 1.0) }
fn roof_walk_r(k: &mut K) { walk(k, -1.0) }
/// Raised bed 2.6 x 1.1 m behind boards: cabbages at one end, beans on canes at the other.
fn garden_bed(k: &mut K) {
    k.jit = 0.06; for z in [-0.55f32, 0.55] { k.b(vec3(0.0, 0.17, z), vec3(2.6, 0.34, 0.06), 0.01, DECK) } for x in [-1.3f32, 1.3] { k.b(vec3(x, 0.17, 0.0), vec3(0.06, 0.34, 1.1), 0.01, DECK) } k.b(vec3(0.0, 0.14, 0.0), vec3(2.54, 0.26, 1.06), 0.0, s(Mat::Dirt, 0x5B4433)); k.sb(vec3(0.0, 0.17, 0.0), vec3(2.6, 0.34, 1.16)); let mut lf = MeshData::new(); let m = match k.lod { 0 => 14, 1 => 7, _ => 2 };
    for i in 0..6 { let c = vec3(-1.05 + 0.4 * (i % 3) as f32, 0.3, if i < 3 { -0.26 } else { 0.26 }); for j in 0..m { let a = j as f32 * 2.4; let e = 0.25 + 0.75 * j as f32 / m as f32; let d = vec3(a.cos() * e, 1.1 - e * 0.8, a.sin() * e).normalize(); leaf(&mut lf, c, d, vec3(-a.cos(), 0.7, -a.sin()).normalize(), 0.2, 0.075, mul_rgb([0x7E, 0xA8, 0x62], 0.75 + 0.3 * hash2(i, j, 4)), 8) } }
    for i in 0..3 { let x = 0.35 + 0.38 * i as f32; for sg in [-1.0f32, 1.0] { k.rod(vec3(x, 0.25, sg * 0.36), vec3(x, 1.75, 0.0), 0.018, 5, s(Mat::Flat, 0xB79A5A)); for j in 0..m * 2 { let u = j as f32 / (m * 2) as f32; let h = hash2(j, i * 2 + (sg > 0.0) as i32, 6); let a = h * 6.3; leaf(&mut lf, vec3(x, lerp(0.35, 1.7, u), sg * 0.36 * (1.0 - u)), vec3(a.cos(), -0.2, a.sin()).normalize(), vec3(0.0, 0.8, sg * 0.6).normalize(), 0.14, 0.05, mul_rgb([0x56, 0x8E, 0x40], 0.7 + 0.5 * h), 14) } } } k.raw(two_sided(lf));
}

/// The lamplighters' rack, 3.4 m wide, back against a wall (+Z): twelve pegs, one for each line of the mast. Eleven carry a coil and a float; on the twelfth somebody hangs his lunch tin.
fn line_rack(k: &mut K) {
    k.b(vec3(0.0, 1.45, 0.06), vec3(3.4, 1.7, 0.06), 0.01, WOOD.k(1.25)); for y in [0.62f32, 1.45, 2.28] { k.b(vec3(0.0, y, 0.02), vec3(3.5, 0.1, 0.1), 0.01, WOOD) } for x in [-1.7f32, 1.7] { k.b(vec3(x, 1.18, 0.02), vec3(0.12, 2.36, 0.14), 0.02, WOOD) } k.sb(vec3(0.0, 1.2, 0.03), vec3(3.5, 2.4, 0.16));
    for i in 0..12 { let c = vec3(-1.4 + 0.56 * (i % 6) as f32, if i < 6 { 2.1 } else { 1.27 }, 0.0); k.rod(c, c + vec3(0.0, 0.03, -0.17), 0.022, 6, IRON); if i < 11 { if k.lod < 2 { for j in 0..3 { let r = 0.17 - 0.012 * j as f32; let p: Vec<Vec3> = (0..=14).map(|e| { let a = e as f32 / 14.0 * 2.0 * PI; c + vec3(a.sin() * r * 0.72, -r * 1.25 + a.cos() * r * 1.25, -0.05 - 0.035 * j as f32) }).collect(); k.tube(&p, &[0.018], 5, ROPE.k(0.9 + 0.06 * (i % 3) as f32)) } } k.ball(c + vec3(0.0, -0.5, -0.09), 0.085, 9, PERS) }
        else { let tin = s(Mat::MetalPainted, 0x5E8A94); k.c(c + vec3(0.0, -0.42, -0.12), 0.1, 0.1, 0.2, 12, 0.01, tin); k.c(c + vec3(0.0, -0.22, -0.12), 0.106, 0.1, 0.035, 12, 0.01, tin.k(1.2)); if k.lod < 2 { let p: Vec<Vec3> = (0..=8).map(|e| { let a = e as f32 / 8.0 * PI; c + vec3(a.cos() * 0.1, -0.22 + a.sin() * 0.22, -0.12) }).collect(); k.tube(&p, &[0.009], 4, IRON) } } }
}
pub const PROPS: &[Prop] = &[px("mast", mast, 18.0, 6.0, false, true), px("fan", fan, 40.0, 0.0, false, true), px("fan_lines", fan_lines, 40.0, 0.0, false, true), p("house_lantern", house_lantern, 0.75), px("work_boat", work_boat, 4.0, 1.6, false, false), p("screen_wall", screen_wall, 2.4),
    px("quay_wall", quay_wall, 3.0, 2.0, false, false), px("quay_fender", quay_fender, 3.0, 2.0, false, false), px("mole_deck", mole_deck, 4.0, 2.5, false, false), p("parapet", parapet, 2.5), px("lantern_stand", lantern_stand, 2.4, 0.4, false, false), px("net_rack", net_rack, 2.8, 1.5, false, false), px("sail_awning", sail_awning, 2.8, 1.5, false, false), px("high_wall", high_wall, 4.4, 2.5, false, false), px("quay_stair", quay_stair, 4.5, 2.5, false, false), px("quay_stair_l", quay_stair_l, 4.5, 2.5, false, false), px("great_stair", great_stair, 7.0, 4.0, false, false), px("upper_stair", upper_stair, 5.0, 3.0, false, false), px("slate_10", slate_10, 3.0, 3.0, true, true), px("slate_5", slate_5, 3.0, 3.0, true, true), px("slate_drain", slate_drain, 3.0, 3.0, true, true), p("fish_boxes", fish_boxes, 0.95), p("bollard", bollard, 1.1), p("drying_trays", drying_trays, 1.8), px("stilts", stilts, 3.4, 2.5, false, false), px("bridge_leaf", bridge_leaf, 5.0, 2.5, false, false), p("bamboo_tub", bamboo_tub, 1.6), p("camellia_tub", camellia_tub, 0.9), px("creeper", creeper, 2.4, 0.0, false, false), px("drying_sail", drying_sail, 5.0, 0.3, false, false),
    px("street_gate", street_gate, 5.5, 3.0, false, false), px("yard_wall", yard_wall, 2.6, 1.5, false, false), px("slate_broken", slate_broken, 3.5, 2.0, true, false), px("hand_crane", hand_crane, 3.6, 1.5, false, false), p("bale_stack", bale_stack, 1.4), px("hull_upturned", hull_upturned, 2.6, 1.0, false, false), px("scaffold", scaffold, 3.6, 1.5, false, false), px("roof_walk", roof_walk, 5.0, 1.5, false, false), px("roof_walk_r", roof_walk_r, 5.0, 1.5, false, false), p("garden_bed", garden_bed, 1.4), p("line_rack", line_rack, 1.8)];
