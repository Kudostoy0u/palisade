//! Props that only region `farm` uses (Barrowmead, the grain country). Registered as `farm/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
use crate::clutter::{p, px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PROPS: &[Prop] = &[
    px("patience", patience, 5.6, 1.3, true, true), px("patience_reel", patience_reel, 3.4, 1.3, false, true), px("patience_front", patience_front, 1.9, 0.9, false, true), px("patience_rear", patience_rear, 1.4, 0.9, false, true),
    px("mill_grey", mill_grey, 13.0, 4.0, true, true),
    px("launder_bay", launder_bay, 4.4, 2.0, false, true), px("launder_pier", launder_pier, 3.6, 2.0, false, true),
    px("dew_pond", dew_pond, 5.4, 1.8, true, true), px("hay_cart", hay_cart, 2.4, 0.9, true, false),
    p("stook", stook, 1.0),
    px("fence_rail", fence_rail, 2.6, 0.7, false, false), px("fence_fallen", fence_fallen, 2.6, 0.7, false, false), p("coat_post", coat_post, 0.8), p("field_lunch", field_lunch, 0.9), p("jetty", jetty, 2.4),
    p("supper_table", supper_table, 4.2), px("bunting", bunting, 5.2, 1.0, false, false), p("grain_sacks", grain_sacks, 1.1),
    px("lean_to", lean_to, 4.4, 1.6, true, false), p("loft_hoist", loft_hoist, 2.4), p("wall_ladder", wall_ladder, 1.0), p("wall_ivy", wall_ivy, 2.8), p("stray_hat", stray_hat, 0.5), p("rope_swing", rope_swing, 0.6),
    px("puddle", puddle, 2.6, 0.8, false, false), px("ducks", ducks, 0.9, 0.5, false, false), px("hens", hens, 1.0, 0.5, false, false), p("hen_run", hen_run, 2.8), p("millstone", millstone, 1.4),
    px("race_flag", race_flag, 1.7, 0.8, true, true),
];

const OX: S = s(Mat::WoodPainted, 0xA8443A);
const OX_D: S = s(Mat::MetalPainted, 0x7E3029);
const BONE: S = s(Mat::WoodPainted, 0xEDE2C8);
const HAY: S = s(Mat::Hay, 0xE6C56C);
const ZINC: S = s(Mat::MetalBare, 0xAEBBC0);
const POND: S = s(Mat::Glass, 0x3E9FA0);
const BRICK: S = s(Mat::Brick, 0xC06A58);
const STONE: S = s(Mat::Rock, 0xCFC4B0);
const IRONY: S = s(Mat::MetalPainted, 0x4A5160);
const YOLK: S = s(Mat::MetalPainted, 0xE0A640);

/// Spoked iron wheel, axle along X.
fn spoked(k: &mut K, c: Vec3, r: f32, w: f32, n: u32, rim: S) {
    let seg = [26, 16, 9][k.lod.min(2) as usize];
    k.at(Mat4::from_translation(c) * rz(FRAC_PI_2), |k| {
        let m = lathe(&[vec2(r * 0.86, -w * 0.46), vec2(r * 0.985, -w * 0.5), vec2(r, -w * 0.42), vec2(r, w * 0.42), vec2(r * 0.985, w * 0.5), vec2(r * 0.86, w * 0.46), vec2(r * 0.86, -w * 0.46)], seg); k.put(m, rim);
        k.c(vec3(0., -w * 0.62, 0.), r * 0.15, r * 0.15, w * 1.24, 10, 0.012, IRONY);
        if k.lod == 2 { k.c(vec3(0., -0.02, 0.), r * 0.86, r * 0.86, 0.04, 9, 0., rim) } else { for i in 0..n { let a = i as f32 / n as f32 * TAU; let d = vec3(a.cos(), 0., a.sin()); k.beam(d * r * 0.12 + Vec3::Y * w * 0.18, d * r * 0.9, r * 0.07, r * 0.07, 0., rim) } }
        if k.hi() { for i in 0..n * 2 { let a = (i as f32 + 0.5) / (n * 2) as f32 * TAU; k.at(ry(-a), |k| k.br(vec3(r + 0.012, 0., 0.), vec3(0.035, w * 0.92, 0.06), 0., Quat::from_rotation_x(0.35), IRONY)) } }
    });
}
/// Side profile given as (z, y), `w` thick along X, centred on x.
fn flank(k: &mut K, poly: &[(f32, f32)], w: f32, bev: f32, x: f32, p: S) { let q: Vec<Vec2> = poly.iter().map(|a| vec2(-a.0, a.1)).collect(); k.ex(&q, w, bev, t(x, 0., 0.) * ry(FRAC_PI_2), p) }

/// Old Patience: a tall slat-sided harvester that was left in gear. Front (-Z) is the reel. 9 m long, 7 m of header, 4.3 m high.
/// Body only: reel and wheels are meshes of their own, below.
fn patience(k: &mut K) {
    // threshing case, hopper above it, hood falling away at the back
    flank(k, &[(-1.75, 1.05), (2.2, 0.95), (3.55, 1.5), (3.75, 2.25), (3.1, 2.95), (-0.55, 2.95), (-0.75, 2.2), (-1.75, 2.05)], 2.3, 0.06, 0., OX);
    flank(k, &[(-0.45, 2.9), (2.55, 2.9), (2.85, 3.72), (-0.7, 3.72)], 2.62, 0.05, 0., OX);
    k.b(vec3(0., 3.76, 1.08), vec3(2.78, 0.10, 3.72), 0.03, BONE); k.b(vec3(0., 3.80, 1.08), vec3(2.42, 0.10, 3.3), 0., HAY); if k.lod < 2 { k.dome(vec3(0., 3.82, 1.1), 1.12, 0.34, 14, HAY) }
    k.mir(|k| {
        if k.lod < 2 { for i in 0..9 { k.b(vec3(1.175, 1.82, -0.55 + i as f32 * 0.40), vec3(0.05, 1.45, 0.07), 0.01, OX_D) } }
        k.b(vec3(1.19, 2.62, 1.25), vec3(0.06, 0.34, 3.5), 0.015, BONE); if k.hi() { for i in 0..12 { k.bolt(vec3(1.222, if i % 2 == 0 { 2.74 } else { 2.5 }, -0.3 + (i / 2) as f32 * 0.6), Vec3::X, 0.022, IRONY) } }
        k.beam(vec3(0.95, 1.2, -0.95), vec3(1.4, 1.0, -0.95), 0.2, 0.2, 0.02, IRONY); k.beam(vec3(0.7, 1.05, 2.75), vec3(1.1, 0.58, 2.75), 0.14, 0.14, 0.02, IRONY);
        // flat-belt pulleys: each flank reads as a machine at a glance
        if k.lod < 2 { for (y, z, r) in [(1.75, 0.65, 0.42), (1.45, 1.9, 0.26), (2.05, 2.6, 0.2)] { k.at(t(1.24, y, z) * rz(-FRAC_PI_2), |k| { k.c(Vec3::ZERO, r, r, 0.1, 18, 0.015, IRONY); k.c(vec3(0., 0.1, 0.), r * 0.32, r * 0.32, 0.05, 10, 0.01, BONE) }) }
            for (a, b) in [((2.16, 0.62), (1.70, 1.92)), ((1.34, 0.60), (1.20, 1.86)), ((1.70, 1.98), (2.24, 2.55))] { k.beam(vec3(1.30, a.0, a.1), vec3(1.30, b.0, b.1), 0.07, 0.015, 0., BLACK) } }
    });
    // feeder throat, header trough, dividers, auger, knife
    flank(k, &[(-1.6, 1.15), (-1.6, 1.95), (-3.35, 1.0), (-3.35, 0.42)], 1.25, 0.03, 0., OX_D);
    flank(k, &[(-3.25, 0.34), (-3.25, 1.18), (-3.40, 1.18), (-3.52, 0.46), (-4.15, 0.28), (-4.15, 0.20), (-3.45, 0.24)], 6.7, 0.012, 0., OX);
    for x in [-3.38, 3.38] { flank(k, &[(-3.2, 0.2), (-3.2, 1.35), (-3.75, 1.35), (-5.05, 0.24)], 0.1, 0.02, x, BONE); k.beam(vec3(x * 0.92, 1.12, -3.35), vec3(x * 0.875, 1.32, -4.05), 0.09, 0.09, 0.01, IRONY) }
    k.rod(vec3(-3.28, 0.62, -3.72), vec3(3.28, 0.62, -3.72), 0.14, 10, IRONY);
    if k.lod < 2 { let n = if k.hi() { 40 } else { 16 }; for i in 0..n { let f = (i as f32 + 0.5) / n as f32; let x = -3.2 + 6.4 * f; let lead = if x < 0. { 1. } else { -1. }; k.at(t(x, 0.62, -3.72) * rx(f * TAU * 5. * lead), |k| k.br(vec3(0., 0.2, 0.), vec3(0.03, 0.17, 0.3), 0., Quat::from_rotation_y(0.4 * lead), STEEL)) } }
    if k.hi() { for i in 0..34 { let x = -3.22 + i as f32 * 0.195; k.cone(vec3(x, 0.24, -4.1), vec3(x, 0.24, -4.36), 0.035, 0.008, 5, STEEL) } }
    // open bridge: floor, rails, seat, wheel, sun board, and somebody's lunch
    k.b(vec3(0., 2.12, -1.5), vec3(2.2, 0.1, 1.55), 0.02, TIMBER); k.b(vec3(0., 2.55, -2.1), vec3(1.3, 0.8, 0.22), 0.04, OX); k.mir(|k| { for z in [-2.22, -0.82] { k.beam(vec3(1.05, 2.15, z), vec3(1.05, 3.98, z), 0.08, 0.08, 0.01, IRONY) } }); k.b(vec3(0., 4.04, -1.52), vec3(2.5, 0.12, 1.85), 0.04, BONE);
    if k.lod < 2 { let seat = s(Mat::Leather, 0x8A5A3A); k.rod(vec3(-1.05, 3.0, -2.2), vec3(-1.05, 3.0, -0.8), 0.025, 6, BONE); k.b(vec3(0., 2.5, -1.15), vec3(0.55, 0.12, 0.5), 0.04, seat); k.b(vec3(0., 2.85, -0.93), vec3(0.55, 0.6, 0.1), 0.04, seat); k.b(vec3(0., 2.3, -1.15), vec3(0.3, 0.3, 0.3), 0.02, IRONY); k.at(t(0., 2.98, -1.85) * rx(0.5), |k| k.ring(Vec3::ZERO, 0.22, 0.02, 16, BLACK)); k.rod(vec3(0., 2.6, -2.0), vec3(0., 2.98, -1.85), 0.025, 6, IRONY) }
    if k.hi() { k.b(vec3(0.62, 2.28, -1.05), vec3(0.34, 0.2, 0.22), 0.03, TEAL); k.pipe(&[vec3(0.5, 2.38, -1.05), vec3(0.5, 2.46, -1.05), vec3(0.74, 2.46, -1.05), vec3(0.74, 2.38, -1.05)], 0.03, 0.012, 5, BONE); k.c(vec3(0.85, 2.17, -1.3), 0.05, 0.05, 0.2, 8, 0.01, CORAL) }
    // name, lamps, twin brass horns: it always warns before it moves
    k.text(vec3(0., 2.52, -2.225), "PATIENCE", 0.17, 0.02, BONE); k.mir(|k| k.at(t(1.0, 2.3, -2.26) * rx(-FRAC_PI_2), |k| { k.c(Vec3::ZERO, 0.1, 0.16, 0.16, 12, 0.01, IRONY); k.c(vec3(0., 0.15, 0.), 0.14, 0.14, 0.02, 12, 0., LAMP) }));
    for (x, l) in [(-0.35, 0.75), (0.05, 0.55)] { k.at(t(x, 4.24, -1.4) * rx(-FRAC_PI_2), |k| k.lathe(Vec3::ZERO, &[(0.03, 0.), (0.035, l * 0.6), (0.08, l * 0.85), (0.17, l), (0.13, l - 0.01), (0.03, l * 0.7)], 12, s(Mat::MetalBare, 0xE0B050))) }
    // chimney, and the grain spout folded back along the left side
    k.c(vec3(0.75, 3.8, 2.6), 0.09, 0.09, 0.9, 10, 0.01, IRONY); k.bands(vec3(0.75, 4.35, 2.6), vec3(0.75, 4.7, 2.6), 0.105, 10);
    k.pipe(&[vec3(-1.45, 2.3, -0.35), vec3(-1.62, 3.55, -0.35), vec3(-1.62, 3.72, 4.05), vec3(-1.62, 3.3, 4.3)], 0.35, 0.17, 12, BONE); k.beam(vec3(-1.25, 3.3, 2.4), vec3(-1.62, 3.5, 2.4), 0.08, 0.08, 0., IRONY);
    // straw still hanging out of the hood
    if k.lod < 2 { for i in 0..9 { let l = 0.75 + 0.3 * hash2(i, 3, 9); k.at(t(-0.88 + i as f32 * 0.22, 1.55, 3.62) * rx(-0.35 - 0.2 * hash2(i, 5, 9)), |k| k.b(vec3(0., -l * 0.5, 0.), vec3(0.24, l, 0.1), 0.03, HAY)) } } else { k.b(vec3(0., 1.2, 3.75), vec3(1.8, 0.9, 0.15), 0., HAY) }
    // steps up the right side to the bridge, then on to the roof
    for i in 0..5 { let c = vec3(1.75 - i as f32 * 0.11, 0.42 * (i + 1) as f32, -2.05); k.b(c, vec3(0.42, 0.06, 0.5), 0.01, TIMBER); k.sb(c - Vec3::Y * if i == 0 { 0.06 } else { 0.18 }, vec3(0.42, if i == 0 { 0.12 } else { 0.42 }, 0.55)) } if k.lod < 2 { for z in [-2.32, -1.78] { k.beam(vec3(1.95, 0.3, z), vec3(1.2, 2.2, z), 0.05, 0.1, 0.01, IRONY) } }
    for (c, z) in [(vec3(0., 1.95, 1.0), vec3(2.4, 1.95, 5.3)), (vec3(0., 3.35, 1.08), vec3(2.7, 0.95, 3.6)), (vec3(0., 2.12, -1.5), vec3(2.2, 0.12, 1.6)), (vec3(0., 2.55, -2.12), vec3(1.9, 0.8, 0.22)), (vec3(0., 4.04, -1.52), vec3(2.5, 0.14, 1.85)), (vec3(0., 2.62, -0.98), vec3(0.6, 0.95, 0.5)), (vec3(0., 0.79, -3.55), vec3(6.8, 0.94, 0.6)), (vec3(0., 1.15, -2.5), vec3(1.3, 0.9, 1.7)), (vec3(-1.62, 3.6, 1.9), vec3(0.36, 0.4, 4.6))] { k.sb(c, z) }
    k.mir(|k| { k.sb(vec3(3.38, 0.82, -3.9), vec3(0.12, 1.0, 1.5)) });
}

/// Turning parts of Patience, each modelled round its own axle (along X, at the origin), so Living World can spin them.
/// Places on the body: reel (0, 1.32, -4.05) r 0.72; front wheels (0, 0.98, -0.95) r 0.98; rear wheels (0, 0.56, 2.75) r 0.56.
fn patience_reel(k: &mut K) {
    let (y0, z0, rr) = (0.0f32, 0.0f32, 0.66f32); k.rod(vec3(-3.25, y0, z0), vec3(3.25, y0, z0), 0.055, 8, IRONY); k.sb(Vec3::ZERO, vec3(6.4, 1.0, 1.0));
    for i in 0..5 { let a = 0.35 + i as f32 / 5. * TAU; let (y, z) = (y0 + a.sin() * rr, z0 + a.cos() * rr); k.b(vec3(0., y, z), vec3(6.4, 0.13, 0.035), 0.008, BONE);
        if k.lod < 2 { for x in [-3.1, -1.05, 1.05, 3.1] { k.beam(vec3(x, y0, z0), vec3(x, y, z), 0.06, 0.03, 0., OX_D) } } if k.hi() { for j in 0..20 { let x = -3.05 + j as f32 * 0.321; k.rod(vec3(x, y, z), vec3(x, y - 0.24, z + 0.05), 0.009, 4, STEEL) } } }
}
fn patience_front(k: &mut K) { for x in [-1.52, 1.52] { spoked(k, vec3(x, 0., 0.), 0.98, 0.52, 12, YOLK); k.sb(vec3(x, 0., 0.), vec3(0.5, 1.4, 1.4)) } }
fn patience_rear(k: &mut K) { for x in [-1.18, 1.18] { spoked(k, vec3(x, 0., 0.), 0.56, 0.3, 8, YOLK); k.sb(vec3(x, 0., 0.), vec3(0.28, 0.8, 0.8)) } }

/// Grey box of the great mill (docs/REGIONS.md): right volumes, floors, door, stair and gallery; no detail yet. Door on -Z.
fn mill_grey(k: &mut K) {
    let (w, d, h, f) = (13.0f32, 11.0f32, 15.0f32, 0.35f32); let (dw, dh) = (3.2f32, 3.4f32);
    let wall = |k: &mut K, c: Vec3, sz: Vec3| { k.b(c, sz, 0., OX); k.sb(c, sz) }; let deck = |k: &mut K, c: Vec3, sz: Vec3| { k.b(c, sz, 0., TIMBER_G); k.sb(c, sz) };
    wall(k, vec3(0., h * 0.5, d * 0.5), vec3(w, h, f)); for x in [-1., 1.] { wall(k, vec3(x * w * 0.5, h * 0.5, 0.), vec3(f, h, d)); wall(k, vec3(x * (w + dw) * 0.25, dh * 0.5, -d * 0.5), vec3((w - dw) * 0.5, dh, f)); wall(k, vec3(x * (w + 1.8) * 0.25, 8.15, -d * 0.5), vec3((w - 1.8) * 0.5, 2.5, f)) }
    wall(k, vec3(0., (dh + 6.9) * 0.5, -d * 0.5), vec3(w, 6.9 - dh, f)); wall(k, vec3(0., (9.4 + h) * 0.5, -d * 0.5), vec3(w, h - 9.4, f));
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] { k.b(vec3(x * w * 0.5, h * 0.5, z * d * 0.5), vec3(0.7, h + 0.2, 0.7), 0.05, BONE) }
    k.ex(&[vec2(-w * 0.5 - 0.8, h), vec2(w * 0.5 + 0.8, h), vec2(w * 0.24, h + 4.6), vec2(-w * 0.24, h + 4.6)], d + 1.6, 0.05, Mat4::IDENTITY, s(Mat::MetalPainted, 0x5D6A78)); k.sb(vec3(0., h + 1.2, 0.), vec3(w * 0.85, 2.4, d + 1.0)); k.sb(vec3(0., h + 3.4, 0.), vec3(w * 0.55, 2.2, d + 1.0));
    // floor at 6.9 with a stair well, gallery round three sides
    deck(k, vec3(1.2, 6.8, 0.), vec3(w - 2.8, 0.2, d - 0.4)); deck(k, vec3(-w * 0.5 + 1.3, 6.8, d * 0.5 - 1.3), vec3(2.4, 0.2, 2.2)); deck(k, vec3(0., 6.8, -d * 0.5 - 1.1), vec3(w + 4.4, 0.2, 2.2)); for x in [-1., 1.] { deck(k, vec3(x * (w * 0.5 + 1.1), 6.8, 0.), vec3(2.2, 0.2, d)) }
    k.sb(vec3(0., 7.4, -d * 0.5 - 2.15), vec3(w + 4.4, 1.0, 0.1)); k.b(vec3(0., 7.85, -d * 0.5 - 2.15), vec3(w + 4.4, 0.1, 0.1), 0., BONE); for i in 0..10 { let x = (i as f32 / 9. - 0.5) * (w + 4.2); k.b(vec3(x, 7.35, -d * 0.5 - 2.15), vec3(0.1, 1.0, 0.1), 0., BONE); k.beam(vec3(x * 0.75, 4.9, -d * 0.5), vec3(x, 6.7, -d * 0.5 - 2.0), 0.18, 0.18, 0., TIMBER_D) }
    let (a, b) = (vec3(-w * 0.5 + 1.3, 0., -d * 0.5 + 0.9), vec3(-w * 0.5 + 1.3, 6.9, d * 0.5 - 2.3)); for i in 0..23 { k.b(a.lerp(b, (i as f32 + 0.5) / 23.), vec3(2.0, 0.09, 0.36), 0., TIMBER) } k.sramp(a, b, 2.0, 0.2);
    // hub and four bare lattice sails, 22 m across
    let c = vec3(0., 12.4, -d * 0.5 - 2.9); k.rod(vec3(c.x, c.y, -d * 0.5), c, 0.35, 8, IRONY);
    k.at(Mat4::from_translation(c) * rz(0.42), |k| for q in 0..4 { k.at(rz(q as f32 * FRAC_PI_2), |k| { k.b(vec3(0., 5.6, 0.), vec3(0.3, 11.2, 0.24), 0., BONE); for x in [0.95, 1.9] { k.b(vec3(x, 6.6, 0.), vec3(0.12, 8.6, 0.1), 0., BONE) } for j in 0..10 { k.b(vec3(0.95, 2.5 + j as f32 * 0.92, 0.), vec3(2.0, 0.1, 0.08), 0., BONE) } }) });
}

/// One 8 m bay of the launder along X: a zinc half-pipe full of moving water, water level at y = 0, carried by brick piers.
fn launder_bay(k: &mut K) {
    let r = 0.85f32; let n = [14, 8, 4][k.lod.min(2) as usize]; let shell = |r: f32, sign: f32| grid(&lin(0., PI, n), &[-4., 4.], 60., |u, v| vec3(v * sign, 0.25 - u.sin() * r, u.cos() * r));
    k.put(shell(r, -1.), ZINC); k.put(shell(r - 0.04, 1.), ZINC.k(0.8)); k.b(vec3(0., -0.02, 0.), vec3(8.0, 0.04, 1.44), 0., POND);
    let arc = |i: usize| { let a = i as f32 / 6. * PI; vec3(0., 0.25 - a.sin() * (r + 0.03), a.cos() * (r + 0.03)) }; for x in [-3.92, 3.92] { for i in 1..7 { k.beam(vec3(x, 0., 0.) + arc(i - 1), vec3(x, 0., 0.) + arc(i), 0.14, 0.05, 0., OX_D) } }
    for z in [-1., 1.] { k.b(vec3(0., 0.27, z * (r + 0.02)), vec3(8.0, 0.09, 0.14), 0.02, OX); k.sb(vec3(0., 0.0, z * r), vec3(8.0, 0.66, 0.12)) } if k.hi() { for x in [-2.4, 0., 2.4] { k.rod(vec3(x, 0.27, -r), vec3(x, 0.27, r), 0.02, 6, IRONY) } } k.sb(vec3(0., -0.32, 0.), vec3(8.0, 0.4, 1.3));
}
/// Pier for the launder: top at y = 0, reaches 7.4 m down. Sink it to where the trough needs it.
fn launder_pier(k: &mut K) { k.b(vec3(0., -0.13, 0.), vec3(1.25, 0.26, 2.15), 0.04, STONE); k.b(vec3(0., -3.8, 0.), vec3(0.95, 7.2, 1.75), 0.03, BRICK); if k.lod < 2 { for y in [-0.45, -2.6] { k.b(vec3(0., y, 0.), vec3(1.07, 0.16, 1.87), 0.02, BRICK.k(0.85)) } } k.sb(vec3(0., -3.7, 0.), vec3(1.0, 7.4, 1.8)) }

/// Dew pond: clay-lined basin inside a low ring of field stones, with a duck plank. 10 x 8 m.
fn dew_pond(k: &mut K) {
    let n = [26, 16, 10][k.lod.min(2) as usize]; let (a, b) = (4.6f32, 3.6f32); let mouth = 1.2f32..1.75; let turn = |u: f32| Quat::from_rotation_y((u.cos() * b).atan2(u.sin() * a) - FRAC_PI_2);
    k.at(Mat4::from_scale(vec3(a, 1., b)), |k| { k.lathe(Vec3::ZERO, &[(1.13, -0.1), (1.09, 0.12), (1.02, 0.2), (0.96, 0.17), (0.92, 0.02)], 30, s(Mat::Dirt, 0xC9A878)); k.c(vec3(0., -0.05, 0.), 0.97, 0.97, 0.16, 30, 0., POND) });
    for i in 0..n { let u = i as f32 / n as f32 * TAU; if mouth.contains(&u) { continue } let h = hash2(i as i32, 7, 3); k.br(vec3(u.cos() * a * 1.02, 0.14 + h * 0.08, u.sin() * b * 1.02), vec3(0.5 + 0.2 * h, 0.34 + 0.16 * h, TAU * 4.1 / n as f32 * 0.92), 0.09, turn(u) * Quat::from_rotation_y(0.2 * (h - 0.5)), STONE.k(0.86 + 0.2 * h)) }
    k.beam(vec3(0.9, 0.05, 4.3), vec3(1.1, 0.42, 1.3), 0.5, 0.06, 0.01, TIMBER); k.rod(vec3(1.1, 0., 1.35), vec3(1.1, 0.42, 1.35), 0.05, 6, TIMBER_D);
    for i in 0..12 { let u = i as f32 / 12. * TAU; if mouth.contains(&u) { continue } k.sbr(vec3(u.cos() * a * 1.02, 0.14, u.sin() * b * 1.02), vec3(0.55, 0.42, 2.1), turn(u)) } k.sb(vec3(0., 0.0, 0.), vec3(a * 1.6, 0.12, b * 1.6));
}

/// Two-wheeled hay cart resting on its shafts, half loaded, gourds in the hay. Boards take the tint.
fn hay_cart(k: &mut K) {
    let paint = s(Mat::WoodPainted, 0xF4F1EA).tint(); for x in [-1.0, 1.0] { spoked(k, vec3(x, 0.72, 0.45), 0.72, 0.12, 10, s(Mat::WoodPainted, 0xE0A640)); k.sb(vec3(x, 0.72, 0.45), vec3(0.14, 1.4, 1.3)) } k.rod(vec3(-1.0, 0.72, 0.45), vec3(1.0, 0.72, 0.45), 0.05, 8, IRONY);
    k.at(t(0., 0.86, 0.45) * rx(-0.17), |k| {
        k.b(Vec3::ZERO, vec3(1.56, 0.08, 2.9), 0.01, TIMBER); k.mir(|k| { for y in [0.24, 0.56] { k.b(vec3(0.80 + y * 0.18, y, 0.), vec3(0.05, 0.24, 2.9), 0.01, paint) } for z in [-1.25, 0., 1.25] { k.beam(vec3(0.82, -0.08, z), vec3(0.98, 0.84, z), 0.07, 0.07, 0.01, TIMBER_D) } k.beam(vec3(0.5, -0.05, -1.2), vec3(0.42, 0.02, -3.0), 0.08, 0.09, 0.015, TIMBER_D) });
        k.b(vec3(0., 0.35, 1.44), vec3(1.66, 0.5, 0.05), 0.01, paint); k.b(vec3(0., 0.24, -1.44), vec3(1.66, 0.3, 0.05), 0.01, paint); k.at(Mat4::from_scale(vec3(0.84, 1., 1.38)), |k| k.lathe(vec3(0., 0.04, 0.), &[(1.0, 0.), (1.0, 0.5), (0.9, 0.78), (0.55, 1.02), (0., 1.12)], 14, HAY));
        if k.lod < 2 { for (x, z, r, y) in [(0.3, -0.7, 0.19, 1.0), (-0.22, -0.95, 0.16, 0.86), (0.05, -0.35, 0.15, 1.12)] { k.at(t(x, y, z) * Mat4::from_scale(vec3(1., 0.78, 1.)), |k| k.ball(Vec3::ZERO, r, 12, s(Mat::Flat, 0xE88A34))); k.rod(vec3(x, y + r * 0.7, z), vec3(x + 0.03, y + r * 1.05, z), 0.02, 5, s(Mat::Flat, 0x6E8A44)) } }
        if k.lod < 2 { for i in 0..26 { let (a, h) = (i as f32 * 2.4, hash2(i, 21, 6)); let e = 0.55 + 0.42 * hash2(i, 22, 6); let c = vec3(a.cos() * e * 0.84, 0.52 + 0.62 * (1. - e * e * 0.8).max(0.).sqrt(), a.sin() * e * 1.38); k.br(c, vec3(0.10, 0.09, 0.62 + 0.3 * h), 0.02, Quat::from_rotation_y(a * 1.7) * Quat::from_rotation_x(0.35 * (h - 0.4)), HAY.k(0.82 + 0.3 * h)) } }
        if k.hi() { k.rod(vec3(-0.4, 0.8, 0.5), vec3(-0.75, 1.75, 1.1), 0.02, 6, TIMBER_D) } k.sb(vec3(0., 0.42, 0.), vec3(1.75, 0.95, 2.95)); k.sb(vec3(0., 0.0, -2.2), vec3(1.0, 0.1, 1.6)) });
}

/// Eight sheaves leaning on each other, tied at the neck.
fn stook(k: &mut K) {
    let n = if k.lod == 2 { 4 } else { 8 }; for i in 0..n { let a = i as f32 / n as f32 * TAU; let h = hash2(i, 11, 4); let d = vec3(a.cos(), 0., a.sin()); let (f, top) = (d * (0.62 + 0.1 * h), d * 0.14 + Vec3::Y * (1.12 + 0.1 * h)); k.tube(&[f, f.lerp(top, 0.62), top, top + d * 0.12 + Vec3::Y * 0.36], &[if n == 4 { 0.34 } else { 0.21 }, 0.12, 0.09, 0.2], 7, HAY.k(0.88 + 0.2 * h)); if k.hi() { k.ring(f.lerp(top, 0.66), 0.125, 0.018, 8, s(Mat::Flat, 0xB98A3C)) } }
    k.sb(vec3(0., 0.7, 0.), vec3(1.0, 1.4, 1.0));
}

/// Course marker of the barrow race: a banded pole with two long pennants. The upper one takes the tint.
fn race_flag(k: &mut K) {
    k.c(Vec3::ZERO, 0.045, 0.035, 3.3, 8, 0.01, BONE); k.bands(vec3(0., 0.7, 0.), vec3(0., 1.5, 0.), 0.052, 8); k.ball(vec3(0., 3.34, 0.), 0.07, 8, AMBER); let n = [8, 4, 2][k.lod.min(2) as usize];
    for (y, l, h, c) in [(3.05f32, 1.7f32, 0.62f32, s(Mat::Fabric, 0xF4F1EA).tint()), (2.35, 1.15, 0.42, s(Mat::Fabric, 0xF4EBD3))] { let m = grid(&lin(0., 1., n), &[0., 1.], 60., |u, v| vec3(0.04 + u * l, y - 0.12 * u * u + (0.5 - v) * h * (1. - 0.86 * u), 0.14 * u * (u * 7. + y).sin())); k.put(two_sided(m), c) }
    k.sb(vec3(0., 1.6, 0.), vec3(0.12, 3.2, 0.12));
}

/// Two split rails on leaning posts, 5 m to a panel, posts at +-1.25 like the plank fence.
fn fence_rail(k: &mut K) { rail_posts(k); let n = if k.lod == 2 { 4 } else { 6 };
    for (i, y) in [0.52f32, 0.98].into_iter().enumerate() { let h = |q: i32| hash2(q + i as i32 * 9, 31, 5) * 0.09 - 0.045; k.tube(&[vec3(-2.5, y, 0.02), vec3(-1.25, y + h(1), -0.03), vec3(0., y + h(2) - 0.03, 0.02), vec3(1.25, y + h(3), -0.03), vec3(2.5, y, 0.02)], &[0.055, 0.07, 0.06, 0.07, 0.055], n, if i == 0 { TIMBER_G } else { TIMBER }) }
    k.sb(vec3(0., 0.55, 0.), vec3(5.0, 1.1, 0.14)); }
fn rail_posts(k: &mut K) { for (i, x) in [-1.25f32, 1.25].into_iter().enumerate() { k.at(t(x, 0., 0.) * rx(0.05 - 0.09 * i as f32), |k| k.c(vec3(0., -0.3, 0.), 0.085, 0.07, 1.52, 7, 0.015, TIMBER_D)) } }
/// The same panel after a winter: one rail down in the grass, one hanging. Low enough to step over.
fn fence_fallen(k: &mut K) { rail_posts(k); let n = if k.lod == 2 { 4 } else { 6 };
    k.tube(&[vec3(-2.5, 0.52, 0.02), vec3(-1.25, 0.5, -0.03), vec3(0.9, 0.06, -0.35)], &[0.055, 0.07, 0.06], n, TIMBER_G); k.tube(&[vec3(-0.7, 0.07, 0.42), vec3(0.8, 0.06, 0.62), vec3(2.3, 0.08, 0.5)], &[0.06, 0.07, 0.055], n, TIMBER);
    for x in [-1.25, 1.25] { k.sb(vec3(x, 0.6, 0.), vec3(0.2, 1.2, 0.2)) } }
/// Somebody was too warm: a jacket over a post, straw hat on top. The jacket takes the tint.
fn coat_post(k: &mut K) { let coat = s(Mat::Fabric, 0xF4F1EA).tint();
    k.c(vec3(0., -0.3, 0.), 0.075, 0.065, 1.55, 8, 0.015, TIMBER_D); k.at(t(0., 0., -0.02) * Mat4::from_scale(vec3(1.35, 1., 0.62)), |k| k.lathe(Vec3::ZERO, &[(0.25, 0.42), (0.23, 0.72), (0.2, 0.98), (0.12, 1.14), (0.07, 1.17)], 12, coat));
    for e in [-1.0f32, 1.0] { k.tube(&[vec3(e * 0.2, 1.05, -0.02), vec3(e * 0.31, 0.8, -0.05), vec3(e * 0.3, 0.5, -0.03)], &[0.085, 0.075, 0.07], 8, coat) }
    k.at(t(0., 1.24, 0.) * rx(0.12), |k| k.lathe(Vec3::ZERO, &[(0.27, 0.), (0.13, 0.03), (0.12, 0.13), (0.06, 0.16), (0., 0.16)], 14, HAY)); k.sb(vec3(0., 0.6, 0.), vec3(0.4, 1.2, 0.3)) }
/// Lunch in the grass: a cloth, a basket, a stone jug and two cups.
fn field_lunch(k: &mut K) {
    k.br(vec3(0., 0.02, 0.), vec3(1.5, 0.03, 1.2), 0.01, Quat::from_rotation_y(0.15), s(Mat::Fabric, 0xEE6345)); k.br(vec3(0., 0.037, 0.), vec3(1.2, 0.012, 0.9), 0., Quat::from_rotation_y(0.15), s(Mat::Fabric, 0xF4EBD3));
    k.at(t(-0.32, 0.04, 0.12) * Mat4::from_scale(vec3(1.3, 1., 0.85)), |k| { k.lathe(Vec3::ZERO, &[(0.17, 0.), (0.22, 0.2), (0.235, 0.21), (0.2, 0.2), (0.15, 0.06)], 14, s(Mat::WoodRough, 0xC9A060)); k.at(t(0., 0.2, 0.) * rx(FRAC_PI_2), |k| k.ring(Vec3::ZERO, 0.2, 0.016, 14, TIMBER_D)); k.ball(vec3(0.02, 0.2, 0.), 0.11, 9, s(Mat::Flat, 0xD8A05A)) });
    k.lathe(vec3(0.3, 0.04, -0.12), &[(0.1, 0.), (0.15, 0.1), (0.14, 0.24), (0.06, 0.33), (0.075, 0.38), (0.05, 0.38)], 14, s(Mat::Rock, 0x4E86A8)); for (x, z) in [(0.52, 0.16), (0.16, 0.28)] { k.lathe(vec3(x, 0.04, z), &[(0.04, 0.), (0.055, 0.1), (0.045, 0.1), (0.03, 0.02)], 10, s(Mat::Flat, 0xF4EBD3)) } }
/// Little plank jetty for a pond, 4 m, walks out toward -Z.
fn jetty(k: &mut K) { let n = if k.lod == 2 { 1 } else { 11 }; for i in 0..n { let w = 4.0 / n as f32; k.br(vec3(0., 0.42, 1.8 - (i as f32 + 0.5) * w), vec3(1.3, 0.06, w * 0.92), 0.01, Quat::from_rotation_y((hash2(i, 41, 5) - 0.5) * 0.06), if hash2(i, 42, 5) < 0.3 { TIMBER_G } else { TIMBER }) }
    for (x, z) in [(-0.55, 1.5), (0.55, 1.5), (-0.55, -0.3), (0.55, -0.3), (-0.55, -2.0), (0.55, -2.0)] { k.c(vec3(x, -0.4, z), 0.075, 0.07, if z < -1.5 { 1.25 } else { 0.8 }, 8, 0.015, TIMBER_D) } k.sb(vec3(0., 0.22, -0.2), vec3(1.3, 0.46, 4.0)); }

/// The harvest supper, half laid: 8 m of trestle table with a runner, loaves, jugs, plates and lanterns, a bench on each long side. Long side along X.
fn supper_table(k: &mut K) {
    for (i, z) in [-0.33f32, 0., 0.33].into_iter().enumerate() { k.b(vec3(0., 0.76, z), vec3(8.0, 0.05, 0.32), 0.008, if i == 1 { TIMBER_G } else { TIMBER }) } for x in [-3.3f32, 0., 3.3] { for e in [-1.0f32, 1.0] { k.beam(vec3(x - 0.3, 0., e * 0.4), vec3(x + 0.05, 0.74, e * 0.3), 0.07, 0.07, 0.01, TIMBER_D); k.beam(vec3(x + 0.3, 0., e * 0.4), vec3(x - 0.05, 0.74, e * 0.3), 0.07, 0.07, 0.01, TIMBER_D) } }
    for e in [-1.0f32, 1.0] { k.b(vec3(0., 0.44, e * 0.92), vec3(7.4, 0.06, 0.3), 0.012, TIMBER_G); for x in [-3.1f32, 0., 3.1] { k.b(vec3(x, 0.21, e * 0.92), vec3(0.08, 0.42, 0.26), 0.01, TIMBER_D) } k.sb(vec3(0., 0.24, e * 0.92), vec3(7.4, 0.48, 0.3)) }
    k.b(vec3(0., 0.79, 0.), vec3(8.06, 0.012, 0.4), 0., s(Mat::Fabric, 0xEE6345)); k.sb(vec3(0., 0.4, 0.), vec3(8.0, 0.8, 1.0));
    if k.lod < 2 { for i in 0..7 { let x = -3.45 + i as f32 * 1.15; for e in [-1.0f32, 1.0] { if hash2(i, e as i32, 51) < 0.2 { continue } k.lathe(vec3(x, 0.785, e * 0.34), &[(0.07, 0.), (0.13, 0.018), (0.12, 0.022), (0., 0.012)], 12, s(Mat::Flat, 0xF4EBD3)); k.lathe(vec3(x + 0.22, 0.785, e * 0.3), &[(0.035, 0.), (0.045, 0.1), (0.035, 0.1), (0.025, 0.02)], 8, s(Mat::MetalPainted, 0x2B9A98)) } } }
    for (i, x) in [-2.9f32, -0.6, 1.7].into_iter().enumerate() { k.at(t(x, 0.8, 0.02) * ry(0.4 * i as f32) * Mat4::from_scale(vec3(1.6, 0.8, 1.)), |k| k.ball(vec3(0., 0.08, 0.), 0.12, 10, s(Mat::Flat, 0xB9773A))); k.lathe(vec3(x + 0.75, 0.795, 0.), &[(0.08, 0.), (0.12, 0.08), (0.11, 0.2), (0.05, 0.28), (0.065, 0.32)], 12, s(Mat::Flat, 0x4E86A8)) }
    for x in [-1.75f32, 2.95] { k.c(vec3(x, 0.795, 0.), 0.08, 0.08, 0.04, 10, 0.005, INK); k.c(vec3(x, 0.835, 0.), 0.06, 0.06, 0.16, 10, 0., s(Mat::Flat, 0xFFD98A)); k.cone(vec3(x, 0.995, 0.), vec3(x, 1.09, 0.), 0.085, 0.02, 10, INK) } }
/// Ten metres of pennants between two poles, 3.4 m up: walk under it.
fn bunting(k: &mut K) {
    for x in [-5.0f32, 5.0] { k.c(vec3(x, -0.2, 0.), 0.06, 0.045, 3.75, 8, 0.012, BONE); k.ball(vec3(x, 3.58, 0.), 0.075, 8, s(Mat::WoodPainted, 0xEE6345)); k.sb(vec3(x, 1.7, 0.), vec3(0.14, 3.4, 0.14)) }
    let sag = |x: f32| 3.42 - 0.55 * (1. - (x / 5.).powi(2)); k.tube(&(0..=10).map(|i| { let x = -5. + i as f32; vec3(x, sag(x), 0.) }).collect::<Vec<_>>(), &[0.014], 4, BONE);
    let n = if k.lod == 2 { 9 } else { 17 }; for i in 0..n { let x = -4.6 + 9.2 * i as f32 / (n - 1) as f32; let w = 4.4 / n as f32; let m = grid(&[-1., 0., 1.], &[0., 1.], 60., |u, v| vec3(x + u * w * 0.5 * (1. - 0.96 * v), sag(x + u * w * 0.5) - 0.42 * v, 0.07 * v * (i as f32 * 1.7).sin())); k.put(two_sided(m), s(Mat::Fabric, [0xEE6345, 0xF4EBD3, 0x2B9A98, 0xE8B04A][i % 4])) } }
/// Full sacks, leaning on each other: the barrow run's freight.
fn grain_sacks(k: &mut K) { for (i, (x, y, z, a, lie)) in [(-0.42f32, 0., 0.1f32, 0.2f32, false), (0.08, 0., -0.08, 1.1, false), (0.55, 0., 0.14, 2.0, false), (-0.1, 0., 0.5, 0.4, true), (0.1, 0.62, 0.05, 0.9, true)].into_iter().enumerate() {
        let c = s(Mat::Fabric, 0xD9BE8C).k(0.92 + 0.03 * i as f32); let q = if lie { t(x - 0.35, y + 0.17, z) * ry(a * 0.3) * rz(-FRAC_PI_2) } else { t(x, y, z) * ry(a) * rx(0.08) }; k.at(q * Mat4::from_scale(vec3(1.05, 1., 0.8)), |k| k.lathe(Vec3::ZERO, &[(0.14, 0.), (0.23, 0.08), (0.245, 0.35), (0.2, 0.58), (0.07, 0.68), (0.11, 0.78), (0., 0.76)], 12, c)) }
    k.sb(vec3(0.06, 0.4, 0.1), vec3(1.5, 0.8, 0.85)) }

/// Open shed against a wall (the wall is at z = +1.5): sloping board roof on three posts, split wood, a scythe and a rake under it. Front -Z.
fn lean_to(k: &mut K) {
    for x in [-3.7f32, 0., 3.7] { k.b(vec3(x, 1.15, -1.35), vec3(0.16, 2.3, 0.16), 0.02, TIMBER_D); k.beam(vec3(x, 2.28, -1.6), vec3(x, 3.1, 1.48), 0.1, 0.14, 0.01, TIMBER_D); k.sb(vec3(x, 1.15, -1.35), vec3(0.18, 2.3, 0.18)) } k.b(vec3(0., 2.3, -1.35), vec3(7.9, 0.16, 0.14), 0.015, TIMBER_D);
    let n = if k.lod == 2 { 1 } else { 14 }; for i in 0..n { let w = 8.2 / n as f32; let h = hash2(i, 61, 5); k.beam(vec3(-4.1 + (i as f32 + 0.5) * w, 2.33 + 0.02 * h, -1.85), vec3(-4.1 + (i as f32 + 0.5) * w, 3.2 + 0.02 * h, 1.5), w * 0.97, 0.05, 0.006, if h < 0.3 { TIMBER_G } else { OX.k(0.9 + 0.2 * h) }) } k.sbr(vec3(0., 2.78, -0.17), vec3(8.2, 0.12, 3.46), Quat::from_rotation_x(-0.254));
    let (a, b) = if k.lod == 0 { (11, 6) } else if k.lod == 1 { (6, 3) } else { (1, 1) }; for i in 0..a { for j in 0..b { let (w, h) = (3.0 / a as f32, 1.3 / b as f32); let q = hash2(i, j, 62); k.br(vec3(-3.4 + (i as f32 + 0.5) * w, (j as f32 + 0.5) * h, 0.95 - 0.06 * q), vec3(w * 0.9, h * 0.9, 0.7), 0.02, Quat::from_rotation_z((q - 0.5) * 0.3), if q < 0.5 { TIMBER } else { TIMBER_D }) } } k.sb(vec3(-1.9, 0.65, 0.95), vec3(3.0, 1.3, 0.8));
    if k.lod < 2 { k.rod(vec3(1.2, 0.02, 0.7), vec3(1.45, 1.9, 1.35), 0.022, 6, TIMBER); k.b(vec3(1.18, 0.08, 0.66), vec3(0.62, 0.05, 0.06), 0.005, TIMBER_D); k.rod(vec3(2.4, 0.02, 0.8), vec3(2.2, 1.8, 1.35), 0.022, 6, TIMBER); k.tube(&[vec3(2.2, 1.78, 1.3), vec3(1.95, 1.9, 1.2), vec3(1.6, 1.8, 1.1)], &[0.035, 0.025, 0.006], 5, ZINC) }
    k.lathe(vec3(3.0, 0., 0.7), &[(0.3, 0.), (0.36, 0.35), (0.34, 0.8), (0.3, 0.8), (0.28, 0.7), (0., 0.7)], 14, TIMBER_D); k.sb(vec3(3.0, 0.4, 0.7), vec3(0.6, 0.8, 0.6)) }
/// Loft hatch with a crane beam over it, a sack halfway up. The wall is at z = +0.1; the hatch sits 4.6 m up and is shut.
fn loft_hoist(k: &mut K) {
    k.b(vec3(0., 5.5, 0.04), vec3(1.9, 1.9, 0.08), 0.01, OX); k.b(vec3(0., 5.5, -0.01), vec3(0.05, 1.8, 0.05), 0., INK); for e in [-1.0f32, 1.0] { k.b(vec3(e * 0.98, 5.5, 0.), vec3(0.14, 2.1, 0.12), 0.01, BONE); k.beam(vec3(e * 0.12, 4.7, -0.01), vec3(e * 0.85, 6.3, -0.01), 0.1, 0.03, 0., BONE) } for y in [4.5, 6.5] { k.b(vec3(0., y, 0.), vec3(2.1, 0.14, 0.12), 0.01, BONE) }
    k.b(vec3(0., 6.95, -0.75), vec3(0.2, 0.22, 1.8), 0.02, TIMBER_D); k.beam(vec3(0., 6.3, 0.05), vec3(0., 6.86, -1.0), 0.12, 0.12, 0.01, TIMBER_D); k.at(t(0., 6.66, -1.45) * rz(FRAC_PI_2), |k| k.c(vec3(0., -0.04, 0.), 0.16, 0.16, 0.08, 14, 0.01, IRONY)); k.rod(vec3(0., 6.6, -1.6), vec3(0., 3.1, -1.6), 0.016, 5, BONE); k.rod(vec3(0., 6.6, -1.3), vec3(0.5, 1.1, -0.1), 0.016, 5, BONE);
    k.lathe(vec3(0., 2.3, -1.6), &[(0.14, 0.), (0.24, 0.08), (0.25, 0.4), (0.18, 0.66), (0.06, 0.76), (0.1, 0.84), (0., 0.82)], 12, s(Mat::Fabric, 0xD9BE8C)) }
/// Ladder leaning on a wall at z = +0.9, 5 m.
fn wall_ladder(k: &mut K) { for x in [-0.24f32, 0.24] { k.beam(vec3(x, 0., -0.45), vec3(x * 0.85, 4.9, 0.86), 0.05, 0.08, 0.008, TIMBER) } let n = if k.lod == 2 { 6 } else { 15 }; for i in 0..n { let u = (i as f32 + 0.8) / (n as f32 + 0.6); k.rod(vec3(-0.25, 4.9 * u, -0.45 + 1.31 * u), vec3(0.25, 4.9 * u, -0.45 + 1.31 * u), 0.02, 5, TIMBER_G) } k.sbr(vec3(0., 2.45, 0.2), vec3(0.6, 5.0, 0.12), Quat::from_rotation_x(0.262)) }
/// Climber on a wall at z = +0.1, 5 m wide, 4.5 m high, thinning upward, with a few coral blossoms.
fn wall_ivy(k: &mut K) { k.b(vec3(0., 0.05, -0.12), vec3(2.9, 0.2, 0.62), 0.05, s(Mat::Dirt, 0x8A6A4A));
    for i in 0..5 { let x = -1.6 + i as f32 * 0.8; let e = (hash2(i, 63, 5) - 0.5) * 1.6; k.tube(&[vec3(x * 0.3, 0., 0.02), vec3(x * 0.7, 1.4, 0.05), vec3(x + e * 0.5, 2.6, 0.06), vec3(x * 1.2 + e, 3.9, 0.07)], &[0.05, 0.035, 0.022, 0.01], 5, TIMBER_D) }
    let n = [230, 90, 34][k.lod.min(2) as usize]; let big = [0.30f32, 0.46, 0.78][k.lod.min(2) as usize]; for i in 0..n { let (a, b, c) = (hash2(i, 64, 5), hash2(i, 65, 5), hash2(i, 66, 5)); let y = 0.06 + 4.3 * a.powf(1.25); let x = (b - 0.5) * (2.2 + 2.6 * (y * 0.75).sin().abs()) * (1.15 - 0.12 * y); let w = big * (0.7 + 0.6 * c);
        let m = grid(&[-0.5, 0., 0.5], &[0., 0.5, 1.], 60., |u, v| vec3(u * w * (1.1 - 0.9 * (v - 0.35).abs() * 1.5), -v * w, -0.05 - 0.05 * c - 0.07 * (1. - (2. * u).abs()) - 0.05 * v)); k.put(two_sided(m).rot(Quat::from_rotation_z((c - 0.5) * 1.4)).at(vec3(x, y, 0.)), s(Mat::Flat, if c < 0.4 { 0x4F8A3A } else if c < 0.8 { 0x68A544 } else { 0x3E7434 })) }
    if k.lod == 0 { for i in 0..16 { let (a, b) = (hash2(i, 67, 5), hash2(i, 68, 5)); k.ball(vec3((b - 0.5) * 3.2, 0.9 + 3. * a, -0.17), 0.06, 6, s(Mat::Flat, 0xEE6345)) } } }
/// A straw hat somebody hung on a stick, head-high above the maize lane.
fn stray_hat(k: &mut K) { k.rod(vec3(0., -0.1, 0.), vec3(0.06, 2.1, 0.02), 0.018, 5, TIMBER); k.at(t(0.06, 2.06, 0.02) * rx(0.2) * rz(-0.25), |k| { k.lathe(Vec3::ZERO, &[(0.3, 0.), (0.14, 0.03), (0.13, 0.14), (0.06, 0.17), (0., 0.17)], 14, HAY); k.lathe(Vec3::ZERO, &[(0.146, 0.03), (0.142, 0.08)], 14, s(Mat::Fabric, 0xEE6345)) }) }
/// A board on two ropes, for the limb of a big oak. The ropes end 4.4 m up, inside the crown.
fn rope_swing(k: &mut K) { k.br(vec3(0., 0.52, 0.), vec3(0.62, 0.045, 0.22), 0.01, Quat::from_rotation_z(0.05), OX); for x in [-0.26f32, 0.26] { k.rod(vec3(x, 0.5 + x * 0.05, 0.), vec3(x * 0.8, 4.4, 0.), 0.014, 5, BONE); k.ball(vec3(x, 0.47, 0.), 0.035, 6, BONE) } }
/// One bird, facing -Z: body, tail, neck, head and bill; `peck` puts the head to the ground.
fn fowl(k: &mut K, at: Vec3, yaw: f32, size: f32, coat: S, cap: S, comb: bool, peck: bool) { k.at(Mat4::from_translation(at) * ry(yaw) * Mat4::from_scale(Vec3::splat(size)), |k| {
    let head = if peck { vec3(0., 0.13, -0.36) } else { vec3(0., 0.5, -0.2) }; k.at(t(0., 0.27, 0.) * rx(if peck { 0.3 } else { -0.12 }) * Mat4::from_scale(vec3(0.8, 0.76, 1.25)), |k| k.ball(Vec3::ZERO, 0.17, 10, coat));
    k.cone(vec3(0., 0.31, 0.13), vec3(0., if comb { 0.5 } else { 0.38 }, 0.31), 0.085, 0.02, 7, coat); k.cone(vec3(0., 0.31, -0.11), head, 0.08, 0.05, 7, cap); if k.lod == 2 { return } k.ball(head, 0.066, 8, cap); k.cone(head + vec3(0., 0., -0.04), head + vec3(0., -0.02, -0.14), 0.03, 0.008, 5, YOLK);
    if comb { k.b(head + vec3(0., 0.075, 0.), vec3(0.014, 0.06, 0.09), 0., s(Mat::Flat, 0xD8402F)) } for x in [-0.055f32, 0.055] { k.rod(vec3(x, 0., 0.02), vec3(x, 0.17, 0.02), 0.01, 4, YOLK) } }) }
/// Rain water that stands where the carts turn: a thin sheet in a dark rim, no edge to stumble over.
fn puddle(k: &mut K) { let edge = |g: f32| -> Vec<Vec2> { (0..18).map(|i| { let a = i as f32 / 18. * TAU; let q = 1. + 0.2 * (a * 2. + 0.7).sin() + 0.09 * (a * 5.).cos(); vec2(a.cos() * 1.9 * q, a.sin() * 1.1 * q) * g }).collect() };
    for (g, y, p) in [(1.16, 0.004f32, s(Mat::Dirt, 0x7A5C40)), (1.0, 0.012, POND)] { k.ex(&edge(g), 0.024, 0., t(0., y, 0.) * rx(-FRAC_PI_2), p) } }
/// Three ducks that found the puddle.
fn ducks(k: &mut K) { let (white, tan, green) = (s(Mat::Flat, 0xF2EEE2), s(Mat::Flat, 0xA98A62), s(Mat::Flat, 0x2F7D5B)); fowl(k, vec3(0., -0.05, 0.), 0.4, 1.0, white, white, false, false); fowl(k, vec3(0.62, -0.05, 0.3), 1.3, 0.95, tan, green, false, false); fowl(k, vec3(-0.5, -0.05, 0.5), -0.5, 0.9, tan, tan, false, true) }
/// Three hens, two of them busy.
fn hens(k: &mut K) { let (white, rust, black) = (s(Mat::Flat, 0xF2EEE2), s(Mat::Flat, 0xB5622F), s(Mat::Flat, 0x3C3A44)); fowl(k, vec3(0., 0., 0.), 0.7, 1.0, rust, rust, true, true); fowl(k, vec3(0.7, 0., -0.35), 2.6, 1.05, white, white, true, false); fowl(k, vec3(-0.55, 0., 0.55), -1.2, 0.95, black, rust, true, true) }
/// Hen house on short legs with its ramp, and a low run of laths in front. Front -Z, 4.6 x 3.8 m.
fn hen_run(k: &mut K) {
    k.b(vec3(-1.2, 0.95, 1.1), vec3(1.9, 1.05, 1.3), 0.03, OX); for x in [-2.05f32, -0.35] { for z in [0.55f32, 1.65] { k.b(vec3(x, 0.25, z), vec3(0.1, 0.5, 0.1), 0.01, TIMBER_D) } } k.b(vec3(-1.2, 0.93, 0.44), vec3(0.42, 0.56, 0.03), 0., s(Mat::Flat, 0x2A2430)); k.beam(vec3(-1.2, 0.02, -0.75), vec3(-1.2, 0.62, 0.42), 0.4, 0.04, 0., BONE);
    for e in [-1.0f32, 1.0] { k.beam(vec3(-1.2, 1.86, 1.1), vec3(-1.2, 1.42, 1.1 + e * 0.86), 2.2, 0.06, 0.01, ZINC) }
    let mut side = |a: Vec3, b: Vec3| { let n = (a.distance(b) / if k.lod == 0 { 0.26 } else { 0.55 }).round() as i32; for y in [0.18f32, 0.72] { k.beam(a + Vec3::Y * y, b + Vec3::Y * y, 0.04, 0.05, 0., TIMBER) } if k.lod < 2 { for i in 0..=n { let q = a.lerp(b, i as f32 / n as f32); let tall = i % 5 == 0; k.b(q + Vec3::Y * if tall { 0.5 } else { 0.44 }, vec3(0.05, if tall { 1.0 } else { 0.84 }, 0.025), 0., if tall { TIMBER_D } else { TIMBER }) } } };
    side(vec3(-2.3, 0., -1.9), vec3(1.2, 0., -1.9)); side(vec3(2.3, 0., -1.9), vec3(2.3, 0., 1.9)); side(vec3(2.3, 0., 1.9), vec3(-2.3, 0., 1.9)); side(vec3(-2.3, 0., 1.9), vec3(-2.3, 0., -1.9));
    k.sb(vec3(-1.2, 0.9, 1.1), vec3(2.0, 1.8, 1.4)); k.sb(vec3(-0.55, 0.5, -1.9), vec3(3.5, 1.0, 0.08)); k.sb(vec3(2.3, 0.5, 0.), vec3(0.08, 1.0, 3.8)); k.sb(vec3(0., 0.5, 1.9), vec3(4.6, 1.0, 0.08)); k.sb(vec3(-2.3, 0.5, 0.), vec3(0.08, 1.0, 3.8));
    let (white, rust) = (s(Mat::Flat, 0xF2EEE2), s(Mat::Flat, 0xB5622F)); fowl(k, vec3(0.9, 0., -0.6), 0.9, 1.0, white, white, true, true); fowl(k, vec3(1.4, 0., 0.7), 2.4, 1.0, rust, rust, true, false); fowl(k, vec3(0.2, 0., -1.2), -2.0, 0.95, rust, rust, true, true) }
/// A worn millstone leaning at the wall behind it (+Z), its fellow flat on the ground.
fn millstone(k: &mut K) { let one = |k: &mut K, m: Mat4| k.at(m, |k| { k.lathe(Vec3::ZERO, &[(0.13, 0.), (0.74, 0.), (0.76, 0.05), (0.76, 0.2), (0.72, 0.24), (0.13, 0.24), (0.13, 0.)], 24, STONE); if k.lod < 2 { for i in 0..8 { k.at(ry(i as f32 * TAU / 8.), |k| k.beam(vec3(0.18, 0.243, 0.), vec3(0.68, 0.243, 0.16), 0.035, 0.012, 0., s(Mat::Rock, 0x8C8374))) } } });
    one(k, t(-0.2, 0.74, 0.1) * rx(-1.32)); one(k, t(1.25, 0., -0.5)); k.sb(vec3(-0.2, 0.75, 0.05), vec3(1.5, 1.5, 0.5)); k.sb(vec3(1.25, 0.12, -0.5), vec3(1.3, 0.24, 1.3)) }
