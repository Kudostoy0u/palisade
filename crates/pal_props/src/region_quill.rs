//! Props that only region `quill` uses (Quillhaven, Gritstone Cut, the moor, the bay). Registered as `quill/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS. Contract: origin at ground centre, metres, front = -Z.
//! Story in every piece: a village was numbered brick by brick and moved uphill. Bricks still wear limewash on the side that used to be outdoors.
use crate::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

/// Glazed brick, near-white: the instance tint is the colour of the house's glaze.
const GLAZE: S = s(Mat::Plastic, 0xF1EEE6).tint();
const SLIP: S = s(Mat::Plastic, 0xF0E4C8);
const LIME: S = s(Mat::BrickPainted, 0xF1EADA);
const CLAY: S = s(Mat::Concrete, 0xD5835A);
const MORTAR: S = s(Mat::Concrete, 0xCFC3AC);
const STEP: S = s(Mat::Concrete, 0xD8CDB6);
const BIRCH: S = s(Mat::WoodRough, 0xF0E4CC);
const BIRCH_D: S = s(Mat::WoodRough, 0xD9C6A4);
const PAPER: S = s(Mat::Flat, 0xF4EEDF);
const ROPE: S = s(Mat::Fabric, 0xD2B988);
/// Blue of House 8, of the builders' paint pot, and of every mark they make.
const GLAZE_BLUE: u32 = 0x2F86A6;
const BLUE: S = s(Mat::Flat, 0x2F86A6);
const BARK: S = s(Mat::Bark, 0xF2ECE0);
const WALNUT: S = s(Mat::WoodPainted, 0x8A5A3C);

pub const PROPS: &[Prop] = &[
    px("surround", surround, 2.0, 1.2, false, false), px("door_8", door_8, 5.0, 2.0, true, false), px("brick_cube", brick_cube, 0.9, 0.8, true, false),
    px("removal_cart", removal_cart, 2.4, 0.9, true, false), px("promise_tower", promise_tower, 16.0, 5.0, true, true), px("roof_8", roof_8, 8.0, 1.0, false, true),
    px("roof_1", roof_1, 8.0, 1.0, false, true), px("roof_2", roof_2, 8.0, 1.0, false, true), px("roof_3", roof_3, 8.0, 1.0, false, true), px("roof_4", roof_4, 8.0, 1.0, false, true), px("roof_5", roof_5, 8.0, 1.0, false, true), px("roof_6", roof_6, 8.0, 1.0, false, true), px("roof_7", roof_7, 8.0, 1.0, false, true),
    px("birch_stump", birch_stump, 0.6, 0.5, true, false), px("hewing_bench", hewing_bench, 2.4, 0.8, true, false), px("kitchen_bridge", kitchen_bridge, 3.2, 1.0, false, false),
    px("bond_a", bond_a, 2.4, 0.8, true, false), px("bond_b", bond_b, 2.4, 0.8, true, false), px("bond_loose", bond_loose, 2.4, 0.8, true, false),
    px("teaspoon", teaspoon, 0.6, 0.2, true, false), px("kettle", kettle, 0.5, 0.3, true, false), px("mantel_clock", mantel_clock, 0.7, 0.4, true, false), px("wardrobe", wardrobe, 1.3, 0.7, true, false), px("grand_piano", grand_piano, 1.7, 0.8, true, false), px("cart_broken", cart_broken, 2.4, 0.9, true, false),
    px("rib_row", rib_row, 5.2, 1.0, true, false), px("rope_line", rope_line, 6.2, 1.0, true, false), px("steam_frame", steam_frame, 2.4, 0.9, true, false), px("crew_table", crew_table, 2.0, 0.8, true, false),
    px("boat_shed", boat_shed, 6.0, 1.6, false, true), px("bathing_hut", bathing_hut, 1.9, 0.9, true, true), px("letter_rack", letter_rack, 1.2, 0.6, true, false), px("letter_heap", letter_heap, 0.8, 0.4, true, false), px("post_sign", post_sign, 1.3, 0.6, true, false),
    px("string_plan", string_plan, 9.0, 1.5, true, false), px("curtain", curtain, 1.4, 0.8, true, false), px("lawn_sign", lawn_sign, 0.9, 0.5, true, false), px("spyglass", spyglass, 0.9, 0.5, true, false), px("table_up", table_up, 1.1, 0.6, true, false), px("menu_6", menu_6, 0.7, 0.5, true, false), px("menu_7", menu_7, 0.7, 0.5, true, false),
    px("string_plan_up", string_plan_up, 9.0, 1.5, true, false), px("wall_dry", wall_dry, 1.5, 0.8, true, false), px("slab_rack", slab_rack, 1.8, 0.9, true, false), px("stone_sledge", stone_sledge, 2.2, 0.9, true, false), px("stone_spill", stone_spill, 2.4, 0.9, true, false), px("boat_up", boat_up, 2.4, 0.9, true, false), px("peat_stack", peat_stack, 1.8, 0.9, true, false), px("rail_run", rail_run, 2.6, 1.2, true, false), px("wire_saw", wire_saw, 4.2, 1.2, true, true),
    px("stone_1", stone_1, 1.6, 0.9, true, false), px("stone_2", stone_2, 1.6, 0.9, true, false), px("stone_4", stone_4, 1.6, 0.9, true, false), px("stone_5", stone_5, 1.6, 0.9, true, false), px("stone_6", stone_6, 1.6, 0.9, true, false), px("stone_7", stone_7, 1.6, 0.9, true, false), px("stone_8", stone_8, 1.6, 0.9, true, false),
    px("door_9", door_9, 4.0, 1.6, true, false), px("stairs_9", stairs_9, 6.0, 1.8, true, false), px("bath_9", bath_9, 4.0, 1.6, true, false), px("hearth_9", hearth_9, 7.0, 1.8, true, false),
    px("balance_track", balance_track, 30.0, 4.0, false, true), px("balance_wagon", balance_wagon, 3.0, 1.2, true, true), px("cut_block", cut_block, 1.6, 0.9, true, false),
];

fn h2(a: i32, b: i32) -> f32 { hash2(a, b, 83) }
fn j2(a: i32, b: i32) -> f32 { h2(a, b) * 2.0 - 1.0 }

/// Opening of the kit's `wall_door`: 1.3 x 2.5 m.
const OW: f32 = 0.65;
const OH: f32 = 2.5;
/// Glazed bricks round a door opening, long and short in turn, with a flat arch over it. `z` = face they stand on, they come forward toward -Z.
fn glazing(k: &mut K, z: f32, oh: f32) {
    if k.lod == 2 { for q in [-1.0f32, 1.0] { k.b(vec3(q * (OW + 0.17), oh * 0.5, z - 0.05), vec3(0.34, oh, 0.1), 0.0, GLAZE) } k.b(vec3(0.0, oh + 0.2, z - 0.06), vec3(2.0, 0.42, 0.12), 0.0, GLAZE); return }
    let n = (oh / 0.25).round() as i32; let h = oh / n as f32; for i in 0..n { for q in [-1.0f32, 1.0] { let w = if i % 2 == 0 { 0.42 } else { 0.27 }; let y = (i as f32 + 0.5) * h; let p = if i % 5 == 2 { SLIP } else { GLAZE.k(0.95 + 0.07 * h2(i, q as i32)) }; k.b(vec3(q * (OW + w * 0.5), y, z - 0.045 - 0.008 * h2(i, 3)), vec3(w, h - 0.018, 0.11), 0.018, p) } }
    // flat arch: seven wedges leaning out from the middle, the key one taller
    let m = 7; let (b, tw) = ((OW + 0.12) * 2.0 / m as f32, (OW + 0.42) * 2.0 / m as f32); for i in 0..m { let u = i as f32 - (m - 1) as f32 * 0.5; let top = if i == m / 2 { 0.52 } else { 0.42 }; let g = 0.009; let o = [vec2((u - 0.5) * b + g, 0.0), vec2((u + 0.5) * b - g, 0.0), vec2((u + 0.5) * tw - g, top), vec2((u - 0.5) * tw + g, top)]; let p = if i == m / 2 { SLIP } else { GLAZE.k(0.94 + 0.08 * h2(i, 9)) }; let d = if i == m / 2 { 0.17 } else { 0.12 }; k.ex(&o, d, 0.016, t(0.0, oh + 0.005, z - d * 0.5 + 0.01), p) }
    // drip course
    k.b(vec3(0.0, oh + 0.56, z - 0.09), vec3((OW + 0.5) * 2.0, 0.09, 0.2), 0.025, GLAZE.k(0.92));
}
/// Goes with the position and yaw of a kit `wall_door`.
fn surround(k: &mut K) { k.jit = 0.02; glazing(k, -0.125, OH); k.b(vec3(0.0, 0.03, -0.32), vec3(1.7, 0.14, 0.42), 0.025, STEP); k.sb(vec3(0.0, 0.03, -0.32), vec3(1.7, 0.14, 0.42)) }

/// House number as every Quillhaven plate shows it: the number, a water line, and the same number upside down in the blue. The street has a twin under water.
fn plate(k: &mut K, c: Vec3, n: &str) {
    if k.lod == 2 { return } let (w, h) = (0.42, 0.62); k.board(c, w, h, 0.05, s(Mat::MetalPainted, 0xF4EBD3), Some(INK)); let f = c.z - 0.026;
    k.b(vec3(c.x, c.y - h * 0.25, f - 0.002), vec3(w - 0.03, h * 0.5 - 0.03, 0.006), 0.0, s(Mat::MetalPainted, 0x3E87A8));
    k.text(vec3(c.x, c.y + h * 0.23, f), n, h * 0.32, 0.012, INK); k.at(t(c.x, c.y - h * 0.24, f - 0.006) * rz(PI), |k| k.text(Vec3::ZERO, n, h * 0.30, 0.01, s(Mat::MetalPainted, 0xBFE0E6)));
    if k.hi() { let p: Vec<Vec2> = (0..=8).map(|i| vec2((i as f32 / 8.0 - 0.5) * (w - 0.04), if i % 2 == 0 { -0.014 } else { 0.014 })).collect(); k.line(&p, 0.02, 0.01, t(c.x, c.y, f - 0.004) * ry(PI), CREAM) }
}

/// The movers' brush: a hand-painted 8, 4 m tall, facing +Z in its own frame, on whatever has to find its way to plot 8.
fn painted_8(k: &mut K, x: Mat4) {
    let n = if k.hi() { 20 } else { 12 }; let c = s(Mat::Flat, 0xF7F0DE);
    for (cy, rx, ry, w) in [(0.95f32, 0.86f32, 0.78f32, 0.46f32), (-0.92, 1.08, 1.02, 0.52)] { let p: Vec<Vec2> = (0..=n).map(|i| { let a = (i % n) as f32 / n as f32 * TAU; vec2(a.cos() * rx, cy + a.sin() * ry) }).collect(); k.line(&p, w, 0.05, x, c) }
    if k.lod < 2 { for (px, l) in [(-0.55f32, 0.55f32), (0.32, 0.85)] { k.line(&[vec2(px, -1.75), vec2(px, -1.95 - l)], 0.11, 0.045, x, c) } }
}
/// House number on a kit roof slope (2.5 rise over 5 m), for the crane and for anybody who comes by air. Origin: middle of the slope, eaves toward -Z.
fn roof_8(k: &mut K) { painted_8(k, rx(PI * 0.5 - 0.5f32.atan()) * ry(PI)) }

/// The other numbers by the same brush: strokes in a field 2 m wide and 4 m tall, middle at the origin.
fn roof_n(k: &mut K, n: usize) {
    let c = s(Mat::Flat, 0xF7F0DE); let arc = |cx: f32, cy: f32, rx: f32, ry: f32, a: f32, b: f32| -> Vec<Vec2> { (0..=12).map(|i| { let q = (a + (b - a) * i as f32 / 12.0) * PI / 180.0; vec2(cx + q.cos() * rx, cy + q.sin() * ry) }).collect() }; let mut st: Vec<Vec<Vec2>> = vec![];
    match n { 1 => st.push(vec![vec2(-0.75, 1.0), vec2(0.15, 1.9), vec2(0.15, -1.95)]), 2 => { let mut v = arc(0.0, 0.95, 0.95, 0.95, 170.0, -35.0); v.extend([vec2(-0.95, -1.8), vec2(1.1, -1.8)]); st.push(v) } 3 => { st.push(arc(-0.05, 0.95, 0.95, 0.9, 150.0, -80.0)); st.push(arc(-0.05, -0.9, 1.1, 1.0, 80.0, -150.0)) }
        4 => { st.push(vec![vec2(0.45, 1.95), vec2(-1.1, -0.7), vec2(1.15, -0.7)]); st.push(vec![vec2(0.5, 0.45), vec2(0.5, -1.95)]) } 5 => { let mut v = vec![vec2(0.95, 1.8), vec2(-0.7, 1.8), vec2(-0.85, 0.25)]; v.extend(arc(-0.05, -0.7, 1.1, 1.15, 125.0, -145.0)); st.push(v) } 6 => { st.push(vec![vec2(0.75, 1.85), vec2(-0.1, 1.2), vec2(-0.85, 0.1), vec2(-1.02, -0.9)]); st.push(arc(0.0, -0.9, 1.02, 0.98, 180.0, -180.0)) } _ => st.push(vec![vec2(-1.05, 1.8), vec2(1.05, 1.8), vec2(-0.3, -1.95)]) }
    let x = rx(PI * 0.5 - 0.5f32.atan()) * ry(PI); for v in &st { k.line(v, 0.48, 0.05, x, c) } if k.lod < 2 { let l = 0.4 + 0.12 * (n % 4) as f32; k.line(&[vec2(-0.2 + 0.1 * (n % 3) as f32, -1.95), vec2(-0.2 + 0.1 * (n % 3) as f32, -1.95 - l)], 0.1, 0.045, x, c) }
}
fn roof_1(k: &mut K) { roof_n(k, 1) } fn roof_2(k: &mut K) { roof_n(k, 2) } fn roof_3(k: &mut K) { roof_n(k, 3) } fn roof_4(k: &mut K) { roof_n(k, 4) } fn roof_5(k: &mut K) { roof_n(k, 5) } fn roof_6(k: &mut K) { roof_n(k, 6) } fn roof_7(k: &mut K) { roof_n(k, 7) }

/// Head of the doorway on plot 8: the light over the door is not fitted yet, so the opening is high enough for the third-person camera to find House 8 in it.
const TOP_8: f32 = 3.9;
/// Plot 8 of Quillhaven: a doorstep, a door frame and one course of bricks where the house should be. X along the street front (15 m), the plot lies behind it (+Z, 10 m).
fn door_8(k: &mut K) {
    k.jit = 0.03; let d = 0.13; // half the wall
    // brick jambs, toothed on the outside, ready for a wall that never came
    let n = 18; let h = (TOP_8 + 0.6) / n as f32; for q in [-1.0f32, 1.0] { if k.lod == 2 { k.b(vec3(q * (OW + 0.4), TOP_8 * 0.5 + 0.3, 0.0), vec3(0.8, TOP_8 + 0.6, d * 2.0), 0.0, LIME); continue } for i in 0..n { let w = [0.98f32, 0.62, 0.86, 0.5][(i + if q > 0.0 { 1 } else { 0 }) % 4]; let id = i as i32 * 2 + q as i32; k.b(vec3(q * (OW + w * 0.5), (i as f32 + 0.5) * h, 0.0), vec3(w, h - 0.012, d * 2.0 - 0.01 * h2(id, 4)), 0.012, if h2(id, 1) > 0.86 { CLAY } else { LIME.k(0.95 + 0.06 * h2(id, 2)) }) } }
    k.b(vec3(0.0, TOP_8 + 0.3, 0.02), vec3(OW * 2.0 + 0.2, 0.56, d * 2.0 - 0.06), 0.0, LIME); k.b(vec3(0.0, TOP_8 + 0.65, 0.0), vec3(2.5, 0.1, d * 2.0 + 0.05), 0.02, STEP);
    glazing(k, -d, TOP_8); plate(k, vec3(1.32, 1.72, -d - 0.05), "8");
    // timber lining and the leaf, standing open to the inside
    for q in [-1.0f32, 1.0] { k.b(vec3(q * (OW - 0.04), TOP_8 * 0.5, 0.02), vec3(0.08, TOP_8, 0.2), 0.012, BIRCH) } k.b(vec3(0.0, TOP_8 - 0.04, 0.02), vec3(OW * 2.0, 0.08, 0.2), 0.012, BIRCH);
    k.at(t(-OW + 0.09, 0.0, d + 0.02) * ry(-2.98), |k| { painted_8(k, t(0.57, 1.3, -0.05) * Mat4::from_scale(Vec3::splat(0.36)) * ry(PI)); k.b(vec3(0.57, 1.24, 0.0), vec3(1.1, 2.36, 0.06), 0.012, GLAZE.mat(Mat::WoodPainted)); if k.lod < 2 { for (y, hh) in [(0.62f32, 0.85f32), (1.78, 1.0)] { for x in [0.33f32, 0.81] { for z in [-0.034f32, 0.034] { k.b(vec3(x, y, z), vec3(0.36, hh, 0.02), 0.006, GLAZE.mat(Mat::WoodPainted).k(0.86)) } } } for z in [-0.07f32, 0.07] { k.ball(vec3(1.04, 1.08, z), 0.045, 10, AMBER.mat(Mat::MetalBare)) } k.b(vec3(0.57, 1.18, 0.045), vec3(0.3, 0.07, 0.02), 0.005, AMBER.mat(Mat::MetalBare)) } k.sb(vec3(0.57, 1.24, 0.0), vec3(1.1, 2.4, 0.08)) });
    // two swept steps, and the post that nobody collects
    k.b(vec3(0.0, 0.09, -0.42), vec3(2.3, 0.18, 0.6), 0.03, STEP); k.b(vec3(0.0, 0.045, -0.95), vec3(2.8, 0.09, 0.56), 0.03, STEP.k(0.95));
    if k.lod < 2 { for i in 0..if k.hi() { 11 } else { 5 } { let (x, z) = (0.62 + 0.26 * j2(i, 5), -0.36 + 0.16 * j2(i, 6)); let c = [PAPER, PAPER, CORAL.mat(Mat::Flat), PAPER, s(Mat::Flat, 0xD9C08C)][i as usize % 5]; k.br(vec3(x, 0.19 + 0.012 * i as f32, z), vec3(0.27, 0.01, 0.17), 0.0, Quat::from_rotation_y(j2(i, 7) * 1.4) * Quat::from_rotation_z(0.05 * j2(i, 8)), c) } }
    // the first course of the house, toothed where rooms were to meet it
    let wall = |k: &mut K, a: Vec2, b: Vec2, id: i32| { let l = a.distance(b); let n = if k.lod == 2 { 1 } else { (l / if k.hi() { 0.62 } else { 1.9 }).round().max(1.0) as i32 }; for i in 0..n { let c = a.lerp(b, (i as f32 + 0.5) / n as f32); let u = (b - a) / l; let up = if k.hi() && h2(id + i, 1) > 0.72 { 0.17 } else { 0.0 }; let g = if k.lod == 2 { 0.0 } else { 0.02 }; let sz = vec3(l / n as f32 - g, 0.17 + up, 0.27); k.br(vec3(c.x, sz.y * 0.5 - 0.02, c.y), sz, 0.012, Quat::from_rotation_y((-u.y).atan2(u.x)), if h2(id + i, 2) > 0.7 { CLAY } else { LIME.k(0.94 + 0.07 * h2(id + i, 3)) }) } };
    for (a, b, id) in [(vec2(-7.5, 0.0), vec2(-1.6, 0.0), 10), (vec2(1.6, 0.0), vec2(7.5, 0.0), 40), (vec2(-7.5, 0.0), vec2(-7.5, 10.0), 70), (vec2(7.5, 0.0), vec2(7.5, 10.0), 110), (vec2(-7.5, 10.0), vec2(2.4, 10.0), 150), (vec2(-1.6, 4.9), vec2(4.6, 4.9), 190)] { wall(k, a, b, id); let (c, u) = ((a + b) * 0.5, b - a); k.sbr(vec3(c.x, 0.08, c.y), vec3(u.length(), 0.18, 0.27), Quat::from_rotation_y((-u.y).atan2(u.x))) }
    traces(k);
    for q in [-1.0f32, 1.0] { k.sb(vec3(q * (OW + 0.38), TOP_8 * 0.5 + 0.3, 0.0), vec3(0.76, TOP_8 + 0.6, d * 2.0)) } k.sb(vec3(0.0, TOP_8 + 0.35, 0.0), vec3(OW * 2.0, 0.7, d * 2.0)); k.sb(vec3(0.0, 0.09, -0.42), vec3(2.3, 0.18, 0.6)); k.sb(vec3(0.0, 0.045, -0.95), vec3(2.8, 0.09, 0.56));
}

/// What a house leaves behind on its sand: mortar lines, a hearth stone, a kitchen floor that is dark except where the cupboards stood, a pipe with nothing at the end of it.
fn traces(k: &mut K) {
    let fl = |k: &mut K, x: f32, z: f32, w: f32, d: f32, y: f32, p: S| k.b(vec3(x, y * 0.5, z), vec3(w, y, d), 0.0, p); let ghost = MORTAR.k(1.08);
    // partitions: broken lines of mortar, one brick thick
    for (i, (x, z, w, d)) in [(-1.62f32, 0.9f32, 0.2f32, 1.2f32), (-1.6, 2.9, 0.22, 1.7), (-1.63, 4.35, 0.18, 0.6), (-2.7, 4.92, 1.5, 0.2), (-4.9, 4.9, 1.9, 0.22), (-6.7, 4.93, 0.8, 0.18), (0.72, 6.3, 0.2, 1.9), (0.7, 8.6, 0.21, 1.4)].into_iter().enumerate() { fl(k, x, z, w, d, 0.018 + 0.004 * (i % 3) as f32, ghost.k(0.96 + 0.06 * h2(i as i32, 60))) }
    // the stair came down here: five pale treads, a hand's width apart
    if k.lod < 2 { for i in 0..5 { fl(k, -5.9 + 0.34 * i as f32, 7.6, 0.2, 1.9, 0.016, ghost) } }
    // hearth stone, sooty in the middle
    k.b(vec3(1.6, 0.05, 4.35), vec3(1.7, 0.12, 0.8), 0.02, s(Mat::Concrete, 0xA9ABB0)); if k.lod < 2 { fl(k, 1.6, 4.5, 0.95, 0.42, 0.117, s(Mat::Flat, 0x4A4648)); fl(k, 1.55, 4.42, 0.6, 0.5, 0.119, s(Mat::Flat, 0x35323A)) } k.sb(vec3(1.6, 0.05, 4.35), vec3(1.7, 0.12, 0.8));
    // kitchen floor: worn red quarry tiles; a row of cupboards, a table and a round stool kept their places pale
    let (x0, x1, z0, z1) = (1.0f32, 5.9f32, 0.45f32, 3.55f32); let red = s(Mat::Concrete, 0xA8553F); if k.lod == 2 { fl(k, (x0 + x1) * 0.5, (z0 + z1) * 0.5, x1 - x0, z1 - z0, 0.03, red) } else {
        let (nx, nz) = if k.hi() { (12, 8) } else { (6, 4) }; let (a, b) = ((x1 - x0) / nx as f32, (z1 - z0) / nz as f32); for i in 0..nx { for j in 0..nz { let edge = (i == 0 || i == nx - 1 || j == nz - 1) && h2(i * 9 + j, 61) > 0.62; if edge { continue } fl(k, x0 + (i as f32 + 0.5) * a, z0 + (j as f32 + 0.5) * b, a - 0.03, b - 0.03, 0.03 + 0.006 * h2(i * 9 + j, 62), red.k(0.86 + 0.22 * h2(i * 9 + j, 63))) } }
        let pale = s(Mat::Concrete, 0xEAC9A6); for (x, z, w, d) in [(1.75f32, 0.8f32, 1.05f32, 0.56f32), (2.95, 0.8, 1.05, 0.56), (4.3, 0.84, 0.72, 0.62), (5.45, 2.3, 0.52, 1.2)] { fl(k, x, z, w, d, 0.041, pale) } k.c(vec3(3.3, 0.0, 2.5), 0.26, 0.26, 0.041, 16, 0.0, pale) }
    // the pipe: up from the ground, along, and that is all; its tap is still shut
    let cu = s(Mat::MetalBare, 0xC9794E); k.pipe(&[vec3(-3.9, 0.0, 1.15), vec3(-3.9, 1.05, 1.15), vec3(-3.05, 1.05, 1.15)], 0.12, 0.034, 9, cu); if k.lod < 2 { k.c(vec3(-3.9, 0.0, 1.15), 0.11, 0.08, 0.08, 10, 0.01, MORTAR); k.ring(vec3(-3.9, 0.55, 1.15), 0.045, 0.014, 10, cu.k(0.85)); k.rod(vec3(-3.9, 0.55, 1.15), vec3(-3.9, 0.55, 0.98), 0.018, 8, cu); k.b(vec3(-3.9, 0.55, 0.96), vec3(0.17, 0.035, 0.03), 0.008, s(Mat::MetalPainted, GLAZE_BLUE)) }
}

/// Numbered bricks on a pallet, strapped for the move. Limewash on some ends, a cream tag for the house plate.
fn brick_cube(k: &mut K) {
    k.jit = 0.02; let (w, dd, y0) = (1.2f32, 1.0f32, 0.15f32); let ly = if k.hi() { 6 } else { 3 }; let h = 1.05 / ly as f32;
    for x in [-0.5f32, 0.0, 0.5] { k.b(vec3(x, 0.05, 0.0), vec3(0.12, 0.1, 1.02), 0.0, TIMBER_D) } k.b(vec3(0.0, 0.125, 0.0), vec3(1.26, 0.045, 1.06), 0.008, TIMBER_G);
    if k.lod == 2 { k.b(vec3(0.0, y0 + h * ly as f32 * 0.5, 0.0), vec3(w, h * ly as f32, dd), 0.0, CLAY) } else {
        k.b(vec3(0.0, y0 + h * ly as f32 * 0.5 - 0.02, 0.0), vec3(w - 0.12, h * ly as f32 - 0.05, dd - 0.12), 0.0, MORTAR.k(0.62));
        for y in 0..ly { let (nx, nz) = if y % 2 == 0 { (3, 5) } else { (6, 2) }; for i in 0..nx { for j in 0..nz { let edge = i == 0 || j == 0 || i == nx - 1 || j == nz - 1 || y == ly - 1; if !edge || (y == ly - 1 && i == nx - 1 && j < 1) { continue } let id = y * 40 + i * 7 + j; let (bw, bd) = (w / nx as f32, dd / nz as f32); let c = vec3(-w * 0.5 + (i as f32 + 0.5) * bw + 0.006 * j2(id, 1), y0 + (y as f32 + 0.5) * h, -dd * 0.5 + (j as f32 + 0.5) * bd + 0.008 * j2(id, 2));
            let limed = h2(id, 3) > 0.62; k.b(c, vec3(bw - 0.016, h - 0.014, bd - 0.016), 0.0, if limed { LIME.mat(Mat::Concrete) } else { CLAY.k(0.86 + 0.24 * h2(id, 4)) }) } } } }
    let top = y0 + h * ly as f32; if k.lod < 2 { for x in [-0.33f32, 0.33] { for q in [-1.0f32, 1.0] { k.b(vec3(x, (top + 0.12) * 0.5, q * (dd * 0.5 + 0.005)), vec3(0.055, top - 0.12, 0.012), 0.0, INK) } k.b(vec3(x, top + 0.006, 0.0), vec3(0.055, 0.012, dd + 0.02), 0.0, INK) } k.board(vec3(0.0, y0 + 0.62, -dd * 0.5 - 0.02), 0.36, 0.3, 0.02, CREAM, None) }
    k.sb(vec3(0.0, top * 0.5, 0.0), vec3(w + 0.04, top, dd + 0.04));
}

/// Spoked cart wheel in the YZ plane.
fn wheel(k: &mut K, c: Vec3, r: f32) { k.at(t(c.x, c.y, c.z) * rz(PI * 0.5), |k| { k.ring(Vec3::ZERO, r - 0.045, 0.05, 22, WALNUT); k.ring(Vec3::ZERO, r, 0.022, 22, DARK); k.c(vec3(0.0, -0.13, 0.0), 0.1, 0.085, 0.26, 10, 0.01, WALNUT.k(0.85)); if k.lod < 2 { for i in 0..10 { let a = i as f32 / 10.0 * TAU; k.rod(vec3(a.cos() * 0.08, 0.0, a.sin() * 0.08), vec3(a.cos() * (r - 0.06), 0.0, a.sin() * (r - 0.06)), 0.024, 6, BIRCH_D) } } else { k.b(Vec3::ZERO, vec3(r * 1.8, 0.03, 0.08), 0.0, BIRCH_D); k.b(Vec3::ZERO, vec3(0.08, 0.03, r * 1.8), 0.0, BIRCH_D) } }) }
/// Two-wheeled removal cart, loaded in a hurry but tied with care: wardrobe, clock, mattress, chair, chimney pot. Shafts toward -Z, resting on the ground.
fn removal_cart(k: &mut K) {
    k.jit = 0.05; let tilt = 0.22; let r = 0.62;
    for q in [-1.0f32, 1.0] { wheel(k, vec3(q * 0.98, r, 0.25), r); k.sb(vec3(q * 0.98, r, 0.25), vec3(0.16, r * 2.0, r * 1.7)) }
    k.rod(vec3(-1.0, r, 0.25), vec3(1.0, r, 0.25), 0.05, 8, DARK);
    k.at(t(0.0, r + 0.12, 0.25) * rx(-tilt), |k| {
        // bed, side boards, shafts
        let n = if k.hi() { 6 } else { 1 }; for i in 0..n { let w = 1.62 / n as f32; k.b(vec3(-0.81 + (i as f32 + 0.5) * w, 0.0, 0.0), vec3(w - 0.012, 0.06, 2.6), 0.008, TIMBER.k(0.93 + 0.12 * h2(i, 1))) }
        for q in [-1.0f32, 1.0] { k.b(vec3(q * 0.8, 0.2, 0.05), vec3(0.05, 0.3, 2.45), 0.01, GLAZE.mat(Mat::WoodPainted)); k.b(vec3(q * 0.62, -0.08, -0.75), vec3(0.1, 0.12, 4.0), 0.015, TIMBER_D); for z in [-1.1f32, 0.05, 1.2] { k.b(vec3(q * 0.84, 0.16, z), vec3(0.05, 0.46, 0.08), 0.008, TIMBER_D) } }
        k.rod(vec3(-0.66, -0.06, -2.66), vec3(0.66, -0.06, -2.66), 0.035, 8, TIMBER_D);
        // wardrobe, upright, its cornice clipped
        k.b(vec3(-0.3, 1.0, 0.72), vec3(0.98, 1.9, 0.62), 0.02, WALNUT); k.ex(&clipped(1.12, 0.16, 0.08), 0.74, 0.02, t(-0.3, 2.02, 0.72), WALNUT.k(1.12)); if k.lod < 2 { for x in [-0.53f32, -0.07] { k.b(vec3(x, 1.02, 0.4), vec3(0.42, 1.62, 0.03), 0.012, WALNUT.k(1.2)); k.b(vec3(x, 1.32, 0.383), vec3(0.28, 0.8, 0.02), 0.01, WALNUT.k(0.88)) } k.ball(vec3(-0.27, 1.0, 0.37), 0.028, 8, AMBER); k.ball(vec3(-0.33, 1.0, 0.37), 0.028, 8, AMBER) }
        // rolled mattress: pale ticking tied with cord
        k.at(t(0.5, 0.31, 0.05) * rx(PI * 0.5), |k| { k.c(vec3(0.0, -0.85, 0.0), 0.27, 0.27, 1.7, 14, 0.05, s(Mat::Fabric, 0xE9DDC3)); if k.lod < 2 { for y in [-0.5f32, 0.0, 0.5] { k.ring(vec3(0.0, y, 0.0), 0.265, 0.018, 14, ROPE) } k.c(vec3(0.0, 0.846, 0.0), 0.13, 0.13, 0.012, 12, 0.0, CORAL.mat(Mat::Fabric)) } });
        // long clock on its back, face to the sky
        k.at(t(-0.35, 0.2, -0.55) * ry(0.12), |k| { let c = s(Mat::WoodPainted, 0xB9743F); k.b(vec3(0.0, 0.0, 0.0), vec3(0.36, 0.28, 1.3), 0.015, c); k.b(vec3(0.0, 0.02, -0.66), vec3(0.5, 0.34, 0.5), 0.02, c.k(1.1)); k.c(vec3(0.0, 0.19, -0.66), 0.19, 0.19, 0.012, 16, 0.0, PAPER); if k.hi() { k.b(vec3(0.03, 0.207, -0.72), vec3(0.018, 0.008, 0.14), 0.0, INK); k.b(vec3(-0.05, 0.207, -0.65), vec3(0.1, 0.008, 0.018), 0.0, INK) } });
        // a chimney pot on the mattress and a chair on top of everything
        k.at(t(0.5, 0.58, 0.72), |k| k.lathe(Vec3::ZERO, &[(0.17, 0.0), (0.19, 0.03), (0.15, 0.1), (0.125, 0.55), (0.17, 0.62), (0.17, 0.7), (0.125, 0.71), (0.1, 0.66), (0.09, 0.2)], 14, CLAY));
        if k.lod < 2 { k.at(t(-0.3, 2.52, 0.74) * rz(PI) * ry(0.3), |k| { k.b(vec3(0.0, 0.0, 0.0), vec3(0.42, 0.045, 0.42), 0.01, BIRCH); for (x, z) in [(-0.18f32, -0.18f32), (0.18, -0.18), (-0.18, 0.18), (0.18, 0.18)] { k.rod(vec3(x, -0.02, z), vec3(x * 1.1, -0.43, z * 1.1), 0.02, 6, BIRCH_D) } for x in [-0.18f32, 0.18] { k.rod(vec3(x, 0.0, 0.19), vec3(x, 0.42, 0.24), 0.02, 6, BIRCH_D) } for y in [0.2f32, 0.36] { k.b(vec3(0.0, y, 0.22), vec3(0.4, 0.07, 0.02), 0.005, BIRCH) } }) }
        // ropes over the load
        if k.hi() { for z in [0.52f32, 0.9] { k.pipe(&[vec3(-0.84, 0.25, z), vec3(-0.84, 2.12, z), vec3(0.24, 2.12, z), vec3(0.82, 0.62, z), vec3(0.84, 0.25, z)], 0.08, 0.016, 5, ROPE) } k.pipe(&[vec3(-0.84, 0.3, -0.5), vec3(-0.3, 0.42, -0.5), vec3(0.45, 0.6, -0.5), vec3(0.84, 0.3, -0.5)], 0.1, 0.016, 5, ROPE) }
        k.sb(vec3(0.0, 0.06, 0.0), vec3(1.7, 0.3, 2.6)); k.sb(vec3(-0.3, 1.08, 0.72), vec3(1.1, 2.1, 0.7)); k.sb(vec3(0.5, 0.4, 0.05), vec3(0.54, 0.54, 1.7)); k.sb(vec3(-0.35, 0.22, -0.65), vec3(0.5, 0.34, 1.5));
    });
}

/// Outside radius of the drowned kiln by height above its floor: the table at the top of `places/r_north.rs`.
const KILN: &[(f32, f32)] = &[(0.0, 7.5), (4.0, 7.9), (8.0, 8.0), (11.5, 7.8), (14.5, 7.25), (17.6, 6.3), (20.5, 5.1), (23.5, 3.95), (26.5, 3.2), (30.0, 2.8), (33.0, 2.65), (38.0, 2.66), (39.7, 3.2)];
/// Height of the bricklayers' deck in the Promise.
pub const PROMISE_DECK: f32 = 16.0;
/// Where the six ribs of the neck stop: three reach the lip, three are still short.
const TIPS: [f32; 6] = [39.7, 39.7, 39.7, 37.4, 33.6, 36.0];
/// The Promise: twelve ribs and five rings in the outline of the kiln that stayed in the water. No brick at all, sky through every bay, the top left ragged: nobody may take it for the tower in the lake. Inside, a way up to the deck.
fn promise_tower(k: &mut K) {
    k.jit = 0.04; let r = |y: f32| key(KILN, y); let ribs = 12; let dir = |a: f32| vec3(a.cos(), 0.0, a.sin());
    let ys: &[f32] = match k.lod { 0 => &[2.9, 8.0, 11.5, 14.5, 17.6, 20.5, 23.5, 26.5, 30.0, 34.0, 38.0, 39.7], 1 => &[2.9, 11.5, 17.6, 23.5, 30.0, 38.0, 39.7], _ => &[2.9, 11.5, 17.6, 23.5, 30.0, 39.7] };
    for i in 0..ribs { let a = i as f32 / ribs as f32 * TAU; for w in ys.windows(2) { if i % 2 == 1 && w[0] > 26.0 { continue } let end = TIPS[i / 2]; if w[0] >= end { continue } let w = [w[0], w[1].min(end)]; let p = |y: f32| dir(a) * (r(y) - 0.3) + Vec3::Y * y; k.beam(p(w[0]), p(w[1]) + Vec3::Y * 0.1, 0.6, 0.55, 0.05, BIRCH); if k.lod == 0 { let m = (p(w[0]) + p(w[1])) * 0.5; k.at(t(m.x, m.y, m.z) * ry(-a), |k| k.sb(Vec3::ZERO, vec3(0.65, w[1] - w[0], 0.6))) } } }
    for y in [3.0f32, 11.0, 19.0, 28.0, 39.5] { let m = if y > 25.0 { ribs / 2 } else { ribs }; for i in 0..m { let (a, b) = (i as f32 / m as f32 * TAU, (i + 1) as f32 / m as f32 * TAU); if y > 39.0 && (2..5).contains(&i) { continue } let q = r(y) + 0.02; k.beam(dir(a) * q + Vec3::Y * y, dir(b) * q + Vec3::Y * y, 0.42, if k.lod == 2 { 0.8 } else { 0.55 }, 0.04, BIRCH_D) } }
    // joints: every ring is lashed to its rib and pinned with two oak pegs; raking braces in every other bay of the lowest storey. Each rib keeps the blue ring its stump has
    if k.lod < 2 { for y in [3.0f32, 11.0, 19.0, 28.0] { for i in 0..ribs { if y > 25.0 && i % 2 == 1 { continue } let a = i as f32 / ribs as f32 * TAU; k.at(ry(-a) * t(r(y) - 0.13, y, 0.0), |k| { for q in [-0.36f32, 0.36] { k.b(vec3(0.0, q, 0.0), vec3(1.0, 0.13, 0.76), 0.0, ROPE.k(0.94 + 0.1 * h2(i as i32, 40))) } if k.hi() { for q in [-0.14f32, 0.14] { k.rod(vec3(0.3, q, q), vec3(0.52, q, q), 0.055, 6, WALNUT) } } }) } }
        for i in 0..ribs { let a = i as f32 / ribs as f32 * TAU; k.at(ry(-a) * t(r(1.9) - 0.3, 2.05, 0.0), |k| k.b(Vec3::ZERO, vec3(0.66, 0.24, 0.64), 0.0, BLUE)); if i % 2 == 0 && i != 0 && i != ribs / 2 { let b = a + TAU / ribs as f32; let (u, v) = (dir(a) * (r(3.4) - 0.3) + Vec3::Y * 3.4, dir(b) * (r(10.4) - 0.3) + Vec3::Y * 10.4); k.beam(u, v, 0.26, 0.26, 0.0, BIRCH_D) } } }
    // the hoist nobody has taken down: its arm makes the outline lopsided, which the finished tower in the lake is not
    k.beam(vec3(-3.3, 37.5, 0.0), vec3(6.6, 41.6, 0.0), 0.5, 0.6, 0.04, BIRCH); k.beam(vec3(0.0, 36.0, 0.0), vec3(3.6, 40.6, 0.0), 0.4, 0.45, 0.0, BIRCH_D); k.beam(vec3(-2.9, 36.2, 0.0), vec3(2.9, 36.2, 0.0), 0.45, 0.45, 0.0, BIRCH_D);
    if k.lod < 2 { k.rod(vec3(6.4, 41.4, 0.0), vec3(6.4, 31.6, 0.0), 0.06, 6, ROPE) } k.b(vec3(6.4, 31.0, 0.0), vec3(1.2, 1.1, 1.2), 0.03, CREAM.mat(Mat::Fabric));
    // each rib on its footing, and the builders' hoarding between them, chest high, two ways through (east and west)
    for i in 0..ribs { let a = i as f32 / ribs as f32 * TAU; k.at(ry(-a) * t(r(0.0) - 0.3, 0.0, 0.0), |k| { k.b(vec3(0.0, 0.3, 0.0), vec3(1.3, 0.75, 1.2), 0.05, STEP); k.sb(vec3(0.0, 0.18, 0.0), vec3(1.3, 0.54, 1.2)); k.sb(vec3(0.0, 1.55, 0.0), vec3(0.62, 3.0, 0.6)); k.b(vec3(0.0, 1.8, 0.0), vec3(0.62, 2.5, 0.6), 0.04, BIRCH) });
        if i == 0 || i == ribs / 2 { continue } let b = a + PI / ribs as f32; if i == ribs - 1 || i == ribs / 2 - 1 { continue } let w = 2.0 * (r(0.0) - 0.3) * (PI / ribs as f32).sin() - 0.6; k.at(ry(-b) * t((r(0.0) - 0.3) * (PI / ribs as f32).cos(), 0.0, 0.0), |k| { let n = if k.hi() { 5 } else { 1 }; for j in 0..n { let h = 1.35 / n as f32; k.b(vec3(0.02 * j2((i * 5 + j) as i32, 3), 0.12 + (j as f32 + 0.5) * h, 0.0), vec3(0.08, h - if n > 1 { 0.025 } else { 0.0 }, w), 0.0, BIRCH_D.k(0.92 + 0.12 * h2((i * 5 + j) as i32, 4))) } k.sb(vec3(0.0, 0.75, 0.0), vec3(0.12, 1.5, w)) }) }
    // the way up: eight straight flights round a square scaffold, 8 m from turn to turn so that a drop to the next one never hurts; rails, because bots (and builders) cut corners
    let (e, w) = (3.7f32, 0.95f32); let co = [vec2(e, e), vec2(-e, e), vec2(-e, -e), vec2(e, -e)]; let v = |p: Vec2, y: f32| vec3(p.x, y, p.y);
    if k.lod < 2 { for c in co { let p = c * ((e - w) / e); k.beam(v(p, 0.0), v(p, PROMISE_DECK + 1.0), 0.3, 0.3, 0.0, BIRCH_D); } } for c in co { let p = c * ((e - w) / e); k.sb(vec3(p.x, PROMISE_DECK * 0.5, p.y), vec3(0.28, PROMISE_DECK, 0.28)) }
    for i in 0..9usize { let (a, b) = (co[i % 4], co[(i + 1) % 4]); let d = (b - a).normalize(); let out = (a + b).normalize(); let y0 = 2.0 * i as f32; let y1 = if i < 8 { y0 + 2.0 } else { y0 }; let (p, q) = (a + d * w, b - d * w);
        if i > 0 { k.b(v(a, y0 - 0.08), vec3(w * 2.0, 0.16, w * 2.0), 0.0, TIMBER.k(0.94)); k.sb(v(a, y0 - 0.1), vec3(w * 2.0, 0.2, w * 2.0)) }
        if k.lod < 2 { k.beam(v(p, y0 - 0.08), v(q, y1 - 0.08), w * 2.0, 0.16, 0.0, TIMBER.k(0.93 + 0.12 * h2(i as i32, 5))); if k.lod == 0 && i < 8 { for j in 1..9 { let u = j as f32 / 9.0; k.beam(v(p.lerp(q, u) - out * (w - 0.1), y0 + 2.0 * u + 0.02), v(p.lerp(q, u) + out * (w - 0.1), y0 + 2.0 * u + 0.02), 0.09, 0.05, 0.0, BIRCH_D) } } }
        k.sramp(v(p - d * 0.05, y0), v(q + d * 0.05, y1), w * 2.0, if i == 0 { 1.7 } else { 0.2 }); if i == 1 { k.sb(v(a, 0.9), vec3(w * 2.0, 2.0, w * 2.0)) } // closed below the first flight and its landing: less than a body's height
        for (side, on) in [(-1.0f32, i < 8), (1.0, true)] { if !on { continue } let o = out * side * (w - 0.05); let (ra, rb) = (v(p + o, y0 + 0.95), v(q + o, y1 + 0.95)); if k.lod < 2 { k.beam(ra, rb, 0.1, 0.12, 0.0, BIRCH_D); for u in [0.02f32, 0.5, 0.98] { let m = ra.lerp(rb, u); k.beam(m - Vec3::Y * 1.0, m, 0.1, 0.1, 0.0, BIRCH_D) } }
            for j in 0..4 { let m = ra.lerp(rb, (j as f32 + 0.5) / 4.0); let l = (q - p).length() / 4.0; k.sb(m - Vec3::Y * 0.45, if d.x.abs() > 0.5 { vec3(l, 1.0, 0.08) } else { vec3(0.08, 1.0, l) }) } }
        // the landing's two outer sides
        if i > 0 { let back = -(co[i % 4] - co[(i + 3) % 4]).normalize(); for n in [-d, -back] { let m = a + n * (w - 0.05); if k.lod < 2 { k.beam(v(m - n.perp() * w, y0 + 0.95), v(m + n.perp() * w, y0 + 0.95), 0.1, 0.12, 0.0, BIRCH_D) } k.sb(v(m, y0 + 0.5), if n.x.abs() > 0.5 { vec3(0.08, 1.0, w * 2.0) } else { vec3(w * 2.0, 1.0, 0.08) }) } } }
    // the bricklayers' deck, reached over the ninth side
    let q = e - w; k.b(vec3(0.0, PROMISE_DECK - 0.08, 0.0), vec3(q * 2.0, 0.16, q * 2.0), 0.0, TIMBER); k.sb(vec3(0.0, PROMISE_DECK - 0.1, 0.0), vec3(q * 2.0, 0.2, q * 2.0));
}


/// Felled birch: pale cut, dark ticks in white bark, and the blue ring that says for what. The ribs of the Promise wear the same ring.
fn birch_stump(k: &mut K) {
    k.jit = 0.06; let r = 0.3f32; k.lathe(vec3(0.0, -0.15, 0.0), &[(r * 1.75, 0.0), (r * 1.25, 0.16), (r * 1.04, 0.3), (r, 0.62)], 12, BARK); k.c(vec3(0.0, 0.465, 0.0), r * 0.97, r * 0.94, 0.02, 12, 0.0, s(Mat::WoodRough, 0xF3DDAE)); if k.lod == 2 { return }
    k.c(vec3(0.0, 0.3, 0.0), r * 1.03, r * 1.03, 0.09, 12, 0.0, BLUE); k.b(vec3(0.16, 0.5, 0.0), vec3(0.03, 0.07, 0.42), 0.0, s(Mat::WoodRough, 0xE2BE84)); // the hinge that tore
    if k.hi() { for q in [0.1f32, 0.19] { k.ring(vec3(0.0, 0.482, 0.0), q, 0.006, 12, s(Mat::WoodRough, 0xC99A5E)) } for i in 0..7 { let a = i as f32 * 0.93; k.at(ry(-a) * t(r * 1.02 + 0.05 * h2(i, 2), 0.04 + 0.22 * h2(i, 1), 0.0), |k| k.b(Vec3::ZERO, vec3(0.03, 0.02, 0.13), 0.0, INK)) } for i in 0..5 { let a = i as f32 * 1.3 + 0.4; k.br(vec3(a.cos() * 0.62, 0.02, a.sin() * 0.62), vec3(0.17, 0.02, 0.06), 0.0, Quat::from_rotation_y(a * 2.0), s(Mat::WoodRough, 0xF0D6A2)) } }
    k.sb(vec3(0.0, 0.2, 0.0), vec3(0.55, 0.56, 0.55));
}

/// Where the ribs are made: a birch trunk on two trestles, round at one end and squared at the other, with everything that fell off it. X along the trunk, 4.4 m.
fn hewing_bench(k: &mut K) {
    k.jit = 0.04; let y = 0.92; for x in [-1.35f32, 1.25] { k.beam(vec3(x, y - 0.24, -0.5), vec3(x, y - 0.24, 0.5), 0.14, 0.12, 0.01, TIMBER_D); for q in [-1.0f32, 1.0] { for w in [-0.2f32, 0.2] { k.beam(vec3(x + w, 0.0, q * 0.62), vec3(x + w * 0.3, y - 0.26, q * 0.3), 0.09, 0.08, 0.008, TIMBER_D) } if k.lod < 2 { k.b(vec3(x, y - 0.12, q * 0.34), vec3(0.2, 0.12, 0.1), 0.01, TIMBER) } } k.sb(vec3(x, 0.4, 0.0), vec3(0.5, 0.8, 1.1)) }
    k.rod(vec3(-2.25, y + 0.05, 0.0), vec3(0.1, y + 0.05, 0.0), 0.25, 12, BARK); k.b(vec3(1.1, y + 0.05, 0.0), vec3(2.2, 0.42, 0.42), 0.012, BIRCH); if k.lod < 2 { k.b(vec3(0.02, y + 0.12, 0.0), vec3(0.24, 0.4, 0.45), 0.03, BIRCH.k(0.93)); for i in 0..5 { k.b(vec3(0.35 + i as f32 * 0.42, y + 0.265, 0.0), vec3(0.02, 0.006, 0.42), 0.0, BLUE) } // chalk line for the pegs
        k.b(vec3(2.05, y + 0.05, 0.0), vec3(0.1, 0.44, 0.44), 0.0, BLUE);
        // axe left standing in the round end
        k.beam(vec3(-0.75, y + 0.25, 0.02), vec3(-0.35, y + 0.95, 0.12), 0.05, 0.035, 0.008, WALNUT); k.b(vec3(-0.77, y + 0.3, 0.02), vec3(0.1, 0.2, 0.05), 0.01, s(Mat::MetalBare, 0xAEB6BC));
        // paint pot and brush
        k.c(vec3(1.5, 0.0, -0.85), 0.13, 0.14, 0.24, 12, 0.008, s(Mat::MetalPainted, 0xD9D2C2)); k.c(vec3(1.5, 0.215, -0.85), 0.125, 0.125, 0.01, 12, 0.0, BLUE); k.rod(vec3(1.5, 0.2, -0.85), vec3(1.62, 0.44, -0.78), 0.016, 6, WALNUT) }
    if k.hi() { for i in 0..34 { let (x, z) = (0.9 + 1.5 * j2(i, 71), 0.95 * j2(i, 72)); let q = Quat::from_rotation_y(j2(i, 73) * 3.1) * Quat::from_rotation_x(0.35 * j2(i, 74)); let l = 0.12 + 0.2 * h2(i, 75); k.br(vec3(x, 0.02 + 0.03 * h2(i, 76), z), vec3(l, 0.012, 0.07), 0.0, q, s(Mat::WoodRough, 0xF6DFAF)); k.br(vec3(x, 0.05 + 0.03 * h2(i, 76), z) + q * vec3(l * 0.5, 0.0, 0.0), vec3(0.06, 0.012, 0.07), 0.0, q * Quat::from_rotation_z(1.0), s(Mat::WoodRough, 0xF0D49C)) } } else if k.lod == 1 { k.c(vec3(0.9, 0.0, 0.0), 1.3, 0.9, 0.03, 10, 0.0, s(Mat::WoodRough, 0xF0D8A8)) }
    k.sb(vec3(-0.02, y + 0.03, 0.0), vec3(4.5, 0.5, 0.48));
}

/// Two kitchens, one wall apart until somebody lost patience: 5 m of planks with a roof of boards, from door to door. Z along the way, origin on the walking level.
fn kitchen_bridge(k: &mut K) {
    k.jit = 0.05; let (l, w) = (5.0f32, 1.7f32); for q in [-1.0f32, 1.0] { k.b(vec3(q * 0.7, -0.2, 0.0), vec3(0.16, 0.24, l), 0.015, BIRCH_D) } let n = if k.hi() { 16 } else { 4 }; for i in 0..n { let d = l / n as f32; k.b(vec3(0.02 * j2(i, 1), -0.05, -l * 0.5 + (i as f32 + 0.5) * d), vec3(w, 0.07, d - 0.015), 0.0, TIMBER.k(0.9 + 0.2 * h2(i, 2))) }
    let zs = [-2.3f32, -0.77, 0.77, 2.3]; for q in [-1.0f32, 1.0] { for z in zs { k.b(vec3(q * 0.82, 1.12, z), vec3(0.09, 2.3, 0.09), 0.01, BIRCH) } k.b(vec3(q * 0.82, 2.28, 0.0), vec3(0.09, 0.1, l), 0.01, BIRCH); for (j, y) in [0.2f32, 0.5, 0.8].into_iter().enumerate() { k.b(vec3(q * 0.88, y, 0.0), vec3(0.03, 0.24, l - 0.1), 0.0, [BIRCH_D, TIMBER, GLAZE.mat(Mat::WoodPainted)][(j + if q > 0.0 { 1 } else { 0 }) % 3]) } k.b(vec3(q * 0.86, 1.0, 0.0), vec3(0.16, 0.05, l), 0.01, BIRCH); k.sb(vec3(q * 0.86, 0.5, 0.0), vec3(0.12, 1.1, l)); // rail
        k.at(t(q * 0.47, 2.56, 0.0) * rz(-q * 0.42), |k| { let m = if k.hi() { 4 } else { 1 }; for j in 0..m { let e = 1.14 / m as f32; k.b(vec3(-0.57 + (j as f32 + 0.5) * e, 0.012 * (j % 2) as f32, 0.0), vec3(e - 0.01, 0.04, l + 0.1), 0.0, CORAL.mat(Mat::WoodPainted).k(0.9 + 0.14 * h2(j + if q > 0.0 { 7 } else { 0 }, 3))) } }) }
    // pans hang where both cooks can reach them
    if k.lod < 2 { for (i, z) in [-1.5f32, -0.95, 0.35, 1.2].into_iter().enumerate() { let q = if i % 2 == 0 { -0.7 } else { 0.7 }; let r = 0.12 + 0.03 * (i % 3) as f32; k.at(t(q, 1.72, z) * rz(PI * 0.5), |k| k.lathe(Vec3::ZERO, &[(0.0, -0.03), (r * 0.85, -0.03), (r, 0.04), (r * 0.9, 0.04), (r * 0.78, -0.01), (0.0, -0.01)], 12, s(Mat::MetalBare, if i % 2 == 0 { 0xC77B4C } else { 0x9AA3A8 }))); k.rod(vec3(q, 1.72 + r, z), vec3(q, 2.24, z), 0.012, 6, INK) } }
    k.sb(vec3(0.0, -0.1, 0.0), vec3(w, 0.2, l)); k.sb(vec3(0.0, 2.7, 0.0), vec3(1.9, 0.25, l));
}

/// One panel of the Apprentice's Wall, 2 m, x0..x0 + 2: big bricks laid in one of six patterns. `gap` 0 = mortared.
fn bond(k: &mut K, x0: f32, kind: i32, loose: bool) {
    let (w, h, d) = (2.0f32, 1.2f32, 0.3f32); let g = if loose { 0.035 } else { 0.014 }; if !loose || k.lod == 2 { k.b(vec3(x0 + w * 0.5, h * 0.5, 0.0), vec3(w, h - 0.02, d - 0.05), 0.0, if k.lod == 2 { CLAY.k(0.97) } else { MORTAR.k(0.8) }) } if k.lod == 2 { return }
    let col = |id: i32| if h2(id, 90 + kind) > 0.8 { LIME.mat(Mat::Concrete) } else { CLAY.k(0.84 + 0.26 * h2(id, 91 + kind)) }; let mut id = 0; let mut br = |k: &mut K, cx: f32, cy: f32, sx: f32, sy: f32| { id += 1; let (a, b) = ((cx - sx * 0.5).max(0.0), (cx + sx * 0.5).min(w)); if b - a < 0.05 || loose && [9, 17, 18, 27].contains(&id) { return } let push = if loose { 0.045 * j2(id, 5) } else { 0.008 * j2(id, 5) }; k.b(vec3(x0 + (a + b) * 0.5, cy, push), vec3(b - a - g, sy - g, d), 0.0, col(id)) };
    let c = if k.hi() { 8 } else { 4 }; let ch = h / c as f32; match kind {
        0 => for r in 0..c { let o = if r % 2 == 0 { 0.25 } else { 0.0 }; for i in 0..5 { br(k, o + i as f32 * 0.5, (r as f32 + 0.5) * ch, 0.5, ch) } }, // stretchers
        1 => for r in 0..c { for i in 0..4 { br(k, 0.25 + i as f32 * 0.5, (r as f32 + 0.5) * ch, 0.5, ch) } },                                       // the one you are told not to do
        2 => for r in 0..c { let o = if r % 2 == 0 { 0.125 } else { 0.0 }; for i in 0..9 { br(k, o + i as f32 * 0.25, (r as f32 + 0.5) * ch, 0.25, ch) } }, // headers
        3 => for r in 0..3 { for i in 0..13 { br(k, (i as f32 + 0.5) * 0.1538, (r as f32 + 0.5) * 0.4, 0.1538, 0.4) } },                              // soldiers
        4 => for r in 0..3 { for i in 0..5 { let (cx, cy) = ((i as f32 + 0.5) * 0.4, (r as f32 + 0.5) * 0.4); for j in 0..3 { let o = (j as f32 - 1.0) * 0.1333; if (r + i) % 2 == 0 { br(k, cx, cy + o, 0.4, 0.1333) } else { br(k, cx + o, cy, 0.1333, 0.4) } } } }, // baskets
        _ => for r in 0..c { let o = [0.0f32, 0.12, 0.31, 0.2][r % 4]; for i in 0..5 { br(k, o + i as f32 * 0.5, (r as f32 + 0.5) * ch, 0.5, ch) } } }
}
fn bond_piece(k: &mut K, a: i32, b: i32, loose: bool) { k.jit = 0.0; k.b(vec3(0.0, -0.2, 0.0), vec3(4.0, 0.42, 0.42), 0.0, MORTAR.k(0.9)); bond(k, -2.0, a, false); bond(k, 0.0, b, loose); let n = if k.hi() { 8 } else { 1 }; for i in 0..n { let w = 4.0 / n as f32; if loose && i >= n / 2 { continue } k.b(vec3(-2.0 + (i as f32 + 0.5) * w, 1.235, 0.0), vec3(w - 0.012, 0.08, 0.38), 0.0, STEP.k(0.94 + 0.1 * h2(i, 95))) } k.sb(vec3(0.0, 0.5, 0.0), vec3(4.0, 1.5, 0.32)) }
/// The Apprentice's Wall: the pattern changes every 2 m because the pupil had to show them all.
fn bond_a(k: &mut K) { bond_piece(k, 0, 1, false) }
fn bond_b(k: &mut K) { bond_piece(k, 4, 3, false) }
/// The day the mortar ran out. The bricks only stand there; behind them somebody keeps his lunch.
fn bond_loose(k: &mut K) { bond_piece(k, 2, 5, true) }

// The Growing Trail, strictly by size. Everything fell off the same cart, whose hole grew.
/// 1: a teaspoon, 0.2 m, on the milestone where somebody honest put it. Origin on the stone.
fn teaspoon(k: &mut K) { let m = s(Mat::MetalBare, 0xE8ECEF); k.b(vec3(0.0, 0.004, 0.0), vec3(0.3, 0.008, 0.26), 0.0, CORAL.mat(Mat::Fabric)); k.at(t(0.0, 0.02, 0.0) * ry(0.6), |k| { k.at(t(0.0, 0.0, -0.075) * Mat4::from_scale(vec3(0.72, 0.4, 1.0)), |k| k.ball(Vec3::ZERO, 0.036, 12, m)); k.beam(vec3(0.0, 0.004, -0.04), vec3(0.0, 0.014, 0.1), 0.014, 0.008, 0.0, m); k.b(vec3(0.0, 0.015, 0.11), vec3(0.026, 0.008, 0.035), 0.0, m) }) }
/// 2: the kettle, 0.36 m.
fn kettle(k: &mut K) { let m = GLAZE_K; k.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.15, 0.0), (0.165, 0.03), (0.15, 0.14), (0.1, 0.2), (0.0, 0.21)], 16, m); k.pipe(&[vec3(0.13, 0.07, 0.0), vec3(0.21, 0.12, 0.0), vec3(0.25, 0.21, 0.0)], 0.03, 0.026, 8, m); k.c(vec3(0.0, 0.2, 0.0), 0.07, 0.06, 0.02, 12, 0.0, INK); k.ball(vec3(0.0, 0.235, 0.0), 0.022, 8, INK); if k.lod < 2 { k.pipe(&[vec3(-0.1, 0.17, 0.0), vec3(-0.1, 0.34, 0.0), vec3(0.1, 0.34, 0.0), vec3(0.1, 0.17, 0.0)], 0.06, 0.014, 6, INK) } k.sb(vec3(0.0, 0.11, 0.0), vec3(0.3, 0.22, 0.3)) }
const GLAZE_K: S = s(Mat::MetalPainted, 0xE0563F);
/// 3: the mantel clock, 0.62 m, stopped when it landed. Face toward -Z.
fn mantel_clock(k: &mut K) { let c = s(Mat::WoodPainted, 0xB9743F); k.b(vec3(0.0, 0.04, 0.0), vec3(0.62, 0.08, 0.26), 0.012, c.k(0.8)); let o: Vec<Vec2> = [vec2(-0.27, 0.0), vec2(0.27, 0.0)].into_iter().chain((0..=10).map(|i| { let a = i as f32 / 10.0 * PI; vec2(a.cos() * 0.21, 0.27 + a.sin() * 0.21) })).collect(); k.ex(&o, 0.2, 0.01, t(0.0, 0.08, 0.0), c); if k.lod < 2 { k.at(t(0.0, 0.35, -0.105) * rx(-PI * 0.5), |k| { k.c(Vec3::ZERO, 0.155, 0.155, 0.014, 20, 0.0, PAPER); k.ring(vec3(0.0, 0.01, 0.0), 0.16, 0.014, 20, AMBER.mat(Mat::MetalBare)) }); k.br(vec3(0.03, 0.385, -0.124), vec3(0.016, 0.1, 0.006), 0.0, Quat::from_rotation_z(0.7), INK); k.br(vec3(-0.035, 0.31, -0.124), vec3(0.014, 0.12, 0.006), 0.0, Quat::from_rotation_z(-0.5), INK); for x in [-0.2f32, 0.2] { k.b(vec3(x, 0.14, -0.105), vec3(0.04, 0.1, 0.012), 0.0, AMBER.mat(Mat::MetalBare)) } } k.sb(vec3(0.0, 0.28, 0.0), vec3(0.6, 0.56, 0.24)) }
/// 5: the wardrobe, 2.1 m, on its feet, doors open, one coat inside.
fn wardrobe(k: &mut K) {
    k.jit = 0.03; let (w, h, d) = (1.25f32, 2.0f32, 0.66f32); let q = 0.05; k.b(vec3(0.0, h * 0.5, d * 0.5 - q * 0.5), vec3(w, h, q), 0.0, WALNUT.k(0.7)); for x in [-1.0f32, 1.0] { k.b(vec3(x * (w - q) * 0.5, h * 0.5, 0.0), vec3(q, h, d), 0.012, WALNUT) } for y in [0.12f32, h - 0.03] { k.b(vec3(0.0, y, 0.0), vec3(w, 0.06, d), 0.012, WALNUT) } k.ex(&clipped(w + 0.16, 0.18, 0.08), d + 0.1, 0.02, t(0.0, h + 0.07, 0.0), WALNUT.k(1.12));
    for (x, a) in [(-1.0f32, 1.95f32), (1.0, -1.35)] { k.at(t(x * w * 0.5, 0.0, -d * 0.5) * ry(a), |k| { k.b(vec3(-x * 0.3, h * 0.5 + 0.03, -0.02), vec3(0.6, h - 0.2, 0.04), 0.012, WALNUT.k(1.16)); if k.lod < 2 { k.b(vec3(-x * 0.3, h * 0.62, -0.045), vec3(0.4, 0.95, 0.012), 0.004, if x < 0.0 { s(Mat::MetalBare, 0xDCE6EA) } else { WALNUT.k(0.9) }); k.ball(vec3(-x * 0.54, 1.0, -0.06), 0.028, 8, AMBER) } }) }
    if k.lod < 2 { k.rod(vec3(-0.58, 1.78, 0.02), vec3(0.58, 1.78, 0.02), 0.018, 6, AMBER.mat(Mat::MetalBare)); k.ex(&[vec2(-0.2, 0.0), vec2(0.24, 0.0), vec2(0.21, 0.72), vec2(0.12, 0.92), vec2(-0.12, 0.92), vec2(-0.21, 0.72)], 0.12, 0.02, t(0.24, 0.82, 0.02) * ry(0.5), GLAZE.mat(Mat::Fabric)) }
    k.sb(vec3(0.0, h * 0.5, d * 0.5 - 0.05), vec3(w, h, 0.12)); for x in [-1.0f32, 1.0] { k.sb(vec3(x * w * 0.5, h * 0.5, 0.0), vec3(0.08, h, d)) } k.sb(vec3(0.0, h + 0.04, 0.0), vec3(w, 0.12, d));
}
/// 6: the grand piano, 2.3 m, standing in the grass as if it had been asked to play. Keys toward -Z, lid propped.
fn grand_piano(k: &mut K) {
    k.jit = 0.0; let b = s(Mat::Plastic, 0x2B2F45); let n = if k.hi() { 9 } else { 4 }; let mut o = vec![vec2(-0.75, 0.75), vec2(0.75, 0.75), vec2(0.75, 0.1)]; for i in 0..=n { let u = i as f32 / n as f32; o.push(vec2(0.72 - 0.95 * u - 0.12 * (u * PI).sin(), -0.1 - 1.3 * u.powf(0.75))) } o.push(vec2(-0.75, -1.42)); let o: Vec<Vec2> = o.into_iter().rev().collect(); // seen from above: x, -z
    let flat = |y: f32| t(0.0, y, 0.0) * rx(-PI * 0.5); k.ex(&o, 0.3, 0.015, flat(0.83), b); if k.lod < 2 { let i: Vec<Vec2> = o.iter().map(|p| vec2(p.x * 0.9, (p.y + 0.3) * 0.86 - 0.36)).collect(); k.ex(&i, 0.02, 0.0, flat(0.985), s(Mat::MetalBare, 0xD9A94A)) }
    // lid
    k.at(t(-0.75, 1.0, 0.0) * rz(0.62) * t(0.75, 0.0, 0.0), |k| k.ex(&o.iter().map(|p| vec2(p.x, p.y.min(0.42))).collect::<Vec<_>>(), 0.035, 0.0, flat(0.0), b.k(1.15))); k.rod(vec3(0.62, 0.95, 0.1), vec3(0.42, 1.68, 0.1), 0.018, 6, b);
    // keyboard
    k.b(vec3(0.0, 0.76, -0.86), vec3(1.5, 0.1, 0.3), 0.012, b); for x in [-1.0f32, 1.0] { k.b(vec3(x * 0.71, 0.86, -0.86), vec3(0.09, 0.14, 0.3), 0.012, b) } k.b(vec3(0.0, 0.825, -0.88), vec3(1.32, 0.03, 0.2), 0.0, PAPER); if k.hi() { for i in 0..22 { if [2, 6].contains(&(i % 7)) { continue } k.b(vec3(-0.63 + 0.06 * i as f32, 0.848, -0.84), vec3(0.028, 0.022, 0.12), 0.0, INK) } } k.b(vec3(0.0, 1.08, -0.45), vec3(0.75, 0.26, 0.02), 0.005, b.k(1.2)); if k.lod < 2 { k.br(vec3(0.06, 1.1, -0.475), vec3(0.42, 0.28, 0.008), 0.0, Quat::from_rotation_x(0.1), PAPER) }
    for (x, z) in [(-0.6f32, -0.6f32), (0.6, -0.6), (-0.35, 1.05)] { k.c(vec3(x, 0.0, z), 0.05, 0.085, 0.7, 10, 0.01, b); if k.lod < 2 { k.ball(vec3(x, 0.05, z), 0.055, 8, AMBER.mat(Mat::MetalBare)) } }
    k.sb(vec3(0.0, 0.84, -0.4), vec3(1.5, 0.34, 1.2)); k.sb(vec3(-0.25, 0.84, 0.75), vec3(1.0, 0.3, 1.2)); k.sb(vec3(-0.6, 0.35, -0.6), vec3(0.14, 0.7, 0.14)); k.sb(vec3(0.6, 0.35, -0.6), vec3(0.14, 0.7, 0.14)); k.sb(vec3(-0.35, 0.35, 1.05), vec3(0.14, 0.7, 0.14));
}
/// 7: the cart itself, 4 m, on one wheel, its floor gone. The other wheel lies a step away.
fn cart_broken(k: &mut K) {
    k.jit = 0.05; let r = 0.62; wheel(k, vec3(-0.98, r, 0.25), r); k.at(t(1.75, 0.1, 1.1) * rz(PI * 0.5 - 0.09) * t(0.0, 0.0, 0.0), |k| wheel(k, Vec3::ZERO, r)); k.sb(vec3(1.75, 0.1, 1.1), vec3(1.2, 0.2, 1.2));
    k.rod(vec3(-1.0, r, 0.25), vec3(1.02, 0.12, 0.25), 0.05, 8, DARK);
    k.at(t(0.0, 0.46, 0.25) * rz(-0.25) * rx(-0.12), |k| {
        for (i, x) in [-0.74f32, -0.5, 0.5, 0.74].into_iter().enumerate() { k.b(vec3(x, 0.05, 0.0), vec3(0.23, 0.06, 2.6), 0.008, TIMBER.k(0.93 + 0.1 * h2(i as i32, 1))) } for (x, l, z) in [(-0.26f32, 0.7f32, -0.95f32), (0.0, 0.45, -1.07), (0.25, 0.8, -0.9), (-0.25, 0.5, 1.05), (0.02, 0.75, 0.92), (0.26, 0.4, 1.1)] { k.b(vec3(x, 0.05, z), vec3(0.23, 0.06, l), 0.0, TIMBER.k(0.97)); if k.hi() { k.br(vec3(x + 0.04, 0.02, z - z.signum() * (l * 0.5 + 0.07)), vec3(0.07, 0.03, 0.2), 0.0, Quat::from_rotation_x(0.5 * z.signum()), s(Mat::WoodRough, 0xF0D49C)) } }
        for q in [-1.0f32, 1.0] { k.b(vec3(q * 0.86, 0.25, 0.05), vec3(0.05, 0.3, 2.45), 0.01, GLAZE.mat(Mat::WoodPainted)); k.b(vec3(q * 0.62, -0.04, -0.75), vec3(0.1, 0.12, 4.0), 0.015, TIMBER_D); for z in [-1.1f32, 0.05, 1.2] { k.b(vec3(q * 0.9, 0.2, z), vec3(0.05, 0.46, 0.08), 0.008, TIMBER_D) } k.sb(vec3(q * 0.72, 0.15, 0.0), vec3(0.35, 0.4, 2.6)); }
        k.rod(vec3(-0.66, -0.02, -2.66), vec3(0.66, -0.02, -2.66), 0.035, 8, TIMBER_D); k.sb(vec3(0.0, 0.0, -2.0), vec3(1.3, 0.15, 1.4)); });
}

// ---- the square: what the tower's crew leaves around it ----
const TILE: S = s(Mat::Concrete, 0xE08A52);
const STRIPE: S = s(Mat::WoodPainted, 0xF4F1EA).tint();
const LIMEWOOD: S = s(Mat::WoodPainted, 0xF3EBD9);
/// The next ribs, lying in the order in which they go up. Row along X, each rib arches over the two bearers; the seventh place is still empty.
fn rib_row(k: &mut K) {
    k.jit = 0.04; for z in [-1.1f32, 1.1] { k.b(vec3(0.0, 0.07, z), vec3(9.8, 0.14, 0.18), 0.012, TIMBER_D) }
    for i in 0..7 { let x = -4.35 + 1.45 * i as f32; let l = 3.0 + 0.16 * i as f32; let z0 = -l * 0.5;
        if i < 6 { let n = match k.lod { 0 => 7, 1 => 4, _ => 2 }; let p = |j: usize| { let u = j as f32 / n as f32; vec3(x + 0.03 * j2(i, 5), 0.2 + (0.52 + 0.03 * i as f32) * (u * PI).sin(), z0 + l * u) }; for j in 0..n { k.beam(p(j), p(j + 1), 0.2, 0.24, 0.015, BIRCH.k(0.95 + 0.08 * h2(i, j as i32))) }
            if k.lod < 2 { for u in [0.3f32, 0.7] { k.b(vec3(x, 0.2 + 0.56 * (u * PI).sin(), z0 + l * u), vec3(0.23, 0.3, 0.07), 0.01, BLUE) } } k.sb(vec3(x, 0.38, 0.0), vec3(0.26, 0.76, l - 0.3)) }
        // tag at the butt end, for whoever climbs with the rope
        if k.lod < 2 { k.b(vec3(x, 0.2, z0 - 0.16), vec3(0.06, 0.4, 0.05), 0.0, TIMBER_D); k.b(vec3(x, 0.46, z0 - 0.19), vec3(0.34, 0.36, 0.03), 0.008, PAPER); k.text(vec3(x, 0.46, z0 - 0.207), ["1", "2", "3", "4", "5", "6", "7"][i as usize], 0.24, 0.01, BLUE) } }
}
/// The measuring rope, 12 m, stretched out once more: a knot every metre, a peg at the start, the rest of it in a coil.
fn rope_line(k: &mut K) {
    k.jit = 0.02; let n = match k.lod { 0 => 24, 1 => 12, _ => 4 }; let y = |u: f32| 0.025 + 0.006 * (u * 40.0).sin(); let p: Vec<Vec3> = (0..=n).map(|i| { let u = i as f32 / n as f32; vec3(-6.0 + 12.0 * u, y(u), 0.07 * (u * 9.0).sin()) }).collect(); k.tube(&p, &[0.026], 6, ROPE);
    if k.lod < 2 { for i in 1..12 { let u = i as f32 / 12.0; k.ball(vec3(-6.0 + 12.0 * u, 0.045, 0.07 * (u * 9.0).sin()), if i % 4 == 0 { 0.085 } else { 0.06 }, 8, if i % 4 == 0 { BLUE } else { ROPE.k(0.9) }) } for j in 0..4 { k.ring(vec3(6.4, 0.03 + 0.05 * j as f32, 0.05), 0.34 - 0.03 * j as f32, 0.028, 16, ROPE.k(0.94 + 0.04 * j as f32)) } }
    k.rod(vec3(-6.05, 0.0, 0.0), vec3(-6.12, 0.42, 0.0), 0.035, 8, TIMBER_D); k.c(vec3(-6.12, 0.36, 0.0), 0.045, 0.045, 0.09, 8, 0.0, BLUE);
}
/// A plank fresh from the steam box, pulled over the frame while it still gives. X along the plank, 3.6 m.
fn steam_frame(k: &mut K) {
    k.jit = 0.04; let hgt = |x: f32| 0.42 + 0.78 * (1.0 - (x / 1.9) * (x / 1.9)); for z in [-0.42f32, 0.42] { k.b(vec3(0.0, 0.08, z), vec3(3.9, 0.16, 0.14), 0.012, TIMBER_D) }
    for i in 0..5 { let x = -1.6 + 0.8 * i as f32; let h = hgt(x) - 0.05; for z in [-0.42f32, 0.42] { k.b(vec3(x, h * 0.5, z), vec3(0.11, h, 0.1), 0.01, TIMBER) } k.b(vec3(x, h - 0.04, 0.0), vec3(0.11, 0.09, 0.98), 0.01, TIMBER) ; if k.lod < 2 { k.b(vec3(x, h + 0.1, 0.0), vec3(0.09, 0.05, 0.6), 0.008, BLUE); for z in [-0.3f32, 0.3] { k.rod(vec3(x, h - 0.12, z), vec3(x, h + 0.2, z), 0.014, 6, INK) } } }
    let n = if k.hi() { 12 } else { 5 }; let p = |j: usize| { let x = -1.85 + 3.7 * j as f32 / n as f32; vec3(x, hgt(x) + 0.0, 0.0) }; for j in 0..n { k.beam(p(j), p(j + 1), 0.46, 0.06, 0.0, BIRCH) }
    // the box it came from: long, low, a kettle underneath, one end open
    k.b(vec3(0.1, 0.62, 1.35), vec3(3.4, 0.36, 0.4), 0.015, TIMBER); if k.lod < 2 { for x in [-1.2f32, 0.1, 1.4] { k.b(vec3(x, 0.62, 1.35), vec3(0.07, 0.4, 0.44), 0.006, INK) } k.b(vec3(1.82, 0.62, 1.35), vec3(0.02, 0.26, 0.3), 0.0, INK); k.at(t(-0.6, 0.0, 1.35), |k| { k.c(Vec3::ZERO, 0.24, 0.2, 0.34, 12, 0.01, s(Mat::MetalPainted, 0xE0563F)); k.rod(vec3(0.0, 0.34, 0.0), vec3(0.0, 0.46, 0.0), 0.05, 8, INK) }) } for x in [-1.3f32, 1.4] { k.b(vec3(x, 0.22, 1.35), vec3(0.12, 0.44, 0.36), 0.01, TIMBER_D) }
    k.sb(vec3(0.0, 0.5, 0.0), vec3(3.5, 1.0, 0.9)); k.sb(vec3(0.1, 0.4, 1.35), vec3(3.4, 0.8, 0.42));
}
/// Dinner for eight on planks and trestles. Seven plates are cream; the eighth is blue and nobody has sat there yet. X along the table, 3.4 m.
fn crew_table(k: &mut K) {
    k.jit = 0.04; for i in 0..3 { k.b(vec3(0.01 * j2(i, 3), 0.76, -0.31 + 0.31 * i as f32), vec3(3.4, 0.05, 0.3), 0.008, BIRCH.k(0.92 + 0.08 * h2(i, 4))) }
    for x in [-1.2f32, 1.2] { k.b(vec3(x, 0.7, 0.0), vec3(0.1, 0.08, 0.9), 0.008, TIMBER_D); for (w, z) in [(-0.2f32, -0.36f32), (0.2, -0.36), (-0.2, 0.36), (0.2, 0.36)] { k.beam(vec3(x + w, 0.0, z * 1.15), vec3(x, 0.7, z), 0.07, 0.06, 0.006, TIMBER_D) } }
    for z in [-0.85f32, 0.85] { k.b(vec3(0.0, 0.43, z), vec3(3.2, 0.06, 0.28), 0.008, BIRCH_D); for x in [-1.3f32, 0.0, 1.3] { for j in 0..3 { k.b(vec3(x + 0.02 * j2(j, 8), 0.065 + 0.135 * j as f32, z), vec3(0.4, 0.125, 0.24), 0.01, if (j + (x * 2.0) as i32) % 3 == 0 { LIME.mat(Mat::Concrete) } else { CLAY.k(0.9 + 0.1 * h2(j, 9)) }) } } k.sb(vec3(0.0, 0.23, z), vec3(3.2, 0.46, 0.28)) }
    if k.lod < 2 { for i in 0..8 { let (x, z) = (-1.2 + 0.8 * (i % 4) as f32, if i < 4 { -0.27 } else { 0.27 }); let c = if i == 6 { BLUE.mat(Mat::Plastic) } else { CREAM.mat(Mat::Plastic) }; k.lathe(vec3(x, 0.785, z), &[(0.0, 0.004), (0.09, 0.004), (0.125, 0.022), (0.12, 0.028), (0.08, 0.012), (0.0, 0.012)], 12, c); k.c(vec3(x + 0.22, 0.785, z * 0.72), 0.036, 0.04, 0.09, 8, 0.0, if i == 6 { BLUE } else { CORAL }) }
        k.lathe(vec3(0.0, 0.785, 0.0), &[(0.0, 0.0), (0.13, 0.0), (0.15, 0.05), (0.15, 0.17), (0.13, 0.17), (0.13, 0.1), (0.0, 0.1)], 14, INK); k.rbr(vec3(-0.85, 0.83, 0.0), vec3(0.32, 0.12, 0.14), 0.05, 2, Quat::from_rotation_y(0.3), s(Mat::Flat, 0xC98B4A)) }
    k.sb(vec3(0.0, 0.74, 0.0), vec3(3.4, 0.09, 0.95)); for x in [-1.2f32, 1.2] { k.sb(vec3(x, 0.35, 0.0), vec3(0.3, 0.7, 0.8)) }
}

// ---- the lake: the village left the water, and the first thing it built was this ----
/// Boat shed, 6 x 9 m. Origin on the floor at the land end; land door toward -Z, open water toward +Z, slipway in the middle down to 3 m under the floor.
fn boat_shed(k: &mut K) {
    k.jit = 0.05; let (w, z0, z1, sl) = (3.0f32, -2.0f32, 7.0f32, 1.15f32); let eave = 2.6f32; let rise = 1.6f32;
    // floor: the landing across, a walk on each side, the slip between them
    let n = if k.hi() { 11 } else { 1 }; for i in 0..n { let d = 2.8 / n as f32; k.b(vec3(0.0, -0.06, z0 + (i as f32 + 0.5) * d), vec3(w * 2.0, 0.12, d - if n > 1 { 0.015 } else { 0.0 }), 0.0, TIMBER.k(0.9 + 0.18 * h2(i, 21))) }
    k.sb(vec3(0.0, -0.12, z0 + 1.4), vec3(w * 2.0, 0.24, 2.8)); let sw = w - sl; for q in [-1.0f32, 1.0] { let n = if k.hi() { 16 } else { 1 }; for i in 0..n { let d = (z1 - 0.8) / n as f32; k.b(vec3(q * (sl + sw * 0.5), -0.06, 0.8 + (i as f32 + 0.5) * d), vec3(sw, 0.12, d - if n > 1 { 0.015 } else { 0.0 }), 0.0, TIMBER.k(0.9 + 0.18 * h2(i, 22 + q as i32))) } k.b(vec3(q * (sl + 0.05), -0.22, 3.9), vec3(0.12, 0.3, 6.2), 0.01, TIMBER_D); k.sb(vec3(q * (sl + sw * 0.5), -0.12, 3.9), vec3(sw, 0.24, 6.2)) }
    let (a, b) = (vec3(0.0, -0.02, 0.7), vec3(0.0, -3.0, 5.2)); let m = match k.lod { 0 => 13, 1 => 6, _ => 1 }; if m == 1 { k.beam(a, b, 2.2, 0.1, 0.0, TIMBER_D) } else { for i in 0..m { let u = (i as f32 + 0.5) / m as f32; k.br(a.lerp(b, u) - Vec3::Y * 0.05, vec3(2.2, 0.08, 0.26), 0.0, Quat::from_rotation_x(0.585), TIMBER_G.k(0.86 + 0.2 * h2(i, 24))) } for q in [-1.0f32, 1.0] { k.beam(a + vec3(q * 0.55, -0.02, 0.0), b + vec3(q * 0.55, -0.02, 0.0), 0.12, 0.12, 0.0, TIMBER_D) } } k.sramp(a, b, 2.2, 0.14);
    for z in [0.8f32, 3.9, 6.9] { for x in [-2.9f32, -1.25, 1.25, 2.9] { k.c(vec3(x, -6.0, z), 0.14, 0.13, 5.9, 8, 0.0, TIMBER_D.k(0.8)) } }
    // boards in limewash; a long opening on each side to look along the shore
    let boards = |k: &mut K, x: f32, a: f32, b: f32, y0: f32, y1: f32| { let n = if k.hi() { ((y1 - y0) / 0.22).round().max(1.0) as i32 } else { 1 }; let d = (y1 - y0) / n as f32; for i in 0..n { k.b(vec3(x + 0.012 * j2(i, 31), y0 + (i as f32 + 0.5) * d, (a + b) * 0.5), vec3(0.07, d - if n > 1 { 0.012 } else { 0.0 }, b - a), 0.0, LIMEWOOD.k(0.92 + 0.08 * h2(i, 32 + (x * 3.0) as i32))) } };
    for q in [-1.0f32, 1.0] { let x = q * w; boards(k, x, z0, z1, 0.0, 1.0); boards(k, x, z0, 1.6, 1.0, 2.0); boards(k, x, 4.4, z1, 1.0, 2.0); boards(k, x, z0, z1, 2.0, eave); k.b(vec3(x, 1.0, 3.0), vec3(0.2, 0.06, 2.9), 0.01, BIRCH); k.sb(vec3(x, 0.5, 2.5), vec3(0.12, 1.0, 9.0)); k.sb(vec3(x, 1.5, (z0 + 1.6) * 0.5), vec3(0.12, 1.0, 1.6 - z0)); k.sb(vec3(x, 1.5, 5.7), vec3(0.12, 1.0, 2.6)); k.sb(vec3(x, 2.3, 2.5), vec3(0.12, 0.6, 9.0)); for z in [z0 + 0.06, 1.6, 4.4, z1 - 0.06] { k.b(vec3(x - q * 0.08, eave * 0.5, z), vec3(0.14, eave, 0.14), 0.012, BIRCH_D) } }
    // land side: door 1.6 m wide, gable above it with the reason for the building
    for q in [-1.0f32, 1.0] { let n = if k.hi() { 11 } else { 1 }; let d = eave / n as f32; for i in 0..n { k.b(vec3(q * 1.9, (i as f32 + 0.5) * d, z0 + 0.01 * j2(i, 33)), vec3(2.2, d - if n > 1 { 0.012 } else { 0.0 }, 0.07), 0.0, LIMEWOOD.k(0.92 + 0.08 * h2(i, 34 + q as i32))) } k.sb(vec3(q * 1.9, eave * 0.5, z0), vec3(2.2, eave, 0.12)); k.b(vec3(q * 0.86, 1.2, z0 - 0.05), vec3(0.13, 2.4, 0.13), 0.012, BLUE.mat(Mat::WoodPainted)) }
    k.b(vec3(0.0, 2.46, z0 - 0.05), vec3(1.9, 0.14, 0.15), 0.012, BLUE.mat(Mat::WoodPainted)); let tri = [vec2(-w, 0.0), vec2(w, 0.0), vec2(0.0, rise)]; k.ex(&tri, 0.07, 0.0, t(0.0, eave, z0), LIMEWOOD); k.sb(vec3(0.0, eave + 0.5, z0), vec3(3.4, 1.0, 0.12)); k.sb(vec3(0.0, 2.5, z0), vec3(1.7, 0.24, 0.12));
    k.board(vec3(0.0, 2.98, z0 - 0.09), 2.9, 0.52, 0.05, s(Mat::WoodPainted, 0x2F86A6), None); k.text(vec3(0.0, 2.98, z0 - 0.12), "JUST IN CASE", 0.225, 0.012, PAPER);
    // orange pantiles on boards
    let an = (rise / w).atan(); let len = (w + 0.42) / an.cos(); let (zc, zl) = ((z0 + z1) * 0.5, z1 - z0 + 0.7); let rolls = match k.lod { 0 => 32, 1 => 14, _ => 0 };
    for q in [-1.0f32, 1.0] { k.at(t(0.0, eave + rise + 0.06, zc) * rz(-q * an) * t(q * len * 0.5, 0.0, 0.0), |k| { k.b(Vec3::ZERO, vec3(len, 0.08, zl), 0.0, TILE.k(0.94)); for i in 0..rolls { let z = -zl * 0.5 + (i as f32 + 0.5) * zl / rolls as f32; let e = 0.02 * h2(i, 41 + q as i32); k.rod(vec3(-len * 0.5, 0.045, z), vec3(len * 0.5 + e, 0.045, z), 0.062, 6, TILE.k(0.9 + 0.2 * h2(i, 42 + q as i32))) } k.sb(Vec3::ZERO, vec3(len, 0.14, zl)) }) }
    k.rod(vec3(0.0, eave + rise + 0.12, zc - zl * 0.5), vec3(0.0, eave + rise + 0.12, zc + zl * 0.5), 0.13, 10, TILE.k(1.06));
    for z in [0.8f32, 3.9, 6.9] { k.b(vec3(0.0, eave - 0.05, z), vec3(w * 2.0, 0.14, 0.12), 0.01, BIRCH_D); if k.lod < 2 { k.b(vec3(0.0, eave + rise * 0.5, z), vec3(0.1, rise, 0.1), 0.008, BIRCH_D) } }
    // oars, a ring, and a coil on the wall
    if k.lod < 2 { for i in 0..3 { let z = 4.9 + 0.35 * i as f32; k.rod(vec3(-2.82, 0.05, z), vec3(-2.9, 2.3, z), 0.024, 6, BIRCH); k.b(vec3(-2.9, 2.2, z), vec3(0.03, 0.55, 0.15), 0.01, BLUE) } k.at(t(2.88, 1.5, 0.4) * rz(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.32, 0.07, 18, PAPER); for i in 0..4 { let a = i as f32 * PI * 0.5 + 0.4; k.ball(vec3(a.cos() * 0.32, 0.0, a.sin() * 0.32), 0.085, 8, CORAL) } }) }
}
/// Bathing hut on wheels, striped in the tint. Door toward -Z with three steps, floor 0.62 m up, one bench inside.
fn bathing_hut(k: &mut K) {
    k.jit = 0.03; let (w, d, f, h) = (1.1f32, 1.25f32, 0.62f32, 2.1f32); k.b(vec3(0.0, f - 0.05, 0.0), vec3(w * 2.0, 0.1, d * 2.0), 0.01, TIMBER); k.sb(vec3(0.0, f - 0.08, 0.0), vec3(w * 2.0, 0.16, d * 2.0));
    for z in [-0.75f32, 0.75] { k.rod(vec3(-w - 0.12, 0.42, z), vec3(w + 0.12, 0.42, z), 0.045, 8, INK); for q in [-1.0f32, 1.0] { k.at(t(q * (w + 0.1), 0.42, z) * rz(PI * 0.5), |k| { if k.lod == 2 { k.c(vec3(0.0, -0.03, 0.0), 0.42, 0.42, 0.06, 10, 0.0, TIMBER_D) } else { k.ring(Vec3::ZERO, 0.38, 0.045, 18, INK); k.c(vec3(0.0, -0.06, 0.0), 0.08, 0.08, 0.12, 10, 0.0, STRIPE); for i in 0..4 { let a = i as f32 * PI * 0.25; k.beam(vec3(-a.cos() * 0.37, 0.0, -a.sin() * 0.37), vec3(a.cos() * 0.37, 0.0, a.sin() * 0.37), 0.045, 0.04, 0.0, STRIPE) } } }) } }
    let col = |i: i32| if i % 2 == 0 { STRIPE } else { LIMEWOOD }; let n = if k.lod == 2 { 1 } else { 7 };
    for q in [-1.0f32, 1.0] { for i in 0..n { let e = d * 2.0 / n as f32; k.b(vec3(q * w, f + h * 0.5, -d + (i as f32 + 0.5) * e), vec3(0.06, h, e - 0.006), 0.0, col(i)) } k.sb(vec3(q * w, f + h * 0.5, 0.0), vec3(0.1, h, d * 2.0)) } for i in 0..n { let e = w * 2.0 / n as f32; k.b(vec3(-w + (i as f32 + 0.5) * e, f + h * 0.5, d), vec3(e - 0.006, h, 0.06), 0.0, col(i)) } k.sb(vec3(0.0, f + h * 0.5, d), vec3(w * 2.0, h, 0.1));
    for q in [-1.0f32, 1.0] { k.b(vec3(q * 0.83, f + h * 0.5, -d), vec3(0.54, h, 0.06), 0.0, STRIPE); k.sb(vec3(q * 0.83, f + h * 0.5, -d), vec3(0.54, h, 0.1)); k.b(vec3(q * 0.59, f + 0.99, -d - 0.02), vec3(0.08, 1.98, 0.09), 0.008, PAPER.mat(Mat::WoodPainted)) } k.b(vec3(0.0, f + 2.04, -d - 0.02), vec3(1.26, 0.1, 0.09), 0.008, PAPER.mat(Mat::WoodPainted));
    let (r, tri) = (0.62f32, [vec2(-w, 0.0), vec2(w, 0.0), vec2(0.0, 0.62)]); for z in [-d, d] { k.ex(&tri, 0.06, 0.0, t(0.0, f + h, z), LIMEWOOD) } let an = (r / w).atan(); let len = (w + 0.22) / an.cos(); for q in [-1.0f32, 1.0] { k.at(t(0.0, f + h + r + 0.04, 0.0) * rz(-q * an) * t(q * len * 0.5, 0.0, 0.0), |k| { k.b(Vec3::ZERO, vec3(len, 0.06, d * 2.0 + 0.4), 0.0, TILE); if k.hi() { for i in 0..9 { k.rod(vec3(-len * 0.5, 0.03, -d - 0.12 + 0.34 * i as f32), vec3(len * 0.5, 0.03, -d - 0.12 + 0.34 * i as f32), 0.045, 6, TILE.k(0.92 + 0.16 * h2(i, 51))) } } k.sb(Vec3::ZERO, vec3(len, 0.1, d * 2.0 + 0.4)) }) }
    k.at(t(0.56, f, -d - 0.05) * ry(-1.9), |k| { k.b(vec3(-0.52, 0.98, 0.0), vec3(1.0, 1.9, 0.045), 0.01, STRIPE); if k.lod < 2 { k.ball(vec3(-0.92, 0.95, -0.05), 0.035, 8, AMBER); for y in [0.4f32, 1.55] { k.b(vec3(-0.5, y, -0.03), vec3(0.9, 0.09, 0.02), 0.0, LIMEWOOD) } } });
    for i in 0..3 { let y = f - 0.16 * (i + 1) as f32; k.b(vec3(0.0, y, -d - 0.16 - 0.26 * i as f32), vec3(1.05, 0.05, 0.27), 0.008, TIMBER) } for q in [-1.0f32, 1.0] { k.beam(vec3(q * 0.5, f - 0.1, -d), vec3(q * 0.5, 0.0, -d - 0.92), 0.05, 0.16, 0.0, TIMBER_D) } k.sramp(vec3(0.0, f, -d + 0.02), vec3(0.0, -0.05, -d - 1.0), 1.05, 0.12);
    k.b(vec3(0.0, f + 0.44, d - 0.24), vec3(w * 2.0 - 0.1, 0.05, 0.4), 0.008, BIRCH); if k.lod < 2 { k.b(vec3(w - 0.08, f + 1.45, 0.1), vec3(0.03, 0.06, 0.5), 0.0, BIRCH_D); k.b(vec3(w - 0.11, f + 1.08, 0.0), vec3(0.035, 0.72, 0.36), 0.01, STRIPE.mat(Mat::Fabric)) }
}

// ---- the post office: seven neat pigeonholes and one that has given up ----
fn letter(k: &mut K, c: Vec3, q: Quat, i: i32) { let p = [PAPER, s(Mat::Flat, 0xE8D3A6), s(Mat::Flat, 0xF7D9CC)][(h2(i, 61) * 2.99) as usize]; k.br(c, vec3(0.23, 0.012, 0.15), 0.0, q, p.k(0.94 + 0.08 * h2(i, 62))); if k.hi() { k.br(c + q * vec3(0.08, 0.008, -0.045), vec3(0.04, 0.004, 0.05), 0.0, q, if i % 3 == 0 { CORAL.mat(Mat::Flat) } else { BLUE }) } }
/// Four by two pigeonholes on a stand, 2.2 m wide, open toward -Z.
fn letter_rack(k: &mut K) {
    k.jit = 0.03; let (w, cw, ch, d) = (2.2f32, 0.55f32, 0.5f32, 0.42f32); let y0 = 0.85; k.b(vec3(0.0, y0 + ch, d * 0.5 - 0.02), vec3(w, ch * 2.0 + 0.06, 0.03), 0.0, WALNUT.k(0.7)); for i in 0..3 { k.b(vec3(0.0, y0 + ch * i as f32, 0.0), vec3(w + 0.06, 0.045, d), 0.008, WALNUT) } for i in 0..5 { k.b(vec3(-w * 0.5 + cw * i as f32, y0 + ch, 0.0), vec3(0.04, ch * 2.0, d), 0.006, WALNUT) } k.b(vec3(0.0, y0 * 0.5, 0.02), vec3(w - 0.06, y0, d - 0.08), 0.012, WALNUT.k(0.88)); k.ex(&clipped(w + 0.16, 0.16, 0.07), d + 0.08, 0.015, t(0.0, y0 + ch * 2.0 + 0.09, 0.0), WALNUT.k(1.12));
    if k.lod < 2 { for n in 0..8 { let (c, r) = (n % 4, n / 4); let x = -w * 0.5 + cw * (c as f32 + 0.5); let y = y0 + ch * (1 - r) as f32; let x = -x; // read from -Z: 1 stands on the left
            k.b(vec3(x, y + 0.0, -d * 0.5 - 0.006), vec3(0.16, 0.1, 0.012), 0.0, PAPER); k.text(vec3(x, y, -d * 0.5 - 0.016), ["1", "2", "3", "4", "5", "6", "7", "8"][n as usize], 0.075, 0.006, INK);
            let m = if n == 7 { if k.hi() { 15 } else { 8 } } else { 1 + n % 2 }; for i in 0..m { let j = n * 20 + i; if n == 7 { letter(k, vec3(x + 0.1 * j2(j, 3), y + 0.05 + 0.4 * i as f32 / m as f32, -0.09 - 0.1 * h2(j, 4)), Quat::from_rotation_y(0.5 * j2(j, 5)) * Quat::from_rotation_x(0.25 * j2(j, 6)), j) } else { letter(k, vec3(x, y + 0.035 + 0.014 * i as f32, -0.06), Quat::from_rotation_y(0.1 * j2(j, 5)), j) } } } }
    k.sb(vec3(0.0, 1.0, 0.0), vec3(w, 2.0, d));
}
/// What no longer fits: letters for number 8 in a slide on the floor.
fn letter_heap(k: &mut K) {
    k.jit = 0.02; let n = match k.lod { 0 => 44, 1 => 16, _ => 0 }; k.lathe(Vec3::ZERO, &[(0.62, 0.0), (0.4, 0.13), (0.18, 0.27), (0.0, 0.32)], 9, PAPER.k(0.9)); for i in 0..n { let r = 0.75 * h2(i, 71).sqrt(); let a = h2(i, 72) * TAU; let y = 0.03 + (0.34 * (1.0 - r / 0.62)).max(0.0); let slope = if r < 0.62 { 0.45 } else { 0.0 }; letter(k, vec3(a.cos() * r, y, a.sin() * r), Quat::from_rotation_y(-a) * Quat::from_rotation_z(-slope) * Quat::from_rotation_y(h2(i, 73) * 3.0), i) } k.sb(vec3(0.0, 0.1, 0.0), vec3(0.8, 0.2, 0.8));
}
/// Standing sign with an envelope as big as a door. Front -Z.
fn post_sign(k: &mut K) {
    k.jit = 0.02; for x in [-0.8f32, 0.8] { k.b(vec3(x, 1.1, 0.03), vec3(0.1, 2.2, 0.1), 0.012, TIMBER_D) } let f = -0.05; k.b(vec3(0.0, 1.55, 0.0), vec3(1.9, 1.2, 0.07), 0.012, PAPER.mat(Mat::WoodPainted)); let ln = |k: &mut K, p: &[Vec2]| k.line(p, 0.05, 0.012, t(0.0, 1.55, f) * ry(PI), INK.mat(Mat::Flat)); ln(k, &[vec2(-0.9, 0.56), vec2(0.0, -0.08), vec2(0.9, 0.56)]);
    if k.lod < 2 { ln(k, &[vec2(-0.9, -0.55), vec2(-0.9, 0.55), vec2(0.9, 0.55), vec2(0.9, -0.55), vec2(-0.9, -0.55)]); k.b(vec3(-0.68, 1.95, f - 0.02), vec3(0.26, 0.3, 0.015), 0.0, CORAL.mat(Mat::Flat)); k.text(vec3(0.0, 1.2, f - 0.01), "POST", 0.27, 0.014, BLUE) } k.sb(vec3(0.0, 1.55, 0.0), vec3(1.9, 1.2, 0.1)); for x in [-0.8f32, 0.8] { k.sb(vec3(x, 0.5, 0.03), vec3(0.12, 1.0, 0.12)) }
}

// ---- moving day: number 4 carried everything out so that it would not get white ----
/// A floor of the house drawn on the lawn with pegs and string, 10 x 15 m, street side toward -X. Gaps where the doors are.
/// `split`: where the wall between the two rooms stands (z). Chalk on the ground closes every room, a gap is a door: the plan has to read from the air.
fn plan_lines(k: &mut K, split: f32, front: bool) {
    k.jit = 0.02; let (w, l) = (5.0f32, 7.5f32); let y = 0.4; let door = if front { 0.75 } else { 0.0 };
    let mut runs = vec![(vec2(-w, l), vec2(w, l)), (vec2(w, l), vec2(w, -l)), (vec2(w, -l), vec2(-w, -l)), (vec2(-w, split), vec2(-3.2, split)), (vec2(-1.8, split), vec2(w, split))];
    if front { runs.extend([(vec2(-w, -l), vec2(-w, -door)), (vec2(-w, door), vec2(-w, l))]) } else { runs.push((vec2(-w, -l), vec2(-w, l))) }
    for (a, b) in runs { let d = (b - a).abs(); let c = (a + b) * 0.5; k.b(vec3(c.x, 0.02, c.y), vec3(d.x + 0.24, 0.05, d.y + 0.24), 0.0, PAPER);
        let (a, b) = (vec3(a.x, y, a.y), vec3(b.x, y, b.y)); let m = (a + b) * 0.5 - Vec3::Y * 0.05; k.rod(a, m, 0.02, 4, PAPER); k.rod(m, b, 0.02, 4, PAPER); for c in [a, b] { k.b(vec3(c.x, 0.24, c.z), vec3(0.06, 0.52, 0.06), 0.006, TIMBER); if k.lod < 2 { k.b(vec3(c.x, 0.47, c.z), vec3(0.066, 0.08, 0.066), 0.0, BLUE) } } }
}
fn string_plan(k: &mut K) { plan_lines(k, -2.5, true) }
fn string_plan_up(k: &mut K) { plan_lines(k, 2.5, false) }
/// A window without a wall: two poles, a rail, two curtains. Front -Z, 2 m wide.
fn curtain(k: &mut K) {
    k.jit = 0.02; for x in [-1.0f32, 1.0] { k.rod(vec3(x, 0.0, 0.0), vec3(x, 2.2, 0.0), 0.028, 8, BIRCH_D); k.sb(vec3(x, 1.1, 0.0), vec3(0.08, 2.2, 0.08)); if k.lod < 2 { k.ball(vec3(x * 1.08, 2.14, 0.0), 0.05, 8, AMBER) } } k.rod(vec3(-1.08, 2.14, 0.0), vec3(1.08, 2.14, 0.0), 0.02, 6, AMBER);
    let c = s(Mat::Fabric, 0xF6F1E6).tint(); for q in [-1.0f32, 1.0] { if k.lod == 2 { k.b(vec3(q * 0.58, 1.24, 0.0), vec3(0.76, 1.76, 0.04), 0.0, c); continue } let n = if k.hi() { 22 } else { 9 }; let m = grid(&lin(0.0, 1.0, n), &lin(0.0, 1.0, if k.hi() { 4 } else { 1 }), 60.0, |u, v| { let x = 0.17 + 0.79 * u; vec3(q * x + 0.03 * v * q, 2.12 - 1.76 * v, (u * 19.0).sin() * (0.035 + 0.03 * v) + 0.05 * v * (u * 3.0 + q).sin()) }); k.put(two_sided(m), c) }
}
fn lawn_sign(k: &mut K) { k.jit = 0.02; k.b(vec3(0.0, 0.6, 0.03), vec3(0.08, 1.2, 0.07), 0.01, TIMBER_D); let o = [vec2(-0.8, -0.19), vec2(0.55, -0.19), vec2(0.86, 0.0), vec2(0.55, 0.19), vec2(-0.8, 0.19)]; k.ex(&o, 0.05, 0.008, t(0.0, 1.1, -0.02), PAPER.mat(Mat::WoodPainted)); k.text(vec3(0.08, 1.1, -0.052), "UPSTAIRS", 0.17, 0.01, BLUE); k.sb(vec3(0.0, 0.6, 0.0), vec3(0.12, 1.2, 0.12)) }

// ---- one thing before each door that says who lives there ----
/// Number 1 watches the tower grow. Brass, looks up toward -Z.
fn spyglass(k: &mut K) {
    k.jit = 0.02; for i in 0..3 { let a = i as f32 * TAU / 3.0 + 0.5; k.beam(vec3(a.sin() * 0.48, 0.0, a.cos() * 0.48), vec3(a.sin() * 0.06, 1.12, a.cos() * 0.06), 0.045, 0.045, 0.005, WALNUT) } k.c(vec3(0.0, 1.08, 0.0), 0.08, 0.06, 0.12, 10, 0.006, INK); let br = AMBER.mat(Mat::MetalBare);
    k.at(t(0.0, 1.27, 0.0) * rx(0.42), |k| { k.rod(vec3(0.0, 0.0, 0.55), vec3(0.0, 0.0, -0.15), 0.05, 12, br.k(0.9)); k.rod(vec3(0.0, 0.0, -0.1), vec3(0.0, 0.0, -0.75), 0.07, 14, WALNUT); if k.lod < 2 { for (z, r) in [(-0.12f32, 0.076f32), (-0.73, 0.082), (0.52, 0.062)] { k.rod(vec3(0.0, 0.0, z + 0.03), vec3(0.0, 0.0, z - 0.03), r, 14, br) } k.rod(vec3(0.0, 0.0, -0.755), vec3(0.0, 0.0, -0.765), 0.06, 12, GLASS_D.mat(Mat::Plastic)) } }); k.sb(vec3(0.0, 0.65, 0.0), vec3(0.4, 1.3, 0.4));
}
/// Number 5 got everything the wrong way up and planted beans in it.
fn table_up(k: &mut K) {
    k.jit = 0.03; let w = s(Mat::WoodPainted, 0x6E9A4A); k.b(vec3(0.0, 0.04, 0.0), vec3(1.7, 0.07, 1.0), 0.012, w); k.b(vec3(0.0, 0.1, 0.0), vec3(1.5, 0.1, 0.8), 0.0, s(Mat::Flat, 0x7A5638)); let legs = [(-0.75f32, -0.4f32), (0.75, -0.4), (0.75, 0.4), (-0.75, 0.4)]; for (x, z) in legs { k.b(vec3(x, 0.5, z), vec3(0.08, 0.86, 0.08), 0.008, w.k(1.1)) } for i in 0..4 { let (a, b) = (legs[i], legs[(i + 1) % 4]); for y in [0.5f32, 0.86] { k.rod(vec3(a.0, y, a.1), vec3(b.0, y, b.1), 0.01, 4, ROPE) } }
    let g = s(Mat::Flat, 0x5FA046); let n = match k.lod { 0 => 46, 1 => 18, _ => 8 }; for i in 0..n { let e = (i % 4) as usize; let (a, b) = (legs[e], legs[(e + 1) % 4]); let u = h2(i, 81); let y = 0.16 + 0.85 * h2(i, 82); let c = vec3(lerp(a.0, b.0, u) + 0.05 * j2(i, 83), y, lerp(a.1, b.1, u) + 0.05 * j2(i, 84)); let z = if k.lod == 0 { 0.15 } else { 0.24 }; k.br(c, vec3(z, 0.012, z * 0.8), 0.0, Quat::from_rotation_y(h2(i, 85) * 6.0) * Quat::from_rotation_x(0.6 + 0.5 * h2(i, 86)), g.k(0.85 + 0.35 * h2(i, 87))); if k.hi() && i % 5 == 0 { k.ball(c + vec3(0.03, 0.05, 0.0), 0.03, 6, CORAL.mat(Mat::Flat)) } } k.sb(vec3(0.0, 0.3, 0.0), vec3(1.7, 0.6, 1.0));
}
fn menu(k: &mut K, a: &str, b: &str, c: S) { k.jit = 0.02; for q in [-1.0f32, 1.0] { k.at(t(0.0, 0.0, 0.0) * ry(if q > 0.0 { PI } else { 0.0 }) * t(0.0, 0.56, -0.2) * rx(-0.27), |k| { k.b(Vec3::ZERO, vec3(0.78, 1.12, 0.045), 0.01, c); k.b(vec3(0.0, 0.04, -0.02), vec3(0.66, 0.9, 0.02), 0.0, s(Mat::Flat, 0x2D3A4E)); k.text(vec3(0.0, 0.22, -0.034), a, 0.17, 0.008, PAPER); k.text(vec3(0.0, -0.12, -0.034), b, 0.076, 0.008, PAPER) }) } k.sb(vec3(0.0, 0.5, 0.0), vec3(0.78, 1.0, 0.4)) }
/// Two cooks, one street.
fn menu_6(k: &mut K) { menu(k, "SOUP", "AS ALWAYS", s(Mat::WoodPainted, 0x8A4F78)) }
fn menu_7(k: &mut K) { menu(k, "SOUP", "WITH SALT", s(Mat::WoodPainted, 0x59B3AE)) }

// ---- the Balance: two stone wagons on one rope. What goes down pulls up what goes up; nobody needs an engine.
/// Horizontal length and rise of the track. The foot of the line is the origin, it climbs toward -Z.
const RUN: f32 = 46.0;
const RISE: f32 = 20.4;
const RAIL: S = s(Mat::MetalBare, 0x8C97A3);
const NAVY: S = s(Mat::MetalPainted, 0x33456E);
const AMBER_P: S = s(Mat::MetalPainted, 0xF0A92E);
const PALE: S = s(Mat::Concrete, 0xE9E0CC);
/// Two tracks (x = -1.9 and 1.9), a stair beside them, trestles on the benches and one lying wheel at the head that joins both ropes.
fn balance_track(k: &mut K) {
    k.jit = 0.04; let y = |z: f32| -z / RUN * RISE; let p = |x: f32, z: f32, up: f32| vec3(x, y(z) + up, z); let far = -RUN;
    for x in [-1.9f32, 1.9] {
        for q in [-0.72f32, 0.72] { k.beam(p(x + q, 0.8, 0.27), p(x + q, far + 1.6, 0.27), 0.08, 0.14, 0.0, RAIL); k.beam(p(x + q, 0.8, 0.0), p(x + q, far, 0.0), 0.26, 0.3, 0.0, TIMBER_D) }
        // the rope runs the whole way over its rollers: the wagons change places (pal_living)
        let from = -4.6f32; k.rod(p(x, from, 0.75), p(x, far - 0.6, 0.62), 0.035, 6, DARK);
        if k.lod < 2 { let mut z = from - 4.0; while z > far + 2.0 { k.b(p(x, z, 0.34), vec3(0.34, 0.1, 0.16), 0.0, TIMBER_D); k.c(p(x, z, 0.4), 0.07, 0.07, 0.16, 8, 0.0, AMBER_P); z -= 6.0 } }
    }
    if k.lod < 2 { let n = if k.hi() { 40 } else { 14 }; for i in 0..n { let z = -(i as f32 + 0.5) / n as f32 * RUN; for x in [-1.9f32, 1.9] { k.b(p(x, z, 0.16), vec3(2.3 + 0.12 * j2(i, 3), 0.13, 0.26), 0.012, TIMBER.k(0.86 + 0.16 * h2(i, 4))) } } }
    // stair on the right: planks on two stringers, a rail on the outside
    for x in [3.75f32, 5.25] { k.beam(p(x, 0.6, -0.02), p(x, far, -0.02), 0.14, 0.32, 0.0, TIMBER_D) }
    let n = match k.lod { 0 => 76, 1 => 30, _ => 0 }; for i in 0..n { let z = -(i as f32 + 0.5) / n as f32 * RUN; k.b(p(4.5, z, 0.16), vec3(1.62, 0.06, 0.4), 0.0, BIRCH_D.k(0.92 + 0.12 * h2(i, 9))) }
    k.beam(p(5.32, 0.4, 1.12), p(5.32, far, 1.12), 0.09, 0.1, 0.0, BIRCH); if k.lod < 2 { for i in 0..=10 { let z = -(i as f32) / 10.0 * RUN; k.b(p(5.32, z, 0.6), vec3(0.09, 1.1, 0.09), 0.0, BIRCH_D) } }
    // trestles: a sill under both tracks and the stair, raking legs into the bench below
    for i in 0..8 { let z = -3.0 - i as f32 * 5.7; k.beam(p(-3.2, z, -0.3), p(5.5, z, -0.3), 0.3, 0.3, 0.02, TIMBER); for (x, dx) in [(-2.9f32, -0.5f32), (0.0, 0.0), (3.0, 0.0), (5.2, 0.5)] { k.beam(p(x, z, -0.4), p(x + dx, z, -6.0), 0.28, 0.28, 0.02, TIMBER) } if k.lod < 2 { k.beam(p(-2.9, z, -0.6), p(3.0, z, -3.4), 0.1, 0.2, 0.0, TIMBER_D); k.beam(p(3.0, z, -0.6), p(-2.9, z, -3.4), 0.1, 0.2, 0.0, TIMBER_D) } }
    // head: the lying wheel in an amber frame, a shed roof over it, and the sentence everybody reads from the road
    let c = p(0.0, far - 0.6, 0.62); let tilt = rx((RISE / RUN).atan());
    k.at(t(c.x, c.y, c.z) * tilt, |k| { k.ring(Vec3::ZERO, 1.9, 0.13, 28, AMBER_P); k.c(vec3(0.0, -0.3, 0.0), 0.26, 0.26, 0.6, 12, 0.02, DARK); for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.rod(Vec3::ZERO, vec3(a.cos() * 1.85, 0.0, a.sin() * 1.85), 0.06, 6, AMBER_P) } });
    let g = RISE + 0.1; for x in [-3.0f32, 3.0] { for z in [far + 1.3, far - 3.2] { k.b(vec3(x, g + 1.0, z), vec3(0.34, 6.0, 0.34), 0.03, TIMBER) } k.beam(vec3(x, g + 4.0, far + 1.9), vec3(x, g + 4.0, far - 3.8), 0.3, 0.34, 0.02, TIMBER_D) }
    for q in [-1.0f32, 1.0] { k.br(vec3(q * 1.78, g + 4.72, far - 0.95), vec3(3.95, 0.12, 6.0), 0.0, Quat::from_rotation_z(-q * 0.36), TILE) } k.beam(vec3(0.0, g + 5.44, far + 2.2), vec3(0.0, g + 5.44, far - 4.1), 0.3, 0.16, 0.0, TILE.k(0.9));
    let zf = far + 1.55; k.b(vec3(0.0, g + 4.1, far + 1.3), vec3(6.3, 0.34, 0.34), 0.03, TIMBER);
    k.at(t(0.0, g + 3.45, zf) * ry(PI), |k| { k.board(Vec3::ZERO, 5.0, 1.05, 0.1, s(Mat::MetalPainted, 0xF6F1E4), Some(NAVY)); k.text(vec3(0.0, 0.02, -0.06), "ONE UP - ONE DOWN", 0.33, 0.03, NAVY) });
    // walkable as one slope: two tracks and the stair; the roof and its posts stop shots
    k.sramp(vec3(1.05, y(1.0) + 0.24, 1.0), vec3(1.05, RISE + 0.2, far), 8.9, 0.5);
    // between the benches and the underside of the track: closed wherever that gets lower than a body, open where one can walk through
    for (a, b) in [(-0.2f32, 4.8f32), (28.4, 32.6), (35.4, 41.6), (45.0, RUN)] { let n = ((b - a) / 0.8).ceil(); let w = (b - a) / n; for i in 0..n as i32 { let z = -(a + (i as f32 + 0.5) * w); k.sb(vec3(1.05, y(z + w * 0.5) - 2.05, z), vec3(8.9, 3.2, w + 0.02)) } } k.sb(vec3(1.05, RISE - 2.2, far - 2.0), vec3(8.9, 3.6, 4.2)); k.sb(vec3(1.05, RISE - 0.1, far - 2.0), vec3(8.9, 0.5, 4.2));
    // the trestles that stand in the open: whoever walks or parks under the track meets their legs, and at the lowest one the braces too
    for i in [1, 2, 3, 4, 7] { let z = -3.0 - i as f32 * 5.7;
        for (x, dx) in [(-2.9f32, -0.5f32), (0.0, 0.0), (3.0, 0.0), (5.2, 0.5)] { k.sbr(p(x + dx * 0.5, z, -3.2), vec3(0.28, 5.6, 0.28), Quat::from_rotation_z((dx / 5.6).atan())) }
        if i == 1 { for q in [-1.0f32, 1.0] { k.sbr(p(0.05, z, -2.0), vec3(6.5, 0.2, 0.1), Quat::from_rotation_z(q * (2.8f32 / 5.9).atan())) } } }
    for x in [-3.0f32, 3.0] { for z in [far + 1.3, far - 3.2] { k.sb(vec3(x, g + 2.0, z), vec3(0.34, 4.0, 0.34)) } } for q in [-1.0f32, 1.0] { k.sbr(vec3(q * 1.78, g + 4.72, far - 0.95), vec3(3.95, 0.16, 6.0), Quat::from_rotation_z(-q * 0.36)) }
    // platform at the head, level with the rim
    for i in 0..(if k.hi() { 14 } else { 1 }) { let m = if k.hi() { 14.0 } else { 1.0 }; let w = 8.9 / m; k.b(vec3(-3.4 + (i as f32 + 0.5) * w, RISE + 0.09, far - 2.05), vec3(w - 0.02, 0.1, 4.1), 0.0, BIRCH_D.k(0.92 + 0.1 * h2(i, 21))) }
}
/// Origin on the track's line between the wheels; the deck is level, uphill is -Z.
fn balance_wagon(k: &mut K) {
    k.jit = 0.03; let m = RISE / RUN; let turn = ry(PI * 0.5);
    let side = [vec2(-1.75, -1.75 * m + 0.62), vec2(1.75, 1.75 * m + 0.62), vec2(1.75, 1.52), vec2(-1.75, 1.52)];
    for x in [-0.98f32, 0.98] { k.ex(&side, 0.12, 0.02, t(x, 0.0, 0.0) * turn, AMBER_P); if k.lod < 2 { for z in [-0.9f32, 0.9] { k.b(vec3(x * 1.07, 1.3, z), vec3(0.05, 0.3, 0.7), 0.01, NAVY) } } }
    for z in [-1.25f32, 1.25] { let y = -z * m + 0.62; k.rod(vec3(-1.0, y, z), vec3(1.0, y, z), 0.05, 8, DARK); for x in [-0.72f32, 0.72] { k.at(t(x, y, z) * rz(PI * 0.5), |k| { k.c(vec3(0.0, -0.06, 0.0), 0.3, 0.3, 0.12, 18, 0.015, RAIL); k.c(vec3(0.0, -0.1, 0.0), 0.11, 0.11, 0.2, 10, 0.0, AMBER_P) }) } }
    let n = if k.hi() { 9 } else { 1 }; for i in 0..n { let w = 3.7 / n as f32; k.b(vec3(0.0, 1.57, -1.85 + (i as f32 + 0.5) * w), vec3(2.3, 0.1, w - 0.015), 0.01, TIMBER.k(0.9 + 0.14 * h2(i, 31))) }
    k.b(vec3(0.0, 1.82, 1.82), vec3(2.3, 0.42, 0.1), 0.02, AMBER_P); if k.lod < 2 { for x in [-1.05f32, 1.05] { k.b(vec3(x, 1.82, 0.0), vec3(0.08, 0.1, 3.6), 0.0, AMBER_P); for z in [-1.7f32, 0.0] { k.b(vec3(x, 1.72, z), vec3(0.08, 0.24, 0.08), 0.0, DARK) } } }
    k.rod(vec3(0.0, 1.0 + 1.75 * m - 0.3, -1.75), vec3(0.0, 2.6 * m + 0.75, -2.6), 0.04, 6, DARK);
    k.sb(vec3(0.0, 1.2, 0.0), vec3(2.3, 0.84, 3.7)); k.sb(vec3(0.0, 1.82, 1.82), vec3(2.3, 0.42, 0.12));
}
/// Stone 112, cut and numbered, saw lines still on it.
fn cut_block(k: &mut K) {
    k.jit = 0.03; k.b(vec3(0.0, 0.6, 0.0), vec3(1.7, 1.2, 2.3), 0.035, PALE); if k.hi() { for i in 0..7 { k.b(vec3(0.0, 0.14 + i as f32 * 0.155, 0.0), vec3(1.712, 0.014, 2.312), 0.0, PALE.k(0.84)) } }
    k.text(vec3(0.0, 0.6, -1.16), "112", 0.6, 0.012, BLUE); k.at(ry(PI * 0.5), |k| k.text(vec3(0.0, 0.6, -0.86), "112", 0.6, 0.012, BLUE)); k.at(ry(-PI * 0.5), |k| k.text(vec3(0.0, 0.6, -0.86), "112", 0.6, 0.012, BLUE)); k.sb(vec3(0.0, 0.6, 0.0), vec3(1.7, 1.2, 2.3));
}

// ---- cover that belongs here: what a village on the move and a stone pit leave lying about. All of it 1.25 to 1.4 m high, so it hides a crouching player and can be jumped.
const TURF: S = s(Mat::Flat, 0x6E9A4A);
const PEAT: S = s(Mat::Flat, 0x5B4334);
/// Dry stone, 2.5 m along X, 1.25 m high; the foot goes 0.4 m into the ground for slopes.
fn wall_dry(k: &mut K) {
    k.jit = 0.05; let top = 1.08; k.b(vec3(0.0, (top - 0.4) * 0.5, 0.0), vec3(2.5, top + 0.4, 0.4), 0.0, MORTAR.k(0.72)); k.sb(vec3(0.0, 0.42, 0.0), vec3(2.5, 1.66, 0.5));
    if k.lod == 2 { k.b(vec3(0.0, 1.16, 0.0), vec3(2.5, 0.18, 0.46), 0.0, STEP); return }
    let rows = if k.hi() { 6 } else { 3 }; let h = (top + 0.1) / rows as f32; for r in 0..rows { let mut x = -1.25; let mut i = 0; while x < 1.24 { let w = (0.3 + 0.3 * h2(r * 17 + i, 91)).min(1.25 - x); let w = if 1.25 - x - w < 0.16 { 1.25 - x } else { w }; let tone = [MORTAR, STEP, PALE.k(0.92), MORTAR.k(0.88)][(h2(r, i + 60) * 3.99) as usize];
        k.b(vec3(x + w * 0.5, -0.1 + (r as f32 + 0.5) * h, 0.0), vec3(w - 0.025, h - 0.02, 0.47 + 0.05 * h2(i, r + 70)), 0.018, tone.k(0.93 + 0.12 * h2(i + 5, r))); x += w; i += 1 } }
    let n = if k.hi() { 11 } else { 5 }; for i in 0..n { let w = 2.5 / n as f32; k.br(vec3(-1.25 + (i as f32 + 0.5) * w, 1.17, 0.0), vec3(w - 0.02, 0.17 + 0.05 * h2(i, 77), 0.44), 0.02, Quat::from_rotation_z(0.12 * j2(i, 78)), STEP.k(0.9 + 0.12 * h2(i, 79))) }
}
/// Sawn stone with the number of the house it is for, readable from both ends and both sides.
fn stone(k: &mut K, n: &str) {
    k.jit = 0.03; k.b(vec3(0.0, 0.55, 0.0), vec3(1.7, 1.6, 2.3), 0.035, PALE); if k.hi() { for i in 0..7 { k.b(vec3(0.0, 0.18 + i as f32 * 0.165, 0.0), vec3(1.712, 0.012, 2.312), 0.0, PALE.k(0.86)) } }
    for q in 0..4 { let d = if q % 2 == 0 { 1.16 } else { 0.86 }; k.at(ry(q as f32 * PI * 0.5), |k| k.text(vec3(0.0, 0.7, -d), n, 0.85, 0.014, BLUE)) } k.sb(vec3(0.0, 0.55, 0.0), vec3(1.7, 1.6, 2.3));
}
fn stone_1(k: &mut K) { stone(k, "1") }
fn stone_2(k: &mut K) { stone(k, "2") }
fn stone_4(k: &mut K) { stone(k, "4") }
fn stone_5(k: &mut K) { stone(k, "5") }
fn stone_6(k: &mut K) { stone(k, "6") }
fn stone_7(k: &mut K) { stone(k, "7") }
fn stone_8(k: &mut K) { stone(k, "8") }
/// Sawn slabs leaning on both sides of a timber frame, 3 m along X.
fn slab_rack(k: &mut K) {
    k.jit = 0.03; for x in [-1.3f32, 0.0, 1.3] { for q in [-1.0f32, 1.0] { k.beam(vec3(x, -0.15, q * 0.62), vec3(x, 1.62, q * 0.04), 0.1, 0.1, 0.0, TIMBER_D) } } k.b(vec3(0.0, 1.6, 0.0), vec3(3.0, 0.12, 0.12), 0.01, TIMBER);
    let n = if k.hi() { 5 } else { 2 }; for q in [-1.0f32, 1.0] { for i in 0..n { let w = 0.95 + 0.4 * h2(i, 41); let x = -1.35 + w * 0.5 + (2.7 - w) * h2(i, if q > 0.0 { 42 } else { 43 }); let o = 0.38 + 0.1 * i as f32; let hh = 1.3 - 0.07 * i as f32; k.br(vec3(x, hh * 0.5 - 0.02, q * (o + 0.1)), vec3(w, hh, 0.08), 0.012, Quat::from_rotation_x(-q * 0.3), PALE.k(0.88 + 0.14 * h2(i, 44))) } }
    k.sb(vec3(0.0, 0.7, 0.0), vec3(3.0, 1.7, 1.2));
}
/// What the pit crane drags behind it: two runners, one stone under chains.
fn stone_sledge(k: &mut K) {
    k.jit = 0.03; for x in [-0.75f32, 0.75] { k.b(vec3(x, 0.12, 0.1), vec3(0.18, 0.36, 3.1), 0.02, TIMBER_D); k.br(vec3(x, 0.26, -1.62), vec3(0.18, 0.2, 0.6), 0.02, Quat::from_rotation_x(0.6), TIMBER_D) } for z in [-1.0f32, 0.1, 1.2] { k.b(vec3(0.0, 0.34, z), vec3(1.9, 0.12, 0.24), 0.01, TIMBER) }
    k.b(vec3(0.0, 0.88, 0.15), vec3(1.5, 0.96, 2.1), 0.035, PALE); if k.lod < 2 { for z in [-0.5f32, 0.8] { k.b(vec3(0.0, 1.375, z), vec3(1.54, 0.03, 0.07), 0.0, DARK); for x in [-1.0f32, 1.0] { k.b(vec3(x * 0.765, 0.87, z), vec3(0.03, 1.0, 0.07), 0.0, DARK) } } for x in [-0.6f32, 0.6] { k.rod(vec3(x, 0.4, -1.75), vec3(0.0, 0.3, -3.0), 0.03, 6, DARK) } k.ring(vec3(0.0, 0.3, -3.1), 0.12, 0.03, 12, AMBER_P) }
    k.sb(vec3(0.0, 0.67, 0.0), vec3(1.7, 1.42, 3.1));
}
/// Three stones that got no further, and the wheel that is to blame.
fn stone_spill(k: &mut K) {
    k.jit = 0.03; for (c, size, q) in [(vec3(-0.95, 0.5, 0.2), vec3(1.5, 1.6, 1.9), Quat::from_rotation_y(0.25)), (vec3(0.95, 0.42, -0.25), vec3(1.5, 1.3, 1.7), Quat::from_rotation_y(-0.4) * Quat::from_rotation_z(0.28)), (vec3(0.1, 0.3, 1.45), vec3(1.4, 1.1, 1.0), Quat::from_rotation_y(1.0) * Quat::from_rotation_x(0.22))] { k.br(c, size, 0.035, q, PALE.k(0.94 + 0.08 * c.z)); let x = q * Vec3::X; k.sbr(c - Vec3::Y * 0.1, size, Quat::from_rotation_y((-x.z).atan2(x.x))) } // colliders upright: tilted sides squeeze a walker between two stones
    k.at(t(-0.7, 0.62, -1.15) * rx(0.32), |k| { k.at(rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.62, 0.055, 24, TIMBER_D)); let n = if k.lod < 2 { 8 } else { 4 }; for i in 0..n { let a = i as f32 / n as f32 * TAU; if i == 3 { continue } k.rod(Vec3::ZERO, vec3(a.cos() * 0.6, a.sin() * 0.6, 0.0), 0.03, 5, TIMBER) } k.ball(Vec3::ZERO, 0.1, 8, NAVY) });
}
/// The village came across the bay in these; now they dry keel up on two logs. The tint is the paint. Length along Z.
fn boat_up(k: &mut K) {
    k.jit = 0.02; for z in [-1.1f32, 1.1] { k.rod(vec3(-0.95, 0.1, z), vec3(0.95, 0.1, z), 0.14, 10, BARK) } let hull = s(Mat::WoodPainted, 0xF1EEE6).tint(); let (nu, nv) = match k.lod { 0 => (18, 12), 1 => (9, 8), _ => (5, 5) };
    let at = |u: f32, v: f32| { let e = 1.0 - (2.0 * u - 1.0).abs().powf(2.6); let a = v * PI; vec3(-a.cos() * 0.86 * e.max(0.04), 0.26 + 1.02 * a.sin().max(0.0).powf(0.7) * (0.55 + 0.45 * e), (u - 0.5) * 4.4) };
    let m = grid(&lin(0.0, 1.0, nu), &lin(0.0, 1.0, nv), 50.0, at); k.put(two_sided(m), hull);
    if k.lod < 2 { let n = 12; for v in [0.0f32, 0.16, 0.84, 1.0] { for i in 0..n { let (a, b) = (at(i as f32 / n as f32, v), at((i + 1) as f32 / n as f32, v)); k.rod(a, b, if v == 0.0 || v == 1.0 { 0.045 } else { 0.022 }, 5, if v == 0.0 || v == 1.0 { TIMBER_D } else { PAPER }) } } for i in 1..n - 1 { let (a, b) = (at(i as f32 / n as f32, 0.5), at((i + 1) as f32 / n as f32, 0.5)); k.beam(a + Vec3::Y * 0.02, b + Vec3::Y * 0.02, 0.07, 0.12, 0.0, TIMBER_D) } }
    k.sb(vec3(0.0, 0.66, 0.0), vec3(1.55, 1.3, 3.5));
}
/// Turf bricks from the moor, stacked to dry with a sod roof. The moor makes its own bricks and nobody has numbered them. 3 m along X.
fn peat_stack(k: &mut K) {
    k.jit = 0.05; let taper = |y: f32| 1.0 - 0.16 * y; k.ex(&[vec2(-0.56, -0.3), vec2(0.56, -0.3), vec2(0.44, 1.2), vec2(-0.44, 1.2)], 2.9, 0.0, ry(PI * 0.5), PEAT.k(0.7));
    if k.lod < 2 { let rows = if k.hi() { 9 } else { 5 }; let h = 1.25 / rows as f32; for r in 0..rows { let y = (r as f32 + 0.5) * h - 0.05; let n = if k.hi() { 9 } else { 5 }; let w = 3.0 / n as f32; for i in 0..n { let x = -1.5 + (i as f32 + 0.5) * w + if r % 2 == 0 { 0.06 } else { -0.06 }; for q in [-1.0f32, 1.0] { k.br(vec3(x, y, q * 0.53 * taper(y)), vec3(w - 0.03, h - 0.02, 0.17), 0.0, Quat::from_rotation_y(0.1 * j2(r * 11 + i, 95)), PEAT.k(0.82 + 0.4 * h2(r * 13 + i, 96 + q as i32))) } }
        for q in [-1.0f32, 1.0] { for j in 0..3 { k.b(vec3(q * 1.47, y, (j as f32 - 1.0) * 0.3 * taper(y)), vec3(0.16, h - 0.02, 0.27), 0.0, PEAT.k(0.82 + 0.4 * h2(r * 7 + j, 97))) } } } }
    for q in [-1.0f32, 1.0] { k.br(vec3(0.0, 1.27, q * 0.24), vec3(3.1, 0.12, 0.58), 0.03, Quat::from_rotation_x(q * 0.32), TURF.k(0.95)) } k.sb(vec3(0.0, 0.52, 0.0), vec3(3.0, 1.64, 1.05));
}
// ---------- number 9: ordered, delivered to four addresses, never put together ----------
/// Paper of the hall of number 9, and its tiles.
const PAPER_9: S = s(Mat::Flat, 0xF0C25A);
/// Piece of the brick house of number 9: from `x0` to `x1`, up to `h`, teeth on the free sides, brick towards -Z, plaster towards +Z.
fn torn_wall(k: &mut K, x0: f32, x1: f32, y0: f32, h: f32, teeth: (bool, bool), id: i32) {
    let rows = ((h - y0) / 0.25).round().max(1.0) as i32; let rh = (h - y0) / rows as f32;
    if k.lod == 2 { k.b(vec3((x0 + x1) * 0.5, (y0 + h) * 0.5, 0.0), vec3(x1 - x0, h - y0, 0.26), 0.0, LIME); return }
    for r in 0..rows { let y = y0 + (r as f32 + 0.5) * rh; let out = |on: bool, q: i32| if on { [0.0f32, 0.26, 0.1, 0.34][((r + q) % 4) as usize] } else { 0.0 }; let (a, b) = (x0 - out(teeth.0, id), x1 + out(teeth.1, id + 1));
        let n = if k.hi() { ((b - a) / 0.55).round().max(1.0) as i32 } else { 1 }; let w = (b - a) / n as f32; for i in 0..n { let q = id + r * 13 + i; k.b(vec3(a + (i as f32 + 0.5) * w, y, -0.02), vec3(w - 0.014, rh - 0.012, 0.22), if k.hi() { 0.01 } else { 0.0 }, if h2(q, 1) > 0.88 { CLAY } else { LIME.k(0.95 + 0.06 * h2(q, 2)) }) }
        k.b(vec3((a + b) * 0.5, y, 0.105), vec3(b - a - 0.05 - 0.12 * h2(r, id), rh, 0.03), 0.0, PAPER_9) }
}
/// The front door of number 9 with its doorstep and as much hall as holds on to it: coats behind, moor in front. The opening is free, 1.3 x 2.5 m.
fn door_9(k: &mut K) {
    k.jit = 0.02; torn_wall(k, -1.75, -OW, 0.0, 3.2, (true, false), 3); torn_wall(k, OW, 1.75, 0.0, 3.2, (false, true), 31); torn_wall(k, -1.75, 1.75, 3.2, 3.95, (true, true), 57); k.b(vec3(0.0, 2.85, 0.0), vec3(OW * 2.0 + 0.04, 0.72, 0.2), 0.0, LIME); k.b(vec3(0.0, 2.85, 0.105), vec3(OW * 2.0 + 0.04, 0.72, 0.03), 0.0, PAPER_9);
    if k.hi() { for i in 0..9 { let x = -1.6 + 0.4 * i as f32; if x.abs() > OW { k.b(vec3(x, 1.75, 0.122), vec3(0.07, 2.9, 0.006), 0.0, PAPER) } } }
    glazing(k, -0.13, OH); plate(k, vec3(1.42, 1.75, -0.18), "9"); k.b(vec3(0.0, 4.0, 0.0), vec3(3.5, 0.1, 0.34), 0.02, STEP);
    for q in [-1.0f32, 1.0] { k.b(vec3(q * (OW - 0.035), OH * 0.5, 0.02), vec3(0.07, OH, 0.26), 0.01, BIRCH) } k.b(vec3(0.0, OH - 0.035, 0.02), vec3(OW * 2.0, 0.07, 0.26), 0.01, BIRCH);
    // the leaf stands open to the inside
    k.at(t(-OW + 0.08, 0.0, 0.17) * ry(-1.75), |k| { let c = GLAZE.mat(Mat::WoodPainted); k.b(vec3(0.57, 1.24, 0.0), vec3(1.1, 2.36, 0.06), 0.012, c); if k.lod < 2 { for (y, hh) in [(0.62f32, 0.85f32), (1.78, 1.0)] { for x in [0.33f32, 0.81] { for z in [-0.034f32, 0.034] { k.b(vec3(x, y, z), vec3(0.36, hh, 0.02), 0.006, c.k(0.86)) } } } for z in [-0.07f32, 0.07] { k.ball(vec3(1.04, 1.08, z), 0.045, 10, AMBER.mat(Mat::MetalBare)) } } });
    // doorstep, mat, hall floor with its skirting
    k.b(vec3(0.0, 0.09, -0.5), vec3(2.3, 0.18, 0.76), 0.03, STEP); k.b(vec3(0.0, 0.03, -1.08), vec3(2.7, 0.1, 0.5), 0.03, STEP.k(0.95)); k.b(vec3(0.0, 0.195, -0.5), vec3(0.95, 0.03, 0.5), 0.008, BIRCH_D.mat(Mat::Fabric).k(0.8));
    let n = if k.hi() { 9 } else { 3 }; for i in 0..n { let w = 3.5 / n as f32; let l = 1.9 + 0.5 * h2(i, 21); k.b(vec3(-1.75 + (i as f32 + 0.5) * w, 0.02, 0.12 + l * 0.5), vec3(w - 0.012, 0.14, l), 0.006, BIRCH_D.k(0.9 + 0.14 * h2(i, 22))) }
    if k.lod < 2 { for (x, w) in [(-1.2f32, 1.05f32), (1.2, 1.05)] { k.b(vec3(x, 0.19, 0.135), vec3(w, 0.16, 0.03), 0.006, GLAZE.mat(Mat::WoodPainted)) }
        // three coats and an umbrella are waiting for their hall
        k.b(vec3(1.2, 1.78, 0.14), vec3(0.95, 0.12, 0.03), 0.008, WALNUT); for (i, c) in [0xE0A83Au32, 0x3C8F84, 0x35588F].into_iter().enumerate() { let x = 0.88 + 0.32 * i as f32; let l = [0.95f32, 0.72, 1.05][i]; k.rod(vec3(x, 1.78, 0.14), vec3(x, 1.8, 0.24), 0.014, 6, AMBER.mat(Mat::MetalBare)); k.ex(&[vec2(-0.13, -l), vec2(0.13, -l), vec2(0.12, -0.14), vec2(0.05, 0.0), vec2(-0.05, 0.0), vec2(-0.12, -0.14)], 0.1, 0.03, t(x, 1.76, 0.21), s(Mat::Fabric, c)) }
        k.cone(vec3(-1.45, 0.1, 0.32), vec3(-1.42, 0.78, 0.2), 0.02, 0.07, 8, CORAL.mat(Mat::Fabric)); k.rod(vec3(-1.42, 0.78, 0.2), vec3(-1.415, 0.95, 0.17), 0.013, 6, WALNUT) }
    for q in [-1.0f32, 1.0] { k.sb(vec3(q * 1.23, 1.98, 0.0), vec3(1.16, 3.96, 0.3)) } k.sb(vec3(0.0, 3.23, 0.0), vec3(1.4, 1.46, 0.3)); k.sb(vec3(0.0, 0.09, -0.5), vec3(2.3, 0.18, 0.76)); k.sb(vec3(0.0, 0.03, -1.08), vec3(2.7, 0.1, 0.5)); k.sb(vec3(0.0, 0.02, 1.1), vec3(3.5, 0.14, 2.1));
}
/// The staircase of number 9, 3.5 m up to a landing that belongs to nothing. Climbs toward +Z, wall on the left, the cupboard under it closed on the other side.
fn stairs_9(k: &mut K) {
    k.jit = 0.03; let (n, rise, run, w) = (14, 0.25f32, 0.3f32, 1.5f32); let len = n as f32 * run; let top = n as f32 * rise;
    for i in 0..n { let (y, z) = ((i + 1) as f32 * rise, i as f32 * run); k.b(vec3(0.0, y - 0.03, z + run * 0.5 - 0.03), vec3(w, 0.06, run + 0.05), 0.012, BIRCH_D.k(0.95 + 0.08 * h2(i, 31))); if k.lod < 2 { k.b(vec3(0.0, y - rise * 0.5 - 0.03, z + 0.02), vec3(w - 0.04, rise - 0.05, 0.03), 0.0, GLAZE.mat(Mat::WoodPainted)); k.b(vec3(0.0, y + 0.006, z + run * 0.5 - 0.035), vec3(0.8, 0.014, run + 0.06), 0.0, CORAL.mat(Mat::Fabric)) } }
    // landing on two legs, strings and the panelled side
    k.b(vec3(0.0, top - 0.06, len + 0.85), vec3(w + 0.1, 0.12, 1.76), 0.015, BIRCH_D); for x in [-0.68f32, 0.68] { k.b(vec3(x, (top - 0.1) * 0.5 - 0.1, len + 1.6), vec3(0.16, top + 0.1, 0.16), 0.015, BIRCH) }
    for x in [-0.77f32, 0.77] { k.ex(&[vec2(0.0, -0.1), vec2(len, -0.1), vec2(len, top - 0.04), vec2(0.0, 0.12)], 0.05, 0.0, t(x, 0.0, 0.0) * ry(-PI * 0.5), LIMEWOOD) }
    if k.lod < 2 { let m = 5; for i in 0..m { let z = 0.95 + i as f32 * 0.68; let h = z / run * rise - 0.32; if h > 0.35 { for x in [-0.805f32, 0.805] { k.b(vec3(x, 0.16 + h * 0.5, z + 0.12), vec3(0.02, h, 0.5), 0.006, LIMEWOOD.k(0.9)) } } } }
    // banister on both sides up, round the landing on three
    let post = |k: &mut K, x: f32, z: f32, y: f32| { k.b(vec3(x, y + 0.5, z), vec3(0.11, 1.05, 0.11), 0.014, WALNUT); k.ball(vec3(x, y + 1.1, z), 0.075, 10, WALNUT.k(1.15)) };
    for x in [-0.72f32, 0.72] { post(k, x, 0.05, 0.12); post(k, x, len + 0.05, top); post(k, x, len + 1.62, top); k.beam(vec3(x, 1.12, 0.05), vec3(x, top + 0.98, len + 0.05), 0.08, 0.06, 0.012, WALNUT); k.beam(vec3(x, top + 0.98, len + 0.05), vec3(x, top + 0.98, len + 1.62), 0.08, 0.06, 0.012, WALNUT);
        if k.lod < 2 { let c = GLAZE.mat(Mat::WoodPainted); for i in 0..n { let z = (i as f32 + 0.5) * run; let y = (i + 1) as f32 * rise; k.rod(vec3(x, y, z), vec3(x, y + 0.82, z), 0.02, 6, c) } for i in 1..6 { let z = len + 0.05 + i as f32 * 0.26; k.rod(vec3(x, top, z), vec3(x, top + 0.96, z), 0.02, 6, c) } } }
    k.beam(vec3(-0.72, top + 0.98, len + 1.62), vec3(0.72, top + 0.98, len + 1.62), 0.08, 0.06, 0.012, WALNUT); if k.lod < 2 { for i in 1..6 { let x = -0.72 + i as f32 * 0.24; k.rod(vec3(x, top, len + 1.62), vec3(x, top + 0.96, len + 1.62), 0.02, 6, GLAZE.mat(Mat::WoodPainted)) } }
    k.at(t(-0.83, 1.35, 3.1) * ry(PI * 0.5), |k| plate(k, Vec3::ZERO, "9"));
    for i in 0..n { let y = (i + 1) as f32 * rise; k.sb(vec3(0.0, y * 0.5 - 0.1, (i as f32 + 0.5) * run), vec3(w + 0.1, y + 0.2, run)) } k.sb(vec3(0.0, top - 0.06, len + 0.85), vec3(w + 0.1, 0.12, 1.76)); for x in [-0.68f32, 0.68] { k.sb(vec3(x, top * 0.5 - 0.1, len + 1.6), vec3(0.16, top, 0.16)) }
    for x in [-0.72f32, 0.72] { k.sb(vec3(x, top + 0.5, len + 0.85), vec3(0.08, 1.0, 1.6)) } k.sb(vec3(0.0, top + 0.5, len + 1.62), vec3(1.44, 1.0, 0.08));
}
/// The bathroom corner of number 9: two tiled walls 2.3 m high on their own floor, mirror, shelf, shower. Open toward -Z and +X.
fn bath_9(k: &mut K) {
    k.jit = 0.02; let (w, d, h) = (4.2f32, 3.2f32, 2.3f32); k.b(vec3(0.0, -0.02, 0.0), vec3(w, 0.24, d), 0.02, STEP);
    let (nx, nz) = match k.lod { 0 => (14, 10), 1 => (7, 5), _ => (1, 1) }; for i in 0..nx { for j in 0..nz { let (a, b) = (w / nx as f32, d / nz as f32); let c = if (i + j) % 2 == 0 { PAPER.mat(Mat::Plastic) } else { GLAZE.k(0.95) }; k.b(vec3(-w * 0.5 + (i as f32 + 0.5) * a, 0.105, -d * 0.5 + (j as f32 + 0.5) * b), vec3(a - 0.012, 0.022, b - 0.012), 0.0, c) } }
    // back wall along X at +Z, side wall at -X; tiles inside up to 1.7 m, a glazed band, torn top
    let side = |k: &mut K, l: f32, id: i32| { let rows = 9; let rh = h / rows as f32; let n = if k.lod == 2 { 1 } else { (l / 0.6).round() as i32 }; for r in 0..rows { if k.lod == 2 && r > 0 { break } let hh = if k.lod == 2 { h } else { rh }; for i in 0..n { if k.lod < 2 && r >= rows - (h2(id + i, 6) * 2.7) as i32 { continue } let a = l / n as f32; k.b(vec3(-l * 0.5 + (i as f32 + 0.5) * a, 0.1 + (r as f32 + 0.5) * hh, 0.03), vec3(a - 0.012, hh - 0.012, 0.22), 0.008, if h2(id + i, r + 40) > 0.86 { CLAY } else { LIME.k(0.95 + 0.06 * h2(id + r, i)) }) } }
        let (tn, tr) = match k.lod { 0 => ((l / 0.3) as i32, 5), 1 => ((l / 0.6) as i32, 3), _ => (1, 1) }; let (tw, th) = (l / tn as f32, 1.5 / tr as f32); for r in 0..tr { for i in 0..tn { k.b(vec3(-l * 0.5 + (i as f32 + 0.5) * tw, 0.12 + (r as f32 + 0.5) * th, -0.095), vec3(tw - 0.012, th - 0.012, 0.03), 0.0, s(Mat::Plastic, 0xF6F3EA).k(0.96 + 0.05 * h2(i + id, r))) } } k.b(vec3(0.0, 1.68, -0.1), vec3(l, 0.1, 0.05), 0.01, GLAZE) };
    k.at(t(0.0, 0.0, d * 0.5 - 0.12), |k| side(k, w, 5)); k.at(t(-w * 0.5 + 0.12, 0.0, -0.12) * ry(-PI * 0.5), |k| side(k, d - 0.24, 50));
    if k.lod < 2 { let m = s(Mat::MetalBare, 0xE8ECEF); let z = d * 0.5 - 0.26; k.b(vec3(1.2, 1.35, z), vec3(0.7, 0.6, 0.03), 0.008, m); k.b(vec3(1.2, 1.35, z + 0.012), vec3(0.8, 0.7, 0.03), 0.01, WALNUT); k.b(vec3(1.2, 0.95, z - 0.05), vec3(0.8, 0.04, 0.16), 0.008, WALNUT); for (i, c) in [CORAL, AMBER, TEAL].into_iter().enumerate() { k.c(vec3(0.98 + 0.2 * i as f32, 0.97, z - 0.05), 0.035, 0.03, 0.13, 8, 0.004, c) }
        k.pipe(&[vec3(-1.4, 0.8, z), vec3(-1.4, 2.35, z), vec3(-1.4, 2.35, z - 0.5)], 0.12, 0.022, 7, m); k.cone(vec3(-1.4, 2.33, z - 0.5), vec3(-1.4, 2.24, z - 0.52), 0.03, 0.12, 12, m); k.rod(vec3(-0.3, 1.45, z - 0.06), vec3(0.45, 1.45, z - 0.06), 0.014, 6, m); k.b(vec3(0.08, 1.2, z - 0.07), vec3(0.5, 0.52, 0.03), 0.01, CORAL.mat(Mat::Fabric)) }
    k.at(t(0.4, 1.35, d * 0.5 + 0.06) * ry(PI), |k| plate(k, Vec3::ZERO, "9"));
    k.sb(vec3(0.0, -0.01, 0.0), vec3(w, 0.25, d)); k.sb(vec3(0.0, 1.15, d * 0.5 - 0.1), vec3(w, 2.3, 0.3)); k.sb(vec3(-w * 0.5 + 0.13, 1.15, 0.0), vec3(0.3, 2.3, d));
}
/// The fireplace of number 9 with its whole chimney, 7 m high, and a fire in it: somebody has moved in.
fn hearth_9(k: &mut K) {
    k.jit = 0.03; let bricks = |k: &mut K, x0: f32, x1: f32, y0: f32, y1: f32, d: f32, id: i32| { if k.lod == 2 { k.b(vec3((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.0), vec3(x1 - x0, y1 - y0, d), 0.0, LIME); return } let rows = ((y1 - y0) / if k.hi() { 0.22 } else { 0.5 }).round().max(1.0) as i32; let rh = (y1 - y0) / rows as f32; for r in 0..rows { let n = if k.hi() { ((x1 - x0) / 0.5).round().max(1.0) as i32 } else { 1 }; let a = (x1 - x0) / n as f32; for i in 0..n { let q = id + r * 11 + i; let s0 = if r % 2 == 0 { 0.0 } else { 0.02 }; k.b(vec3(x0 + (i as f32 + 0.5) * a, y0 + (r as f32 + 0.5) * rh, 0.0), vec3(a - 0.012 + s0, rh - 0.012, d + s0), 0.01, if h2(q, 1) > 0.84 { CLAY } else { LIME.k(0.95 + 0.06 * h2(q, 2)) }) } } };
    bricks(k, -1.15, -0.6, -0.2, 1.25, 0.8, 3); bricks(k, 0.6, 1.15, -0.2, 1.25, 0.8, 70); bricks(k, -1.15, 1.15, 1.25, 2.3, 0.8, 140); bricks(k, -0.85, 0.85, 2.3, 2.9, 0.72, 260); bricks(k, -0.55, 0.55, 2.9, 6.3, 0.66, 330);
    k.b(vec3(0.0, 0.52, 0.34), vec3(1.24, 1.5, 0.1), 0.0, INK); k.b(vec3(0.0, 6.36, 0.0), vec3(1.34, 0.14, 0.9), 0.02, STEP); k.b(vec3(0.0, 2.92, 0.0), vec3(1.8, 0.08, 0.8), 0.015, STEP); for x in [-0.25f32, 0.25] { k.c(vec3(x, 6.42, 0.0), 0.17, 0.13, 0.55, 12, 0.012, CLAY); if k.lod < 2 { k.ring(vec3(x, 6.95, 0.0), 0.135, 0.025, 12, CLAY.k(0.9)) } }
    // glazed surround, mantel, hearth stone
    for q in [-1.0f32, 1.0] { for i in 0..if k.lod == 2 { 1 } else { 5 } { let hh = if k.lod == 2 { 1.25 } else { 0.25 }; k.b(vec3(q * 0.72, (i as f32 + 0.5) * hh, -0.43), vec3(0.24, hh - 0.014, 0.1), 0.014, GLAZE.k(0.95 + 0.06 * h2(i, 71))) } } k.b(vec3(0.0, 1.34, -0.43), vec3(1.68, 0.18, 0.1), 0.014, GLAZE); k.b(vec3(0.0, 1.5, -0.46), vec3(2.5, 0.1, 0.42), 0.02, WALNUT); k.b(vec3(0.0, 0.02, -0.72), vec3(2.3, 0.16, 0.8), 0.025, STEP);
    if k.lod < 2 { plate(k, vec3(0.0, 2.0, -0.43), "9"); k.at(t(-0.8, 1.55, -0.46) * Mat4::from_scale(Vec3::splat(0.6)), mantel_clock); for (x, c) in [(0.62f32, CORAL), (0.9, TEAL)] { k.lathe(vec3(x, 1.55, -0.46), &[(0.0, 0.0), (0.06, 0.0), (0.09, 0.09), (0.045, 0.19), (0.06, 0.24), (0.0, 0.24)], 12, c) }
        for (i, (a, x)) in [(0.35f32, -0.1f32), (-0.4, 0.12), (0.05, 0.0)].into_iter().enumerate() { k.at(t(x, 0.2 + 0.09 * i as f32, 0.02) * ry(a), |k| k.rod(vec3(-0.38, 0.0, 0.0), vec3(0.38, 0.0, 0.0), 0.065, 8, s(Mat::Bark, 0x6A5040))) }
        for i in 0..if k.hi() { 9 } else { 4 } { let x = j2(i, 81) * 0.3; let hh = 0.22 + 0.3 * h2(i, 82) * (1.0 - x.abs() * 1.6); k.cone(vec3(x, 0.24, 0.04 * j2(i, 83)), vec3(x * 0.7, 0.26 + hh, 0.04 * j2(i, 84)), 0.075, 0.004, 6, s(Mat::Emissive, if i % 3 == 0 { 0xFFD060 } else { 0xFF8A35 }).glow(22)) } }
    for q in [-1.0f32, 1.0] { k.sb(vec3(q * 0.88, 0.55, 0.0), vec3(0.56, 1.5, 0.84)) } k.sb(vec3(0.0, 1.78, 0.0), vec3(2.3, 1.06, 0.84)); k.sb(vec3(0.0, 0.52, 0.36), vec3(1.24, 1.5, 0.12)); k.sb(vec3(0.0, 4.6, 0.0), vec3(1.14, 4.6, 0.7)); k.sb(vec3(0.0, 0.02, -0.72), vec3(2.3, 0.16, 0.8));
}
/// Five metres of level track for the stone wagons, along Z. Gauge of the Balance.
fn rail_run(k: &mut K) { k.jit = 0.03; for x in [-0.72f32, 0.72] { k.b(vec3(x, 0.09, 0.0), vec3(0.08, 0.1, 5.0), 0.0, RAIL) } let n = if k.hi() { 7 } else if k.lod == 1 { 4 } else { 0 }; for i in 0..n { let z = -2.5 + (i as f32 + 0.5) * 5.0 / n as f32; k.b(vec3(0.0, 0.02, z), vec3(2.1 + 0.15 * j2(i, 51), 0.09, 0.26), 0.012, TIMBER.k(0.86 + 0.16 * h2(i, 52))) } }
/// The wire saw over the track: a loop of wire on two wheels, a stone cut half through, and the sign the whole village would have needed. Front -Z.
fn wire_saw(k: &mut K) {
    k.jit = 0.03; let (px, wy) = (2.45f32, 1.75f32);
    for q in [-1.0f32, 1.0] { let x = q * px; k.b(vec3(x, 0.1, 0.0), vec3(0.5, 0.4, 3.2), 0.02, TIMBER_D); for z in [-1.0f32, 1.0] { k.beam(vec3(x, 0.1, z * 1.35), vec3(x, 3.9, z * 0.35), 0.24, 0.24, 0.02, AMBER_P) } if k.lod < 2 { k.b(vec3(x, 1.75, 0.0), vec3(0.2, 0.2, 1.7), 0.01, AMBER_P) }
        k.at(t(x - q * 0.35, wy, 0.0) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.62, 0.07, 28, NAVY); for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.rod(Vec3::ZERO, vec3(a.cos() * 0.6, 0.0, a.sin() * 0.6), 0.035, 6, NAVY) } k.c(vec3(0.0, -0.16, 0.0), 0.12, 0.12, 0.32, 12, 0.0, RAIL) }); k.sb(vec3(x, 1.95, 0.0), vec3(0.4, 3.9, 1.6)) }
    for y in [wy - 0.66, wy + 0.66] { k.rod(vec3(-px + 0.35, y, 0.0), vec3(px - 0.35, y, 0.0), 0.014, 5, RAIL) }
    k.b(vec3(0.0, 3.95, 0.0), vec3(5.6, 0.34, 0.5), 0.03, AMBER_P); k.sb(vec3(0.0, 3.95, 0.0), vec3(5.6, 0.34, 0.6)); for q in [0.0f32, PI] { k.at(ry(q), |k| { k.board(vec3(0.0, 3.42, -0.3), 3.3, 0.62, 0.07, s(Mat::MetalPainted, 0xF6F1E4), Some(NAVY)); k.text(vec3(0.0, 3.42, -0.345), "MEASURED ONCE", 0.24, 0.02, NAVY) }) }
    // the stone lies on a low bogie; above the wire it is already two stones
    for z in [-0.9f32, 0.9] { k.b(vec3(0.0, 0.3, z), vec3(2.2, 0.24, 0.3), 0.01, TIMBER); if k.lod < 2 { for x in [-0.72f32, 0.72] { k.at(t(x, 0.24, z) * rz(PI * 0.5), |k| k.c(vec3(0.0, -0.05, 0.0), 0.16, 0.16, 0.1, 12, 0.0, DARK)) } } }
    k.b(vec3(0.0, 0.76, 0.0), vec3(2.2, 0.66, 2.5), 0.03, PALE); for q in [-1.0f32, 1.0] { k.b(vec3(0.0, 1.58, q * 0.64), vec3(2.2, 1.0, 1.24), 0.03, PALE.k(0.97)); k.at(t(0.0, 0.0, 0.0) * ry(if q > 0.0 { PI } else { 0.0 }), |k| k.text(vec3(0.0, 1.5, -1.275), if q > 0.0 { "8" } else { "3" }, 0.8, 0.014, BLUE)) } k.sb(vec3(0.0, 1.1, 0.0), vec3(2.2, 2.0, 2.55));
    // water for the cut: a barrel on the beam and a hose
    k.c(vec3(1.2, 4.12, 0.0), 0.36, 0.36, 0.8, 16, 0.02, s(Mat::MetalPainted, 0x2F86A6)); if k.lod < 2 { k.rod(vec3(1.2, 4.3, -0.34), vec3(0.35, 2.5, -0.1), 0.03, 6, DARK) }
}
