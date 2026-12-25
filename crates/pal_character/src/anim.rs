//! Per-actor animation. Pipeline each frame: gait (planted feet) -> pelvis -> upper body & weapon -> limb IK -> dangles -> inertialisation -> palette.
//! Everything is authored in this crate: curves, poses and timings in `anim_gait`, `anim_upper`, `anim_modes`.
use pal_core::{math::*, skeleton::*, *};
#[path = "anim_calls.rs"] mod anim_calls;
#[path = "anim_stand.rs"] mod anim_stand;
#[path = "anim_strike.rs"] mod anim_strike;
#[path = "anim_solve.rs"] mod anim_solve;
#[path = "anim_dangles.rs"] mod anim_dangles;
#[path = "anim_down.rs"] mod anim_down;
#[cfg(test)] #[path = "anim_down_tests.rs"] mod anim_down_tests;
#[path = "anim_fall.rs"] mod anim_fall;
#[cfg(test)] #[path = "anim_fall_tests.rs"] mod anim_fall_tests;
#[path = "anim_flinch.rs"] mod anim_flinch;
#[cfg(test)] #[path = "anim_flinch_tests.rs"] mod anim_flinch_tests;
#[path = "anim_gait.rs"] mod anim_gait;
#[cfg(test)] #[path = "anim_shot_tests.rs"] mod anim_shot_tests;
#[path = "anim_guns.rs"] mod anim_guns;
#[cfg(test)] #[path = "anim_guns_tests.rs"] mod anim_guns_tests;
#[path = "anim_grip.rs"] mod anim_grip;
#[cfg(test)] #[path = "anim_grip_tests.rs"] mod anim_grip_tests;
#[path = "anim_lay.rs"] mod anim_lay;
#[cfg(test)] #[path = "anim_lay_tests.rs"] mod anim_lay_tests;
#[path = "anim_lie.rs"] mod anim_lie;
#[cfg(test)] #[path = "anim_lie_tests.rs"] mod anim_lie_tests;
#[path = "anim_math.rs"] mod anim_math;
#[path = "anim_menu.rs"] mod anim_menu;
#[cfg(test)] #[path = "anim_menu_tests.rs"] mod anim_menu_tests;
#[path = "anim_modes.rs"] mod anim_modes;
#[path = "anim_sky.rs"] mod anim_sky;
#[cfg(test)] #[path = "anim_sky_tests.rs"] mod anim_sky_tests;
#[path = "anim_snap.rs"] mod anim_snap;
#[cfg(test)] #[path = "anim_snap_tests.rs"] mod anim_snap_tests;
#[path = "anim_swim.rs"] mod anim_swim;
#[path = "anim_pack.rs"] mod anim_pack;
#[cfg(test)] #[path = "anim_pack_tests.rs"] mod anim_pack_tests;
#[path = "anim_plunge.rs"] mod anim_plunge;
#[cfg(test)] #[path = "anim_plunge_tests.rs"] mod anim_plunge_tests;
#[path = "anim_fish.rs"] mod anim_fish;
#[path = "anim_hook.rs"] mod anim_hook;
#[cfg(test)] #[path = "anim_hook_tests.rs"] mod anim_hook_tests;
#[cfg(test)] #[path = "anim_fish_tests.rs"] mod anim_fish_tests;
#[path = "anim_ride.rs"] mod anim_ride;
#[path = "anim_slide.rs"] mod anim_slide;
#[cfg(test)] #[path = "anim_slide_tests.rs"] mod anim_slide_tests;
#[cfg(test)] #[path = "anim_ride_tests.rs"] mod anim_ride_tests;
#[path = "anim_seat.rs"] mod anim_seat;
#[cfg(test)] #[path = "anim_tests.rs"] mod anim_tests;
#[path = "anim_swing.rs"] mod anim_swing;
#[cfg(test)] #[path = "anim_swing_tests.rs"] mod anim_swing_tests;
#[path = "anim_trunk.rs"] mod anim_trunk;
#[path = "anim_upper.rs"] mod anim_upper;
#[path = "emote.rs"] mod emote;
#[path = "emote_make.rs"] mod emote_make;
#[path = "emote_props.rs"] mod emote_props;
#[path = "emote_things.rs"] mod emote_things;
pub use emote_props::{register_emote_props, EmoteProp};
#[cfg(test)] #[path = "emote_tests.rs"] mod emote_tests;
pub use anim_gait::cycle_length;
pub use anim_guns::{Dropped, Fore, GunRig, PartPose, RigPart, Role, BOLT_HOME, MAG_IN, MAG_OUT, PARTS};
use anim_guns::{finger_turn, Works};
pub use anim_sky::{GliderAir, GLIDER_HANDS};
pub use anim_menu::{MenuCarry, MenuGesture};
pub use anim_pack::BackRoom;
pub use anim_swim::Swim;
pub use anim_upper::{HIT_STOP, SWING_HIT_T, THROW_RELEASE_T};
use anim_gait::*;
use anim_math::*;
use anim_modes::*;
use anim_seat::Seated;
use anim_swim::Swimmer;
use anim_upper::*;
use anim_solve::*;
use std::f32::consts::TAU;

const NJ: usize = JN;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Base { Ground, Air, Swim, Seat, Ride, Hook, Down, Slide, Mode(MoveMode) }

/// Critically damped offset from the authored pose. Whenever the target jumps, the jump is absorbed here and decays, carrying over velocity.
#[derive(Clone, Copy, Debug)]
struct Inert { x: Vec3, v: Vec3, k: f32 }
impl Inert { const ZERO: Inert = Inert { x: Vec3::ZERO, v: Vec3::ZERO, k: 1.0 };
    fn decay(&mut self, dt: f32) { let j = self.v + self.x * self.k; let e = (-self.k * dt).exp(); self.x = (self.x + j * dt) * e; self.v = (self.v - j * self.k * dt) * e; }
    fn live(&self) -> bool { self.x.length_squared() > 1e-8 } }

/// How fast the head of the pickaxe may turn about the haft as it comes off the struck point, rad/s.
const LEAVE: f32 = 20.0;
/// Per-actor animation state. Procedural/keyframed poses blended by a layered state machine.
/// Seconds after which a fallen body has settled in every joint.
const REST: f32 = 3.0;
#[derive(Clone)]
pub struct Animator { /// model-space skinning matrices (pose * inverse bind)
    pub palette: Vec<Mat4>, pub prev_palette: Vec<Mat4>, /// model-space joint transforms
    pub joints: Vec<Mat4>,
    gait: Gait, upper: Upper, modes: Modes, base: Base, base_t: f32, time: f32, first: bool, seed: f32,
    yaw: f32, hold: Hold, action: ActionKind, seq: u32, celebrate: f32, celebrate_t: f32,
    crouch: Spring, squash: Spring, /// how fast the knees give and come back (Hz), and how much of a landing was a hard one (0..1, from about 6 m)
    give: f32, heavy: f32, sprint: f32, lag: Vec2, lean: Vec2, bank: f32, reach: f32, gnd: f32, vy: f32, shift: f32, over: Vec2, brake: Spring, bdir: Vec2, vz: Vec3,
    /// pulled along by the grappler
    lay: anim_lay::Lay,
    snap: anim_snap::Snap,
    power: f32, /// (`power`: strength of the last hit, for the fall)
    hooked: anim_hook::Hooked,
    ladder: Option<f32>,
    /// `detail` of the last full update of somebody who lies still
    laid: Option<u8>,
    /// far away one blend carries the whole body: what is left of it and how fast it goes, 1/s. `None` near by, where every joint has its own (`ofs`)
    far: Option<(f32, f32)>,
    works: Works, spin: f32, left: Option<Vec3>, sight: Option<f32>, pending: Option<f32>, hit: Option<(Vec3, f32)>,
    back: [[Spring; 2]; 3], hair: [Spring; 2],
    out: [Quat; NJ], tgt: [Quat; NJ], omega: [Vec3; NJ], ofs: [Inert; NJ], hofs: Inert, hout: Vec3, htgt: Vec3, hvel: Vec3, /// model-space foot rotations shown last frame, valid when `soled`
    sole: [Quat; 2], soled: bool, rush: f32, /// 0..1, how far he has leaned into a run straight ahead
    press: f32, fresh: f32, water: Option<Swim>, swim: Swimmer, armed: f32, seat: Option<pal_core::vehicle::SeatPose>, seated: Seated, body: Option<pal_core::sandbox::BodyPose>, ride: anim_ride::Ride, fish: anim_fish::Angler, plunge: anim_plunge::Plunge, slide: anim_slide::Slide,
    /// a blow: its target, how far the step into it has come (0..1), where it goes, how long nothing has been struck
    target: Option<Vec3>, step: f32, lunge: Vec2, calm: f32, gait_lunge: bool, menu: anim_menu::Menu, downed: anim_down::Down, emote: emote::Performer, /// how far the tool is being held off his own head and legs
    given: Option<Vec2>, shove: Vec3, steered: bool, drove: f32, roll: f32, /// how far the left hand lies round the haft (rad)
    round: f32, /// how the tool lay in the right fist last
    slip: Option<Quat>, /// how it lay against its free arc when it left the struck point
    leave: Option<Quat>, arms: Arms,
}
impl Default for Animator { fn default() -> Self { Self::new() } }

/// The joints after `Weapon` are the right index finger, and nothing else may come there without a change here. Whoever says nothing about it gets the movement of the other fingers.
fn trigger_finger(g: &mut [Quat; NJ]) { for j in J::Weapon as usize + 1..NJ { let par = JOINTS[j].1 as usize; let like = if par == J::HandR as usize { J::FingersR } else { J::Fingers2R } as usize; g[j] = (g[par] * g[JOINTS[like].1 as usize].conjugate() * g[like]).normalize(); } }

/// A ball round all of `TOOL_POINTS`: middle and radius
const TOOL_BALL: (Vec3, f32) = (vec3(0.0, 0.15, 0.0), 0.45);
/// How deep the tool (palm at `o`, turned by `q`) is in the head or in a leg at worst, and the way out of there. Head: middle and radius; legs: both ends of a bone and the radius. No deeper than `least`: `(least, 0)`.
fn in_the_way(o: Vec3, q: Quat, head: (Vec3, f32), legs: &[(Vec3, Vec3, f32); 4], least: f32) -> (f32, Vec3) {
    // from the middle of the tool most of it is seen to be out of reach
    let ball = o + q * TOOL_BALL.0; let to = |x: Vec3, (a, e, l): (Vec3, Vec3, f32)| x - a - e * ((x - a).dot(e) / l).clamp(0.0, 1.0); let within = |d: Vec3, r: f32| d.length_squared() < r * r * 1.0001; // a tool pushed out lies right on the limit: the length decides there, not its square
    let bones = legs.map(|(a, b, _)| { let e = b - a; (a, e, e.length_squared().max(1e-6)) }); let up = within(ball - head.0, head.1 + TOOL_BALL.1); let near: [bool; 4] = std::array::from_fn(|n| within(to(ball, bones[n]), legs[n].2 + TOOL_BALL.1));
    let mut most = (least, Vec3::ZERO); if !up && near == [false; 4] { return most }
    for v in TOOL_POINTS { let x = o + q * v;
        if up { let d = x - head.0; if within(d, head.1) { let l = d.length(); if head.1 - l > most.0 { most = (head.1 - l, vec3(d.x, d.y * 0.5, d.z - 0.05).normalize_or(Vec3::NEG_Z)) } } }
        for n in 0..4 { if near[n] { let (d, r) = (to(x, bones[n]), legs[n].2); if within(d, r) { let l = d.length(); if r - l > most.0 { most = (r - l, vec3(d.x, 0.15, d.z - 0.05).normalize_or(Vec3::NEG_Z)) } } } } } most
}
/// Garbage in must not poison the springs.
fn sanitize(i: &AnimInput) -> AnimInput { let f = |x: f32, m: f32| if x.is_finite() { x.clamp(-m, m) } else { 0.0 }; let v = i.vel_local; AnimInput { vel_local: vec3(f(v.x, 80.0), f(v.y, 80.0), f(v.z, 80.0)), yaw: if i.yaw.is_finite() { i.yaw } else { 0.0 }, aim_pitch: f(i.aim_pitch, 1.55), yaw_rate: f(i.yaw_rate, 30.0), ads: f(i.ads, 1.0).max(0.0), time_in_air: f(i.time_in_air, 1e4).max(0.0), land_impact: f(i.land_impact, 60.0).max(0.0), action_t: f(i.action_t, 1.0).max(0.0), slope: f(i.slope, 1.2), ..*i } }

impl Animator {
    pub fn set_ladder(&mut self, rise: Option<f32>) { self.ladder = rise.filter(|r| r.is_finite()) }
    pub fn new() -> Self {
        Animator { ladder: None, palette: vec![Mat4::IDENTITY; JN], slip: None, leave: None, prev_palette: vec![Mat4::IDENTITY; JN], joints: JOINTS.iter().map(|j| Mat4::from_translation(j.2)).collect(),
            lay: Default::default(),
            snap: Default::default(),
            power: 0.4,
            hooked: Default::default(),
            laid: None,
            far: None,
            gait: Gait::new(), upper: Upper::new(), modes: Modes::default(), base: Base::Ground, base_t: 9.0, time: 0.0, first: true, seed: 0.0, yaw: 0.0, hold: Hold::Empty, action: ActionKind::None, seq: 0, celebrate: 0.0, celebrate_t: 0.0,
            crouch: Spring::default(), squash: Spring::default(), give: 2.7, heavy: 0.0, sprint: 0.0, lag: Vec2::ZERO, lean: Vec2::ZERO, bank: 0.0, reach: 0.0, gnd: 0.0, vy: 0.0, shift: 0.0, over: Vec2::ZERO, brake: Spring::default(), bdir: Vec2::ZERO, vz: Vec3::ZERO, works: Works::default(), spin: 0.0, left: None, sight: None, pending: None, hit: None,
            back: Default::default(), hair: Default::default(), out: [Quat::IDENTITY; NJ], tgt: [Quat::IDENTITY; NJ], omega: [Vec3::ZERO; NJ], ofs: [Inert::ZERO; NJ], hofs: Inert::ZERO, hout: bp(J::Hips), htgt: bp(J::Hips), hvel: Vec3::ZERO, sole: [Quat::IDENTITY; 2], soled: false, rush: 0.0, press: 0.0, fresh: 1.0, water: None, swim: Swimmer::default(), armed: 0.0, seat: None, seated: Seated::default(), body: None, downed: Default::default(), ride: Default::default(), fish: Default::default(), plunge: Default::default(), slide: Default::default(), target: None, step: 0.0, lunge: Vec2::ZERO, calm: 9.0, gait_lunge: false, menu: Default::default(), emote: Default::default(), given: None, shove: Vec3::ZERO, steered: false, drove: 0.0, roll: 0.0, round: 0.0, arms: (Quat::IDENTITY, [Vec3::NEG_Y; 2], [Vec3::NEG_Y; 2], [[Quat::IDENTITY; 3]; 2]) }
    }

    /// Absorb the coming pose jump. `half` = half-life in seconds.
    fn soften(&mut self, half: f32) { let k = 1.386 / half.max(0.005); self.pending = self.pending.map_or(Some(k), |p: f32| Some(p.min(k))); }

    /// `update` for somebody in a vehicle. The model root is `SeatPose::pos`/`rot`; `i.yaw` stays the world aim. `detail` as in `update`.
    /// The first `update` after it blends back to standing.
    pub fn update_seated(&mut self, i: &AnimInput, s: &pal_core::vehicle::SeatPose, dt: f32, detail: u8) { self.seat = Some(*s); self.update(i, dt, detail, &|_, _| 0.0); self.seat = None; }
    /// `detail`: 0 full (IK, secondary motion), 1 reduced, 2 cheap (far). `ground(x,z)->y` in model space for foot IK.
    pub fn update(&mut self, i: &AnimInput, dt: f32, detail: u8, ground: &dyn Fn(f32, f32) -> f32) {
        self.prev_palette.copy_from_slice(&self.palette);
        if !self.first && !(dt > 1e-6) { return }
        let dt = if dt.is_finite() { dt.clamp(1e-4, 0.25) } else { 1.0 / 60.0 };
        let i = &sanitize(i); if self.first { self.yaw = i.yaw; self.hold = i.hold; self.seq = i.action_seq; self.action = i.action; self.seed = hash2((i.yaw * 1e4) as i32, (i.vel_local.x * 1e3) as i32, 11); self.time = self.seed * 40.0; self.upper.seed = self.seed; self.crouch.x = i.crouch as u8 as f32; }
        // whoever has come to rest stays as he lies, until the ground goes away or he is drawn with another detail
        let rests = i.mode == MoveMode::Dead && i.grounded && self.base == Base::Mode(MoveMode::Dead) && self.base_t > REST && i.vel_local.length() < 0.02 && self.modes.fall.asleep(); if rests && self.laid == Some(detail) { self.yaw = i.yaw; return } self.laid = rests.then_some(detail);
        if let Some(h) = &mut self.hit { h.1 += dt } self.time += dt; let dyaw = wrap_angle(i.yaw - self.yaw); self.yaw = i.yaw; let v3 = vec3(i.vel_local.x, i.vel_local.y, -i.vel_local.z); let v = vec2(v3.x, v3.z); let speed = v.length();
        // --- a gesture: empty hands, no action, and the whole body flows into it and out of it
        let performs = i.emote.filter(|_| i.mode == MoveMode::Ground && i.grounded && self.water.is_none() && self.seat.is_none()); if self.emote.follow(performs, &self.gait, dt) { if performs.is_none() { self.gait.release() } self.soften(if performs.is_some() { emote::BEGIN } else { emote::END }) }
        let quiet = AnimInput { hold: Hold::Empty, action: ActionKind::None, sprint: false, crouch: false, ads: 0.0, ..*i }; let i = if performs.is_some() { &quiet } else { i };
        // --- events
        if i.hold != self.hold { self.hold = i.hold; self.soften(0.055); }
        if i.action_seq != self.seq || i.action != self.action { let quiet = i.action == ActionKind::Fire || (i.action == ActionKind::None && matches!(self.action, ActionKind::Fire | ActionKind::Swap | ActionKind::Reload | ActionKind::Swing)) || (i.action == ActionKind::Swing && self.upper.swing.ready()); let restart = i.action == self.action; if !quiet { self.soften(if restart { 0.035 } else { 0.05 }) }
            if i.action == ActionKind::Fire { self.works.fired() } if i.action != ActionKind::None { self.upper.begin(i.action, i.hold, i.action_seq) } self.seq = i.action_seq; self.action = i.action; }
        // --- base state
        let air = !i.grounded && (self.base == Base::Air || i.time_in_air > 0.07 || v3.y > 1.5); let (hang, taut) = (anim_ride::line(self.body), anim_hook::taut(self.body)); let want = match i.mode { m if self.seat.is_some() && m != MoveMode::Dead => Base::Seat, MoveMode::Ground if i.down.is_some() => Base::Down, MoveMode::Ground if hang.is_some() => Base::Ride, MoveMode::Ground if taut.is_some() => Base::Hook, MoveMode::Ground if i.slide > 0.0 && !self.water.is_some_and(|w| w.afloat) => Base::Slide, MoveMode::Ground => if self.water.is_some_and(|w| w.afloat) && !(air && v3.y > 1.5) { Base::Swim } else if air { Base::Air } else { Base::Ground }, m => Base::Mode(m) };
        if want != self.base {
            let half = match (self.base, want) { (_, Base::Down) => 0.07, (Base::Down, _) => 0.10, (_, Base::Ride | Base::Hook) => 0.055, (Base::Hook, Base::Mode(MoveMode::Dead)) => 0.11, (Base::Hook, Base::Air) => 0.09, (Base::Hook, _) => 0.055, (_, Base::Slide) => 0.054, (Base::Slide, Base::Ground) => 0.085, (Base::Slide, Base::Air) => 0.065, (Base::Ride, Base::Mode(MoveMode::Dead)) => 0.045, (Base::Ride, _) => 0.05, (_, Base::Seat) => 0.07, (Base::Seat, _) => 0.10, (Base::Air, Base::Swim) => 0.05, (_, Base::Swim) => 0.11, (Base::Swim, Base::Ground) => 0.13, (Base::Swim, Base::Air) => 0.075, (Base::Ground, Base::Air) => 0.05, (Base::Air, Base::Ground) => 0.035, (_, Base::Mode(MoveMode::Dead)) => 0.045, (Base::Mode(MoveMode::Transport), _) | (_, Base::Mode(MoveMode::Transport)) => 0.09, (Base::Mode(MoveMode::Skydive), Base::Mode(MoveMode::Glide)) => 0.07, (_, Base::Mode(_)) => 0.13, (Base::Mode(_), _) => 0.08, _ => 0.05 };
            self.swim.dolphin = self.base == Base::Swim && want == Base::Air && speed > 6.0 && v3.y > 0.0;
            self.soften(half); if want == Base::Air { self.gait.takeoff() }
            if want == Base::Seat { self.seated.enter() } if let (Base::Down, Some(d)) = (want, i.down) { self.downed.enter(d, !self.first) } if self.base == Base::Ride { self.upper.loose = 0.25 } if self.base == Base::Slide { self.slide.rise(&mut self.gait, [J::FootL, J::FootR].map(|j| self.joints[j as usize].w_axis.truncate()), i.sprint.then_some(v)) } if want == Base::Slide { self.slide.enter(v, self.lean.length(), i, self.upper.aimed) } if want == Base::Hook { self.hooked.enter() } if want == Base::Ride { self.ride.enter(vec2(self.vz.x, self.vz.z)) }
            if want == Base::Swim { let fell = if self.base == Base::Air || matches!(self.base, Base::Mode(_)) { self.vy.min(v3.y).min(-i.land_impact) } else { 0.0 }; self.swim.enter(v, fell) }
            if want == Base::Ground && matches!(self.base, Base::Swim | Base::Seat) { self.gait.land(speed) } else if want == Base::Ground { self.gait.land(speed); let hit = i.land_impact.max(-self.vy).max(if matches!(self.base, Base::Mode(MoveMode::Glide)) { 8.5 } else { 0.0 }).min(24.0); self.heavy = smoothstep(15.5, 19.0, hit); self.give = if matches!(self.base, Base::Mode(MoveMode::Glide)) { lerp(2.2, 3.6, smoothstep(9.0, 12.0, hit)) } else { lerp(3.6, 2.0, self.heavy) }; self.squash.v += hit * lerp(lerp(2.1, 2.45, smoothstep(8.0, 15.0, hit)), 2.1, self.heavy); }
            if let Base::Mode(m) = want { self.modes.sky.enter(m, v3, i.yaw); if m == MoveMode::Dead { self.modes.fall = anim_fall::Fall::begin(anim_fall::Blow { from: self.base, vel: self.vz, seed: self.seed, hit: self.hit.filter(|h| h.1 < 0.5).map(|h| h.0), power: self.power, grounded: i.grounded }, ground) } } self.base = want; self.base_t = 0.0;
        }
        if want == Base::Mode(MoveMode::Dead) { self.modes.fall.track(i.grounded, v3, self.base_t > 0.0, ground, dt) } self.base_t += dt; self.vy = v3.y; self.vz = damp3(self.vz, v3, 14.0, dt); let grounded = self.base == Base::Ground;
        // --- shared signals
        self.crouch.update(i.crouch as u8 as f32, 4.2, 0.85, dt); let crouch = saturate(self.crouch.x); let sq = self.squash.update(0.0, self.give, 0.72, dt).clamp(-0.2, 1.15); let moving_fwd = v.y < -0.5 * speed.max(0.1);
        self.sprint = damp(self.sprint, (i.sprint && speed > 4.5 && moving_fwd && i.mode == MoveMode::Ground && !i.crouch) as u8 as f32, 10.0, dt); let sprint = self.sprint;
        let cel = i.action == ActionKind::Celebrate && i.mode == MoveMode::Ground; self.celebrate_t = if cel { self.celebrate_t + dt } else if self.celebrate < 0.01 { 0.0 } else { self.celebrate_t + dt }; self.celebrate = if cel { damp(self.celebrate, 1.0, 9.0, dt) } else { (self.celebrate - dt / 1.15).max(0.0) };
        self.strike(i, dt, detail); self.upper.ground = if i.crouch && detail == 0 && i.grounded && self.upper.gun.is_some() { let x = self.weapon_xform(); let (o, d) = (x.w_axis, x.transform_vector3(Vec3::NEG_Z)); let d = vec2(d.x, d.z).normalize_or_zero(); ((ground(o.x + d.x * 0.8, o.z + d.y * 0.8) - ground(o.x, o.z)) / 0.8).atan() } else { i.slope }; self.upper.tick(i, sprint, dt); self.lay.tick(self.upper.aimed > 0.1 || !matches!(i.action, ActionKind::None | ActionKind::Swap) || !matches!(i.hold, Hold::Empty | Hold::Throwable), dt); if self.menu.on() { self.upper.hush() }
        let mut rig = Rig::default();
        if let Base::Mode(m) = self.base { let near = if m == MoveMode::Glide && detail == 0 { Some(-ground(0.0, 0.0)).filter(|h| (0.02..0.9).contains(h)) } else { None }; self.modes.pose(&mut rig, i, v3, self.base_t, near, self.time, dt); if m == MoveMode::Dead { self.modes.fall.settle(&mut rig, v3, self.base_t, ground, dt) } let h = matches!(i.hold, Hold::Empty) || i.mode == MoveMode::Skydive || i.mode == MoveMode::Glide; if !h { let b = binds(); let href = hand_rot(R, vec3(-0.13, -0.17, -0.97), vec3(-1.0, 0.0, 0.1)); rig.wq = href.conjugate(); rig.wt = b.h0[R] * 0.078 + b.p0[R] * def(i.hold).thick; } self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Seat, Some(s)) = (self.base, self.seat) { self.seated.pose(&mut rig, &mut self.upper, i, &s, self.time, self.left, self.sight, dt); if s.role == pal_core::vehicle::SeatRole::Driver && i.hold != Hold::Empty { self.swim.sling = 1.0 } else { self.swim.sling = 0.0 }
            self.lag = Vec2::ZERO; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Hook, Some(to)) = (self.base, taut) { self.hooked.pose(&mut rig, &mut self.upper, i, to, self.vz, self.time, self.left, dt); self.swim.sling = damp(self.swim.sling, 0.0, 9.0, dt); self.lag = v; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Down, Some(d)) = (self.base, i.down) { self.downed.pose(&mut rig, d, v, dyaw, self.time, dt, self.first, ground); self.crouch = Spring { x: 1.0, ..Default::default() };
            // the gun stays in the hand until the ground needs it
            if self.downed.armed() && i.hold != Hold::Empty { let b = binds(); rig.wq = hand_rot(R, vec3(-0.13, -0.17, -0.97), vec3(-1.0, 0.0, 0.1)).conjugate(); rig.wt = b.h0[R] * 0.078 + b.p0[R] * def(i.hold).thick } else { self.swim.sling = damp(self.swim.sling, 1.0, 14.0, dt) }
            self.lag = v; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Ride, Some(h)) = (self.base, hang) { self.ride.pose(&mut rig, &mut self.upper, i, h, self.time, self.seed, self.left, self.sight, dt); self.swim.sling = damp(self.swim.sling, 0.0, 9.0, dt); self.lag = v; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if self.base == Base::Slide { self.slide.pose(&mut rig, &mut self.upper, i, v, self.time, self.left, self.sight, ground, dt); self.swim.sling = damp(self.swim.sling, 0.0, 9.0, dt); self.lag = v; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = self.slide.hip_yaw(); for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Swim, Some(w)) = (self.base, self.water) {
            // hands free: the item is stowed and both arms swim. Aiming or acting: upright, the legs keep treading and the weapon layer has the arms
            let busy = self.upper.aimed > 0.25 || !matches!(i.action, ActionKind::None | ActionKind::Swap); let was = self.armed > 0.5; self.armed = damp(self.armed, busy as u8 as f32, if busy { 16.0 } else { 6.0 }, dt); let on = self.armed > 0.5; if on != was { self.soften(0.09) }
            self.swim.pose(&mut rig, i, &w, v, dyaw, self.base_t, self.time, self.seed, self.armed, dt);
            if on { let st = Stride::default(); let ctx = Ctx { i, st: &st, time: self.time, hip_yaw: 0.0, lean: Vec2::ZERO, hip_roll: 0.0, left: self.left, sight: self.sight, air: 0.0, vy: 0.0, squash: 0.0, lead: 1.0, go: 0.0 }; self.upper.pose(&mut rig, &ctx) }
            self.swim.sling = damp(self.swim.sling, !on as u8 as f32, 11.0, dt); self.lag = v; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = self.swim.head.clamp(-1.35, 1.35); for f in &mut self.gait.feet { f.planted = false }
        }
        else if self.base == Base::Air && self.swim.dolphin && self.base_t < 0.85 && i.ads < 0.05 && matches!(i.action, ActionKind::None | ActionKind::Swap) {
            self.swim.dive(&mut rig, v, v3.y, dt);
            self.lag = v;
            self.lean = Vec2::ZERO;
            self.reach = 0.0;
            self.gnd = 0.0;
            for f in &mut self.gait.feet { f.planted = false }
        }
        else if self.emote.on() && self.base == Base::Ground { self.swim.sling = 0.0; self.lag = v; self.lean = Vec2::ZERO; self.over = Vec2::ZERO; self.shift = 0.0; self.reach = 0.0; self.gnd = 0.0; rig = self.emote.pose(&mut self.gait, emote::Travel { v, dyaw, dt, far: detail >= 2 }, self.time, if detail == 0 { Some(ground) } else { None }) }
        else { self.swim.sling = damp(self.swim.sling, 0.0, 9.0, dt); self.stand(&mut rig, i, v, v3, dyaw, dt, detail, ground, crouch, sq, sprint, grounded) }
        self.fish.pose(&mut rig, anim_fish::cast(self.body).filter(|_| grounded), i, self.time, dt);
        if self.swim.sling > 0.004 && (i.mode == MoveMode::Ground || self.base == Base::Seat) && i.hold != Hold::Empty { let (p, q) = self.swim.stow(&rig, i.hold); rig.wfree = Some((p, q, ease(self.swim.sling))) }
        if let Some(rise) = self.ladder {
            // Drive the opposed reaches by distance so holding still freezes
            // the grip and backing down reverses the movement.
            let phase = rise * std::f32::consts::TAU / 1.68;
            rig.set_torso(ry(0.09 * phase.sin()), rx(-0.12) * ry(-0.13 * phase.sin()), rx(0.22));
            rig.hp = vec3(0.035 * phase.cos(), 0.92, 0.015);
            for n in 0..2 {
                let side = sgn(n);
                let lift = side * phase.sin();
                let reach = side * phase.cos();
                rig.hand[n] = HandT {
                    p: vec3(side * 0.205, 1.51 + lift * 0.205, -0.435 + reach.max(0.) * 0.09),
                    q: hand_rot(n, Vec3::Y, -Vec3::Z), pole: vec3(side, -0.5, 0.45), curl: 0.95,
                };
                rig.foot[n] = FootT {
                    p: vec3(side * 0.14, 0.29 - lift * 0.175, -0.235 + (-reach).max(0.) * 0.1),
                    q: rx(-0.19), pole: vec3(side * 0.6, 0., -1.), toe: 0.08,
                };
            }
        }
        self.solve(&rig, i, dt, detail);
        self.slide.clear(self.base == Base::Slide, &mut self.joints, &mut self.palette, ground, dt);
        if detail < 2 { if let Some(g) = &self.upper.gun { self.works.run(g, i, &self.joints[J::Weapon as usize], &self.joints[J::HandL as usize], self.spin, dt) } }
        if self.first { self.prev_palette.copy_from_slice(&self.palette); self.first = false; }
    }




}
