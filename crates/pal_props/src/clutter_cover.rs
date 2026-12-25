//! Solid things to hide behind in open country: each one stands at least 1.2 m high and 1 m wide and belongs to a field, a yard, a wood or an airfield.
//! Origin at ground centre, y = 0; every piece reaches a little below the ground, so it can stand on a gentle slope.
//!
//! | name          | footprint x, z | height | where |
//! |---------------|----------------|--------|-------|
//! | `bale_stack`  | 2.9 x 1.3      | 1.8    | stubble, farmyards |
//! | `bale_rounds` | 2.8 x 1.4      | 2.6    | mown meadows, field edges |
//! | `farm_trailer`| 2.4 x 4.7      | 1.8    | yards, beside tracks; nose toward -Z, side boards take the tint |
//! | `stone_heap`  | 3.4 x 2.7      | 1.35   | corners of stony fields, beside field walls |
//! | `root_clamp`  | 4.3 x 2.1      | 1.35   | beside root crops and farm tracks; its open end toward -X |
//! | `log_stack`   | 3.5 x 2.5      | 1.35   | wood edges, sawmill yards |
//! | `sandbags`    | 3.0 x 0.9      | 1.27   | airfield, dikes, harbour |
//!
//! A test checks what "cover" means: at knee height and at 1.18 m a metre of width is closed, seen from at least six of eight sides.
//! Steps between tiers are either under 0.5 m (walked up) or under 1.3 m (jumped), so nobody gets stuck on top or behind.
use super::street::*;
use super::util::*;
use super::yard::{bale, hay_round, orient, straw};
use super::{px, Prop};
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

pub static PROPS: &[Prop] = &[
    px("bale_stack", bale_stack, 1.7, 0.9, true, false), px("bale_rounds", bale_rounds, 1.9, 1.2, true, false), px("farm_trailer", farm_trailer, 2.5, 1.4, true, false),
    px("stone_heap", stone_heap, 1.8, 0.9, true, false), px("root_clamp", root_clamp, 2.2, 0.9, true, false), px("log_stack", log_stack, 2.0, 1.2, true, false),
    px("sandbags", sandbags, 1.6, 0.9, true, false),
];

const HAY: S = s(Mat::Hay, 0xF4E2B4);
const EARTH: S = s(Mat::Dirt, 0x9E8A70);
const IRON: S = s(Mat::MetalPainted, 0x4A5160);
const SACK: S = s(Mat::Fabric, 0xD2BE94);
/// Side boards of the trailer: the object's tint.
const BOARD: S = s(Mat::WoodPainted, 0xF4F1EA).tint();

// ---------------------------------------------------------------- bales
/// Eleven small bales, every course laid across the one below; one bale has slid off and leans on the right end.
fn bale_stack(k: &mut K) {
    let mut id = 0; let mut lay = |k: &mut K, x: f32, y: f32, z: f32, turn: f32| { id += 1; let c = vec3(x + j2(id, 1) * 0.025, y, z + j2(id, 2) * 0.025); k.at(t(c.x, c.y, c.z) * ry(turn + j2(id, 3) * 0.03), |k| bale(k, false, id)) };
    for x in [-0.61, 0.61] { for z in [-0.315, 0.315] { lay(k, x, -0.02, z, 0.0) } }
    for i in 0..4 { lay(k, (i as f32 - 1.5) * 0.625, 0.575, 0.0, PI * 0.5) }
    for z in [-0.315, 0.315] { lay(k, -0.58, 1.17, z, 0.04 * z.signum()) }
    let slid = t(1.50, 0.02, 0.10) * ry(0.12) * rz(1.22) * t(0.56, -0.3, 0.0);
    k.at(slid, |k| { bale(k, false, 40); k.sb(vec3(0.0, 0.3, 0.0), vec3(1.16, 0.56, 0.58)) });
    // hay fork stuck into the top course
    k.at(t(0.36, 1.16, -0.2) * rz(-0.16) * rx(-0.12), |k| { k.rod(vec3(0.0, 0.14, 0.0), vec3(0.0, 1.05, 0.0), 0.017, 7, TIMBER); if k.lod < 2 { k.rod(vec3(-0.09, 0.15, 0.0), vec3(0.09, 0.15, 0.0), 0.011, 6, IRON); for x in [-0.09, 0.0, 0.09] { k.rod(vec3(x, -0.05, 0.0), vec3(x, 0.15, 0.0), 0.008, 5, IRON) } } });
    straw(k, 90, 900, |a, b, id| if id % 3 == 0 { (vec3((a - 0.5) * 3.2, 0.0, if id % 2 == 0 { 0.68 } else { -0.68 } + (b - 0.5) * 0.3), Vec3::Y) } else { (vec3((a - 0.5) * 2.4, b * 1.15, if id % 2 == 0 { 0.62 } else { -0.62 }), Vec3::Z * if id % 2 == 0 { 1.0 } else { -1.0 }) });
    k.sb(vec3(0.0, 0.58, 0.0), vec3(2.46, 1.20, 1.24)); k.sb(vec3(-0.58, 1.47, 0.0), vec3(1.18, 0.60, 1.22));
}
/// Two round bales side by side and a third on top, all rolled along Z.
fn bale_rounds(k: &mut K) {
    for (x, y, z, turn) in [(-0.70, -0.02, 0.03, 0.02f32), (0.70, -0.02, -0.04, -0.03), (0.02, 1.19, 0.02, 0.05)] { k.at(t(x, y, z) * ry(PI * 0.5 + turn), hay_round) }
    // the wedge of air between the lower two is too narrow for anybody
    k.sb(vec3(0.0, 0.62, 0.0), vec3(0.5, 1.2, 1.24));
}

// ---------------------------------------------------------------- trailer
/// Rubber tyre and painted rim, axle along X; `out` = side the hub looks to.
fn trailer_wheel(k: &mut K, c: Vec3, r: f32, w: f32, out: f32) {
    k.at(t(c.x, c.y, c.z) * rz(-PI * 0.5 * out), |k| {
        k.lathe(Vec3::ZERO, &[(r * 0.55, -0.44 * w), (r * 0.93, -0.5 * w), (r, -0.34 * w), (r, 0.34 * w), (r * 0.93, 0.5 * w), (r * 0.62, 0.46 * w)], 20, BLACK);
        k.lathe(Vec3::ZERO, &[(r * 0.63, 0.46 * w), (r * 0.56, 0.42 * w), (r * 0.52, 0.18 * w), (r * 0.25, 0.14 * w), (r * 0.2, 0.40 * w), (0.0, 0.44 * w)], 16, CREAM);
        if k.hi() { for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.bolt(vec3(a.cos() * r * 0.38, 0.17 * w, a.sin() * r * 0.38), Vec3::Y, 0.018, STEEL) } }
    });
}
/// Low box trailer, half unloaded: boards down to 0.38 m above the ground, two axles, bales and feed sacks inside.
fn trailer_body(k: &mut K) {
    let (hw, z0, z1) = (0.94f32, -1.70f32, 1.88f32); let (mid, len) = ((z0 + z1) * 0.5, z1 - z0); let far = k.lod == 2;
    for sg in [1.0, -1.0f32] {
        if far { k.b(vec3(hw * sg, 0.83, mid), vec3(0.05, 0.90, len), 0.0, BOARD) } else { for i in 0..4 { let p = if i == 2 && sg > 0.0 { TIMBER } else { BOARD.k(0.95 + 0.03 * ((i * 3) % 4) as f32) }; k.b(vec3(hw * sg, 0.485 + 0.225 * i as f32, mid), vec3(0.036, 0.215, len), 0.006, p) } }
        for z in [z0 + 0.10, -0.52, 1.36, z1 - 0.08] { k.b(vec3((hw + 0.045) * sg, 0.82, z), vec3(0.055, 1.02, 0.085), 0.008, TIMBER_D); for y in [0.49, 0.93, 1.16] { k.bolt(vec3((hw + 0.074) * sg, y, z), Vec3::X * sg, 0.014, STEEL) } }
        k.b(vec3(hw * sg, 1.295, mid), vec3(0.085, 0.03, len + 0.05), 0.006, TIMBER_G); k.b(vec3(0.52 * sg, 0.335, mid), vec3(0.09, 0.11, len), 0.008, IRON);
    }
    for (z, f) in [(z0, -1.0f32), (z1, 1.0)] { for i in 0..if far { 1 } else { 4 } { let (y, h) = if far { (0.83, 0.90) } else { (0.485 + 0.225 * i as f32, 0.215) }; k.b(vec3(0.0, y, z), vec3(hw * 2.0 - 0.04, h, 0.036), 0.006, BOARD.k(0.93 + 0.03 * (i % 2) as f32)) } if !far { for x in [-0.55, 0.55] { k.b(vec3(x, 0.84, z + 0.030 * f), vec3(0.07, 0.94, 0.028), 0.005, IRON) } } }
    k.b(vec3(0.0, 0.405, mid), vec3(hw * 2.0 - 0.03, 0.05, len - 0.03), 0.0, TIMBER_G);
}
fn farm_trailer(k: &mut K) {
    trailer_body(k); let far = k.lod == 2;
    for sg in [1.0, -1.0f32] { for z in [0.04, 0.84] { trailer_wheel(k, vec3(1.10 * sg, 0.365, z), 0.37, 0.21, sg) } k.b(vec3(1.10 * sg, 0.80, 0.44), vec3(0.25, 0.035, 1.62), 0.008, STEEL); if !far { for (z, a) in [(-0.44, -0.9f32), (1.32, 0.9)] { k.at(t(1.10 * sg, 0.72, z) * rx(a), |k| k.b(Vec3::ZERO, vec3(0.25, 0.03, 0.22), 0.006, STEEL)) } } }
    // drawbar, coupling, prop leg
    for sg in [1.0, -1.0f32] { k.beam(vec3(0.52 * sg, 0.335, -1.66), vec3(0.05 * sg, 0.375, -2.66), 0.075, 0.09, 0.008, IRON) } k.b(vec3(0.0, 0.385, -2.72), vec3(0.13, 0.10, 0.22), 0.012, IRON); k.ring(vec3(0.0, 0.385, -2.87), 0.065, 0.019, 12, STEEL);
    k.rod(vec3(0.0, 0.02, -2.32), vec3(0.0, 0.74, -2.32), 0.028, 8, GALV); k.c(vec3(0.0, -0.01, -2.32), 0.10, 0.09, 0.03, 10, 0.005, IRON); if !far { k.rod(vec3(0.0, 0.73, -2.32), vec3(0.16, 0.75, -2.32), 0.013, 6, STEEL); k.beam(vec3(-0.40, 0.35, -1.92), vec3(0.40, 0.35, -1.92), 0.06, 0.05, 0.006, IRON) }
    // tail: number board, reflectors, lamp
    if !far { k.at(t(0.0, 0.63, 1.915) * ry(PI), |k| { k.board(Vec3::ZERO, 0.46, 0.20, 0.014, CREAM, Some(INK)); k.text(vec3(0.0, 0.0, -0.010), "T 27", 0.11, 0.005, INK) }); for sg in [1.0, -1.0] { k.b(vec3(0.76 * sg, 0.62, 1.912), vec3(0.11, 0.11, 0.014), 0.004, TAIL) } }
    // what is left of the load
    k.b(vec3(0.0, 0.76, 0.10), vec3(1.82, 0.70, 3.46), 0.0, HAY.k(0.8));
    for (i, (x, z)) in [(-0.57, -1.02), (0.0, -1.04), (0.57, -1.00), (-0.565, 0.22), (0.01, 0.20f32)].into_iter().enumerate() { k.at(t(x, 1.10, z) * ry(PI * 0.5 + 0.03 * j2(i as i32, 81)), |k| bale(k, false, 60 + i as i32)) }
    for (x, z, a, tone) in [(0.52, 1.10, 0.3, 1.0), (-0.34, 1.28, 1.7, 0.92f32)] { k.rbr(vec3(x, 1.20, z), vec3(0.50, 0.23, 0.74), 0.095, 3, Quat::from_rotation_y(a), SACK.k(tone)) }
    straw(k, 50, 1300, |a, b, _| (vec3((a - 0.5) * 1.7, 1.11, lerp(0.8, 1.8, b)), Vec3::Y));
    k.sb(vec3(0.0, 0.835, 0.09), vec3(1.98, 0.93, 3.66)); k.sb(vec3(0.0, 1.50, -1.02), vec3(1.84, 0.42, 1.20)); k.sb(vec3(-0.30, 1.50, 0.21), vec3(1.22, 0.42, 1.18));
    for sg in [1.0, -1.0] { for z in [0.04, 0.84] { k.sb(vec3(1.10 * sg, 0.37, z), vec3(0.20, 0.70, 0.50)) } } k.sb(vec3(0.0, 0.37, -2.24), vec3(0.50, 0.12, 1.0)); k.sb(vec3(0.0, 0.40, -2.32), vec3(0.09, 0.72, 0.09));
}

// ---------------------------------------------------------------- stone heap
/// What the plough turned up, carried to the corner of the field: rings of rough stones on a core, big ones at the foot.
fn stone_heap(k: &mut K) {
    const DEPTH: f32 = 0.78; k.jit = 0.1; let far = k.lod == 2;
    k.at(Mat4::from_scale(vec3(1.0, 1.0, DEPTH)), |k| k.lathe(Vec3::ZERO, &[(1.62, -0.25), (1.50, 0.22), (1.26, 0.68), (0.92, 1.02), (0.0, 1.12)], 14, s(Mat::Concrete, if far { 0xA99D87 } else { 0x665D4F })));
    let mut id = 0;
    for (y, r, n, size) in [(0.10f32, 1.50f32, 15, 0.56f32), (0.40, 1.36, 14, 0.50), (0.68, 1.14, 13, 0.46), (0.94, 0.86, 10, 0.44), (1.10, 0.50, 7, 0.42), (1.14, 0.08, 2, 0.46)] { for i in 0..n {
        id += 1; if far && i % 2 == 1 { continue } let a = (i as f32 + 0.35 * j2(id, 1)) / n as f32 * TAU + y * 2.0; let r = r + 0.09 * j2(id, 2); let size = size * (0.85 + 0.35 * h2(id, 3));
        let c = vec3(a.cos() * r, y + 0.05 * j2(id, 4), a.sin() * r * DEPTH); let q = Quat::from_rotation_y(-a + 0.5 * j2(id, 5)) * Quat::from_euler(EulerRot::XYZ, 0.3 * j2(id, 6), 0.0, -0.35 + 0.3 * j2(id, 7));
        let m = rough(vec3(size * (0.75 + 0.2 * h2(id, 8)), size * (0.62 + 0.22 * h2(id, 9)), size * (0.95 + 0.3 * h2(id, 10))), k.bev(size * 0.13), size * 0.09, id + 300);
        k.put(m.rot(q).at(c), field_stone(id).k(0.88 + 0.18 * h2(id, 12)))
    } }
    // strays that rolled away, and the survey stake that marks the corner
    for (x, z, size) in [(1.72, 0.55, 0.26), (-1.62, -0.72, 0.32), (0.75, -1.38, 0.24f32)] { id += 1; let m = rough(vec3(size, size * 0.7, size * 1.15), k.bev(0.035), 0.03, id + 300); k.put(m.rot(Quat::from_rotation_y(x * 3.0)).at(vec3(x, size * 0.22, z)), field_stone(id)) }
    let (a, b) = (vec3(-1.02, 0.75, 0.42), vec3(-1.10, 1.92, 0.47)); k.rod(a, a.lerp(b, 0.55), 0.024, 7, TIMBER_G); k.bands(a.lerp(b, 0.55), b, 0.026, 8);
    // two crossed boxes for each level follow the oval; single ones would leave corners in the air
    for (y, h, w, d) in [(0.09f32, 0.78f32, 2.94f32, 2.26f32), (0.50, 0.84, 2.46, 1.84), (0.70, 1.14, 1.62, 1.24)] { k.sb(vec3(0.0, y, 0.0), vec3(w, h, d * 0.62)); k.sb(vec3(0.0, y, 0.0), vec3(w * 0.68, h, d)) }
}

// ---------------------------------------------------------------- root clamp
/// Outline of the clamp across its length: angle `a` from 0 (foot at -Z) over the ridge to PI (foot at +Z).
fn clamp_ring(a: f32, half: f32, high: f32) -> Vec2 { vec2(-a.cos().signum() * a.cos().abs().powf(0.85) * half, a.sin().max(0.0).powf(0.8) * high) }
/// Winter store for roots: a long heap under straw, banked with earth, tied down; the -X end is open behind two boards.
fn root_clamp(k: &mut K) {
    let far = k.lod == 2; let (na, nx) = match k.lod { 0 => (16, 16), 1 => (10, 7), _ => (7, 4) }; let (x0, x1) = (-1.70f32, 2.10f32);
    // the closed end is rounded off, the ridge sags a little
    let size = |x: f32| { let e = ((x - 1.25) / 0.85).clamp(0.0, 1.0); let f = (1.0 - e * e).max(0.0).sqrt().max(0.02); (0.94 * f, (1.33 + 0.03 * (x * 2.3).sin()) * lerp(1.0, f, 0.92)) };
    let xs: Vec<f32> = { let round = (nx / 3).max(2); let mut v = lin(x0, 1.25, nx - round); v.extend((1..=round).map(|i| 1.25 + (x1 - 1.25) * (i as f32 / round as f32 * PI * 0.5).sin())); v };
    let skin = |a: f32, x: f32, out: f32| { let (h, y) = size(x); let q = clamp_ring(a, h + out, y + out); let n = if far { 0.0 } else { 0.05 * fbm3(vec3(x * 1.8, a * 2.0, 3.0), 2, 17) }; vec3(x, q.y * (1.0 + n) - 0.03 - 0.10 * smoothstep(1.75, x1, x), q.x * (1.0 + n)) };
    k.put(orient(grid(&lin(0.0, PI, na), &xs, 60.0, |a, x| skin(a, x, 0.0)), vec3(0.2, 0.0, 0.0)), HAY.k(0.95));
    // earth thrown against the foot on both sides: `top` = angle where it ends, `bank` = how far it stands off the straw
    let top = |x: f32, side: f32| 0.72 + 0.16 * (x * 3.1 + side * 2.0).sin(); let bank = |a: f32, x: f32, side: f32| { let u = a / top(x, side); lerp(0.13, -0.05, u * u) * smoothstep(x0 - 0.05, x0 + 0.45, x) * lerp(0.25, 1.0, smoothstep(x1, x1 - 0.40, x)) - 0.02 * smoothstep(x0 + 0.3, x0, x) };
    for side in [0.0, 1.0f32] { let m = grid(&lin(0.0, 1.0, if k.hi() { 5 } else { 2 }), &xs, 60.0, |u, x| { let a = u * top(x, side); skin(if side > 0.0 { PI - a } else { a }, x, bank(a, x, side)) + vec3(0.03 * smoothstep(1.25, x1, x), 0.0, 0.0) }); k.put(orient(m, vec3(0.2, 0.0, 0.0)), EARTH) }
    // open end: dark inside, roots, two boards and their posts
    let end: Vec<Vec2> = lin(0.0, PI, na).into_iter().map(|a| { let p = skin(a, x0, -0.01); vec2(p.z, p.y) }).collect(); k.ex(&end, 0.03, 0.0, t(x0 + 0.02, 0.0, 0.0) * ry(-PI * 0.5), EARTH.k(0.5));
    let roots = [0xE8744A, 0xE88A34, 0xD9A05A]; let n = match k.lod { 0 => 34, 1 => 22, _ => 0 };
    for i in 0..n { let (u, v) = (((i * 7) % n) as f32 / n as f32 * 2.0 - 1.0, i as f32 / n as f32); let y = 0.10 + 0.95 * v; let r = 0.105 + 0.03 * h2(i, 61); let c = vec3(x0 - 0.30 * (1.0 - v) + 0.02 * j2(i, 62), y, u * 0.80 * (1.0 - 0.55 * v * v)); let p = s(Mat::Flat, roots[(h2(i, 63) * 2.99) as usize]).k(0.9 + 0.15 * h2(i, 64)); k.at(t(c.x, c.y, c.z) * Mat4::from_scale(vec3(1.0, 0.86, 1.0)), |k| k.ball(Vec3::ZERO, r, 9, p)); if k.hi() { k.rod(c, c + vec3(-r * 1.25, 0.04 * j2(i, 65), 0.05 * j2(i, 66)), 0.018, 5, s(Mat::Flat, 0x7C9A4C)) } }
    for (y, tone) in [(0.16, 0.95), (0.42, 1.05f32)] { k.at(t(x0 - 0.42, y, 0.0) * rx(0.02 * tone), |k| k.b(Vec3::ZERO, vec3(0.045, 0.24, 1.86), 0.007, TIMBER_G.k(tone))) } for z in [-0.74, 0.78] { k.beam(vec3(x0 - 0.48, -0.15, z), vec3(x0 - 0.46, 0.68, z), 0.075, 0.075, 0.01, TIMBER_D) }
    // ropes over the ridge, each with a stone at both feet
    if !far { for (i, x) in [-1.02f32, 0.12, 1.16].into_iter().enumerate() { let p: Vec<Vec3> = lin(0.10, PI - 0.10, if k.hi() { 20 } else { 8 }).into_iter().map(|a| { let side = if a > PI * 0.5 { 1.0 } else { 0.0 }; skin(a, x, bank(a.min(PI - a), x, side).max(0.0) + 0.012) }).collect(); k.tube(&p, &[0.016], 5, ROPE); for (e, q) in [p[0], p[p.len() - 1]].into_iter().enumerate() { let id = (i * 2 + e) as i32 + 900; k.put(rough(vec3(0.26, 0.17, 0.20), k.bev(0.03), 0.02, id).at(vec3(q.x, 0.07, q.z * 1.04)), s(Mat::Rock, 0xE4DCE6)) } } }
    straw(k, 110, 1700, |a, b, _| { let (g, x) = (lerp(0.75, PI - 0.75, a), lerp(-1.6, 1.5, b)); (skin(g, x, 0.0), vec3(0.0, g.sin(), -g.cos())) });
    k.sb(vec3(0.0, 0.11, 0.0), vec3(3.80, 0.74, 1.90)); k.sb(vec3(-0.08, 0.49, 0.0), vec3(3.26, 0.86, 1.62)); k.sb(vec3(-0.14, 0.72, 0.0), vec3(3.06, 1.16, 1.06)); k.sb(vec3(x0 - 0.24, 0.24, 0.0), vec3(0.46, 0.62, 1.84));
}

// ---------------------------------------------------------------- log stack
/// Trunks waiting for the saw, three courses between stakes, butt ends marked in coral. Lies along X.
fn log_stack(k: &mut K) {
    let mut id = 0; for (y, n) in [(0.225f32, 5), (0.635, 4), (1.045, 3)] { for i in 0..n {
        id += 1; let r = 0.225 + 0.022 * j2(id, 71); let len = 3.35 + 0.22 * j2(id, 72); let c = vec3(0.09 * j2(id, 73), y + (r - 0.225), (i as f32 - (n - 1) as f32 * 0.5) * 0.475);
        k.at(t(c.x, c.y, c.z) * ry(0.012 * j2(id, 74)) * rz(PI * 0.5) * ry(h2(id, 75) * TAU), |k| {
            let h = len * 0.5; k.lathe(Vec3::ZERO, &[(r * 1.06, -h), (r * 1.01, -h * 0.72), (r * 0.98, 0.0), (r * 1.0, h * 0.4), (r * 0.93, h)], 12, s(Mat::Bark, 0x86694C).k(0.88 + 0.25 * h2(id, 76)));
            let sg = k.segs(12); let m = cyl(r * 1.02, r * 0.90, len + 0.016, sg, 0.0, 3); k.put(m.at(vec3(0.0, -h - 0.008, 0.0)), TIMBER.k(1.05 + 0.12 * h2(id, 77)));
            if k.hi() { for e in [-1.0f32, 1.0] { for q in [0.28, 0.5, 0.72] { let m = grid(&lin(0.0, TAU, 12), &[r * q, r * q + 0.011], 60.0, |a, q| vec3(a.cos() * q, e * (h + 0.0105), a.sin() * q)); k.put(orient(m, Vec3::ZERO), TIMBER.k(0.78)) } } }
            if id % 3 != 1 && k.lod < 2 { for e in [-1.0f32, 1.0] { k.c(vec3(0.02, e * (h + 0.006) - 0.008, 0.03), 0.055, 0.055, 0.016, 10, 0.0, CORAL) } }
            // stubs where branches came off
            if k.hi() && id % 2 == 0 { k.rod(vec3(r * 0.8, h * 0.3 * j2(id, 78), 0.0), vec3(r * 1.22, h * 0.3 * j2(id, 78) + 0.05, 0.0), 0.045, 7, s(Mat::Bark, 0x86694C)) }
        })
    } }
    // bark and dirt between the trunks: no daylight where a bullet would stop
    for (y0, y1, w) in [(0.08f32, 0.42f32, 1.90f32), (0.42, 0.85, 1.42), (0.85, 1.06, 0.95)] { k.b(vec3(0.0, (y0 + y1) * 0.5, 0.0), vec3(3.02, y1 - y0, w), 0.0, s(Mat::Bark, 0x3A2E26)) }
    for x in [-1.12f32, 1.12] { k.b(vec3(x, -0.03, 0.0), vec3(0.16, 0.12, 2.62), 0.012, TIMBER_D); for z in [-1.0, 1.0f32] { k.beam(vec3(x, -0.12, 1.27 * z), vec3(x, 1.02, 1.36 * z), 0.09, 0.09, 0.012, TIMBER_G) } }
    k.sb(vec3(0.0, 0.14, 0.0), vec3(3.36, 0.62, 2.36)); k.sb(vec3(0.0, 0.52, 0.0), vec3(3.34, 0.68, 1.90)); k.sb(vec3(0.0, 0.86, 0.0), vec3(3.32, 0.82, 1.42));
    for x in [-1.12, 1.12] { for z in [-1.31, 1.31] { k.sb(vec3(x, 0.45, z), vec3(0.09, 1.1, 0.12)) } }
}

// ---------------------------------------------------------------- sandbags
/// Breastwork of filled bags, seven courses with broken joints, two bags deep at the foot. Runs along X; the front (-Z) has the wider foot.
fn sandbags(k: &mut K) {
    k.jit = 0.08; let mut id = 0; let mut bag = |k: &mut K, c: Vec3, len: f32, wide: f32, turn: f32| {
        id += 1; let q = Quat::from_rotation_y(turn + 0.06 * j2(id, 91)) * Quat::from_rotation_z(0.03 * j2(id, 92)); let c = c + vec3(0.0, 0.0, 0.018 * j2(id, 93));
        let m = rough(vec3(len + 0.02, 0.205, wide), if k.hi() { 0.062 } else { k.bev(0.05) }, 0.014, id + 500); let tone = SACK.k(0.86 + 0.24 * h2(id, 94)); k.put(m.rot(q).at(c), tone);
        // the tied neck shows on some bags
        if k.hi() && id % 4 == 0 { let e = q * vec3(len * 0.5, 0.0, 0.0); k.cone(c + e * 0.96, c + e * 1.13 + Vec3::Y * 0.015, 0.045, 0.026, 7, tone); k.ball(c + e * 1.02, 0.036, 6, ROPE) }
    };
    for j in 0..7 { let y = 0.085 + 0.18 * j as f32; let odd = j % 2 == 1; let n = if odd { 5 } else { 6 }; for i in 0..n { bag(k, vec3((i as f32 - (n - 1) as f32 * 0.5) * 0.5, y, 0.12), 0.5, 0.44, 0.0) }
        if odd { for x in [-1.375, 1.375] { bag(k, vec3(x, y, 0.12), 0.44, 0.25, PI * 0.5) } }
        if j < 3 { let n = 6 - j; for i in 0..n { bag(k, vec3((i as f32 - (n - 1) as f32 * 0.5) * 0.5, y - 0.005, -0.27 + 0.03 * j as f32), 0.5, 0.36, 0.0) } } }
    k.sb(vec3(0.0, 0.52, 0.12), vec3(2.98, 1.50, 0.46)); k.sb(vec3(0.0, 0.10, -0.26), vec3(2.80, 0.72, 0.40));
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::mesh::TriBvh;
    use pal_core::phys::ray_shape;
    /// Is a metre of width closed at knee height and at 1.18 m, seen along `dir` through the middle?
    fn closed(shapes: &[Shape], dir: Vec3) -> bool {
        let side = vec3(-dir.z, 0.0, dir.x);
        [0.45, 1.18].iter().all(|y| (0..=8).all(|i| { let o = side * (i as f32 / 8.0 - 0.5) + Vec3::Y * *y - dir * 8.0; shapes.iter().any(|q| ray_shape(q, o, dir, 16.0).is_some()) }))
    }
    #[test] fn every_piece_is_cover() { for q in PROPS {
        let (l, shapes) = super::super::build(q); let sides = (0..8).filter(|i| { let a = *i as f32 * TAU / 8.0; closed(&shapes, vec3(a.cos(), 0.0, a.sin())) }).count();
        assert!(sides >= 6, "{} covers only {sides} of 8 sides", q.name); let top = l[0].0.bounds().1.y; assert!(top >= 1.2, "{} is {top} m high", q.name);
        let tris = l[0].0.tris(); println!("{:13} {sides} sides, {tris} / {:?} triangles, {} colliders", q.name, l[1..].iter().map(|m| m.0.tris()).collect::<Vec<_>>(), shapes.len()); assert!(tris <= 10_000, "{} has {tris} triangles", q.name)
    } }
    /// The field wall belongs to the same promise: 1.25 m, collider and stones together.
    #[test] fn field_wall_is_cover() {
        let q = super::super::all().into_iter().find(|q| q.name == "wall_stone").expect("wall_stone"); let (l, shapes) = super::super::build(q); assert!(closed(&shapes, Vec3::Z));
        for (m, _) in &l { let y = m.bounds().1.y; assert!((1.2..1.31).contains(&y), "stones end at {y}") }
        let top = shapes.iter().map(|q| match q { Shape::Box { c, h, .. } => c.y + h.y, _ => 0.0 }).fold(0.0, f32::max); assert!((top - 1.25).abs() < 0.01, "collider ends at {top}")
    }
    /// Colliders stay inside the picture: nobody is stopped by air. Rays from outside that meet a collider must meet the mesh soon after.
    #[test] fn colliders_fit_the_mesh() { for q in PROPS {
        let (l, shapes) = super::super::build(q); let bvh = TriBvh::new(&l[0].0); let (mut hit, mut air) = (0, 0); let mut g = Rng::new(11);
        for _ in 0..3000 { let a = g.range(0.0, TAU); let d = vec3(a.cos(), 0.0, a.sin()); let o = vec3(0.0, g.range(0.1, 1.2), 0.0) + vec3(-d.z, 0.0, d.x) * g.range(-1.2, 1.2) - d * 8.0;
            let Some(s) = shapes.iter().filter_map(|s| ray_shape(s, o, d, 16.0)).map(|h| h.0).min_by(f32::total_cmp) else { continue }; hit += 1; if bvh.hit_tri(o, d, 16.0).is_none_or(|h| h.0 - s > 0.30) { air += 1 } }
        println!("{:13} {air} of {hit} collider hits lie more than 0.3 m before the mesh", q.name); assert!(air * 25 <= hit, "{}: {air} of {hit} collider hits stand in the air", q.name)
    } }
}
