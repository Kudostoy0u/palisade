//! Burning barrels: where people work or keep watch at night somebody has cut the lid out of an old drum and lit a fire in it. Nothing to do there but to
//! see by its light; it burns all the time. One in eight has gone cold. Rusty and sooty on purpose: the painted drums are the ones that blow up.
use crate::{models::*, *};
use pal_core::{math::*, mesh::*, phys::*};
use std::f32::consts::TAU;

/// Barrels stand on the island.
pub const PLACED: bool = true;
const BARRELS: u32 = SANDBOX_PROP + (8 << 16);
/// Height of the rim, where the flames begin.
const RIM: f32 = 0.86;
/// `size` of the fire for the effects: one that burns in a barrel.
const FIRE: f32 = 0.24;
/// Middle and full size of the two seats beside it: a crate, and a plank on blocks.
const SEATS: [(Vec3, Vec3); 2] = [(vec3(1.0, 0.2, 0.35), vec3(0.52, 0.4, 0.4)), (vec3(-0.25, 0.22, 1.12), vec3(1.4, 0.44, 0.3))];

#[derive(Clone, Copy, Debug)]
pub struct BarrelSpot { pub pos: Vec3, pub yaw: f32, pub lit: bool }
pub struct Barrel { pub pos: Vec3, rot: Quat, pub lit: bool }
#[derive(Default)]
pub struct Barrels { pub list: Vec<Barrel> }
impl Barrels {
    pub fn new(sim: &mut Sim, spots: &[BarrelSpot]) -> Barrels {
        Barrels { list: spots.iter().enumerate().map(|(k, s)| { let n = sim.phys.hf.normal(s.pos.x, s.pos.z).normalize_or(Vec3::Y); let rot = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(s.yaw); let own = Owner::Prop(BARRELS + k as u32);
            sim.phys.add_all(&[Shape::Cyl { c: Vec3::ZERO, r: 0.31, h: RIM }, Shape::boxy(SEATS[0].0, SEATS[0].1), Shape::boxy(SEATS[1].0, SEATS[1].1)], s.pos, rot, 1.0, own); Barrel { pos: s.pos, rot, lit: s.lit } }).collect() }
    }
    pub(crate) fn draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) { for b in &self.list { if b.pos.distance_squared(eye) < range * range * 6.0 { f(if b.lit { BARREL } else { BARREL + 1 }, b.pos, b.rot, 1.0) } } }
    pub(crate) fn ambience(&self, eye: Vec3, range: f32, f: &mut impl FnMut(Ambience)) {
        for (k, b) in self.list.iter().enumerate() { if b.lit && b.pos.distance_squared(eye) < range * range * 4.0 { f(Ambience { key: 0x7380_0000 + k as u32, kind: AmbienceKind::Campfire, pos: b.pos + b.rot * (Vec3::Y * RIM), dir: Vec3::Y, size: FIRE, k: 1.0 }) } }
    }
}

pub fn register(reg: &mut MeshRegistry) {
    for k in 0..2 { let m = barrel(k == 0).with(seats()).bake_ao(48, 0.5, true); let (a, b) = (m.simplified(0.4, 0.02), m.simplified(0.24, 0.03)); reg.add_lods(NAMES[BARREL + k], vec![(m, 16.0), (a, 50.0), (b, 260.0)], vec![]); }
}
/// The drum without its lid: soot at the rim, blisters of old green paint, rust, holes punched round the foot for the draught, boards that stick out at the top.
fn barrel(lit: bool) -> MeshData {
    let r = 0.3; let mut g = Rng::new(83); let mut p = vec![vec2(0.0, 0.02), vec2(r - 0.02, 0.02), vec2(r + 0.004, 0.0), vec2(r + 0.004, 0.02), vec2(r - 0.004, 0.034)];
    for y in [0.29f32, 0.58] { p.extend([vec2(r - 0.004, y - 0.03), vec2(r + 0.01, y - 0.01), vec2(r + 0.01, y + 0.01), vec2(r - 0.004, y + 0.03)]) }
    // over the rim and down inside
    p.extend([vec2(r - 0.004, RIM - 0.02), vec2(r + 0.006, RIM - 0.01), vec2(r + 0.002, RIM), vec2(r - 0.016, RIM - 0.002), vec2(r - 0.02, 0.6), vec2(0.0, 0.6)]);
    let body = lathe(&p, 32).displace(0.006, 6.0, 3).smooth_normals(40.0).paint(Mat::MetalPainted, [255; 3]);
    let mut m = tone(body, |p, _| { let inside = rad(p) < r - 0.012 && p.y > 0.3; if inside { return if p.y < 0.63 { [40, 34, 32] } else { [30, 27, 26] } }
        let old = noise3(p * vec3(7.0, 5.0, 7.0), 4); let rust = mix_rgb([112, 62, 36], [158, 96, 54], 0.5 + noise3(p * 26.0, 9)); let paint = mix_rgb([74, 96, 88], [98, 118, 104], 0.5 + noise3(p * 12.0, 2));
        let c = mix_rgb(rust, paint, smoothstep(0.02, 0.16, old) * smoothstep(0.72, 0.5, p.y)); let soot = smoothstep(0.42, 0.84, p.y + 0.22 * noise3(vec3(p.x * 9.0, p.y * 2.5, p.z * 9.0), 7)); mix_rgb(mix_rgb(c, [34, 29, 28], soot * 0.92), [118, 98, 76], (1.0 - p.y * 8.0).max(0.0) * 0.5) });
    // holes for the draught: a torn dark edge, the glow behind it
    for i in 0..9 { let a = i as f32 / 9.0 * TAU + g.range(-0.12, 0.12); let y = g.range(0.12, 0.2); let z = g.range(0.013, 0.026); let out = |m: MeshData, d: f32| m.rx(std::f32::consts::FRAC_PI_2).at(vec3(0.0, y, r - 0.004 + d)).ry(a);
        m.append(&out(cylinder(z * 1.45, z * 1.1, 0.008, 9, 0.002).displace(0.004, 40.0, i).paint(Mat::MetalBare, [44, 34, 30]), 0.0)); let e = out(cylinder(z, z, 0.004, 9, 0.0).paint(Mat::Rock, if lit { [255, 92, 24] } else { [16, 14, 14] }), 0.007); m.append(&if lit { e.emissive(190) } else { e }); }
    // coals or ash, and what still sticks out
    for i in 0..18 { let a = g.f() * TAU; let d = g.f().sqrt() * 0.23; let z = g.range(0.03, 0.055); let e = sphere(z, 8).displace(z * 0.4, 0.9 / z, i).smooth_normals(30.0).at(vec3(a.cos() * d, 0.62, a.sin() * d)); m.append(&if !lit { e.paint(Mat::Rock, if i % 3 == 0 { [150, 146, 142] } else { [46, 42, 42] }) } else if i % 4 == 3 { e.paint(Mat::Rock, [38, 34, 34]) } else { e.paint(Mat::Rock, [255, 104, 30]).emissive(235) }); }
    for i in 0..if lit { 5 } else { 3 } { let a = i as f32 * 1.35 + g.range(-0.2, 0.2); let len = g.range(0.42, 0.62); let b = grain(bbox(vec3(g.range(0.05, 0.09), len, 0.022), 0.003, 1).paint(Mat::WoodRough, [255; 3])); let b = tone(b, |p, _| mix_rgb([28, 24, 23], [132, 112, 90], smoothstep(len * 0.08, len * 0.52, p.y + 0.05 * noise3(p * 30.0, i))));
        m.append(&b.rx(g.range(0.24, 0.42)).at(vec3(0.0, 0.62 + len * 0.4, 0.06)).ry(a)); }
    m
}
/// A crate stood on end and a plank over two blocks, with the marks of many evenings.
fn seats() -> MeshData {
    let mut m = MeshData::new(); let mut g = Rng::new(29); let wood = |g: &mut Rng, s: Vec3, c: [u8; 3]| { let k = g.range(0.78, 1.12); let grey = g.range(0.0, 0.6); grain(bbox(s, 0.006, 1).paint(Mat::WoodRough, mul_rgb(mix_rgb(c, [142, 134, 122], grey), k))).rx(g.range(-0.012, 0.012)) };
    let mut c = MeshData::new(); let z = SEATS[0].1; let half = z * 0.5;
    for i in 0..4 { let x = (i as f32 - 1.5) * z.x / 4.0; c.append(&wood(&mut g, vec3(z.x / 4.0 - 0.008, 0.02, z.z), [150, 122, 86]).at(vec3(x, z.y - 0.01, 0.0))); }
    for s in [-1.0f32, 1.0] { for k in 0..3 { let y = 0.07 + k as f32 * 0.122; c.append(&wood(&mut g, vec3(z.x - 0.03, 0.1, 0.018), [142, 114, 80]).at(vec3(0.0, y, s * (half.z - 0.02)))); c.append(&wood(&mut g, vec3(0.018, 0.1, z.z - 0.05), [142, 114, 80]).at(vec3(s * (half.x - 0.02), y, 0.0))); } for t in [-1.0f32, 1.0] { c.append(&wood(&mut g, vec3(0.04, z.y - 0.03, 0.04), [120, 96, 68]).at(vec3(s * (half.x - 0.045), half.y - 0.015, t * (half.z - 0.045)))); } }
    m.append(&c.ry(0.12).at(vec3(SEATS[0].0.x, 0.0, SEATS[0].0.z)));
    let (at, z) = SEATS[1]; for s in [-1.0f32, 1.0] { for k in 0..2 { let h = (z.y - 0.05) * 0.5; let b = bbox(vec3(0.19, h - 0.006, 0.27), 0.012, 2).displace(0.006, 9.0, 5 + k).paint(Mat::Concrete, if k == 0 { [146, 138, 126] } else { [170, 166, 158] }); m.append(&b.ry(s * 0.07 + k as f32 * 0.09 * s).at(vec3(at.x + s * 0.46, h * (k as f32 + 0.5), at.z + 0.012 * k as f32))); } }
    let plank = tone(grain(bbox(vec3(z.x, 0.05, z.z), 0.008, 2).displace(0.004, 5.0, 8).paint(Mat::WoodRough, [255; 3])), |p, _| { let ring = (vec2(p.x - 0.3, p.z).length() - 0.045).abs(); mix_rgb(mix_rgb([128, 112, 92], [168, 150, 126], 0.5 + noise3(vec3(p.x * 3.0, 0.0, p.z * 30.0), 3)), [84, 66, 50], smoothstep(0.012, 0.004, ring) * 0.6) });
    m.append(&plank.at(vec3(at.x, z.y - 0.025, at.z))); m
}
