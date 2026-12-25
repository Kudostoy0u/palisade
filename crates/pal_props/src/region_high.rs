//! Meshes of region `high` (ZENITH): registered as `high/<name>`. Ice harvest on the tarn, the jig-back cable car, storm houses, snow. Plan: docs/REGIONS.md.
//! The rope is a pair 9 m apart: cabins hang from y = 0 (rope height), towers carry it at TOWER_H, the dock at DOCK_H. `r_high.rs` places them by the same numbers.
use crate::clutter::{p, px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::PI;

const SNOW: S = s(Mat::Snow, 0xF3F8FD);
const SNOW_B: S = s(Mat::Snow, 0xD3E3F3);
/// Lamp light behind glass.
const WARM: S = s(Mat::Emissive, 0xFFC36B).glow(46);
const STONE: S = s(Mat::Rock, 0xD3CBD8);
const ICE: S = s(Mat::Plastic, 0x9FD2EC);
const ICE_L: S = s(Mat::Plastic, 0xD8EEF6);
const ICE_D: S = s(Mat::Plastic, 0x5E9FC4);
/// Ice that was sawn out of the tarn: cracks, bubbles and a veil of snow.
const SAWN: S = s(Mat::Ice, 0xF2FCFF);
const LOG: S = s(Mat::WoodRough, 0x46527C);
const LOG_D: S = s(Mat::WoodRough, 0x33406A);
const PLANK: S = s(Mat::WoodPlanks, 0xC6A27A);
const BOARD: S = s(Mat::WoodRough, 0xB98C62);
const PLANK_I: S = s(Mat::WoodPlanks, 0x56638F);
/// Half the distance between the two ropes.
const HALF: f32 = 4.5;
const TOWER_H: f32 = 15.2;
const DOCK_H: f32 = 11.1;
/// Cabin floor below the rope.
const DROP: f32 = 6.6;

pub const PROPS: &[Prop] = &[
    px("tarn_ice", tarn_ice, 36.0, 9.0, false, true), px("ice_block", ice_block, 1.1, 1.2, true, false), px("ice_wall", ice_wall, 3.0, 2.0, true, false), px("ice_stack", ice_stack, 2.4, 2.0, true, false), p("ice_saw", ice_saw, 2.6), p("ice_sled", ice_sled, 2.4), p("haul_slide", haul_slide, 7.0),
    px("cable_cabin", cable_cabin, 4.5, 2.0, false, true), px("cable_cabin_steep", cable_cabin_steep, 4.5, 2.0, false, true), px("cable_tower", cable_tower, 9.0, 4.0, false, true), px("cable_dock", cable_dock, 12.0, 4.0, false, true), px("rope_w", rope_w, 55.0, 60.0, false, true), px("rope_e", rope_e, 40.0, 60.0, false, true),
    px("storm_house", storm_house, 7.5, 2.4, false, true), px("storm_window", storm_window, 7.5, 2.4, false, true), px("storm_blind", storm_blind, 7.5, 2.4, false, true), px("squall_needle", squall_needle, 1.0, 2.4, false, true), px("squall_hut", squall_hut, 5.5, 2.0, false, true), px("marker_pole", marker_pole, 2.0, 2.0, false, false), px("drift_a", drift_a, 4.5, 2.0, false, false), px("snow_berm", snow_berm, 5.0, 2.0, false, false), px("snow_fence", snow_fence, 4.6, 2.0, false, true), px("trail", trail, 3.0, 2.0, false, true), px("sled_track", sled_track, 3.0, 2.0, false, true),
    px("crag_a", crag_a, 7.0, 3.0, false, true), px("crag_b", crag_b, 4.0, 2.5, false, true), p("sunk_sled", sunk_sled, 3.4), px("crew_beach", crew_beach, 6.5, 1.0, false, true),
    px("snow_barrier", snow_barrier, 4.2, 2.4, false, true), px("snow_barrier_torn", snow_barrier_torn, 4.4, 2.4, false, true), px("slide_snow", slide_snow, 5.5, 2.0, false, true), px("probe_line", probe_line, 3.4, 2.0, false, true),
];

// ---------- snow ----------
/// Wind-shaped heap: steep on the lee side (+X), long on the weather side. Buried 0.9 m so that it may lie on uneven ground.
fn heap(k: &mut K, l: f32, w: f32, h: f32, sd: i32, bow: f32) {
    let (nu, nv) = match k.lod { 0 => (22, 12), 1 => (12, 7), _ => (6, 4) };
    let m = grid(&lin(-1.0, 1.0, nu), &lin(-1.0, 1.0, nv), 180.0, |u, v| { let a = (1.0 - u * u).max(0.0); let x = if v < 0.4 { (v + 1.0) / 1.4 } else { (1.0 - v) / 0.6 }; let n = 0.82 + 0.36 * fbm2(vec2(u * 2.3 + sd as f32, v * 1.4), 2, sd as u32); let y = a.powf(0.7) * smoothstep(0.0, 1.0, x) * h * n;
        vec3(v * w * 0.5 * (0.45 + 0.55 * a.sqrt()) + bow * a, y - 0.9 * (1.0 - smoothstep(0.0, 0.16, a.min(x))), u * l * 0.5) });
    k.put(m, SNOW);
}
fn drift_a(k: &mut K) { heap(k, 8.0, 5.0, 1.15, 3, 0.4); k.sramp(vec3(-1.9, 0.0, 0.0), vec3(0.7, 0.85, 0.0), 4.6, 0.8); k.sramp(vec3(2.4, 0.0, 0.0), vec3(1.0, 0.85, 0.0), 4.4, 0.8) }
/// Shovelled bank, chest high: cover. The cut side is -Z, blue where the spade went in.
fn snow_berm(k: &mut K) {
    let (nu, nv) = match k.lod { 0 => (26, 9), 1 => (13, 6), _ => (6, 4) }; let top = |u: f32| (1.12 + 0.34 * fbm2(vec2(u * 3.1, 4.0), 2, 77)) * (1.0 - u.abs().powi(6)).max(0.0);
    let m = grid(&lin(-1.0, 1.0, nu), &lin(0.0, 1.0, nv), 180.0, |u, v| { let h = top(u); let z = -0.5 + 2.5 * v; let y = if v < 0.18 { h * (0.80 + 0.2 * (v / 0.18)) } else { h * (1.0 - smoothstep(0.18, 1.0, v)) }; vec3(-u * 4.6, y - 0.5 * smoothstep(0.72, 1.0, v.max(u.abs())), z) });
    k.put(m, SNOW);
    let f: Vec<Vec2> = std::iter::once(vec2(-4.1, -0.5)).chain((0..=14).rev().map(|i| { let u = i as f32 / 7.0 - 1.0; vec2(-u * 4.1, top(-u) * 0.80) })).chain(std::iter::once(vec2(4.1, -0.5))).rev().collect(); k.ex(&f, 0.3, 0.0, t(0.0, 0.0, -0.4), SNOW_B);
    if k.hi() { for i in 0..7 { let x = -2.8 + i as f32 * 0.93; k.br(vec3(x, 0.42, -0.56), vec3(0.05, 0.72, 0.03), 0.0, Quat::from_rotation_z(0.12 * (hash2(i, 2, 5) - 0.5)), SNOW_B.k(0.84)) } }
    k.sb(vec3(0.0, 0.5, 0.05), vec3(8.4, 1.1, 1.2)); k.sramp(vec3(0.0, 0.0, 1.9), vec3(0.0, 1.05, 0.3), 8.2, 0.6);
}
/// Snow lying on a flat top: `c` is the middle of its underside.
fn cap(k: &mut K, c: Vec3, size: Vec3) { k.rb(c + Vec3::Y * size.y * 0.5, size, size.y * 0.48, 2, SNOW) }
/// Coral depth pole: stands every 25 m along the ways, collars show how deep the snow lies.
fn marker_pole(k: &mut K) {
    k.c(vec3(0.0, -1.1, 0.0), 0.085, 0.07, 4.4, 8, 0.01, CORAL); for y in [1.0f32, 1.6, 2.2] { k.c(vec3(0.0, y, 0.0), 0.098, 0.098, 0.16, 8, 0.0, CREAM) } k.c(vec3(0.0, 2.82, 0.0), 0.1, 0.1, 0.2, 8, 0.0, INK); k.c(vec3(0.0, 3.02, 0.0), 0.12, 0.1, 0.22, 9, 0.02, LAMP);
    k.board(vec3(0.0, 2.55, -0.1), 0.62, 0.34, 0.04, CREAM, Some(INK)); if k.hi() { k.line(&[vec2(-0.16, -0.07), vec2(0.0, 0.08), vec2(0.16, -0.07)], 0.05, 0.02, t(0.0, 2.55, -0.12) * ry(PI), CORAL) }
    // three flat stones hold it: right on snow and on grass, and deep enough for a steep slope
    k.c(vec3(0.03, -0.95, -0.02), 0.5, 0.46, 1.09, 7, 0.03, STONE); k.c(vec3(-0.05, 0.12, 0.03), 0.38, 0.35, 0.17, 6, 0.03, STONE); k.c(vec3(0.02, 0.27, 0.0), 0.25, 0.21, 0.14, 7, 0.03, STONE); cap(k, vec3(0.0, 3.28, 0.0), vec3(0.24, 0.12, 0.24)); k.sc(vec3(0.0, 0.0, 0.0), 0.12, 3.3);
}

// ---------- the ice harvest ----------
/// The tarn's sheet, top at y = 0. Its rim runs into the banks. South of the middle lies the harvest: swept ice, scored in a grid, four sawn bars, open water, loose blocks.
/// Shallow run in the snow along X, 5 m, with pushed-up lips; `w` = half width of the floor. The skirts go 0.4 m down, so it may lie on uneven ground. No collider.
fn rut(k: &mut K, w: f32, lip: f32, sd: u32) {
    let nu = match k.lod { 0 => 14, 1 => 7, _ => 2 }; let xs = lin(-1.0, 1.0, nu);
    for sg in [-1.0f32, 1.0] { let m = grid(&lin(0.0, 1.0, if k.lod == 2 { 2 } else { 5 }), &xs, 180.0, |u, v| { let q = if sg > 0.0 { u } else { 1.0 - u }; let n = (0.7 + 0.6 * fbm2(vec2(v * 2.6 + sg * 5.0, 3.0), 2, sd)) * (1.0 - 0.75 * v.powi(6)); let y = if q < 0.35 { lerp(0.05, lip * n, smoothstep(0.0, 0.35, q)) } else { lerp(lip * n, -0.4, smoothstep(0.35, 1.0, q)) }; vec3(v * 2.6, y, sg * (w + q * 0.75)) }); k.put(m, SNOW) }
    let m = grid(&[-1.0, 0.0, 1.0], &xs, 180.0, |u, v| vec3(v * 2.6, 0.055, u * (w + 0.02))); k.put(m, SNOW_B.k(0.90));
}
/// Trodden path: boot prints in pairs, some scuffed.
fn trail(k: &mut K) { rut(k, 0.62, 0.17, 31); if k.lod < 2 { let o = |a: f32, b: f32, c: f32| -> Vec<Vec2> { let n = if k.hi() { 12 } else { 6 }; (0..n).map(|i| { let q = i as f32 * PI * 2.0 / n as f32; vec2(c + a * q.cos(), b * q.sin() * (1.0 + 0.18 * q.cos())) }).collect() }; let (ball, heel) = (o(0.125, 0.068, 0.075), o(0.062, 0.054, -0.135));
        for i in 0..13 { let (q, r) = (hash2(i, 3, 41), hash2(i, 7, 43)); if r < 0.12 { continue } let left = i % 2 == 0; let x = -2.45 + i as f32 * 0.4 + 0.16 * (r - 0.5) - if left { 0.0 } else { 0.1 }; let z = if left { 0.15 } else { -0.17 } + 0.22 * (q - 0.5); let turn = if i % 5 == 3 { PI } else { 0.0 } + 0.55 * (r - 0.5) + if left { -0.1 } else { 0.1 }; k.at(t(x, 0.058, z) * ry(turn) * rx(-PI * 0.5), |k| for m in [&ball, &heel] { let l = m.len(); let g = grid(&lin(0.0, l as f32, l), &[0.0, 1.0], 180.0, |u, v| { let c = m.iter().copied().sum::<Vec2>() / l as f32; (c + (m[u.round() as usize % l] - c) * (1.0 - v)).extend(0.0) }); k.put(g, SNOW_B.k(0.76 + 0.05 * q)) }) } }
}
/// Two runner grooves 1.1 m apart, polished blue.
fn sled_track(k: &mut K) { rut(k, 0.82, 0.12, 32); for z in [-0.55f32, 0.55] { k.b(vec3(0.0, 0.056, z), vec3(5.2, 0.012, 0.15), 0.0, SNOW_B.k(0.72)) } }
/// A rock ledge in a slope, -Z downhill: one broken face along X whose top runs back level into the hill under snow. Both ends dive below the ground, so it has no
/// underside and no sides at any slope up to 50 degrees. `w` wide, `h` high over the origin, `d` out of the slope.
fn ledge(k: &mut K, x: f32, z: f32, w: f32, h: f32, d: f32, sd: i32) {
    let n = ((w / if k.hi() { 0.8 } else { 1.5 }) as usize).max(5); let q = |i: f32, c: u32| hash2(i.round() as i32, sd, c); let last = n as f32; let us = lin(0.0, last, n);
    let end = |i: f32| (1.0 - (2.0 * i / last - 1.0).abs().powi(6)).max(0.0); let px = |i: f32| x + w * 0.5 - w * (i + if i < 0.5 || i > last - 0.5 { 0.0 } else { 0.5 * (q(i, 71) - 0.5) }) / last;
    let top = |i: f32| -2.9 + (h + 2.9) * end(i) + (w * 0.115).min(1.5) * (q((i * 0.5).floor(), 72) - 0.5) * end(i); let front = |i: f32| z - d * (0.35 + 0.65 * end(i)) - 0.7 * (q(i, 73) - 0.5);
    let vs: &[f32] = if k.lod == 2 { &[0.0, 1.0] } else { &[0.0, 0.55, 0.62, 1.0] };
    let face = grid(&us, vs, 20.0, |i, v| { let (y0, y1) = (-d * 1.25 - 5.0, top(i)); let y = if v < 0.01 { y0 } else { y1 - (1.0 - v) * 2.4 }; vec3(px(i), y, front(i) - if v < 0.6 { 0.34 } else { 0.0 } + 0.12 * (v - 0.5) * (q(i, 74) - 0.5)) }); k.put(face, STONE);
    let tv: &[f32] = if k.lod == 0 { &[0.0, 0.06, 0.2, 1.0] } else { &[0.0, 0.1, 1.0] };
    let snow = grid(&us, tv, 70.0, |i, v| { let y = if v < 0.01 { -0.22 - 0.22 * q(i, 75) } else if v < 0.15 { 0.14 } else { 0.26 + 0.1 * v }; vec3(px(i), top(i) + y, front(i) - if v < 0.01 { 0.09 } else { 0.07 } + v * 5.5) }); k.put(snow, SNOW);
    for s in [-0.27f32, 0.0, 0.27] { let i = (0.5 - s) * last; let y = top(i.round()); k.sb(vec3(x + s * w, y - 2.0, z + 0.9 - d * 0.5), vec3(w * 0.27, 4.2, d + 1.8)) }
}
/// Ledges for the faces of the bowl: a long one with a lower step, a middle one in two steps, a short one.
fn crag_a(k: &mut K) { ledge(k, -1.5, 0.0, 13.0, 1.5, 1.0, 11); ledge(k, 6.4, -1.9, 6.0, -0.5, 0.7, 12) }
fn crag_b(k: &mut K) { ledge(k, 0.6, 0.0, 8.0, 1.3, 0.9, 11); ledge(k, -4.4, -1.6, 4.6, -0.3, 0.7, 34) }
/// A haul that went through the ice: sledge nose down in a black hole, plates pushed up round it, the load still strapped, a case at the high end. Origin on the ice, the high end towards +Z.
fn sunk_sled(k: &mut K) {
    let n = if k.hi() { 14 } else { 8 }; let hole: Vec<Vec2> = (0..n).map(|i| { let a = i as f32 * PI * 2.0 / n as f32; let q = 0.86 + 0.3 * hash2(i, 1, 81); vec2(a.cos() * 1.9 * q, a.sin() * 2.2 * q) }).collect(); k.ex(&hole, 0.02, 0.0, t(0.0, 0.035, -1.0) * rx(-PI * 0.5), s(Mat::Plastic, 0x1B4E77));
    for i in 0..8 { let q = hash2(i, 2, 82); let a = i as f32 * PI / 4.0 + 0.3 * q; if i == 2 { continue } k.at(t(a.cos() * 2.15, 0.1, -1.0 + a.sin() * 2.45) * ry(-a) * rz(-0.22 - 0.25 * q), |k| k.b(Vec3::ZERO, vec3(1.0 + 0.5 * q, 0.22, 1.1 + 0.6 * q), 0.04, if i % 2 == 0 { ICE_L } else { ICE })) }
    k.at(t(0.0, 0.25, 0.3) * rx(-0.42), |k| { k.mir(|k| { k.pipe(&[vec3(0.62, 0.62, -2.3), vec3(0.62, 0.2, -1.95), vec3(0.62, 0.07, -1.3), vec3(0.62, 0.07, 2.1)], 0.3, 0.08, 6, LOG_D); for z in [-1.4f32, 0.1, 1.6] { k.b(vec3(0.62, 0.24, z), vec3(0.14, 0.36, 0.2), 0.03, LOG) } }); for i in 0..5 { if i == 1 { continue } k.b(vec3(0.0, 0.46, -1.7 + i as f32 * 0.92), vec3(1.6, 0.1, 0.62), 0.02, PLANK) }
        k.at(t(0.05, 0.5, 0.1) * ry(PI * 0.5 + 0.08), |k| block(k, 33)); k.b(vec3(0.0, 1.1, 0.12), vec3(1.26, 1.1, 0.09), 0.03, CORAL) });
    k.sbr(vec3(0.0, 0.75, 0.3), vec3(1.5, 1.4, 3.4), Quat::from_rotation_x(-0.42));
}
/// The crew's beach: 10 x 8 m dug clear to the boards and filled with sand from the garage, snow thrown up round it, three towels, a bucket, a board that counts the days to the ferry. -Z is the open side.
fn crew_beach(k: &mut K) {
    let sand = s(Mat::Sand, 0xF6EBD6); let e = |a: f32, m: f32| ((a.abs() - m) / 0.9).clamp(0.0, 1.0);
    let (nu, nv) = match k.lod { 0 => (17, 21), 1 => (9, 11), _ => (3, 3) }; let m = grid(&lin(-4.1, 4.1, nu), &lin(-5.1, 5.1, nv), 180.0, |z, x| { let q = fbm2(vec2(x * 0.7, z * 0.7), 2, 91); let f = 1.0 - e(x, 4.2).max(e(z, 3.2)); vec3(x, -0.12 + (0.17 + 0.09 * q) * f, z) }); k.put(m, sand);
    for (a, b, w, sd) in [(vec2(-5.2, 3.9), vec2(5.2, 4.1), 0.85f32, 1.0f32), (vec2(-5.1, 4.2), vec2(-5.2, -3.4), 0.75, 5.0), (vec2(5.2, 4.2), vec2(5.1, -3.7), 0.8, 9.0)] { let d = b - a; let l = d.length(); let u = d / l; let side = vec2(u.y, -u.x); let n = if k.hi() { 15 } else { 6 };
        let g = grid(&lin(0.0, 1.0, n), &lin(-1.0, 1.0, if k.hi() { 9 } else { 5 }), 180.0, |i, v| { let h = (0.42 + 0.3 * fbm2(vec2(i * l * 0.6 + sd, sd), 2, 92)) * (1.0 - (2.0 * i - 1.0).abs().powi(8)); let c = a + d * i + side * (v * w); vec3(c.x, h * (1.0 - v * v) - 0.14 * v * v, c.y) }); k.put(g, SNOW) }
    for (x, z, y, c) in [(-3.4f32, -2.2f32, 0.25f32, CORAL), (-1.9, -2.5, 0.05, INK), (0.6, -2.3, -0.3, CORAL)] { k.at(t(x, 0.115, z) * ry(y), |k| { k.b(Vec3::ZERO, vec3(0.8, 0.03, 1.8), 0.0, CREAM); for i in 0..4 { k.b(vec3(0.0, 0.012, -0.66 + i as f32 * 0.44), vec3(0.8, 0.022, 0.2), 0.0, c) } }) }
    k.c(vec3(1.6, 0.28, -2.9), 0.17, 0.13, 0.32, 10, 0.02, CORAL);
    k.at(t(4.3, 0.0, -3.4) * ry(0.35), |k| { k.beam(vec3(0.0, -0.5, 0.0), vec3(0.0, 1.9, 0.0), 0.12, 0.12, 0.02, LOG); k.board(vec3(0.0, 1.55, -0.09), 1.5, 0.62, 0.06, CREAM, Some(INK)); k.text(vec3(0.0, 0.0 + 1.55, -0.13), "BEACH", 0.27, 0.025, INK) });
}
/// Slatted snow fence, 8 m along X and 2.1 m high, with the drift it was built to catch on +Z. Full cover from -Z, a ramp to shoot over from +Z.
fn snow_fence(k: &mut K) {
    for i in 0..5 { let x = -3.9 + i as f32 * 1.95; k.b(vec3(x, 0.75, 0.0), vec3(0.17, 3.1, 0.17), 0.03, LOG); if k.lod < 2 { k.beam(vec3(x, 1.75, -0.05), vec3(x, -0.4, -1.15), 0.1, 0.12, 0.02, LOG_D) } }
    let n = if k.hi() { 34 } else if k.lod == 1 { 17 } else { 6 }; let w = 8.0 / n as f32; for i in 0..n { let q = hash2(i, 9, 51); if k.hi() && (i == 9 || i == 23) { continue } let h = 2.0 + 0.16 * (q - 0.5); k.br(vec3(-4.0 + (i as f32 + 0.5) * w, h * 0.5 - 0.1, 0.11), vec3(w * 0.74, h + 0.2, 0.045), 0.01, Quat::from_rotation_z(0.05 * (q - 0.5)), if i * 6 / n % 3 == 1 { CORAL } else { BOARD.k(0.9 + 0.25 * q) }) }
    for y in [0.55f32, 1.62] { k.b(vec3(0.0, y, 0.06), vec3(8.1, 0.13, 0.07), 0.02, LOG_D) }
    let (nu, nv) = match k.lod { 0 => (13, 26), 1 => (7, 12), _ => (4, 6) }; let m = grid(&lin(0.0, 1.0, nu), &lin(-1.0, 1.0, nv), 180.0, |u, v| { let e = (1.0 - v * v).max(0.0); let n = 0.8 + 0.4 * fbm2(vec2(v * 2.4, u * 1.3), 2, 61); let w = 4.4 * (0.72 + 0.28 * e); vec3(v * (4.6 + 0.9 * u), 1.6 * n * smoothstep(0.0, 1.0, e) * (1.0 - u) * (1.0 - u) + 0.05 - 0.8 * smoothstep(0.86, 1.0, u.max(v.abs())), 0.12 + w * u) }); k.put(m, SNOW);
    k.sb(vec3(0.0, 0.95, 0.06), vec3(8.1, 2.3, 0.22)); k.sramp(vec3(0.0, -0.1, 2.9), vec3(0.0, 1.25, 0.3), 7.4, 0.6);
}
fn tarn_ice(k: &mut K) {
    const O: [f32; 4] = [-20.0, 8.0, 4.0, 16.0]; // open water: x0 x1 z0 z1
    let c = if k.hi() { 1.0f32 } else { 4.0 }; let (nx, nz) = ((38.0 / c) as i32, (30.0 / c) as i32); let mut m = MeshData::new(); let w = (nx * 2 + 1) as u32;
    for j in -nz..=nz { for i in -nx..=nx { let p = vec2(i as f32, j as f32) * c; m.verts.push(Vertex::new(vec3(p.x, 0.0, p.y), Vec3::Y, p)) } }
    for j in -nz..nz { for i in -nx..nx { let q = (vec2(i as f32, j as f32) + 0.5) * c; if (q.x.abs() / 38.0).powi(3) + (q.y.abs() / 30.0).powi(3) > 1.0 || (q.x > O[0] && q.x < O[1] && q.y > O[2] && q.y < O[3]) { continue } let a = (j + nz) as u32 * w + (i + nx) as u32; m.idx.extend([a, a + w, a + 1, a + 1, a + w, a + w + 1]) } }
    let m = m.compact().paint(Mat::Snow, [255, 255, 255]).map(|v| { let p = vec2(v.pos[0], v.pos[2]); let n = fbm2(p / 5.0, 3, 41); let d = (vec2(-30.0, -9.0) - p).max(p - vec2(13.0, 20.0)).max(Vec2::ZERO).length() + n * 2.5; let swept = 1.0 - smoothstep(0.4, 2.2, d); let bare = smoothstep(0.16, 0.42, fbm2(p / 13.0, 2, 9)) * 0.8;
        let ice = mix_rgb([112, 180, 212], [160, 212, 232], 0.5 + n); let col = mix_rgb([240, 246, 252], ice, swept.max(bare)); v.col[..3].copy_from_slice(&col) });
    k.raw(m);
    // cut faces of the opening
    let (cx, cz) = ((O[0] + O[1]) * 0.5, (O[2] + O[3]) * 0.5); let (lx, lz) = (O[1] - O[0], O[3] - O[2]);
    for (z, q) in [(O[2] - 0.2, 1.0f32), (O[3] + 0.2, 1.0)] { k.b(vec3(cx, -0.46, z), vec3(lx + 0.8, 0.9 * q, 0.42), 0.0, ICE_D) } for x in [O[0] - 0.2, O[1] + 0.2] { k.b(vec3(x, -0.46, cz), vec3(0.42, 0.9, lz), 0.0, ICE_D) }
    // sawn bars, the last one already shortened, and what is left of the fifth
    for (i, (x0, x1)) in [(-19.9f32, 7.9f32), (-19.9, 7.9), (-19.9, 2.8), (-19.9, -7.6)].into_iter().enumerate() { let z = 5.05 + i as f32 * 1.75; k.b(vec3((x0 + x1) * 0.5, -0.4, z), vec3(x1 - x0, 0.86, 1.2), 0.05, SAWN); k.b(vec3((x0 + x1) * 0.5, 0.045, z), vec3(x1 - x0 - 0.16, 0.05, 1.04), 0.02, ICE_L); k.sb(vec3((x0 + x1) * 0.5, -0.4, z), vec3(x1 - x0, 0.86, 1.25));
        if k.hi() { let mut x = x0 + 1.7; while x < x1 - 0.8 { k.b(vec3(x, 0.066, z), vec3(0.07, 0.02, 1.06), 0.0, ICE_D); x += 1.7 } } }
    // loose blocks on the water, drifting towards the slide
    for (i, (x, z, a)) in [(-5.2f32, 11.4f32, 0.12f32), (-2.4, 12.9, -0.35), (-6.6, 13.6, 0.5), (-10.6, 13.4, 0.08), (-13.6, 12.8, -0.2), (5.4, 9.6, 0.9), (-16.6, 13.6, 0.3), (2.2, 11.6, 1.3)].into_iter().enumerate() { let s = 1.0 + 0.1 * hash2(i as i32, 3, 8); k.at(t(x, -0.32, z) * ry(a) * rz(0.03 * (i as f32 - 3.0)), |k| { k.b(Vec3::ZERO, vec3(1.6 * s, 0.62, 1.15 * s), 0.07, SAWN); k.b(vec3(0.0, 0.31, 0.0), vec3(1.44 * s, 0.05, 1.0 * s), 0.02, ICE_L); k.sb(vec3(0.0, 0.0, 0.0), vec3(1.6 * s, 0.66, 1.15 * s)) }) }
    // the scored grid, next to be cut
    if k.lod < 2 { for i in 0..6 { k.b(vec3(-8.0, 0.0, 2.6 - i as f32 * 1.75), vec3(33.0, 0.07, 0.16), 0.0, ICE_D) } if k.hi() { for i in 0..12 { k.b(vec3(-24.0 + i as f32 * 2.9, 0.0, -1.8), vec3(0.12, 0.06, 8.8), 0.0, ICE_D) } } }
    // the rounded ends, east and west
    for x in [-1.0f32, 1.0] { k.sb(vec3(x * 33.75, -0.45, 0.0), vec3(3.5, 0.9, 34.0)); k.sb(vec3(x * 36.5, -0.45, 0.0), vec3(2.0, 0.9, 21.0)) }
    k.sb(vec3(0.0, -0.45, -12.5), vec3(64.0, 0.9, 33.0)); k.sb(vec3(-27.0, -0.45, 10.0), vec3(14.0, 0.9, 12.0)); k.sb(vec3(20.0, -0.45, 10.0), vec3(24.0, 0.9, 12.0)); k.sb(vec3(-2.0, -0.45, 19.5), vec3(56.0, 0.9, 7.0));
}
/// One block as it leaves the water, 1.7 x 1.1 x 1.15 m: clear below, white frost on top, saw marks round the sides.
fn block(k: &mut K, i: i32) {
    let q = hash2(i, 9, 31); let (l, h, w) = (1.68, 1.08, 1.14); let c = SAWN.k(0.90 + 0.10 * q); k.b(vec3(0.0, h * 0.5, 0.0), vec3(l, h, w), 0.075, c); k.b(vec3(0.0, h - 0.06, 0.0), vec3(l + 0.02, 0.15, w + 0.02), 0.06, ICE_L);
    if k.hi() { for (y, e) in [(0.24f32, 0.9f32), (0.47, 0.8), (0.72, 0.94)] { k.b(vec3(0.03 * q, y + 0.05 * q, 0.0), vec3((l + 0.012) * 1.0, 0.03, (w - 0.15) * e), 0.0, c.k(1.12)); k.b(vec3(0.0, y + 0.03 * q, 0.0), vec3((l - 0.15) * e, 0.03, w + 0.012), 0.0, c.k(1.12)) } }
}
fn ice_block(k: &mut K) { block(k, 1); k.sb(vec3(0.0, 0.54, 0.0), vec3(1.68, 1.08, 1.14)) }
/// Two courses, 5.2 m long, with one block pulled out of the upper one: head cover with a window.
fn ice_wall(k: &mut K) {
    for i in 0..3 { k.at(t(-1.74 + i as f32 * 1.74, 0.0, 0.04 * (i as f32 - 1.0)) * ry(0.03 * (i as f32 - 1.0)), |k| block(k, i)) } for (i, x) in [(4, -1.7f32), (5, 1.78)] { k.at(t(x, 1.12, 0.03) * ry(0.05 * (4.6 - i as f32)), |k| block(k, i)) }
    for x in [-1.0f32, 0.9] { k.b(vec3(x, 1.1, 0.0), vec3(1.5, 0.05, 1.22), 0.0, s(Mat::Hay, 0xEDE3C6)) }
    k.sb(vec3(0.0, 0.55, 0.0), vec3(5.2, 1.1, 1.18)); k.sb(vec3(-1.7, 1.65, 0.03), vec3(1.72, 1.1, 1.16)); k.sb(vec3(1.78, 1.65, 0.03), vec3(1.72, 1.1, 1.16));
}
/// Stepped pile, three courses: can be climbed from -X.
fn ice_stack(k: &mut K) {
    for (i, (x, y, z)) in [(-1.72f32, 0.0f32, -0.6f32), (0.0, 0.0, -0.6), (1.72, 0.0, -0.6), (-1.72, 0.0, 0.62), (0.0, 0.0, 0.62), (1.72, 0.0, 0.62), (0.1, 1.1, -0.58), (1.8, 1.1, -0.62), (0.05, 1.1, 0.62), (1.74, 1.1, 0.64), (1.7, 2.2, 0.03)].into_iter().enumerate() { k.at(t(x, y, z) * ry(0.05 * (hash2(i as i32, 1, 2) - 0.5)), |k| block(k, i as i32 + 7)) }
    k.b(vec3(0.0, 1.09, 0.0), vec3(5.3, 0.05, 2.42), 0.0, s(Mat::Hay, 0xEDE3C6)); k.sb(vec3(0.0, 0.55, 0.0), vec3(5.2, 1.1, 2.4)); k.sb(vec3(0.92, 1.65, 0.0), vec3(3.44, 1.1, 2.4)); k.sb(vec3(1.7, 2.74, 0.03), vec3(1.7, 1.08, 1.16));
}
/// The ice saw: an engine on two runners pushes a blade as tall as a boy through the sheet. Front -Z, the blade hangs over the right side.
fn ice_saw(k: &mut K) {
    k.mir(|k| { k.pipe(&[vec3(0.75, 0.5, -2.1), vec3(0.75, 0.16, -1.75), vec3(0.75, 0.06, -1.2), vec3(0.75, 0.06, 1.8)], 0.3, 0.075, 6, LOG_D); for z in [-1.1f32, 0.1, 1.4] { k.beam(vec3(0.75, 0.08, z), vec3(0.62, 0.5, z), 0.12, 0.12, 0.02, STEEL) } });
    k.b(vec3(0.0, 0.56, 0.1), vec3(1.7, 0.14, 3.3), 0.03, PLANK); k.b(vec3(-0.15, 1.05, -0.35), vec3(1.15, 0.86, 1.35), 0.1, CORAL); k.b(vec3(-0.15, 1.53, -0.35), vec3(0.95, 0.14, 1.15), 0.05, INK); k.b(vec3(-0.15, 1.0, -1.05), vec3(0.8, 0.55, 0.08), 0.03, DARK);
    if k.hi() { for i in 0..5 { k.b(vec3(-0.15, 0.82 + i as f32 * 0.095, -1.1), vec3(0.68, 0.035, 0.05), 0.0, STEEL) } k.mark(vec3(-0.74, 0.95, -0.35), 0.01, 0.01, CREAM); k.at(t(-0.735, 1.05, -0.35) * ry(PI * 0.5), |k| k.mark(vec3(0.0, -0.18, -0.01), 0.42, 0.02, CREAM)) }
    k.pipe(&[vec3(-0.45, 1.55, -0.1), vec3(-0.45, 2.15, -0.1), vec3(-0.45, 2.3, 0.2)], 0.15, 0.08, 8, GALV); k.c(vec3(0.15, 1.58, 0.0), 0.12, 0.1, 0.16, 8, 0.02, LAMP);
    // blade, guard, shaft
    let g = if k.hi() { 28 } else { 12 }; let teeth: Vec<Vec2> = (0..g).map(|i| { let a = i as f32 / g as f32 * PI * 2.0; let r = if i % 2 == 0 { 0.98 } else { 0.88 }; vec2(a.cos() * r, a.sin() * r) }).collect(); let hub = t(1.12, 0.62, 0.1) * ry(PI * 0.5);
    k.ex(&teeth, 0.05, 0.0, hub, CHROME); k.rod(vec3(0.3, 0.62, 0.1), vec3(1.3, 0.62, 0.1), 0.09, 8, DARK); k.rod(vec3(1.06, 0.62, 0.1), vec3(1.2, 0.62, 0.1), 0.24, 10, INK);
    let arc: Vec<Vec2> = (0..=10).map(|i| { let a = i as f32 / 10.0 * PI; vec2(a.cos() * 1.12, a.sin() * 1.12) }).chain((0..=10).rev().map(|i| { let a = i as f32 / 10.0 * PI; vec2(a.cos() * 0.78, a.sin() * 0.78) })).collect(); for x in [1.0f32, 1.24] { k.ex(&arc, 0.03, 0.0, t(x, 0.64, 0.1) * ry(PI * 0.5), CORAL) }
    // handle, seat, spare blade
    k.mir(|k| k.pipe(&[vec3(0.55, 0.62, 1.5), vec3(0.55, 1.15, 1.95), vec3(0.55, 1.25, 2.35)], 0.12, 0.04, 6, INK)); k.rod(vec3(-0.6, 1.25, 2.33), vec3(0.6, 1.25, 2.33), 0.045, 6, BLACK); k.c(vec3(-0.1, 0.62, 0.95), 0.05, 0.05, 0.4, 6, 0.0, DARK); k.rb(vec3(-0.1, 1.06, 0.95), vec3(0.5, 0.12, 0.42), 0.05, 2, BLACK); k.b(vec3(0.5, 0.82, 1.15), vec3(0.3, 0.38, 0.22), 0.04, AMBER);
    k.sb(vec3(0.0, 0.8, 0.0), vec3(1.7, 1.6, 3.4)); k.sb(vec3(1.12, 0.7, 0.1), vec3(0.3, 1.9, 2.1));
}
/// Long sledge under a load of four blocks, shafts to the front (-Z).
fn ice_sled(k: &mut K) {
    k.mir(|k| { k.pipe(&[vec3(0.62, 0.62, -2.3), vec3(0.62, 0.2, -1.95), vec3(0.62, 0.07, -1.3), vec3(0.62, 0.07, 2.1)], 0.3, 0.08, 6, LOG_D); for z in [-1.4f32, 0.1, 1.6] { k.b(vec3(0.62, 0.24, z), vec3(0.14, 0.36, 0.2), 0.03, LOG) } k.beam(vec3(0.4, 0.5, -2.0), vec3(0.34, 0.95, -4.0), 0.09, 0.09, 0.02, TIMBER) }); for i in 0..5 { k.b(vec3(0.0, 0.46, -1.7 + i as f32 * 0.92), vec3(1.6, 0.1, 0.62), 0.02, PLANK) } k.rod(vec3(-0.5, 0.95, -3.95), vec3(0.5, 0.95, -3.95), 0.05, 6, TIMBER);
    for (i, (x, y, z)) in [(0.0f32, 0.5f32, -0.95f32), (0.0, 0.5, 0.8), (0.02, 1.58, -0.1)].into_iter().enumerate() { k.at(t(x, y, z) * ry(PI * 0.5 + 0.05 * (i as f32 - 1.0)), |k| block(k, 31 + i as i32)) } for z in [-1.0f32, 0.85] { k.b(vec3(0.0, 1.1, z), vec3(1.26, 1.1, 0.09), 0.03, CORAL) }
    k.sb(vec3(0.0, 0.8, 0.0), vec3(1.5, 1.6, 4.2)); k.sb(vec3(0.0, 2.1, -0.1), vec3(1.15, 1.1, 1.7));
}
/// Timber slide, 13 m: low end -Z in the water (y = -0.9), top end +Z on the bank (y = 1.3), y = 0 at the ice. Blocks lie on it; the winch stands at the top.
fn haul_slide(k: &mut K) {
    let (a, b) = (vec3(0.0, -0.75, -6.2), vec3(0.0, 1.45, 6.2)); let at = |q: f32| a.lerp(b, q); let n = if k.hi() { 13 } else { 6 };
    for x in [-1.15f32, -0.4, 0.4, 1.15] { let o = Vec3::X * x; k.beam(a + o, b + o, 0.17, 0.22, 0.03, if x.abs() > 1.0 { LOG } else { TIMBER_G }) } for i in 0..n { let c = at((i as f32 + 0.5) / n as f32) - Vec3::Y * 0.17; k.b(c, vec3(2.7, 0.14, 0.24), 0.02, TIMBER_D) }
    for q in [0.3f32, 0.62, 0.94] { let c = at(q); k.mir(|k| k.beam(vec3(1.3, c.y - 0.1, c.z), vec3(1.6, c.y - 2.6, c.z), 0.2, 0.2, 0.03, LOG_D)) }
    k.at(t(0.0, at(0.42).y + 0.12, at(0.42).z) * rx(-0.176), |k| block(k, 21)); k.at(t(0.08, at(0.66).y + 0.12, at(0.66).z) * rx(-0.176) * ry(0.06), |k| block(k, 22));
    // winch: two cheeks, a drum, a crank wheel, the rope down to the upper block
    k.mir(|k| { k.beam(vec3(1.05, 1.2, 6.9), vec3(0.95, 3.3, 6.5), 0.22, 0.26, 0.03, LOG); k.beam(vec3(1.05, 1.2, 5.6), vec3(0.95, 3.3, 6.4), 0.18, 0.2, 0.03, LOG) }); k.rod(vec3(-1.25, 3.25, 6.45), vec3(1.25, 3.25, 6.45), 0.12, 8, INK); k.rod(vec3(-0.7, 2.2, 6.5), vec3(0.7, 2.2, 6.5), 0.26, 10, s(Mat::Fabric, 0xD9C79C)); k.rod(vec3(-1.3, 2.2, 6.5), vec3(1.3, 2.2, 6.5), 0.07, 6, DARK);
    k.at(t(1.36, 2.2, 6.5) * rz(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.55, 0.05, 16, CORAL); for i in 0..3 { let a = i as f32 * PI / 3.0; k.rod(vec3(a.cos() * 0.55, 0.0, a.sin() * 0.55), vec3(-a.cos() * 0.55, 0.0, -a.sin() * 0.55), 0.035, 5, CORAL) } });
    k.rod(vec3(0.0, 1.98, 6.4), vec3(0.05, at(0.72).y + 0.62, at(0.72).z), 0.03, 5, s(Mat::Fabric, 0xD9C79C)); cap(k, vec3(0.0, 3.36, 6.45), vec3(2.6, 0.2, 0.42));
    k.sramp(a + Vec3::Y * 0.1, b + Vec3::Y * 0.1, 2.7, 0.35); for q in [0.42f32, 0.66] { k.sbr(at(q) + Vec3::Y * 0.65, vec3(1.7, 1.1, 1.15), Quat::from_rotation_x(-0.176)) } k.sb(vec3(0.0, 2.3, 6.6), vec3(2.5, 2.2, 0.7));
}

// ---------- the cable car ----------
/// Coral cabin on its hanger, y = 0 at the rope, floor at -DROP. Travels along Z, a doorway in each long side. Complete as it hangs.
fn cable_cabin(k: &mut K) { cabin(k, 0.446) }
/// The same on the steep side below the summit: only the carriage differs, it follows the rope. +Z is uphill for both.
fn cable_cabin_steep(k: &mut K) { cabin(k, 0.603) }
fn cabin(k: &mut K, pitch: f32) {
    let f = -DROP; let (w, l, h) = (1.95, 3.05, 2.75); k.jit = 0.02;
    k.b(vec3(0.0, f - 0.14, 0.0), vec3(w * 2.0, 0.28, l * 2.0), 0.06, INK); let keel = [vec2(-w + 0.05, 0.0), vec2(-w * 0.55, -0.62), vec2(w * 0.55, -0.62), vec2(w - 0.05, 0.0)]; k.ex(&keel, l * 1.75, 0.06, t(0.0, f - 0.26, 0.0), CORAL.k(0.82)); k.b(vec3(0.0, f + 0.015, 0.0), vec3(w * 2.0 - 0.2, 0.05, l * 2.0 - 0.2), 0.0, PLANK);
    // nose and tail lean outwards at the sill, like the bow of a lighter
    for z in [-1.0f32, 1.0] { k.at(if z < 0.0 { Mat4::IDENTITY } else { ry(PI) }, |k| {
        k.at(t(0.0, f, -l) * rx(0.10), |k| { k.b(vec3(0.0, 0.52, 0.0), vec3(w * 2.0, 1.08, 0.2), 0.07, CORAL); k.b(vec3(0.0, 1.0, -0.11), vec3(w * 2.0 - 0.1, 0.15, 0.06), 0.02, CREAM); k.mark(vec3(0.0, 0.2, -0.12), 0.56, 0.03, CREAM); for x in [-1.25f32, 1.25] { k.at(t(x, 0.48, -0.1) * rx(-PI * 0.5), |k| k.c(Vec3::ZERO, 0.17, 0.14, 0.1, 10, 0.02, LAMP)) } });
        k.b(vec3(0.0, f + 1.68, -l - 0.03), vec3(w * 2.0 - 0.5, 1.12, 0.05), 0.0, GLASS_D); for x in [-0.55f32, 0.55] { k.b(vec3(x, f + 1.68, -l - 0.05), vec3(0.09, 1.14, 0.1), 0.0, CORAL) } k.b(vec3(0.0, f + 2.42, -l), vec3(w * 2.0, 0.42, 0.24), 0.07, CORAL);
        for x in [-1.0f32, 1.0] { k.b(vec3(x * (w - 0.13), f + 1.7, -l + 0.05), vec3(0.28, 1.4, 0.3), 0.06, CORAL) }
        k.b(vec3(0.0, f + 0.46, -l + 0.4), vec3(w * 2.0 - 0.3, 0.09, 0.5), 0.02, PLANK); for x in [-1.1f32, 1.1] { k.b(vec3(x, f + 0.22, -l + 0.4), vec3(0.1, 0.42, 0.4), 0.0, DARK) }
    }) }
    // long sides: sill walls and windows left and right of an open doorway
    for sd in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { let c = z * 1.98; k.b(vec3(sd * (w - 0.08), f + 0.52, c), vec3(0.18, 1.08, 2.0), 0.05, CORAL); k.b(vec3(sd * (w + 0.02), f + 1.0, c), vec3(0.06, 0.15, 1.74), 0.02, CREAM); k.b(vec3(sd * (w - 0.06), f + 1.68, c + z * 0.04), vec3(0.05, 1.12, 1.5), 0.0, GLASS_D); k.b(vec3(sd * (w - 0.08), f + 1.36, z * 0.98), vec3(0.24, 2.7, 0.2), 0.03, CREAM) }
        k.b(vec3(sd * (w - 0.08), f + 2.46, 0.0), vec3(0.22, 0.4, l * 2.0 - 0.1), 0.06, CORAL); k.b(vec3(sd * (w + 0.13), f - 0.1, 0.0), vec3(0.34, 0.1, 1.7), 0.03, AMBER) }
    k.b(vec3(0.0, f + h + 0.12, 0.0), vec3(w * 2.0 + 0.34, 0.3, l * 2.0 + 0.44), 0.09, CORAL); cap(k, vec3(0.0, f + h + 0.22, 0.3), vec3(w * 2.0 + 0.16, 0.46, l * 1.72)); k.c(vec3(0.0, f + h - 0.16, 0.0), 0.2, 0.26, 0.1, 10, 0.02, LAMP); k.rod(vec3(0.0, f, 1.0), vec3(0.0, f + h, 1.0), 0.04, 6, CHROME);
    // hanger: goes up outside the rope so that it clears the towers' sheaves, then the carriage
    let y = f + h + 0.24; for z in [-0.75f32, 0.75] { k.beam(vec3(0.0, y, z * 1.5), vec3(0.46, y + 1.35, z * 0.3), 0.2, 0.24, 0.04, INK) } k.beam(vec3(0.46, y + 1.1, 0.0), vec3(0.46, 0.5, 0.0), 0.26, 0.42, 0.05, INK); k.b(vec3(0.24, 0.52, 0.0), vec3(0.62, 0.24, 0.5), 0.05, INK); k.at(rx(-pitch), |k| { k.b(vec3(0.2, 0.34, 0.0), vec3(0.14, 0.34, 2.7), 0.05, AMBER); for z in [-1.1f32, -0.4, 0.4, 1.1] { k.rod(vec3(-0.1, 0.27, z), vec3(0.14, 0.27, z), 0.24, 12, DARK) } });
    // left behind by the crew: two caps on hooks, a flask on the bench, frost grown in from the edges of the panes
    for (z, c) in [(1.35f32, CORAL), (1.75, TEAL)] { k.rod(vec3(-w + 0.18, f + 2.2, z), vec3(-w + 0.34, f + 2.24, z), 0.02, 5, CHROME); k.lathe(vec3(-w + 0.3, f + 2.02, z), &[(0.15, 0.0), (0.16, 0.08), (0.12, 0.2), (0.0, 0.25)], 10, c.mat(Mat::Fabric)); k.c(vec3(-w + 0.3, f + 2.27, z), 0.05, 0.05, 0.07, 8, 0.02, CREAM) } k.c(vec3(0.7, f + 0.51, l - 0.4), 0.075, 0.07, 0.3, 10, 0.015, STEEL); k.c(vec3(0.7, f + 0.81, l - 0.4), 0.06, 0.055, 0.09, 10, 0.01, CORAL);
    if k.lod < 2 { for z in [-1.0f32, 1.0] { for (y, h) in [(1.2f32, 0.2f32), (2.16, 0.14)] { k.b(vec3(0.0, f + y, z * (l - 0.02)), vec3(w * 2.0 - 0.6, h, 0.04), 0.0, ICE_L) } for x in [-1.0f32, 1.0] { k.b(vec3(x * (w - 0.42), f + 1.68, z * (l - 0.02)), vec3(0.24, 1.0, 0.04), 0.0, ICE_L) } } }
    let wall = |k: &mut K, c: Vec3, s: Vec3| k.sb(c, s); wall(k, vec3(0.0, f - 0.3, 0.0), vec3(w * 2.0, 0.6, l * 2.0)); wall(k, vec3(0.0, f + h + 0.2, 0.0), vec3(w * 2.0 + 0.3, 0.44, l * 2.0 + 0.4)); for z in [-1.0f32, 1.0] { k.sb(vec3(0.0, f + 1.35, z * l), vec3(w * 2.0, 2.7, 0.24)); for x in [-1.0f32, 1.0] { k.sb(vec3(x * (w - 0.08), f + 1.35, z * 1.98), vec3(0.2, 2.7, 2.0)) } }
    k.sb(vec3(0.46, f + h + 1.5, 0.0), vec3(0.3, 2.6, 0.5));
}
/// Rope bearer, rope at TOWER_H: four leaning legs and one broad coral yoke. The rope runs along Z.
fn cable_tower(k: &mut K) {
    let top = TOWER_H - 1.15; for (x, z) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] { let (a, b) = (vec3(x * 3.1, -3.4, z * 2.5), vec3(x * 0.95, top, z * 0.62)); k.beam(a, b, 0.62, 0.62, 0.08, INK); let q = |t: f32| a.lerp(b, t); k.beam(q(0.6), q(0.66), 0.7, 0.7, 0.03, CORAL); k.beam(q(0.66), q(0.68), 0.7, 0.7, 0.03, CREAM); k.b(vec3(x * 2.62, -0.35, z * 2.12), vec3(1.7, 1.5, 1.6), 0.14, CONC); cap(k, vec3(x * 2.62 + x * 0.3, 0.38, z * 2.12 + z * 0.3), vec3(1.4, 0.28, 1.3)); k.sbr((a + b) * 0.5, vec3(0.7, 0.7, a.distance(b)), Quat::from_rotation_arc(Vec3::Z, (b - a).normalize())); k.sb(vec3(x * 2.62, -0.35, z * 2.12), vec3(1.7, 1.5, 1.6)) }
    let leg = |x: f32, z: f32, y: f32| { let q = (y + 3.4) / (top + 3.4); vec3(x * 3.1, -3.4, z * 2.5).lerp(vec3(x * 0.95, top, z * 0.62), q) };
    for (y0, y1) in [(1.0f32, 5.0f32), (5.0, 9.0)] { for s in [-1.0f32, 1.0] { k.beam(leg(-1.0, s, y1), leg(1.0, s, y1), 0.3, 0.36, 0.04, INK); k.beam(leg(s, -1.0, y1), leg(s, 1.0, y1), 0.26, 0.3, 0.04, INK); k.beam(leg(-1.0, s, y0), leg(1.0, s, y1), 0.2, 0.22, 0.03, STEEL); if k.lod < 2 { k.beam(leg(1.0, s, y0), leg(-1.0, s, y1), 0.2, 0.22, 0.03, STEEL) } } }
    // yoke
    let y = TOWER_H - 0.9; let o = [vec2(-HALF - 0.35, 0.42), vec2(-HALF - 0.35, 0.02), vec2(-1.6, -0.75), vec2(1.6, -0.75), vec2(HALF + 0.35, 0.02), vec2(HALF + 0.35, 0.42)]; k.ex(&o, 1.3, 0.09, t(0.0, y, 0.0), CORAL); for z in [-0.68f32, 0.68] { k.b(vec3(0.0, y + 0.12, z), vec3(8.6, 0.16, 0.06), 0.02, CREAM) } if k.lod < 2 { for z in [-1.0f32, 1.0] { k.at(if z < 0.0 { Mat4::IDENTITY } else { ry(PI) }, |k| k.mark(vec3(0.0, y - 0.62, -0.66), 0.62, 0.05, CREAM)) } }
    k.mir(|k| { k.b(vec3(HALF, TOWER_H - 0.62, 0.0), vec3(0.22, 0.42, 3.9), 0.05, AMBER); for z in [-1.65f32, -0.85, 0.0, 0.85, 1.65] { k.rod(vec3(HALF - 0.16, TOWER_H - 0.36, z), vec3(HALF + 0.16, TOWER_H - 0.36, z), 0.32, 12, DARK) } cap(k, vec3(2.0, y + 0.4, 0.0), vec3(3.6, 0.34, 1.24)) });
    // look-out plank with a rail, ladder, storm horn and lamp
    k.b(vec3(0.0, 9.35, 0.0), vec3(3.6, 0.16, 2.7), 0.03, PLANK); k.sb(vec3(0.0, 9.35, 0.0), vec3(3.6, 0.2, 2.7)); if k.hi() { for y in [1.0f32, 0.55] { for s in [-1.0f32, 1.0] { k.rod(vec3(-1.75, 9.4 + y, s * 1.3), vec3(1.75, 9.4 + y, s * 1.3), 0.035, 5, CORAL) } } }
    let r0 = leg(0.0, 1.0, 0.2) + Vec3::Z * 0.42; let r1 = leg(0.0, 1.0, 10.2) + Vec3::Z * 0.42; k.mir(|k| k.beam(r0 + Vec3::X * 0.28, r1 + Vec3::X * 0.28, 0.07, 0.07, 0.0, AMBER)); if k.lod < 2 { let n = if k.hi() { 24 } else { 10 }; for i in 0..n { let c = r0.lerp(r1, (i as f32 + 0.5) / n as f32); k.b(c, vec3(0.56, 0.05, 0.05), 0.0, AMBER) } }
    k.c(vec3(0.0, y + 0.4, 0.0), 0.16, 0.12, 1.7, 8, 0.02, INK); k.at(t(0.0, y + 1.6, 0.0), |k| for z in [0.0f32, PI] { k.at(ry(z), |k| k.cone(vec3(0.0, 0.0, -0.1), vec3(0.0, 0.08, -0.95), 0.1, 0.42, 10, CREAM)) }); k.c(vec3(0.0, y + 2.1, 0.0), 0.22, 0.17, 0.36, 10, 0.04, S { c: [255, 120, 80], ..LAMP });
    k.sb(vec3(0.0, y - 0.1, 0.0), vec3(HALF * 2.0 + 0.7, 1.0, 1.3));
}
/// One span of both ropes along -Z: starts at the origin, `l` metres long, `rise` higher at the far end, `sag` in the middle.
fn rope(k: &mut K, l: f32, rise: f32, sag: f32) { let n = match k.lod { 0 => 20, 1 => 12, _ => 8 }; for x in [-HALF, HALF] { let p: Vec<Vec3> = (0..=n).map(|i| { let q = i as f32 / n as f32; vec3(x, rise * q - sag * 4.0 * q * (1.0 - q), -l * q) }).collect(); k.tube(&p, &[0.085], 6, s(Mat::MetalPainted, 0x3A425C)) } }
fn rope_w(k: &mut K) { rope(k, 129.4, 89.1, 0.6) }
fn rope_e(k: &mut K) { rope(k, 45.6, -21.8, 0.6) }
/// Valley dock of the jig-back car. Origin on the ground below the wheel, -Z looks up the rope. Deck at 4.5 m with a pier between two cabin bays; a flat 9 m wheel under a steep snowed roof.
fn cable_dock(k: &mut K) {
    const D: f32 = DOCK_H - DROP; let (hw, z0, z1) = (7.2f32, -6.0f32, 7.0f32); let ev = DOCK_H + 1.3; let rg = ev + 6.4;
    // legs, girts and braces
    for z in [-5.7f32, 0.6, 6.7] { k.mir(|k| { k.b(vec3(hw, 4.6, z), vec3(0.62, 13.6, 0.62), 0.08, LOG); k.b(vec3(hw, 0.05, z), vec3(1.25, 1.3, 1.25), 0.14, CONC); k.sb(vec3(hw, 4.6, z), vec3(0.62, 13.6, 0.62)); k.beam(vec3(hw, ev - 2.0, z), vec3(hw - 2.2, ev, z), 0.3, 0.32, 0.04, LOG_D) }); k.b(vec3(0.0, ev, z), vec3(hw * 2.0 + 0.7, 0.55, 0.5), 0.07, LOG); }
    for z in [-5.7f32, 0.6, 6.7] { k.mir(|k| { k.b(vec3(2.05, 1.6, z), vec3(0.5, 6.0, 0.5), 0.06, LOG); k.sb(vec3(2.05, 1.6, z), vec3(0.5, 6.0, 0.5)) }) }
    k.mir(|k| { k.beam(vec3(hw, ev, z0 - 0.9), vec3(hw, ev, z1 + 0.9), 0.5, 0.55, 0.07, LOG); for (a, b) in [(-5.7f32, 0.6f32), (6.7, 0.6)] { k.beam(vec3(hw, 0.6, a), vec3(hw, D - 0.6, b), 0.26, 0.28, 0.04, LOG_D) } });
    // deck: the rear floor and the pier
    k.b(vec3(0.0, D - 0.16, 3.1), vec3(hw * 2.0 + 0.4, 0.32, 8.0), 0.04, PLANK); k.b(vec3(0.0, D - 0.16, -3.5), vec3(4.7, 0.32, 5.2), 0.04, PLANK); k.b(vec3(0.0, D - 0.42, -0.95), vec3(hw * 2.0 + 0.5, 0.42, 0.34), 0.05, CORAL); k.mir(|k| k.b(vec3(2.4, D - 0.3, -3.6), vec3(0.2, 0.5, 5.2), 0.04, AMBER)); k.b(vec3(0.0, D - 0.3, -6.15), vec3(4.9, 0.5, 0.24), 0.04, AMBER);
    k.sb(vec3(0.0, D - 0.2, 3.1), vec3(hw * 2.0 + 0.4, 0.4, 8.0)); k.sb(vec3(0.0, D - 0.2, -3.5), vec3(4.7, 0.4, 5.2));
    // rear wall: planks, a doorway-wide window over the tarn, storm shutters
    for (x, w, y, h) in [(-5.0f32, 4.4f32, 3.4f32, 6.8f32), (5.0, 4.4, 3.4, 6.8), (0.0, 5.6, 0.55, 1.1), (0.0, 5.6, 5.3, 3.0)] { let n = if k.lod == 2 { 1 } else { (w / 0.55).round() as i32 }; let bw = w / n as f32; for i in 0..n { let q = hash2(i, x as i32 + y as i32 * 7, 90); k.b(vec3(x - w * 0.5 + (i as f32 + 0.5) * bw, D + y, 6.75 + 0.03 * q), vec3(bw - 0.02, h, 0.22), 0.02, BOARD.k(0.86 + 0.26 * q)) } k.sb(vec3(x, D + y, 6.75), vec3(w, h, 0.26)) } k.b(vec3(0.0, D + 1.14, 6.75), vec3(5.9, 0.14, 0.5), 0.03, CREAM); k.b(vec3(0.0, D + 3.84, 6.8), vec3(5.9, 0.2, 0.42), 0.03, CREAM); for x in [-0.95f32, 0.95] { k.b(vec3(x, D + 2.5, 6.75), vec3(0.12, 2.7, 0.12), 0.0, CREAM) } k.b(vec3(0.0, D + 6.86, 6.86), vec3(hw * 2.0, 0.3, 0.34), 0.05, LOG); k.b(vec3(0.0, D + 0.1, 6.9), vec3(hw * 2.0, 0.24, 0.3), 0.04, LOG); k.mir(|k| k.b(vec3(3.55, D + 2.5, 6.98), vec3(1.3, 2.6, 0.12), 0.03, CORAL));
    k.mir(|k| { k.b(vec3(1.9, D + 2.5, 6.74), vec3(1.76, 2.56, 0.05), 0.0, WARM); k.b(vec3(1.9, D + 2.5, 6.75), vec3(0.09, 2.6, 0.12), 0.0, CREAM); k.b(vec3(1.9, D + 2.9, 6.75), vec3(1.8, 0.09, 0.12), 0.0, CREAM); k.sb(vec3(1.9, D + 2.5, 6.75), vec3(1.8, 2.6, 0.16)) }); for x in [-4.6f32, 0.0, 4.6] { k.rod(vec3(x, ev - 0.2, 3.4), vec3(x, D + 3.5, 3.4), 0.02, 4, DARK); k.c(vec3(x, D + 3.2, 3.4), 0.3, 0.1, 0.24, 10, 0.02, INK); k.c(vec3(x, D + 3.08, 3.4), 0.13, 0.13, 0.16, 8, 0.03, WARM) }
    // sides: chest-high boarding, open above; the stair comes up on +X
    k.b(vec3(-hw, D + 0.6, 3.6), vec3(0.2, 1.2, 5.7), 0.03, BOARD); k.sb(vec3(-hw, D + 0.6, 3.6), vec3(0.24, 1.2, 5.7)); k.b(vec3(hw, D + 0.6, 4.6), vec3(0.2, 1.2, 3.8), 0.03, BOARD); k.sb(vec3(hw, D + 0.6, 4.6), vec3(0.24, 1.2, 3.8));
    // stair along +X: bottom at the back
    k.b(vec3(hw + 1.35, D - 0.16, 0.6), vec3(2.5, 0.32, 2.6), 0.04, PLANK); k.sb(vec3(hw + 1.35, D - 0.2, 0.6), vec3(2.5, 0.4, 2.6)); let (a, b) = (vec3(hw + 1.35, -0.1, 9.2), vec3(hw + 1.35, D, 1.9)); let n = if k.hi() { 16 } else { 7 }; for i in 0..n { let c = a.lerp(b, (i as f32 + 0.5) / n as f32); k.b(c - Vec3::Y * 0.04, vec3(2.1, 0.12, 7.4 / n as f32 + 0.06), 0.02, PLANK) } for x in [-1.12f32, 1.12] { k.beam(a + vec3(x, -0.05, 0.0), b + vec3(x, -0.05, 0.0), 0.16, 0.42, 0.03, LOG); k.beam(a + vec3(x, 1.0, 0.0), b + vec3(x, 1.0, 0.0), 0.1, 0.12, 0.02, CORAL); for q in [0.02f32, 0.35, 0.68, 0.99] { let c = a.lerp(b, q); k.b(c + vec3(x, 0.5, 0.0), vec3(0.12, 1.0, 0.12), 0.0, LOG) } } k.sramp(a, b, 2.2, 0.35); k.b(vec3(hw + 2.4, 2.1, -0.4), vec3(0.4, 4.6, 0.4), 0.05, LOG);
    // the wheel: rope height, spokes, hub shaft to the motor under the deck, brake shoe
    k.at(t(0.0, DOCK_H, 1.4), |k| { let o = HALF; k.ring(Vec3::ZERO, o - 0.12, 0.2, 36, CORAL); k.ring(vec3(0.0, 0.0, 0.0), o - 0.42, 0.1, 30, CREAM); for i in 0..8 { let a = i as f32 * PI / 4.0; let d = vec3(a.cos(), 0.0, a.sin()); k.beam(d * 0.5, d * (o - 0.2), 0.24, 0.3, 0.04, CORAL) } k.c(vec3(0.0, -0.45, 0.0), 0.75, 0.75, 0.9, 14, 0.06, INK) });
    k.c(vec3(0.0, 1.8, 1.4), 0.24, 0.24, DOCK_H - 1.8, 10, 0.0, GALV); k.sc(vec3(0.0, 0.0, 1.4), 0.3, DOCK_H); k.b(vec3(0.0, 1.0, 1.4), vec3(2.6, 2.0, 2.2), 0.14, CORAL); k.b(vec3(0.0, 2.08, 1.4), vec3(1.9, 0.22, 1.6), 0.06, INK); k.c(vec3(0.0, 2.16, 1.4), 0.62, 0.55, 0.5, 12, 0.05, AMBER); k.sb(vec3(0.0, 1.1, 1.4), vec3(2.6, 2.2, 2.2)); k.b(vec3(0.0, D + 0.6, 1.4), vec3(1.3, 1.2, 1.3), 0.08, INK); k.sb(vec3(0.0, D + 0.6, 1.4), vec3(1.3, 1.2, 1.3));
    // tension weight, hung under the rear floor
    for x in [-4.9f32, -3.5] { k.rod(vec3(x, 2.3, 4.6), vec3(x, D, 4.6), 0.05, 5, DARK) } k.b(vec3(-4.2, 1.45, 4.6), vec3(2.3, 1.8, 1.7), 0.12, CONC); k.b(vec3(-4.2, 1.45, 4.6), vec3(2.36, 0.34, 1.76), 0.03, CORAL); k.sb(vec3(-4.2, 1.45, 4.6), vec3(2.3, 1.8, 1.7));
    // roof: rafters, boards, a slab of snow that has crept over the eaves, coral ridge
    let run = hw + 1.5; let (e, r) = (vec3(run, ev - 0.55, 0.0), vec3(0.0, rg, 0.0)); let sl = e.distance(r); let ang = (r.y - e.y).atan2(run); let mz = (z0 + z1) * 0.5; let len = z1 - z0 + 2.6; k.mir(|k| { k.at(t(run * 0.5, (e.y + r.y) * 0.5, mz) * rz(-ang), |k| { k.b(vec3(0.0, 0.1, 0.0), vec3(sl, 0.26, len), 0.04, PLANK_I); k.b(vec3(sl * 0.5 - 0.1, 0.12, 0.0), vec3(0.24, 0.42, len + 0.1), 0.05, CORAL); let m = if k.lod == 2 { 2 } else { 5 }; for i in 0..m { let q = hash2(i, 5, 60 + m as u32); let w = len / m as f32; k.rb(vec3(0.1 + 0.34 * q, 0.44, -len * 0.5 + (i as f32 + 0.5) * w), vec3(sl - 0.1 + 0.3 * q, 0.52 + 0.14 * q, w + 0.24), 0.2, 2, SNOW) } k.sb(vec3(0.0, 0.3, 0.0), vec3(sl, 0.7, len)) }); if k.hi() { for i in 0..5 { let z = z0 - 1.0 + i as f32 * 3.7; k.beam(vec3(run - 0.3, e.y - 0.05, z), vec3(0.1, rg - 0.35, z), 0.18, 0.26, 0.03, LOG_D) } } });
    k.b(vec3(0.0, rg + 0.42, mz), vec3(0.42, 0.42, len + 0.5), 0.08, CORAL); for z in [z0 - 1.55, z1 + 1.55] { k.b(vec3(0.0, rg + 0.5, z), vec3(0.6, 1.0, 0.3), 0.08, CORAL) }
    // gables: truss in front, boarding and the name at the back, towards the tarn
    k.b(vec3(0.0, (ev + rg) * 0.5, -5.7), vec3(0.4, rg - ev, 0.4), 0.05, CORAL); k.mir(|k| k.beam(vec3(0.0, ev + 1.0, -5.7), vec3(3.9, ev + 3.0, -5.7), 0.28, 0.3, 0.04, LOG_D)); let g = [vec2(-hw - 0.2, 0.0), vec2(hw + 0.2, 0.0), vec2(0.0, rg - ev - 0.25)]; k.ex(&g, 0.2, 0.0, t(0.0, ev + 0.05, 6.8), PLANK_I);
    k.at(t(0.0, 0.0, 0.0) * ry(PI), |k| { k.board(vec3(0.0, ev + 1.55, -7.05), 7.4, 1.7, 0.16, INK, Some(CREAM)); k.text(vec3(0.0, ev + 1.62, -7.14), "ZENITH", 1.12, 0.06, CREAM); });
    for x in [-4.9f32, 4.9] { k.c(vec3(x, ev - 0.75, 5.4), 0.26, 0.34, 0.24, 10, 0.03, LAMP) } k.mir(|k| cap(k, vec3(hw + 0.2, 0.62, 6.9), vec3(1.7, 0.4, 1.6)));
}

// ---------- storm houses ----------
/// Shelter dug into the slope: origin on the threshold, front -Z, 10.6 m deep, grown over with snow. A battered portal 1.8 m thick, two coral leaves: one swung out with a drift against it, one ajar. Inside, a stair climbs to a hood that opens uphill (+Z) on the roof.
/// One straight stair: in at the foot, out of the hatch.
fn storm_house(k: &mut K) { house(k, 0) }
/// The stair with a firing slit over the tarn.
fn storm_window(k: &mut K) { house(k, 1) }
/// Its upper door is snowed in; the crew dug a way out to the side, over duckboards.
fn storm_blind(k: &mut K) { house(k, 2) }
/// Two rows of a skirt of snow, metres outside the sheet. It bends down like a drift, 0.7 m and then 3.6 m, so a falling slope shows a round shoulder and no cut edge.
const SKIRT: [f32; 2] = [0.7, 1.6];
/// Outer rows of a sheet of snow on the sides that are open (start, end): there the slope may fall away, and one would look in under the edge.
fn skirted(mut rows: Vec<f32>, open: (bool, bool)) -> Vec<f32> {
    if open.0 { let r = rows[0]; for d in SKIRT { rows.insert(0, r - d) } }
    if open.1 { let r = rows[rows.len() - 1]; for d in SKIRT { rows.push(r + d) } }
    rows
}
/// Bunker of the storm houses, 9.6 x 10.6 m, door to -Z, floor at y = 0, landing at 4.15. `kind`: 0 straight, 1 with the slit, 2 snowed in above.
fn house(k: &mut K, kind: u8) {
    let (hw, dp, h) = (4.8f32, 10.6f32, 3.35f32); const RT: f32 = 4.15; const TOP: f32 = 4.7; k.jit = 0.03;
    // portal: side profile leans back with height; two jambs and a lintel, all of the same section
    let face = |y: f32| -1.75 + 0.27 * y; let slab = |k: &mut K, x0: f32, x1: f32, y0: f32, y1: f32, out: f32, p: S| { let o = [vec2(-0.8, y0), vec2(-0.8, y1), vec2(-face(y1) + out, y1), vec2(-face(y0) + out, y0)]; let mut o = o; o.reverse(); k.ex(&o, x1 - x0, 0.1, t((x0 + x1) * 0.5, 0.0, 0.0) * ry(PI * 0.5), p) };
    slab(k, -hw, -1.65, -1.2, TOP, 0.0, CONC); if kind == 1 { for (x0, x1, y0, y1) in [(1.45f32, 2.3f32, -1.2f32, TOP), (3.85, hw, -1.2, TOP), (2.3, 3.85, -1.2, 1.12), (2.3, 3.85, 2.3, TOP)] { slab(k, x0, x1, y0, y1, 0.0, CONC) } slab(k, 2.1, 4.05, 1.0, 1.14, 0.16, CORAL); slab(k, 2.1, 4.05, 2.28, 2.46, 0.3, INK) } else { slab(k, 1.45, hw, -1.2, TOP, 0.0, CONC) } slab(k, -1.75, 1.55, 2.8, TOP, 0.0, CONC); slab(k, -2.45, 2.25, 2.78, 3.42, 0.32, INK); slab(k, -2.45, 2.25, 3.5, 3.66, 0.2, CORAL); for (x0, x1) in [(-2.4f32, -1.72f32), (1.52, 2.2)] { slab(k, x0, x1, -0.4, 2.78, 0.2, INK) } for x in [-4.35f32, 4.35] { slab(k, x - 0.4, x + 0.4, -1.2, 3.3, 0.55, CONC_D) }
    k.sb(vec3(-3.22, 1.75, -0.1), vec3(3.15, 5.9, 1.9)); if kind == 1 { k.sb(vec3(1.87, 1.75, -0.1), vec3(0.85, 5.9, 1.9)); k.sb(vec3(4.33, 1.75, -0.1), vec3(0.95, 5.9, 1.9)); k.sb(vec3(3.08, -0.05, -0.1), vec3(1.6, 2.3, 1.9)); k.sb(vec3(3.08, 3.5, -0.1), vec3(1.6, 2.4, 1.9)) } else { k.sb(vec3(3.12, 1.75, -0.1), vec3(3.35, 5.9, 1.9)) } k.sb(vec3(-0.1, 3.75, -0.1), vec3(3.4, 1.9, 1.9));
    k.at(t(-0.1, 4.2, face(4.2) - 0.03) * rx(0.264), |k| { k.board(Vec3::ZERO, 1.5, 0.66, 0.08, INK, None); k.mark(vec3(0.0, -0.2, -0.05), 0.42, 0.04, CREAM) });
    // leaves, 0.38 thick. `leaf`: hinge edge at the origin, reaches +X, outer side -Z
    let leaf = |k: &mut K, name: bool| { k.b(vec3(0.76, 1.38, 0.0), vec3(1.5, 2.74, 0.38), 0.1, CORAL); for y in [0.34f32, 2.42] { k.b(vec3(0.76, y, -0.2), vec3(1.42, 0.26, 0.12), 0.04, INK); k.c(vec3(-0.02, y - 0.24, -0.1), 0.15, 0.15, 0.48, 10, 0.03, GALV) } k.b(vec3(0.76, 1.38, -0.21), vec3(0.22, 2.0, 0.08), 0.03, INK); for y in [0.5f32, 2.26] { k.b(vec3(0.76, y, 0.2), vec3(1.36, 0.22, 0.08), 0.03, CREAM) } k.beam(vec3(0.2, 0.62, 0.2), vec3(1.3, 2.14, 0.2), 0.08, 0.2, 0.03, CREAM);
        if name { k.b(vec3(0.76, 1.52, -0.25), vec3(1.3, 0.46, 0.06), 0.02, CREAM); k.text(vec3(0.76, 1.52, -0.285), "SHUT IT", 0.24, 0.025, INK) } k.at(t(1.2, 0.98, -0.32) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.2, 0.035, 12, AMBER); k.rod(vec3(-0.2, 0.0, 0.0), vec3(0.2, 0.0, 0.0), 0.028, 5, AMBER) }); k.sb(vec3(0.76, 1.38, 0.0), vec3(1.5, 2.74, 0.4)) };
    k.at(t(-1.85, 0.0, -1.98) * ry(2.45), |k| leaf(k, false)); k.at(t(1.6, 0.0, -1.98) * Mat4::from_scale(vec3(-1.0, 1.0, 1.0)) * ry(0.34), |k| leaf(k, false));
    // the name plate is fixed to the jamb, readable whatever the leaves do
    for x in [-3.35f32, 3.35] { k.at(t(x, 3.45, face(3.45) - 0.02) * rx(0.264), |k| { k.b(Vec3::ZERO, vec3(1.3, 0.56, 0.1), 0.03, INK); k.b(vec3(0.0, 0.0, -0.04), vec3(1.08, 0.34, 0.06), 0.0, WARM); for x in [-0.27f32, 0.27] { k.b(vec3(x, 0.0, -0.07), vec3(0.07, 0.36, 0.05), 0.0, INK) } }) }
    if kind == 0 { k.at(t(3.2, 1.85, face(1.85) - 0.03) * rx(0.264), |k| { k.board(Vec3::ZERO, 1.42, 0.56, 0.07, CREAM, Some(INK)); k.text(vec3(0.0, 0.0, -0.045), "SHUT IT", 0.25, 0.025, INK) }) }
    // at the blind a yard fence hides that wall: the plate hangs on the leaf that nobody ever shut
    if kind == 2 { k.at(t(1.6, 0.0, -1.98) * ry(-0.34), |k| { k.board(vec3(-0.76, 1.72, -0.29), 1.36, 0.5, 0.06, CREAM, Some(INK)); k.text(vec3(-0.76, 1.72, -0.33), "SHUT IT", 0.24, 0.025, INK) }) }
    for x in [-2.06f32, 1.86] { k.at(t(x, 0.0, face(0.0) - 0.24) * rx(0.264), |k| k.bands(vec3(0.0, 0.0, 0.0), vec3(0.0, 2.8, 0.0), 0.12, 8)) } k.c(vec3(-0.1, 2.52, -0.95), 0.2, 0.26, 0.26, 10, 0.03, LAMP);
    // walls, floor, back, roof with the stairwell left open (x 2.2..4.2, z 4.6..10.6)
    for sd in [-1.0f32, 1.0] { k.b(vec3(sd * (hw - 0.3), 1.5, dp * 0.5 + 0.3), vec3(0.6, 5.0, dp - 0.6), 0.0, CONC_D); k.sb(vec3(sd * (hw - 0.3), 1.5, dp * 0.5 + 0.3), vec3(0.6, 5.0, dp - 0.6)) } k.b(vec3(0.0, 1.5, dp - 0.3), vec3(hw * 2.0, 5.0, 0.6), 0.0, CONC_D); k.sb(vec3(0.0, 1.4, dp - 0.3), vec3(hw * 2.0, 5.2, 0.6)); k.b(vec3(0.0, -0.06, dp * 0.5 - 0.9), vec3(hw * 2.0, 0.2, dp + 1.8), 0.0, s(Mat::WoodPlanks, 0xA88C6C)); k.sb(vec3(0.0, -0.1, dp * 0.5 - 0.9), vec3(hw * 2.0, 0.24, dp + 1.8));
    for (x0, x1, z0, z1) in [(-hw, 2.2f32, 0.6f32, dp), (4.2, hw, 0.6, dp), (2.2, 4.2, 0.6, 4.6)] { let (c, s) = (vec3((x0 + x1) * 0.5, (h + RT) * 0.5, (z0 + z1) * 0.5), vec3(x1 - x0, RT - h, z1 - z0)); k.b(c, s, 0.0, CONC); k.sb(c, s) }
    // one body of snow over everything: deep on the roof, a cornice over the portal, long shoulders to both sides
    let hgt = |x: f32, z: f32, mid: bool| { let n = fbm2(vec2(x * 0.22, z * 0.25), 3, 15); let a = 1.0 - smoothstep(hw - 0.7, hw + 5.6, x.abs()); let back = 1.0 - 0.25 * smoothstep(dp - 1.0, dp + 2.5, z); let front = if mid { 1.0 } else { smoothstep(-2.9, 1.0, z) }; -1.4 + (TOP + 1.95 + 0.7 * n) * a.powf(1.15) * back * (0.12 + 0.88 * front) };
    let st = if k.hi() { 0.62 } else if k.lod == 1 { 1.2 } else { 2.4 }; for (x0, x1, z0, z1) in [(-hw - 5.6, -hw + 0.1, -3.2f32, dp + 2.4), (-hw, 2.05, -1.0, dp + 2.4), (2.05, 4.35, -1.0, 4.4), (4.35, hw, -1.0, if kind == 2 { 8.9 } else { dp + 2.4 }), (hw - 0.1, hw + 5.6, -3.2, if kind == 2 { 8.9 } else { dp + 2.4 })] { let (nx, nz) = ((((x1 - x0) / st).ceil() as usize).max(1), ((z1 - z0) / st).ceil() as usize); let edge = x0.abs().max(x1.abs()) <= hw + 0.01; let (open_z, open_x) = ((!edge, z1 > dp), (x0 < -hw - 1.0, x1 > hw + 1.0));
        k.put(grid(&skirted(lin(z0, z1, nz), open_z), &skirted(lin(x0, x1, nx), open_x), 180.0, |z, x| { let (iz, ix) = (z.clamp(z0, z1), x.clamp(x0, x1)); let y = hgt(ix, iz, edge) - vec2(x - ix, z - iz).length_squared() * 1.4; let q = if edge { ((z + 1.0) / 1.1).clamp(0.0, 1.0) } else { 1.0 }; vec3(x, if edge { TOP - 0.06 + (y - TOP + 0.06) * (1.0 - (1.0 - q) * (1.0 - q)).sqrt() } else { y }, z) }), SNOW) }
    // the banks beside the walls are solid as steps: on a plate as steep as the snow people sank in
    for sd in [-1.0f32, 1.0] { let (z, d) = if kind == 2 && sd > 0.0 { (4.4, 9.0) } else { (5.4, dp + 0.6) }; for (x, top) in [(5.0f32, 4.6f32), (5.8, 3.75), (6.6, 2.6), (7.4, 1.35), (8.2, 0.2)] { k.sb(vec3(sd * x, (top - 0.9) * 0.5, z), vec3(0.8, top + 0.9, d)) } } k.sb(vec3(-1.3, TOP + 0.1, 5.4), vec3(7.0, 0.9, dp - 0.4)); k.sb(vec3(3.2, TOP + 0.1, 2.4), vec3(2.0, 0.9, 4.2));
    // the drift against the open leaf, blown round it into the doorway
    k.at(t(-3.7, -0.25, -3.0) * ry(PI * 0.5 + 0.25), |k| { heap(k, 5.6, 4.6, 1.75, 21, 0.0); k.sramp(vec3(-1.9, 0.0, 0.0), vec3(0.5, 1.3, 0.0), 3.2, 0.9) }); k.at(t(3.9, -0.3, -2.7) * ry(PI * 0.5 - 0.2), |k| heap(k, 4.8, 3.4, 1.0, 5, 0.0));
    // stair to the hood
    let (a, b) = (vec3(3.2, 0.0, 4.2), vec3(3.2, RT, 9.9)); let n = if k.hi() { 14 } else { 7 }; for i in 0..n { let q = a.lerp(b, (i as f32 + 0.5) / n as f32); k.b(q - Vec3::Y * 0.06, vec3(1.9, 0.14, 5.7 / n as f32 + 0.05), 0.02, PLANK) } k.beam(a + vec3(-0.98, -0.15, 0.0), b + vec3(-0.98, -0.15, 0.0), 0.12, 0.4, 0.02, LOG); k.sramp(a, b, 1.95, 0.3); k.b(vec3(3.2, RT - 0.05, 10.6), vec3(2.2, 0.2, 1.6), 0.02, PLANK); k.sb(vec3(3.2, RT - 0.1, 10.6), vec3(2.2, 0.2, 1.6));
    for x in [2.12f32, 4.28] { if kind == 2 && x > 3.0 { k.b(vec3(x, RT + 0.65, 7.4), vec3(0.26, 1.4, 3.4), 0.04, LOG); k.b(vec3(x, RT + 1.35, 9.2), vec3(0.3, 2.8, 0.3), 0.04, LOG); k.b(vec3(x, RT + 1.35, 11.35), vec3(0.3, 2.8, 0.3), 0.04, LOG); k.sb(vec3(x, RT + 0.65, 7.6), vec3(0.26, 1.5, 3.2)); k.sb(vec3(x, RT + 1.3, 11.4), vec3(0.3, 2.8, 0.3)); continue } k.ex(&[vec2(0.0, 0.0), vec2(0.0, 2.75), vec2(-3.4, 2.75), vec2(-6.2, 0.75), vec2(-6.2, 0.0)], 0.26, 0.04, t(x, RT - 0.05, 11.2) * ry(-PI * 0.5), LOG); k.sb(vec3(x, RT + 1.3, 9.5), vec3(0.26, 2.8, 3.4)); k.sb(vec3(x, RT + 0.7, 6.4), vec3(0.26, 1.6, 2.8)) }
    k.b(vec3(3.2, RT + 2.78, 9.4), vec3(3.0, 0.24, 3.9), 0.05, INK); k.br(vec3(3.2, RT + 1.72, 6.25), vec3(2.8, 0.2, 3.5), 0.04, Quat::from_rotation_x(-0.62), INK); k.b(vec3(3.2, RT + 2.82, 11.4), vec3(3.1, 0.34, 0.18), 0.04, CORAL); cap(k, vec3(3.2, RT + 2.86, 9.2), vec3(2.9, 0.6, 4.0)); k.rbr(vec3(3.2, RT + 2.0, 6.0), vec3(2.8, 0.5, 3.4), 0.22, 2, Quat::from_rotation_x(-0.62), SNOW); k.sb(vec3(3.2, RT + 2.9, 9.4), vec3(3.0, 0.5, 3.9)); k.sbr(vec3(3.2, RT + 1.85, 6.15), vec3(2.8, 0.5, 3.5), Quat::from_rotation_x(-0.62));
    // the slit: a bench to stand on, a spyglass on a stand, the shutter propped up with a stick
    if kind == 1 { k.at(t(3.08, 2.5, -1.3) * rx(-0.95), |k| k.b(vec3(0.0, 0.0, -0.45), vec3(1.6, 0.1, 0.95), 0.03, CORAL)); k.rod(vec3(3.7, 1.16, -1.35), vec3(3.7, 2.95, -2.0), 0.035, 6, AMBER); k.rod(vec3(3.45, 0.0, 1.35), vec3(3.45, 1.35, 1.35), 0.05, 7, INK); for a in 0..3 { let a = a as f32 * PI * 2.0 / 3.0; k.rod(vec3(3.45, 0.35, 1.35), vec3(3.45 + 0.36 * a.cos(), 0.0, 1.35 + 0.36 * a.sin()), 0.03, 5, INK) } k.rod(vec3(3.45, 1.4, 1.65), vec3(3.45, 1.5, 0.75), 0.075, 9, AMBER); k.rod(vec3(3.45, 1.5, 0.78), vec3(3.45, 1.53, 0.6), 0.1, 9, INK) }
    // snowed in: the door is still there, bent, with light in its joints, and the drift has come through; the way out is dug to the right
    if kind == 2 {
        for i in 0..5 { let x = 2.42 + i as f32 * 0.39; k.b(vec3(x, RT + 1.25, 11.35 + 0.05 * (i % 2) as f32), vec3(0.34, 2.5, 0.1), 0.02, CORAL.k(0.86 + 0.07 * (i % 3) as f32)) } for y in [0.5f32, 2.0] { k.b(vec3(3.2, RT + y, 11.26), vec3(2.0, 0.18, 0.08), 0.02, INK) } k.sb(vec3(3.2, RT + 1.3, 11.5), vec3(2.4, 2.8, 0.4)); k.b(vec3(3.2, RT + 2.55, 11.2), vec3(1.7, 0.08, 0.06), 0.0, WARM);
        k.at(t(2.75, RT - 0.12, 11.0) * ry(0.1), |k| heap(k, 1.5, 1.5, 0.8, 9, 0.0)); k.at(t(3.2, RT - 0.7, 13.2), |k| { heap(k, 8.4, 5.4, 3.5, 4, 0.0) }); k.sb(vec3(2.6, RT + 0.6, 13.0), vec3(5.4, 2.6, 2.2));
        for i in 0..7 { k.b(vec3(4.5 + i as f32 * 0.5, RT - 0.03, 10.3), vec3(0.42, 0.1, 1.7), 0.02, BOARD.k(0.9 + 0.05 * (i % 3) as f32)) } for z in [9.7f32, 10.9] { k.beam(vec3(4.2, RT - 0.2, z), vec3(7.4, RT - 0.2, z), 0.16, 0.22, 0.02, LOG) } k.sb(vec3(6.1, RT - 0.14, 10.3), vec3(3.8, 0.28, 1.8));
        k.at(t(6.9, RT - 1.2, 8.3) * ry(0.12), |k| heap(k, 6.6, 2.6, 2.4, 6, 0.0)); k.sb(vec3(6.4, RT, 8.3), vec3(3.6, 1.8, 1.0)); k.b(vec3(4.62, RT - 1.2, 9.05), vec3(0.6, 3.4, 0.5), 0.1, SNOW);
        for (x, y, r) in [(5.2f32, 0.75f32, 0.5f32), (5.55, 0.72, 0.62)] { k.rod(vec3(x, RT + y - 0.7, 9.35), vec3(x + 0.08, RT + y + 0.6, 9.1), 0.03, 6, BOARD); k.b(vec3(x, RT + y - 0.62, 9.38), vec3(0.3, 0.4, 0.05), 0.02, CORAL.k(r + 0.4)) } k.c(vec3(4.28, RT + 2.3, 9.42), 0.13, 0.13, 0.24, 9, 0.02, LAMP)
    }
    // boarded to the shoulder, coats on pegs, tins on a shelf, wood by the stove
    for sd in [-1.0f32, 1.0] { let n = if k.hi() { 13 } else { 4 }; let w = 8.6 / n as f32; for i in 0..n { let q = hash2(i, sd as i32, 12); k.b(vec3(sd * (hw - 0.64), 0.72, 0.95 + (i as f32 + 0.5) * w), vec3(0.07, 1.42, w - 0.02), 0.0, BOARD.k(0.88 + 0.24 * q)) } k.b(vec3(sd * (hw - 0.66), 1.47, 5.25), vec3(0.12, 0.09, 8.6), 0.02, CREAM) }
    for (i, c) in [CORAL, TEAL, AMBER].into_iter().enumerate() { let z = 3.2 + i as f32 * 0.62; k.rod(vec3(-4.2, 2.06, z), vec3(-3.98, 2.1, z), 0.03, 5, GALV); k.lathe(vec3(-4.06, 1.0, z), &[(0.2, 0.0), (0.23, 0.35), (0.19, 0.8), (0.07, 1.06)], 9, c.mat(Mat::Fabric)) }
    k.b(vec3(-4.02, 2.0, 7.0), vec3(0.42, 0.07, 1.9), 0.02, PLANK); if k.hi() { for i in 0..5 { k.c(vec3(-4.02, 2.035, 6.25 + i as f32 * 0.36), 0.12, 0.12, 0.26 + 0.05 * (i % 2) as f32, 9, 0.02, [CREAM, CORAL, STEEL, AMBER, CREAM][i]) } } for i in 0..7 { let (x, y) = ([-2.55f32, -2.3, -2.05, -1.8, -2.42, -2.17, -2.3][i], [0.16f32, 0.16, 0.16, 0.16, 0.38, 0.38, 0.6][i]); k.rod(vec3(x, y, 9.1), vec3(x, y, 9.9), 0.125, 7, TIMBER_D) }
    // inside: stove, bench, weather board, lamp
    k.c(vec3(-3.4, 0.05, 8.8), 0.5, 0.42, 1.15, 12, 0.05, INK); k.b(vec3(-3.4, 0.6, 8.36), vec3(0.42, 0.36, 0.12), 0.04, S { c: [255, 150, 70], ..LAMP }); k.pipe(&[vec3(-3.4, 1.2, 8.8), vec3(-3.4, 6.7, 8.8)], 0.0, 0.15, 8, GALV); k.c(vec3(-3.4, 6.7, 8.8), 0.34, 0.14, 0.26, 10, 0.02, CORAL); k.sc(vec3(-3.4, 0.0, 8.8), 0.5, 1.2); k.b(vec3(-4.0, 0.48, 4.6), vec3(0.62, 0.1, 4.2), 0.02, PLANK); for z in [3.0f32, 6.2] { k.b(vec3(-4.0, 0.22, z), vec3(0.5, 0.44, 0.12), 0.02, LOG) } k.sb(vec3(-4.0, 0.26, 4.6), vec3(0.62, 0.52, 4.2)); k.c(vec3(-1.2, h - 0.34, 4.6), 0.3, 0.2, 0.26, 10, 0.03, LAMP); if k.hi() { k.at(t(0.0, 1.9, dp - 0.65), |k| { k.board(Vec3::ZERO, 2.2, 1.2, 0.06, CREAM, Some(INK)); k.line(&[vec2(-0.8, -0.3), vec2(-0.4, 0.05), vec2(0.0, -0.1), vec2(0.35, 0.3), vec2(0.8, 0.12)], 0.05, 0.02, t(0.0, 0.0, -0.03) * ry(PI), CORAL) }) }
}

// ---------- High Camp ----------
/// The island as the table shows it: rows from north to south, 50 m a letter, `.` = sea, a = 5 m, b = 10 m and so on, after z = 130 m comes A = 135 m. Printed from the fixed map.
const RELIEF: &[&str] = &[
    "........................................",
    "..................ab..............a.....",
    ".........a.......adda...........ac.a....",
    "........ced.aa...cdcb....aba...ada.a....",
    ".......aeedaddaaccccca...cecbacdd.......",
    ".aa..cbadffdddbaccbbbaa..cddddddd.......",
    ".acddehffmkehjccddbbbbbbbdcdddddda......",
    "..aefiliiokhmnfffecccdccddddddddca......",
    "...dekomorkkqsnigedddeeeeeedddddcbeca...",
    "...cdfkqwtnqrrrnheeefggggfeddddddefefa..",
    "...addjoxxwyrrrpfddeffgggfffffffffgffc..",
    ".cdddekptuxxpnmlfccdeffecdfghihgffffca..",
    ".dddeflonntxpkijeccdeefdbcfghigggfffb...",
    ".bcdddiljmrvpjgfeddeedeeceghhhgffffec...",
    "...bcdgklmnsnjgfecceeddddfghhgfefeeedba.",
    "...ddefhhjpojggfeacfeeddefghhfdddeeeedd.",
    "...cddddfhjlihgffacddddeffffecbbbccdca..",
    "....abbcdfgiihfffbaccccdggfdcaaaabba....",
    "......aacdehihfecaaccccdffecaaaaaaa...a.",
    "......aabcdghgecbabccccdeedbaaaaa.......",
    "......aabcdfffedaaaccccdfecba.......a...",
    ".....aabceeeeeedba.aabcdfecaa.......aa..",
    "...baabcdeeeeddcbaa.aabcedcaa.......aa..",
    "..abcbcdeeeeeedcbaa..abcddcaa.......aa..",
    "..acddddeeeffedbaaaa..abddcba.......aa..",
    ".abbbcccddeeedcbaaa.a.abcdcbba.aaa.aba..",
    "..bcbbbbbcdcddcbaa....aacccccbaaaaaaba..",
    "..acbbbbbbcccccbaaaaaa.abcccccbbbbbbba..",
    "...bccbbbbbbbcbbbbbbba.aaccccdccbbbabb..",
    "....aaaabbbbbbbbbbbcba..aacddeedbbbabca.",
    ".....aaaaabbbbbbbbbccba..abceeeecabaaa..",
    "......a..aaabcbbbbbcbaa..aacddddbbaaa...",
    "......aa...abbccbbccba....abcdcbbbba....",
    ".......aa..aabcdddccba....aabbaaaabba...",
    "............aaceeedcba....abbbaaaaabb...",
    "....aba.....aaddeeedb.....abbba.........",
    ".....aa......abbdeed.......aa...........",
    "................bdea....................",
    ".................cda....................",
    "........................................",
];
/// The squall hut: 8.4 x 8.4 m, floor at y = 0, open window bands on all four sides, doorways north and south. In the middle the island cut in ice, a needle at rest over it.
/// What is painted on the table, in world metres, printed from the fixed map. Roads (true = asphalt), river, lakes (x, z, half sizes), places (x, z, radius).
const ROADS: &[(bool, &[(i16, i16)])] = &[(true, &[(476, -90), (403, -101), (259, -42), (165, -30)]), (true, &[(-25, -30), (-174, -12), (-396, 109), (-540, 110)]), (true, &[(100, -145), (137, -261), (128, -378), (153, -460), (321, -580), (390, -600)]), (false, &[(140, -290), (234, -301), (235, -375)]), (true, &[(550, -600), (613, -562), (690, -455)]), (true, &[(700, -345), (713, -289), (700, -243), (672, -196), (620, -163)]), (true, &[(125, -210), (53, -236), (-19, -303), (-165, -305)]), (false, &[(-165, -305), (-264, -284), (-343, -313), (-343, -342), (-239, -377), (-214, -410), (-258, -441), (-364, -442), (-377, -459), (-345, -485)]), (false, &[(128, -380), (-10, -650)]), (false, &[(35, -700), (106, -696), (168, -659), (224, -598), (250, -530)]), (true, &[(-540, 110), (-606, 76), (-601, 34)]), (true, &[(-470, 110), (-482, 221), (-545, 330)]), (true, &[(-545, 330), (-506, 402), (-296, 512), (-110, 520)]), (true, &[(-110, 520), (49, 387), (285, 370)]), (false, &[(-90, 240), (-180, 158), (-260, 40)]), (true, &[(445, 370), (640, 430)]), (true, &[(700, 430), (694, 516), (638, 573), (625, 633)]), (true, &[(100, 25), (220, 204), (365, 310)]), (false, &[(480, -40), (428, 1), (389, 73), (386, 145), (413, 246), (365, 310)]), (false, &[(645, -90), (825, -215)]), (false, &[(-190, 590), (-175, 675), (-85, 780)]), (false, &[(-620, -65), (-748, -270), (-752, -402), (-720, -520)]), (false, &[(-309, 216), (-299, 302), (-226, 367), (-224, 457), (-200, 470), (-171, 630), (-118, 720)])];
const RIVER: &[(i16, i16)] = &[(-95, -292), (-110, -20), (-70, 90), (20, 170), (75, 270), (110, 385), (165, 470), (200, 560), (210, 800)];
const LAKES: &[(f32, f32, f32, f32)] = &[(-95.0, -403.0, 55.0, 85.0), (325.0, -665.0, 45.0, 35.0), (-585.0, -335.0, 40.0, 32.0)];
const TOWNS: &[(f32, f32, f32)] = &[(-330.0, -520.0, 80.0), (-625.0, -10.0, 95.0), (-470.0, 110.0, 90.0), (470.0, -600.0, 110.0), (235.0, -380.0, 95.0), (560.0, -75.0, 110.0), (70.0, -60.0, 110.0), (-20.0, -700.0, 90.0), (-95.0, -290.0, 95.0), (-190.0, 520.0, 110.0), (610.0, 705.0, 110.0), (700.0, 430.0, 90.0), (365.0, 370.0, 100.0), (-660.0, 345.0, 135.0), (700.0, -400.0, 95.0), (-30.0, 270.0, 90.0)];
/// Side of the land on the table in metres, the level of its sea, and where the squall hut stands on the island.
const LAND: f32 = 2.98;
const SEA: f32 = 0.982;
const HERE: Vec2 = vec2(-553.0, -477.0);

/// Height of the model in steps of 5 m at a cell position, smoothed over three cells, so that the coast is a curve.
fn relief(i: f32, j: f32) -> f32 {
    let g = |i: i32, j: i32| if i < 0 || j < 0 { 0.0 } else { RELIEF.get(j as usize).and_then(|r| r.as_bytes().get(i as usize)).map_or(0.0, |c| match c { b'a'..=b'z' => (c - b'a' + 1) as f32, b'A'..=b'Z' => (c - b'A' + 27) as f32, _ => 0.0 }) };
    let w = |f: f32| [0.5 * (0.5 - f) * (0.5 - f), 0.75 - f * f, 0.5 * (0.5 + f) * (0.5 + f)]; let (a, b) = (i.round(), j.round()); let (u, v) = (w(i - a), w(j - b));
    (0..3).map(|y| (0..3).map(|x| g(a as i32 + x - 1, b as i32 + y - 1) * u[x as usize] * v[y as usize]).sum::<f32>()).sum()
}
/// The island on the squall table: white land that rises out of the dark sea along a smooth shore, roads, river and towns painted on, and a flag where the reader stands.
fn model_island(k: &mut K) {
    let n = match k.lod { 0 => 46, 1 => 26, _ => 14 }; let cells = RELIEF.len() as f32 - 1.0;
    let y = |x: f32, z: f32| { let h = relief(x * cells, z * cells) - 0.42; if h < 0.0 { SEA + 0.07 * h } else { SEA + 0.018 * (h * 2.5).min(1.0) + 0.0145 * h } };
    k.put(grid(&lin(0.0, 1.0, n), &lin(0.0, 1.0, n), 34.0, |z, x| vec3((x - 0.5) * LAND, y(x, z), (z - 0.5) * LAND)), ICE_L); if k.lod > 1 { return }
    // paint lies on the triangles of the land, not on the curve they stand for
    let m = n as f32; let top = |p: Vec2, up: f32| { let q = (p / LAND + 0.5).clamp(Vec2::ZERO, Vec2::splat(0.9999)) * m; let c = q.floor(); let (x, z) = (q.x - c.x, q.y - c.y); let e = |a: f32, b: f32| y((c.x + a) / m, (c.y + b) / m); let (o, d) = (e(0.0, 0.0), e(1.0, 1.0)); let h = if z >= x { let b = e(0.0, 1.0); o + z * (b - o) + x * (d - b) } else { let b = e(1.0, 0.0); o + x * (b - o) + z * (d - b) }; vec3(p.x, h.max(SEA) + up, p.y) };
    let at = |x: f32, z: f32| (vec2(x, z) + 1000.0 - 25.0) / (50.0 * cells) * LAND - LAND * 0.5;
    let line = |k: &mut K, pts: &[(i16, i16)], w: f32, up: f32, c: S| { let step = if k.hi() { 0.03 } else { 0.08 }; let mut l: Vec<Vec2> = vec![]; for s in pts.windows(2) { let (a, b) = (at(s[0].0 as f32, s[0].1 as f32), at(s[1].0 as f32, s[1].1 as f32)); let c = (a.distance(b) / step).ceil().max(1.0) as i32; for i in 0..c { l.push(a.lerp(b, i as f32 / c as f32)) } } if let Some(e) = pts.last() { l.push(at(e.0 as f32, e.1 as f32)) } if l.len() < 2 { return }
        let last = l.len() - 1; k.put(grid(&lin(0.0, last as f32, last), &[-0.5, 0.5], 60.0, |u, v| { let i = u.round() as usize; let d = (l[(i + 1).min(last)] - l[i.saturating_sub(1)]).normalize_or_zero(); top(l[i] + vec2(d.y, -d.x) * v * w, up) }), c) };
    let spot = |k: &mut K, c: Vec2, r: Vec2, up: f32, p: S| { let n = if k.hi() { 16 } else { 8 }; k.put(grid(&lin(0.0, PI * 2.0, n), &[0.0, 0.5, 1.0], 60.0, |a, q| top(c + vec2(a.cos(), a.sin()) * r * q, up)), p) };
    let scale = LAND / (50.0 * cells);
    line(k, RIVER, 0.03, 0.003, ICE_D); for &(x, z, a, b) in LAKES { spot(k, at(x, z), vec2(a, b) * scale, 0.004, ICE_D) }
    for &(x, z, r) in TOWNS { spot(k, at(x, z), Vec2::splat(r * 0.55 * scale), 0.004, CORAL) } for &(asphalt, l) in ROADS { line(k, l, if asphalt { 0.013 } else { 0.009 }, 0.006, if asphalt { INK } else { BOARD }) }
    if k.hi() { for (i, &(x, z, r)) in TOWNS.iter().enumerate() { for j in 0..4 { let a = j as f32 * 1.57 + hash2(i as i32, j, 71); let p = top(at(x, z) + vec2(a.sin(), a.cos()) * r * 0.34 * scale, 0.012); k.b(p, vec3(0.034, 0.03, 0.026), 0.0, CREAM) } } }
    let f = top(at(HERE.x, HERE.y), 0.0); k.rod(f, f + Vec3::Y * 0.36, 0.007, 5, INK); k.b(f + vec3(0.082, 0.31, 0.0), vec3(0.15, 0.09, 0.006), 0.0, CORAL); k.c(f + Vec3::Y * 0.365, 0.012, 0.011, 0.02, 6, 0.0, AMBER);
}
/// Boards of the watch room, three lengths with staggered joints, worn pale where everybody walks round the table, and a mat at each door.
fn floor(k: &mut K, r: f32) {
    if !k.hi() { k.b(vec3(0.0, -0.05, 0.0), vec3(r * 2.0, 0.1, r * 2.0), 0.0, PLANK); return }
    k.b(vec3(0.0, -0.075, 0.0), vec3(r * 2.0, 0.09, r * 2.0), 0.0, PLANK.k(0.3)); let n = 20; let w = r * 2.0 / n as f32;
    for i in 0..n { let x = -r + (i as f32 + 0.5) * w; let j = 0.9 * (hash2(i, 3, 141) - 0.5); let cuts = [-r, -r * 0.36 + j, r * 0.34 - j * 0.7, r]; for q in 0..3 { let (a, b) = (cuts[q], cuts[q + 1]); let worn = 0.2 * (1.0 - smoothstep(0.5, 1.1, (vec2(x, (a + b) * 0.5).abs().max_element() - 2.3).abs())); k.b(vec3(x, -0.05 + 0.006 * hash2(i, q as i32, 142), (a + b) * 0.5), vec3(w - 0.022, 0.09, b - a - 0.02), 0.0, PLANK.k(0.78 + 0.2 * hash2(i, q as i32, 143) + worn)) } }
    for z in [-1.0f32, 1.0] { k.b(vec3(0.0, 0.012, z * 3.3), vec3(1.9, 0.024, 0.95), 0.0, INK.mat(Mat::Fabric)); for x in [-0.62f32, -0.31, 0.0, 0.31, 0.62] { k.b(vec3(x, 0.016, z * 3.3), vec3(0.13, 0.024, 0.93), 0.0, (if x == 0.0 { CREAM } else { CORAL.k(0.85) }).mat(Mat::Fabric)) } }
}
/// The needle over the table, a mesh of its own so that it can be turned. Origin = its hinge, at (0, 2.6, 0) of `squall_hut`; -Y is the way it points, at rest straight down; the point is 1.10 m from the hinge. Only what swings: the fixed rod above belongs to the hut.
fn squall_needle(k: &mut K) {
    k.ball(Vec3::ZERO, 0.035, 8, AMBER); k.rod(Vec3::ZERO, vec3(0.0, -0.67, 0.0), 0.014, 6, CHROME); k.c(vec3(0.0, -0.69, 0.0), 0.05, 0.05, 0.06, 10, 0.0, AMBER); k.lathe(vec3(0.0, -1.10, 0.0), &[(0.0, 0.0), (0.035, 0.2), (0.11, 0.33), (0.05, 0.41), (0.0, 0.43)], 12, CORAL);
}
fn squall_hut(k: &mut K) {
    let (r, sill, head, eave) = (4.2f32, 0.95f32, 2.5f32, 3.1f32); k.jit = 0.02;
    k.b(vec3(0.0, -0.95, 0.0), vec3(r * 2.0 + 0.5, 1.7, r * 2.0 + 0.5), 0.12, CONC_D); floor(k, r + 0.1); k.sb(vec3(0.0, -0.9, 0.0), vec3(r * 2.0 + 0.5, 1.8, r * 2.0 + 0.5));
    for i in 0..4 { let door = i % 2 == 0; k.at(ry(i as f32 * PI * 0.5), |k| {
        let z = -r + 0.12; let spans: &[(f32, f32)] = if door { &[(-r, -1.15), (1.15, r)] } else { &[(-r, r)] };
        for &(a, b) in spans { let (c, w) = ((a + b) * 0.5, b - a); k.b(vec3(c, sill * 0.5, z), vec3(w, sill, 0.24), 0.03, CORAL); k.b(vec3(c, sill + 0.05, z - 0.06), vec3(w, 0.12, 0.46), 0.03, CREAM); k.sb(vec3(c, sill * 0.5 + 0.05, z), vec3(w, sill + 0.1, 0.26)); k.b(vec3(c, 0.3, z + 0.15), vec3(w - 0.1, 0.5, 0.05), 0.0, BOARD);
            let n = if door { 1 } else { 3 }; for j in 1..n { let x = a + w * j as f32 / n as f32; k.b(vec3(x, (sill + head) * 0.5, z), vec3(0.14, head - sill, 0.16), 0.02, INK); k.sb(vec3(x, (sill + eave) * 0.5, z), vec3(0.14, eave - sill, 0.16)) } }
        if door { for x in [-1.15f32, 1.15] { k.b(vec3(x, head * 0.5, z), vec3(0.2, head, 0.3), 0.03, INK); k.sb(vec3(x, head * 0.5, z), vec3(0.2, head, 0.3)) } k.at(t(0.0, 2.82, z - 0.16), |k| { k.board(Vec3::ZERO, 3.5, 0.48, 0.06, INK, None); k.text(vec3(0.0, 0.0, -0.04), "SQUALL TABLE", 0.25, 0.025, CREAM) }); k.b(vec3(0.0, -0.3, -r - 0.7), vec3(2.4, 0.3, 1.1), 0.04, PLANK); k.sb(vec3(0.0, -0.32, -r - 0.7), vec3(2.4, 0.3, 1.1)); k.sramp(vec3(0.0, -0.95, -r - 2.6), vec3(0.0, -0.17, -r - 1.2), 2.4, 0.4); k.b(vec3(0.0, -0.62, -r - 1.7), vec3(2.4, 0.3, 0.9), 0.04, PLANK) }
        k.b(vec3(0.0, (head + eave) * 0.5, z), vec3(r * 2.0, eave - head, 0.26), 0.03, CORAL); // over a window the beam is solid only above 2.87 m: whoever stands on the sill has the 1.8 m he needs and is not pressed into the wall
        k.sb(vec3(0.0, 2.985, z), vec3(r * 2.0, 0.23, 0.26)); if door { k.sb(vec3(0.0, (head + eave) * 0.5, z), vec3(2.5, eave - head, 0.26)) } k.b(vec3(r - 0.14, eave * 0.5, -r + 0.14), vec3(0.42, eave, 0.42), 0.05, INK); k.sb(vec3(r - 0.14, eave * 0.5, -r + 0.14), vec3(0.42, eave, 0.42));
        // one slope of the roof with its snow, thinner towards the ridge where the wind takes it
        let e = r + 0.75; for (dy, m, s) in [(0.0f32, INK, 1.0f32), (0.34, SNOW, 0.97)] { let n = if k.hi() { 10 } else { 4 }; k.put(grid(&lin(-1.0, 1.0, n), &lin(0.0, 1.0, n), 60.0, |u, v| { let q = 1.0 - v * 0.9; let sag = if dy > 0.0 { 0.16 * fbm2(vec2(u * 2.0 + i as f32 * 7.0, v * 2.0), 2, 77) - 0.34 * (1.0 - smoothstep(0.0, 0.12, v)) } else { 0.0 }; vec3(-u * e * q * s, eave + 0.1 + v * 2.05 + dy + sag, -e * q * s) }), m) } k.b(vec3(0.0, eave + 0.05, -e + 0.06), vec3(e * 2.0, 0.26, 0.14), 0.03, CORAL)
    }) }
    k.b(vec3(0.0, eave - 0.02, 0.0), vec3(r * 2.0, 0.1, r * 2.0), 0.0, BOARD); k.sb(vec3(0.0, eave + 0.3, 0.0), vec3(r * 2.0 + 1.3, 0.6, r * 2.0 + 1.3)); k.sb(vec3(0.0, eave + 1.2, 0.0), vec3(4.6, 1.4, 4.6)); k.b(vec3(0.0, eave + 2.25, 0.0), vec3(1.15, 0.5, 1.15), 0.06, INK); k.b(vec3(0.0, eave + 2.62, 0.0), vec3(1.5, 0.24, 1.5), 0.08, SNOW); k.rod(vec3(0.0, eave + 2.5, 0.0), vec3(0.0, eave + 4.6, 0.0), 0.05, 7, GALV); k.b(vec3(0.42, eave + 4.35, 0.0), vec3(1.0, 0.34, 0.04), 0.01, CORAL); k.c(vec3(0.0, eave + 4.6, 0.0), 0.16, 0.16, 0.22, 9, 0.03, LAMP);
    // the table: a block of tarn ice on trestles, sea dark and level, land cut out of clear ice to scale, heights nearly tripled
    for x in [-1.25f32, 1.25] { k.beam(vec3(x, 0.0, -1.2), vec3(x, 0.7, -0.75), 0.14, 0.14, 0.02, LOG); k.beam(vec3(x, 0.0, 1.2), vec3(x, 0.7, 0.75), 0.14, 0.14, 0.02, LOG) } k.b(vec3(0.0, 0.74, 0.0), vec3(3.3, 0.12, 3.3), 0.03, LOG); k.b(vec3(0.0, 0.88, 0.0), vec3(3.12, 0.2, 3.12), 0.03, ICE_D); for i in 0..4 { k.at(ry(i as f32 * PI * 0.5), |k| k.b(vec3(0.0, 0.92, -1.62), vec3(3.4, 0.3, 0.12), 0.03, AMBER)) } k.sb(vec3(0.0, 0.55, 0.0), vec3(3.4, 1.1, 3.4));
    model_island(k);
    // the fixed rod down to the needle's hinge at eave - 0.5 (`squall_needle`), a brass ring round it, and the lamp over the table: its light sits at (0, 2.5, -1.1)
    k.c(vec3(0.0, eave - 0.17, 0.0), 0.07, 0.12, 0.14, 12, 0.01, AMBER); k.rod(vec3(0.0, eave - 0.1, 0.0), vec3(0.0, eave - 0.5, 0.0), 0.018, 6, CHROME); k.sb(vec3(0.0, eave - 0.27, 0.0), vec3(0.06, 0.46, 0.06)); k.rod(vec3(0.0, eave - 0.05, -1.1), vec3(0.0, eave - 0.4, -1.1), 0.012, 5, INK); k.cone(vec3(0.0, eave - 0.38, -1.1), vec3(0.0, eave - 0.58, -1.1), 0.05, 0.24, 14, CORAL); k.c(vec3(0.0, eave - 0.6, -1.1), 0.075, 0.06, 0.11, 10, 0.02, LAMP);
    k.at(t(0.0, eave - 0.1, 0.0), |k| k.ring(Vec3::ZERO, 0.42, 0.035, 14, AMBER)); k.c(vec3(-1.9, eave - 0.5, 1.9), 0.16, 0.12, 0.26, 9, 0.02, LAMP); k.c(vec3(1.9, eave - 0.5, -1.9), 0.16, 0.12, 0.26, 9, 0.02, LAMP);
    // bench, log book on the sill, and the joke: one mug has melted its own ring into the sea
    k.b(vec3(-3.55, 0.46, 0.0), vec3(0.5, 0.09, 3.6), 0.02, PLANK); for z in [-1.5f32, 1.5] { k.b(vec3(-3.55, 0.21, z), vec3(0.42, 0.42, 0.1), 0.02, LOG) } k.sb(vec3(-3.65, 0.25, 0.0), vec3(0.7, 0.5, 3.6)); k.c(vec3(-1.2, 0.97, 1.2), 0.075, 0.085, 0.19, 10, 0.01, CORAL); k.c(vec3(-0.85, 0.972, 1.28), 0.1, 0.1, 0.012, 12, 0.0, INK); k.at(t(3.98, sill + 0.13, 0.9) * ry(0.3), |k| { k.b(Vec3::ZERO, vec3(0.34, 0.05, 0.46), 0.01, INK); k.b(vec3(0.0, 0.03, 0.0), vec3(0.3, 0.02, 0.42), 0.0, CREAM) });
}

// ---- The tile hill over Lanternmouth (`r_high::tile_hill`): where the sea-green roofs come from ----
const GLAZE: S = s(Mat::RoofTile, 0x3F8F7C);
const BISCUIT: S = s(Mat::Plaster, 0xC98A62);
const CLAY: S = s(Mat::Plaster, 0x9C8F84);
const KILN: S = s(Mat::Brick, 0xE2B79A);
const OAK: S = s(Mat::WoodRough, 0x8C6240);
const OAK_L: S = s(Mat::WoodPlanks, 0xB9946A);

/// Meshes of the tile hill, registered as `high/<name>`. A list of its own, because the hill is a place of its own with its own switch.
pub const TILE_HILL: &[Prop] = &[
    px("tile_row", tile_row, 2.6, 1.6, false, false), px("tile_row_down", tile_row_down, 2.6, 1.6, false, false), px("tile_row_part", tile_row_part, 2.6, 1.6, false, false), px("tile_stack", tile_stack, 1.2, 1.0, false, true), px("tile_kiln", tile_kiln, 4.4, 1.3, true, true),
    px("tile_shed", tile_shed, 6.5, 2.4, false, true), px("tile_cart", tile_cart, 1.7, 1.2, false, true), px("tile_bench", tile_bench, 1.4, 1.0, false, false),
];

/// One curved roof tile, 0.42 m long up Y and 0.3 m wide along Z, its back to +X, standing on the origin.
fn pan(k: &mut K, m: Mat4, c: S) {
    let (n, r, d) = (if k.hi() { 4 } else { 2 }, 0.19f32, 0.024f32); let a = |i: usize| (i as f32 / n as f32 - 0.5) * 1.82;
    let mut o: Vec<Vec2> = (0..=n).map(|i| vec2(a(i).cos() * r - r * 0.8, a(i).sin() * r)).collect(); o.extend((0..=n).rev().map(|i| vec2(a(i).cos() * (r - d) - r * 0.8, a(i).sin() * (r - d))));
    // the outline lies in the ground plane (x, z) and is drawn up; turned over, so it runs the other way round
    k.ex(&o.iter().rev().map(|p| vec2(p.x, -p.y)).collect::<Vec<_>>(), 0.42, 0.0, m * t(0.0, 0.21, 0.0) * rx(-PI * 0.5), c)
}
/// Colour of the i-th tile: sea-green out of two firings, now and then one that has not been in the kiln yet.
fn fired(i: i32, seed: i32) -> S { let q = hash2(i, seed, 91); if q > 0.93 { BISCUIT } else { GLAZE.k(0.86 + 0.34 * hash2(i, seed, 92)) } }

/// Five metres of glazed tiles set out to dry in two lines: on end, one leaning on the next, along +X, on laths. Rows go end to end.
fn tile_row(k: &mut K) { k.sb(vec3(0.0, 0.18, 0.0), vec3(4.96, 0.5, 1.12)); k.sb(vec3(0.0, -0.05, 0.0), vec3(4.96, 0.46, SILL)); for z in [-LINE, LINE] { k.at(t(0.0, 0.0, z), |k| tile_line(k, (z > 0.0) as i32)) } }
/// Half the distance between the two lines of a row. One collider covers both: nobody gets a foot stuck between them.
const LINE: f32 = 0.4;
/// Depth of the low step along both sides. On a slope the row alone is 0.5 to 0.6 m high from below: too high to step on, too low to hold a player off, he sank in.
const SILL: f32 = 1.84;
fn tile_line(k: &mut K, sd: i32) { tile_line_to(k, sd, 1.0) }
/// `full` = the part of the line, from -X, that still carries tiles.
fn tile_line_to(k: &mut K, sd: i32, full: f32) {
    k.jit = 0.02; for z in [-0.1f32, 0.1] { k.b(vec3(0.0, -0.03, z), vec3(5.0, 0.1, 0.05), 0.0, OAK) } for x in [-1.9f32, 0.0, 1.9] { k.b(vec3(x, -0.12, 0.0), vec3(0.09, 0.22, 0.5), 0.0, OAK.k(0.8)) }
    let n = match k.lod { 0 => 26, 1 => 18, _ => 9 }; for i in 0..n { if i as f32 >= full * n as f32 { break } let x = -2.5 + (i as f32 + 0.35) * 5.0 / n as f32; let w = hash2(i, 3 + sd * 20, 93) - 0.5; if k.lod > 1 { k.br(vec3(x + 0.05, 0.22, 0.0), vec3(0.05, 0.41, 0.3), 0.0, Quat::from_rotation_z(-0.27), fired(i, 1 + sd * 20)) } else { pan(k, t(x, 0.02, 0.02 * w) * ry(0.09 * w) * rz(-0.27 - 0.06 * w), fired(i, 1 + sd * 20)) } }
}
/// A row somebody is clearing: the dry tiles are off one end of the rack, a few lie stacked flat beside it, ready to be carried.
fn tile_row_part(k: &mut K) {
    k.sb(vec3(-1.36, 0.18, 0.0), vec3(2.24, 0.5, 1.12)); k.sb(vec3(0.0, -0.05, 0.0), vec3(4.96, 0.46, SILL)); k.at(t(0.0, 0.0, -LINE), |k| tile_line_to(k, 0, 0.35)); k.at(t(0.0, 0.0, LINE), |k| tile_line_to(k, 1, 0.55));
    for (x, z, n) in [(1.15f32, -0.36f32, 7), (1.75, 0.3, 4)] { if k.lod > 1 { k.b(vec3(x, 0.06 + 0.03 * n as f32, z), vec3(0.42, 0.06 * n as f32, 0.3), 0.0, fired(3, 1)); continue } for i in 0..n { let q = hash2(i, n, 97) - 0.5; pan(k, t(x - 0.2, 0.1 + 0.06 * i as f32, z + 0.03 * q) * ry(0.16 * q) * rz(-PI * 0.5), fired(i, 1 + n)) } }
}
/// The same five metres after somebody touched the first one.
fn tile_row_down(k: &mut K) { k.sb(vec3(0.0, 0.05, 0.0), vec3(4.96, 0.22, 1.2)); for z in [-LINE, LINE] { k.at(t(0.0, 0.0, z), |k| tile_line_down(k, (z > 0.0) as i32)) } }
fn tile_line_down(k: &mut K, sd: i32) {
    k.jit = 0.02; for z in [-0.1f32, 0.1] { k.b(vec3(0.0, -0.03, z), vec3(5.0, 0.1, 0.05), 0.0, OAK) } for x in [-1.9f32, 0.0, 1.9] { k.b(vec3(x, -0.12, 0.0), vec3(0.09, 0.22, 0.5), 0.0, OAK.k(0.8)) }
    let n = match k.lod { 0 => 26, 1 => 18, _ => 9 }; for i in 0..n { let x = -2.56 + (i as f32 + 0.35) * 5.0 / n as f32; let w = hash2(i, 5 + sd * 20, 93) - 0.5; let off = if hash2(i, 9 + sd * 20, 93) > 0.8 { 0.14 } else { 0.0 }; if k.lod > 1 { k.br(vec3(x + 0.2, 0.09, off), vec3(0.05, 0.42, 0.3), 0.0, Quat::from_rotation_z(-1.3), fired(i, 1 + sd * 20)) } else { pan(k, t(x, 0.05, 0.06 * w + off) * ry(0.3 * w + off) * rz(-1.32 - 0.05 * w), fired(i, 1 + sd * 20)) } }
}
/// Finished tiles bundled for the carter: three tiers on a sledge pallet with straw between, 1.42 m high. Full crouching cover.
fn tile_stack(k: &mut K) {
    k.jit = 0.03; for z in [-0.42f32, 0.42] { k.b(vec3(0.0, 0.0, z), vec3(1.8, 0.24, 0.12), 0.02, OAK) } k.b(vec3(0.0, 0.14, 0.0), vec3(1.76, 0.05, 1.04), 0.0, OAK_L); k.b(vec3(0.0, 0.78, 0.0), vec3(1.5, 1.2, 0.72), 0.0, GLAZE.k(0.4));
    for r in 0..3 { let y = 0.17 + 0.43 * r as f32; for (j, z) in [-0.34f32, 0.0, 0.34].into_iter().enumerate() { let n = if k.hi() { 13 } else { 8 }; if k.lod > 1 { k.b(vec3(0.0, y + 0.2, z), vec3(1.66, 0.38, 0.3), 0.0, fired(r * 5 + j as i32, 2)); continue } for i in 0..n { if j == 1 && r < 2 && i > 0 && i < n - 1 { continue } let id = i + r * 40 + j as i32 * 17; pan(k, t(-0.78 + 1.56 * i as f32 / (n - 1) as f32, y, z) * ry(0.05 * (hash2(id, 1, 94) - 0.5)) * if j == 2 { ry(PI) } else { Mat4::IDENTITY }, fired(id, 2)) } }
        if r < 2 { k.b(vec3(0.0, y + 0.425, 0.0), vec3(1.76, 0.03, 1.1), 0.0, s(Mat::Hay, 0xE6C878)) } }
    for x in [-0.45f32, 0.5] { k.pipe(&[vec3(x, 0.1, -0.56), vec3(x, 1.48, -0.54), vec3(x, 1.48, 0.54), vec3(x, 0.1, 0.56)], 0.06, 0.014, 5, s(Mat::Fabric, 0xD9C79C)) }
    k.sb(vec3(0.0, 0.66, 0.0), vec3(1.74, 1.56, 1.08));
}
/// Beehive kiln, 7.4 m across and 4.9 m high, a doorway to -Z and one to +Z, so that it is a way through and not a trap. Inside: the last firing on both sides, 1.9 m of passage. Four fire mouths, two still warm.
fn tile_kiln(k: &mut K) {
    k.jit = 0.02; let (ro, ri) = (3.7f32, 3.1f32); const DOOR: f32 = 0.24; const HEAD: f32 = 2.3; let n = match k.lod { 0 => 12, 1 => 7, _ => 4 };
    // wall below the door heads in two halves, the dome above it whole; angle 0 looks along +X
    for a in [0.0f32, PI] { let us = lin(a - PI * 0.5 + DOOR, a + PI * 0.5 - DOOR, n); for (r, y0, p) in [(ro, -0.5f32, KILN), (ri, -0.1, KILN.k(0.62))] { let vs: Vec<f32> = if r == ro { vec![HEAD, y0] } else { vec![y0, HEAD] }; k.put(grid(&us, &vs, 50.0, |u, y| vec3(u.cos() * r, y, u.sin() * r)), p) } }
    let full = lin(0.0, PI * 2.0, n * 2 + 4); let rows = if k.lod == 0 { 7 } else { 4 };
    let shell = |r: f32, h: f32, cut: f32| move |u: f32, v: f32| { let e = v * cut; vec3(u.cos() * e.cos() * r, HEAD + e.sin() * h, u.sin() * e.cos() * r) };
    k.put(grid(&full, &lin(1.0, 0.0, rows), 50.0, shell(ro, 2.35, 1.38)), KILN); k.put(grid(&full, &lin(0.0, 1.0, rows), 50.0, shell(ri, 1.85, 1.38)), KILN.k(0.55));
    k.c(vec3(0.0, HEAD + 1.7, 0.0), 0.78, 0.7, 0.95, 12, 0.05, KILN.k(0.8)); k.c(vec3(0.0, HEAD + 2.6, 0.0), 0.9, 0.9, 0.12, 12, 0.03, CONC_D); k.c(vec3(0.0, HEAD + 2.71, 0.0), 0.62, 0.62, 0.02, 12, 0.0, BLACK);
    for y in [0.75f32, 1.65] { for a in [0.0f32, PI] { let us = lin(a - PI * 0.5 + DOOR + 0.06, a + PI * 0.5 - DOOR - 0.06, n); let p: Vec<Vec3> = us.iter().map(|u| vec3(u.cos() * (ro + 0.02), y, u.sin() * (ro + 0.02))).collect(); k.tube(&p, &[0.055], 5, DARK) } } k.ring(vec3(0.0, HEAD + 0.12, 0.0), ro + 0.02, 0.06, 26, DARK); k.ring(vec3(0.0, HEAD + 1.2, 0.0), 3.24, 0.05, 24, DARK);
    for a in [0.0f32, PI] { k.at(ry(a), |k| { for x in [-0.98f32, 0.98] { k.b(vec3(x, 0.95, -3.42), vec3(0.36, 2.9, 0.92), 0.04, KILN.k(0.82)) } let m = if k.hi() { 9 } else { 5 }; for i in 0..m { let e = (i as f32 + 0.5) / m as f32 * PI; k.br(vec3(e.cos() * 0.98, HEAD + e.sin() * 0.42 - 0.02, -3.46), vec3(0.34, 0.36, 0.96), 0.03, Quat::from_rotation_z(e), KILN.k(0.78 + 0.1 * hash2(i, 4, 95))) } k.b(vec3(0.0, HEAD + 0.28, -3.2), vec3(1.9, 0.62, 0.4), 0.0, KILN.k(0.5)); k.b(vec3(0.0, -0.06, -3.4), vec3(1.7, 0.16, 1.1), 0.02, CONC_D) }) }
    for (i, a) in [0.75f32, PI - 0.75, PI + 0.75, -0.75].into_iter().enumerate() { k.at(ry(-a) * t(ro + 0.18, 0.0, 0.0), |k| { k.b(vec3(0.0, 0.42, 0.0), vec3(0.75, 1.3, 1.15), 0.05, KILN.k(0.74)); k.b(vec3(0.34, 0.45, 0.0), vec3(0.1, 0.62, 0.6), 0.02, BLACK); if i % 2 == 0 { k.b(vec3(0.385, 0.26, 0.0), vec3(0.03, 0.2, 0.48), 0.0, WARM) } k.b(vec3(0.42, 1.0, 0.0), vec3(0.16, 0.14, 0.95), 0.02, DARK); k.sb(vec3(0.0, 0.4, 0.0), vec3(0.85, 1.4, 1.2)) }) }
    // a floor of worn brick, black in the middle where the ash lay
    k.c(vec3(0.0, -0.3, 0.0), 3.3, 3.3, 0.3, 20, 0.0, KILN.k(0.5)); k.c(vec3(0.0, -0.1, 0.0), 1.05, 1.05, 0.11, 14, 0.0, KILN.k(0.26)); k.sb(vec3(0.0, -0.15, 0.0), vec3(4.4, 0.3, 5.2)); k.sb(vec3(0.0, -0.15, 0.0), vec3(1.8, 0.3, 7.4));
    // the last firing, stacked against the wall on both sides
    for sx in [-1.0f32, 1.0] { for (z, w, h) in [(-1.05f32, 0.95f32, 1.3f32), (0.0, 1.05, 1.75), (1.05, 0.95, 0.88)] { k.b(vec3(sx * 1.95, h * 0.5 - 0.05, z), vec3(1.3, h, w), 0.0, GLAZE.k(0.42)); if k.lod < 2 { let rows = (h / 0.43).round() as i32; for r in 0..rows { let m = if k.hi() { 6 } else { 4 }; for i in 0..m { pan(k, t(sx * 1.24, 0.01 + 0.43 * r as f32, z - w * 0.42 + w * 0.84 * i as f32 / (m - 1) as f32) * ry(PI * 0.5), fired(i + r * 9, z as i32 + 7)) } } } k.sb(vec3(sx * 1.95, h * 0.5 - 0.1, z), vec3(1.5, h + 0.1, w)) } }
    k.b(vec3(0.0, 2.95, 0.0), vec3(0.05, 0.7, 0.05), 0.0, DARK); k.c(vec3(0.0, 2.45, 0.0), 0.15, 0.1, 0.2, 9, 0.02, LAMP);
    let m = 7; for a in [0.0f32, PI] { for i in 0..m { let w = (PI - 2.0 * DOOR) / m as f32; let u = a - PI * 0.5 + DOOR + w * (i as f32 + 0.5); let r = (ro + ri) * 0.5; k.at(ry(-u) * t(r, 0.0, 0.0), |k| k.sb(vec3(0.0, 0.95, 0.0), vec3(0.62, 2.9, 2.0 * ro * (w * 0.5).tan()))) } }
    for i in 0..10 { let u = i as f32 / 10.0 * PI * 2.0; k.at(ry(-u), |k| { k.sb(vec3(3.1, 2.95, 0.0), vec3(1.05, 1.3, 2.3)); k.sb(vec3(2.1, 3.85, 0.0), vec3(1.6, 0.9, 1.75)) }) } k.sb(vec3(0.0, 4.4, 0.0), vec3(2.6, 0.9, 2.6)); k.sb(vec3(0.0, 5.0, 0.0), vec3(1.5, 0.5, 1.5));
}
/// Drying shed, 12 x 5.2 m along X, open on both long sides: a glazed roof on oak posts, slatted ends, two racks of laid tiles down the middle with a gap between them.
fn tile_shed(k: &mut K) {
    k.jit = 0.04; let (hx, hz, e, r) = (6.0f32, 2.3f32, 2.75f32, 4.35f32);
    for x in [-5.7f32, -1.9, 1.9, 5.7] { for z in [-hz, hz] { k.b(vec3(x, 0.95, z), vec3(0.2, 3.6, 0.2), 0.02, OAK); k.b(vec3(x, 0.0, z), vec3(0.42, 0.5, 0.42), 0.04, STONE); k.sb(vec3(x, 0.95, z), vec3(0.24, 3.6, 0.24)); if k.lod < 2 { let s = z.signum(); k.beam(vec3(x, 2.1, z), vec3(x, 2.72, z - s * 0.65), 0.1, 0.1, 0.0, OAK); for d in [-0.7f32, 0.7] { if (x + d).abs() < 5.8 { k.beam(vec3(x, 2.05, z), vec3(x + d, 2.66, z), 0.1, 0.1, 0.0, OAK) } } } } k.b(vec3(x, 2.76, 0.0), vec3(0.16, 0.2, 5.0), 0.02, OAK); k.b(vec3(x, 3.5, 0.0), vec3(0.14, 1.5, 0.14), 0.0, OAK) }
    for z in [-hz, hz] { k.b(vec3(0.0, 2.74, z), vec3(12.0, 0.2, 0.18), 0.02, OAK) } k.b(vec3(0.0, r - 0.16, 0.0), vec3(12.3, 0.2, 0.16), 0.02, OAK);
    // roof: a gentle sweep, ribs of cover tiles, ridge
    let xs = lin(-hx - 0.4, hx + 0.4, if k.hi() { 8 } else { 2 }); let f = |x: f32, v: f32| { let z = lerp(0.0, -hz - 0.75, v); vec3(x, lerp(r, e - 0.3, v) - 0.26 * (v * PI).sin() + 0.12 * (x / hx).powi(4), z) };
    for a in [0.0f32, PI] { k.at(ry(a), |k| { k.put(two_sided(grid(&xs, &[0.0, 0.35, 0.7, 1.0], 50.0, f)), GLAZE); if k.lod < 2 { let m = if k.hi() { 42 } else { 16 }; for i in 0..=m { let x = lerp(-hx - 0.38, hx + 0.38, i as f32 / m as f32); let p: Vec<Vec3> = [0.0f32, 0.35, 0.7, 1.02].iter().map(|v| f(x, *v) + Vec3::Y * 0.025).collect(); k.tube(&p, &[0.05], 5, GLAZE.k(0.92 + 0.22 * hash2(i, 8, 95))) } } k.sramp(vec3(0.0, r - 0.05, 0.0), vec3(0.0, e - 0.35, -hz - 0.75), 12.8, 0.18) }) }
    k.rod(vec3(-hx - 0.45, r + 0.06, 0.0), vec3(hx + 0.45, r + 0.06, 0.0), 0.13, 8, GLAZE.k(0.8)); for x in [-hx - 0.45, hx + 0.45] { k.ball(vec3(x, r + 0.1, 0.0), 0.2, 9, GLAZE.k(0.75)) }
    // slatted ends: boards with air between them
    for x in [-5.72f32, 5.72] { let m = if k.lod < 2 { 13 } else { 5 }; for i in 0..m { let z = lerp(-2.1, 2.1, i as f32 / (m - 1) as f32); let top = lerp(r - 0.35, e - 0.02, z.abs() / hz); k.b(vec3(x, (top + 0.12) * 0.5, z), vec3(0.05, top - 0.12, if k.lod < 2 { 0.24 } else { 0.7 }), 0.0, OAK_L.k(0.84 + 0.3 * hash2(i, 6, 95))) } k.b(vec3(x, 1.3, 0.0), vec3(0.12, 0.14, 4.6), 0.0, OAK); k.sb(vec3(x, 1.4, 0.0), vec3(0.14, 3.2, 4.6)) }
    for sx in [-1.0f32, 1.0] { k.at(t(sx * 3.15, 0.0, 0.0), |k| { for x in [-1.95f32, 0.0, 1.95] { for z in [-0.42f32, 0.42] { k.b(vec3(x, 0.8, z), vec3(0.09, 2.2, 0.09), 0.0, OAK) } } for (j, y) in [0.42f32, 0.98, 1.54].into_iter().enumerate() { k.b(vec3(0.0, y, 0.0), vec3(4.1, 0.05, 0.94), 0.0, OAK_L); let n = match k.lod { 0 => 12, 1 => 7, _ => 0 }; let wet = sx > 0.0 && j == 2; for i in 0..n { if hash2(i, j as i32, 96) > 0.94 { continue } for z in [-0.23f32, 0.23] { pan(k, t(-1.88 + 3.76 * i as f32 / (n - 1).max(1) as f32, y + 0.06, z - 0.21) * ry(PI * 0.5) * rz(-PI * 0.5) * ry(PI), if wet { CLAY } else { fired(i + j as i32 * 30, 4) }) } } if n == 0 { k.b(vec3(0.0, y + 0.08, 0.0), vec3(3.9, 0.12, 0.88), 0.0, if wet { CLAY } else { GLAZE }) } } k.sb(vec3(0.0, 0.8, 0.0), vec3(4.1, 2.0, 0.96)) }) }
    k.rod(vec3(0.0, 2.7, 0.0), vec3(0.0, 2.45, 0.0), 0.012, 4, DARK); k.c(vec3(0.0, 2.2, 0.0), 0.2, 0.08, 0.24, 9, 0.02, LAMP);
}
/// The carter took the bend too fast: a two-wheeled cart on its side, one wheel in the air, its tiles down the slope to -Z.
fn tile_cart(k: &mut K) {
    k.at(t(0.0, 0.62, 0.35) * rx(-1.22), |k| { k.b(Vec3::ZERO, vec3(2.1, 0.08, 1.16), 0.01, OAK_L); for z in [-0.58f32, 0.58] { k.b(vec3(0.0, 0.2, z), vec3(2.1, 0.4, 0.05), 0.01, OAK_L.k(0.9)) } k.b(vec3(1.04, 0.2, 0.0), vec3(0.05, 0.4, 1.16), 0.01, OAK_L.k(0.85)); for z in [-0.42f32, 0.42] { k.beam(vec3(-2.5, 0.02, z * 0.8), vec3(1.0, -0.08, z), 0.09, 0.09, 0.0, OAK) } k.rod(vec3(0.0, -0.16, -0.84), vec3(0.0, -0.16, 0.84), 0.04, 6, DARK);
        for z in [-0.76f32, 0.76] { k.at(t(0.0, -0.16, z) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.55, 0.045, 18, OAK.k(0.85)); k.ring(Vec3::ZERO, 0.6, 0.018, 18, DARK); k.c(vec3(0.0, -0.09, 0.0), 0.09, 0.09, 0.18, 8, 0.01, OAK); if k.lod < 2 { for i in 0..8 { let a = i as f32 * PI / 4.0; k.rod(Vec3::ZERO, vec3(a.cos() * 0.54, 0.0, a.sin() * 0.54), 0.024, 5, OAK) } } }) } });
    let n = if k.hi() { 30 } else { 12 }; if k.lod < 2 { for i in 0..n { let j = |q: i32| hash2(i, q, 98); pan(k, t(-1.0 + 2.0 * j(1), 0.1 + 0.3 * (1.0 - j(2)) * j(3), -0.25 - 1.5 * j(2)) * ry(j(4) * 6.3) * rz(-1.42 + 0.3 * j(5)), fired(i, 5)) } } else { k.b(vec3(0.0, 0.08, -0.7), vec3(1.7, 0.24, 1.2), 0.0, GLAZE) }
    k.sb(vec3(0.0, 0.62, 0.36), vec3(2.1, 1.35, 0.7)); k.sb(vec3(0.0, 0.06, -0.7), vec3(1.7, 0.2, 1.1));
}
/// Where the tiles are shaped: a trestle bench, two wooden forms, wet clay under a cloth with the wire still in it, five tiles just struck, a bucket, somebody's cup.
fn tile_bench(k: &mut K) {
    for x in [-0.95f32, 0.95] { for z in [-0.34f32, 0.34] { k.beam(vec3(x, -0.15, z * 1.25), vec3(x, 0.8, z * 0.8), 0.09, 0.09, 0.0, OAK) } k.b(vec3(x, 0.35, 0.0), vec3(0.07, 0.08, 0.72), 0.0, OAK) } k.b(vec3(0.0, 0.83, 0.0), vec3(2.4, 0.08, 0.92), 0.015, OAK_L); k.b(vec3(0.0, 0.36, 0.0), vec3(1.9, 0.06, 0.1), 0.0, OAK);
    k.rb(vec3(-0.82, 1.03, 0.02), vec3(0.5, 0.36, 0.44), 0.07, 2, CLAY); k.rb(vec3(-0.86, 1.19, 0.05), vec3(0.46, 0.08, 0.5), 0.035, 2, s(Mat::Fabric, 0xEFE6D2)); k.pipe(&[vec3(-0.6, 0.9, -0.3), vec3(-0.56, 1.02, 0.0), vec3(-0.62, 0.9, 0.3)], 0.05, 0.006, 4, GALV); for z in [-0.32f32, 0.32] { k.rod(vec3(-0.61, 0.9, z - 0.05), vec3(-0.61, 0.9, z + 0.05), 0.016, 5, OAK) }
    for (x, z, a) in [(-0.2f32, -0.12f32, 0.1f32), (0.12, 0.14, -0.2)] { k.at(t(x, 0.88, z) * ry(a), |k| { for q in [-0.15f32, 0.15] { k.b(vec3(q, 0.03, 0.0), vec3(0.03, 0.07, 0.5), 0.0, OAK) } for q in [-0.24f32, 0.24] { k.b(vec3(0.0, 0.03, q), vec3(0.33, 0.07, 0.03), 0.0, OAK) } }) }
    for i in 0..5 { pan(k, t(0.56 + 0.13 * i as f32, 0.87, 0.05) * rz(-0.2), CLAY.k(1.0 + 0.03 * i as f32)) } k.c(vec3(0.35, 0.87, 0.34), 0.045, 0.05, 0.1, 9, 0.01, CORAL); k.c(vec3(1.55, -0.1, 0.1), 0.15, 0.19, 0.42, 10, 0.01, GALV); k.c(vec3(1.55, 0.27, 0.1), 0.17, 0.17, 0.02, 10, 0.0, CLAY.k(0.8));
    k.sb(vec3(0.0, 0.36, 0.0), vec3(2.4, 1.04, 0.92)); k.sb(vec3(1.55, 0.08, 0.1), vec3(0.34, 0.4, 0.34));
}
// ---------- the barriers beside the summit ----------
/// Height of the packed snow behind a barrier over the ground at its foot, and of its rail over that: chest cover for whoever stands on the snow.
const PACK: f32 = 1.7;
const RAIL: f32 = 2.75;
/// The snow that lies against the barriers, 5 m along X: level behind the grating, so that it meets every slope from 20 degrees up, and dives below the ground on a flatter one.
fn pack(k: &mut K, h: f32, sd: u32) {
    let (nu, nv) = match k.lod { 0 => (9, 9), 1 => (5, 5), _ => (2, 3) };
    k.put(grid(&lin(0.0, 1.0, nv), &lin(-1.0, 1.0, nu), 180.0, |u, v| { let n = 0.16 * (fbm2(vec2(v * 1.7 + 4.0, u * 2.0), 2, sd) - 0.5) * (1.0 - v.powi(4)); vec3(v * 2.52, h + n + 0.12 * (1.0 - u) * (1.0 - u) - (h + 0.9) * smoothstep(0.62, 1.0, u), 0.02 + 5.4 * u) }), SNOW);
    k.put(grid(&[0.0, 1.0], &[-1.0, 1.0], 20.0, |u, v| vec3(v * 2.52, -3.2 + (h + 3.3) * u, 0.02)), SNOW_B);
    // cut sides, seen only where a row ends
    let y = |z: f32| h + 0.1 - (h + 0.9) * smoothstep(0.62, 1.0, z / 5.4); let zs = lin(0.02, 5.4, if k.lod == 2 { 2 } else { 6 });
    k.put(grid(&[0.0, 1.0], &zs, 20.0, |u, z| vec3(2.5, lerp(-3.2, y(z), u), z)), SNOW.k(0.95)); k.put(grid(&zs, &[0.0, 1.0], 20.0, |z, u| vec3(-2.5, lerp(-3.2, y(z), u), z)), SNOW.k(0.95));
}
/// One post with its two struts down the slope. The struts end deep in the ground at any slope up to 50 degrees.
fn trestle(k: &mut K, x: f32, top: f32) {
    k.beam(vec3(x, -1.2, -0.1), vec3(x, top, -0.22), 0.2, 0.2, 0.03, LOG); k.beam(vec3(x, top - 0.55, -0.28), vec3(x, -2.6, -2.1), 0.15, 0.15, 0.02, LOG_D);
    if k.lod < 2 { k.beam(vec3(x, 0.75, -0.2), vec3(x, -2.3, -1.9), 0.12, 0.12, 0.02, LOG_D); k.b(vec3(x, top - 0.52, -0.2), vec3(0.3, 0.1, 0.34), 0.02, DARK) }
}
/// Snow barrier, 5 m along X, uphill is +Z: rails on two trestles, packed snow level behind them. Along a row the snow makes a way to run on, with the top rails as parapet.
fn snow_barrier(k: &mut K) {
    pack(k, PACK, 71); for x in [-1.45f32, 1.45] { trestle(k, x, RAIL) }
    for (i, y) in [0.15f32, 0.62, 1.09, 1.56, 2.08, 2.6].into_iter().enumerate() { let q = hash2(i as i32, 4, 72) - 0.5; k.br(vec3(0.0, y, -0.02), vec3(5.02, 0.27, 0.1), 0.02, Quat::from_rotation_z(0.012 * q), if i == 5 { CORAL } else { BOARD.k(0.92 + 0.3 * q) }) }
    if k.hi() { for (x, w) in [(-1.7f32, 0.9f32), (0.6, 1.3), (2.0, 0.6)] { cap(k, vec3(x, 2.73, -0.02), vec3(w, 0.1, 0.16)) } }
    k.sb(vec3(0.0, 0.3, 1.6), vec3(5.0, 2.8, 3.4)); k.sb(vec3(0.0, 0.8, -0.05), vec3(5.0, 3.88, 0.22)); k.sramp(vec3(0.0, -0.6, 5.1), vec3(0.0, PACK, 3.2), 5.0, 0.8);
}
/// The same five metres after the slope came down: trestles pushed over, rails snapped and hanging down the hill, a tongue of snow through the gap. Can be walked through. Lies along the slope: place it with `Y::Tilt`.
fn snow_barrier_torn(k: &mut K) {
    k.at(t(-1.7, -0.1, -0.3) * rx(-0.95) * rz(0.14), |k| { k.beam(vec3(0.0, -1.4, 0.0), vec3(0.0, 2.5, 0.0), 0.2, 0.2, 0.03, LOG); k.b(vec3(0.0, 2.2, 0.0), vec3(0.3, 0.1, 0.34), 0.02, DARK) });
    k.beam(vec3(1.6, -1.2, -0.1), vec3(1.72, 0.75, -0.3), 0.2, 0.2, 0.03, LOG); if k.lod < 2 { for i in 0..3 { k.beam(vec3(1.66 + 0.06 * i as f32, 0.7, -0.26), vec3(1.7 + 0.1 * (i as f32 - 1.0), 0.98 + 0.07 * i as f32, -0.36), 0.06, 0.05, 0.0, BOARD) } }
    let n = if k.lod < 2 { 6 } else { 3 }; for i in 0..n { let q = |c: i32| hash2(i, c, 73); let l = 1.5 + 1.9 * q(1); k.at(t(-1.9 + 0.75 * i as f32, 0.16 + 0.1 * q(2), -0.7 - 1.5 * q(2)) * ry(0.5 + 1.9 * q(3)) * rz(0.22 * (q(4) - 0.5)) * rx(0.5 * (q(5) - 0.5)), |k| k.b(Vec3::ZERO, vec3(l, 0.1, 0.25), 0.02, if i == 2 { CORAL } else { BOARD.k(0.85 + 0.3 * q(6)) })) }
    let (nu, nv) = match k.lod { 0 => (11, 12), 1 => (6, 6), _ => (3, 3) }; k.put(grid(&lin(-1.0, 1.0, nv), &lin(-1.0, 1.0, nu), 180.0, |u, v| { let e = (1.0 - v.powi(4)).max(0.0) * (1.0 - u.powi(4)).max(0.0); let n = fbm2(vec2(v * 2.2, u * 2.2 + 7.0), 2, 74); vec3(v * 2.7, -0.6 + 0.95 * e.powf(0.6) * (0.65 + 0.7 * n), u * 3.0 - 0.6) }), SNOW);
    k.sb(vec3(1.66, -0.1, -0.2), vec3(0.3, 1.9, 0.34));
}
/// Where the slide came to rest: slabs and lumps the size of a chest, some on end. 10 x 7 m, up to 1.7 m high; the long side lies across the slope.
fn slide_snow(k: &mut K) {
    let (nu, nv) = match k.lod { 0 => (18, 13), 1 => (10, 7), _ => (4, 4) }; k.put(grid(&lin(-1.0, 1.0, nv), &lin(-1.0, 1.0, nu), 180.0, |u, v| { let e = (1.0 - v * v).max(0.0) * (1.0 - u * u).max(0.0); let n = fbm2(vec2(v * 3.1, u * 2.6 + 3.0), 3, 75); vec3(v * 4.9, -1.1 + (1.45 + 1.3 * n) * e.powf(0.4), u * 3.5) }), SNOW);
    for (i, (x, z, w, h, d, a)) in SLABS.iter().enumerate() { if k.lod == 2 && i > 5 { break } let q = |c: i32| hash2(i as i32, c, 76) - 0.5; let big = *h > 1.2; let y = if big { 0.1 } else { h * 0.5 - 0.25 };
        k.at(t(*x, y, *z) * ry(*a) * rx(0.4 * q(1)) * rz(0.5 * q(2)), |k| lump(k, vec3(*w, *h, *d), i as i32)); }
    // solid as two flat domes that follow the heap: everything on it can be walked over
    for (x, z, r, top) in [(-1.9f32, 0.0f32, 3.4f32, 0.72f32), (1.7, 0.0, 3.4, 0.72)] { k.shapes.push(Shape::Sphere { c: vec3(x, top - r, z), r }) }
    if k.hi() { for i in 0..16 { let q = |c: i32| hash2(i, c, 77); let s = 0.2 + 0.3 * q(3); let (x, z) = (9.0 * (q(1) - 0.5), 5.8 * (q(2) - 0.5)); let e = (1.0 - (x / 4.6).powi(2)).max(0.0) * (1.0 - (z / 3.2).powi(2)).max(0.0); k.at(t(x, -0.7 + 1.6 * e.powf(0.45), z) * ry(q(4) * 6.0) * rz(q(5)), |k| lump(k, vec3(s * 1.3, s, s), i)) } }
}
/// A broken piece of packed snow about `size` big: neither box nor ball, with flat broken faces.
fn lump(k: &mut K, size: Vec3, sd: i32) {
    let small = size.y < 0.6; let (nu, nv) = match (k.lod, small) { (0, false) => (12, 7), (0, true) | (1, false) => (7, 4), _ => (5, 3) }; let o = sd as f32 * 3.7;
    k.put(grid(&lin(-PI * 0.5, PI * 0.5, nv), &lin(0.0, PI * 2.0, nu), 32.0, |u, v| { let d = vec3(u.cos() * v.cos(), u.sin(), u.cos() * v.sin()); let r = (d.x.abs().powf(3.4) + d.y.abs().powf(3.4) + d.z.abs().powf(3.4)).powf(-1.0 / 3.4); d * size * 0.5 * r * (0.8 + 0.36 * fbm2(vec2(d.x * 1.2 + o, d.z * 1.2 + d.y * 1.5), 2, 79)) }), SNOW);
}
/// The slabs of `slide_snow`: x, z, width, height, depth, yaw. Those over 1.2 m lie half sunk.
const SLABS: &[(f32, f32, f32, f32, f32, f32)] = &[(-2.3, 0.3, 2.2, 2.0, 1.4, 0.35), (0.4, -0.5, 1.8, 1.8, 1.5, -0.5), (2.5, 0.5, 1.9, 1.8, 1.2, 0.15), (-0.7, 1.4, 1.5, 1.5, 1.2, 1.0), (1.5, -1.6, 1.2, 0.95, 1.0, 0.7), (-3.4, -1.0, 1.1, 0.9, 0.9, -0.3), (3.6, -0.7, 1.0, 0.85, 0.8, 0.9), (-1.5, -1.7, 1.0, 0.8, 1.0, 0.2)];
/// Where they searched: seven thin probes in a row with a flag on the one that struck, a shovel, the trodden line. No collider.
fn probe_line(k: &mut K) {
    for i in 0..7 { let q = hash2(i, 1, 78) - 0.5; let x = -2.7 + 0.9 * i as f32; let l = if i == 4 { 1.5 } else { 2.3 + 0.5 * q }; k.at(t(x, 0.0, 0.12 * q) * rz(0.12 * q) * rx(0.1 * q), |k| { k.rod(vec3(0.0, -1.6, 0.0), vec3(0.0, l, 0.0), 0.022, 6, if i % 2 == 0 { CORAL } else { CREAM }); if k.lod < 2 { k.c(vec3(0.0, l * 0.55, 0.0), 0.03, 0.03, 0.3, 6, 0.0, INK) } if i == 4 { k.b(vec3(0.24, l - 0.16, 0.0), vec3(0.46, 0.3, 0.02), 0.0, LAMP) } }) }
    k.at(t(1.9, 0.0, 0.55) * rz(-0.16), |k| { k.rod(vec3(0.0, 0.1, 0.0), vec3(0.0, 1.15, 0.0), 0.026, 6, BOARD); k.b(vec3(0.0, 0.08, 0.0), vec3(0.28, 0.4, 0.03), 0.01, DARK); k.b(vec3(0.0, 1.17, 0.0), vec3(0.2, 0.05, 0.05), 0.02, BOARD) });
}
