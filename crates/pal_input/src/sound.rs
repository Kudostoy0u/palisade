//! Sound for the eyes: the direction ring and captions.
//!
//! Fairness rule: nothing is shown that could not be heard. The caller passes `heard` (0..1, 0 = inaudible) with every event, from
//! `pal_audio::audible`, so the picture and the mix cannot disagree. Own sounds are never shown.
use glam::Vec3;
use pal_core::{math::{dir_to_yaw_pitch, wrap_angle}, ActorId, GameEvent, ItemKind, LivingEvent, SandboxEvent, VehicleEvent, VehicleId};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum SoundKind { Shot, Step, /// humming or opening
    Locker, Explosion, Build, /// reload, healing, swapping
    Handling, Glider, Engine, Supply, Door, /// a fuel tank or a vehicle about to blow up
    Alarm }
impl SoundKind {
    pub fn label(self) -> &'static str { ["Gunfire", "Footsteps", "Salvage locker", "Explosion", "Building", "Someone handling gear", "Glider", "Engine", "Supply crate", "Door", "About to blow up"][self as usize] }
    /// Seconds a mark stays after the last sound.
    fn life(self) -> f32 { [1.2, 0.8, 0.5, 1.6, 0.8, 1.0, 1.2, 0.6, 2.0, 1.0, 3.0][self as usize] }
    fn worth(self) -> f32 { [1.0, 0.95, 0.5, 0.9, 0.7, 0.8, 0.85, 0.75, 0.6, 0.85, 1.0][self as usize] }
}
#[derive(Clone, Copy, Debug)]
struct Cue { kind: SoundKind, who: u32, pos: Vec3, heard: f32, age: f32 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark { /// where to draw it, radians clockwise from straight ahead: 0 ahead, +PI/2 right, -PI/2 left
    pub angle: f32, /// metres
    pub dist: f32, pub kind: SoundKind, /// 0..1: loudness as heard, fading with age
    pub strength: f32, /// -1 below, 0 level, 1 above
    pub level: i8 }
#[derive(Clone, PartialEq, Debug)]
pub struct Caption { pub text: String, pub age: f32, /// the sound it names; None for news such as the Squall's
    from: Option<Source> }
#[derive(Clone, Copy, PartialEq, Debug)]
struct Source { kind: SoundKind, who: u32, pos: Vec3 }

const NOBODY: u32 = u32::MAX; const MAX_CUES: usize = 32; pub const MAX_MARKS: usize = 10; pub const MAX_LINES: usize = 4; const LINE_LIFE: f32 = 3.0;

/// What an event sounds like, who made it and where. None = nothing worth showing.
pub fn classify(e: &GameEvent) -> Option<(SoundKind, Option<ActorId>, Vec3)> {
    use GameEvent as G; use SoundKind as S;
    Some(match *e {
        G::Shot { actor, muzzle, item, .. } => (if item == ItemKind::Pickaxe { return None } else { S::Shot }, Some(actor), muzzle),
        G::Footstep { actor, pos, .. } | G::Jump { actor, pos } | G::Land { actor, pos, .. } => (S::Step, Some(actor), pos), G::HarvestHit { actor, pos, .. } => (S::Build, Some(actor), pos),
        G::PiecePlaced { actor, pos, .. } | G::EditConfirm { actor, pos } => (S::Build, Some(actor), pos),
        G::ReloadStart { actor, pos, .. } | G::ConsumeStart { actor, pos, .. } | G::Swap { actor, pos, .. } | G::PumpAction { actor, pos } => (S::Handling, Some(actor), pos),
        G::Explosion { pos, .. } => (S::Explosion, None, pos), G::GliderOpen { actor, pos } => (S::Glider, Some(actor), pos), G::ChestOpened { pos } => (S::Locker, None, pos), G::SupplyLanded { pos } => (S::Supply, None, pos),
        G::Vehicle(e) => { use VehicleEvent as V; match e { V::Enter { actor, pos, .. } | V::Exit { actor, pos, .. } => (S::Engine, Some(actor), pos), V::FireWarning { pos, .. } => (S::Alarm, None, pos),
            V::EngineStart { pos, .. } | V::EngineStop { pos, .. } | V::EngineStall { pos, .. } | V::Shift { pos, .. } | V::Horn { pos, on: true, .. } | V::Impact { pos, .. } | V::Smash { pos, .. } | V::Land { pos, .. } => (S::Engine, None, pos), _ => return None } }
        // DoorShut and DoorStop name nobody and always follow an opening or closing that did: showing them would mark the player's own door.
        G::Living(e) => { use LivingEvent as L; match e { L::DoorOpen { actor, pos, .. } | L::DoorClose { actor, pos, .. } => (S::Door, actor, pos), L::DoorKnock { actor, pos, .. } | L::DoorRattle { actor, pos, .. } => (S::Door, Some(actor), pos), L::SearchStart { actor, pos, .. } => (S::Handling, Some(actor), pos), _ => return None } }
        G::Sandbox(SandboxEvent::FuelAlarm { pos, .. }) => (S::Alarm, None, pos),
        _ => return None })
}

#[derive(Default)]
pub struct SoundRing { cues: Vec<Cue>, lines: Vec<Caption>, said: Vec<(SoundKind, f32)>, /// listener position and view yaw of the last update
    ear: (Vec3, f32), /// who rides in what: the player's own vehicle is never shown
    ride: Option<(ActorId, VehicleId)> }
impl SoundRing {
    pub fn new() -> Self { Self::default() }
    pub fn clear(&mut self) { *self = Self::default() }
    /// Feed every game event with how loud the player hears it.
    pub fn event(&mut self, e: &GameEvent, local: ActorId, heard: f32) {
        match *e { GameEvent::StormWarning { secs } => self.say(format!("The Squall moves in {} s", secs.max(0.0).round() as i32)), GameEvent::StormMoving => self.say("The Squall is moving".into()), GameEvent::SupplySpawned { .. } => self.say("A supply crate is coming down".into()), _ => {} }
        // ChestOpened names nobody; `Opened` comes right after it and does. Take the player's own back out before anything is drawn.
        if let GameEvent::Opened { actor, pos, .. } = *e { if actor == local { self.forget(SoundKind::Locker, pos) } return }
        if let GameEvent::Vehicle(v) = e {
            match *v { VehicleEvent::Enter { vehicle, actor, .. } if actor == local => self.ride = Some((local, vehicle)), VehicleEvent::Exit { actor, .. } if actor == local => self.ride = None, _ => {} }
            if self.ride.is_some_and(|r| r.0 == local && vehicle_of(v) == Some(r.1)) && !matches!(v, VehicleEvent::FireWarning { .. }) { return }
        }
        let Some((k, who, pos)) = classify(e) else { return }; if who == Some(local) { return } self.add(k, who.unwrap_or(NOBODY), pos, heard)
    }
    fn forget(&mut self, kind: SoundKind, pos: Vec3) {
        let n = self.cues.len(); self.cues.retain(|c| !(c.kind == kind && c.age == 0.0 && c.pos.distance_squared(pos) < 9.0));
        if self.cues.len() < n && self.lines.last().is_some_and(|l| l.age == 0.0 && l.text.starts_with(kind.label())) { self.lines.pop(); self.said.retain(|s| s.0 != kind) }
    }
    /// A sound that goes on, such as a humming locker or a running engine: call every frame while it is audible. Leave out the vehicle the player sits in.
    /// Its mark follows the loudness within a tenth of a second, so it shrinks while an engine drives away.
    pub fn steady(&mut self, k: SoundKind, pos: Vec3, heard: f32) {
        let same = |c: &Cue| c.kind == k && c.who == NOBODY && c.pos.distance_squared(pos) < 9.0;
        let was = self.cues.iter().find(|c| same(c)).map(|c| (c.heard, c.age)); self.add(k, NOBODY, pos, heard);
        if let (Some((was, since)), true, Some(c)) = (was, heard > 0.02, self.cues.iter_mut().find(|c| same(c))) { c.heard = was + (heard.min(1.0) - was) * (1.0 - (-10.0 * since).exp()) }
    }
    fn add(&mut self, kind: SoundKind, who: u32, pos: Vec3, heard: f32) {
        // Written so that NaN is refused too.
        if !(heard > 0.02) || !pos.is_finite() { return } let heard = heard.min(1.0);
        let fresh = match self.cues.iter_mut().find(|c| c.kind == kind && if who == NOBODY { c.who == NOBODY && c.pos.distance_squared(pos) < 9.0 } else { c.who == who }) {
            Some(c) => { for l in &mut self.lines { if let Some(f) = &mut l.from { if f.kind == kind && f.who == who && f.pos == c.pos { f.pos = pos } } }
                let quiet = c.age > c.kind.life() * 0.6; c.heard = if quiet { heard } else { c.heard.max(heard) }; c.pos = pos; c.age = 0.0; quiet }
            None => { let c = Cue { kind, who, pos, heard, age: 0.0 }; if self.cues.len() >= MAX_CUES { let weak = self.cues.iter().enumerate().min_by(|a, b| score(a.1).total_cmp(&score(b.1))).map(|x| x.0); match weak { Some(i) if score(&self.cues[i]) < score(&c) => self.cues[i] = c, _ => return } } else { self.cues.push(c) } true } };
        if fresh && self.said.iter().all(|s| s.0 != kind) {
            self.said.push((kind, if kind == SoundKind::Locker { 9.0 } else { 3.5 })); let from = Source { kind, who, pos }; let mut text = String::new(); describe(&mut text, self.ear, &from); self.say(text); if let Some(l) = self.lines.last_mut() { l.from = Some(from) }
        }
    }
    fn say(&mut self, text: String) { self.lines.retain(|l| l.text != text); if self.lines.len() >= MAX_LINES { self.lines.remove(0); } self.lines.push(Caption { text, age: 0.0, from: None }) }
    /// Once per frame, before the events of the frame. Captions that name a direction follow the view, as the marks do.
    pub fn update(&mut self, dt: f32, ear: Vec3, view_yaw: f32) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 }; if ear.is_finite() && view_yaw.is_finite() { self.ear = (ear, view_yaw) }
        for c in &mut self.cues { c.age += dt } self.cues.retain(|c| c.age < c.kind.life()); for l in &mut self.lines { l.age += dt; if let Some(f) = &l.from { describe(&mut l.text, self.ear, f) } } self.lines.retain(|l| l.age < LINE_LIFE); for s in &mut self.said { s.1 -= dt } self.said.retain(|s| s.1 > 0.0);
    }
    /// Marks for this frame, strongest first. They turn with the view because positions are kept, not angles.
    pub fn marks(&self) -> Vec<Mark> {
        let (ear, yaw) = self.ear; let mut v: Vec<Mark> = vec![]; let mut c: Vec<&Cue> = self.cues.iter().collect(); c.sort_by(|a, b| score(b).total_cmp(&score(a)));
        for c in c { let (angle, dist, level) = bearing(ear, yaw, c.pos); let fade = 1.0 - (c.age / c.kind.life()).clamp(0.0, 1.0).powi(2);
            // Two people firing from one spot are one mark: the ring must stay readable.
            if v.iter().any(|m| m.kind == c.kind && wrap_angle(m.angle - angle).abs() < 0.24) { continue }
            v.push(Mark { angle, dist, kind: c.kind, strength: (0.35 + 0.65 * c.heard.sqrt()) * fade, level }); if v.len() == MAX_MARKS { break } } v
    }
    /// Oldest first.
    pub fn captions(&self) -> &[Caption] { &self.lines }
}
fn vehicle_of(e: &VehicleEvent) -> Option<VehicleId> {
    use VehicleEvent as V; Some(match *e { V::EngineStart { vehicle, .. } | V::EngineStop { vehicle, .. } | V::EngineStall { vehicle, .. } | V::Shift { vehicle, .. } | V::Horn { vehicle, .. } | V::Impact { vehicle, .. } | V::Smash { vehicle, .. } | V::Land { vehicle, .. } | V::Enter { vehicle, .. } | V::Exit { vehicle, .. } => vehicle, _ => return None })
}
/// "Engine, ahead left, 7 m", written into the text that is there already: no new memory each frame.
fn describe(text: &mut String, (ear, yaw): (Vec3, f32), s: &Source) {
    use std::fmt::Write; let (a, d, l) = bearing(ear, yaw, s.pos); text.clear();
    let _ = write!(text, "{}, {}{}, {} m", s.kind.label(), words(a), ["", " and above", " and below"][(l.rem_euclid(3)) as usize], d.round() as i32); // writing to a String cannot fail
}
fn score(c: &Cue) -> f32 { c.kind.worth() * (0.3 + 0.7 * c.heard) * (1.0 - c.age / c.kind.life()) }
fn bearing(ear: Vec3, yaw: f32, p: Vec3) -> (f32, f32, i8) { let d = p - ear; let flat = d.with_y(0.0).length(); let a = if flat < 0.05 { 0.0 } else { -wrap_angle(dir_to_yaw_pitch(d).0 - yaw) }; (a, d.length(), if d.y > 2.6 { 1 } else if d.y < -3.2 { -1 } else { 0 }) }
fn words(a: f32) -> &'static str { ["ahead", "ahead right", "right", "behind right", "behind", "behind left", "left", "ahead left"][((a / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize] }

#[cfg(test)]
mod t { use super::*; use pal_core::{vec3, Surface}; use std::f32::consts::*;
    fn step(actor: u32, pos: Vec3) -> GameEvent { GameEvent::Footstep { actor, pos, surface: Surface::Grass, loud: 1.0 } }
    fn shot(actor: u32, pos: Vec3) -> GameEvent { GameEvent::Shot { actor, item: ItemKind::AssaultRifle, muzzle: pos, dir: Vec3::X } }
    #[test] fn directions() {
        let mut r = SoundRing::new(); let ear = vec3(10.0, 1.6, 10.0);
        // yaw 0 looks along -Z, +X is right
        for (p, a) in [(vec3(0.0, 0.0, -20.0), 0.0), (vec3(20.0, 0.0, 0.0), FRAC_PI_2), (vec3(-20.0, 0.0, 0.0), -FRAC_PI_2), (vec3(14.0, 0.0, 14.0), 3.0 * FRAC_PI_4)] { r.clear(); r.update(0.0, ear, 0.0); r.event(&shot(3, ear + p), 0, 0.5); let m = r.marks(); assert_eq!(m.len(), 1); assert!((m[0].angle - a).abs() < 0.02, "{:?} {a}", m[0]); assert!((m[0].dist - p.length()).abs() < 0.01) }
        // Turning right by 90 degrees brings a sound on the right to the front.
        r.clear(); r.update(0.0, ear, 0.0); r.event(&shot(3, ear + Vec3::X * 9.0), 0, 0.5); r.update(0.01, ear, -FRAC_PI_2); assert!(r.marks()[0].angle.abs() < 0.02);
    }
    #[test] fn only_what_is_heard_and_never_yourself() { let mut r = SoundRing::new(); let p = vec3(5.0, 0.0, 0.0); r.event(&step(1, p), 1, 1.0); r.event(&step(2, p), 1, 0.0); r.event(&step(2, p), 1, f32::NAN); r.event(&shot(2, Vec3::NAN), 1, 1.0); r.steady(SoundKind::Locker, p, 0.0); assert!(r.marks().is_empty() && r.captions().is_empty()); r.event(&step(2, p), 1, 0.3); assert_eq!(r.marks().len(), 1) }
    #[test] fn merges_fades_and_stays_bounded() {
        let mut r = SoundRing::new(); for i in 0..4 { r.event(&shot(2 + i, vec3(0.1 * i as f32, 0.0, -30.0)), 0, 0.6) } assert_eq!(r.marks().len(), 1, "one spot, one mark"); r.event(&step(9, vec3(0.0, 0.0, -12.0)), 0, 0.6); assert_eq!(r.marks().len(), 2, "another kind stays apart");
        let a = r.marks()[0].strength; r.update(0.6, Vec3::ZERO, 0.0); assert!(r.marks()[0].strength < a); r.update(5.0, Vec3::ZERO, 0.0); assert!(r.marks().is_empty() && r.captions().is_empty());
        for i in 0..500 { let t = i as f32 * 0.7; r.event(&step(i + 1, vec3(t.cos(), 0.0, t.sin()) * 20.0), 0, 0.2) } r.event(&shot(900, vec3(0.0, 0.0, 40.0)), 0, 0.9); assert!(r.cues.len() <= MAX_CUES && r.marks().len() <= MAX_MARKS); assert_eq!(r.marks()[0].kind, SoundKind::Shot, "danger displaces chatter");
    }
    #[test] fn a_steady_sound_fades_as_it_leaves_and_is_said_once() {
        let mut r = SoundRing::new(); r.update(0.0, Vec3::ZERO, 0.0); let mut last = 2.0;
        for i in 0..240 { let t = i as f32 / 60.0; r.update(1.0 / 60.0, Vec3::ZERO, 0.0); r.steady(SoundKind::Engine, vec3(10.0 + t * 20.0, 0.0, 0.0), 0.9 - t * 0.2); let m = r.marks(); assert_eq!(m.len(), 1, "one engine, one mark"); assert!(m[0].strength <= last + 1e-4); last = m[0].strength }
        assert!(last < 0.7, "{last}"); r.update(0.0, Vec3::ZERO, 0.0); assert!(r.captions().len() <= 1); r.update(1.0, Vec3::ZERO, 0.0); assert!(r.marks().is_empty());
    }
    #[test] fn a_steady_sound_fades_alike_at_every_frame_rate() {
        let after = |fps: u32| { let mut r = SoundRing::new(); let dt = 1.0 / fps as f32; r.steady(SoundKind::Engine, Vec3::X * 10.0, 1.0); for _ in 0..fps / 10 { r.update(dt, Vec3::ZERO, 0.0); r.steady(SoundKind::Engine, Vec3::X * 10.0, 0.3) } r.marks()[0].strength };
        assert!((after(30) - after(120)).abs() < 0.01, "{} {}", after(30), after(120)); let want = 0.35 + 0.65 * (0.3 + 0.7 * (-1.0f32).exp()).sqrt(); assert!((after(60) - want).abs() < 0.01, "after a tenth of a second a third of the way is left: {} {want}", after(60));
    }
    #[test] fn captions_read_well_and_do_not_flood() {
        let mut r = SoundRing::new(); r.update(0.0, Vec3::ZERO, 0.0); r.event(&step(2, vec3(-8.0, 6.0, 8.0)), 0, 0.5); assert_eq!(r.captions()[0].text, "Footsteps, behind left and above, 13 m"); for _ in 0..20 { r.update(0.05, Vec3::ZERO, 0.0); r.event(&step(2, vec3(-8.0, 6.0, 8.0)), 0, 0.5) } assert_eq!(r.captions().len(), 1);
        r.event(&GameEvent::StormWarning { secs: 30.2 }, 0, 0.0); assert_eq!(r.captions()[1].text, "The Squall moves in 30 s"); r.event(&shot(4, vec3(3.0, -9.0, 0.0)), 0, 1.0); assert!(r.captions()[2].text.ends_with("right and below, 9 m"), "{:?}", r.captions());
    }
    #[test] fn captions_turn_with_the_view_and_follow_their_sound() {
        let mut r = SoundRing::new(); r.update(0.0, Vec3::ZERO, 0.0); r.steady(SoundKind::Engine, vec3(0.0, 0.0, -10.0), 0.8); assert_eq!(r.captions()[0].text, "Engine, ahead, 10 m");
        r.update(0.1, Vec3::ZERO, PI); assert_eq!(r.captions()[0].text, "Engine, behind, 10 m"); r.update(0.1, Vec3::ZERO, FRAC_PI_2); assert_eq!(r.captions()[0].text, "Engine, right, 10 m");
        r.steady(SoundKind::Engine, vec3(0.0, 0.0, -12.0), 0.8); r.update(0.1, Vec3::ZERO, 0.0); assert_eq!((r.captions().len(), r.captions()[0].text.as_str()), (1, "Engine, ahead, 12 m"), "it drives on");
        r.event(&step(2, vec3(5.0, 0.0, 0.0)), 0, 0.5); r.event(&step(3, vec3(-9.0, 0.0, 0.0)), 0, 0.5); r.update(0.1, Vec3::ZERO, 0.0); assert_eq!(r.captions()[1].text, "Footsteps, right, 5 m", "somebody else's steps do not move it");
        r.event(&GameEvent::StormMoving, 0, 0.0); r.update(0.1, Vec3::ZERO, 1.0); assert_eq!(r.captions()[2].text, "The Squall is moving");
    }
    #[test] fn own_locker_door_and_vehicle_stay_out() {
        let mut r = SoundRing::new(); let p = vec3(2.0, 0.0, 0.0); let open = |actor| GameEvent::Opened { actor, what: pal_core::Container::Locker, best: pal_core::Rarity::Common, pos: p };
        r.event(&GameEvent::ChestOpened { pos: p }, 1, 0.8); r.event(&open(1), 1, 0.0); assert!(r.marks().is_empty() && r.captions().is_empty()); r.event(&GameEvent::ChestOpened { pos: p }, 1, 0.8); r.event(&open(2), 1, 0.0); assert_eq!((r.marks()[0].kind, r.captions().len()), (SoundKind::Locker, 1));
        r.clear(); let door = |actor| GameEvent::Living(LivingEvent::DoorOpen { door: 1, actor, pos: p, surface: Surface::Wood, burst: false, loud: 0.6 }); r.event(&door(Some(1)), 1, 0.5); r.event(&GameEvent::Living(LivingEvent::DoorShut { door: 1, pos: p, surface: Surface::Wood, loud: 0.6 }), 1, 0.5); assert!(r.marks().is_empty()); r.event(&door(Some(2)), 1, 0.5); assert_eq!(r.captions()[0].text, "Door, right, 2 m");
        r.clear(); let v = |e| GameEvent::Vehicle(e); let start = |vehicle| v(VehicleEvent::EngineStart { vehicle, pos: p }); r.event(&v(VehicleEvent::Enter { vehicle: 7, actor: 1, seat: 0, pos: p }), 1, 0.5); r.event(&start(7), 1, 0.9); assert!(r.marks().is_empty(), "my own engine"); r.event(&start(8), 1, 0.9); assert_eq!(r.marks().len(), 1);
        r.event(&v(VehicleEvent::FireWarning { vehicle: 7, secs: 3.0, pos: p }), 1, 0.9); assert!(r.marks().iter().any(|m| m.kind == SoundKind::Alarm), "my burning vehicle is worth a warning"); r.clear(); r.event(&v(VehicleEvent::Enter { vehicle: 7, actor: 1, seat: 0, pos: p }), 1, 0.5); r.event(&v(VehicleEvent::Exit { vehicle: 7, actor: 1, pos: p }), 1, 0.5); r.event(&start(7), 1, 0.9); assert_eq!(r.marks().len(), 1);
    }
}
