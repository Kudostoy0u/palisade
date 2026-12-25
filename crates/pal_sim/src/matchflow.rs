//! Lobby, Courier flight, storm circles, supply drops, elimination and victory.
use crate::*;

pub const LOBBY_SECS: f32 = 15.0;
pub(crate) const STORM_START_RADIUS: f32 = 1500.0;
const COURIER_SPEED: f32 = 68.0;
/// Damage from the environment still credits whoever hit the victim within this window.
const CREDIT_SECS: f32 = 15.0;

/// Seconds before the wall stops at which the sim draws the circle after the next one. Nobody sees it then, except at the Squall Table.
pub const FORESEEN: f32 = 15.0;
#[derive(Clone, Copy, Debug)]
pub struct StormPhase { pub wait: f32, pub shrink: f32, pub radius: f32, pub dps: f32, pub supplies: u32 }
const fn sp(wait: f32, shrink: f32, radius: f32, dps: f32, supplies: u32) -> StormPhase { StormPhase { wait, shrink, radius, dps, supplies } }
/// 8 circles, 15.7 min in total; with lobby and flight a full-length match is about 16.5 min.
pub const STORM_PHASES: [StormPhase; 8] = [sp(60.0, 120.0, 620.0, 1.0, 0), sp(90.0, 90.0, 370.0, 1.0, 2), sp(80.0, 75.0, 220.0, 2.0, 2), sp(65.0, 60.0, 125.0, 4.0, 1),
    sp(50.0, 50.0, 68.0, 6.0, 1), sp(40.0, 40.0, 34.0, 8.0, 1), sp(30.0, 35.0, 14.0, 10.0, 0), sp(20.0, 40.0, 0.0, 10.0, 0)];

impl Sim {
    /// Highest solid surface at x,z (terrain, objects or builds).
    pub fn surface_y(&self, x: f32, z: f32, from: f32) -> f32 { self.phys.raycast(vec3(x, from, z), -Vec3::Y, from + 200.0, |_| false).map_or_else(|| self.phys.ground(x, z), |h| h.pos.y) }
    pub(crate) fn dry(&self, x: f32, z: f32) -> bool { x.abs() < WORLD_HALF - 20.0 && z.abs() < WORLD_HALF - 20.0 && self.phys.ground(x, z) > 0.3 && self.water_level(x, z).is_none() }
    /// Can people start here on foot? A quarter of the place has to be dry: a harbour has enough land, a rig in the sea does not.
    fn has_land(&self, place: &Poi) -> bool {
        const LOOKS: usize = 64;
        let reach = place.radius.max(40.0);
        let look = |k: usize| place.pos + Vec2::from_angle(k as f32 * 2.399_96) * reach * ((k as f32 + 0.5) / LOOKS as f32).sqrt();
        (0..LOOKS).map(look).filter(|p| self.dry(p.x, p.y)).count() * 4 >= LOOKS
    }
    /// Random unobstructed standing spot on open ground within `r` of `c`.
    pub fn free_spot(&mut self, c: Vec2, r: f32) -> Vec3 {
        let mut buf = vec![];
        for k in 0..60 {
            let q = c + self.rng.in_disc() * r * (1.0 + k as f32 * 0.05);
            if !self.dry(q.x, q.y) { continue }
            let p = vec3(q.x, self.phys.ground(q.x, q.y), q.y);
            self.phys.capsule_contacts(p + Vec3::Y * 0.5, p + Vec3::Y * 1.5, 0.45, &mut buf, |_| false);
            if buf.is_empty() && self.surface_y(p.x, p.z, p.y + 60.0) < p.y + 0.1 { return p }
        }
        vec3(c.x, self.surface_y(c.x, c.y, 400.0), c.y)
    }
    pub(crate) fn put(&mut self, i: usize, p: Vec3, mode: MoveMode) {
        let m = &mut self.actors[i].mv; *m = MoveState::spawn(p, m.yaw, mode); m.grounded = mode == MoveMode::Ground;
    }
    pub(crate) fn plan_match(&mut self, ground: bool) {
        let w = self.world.clone();
        // flight line: any heading, passing within 300 m of the middle of the inhabited area
        let named: Vec<&Poi> = w.pois.iter().filter(|p| p.named).collect();
        let mid = if named.is_empty() { Vec2::ZERO } else { named.iter().map(|p| p.pos).sum::<Vec2>() / named.len() as f32 };
        let ang = self.rng.f() * std::f32::consts::TAU;
        let d = vec2(ang.cos(), ang.sin()); let c = mid * 0.5 + d.perp() * self.rng.range(-300.0, 300.0);
        let top = self.phys.hf.h.iter().copied().fold(0.0f32, f32::max);
        // 20 m/s forward at 6.5 m/s sink gives over 1.6 km across the
        // flight line even above the highest terrain. Allow for canopy opening.
        let y = (top + 545.0).max(585.0);
        let (b, cc) = (c.dot(d), c.length_squared() - 1050.0f32.powi(2)); let q = (b * b - cc).max(0.0).sqrt();
        let (p0, p1) = (c + d * (-b - q), c + d * (-b + q));
        self.transport = Transport { from: vec3(p0.x, y, p0.y), to: vec3(p1.x, y, p1.y), t: 0.0, dur: p0.distance(p1) / COURIER_SPEED, active: false };
        self.storm.next_center = self.pick_center(mid * 0.6, 260.0);
        if ground {
            let named: Vec<&Poi> = named.into_iter().filter(|p| self.has_land(p)).collect();
            let poi = if named.is_empty() { None } else { Some(named[self.rng.below(named.len())]) };
            let (c, r) = poi.map_or((vec2(w.lobby.x, w.lobby.z), 60.0), |p| (p.pos, p.radius.max(40.0)));
            for i in 0..self.actors.len() {
                // mates start beside the first of their team
                let first = (0..i).find(|&k| self.mates(k as u32, i as u32)).map(|k| self.actors[k].mv.pos); let (c, r) = first.map_or((c, r), |p| (vec2(p.x, p.z), 6.0));
                let p = self.free_spot(c, r); self.put(i, p, MoveMode::Ground); let y = self.rng.range(-3.1, 3.1); self.actors[i].mv.yaw = y; }
            self.phase = Phase::Playing; self.storm.active = true; self.lobby_t = 0.0;
        } else {
            for i in 0..self.actors.len() { let p = self.free_spot(vec2(w.lobby.x, w.lobby.z), 14.0); self.put(i, p, MoveMode::Ground); }
            self.line_up(); // the spots above stay as they were: a later roll must not change, and whoever finds no better place keeps theirs
        }
    }
    fn pick_center(&mut self, c: Vec2, r: f32) -> Vec2 {
        for _ in 0..40 { let p = c + self.rng.in_disc() * r; if self.dry(p.x, p.y) { return p } }
        c
    }
    pub(crate) fn match_flow(&mut self) {
        match self.phase {
            Phase::Lobby => {
                self.lobby_t -= DT;
                if self.lobby_t <= 0.0 {
                    self.lobby_t = 0.0; self.phase = Phase::Transport; self.transport.active = true; self.transport.t = 0.0;
                    self.end_wait();
                    let p = self.transport.pos();
                    for i in 0..self.actors.len() { self.put(i, p, MoveMode::Transport); }
                    self.thanked_driver.clear(); self.events.push(GameEvent::TransportStart);
                }
            }
            Phase::Transport => {
                self.transport.t += DT;
                if self.transport.t >= self.transport.dur { self.transport.active = false; self.phase = Phase::Playing; self.storm.active = true; }
            }
            _ => {}
        }
    }
    /// Actor aboard the Courier: follow it, leave on jump, get pushed out near the end of the line.
    pub(crate) fn ride(&mut self, i: usize) {
        let t = self.transport; let p = t.pos(); let id = i as u32;
        if t.active && self.actors[i].input.use_pressed && !self.thanked_driver.contains(&id) {
            self.thanked_driver.push(id);
            self.events.push(GameEvent::DriverThanks { actor:id });
        }
        let turn = if i == 0 { self.net.id } else { i as u32 }; let last = t.dur - 1.5 + 1.4 * turn as f32 / self.actors.len() as f32;
        let jump = (self.actors[i].input.jump_pressed && t.can_jump()) || t.t >= last || !t.active;
        let a = &mut self.actors[i];
        a.mv.pos = p;
        a.mv.vel = (t.to - t.from).normalize_or_zero() * COURIER_SPEED;
        if jump {
            let side = math::yaw_right(t.yaw()) * if self.net.steady { net::Net::side(self.tick as u32) * 3.0 } else { self.rng.range(-3.0, 3.0) };
            let pos = p + side - Vec3::Y * 3.0; let v = a.mv.vel;
            self.put(i, pos, MoveMode::Skydive);
            self.actors[i].mv.drop_from_transport(v);
            self.events.push(GameEvent::TransportJump { actor: id, pos });
        }
    }

    pub(crate) fn step_storm(&mut self) {
        if !self.storm.active { return }
        let s = &mut self.storm;
        let before = s.timer;
        if (s.phase as usize) < STORM_PHASES.len() {
            s.timer = (s.timer - DT).max(0.0);
            let ph = STORM_PHASES[s.phase as usize];
            if s.shrinking {
                let k = 1.0 - s.timer / ph.shrink;
                s.center = s.from_center.lerp(s.next_center, k); s.radius = math::lerp(s.from_radius, s.next_radius, k);
                if s.timer <= FORESEEN && s.coming.is_none() { self.storm.coming = self.circle_after() }
            } else { for w in [30.0, 10.0] { if before > w && s.timer <= w { self.events.push(GameEvent::StormWarning { secs: w }) } } }
            if self.storm.timer <= 0.0 { self.next_storm_state(); }
        }
        let s = self.storm;
        for a in self.actors.iter_mut().filter(|a| a.alive) { a.in_storm = a.mv.mode != MoveMode::Transport && vec2(a.mv.pos.x, a.mv.pos.z).distance(s.center) > s.radius; }
        self.storm_acc += DT;
        if self.storm_acc >= 1.0 {
            self.storm_acc -= 1.0;
            // weakest first, so a simultaneous wipe ranks people by remaining health and always leaves one winner
            let mut v: Vec<usize> = (0..self.actors.len()).filter(|&i| self.actors[i].alive && self.actors[i].in_storm).collect();
            let left = |i: usize| { let a = &self.actors[i]; /* whoever is down goes before everybody who stands */ a.down.map_or(a.health, |d| d.left - 1000.0) - s.dps * ext_mul(a.ext_storm) }; v.sort_by(|&a, &b| left(a).total_cmp(&left(b)));
            for i in v { if self.phase == Phase::Over { break } let dps = s.dps * ext_mul(self.actors[i].ext_storm); if dps <= 0.0 { continue } self.events.push(GameEvent::StormDamage { actor: i as u32 }); let p = self.actors[i].center(); self.hurt(i, None, dps, false, p, None, true); }
        }
    }
    /// Where the circle after `next_center` will lie. None after the last one.
    fn circle_after(&mut self) -> Option<Vec2> { let s = &self.storm; let ph = STORM_PHASES.get(s.phase as usize + 1)?; let (c, r) = (s.next_center, (s.next_radius - ph.radius).max(0.0) * 0.95); Some(self.pick_center(c, r)) }
    fn next_storm_state(&mut self) {
        let s = &mut self.storm;
        if !s.shrinking { s.shrinking = true; s.timer = STORM_PHASES[s.phase as usize].shrink; s.from_center = s.center; s.from_radius = s.radius; self.events.push(GameEvent::StormMoving); return }
        let coming = self.storm.coming.take().or_else(|| self.circle_after()); let s = &mut self.storm;
        s.center = s.next_center; s.radius = s.next_radius; s.shrinking = false; s.phase += 1;
        let Some(ph) = STORM_PHASES.get(s.phase as usize).copied() else { s.timer = 0.0; return };
        s.timer = ph.wait; s.next_radius = ph.radius; s.dps = ph.dps;
        if let Some(c) = coming { s.next_center = c }
        for _ in 0..ph.supplies { let (c, r) = (self.storm.next_center, self.storm.next_radius * 0.8); let p = self.pick_center(c, r); self.spawn_supply(p); }
    }
    pub fn spawn_supply(&mut self, at: Vec2) -> u32 {
        let id = self.supplies.len() as u32;
        let ground_y = self.surface_y(at.x, at.y, 400.0); let pos = vec3(at.x, ground_y + 110.0, at.y);
        self.supplies.push(Supply { id, pos, ground_y, landed: false, opened: false, hp: 150.0 });
        let cols = self.phys.add_all(&self.chest_shapes[2], pos, Quat::IDENTITY, 1.0, Owner::Prop(SUPPLY_PROP + id));
        self.supply_cols.push(cols);
        self.events.push(GameEvent::SupplySpawned { pos });
        id
    }
    /// Falling supplies, and chests whose floor was destroyed.
    pub(crate) fn step_props(&mut self) {
        for i in 0..self.supplies.len() {
            let mut s = self.supplies[i];
            if s.landed { continue }
            let own = Owner::Prop(SUPPLY_PROP + s.id); let dy = if s.hp > 0.0 { 5.5 } else { 24.0 } * DT;
            let hit = self.phys.raycast(s.pos + Vec3::Y * 1.0, -Vec3::Y, 400.0, |o| o == own);
            s.ground_y = hit.map_or_else(|| self.phys.ground(s.pos.x, s.pos.z), |h| h.pos.y);
            s.pos.y = (s.pos.y - dy).max(s.ground_y); s.landed = s.pos.y <= s.ground_y;
            for c in std::mem::take(&mut self.supply_cols[i]) { self.phys.remove(c) }
            self.supply_cols[i] = self.phys.add_all(&self.chest_shapes[2], s.pos, Quat::IDENTITY, 1.0, own);
            self.supplies[i] = s;
            if s.landed { self.events.push(GameEvent::SupplyLanded { pos: s.pos }) }
        }
        let mut f = std::mem::take(&mut self.falling);
        f.retain_mut(|(c, v)| {
            let i = *c as usize; let mut ch = self.chests[i];
            let g = self.phys.raycast(ch.pos + Vec3::Y * 0.3, -Vec3::Y, 300.0, |o| o == Owner::Prop(ch.id)).map_or_else(|| self.phys.ground(ch.pos.x, ch.pos.z), |h| h.pos.y);
            if ch.pos.y <= g + 0.02 { return false }
            *v += 22.0 * DT; ch.pos.y = (ch.pos.y - *v * DT).max(g);
            self.take_chest_colliders(i);
            self.chest_cols[i] = self.phys.add_all(&self.chest_shapes[ch.ammo as usize], ch.pos, Quat::from_rotation_y(ch.yaw), 1.0, Owner::Prop(ch.id));
            self.chests[i] = ch;
            true
        });
        self.falling = f;
    }
    /// A locker (or ammunition box) that was not there before, in a room that has just opened. Its number. Between steps only, and never while everybody waits for the Courier: nobody would take it away again.
    pub fn add_chest(&mut self, pos: Vec3, yaw: f32, ammo: bool) -> u32 {
        debug_assert!(self.phase != Phase::Lobby); let id = self.chests.len() as u32; self.chests.push(Chest { id, pos, yaw, ammo, opened: false, bonded: false }); let cols = self.phys.add_all(&self.chest_shapes[ammo as usize], pos, Quat::from_rotation_y(yaw), 1.0, Owner::Prop(id)); self.chest_cols.push(cols); id
    }
    /// The floor under a locker moved (a wagon, a lift): it goes along, colliders too. Between steps only.
    pub fn shift_chest(&mut self, id: u32, by: Vec3) {
        let i = id as usize; if i >= self.chests.len() || i >= self.chest_cols.len() || !by.is_finite() { return }
        self.take_chest_colliders(i); self.chests[i].pos += by; let ch = self.chests[i]; self.chest_cols[i] = self.phys.add_all(&self.chest_shapes[ch.ammo as usize], ch.pos, Quat::from_rotation_y(ch.yaw), 1.0, Owner::Prop(ch.id));
    }
    /// Something solid vanished: let loose loot and chests resting on it fall.
    pub(crate) fn wake(&mut self, c: Vec3, half: Vec3) {
        let (lo, hi) = (c - half - 1.0, c + half + vec3(1.0, 1.5, 1.0)); let inside = |p: Vec3| p.cmpge(lo).all() && p.cmple(hi).all();
        for k in 0..self.pickups.len() { let p = self.pickups[k]; if p.resting && inside(p.pos) { self.pickups[k].resting = false } }
        for ch in &self.chests { if inside(ch.pos) && !self.falling.iter().any(|f| f.0 == ch.id) { self.falling.push((ch.id, 0.0)) } }
    }

    /// All damage to actors goes through here. `direct` bypasses the shield (falls, storm).
    /// Hurt an actor from outside the sim (fuel, vehicles, ...): shield first unless `direct`; credit, elimination and the phases in which nobody can be
    /// hurt are the sim's own rules. `item` = what the elimination feed shows. True when it counted. Safe with any values, between steps only.
    pub fn harm(&mut self, target: ActorId, by: Option<ActorId>, amount: f32, pos: Vec3, item: Option<ItemKind>, direct: bool) -> bool {
        let n = self.actors.len(); if target as usize >= n || amount.is_nan() { return false }
        self.hurt(target as usize, by.map(|b| b as usize).filter(|b| *b < n), amount, false, pos, item, direct)
    }
    pub(crate) fn hurt(&mut self, i: usize, by: Option<usize>, amount: f32, head: bool, pos: Vec3, item: Option<ItemKind>, direct: bool) -> bool {
        if self.ghost() || matches!(self.phase, Phase::Lobby | Phase::Over) || amount <= 0.0 { return false }
        let time = self.time; let a = &mut self.actors[i];
        if !a.alive || a.mv.mode == MoveMode::Transport { return false }
        if by.is_some_and(|b| self.mates(b as u32, i as u32)) { return false }
        if self.actors[i].down.is_some() { return self.hurt_down(i, by, amount, head, pos, item) }
        let a = &mut self.actors[i]; let id = i as u32; let by_id = by.map(|b| b as u32);
        let absorb = |amount: f32, left: f32| if direct { 0.0 } else { amount.min(left) };
        let buffer = absorb(amount, a.buffer); let amount = amount - buffer; let shield = absorb(amount, a.shield); let hp = (amount - shield).min(a.health);
        a.buffer -= buffer; if a.buffer < 0.01 { a.buffer = 0.0 } let sh = buffer + shield; // reported as one: a hit that did not reach the health
        a.shield -= shield; a.health -= hp; a.last_damage_time = time; if !direct { a.buffer_hit = time }
        if a.shield < 0.01 { a.shield = 0.0 }
        let broke = sh > 0.0 && !nobuild::guarded(a); let dead = a.health < 0.01;
        if let Some(b) = by_id.filter(|b| *b != id) { a.last_hit_by = Some(b); a.last_hit_time = time; }
        if sh > 0.0 { self.events.push(GameEvent::Damage { target: id, by: by_id, amount: sh, head, shield: true, pos }) }
        if broke { let pos = self.actors[i].center(); self.events.push(GameEvent::ShieldBreak { actor: id, pos }) }
        if hp > 0.0 { self.events.push(GameEvent::Damage { target: id, by: by_id, amount: hp, head, shield: false, pos }) }
        if let Some(b) = by.filter(|b| *b != i) { self.actors[b].damage_dealt += sh + hp; }
        if dead { self.fall(i, by.filter(|b| *b != i), item); }
        true
    }
    /// Who gets the elimination: whoever did it, else whoever hit him a short while ago.
    pub(crate) fn credit(&self, i: usize, by: Option<usize>) -> Option<ActorId> { let a = &self.actors[i]; by.map(|b| b as u32).or(a.last_hit_by.filter(|_| self.time - a.last_hit_time < CREDIT_SECS)) }
    pub(crate) fn eliminate(&mut self, i: usize, by: Option<usize>, item: Option<ItemKind>) {
        let teams = self.teams_left(); let credit = self.credit(i, by); let a = &mut self.actors[i];
        a.alive = false; a.health = 0.0; a.shield = 0.0; a.buffer = 0.0; a.mv.mode = MoveMode::Dead; let vel = a.mv.vel; /* the body flies or slides on, see `fall_body` */ a.build_piece = None; a.placement = None; a.edit = None; a.interact = None; a.interact_t = 0.0; a.offer = None; a.use_lock = false; a.use_open = false; a.stowed = false; a.strike = None; a.line = None; a.seat = None;
        a.weak_point = None; a.ads = 0.0; a.action.kind = ActionKind::None;
        let pos = a.mv.pos;
        // the gun in hand, else (a rocket was still flying during the swap) the one in the bag
        let out = item.zip(credit).and_then(|(k, b)| { let g = &self.actors[b as usize]; g.held_stack().filter(|s| s.item == k).or_else(|| g.slots.iter().flatten().find(|s| s.item == k)).map(|s| s.rarity) });
        self.actors[i].out_by = out;
        if let Some(b) = credit { self.actors[b as usize].kills += 1; }
        self.events.push(GameEvent::Eliminated { actor: i as u32, by: credit, item, pos });
        self.lay_down(i, credit, vel); self.drop_everything(i, vel);
        self.settle_places(i, teams);
    }
}
