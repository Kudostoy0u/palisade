//! People wading through standing crops are heard, and the crop lies down behind them. The one source is `CropMap`, which the bots ask as well: what is heard and what bots notice agree.
use glam::*;
use pal_audio::{Audio, BodySound};
use pal_core::{crops::CropMap, scene::{FrameScene, PlantMover}, *};
use pal_sim::{Actor, Sim};

/// lower plants bend without a sound; slower than `STILL` m/s is standing
const EAR: f32 = 40.0; const HEARD: f32 = 0.4; const STILL: f32 = 0.3; const OTHERS: usize = 6;

/// Height of the crop around the legs of `a`, 0 when he does not walk in one (in the air above it, on a ramp, seated, swimming, gliding).
fn legs(map: &CropMap, sim: &Sim, a: &Actor) -> f32 {
    if !a.alive || a.mv.mode != MoveMode::Ground || a.mv.swim.depth > 0.0 { return 0.0 }
    let p = a.mv.pos; let h = map.height(vec2(p.x, p.z)); if h > 0.0 && p.y - sim.phys.ground(p.x, p.z) < h { h } else { 0.0 }
}
/// Who is heard: the player on screen and the nearest others, as (actor, speed over ground).
fn heard(map: &CropMap, sim: &Sim, local: ActorId) -> Vec<(ActorId, f32)> {
    let Some(ear) = sim.actors.get(local as usize).map(|a| a.mv.pos) else { return vec![] };
    let mut v: Vec<(f32, ActorId, f32)> = sim.actors.iter().enumerate().filter_map(|(i, a)| { let (i, d, s) = (i as ActorId, a.mv.pos.distance(ear), vec2(a.mv.vel.x, a.mv.vel.z).length());
        (s >= STILL && a.mv.grounded && d < EAR && legs(map, sim, a) > HEARD).then_some((if i == local { -1.0 } else { d }, i, s)) }).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))); let mine = v.first().is_some_and(|x| x.1 == local); v.truncate(OTHERS + mine as usize); v.into_iter().map(|x| (x.1, x.2)).collect()
}
/// Every frame before `Audio::update`; 0.15 s without a call end the sound.
pub fn sound(map: &CropMap, sim: &Sim, local: ActorId, a: &mut Audio) { for (i, speed) in heard(map, sim, local) { a.body(i, BodySound::Crop { speed }, sim.actors[i as usize].mv.pos, local) } }

/// Off switch of the trail that people and vehicles leave in a crop.
const TRAIL: bool = true;
/// How far from the camera the crop answers (`REACH` of the renderer, and a little).
const SEEN: f32 = 62.0;
/// Every frame: who is in a crop near the camera, drawn or not; those who stand still too, around them it closes sooner. A trail must not show who is a bot.
/// How long a lane stays open is in pal_render/trace.rs (`lane`). Riders count with their vehicle, once.
pub fn trail(map: &CropMap, sim: &Sim, cars: &[pal_core::vehicle::VehicleSnapshot], alpha: f32, eye: Vec3, out: &mut FrameScene) {
    out.movers.clear(); if !TRAIL { return }
    let back = (1.0 - alpha) * pal_sim::DT; let near = |p: Vec3| p.distance(eye) < SEEN;
    for a in &sim.actors { if near(a.mv.pos) && legs(map, sim, a) > 0.0 { out.movers.push(PlantMover { pos: a.mv.pos - a.mv.vel * back, vel: a.mv.vel, vehicle: false }) } }
    for c in cars { if !near(c.pos) || vec2(c.vel.x, c.vel.z).length() < STILL || c.airborne || map.height(vec2(c.pos.x, c.pos.z)) <= 0.0 { continue } let p = c.pos - c.vel * back; out.movers.push(PlantMover { pos: vec3(p.x, sim.phys.ground(p.x, p.z), p.z), vel: c.vel, vehicle: true }) }
}
