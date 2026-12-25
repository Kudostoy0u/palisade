//! Props that only region `farm` uses (Barrowmead, the grain country). Registered as `farm/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
use crate::clutter::{field_courses, field_stone, p, px, util::*, Prop, FIELD_CORE};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PROPS: &[Prop] = &[
    px("patience", patience, 5.6, 1.3, true, true), px("patience_reel", patience_reel, 3.4, 1.3, false, true), px("patience_front", patience_front, 1.9, 0.9, false, true), px("patience_rear", patience_rear, 1.4, 0.9, false, true),
    px("great_mill", great_mill, 14.5, 4.0, true, true),
    px("launder_bay", launder_bay, 4.4, 2.0, false, true), px("launder_pier", launder_pier, 3.6, 2.0, false, true),
    px("dew_pond", dew_pond, 5.4, 1.8, true, true), px("hay_cart", hay_cart, 2.4, 0.9, true, false),
    p("stook", stook, 1.0), px("rick", rick, 2.9, 1.2, true, false),
    px("fence_rail", fence_rail, 2.6, 0.7, false, false), px("fence_fallen", fence_fallen, 2.6, 0.7, false, false), p("coat_post", coat_post, 0.8), p("field_lunch", field_lunch, 0.9), p("jetty", jetty, 2.4),
    p("supper_table", supper_table, 4.2), px("bunting", bunting, 5.2, 1.0, false, false), p("grain_sacks", grain_sacks, 1.1),
    px("lean_to", lean_to, 4.4, 1.6, true, false), p("loft_hoist", loft_hoist, 2.4), p("wall_ladder", wall_ladder, 1.0), p("stray_hat", stray_hat, 0.5), p("gear_sign", gear_sign, 1.6),
    px("puddle", puddle, 2.6, 0.8, false, false), px("ducks", ducks, 0.9, 0.5, false, false), px("hens", hens, 1.0, 0.5, false, false), p("hen_run", hen_run, 2.8), p("millstone", millstone, 1.4),
    px("race_flag", race_flag, 1.7, 0.8, true, true),
    px("mast_ball", mast_ball, 2.4, 0.8, true, true), px("mast_cones", mast_cones, 2.4, 0.8, true, true),
    px("wall_stone_end", wall_stone_end, 3.0, 1.04, true, false), p("wall_post", wall_post, 0.6),
    // the beekeeper's hill
    p("hive_cottage", hive_cottage, 0.9), p("hive_terrace", hive_terrace, 1.2), px("hive_tower", hive_tower, 1.4, 0.6, true, true), px("hive_mill", hive_mill, 3.4, 0.9, true, true), px("hive_light", hive_light, 1.5, 0.6, true, true), px("hive_peak", hive_peak, 2.6, 1.0, true, true), px("bee_shed", bee_shed, 3.9, 1.4, true, true),
    px("model_road", model_road, 0.95, 0.6, false, false), px("model_beach", model_beach, 1.0, 0.6, false, false), px("model_field", model_field, 1.5, 0.9, false, false), px("model_hedge", model_hedge, 1.0, 0.5, false, false), px("model_bridge", model_bridge, 1.8, 0.8, true, false),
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

/// The great mill: a broad boarded house, 13 x 11 m and 20 m to the eaves, with a gallery round three sides at 6.9 m and four sails 28 m across.
/// Two sails carry striped cloth, two stand bare, so that it reads from the yard 380 m away. Front (-Z): doors below, gallery door above, wheat-ear sign, sails.
const MILL_W: f32 = 13.0;
const MILL_D: f32 = 11.0;
const MILL_H: f32 = 20.0;
const GALLERY: f32 = 6.9;
const MILL_DOOR: Vec2 = Vec2::new(3.2, 3.4);
const DOOR_TEAL: S = s(Mat::WoodPainted, 0x2F8C88);
const CLOTH_CORAL: S = s(Mat::Fabric, 0xF0694C);
const CLOTH_CREAM: S = s(Mat::Fabric, 0xF6EBD2);

fn great_mill(k: &mut K) {
    mill_walls(k);
    mill_roof(k);
    mill_gallery(k);
    for x in [-1.0f32, 1.0] { mill_door_leaf(k, x) }
    mill_door_frame(k);
    mill_windows(k);
    wheat_ear(k, vec3(0., 11.55, -MILL_D * 0.5 - 0.21), 3.5);
    mill_machinery(k);
    k.at(Mat4::from_translation(vec3(0., 17.6, -MILL_D * 0.5 - 2.9)) * rz(0.75), mill_sails);
}
/// A box that is seen and stops players.
fn solid(k: &mut K, c: Vec3, size: Vec3, p: S) { k.b(c, size, 0., p); k.sb(c, size) }
fn mill_walls(k: &mut K) {
    let (w, d, h, f) = (MILL_W, MILL_D, MILL_H, 0.35f32); let (dw, dh) = (MILL_DOOR.x, MILL_DOOR.y); let front = -d * 0.5;
    solid(k, vec3(0., h * 0.5, d * 0.5), vec3(w, h, f), OX);
    for x in [-1.0f32, 1.0] {
        solid(k, vec3(x * w * 0.5, h * 0.5, 0.), vec3(f, h, d), OX);
        solid(k, vec3(x * (w + dw) * 0.25, dh * 0.5, front), vec3((w - dw) * 0.5, dh, f), OX);
        solid(k, vec3(x * (w + 1.8) * 0.25, 8.15, front), vec3((w - 1.8) * 0.5, 2.5, f), OX);
    }
    solid(k, vec3(0., (dh + GALLERY) * 0.5, front), vec3(w, GALLERY - dh, f), OX);
    solid(k, vec3(0., (9.4 + h) * 0.5, front), vec3(w, h - 9.4, f), OX);
    mill_battens(k);
    // cream corner boards and two belts break the tall faces into storeys
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] { k.b(vec3(x * w * 0.5, h * 0.5, z * d * 0.5), vec3(0.7, h + 0.2, 0.7), 0.05, BONE) }
    for y in [13.6f32, h - 0.25] { for z in [-1.0f32, 1.0] { k.b(vec3(0., y, z * d * 0.5), vec3(w, 0.4, f + 0.16), 0.02, BONE) } for x in [-1.0f32, 1.0] { k.b(vec3(x * w * 0.5, y, 0.), vec3(f + 0.16, 0.4, d), 0.02, BONE) } }
    // plank floor, 2 cm above the ground the mill is sunk into
    solid(k, vec3(0., 0.07, 0.), vec3(w - f, 0.2, d - f), TIMBER);
    // brick foot, so that the boards do not stand in the wet
    for x in [-1.0f32, 1.0] { k.b(vec3(x * (w + dw + 0.5) * 0.25, 0.4, front - 0.02), vec3((w - dw - 0.5) * 0.5, 0.8, f + 0.14), 0.02, BRICK); k.b(vec3(x * w * 0.5, 0.4, 0.), vec3(f + 0.14, 0.8, d), 0.02, BRICK) }
    k.b(vec3(0., 0.4, d * 0.5), vec3(w, 0.8, f + 0.14), 0.02, BRICK);
}
/// Cover strips over the joints of the wall boards: they catch the sun and give the tall faces a grain that can be seen from the yard below.
fn mill_battens(k: &mut K) {
    if k.lod > 1 { return }
    let (x, z, top) = (MILL_W * 0.5 + 0.19, MILL_D * 0.5 + 0.19, MILL_H - 0.4); let strip = OX.k(1.16);
    let mut up = |c: Vec2, y0: f32, y1: f32, along_x: bool| { let (a, b) = if along_x { (0.13, 0.08) } else { (0.08, 0.13) }; k.b(vec3(c.x, (y0 + y1) * 0.5, c.y), vec3(a, y1 - y0, b), 0., strip) };
    for q in [2.1f32, 2.85, 3.6, 5.2, 5.95] { for e in [-1.0f32, 1.0] { up(vec2(e * q, -z), if q < 3.6 { 3.8 } else { 0.8 }, top, true) } }
    for q in [-1.4f32, -0.7, 0., 0.7, 1.4] { up(vec2(q, -z), 13.8, top, true) }
    for e in [-4.4f32, 4.4] { for (a, b) in [(3.4, 9.8), (11.9, 15.6), (17.7, top)] { up(vec2(e, -z), a, b, true) } }
    for q in [-5.4f32, -4.7, -2.1, -1.4, -0.7, 0., 0.7, 1.4, 2.1, 4.7, 5.4] { up(vec2(q, z), 0.8, top, true) }
    for e in [-1.0f32, 1.0] { for q in [-4.7f32, -4.1, -3.5, -1.7, -1.1, -0.4, 0.4, 1.1, 1.7, 3.5, 4.1, 4.7] { up(vec2(e * x, q), 0.8, top, false) } }
}
fn mill_roof(k: &mut K) {
    let (w, d, h) = (MILL_W, MILL_D, MILL_H);
    k.ex(&[vec2(-w * 0.5 - 0.8, h), vec2(w * 0.5 + 0.8, h), vec2(w * 0.24, h + 4.6), vec2(-w * 0.24, h + 4.6)], d + 1.6, 0.05, Mat4::IDENTITY, s(Mat::MetalPainted, 0x5D6A78));
    k.sb(vec3(0., h + 1.2, 0.), vec3(w * 0.85, 2.4, d + 1.0)); k.sb(vec3(0., h + 3.4, 0.), vec3(w * 0.55, 2.2, d + 1.0));
    if k.lod < 2 { for x in [-1.0f32, 1.0] { for i in 0..8 { let z = (i as f32 / 7. - 0.5) * (d + 1.4); k.beam(vec3(x * (w * 0.5 + 0.78), h + 0.04, z), vec3(x * w * 0.24, h + 4.64, z), 0.12, 0.12, 0., s(Mat::MetalPainted, 0x8493A2)) } } }
    k.b(vec3(0., h + 4.62, 0.), vec3(w * 0.48 + 0.3, 0.16, d + 1.8), 0.03, BONE);
    // staff with a long pennant: the highest thing of the grain country
    k.rod(vec3(0., h + 4.5, 0.), vec3(0., h + 9.0, 0.), 0.09, 8, BONE); k.ball(vec3(0., h + 9.1, 0.), 0.2, 10, YOLK);
    for (x0, x1, y, p) in [(0.05f32, 1.3f32, 0.95f32, CLOTH_CORAL), (1.3, 2.4, 0.62, CLOTH_CREAM), (2.4, 3.3, 0.32, CLOTH_CORAL)] { k.b(vec3((x0 + x1) * 0.5, h + 8.3, 0.), vec3(x1 - x0, y, 0.04), 0., p) }
}
fn mill_gallery(k: &mut K) {
    let (w, d) = (MILL_W, MILL_D); let (y, rail) = (GALLERY - 0.1, -d * 0.5 - 2.15);
    solid(k, vec3(1.2, y, 0.), vec3(w - 2.8, 0.2, d - 0.4), TIMBER_G); solid(k, vec3(-w * 0.5 + 1.3, y, d * 0.5 - 1.3), vec3(2.4, 0.2, 2.2), TIMBER_G);
    solid(k, vec3(0., y, -d * 0.5 - 1.1), vec3(w + 4.4, 0.2, 2.2), TIMBER_G); for x in [-1.0f32, 1.0] { solid(k, vec3(x * (w * 0.5 + 1.1), y, 0.), vec3(2.2, 0.2, d), TIMBER_G) }
    k.sb(vec3(0., 7.4, rail), vec3(w + 4.4, 1.0, 0.1)); k.b(vec3(0., 7.85, rail), vec3(w + 4.4, 0.1, 0.1), 0., BONE);
    for i in 0..10 { let x = (i as f32 / 9. - 0.5) * (w + 4.2); k.b(vec3(x, 7.35, rail), vec3(0.1, 1.0, 0.1), 0., BONE); k.beam(vec3(x * 0.75, 4.9, -d * 0.5), vec3(x, 6.7, rail + 0.15), 0.18, 0.18, 0., TIMBER_D) }
}
/// Teal door leaf folded back against the front, with bone bracing, two strap hinges and a ring handle. `x` = side.
fn mill_door_leaf(k: &mut K, x: f32) {
    let (w, h) = (MILL_DOOR.x * 0.5, MILL_DOOR.y - 0.12); let hinge = vec3(x * (MILL_DOOR.x * 0.5 + 0.24), 0.1, -MILL_D * 0.5 - 0.32);
    k.at(Mat4::from_translation(hinge) * ry(x * 0.2), |k| {
        let c = vec3(x * w * 0.5, h * 0.5, 0.); k.b(c, vec3(w, h, 0.09), 0.01, DOOR_TEAL); k.sb(c, vec3(w, h, 0.12));
        for y in [0.16f32, h * 0.5, h - 0.16] { k.b(vec3(c.x, y, -0.07), vec3(w, 0.2, 0.05), 0.01, BONE) } for e in [0.09f32, w - 0.09] { k.b(vec3(x * e, h * 0.5, -0.07), vec3(0.17, h, 0.05), 0.01, BONE) }
        for (a, b) in [(0.24f32, h * 0.5 - 0.1), (h * 0.5 + 0.1, h - 0.24)] { k.beam(vec3(x * 0.16, a, -0.07), vec3(x * (w - 0.16), b, -0.07), 0.05, 0.16, 0., BONE) }
        for y in [0.62f32, h - 0.62] { k.b(vec3(x * 0.5, y, -0.115), vec3(1.0, 0.13, 0.04), 0.01, IRONY); for i in 0..3 { k.bolt(vec3(x * (0.2 + i as f32 * 0.3), y, -0.14), -Vec3::Z, 0.03, BONE) } k.c(vec3(0., y - 0.16, -0.05), 0.07, 0.07, 0.32, 8, 0.01, IRONY) }
        k.at(Mat4::from_translation(vec3(x * (w - 0.3), 1.35, -0.13)) * Mat4::from_rotation_x(FRAC_PI_2), |k| k.ring(Vec3::ZERO, 0.12, 0.022, 12, IRONY));
    });
}
fn mill_door_frame(k: &mut K) {
    let (dw, dh, z) = (MILL_DOOR.x, MILL_DOOR.y, -MILL_D * 0.5 - 0.06); for x in [-1.0f32, 1.0] { k.b(vec3(x * (dw * 0.5 + 0.11), dh * 0.5, z), vec3(0.26, dh, 0.56), 0.02, BONE) } k.b(vec3(0., dh + 0.17, z), vec3(dw + 0.9, 0.36, 0.62), 0.03, BONE);
    // a broad stone step and the raised sill
    for (y, depth, w) in [(0.21f32, 1.7f32, 4.6f32), (0.3, 0.8, 3.9)] { let c = vec3(0., y - 0.1, -MILL_D * 0.5 - depth * 0.5); k.b(c, vec3(w, 0.2, depth), 0.04, STONE); k.sb(c, vec3(w, 0.2, depth)) }
    solid(k, vec3(0., 0.2, -MILL_D * 0.5 + 0.1), vec3(MILL_DOOR.x, 0.2, 0.36), STONE);
    // gallery door and its frame
    for x in [-1.0f32, 1.0] { k.b(vec3(x * 0.98, 8.15, z), vec3(0.2, 2.5, 0.5), 0.02, BONE) } k.b(vec3(0., 9.5, z), vec3(2.3, 0.24, 0.54), 0.02, BONE);
    // lamp over the door
    k.beam(vec3(0., dh + 0.75, -MILL_D * 0.5 - 0.1), vec3(0., dh + 0.95, -MILL_D * 0.5 - 0.7), 0.06, 0.06, 0., IRONY); k.c(vec3(0., dh + 0.62, -MILL_D * 0.5 - 0.7), 0.24, 0.05, 0.24, 12, 0.01, IRONY); k.ball(vec3(0., dh + 0.6, -MILL_D * 0.5 - 0.7), 0.1, 8, s(Mat::Emissive, 0xFFD48A));
}
/// One window, `c` on the wall's face, looking along -Z after `turn`.
fn mill_window(k: &mut K, c: Vec3, turn: f32, size: Vec2) {
    k.at(Mat4::from_translation(c) * ry(turn), |k| {
        k.b(vec3(0., 0., -0.02), vec3(size.x, size.y, 0.05), 0., s(Mat::Glass, 0x8FC6D6)); for x in [-1.0f32, 1.0] { k.b(vec3(x * size.x * 0.5, 0., -0.05), vec3(0.18, size.y + 0.2, 0.16), 0.01, BONE) }
        k.b(vec3(0., size.y * 0.5 + 0.06, -0.06), vec3(size.x + 0.5, 0.22, 0.2), 0.02, BONE); k.b(vec3(0., -size.y * 0.5 - 0.05, -0.1), vec3(size.x + 0.44, 0.14, 0.3), 0.02, BONE);
        if k.lod < 2 { k.b(vec3(0., 0., -0.05), vec3(0.07, size.y, 0.06), 0., BONE); k.b(vec3(0., 0.1, -0.05), vec3(size.x, 0.07, 0.06), 0., BONE) }
    });
}
fn mill_windows(k: &mut K) {
    let (x, z) = (MILL_W * 0.5 + 0.18, MILL_D * 0.5 + 0.18); let big = vec2(1.2, 1.7);
    for side in [-1.0f32, 1.0] {
        for y in [2.3f32, 10.8, 16.6] { mill_window(k, vec3(side * 4.4, y, -z), 0., big); mill_window(k, vec3(side * 3.6, y, z), PI, big); for e in [-2.6f32, 2.6] { mill_window(k, vec3(side * x, y, e), -side * FRAC_PI_2, big) } }
    }
}
/// The house sign: an ear of wheat, `h` metres high, on the wall at `c`, facing -Z. A bare stem below, plump grains close to it, three awns on top.
fn wheat_ear(k: &mut K, c: Vec3, h: f32) {
    k.at(Mat4::from_translation(c) * Mat4::from_scale(Vec3::splat(h / 3.2)), |k| {
        k.beam(vec3(-0.16, -1.5, 0.), vec3(0., -0.2, 0.), 0.1, 0.09, 0., YOLK); k.b(vec3(0., 0.5, 0.), vec3(0.1, 1.5, 0.08), 0., YOLK); k.b(vec3(0., 1.36, 0.), vec3(0.25, 0.52, 0.12), 0.06, YOLK);
        for i in 0..4 { let y = -0.02 + i as f32 * 0.35; for x in [-1.0f32, 1.0] { k.br(vec3(x * 0.2, y, 0.), vec3(0.26, 0.5, 0.12), 0.06, Quat::from_rotation_z(-x * 0.36), YOLK.k(if i % 2 == 0 { 1.0 } else { 0.9 })) } }
        for a in [-0.3f32, 0., 0.3] { k.beam(vec3(a * 0.3, 1.5, 0.), vec3(a, 2.15, 0.), 0.035, 0.035, 0., YOLK) }
    });
}
/// Inside: stair, main shaft with spur wheel, a pair of stones in their wooden case, hopper and meal chute.
fn mill_machinery(k: &mut K) {
    let (w, d) = (MILL_W, MILL_D); let (a, b) = (vec3(-w * 0.5 + 1.3, 0., -d * 0.5 + 0.9), vec3(-w * 0.5 + 1.3, GALLERY, d * 0.5 - 2.3));
    for i in 0..23 { k.b(a.lerp(b, (i as f32 + 0.5) / 23.), vec3(2.0, 0.09, 0.36), 0., TIMBER) } k.sramp(a, b, 2.0, 0.2);
    for x in [-0.92f32, 0.92] { k.beam(a + vec3(x, -0.06, -0.1), b + vec3(x, -0.24, 0.), 0.12, 0.34, 0., TIMBER_D) }
    if k.lod > 1 { return }
    let shaft = vec3(2.0, 0., 1.6); k.rod(shaft, shaft + Vec3::Y * MILL_H, 0.26, 10, TIMBER_D); k.sb(shaft + Vec3::Y * 3.4, vec3(0.5, 6.8, 0.5));
    k.at(Mat4::from_translation(shaft + Vec3::Y * 4.6), |k| { k.ring(Vec3::ZERO, 1.7, 0.14, 28, TIMBER_D); for i in 0..6 { let q = i as f32 / 6. * TAU; k.beam(Vec3::ZERO, vec3(q.cos() * 1.65, 0., q.sin() * 1.65), 0.16, 0.12, 0., TIMBER) } });
    let stones = shaft + vec3(1.8, 0., 0.); k.c(stones, 1.05, 1.05, 0.85, 20, 0.04, TIMBER); k.c(stones + Vec3::Y * 0.85, 0.85, 0.85, 0.28, 20, 0.03, STONE); k.sc(stones, 1.05, 1.15);
    k.c(stones + Vec3::Y * 1.5, 0.12, 0.6, 0.75, 4, 0.02, TIMBER_D); k.rod(stones + Vec3::Y * 1.4, stones + Vec3::Y * 4.6, 0.09, 8, IRONY);
    mill_work(k, stones);
    // bone posts and rails make a room of the plain boards; one lamp over the stones, one on the upper floor
    for z in [-2.7f32, 2.7] { for x in [-1.0f32, 1.0] { k.b(vec3(x * (w * 0.5 - 0.24), MILL_H * 0.5, z), vec3(0.14, MILL_H, 0.3), 0., TIMBER) } }
    for y in [6.6f32, 13.4] { k.b(vec3(0., y, d * 0.5 - 0.24), vec3(w - 0.5, 0.3, 0.14), 0., TIMBER) }
    for (y, x, z) in [(5.6f32, 0.2f32, -1.2f32), (11.6, 0.2, -1.2)] { k.rod(vec3(x, y, z), vec3(x, y + 1.3, z), 0.02, 5, IRONY); k.c(vec3(x, y - 0.12, z), 0.34, 0.06, 0.24, 12, 0.01, DOOR_TEAL); k.ball(vec3(x, y - 0.14, z), 0.13, 8, s(Mat::Emissive, 0xFFD48A)) }
}
/// What the stones are for: grain comes down from a bin on the upper floor, meal runs out by a spout into a trough, and flour lies wherever it can. `stones` = foot of their case.
fn mill_work(k: &mut K, stones: Vec3) {
    let flour = s(Mat::Flat, 0xF3ECDD); let floor = 0.172;
    // spout, trough with its heap, and the drift round it
    k.beam(stones + vec3(-0.5, 0.95, -0.95), stones + vec3(-0.6, 0.62, -1.55), 0.34, 0.12, 0., TIMBER_D); let bin = stones + vec3(-0.6, 0., -1.95); for x in [-0.62f32, 0.62] { k.b(bin + vec3(x, 0.46, 0.), vec3(0.06, 0.58, 0.9), 0., TIMBER) } for z in [-0.45f32, 0.45] { k.b(bin + vec3(0., 0.46, z), vec3(1.3, 0.58, 0.06), 0., TIMBER) }
    k.at(Mat4::from_translation(bin + vec3(0., 0.5, 0.05)) * Mat4::from_scale(vec3(1.35, 0.75, 0.95)), |k| k.lathe(Vec3::ZERO, &[(0.43, 0.), (0.3, 0.16), (0.12, 0.34), (0., 0.38)], 10, flour)); k.sb(bin + vec3(0., 0.45, 0.), vec3(1.36, 0.6, 0.96));
    for (c, r, n) in [(vec2(bin.x - 0.3, bin.z - 0.5), 1.5f32, 14), (vec2(-0.6, -2.6), 0.75, 10), (vec2(-2.3, 3.6), 1.0, 11)] { let q: Vec<Vec2> = (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; let e = r * (0.72 + 0.4 * hash2(i, n, 63)); vec2(c.x + a.cos() * e, -(c.y + a.sin() * e * 0.75)) }).collect(); k.ex(&q, 0.012, 0., t(0., floor + 0.006, 0.) * rx(-FRAC_PI_2), flour) }
    // grain bin on the floor above, open on top, its chute into the hopper of the stones
    let top = stones + vec3(0., GALLERY, 0.); for x in [-0.8f32, 0.8] { k.b(top + vec3(x, 0.55, 0.), vec3(0.07, 1.1, 1.6), 0., TIMBER) } for z in [-0.8f32, 0.8] { k.b(top + vec3(0., 0.55, z), vec3(1.6, 1.1, 0.07), 0., TIMBER) } k.b(top + vec3(0., 0.76, 0.), vec3(1.54, 0.12, 1.54), 0., HAY); k.lathe(top + vec3(0., 0.81, 0.), &[(0.74, 0.), (0.45, 0.13), (0.16, 0.24), (0., 0.26)], 12, HAY); k.sb(top + vec3(0., 0.55, 0.), vec3(1.7, 1.1, 1.7));
    k.b(stones + vec3(0., 4.45, 0.), vec3(0.42, 4.5, 0.42), 0., TIMBER_D);
    // sack hoist: a rope from the cap, one sack on its way up
    k.rod(vec3(-0.6, 9.9, -2.6), vec3(-0.6, 17.4, -2.6), 0.025, 5, s(Mat::Fabric, 0xC9A877)); k.lathe(vec3(-0.6, 9.0, -2.6), &[(0.13, 0.), (0.23, 0.1), (0.24, 0.42), (0.17, 0.68), (0.05, 0.84), (0.1, 0.95), (0., 0.93)], 10, s(Mat::Fabric, 0xD9BE8C)); k.beam(vec3(-3.4, 17.5, -2.6), vec3(2.0, 17.5, -2.6), 0.2, 0.22, 0., TIMBER_D);
}
/// Hub at the origin, sails in the XY plane; every second sail wears its cloth, three stripes wide and bellied by the wind.
fn mill_sails(k: &mut K) {
    k.rod(vec3(0., 0., 3.0), vec3(0., 0., -0.35), 0.42, 10, IRONY); k.ball(vec3(0., 0., -0.4), 0.5, 12, YOLK);
    for q in 0..4 { k.at(rz(q as f32 * FRAC_PI_2), |k| {
        k.b(vec3(0., 7.0, 0.), vec3(0.38, 14.0, 0.28), 0., BONE); for x in [1.4, 2.8] { k.b(vec3(x, 8.3, 0.), vec3(0.15, 11.0, 0.1), 0., BONE) } for j in 0..10 { k.b(vec3(1.4, 2.9 + j as f32 * 1.2, 0.), vec3(2.8, 0.13, 0.09), 0., BONE) }
        if q % 2 == 0 { for j in 0..3 { let p = if j == 1 { CLOTH_CREAM } else { CLOTH_CORAL }; let y = 4.7 + j as f32 * 3.6; for (x, tilt) in [(0.8f32, 0.14f32), (2.12, -0.14)] { k.br(vec3(x, y, -0.22), vec3(1.36, 3.6, 0.035), 0., Quat::from_rotation_y(tilt), p) } } }
    }) }
}

/// The joke of the place, told at the road: where the driverless harvester went.
fn gear_sign(k: &mut K) {
    for x in [-1.15f32, 1.15] { k.b(vec3(x, 1.1, 0.08), vec3(0.14, 2.2, 0.14), 0.02, TIMBER_D); k.b(vec3(x, 2.24, 0.08), vec3(0.2, 0.07, 0.2), 0.02, INK) } k.sb(vec3(0., 1.1, 0.05), vec3(2.5, 2.2, 0.2));
    k.board(vec3(0., 1.5, -0.03), 2.6, 1.15, 0.06, CREAM, Some(INK)); let z = -0.07;
    k.text(vec3(0., 1.74, z), "PATIENCE", 0.3, 0.02, INK); k.text(vec3(0., 1.4, z), "LEFT IN GEAR", 0.2, 0.02, CORAL); k.text(vec3(0., 1.1, z), "CATCH HER IF YOU CAN", 0.12, 0.02, INK);
}

/// Metres the launder falls per metre along +X: 0.37 m in a bay, so that fifteen bays make one line.
const FALL: f32 = 0.37 / 8.0;
/// One 8 m bay of the launder along X: a pale staved half-pipe, brimful, hooped in oxblood, dripping at its notches. Origin: middle of the bay, 0.25 m under the rim.
fn launder_bay(k: &mut K) {
    let r = 0.85f32; let water = s(Mat::Glass, 0x57C4CE); let drop = s(Mat::Flat, 0xBCE8EC);
    let shell = |a: f32, b: f32, n: usize, r: f32, sign: f32| grid(&lin(a, b, n), &[-4., 4.], 60., |u, v| vec3(v * sign, 0.25 - u.sin() * r, u.cos() * r));
    k.at(Mat4::from_cols(vec4(1., -FALL, 0., 0.), Vec4::Y, Vec4::Z, Vec4::W), |k| {
        let staves = [9usize, 5, 1][k.lod.min(2) as usize]; let n = [2, 2, 4][k.lod.min(2) as usize];
        for i in 0..staves { let a = |i: usize| i as f32 / staves as f32 * PI; k.put(shell(a(i), a(i + 1), n, r, -1.), BONE.k(if i % 2 == 0 { 1.0 } else { 0.86 })) }
        k.put(shell(0., PI, staves * 2, r - 0.04, 1.), ZINC.k(0.9)); k.b(vec3(0., 0.11, 0.), vec3(8.0, 0.04, 1.58), 0., water);
        let arc = |i: usize| { let a = i as f32 / 6. * PI; vec3(0., 0.25 - a.sin() * (r + 0.03), a.cos() * (r + 0.03)) };
        for x in if k.lod < 2 { &[-3.9f32, -1.3, 1.3, 3.9][..] } else { &[-3.9f32, 3.9][..] } { for i in 1..7 { k.beam(vec3(*x, 0., 0.) + arc(i - 1), vec3(*x, 0., 0.) + arc(i), 0.16, 0.05, 0., OX) } }
        for z in [-1., 1.] { k.b(vec3(0., 0.28, z * (r + 0.03)), vec3(8.0, 0.11, 0.18), 0.02, OX) }
        if k.hi() { for x in [-2.6, 0., 2.6] { k.rod(vec3(x, 0.30, -r), vec3(x, 0.30, r), 0.02, 6, IRONY) } }
        // a notch on each side lets go what is too much: a thread of water that breaks into drops
        if k.lod < 2 { for (x, z) in [(2.0f32, 1.0f32), (-2.7, -1.0)] { let e = z * (r + 0.26); k.b(vec3(x, 0.17, z * (r + 0.12)), vec3(0.34, 0.05, 0.4), 0.01, OX_D); k.b(vec3(x, 0.205, z * (r + 0.12)), vec3(0.24, 0.03, 0.42), 0., water);
            let mut y = 0.2f32; for (long, wide) in [(1.15f32, 0.15f32), (0.55, 0.10), (0.3, 0.07), (0.16, 0.06), (0.1, 0.05)] { k.beam(vec3(x, y, e), vec3(x, y - long, e), wide, 0.03, 0., drop); y -= long + 0.14 } } }
    });
    // underfoot and at the sides in 2 m lengths, so that the solid part follows the fall
    for x in [-3.0f32, -1., 1., 3.] { let y = -x * FALL; k.sb(vec3(x, y - 0.32, 0.), vec3(2.0, 0.4, 1.3)); for z in [-1., 1.] { k.sb(vec3(x, y, z * r), vec3(2.0, 0.66, 0.12)) } }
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

/// Straw rick on staddle stones, cut at one end with the hay knife, a cloth over the ridge held by ropes with stones on them. 4.4 m along X, 3 m high; the cloth takes the tint.
/// It is the cover of the open fields: solid down to the ground, on both sides.
fn rick(k: &mut K) {
    let hi = k.lod < 2; let cloth = s(Mat::Fabric, 0xF4F1EA).tint();
    for x in [-1.75f32, 0., 1.75] { for z in [-0.95f32, 0.95] { k.c(vec3(x, -0.2, z), 0.19, 0.13, 0.58, 8, 0.02, STONE); if hi { k.lathe(vec3(x, 0.36, z), &[(0.1, 0.), (0.29, 0.03), (0.27, 0.1), (0.1, 0.17), (0., 0.17)], 10, STONE) } } }
    k.b(vec3(0., 0.56, 0.), vec3(4.3, 0.12, 2.3), 0.01, TIMBER_D); k.b(vec3(0., 0.28, 0.), vec3(3.9, 0.5, 1.7), 0., HAY.k(0.5));
    let loaf: [(f32, f32); 9] = [(-1.12, 0.62), (1.12, 0.62), (1.34, 1.2), (1.38, 1.75), (1.12, 2.25), (0., 2.98), (-1.12, 2.25), (-1.38, 1.75), (-1.34, 1.2)]; let full: Vec<Vec2> = loaf.iter().map(|q| vec2(q.0, q.1)).collect();
    k.ex(&full, 3.2, 0.07, t(-0.55, 0., 0.) * ry(FRAC_PI_2), HAY); let low = [vec2(-1.1, 0.62), vec2(1.1, 0.62), vec2(1.28, 1.2), vec2(1.25, 1.52), vec2(-1.25, 1.52), vec2(-1.28, 1.2)]; k.ex(&low, 1.1, 0.05, t(1.58, 0., 0.) * ry(FRAC_PI_2), HAY.k(1.07));
    // layers show where it was cut, and wisps break every straight line
    if hi {
        for i in 0..4 { k.b(vec3(1.06, 1.68 + i as f32 * 0.24, 0.), vec3(0.05, 0.05, 2.3 - i as f32 * 0.42), 0., HAY.k(0.74)) }
        for i in 0..46 { let h = |n: i32| hash2(i, n, 61); let side = if i % 2 == 0 { 1.0f32 } else { -1.0 }; let y = 0.66 + 1.1 * h(1); let z = side * (1.16 + 0.24 * ((y - 0.6) * 1.3).min(1.0)); let x = -2.1 + 4.1 * h(2); if x > 1.0 && y > 1.5 { continue } k.br(vec3(x, y, z), vec3(0.42 + 0.3 * h(3), 0.05, 0.08), 0., Quat::from_rotation_z(0.9 * (h(4) - 0.5)) * Quat::from_rotation_y(side * 0.25), HAY.k(0.78 + 0.34 * h(5))) }
        for i in 0..14 { let h = |n: i32| hash2(i, n, 62); let a = h(1) * TAU; k.br(vec3(a.cos() * (2.2 + 0.4 * h(2)), 0.03, a.sin() * (1.3 + 0.4 * h(2))), vec3(0.5, 0.05, 0.16), 0., Quat::from_rotation_y(h(3) * 3.), HAY.k(0.9)) }
        // fork left in the cut step
        k.rod(vec3(1.7, 1.5, 0.4), vec3(1.95, 2.85, 0.75), 0.022, 6, TIMBER);
    }
    // cloth in two falls over the ridge, a sagging hem, ropes and their stones
    let n = [10, 6, 2][k.lod.min(2) as usize]; let fall = grid(&lin(-2.2, 0.95, n), &lin(-1., 1., if hi { 8 } else { 4 }), 50., |x, v| { let a = v.abs(); let hem = 0.06 * (x * 3.1 + v.signum()).sin(); if a <= 0.72 { let q = a / 0.72; vec3(x, 3.04 - 0.74 * q + 0.02 * (x * 4.).sin(), v.signum() * 1.2 * q) } else { let q = (a - 0.72) / 0.28; vec3(x, 2.3 - (0.5 + hem) * q, v.signum() * (1.2 + 0.27 * q)) } });
    k.put(two_sided(fall), cloth); if k.lod > 1 { k.sb(vec3(-0.55, 1.48, 0.), vec3(3.3, 2.96, 2.6)); k.sb(vec3(1.6, 0.77, 0.), vec3(1.1, 1.54, 2.5)); return }
    for x in [-1.75f32, -0.6, 0.55] { for z in [-1.0f32, 1.0] { k.tube(&[vec3(x, 3.07, 0.), vec3(x, 2.33, z * 1.23), vec3(x, 1.76, z * 1.51), vec3(x, 1.2, z * 1.5)], &[0.022, 0.022, 0.022, 0.022], 5, s(Mat::Fabric, 0xC9A877)); k.at(t(x, 1.08, z * 1.5) * Mat4::from_scale(vec3(1.2, 0.85, 0.9)), |k| k.ball(Vec3::ZERO, 0.14, 7, STONE.k(0.86))) } }
    k.sb(vec3(-0.55, 1.48, 0.), vec3(3.3, 2.96, 2.6)); k.sb(vec3(1.6, 0.77, 0.), vec3(1.1, 1.54, 2.5));
}

/// Course marker of the barrow race: a banded pole with two long pennants. The upper one takes the tint.
fn race_flag(k: &mut K) {
    k.c(Vec3::ZERO, 0.045, 0.035, 3.3, 8, 0.01, BONE); k.bands(vec3(0., 0.7, 0.), vec3(0., 1.5, 0.), 0.052, 8); k.ball(vec3(0., 3.34, 0.), 0.07, 8, AMBER); let n = [8, 4, 2][k.lod.min(2) as usize];
    for (y, l, h, c) in [(3.05f32, 1.7f32, 0.62f32, s(Mat::Fabric, 0xF4F1EA).tint()), (2.35, 1.15, 0.42, s(Mat::Fabric, 0xF4EBD3))] { let m = grid(&lin(0., 1., n), &[0., 1.], 60., |u, v| vec3(0.04 + u * l, y - 0.12 * u * u + (0.5 - v) * h * (1. - 0.86 * u), 0.14 * u * (u * 7. + y).sin())); k.put(two_sided(m), c) }
    k.sb(vec3(0., 1.6, 0.), vec3(0.12, 3.2, 0.12));
}

/// Signal mast beside a mouth of the maze, 16.5 m: a ship's spar in a ring of field stones, a topmast strapped to it, a streamer under the signal. What hangs at the top is a day signal
/// of the salvage boats, a body that looks the same from every side: from the farthest clearings only what is above 14 m shows over the stalks.
fn signal_mast(k: &mut K, cloth: u32) {
    k.c(vec3(0., -0.4, 0.), 0.58, 0.44, 0.62, 10, 0.04, STONE); k.c(vec3(0., -0.5, 0.), 0.17, 0.13, 9.3, 12, 0.02, TIMBER_D); k.around(3, |k, _| k.rod(vec3(0., 2.2, 0.), vec3(0., -0.2, 0.95), 0.06, 7, TIMBER));
    k.c(vec3(0., 7.4, -0.24), 0.10, 0.07, 9.1, 10, 0.02, BONE); for y in [7.75f32, 8.55] { k.b(vec3(0., y, -0.11), vec3(0.36, 0.10, 0.54), 0.015, IRONY) }
    let n = [8, 4, 2][k.lod.min(2) as usize]; let m = grid(&lin(0., 1., n), &[0., 1.], 60., |u, v| vec3(0.06 + u * 2.6, 13.5 - 0.25 * u * u + (0.5 - v) * 0.8 * (1. - 0.8 * u), -0.24 + 0.2 * u * (u * 7.).sin())); k.put(two_sided(m), s(Mat::Fabric, cloth));
    k.sc(Vec3::ZERO, 0.3, 16.0);
}
/// The north mouth: a coral ball with a cream belt.
fn mast_ball(k: &mut K) { signal_mast(k, 0xEE6345); k.ball(vec3(0., 15.2, -0.24), 0.95, 28, CORAL); k.c(vec3(0., 15.06, -0.24), 0.97, 0.97, 0.28, 28, 0., CREAM) }
/// The south mouth: two teal cones, point to point, with cream rims.
fn mast_cones(k: &mut K) { signal_mast(k, 0x2B9A98); for e in [-1.0f32, 1.0] { k.cone(vec3(0., 15.2, -0.24), vec3(0., 15.2 + e * 1.1, -0.24), 0.09, 0.95, 24, TEAL); k.c(vec3(0., 15.15 + e * 1.1, -0.24), 0.98, 0.98, 0.10, 24, 0., CREAM) } }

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
/// A straw hat somebody hung on a stick, head-high above the maize lane.
fn stray_hat(k: &mut K) { k.rod(vec3(0., -0.1, 0.), vec3(0.06, 2.1, 0.02), 0.018, 5, TIMBER); k.at(t(0.06, 2.06, 0.02) * rx(0.2) * rz(-0.25), |k| { k.lathe(Vec3::ZERO, &[(0.3, 0.), (0.14, 0.03), (0.13, 0.14), (0.06, 0.17), (0., 0.17)], 14, HAY); k.lathe(Vec3::ZERO, &[(0.146, 0.03), (0.142, 0.08)], 14, s(Mat::Fabric, 0xEE6345)) }) }
/// One bird, 0.55 m high, beak to -Z: full breast, folded wings, a tail that shows the kind (`comb` = hen with a fan, else duck with a point).
#[allow(clippy::too_many_arguments)]
fn fowl(k: &mut K, at: Vec3, yaw: f32, size: f32, coat: S, cap: S, comb: bool, peck: bool) { k.at(Mat4::from_translation(at) * ry(yaw) * Mat4::from_scale(Vec3::splat(size)), |k| {
    let (red, dip) = (s(Mat::Flat, 0xD8402F), if peck { 0.05 } else { 0. }); let head = if peck { vec3(0., 0.14, -0.38) } else { vec3(0., 0.52, -0.2) };
    k.at(Mat4::from_scale(vec3(0.92, 1., 1.)), |k| k.tube(&[vec3(0., 0.31 - dip, -0.21), vec3(0., 0.28 - dip, -0.12), vec3(0., 0.27, 0.02), vec3(0., 0.32, 0.15), vec3(0., 0.4, 0.27)], &[0.05, 0.135, 0.165, 0.12, 0.035], 12, coat));
    let bend = if peck { vec3(0., 0.27, -0.29) } else { vec3(0., 0.42, -0.2) }; k.tube(&[vec3(0., 0.31 - dip, -0.12), bend, head], &[0.115, 0.075, 0.05], 10, cap); k.ball(head, 0.062, 10, cap); if k.lod == 2 { return }
    k.cone(head + vec3(0., -0.005, -0.04), head + vec3(0., -0.025, if comb { -0.12 } else { -0.15 }), if comb { 0.028 } else { 0.036 }, if comb { 0.006 } else { 0.026 }, 6, YOLK); for x in [-1.0f32, 1.0] { k.ball(head + vec3(x * 0.05, 0.018, -0.026), 0.011, 6, s(Mat::Flat, 0x1E1A20)) }
    for x in [-1.0f32, 1.0] { k.at(t(x * 0.132, 0.31, 0.05) * rx(-0.28) * Mat4::from_scale(vec3(0.3, 0.72, 1.35)), |k| k.ball(Vec3::ZERO, 0.125, 10, coat.k(0.82))); k.beam(vec3(x * 0.13, 0.33, 0.16), vec3(x * 0.07, 0.38, 0.29), 0.02, 0.05, 0., coat.k(0.68)) }
    if comb {
        for i in 0..5 { let a = (i as f32 - 2.) * 0.2; k.beam(vec3(a * 0.12, 0.36, 0.2), vec3(a * 0.28, 0.6 - a.abs() * 0.2, 0.36 + a.abs() * 0.06), 0.02, 0.075, 0., coat.k(if i % 2 == 0 { 0.72 } else { 0.9 })) }
        for (z, h) in [(-0.045f32, 0.045f32), (-0.01, 0.062), (0.026, 0.045)] { k.b(head + vec3(0., 0.055 + h * 0.5, z), vec3(0.016, h, 0.03), 0., red) } for x in [-0.018f32, 0.018] { k.ball(head + vec3(x, -0.062, -0.05), 0.02, 6, red) }
    } else { k.cone(vec3(0., 0.38, 0.2), vec3(0., 0.47, 0.36), 0.05, 0.012, 7, coat.k(0.8)) }
    for x in [-0.055f32, 0.055] { k.rod(vec3(x, 0.01, 0.0), vec3(x, 0.18, 0.03), 0.011, 5, YOLK); for a in [-0.45f32, 0., 0.45] { k.beam(vec3(x, 0.012, 0.), vec3(x + a.sin() * 0.075, 0.008, -a.cos() * 0.075), 0.014, 0.012, 0., YOLK) } } }) }
/// Rain water that stands where the carts turn: wet mud with its own brown pools (no glass: that mirrors the sky and reads as a blue pond). The edge is torn into
/// tongues and bays and lies flat in the ground; a skirt of soil around it read as a leather hem.
fn puddle(k: &mut K) {
    let n = [72, 40, 18][k.lod.min(2) as usize];
    let edge = |i: usize| { let a = i as f32 / n as f32 * TAU; let torn = 0.10 * (a * 5.0).cos() + 0.07 * (a * 9.0 + 1.1).sin() + if n > 18 { 0.05 * (a * 17.0 + 0.4).sin() + 0.03 * (a * 31.0).cos() } else { 0.0 }; vec2(a.cos() * 2.05, a.sin() * 1.2) * (1.0 + 0.2 * (a * 2.0 + 0.7).sin() + torn) };
    let rim: Vec<Vec2> = (0..n).map(edge).collect();
    k.ex(&rim, 0.012, 0., t(0., 0.01, 0.) * rx(-FRAC_PI_2), s(Mat::WetMud, 0xFFFFFF));
    // splashes that the wheels threw out
    if k.lod < 2 { for (x, z, r) in [(2.55f32, 0.35f32, 0.16f32), (2.3, -0.75, 0.10), (-2.45, 0.55, 0.13), (-1.7, -1.35, 0.17), (0.6, 1.55, 0.12)] { let q: Vec<Vec2> = (0..12).map(|i| { let a = i as f32 / 12.0 * TAU; vec2(a.cos() * 1.3, a.sin()) * r * (1.0 + 0.22 * (a * 3.0 + x).sin()) }).collect(); k.ex(&q, 0.010, 0., t(x, 0.008, z) * rx(-FRAC_PI_2), s(Mat::WetMud, 0xFFFFFF)); } }
}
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

// ---------------------------------------------------------------- the beekeeper's hill: the island at 1 : 6, every house a hive, every storey a box of combs
const LIME: S = s(Mat::WoodPainted, 0xF4F1EA).tint();
const CLAY: S = s(Mat::MetalPainted, 0xC2694A);
const SLATE: S = s(Mat::MetalPainted, 0x5D6A78);
const HONEY: S = s(Mat::Emissive, 0xF0A63A).glow(60);
const BRASS: S = s(Mat::MetalBare, 0xE0B050);

/// One hive box as a storey: walls with a shadow gap under them, corner battens, a hand-hold on each flank and `n` shuttered windows in front.
fn storey(k: &mut K, y: f32, w: f32, d: f32, h: f32, n: i32) {
    k.b(vec3(0., y + h * 0.5 + 0.008, 0.), vec3(w, h - 0.016, d), 0.012, LIME); if k.lod == 2 { return }
    for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.b(vec3(x * w * 0.5, y + h * 0.5, z * d * 0.5), vec3(0.055, h - 0.02, 0.055), 0.006, TIMBER_G) } k.b(vec3(x * (w * 0.5 + 0.004), y + h * 0.68, 0.), vec3(0.02, 0.035, 0.2), 0., TIMBER_D) }
    for i in 0..n { let x = (i as f32 - (n - 1) as f32 * 0.5) * (w / n as f32) * 0.92; let z = -d * 0.5 - 0.004; k.b(vec3(x, y + h * 0.55, z), vec3(0.1, 0.13, 0.014), 0., HONEY); for e in [-1.0f32, 1.0] { k.b(vec3(x + e * 0.078, y + h * 0.55, z - 0.006), vec3(0.05, 0.145, 0.016), 0.003, DOOR_TEAL) } if k.hi() { k.b(vec3(x, y + h * 0.55, z - 0.008), vec3(0.012, 0.13, 0.008), 0., BONE); k.b(vec3(x, y + h * 0.55 - 0.08, z - 0.012), vec3(0.24, 0.018, 0.04), 0., BONE) } }
}
/// Footing down into the slope, the bees' front door and the board they land on.
fn doorstep(k: &mut K, w: f32, d: f32) {
    k.b(vec3(0., -0.1, 0.), vec3(w + 0.14, 0.44, d + 0.14), 0.02, STONE); k.b(vec3(0., 0.185, -d * 0.5 - 0.004), vec3(0.2, 0.09, 0.014), 0., DARK.k(0.6)); k.br(vec3(0., 0.13, -d * 0.5 - 0.12), vec3(0.4, 0.022, 0.2), 0.004, Quat::from_rotation_x(-0.12), TIMBER);
    if k.hi() { let q = s(Mat::Flat, 0x3A2A1C); for (x, y, z, a) in [(-0.09f32, 0.155f32, -0.13f32, 0.4f32), (0.05, 0.158, -0.17, 2.2), (0.12, 0.15, -0.09, 4.0)] { k.at(t(x, y, -d * 0.5 + z) * ry(a), |k| { k.ball(vec3(0., 0.006, 0.), 0.011, 6, YOLK); k.ball(vec3(0., 0.006, 0.014), 0.009, 6, q); k.b(vec3(0., 0.016, 0.004), vec3(0.034, 0.002, 0.012), 0., BONE) }) } }
}
/// Cottage: two boxes under a pitched lid with a smoker for a chimney. 1.0 x 0.9 m, 1.15 m high.
fn hive_cottage(k: &mut K) {
    let (w, d) = (0.92f32, 0.8f32); doorstep(k, w, d); storey(k, 0.12, w, d, 0.32, 0); storey(k, 0.44, w - 0.03, d - 0.03, 0.27, 2);
    k.ex(&[vec2(-d * 0.5, 0.), vec2(d * 0.5, 0.), vec2(0., 0.32)], w - 0.05, 0., t(0., 0.71, 0.) * ry(FRAC_PI_2), LIME);
    for e in [-1.0f32, 1.0] { k.beam(vec3(0., 1.055, e * 0.012), vec3(0., 0.665, e * (d * 0.5 + 0.09)), w + 0.18, 0.035, 0.008, CLAY); if k.lod < 2 { for i in 1..5 { let f = i as f32 / 5.; k.beam(vec3(-w * 0.5 - 0.092, 1.078 - 0.39 * f, e * (0.012 + (d * 0.5 + 0.078) * f)), vec3(w * 0.5 + 0.092, 1.078 - 0.39 * f, e * (0.012 + (d * 0.5 + 0.078) * f)), 0.022, 0.014, 0., CLAY.k(0.84)) } } }
    k.rod(vec3(-w * 0.5 - 0.1, 1.075, 0.), vec3(w * 0.5 + 0.1, 1.075, 0.), 0.028, 8, CLAY.k(0.9)); k.c(vec3(0.24, 0.9, 0.16), 0.05, 0.05, 0.24, 10, 0.006, ZINC); if k.lod < 2 { k.cone(vec3(0.24, 1.14, 0.16), vec3(0.24, 1.21, 0.16), 0.066, 0.012, 10, ZINC) }
    k.sb(vec3(0., 0.3, 0.), vec3(w + 0.04, 0.84, d + 0.04)); k.sb(vec3(0., 0.88, 0.), vec3(w, 0.34, 0.4));
}
/// Town house: four boxes, a flat lid with a parapet, a tank and a line of washing the size of a handkerchief. 1.2 x 1.1 m, 1.72 m high: enough to crouch behind.
fn hive_terrace(k: &mut K) {
    let (w, d) = (1.14f32, 1.02f32); doorstep(k, w, d); let mut y = 0.12; for (i, h) in [0.4f32, 0.36, 0.34, 0.3].into_iter().enumerate() { storey(k, y, w - 0.02 * (i % 2) as f32, d - 0.02 * (i % 2) as f32, h, if i == 0 { 0 } else { 3 }); y += h; if i == 0 { k.b(vec3(0., y, -d * 0.5 - 0.09), vec3(w * 0.9, 0.024, 0.2), 0.005, CLOTH_CORAL) } }
    k.b(vec3(0., y + 0.02, 0.), vec3(w + 0.1, 0.05, d + 0.1), 0.01, SLATE); for e in [-1.0f32, 1.0] { k.b(vec3(e * (w * 0.5 + 0.02), y + 0.09, 0.), vec3(0.05, 0.11, d + 0.09), 0.008, BONE); k.b(vec3(0., y + 0.09, e * (d * 0.5 + 0.02)), vec3(w + 0.09, 0.11, 0.05), 0.008, BONE) }
    k.c(vec3(0.3, y + 0.05, 0.22), 0.13, 0.13, 0.2, 12, 0.008, TIMBER); if k.lod < 2 { k.cone(vec3(0.3, y + 0.25, 0.22), vec3(0.3, y + 0.33, 0.22), 0.15, 0.01, 12, ZINC); for x in [-0.42f32, 0.08] { k.rod(vec3(x, y + 0.04, -0.2), vec3(x, y + 0.27, -0.2), 0.009, 6, TIMBER_D) } k.rod(vec3(-0.42, y + 0.26, -0.2), vec3(0.08, y + 0.26, -0.2), 0.004, 4, BONE); for (x, c) in [(-0.32f32, CLOTH_CORAL), (-0.17, CLOTH_CREAM), (-0.03, DOOR_TEAL)] { k.b(vec3(x, y + 0.2, -0.2), vec3(0.1, 0.11, 0.006), 0., c) } }
    k.sb(vec3(0., 0.76, 0.), vec3(w + 0.06, 1.76, d + 0.06));
}
/// The bell tower of the city: a comb frame of eleven boxes, open on top, its bell at the height of your chest.
fn hive_tower(k: &mut K) {
    let w = 0.72f32; k.b(vec3(0., -0.08, 0.), vec3(1.1, 0.46, 1.1), 0.02, STONE); k.b(vec3(0., 0.185, -0.556), vec3(0.2, 0.08, 0.014), 0., DARK.k(0.6)); let mut y = 0.15; for _ in 0..3 { storey(k, y, w, w, 0.32, 1); y += 0.32; k.b(vec3(0., y, 0.), vec3(w + 0.07, 0.03, w + 0.07), 0.005, CLAY) }
    for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.b(vec3(x * 0.31, y + 0.29, z * 0.31), vec3(0.085, 0.58, 0.085), 0.01, TIMBER_G) } }
    k.b(vec3(0., y + 0.6, 0.), vec3(w + 0.14, 0.06, w + 0.14), 0.012, SLATE); k.rod(vec3(-0.31, y + 0.52, 0.), vec3(0.31, y + 0.52, 0.), 0.022, 8, IRONY);
    k.lathe(vec3(0., y + 0.14, 0.), &[(0.17, 0.), (0.182, 0.012), (0.15, 0.06), (0.115, 0.16), (0.1, 0.26), (0.06, 0.32), (0., 0.335)], 18, BRASS); k.rod(vec3(0., y + 0.46, 0.), vec3(0., y + 0.53, 0.), 0.02, 6, IRONY); k.ball(vec3(0., y + 0.13, 0.), 0.035, 8, IRONY);
    let e = 0.4f32; for q in 0..4 { k.at(t(0., y + 0.63, 0.) * ry(q as f32 * FRAC_PI_2), |k| k.beam(vec3(0., 0.45, 0.), vec3(0., 0.0, -e), 0.02, 0.02, 0., CLAY.k(0.85))) } let base: Vec<Vec3> = (0..=4).map(|i| { let q = i as f32 * -FRAC_PI_2 + FRAC_PI_2 * 0.5; vec3(q.cos() * e * 1.414, 0., q.sin() * e * 1.414) }).collect(); k.at(t(0., y + 0.63, 0.), |k| k.put(grid(&[0., 1., 2., 3., 4.], &[0., 1.], 10., |i, f| base[(i as usize).min(4)] * (1.0 - f) + Vec3::Y * 0.45 * f), CLAY)); k.rod(vec3(0., y + 1.05, 0.), vec3(0., y + 1.34, 0.), 0.012, 6, BRASS); k.ball(vec3(0., y + 1.35, 0.), 0.035, 8, BRASS);
    k.sb(vec3(0., 0.5, 0.), vec3(0.78, 1.3, 0.78)); k.sb(vec3(0., 0.0, 0.), vec3(1.1, 0.3, 1.1)); k.sb(vec3(0., 1.6, 0.), vec3(0.78, 1.0, 0.78));
}
/// The great mill once more, 2.2 x 1.8 m and 3.3 m to the eaves. The door is the bees'. Its sails, 4.7 m across, stand still: to let them turn, make the line that calls
/// `mill_sails` a mesh of its own round the axle (0, 2.93, -1.38), axis Z; the test `placement` must then know it as a thing held by an axle.
fn hive_mill(k: &mut K) {
    let (w, d) = (2.1f32, 1.8f32); k.b(vec3(0., -0.1, 0.), vec3(w + 0.2, 0.5, d + 0.2), 0.02, STONE); let mut y = 0.15;
    for i in 0..5 { let h = 0.63; let q = w - 0.03 * i as f32; let e = d - 0.03 * i as f32; k.b(vec3(0., y + h * 0.5 + 0.008, 0.), vec3(q, h - 0.02, e), 0.014, OX);
        if k.lod < 2 { for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.b(vec3(x * q * 0.5, y + h * 0.5, z * e * 0.5), vec3(0.09, h, 0.09), 0.01, BONE) } k.b(vec3(x * (q * 0.5 + 0.004), y + h * 0.66, 0.), vec3(0.022, 0.05, 0.34), 0., TIMBER_D) } if i > 0 && i != 3 { for x in [-0.55f32, 0.55] { k.b(vec3(x, y + 0.33, -e * 0.5 - 0.005), vec3(0.17, 0.22, 0.016), 0., HONEY); k.b(vec3(x, y + 0.2, -e * 0.5 - 0.02), vec3(0.27, 0.03, 0.06), 0., BONE) } } } y += h }
    k.b(vec3(0., 0.36, -d * 0.5 - 0.006), vec3(0.5, 0.42, 0.016), 0., DOOR_TEAL); k.b(vec3(0., 0.2, -d * 0.5 - 0.014), vec3(0.22, 0.08, 0.014), 0., DARK.k(0.6)); k.br(vec3(0., 0.145, -d * 0.5 - 0.16), vec3(0.6, 0.03, 0.26), 0.005, Quat::from_rotation_x(-0.12), TIMBER);
    // gallery at 1.15 m, a shelf for a cup of tea
    k.b(vec3(0., 1.4, -d * 0.5 - 0.17), vec3(w + 0.6, 0.035, 0.36), 0.006, TIMBER_G); for x in [-1.0f32, 1.0] { k.b(vec3(x * (w * 0.5 + 0.15), 1.4, 0.), vec3(0.32, 0.035, d), 0.006, TIMBER_G) } if k.lod < 2 { let n = 11; for i in 0..n { let x = (i as f32 / (n - 1) as f32 - 0.5) * (w + 0.54); k.b(vec3(x, 1.49, -d * 0.5 - 0.33), vec3(0.022, 0.17, 0.022), 0., BONE) } } k.b(vec3(0., 1.58, -d * 0.5 - 0.33), vec3(w + 0.6, 0.024, 0.03), 0., BONE);
    k.ex(&[vec2(-w * 0.5 - 0.13, y), vec2(w * 0.5 + 0.13, y), vec2(w * 0.24, y + 0.77), vec2(-w * 0.24, y + 0.77)], d + 0.26, 0.012, Mat4::IDENTITY, SLATE); k.b(vec3(0., y + 0.77, 0.), vec3(w * 0.5, 0.03, d + 0.3), 0.006, BONE); k.rod(vec3(0., y + 0.7, 0.), vec3(0., y + 1.4, 0.), 0.018, 6, BONE); k.b(vec3(0.17, y + 1.28, 0.), vec3(0.3, 0.14, 0.01), 0., CLOTH_CORAL);
    k.at(t(0., 2.93, -1.38) * Mat4::from_scale(Vec3::splat(1.0 / 6.0)), mill_sails);
    k.sb(vec3(0., 1.65, 0.), vec3(w + 0.04, 3.4, d + 0.04)); k.sb(vec3(0., y + 0.36, 0.), vec3(w * 0.72, 0.74, d));
}
/// Cape Light, 2.6 m: round boxes of straw rope, limewashed and banded, and for a lantern a jar of honey with the sun in it.
fn hive_light(k: &mut K) {
    k.c(vec3(0., -0.3, 0.), 0.62, 0.58, 0.45, 16, 0.02, STONE); let r = |y: f32| 0.46 - 0.075 * y; let n = 6; for i in 0..n { let (a, b) = (0.14 + i as f32 * 0.28, 0.14 + (i + 1) as f32 * 0.28); k.c(vec3(0., a, 0.), r(a), r(b) + 0.012, 0.27, 20, 0.012, if i % 2 == 0 { BONE } else { CLAY }) }
    let y = 0.14 + 0.28 * n as f32; k.c(vec3(0., y, 0.), 0.46, 0.46, 0.045, 18, 0.008, SLATE); if k.lod < 2 { for i in 0..10 { let a = i as f32 / 10. * TAU; k.rod(vec3(a.cos() * 0.42, y + 0.04, a.sin() * 0.42), vec3(a.cos() * 0.42, y + 0.18, a.sin() * 0.42), 0.009, 5, BONE) } k.ring(vec3(0., y + 0.18, 0.), 0.42, 0.011, 20, BONE) }
    k.lathe(vec3(0., y + 0.045, 0.), &[(0., 0.), (0.2, 0.), (0.225, 0.03), (0.225, 0.3), (0.19, 0.37), (0.16, 0.39)], 18, HONEY); k.c(vec3(0., y + 0.43, 0.), 0.185, 0.185, 0.09, 18, 0.01, CLOTH_CORAL); k.dome(vec3(0., y + 0.52, 0.), 0.18, 0.06, 14, CLOTH_CREAM);
    k.b(vec3(0., 0.235, -0.455), vec3(0.17, 0.09, 0.02), 0., DARK.k(0.6)); k.br(vec3(0., 0.17, -0.55), vec3(0.34, 0.022, 0.2), 0.004, Quat::from_rotation_x(-0.12), TIMBER);
    k.sc(vec3(0., -0.2, 0.), 0.46, 2.1); k.sc(vec3(0., 1.8, 0.), 0.24, 0.6);
}
/// A mountain of the island, 2.5 m of rock with a limewashed cap: the one thing here that a grown person can stand up behind.
fn hive_peak(k: &mut K) {
    let (nu, nv) = [(18usize, 7usize), (12, 5), (8, 3)][k.lod.min(2) as usize]; let hh = 2.6f32; let h = |a: f32, v: i32| { let q = (a / TAU * 8.0).rem_euclid(8.0); let i = q.floor() as i32; let u = q - q.floor(); hash2(i.rem_euclid(8), v, 23) * (1.0 - u) + hash2((i + 1).rem_euclid(8), v, 23) * u };
    // four buttresses and hollows between them, steeper towards a blunt top that leans a little; facets stay hard
    let p = |a: f32, f: f32| { let row = (f * 6.0).round() as i32; let rib = 0.13 * (4.0 * a + 0.7).cos() * (1.0 - f) + 0.34 * (h(a, row) - 0.5) * (1.1 - f); let r = 2.0 * (0.09 + 0.91 * (1.0 - f).powf(1.15)) * (0.92 + rib); vec3(a.cos() * r * 1.12 + 0.28 * f * f, -0.35 + (hh + 0.35) * f - 0.1 * h(a, 9) * f, a.sin() * r * 0.9 - 0.12 * f) };
    k.put(grid(&lin(0., -TAU, nu), &lin(0., 1., nv), 8., p), STONE.k(0.86)); let top = p(0.4, 1.0);
    // limewash slopped over the summit: it ran down the gullies
    let edge = |a: f32| 0.70 - 0.22 * h(a, 31) + 0.05 * (4.0 * a + 0.7).cos(); let cap = |a: f32, f: f32| { let e = edge(a); if f > 0.99 { return vec3(0.28, top.y + 0.12, -0.12) } let q = p(a, e + (1.0 - e) * f / 0.75 * 0.999); vec3(0.28 + (q.x - 0.28) * 1.06, q.y + 0.03, -0.12 + (q.z + 0.12) * 1.06) };
    k.put(grid(&lin(0., -TAU, nu * 2), &[0., 0.4, 0.75, 1.0], 14., cap), s(Mat::Flat, 0xF3F2EC));
    k.sb(vec3(0., 0.35, 0.), vec3(2.7, 1.3, 2.2)); k.sb(vec3(0.1, 1.35, 0.), vec3(1.5, 0.9, 1.3)); k.sb(vec3(0.24, 2.1, -0.1), vec3(0.7, 0.8, 0.6));
}
/// One length of the model's roads, along X, 1.6 m long and 1.0 m wide: crushed shell between two dark boards, 5 cm high, so that the edge stays sharp where the painted ground is soft.
/// Lie them with `Y::Lie`, 1.4 m apart; the boards reach down into the slope.
fn model_road(k: &mut K) {
    k.b(vec3(0., -0.04, 0.), vec3(1.6, 0.2, 0.92), 0., s(Mat::ShellPavement, 0xFFFFFF)); for e in [-1.0f32, 1.0] { k.b(vec3(0., -0.035, e * 0.485), vec3(1.6, 0.23, 0.06), if k.lod == 0 { 0.008 } else { 0. }, TIMBER_D) }
}
/// The same length of beach: warm sand, darker than the roads, raked flat, held by a rope of straw on the side of the sea (-Z).
fn model_beach(k: &mut K) {
    k.b(vec3(0., -0.06, 0.06), vec3(1.7, 0.2, 1.24), 0., s(Mat::Sand, 0xE6BE8C)); if k.lod < 2 { k.rod(vec3(-0.85, 0.03, -0.56), vec3(0.85, 0.03, -0.56), 0.055, if k.hi() { 8 } else { 5 }, HAY) }
}
/// A field of the model, 2.4 x 1.6 m: seven rows a hand high in dark soil behind a low board. Takes the colour of its crop.
fn model_field(k: &mut K) {
    k.b(vec3(0., -0.06, 0.), vec3(2.4, 0.2, 1.6), 0., s(Mat::Farmland, 0xFFFFFF)); for e in [-1.0f32, 1.0] { k.b(vec3(0., -0.04, e * 0.82), vec3(2.48, 0.25, 0.04), 0., TIMBER_D); k.b(vec3(e * 1.22, -0.04, 0.), vec3(0.04, 0.25, 1.6), 0., TIMBER_D) }
    let crop = s(Mat::Flat, 0xFFFFFF).tint(); let n = if k.hi() { 12 } else { 1 };
    for r in 0..7 { let z = (r as f32 - 3.0) * 0.215; for i in 0..n { let l = 2.24 / n as f32; let x = -1.12 + (i as f32 + 0.5) * l; let q = hash2(i, r, 61); let h = if n > 1 { 0.13 + 0.05 * q } else { 0.155 }; k.ex(&[vec2(-0.075, 0.), vec2(0.075, 0.), vec2(0.045, h * 0.8), vec2(0., h), vec2(-0.045, h * 0.8)], l * 1.02, 0., t(x, 0.035, z + 0.012 * (q - 0.5)) * ry(FRAC_PI_2), crop.k(0.86 + 0.2 * q)) } }
}
/// A hedge row of the model, 1.8 m long, 0.36 m high, clipped with the kitchen scissors; two standards left to grow through it.
fn model_hedge(k: &mut K) {
    let g = s(Mat::Flat, 0x4E7F36); let n = if k.hi() { 9 } else { 3 }; for i in 0..n { let l = 1.8 / n as f32; let q = hash2(i, 3, 67); k.b(vec3(-0.9 + (i as f32 + 0.5) * l, 0.09 + 0.015 * q, 0.012 * (q - 0.5)), vec3(l * 1.04, 0.5 + 0.03 * q, 0.27 + 0.03 * q), 0.03, g.k(0.88 + 0.22 * q)) }
    for (x, r) in [(-0.52f32, 0.15f32), (0.4, 0.17)] { k.ball(vec3(x, 0.42, 0.), r, if k.hi() { 10 } else { 6 }, g.k(1.12)) }
}
/// Bridge over the lavender river, 3.2 m along X: two flat slopes of planks that meet 0.4 m up, low rails. Everybody walks over it without a jump.
fn model_bridge(k: &mut K) {
    let (l, h, w) = (1.6f32, 0.4f32, 1.0f32); let a = h.atan2(l);
    for e in [-1.0f32, 1.0] { let m = vec3(e * l * 0.5, h * 0.5 - 0.02, 0.); let q = Quat::from_rotation_z(-e * a); let long = (l * l + h * h).sqrt();
        for z in [-1.0f32, 1.0] { k.br(m + vec3(0., -0.07, z * (w * 0.5 - 0.06)), vec3(long, 0.12, 0.08), 0., q, TIMBER_D); k.br(m + vec3(0., 0.27, z * (w * 0.5 - 0.03)), vec3(long, 0.045, 0.045), 0., q, BONE); if k.lod < 2 { for i in 0..4 { let f = i as f32 / 3.; k.b(vec3(e * (0.08 + f * (l - 0.16)), h * (1.0 - f * 0.9) + 0.12, z * (w * 0.5 - 0.03)), vec3(0.05, 0.3, 0.05), 0., BONE) } } }
        let n = if k.hi() { 8 } else { 1 }; for i in 0..n { let f = (i as f32 + 0.5) / n as f32 - 0.5; k.br(m + q * vec3(f * long, 0., 0.), vec3(long / n as f32 - if n > 1 { 0.014 } else { 0. }, 0.04, w), 0., q, TIMBER.k(0.92 + 0.16 * hash2(i, 5, 71))) }
        k.sbr(m, vec3(long, 0.06, w), q) }
}
/// The beekeeper's cart shed, 6.4 x 3.4 m, open towards the hill (-Z): bench, honey press, shelves of jars, spare storeys, his veil on a nail.
fn bee_shed(k: &mut K) {
    let (w, d, hf, hb) = (6.4f32, 3.4f32, 2.75f32, 2.25f32); let (hw, hd) = (w * 0.5, d * 0.5); k.b(vec3(0., -0.12, 0.), vec3(w + 0.1, 0.32, d + 0.1), 0.02, STONE); k.sb(vec3(0., -0.12, 0.), vec3(w + 0.1, 0.32, d + 0.1));
    solid(k, vec3(0., hb * 0.5 + 0.02, hd - 0.05), vec3(w, hb, 0.1), OX); for x in [-1.0f32, 1.0] { k.sb(vec3(x * (hw - 0.05), 1.2, 0.05), vec3(0.1, 2.4, d - 0.1)); k.at(t(x * (hw - 0.05), 0.02, 0.) * ry(FRAC_PI_2), |k| k.ex(&[vec2(-hd, 0.), vec2(hd, 0.), vec2(hd, hf - 0.02), vec2(-hd, hb)], 0.1, 0., Mat4::IDENTITY, OX)) }
    if k.lod < 2 { for i in 0..13 { let x = (i as f32 / 12. - 0.5) * (w - 0.2); k.b(vec3(x, hb * 0.5, hd + 0.012), vec3(0.06, hb - 0.05, 0.03), 0., OX_D); if i % 2 == 0 { k.b(vec3(x, hb * 0.5, hd - 0.115), vec3(0.07, hb - 0.05, 0.03), 0., TIMBER_D) } } }
    for x in [-hw + 0.08, -1.0, 1.2, hw - 0.08] { k.b(vec3(x, hf * 0.5, -hd + 0.08), vec3(0.15, hf, 0.15), 0.015, TIMBER_D); k.sb(vec3(x, hf * 0.5, -hd + 0.08), vec3(0.15, hf, 0.15)) } k.b(vec3(0., hf - 0.08, -hd + 0.08), vec3(w, 0.18, 0.13), 0.012, TIMBER_D);
    k.beam(vec3(0., hf + 0.12, -hd - 0.4), vec3(0., hb + 0.0, hd + 0.25), w + 0.5, 0.07, 0.01, ZINC); k.sbr(vec3(0., (hf + hb) * 0.5 + 0.06, -0.07), vec3(w + 0.5, 0.1, d + 0.65), Quat::from_rotation_x((hf + 0.12 - hb) / (d + 0.65))); if k.lod < 2 { for i in 0..15 { let x = (i as f32 / 14. - 0.5) * (w + 0.4); k.beam(vec3(x, hf + 0.165, -hd - 0.4), vec3(x, hb + 0.045, hd + 0.25), 0.035, 0.03, 0., ZINC.k(0.86)) } }
    k.board(vec3(0.1, hf + 0.42, -hd - 0.34), 3.0, 0.56, 0.05, BONE, Some(OX_D)); k.text(vec3(0.1, hf + 0.42, -hd - 0.375), "THE ISLAND 1 TO 6", 0.185, 0.015, INK); if k.lod < 2 { for x in [-1.1f32, 1.3] { k.beam(vec3(x, hf + 0.05, -hd - 0.3), vec3(x, hf + 0.6, -hd - 0.3), 0.06, 0.06, 0., TIMBER_D) } }
    // bench along the back with jars, shelf of jars over it
    k.b(vec3(-1.3, 0.92, hd - 0.42), vec3(3.4, 0.07, 0.6), 0.012, TIMBER); for x in [-2.9f32, -1.3, 0.3] { k.b(vec3(x, 0.45, hd - 0.42), vec3(0.09, 0.9, 0.5), 0.01, TIMBER_D) } k.sb(vec3(-1.3, 0.48, hd - 0.42), vec3(3.4, 0.95, 0.6)); for y in [1.45f32, 1.85] { k.b(vec3(-1.3, y, hd - 0.23), vec3(3.4, 0.04, 0.24), 0.006, TIMBER) }
    if k.lod < 2 { for (y, z, n) in [(0.955f32, hd - 0.5, 7), (1.47, hd - 0.23, 15), (1.87, hd - 0.23, 14)] { for i in 0..n { let q = hash2(i, (y * 10.) as i32, 7); if q > 0.82 { continue } let x = -2.9 + (i as f32 + 0.5) * 3.2 / n as f32; let c = if q < 0.3 { s(Mat::Emissive, 0xC9701E).glow(24) } else { HONEY }; k.c(vec3(x, y, z), 0.062, 0.062, 0.13, 10, 0.008, c); k.c(vec3(x, y + 0.13, z), 0.055, 0.055, 0.028, 10, 0.004, if q < 0.5 { CLOTH_CORAL } else { BONE }) } } }
    // honey press, spare storeys, veil and coat
    k.c(vec3(1.35, 0.42, hd - 0.75), 0.36, 0.36, 0.85, 18, 0.015, ZINC); for y in [0.5f32, 1.15] { k.ring(vec3(1.35, y, hd - 0.75), 0.365, 0.014, 18, OX_D) } for i in 0..3 { let a = i as f32 / 3. * TAU; k.beam(vec3(1.35 + a.cos() * 0.28, 0.44, hd - 0.75 + a.sin() * 0.28), vec3(1.35 + a.cos() * 0.4, 0.03, hd - 0.75 + a.sin() * 0.4), 0.07, 0.07, 0., TIMBER_D) } k.rod(vec3(1.0, 1.32, hd - 0.75), vec3(1.7, 1.32, hd - 0.75), 0.02, 6, IRONY); k.rod(vec3(1.7, 1.32, hd - 0.75), vec3(1.7, 1.55, hd - 0.75), 0.02, 6, IRONY); k.sc(vec3(1.35, 0.02, hd - 0.75), 0.4, 1.3);
    k.at(t(2.55, 0.04, hd - 0.75), |k| { let mut y = 0.; for (i, h) in [0.34f32, 0.3, 0.3, 0.26].into_iter().enumerate() { k.at(ry(0.12 * (i as f32 - 1.4)), |k| k.b(vec3(0., y + h * 0.5, 0.), vec3(0.86, h - 0.015, 0.76), 0.012, [BONE, YOLK, BONE, CLAY][i])); y += h } k.sb(vec3(0., 0.6, 0.), vec3(0.88, 1.2, 0.8)) });
    if k.lod < 2 { k.at(t(-hw + 0.17, 1.55, 0.2) * ry(FRAC_PI_2), |k| { k.dome(vec3(0., 0.12, 0.), 0.11, 0.09, 12, HAY); k.c(vec3(0., 0.11, 0.), 0.22, 0.22, 0.015, 16, 0., HAY); k.c(vec3(0., -0.2, 0.), 0.17, 0.14, 0.31, 12, 0., s(Mat::Fabric, 0x59606C)); k.b(vec3(0., -0.62, 0.), vec3(0.46, 0.8, 0.09), 0.03, CLOTH_CREAM) }) }
}

// ---------------------------------------------------------------- field walls
/// Fixed scatter for stone number `i`, trait `m`: 0..1.
fn h2(i: i32, m: i32) -> f32 { hash2(i, m, 77) }
/// Last panel of a field wall: the stones of `clutter/wall_stone` one by one, whole at -X; over the last metre and a half at +X the upper ones are gone and lie before it.
fn wall_stone_end(k: &mut K) {
    k.jit = 0.07; let stands = |m: Vec2| m.x < 0.9 || m.y < 0.95 - (m.x - 0.9) * 0.66;
    if k.lod == 2 { for (x0, x1, h) in [(-2.5f32, 0.9f32, 1.2f32), (0.9, 1.6, 0.85), (1.6, 2.3, 0.4)] { k.b(vec3((x0 + x1) * 0.5, h * 0.5 - 0.25, 0.0), vec3(x1 - x0, h + 0.5, 0.5), 0.0, s(Mat::Concrete, 0xA99D87)) } } else {
        for (x1, h) in [(0.7f32, 1.0f32), (1.2, 0.62), (1.7, 0.36)] { k.b(vec3((x1 - 2.42) * 0.5, h * 0.5 - 0.25, 0.0), vec3(x1 + 2.42, h + 0.5, 0.3), 0.0, FIELD_CORE) }
        field_courses(k, 3, stands);
    }
    // what fell: biggest close to the wall, a few further out, half sunk
    for i in 0..if k.lod == 0 { 13 } else { 7 } { let v = |m: i32| h2(i + 40, m); let far = i as f32 / 13.0; let side = if i % 2 == 0 { 1.0 } else { -1.0 }; let z = side * (0.34 + 0.85 * v(2) * (1.0 - far * 0.4)); let sz = vec3(0.34 + 0.2 * v(3), 0.17 + 0.1 * v(4), 0.26 + 0.14 * v(5)) * (1.1 - 0.35 * far);
        k.br(vec3(1.0 + 1.75 * v(1), sz.y * 0.32, if i % 5 == 4 { z * 0.3 } else { z }), sz, 0.035, Quat::from_euler(EulerRot::YXZ, v(6) * TAU, (v(7) - 0.5) * 0.7, (v(8) - 0.5) * 0.7), field_stone(i + 140)) }
    for (x0, x1, h) in [(-2.5f32, 1.0f32, 1.25f32), (1.0, 1.65, 0.86), (1.65, 2.3, 0.42)] { k.sb(vec3((x0 + x1) * 0.5, (h - 0.5) * 0.5, 0.0), vec3(x1 - x0, h + 0.5, 0.5)) }
}
/// Gate post of a field wall: one hewn stone with a worn cap and the two iron hooks the gate used to hang on.
fn wall_post(k: &mut K) {
    k.br(vec3(0.0, 0.47, 0.0), vec3(0.44, 1.94, 0.56), 0.05, Quat::from_rotation_z(0.012), s(Mat::Concrete, 0xBFB29A)); k.br(vec3(0.01, 1.49, 0.0), vec3(0.54, 0.14, 0.66), 0.04, Quat::from_rotation_y(0.03), s(Mat::Concrete, 0xD0C4AB)); if k.lod < 2 { for y in [0.45, 1.1f32] { k.rod(vec3(0.0, y, -0.26), vec3(0.0, y, -0.36), 0.018, 7, s(Mat::MetalBare, 0x6B5A50)); k.rod(vec3(0.0, y - 0.02, -0.36), vec3(0.0, y + 0.09, -0.36), 0.018, 7, s(Mat::MetalBare, 0x6B5A50)) } }
    k.sb(vec3(0.0, 0.53, 0.0), vec3(0.46, 2.06, 0.58));
}
