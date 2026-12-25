//! Game feel: one table from what happened to how the camera and the bodies answer. Numbers and row ids are those of docs/FEEL.md; change both together.
//!
//! Camera answers are for the actor being VIEWED (also while spectating) and are cosmetic: `CameraRig` keeps them off the crosshair, inside the
//! comfort limits, and scales them by `Settings::shake`. Body answers wait in a `Cue` until that actor is posed next, because far actors skip frames.
use crate::{play::Match, scene::Stage};
use pal_audio::BodySound;
use pal_character::Animator;
use pal_core::{math::*, *};
use pal_move::{CameraRig, Pulse};

const DEG: f32 = std::f32::consts::PI / 180.0;
const fn pulse(push_cm: f32, roll_deg: f32, zoom_pct: f32, trauma: f32, ms: f32) -> Pulse { Pulse { push: push_cm * 0.01, roll: roll_deg * DEG, zoom: zoom_pct * 0.01, trauma, secs: ms * 0.001 } }

// ---------------- the table: push cm (+ = back), roll deg, zoom % (+ = closer), trauma, ms until 95 % gone
/// WPN-1..7. The roll alternates from shot to shot.
fn shot(k: ItemKind) -> Option<Pulse> { let k = k.borrows().unwrap_or(k); use ItemKind::*; Some(match k {
    BullpupRifle => pulse(1.6, 0.10, -0.26, 0.0, 130.0),
    CompactSmg => pulse(0.9, 0.06, -0.12, 0.0, 100.0),
    BurstRifle => pulse(1.7, 0.11, -0.28, 0.0, 130.0),
    HeavyShotgun => pulse(7.0, 0.60, -1.20, 0.0, 300.0),
    CombatShotgun => pulse(3.6, 0.30, -0.60, 0.0, 200.0),
    Minigun => pulse(0.8, 0.09, -0.08, 0.0, 90.0),
    HeavyPistol => pulse(3.4, 0.24, -0.50, 0.0, 210.0),
    HeavySniper => pulse(11.0, 0.64, -1.70, 0.0, 410.0),
    Revolver | AssaultRifle => pulse(1.8, 0.12, -0.30, 0.0, 150.0), BattleRifle => pulse(2.3, 0.14, -0.38, 0.0, 170.0), Smg => pulse(1.0, 0.07, -0.15, 0.0, 110.0), Pistol => pulse(1.6, 0.10, -0.20, 0.0, 150.0),
    TacShotgun => pulse(4.5, 0.35, -0.80, 0.0, 230.0), PumpShotgun => pulse(8.5, 0.70, -1.40, 0.0, 330.0), Sniper => pulse(10.0, 0.60, -1.60, 0.0, 380.0), Launcher => pulse(9.0, 0.50, -1.20, 0.0, 380.0), _ => return None }) }
const HARVEST: Pulse = pulse(-1.5, 0.15, 0.0, 0.0, 140.0); // CMB-9
const WEAK_POINT: Pulse = pulse(-2.5, 0.20, 0.4, 0.0, 180.0); // CMB-10
const BROKE_SHIELD: Pulse = pulse(0.0, 0.0, 0.6, 0.0, 120.0); // CMB-4
const ELIMINATED: Pulse = pulse(-1.0, 0.0, 1.2, 0.0, 260.0); // CMB-5
const OWN_SHIELD_BROKE: Pulse = pulse(5.0, 0.0, -1.5, 0.60, 300.0); // CMB-7
const FELL: Pulse = pulse(4.0, 0.0, -1.0, 0.55, 500.0); // CMB-12
/// CMB-6 at full strength; roll is multiplied by where the hit came from.
const HURT: Pulse = pulse(1.0, 0.8, 0.0, 0.35, 260.0);
const LEAVE_COURIER: Pulse = pulse(3.0, 0.0, -1.0, 0.15, 500.0); // DRP-1
const GLIDER: Pulse = pulse(10.0, 0.0, -2.0, 0.32, 600.0); // DRP-3; the big movement is the camera's own (it sinks past as the canopy pulls him up)
/// The second pull, when the frame of a glider made of pieces stands (its snap in pal_audio air.rs and the bar in the hands come at the same moment).
const GLIDER_STANDS: Pulse = pulse(5.0, 0.0, -1.0, 0.16, 400.0);
const STANDS_AFTER: f32 = 0.41;
const LOCKER: Pulse = pulse(-1.0, 0.0, 0.5, 0.0, 300.0); // ITM-2
const HEALED: Pulse = pulse(-0.6, 0.0, 0.4, 0.0, 300.0); // ITM-3
const SQUALL_WARNS: Pulse = pulse(0.0, 0.0, -0.8, 0.20, 900.0); // SQL-1
const WON: Pulse = pulse(-2.0, 0.0, 1.5, 0.0, 900.0); // END-1
/// BLD-6 and CMB-13: the most a break right beside the player adds, and how far it is felt, metres.
const BREAK_TRAUMA: f32 = 0.35;
const BREAK_REACH: f32 = 8.0;
const TREE_TRAUMA: f32 = 0.45;
const TREE: Pulse = pulse(2.5, 0.0, -0.6, 0.0, 400.0); // CMB-13, scaled like the trauma
const TREE_REACH: f32 = 14.0;
/// share of that at the last blow of the axe, when the tree still has to fall
const CUT: f32 = 0.3;
/// Bodies are heard this near (own ear); leaves only from legs that really move through a crop that reaches the knee.
const HEARD: f32 = 25.0;
const KNEE: f32 = 0.5;
const BRUSH: f32 = 0.6;

/// What the sound of a body depends on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Body { pub on_foot: bool, pub crouch: bool, pub aim: bool, pub sliding: bool, pub grounded: bool, /// height of the crop he stands in, m
    pub crop: f32, pub speed: f32, pub pos: Vec3 }

/// What the next pose of an actor has to answer. Newest wins, but a weaker hit never hides a stronger one that has not been shown yet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cue { /// direction the hit travels (world), strength 0..1
    flinch: Option<(Vec3, f32)>, /// a swing connected; true = weak point
    contact: Option<bool>, /// direction of the killing hit (world)
    fall: Option<Vec3>, /// he set a launch pad down: from him to the spot, world axes
    lay: Option<Vec3> }
impl Cue {
    pub fn is_empty(&self) -> bool { *self == Cue::default() }
    /// Call right before `Animator::update`. `yaw` is the yaw the body is drawn with.
    pub fn drive(&mut self, anim: &mut Animator, yaw: f32, held: Option<ItemKind>) {
        anim.set_item(held); if self.is_empty() { return } let c = std::mem::take(self); let local = |d: Vec3| vec3(d.dot(yaw_right(yaw)), d.y, d.dot(yaw_dir(yaw)));
        if let Some(crit) = c.contact { anim.contact(crit) } if let Some((d, k)) = c.flinch { anim.flinch(local(d), k) } if let Some(d) = c.fall { anim.set_hit(local(d)) } if let Some(d) = c.lay { let d = local(d); anim.set_down(vec3(d.x, d.y, -d.z)) }
    }
    fn hit(&mut self, dir: Vec3, k: f32) { if self.flinch.map_or(true, |f| k >= f.1) { self.flinch = Some((dir, k)) } }
}
/// Height of the ground at (x, z) in a figure's own frame, from knee height down. For somebody who has gone down (`lying`) a wall between him and that
/// place counts as high ground: the ray down starts inside the wall and would find the floor below it, and he would fall into the wall.
pub(crate) fn ground_at(phys: &pal_core::phys::PhysWorld, root: Mat4, inv: Mat4, lying: bool, x: f32, z: f32) -> f32 {
    const KNEE: f32 = 0.7;
    let at = root.transform_point3(vec3(x, 0.0, z));
    if lying {
        let (from, to) = (root.w_axis.truncate() + Vec3::Y * KNEE, at + Vec3::Y * KNEE);
        let far = from.distance(to);
        let hit = if far > 0.01 { phys.raycast(from, (to - from) / far, far, |_| false) } else { None };
        if hit.is_some_and(|h| h.nrm.y.abs() < 0.5 && !matches!(h.owner, pal_core::phys::Owner::Terrain)) { return 1.2 }
    }
    // a steep rise is higher than his knees: there the ray starts below the ground and meets nothing
    let rise = || if lying { phys.ground(at.x, at.z).clamp(at.y, at.y + 1.6) } else { at.y };
    let y = phys.raycast(at + Vec3::Y * KNEE, Vec3::NEG_Y, 1.6, |_| false).map_or_else(rise, |h| h.pos.y);
    inv.transform_point3(vec3(at.x, y, at.z)).y
}

/// What the table needs to know about somebody.
#[derive(Clone, Copy, Debug)]
pub struct Who { pub pos: Vec3, pub swinging: bool }

#[derive(Clone, Debug, Default)]
pub struct Feel { /// the last hit: who, where, by whom, how strong. One bullet can report twice (shield, then health).
    last: Option<(ActorId, Vec3, Option<ActorId>, f32)>, /// the last blast, so that what it throws falls away from it and not from the thrower
    blast: Option<(Vec3, f32)>, side: bool, cues: Vec<(ActorId, Cue)>, /// crouched and aiming when last heard, per actor (None: not on foot)
    was: Vec<Option<(bool, bool)>>, /// the tree that was cut through a moment ago
    cut: Option<u32>, /// seconds since the player's own glider opened, until its frame stands
    opened: Option<f32> }
impl Feel {
    /// Once a frame, after its events.
    pub fn tick(&mut self, dt: f32, m: &mut Match, stage: &Stage) { let framed = stage.framed(m.view_of); self.stands(dt, framed, &mut m.rig) }
    /// The stock canopy cracks open at once and gets no second pull.
    fn stands(&mut self, dt: f32, framed: bool, rig: &mut CameraRig) { let Some(t) = &mut self.opened else { return }; *t += dt; if *t >= STANDS_AFTER { self.opened = None; if framed { rig.pulse(&GLIDER_STANDS) } } }
    /// Answer one event. Call for every event of the frame, in order, before the actors are posed and the camera is updated.
    pub fn event(&mut self, e: &GameEvent, m: &mut Match, stage: &mut Stage) {
        let sim = &m.sim; let who = |i: ActorId| sim.actors.get(i as usize).map(|a| Who { pos: a.mv.pos, swinging: a.action.kind == ActionKind::Swing });
        // a punch into a wall does not say whose it was
        let near = |p: Vec3| sim.actors.iter().filter(|a| a.alive && a.action.kind == ActionKind::Swing && a.mv.pos.distance_squared(p) < 16.0).min_by(|a, b| a.mv.pos.distance_squared(p).total_cmp(&b.mv.pos.distance_squared(p))).map(|a| a.id);
        let yaw = if m.live_view() { m.yaw } else { m.viewed().mv.yaw }; let me = m.view_of;
        self.respond(e, me, yaw, &who, &near, &mut m.rig);
        for (i, c) in self.cues.drain(..) { if let Some(a) = stage.actors.get_mut(i as usize) { if let Some((d, k)) = c.flinch { a.cue.hit(d, k) } if let Some(x) = c.contact { a.cue.contact = Some(x || a.cue.contact == Some(true)) } if c.fall.is_some() { a.cue.fall = c.fall } if c.lay.is_some() { a.cue.lay = c.lay } } }
    }
    /// The table itself, free of the match so that it can be tested. Body answers are left in `self.cues`.
    pub fn respond(&mut self, e: &GameEvent, me: ActorId, yaw: f32, who: &dyn Fn(ActorId) -> Option<Who>, swinger: &dyn Fn(Vec3) -> Option<ActorId>, rig: &mut CameraRig) {
        let here = who(me).map_or(Vec3::ZERO, |w| w.pos);
        // a blast explains only the damage reported straight after it
        if !matches!(e, GameEvent::Damage { .. } | GameEvent::ShieldBreak { .. } | GameEvent::Eliminated { .. } | GameEvent::PieceHit { .. } | GameEvent::PieceDestroyed { .. } | GameEvent::Dropped { .. }) { self.blast = None }
        match *e {
            GameEvent::Shot { actor, item, .. } if actor == me => if let Some(mut p) = shot(item) { self.side = !self.side; if self.side { p.roll = -p.roll } rig.pulse(&p) },
            GameEvent::Explosion { pos, radius } => { self.blast = Some((pos, radius)); rig.explosion(pos, radius) }
            GameEvent::Damage { target, by, amount, shield, head, pos } => {
                let Some(t) = who(target) else { return }; let centre = t.pos + Vec3::Y * 1.1;
                let source = self.blast.filter(|b| b.0.distance(centre) < b.1 + 3.0 && by.is_some()).map(|b| b.0).or_else(|| by.filter(|b| *b != target).and_then(|b| who(b)).map(|w| w.pos + Vec3::Y * 1.3));
                let dir = source.map(|s| (centre - s).normalize_or(Vec3::NEG_Y)); let k = saturate(amount / 60.0 + if head { 0.2 } else { 0.0 });
                // the second half of the same hit only adds what is new
                let before = self.last.filter(|l| l.0 == target && l.1 == pos && !shield).map_or(0.0, |l| l.3); let total = saturate(before + k); self.last = Some((target, pos, by, total));
                if let Some(d) = dir { self.cue(target).hit(d, lerp(0.3, 1.0, total)) }
                if target == me { let add = (total - before) / total.max(1e-3); let side = dir.map_or(0.0, |d| -d.dot(yaw_right(yaw))); let k = lerp(0.3, 1.0, total) * add; rig.pulse(&Pulse { push: HURT.push * k, roll: HURT.roll * side * k, zoom: 0.0, trauma: HURT.trauma * k, secs: HURT.secs }) }
                // the pick hit somebody
                if let Some(b) = by.filter(|b| *b != target && who(*b).is_some_and(|w| w.swinging && w.pos.distance(t.pos) < 4.0)) { self.cue(b).contact = Some(head); if b == me { rig.pulse(&HARVEST) } }
            }
            GameEvent::ShieldBreak { actor, .. } => {
                let last = self.last.filter(|l| l.0 == actor); let d = last.and_then(|l| l.2).filter(|b| *b != actor).and_then(|b| Some((who(actor)?.pos - who(b)?.pos).normalize_or(Vec3::NEG_Z))).unwrap_or(Vec3::NEG_Y); self.cue(actor).hit(d, 1.0);
                if actor == me { rig.pulse(&OWN_SHIELD_BROKE) } else if last.and_then(|l| l.2) == Some(me) { rig.pulse(&BROKE_SHIELD) }
            }
            GameEvent::Eliminated { actor, by, .. } => {
                if let Some((v, k)) = by.filter(|b| *b != actor).and_then(|b| Some((who(actor)?.pos, who(b)?.pos))) { let d = self.blast.filter(|b| b.0.distance(v) < b.1 + 3.0).map_or(v - k, |b| v + Vec3::Y - b.0); self.cue(actor).fall = Some(d.normalize_or(Vec3::NEG_Y)) }
                if actor == me { rig.pulse(&FELL) } else if by == Some(me) { rig.pulse(&ELIMINATED) }
            }
            GameEvent::HarvestHit { actor, crit, .. } => { self.cue(actor).contact = Some(crit); if actor == me { self.side = !self.side; let mut p = if crit { WEAK_POINT } else { HARVEST }; if self.side { p.roll = -p.roll } rig.pulse(&p) } }
            GameEvent::PieceHit { pos, .. } => if let Some(a) = swinger(pos) { self.cue(a).contact = Some(false); if a == me { rig.pulse(&HARVEST) } },
            GameEvent::Land { actor, speed, .. } if actor == me => rig.land(speed),
            // a collapse is one rumble, not the sum of its pieces
            GameEvent::PieceDestroyed { pos, .. } => shake_to(rig, BREAK_TRAUMA * saturate(1.0 - pos.distance(here) / BREAK_REACH)),
            // a tree that is cut through only starts to lean here: the shake comes when it lands
            GameEvent::Sandbox(pal_core::sandbox::SandboxEvent::PadPlaced { actor, pos }) => if let Some(w) = who(actor) { self.cue(actor).lay = Some(pos - w.pos) },
            GameEvent::Living(LivingEvent::TreeCrack { object, .. }) => self.cut = Some(object),
            GameEvent::Living(LivingEvent::TreeDown { from, to, crown, speed, .. }) => { let d = to - from; let near = from + d * saturate((here - from).dot(d) / d.length_squared().max(1e-4)); let k = saturate(1.0 - (near.distance(here) - crown).max(0.0) / TREE_REACH) * saturate(speed / 30.0); if k > 0.0 { shake_to(rig, TREE_TRAUMA * k); rig.pulse(&Pulse { push: TREE.push * k, zoom: TREE.zoom * k, ..TREE }) } }
            GameEvent::ObjectDestroyed { object, pos, half, .. } => { let cut = self.cut.take() == Some(object); let k = saturate(half.y / 3.0) * saturate(1.0 - pos.distance(here) / TREE_REACH) * if cut { CUT } else { 1.0 }; if k > 0.0 { shake_to(rig, TREE_TRAUMA * k); rig.pulse(&Pulse { push: TREE.push * k, zoom: TREE.zoom * k, ..TREE }) } }
            GameEvent::TransportJump { actor, .. } if actor == me => rig.pulse(&LEAVE_COURIER),
            GameEvent::GliderOpen { actor, .. } if actor == me => { rig.pulse(&GLIDER); self.opened = Some(0.0) }
            GameEvent::ConsumeEnd { actor, .. } if actor == me => rig.pulse(&HEALED),
            GameEvent::ChestOpened { pos } if pos.distance(here) < 3.5 => rig.pulse(&LOCKER),
            GameEvent::StormWarning { .. } => rig.pulse(&SQUALL_WARNS),
            GameEvent::MatchWon { actor } if actor == me => rig.pulse(&WON),
            _ => {}
        }
    }
    /// Crouching, raising the sights, sliding and brushing through leaves. Once per frame, after the simulation: `audio.body(actor, what, pos, m.view_of)` in `say`.
    pub fn bodies(&mut self, m: &Match, say: &mut dyn FnMut(ActorId, BodySound, Vec3)) {
        let ear = m.viewed().mv.pos;
        for (i, a) in m.sim.actors.iter().enumerate() { let v = &a.mv; let on_foot = a.alive && v.mode == MoveMode::Ground && !v.swimming && v.pos.distance_squared(ear) < HEARD * HEARD;
            self.body(i as ActorId, &Body { on_foot, crouch: v.crouch, aim: a.ads > 0.5, sliding: v.sliding, grounded: v.grounded, crop: v.crop, speed: vec2(v.vel.x, v.vel.z).length(), pos: v.pos }, m.view_of, say) }
    }
    /// One body, free of the match. Somebody who has just come within hearing, landed or stood up from the water makes no sound for the state he is already in.
    pub fn body(&mut self, i: ActorId, b: &Body, me: ActorId, say: &mut dyn FnMut(ActorId, BodySound, Vec3)) {
        let k = i as usize; if self.was.len() <= k { self.was.resize(k + 1, None) }
        if !b.on_foot { self.was[k] = None; return }
        if let Some((crouch, aim)) = self.was[k] { if crouch != b.crouch { say(i, BodySound::Crouch { down: b.crouch }, b.pos) } if aim != b.aim && i == me { say(i, BodySound::Aim { on: b.aim }, b.pos) } }
        self.was[k] = Some((b.crouch, b.aim));
        if b.sliding && b.speed > BRUSH { say(i, BodySound::Slide { speed: b.speed }, b.pos) } else if b.grounded && b.crop > KNEE && b.speed > BRUSH { say(i, BodySound::Foliage { speed: b.speed }, b.pos) }
    }
    fn cue(&mut self, i: ActorId) -> &mut Cue { let k = match self.cues.iter().position(|c| c.0 == i) { Some(k) => k, None => { self.cues.push((i, Cue::default())); self.cues.len() - 1 } }; &mut self.cues[k].1 }
}
/// Raise the shake to at least `t`.
fn shake_to(rig: &mut CameraRig, t: f32) { let now = rig.shake; if t > now { rig.add_trauma(t - now) } }

#[cfg(test)]
mod t {
    use super::*;
    use pal_core::phys::*;
    use pal_move::CamInput;
    const DT: f32 = 1.0 / 60.0;
    /// The viewed player (0) and an opponent (1), eight metres ahead and a little to the right.
    #[derive(Clone)]
    struct Rigged { feel: Feel, rig: CameraRig, anim: [Animator; 2], cue: [Cue; 2], ai: [AnimInput; 2], ci: CamInput }
    const AT: [Vec3; 2] = [Vec3::ZERO, vec3(1.0, 0.0, -8.0)];
    impl Rigged {
        fn new(swing: bool) -> Rigged {
            let mut a = AnimInput { grounded: true, hold: if swing { Hold::Pickaxe } else { Hold::Rifle }, ..Default::default() }; if swing { a.action = ActionKind::Swing; a.action_seq = 1; a.action_t = 0.3 }
            let ci = CamInput { pos: AT[0], yaw: 0.0, pitch: 0.0, mode: MoveMode::Ground, crouch: false, sprint: false, ads: 0.0, scoped: false, building: false, fov_deg: 80.0, kick: Vec2::ZERO, vel: Vec3::ZERO };
            Rigged { feel: Feel::default(), rig: CameraRig::default(), anim: [Animator::new(), Animator::new()], cue: Default::default(), ai: [a, a], ci }
        }
        fn event(&mut self, e: &GameEvent) {
            let s = self.ai[0].action == ActionKind::Swing; self.feel.respond(e, 0, 0.0, &|i| AT.get(i as usize).map(|p| Who { pos: *p, swinging: s && i == 0 }), &|_| s.then_some(0), &mut self.rig);
            for (i, c) in self.feel.cues.drain(..) { self.cue[i as usize] = c }
        }
        fn frame(&mut self, w: &PhysWorld) -> (pal_core::scene::Camera, [Vec<Vec3>; 2]) {
            for i in 0..2 { self.cue[i].drive(&mut self.anim[i], 0.0, None); self.anim[i].update(&self.ai[i], DT, 0, &|_, _| 0.0) }
            (self.rig.update(&self.ci, w, DT), [0, 1].map(|i| self.anim[i].joints.iter().map(|j| j.w_axis.truncate()).collect()))
        }
    }
    fn world() -> PhysWorld { PhysWorld::new(HeightField::flat(65, 4.0, 0.0)) }
    /// What differs from an identical scene without the action, after at most two frames: camera (mm, degrees, % zoom) and the largest joint movement (mm).
    fn answer(swing: bool, act: impl Fn(&mut Rigged)) -> (f32, f32, f32, f32) {
        let w = world(); let mut a = Rigged::new(swing); for _ in 0..40 { a.frame(&w); } let mut b = a.clone(); act(&mut b); let mut r = (0f32, 0f32, 0f32, 0f32);
        for _ in 0..2 { let (x, y) = (a.frame(&w), b.frame(&w)); r.0 = r.0.max(x.0.pos.distance(y.0.pos) * 1e3); r.1 = r.1.max(x.0.rot.angle_between(y.0.rot).to_degrees()); r.2 = r.2.max((y.0.fov_y / x.0.fov_y - 1.0).abs() * 100.0); for i in 0..2 { for (p, q) in x.1[i].iter().zip(&y.1[i]) { r.3 = r.3.max(p.distance(*q) * 1e3) } } } r
    }
    fn hurt(target: ActorId, by: ActorId, head: bool) -> GameEvent { GameEvent::Damage { target, by: Some(by), amount: 30.0, head, shield: false, pos: AT[target as usize] + Vec3::Y * 1.3 } }
    /// The 25 most frequent actions of docs/ADVISOR.md section C: each must change the camera or a body within two frames.
    #[test] fn every_frequent_action_is_answered_within_two_frames() {
        use GameEvent as E; let ev = |s: bool, e: E| answer(s, move |r| r.event(&e)); let act = |k: ActionKind| answer(false, move |r| { r.ai[0].action = k; r.ai[0].action_seq = 9; r.ai[0].action_t = 0.05 });
        let hit = AT[0] + vec3(0.3, 1.2, -1.2);
        let rows: Vec<(&str, (f32, f32, f32, f32))> = vec![
            ("1 sprint", answer(false, |r| { r.ci.sprint = true; r.ci.vel = vec3(0.0, 0.0, -2.0); r.ai[0].sprint = true; r.ai[0].vel_local = vec3(0.0, 0.0, 2.0) })),
            ("2 jump", answer(false, |r| { r.ai[0].grounded = false; r.ai[0].vel_local = vec3(0.0, 8.0, 0.0); r.ai[0].time_in_air = 0.02 })),
            ("3 land", ev(false, E::Land { actor: 0, pos: AT[0], speed: 8.0, surface: Surface::Grass })),
            ("4 harvest hit", ev(true, E::HarvestHit { actor: 0, pos: hit, nrm: Vec3::Z, surface: Surface::Wood, res: Resource::Wood, amount: 5, crit: false })),
            ("5 weak point", ev(true, E::HarvestHit { actor: 0, pos: hit, nrm: Vec3::Z, surface: Surface::Wood, res: Resource::Wood, amount: 10, crit: true })),
            ("6 tree falls", ev(false, E::ObjectDestroyed { object: 0, pos: vec3(0.0, 0.0, -2.0), half: vec3(1.0, 4.0, 1.0), surface: Surface::Wood })),
            ("7 material pickup", ev(false, E::Pickup { actor: 0, item: ItemKind::Wood, rarity: Rarity::Common, pos: AT[0] })),
            ("8 item pickup", ev(false, E::Pickup { actor: 0, item: ItemKind::Smg, rarity: Rarity::Rare, pos: AT[0] })),
            ("9 open locker", ev(false, E::ChestOpened { pos: vec3(0.0, 0.0, -1.5) })),
            ("10 swap", act(ActionKind::Swap)),
            ("11 shot", ev(false, E::Shot { actor: 0, item: ItemKind::AssaultRifle, muzzle: hit, dir: Vec3::NEG_Z })),
            ("12 aim", answer(false, |r| { r.ci.ads = 1.0; r.ai[0].ads = 0.14 })),
            ("13 reload", act(ActionKind::Reload)),
            ("14 hit confirm", ev(false, hurt(1, 0, false))), ("15 head hit", ev(false, hurt(1, 0, true))),
            ("16 break a shield", answer(false, |r| { r.event(&E::Damage { target: 1, by: Some(0), amount: 30.0, head: false, shield: true, pos: AT[1] }); r.event(&E::ShieldBreak { actor: 1, pos: AT[1] }) })),
            ("17 elimination", answer(false, |r| { r.event(&hurt(1, 0, false)); r.event(&E::Eliminated { actor: 1, by: Some(0), item: None, pos: AT[1] }) })),
            ("18 damage taken", ev(false, hurt(0, 1, false))),
            ("19 own shield breaks", ev(false, E::ShieldBreak { actor: 0, pos: AT[0] })),
            ("20 place a piece", act(ActionKind::PlacePiece)), ("21 refused", ev(false, E::BuildDenied { actor: 0 })), ("22 edit", act(ActionKind::EditPiece)),
            ("23 heal done", ev(false, E::ConsumeEnd { actor: 0, item: ItemKind::Medkit, pos: AT[0] })), ("24 squall warning", ev(false, E::StormWarning { secs: 30.0 })), ("25 win", ev(false, E::MatchWon { actor: 0 })) ];
        assert_eq!(rows.len(), 25); let mut silent = vec![];
        for (n, (mm, deg, zoom, joint)) in &rows { println!("{n:<22} camera {mm:6.1} mm {deg:5.2} deg {zoom:5.2} %   body {joint:6.1} mm"); if *mm < 5.0 && *deg < 0.05 && *zoom < 0.4 && *joint < 5.0 { silent.push(*n) } }
        // 7 and 8 wait for a hand reach in Animator; 21 is answered by HUD and sound only, by design (FEEL.md BLD-3)
        assert_eq!(silent, ["7 material pickup", "8 item pickup", "21 refused"], "actions nobody answers");
    }
    #[test] fn hits_push_the_right_way() {
        let (mut r, w) = (Rigged::new(false), world()); r.event(&hurt(0, 1, false)); let d = r.cue[0].flinch.unwrap().0; assert!(d.z > 0.9, "a shot from ahead pushes back: {d}");
        // a blast to the left, thrown by somebody ahead, pushes to the right; an ordinary shot afterwards does not
        r.event(&GameEvent::Explosion { pos: vec3(-3.0, 0.5, 0.0), radius: 4.0 }); r.event(&hurt(0, 1, false)); assert!(r.cue[0].flinch.unwrap().0.x > 0.9);
        r.event(&GameEvent::Shot { actor: 1, item: ItemKind::Smg, muzzle: AT[1], dir: Vec3::Z }); r.event(&hurt(0, 1, false)); assert!(r.cue[0].flinch.unwrap().0.z > 0.9); r.frame(&w); assert!(r.cue[0].is_empty());
        // the camera tips away from the side the hit came from
        let roll = |x: f32| { let mut r = Rigged::new(false); r.frame(&world()); r.feel.respond(&hurt(0, 1, false), 0, 0.0, &|i| Some(Who { pos: if i == 0 { Vec3::ZERO } else { vec3(x, 0.0, 0.0) }, swinging: false }), &|_| None, &mut r.rig); r.rig.shake = 0.0; (r.frame(&world()).0.rot * Vec3::X).y }; assert!(roll(8.0) > 0.002 && roll(-8.0) < -0.002, "{} {}", roll(8.0), roll(-8.0));
    }
    /// Losing one's own shield is the loudest moment short of elimination: bigger than any landing that does no damage.
    #[test] fn own_shield_break_beats_every_harmless_landing() {
        let peak = |e: GameEvent| { let w = world(); let mut r = Rigged::new(false); for _ in 0..5 { r.frame(&w); } r.event(&e); r.rig.shake };
        let land = |h: f32| peak(GameEvent::Land { actor: 0, pos: Vec3::ZERO, speed: (2.0 * pal_move::GRAVITY * h).sqrt(), surface: Surface::Grass }); let (own, ten) = (peak(GameEvent::ShieldBreak { actor: 0, pos: Vec3::ZERO }), land(10.0)); println!("shake shown: own shield {:.2}, 10 m landing {:.2}", own * own, ten * ten); assert!(own * own > 2.0 * ten * ten);
    }
    #[test] fn a_tree_shakes_when_it_lands_not_when_it_is_cut() {
        let down = |x: f32, speed: f32| GameEvent::Living(LivingEvent::TreeDown { object: 4, from: vec3(x, 0.0, 0.0), to: vec3(x, 0.0, -9.0), crown: 2.0, speed, surface: Surface::Grass, leaf: None }); let gone = GameEvent::ObjectDestroyed { object: 4, pos: vec3(0.0, 4.0, -2.0), half: vec3(1.0, 4.0, 1.0), surface: Surface::Wood }; let crack = GameEvent::Living(LivingEvent::TreeCrack { object: 4, pos: vec3(0.0, 1.0, -2.0), dir: Vec3::X, height: 9.0, radius: 0.3 });
        let size = |r: (f32, f32, f32, f32)| r.0 + r.1 + r.2; let land = size(answer(false, |r| r.event(&down(3.0, 30.0)))); let cut = size(answer(false, |r| { r.event(&crack); r.event(&gone) })); let plain = size(answer(false, |r| r.event(&gone))); let far = size(answer(false, |r| r.event(&down(40.0, 30.0))));
        println!("landing {land:.3}, last blow {cut:.3}, other object {plain:.3}, far away {far:.3}"); assert!(land > cut * 1.5 && plain > cut * 1.5 && far < 0.01, "{land} {cut} {plain} {far}") }
    /// Only a glider with a frame pulls twice, and once per opening.
    #[test] fn the_frame_of_a_glider_pulls_a_second_time() {
        for framed in [false, true] { let mut r = Rigged::new(false); r.event(&GameEvent::GliderOpen { actor: 0, pos: Vec3::ZERO }); r.rig.shake = 0.0; let mut hits = vec![];
            for n in 0..120 { r.rig.shake = 0.0; r.feel.stands(1.0 / 60.0, framed, &mut r.rig); if r.rig.shake > 0.0 { hits.push(n) } }
            assert!(if framed { hits.len() == 1 && (23..26).contains(&hits[0]) } else { hits.is_empty() }, "framed {framed}: {hits:?}") }
    }
    #[test] fn others_do_not_move_the_camera() {
        for e in [GameEvent::Shot { actor: 1, item: ItemKind::PumpShotgun, muzzle: AT[1], dir: Vec3::Z }, GameEvent::Land { actor: 1, pos: AT[1], speed: 25.0, surface: Surface::Grass }, GameEvent::GliderOpen { actor: 1, pos: AT[1] }, GameEvent::Eliminated { actor: 1, by: None, item: None, pos: AT[1] }] { let r = answer(false, |r| r.event(&e)); assert!(r.0 < 0.01 && r.1 < 0.03 && r.2 < 0.01, "{e:?}: {r:?}") }
    }
    #[test] fn bodies_speak_once_per_change_and_only_nearby() {
        use BodySound::*; let mut f = Feel::default(); let mut on = |f: &mut Feel, i: ActorId, b: Body| { let mut v = vec![]; f.body(i, &b, 0, &mut |_, s, _| v.push(s)); v };
        let b = Body { on_foot: true, grounded: true, ..Default::default() }; let down = Body { crouch: true, ..b };
        assert!(on(&mut f, 0, down).is_empty(), "arriving crouched is silent"); assert!(on(&mut f, 0, down).is_empty()); assert_eq!(on(&mut f, 0, b), [Crouch { down: false }]); assert!(on(&mut f, 0, b).is_empty());
        assert_eq!(on(&mut f, 0, Body { aim: true, ..b }), [Aim { on: true }]); assert_eq!(on(&mut f, 0, b), [Aim { on: false }]);
        on(&mut f, 3, b); assert!(on(&mut f, 3, Body { aim: true, ..b }).is_empty(), "other people's sights are not heard"); assert_eq!(on(&mut f, 3, down), [Crouch { down: true }]);
        on(&mut f, 3, Body { on_foot: false, ..b }); assert!(on(&mut f, 3, b).is_empty(), "coming back within hearing is no change");
        let wheat = Body { crop: 1.2, speed: 4.0, ..b }; assert_eq!(on(&mut f, 0, wheat), [Foliage { speed: 4.0 }]); assert!(on(&mut f, 0, Body { speed: 0.1, ..wheat }).is_empty(), "standing still is silent"); assert!(on(&mut f, 0, Body { crop: 0.2, ..wheat }).is_empty());
        assert!(on(&mut f, 0, Body { grounded: false, ..wheat }).is_empty()); assert_eq!(on(&mut f, 0, Body { grounded: false, sliding: true, speed: 9.0, ..b }), [Slide { speed: 9.0 }]);
    }
}

#[cfg(test)]
mod fallen_tests;
