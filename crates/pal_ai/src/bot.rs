//! One bot: temperament, decisions (utility scores with commitment) and how each activity is carried out.
use crate::{aim::*, build::*, fight::*, loot::*, nav::*, sense::*, travel::*, Shared};
use pal_core::{interact::UseTarget, math::*, phys::Owner, *};
use pal_sim::*;

/// Intent for one tick, still in world terms.
#[derive(Clone, Copy, Debug)]
pub struct Cmd { pub dir: Vec2, pub sprint: bool, pub jump: bool, pub crouch: bool, pub look: Option<(f32, f32)>, pub grip: Grip, pub fire: bool, pub press: bool, pub ads: bool,
    pub use_held: bool, pub use_pressed: bool, pub reload: bool, pub select: Option<u8>, pub build: Option<PieceKind>, pub edit: bool, /// throw what I hold at the feet of somebody
    pub drop: bool }
impl Default for Cmd { fn default() -> Self { Cmd { dir: Vec2::ZERO, sprint: false, jump: false, crouch: false, look: None, grip: Grip { freq: 1.5, damp: 0.9, max: 5.5 }, fire: false, press: false, ads: false, use_held: false, use_pressed: false, reload: false, select: None, build: None, edit: false, drop: false } } }

/// Temperament. Everything 0..1 unless noted.
#[derive(Clone, Copy, Debug)]
pub struct Traits { pub skill: f32, pub aim: f32, pub build: f32, pub aggro: f32, pub greed: f32, pub margin: f32, /// seconds from seeing to acting
    pub react: f32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing { Pickup(u32), Chest(u32), Supply(u32), /// anything a feature crate offers through pal_core::interact
    Use(UseTarget) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act { Idle, Loot(Thing), Harvest(u32), Rotate, Fight(ActorId), Flee(ActorId), Heal, Hunt(ActorId), Hold, Roam }
impl Act { pub const NAMES: [&'static str; 10] = ["idle", "loot", "harvest", "rotate", "fight", "flee", "heal", "hunt", "hold", "roam"];
    pub fn index(&self) -> usize { match self { Act::Idle => 0, Act::Loot(_) => 1, Act::Harvest(_) => 2, Act::Rotate => 3, Act::Fight(_) => 4, Act::Flee(_) => 5, Act::Heal => 6, Act::Hunt(_) => 7, Act::Hold => 8, Act::Roam => 9 } } }
/// Who is not where he was last seen: go closer at this pace (metres per second), and give up after so many seconds.
const CLOSER: f32 = 4.0;
const LOOK_FOR: f32 = 4.0;

pub struct World<'a> { pub sim: &'a Sim, pub nav: &'a NavGrid, pub sh: &'a Shared, pub tune: &'a crate::Tune, pub uses: &'a [crate::UseSpot], pub crops: Option<&'a CropMap>, pub traps: &'a [bool], /// the cover each actor has chosen: one person per wall, the next takes the neighbour
    pub covers: &'a [Option<Vec3>], pub squads: &'a crate::mates::Squads }
impl World<'_> {
    /// Height of the crop standing here.
    pub fn crop(&self, p: Vec3) -> f32 { self.crops.map_or(0.0, |m| m.height(xz(p))) }
    /// Metres of crop on a line.
    pub fn veil(&self, a: Vec3, b: Vec3) -> f32 { self.crops.map_or(0.0, |m| m.depth(a, b, |q| self.sim.phys.ground(q.x, q.y))) }
    fn trap(&self, chest: u32) -> bool { self.traps.get(chest as usize).copied().unwrap_or(false) } }

/// Somebody shoots along a line from above: where from, which way, when the bot has understood, until when it stays away, and where it runs.
#[derive(Clone, Copy, Debug)]
pub struct Raid { pub from: Vec3, pub dir: Vec3, pub since: f32, pub until: f32, pub goal: Option<Vec3> }

pub struct Bot {
    /// the attack run it is getting away from
    pub raid: Option<Raid>,
    /// the level it was made for (`AiConfig::skill`); `t.skill` is what became of it
    pub(crate) level: f32,
    pub id: ActorId, pub t: Traits, pub rng: Rng, pub aim: AimCtl, pub senses: Senses, pub travel: Travel, pub build: Builder, pub fight: Fight,
    pub act: Act, pub(crate) act_t: f32, pub next_think: u64, pub(crate) next_plan: f32,
    // drop
    pub land: Vec3, pub jump_at: f32,
    // memory
    skip: Vec<(Act, f32)>, pub(crate) zone_pt: Option<(u32, Vec3)>, pub(crate) roam_pt: Option<Vec3>, hold_pt: Option<(Vec3, f32)>, stage_t: f32, use_t: f32, glance: f32, glance_t: f32, scan: f32, crouch_t: f32, last_hit: f32, pub hit_at: f32, dealt: f32, heal_from: f32, pub cover: Option<(Vec3, f32)>, /// next place to look at while combing a crop, and until when
    comb: Option<(Vec3, f32)>, /// progress watchdog for calm jobs: place, materials, seconds without any
    dog: (Vec3, u32, f32), /// who is worth a fight, decided once per meeting: id, answer, valid until
    mood: Vec<(ActorId, bool, f32, bool)>, /// leaving a place to somebody else until then
    pub(crate) leave: f32, pub(crate) nerve: crate::nerve::Nerve, /// fights begun, by reason: was hit first, chose to from afar, chose to at close range, fists
    pub starts: [u32; 4], pub(crate) manners: crate::mates::Manners, pub(crate) descent: crate::slope::Descent, pub(crate) shelter: crate::cover::Shelter, pub(crate) rescue: crate::rescue::RescueMemory, pub(crate) errand: Option<crate::wheel::Errand>, pub(crate) aboard: bool,
}
pub fn xz(v: Vec3) -> Vec2 { vec2(v.x, v.z) }

impl Bot {
    pub fn new(a: &Actor, base: f32, seed: u64) -> Bot {
        let mut rng = Rng::new(seed); let n = gauss2(&mut rng); let skill = saturate(base + n.x * 0.17).max(0.04); let mut r = |k: f32| saturate(skill + gauss2(&mut rng).x * k);
        let (aim, build) = (r(0.1), r(0.18)); let aggro = saturate(0.5 + n.y * 0.2 + (skill - 0.5) * 0.3); let (greed, margin) = (rng.f(), rng.f());
        let t = Traits { skill, aim, build, aggro, greed, margin, react: lerp(0.42, 0.17, skill) * rng.range(0.85, 1.2) };
        Bot { raid: None, level: base, id: a.id, t, aim: AimCtl::new(a.mv.yaw, a.mv.pitch), senses: Senses::new(), travel: Travel::new(a.id), build: Builder::new(), fight: Fight::new(), act: Act::Idle, act_t: 0.0, next_think: rng.below(12) as u64, next_plan: 0.0,
            land: a.mv.pos, errand: None, aboard: false, descent: Default::default(), jump_at: 5.0, skip: vec![], zone_pt: None, roam_pt: None, hold_pt: None, stage_t: 0.0, use_t: 0.0, glance: 0.0, glance_t: 0.0, scan: rng.range(-3.0, 3.0), crouch_t: 0.0, last_hit: -99.0, hit_at: -99.0, dealt: 0.0, heal_from: 0.0, cover: None, comb: None, dog: (Vec3::ZERO, 0, 0.0), mood: vec![], leave: 0.0, nerve: crate::nerve::Nerve::new(base), starts: [0; 4], manners: Default::default(), shelter: Default::default(), rescue: Default::default(), rng }
    }
    /// Hand error (radians, one sigma) once settled on a target.
    pub fn steady(&self) -> f32 { lerp(0.027, 0.0075, self.t.aim) }

    pub fn tick(&mut self, w: &World, paths: &mut PathService, think: bool, rays: &mut u32) -> InputFrame {
        let a = &w.sim.actors[self.id as usize];
        // another system may have steered for a moment: carry on from where the view really is instead of snapping back
        if wrap_angle(self.aim.yaw - a.mv.yaw).abs() > 0.03 || (self.aim.pitch - a.mv.pitch).abs() > 0.03 { self.aim.yaw = a.mv.yaw; self.aim.pitch = a.mv.pitch }
        match a.mv.mode {
            MoveMode::Dead => InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() },
            MoveMode::Transport => { let s = w.sim; let look = s.transport.yaw() + (s.time * 0.35 + self.scan).sin() * 0.9; self.aim.track(look, -0.45, Grip { freq: 0.7, damp: 1.0, max: 2.5 }, DT); let jump = s.transport.can_jump() && self.drop_with(w).map_or(s.transport.t >= self.jump_at, |d| d.0); self.next_plan = s.time + 0.3;
                // A few passengers thank the pilot over the course of the flight.
                let when = 0.6 + 60.0 * pal_core::math::hash2(self.id as i32, self.scan.to_bits() as i32, 71);
                let thanks = s.transport.t >= when && s.transport.t < when+DT;
                InputFrame { yaw: self.aim.yaw, pitch: self.aim.pitch, use_pressed: thanks, jump, jump_pressed: jump, ..Default::default() } }
            MoveMode::Skydive | MoveMode::Glide => self.fly(w, a),
            // on the ground, or with a mate who is: to stay on the spot is right, so nothing that gets bots moving applies
            MoveMode::Ground if a.down.is_some() || self.rescue.mate.is_some() => { let mut c = self.ground(w, paths, a, think, rays); self.emit(a, &mut c) }
            MoveMode::Ground => { let mut c = match self.breaking_out(w, a) { Some(c) => c, None => { let mut c = self.ground(w, paths, a, think, rays); self.restless(w, paths, a, &c); self.count_still(w, a); self.keep_moving(w, a, &mut c); c } }; self.elbow_room(w, a, &mut c); self.emit(a, &mut c) }
            MoveMode::Vehicle => self.ride(w, a, think, rays),
            // modes that somebody else drives (vehicles): look where we look and leave the controls alone
            #[allow(unreachable_patterns)] _ => InputFrame { yaw: self.aim.yaw, pitch: self.aim.pitch, ..Default::default() },
        }
    }
    fn fly(&mut self, w: &World, a: &Actor) -> InputFrame {
        if let Some((_, land)) = self.drop_with(w) { self.land = land }
        let to = xz(self.land - a.mv.pos); let d = to.length(); let yaw = dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)).0; let up = a.mv.pos.y - w.sim.phys.ground(a.mv.pos.x, a.mv.pos.z).max(0.0);
        let mut mv = vec2(0.0, 1.0); let pitch;
        if a.mv.mode == MoveMode::Skydive {
            // metres to cover for each metre of fall if the glide brings its share: flat out flies 1.2, the dive 0.3
            let need = (d - 110.0).max(0.0) / (up - 70.0).max(1.0);
            pitch = if need < 0.35 { -1.25 } else if need < 0.75 { -0.9 } else { -0.2 }; if d < 25.0 { mv = Vec2::ZERO }
        } else {
            // the speed that brings him there just as the height runs out: 16 m/s at full forward, 8 hands off, 2 on the brake
            let v = d / (up / 6.5).max(0.6); mv.y = if d < 4.0 { -1.0 } else if v > 8.0 { saturate((v - 8.0) / 8.0) } else { -saturate((8.0 - v) / 6.0) }; pitch = -0.3
        }
        if d > 2.5 { self.aim.track(yaw, pitch, Grip { freq: 0.9, damp: 0.95, max: 3.0 }, DT) } else { self.aim.track(self.aim.yaw, pitch, Grip { freq: 0.9, damp: 0.95, max: 3.0 }, DT) }
        self.next_plan = 0.0; InputFrame { yaw: self.aim.yaw, pitch: self.aim.pitch, mv, ..Default::default() }
    }
    /// Turn intent into buttons and view-relative movement; the view only ever moves through `AimCtl`.
    fn emit(&mut self, a: &Actor, c: &mut Cmd) -> InputFrame {
        let (y, p) = c.look.unwrap_or((self.aim.yaw, self.aim.pitch)); self.aim.track(y, p, c.grip, DT);
        let (f, r) = (yaw_dir(self.aim.yaw), yaw_right(self.aim.yaw)); let d = c.dir.clamp_length_max(1.0); let mv = vec2(d.x * r.x + d.y * r.z, d.x * f.x + d.y * f.z);
        self.crouch_t -= DT; let crouch_pressed = c.crouch != a.mv.crouch && self.crouch_t <= 0.0 && !a.mv.auto_crouch && a.mv.grounded && !(c.crouch && c.sprint); if crouch_pressed { self.crouch_t = 0.35 }
        InputFrame { mv, yaw: self.aim.yaw, pitch: self.aim.pitch, jump: c.jump, jump_pressed: c.jump, sprint: c.sprint, crouch_pressed, fire: c.fire, fire_pressed: c.press, ads: c.ads, reload_pressed: c.reload, use_held: c.use_held, use_pressed: c.use_pressed, select_slot: c.select, drop_pressed: c.drop, build_piece: c.build, edit_pressed: c.edit, ..Default::default() }
    }

    // ------------------------------------------------------------------------------------------------ decisions
    fn ground(&mut self, w: &World, paths: &mut PathService, a: &Actor, think: bool, rays: &mut u32) -> Cmd {
        let now = w.sim.time; let mut c = Cmd::default();
        if w.sim.phase == Phase::Lobby || w.sim.phase == Phase::Over { return self.idle(w, a, c) }
        if a.last_hit_time > self.last_hit { self.last_hit = a.last_hit_time; if let Some(b) = a.last_hit_by.and_then(|b| w.sim.actors.get(b as usize)) { self.senses.felt(b, a, now, &mut self.rng); self.hit_at = now; self.next_think = 0; self.fight.stung(now, self.t.react, &mut self.rng); } }
        if a.damage_dealt > self.dealt { let x = a.damage_dealt - self.dealt; self.dealt = a.damage_dealt; if let Some(t) = self.fight.target { if let Some(k) = self.senses.contacts.iter_mut().find(|k| k.id == t) { k.dealt += x } self.has_hit(w, a, t) } }
        if think {
            self.senses.look_past(w.sim, a, &w.sh.hidden, &Eyes { range: lerp(120.0, 210.0, self.t.skill), notice: lerp(0.7, 1.5, self.t.skill) }, w.crops, &mut self.rng, rays);
            self.hear_mates(w);
            if a.down.is_none() && !self.on_rescue(w, paths, a) { self.decide(w, paths, a, rays) }
        }
        self.act_t += DT;
        if a.down.is_some() { self.build.cancel(); self.rescue.mate = None; self.act = Act::Hold; self.crawl(w, a, &mut c); return c }
        // nothing but swimming works in deep water: get out first, whatever is going on
        if a.mv.swimming { self.build.cancel(); let p = self.zone_point(w); self.walk(w, paths, a, p, 1.0, &mut c); return Cmd { dir: c.dir, sprint: c.sprint, jump: c.jump, look: c.look, grip: c.grip, ..Cmd::default() } }
        if let Some(r) = self.raid { if now >= r.until { self.raid = None; self.next_plan = 0.0 } else if now >= r.since { self.duck(w, paths, a, r, &mut c); return c } }
        // no job may hold a bot in place for long without visible progress
        let m = mats(a) as u32; if a.mv.pos.distance(self.dog.0) > 1.6 || m != self.dog.1 || a.action.kind == ActionKind::Consume { self.dog = (a.mv.pos, m, 0.0) }
        else if matches!(self.act, Act::Loot(_) | Act::Harvest(_) | Act::Hunt(_) | Act::Roam) { self.dog.2 += DT; if self.dog.2 > if matches!(self.act, Act::Hunt(_)) { 7.0 } else { 4.5 } { self.dog.2 = 0.0; let act = self.act; self.travel.stop(self.id, paths); self.out_of_reach(act, now) } }
        if self.rescue.mate.is_some() { self.help_up(w, paths, a, &mut c); return c }
        if self.to_the_car(w, paths, a, &mut c) { return c }
        if self.walk_off(w, paths, a, &mut c) || self.serve(w, paths, a, &mut c) { return c }
        match self.act {
            Act::Fight(id) => if !self.take_cover(w, paths, a, id, &mut c) { self.fight_tick(w, paths, a, id, &mut c) },
            Act::Flee(id) => if !self.lie_low(w, paths, a, id, &mut c) { self.flee(w, paths, a, id, &mut c) },
            Act::Heal => self.heal(w, paths, a, &mut c),
            _ => {
                if self.build.tick(w.sim, a, &self.aim, self.t.build, &mut c) { return c }
                match self.act {
                    Act::Loot(t) => self.loot(w, paths, a, t, &mut c),
                    Act::Harvest(o) => self.harvest(w, paths, a, o, &mut c),
                    Act::Rotate => { let p = self.zone_point(w); let near = self.zone_near(w, p); if self.walk(w, paths, a, p, near, &mut c) { self.next_plan = 0.0 } }
                    Act::Hunt(id) if self.senses.get(id).is_some_and(|k| w.crop(k.pos) > 0.8 && k.pos.distance(a.mv.pos) < 11.0) => self.comb(w, paths, a, id, &mut c),
                    Act::Hunt(id) => if let Some(k) = self.senses.get(id).copied() { let near = if k.err > 8.0 { 9.0 } else if k.dealt > lerp(70.0, 150.0, self.t.skill) || k.known - k.seen > 6.0 { 4.0 } else { (reach(a) * 0.85).max(4.0) }; let near = (near - self.use_t * CLOSER).max(4.0); if self.walk(w, paths, a, k.at(now), near, &mut c) { self.look_around(a, now, &mut c, 1.6); self.use_t += DT; if self.use_t > LOOK_FOR { self.ban(Act::Hunt(id), now + 25.0); } } else { c.sprint = k.pos.distance(a.mv.pos) > 22.0 } }
                    Act::Roam => { let p = self.roam_pt.unwrap_or(a.mv.pos); let mate = w.squads.of(self.id).is_some_and(|s| s.lead != self.id); if mate && self.slide_down(w, a, p, &mut c) {} else if self.walk(w, paths, a, p, 4.0, &mut c) { self.roam_pt = None; self.next_plan = 0.0 } }
                    _ => self.hold(w, paths, a, &mut c),
                }
                self.tidy(a, &mut c);
            }
        }
        c
    }
    fn idle(&mut self, w: &World, a: &Actor, mut c: Cmd) -> Cmd {
        let now = w.sim.time; if now > self.stage_t { self.stage_t = now + self.rng.range(0.8, 2.6); self.scan = self.rng.range(-3.1, 3.1); self.glance = if self.rng.chance(0.55) { 1.0 } else { 0.0 }; if self.rng.chance(0.18) { c.jump = true } }
        c.look = Some((self.scan, -0.05)); let d = yaw_dir(self.aim.yaw); if self.glance > 0.5 && w.sim.phase == Phase::Lobby { let q = a.mv.pos + d * 2.0; if w.nav.line_walk(&w.sim.phys, a.mv.pos, vec3(q.x, a.mv.pos.y, q.z)) { c.dir = xz(d) } } c
    }
    pub(crate) fn ban(&mut self, a: Act, until: f32) { self.skip.push((a, until)); self.next_plan = 0.0; self.act = Act::Hold; self.act_t = 0.0 }
    pub(crate) fn plan_again(&mut self) { self.next_plan = 0.0; self.next_think = 0 }
    pub(crate) fn banned(&self, a: Act) -> bool { self.skip.iter().any(|s| s.0 == a) }
    pub(crate) fn become_(&mut self, a: Act, paths: &mut PathService) { if self.act != a { if std::mem::discriminant(&self.act) != std::mem::discriminant(&a) { self.travel.stop(self.id, paths); self.build.cancel(); self.cover = None; } self.act = a; self.act_t = 0.0; self.stage_t = 0.0; self.use_t = 0.0 } }

    /// 0 = no hurry, 1 = leave now, 2 = already in trouble.
    pub fn urgency(&self, w: &World, p: Vec3) -> f32 {
        let s = &w.sim.storm; if !s.active { return 0.0 } let q = xz(p); if q.distance(s.center) > s.radius - 4.0 { return 2.0 }
        let out = q.distance(s.next_center) - s.next_radius * 0.92; if out <= 0.0 { return 0.0 }
        // when will the wall be here? It moves evenly from the current to the next circle.
        let shrink = STORM_PHASES.get(s.phase as usize).map_or(30.0, |p| p.shrink); let slack = (s.radius - q.distance(s.center)).max(0.0); let speed = ((s.radius - s.next_radius) / shrink + s.center.distance(s.next_center) / shrink).max(0.1);
        let wall = slack / speed + if s.shrinking { 0.0 } else { s.timer }; let way = w.sh.way.at(w.nav, p).map_or(out, |l| l.clamp(out, out * 5.0 + 120.0)); let travel = way / 4.7 + 9.0 + self.t.margin * 22.0;
        (travel / wall.max(1.0)).min(1.8)
    }
    /// Where I want to be inside the next circle, once I have chosen.
    pub(crate) fn zone_goal(&self) -> Option<Vec3> { self.zone_pt.map(|z| z.1) }
    /// Arrival radius for `zone_point`: roughly there will do, but only if roughly there is inside the circle.
    fn zone_near(&self, w: &World, p: Vec3) -> f32 { let s = &w.sim.storm; (s.next_radius - 2.0 - xz(p).distance(s.next_center)).clamp(0.8, 6.0) }
    fn zone_point(&mut self, w: &World) -> Vec3 {
        if let Some(p) = self.team_zone(w).filter(|_| w.sim.time >= self.shelter.own_way) { return p }
        let s = &w.sim.storm; let key = s.phase * 2 + 1; if let Some((k, p)) = self.zone_pt { if k == key { return p } }
        let a = &w.sim.actors[self.id as usize]; let from = xz(a.mv.pos); let mut best = (f32::MAX, vec3(s.next_center.x, w.sim.phys.ground(s.next_center.x, s.next_center.y), s.next_center.y));
        for _ in 0..8 { let dir = (from - s.next_center).normalize_or(Vec2::X); let r = s.next_radius * self.rng.range(0.15, 0.8); let q = s.next_center + Vec2::from_angle(self.rng.range(-0.9, 0.9)).rotate(dir) * r; let p = vec3(q.x, w.sim.phys.ground(q.x, q.y), q.y);
            if let Some(p) = w.nav.nearest(&w.sim.phys, p, 10.0) { if (p.y - w.sim.phys.ground(p.x, p.z)).abs() < 1.5 { let v = from.distance(xz(p)) + self.rng.range(0.0, 60.0); if v < best.0 { best = (v, p) } } } }
        self.zone_pt = Some((key, best.1)); best.1
    }

    /// Pick this fight? Early on most would rather loot and keep their distance; appetite grows as the circle shrinks. Being shot at settles it.
    fn wants(&mut self, w: &World, k: &Contact, d: f32, phase: u32, now: f32) -> bool {
        self.mood.retain(|m| m.2 > now); let near = d < 7.0; if phase >= 7 { return true } if self.recovering(w) { return false } // the last circle closes completely: settle it
        if let Some(m) = self.mood.iter_mut().find(|m| m.0 == k.id) { if m.1 || m.3 || !near { m.2 = m.2.max(now + 6.0); return m.1 } } // asked again only once, when they come face to face
        let stage = w.tune.appetite[(phase as usize).min(7)]; let busy = now - k.shot < 5.0 && now - k.hurt_me > 8.0; let a = &w.sim.actors[self.id as usize]; let fit = saturate((a.health + a.shield - 70.0) / 100.0) * saturate(readiness(a) * 1.6); let p = if near { 1.0 } else { fit } * if busy { w.tune.third } else { 1.0 } * if near { w.tune.close + (1.0 - w.tune.close) * stage } else { stage * lerp(0.3, 1.7, self.t.aggro) * suits(a, d) };
        let p = if self.takes_on_everybody(w, a, k, d) { 1.0 } else { p };
        let yes = self.rng.chance(p); self.mood.retain(|m| m.0 != k.id); self.mood.push((k.id, yes, now + self.rng.range(14.0, 28.0), near)); yes
    }

    fn decide(&mut self, w: &World, paths: &mut PathService, a: &Actor, rays: &mut u32) {
        if self.committed(w, a) { return }
        if w.sim.time < self.nerve.out && self.act == Act::Roam && self.roam_pt.is_some() { return } // out of the box first
        let now = w.sim.time; let p = a.mv.pos; let phase = w.sim.storm.phase; self.skip.retain(|s| s.1 > now);
        let armed = armed(a); let ehp = a.health + a.shield + a.buffer; let hurry = self.urgency(w, p);
        // ---- threats
        let err = self.steady(); let mut top: Option<(f32, Contact)> = None; let mut seen = 0;
        self.leave_him(w); let finish = self.to_finish(w, a);
        for k in self.senses.contacts.iter().filter(|k| !k.down) {
            if w.sh.arrivals.in_peace(k.id) && now - k.hurt_me > 6.0 { continue } // he has just landed: go on with the day
            if k.aware < 1.0 && now - k.hurt_me > 6.0 { continue } let d = k.pos.distance(p); let age = now - k.known; if k.visible { seen += 1 }
            let hot = now - k.hurt_me < 4.0; let s = if k.visible { 1.0 } else { 0.55 - age * 0.06 - k.err * 0.02 } + 25.0 / (d + 25.0) + if hot { 0.7 } else { 0.0 } + (k.dealt / 200.0).min(0.4) + if self.fight.target == Some(k.id) { 0.3 } else { 0.0 } + self.focus_bonus(w, k.id);
            if top.as_ref().map_or(true, |t| s > t.0) { top = Some((s, *k)) }
        }
        if let Some((_, k)) = top {
            let d = k.pos.distance(p); let hot = now - k.hurt_me < 4.0; let gun = best_gun(a, d, err, 0); let power = gun.map_or(0.0, |g| g.1);
            let reach = lerp(46.0, 108.0, self.t.aggro).max(if phase >= 6 { 70.0 } else { 0.0 }) * if gun.is_some_and(|g| a.slots[g.0 as usize - 1].is_some_and(|s| crate::heavy::scoped(s.item))) { 1.6 } else { 1.0 };
            let conf = ehp / 130.0 + (k.dealt / 120.0).min(0.6) + (self.t.aggro - 0.5) * 0.7 - (seen as f32 - 1.0).max(0.0) * 0.22 + if power > 25.0 { 0.1 } else { -0.2 } + (readiness(a) - 0.55) * 0.5 + self.backing(w, a);
            let fresh = k.visible || (now - k.seen < 5.0 && k.err < 9.0) || hot;
            let already = matches!(self.act, Act::Fight(i) if i == k.id);
            let initiate = k.visible && !k.down && d < reach.min(78.0) && gun.is_some()
                && now - k.since >= self.t.react && ehp > 32.0 && seen <= 3;
            if armed && hurry < 1.3 && (initiate || self.owes(w, a, &k)) { if self.fight.target != Some(k.id) { self.starts[if hot { 0 } else if d >= 20.0 { 1 } else { 2 }] += 1 } self.take_on(w, k.id); self.become_(Act::Fight(k.id), paths); return }
            if !armed && d < 28.0 && fresh { // fists only when it is that or being shot
                let brawl = k.visible && w.sim.actors[k.id as usize].gun().is_none() && d < 7.0 && self.t.aggro > 0.62 && ehp > 60.0; if (hot && d < 4.5) || brawl { self.become_(Act::Fight(k.id), paths); self.fight.target = Some(k.id); return }
                if k.visible && !matches!(self.act, Act::Loot(_)) || hot { self.become_(Act::Flee(k.id), paths); return }
            }
            // on the way out of a box: do not turn back for somebody out of sight
            let leaving = now < self.leave && self.act == Act::Roam && !k.visible && !hot;
            if armed && fresh && !leaving && !(hurry >= 2.0 && !k.visible) {
                // hit from afar: one answer for some seconds
                if self.act == Act::Heal && !k.visible && d > 20.0 && now - self.hit_at > 0.6 { return } // out of his sight: finish it
                if hurry < 1.3 { match self.answer(w, a, &k, d) {
                    Some(crate::nerve::Reply::Run) => { self.become_(Act::Flee(k.id), paths); return }
                    Some(_) => { if self.fight.target != Some(k.id) { self.starts[if hot { 0 } else if d >= 20.0 { 1 } else { 2 }] += 1 } self.take_on(w, k.id); self.become_(Act::Fight(k.id), paths); return }
                    None => {} } }
                let fleeing = matches!(self.act, Act::Flee(_)) && self.act_t < 5.0;
                let shy = w.tune.caution[(phase as usize).min(7)] - (self.t.aggro - 0.5) * 0.3; let give_up = d > if k.visible && k.since < now - 0.1 { w.tune.stand } else { 5.0 } && (conf < shy || fleeing && conf < 0.6) && (hot || k.visible) && !(hurry >= 2.0);
                if give_up { self.become_(Act::Flee(k.id), paths); return }
                let loyal = self.loyal(w, k.id); let want = (hot || already || loyal || self.wants(w, &k, d, phase as u32, now)) && (hot || self.on_leash(w, a));
                if !want && k.visible && d < 24.0 && hurry < 1.0 { if now > self.leave { let home = self.refuge(w); self.leave = now + if home.is_some() { 2.5 } else { 14.0 }; self.roam_pt = home.or_else(|| self.pick_away(w, p, k.pos)) } if self.roam_pt.is_some() { self.become_(Act::Roam, paths); return } self.become_(Act::Flee(k.id), paths); return }
                let healing = self.act == Act::Heal && !k.visible && !hot;
                if want && !healing && (hot || already || (k.visible && d < reach && (power > 7.0 || d < 40.0) && (conf > 0.72 || d < 16.0 || loyal)) || (!k.visible && d < 35.0)) && (hurry < 1.3 || k.visible && d < 60.0) {
                    if self.fight.target != Some(k.id) { self.starts[if hot { 0 } else if d >= 20.0 { 1 } else { 2 }] += 1; self.fight.engage(k.id, now, self.t.react, &mut self.rng); self.aim.acquire(&mut self.rng); }
                    self.become_(Act::Fight(k.id), paths); return
                }
            }
        }
        if let Some(id) = finish.filter(|_| armed && hurry < 1.0) { if self.fight.target != Some(id) { self.fight.engage(id, now, self.t.react, &mut self.rng); self.aim.acquire(&mut self.rng) } self.become_(Act::Fight(id), paths); return }
        if matches!(self.act, Act::Fight(_) | Act::Flee(_)) { self.act = Act::Hold; self.act_t = 0.0; self.next_plan = 0.0; self.fight.target = None; self.travel.stop(self.id, paths); self.build.cancel(); }
        if self.build.busy() && self.act == Act::Heal { return }
        if now < self.leave && hurry < 1.5 && self.act == Act::Roam && self.roam_pt.is_some() { return }
        // ---- calm: a full look at the options a few times a second at most
        if now < self.next_plan && !(hurry >= 1.0 && !matches!(self.act, Act::Rotate)) { return }
        self.next_plan = now + self.rng.range(0.5, 0.9);
        let danger = self.senses.contacts.iter().filter(|k| !k.down && now - k.known < 8.0 && k.pos.distance(p) < 70.0).count() as f32;
        let ready = readiness(a); let mut best = (0.12, Act::Hold); let mut put = |s: f32, x: Act, cur: Act| { let s = s + if x == cur { 0.12 } else { 0.0 }; if s > best.0 { best = (s, x) } };
        let cur = self.act;
        if hurry > 0.55 + self.patience(w) { put(if hurry >= 2.0 { 3.0 } else { 0.35 + hurry * 0.75 }, Act::Rotate, cur) }
        if let Some((_, secs)) = best_heal(a, danger > 0.0) { let miss = (100.0 - a.health) / 100.0 * 1.3 + (100.0 - a.shield) / 100.0 * 0.55; if hurry < 2.0 || (a.health < 30.0 && secs < 4.0) { put((0.25 + miss).min(1.15) - if hurry > 1.0 { 0.3 } else { 0.0 }, Act::Heal, cur) } }
        if hurry < 1.6 { if let Some((s, t)) = self.pick_loot(w, a, ready, hurry, rays) { put(s, Act::Loot(t), cur) } }
        if self.recovering(w) && danger > 0.0 && hurry < 0.9 { put(crate::cover::WAIT_WORTH, Act::Hold, cur) }
        if hurry < 1.0 && danger < 1.0 && ready > 0.25 && w.sim.mode().build {
            let m = mats(a) as f32; let need = saturate(1.0 - m / lerp(9.0, 30.0, self.t.build)); if need > 0.12 { let o = if let Act::Harvest(o) = cur { Some(o).filter(|o| w.sim.objects[*o as usize].alive && !self.banned(cur) && self.may_take(w, w.sim.world.objects[*o as usize].pos)) } else { None }.or_else(|| self.pick_object(w, p)); if let Some(o) = o { put(0.2 + 0.42 * need, Act::Harvest(o), cur) } }
        }
        let keen: Vec<ActorId> = if armed && ready > 0.45 && self.t.aggro >= 0.35 { let list: Vec<Contact> = self.senses.contacts.iter().filter(|k| !k.down && now - k.known < 12.0).copied().collect(); list.iter().filter(|k| self.wants(w, k, k.pos.distance(p).max(8.0), phase as u32, now)).map(|k| k.id).collect() } else { vec![] };
        if armed && ready > 0.3 { for k in self.senses.contacts.iter().filter(|k| keen.contains(&k.id)) { let age = now - k.known; let d = k.pos.distance(p); if age > 12.0 || d > lerp(25.0, 130.0, self.t.aggro) || self.t.aggro < 0.35 || ready < 0.45 || self.banned(Act::Hunt(k.id)) || hurry > 0.9 || !self.on_leash(w, a) { continue }
            // two people busy with each other: tempting for the bold, a reason to stay away for the careful
            let s = (self.t.aggro * 0.62 + (ready - 0.5) * 0.35 + (ehp - 110.0) / 400.0) * (1.0 - age / 16.0) - d / 600.0 + if w.crop(k.pos) > 0.8 { 0.3 } else { 0.0 }; put(s, Act::Hunt(k.id), cur) } }
        if let Some((s, p)) = self.follow(w, a) { self.roam_pt = Some(p); put(s, Act::Roam, cur) } else if self.refuge(w).is_none() && (self.roam_pt.is_some() || self.rng.chance(if phase < 4 { 0.35 } else { 0.08 })) { if self.roam_pt.is_none() { self.roam_pt = self.pick_roam(w, p) } if self.roam_pt.is_some() { put(if ready < 0.55 { 0.34 } else { 0.22 }, Act::Roam, cur) } }
        let act = best.1; self.become_(act, paths); if act != Act::Roam { self.roam_pt = None }
    }

    fn pick_loot(&mut self, w: &World, a: &Actor, ready: f32, hurry: f32, rays: &mut u32) -> Option<(f32, Thing)> {
        let p = a.mv.pos; let s = w.sim; let barren = self.shelter.barren.filter(|b| s.time < b.1); let ours = |q: Vec3| self.may_take(w, q) && barren.is_none_or(|b| b.0.distance(q) > crate::cover::BARREN); let zone = |q: Vec3| ours(q) && { let o = xz(q).distance(s.storm.next_center) - s.storm.next_radius; !s.storm.active || (xz(q).distance(s.storm.center) < s.storm.radius - 8.0 && (o < 0.0 || hurry < 0.5)) };
        let mut c: [(f32, Option<(Thing, Vec3)>); 3] = [(0.0, None); 3];
        let (con, now) = (&self.senses.contacts, w.sim.time); let company = |q: Vec3| if con.iter().any(|k| k.aware >= 1.0 && now - k.known < 6.0 && k.pos.distance(q) < 11.0) { 0.35 } else { 1.0 }; // somebody is already there
        let far = if ready < 0.3 { 90.0 } else { lerp(22.0, 55.0, self.t.greed) };
        let mut put = |v: f32, t: Thing, q: Vec3| { if v > c[2].0 { c[2] = (v, Some((t, q))); c.sort_by(|a, b| b.0.total_cmp(&a.0)) } };
        for q in &s.pickups {
            let v = q.pos - p; let d = v.x.abs() + v.z.abs(); if d > 60.0 || v.y.abs() > 12.0 { continue }
            let g = if let Some((ammo, k)) = bulk_index(q.stack.item) { if ammo { let uses = a.slots.iter().flatten().any(|s| gun(s.item, s.rarity).is_some_and(|g| g.ammo == k)); if uses && a.ammo[k] < [120, 120, 20, 30, 6][k] { 26.0 } else { 0.0 } } else if a.res[k] < 300 { 5.0 + q.stack.count as f32 * 0.15 } else { 0.0 } } else if self.may_use(q.stack.item) { gain(a, &q.stack).0 } else { 0.0 };
            if g < 3.0 || self.banned(Act::Loot(Thing::Pickup(q.id))) || !zone(q.pos) { continue }
            put(g / (9.0 + v.length() + v.y.abs() * 2.5) * company(q.pos), Thing::Pickup(q.id), q.pos)
        }
        for q in s.chests.iter().filter(|q| !q.opened) { let v = q.pos - p; let d = v.length(); if d > far || w.trap(q.id) || self.banned(Act::Loot(Thing::Chest(q.id))) || !zone(q.pos) { continue } let g = if q.ammo { 14.0 } else { (if q.bonded { 105.0 } else { 62.0 }) * (1.25 - ready) + 12.0 }; put(g / (9.0 + d + v.y.abs() * 2.5) * company(q.pos), Thing::Chest(q.id), q.pos) }
        for q in s.supplies.iter().filter(|q| !q.opened && (q.landed || q.pos.y - q.ground_y < 40.0)) { let d = q.pos.distance(p); if d > lerp(60.0, 230.0, self.t.aggro) || self.banned(Act::Loot(Thing::Supply(q.id))) || !zone(q.pos) { continue } put(110.0 * (1.3 - ready * 0.6) / (25.0 + d), Thing::Supply(q.id), q.pos) }
        for q in w.uses { let v = q.pos - p; let d = v.length(); if d > 45.0 || v.y.abs() > 12.0 || self.banned(Act::Loot(Thing::Use(q.target))) || !zone(q.pos) { continue }
            let g = q.loot * (1.3 - ready) + q.health.min(100.0 - a.health).max(0.0) * 0.9 + q.shield.min(100.0 - a.shield).max(0.0) * 0.6; if g < 3.0 { continue } put(g / (9.0 + d + v.y.abs() * 2.5) * company(q.pos), Thing::Use(q.target), q.pos) }
        let eye = a.mv.eye();
        for (v, t) in c { let Some((t, q)) = t else { continue };
            // loose items farther than a few steps must actually be in view
            if let Thing::Pickup(_) = t { let d = q.distance(eye); if d > 13.0 && self.act != Act::Loot(t) { *rays += 1; if !s.phys.line_clear(eye, q + Vec3::Y * 0.35, |o| matches!(o, Owner::Prop(_))) { continue } } }
            return Some(((v * 0.42).min(1.0) + if ready < 0.3 { 0.45 } else { 0.0 }, t)) }
        None
    }
    fn pick_object(&mut self, w: &World, p: Vec3) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        w.sh.objects_near(p, 34.0, |o| { let q = &w.sim.world.objects[o as usize]; if !w.sim.objects[o as usize].alive || self.skip.iter().any(|s| s.0 == Act::Harvest(o)) { return } let Some(h) = q.harvest else { return }; let v = q.pos - p; if v.y.abs() > 3.5 || !self.may_take(w, q.pos) || self.taken(w, q.pos) { return }
            let s = (h.yield_ as f32).min(70.0) / (h.hp / if self.t.skill > 0.2 { 90.0 } else { 50.0 } + 1.0 + v.length() / 4.0); if best.map_or(true, |b| s > b.0) { best = Some((s, o)) } });
        best.map(|b| b.1)
    }
    /// Another place to loot, on the far side from `them`.
    pub(crate) fn pick_away(&mut self, w: &World, p: Vec3, them: Vec3) -> Option<Vec3> {
        let s = w.sim; let mut best: Option<(f32, Vec3)> = None; let away = xz(p - them).normalize_or(Vec2::X); if s.chests.is_empty() { return None }
        for _ in 0..24 { let q = &s.chests[self.rng.below(s.chests.len())]; let v = xz(q.pos - p); let l = v.length(); if q.opened || l < 28.0 || l > 330.0 || v.dot(away) < l * -0.15 || (s.storm.active && xz(q.pos).distance(s.storm.next_center) > s.storm.next_radius) { continue }
            let c = l + self.rng.range(0.0, 60.0) + if self.senses.contacts.iter().any(|k| k.pos.distance(q.pos) < 30.0) { 120.0 } else { 0.0 }; if best.map_or(true, |b| c < b.0) { best = Some((c, q.pos)) } }
        best.map(|b| b.1)
    }
    pub(crate) fn pick_roam(&mut self, w: &World, p: Vec3) -> Option<Vec3> {
        let s = w.sim; let (c, r) = if s.storm.phase > 0 || s.storm.timer < 40.0 { (s.storm.next_center, s.storm.next_radius * 0.9) } else { (s.storm.center, s.storm.radius) };
        // somewhere with unopened lockers, else anywhere pleasant in the circle
        let mut best: Option<(f32, Vec3)> = None; if !s.chests.is_empty() { for _ in 0..14 { let q = &s.chests[self.rng.below(s.chests.len())]; if q.opened || w.trap(q.id) || xz(q.pos).distance(c) > r || self.banned(Act::Loot(Thing::Chest(q.id))) { continue } let d = q.pos.distance(p) + self.rng.range(0.0, 80.0); if d < 420.0 && best.map_or(true, |b| d < b.0) { best = Some((d, q.pos)) } } }
        best.map(|b| b.1).or_else(|| { let a = self.rng.f() * 6.28; let q = xz(p) + Vec2::from_angle(a) * self.rng.range(25.0, 70.0); let q = if q.distance(c) > r { c + (q - c).normalize_or_zero() * r * 0.8 } else { q }; w.nav.nearest(&s.phys, vec3(q.x, s.phys.ground(q.x, q.y), q.y), 8.0) })
    }

    // ------------------------------------------------------------------------------------------------ calm activities
    /// Walk there, watching the way with glances to the side. True on arrival.
    pub fn walk(&mut self, w: &World, paths: &mut PathService, a: &Actor, goal: Vec3, near: f32, c: &mut Cmd) -> bool {
        let k = self.travel.go(w.sim, w.nav, paths, &mut self.rng, a, goal, near); if k.arrived { return true }
        c.dir = k.dir; c.jump |= k.jump; c.sprint = true;
        // a stroll is not worth breaking a wall for, unless he is shut in
        if k.dig.is_some() && self.act == Act::Roam && !self.travel.shut_in() && !boxed(w.sim, a) { self.give_up(w, paths); return false }
        if let Some(d) = k.dig { self.dig(w, a, d, c); return false }
        if k.ramp { self.another_way(w, paths) } if k.lost { self.give_up(w, paths) }
        if k.ramp && !self.build.busy() { if mats(a) > 0 { let v = xz(goal - a.mv.pos); let y = dir_to_yaw_pitch(vec3(v.x, 0.0, v.y)).0; self.build.ramp(y) } }
        if k.failed && !matches!(self.act, Act::Rotate | Act::Fight(_) | Act::Flee(_)) { let act = self.act; self.travel.stop(self.id, paths); self.out_of_reach(act, w.sim.time); return false }
        self.look_along(w, a, k.dir, c); false
    }
    pub(crate) fn look_along(&mut self, w: &World, a: &Actor, dir: Vec2, c: &mut Cmd) {
        if dir.length() < 0.1 { return } let now = w.sim.time; let yaw = dir_to_yaw_pitch(vec3(dir.x, 0.0, dir.y)).0;
        if now > self.glance_t { self.glance_t = now + self.rng.range(0.7, 2.4); self.glance = if self.rng.chance(0.45) { self.rng.range(-0.75, 0.75) } else { self.rng.range(-0.12, 0.12) } }
        // someone was heard nearby: glance there while running if it is not behind
        let mut off = self.glance; if let Some(k) = self.senses.contacts.iter().filter(|k| now - k.known < 4.0).min_by(|x, y| x.pos.distance(a.mv.pos).total_cmp(&y.pos.distance(a.mv.pos))) { let e = wrap_angle(dir_to_yaw_pitch(k.pos - a.mv.pos).0 - yaw); if (now * 0.8 + self.id as f32).fract() < 0.5 { off = e.clamp(-0.85, 0.85) } }
        let slope = if a.mv.grounded { a.mv.vel.y.atan2(xz(a.mv.vel).length().max(2.0)) * 0.6 } else { 0.0 }; c.look = Some((yaw + off, slope - 0.07));
    }
    pub(crate) fn look_around(&mut self, a: &Actor, now: f32, c: &mut Cmd, every: f32) { if now > self.glance_t { self.glance_t = now + every * self.rng.range(0.6, 1.5); self.scan = a.mv.yaw + self.rng.range(-1.7, 1.7) } c.look = Some((self.scan, -0.04)); c.grip = Grip { freq: 0.9, damp: 0.95, max: 3.5 } }
    /// Between jobs: right item in hand, magazines full.
    pub(crate) fn tidy(&mut self, a: &Actor, c: &mut Cmd) {
        if c.select.is_some() || c.fire || c.use_held || matches!(self.act, Act::Loot(_)) && self.use_t > 0.0 || self.build.busy() || matches!(self.act, Act::Harvest(_)) || !matches!(a.action.kind, ActionKind::None) { return }
        for (i, s) in a.slots.iter().enumerate() { if let Some(s) = s { if let Some(g) = gun(s.item, s.rarity) { if s.mag < g.mag && s.mag * 10 < g.mag * 7 && a.ammo[g.ammo] > 0 { let k = i as u8 + 1; if a.selected != k || a.build_piece.is_some() { c.select = Some(k) } else { c.reload = true; } return } } } }
        if let Some((k, _)) = best_gun(a, 18.0, 0.01, 0) { if a.selected != k || a.build_piece.is_some() { c.select = Some(k) } }
    }
    pub fn dig(&mut self, w: &World, a: &Actor, d: Dig, c: &mut Cmd) {
        // own wall and nimble fingers: open a door instead of chopping
        if let Owner::Piece(id) = d.owner { if let Some(p) = w.sim.build.pieces.get(&id) { if (p.owner == a.id && self.t.build > 0.3 || p.owner != a.id && w.squads.same(a.id, p.owner)) && p.key.kind == PieceKind::Wall && p.mask == 0 && self.build.edit_fails == 0 { if !self.build.busy() { self.build.open(id, true) } return } } }
        let mut at = d.at; if let Some((o, p)) = a.weak_point { if d.owner == Owner::Object(o) && self.t.skill > 0.25 { at = p } }
        let (y, p) = aim_angles_in(&a.mv, a.ads, at, &w.sim.phys); c.look = Some((y, p)); c.grip = Grip { freq: 2.4, damp: 0.85, max: 8.0 }; c.sprint = false; if a.selected != 0 || a.build_piece.is_some() || a.edit.is_some() { c.select = Some(0) } else if self.aim.off(y, p) < 0.4 && !w.squads.in_line(w.sim, self.id, a.mv.eye(), look_dir(self.aim.yaw, self.aim.pitch), 2.6) { c.fire = true }
    }
    fn loot(&mut self, w: &World, paths: &mut PathService, a: &Actor, t: Thing, c: &mut Cmd) {
        let s = w.sim; let now = s.time; let done = |b: &mut Bot| { b.next_plan = 0.0; b.act = Act::Hold; b.act_t = 0.0; };
        // one skill for everything usable: walk within reach, look, press or hold until the sim reports it done, give up after a while
        if let Thing::Use(u) = t { if s.used.iter().any(|d| d.actor == self.id && d.target == u) { self.ban(self.act, now + 30.0); return } if a.interact == Some(Interact::Other(u)) && a.offer.is_some_and(|o| !o.enabled) { self.ban(self.act, now + 20.0); return } }
        let (pos, near, look, hold) = match t {
            Thing::Use(u) => { let Some(q) = w.uses.iter().find(|q| q.target == u) else { return done(self) }; (q.pos, (q.reach - 1.0).clamp(0.8, 4.0), q.pos, a.offer.map_or(q.hold, |o| if o.target == u { o.hold } else { q.hold }) > 0.0) }
            Thing::Pickup(id) => { let Some(q) = s.pickups.iter().find(|q| q.id == id) else { return done(self) }; if q.stack.item.is_ammo_or_res() { if self.walk(w, paths, a, q.pos, 0.6, c) { self.stage_t += DT; if self.stage_t > 1.0 { self.ban(self.act, now + 60.0) } } return } (q.pos, 1.3, q.pos + Vec3::Y * 0.1, false) }
            Thing::Chest(id) => { let Some(q) = s.chests.get(id as usize).filter(|q| !q.opened) else { self.next_plan = now + 0.55; return done(self) }; (q.pos, 1.75, q.pos + Vec3::Y * 0.35, true) }
            Thing::Supply(id) => { let Some(q) = s.supplies.get(id as usize).filter(|q| !q.opened) else { return done(self) }; let g = vec3(q.pos.x, q.ground_y, q.pos.z); if !q.landed { if self.walk(w, paths, a, g, 9.0, c) { self.look_around(a, now, c, 1.0); c.crouch = true } return } (g, 2.2, q.pos + Vec3::Y * 0.7, true) }
        };
        let mine = match (a.interact, t) { (Some(Interact::Pickup(x)), Thing::Pickup(y)) | (Some(Interact::Chest(x)), Thing::Chest(y)) | (Some(Interact::Supply(x)), Thing::Supply(y)) => x == y, (Some(Interact::Other(x)), Thing::Use(y)) => x == y, _ => false };
        let close = xz(pos - a.mv.pos).length() < near + 0.9 && (pos.y - a.mv.pos.y).abs() < 1.9;
        if !close || (!mine && self.use_t < 0.5 && xz(pos - a.mv.pos).length() > near) { if !self.walk(w, paths, a, pos, near, c) { self.use_t = if close { self.use_t + DT } else { 0.0 }; if self.act_t > 40.0 { self.out_of_reach(self.act, now) } if !close { return } } }
        c.sprint = false; self.use_t += DT; if self.use_t > 0.2 { let (y, p) = dir_to_yaw_pitch(look - a.mv.eye()); c.look = Some((y, p)); c.grip = Grip { freq: 2.0, damp: 0.9, max: 7.0 } }
        if mine { c.dir = Vec2::ZERO }
        if hold { c.use_held = mine; }
        else if mine && matches!(t, Thing::Use(_)) { if now > self.stage_t { c.use_pressed = true; self.stage_t = now + 0.35 } }
        else if mine {
            let Some(q) = s.pickups.iter().find(|q| Thing::Pickup(q.id) == t) else { return }; let (g, slot) = gain(a, &q.stack); if g < 2.0 || !self.may_use(q.stack.item) { self.ban(self.act, now + 60.0); return }
            let swapping = a.action.kind == ActionKind::Swap && a.action.t < 0.25; if slot > 0 && a.selected != slot { c.select = Some(slot) } else if now > self.stage_t && !swapping { c.use_pressed = true; self.stage_t = now + 0.3 }
        } else if a.interact.is_none() || self.use_t > 0.7 { if now > self.stage_t { self.stage_t = now + 0.25; if hold { c.use_held = false } } let v = xz(pos - a.mv.pos); if v.length() > 0.5 { c.dir = v.normalize_or_zero() * 0.6 } }
        if self.use_t > 4.5 { self.ban(self.act, now + 60.0) }
    }
    fn harvest(&mut self, w: &World, paths: &mut PathService, a: &Actor, o: u32, c: &mut Cmd) {
        let s = w.sim; let obj = &s.world.objects[o as usize]; let now = s.time; if !s.objects[o as usize].alive || mats(a) as f32 > lerp(14.0, 45.0, self.t.build) { self.next_plan = 0.0; self.act = Act::Hold; return }
        let e = a.mv.pos + Vec3::Y * 1.15; let to = vec3(obj.pos.x - e.x, 0.0, obj.pos.z - e.z); let d = to.length(); let dir = to / d.max(1e-3);
        let hit = if d < 9.0 { s.phys.raycast(e, dir, d + 1.0, |q| q != Owner::Object(o)) } else { None };
        match hit { Some(h) if h.t < (pal_sim::PICK_REACH - 0.5).min(1.5) => {
                let at = a.weak_point.filter(|p| p.0 == o && self.t.skill > 0.2).map_or(h.pos, |p| p.1);
                self.dig(w, a, Dig { at, owner: Owner::Object(o), mask: 0 }, c); c.dir = if h.t > 1.2 { vec2(dir.x, dir.z) * 0.7 } else { Vec2::ZERO }; self.stage_t = now; }
            Some(h) if h.t < 3.0 && s.phys.line_clear(e, h.pos - dir * 0.05, |_| false) => { c.dir = vec2(dir.x, dir.z); self.look_along(w, a, c.dir, c); self.use_t += DT; if self.use_t > 3.0 { self.ban(self.act, now + 90.0) } }
            _ => { if self.walk(w, paths, a, obj.pos, 0.5, c) || self.act_t > 25.0 && now - self.stage_t > 6.0 { self.ban(Act::Harvest(o), now + 90.0) } } }
    }
    /// Somebody vanished into a crop: walk through it around the place, a little wider each time, instead of staring at it.
    fn comb(&mut self, w: &World, paths: &mut PathService, a: &Actor, id: ActorId, c: &mut Cmd) {
        let now = w.sim.time; let Some(k) = self.senses.get(id).copied() else { return }; if self.act_t > 14.0 { self.ban(Act::Hunt(id), now + 25.0); return }
        if self.comb.is_none_or(|q| now > q.1 || q.0.distance(k.pos) > 12.0) { let o = self.rng.in_disc() * (2.0 + self.act_t * 0.7).min(9.0); self.comb = w.nav.nearest(&w.sim.phys, k.pos + vec3(o.x, 0.0, o.y), 3.0).map(|q| (q, now + 6.0)) }
        let q = self.comb.map_or(k.pos, |q| q.0); if self.walk(w, paths, a, q, 1.2, c) { self.comb = None } c.sprint = false; c.dir *= 0.5 // slowly, looking
    }
    fn hold(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &mut Cmd) {
        let now = w.sim.time; if self.hold_pt.is_none_or(|h| now > h.1) { self.hold_pt = Some(self.place_to_wait(w, a)) }
        let p = self.hold_pt.map_or(a.mv.pos, |h| h.0); if p.distance(a.mv.pos) < 25.0 && !self.walk(w, paths, a, p, 1.2, c) { return }
        c.dir = Vec2::ZERO; c.sprint = false; c.crouch = self.act_t > 2.0 && self.t.margin > 0.35;
        // face the most recent noise, otherwise scan
        if let Some(k) = self.senses.contacts.iter().filter(|k| now - k.known < 7.0).max_by(|x, y| x.known.total_cmp(&y.known)) { let v = k.at(now) + Vec3::Y * 1.3 - a.mv.eye(); let (y, q) = dir_to_yaw_pitch(v); c.look = Some((y, q)); } else { self.look_around(a, now, c, 1.8) }
    }
    /// A plane comes at this bot, or at somebody beside it..
    pub fn warn(&mut self, from: Vec3, dir: Vec3, a: &Actor, now: f32) {
        let q = a.mv.pos - from; let along = q.dot(dir); if !(0.0..320.0).contains(&along) || (q - dir * along).length() > 9.0 + along * 0.05 { return }
        match &mut self.raid { Some(r) => { r.from = from; r.dir = dir; r.until = now + 1.6 } None => self.raid = Some(Raid { from, dir, since: now + self.t.react, until: now + 1.6 + self.t.react, goal: None }) }
    }
    /// Away from an attack run: behind something solid if there is anything near, otherwise sideways out of the lane.
    fn duck(&mut self, w: &World, paths: &mut PathService, a: &Actor, r: Raid, c: &mut Cmd) {
        let p = a.mv.pos;
        let fits = |g: &Vec3| crate::lane::safe(&w.sim.phys, &r, *g);
        let goal = match r.goal.filter(|g| fits(g) && !(g.distance(p) < 1.2 && !fits(&p))) {
            Some(goal) => goal,
            None => {
                self.build.cancel();
                let cover = self.find_cover(w, a, Some(r.from), 8.0).filter(|g| fits(g) && g.distance(p) < crate::lane::NEAR);
                cover.or_else(|| crate::lane::way_out(w, &r, p)).unwrap_or(p)
            }
        };
        if let Some(r) = &mut self.raid { r.goal = Some(goal) }
        if self.walk(w, paths, a, goal, 0.9, c) { c.dir = Vec2::ZERO; c.sprint = false; c.crouch = true } else { c.sprint = true; c.crouch = false }
    }
    /// A nearby spot hidden from `threat` (or simply next to something solid).
    pub fn cover_spot(&self) -> Option<Vec3> { self.cover.map(|c| c.0) }
    pub fn find_cover(&mut self, w: &World, a: &Actor, threat: Option<Vec3>, r: f32) -> Option<Vec3> {
        if let Some(p) = threat.and_then(|t| self.find_shelter(w, a, t, r.max(crate::cover::REACH), 0.0)) { return Some(p) }
        let s = w.sim; let p = a.mv.pos; let mut best: Option<(f32, Vec3)> = None; let st = &s.storm; let spin = self.rng.f() * 6.28;
        // what stands around me, seen from the side away from the threat (single walls in open country are too thin to be found by chance), then any place
        let mut spots: Vec<Vec2> = vec![]; if let Some(t) = threat { for k in 0..12 { if let Some(h) = s.phys.raycast(p + Vec3::Y * 1.1, yaw_dir(spin + k as f32 * 0.5236), r, |o| o == Owner::Terrain) { let away = (xz(h.pos) - xz(t)).normalize_or_zero(); spots.push(xz(h.pos) + away * 1.1); spots.push(xz(h.pos) + away * 2.2) } } }
        for k in 0..12 { spots.push(xz(p) + Vec2::from_angle(spin + k as f32 * 0.5236) * (r * (0.3 + 0.7 * ((k * 7 % 12) as f32 / 11.0)))) }
        for q in spots { let Some(g) = w.nav.nearest(&s.phys, vec3(q.x, p.y, q.y), 1.5) else { continue };
            if st.active && q.distance(st.center) > st.radius - 5.0 { continue }
            if self.in_the_way(w, g) || w.covers.iter().enumerate().any(|(i, c)| i != self.id as usize && c.is_some_and(|c| c.distance_squared(g) < 6.0)) { continue }
            let score = match threat {
                Some(t) => { if s.phys.line_clear(t, g + Vec3::Y * 1.2, |_| false) && w.veil(t, g + Vec3::Y * 1.2) < VEIL + 0.5 { continue } // crouched deep in a crop is as good as behind a wall
                    20.0 - g.distance(p) + (g.distance(t) - p.distance(t)).clamp(-8.0, 4.0) }
                None => { let mut n = 0.0; for i in 0..4 { if s.phys.raycast(g + Vec3::Y * 1.1, yaw_dir(i as f32 * 1.571), 2.6, |_| false).is_some() { n += 1.0 } } n * 5.0 - g.distance(p) * 0.4 } };
            if best.map_or(true, |b| score > b.0) { best = Some((score, g)) } }
        best.map(|b| b.1)
    }
    pub fn threat(&self, a: &Actor, now: f32, within: f32) -> Option<Contact> { self.senses.contacts.iter().filter(|k| !k.down && now - k.known < 10.0 && (k.aware >= 1.0 || now - k.shot < 6.0) && k.pos.distance(a.mv.pos) < within).min_by(|x, y| x.pos.distance(a.mv.pos).total_cmp(&y.pos.distance(a.mv.pos))).copied() }

    fn heal(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &mut Cmd) {
        let now = w.sim.time; let threat = self.threat(a, now, 80.0);
        if self.build.tick(w.sim, a, &self.aim, self.t.build, c) { return }
        // once: get safe first
        if self.stage_t == 0.0 {
            self.stage_t = now; self.heal_from = a.health + a.shield; self.cover = None;
            if let Some(k) = threat { let (y, _) = dir_to_yaw_pitch(k.pos - a.mv.pos);
                if (k.visible || now - self.hit_at < 3.0) && self.may_box(w, a, 5) { self.build.box_up(w.sim, a, y, self.t.build > 0.55 && mats(a) >= 7); return }
                if let Some(p) = self.find_cover(w, a, Some(k.pos + Vec3::Y * 1.5), 11.0) { self.cover = Some((p, now + 5.0)) } else if mats(a) > 0 { self.build.wall(y); return } }
            else if a.health + a.shield < 120.0 && self.urgency(w, a.mv.pos) < 1.0 { if let Some(p) = self.find_cover(w, a, None, 8.0) { self.cover = Some((p, now + 3.0)) } }
        }
        if let Some((p, until)) = self.cover { if now < until && !self.walk(w, paths, a, p, 0.8, c) { return } self.cover = None }
        let Some((slot, _)) = best_heal(a, threat.is_some()) else { self.next_plan = 0.0; self.act = Act::Hold; return };
        c.dir = Vec2::ZERO; c.sprint = false; c.crouch = threat.is_some() && self.t.skill > 0.3 && !boxed(w.sim, a); if self.urgency(w, a.mv.pos) >= 1.2 { let z = self.zone_point(w); let near = self.zone_near(w, z); self.walk(w, paths, a, z, near, c); c.sprint = false; c.crouch = false; }
        if a.action.kind != ActionKind::Consume { if a.selected != slot || a.build_piece.is_some() || a.edit.is_some() { c.select = Some(slot) } else if a.action.kind != ActionKind::Swap { c.fire = true; c.press = true } }
        if let Some(k) = threat { let (y, _) = dir_to_yaw_pitch(k.pos - a.mv.pos); if c.look.is_none() { c.look = Some((y, 0.0)) } } else if c.look.is_none() { self.look_around(a, now, c, 1.5) }
    }
    /// Break contact: wall behind, run for cover away from the threat, then heal.
    fn flee(&mut self, w: &World, paths: &mut PathService, a: &Actor, id: ActorId, c: &mut Cmd) {
        let now = w.sim.time; let Some(k) = self.senses.get(id).copied() else { self.act = Act::Hold; self.next_plan = 0.0; return };
        let from = k.at(now); let away = xz(a.mv.pos - from).normalize_or(Vec2::X);
        if self.build.tick(w.sim, a, &self.aim, self.t.build, c) { if self.build.stand.is_none() && c.dir == Vec2::ZERO { c.dir = away } return } let (y, _) = dir_to_yaw_pitch(from - a.mv.pos); let hidden = !k.visible && now - self.hit_at > 1.0;
        if hidden || boxed(w.sim, a) { if best_heal(a, true).is_some() { self.become_(Act::Heal, paths); return } }
        if k.visible && self.act_t < 0.2 && best_heal(a, true).is_some() && self.may_box(w, a, 5) { self.build.box_up(w.sim, a, y, self.t.build > 0.55); return }
        if k.visible && self.act_t < 0.03 && mats(a) >= 2 && a.mv.grounded && self.rng.chance(self.t.build) { self.build.wall(y); return }
        if self.cover.map_or(true, |p| now > p.1) {
            let p = self.find_cover(w, a, Some(from + Vec3::Y * 1.5), 16.0).unwrap_or_else(|| { let q = xz(a.mv.pos) + Vec2::from_angle(self.rng.range(-0.5, 0.5)).rotate(away) * 22.0; let st = &w.sim.storm; let q = if st.active && q.distance(st.center) > st.radius * 0.95 { st.center } else { q }; w.nav.nearest(&w.sim.phys, vec3(q.x, a.mv.pos.y, q.y), 8.0).unwrap_or(a.mv.pos) }); self.cover = Some((p, now + 3.5)) }
        let p = self.cover.map_or(a.mv.pos, |p| p.0); if self.walk(w, paths, a, p, 0.9, c) { c.look = Some((y, 0.0)); c.crouch = true; if self.act_t > 1.5 && hidden { self.go_away(w, paths, a, Some(from)) } else if self.act_t > 2.5 { self.act = Act::Hold; self.next_plan = 0.0 } } else if a.mv.grounded && k.visible && self.rng.chance(0.012) { c.jump = true }
        if self.act_t > 8.0 { self.act = Act::Hold; self.next_plan = 0.0 }
    }
}
