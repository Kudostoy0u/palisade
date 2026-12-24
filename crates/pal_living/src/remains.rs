//! What stays when a big thing has been taken apart: rubble where a rock stood, an oil stain and a few parts where a car stood. Low, without a collider,
//! for the rest of the match: only a sign that somebody has been here. (Trees leave their stump, see `trees`.)
use crate::Drawn;
use pal_core::mesh::*;
use pal_core::{glam::Vec3Swizzles, math::*, phys::*, *};
use pal_sim::*;

const ROCKS: [&str; 7] = ["nature/rock_s_a", "nature/rock_s_b", "nature/rock_m_a", "nature/rock_m_b", "nature/rock_l_a", "nature/rock_l_b", "nature/rock_snow_a"];
/// (mesh, wheel radius, half width and half length of the stain)
const CARS: [(&str, f32, f32, f32); 4] = [("clutter/car_sedan", 0.31, 0.95, 1.5), ("clutter/car_pickup", 0.36, 1.0, 1.7), ("clutter/van", 0.33, 1.0, 1.6), ("clutter/tractor", 0.48, 1.0, 1.3)];
fn name_of(whole: &str) -> String { format!("remains/{whole}") }

/// A flat patch with a ragged edge, `y` above the ground. `mat` is one of the edge materials: solid at v = 0, ragged at v = 1.
fn patch(r: &mut Rng, rx: f32, rz: f32, y: f32, mat: Mat, col: [u8; 3]) -> MeshData {
    let n = 28u32; let (p1, p2, a1, a2) = (r.range(0.0, 6.0), r.range(0.0, 6.0), r.range(0.06, 0.13), r.range(0.03, 0.08)); let turns = ((rx + rz) * std::f32::consts::PI / mat.info().tile_m).round().max(2.0);
    let mut m = MeshData::new(); let mut put = |p: Vec3, uv: Vec2| { let mut v = Vertex::new(p, Vec3::Y, uv); v.mat = mat as u8; v.col = [col[0], col[1], col[2], 255]; m.verts.push(v) }; put(Vec3::Y * y, Vec2::ZERO);
    for (s, v) in [(0.55f32, 0.02f32), (1.0, 1.0)] { for k in 0..=n { let t = k as f32 / n as f32; let a = t * std::f32::consts::TAU; let w = 1.0 + (a * 2.0 + p1).sin() * a1 + (a * 5.0 + p2).sin() * a2; put(vec3(a.cos() * rx * w * s, y, a.sin() * rz * w * s), vec2(t * turns, v)) } }
    let w = n + 1; for k in 0..n { let (a, b) = (1 + k, 2 + k); m.idx.extend([0, b, a, a, b, b + w, a, b + w, a + w]) } m
}
fn rubble(reg: &MeshRegistry, name: &str) -> Option<MeshData> {
    let whole = reg.asset(reg.get(name)?); let size = whole.max - whole.min; let (rx, rz) = (size.x * 0.5, size.z * 0.5); let mid = (whole.max + whole.min) * 0.5; let snow = name.contains("snow"); let mut r = Rng::new(0x5EED ^ name.len() as u64 * 977 ^ name.as_bytes().last().copied().unwrap_or(0) as u64);
    let mut m = patch(&mut r, rx * 0.95, rz * 0.95, 0.025, Mat::EdgeScree, if snow { [236, 240, 246] } else { [226, 222, 214] }); let n = (9.0 + rx * rz * 3.0).min(26.0) as usize; let big = (0.42 + 0.1 * rx).min(0.62);
    for k in 0..n { let a = k as f32 * 2.4 + r.range(-0.4, 0.4); let t = k as f32 / n as f32; let d = if k == 0 { 0.08 } else { 0.16 + 0.72 * t.powf(0.8) }; let from = reg.asset(reg.get(ROCKS[k % 2])?); let l = from.lods.get(if k < 5 { 1 } else { 2 }).or(from.lods.last())?; let s = lerp(big, 0.13, t.powf(0.45)) * r.range(0.82, 1.12);
        m.append(&l.clone().at(Vec3::NEG_Y * 0.1).scaled(vec3(s * r.range(0.8, 1.25), s * r.range(0.6, 0.95), s)).rx(r.range(-0.3, 0.3)).ry(r.range(0.0, 6.0)).at(vec3(a.cos() * rx * d, 0.02, a.sin() * rz * d))); }
    Some(m.at(vec3(mid.x, 0.0, mid.z)))
}
fn wreck(k: usize, wheel: f32, rx: f32, rz: f32) -> MeshData {
    let mut r = Rng::new(900 + k as u64); let mut m = patch(&mut r, rx, rz, 0.024, Mat::EdgeSoil, [58, 52, 50]); m.append(&patch(&mut r, rx * 0.42, rz * 0.3, 0.03, Mat::EdgeSoil, [26, 24, 27]).at(vec3(0.1, 0.0, -rz * 0.4)));
    // one wheel lying on its side
    let w = wheel * 0.62; let tyre = [44, 42, 44]; let mut one = cylinder(wheel, wheel, w, 22, 0.05).paint(Mat::Rubber, tyre); one.append(&cylinder(wheel * 0.6, wheel * 0.56, 0.02, 16, 0.006).paint(Mat::MetalBare, [186, 188, 190]).at(Vec3::Y * w)); one.append(&cylinder(wheel * 0.18, wheel * 0.15, 0.035, 10, 0.006).paint(Mat::MetalPainted, [214, 96, 66]).at(Vec3::Y * w));
    m.append(&one.rz(0.07).at(vec3(rx * 0.55, 0.0, rz * 0.35)));
    // a bent bumper, a panel in the colour of the car, an exhaust pipe, nuts and crumbs of glass
    for (s, a) in [(-1.0f32, 0.16f32), (1.0, -0.1)] { m.append(&bbox(vec3(0.62, 0.09, 0.05), 0.015, 2).paint(Mat::MetalBare, [176, 178, 182]).at(Vec3::X * s * 0.3).ry(a * s).at(vec3(-0.15, 0.045, -rz * 0.72))); }
    m.append(&bbox(vec3(0.52, 0.02, 0.4), 0.006, 1).paint(Mat::MetalPainted, [236, 232, 226]).rx(0.12).ry(0.7).at(vec3(-rx * 0.5, 0.05, rz * 0.2))); m.append(&cylinder(0.035, 0.035, 0.7, 10, 0.004).paint(Mat::MetalBare, [128, 116, 108]).rz(1.5708).ry(1.1).at(vec3(rx * 0.1, 0.045, rz * 0.7)));
    for _ in 0..16 { let a = r.range(0.0, 6.28); let d = r.range(0.35, 0.95); let at = vec3(a.cos() * rx * d, 0.028, a.sin() * rz * d); let s = r.range(0.018, 0.04); let turn = r.range(0.0, 3.0); m.append(&if r.chance(0.35) { cylinder(s, s, s * 0.8, 6, 0.0).paint(Mat::MetalBare, [168, 164, 158]).at(at) } else { bbox(vec3(s * 1.6, s * 0.5, s), 0.0, 1).paint(Mat::Plastic, [186, 218, 220]).ry(turn).at(at + Vec3::Y * s * 0.25) }); } m
}
/// After `pal_props::register`. Called by `shards::register`.
pub fn register(reg: &mut MeshRegistry) {
    let mut new: Vec<(String, MeshData)> = vec![]; for n in ROCKS { if reg.get(&name_of(n)).is_none() { if let Some(m) = rubble(reg, n) { new.push((name_of(n), m)) } } }
    for (k, (n, w, x, z)) in CARS.into_iter().enumerate() { if reg.get(n).is_some() && reg.get(&name_of(n)).is_none() { new.push((name_of(n), wreck(k, w, x, z))) } }
    for (n, m) in new { let far = m.simplified(0.35, 0.03); reg.add_lods(&n, vec![(m, 26.0), (far, 120.0)], vec![]); }
}

pub struct Remains { kinds: Vec<Option<MeshId>>, /// object, mesh, place
    pub all: Vec<(u32, MeshId, Vec3, Quat)> }
impl Remains {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Remains {
        let mut kinds = vec![None; reg.meshes.len()]; for n in ROCKS.into_iter().chain(CARS.iter().map(|c| c.0)) { if let (Some(i), Some(m)) = (reg.get(n), reg.get(&name_of(n))) { kinds[i.0 as usize] = Some(m) } }
        let n = sim.world.objects.iter().filter(|o| kinds.get(o.mesh.0 as usize).is_some_and(|k| k.is_some())).count(); Remains { kinds, all: Vec::with_capacity(n) }
    }
    /// Once per destroyed object.
    pub(crate) fn add(&mut self, sim: &Sim, object: u32) {
        let Some(o) = sim.world.objects.get(object as usize) else { return }; let Some(mesh) = self.kinds.get(o.mesh.0 as usize).copied().flatten() else { return }; if self.all.len() >= self.all.capacity() { return }
        // it lies on what is under it: flat on floors, along the slope outdoors
        let hit = sim.phys.raycast(o.pos + Vec3::Y * 0.6, Vec3::NEG_Y, 2.5, |w| w == Owner::Object(object)); let (y, soil) = match hit { Some(h) => (h.pos.y, h.owner == Owner::Terrain), None => (sim.phys.ground(o.pos.x, o.pos.z), true) }; let g = |x: f32, z: f32| sim.phys.ground(o.pos.x + x, o.pos.z + z); let e = 0.9;
        let up = if soil { vec3(g(-e, 0.0) - g(e, 0.0), 2.0 * e, g(0.0, -e) - g(0.0, e)).normalize_or(Vec3::Y) } else { Vec3::Y }; let f = (o.rot * Vec3::NEG_Z).xz(); let yaw = (-f.x).atan2(-f.y);
        self.all.push((object, mesh, vec3(o.pos.x, y, o.pos.z), Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(yaw)));
    }
    pub fn draw(&self, eye: Vec3, range: f32, mut f: impl FnMut(Drawn)) { let r = range.min(120.0); for &(object, mesh, pos, rot) in &self.all { if pos.distance_squared(eye) < r * r { f(Drawn { object, mesh, pos, rot }) } } }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { u(self.all.len() as u64); for a in &self.all { u(a.0 as u64); u(a.2.y.to_bits() as u64) } }
}
