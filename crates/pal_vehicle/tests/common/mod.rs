#![allow(dead_code)]
use pal_core::{mesh::bbox, phys::HeightField, *};
use pal_sim::*;
use pal_vehicle::*;
use std::sync::Arc;

pub const Y: f32 = 5.0;
pub fn reg() -> MeshRegistry {
    let mut r = MeshRegistry::new();
    r.add("tree", bbox(vec3(0.8, 6.0, 0.8), 0.0, 1).at(Vec3::Y * 3.0), vec![Shape::Cyl { c: Vec3::ZERO, r: 0.4, h: 6.0 }]);
    r.add("block", bbox(vec3(6.0, 4.0, 1.0), 0.0, 1).at(Vec3::Y * 2.0), vec![Shape::boxy(vec3(0.0, 2.0, 0.0), vec3(6.0, 4.0, 1.0))]);
    r.add("fence", bbox(vec3(3.0, 1.1, 0.1), 0.0, 1).at(Vec3::Y * 0.55), vec![Shape::boxy(vec3(0.0, 0.55, 0.0), vec3(3.0, 1.1, 0.1))]);
    r
}
/// Meshes for the generated island. Plain stand-ins by default, quick but without most of the city; with `PAL_REAL=1` the real ones, as far as `pal_world`'s example `cache_props` has written them.
pub fn island_meshes() -> MeshRegistry { if std::env::var_os("PAL_REAL").is_some() { pal_world::proxy::dev_registry() } else { let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); r } }
/// What lies about: mesh, position (y above the ground), yaw, hit points.
pub type Thing = (&'static str, Vec3, f32, f32);
/// 2 km of road surface with height `h(x, z)`, one sample every `step` metres.
pub fn world(reg: &MeshRegistry, step: f32, h: impl Fn(f32, f32) -> f32, road: bool, things: &[Thing]) -> WorldData {
    let n = (2048.0 / step) as usize + 1; let mut hf = HeightField::flat(n, step, Y); let o = hf.origin; for z in 0..n { for x in 0..n { hf.h[z * n + x] = h(o.x + x as f32 * step, o.y + z as f32 * step) } }
    let objects = things.iter().map(|(m, p, yaw, hp)| WorldObject { mesh: reg.id(m), pos: vec3(p.x, hf.height(p.x, p.z) + p.y, p.z), rot: Quat::from_rotation_y(*yaw), scale: 1.0, tint: [255; 4], harvest: (*hp > 0.0).then_some(Harvest { res: Resource::Wood, hp: *hp, yield_: 10 }), surface: Surface::Wood, solid: true }).collect();
    let (a, b) = if road { (vec![[0; 4]; n * n], vec![[0, 0, 255, 0]; n * n]) } else { (vec![], vec![]) };
    WorldData { terrain: Terrain { hf, splat_a: a, splat_b: b, tint: vec![] }, objects, loot: vec![], pois: (0..5).map(|i| Poi { name: format!("P{i}"), pos: Vec2::from_angle(i as f32 * 1.3) * 300.0, radius: 70.0, named: true }).collect(), water: vec![], map: Image::new(1, 1), lobby: vec3(0.0, Y, 0.0) }
}
/// Actors at the given spots (y = height above the ground), all facing -Z.
pub fn arena_in(r: &MeshRegistry, w: WorldData, spots: &[Vec3]) -> Sim {
    let mut s = Sim::new(Arc::new(w), r, &SimConfig { seed: 3, bots: spots.len() as u32 - 1, ground_start: true });
    for (a, p) in s.actors.iter_mut().zip(spots) { let y = s.phys.ground(p.x, p.z); a.mv = pal_move::MoveState::spawn(*p + Vec3::Y * y, 0.0, MoveMode::Ground); a.mv.grounded = true; }
    s.storm.active = false; s.events.clear(); s
}
pub fn arena(spots: &[Vec3]) -> Sim { let r = reg(); let w = world(&r, 32.0, |_, _| Y, true, &[]); arena_in(&r, w, spots) }
pub fn spot(s: &Sim, kind: VehicleKind, x: f32, z: f32, yaw: f32) -> Spot { Spot { kind, pos: vec3(x, s.phys.ground(x, z), z), yaw } }
/// Flat road, one vehicle at the origin, actor 0 at its wheel.
pub fn driving(kind: VehicleKind) -> (Sim, Vehicles) { let mut s = arena(&[vec3(4.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, kind, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); assert!(v.board(&mut s, 0, 0, Some(0))); (s, v) }
pub fn idle(s: &Sim) -> Vec<InputFrame> { s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }).collect() }
/// One game tick the way the app runs it.
pub fn tick(v: &mut Vehicles, s: &mut Sim, i: &mut [InputFrame]) { v.before(s, i); s.step(i); v.after(s) }
pub fn play(v: &mut Vehicles, s: &mut Sim, ticks: usize, mut f: impl FnMut(&Sim, &Vehicles, usize, &mut [InputFrame])) -> Vec<GameEvent> {
    let mut ev = vec![]; for t in 0..ticks { let mut i = idle(s); f(s, v, t, &mut i); tick(v, s, &mut i); ev.append(&mut s.events) } ev
}
/// Actor 0 holds these keys: x right, y forward.
pub fn hold(v: &mut Vehicles, s: &mut Sim, ticks: usize, x: f32, y: f32, hand: bool) -> Vec<GameEvent> { play(v, s, ticks, |_, _, _, i| { i[0].mv = vec2(x, y); i[0].jump = hand }) }
pub fn vehicle(ev: &[GameEvent], f: impl Fn(&VehicleEvent) -> bool) -> usize { ev.iter().filter(|e| matches!(e, GameEvent::Vehicle(v) if f(v))).count() }
pub fn dealt(ev: &[GameEvent], t: u32) -> f32 { ev.iter().map(|e| match e { GameEvent::Damage { target, amount, .. } if *target == t => *amount, _ => 0.0 }).sum() }
/// Everybody in one team, so that they may share a vehicle.
pub fn friends(v: &mut Vehicles) { for t in &mut v.team { *t = 0 } }
/// Watches the energy of a vehicle, m2/s2: whatever it gains beyond the work of its engine adds up here, losses take it away again. The engine is credited only while
/// it really pushes: gas pressed and a driven wheel on the ground, or the screw in the water. In the air nothing is credited, so a car that flies up shows at once.
#[derive(Default)]
pub struct Thrown { last: Option<f32>, on: bool, extra: f32, /// largest so far, and where
    pub most: f32, pub at: Vec3, /// fastest spin, rad/s
    pub spin: f32, /// highest above the ground
    pub high: f32 }
impl Thrown { pub fn see(&mut self, c: &Car, s: &Sim) -> Option<String> { let b = &c.body; let ground = s.phys.ground(b.pos.x, b.pos.z); let e = b.vel.length_squared() * 0.5 + tune::GRAVITY * b.pos.y; let v = c.speed(); let sp = c.spec();
    let on = if sp.wheels.is_empty() { let q = b.at(drive::SCREW); s.water_level(q.x, q.z).is_some_and(|l| q.y < l + 0.1) } else { sp.wheels.iter().zip(&c.tyres).any(|(w, t)| w.drive && t.on) }; let pushes = on || self.on; self.on = on;
    if c.turning.is_some() { self.last = None; self.extra = 0.0; return None }
    let work = if pushes && c.engine { (drive::thrust(sp, v, c.pedals.gas, 1.0) * v * DT).max(0.0) } else { 0.0 }; if let Some(l) = self.last { self.extra = (self.extra + e - l - work).max(0.0) } self.last = Some(e); if self.extra > self.most { self.most = self.extra; self.at = b.pos } self.spin = self.spin.max(b.ang.length()); self.high = self.high.max(b.origin().y - ground); (self.extra > LIMIT).then(|| format!("thrown: energy +{:.0} from nowhere, now {:.1} m/s", self.extra, b.vel)) } }
/// The close cases are printed, so that the worst values can be read from the log.
impl Drop for Thrown { fn drop(&mut self) { if self.most > 15.0 { println!("  close: +{:.1} from nowhere at {:.0}, at most {:.1} m above the ground, spin {:.1}", self.most, self.at, self.high, self.spin) } } }
/// Worst seen: 19.1 in the random drives at [-37, 10, -73], 15.6 on the island; before the push out of the ground was paid for it was 28.6.
/// limit: about 1.6 m of height, stricter than the old 30, agreed on 23 Dec, QA told. If a change goes over it, look at the case; the limit does not move.
pub const LIMIT: f32 = 24.0; // worst +19.1 at [-37, 10, -73], 24 Dec 00:31, QA yes
/// How long a vehicle with somebody in it is on its side or roof, seconds, the turn included, until it has been on its wheels for a second. Time in the air is not lying.
#[derive(Default)]
pub struct Lying { now: f32, up: f32, pub most: f32 }
impl Lying { pub fn see(&mut self, c: &Car, water: Option<f32>) { let afloat = water.is_some_and(|l| c.body.pos.y < l + 0.8); if c.turning.is_some() || c.body.up().y < 0.45 { self.up = 0.0; if c.turning.is_some() || c.contact || afloat { self.now += DT } self.most = self.most.max(self.now) } else { self.up += DT; if self.up > 1.0 { self.now = 0.0 } } } }
/// Nobody lies longer than this.
pub const LONGEST: f32 = 5.0;
/// Nobody in the air rises above free flight from the last touch of wheel, body or water by more than this, metres. The air only slows a car.
pub const FREE: f32 = 0.3;
#[derive(Default)]
pub struct Flight { from: Option<(Vec3, Vec3)>, t: f32, /// largest rise above free flight on the way up and on the way down, and where
    pub up: (f32, Vec3), pub down: (f32, Vec3) }
impl Flight { pub fn see(&mut self, c: &Car, s: &Sim) -> Option<String> { let b = &c.body; let touch = c.contact || c.turning.is_some() || c.tyres.iter().any(|t| t.on) || s.water_level(b.pos.x, b.pos.z).is_some_and(|l| b.origin().y < l + 0.3);
    if touch { self.from = Some((b.pos, b.vel)); self.t = 0.0; return None } let Some((p, v)) = self.from else { return None }; self.t += DT; let over = b.pos.y - (p.y + v.y * self.t - 0.5 * tune::GRAVITY * self.t * self.t); let m = if v.y > tune::GRAVITY * self.t { &mut self.up } else { &mut self.down }; if over > m.0 { *m = (over, b.pos) }
    (over > FREE && v.y > tune::GRAVITY * self.t).then(|| format!("{over:.2} m above free flight after {:.2} s in the air", self.t)) } }
/// How far the lower two wheels, or the lowest of the four, are above level ground at height `y`, by the shape of the wheels at rest.
pub fn wheels_over(c: &Car, y: f32) -> (f32, f32) { let s = c.spec(); let x = (c.body.rot * Vec3::X).y; let mut l: Vec<f32> = s.wheels.iter().map(|w| c.body.at(w.hub).y - y - x.abs() * w.w * 0.5 - w.r * (1.0 - x * x).max(0.0).sqrt()).collect(); l.sort_by(f32::total_cmp); (l[1], l[0]) }
