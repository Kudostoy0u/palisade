//! Meshes of High Camp and the old station in region `high`, registered as `high/<name>` beside `region_high.rs`: what a camp at this height needs. `r_high.rs` places them.
//! Front is -Z. What leans on a building (porch, rack, desk, bunk) has its back at +Z. Every part of the snow reaches below y = 0, so small steps in the ground stay hidden.
use crate::clutter::{p, px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::PI;

const SNOW: S = s(Mat::Snow, 0xF3F8FD);
const SNOW_B: S = s(Mat::Snow, 0xD3E3F3);
const ICE: S = s(Mat::Plastic, 0x9FD2EC);
const LOG: S = s(Mat::WoodRough, 0x46527C);
const LOG_D: S = s(Mat::WoodRough, 0x33406A);
const PLANK: S = s(Mat::WoodPlanks, 0xC6A27A);
const PLANK_I: S = s(Mat::WoodPlanks, 0x56638F);
const BOARD: S = s(Mat::WoodRough, 0xB98C62);
const STONE: S = s(Mat::Rock, 0xB9B3C4);
const ROPE: S = s(Mat::Fabric, 0xD9C79C);
const WOOL_C: S = s(Mat::Fabric, 0xE2694C);
const WOOL_I: S = s(Mat::Fabric, 0x33457A);
const WOOL_T: S = s(Mat::Fabric, 0x3C9C98);
const WOOL_W: S = s(Mat::Fabric, 0xEFE6D2);
const WOOL_Y: S = s(Mat::Fabric, 0xE0B04C);
const LEATHER: S = s(Mat::Fabric, 0x7A4E34);
const IRON: S = s(Mat::MetalPainted, 0x3A3F4C);
const PAPER: S = s(Mat::Fabric, 0xF4EEDC);

pub const PROPS: &[Prop] = &[
    px("storm_porch", storm_porch, 3.2, 1.6, false, true), px("snow_wall", snow_wall, 3.0, 1.4, false, false), px("snow_wall_start", snow_wall_start, 1.6, 1.4, false, false), px("roof_ropes", roof_ropes, 6.5, 2.4, false, true), p("fuel_sled", fuel_sled, 2.6), px("ski_rack", ski_rack, 1.8, 1.2, false, false),
    px("watch_desk", watch_desk, 2.8, 1.4, false, false), px("watch_bunk", watch_bunk, 1.8, 1.2, false, false), px("rescue_sled", rescue_sled, 2.8, 1.4, false, false), px("snow_den", snow_den, 4.6, 1.8, false, true), px("flag_line", flag_line, 4.8, 2.0, false, true),
];

// ---------- shared pieces ----------
/// Thin sheet seen from both sides: the faces lie 8 mm apart, so neither flickers through the other.
fn sheet(m: MeshData) -> MeshData { let mut o = two_sided(m); for v in &mut o.verts { let q = v.p() + v.n() * 0.004; v.pos = q.into() } o }
/// Low heap of blown snow, `l` along X, `w` along Z, crest `h` over y = 0; its rim lies 0.35 m below ground.
fn mound(k: &mut K, c: Vec3, l: f32, w: f32, h: f32, sd: i32) {
    let n = match k.lod { 0 => 12, 1 => 7, _ => 4 };
    let m = grid(&lin(-1.0, 1.0, n), &lin(-1.0, 1.0, n), 180.0, |v, u| { let (x, z) = (u * (1.0 - v * v * 0.5).sqrt(), v * (1.0 - u * u * 0.5).sqrt()); let e = (1.0 - x * x - z * z).max(0.0); let q = 0.8 + 0.4 * fbm2(vec2(u * 1.7 + sd as f32, v * 1.7), 2, sd as u32); vec3(x * l * 0.55, (h + 0.35) * e.powf(0.8) * q - 0.35, z * w * 0.55) });
    k.put(m.at(c), SNOW);
}
/// One cut block of snow by its centre, tilted a little.
fn cut(k: &mut K, c: Vec3, size: Vec3, i: i32) { let q = hash2(i, 5, 17); k.br(c, size, 0.05, Quat::from_rotation_y(0.05 * (q - 0.5)) * Quat::from_rotation_z(0.03 * (hash2(i, 6, 17) - 0.5)), if q > 0.66 { SNOW_B } else { SNOW.k(0.97 + 0.03 * q) }) }
/// Rope between two points, hanging by `sag`.
fn rope(k: &mut K, a: Vec3, b: Vec3, sag: f32, r: f32) { let n = if sag < 0.01 || k.lod == 2 { 2 } else if k.hi() { 12 } else { 6 }; let v: Vec<Vec3> = (0..=n).map(|i| { let q = i as f32 / n as f32; a.lerp(b, q) - Vec3::Y * sag * 4.0 * q * (1.0 - q) }).collect(); k.tube(&v, &[r], 5, ROPE) }
/// Boot hung upside down to dry: the opening at the origin, the sole 0.42 m above, the toe towards -Z.
fn boot(k: &mut K, c: S) { k.c(Vec3::ZERO, 0.075, 0.062, 0.31, 8, 0.01, c); k.c(Vec3::ZERO, 0.083, 0.083, 0.05, 8, 0.01, WOOL_W); k.rb(vec3(0.0, 0.345, -0.055), vec3(0.115, 0.11, 0.27), 0.04, 2, c); k.b(vec3(0.0, 0.405, -0.05), vec3(0.125, 0.035, 0.29), 0.01, BLACK) }
/// Mitten hung by its cuff: the cuff's top at the origin.
fn mitten(k: &mut K, c: S) { k.b(vec3(0.0, -0.05, 0.0), vec3(0.11, 0.1, 0.05), 0.015, WOOL_W); k.rb(vec3(0.0, -0.18, 0.0), vec3(0.125, 0.19, 0.06), 0.028, 2, c); k.rbr(vec3(0.078, -0.14, 0.0), vec3(0.05, 0.11, 0.045), 0.02, 2, Quat::from_rotation_z(-0.5), c) }
/// Snow shovel standing on its blade, 1.35 m, the scoop to -Z.
fn shovel(k: &mut K, c: S) { let m = grid(&lin(-1.0, 1.0, 4), &lin(0.0, 1.0, 3), 60.0, |u, v| vec3(-u * (0.19 - 0.02 * v), 0.42 * v, -0.07 * (1.0 - u * u) * (1.0 - 0.4 * v) + 0.05)); k.put(sheet(m), c); k.rod(vec3(0.0, 0.3, 0.02), vec3(0.0, 1.22, 0.03), 0.02, 6, TIMBER); k.b(vec3(0.0, 1.35, 0.03), vec3(0.16, 0.035, 0.035), 0.01, TIMBER_D); for x in [-0.065f32, 0.065] { k.beam(vec3(0.0, 1.21, 0.03), vec3(x, 1.35, 0.03), 0.025, 0.025, 0.0, TIMBER_D) } }
/// Hand saw for ice, tip down at the origin, 1.55 m: a tapered toothed blade and a cross grip.
fn hand_saw(k: &mut K) { let n = if k.hi() { 14 } else { 5 }; let mut v = vec![vec2(-0.07, 1.15), vec2(-0.035, 0.0), vec2(0.03, 0.0)]; for i in 0..n { let (a, b) = (i as f32 / n as f32, (i as f32 + 0.55) / n as f32); v.push(vec2(0.04 + 0.06 * a, 1.1 * a + 0.02)); v.push(vec2(0.075 + 0.06 * b, 1.1 * b)) } v.push(vec2(0.1, 1.15)); k.ex(&v, 0.012, 0.0, Mat4::IDENTITY, CHROME); k.rod(vec3(0.015, 1.1, 0.0), vec3(0.015, 1.52, 0.0), 0.024, 6, TIMBER_D); k.rod(vec3(-0.2, 1.53, 0.0), vec3(0.23, 1.53, 0.0), 0.026, 6, CORAL) }
/// Runners and deck of a hauling sledge, 3.9 m, bow to -Z, deck top at 0.51.
fn sledge(k: &mut K) {
    k.mir(|k| { k.pipe(&[vec3(0.62, 0.72, -2.25), vec3(0.62, 0.25, -1.98), vec3(0.62, 0.07, -1.35), vec3(0.62, 0.07, 1.95)], 0.35, 0.07, 6, LOG_D); for z in [-1.2f32, 0.2, 1.6] { k.b(vec3(0.62, 0.25, z), vec3(0.12, 0.34, 0.18), 0.03, LOG) } k.beam(vec3(0.62, 0.46, -1.5), vec3(0.62, 0.46, 1.85), 0.1, 0.09, 0.02, LOG); k.beam(vec3(0.62, 0.5, -1.45), vec3(0.62, 0.72, -2.2), 0.07, 0.07, 0.01, LOG) });
    k.rod(vec3(-0.68, 0.72, -2.23), vec3(0.68, 0.72, -2.23), 0.045, 6, LOG); for i in 0..9 { k.b(vec3(0.0, 0.485, -1.4 + i as f32 * 0.4), vec3(1.5, 0.05, 0.32), 0.012, if i % 4 == 2 { BOARD } else { PLANK }) }
}

// ---------- at the houses ----------
/// Storm porch before a kit door: origin on the wall line at the floor, wall to +Z, 3.4 m wide, 3.1 m deep, open to the house. Coral double doors stand open to -Z, the house door is the second pair.
/// Between them the crew dries boots and mittens. Its gable clears the kit's door hood. The +X side has a firing window.
fn storm_porch(k: &mut K) {
    let (w, d, side, top) = (1.62f32, 3.1f32, 2.62f32, 4.0f32); let g = -0.14f32; let len = d + g; let mid = g - len * 0.5; k.jit = 0.04;
    k.b(vec3(0.0, -0.05, mid), vec3(w * 2.0, 0.1, len), 0.0, PLANK); k.b(vec3(0.0, -0.5, mid), vec3(w * 2.0 + 0.1, 0.8, len + 0.02), 0.03, LOG_D); k.sb(vec3(0.0, -0.45, mid), vec3(w * 2.0, 0.9, len));
    // corner posts, plates, side walls in upright boards; the +X wall has the window
    for x in [-w, w] { for z in [g - 0.09, -d + 0.09] { k.b(vec3(x, side * 0.5 - 0.1, z), vec3(0.2, side + 0.2, 0.2), 0.03, LOG) } k.b(vec3(x, side, mid), vec3(0.22, 0.18, len + 0.24), 0.03, LOG) }
    let n = if k.hi() { 11 } else if k.lod == 1 { 6 } else { 3 }; let bw = (len - 0.3) / n as f32; let (w0, w1) = (-2.25f32, -1.2f32);
    for x in [-w, w] { k.b(vec3(x, 0.02, mid), vec3(0.16, 0.22, len - 0.1), 0.02, LOG_D); if x < 0.0 { k.b(vec3(x, 1.3, mid), vec3(0.03, 2.6, len - 0.1), 0.0, LOG_D) } else { for (y, h) in [(0.56f32, 1.14f32), (2.27, 0.58)] { k.b(vec3(x, y, mid), vec3(0.03, h, len - 0.1), 0.0, LOG_D) } for (z, l) in [(-0.62f32, 1.0f32), (-2.74, 0.8)] { k.b(vec3(x, 1.55, z), vec3(0.03, 0.9, l), 0.0, LOG_D) } } for i in 0..n { let z = g - 0.15 - (i as f32 + 0.5) * bw; let c = PLANK_I.k(0.92 + 0.2 * hash2(i, x as i32, 31)); if x > 0.0 && z > w0 && z < w1 { k.b(vec3(x, 0.56, z), vec3(0.08, 1.16, bw * 0.97), 0.012, c); k.b(vec3(x, 2.27, z), vec3(0.08, 0.6, bw * 0.97), 0.012, c) } else { k.b(vec3(x, 1.3, z), vec3(0.08, 2.64, bw * 0.97), 0.012, c) } } }
    k.b(vec3(w, 1.16, -1.73), vec3(0.24, 0.09, 1.3), 0.02, CREAM); k.b(vec3(w, 1.98, -1.73), vec3(0.16, 0.09, 1.3), 0.02, CREAM); for z in [-2.33f32, -1.13] { k.b(vec3(w, 1.57, z), vec3(0.16, 0.8, 0.09), 0.02, CREAM) }
    k.sb(vec3(-w, side * 0.5, mid), vec3(0.16, side, len)); k.sb(vec3(w, 0.56, mid), vec3(0.16, 1.2, len)); k.sb(vec3(w, 2.3, mid), vec3(0.16, 0.66, len)); k.sb(vec3(w, 1.57, -0.63), vec3(0.16, 0.9, 0.98)); k.sb(vec3(w, 1.57, -2.72), vec3(0.16, 0.9, 0.78));
    // front: a panel on each side of the opening, lintel, gable
    for x in [-1.0f32, 1.0] { k.b(vec3(x * 1.19, 1.25, -d + 0.05), vec3(0.72, 2.6, 0.09), 0.015, PLANK_I); k.b(vec3(x * 0.84, 1.2, -d), vec3(0.14, 2.5, 0.22), 0.025, CREAM); k.sb(vec3(x * 1.21, 1.3, -d + 0.05), vec3(0.82, 2.7, 0.18)) }
    k.b(vec3(0.0, 2.5, -d), vec3(1.86, 0.18, 0.24), 0.03, CREAM); k.sb(vec3(0.0, 2.95, -d + 0.05), vec3(2.6, 0.95, 0.18)); k.ex(&[vec2(-w, side - 0.1), vec2(w, side - 0.1), vec2(0.0, top - 0.16)], 0.09, 0.0, t(0.0, 0.0, -d + 0.06), PLANK_I.k(1.1)); k.mir(|k| k.beam(vec3(1.62, side + 0.05, g - 0.1), vec3(0.0, top - 0.1, g - 0.1), 0.1, 0.14, 0.02, LOG));
    k.at(t(0.0, 2.98, -d - 0.03), |k| { k.board(Vec3::ZERO, 1.6, 0.34, 0.05, INK, Some(CREAM)); k.text(vec3(0.0, 0.0, -0.035), "DRY YOUR FEET", 0.125, 0.02, CREAM) });
    // roof: ink boards, a thick blanket of snow that hangs over the eaves, icicles, a weighing pole on each side with ropes and hanging stones
    let (e, y0, z0, z1) = (2.02f32, side - 0.24, g, -d - 0.42); for sd in [-1.0f32, 1.0] { let a = vec3(sd * e, y0, 0.0); let b = vec3(0.0, top - 0.06, 0.0); let dir = b - a; let l = dir.length(); let ang = (dir.y / dir.x).atan();
        k.at(t((a.x + b.x) * 0.5, (a.y + b.y) * 0.5, (z0 + z1) * 0.5) * rz(ang), |k| { k.b(Vec3::ZERO, vec3(l, 0.09, z0 - z1), 0.02, INK); k.sb(Vec3::ZERO, vec3(l, 0.14, z0 - z1)) });
        let (nu, nv) = match k.lod { 0 => (9, 14), 1 => (5, 7), _ => (3, 3) }; let thick = |u: f32, z: f32| 0.09 + 0.3 * smoothstep(0.0, 0.16, u) * (0.75 + 0.5 * fbm2(vec2(u * 2.0 + sd, z * 1.1), 2, 23)); let at = |u: f32, up: f32, z: f32| { let q = a.lerp(b, u); vec3(q.x + sd * 0.05 * (1.0 - u), q.y + up, z) };
        k.put(grid(&lin(0.0, 1.0, nu), &lin(0.0, 1.0, nv), 80.0, |u, v| { let z = if sd < 0.0 { lerp(z0 - 0.02, z1 + 0.03, v) } else { lerp(z1 + 0.03, z0 - 0.02, v) }; at(u, thick(u, z), z) }), SNOW);
        for z in [z1 + 0.03, z0 - 0.02] { let m = grid(&lin(0.0, 1.0, nu), &[0.0, 1.0], 40.0, |u, v| at(u, if v > 0.5 { 0.03 } else { thick(u, z) }, z)); k.put(sheet(m), SNOW_B) }
        k.b(vec3(sd * (e + 0.03), y0 + 0.02, (z0 + z1) * 0.5), vec3(0.07, 0.17, z0 - z1 - 0.02), 0.02, SNOW_B); let n = if k.hi() { 13 } else if k.lod == 1 { 6 } else { 0 }; for i in 0..n { let q = hash2(i, sd as i32, 77); if q < 0.25 { continue } let z = z0 - 0.15 - (z0 - z1 - 0.3) * (i as f32 + 0.5 * q) / n as f32; k.cone(vec3(sd * (e + 0.02), y0 - 0.03, z), vec3(sd * (e + 0.02), y0 - 0.12 - 0.34 * q, z), 0.028, 0.004, 5, ICE) }
        k.beam(at(0.42, 0.46, z0 - 0.2), at(0.42, 0.46, z1 + 0.2), 0.14, 0.14, 0.03, LOG); for z in [-0.9f32, -2.7] { k.tube(&[at(-0.02, 0.12, z), at(0.2, 0.45, z), at(0.42, 0.56, z), at(0.7, 0.46, z), at(1.0, 0.44, z)], &[0.022], 5, ROPE); k.rod(at(-0.02, 0.12, z), vec3(sd * 2.02, 1.75, z), 0.02, 5, ROPE); k.rb(vec3(sd * 2.0, 1.6, z), vec3(0.26, 0.34, 0.3), 0.1, 2, STONE) } }
    // the leaves, swung out: the right one all the way, the left one caught by a drift
    for (sd, a) in [(1.0f32, 1.95f32), (-1.0, 1.35)] { let u = vec3(-a.cos() * sd, 0.0, -a.sin()); let c = vec3(sd * 0.8, 1.18, -d - 0.1) + u * 0.39; k.at(t(c.x, c.y, c.z) * ry((-u.z).atan2(u.x)), |k| {
        for i in 0..4 { k.b(vec3(-0.285 + i as f32 * 0.19, 0.0, 0.0), vec3(0.183, 2.28, 0.06), 0.012, CORAL.k(0.95 + 0.04 * i as f32)) } for f in [-1.0f32, 1.0] { for y in [-0.85f32, 0.8] { k.b(vec3(0.0, y, f * 0.045), vec3(0.7, 0.13, 0.04), 0.012, CREAM) } k.beam(vec3(-0.3, -0.78, f * 0.044), vec3(0.3, 0.73, f * 0.044), 0.032, 0.12, 0.01, CREAM); k.b(vec3(0.3, 0.02, f * 0.07), vec3(0.05, 0.34, 0.06), 0.015, DARK) }
        k.sb(Vec3::ZERO, vec3(0.78, 2.3, 0.1)) }) }
    // drying: boots on pegs over a slatted bench, mittens on a line, one lamp
    k.b(vec3(-1.33, 0.44, -1.6), vec3(0.42, 0.06, 2.3), 0.015, PLANK); for z in [-2.6f32, -1.6, -0.6] { k.b(vec3(-1.35, 0.2, z), vec3(0.34, 0.42, 0.08), 0.015, LOG) } k.b(vec3(-1.52, 1.0, -1.6), vec3(0.06, 0.12, 2.3), 0.015, BOARD); k.sb(vec3(-1.34, 0.24, -1.6), vec3(0.42, 0.48, 2.3));
    if k.lod < 2 { for (i, z) in [-2.55f32, -2.3, -1.85, -1.6, -1.15, -0.9].into_iter().enumerate() { let c = [LEATHER, s(Mat::Fabric, 0x3E4A6E), s(Mat::Fabric, 0xC08A4A)][i / 2]; k.rod(vec3(-1.5, 1.0, z), vec3(-1.3, 1.08, z), 0.018, 5, TIMBER); k.at(t(-1.32, 1.02, z) * ry(-PI * 0.5) * rx(0.12), |k| boot(k, c)) } for (i, z) in [-2.4f32, -1.4].into_iter().enumerate() { k.at(t(-1.36, 0.9, z) * ry(1.4 + i as f32 * 0.4) * rx(PI), |k| boot(k, LEATHER)) }
        rope(k, vec3(-1.5, 2.36, -2.85), vec3(-1.5, 2.36, -0.3), 0.1, 0.012); for (i, z) in [-2.6f32, -2.42, -1.95, -1.77, -1.3, -1.12, -0.65].into_iter().enumerate() { let y = 2.35 - 0.1 * (1.0 - ((z + 1.57) / 1.28f32).powi(2)); k.at(t(-1.47, y, z) * ry(-PI * 0.5) * rz(0.12 * (hash2(i as i32, 2, 9) - 0.5)), |k| mitten(k, [WOOL_C, WOOL_T, WOOL_I, WOOL_Y][i / 2])) } }
    k.rod(vec3(0.0, top - 0.2, -2.1), vec3(0.0, 3.35, -2.1), 0.012, 4, DARK); k.c(vec3(0.0, 3.13, -2.1), 0.13, 0.08, 0.22, 9, 0.02, LAMP); k.c(vec3(0.0, 3.35, -2.1), 0.16, 0.05, 0.07, 9, 0.01, INK);
    // step, banks against both sides and the caught leaf
    k.b(vec3(0.0, -0.21, -d - 0.32), vec3(1.7, 0.16, 0.6), 0.03, PLANK); k.sramp(vec3(0.0, -0.62, -d - 1.5), vec3(0.0, -0.02, -d), 1.7, 0.3); mound(k, vec3(-1.95, -0.2, -1.9), 1.3, 3.6, 0.85, 3); mound(k, vec3(1.95, -0.2, -1.6), 1.2, 3.0, 0.65, 8); mound(k, vec3(-1.5, -0.3, -3.7), 1.5, 1.5, 0.6, 12);
}
/// One 5 m bay of a gabled kit roof (ridge along X, 10 m deep) under snow: origin on the ridge line at wall-top height, that is `roof_ridge` less 2.5 m. Poles and stones weigh it down, ropes go over the ridge.
/// On the +Z side they are guyed to the ground (they run on 9 m below the eaves, so the snow swallows them at one storey as well as at two); on the -Z side they carry stones 3 m up, so a door may lie there.
fn roof_ropes(k: &mut K) {
    let y = |z: f32| 2.77 - 0.5 * z; let (n, r) = match k.lod { 0 => (18, 14), 1 => (8, 7), _ => (3, 3) }; let tie = |x: f32| 1.0 - (x / 2.5).powi(4); let foot = |x: f32, sd: f32| 5.42 - tie(x) * 0.32 * fbm2(vec2(x * 0.9 + sd * 4.0, 2.0), 2, 41).abs() - tie(x) * 0.55 * smoothstep(0.35, 0.75, fbm2(vec2(x * 0.55 + sd * 9.0, 7.0), 1, 43));
    let thick = |x: f32, q: f32, sd: f32| (0.04 + 0.25 * smoothstep(0.0, 0.1, 1.0 - q)) * (0.85 + 0.5 * tie(x) * fbm2(vec2(x * 0.7, q * 3.0 + sd * 3.0), 2, 47));
    for sd in [-1.0f32, 1.0] {
        k.put(grid(&lin(-2.5, 2.5, n), &lin(0.0, 1.0, r), 70.0, |x, q| { let x = -x * sd; let z = foot(x, sd) * q; vec3(x, y(z) + 0.02 + thick(x, q, sd) + 0.1 * (1.0 - q).powi(6), sd * z) }), SNOW);
        let m = grid(&lin(-2.5, 2.5, n), &[0.0, 1.0], 60.0, |x, v| { let f = foot(x, sd); vec3(x, y(f) + 0.02 + (1.0 - v) * thick(x, 1.0, sd) - 0.11 * v, sd * (f + 0.02 * v)) }); k.put(sheet(m), SNOW_B);
        for x in [-2.5f32, 2.5] { k.put(sheet(grid(&lin(0.0, 1.0, r), &[0.0, 1.0], 40.0, |q, v| { let z = foot(x, sd) * q; vec3(x, y(z) + if v > 0.5 { 0.0 } else { 0.02 + thick(x, q, sd) + 0.1 * (1.0 - q).powi(6) }, sd * z) })), SNOW_B) }
        k.sramp(vec3(0.0, y(5.3) + 0.16, sd * 5.3), vec3(0.0, y(0.0) + 0.16, 0.0), 5.0, 0.12);
        for (i, z) in [4.1f32, 1.7].into_iter().enumerate() { k.beam(vec3(-2.3, y(z) + 0.38, sd * z), vec3(2.3, y(z) + 0.38 + 0.03 * i as f32, sd * (z + 0.08)), 0.17, 0.17, 0.05, if i == 0 { LOG } else { BOARD }) }
        for x in [-1.9f32, 1.85] { let q = |z: f32, up: f32| vec3(x, y(z) + up, sd * z); k.tube(&[q(0.0, 0.42), q(1.4, 0.33), q(1.7, 0.49), q(2.0, 0.33), q(3.8, 0.32), q(4.1, 0.49), q(4.4, 0.32), q(5.55, 0.12)], &[0.026], 5, ROPE); if sd > 0.0 { k.rod(q(5.55, 0.12), vec3(x, -9.0, 8.3), 0.024, 5, ROPE) } else { k.rod(q(5.55, 0.12), vec3(x, -0.6, -5.57), 0.024, 5, ROPE); k.rb(vec3(x, -0.66, -5.57), vec3(0.34, 0.4, 0.3), 0.11, 2, STONE) }
            k.at(t(x * 0.55, y(4.55) + 0.36, sd * 4.55) * ry(x * 3.0), |k| k.rb(Vec3::ZERO, vec3(0.5, 0.26, 0.4), 0.1, 2, STONE)) }
        let n = if k.hi() { 12 } else if k.lod == 1 { 6 } else { 0 }; for i in 0..n { let h = hash2(i, sd as i32, 53); if h < 0.35 { continue } let x = -2.4 + 4.8 * (i as f32 + h * 0.6) / n as f32; let f = 5.5; k.cone(vec3(x, y(f) + 0.02, sd * f), vec3(x, y(f) - 0.1 - 0.45 * h, sd * f), 0.034, 0.004, 5, ICE) }
    }
}
/// Rack by the door, 2.7 m, back to +Z: four pairs of skis, one gap, sticks, two shovels, snowshoes, a rope.
fn ski_rack(k: &mut K) {
    for x in [-1.3f32, 1.3] { k.b(vec3(x, 0.75, 0.12), vec3(0.12, 2.3, 0.12), 0.02, LOG); k.beam(vec3(x, 0.02, -0.34), vec3(x, 0.72, 0.1), 0.08, 0.1, 0.01, LOG_D) } for (y, z) in [(1.62f32, 0.04f32), (0.5, 0.02)] { k.b(vec3(0.0, y, z), vec3(2.72, 0.13, 0.07), 0.015, BOARD) } k.b(vec3(0.0, 0.06, -0.16), vec3(2.72, 0.07, 0.36), 0.015, PLANK); if k.hi() { for i in 0..9 { let x = -1.16 + i as f32 * 0.22; k.rod(vec3(x, 1.62, 0.02), vec3(x, 1.66, -0.17), 0.014, 5, TIMBER_D) } }
    for (i, (x, c)) in [(-1.05f32, CORAL), (-0.61, TEAL), (0.27, AMBER), (0.71, CREAM)].into_iter().enumerate() { let h = 1.86 + 0.09 * hash2(i as i32, 4, 3); for s in [-0.058f32, 0.058] { let q = 0.02 * (hash2(i as i32, (s * 100.0) as i32, 6) - 0.5); k.beam(vec3(x + s, 0.1, -0.2), vec3(x + s + q, h, -0.05), 0.088, 0.03, 0.006, c); k.beam(vec3(x + s + q, h - 0.01, -0.05), vec3(x + s + q, h + 0.17, -0.12), 0.076, 0.022, 0.004, c); k.b(vec3(x + s, 0.86, -0.165), vec3(0.075, 0.24, 0.05), 0.01, DARK) } k.b(vec3(x, 1.3, -0.12), vec3(0.23, 0.05, 0.09), 0.01, LEATHER) }
    for (x, c) in [(-0.86f32, CORAL), (-0.8, CORAL), (0.47, INK), (0.53, INK)] { k.rod(vec3(x, 0.1, -0.24), vec3(x + 0.02, 1.36, -0.02), 0.012, 5, GALV); k.c(vec3(x + 0.017, 1.24, -0.04), 0.02, 0.022, 0.15, 6, 0.0, c); k.at(t(x, 0.24, -0.215), |k| k.ring(Vec3::ZERO, 0.055, 0.009, 9, DARK)) }
    k.at(t(-0.2, 0.1, -0.2) * rx(0.1), |k| shovel(k, CORAL)); k.at(t(1.1, 0.1, -0.2) * rx(0.1) * rz(-0.06), |k| shovel(k, GALV));
    // snowshoes and a coil on the outer posts
    if k.lod < 2 { for (x, r) in [(-1.42f32, 0.16f32), (-1.52, -0.1)] { k.at(t(x, 1.12, -0.02) * ry(PI * 0.5) * rz(r) * rx(PI * 0.5) * Mat4::from_scale(vec3(0.8, 1.0, 1.9)), |k| { k.ring(Vec3::ZERO, 0.19, 0.016, 14, TIMBER); for j in -2..=2 { let q = j as f32 * 0.065; k.rod(vec3(-0.17, 0.0, q), vec3(0.17, 0.0, q), 0.006, 4, ROPE) } k.b(vec3(0.0, 0.01, 0.0), vec3(0.1, 0.02, 0.09), 0.0, LEATHER) }) } } k.at(t(1.41, 1.3, 0.1) * rz(PI * 0.5), |k| for i in 0..3 { k.ring(vec3(0.0, i as f32 * -0.035, 0.0), 0.2 - 0.01 * i as f32, 0.02, 14, ROPE) });
    for x in [-1.3f32, 1.3] { k.rb(vec3(x, 1.94, 0.12), vec3(0.2, 0.12, 0.2), 0.05, 2, SNOW) } mound(k, vec3(-0.9, -0.05, -0.35), 1.5, 0.9, 0.12, 21); mound(k, vec3(0.9, -0.05, -0.3), 1.6, 0.8, 0.16, 25);
    k.sb(vec3(0.0, 0.95, 0.0), vec3(2.74, 1.9, 0.42));
}
/// Wall of cut snow, 5.4 m along X: three courses in bond, a broken fourth with two gaps to shoot through, the drift on +Z. Cover to 1.7 m standing, 1.26 m in the gaps. Chains end to end every 5.2 m.
fn snow_wall(k: &mut K) {
    let (h, d) = (0.42f32, 0.54f32); let gap = if k.hi() { 0.03 } else { 0.05 }; k.b(vec3(0.0, 0.34, 0.03), vec3(4.5, 1.5, d - 0.24), 0.0, SNOW_B.k(0.8));
    let block = |k: &mut K, x: f32, w: f32, y: f32, z: f32, hh: f32, i: i32| { let q = hash2(i, 5, 17); let c = if q > 0.7 { SNOW_B.k(1.02) } else { SNOW.k(0.95 + 0.05 * q) }; k.br(vec3(x, y, z + 0.07 * (hash2(i, 7, 17) - 0.5)), vec3(w - gap, hh - gap, d), 0.075, Quat::from_rotation_y(0.07 * (q - 0.5)) * Quat::from_rotation_z(0.035 * (hash2(i, 6, 17) - 0.5)), c) };
    for r in -1..3i32 { let n = 5; let (a, b) = if r % 2 == 0 { (-2.68f32, 2.6f32) } else { (-2.45, 2.68) }; let cuts: Vec<f32> = (0..=n).map(|i| a + (b - a) * (i as f32 + if i == 0 || i == n { 0.0 } else { 0.34 * (hash2(i, r, 61) - 0.5) }) / n as f32).collect(); for i in 0..n as usize { block(k, (cuts[i] + cuts[i + 1]) * 0.5, cuts[i + 1] - cuts[i], (r as f32 + 0.5) * h, 0.03 * r as f32, h, i as i32 * 7 + r) } }
    for (i, x, w, hh) in [(0, -2.17f32, 1.0f32, 0.42f32), (1, -1.2, 0.9, 0.36), (3, 0.42, 0.95, 0.42), (5, 2.14, 1.0, 0.4)] { block(k, x, w, 3.0 * h + hh * 0.5 - 0.01, 0.08, hh, 40 + i); k.rb(vec3(x + 0.02, 3.0 * h + hh + 0.01, 0.12), vec3(w * 0.8, 0.09, d * 0.7), 0.044, 2, SNOW) }
    for (x, w) in [(-0.42f32, 0.7f32), (1.25, 0.65)] { k.rb(vec3(x, 3.0 * h + 0.01, 0.1), vec3(w, 0.1, d * 0.8), 0.048, 2, SNOW) }
    k.br(vec3(-0.6, 0.17, -0.8), vec3(0.95, 0.42, 0.52), 0.07, Quat::from_rotation_y(0.5) * Quat::from_rotation_x(0.16), SNOW); mound(k, vec3(-0.2, 0.0, 0.75), 5.9, 2.0, 0.72, 29); mound(k, vec3(1.3, 0.0, -0.4), 3.0, 1.1, 0.24, 33); mound(k, vec3(-1.9, 0.0, -0.35), 1.9, 1.0, 0.3, 37);
    k.sb(vec3(0.0, 0.45, 0.03), vec3(5.3, 1.62, d)); k.sb(vec3(-1.7, 3.5 * h, 0.08), vec3(1.9, h, d)); k.sb(vec3(0.42, 3.5 * h, 0.08), vec3(0.95, h, d)); k.sb(vec3(2.14, 3.5 * h, 0.08), vec3(1.0, h, d));
}
/// Where the wall of cut snow is still being built: two blocks of the first course, one on top, the next one lying beside it, a shovel in the heap. 2.6 m along X, the finished wall is at +X.
fn snow_wall_start(k: &mut K) {
    let mut lay = |c: Vec3, w: f32, yaw: f32, tip: f32| k.br(c, vec3(w, 0.4, 0.54), 0.075, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(tip), SNOW);
    lay(vec3(0.8, 0.2, 0.0), 1.0, 0.03, 0.0); lay(vec3(-0.2, 0.19, 0.03), 0.92, -0.04, 0.0); lay(vec3(0.72, 0.61, 0.02), 0.95, 0.05, 0.02); lay(vec3(-0.75, 0.17, -0.85), 0.95, 0.62, 0.1);
    mound(k, vec3(0.5, 0.0, 0.5), 2.2, 1.1, 0.34, 71); mound(k, vec3(-1.05, 0.0, 0.25), 1.2, 1.0, 0.3, 73); k.at(t(-1.0, 0.1, 0.2) * ry(0.4) * rx(0.14), |k| shovel(k, CORAL));
    k.sb(vec3(0.3, 0.16, 0.0), vec3(2.0, 0.48, 0.54)); k.sb(vec3(0.72, 0.6, 0.0), vec3(0.95, 0.42, 0.54)); k.sb(vec3(-0.75, 0.15, -0.85), vec3(0.9, 0.44, 0.6));
}
/// Drum with four ribs, its axis along X, by its centre.
fn drum(k: &mut K, c: Vec3, p: S) { k.rod(c - Vec3::X * 0.43, c + Vec3::X * 0.43, 0.285, 14, p); for x in [-0.42f32, -0.14, 0.14, 0.42] { k.rod(c + Vec3::X * (x - 0.018), c + Vec3::X * (x + 0.018), 0.3, 14, p.k(0.88)) } if k.hi() { for s in [-1.0f32, 1.0] { k.rod(c + vec3(s * 0.43, 0.17, 0.05), c + vec3(s * 0.455, 0.17, 0.05), 0.035, 7, DARK) } } }
/// Haul of heating oil: five drums strapped down, cans at the stern, a hand pump with its hose. Bow to -Z.
fn fuel_sled(k: &mut K) {
    sledge(k); for (i, z) in [-1.05f32, -0.43, 0.19].into_iter().enumerate() { drum(k, vec3(0.02 * i as f32, 0.8, z), [CORAL, AMBER, CORAL][i]) } for (i, z) in [-0.74f32, -0.12].into_iter().enumerate() { drum(k, vec3(-0.02, 1.31, z), [CORAL, TEAL][i]) }
    for z in [-1.4f32, 0.54] { k.beam(vec3(-0.6, 0.56, z), vec3(0.6, 0.56, z), 0.1, 0.12, 0.02, LOG) } for x in [-0.28f32, 0.28] { k.tube(&[vec3(x, 0.5, -1.45), vec3(x, 0.92, -1.36), vec3(x, 1.46, -1.02), vec3(x, 1.63, -0.75), vec3(x, 1.63, -0.1), vec3(x, 1.46, 0.18), vec3(x, 0.92, 0.5), vec3(x, 0.5, 0.6)], &[0.022], 5, ROPE) }
    // cans and pump
    for (i, x) in [-0.42f32, -0.14, 0.14].into_iter().enumerate() { let c = [AMBER, CORAL, AMBER][i]; k.b(vec3(x, 0.74, 1.0), vec3(0.2, 0.46, 0.36), 0.04, c); k.b(vec3(x, 1.02, 1.0), vec3(0.04, 0.06, 0.24), 0.01, c); k.c(vec3(x, 0.96, 0.87), 0.035, 0.035, 0.07, 7, 0.005, DARK) } k.b(vec3(-0.13, 0.62, 1.2), vec3(0.98, 0.1, 0.03), 0.008, BOARD);
    k.c(vec3(0.46, 0.51, 1.02), 0.07, 0.06, 0.62, 9, 0.01, IRON); k.rod(vec3(0.46, 1.12, 1.02), vec3(0.46, 1.3, 1.02), 0.02, 6, CHROME); k.beam(vec3(0.46, 1.28, 0.95), vec3(0.46, 1.42, 1.5), 0.035, 0.035, 0.005, CORAL); k.pipe(&[vec3(0.46, 0.95, 1.02), vec3(0.62, 0.98, 1.1), vec3(0.66, 0.6, 1.4), vec3(0.3, 0.55, 1.6)], 0.12, 0.025, 6, BLACK); k.at(t(0.1, 0.55, 1.55), |k| for i in 0..3 { k.ring(vec3(0.0, i as f32 * 0.045, 0.0), 0.2, 0.025, 12, BLACK) });
    k.board(vec3(0.0, 0.8, -1.47), 1.1, 0.28, 0.04, INK, Some(CREAM)); k.text(vec3(0.0, 0.8, -1.5), "STOVE OIL", 0.13, 0.015, CREAM); k.rb(vec3(-0.05, 1.62, -0.45), vec3(0.66, 0.09, 0.72), 0.04, 2, SNOW); rope(k, vec3(-0.6, 0.7, -2.25), vec3(0.6, 0.7, -2.25), 0.28, 0.022);
    k.sb(vec3(0.0, 0.55, -0.1), vec3(1.4, 1.1, 3.9)); k.sb(vec3(0.0, 1.35, -0.43), vec3(0.95, 0.55, 1.3));
}

// ---------- the squall room ----------
/// Dial facing -Z: `a` = needle, `n` = marks, the last three coral.
fn dial(k: &mut K, c: Vec3, r: f32, a: f32, n: i32) { k.at(t(c.x, c.y, c.z) * rx(-PI * 0.5), |k| { k.c(Vec3::ZERO, r, r, 0.03, 20, 0.008, AMBER); k.c(vec3(0.0, 0.026, 0.0), r * 0.86, r * 0.86, 0.01, 20, 0.0, PAPER); let u = |q: f32| vec3(-q.sin(), 0.0, q.cos()); if k.hi() { for i in 0..n { let d = u(-2.3 + 4.6 * i as f32 / (n - 1) as f32); k.beam(vec3(0.0, 0.04, 0.0) + d * r * 0.64, vec3(0.0, 0.04, 0.0) + d * r * 0.8, r * 0.05, 0.004, 0.0, if i >= n - 3 { CORAL } else { INK }) } } let d = u(a); k.beam(vec3(0.0, 0.047, 0.0) - d * r * 0.18, vec3(0.0, 0.047, 0.0) + d * r * 0.7, r * 0.06, 0.008, 0.0, INK); k.c(vec3(0.0, 0.04, 0.0), r * 0.09, r * 0.09, 0.02, 8, 0.0, CORAL) }) }
/// Where the weather is read: 5.3 m along X, back to +Z (a wall with a sill at 0.95). Low case and the pressure dial on a slim post at +X, desk with book, chart and drum recorder, telescope over the sill,
/// stove at -X with an iron screen 1.85 m high behind it and round its end: that corner is the cover, the rest leaves the windows free. The flue ends at 3.04 m.
fn watch_desk(k: &mut K) {
    // desk
    k.b(vec3(-0.1, 0.76, 0.0), vec3(2.9, 0.07, 0.8), 0.02, PLANK); for x in [-1.42f32, -0.35, 1.22] { k.b(vec3(x, 0.36, 0.02), vec3(0.09, 0.74, 0.66), 0.015, LOG) } k.b(vec3(0.43, 0.36, 0.1), vec3(1.5, 0.66, 0.5), 0.02, PLANK_I); for x in [0.06f32, 0.81] { for y in [0.2f32, 0.52] { k.b(vec3(x, y, -0.16), vec3(0.68, 0.27, 0.04), 0.012, PLANK_I.k(1.25)); k.b(vec3(x, y + 0.02, -0.2), vec3(0.18, 0.03, 0.04), 0.008, AMBER) } } k.sb(vec3(-0.1, 0.4, 0.0), vec3(2.9, 0.8, 0.8));
    // case with thermometer and drawer; over it the big pressure dial and the small wind dial on their post
    k.b(vec3(1.72, 0.46, 0.05), vec3(0.72, 0.92, 0.66), 0.03, LOG); k.b(vec3(1.72, 0.93, 0.05), vec3(0.8, 0.05, 0.74), 0.015, CORAL); k.sb(vec3(1.72, 0.475, 0.05), vec3(0.78, 0.95, 0.72)); k.b(vec3(1.72, 0.26, -0.29), vec3(0.6, 0.36, 0.03), 0.01, PLANK_I); k.b(vec3(1.72, 0.3, -0.32), vec3(0.16, 0.03, 0.04), 0.008, AMBER); k.b(vec3(1.72, 0.66, -0.29), vec3(0.6, 0.3, 0.03), 0.01, PAPER); k.rod(vec3(1.5, 0.66, -0.315), vec3(1.94, 0.66, -0.315), 0.011, 5, CHROME); k.rod(vec3(1.48, 0.66, -0.317), vec3(1.68, 0.66, -0.317), 0.016, 5, CORAL); if k.hi() { for i in 0..9 { k.b(vec3(1.52 + 0.05 * i as f32, 0.71, -0.308), vec3(0.006, if i % 4 == 0 { 0.06 } else { 0.035 }, 0.004), 0.0, INK) } }
    k.b(vec3(1.72, 1.42, 0.3), vec3(0.11, 1.0, 0.09), 0.015, LOG); k.b(vec3(1.72, 1.94, 0.3), vec3(0.17, 0.06, 0.15), 0.015, CORAL); dial(k, vec3(1.72, 1.6, 0.25), 0.27, 1.5, 11); dial(k, vec3(1.72, 1.16, 0.25), 0.14, -0.7, 9);
    // drum recorder under its glass: paper with the last days' curve
    k.b(vec3(0.95, 0.83, 0.12), vec3(0.5, 0.07, 0.34), 0.015, LOG_D); k.rod(vec3(0.78, 1.0, 0.12), vec3(1.12, 1.0, 0.12), 0.1, 14, PAPER); for x in [0.77f32, 1.12] { k.rod(vec3(x, 1.0, 0.12), vec3(x + 0.015, 1.0, 0.12), 0.108, 14, AMBER) } if k.hi() { let v: Vec<Vec2> = (0..12).map(|i| vec2(-0.15 + 0.027 * i as f32, 0.028 * (i as f32 * 0.9).sin() - if i > 8 { 0.018 * (i - 8) as f32 } else { 0.0 })).collect(); k.line(&v, 0.009, 0.004, t(0.95, 1.0, 0.017) * ry(PI), CORAL); k.beam(vec3(0.75, 0.88, 0.0), vec3(0.86, 1.0, 0.012), 0.008, 0.008, 0.0, DARK) } for x in [0.72f32, 1.18] { for z in [-0.03f32, 0.27] { k.b(vec3(x, 0.99, z), vec3(0.018, 0.28, 0.018), 0.0, AMBER) } } k.b(vec3(0.95, 1.14, 0.12), vec3(0.5, 0.025, 0.34), 0.008, AMBER);
    // the log book open with its pencil, a chart held flat by a cup, two more cups
    k.at(t(0.18, 0.805, -0.12) * ry(0.08), |k| { k.b(Vec3::ZERO, vec3(0.62, 0.02, 0.42), 0.005, WOOL_I); for s in [-1.0f32, 1.0] { k.br(vec3(s * 0.145, 0.026, 0.0), vec3(0.28, 0.03, 0.39), 0.006, Quat::from_rotation_z(-s * 0.05), PAPER); if k.hi() { for i in 0..7 { k.b(vec3(s * 0.145, 0.045, 0.13 - i as f32 * 0.042), vec3(if i == 6 && s < 0.0 { 0.09 } else { 0.22 }, 0.004, 0.008), 0.0, WOOL_I) } } } k.beam(vec3(-0.05, 0.06, -0.09), vec3(0.12, 0.06, -0.17), 0.014, 0.014, 0.0, AMBER) });
    k.at(t(-0.62, 0.8, 0.02) * ry(-0.1), |k| { k.b(Vec3::ZERO, vec3(0.72, 0.008, 0.52), 0.0, PAPER); k.line(&[vec2(-0.22, -0.05), vec2(-0.08, 0.1), vec2(0.06, 0.04), vec2(0.2, 0.14), vec2(0.14, -0.1), vec2(-0.02, -0.15), vec2(-0.22, -0.05)], 0.012, 0.004, t(0.0, 0.004, 0.0) * rx(-PI * 0.5), WOOL_I); k.rod(vec3(-0.36, 0.03, -0.25), vec3(-0.36, 0.03, 0.27), 0.03, 7, PAPER) });
    for (x, z, c) in [(-0.4f32, 0.2f32, CORAL), (-0.2, -0.22, CREAM), (0.6, -0.24, TEAL)] { k.c(vec3(x, 0.795, z), 0.042, 0.048, 0.1, 9, 0.006, c); if k.hi() { k.at(t(x + 0.055, 0.845, z) * rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.028, 0.008, 8, c)); k.c(vec3(x, 0.893, z), 0.038, 0.038, 0.004, 8, 0.0, LEATHER) } }
    // telescope on its post, looking out over the sill
    k.c(vec3(-1.18, 0.795, 0.1), 0.11, 0.09, 0.04, 10, 0.01, IRON); k.rod(vec3(-1.18, 0.8, 0.1), vec3(-1.18, 1.36, 0.1), 0.026, 7, IRON); k.at(t(-1.18, 1.42, 0.1) * ry(0.22) * rx(0.06), |k| { k.cone(vec3(0.0, 0.0, -0.3), vec3(0.0, 0.0, 0.12), 0.05, 0.05, 10, AMBER); k.cone(vec3(0.0, 0.0, 0.1), vec3(0.0, 0.0, 0.55), 0.06, 0.066, 10, CREAM); k.rod(vec3(0.0, 0.0, 0.55), vec3(0.0, 0.0, 0.6), 0.077, 10, AMBER); k.rod(vec3(0.0, 0.0, -0.42), vec3(0.0, 0.0, -0.3), 0.034, 8, DARK) });
    // stool, half under the desk
    k.c(vec3(-0.88, 0.44, -0.42), 0.2, 0.2, 0.06, 12, 0.015, CORAL); k.at(t(-0.88, 0.0, -0.42), |k| k.around(3, |k, _| k.beam(vec3(0.08, 0.45, 0.0), vec3(0.2, 0.0, 0.0), 0.045, 0.045, 0.008, LOG))); k.sc(vec3(-0.88, 0.0, -0.42), 0.2, 0.5);
    // stove on a sheet, kettle, flue; the iron screen stands behind it and round the end
    k.b(vec3(-2.45, 0.015, -0.05), vec3(1.4, 0.03, 0.96), 0.0, IRON); for (x, z) in [(-2.65f32, -0.25f32), (-2.2, -0.25), (-2.65, 0.2), (-2.2, 0.2)] { k.b(vec3(x, 0.1, z), vec3(0.06, 0.18, 0.06), 0.01, IRON) } k.c(vec3(-2.42, 0.17, -0.02), 0.3, 0.3, 0.6, 14, 0.03, IRON); k.c(vec3(-2.42, 0.77, -0.02), 0.34, 0.33, 0.05, 14, 0.015, DARK); k.b(vec3(-2.42, 0.46, -0.31), vec3(0.3, 0.26, 0.06), 0.015, DARK); for i in 0..3 { k.b(vec3(-2.42, 0.4 + i as f32 * 0.06, -0.345), vec3(0.2, 0.026, 0.012), 0.0, s(Mat::Emissive, 0xFF9A48).glow(80)) } k.b(vec3(-2.25, 0.5, -0.36), vec3(0.03, 0.1, 0.05), 0.005, CHROME);
    k.pipe(&[vec3(-2.42, 0.8, 0.14), vec3(-2.42, 3.04, 0.14)], 0.0, 0.075, 9, IRON); for y in [1.3f32, 2.1, 2.95] { k.c(vec3(-2.42, y, 0.14), 0.09, 0.09, 0.05, 9, 0.0, DARK) } k.lathe(vec3(-2.44, 0.82, -0.17), &[(0.1, 0.0), (0.125, 0.04), (0.1, 0.13), (0.04, 0.17), (0.015, 0.2)], 10, TEAL); k.cone(vec3(-2.34, 0.88, -0.2), vec3(-2.23, 0.98, -0.23), 0.024, 0.012, 6, TEAL); k.pipe(&[vec3(-2.53, 0.95, -0.17), vec3(-2.5, 1.1, -0.17), vec3(-2.38, 1.1, -0.17), vec3(-2.35, 0.95, -0.17)], 0.05, 0.01, 5, DARK);
    for (c, w, r) in [(vec3(-2.42, 0.93, 0.37), 1.5f32, 0.0f32), (vec3(-3.14, 0.93, -0.05), 0.84, PI * 0.5)] { k.at(t(c.x, c.y, c.z) * ry(r), |k| { k.b(Vec3::ZERO, vec3(w, 1.85, 0.035), 0.008, STEEL); for y in [-0.88f32, 0.0, 0.88] { k.b(vec3(0.0, y, 0.0), vec3(w + 0.03, 0.06, 0.06), 0.01, INK) } for x in [-1.0f32, 1.0] { k.b(vec3(x * w * 0.5, 0.0, 0.0), vec3(0.06, 1.85, 0.06), 0.01, INK) } k.sb(Vec3::ZERO, vec3(w, 1.85, 0.08)) }) }
    k.sb(vec3(-2.42, 0.45, -0.02), vec3(0.64, 0.9, 0.66)); k.b(vec3(-1.82, 0.17, 0.05), vec3(0.42, 0.34, 0.5), 0.02, BOARD); for i in 0..5 { let q = hash2(i, 3, 88); k.rod(vec3(-1.95 + 0.065 * i as f32, 0.36 + 0.05 * q, -0.2), vec3(-1.95 + 0.065 * i as f32, 0.36 + 0.06 * q, 0.26), 0.05, 7, TIMBER) } k.sb(vec3(-1.82, 0.2, 0.05), vec3(0.42, 0.44, 0.5));
}
/// Double bunk of the watch, 2.1 m along X, back to +Z and head to -X; back and ends are closed with boards to 1.95 m: cover. The ice-cutters' tools hang on the +X end.
fn watch_bunk(k: &mut K) {
    for x in [-1.05f32, 1.05] { for z in [-0.42f32, 0.42] { k.b(vec3(x, 1.0, z), vec3(0.11, 2.0, 0.11), 0.02, LOG) } } for y in [0.42f32, 1.38] { k.b(vec3(0.0, y, -0.42), vec3(2.1, 0.17, 0.06), 0.015, BOARD); k.b(vec3(0.0, y - 0.02, 0.0), vec3(2.05, 0.06, 0.82), 0.0, PLANK); k.rb(vec3(0.0, y + 0.1, 0.0), vec3(1.98, 0.16, 0.76), 0.05, 2, WOOL_W) }
    let n = if k.lod < 2 { 10 } else { 3 }; for i in 0..n { let x = -1.0 + 2.0 * (i as f32 + 0.5) / n as f32; k.b(vec3(x, 1.0, 0.45), vec3(1.94 / n as f32, 1.9, 0.04), 0.008, PLANK_I.k(0.95 + 0.2 * hash2(i, 1, 14))) } for sd in [-1.0f32, 1.0] { k.b(vec3(sd * 1.07, 1.0, 0.0), vec3(0.04, 1.9, 0.74), 0.008, PLANK_I); k.sb(vec3(sd * 1.07, 0.98, 0.0), vec3(0.1, 1.96, 0.9)) } k.sb(vec3(0.0, 0.98, 0.44), vec3(2.1, 1.96, 0.1)); k.sb(vec3(0.0, 0.28, 0.0), vec3(2.1, 0.56, 0.9)); k.sb(vec3(0.0, 1.63, 0.0), vec3(2.1, 0.66, 0.9)); /* as high as the boards: nobody fits between the upper bed and the ceiling */
    // lower: made, striped blanket. Upper: just left, bag thrown open
    k.rb(vec3(0.22, 0.6, -0.01), vec3(1.5, 0.1, 0.82), 0.04, 2, WOOL_C); for (x, c) in [(-0.35f32, WOOL_W), (0.55, WOOL_I), (0.72, WOOL_W)] { k.b(vec3(x, 0.605, -0.01), vec3(0.11, 0.105, 0.835), 0.02, c) } k.rb(vec3(-0.78, 0.66, 0.02), vec3(0.36, 0.14, 0.56), 0.06, 2, WOOL_W);
    let nn = if k.hi() { 14 } else { 6 }; k.put(grid(&lin(-1.0, 1.0, nn), &lin(-0.45, 0.95, nn), 120.0, |z, x| vec3(x, 1.615 + 0.09 * (1.0 - z.powi(4)) + 0.05 * fbm2(vec2(x * 3.0, z * 2.2), 2, 63) - 0.12 * smoothstep(0.8, 1.0, z.abs()), z * 0.41)), WOOL_T); k.rbr(vec3(-0.42, 1.7, -0.2), vec3(0.34, 0.1, 0.52), 0.045, 2, Quat::from_rotation_y(0.4), WOOL_Y); k.rbr(vec3(-0.78, 1.6, 0.05), vec3(0.34, 0.14, 0.5), 0.06, 2, Quat::from_rotation_y(0.2), WOOL_W);
    // ladder, a cap on the post, boots below, the note
    for x in [0.55f32, 0.93] { k.beam(vec3(x, 0.0, -0.62), vec3(x, 1.68, -0.47), 0.05, 0.06, 0.01, TIMBER) } for i in 0..4 { let q = (i as f32 + 1.0) / 5.0; k.rod(vec3(0.55, 1.68 * q, -0.62 + 0.15 * q), vec3(0.93, 1.68 * q, -0.62 + 0.15 * q), 0.022, 6, TIMBER) } k.dome(vec3(-1.05, 1.96, -0.42), 0.118, 0.15, 10, WOOL_C); k.ball(vec3(-1.05, 2.12, -0.42), 0.045, 8, WOOL_W); k.c(vec3(-1.05, 1.93, -0.42), 0.125, 0.125, 0.055, 10, 0.01, WOOL_W);
    for x in [-0.55f32, -0.38] { k.at(t(x, 0.43, -0.55) * rx(PI) * ry(PI), |k| boot(k, LEATHER)) } k.at(t(-0.28, 1.02, 0.41), |k| { k.b(Vec3::ZERO, vec3(0.86, 0.26, 0.012), 0.0, PAPER); k.text(vec3(0.0, 0.055, -0.008), "WAKE ME IF", 0.075, 0.006, INK); k.text(vec3(0.0, -0.06, -0.008), "IT MOVES", 0.075, 0.006, CORAL) });
    // on the end boards, seen from the door: saw, tongs, pike
    k.at(t(1.115, 0.0, 0.0) * ry(-PI * 0.5), |k| { k.b(vec3(0.0, 1.74, 0.0), vec3(0.8, 0.09, 0.05), 0.012, BOARD); k.at(t(0.22, 0.3, -0.055) * rz(0.02), hand_saw); let st = |k: &mut K, s: f32| k.pipe(&[vec3(s * 0.02, 1.68, -0.06), vec3(-s * 0.13, 1.35, -0.06), vec3(s * 0.02, 1.1, -0.06), vec3(s * 0.17, 0.86, -0.06), vec3(s * 0.05, 0.66, -0.06)], 0.1, 0.018, 6, IRON); k.at(t(-0.16, 0.0, 0.0), |k| { st(k, 1.0); st(k, -1.0); k.rod(vec3(0.0, 1.1, -0.03), vec3(0.0, 1.1, -0.1), 0.032, 7, CORAL) }) });
    k.rod(vec3(1.2, 0.0, -0.36), vec3(1.17, 2.15, -0.3), 0.02, 6, TIMBER); k.cone(vec3(1.17, 2.13, -0.3), vec3(1.168, 2.34, -0.294), 0.024, 0.004, 6, CHROME); k.pipe(&[vec3(1.17, 2.14, -0.3), vec3(1.17, 2.2, -0.38), vec3(1.17, 2.1, -0.42)], 0.03, 0.011, 5, CHROME);
}

// ---------- out on the snow ----------
/// The rescue that got stuck: a sledge in to its runners, and on it, high and coral, the stretcher with its blankets ready, a spade where the digging stopped. Bow to -Z, drift over the stern.
fn rescue_sled(k: &mut K) {
    k.at(t(0.0, -0.22, 0.0) * rx(0.045) * rz(0.05), |k| { sledge(k);
        // stretcher: coral canvas between two poles that stand out over bow and stern, on two trestles
        for x in [-0.4f32, 0.4] { k.rod(vec3(x, 0.98, -1.95), vec3(x, 0.98, 1.75), 0.032, 7, TIMBER); for z in [-1.82f32, 1.62] { k.rod(vec3(x, 0.98, z - 0.12), vec3(x, 0.98, z + 0.12), 0.042, 7, INK) } } for z in [-1.1f32, 1.1] { k.b(vec3(0.0, 0.9, z), vec3(0.98, 0.09, 0.09), 0.02, LOG); for x in [-0.4f32, 0.4] { k.beam(vec3(x * 1.3, 0.5, z), vec3(x, 0.92, z), 0.08, 0.08, 0.015, LOG) } }
        let n = if k.hi() { 14 } else { 6 }; k.put(sheet(grid(&lin(-1.0, 1.0, n / 2), &lin(-1.0, 1.0, n), 80.0, |v, u| vec3(v * 0.42, 1.02 - 0.09 * (1.0 - v * v) * (1.0 - u.powi(6)), -u * 1.45))), WOOL_C); k.mir(|k| k.b(vec3(0.43, 0.97, 0.0), vec3(0.03, 0.14, 2.9), 0.01, WOOL_C));
        k.rb(vec3(0.0, 1.05, 0.4), vec3(0.62, 0.2, 1.3), 0.08, 2, WOOL_W); for z in [0.05f32, 0.7] { k.b(vec3(0.0, 1.055, z), vec3(0.64, 0.21, 0.09), 0.03, WOOL_I) } k.rb(vec3(0.0, 1.05, -1.05), vec3(0.52, 0.15, 0.34), 0.06, 2, WOOL_Y); for z in [-0.5f32, 0.36, 0.95] { k.tube(&[vec3(-0.74, 0.5, z), vec3(-0.45, 1.0, z), vec3(-0.25, 1.17, z), vec3(0.25, 1.17, z), vec3(0.45, 1.0, z), vec3(0.74, 0.5, z)], &[0.018], 5, LEATHER) }
        k.b(vec3(0.0, 0.68, 1.68), vec3(0.9, 0.34, 0.3), 0.03, CREAM); k.b(vec3(0.0, 0.76, 1.68), vec3(0.92, 0.05, 0.32), 0.01, CORAL); k.c(vec3(0.62, 0.52, 1.72), 0.09, 0.07, 0.22, 8, 0.015, LAMP); k.c(vec3(0.62, 0.74, 1.72), 0.1, 0.03, 0.06, 8, 0.01, INK);
        k.sb(vec3(0.0, 0.55, -0.1), vec3(1.45, 1.15, 3.9)) });
    rope(k, vec3(-0.62, 0.45, -2.3), vec3(-0.2, 0.06, -3.6), 0.1, 0.022); rope(k, vec3(0.62, 0.5, -2.3), vec3(-0.2, 0.06, -3.6), 0.14, 0.022); k.at(t(-0.2, 0.07, -3.72), |k| k.ring(Vec3::ZERO, 0.17, 0.024, 12, ROPE));
    mound(k, vec3(0.15, 0.0, 1.55), 2.9, 2.3, 0.62, 51); mound(k, vec3(-0.95, 0.0, -0.4), 1.0, 2.9, 0.26, 54); mound(k, vec3(1.0, 0.0, -0.9), 1.1, 2.2, 0.34, 57); mound(k, vec3(1.75, 0.0, 0.5), 1.4, 1.3, 0.5, 59); k.at(t(1.72, 0.32, 0.45) * rz(-0.16) * rx(0.1), |k| shovel(k, AMBER)); k.sc(vec3(1.72, 0.0, 0.45), 0.12, 1.5);
}
/// Dug-out for two, 6.6 x 5 m: a vault of snow over a walk-through of 2.7 x 2.3 m along Z, both ends open, a wall of cut blocks as wind break behind the back one (+Z). Two bags on a snow bench, a lantern.
/// Left of the front lies the cutting: blocks, and one half cut with the saw still in it. Wants a level place of 7 x 8 m.
fn snow_den(k: &mut K) {
    let hl = 2.5f32; let (na, ns) = match k.lod { 0 => (22, 14), 1 => (12, 7), _ => (7, 3) }; let (qs, ss) = (lin(0.0, 1.0, na), lin(-1.0, 1.0, ns)); let sg = |x: f32, e: f32| x.signum() * x.abs().powf(e);
    let outer = |q: f32, s: f32| { let a = q * PI; let n = 1.0 + 0.16 * fbm2(vec2(a.cos() * 1.8 + 3.0, s * 1.6), 2, 71); let e = 1.0 - 0.2 * s * s; vec3(a.cos() * 3.3 * e * n, 3.0 * (1.0 - 0.09 * s * s) * a.sin().max(0.0).powf(0.85) * n - 0.6 * (1.0 - a.sin().max(0.0)).powi(6), s * hl) };
    let inner = |q: f32, s: f32| { let a = q * PI; let n = 1.0 + 0.05 * fbm2(vec2(a.cos() * 3.0, s * 3.0), 2, 73); vec3(sg(a.cos(), 0.6) * 1.35 * n, 2.32 * a.sin().max(0.0).powf(0.5) * n - 0.05, s * hl) };
    k.put(grid(&qs, &ss, 180.0, outer), SNOW); k.put(grid(&ss, &qs, 180.0, |s, q| inner(q, s)), SNOW_B); let vs = lin(0.0, 1.0, if k.hi() { 4 } else { 2 });
    k.put(grid(&qs, &vs, 180.0, |q, v| outer(q, 1.0).lerp(inner(q, 1.0), v) + Vec3::Z * 0.45 * v * (1.0 - v)), SNOW); k.put(grid(&qs, &vs, 180.0, |q, v| inner(q, -1.0).lerp(outer(q, -1.0), v) - Vec3::Z * 0.45 * v * (1.0 - v)), SNOW); k.b(vec3(0.0, -0.13, 0.0), vec3(2.9, 0.32, hl * 2.0 + 0.7), 0.05, SNOW_B.k(0.93));
    k.sb(vec3(0.0, 2.68, 0.0), vec3(3.0, 0.62, 4.9)); for x in [-1.0f32, 1.0] { k.sb(vec3(x * 1.95, 1.2, 0.0), vec3(1.2, 2.4, 4.9)); k.sb(vec3(x * 2.55, 0.35, 0.0), vec3(0.2, 1.5, 4.5)); k.sb(vec3(x * 2.8, 0.25, 0.0), vec3(0.4, 1.3, 2.6)) }
    mound(k, vec3(3.0, 0.0, 0.7), 3.6, 5.4, 1.15, 81); mound(k, vec3(-3.1, 0.0, 1.0), 3.0, 4.6, 0.85, 83); mound(k, vec3(1.9, 0.0, -2.5), 1.7, 1.5, 0.45, 85);
    for (x, a) in [(2.0f32, 0.09f32), (2.22, -0.13)] { k.at(t(x, 0.1, -2.85) * rz(a), |k| { k.beam(vec3(0.0, -0.4, 0.0), vec3(0.0, 1.75, 0.0), 0.09, 0.03, 0.006, CORAL); k.beam(vec3(0.0, 1.74, 0.0), vec3(0.0, 1.93, -0.07), 0.078, 0.022, 0.004, CORAL.k(0.9)); k.b(vec3(0.0, 0.75, -0.035), vec3(0.075, 0.24, 0.05), 0.01, DARK) }) } k.sb(vec3(2.1, 0.8, -2.85), vec3(0.4, 1.9, 0.12));
    // bench with two bags, lantern, cooker, the packs as pillows
    k.b(vec3(0.95, 0.2, 0.0), vec3(0.85, 0.5, 4.3), 0.08, SNOW); k.sb(vec3(0.95, 0.2, 0.0), vec3(0.85, 0.5, 4.3)); for (z, c, d) in [(-1.05f32, WOOL_C, WOOL_W), (1.05, WOOL_T, WOOL_I)] { k.b(vec3(0.95, 0.465, z), vec3(0.68, 0.035, 1.98), 0.01, s(Mat::Fabric, 0xB98C62)); k.rb(vec3(0.95, 0.56, z + 0.12), vec3(0.6, 0.17, 1.6), 0.08, 2, c); k.rb(vec3(0.95, 0.57, z + 0.5), vec3(0.61, 0.175, 0.14), 0.06, 2, d); k.rb(vec3(0.97, 0.6, z - 0.8), vec3(0.5, 0.24, 0.34), 0.09, 2, LEATHER) }
    k.b(vec3(-1.2, 0.95, 0.5), vec3(0.34, 0.05, 0.4), 0.01, BOARD); k.c(vec3(-1.17, 0.975, 0.5), 0.085, 0.07, 0.2, 9, 0.015, LAMP); k.c(vec3(-1.17, 1.175, 0.5), 0.1, 0.03, 0.06, 9, 0.01, INK); k.c(vec3(-0.95, 0.03, -0.5), 0.11, 0.1, 0.12, 9, 0.01, IRON); k.c(vec3(-0.95, 0.15, -0.5), 0.13, 0.14, 0.13, 10, 0.01, TEAL); for x in [-1.0f32, -0.83] { k.at(t(x, 0.44, 1.0) * rx(PI) * ry(PI), |k| boot(k, LEATHER)) }
    // wind break behind the back opening, 1.3 m off: round it on both sides
    for r in -1..3 { let n = if r % 2 == 0 { 4 } else { 3 }; for i in 0..n { cut(k, vec3((i as f32 - (n - 1) as f32 * 0.5) * 0.82, (r as f32 + 0.5) * 0.42, hl + 1.75 + 0.02 * r as f32), vec3(0.79, 0.4, 0.5), i + r * 9 + 100) } } mound(k, vec3(0.2, 0.0, hl + 2.3), 3.6, 1.3, 0.5, 75); k.sb(vec3(0.0, 0.5, hl + 1.77), vec3(3.1, 1.5, 0.5));
    // the cutting: a step in the crust with its marks, one block half out with the saw in the cut, three cut ones
    k.at(t(-3.7, 0.0, -3.0) * ry(0.35), |k| { k.b(vec3(0.0, 0.05, 0.5), vec3(2.3, 0.8, 1.0), 0.05, SNOW); k.b(vec3(-0.68, 0.03, -0.25), vec3(0.86, 0.78, 0.52), 0.04, SNOW_B); for x in [-0.22f32, 0.6] { k.b(vec3(x, 0.44, 0.45), vec3(0.03, 0.03, 0.9), 0.0, SNOW_B.k(0.66)) } k.b(vec3(0.0, 0.445, 0.05), vec3(2.2, 0.025, 0.03), 0.0, SNOW_B.k(0.66)); k.at(t(-0.215, -0.02, -0.1) * ry(PI * 0.5) * rz(0.18), hand_saw); k.sb(vec3(-0.15, 0.05, 0.3), vec3(2.2, 0.8, 1.4)); mound(k, vec3(0.1, 0.0, 1.25), 2.9, 1.5, 0.5, 78);
        k.br(vec3(0.75, 0.18, -0.75), vec3(0.8, 0.42, 0.5), 0.05, Quat::from_rotation_y(0.4), SNOW); k.br(vec3(1.75, 0.18, -0.3), vec3(0.8, 0.42, 0.5), 0.05, Quat::from_rotation_y(-0.2), SNOW_B); k.br(vec3(1.7, 0.58, -0.28), vec3(0.8, 0.4, 0.5), 0.05, Quat::from_rotation_y(0.15), SNOW); k.sb(vec3(1.72, 0.38, -0.3), vec3(0.85, 0.8, 0.55)); k.sb(vec3(0.75, 0.18, -0.75), vec3(0.8, 0.42, 0.6)) });
}
/// A line of flags between two poles 9 m apart along X, torn by the wind that blows towards +Z; the last ones are down to threads and one end has come loose. Marks the way where it leaves the trail. Collider: the poles only.
fn flag_line(k: &mut K) {
    for (x, lean) in [(-4.5f32, 0.05f32), (4.5, -0.07)] { k.at(t(x, 0.0, 0.0) * rz(lean) * rx(0.05), |k| { k.c(vec3(0.0, -0.7, 0.0), 0.07, 0.055, 3.9, 8, 0.01, LOG); k.c(vec3(0.0, 2.7, 0.0), 0.075, 0.075, 0.22, 8, 0.0, CORAL); k.rb(vec3(0.0, 3.23, 0.0), vec3(0.18, 0.09, 0.18), 0.04, 2, SNOW); k.sc(Vec3::ZERO, 0.1, 3.2) }); mound(k, vec3(x, 0.0, 0.25), 1.3, 1.7, 0.36, 95 + x as i32) }
    let (a, b) = (vec3(-4.63, 2.82, 0.14), vec3(4.7, 2.72, 0.14)); let at = |q: f32| a.lerp(b, q) + vec3(0.0, -2.0 * q * (1.0 - q), 1.28 * q * (1.0 - q)); let n = match k.lod { 0 => 20, 1 => 10, _ => 5 }; let v: Vec<Vec3> = (0..=n).map(|i| at(i as f32 / n as f32)).collect(); k.tube(&v, &[0.016], 5, ROPE); for e in [a, b] { k.ring(e, 0.075, 0.018, 9, ROPE) }
    // each flag: width along the line, length down wind, how much the wind has eaten
    for i in 0..11 { if i == 7 { continue } let (h, g) = (hash2(i, 1, 95), hash2(i, 2, 95)); let q = (i as f32 + 0.7) / 12.0; let c = if i % 5 == 3 { WOOL_W } else { s(Mat::Fabric, [0xE2694C, 0xEE8A6A, 0xD95B40][(i % 3) as usize]) }; let (w, l) = (0.6f32, 1.25 - 0.6 * h); let (nu, nv) = match k.lod { 0 => (8, 10), 1 => (4, 5), _ => (2, 2) };
        let m = grid(&lin(0.0, 1.0, nu), &lin(0.0, 1.0, nv), 180.0, |u, v| { let rag = 1.0 - 0.55 * (hash2((u * 8.0).round() as i32, i, 97) * v) - 0.25 * h * u * v; let r = v * l * rag; let wave = 0.09 * v * (r * 9.0 + u * 2.0 + i as f32 * 1.7).sin(); let x = (u - 0.5) * w * (1.0 - 0.12 * v); vec3(x + 0.05 * v * g, -r * (0.42 + 0.2 * g) + wave * 0.8, r * 0.86 + wave * 0.4) }); k.put(sheet(m.at(at(q))), c) }
    let o = at(0.98); k.tube(&[o, o + vec3(0.1, -0.35, 0.4), o + vec3(-0.05, -0.5, 0.95), o + vec3(0.12, -0.85, 1.35)], &[0.013], 4, ROPE);
}
