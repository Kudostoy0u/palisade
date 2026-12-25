//! Outfit Davit: a loading machine from the Courier's yard that left the yard. One arm is twice the other and does the work.
//! Built like a machine: every part is stiff on ONE joint, joints are drums with an axis, a ram is a barrel on one part and a bright rod to the next. The rod's upper end sits
//! in the barrel's mouth and its lower end in the eye, each bound to its own part, so it always runs from bracket to bracket and only its visible length changes.
//! A ring bound to the lower part turns with it and would flatten the rod, so there is one rod for each of a few bends, its last ring square to the rod at that bend; the fullest one shows.
//! Castings are fields (metres, negative inside) cut by chips and drips while still dense, then reduced; frames, pins, bolts and hoses are primitives.
//! Arms are drawn hanging in their own space (shoulder at the origin, hand down, x to the figure's right, z back) and put into the bind pose by `hung`.
use super::{rig::*, sculpt::*, wear::*};
use pal_core::math::sdf::{rbox, si, ss, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::{J, JN};
use pal_core::*;
use std::f32::consts::{PI, TAU};

const GRAPHITE: Rgb = [0x5A, 0x5E, 0x68];
const IRON: Rgb = [0x48, 0x4A, 0x52];
const DARK: Rgb = [0x36, 0x38, 0x40];
const BONE: Rgb = [0xE4, 0xDC, 0xC8];
const CHROME: Rgb = [0xC6, 0xCF, 0xD2];
const STEEL: Rgb = [0x8B, 0x92, 0x99];
const CRANE: Rgb = [0xD9, 0x60, 0x1E];
const AMBER: Rgb = [0xFF, 0x7E, 0x12];
const HOSE: Rgb = [0x3A, 0x3B, 0x41];
const LINING: Rgb = [0x78, 0x80, 0x8C];
const PRIMER: Rgb = [0x8E, 0x7A, 0x6E];
const RUST: Rgb = [0x7E, 0x5A, 0x45];
const MEND: Rgb = [0x8E, 0xA4, 0xB4];
const ROPE: Rgb = [0xCB, 0xBE, 0xA2];
const NAVY: Rgb = [0x3A, 0x4A, 0x64];
const ELB: f32 = -ELBOW;

// ---------- fields
fn slab(v: f32, lo: f32, hi: f32) -> f32 { (v - hi).max(lo - v) }
/// Section with cut corners: half extents a (x) and b (z), corner cut c, edges eased by r.
fn oct(x: f32, z: f32, a: f32, b: f32, c: f32, r: f32) -> f32 { let (x, z) = (x.abs(), z.abs()); si(si(x - a, z - b, r), (x + z - (a + b - c)) * 0.7071, r) }
/// Drum along x.
fn axle(p: Vec3, c: Vec3, r: f32, h: f32) -> f32 { si(vec2(p.y - c.y, p.z - c.z).length() - r, (p.x - c.x).abs() - h, 0.004) }
/// Flat bar in the y-z plane with round ends, thickness along x.
fn cheek(p: Vec3, x: f32, h: f32, a: Vec2, b: Vec2, ra: f32, rb: f32) -> f32 { let q = vec2(p.y, p.z); let ab = b - a; let t = ((q - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0); si((q - a - ab * t).length() - lerp(ra, rb, t), (p.x - x).abs() - h, 0.004) }
/// Mean curvature of a field at p: about 0 on plates, positive on edges.
fn edge(f: &Field, p: Vec3, r: f32) -> f32 { let n = grad(f, p, 0.002).normalize_or(Vec3::Y); let x = n.any_orthonormal_vector(); let y = n.cross(x); (f(p + x * r) + f(p - x * r) + f(p + y * r) + f(p - y * r)) * 0.25 / r }
/// Enamel gone (`base` 0.2 = battered, 0.35 = nearly new): along edges, and in patches where `rub` (0..1) says that something keeps knocking there. Negative = bare.
fn chip<'a>(f: &'a Field<'a>, seed: u32, base: f32, rub: impl Fn(Vec3) -> f32 + Sync + 'a) -> impl Fn(Vec3) -> f32 + Sync + 'a {
    move |p| { let n = 0.62 * noise3(p * 46.0, seed) + 0.38 * noise3(p * 118.0, seed + 1); let w = rub(p); base - edge(f, p, 0.009) * 0.95 - 0.42 * n - 0.34 * w }
}

// ---------- castings and plates as fields: the mesh is cut from them, and the bake sculpts on the same shapes
pub const CAP: Vec3 = Vec3::new(0.196, 1.446, 0.008);
pub const HOUSE: Vec3 = Vec3::new(-0.190, 1.478, 0.008);
const HOUSE_H: f32 = 0.060;
fn house_top(q: Vec3) -> f32 { HOUSE_H + 0.35 * (q.x + 0.02).min(0.0) - 0.35 * q.z.max(0.0) }
fn house_sec(q: Vec3, r: f32) -> f32 { let u = smoothstep(0.0, 0.120, q.y); oct(q.x, q.z, 0.100 - 0.022 * u, 0.105 - 0.028 * u, 0.038, r) }
fn house_hub(p: Vec3) -> f32 { vec2(p.x + SH.x, p.y - SH.y).length() }
fn house_ring(p: Vec3) -> f32 { let hub = house_hub(p); (hub - 0.0825).max(0.0715 - hub).max(slab(p.z - HOUSE.z, -0.057, -0.034)).max(1.436 - p.y) }
/// Winch housing.
pub fn f_head(p: Vec3) -> f32 { let (c, dc) = (HEAD, DRUM); let q = p - c; let top = 0.066 + 0.20 * (q.z + 0.02).min(0.0); let d = si(oct(q.x, q.z, 0.122, 0.096, 0.026, 0.005), (q.y - top).max(-0.078 - q.y), 0.006); // roof falls towards the front
        let bay = (vec2(q.x - dc.x, q.y - dc.y).length() - 0.075).min((q.x + 0.022).max(dc.y - q.y)).min((q.x - dc.x).max(-0.040 - q.y)); let d = ss(d, bay, 0.004); ss(d, rbox(q, vec3(0.066, -0.004, 0.100), vec3(0.040, 0.044, 0.012), 0.004), 0.003) }
/// Hip block.
pub fn f_hips(p: Vec3) -> f32 { let y = p.y; let z = p.z - 0.004; let a = 0.138 - 0.030 * smoothstep(1.030, 1.050, y); let d = si(oct(p.x, z, a, 0.100, 0.034, 0.010), slab(y, 0.992, 1.048), 0.010); let d = su(d, si(oct(p.x, z, 0.042, 0.082 - 0.030 * smoothstep(0.96, 0.89, y), 0.020, 0.008), slab(y, 0.890, 1.01), 0.010), 0.014); su(d, axle(p, vec3(0.0, 0.94, 0.0), 0.036, 0.060), 0.006) }
/// Small shoulder cap.
pub fn f_cap(p: Vec3) -> f32 { let q = p - CAP; let o = si(oct(q.x, q.z, 0.064, 0.066, 0.026, 0.006), q.y - 0.066 + 0.30 * q.x.max(0.0), 0.012); si(o.max(-(o + 0.009)), 0.004 - q.y, 0.004) }
/// Housing over the big shoulder.
pub fn f_house(p: Vec3) -> f32 { let (c, top, sec, hub, ring) = (HOUSE, house_top, house_sec, house_hub, house_ring); let q = p - c; let o = si(sec(q, 0.008), q.y - top(q), 0.014); let d = si(o.max(-(o + 0.013)), -0.058 - q.y + 0.25 * q.x.max(0.0), 0.005);
         let way = hub(p).min((p.x + SH.x).abs().max(p.y - SH.y)) - 0.079; let d = ss(d, (q.z + 0.062 + 0.30 * (q.y - 0.05).max(0.0)).min(way.max(q.z + 0.01)), 0.005); // the arm comes up through here, and gun stocks go there
         let d = su(d, si((vec2(p.z - c.z, q.y - 0.002).length() - 0.034).max(q.x + 0.06), -0.0990 - q.x, 0.004), 0.006); let wall = slab(q.z, -0.046, -0.035).max(o + 0.006).max(0.074 - hub(p)).max(1.436 - p.y); su(d, su(wall, ring(p), 0.003), 0.003) }
/// Big upper arm, in arm space.
pub fn f_upper(p: Vec3) -> f32 { let d = si(oct(p.x, p.z + 0.004, 0.054, 0.056, 0.022, 0.008), slab(p.y, -0.212, -0.020), 0.012); let d = su(d, (p.length() - 0.068).max(p.y - 0.06), 0.014); let d = ss(d, rbox(p, vec3(0.0, -0.13, 0.070), vec3(0.031, 0.120, 0.024), 0.008), 0.006); let d = ss(d, rbox(p, vec3(-0.056, -0.125, -0.004), vec3(0.008, 0.055, 0.022), 0.010), 0.004); let mut d = d; for x in [-0.064f32, 0.064] { d = su(d, cheek(p, x, 0.0085, vec2(-0.165, 0.0), vec2(ELB, 0.0), 0.046, 0.056), 0.007) } for x in [-0.0405f32, 0.0405] { d = su(d, cheek(p, x, 0.0060, vec2(-0.034, 0.030), vec2(-0.030, 0.078), 0.028, 0.021), 0.005) } d }
/// Big forearm, in arm space.
pub fn f_fore(p: Vec3) -> f32 { let g = smoothstep(-0.310, -0.450, p.y); let (a, b) = (lerp(0.062, 0.084, g), lerp(0.066, 0.092, g)); let d = si(oct(p.x + 0.010 * g, p.z, a, b, 0.034, 0.008), slab(p.y, -0.488, -0.318 + 0.35 * (p.z + 0.02).min(0.0)), 0.010); let d = ss(d, rbox(p, vec3(0.0, -0.29, 0.070), vec3(0.022, 0.070, 0.050), 0.008), 0.008); ss(d, rbox(p, vec3(-0.094, -0.405, 0.0), vec3(0.010, 0.050, 0.042), 0.006), 0.004) }
/// Elbow lug, crank and wrist collar, in arm space.
pub fn f_elbow(p: Vec3) -> f32 { let d = axle(p, vec3(0.0, ELB, 0.0), 0.043, 0.053); let d = su(d, si(oct(p.x, p.z, 0.050, 0.044, 0.016, 0.006), slab(p.y, -0.345, ELB), 0.006), 0.010); let d = ss(d, rbox(p, vec3(0.0, ELB + 0.03, 0.046), vec3(0.024, 0.05, 0.030), 0.006), 0.004); let d = su(d, cheek(p, 0.028, 0.0060, vec2(ELB, 0.0), vec2(ELB + 0.014, 0.098), 0.036, 0.0255).min(cheek(p, -0.028, 0.0060, vec2(ELB, 0.0), vec2(ELB + 0.014, 0.098), 0.036, 0.0255)), 0.005); let o = vec3(p.x + 0.012, p.y, p.z); let r = lerp(0.089, 0.070, smoothstep(-0.500, -0.538, p.y)); su(d, si(oct(o.x, o.z, r, r * 1.07, 0.034, 0.006), slab(p.y, -0.536, -0.474), 0.006), 0.004) }
/// Palm of the grip, in arm space.
pub fn f_palm(p: Vec3) -> f32 { let (a, v, f) = (-p.y, -p.x, -p.z); let d = rbox(vec3(a, v, f), vec3(0.586, 0.014, 0.0), vec3(0.044, 0.029 + 0.010 * smoothstep(0.62, 0.56, a), 0.060), 0.010); su(d, rbox(vec3(a, v, f), vec3(0.545, 0.012, 0.0), vec3(0.030, 0.036, 0.044), 0.010), 0.010) }
/// Outer face of the trunk's plates, as if they had no gaps, and the side it belongs to (0..8, from corner i to the next).
pub fn trunk_side(p: Vec3) -> (f32, usize) {
    let y = p.y.clamp(1.181, 1.535); let mut b = (f32::MIN, 0); for i in 0..8 { let (a, c) = (corner(i, y, 0.0), corner((i + 1) % 8, y, 0.0)); let e = c - a; let n = vec2(e.z, -e.x).normalize_or(Vec2::X); let n = if n.dot(vec2(a.x, a.z - 0.01)) < 0.0 { -n } else { n }; let d = n.dot(vec2(p.x - a.x, p.z - a.z)); if d > b.0 { b = (d, i) } } b
}
pub fn f_trunk(p: Vec3) -> f32 { trunk_side(p).0.max(slab(p.y, 1.180, 1.536)) }
/// Sections of the shin's folded sheet: height, half width, front, back edge.
const SHIN: [(f32, f32, f32, f32); 5] = [(0.488, 0.058, 0.050, 0.012), (0.390, 0.068, 0.060, 0.044), (0.330, 0.067, 0.059, 0.044), (0.215, 0.056, 0.048, 0.036), (0.150, 0.049, 0.042, 0.012)];
/// The same for the doubler on the left one.
const DOUBLER: [(f32, f32, f32, f32); 4] = [(0.474, 0.0640, 0.0585, -0.0345), (0.390, 0.0755, 0.0690, -0.0450), (0.330, 0.0745, 0.0680, -0.0440), (0.238, 0.0655, 0.0585, -0.0345)];
fn shin_z(y: f32) -> f32 { -0.004 + 0.022 * (0.51 - y) / 0.42 }
fn folded(p: Vec3, s: f32, g: &[(f32, f32, f32, f32)], turn: f32) -> f32 {
    let Some((hi, lo)) = g.first().zip(g.last()) else { return 1.0 }; let y = p.y.clamp(lo.0, hi.0); let k = (0..g.len() - 1).find(|k| y >= g[k + 1].0).unwrap_or(0); let (a, b) = (g[k], g[k + 1]); let t = (a.0 - y) / (a.0 - b.0); let (w, f, e) = (lerp(a.1, b.1, t), lerp(a.2, b.2, t), lerp(a.3, b.3, t));
    let (u, z) = ((p.x - leg_x(p.y) * s).abs(), p.z - shin_z(p.y)); let n = vec2(turn, -0.38 * w).normalize_or(Vec2::X); (u - w).max(-f - z).max(n.dot(vec2(u - w, z - turn + f))).max(z - e).max(slab(p.y, lo.0, hi.0))
}
pub fn f_shin(p: Vec3, s: f32) -> f32 { folded(p, s, &SHIN, 0.020) }
pub fn f_doubler(p: Vec3) -> f32 { folded(p, -1.0, &DOUBLER, 0.024) }
/// A large part for the bake: its block in [`named`], its field, and the way from the bind pose into the space of that field.
pub struct Casting { pub name: &'static str, pub block: &'static str, pub f: fn(Vec3) -> f32, pub to: fn(Vec3) -> Vec3 }
pub fn castings() -> Vec<Casting> {
    fn same(p: Vec3) -> Vec3 { p } fn arm(p: Vec3) -> Vec3 { Quat::from_rotation_z(AD.x.atan2(-AD.y)) * (p - vec3(-SH.x, SH.y, 0.008)) }
    let c = |name, block, f, to| Casting { name, block, f, to };
    vec![c("housing", "head", f_head, same), c("trunk", "torso", f_trunk, same), c("hips", "waist", f_hips, same), c("shin_r", "leg_r", |p| f_shin(p, 1.0), same), c("shin_l", "leg_l", |p| f_shin(p, -1.0), same), c("doubler", "leg_l", f_doubler, same),
        c("cap_r", "arm_r", f_cap, same), c("shell_l", "arm_l", f_house, same), c("upper_l", "arm_l", f_upper, arm), c("fore_l", "arm_l", f_fore, arm), c("elbow_l", "arm_l", f_elbow, arm), c("palm_l", "arm_l", f_palm, arm)]
}

// ---------- meshes
/// The colourway group a paint belongs to, as `colourway::hint` marks it: dirt, rubbed edges and soot on a plate then change colour with the plate.
fn home(c: Rgb) -> u8 { let g = if c == BONE || c == mul_rgb(BONE, 0.95) { 2 } else if c == NAVY { 4 } else { 0 }; g << colourway::GROUP_BITS }
fn at_home(m: MeshData, c: Rgb) -> MeshData { let g = home(c); m.map(|v| if v.mat == Mat::MetalPainted as u8 { v.flags = v.flags & 3 | g }) }
/// Box projection per triangle, in tiles of the vertex' material.
fn boxed(m: MeshData) -> MeshData {
    let mut o = MeshData::new(); let mut seen: std::collections::HashMap<(u32, u8), u32> = Default::default();
    for t in m.idx.chunks_exact(3) { let q = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let n = (q[1] - q[0]).cross(q[2] - q[0]).abs(); let a = if n.x > n.y && n.x > n.z { 0u8 } else if n.y > n.z { 1 } else { 2 };
        for i in t { let id = *seen.entry((*i, a)).or_insert_with(|| { let mut v = m.verts[*i as usize]; let s = 1.0 / Mat::from_u8(v.mat).info().tile_m; let p = v.p(); v.uv = match a { 0 => [p.z * s, -p.y * s], 1 => [p.x * s, p.z * s], _ => [p.x * s, -p.y * s] }; o.verts.push(v); o.verts.len() as u32 - 1 }); o.idx.push(id) } }
    o
}
fn casting(f: &Field, lo: Vec3, hi: Vec3, cell: f32, tris: usize, mat: Mat, col: Rgb, zones: &[Zone]) -> MeshData {
    let m = reduce(&paint_zones(nets(lo, hi, cell, 0.0018, f), mat, col, zones), tris, &|_| 0.30);
    boxed(m.map(|v| { let e = edge(f, v.p(), 0.011); let c = [v.col[0], v.col[1], v.col[2]]; if v.mat == Mat::MetalPainted as u8 { v.flags = v.flags & 3 | home(c) } let c = mix_rgb(c, rgb(0xE9ECEE), 0.30 * smoothstep(0.10, 0.34, e)); v.col[..3].copy_from_slice(&mul_rgb(c, 1.0 - 0.45 * smoothstep(-0.05, -0.35, e))) }))
}
/// Age in the paint: hollows dark, a little unevenness, black grease round the joints given as (centre, reach).
fn aged(m: MeshData, seed: u32, amt: f32, grease: &[(Vec3, f32)]) -> MeshData {
    m.map(|v| { let p = v.p(); let c = [v.col[0], v.col[1], v.col[2]]; let c = mul_rgb(c, 1.0 + amt * (0.55 * fbm3(p * 8.0, 2, seed) + 0.20 * v.n().y)); let g = grease.iter().map(|(q, r)| smoothstep(*r, *r * 0.45, p.distance(*q) * (1.0 + 0.35 * noise3(p * 40.0, seed + 5)))).fold(0.0, f32::max); v.col[..3].copy_from_slice(&mix_rgb(c, rgb(0x2C2723), g * 0.62)) })
}
/// Salt and dirt that gather at a lower edge, from height `hi` down to `lo`.
fn soil(m: MeshData, hi: f32, lo: f32, seed: u32) -> MeshData { m.map(|v| { let p = v.p(); if v.mat == Mat::MetalPainted as u8 { let k = 0.50 * smoothstep(hi, lo, p.y + 0.008 * noise3(p * 45.0, seed)); let c = [v.col[0], v.col[1], v.col[2]]; v.col[..3].copy_from_slice(&mix_rgb(c, rgb(0x6E6250), k)) } }) }
/// Rust run down from bolts: (point, normal, length).
fn runs(at: &[(Vec3, Vec3, f32)]) -> MeshData { let mut m = MeshData::new(); for (p, n, l) in at { let d = (Vec3::NEG_Y - *n * n.dot(Vec3::NEG_Y)).normalize_or(Vec3::NEG_Y); let x = d.cross(*n).normalize_or(Vec3::X) * 0.0026; let o = *p + *n * 0.0007 + d * 0.004; let st = m.verts.len() as u32; let q = [o + x, o - x, o + d * *l]; for q in q { m.verts.push(Vertex::new(q, *n, Vec2::ZERO)) } m.idx.extend(if (q[1] - q[0]).cross(q[2] - q[0]).dot(*n) > 0.0 { [st, st + 1, st + 2] } else { [st, st + 2, st + 1] }) } flat(m, Mat::MetalPainted, RUST) }
/// Bar through rings of (centre, half width along x, half depth along y): eight-sided, corners cut by `c`.
fn bar(rings: &[(Vec3, f32, f32)], up: Vec3, c: f32) -> MeshData {
    let n = rings.len(); let mut m = MeshData::new();
    for i in 0..n { let t = (rings[(i + 1).min(n - 1)].0 - rings[i.saturating_sub(1)].0).normalize_or(Vec3::Y); let x = up.cross(t).normalize_or(t.any_orthonormal_vector()); let y = t.cross(x); let (o, w, d) = rings[i]; let c = c.min(w * 0.6).min(d * 0.6);
        for (a, b) in [(w, -d + c), (w, d - c), (w - c, d), (-w + c, d), (-w, d - c), (-w, -d + c), (-w + c, -d), (w - c, -d)] { m.verts.push(Vertex::new(o + x * a + y * b, Vec3::Y, Vec2::ZERO)) } }
    for j in 0..n as u32 - 1 { for i in 0..8u32 { let (a, b) = (j * 8 + i, j * 8 + (i + 1) % 8); m.idx.extend([a, b, a + 8, b, b + 8, a + 8]) } }
    let e = (n as u32 - 1) * 8; for i in 1..7u32 { m.idx.extend([0, i + 1, i, e, e + i, e + i + 1]) }
    m.smooth_normals(35.0)
}
/// Box with its long edges cut, 28 triangles.
fn blk(size: Vec3, c: f32) -> MeshData { let h = size * 0.5; let (t, u, w) = if h.x >= h.y && h.x >= h.z { (Vec3::X * h.x, Vec3::Y, (h.z, h.y)) } else if h.y >= h.z { (Vec3::Y * h.y, Vec3::Z, (h.x, h.z)) } else { (Vec3::Z * h.z, Vec3::Y, (h.x, h.y)) }; bar(&[(-t, w.0, w.1), (t, w.0, w.1)], u, c) }
/// Plain rectangle outline.
fn rect(w: f32, h: f32) -> [Vec2; 4] { [vec2(-w, -h) * 0.5, vec2(w, -h) * 0.5, vec2(w, h) * 0.5, vec2(-w, h) * 0.5] }
/// Plain box from `a` to `b`, half widths (along `x`, across it) at both ends: twelve triangles.
fn stick(a: Vec3, b: Vec3, ha: Vec2, hb: Vec2, x: Vec3) -> MeshData {
    let d = (b - a).normalize_or(Vec3::Y); let x = (x - d * x.dot(d)).normalize_or(d.any_orthonormal_vector()); let z = x.cross(d); let c = |o: Vec3, h: Vec2| [o - x * h.x - z * h.y, o + x * h.x - z * h.y, o + x * h.x + z * h.y, o - x * h.x + z * h.y]; let (p, q) = (c(a, ha), c(b, hb)); let mut m = MeshData::new();
    for f in [p, q, [p[0], p[1], q[1], q[0]], [p[1], p[2], q[2], q[1]], [p[2], p[3], q[3], q[2]], [p[3], p[0], q[0], q[3]]] { let n = (f[1] - f[0]).cross(f[2] - f[0]).normalize_or(d); let out = n.dot((f[0] + f[1] + f[2] + f[3]) * 0.25 - (a + b) * 0.5) > 0.0; let s = m.verts.len() as u32; for v in f { m.verts.push(Vertex::new(v, if out { n } else { -n }, Vec2::ZERO)) } m.idx.extend(if out { [s, s + 1, s + 2, s, s + 2, s + 3] } else { [s, s + 2, s + 1, s, s + 3, s + 2] }) }
    m
}
fn rod(a: Vec3, b: Vec3, r: f32, segs: u32) -> MeshData { tube(&[a, b], &[r], segs) }
fn drum(c: Vec3, r: f32, h: f32, segs: u32) -> MeshData { cylinder(r, r, h * 2.0, segs, if r > 0.03 { 0.004 } else { 0.0 }).at(vec3(0.0, -h, 0.0)).rz(PI * 0.5).at(c) }
/// Paint for `bar`s, which carry no UVs of their own.
fn flat(m: MeshData, mat: Mat, c: Rgb) -> MeshData { at_home(boxed(set_paint(m, mat, c)), c) }
fn hex(p: Vec3, n: Vec3, r: f32, c: Rgb) -> MeshData { dye(lathe(&[vec2(r, -0.003), vec2(r, r * 0.62), vec2(0.0, r * 0.72)], 6).rot(face(n, Vec3::Z)).at(p), Mat::GunMetal, c) }
/// Bolt heads on a casting, seen from outside along each direction.
fn bolts(f: &Field, at: &[(Vec3, Vec3)], r: f32, c: Rgb) -> MeshData { let mut m = MeshData::new(); for (p, n) in at { let (p, n) = touch(f, *p, *n); m.append(&hex(p, n, r, c)); } m }

/// Folded sheet metal: `g` = rows of points on its outer side, thickness t with a rubbed edge, cells whose centre `cut` names are left out, `back` closes the inner side.
fn sheet(g: &[Vec<Vec3>], inside: Vec3, t: f32, back: bool, cut: &dyn Fn(Vec3) -> bool, col: Rgb) -> MeshData {
    const STEP: f32 = 0.052; const BEV: f32 = 0.0028; let (r0, c0) = (g.len(), g.iter().map(|r| r.len()).min().unwrap_or(0)); if r0 < 2 || c0 < 2 { return MeshData::new() }
    let split = |n: usize, len: &dyn Fn(usize) -> f32| -> Vec<(usize, f32)> { let mut v = vec![]; for j in 0..n - 1 { let k = (len(j) / STEP).ceil().max(1.0) as usize; for i in 0..k { v.push((j, i as f32 / k as f32)) } } v.push((n - 2, 1.0)); v };
    let cs = split(c0, &|j| (0..r0).map(|i| g[i][j].distance(g[i][j + 1])).fold(0.0, f32::max)); let rs = split(r0, &|i| (0..c0).map(|j| g[i][j].distance(g[i + 1][j])).fold(0.0, f32::max)); let (rn, cn) = (rs.len(), cs.len());
    let mut p: Vec<Vec3> = Vec::with_capacity(rn * cn); for &(i, u) in &rs { for &(j, v) in &cs { p.push(g[i][j].lerp(g[i][j + 1], v).lerp(g[i + 1][j].lerp(g[i + 1][j + 1], v), u)) } } let at = |i: usize, j: usize| i * cn + j;
    let mut n = vec![Vec3::ZERO; p.len()]; let mut sum = 0.0; let mid = |i: usize, j: usize| (p[at(i, j)] + p[at(i, j + 1)] + p[at(i + 1, j)] + p[at(i + 1, j + 1)]) * 0.25;
    for i in 0..rn - 1 { for j in 0..cn - 1 { let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)]; let k = (p[q[2]] - p[q[0]]).cross(p[q[3]] - p[q[1]]); sum += k.dot(mid(i, j) - inside); for a in q { n[a] += k.normalize_or(Vec3::ZERO) } } }
    let flip = sum < 0.0; for x in &mut n { *x = x.normalize_or(Vec3::Y) * if flip { -1.0 } else { 1.0 } }
    let keep = |i: i32, j: i32| i >= 0 && j >= 0 && (i as usize) < rn - 1 && (j as usize) < cn - 1 && !cut(mid(i as usize, j as usize)); let mut out = vec![Vec3::ZERO; p.len()]; let mut rim = vec![]; let mut m = MeshData::new(); let nn = p.len() as u32;
    for i in 0..rn - 1 { for j in 0..cn - 1 { let (y, x) = (i as i32, j as i32); if !keep(y, x) { continue } let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
        for (k, (a, b)) in [(y - 1, x), (y, x + 1), (y + 1, x), (y, x - 1)].into_iter().enumerate() { if keep(a, b) { continue } let (a, b) = (q[k], q[(k + 1) % 4]); let o = ((p[a] + p[b]) * 0.5 - mid(i, j)).normalize_or(Vec3::ZERO); out[a] += o; out[b] += o; rim.push(if flip { (b, a) } else { (a, b) }) }
        let q = q.map(|a| a as u32); let q = if flip { [q[3], q[2], q[1], q[0]] } else { q }; m.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]); if back { m.idx.extend([q[2] + nn, q[1] + nn, q[0] + nn, q[3] + nn, q[2] + nn, q[0] + nn]) } } }
    let e: Vec<Vec3> = (0..p.len()).map(|i| p[i] + out[i].normalize_or(Vec3::ZERO) * BEV).collect(); let v = |q: Vec3| Vertex::new(q, Vec3::Y, Vec2::ZERO); let inner: Vec<Vertex> = (0..p.len()).map(|i| v(e[i] - n[i] * t)).collect();
    m.verts = p.iter().map(|q| v(*q)).chain(inner.iter().copied()).collect(); let mut w = MeshData::new(); w.verts = p.iter().map(|q| v(*q)).chain((0..p.len()).map(|i| v(e[i] - n[i] * BEV))).chain(inner).collect();
    for (a, b) in rim { let (a, b) = (a as u32, b as u32); for k in 0..2 { let (o, u) = (k * nn, (k + 1) * nn); w.idx.extend([b + o, a + o, a + u, b + o, a + u, b + u]) } }
    flat(m.compact().smooth_normals(24.0), Mat::MetalPainted, col).with(at_home(flat(w.compact().smooth_normals(24.0), Mat::MetalPainted, mix_rgb(col, rgb(0xDDE1E4), 0.34)), col))
}
/// Paint knocked off along the edges of a sheet and streaks under it: `n` flakes, `runs` streaks, laid just above the metal.
fn worn(g: &[Vec<Vec3>], inside: Vec3, seed: u64, n: usize, runs: usize) -> MeshData {
    let mut r = Rng::new(seed); let mut m = MeshData::new(); let mut w = MeshData::new(); let (rn, cn) = (g.len(), g.iter().map(|r| r.len()).min().unwrap_or(0)); if rn < 2 || cn < 2 { return m }
    let at = |i: usize, u: f32, j: usize, v: f32| g[i][j].lerp(g[i][j + 1], v).lerp(g[i + 1][j].lerp(g[i + 1][j + 1], v), u); let nor = |i: usize, j: usize| { let k = (g[i + 1][j + 1] - g[i][j]).cross(g[i + 1][j] - g[i][j + 1]).normalize_or(Vec3::Y); if k.dot(g[i][j] - inside) < 0.0 { -k } else { k } };
    for _ in 0..n { let (e, a) = (r.f(), r.f()); let near = 0.015 + 0.10 * r.f() * r.f(); let (i, u) = if e < 0.40 { (rn - 2, 1.0 - near) } else if e < 0.62 { (0, near) } else { (((a * 7.0) as usize) % (rn - 1), r.f() * 0.9 + 0.05) }; let (j, v) = if e < 0.62 { let t = a * (cn - 1) as f32; ((t as usize).min(cn - 2), t.fract() * 0.9 + 0.05) } else if e < 0.81 { (0, near) } else { (cn - 2, 1.0 - near) };
        let nn = nor(i, j); let c = at(i, u, j, v) + nn * 0.0007; let x = nn.any_orthonormal_vector(); let y = nn.cross(x); let s = 0.0022 + 0.0060 * r.f() * r.f(); let st = m.verts.len() as u32; let el = 0.5 + r.f(); for k in 0..6 { let t = TAU * k as f32 / 6.0; let q = s * (0.65 + 0.6 * r.f()); m.verts.push(Vertex::new(c + x * t.cos() * q * el + y * t.sin() * q / el, nn, Vec2::ZERO)); } for k in 1..5 { m.idx.extend([st, st + k, st + k + 1]) } }
    for _ in 0..runs { let t = r.f() * (cn - 1) as f32; let (j, v) = ((t as usize).min(cn - 2), t.fract()); let (i, u) = (rn - 2, 0.94); let nn = nor(i, j); let a = at(i, u, j, v); let b = at(i, (u - 0.35 - 0.5 * r.f()).max(0.05), j, v); let x = (b - a).cross(nn).normalize_or(Vec3::X) * (0.0009 + 0.0011 * r.f()); let st = w.verts.len() as u32; for q in [a + x, a - x, b] { w.verts.push(Vertex::new(q + nn * 0.0005, nn, Vec2::ZERO)) } let (p, q, o) = (a + x, a - x, b); w.idx.extend(if (q - p).cross(o - p).dot(nn) > 0.0 { [st, st + 1, st + 2] } else { [st, st + 2, st + 1] }); }
    flat(m, Mat::GunMetal, STEEL).with(flat(w, Mat::MetalPainted, rgb(0x9A8C74)))
}
const WHOLE: &dyn Fn(Vec3) -> bool = &|_| false;
/// Closed body through rings of eight points.
fn body8(g: &[[Vec3; 8]]) -> MeshData {
    let mut m = MeshData::new(); for r in g { for p in r { m.verts.push(Vertex::new(*p, Vec3::Y, Vec2::ZERO)) } } let n = g.len() as u32; if n < 2 { return m } for j in 0..n - 1 { for i in 0..8u32 { let (a, b) = (j * 8 + i, j * 8 + (i + 1) % 8); m.idx.extend([a, b, a + 8, b, b + 8, a + 8]) } }
    let e = (n - 1) * 8; for i in 1..7u32 { m.idx.extend([0, i + 1, i, e, e + i, e + i + 1]) } let c = m.verts.iter().fold(Vec3::ZERO, |s, v| s + v.p()) / m.verts.len() as f32; let (a, b, d) = (m.verts[0].p(), m.verts[1].p(), m.verts[8].p()); if (b - a).cross(d - a).dot((a + b + d) / 3.0 - c) < 0.0 { for t in m.idx.chunks_exact_mut(3) { t.swap(1, 2) } } m.smooth_normals(24.0)
}
/// Dark round hole drawn on a flat side.
fn hole(p: Vec3, n: Vec3, r: f32) -> MeshData { dye(lathe(&[vec2(r, 0.0), vec2(0.0, 0.0006)], 8).rot(face(n, Vec3::Y)).at(p), Mat::Rubber, DARK) }

/// Ram between two parts. `p`: pin on the first, `mouth`: open end of the barrel, `q`: eye on the second (all in bind space); `h`: hinge between them, `flex`: bends (about `x`) for which a rod is drawn.
struct Ram<'a> { p: Vec3, mouth: Vec3, q: Vec3, jp: J, jq: J, rb: f32, rr: f32, x: Vec3, h: Vec3, flex: &'a [f32], shell: (Mat, Rgb) }
impl Ram<'_> {
    fn put(&self, k: &mut Kit, imp: f32, last: u8) {
        let d = (self.mouth - self.p).normalize_or(Vec3::NEG_Y); let l = self.mouth.distance(self.p); let (rb, rr) = (self.rb, self.rr);
        let q0 = face(d, self.x.cross(d)); let s = if rb > 0.02 { 14 } else { 8 };
        let m = dye(lathe(&[vec2(0.0, 0.0), vec2(rb * 0.80, 0.0), vec2(rb, rb * 0.25), vec2(rb, l - rb * 1.1)], s).rot(q0).at(self.p), self.shell.0, self.shell.1);
        let g = dye(lathe(&[vec2(rb, l - rb * 1.12), vec2(rb * 1.18, l - rb * 1.08), vec2(rb * 1.18, l - rb * 0.30), vec2(rb * 0.98, l), vec2(rr * 0.9, l)], s).rot(q0).at(self.p), Mat::GunMetal, IRON);
        k.bone(m.with(g), self.jp, imp, last); let across = Quat::from_rotation_arc(Vec3::X, self.x.normalize_or(Vec3::X)); let near = if rb > 0.021 { last.min(1) } else { 0 }; k.bone(dye(drum(Vec3::ZERO, rb * 0.72, rb * 1.25, 8).rot(across).at(self.p), Mat::GunMetal, IRON), self.jp, imp * 0.6, near);
        let a = self.mouth - d * rr; let q = self.q; let e = (q - a).normalize_or(d); let mid = (a + q) * 0.5; let mut m = MeshData::new();
        for f in self.flex { let t = Quat::from_axis_angle(across * Vec3::X, *f); let n = t.inverse() * (self.h + t * (q - self.h) - a).normalize_or(e); let t = Quat::from_rotation_arc(e, n); m.append(&dye(rod(a, q, rr, s.min(12)).map(|v| { let p = v.p(); if (p - mid).dot(e) > 0.0 { v.pos = (q + t * (p - q)).into() } }), Mat::MetalBare, CHROME)); }
        // the two end rings only: nothing in between can bend, each ring follows its own part
        m.skin = m.verts.iter().map(|v| { let mut w = [0.0; JN]; w[if (v.p() - mid).dot(e) < 0.0 { self.jp } else { self.jq } as usize] = 1.0; pack(&w) }).collect(); k.parts.push(Part { m, name: "", imp, last, chart: false });
        k.bone(dye(drum(Vec3::ZERO, rr * 1.55, rr * 1.15, if rr > 0.017 { 16 } else { 9 }).rot(across).at(q), Mat::GunMetal, STEEL), self.jq, imp * 0.6, near);
    }
}
/// Hose with slack along `path`; `w(t)` gives the joints it follows at 0..1 of its length. Ends in steel fittings that stay with the first and last joint.
fn hose(k: &mut Kit, path: &[Vec3], r: f32, n: usize, segs: u32, ends: (J, J), w: impl Fn(f32) -> [f32; JN], last: u8) {
    let p = curve(path, n); let m = dye(cord(&p, r, segs), Mat::Rubber, HOSE); let mut len = vec![0.0f32]; for i in 1..p.len() { len.push(len[i - 1] + p[i].distance(p[i - 1])) } let tot = len[len.len() - 1].max(1e-4);
    k.custom(m, false, |q| { let i = (0..p.len()).min_by(|a, b| p[*a].distance_squared(q).total_cmp(&p[*b].distance_squared(q))).unwrap_or(0); w(len[i] / tot) }, 0.6, last);
    let e = p.len() - 1; for (a, b, j) in [(p[0], p[1], ends.0), (p[e], p[e - 1], ends.1)] { let d = (b - a).normalize_or(Vec3::Y); k.bone(dye(lathe(&[vec2(0.0, -r), vec2(r * 1.55, -r), vec2(r * 1.55, r * 0.9), vec2(r * 1.25, r * 1.0), vec2(r * 1.25, r * 3.2), vec2(r * 0.9, r * 3.4)], 6).rot(face(d, Vec3::Z)).at(a), Mat::GunMetal, STEEL), j, 0.3, (r > 0.01) as u8) }
}
fn mix(a: J, b: J, t: f32) -> [f32; JN] { let mut w = [0.0; JN]; w[a as usize] += 1.0 - t; w[b as usize] += t; w }

/// From arm space into the bind pose; s = 1 right, -1 left.
fn hung(m: MeshData, s: f32) -> MeshData { m.rz(AD.x.atan2(-AD.y) * s).at(vec3(SH.x * s, SH.y, 0.008)) }
fn hung_p(p: Vec3, s: f32) -> Vec3 { Quat::from_rotation_z(AD.x.atan2(-AD.y) * s) * p + vec3(SH.x * s, SH.y, 0.008) }
/// Hand point: (along the arm, away from the palm, towards the thumb).
fn hp(s: f32, a: f32, v: f32, f: f32) -> Vec3 { vec3(v * s, -a, -f) }

/// Stencil figure built from seven strokes, h tall, facing +Z.
fn figure(d: usize, h: f32) -> MeshData {
    let on = [0b1110111u8, 0b0100100, 0b1011101, 0b1101101, 0b0101110, 0b1101011, 0b1111011, 0b0100101, 0b1111111, 0b1101111][d % 10]; let (w, t) = (h * 0.50, h * 0.17); let mut m = MeshData::new();
    for (i, (x, y, v)) in [(0.0, 0.5, false), (-0.5, 0.25, true), (0.5, 0.25, true), (0.0, 0.0, false), (-0.5, -0.25, true), (0.5, -0.25, true), (0.0, -0.5, false)].into_iter().enumerate() { if on >> i & 1 == 0 { continue } let (a, b) = if v { (t, h * 0.5 - t * 0.35) } else { (w - t * 0.35, t) }; m.append(&extrude(&rect(a, b), 0.0016, 0.0).at(vec3(x * w, y * (h - t), 0.0))); }
    m
}

/// Importance of parts that stay whole at the first far level: boom, plates at its ends, hook. Thinned, they fall to splinters, and they are what he is known by.
const WHOLE1: f32 = 99.0;
/// Turns the mark into the share that `Kit::finish` needs for it. `spare` triangles are set aside with them: parts too simple to be thinned take a little more than their share, and the level has to stay under its limit.
fn keep_whole(k: &mut Kit, spare: f32) {
    let t = super::LOD_TRIS[0] as f32; let held = |p: &Part| p.imp == WHOLE1; let n: f32 = k.parts.iter().filter(|p| held(p)).map(|p| p.m.tris() as f32 + 1.0).sum(); if n < 1.0 { return }
    let free: f32 = k.parts.iter().filter(|p| p.last >= 1 && !held(p)).map(|p| area(&p.m).powf(0.8) * p.imp).sum(); let tot = free / (1.0 - (n + spare) / t).max(0.2);
    for p in &mut k.parts { if p.imp == WHOLE1 { p.imp = tot * (p.m.tris() as f32 + 1.0) * (1.0 + spare / n) / t / area(&p.m).powf(0.8).max(1e-6) } }
}
pub fn davit() -> Kit {
    named().0
}
/// All levels. The first two come from the kit. In the third only the limbs are one wrapped skin: whatever he is known by would melt into his back there, so it is laid on as closed pieces of a few triangles. The last is made of such pieces alone.
pub fn levels(targets: &[usize]) -> Vec<MeshData> {
    let (k, blocks) = named(); let mut body = vec![]; let (mut v, mut i) = (0usize, 0usize);
    for (n, p) in k.parts.iter().enumerate() {
        let b = blocks.iter().rev().find(|b| b.1 <= n).map_or("", |b| b.0); let j = p.m.skin.first().map_or(0, |s| s.joints[0]); let (nv, ni) = (p.m.verts.len(), p.m.idx.len());
        let alone = match b { "boom" | "drum" | "torso" => true, "head" => j == J::Head as u8 && p.m.bounds().1.y > 1.665, "arm_r" => j != J::ClavR as u8, "leg_l" | "leg_r" => p.m.verts.first().is_some_and(|v| v.mat == Mat::MetalBare as u8), _ => false }; if p.last >= 2 && !alone { body.push((v, nv, i, ni)) } v += nv; i += ni;
    }
    let mut o = k.finish(&targets[..targets.len().min(1)]); if targets.len() < 2 { return o }
    if let Some(m) = o.get_mut(1) { repainted(m) }
    let mut src = MeshData::new(); if let Some(l) = o.first() { for (v, nv, i, ni) in body { if v + nv > l.skin.len() || i + ni > l.idx.len() { continue } src.append(&MeshData { verts: l.verts[v..v + nv].to_vec(), idx: l.idx[i..i + ni].iter().map(|x| x - v as u32).collect(), skin: l.skin[v..v + nv].to_vec() }); } }
    let mut w = super::shell::wrap(&src, 0.0165); plain(&mut w);
    for (n, t) in targets[1..].iter().enumerate() { let e = far(n == 0); if n > 0 { o.push(e); continue } let room = t.saturating_sub(e.tris()); let mut ask = room; let mut m = super::shell::shell_lod(&w, ask); for _ in 0..4 { if m.tris() <= room { break } ask = ask.saturating_sub(m.tris() - room + 2); m = super::shell::shell_lod(&w, ask) } let mut m = borders(&m, &w); m.append(&e); o.push(m) }
    o
}
/// Thinned castings keep the points on their edges, and those are the chipped ones: from 11 m on the housing was bare steel. They get their paint back.
fn repainted(m: &mut MeshData) {
    let back = Quat::from_rotation_z(AD.x.atan2(-AD.y)); let arm = move |p: Vec3| back * (p - vec3(-SH.x, SH.y, 0.008));
    for (v, s) in m.verts.iter_mut().zip(&m.skin) { if v.mat != Mat::GunMetal as u8 { continue } let (p, j) = (v.p(), s.joints[0]);
        let (d, c) = if j == J::Head as u8 { (f_head(p), NAVY) } else if j == J::ClavL as u8 { (if house_ring(p) < 0.004 { 1.0 } else { f_house(p) }, BONE) } else if j == J::ClavR as u8 { (f_cap(p), BONE) } else if j == J::ForeArmL as u8 { (f_fore(arm(p)), BONE) } else { continue };
        if d.abs() < 0.0075 { v.mat = Mat::MetalPainted as u8; v.col = [c[0], c[1], c[2], v.col[3]]; v.flags = v.flags & 3 | home(c) } }
}
const PLAIN: [(Rgb, Mat); 4] = [(NAVY, Mat::MetalPainted), (BONE, Mat::MetalPainted), (IRON, Mat::MetalPainted), (STEEL, Mat::GunMetal)];
/// Which of the four plain colours a painted, worn, dirty one belongs to: by hue first, then by brightness.
fn tone(c: [u8; 4]) -> usize { let v = |c: [u8; 3]| Vec3::from(c.map(|x| x as f32 / 255.0)); let a = v([c[0], c[1], c[2]]); let d = |p: Vec3| a.normalize_or(Vec3::ONE).distance_squared(p.normalize_or(Vec3::ONE)) * 4.0 + (a.length() - p.length()).powi(2) * 0.33; (0..PLAIN.len()).min_by(|i, j| d(v(PLAIN[*i].0)).total_cmp(&d(v(PLAIN[*j].0)))).unwrap_or(0) }
/// The one plain colour of the limbs that would only be speckled by their rams and pins: the big arm from housing to wrist, its hand, the legs below the knee.
fn one_tone(s: &SkinAttr) -> Option<usize> { let j = (0..4).max_by_key(|k| s.weights[*k]).map_or(0, |k| s.joints[k]); let of = |l: &[J]| l.iter().any(|x| *x as u8 == j); if of(&[J::ClavL, J::UpArmL, J::ForeArmL]) { Some(1) } else if of(&[J::HandL, J::FingersL, J::Fingers2L, J::ThumbL]) { Some(2) } else if of(&[J::ShinL, J::ShinR, J::FootL, J::FootR, J::ToeL, J::ToeR]) { Some(0) } else { None } }
/// The wrapped skin in plain colours: every point takes one of the four, then the one most of its neighbours have, so that chips and bolts leave no specks.
fn plain(m: &mut MeshData) {
    let mut t: Vec<usize> = m.verts.iter().map(|v| tone(v.col)).collect();
    for _ in 0..3 { let mut n = vec![[0u16; PLAIN.len()]; t.len()]; for (i, k) in t.iter().enumerate() { n[i][*k] += 2 } for c in m.idx.chunks_exact(3) { for a in 0..3 { for b in [1, 2] { n[c[a] as usize][t[c[(a + b) % 3] as usize]] += 1 } } } for (i, k) in t.iter_mut().enumerate() { let top = n[i].iter().copied().max().unwrap_or(0); if n[i][*k] < top { *k = n[i].iter().position(|x| *x == top).unwrap_or(*k) } } }
    for (k, s) in t.iter_mut().zip(&m.skin) { if let Some(c) = one_tone(s) { *k = c } }
    for (v, k) in m.verts.iter_mut().zip(t) { let (c, mat) = PLAIN[k]; v.col = [c[0], c[1], c[2], v.col[3]]; v.mat = mat as u8; v.flags = v.flags & 3 | home(c) }
    // shins: rams and gaps behind them bend the skin's normals every few centimetres, which glitters from afar; lit like one round post instead
    for (v, s) in m.verts.iter_mut().zip(&m.skin) { let p = v.p(); if (s.joints[0] == J::ShinL as u8 || s.joints[0] == J::ShinR as u8) && (0.11..0.53).contains(&p.y) { let r = vec3(p.x - leg_x(p.y) * p.x.signum(), 0.0, p.z - shin_z(p.y)); let n = v.n(); v.set_n((n * 0.15 + r.normalize_or(n)).normalize_or(n)); v.col[3] = 214 } }
}
/// One plain colour per triangle: where its corners differ, the one that covers most of it on the full skin `w`. Points on a border are doubled, so nothing blends across it.
fn borders(m: &MeshData, w: &MeshData) -> MeshData {
    let mut o = MeshData::new(); let mut seen: std::collections::HashMap<(u32, usize), u32> = Default::default(); if m.skin.len() < m.verts.len() { return m.clone() }
    for c in m.idx.chunks_exact(3) { let v = [0, 1, 2].map(|k| m.verts[c[k] as usize]); let mut k = tone(v[0].col); if v.iter().any(|v| tone(v.col) != k) { let p = v.map(|v| v.p()); let mid = (p[0] + p[1] + p[2]) / 3.0; let mut n = [0u8; PLAIN.len()]; for (q, by) in [(mid, 2u8), (p[0].lerp(mid, 0.6), 1), (p[1].lerp(mid, 0.6), 1), (p[2].lerp(mid, 0.6), 1)] { if let Some(s) = w.verts.iter().min_by(|a, b| a.p().distance_squared(q).total_cmp(&b.p().distance_squared(q))) { n[tone(s.col)] += by } } let top = n.iter().copied().max().unwrap_or(0); k = n.iter().position(|x| *x == top).unwrap_or(k) }
        for (i, v) in c.iter().zip(v) { let id = *seen.entry((*i, k)).or_insert_with(|| { let (p, mat) = PLAIN[k]; let mut v = v; v.col = [p[0], p[1], p[2], v.col[3]]; v.mat = mat as u8; v.flags = v.flags & 3 | home(p); o.verts.push(v); o.skin.push(m.skin[*i as usize]); o.verts.len() as u32 - 1 }); o.idx.push(id) } }
    o
}
/// Flat convex face through `q`, turned away from `c`.
fn facet(q: &[Vec3], c: Vec3) -> MeshData { let mut m = MeshData::new(); if q.len() < 3 { return m } let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y); let out = n.dot(q[0] - c) > 0.0; for p in q { m.verts.push(Vertex::new(*p, if out { n } else { -n }, Vec2::ZERO)) } for i in 1..q.len() as u32 - 1 { m.idx.extend(if out { [0, i, i + 1] } else { [0, i + 1, i] }) } m }
/// What stands out against the sky from far away, simpler than it is and a little overdrawn: a box for a head, the drum on the collar beside it, a thin boom of even width, the hook hanging free below its tip.
/// The drum sits on the chest here, not on the head: the head turns by 20 degrees either way and must not touch it. No rope from the tip to it: at this size that is a line to a float.
pub const FAR_DRUM: Vec3 = Vec3::new(-0.118, 1.648, 0.022);
fn far(near: bool) -> MeshData {
    let mut o = MeshData::new(); let mut put = |m: MeshData, mat: Mat, c: Rgb, glow: u8, w: &dyn Fn(Vec3) -> [f32; JN]| { let mut m = flat(m, mat, c); for v in &mut m.verts { v.col[3] = 226; v.emis = glow } m.skin = m.verts.iter().map(|v| pack(&w(v.p()))).collect(); o.append(&m); };
    let (head, chest) = (|_: Vec3| mix(J::Head, J::Head, 0.0), |_: Vec3| mix(J::Chest, J::Chest, 0.0)); let (x, up) = (Vec3::X, Vec3::Y);
    // head: the housing in its real width and depth, lamps, vent
    let c = HEAD; put(stick(vec3(0.050, 1.650, c.z), vec3(0.050, 1.804, c.z), vec2(0.072, 0.096), vec2(0.072, 0.093), x), Mat::MetalPainted, NAVY, 0, &head);
    let lamps: &[(f32, f32, f32)] = if near { &[(0.024, -0.032, 0.0120), (0.061, -0.015, 0.0120), (0.098, 0.002, 0.0120)] } else { &[] };
    for (a, b, w) in lamps { let p = c + vec3(*a, *b, -0.096); put(stick(p - up * 0.028, p + up * 0.028, vec2(*w, 0.008), vec2(*w, 0.008), x), Mat::Plastic, AMBER, 14, &head) }
    if near { let p = c + vec3(0.062, -0.004, 0.094); put(stick(p - up * 0.042, p + up * 0.042, vec2(0.040, 0.005), vec2(0.040, 0.005), x), Mat::GunMetal, STEEL, 0, &head) }
    // drum: rope between two dark discs, resting on the collar plate
    let d = FAR_DRUM; put(stick(vec3(-0.128, 1.520, d.z), vec3(-0.128, 1.606, d.z), vec2(0.008, 0.052), vec2(0.008, 0.046), x), Mat::MetalPainted, NAVY, 0, &chest); let n = if near { 10 } else { 6 }; let turned = |p: &[Vec2]| lathe(p, n).rx(PI * 0.5).at(d);
    put(turned(&[vec2(0.046, -0.040), vec2(0.046, 0.040)]), Mat::Fabric, ROPE, 0, &chest); put(turned(&[vec2(0.0, -0.040), vec2(0.046, -0.040)]).with(turned(&[vec2(0.046, 0.040), vec2(0.0, 0.040)])), Mat::MetalPainted, IRON, 0, &chest);
    // trunk: the eight-cornered section he is built on, breastplate and body meeting in one straight edge
    let at = |i: usize, y: f32| if near || y <= 1.300 { corner(i, y, 0.0) } else { corner(i, 1.300, 0.0).lerp(corner(i, 1.530, 0.0), (y - 1.300) / 0.230) }; let (hi, side): (&[f32], &[f32]) = if near { (&[1.394, 1.455, 1.530], &[1.180, 1.300, 1.455, 1.530]) } else { (&[1.394, 1.530], &[1.180, 1.300, 1.530]) };
    let face = |i: usize, ys: &[f32]| { let mut m = MeshData::new(); for y in ys.windows(2) { let q = [at(i, y[0]), at((i + 1) % 8, y[0]), at((i + 1) % 8, y[1]), at(i, y[1])]; m.append(&facet(&q, vec3(0.0, 1.36, 0.01))); } m };
    let mut navy = MeshData::new(); let mut bone = MeshData::new(); for i in 0..8 { if i < 3 { navy.append(&face(i, &[1.180, 1.300, 1.394])); bone.append(&face(i, hi)); } else { navy.append(&face(i, side)); } }
    for y in [1.530f32, 1.180] { if !near && y < 1.5 { continue } let q: [Vec3; 8] = std::array::from_fn(|i| corner(i, y, 0.0)); navy.append(&facet(&q, vec3(0.0, 1.36, 0.01))); } put(navy, Mat::MetalPainted, NAVY, 0, &chest); put(bone, Mat::MetalPainted, BONE, 0, &chest);
    if near { let z = corner(1, 1.32, 0.0).z; put(stick(vec3(0.005, 1.262, z), vec3(0.005, 1.378, z), vec2(0.100, 0.007), vec2(0.100, 0.007), x), Mat::GunMetal, mul_rgb(STEEL, 0.80), 0, &chest); let (o, y) = (vec3(0.079, 1.448, 0.1520), vec3(-0.10, 1.0, 0.0).normalize()); put(stick(o - y * 0.041, o + y * 0.041, vec2(0.034, 0.008), vec2(0.034, 0.008), x), Mat::MetalPainted, MEND, 0, &chest) }
    // boom of even width, its foot on the bracket
    let foot = vec3(0.140, 1.146, 0.206); let e = (TIP - foot).normalize_or(up); put(stick(foot - e * 0.020, TIP - e * 0.004, vec2(0.026, 0.021), vec2(0.024, 0.021), Vec3::Z.cross(e)), Mat::MetalPainted, CRANE, 0, &chest);
    if near { put(stick(vec3(0.072, 1.236, 0.130), vec3(0.090, 1.216, 0.196), vec2(0.040, 0.034), vec2(0.030, 0.028), x), Mat::MetalPainted, IRON, 0, &chest) }
    // hook: dark, clearly thicker than it is, 5 cm of air under the tip; the standing pose with a rifle carries it 6 cm further left than it is here, and 0.42 is the limit
    let sway = |_: Vec3| mix(J::Chest, J::Back1, SWAY); let h = vec3(-0.3145, 1.624, TIP.z); if near { put(rod(vec3(-0.3235, 1.682, TIP.z), h, 0.0050, 3), Mat::Fabric, ROPE, 0, &sway) } put(stick(h - up * 0.043, h, vec2(0.030, 0.024), vec2(0.026, 0.021), x), Mat::MetalPainted, IRON, 0, &sway);
    let p = if near { vec![vec3(0.0, -0.040, 0.0), vec3(0.032, -0.070, 0.0), vec3(0.028, -0.106, 0.0), vec3(-0.004, -0.124, 0.0), vec3(-0.034, -0.108, 0.0), vec3(-0.037, -0.082, 0.0)] } else { vec![vec3(0.0, -0.040, 0.0), vec3(0.034, -0.086, 0.0), vec3(-0.004, -0.122, 0.0), vec3(-0.036, -0.088, 0.0)] };
    put(tube(&p.iter().map(|q| h + vec3(q.x * 0.77, q.y * 0.92, 0.0)).collect::<Vec<_>>(), &[if near { 0.0140 } else { 0.0165 }], if near { 4 } else { 3 }), Mat::GunMetal, IRON, 0, &sway);
    // furthest of all: no skin is left that would hold together, so every limb is one box on one joint
    if !near {
        let on = |j: J| move |_: Vec3| mix(j, j, 0.0); let lamp = c + vec3(0.061, -0.015, -0.104); put(facet(&[lamp + vec3(-0.049, -0.028, 0.0), lamp + vec3(0.049, -0.028, 0.0), lamp + vec3(0.049, 0.028, 0.0), lamp + vec3(-0.049, 0.028, 0.0)], c), Mat::Plastic, AMBER, 14, &head);
        put(stick(vec3(0.0, 1.500, 0.004), vec3(0.0, 1.660, 0.0), vec2(0.082, 0.075), vec2(0.060, 0.052), x), Mat::MetalPainted, IRON, 0, &chest); put(stick(vec3(0.0, 0.895, 0.004), vec3(0.0, 1.215, 0.008), vec2(0.128, 0.088), vec2(0.066, 0.060), x), Mat::MetalPainted, IRON, 0, &on(J::Hips));
        for (s, th, sh, ft) in [(1.0f32, J::ThighR, J::ShinR, J::FootR), (-1.0, J::ThighL, J::ShinL, J::FootL)] { let p = |y: f32, z: f32| vec3(leg_x(y) * s, y, z); for (m, j) in [(stick(p(0.965, 0.0), p(0.485, -0.004), vec2(0.060, 0.054), vec2(0.056, 0.042), x), th), (stick(p(0.505, -0.006), p(0.040, 0.012), vec2(0.064, 0.050), vec2(0.038, 0.034), x), sh), (stick(vec3(0.115 * s, 0.026, -0.190), vec3(0.115 * s, 0.026, 0.104), vec2(0.051, 0.026), vec2(0.051, 0.026), x), ft)] { put(m, Mat::MetalPainted, NAVY, 0, &on(j)) } }
        put(stick(vec3(CAP.x, 1.440, CAP.z), vec3(CAP.x, 1.508, CAP.z), vec2(0.064, 0.064), vec2(0.048, 0.052), x), Mat::MetalPainted, BONE, 0, &on(J::ClavR)); put(stick(vec3(HOUSE.x, 1.424, HOUSE.z), vec3(HOUSE.x, 1.520, HOUSE.z), vec2(0.096, 0.092), vec2(0.076, 0.078), x), Mat::MetalPainted, BONE, 0, &on(J::ClavL));
        for (a, b, ha, hb, j, col) in [(vec3(0.0, -0.020, 0.0), vec3(0.0, -0.330, 0.0), vec2(0.066, 0.060), vec2(0.070, 0.056), J::UpArmL, BONE), (vec3(-0.004, -0.310, 0.0), vec3(-0.010, -0.480, 0.0), vec2(0.068, 0.070), vec2(0.088, 0.092), J::ForeArmL, BONE), (vec3(-0.010, -0.480, 0.0), vec3(0.016, -0.735, 0.0), vec2(0.080, 0.080), vec2(0.020, 0.050), J::HandL, IRON)] { put(hung(stick(a, b, ha, hb, x), -1.0), Mat::MetalPainted, col, 0, &on(j)) }
    }
    // right arm: plain bars, thick enough to stay an arm
    let w = if near { 0.021 } else { 0.028 }; for (a, b, k, j, col) in [(vec3(0.0, 0.005, 0.0), vec3(0.0, ELB, 0.0), 1.0f32, J::UpArmR, GRAPHITE), (vec3(0.0, ELB + 0.014, 0.0), vec3(0.0, -0.530, 0.0), 0.95, J::ForeArmR, GRAPHITE), (vec3(0.0, -0.520, 0.0), vec3(0.006, -0.700, -0.006), 0.85, J::HandR, IRON)] { let s = vec2(w, w * 1.25) * k; put(hung(stick(a, b, s * 1.05, s * 0.90, x), 1.0), Mat::MetalPainted, col, 0, &|_| mix(j, j, 0.0)) }
    o
}
/// The same with the block list for the bake: name and index of its first part, in order; a block ends where the next one starts.
/// `boom` holds hook and ropes, and every arm its hose: these move against the trunk, so nothing may be shaded by them.
pub fn named() -> (Kit, Vec<(&'static str, usize)>) {
    let mut k = Kit::default(); let mut n = vec![]; let all: [(&'static str, fn(&mut Kit)); 11] = [("head", head), ("drum", cable_drum), ("torso", chest), ("waist", waist), ("leg_r", |k| leg(k, 1.0)), ("foot_r", |k| foot(k, 1.0)), ("leg_l", |k| leg(k, -1.0)), ("foot_l", |k| foot(k, -1.0)), ("arm_r", small_arm), ("arm_l", big_arm), ("boom", boom)];
    for (name, f) in all { n.push((name, k.parts.len())); f(&mut k) } keep_whole(&mut k, 260.0); (k, n)
}

// ---------- head: a winch housing. Block with three lamps on his right, cable drum on his left, both on a turning ring
/// Middle of the winch housing, and the drum's axis from there.
pub const HEAD: Vec3 = Vec3::new(0.0, 1.728, -0.008);
pub const DRUM: Vec3 = Vec3::new(-0.095, 0.004, 0.0);
fn head(k: &mut Kit) {
    let (c, dc) = (HEAD, DRUM); let f = f_head;
    let ch = chip(&f, 11, 0.28, |p| 0.35 * smoothstep(1.775, 1.795, p.y) * smoothstep(0.0, 0.03, p.x)); let vent = |p: Vec3| rbox(p - c, vec3(0.066, -0.004, 0.100), vec3(0.0412, 0.0452, 0.0132), 0.004); let cradle = |p: Vec3| { let q = p - c; (vec2(q.x - dc.x, q.y - dc.y).length() - 0.0765).max(q.z.abs() - 0.098) };
    let m = casting(&f, c - vec3(0.14, 0.10, 0.12), c + vec3(0.14, 0.09, 0.12), 0.0050, 820, Mat::MetalPainted, NAVY, &[zone(Mat::GunMetal, STEEL, ch), zone(Mat::GunPolymer, DARK, vent), zone(Mat::MetalPainted, IRON, cradle)]); k.bone(aged(m, 3, 0.12, &[(c + dc, 0.075)]), J::Head, 1.6, 3);
    // lamps: three sockets of their own, stepped, under one rain lip
    let mut m = MeshData::new(); let mut l = MeshData::new(); for (x, y) in [(0.028f32, -0.034f32), (0.063, -0.016), (0.098, 0.002)] { let z = if x > 0.09 { 0.012 } else { 0.0 }; m.append(&flat(blk(vec3(0.0285, 0.068, 0.026), 0.004).at(c + vec3(x, y, -0.099 + z)), Mat::GunMetal, IRON)); l.append(&flat(blk(vec3(0.0175, 0.054, 0.012), 0.005).at(c + vec3(x, y, -0.112 + z)), Mat::Plastic, AMBER).emissive(16)); } k.bone(l, J::Head, 1.4, 3);
    m.append(&flat(blk(vec3(0.114, 0.007, 0.052), 0.002).rx(-0.26).at(c + vec3(0.066, 0.047, -0.112)), Mat::MetalPainted, NAVY)); k.bone(m, J::Head, 1.0, 2);
    let mut m = MeshData::new(); for i in 0..4 { m.append(&flat(stick(Vec3::X * -0.038, Vec3::X * 0.038, vec2(0.0070, 0.0033), vec2(0.0070, 0.0033), Vec3::Z).rx(0.5).at(c + vec3(0.066, -0.034 + 0.020 * i as f32, 0.093)), Mat::GunMetal, STEEL)); } k.bone(m, J::Head, WHOLE1, 1); let mut m = MeshData::new(); for (x, y) in [(0.097f32, 0.052f32), (0.026, 0.052), (0.097, -0.060), (0.026, -0.060)] { m.append(&hex(c + vec3(x, y, 0.096), Vec3::Z, 0.0052, STEEL)); }
    let e: Vec<Vec3> = (0..=7).map(|i| { let a = PI * i as f32 / 7.0; c + vec3(0.064 + 0.025 * a.cos(), 0.063 + 0.030 * a.sin(), 0.030) }).collect(); m.append(&dye(cord(&e, 0.0070, 6), Mat::GunMetal, STEEL)); k.bone(m, J::Head, 0.5, 1); // the eye he was once lifted by
    // ball in a turning ring
    let y = |p: &[Vec2], n: u32| lathe(p, n).at(vec3(0.0, 0.0, 0.004)); k.bone(dye(y(&[vec2(0.050, 1.545), vec2(0.066, 1.572), vec2(0.070, 1.600), vec2(0.069, 1.618), vec2(0.084, 1.628), vec2(0.084, 1.656)], 16), Mat::MetalPainted, IRON), J::Head, 0.9, 3);
    let mut m = dye(y(&[vec2(0.098, 1.520), vec2(0.098, 1.574)], 16), Mat::MetalPainted, IRON); m.append(&dye(y(&[vec2(0.098, 1.574), vec2(0.111, 1.574), vec2(0.114, 1.577), vec2(0.114, 1.591), vec2(0.110, 1.595), vec2(0.080, 1.595), vec2(0.076, 1.584), vec2(0.060, 1.560)], 18), Mat::MetalPainted, IRON)); for i in 0..10 { let a = TAU * i as f32 / 10.0; m.append(&hex(vec3(0.0955 * a.cos(), 1.595, 0.004 + 0.0955 * a.sin()), Vec3::Y, 0.0070, GRAPHITE)); } k.bone(aged(m, 4, 0.15, &[(vec3(0.0, 1.60, 0.0), 0.085)]), J::Chest, 0.9, 2);
}

// ---------- trunk: a dark frame with hard plates on it, seams between them, a flat back for the boom
/// Corner i (0..8, from his left round the front) of the trunk's section at height y, drawn in by `s`.
pub fn corner(i: usize, y: f32, s: f32) -> Vec3 {
    let t = [(1.180f32, 0.098f32, 0.078f32, 0.108f32), (1.300, 0.166, 0.128, 0.148), (1.455, 0.166, 0.128, 0.150), (1.536, 0.132, 0.100, 0.140)]; let k = (0..3).find(|k| y <= t[k + 1].0).unwrap_or(2); let u = (y - t[k].0) / (t[k + 1].0 - t[k].0); let (a, b) = (t[k], t[k + 1]);
    let (w, f, r) = (lerp(a.1, b.1, u) - s, lerp(a.2, b.2, u) - s, lerp(a.3, b.3, u) - s); let c = 0.046 - 0.4 * s; let l = if i < 2 || i >= 6 { w - 0.010 } else { w };
    match i { 0 => vec3(-l, y, c - f), 1 => vec3(c - l, y, -f), 2 => vec3(l - c, y, -f), 3 => vec3(l, y, c - f), 4 => vec3(l, y, r - c), 5 => vec3(l - c, y, r), 6 => vec3(c - l, y, r), _ => vec3(-l, y, r - c) }
}
fn cable_drum(k: &mut Kit) {
    let (c, dc) = (HEAD, DRUM); // seen end-on from both sides
    let zl = |p: &[Vec2], n: u32| lathe(p, n).rx(PI * 0.5).at(c + dc); let p: Vec<Vec2> = (0..=10).map(|i| vec2(if i % 2 == 0 { 0.0500 } else { 0.0560 }, -0.080 + 0.016 * i as f32)).collect(); let mut m = dye(zl(&p, 12), Mat::Fabric, ROPE); let mut discs = MeshData::new();
    for z in [-1.0f32, 1.0] { let (a, b) = if z < 0.0 { (-0.094, -0.084) } else { (0.084, 0.094) }; let (o, i) = if z < 0.0 { (a, b) } else { (b, a) }; let out = |v: [Vec2; 2]| if z < 0.0 { v } else { [v[1], v[0]] }; for (v, mat, col) in [(out([vec2(0.0, o), vec2(0.0610, o)]), Mat::MetalPainted, IRON), (out([vec2(0.0610, o), vec2(0.0680, o + 0.0025 * -z)]), Mat::GunMetal, STEEL), (out([vec2(0.0680, o + 0.0025 * -z), vec2(0.0680, i)]), Mat::GunMetal, STEEL), (out([vec2(0.0680, i), vec2(0.0480, i)]), Mat::MetalPainted, IRON)] { discs.append(&dye(zl(&v, 16), mat, col)); } let h = if z < 0.0 { -0.102 } else { 0.0935 }; m.append(&dye(zl(&[vec2(0.0, h), vec2(0.016, h), vec2(0.016, h + 0.0085), vec2(0.0, h + 0.0085)], 8), Mat::GunMetal, IRON)); for i in 0..5 { let a = TAU * (i as f32 + 0.25) / 5.0; m.append(&hole(c + dc + vec3(0.043 * a.cos(), 0.043 * a.sin(), 0.0945 * z), Vec3::Z * z, 0.0118)); } } for z in [-0.1015f32, 0.0985] { m.append(&flat(bar(&[(c + vec3(-0.006, 0.0, z), 0.017, 0.0035), (c + dc + vec3(0.006, -0.004, z), 0.012, 0.0035)], Vec3::Z, 0.0012), Mat::MetalPainted, IRON)); } k.bone(m, J::Head, 1.4, 3); k.bone(discs, J::Head, WHOLE1, 3); // bearing arms, front and rear
}
fn chest(k: &mut Kit) {
    let mid = vec3(0.0, 1.36, 0.01); let core: Vec<[Vec3; 8]> = [1.176f32, 1.300, 1.455, 1.530].iter().map(|y| std::array::from_fn(|i| corner(i, *y, 0.011))).collect(); let mut m = flat(body8(&core), Mat::MetalPainted, DARK); m.append(&flat(blk(vec3(0.372, 0.066, 0.088), 0.010).at(vec3(0.0, 1.448, 0.008)), Mat::MetalPainted, IRON)); k.bone(m, J::Chest, 1.2, 3);
    // a plate through some corners of the section, ends drawn in for the seam
    let pl = |ys: &[f32], ids: &[usize]| -> Vec<Vec<Vec3>> { ys.iter().map(|y| { let mut p: Vec<Vec3> = ids.iter().map(|i| corner(*i, *y, 0.0)).collect(); let n = p.len(); let (a, b) = ((p[1] - p[0]).normalize_or(Vec3::X), (p[n - 2] - p[n - 1]).normalize_or(Vec3::X)); p[0] += a * 0.0055; p[n - 1] += b * 0.0055; p }).collect() };
    let mut m = soil(sheet(&pl(&[1.394, 1.455, 1.527], &[0, 1, 2, 3]), mid, 0.013, false, WHOLE, BONE), 1.440, 1.392, 7); m.append(&sheet(&pl(&[1.272, 1.300, 1.455, 1.527], &[4, 5, 6, 7]), mid, 0.013, false, WHOLE, NAVY));
    m.append(&sheet(&pl(&[1.187, 1.246], &[0, 1, 2, 3]), mid, 0.013, false, WHOLE, NAVY)); m.append(&sheet(&pl(&[1.187, 1.258], &[4, 5, 6, 7]), mid, 0.013, false, WHOLE, NAVY)); for i in [[3usize, 4], [7, 0]] { m.append(&sheet(&pl(&[1.187, 1.300, 1.400], &i), mid, 0.013, false, WHOLE, NAVY)); }
    for i in [[0usize, 1], [2, 3]] { let mut g = pl(&[1.260, 1.300, 1.380], &i); for r in &mut g { let (e, d) = if i[0] == 0 { (1, 0.012) } else { (0, -0.012) }; r[e].x += d; } m.append(&sheet(&g, mid, 0.013, false, WHOLE, NAVY)); } // the two sides of the grille
    k.bone(aged(m, 5, 0.16, &[(vec3(-0.19, 1.44, 0.0), 0.10), (vec3(0.19, 1.44, 0.0), 0.075), (vec3(0.0, 1.15, 0.0), 0.075)]), J::Chest, 1.6, 3);
    let mut m = MeshData::new(); for i in 0..5 { let y = 1.273 + 0.0235 * i as f32; let z = corner(1, y, 0.0).z; m.append(&flat(blk(vec3(0.202, 0.015, 0.004), 0.0012).rx(-0.75).at(vec3(0.005, y, z + 0.006)), Mat::GunMetal, STEEL)); } m.append(&flat(blk(vec3(0.009, 0.122, 0.006), 0.0015).at(vec3(0.005, 1.320, corner(1, 1.32, 0.0).z - 0.003)), Mat::GunMetal, IRON)); k.bone(m, J::Chest, 0.8, 2);
    let mut m = MeshData::new(); for x in [-1.0f32, 1.0] { for (y, z) in [(1.420f32, -1.0f32), (1.500, -1.0), (1.500, 1.0), (1.292, 1.0)] { let i = match (x > 0.0, z > 0.0) { (false, false) => 1, (true, false) => 2, (true, true) => 5, _ => 6 }; let p = corner(i, y, 0.0) - Vec3::X * x * 0.012; m.append(&hex(p, vec3(0.0, if y > 1.455 { 0.25 } else { 0.0 }, z), 0.0070, STEEL)); } }
    for i in 0..4 { m.append(&flat(blk(vec3(0.072, 0.0065, 0.010), 0.002).at(vec3(-0.060, 1.310 + 0.018 * i as f32, 0.150)), Mat::GunMetal, IRON)); } k.bone(m, J::Chest, 0.5, 1); // exhaust slats
    { let mut w = MeshData::new(); w.append(&worn(&pl(&[1.394, 1.455, 1.527], &[0, 1, 2, 3]), mid, 501, 18, 0)); w.append(&worn(&pl(&[1.272, 1.455, 1.527], &[4, 5, 6, 7]), mid, 502, 18, 0)); w.append(&worn(&pl(&[1.187, 1.246], &[0, 1, 2, 3]), mid, 503, 8, 0)); for (i, q) in [[3usize, 4], [7, 0]].into_iter().enumerate() { w.append(&worn(&pl(&[1.187, 1.300, 1.400], &q), mid, 504 + i as u64, 7, 0)); }
      w.append(&runs(&[(corner(1, 1.420, -0.0006) + Vec3::X * 0.012, Vec3::NEG_Z, 0.022), (corner(2, 1.420, -0.0006) - Vec3::X * 0.012, Vec3::NEG_Z, 0.026), (corner(6, 1.500, -0.0006) + Vec3::X * 0.012, Vec3::Z, 0.040), (corner(5, 1.500, -0.0006) - Vec3::X * 0.012, Vec3::Z, 0.030)])); k.bone(w, J::Chest, 0.3, 0) }
    // hatch in the breastplate: hinge above, one catch below
    { let q = |y: f32| { let z = corner(1, y, -0.0045).z; vec![vec3(0.004, y, z), vec3(0.090, y, z)] }; let mut m = soil(sheet(&[q(1.406), q(1.455), q(1.498)], mid, 0.0075, false, WHOLE, mul_rgb(BONE, 0.95)), 1.440, 1.392, 9); for x in [0.022f32, 0.072] { m.append(&dye(drum(vec3(x, 1.5015, corner(1, 1.5015, -0.0060).z), 0.0058, 0.0105, 7), Mat::GunMetal, IRON)); } m.append(&flat(blk(vec3(0.013, 0.022, 0.009), 0.002).at(vec3(0.047, 1.416, corner(1, 1.416, -0.0080).z)), Mat::GunMetal, IRON)); k.bone(aged(m, 10, 0.12, &[(vec3(0.047, 1.502, -0.13), 0.028)]), J::Chest, 0.8, 2) }
    // collar: a low plate only where the big shoulder leans on him
    let g: Vec<Vec<Vec3>> = [0.0f32, 1.0].iter().map(|v| (0..7).map(|i| { let u = i as f32 / 6.0; let a = lerp(-1.05, 0.80, u); let h = 0.028 + 0.062 * smoothstep(0.0, 0.35, u) * smoothstep(1.0, 0.65, u); let r = 0.128 + 0.008 * v; vec3(-r * a.cos(), 1.528 + h * v, 0.004 + r * a.sin()) }).collect()).collect(); k.bone(aged(sheet(&g, vec3(0.0, 1.56, 0.0), 0.009, true, WHOLE, NAVY), 6, 0.14, &[]), J::Chest, 1.0, 2);
    // the mend: a panel off another machine, a little crooked
    let (x, y) = (vec3(1.0, 0.10, 0.0).normalize(), vec3(-0.10, 1.0, 0.0).normalize()); let o = vec3(0.079, 1.448, 0.1565); let q = |a: f32, b: f32| o + x * a * 0.034 + y * b * 0.041; let m = sheet(&[vec![q(-1.0, -1.0), q(1.0, -1.0)], vec![q(-1.0, 1.0), q(1.0, 1.0)]], o - Vec3::Z * 0.1, 0.007, false, WHOLE, MEND); k.bone(aged(m, 8, 0.25, &[]), J::Chest, WHOLE1, 2); let mut m = MeshData::new(); for i in 0..3 { m.append(&flat(blk(vec3(0.044, 0.0065, 0.006), 0.002).rz(0.10).at(o + y * (i as f32 - 1.0) * 0.017), Mat::MetalPainted, mul_rgb(MEND, 0.86))); } for (a, b) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] { m.append(&hex(q(a * 0.82, b * 0.84), Vec3::Z, 0.0046, STEEL)); } k.bone(aged(m, 8, 0.25, &[]), J::Chest, 0.3, 0);
}

// ---------- waist and pelvis
fn waist(k: &mut Kit) {
    let p: Vec<Vec2> = (0..=10).map(|i| vec2(0.058 - 0.009 * (i % 2) as f32, 1.030 + 0.0155 * i as f32)).collect(); k.custom(dye(lathe(&p, 12).at(vec3(0.0, 0.0, 0.008)), Mat::Rubber, DARK), false, |q| { let a = smoothstep(1.03, 1.095, q.y); let b = smoothstep(1.110, 1.180, q.y); let mut w = mix(J::Hips, J::Spine, a); for x in &mut w { *x *= 1.0 - b } w[J::Chest as usize] += b; w }, 0.8, 3);
    for (x, z) in [(1.0f32, -0.050f32), (-1.0, -0.050), (1.0, 0.070), (-1.0, 0.070)] { Ram { p: vec3(0.074 * x, 1.022, z), mouth: vec3(0.074 * x, 1.112, z * 1.01), q: vec3(0.076 * x, 1.180, z * 1.03), jp: J::Hips, jq: J::Chest, rb: 0.0185, rr: 0.0120, x: Vec3::X, h: Vec3::ZERO, flex: &[0.0], shell: (Mat::MetalPainted, IRON) }.put(k, 1.0, 3) }
    let f = f_hips;
    let ch = chip(&f, 31, 0.30, |_| 0.0); let m = casting(&f, vec3(-0.17, 0.87, -0.13), vec3(0.17, 1.07, 0.14), 0.0056, 570, Mat::MetalPainted, IRON, &[zone(Mat::GunMetal, STEEL, ch)]); let mut m = aged(m, 9, 0.14, &[(vec3(0.07, 0.94, 0.0), 0.07), (vec3(-0.07, 0.94, 0.0), 0.07)]);
    m.append(&bolts(&f, &[(vec3(0.05, 1.018, 0.08), Vec3::Z), (vec3(-0.05, 1.018, 0.08), Vec3::Z), (vec3(0.05, 1.018, -0.08), Vec3::NEG_Z), (vec3(-0.05, 1.018, -0.08), Vec3::NEG_Z), (vec3(0.0, 0.94, 0.06), Vec3::Z), (vec3(0.0, 0.94, -0.06), Vec3::NEG_Z)], 0.0070, STEEL)); k.bone(m, J::Hips, 1.2, 3);
    hose(k, &[vec3(-0.110, 1.030, 0.085), vec3(-0.128, 1.075, 0.112), vec3(-0.112, 1.150, 0.130), vec3(-0.066, 1.205, 0.122)], 0.0085, 12, 7, (J::Hips, J::Chest), |t| mix(J::Hips, J::Chest, smoothstep(0.1, 0.9, t)), 1);
}

// ---------- legs
fn leg(k: &mut Kit, s: f32) {
    let (th, sh, ft) = if s > 0.0 { (J::ThighR, J::ShinR, J::FootR) } else { (J::ThighL, J::ShinL, J::FootL) }; let x = |y: f32| leg_x(y) * s; let sd = (s > 0.0) as u32 * 50;
    // thigh: two side beams, ties between them, one thick ram in the gap
    let mut m = MeshData::new(); let mut w = MeshData::new(); for c in [-1.0f32, 1.0] { let o = 0.056 * c; let g = |y: f32, z: f32| vec3(x(y) + o, y, z); m.append(&flat(bar(&[(g(0.985, 0.0), 0.0110, 0.030), (g(0.945, 0.0), 0.0130, 0.056), (g(0.800, -0.004), 0.0140, 0.060), (g(0.600, -0.004), 0.0125, 0.046), (g(0.510, -0.004), 0.0120, 0.043), (g(0.472, -0.004), 0.0110, 0.024)], Vec3::Z, 0.005), Mat::MetalPainted, NAVY));
        if c == s { for (y, r) in [(0.845f32, 0.021f32), (0.765, 0.019), (0.690, 0.017), (0.620, 0.014)] { w.append(&hole(g(y, -0.004) + Vec3::X * s * 0.0142, Vec3::X * s, r)); } } w.append(&dye(drum(g(0.510, -0.004) + Vec3::X * c * 0.013, 0.025, 0.004, 12), Mat::GunMetal, STEEL)); }
    m.append(&dye(drum(vec3(x(0.94), 0.940, 0.0), 0.048, 0.062, 14), Mat::MetalPainted, IRON)); m.append(&flat(blk(vec3(0.112, 0.030, 0.062), 0.006).at(vec3(x(0.875), 0.878, -0.004)), Mat::MetalPainted, IRON)); m.append(&flat(blk(vec3(0.112, 0.024, 0.016), 0.004).at(vec3(x(0.60), 0.592, -0.040)), Mat::MetalPainted, IRON)); k.bone(aged(m, 12 + sd, 0.14, &[(vec3(x(0.51), 0.51, 0.0), 0.075), (vec3(x(0.94), 0.94, 0.0), 0.070)]), th, 1.3, 3);
    w.append(&dye(drum(vec3(x(0.94) + 0.071 * s, 0.94, 0.0), 0.036, 0.006, 16), Mat::GunMetal, STEEL)); w.append(&hex(vec3(x(0.94) + 0.077 * s, 0.94, 0.0), Vec3::X * s, 0.015, IRON)); k.bone(w, th, 0.6, 1);
    Ram { p: vec3(x(0.87), 0.868, 0.004), mouth: vec3(x(0.67), 0.670, 0.030), q: vec3(x(0.43), 0.436, 0.060), jp: th, jq: sh, rb: if s < 0.0 { 0.0300 } else { 0.0245 }, rr: if s < 0.0 { 0.0200 } else { 0.0165 }, x: Vec3::X, h: vec3(x(0.51), 0.510, -0.004), flex: &[-0.25, -0.95, -1.70], shell: (Mat::MetalBare, STEEL) }.put(k, 1.3, 3);
    // shin: folded sheet with a window, on two struts
    let zc = shin_z; let mut m = dye(drum(vec3(x(0.51), 0.510, -0.004), 0.037, 0.041, 14), Mat::MetalPainted, IRON); for c in [-1.0f32, 1.0] { let g = |y: f32| vec3(x(y) + 0.030 * c, y, zc(y) + 0.004); m.append(&flat(bar(&[(g(0.500), 0.0085, 0.030), (g(0.420), 0.0085, 0.026), (g(0.180), 0.0080, 0.018), (g(0.090), 0.0080, 0.023), (g(0.070), 0.0075, 0.014)], Vec3::Z, 0.004), Mat::MetalPainted, IRON)); }
    for y in [0.40f32, 0.18] { m.append(&flat(blk(vec3(0.060, 0.022, 0.018), 0.004).at(vec3(x(y), y, zc(y) + 0.004)), Mat::MetalPainted, IRON)); } m.append(&flat(bar(&[(vec3(x(0.45), 0.462, 0.010), 0.012, 0.016), (vec3(x(0.43), 0.436, 0.066), 0.010, 0.012)], Vec3::Y, 0.004), Mat::MetalPainted, IRON)); k.bone(aged(m, 14 + sd, 0.14, &[(vec3(x(0.51), 0.51, 0.0), 0.07), (vec3(x(0.09), 0.09, 0.02), 0.06)]), sh, 1.2, 3);
    let g: Vec<Vec<Vec3>> = SHIN.iter().map(|&(y, w, f, b)| { let (o, z) = (x(y), zc(y)); [(-1.0f32, b), (-1.0, 0.020 - f), (-0.62, -f), (-0.36, -f), (0.36, -f), (0.62, -f), (1.0, 0.020 - f), (1.0, b)].iter().map(|(u, v)| vec3(o + w * u, y, z + v)).collect() }).collect();
    let mut m = sheet(&g, vec3(x(0.32), 0.32, zc(0.32) + 0.01), 0.007, true, &|p: Vec3| s > 0.0 && (p.x - x(p.y)).abs() < 0.020 && p.y > 0.215 && p.y < 0.330 && p.z < zc(p.y) - 0.03, NAVY); for (y, u) in [(0.445f32, 0.030f32), (0.445, -0.030), (0.182, 0.022), (0.182, -0.022)] { let f = if y > 0.4 { 0.0545 } else { 0.0450 }; if s < 0.0 && y > 0.4 { continue } m.append(&hex(vec3(x(y) + u, y, zc(y) - f), Vec3::NEG_Z, 0.0060, STEEL)); } k.bone(aged(m, 16 + sd, 0.16, &[]), sh, 1.2, 3); let mut g: Vec<Vec<Vec3>> = g[..3].iter().map(|r| r[1..7].to_vec()).collect();
    if s < 0.0 { // doubler, bolted on
        g = DOUBLER.iter().map(|&(y, w, f, _)| [(-1.0f32, 0.024 - f), (-0.62, -f), (-0.36, -f), (0.36, -f), (0.62, -f), (1.0, 0.024 - f)].iter().map(|(u, v)| vec3(x(y) + w * u, y, zc(y) + v)).collect()).collect();
        let mut m = sheet(&g, vec3(x(0.32), 0.32, zc(0.32) + 0.01), 0.009, false, WHOLE, NAVY); for (y, u) in [(0.442f32, 0.034f32), (0.442, -0.034), (0.268, 0.030), (0.268, -0.030)] { m.append(&hex(vec3(x(y) + u, y, zc(y) - if y > 0.4 { 0.0622 } else { 0.0612 }), Vec3::NEG_Z, 0.0078, STEEL)); } k.bone(aged(m, 17, 0.16, &[]), sh, 1.2, 3); }
    { let mut w = worn(&g, vec3(x(0.32), 0.32, zc(0.32) + 0.01), 510 + sd as u64, 10, 0); let f = if s < 0.0 { 0.0626 } else { 0.0549 }; w.append(&runs(&[(vec3(x(0.44) + 0.032, 0.442, zc(0.44) - f), Vec3::NEG_Z, 0.024), (vec3(x(0.44) - 0.032, 0.442, zc(0.44) - f), Vec3::NEG_Z, 0.034)])); k.bone(w, sh, 0.3, 0) }
    Ram { p: vec3(x(0.36), 0.385, 0.034), mouth: vec3(x(0.25), 0.236, 0.058), q: vec3(x(0.1), 0.100, 0.076), jp: sh, jq: ft, rb: if s < 0.0 { 0.0205 } else { 0.0165 }, rr: if s < 0.0 { 0.0136 } else { 0.0108 }, x: Vec3::X, h: vec3(x(0.09), 0.090, 0.020), flex: &[0.0], shell: (Mat::MetalBare, STEEL) }.put(k, 0.9, 2);
}
fn foot(k: &mut Kit, s: f32) {
    let (ft, to) = if s > 0.0 { (J::FootR, J::ToeR) } else { (J::FootL, J::ToeL) }; let sd = (s > 0.0) as u32 * 50;
    // foot: an outrigger pad, wide and square, with a hinged toe plate
    let turn = |m: MeshData| m.ry(-0.08 * s).at(vec3(0.110 * s, 0.0, 0.020)); let pad = |y0: f32, y1: f32, w: f32, z0: f32, z1: f32, c: f32| { let y = (y0 + y1) * 0.5; bar(&[(vec3(0.005 * s, y, z0), w, (y1 - y0) * 0.5), (vec3(0.005 * s, y, z1), w, (y1 - y0) * 0.5)], Vec3::Y, c) }; // drawn in on the inner side: the feet cross when he strafes
    let mut m = flat(pad(0.0, 0.012, 0.055, -0.102, 0.080, 0.002), Mat::Rubber, DARK); m.append(&flat(pad(0.012, 0.036, 0.058, -0.104, 0.084, 0.006), Mat::MetalPainted, NAVY)); m.append(&flat(bar(&[(vec3(0.0, 0.034, 0.004), 0.050, 0.060), (vec3(0.0, 0.052, 0.002), 0.030, 0.042), (vec3(0.0, 0.092, 0.0), 0.0205, 0.026), (vec3(0.0, 0.112, 0.0), 0.0205, 0.013)], Vec3::Z, 0.008), Mat::MetalPainted, IRON));
    for z in [-0.052f32, 0.044] { m.append(&flat(bar(&[(vec3(-0.048, 0.038, z), 0.004, 0.004), (vec3(-0.018, 0.050, z), 0.004, 0.016), (vec3(0.018, 0.050, z), 0.004, 0.016), (vec3(0.048, 0.038, z), 0.004, 0.004)], Vec3::Y, 0.001), Mat::MetalPainted, IRON)); } m.append(&flat(bar(&[(vec3(0.0, 0.045, 0.030), 0.010, 0.022), (vec3(0.0, 0.092, 0.054), 0.010, 0.013)], Vec3::Z, 0.004), Mat::MetalPainted, IRON));
    m.append(&dye(drum(vec3(0.0, 0.090, 0.0), 0.020, 0.043, 10), Mat::GunMetal, STEEL)); m.append(&dye(drum(vec3(0.005 * s, 0.026, -0.112), 0.013, 0.048, 8), Mat::GunMetal, STEEL)); for (a, b) in [(0.043f32, 0.068f32), (-0.043, 0.068), (0.043, -0.086), (-0.043, -0.086)] { m.append(&hex(vec3(a, 0.036, b), Vec3::Y, 0.0070, STEEL)); } k.bone(turn(aged(m, 18 + sd, 0.16, &[(vec3(0.0, 0.09, 0.0), 0.05)])), ft, 1.2, 3);
    let m = flat(bar(&[(vec3(0.005 * s, 0.026, -0.122), 0.057, 0.012), (vec3(0.005 * s, 0.025, -0.182), 0.057, 0.011), (vec3(0.005 * s, 0.021, -0.210), 0.049, 0.006)], Vec3::Y, 0.005), Mat::MetalPainted, NAVY).with(flat(bar(&[(vec3(0.005 * s, 0.007, -0.120), 0.054, 0.007), (vec3(0.005 * s, 0.007, -0.186), 0.054, 0.007), (vec3(0.005 * s, 0.011, -0.212), 0.045, 0.005)], Vec3::Y, 0.002), Mat::Rubber, DARK)); k.bone(turn(m), to, 1.0, 3);
}

// ---------- right arm: slim, all struts
fn small_arm(k: &mut Kit) {
    let s = 1.0f32; let (cl, ua, fa) = (J::ClavR, J::UpArmR, J::ForeArmR); let mut m = MeshData::new();
    for z in [-0.017f32, 0.017] { m.append(&flat(bar(&[(vec3(0.0, -0.020, z), 0.013, 0.0085), (vec3(0.0, -0.245, z * 1.15), 0.011, 0.0080)], Vec3::Z, 0.003), Mat::MetalPainted, GRAPHITE)); } for i in 0..3 { let y = -0.062 - 0.062 * i as f32; m.append(&flat(bar(&[(vec3(0.0, y, -0.017), 0.005, 0.005), (vec3(0.0, y - 0.050, 0.018), 0.005, 0.005)], Vec3::X, 0.002), Mat::MetalPainted, IRON)); }
    m.append(&dye(sphere(0.045, 12), Mat::GunMetal, IRON)); for x in [-0.024f32, 0.024] { m.append(&flat(bar(&[(vec3(x, -0.205, 0.0), 0.0050, 0.020), (vec3(x, -0.275, 0.0), 0.0050, 0.031), (vec3(x, -0.300, 0.0), 0.0050, 0.016)], Vec3::Z, 0.008), Mat::MetalPainted, GRAPHITE)); m.append(&dye(drum(vec3(x * 1.32, ELB, 0.0), 0.017, 0.0040, 12), Mat::GunMetal, STEEL)); } k.bone(hung(aged(m, 61, 0.14, &[(vec3(0.0, ELB, 0.0), 0.05)]), s), ua, 1.1, 3);
    Ram { p: hung_p(vec3(0.0, -0.040, 0.044), s), mouth: hung_p(vec3(0.0, -0.150, 0.046), s), q: hung_p(vec3(0.0, ELB + 0.012, 0.058), s), jp: ua, jq: fa, rb: 0.0130, rr: 0.0085, x: Quat::from_rotation_z(AD.x.atan2(-AD.y)) * Vec3::X, h: hung_p(vec3(0.0, ELB, 0.0), s), flex: &[0.30, 1.10], shell: (Mat::MetalBare, STEEL) }.put(k, 0.9, 2);
    let mut m = dye(drum(vec3(0.0, ELB, 0.0), 0.029, 0.018, 16), Mat::GunMetal, IRON); m.append(&flat(bar(&[(vec3(0.0, ELB, 0.0), 0.009, 0.014), (vec3(0.0, ELB + 0.012, 0.058), 0.007, 0.008)], Vec3::Y, 0.003), Mat::MetalPainted, IRON));
    for x in [-0.021f32, 0.021] { m.append(&flat(bar(&[(vec3(x * 0.75, ELB, 0.0), 0.0042, 0.018), (vec3(x, ELB - 0.050, 0.0), 0.0042, 0.027), (vec3(x, -0.440, 0.0), 0.0042, 0.024), (vec3(x, -0.505, 0.0), 0.0042, 0.017)], Vec3::Z, 0.006), Mat::MetalPainted, GRAPHITE)); for i in 0..3 { m.append(&dye(drum(vec3(x * 1.2, -0.345 - 0.046 * i as f32, 0.0), 0.0115, 0.0022, 10), Mat::Rubber, DARK)); } }
    m.append(&dye(rod(vec3(0.0, -0.29, 0.0), vec3(0.0, -0.40, 0.0), 0.0135, 10), Mat::MetalPainted, IRON)); m.append(&dye(rod(vec3(0.0, -0.39, 0.0), vec3(0.0, -0.515, 0.0), 0.0088, 10), Mat::MetalBare, CHROME)); m.append(&dye(cylinder(0.0300, 0.0275, 0.028, 16, 0.004).at(vec3(0.0, -0.530, 0.0)), Mat::MetalPainted, IRON)); k.bone(hung(aged(m, 62, 0.14, &[(vec3(0.0, ELB, 0.0), 0.05)]), s), fa, 1.1, 3);
    // small cap over the pivot
    let c = CAP; let f = f_cap; let ch = chip(&f, 63, 0.30, |_| 0.12); let mut m = aged(casting(&f, c - vec3(0.09, 0.03, 0.09), c + vec3(0.09, 0.09, 0.09), 0.0050, 320, Mat::MetalPainted, BONE, &[zone(Mat::GunMetal, STEEL, ch)]), 64, 0.14, &[]); m.append(&bolts(&f, &[(c + vec3(0.03, 0.03, 0.06), Vec3::Z), (c + vec3(-0.03, 0.03, 0.06), Vec3::Z), (c + vec3(0.05, 0.022, 0.0), Vec3::X)], 0.0055, STEEL)); k.bone(m, cl, 1.0, 3);
    let h = |a: f32, b: f32, z: f32| hung_p(vec3(b, -a, z), s); hose(k, &[vec3(0.158, 1.418, 0.098), h(0.030, -0.004, 0.092), h(0.130, 0.020, 0.090), h(0.230, 0.030, 0.086), h(0.300, 0.030, 0.070), h(0.345, 0.022, 0.034)], 0.0062, 16, 5, (J::Chest, fa), move |t| if t < 0.35 { mix(J::Chest, ua, smoothstep(0.0, 0.32, t)) } else { mix(ua, fa, smoothstep(0.52, 0.95, t)) }, 0); // near only: thinned out it was a black splinter
    // hand: four slim fingers and a thumb on the lines the grips are made for
    let r = |a: f32, v: f32, f: f32| hp(s, WRIST + a * 1.18, v * 1.18, f * 1.18); let mut m = flat(bar(&[(r(-0.004, 0.001, 0.0), 0.024, 0.0125), (r(0.030, 0.002, 0.0), 0.043, 0.0135), (r(0.082, 0.003, 0.0), 0.046, 0.0115)], Vec3::X, 0.006), Mat::MetalPainted, IRON); for z in [-0.0312f32, -0.0106, 0.0106, 0.0318] { m.append(&dye(rod(r(0.004, 0.0125, z * 0.5), r(0.082, 0.0125, z), 0.0036, 5), Mat::MetalBare, CHROME)); } k.bone(hung(m, s), J::HandR, 1.0, 3);
    for (z, a0, l, w, bend) in [(0.0318f32, 0.088f32, 0.074f32, 0.0090f32, 0.55f32), (0.0106, 0.093, 0.082, 0.0092, 0.95), (-0.0106, 0.090, 0.076, 0.0090, 1.10), (-0.0312, 0.082, 0.060, 0.0082, 1.30)] { let mut p = vec3(a0 - 0.006, 0.0025, z); let mut w = w * 1.12;
        for (b, q) in [(0.16f32, 0.46f32), (0.50, 0.30), (0.76, 0.26)] { let n = p + vec3((b * bend).cos(), -(b * bend).sin(), 0.0) * l * q; let (a, e) = (r(p.x, p.y, p.z), r(n.x, n.y, n.z)); let m = flat(bar(&[(a, w, w * 0.95), (e, w * 0.90, w * 0.85)], Vec3::X, 0.0035), Mat::GunMetal, IRON).with(dye(drum(Vec3::ZERO, w * 0.98, w * 1.10, 8).ry(PI * 0.5).at(a), Mat::GunMetal, STEEL)); k.stiff(hung(m, s), hung_p((a + e) * 0.5, s), Mask::Hand, 0.6, 2); p = n; w *= 0.93; } }
    let t = [TH0, TH1.lerp(TH2, 0.1), TH2]; for i in 0..2 { let f = |q: Vec3| hp(s, q.x, q.y, q.z); let (a, b) = (f(t[i]), f(t[i + 1])); let w = 0.0125 - 0.0015 * i as f32; k.bone(hung(flat(bar(&[(a, w, w), (b, w * 0.88, w * 0.85)], Vec3::X, 0.004), Mat::GunMetal, IRON).with(dye(sphere(w * 1.02, 8).at(a), Mat::GunMetal, STEEL)), s), J::ThumbR, 0.6, 2); }
}

// ---------- left arm: the one that does the work
/// Boom tip, and the height where the hook's block hangs. The hook hangs beside the shoulder housing (its edge is at x -0.275 there), at least 3 cm of sky between them, seen from behind and from the front.
const TIP: Vec3 = Vec3::new(-0.307, 1.694, 0.206);
const HOOK_Y: f32 = 1.622;
/// Share of the back chain in the hook's weight.
const SWAY: f32 = 0.15;
fn big_arm(k: &mut Kit) {
    let s = -1.0f32; let (cl, ua, fa) = (J::ClavL, J::UpArmL, J::ForeArmL); let ax = Quat::from_rotation_z(-AD.x.atan2(-AD.y)) * Vec3::X;
    // housing over the shoulder: chipped enamel, close round the joint and low, so that the boom's tip stands free above it; in front a bulkhead with the bearing ring
    let (c, high, top, sec, ring) = (HOUSE, HOUSE_H, house_top, house_sec, house_ring);
    let f = f_house;
    let ch = chip(&f, 71, 0.21, |p| 0.55 * smoothstep(1.455, 1.425, p.y) + 0.35 * smoothstep(c.y + high - 0.028, c.y + high, p.y)); let ch = &ch; let under = |p: Vec3| { let q = p - c; (sec(q, 0.008) + 0.0095).max(q.y - top(q) + 0.0105) };
    let m = casting(&f, c - vec3(0.125, 0.08, 0.125), c + vec3(0.120, 0.125, 0.125), 0.0052, 900, Mat::MetalPainted, BONE, &[zone(Mat::MetalPainted, PRIMER, move |p| ch(p) - 0.016), zone(Mat::GunMetal, IRON, move |p| ch(p)), zone(Mat::MetalPainted, LINING, under), zone(Mat::GunMetal, STEEL, |p| ring(p) - 0.0015)]); let mut m = soil(aged(m, 72, 0.10, &[(vec3(-0.19, 1.40, 0.0), 0.070)]), 1.460, 1.422, 73);
    m.append(&dye(drum(c + vec3(-0.1000, 0.002, 0.0), 0.027, 0.003, 16), Mat::GunMetal, STEEL)); for i in 0..6 { let a = TAU * i as f32 / 6.0; m.append(&hex(c + vec3(-0.1025, 0.002 + 0.018 * a.sin(), 0.018 * a.cos()), Vec3::NEG_X, 0.0042, IRON)); }
    for a in [40.0f32, 78.0, 112.0, 145.0] { let a = a.to_radians(); m.append(&hex(vec3(-SH.x + 0.0770 * a.cos(), SH.y + 0.0770 * a.sin(), c.z - 0.057), Vec3::NEG_Z, 0.0046, IRON)); }
    let b = [(c + vec3(-0.056, 0.006, 0.08), Vec3::Z), (c + vec3(-0.056, -0.040, 0.08), Vec3::Z), (c + vec3(0.046, 0.010, 0.08), Vec3::Z)]; m.append(&bolts(&f, &b, 0.0066, STEEL)); k.bone(m, cl, 1.7, 3); { let w: Vec<(Vec3, Vec3, f32)> = b.iter().zip([0.026f32, 0.012, 0.020]).map(|(q, l)| { let (p, n) = touch(&f, q.0, q.1); (p, n, l) }).collect(); k.bone(runs(&w), cl, 0.2, 0) }
    { let (p, n) = touch(&f, c + vec3(-0.004, -0.016, 0.08), Vec3::Z); k.bone(mark(0.054, IRON).rot(facez(n, Vec3::Y)).at(p), cl, 0.2, 0) }
    // upper arm: ball, casting, two cheeks round the elbow pin
    let f = f_upper;
    let ch = chip(&f, 74, 0.30, |p| 0.20 * smoothstep(-0.2, -0.28, p.y)); let m = casting(&f, vec3(-0.09, -0.35, -0.085), vec3(0.09, 0.085, 0.108), 0.0056, 850, Mat::MetalPainted, IRON, &[zone(Mat::GunMetal, STEEL, ch)]); let mut m = aged(m, 75, 0.12, &[(vec3(0.0, ELB, 0.0), 0.085), (Vec3::ZERO, 0.08)]);
    for x in [-1.0f32, 1.0] { m.append(&hex(vec3(0.0465 * x, -0.030, 0.078), Vec3::X * x, 0.0125, STEEL)); m.append(&dye(drum(vec3(0.0765 * x, ELB, 0.0), 0.034, 0.0055, 18), Mat::GunMetal, STEEL)); m.append(&hex(vec3(0.081 * x, ELB, 0.0), Vec3::X * x, 0.015, IRON)); } { let z = |x: f32, y: f32| vec3(x, y, if x.abs() > 0.045 { -0.046 } else { -0.0675 }); let g: Vec<Vec<Vec3>> = [-0.196f32, -0.070].iter().map(|y| [-0.0605f32, -0.036, 0.036, 0.0605].iter().map(|x| z(*x, *y)).collect()).collect(); m.append(&sheet(&g, vec3(0.0, -0.13, 0.0), 0.008, false, WHOLE, NAVY)); for (x, y) in [(0.026f32, -0.084f32), (-0.026, -0.182)] { m.append(&hex(vec3(x, y, -0.0675), Vec3::NEG_Z, 0.0060, STEEL)); } } // folded plate in front
    k.bone(hung(m, s), ua, 1.4, 3);
    Ram { p: hung_p(vec3(0.0, -0.030, 0.078), s), mouth: hung_p(vec3(0.0, -0.148, 0.082), s), q: hung_p(vec3(0.0, ELB + 0.014, 0.098), s), jp: ua, jq: fa, rb: 0.0265, rr: 0.0175, x: ax, h: hung_p(vec3(0.0, ELB, 0.0), s), flex: &[0.30, 1.10], shell: (Mat::MetalBare, STEEL) }.put(k, 1.6, 3);
    // forearm: the pale one
    let f = f_fore;
    let grip = |p: Vec3| 0.85 * smoothstep(-0.445, -0.49, p.y) + 0.45 * smoothstep(0.02, 0.08, p.x) * smoothstep(-0.40, -0.46, p.y); let ch = chip(&f, 76, 0.19, grip); let ch = &ch;
    let drip = |p: Vec3| { let mut d = 1.0f32; for (z, l, w, x) in [(0.046f32, 0.085f32, 0.0050f32, -1.0f32), (0.062, 0.045, 0.0036, -1.0), (-0.030, 0.060, 0.0042, -1.0), (0.030, 0.070, 0.0046, 1.0)] { if p.x * x < 0.01 { continue } let t = ((-0.325 - p.y) / l).max(0.0); d = d.min((p.z - z - 0.0025 * noise3(p * 60.0, 5)).abs() - w * (1.0 - t * t) * (0.75 + 0.35 * bump(t - 0.86, 0.12))) } d.max(-0.325 - 0.085 - p.y) };
    let m = casting(&f, vec3(-0.125, -0.51, -0.115), vec3(0.115, -0.30, 0.115), 0.0050, 1170, Mat::MetalPainted, BONE, &[zone(Mat::MetalPainted, RUST, drip), zone(Mat::MetalPainted, PRIMER, move |p| ch(p) - 0.014), zone(Mat::GunMetal, IRON, move |p| ch(p))]); let mut m = soil(aged(m, 77, 0.10, &[(vec3(0.0, ELB - 0.03, 0.0), 0.095)]), -0.425, -0.485, 78);
    // load marks: a scale up the back of the forearm and the figure the arm was rated for
    { let mut put = |m0: MeshData, p: Vec3, n: Vec3| { let (q, n) = touch(&f, p, n); m.append(&flat(m0.rot(facez(n, Vec3::Y)).at(q + n * 0.0004), Mat::MetalPainted, IRON)) ; }; for i in 0..7 { let l = if i % 3 == 0 { 0.024 } else { 0.014 }; put(extrude(&rect(l, 0.0034), 0.0016, 0.0), vec3(0.036 - l * 0.5, -0.378 - 0.0145 * i as f32, 0.07), Vec3::Z) } put(figure(1, 0.036), vec3(-0.028, -0.416, 0.07), Vec3::Z); put(figure(2, 0.036), vec3(-0.004, -0.416, 0.07), Vec3::Z); put(extrude(&rect(0.050, 0.0050), 0.0016, 0.0), vec3(-0.015, -0.446, 0.07), Vec3::Z); }
    k.bone(hung(m, s), fa, 1.9, 3);
    // elbow lug, crank for the ram, iron collar at the wrist
    let g = f_elbow;
    let ch = chip(&g, 78, 0.30, |p| 0.35 * smoothstep(-0.50, -0.53, p.y)); let mut m = aged(casting(&g, vec3(-0.115, -0.55, -0.10), vec3(0.09, -0.21, 0.135), 0.0056, 880, Mat::MetalPainted, IRON, &[zone(Mat::GunMetal, STEEL, ch)]), 79, 0.12, &[(vec3(0.0, ELB, 0.0), 0.07), (vec3(0.0, ELB + 0.014, 0.098), 0.034)]); for x in [-1.0f32, 1.0] { m.append(&hex(vec3(0.0338 * x, ELB + 0.014, 0.098), Vec3::X * x, 0.0135, STEEL)); } m.append(&bolts(&g, &[(vec3(0.03, -0.50, 0.07), Vec3::Z), (vec3(-0.05, -0.50, 0.07), Vec3::Z), (vec3(-0.08, -0.50, 0.03), Vec3::NEG_X), (vec3(-0.08, -0.50, -0.03), Vec3::NEG_X), (vec3(0.03, -0.50, -0.07), Vec3::NEG_Z), (vec3(-0.05, -0.50, -0.07), Vec3::NEG_Z)], 0.0070, STEEL)); k.bone(hung(m, s), fa, 1.2, 3);
    // the hose: from the upper arm past the outer side of the elbow, where a bend neither stretches it nor throws a loop; one clip
    let h = |y: f32, x: f32, z: f32| hung_p(vec3(x, y, z), s); hose(k, &[h(-0.070, -0.052, 0.036), h(-0.130, -0.078, 0.034), h(-0.205, -0.104, 0.020), h(ELB, -0.112, 0.006), h(-0.340, -0.106, 0.006), h(-0.385, -0.080, 0.012)], 0.0110, 16, 7, (ua, fa), move |t| mix(ua, fa, smoothstep(0.46, 0.82, t)), 2);
    k.bone(hung(flat(blk(vec3(0.034, 0.016, 0.032), 0.004).at(vec3(-0.070, -0.135, 0.033)), Mat::GunMetal, STEEL), s), ua, 0.4, 0);
    // grip: palm block, three broad fingers, a stub to close against
    let q = |a: f32, v: f32, f: f32| hp(s, a, v, f); let pf = f_palm;
    let ch = chip(&pf, 81, 0.30, |_| 0.1); let mut m = aged(casting(&pf, vec3(-0.075, -0.65, -0.08), vec3(0.045, -0.49, 0.08), 0.0052, 410, Mat::MetalPainted, IRON, &[zone(Mat::GunMetal, STEEL, ch)]), 82, 0.12, &[]); m.append(&flat(blk(vec3(0.006, 0.060, 0.098), 0.002).at(q(0.592, -0.0165, 0.0)), Mat::Rubber, DARK)); m.append(&flat(blk(vec3(0.007, 0.052, 0.080), 0.002).at(q(0.588, 0.045, 0.0)), Mat::MetalPainted, BONE)); k.bone(hung(m, s), J::HandL, 1.2, 3);
    for z in [-0.0420f32, 0.0, 0.0420] { let m = dye(drum(Vec3::ZERO, 0.0175, 0.0185, 12).ry(PI * 0.5).at(q(0.6305, 0.007, z)), Mat::GunMetal, STEEL).with(flat(bar(&[(q(0.632, 0.006, z), 0.0165, 0.0165), (q(0.666, 0.004, z), 0.0165, 0.0150)], Vec3::X, 0.005), Mat::MetalPainted, IRON)); k.bone(hung(m, s), J::FingersL, 0.8, 3);
        let m = dye(drum(Vec3::ZERO, 0.0155, 0.0180, 12).ry(PI * 0.5).at(q(0.667, 0.004, z)), Mat::GunMetal, STEEL).with(flat(bar(&[(q(0.668, 0.004, z), 0.0160, 0.0145), (q(0.708, -0.003, z), 0.0155, 0.0130), (q(0.738, -0.019, z), 0.0140, 0.0105), (q(0.752, -0.036, z), 0.0115, 0.0070)], Vec3::X, 0.004), Mat::MetalPainted, IRON)).with(flat(bar(&[(q(0.676, -0.0105, z), 0.0110, 0.0030), (q(0.707, -0.0165, z), 0.0110, 0.0030), (q(0.732, -0.0300, z), 0.0100, 0.0025)], Vec3::X, 0.0015), Mat::Rubber, DARK)); k.bone(hung(m, s), J::Fingers2L, 0.8, 3); }
    let (a, b, e) = (q(0.572, -0.004, 0.052), q(0.604, -0.012, 0.066), q(0.642, -0.024, 0.074)); k.bone(hung(flat(bar(&[(a, 0.0175, 0.0165), (b, 0.0165, 0.0150), (e, 0.0125, 0.0095)], Vec3::X, 0.005), Mat::MetalPainted, IRON).with(dye(sphere(0.019, 10).at(a), Mat::GunMetal, STEEL)), s), J::ThumbL, 0.8, 3);
}

// ---------- the boom: a real lattice, folded across the back, with sheave, rope and hook
fn boom(k: &mut Kit) {
    let (a, b) = (vec3(0.140, 1.146, 0.206), TIP); let d = (b - a).normalize(); let x = Vec3::Z.cross(d).normalize(); let l = a.distance(b); let pt = |t: f32, u: f32, w: f32| { let e = lerp(1.0, 0.64, t); a + d * (t * l) + x * u * 0.041 * e + Vec3::Z * w * 0.027 * e };
    let mut m = MeshData::new(); let (t0, t1, n) = (0.10f32, 0.90f32, 8); let c4 = [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
    let mut thin = MeshData::new(); let mut ends = MeshData::new(); for (u, w) in c4 { m.append(&dye(rod(pt(t0, u, w), pt(t1, u, w), 0.0070, 6), Mat::MetalPainted, CRANE)); }
    for i in 0..n { let (p, q) = (lerp(t0, t1, i as f32 / n as f32), lerp(t0, t1, (i + 1) as f32 / n as f32)); for f in 0..4 { let (e, g) = (c4[f], c4[(f + 1) % 4]); let (e, g) = if (i + f) % 2 == 0 { (e, g) } else { (g, e) }; (if f % 2 == 0 { &mut m } else { &mut thin }).append(&dye(rod(pt(p, e.0, e.1), pt(q, g.0, g.1), 0.0040, 4), Mat::MetalPainted, mul_rgb(CRANE, 0.92))); } }
    // plated ends: foot with its pin, head with the sheave between two cheeks
    for w in [-1.0f32, 1.0] { let z = Vec3::Z * w * 0.026; ends.append(&flat(bar(&[(pt(-0.015, 0.0, 0.0) + z, 0.020, 0.0035), (pt(0.05, 0.0, 0.0) + z, 0.042, 0.0035), (pt(0.125, 0.0, 0.0) + z, 0.042, 0.0035)], Vec3::Z, 0.0015), Mat::MetalPainted, CRANE)); let z = Vec3::Z * w * 0.0175; ends.append(&flat(bar(&[(pt(0.865, 0.0, 0.0) + z, 0.030, 0.0030), (pt(0.95, 0.0, 0.0) + z, 0.034, 0.0030), (pt(1.02, 0.0, 0.0) + z, 0.024, 0.0030)], Vec3::Z, 0.0012), Mat::MetalPainted, CRANE)); }
    for (m, seed, last) in [(m, 91, 3), (ends, 92, 3), (thin, 93, 0)] { k.bone(aged(m, seed, 0.22, &[(b, 0.05), (a, 0.05)]), J::Chest, if last > 0 { WHOLE1 } else { 0.5 }, last) }
    let zd = |r: f32, h: f32, n: u32| cylinder(r, r, h * 2.0, n, 0.002).at(vec3(0.0, -h, 0.0)).rx(PI * 0.5); let e = b - d * 0.012; let mut m = dye(lathe(&[vec2(0.0, -0.011), vec2(0.034, -0.011), vec2(0.034, -0.007), vec2(0.0255, 0.0), vec2(0.034, 0.007), vec2(0.034, 0.011), vec2(0.0, 0.011)], 18).rx(PI * 0.5).at(e), Mat::GunMetal, IRON); m.append(&dye(zd(0.011, 0.026, 12).at(e), Mat::GunMetal, STEEL)); m.append(&dye(zd(0.022, 0.044, 16).at(a), Mat::GunMetal, STEEL)); m.append(&hex(a + Vec3::Z * 0.043, Vec3::Z, 0.013, IRON));
    // bracket on the chest, winch drum with rope, saddle that holds the head end
    m.append(&flat(blk(vec3(0.096, 0.080, 0.030), 0.005).at(vec3(0.068, 1.232, 0.134)), Mat::MetalPainted, IRON)); m.append(&flat(blk(vec3(0.060, 0.050, 0.060), 0.005).at(vec3(0.072, 1.232, 0.168)), Mat::MetalPainted, IRON)); for w in [-0.0335f32, 0.0335] { m.append(&flat(bar(&[(vec3(0.072, 1.236, 0.206 + w), 0.040, 0.0050), (a + vec3(-0.002, 0.004, w), 0.031, 0.0050)], Vec3::Z, 0.0015), Mat::MetalPainted, IRON)); }
    let (o, q) = (vec3(-0.086, 1.216, 0.186), pt(0.42, 1.0, 0.0)); m.append(&flat(blk(vec3(0.050, 0.046, 0.030), 0.005).at(vec3(o.x, o.y, 0.138)), Mat::MetalPainted, IRON)); for x in [-0.0225f32, 0.0225] { m.append(&flat(blk(vec3(0.007, 0.034, 0.052), 0.002).at(vec3(o.x + x, o.y, 0.172)), Mat::MetalPainted, IRON)); }
    Ram { p: o, mouth: o.lerp(q, 0.62), q, jp: J::Chest, jq: J::Chest, rb: 0.0165, rr: 0.0100, x: Vec3::X, h: Vec3::ZERO, flex: &[0.0], shell: (Mat::MetalBare, STEEL) }.put(k, 1.0, 2);
    let sd = pt(0.52, 0.0, 0.0); m.append(&flat(blk(vec3(0.082, 0.024, 0.040), 0.004).rz(x.y.atan2(x.x)).at(vec3(sd.x, sd.y, 0.164)), Mat::MetalPainted, IRON)); for u in [-1.0f32, 1.0] { m.append(&flat(blk(vec3(0.007, 0.022, 0.062), 0.002).rz(x.y.atan2(x.x)).at(sd + x * u * 0.0405 - Vec3::Z * 0.010), Mat::MetalPainted, IRON)); } k.bone(m, J::Chest, 1.0, 2);
    // rope: off the drum in his head and over the sheave, taut: weights run evenly from end to end, so it stays a straight line when the head turns.
    // Then down to a hook that sways a little on the back's chain (its pivot lies below, so that the hook goes forward when he leans, as a plumb line does)
    let (o, u) = (HEAD + DRUM + vec3(-0.010, 0.0575, 0.050), e + vec3(0.006, 0.0285, 0.0)); let p: Vec<Vec3> = (0..=5).map(|i| o.lerp(u, i as f32 / 5.0)).collect(); k.custom(dye(cord(&p, 0.0072, 6), Mat::Fabric, ROPE), false, |q| mix(J::Head, J::Chest, saturate((q.z - o.z) / (u.z - o.z))), 1.0, 2);
    let top = e + vec3(-0.0295, 0.0, 0.0); let end = vec3(top.x, HOOK_Y, top.z); let p: Vec<Vec3> = [e + vec3(0.006, 0.0285, 0.0), e + vec3(-0.019, 0.0222, 0.0), top].into_iter().chain((1..4).map(|i| top.lerp(end, i as f32 / 3.0))).collect(); let on = |t: f32| mix(J::Chest, J::Back1, SWAY * t);
    k.custom(dye(cord(&p, 0.0072, 6), Mat::Fabric, ROPE), false, move |q| on(smoothstep(top.y, end.y, q.y)), 0.5, 2);
    let h = end; let mut m = flat(blk(vec3(0.038, 0.038, 0.029), 0.006).at(h - Vec3::Y * 0.014), Mat::MetalPainted, CRANE); m.append(&dye(zd(0.009, 0.017, 10).at(h - Vec3::Y * 0.014), Mat::GunMetal, STEEL)); let c = h - Vec3::Y * 0.072; let p: Vec<Vec3> = [vec3(0.0, 0.034, 0.0), vec3(0.0, 0.024, 0.0), vec3(0.018, 0.012, 0.0), vec3(0.022, -0.008, 0.0), vec3(0.006, -0.024, 0.0), vec3(-0.014, -0.018, 0.0), vec3(-0.021, 0.002, 0.0)].iter().map(|q| c + *q * 1.2).collect(); let p = curve(&p, 12); let r = [0.0080f32, 0.0088, 0.0096, 0.0102, 0.0108, 0.0110, 0.0110, 0.0108, 0.0100, 0.0086, 0.0062, 0.0032]; k.custom(dye(tube(&p, &r, 6), Mat::MetalBare, CHROME), false, move |_| on(1.0), WHOLE1, 3); k.custom(m, false, move |_| on(1.0), 1.6, 3);
}
