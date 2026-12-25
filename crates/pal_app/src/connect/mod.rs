//! Feature crates joined to a running match. Each has one file here; the rest of the application calls only the functions of `Extra`, one line each.
//! Order in a tick: `think` (bots that the feature borrows) -> the player's input -> `before` -> `Sim::step` -> `after`. Everything up to there is part of
//! the simulation and must stay deterministic; `draw`, `sound` and `hud` only read.
pub mod build; pub mod crops;
pub mod downs;
pub mod options; pub mod replay; pub mod living; pub mod cape; pub mod hair; pub mod online;
pub mod gestures; pub mod first_matches; pub mod guide;
pub mod home;
pub mod lobby;
pub mod sandbox;
pub mod party_home;
pub mod social;
pub mod wake;
pub mod scope;
pub mod swim;
pub mod tape;
pub mod teams;
pub mod ui_sounds;
pub mod vehicle;
pub mod closet;
pub mod backs;
pub mod colours;
pub mod wardrobe;
pub mod watch;

use crate::{autorun::Args, play::Match, scene::View};
use pal_ai::AiDirector;
use pal_core::{scene::*, *};
use pal_fx::Fx;
use pal_sim::Sim;

/// State of all connected features for one match.
#[derive(Default)]
pub struct Extra { pub sandbox: Option<sandbox::Link>, pub living: Option<living::Link>, pub vehicle: Option<vehicle::Link>, pub crops: Option<pal_core::crops::CropMap>, pub downs: downs::Helpers }
/// Riders on a cargo line hang from the handle: the drawn body and the hit shapes (`Actor.line`) always change together. Off = both stand upright.
pub const RIDE: bool = true;
fn upright(sim: &mut Sim) { if !RIDE { for a in &mut sim.actors { a.line = None } } }
impl Extra {
    /// After `Sim::new` and before `AiDirector::new`: features add colliders the bots' map must see.
    pub fn new(sim: &mut Sim, reg: &MeshRegistry, seed: u64) -> Extra { let sandbox = Some(sandbox::Link::new(sim, reg, seed)); Extra { downs: Default::default(), sandbox, living: Some(living::Link::new(sim, reg).running(sim, reg)), vehicle: Some(vehicle::Link::new(sim, reg, seed)), crops: Some(pal_core::crops::CropMap::new(&sim.world, reg)) } }
    /// For a match on a server: the same, but every vehicle comes from there.
    pub fn online(sim: &mut Sim, reg: &MeshRegistry, seed: u64) -> Extra { let sandbox = Some(sandbox::Link::online(sim, reg, seed)); Extra { downs: Default::default(), sandbox, living: Some(living::Link::new(sim, reg)), vehicle: Some(vehicle::Link::with(sim, reg, &[])), crops: Some(pal_core::crops::CropMap::new(&sim.world, reg)) } }
    /// Right after `AiDirector::new`.
    pub fn attach(&self, sim: &Sim, ai: Option<&mut AiDirector>) { if let (Some(l), Some(ai)) = (&self.living, ai) { l.attach(sim, ai) } }
    pub fn think(&mut self, sim: &Sim, inputs: &mut [InputFrame], ai: Option<&AiDirector>) { if let (Some(s), Some(ai)) = (&mut self.sandbox, ai) { s.think(sim, inputs, ai) } if let Some(l) = &mut self.living { l.think(sim, inputs, ai) } }
    pub fn before(&mut self, sim: &mut Sim, inputs: &mut [InputFrame]) { self.downs.before(sim, inputs); if let Some(v) = &mut self.vehicle { v.before(sim, inputs) } if let Some(s) = &mut self.sandbox { s.sb.before(sim, inputs); upright(sim) } if let Some(l) = &mut self.living { l.live.before(sim, inputs) } }
    pub fn after(&mut self, sim: &mut Sim, mut ai: Option<&mut AiDirector>) {
        // the fuel stop sees the vehicles of the last tick, and what it does to them counts in this one
        if let (Some(s), Some(v)) = (&mut self.sandbox, &self.vehicle) { s.sb.vehicles(&v.v.snapshots) }
        if let Some(s) = &mut self.sandbox { s.after(sim, ai.as_deref_mut()); upright(sim) } if let (Some(s), Some(v)) = (&self.sandbox, &mut self.vehicle) { for o in &s.sb.fuel.out { v.v.outside(sim, o.vehicle, o.fuel, o.damage, o.push, o.by); } }
        if let Some(v) = &mut self.vehicle { v.after(sim, ai.as_deref_mut()) } if let Some(l) = &mut self.living { if let Some(v) = &self.vehicle { l.live.loose.vehicles(&v.v.snapshots) } l.after(sim, ai.as_deref_mut()); for c in l.live.harvest.mown() { if let Some(m) = &mut self.crops { m.mow(*c) } if let Some(ai) = &mut ai { ai.mow(*c) } } }
    }
    /// World objects that a feature draws itself: hide the fixed copies when the match begins.
    pub fn begin(&self, cmds: &mut Vec<(u32, bool)>) { if let Some(s) = &self.sandbox { cmds.extend(s.hidden.iter().map(|o| (*o, false))) } }
    /// After `Stage::build`. `shaking` = what the stage draws itself this frame.
    pub fn draw(&mut self, sim: &Sim, w: &WorldData, reg: &MeshRegistry, body: Option<Vec3>, dt: f32, alpha: f32, cam: &Camera, aspect: f32, shaking: &[u32], fx: &mut Fx, out: &mut FrameScene, cmds: &mut Vec<(u32, bool)>) {
        if let Some(c) = &self.crops { crops::trail(c, sim, self.vehicle.as_ref().map_or(&[], |l| &l.v.snapshots), alpha, cam.pos, out) }
        let v = View::new(cam, aspect); if let Some(l) = &mut self.vehicle { l.draw(sim, alpha, cam, &v, fx, out) } if let Some(s) = &mut self.sandbox { s.draw(cam, &v, fx, out) } if let Some(l) = &mut self.living { l.draw(w, reg, body, dt, alpha, cam, &v, shaking, out, cmds) }
    }
    /// Where a world object is now when it is not at its place on the island (an open door, a searched fridge), and its mesh. None = at its place.
    pub fn placed(&self, w: &WorldData, object: u32, alpha: f32) -> Option<(MeshId, Vec3, Quat)> { self.living.as_ref()?.live.look(w, object, alpha).map(|d| (d.mesh, d.pos, d.rot)) }
    /// Before `CameraRig::update`, for the actor on screen.
    pub fn camera(&self, id: ActorId, rig: &mut pal_move::CameraRig) { if let Some(s) = &self.sandbox { s.camera(id, rig) } }
    /// Lasting sounds, every frame before `Audio::update`.
    /// Every frame before `Audio::update`: what sounds for as long as it is told so.
    pub fn sound(&self, sim: &Sim, local: ActorId, a: &mut pal_audio::Audio) {
        if let Some(s) = &self.sandbox { a.sandbox(&s.amb) } a.standing(sim.alive() as u32); if let Some(c) = &self.crops { crops::sound(c, sim, local, a) } if let Some(l) = &self.living { l.sound(a) }
        let opening = sim.actors.get(local as usize).is_some_and(|p| p.interact_t > 0.0 && matches!(p.interact, Some(pal_sim::Interact::Chest(_))));
        let boosting = self.vehicle.as_ref().and_then(|l| l.v.hud(local)).is_some_and(|h| h.boosting);
        a.local_cues(opening, boosting);
        let wet: Vec<pal_audio::Swimmer> = sim.actors.iter().enumerate().filter(|(_, x)| x.alive && x.mv.swim.depth > 0.0).map(|(i, x)| pal_audio::Swimmer { actor: i as u32, pos: x.mv.pos, water: x.mv.swim }).collect(); a.swimmers(&wet, local); if let Some(v) = &self.vehicle { a.vehicles_with_rotors(&v.v.snapshots, |id| v.v.car(id).is_some_and(|c| c.paint==255 && c.wing.is_some())); a.radio(v.v.radios()) }
    }
    pub fn hud(&self, sim: &Sim, id: ActorId, h: &mut HudState) { h.down = sim.down_view(id); h.sandbox = Default::default(); h.vehicle = self.vehicle.as_ref().and_then(|v| v.v.hud(id)); h.pilot = self.vehicle.as_ref().and_then(|v| v.sight); if let Some(s) = &self.sandbox { s.hud(sim, id, h) } }
}
/// Script commands of the features (`cheats::run` hands over what it does not know).
pub fn cheat(m: &mut Match, a: &Args) -> Result<(), String> { match a.s(0) { "food" | "pump" | "brine" | "line" => sandbox::cheat(m, a), "door" => living::cheat(m, a), "search" => living::search(m, a), "birds" => living::birds(m, a), "wheat" => living::wheat(m, a), "ring" => living::ring(m, a), "ride" => living::ride(m, a), "lamp" => living::lamp(m, a), "swim" => swim::cheat(m, a), "cape" => { cape::cheat(a.s(1) != "off"); Ok(()) } "hair" => { hair::cheat(a.s(1) != "off"); Ok(()) } "car" => vehicle::cheat(m, a), "piece" => build::cheat(m, a), "knock" => downs::cheat(m, a), o => Err(format!("unknown command '{o}'")) } }
