//! Landing in peace: nobody shoots at somebody who is still in the air or has just touched the ground, unless he
//! starts it. And of all the bots in the air only one comes down beside a person.
use crate::bot::*;
use crate::*;

/// The peace after touching the ground (seconds).
const PEACE: f32 = 8.0;
/// Only one bot may land nearer than this to a person (metres), and how far away the others go instead.
const BESIDE: f32 = 32.0;
const ELSEWHERE: [f32; 2] = [45.0, 70.0];
/// From this height on it is clear where somebody will come down (metres).
const LOW: f32 = 90.0;

#[derive(Clone, Copy, Debug, Default)]
struct Arrival {
    air: bool,
    /// touched the ground then (sim time), and has not hurt or shot at anybody since
    since: f32,
    peace: bool,
    /// rounds fired and damage dealt when he touched the ground
    shots: u32,
    dealt: f32,
}

/// Who is in the air or has just landed.
#[derive(Clone, Debug, Default)]
pub struct Arrivals {
    all: Vec<Arrival>,
}

impl Arrivals {
    /// Once a tick.
    pub(crate) fn update(&mut self, sim: &Sim) {
        self.all.resize(sim.actors.len(), Arrival::default());
        for (arrival, actor) in self.all.iter_mut().zip(&sim.actors) {
            let air = matches!(actor.mv.mode, MoveMode::Transport | MoveMode::Skydive | MoveMode::Glide);
            if arrival.air && !air {
                *arrival = Arrival { air, since: sim.time, peace: true, shots: actor.shots, dealt: actor.damage_dealt };
            }
            arrival.air = air;
            let started = actor.shots != arrival.shots || actor.damage_dealt > arrival.dealt;
            if started || sim.time - arrival.since > PEACE {
                arrival.peace = false;
            }
        }
    }

    /// May nobody shoot at this one yet?
    pub fn in_peace(&self, id: ActorId) -> bool {
        self.all.get(id as usize).is_some_and(|a| a.air || a.peace)
    }

    /// Seconds since he touched the ground; None in the air and for those who never flew.
    fn landed(&self, id: ActorId, now: f32) -> Option<f32> {
        self.all.get(id as usize).filter(|a| !a.air && a.since > 0.0).map(|a| now - a.since)
    }
}

impl AiDirector {
    /// Sends bots that are about to land beside a person somewhere else, all but the nearest.
    pub(crate) fn spread_landings(&mut self, sim: &Sim) {
        if !sim.tick.is_multiple_of(15) {
            return;
        }
        let flying = |a: &Actor| matches!(a.mv.mode, MoveMode::Skydive | MoveMode::Glide);
        for person in sim.actors.iter().filter(|a| a.alive && !a.bot) {
            let here = xz(person.mv.pos);
            let up = person.mv.pos.y - sim.phys.ground(here.x, here.y);
            let just_down = self.shared.arrivals.landed(person.id, sim.time).is_some_and(|t| t < 12.0);
            if !(just_down || flying(person) && up < LOW) {
                continue;
            }
            // where he comes down if he goes on like this for a moment
            let spot = if just_down { here } else { here + xz(person.mv.vel) * (up / 14.0).min(3.0) };
            let stranger = |a: &&Actor| a.alive && a.bot && !self.squads.same(a.id, person.id);
            let taken = sim.actors.iter().filter(stranger).any(|a| a.mv.mode == MoveMode::Ground && xz(a.mv.pos).distance(spot) < BESIDE);
            let mut near: Vec<(f32, usize)> = sim.actors.iter().filter(stranger).filter(|a| flying(a)).filter_map(|a| {
                let d = xz(self.bots.get(a.id as usize)?.as_ref()?.land).distance(spot);
                (d < BESIDE).then_some((d, a.id as usize))
            }).collect();
            near.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            for (_, i) in near.into_iter().skip(usize::from(!taken)) {
                self.land_elsewhere(sim, i, spot);
            }
        }
    }

    /// Another place for bot `i`, away from `spot` and within reach of its glider.
    fn land_elsewhere(&mut self, sim: &Sim, i: usize, spot: Vec2) {
        let Some(bot) = self.bots.get_mut(i).and_then(|b| b.as_mut()) else { return };
        let me = &sim.actors[i];
        let height = me.mv.pos.y - bot.land.y;
        let aside = (xz(bot.land) - spot).normalize_or(Vec2::from_angle(i as f32 * 2.4));
        for turn in [0.0, 0.6, -0.6, 1.2, -1.2, 1.9, -1.9, 2.8] {
            let q = spot + Vec2::from_angle(turn).rotate(aside) * bot.rng.range(ELSEWHERE[0], ELSEWHERE[1]);
            // the glider covers more than twice its height; keep something in hand
            if xz(me.mv.pos).distance(q) > height * 1.8 {
                continue;
            }
            let ground = vec3(q.x, sim.phys.ground(q.x, q.y), q.y);
            if let Some(p) = self.nav.nearest(&sim.phys, ground, 6.0) {
                bot.land = p;
                return;
            }
        }
    }
}
