//! Everything the sandbox does to the rest of the sim, and what the sim tells it about hits, goes through here.
use crate::*;
use pal_core::phys::*;

/// Hurt an actor, shield first; the sim decides on credit and elimination. True when it counted.
pub fn harm(sim: &mut Sim, v: usize, by: Option<ActorId>, amount: f32, pos: Vec3) -> bool { sim.harm(v as u32, by, amount, pos, None, false) }
/// Damage a build piece or world object.
pub fn harm_solid(sim: &mut Sim, o: Owner, dmg: f32, pos: Vec3) { sim.harm_solid(o, dmg, pos) }
/// Something struck one of our props in the last step. For a blast `pos` is its middle, away from the skin.
#[derive(Clone, Copy, Debug)]
pub struct Hit { pub prop: u32, pub by: Option<ActorId>, pub dmg: f32, pub pos: Vec3, pub nrm: Vec3 }
/// Our own props that were hit in the last step, `base..base + n` counted from 0. Bullets, blows and blasts alike; damage as against a player.
pub fn hits(sim: &Sim, base: u32, n: usize) -> impl Iterator<Item = Hit> + '_ {
    sim.prop_hits.iter().filter_map(move |h| h.prop.checked_sub(base).filter(|i| (*i as usize) < n).map(|i| Hit { prop: i, by: h.by, dmg: h.dmg, pos: h.pos, nrm: h.nrm }))
}
