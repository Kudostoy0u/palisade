//! Props that only region `city` uses (Carillon grown into a city). Registered as `city/<name>`. This file belongs to the region's designer.
//! The town in one rule: the ground climbs, the roofs do not. Everything from 16 m below the roof line up is one closed front per 5 m of street
//! (`front_*`, y = 0 is 16 m under the roofs), so the same band runs over every block; what is below it changes with the ground.
//! Fronts: X along the wall, outside = -Z, y = 0 lower edge, wall centred on z = 0 (like kit walls). Street and pavement: y = 0 is the walking surface.
use crate::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

/// Brick that takes the instance tint: one mesh, a street of different houses.
const BR: S = s(Mat::BrickPainted, 0xF4F1EA).tint();
const ST: S = s(Mat::Concrete, 0xE1D2B4);
const ST_D: S = s(Mat::Concrete, 0xC6B596);
const ASH: S = s(Mat::StoneBlock, 0xF4E6CC);
const VERD: S = s(Mat::MetalPainted, 0x7FB39C);
const VERD_D: S = s(Mat::MetalPainted, 0x5C9382);
const IRON: S = s(Mat::MetalPainted, 0x2C3A52);
const SASH: S = s(Mat::WoodPainted, 0xF1E8D4);
const BRONZE: S = s(Mat::MetalBare, 0xA8712F);
const BRONZE_D: S = s(Mat::MetalBare, 0x6B4A22);
const PAPER: S = s(Mat::Fabric, 0xF5EEDC);
const SETT: S = s(Mat::StoneBlock, 0xA9A39C);
const FLAG: S = s(Mat::Concrete, 0xCDBFA6);

pub const PROPS: &[Prop] = &[
    px("stakes", |k| block(k, vec3(0., -0.8, 0.), vec3(5.5, 1.6, 5.5), ASH), 4., 3., true, true),
    px("shaft", |k| stake_wall(k, 5., 4., false, false), 4., 3., false, true),
    px("stake_window", |k| stake_wall(k, 5., 4., false, true), 4., 3., false, true),
    px("stake_end", |k| stake_wall(k, 4.2, 4., false, false), 4., 3., false, true),
    px("stake_door", |k| stake_wall(k, 4.2, 4., true, false), 4., 3., false, true),
    px("stake_passage", |k| stake_wall(k, 5., 3.2, false, false), 4., 3., false, true),
    px("stake_floor", |k| block(k, vec3(0., -0.12, 0.), vec3(4.2, 0.24, 4.2), ST_D), 3., 3., false, true),
    px("stake_cap", stake_cap, 6., 3., false, true),
    px("stake_flight", stake_flight, 3., 2., false, true),
    px("stake_landing", stake_landing, 4., 3., false, true),
    px("stake_deck", |k| stake_deck(k, 5.), 4., 3., false, true),
    px("stake_span", |k| stake_deck(k, 2.5), 4., 3., false, true),
    px("stake_beam", |k| stake_beam(k, 7.7), 4., 3., false, true),
    px("stake_long_beam", |k| stake_beam(k, 10.2), 6., 3., false, true),
    px("bell", bell_hung, 2.4, 1.2, false, true), px("tank", tank, 5.0, 3.0, true, true), px("gangway", gangway, 6.0, 3.0, false, true), px("strongroom", strongroom, 5.0, 2.6, true, false), px("strongroom_door", strongroom_door, 2.6, 1.4, false, false), px("lever", lever, 1.0, 1.0, true, false), px("tram", tram, 6.0, 2.4, true, false),
    px("street", street, 6.0, 5.0, false, true), px("street_up", street_up, 6.0, 5.0, false, true), px("street_foot0", street_foot0, 6.0, 5.0, false, true), px("street_foot1", street_foot1, 6.0, 5.0, false, true), px("street_crest0", street_crest0, 6.0, 5.0, false, true), px("street_crest1", street_crest1, 6.0, 5.0, false, true), px("pavement", pavement, 4.0, 5.0, false, true), px("pavement_up", pavement_up, 4.0, 5.0, false, true),
    px("front_a", front_a, 7.0, 2.6, false, true), px("front_b", front_b, 7.0, 2.6, false, true), px("front_c", front_c, 7.0, 2.6, false, true), px("back", back, 7.0, 3.2, false, true), px("quoin", quoin, 5.0, 3.0, false, true),
    px("hall_window", hall_window, 6.0, 2.4, true, true), px("arcade", arcade, 4.0, 1.6, true, true), px("pavilion", pavilion, 6.5, 2.4, false, true),
    px("terrace", terrace, 6.0, 2.4, true, true), px("steps", steps, 6.0, 3.0, true, true), px("clock", clock, 2.4, 2.0, false, true), px("hoarding", hoarding, 3.6, 2.6, true, true), px("work_lamp", work_lamp, 0.9, 0.0, true, false), px("tram_pole_n", tram_pole_n, 6.0, 3.0, true, false), px("tram_pole_s", tram_pole_s, 6.0, 3.0, true, false), px("tram_wire", tram_wire, 6.0, 3.0, false, false), px("tree_box", tree_box, 2.6, 1.4, true, false), px("tree_grown", tree_grown, 2.9, 1.4, true, false), px("tree_grate", tree_grate, 2.6, 1.4, true, false), px("kiosk", kiosk, 2.4, 1.2, true, false),
    px("flags", flags, 4.0, 5.0, false, true), px("press", press, 6.0, 5.0, true, false), px("vault", vault, 10.0, 3.0, false, true), px("bank_fill", bank_fill, 2.6, 2.0, false, false), px("bridge_wing", bridge_wing, 6.0, 2.4, true, true), px("bridge_wing_up", bridge_wing_up, 6.0, 2.4, true, true), px("bank_stair", bank_stair, 10.0, 6.0, true, true), px("bank_bed", bank_bed, 3.0, 2.4, true, true), px("bank_beans", bank_beans, 3.0, 2.4, true, true), px("bridge_wing_down", bridge_wing_down, 6.0, 2.4, true, true), px("bridge_guide", bridge_guide, 30.5, 30.0, false, true), px("bridge_guide_long", bridge_guide_long, 40.5, 40.0, false, true), px("guard_stone", guard_stone, 0.6, 0.6, true, false), px("night_crate", night_crate, 0.8, 0.8, true, false), px("sun_umbrella", sun_umbrella, 1.6, 1.4, true, false), px("tower_step", tower_step, 16.0, 5.0, false, true), px("tower_dome", tower_dome, 11.0, 4.0, false, true), px("parapet", parapet, 3.0, 1.4, false, true), px("span", span, 7.0, 3.0, false, true), px("fire_stair", fire_stair, 3.2, 2.5, false, true),
];

fn h2(a: i32, b: i32) -> f32 { hash2(a, b, 47) }
/// Flat-faced block between two four-sided outlines (each given in the same turning order).
fn hexa(lo: [Vec3; 4], hi: [Vec3; 4]) -> MeshData {
    let c = (lo.iter().sum::<Vec3>() + hi.iter().sum::<Vec3>()) / 8.0; let mut m = MeshData::new(); let mut q = |f: [Vec3; 4]| { let n = (f[1] - f[0]).cross(f[2] - f[0]).normalize_or(Vec3::Y); let mid = f.iter().sum::<Vec3>() * 0.25; let fl = n.dot(mid - c) < 0.0; let n = if fl { -n } else { n }; let (u, v) = if n.y.abs() > 0.8 { (Vec3::X, Vec3::Z) } else { (Vec3::Y.cross(n).normalize_or(Vec3::X), -Vec3::Y) };
        let o = m.verts.len() as u32; for p in f { m.verts.push(Vertex::new(p, n, vec2(p.dot(u), p.dot(v)))) } if fl { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } else { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } };
    q(lo); q(hi); for i in 0..4 { let j = (i + 1) % 4; q([lo[i], lo[j], hi[j], hi[i]]) } m
}
/// Rectangular pyramid stump: half sizes at y0 and y1.
fn stump(c: Vec2, a: Vec2, y0: f32, b: Vec2, y1: f32) -> MeshData { let r = |h: Vec2, y: f32| [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z): (f32, f32)| vec3(c.x + x * h.x, y, c.y + z * h.y)); hexa(r(a, y0), r(b, y1)) }
/// Window pane with a painted sky in it: pale above, deep below. Faces -Z.
/// `tone` picks what the glass shows: sky, the dark room behind it, or the house across the street.
fn pane_t(k: &mut K, c: Vec3, w: f32, h: f32, lit: bool, tone: i32) {
    let (up, lo) = if lit { ([255u8, 214, 140], [236u8, 170, 92]) } else { [([158u8, 188, 196], [44u8, 66, 84]), ([104, 104, 108], [38, 36, 44]), ([196, 178, 158], [82, 66, 66]), ([132, 160, 160], [40, 58, 62])][tone.rem_euclid(4) as usize] }; let mut m = MeshData::new();
    for (x, y) in [(-0.5f32, 0.0f32), (0.5, 0.0), (0.5, 1.0), (-0.5, 1.0)] { let mut v = Vertex::new(c + vec3(x * w, y * h, 0.0), -Vec3::Z, vec2(x * w, -y * h)); let q = saturate(y * 0.9 + x * 0.25); let t = mix_rgb(lo, up, q); v.mat = Mat::Plastic as u8; v.col = [t[0], t[1], t[2], 255]; if lit { v.emis = 26 } m.verts.push(v) } m.idx.extend([0, 2, 1, 0, 3, 2]); k.raw(m)
}
/// Flat card facing -Z: foot from x0 to x1, head from x2 to x3.
fn card(k: &mut K, c: Vec3, x: [f32; 4], y0: f32, y1: f32, st: S) { let mut m = MeshData::new(); for (x, y) in [(x[0], y0), (x[1], y0), (x[3], y1), (x[2], y1)] { m.verts.push(Vertex::new(c + vec3(x, y, 0.0), -Vec3::Z, vec2(x, -y))) } m.idx.extend([0, 2, 1, 0, 3, 2]); k.put(m, st) }
/// Glass with a blind let down over the upper `b` of it. The two share no surface, so nothing flickers far away.
fn glazed(k: &mut K, c: Vec3, w: f32, h: f32, b: f32, lit: bool, n: i32) {
    if b < 0.98 { pane_t(k, c, w, h * (1.0 - b), lit, n) } if b > 0.02 { card(k, c, [-w * 0.5, w * 0.5, -w * 0.5, w * 0.5], h * (1.0 - b), h, s(Mat::Fabric, [0xEBD9AE, 0xD98A5F, 0xF2EBDC, 0x8FB3A2][n.rem_euclid(4) as usize])); if k.lod == 0 { k.b(c + vec3(0.0, h * (1.0 - b), -0.012), vec3(w * 0.94, 0.05, 0.02), 0.0, TIMBER_D) } }
}
/// Sash window: base centre c, sits `z` deep. Kind: 0 curtains, 1 blind half down, 2 shutters shut, 3 lamp on, 4 blind just drawn and a plant, 5 blind nearly down, 6 bare with jars on the sill, 7 lit behind a blind.
fn sash(k: &mut K, c: Vec3, w: f32, h: f32, kind: u8) {
    let n = (c.x * 3.7 + c.y * 1.9 + 40.0) as i32; let b = [0.0f32, 0.46, 0.0, 0.0, 0.2, 0.72, 0.0, 0.34][kind as usize & 7]; let lit = kind == 3 || kind == 7;
    if k.lod == 2 { let c = c - Vec3::Z * 0.06; return if kind == 2 { card(k, c, [-w * 0.5, w * 0.5, -w * 0.5, w * 0.5], 0.0, h, TEAL.mat(Mat::WoodPainted)) } else { glazed(k, c, w, h, b, lit, n) } }
    if kind == 2 { for q in [-1.0f32, 1.0] { k.b(c + vec3(q * w * 0.25, h * 0.5, -0.05), vec3(w * 0.5 - 0.02, h, 0.06), 0.0, TEAL.mat(Mat::WoodPainted)); if k.hi() { for i in 0..6 { k.br(c + vec3(q * w * 0.25, h * (0.12 + 0.15 * i as f32), -0.09), vec3(w * 0.38, 0.05, 0.03), 0.0, Quat::from_rotation_x(0.5), TEAL.mat(Mat::WoodPainted).k(0.8)) } } } return }
    glazed(k, c, w, h, b, lit, n);
    let f = 0.075; for q in [-1.0f32, 1.0] { k.b(c + vec3(q * (w - f) * 0.5, h * 0.5, -0.05), vec3(f, h, 0.09), 0.0, SASH) } for y in [f * 0.5, h * 0.52, h - f * 0.5] { k.b(c + vec3(0.0, y, -0.05), vec3(w, f, 0.09), 0.0, SASH) }
    if matches!(kind, 0 | 3) { for q in [-1.0f32, 1.0] { card(k, c - Vec3::Z * 0.03, if q < 0.0 { [-w * 0.47, -w * 0.33, -w * 0.47, -w * 0.1] } else { [w * 0.33, w * 0.47, w * 0.1, w * 0.47] }, 0.05, h - 0.05, s(Mat::Fabric, [0xF2E6CE, 0xD9785A, 0xE8C987][n.rem_euclid(3) as usize])) } }
    if k.hi() { k.b(c + vec3(0.0, h * 0.5, -0.03), vec3(0.04, h, 0.05), 0.0, SASH); let z = -0.13;
        match kind { 4 => { k.b(c + vec3(w * 0.22, 0.13, z), vec3(0.2, 0.2, 0.14), 0.0, s(Mat::Plaster, 0xC46A48)); for (a, y) in [(-0.7f32, 0.42f32), (0.0, 0.5), (0.7, 0.4)] { k.br(c + vec3(w * 0.22 - a * 0.12, y, z), vec3(0.09, 0.42, 0.05), 0.0, Quat::from_rotation_z(a), s(Mat::Fabric, 0x5E9A45)) } }
            6 => for (x, hh, q) in [(-0.28f32, 0.26f32, 0xD9993Au32), (-0.05, 0.18, 0x7FB39C), (0.12, 0.32, 0xEFE4CC)] { k.b(c + vec3(w * x, 0.03 + hh * 0.5, z), vec3(0.13, hh, 0.11), 0.0, s(Mat::Plaster, q)) },
            3 => { k.b(c + vec3(0.0, 0.2, z), vec3(0.05, 0.34, 0.05), 0.0, BRONZE); k.put(stump(Vec2::new(c.x, c.z + z), vec2(0.17, 0.08), c.y + 0.36, vec2(0.09, 0.05), c.y + 0.6), LAMP) } _ => {} } }
}
/// Stone head and sill round an opening w x h whose foot is at c; the wall's outer face is z = -0.25.
fn dress(k: &mut K, c: Vec3, w: f32, h: f32, grand: bool) {
    if k.lod == 2 { return } let z = -0.27; k.b(vec3(c.x, c.y - 0.07, z - 0.04), vec3(w + 0.36, 0.14, 0.34), 0.0, ST);
    let e = 0.2; let (a, t) = (w * 0.5 + e, if grand { 0.5 } else { 0.34 }); let cl = 0.24; let p = [vec2(-a, 0.0), vec2(a, 0.0), vec2(a, t - cl), vec2(a - cl, t), vec2(-a + cl, t), vec2(-a, t - cl)]; k.ex(&p, 0.2, 0.0, t4(c.x, c.y + h, z), ST);
    if k.hi() { for q in [-1.0f32, 1.0] { k.b(vec3(c.x + q * (w * 0.5 + 0.09), c.y + h * 0.5, z + 0.01), vec3(0.18, h, 0.12), 0.0, ST) } if grand { k.b(vec3(c.x, c.y + h + t * 0.45, z - 0.06), vec3(0.24, t * 0.95, 0.24), 0.0, ST_D) } }
}
fn t4(x: f32, y: f32, z: f32) -> Mat4 { t(x, y, z) }
/// Iron balconette with a flower box.
fn balconette(k: &mut K, x: f32, y: f32, w: f32, flowers: u32) {
    if k.lod == 2 { return } k.b(vec3(x, y - 0.09, -0.5), vec3(w, 0.12, 0.56), 0.0, ST); for h in [0.12f32, 0.92] { k.b(vec3(x, y + h, -0.74), vec3(w, 0.05, 0.05), 0.0, IRON) }
    if k.hi() { for q in [-1.0f32, 1.0] { k.b(vec3(x + q * w * 0.5, y + 0.46, -0.52), vec3(0.05, 0.96, 0.44), 0.0, IRON.k(0.9)) } let n = 6; for i in 1..n { let u = x - w * 0.5 + w * i as f32 / n as f32; k.b(vec3(u, y + 0.5, -0.74), vec3(0.028, 0.8, 0.028), 0.0, IRON) } }
    if flowers > 0 { k.b(vec3(x, y + 0.78, -0.86), vec3(w * 0.8, 0.2, 0.2), 0.0, s(Mat::WoodPainted, 0x8C5A3C)); let c = [CORAL, AMBER, s(Mat::Flat, 0xF2E6E0)][flowers as usize % 3]; let n = if k.hi() { 9 } else { 3 }; for i in 0..n { let u = (i as f32 + 0.5) / n as f32 - 0.5; let p = vec3(x + u * w * 0.78, y + 0.95 + 0.05 * h2(i, 3), -0.88 + 0.05 * h2(i, 4)); k.br(p, Vec3::splat(if k.hi() { 0.19 } else { 0.3 }), 0.0, Quat::from_rotation_y(i as f32) * Quat::from_rotation_x(0.6), if i % 3 == 2 { s(Mat::Flat, 0x4F8A45) } else { c.mat(Mat::Flat) }) } }
}
/// Roof edge shared by every front: coral band, cornice, balustrade. The roof stands at y = 16.
fn crown(k: &mut K, w: f32) {
    k.b(vec3(0.0, 14.93, -0.29), vec3(w, 0.42, 0.16), 0.0, CORAL.mat(Mat::Plaster)); if k.lod < 2 { for y in [14.66f32, 15.2] { k.b(vec3(0.0, y, -0.33), vec3(w, 0.12, 0.26), 0.0, ST) } }
    k.b(vec3(0.0, 15.42, -0.34), vec3(w, 0.34, 0.5), 0.0, ST); k.b(vec3(0.0, 15.75, -0.48), vec3(w, 0.34, 0.94), 0.05, ST); k.b(vec3(0.0, 15.95, -0.44), vec3(w, 0.1, 1.06), 0.0, VERD);
    if k.hi() { let n = (w / 0.62) as i32; for i in 0..n { let x = (i as f32 + 0.5) / n as f32 * w - w * 0.5; k.b(vec3(x, 15.44, -0.68), vec3(0.2, 0.26, 0.34), 0.0, ST_D) } }
    // balustrade: solid foot, clipped openings, coping
    k.b(vec3(0.0, 16.14, 0.0), vec3(w, 0.28, 0.34), 0.0, ST); k.b(vec3(0.0, 16.95, 0.0), vec3(w, 0.16, 0.42), 0.03, ST); if k.lod == 2 { k.b(vec3(0.0, 16.58, 0.0), vec3(w, 0.6, 0.2), 0.0, ST_D) } else { for i in 0..5 { let x = (i as f32 - 2.0) * w / 5.0; let big = i % 2 == 0; k.b(vec3(x, 16.58, 0.0), vec3(if big { 0.44 } else { 0.22 }, 0.6, 0.26), 0.0, ST) } }
    k.sb(vec3(0.0, 15.65, -0.5), vec3(w, 0.7, 0.98)); k.sb(vec3(0.0, 16.5, 0.0), vec3(w, 1.06, 0.36));
}
/// Brick field with openings: columns (x, width), rows (sill, height). Piers stand 5 cm proud of the spandrels.
fn field(k: &mut K, cols: &[(f32, f32)], rows: &[(f32, f32)], y1: f32) {
    if k.lod == 2 { return k.b(vec3(0.0, y1 * 0.5, 0.02), vec3(5.0, y1, 0.46), 0.0, BR) }
    let mut x = -2.5; for (c, w) in cols { let e = c - w * 0.5; k.b(vec3((x + e) * 0.5, y1 * 0.5, 0.0), vec3(e - x, y1, 0.5), 0.0, BR); let mut y = 0.0; for (a, h) in rows { k.b(vec3(*c, (y + a) * 0.5, 0.03), vec3(*w, a - y, 0.44), 0.0, BR.k(0.95)); y = a + h } k.b(vec3(*c, (y + y1) * 0.5, 0.03), vec3(*w, y1 - y, 0.44), 0.0, BR.k(0.95)); x = c + w * 0.5 } k.b(vec3((x + 2.5) * 0.5, y1 * 0.5, 0.0), vec3(2.5 - x, y1, 0.5), 0.0, BR);
}
fn belt(k: &mut K, y: f32, h: f32, out: f32) { k.b(vec3(0.0, y + h * 0.5, -0.25 - out * 0.5 + 0.05), vec3(5.0, h, out + 0.1), 0.03, ST) }
/// House front: two windows a storey, balconies on the first.
fn front_a(k: &mut K) {
    k.jit = 0.02; let rows = [(0.35, 2.9), (4.8, 2.35), (8.8, 2.3), (12.5, 1.75)]; let cols = [(-1.2f32, 1.3f32), (1.2, 1.3)]; field(k, &cols, &rows, 14.8); belt(k, -0.05, 0.38, 0.3); belt(k, 4.05, 0.22, 0.12); belt(k, 12.0, 0.18, 0.1);
    for (r, (y, h)) in rows.iter().enumerate() { for (c, (x, w)) in cols.iter().enumerate() { let kind = [4u8, 0, 5, 1, 3, 6, 2, 4][(r * 2 + c) % 8]; sash(k, vec3(*x, *y, -0.02), *w, *h, kind); dress(k, vec3(*x, *y, 0.0), *w, *h, r == 0); if r == 0 { balconette(k, *x, *y, 1.8, c as u32 * 2) } } }
    k.sb(vec3(0.0, 7.6, 0.0), vec3(5.0, 15.3, 0.5)); crown(k, 5.0);
}
/// House front with a copper oriel climbing three storeys.
fn front_b(k: &mut K) {
    k.jit = 0.02; let rows = [(12.5, 1.75)]; let cols = [(-1.45f32, 1.0f32), (0.0, 1.0), (1.45, 1.0)]; field(k, &cols, &rows, 14.8); belt(k, -0.05, 0.38, 0.3); belt(k, 12.0, 0.18, 0.1); for (i, (x, w)) in cols.iter().enumerate() { sash(k, vec3(*x, 12.5, -0.02), *w, 1.75, [6, 7, 1][i]); dress(k, vec3(*x, 12.5, 0.0), *w, 1.75, false) }
    // slim side lights keep the brick from going blank
    if k.lod < 2 { for x in [-2.02f32, 2.02] { for y in [1.0f32, 5.0, 9.0] { k.b(vec3(x, y + 0.95, -0.255), vec3(0.42, 1.9, 0.03), 0.0, s(Mat::Plastic, 0x3A5566)); k.b(vec3(x, y - 0.05, -0.3), vec3(0.6, 0.12, 0.2), 0.0, ST); k.b(vec3(x, y + 2.0, -0.28), vec3(0.6, 0.2, 0.12), 0.0, ST) } } }
    let (a, f, d) = (1.62f32, 1.0f32, 1.0f32); let z0 = -0.25; let plan = |g: f32| [vec3(-a - g, 0.0, z0), vec3(a + g, 0.0, z0), vec3(f + g, 0.0, z0 - d - g), vec3(-f - g, 0.0, z0 - d - g)]; let slab = |g: f32, y: f32, h: f32| { let q = plan(g); hexa(q.map(|p| p + Vec3::Y * y), q.map(|p| p + Vec3::Y * (y + h))) };
    k.put(hexa([vec3(-0.5, -0.05, z0), vec3(0.5, -0.05, z0), vec3(0.4, -0.05, z0 - 0.15), vec3(-0.4, -0.05, z0 - 0.15)], plan(0.0).map(|p| p + Vec3::Y * 0.55)), ST); k.put(slab(0.0, 0.55, 11.0), VERD);
    for y in [0.5f32, 3.75, 7.75] { k.put(slab(0.07, y, 0.22), if y < 1.0 { ST } else { VERD_D }) } k.put(slab(0.14, 11.45, 0.24), ST); k.put(hexa(plan(0.05).map(|p| p + Vec3::Y * 11.69), [vec3(-0.9, 12.35, z0), vec3(0.9, 12.35, z0), vec3(0.6, 12.35, z0 - 0.3), vec3(-0.6, 12.35, z0 - 0.3)]), VERD);
    for (i, y) in [1.25f32, 4.75, 8.75].iter().enumerate() { let c = vec3(0.0, *y, z0 - d - 0.03); let bl = [0.3f32, 0.0, 0.62][i]; glazed(k, c, 1.7, 2.3, bl, i == 1, i as i32); let sl = (a - f).hypot(d); let an = d.atan2(a - f); for q in [-1.0f32, 1.0] { k.at(t4(q * (a + f) * 0.5, *y, z0 - d * 0.5) * ry(q * -an), |k| { glazed(k, vec3(0.0, 0.0, -0.035), sl * 0.62, 2.3, bl, i == 1, i as i32); if k.hi() { for u in [-1.0f32, 1.0] { k.b(vec3(u * sl * 0.33, 1.15, -0.05), vec3(0.07, 2.36, 0.07), 0.0, SASH) } k.b(vec3(0.0, 1.5, -0.05), vec3(sl * 0.62, 0.06, 0.06), 0.0, SASH) } }) }
        if k.lod < 2 { for x in [-0.87f32, 0.0, 0.87] { k.b(c + vec3(x, 1.15, -0.02), vec3(0.08, 2.4, 0.08), 0.0, SASH) } for h in [0.0f32, 1.5, 2.33] { k.b(c + vec3(0.0, h, -0.02), vec3(1.8, 0.07, 0.08), 0.0, SASH) } } }
    k.sb(vec3(0.0, 7.6, 0.0), vec3(5.0, 15.3, 0.5)); k.sb(vec3(0.0, 6.2, z0 - d * 0.5), vec3(2.6, 11.6, d)); crown(k, 5.0);
}
/// Institution: three tall narrow bays between flat stone pilasters.
fn front_c(k: &mut K) {
    k.jit = 0.02; let rows = [(0.7, 2.9), (4.6, 3.0), (8.6, 2.6), (12.5, 1.75)]; let cols = [(-1.55f32, 0.86f32), (0.0, 0.86), (1.55, 0.86)]; field(k, &cols, &rows, 14.8); belt(k, -0.05, 0.38, 0.3); belt(k, 11.75, 0.42, 0.2);
    for (r, (y, h)) in rows.iter().enumerate() { for (c, (x, w)) in cols.iter().enumerate() { sash(k, vec3(*x, *y, -0.02), *w, *h, [1u8, 6, 5, 0, 4, 7, 3, 1, 6, 5, 0, 4][(r * 3 + c) % 12]); if r == 3 || r == 0 { dress(k, vec3(*x, *y, 0.0), *w, *h, r == 0) } else if k.lod < 2 { k.b(vec3(*x, *y - 0.32, -0.3), vec3(*w, 0.5, 0.1), 0.02, ST_D); if r == 2 { k.b(vec3(*x, *y + h + 0.16, -0.31), vec3(*w + 0.1, 0.32, 0.12), 0.02, ST) } } } }
    for x in [-2.3f32, -0.775, 0.775, 2.3] { let w = if x.abs() > 2.0 { 0.4 } else { 0.42 }; k.b(vec3(x, 6.05, -0.33), vec3(w, 11.4, 0.2), 0.02, ST); if k.lod < 2 { k.b(vec3(x, 0.55, -0.37), vec3(w + 0.12, 0.5, 0.26), 0.02, ST); k.b(vec3(x, 11.55, -0.37), vec3(w + 0.14, 0.34, 0.28), 0.03, ST) } }
    k.sb(vec3(0.0, 7.6, 0.0), vec3(5.0, 15.3, 0.5)); crown(k, 5.0);
}
/// Court side of the same storeys: plain brick, a drainpipe, washing-line hooks. Low curb instead of a balustrade, so the fire stair can step off.
fn back(k: &mut K) {
    // plain on purpose: it faces yards only, so windows are frames on a flat wall, no reveals
    k.jit = 0.02; let rows = [(1.0f32, 1.9f32), (5.0, 1.9), (9.0, 1.9), (12.8, 1.4)]; k.b(vec3(0.0, 7.8, 0.0), vec3(5.0, 15.6, 0.5), 0.0, BR);
    if k.lod < 2 { for (r, (y, h)) in rows.iter().enumerate() { for (c, x) in [-1.1f32, 1.1].iter().enumerate() { let w = 1.1f32; k.b(vec3(*x, y + h * 0.5, -0.26), vec3(w + 0.16, h + 0.16, 0.06), 0.0, SASH); if (r * 2 + c) % 8 == 3 { k.b(vec3(*x, y + h * 0.5, -0.3), vec3(w, *h, 0.05), 0.0, TEAL.mat(Mat::WoodPainted)) } else { glazed(k, vec3(*x, *y, -0.295), w, *h, [0.0f32, 0.5, 0.25, 0.0, 0.0, 0.7, 0.15, 0.4][(r * 2 + c) % 8], r * 2 + c == 4, (r * 2 + c) as i32); if k.hi() { k.b(vec3(*x, y + h * 0.52, -0.31), vec3(w, 0.07, 0.03), 0.0, SASH) } } if k.hi() { k.b(vec3(*x, *y - 0.1, -0.31), vec3(w + 0.3, 0.12, 0.2), 0.0, ST) } } } k.rod(vec3(2.3, 0.0, -0.36), vec3(2.3, 15.5, -0.36), 0.07, if k.hi() { 6 } else { 4 }, IRON) }
    k.b(vec3(0.0, 15.7, -0.12), vec3(5.0, 0.3, 0.74), 0.0, ST); k.b(vec3(0.0, 16.12, 0.0), vec3(5.0, 0.56, 0.36), 0.0, ST); k.sb(vec3(0.0, 8.1, 0.0), vec3(5.0, 16.4, 0.5));
}
/// Corner post for two fronts, centred on the corner, with the cornice turned and an urn-less finial: a clipped stake.
fn quoin(k: &mut K) {
    if k.lod == 2 { k.b(vec3(0.0, 7.4, 0.0), vec3(0.8, 14.8, 0.8), 0.0, ST) } else { k.b(vec3(0.0, 7.4, 0.0), vec3(0.62, 14.8, 0.62), 0.0, ST_D); for i in 0..18 { let a = i % 2 == 0; let y = 0.41 + i as f32 * 0.8; k.b(vec3(0.0, y, 0.0), if a { vec3(1.1, 0.74, 0.74) } else { vec3(0.74, 0.74, 1.1) }, 0.03, ST) } }
    k.b(vec3(0.0, 0.14, 0.0), vec3(1.12, 0.4, 1.12), 0.03, ST); k.b(vec3(0.0, 14.93, 0.0), vec3(0.78, 0.44, 0.78), 0.0, CORAL.mat(Mat::Plaster)); k.b(vec3(0.0, 15.42, 0.0), vec3(1.2, 0.35, 1.2), 0.0, ST); k.b(vec3(0.0, 15.75, 0.0), vec3(1.92, 0.35, 1.92), 0.05, ST); k.b(vec3(0.0, 15.95, 0.0), vec3(1.96, 0.11, 1.96), 0.0, VERD);
    k.b(vec3(0.0, 16.55, 0.0), vec3(0.66, 1.16, 0.66), 0.04, ST); k.put(hexa([vec3(-0.24, 17.13, -0.24), vec3(0.24, 17.13, -0.24), vec3(0.24, 17.13, 0.24), vec3(-0.24, 17.13, 0.24)], [vec3(-0.24, 18.1, -0.24), vec3(0.24, 18.5, -0.24), vec3(0.24, 18.5, 0.24), vec3(-0.24, 18.1, 0.24)]), VERD);
    k.sb(vec3(0.0, 7.4, 0.0), vec3(0.9, 14.8, 0.9)); k.sb(vec3(0.0, 15.7, 0.0), vec3(1.9, 0.6, 1.9)); k.sb(vec3(0.0, 17.0, 0.0), vec3(0.6, 2.2, 0.6));
}
/// Twelve metres of window for a machine hall: stone frame with a clipped head, steel bars. The lowest lights stand open.
fn hall_window(k: &mut K) {
    k.jit = 0.03; let (w, y0, y1, c) = (1.95f32, 0.9f32, 11.0f32, 1.0f32); for q in [-1.0f32, 1.0] { k.b(vec3(q * 2.24, 6.0, 0.0), vec3(0.52, 12.0, 0.6), 0.0, ASH); k.b(vec3(q * 2.24, 0.55, -0.08), vec3(0.6, 1.1, 0.72), 0.05, ST); if k.lod < 2 { k.b(vec3(q * (w - 0.04), 5.6, -0.24), vec3(0.2, 9.6, 0.24), 0.03, ST); k.b(vec3(q * 2.3, 11.2, -0.32), vec3(0.4, 0.5, 0.2), 0.04, ST) } k.sb(vec3(q * 2.24, 6.0, 0.0), vec3(0.52, 12.0, 0.6)) }
    k.b(vec3(0.0, 0.42, 0.0), vec3(3.98, 0.84, 0.5), 0.0, ASH); k.b(vec3(0.0, 0.88, -0.06), vec3(4.1, 0.14, 0.72), 0.03, ST); k.sb(vec3(0.0, 0.47, 0.0), vec3(3.98, 0.95, 0.6)); let head = [vec2(-w - 0.05, y1 - c), vec2(-w + c, y1), vec2(w - c, y1), vec2(w + 0.05, y1 - c), vec2(w + 0.05, 12.0), vec2(-w - 0.05, 12.0)]; k.ex(&head, 0.6, 0.0, Mat4::IDENTITY, ASH); k.sb(vec3(0.0, 11.5, 0.0), vec3(3.98, 1.0, 0.6)); if k.lod < 2 { k.b(vec3(0.0, 11.35, -0.36), vec3(0.5, 1.0, 0.2), 0.05, ST) }
    // steel: uprights, transoms, the heavy floor lines
    let bar = IRON; for x in [-1.3f32, -0.65, 0.0, 0.65, 1.3] { if k.lod == 2 && x.abs() < 1.0 && x != 0.0 { continue } let top = y1 - (x.abs() - (w - c)).max(0.0); k.b(vec3(x, (y0 + top) * 0.5, 0.05), vec3(if x == 0.0 { 0.12 } else { 0.05 }, top - y0, 0.08), 0.0, bar) }
    for i in 0..8 { let y = 2.3 + i as f32 * 1.12; let heavy = i == 0 || i == 3 || i == 6; if k.lod == 2 && !heavy { continue } k.b(vec3(0.0, y, 0.05), vec3(3.9, if heavy { 0.16 } else { 0.05 }, if heavy { 0.16 } else { 0.08 }), 0.0, if heavy { TEAL } else { bar }); k.sb(vec3(0.0, y, 0.05), vec3(3.9, 0.08, 0.08)) }
    let g = [vec2(-w, 2.3), vec2(w, 2.3), vec2(w, y1 - c), vec2(w - c, y1), vec2(-w + c, y1), vec2(-w, y1 - c)]; let mut m = MeshData::new(); for p in &g { m.verts.push(Vertex::new(vec3(p.x, p.y, 0.09), -Vec3::Z, *p)) } for i in 1..5u32 { m.idx.extend([0, i + 1, i]) } k.put(two_sided(m), s(Mat::Glass, 0xC6DEDC));
    if k.hi() { for x in [-1.62f32, 0.97] { k.at(t4(x - 0.3, 1.62, 0.02) * ry(0.9), |k| { for (a, b, c, d) in [(0.0, 0.0, 0.05, 1.3), (0.62, 0.0, 0.05, 1.3), (0.31, -0.63, 0.62, 0.05), (0.31, 0.63, 0.62, 0.05)] { k.b(vec3(a, b, 0.0), vec3(c, d, 0.05), 0.0, bar) } }) } }
}
/// Street arcade bay: the stone the houses stand on. Clipped arch, never a round one.
fn arcade(k: &mut K) {
    k.jit = 0.03; let (w, h, c) = (1.95f32, 3.4f32, 0.85f32); for q in [-1.0f32, 1.0] { k.b(vec3(q * 2.225, 2.0, 0.0), vec3(0.55, 4.0, 0.7), 0.0, ASH); k.b(vec3(q * 2.225, 0.3, 0.0), vec3(0.62, 0.62, 0.86), 0.05, ST); k.b(vec3(q * 2.2, h - c, 0.0), vec3(0.62, 0.18, 0.82), 0.03, ST); k.sb(vec3(q * 2.225, 2.0, 0.0), vec3(0.55, 4.0, 0.7)); k.sbr(vec3(q * 1.72, 3.18, 0.0), vec3(0.95, 0.3, 0.6), Quat::from_rotation_z(-q * 0.785)) }
    let head = [vec2(-w - 0.02, h - c), vec2(-w + c, h), vec2(w - c, h), vec2(w + 0.02, h - c), vec2(w + 0.02, 4.0), vec2(-w - 0.02, 4.0)]; k.ex(&head, 0.7, 0.0, Mat4::IDENTITY, ASH); k.sb(vec3(0.0, 3.72, 0.0), vec3(3.9, 0.56, 0.7));
    if k.lod < 2 { for z in [-0.38f32, 0.38] { let r = [vec2(-w + 0.02, h - c), vec2(-w + c, h - 0.02), vec2(w - c, h - 0.02), vec2(w - 0.02, h - c)]; for i in 0..3 { let (a, b) = (r[i], r[i + 1]); k.beam(vec3(a.x, a.y, z), vec3(b.x, b.y, z), 0.14, 0.24, 0.0, ST) } } k.b(vec3(0.0, 3.58, -0.38), vec3(0.42, 0.62, 0.24), 0.05, ST_D); k.b(vec3(0.0, 3.93, -0.38), vec3(5.0, 0.14, 0.14), 0.0, ST) }
    // lamp on a short chain
    if k.lod < 2 { k.rod(vec3(0.0, 2.95, 0.0), vec3(0.0, 3.4, 0.0), 0.015, 5, IRON); k.put(stump(Vec2::ZERO, vec2(0.12, 0.12), 2.6, vec2(0.19, 0.19), 2.9), LAMP); k.put(stump(Vec2::ZERO, vec2(0.23, 0.23), 2.9, vec2(0.05, 0.05), 3.02), VERD_D) }
}
fn bridge_wing(k: &mut K) { wing(k, 0.0, 0.0) }
fn bridge_wing_up(k: &mut K) { wing(k, 0.95, 0.0) }
fn bridge_wing_down(k: &mut K) { wing(k, -1.0, -1.25) }
/// End of a road bridge, seen by whoever drives up to it: -Z looks away from the deck, y 0 is the deck. Two low walls run from the rails 8.5 m out to the verge, so a car that comes
/// too far out slides in instead of meeting the square end of the rail; a striped post stands at each outer end. `rise`: how much higher the ground is there than the deck; `bend`: how far
/// the road has turned to the right (+x) by then. The walls are curved, so that they meet the rails at 3 degrees: no blow for whoever leans on them.
fn wing(k: &mut K, rise: f32, bend: f32) {
    let n = 4usize; let h = |u: f32| 1.05 + (rise - 0.3) * u; let y = rise.min(0.0) - 1.2; for e in [-1.0f32, 1.0] { let at = |u: f32| vec2(e * (2.6 + 1.85 * u * u) + bend * u * u, -8.5 * u); let across = |u: f32| { let d = vec2((e * 3.7 + bend * 2.0) * u, -8.5).normalize(); vec2(-d.y, d.x) * 0.15 };
        for i in 0..n { let (u, v) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let (p, q, m, o) = (at(u), at(v), across(u), across(v)); let c = |v: Vec2, y: f32| vec3(v.x, y, v.y);
            k.put(hexa([c(p - m, y), c(p + m, y), c(q + o, y), c(q - o, y)], [c(p - m, h(u)), c(p + m, h(u)), c(q + o, h(v)), c(q - o, h(v))]), ST); let (w, o) = (m * 1.3, o * 1.3); k.put(hexa([c(p - w, h(u) - 0.01), c(p + w, h(u) - 0.01), c(q + o, h(v) - 0.01), c(q - o, h(v) - 0.01)], [c(p - w, h(u) + 0.09), c(p + w, h(u) + 0.09), c(q + o, h(v) + 0.09), c(q - o, h(v) + 0.09)]), if i % 2 == 0 { CREAM.mat(Mat::Concrete) } else { CORAL.mat(Mat::Concrete) });
            let (g, d) = ((p + q) * 0.5, q - p); let top = (h(u) + h(v)) * 0.5 + 0.09; k.sbr(vec3(g.x, (y + top) * 0.5, g.y), vec3(0.32, top - y, d.length()), Quat::from_rotation_y(d.x.atan2(d.y))) }
        let (x, z) = (e * 4.6 + bend, -8.85); k.rod(vec3(x, y, z), vec3(x, rise + 1.45, z), 0.075, 10, CREAM.mat(Mat::MetalPainted)); if k.lod < 2 { for q in [0.3f32, 0.7, 1.1] { k.rod(vec3(x, rise + q, z), vec3(x, rise + q + 0.2, z), 0.08, 10, CORAL.mat(Mat::MetalPainted)) } k.ball(vec3(x, rise + 1.45, z), 0.09, 10, CORAL.mat(Mat::MetalPainted)) } k.sc(vec3(x, y, z), 0.08, rise + 1.45 - y) }
}
/// Stair of 34 steps down a river bank: y 0 = the yard above, -Z leads down 10.4 m over 13.6 m to a landing stage, from there four more steps to the right into the water. Rail on the left
/// only, so the terraces on the right are reached from every step. The ramp runs through the middle of the treads.
fn bank_stair(k: &mut K) {
    let (n, h, l) = (34usize, 10.4f32, 13.6f32); let (rise, run) = (h / n as f32, l / n as f32); let line = |u: f32| vec3(0.0, -h * u, -l * u); k.jit = 0.05;
    k.b(vec3(0.0, -0.9, 1.7), vec3(2.2, 1.8, 3.4), 0.03, ST); k.sb(vec3(0.0, -0.9, 1.7), vec3(2.2, 1.8, 3.4));
    let m = [1usize, 2, 4][k.lod.min(2) as usize]; for i in (0..n).step_by(m) { let w = m.min(n - i) as f32; let y = -rise * (i as f32 + 0.5 * w); k.b(vec3(0.0, y - 0.45, -run * (i as f32 + 0.5 * w)), vec3(1.8, 0.9, run * w + 0.03), 0.015, ST_D) }
    for e in [-1.0f32, 1.0] { let c = |x: f32, y: f32, u: f32| line(u) + vec3(e + x, y, 0.0); k.put(hexa([c(-0.1, -1.7, 0.0), c(0.1, -1.7, 0.0), c(0.1, -1.7, 1.0), c(-0.1, -1.7, 1.0)], [c(-0.1, 0.1, 0.0), c(0.1, 0.1, 0.0), c(0.1, 0.1, 1.0), c(-0.1, 0.1, 1.0)]), ST) }
    k.sramp(line(0.0), line(1.0), 2.2, 0.9);
    let at = |u: f32, y: f32| line(u) + vec3(-1.0, y, 0.0); k.rod(at(0.0, 1.0), at(1.0, 1.0), 0.04, 8, IRON); if k.lod < 2 { k.rod(at(0.0, 0.55), at(1.0, 0.55), 0.022, 6, IRON); for i in 0..=8 { let u = i as f32 / 8.0; k.rod(at(u, 0.0), at(u, 1.0), 0.03, 6, IRON) } }
    k.sbr(at(0.5, 0.52), vec3(0.08, 0.86, h.hypot(l)), Quat::from_rotation_arc(Vec3::Z, vec3(0.0, h, l).normalize()));
    // landing stage
    let z = -l - 1.6; if k.lod == 0 { for i in 0..11 { k.b(vec3(0.0, -h - 0.04, -l - 0.15 - 0.29 * i as f32), vec3(5.0, 0.08, 0.27), 0.012, if i % 4 == 1 { TIMBER_D } else { TIMBER_G }) } } else { k.b(vec3(0.0, -h - 0.04, z), vec3(5.0, 0.08, 3.2), 0.0, TIMBER_G) }
    for x in [-2.0f32, 2.0] { k.b(vec3(x, -h - 0.2, z), vec3(0.2, 0.24, 3.2), 0.0, TIMBER_D) } k.sb(vec3(0.0, -h - 0.12, z), vec3(5.0, 0.24, 3.2));
    for (x, dz, up) in [(-2.4f32, -1.5f32, 2.3f32), (2.4, -1.5, 0.7), (-2.4, 1.4, 0.0), (2.4, 1.4, 0.0)] { k.rod(vec3(x, -h - 2.6, z + dz), vec3(x, -h + up, z + dz), 0.09, 10, TIMBER_D); if up > 0.0 { k.sc(vec3(x, -h, z + dz), 0.1, up) } }
    let p = vec3(-2.4, -h + 2.3, z - 1.5); k.b(p + Vec3::Y * 0.16, vec3(0.2, 0.28, 0.2), 0.02, LAMP); k.b(p + Vec3::Y * 0.33, vec3(0.3, 0.06, 0.3), 0.02, IRON); if k.lod < 2 { k.rod(vec3(2.4, -h + 0.45, z - 1.5), vec3(2.4, -h + 0.6, z - 1.5), 0.12, 10, CORAL) }
    for i in 0..4 { k.b(vec3(2.68 + 0.36 * i as f32, -h - 0.28 * (i as f32 + 0.5) - 0.4, z + 0.6), vec3(0.37, 0.8, 1.6), 0.015, ST_D) } k.sramp(vec3(2.5, -h, z + 0.6), vec3(3.94, -h - 1.12, z + 0.6), 1.6, 0.5);
}
fn bank_bed(k: &mut K) { bed(k, false) }
fn bank_beans(k: &mut K) { bed(k, true) }
/// Kitchen garden on a bank, 5 m wide and 2.2 m deep: y 0 is the soil, z 0 the back edge, in front a dry-stone wall that shows as much as the ground leaves free.
fn bed(k: &mut K, beans: bool) {
    let soil = s(Mat::Farmland, 0x86603E); let green = s(Mat::Flat, 0x86A85A); let plum = s(Mat::Flat, 0x7E6C98); let flower = s(Mat::Flat, 0xE9B84A); k.jit = 0.1;
    // rows of field stone in front and on both sides down to where the steepest bank hides them, a paler row of flat stones on top
    let tone = |n: usize| if n % 4 == 0 { ST_D } else { ST.k([1.0f32, 0.93, 1.05][n % 3]) }; let bev = if k.lod == 0 { 0.05 } else { 0.0 };
    if k.lod < 2 { for c in 0..5 { let y = 0.1 - 0.54 * (c as f32 + 0.5); let wide = if k.lod == 0 { [1.0f32, 0.8, 1.15, 0.9] } else { [1.3f32, 1.1, 1.45, 1.2] }; let mut x = -2.5f32; let mut i = 0;
            while x < 2.45 { let w = if i == 0 && c % 2 == 1 { 0.55 } else { wide[(i + c) % 4] }.min(2.5 - x); let w = if 2.5 - x - w < 0.3 { 2.5 - x } else { w }; k.b(vec3(x + w * 0.5, y, -2.0 + 0.035 * ((i * 3 + c) % 3) as f32), vec3(w - 0.025, 0.52, 0.38), bev, tone(i * 2 + c * 3)); x += w; i += 1 }
            for e in [-1.0f32, 1.0] { let cut = if c % 2 == 0 { 0.75f32 } else { 1.05 }; for (n, (a, z)) in [(0.0f32, cut), (cut, 1.82)].into_iter().enumerate() { k.b(vec3(e * (2.39 + 0.015 * ((n + c) % 2) as f32), y, -a - (z - a) * 0.5), vec3(0.22, 0.52, z - a - 0.025), bev, tone(n + c * 3 + 1)) } } }
        for i in 0..4 { let w = [1.35f32, 1.15, 1.4, 1.1][i]; let x = [-2.5f32, -1.15, 0.0, 1.4][i]; k.b(vec3(x + w * 0.5, 0.16, -2.0), vec3(w - 0.02, 0.12, 0.46), bev * 0.6, ST.k(1.06)) }
        // what grows over the edge
        for (n, x) in [-2.05f32, -0.7, 0.55, 1.9].into_iter().enumerate() { let g = green.k(0.88 + 0.07 * n as f32); k.ball(vec3(x, 0.26, -2.06), 0.24, 7, g); k.ball(vec3(x + 0.12, -0.02 - 0.05 * n as f32, -2.25), 0.2, 7, g.k(0.94)); if k.lod == 0 { k.ball(vec3(x + 0.05, -0.32 - 0.08 * n as f32, -2.27), 0.13, 6, g); for q in 0..3 { k.ball(vec3(x - 0.16 + 0.17 * q as f32, 0.12 - 0.17 * ((q + n) % 3) as f32, -2.4), 0.05, 6, if n % 2 == 0 { CORAL } else { flower }) } } }
    } else { k.b(vec3(0.0, -1.18, -2.0), vec3(5.0, 2.8, 0.38), 0.0, ST.k(0.97)); for e in [-1.0f32, 1.0] { k.b(vec3(e * 2.4, -1.25, -0.95), vec3(0.2, 2.7, 1.9), 0.0, ST.k(0.93)) } }
    k.b(vec3(0.0, -0.15, -0.95), vec3(4.7, 0.3, 1.9), 0.0, soil);
    k.sb(vec3(0.0, -1.3, -1.05), vec3(5.0, 2.6, 2.2)); k.sb(vec3(0.0, 0.0, -2.0), vec3(5.0, 0.44, 0.38)); if k.lod > 1 { return }
    for (row, z) in [-1.35f32, -0.6].into_iter().enumerate() { if beans && row == 1 { for i in 0..5 { let x = -1.9 + 0.95 * i as f32; let top = vec3(x, 1.65, z); for (dx, dz) in [(-0.28f32, -0.18f32), (0.28, -0.18), (0.0, 0.3)] { let foot = vec3(x + dx, 0.0, z + dz); k.rod(foot, top + vec3(-dx, 0.6, -dz) * 0.15, 0.015, 5, TIMBER); if k.lod == 0 { for j in 1..4 { k.ball(foot.lerp(top, 0.24 * j as f32), 0.17 - 0.02 * j as f32, 6, green.k(0.85 + 0.08 * j as f32)) } } } } continue }
        for i in 0..7 { let x = -2.0 + 0.66 * i as f32; let r = 0.17 + 0.03 * ((i * 5 + row) % 3) as f32; k.ball(vec3(x, r * 0.55, z + 0.04 * ((i * 7) % 3) as f32), r, 8, if (i / 2 + row) % 3 == 1 { plum } else { green }) } }
}
fn bridge_guide(k: &mut K) { guide(k, 60.0) }
fn bridge_guide_long(k: &mut K) { guide(k, 80.0) }
/// Guide beams along both sides of a road bridge `l` metres long, long axis Z, in front of its rail posts and end pillars: a car that leans on one slides along and catches on nothing.
fn guide(k: &mut K, l: f32) {
    let q = CREAM.mat(Mat::MetalPainted); for e in [-1.0f32, 1.0] { for y in [0.56f32, 0.97] { k.b(vec3(e * 2.475, y, 0.0), vec3(0.03, 0.3, l), 0.0, q) } if k.lod < 2 { for y in [0.47f32, 0.65, 0.88, 1.06] { k.b(vec3(e * 2.455, y, 0.0), vec3(0.03, 0.07, l), 0.0, q.k(1.04)) } let n = (l / 2.5) as i32; for i in 0..n { let z = (i as f32 + 0.5) * 2.5 - l * 0.5; k.b(vec3(e * 2.53, 0.68, z), vec3(0.09, 0.96, 0.1), 0.0, IRON); if i % 2 == 0 { k.b(vec3(e * 2.45, 0.56, z), vec3(0.03, 0.09, 0.16), 0.0, CORAL.mat(Mat::MetalPainted)) } } }
        k.sb(vec3(e * 2.56, 0.64, 0.0), vec3(0.24, 0.96, l)) }
}
/// Whitewashed stone at the edge of a bank, knee to hip high, with a coral cap.
fn guard_stone(k: &mut K) { k.put(stump(Vec2::ZERO, Vec2::splat(0.19), -0.5, Vec2::splat(0.14), 0.72), ST); k.put(stump(Vec2::ZERO, Vec2::splat(0.142), 0.72, Vec2::splat(0.12), 0.88), CORAL.mat(Mat::Concrete)); if k.lod < 2 { k.put(stump(Vec2::ZERO, Vec2::splat(0.12), 0.88, Vec2::splat(0.05), 0.94), CORAL.mat(Mat::Concrete)) } k.sb(vec3(0.0, 0.2, 0.0), vec3(0.34, 1.4, 0.34)) }
/// Bedside of the roof sleepers: an upturned crate with an alarm clock and a mug, slippers in front of it (front = -Z).
fn night_crate(k: &mut K) {
    for y in [0.07f32, 0.21, 0.35] { for q in [-1.0f32, 1.0] { k.b(vec3(0.0, y, q * 0.21), vec3(0.46, 0.115, 0.02), 0.004, TIMBER); k.b(vec3(q * 0.22, y, 0.0), vec3(0.02, 0.115, 0.4), 0.004, TIMBER) } } k.b(vec3(0.0, 0.43, 0.0), vec3(0.5, 0.03, 0.48), 0.006, TIMBER_D); k.sb(vec3(0.0, 0.22, 0.0), vec3(0.5, 0.45, 0.48));
    if k.lod == 2 { k.b(vec3(-0.06, 0.53, 0.0), vec3(0.15, 0.15, 0.06), 0.0, CORAL.mat(Mat::MetalPainted)); return }
    // the clock: round case, two bells, ten past six
    k.at(t(-0.06, 0.545, 0.03) * rx(-PI * 0.5), |k| { k.c(Vec3::ZERO, 0.082, 0.082, 0.06, 18, 0.008, CORAL.mat(Mat::MetalPainted)); k.c(vec3(0.0, 0.0605, 0.0), 0.068, 0.068, 0.004, 18, 0.0, PAPER) });
    for (a, l) in [(PI, 0.034f32), (-1.05, 0.05)] { let d = vec3(-a.sin(), a.cos(), 0.0); let c = vec3(-0.06, 0.545, -0.037); k.beam(c, c + d * l, 0.007, 0.004, 0.0, IRON) }
    for q in [-1.0f32, 1.0] { k.ball(vec3(-0.06 + q * 0.045, 0.637, 0.0), 0.028, 9, BRONZE); k.rod(vec3(-0.06 + q * 0.04, 0.49, 0.0), vec3(-0.06 + q * 0.065, 0.446, 0.0), 0.008, 5, IRON) }
    k.c(vec3(0.14, 0.445, -0.08), 0.036, 0.04, 0.095, 12, 0.006, TEAL);
    for (x, z, a) in [(-0.09f32, -0.46f32, 0.12f32), (0.08, -0.5, -0.2)] { k.at(t(x, 0.0, z) * ry(a), |k| { k.rb(vec3(0.0, 0.018, 0.0), vec3(0.1, 0.032, 0.27), 0.012, 2, PAPER); k.rb(vec3(0.0, 0.055, -0.065), vec3(0.112, 0.065, 0.13), 0.028, 3, CORAL.mat(Mat::Fabric)) }) }
}
/// Roof umbrella, 2.7 m across, in eight panels of two colours. Only the pole is solid.
fn sun_umbrella(k: &mut K) {
    k.c(Vec3::ZERO, 0.29, 0.26, 0.1, 14, 0.015, ST_D); k.c(vec3(0.0, 0.1, 0.0), 0.05, 0.05, 0.25, 8, 0.0, IRON); k.rod(vec3(0.0, 0.1, 0.0), vec3(0.0, 2.52, 0.0), 0.026, 8, TIMBER); k.ball(vec3(0.0, 2.54, 0.0), 0.045, 8, CORAL); k.sc(Vec3::ZERO, 0.06, 2.5);
    let n = if k.hi() { 4 } else { 1 }; for i in 0..8 { let (a0, da) = (i as f32 * TAU / 8.0, TAU / 8.0); let p = |u: f32, v: f32| { let a = a0 + u * da; let r = 0.03 + v * 1.32 * (1.0 - 0.055 * (u * PI).sin() * v); vec3(a.cos() * r, 2.5 - 0.52 * v * v.sqrt() - 0.04 * (u * PI).sin() * v, a.sin() * r) };
        let c = if i % 2 == 0 { CORAL.mat(Mat::Fabric) } else { PAPER }; k.put(two_sided(grid(&lin(0.0, 1.0, n), &lin(0.0, 1.0, n + 1), 60.0, &p)), c);
        if k.lod < 2 { k.rod(vec3(0.0, 1.98, 0.0), p(0.0, 0.62) - Vec3::Y * 0.02, 0.009, 4, TIMBER_D); let (a, b) = (p(0.0, 1.0), p(1.0, 1.0)); let m = p(0.5, 1.0); let d = Vec3::Y * 0.13; k.put(two_sided(hexa_card([a, m, m - d, a - d * 0.8])), c); k.put(two_sided(hexa_card([m, b, b - d * 0.8, m - d])), c) } }
}
/// One flat four-sided cloth.
fn hexa_card(p: [Vec3; 4]) -> MeshData { let mut m = MeshData::new(); let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::X); for q in p { m.verts.push(Vertex::new(q, n, vec2(q.x + q.z, -q.y))) } m.idx.extend([0, 1, 2, 0, 2, 3]); m }
/// Corner pavilion on the roof street, 10 x 10 m: a copper mansard you can walk through both ways.
fn pavilion(k: &mut K) {
    k.jit = 0.03; let (g, a, y1, ym) = (1.35f32, 4.55f32, 4.3f32, 3.0f32); let sl = 0.364f32; let at = |y: f32| a - y * sl; 
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let q = |e: f32, y: f32| [vec3(x * g, y, z * g), vec3(x * e, y, z * g), vec3(x * e, y, z * e), vec3(x * g, y, z * e)]; k.put(hexa(q(a, 0.0), q(at(ym), ym)), VERD); k.put(hexa(q(a + 0.12, 0.0), q(a + 0.08, 0.35)), ST); let m = (g + at(1.5)) * 0.5; k.sb(vec3(x * m, 1.5, z * m), vec3(at(1.5) - g, 3.0, at(1.5) - g));
        if k.lod < 2 { for (c, s) in [(vec3(x * (g + 0.005), 1.5, z * 2.5), vec3(0.05, 2.9, 2.2)), (vec3(x * 2.5, 1.5, z * (g + 0.005)), vec3(2.2, 2.9, 0.05))] { k.b(c, s, 0.0, s_wood()) } } }
    k.put(stump(Vec2::ZERO, Vec2::splat(at(ym)), ym, Vec2::splat(at(y1)), y1), VERD); k.b(vec3(0.0, y1 + 0.1, 0.0), vec3(at(y1) * 2.0 + 0.3, 0.24, at(y1) * 2.0 + 0.3), 0.04, ST); k.sb(vec3(0.0, (ym + y1) * 0.5, 0.0), vec3(6.4, y1 - ym, 6.4)); k.b(vec3(0.0, ym - 0.03, 0.0), vec3(2.8, 0.08, 2.8), 0.0, s_wood());
    if k.lod < 2 { let e = at(y1); for q in [-1.0f32, 1.0] { k.b(vec3(0.0, y1 + 0.72, q * e), vec3(e * 2.0, 0.06, 0.06), 0.0, IRON); k.b(vec3(q * e, y1 + 0.72, 0.0), vec3(0.06, 0.06, e * 2.0), 0.0, IRON) } if k.hi() { for i in 0..13 { let u = -e + 2.0 * e * i as f32 / 12.0; let h = if i % 2 == 0 { 0.85 } else { 0.55 }; for q in [-1.0f32, 1.0] { k.b(vec3(u, y1 + 0.2 + h * 0.5, q * e), vec3(0.05, h, 0.05), 0.0, IRON); k.b(vec3(q * e, y1 + 0.2 + h * 0.5, u), vec3(0.05, h, 0.05), 0.0, IRON) } } } }
    for r in 0..4 { k.at(ry(r as f32 * PI * 0.5), |k| {
        // standing seams
        if k.hi() { for i in 0..5 { let x = 1.9 + i as f32 * 0.52; for q in [-1.0f32, 1.0] { let y0 = 0.35; let yt = ((a - x) / sl).clamp(0.5, y1); k.beam(vec3(q * x, y0, -at(y0) - 0.02), vec3(q * x, yt, -at(yt) - 0.02), 0.05, 0.05, 0.0, VERD_D) } } for i in 0..3 { let x = -0.6 + 0.6 * i as f32; k.beam(vec3(x, 3.75, -at(3.75) - 0.02), vec3(x, y1, -at(y1) - 0.02), 0.05, 0.05, 0.0, VERD_D) } }
        // portal: stone jambs, clipped pediment, copper hood
        let z = -a + 0.25; for q in [-1.0f32, 1.0] { k.b(vec3(q * (g + 0.24), 1.45, z + 0.35), vec3(0.48, 2.9, 1.5), 0.03, ST) } let p = [vec2(-1.9, 0.0), vec2(1.9, 0.0), vec2(1.9, 0.4), vec2(1.1, 0.95), vec2(-1.1, 0.95), vec2(-1.9, 0.4)]; k.ex(&p, 1.6, 0.04, t4(0.0, 2.72, z + 0.4), ST); k.b(vec3(0.0, 3.7, z + 0.62), vec3(2.3, 0.09, 1.5), 0.0, VERD_D); if k.lod < 2 { k.mark(vec3(0.0, 3.17, z - 0.41), 0.5, 0.05, CORAL) } }) }
    k.rod(vec3(0.0, y1, 0.0), vec3(0.0, y1 + 4.2, 0.0), 0.06, 8, IRON); k.put(two_sided(grid(&lin(0.0, 1.7, 5), &lin(0.0, 1.0, 2), 60.0, |u, v| vec3(0.06 + u, y1 + 3.0 + v * (1.0 - u * 0.12), 0.12 * (u * 3.4).sin()))), CORAL.mat(Mat::Fabric)); k.sc(vec3(0.0, y1, 0.0), 0.06, 4.0);
}
fn s_wood() -> S { s(Mat::WoodPainted, 0xD9C7A2) }
/// Retaining wall where a street climbs past a level one: 10 m long, upper ground at y = 4, face toward -Z.
fn terrace(k: &mut K) {
    k.jit = 0.03; k.b(vec3(0.0, 1.7, 0.0), vec3(10.0, 4.6, 0.6), 0.0, ASH.k(0.94)); k.b(vec3(0.0, 0.1, -0.36), vec3(10.0, 0.9, 0.2), 0.04, ST_D); k.b(vec3(0.0, 4.02, -0.06), vec3(10.0, 0.26, 0.86), 0.05, ST); k.sb(vec3(0.0, 1.8, 0.0), vec3(10.0, 4.7, 0.62));
    for i in 0..5 { let x = -5.0 + 2.5 * i as f32; if k.lod < 2 { k.b(vec3(x + 0.25, 2.0, -0.36), vec3(0.5, 4.0, 0.16), 0.03, ST) } if i < 4 { let x = x + 1.5; let r = [vec2(-0.75, 0.0), vec2(0.75, 0.0), vec2(0.75, 1.9), vec2(0.4, 2.3), vec2(-0.4, 2.3), vec2(-0.75, 1.9)]; if k.lod < 2 { k.ex(&r, 0.04, 0.0, t4(x, 0.75, -0.31), ST_D.k(0.72)); if i % 2 == 1 { k.board(vec3(x, 1.9, -0.35), 1.0, 1.35, 0.02, [CORAL, TEAL, AMBER][i as usize % 3].mat(Mat::Fabric), Some(PAPER)); tram_sign(k, vec3(x, 1.95, -0.37), 0.8, CREAM, IRON) } } } }
    k.b(vec3(0.0, 5.08, 0.0), vec3(10.0, 0.16, 0.42), 0.03, ST); if k.lod == 2 { k.b(vec3(0.0, 4.6, 0.0), vec3(10.0, 0.9, 0.2), 0.0, ST_D) } else { for i in 0..10 { let x = -4.75 + i as f32 * 1.055; k.b(vec3(x, 4.57, 0.0), vec3(if i % 3 == 0 { 0.5 } else { 0.24 }, 0.88, 0.28), 0.02, ST) } } k.sb(vec3(0.0, 4.6, 0.0), vec3(10.0, 1.1, 0.4));
}
/// Steps that die into a climbing street: 10 m wide, top at y = 4, eight treads down toward -Z.
fn steps(k: &mut K) { k.jit = 0.05; for i in 0..9 { let y = 4.0 - 0.25 * i as f32; let n = if k.lod == 0 { 4 } else { 1 }; for j in 0..n { let w = 10.0 / n as f32; k.b(vec3(-5.0 + (j as f32 + 0.5) * w, y - 1.2, -0.17 - 0.36 * i as f32), vec3(w - 0.01, 2.4, 0.38), 0.02, ST_D) } } k.sramp(vec3(0.0, 4.0, 0.0), vec3(0.0, 1.75, -3.24), 10.0, 2.4); for x in [-4.86f32, 4.86] { for (i, top) in [4.42f32, 3.62, 2.82].into_iter().enumerate() { let c = vec3(x, top - 1.1, -0.56 - 1.12 * i as f32); k.b(c, vec3(0.3, 2.2, 1.12), 0.02, ST); if k.lod < 2 { k.b(c + Vec3::Y * 1.1, vec3(0.4, 0.1, 1.2), 0.02, ST_D) } k.sb(c + Vec3::Y * 0.03, vec3(0.34, 2.24, 1.14)) } } for x in [-3.0f32, 3.0] { k.rod(vec3(x, 4.95, 0.0), vec3(x, 2.9, -2.95), 0.03, 8, IRON); for i in 0..3 { let u = i as f32 / 2.0; k.rod(vec3(x, 3.7 - 2.0 * u, -0.05 - 2.85 * u), vec3(x, 4.92 - 2.0 * u, -0.05 - 2.85 * u), 0.025, 6, IRON) } } }
/// Tram seen from the front, as a pictogram: 5 wide, 6 high, facing -Z.
fn tram_sign(k: &mut K, c: Vec3, h: f32, p: S, hole: S) { let u = h / 6.0; let z = c.z; k.ex(&[vec2(-2.0, 0.6), vec2(2.0, 0.6), vec2(2.0, 4.6), vec2(1.3, 5.4), vec2(-1.3, 5.4), vec2(-2.0, 4.6)].map(|v| v * u - vec2(0.0, h * 0.5)), 0.03, 0.0, t(c.x, c.y, z), p); for q in [-1.0f32, 1.0] { k.b(c + vec3(q * 0.85 * u, 0.6 * u, -0.02), vec3(1.4 * u, 1.5 * u, 0.02), 0.0, hole); k.b(c + vec3(q * 1.1 * u, -2.6 * u, 0.0), vec3(0.7 * u, 0.7 * u, 0.03), 0.0, p) } k.b(c + vec3(0.0, -1.2 * u, -0.02), vec3(0.8 * u, 0.5 * u, 0.02), 0.0, hole); k.b(c + vec3(0.0, 2.9 * u, 0.0), vec3(2.2 * u, 0.25 * u, 0.03), 0.0, p) }
/// Station clock: eight-sided, a tram under it. Hangs in front of a wall face at z = 0, centre of the dial at y = 0.
fn clock(k: &mut K) {
    let oct = |r: f32| (0..8).map(|i| { let a = (i as f32 + 0.5) * TAU / 8.0; vec2(a.cos() * r, a.sin() * r) }).collect::<Vec<_>>(); k.ex(&oct(1.75), 0.5, 0.05, t(0.0, 0.0, -0.3), VERD); k.ex(&oct(1.48), 0.1, 0.02, t(0.0, 0.0, -0.58), IRON); k.ex(&oct(1.36), 0.06, 0.0, t(0.0, 0.0, -0.63), s(Mat::Emissive, 0xF7EBCF).glow(20));
    if k.lod < 2 { for i in 0..12 { let a = i as f32 * TAU / 12.0; let l = if i % 3 == 0 { 0.3 } else { 0.16 }; k.br(vec3(a.sin() * 1.08, a.cos() * 1.08, -0.67), vec3(0.08, l, 0.02), 0.0, Quat::from_rotation_z(-a), IRON) } } for (a, l, w) in [(-1.0f32, 0.72f32, 0.13f32), (2.4, 1.0, 0.09)] { k.br(vec3(a.sin() * l * 0.42, a.cos() * l * 0.42, -0.69), vec3(w, l, 0.03), 0.0, Quat::from_rotation_z(-a), IRON) }
    k.ex(&[vec2(-2.1, -0.4), vec2(2.1, -0.4), vec2(2.1, 0.1), vec2(1.3, 0.65), vec2(-1.3, 0.65), vec2(-2.1, 0.1)], 0.4, 0.04, t(0.0, 1.75, -0.24), ST); k.board(vec3(0.0, -2.75, -0.3), 1.7, 1.7, 0.12, IRON, Some(CREAM)); tram_sign(k, vec3(0.0, -2.75, -0.38), 1.25, CREAM, IRON); for q in [-0.6f32, 0.6] { k.b(vec3(q, -1.75, -0.28), vec3(0.08, 0.6, 0.08), 0.0, IRON) }
}
/// Builders' hoarding, 5 m long, 3.2 m high: boards, a painted survey of the house to come, props behind (+Z).
fn hoarding(k: &mut K) {
    k.jit = 0.07; let n = if k.lod == 0 { 16 } else { 4 }; for i in 0..n { let w = 5.0 / n as f32; let h = 3.0 + if i % 4 == 3 { 0.12 } else { 0.0 }; k.b(vec3(-2.5 + (i as f32 + 0.5) * w, h * 0.5 - 0.1, 0.0), vec3(w - 0.012, h + 0.2, 0.05), 0.0, s(Mat::WoodPainted, 0x3F8F88)) } k.b(vec3(0.0, 3.16, 0.0), vec3(5.0, 0.1, 0.16), 0.02, CREAM); k.b(vec3(0.0, 0.16, 0.0), vec3(5.0, 0.32, 0.12), 0.0, CORAL.mat(Mat::WoodPainted));
    if k.lod < 2 { let (p, pl) = (PAPER.mat(Mat::Plaster), |c: S| c.mat(Mat::Plaster));
        for q in [-1.0f32, 1.0] { k.b(vec3(q * 2.42, 1.4, 0.0), vec3(0.12, 3.3, 0.2), 0.0, TIMBER); k.b(vec3(q * 2.35, 0.1, 0.0), vec3(0.3, 0.26, 0.62), 0.0, CONC_D) }
        // one side: the house that is coming
        let z = -0.045; k.b(vec3(-0.3, 1.75, z), vec3(3.2, 2.0, 0.03), 0.0, p); let l = s(Mat::Plaster, 0xB8674F); for i in 0..4 { let x = -1.5 + 0.8 * i as f32; k.b(vec3(x, 1.5, z - 0.02), vec3(0.68, 0.9, 0.02), 0.0, l.k(0.94 + 0.05 * i as f32)); for q in 0..4 { k.b(vec3(x - 0.17 + 0.34 * (q % 2) as f32, 1.33 + 0.36 * (q / 2) as f32, z - 0.035), vec3(0.16, 0.22, 0.02), 0.0, p) } } k.b(vec3(-0.3, 2.02, z - 0.02), vec3(3.1, 0.14, 0.03), 0.0, pl(CORAL)); k.b(vec3(-0.3, 1.0, z - 0.02), vec3(3.1, 0.12, 0.03), 0.0, pl(VERD)); k.mark(vec3(1.95, 1.9, -0.03), 0.8, 0.02, CREAM);
        // other side: the whole board is the evening over the Four Stakes
        k.at(ry(PI), |k| { let z = -0.045; k.b(vec3(0.0, 1.72, z), vec3(4.3, 2.3, 0.03), 0.0, s(Mat::Plaster, 0xF0B45E)); k.ex(&[vec2(0.55, 1.5), vec2(1.65, 1.5), vec2(1.65, 2.1), vec2(1.35, 2.4), vec2(0.55, 2.4)], 0.02, 0.0, t(0.0, 0.0, z - 0.02), s(Mat::Plaster, 0xFBE7B4));
            for (x, h, up) in [(-1.7f32, 1.1f32, 1.0f32), (-1.0, 1.75, -1.0), (0.0, 0.85, 1.0), (0.7, 1.45, -1.0)] { let (a, b) = if up > 0.0 { (h - 0.3, h) } else { (h, h - 0.3) }; k.ex(&[vec2(x - 0.17, 0.62), vec2(x + 0.17, 0.62), vec2(x + 0.17, 0.62 + b), vec2(x - 0.17, 0.62 + a)], 0.02, 0.0, t(0.0, 0.0, z - 0.035), s(Mat::Plaster, 0x35406B)) } k.b(vec3(-0.3, 1.32, z - 0.055), vec3(3.4, 0.1, 0.02), 0.0, pl(CORAL)); k.b(vec3(0.0, 0.68, z - 0.055), vec3(4.3, 0.16, 0.02), 0.0, pl(TEAL)) }) }
    k.sb(vec3(0.0, 1.5, 0.0), vec3(5.0, 3.4, 0.12));
}
/// Ten metres of tram street, 12 m wide, along X; double track, overhead wire. y = 0 is the setts.
/// `end`: the grade breaks at the west (-1) or east (+1) end of this piece and gains `turn` there; surface and rails follow a curve over the last metre instead of a corner.
fn street_sect(k: &mut K, slope: f32, end: f32, turn: f32) {
    k.jit = 0.008; let sh = Mat4::from_cols(vec4(1.0, slope, 0.0, 0.0), Vec4::Y, Vec4::Z, Vec4::W); k.at(sh, |k| {
        let slab = |k: &mut K, z0: f32, z1: f32, n: usize, p: S, dy: f32| { let w = 10.0 / n as f32; for i in 0..n { let x = -5.0 + (i as f32 + 0.5) * w; k.b(vec3(x, -0.15 + dy, (z0 + z1) * 0.5), vec3(w, 0.3, z1 - z0), 0.0, p) } }; let n = if k.lod == 0 { 20 } else if k.lod == 1 { 5 } else { 1 };
        let rail = s(Mat::MetalPainted, 0x8B9499); let gr = s(Mat::Rubber, 0x4A4946); let mut e = vec![-6.0f32]; for z in [-2.2f32, -0.95, 0.95, 2.2] { e.push(z - 0.1); e.push(z + 0.1) } e.push(6.0);
        for (i, w) in e.windows(2).enumerate() { if i % 2 == 0 { slab(k, w[0], w[1], n, SETT, 0.0) } else { let z = (w[0] + w[1]) * 0.5; let m = if end != 0.0 { n } else { 1 }; let w = 10.0 / m as f32; for i in 0..m { let x = -5.0 + (i as f32 + 0.5) * w; k.b(vec3(x, -0.17, z), vec3(w, 0.3, 0.2), 0.0, gr); k.b(vec3(x, -0.08, z - 0.03 * z.signum() * if z.abs() > 1.5 { -1.0 } else { 1.0 }), vec3(w, 0.15, 0.075), 0.0, rail) } } }
        if k.hi() { manhole(k, vec3(-2.8, 0.0, 4.4)); for i in 0..5 { k.b(vec3(3.4 + i as f32 * 0.09, -0.004, 5.7), vec3(0.045, 0.02, 0.4), 0.0, BLACK) } }
        if k.lod < 2 { for z in [-1.58f32, 1.58] { k.b(vec3(0.0, 6.0, z), vec3(10.0, 0.02, 0.02), 0.0, IRON) } } });
    // one pattern for the whole street, seven repeats in ten metres: no strip and no joint cuts a stone, and a stone is a hand and a half long
    for v in &mut k.m.verts { if v.mat == Mat::StoneBlock as u8 && v.n().y > 0.7 { v.uv = [v.pos[0] * 0.7, v.pos[2] * 0.7] } }
    if end != 0.0 && k.lod < 2 { for v in &mut k.m.verts { let d = (5.0 - v.pos[0] * end).max(0.0); if d < 1.0 && v.pos[1] < 3.0 { v.pos[1] += turn * (1.0 - d) * (1.0 - d) * 0.25 } } }
    if slope == 0.0 { k.sb(vec3(0.0, -0.15, 0.0), vec3(10.0, 0.3, 12.0)) } else { k.at(ry(PI * 0.5), |k| k.sramp(vec3(0.0, -5.0 * slope, -5.0), vec3(0.0, 5.0 * slope, 5.0), 12.0, 0.3)) }
}
fn street(k: &mut K) { street_sect(k, 0.0, 0.0, 0.0) }
fn street_foot0(k: &mut K) { street_sect(k, 0.0, 1.0, 0.2) }
fn street_foot1(k: &mut K) { street_sect(k, 0.2, -1.0, 0.2) }
fn street_crest0(k: &mut K) { street_sect(k, 0.2, 1.0, -0.2) }
fn street_crest1(k: &mut K) { street_sect(k, 0.0, -1.0, -0.2) }
/// Cast-iron cover in a stone collar: rings, eight ribs, a hub and two lifting holes, proud of the plate or sunk into it.
fn manhole(k: &mut K, c: Vec3) {
    let ir = s(Mat::MetalBare, 0x6E6A66); k.c(c + Vec3::Y * -0.03, 0.5, 0.5, 0.036, 20, 0.0, ST_D.k(0.8)); k.c(c + Vec3::Y * -0.02, 0.4, 0.4, 0.03, 20, 0.0, ir.k(0.62)); k.ring(c + Vec3::Y * 0.012, 0.385, 0.018, 20, ir); k.ring(c + Vec3::Y * 0.012, 0.2, 0.012, 16, ir);
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; k.br(c + vec3(a.sin() * 0.29, 0.014, a.cos() * 0.29), vec3(0.03, 0.02, 0.15), 0.0, Quat::from_rotation_y(a), ir) } k.c(c + Vec3::Y * 0.005, 0.07, 0.06, 0.02, 8, 0.0, ir); for q in [-1.0f32, 1.0] { k.b(c + vec3(q * 0.13, 0.012, 0.0), vec3(0.05, 0.006, 0.022), 0.0, BLACK) }
}
fn street_up(k: &mut K) { street_sect(k, 0.2, 0.0, 0.0) }
/// Hall floor, 5 x 5 m: pale and rose tiles in a stone frame. Lies 2 cm proud of the floor it covers, no collider.
fn flags(k: &mut K) {
    let (a, b) = (FLAG.k(0.93), s(Mat::Concrete, 0xBE9C82)); if k.lod > 1 { k.b(vec3(0.0, -0.01, 0.0), vec3(5.0, 0.06, 5.0), 0.0, FLAG.k(0.9)); return } let n = if k.lod == 0 { 4 } else { 2 }; let w = 4.6 / n as f32;
    for q in [-1.0f32, 1.0] { k.b(vec3(q * 2.4, -0.01, 0.0), vec3(0.2, 0.06, 5.0), 0.0, ST_D); k.b(vec3(0.0, -0.01, q * 2.4), vec3(4.6, 0.06, 0.2), 0.0, ST_D) }
    for i in 0..n { for j in 0..n { k.b(vec3(-2.3 + (i as f32 + 0.5) * w, -0.01, -2.3 + (j as f32 + 0.5) * w), vec3(w - 0.015, 0.06, w - 0.015), 0.0, if (i + j) % 2 == 0 { a } else { b }) } }
}
/// Five metres of flagged pavement, 4 m deep, kerb on the -Z side. y = 0 is the walking surface, the setts lie 8 cm lower.
fn pave_sect(k: &mut K, slope: f32) {
    k.jit = 0.07; let sh = Mat4::from_cols(vec4(1.0, slope, 0.0, 0.0), Vec4::Y, Vec4::Z, Vec4::W); k.at(sh, |k| { if k.lod < 2 { k.b(vec3(0.0, -0.17, 0.12), vec3(5.0, 0.3, 3.74), 0.0, FLAG.k(0.7)); for r in 0..3 { let n = 4; let z = -1.12 + r as f32 * 1.24; for i in 0..n { let off = if r % 2 == 1 { 0.5 } else { 0.0 }; let (mut a, mut b) = (-2.5 + (i as f32 - off) * 1.25, -2.5 + (i as f32 + 1.0 - off) * 1.25); a = a.max(-2.5); b = b.min(2.5); if off > 0.0 && i == n - 1 { b = 2.5 } k.b(vec3((a + b) * 0.5, -0.05, z), vec3(b - a - 0.02, 0.1, 1.22), 0.012, FLAG) } } } else { k.b(vec3(0.0, -0.16, 0.12), vec3(5.0, 0.32, 3.74), 0.0, FLAG) } for i in 0..if k.lod == 0 { 4 } else { 1 } { let w = if k.lod == 0 { 1.25 } else { 5.0 }; for z in if slope == 0.0 { [-1.87f32, -1.87] } else { [-1.87, 1.87] }.into_iter().take(if slope == 0.0 { 1 } else { 2 }) { k.b(vec3(-2.5 + (i as f32 + 0.5) * w, -0.15, z), vec3(w - 0.01, 0.31, 0.26), 0.025, SETT.k(1.12)) } } });
    if slope == 0.0 { k.sb(vec3(0.0, -0.2, 0.0), vec3(5.0, 0.4, 4.0)) } else { k.at(ry(PI * 0.5), |k| k.sramp(vec3(0.0, -2.5 * slope, -2.5), vec3(0.0, 2.5 * slope, 2.5), 4.0, 0.4)) }
}
fn pavement(k: &mut K) { pave_sect(k, 0.0) }
fn pavement_up(k: &mut K) { pave_sect(k, 0.2) }
/// Work lamp on three legs, 1.75 m high, its metal shade tipped towards -Z.
fn work_lamp(k: &mut K) {
    for i in 0..3 { let a = 0.52 + 2.094 * i as f32; let f = vec3(a.sin() * 0.42, 0.02, a.cos() * 0.42); k.rod(f, vec3(0.0, 0.95, 0.0), 0.018, 6, IRON); k.b(f, vec3(0.07, 0.04, 0.07), 0.01, CORAL) }
    k.rod(vec3(0.0, 0.7, 0.0), vec3(0.0, 1.6, 0.0), 0.022, 8, IRON); k.cone(vec3(0.0, 0.93, 0.0), vec3(0.0, 1.0, 0.0), 0.05, 0.05, 8, CORAL); k.rod(vec3(-0.2, 1.6, 0.0), vec3(0.2, 1.6, 0.0), 0.016, 6, IRON);
    k.at(t(0.0, 1.62, -0.02) * rx(-0.35), |k| { k.cone(vec3(0.0, 0.0, 0.12), vec3(0.0, 0.0, -0.12), 0.09, 0.21, 14, VERD_D); k.cone(vec3(0.0, 0.0, -0.115), vec3(0.0, 0.0, -0.125), 0.185, 0.185, 14, LAMP); k.rod(vec3(0.0, 0.0, 0.12), vec3(0.0, 0.0, 0.2), 0.04, 8, IRON) });
    k.pipe(&[vec3(0.0, 1.55, 0.18), vec3(0.03, 1.1, 0.16), vec3(0.05, 0.3, 0.2), vec3(0.1, 0.03, 0.5), vec3(0.3, 0.03, 0.75)], 0.12, 0.01, 5, IRON);
    k.sc(vec3(0.0, 0.0, 0.0), 0.2, 1.75);
}
/// Two poles 12.8 m apart carry the span wire over the tracks (wire at 6 m), a lamp on each. Three things, because the lens lets a slender thing go or stay as a whole: origin at the foot
/// of the pole, `q` = the side its lamp hangs out to. Two meshes and not one turned round: the slanted cap faces the same way on both.
fn tram_pole_n(k: &mut K) { tram_pole(k, -1.0) }
/// The tones of parts follow the order in which they are made: the south pole and the wire are made after the ones before them, which are thrown away, and look as they did when all was one mesh.
fn tram_pole_s(k: &mut K) { tram_pole(k, -1.0); k.m = MeshData::new(); k.shapes.clear(); tram_pole(k, 1.0) }
fn tram_pole(k: &mut K, q: f32) {
    let z = 0.0; k.c(vec3(0.0, -0.3, z), 0.2, 0.16, 0.9, 10, 0.03, IRON); k.cone(vec3(0.0, 0.5, z), vec3(0.0, 6.9, z), 0.1, 0.07, 10, IRON); k.bands(vec3(0.0, 1.5, z), vec3(0.0, 2.5, z), 0.105, 10); k.sc(vec3(0.0, 0.0, z), 0.16, 6.8); k.put(hexa([vec3(-0.07, 6.9, z - 0.07), vec3(0.07, 6.9, z - 0.07), vec3(0.07, 6.9, z + 0.07), vec3(-0.07, 6.9, z + 0.07)], [vec3(-0.07, 7.15, z - 0.07), vec3(0.07, 7.3, z - 0.07), vec3(0.07, 7.3, z + 0.07), vec3(-0.07, 7.15, z + 0.07)]), CORAL);
        k.pipe(&[vec3(0.0, 4.6, z), vec3(0.0, 5.2, z + q * 0.2), vec3(0.0, 5.3, z + q * 0.95)], 0.2, 0.035, 6, IRON); k.put(stump(vec2(0.0, z + q * 0.95), Vec2::splat(0.11), 4.75, Vec2::splat(0.2), 5.1), LAMP); k.put(stump(vec2(0.0, z + q * 0.95), Vec2::splat(0.25), 5.1, Vec2::splat(0.06), 5.28), VERD_D)
}
/// The span wire alone, its middle over the middle of the street.
fn tram_wire(k: &mut K) {
    tram_pole(k, -1.0); tram_pole(k, 1.0); k.m = MeshData::new(); k.shapes.clear();
    k.rod(vec3(0.0, 6.35, -6.4), vec3(0.0, 6.12, 0.0), 0.02, 5, IRON); k.rod(vec3(0.0, 6.12, 0.0), vec3(0.0, 6.35, 6.4), 0.02, 5, IRON); for z in [-1.58f32, 1.58] { k.b(vec3(0.0, 6.1, z), vec3(0.08, 0.16, 0.08), 0.0, CORAL) }
}
/// Tram 4: twelve metres, both doors open, clipped at every corner. Long axis X, so it can pitch with the hill.
fn tram(k: &mut K) {
    k.jit = 0.025; let (l, w) = (6.1f32, 1.25f32); let c = 0.75f32; let plan = |l: f32, w: f32| vec![vec2(-l, -w + c * 0.6), vec2(-l + c, -w), vec2(l - c, -w), vec2(l, -w + c * 0.6), vec2(l, w - c * 0.6), vec2(l - c, w), vec2(-l + c, w), vec2(-l, w - c * 0.6)]; let up = |y: f32| t4(0.0, y, 0.0) * rx(PI * 0.5);
    let body = s(Mat::MetalPainted, 0x4F9C8C); let cream = s(Mat::MetalPainted, 0xF0E4C8);
    k.ex(&plan(l - 0.1, w - 0.06), 0.2, 0.0, up(0.36), DARK); k.sb(vec3(0.0, 0.3, 0.0), vec3(12.0, 0.32, 2.4)); k.ex(&plan(l + 0.03, w + 0.02), 0.3, 0.06, up(3.04), cream); k.ex(&plan(l - 0.35, w - 0.18), 0.16, 0.05, up(3.26), VERD); k.sb(vec3(0.0, 3.1, 0.0), vec3(12.1, 0.42, 2.5)); if k.lod < 2 { k.b(vec3(0.0, 3.42, 0.0), vec3(7.5, 0.22, 1.1), 0.05, VERD_D); k.ex(&plan(l - 0.15, w - 0.12), 0.04, 0.0, up(0.475), s(Mat::WoodFloor, 0x9A6B42)) }
    // bogies, wheels, cowcatcher
    for x in [-3.7f32, 3.7] { k.b(vec3(x, 0.3, 0.0), vec3(2.5, 0.3, 2.2), 0.04, DARK.k(0.8)); for dx in [-0.8f32, 0.8] { for z in [-1.0f32, 1.0] { k.rod(vec3(x + dx, 0.23, z * 0.7), vec3(x + dx, 0.23, z * 1.08), 0.23, 14, s(Mat::MetalBare, 0x8E979C)); if k.hi() { k.b(vec3(x + dx, 0.24, z * 1.14), vec3(0.34, 0.2, 0.1), 0.03, AMBER) } } } }
    // side panels between doors: (from, to)
    for z in [-1.0f32, 1.0] { for (a, b) in [(-5.35f32, -3.35f32), (-2.05, 2.05), (3.35, 5.35)] { let (m, n) = ((a + b) * 0.5, b - a); k.b(vec3(m, 0.85, z * w), vec3(n, 0.9, 0.09), 0.02, body); k.b(vec3(m, 1.33, z * (w + 0.015)), vec3(n, 0.09, 0.12), 0.02, cream); if k.lod < 2 { k.b(vec3(m, 0.62, z * (w + 0.04)), vec3(n, 0.07, 0.05), 0.0, CORAL) } k.sb(vec3(m, 1.64, z * w), vec3(n, 2.5, 0.12));
            let q = (n / 1.0).round().max(1.0) as i32; for i in 0..=q { let x = a + n * i as f32 / q as f32; k.b(vec3(x, 2.13, z * w), vec3(0.1, 1.6, 0.09), 0.015, cream); } k.b(vec3(m, 2.1, z * w), vec3(n, 1.5, 0.02), 0.0, s(Mat::Glass, 0xA9CFD2)); k.b(vec3(m, 2.6, z * (w + 0.01)), vec3(n, 0.06, 0.09), 0.0, cream) }
        // open leaves slid behind the panels, step, grab rails
        for (x, d) in [(-2.7f32, 1.0f32), (2.7, -1.0)] { k.b(vec3(x + d * 1.15, 1.72, z * (w - 0.1)), vec3(1.15, 2.3, 0.05), 0.02, body.k(0.9)); if k.hi() { k.b(vec3(x + d * 1.15, 2.1, z * (w - 0.1)), vec3(0.8, 1.0, 0.07), 0.0, s(Mat::Plastic, 0x3B5866)); for q in [-0.6f32, 0.6] { k.rod(vec3(x + q, 0.6, z * (w + 0.09)), vec3(x + q, 2.4, z * (w + 0.09)), 0.02, 6, BRONZE) } } k.b(vec3(x, 0.22, z * (w + 0.12)), vec3(1.2, 0.06, 0.34), 0.01, DARK) } if k.lod < 2 { k.b(vec3(0.0, 2.9, z * (w + 0.03)), vec3(3.4, 0.3, 0.05), 0.0, IRON); k.at(if z < 0.0 { t4(0.0, 2.9, -w - 0.06) } else { t4(0.0, 2.9, w + 0.06) * ry(PI) }, |k| k.text(Vec3::ZERO, "4", 0.22, 0.01, CREAM)) } }
    // cabs: three facets each
    for e in [-1.0f32, 1.0] { k.at(ry(if e < 0.0 { PI * 0.5 } else { -PI * 0.5 }) * t4(0.0, 0.0, -l), |k| { let ww = (w - c * 0.6) * 2.0; k.b(vec3(0.0, 0.88, 0.02), vec3(ww, 0.96, 0.1), 0.02, body); k.b(vec3(0.0, 1.38, 0.0), vec3(ww + 0.06, 0.1, 0.14), 0.02, cream); k.b(vec3(0.0, 2.1, 0.04), vec3(ww, 1.45, 0.03), 0.0, s(Mat::Glass, 0xA9CFD2)); for q in [-1.0f32, 1.0] { k.b(vec3(q * ww * 0.5, 2.12, 0.02), vec3(0.11, 1.6, 0.11), 0.02, cream); let m = [vec3(q * ww * 0.5, 0.0, 0.0), vec3(q * w, 0.0, c)]; let mid = (m[0] + m[1]) * 0.5; let d = m[1] - m[0]; let y = Quat::from_rotation_y((-d.z).atan2(d.x)); k.br(mid + Vec3::Y * 0.88, vec3(d.length() + 0.04, 0.96, 0.1), 0.02, y, body); k.br(mid + Vec3::Y * 1.38, vec3(d.length() + 0.04, 0.1, 0.14), 0.0, y, cream); k.br(mid + Vec3::Y * 2.1, vec3(d.length(), 1.45, 0.03), 0.0, y, s(Mat::Glass, 0xA9CFD2)) }
            k.b(vec3(0.0, 0.5, -0.16), vec3(1.9, 0.2, 0.24), 0.05, CORAL); k.sb(vec3(0.0, 1.64, 0.06), vec3(2.0, 2.5, 0.24)); k.rod(vec3(0.0, 1.0, 0.0), vec3(0.0, 1.0, -0.14), 0.19, 14, BRONZE); k.rod(vec3(0.0, 1.0, -0.13), vec3(0.0, 1.0, -0.16), 0.15, 14, LAMP); k.board(vec3(0.0, 3.0, -0.1), 1.3, 0.36, 0.08, IRON, Some(cream)); k.text(vec3(0.0, 3.0, -0.15), "4", 0.26, 0.012, s(Mat::Emissive, 0xFFE2A8).glow(40)); if k.hi() { k.b(vec3(0.0, 1.55, 0.55), vec3(1.1, 0.9, 0.4), 0.05, s(Mat::WoodPainted, 0x7C4A38)); k.rod(vec3(0.2, 1.98, 0.5), vec3(0.2, 2.1, 0.5), 0.14, 10, BRONZE) } }) }
    // inside: slatted benches, poles, straps
    if k.lod < 2 { for z in [-1.0f32, 1.0] { k.b(vec3(0.0, 0.92, z * 0.92), vec3(3.8, 0.08, 0.5), 0.02, s(Mat::WoodPlanks, 0xC08A54)); k.b(vec3(0.0, 1.25, z * 1.14), vec3(3.8, 0.55, 0.06), 0.02, s(Mat::WoodPlanks, 0xC08A54)); k.b(vec3(0.0, 0.7, z * 1.0), vec3(3.6, 0.4, 0.24), 0.0, body.k(0.7)); if k.hi() { k.rod(vec3(-5.0, 2.55, z * 0.55), vec3(5.0, 2.55, z * 0.55), 0.02, 6, BRONZE); for i in 0..7 { let x = -1.8 + 0.6 * i as f32; k.b(vec3(x, 2.4, z * 0.55), vec3(0.03, 0.26, 0.02), 0.0, s(Mat::Leather, 0x6E4630)); k.b(vec3(x, 2.24, z * 0.55), vec3(0.16, 0.08, 0.03), 0.01, CREAM) } } } for x in [-2.0f32, 2.0] { k.rod(vec3(x, 0.45, 0.0), vec3(x, 2.9, 0.0), 0.025, 6, BRONZE) } }
    // benches with their backs, as one block: a seat alone is just low enough to step on, and on a slope that wedges a player in
    for z in [-1.0f32, 1.0] { k.sb(vec3(0.0, 0.99, z * 0.95), vec3(3.8, 1.08, 0.5)) }
    // bow collector reaching the wire
    if k.lod < 2 { for z in [-0.5f32, 0.5] { k.rod(vec3(0.6, 3.5, z), vec3(-0.7, 5.75, z * 0.9), 0.03, 6, IRON) } k.pipe(&[vec3(-0.7, 5.55, -0.8), vec3(-0.72, 5.86, -0.55), vec3(-0.72, 5.86, 0.55), vec3(-0.7, 5.55, 0.8)], 0.15, 0.035, 6, BRONZE); k.b(vec3(0.5, 3.6, 0.0), vec3(0.9, 0.16, 1.2), 0.03, DARK) }
}
/// Tall opening with louvres in a wall at z = -2.5: stone frame that stands out, dark inside, foot at y.
fn belfry(k: &mut K, y: f32, h: f32) {
    let z = -2.5f32; k.b(vec3(0.0, y + h * 0.5, z), vec3(1.7, h, 0.16), 0.0, s(Mat::Flat, 0x1C2433)); for q in [-1.0f32, 1.0] { k.b(vec3(q * 1.0, y + h * 0.5, z - 0.12), vec3(0.34, h + 0.2, 0.4), 0.02, ST) } k.b(vec3(0.0, y - 0.14, z - 0.18), vec3(2.6, 0.3, 0.54), 0.02, ST); k.ex(&[vec2(-1.3, 0.0), vec2(1.3, 0.0), vec2(1.3, 0.25), vec2(0.8, 0.7), vec2(-0.8, 0.7), vec2(-1.3, 0.25)], 0.46, 0.0, t4(0.0, y + h, z - 0.12), ST);
    let n = match k.lod { 0 => 8, 1 => 5, _ => 3 }; for i in 0..n { let u = (i as f32 + 0.5) / n as f32; k.br(vec3(0.0, y + h * u, z - 0.12), vec3(1.66, 0.09, h / n as f32 * 0.7), 0.0, Quat::from_rotation_x(0.9), VERD_D) }
}
const ROSE_BRICK: S = s(Mat::BrickPainted, 0xB8674F);
const DECK: S = s(Mat::WoodPlanks, 0xB98D5E);

/// Keep a platform's visible faces and collision at exactly the same heights.
fn block(k: &mut K, c: Vec3, size: Vec3, paint: S) {
    k.b(c, size, 0.0, paint);
    k.sb(c, size);
}

// One wall of one storey. Origin on the centreline, outward normal -Z.
// Side walls own the corners. The entrance and stairs fit the clear 4.2 m square.
fn stake_wall(k: &mut K, width: f32, height: f32, door: bool, louvre: bool) {
    let side = width == 5.0;
    if door {
        for x in [-1.45, 1.45] {
            block(k, vec3(x, 1.4, 0.), vec3(1.3, 2.8, 0.4), ROSE_BRICK);
            block(k, vec3(x.signum() * 0.98, 1.4, -0.26), vec3(0.36, 2.8, 0.4), ST);
        }
        block(k, vec3(0., 3.4, 0.), vec3(width, 1.2, 0.4), ROSE_BRICK);
        block(k, vec3(0., 3.1, -0.26), vec3(2.4, 0.6, 0.4), ST);
        k.mark(vec3(0., 3.1, -0.47), 0.45, 0.05, CORAL);
    } else {
        block(k, vec3(0., height * 0.5, 0.), vec3(width, height, 0.4), ROSE_BRICK);
    }
    if side {
        for x in [-1., 1.] {
            for j in 0..3 {
                let (w, d) = if j == 1 { (0.6, 1.) } else { (1., 0.6) };
                // Wrap the corner outside the stairwell, keeping the inside faces flush.
                let y = (j as f32 + 0.5) * height / 3.;
                let h = height / 3. - 0.08;
                k.b(vec3(x * (2.56 - w * 0.5), y, -0.03), vec3(w, h, 0.46), 0., ST);
                k.b(vec3(x * 2.33, y, d * 0.5 - 0.03), vec3(0.46, h, d - 0.46), 0., ST);
            }
        }
    }
    if louvre {
        k.at(t4(0., 0., 2.3), |k| belfry(k, 0.55, 2.55));
        k.sb(vec3(0., 0.41, -0.38), vec3(2.6, 0.3, 0.54));
    }
}

fn stake_cap(k: &mut K) {
    block(k, vec3(0., -0.2, 0.), vec3(5.5, 0.4, 5.5), ST);
    let rim = |o: f32, low, high| [vec3(-o, low, -o), vec3(o, low, -o), vec3(o, high, o), vec3(-o, high, o)];
    k.put(hexa(rim(2.5, -0.06, -0.06), rim(2.5, 0., 5.)), ROSE_BRICK);
    k.put(hexa(rim(2.68, -0.05, 4.95), rim(2.68, 0.3, 5.3)), VERD);
    k.sramp(vec3(0., 0.3, -2.68), vec3(0., 5.3, 2.68), 5.36, 0.4);
    // Fill beneath the copper so a breached wall exposes a solid gable.
    for j in 1..20 {
        let h = j as f32 * 0.25;
        k.sb(vec3(0., h * 0.5, h - 2.375), vec3(5., h, 0.25));
    }
    if k.hi() {
        for x in [-1.7, -0.85, 0., 0.85, 1.7] {
            k.beam(vec3(x, 0.34, -2.68), vec3(x, 5.34, 2.68), 0.07, 0.07, 0., VERD_D);
        }
    }
}

fn stake_flight(k: &mut K) {
    let a = vec3(0., 0., 1.06);
    let b = vec3(0., 2., -1.06);
    k.sramp(a, b, 1.04, 0.2);
    k.beam(a - Vec3::Y * 0.1, b - Vec3::Y * 0.1, 1.04, 0.16, 0., DECK);
    if k.hi() {
        for i in 0..7 {
            let p = a.lerp(b, (i as f32 + 0.5) / 7.);
            k.b(p + Vec3::Y * 0.02, vec3(1., 0.08, 0.3), 0., s(Mat::WoodRough, 0xC99A66));
        }
    }
    block(k, vec3(0., 1.9, -1.58), vec3(1.04, 0.2, 1.04), DECK);
}

fn rail(k: &mut K, len: f32) {
    for x in [-2.86, 2.86] {
        block(k, vec3(x, -0.9, 0.), vec3(0.3, 0.36, len), CORAL);
        k.b(vec3(x, 1., 0.), vec3(0.3, 0.3, len), 0.04, CORAL);
        k.sb(vec3(x, 0.575, 0.), vec3(0.3, 1.15, len));
        for j in 0..2 {
            let z = len * (j as f32 - 1.) * 0.5;
            let (a, b) = if j == 0 { (-0.8, 0.9) } else { (0.9, -0.8) };
            k.beam(vec3(x, a, z), vec3(x, b, z + len * 0.5), 0.12, 0.16, 0., CORAL);
            k.b(vec3(x, 0.05, z), vec3(0.2, 1.8, 0.14), 0., CORAL);
        }
    }
}

fn stake_deck(k: &mut K, len: f32) {
    block(k, vec3(0., -0.12, 0.), vec3(5.5, 0.24, len), DECK);
    rail(k, len);
}

fn stake_landing(k: &mut K) {
    // Last flight supplies the north-west corner. Leave headroom over the
    // final two flights and carry the walkway out to both deck edges.
    block(k, vec3(-0.72, -0.1, 0.72), vec3(3.56, 0.2, 3.56), DECK);
    block(k, vec3(1.78, -0.1, 1.25), vec3(1.44, 0.2, 2.5), DECK);
    block(k, vec3(0., -0.1, -2.3), vec3(5., 0.2, 0.4), DECK);
    rail(k, 5.);
}

fn stake_beam(k: &mut K, len: f32) {
    for x in [-0.5, 0.5] {
        block(k, vec3(x, 0., 0.), vec3(0.34, 0.5, len), IRON);
    }
    for q in [-1., 1.] {
        k.beam(vec3(0., -1.6, q * len * 0.49), vec3(0., -0.2, q * (len * 0.49 - 1.4)), 0.3, 0.24, 0., IRON);
    }
}
/// Roof tank on four legs, staves and hoops, WITHOUT a bottom: three of them get a floor slab from the town, the fourth hides something. You can stand under it.
fn tank(k: &mut K) {
    let (r, y0, y1) = (2.1f32, 3.35f32, 7.5f32); let st = IRON; let wood = s(Mat::WoodRough, 0xA9764C); let n = if k.lod == 0 { 20 } else { 10 };
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let (a, b) = (vec3(x * 1.75, 0.0, z * 1.75), vec3(x * 1.45, y0, z * 1.45)); k.beam(a, b, 0.18, 0.18, 0.0, st); k.b(a + Vec3::Y * 0.06, vec3(0.46, 0.12, 0.46), 0.0, CONC_D); k.sb(vec3(x * 1.6, y0 * 0.5, z * 1.6), vec3(0.4, y0, 0.4)) }
    if k.lod < 2 { for i in 0..4 { k.at(ry(i as f32 * PI * 0.5), |k| { k.beam(vec3(-1.6, 1.75, -1.6), vec3(1.6, 1.75, -1.6), 0.08, 0.1, 0.0, st); for q in [-1.0f32, 1.0] { k.beam(vec3(q * 1.6, 1.8, -1.6), vec3(0.0, 3.25, -1.48), 0.05, 0.05, 0.0, st) } k.b(vec3(0.0, y0 - 0.1, -1.47), vec3(3.3, 0.24, 0.16), 0.0, st) }) } }
    // staves, seen from both sides
    for i in 0..n { let a = (i as f32 + 0.5) / n as f32 * TAU; let w = TAU * r / n as f32 + 0.05; k.br(vec3(a.sin() * r, (y0 + y1) * 0.5, a.cos() * r), vec3(w, y1 - y0, 0.1), 0.0, Quat::from_rotation_y(a), wood.k([1.0, 0.92, 1.05, 0.88][i % 4])) }
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; k.sbr(vec3(a.sin() * r, (y0 + y1) * 0.5, a.cos() * r), vec3(1.75, y1 - y0, 0.14), Quat::from_rotation_y(a)) }
    if k.lod < 2 { for y in [y0 + 0.3, y0 + 1.25, y0 + 2.4, y1 - 0.35] { k.ring(vec3(0.0, y, 0.0), r + 0.07, 0.04, 20, st) } } else { k.ring(vec3(0.0, y1 - 0.35, 0.0), r + 0.07, 0.05, 12, st) }
    k.b(vec3(0.0, 7.32, 0.0), vec3(0.34, 0.24, 4.1), 0.0, st); k.sb(vec3(0.0, 7.32, 0.0), vec3(0.34, 0.24, 4.1));
    // the skirt: boards on the two windy sides, one of them loose
    for (yaw, l) in [(PI, 3.7f32), (PI * 0.5, 3.7)] { k.at(ry(yaw), |k| { let n = if k.lod == 0 { 12 } else { 3 }; let d = l / n as f32; for i in 0..n { let up = if n == 12 { 0.06 * ((i * 5 % 4) as f32) } else { 0.08 }; let q = Quat::from_rotation_z(if n == 12 && i == 8 { 0.09 } else { 0.0 }); k.br(vec3(-l * 0.5 + d * (i as f32 + 0.5), 0.86 + up * 0.5, -1.86), vec3(d - 0.015, 1.6 + up, 0.05), 0.0, q, s(Mat::WoodPlanks, 0xC4A57C).k([1.0, 0.92, 1.05][i % 3])) } for y in [0.4f32, 1.35] { k.b(vec3(0.0, y, -1.81), vec3(l, 0.12, 0.05), 0.0, TIMBER_D) } k.sb(vec3(0.0, 0.85, -1.85), vec3(l, 1.7, 0.12)) }) }
    // hat, hatch, the float on its chain and the board it runs along
    k.cone(vec3(0.0, y1, 0.0), vec3(0.0, y1 + 1.25, 0.0), r + 0.22, 0.16, 16, VERD); k.b(vec3(0.0, y1 + 1.34, 0.0), vec3(0.3, 0.3, 0.3), 0.0, CORAL); k.sc(vec3(0.0, y1 - 0.05, 0.0), r + 0.2, 0.3); k.sc(vec3(0.0, y1, 0.0), 1.5, 0.75);
    if k.lod < 2 { k.b(vec3(0.0, y0 + 2.2, -r - 0.11), vec3(0.42, 3.2, 0.06), 0.0, CREAM); if k.hi() { for i in 0..9 { k.b(vec3(-0.06, y0 + 0.9 + 0.32 * i as f32, -r - 0.15), vec3(if i % 4 == 0 { 0.26 } else { 0.14 }, 0.04, 0.02), 0.0, INK) } } k.b(vec3(0.1, y0 + 3.0, -r - 0.17), vec3(0.16, 0.22, 0.08), 0.0, CORAL); k.rod(vec3(r + 0.16, 0.0, 0.0), vec3(r + 0.16, y0 + 0.6, 0.0), 0.08, 8, VERD_D); k.rod(vec3(r + 0.16, y0 + 0.6, 0.0), vec3(r - 0.05, y0 + 0.6, 0.0), 0.08, 8, VERD_D) }
}
/// Half of the lamp crew's way over the tram street: steps up from the roof (+Z), then ten metres of planks to -Z on two trusses, a rail on one side only.
/// Origin: middle of the balustrade, roof level. Two halves make a bridge; pushed back 2 m they leave the gap somebody has chalked out and jumped.
fn gangway(k: &mut K) {
    let (h, w) = (1.2f32, 1.5f32); let pl = s(Mat::WoodPlanks, 0xC49A66); let chalk = s(Mat::Plaster, 0xFBF7EE); let ir = CORAL;
    for i in 0..5 { let u = (i as f32 + 0.5) / 5.0; k.b(vec3(0.0, h * u + 0.1, 2.7 - 2.4 * u), vec3(w, 0.07, 0.46), 0.0, pl.k(0.92)) } for q in [-0.7f32, 0.7] { k.beam(vec3(q, 0.05, 2.75), vec3(q, h - 0.02, 0.3), 0.07, 0.22, 0.0, TIMBER_D) } k.sramp(vec3(0.0, 0.0, 2.8), vec3(0.0, h, 0.25), w, 0.2);
    let n = match k.lod { 0 => 20, 1 => 8, _ => 1 }; let l = 10.3f32; for i in 0..n { let d = l / n as f32; k.b(vec3(0.0, h - 0.04, 0.3 - d * (i as f32 + 0.5)), vec3(w + if k.lod == 0 { 0.1 * ((i * 7 % 5) as f32 * 0.25) } else { 0.0 }, 0.08, d - if k.lod == 0 { 0.015 } else { 0.0 }), 0.0, pl.k([1.0, 0.94, 1.04, 0.9][i % 4])) } k.sb(vec3(0.0, h - 0.1, 0.3 - l * 0.5), vec3(w, 0.2, l));
    for q in [-0.6f32, 0.6] { k.b(vec3(q, h - 0.2, -4.7), vec3(0.12, 0.2, 10.4), 0.0, ir); if k.lod < 2 { k.beam(vec3(q, 0.75, -0.9), vec3(q, 0.35, -9.9), 0.1, 0.12, 0.0, ir); for i in 0..9 { let z = -0.9 - i as f32; let lo = |z: f32| 0.75 - 0.4 * (-z - 0.9) / 9.0; let (a, b) = if i % 2 == 0 { (lo(z), h - 0.24) } else { (h - 0.24, lo(z - 1.0)) }; k.beam(vec3(q, a, z), vec3(q, b, z - 1.0), 0.05, 0.05, 0.0, ir.k(0.92)) } } }
    // rail with the lamps the bridge is there for
    let x = 0.72; k.b(vec3(x, h + 1.0, -4.8), vec3(0.06, 0.06, 10.2), 0.0, AMBER); k.sb(vec3(x + 0.02, h + 0.5, -4.8), vec3(0.06, 1.0, 10.2)); if k.lod < 2 { for i in 0..6 { k.b(vec3(x, h + 0.5, -0.1 - 1.93 * i as f32), vec3(0.06, 1.0, 0.06), 0.0, AMBER) } k.b(vec3(x, h + 0.52, -4.8), vec3(0.03, 0.03, 10.0), 0.0, IRON); for z in [-3.0f32, -6.9] { k.beam(vec3(x, h + 0.1, z), vec3(x + 0.7, h - 0.05, z), 0.05, 0.05, 0.0, IRON); k.rod(vec3(x + 0.7, h - 0.1, z), vec3(x + 0.7, h - 0.5, z), 0.17, 8, LAMP); k.cone(vec3(x + 0.7, h - 0.12, z), vec3(x + 0.7, h + 0.08, z), 0.26, 0.05, 8, VERD) } }
    // the other rail: whole to the middle, then torn: a bar that hangs and a post that dangles over the street
    let x = -0.72; k.b(vec3(x, h + 1.0, -2.85), vec3(0.06, 0.06, 6.3), 0.0, AMBER); k.sb(vec3(x - 0.02, h + 0.5, -2.85), vec3(0.06, 1.0, 6.3)); if k.lod < 2 { for i in 0..4 { k.b(vec3(x, h + 0.5, -0.1 - 1.93 * i as f32), vec3(0.06, 1.0, 0.06), 0.0, AMBER) } k.b(vec3(x, h + 0.52, -2.85), vec3(0.03, 0.03, 6.1), 0.0, IRON); k.beam(vec3(x, h + 1.0, -5.95), vec3(x - 0.12, h + 0.24, -7.35), 0.06, 0.06, 0.0, AMBER); k.beam(vec3(x - 0.1, h + 0.02, -7.86), vec3(x - 0.24, h - 0.86, -8.02), 0.06, 0.06, 0.0, AMBER); k.b(vec3(x - 0.02, h + 0.05, -7.86), vec3(0.1, 0.16, 0.12), 0.0, IRON) }
    // the crew's net: from under the deck two metres out over the drop. One jump out of it reaches the planks again
    let (n0, n1, nw, ny) = (-6.3f32, -12.05f32, 1.65f32, 0.12f32); let rope = s(Mat::Fabric, 0xE9DDBE); let sag = |x: f32| ny - 0.16 * (1.0 - (x / nw) * (x / nw)); for z in [n0, -9.7] { k.beam(vec3(-nw - 0.12, ny + 0.04, z), vec3(nw + 0.12, ny + 0.04, z), 0.09, 0.09, 0.0, ir) } for q in [-1.0f32, 1.0] { k.beam(vec3(q * nw, ny + 0.02, n0), vec3(q * nw, ny + 0.02, n1), 0.06, 0.06, 0.0, CORAL); if k.lod < 2 { for z in [n0, -9.7] { k.beam(vec3(q * 0.6, h - 0.25, z), vec3(q * nw, ny + 0.08, z), 0.05, 0.05, 0.0, ir) } } }
    let (a, b) = match k.lod { 0 => (22, 11), 1 => (8, 4), _ => (0, 0) }; let th = if k.lod == 0 { 0.022 } else { 0.05 }; for i in 0..a { let z = n0 + (n1 - n0) * (i as f32 + 0.5) / a as f32; let p: Vec<Vec3> = (0..5).map(|j| { let x = -nw + nw * 0.5 * j as f32; vec3(x, sag(x), z) }).collect(); for q in p.windows(2) { k.beam(q[0], q[1], th, th, 0.0, rope) } } for i in 0..b { let x = -nw + 2.0 * nw * (i as f32 + 0.5) / b as f32; k.beam(vec3(x, sag(x), n0), vec3(x, sag(x), n1), th, th, 0.0, rope) } if k.lod == 2 { k.b(vec3(0.0, ny - 0.08, (n0 + n1) * 0.5), vec3(nw * 2.0, 0.02, n0 - n1), 0.0, rope) }
    k.sb(vec3(0.0, ny - 0.07, (n0 + n1) * 0.5), vec3(nw * 2.0, 0.1, n0 - n1));
    // its inner end is drawn up to the deck, so nobody walks out of the net under the planks and falls between net and house
    let up = h - 0.02; k.beam(vec3(-nw, up, n0), vec3(nw, up, n0), 0.05, 0.05, 0.0, CORAL); for q in [-1.0f32, 1.0] { k.beam(vec3(q * nw, ny, n0), vec3(q * nw, up, n0), 0.06, 0.06, 0.0, CORAL) } for i in 0..b { let x = -nw + 2.0 * nw * (i as f32 + 0.5) / b as f32; k.beam(vec3(x, sag(x), n0), vec3(x, up, n0), th, th, 0.0, rope) } if k.lod < 2 { for i in 1..4 { let y = lerp(ny, up, i as f32 * 0.25); k.beam(vec3(-nw, y, n0), vec3(nw, y, n0), th, th, 0.0, rope) } }
    k.sb(vec3(0.0, (ny + up) * 0.5, n0), vec3(nw * 2.0 + 0.06, up - ny + 0.04, 0.08));
    // chalk: a run-up line, a mark for every try, and a cross where the best one took off
    if k.lod < 2 { let y = h + 0.006; k.b(vec3(-0.04, y, -6.0), vec3(1.25, 0.012, 0.1), 0.0, chalk); k.b(vec3(-0.04, y, -9.75), vec3(1.25, 0.012, 0.12), 0.0, chalk); if k.hi() { for i in 0..7 { k.b(vec3(-0.6 + 0.13 * i as f32, y, -6.5 - 0.1 * (i % 3) as f32), vec3(0.035, 0.012, 0.34), 0.0, chalk) } k.br(vec3(-0.1, y, -6.55), vec3(0.95, 0.012, 0.035), 0.0, Quat::from_rotation_y(0.3), chalk) } for q in [-0.8f32, 0.8] { k.br(vec3(0.1, y, -9.2), vec3(0.06, 0.012, 0.6), 0.0, Quat::from_rotation_y(q), chalk) } }
}
/// Door of the strong-room. Origin on the hinge at the foot of `strongroom`; it belongs at (1.3, 0, -2.62) of the room. Yaw 0 is shut, a turn to negative yaw swings it outwards.
fn strongroom_door(k: &mut K) {
    let steel = s(Mat::MetalBare, 0xA9B4BA); k.at(t(0.0, 1.5, 0.0), |k| { let m = vec3(-1.3, 0.0, -0.1); k.rod(m + Vec3::Z * 0.22, m - Vec3::Z * 0.2, 1.22, 28, steel); k.rod(m - Vec3::Z * 0.2, m - Vec3::Z * 0.27, 1.0, 28, steel.k(0.86)); k.sb(m, vec3(2.3, 2.3, 0.44));
        if k.lod < 2 { k.at(t(m.x, m.y, m.z - 0.42) * rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.5, 0.05, 20, BRONZE)); for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.beam(m + vec3(0.0, 0.0, -0.42), m + vec3(a.cos() * 0.5, a.sin() * 0.5, -0.42), 0.06, 0.06, 0.0, BRONZE) } k.rod(m - Vec3::Z * 0.25, m - Vec3::Z * 0.48, 0.12, 10, BRONZE_D); for i in 0..12 { let a = (i as f32 + 0.5) / 12.0 * TAU; k.rod(m + vec3(a.cos() * 1.05, a.sin() * 1.05, 0.0), m + vec3(a.cos() * 1.31, a.sin() * 1.31, 0.0), 0.07, 8, CHROME) } }
        for y in [-0.7f32, 0.7] { k.rod(vec3(0.0, y - 0.22, -0.1), vec3(0.0, y + 0.22, -0.1), 0.13, 10, IRON); k.b(vec3(-0.35, y, -0.36), vec3(0.8, 0.26, 0.08), 0.0, IRON) } });
}
/// The bank's strong-room, delivered before the bank: a concrete box on the open site, its round door one hand open. You see in, you do not get in.
/// Six metres wide, front to -Z, standing on y = 0.
fn strongroom(k: &mut K) {
    let c = s(Mat::Concrete, 0xDCD2BE); let steel = s(Mat::MetalBare, 0xA9B4BA); let rose = s(Mat::BrickPainted, 0xB8674F); let wall = |k: &mut K, p: Vec3, z: Vec3| { k.b(p, z, 0.04, c); k.sb(p, z) };
    wall(k, vec3(0.0, 0.05, 0.0), vec3(6.4, 0.4, 5.4)); wall(k, vec3(0.0, 2.05, 2.25), vec3(6.0, 3.6, 0.5)); for q in [-1.0f32, 1.0] { wall(k, vec3(q * 2.75, 2.05, 0.0), vec3(0.5, 3.6, 4.0)); wall(k, vec3(q * 2.1, 2.05, -2.25), vec3(1.8, 3.6, 0.5)) } wall(k, vec3(0.0, 3.3, -2.25), vec3(2.4, 1.1, 0.5)); wall(k, vec3(0.0, 4.0, 0.0), vec3(6.3, 0.36, 5.3));
    // the round hole in the square one
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { k.ex(&if x * y > 0.0 { [vec2(x * 1.2, y * 1.2), vec2(x * 0.5, y * 1.2), vec2(x * 1.2, y * 0.5)] } else { [vec2(x * 1.2, y * 1.2), vec2(x * 1.2, y * 0.5), vec2(x * 0.5, y * 1.2)] }, 0.4, 0.0, t(0.0, 1.5, -2.2), c.k(0.94)) } k.at(t(0.0, 1.5, -2.52) * rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 1.26, 0.1, 28, BRONZE));
    k.sb(vec3(0.0, 1.85, 1.92), vec3(4.7, 3.2, 0.3)); k.sb(vec3(0.5, 0.62, 0.7), vec3(1.5, 0.75, 0.8));
    // inside: a wall of boxes, two of them open, bars on a trolley, the light left on
    if k.lod < 2 { let (nx, ny) = if k.hi() { (9, 6) } else { (3, 3) }; for i in 0..nx { for j in 0..ny { let (w, h) = (4.6 / nx as f32, 2.9 / ny as f32); k.b(vec3(-2.3 + w * (i as f32 + 0.5), 0.4 + h * (j as f32 + 0.5), 1.93), vec3(w - 0.03, h - 0.03, if (i * 5 + j * 3) % 11 == 4 { 0.34 } else { 0.12 }), 0.0, if (i + j) % 7 == 2 { BRONZE } else { steel.k(0.92) }) } } k.b(vec3(0.0, 3.74, 0.0), vec3(2.6, 0.08, 0.3), 0.0, LAMP); k.b(vec3(0.5, 0.75, 0.7), vec3(1.5, 0.08, 0.8), 0.0, INK); for i in 0..6 { k.b(vec3(0.05 + 0.3 * (i % 4) as f32, 0.87 + 0.15 * (i / 4) as f32, 0.7), vec3(0.24, 0.14, 0.6), 0.02, BRONZE) } }
    // the first courses of the bank that will stand round it
    for q in [-1.0f32, 1.0] { k.b(vec3(q * 4.3, 0.16, -2.25), vec3(2.6, 0.44, 0.42), 0.0, rose); k.b(vec3(q * 3.75, 0.5, -2.25), vec3(1.5, 0.26, 0.42), 0.0, rose.k(1.05)); k.sb(vec3(q * 4.3, 0.16, -2.25), vec3(2.6, 0.44, 0.42)); k.sb(vec3(q * 3.75, 0.5, -2.25), vec3(1.5, 0.26, 0.42)) } k.mark(vec3(0.0, 3.25, -2.53), 0.6, 0.05, CORAL);
}
/// Lever of the tower: a points lever in a drum, five notches, four of them worn bright. Origin on the floor under the axle; swings about X.
fn lever(k: &mut K) {
    k.at(t(-0.11, 0.0, 0.0) * rz(-PI * 0.5) * t(0.0, 0.0, 0.0), |k| k.c(Vec3::ZERO, 0.42, 0.42, 0.22, 24, 0.02, VERD_D)); k.b(vec3(0.0, 0.03, 0.0), vec3(0.6, 0.06, 1.0), 0.0, IRON); k.sb(vec3(0.0, 0.2, 0.0), vec3(0.3, 0.42, 0.84));
    let d = vec3(0.0, 0.906, -0.423); k.beam(Vec3::ZERO, d * 1.5, 0.07, 0.1, 0.0, s(Mat::MetalBare, 0x9AA3A8)); k.rod(d * 1.18, d * 1.56, 0.045, 8, CORAL); k.b(d * 0.62 + vec3(0.09, 0.0, 0.0), vec3(0.04, 0.44, 0.05), 0.0, IRON);
    for i in 0..5 { let a = -0.75 + 0.375 * i as f32; k.br(vec3(0.0, a.cos() * 0.43, -a.sin() * 0.43), vec3(0.24, 0.05, 0.07), 0.0, Quat::from_rotation_x(-a), if i == 4 { IRON } else { BRONZE }) }
}
/// Bell with yoke; origin on the axle, swings about Z.
fn bell(k: &mut K) {
    let p = [(1.62f32, -3.05f32), (1.66, -2.98), (1.6, -2.8), (1.36, -2.45), (1.16, -2.0), (1.02, -1.4), (0.94, -0.95), (0.8, -0.68), (0.45, -0.52), (0.0, -0.5)]; k.lathe(Vec3::ZERO, &p, 28, BRONZE); let q = [(0.0f32, -0.62f32), (0.7, -0.78), (0.9, -1.4), (1.04, -2.0), (1.25, -2.45), (1.62, -3.05)]; let prof: Vec<Vec2> = q.iter().map(|a| vec2(a.0, a.1)).collect(); let mut inner = lathe(&prof.iter().rev().copied().collect::<Vec<_>>(), k.segs(28)); for v in &mut inner.verts { let n = -v.n(); v.set_n(n) } for c in inner.idx.chunks_mut(3) { c.swap(1, 2) } k.put(inner, BRONZE_D);
    if k.lod < 2 { for (r, y) in [(1.5f32, -2.66f32), (1.0, -1.2), (0.96, -1.05)] { k.ring(vec3(0.0, y, 0.0), r, 0.045, 28, BRONZE_D) } k.mark(vec3(0.0, -1.75, -1.14), 0.5, 0.05, BRONZE_D); k.rod(vec3(0.0, -0.6, 0.0), vec3(0.0, -2.75, 0.0), 0.06, 8, IRON); k.ball(vec3(0.0, -2.8, 0.0), 0.26, 12, IRON) }
    k.b(vec3(0.0, -0.18, 0.0), vec3(0.7, 0.72, 2.3), 0.06, s(Mat::WoodRough, 0x8C6240)); k.b(vec3(0.0, 0.42, 0.0), vec3(0.5, 0.5, 1.4), 0.06, s(Mat::WoodRough, 0x8C6240)); if k.lod < 2 { for z in [-0.75f32, 0.75] { k.b(vec3(0.0, -0.1, z), vec3(0.78, 1.3, 0.12), 0.02, IRON) } k.rod(vec3(0.0, 0.0, -1.5), vec3(0.0, 0.0, 1.5), 0.09, 10, s(Mat::MetalBare, 0x9AA3A8)); }
}
fn bell_hung(k: &mut K) { bell(k); k.sc(vec3(0.0, -3.0, 0.0), 1.3, 2.6); k.sb(vec3(0.0, 0.2, 0.0), vec3(0.6, 0.94, 1.4)) }
/// Iron grate and guard at the foot of a street tree. The tree itself is `nature/oak_street_a` to `_c`, put in by r_city.rs.
fn tree_grate(k: &mut K) {
    k.b(vec3(0.0, 0.01, 0.0), vec3(1.7, 0.05, 1.7), 0.0, IRON);
    if k.lod < 2 { if k.hi() { for i in 0..9 { k.b(vec3(-0.72 + 0.18 * i as f32, 0.04, 0.0), vec3(0.05, 0.03, 1.5), 0.0, IRON.k(1.5)) } for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.rod(vec3(a.cos() * 0.34, 0.05, a.sin() * 0.34), vec3(a.cos() * 0.4, 1.5, a.sin() * 0.4), 0.014, 5, IRON) } } for y in [0.5f32, 1.5] { k.ring(vec3(0.0, y, 0.0), if y > 1.0 { 0.4 } else { 0.36 }, 0.018, 12, IRON) } }
}
/// Street tree cut to a box with one clipped edge, in its grate. Out of use since 24 Dec (ROUND_TREES in r_city.rs), kept to go back to.
fn tree_box(k: &mut K) { street_tree(k, false) }
/// The same tree two summers after the last cut: the box is still in it, but it bulges and shoots stand out of the top.
fn tree_grown(k: &mut K) { street_tree(k, true) }
fn street_tree(k: &mut K, grown: bool) {
    tree_grate(k);
    let bark = s(Mat::Bark, 0xA58C74); k.tube(&[vec3(0.0, -0.2, 0.0), vec3(0.03, 1.2, 0.02), vec3(-0.02, 2.4, 0.0), vec3(0.0, 3.4, 0.0)], &[0.17, 0.13, 0.12, 0.09], 9, bark); if k.lod < 2 { for a in 0..4 { let a = a as f32 * 1.6 + 0.4; k.cone(vec3(0.0, 2.2, 0.0), vec3(a.cos() * 0.9, 3.1, a.sin() * 0.9), 0.07, 0.04, 6, bark) } } k.sc(Vec3::ZERO, 0.2, 2.6);
    let (hx, y0, y1) = (1.25f32, 2.55f32, 5.0f32); k.put(stump(Vec2::ZERO, Vec2::splat(hx - 0.22), y0 + 0.18, Vec2::splat(hx - 0.16), y1 - 0.2), s(Mat::Flat, 0x3F6B34)); k.sb(vec3(0.0, 3.8, 0.0), vec3(2.2, 2.3, 2.2)); let mut m = MeshData::new(); let mut id = 0; let (n, sz) = match k.lod { 0 => (9, 0.44f32), 1 => (5, 0.72), _ => (1, 2.6) };
    for (f, nr) in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z, Vec3::Y, -Vec3::Y].iter().enumerate() { if f == 5 && k.lod == 2 { continue } let u = if nr.y.abs() > 0.5 { Vec3::X } else { Vec3::Y.cross(*nr) }; let v = nr.cross(u); for a in 0..n { for b in 0..n { id += 1; let g = |i: i32, s: i32| ((i as f32 + 0.5 + (h2(id, s) - 0.5) * 0.4) / n as f32 - 0.5) * 2.0; let p = vec3(0.0, (y0 + y1) * 0.5, 0.0) + *nr * if nr.y.abs() > 0.5 { (y1 - y0) * 0.5 - 0.08 } else { hx - 0.06 } + u * g(a, 1) * (hx - 0.3) + v * g(b, 2) * (hx - 0.32); let p = if grown { let c = vec3(0.0, (y0 + y1) * 0.5, 0.0); let d = p - c; let r = d.length().max(0.01); c + d * lerp(1.0, 1.62 / r, 0.62) + d / r * (h2(id, 9) - 0.35) * 0.42 } else { p }; let nn = (*nr + vec3(h2(id, 3) - 0.5, h2(id, 4) * 0.4, h2(id, 5) - 0.5) * 0.7).normalize(); let up = saturate((p.y - y0) / (y1 - y0)); let c = mix_rgb([72, 118, 50], [150, 192, 78], saturate(up * 0.65 + h2(id, 6) * 0.35)); leaf(&mut m, p, nn, h2(id, 7) * TAU, sz * (0.85 + 0.3 * h2(id, 8)), c, (40.0 + 50.0 * up) as u8, (150.0 + 95.0 * up) as u8) } } }
    if grown { let n = [9, 5, 3][k.lod.min(2) as usize]; for i in 0..n { let a = i as f32 * 2.4; let r = 0.25 + 0.8 * h2(i as i32, 21); let (x, z) = (a.cos() * r, a.sin() * r); let l = 0.7 + 0.8 * h2(i as i32, 22); let (p, q) = (vec3(x, 4.9, z), vec3(x * 1.35, 5.0 + l, z * 1.35)); if k.lod < 2 { k.cone(p, q, 0.025, 0.01, 4, bark) } let c = if k.lod == 0 { 5 } else { 2 }; for j in 0..c { id += 1; let u = (j as f32 + 0.6) / c as f32; let nn = vec3(h2(id, 3) - 0.5, 0.35, h2(id, 5) - 0.5).normalize(); leaf(&mut m, p.lerp(q, u), nn, h2(id, 7) * TAU, sz * 0.95, mix_rgb([112, 160, 62], [176, 208, 92], u), 110, 240) } } }
    k.raw(m);
}
fn leaf(m: &mut MeshData, c: Vec3, n: Vec3, roll: f32, sz: f32, col: [u8; 3], wind: u8, ao: u8) {
    let u = Quat::from_axis_angle(n, roll) * n.any_orthonormal_vector(); let v = n.cross(u); let o = m.verts.len() as u32; let lit = (n + Vec3::Y * 0.35).normalize();
    for (x, y) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { let mut q = Vertex::new(c + (u * x + v * y) * sz, (lit + (u * x + v * y) * 0.7).normalize(), vec2(x + 0.5, 0.5 - y)); q.mat = Mat::Leaves as u8; q.col = [col[0], col[1], col[2], ao]; q.wind = wind; m.verts.push(q) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3])
}
/// News kiosk: eight-sided, counter to the front, last edition in the racks.
fn kiosk(k: &mut K) {
    let r = 1.35f32; let side = r * 0.765; let ap = r * 0.924; k.at(ry(PI / 8.0), |k| { k.c(vec3(0.0, -0.05, 0.0), r + 0.12, r + 0.12, 0.2, 8, 0.03, ST); k.c(vec3(0.0, 2.45, 0.0), r + 0.3, r + 0.3, 0.16, 8, 0.03, CREAM); k.put(cyl(r + 0.26, 0.25, 0.75, 8, 0.0, 2).at(vec3(0.0, 2.6, 0.0)), VERD); k.c(vec3(0.0, 3.3, 0.0), 0.3, 0.22, 0.34, 8, 0.03, VERD_D) });
    k.around(8, |k, i| { let z = -ap; k.b(vec3(side * 0.5, 1.3, z), vec3(0.12, 2.4, 0.12), 0.02, TEAL); if i == 0 { k.b(vec3(0.0, 0.55, z), vec3(side, 0.95, 0.07), 0.02, TEAL); k.b(vec3(0.0, 1.06, z - 0.16), vec3(side + 0.1, 0.07, 0.5), 0.02, s(Mat::WoodPlanks, 0xC08A54)); k.b(vec3(-0.2, 1.17, z - 0.2), vec3(0.42, 0.16, 0.3), 0.01, PAPER); k.br(vec3(0.0, 2.35, z - 0.4), vec3(side + 0.1, 0.05, 0.9), 0.0, Quat::from_rotation_x(-0.25), CORAL.mat(Mat::Fabric)) } else { k.b(vec3(0.0, 1.25, z), vec3(side, 2.4, 0.07), 0.02, TEAL.k(0.95)); if i != 4 { for r in 0..if k.hi() { 3 } else { 1 } { let y = 0.75 + 0.55 * r as f32; k.b(vec3(0.0, y - 0.2, z - 0.08), vec3(side * 0.8, 0.04, 0.12), 0.0, BRONZE); for q in 0..2 { k.br(vec3(-0.2 + 0.4 * q as f32, y + 0.02, z - 0.08), vec3(0.34, 0.42, 0.03), 0.0, Quat::from_rotation_x(0.12), if (i + r + q) % 4 == 0 { CORAL.mat(Mat::Fabric) } else { PAPER }) } } } } });
    if k.lod < 2 { k.board(vec3(0.0, 2.75, -ap - 0.42), 1.5, 0.36, 0.06, IRON, Some(CREAM)); k.b(vec3(0.0, 2.75, -ap - 0.46), vec3(0.4, 0.24, 0.02), 0.0, PAPER); for y in [2.81f32, 2.75, 2.69] { k.b(vec3(0.0, y, -ap - 0.475), vec3(0.3, 0.02, 0.01), 0.0, IRON) } } k.sb(vec3(0.0, 1.3, 0.0), vec3(2.0, 2.7, 2.6)); k.sb(vec3(0.0, 1.3, 0.0), vec3(2.6, 2.7, 1.1));
}
/// News press, three decks high, the web still threaded. 9 m long (X), 3.4 m deep.
fn press(k: &mut K) {
    k.jit = 0.04; let fr = s(Mat::MetalPainted, 0x2F6F70); let units = [-3.0f32, 0.0, 3.0]; let inks = [s(Mat::Rubber, 0xE2A02E), s(Mat::Rubber, 0xDD5438), s(Mat::Rubber, 0x2B3C78)]; let hi = k.hi(); let near = k.lod < 2;
    k.b(vec3(0.0, 0.12, 0.0), vec3(9.4, 0.3, 3.5), 0.04, CONC_D); k.sb(vec3(0.0, 0.12, 0.0), vec3(9.4, 0.3, 3.5));
    for (n, x) in units.iter().enumerate() { let top = [6.2f32, 9.6, 7.6][n]; let ink = inks[n];
        // open frames: you look into the works
        for z in [-1.35f32, 1.35] { for q in [-0.95f32, 0.95] { k.b(vec3(x + q, top * 0.5 + 0.1, z), vec3(0.3, top - 0.2, 0.18), 0.0, fr) } k.b(vec3(*x, top - 0.1, z), vec3(2.3, 0.34, 0.24), 0.05, fr); if near { let mut y = 1.62; while y < top - 0.6 { k.b(vec3(*x, y, z), vec3(1.7, 0.13, 0.14), 0.0, fr.k(0.85)); y += 1.3 } } k.sb(vec3(*x, top * 0.5, z), vec3(2.2, top, 0.2)) }
        // cylinders: steel, and one in this unit's colour
        let mut y = 0.95; let mut i = 0; while y < top - 0.4 { let l = if near { 1.44 } else { 1.3 }; k.rod(vec3(x - 0.42, y, -l), vec3(x - 0.42, y, l), 0.42, if hi { 12 } else { 8 }, s(Mat::MetalBare, 0xB4BEC2)); k.rod(vec3(x + 0.42, y + 0.36, -l), vec3(x + 0.42, y + 0.36, l), 0.33, if hi { 10 } else { 6 }, if i % 2 == 0 { ink } else { s(Mat::MetalBare, 0xA7B1B5) }); y += 1.3; i += 1 }
        if near { // the great wheel on the aisle side, its pinion, and the ink trough on top
            let c = vec3(x - 0.1, 2.9, -1.52); k.rod(c, c - Vec3::Z * 0.14, 0.72, if hi { 20 } else { 10 }, BRONZE); k.rod(c - Vec3::Z * 0.1, c - Vec3::Z * 0.2, 0.5, if hi { 14 } else { 8 }, fr.k(0.8)); k.rod(c - Vec3::Z * 0.1, c - Vec3::Z * 0.28, 0.16, 8, BRONZE_D); if hi { for i in 0..16 { let a = i as f32 / 16.0 * TAU; k.br(c + vec3(a.cos() * 0.76, a.sin() * 0.76, -0.07), vec3(0.14, 0.12, 0.14), 0.0, Quat::from_rotation_z(a), BRONZE) } } let d = vec3(x + 0.72, 3.62, -1.52); k.rod(d, d - Vec3::Z * 0.14, 0.3, 10, BRONZE_D);
            k.b(vec3(*x, top + 0.22, 0.0), vec3(0.8, 0.34, 2.5), 0.0, fr.k(0.8)); k.b(vec3(*x, top + 0.38, 0.0), vec3(0.66, 0.06, 2.36), 0.0, ink) }
        k.sb(vec3(*x, top * 0.5, 0.0), vec3(1.7, top - 0.4, 2.6)) }
    // ink in cans on the plinth
    if near { for (i, (x, n)) in [(-1.6f32, 0usize), (-1.25, 1), (1.35, 1), (1.7, 2), (1.5, 0)].iter().enumerate() { let z = -1.52 + if i == 4 { 0.3 } else { 0.0 }; k.rod(vec3(*x, 0.27, z), vec3(*x, 0.62, z), 0.16, 8, GALV); k.rod(vec3(*x, 0.6, z), vec3(*x, 0.64, z), 0.13, 8, inks[*n]) } }
    // the paper: up through the units, over the rollers, and on to the next machine at 8.9 m, where two presses 15 m apart meet
    let web: [&[Vec2]; 3] = [&[vec2(-4.5, 0.75), vec2(-3.9, 1.5), vec2(-3.9, 5.6), vec2(-3.02, 6.7), vec2(-1.5, 7.9), vec2(-0.02, 10.1), vec2(1.25, 9.6), vec2(1.45, 6.4), vec2(1.75, 5.6), vec2(3.0, 8.15), vec2(4.35, 7.2), vec2(5.05, 5.4), vec2(5.05, 1.5)], &[vec2(-7.55, 8.9), vec2(-4.6, 8.9), vec2(-3.02, 6.95)], &[vec2(3.0, 8.35), vec2(4.6, 8.9), vec2(7.55, 8.9)]];
    for (n, w) in web.iter().enumerate() { for p in w.windows(2) { let (a, b) = (p[0], p[1]); k.beam(vec3(a.x, a.y, 0.0), vec3(b.x, b.y, 0.0), 2.1, 0.03, 0.0, PAPER); if near { page(k, a, b, n > 0 || a.x > -1.0) } } if near { for p in w[1..].iter() { k.rod(vec3(p.x, p.y, -1.3), vec3(p.x, p.y, 1.3), 0.08, 6, CHROME) } } }
    if near { for x in [-4.6f32, 4.6] { for z in [-1.25f32, 1.25] { k.beam(vec3(x - x.signum() * 1.0, [6.0, 7.4][(x > 0.0) as usize], z), vec3(x, 8.9, z), 0.14, 0.14, 0.0, fr) } } }
    // reel, folder, the stack of finished papers
    k.rod(vec3(-4.55, 0.95, -1.15), vec3(-4.55, 0.95, 1.15), 0.72, if hi { 20 } else { 10 }, PAPER); k.rod(vec3(-4.55, 0.95, -1.25), vec3(-4.55, 0.95, 1.25), 0.12, 8, BLACK); k.sb(vec3(-4.55, 0.85, 0.0), vec3(1.4, 1.5, 2.4)); k.b(vec3(4.75, 0.75, 0.0), vec3(1.2, 1.1, 2.3), 0.03, fr); for i in 0..4 { k.b(vec3(4.7 + 0.02 * i as f32, 1.36 + 0.09 * i as f32, 0.0), vec3(0.5, 0.08, 1.9), 0.0, PAPER) } k.sb(vec3(4.75, 0.95, 0.0), vec3(1.2, 1.8, 2.3));
    // gangway on the outside at the first deck, and under it the proofs hung up to dry: the same picture, one colour more on every sheet
    k.b(vec3(0.0, 4.0, -1.95), vec3(9.2, 0.08, 1.0), 0.0, s(Mat::MetalPanel, 0x7C8890)); k.sb(vec3(0.0, 3.96, -1.95), vec3(9.2, 0.16, 1.0)); if near { for x in [-4.5f32, -2.25, 0.0, 2.25, 4.5] { k.beam(vec3(x, 3.2, -1.45), vec3(x, 3.95, -2.35), 0.08, 0.08, 0.0, fr) }
        k.beam(vec3(-4.4, 3.72, -2.4), vec3(4.4, 3.72, -2.4), 0.03, 0.03, 0.0, INK); for i in 0..5 { let c = vec3(-3.4 + 1.7 * i as f32, 3.02, -2.4 + 0.03 * (i % 2) as f32); k.b(c, vec3(1.1, 1.4, 0.012), 0.0, PAPER); proof(k, c, i) } }
}
/// Print on a run of the web: a head bar, a picture and four columns every 1.6 m, on both sides of the paper.
fn page(k: &mut K, a: Vec2, b: Vec2, wet: bool) { let d = b - a; let l = d.length(); if !wet || l < 1.4 { return } let an = d.y.atan2(d.x); let n = (l / 1.6).round().max(1.0) as i32; let p = l / n as f32; k.at(t(a.x, a.y, 0.0) * rz(an), |k| for i in 0..n { let x = p * i as f32; let c = [s(Mat::Fabric, 0xDD6A4A), s(Mat::Fabric, 0x3E9A92), s(Mat::Fabric, 0xE0A63C)][(i % 3) as usize]; let ink = s(Mat::Fabric, 0x3A4468); k.b(vec3(x + 0.18, 0.0, 0.0), vec3(0.14, 0.044, 1.8), 0.0, ink); k.b(vec3(x + 0.62, 0.0, -0.4), vec3(0.6, 0.044, 1.0), 0.0, c); if k.lod == 0 { k.b(vec3(x + 0.62, 0.0, 0.54), vec3(0.6, 0.04, 0.46), 0.0, s(Mat::Fabric, 0x8C8A92)); /* the five bells */ for b in 0..5 { let z = -0.78 + 0.19 * b as f32; k.b(vec3(x + 0.6, 0.0, z), vec3(0.2, 0.05, 0.09), 0.0, ink); k.b(vec3(x + 0.72, 0.0, z), vec3(0.05, 0.05, 0.15), 0.0, ink) } if p > 1.3 { for z in [-0.68f32, -0.23, 0.22, 0.68] { k.b(vec3(x + 1.16, 0.0, z), vec3(0.3, 0.04, 0.3), 0.0, s(Mat::Fabric, 0x8C8A92)) } } } }) }
/// Proof number i: sun, then the rail, the stakes, the ground.
fn proof(k: &mut K, c: Vec3, i: i32) { let f = |x: u32| s(Mat::Fabric, x); k.b(c + vec3(0.0, 0.12, 0.0), vec3(0.9, 0.9, 0.02), 0.0, f(0xF0BC58)); if i > 0 { k.b(c + vec3(0.0, 0.1, 0.0), vec3(0.9, 0.08, 0.05), 0.0, f(0xDD5438)) } if i > 1 { for n in 0..if i > 3 { 5 } else { 4 } { let x = -0.36 + 0.18 * n as f32; let col = f(if n == 4 { 0xDD5438 } else { 0x2B3C78 }); k.b(c + vec3(x, 0.0, 0.0), vec3(0.03, 0.14, 0.036), 0.0, col); k.b(c + vec3(x, -0.1, 0.0), vec3(0.09, 0.14, 0.038), 0.0, col); k.b(c + vec3(x, -0.18, 0.0), vec3(0.15, 0.05, 0.04), 0.0, col) } } if i > 2 { k.b(c + vec3(0.0, -0.27, 0.0), vec3(0.9, 0.14, 0.042), 0.0, f(0x2F8F88)) } if i > 3 { for y in [-0.45f32, -0.54] { k.b(c + vec3(0.0, y, 0.0), vec3(0.9, 0.04, 0.02), 0.0, f(0x4A5068)) } } }
/// Station roof bay, 20 m span (X), 5 m deep (Z): five straight ribs, no curve. y = 0 at the springing.
fn vault(k: &mut K) {
    // a walk for the window cleaners along both feet: the lowest panes are too steep to stand on, and between them and the wall somebody who had landed there stayed
    for q in [-1.0f32, 1.0] { let x = q * 9.02; k.b(vec3(x, 3.12, 0.0), vec3(1.96, 0.1, 5.0), 0.0, VERD_D); k.b(vec3(q * 8.02, 3.12, 0.0), vec3(0.08, 0.2, 5.0), 0.0, IRON); k.sb(vec3(x, 3.09, 0.0), vec3(1.98, 0.18, 5.0));
        if k.lod < 2 { for z in [-2.44f32, 0.0] { k.b(vec3(x, 3.19, z), vec3(1.9, 0.04, 0.06), 0.0, VERD); k.beam(vec3(q * 9.95, 1.7, z), vec3(q * 8.3, 3.05, z), 0.08, 0.1, 0.0, VERD_D) } } }
    let pts = [vec2(-10.0, 0.0), vec2(-8.2, 3.0), vec2(-3.6, 5.2), vec2(3.6, 5.2), vec2(8.2, 3.0), vec2(10.0, 0.0)]; for (z, w) in [(-2.5f32, 0.16f32), (0.0, 0.1), (2.5, 0.16)] { for p in pts.windows(2) { let (a, b) = (vec3(p[0].x, p[0].y, z), vec3(p[1].x, p[1].y, z)); k.beam(a, b, w, 0.28, 0.0, VERD_D); if k.lod < 2 && z != 0.0 { let d = vec3(0.0, -0.75, 0.0); let (c, e) = (a * vec3(0.94, 1.0, 1.0) + d, b * vec3(0.94, 1.0, 1.0) + d); k.beam(c, e, 0.09, 0.12, 0.0, VERD_D); let n = 4; for i in 0..n { let (u, v) = (i as f32 / n as f32, (i as f32 + 1.0) / n as f32); k.beam(c.lerp(e, u), a.lerp(b, v), 0.05, 0.05, 0.0, VERD_D) } } } }
    for p in &pts { k.b(vec3(p.x, p.y + 0.05, 0.0), vec3(0.14, 0.18, 5.0), 0.0, IRON) } for (i, p) in pts.windows(2).enumerate() { let (a, b) = (p[0], p[1]); let q = [vec3(a.x, a.y + 0.14, -2.5), vec3(b.x, b.y + 0.14, -2.5), vec3(b.x, b.y + 0.14, 2.5), vec3(a.x, a.y + 0.14, 2.5)]; k.put(hexa(q, q.map(|v| v + Vec3::Y * 0.03)), s(Mat::Glass, if i % 2 == 0 { 0xB8DAD4 } else { 0xCBE3DA })); let d = b - a; let c = (a + b) * 0.5; k.sbr(vec3(c.x, c.y + 0.1, 0.0), vec3(d.length(), 0.14, 5.0), Quat::from_rotation_z(d.y.atan2(d.x))); if k.hi() { for j in 1..3 { let m = a.lerp(b, j as f32 / 3.0); k.b(vec3(m.x, m.y + 0.18, 0.0), vec3(0.05, 0.06, 5.0), 0.0, IRON) } } }
}
/// Rubble behind a retaining wall, 5 m along z: fills the slot between a house and the bank under the pavement, where a player stood and could not get out. Origin at the foot, solid to 10 cm under the flags.
fn bank_fill(k: &mut K) { k.b(vec3(0.0, 1.9, 0.0), vec3(1.5, 3.8, 5.0), 0.0, ST_D); k.sb(vec3(0.0, 1.9, 0.0), vec3(1.5, 3.8, 5.0)); }
/// One storey of outside stair, 5 x 2.5 m, against a wall at +Z: up 2 m to the east, back 2 m to the west. Stacks every 4 m; lands at the west end.
fn fire_stair(k: &mut K) {
    let st = IRON; let gr = s(Mat::MetalPanel, 0x6F7D88); for (a, b, z) in [(vec3(-1.3, 0.0, 0.0), vec3(1.3, 2.0, 0.0), -0.62f32), (vec3(1.3, 2.0, 0.0), vec3(-1.3, 4.0, 0.0), 0.62)] { let (a, b) = (a + Vec3::Z * z, b + Vec3::Z * z); k.sramp(a, b, 1.2, 0.18); for q in [-0.58f32, 0.58] { k.beam(a + vec3(0.0, -0.1, q), b + vec3(0.0, -0.1, q), 0.07, 0.24, 0.0, st) } let n = if k.lod == 0 { 9 } else { 4 }; if k.lod < 2 { for i in 0..n { let p = a.lerp(b, (i as f32 + 0.6) / n as f32); k.b(p, vec3(2.9 / n as f32, 0.05, 1.12), 0.0, gr) } } else { k.beam(a, b, 1.1, 0.06, 0.0, gr) } let o = Vec3::Z * if z < 0.0 { -0.58 } else { -0.58 }; k.beam(a + o + Vec3::Y, b + o + Vec3::Y, 0.05, 0.06, 0.0, AMBER); if k.hi() { for i in 0..4 { let p = a.lerp(b, i as f32 / 3.0) + o; k.b(p + Vec3::Y * 0.5, vec3(0.035, 1.0, 0.035), 0.0, st) } } }
    for (x, y) in [(1.88f32, 2.0f32), (-1.88, 4.0)] { k.b(vec3(x, y - 0.05, 0.0), vec3(1.2, 0.1, 2.44), 0.0, gr); k.sb(vec3(x, y - 0.09, 0.0), vec3(1.2, 0.18, 2.44)); let e = x.signum(); k.b(vec3(x + e * 0.58, y + 1.0, 0.0), vec3(0.05, 0.06, 2.4), 0.0, AMBER); k.b(vec3(x, y + 1.0, -1.2), vec3(1.2, 0.06, 0.05), 0.0, AMBER); k.sb(vec3(x + e * 0.58, y + 0.5, 0.0), vec3(0.06, 1.0, 2.44)); k.sb(vec3(x, y + 0.5, -1.2), vec3(1.2, 1.0, 0.06)); if k.lod < 2 { for z in [-1.2f32, 0.0, 1.2] { k.b(vec3(x + e * 0.58, y + 0.5, z), vec3(0.04, 1.0, 0.04), 0.0, st) } } }
    for x in [-2.44f32, 2.44] { for z in [-1.2f32, 1.2] { k.b(vec3(x, 2.0, z), vec3(0.1, 4.0, 0.1), 0.0, st) } }
}

/// Stone balustrade of the towers along X or Z from a to b (points on the floor), 1.1 m high.
fn guard(k: &mut K, a: Vec3, b: Vec3) {
    let c = (a + b) * 0.5; let d = (b - a).abs(); let l = d.max_element(); let along = |w: f32, h: f32| if d.x > d.z { vec3(l, h, w) } else { vec3(w, h, l) }; k.b(c + Vec3::Y * 0.1, along(0.34, 0.2), 0.02, ST); k.b(c + Vec3::Y * 1.0, along(0.32, 0.16), 0.03, ST); k.sb(c + Vec3::Y * 0.54, along(0.3, 1.08));
    let n = (l / if k.lod == 0 { 0.55 } else { 1.6 }).ceil() as i32; if k.lod < 2 { for i in 0..=n { let u = (i as f32 / n as f32 - 0.5) * (l - 0.24) / l; let p = c + (b - a) * u; let post = i == 0 || i == n; k.b(p + Vec3::Y * 0.56, if post { vec3(0.32, 0.8, 0.32) } else { vec3(0.15, 0.76, 0.15) }, 0.0, if post { ST } else { ST_D }) } } else { k.b(c + Vec3::Y * 0.55, along(0.12, 0.8), 0.0, ST_D) }
}
/// Tower on the print works' corner, 10 x 10 m of roof, y = 0: a storey with a terrace on top, a slimmer one on its north-west corner, and an open belvedere where the drying lamp hangs under a copper spire.
/// Two `fire_stair`s against the east sides lead up, so every level can be left on foot; the low roof drains to the stair's landing.
fn tower_step(k: &mut K) {
    k.jit = 0.03; let br = s(Mat::BrickPainted, 0xE2C79C); let four = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for (n, (o, a, y, h)) in [(0.0f32, 4.7f32, 0.0f32, 4.0f32), (-2.2, 2.3, 4.0, 8.0)].into_iter().enumerate() { k.at(t4(o, y, o), |k| {
        k.b(vec3(0.0, h * 0.5, 0.0), vec3(a * 2.0, h, a * 2.0), 0.0, br); k.sb(vec3(0.0, h * 0.5, 0.0), vec3(a * 2.0, h, a * 2.0)); k.b(vec3(0.0, 0.45, 0.0), vec3(a * 2.0 + 0.24, 0.9, a * 2.0 + 0.24), 0.05, ASH); k.b(vec3(0.0, h - 0.22, 0.0), vec3(a * 2.0 + 0.4, 0.44, a * 2.0 + 0.4), 0.06, ST); if k.lod < 2 { k.b(vec3(0.0, h - 0.95, 0.0), vec3(a * 2.0 + 0.16, 0.26, a * 2.0 + 0.16), 0.03, ST) }
        for (sx, sz) in four { if k.lod == 0 { for j in 0..(h * 0.75) as i32 { let (w, d) = if j % 2 == 0 { (1.0, 0.6) } else { (0.6, 1.0) }; k.b(vec3(sx * (a + 0.06 - w * 0.5), 1.4 + 0.98 * j as f32, sz * (a + 0.06 - d * 0.5)), vec3(w, 0.9, d), 0.02, ST) } } else { k.b(vec3(sx * (a - 0.3), h * 0.5, sz * (a - 0.3)), vec3(0.72, h - 1.4, 0.72), 0.0, ST) } }
        // no openings on the east side: the stair stands there
        for r in 0..3 { k.at(ry(r as f32 * PI * 0.5) * t4(0.0, 0.0, 2.5 - a), |k| for x in if n == 0 { &[-2.5f32, 0.0, 2.5][..] } else { &[0.0f32][..] } { k.at(t4(*x, 0.0, 0.0) * Mat4::from_scale(vec3(0.72, 1.0, 1.0)), |k| belfry(k, if n == 0 { 1.2 } else { 1.9 }, h * 0.6 - 1.0)) }) }
    }) }
    let g = |k: &mut K, x0: f32, z0: f32, x1: f32, z1: f32, y: f32| guard(k, vec3(x0, y, z0), vec3(x1, y, z1));
    g(k, 2.9, -4.55, 4.55, -4.55, 4.0); g(k, 4.55, -4.55, 4.55, -2.6, 4.0); g(k, 4.55, -1.1, 4.55, 4.55, 4.0); g(k, -4.55, 4.55, 4.55, 4.55, 4.0); g(k, -4.55, 0.3, -4.55, 4.55, 4.0);
    g(k, -4.35, -4.35, -0.05, -4.35, 12.0); g(k, -4.35, -4.35, -4.35, -0.05, 12.0); g(k, -4.35, -0.05, -0.05, -0.05, 12.0); g(k, -0.05, -3.3, -0.05, -0.05, 12.0);
    k.at(t4(-2.2, 12.0, -2.2), |k| {
        for (x, z) in four { k.b(vec3(x * 2.05, 1.6, z * 2.05), vec3(0.42, 3.2, 0.42), 0.03, ST); k.sb(vec3(x * 2.05, 1.6, z * 2.05), vec3(0.42, 3.2, 0.42)) } k.b(vec3(0.0, 3.32, 0.0), vec3(5.2, 0.36, 5.2), 0.05, ST); k.put(stump(Vec2::ZERO, Vec2::splat(2.75), 3.48, Vec2::splat(0.55), 4.7), VERD); for i in 0..5 { let u = i as f32 / 4.0; k.sb(vec3(0.0, 3.3 + 0.13 * i as f32, 0.0), vec3(lerp(5.4, 1.6, u), 0.4 + 0.26 * i as f32, lerp(5.4, 1.6, u))) }
        k.put(stump(Vec2::ZERO, Vec2::splat(0.62), 4.55, Vec2::splat(0.05), 7.9), VERD); k.sc(vec3(0.0, 4.4, 0.0), 0.5, 3.2); if k.hi() { for r in 0..4 { k.at(ry(r as f32 * PI * 0.5), |k| for i in 0..7 { let u = (i as f32 - 3.0) / 3.2; k.beam(vec3(u * 2.7, 3.52, -2.76), vec3(u * 0.55, 4.72, -0.57), 0.06, 0.05, 0.0, VERD_D) }) } }
        k.rod(vec3(0.0, 7.7, 0.0), vec3(0.0, 9.9, 0.0), 0.06, 8, BRONZE); k.ball(vec3(0.0, 8.1, 0.0), 0.22, 10, BRONZE); k.rod(vec3(0.0, 2.6, 0.0), vec3(0.0, 3.2, 0.0), 0.03, 6, IRON); k.cone(vec3(0.0, 2.35, 0.0), vec3(0.0, 2.7, 0.0), 0.42, 0.1, 12, CORAL); k.ball(vec3(0.0, 2.3, 0.0), 0.2, 10, LAMP);
        // the vane: a sheet of paper in the wind
        k.put(two_sided(grid(&lin(0.0, 1.5, 6), &lin(0.0, 0.9, 2), 60.0, |u, v| vec3(0.07 + u, 8.8 + v, 0.13 * (u * 3.2).sin()))), CORAL.mat(Mat::MetalPainted)) });
}
/// Tower on the station's corner, 10 x 10 m of roof, y = 0: a square storey with a gallery on top (`fire_stair` on its east side), a round drum with tall windows, a ribbed copper dome that can be climbed down in steps.
fn tower_dome(k: &mut K) {
    k.jit = 0.02; let cream = s(Mat::Plaster, 0xEFE3C8); let a = 4.5f32; k.b(vec3(0.0, 2.0, 0.0), vec3(9.0, 4.0, 9.0), 0.0, cream); k.sb(vec3(0.0, 2.0, 0.0), vec3(9.0, 4.0, 9.0)); k.b(vec3(0.0, 0.4, 0.0), vec3(9.24, 0.8, 9.24), 0.05, ASH); k.b(vec3(0.0, 3.8, 0.0), vec3(9.4, 0.4, 9.4), 0.06, ST);
    for r in 0..4 { k.at(ry(r as f32 * PI * 0.5), |k| { for x in [-4.2f32, -1.4, 1.4, 4.2] { k.b(vec3(x, 2.1, -a - 0.02), vec3(0.6, 3.2, 0.24), 0.02, ST) } if r != 3 && k.lod < 2 { for x in [-2.8f32, 0.0, 2.8] { k.b(vec3(x, 2.2, -a), vec3(1.3, 1.9, 0.12), 0.0, s(Mat::Plastic, 0x3E6276)); k.b(vec3(x, 1.18, -a - 0.06), vec3(1.6, 0.16, 0.3), 0.0, ST); k.b(vec3(x, 2.2, -a - 0.06), vec3(0.08, 1.9, 0.08), 0.0, IRON) } } }) }
    let g = |k: &mut K, x0: f32, z0: f32, x1: f32, z1: f32| guard(k, vec3(x0, 4.0, z0), vec3(x1, 4.0, z1)); g(k, -4.35, -4.35, 4.35, -4.35); g(k, -4.35, 4.35, 4.35, 4.35); g(k, -4.35, -4.35, -4.35, 4.35); g(k, 4.35, -4.35, 4.35, -2.6); g(k, 4.35, -1.1, 4.35, 4.35);
    let r = 2.9f32; k.c(vec3(0.0, 4.0, 0.0), r + 0.15, r + 0.15, 0.7, 28, 0.04, ASH); k.c(vec3(0.0, 4.4, 0.0), r, r, 4.7, 28, 0.0, cream); k.sc(vec3(0.0, 4.0, 0.0), r + 0.1, 5.2); k.c(vec3(0.0, 8.7, 0.0), r + 0.32, r + 0.42, 0.46, 28, 0.05, ST); k.c(vec3(0.0, 8.2, 0.0), r + 0.1, r + 0.1, 0.18, 28, 0.0, ST);
    for i in 0..10 { k.at(ry(i as f32 / 10.0 * TAU), |k| { let z = -r; k.b(vec3(0.0, 6.4, z + 0.04), vec3(0.9, 2.9, 0.16), 0.0, s(Mat::Plastic, 0x3E6276)); if k.lod < 2 { k.ex(&[vec2(-0.56, 0.0), vec2(0.56, 0.0), vec2(0.56, 0.16), vec2(0.26, 0.5), vec2(-0.26, 0.5), vec2(-0.56, 0.16)], 0.3, 0.0, t4(0.0, 7.8, z), ST); k.b(vec3(0.0, 4.95, z - 0.02), vec3(1.2, 0.18, 0.36), 0.0, ST); k.b(vec3(0.0, 6.4, z - 0.05), vec3(0.06, 2.9, 0.06), 0.0, IRON); k.b(vec3(0.0, 6.7, z - 0.05), vec3(0.9, 0.06, 0.06), 0.0, IRON) } }); k.at(ry((i as f32 + 0.5) / 10.0 * TAU), |k| k.b(vec3(0.0, 6.5, -r - 0.05), vec3(0.42, 4.0, 0.24), 0.0, ST)) }
    let prof = [(r + 0.3, 9.1f32), (r + 0.1, 9.9), (r - 0.4, 10.8), (r - 1.1, 11.6), (r - 1.9, 12.1)]; k.lathe(Vec3::ZERO, &prof, 28, VERD); if k.lod < 2 { for i in 0..10 { let a = (i as f32 + 0.5) / 10.0 * TAU; for w in prof.windows(2) { let q = |p: (f32, f32)| vec3(a.sin() * (p.0 + 0.03), p.1, a.cos() * (p.0 + 0.03)); k.beam(q(w[0]), q(w[1]), 0.12, 0.1, 0.0, VERD_D) } } }
    for (q, y0, y1) in [(3.1f32, 9.1f32, 9.8f32), (2.75, 9.8, 10.6), (2.15, 10.6, 11.4), (1.35, 11.4, 12.1)] { k.sc(vec3(0.0, y0, 0.0), q, y1 - y0) }
    k.c(vec3(0.0, 12.0, 0.0), 1.1, 1.1, 0.25, 16, 0.04, ST); for i in 0..8 { let a = i as f32 / 8.0 * TAU; k.b(vec3(a.sin() * 0.8, 13.0, a.cos() * 0.8), vec3(0.14, 1.7, 0.14), 0.0, ST) } k.c(vec3(0.0, 12.2, 0.0), 0.55, 0.55, 1.6, 12, 0.0, LAMP); k.sc(vec3(0.0, 12.0, 0.0), 0.9, 2.0); k.c(vec3(0.0, 13.8, 0.0), 1.1, 1.1, 0.2, 16, 0.03, ST); k.cone(vec3(0.0, 14.0, 0.0), vec3(0.0, 15.8, 0.0), 1.0, 0.07, 16, VERD); k.rod(vec3(0.0, 15.6, 0.0), vec3(0.0, 18.0, 0.0), 0.05, 8, BRONZE); k.ball(vec3(0.0, 16.3, 0.0), 0.2, 10, BRONZE);
}
/// Balustrade of a roof garden, 5 m along X, outside = -Z like the fronts, y = 0 the terrace. A player looks over it and jumps onto it.
fn parapet(k: &mut K) {
    k.jit = 0.02; k.b(vec3(0.0, 0.0, -0.06), vec3(5.0, 0.5, 0.62), 0.04, ST); k.b(vec3(0.0, 1.08, 0.0), vec3(5.0, 0.18, 0.46), 0.04, ST); k.sb(vec3(0.0, 0.55, 0.0), vec3(5.0, 1.24, 0.4)); for x in [-2.3f32, 2.3] { k.b(vec3(x, 0.66, 0.0), vec3(0.4, 0.84, 0.4), 0.02, ST) }
    if k.lod < 2 { let n = if k.lod == 0 { 9 } else { 5 }; for i in 0..n { let x = -1.9 + 3.8 * (i as f32 + 0.5) / n as f32; if k.lod == 0 { k.lathe(vec3(x, 0.25, 0.0), &[(0.09, 0.0), (0.13, 0.22), (0.07, 0.5), (0.1, 0.74)], 8, ST_D) } else { k.b(vec3(x, 0.62, 0.0), vec3(0.24, 0.76, 0.2), 0.0, ST_D) } } } else { k.b(vec3(0.0, 0.62, 0.0), vec3(4.4, 0.76, 0.12), 0.0, ST_D) }
}
/// Footbridge between two roofs over a 10 m gap, along Z, y = 0 the roof on both sides: a hump over the low walls, coral trusses like the lamp crew's bridge.
fn span(k: &mut K) {
    let (h, w, l) = (0.62f32, 1.8f32, 5.5f32); let pl = s(Mat::WoodPlanks, 0xC49A66); for q in [-1.0f32, 1.0] { k.sramp(vec3(0.0, h, q * l), vec3(0.0, 0.0, q * (l + 1.7)), w, 0.2); for i in 0..4 { let u = (i as f32 + 0.5) / 4.0; k.b(vec3(0.0, h * (1.0 - u), q * (l + 1.7 * u)), vec3(w, 0.07, 0.4), 0.0, pl.k(0.93)) } }
    let n = match k.lod { 0 => 22, 1 => 8, _ => 1 }; let d = 2.0 * l / n as f32; for i in 0..n { k.b(vec3(0.0, h - 0.04, -l + d * (i as f32 + 0.5)), vec3(w, 0.08, d - if k.lod == 0 { 0.015 } else { 0.0 }), 0.0, pl.k([1.0, 0.94, 1.04, 0.9][i % 4])) } k.sb(vec3(0.0, h - 0.1, 0.0), vec3(w, 0.2, l * 2.0));
    for q in [-1.0f32, 1.0] { let x = q * (w * 0.5 - 0.03); k.b(vec3(x, h - 0.2, 0.0), vec3(0.14, 0.24, l * 2.0), 0.0, CORAL); k.b(vec3(x, h + 1.0, 0.0), vec3(0.07, 0.07, l * 2.0), 0.0, CORAL); k.sb(vec3(x, h + 0.5, 0.0), vec3(0.08, 1.0, l * 2.0)); if k.lod < 2 { for i in 0..10 { let z = -l + 1.1 * i as f32; let (a, b) = if i % 2 == 0 { (h, h + 1.0) } else { (h + 1.0, h) }; k.beam(vec3(x, a, z), vec3(x, b, z + 1.1), 0.05, 0.06, 0.0, CORAL); k.b(vec3(x, h + 0.5, z), vec3(0.05, 1.0, 0.05), 0.0, CORAL.k(0.9)) } } for e in [-1.0f32, 1.0] { k.beam(vec3(x, -2.0, e * 4.7), vec3(x, h - 0.3, e * 2.2), 0.12, 0.14, 0.0, CORAL) } }
}
