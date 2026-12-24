//! People wading through standing crops are heard. The one source is `CropMap`, which the bots ask as well: what is heard and what bots notice agree.
use glam::*;
use pal_audio::{Audio, BodySound};
use pal_core::{crops::CropMap, *};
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
