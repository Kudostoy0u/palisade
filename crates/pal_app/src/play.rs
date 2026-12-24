//! One match: fixed 60 Hz simulation, tick inputs, interpolation between ticks, local view angles, camera and spectating.
use pal_input::{Context, Gate, Input, LookCx};
use crate::{assets::Assets, cli::Start};
use pal_ai::{AiConfig, AiDirector};
use pal_core::{phys::*, scene::Camera, *};
use pal_move::{CamInput, CameraRig, MoveMods, MoveState};
use pal_sim::{Phase, Sim, SimConfig, DT};
use std::time::Instant;

/// Visual state of an actor at a tick boundary.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pose { /// raw feet position (cameras do their own step smoothing)
    pub pos: Vec3, /// where to draw the body
    pub vis: Vec3, pub yaw: f32, pub pitch: f32, pub recoil: Vec2, pub ads: f32 }
impl Pose {
    fn of(a: &pal_sim::Actor) -> Pose { Pose { pos: a.mv.pos, vis: a.mv.visual_pos(), yaw: a.mv.yaw, pitch: a.mv.pitch, recoil: a.recoil, ads: a.ads } }
    pub fn mix(a: &Pose, b: &Pose, t: f32) -> Pose {
        if a.pos.distance_squared(b.pos) > 36.0 { return *b } // teleport, not motion
        Pose { pos: a.pos.lerp(b.pos, t), vis: a.vis.lerp(b.vis, t), yaw: a.yaw + math::wrap_angle(b.yaw - a.yaw) * t, pitch: math::lerp(a.pitch, b.pitch, t), recoil: a.recoil.lerp(b.recoil, t), ads: math::lerp(a.ads, b.ads, t) }
    }
}
#[derive(Clone, Debug)]
pub struct MatchCfg { pub seed: u64, /// who comes along, and in which teams
    pub lineup: crate::connect::teams::Lineup, pub mode: MatchMode, pub skill: f32, pub start: Start, pub autoplay: bool, pub outfit: u8, pub time_scale: f32, /// drop simulation time rather than freeze when the machine cannot keep up
    pub realtime: bool }
#[derive(Clone, Copy, Default, Debug)]
pub struct TickCost { pub ai_ms: f32, pub sim_ms: f32, pub ticks: u32 }

pub const ME: ActorId = 0;
/// A tick stage longer than this is logged with enough context to find out why.
const SLOW_MS: f32 = 3.0;
/// Runs AI code; a panic is logged and answered with None.
fn guarded<T>(what: &str, f: impl FnOnce() -> T) -> Option<T> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| crate::error!("ai", "{what} failed, bots will stand idle: {}", crate::crash::payload(&*e))).ok() }
/// Event names with counts, for the slow-tick log.
fn tally(ev: &[GameEvent]) -> Vec<(String, u32)> { let mut v: Vec<(String, u32)> = vec![]; for e in ev { let n: String = format!("{e:?}").chars().take_while(|c| c.is_alphanumeric()).collect(); match v.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 += 1, None => v.push((n, 1)) } } v }
pub struct Match {
    pub sim: Sim, pub cfg: MatchCfg, /// None after an AI failure: bots stand idle instead of taking the match down
    ai: Option<AiDirector>, inputs: Vec<InputFrame>, prev: Vec<Pose>, prev_supply: Vec<(u32, Vec3)>, prev_transport: f32,
    acc: f32, pub alpha: f32, pub yaw: f32, pub pitch: f32, pub rig: CameraRig, pub watch: pal_move::Watch, /// whose eyes we look through
    pub view_of: ActorId, spec_yaw: f32, spec_pitch: f32, pub dead_for: Option<f32>, pub won_for: Option<f32>, /// seconds since anyone won
    pub decided_for: Option<f32>, pub dropped_ticks: u32, pub cost: TickCost, pub god: bool, /// 3C's newer camera rules, off until they are approved: ceilings indoors, the view through the player's own wall behind him
    pub cam_indoor: bool, pub cam_walls: bool, pub cut: bool, /// the elimination view wants to follow this actor; the host decides how to get there
    pub want_view: Option<ActorId>, /// the picture is taken from `rig`, not from a debug camera
    pub rig_view: bool, /// `view_of` has won and stands for the picture: `yaw` comes from the ending, the player's keys do nothing
    pub staged: bool, pub frozen_ai: bool, /// feature crates (food, fuel, doors ...)
    pub extra: crate::connect::Extra,
}
impl Match {
    pub fn new(a: &Assets2, cfg: MatchCfg) -> Match {
        let t = Instant::now();
        let plan = &cfg.lineup.plan; let mut sim = Sim::with_mode(a.world.clone(), &a.reg, &SimConfig { seed: cfg.seed, bots: cfg.lineup.bots(), ground_start: cfg.start != Start::Transport }, plan, cfg.mode); sim.blow_steps = true;      // step, drawing, hit shapes and reach of the new pickaxe blow, all or nothing
        let extra = crate::connect::Extra::new(&mut sim, &a.reg, cfg.seed);
        cfg.lineup.dress(&mut sim.actors); sim.actors[0].outfit = cfg.outfit; sim.actors[0].name = "You".into();
        if cfg.autoplay { sim.actors[0].bot = true }
        match &cfg.start {
            Start::Air => { let me = &mut sim.actors[0].mv; let mut p = me.pos; p.y = sim.phys.ground(p.x, p.z) + 320.0; *me = MoveState::spawn(p, me.yaw, MoveMode::Skydive) }
            Start::Poi(name) => match find_poi(&sim.world, name) { Some(p) => place_actor(&mut sim, 0, p), None => crate::warn!("match", "no place called '{name}'; have: {}", sim.world.pois.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ")) },
            _ => {}
        }
        let mut ai = guarded("start", || AiDirector::new(&sim, AiConfig { skill: cfg.skill }, cfg.seed ^ 0xA1)); extra.attach(&sim, ai.as_mut()); if let Some(ai) = &mut ai { ai.set_teams(plan); if cfg.autoplay { ai.stand_in(ME) } ai.set_crops(pal_core::crops::CropMap::new(&sim.world, &a.reg)) } let n = sim.actors.len(); let (yaw, pitch) = (sim.actors[0].mv.yaw, sim.actors[0].mv.pitch);
        let mut m = Match { ai, inputs: vec![InputFrame::default(); n], prev: vec![], prev_supply: vec![], prev_transport: 0.0, acc: 0.0, alpha: 1.0, yaw, pitch, rig: CameraRig::default(), watch: Default::default(), view_of: ME, spec_yaw: yaw, spec_pitch: 0.0,
            dead_for: None, won_for: None, decided_for: None, dropped_ticks: 0, cost: TickCost::default(), god: false, cut: true, want_view: None, rig_view: true, cam_indoor: false, cam_walls: false, staged: false, frozen_ai: false, extra, cfg, sim };
        if m.sim.phase == Phase::Transport { let t = &m.sim.transport; m.yaw = math::dir_to_yaw_pitch(t.to - t.from).0; m.pitch = -0.35 }
        m.remember(); crate::info!("match", "created in {:.2}s: seed {} actors {} start {:?} autoplay {}", t.elapsed().as_secs_f32(), m.cfg.seed, n, m.cfg.start, m.cfg.autoplay); m
    }
    pub fn me(&self) -> &pal_sim::Actor { &self.sim.actors[ME as usize] }
    pub fn viewed(&self) -> &pal_sim::Actor { &self.sim.actors[self.view_of as usize] }
    /// True when the human steers the camera directly.
    pub fn live_view(&self) -> bool { !self.cfg.autoplay && self.view_of == ME }
    fn remember(&mut self) {
        self.prev.clear(); self.prev.extend(self.sim.actors.iter().map(Pose::of));
        self.prev_supply.clear(); self.prev_supply.extend(self.sim.supplies.iter().map(|s| (s.id, s.pos))); self.prev_transport = self.sim.transport.t;
    }
    /// What the look speed depends on right now. `slow` comes from the controller's aim help.
    pub fn look_cx(&self, slow: f32) -> LookCx { let a = self.me(); let g = current_gun(a); LookCx { ads: a.ads, zoom: g.map_or(0.78, |g| if g.scoped { 0.28 } else { g.ads_fov_mul }), scoped: g.is_some_and(|g| g.scoped), building: a.build_piece.is_some() || a.edit.is_some(), slow } }
    /// Same-frame, unsmoothed look: radians to add to (yaw, pitch).
    pub fn look(&mut self, d: Vec2) { if self.live_view() && !self.staged { self.yaw = math::wrap_angle(self.yaw + d.x); self.pitch = (self.pitch + d.y).clamp(-1.5, 1.5) } }
    /// Advance simulation by `dt` real seconds. Events of every tick are appended in order.
    pub fn advance(&mut self, dt: f32, input: &mut Input, gate: Gate, s: &Settings, events: &mut Vec<GameEvent>) {
        // A display refresh within a hair of the tick length counts as exactly one tick; this removes beat stutter on 60 Hz panels.
        let dt = if self.cfg.realtime && (dt - DT).abs() < 0.0012 { DT } else { dt };
        self.acc += (dt.min(0.25) * self.cfg.time_scale).max(0.0); self.cost = TickCost::default(); let t0 = Instant::now();
        let max = if self.cfg.realtime { (4.0 * self.cfg.time_scale.max(1.0)) as u32 } else { u32::MAX };
        while self.acc >= DT - 1e-5 && self.cost.ticks < max { if self.cfg.realtime && self.cost.ticks > 0 && t0.elapsed().as_secs_f32() > 0.030 { break } self.tick(input, gate, s, events); self.acc = (self.acc - DT).max(0.0) }
        if self.acc >= DT { self.dropped_ticks += (self.acc / DT) as u32; self.acc = 0.0 }
        self.alpha = (self.acc / DT).clamp(0.0, 1.0);
        // Exactly on a tick: show that tick, not the previous one.
        if self.acc < 1e-4 { self.alpha = 1.0 }
    }
    fn tick(&mut self, input: &mut Input, gate: Gate, s: &Settings, events: &mut Vec<GameEvent>) {
        self.remember(); let t = Instant::now();
        let thought = match &mut self.ai { Some(ai) if !self.frozen_ai => { let (sim, inputs) = (&self.sim, &mut self.inputs); let ok = guarded("think", || ai.think(sim, inputs)).is_some(); if !ok { self.ai = None } ok } _ => false };
        if !thought { for (i, a) in self.inputs.iter_mut().zip(&self.sim.actors) { *i = InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() } } }
        else { self.extra.think(&self.sim, &mut self.inputs, self.ai.as_ref()) }
        let t1 = Instant::now();
        if !self.cfg.autoplay {
            let me = self.me(); let cx = Context { building: me.build_piece.is_some(), editing: me.edit.is_some(), turbo: s.turbo_build, near: me.interact.is_some(), driving: self.extra.vehicle.as_ref().is_some_and(|v| v.driving(ME)), crouched: me.mv.crouch, auto_crouch: me.mv.auto_crouch, ..Default::default() }; let alive = me.alive;
            let f = input.tick(self.yaw, self.pitch, if alive { gate } else { Gate::None }, cx);
            self.inputs[ME as usize] = f;
        }
        if self.staged { self.inputs[self.view_of as usize] = InputFrame { yaw: self.yaw, pitch: self.pitch, ..Default::default() } }
        let c0 = crate::threads::cpu_ms(); self.extra.before(&mut self.sim, &mut self.inputs); self.sim.step(&self.inputs); self.extra.after(&mut self.sim, self.ai.as_mut());
        let (ai, step) = ((t1 - t).as_secs_f32() * 1e3, t1.elapsed().as_secs_f32() * 1e3); self.cost.ai_ms += ai; self.cost.sim_ms += step; self.cost.ticks += 1;
        // Low cpu against high wall time means the thread was descheduled, not that the simulation was slow.
        if step > SLOW_MS || ai > SLOW_MS { let s = &self.sim; crate::warn!("slow", "tick {} phase {:?} t {:.2}: sim {step:.2} ms (cpu {:.2}) ai {ai:.2} ms; alive {} pieces {} pickups {} projectiles {} events {:?}", s.tick, s.phase, s.time, crate::threads::cpu_ms() - c0, s.alive(), s.build.pieces.len(), s.pickups.len(), s.projectiles.len(), tally(&s.events)) }
        if self.god { let a = &mut self.sim.actors[0]; if a.alive { a.health = 100.0; a.shield = 100.0 } }
        let me_alive = self.me().alive;
        for e in &self.sim.events { if let GameEvent::MatchWon { actor } = e { if *actor == ME && self.won_for.is_none() { self.won_for = Some(0.0) } } }
        if !me_alive { self.dead_for = Some(self.dead_for.unwrap_or(-DT) + DT) }
        if let Some(w) = &mut self.won_for { *w += DT } if self.sim.winner.is_some() { self.decided_for = Some(self.decided_for.unwrap_or(-DT) + DT) }
        self.pick_spectate(); events.append(&mut self.sim.events);
    }
    fn pick_spectate(&mut self) {
        let Some(d) = self.dead_for else { return }; if d < 2.2 || self.viewed().alive { return }
        let from = self.viewed(); if let Some(mate) = self.cfg.lineup.nearest_mate(ME, from.mv.pos, &self.sim.actors) { self.want_view = Some(mate); return }
        let killer = from.last_hit_by.filter(|k| self.sim.actors.get(*k as usize).is_some_and(|a| a.alive));
        let next = killer.or_else(|| self.sim.actors.iter().filter(|a| a.alive).min_by(|a, b| a.mv.pos.distance_squared(from.mv.pos).total_cmp(&b.mv.pos.distance_squared(from.mv.pos))).map(|a| a.id));
        if next.is_some() { self.want_view = next }
    }
    pub fn cycle_spectate(&mut self, dir: i32) {
        if self.dead_for.is_none_or(|d| d < 2.2) { return } let n = self.sim.actors.len() as i32; let mut i = self.view_of as i32;
        for _ in 0..n { i = (i + dir).rem_euclid(n); if self.sim.actors[i as usize].alive && self.cfg.lineup.may_watch(ME, i as u32, &self.sim.actors) { if i as u32 != self.view_of { self.want_view = Some(i as u32) } return } }
    }
    /// The player's marker on the map, metres: his mates land there and go there. None: they decide themselves.
    pub fn set_wish(&mut self, marker: Option<Vec2>) {
        if let Some(ai) = &mut self.ai { ai.set_wish(ME, marker) }
    }
    /// Look through another actor's eyes from now on.
    pub fn set_view(&mut self, id: ActorId) { if let Some(a) = self.sim.actors.get(id as usize) { self.view_of = id; self.spec_yaw = a.mv.yaw; self.spec_pitch = a.mv.pitch } self.want_view = None; self.rig.snap(); self.watch.snap() }
    pub fn pose(&self, i: usize) -> Pose { let cur = Pose::of(&self.sim.actors[i]); let mut p = self.prev.get(i).map_or(cur, |a| Pose::mix(a, &cur, self.alpha)); if i == ME as usize && self.live_view() && self.sim.actors[i].alive { p.yaw = self.yaw; p.pitch = self.pitch } p }
    pub fn transport_pos(&self) -> Vec3 { let t = self.sim.transport; let mut u = t; u.t = math::lerp(self.prev_transport, t.t, self.alpha); u.pos() }
    pub fn supply_pos(&self, s: &pal_sim::Supply) -> Vec3 { self.prev_supply.iter().find(|p| p.0 == s.id).map_or(s.pos, |p| p.1.lerp(s.pos, self.alpha)) }
    /// Position of something that moves with a known velocity, at the interpolated instant.
    pub fn lag(&self, pos: Vec3, vel: Vec3) -> Vec3 { pos - vel * DT * (1.0 - self.alpha) }

    /// `leaves`: is this line free of tree crowns?
    pub fn camera(&mut self, dt: f32, s: &Settings, leaves: &dyn Fn(Vec3, Vec3) -> bool) -> Camera {
        if let Some(v) = &mut self.extra.vehicle { if self.view_of == ME && !self.cfg.autoplay { (self.yaw, self.pitch) = v.turn(ME, self.yaw, self.pitch, self.alpha, dt) } }
        let i = self.view_of as usize; let p = self.pose(i); let a = &self.sim.actors[i]; let g = current_gun(a);
        let (yaw, pitch) = if self.live_view() { (self.yaw, self.pitch) } else { self.spec_yaw = math::damp_angle(self.spec_yaw, p.yaw, 14.0, dt); self.spec_pitch = math::damp(self.spec_pitch, p.pitch, 14.0, dt); (self.spec_yaw, self.spec_pitch) };
        let pos = if a.mv.mode == MoveMode::Transport { self.transport_pos() } else { p.pos };
        let ci = CamInput { pos, yaw, pitch, mode: a.mv.mode, crouch: a.mv.crouch, sprint: a.mv.sprinting || a.mv.slide > 0.0, ads: p.ads, scoped: g.is_some_and(|g| g.scoped), building: a.build_piece.is_some(), fov_deg: s.fov, kick: p.recoil, vel: a.mv.vel };
        if self.view_of == ME || self.won_for.is_some() { self.watch.snap() } else if let Some(c) = crate::connect::watch::camera(&mut self.watch, &mut self.rig, &ci, a.alive, &self.sim.phys, leaves, dt) { return c }
        self.rig.ads_fov = g.map_or(0.78, |g| g.ads_fov_mul); self.rig.set_shake(s.shake); self.rig.raised = a.mv.raised; crate::connect::swim::camera(&a.mv, &mut self.rig); self.extra.camera(self.view_of, &mut self.rig); let foot = { let b = &self.sim.build; self.rig.indoor = self.cam_indoor; self.rig.see_through = self.cam_walls && self.view_of == ME; self.rig.update_with(&ci, &self.sim.phys, &|id| b.pieces.get(&id).is_some_and(|p| p.owner == ME), dt) }; let Some(v) = &mut self.extra.vehicle else { return foot };
        let c = v.camera(self.view_of, yaw, pitch, s.fov, self.alpha, dt, foot, &self.sim.phys); if v.away() > 0.0 { self.rig.char_alpha = 1.0; self.rig.cut |= v.cut() } c
    }
    // ---- automation helpers (scripts and scenarios only) ----
    pub fn teleport(&mut self, xz: Vec2) { place_actor(&mut self.sim, 0, xz); self.settle() }
    /// Forget interpolation history after moving things by hand.
    pub fn settle(&mut self) { self.remember(); self.alpha = 1.0; self.cut = true; if !self.live_view() { let p = self.pose(self.view_of as usize); self.spec_yaw = p.yaw; self.spec_pitch = p.pitch } }
}
/// The shared, immutable part of `Assets`, cheap to send to a match-building thread.
#[derive(Clone)]
pub struct Assets2 { pub reg: std::sync::Arc<MeshRegistry>, pub world: std::sync::Arc<WorldData> }
impl From<&Assets> for Assets2 { fn from(a: &Assets) -> Self { Assets2 { reg: a.reg.clone(), world: a.world.clone() } } }

/// The gun in hand, unless the hands are busy building.
pub fn current_gun(a: &pal_sim::Actor) -> Option<pal_sim::GunStats> { if a.build_piece.is_some() || a.edit.is_some() { None } else { a.gun() } }
pub fn find_poi(w: &WorldData, name: &str) -> Option<Vec2> { let n = name.to_lowercase(); w.pois.iter().find(|p| p.name.to_lowercase() == n).or_else(|| w.pois.iter().find(|p| p.name.to_lowercase().contains(&n))).map(|p| p.pos) }
/// Nearest dry, unobstructed spot to `xz`, found by walking an outward spiral.
pub fn open_spot(phys: &PhysWorld, xz: Vec2) -> Vec3 {
    let mut c = vec![];
    for i in 0..400 { let a = i as f32 * 2.399963; let p = xz + vec2(a.cos(), a.sin()) * (i as f32).sqrt() * 1.6; let y = phys.ground(p.x, p.y); if y < 0.4 || phys.hf.normal(p.x, p.y).y < 0.85 { continue }
        let f = vec3(p.x, y, p.y); phys.capsule_contacts(f + Vec3::Y * 0.7, f + Vec3::Y * 1.7, 0.6, &mut c, |_| false); if c.is_empty() && phys.raycast(f + Vec3::Y * 1.0, Vec3::Y, 30.0, |_| false).is_none() { return f } }
    vec3(xz.x, phys.ground(xz.x, xz.y), xz.y)
}
pub fn place_actor(sim: &mut Sim, i: usize, xz: Vec2) { let p = open_spot(&sim.phys, xz); let a = &mut sim.actors[i]; a.mv = MoveState::spawn(p, a.mv.yaw, MoveMode::Ground); a.mv.grounded = true; a.mods = MoveMods::default() }
