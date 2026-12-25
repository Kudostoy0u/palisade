//! What the server says: the match, the player's own actor, the others, and things in the world.
use crate::fields::*;
use glam::*;
use pal_core::*;
use pal_sandbox::Go;
use pal_sim::{net::Inner, *};

const MODES: [MoveMode; 6] = [MoveMode::Ground, MoveMode::Transport, MoveMode::Skydive, MoveMode::Glide, MoveMode::Dead, MoveMode::Vehicle];
const ACTIONS: [ActionKind; 14] = { use ActionKind::*; [None, Fire, PumpCycle, BoltCycle, Reload, ReloadShell, Swap, Swing, Throw, Consume, PlacePiece, EditPiece, Open, Celebrate] };
const RARE: [Rarity; 5] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];
const RES: [Resource; 3] = [Resource::Wood, Resource::Brick, Resource::Metal];
const KINDS: [PieceKind; 4] = [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid];
const PHASES: [Phase; 4] = [Phase::Lobby, Phase::Transport, Phase::Playing, Phase::Over];
const _: () = assert!(ITEM_KINDS <= 64, "an item has six bits on the line");
pub(crate) fn item(c: &mut Cx, v: &mut ItemKind) { c.e(v, &ItemKind::ALL, 6) }
pub(crate) fn maybe_item(c: &mut Cx, v: &mut Option<ItemKind>) { let mut has = v.is_some(); c.b(&mut has); let mut k = v.unwrap_or(ItemKind::Pickaxe); item(c, &mut k); *v = has.then_some(k) }
pub(crate) fn rarity(c: &mut Cx, v: &mut Rarity) { c.e(v, &RARE, 3) }
pub(crate) fn res(c: &mut Cx, v: &mut Resource) { c.e(v, &RES, 2) }
pub(crate) fn kind(c: &mut Cx, v: &mut PieceKind) { c.e(v, &KINDS, 2) }
fn stack(c: &mut Cx, v: &mut Option<Stack>) {
    let mut has = v.is_some(); c.b(&mut has); let mut s = v.unwrap_or(Stack { item: ItemKind::Pickaxe, rarity: Rarity::Common, count: 0, mag: 0 });
    item(c, &mut s.item); rarity(c, &mut s.rarity); c.u(&mut s.count, 10); c.u(&mut s.mag, 8); *v = has.then_some(s);
}

/// Where supply crates stand on everybody's map, to half a metre. The server has worked out how long each mark stays;
/// nothing here says whether a crate is open.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marks { count: u32, places: [Vec2; pal_sim::MOST_MARKS] }
impl Marks {
    /// The island is 2 km across.
    const FAR: f32 = 1024.0;
    fn of(sim: &Sim) -> Marks {
        let mut marks = Marks::default();
        for (place, mark) in marks.places.iter_mut().zip(sim.supply_marks()) {
            *place = mark;
            marks.count += 1;
        }
        marks
    }
    pub fn list(&self) -> Vec<Vec2> { self.places.iter().take(self.count as usize).copied().collect() }
    fn visit(&mut self, c: &mut Cx) {
        c.u(&mut self.count, 4);
        for place in &mut self.places {
            c.q(&mut place.x, -Marks::FAR, Marks::FAR, 12);
            c.q(&mut place.y, -Marks::FAR, Marks::FAR, 12);
        }
    }
}

/// The match as everybody knows it. Times are given as ticks at which something ends, so nothing changes while time passes.
#[derive(Clone, Debug)]
pub struct Global { pub phase: Phase, pub until: u32, pub storm: Storm, pub transport: Transport, pub winner: Option<u32>, pub alive: u32, /// supply crates on everybody's map
    pub marks: Marks }
impl Default for Global { fn default() -> Self { Global { phase: Phase::Lobby, until: 0, winner: None, alive: 0, marks: Marks::default(), transport: Transport { from: Vec3::ZERO, to: Vec3::X, t: 0.0, dur: 1.0, active: false },
    storm: Storm { phase: 0, shrinking: false, timer: 0.0, center: Vec2::ZERO, radius: 0.0, next_center: Vec2::ZERO, next_radius: 0.0, dps: 0.0, active: false, from_center: Vec2::ZERO, from_radius: 0.0, coming: None } } } }
fn raw2(c: &mut Cx, v: &mut Vec2) { c.raw(&mut v.x); c.raw(&mut v.y) }
impl Fields for Global { fn visit(&mut self, c: &mut Cx) {
    c.e(&mut self.phase, &PHASES, 2); c.u(&mut self.until, 32); c.someone(&mut self.winner); c.u(&mut self.alive, 8); let t = &mut self.transport; c.b(&mut t.active); c.raw3(&mut t.from); c.raw3(&mut t.to); c.raw(&mut t.dur);
    let s = &mut self.storm; c.u(&mut s.phase, 4); c.b(&mut s.shrinking); c.b(&mut s.active); raw2(c, &mut s.next_center); c.raw(&mut s.next_radius); c.raw(&mut s.dps); raw2(c, &mut s.from_center); c.raw(&mut s.from_radius); self.marks.visit(c); } }
impl Global {
    pub fn of(s: &Sim) -> Global {
        let left = match s.phase { Phase::Lobby => s.lobby_t, Phase::Transport => s.transport.dur - s.transport.t, _ => s.storm.timer }; let mut st = s.storm; if !st.shrinking { st.from_center = st.center; st.from_radius = st.radius }
        Global { phase: s.phase, until: s.tick as u32 + (left.max(0.0) * 60.0).round() as u32, storm: st, transport: s.transport, winner: s.winner, alive: s.alive() as u32, marks: Marks::of(s) }
    }
    /// Put into a copy, as of `tick`.
    pub fn apply(&self, s: &mut Sim, tick: u64) {
        let left = (self.until as f64 - tick as f64).max(0.0) as f32 * DT; s.phase = self.phase; s.winner = self.winner; s.lobby_t = if self.phase == Phase::Lobby { left } else { 0.0 };
        let mut t = self.transport; t.t = if self.phase == Phase::Transport { t.dur - left } else { 0.0 }; s.transport = t; s.net.courier = (t.t, tick);
        let mut st = self.storm; st.timer = if matches!(self.phase, Phase::Playing | Phase::Over) { left } else { STORM_PHASES[0].wait }; let k = STORM_PHASES.get(st.phase as usize).map_or(1.0, |p| 1.0 - st.timer / p.shrink);
        if st.shrinking { st.center = st.from_center.lerp(st.next_center, k); st.radius = math::lerp(st.from_radius, st.next_radius, k) } else { st.center = st.from_center; st.radius = st.from_radius } s.storm = st;
        s.set_supply_marks(self.marks.list());
    }
}

/// Gesture, half of a pair, mate. Its time is the caller's: a body sends the tick it began at, the player's own state the exact seconds.
fn gesture(c: &mut Cx, v: &mut Option<Performing>) {
    let mut e = v.map_or(0, |p| p.pose.emote as u32 + 1); c.u(&mut e, 8);
    let mut p = v.unwrap_or(Performing { pose: EmotePose { emote: Emote::ALL[0], t: 0.0, second: false }, yaw: 0.0, mate: None });
    c.b(&mut p.pose.second); c.someone(&mut p.mate); c.raw(&mut p.yaw); p.yaw = math::wrap_angle(p.yaw);
    *v = e.checked_sub(1).and_then(|k| Emote::ALL.get(k as usize)).map(|&emote| Performing { pose: EmotePose { emote, ..p.pose }, ..p });
}

/// Down, and whom he helps up, as others see it. Who brought him down and when stays with the server.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Low { pub down: bool, pub left: f32, pub helped: f32, pub times: u8, pub mate: Option<u32>, pub done: f32, /// where he kneels, exact: the keys steer him there on both sides. Only his own client is told
    pub at: Vec3 }
impl Low {
    fn visit(&mut self, c: &mut Cx) {
        c.b(&mut self.down); c.q(&mut self.left, 0.0, LAST_STRENGTH, 7); c.q(&mut self.helped, 0.0, 1.0, 7); c.u8(&mut self.times, 3); c.someone(&mut self.mate); c.q(&mut self.done, 0.0, REVIVE_SECS, 8);
    }
    fn of(a: &Actor) -> Low {
        let (d, h) = (a.down, a.helps);
        Low { down: d.is_some(), left: d.map_or(0.0, |d| d.left), helped: d.map_or(0.0, |d| d.helped), times: a.downs.min(7) as u8, mate: h.map(|h| h.mate), done: h.map_or(0.0, |h| h.t), at: h.map_or(Vec3::ZERO, |h| h.at) }
    }
    fn apply(&self, a: &mut Actor) {
        let was = a.down.unwrap_or(Down { left: 0.0, since: 0.0, by: None, item: None, helped: 0.0 });
        a.down = self.down.then_some(Down { left: self.left, helped: self.helped, ..was });
        a.downs = self.times as u32; a.helps = self.mate.map(|mate| Help { mate, t: self.done, at: self.at });
    }
    /// Both change what the keys of a player do; how far time has run is only told.
    fn same(&self, o: &Low) -> bool { self.down == o.down && (self.helped > 0.0) == (o.helped > 0.0) && self.mate == o.mate }
}

/// How one mate is; no number: no such mate, or he is out.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mate { pub id: Option<u32>, pub health: f32, pub shield: f32 }
impl Mate {
    fn visit(&mut self, c: &mut Cx) {
        c.someone(&mut self.id);
        c.q(&mut self.health, 0.0, 127.0, 7); // whole numbers
        c.q(&mut self.shield, 0.0, 127.0, 7);
    }
    /// The first three mates of `me` who are still in the match.
    pub fn all_of(sim: &Sim, me: u32) -> [Mate; 3] {
        let mut mates = sim.actors.iter().filter(|a| a.alive && a.id != me && sim.mates(a.id, me));
        std::array::from_fn(|_| mates.next().map_or(Mate::default(), |a| Mate { id: Some(a.id), health: a.health, shield: a.shield }))
    }
    /// Into a player's copy.
    pub fn tell(&self, sim: &mut Sim) {
        let Some(a) = self.id.and_then(|id| sim.actors.get_mut(id as usize)) else { return };
        (a.health, a.shield) = (self.health, self.shield);
    }
}

/// Longer slides look the same as this one, seconds.
const SLIDE_MOST: f32 = 6.0;
/// Somebody else, as far as others can see them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Body { pub pos: Vec3, pub yaw: f32, pub pitch: f32, pub vel: Vec3, pub mode: MoveMode, pub grounded: bool, pub crouch: bool, pub sprint: bool, pub swimming: bool, pub crouch_t: f32, pub ads: f32, pub action: ActionKind, pub seq: u8, /// tick at which the action began (12 bits) and how long it takes
    pub began: u16, pub dur: f32, pub held: Option<Held>, pub build: bool, pub edit: bool, /// seconds into a sprint slide, 0 = none
    pub slide: f32, /// what gesture he performs, and at which tick it began (16 bits); its `pose.t` is not used
    pub gesture: Option<Performing>, pub gesture_from: u16, pub low: Low }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held { pub item: ItemKind, pub rarity: Rarity }
impl Fields for Body { fn visit(&mut self, c: &mut Cx) {
    c.pos(&mut self.pos); c.angle(&mut self.yaw, 11); c.q(&mut self.pitch, -1.6, 1.6, 9); c.q(&mut self.vel.x, -64.0, 64.0, 10); c.q(&mut self.vel.y, -64.0, 64.0, 10); c.q(&mut self.vel.z, -64.0, 64.0, 10);
    c.e(&mut self.mode, &MODES, 3); c.b(&mut self.grounded); c.b(&mut self.crouch); c.b(&mut self.sprint); c.b(&mut self.swimming); c.q(&mut self.crouch_t, 0.0, 1.0, 4); c.q(&mut self.ads, 0.0, 1.0, 3);
    c.e(&mut self.action, &ACTIONS, 4); c.u8(&mut self.seq, 8); c.u16(&mut self.began, 12); c.q(&mut self.dur, 0.0, 12.7875, 10);
    let mut has = self.held.is_some(); c.b(&mut has); let mut h = self.held.unwrap_or(Held { item: ItemKind::Pickaxe, rarity: Rarity::Common }); item(c, &mut h.item); rarity(c, &mut h.rarity); self.held = has.then_some(h); c.b(&mut self.build); c.b(&mut self.edit);
    let mut slides = self.slide > 0.0; c.b(&mut slides); c.q(&mut self.slide, 0.0, SLIDE_MOST, 6); self.slide = if slides { self.slide.max(DT) } else { 0.0 }; gesture(c, &mut self.gesture); c.u16(&mut self.gesture_from, 16); self.low.visit(c); } }
impl Body {
    pub fn of(a: &Actor, tick: u64) -> Body {
        let (yaw, pitch) = a.view(); let m = &a.mv; let act = a.action.kind != ActionKind::None;
        Body { pos: m.pos, yaw, pitch, vel: m.vel, mode: m.mode, grounded: m.grounded, crouch: m.crouch, sprint: m.sprinting, swimming: m.swimming, crouch_t: a.crouch_t, ads: a.ads, action: a.action.kind, seq: a.action.seq as u8,
            began: if act { (tick as i64 - (a.action.t * 60.0).round() as i64) as u16 & 4095 } else { 0 }, dur: if act { a.action.dur } else { 0.0 }, held: a.held().map(|item| Held { item, rarity: a.held_stack().map_or(Rarity::Common, |s| s.rarity) }), build: a.build_piece.is_some(), edit: a.edit.is_some(), slide: m.slide,
            gesture: a.gesture.now.map(|p| Performing { pose: EmotePose { t: 0.0, ..p.pose }, ..p }), gesture_from: a.gesture.now.map_or(0, |p| (tick as i64 - (p.pose.t * 60.0).round() as i64) as u16), low: Low::of(a) }
    }
    /// Between two moments. Everything that is not a number comes from the earlier one until the later one is reached.
    pub fn mix(a: &Body, b: &Body, k: f32) -> Body {
        let far = a.pos.distance_squared(b.pos) > 400.0; let s = if k >= 1.0 || far && k > 0.5 { b } else { a }; if far { return *s }
        Body { pos: a.pos.lerp(b.pos, k), vel: a.vel.lerp(b.vel, k), yaw: a.yaw + math::wrap_angle(b.yaw - a.yaw) * k, pitch: math::lerp(a.pitch, b.pitch, k), crouch_t: math::lerp(a.crouch_t, b.crouch_t, k), ads: math::lerp(a.ads, b.ads, k), slide: if a.slide > 0.0 && b.slide >= a.slide { math::lerp(a.slide, b.slide, k) } else { s.slide }, ..*s }
    }
    pub fn apply(&self, a: &mut Actor, tick: f64) {
        let turn = math::wrap_angle(self.yaw - a.mv.yaw); a.yaw_rate += (turn / DT - a.yaw_rate) * 0.3; let fell = !a.mv.grounded && self.grounded; a.land_impact = if fell { -a.mv.vel.y.min(0.0) } else { 0.0 };
        a.mv.air_time = if self.grounded { 0.0 } else { a.mv.air_time + DT }; a.mv.pos = self.pos; a.mv.yaw = self.yaw; a.mv.pitch = self.pitch; a.recoil = Vec2::ZERO; a.mv.vel = self.vel; a.mv.mode = self.mode; a.mv.grounded = self.grounded; a.mv.crouch = self.crouch;
        a.mv.sprinting = self.sprint; a.mv.swimming = self.swimming; a.mv.slide = self.slide;
        let since = (tick as i64 - self.gesture_from as i64).rem_euclid(1 << 16); let since = if since > 60_000 { 0 } else { since };
        a.gesture.told(self.gesture.map(|p| Performing { pose: EmotePose { t: since as f32 * DT, ..p.pose }, ..p }), self.yaw); a.gesture.leave(); self.low.apply(a);
        a.crouch_t = self.crouch_t; a.ads = self.ads; if self.grounded { a.mv.ground_nrm = Vec3::Y }
        let since = (tick as i64 - self.began as i64).rem_euclid(4096); let since = if since > 3000 { 0 } else { since }; // began a moment after the one being shown
        a.action = Action { kind: self.action, t: (since as f32 * DT).min(self.dur), dur: self.dur, seq: if self.seq as u32 == a.action.seq & 255 { a.action.seq } else { a.action.seq.wrapping_add((self.seq.wrapping_sub(a.action.seq as u8)) as u32) } };
        a.slots = [None; 5]; a.selected = match self.held { Some(h) if h.item != ItemKind::Pickaxe => { a.slots[0] = Some(Stack::new(h.item, h.rarity, 1)); 1 } Some(_) => 0, None => 1 };
        a.build_piece = self.build.then_some(PieceKind::Wall); a.edit = self.edit.then(|| EditSession { piece: 0, mask: 0, drag: None, hover: None });
    }
}

/// The player's own actor, exact where the rules compute with it.
#[derive(Clone, Debug, Default)]
pub struct Own { pub alive: bool, pub pos: Vec3, pub vel: Vec3, pub mode: MoveMode, pub grounded: bool, pub crouch: bool, pub sprint: bool, pub swimming: bool, pub auto_crouch: bool, pub air_time: f32, pub fall_from: f32, pub coyote: f32, pub jump_buf: f32, pub crouch_t: f32, pub ads: f32,
    pub health: f32, pub shield: f32, pub slots: [Option<Stack>; 5], pub ammo: [u32; 5], pub res: [u32; 3], pub selected: u8, pub action: ActionKind, pub act_t: f32, pub act_dur: f32, pub act_seq: u32, pub bloom: f32, pub recoil: Vec2,
    pub build_piece: Option<PieceKind>, pub build_rot: u8, pub build_mat: Option<Resource>, /// the piece being edited, by the server's number, and the chosen cells
    pub edit: Option<(u32, u16)>, pub drag: u8, pub inner: Inner, pub ext_speed: f32, /// `MoveState::slide`, `slide_rest`, `slide_buf`, `slide_air`
    pub slide: [f32; 4], /// free fall and glider
    pub air: pal_move::AirState,
    pub gesture: Option<Performing>, pub low: Low, /// rides on a cargo line, the grappler, throws; `Own::of` leaves it empty, the caller asks the sandbox
    pub go: Go,
    /// how his mates are, for the display; `Own::of` leaves it empty as well. Rivals' health is never sent
    pub mates: [Mate; 3],
    // from here on: only told, never predicted
    /// what stands in front of the shield without building
    pub buffer: f32,
    pub place: u32, pub kills: u32, pub shots: u32, pub hits: u32, pub damage: f32, pub in_storm: bool, pub hit_by: Option<u32>, pub hurt_age: u32, pub weak: Option<(u32, Vec3)>, pub use_kind: u8, pub use_id: u32, pub use_t: f32 }
impl Fields for Own { fn visit(&mut self, c: &mut Cx) {
    c.raw3(&mut self.pos); c.raw3(&mut self.vel); c.raw(&mut self.air_time); c.raw(&mut self.fall_from); c.raw(&mut self.coyote); c.raw(&mut self.jump_buf); c.raw(&mut self.crouch_t); c.raw(&mut self.ads);
    c.b(&mut self.alive); c.e(&mut self.mode, &MODES, 3); c.b(&mut self.grounded); c.b(&mut self.crouch); c.b(&mut self.sprint); c.b(&mut self.swimming); c.b(&mut self.auto_crouch); c.raw(&mut self.health); c.raw(&mut self.shield); c.u8(&mut self.selected, 3);
    for s in &mut self.slots { stack(c, s) } for n in &mut self.ammo { c.u(n, 10) } for n in &mut self.res { c.u(n, 10) }
    c.e(&mut self.action, &ACTIONS, 4); c.u(&mut self.act_seq, 32); c.raw(&mut self.act_dur); c.raw(&mut self.act_t); c.raw(&mut self.bloom); c.raw(&mut self.recoil.x); c.raw(&mut self.recoil.y);
    c.e(&mut self.build_piece, &crate::input::PIECES, 3); c.u8(&mut self.build_rot, 2); let mut m = self.build_mat.unwrap_or(Resource::Wood); res(c, &mut m); self.build_mat = Some(m);
    let mut has = self.edit.is_some(); c.b(&mut has); let mut e = self.edit.unwrap_or((0, 0)); c.u(&mut e.0, 32); c.u16(&mut e.1, 9); self.edit = has.then_some(e); c.u8(&mut self.drag, 2);
    let n = &mut self.inner; for f in &mut n.slot_cd { c.raw(f) } c.raw(&mut n.fire_buf); c.raw(&mut n.press_t); c.raw(&mut n.place_cd); c.raw(&mut n.rest_t);
    for b in [&mut n.fire_lock, &mut n.reload_want, &mut n.swing_done, &mut n.thrown, &mut n.stowed, &mut n.healing] { c.b(b) } c.u8(&mut n.last_slot, 3); c.raw(&mut n.spin); c.u(&mut n.burst, 4); c.b(&mut n.soft_landing); maybe_item(c, &mut n.spin_item); c.raw(&mut self.ext_speed); for t in &mut self.slide { c.raw(t) }
    let a = &mut self.air; c.raw3(&mut a.acc); for t in [&mut a.turn, &mut a.open, &mut a.kick, &mut a.flare, &mut a.stuck] { c.raw(t) }
    gesture(c, &mut self.gesture); let mut t = self.gesture.map_or(0.0, |p| p.pose.t); c.raw(&mut t); if let Some(p) = &mut self.gesture { p.pose.t = t } self.low.visit(c); c.raw3(&mut self.low.at);
    let mut n = self.go.pack(); for v in &mut n { c.raw(v) } if matches!(c, Cx::Get(..)) { self.go = Go::unpack(&n) }
    for m in &mut self.mates { m.visit(c) }
    c.raw(&mut self.buffer); c.u(&mut self.place, 8); c.u(&mut self.kills, 8); c.u(&mut self.shots, 16); c.u(&mut self.hits, 16); c.raw(&mut self.damage); c.b(&mut self.in_storm); c.someone(&mut self.hit_by); c.u(&mut self.hurt_age, 9);
    let mut has = self.weak.is_some(); c.b(&mut has); let mut w = self.weak.unwrap_or((0, Vec3::ZERO)); c.u(&mut w.0, 24); c.pos(&mut w.1); self.weak = has.then_some(w); c.u8(&mut self.use_kind, 3); c.u(&mut self.use_id, 32); c.q(&mut self.use_t, 0.0, 1.0, 7); } }
/// Timers that ran out long ago all mean the same; sending that they grow would cost as much as a position.
fn old(v: f32, lo: f32) -> f32 { v.max(lo) }
impl Own {
    /// `piece` gives the server's number of a piece (the server itself passes it through).
    pub fn of(a: &Actor, tick: u64, piece: impl Fn(u32) -> u32) -> Own {
        let m = &a.mv; let mut inner = a.inner(); inner.fire_buf = old(inner.fire_buf, 0.0); inner.place_cd = old(inner.place_cd, 0.0); inner.rest_t = inner.rest_t.min(1.0); inner.press_t = inner.press_t.min(1.0); for c in &mut inner.slot_cd { if *c < -1.5 * DT { *c = -DT } }
        let drag = a.edit.as_ref().map_or(0, |e| match e.drag { None => 0, Some(false) => 1, Some(true) => 2 }); let act = a.action.kind != ActionKind::None;
        let (use_kind, use_id) = match a.interact { None => (0, 0), Some(Interact::Pickup(i)) => (1, i), Some(Interact::Chest(i)) => (2, i), Some(Interact::Supply(i)) => (3, i), Some(Interact::Other(t)) => (4 + t.owner as u8 % 4, t.id) };
        Own { alive: a.alive, pos: m.pos, vel: m.vel, mode: m.mode, grounded: m.grounded, crouch: m.crouch, sprint: m.sprinting, swimming: m.swimming, auto_crouch: m.auto_crouch, air_time: m.air_time, fall_from: m.fall_from, coyote: old(m.coyote, 0.0), jump_buf: old(m.jump_buf, 0.0), crouch_t: a.crouch_t, ads: a.ads,
            health: a.health, shield: a.shield, slots: a.slots, ammo: a.ammo, res: a.res, selected: a.selected, action: a.action.kind, act_t: if act { a.action.t } else { 0.0 }, act_dur: if act { a.action.dur } else { 0.0 }, act_seq: a.action.seq, bloom: a.bloom, recoil: a.recoil, build_piece: a.build_piece, build_rot: a.build_rot,
            build_mat: Some(a.build_mat), edit: a.edit.as_ref().map(|e| (piece(e.piece), e.mask)), drag, inner, ext_speed: a.ext_speed, slide: [m.slide, m.slide_rest, m.slide_buf, m.slide_air], air: m.air, gesture: a.gesture.now, low: Low::of(a), go: Go::default(), mates: Default::default(), buffer: a.buffer, place: a.place, kills: a.kills, shots: a.shots, hits: a.hits, damage: a.damage_dealt, in_storm: a.in_storm, hit_by: a.last_hit_by,
            hurt_age: ((tick as f32 * DT - a.last_damage_time) * 60.0).clamp(0.0, 511.0) as u32, weak: a.weak_point, use_kind, use_id, use_t: a.interact_t }
    }
    /// Would the client have gone on the same way? Rounding differs between processors, so numbers may differ a little.
    pub fn agrees(&self, o: &Own) -> bool { self.differs(o).is_none() }
    /// What does not agree, for tests and logs.
    pub fn differs(&self, o: &Own) -> Option<&'static str> {
        let n = |a: f32, b: f32, e: f32| (a - b).abs() <= e; let st = |a: &Option<Stack>, b: &Option<Stack>| match (a, b) { (None, None) => true, (Some(a), Some(b)) => a.item == b.item && a.rarity == b.rarity && a.count == b.count && a.mag == b.mag, _ => false };
        if self.alive != o.alive { return Some("alive") } let seated = self.mode == MoveMode::Vehicle && o.mode == self.mode; // then the vehicle says where he is, and it is shown a moment late
        if !seated && self.pos.distance_squared(o.pos) > 4e-4 { return Some("position") } if !seated && self.vel.distance_squared(o.vel) > 0.01 { return Some("speed") }
        if self.mode != o.mode || self.grounded != o.grounded || self.crouch != o.crouch || self.swimming != o.swimming || self.auto_crouch != o.auto_crouch { return Some("stance") }
        if !seated && !n(self.fall_from, o.fall_from, 0.05) || !n(self.crouch_t, o.crouch_t, 0.01) || !n(self.ads, o.ads, 0.01) || !n(self.coyote, o.coyote, 0.005) || !n(self.jump_buf, o.jump_buf, 0.005) { return Some("stance timers") }
        if (self.slide[0] > 0.0) != (o.slide[0] > 0.0) || !self.slide.iter().zip(&o.slide).all(|(a, b)| n(*a, *b, 0.005)) { return Some("slide") }
        let (a, b) = (&self.air, &o.air); if a.acc.distance_squared(b.acc) > 0.01 || !n(a.turn, b.turn, 2e-3) || !n(a.kick, b.kick, 0.02) || ![(a.open, b.open), (a.flare, b.flare), (a.stuck, b.stuck)].iter().all(|(a, b)| n(*a, *b, 0.005)) { return Some("flight") }
        let same = match (&self.gesture, &o.gesture) { (None, None) => true, (Some(a), Some(b)) => a.pose.emote == b.pose.emote && a.pose.second == b.pose.second && a.mate == b.mate && n(a.pose.t, b.pose.t, 0.005) && math::wrap_angle(a.yaw - b.yaw).abs() < 0.01, _ => false }; if !same { return Some("gesture") } if !self.low.same(&o.low) { return Some("down") }
        if !n(self.health, o.health, 0.01) || !n(self.shield, o.shield, 0.01) { return Some("health") } if self.selected != o.selected || !self.slots.iter().zip(&o.slots).all(|(a, b)| st(a, b)) { return Some("slots") } if self.ammo != o.ammo || self.res != o.res { return Some("ammunition or material") }
        if self.action != o.action || !n(self.act_t, o.act_t, 0.005) || !n(self.act_dur, o.act_dur, 0.005) || self.act_seq != o.act_seq { return Some("action") } if !n(self.bloom, o.bloom, 1e-3) || self.recoil.distance(o.recoil) > 1e-4 { return Some("recoil") }
        if self.build_piece != o.build_piece || self.build_rot != o.build_rot || self.build_mat != o.build_mat || self.edit != o.edit || self.drag != o.drag { return Some("building") }
        let (a, b) = (&self.inner, &o.inner); if !a.slot_cd.iter().zip(&b.slot_cd).all(|(a, b)| n(*a, *b, 0.005)) || !n(a.fire_buf, b.fire_buf, 0.005) || !n(a.place_cd, b.place_cd, 0.005) || !n(a.press_t, b.press_t, 0.005) || !n(a.rest_t, b.rest_t, 0.005) || !n(a.spin, b.spin, 0.005) { return Some("weapon timers") }
        if a.fire_lock != b.fire_lock || a.reload_want != b.reload_want || a.swing_done != b.swing_done || a.thrown != b.thrown || a.stowed != b.stowed || a.healing != b.healing || a.last_slot != b.last_slot || a.spin_item != b.spin_item || a.burst != b.burst || a.soft_landing != b.soft_landing { return Some("weapon state") } if !n(self.ext_speed, o.ext_speed, 1e-3) { return Some("outside effects") } if !self.go.near(&o.go) { return Some("line, hook or throw") } None
    }
    /// Over a saved copy of the actor at that tick, which supplies whatever is not sent.
    pub fn apply(&self, a: &mut Actor, piece: impl Fn(u32) -> Option<u32>) {
        let m = &mut a.mv; m.pos = self.pos; m.vel = self.vel; m.mode = self.mode; m.grounded = self.grounded; m.crouch = self.crouch; m.sprinting = self.sprint; m.swimming = self.swimming; m.auto_crouch = self.auto_crouch; m.air_time = self.air_time; m.fall_from = self.fall_from; m.coyote = self.coyote; m.jump_buf = self.jump_buf; [m.slide, m.slide_rest, m.slide_buf, m.slide_air] = self.slide; m.air = self.air; let view = m.yaw; if a.gesture.now != self.gesture { a.gesture.told(self.gesture, view) }
        a.alive = self.alive; a.crouch_t = self.crouch_t; a.ads = self.ads; a.health = self.health; a.shield = self.shield; a.slots = self.slots; a.ammo = self.ammo; a.res = self.res; a.selected = self.selected.min(5); a.action = Action { kind: self.action, t: self.act_t, dur: self.act_dur, seq: self.act_seq }; a.bloom = self.bloom; a.recoil = self.recoil;
        a.build_piece = self.build_piece; a.build_rot = self.build_rot; a.build_mat = self.build_mat.unwrap_or(Resource::Wood); a.ext_speed = self.ext_speed; a.shots = self.shots; a.set_inner(&self.inner); self.low.apply(a);
        a.edit = self.edit.and_then(|(p, mask)| { let hover = a.edit.as_ref().and_then(|e| e.hover); Some(EditSession { piece: piece(p)?, mask, drag: match self.drag { 1 => Some(false), 2 => Some(true), _ => None }, hover }) }); if self.build_piece.is_none() { a.placement = None }
    }
    /// What only the server knows, straight into the present.
    pub fn tell(&self, a: &mut Actor, tick: u64) {
        self.low.apply(a); a.buffer = self.buffer; a.place = self.place; a.kills = self.kills; a.hits = self.hits; a.damage_dealt = self.damage; a.in_storm = self.in_storm; a.last_hit_by = self.hit_by; a.weak_point = self.weak; a.interact_t = self.use_t; if self.hurt_age < 511 { a.last_damage_time = (tick as f32 - self.hurt_age as f32) * DT }
        a.interact = match self.use_kind { 1 => Some(Interact::Pickup(self.use_id)), 2 => Some(Interact::Chest(self.use_id)), 3 => Some(Interact::Supply(self.use_id)), k if k >= 4 => Some(Interact::Other(UseTarget { owner: [UseOwner::Sim, UseOwner::Sandbox, UseOwner::Living, UseOwner::Vehicle][(k & 3) as usize], id: self.use_id })), _ => None };
    }
}
