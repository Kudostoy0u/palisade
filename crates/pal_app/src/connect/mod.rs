//! Feature crates joined to a running match. Each has one file here; the rest of the application calls only the functions of `Extra`, one line each.
//! Order in a tick: `think` (bots that the feature borrows) -> the player's input -> `before` -> `Sim::step` -> `after`. Everything up to there is part of
//! the simulation and must stay deterministic; `draw`, `sound` and `hud` only read.
pub mod build;
pub mod living;
pub mod sandbox;
pub mod swim;

use crate::{autorun::Args, play::Match, scene::View};
use pal_ai::AiDirector;
use pal_core::{scene::*, *};
use pal_fx::Fx;
use pal_sim::Sim;

/// State of all connected features for one match.
#[derive(Default)]
pub struct Extra { pub sandbox: Option<sandbox::Link>, pub living: Option<living::Link> }
impl Extra {
    /// After `Sim::new` and before `AiDirector::new`: features add colliders the bots' map must see.
    pub fn new(sim: &mut Sim, reg: &MeshRegistry, seed: u64) -> Extra { let sandbox = Some(sandbox::Link::new(sim, reg, seed)); Extra { sandbox, living: Some(living::Link::new(sim, reg)) } }
    /// Right after `AiDirector::new`.
    pub fn attach(&self, sim: &Sim, ai: Option<&mut AiDirector>) { if let (Some(l), Some(ai)) = (&self.living, ai) { l.attach(sim, ai) } }
    pub fn think(&mut self, sim: &Sim, inputs: &mut [InputFrame], ai: Option<&AiDirector>) { if let (Some(s), Some(ai)) = (&mut self.sandbox, ai) { s.think(sim, inputs, ai) } if let Some(l) = &mut self.living { l.think(sim, inputs) } }
    pub fn before(&mut self, sim: &mut Sim, inputs: &mut [InputFrame]) { if let Some(s) = &mut self.sandbox { s.sb.before(sim, inputs) } if let Some(l) = &mut self.living { l.live.before(sim, inputs) } }
    pub fn after(&mut self, sim: &mut Sim, mut ai: Option<&mut AiDirector>) { if let Some(s) = &mut self.sandbox { s.after(sim, ai.as_deref_mut()) } if let Some(l) = &mut self.living { l.after(sim, ai) } }
    /// World objects that a feature draws itself: hide the fixed copies when the match begins.
    pub fn begin(&self, cmds: &mut Vec<(u32, bool)>) { if let Some(s) = &self.sandbox { cmds.extend(s.hidden.iter().map(|o| (*o, false))) } }
    /// After `Stage::build`. `shaking` = what the stage draws itself this frame.
    pub fn draw(&mut self, w: &WorldData, alpha: f32, cam: &Camera, aspect: f32, shaking: &[u32], fx: &mut Fx, out: &mut FrameScene, cmds: &mut Vec<(u32, bool)>) {
        let v = View::new(cam, aspect); if let Some(s) = &mut self.sandbox { s.draw(cam, &v, fx, out) } if let Some(l) = &mut self.living { l.draw(w, alpha, cam, &v, shaking, out, cmds) }
    }
    /// Where a world object is now when it is not at its place on the island (an open door). None = at its place.
    pub fn placed(&self, object: u32, alpha: f32) -> Option<(Vec3, Quat)> { self.living.as_ref()?.live.doors.pose(object, alpha) }
    /// Lasting sounds, every frame before `Audio::update`.
    pub fn sound(&self, a: &mut pal_audio::Audio) { if let Some(s) = &self.sandbox { a.sandbox(&s.amb) } }
    pub fn hud(&self, sim: &Sim, id: ActorId, h: &mut HudState) { h.sandbox = Default::default(); if let Some(s) = &self.sandbox { s.hud(sim, id, h) } }
}
/// Script commands of the features (`cheats::run` hands over what it does not know).
pub fn cheat(m: &mut Match, a: &Args) -> Result<(), String> { match a.s(0) { "food" | "pump" | "brine" => sandbox::cheat(m, a), "door" => living::cheat(m, a), "swim" => swim::cheat(m, a), o => Err(format!("unknown command '{o}'")) } }
