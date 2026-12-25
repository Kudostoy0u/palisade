//! What a bot knows about others: sight (cone, line of sight, time to notice), hearing with uncertainty, and memory that fades.
use pal_core::{math::*, phys::Owner, *};
use pal_sim::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoiseKind { Shot, Step, Build, Work }
#[derive(Clone, Copy, Debug)]
pub struct Noise { pub who: ActorId, pub pos: Vec3, pub kind: NoiseKind, pub radius: f32 }

/// One known (or suspected) opponent. All positions are the bot's belief, not the truth.
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub id: ActorId, pub pos: Vec3, pub vel: Vec3, pub crouch: bool, pub air: bool,
    /// 0..1 noticing progress; 1 = recognised
    pub aware: f32, pub visible: bool, /// time it came into view this time
    pub since: f32, /// last time seen / last time anything was known
    pub seen: f32, pub known: f32, /// position error radius
    pub err: f32, pub head: bool, pub body: bool, /// player build between us
    pub behind: Option<u32>, /// went out of sight behind something solid of any kind (not a crop)
    pub solid: bool, /// time of their last hit on me
    pub hurt_me: f32, /// damage I dealt to them recently
    pub dealt: f32, /// last heard firing
    pub shot: f32,
    /// last time a mate told me about him
    pub told: f32,
    /// he lay on the ground, knocked down, when I last saw him
    pub down: bool,
}
impl Contact {
    fn new(id: ActorId, pos: Vec3, now: f32) -> Self { Contact { id, pos, vel: Vec3::ZERO, crouch: false, air: false, aware: 0.0, visible: false, since: now, seen: -99.0, known: now, err: 0.0, head: false, body: false, behind: None, solid: false, hurt_me: -99.0, dealt: 0.0, shot: -99.0, told: -99.0, down: false } }
    /// Believed feet position now: short extrapolation only.
    pub fn at(&self, now: f32) -> Vec3 { let t = (now - self.seen).clamp(0.0, if self.visible { 0.35 } else { 0.7 }); self.pos + vec3(self.vel.x, if self.air { 0.0 } else { self.vel.y }, self.vel.z) * t }
}
#[derive(Clone, Copy, Debug)]
pub struct Eyes { /// sight range in the open and how quickly things are noticed (1 = average)
    pub range: f32, pub notice: f32 }

/// This many metres of standing crop on the line hide somebody: a little under 3, so that 3 m do it reliably (the line is sampled every metre).
pub const VEIL: f32 = 2.5;

/// Somebody hidden in leaves is noticed only from this near (metres).
pub const RUMMAGE: f32 = 4.0;

pub struct Senses { pub contacts: Vec<Contact>, /// mates: never noticed, heard or felt as opponents
    pub friends: Vec<ActorId>, last: f32, n: u32 }
/// Head height that counts for somebody who crouches in a crop (metres above his feet).
const DUCKED: f32 = 1.12;
/// The crops are 1.3 m high at their tips, and the map of them rounds down. Whoever crouches in one that reads at least this
/// much counts as hidden from everybody further away than `CLOSE_LOOK` (metres), unless he has fired in the last
/// `BETRAYED` ticks, and unless somebody looks down on him so steeply that hardly any crop stands between.
const LOW_CROP: f32 = 1.0;
const CLOSE_LOOK: f32 = 8.0;
const BETRAYED: u32 = 120;
/// Crouches deep in a low crop and keeps his gun quiet. `between` = metres of crop on the way to his body.
fn sunk(o: &Actor, crops: Option<&CropMap>, d: f32, between: f32) -> bool {
    let quiet = o.crouch_t > 0.5 && o.since_shot >= BETRAYED;
    quiet && d > CLOSE_LOOK && between >= VEIL && crops.is_some_and(|m| m.height(vec2(o.mv.pos.x, o.mv.pos.z)) >= LOW_CROP - 0.01)
}
impl Senses {
    pub fn new() -> Self { Senses { contacts: Vec::with_capacity(12), friends: vec![], last: 0.0, n: 0 } }
    pub fn get(&self, id: ActorId) -> Option<&Contact> { self.contacts.iter().find(|c| c.id == id) }
    fn entry(&mut self, id: ActorId, pos: Vec3, now: f32) -> &mut Contact {
        let k = match self.contacts.iter().position(|c| c.id == id) { Some(k) => k, None => {
            if self.contacts.len() >= 12 { let k = (0..self.contacts.len()).min_by(|a, b| self.contacts[*a].known.total_cmp(&self.contacts[*b].known)).unwrap_or(0); self.contacts.swap_remove(k); }
            self.contacts.push(Contact::new(id, pos, now)); self.contacts.len() - 1 } };
        &mut self.contacts[k]
    }
    /// Look around. `rays` counts line-of-sight tests for the budget.
    pub fn look(&mut self, sim: &Sim, me: &Actor, e: &Eyes, rays: &mut u32) { self.look_in(sim, me, e, None, &mut Rng::new(1), rays) }
    /// `look` with standing crops: `VEIL` metres of them hide a head or a body like a wall does, but moving through them shakes the tops, which gives a rough place away.
    pub fn look_in(&mut self, sim: &Sim, me: &Actor, e: &Eyes, crops: Option<&CropMap>, rng: &mut Rng, rays: &mut u32) { self.look_past(sim, me, &[], e, crops, rng, rays) }
    /// `look_in`, but those marked in `hidden` (by actor) are not noticed beyond `RUMMAGE`.
    #[allow(clippy::too_many_arguments)]
    pub fn look_past(&mut self, sim: &Sim, me: &Actor, hidden: &[bool], e: &Eyes, crops: Option<&CropMap>, rng: &mut Rng, rays: &mut u32) {
        let now = sim.time; let dt = (now - self.last).clamp(0.0, 0.6); self.last = now; self.n += 1;
        let eye = me.mv.eye(); let (yaw, pitch) = me.view(); let f = look_dir(yaw, pitch); let range = (e.range * 1.25).max(86.0) * if me.ads > 0.5 && me.gun().is_some_and(|g| g.scoped) { 1.6 } else { 1.0 };
        for o in &sim.actors {
            if o.id == me.id || !o.alive || o.mv.mode == MoveMode::Transport || self.friends.contains(&o.id) { continue }
            let c = o.center(); let v = c - eye; let d2 = v.length_squared(); if d2 > range * range { self.unseen(o.id); continue }
            let d = d2.sqrt().max(0.1); let cos = v.dot(f) / d;
            // about +-52 deg clearly, out to +-80 deg only close by
            if cos < -0.06 || (cos < 0.40 && d > 48.0) { self.unseen(o.id); continue }
            let known = self.get(o.id).is_some_and(|k| k.aware >= 1.0 && now - k.seen < 3.0);
            if !known && d > RUMMAGE && o.fire_cd <= 0.0 && hidden.get(o.id as usize).is_some_and(|h| *h) { self.unseen(o.id); continue }
            if !known && d > 70.0 && (self.n + o.id) % 2 == 0 { continue }
            let clear = |p: Vec3, rays: &mut u32| { *rays += 1; let w = p - eye; let l = w.length(); sim.phys.raycast(eye, w / l.max(1e-3), l, |_| false).map(|h| h.owner) };
            let hs = hit_shapes(o); let h = clear(hs.head, rays); let b = if h.is_some() || known { clear(c, rays) } else { None };
            // A crop of 1.4 m has to hide somebody who crouches in it. The drawn head, and so the one that can be hit, may be higher; for crops
            // alone, not for walls, he counts as ducked to 1.12 m.
            let ducked = hs.head - Vec3::Y * (hs.head.y - o.mv.pos.y - DUCKED).max(0.0) * o.crouch_t;
            let veil = |p: Vec3| crops.map_or(0.0, |m| m.depth(eye, p, |q| sim.phys.ground(q.x, q.y))); let (vh, vb) = (if h.is_none() { veil(ducked) } else { 0.0 }, if b.is_none() { veil(c) } else { 0.0 });
            let (head, body) = (h.is_none() && vh < VEIL && !sunk(o, crops, d, if b.is_none() { vb } else { VEIL }), b.is_none() && vb < VEIL); let part = if head { vh } else { vb }; let thin = (1.0 - part / VEIL * 0.7) * if part > 0.6 && o.mv.pos.distance(me.mv.pos) > 2.5 && o.mv.crouch && o.mv.vel.length() < 0.5 { 0.2 } else { 1.0 }; // easily walked past while he keeps still
            if !head && !body { self.unseen(o.id); self.shaking(sim, me, o, crops, d, dt, rng, rays); if known || self.get(o.id).is_some() { let p = match b.or(h) { Some(Owner::Piece(i)) => Some(i), _ => None }; if let Some(k) = self.contacts.iter_mut().find(|k| k.id == o.id) { k.behind = p; k.solid = h.is_some() && b.is_some() } } continue }
            let sp = o.mv.vel.length(); let firing = o.fire_cd > 0.0 && o.gun().is_some();
            let rate = 9.0 * e.notice.max(0.65) / (1.0 + (d / 55.0).powi(2)) * if sp > 1.0 { 1.4 } else { 0.7 } * if o.mv.crouch { 0.7 } else { 1.0 } * if cos > 0.62 { 1.0 } else { 0.35 } * if head && body { 1.0 } else { 0.6 } * if firing { 3.0 } else { 1.0 } * thin;
            let k = self.entry(o.id, c - Vec3::Y, now);
            k.aware = (k.aware + rate * dt.max(DT)).min(if known { 1.0 } else { 1.2 });
            if k.aware < 1.0 { continue }
            if !k.visible { k.visible = true; k.since = now; }
            k.pos = o.mv.pos; k.vel = o.mv.vel; k.crouch = o.mv.crouch; k.down = o.down.is_some(); k.air = !o.mv.grounded; k.seen = now; k.known = now; k.err = 0.0; k.head = head; k.body = body; k.behind = None; k.solid = false;
        }
        let alive = |id: ActorId| sim.actors.get(id as usize).is_some_and(|a| a.alive);
        self.contacts.retain_mut(|k| {
            if !k.visible { k.aware = (k.aware - dt * 0.12).max(0.0); k.err = (k.err + dt * 2.2).min(30.0); }
            k.dealt = (k.dealt - dt * 4.0).max(0.0);
            // knows somebody is gone if it watched, or finds out a little later
            now - k.known < 18.0 && (alive(k.id) || now - k.known < 0.8)
        });
    }
    /// Somebody hidden in a crop who moves: about one glimpse of shaking tops every 4 m, roughly where, never a clear target.
    fn shaking(&mut self, sim: &Sim, me: &Actor, o: &Actor, crops: Option<&CropMap>, d: f32, dt: f32, rng: &mut Rng, rays: &mut u32) {
        let Some(m) = crops else { return }; let q = vec2(o.mv.pos.x, o.mv.pos.z); let tall = m.height(q); let sp = o.mv.vel.length(); if tall < 0.8 || sp < 0.6 || d > 60.0 || rng.f() > sp * dt * 0.25 { return }
        let (eye, tops) = (me.mv.eye(), vec3(q.x, sim.phys.ground(q.x, q.y) + tall + 0.15, q.y)); *rays += 1; if m.depth(eye, tops, |q| sim.phys.ground(q.x, q.y)) >= VEIL || !sim.phys.line_clear(eye, tops, |_| false) { return }
        let now = sim.time; let e = 2.0 + d * 0.08; let k = self.entry(o.id, o.mv.pos, now); k.aware = (k.aware + 0.3).min(1.0); if now - k.seen < 0.8 { return }
        if e <= k.err + 1.5 || now - k.known > 3.0 { let off = rng.in_disc() * e; k.pos = o.mv.pos + vec3(off.x, 0.0, off.y); k.err = e; k.vel = Vec3::ZERO; k.behind = None; k.known = now }
    }
    fn unseen(&mut self, id: ActorId) { if let Some(k) = self.contacts.iter_mut().find(|k| k.id == id) { if k.visible { k.visible = false; k.head = false; k.body = false; } } }
    /// A sound: tells roughly where, better when close.
    pub fn hear(&mut self, n: &Noise, me: &Actor, now: f32, rng: &mut Rng) {
        let d = n.pos.distance(me.mv.pos); if d > n.radius || n.who == me.id || self.friends.contains(&n.who) { return }
        let e = d * match n.kind { NoiseKind::Shot => 0.10, NoiseKind::Step => 0.12, _ => 0.14 };
        let k = self.entry(n.who, n.pos, now);
        if n.kind == NoiseKind::Shot { k.shot = now; k.down = false }
        k.aware = (k.aware + 0.35).min(1.0);
        if k.visible || now - k.seen < 1.0 { return }
        // a fix no worse than what is already believed replaces it; otherwise only the time is refreshed
        if e <= k.err + 1.5 || now - k.known > 3.0 { let o = rng.in_disc() * e; k.pos = n.pos + vec3(o.x, 0.0, o.y); k.err = e; k.vel = Vec3::ZERO; k.behind = None; k.known = now; }
    }
    /// A mate reports an opponent. What I know myself and is newer stays.
    pub(crate) fn told(&mut self, news: &crate::mates::Sighting) {
        let stale = self.get(news.enemy).is_some_and(|k| k.visible || k.known >= news.at);
        if stale || self.friends.contains(&news.enemy) {
            return;
        }
        let k = self.entry(news.enemy, news.pos, news.at);
        k.pos = news.pos;
        k.vel = Vec3::ZERO;
        k.err = news.err.max(1.5);
        k.aware = k.aware.max(1.0);
        k.behind = None;
        k.down = false; // nobody passes on somebody who lies there
        (k.known, k.told) = (news.at, news.at);
    }
    /// Hit by somebody: the direction is obvious, the distance is a guess.
    pub fn felt(&mut self, by: &Actor, me: &Actor, now: f32, rng: &mut Rng) {
        if self.friends.contains(&by.id) { return }
        let d = by.mv.pos.distance(me.mv.pos); let k = self.entry(by.id, by.mv.pos, now); k.hurt_me = now; k.known = now; k.aware = 1.0;
        if !k.visible { let o = rng.in_disc() * d * 0.08; k.pos = by.mv.pos + vec3(o.x, 0.0, o.y); k.err = d * 0.08; k.vel = Vec3::ZERO }
    }
}
