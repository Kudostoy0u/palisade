//! Per-actor animation. Pipeline each frame: gait (planted feet) -> pelvis -> upper body & weapon -> limb IK -> dangles -> inertialisation -> palette.
//! Everything is authored in this crate: curves, poses and timings in `anim_gait`, `anim_upper`, `anim_modes`.
use pal_core::{math::*, skeleton::*, *};
#[path = "anim_gait.rs"] mod anim_gait;
#[cfg(test)] #[path = "anim_shot_tests.rs"] mod anim_shot_tests;
#[path = "anim_guns.rs"] mod anim_guns;
#[cfg(test)] #[path = "anim_guns_tests.rs"] mod anim_guns_tests;
#[path = "anim_math.rs"] mod anim_math;
#[path = "anim_menu.rs"] mod anim_menu;
#[cfg(test)] #[path = "anim_menu_tests.rs"] mod anim_menu_tests;
#[path = "anim_modes.rs"] mod anim_modes;
#[path = "anim_sky.rs"] mod anim_sky;
#[cfg(test)] #[path = "anim_sky_tests.rs"] mod anim_sky_tests;
#[path = "anim_swim.rs"] mod anim_swim;
#[path = "anim_ride.rs"] mod anim_ride;
#[path = "anim_slide.rs"] mod anim_slide;
#[cfg(test)] #[path = "anim_slide_tests.rs"] mod anim_slide_tests;
#[cfg(test)] #[path = "anim_ride_tests.rs"] mod anim_ride_tests;
#[path = "anim_seat.rs"] mod anim_seat;
#[cfg(test)] #[path = "anim_tests.rs"] mod anim_tests;
#[path = "anim_upper.rs"] mod anim_upper;
pub use anim_gait::cycle_length;
pub use anim_guns::{Dropped, Fore, GunRig, PartPose, RigPart, Role, BOLT_HOME, MAG_IN, MAG_OUT, PARTS};
use anim_guns::{finger_turn, Works};
pub use anim_sky::{GliderAir, GLIDER_HANDS};
pub use anim_menu::{MenuCarry, MenuGesture};
pub use anim_swim::Swim;
pub use anim_upper::{HIT_STOP, SWING_HIT_T, THROW_RELEASE_T};
use anim_gait::*;
use anim_math::*;
use anim_modes::*;
use anim_seat::Seated;
use anim_swim::Swimmer;
use anim_upper::*;
use std::f32::consts::TAU;

const NJ: usize = JN;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Base { Ground, Air, Swim, Seat, Ride, Slide, Mode(MoveMode) }

/// Critically damped offset from the authored pose. Whenever the target jumps, the jump is absorbed here and decays, carrying over velocity.
#[derive(Clone, Copy, Debug)]
struct Inert { x: Vec3, v: Vec3, k: f32 }
impl Inert { const ZERO: Inert = Inert { x: Vec3::ZERO, v: Vec3::ZERO, k: 1.0 };
    fn decay(&mut self, dt: f32) { let j = self.v + self.x * self.k; let e = (-self.k * dt).exp(); self.x = (self.x + j * dt) * e; self.v = (self.v - j * self.k * dt) * e; }
    fn live(&self) -> bool { self.x.length_squared() > 1e-8 } }

/// Per-actor animation state. Procedural/keyframed poses blended by a layered state machine.
#[derive(Clone)]
pub struct Animator { /// model-space skinning matrices (pose * inverse bind)
    pub palette: Vec<Mat4>, pub prev_palette: Vec<Mat4>, /// model-space joint transforms
    pub joints: Vec<Mat4>,
    gait: Gait, upper: Upper, modes: Modes, base: Base, base_t: f32, time: f32, first: bool, seed: f32,
    yaw: f32, hold: Hold, action: ActionKind, seq: u32, celebrate: f32, celebrate_t: f32,
    crouch: Spring, squash: Spring, /// how fast the knees give and come back (Hz), and how much of a landing was a hard one (0..1, from about 6 m)
    give: f32, heavy: f32, sprint: f32, lag: Vec2, lean: Vec2, bank: f32, reach: f32, gnd: f32, vy: f32, shift: f32, over: Vec2, brake: Spring, bdir: Vec2, vz: Vec3,
    works: Works, spin: f32, left: Option<Vec3>, sight: Option<f32>, pending: Option<f32>, hit: Option<(Vec3, f32)>,
    back: [[Spring; 2]; 3], hair: [Spring; 2],
    out: [Quat; NJ], tgt: [Quat; NJ], omega: [Vec3; NJ], ofs: [Inert; NJ], hofs: Inert, hout: Vec3, htgt: Vec3, hvel: Vec3, /// model-space foot rotations shown last frame, valid when `soled`
    sole: [Quat; 2], soled: bool, rush: f32, fresh: f32, water: Option<Swim>, swim: Swimmer, armed: f32, seat: Option<pal_core::vehicle::SeatPose>, seated: Seated, body: Option<pal_core::sandbox::BodyPose>, ride: anim_ride::Ride, slide: anim_slide::Slide,
    /// a blow: its target, how far the step into it has come (0..1), where it goes, how long nothing has been struck
    target: Option<Vec3>, step: f32, lunge: Vec2, calm: f32, gait_lunge: bool, menu: anim_menu::Menu, /// how far the tool is being held off his own head and legs
    given: Option<Vec2>, shove: Vec3, steered: bool, drove: f32, roll: f32, arms: Arms,
}
impl Default for Animator { fn default() -> Self { Self::new() } }

/// The joints after `Weapon` are the right index finger, and nothing else may come there without a change here. Whoever says nothing about it gets the movement of the other fingers.
fn trigger_finger(g: &mut [Quat; NJ]) { for j in J::Weapon as usize + 1..NJ { let par = JOINTS[j].1 as usize; let like = if par == J::HandR as usize { J::FingersR } else { J::Fingers2R } as usize; g[j] = (g[par] * g[JOINTS[like].1 as usize].conjugate() * g[like]).normalize(); } }

impl Animator {
    pub fn new() -> Self {
        Animator { palette: vec![Mat4::IDENTITY; JN], prev_palette: vec![Mat4::IDENTITY; JN], joints: JOINTS.iter().map(|j| Mat4::from_translation(j.2)).collect(),
            gait: Gait::new(), upper: Upper::new(), modes: Modes::default(), base: Base::Ground, base_t: 9.0, time: 0.0, first: true, seed: 0.0, yaw: 0.0, hold: Hold::Empty, action: ActionKind::None, seq: 0, celebrate: 0.0, celebrate_t: 0.0,
            crouch: Spring::default(), squash: Spring::default(), give: 2.7, heavy: 0.0, sprint: 0.0, lag: Vec2::ZERO, lean: Vec2::ZERO, bank: 0.0, reach: 0.0, gnd: 0.0, vy: 0.0, shift: 0.0, over: Vec2::ZERO, brake: Spring::default(), bdir: Vec2::ZERO, vz: Vec3::ZERO, works: Works::default(), spin: 0.0, left: None, sight: None, pending: None, hit: None,
            back: Default::default(), hair: Default::default(), out: [Quat::IDENTITY; NJ], tgt: [Quat::IDENTITY; NJ], omega: [Vec3::ZERO; NJ], ofs: [Inert::ZERO; NJ], hofs: Inert::ZERO, hout: bp(J::Hips), htgt: bp(J::Hips), hvel: Vec3::ZERO, sole: [Quat::IDENTITY; 2], soled: false, rush: 0.0, fresh: 1.0, water: None, swim: Swimmer::default(), armed: 0.0, seat: None, seated: Seated::default(), body: None, ride: Default::default(), slide: Default::default(), target: None, step: 0.0, lunge: Vec2::ZERO, calm: 9.0, gait_lunge: false, menu: Default::default(), given: None, shove: Vec3::ZERO, steered: false, drove: 0.0, roll: 0.0, arms: (Quat::IDENTITY, [Vec3::NEG_Y; 2], [Vec3::NEG_Y; 2], [[Quat::IDENTITY; 3]; 2]) }
    }
    /// Support-hand contact point in weapon space (surface the left palm touches). `None` = built-in default for the current hold.
    pub fn set_left_hand(&mut self, p: Option<Vec3>) { self.left = p; }
    /// Height of the sight line above the grip origin; aiming down sights brings exactly this line to the eye. `None` = default for the hold.
    pub fn set_sight_height(&mut self, h: Option<f32>) { self.sight = h; }
    /// Everything the hands must know about the gun that is held; None for other items and for people far away. Replaces the two calls above.
    pub fn set_gun(&mut self, g: Option<GunRig>) { self.left = g.map(|g| g.hold_at()); self.sight = g.map(|g| g.sight); if self.upper.gun.is_some() != g.is_some() { self.works = Works::default() } self.upper.gun = g; }
    /// The magazine he has just let go, exactly once per reload; a reload broken off before that yields nothing. Ask after every `update`.
    pub fn take_dropped(&mut self) -> Option<Dropped> { self.works.dropped.take() }
    /// False while the tube of a launcher is empty (nothing in the magazine).
    pub fn set_loaded(&mut self, on: bool) { self.works.loaded = on; }
    /// How fast the barrels of a minigun turn, 0..1 (`Actor::spin`).
    pub fn set_spin(&mut self, k: f32) { self.spin = saturate(k); }
    /// Where the moving parts are, in gun space, in the order of `GunRig::parts`. Draw the gun in parts with these, or whole when it is far away.
    pub fn gun_parts(&self) -> &[PartPose; PARTS] { &self.works.out }
    /// True while a part is away from its place at rest. Draw the gun in pieces only then: whole it looks the same and costs one instance.
    pub fn gun_apart(&self) -> bool { self.upper.gun.as_ref().is_some_and(|g| self.works.apart(g)) }
    /// What is in hand. `Hold` alone cannot tell a bandage from a medkit or a charge cell, nor one shotgun from the other. `None` = generic.
    pub fn set_item(&mut self, k: Option<ItemKind>) { self.upper.item = k; }
    /// In the water? Call before every `update`; `None` on dry land. The arms and legs follow `Swim::phase`.
    pub fn set_swim(&mut self, w: Option<Swim>) { self.water = w.map(Swim::clean); }
    /// The step into the blow as the simulation has it (`Actor.step`, actor space like `joints`): drawn as it is, so body and hit shapes stay together. `None` = a small step of his own.
    pub fn set_step(&mut self, s: Option<Vec3>) { self.given = s.filter(|s| s.is_finite()).map(|s| vec2(s.x, s.z).clamp_length_max(0.5)); }
    /// The point the current swing is going to hit and the normal there, in model space (`pal_sim` publishes it from the first tick of a swing). Call before every `update`;
    /// `None` = nothing in reach. The maul face is on that point at `SWING_HIT_T`: the arm reaches, the chest leans and, standing, a foot steps in. The simulation does not move.
    pub fn set_strike(&mut self, s: Option<(Vec3, Vec3)>) { self.target = s.map(|s| s.0).filter(|p| p.is_finite() && p.length_squared() < 25.0); }
    /// The pickaxe connected (call once, on the frame the hit resolves): the upper body holds for `HIT_STOP` and catches up; legs and simulation time carry on.
    pub fn contact(&mut self, crit: bool) { if self.action == ActionKind::Swing || self.first { self.upper.contact(crit) } }
    /// Knocked by a shot or blast travelling along `dir` in actor space (x right, y up, z FORWARD, like `vel_local`); `strength` 0..1.
    /// Also remembered as the direction to fall in if this was the killing one.
    pub fn flinch(&mut self, dir: Vec3, strength: f32) { if !dir.is_finite() || !strength.is_finite() { return } self.upper.flinch(vec3(dir.x, dir.y, -dir.z), strength); self.set_hit(dir) }
    /// The fight is over; call it every frame. A gun still held up after the last shot comes down now instead of after its usual pause, and as soon as he stands
    /// with nothing to do (after the cheer) he relaxes: weight on one leg, slow breath, eyes wandering, gun hanging from one hand. Stops when the calls stop.
    pub fn at_ease(&mut self) { self.upper.since_fire = 99.0; self.upper.eased = true; }
    /// Direction the last hit was travelling (actor space, z FORWARD), used by an elimination within the next half second. No flinch.
    pub fn set_hit(&mut self, dir: Vec3) { if dir.is_finite() { self.hit = Some((vec3(dir.x, dir.y, -dir.z), 0.0)) } }
    /// Standing at ease on the main menu: weight on one leg, breath, and small gestures in his own time. Off in a match. Wants `Hold::Pickaxe`, no action, no movement.
    pub fn set_menu(&mut self, on: bool) { if on != self.menu.on() && !self.first { self.soften(0.12) } self.menu.set(on) }
    /// On the menu he looks there: yaw (+ left) and pitch (+ up) against his body, radians. `None` = wherever he likes.
    pub fn menu_look(&mut self, at: Option<Vec2>) { self.menu.look(at) }
    /// How he stands on the menu: the left (+) or the right (-) foot ahead, 0 to 1.
    pub fn menu_stance(&mut self, s: f32) { self.menu.stance(s) }
    /// How he carries his tool or gun on the menu.
    pub fn menu_carry(&mut self, c: MenuCarry) { self.menu.carry(c) }
    /// Which outfit he wears on the menu: the collar gesture is only for Datum.
    pub fn set_menu_outfit(&mut self, outfit: u8) { self.menu.wear(outfit) }
    /// The outfit on the menu changed: he squares his shoulders and nods.
    pub fn menu_react(&mut self) { self.menu.play(MenuGesture::React) }
    /// Start one gesture now (captures, tests).
    pub fn menu_play(&mut self, g: MenuGesture) { self.menu.play(g) }
    /// The gesture that is running, if any.
    pub fn menu_gesture(&self) -> Option<MenuGesture> { self.menu.current() }
    /// Forget all history (respawn, teleport, camera cut): the next update snaps to its pose with zero motion vectors.
    pub fn reset(&mut self) { let menu = self.menu.on(); let (l, s, k, g) = (self.left, self.sight, self.upper.item, self.upper.gun); *self = Self::new(); self.left = l; self.sight = s; self.upper.gun = g; self.upper.item = k; self.menu.set(menu); }
    /// Call on frames where `update` is skipped (distant LOD) so stale motion vectors are not reused.
    pub fn freeze(&mut self) { self.prev_palette.copy_from_slice(&self.palette); }
    /// Model-space transform for the held item (item meshes point -Z from their grip).
    pub fn weapon_xform(&self) -> Mat4 { self.joints[J::Weapon as usize] }
    /// Model-space transform for "gear/glider" while in `MoveMode::Glide` (glider origin = hand grip point).
    /// How far the glider is open, and how the air leans on it. Draw it while `open` is above 0: it folds away after he has landed.
    pub fn glide_air(&self) -> GliderAir { self.modes.sky.air() }
    pub fn glider_xform(&self) -> Mat4 { Mat4::from_rotation_translation(self.modes.sky.glider.1, self.modes.sky.glider.0) }
    /// Feet that touched down during the last update (left, right): exact footstep timing for dust and sound.
    pub fn foot_strikes(&self) -> [bool; 2] { [self.gait.feet[0].strike, self.gait.feet[1].strike] }
    /// What the body is busy with besides the ordinary actions (`pal_sandbox::Sandbox::pose`), every frame before `update`; `None` = nothing.
    pub fn set_body_pose(&mut self, p: Option<pal_core::sandbox::BodyPose>) { self.body = p }
    /// Which feet are locked to the ground.
    pub fn feet_planted(&self) -> [bool; 2] { let g = self.base == Base::Ground; [g && self.gait.feet[0].planted, g && self.gait.feet[1].planted] }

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
        if let Some(h) = &mut self.hit { h.1 += dt } self.time += dt; let dyaw = wrap_angle(i.yaw - self.yaw); self.yaw = i.yaw; let v3 = vec3(i.vel_local.x, i.vel_local.y, -i.vel_local.z); let v = vec2(v3.x, v3.z); let speed = v.length();
        // --- events
        if i.hold != self.hold { self.hold = i.hold; self.soften(0.055); }
        if i.action_seq != self.seq || i.action != self.action { let quiet = i.action == ActionKind::Fire || (i.action == ActionKind::None && matches!(self.action, ActionKind::Fire | ActionKind::Swap | ActionKind::Reload)); let restart = i.action == self.action; if !quiet { self.soften(if restart { 0.035 } else { 0.05 }) }
            if i.action == ActionKind::Fire { self.works.fired() } if i.action != ActionKind::None { self.upper.begin(i.action, i.hold, i.action_seq) } self.seq = i.action_seq; self.action = i.action; }
        // --- base state
        let air = !i.grounded && (self.base == Base::Air || i.time_in_air > 0.07 || v3.y > 1.5); let hang = anim_ride::line(self.body); let want = match i.mode { m if self.seat.is_some() && m != MoveMode::Dead => Base::Seat, MoveMode::Ground if hang.is_some() => Base::Ride, MoveMode::Ground if i.slide > 0.0 && !self.water.is_some_and(|w| w.afloat) => Base::Slide, MoveMode::Ground => if self.water.is_some_and(|w| w.afloat) && !(air && v3.y > 1.5) { Base::Swim } else if air { Base::Air } else { Base::Ground }, m => Base::Mode(m) };
        if want != self.base {
            let half = match (self.base, want) { (_, Base::Ride) => 0.055, (_, Base::Slide) => 0.060, (Base::Slide, Base::Ground) => 0.085, (Base::Slide, Base::Air) => 0.065, (Base::Ride, Base::Mode(MoveMode::Dead)) => 0.045, (Base::Ride, _) => 0.05, (_, Base::Seat) => 0.07, (Base::Seat, _) => 0.10, (Base::Air, Base::Swim) => 0.05, (_, Base::Swim) => 0.11, (Base::Swim, Base::Ground) => 0.13, (Base::Swim, Base::Air) => 0.075, (Base::Ground, Base::Air) => 0.05, (Base::Air, Base::Ground) => 0.035, (_, Base::Mode(MoveMode::Dead)) => 0.06, (Base::Mode(MoveMode::Transport), _) | (_, Base::Mode(MoveMode::Transport)) => 0.09, (Base::Mode(MoveMode::Skydive), Base::Mode(MoveMode::Glide)) => 0.07, (_, Base::Mode(_)) => 0.13, (Base::Mode(_), _) => 0.08, _ => 0.05 };
            self.soften(half); if want == Base::Air { self.gait.takeoff() }
            if want == Base::Seat { self.seated.enter() } if self.base == Base::Ride { self.upper.loose = 0.25 } if self.base == Base::Slide { self.slide.rise(&mut self.gait, [J::FootL, J::FootR].map(|j| self.joints[j as usize].w_axis.truncate()), if i.sprint { v } else { Vec2::ZERO }) } if want == Base::Slide { self.slide.enter(v, self.lean.length(), i, self.upper.aimed) } if want == Base::Ride { self.ride.enter(vec2(self.vz.x, self.vz.z)) }
            if want == Base::Swim { let fell = if self.base == Base::Air || matches!(self.base, Base::Mode(_)) { self.vy.min(v3.y).min(-i.land_impact) } else { 0.0 }; self.swim.enter(v, fell) }
            if want == Base::Ground && matches!(self.base, Base::Swim | Base::Seat) { self.gait.land(speed) } else if want == Base::Ground { self.gait.land(speed); let hit = i.land_impact.max(-self.vy).max(if matches!(self.base, Base::Mode(MoveMode::Glide)) { 8.5 } else { 0.0 }).min(24.0); self.heavy = smoothstep(15.5, 19.0, hit); self.give = if matches!(self.base, Base::Mode(MoveMode::Glide)) { lerp(2.2, 3.6, smoothstep(9.0, 12.0, hit)) } else { lerp(3.6, 2.0, self.heavy) }; self.squash.v += hit * lerp(lerp(2.1, 2.45, smoothstep(8.0, 15.0, hit)), 2.1, self.heavy); }
            if let Base::Mode(m) = want { self.modes.sky.enter(m, v3, i.yaw); self.modes.enter(m, v, self.seed, self.hit.filter(|h| h.1 < 0.5).map(|h| h.0)); if m == MoveMode::Dead { self.modes.lie(ground) } } self.base = want; self.base_t = 0.0;
        }
        self.base_t += dt; self.vy = v3.y; self.vz = damp3(self.vz, v3, 14.0, dt); let grounded = self.base == Base::Ground;
        // --- shared signals
        self.crouch.update(i.crouch as u8 as f32, 4.2, 0.85, dt); let crouch = saturate(self.crouch.x); let sq = self.squash.update(0.0, self.give, 0.72, dt).clamp(-0.2, 1.15); let moving_fwd = v.y < -0.5 * speed.max(0.1);
        self.sprint = damp(self.sprint, (i.sprint && speed > 4.5 && moving_fwd && i.mode == MoveMode::Ground && !i.crouch) as u8 as f32, 10.0, dt); let sprint = self.sprint;
        let cel = i.action == ActionKind::Celebrate && i.mode == MoveMode::Ground; self.celebrate_t = if cel { self.celebrate_t + dt } else if self.celebrate < 0.01 { 0.0 } else { self.celebrate_t + dt }; self.celebrate = if cel { damp(self.celebrate, 1.0, 9.0, dt) } else { (self.celebrate - dt / 1.15).max(0.0) };
        self.strike(i, dt, detail); self.upper.tick(i, sprint, dt); if self.menu.on() { self.upper.hush() }
        let mut rig = Rig::default();
        if let Base::Mode(m) = self.base { let near = if m == MoveMode::Glide && detail == 0 { Some(-ground(0.0, 0.0)).filter(|h| (0.02..0.9).contains(h)) } else { None }; self.modes.pose(&mut rig, i, v3, self.base_t, near, self.time, dt); let h = matches!(i.hold, Hold::Empty) || i.mode == MoveMode::Skydive || i.mode == MoveMode::Glide; if !h { let b = binds(); let href = hand_rot(R, vec3(-0.13, -0.17, -0.97), vec3(-1.0, 0.0, 0.1)); rig.wq = href.conjugate(); rig.wt = b.h0[R] * 0.078 + b.p0[R] * def(i.hold).thick; } self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Seat, Some(s)) = (self.base, self.seat) { self.seated.pose(&mut rig, &mut self.upper, i, &s, self.time, self.left, self.sight, dt); if s.role == pal_core::vehicle::SeatRole::Driver && i.hold != Hold::Empty { self.swim.sling = 1.0 } else { self.swim.sling = 0.0 }
            self.lag = Vec2::ZERO; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Ride, Some(h)) = (self.base, hang) { self.ride.pose(&mut rig, &mut self.upper, i, h, self.time, self.seed, self.left, self.sight, dt); self.swim.sling = damp(self.swim.sling, 0.0, 9.0, dt); self.lag = v; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if self.base == Base::Slide { self.slide.pose(&mut rig, &mut self.upper, i, v, self.time, self.left, self.sight, ground, dt); self.swim.sling = damp(self.swim.sling, 0.0, 9.0, dt); self.lag = v; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = self.slide.hip_yaw(); for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Swim, Some(w)) = (self.base, self.water) {
            // hands free: the item is stowed and both arms swim. Aiming or acting: upright, the legs keep treading and the weapon layer has the arms
            let busy = self.upper.aimed > 0.25 || !matches!(i.action, ActionKind::None | ActionKind::Swap); let was = self.armed > 0.5; self.armed = damp(self.armed, busy as u8 as f32, if busy { 16.0 } else { 6.0 }, dt); let on = self.armed > 0.5; if on != was { self.soften(0.09) }
            self.swim.pose(&mut rig, i, &w, v, dyaw, self.base_t, self.time, self.seed, self.armed, dt);
            if on { let st = Stride::default(); let ctx = Ctx { i, st: &st, time: self.time, hip_yaw: 0.0, lean: Vec2::ZERO, hip_roll: 0.0, left: self.left, sight: self.sight, air: 0.0, vy: 0.0, squash: 0.0, lead: 1.0, go: 0.0 }; self.upper.pose(&mut rig, &ctx) }
            self.swim.sling = damp(self.swim.sling, !on as u8 as f32, 11.0, dt); self.lag = v; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = self.swim.head.clamp(-1.35, 1.35); for f in &mut self.gait.feet { f.planted = false }
        }
        else { self.swim.sling = damp(self.swim.sling, 0.0, 9.0, dt); self.stand(&mut rig, i, v, v3, dyaw, dt, detail, ground, crouch, sq, sprint, grounded) }
        if self.swim.sling > 0.004 && (i.mode == MoveMode::Ground || self.base == Base::Seat) && i.hold != Hold::Empty { let (p, q) = self.swim.stow(&rig, i.hold); rig.wfree = Some((p, q, ease(self.swim.sling))) }
        self.solve(&rig, i, dt, detail);
        if detail < 2 { if let Some(g) = &self.upper.gun { self.works.run(g, i, &self.joints[J::Weapon as usize], &self.joints[J::HandL as usize], self.spin, dt) } }
        if self.first { self.prev_palette.copy_from_slice(&self.palette); self.first = false; }
    }

    #[allow(clippy::too_many_arguments)]
    /// Where the blow goes, and the step into it. Blows that follow each other are struck from the same stance: the foot goes back only when he stops hitting.
    fn strike(&mut self, i: &AnimInput, dt: f32, detail: u8) {
        let p = if i.action == ActionKind::Swing && i.hold == Hold::Pickaxe && detail < 2 { self.target } else { None }; self.calm = if p.is_some() { 0.0 } else { self.calm + dt };
        // on the move he aims at where the point will be at the hit, not at where it is now. A swing ends a sprint, so never faster than a run
        let p = p.map(|p| { let left = ((SWING_HIT_T - i.action_t) * SWING_TIME).max(0.0); let q = p + vec3(-i.vel_local.x, 0.0, i.vel_local.z).clamp_length_max(5.6) * left; let (a, b) = (vec2(p.x, p.z), vec2(q.x, q.z)); let near = a.length().min(0.60); let b = if b.length() < near || a.dot(b) < 0.0 { a.normalize_or_zero() * near } else { b }; vec3(b.x, p.y, b.y) });
        let still = i.grounded && self.base == Base::Ground && vec2(i.vel_local.x, i.vel_local.z).length() < 1.2;
        if let Some(p) = p { let d = vec2(p.x - 0.12, p.z); let far = d.length(); let dy = p.y - self.gnd - 1.32; let arm = (1.10f32 * 1.10 - dy * dy).max(0.25).sqrt(); let want = if still && far > 0.05 { d / far * (far - arm).clamp(-MAX_SHIFT, MAX_SHIFT) } else if !still && far > 0.05 { let dy = dy + 0.16; d / far * (far - (0.94f32 * 0.94 - dy * dy).max(0.2).sqrt()).clamp(-0.24, MAX_SHIFT) } else { Vec2::ZERO }; self.gait_lunge = !still; if i.action_t < SWING_HIT_T { self.upper.strike.hold = if still { 0.37 } else { 0.305 } }
            if self.step <= 0.0 { self.lunge = want } else { self.lunge += (want - self.lunge) * (1.0 - (-26.0 * dt).exp()) } }
        self.step = if p.is_some() && i.grounded && self.base == Base::Ground { (self.step + dt / 0.13).min(1.0) } else if self.calm > 0.10 || !i.grounded { (self.step - dt / 0.26).max(0.0) } else { self.step };
        if let Some(s) = self.given { self.lunge = s; self.step = if s == Vec2::ZERO { 0.0 } else { 1.0 } } let l = self.lunge * ease(self.step); self.upper.strike.led = self.given.is_some(); let (low, on) = if still { (0.0, 0.0) } else { let v = i.vel_local.length().min(5.6); (curve(&[(1.2, 0.05), (2.5, 0.08), (5.6, 0.18)], v), curve(&[(1.2, 0.02), (2.5, 0.035), (5.6, 0.09)], v) * i.vel_local.z.signum()) }; self.upper.strike.aim(p, vec3(l.x, self.gnd - low, l.y - on), dt, &{ use J::*; let j = |k: J| self.joints[k as usize].w_axis.truncate(); (j(Head) + Vec3::Y * 0.10, [(j(ThighL), j(ShinL)), (j(ShinL), j(FootL)), (j(ThighR), j(ShinR)), (j(ShinR), j(FootR))], if self.first { 0.0 } else { smoothstep(0.08, 0.22, i.action_t) }) });
    }
    fn stand(&mut self, rig: &mut Rig, i: &AnimInput, v: Vec2, v3: Vec3, dyaw: f32, dt: f32, detail: u8, ground: &dyn Fn(f32, f32) -> f32, crouch: f32, sq: f32, sprint: f32, grounded: bool) {
        let d = def(i.hold); let speed = v.length(); let aimed = self.upper.aimed; let bladed = if d.gun { lerp(0.45, 1.0, aimed) } else if i.hold == Hold::Pickaxe { lerp(0.35, 0.95, self.upper.brace) } else if i.hold == Hold::Throwable { 0.8 * self.upper.brace } else { 0.0 };
        let blade = lerp(d.blade * 0.45, d.blade * 0.95, aimed) + self.upper.hip_yaw; let before = self.gait.shown(); let was = self.gait.moving;
        self.gait.haste = self.upper.brace; let st = self.gait.update(v, dyaw, dt, grounded, sprint, crouch, blade, bladed, i.yaw_rate); self.gait.settle(before, (was != self.gait.moving || self.gait.flip) && grounded, dt); self.gait.ground(if detail == 0 && grounded { Some(ground) } else { None }, dt);
        if self.gait.flip { self.soften(0.06) }
        // --- stopping: the hips sink back over the planted feet while the chest carries on, then both settle
        if was && !self.gait.moving && grounded { self.bdir = self.lag.normalize_or_zero(); self.brake.v += self.lag.length().min(8.0) * if self.modes.sky.alight > 0.0 { 0.12 } else { 0.50 }; } self.brake.update(0.0, 1.9, 0.62, dt); let brk = self.brake.x.clamp(-0.2, 0.35) * grounded as u8 as f32;
        // --- starting: the body loads over the standing foot and tips before the stride is up to speed
        if !was && self.gait.moving && grounded { self.fresh = 0.0; if self.squash.x < 0.05 { self.give = 2.7 } self.squash.v += lerp(2.6, 4.2, i.sprint as u8 as f32) } else { self.fresh += dt } self.rush = damp(self.rush, sprint * smoothstep(0.02, 0.16, self.fresh) * if i.action == ActionKind::Swing { 0.28 } else { 1.0 }, if i.action == ActionKind::Swing { 60.0 } else { 12.0 }, dt);
        // --- lean: into acceleration (lagged velocity), into speed, into turns, up slopes
        self.lag += (v - self.lag) * (1.0 - (-6.5 * dt).exp()); let slowing = v.length_squared() < self.lag.length_squared(); let acc = ((v - self.lag) * if slowing { 0.018 } else { 0.034 }).clamp_length_max(lerp(0.20, 0.12, sprint)); let dir = self.gait.dir; let ahead = st.fwd.max(0.0); // sideways and backwards he stays more upright, as the hit shapes do
        let steady = dir * ((curve(&[(0.5, 0.0), (3.0, 0.05), (5.6, lerp(0.175, 0.246, ahead)), (7.8, lerp(0.195, 0.250, ahead))], self.gait.pose) + 0.590 * self.rush) * lerp(0.45, 1.0, saturate(st.fwd * 0.5 + 0.5)) * lerp(1.0, 0.55, aimed));
        self.bank = damp(self.bank, (i.yaw_rate * speed * 0.0145).clamp(-0.29, 0.29) * lerp(1.0, 0.45, aimed) * (1.0 - 0.8 * crouch), 9.0, dt); let fwdv = vec2(0.0, -1.0); let slope = i.slope.clamp(-0.7, 0.7) * 0.22 * st.mv * -dir.y.min(0.0);
        let air = !grounded as u8 as f32; let want = acc + self.bdir * brk + steady * lerp(1.0, 0.6 + 0.32 * self.upper.drive, air) + vec2(-self.bank, 0.0) + fwdv * (slope + air * 0.05); self.lean += (want - self.lean) * (1.0 - (-lerp(34.0, if i.action == ActionKind::Swing { 60.0 } else { 17.0 }, smoothstep(0.05, 0.20, self.fresh)) * dt).exp());
        // --- pelvis
        let t = self.time; let idle = (1.0 - st.mv) * (1.0 - air); self.shift = damp(self.shift, { let x = (t * 0.55).sin() + (t * 0.31 + 1.7).sin() * 0.7; lerp(x / (0.35 + x.abs()) * 1.2, -1.25 + 0.10 * (t * 0.42).sin(), self.upper.ease) } * lerp(1.0, 0.25, aimed.max(crouch)), 2.5, dt); let sh = self.shift * idle * (1.0 - self.upper.brace) * !self.menu.on() as u8 as f32; let br = (t * TAU * 0.26).sin();
        let base = lerp(lerp(lerp(0.018, 0.050, aimed.max(bladed * 0.4)), lerp(0.045, 0.085, st.run), st.mv), 0.080 + 0.045 * self.upper.drive, sprint); let drop = lerp(base, lerp(0.33, 0.218, st.mv), crouch) + sq * 0.31 * (1.0 - crouch * 0.6) + self.upper.drop + brk.max(0.0) * 0.36;
        let (cy, lift) = if self.celebrate > 0.001 { let c = celebrate_body(self.celebrate_t); (c.0 * ease(self.celebrate), c.1 * ease(self.celebrate)) } else { (0.0, 0.0) };
        let mid = (self.gait.feet[L].ball + self.gait.feet[R].ball) * 0.5; let hyaw = self.gait.hip_yaw; let mut hp = vec3(st.sway * hyaw.cos() + sh * (0.040 + 0.022 * self.upper.ease), 0.98 - drop + st.bob + 0.0035 * br * idle + cy - sh.abs() * 0.010, 0.0); { let w = 1.0 - 0.65 * st.mv; hp.x += self.upper.shift.x * w; hp.z -= self.upper.shift.y * w; }
        // idle: stand over the feet. moving: hips sit slightly behind the leaning chest
        self.over += (vec2((mid.x * lerp(0.75, 0.15, crouch)).clamp(-0.12, 0.12), ((mid.y + 0.13) * 0.8).clamp(-0.14, 0.14)) * idle - self.over) * (1.0 - (-11.0 * dt).exp()); hp.x += self.over.x - self.bdir.x * brk * 0.30; hp.z += self.over.y - self.bdir.y * brk * 0.30 + lerp(0.13, lerp(0.13, 0.04, ahead), st.mv) * crouch + 0.05 * sq; { let back = lerp(0.22, 0.08, st.run.max(sprint) * st.fwd.max(0.0)); hp.x -= (self.lean.x + self.bank) * back; hp.z -= self.lean.y * back; hp.x -= self.bank * 0.36 * st.mv * (1.0 - air); { let f = 0.04 * self.upper.drive * st.mv * st.fwd.max(0.0) * (1.0 - air); hp.x += self.gait.dir.x * f; hp.z += self.gait.dir.y * f; } }
        if air > 0.0 { hp.y = 0.96 + smoothstep(-6.0, 6.0, v3.y) * 0.02 - crouch * 0.2; }
        // --- ground adaptation
        let g = if grounded { let (a, b) = (self.gait.feet[L].gy, self.gait.feet[R].gy); let lo = a.min(b); let hi = a.max(b); lo.max(hi - 0.42) } else { 0.0 }; self.gnd = damp(self.gnd, g, 16.0, dt); hp.y += self.gnd;
        let mut feet = if grounded { let mut f = [L, R].map(|s| { let g = &mut self.gait.feet[s]; if !g.planted { g.roll *= (if self.gait.moving { -13.0 } else { -40.0f32 } * dt).exp() } else { let h = if s == R && !self.gait.moving { self.upper.heel } else { 0.0 }; g.roll = damp(g.roll, h, 30.0, dt) } let r = g.roll; self.gait.foot(s, r) }); for f in &mut f { f.p.y += lift.max(0.0); if lift > 0.0 { f.q = f.q * rx(-lift * 3.0); } } f } else { self.gait.air_feet(hp, v3.y, speed, self.base_t) };
        // lower the hips until every loaded leg reaches; this is what makes long strides and steps look weighted
        if grounded { let b = binds(); let mut need = 0.0f32; for s in 0..2 { let f = &self.gait.feet[s]; let w = if f.planted { 1.0 } else { 0.0 }; if w == 0.0 { continue } let hj = hp + ry(hyaw + st.pel_yaw) * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let r = vec2(hj.x - feet[s].p.x, hj.z - feet[s].p.z).length(); let m = b.leg[s].reach() * 0.985; let y = feet[s].p.y + (m * m - r * r).max(0.04).sqrt(); need = need.max(hj.y - y) }
            let need = need.clamp(0.0, if self.modes.sky.alight > 0.0 { (0.13 - sq.max(0.0) * 0.31).max(0.0) } else { lerp(0.40, 0.05, smoothstep(0.0, 0.6, crouch)) /* bent low he rolls onto the ball of the foot instead of sinking further */ }); { let next = damp(self.reach, need, if need > self.reach { 45.0 } else { 8.0 }, dt); self.reach = next.clamp(self.reach - 0.75 * MAX_SINK * dt, self.reach + MAX_SINK * dt); } hp.y -= self.reach;
            // whatever is still missing comes from rolling further onto the ball of the foot, never from dragging it
            for s in 0..2 { if !self.gait.feet[s].planted || lift > 0.0 { continue } let hj = hp + ry(hyaw + st.pel_yaw) * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let r = b.leg[s].reach() - 0.022; let mut x = self.gait.feet[s].roll; let top = (x + 24.0 * dt).min(0.8); for _ in 0..3 { let over = feet[s].p.distance(hj) - r; if over <= 0.0 { break } x = (x + over * 9.0).min(top); feet[s] = self.gait.foot(s, x); } self.gait.feet[s].roll = x; } } else { self.reach = damp(self.reach, 0.0, 12.0, dt) }
        for f in &mut feet { f.p.y = f.p.y.min(hp.y - 0.33) }
        // --- the step into a blow: the front foot goes with the hips, the other follows as far as the leg needs, and the hips sink between them
        if self.step > 0.0 && grounded { let w = ease(self.step); let l = self.lunge * w; let arc = (self.step * TAU * 0.5).sin() * saturate(self.lunge.length() * 4.0); hp.x += l.x; hp.z += l.y; let far = self.lunge.length(); let front = if feet[L].p.z <= feet[R].p.z { L } else { R };
            for s in 0..2 { let k = if self.gait_lunge { 1.0 } else if s == front { 1.0 + 0.25 * saturate(far * 2.0) } else { ((far - 0.26) / far.max(0.01)).clamp(0.0, 1.0) }; feet[s].p.x += l.x * k; feet[s].p.z += l.y * k; feet[s].p.y += if self.gait_lunge { 0.0 } else { arc } * 0.07 * saturate(k * far * 5.0); if s != front && !self.gait_lunge { feet[s].q = feet[s].q * rx(-0.45 * w * saturate(far * 2.5)); feet[s].p.y += 0.045 * w * saturate(far * 2.5) } }
            let b = binds(); let mut low = 0.0f32; for s in 0..2 { let hj = hp + ry(hyaw + st.pel_yaw) * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let r = vec2(hj.x - feet[s].p.x, hj.z - feet[s].p.z).length(); let m = b.leg[s].reach() * 0.985; low = low.max(hj.y - feet[s].p.y - (m * m - r * r).max(0.04).sqrt()) } hp.y -= low.clamp(0.0, 0.40); }
        rig.hp = hp; rig.foot = feet;
        let ctx = Ctx { i, st: &st, time: t, hip_yaw: hyaw, lean: self.lean, hip_roll: st.pel_roll - sh * (0.050 + 0.035 * self.upper.ease), left: self.left, sight: self.sight, air: air * smoothstep(0.0, 0.12, self.base_t), vy: v3.y, squash: sq.max(0.0) * (1.0 + 0.8 * self.heavy), lead: if self.gait.lead == L { 1.0 } else { -1.0 }, go: smoothstep(0.5, 4.0, speed) };
        self.upper.pose(rig, &ctx);
        // --- a hard landing: the free hand goes down to catch the weight, the other keeps the item
        if self.heavy > 0.0 && grounded { let k = self.heavy * smoothstep(0.12, 0.55, sq) * (1.0 - saturate(aimed * 2.0)) * matches!(i.action, ActionKind::None) as u8 as f32; if k > 0.0 { let h = &mut rig.hand[L]; h.p = h.p.lerp(vec3(hp.x - 0.27, self.gnd + 0.10, hp.z - 0.36), k); h.q = nlerp(h.q, hand_rot(L, vec3(-0.25, -0.45, -0.85), vec3(0.0, -0.95, 0.30)), k); } else if self.base_t > 0.6 { self.heavy = 0.0 } }
        if self.celebrate > 0.001 { celebrate_arms(rig, self.celebrate_t, i.hold == Hold::Empty, ease(self.celebrate)) }
        if self.menu.on() && grounded { rig.foot = [L, R].map(|s| self.gait.foot(s, 0.0)); self.menu.pose(rig, t, self.seed, dt) }
    }

    /// Rig targets -> joint rotations -> inertialisation -> matrices.
    fn solve(&mut self, rig: &Rig, i: &AnimInput, dt: f32, detail: u8) {
        let b = binds(); let mut g = [Quat::IDENTITY; NJ]; let to = rig.torso(); use J::*;
        g[Hips as usize] = rig.hq; g[Spine as usize] = rig.sq; g[Chest as usize] = rig.cq; g[Neck as usize] = rig.nq; g[Head as usize] = rig.hdq;
        // arms: the clavicle leads toward the hand, then two-bone IK
        for s in 0..2 { let k = sgn(s); let c0 = [ClavL, ClavR][s] as usize; let h = &rig.hand[s]; let r = rig.cq.conjugate() * (h.p - to.sh[s]) / 0.54; let up = (rig.shrug[s].x + (r.y + 0.35).max(0.0) * 0.32).min(0.62); let fw = (rig.shrug[s].y + (-r.z - 0.25).max(0.0) * 0.40 + (-r.x * k).max(0.0) * 0.25 - (r.z).max(0.0) * 0.25).clamp(-0.35, 0.55);
            let cl = rig.cq * rz(k * up) * ry(k * fw); g[c0] = cl; let clp = to.chest + rig.cq * (JOINTS[c0].2 - bp(Chest)); let sh = clp + cl * (JOINTS[c0 + 1].2 - JOINTS[c0].2);
            let (u, l, _, _) = b.arm[s].solve(sh, h.p, h.pole); g[c0 + 1] = u; g[c0 + 2] = share_twist(l, h.q, b.arm[s].axis, 0.5); g[c0 + 3] = h.q;
            let (ax, th) = b.curl[s]; if detail >= 2 { let f = nlerp(Quat::IDENTITY, b.fist[s], h.curl); g[c0 + 4] = h.q * f; g[c0 + 5] = g[c0 + 4] * f; g[c0 + 6] = h.q; continue } let (f1, f2) = (Quat::from_axis_angle(ax, h.curl * 1.15 + 0.06), Quat::from_axis_angle(ax, h.curl * 1.30 + 0.10)); g[c0 + 4] = h.q * f1; g[c0 + 5] = g[c0 + 4] * f2; g[c0 + 6] = h.q * Quat::from_axis_angle(th, h.curl * 0.65); }
        for s in 0..2 { let t0 = [ThighL, ThighR][s] as usize; let f = &rig.foot[s]; let hj = rig.hp + rig.hq * (JOINTS[t0].2 - bp(Hips)); let (u, l, _, _) = b.leg[s].solve(hj, f.p, f.pole); g[t0] = u; g[t0 + 1] = if detail < 2 { share_twist(l, f.q, b.leg[s].axis, 0.35) } else { l }; g[t0 + 2] = f.q; g[t0 + 3] = f.q * rx(f.toe); }
        self.dangles(&mut g, rig, i, dt, detail);
        trigger_finger(&mut g); if detail < 2 { if let Some([a, c, w]) = self.upper.trigger(rig.wt, rig.wq) { let x = b.curl[R].0; g[IndexR as usize] = g[HandR as usize] * finger_turn(a, w); g[Index2R as usize] = g[IndexR as usize] * Quat::from_axis_angle(x, c) } } g[Weapon as usize] = rig.hand[R].q * rig.wq;
        // --- to local space, absorb discontinuities
        let mut lq = [Quat::IDENTITY; NJ]; for j in 1..NJ { lq[j] = g[JOINTS[j].1 as usize].conjugate() * g[j]; }
        let pend = self.pending.take(); let snap = self.first; let jump = (0.5 * (0.30 + 0.36 * (dt * 60.0).min(2.0))).cos(); let mut live = false; let inv = 1.0 / dt; let slew = (0.5 * MAX_SPIN * dt).min(1.57).cos(); let left = [7, 8, 9].map(|j: usize| self.out[j]); let right = [self.out[14], self.out[15]]; let last = anim_sky::arms(&self.out);
        for j in 1..NJ { let mut t = lq[j];
            // first the direction, then the place: the right arm goes only as far as its wrist can turn against it, so the barrel comes round on the short way
            if self.upper.up && !snap && j == 16 { let mut q0 = Quat::IDENTITY; let mut p = JOINTS[14].1 as usize; while p > 0 { q0 = self.out[p] * q0; p = JOINTS[p].1 as usize } let lg = |q: Quat| (if q.w < 0.0 { -q } else { q }).to_scaled_axis(); let (new, was, m) = ([self.out[14], self.out[15]], lg(self.out[16]), MAX_SPIN * dt); let mut best = (99.0f32, 1.0f32, new);
                for k in [1.0f32, 0.8, 0.6, 0.4, 0.2, 0.0] { let a = [nlerp(right[0], new[0], k), nlerp(right[1], new[1], k)]; let t0 = ((q0 * a[0] * a[1]).conjugate() * g[16]).normalize(); let t = lg(guard(16, Quat::from_scaled_axis(lg(t0).clamp_length_max(2.1)))); let r = Quat::from_scaled_axis(was + (t - was).clamp_length_max(m)); let e = 2.0 * r.dot(t0).abs().min(1.0).acos() + 0.06 * (1.0 - k); if e < best.0 { best = (e, k, a) } }
                if best.1 < 1.0 { live = true; self.out[14] = best.2[0]; self.out[15] = best.2[1] } }
            // while the arms fly up, the wrists already hold the gun the way it is going to point
            if self.upper.up && !snap && matches!(j, 9 | 16) { let mut q = Quat::IDENTITY; let mut p = JOINTS[j].1 as usize; while p > 0 { q = self.out[p] * q; p = JOINTS[p].1 as usize } let t0 = (q.conjugate() * g[j]).normalize(); let v = (if t0.w < 0.0 { -t0 } else { t0 }).to_scaled_axis(); t = guard(j, Quat::from_scaled_axis(v.clamp_length_max(2.1))) }
            if snap { self.soled = false; self.out[j] = t; self.omega[j] = Vec3::ZERO; self.ofs[j] = Inert::ZERO; self.tgt[j] = t; continue }
            // a shot does not wait for the arms: they come up as fast as joints may turn, all on the direct way. Blended joint by joint the barrel would swing up to the sky first
            if self.upper.up && matches!(j, 2 | 3 | 6..=19 | 33..) { self.ofs[j] = Inert::ZERO } else if j != Weapon as usize && (pend.is_some() || t.dot(self.tgt[j]).abs() < jump) { let o = &mut self.ofs[j]; let d = self.out[j] * t.conjugate(); let d = if d.w < 0.0 { -d } else { d }; o.x = d.to_scaled_axis(); o.k = pend.unwrap_or(26.0); let hinge = matches!(JOINTS[j].1 as usize, 7 | 14 | 20 | 24); o.v = if hinge { Vec3::ZERO } else { (self.omega[j] * 0.5).clamp_length_max(o.k * 0.3) }; }
            self.tgt[j] = t; let o = &mut self.ofs[j]; let r = if o.live() { live = true; o.decay(dt); (Quat::from_scaled_axis(o.x) * t).normalize() } else { t };
            // anatomical limits, then a slew limit far above any authored speed: whatever the inputs do, nothing can teleport
            let mut r = r; if matches!(j, 9 | 16 | 22 | 26) || (live && matches!(j, 8 | 15 | 21 | 25)) { let c = guard(j, r); if c.dot(r).abs() < 0.999_99 { live = true; r = c } }
            if j != Weapon as usize && r.dot(self.out[j]).abs() < slew { let a = 2.0 * r.dot(self.out[j]).abs().min(1.0).acos(); let m = MAX_SPIN * dt * if self.upper.loose > 0.0 && matches!(j, 7..=9 | 14..=16) { 0.75 } else { 1.0 }; if a > m { live = true; r = if matches!(j, 9 | 16 | 22 | 26) { let lg = |q: Quat| (if q.w < 0.0 { -q } else { q }).to_scaled_axis(); let (x, y) = (lg(self.out[j]), lg(r)); Quat::from_scaled_axis(x + (y - x).clamp_length_max(m)) } else { nlerp(self.out[j], r, m / a) }; } }
            // a foot is judged by how it turns against the body: an ankle leaving its limit must not whip round while the leg folds
            if matches!(j, 22 | 26) { let k = (j > 22) as usize; let mut up = Quat::IDENTITY; let mut p = JOINTS[j].1 as usize; while p > 0 { up = self.out[p] * up; p = JOINTS[p].1 as usize; } let q = up * r; let a = 2.0 * q.dot(self.sole[k]).abs().min(1.0).acos(); let m = MAX_FOOT * dt; let q = if a > m && self.soled { live = true; nlerp(self.sole[k], q, m / a) } else { q }; r = guard(j, (up.conjugate() * q).normalize()); self.sole[k] = up * r; }
            if detail < 2 || live { let d = r * self.out[j].conjugate(); self.omega[j] = d.xyz() * (2.0 * inv * d.w.signum()); } self.out[j] = r; }
        self.soled = !snap;
        let mut hp = rig.hp; if snap { self.hofs = Inert::ZERO } else if pend.is_some() || hp.distance(self.htgt) > 0.12 + 0.1 * dt * 60.0 { self.hofs = Inert { x: self.hout - hp, v: (self.hvel * 0.6).clamp_length_max(4.0), k: pend.unwrap_or(24.0) } }
        self.htgt = hp; if self.hofs.live() { live = true; self.hofs.decay(dt); hp += self.hofs.x } if !snap { let d = hp - self.hout; let m = MAX_HIP * dt; if d.length() > m { live = true; hp = self.hout + d.normalize() * m } } self.hvel = if snap { Vec3::ZERO } else { (hp - self.hout) * inv }; self.hout = hp;
        // --- forward kinematics (rotations are already known unless something is being blended)
        let mut p = [Vec3::ZERO; NJ]; if live { for j in 1..NJ { g[j] = (g[JOINTS[j].1 as usize] * self.out[j]).normalize(); } }
        p[Hips as usize] = hp; for j in 2..NJ { let a = JOINTS[j].1 as usize; p[j] = p[a] + g[a] * (JOINTS[j].2 - JOINTS[a].2); }
        // under the glider the hands have the bar from the first moment on, whatever the body still does
        if self.base == Base::Mode(MoveMode::Glide) && !snap { let hands = anim_sky::hold_on(rig, self.base_t, dt, last, &mut g, &mut p, &mut self.out); self.modes.sky.take_out(hands, (p[Chest as usize], g[Chest as usize]), self.base_t) }
        else if self.base != Base::Mode(MoveMode::Glide) { self.modes.sky.put_away((p[Chest as usize], g[Chest as usize]), dt) }
        // the left arm follows the gun as it is drawn, not the place where it will be: at once while the gun flies up, softly otherwise
        let keep = self.upper.keep(i, matches!(self.base, Base::Ground | Base::Air) && self.swim.sling < 0.004, dt); if keep > 0.0 && !snap && detail < 2 { let hr = HandR as usize; let plan = (rig.hand[R].q * rig.wq).normalize().conjugate(); let lp = plan * (rig.hand[L].p - rig.hand[R].p - rig.hand[R].q * rig.wt); let q = (g[hr] * rig.wq).normalize(); let hq = (q * (plan * rig.hand[L].q)).normalize(); let hq = nlerp(g[HandL as usize], hq, keep); let (u, l, _, _) = b.arm[L].solve(p[7], p[HandL as usize].lerp(p[hr] + g[hr] * rig.wt + q * lp, keep), rig.hand[L].pole); let want = [u, share_twist(l, hq, b.arm[L].axis, 0.5), hq]; let curls = [10, 11, 12].map(|j: usize| (g[JOINTS[j].1 as usize].conjugate() * g[j]).normalize());
            for n in 0..3 { let (j, up) = (7 + n, 6 + n); let x = guard(j, (g[up].conjugate() * want[n]).normalize()); let a = 2.0 * x.dot(left[n]).abs().min(1.0).acos(); let m = MAX_SPIN * dt; let lg = |q: Quat| (if q.w < 0.0 { -q } else { q }).to_scaled_axis(); let x = if a > m { if n == 2 { let (from, to) = (lg(left[n]), lg(x)); Quat::from_scaled_axis(from + (to - from).clamp_length_max(m)) } else { nlerp(left[n], x, m / a) } } else { x }; g[j] = (g[up] * x).normalize(); p[j] = p[up] + g[up] * (JOINTS[j].2 - JOINTS[up].2); self.out[j] = x }
            for (n, c) in curls.into_iter().enumerate() { let j = 10 + n; let par = JOINTS[j].1 as usize; g[j] = (g[par] * c).normalize(); p[j] = p[par] + g[par] * (JOINTS[j].2 - JOINTS[par].2) } }
        // The last word on a pickaxe swing is spoken on the pose as it is drawn, past all smoothing. From the moment the tool is wound up, hands and tool cover an even share of the way that is
        // left in every frame, so that the maul face lies on the struck point at the hit; and the whole tool gives way to his own head and legs
        let mut wq = rig.wq; const ARM: [[usize; 3]; 2] = [[UpArmL as usize, ForeArmL as usize, HandL as usize], [UpArmR as usize, ForeArmR as usize, HandR as usize]];
        let swings = i.hold == Hold::Pickaxe && i.action == ActionKind::Swing && detail < 2 && !snap; let t = i.action_t; let hits = swings && self.upper.strike.on && t >= anim_upper::WOUND && t < 0.60; if !hits { self.drove = 0.0; self.roll = 0.0 }
        if swings || self.shove != Vec3::ZERO || self.steered || self.calm < 0.30 && i.hold == Hold::Pickaxe && detail < 2 && !snap { let hr = HandR as usize; let curls = [0, 1].map(|s| [1, 2, 3].map(|n| { let j = ARM[s][2] + n; (g[JOINTS[j].1 as usize].conjugate() * g[j]).normalize() })); let index: [Quat; NJ - Weapon as usize - 1] = std::array::from_fn(|n| { let j = Weapon as usize + 1 + n; (g[JOINTS[j].1 as usize].conjugate() * g[j]).normalize() }); let mut q = (g[hr] * rig.wq).normalize(); let mut rel = [0, 1].map(|s| p[ARM[s][2]] - p[ARM[s][0]]); let mut hq = [g[HandL as usize], g[hr]]; let mut pole = [0, 1].map(|s| (p[ARM[s][1]] - (p[ARM[s][0]] + p[ARM[s][2]]) * 0.5).normalize_or(rig.hand[s].pole));
            if hits { let plan = (rig.hand[R].q * rig.wq).normalize(); let po = rig.hand[R].p + rig.hand[R].q * rig.wt; let (lp, lh) = (plan.conjugate() * (rig.hand[L].p - po), plan.conjugate() * rig.hand[L].q);
                let u = saturate((t - anim_upper::WOUND) / (SWING_HIT_T - 0.004 - anim_upper::WOUND)); let k0 = u.powf(1.25); let k = if k0 >= 1.0 { 1.0 } else { ((k0 - self.drove) / (1.0 - self.drove)).clamp(0.0, 1.0) }; self.drove = k0; let away = smoothstep(self.upper.strike.hold, self.upper.strike.hold + 0.21, t);
                let was = self.arms; let tool = nlerp(was.0, rig.tool, k); let aim = if k >= 1.0 { tool } else { rig.tool }; let back = rig.wq.conjugate(); let palm = rig.hit - aim * rig.face; let ph = palm - aim * back * rig.wt; let full = b.arm[R].reach() - 0.002;
                let bow = g[Chest as usize] * vec3(0.25, 0.25, -0.35) * (1.0 - smoothstep(0.25, 0.85, u)); let r = arc(was.1[R], (ph + bow - p[ARM[R][0]]).clamp_length_max(full), k); q = nlerp(tool, q, away); let r = r.lerp(rel[R], away); hq[R] = (q * back).normalize(); let o = p[ARM[R][0]] + r + hq[R] * rig.wt; let sh = p[ARM[R][0]]; let bend = (swing_to(was.1[R], r) * was.2[R]).normalize_or(Vec3::NEG_Y); let mut r = r;
                // the handle is round: the fist turns about it until the wrist is as straight as it goes, so the wrist never has to whip
                let ax = q * Vec3::Y; let flat = |v: Vec3| (v - ax * v.dot(ax)).normalize_or(Vec3::ZERO);
                for _ in 0..2 { let (_, _, mid, end) = b.arm[R].solve(sh, sh + r, bend); let (now, want) = (flat(hq[R] * b.h0[R]), flat(end - mid)); let more = now.cross(want).dot(ax).atan2(now.dot(want)); self.roll = (self.roll + (more * smoothstep(0.0, 0.5, self.drove)).clamp(-0.5, 0.5)).clamp(-1.6, 1.6); wq = rig.wq * ry(-self.roll * (1.0 - away)); hq[R] = (q * wq.conjugate()).normalize(); r = o - hq[R] * rig.wt - sh }
                rel[R] = r; rel[L] = (o + q * lp - p[ARM[L][0]]).clamp_length_max(full).lerp(rel[L], away); hq[L] = nlerp((q * lh).normalize(), hq[L], away);
                for s in 0..2 { let moved = swing_to(was.1[s], rel[s]) * was.2[s]; pole[s] = moved.lerp(rig.hand[s].pole.normalize_or(Vec3::NEG_Y), 1.0 - (-32.0 * dt).exp()).normalize_or(Vec3::NEG_Y) } }
            // clear of head and legs: 16 cm and 12 cm on the way, never under 9 cm even while the maul lies on the bark
            let held = self.upper.strike.hold; let on = hits && self.drove >= 1.0 && t <= held; let (rh, rl) = if on { (0.20, 0.09) } else { (0.27, 0.12) };
            let o = p[ARM[R][0]] + rel[R] + hq[R] * rig.wt; let legs = [(ThighL, ShinL, 0.08f32), (ShinL, FootL, 0.06), (ThighR, ShinR, 0.08), (ShinR, FootR, 0.06)]; let mut push = Vec3::ZERO; let head = p[Head as usize] + Vec3::Y * 0.10;
            if swings || self.calm < 0.30 && i.hold == Hold::Pickaxe && detail < 2 { let legs = legs.map(|(a, b, r)| (p[a as usize], p[b as usize], r));
                for _ in 0..8 { let mut most = (0.0f32, Vec3::ZERO); for v in TOOL_POINTS { let x = o + push + q * v; let d = x - head; let l = d.length(); if rh - l > most.0 { most = (rh - l, vec3(d.x, d.y * 0.5, d.z - 0.05).normalize_or(Vec3::NEG_Z)) }
                    for (a, b, r) in legs { let e = b - a; let d = x - a - e * ((x - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0); let l = d.length(); if r + rl - l > most.0 { most = (r + rl - l, vec3(d.x, 0.15, d.z - 0.05).normalize_or(Vec3::NEG_Z)) } } } if most.0 <= 0.0 { break } push += most.1 * most.0 } }
            let d = push - self.shove; self.shove += if hits { d } else { d.clamp_length_max(6.0 * dt) }; if self.shove.length_squared() < 1e-6 { self.shove = Vec3::ZERO }
            // no joint of the arms turns faster than the rest of him may. What that leaves open at the hit, the hands make up by moving
            let turns = hits || self.shove != Vec3::ZERO; self.steered = turns; for pass in 0..4 { for s in 0..2 { let a = ARM[s]; if turns { let (u, l, _, _) = b.arm[s].solve(p[a[0]], p[a[0]] + rel[s] + self.shove, pole[s]); g[a[0]] = u; g[a[1]] = share_twist(l, hq[s], b.arm[s].axis, 0.5); g[a[2]] = hq[s] }
                    let mut up = JOINTS[a[0]].1 as usize; for n in 0..3 { let j = a[n]; let mut x = (g[up].conjugate() * g[j]).normalize(); let was = self.arms.3[s][n]; let turn = 2.0 * x.dot(was).abs().min(1.0).acos(); let m = MAX_SPIN * dt; if turn > m { x = nlerp(was, x, m / turn); self.steered = true } g[j] = (g[up] * x).normalize(); p[j] = p[up] + g[up] * (JOINTS[j].2 - JOINTS[up].2); up = j } }
                if pass == 3 { break } if !(hits && self.drove >= 1.0 && t <= held) { let (qo, o) = ((g[hr] * wq).normalize(), p[hr] + g[hr] * rig.wt); let mut most = (0.01f32, Vec3::ZERO); for v in TOOL_POINTS { let d = o + qo * v - head; let l = d.length(); if 0.21 - l > most.0 { most = (0.21 - l, vec3(d.x, d.y * 0.5, d.z - 0.05).normalize_or(Vec3::NEG_Z)) } for (a, b, r) in legs { let (a, b) = (p[a as usize], p[b as usize]); let e = b - a; let x = o + qo * v; let d = x - a - e * ((x - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0); let l = d.length(); if r + 0.10 - l > most.0 { most = (r + 0.10 - l, vec3(d.x, 0.15, d.z - 0.05).normalize_or(Vec3::NEG_Z)) } } } if most.1 == Vec3::ZERO { break } for s in 0..2 { rel[s] += most.1 * most.0 * 1.5; hq[s] = g[ARM[s][2]] } continue } let left = rig.hit + self.shove - (p[hr] + g[hr] * rig.wt + g[hr] * wq * rig.face); if left.length_squared() < 2.5e-5 { break } for s in 0..2 { rel[s] += left; hq[s] = g[ARM[s][2]] } }
            for s in 0..2 { for n in 0..3 { let j = ARM[s][2] + 1 + n; let par = JOINTS[j].1 as usize; g[j] = (g[par] * curls[s][n]).normalize(); p[j] = p[par] + g[par] * (JOINTS[j].2 - JOINTS[par].2) } } for (n, q) in index.iter().enumerate() { let j = Weapon as usize + 1 + n; let par = JOINTS[j].1 as usize; g[j] = (g[par] * *q).normalize(); p[j] = p[par] + g[par] * (JOINTS[j].2 - JOINTS[par].2) } }
        { let l = |s: usize, n: usize| { let j = ARM[s][n]; (g[JOINTS[j].1 as usize].conjugate() * g[j]).normalize() }; self.arms = ((g[HandR as usize] * wq).normalize(), [0, 1].map(|s| p[ARM[s][2]] - p[ARM[s][0]]), [0, 1].map(|s| (p[ARM[s][1]] - (p[ARM[s][0]] + p[ARM[s][2]]) * 0.5).normalize_or(rig.hand[s].pole)), [0, 1].map(|s| [0, 1, 2].map(|n| l(s, n)))) }
        // the weapon sits in the fist; while the bolt is worked it stays put instead
        let (hr, w) = (HandR as usize, Weapon as usize); p[w] = p[hr] + g[hr] * rig.wt; g[w] = (g[hr] * wq).normalize(); if let Some((fp, fq, k)) = rig.wfree { p[w] = p[w].lerp(fp, k); g[w] = nlerp(g[w], fq, k); }
        // gear/pickaxe is modelled with its pry blade towards -Z and the maul behind it. The maul is the smashing part, so the tool is turned half round its
        // haft: the maul leads and the blade trails. Everything above poses the hands on the unturned haft, which is the same line
        if i.hold == Hold::Pickaxe { g[w] = g[w] * Quat::from_xyzw(0.0, 1.0, 0.0, 0.0); }
        for j in 0..NJ { let m = Mat4::from_rotation_translation(g[j], p[j]); self.joints[j] = m; let o = p[j] - g[j] * JOINTS[j].2; self.palette[j] = Mat4 { w_axis: o.extend(1.0), ..m }; }
    }

    /// Coat tails / scarf / hair: springs chasing the direction of gravity plus airflow, evaluated in the frame they hang from.
    fn dangles(&mut self, g: &mut [Quat; NJ], rig: &Rig, i: &AnimInput, dt: f32, detail: u8) {
        let gust = { let s = self.vz.length(); 0.10 + 0.13 * smoothstep(4.5, 8.0, s) * (1.0 - smoothstep(10.0, 18.0, s)) }; let wind = -self.vz * vec3(gust, 0.055, gust); let spd = self.vz.length(); let t = self.time; let fl = (t * 9.3).sin() * 0.5 + (t * 15.1 + 1.0).sin() * 0.3; let flut = fl * (spd * 0.012).min(0.16); let swing = (i.yaw_rate * 0.05).clamp(-0.4, 0.4); let hop = -self.hvel.y * 0.10;
        let b0 = nlerp(rig.cq, rig.hq, 0.45); let bases = [b0, rig.hq, rig.hq];
        let aim = |base: Quat, k: f32| { let f = base.conjugate() * (vec3(0.0, -1.0, 0.0) + wind * k); let f = f + vec3(0.0, -0.9, 0.1); let dn = (-f.y).max(0.25); ((f.z / dn).atan().clamp(-0.03, 1.35), (f.x / dn).atan().clamp(-0.7, 0.7)) };
        // far away one shared bend drives every chain
        if detail >= 2 { let (p, r) = aim(b0, 1.0); let k = 1.0 - (-9.0 * dt).exp(); let r = r - swing; let s = &mut self.back; let (p, r) = (s[0][0].x + (p - s[0][0].x) * k, s[0][1].x + (r - s[0][1].x) * k); for b in s.iter_mut() { b[0].x = p; b[1].x = r; b[0].v = 0.0; b[1].v = 0.0 } let (hp, hr) = (p.min(1.0) * 0.8, r * 0.8); self.hair[0].x = hp; self.hair[1].x = hr; self.hair[0].v = 0.0; self.hair[1].v = 0.0;
            let q = rz(r) * rx(-p); g[J::Back1 as usize] = b0 * q; let h = rig.hq * q; g[J::Back2 as usize] = h; g[J::Back3 as usize] = h; g[J::HairA as usize] = rig.hdq * rz(hr) * rx(-hp); return }
        for n in 0..3 { let fnn = n as f32; let (p, r) = aim(bases[n], 0.75 + 0.35 * fnn); let p = (p + flut * (0.5 + 0.5 * fnn) + hop * (1.0 + fnn)).max(-0.03); let r = r - swing * (0.5 + 0.4 * fnn) + flut * 0.3; let s = &mut self.back[n];
            let f = 2.5 - 0.45 * fnn; let (p, r) = (s[0].update(p, f, 0.42, dt).clamp(-0.06, 1.6), s[1].update(r, f, 0.40, dt).clamp(-0.9, 0.9)); g[J::Back1 as usize + n] = bases[n] * rz(r) * rx(-p); }
        let (p, r) = aim(rig.hdq, 0.9); let s = &mut self.hair; let (p, r) = (p * 0.75 + flut + hop * 1.2, r * 0.7 - swing * 0.8); let (p, r) = (s[0].update(p, 2.9, 0.38, dt).clamp(-0.12, 1.2), s[1].update(r, 2.9, 0.38, dt).clamp(-0.8, 0.8)); g[J::HairA as usize] = rig.hdq * rz(r) * rx(-p);
    }
}
/// Joint slew limits: rad/s and m/s.
/// The outline of the pickaxe's working end and handle, from the palm, as it is held (maul towards -Z)
const TOOL_POINTS: [Vec3; 11] = [vec3(0.0, 0.33, 0.367), vec3(0.0, 0.40, 0.25), vec3(0.0, 0.42, 0.12), vec3(0.0, 0.58, 0.0), vec3(0.0, 0.49, -0.29), vec3(0.06, 0.37, -0.29), vec3(-0.06, 0.37, -0.29), vec3(0.0, 0.42, -0.14), vec3(0.0, 0.22, 0.0), vec3(0.0, -0.15, 0.0), vec3(0.0, -0.275, 0.0)];
/// The shortest turn from one direction to another: a limb moved this way keeps its own twist
/// The arms as drawn last: how the tool lay, hands from their shoulders, where the elbows pointed, the joints against their parents
type Arms = (Quat, [Vec3; 2], [Vec3; 2], [[Quat; 3]; 2]);
/// Part of the way from one place around a shoulder to another: on an arc, not through the joint
fn arc(a: Vec3, b: Vec3, k: f32) -> Vec3 { let (x, y) = (a.length(), b.length()); nlerp(Quat::IDENTITY, swing_to(a, b), k) * a.normalize_or(Vec3::Y) * lerp(x, y, k) }
fn swing_to(a: Vec3, b: Vec3) -> Quat { Quat::from_rotation_arc(a.normalize_or(Vec3::Y), b.normalize_or(Vec3::Y)) }
/// How far the drawn body may leave the simulated one during a blow (agreed with 3C: others shoot at what they see, and the shapes that can be hit do not move)
const MAX_SHIFT: f32 = 0.30;
/// One swing of the pickaxe, seconds (pal_sim)
const SWING_TIME: f32 = 0.5;
const MAX_SPIN: f32 = 42.0;
/// Ankles, rad/s. A sprinting foot peaks near 33.
const MAX_FOOT: f32 = 36.0;
const MAX_HIP: f32 = 8.5;
/// How fast the hips may drop to let a far foot reach, m/s; the heel rolls up to cover the rest.
const MAX_SINK: f32 = 1.4;
/// Shortest-arc blends between two legal poses can pass through an illegal one: keep hinges from over-folding and wrists/ankles from winding up.
fn guard(j: usize, q: Quat) -> Quat {
    match j {
        8 | 15 | 21 | 25 => { let l = &if j < 20 { &binds().arm[(j > 10) as usize] } else { &binds().leg[(j > 22) as usize] }; let up = JOINTS[j].2 - JOINTS[JOINTS[j].1 as usize].2; let u = up.normalize(); let d = q * l.axis; let a = u.angle_between(d); if a > 2.6 { let n = u.cross(d); if n.length_squared() > 1e-6 { return (Quat::from_axis_angle(n.normalize(), 2.6 - a) * q).normalize() } } q }
        9 | 16 | 22 | 26 => { let q = if q.w < 0.0 { -q } else { q }; if q.w > 0.74 { return q } let a = 2.0 * q.w.min(1.0).acos(); let m = if j < 20 { 2.15 } else { 1.5 }; if a > m { Quat::from_axis_angle(q.xyz().normalize_or(Vec3::X), m) } else { q } }
        _ => q,
    }
}
/// Garbage in must not poison the springs.
fn sanitize(i: &AnimInput) -> AnimInput { let f = |x: f32, m: f32| if x.is_finite() { x.clamp(-m, m) } else { 0.0 }; let v = i.vel_local; AnimInput { vel_local: vec3(f(v.x, 80.0), f(v.y, 80.0), f(v.z, 80.0)), yaw: if i.yaw.is_finite() { i.yaw } else { 0.0 }, aim_pitch: f(i.aim_pitch, 1.55), yaw_rate: f(i.yaw_rate, 30.0), ads: f(i.ads, 1.0).max(0.0), time_in_air: f(i.time_in_air, 1e4).max(0.0), land_impact: f(i.land_impact, 60.0).max(0.0), action_t: f(i.action_t, 1.0).max(0.0), slope: f(i.slope, 1.2), ..*i } }
