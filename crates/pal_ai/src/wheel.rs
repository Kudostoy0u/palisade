//! Bots at the wheel. A bot on its own with a long way before it, to the next circle or to a far goal, takes a parked
//! car when that saves time and nobody is near. It drives there, gets out, and leaves the car at once when somebody
//! shoots at it or comes close: it fights on foot. How to drive is `pal_vehicle::bot`; here is only who drives, where
//! to, and when he stops. Mates stay on foot: they follow a person.
//!
//! A bot that finds itself in a vehicle without having chosen it, because it took over the body of a player who left,
//! gets out as soon as the vehicle is slow. That works without roads as well. The pilot of a plane is left alone.
//!
//! Off: `BOTS_DRIVE` = false, or no call of [`AiDirector::set_roads`]. Per tick, after `think` and before
//! `Vehicles::before`: [`AiDirector::drive_cars`].
use crate::bot::{Act, Bot, Cmd};
use crate::nav::PathService;
use crate::sense::Eyes;
use crate::{AiDirector, World};
use pal_core::math::lerp;
use pal_core::{vec2, vec3, ActorId, InputFrame, MoveMode, UseOwner, Vec3, VehicleId, VehicleKind};
use pal_sim::{Actor, Sim};
use pal_vehicle::bot::{DriveMap, DriveState, Driver, Planner, Why};
use pal_vehicle::{Car, Vehicles};

const BOTS_DRIVE: bool = true;
/// No more than so many bots with a car, on the way to it or at the wheel, at a time.
const MOST: usize = 3;
/// A way shorter than this is walked, and a car farther off than that is not fetched (metres).
const LONG_WAY: f32 = 150.0;
const FETCH: f32 = 45.0;
/// It has to save so much time (seconds).
const SAVES: f32 = 10.0;
/// Somebody known within this distance, not longer ago than that, and nobody gets in or stays in (metres, seconds).
const DANGER: f32 = 70.0;
const RECENT: f32 = 6.0;
/// So long after a hit he does not think of driving (seconds).
const SHOT_AT: f32 = 5.0;
/// One bot is asked every so many ticks: the question costs a look at the map.
const ASK: u64 = 6;
/// Cells of the map searched per tick, for all drivers together.
const SEARCH: u32 = 1500;
/// The walk to the car and a whole trip end after so long, and the next one begins no earlier than that (seconds).
const WALK: f32 = 25.0;
const TRIP: f32 = 120.0;
const REST: f32 = 60.0;
/// Near enough to the goal (metres).
const THERE: f32 = 12.0;
/// He gets out below this speed (metres per second), and presses the key every so many ticks until he is out.
const STEP_OUT: f32 = 4.0;
const PRESS: u64 = 20;

/// What the bot itself knows of it: beside which door he gets in, and where he looks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Errand {
    door: Vec3,
    look: Vec3,
}

struct Run {
    who: ActorId,
    car: VehicleId,
    to: Vec3,
    since: f32,
    /// at the wheel; before that he is on the way to the car
    driver: Option<Driver>,
    leaving: bool,
}

/// Totals for tests and trials.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WheelStats {
    /// set out for a car, and sat down at the wheel
    pub set_out: u32,
    pub drove: u32,
    /// reached the goal, got out because of somebody, and gave up for another reason (stuck, no way, no fuel)
    pub arrived: u32,
    pub danger: u32,
    pub gave_up: u32,
    /// of those that gave up: the car did not get on
    pub stuck: u32,
}

/// All bots with a car.
pub(crate) struct Crew {
    map: DriveMap,
    /// about 2.4 MB, so it is there only while somebody has a car
    plan: Option<Planner>,
    runs: Vec<Run>,
    next: usize,
    /// per actor: not before this time again (match time in seconds)
    rested: Vec<f32>,
    stats: WheelStats,
}

impl AiDirector {
    /// Bots may drive from now on. `map` is the one the cars were parked with (`spawn::plan_on`).
    pub fn set_roads(&mut self, map: DriveMap) {
        if BOTS_DRIVE {
            let rested = vec![0.0; self.bots.len()];
            let stats = WheelStats::default();
            self.crew = Some(Box::new(Crew { map, plan: None, runs: vec![], next: 0, rested, stats }));
        }
    }

    /// Once a tick, after `think` and before `Vehicles::before`.
    pub fn drive_cars(&mut self, sim: &Sim, cars: &mut Vehicles, inputs: &mut [InputFrame]) {
        if let Some(mut crew) = self.crew.take() {
            crew.tick(self, sim, cars, inputs);
            self.crew = Some(crew);
        }
        self.leave_strange_cars(sim, cars, inputs);
    }

    pub fn wheel_stats(&self) -> WheelStats {
        self.crew.as_ref().map(|c| c.stats).unwrap_or_default()
    }

    /// Is bot `id` on the way to a car, or in a vehicle? Then nobody else gives him anything to do.
    pub fn has_car(&self, id: ActorId) -> bool {
        self.bot(id).is_some_and(|b| b.aboard || b.errand.is_some())
    }

    /// Notes who sits in a vehicle, and lets those get out who have not chosen it.
    fn leave_strange_cars(&mut self, sim: &Sim, cars: &Vehicles, inputs: &mut [InputFrame]) {
        let crew = self.crew.as_ref();
        for (i, bot) in self.bots.iter_mut().enumerate() {
            let Some(bot) = bot else { continue };
            let who = i as ActorId;
            let car = cars.aboard(who).and_then(|id| cars.car(id));
            bot.aboard = car.is_some();
            let Some(car) = car else { continue };
            let up = sim.actors.get(i).is_some_and(|a| a.alive && a.down.is_none());
            let chosen = crew.is_some_and(|c| c.runs.iter().any(|r| r.who == who));
            let pilot = car.kind == VehicleKind::Plane && cars.riders().get(i).is_some_and(|r| r.seat == 0);
            if up && !chosen && !pilot {
                if let Some(input) = inputs.get_mut(i) {
                    step_out(car, sim.tick, input);
                }
            }
        }
    }

    /// Where bot `id` would drive to now, if he would.
    fn trip(&self, sim: &Sim, id: ActorId) -> Option<Vec3> {
        let actor = sim.actors.get(id as usize).filter(|a| a.alive && a.down.is_none())?;
        let on_foot = actor.mv.mode == MoveMode::Ground && actor.mv.grounded && !actor.mv.swimming;
        let bot = self.bot(id).filter(|b| on_foot && b.raid.is_none() && !b.in_danger(actor, sim.time))?;
        let to = match bot.act {
            Act::Rotate => bot.zone_goal()?,
            Act::Roam => bot.roam_pt?,
            _ => return None,
        };
        let alone = self.squads.of(id).is_none();
        (alone && flat(to - actor.mv.pos) > LONG_WAY).then_some(to)
    }

    fn bot_mut(&mut self, id: ActorId) -> Option<&mut Bot> {
        self.bots.get_mut(id as usize)?.as_mut()
    }
}

impl Crew {
    fn tick(&mut self, ai: &mut AiDirector, sim: &Sim, cars: &mut Vehicles, inputs: &mut [InputFrame]) {
        if let Some(plan) = &mut self.plan {
            plan.work(&self.map, SEARCH);
        }
        let mut runs = std::mem::take(&mut self.runs);
        runs.retain_mut(|run| {
            let goes_on = self.go_on(run, ai, sim, cars, inputs);
            if !goes_on {
                if let Some(plan) = &mut self.plan {
                    plan.forget(run.who);
                }
                cars.claim_seat(run.who, None);
                if let Some(bot) = ai.bot_mut(run.who) {
                    bot.errand = None;
                    bot.plan_again();
                }
                if let Some(at) = self.rested.get_mut(run.who as usize) {
                    *at = sim.time + REST;
                }
            }
            goes_on
        });
        self.runs = runs;
        if self.runs.is_empty() {
            self.plan = None;
        }
        if sim.tick.is_multiple_of(ASK) && self.runs.len() < MOST {
            self.ask(ai, sim, cars);
        }
    }

    /// Asks the next bot whether he wants a car.
    fn ask(&mut self, ai: &mut AiDirector, sim: &Sim, cars: &mut Vehicles) {
        self.next = (self.next + 1) % self.rested.len().max(1);
        let who = self.next as ActorId;
        let rested = self.rested.get(self.next).is_some_and(|at| sim.time >= *at);
        if !rested || self.runs.iter().any(|r| r.who == who) {
            return;
        }
        let Some(to) = ai.trip(sim, who) else { return };
        let Some(from) = sim.actors.get(self.next).map(|a| a.mv.pos) else { return };
        let far = |c: &Car| c.body.pos.distance(from);
        let free = |c: &&Car| far(c) < FETCH && cars.may_board(who, c.id) && !self.runs.iter().any(|r| r.car == c.id);
        let near = cars.cars.iter().filter(free).min_by(|a, b| far(a).total_cmp(&far(b)));
        let Some(car) = near.filter(|c| self.map.worth_it(from, to, c).is_some_and(|s| s > SAVES)) else { return };
        let (id, errand) = (car.id, Errand { door: door(car), look: car.middle() });
        if let Some(bot) = ai.bot_mut(who) {
            bot.errand = Some(errand);
            cars.claim_seat(who, Some(id));
            self.stats.set_out += 1;
            self.runs.push(Run { who, car: id, to, since: sim.time, driver: None, leaving: false });
        }
    }

    /// One tick of one bot with a car. False: it is over.
    fn go_on(
        &mut self,
        run: &mut Run,
        ai: &mut AiDirector,
        sim: &Sim,
        cars: &mut Vehicles,
        inputs: &mut [InputFrame],
    ) -> bool {
        let Some(actor) = sim.actors.get(run.who as usize).filter(|a| a.alive && a.down.is_none()) else { return false };
        let Some(bot) = ai.bot_mut(run.who) else { return false };
        let aboard = cars.aboard(run.who) == Some(run.car);
        let Some(driver) = &mut run.driver else {
            if aboard {
                let mut driver = Driver::new(run.who, lerp(0.6, 1.0, bot.t.skill));
                driver.go(run.to, THERE);
                run.driver = Some(driver);
                run.since = sim.time;
                bot.errand = None;
                self.stats.drove += 1;
                return true;
            }
            let upright = cars.car(run.car).is_some_and(|c| !c.flipped());
            let in_time = sim.time - run.since < WALK;
            return bot.errand.is_some() && in_time && upright && cars.may_board(run.who, run.car);
        };
        let Some(car) = cars.car(run.car).filter(|_| aboard) else { return false };
        let plan = self.plan.get_or_insert_with(Planner::new);
        let out = driver.tick(sim, car, &self.map, plan);
        if !run.leaving {
            let danger = bot.in_danger(actor, sim.time);
            let ends = match out.state {
                _ if danger => Some(&mut self.stats.danger),
                DriveState::Arrived => Some(&mut self.stats.arrived),
                DriveState::GetOut(_) => Some(&mut self.stats.gave_up),
                DriveState::Driving if sim.time - run.since > TRIP => Some(&mut self.stats.gave_up),
                DriveState::Driving => None,
            };
            if let Some(count) = ends {
                *count += 1;
                run.leaving = true;
                self.stats.stuck += u32::from(!danger && matches!(out.state, DriveState::GetOut(Why::Stuck)));
            }
        }
        let Some(input) = inputs.get_mut(run.who as usize) else { return false };
        *input = out.input;
        if run.leaving {
            step_out(car, sim.tick, input);
        }
        true
    }
}

impl Bot {
    /// Is somebody near, or has somebody just shot at him?
    pub(crate) fn in_danger(&self, a: &Actor, now: f32) -> bool {
        let near = |k: &&crate::sense::Contact| {
            !k.down && k.aware >= 1.0 && now - k.known < RECENT && k.pos.distance(a.mv.pos) < DANGER
        };
        now - a.last_hit_time < SHOT_AT || self.senses.contacts.iter().find(near).is_some()
    }

    /// On the way to a car, and in. True while that is what he does.
    pub(crate) fn to_the_car(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &mut Cmd) -> bool {
        let Some(errand) = self.errand else { return false };
        let calm = !matches!(self.act, Act::Fight(_) | Act::Flee(_) | Act::Heal | Act::Hunt(_));
        if !calm || self.in_danger(a, w.sim.time) {
            self.errand = None;
            return false;
        }
        if self.walk(w, paths, a, errand.door, 0.8, c) {
            let way = errand.look - a.mv.eye();
            c.look = Some(pal_core::math::dir_to_yaw_pitch(way));
            c.sprint = false;
            let offered = a.offer.is_some_and(|o| o.enabled && o.target.owner == UseOwner::Vehicle);
            c.use_pressed = offered && w.sim.tick.is_multiple_of(PRESS);
        }
        true
    }

    /// At the wheel or beside the driver: he looks round, so that he knows when somebody is near. Others steer.
    pub(crate) fn ride(&mut self, w: &World, a: &Actor, think: bool, rays: &mut u32) -> InputFrame {
        if think {
            let eyes = Eyes { range: lerp(120.0, 210.0, self.t.skill), notice: lerp(0.7, 1.5, self.t.skill) };
            self.senses.look_past(w.sim, a, &w.sh.hidden, &eyes, w.crops, &mut self.rng, rays);
        }
        InputFrame { yaw: self.aim.yaw, pitch: self.aim.pitch, ..Default::default() }
    }
}

/// Brakes, and presses the key to get out once the car is slow.
fn step_out(car: &Car, tick: u64, input: &mut InputFrame) {
    let speed = car.speed();
    input.mv = vec2(0.0, if speed > 1.0 { -1.0 } else if speed < -1.0 { 1.0 } else { 0.0 });
    input.use_pressed = speed.abs() < STEP_OUT && tick.is_multiple_of(PRESS);
}

/// Where one stands to get in at the driver's side.
fn door(car: &Car) -> Vec3 {
    let spec = car.spec();
    let along = spec.seats.first().map_or(0.0, |s| s.hip.z);
    car.body.at(vec3(-(spec.size.x * 0.5 + 0.8), 0.0, along))
}

fn flat(way: Vec3) -> f32 {
    vec2(way.x, way.z).length()
}
