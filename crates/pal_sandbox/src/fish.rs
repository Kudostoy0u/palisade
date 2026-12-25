//! Fishing: rods stand in racks by the water, ripples mark the good spots. Hold fire to wind up, release to cast. Small tugs are no bite; when the float
//! goes under there is a moment to strike. Then the line has a strain: holding fire winds in and strains it, a pulling fish strains it more, letting go
//! eases it. Too much and it snaps, too little for too long and the fish is off. Everything costs time and stands you at an open shore: that is the price.
use crate::*;
use pal_core::{phys::*, sandbox::*};
use ItemKind::*;
#[allow(unused_imports)]
use kinds::*;

/// `UseTarget::id` of rack 0; lines have the ids below.
pub const RACK: u32 = 1 << 25;
const RACKS: u32 = SANDBOX_PROP + (4 << 16);
/// Longest line, metres on the ground from the angler.
pub const REACH: f32 = 16.0;
const FALL: f32 = 14.0;
const WIND: f32 = 0.9;
/// Time to strike once the float has gone under.
pub const STRIKE: f32 = 0.9;
const LAND: f32 = 0.55; const SHOW: f32 = 1.4;
/// A lure this close to the middle of ripples is in them.
pub const NEAR: f32 = 2.6;
/// Catches in a spot, and how long it rests after them.
pub const STOCK: u8 = 3;
const REST: f32 = 75.0;
pub const RODS: u8 = 2;

/// `pull` = how hard it strains the line, `secs` of clean winding to bring it in, weights in open water and in ripples.
pub struct Species { pub item: ItemKind, pub pull: f32, pub secs: f32, pub open: f32, pub ripple: f32 }
pub const SPECIES: [Species; 7] = [
    Species { item: FishSprat, pull: 0.0, secs: 1.4, open: 42.0, ripple: 18.0 }, Species { item: FishDab, pull: 0.25, secs: 1.7, open: 24.0, ripple: 20.0 }, Species { item: FishBream, pull: 0.7, secs: 2.4, open: 10.0, ripple: 18.0 },
    Species { item: FishBrass, pull: 0.6, secs: 2.1, open: 9.0, ripple: 16.0 }, Species { item: FishWireling, pull: 0.9, secs: 2.0, open: 4.0, ripple: 7.0 }, Species { item: FishChar, pull: 1.0, secs: 2.5, open: 4.0, ripple: 7.0 },
    Species { item: FishPerch, pull: 0.5, secs: 2.2, open: 3.0, ripple: 6.0 }];
/// Hooked gear: weight against the fish above.
const GEAR: [f32; 2] = [4.0, 8.0];
/// Seconds a fish effect lasts.
#[allow(unreachable_patterns, non_upper_case_globals)]
pub fn effect(k: ItemKind) -> Option<(usize, f32)> { match k { FishWireling => Some((0, 10.0)), FishChar => Some((1, 20.0)), FishPerch => Some((2, 12.0)), _ => None } }
const EFFECTS: [ItemKind; 3] = [FishWireling, FishChar, FishPerch];
/// How far a Glass Perch shows lockers.
pub const SIGHT: f32 = 40.0;

/// One angler. `pos` = the lure; `at` = where the float settled; `bite` and `nibs` = when things happen in this wait.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cast { pub stage: FishStage, pub t: f32, pub power: f32, pub pos: Vec3, vel: Vec3, at: Vec3, bite: f32, nibs: [f32; 2], tries: u8, pub spot: Option<u16>, /// index into SPECIES, 255 = gear
    kind: u8, item: Option<(ItemKind, Rarity, u32)>, pub strain: f32, pub done: f32, slack: f32, /// seconds to the next hard pull, below 0 while it pulls
    pull: f32 }
impl Cast { pub fn pulling(&self) -> bool { self.stage == FishStage::Reel && self.pull < 0.0 }
    /// Another machine's angler, from what the server says.
    pub(crate) fn heard(stage: FishStage, pos: Vec3, vel: Vec3, t: f32, item: Option<ItemKind>) -> Cast { Cast { stage, t, power: 0.0, pos, vel, at: pos, bite: f32::MAX, nibs: [f32::MAX; 2], tries: 0, spot: None, kind: 0, item: item.map(|k| (k, Rarity::Common, 1)), strain: 0.0, done: 0.0, slack: 0.0, pull: 0.0 } }
    /// (the lure, or where it left the water; its speed)
    pub(crate) fn tell(&self) -> (Vec3, Vec3) { (if self.stage == FishStage::Land { self.at } else { self.pos }, self.vel) }
    /// Where a lure on its way in should be by now; it glides there.
    pub(crate) fn lead(&mut self, to: Vec3) { self.at = to }
    pub(crate) fn hear(&mut self, strain: f32, done: f32, pulls: bool) { self.strain = strain; self.done = done; self.pull = if pulls { -0.1 } else { 0.1 } }
    /// One tick for the eye alone: no luck, no catch.
    pub(crate) fn coast(&mut self, sim: &Sim, a: &Actor) {
        self.t += DT; match self.stage { FishStage::Charge => { self.power = saturate(self.t / WIND); self.pos = rod_tip(&a.mv, a.mv.yaw) } FishStage::Show => self.pos = a.mv.pos + Vec3::Y * 1.6,
            FishStage::Fly => { let (p, end) = fly(sim, self.at, self.pos, &mut self.vel); self.pos = p; if end.is_some() { self.vel = Vec3::ZERO; self.stage = FishStage::Wait; self.t = 0.0 } }
            FishStage::Land => { let t = saturate(self.t / LAND); self.pos = arc(self.at, a.mv.pos, t) } FishStage::Reel => self.pos = self.pos.lerp(self.at, 0.2), _ => {} }
    } }
/// A hand of water at least, enough for a fish to swim in.
fn afloat(sim: &Sim, p: Vec2) -> bool { sim.water_level(p.x, p.y).is_some_and(|l| l - sim.phys.ground(p.x, p.y) > 0.3) }
/// The way of a catch from the water into the hand.
fn arc(from: Vec3, feet: Vec3, t: f32) -> Vec3 { from.lerp(feet + Vec3::Y * 1.2, t) + Vec3::Y * 4.0 * 1.1 * t * (1.0 - t) }
#[derive(Clone, Copy, Debug)]
pub struct Ripple { pub pos: Vec3, pub left: u8, rest: f32 }
impl Ripple { pub(crate) fn rest(&self) -> f32 { self.rest } pub(crate) fn hear(&mut self, left: u8, rest: f32) { self.left = left.min(STOCK); self.rest = rest.clamp(0.0, REST) } }
#[derive(Clone, Copy, Debug)]
pub struct Rack { pub pos: Vec3, pub yaw: f32, pub left: u8 }

pub struct Fishing { pub spots: Vec<Ripple>, pub racks: Vec<Rack>, /// fish landed, for tuning
    pub landed: u32 }
impl Fishing {
    pub fn new(sim: &mut Sim, spots: &[Vec3], racks: &[(Vec3, f32)]) -> Fishing {
        for (k, r) in racks.iter().enumerate() { sim.phys.add_all(&rack_shapes(), r.0, Quat::from_rotation_y(r.1), 1.0, Owner::Prop(RACKS + k as u32)); }
        kinds::begin(sim);
        Fishing { spots: spots.iter().map(|p| Ripple { pos: *p, left: STOCK, rest: 0.0 }).collect(), racks: racks.iter().map(|r| Rack { pos: r.0, yaw: r.1, left: RODS }).collect(), landed: 0 }
    }
    pub(crate) fn offers(&self, a: &Actor, out: &mut Vec<UseOffer>) {
        for (k, r) in self.racks.iter().enumerate() { if r.left == 0 || r.pos.distance_squared(a.mv.pos) > 9.0 { continue } let has = a.slots.iter().flatten().any(|s| s.item == TideRod);
            out.push(UseOffer { target: UseTarget { owner: UseOwner::Sandbox, id: RACK + k as u32 }, pos: r.pos + Vec3::Y * 1.0, reach: USE_REACH, bias: 0.0, hold: 0.0, title: "Tide rod", verb: if has { "You have one" } else { "Take" }, rarity: None, enabled: !has }) }
    }
    pub fn step(&mut self) { for s in &mut self.spots { if s.left == 0 { s.rest -= DT; if s.rest <= 0.0 { s.left = STOCK } } } }
    /// The spot a lure at `p` lies in.
    pub fn spot(&self, p: Vec3) -> Option<u16> { self.spots.iter().position(|s| s.left > 0 && (s.pos.y - p.y).abs() < 1.0 && xz(s.pos).distance_squared(xz(p)) < NEAR * NEAR).map(|k| k as u16) }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for s in &self.spots { u(s.left as u64 | (s.rest.to_bits() as u64) << 8) } for r in &self.racks { u(r.left as u64) } u(self.landed as u64) }
}
pub fn rack_shapes() -> [Shape; 1] { [Shape::boxy(vec3(0.0, 0.6, 0.0), vec3(1.5, 1.2, 0.4))] }

/// About where the tip of a held rod is, until the app says better (`Sandbox::set_tip`).
pub fn rod_tip(m: &pal_move::MoveState, yaw: f32) -> Vec3 { m.pos + Vec3::Y * 2.05 + yaw_dir(yaw) * 1.35 + yaw_right(yaw) * 0.25 }
/// Speed of the lure as it leaves the rod.
pub fn launch(yaw: f32, pitch: f32, power: f32) -> Vec3 { let p = (pitch + 0.5).clamp(-0.2, 1.0); let v = 4.5 + 7.5 * power; (yaw_dir(yaw) * p.cos() + Vec3::Y * p.sin()) * v }
/// Which gear hangs on the hook.
fn gear(rng: &mut Rng, rich: bool) -> Stack {
    let r = if rng.chance(if rich { 0.4 } else { 0.2 }) { Rarity::Rare } else { Rarity::Uncommon };
    match rng.weighted(&[24.0, 20.0, 16.0, 14.0, 26.0]) { 0 => Stack::new(Pistol, r, 1), 1 => Stack::new(Smg, r, 1), 2 => Stack::new(PumpShotgun, r, 1), 3 => Stack::new(AssaultRifle, r, 1), _ => Stack::new(ShieldSmall, Rarity::Uncommon, 2) }
}
/// What is drawn for a thing on the hook.
fn caught(k: ItemKind) -> usize { SPECIES.iter().position(|q| q.item == k).map(|i| models::ROD + 1 + i).or_else(|| models::NAMES.iter().position(|n| *n == k.mesh_name())).unwrap_or(models::LURE) }
/// There is room without anything being thrown out.
fn fits(a: &Actor, s: &Stack) -> bool { a.slots.iter().any(|q| q.map_or(true, |q| q.item == s.item && q.rarity == s.rarity && q.count + s.count <= stack_max(s.item))) }

/// Where a lure flying from `p` with `v` comes down: (place, in water deep enough). `path` sees every step.
pub fn flight(sim: &Sim, mut p: Vec3, mut v: Vec3, mut path: impl FnMut(Vec3)) -> (Vec3, bool) {
    let from = p; for _ in 0..240 { let (q, end) = fly(sim, from, p, &mut v); path(q); p = q; if let Some(w) = end { return (p, w) } } (p, false)
}
/// One tick of the lure. `Some(water)` when it is down.
fn fly(sim: &Sim, from: Vec3, p: Vec3, v: &mut Vec3) -> (Vec3, Option<bool>) {
    v.y -= FALL * DT; if xz(p - from).length() > REACH - 1.4 { v.x *= 0.8; v.z *= 0.8 } let q = p + *v * DT; let d = q - p; let l = d.length().max(1e-4);
    if let Some(h) = sim.phys.raycast(p, d / l, l, |_| false) { if sim.water_level(h.pos.x, h.pos.z).map_or(true, |w| h.pos.y > w) { return (h.pos + h.nrm * 0.04, Some(false)) } }
    if let Some(w) = sim.water_level(q.x, q.z) { if q.y <= w { return (vec3(q.x, w, q.z), Some(w - sim.phys.ground(q.x, q.z) > 0.3)) } }
    if q.y < sim.phys.ground(q.x, q.z) - 1.0 { return (q, Some(false)) } (q, None)
}

impl Sandbox {
    /// A rod in the hand and nothing else going on: may the wind-up begin?
    pub(crate) fn can_cast(a: &Actor) -> bool { kinds::LIVE && a.held() == Some(TideRod) && !a.mv.swimming && a.action.kind == ActionKind::None && a.build_piece.is_none() && a.edit.is_none() }
    pub(crate) fn wind_up(&mut self, sim: &mut Sim, i: usize) { let a = &sim.actors[i]; let p = rod_tip(&a.mv, a.mv.yaw); let pos = a.center(); Self::say(sim, SandboxEvent::CastWind { actor: i as u32, pos });
        self.bodies[i].busy = Busy::Fish(Cast { stage: FishStage::Charge, t: 0.0, power: 0.0, pos: p, vel: Vec3::ZERO, at: p, bite: 0.0, nibs: [f32::MAX; 2], tries: 0, spot: None, kind: 0, item: None, strain: 0.0, done: 0.0, slack: 0.0, pull: 0.0 }) }
    fn say(sim: &mut Sim, e: SandboxEvent) { sim.events.push(GameEvent::Sandbox(e)) }
    /// One tick of actor `i` fishing. `press` = fire went down this tick.
    pub(crate) fn fish_step(&mut self, sim: &mut Sim, i: usize, mut c: Cast, inp: &mut InputFrame, press: bool) {
        use FishStage::*; let actor = i as u32; let a = &sim.actors[i];
        let away = !Self::can_cast(a) || inp.select_slot.is_some_and(|s| s != a.selected) || inp.slot_delta != 0 || inp.drop_pressed || inp.reload_pressed || inp.build_toggle || inp.build_piece.is_some() || inp.edit_pressed;
        if away { self.stop(sim, i); return }
        let feet = a.mv.pos; let tip = rod_tip(&a.mv, inp.yaw); c.t += DT; if c.stage != Show { inp.ads = false }
        if matches!(c.stage, Charge | Reel | Land) { inp.sprint = false; inp.mv *= 0.55 }
        match c.stage {
            Charge => { c.power = saturate(c.t / WIND); c.pos = tip;
                if !inp.fire { // out it goes; through a wall behind the rod it cannot
                    let eye = a.mv.eye(); let d = tip - eye; let l = d.length(); let from = sim.phys.raycast(eye, d / l, l, |_| false).map_or(tip, |h| eye + d / l * (h.t - 0.15).max(0.0));
                    c = Cast { stage: Fly, t: 0.0, pos: from, at: from, vel: launch(inp.yaw, inp.pitch, c.power), ..c }; Self::say(sim, SandboxEvent::CastOut { actor, pos: from, vel: c.vel }) } }
            Fly => { let (p, end) = fly(sim, c.at, c.pos, &mut c.vel); c.pos = p;
                match end { Some(water) => { Self::say(sim, SandboxEvent::LureDown { actor, pos: p, water }); if !water { self.stop(sim, i); return } c = Cast { stage: Wait, t: 0.0, at: p, ..c }; self.fish.settle(&mut c, &mut self.rng) } None => if c.t > 4.0 { self.stop(sim, i); return } } }
            Wait | Bite if xz(feet).distance(xz(c.at)) > REACH + 2.0 || (sim.tick + i as u64) % 12 == 0 && !sim.phys.line_clear(a.mv.eye(), c.at + Vec3::Y * 0.25, |o| o == Owner::Terrain) => { self.stop(sim, i); return }
            Wait => { if press { self.stop(sim, i); return }
                for k in 0..2 { if c.t >= c.nibs[k] { c.nibs[k] = f32::MAX; self.bodies[i].tug = 1.0; Self::say(sim, SandboxEvent::FishNibble { actor, pos: c.at }) } }
                if c.t >= c.bite { c.stage = Bite; c.t = 0.0; Self::say(sim, SandboxEvent::FishBite { actor, pos: c.at }) } }
            Bite => if press { let k = c.spot.is_some() as usize; let w: [f32; 8] = std::array::from_fn(|j| if j == 7 { GEAR[k] } else if k == 1 { SPECIES[j].ripple } else { SPECIES[j].open }); let j = self.rng.weighted(&w);
                    let item = if j == 7 { gear(&mut self.rng, k == 1) } else { Stack::new(SPECIES[j].item, Rarity::Common, 1) };
                    if let Some(s) = c.spot.and_then(|s| self.fish.spots.get_mut(s as usize)) { s.left = s.left.saturating_sub(1); if s.left == 0 { s.rest = REST } }
                    c = Cast { stage: Reel, t: 0.0, kind: j as u8, item: Some((item.item, item.rarity, item.count)), strain: 0.35, done: 0.0, slack: 0.0, pull: self.rng.range(0.5, 1.0), ..c }; Self::say(sim, SandboxEvent::FishHook { actor, pos: c.at }) }
                else if c.t > STRIKE { c.tries += 1; Self::say(sim, SandboxEvent::FishLost { actor, pos: c.at, snapped: false }); if c.tries >= 3 { self.stop(sim, i); return } c.stage = Wait; c.t = 0.0; self.fish.settle(&mut c, &mut self.rng) },
            Reel => { let (pull, secs) = SPECIES.get(c.kind as usize).map_or((0.35, 2.2), |s| (s.pull, s.secs)); let was = c.pull; c.pull -= DT; if was >= 0.0 && c.pull < 0.0 { Self::say(sim, SandboxEvent::FishPull { actor, pos: c.pos }) } if c.pull < -0.5 { c.pull = self.rng.range(0.7, 1.4) }
                let hard = c.pull < 0.0;
                if inp.fire { c.strain += (0.40 + 0.25 * pull + if hard { 0.7 + 0.4 * pull } else { 0.0 }) * DT; c.done += if hard { 0.4 } else { 1.0 } / secs * DT } else { c.strain -= if hard { 0.35 } else { 0.8 } * DT; c.done = (c.done - 0.05 * DT).max(0.0) }
                c.slack = if c.strain <= 0.0 { c.strain = 0.0; c.slack + DT } else { 0.0 };
                // it comes closer and darts from side to side while it pulls
                let to = xz(feet - c.at); let s = (sim.time * 9.0 + i as f32).sin() * if hard { 0.5 } else { 0.12 } * (1.0 - c.done * 0.6); let w = xz(c.at) + to * c.done.min(1.0) * 0.82 + to.perp().normalize_or(Vec2::X) * s;
                // up to the water's edge and no further: from there it comes through the air
                if afloat(sim, w) { c.pos = vec3(w.x, c.at.y, w.y) }
                if c.strain >= 1.0 || c.slack > 0.9 || to.length() > REACH + 4.0 { Self::say(sim, SandboxEvent::FishLost { actor, pos: c.pos, snapped: c.strain >= 1.0 }); self.bodies[i].busy = Busy::Free; return }
                if c.done >= 1.0 { c.stage = Land; c.t = 0.0; c.at = c.pos; self.fish.landed += 1; Self::say(sim, SandboxEvent::FishLanded { actor, item: c.item.map_or(FishSprat, |s| s.0), pos: c.pos }) } }
            // walking, running and jumping go on; whatever needs the hands ends it
            Show => { if press || inp.ads || c.t > SHOW { self.bodies[i].busy = Busy::Free; if press { self.wind_up(sim, i) } inp.fire = false; inp.fire_pressed = false; return } c.pos = feet + Vec3::Y * 1.6; self.bodies[i].busy = Busy::Fish(c); return }
            Land => { let t = saturate(c.t / LAND); c.pos = arc(c.at, feet, t); if t >= 1.0 { if self.bag(sim, i, c.item) { c.stage = Show; c.t = 0.0 } else { self.bodies[i].busy = Busy::Free; inp.fire = false; inp.fire_pressed = false; return } } }
        }
        // the sim must not see the trigger, or it would act on it the tick the rod is put away
        inp.fire = false; inp.fire_pressed = false; self.bodies[i].busy = Busy::Fish(c);
    }
    /// What fishing takes from the buttons, on a machine that waits for the server to say the rest.
    pub(crate) fn fish_hands(a: &Actor, c: &Cast, inp: &mut InputFrame) {
        use FishStage::*; if !Self::can_cast(a) || inp.select_slot.is_some_and(|s| s != a.selected) || inp.slot_delta != 0 || inp.drop_pressed || inp.reload_pressed || inp.build_toggle || inp.build_piece.is_some() || inp.edit_pressed { return }
        if c.stage != Show { inp.ads = false } if matches!(c.stage, Charge | Reel | Land) { inp.sprint = false; inp.mv *= 0.55 } inp.fire = false; inp.fire_pressed = false;
    }
    /// Line in. A catch that is already out of the water is never lost: into the bag, or at the feet when the bag is full or its owner fell.
    pub(crate) fn fish_end(&mut self, sim: &mut Sim, i: usize, c: Cast) {
        let actor = i as u32;
        match (c.stage, c.item) {
            (FishStage::Land, s) => { self.bag(sim, i, s); }
            (FishStage::Charge | FishStage::Show, _) => {}
            _ => Self::say(sim, SandboxEvent::LureBack { actor, pos: c.pos }),
        }
    }
    /// Into the bag (true), or to the ground in front of the feet.
    fn bag(&mut self, sim: &mut Sim, i: usize, item: Option<(ItemKind, Rarity, u32)>) -> bool {
        let Some((k, r, n)) = item else { return false }; let a = &sim.actors[i]; let s = Stack::new(k, r, n); if a.alive && fits(a, &s) { sim.give(i as u32, s); return true }
        let (p, v) = (a.mv.pos + Vec3::Y * 0.9, yaw_dir(a.mv.yaw) * 1.2 + Vec3::Y * 2.0); sim.spawn_pickup(s, p, v); false
    }
    /// Fish that were eaten in the last step, and effects that run. `ext_speed` and `ext_storm` of an actor are ours only while an effect runs.
    pub(crate) fn fish_effects(&mut self, sim: &mut Sim) {
        for k in self.seen.min(sim.events.len())..sim.events.len() { if let GameEvent::ConsumeEnd { actor, item, .. } = sim.events[k] { let (Some((e, secs)), Some(b)) = (effect(item), self.bodies.get_mut(actor as usize)) else { continue };
            b.effect[e] = secs; Self::say(sim, SandboxEvent::FishEffect { actor, item, secs }) } }
        for i in 0..self.bodies.len().min(sim.actors.len()) { let e = self.bodies[i].effect; if e != [0.0; 3] { let on = if sim.actors[i].alive { e.map(|t| (t - DT).max(0.0)) } else { [0.0; 3] }; self.affect(&mut sim.actors[i], i, on) } }
    }
    /// Seconds left of each effect, and what they do.
    pub(crate) fn affect(&mut self, a: &mut Actor, i: usize, on: [f32; 3]) {
        let b = &mut self.bodies[i]; a.ext_speed = if on[0] > 0.0 { 1.2 } else if b.effect[0] > 0.0 { 1.0 } else { a.ext_speed }; a.ext_storm = if on[1] > 0.0 { 0.5 } else if b.effect[1] > 0.0 { 1.0 } else { a.ext_storm }; b.effect = on
    }
    pub(crate) fn take_rod(&mut self, sim: &mut Sim, d: UseDone, k: usize) {
        let Some(r) = self.fish.racks.get_mut(k).filter(|r| r.left > 0) else { return }; let a = &sim.actors[d.actor as usize]; if a.slots.iter().flatten().any(|s| s.item == TideRod) { return } r.left -= 1; let pos = r.pos;
        if let Some(old) = sim.give(d.actor, Stack::new(TideRod, Rarity::Common, 1)) { let p = sim.actors[d.actor as usize].mv.pos + Vec3::Y * 0.9; let v = yaw_dir(sim.actors[d.actor as usize].mv.yaw) * 1.2 + Vec3::Y * 2.0; sim.spawn_pickup(old, p, v); }
        Self::say(sim, SandboxEvent::RodTaken { actor: d.actor, pos });
    }

    // ---------------- what the app reads ----------------
    /// Where the left palm of an angler is, before `draw` and only while `pose` says `Show`: the catch lies in it like a held item.
    pub fn set_hand(&mut self, id: ActorId, p: Vec3, q: Quat) { if let Some(b) = self.bodies.get_mut(id as usize) { b.hand = Some((p, q)) } }
    /// Pictures and trials: the rack nearest to `from`, where to stand by the water beside it, the yaw towards the ripples, and seconds of holding fire that reach them.
    pub fn fishing_place(&self, sim: &Sim, from: Vec3) -> Option<(Vec3, Vec3, f32, f32)> {
        let mut near: Vec<&Rack> = self.fish.racks.iter().collect(); near.sort_by(|a, b| a.pos.distance_squared(from).total_cmp(&b.pos.distance_squared(from)));
        near.into_iter().find_map(|r| { let s = self.fish.spots.iter().filter(|s| s.left > 0 && s.pos.distance(r.pos) < 20.0).min_by(|a, b| a.pos.distance_squared(r.pos).total_cmp(&b.pos.distance_squared(r.pos)))?; let to = xz(r.pos - s.pos).normalize_or(Vec2::X); let yaw = dir_to_yaw_pitch(vec3(-to.x, 0.0, -to.y)).0;
            (0..12).find_map(|k| { let q = xz(s.pos) + to * (6.0 + k as f32 * 0.75); let h = sim.phys.ground(q.x, q.y); if h < s.pos.y - 0.3 { return None } let p = vec3(q.x, h, q.y); let m = pal_move::MoveState::spawn(p, yaw, MoveMode::Ground);
                (1..=30).map(|k| k as f32 / 30.0).filter_map(|w| { let (e, wet) = flight(sim, rod_tip(&m, yaw), launch(yaw, 0.0, w), |_| {}); let d = xz(e).distance(xz(s.pos)); (wet && d < 2.0).then_some((d, w)) }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| (r.pos, p, yaw, b.1 * WIND)) }) })
    }
    pub fn cast(&self, id: ActorId) -> Option<&Cast> { match self.bodies.get(id as usize) { Some(Body { busy: Busy::Fish(c), .. }) => Some(c), _ => None } }
    /// The real tip of the rod in the hands, once the body is posed. Holds for one frame.
    pub fn set_tip(&mut self, id: ActorId, p: Vec3) { if let Some(b) = self.bodies.get_mut(id as usize) { b.tip = Some(p) } }
    pub(crate) fn fish_hud(&self, id: ActorId) -> Option<FishHud> { let c = self.cast(id)?; Some(FishHud { stage: c.stage, power: if c.stage == FishStage::Charge { c.power } else { 0.0 }, strain: saturate(c.strain), done: saturate(c.done), pull: c.pulling(), caught: c.item.map(|s| s.0).filter(|_| matches!(c.stage, FishStage::Land | FishStage::Show)) }) }
    pub(crate) fn effect_hud(&self, id: ActorId) -> [Option<(ItemKind, f32, f32)>; 3] { let e = self.bodies.get(id as usize).map_or([0.0; 3], |b| b.effect); std::array::from_fn(|k| (e[k] > 0.0).then(|| (EFFECTS[k], e[k], e[k] / effect(EFFECTS[k]).map_or(1.0, |e| e.1)))) }
    /// Lockers and crates a Glass Perch shows actor `id` now.
    pub fn sighted(&self, sim: &Sim, id: ActorId, mut f: impl FnMut(Vec3)) { let (Some(b), Some(a)) = (self.bodies.get(id as usize), sim.actors.get(id as usize)) else { return }; if b.effect[2] <= 0.0 { return } for c in &sim.chests { if !c.opened && c.pos.distance_squared(a.mv.pos) < SIGHT * SIGHT { f(c.pos + Vec3::Y * 0.5) } } }
    /// The nearest of them for the HUD, by distance and then by id. Costs nothing while the fish does not work.
    pub(crate) fn lockers(&self, sim: &Sim, id: ActorId) -> [Option<Vec3>; 12] {
        let (Some(b), Some(a)) = (self.bodies.get(id as usize), sim.actors.get(id as usize)) else { return [None; 12] }; if b.effect[2] <= 0.0 { return [None; 12] }
        let far = (f32::MAX, u32::MAX, Vec3::ZERO); let mut v = [far; 12]; let less = |a: &(f32, u32, Vec3), b: &(f32, u32, Vec3)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).is_lt();
        for c in &sim.chests { let q = (c.pos.distance_squared(a.mv.pos), c.id, c.pos + Vec3::Y * 0.5); if c.opened || q.0 >= SIGHT * SIGHT || !less(&q, &v[11]) { continue } v[11] = q; let mut k = 11; while k > 0 && less(&v[k], &v[k - 1]) { v.swap(k, k - 1); k -= 1 } }
        v.map(|q| (q.1 != u32::MAX).then_some(q.2))
    }
    /// Only for the angler's own eyes: beads along the way the lure would fly while the cast is wound up, and a ring where it comes down.
    pub fn draw_own(&self, sim: &Sim, id: ActorId, yaw: f32, pitch: f32, mut f: impl FnMut(usize, Vec3, Quat, f32)) {
        self.preview_trap(sim, id, yaw, pitch, &mut f);
        // a pad in hand: where it would stand
        if let Some(a) = sim.actors.get(id as usize) { if self.gear.pad.is_some() && a.held() == self.gear.pad && a.build_piece.is_none() && a.mv.mode == MoveMode::Ground { let (p, q, ok) = self.pad_spot(sim, a, yaw, pitch); f(if ok { models::RING } else { models::RING_NO }, p + Vec3::Y * 0.05, q, 1.4); /* the ring comes first: it tells whether the pad may stand */ f(models::PAD, p + q * Vec3::Y * crate::launch::LIFT, q, 1.0) } }
        let Some(c) = self.cast(id) else { return }; if c.stage != FishStage::Charge { return } let Some(a) = sim.actors.get(id as usize) else { return }; let mut n = 0;
        let (p, water) = flight(sim, rod_tip(&a.mv, yaw), launch(yaw, pitch, c.power), |p| { n += 1; if n % 5 == 0 { f(models::BEAD, p, Quat::IDENTITY, 1.0) } }); f(if water { models::RING } else { models::RING_NO }, p + Vec3::Y * 0.04, Quat::IDENTITY, 1.0);
    }
    pub(crate) fn fish_draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        for r in &self.fish.racks { if r.pos.distance_squared(eye) > range * range * 6.0 { continue } let q = Quat::from_rotation_y(r.yaw); f(models::RACK_MESH, r.pos, q, 1.0); for k in 0..r.left { f(models::ROD, r.pos + q * vec3(k as f32 * 0.92 - 0.46, 0.46, -0.13), q * Quat::from_rotation_x(1.45), 1.0) } }
        for (k, s) in self.fish.spots.iter().enumerate() { if s.left == 0 || s.pos.distance_squared(eye) > range * range * 2.5 { continue }
            // rings run outwards, and now and then something jumps
            for j in 0..3 { let t = (self.time * 0.28 + j as f32 / 3.0 + k as f32 * 0.37).fract(); f(models::FOAM, s.pos + Vec3::Y * 0.02, Quat::from_rotation_y(j as f32 * 2.1 + k as f32), 0.35 + t * 1.75) }
            let t = (self.time / 6.5 + k as f32 * 0.618).fract() * 6.5; if t < 0.8 { let u = t / 0.8; let turn = Quat::from_rotation_y(k as f32 * 1.7 + (self.time / 6.5 + k as f32 * 0.618).floor() * 2.4); let p = s.pos + turn * vec3(0.0, 3.6 * u * (1.0 - u) - 0.1, 0.8 - 1.6 * u); f(models::ROD + 1 + k % 3, p, turn * Quat::from_rotation_x((0.5 - u) * 2.2), 1.6) } }
        for i in 0..self.bodies.len() { let Some(c) = self.cast(i as u32) else { continue }; if c.stage == FishStage::Charge || c.pos.distance_squared(eye) > range * range * 2.0 { continue } let Some(tip) = self.bodies[i].tip.or(self.bodies[i].about) else { continue };
            // the float dips with every tug and goes under with the bite
            let dip = match c.stage { FishStage::Wait => (self.time * 2.1).sin() * 0.012 - self.bodies[i].tug * 0.09, FishStage::Bite => -0.16 - (self.time * 22.0).sin() * 0.03, _ => 0.0 }; let p = c.pos + Vec3::Y * dip;
            // held up at arm's length, its right side to whoever stands behind
            if c.stage == FishStage::Show { if let Some(s) = c.item { let b = &self.bodies[i]; let k = smoothstep(0.0, 0.12, c.t); let (h, q) = b.hand.unwrap_or_else(|| { let y = xz(tip - b.feet); let y = dir_to_yaw_pitch(vec3(y.x, 0.0, y.y)).0; (b.feet + Vec3::Y * 1.72 + yaw_dir(y) * 0.4 - yaw_right(y) * 0.34, Quat::from_rotation_y(y + 1.35) * Quat::from_rotation_x(0.5)) }); f(caught(s.0), h, q, k.max(0.05)) } continue }
            match (c.stage, c.item) { (FishStage::Land, Some(s)) => { let m = caught(s.0); let d = (tip - p).normalize_or(Vec3::Y); f(m, p, pool::along(-d), 1.0) } _ => f(models::LURE, p, Quat::IDENTITY, 1.0) }
            let slack = match c.stage { FishStage::Reel => 0.02, FishStage::Bite => 0.04, FishStage::Land => 0.05, _ => 0.12 } * tip.distance(p); let at = |t: f32| tip.lerp(p, t) - Vec3::Y * slack * 4.0 * t * (1.0 - t);
            for k in 0..8 { let (a, b) = (at(k as f32 / 8.0), at((k + 1) as f32 / 8.0)); crate::grapple::strand(models::STRING, 0.012..0.05, 0.0013, a, b, eye, f) } }
    }
    pub(crate) fn fish_ambience(&self, eye: Vec3, range: f32, f: &mut impl FnMut(Ambience)) {
        for (k, s) in self.fish.spots.iter().enumerate() { if s.left > 0 && s.pos.distance_squared(eye) < range * range { f(Ambience { key: 0x7000_0000 + k as u32, kind: AmbienceKind::Ripple, pos: s.pos, dir: Vec3::Y, size: NEAR * 2.0, k: s.left as f32 / STOCK as f32 }) } }
        for i in 0..self.bodies.len() { let Some(c) = self.cast(i as u32).filter(|c| c.stage == FishStage::Reel) else { continue }; let Some(p) = self.bodies[i].about else { continue }; if p.distance_squared(eye) < range * range { f(Ambience { key: 0x7100_0000 + i as u32, kind: AmbienceKind::Reel, pos: p, dir: (c.pos - p).normalize_or(Vec3::Y), size: 0.3, k: saturate(c.strain) }) } }
    }
}
impl Fishing {
    /// The float lies still: when will something come?
    fn settle(&self, c: &mut Cast, rng: &mut Rng) {
        c.spot = self.spot(c.at); c.bite = if c.spot.is_some() { rng.range(1.8, 4.5) } else { rng.range(6.0, 12.0) }; let n = if c.bite < 2.4 { 0 } else { rng.below(3) };
        c.nibs = [if n > 0 { c.bite * rng.range(0.3, 0.45) } else { f32::MAX }, if n > 1 { c.bite * rng.range(0.6, 0.75) } else { f32::MAX }];
    }
}
