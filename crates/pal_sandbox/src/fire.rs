//! Driftwood fires. Somebody has stacked wood in a ring of stones; twenty of your own set it alight. While it burns everybody beside it gets better,
//! friend or not, and its smoke stands over the trees for the whole island to see: that is the price.
use crate::{models::*, *};
use pal_core::{math::*, mesh::*, phys::*};
use std::f32::consts::{PI, TAU};

/// Fires stand on the island. They wait for their flames, smoke and crackle.
pub const PLACED: bool = false;
/// `UseTarget::id` of fire 0.
pub const USE: u32 = 1 << 26;
const FIRES: u32 = SANDBOX_PROP + (7 << 16);
pub const COST: u32 = 20;
/// Seconds it burns, seconds until somebody can stack it up again, health per second, and how close one has to be.
pub const BURN: f32 = 25.0;
pub const COLD: f32 = 60.0;
pub const WARM: f32 = 2.4;
pub const NEAR: f32 = 3.2;

/// `left` > 0: burning. `rest` > 0: burnt down.
pub struct Fire { pub pos: Vec3, pub yaw: f32, tilt: Quat, pub left: f32, pub rest: f32 }
impl Fire { pub fn near(&self, p: Vec3) -> bool { let d = p - self.pos; self.left > 0.0 && d.y.abs() < 2.0 && xz(d).length_squared() < NEAR * NEAR } }
#[derive(Default)]
pub struct Fires { pub list: Vec<Fire> }
impl Fires {
    pub fn new(sim: &mut Sim, spots: &[(Vec3, f32)]) -> Fires {
        Fires { list: spots.iter().enumerate().map(|(k, (p, yaw))| { let n = sim.phys.hf.normal(p.x, p.z); let tilt = Quat::from_rotation_arc(Vec3::Y, n.normalize_or(Vec3::Y)); let q = tilt * Quat::from_rotation_y(*yaw);
            sim.phys.add_all(&[Shape::Cyl { c: Vec3::ZERO, r: 0.62, h: 0.24 }, Shape::Cyl { c: Vec3::Y * 0.2, r: 0.3, h: 0.5 }], *p, q, 1.0, Owner::Prop(FIRES + k as u32)); Fire { pos: *p, yaw: *yaw, tilt: q, left: 0.0, rest: 0.0 } }).collect() }
    }
    pub(crate) fn offers(&self, a: &Actor, out: &mut Vec<UseOffer>) {
        for (k, f) in self.list.iter().enumerate() { if f.left > 0.0 || f.pos.distance_squared(a.mv.pos) > 9.0 { continue } let (verb, enabled) = if f.rest > 0.0 { ("Still smouldering", false) } else if a.res[0] < COST { ("Needs 20 wood", false) } else { ("Light it for 20 wood", true) };
            out.push(UseOffer { target: UseTarget { owner: UseOwner::Sandbox, id: USE + k as u32 }, pos: f.pos + Vec3::Y * 0.5, reach: USE_REACH, bias: 0.12, hold: 0.7, title: "Driftwood fire", verb, rarity: None, enabled }) }
    }
    pub(crate) fn light(&mut self, sim: &mut Sim, k: usize, by: ActorId) {
        let (Some(f), Some(a)) = (self.list.get_mut(k), sim.actors.get_mut(by as usize)) else { return }; if f.left > 0.0 || f.rest > 0.0 || a.res[0] < COST { return }
        a.res[0] -= COST; f.left = BURN; sim.events.push(GameEvent::Sandbox(SandboxEvent::FireLit { actor: by, pos: f.pos }));
    }
    pub(crate) fn step(&mut self, sim: &mut Sim) {
        for f in &mut self.list { if f.rest > 0.0 { f.rest -= DT } if f.left <= 0.0 { continue } f.left -= DT; if f.left <= 0.0 { f.left = 0.0; f.rest = COLD; sim.events.push(GameEvent::Sandbox(SandboxEvent::FireDown { pos: f.pos })) } }
        // two fires never add up
        for a in &mut sim.actors { if a.alive && a.health < 100.0 && self.warms(a.mv.pos) { a.health = (a.health + WARM * DT).min(100.0) } }
    }
    pub(crate) fn coast(&mut self) { for f in &mut self.list { if f.rest > 0.0 { f.rest -= DT } if f.left > 0.0 { f.left -= DT; if f.left <= 0.0 { f.left = 0.0; f.rest = COLD } } } }
    pub fn warms(&self, p: Vec3) -> bool { self.list.iter().any(|f| f.near(p)) }
    /// The nearest fire that helps an actor with this much wood: burning long enough, or ready to be lit.
    pub fn nearest(&self, p: Vec3, r: f32, wood: u32) -> Option<usize> { self.list.iter().enumerate().filter(|(_, f)| f.left > 8.0 || f.left <= 0.0 && f.rest <= 0.0 && wood >= COST).map(|(k, f)| (f.pos.distance_squared(p), k)).filter(|d| d.0 < r * r).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1) }
    pub(crate) fn draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) { for q in &self.list { if q.pos.distance_squared(eye) < range * range * 6.0 { f(if q.left > 0.0 { CAMP + 1 } else if q.rest > 0.0 { CAMP + 2 } else { CAMP }, q.pos, q.tilt, 1.0) } } }
    pub(crate) fn ambience(&self, eye: Vec3, range: f32, f: &mut impl FnMut(Ambience)) {
        // smoke is seen from far away
        for (k, q) in self.list.iter().enumerate() { if q.left > 0.0 && q.pos.distance_squared(eye) < range * range * 9.0 { f(Ambience { key: 0x7300_0000 + k as u32, kind: AmbienceKind::Campfire, pos: q.pos + Vec3::Y * 0.2, dir: Vec3::Y, size: 0.45, k: smoothstep(0.0, 1.5, BURN - q.left) * smoothstep(0.0, 5.0, q.left).max(0.15) }) } }
    }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for f in &self.list { u(f.left.to_bits() as u64 | (f.rest.to_bits() as u64) << 32) } }
}

pub fn register(reg: &mut MeshRegistry) {
    for k in 0..3 { let m = heap(k).bake_ao(48, 0.5, true); let (a, b) = (m.simplified(0.4, 0.02), m.simplified(0.15, 0.05)); reg.add_lods(NAMES[CAMP + k], vec![(m, 16.0), (a, 50.0), (b, 240.0)], vec![]); }
}
/// Fresh, burning, burnt down: a ring of beach stones, a tepee of bleached driftwood that chars and falls in, kindling, a log to sit on.
fn heap(state: usize) -> MeshData {
    let mut m = MeshData::new(); let mut g = Rng::new(61);
    // ash and scorched sand under it
    m.append(&tone(lathe(&[vec2(0.0, 0.035), vec2(0.3, 0.05), vec2(0.5, 0.03), vec2(0.62, -0.03)], 28).displace(0.015, 7.0, 3).smooth_normals(50.0).paint(Mat::Dirt, [255; 3]), |p, _| { let r = rad(p) + 0.1 * noise3(p * 9.0, 2); mix_rgb(if state == 2 { [172, 168, 162] } else { [70, 62, 56] }, [122, 104, 82], smoothstep(0.25, 0.6, r)) }));
    let stones = 11; for i in 0..stones { let a = i as f32 / stones as f32 * TAU + g.range(-0.07, 0.07); let z = g.range(0.105, 0.15); let c = mix_rgb([124, 126, 128], [196, 188, 172], g.f()); let s = sphere(z, 14).displace(z * 0.22, 1.1 / z, i + 3).smooth_normals(50.0).scaled(vec3(1.0, 0.72, 1.18)).ry(-a + g.range(-0.3, 0.3)).paint(Mat::Rock, [255; 3]).at(vec3(a.cos() * 0.54, z * 0.42, a.sin() * 0.54));
        m.append(&tone(s, |p, _| mix_rgb([44, 40, 40], c, smoothstep(0.38, if state == 0 { 0.42 } else { 0.58 }, rad(p) + 0.04 * noise3(p * 20.0, 5))))); }
    // driftwood: crooked, no two alike, forked here and there, silver outside; black from the middle outwards once it has burnt
    let sticks = if state == 2 { 7 } else { 12 }; for i in 0..sticks { let a = i as f32 / sticks as f32 * TAU + g.range(-0.2, 0.2); let r = [0.046f32, 0.026, 0.034, 0.055, 0.022][i % 5] * g.range(0.9, 1.1); let foot = vec3(a.cos(), 0.0, a.sin()) * g.range(0.30, 0.42); let over = g.range(0.02, 0.2);
        let lean = if state == 2 { g.range(0.07, 0.2) } else { g.range(0.5, 0.86) }; let head = vec3(-a.cos() * over, lean, -a.sin() * over) + if state == 2 { vec3(-a.cos(), 0.0, -a.sin()) * 0.1 } else { Vec3::ZERO }; let (w1, w2, ph) = (g.range(-0.07, 0.07), g.range(-0.03, 0.03), g.f() * TAU); let across = vec3(-a.sin(), 0.25, a.cos());
        let path: Vec<Vec3> = (0..=9).map(|k| { let t = k as f32 / 9.0; foot.lerp(head, t) + across * (w1 * (t * PI).sin() + w2 * (t * 9.0 + ph).sin()) + Vec3::Y * 0.05 }).collect(); let w: Vec<f32> = (0..=9).map(|k| { let t = k as f32 / 9.0; r * (1.0 - 0.6 * t) * (1.0 + 0.13 * (t * 11.0 + ph).sin()) }).collect(); let silver = mix_rgb([150, 136, 118], [204, 194, 176], g.f());
        let mut s = tube(&path, &w, 9); if i % 3 == 0 { let b = path[5]; let d = (across * if i % 2 == 0 { 1.0 } else { -1.0 } + Vec3::Y * 0.8).normalize_or(Vec3::Y) * g.range(0.1, 0.18); s.append(&tube(&[b, b + d * 0.55 + Vec3::Y * 0.01, b + d], &[r * 0.5, r * 0.36, r * 0.16], 7)); }
        let s = s.displace(0.009, 18.0, i as u32 + 20).smooth_normals(44.0).paint(Mat::WoodRough, [255; 3]); m.append(&tone(s, |p, _| { let char = smoothstep(0.34, 0.12, rad(p) + 0.08 * noise3(p * 14.0, 8)); let grain = noise3(vec3(p.x * 46.0, p.y * 5.0, p.z * 46.0), 1).abs(); let c = mul_rgb(silver, 0.62 + 0.5 * grain + 0.22 * smoothstep(0.0, 0.5, p.y)); if state == 0 { c } else { mix_rgb(c, [26, 23, 22], if state == 2 { char.max(0.65) } else { char }) } })); }
    // kindling and dry weed while it waits; embers while it burns and for a while after
    if state == 0 { for i in 0..16 { let a = g.f() * TAU; let r = g.range(0.02, 0.2); let p = vec3(a.cos() * r, 0.05, a.sin() * r); let d = vec3(g.range(-1.0, 1.0), g.range(0.15, 0.9), g.range(-1.0, 1.0)).normalize_or(Vec3::Y) * g.range(0.12, 0.24); m.append(&tube(&[p, p + d], &[0.007, 0.003], 5).paint(Mat::WoodRough, if i % 3 == 0 { [150, 128, 74] } else { [142, 116, 88] })); } }
    else { for i in 0..15 { let a = g.f() * TAU; let r = g.f().sqrt() * 0.27; let z = g.range(0.025, 0.05); let e = sphere(z, 8).displace(z * 0.4, 0.9 / z, i).smooth_normals(30.0).at(vec3(a.cos() * r, 0.06, a.sin() * r)); let glow = if state == 1 { 235 } else { 70 }; m.append(&if i % 4 == 3 { e.paint(Mat::Rock, [38, 34, 34]) } else { e.paint(Mat::Rock, [255, 104, 30]).emissive(glow) }); } }
    // the seat: a washed-up trunk, crooked and split, with the stumps of two branches and rests of bark
    let path: Vec<Vec3> = (0..=12).map(|k| { let t = k as f32 / 12.0; vec3((t - 0.5) * 1.3, 0.03 * (t * 5.0).sin(), 0.05 * (t * 4.0 + 1.0).sin()) }).collect(); let w: Vec<f32> = (0..=12).map(|k| { let t = k as f32 / 12.0; 0.165 - 0.045 * t + 0.012 * (t * 17.0).sin() }).collect(); let mut log = tube(&path, &w, 20);
    log.append(&tube(&[vec3(-0.25, 0.08, 0.02), vec3(-0.29, 0.21, 0.06), vec3(-0.33, 0.26, 0.08)], &[0.05, 0.036, 0.03], 9)); log.append(&tube(&[vec3(0.22, 0.03, 0.08), vec3(0.27, 0.08, 0.22)], &[0.045, 0.03], 9));
    let log = log.displace(0.03, 5.5, 9).displace(0.008, 21.0, 4).smooth_normals(40.0).paint(Mat::WoodRough, [255; 3]);
    m.append(&tone(log, |p, _| { let grain = noise3(vec3(p.x * 4.0, p.y * 34.0, p.z * 34.0), 6); let split = smoothstep(0.05, 0.0, (p.z - 0.05 + 0.03 * (p.x * 9.0).sin()).abs() - 0.004) * smoothstep(0.05, 0.12, p.y); let bark = smoothstep(0.1, 0.28, noise3(p * vec3(3.0, 5.0, 5.0), 12)) * smoothstep(0.1, -0.05, p.y); let cut = smoothstep(0.62, 0.645, p.x.abs());
        let c = mul_rgb(mix_rgb([176, 164, 146], [208, 200, 184], 0.5 + grain), 0.86 + 0.2 * grain); let c = mix_rgb(c, [92, 72, 56], bark); let c = mix_rgb(c, mul_rgb([198, 164, 118], 1.0 + 0.09 * (vec2(p.y, p.z).length() * 130.0).sin()), cut); mix_rgb(c, [54, 44, 38], split) }).ry(0.35).at(vec3(0.25, 0.13, -1.12))); m
}
