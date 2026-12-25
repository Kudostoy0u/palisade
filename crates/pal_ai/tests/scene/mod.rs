//! Staged meetings between one bot and a scripted player on the real island, and a watcher that counts what bots
//! do in their boxes. Shared by `examples/duel.rs` (numbers) and `tests/duel.rs` (limits).
#![allow(dead_code)]
use pal_ai::bot::Act;
use pal_ai::build::boxed;
use pal_ai::*;
use pal_core::math::*;
use pal_core::*;
use pal_sim::*;
use std::sync::Arc;

/// Somebody slower than this stands still (m/s).
const STILL: f32 = 0.5;
/// A stay in a box is "idle" once this long goes by without a shot, a heal, a build or a step (seconds).
pub const IDLE_LIMIT: f32 = 6.0;
/// After a hit from afar a bot is watched for so long (seconds).
pub const AFTER: f32 = 10.0;

pub struct Island {
    pub reg: MeshRegistry,
    pub world: Arc<WorldData>,
    /// multipliers of the hand error to try: with the distance, and in metres (None = as shipped)
    pub hand: Option<(f32, f32)>,
}

impl Island {
    pub fn new(props: bool) -> Island {
        let mut reg = MeshRegistry::new();
        if props {
            pal_props::register(&mut reg);
            pal_build::register(&mut reg);
        }
        pal_world::proxy::fill(&mut reg);
        let world = Arc::new(pal_world::generate(1, &reg));
        Island { reg, world, hand: None }
    }
}

/// Bots of one stage. Each has its own character; only one of them is awake at a time.
pub const CAST: u32 = 10;

/// A match in which actor 0 is the scripted player and one bot after the other meets him. Building the walking
/// map takes most of the time of a short scene, so many scenes share one.
pub struct Stage {
    sim: Sim,
    ai: AiDirector,
    inputs: Vec<InputFrame>,
    rng: Rng,
    phase: Phase,
}

impl Stage {
    pub fn new(island: &Island, seed: u64, skill: f32) -> Stage {
        let config = SimConfig { seed, bots: CAST, ground_start: true };
        let sim = Sim::new(island.world.clone(), &island.reg, &config);
        let mut ai = AiDirector::new(&sim, AiConfig { skill }, seed);
        ai.set_crops(CropMap::new(&island.world, &island.reg));
        if let Some((sigma, track)) = island.hand {
            (ai.tune.sigma, ai.tune.track) = (sigma, track);
        }
        let inputs = vec![InputFrame::default(); sim.actors.len()];
        let phase = sim.phase;
        Stage { sim, ai, inputs, rng: Rng::new(seed ^ 0x51), phase }
    }

    /// Wake bot `id` (1..=CAST) with a fresh memory and put everybody else to sleep.
    fn call(&mut self, id: ActorId) {
        // the scene before may have ended with an elimination, and with it the match
        (self.sim.phase, self.sim.winner) = (self.phase, None);
        for actor in &mut self.sim.actors {
            let on = actor.id == id || actor.id == 0;
            actor.alive = on;
            actor.mv.mode = if on { MoveMode::Ground } else { MoveMode::Dead };
            (actor.action, actor.edit, actor.build_piece, actor.recoil) = (Default::default(), None, None, Vec2::ZERO);
            (actor.last_hit_by, actor.last_hit_time) = (None, -99.0);
        }
        for i in 0..=CAST {
            self.ai.drive(&self.sim, i, false);
            self.inputs[i as usize] = InputFrame::default();
        }
        self.ai.drive(&self.sim, id, true);
    }
}

fn flat(v: Vec3) -> Vec2 {
    vec2(v.x, v.z)
}

fn on_ground(sim: &Sim, q: Vec2) -> Vec3 {
    vec3(q.x, sim.phys.ground(q.x, q.y), q.y)
}

/// Open country: from the first place the whole strip of `half` metres to both sides of the second one is in view.
fn open_pair(sim: &Sim, ai: &AiDirector, rng: &mut Rng, distance: f32, half: f32) -> Option<(Vec3, Vec3)> {
    let edge = WORLD_HALF - 150.0;
    for _ in 0..4000 {
        let here = vec2(rng.range(-edge, edge), rng.range(-edge, edge));
        let dir = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU));
        let (from, to) = (on_ground(sim, here), on_ground(sim, here + dir * distance));
        if from.y < 1.0 || to.y < 1.0 || (from.y - to.y).abs() > distance * 0.15 + 1.0 {
            continue;
        }
        let eye = from + Vec3::Y * 1.6;
        let seen = (-2..=2).all(|k| {
            let q = on_ground(sim, flat(to) + dir.perp() * half * k as f32 * 0.5);
            let clear = |up: f32| sim.phys.line_clear(eye, q + Vec3::Y * up, |_| false);
            clear(0.5) && clear(1.6) && (q.y - to.y).abs() < half * 0.3 + 0.3
        });
        let walkable = |p: Vec3| ai.nav().nearest(&sim.phys, p, 0.6).is_some();
        if seen && walkable(from) && walkable(to) {
            return Some((from, to));
        }
    }
    None
}

fn place(actor: &mut Actor, at: Vec3, look_at: Vec3) {
    let (yaw, pitch) = dir_to_yaw_pitch(look_at - at);
    let mv = &mut actor.mv;
    (mv.pos, mv.vel, mv.mode, mv.grounded) = (at, Vec3::ZERO, MoveMode::Ground, true);
    (mv.yaw, mv.pitch) = (yaw, pitch);
}

/// What a bot hit in a staged fight against a running player.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rate {
    pub shots: u32,
    pub hits: u32,
    /// the same for the first five rounds of the fight
    pub first: [u32; 2],
    /// of `hits`, those on the head
    pub heads: u32,
    pub damage: f32,
    pub aim: f32,
    /// from the first round to 200 points of damage (seconds), if it came to that
    pub kill: Option<f32>,
}

/// How the scripted player moves while the bot shoots at him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    /// sprints and turns back every 0.7 to 1.8 s
    Dodge,
    /// sprints straight across, and turns only at the end of a long way
    Straight,
    /// walks sideways while aiming back, as in a gunfight
    Strafe,
    /// stands and aims
    Stand,
    /// crouches in one place and looks at the bot
    Crouch,
    /// creeps to and fro, crouched, looking at the bot
    Creep,
}

/// The bot fights for `seconds` against somebody who sprints to and fro at this distance. Nobody dies.
pub fn range_trial(stage: &mut Stage, id: ActorId, gait: Gait, distance: f32, seconds: f32) -> Option<Rate> {
    let item = ItemKind::AssaultRifle;
    let half = if gait == Gait::Straight { 16.0f32.min(distance) } else { 7.0 };
    stage.call(id);
    let Stage { sim, ai, inputs, rng, .. } = stage;
    let bot = id as usize;
    let (bot_at, player_at) = open_pair(sim, ai, rng, distance, half)?;
    place(&mut sim.actors[0], player_at, bot_at);
    place(&mut sim.actors[bot], bot_at, player_at);
    let ammo = pal_sim::gun(item, Rarity::Uncommon)?.ammo;
    sim.actors[bot].slots = [None; 5];
    sim.actors[bot].slots[0] = Some(Stack::new(item, Rarity::Uncommon, 1));
    let side = (flat(player_at) - flat(bot_at)).normalize_or(Vec2::X).perp();
    let (mut sign, mut turn_at, mut began) = (1.0f32, 0.0f32, None::<f32>);
    let mut rate = Rate { aim: ai.bot(id)?.t.aim, ..Default::default() };
    let start = sim.time;
    while sim.time - start < seconds + 6.0 && began.is_none_or(|t| sim.time - t < seconds) {
        sim.storm.active = false;
        let now = sim.time;
        for a in &mut sim.actors {
            (a.health, a.shield, a.res) = (100.0, 100.0, [0; 3]);
        }
        sim.actors[bot].ammo[ammo] = 300;
        // the player has hit it: it knows about him and takes the fight
        if now - sim.actors[bot].last_hit_time > 3.0 {
            (sim.actors[bot].last_hit_by, sim.actors[bot].last_hit_time) = (Some(0), now);
        }
        // it may step about, but the distance stays the one we measure
        let gap = flat(sim.actors[bot].mv.pos).distance(flat(bot_at));
        if gap > distance * 0.1 + 1.5 {
            sim.actors[bot].mv.pos = bot_at;
        }
        let along = (flat(sim.actors[0].mv.pos) - flat(player_at)).dot(side);
        if now > turn_at || along * sign > half {
            sign = if along.abs() > half { -along.signum() } else { -sign };
            turn_at = now + if gait == Gait::Straight { 99.0 } else { rng.range(0.7, 1.8) };
        }
        ai.think(sim, inputs);
        let run = side * sign;
        let at_bot = flat(sim.actors[bot].mv.pos) - flat(sim.actors[0].mv.pos);
        let ahead = if matches!(gait, Gait::Dodge | Gait::Straight) { run } else { at_bot };
        let yaw = dir_to_yaw_pitch(vec3(ahead.x, 0.0, ahead.y)).0;
        let right = yaw_right(yaw);
        let mv = match gait {
            Gait::Dodge | Gait::Straight => vec2(0.0, 1.0),
            Gait::Strafe | Gait::Creep => vec2(run.dot(vec2(right.x, right.z)).signum(), 0.0),
            Gait::Stand | Gait::Crouch => Vec2::ZERO,
        };
        inputs[0] = InputFrame { yaw, mv, sprint: ahead == run, ..Default::default() };
        let low = matches!(gait, Gait::Crouch | Gait::Creep);
        inputs[0].crouch_pressed = sim.actors[0].mv.crouch != low;
        sim.step(inputs);
        let (mut shot, mut damage, mut heads) = (0, 0.0, 0);
        for event in sim.events.drain(..) {
            match event {
                GameEvent::Shot { actor, .. } if actor == id => shot += 1,
                GameEvent::Damage { target: 0, by: Some(by), amount, head, .. } if by == id => {
                    damage += amount;
                    heads = heads.max(u32::from(head));
                }
                _ => {}
            }
        }
        if shot > 0 {
            let begin = *began.get_or_insert(now);
            let hit = u32::from(damage > 0.0);
            if rate.shots < 5 {
                rate.first = [rate.first[0] + shot, rate.first[1] + hit];
            }
            rate.shots += shot;
            rate.hits += hit;
            rate.heads += heads;
            rate.damage += damage;
            if rate.damage >= 200.0 && rate.kill.is_none() {
                rate.kill = Some(now - begin);
            }
        }
    }
    Some(rate)
}

/// Follows one actor and measures how long it sits in a box doing nothing at all.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoxWatch {
    place: Vec3,
    busy_until: f32,
    since: Option<f32>,
    counted: bool,
    /// longest idle stay so far, and how many went over the limit (seconds, count)
    pub longest: f32,
    pub over: u32,
}

impl BoxWatch {
    /// Call once per tick. `acted` = it fired or placed or edited something in this tick.
    pub fn see(&mut self, sim: &Sim, actor: &Actor, acted: bool) {
        let healing = actor.action.kind == ActionKind::Consume || actor.reloading();
        let moved = actor.mv.pos.distance(self.place) > 0.8;
        let idle = actor.alive && boxed(sim, actor) && !healing && !moved && !acted;
        if !idle {
            self.place = actor.mv.pos;
            (self.since, self.counted) = (None, false);
            return;
        }
        let since = *self.since.get_or_insert(sim.time);
        let stay = sim.time - since;
        if stay > IDLE_LIMIT && !self.counted {
            self.counted = true;
            self.over += 1;
        }
        self.longest = self.longest.max(stay);
    }
}

/// What somebody did in the ten seconds after being hit from afar.
#[derive(Clone, Debug, Default)]
pub struct Answer {
    pub distance: f32,
    /// first shot, first real step (3 m away from the place), box closed: seconds after the hit
    pub shot: Option<f32>,
    pub moved: Option<f32>,
    pub boxed: Option<f32>,
    /// metres won towards (+) or away from (-) the shooter
    pub closer: f32,
    /// seconds of healing, in a box, in a box without doing anything
    pub healing: f32,
    pub in_box: f32,
    pub idle_box: f32,
    /// standing in view without a shot, a step, a heal or a build (seconds)
    pub frozen: f32,
    /// longest time within a metre of one place; the same without a shot, a heal, a reload or a build (seconds)
    pub stay: f32,
    pub stay_idle: f32,
    pub hidden: bool,
    pub died: bool,
    pub acts: Vec<&'static str>,
}

impl Answer {
    /// One word for the whole answer.
    pub fn kind(&self) -> &'static str {
        match () {
            _ if self.died => "died",
            _ if self.closer > 8.0 => "closed in",
            _ if self.closer < -8.0 => "ran away",
            _ if self.shot.is_some() => "shot back",
            _ if self.moved.is_some() && self.hidden => "took cover",
            _ if self.boxed.is_some() => "only the box",
            _ if self.moved.is_some() => "moved about",
            _ => "nothing",
        }
    }

    /// When it had made up its mind: a shot or a real step (seconds after the hit).
    pub fn decided(&self) -> Option<f32> {
        match (self.shot, self.moved) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }
}

/// A player in the open hits a passing bot from `distance` metres and goes on firing single rounds at it, of which
/// about every third hits.
pub fn far_trial(stage: &mut Stage, id: ActorId, distance: f32, trace: bool) -> Option<Answer> {
    stage.call(id);
    let Stage { sim, ai, inputs, rng, .. } = stage;
    let who = id as usize;
    let (bot_at, player_at) = open_pair(sim, ai, rng, distance, 3.0)?;
    place(&mut sim.actors[0], player_at, bot_at);
    place(&mut sim.actors[who], bot_at, player_at);
    sim.actors[who].mv.yaw = rng.range(-3.0, 3.0);
    let kit = [
        Stack::new(ItemKind::AssaultRifle, Rarity::Uncommon, 1),
        Stack::new(ItemKind::PumpShotgun, Rarity::Common, 1),
        Stack::new(ItemKind::ShieldSmall, Rarity::Common, 4),
        Stack::new(ItemKind::Medkit, Rarity::Common, 1),
    ];
    for actor in &mut sim.actors {
        (actor.health, actor.shield, actor.ammo, actor.res) = (100.0, 100.0, [90; 5], [120, 60, 0]);
        actor.slots = [None; 5];
        actor.slots.iter_mut().zip(kit).for_each(|(slot, stack)| *slot = Some(stack));
    }
    let start = sim.time;
    let (mut hit, mut answer) = (None::<(f32, Vec3)>, Answer::default());
    let mut next_shot = start + 3.0;
    // where this round goes beside the bot: the first one hits, later ones as often as a good player's (metres)
    let mut beside = Vec3::ZERO;
    // where it has been standing and since when; the second starts again whenever it does something
    let mut stood = [(Vec3::ZERO, 0.0f32); 2];
    while hit.map_or(sim.time - start < 14.0, |(t, _)| sim.time - t < AFTER) {
        sim.storm.active = false;
        let now = sim.time;
        (sim.actors[0].health, sim.actors[0].shield, sim.actors[0].ammo[1]) = (100.0, 100.0, 90);
        if hit.is_none() {
            // it wanders while it does not know: stay near the open place
            let bot = &mut sim.actors[who];
            if flat(bot.mv.pos).distance(flat(bot_at)) > 6.0 {
                bot.mv.pos = bot_at;
            }
        }
        ai.think(sim, inputs);
        let target = sim.actors[who].mv.pos + Vec3::Y * 1.1 + sim.actors[who].mv.vel * DT + beside;
        let me = &sim.actors[0];
        let (yaw, pitch) = aim_angles_in(&me.mv, me.ads, target, &sim.phys);
        let fire = now > next_shot && me.ads > 0.9;
        let select_slot = (me.selected != 1).then_some(1);
        inputs[0] = InputFrame {
            yaw: yaw - me.recoil.y,
            pitch: pitch - me.recoil.x,
            ads: true,
            fire,
            fire_pressed: fire,
            select_slot,
            reload_pressed: me.slots[0].is_some_and(|s| s.mag == 0),
            ..Default::default()
        };
        sim.step(inputs);
        let (mut fired, mut built, mut first_hit) = (false, false, false);
        for event in sim.events.drain(..) {
            match event {
                GameEvent::Shot { actor: 0, .. } => {
                    next_shot = now + rng.range(0.4, 0.8);
                    beside = if hit.is_some() { rng.on_sphere() * rng.range(0.0, 1.2) } else { Vec3::ZERO };
                }
                GameEvent::Shot { actor, .. } if actor == id => fired = true,
                GameEvent::PiecePlaced { actor, .. } | GameEvent::EditConfirm { actor, .. } if actor == id => built = true,
                GameEvent::Damage { target, by: Some(0), .. } if target == id => first_hit = hit.is_none(),
                _ => {}
            }
        }
        let bot = &sim.actors[who];
        if first_hit {
            hit = Some((now, bot.mv.pos));
            answer.distance = bot.mv.pos.distance(player_at);
            stood = [(bot.mv.pos, now); 2];
        }
        let Some((since, place)) = hit else { continue };
        let after = now - since;
        if !bot.alive {
            answer.died = true;
            break;
        }
        let act = ai.bot(id).map_or("none", |b| Act::NAMES[b.act.index()]);
        if answer.acts.last() != Some(&act) {
            answer.acts.push(act);
        }
        if trace && sim.tick.is_multiple_of(15) {
            let walls = boxed(sim, bot);
            println!("   {after:5.2} s {act:8} {:6.1} moved v {:4.1} boxed {walls} {:?} hp {:.0}+{:.0}", bot.mv.pos.distance(place), flat(bot.mv.vel).length(), bot.action.kind, bot.health, bot.shield);
        }
        let inside = boxed(sim, bot);
        let healing = bot.action.kind == ActionKind::Consume;
        let still = flat(bot.mv.vel).length() < STILL;
        let nothing = still && !fired && !built && !healing && !bot.reloading();
        for (busy, spot) in [false, fired || built || healing || bot.reloading()].into_iter().zip(&mut stood) {
            if busy || bot.mv.pos.distance(spot.0) > 1.0 {
                *spot = (bot.mv.pos, now);
            }
        }
        answer.stay = answer.stay.max(now - stood[0].1);
        answer.stay_idle = answer.stay_idle.max(now - stood[1].1);
        answer.shot = answer.shot.or(fired.then_some(after));
        answer.moved = answer.moved.or((bot.mv.pos.distance(place) > 3.0).then_some(after));
        answer.boxed = answer.boxed.or(inside.then_some(after));
        answer.healing += if healing { DT } else { 0.0 };
        answer.in_box += if inside { DT } else { 0.0 };
        answer.idle_box += if inside && nothing { DT } else { 0.0 };
        answer.frozen += if !inside && nothing { DT } else { 0.0 };
        answer.closer = place.distance(player_at) - bot.mv.pos.distance(player_at);
        let (eye, chest) = (player_at + Vec3::Y * 1.6, bot.mv.pos + Vec3::Y * 1.2);
        answer.hidden = !sim.phys.line_clear(eye, chest, |_| false);
    }
    hit.map(|_| answer)
}

/// A clear sightline between a rifleman and either an idle player or another
/// rifleman. Nobody is tagged or told to attack. Record actual shots.
pub fn unprovoked(stage: &mut Stage, bots_only: bool) -> [Option<f32>; 3] {
    stage.call(1);
    let Stage { sim, ai, inputs, rng, .. } = stage;
    let (from, to) = open_pair(sim, ai, rng, 36.0, 7.0).expect("open ground");
    let opponent = if bots_only { 2 } else { 0 };
    if bots_only {
        sim.actors[0].alive = false;
        sim.actors[0].mv.mode = MoveMode::Dead;
        sim.actors[2].alive = true;
        ai.drive(sim, 2, true);
    }
    for (id, at, other) in [(1, from, to), (opponent, to, from)] {
        let a = &mut sim.actors[id];
        place(a, at, other);
        a.shield = 100.0;
        a.res = [0; 3];
        if id != 0 {
            let gun = ItemKind::AssaultRifle;
            a.slots[0] = Some(Stack::new(gun, Rarity::Uncommon, 1));
            a.ammo[pal_sim::gun(gun, Rarity::Uncommon).unwrap().ammo] = 180;
        }
    }
    let mut shot = [None; 3];
    sim.events.clear();
    for _ in 0..300 {
        sim.storm.active = false;
        ai.think(sim, inputs);
        sim.step(inputs);
        for event in sim.events.drain(..) {
            if let GameEvent::Shot { actor, .. } = event {
                shot[actor as usize].get_or_insert(sim.time);
            }
        }
        if shot[1].is_some() && (!bots_only || shot[2].is_some()) { break }
    }
    shot
}
