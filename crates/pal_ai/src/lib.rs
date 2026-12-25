//! Bots. They perceive through line of sight/hearing and act only by producing InputFrames.
//!
//! **Start with** [`AiDirector`] (all bots; [`AiDirector::think`] fills their inputs), [`Bot`] (what one of them wants), [`NavGrid`] (where one can
//! walk).
//!
//! **Not here:** changes to the match: a bot has the same [`InputFrame`] as a player and nothing else. Rules are in pal_sim, driving is in
//! pal_vehicle (`bot.rs`), doors and lockers of bots in pal_living (`bots.rs`).
//!
//! Call `think` once per simulation tick, before `Sim::step`. Everything is derived from the state of the sim, never from `Sim::events`, so it does not
//! matter when the app drains those. Modules: `sense` (what a bot knows), `bot` (what it wants), `fight`/`build`/`cover`/`loot`/`travel` (how it does it),
//! `aim` (its hand), `nav` (where one can walk).
pub mod aim;
pub mod bot;
mod brawler;
pub mod build;
pub mod cover;
pub mod fight;
mod first;
pub mod heavy;
pub mod loot;
pub mod mates;
pub mod names;
pub mod nav;
mod nearby;
pub mod rescue;
pub mod nerve;
mod lane;
pub mod newcomer;
pub mod sense;
mod slope;
pub mod travel;
pub mod wheel;
use bot::*;
use mates::Squads;
use nav::*;
use pal_core::{interact::UseTarget, *};
use pal_sim::*;
use sense::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct AiConfig { /// 0 novice .. 1 expert; individual bots vary around it
    pub skill: f32 }

/// Pacing knobs, by storm phase (last entry = all later phases). Set `AiDirector::tune` right after `new` to experiment.
#[derive(Clone, Debug)]
pub struct Tune { /// chance to pick a fight with somebody met by chance
    pub appetite: [f32; 8], /// the same face to face (within 7 m), added on top
    pub close: f32, /// confidence below which a bot breaks off when it can
    pub caution: [f32; 8], /// multiplier of the hand error that grows with the distance
    pub sigma: f32, /// multiplier of the hand error in metres, which counts most up close
    pub track: f32, /// closer than this a bot that is losing still stands and shoots back instead of turning its back
    pub stand: f32, /// chance scale to join a fight between two others
    pub third: f32, /// how strongly busy landing places repel
    pub crowd: f32, /// how strongly the first moments on a new target hold a bot back (first.rs): 0 = off, above 1 it also aims worse
    pub first: f32 }
impl Default for Tune { fn default() -> Self { Tune { appetite: [0.21, 0.02, 0.02, 0.03, 0.05, 0.1, 0.3, 1.0], close: 0.08, caution: [0.85, 0.85, 0.8, 0.72, 0.62, 0.5, 0.42, 0.2], sigma: 1.0, track: 1.0, stand: 14.0, third: 1.0, crowd: 1.6, first: 1.0 } } }

/// Where something usable is and what it is good for. Feature crates list these; bots need no code per feature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UseSpot { pub target: UseTarget, pub pos: Vec3, /// same values as in the crate's `UseOffer`
    pub reach: f32, pub hold: f32, /// worth in loot points (a locker is about 70), health and shield points it gives
    pub loot: f32, pub health: f32, pub shield: f32 }

/// Running totals for tuning and tests.
#[derive(Clone, Debug, Default)]
pub struct AiStats { /// seconds per activity over all bots (see `Act::NAMES`)
    pub act: [f32; 10], pub thinks: u64, pub rays: u64, pub path_requests: u64, /// blocks re-rasterised
    pub blocks: u64 }

const OBJ_CELL: f32 = 32.0;
const OBJ_N: i32 = 64;
/// Read-only helpers shared by all bots.
pub struct Shared { objs: Vec<Vec<u32>>, /// walking distance to the next circle
    /// who is hidden from sight beyond a few metres, see `AiDirector::hide`
    pub hidden: Vec<bool>, pub way: WayField, /// who is in the air or has just landed
    pub arrivals: newcomer::Arrivals, /// stands in for a person who looks for fights, only for measuring
    pub(crate) brawler: Option<ActorId> }
impl Shared {
    fn new(sim: &Sim) -> Shared {
        let mut objs = vec![vec![]; (OBJ_N * OBJ_N) as usize];
        for (i, o) in sim.world.objects.iter().enumerate() { if o.harvest.is_some() && o.solid && !sim.objects[i].colliders.is_empty() { let (x, z) = cell(o.pos); objs[(z * OBJ_N + x) as usize].push(i as u32) } }
        Shared { objs, hidden: vec![], way: WayField::new(), arrivals: Default::default(), brawler: None }
    }
    pub fn objects_near(&self, p: Vec3, r: f32, mut f: impl FnMut(u32)) { let (a, b) = (cell(p - r), cell(p + r)); for z in a.1..=b.1 { for x in a.0..=b.0 { for &o in &self.objs[(z * OBJ_N + x) as usize] { f(o) } } } }
}
fn cell(p: Vec3) -> (i32, i32) { let f = |v: f32| (((v + WORLD_HALF) / OBJ_CELL) as i32).clamp(0, OBJ_N - 1); (f(p.x), f(p.z)) }

#[derive(Clone, Copy, Default)]
struct Seen { shots: u32, seq: u32, step: f32 }

pub struct AiDirector {
    bots: Vec<Option<Bot>>, nav: NavGrid, paths: PathService, shared: Shared, seen: Vec<Seen>, near: Vec<f32>, noises: Vec<Noise>, outside: Vec<Noise>,
    /// known player builds: id -> (mask, bounds)
    pieces: BTreeMap<u32, (u16, Vec3, Vec3)>, scan: usize, gone: Vec<bool>, supplies: usize, planned: usize, claimed: Vec<Vec2>, covers: Vec<Option<Vec3>>, squads: Squads, cfg: AiConfig, seed: u64, crops: Option<CropMap>, /// the walking map has not heard of these crops yet
    replant: bool, /// lockers in a hole or cellar with only one way out
    traps: Vec<bool>, pub tune: Tune, /// usable things bots may plan with; keep only what is available now. Sorted order must not depend on a HashMap
    pub uses: Vec<UseSpot>, pub stats: AiStats,
    /// Optional clock (milliseconds) for profiling; never influences a decision.
    pub clock: Option<fn() -> f64>, /// last tick in ms: world changes, hearing, bots, paths
    pub prof: [f32; 4], /// the costliest bot of the last tick: ms, who, whether he was thinking, rays he cast
    pub heavy: (f32, ActorId, bool, u32), /// bots with a car, once `set_roads` was called
    crew: Option<Box<wheel::Crew>>,
}
impl AiDirector {
    pub fn new(sim: &Sim, cfg: AiConfig, seed: u64) -> Self {
        let bots = sim.actors.iter().map(|a| a.bot.then(|| Bot::new(a, cfg.skill, bot_seed(seed, a.id)))).collect(); let n = sim.actors.len();
        let nav = NavGrid::build(&sim.phys, &sim.world.water); let mut paths = PathService::new();
        // touch the search memory now rather than in the middle of a match
        let q = sim.world.lobby; paths.request(0, q, q + vec3(20.0, 0.0, 9.0)); paths.request(1, q, vec3(-q.x * 0.3 + 200.0, 10.0, -q.z * 0.3 + 200.0)); for _ in 0..40 { paths.run(&nav, &sim.phys, 4000) } paths.cancel(0); paths.cancel(1);
        let mut ai = AiDirector { bots, nav, paths, shared: Shared::new(sim), seen: vec![Seen::default(); n], near: vec![0.0; n], noises: vec![], outside: vec![], pieces: BTreeMap::new(), scan: 0, gone: vec![false; sim.objects.len()],
            supplies: 0, planned: 0, claimed: vec![], covers: vec![None; n], squads: Squads::default(), cfg, seed, crops: None, replant: false, traps: vec![], tune: Tune::default(), uses: vec![], stats: AiStats::default(), clock: None, prof: [0.0; 4], heavy: Default::default(), crew: None };
        ai.find_traps(sim); ai
    }
    /// Let the AI play an actor that is not a bot (`--autoplay`, soak tests), or stop doing so.
    pub fn drive(&mut self, sim: &Sim, id: ActorId, on: bool) { self.drive_skill(sim, id, on, self.cfg.skill) }
    pub fn drive_skill(&mut self, sim: &Sim, id: ActorId, on: bool, skill: f32) {
        let i = id as usize; if i >= self.bots.len() { return }
        if !on { self.bots[i] = None; self.paths.cancel(id) } else if self.bots[i].is_none() { let mut b = Bot::new(&sim.actors[i], skill, bot_seed(self.seed, id)); b.nerve.first = 0.0; /* stands in for a person */ b.senses.friends = self.squads.friends(id); if sim.phase != Phase::Lobby { self.choose_drop(sim, &mut b) } self.bots[i] = Some(b) }
    }
    /// Who plays together. Call right after `new`; without it everybody is alone.
    pub fn set_teams(&mut self, plan: &TeamPlan) {
        self.squads = Squads::new(&plan.team_of);
        for (id, bot) in self.bots.iter_mut().enumerate() {
            if let Some(bot) = bot {
                bot.senses.friends = self.squads.friends(id as ActorId);
            }
        }
    }
    /// The marker of a person: his mates land there and go there.
    pub fn set_wish(&mut self, id: ActorId, wish: Option<Vec2>) {
        self.squads.set_wish(id, wish);
    }
    /// The mates treat this bot like a person: for `--autoplay` and trials.
    pub fn stand_in(&mut self, id: ActorId) {
        self.squads.stand_in(id);
    }
    /// What the teams know and want, for the display and for tests.
    pub fn squads(&self) -> &Squads {
        &self.squads
    }
    pub fn bot(&self, id: ActorId) -> Option<&Bot> { self.bots.get(id as usize)?.as_ref() }
    pub fn nav(&self) -> &NavGrid { &self.nav }
    /// Looting, roaming, waiting: not fighting, fleeing, healing or running from the storm. False for actors the AI does not play.
    pub fn is_calm(&self, id: ActorId) -> bool { !self.has_car(id) && self.bot(id).is_some_and(|b| matches!(b.act, Act::Idle | Act::Loot(_) | Act::Harvest(_) | Act::Hold | Act::Roam)) }
    /// Object ids of door leaves: closed ones count as passable for walking (somebody opens them on the way) but still block sight and shots.
    /// Call once after `new`; takes about as long as building the grid.
    pub fn set_doors(&mut self, sim: &Sim, ids: &[u32]) {
        let mut d = vec![false; sim.objects.len()]; for &i in ids { if let Some(d) = d.get_mut(i as usize) { *d = true } }
        self.nav = NavGrid::build_with_doors(&sim.phys, &sim.world.water, d); self.replant = self.crops.is_some(); self.find_traps(sim);
    }
    /// Standing crops (`CropMap::new(&world, &registry)`): bots lose people in them, search them and hide in them. Without this call they see straight through.
    /// Before or after `set_doors`; the next `think` tells the walking map about those taller than a person.
    pub fn set_crops(&mut self, map: CropMap) { self.crops = Some(map); self.replant = true }
    /// Bots walk around crops taller than this (metres) where a lane leads the same way.
    pub const TALL_CROP: f32 = 1.9;
    fn plant(&mut self, sim: &Sim) {
        if let (true, Some(map)) = (std::mem::take(&mut self.replant), &self.crops) {
            self.nav.set_stalks(&sim.phys, |middle| map.height(middle) > Self::TALL_CROP);
        }
    }
    /// Who crouches deep in leaves or the like, one entry per actor, each tick before `think`; missing entries are visible. Nobody notices
    /// him anew from further away than `sense::RUMMAGE` unless he shoots; whoever has him in sight already keeps him.
    pub fn hide(&mut self, hidden: &[bool]) { self.shared.hidden.clear(); self.shared.hidden.extend_from_slice(hidden) }
    /// A cell of that map was cut down: nobody hides or is lost there any more.
    pub fn mow(&mut self, cell: u32) { if let Some(m) = &mut self.crops { m.mow(cell) } self.nav.fell(cell) }
    /// Below the ground around it and with a single way out: bots stay away from lockers in such places.
    pub fn is_trap(&self, chest: u32) -> bool { self.traps.get(chest as usize).copied().unwrap_or(false) }
    fn find_traps(&mut self, sim: &Sim) { let nav = &self.nav; self.traps = sim.chests.iter().map(|c| nav.sunken(&sim.phys, c.pos) && nav.ways_out(&sim.phys, c.pos) == 1).collect() }
    /// A sound made by something outside the sim (door, splash, explosion). Heard on the next tick by everyone within `radius`.
    pub fn noise(&mut self, who: ActorId, pos: Vec3, radius: f32) { if pos.is_finite() && self.outside.len() < 64 { self.outside.push(Noise { who, pos, kind: NoiseKind::Work, radius }) } }
    /// Somebody attacks from the air along `dir`: everyone in or beside that lane takes cover. Call it every tick while it lasts.
    pub fn raid(&mut self, sim: &Sim, who: ActorId, from: Vec3, dir: Vec3) {
        if !(from.is_finite() && dir.is_normalized()) { return }
        for (b, a) in self.bots.iter_mut().zip(&sim.actors) { if let Some(b) = b { if a.alive && a.id != who && a.mv.mode == MoveMode::Ground { b.warn(from, dir, a, sim.time) } } }
    }
    /// Colliders inside this box changed (destroyed pump, parked vehicle): re-check where one can walk.
    pub fn mark_dirty(&mut self, lo: Vec3, hi: Vec3) { self.nav.mark_dirty(lo, hi) }

    /// Fill inputs for all bots (index = actor id). Budget: < 1.0 ms average for 49 bots on an M4; time-slice heavy thinking.
    pub fn think(&mut self, sim: &Sim, inputs: &mut [InputFrame]) {
        self.plant(sim);
        self.heavy = Default::default(); let ck = self.clock; let t = || ck.map_or(0.0, |c| c()); let t0 = t(); self.watch_world(sim); let t1 = t(); self.listen(sim); let t2 = t();
        self.squads.update(sim, &self.bots); self.shared.arrivals.update(sim); self.spread_landings(sim);
        if matches!(sim.phase, Phase::Transport) { // two flight plans per tick
            for _ in 0..2 { let i = self.planned; if i >= self.bots.len() { break } self.planned += 1; if let Some(mut b) = self.bots[i].take() { self.choose_drop(sim, &mut b); self.bots[i] = Some(b) } } }
        if sim.storm.active { self.shared.way.run(&self.nav, sim.storm.next_center, sim.storm.next_radius, 260) }
        let n = sim.actors.len().min(self.bots.len()); let mut slots = 9; let start = sim.tick as usize;
        for k in 0..n {
            let i = (start + k) % n; let a = &sim.actors[i]; let Some(b) = self.bots[i].as_mut() else { continue };
            if !a.alive { self.covers[i] = None; continue }
            if (sim.tick + i as u64) % 20 == 0 { self.near[i] = sim.actors.iter().filter(|o| o.alive && !self.squads.same(a.id, o.id)).map(|o| o.mv.pos.distance_squared(a.mv.pos)).fold(f32::MAX, f32::min).sqrt() }
            let due = sim.tick >= b.next_think && a.mv.mode == MoveMode::Ground && slots > 0; let mut rays = 0;
            if due { slots -= 1; self.stats.thinks += 1;
                let gap = if matches!(b.act, Act::Fight(_) | Act::Flee(_)) { 4 } else if self.near[i] < 70.0 { 6 } else if self.near[i] < 220.0 { 10 } else { 22 }; b.next_think = sim.tick + gap; }
            let w = World { sim, nav: &self.nav, sh: &self.shared, tune: &self.tune, uses: &self.uses, crops: self.crops.as_ref(), traps: &self.traps, covers: &self.covers, squads: &self.squads };
            let b0 = t(); let f = b.tick(&w, &mut self.paths, due, &mut rays); let took = (t() - b0) as f32; if took > self.heavy.0 { self.heavy = (took, i as u32, due, rays) } self.stats.rays += rays as u64; self.stats.act[b.act.index()] += DT; self.covers[i] = b.cover_spot();
            if let Some(o) = inputs.get_mut(i) { *o = f }
        }
        let t3 = t(); self.paths.run(&self.nav, &sim.phys, 420); let t4 = t(); self.prof = [t1 - t0, t2 - t1, t3 - t2, t4 - t3].map(|v| v as f32);
    }

    /// Keep the walkability grid in step with builds, broken scenery and landed crates.
    fn watch_world(&mut self, sim: &Sim) {
        if sim.phase == Phase::Lobby { return } // what is built and broken now is undone at departure
        if sim.tick % 6 == 0 {
            let now = &sim.build.pieces; let nav = &mut self.nav;
            // in the order of the ids: the order in a HashMap differs from run to run, and squares are measured in the order they were marked
            let mut gone: Vec<u32> = self.pieces.iter().filter(|(id, v)| now.get(id).is_none_or(|p| p.mask != v.0)).map(|(id, _)| *id).collect(); gone.sort_unstable();
            for id in gone { if let Some(v) = self.pieces.remove(&id) { nav.mark_dirty(v.1, v.2) } }
            if self.pieces.len() != now.len() { let mut new: Vec<u32> = now.keys().filter(|k| !self.pieces.contains_key(k)).copied().collect(); new.sort_unstable();
                for id in new { if let (Some(p), Some((c, h))) = (now.get(&id), sim.build.bounds(id)) { self.pieces.insert(id, (p.mask, c - h, c + h)); self.nav.mark_dirty(c - h, c + h) } } }
            while self.supplies < sim.supplies.len() && sim.supplies[self.supplies].landed { let p = sim.supplies[self.supplies].pos; self.nav.mark_dirty(p - 1.0, p + 1.5); self.supplies += 1 }
        }
        let n = sim.objects.len(); if n > 0 { for _ in 0..(n / 40 + 1) { let i = self.scan; self.scan = (self.scan + 1) % n; if !sim.objects[i].alive && !self.gone[i] { self.gone[i] = true; let p = sim.world.objects[i].pos; self.nav.mark_dirty(p - vec3(3.0, 1.0, 3.0), p + vec3(3.0, 5.0, 3.0)) } } }
        self.stats.blocks += self.nav.update(&sim.phys, 6) as u64;
    }
    /// Turn what everybody just did into sounds and deliver them.
    fn listen(&mut self, sim: &Sim) {
        self.noises.clear(); if !matches!(sim.phase, Phase::Transport | Phase::Playing) { for (s, a) in self.seen.iter_mut().zip(&sim.actors) { *s = Seen { shots: a.shots, seq: a.action.seq, step: 0.0 } } return }
        for (s, a) in self.seen.iter_mut().zip(&sim.actors) {
            if !a.alive || a.mv.mode == MoveMode::Transport { continue } let mut put = |kind, radius| self.noises.push(Noise { who: a.id, pos: a.mv.pos, kind, radius });
            if a.shots != s.shots { s.shots = a.shots; use ItemKind::*; put(NoiseKind::Shot, match a.held().map(|k| k.borrows().unwrap_or(k)) { Some(Sniper | HeavySniper) => 260.0, Some(Revolver | BullpupRifle | BurstRifle | Minigun | AssaultRifle | BattleRifle | Launcher) => 180.0, Some(HeavyShotgun | CombatShotgun | PumpShotgun | TacShotgun) => 150.0, _ => 130.0 }) }
            if a.action.seq != s.seq { s.seq = a.action.seq; match a.action.kind { ActionKind::PlacePiece => put(NoiseKind::Build, 45.0), ActionKind::Swing => put(NoiseKind::Work, 38.0), ActionKind::Open => put(NoiseKind::Work, 22.0), ActionKind::Consume | ActionKind::Reload => put(NoiseKind::Work, 13.0), _ => {} } }
            let sp = bot::xz(a.mv.vel).length(); if sp > 0.6 && (!a.mv.grounded || a.mv.crouch || sp <= 2.5) && self.crops.as_ref().is_some_and(|m| m.height(bot::xz(a.mv.pos)) > 0.7) { s.step += sp * DT; if s.step > 3.0 { s.step = 0.0; put(NoiseKind::Step, 9.0) } } // stalks rustle even for somebody sneaking
            if a.mv.grounded && !a.mv.crouch && sp > 2.5 { s.step += sp * DT; if s.step > 5.0 { s.step = 0.0; put(NoiseKind::Step, if a.mv.sprinting { 27.0 } else { 18.0 }) } }
        }
        self.noises.append(&mut self.outside);
        for n in &self.noises { for (b, a) in self.bots.iter_mut().zip(&sim.actors) { if let Some(b) = b { if a.alive && a.id != n.who && a.mv.mode == MoveMode::Ground && a.mv.pos.distance_squared(n.pos) < n.radius * n.radius { b.senses.hear(n, a, sim.time, &mut b.rng) } } } }
    }
    /// Mates of a bot land at another locker close to its own, right after it. False for everybody who chooses alone.
    fn drop_beside(&mut self, sim: &Sim, b: &mut Bot) -> bool {
        let Some(squad) = self.squads.of(b.id).filter(|s| s.lead != b.id) else { return false };
        let rank = squad.members.iter().position(|m| *m == b.id).unwrap_or(1) as f32;
        // no bot in the lead's place: that is a person, and `Bot::drop_with` follows him
        let Some((land, jump_at)) = self.bot(squad.lead).map(|lead| (lead.land, lead.jump_at)) else { return true };
        let free = |p: Vec3| !self.claimed.iter().any(|c| c.distance(bot::xz(p)) < 5.0);
        let lockers = sim.chests.iter().filter(|c| !c.ammo && c.pos.distance(land) < 38.0 && free(c.pos));
        let nearest = lockers.min_by(|x, y| x.pos.distance(land).total_cmp(&y.pos.distance(land))).map(|c| c.pos);
        let spot = nearest.unwrap_or(land + math::yaw_dir(rank * 2.1) * 5.0);
        b.land = self.nav.nearest(&sim.phys, spot, 6.0).unwrap_or(land);
        b.jump_at = jump_at + rank * 0.22;
        self.claimed.push(bot::xz(b.land));
        true
    }
    /// Pick a landing spot by loot, distance from the flight line and how many others already like the place.
    fn choose_drop(&mut self, sim: &Sim, b: &mut Bot) {
        if self.drop_beside(sim, b) { return }
        let t = &sim.transport; let (p0, p1) = (bot::xz(t.from), bot::xz(t.to)); let d = (p1 - p0).normalize_or(Vec2::X); let len = p0.distance(p1); let speed = len / t.dur.max(1.0);
        let mut best = (f32::MIN, Vec3::ZERO, 0.0); let lobby = sim.world.lobby; let bold = b.t.aggro > 0.75;
        for _ in 0..90 {
            let target = if !sim.chests.is_empty() && b.rng.chance(0.93) { sim.chests[b.rng.below(sim.chests.len())].pos } else { let q = b.rng.in_disc() * 700.0; vec3(q.x, sim.phys.ground(q.x, q.y), q.y) };
            let q = bot::xz(target); if sim.phys.ground(q.x, q.y) < 0.8 { continue } let along = (q - p0).dot(d); let off = (q - p0 - d * along).length(); let reach = ((t.from.y - target.y - 70.0) * if pal_move::NEW_AIR { 1.05 } else { 0.46 } + 130.0).max(150.0); // flat out in free fall 1.18 m for each metre of height, then the glide
            if off > reach || along < speed * 3.0 || along > len - speed * 2.0 { continue }
            // how taken the place is: everyone heading within a block or two counts, those next door the most
            let crowd: f32 = self.claimed.iter().map(|c| (-(c.distance(q) / 75.0).powi(2)).exp()).sum();
            let loot = sim.chests.iter().filter(|c| !c.ammo && c.pos.distance_squared(target) < 45.0 * 45.0).count() as f32;
            if !bold && self.claimed.iter().any(|c| c.distance(q) < 26.0) { continue }
            // most keep to themselves; the few bold ones go where the lockers are, company or not
            let s = loot.min(7.0) * if bold { 0.3 } else { 0.1 } - crowd * if bold { 0.12 } else { self.tune.crowd } - off / reach * 0.35 + b.rng.range(0.0, 0.9);
            if s > best.0 { best = (s, target, along) }
        }
        if best.0 == f32::MIN { best = (0.0, lobby, (bot::xz(lobby) - p0).dot(d)) }
        self.claimed.push(bot::xz(best.1));
        // land beside the building rather than on its roof
        let q = best.1; let spin = b.rng.f() * 6.28; let mut land = q;
        for k in 0..18 { let o = Vec2::from_angle(spin + k as f32 * 2.4) * (3.0 + k as f32 * 0.8); let (x, z) = (q.x + o.x, q.z + o.y); let g = sim.phys.ground(x, z); if sim.surface_y(x, z, g + 60.0) < g + 0.8 && self.nav.walkable(&sim.phys, vec3(x, g, z)) { land = vec3(x, g, z); break } }
        b.land = land; b.jump_at = ((best.2 - b.rng.range(-10.0, 130.0)) / speed).clamp(2.1, (t.dur - 2.0).max(2.1));
    }
}
fn bot_seed(seed: u64, id: ActorId) -> u64 { seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (id as u64).wrapping_mul(0xD1B5_4A32_D192_ED03) }
