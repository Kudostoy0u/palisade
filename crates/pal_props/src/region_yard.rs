//! What stands on the apron of the air base and beside its runway, registered as `plain/<name>`: three aircraft that do not fly today, one that never will again, and the crew's gear.
//! The aircraft have the size of the flyable one (docs/AVIATION.md): 9.6 m wide, 7.8 m long, 2.9 m high, two wings, nose to -Z. They are scenery: cloth, a missing engine or a missing wing says so at first sight.
//! Cover here is solid, 1.2 m high and 1 m wide; nothing is higher than 2.9 m. The layout (`pal_world`, r_plain.rs) keeps all of it 3 m away from the strip where aircraft roll.
use crate::clutter::{px, util::*, Prop};
use crate::region_base::{block, hazard, sack, sten, DECK, DECK_D, OIL, PALE, PLATE, PLATE_D, RED, STENCIL, TRIM, YELLOW};
use crate::region_plain::{cloth, outward};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const SKIN: S = s(Mat::MetalPainted, 0xE6DCC0);
const BAND: S = s(Mat::MetalPainted, 0xD9705A);
const TARP: S = s(Mat::Fabric, 0x7E8560);
const EARTH: S = s(Mat::Concrete, 0xA98F68);
const DARK_INK: S = s(Mat::MetalPainted, 0x3A3A34);
const HOLE: S = s(Mat::MetalPainted, 0x33382F);

// ---- the aircraft, in parts ----
/// Height of the axis over the wheels' ground, tail up; `POSE` lets the tail down onto its wheel.
const AXIS: f32 = 1.5;
fn pose() -> Mat4 { t(0.0, 0.0, -1.3) * rx(0.14) * t(0.0, 0.0, 1.3) }
/// Which part of the body: whole, from the firewall to behind the seat, or from there to the tail. The broken ends show dark ribs and torn stringers.
#[derive(Clone, Copy, PartialEq)] enum Part { Whole, Front, Rear }
/// Body from the firewall back, with the open seat, the tail and the four struts under the upper wing.
fn body(k: &mut K, part: Part) {
    let sec: &[(f32, f32)] = if k.lod == 2 { &[(-2.5, 0.52), (0.9, 0.52), (4.2, 0.13)] } else { &[(-2.5, 0.5), (-1.7, 0.57), (-0.4, 0.6), (0.9, 0.52), (2.4, 0.34), (4.2, 0.13)] }; let has = |z: f32| match part { Part::Whole => true, Part::Front => z < 1.0, Part::Rear => z > 0.8 }; let up = |z: f32| AXIS + (z - 0.4).max(0.0) * 0.03;
    let sec: Vec<(f32, f32)> = sec.iter().copied().filter(|q| has(q.0)).collect(); let pts: Vec<Vec3> = sec.iter().map(|q| vec3(0.0, up(q.0), q.0)).collect(); let r: Vec<f32> = sec.iter().map(|q| q.1).collect(); k.tube(&pts, &r, 16, SKIN);
    if part != Part::Whole { let o = if part == Part::Front { 1.0f32 } else { -1.0 }; k.at(t(0.0, up(0.9), 0.9 + o * 0.02) * rx(PI * 0.5), |k| k.c(vec3(0.0, -0.02, 0.0), 0.5, 0.5, 0.04, 16, 0.0, HOLE)); k.ring(vec3(0.0, up(0.9), 0.9 + o * 0.05), 0.5, 0.03, 16, DECK); if k.lod < 2 { for i in 0..9 { let a = i as f32 / 9.0 * TAU; let e = hash2(i, part as i32, 79); k.beam(vec3(a.cos() * 0.48, up(0.9) + a.sin() * 0.48, 0.9), vec3(a.cos() * (0.46 - 0.2 * e), up(0.9) + a.sin() * (0.46 - 0.2 * e), 0.9 + o * (0.25 + 0.45 * e)), 0.035, 0.03, 0.0, DECK) } } }
    if part != Part::Front { for (z, r, w) in [(1.75f32, 0.445f32, 0.42f32), (2.6, 0.325, 0.2)] { k.at(t(0.0, up(z), z) * rx(PI * 0.5), |k| k.c(vec3(0.0, -w * 0.5, 0.0), r - 0.02, r + 0.02 + w * 0.05, w, 16, 0.0, BAND)) } }
    if part != Part::Rear { // the seat: a dark opening with a padded rim, a small windscreen before it
        k.b(vec3(0.0, AXIS + 0.5, 0.45), vec3(0.62, 0.26, 0.86), 0.06, HOLE); if k.lod < 2 { k.pipe(&[vec3(-0.33, AXIS + 0.62, 0.02), vec3(-0.33, AXIS + 0.62, 0.88), vec3(0.33, AXIS + 0.62, 0.88), vec3(0.33, AXIS + 0.62, 0.02), vec3(-0.33, AXIS + 0.62, 0.02)], 0.1, 0.045, 6, DECK_D); k.at(t(0.0, AXIS + 0.78, -0.06) * rx(0.5), |k| k.b(Vec3::ZERO, vec3(0.56, 0.34, 0.03), 0.0, GLASS_D)); for i in 0..3 { k.b(vec3(0.0, AXIS + 0.06, -2.2 + i as f32 * 0.5), vec3(1.17, 0.42, 0.03), 0.0, PLATE_D) } }
        for sx in [-1.0f32, 1.0] { for z in [-1.75f32, -0.55] { k.beam(vec3(sx * 0.42, AXIS + 0.35, z), vec3(sx * 0.62, 2.62, z - 0.1), 0.05, 0.1, 0.0, TRIM) } } k.sb(vec3(0.0, AXIS, -0.7), vec3(1.05, 1.1, 3.6)) }
    if part != Part::Front { let y = AXIS + 0.12; k.b(vec3(0.0, y, 3.75), vec3(2.8, 0.07, 0.62), 0.03, SKIN); k.b(vec3(0.0, y, 4.22), vec3(2.7, 0.05, 0.3), 0.02, BAND); k.ex(&[vec2(3.35, 0.0), vec2(4.05, 0.0), vec2(4.05, 0.98), vec2(3.86, 0.98)], 0.07, 0.02, t(0.0, y, 0.0) * ry(-PI * 0.5), SKIN); k.ex(&[vec2(4.07, -0.1), vec2(4.45, 0.0), vec2(4.45, 0.74), vec2(4.28, 0.98), vec2(4.07, 0.98)], 0.05, 0.02, t(0.0, y, 0.0) * ry(-PI * 0.5), BAND); k.sb(vec3(0.0, y, 3.9), vec3(2.8, 0.12, 0.95)); k.sb(vec3(0.0, y + 0.5, 3.95), vec3(0.12, 1.0, 1.0)); k.rod(vec3(0.0, y - 0.1, 3.9), vec3(0.0, 0.92, 4.05), 0.035, 6, TRIM); k.at(t(0.0, 0.88, 4.05) * rz(PI * 0.5), |k| k.c(vec3(0.0, -0.05, 0.0), 0.12, 0.12, 0.1, 10, 0.01, BLACK)); k.sb(vec3(0.0, AXIS + 0.05, 2.6), vec3(0.62, 0.66, 3.2)) }
}
/// Wheels 0.88 m across, 2.3 m apart, on two struts each.
fn gear(k: &mut K, sx: f32) { for z in [-1.9f32, -0.8] { k.beam(vec3(sx * 0.4, AXIS - 0.42, z), vec3(sx * 1.04, 0.46, -1.35), 0.06, 0.09, 0.0, TRIM) } wheel(k, vec3(sx * 1.15, 0.44, -1.35), 0.44, 0.2); k.sb(vec3(sx * 1.1, 0.5, -1.35), vec3(0.3, 0.98, 0.86)) }
fn wheel(k: &mut K, c: Vec3, r: f32, w: f32) { k.at(t(c.x, c.y, c.z) * rz(PI * 0.5), |k| { k.c(vec3(0.0, -w * 0.5, 0.0), r, r, w, 18, w * 0.25, BLACK); k.c(vec3(0.0, -w * 0.52, 0.0), r * 0.6, r * 0.6, w * 1.04, 14, 0.0, PALE); k.c(vec3(0.0, -w * 0.62, 0.0), r * 0.16, r * 0.16, w * 1.24, 8, 0.0, TRIM) }) }
/// One half of a wing from `x0` to `x1` along +X, leading edge at z = 0, 1.5 m deep, with ribs under the skin, a coral band and a round tip.
fn panel(k: &mut K, x0: f32, x1: f32) {
    let prof = |u: f32, x: f32| { let c = 1.5 - 0.35 * saturate((x - (x1 - 0.5)) / 0.5).powi(2); let a = u * TAU; vec3(x, 0.085 * a.sin().max(-0.45) * c + 0.02, 0.75 - 0.5 * c * a.cos()) }; let nn = [12usize, 8, 4][k.lod as usize]; let b0 = x1 - 1.55; let b1 = x1 - 0.95;
    for (a, b, p) in [(x0, b0, SKIN), (b0, b1, BAND), (b1, x1, SKIN)] { let xs = if k.hi() { lin(a, b, ((b - a) / 0.55).ceil() as usize) } else { vec![a, b] }; k.put(outward(grid(&lin(0.0, 1.0, nn), &xs, 45.0, |u, x| prof(u, x)).at(vec3(0.0, 0.0, 0.0))), p) }
    for x in [x0, x1] { k.b(vec3(x, 0.03, 0.75), vec3(0.05, 0.12, if x == x0 { 1.36 } else { 1.0 }), 0.0, if x == x0 { DECK } else { SKIN }) } if k.hi() { let n = ((x1 - x0) / 0.42) as i32; for i in 1..n { let x = x0 + i as f32 * 0.42; k.b(vec3(x, 0.104, 0.62), vec3(0.03, 0.012, 0.95), 0.0, if x > b0 && x < b1 { BAND } else { SKIN.k(0.9) }) } }
}
/// Both wings of one side with their struts and wires.
fn wings(k: &mut K, sx: f32) {
    k.at(Mat4::from_scale(vec3(sx, 1.0, 1.0)), |k| { k.at(t(0.0, 2.62, -1.95), |k| panel(k, 0.0, 4.8)); k.at(t(0.0, AXIS - 0.38, -1.75), |k| panel(k, 0.45, 4.3)); let lo = AXIS - 0.34;
        for z in [-1.6f32, -0.7] { k.beam(vec3(3.2, lo, z + 0.1), vec3(3.45, 2.62, z - 0.05), 0.05, 0.1, 0.0, TRIM) } if k.hi() { for (a, b) in [(vec3(0.6, 2.6, -1.3), vec3(3.2, lo, -1.2)), (vec3(0.6, lo, -1.2), vec3(3.4, 2.6, -1.3))] { k.rod(a, b, 0.012, 4, GALV) } } });
    k.sb(vec3(sx * 2.4, 2.64, -1.2), vec3(4.8, 0.16, 1.5)); k.sb(vec3(sx * 2.4, AXIS - 0.36, -1.0), vec3(3.9, 0.16, 1.5));
}
/// The engine, seven cylinders round a drum, axis along Z with the shaft to -Z; without cowling, so that a mechanic can get at it.
fn engine(k: &mut K) {
    k.at(rx(-PI * 0.5), |k| { k.lathe(vec3(0.0, -0.32, 0.0), &[(0.0, 0.0), (0.22, 0.0), (0.24, 0.1), (0.24, 0.4), (0.14, 0.52), (0.06, 0.56), (0.05, 0.78), (0.0, 0.78)], 14, PLATE); });
    for i in 0..7 { k.at(rz(i as f32 / 7.0 * TAU), |k| { k.c(vec3(0.0, 0.2, -0.06), 0.1, 0.1, 0.27, 10, 0.0, TRIM); if k.hi() { for j in 0..5 { k.c(vec3(0.0, 0.23 + j as f32 * 0.048, -0.06), 0.128, 0.128, 0.018, 10, 0.0, GALV) } } k.b(vec3(0.0, 0.5, -0.06), vec3(0.17, 0.08, 0.2), 0.02, PLATE_D); if k.lod < 2 { for x in [-0.05f32, 0.05] { k.rod(vec3(x, 0.2, -0.22), vec3(x, 0.5, -0.17), 0.012, 5, GALV) } k.pipe(&[vec3(0.0, 0.48, 0.05), vec3(0.0, 0.46, 0.22), vec3(0.0, 0.26, 0.3)], 0.06, 0.035, 6, RUST) } }) }
}
/// Engine under its ring, and the airscrew with one blade up.
fn nose(k: &mut K, bent: bool) {
    k.at(t(0.0, AXIS, -2.78), engine); k.at(t(0.0, AXIS, -2.5) * rx(-PI * 0.5), |k| { k.lathe(Vec3::ZERO, &[(0.62, 0.0), (0.66, 0.08), (0.66, 0.42), (0.6, 0.52), (0.55, 0.5), (0.58, 0.4), (0.58, 0.0)], 20, BAND) });
    k.at(t(0.0, AXIS, -3.25), |k| { k.at(rx(-PI * 0.5), |k| k.lathe(Vec3::ZERO, &[(0.15, 0.0), (0.13, 0.14), (0.05, 0.22), (0.0, 0.23)], 12, PALE)); for a in [1.25f32, 1.25 + PI] { k.at(rz(a), |k| { let z = if bent && a > 2.0 { 0.55 } else { 0.0 }; k.br(vec3(0.42, 0.0, 0.0), vec3(0.74, 0.16, 0.05), 0.015, Quat::from_rotation_x(0.5), DECK); k.at(t(0.76, 0.0, 0.0) * ry(-z), |k| { k.br(vec3(0.24, 0.0, 0.0), vec3(0.52, 0.18, 0.04), 0.015, Quat::from_rotation_x(0.35), DECK); k.br(vec3(0.52, 0.0, 0.0), vec3(0.1, 0.17, 0.045), 0.01, Quat::from_rotation_x(0.35), YELLOW) }) }) } }); k.sb(vec3(0.0, AXIS, -2.85), vec3(1.2, 1.2, 0.9));
}
/// Wedge before and behind a wheel, tied together.
fn chocks(k: &mut K, c: Vec3) { for o in [-1.0f32, 1.0] { k.ex(&[vec2(-0.13, 0.0), vec2(0.13, 0.0), vec2(0.13, 0.2)], 0.32, 0.01, t(c.x, 0.0, c.z + o * 0.52) * ry(o * PI * 0.5), YELLOW) } if k.hi() { k.pipe(&[vec3(c.x + 0.2, 0.05, c.z - 0.5), vec3(c.x + 0.28, 0.02, c.z), vec3(c.x + 0.2, 0.05, c.z + 0.5)], 0.1, 0.012, 5, DECK_D) } }

// ---- three that do not fly today ----
/// Under its cover: the tarpaulin lies over both wings, seat and tail and is held down with sacks, only the nose looks out. From every side it is a shape under cloth, not an aircraft to run to.
fn plane_tarp(k: &mut K) {
    k.at(pose(), |k| { body(k, Part::Whole); nose(k, false); for sx in [-1.0f32, 1.0] { gear(k, sx) } }); for sx in [-1.0f32, 1.0] { chocks(k, vec3(sx * 1.15, 0.0, -1.35)) }
    let (nu, nx) = [(12usize, 22usize), (8, 10), (6, 4)][k.lod as usize]; let wob = |a: f32, b: f32| (a * 2.7 + b * 1.3).sin() * 0.05 + (a * 5.9).sin() * 0.03;
    // over the wing: a strip across the wing's depth, sagging between the struts, its hems at different heights
    let over = |u: f32, x: f32| { let (z, y) = (key(&[(0.0, -2.24), (0.16, -2.17), (0.27, -2.02), (0.5, -1.2), (0.73, -0.38), (0.84, -0.22), (1.0, -0.12)], u), key(&[(0.0, 0.95), (0.16, 1.7), (0.27, 2.86), (0.5, 2.94), (0.73, 2.66), (0.84, 1.75), (1.0, 1.05)], u)); let hem = (u - 0.5).abs() * 2.0; vec3(x, y - 0.05 * (x * 1.9).sin().powi(2) + if hem > 0.9 { wob(x, 1.0) * 2.0 } else { 0.0 }, z + wob(x, u) * hem * 1.6) };
    k.put(cloth(outward(grid(&lin(0.0, 1.0, nu), &lin(-4.95, 4.95, nx), 60.0, over))), TARP); for o in [-1.0f32, 1.0] { let end: Vec<Vec3> = lin(0.0, 1.0, nu).iter().map(|u| over(*u, o * 4.95)).collect(); for w in end.windows(2) { let (a, b) = (w[0], w[1]); if (b.z - a.z).abs() > 0.02 { let mut m = MeshData::new(); for v in [vec3(o * 5.03, 1.1, a.z), vec3(o * 5.03, 1.1, b.z), vec3(o * 4.95, b.y, b.z), vec3(o * 4.95, a.y, a.z)] { m.verts.push(Vertex::new(v, Vec3::X * o, vec2(v.z, v.y))) } m.idx = vec![0, 2, 1, 0, 3, 2, 0, 1, 2, 0, 2, 3]; k.put(m, TARP.k(0.94)) } } }
    let back = |u: f32, z: f32| { let r = key(&[(-0.35, 0.72), (1.2, 0.68), (2.6, 0.5), (3.3, 0.62), (4.6, 0.5)], z); let top = key(&[(-0.35, 2.2), (0.6, 2.2), (1.6, 1.78), (3.1, 1.42), (3.75, 2.05), (4.3, 1.95), (4.62, 1.2)], z); let a = u * 2.0 - 1.0; let f = a.abs(); vec3(a.signum() * r * (f * 1.5).min(1.0) * (1.0 + 0.12 * f) + wob(z, a) * f, lerp(top, 0.62, ((f - 0.45) / 0.55).max(0.0).powf(0.8)) - 0.1 * f + wob(z * 1.7, a) * f, z) };
    k.put(cloth(outward(grid(&lin(0.0, 1.0, nu), &lin(-0.35, 4.6, nx), 60.0, back))), TARP.k(0.97)); for (x, z) in [(1.05f32, 0.9f32), (-1.02, 1.6), (0.9, 3.0)] { let sx = x.signum(); if k.lod < 2 { k.rod(vec3(x * 0.72, 1.05, z), vec3(x + sx * 0.18, 0.2, z), 0.014, 4, DECK) } sack(k, vec3(x + sx * 0.2, 0.14, z), vec3(0.6, 0.28, 0.36), PI * 0.5, (z * 10.0) as i32) }
    for x in [-4.6f32, -2.9, -1.3, 1.3, 2.9, 4.6] { if k.lod < 2 { k.rod(vec3(x, 1.0, -2.28), vec3(x, 0.2, -2.6), 0.014, 4, DECK) } sack(k, vec3(x, 0.14, -2.65), vec3(0.6, 0.28, 0.36), 0.1, x as i32 + 40) } k.sb(vec3(0.0, 1.95, -1.2), vec3(9.9, 1.9, 1.95)); k.sb(vec3(0.0, 1.4, 2.0), vec3(1.4, 1.3, 4.8));
}
/// Engine out: a bare firewall with loose pipes, before it the engine on its stand over a tray, the ring on the floor, tools in a row.
fn plane_engine(k: &mut K) {
    k.at(pose(), |k| { body(k, Part::Whole); for sx in [-1.0f32, 1.0] { wings(k, sx); gear(k, sx) } k.at(t(0.0, AXIS, -2.52) * rx(-PI * 0.5), |k| k.c(Vec3::ZERO, 0.5, 0.5, 0.05, 18, 0.0, GALV)); if k.lod < 2 { for i in 0..4 { let a = PI * 0.25 + i as f32 * PI * 0.5; k.rod(vec3(a.cos() * 0.4, AXIS + a.sin() * 0.4, -2.55), vec3(a.cos() * 0.27, AXIS + a.sin() * 0.27, -2.84), 0.022, 6, PLATE_D) } k.ring(vec3(0.0, AXIS, -2.84), 0.27, 0.022, 14, PLATE_D); for (x, y, l) in [(-0.16f32, 0.12f32, 0.62f32), (0.1, -0.05, 0.5), (0.22, 0.2, 0.8)] { k.pipe(&[vec3(x, AXIS + y, -2.55), vec3(x, AXIS + y, -2.72), vec3(x * 1.1, AXIS + y - l * 0.6, -2.74), vec3(x * 1.3, AXIS + y - l, -2.68)], 0.08, 0.02, 6, if x > 0.15 { RED } else { BLACK }) } } }); for sx in [-1.0f32, 1.0] { chocks(k, vec3(sx * 1.15, 0.0, -1.35)) }
    k.at(t(0.35, 0.0, -4.75) * ry(0.35), |k| { k.at(t(0.0, 1.02, 0.0), engine); for sx in [-1.0f32, 1.0] { k.beam(vec3(sx * 0.62, 0.12, -0.55), vec3(sx * 0.62, 0.12, 0.6), 0.08, 0.1, 0.0, YELLOW); k.beam(vec3(sx * 0.62, 0.12, 0.45), vec3(sx * 0.3, 1.02, 0.3), 0.07, 0.07, 0.0, YELLOW); k.beam(vec3(sx * 0.62, 0.12, -0.2), vec3(sx * 0.42, 0.72, 0.3), 0.05, 0.05, 0.0, YELLOW); for z in [-0.5f32, 0.55] { wheel(k, vec3(sx * 0.62, 0.09, z), 0.09, 0.06) } } k.b(vec3(0.0, 0.12, 0.45), vec3(1.24, 0.08, 0.1), 0.0, YELLOW); k.b(vec3(0.0, 1.02, 0.32), vec3(0.74, 0.12, 0.08), 0.0, YELLOW); k.b(vec3(0.0, 0.03, -0.1), vec3(0.9, 0.06, 0.8), 0.0, GALV); k.b(vec3(0.0, 0.055, -0.1), vec3(0.8, 0.03, 0.7), 0.0, OIL); k.sb(vec3(0.0, 0.75, 0.05), vec3(1.3, 1.5, 1.2)) });
    if k.lod < 2 { k.ring(vec3(-1.6, 0.1, -4.4), 0.6, 0.07, 18, BAND); k.b(vec3(1.9, 0.2, -4.3), vec3(0.7, 0.36, 0.34), 0.02, RED); k.b(vec3(1.9, 0.4, -4.13), vec3(0.7, 0.05, 0.3), 0.0, RED); k.at(t(2.0, 0.02, -5.1) * ry(0.12), |k| { k.b(Vec3::ZERO, vec3(1.3, 0.02, 0.6), 0.0, TARP); for i in 0..6 { k.b(vec3(-0.5 + i as f32 * 0.2, 0.025, 0.02 * i as f32), vec3(0.035, 0.03, 0.42 - 0.045 * i as f32), 0.0, CHROME) } }); k.c(vec3(-0.75, 0.0, -5.2), 0.05, 0.05, 0.1, 9, 0.01, PALE) }
}
/// Wings off: both sides end in bare spars, a trestle under each. The four halves stand on edge in padded racks left and right, two walls 1.7 m high, so no one takes it for ready from any side.
fn plane_wing(k: &mut K) {
    k.at(pose(), |k| { body(k, Part::Whole); nose(k, false); for sx in [-1.0f32, 1.0] { gear(k, sx); for (y, z) in [(2.64f32, -1.6f32), (2.64, -0.8), (AXIS - 0.36, -1.4), (AXIS - 0.36, -0.6)] { k.b(vec3(sx * 0.75, y, z), vec3(0.5, 0.09, 0.05), 0.0, DECK) } } k.at(t(0.0, 2.62, -1.95), |k| k.b(vec3(0.0, 0.02, 0.75), vec3(1.2, 0.14, 1.42), 0.03, SKIN)) }); for sx in [-1.0f32, 1.0] { chocks(k, vec3(sx * 1.15, 0.0, -1.35)) }
    k.mir(|k| { for z in [-2.0f32, -0.7] { k.beam(vec3(1.25, 0.0, z), vec3(0.98, 1.2, z), 0.07, 0.07, 0.0, YELLOW); k.beam(vec3(0.7, 0.0, z), vec3(0.94, 1.2, z), 0.07, 0.07, 0.0, YELLOW) } k.b(vec3(0.96, 1.22, -1.35), vec3(0.12, 0.08, 1.5), 0.0, YELLOW);
        k.at(t(3.5, 0.2, -2.6) * ry(-PI * 0.5 - 0.06), |k| { for (o, a, b) in [(-0.22f32, 0.0f32, 4.8f32), (0.2, 0.3, 4.2)] { k.at(t(0.0, 1.52, o) * rx(PI * 0.5 - 0.05 * o.signum()), |k| panel(k, a, b)) } for x in [0.8f32, 3.6] { k.b(vec3(x, -0.08, 0.0), vec3(0.14, 0.12, 1.5), 0.0, DECK_D); for z in [-0.62f32, 0.62] { k.beam(vec3(x, 0.0, z), vec3(x, 1.25, z * 0.72), 0.09, 0.09, 0.0, DECK_D) } k.b(vec3(x, 0.02, 0.0), vec3(0.3, 0.1, 0.9), 0.02, TARP) } k.sb(vec3(2.4, 0.72, 0.0), vec3(4.8, 1.6, 0.95)) }) });
}
// ---- one that never will again ----
/// It came down beside the runway and stayed: body broken behind the seat, nose in the earth it pushed up, one wing torn off, one on its tip, one straight up. The crew has given the place
/// a number, chocks for the wheel that is left, and a sign: officially it is parked.
fn plane_crash(k: &mut K) {
    k.at(t(0.0, -0.8, 0.0) * ry(0.1) * rz(0.26) * t(0.0, 0.0, -2.6) * rx(-0.1) * t(0.0, 0.0, 2.6), |k| { body(k, Part::Front); nose(k, true);
        k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)) * t(0.1, 2.6, -1.95) * rz(-0.72) * ry(0.12), |k| { panel(k, 0.0, 3.5); k.sb(vec3(1.75, 0.03, 0.75), vec3(3.4, 0.16, 1.4)) }); k.at(t(0.35, AXIS - 0.1, -1.75) * rz(0.95), |k| { panel(k, 0.0, 2.3); k.sb(vec3(1.15, 0.03, 0.75), vec3(2.2, 0.16, 1.4)) }) });
    k.at(t(1.5, -0.98, 2.3) * ry(0.85) * rz(-0.42) * t(0.0, 0.0, -0.9), |k| body(k, Part::Rear)); // the tail, turned away
    k.at(t(1.5, 0.12, -4.6) * ry(-0.5) * rz(0.1), |k| { panel(k, 0.0, 4.1); k.sb(vec3(2.05, 0.03, 0.75), vec3(4.1, 0.2, 1.4)) }); // the wing that flew on a little
    // the earth it pushed up, the furrow behind it, clods
    for (i, (x, z, r, h)) in [(0.2f32, -3.4f32, 1.8f32, 0.7f32), (-1.2, -2.9, 1.2, 0.5), (1.5, -2.7, 1.2, 0.46), (-1.0, 1.8, 0.9, 0.3), (0.2, 3.6, 1.0, 0.26), (-0.9, 4.7, 0.8, 0.22), (0.5, 5.6, 0.7, 0.16)].into_iter().enumerate() { mound(k, vec2(x, z), r, h, i as i32) }
    if k.lod < 2 { for i in 0..16 { let (a, b, e) = (hash2(i, 1, 85), hash2(i, 2, 85), hash2(i, 3, 85)); k.at(t((a - 0.5) * 6.4, 0.04, -4.8 + b * 10.0) * ry(e * 6.0) * rz(0.4 * a), |k| k.b(Vec3::ZERO, vec3(0.16 + 0.24 * e, 0.13 + 0.1 * a, 0.2), 0.04, EARTH.k(0.75 + 0.2 * b))) } }
    k.sb(vec3(0.2, 0.2, -3.4), vec3(2.6, 0.7, 1.7)); k.at(t(-2.3, 0.0, 0.2), |k| { wheel(k, vec3(0.0, 0.44, 0.0), 0.44, 0.2); k.beam(vec3(0.1, 0.44, 0.0), vec3(0.75, 0.75, -0.3), 0.06, 0.09, 0.0, TRIM); chocks(k, Vec3::ZERO); k.sb(vec3(0.0, 0.44, 0.0), vec3(0.25, 0.88, 0.88)) });
    k.at(t(-3.7, 0.0, -3.6) * ry(0.16), |k| { for x in [-0.7f32, 0.7] { k.b(vec3(x, 0.62, 0.0), vec3(0.09, 1.9, 0.09), 0.0, DECK_D) } k.b(vec3(0.0, 1.32, -0.06), vec3(1.9, 0.82, 0.05), 0.02, PLATE_D); sten(k, t(0.0, 1.49, -0.09), "STAND 4", 0.26, STENCIL); sten(k, t(0.0, 1.14, -0.09), "OCCUPIED", 0.2, YELLOW); k.sb(vec3(0.0, 0.95, 0.0), vec3(1.9, 1.6, 0.14)) });
    k.sb(vec3(-1.93, 0.4, -0.95), vec3(1.05, 1.0, 2.3)); // the corner between the slanting wing and the wheel: a walker got wedged in it
}

/// Earth pushed up by something heavy: a flat heap with a torn rim.
fn mound(k: &mut K, c: Vec2, r: f32, h: f32, i: i32) { let n = [18usize, 11, 7][k.lod as usize]; let m = grid(&lin(0.0, TAU, n), &[1.0, 0.8, 0.55, 0.3, 0.02], 18.0, |a, q| { let j = ((a / TAU * n as f32).round() as i32).rem_euclid(n as i32); let e = hash2(j, (q * 20.0) as i32 + i * 31, 83) - 0.5; let w = 1.0 + 0.2 * (a * 3.0 + i as f32).sin() + 0.3 * e; vec3(c.x + a.cos() * r * q * w, if q > 0.99 { -0.15 } else { h * (1.0 - q * q) * (1.0 + 0.5 * e) }, c.y + a.sin() * r * q * w * 0.85) }); k.put(crate::region_plain::outward_up(m), EARTH.k(0.86 + 0.05 * (i % 3) as f32)) }
fn clod(k: &mut K, at: Vec3, i: i32) { let (a, e) = (hash2(i, 1, 85), hash2(i, 3, 85)); k.at(t(at.x, at.y + 0.04, at.z) * ry(e * 6.0) * rz(0.4 * a), |k| k.b(Vec3::ZERO, vec3(0.16 + 0.24 * e, 0.13 + 0.1 * a, 0.2), 0.04, EARTH.k(0.75 + 0.2 * hash2(i, 2, 85)))) }
// ---- the trail of the forty-second landing, from the west cliff to STAND 4. Right (+X) is the way it went ----
/// The first wheel it lost, upright in the earth, with the end of its strut.
fn lost_wheel(k: &mut K) { mound(k, vec2(0.0, 0.0), 0.85, 0.22, 3); k.at(t(0.0, -0.04, 0.0) * rz(0.22) * ry(1.3), |k| { wheel(k, vec3(0.0, 0.44, 0.0), 0.44, 0.2); k.beam(vec3(0.1, 0.46, 0.0), vec3(0.78, 1.02, -0.2), 0.06, 0.09, 0.0, TRIM); k.beam(vec3(0.1, 0.42, 0.0), vec3(0.62, 0.62, 0.34), 0.05, 0.07, 0.0, TRIM) }); if k.lod < 2 { for i in 0..5 { clod(k, vec3(-1.4 + 0.3 * i as f32, 0.0, 0.7 - 0.45 * (i % 3) as f32), i) } } k.sb(vec3(0.0, 0.42, 0.0), vec3(0.8, 0.9, 0.6)) }
/// Seven metres of furrow: a low lip of earth on either side, clods, grass torn out to the right.
fn furrow(k: &mut K) { for i in 0..6 { let f = i as f32; let o = if i % 2 == 0 { 0.62f32 } else { -0.62 }; mound(k, vec2(-3.0 + f * 1.2, o), 0.95, 0.2 + 0.05 * (i % 3) as f32, i + 5) } mound(k, vec2(3.9, 0.1), 0.8, 0.34, 12); if k.lod < 2 { for i in 0..14 { clod(k, vec3(-3.4 + 0.58 * i as f32, 0.02, (hash2(i, 5, 85) - 0.5) * 2.9), i + 20) } } k.sb(vec3(3.9, 0.02, 0.1), vec3(1.0, 0.4, 1.0)) }
/// He jumped. The parachute hangs in a dead tree, its harness empty and open.
fn lost_chute(k: &mut K) {
    let wood = s(Mat::Bark, 0x8E7A66); let top = vec3(0.35, 5.1, 0.1); k.tube(&[vec3(0.0, -0.3, 0.0), vec3(0.08, 1.4, 0.05), vec3(-0.05, 3.1, 0.0), vec3(0.3, 4.9, 0.1)], &[0.3, 0.21, 0.15, 0.06], 10, wood); for (a, b, c, r) in [(vec3(0.0, 2.2, 0.0), vec3(-1.1, 3.2, 0.3), vec3(-1.9, 3.6, 0.2), 0.1f32), (vec3(0.0, 2.9, 0.0), vec3(1.2, 3.8, -0.4), vec3(1.9, 4.2, -0.5), 0.1), (vec3(0.0, 3.3, 0.0), vec3(0.1, 4.1, 0.9), vec3(0.3, 4.4, 1.5), 0.08), (vec3(0.0, 1.5, 0.0), vec3(0.5, 2.0, -0.7), vec3(0.9, 2.2, -1.1), 0.07)] { k.tube(&[a, b, c], &[r, r * 0.7, r * 0.3], 7, wood) }
    // cloth over the crown: eight gores, folds between them, one side torn down further than the other
    let nu = [32usize, 16, 8][k.lod as usize]; let nv = [7usize, 4, 2][k.lod as usize]; let over = |a: f32, v: f32| { let fold = 1.0 + 0.09 * v * (a * 8.0).cos(); let rad = 2.35 * (v * 1.45).sin() * fold; let drop = 0.3 * v + (1.5 + 0.75 * (a - 0.6).cos()) * v * v * v + 0.12 * v * (a * 5.0 + 1.0).sin(); top + vec3(a.cos() * rad, 0.12 - drop, a.sin() * rad) };
    for g in 0..8 { let (a, b) = (g as f32 / 8.0 * TAU, (g + 1) as f32 / 8.0 * TAU); k.put(cloth(crate::region_plain::outward_up(grid(&lin(a, b, nu / 8), &lin(0.02, 1.0, nv), 70.0, |a, v| over(a, v)))), if g % 2 == 0 { s(Mat::Fabric, 0xEFE6D0) } else { s(Mat::Fabric, 0xD9705A) }) }
    let hang = vec3(-1.5, 0.95, 0.5); if k.lod < 2 { for g in 0..8 { let a = g as f32 / 8.0 * TAU; let p = over(a, 1.0); if p.x < 0.9 { k.rod(p, hang + vec3(0.0, 0.42, if g % 2 == 0 { 0.13 } else { -0.13 }), 0.012, 4, PALE) } } }
    k.at(t(hang.x, hang.y, hang.z), |k| { for z in [-0.14f32, 0.14] { k.pipe(&[vec3(0.0, 0.45, z), vec3(0.05, 0.1, z * 1.3), vec3(0.02, -0.3, z), vec3(-0.12, -0.42, z * 0.6)], 0.08, 0.028, 5, DECK_D) } k.b(vec3(0.07, 0.08, 0.0), vec3(0.05, 0.08, 0.36), 0.01, YELLOW); k.b(vec3(-0.02, -0.33, 0.0), vec3(0.26, 0.05, 0.3), 0.01, DECK_D) }); k.sb(vec3(0.0, 1.3, 0.0), vec3(0.6, 3.2, 0.6));
}
/// The pilot's seat, set down facing the view as if on purpose; flask and cup beside it.
fn lost_seat(k: &mut K) {
    k.b(vec3(0.0, 0.17, 0.0), vec3(0.62, 0.08, 0.58), 0.02, PLATE_D); k.b(vec3(0.0, 0.27, -0.01), vec3(0.52, 0.13, 0.5), 0.05, s(Mat::Leather, 0x8C5A3A)); k.at(t(0.0, 0.2, 0.28) * rx(0.2), |k| { k.b(vec3(0.0, 0.42, 0.03), vec3(0.6, 0.86, 0.05), 0.02, PLATE_D); k.b(vec3(0.0, 0.42, -0.03), vec3(0.48, 0.74, 0.1), 0.04, s(Mat::Leather, 0x8C5A3A)) }); for x in [-0.33f32, 0.33] { k.b(vec3(x, 0.33, 0.02), vec3(0.04, 0.3, 0.5), 0.015, PLATE) } if k.lod < 2 { for x in [-0.14f32, 0.14] { k.pipe(&[vec3(x, 0.95, 0.34), vec3(x, 0.4, 0.1), vec3(x * 2.4, 0.36, -0.1), vec3(x * 3.2, 0.03, -0.34)], 0.08, 0.02, 5, DECK) } k.c(vec3(0.62, 0.0, -0.1), 0.055, 0.055, 0.28, 12, 0.01, RED); k.c(vec3(0.62, 0.28, -0.1), 0.045, 0.04, 0.06, 12, 0.005, PALE); k.c(vec3(0.74, 0.0, -0.24), 0.035, 0.042, 0.07, 10, 0.0, PALE) } k.sb(vec3(0.0, 0.25, 0.0), vec3(0.66, 0.5, 0.62)); k.sb(vec3(0.0, 0.7, 0.36), vec3(0.62, 0.8, 0.14));
    // his number on the back, so that one who comes along the path knows whose seat it is; helmet and scarf on top, the map he did not need any more beside it
    let hide = s(Mat::Leather, 0xA8663A); k.at(t(0.0, 0.2, 0.28) * rx(0.2), |k| {
        k.b(vec3(0.0, 0.5, 0.056), vec3(0.5, 0.4, 0.014), 0.0, SKIN); sten(k, t(0.0, 0.5, 0.073) * ry(PI), "42", 0.3, DARK_INK);
        k.dome(vec3(0.15, 0.86, 0.0), 0.14, 0.17, 14, hide); if k.lod < 2 { for x in [0.02f32, 0.28] { k.b(vec3(x, 0.8, 0.01), vec3(0.03, 0.16, 0.12), 0.01, hide) } for x in [0.095f32, 0.205] { k.at(t(x, 0.93, 0.12) * rx(PI * 0.5), |k| { k.c(Vec3::ZERO, 0.048, 0.048, 0.025, 12, 0.004, TRIM); k.c(vec3(0.0, 0.02, 0.0), 0.036, 0.036, 0.012, 12, 0.0, GLASS_D) }) } }
        let n = [12usize, 6, 3][k.lod as usize]; let m = grid(&lin(0.0, 1.0, n), &[0.0, 1.0], 99.0, |u, v| vec3(-0.2 - 0.62 * u, 0.86 + 0.1 * (u * 6.5).sin() - 0.12 * u + (v - 0.5) * 0.2, 0.03 + 0.95 * u + 0.09 * (u * 8.0).sin())); k.put(cloth(m), s(Mat::Fabric, 0xE2523C)); k.b(vec3(-0.2, 0.84, 0.0), vec3(0.14, 0.12, 0.17), 0.03, s(Mat::Fabric, 0xD04834)) });
    k.at(t(0.95, 0.035, -0.95) * ry(0.5), |k| { let sheet = s(Mat::Fabric, 0xF3E9CF); for i in 0..4 { let f = i as f32; k.br(vec3(-0.39 + 0.26 * f, 0.012, 0.0), vec3(0.27, 0.012, 0.72), 0.0, Quat::from_rotation_z(if i % 2 == 0 { 0.1 } else { -0.1 }), sheet) }
        if k.lod < 2 { k.b(vec3(-0.36, 0.03, 0.12), vec3(0.2, 0.006, 0.4), 0.0, s(Mat::Fabric, 0x7FB6C4)); k.beam(vec3(-0.44, 0.036, -0.2), vec3(0.4, 0.036, 0.18), 0.03, 0.006, 0.0, RED); for (i, (x, z)) in [(-0.46f32, -0.32f32), (0.46, -0.3), (0.44, 0.33), (-0.47, 0.34)].into_iter().enumerate() { k.br(vec3(x, 0.05, z), vec3(0.13, 0.08, 0.1), 0.03, Quat::from_rotation_y(i as f32 * 1.3), s(Mat::Rock, 0xB9AE9C)) } } });
}
/// Three metres of the lower wing, driven into the ground like a door that leads nowhere.
fn lost_wing(k: &mut K) { mound(k, vec2(0.1, 0.1), 1.3, 0.34, 7); k.at(ry(0.3) * rz(0.16) * t(0.05, -0.35, -0.75) * rz(PI * 0.5), |k| { panel(k, 0.0, 3.1); k.sb(vec3(1.5, 0.03, 0.75), vec3(3.0, 0.24, 1.44)); if k.lod < 2 { for z in [0.35f32, 1.1] { k.rod(vec3(2.2, 0.05, z), vec3(2.0, 0.75, z + 0.1), 0.02, 5, TRIM) } } }); if k.lod < 2 { for i in 0..6 { clod(k, vec3(-1.2 + 0.5 * i as f32, 0.0, -1.2 + 0.5 * (i % 4) as f32), i + 40) } } }
/// The hatch of the mail hold, on its edge in the grass, window still whole.
fn lost_door(k: &mut K) { mound(k, vec2(0.0, 0.0), 0.8, 0.2, 9); k.at(ry(-0.25) * rx(-0.2) * rz(0.12), |k| { k.b(vec3(0.0, 0.62, 0.0), vec3(1.15, 1.5, 0.07), 0.05, SKIN); k.b(vec3(0.0, 1.02, 0.0), vec3(0.5, 0.36, 0.085), 0.04, TRIM); k.b(vec3(0.0, 1.02, 0.0), vec3(0.42, 0.28, 0.1), 0.03, GLASS_D); k.b(vec3(0.0, 0.3, 0.0), vec3(1.16, 0.14, 0.076), 0.0, BAND); sten(k, t(0.0, 0.6, -0.045), "MAIL", 0.26, DECK_D); for y in [0.2f32, 1.1] { k.b(vec3(-0.62, y, 0.0), vec3(0.12, 0.14, 0.04), 0.01, PLATE_D) } k.rod(vec3(0.42, 0.52, -0.08), vec3(0.42, 0.74, -0.08), 0.018, 6, GALV); k.sb(vec3(0.0, 0.62, 0.0), vec3(1.15, 1.5, 0.16)) }) }
/// What the search party has gathered: sacks, an open case full of letters, and those that got away again.
fn lost_mail(k: &mut K) {
    for (i, (x, y, z, w)) in [(-0.9f32, 0.24f32, 0.2f32, 0.3f32), (-0.35, 0.24, 0.75, -0.2), (-0.62, 0.62, 0.45, 0.8)].into_iter().enumerate() { sack(k, vec3(x, y, z), vec3(0.86, 0.5, 0.56), w, i as i32 + 70) } let case = s(Mat::Leather, 0x9A6238); let paper = |i: i32| s(Mat::Fabric, [0xF6F0DF, 0xEFE3C4, 0xF3EDE4, 0xD7E2E6][(hash2(i, 9, 91) * 3.99) as usize]);
    k.at(t(0.55, 0.0, 0.1) * ry(0.35), |k| { k.b(vec3(0.0, 0.1, 0.0), vec3(0.74, 0.2, 0.5), 0.03, case); k.at(t(0.0, 0.2, 0.25) * rx(0.32), |k| { k.b(vec3(0.0, 0.25, 0.04), vec3(0.74, 0.5, 0.08), 0.03, case); k.b(vec3(0.0, 0.25, -0.005), vec3(0.64, 0.4, 0.02), 0.0, s(Mat::Fabric, 0xD9705A)) }); for i in 0..if k.lod == 2 { 1 } else { 9 } { let e = hash2(i, 4, 91); k.br(vec3(-0.25 + 0.062 * i as f32, 0.23 + 0.03 * e, (e - 0.5) * 0.2), vec3(0.24, 0.012, 0.16), 0.0, Quat::from_rotation_y(e * 3.0) * Quat::from_rotation_x(0.3 * (e - 0.5)), paper(i)) } });
    if k.lod < 2 { for i in 0..34 { let (a, e, q) = (hash2(i, 6, 91), hash2(i, 7, 91), hash2(i, 8, 91)); let far = a * a; k.br(vec3(0.9 + far * 4.6, 0.03 + 0.05 * q * q, (e - 0.5) * (1.2 + 3.4 * far)), vec3(0.24, 0.01, 0.16), 0.0, Quat::from_rotation_y(q * TAU) * Quat::from_rotation_z((e - 0.5) * 0.5), paper(i + 11)) } } k.sb(vec3(-0.6, 0.4, 0.45), vec3(1.4, 0.8, 1.1)); k.sb(vec3(0.55, 0.15, 0.1), vec3(0.76, 0.3, 0.6))
}
/// The crew's pointer: a yellow arrow on a stake, "42". It points to the right.
fn found_sign(k: &mut K) { k.b(vec3(0.0, 0.42, 0.0), vec3(0.09, 1.44, 0.09), 0.0, DECK_D); k.ex(&[vec2(-0.62, 0.0), vec2(0.4, 0.0), vec2(0.4, -0.14), vec2(0.86, 0.22), vec2(0.4, 0.58), vec2(0.4, 0.44), vec2(-0.62, 0.44)], 0.05, 0.01, t(0.0, 1.12, 0.0), YELLOW); sten(k, t(-0.08, 1.34, 0.0), "42", 0.3, DARK_INK); sten(k, t(-0.08, 1.34, 0.0) * ry(PI), "42", 0.3, DARK_INK); k.sb(vec3(0.0, 0.8, 0.0), vec3(0.2, 1.6, 0.2)) }

// ---- cover and gear ----
/// Splinter wall, 5 m: earth between planks and posts, closed at the ends, a row of sacks on top, 1.25 m high.
fn blast_wall(k: &mut K) {
    if k.lod < 2 { for r in 0..4 { let e = hash2(r, 3, 77); let (y, h) = (r as f32 * 0.27, 0.262); let p = if r % 2 == 0 { DECK } else { DECK_D }; for o in [-1.0f32, 1.0] { k.b(vec3(0.02 * e, y, o * 0.44), vec3(5.0 - 0.06 * e, h, 0.07), 0.01, p); k.b(vec3(o * 2.47, y, 0.0), vec3(0.07, h, 0.82), 0.01, p) } } k.b(vec3(0.0, 0.92, 0.0), vec3(4.9, 0.05, 0.84), 0.0, EARTH);
        for o in [-1.0f32, 1.0] { for i in 0..4 { let x = -2.1 + i as f32 * 1.4; k.b(vec3(x, 0.38, o * 0.53), vec3(0.14, 1.3, 0.12), 0.015, DECK_D); if k.hi() { k.bolt(vec3(x, 0.7, o * 0.59), vec3(0.0, 0.0, o), 0.04, GALV); k.bolt(vec3(x, 0.2, o * 0.59), vec3(0.0, 0.0, o), 0.04, GALV) } } } }
    else { k.b(vec3(0.0, 0.4, 0.0), vec3(5.0, 1.1, 0.95), 0.0, DECK_D) }
    for i in 0..6 { sack(k, vec3(-2.05 + i as f32 * 0.82, 1.1, if i % 2 == 0 { 0.03 } else { -0.03 }), vec3(0.86, 0.33, 0.8), 0.0, i + 60) } k.sb(vec3(0.0, 0.5, 0.0), vec3(5.0, 1.5, 1.02));
}
/// Low trolley for the armoury's freight: four small wheels, a drawbar, two long cases and a short one, strapped down.
fn trolley(k: &mut K) {
    block(k, vec3(0.0, 0.42, 0.0), vec3(1.3, 0.12, 2.7), PLATE); for x in [-0.55f32, 0.55] { for z in [-0.95f32, 0.95] { wheel(k, vec3(x, 0.2, z), 0.2, 0.14) } k.b(vec3(x * 1.12, 0.52, 0.0), vec3(0.06, 0.12, 2.7), 0.0, PLATE_D) } k.beam(vec3(0.0, 0.36, -1.3), vec3(0.0, 0.2, -2.3), 0.09, 0.07, 0.0, YELLOW); k.ring(vec3(0.0, 0.2, -2.38), 0.09, 0.025, 10, YELLOW);
    for (x, z, q, y, n) in [(-0.3f32, 0.0f32, vec3(0.5, 0.44, 2.2), 0.7f32, 0i32), (0.28, 0.0, vec3(0.5, 0.44, 2.2), 0.7, 1), (0.0, 0.35, vec3(0.86, 0.42, 1.1), 1.135, 2)] { k.b(vec3(x, y, z), q, 0.015, if n == 1 { DECK } else { PLATE_D }); if k.lod < 2 { for o in [-0.36f32, 0.36] { k.b(vec3(x, y, z + o * q.z), vec3(q.x + 0.03, q.y + 0.02, 0.09), 0.0, if n == 1 { DECK_D } else { TRIM }) } sten(k, t(x, y, z - q.z * 0.5), ["7", "9", "NO SMOKING"][n as usize], [0.24, 0.24, 0.1][n as usize], STENCIL) } }
    for z in [-0.62f32, 0.62] { k.b(vec3(0.0, if z > 0.0 { 1.36 } else { 0.93 }, z), vec3(if z > 0.0 { 0.94 } else { 1.2 }, 0.02, 0.07), 0.0, BLACK) } k.sb(vec3(0.0, 0.7, 0.0), vec3(1.2, 0.48, 2.3)); k.sb(vec3(0.0, 1.13, 0.35), vec3(0.95, 0.46, 1.15));
}
/// The tug: low, heavy, broken down. Bonnet up, one front wheel off, a block under the axle.
fn tug(k: &mut K) {
    k.b(vec3(0.0, 0.56, 0.1), vec3(1.5, 0.52, 3.0), 0.05, PLATE); k.b(vec3(0.0, 0.95, 1.0), vec3(1.46, 0.3, 1.2), 0.05, PLATE); k.b(vec3(0.0, 1.02, -0.85), vec3(1.1, 0.42, 1.1), 0.04, PLATE_D); k.b(vec3(0.0, 1.22, -0.85), vec3(0.94, 0.06, 0.94), 0.0, HOLE); if k.lod < 2 { k.b(vec3(0.0, 1.27, -0.9), vec3(0.42, 0.2, 0.7), 0.03, PLATE); for i in 0..4 { k.c(vec3(-0.12, 1.36, -1.15 + i as f32 * 0.17), 0.035, 0.035, 0.1, 7, 0.0, RUST) } k.pipe(&[vec3(0.3, 1.24, -0.6), vec3(0.34, 1.42, -0.7), vec3(0.2, 1.38, -1.1)], 0.08, 0.025, 6, BLACK) }
    k.at(t(0.0, 1.24, -0.28) * rx(0.95), |k| { k.b(vec3(0.0, 0.02, -0.52), vec3(1.14, 0.04, 1.06), 0.02, PLATE); k.b(vec3(0.0, -0.01, -0.52), vec3(1.0, 0.03, 0.9), 0.0, PLATE_D) }); k.rod(vec3(0.45, 1.2, -1.0), vec3(0.45, 1.75, -0.65), 0.014, 5, GALV);
    for z in [-1.42f32, 1.62] { hazard(k, vec3(-0.75, 0.5, z), vec3(0.75, 0.5, z), 0.2) } k.b(vec3(0.0, 1.13, 0.72), vec3(0.56, 0.12, 0.5), 0.04, BLACK); k.b(vec3(0.0, 1.38, 0.98), vec3(0.56, 0.44, 0.1), 0.04, BLACK); k.rod(vec3(0.0, 0.95, 0.05), vec3(0.0, 1.42, 0.24), 0.025, 6, TRIM); k.at(t(0.0, 1.43, 0.25) * rx(0.4), |k| k.ring(Vec3::ZERO, 0.19, 0.022, 14, BLACK));
    for (x, z) in [(-0.68f32, 1.0f32), (0.68, 1.0), (0.68, -0.85)] { wheel(k, vec3(x, 0.4, z), 0.4, 0.26) } k.b(vec3(-0.5, 0.15, -0.85), vec3(0.3, 0.3, 0.3), 0.01, DECK); k.at(t(-1.35, 0.13, -1.25), |k| { k.c(vec3(0.0, -0.13, 0.0), 0.4, 0.4, 0.26, 18, 0.05, BLACK); k.c(vec3(0.0, -0.11, 0.0), 0.24, 0.24, 0.25, 14, 0.0, PALE) }); k.b(vec3(-1.3, 0.17, -0.3), vec3(0.6, 0.3, 0.32), 0.02, RED); sten(k, t(-0.76, 0.6, 0.08) * ry(PI * 0.5), "TUG", 0.24, STENCIL); sten(k, t(0.76, 0.6, 0.08) * ry(-PI * 0.5), "TUG", 0.24, STENCIL);
    k.sb(vec3(0.0, 0.62, 0.1), vec3(1.5, 1.0, 3.1)); k.sb(vec3(0.0, 1.2, -0.8), vec3(1.1, 0.3, 1.0)); k.sb(vec3(0.0, 1.5, -0.1), vec3(1.1, 0.75, 0.2)); k.sb(vec3(0.0, 1.25, 0.9), vec3(0.6, 0.5, 0.5));
}
/// What lies round an aircraft while the crew is at it: steps to the wing, a reel with its hose on the ground, a bottle on wheels, a can.
fn crew_set(k: &mut K) {
    for i in 0..4 { let (y, z) = (0.38 + i as f32 * 0.38, 0.75 - i as f32 * 0.4); k.b(vec3(0.0, y, z), vec3(0.8, 0.05, if i == 3 { 0.7 } else { 0.34 }), 0.0, GRID) } for x in [-0.42f32, 0.42] { k.beam(vec3(x, 0.05, 1.0), vec3(x, 1.52, -0.52), 0.05, 0.08, 0.0, YELLOW); k.b(vec3(x, 0.78, -0.72), vec3(0.06, 1.5, 0.06), 0.0, YELLOW); k.rod(vec3(x, 1.5, -0.72), vec3(x, 2.35, -0.72), 0.022, 6, YELLOW); k.rod(vec3(x, 2.35, -0.72), vec3(x, 1.0, 0.98), 0.022, 6, YELLOW); wheel(k, vec3(x, 0.08, -0.72), 0.08, 0.05) } k.sb(vec3(0.0, 0.38, 0.72), vec3(0.85, 0.09, 0.4)); k.sb(vec3(0.0, 0.76, 0.35), vec3(0.85, 0.09, 0.42)); k.sb(vec3(0.0, 1.14, -0.05), vec3(0.85, 0.09, 0.42)); k.sb(vec3(0.0, 0.79, -0.6), vec3(0.85, 1.55, 0.7));
    k.at(t(2.1, 0.0, -0.2), |k| { k.at(t(0.0, 0.52, 0.0) * rz(PI * 0.5), |k| { k.c(vec3(0.0, -0.28, 0.0), 0.3, 0.3, 0.56, 16, 0.0, BLACK); for y in [-0.33f32, 0.29] { k.c(vec3(0.0, y, 0.0), 0.46, 0.46, 0.04, 16, 0.0, RED) } }); for x in [-0.36f32, 0.36] { k.beam(vec3(x, 0.02, -0.4), vec3(x, 0.52, 0.0), 0.05, 0.05, 0.0, TRIM); k.beam(vec3(x, 0.02, 0.4), vec3(x, 0.52, 0.0), 0.05, 0.05, 0.0, TRIM) } k.sb(vec3(0.0, 0.5, 0.0), vec3(0.75, 1.0, 0.9)) });
    if k.lod < 2 { let n = if k.hi() { 22 } else { 10 }; let p: Vec<Vec3> = (0..=n).map(|i| { let f = i as f32 / n as f32; vec3(2.0 - f * 4.2 + 0.3 * (f * 9.0).sin(), 0.05, -0.65 - 0.9 * (f * 5.2).sin() * f.sqrt()) }).collect(); k.tube(&p, &[0.045], 7, BLACK); k.c(p[n] + vec3(-0.05, -0.05, 0.0), 0.07, 0.07, 0.12, 9, 0.0, GALV) }
    k.at(t(-1.5, 0.0, 0.7) * rx(0.12), |k| { k.c(vec3(0.0, 0.14, 0.0), 0.16, 0.16, 0.8, 12, 0.03, RED); k.dome(vec3(0.0, 0.94, 0.0), 0.16, 0.12, 12, RED); k.rod(vec3(0.0, 1.05, 0.0), vec3(0.0, 1.18, 0.0), 0.03, 6, GALV); for x in [-0.2f32, 0.2] { wheel(k, vec3(x, 0.15, 0.1), 0.15, 0.05) } k.pipe(&[vec3(-0.12, 0.7, 0.16), vec3(-0.12, 1.25, 0.24), vec3(0.12, 1.25, 0.24), vec3(0.12, 0.7, 0.16)], 0.06, 0.016, 5, TRIM) }); k.sb(vec3(-1.5, 0.6, 0.72), vec3(0.42, 1.2, 0.42)); k.c(vec3(-1.0, 0.0, 1.3), 0.13, 0.13, 0.32, 10, 0.02, PLATE_D);
}
/// Paint-thin skin of the yard, 37.25 x 38 m, four of them side by side (the last two turned round, so that no joint lies on the edge towards the grass): joints, cracks, oil and grass in the joints. The ground paint is one metre coarse and cannot draw a joint.
fn apron_joints(k: &mut K) {
    let tar = s(Mat::Flat, 0x5E5A52); let oil = s(Mat::Flat, 0x55514B); let line = |k: &mut K, a: Vec2, b: Vec2, w: f32, y: f32, p: S| { let d = b - a; let n = vec2(-d.y, d.x).normalize_or(Vec2::X) * w * 0.5; let m = grid(&[0.0, 1.0], &[1.0, -1.0], 60.0, |u, v| { let q = a + d * u + n * v; vec3(q.x, y, q.y) }); k.put(m, p) };
    let (cx, cz) = (7.45f32, 7.6f32); let w = [0.075f32, 0.1, 0.16][k.lod as usize]; for i in 1..5 { let x = -18.625 + cx * i as f32; line(k, vec2(x, 19.0), vec2(x, -19.0), w, 0.02, tar) } for j in 1..5 { let z = -19.0 + cz * j as f32; line(k, vec2(-18.625, z), vec2(18.625, z), w, 0.02, tar) }
    if k.lod == 2 { return }
    for i in 0..9 { let e = |n: i32| hash2(i, n, 87); let mut q = vec2(-18.0 + 7.45 * (i % 5) as f32 + 6.0 * e(1), -18.0 + 7.6 * ((i * 3) % 5) as f32 + 6.0 * e(2)); let mut a = e(3) * TAU; for n in 0..6 { a += (e(n + 10) - 0.5) * 1.3; let to = q + vec2(a.cos(), a.sin()) * (0.5 + 0.7 * e(n + 20)); if to.x.abs() < 18.4 && to.y.abs() < 18.8 { line(k, q, to, 0.036 - 0.004 * n as f32, 0.021, tar) } q = to } }
    for i in 0..13 { let e = |n: i32| hash2(i, n, 89); let c = vec2((e(1) - 0.5) * 34.0, (e(2) - 0.5) * 35.0); let rad = 0.1 + 0.5 * e(3) * e(3); let m = grid(&lin(0.0, TAU, 14), &[1.0, 0.0], 60.0, |a, v| { let w = 1.0 + 0.16 * (a * 3.0 + e(4) * 6.0).sin() + 0.1 * (a * 5.0 + e(5) * 6.0).sin(); vec3(c.x + a.cos() * rad * w * v * 1.25, 0.022, c.y + a.sin() * rad * w * v) }); k.put(crate::region_plain::outward_up(m), oil) }
    if k.lod == 0 { for i in 0..26 { let e = |n: i32| hash2(i, n, 91); let c = if i % 2 == 0 { vec2(-18.625 + cx * (e(1) * 5.0).floor(), (e(2) - 0.5) * 37.0) } else { vec2((e(1) - 0.5) * 36.0, -19.0 + cz * (1.0 + (e(2) * 4.0).floor())) }; for n in 0..5 { let a = n as f32 * 1.3 + e(6) * 6.0; let h = 0.09 + 0.12 * e(n + 30); k.cone(vec3(c.x + a.cos() * 0.03, 0.0, c.y + a.sin() * 0.03), vec3(c.x + a.cos() * (0.03 + h * 0.5), h, c.y + a.sin() * (0.03 + h * 0.5)), 0.012, 0.002, 4, s(Mat::Flat, 0x8FA04C)) } } }
}
/// What an engine loses while it stands: one torn pool with a darker heart, and drips on the side where it was pushed away. Never solid.
fn oil_spot(k: &mut K) {
    if k.lod == 2 { return } let n = if k.lod == 0 { 22 } else { 12 };
    let pool = |k: &mut K, i: i32, c: Vec2, r: f32, y: f32, p: S| { let e = |n: i32| hash2(i, n, 97) * TAU; let m = grid(&lin(0.0, TAU, n), &[1.0, 0.0], 60.0, |a, v| { let w = 1.0 + 0.2 * (a * 2.0 + e(1)).sin() + 0.13 * (a * 3.0 + e(2)).sin() + 0.08 * (a * 7.0 + e(3)).sin(); vec3(c.x + a.cos() * r * w * v, y, c.y + a.sin() * r * w * v) }); k.put(crate::region_plain::outward_up(m), p) };
    let (thin, thick) = (s(Mat::Flat, 0x4A4037), s(Mat::Flat, 0x352C25));
    pool(k, 0, Vec2::ZERO, 0.42, 0.024, thin); pool(k, 1, vec2(0.34, 0.2), 0.24, 0.0245, thin); pool(k, 2, vec2(-0.05, 0.03), 0.2, 0.026, thick);
    if k.lod == 0 { for i in 3..11 { let e = |n: i32| hash2(i, n, 101); pool(k, i, vec2(0.65 + 1.1 * e(1), 0.3 + 0.75 * (e(2) - 0.35)), 0.025 + 0.055 * e(3), 0.024, thick) } }
}
/// What the crew dropped when the lunch bell rang: the tow bar on its two small wheels, two chocks on a rope, a bucket.
fn towbar(k: &mut K) {
    k.beam(vec3(-1.75, 0.2, 0.0), vec3(1.5, 0.2, 0.0), 0.09, 0.09, 0.01, YELLOW); for z in [-0.34f32, 0.34] { k.beam(vec3(1.0, 0.2, 0.0), vec3(1.95, 0.24, z), 0.06, 0.06, 0.0, YELLOW); k.b(vec3(2.0, 0.25, z), vec3(0.16, 0.14, 0.07), 0.01, DECK_D) } k.at(t(-1.85, 0.2, 0.0) * rx(PI * 0.5), |k| k.c(vec3(0.0, -0.03, 0.0), 0.13, 0.13, 0.06, 14, 0.008, RED));
    for i in 0..4 { k.b(vec3(-0.6 + 0.34 * i as f32, 0.2, 0.0), vec3(0.17, 0.094, 0.094), 0.0, if i % 2 == 0 { DARK_INK } else { YELLOW }) } for z in [-0.24f32, 0.24] { wheel(k, vec3(0.75, 0.15, z), 0.15, 0.08) } k.rod(vec3(0.75, 0.15, -0.24), vec3(0.75, 0.15, 0.24), 0.02, 6, TRIM);
    k.at(t(-0.7, 0.0, 1.35) * ry(0.5), |k| chocks(k, Vec3::ZERO)); k.c(vec3(0.75, 0.0, 1.3), 0.12, 0.15, 0.27, 14, 0.01, RED); k.c(vec3(0.75, 0.262, 1.3), 0.13, 0.13, 0.01, 12, 0.0, DARK_INK); if k.lod < 2 { k.pipe(&[vec3(0.6, 0.27, 1.3), vec3(0.62, 0.43, 1.32), vec3(0.88, 0.43, 1.32), vec3(0.9, 0.27, 1.3)], 0.06, 0.008, 5, TRIM); k.b(vec3(0.98, 0.012, 1.62), vec3(0.5, 0.02, 0.36), 0.0, s(Mat::Fabric, 0xD9705A)) }
    k.sb(vec3(0.1, 0.12, 0.0), vec3(4.2, 0.26, 0.6));
}
/// Fuel hose, laid out in bows from the pump to where a machine would stand; the end with the brass nozzle lies on a drip pan.
fn fuel_hose(k: &mut K) {
    let n = [44usize, 22, 11][k.lod as usize]; let at = |u: f32| vec3(-4.4 + 8.4 * u, 0.045, 0.75 * (u * 9.5).sin() * (1.0 - 0.5 * u)); let pts: Vec<Vec3> = (0..=n).map(|i| at(i as f32 / n as f32)).collect(); let sides = if k.lod == 0 { 8 } else { 5 }; k.pipe(&pts, 0.0, 0.045, sides, s(Mat::Rubber, 0x3B3D3C));
    if k.lod < 2 { for i in 1..4 { let u = i as f32 / 4.0; let (a, b) = (at(u - 0.006), at(u + 0.006)); k.rod(a, b, 0.058, 10, GALV) } }
    let e = at(1.0); k.b(vec3(e.x + 0.25, 0.02, e.z), vec3(0.75, 0.03, 0.55), 0.01, GALV); k.rod(e, vec3(e.x + 0.32, 0.11, e.z), 0.034, 10, s(Mat::MetalPainted, 0xC79A3A)); k.rod(vec3(e.x + 0.12, 0.06, e.z), vec3(e.x + 0.02, 0.2, e.z), 0.014, 6, RED);
    // the coil that was too much, and the hydrant it hangs on
    let m = [60usize, 30, 12][k.lod as usize]; let coil: Vec<Vec3> = (0..=m).map(|i| { let u = i as f32 / m as f32; let a = u * TAU * 3.0; let q = 0.52 - 0.1 * u; vec3(-5.0 + a.cos() * q, 0.045 + 0.12 * u, a.sin() * q) }).collect(); k.pipe(&coil, 0.0, 0.045, sides, s(Mat::Rubber, 0x3B3D3C)); k.c(vec3(-5.0, 0.0, 0.0), 0.13, 0.13, 0.62, 14, 0.015, RED); k.c(vec3(-5.0, 0.62, 0.0), 0.16, 0.12, 0.09, 14, 0.015, YELLOW); k.rod(vec3(-5.0, 0.42, -0.24), vec3(-5.0, 0.42, 0.24), 0.05, 10, YELLOW);
    k.sb(vec3(-5.0, 0.35, 0.0), vec3(0.42, 0.72, 0.5));
}
/// Scraps between the big finds, so that the trail does not break off: skin with rivets, a bent rib, half a propeller blade, wire, a glove.
fn lost_bits(k: &mut K) {
    for i in 0..if k.lod == 2 { 3 } else { 7 } { let e = |n: i32| hash2(i, n, 93); let a = i as f32 * 2.4; let d = 0.4 + 0.42 * i as f32; let col = [SKIN, BAND, PLATE_D, SKIN, TRIM, SKIN, BAND][i as usize]; k.at(t(a.cos() * d, 0.05 + 0.08 * e(1), a.sin() * d * 0.7) * ry(e(2) * 6.0) * rz(0.5 * (e(3) - 0.5)) * rx(0.4 * (e(4) - 0.5)), |k| { let (x, z) = (0.3 + 0.5 * e(5), 0.22 + 0.3 * e(6)); k.ex(&[vec2(-x * 0.5, -z * 0.5), vec2(x * 0.5, -z * 0.3), vec2(x * 0.32, z * 0.5), vec2(-x * 0.1, z * 0.28), vec2(-x * 0.42, z * 0.5)], 0.016, 0.0, rx(PI * 0.5), col); if k.lod == 0 { for n in 0..4 { k.b(vec3(-x * 0.3 + x * 0.18 * n as f32, 0.014, -z * 0.26), vec3(0.018, 0.012, 0.018), 0.0, TRIM) } } }) }
    k.at(t(0.9, 0.1, -0.9) * ry(0.7) * rz(0.12), |k| { k.beam(vec3(-0.6, 0.0, 0.0), vec3(0.35, 0.03, 0.0), 0.16, 0.035, 0.012, s(Mat::WoodPlanks, 0x9A6B42)); k.beam(vec3(0.35, 0.03, 0.0), vec3(0.62, 0.05, 0.03), 0.13, 0.03, 0.01, YELLOW) });
    if k.lod < 2 { k.pipe(&[vec3(-1.3, 0.03, 0.4), vec3(-0.8, 0.2, 0.55), vec3(-0.3, 0.04, 0.3), vec3(0.2, 0.03, 0.75), vec3(0.6, 0.16, 0.7)], 0.12, 0.01, 5, DARK_INK); for i in 0..4 { clod(k, vec3(-1.6 + 0.9 * i as f32, 0.0, 0.9 - 0.5 * (i % 3) as f32), i + 70) } let glove = s(Mat::Leather, 0x9A6238); k.rb(vec3(-0.7, 0.05, -0.8), vec3(0.13, 0.06, 0.12), 0.025, 2, glove); for i in 0..4 { k.b(vec3(-0.75 + 0.034 * i as f32, 0.045, -0.9 - 0.012 * (i % 2) as f32), vec3(0.026, 0.035, 0.1), 0.008, glove) } }
}
const GRID: S = s(Mat::MetalPanel, 0x7E867A);

/// Name, function, radius (LOD distances, culling of small parts), longest edge near, stands on the ground, visible to the horizon.
pub const PROPS: &[Prop] = &[
    px("plane_tarp", plane_tarp, 5.6, 2.0, true, false), px("plane_engine", plane_engine, 5.8, 2.0, true, false), px("plane_wing", plane_wing, 5.8, 2.0, true, false), px("plane_crash", plane_crash, 5.6, 2.0, true, false),
    px("blast_wall", blast_wall, 2.7, 1.5, true, false), px("trolley", trolley, 1.9, 1.2, true, false), px("tug", tug, 2.0, 1.2, true, false), px("crew_set", crew_set, 2.4, 1.2, true, false),
    px("lost_wheel", lost_wheel, 1.6, 0.9, true, false), px("furrow", furrow, 4.6, 0.3, true, false), px("lost_chute", lost_chute, 3.4, 2.6, true, false), px("lost_seat", lost_seat, 1.0, 0.6, true, false),
    px("lost_wing", lost_wing, 2.4, 1.6, true, false), px("lost_door", lost_door, 1.4, 0.8, true, false), px("lost_mail", lost_mail, 5.0, 0.5, true, false), px("found_sign", found_sign, 1.1, 0.9, true, false),
    px("apron_joints", apron_joints, 26.0, 2.0, false, false), px("oil_spot", oil_spot, 1.6, 0.3, false, false), px("towbar", towbar, 2.1, 0.3, true, false), px("fuel_hose", fuel_hose, 5.4, 0.3, true, false), px("lost_bits", lost_bits, 3.0, 0.3, true, false),
];
#[cfg(test)]
mod tests {
    use super::*;
    /// Oil lies flat and has to face the sky: seen from below it is not drawn at all, which nobody noticed for the first round of the yard.
    #[test] fn oil_faces_the_sky() { for n in ["oil_spot", "apron_joints"] { let q = PROPS.iter().find(|q| q.name == n).unwrap(); let (l, _) = crate::clutter::build(q); for (m, _) in &l[..2] { for t in m.idx.chunks(3) { let p = [0, 1, 2].map(|i| m.verts[t[i] as usize].p()); let c = (p[1] - p[0]).cross(p[2] - p[0]); let flat = p.iter().all(|p| p.y > 0.0215 && p.y < 0.03); assert!(!flat || c.y > 0.0, "{n}: {p:?}") } } } }
    /// Low enough for an aircraft that passes with its wheels off the ground, and the walls are cover: 1.2 m high over their whole length.
    #[test]
    fn heights_keep_the_promise() {
        for q in PROPS { let (l, shapes) = crate::clutter::build(q); let (lo, hi) = l[0].0.bounds(); assert!(hi.y < if q.name == "lost_chute" { 5.6 } else { 3.2 }, "{} is {:.2} m high", q.name, hi.y); assert!(lo.y > -1.6 && (!shapes.is_empty() || ["apron_joints", "oil_spot", "lost_bits"].contains(&q.name)), "{}", q.name) }
        let mut k = K::new(0, 2.7); blast_wall(&mut k); let (_, hi) = k.m.bounds(); assert!((1.2..1.35).contains(&hi.y), "{}", hi.y);
    }
}
