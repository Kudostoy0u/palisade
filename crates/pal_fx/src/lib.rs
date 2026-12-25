//! Particles, tracers, decals and lights driven by GameEvents, plus persistent emitters and camera ambience.
//!
//! **Start with** [`Fx`] ([`Fx::event`] and [`Fx::update`]), [`Spawn`] (one kind of particle), [`Emitter`] (something that smokes or drips as long as
//! it is told so).
//!
//! **Not here:** anything that decides something: smoke that hides a player is a rule and belongs to the crate that owns the rule.
//!
//! # What the renderer must honour
//! * `Particle.size` is the full quad WIDTH in metres. A non-zero `Particle.stretch` makes a quad of length |stretch| + size along that world vector, centred
//!   on `pos`; the top of the sprite (v = 0) points along it and the quad turns about that axis to face the camera. Zero stretch = camera-facing square turned
//!   by `rot` (radians, CCW). Inside this crate stretch means the FULL length; `to_renderer` converts on the way out, so a quad is never shorter than wide.
//! * `sprite` indexes an 8x8 atlas (row-major, row 0 on top). The atlas RGB is sRGB-encoded with straight alpha: sample it through an sRGB view.
//! * out = tex.rgb * color.rgb * (lit > 0 ? sun/sky light : 1), alpha = tex.a * color.a; premultiply, then scale destination attenuation by (1 - additive).
//!   Colours are authored with sunlit white = 1.0; `to_renderer` scales them to pal_render's exposure (sunlit white about 3, light on `lit` about 1.9).
//! * `soft` is the depth-fade distance in metres (0 = hard).
//! * Particles are appended sorted back to front.
//! * Decals: `size` = full width. Unrotated, the top of the sprite points up on walls and to -Z on floors: up = (|nrm.y| < 0.7 ? Y : -Z) projected on the
//!   surface, right = up x nrm; `rot` then turns it counter-clockwise seen from outside. Colour multiplies the atlas (can exceed 1); a = opacity.
//!
//! # Persistent emitters
//! Call `Fx::emitter(key, kind, pos)` every frame while a thing exists. It eases in, and eases out by itself once the calls stop, so nothing can leak.
use pal_core::{math::Rng, scene::*, *};
use std::collections::HashMap;
pub mod atlas;
mod ambient;
mod chunks;
mod drift;
mod emitters;
mod living;
mod events; mod held;
mod felling;
mod sandbox;
mod swing;
mod beacon; mod glint; mod slide; mod boat;
mod trail;
mod down;
mod hearth;
mod drive;
mod vehicles;
mod victory;
mod arms;
mod water;
mod yard;
pub mod sim;
pub use victory::register;
pub use atlas::spr;
pub use drift::DriftMap;
pub use chunks::{Chunk, Shatter, MAX_CHUNKS};
pub use emitters::Emitter;
pub use water::Swimmer;
pub use slide::{Slide, SLIDE_DUST};
pub use trail::{Flyer, Trail};
use sim::*;

/// Optional hints about the surroundings of the camera, 0..1 each. Without them the altitude decides about snow, and light foliage is assumed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Biome { pub forest: f32, pub meadow: f32, pub snow: f32, pub autumn: f32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct FxStats { pub alive: usize, pub drawn: usize, pub lights: usize, pub decals: usize, pub emitters: usize }

/// sRGB hex -> linear, scaled.
pub(crate) fn hex(h: u32, k: f32) -> Vec3 { let f = |s: u32| (((h >> s) & 255) as f32 / 255.0).powf(2.2); vec3(f(16), f(8), f(0)) * k }
/// Pull airborne dust towards grey: suspended powder is paler than the material it came from.
pub(crate) fn dull(c: Vec3) -> Vec3 { let l = c.dot(vec3(0.3, 0.6, 0.1)); c.lerp(Vec3::splat(l * 1.12), 0.42) }
/// Authoring units -> pal_render units: quad length and brightness (see the crate docs). Keep in step with part_vs in trans.metal.
fn to_renderer(p: &mut Particle) {
    let st = Vec3::from(p.stretch); let l = st.length(); if l > 1e-6 { p.stretch = (st * ((l - p.size).max(l * 0.01).max(2e-4) / l)).to_array() }
    let peak = p.color[0].max(p.color[1]).max(p.color[2]); let glow = 1.25 + 0.95 / (1.0 + 0.25 * peak * peak); let g = math::lerp(glow, 1.25, p.lit); for c in &mut p.color[..3] { *c *= g }
}
/// Inside any plausible world; false for NaN and infinities. One bad vector would otherwise reach the GPU as a NaN quad.
pub(crate) fn ok(p: Vec3) -> bool { p.abs().cmple(Vec3::splat(1e5)).all() }
/// Pieces laid end to end have to be this much longer: a cell of the atlas keeps 1/32 empty at each end, and the smaller mips take a little more. Seen in the engine: 1.075 leaves gaps of 3 %.
pub(crate) const JOIN: f32 = 1.115;
pub(crate) const CORAL: u32 = 0xFF6B4A;
pub(crate) const AMBER: u32 = 0xFFB547;
pub(crate) const CYAN: u32 = 0x58D6E8;
pub(crate) const CHALK: u32 = 0xF7F0E1;
pub(crate) const AQUA: u32 = 0x6FE0D2;
pub(crate) const LEAF: u32 = 0x9BD36A;
/// Coral for large soft shapes seen against blue sky: less blue than CORAL, so the half-transparent rim does not turn pink.
pub(crate) const CORAL_AIR: u32 = 0xFF5426;
/// Direction to the sun and of the wind, the same constants pal_render uses (frame.rs, lib.rs): grass, smoke and motes must agree.
pub(crate) const SUN: Vec3 = Vec3::new(0.5420, 0.7296, 0.4169);
pub(crate) const WIND: Vec3 = Vec3::new(0.8304, 0.0, 0.5572);

/// Something that keeps spawning for a while after an event.
#[derive(Clone, Copy)]
pub(crate) enum BurstKind { SmokeColumn(f32), Embers(f32), BuildSparkle(Vec3), DustFall(Vec3, Vec3), /// in the spray of a blowhole
    Rainbow }
#[derive(Clone, Copy)]
pub(crate) struct Burst { kind: BurstKind, pos: Vec3, age: f32, life: f32, acc: f32 }

pub struct Fx {
    pub(crate) pool: Pool, pub(crate) tracers: Tracers, pub(crate) lights: Lights, pub(crate) decals: Decals, pub(crate) bursts: Vec<Burst>, pub(crate) chunks: Vec<chunks::Flying>,
    pub(crate) cars: Vec<vehicles::Car>, /// propellers of this frame: middle, axis, radius, how much of a disc they are
    pub(crate) discs: Vec<(Vec3, Vec3, f32, f32)>,
    /// grenades in the air: last position, velocity, time of the last sighting
    /// where, velocity, last heard of, thrown at
    pub(crate) thrown: Vec<(Vec3, Vec3, f32, f32)>,
    pub(crate) lasting: Vec<sandbox::Lasting>, pub(crate) soaked: Vec<water::Soaked>, pub(crate) ripples: Vec<water::Ripple>, /// time of the last plunge of each actor
    pub(crate) plunged: Vec<(ActorId, f32)>,
    /// wing-tip ribbons, one per glider side and in a fixed order
    pub(crate) shots: Vec<held::Shot>, pub(crate) fires: Vec<held::Fire>, pub(crate) guns: Vec<held::GunAt>, pub(crate) flyers: Vec<trail::Flying>, pub(crate) slides: Vec<slide::Sliding>, pub(crate) glints: Vec<glint::Glint>, /// the newest bullet that struck something: place, normal, what
    pub(crate) tips: Vec<(u64, [Vec3; 2])>, /// sniper rounds in the air: who, end of the last piece, (how far the muzzle lay beside the path, metres flown), when
    pub(crate) flights: Vec<(ActorId, Vec3, (Vec3, f32), f32)>, /// gliders that open right now: where, when
    pub(crate) opened: Vec<(Vec3, f32)>, /// automatic fire: who, rounds since the trigger was pulled, time of the last one
    pub(crate) rounds: Vec<(ActorId, u32, f32)>, /// which way people near by look, told by [`Fx::swimmer`]
    pub(crate) facing: Vec<(ActorId, f32)>,
    pub(crate) ribbons: Vec<emitters::Ribbon>, pub(crate) traces: Vec<swing::Trace>, pub(crate) barrels: Vec<arms::Barrel>,
    pub(crate) emitters: HashMap<u64, emitters::State>, pub(crate) amb: ambient::Ambience, pub(crate) rng: Rng,
    /// frame scratch: immediate billboards and lights
    pub(crate) now: Vec<(f32, Particle)>, pub(crate) held: Vec<PointLight>, sorter: Sorter,
    pub(crate) view: View, pub(crate) cam: Camera, pub(crate) time: f32, pub(crate) wind: Vec3,
    /// destruction load of the last moments, thins out debris when a whole tower comes down
    pub(crate) load: f32,
    pub(crate) last_gun: HashMap<ActorId, ItemKind>, /// direction of the last shot of each actor, and of the last hit each actor took
    /// who folded the glider last, and when: a landing in the same tick is a touchdown
    pub(crate) folded: Option<(ActorId, f32)>,
    /// building parts that stand: where and what, because an edit reports only the place
    pub(crate) parts: Vec<(Vec3, PieceKind)>,
    /// trees cut in the last moment: object, when. Cloth of a won match, and its meshes
    pub(crate) felled: Vec<(u32, f32)>, pub(crate) flags: Vec<victory::Flag>, pub(crate) cloth: Vec<MeshId>,
    /// a chalk mark whose tree is gone: never drawn again at that place, even if the game still reports it
    pub(crate) mark_off: Option<Vec3>,
    pub(crate) aim: HashMap<ActorId, Vec3>, pub(crate) hit_dir: HashMap<ActorId, Vec3>, pub(crate) biome: Option<Biome>, pub(crate) drift: Option<DriftMap>, pub(crate) dusk: f32, stats: FxStats,
    /// ground height above which it snows when no biome hint is given
    pub snow_line: f32,
}
impl Fx {
    /// Returns the 8x8 sprite atlas (RGBA8, straight alpha) used by Particle.sprite / Decal.sprite.
    pub fn new() -> (Fx, Image) { (Fx::without_atlas(), atlas::build()) }
    /// For apps that cache the atlas on disk.
    pub fn without_atlas() -> Fx {
        let cam = Camera::default();
        Fx { shots: vec![], fires: vec![], guns: vec![], flyers: vec![], slides: vec![], glints: vec![], tips: vec![], flights: vec![], opened: vec![], facing: vec![], rounds: vec![], pool: Pool::new(), tracers: Default::default(), lights: Default::default(), decals: Default::default(), bursts: vec![], chunks: vec![], cars: vec![], discs: vec![], thrown: vec![], folded: None, parts: vec![], felled: vec![], flags: vec![], cloth: vec![], mark_off: None, ribbons: vec![], traces: vec![], barrels: vec![], lasting: vec![], soaked: vec![], ripples: vec![], plunged: vec![], emitters: HashMap::new(), amb: Default::default(), rng: Rng::new(0xF1A5), now: Vec::with_capacity(MAX_PARTICLES), held: vec![], sorter: Default::default(), view: View::new(&cam), cam, time: 0.0, wind: vec3(1.2, 0.0, 0.4), load: 0.0, last_gun: HashMap::new(), aim: HashMap::new(), hit_dir: HashMap::new(), biome: None, drift: None, dusk: 0.0, stats: Default::default(), snow_line: 95.0 }
    }
    /// How many chips, sparks, leaves and motes appear, 1 = as designed. Smoke, dust and flashes never change, so nobody sees further through them than others do.
    pub fn set_detail(&mut self, k: f32) { self.pool.extra = if k.is_finite() { k.clamp(0.1, 2.0) - 1.0 } else { 0.0 } }
    pub fn set_biome(&mut self, b: Option<Biome>) { self.biome = b }
    /// 0 = full daylight (default), 1 = dusk: brings out the lamp-flies and sends the midges home.
    pub fn set_dusk(&mut self, k: f32) { self.dusk = if k.is_finite() { k.clamp(0.0, 1.0) } else { 0.0 } }
    pub fn stats(&self) -> FxStats { self.stats }
    /// `local` = the viewed actor (first-person-ish priority).
    pub fn event(&mut self, e: &GameEvent, cam: &Camera, local: ActorId) { if !events::sane(e) { return } self.cam = *cam; self.view = View::new(cam); self.on_event(e, local) }
    /// Where the ends of a glider's canvas are in this picture, left and right as its pilot sees them, in the world, with bank, nose and opening.
    /// `key` is the one of its `Emitter::Glider`; call this first, every picture. Without it the ends of the stock glider are assumed.
    pub fn glider_tips(&mut self, key: u64, tips: [Vec3; 2]) { if ok(tips[0]) && ok(tips[1]) && self.tips.len() < 128 { self.tips.push((key, tips)) } }
    /// Keep a persistent effect alive this frame; see the crate docs.
    pub fn emitter(&mut self, key: u64, kind: Emitter, pos: Vec3) { let motion = match kind { Emitter::Glider { vel, yaw } => ok(vel) && yaw.is_finite(), Emitter::Building { half, .. } | Emitter::LightShaft { half } => ok(half), Emitter::Rotor(r) => r.is_finite(), _ => true }; if !(ok(pos) && motion) { return } let s = self.emitters.entry(key).or_insert_with(|| emitters::State::new(kind, pos)); s.touch(kind, pos) }
    /// Simulate and append to scene.particles/decals/lights. Also ambient motes, leaves, birds, storm debris around the camera.
    pub fn update(&mut self, dt: f32, time: f32, ground: &dyn Fn(f32, f32) -> f32, out: &mut FrameScene) { self.update_with(dt, time, ground, &|_, _| true, out) }
    /// The same, for a world with roofs and walls: `open(a, b)` tells whether nothing solid is between two points. Leaves, seeds and snow then stay outdoors.
    pub fn update_with(&mut self, dt: f32, time: f32, ground: &dyn Fn(f32, f32) -> f32, open: &dyn Fn(Vec3, Vec3) -> bool, out: &mut FrameScene) {
        let dt = dt.clamp(0.0, 0.1); self.cam = out.cam; self.view = View::new(&out.cam); self.time = time; let v = self.view;
        let g = 0.75 + 0.35 * (time * 0.37).sin() + 0.2 * (time * 1.13 + 1.0).sin(); let a = WIND.z.atan2(WIND.x) + 0.16 * (time * 0.05).sin(); self.wind = vec3(a.cos(), 0.0, a.sin()) * 1.7 * g;
        self.load = (self.load - dt * 14.0).max(0.0); self.held.clear(); self.now.clear();
        if dt > 0.0 { self.step_bursts(dt); self.step_ambient(dt, ground, open, out.storm, out.cut) }
        self.step_chunks(dt, ground, &mut out.instances); self.step_vehicles(dt, ground); self.step_emitters(dt, ground); self.step_flyers(dt); self.step_slides(dt); self.step_glints(dt); self.step_ribbons(dt); self.tips.clear(); self.step_traces(dt); self.step_fuses(dt); self.step_held(dt); self.step_barrels(dt); self.step_water(dt); self.step_sandbox(dt, ground); self.step_flags(dt, ground, open, &mut out.instances); if ambient::FLOCKS { self.draw_birds(dt, ground); }
        self.tracers.step(dt, &v, &mut self.now); self.pool.step(dt, time, self.wind, &v, ground, &mut self.now);
        let n = out.particles.len(); if self.now.len() > MAX_PARTICLES { self.now.sort_unstable_by(|a, b| a.0.total_cmp(&b.0)); self.now.truncate(MAX_PARTICLES) }
        for (_, p) in &mut self.now { to_renderer(p) }
        self.sorter.flush(&self.now, &mut out.particles); self.lights.step(dt, &v, &self.held, &mut out.lights); self.decals.step(dt, &v, &mut out.decals);
        self.stats = FxStats { alive: self.pool.len(), drawn: out.particles.len() - n, lights: out.lights.len(), decals: self.decals.len(), emitters: self.emitters.len() };
    }
    pub fn clear(&mut self) { self.shots.clear(); self.fires.clear(); self.guns.clear(); self.flyers.clear(); self.slides.clear(); self.glints.clear(); self.tips.clear(); self.flights.clear(); self.opened.clear(); self.facing.clear(); self.rounds.clear(); self.pool.clear(); self.tracers.0.clear(); self.lights.v.clear(); self.decals.clear(); self.bursts.clear(); self.chunks.clear(); self.thrown.clear(); self.felled.clear(); self.parts.clear(); self.flags.clear(); self.cars.clear(); self.ribbons.clear(); self.traces.clear(); self.barrels.clear(); self.lasting.clear(); self.soaked.clear(); self.ripples.clear(); self.plunged.clear(); self.emitters.clear(); self.amb = Default::default(); self.last_gun.clear(); self.aim.clear(); self.hit_dir.clear(); self.load = 0.0 }

    // ---------------------------------------------------------------- shared building blocks
    pub(crate) fn dist(&self, p: Vec3) -> f32 { (p - self.cam.pos).length() }
    /// Particle count after distance LOD: full within 22 m, a quarter at 130 m, halved behind the camera, zero past 420 m.
    pub(crate) fn n(&mut self, count: f32, p: Vec3) -> usize {
        let d = self.dist(p); if d > 420.0 { return 0 } let mut k = (1.0 - (d - 22.0) / 144.0).clamp(0.25, 1.0); if d > 6.0 && (p - self.cam.pos).dot(self.view.fwd) < 0.0 { k *= 0.5 }
        let c = count * k; c as usize + self.rng.chance(c.fract()) as usize
    }
    pub(crate) fn sph(&mut self) -> Vec3 { self.rng.on_sphere() }
    pub(crate) fn r(&mut self, a: f32, b: f32) -> f32 { self.rng.range(a, b) }
    pub(crate) fn smoke_sprite(&mut self) -> u32 { spr::SMOKE_A + self.rng.below(4) as u32 }
    /// Painted puff. Rotation stays small so the painted key light keeps coming from above.
    pub(crate) fn puff(&mut self, pos: Vec3, vel: Vec3, size: (f32, f32), life: f32, col: (Vec3, Vec3), alpha: f32) -> Spawn {
        Spawn { pos, vel, size, life, col, alpha, sprite: self.smoke_sprite(), rot: self.r(-0.5, 0.5), spin: self.r(-0.5, 0.5), ease: 3.0, fade: (0.06, 0.25), lit: 1.0, soft: size.1 * 0.35, drag: 2.6, wind: 0.5, swirl: 0.25, accel: 0.5, ..Default::default() }
    }
    pub(crate) fn dust(&mut self, pos: Vec3, vel: Vec3, size: (f32, f32), life: f32, col: Vec3, alpha: f32) { let s = self.dust_of(pos, vel, size, life, col, alpha); self.pool.add(&s) }
    pub(crate) fn dust_of(&mut self, pos: Vec3, vel: Vec3, size: (f32, f32), life: f32, col: Vec3, alpha: f32) -> Spawn { Spawn { sprite: if self.rng.chance(0.75) { spr::DUST } else { self.smoke_sprite() }, fade: (0.08, 0.15), drag: 3.6, accel: 0.25, ..self.puff(pos, vel, size, life, (dull(col), dull(col)), alpha) } }
    pub(crate) fn chip(&mut self, sprite: u32, pos: Vec3, vel: Vec3, size: f32, life: f32, col: Vec3) { let s = self.chip_of(sprite, pos, vel, size, life, col); self.pool.add(&s) }
    pub(crate) fn chip_of(&mut self, sprite: u32, pos: Vec3, vel: Vec3, size: f32, life: f32, col: Vec3) -> Spawn {
        // stone borrows the two brick chip shapes (colour divided out) so a handful of chips is never one stamp repeated
        let (sprite, col) = if sprite == spr::STONE_CHIP && self.rng.chance(0.62) { (if self.rng.chance(0.25) { spr::BRICK_CHIP_A } else { spr::BRICK_CHIP_B }, col * vec3(1.24, 3.73, 6.4)) } else { (sprite, col) };
        Spawn { pos, vel, size: (size, size * 0.92), life, col: (col, col), sprite, rot: self.r(0.0, 6.28), spin: self.r(-14.0, 14.0), lit: 1.0, soft: 0.0, fade: (0.0, 0.82), drag: 0.25, accel: -16.0, hit: Hit::Bounce(0.36), ..Default::default() } }
    pub(crate) fn spark(&mut self, pos: Vec3, vel: Vec3, w: f32, life: f32, col: Vec3, accel: f32) { self.pool.add(&Self::spark_of(pos, vel, w, life, col, accel)) }
    pub(crate) fn spark_of(pos: Vec3, vel: Vec3, w: f32, life: f32, col: Vec3, accel: f32) -> Spawn { Spawn { pos, vel, size: (w, w * 0.4), life, col: (col, col * vec3(0.8, 0.4, 0.2)), sprite: spr::SPARK, additive: 1.0, soft: 0.0, fade: (0.0, 0.5), drag: 1.6, accel, stretch: Stretch::Vel(0.045, w * 1.6, w * 14.0), hit: Hit::Bounce(0.45), ..Default::default() } }
    pub(crate) fn flash(&mut self, sprite: u32, pos: Vec3, size: (f32, f32), life: f32, col: Vec3, alpha: f32) { let s = self.flash_of(sprite, pos, size, life, col, alpha); self.pool.add(&s) }
    pub(crate) fn flash_of(&mut self, sprite: u32, pos: Vec3, size: (f32, f32), life: f32, col: Vec3, alpha: f32) -> Spawn { Spawn { pos, size, life, col: (col, col), alpha, sprite, rot: self.r(0.0, 6.28), additive: if sprite == spr::RING { 0.55 } else if sprite == spr::GLOW && col.min_element() < col.max_element() * 0.3 { 0.6 } else { 1.0 }, soft: (size.1 * 0.24).clamp(0.05, 1.6), ease: 2.0, fade: (0.0, 0.25), prio: Prio::High, ..Default::default() } }
    /// Immediate billboard for this frame only.
    pub(crate) fn draw(&mut self, pos: Vec3, size: f32, sprite: u32, col: Vec3, a: f32, additive: f32, stretch: Vec3, rot: f32) { let r = size.max(stretch.length()) * 0.71; if a > 0.004 { if let Some(z) = self.view.depth(pos, r) { self.now.push((z, Particle { pos: pos.to_array(), size, color: [col.x, col.y, col.z, a], stretch: stretch.to_array(), rot, sprite, additive, lit: 0.0, soft: 0.3 })) } } }
    pub(crate) fn burst(&mut self, kind: BurstKind, pos: Vec3, life: f32) { if self.bursts.len() < 96 { self.bursts.push(Burst { kind, pos, age: 0.0, life, acc: 0.0 }) } }
}
