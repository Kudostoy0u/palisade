//! Online play. Two things the rest of the simulation has to know about: a client runs its own actor ahead of the server (`predict`), and the server
//! puts bodies back to where a shooter saw them (`Net::view`). Everything is off by default, and then no result changes by a single bit.
use crate::{combat::What, *};
use pal_build::Piece;
use std::collections::VecDeque;

/// Bodies are never put back further than this many ticks.
pub const REWIND: usize = 15;
/// Ids of projectiles that only this client knows.
pub const LOCAL: u32 = 1 << 31;
/// What could be hit of a body at the end of a tick. The finished shapes are kept, not what they were calculated from: whatever `hit_shapes` looks at, the past is right.
#[derive(Clone, Copy, Debug)]
pub struct Past { pub pos: Vec3, pub mode: MoveMode, pub shapes: HitShapes }
impl Past {
    pub fn of(a: &Actor) -> Past { Past { pos: a.mv.pos, mode: a.mv.mode, shapes: hit_shapes(a) } }
    /// Between two ticks that follow each other.
    fn mix(&self, b: &Past, f: f32) -> Past {
        let (s, t) = (&self.shapes, &b.shapes); let l = math::lerp; let c = |k: usize| { let (p, q) = (s.body[k], t.body[k]); (p.0.lerp(q.0, f), p.1.lerp(q.1, f), l(p.2, q.2, f)) };
        Past { pos: self.pos.lerp(b.pos, f), mode: b.mode, shapes: HitShapes { head: s.head.lerp(t.head, f), head_r: l(s.head_r, t.head_r, f), body: [c(0), c(1)] } }
    }
}

/// What a player asks for outside the buttons of an `InputFrame` (inventory screen).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd { Swap(u8, u8), Drop(u8), /// once out: whose eyes to look through. Changes nothing in the match
    Watch(u8) }

/// What a predicted tick did to the builds, for taking it back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BuildOp { Placed { piece: u32 }, Edited { piece: u32, was: u16 } }

#[derive(Default)]
pub struct Net {
    /// recoil to the side comes from the number of the shot, so that client and server agree on it; the spread of shots stays with the server
    pub steady: bool,
    /// client: the server's number of the player, who is actor 0 here
    pub id: u32,
    /// server: it sends the marks of the supply crates to every client; without it an online match has none
    pub sends_marks: bool,
    /// server: keep the last `REWIND` ticks of everybody
    pub record: bool,
    /// server, per actor: the tick (with a fraction) at which this player sees the others. None = now
    pub view: Vec<Option<f64>>,
    /// server: (actor, first event, one past the last) for everything an actor's own movement and buttons caused in the last step
    pub spans: Vec<(ActorId, u32, u32)>,
    /// client: pieces taken away before a replay; one that is placed again keeps its id and its looks
    pub pool: Vec<Piece>,
    /// client: what `predict` did to the builds, by tick; the caller removes what the server has confirmed
    pub ops: Vec<(u64, BuildOp)>,
    /// client: transport progress and the tick it belongs to
    pub courier: (f32, u64),
    pub(crate) ghost: bool, poses: VecDeque<(u64, Vec<Past>)>,
}
impl Net {
    /// What could be hit of `who` as `shooter` saw it. None = use the present.
    pub(crate) fn seen(&self, shooter: usize, who: usize) -> Option<Past> {
        if self.poses.is_empty() { return None }
        let v = (*self.view.get(shooter)?)?; let (first, last) = (self.poses.front()?.0 as f64, self.poses.back()?.0 as f64); if !v.is_finite() || v >= last { return None }
        let x = v.max(first) - first; let k = x as usize; let f = (x - k as f64) as f32; let a = self.poses.get(k)?.1.get(who)?; let b = self.poses.get(k + 1)?.1.get(who)?;
        // a jump of more than a few metres in a tick is a teleport: do not hit people on the line in between
        if a.mode != b.mode || a.pos.distance_squared(b.pos) > 16.0 { return Some(if f < 0.5 { *a } else { *b }) }
        Some(a.mix(b, f))
    }
    /// -1..1, the same on both sides of the wire.
    pub(crate) fn side(shot: u32) -> f32 { math::Rng::new(0x51DE << 32 | shot as u64).range(-1.0, 1.0) }
}

/// The parts of an actor that only the rules use. A server sends them to the player they belong to, so that a corrected client goes on exactly from there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Inner { pub slot_cd: [f32; 6], pub fire_buf: f32, pub rest_t: f32, pub press_t: f32, pub place_cd: f32, pub fire_lock: bool, pub reload_want: bool, pub swing_done: bool, pub thrown: bool, pub last_slot: u8, pub stowed: bool, pub healing: bool,
    /// barrels of a minigun: how fast they turn, and of which gun they are being turned; rounds of a burst still to come; thrown by a shockwave
    pub spin: f32, pub spin_item: Option<ItemKind>, pub burst: u32, pub soft_landing: bool }
impl Actor {
    pub fn inner(&self) -> Inner { Inner { slot_cd: self.slot_cd, fire_buf: self.fire_buf, rest_t: self.rest_t, press_t: self.press_t, place_cd: self.place_cd, fire_lock: self.fire_lock, reload_want: self.reload_want, swing_done: self.swing_done, thrown: self.thrown, last_slot: self.last_slot, stowed: self.stowed, healing: self.healing.is_some(), spin: self.spin, spin_item: self.spin_item, burst: self.burst, soft_landing: self.soft_landing } }
    pub fn set_inner(&mut self, n: &Inner) {
        self.slot_cd = n.slot_cd; self.fire_buf = n.fire_buf; self.rest_t = n.rest_t; self.press_t = n.press_t; self.place_cd = n.place_cd; self.fire_lock = n.fire_lock; self.reload_want = n.reload_want; self.swing_done = n.swing_done;
        self.thrown = n.thrown; self.last_slot = n.last_slot.min(5); self.stowed = n.stowed; self.spin = n.spin; self.spin_item = n.spin_item; self.burst = n.burst; self.soft_landing = n.soft_landing; self.healing = if n.healing { self.held().filter(|k| k.is_consumable()) } else { None };
    }
}

impl Sim {
    /// True while `predict` runs: the rules then change nobody but the predicted actor, and no loot, life or strength.
    pub(crate) fn ghost(&self) -> bool { self.net.ghost }
    /// Client: run one actor through tick `tick` with this input, ahead of the server. Own movement, weapon, building and editing happen; hits, damage,
    /// loot and everything about others are left to the server. `quiet` = a replay: no events.
    pub fn predict(&mut self, id: ActorId, input: &InputFrame, cmd: Option<Cmd>, tick: u64, quiet: bool) {
        let i = id as usize; if i >= self.actors.len() { return }
        self.tick = tick; self.time = tick as f32 * DT; let (n, m) = (self.events.len(), self.projectiles.len());
        if self.phase == Phase::Transport { self.transport.t = self.net.courier.0 + (tick as i64 - self.net.courier.1 as i64) as f32 * DT; }
        self.net.ghost = true; if let Some(c) = cmd { self.command(id, c) }
        self.begin_gesture(i, input); if self.actors[i].alive { self.move_actor(i, Some(input)); }
        if self.actors[i].alive { self.act(i); }
        self.turn_barrel(i); self.step_in(i); if !quiet { self.follow_shot_path_of(i) }
        if self.actors[i].action.kind != ActionKind::Consume { self.heal_stopped(i) } self.end_gesture(i);
        self.net.ghost = false; if quiet { self.events.truncate(n); self.projectiles.truncate(m) }
        // shown until the server's own projectile arrives
        for p in self.projectiles.iter_mut().skip(m) { p.id |= LOCAL }
    }
    /// Client: where the blow of somebody else lands and how far he steps into it. Worked out here from his body, as the server does it from the original.
    pub fn follow_blow(&mut self, id: ActorId) {
        let i = id as usize; let Some(a) = self.actors.get(i) else { return }; let on = a.alive && a.action.kind == ActionKind::Swing;
        let early = a.action.t < SWING_HIT - 1e-4;
        if !on { self.actors[i].strike = None } else if early || !a.swing_done { // kept from the moment it lands
            let hit = self.strike(i).2.filter(|h| !matches!(h.what, What::Actor(..))).map(|h| (h.pos, h.nrm)); let a = &mut self.actors[i]; a.strike = hit; a.swing_done = !early }
        self.step_in(i);
    }
    /// Server: carry out what a player asked for, before the step of the tick it belongs to.
    pub fn command(&mut self, id: ActorId, c: Cmd) { if self.phase == Phase::Over { return } match c { Cmd::Swap(a, b) => self.swap_slots(id, a, b), Cmd::Drop(s) => self.drop_slot(id, s), Cmd::Watch(_) => {} } }
    /// Client: before a replay from the end of `tick`, take back what later ticks did to the builds. `predict` puts the same pieces back as they were.
    pub fn undo_builds(&mut self, tick: u64) {
        while let Some((t, op)) = self.net.ops.last().copied() { if t <= tick { break } self.net.ops.pop();
            match op { BuildOp::Placed { piece } => if let Some(p) = self.build.take(piece, &mut self.phys) { self.net.pool.push(p) },
                BuildOp::Edited { piece, was } => if let Some((hp, built)) = self.build.pieces.get(&piece).map(|p| (p.hp, p.built)) { self.build.set_state(piece, was, hp, built, &mut self.phys); } } }
    }
    /// A placed piece in a predicted tick: remember it, and give it its old identity if it stood here before the replay.
    pub(crate) fn ghost_placed(&mut self, id: u32) -> u32 {
        let Some(p) = self.build.pieces.get(&id) else { return id }; let (key, rot, res) = (p.key, p.rot, p.res); let mut id = id;
        if let Some(k) = self.net.pool.iter().position(|q| q.key == key && q.rot == rot && q.res == res) { let mut old = self.net.pool.swap_remove(k); old.mask = 0; let back = old.id; if self.build.take(id, &mut self.phys).is_some() && self.build.put_back(old, &mut self.phys) { id = back } }
        self.net.ops.push((self.tick, BuildOp::Placed { piece: id })); id
    }
    /// Server, at the end of a step.
    pub(crate) fn record_poses(&mut self) {
        if !self.net.record { return }
        let mut v = if self.net.poses.len() > REWIND { self.net.poses.pop_front().map(|p| p.1).unwrap_or_default() } else { Vec::with_capacity(self.actors.len()) };
        v.clear(); v.extend(self.actors.iter().map(Past::of)); self.net.poses.push_back((self.tick, v));
    }
    pub(crate) fn span(&mut self, i: usize, from: usize) { if self.net.record && self.events.len() > from { self.net.spans.push((i as u32, from as u32, self.events.len() as u32)) } }
    fn coast_one(&mut self, p: &mut Projectile) -> bool {
        p.age += DT; p.fuse -= DT; if weapons::bounces(p.item) { return self.fly_grenade(p) }
            let Some(g) = gun(p.item, p.rarity) else { return false }; p.vel.y -= g.projectile.map_or(0.0, |x| x.1) * DT; let step = p.vel * DT; let l = step.length();
            let to = self.phys.raycast(p.pos, step / l.max(1e-6), l, |_| false).map(|h| h.pos); let end = to.unwrap_or(p.pos + step); let from = if p.age <= DT * 1.5 && end.distance(p.pos) > 1.0 { p.from } else { p.pos };
            self.events.push(if weapons::is_flying_round(p.item) { GameEvent::Tracer { actor: p.owner, item: p.item, from, to: end } } else { GameEvent::ProjectileTrail { pos: end, vel: p.vel } });
            p.pos = end; to.is_none() && p.fuse > 0.0
    }
    /// Client: move one projectile `n` ticks on, silently. False: it has ended.
    pub fn fly(&mut self, p: &mut Projectile, n: u32) -> bool { let e = self.events.len(); let on = (0..n.min(60)).all(|_| self.coast_one(p)); self.events.truncate(e); on }
    /// Client: things that fly or fall between two messages from the server. Nothing is hit and nobody is hurt.
    pub fn coast(&mut self) {
        let mut v = std::mem::take(&mut self.projectiles);
        v.retain_mut(|p| self.coast_one(p));
        v.append(&mut self.projectiles); self.projectiles = v;
        for i in 0..self.actors.len() { if !self.actors[i].alive { self.fall_body(i) } }
        self.step_pickups(); self.build.tick_copy(DT, &mut self.phys);
        let objs = &mut self.objects; self.shaking.retain(|&o| { let Some(s) = objs.get_mut(o as usize) else { return false }; s.shake = (s.shake - DT * 3.0).max(0.0); s.shake > 0.0 });
    }
    /// Client: an object the server says is gone. No event: the server sends that too.
    pub fn remove_object(&mut self, i: u32) {
        let Some(s) = self.objects.get_mut(i as usize) else { return }; if !s.alive { return } self.take_colliders(i);
        if let Some(s) = self.objects.get_mut(i as usize) { s.alive = false; s.hp = 0.0 } self.build.object_removed(i, &self.phys);
        let Some(w) = self.world.objects.get(i as usize) else { return }; let half = self.half.get(i as usize).copied().unwrap_or(Vec3::splat(0.5)); self.wake(w.pos + w.rot * Vec3::Y * half.y, half);
    }
    /// Client: a chest or supply crate as the server has it.
    pub fn set_chest(&mut self, i: u32, pos: Vec3, opened: bool) {
        let Some(c) = self.chests.get_mut(i as usize) else { return }; let moved = c.pos != pos; c.pos = pos; c.opened = opened; let c = *c;
        if moved { if let Some(v) = self.chest_cols.get_mut(i as usize) { for x in std::mem::take(v) { self.phys.remove(x) } *v = self.phys.add_all(&self.chest_shapes[c.ammo as usize], pos, Quat::from_rotation_y(c.yaw), 1.0, Owner::Prop(i)); } }
    }
    pub fn set_supply(&mut self, i: u32, s: Supply) {
        if i > 255 { return } while self.supplies.len() <= i as usize { let id = self.supplies.len() as u32; self.supplies.push(Supply { id, opened: true, ..s }); self.supply_cols.push(vec![]); }
        let k = i as usize; self.supplies[k] = Supply { id: i, ..s }; for c in std::mem::take(&mut self.supply_cols[k]) { self.phys.remove(c) }
        if !s.opened { self.supply_cols[k] = self.phys.add_all(&self.chest_shapes[2], s.pos, Quat::IDENTITY, 1.0, Owner::Prop(SUPPLY_PROP + i)) }
    }
}
