#![allow(dead_code)]
#[allow(unused_imports)] pub use pal_core::{math::*, phys::*, *};
pub use pal_living::*;
pub use pal_sim::*;
#[allow(unused_imports)] pub use pal_core::glam::Vec3Swizzles;
use std::sync::{Arc, OnceLock};

pub const Y: f32 = 5.0;
pub fn reg() -> &'static MeshRegistry { static R: OnceLock<MeshRegistry> = OnceLock::new(); R.get_or_init(fresh) }
/// A registry of one's own, to change it.
pub fn fresh() -> MeshRegistry { let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_living::models::register(&mut r); pal_living::shards::register(&mut r); pal_living::trees::register(&mut r); pal_build::register(&mut r); r }
pub fn obj(m: &str, p: Vec3, yaw: f32) -> WorldObject { let part = m.rsplit('/').next().unwrap_or(""); WorldObject { mesh: reg().id(m), pos: p + Vec3::Y * Y, rot: Quat::from_rotation_y(yaw), scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: if part.starts_with("wall") { 200.0 } else { 60.0 }, yield_: 8 }), surface: Surface::Wood, solid: true } }
pub fn world(objects: Vec<WorldObject>) -> WorldData {
    WorldData { terrain: Terrain { hf: HeightField::flat(65, 32.0, Y), splat_a: vec![], splat_b: vec![], tint: vec![] }, objects, loot: vec![], pois: (0..5).map(|i| Poi { name: format!("P{i}"), pos: Vec2::from_angle(i as f32 * 1.3) * 300.0, radius: 70.0, named: true }).collect(), water: vec![], map: Image::new(1, 1), lobby: vec3(0.0, Y, 0.0) }
}
/// A wall along X through the origin with a doorway in the middle, walls on both sides, `extra` around it. The door is hung by `furnish` and starts closed.
pub fn house(extra: Vec<WorldObject>) -> WorldData {
    let mut o = vec![obj("kit/suburb/wall_door", Vec3::ZERO, 0.0), obj("kit/suburb/wall", vec3(-5.0, 0.0, 0.0), 0.0), obj("kit/suburb/wall", vec3(5.0, 0.0, 0.0), 0.0)]; o.extend(extra);
    let mut w = world(o); let r = furnish(&mut w, reg(), 1); assert_eq!((r.doorways, r.hung), (1, 1), "{r:?}"); let d = w.objects.last_mut().unwrap(); d.rot = Quat::IDENTITY; w
}
pub struct Set { pub s: Sim, pub l: Living, pub ev: Vec<GameEvent> }
/// Actors at the given spots, facing -Z.
pub fn set(w: WorldData, spots: &[Vec3]) -> Set {
    let w = Arc::new(w); let mut s = Sim::new(w, reg(), &SimConfig { seed: 3, bots: spots.len() as u32 - 1, ground_start: true });
    for (a, p) in s.actors.iter_mut().zip(spots) { a.mv = pal_move::MoveState::spawn(*p + Vec3::Y * Y, 0.0, MoveMode::Ground); a.mv.grounded = true; a.bot = false }
    s.storm.active = false; s.events.clear(); let mut l = Living::new(&s, reg()); l.fell = true; l.alive = true; Set { s, l, ev: vec![] }
}
impl Set {
    pub fn idle(&self) -> Vec<InputFrame> { self.s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }).collect() }
    pub fn tick(&mut self, i: &[InputFrame]) { self.l.before(&mut self.s, i); self.s.step(i); self.l.after(&mut self.s); self.ev.append(&mut self.s.events) }
    pub fn run(&mut self, n: usize, mut f: impl FnMut(&Set, usize, &mut [InputFrame])) { for t in 0..n { let mut i = self.idle(); f(self, t, &mut i); self.tick(&i) } }
    pub fn wait(&mut self, n: usize) { self.run(n, |_, _, _| {}) }
    /// Actor `i` looks at the door and presses use for one tick.
    pub fn press(&mut self, who: &[usize]) { let mut i = self.idle(); for &a in who { self.look(a, &mut i[a]); i[a].use_pressed = true; i[a].use_held = true } self.tick(&i) }
    pub fn look(&self, a: usize, inp: &mut InputFrame) { let c = self.s.actors[a].center(); if let Some(p) = self.door().offer(c).map(|o| o.pos) { let d = p - self.s.actors[a].mv.eye(); inp.yaw = (-d.x).atan2(-d.z); inp.pitch = d.y.atan2(vec2(d.x, d.z).length()) } }
    pub fn door(&self) -> &Door { &self.l.doors.all[0] }
    pub fn pos(&self, i: usize) -> Vec3 { self.s.actors[i].mv.pos }
    pub fn count(&self, f: impl Fn(&LivingEvent) -> bool) -> usize { self.ev.iter().filter(|e| matches!(e, GameEvent::Living(l) if f(l))).count() }
    /// Deepest overlap of any body with any resting leaf.
    pub fn overlap(&self) -> f32 { self.l.doors.all.iter().filter(|d| d.state == DoorState::Rest).flat_map(|d| self.s.actors.iter().filter(|a| a.alive).map(move |a| d.hinge.in_body(d.angle, a, 0.0))).fold(0.0, f32::max) }
    /// Colliders the world holds for this door.
    pub fn solid(&self) -> usize { let o = self.door().object; self.s.objects[o as usize].colliders.len() }
}
