//! Per-actor animation. Pipeline each frame: gait (planted feet) -> pelvis -> upper body & weapon -> limb IK -> dangles -> inertialisation -> palette.
//! Everything is authored in this crate: curves, poses and timings in `anim_gait`, `anim_upper`, `anim_modes`.
use pal_core::{math::*, skeleton::*, *};
#[path = "anim_gait.rs"] mod anim_gait;
#[path = "anim_math.rs"] mod anim_math;
#[path = "anim_modes.rs"] mod anim_modes;
#[path = "anim_swim.rs"] mod anim_swim;
#[path = "anim_seat.rs"] mod anim_seat;
#[cfg(test)] #[path = "anim_tests.rs"] mod anim_tests;
#[path = "anim_upper.rs"] mod anim_upper;
pub use anim_gait::cycle_length;
pub use anim_modes::GLIDER_HANDS;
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
enum Base { Ground, Air, Swim, Seat, Mode(MoveMode) }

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
    left: Option<Vec3>, sight: Option<f32>, pending: Option<f32>, hit: Option<(Vec3, f32)>,
    back: [[Spring; 2]; 3], hair: [Spring; 2],
    out: [Quat; NJ], tgt: [Quat; NJ], omega: [Vec3; NJ], ofs: [Inert; NJ], hofs: Inert, hout: Vec3, htgt: Vec3, hvel: Vec3, /// model-space foot rotations shown last frame, valid when `soled`
    sole: [Quat; 2], soled: bool, rush: f32, fresh: f32, water: Option<Swim>, swim: Swimmer, armed: f32, seat: Option<pal_core::vehicle::SeatPose>, seated: Seated,
}
impl Default for Animator { fn default() -> Self { Self::new() } }

impl Animator {
    pub fn new() -> Self {
        Animator { palette: vec![Mat4::IDENTITY; JN], prev_palette: vec![Mat4::IDENTITY; JN], joints: JOINTS.iter().map(|j| Mat4::from_translation(j.2)).collect(),
            gait: Gait::new(), upper: Upper::new(), modes: Modes::default(), base: Base::Ground, base_t: 9.0, time: 0.0, first: true, seed: 0.0, yaw: 0.0, hold: Hold::Empty, action: ActionKind::None, seq: 0, celebrate: 0.0, celebrate_t: 0.0,
            crouch: Spring::default(), squash: Spring::default(), give: 2.7, heavy: 0.0, sprint: 0.0, lag: Vec2::ZERO, lean: Vec2::ZERO, bank: 0.0, reach: 0.0, gnd: 0.0, vy: 0.0, shift: 0.0, over: Vec2::ZERO, brake: Spring::default(), bdir: Vec2::ZERO, vz: Vec3::ZERO, left: None, sight: None, pending: None, hit: None,
            back: Default::default(), hair: Default::default(), out: [Quat::IDENTITY; NJ], tgt: [Quat::IDENTITY; NJ], omega: [Vec3::ZERO; NJ], ofs: [Inert::ZERO; NJ], hofs: Inert::ZERO, hout: bp(J::Hips), htgt: bp(J::Hips), hvel: Vec3::ZERO, sole: [Quat::IDENTITY; 2], soled: false, rush: 0.0, fresh: 1.0, water: None, swim: Swimmer::default(), armed: 0.0, seat: None, seated: Seated::default() }
    }
    /// Support-hand contact point in weapon space (surface the left palm touches). `None` = built-in default for the current hold.
    pub fn set_left_hand(&mut self, p: Option<Vec3>) { self.left = p; }
    /// Height of the sight line above the grip origin; aiming down sights brings exactly this line to the eye. `None` = default for the hold.
    pub fn set_sight_height(&mut self, h: Option<f32>) { self.sight = h; }
    /// What is in hand. `Hold` alone cannot tell a bandage from a medkit or a charge cell, nor one shotgun from the other. `None` = generic.
    pub fn set_item(&mut self, k: Option<ItemKind>) { self.upper.item = k; }
    /// In the water? Call before every `update`; `None` on dry land. The arms and legs follow `Swim::phase`.
    pub fn set_swim(&mut self, w: Option<Swim>) { self.water = w.map(Swim::clean); }
    /// The pickaxe connected (call once, on the frame the hit resolves): the upper body holds for `HIT_STOP` and catches up; legs and simulation time carry on.
    pub fn contact(&mut self, crit: bool) { if self.action == ActionKind::Swing || self.first { self.upper.contact(crit) } }
    /// Knocked by a shot or blast travelling along `dir` in actor space (x right, y up, z FORWARD, like `vel_local`); `strength` 0..1.
    /// Also remembered as the direction to fall in if this was the killing one.
    pub fn flinch(&mut self, dir: Vec3, strength: f32) { if !dir.is_finite() || !strength.is_finite() { return } self.upper.flinch(vec3(dir.x, dir.y, -dir.z), strength); self.set_hit(dir) }
    /// Direction the last hit was travelling (actor space, z FORWARD), used by an elimination within the next half second. No flinch.
    pub fn set_hit(&mut self, dir: Vec3) { if dir.is_finite() { self.hit = Some((vec3(dir.x, dir.y, -dir.z), 0.0)) } }
    /// Forget all history (respawn, teleport, camera cut): the next update snaps to its pose with zero motion vectors.
    pub fn reset(&mut self) { let (l, s, k) = (self.left, self.sight, self.upper.item); *self = Self::new(); self.left = l; self.sight = s; self.upper.item = k; }
    /// Call on frames where `update` is skipped (distant LOD) so stale motion vectors are not reused.
    pub fn freeze(&mut self) { self.prev_palette.copy_from_slice(&self.palette); }
    /// Model-space transform for the held item (item meshes point -Z from their grip).
    pub fn weapon_xform(&self) -> Mat4 { self.joints[J::Weapon as usize] }
    /// Model-space transform for "gear/glider" while in `MoveMode::Glide` (glider origin = hand grip point).
    pub fn glider_xform(&self) -> Mat4 { Mat4::from_rotation_translation(self.modes.glider.1, self.modes.glider.0) }
    /// Feet that touched down during the last update (left, right): exact footstep timing for dust and sound.
    pub fn foot_strikes(&self) -> [bool; 2] { [self.gait.feet[0].strike, self.gait.feet[1].strike] }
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
            if i.action != ActionKind::None { self.upper.begin(i.action, i.hold, i.action_seq) } self.seq = i.action_seq; self.action = i.action; }
        // --- base state
        let air = !i.grounded && (self.base == Base::Air || i.time_in_air > 0.07 || v3.y > 1.5); let want = match i.mode { m if self.seat.is_some() && m != MoveMode::Dead => Base::Seat, MoveMode::Ground => if self.water.is_some_and(|w| w.afloat) && !(air && v3.y > 1.5) { Base::Swim } else if air { Base::Air } else { Base::Ground }, m => Base::Mode(m) };
        if want != self.base {
            let half = match (self.base, want) { (_, Base::Seat) => 0.07, (Base::Seat, _) => 0.10, (Base::Air, Base::Swim) => 0.05, (_, Base::Swim) => 0.11, (Base::Swim, Base::Ground) => 0.13, (Base::Swim, Base::Air) => 0.075, (Base::Ground, Base::Air) => 0.05, (Base::Air, Base::Ground) => 0.035, (_, Base::Mode(MoveMode::Dead)) => 0.06, (Base::Mode(MoveMode::Transport), _) | (_, Base::Mode(MoveMode::Transport)) => 0.09, (_, Base::Mode(_)) => 0.13, (Base::Mode(_), _) => 0.08, _ => 0.05 };
            self.soften(half); if want == Base::Air { self.gait.takeoff() }
            if want == Base::Seat { self.seated.enter() }
            if want == Base::Swim { let fell = if self.base == Base::Air || matches!(self.base, Base::Mode(_)) { self.vy.min(v3.y).min(-i.land_impact) } else { 0.0 }; self.swim.enter(v, fell) }
            if want == Base::Ground && matches!(self.base, Base::Swim | Base::Seat) { self.gait.land(speed) } else if want == Base::Ground { self.gait.land(speed); let hit = i.land_impact.max(-self.vy).max(if matches!(self.base, Base::Mode(MoveMode::Glide)) { 6.0 } else { 0.0 }).min(24.0); self.heavy = smoothstep(15.5, 19.0, hit); self.give = lerp(3.6, 2.0, self.heavy); self.squash.v += hit * lerp(lerp(2.1, 2.45, smoothstep(8.0, 15.0, hit)), 2.1, self.heavy); }
            if let Base::Mode(m) = want { self.modes.enter(m, v, self.seed, self.hit.filter(|h| h.1 < 0.5).map(|h| h.0)); if m == MoveMode::Dead { self.modes.lie(ground) } } self.base = want; self.base_t = 0.0;
        }
        self.base_t += dt; self.vy = v3.y; self.vz = damp3(self.vz, v3, 14.0, dt); let grounded = self.base == Base::Ground;
        // --- shared signals
        self.crouch.update(i.crouch as u8 as f32, 4.2, 0.85, dt); let crouch = saturate(self.crouch.x); let sq = self.squash.update(0.0, self.give, 0.72, dt).clamp(-0.2, 1.15); let moving_fwd = v.y < -0.5 * speed.max(0.1);
        self.sprint = damp(self.sprint, (i.sprint && speed > 4.5 && moving_fwd && i.mode == MoveMode::Ground && !i.crouch) as u8 as f32, 10.0, dt); let sprint = self.sprint;
        let cel = i.action == ActionKind::Celebrate && i.mode == MoveMode::Ground; self.celebrate_t = if cel { self.celebrate_t + dt } else if self.celebrate < 0.01 { 0.0 } else { self.celebrate_t + dt }; self.celebrate = damp(self.celebrate, cel as u8 as f32, 9.0, dt);
        self.upper.tick(i, sprint, dt);
        let mut rig = Rig::default();
        if let Base::Mode(_) = self.base { self.modes.pose(&mut rig, i, v3, self.base_t, self.time, dt); let h = matches!(i.hold, Hold::Empty) || i.mode == MoveMode::Skydive || i.mode == MoveMode::Glide; if !h { let b = binds(); let href = hand_rot(R, vec3(-0.13, -0.17, -0.97), vec3(-1.0, 0.0, 0.1)); rig.wq = href.conjugate(); rig.wt = b.h0[R] * 0.078 + b.p0[R] * def(i.hold).thick; } self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
        else if let (Base::Seat, Some(s)) = (self.base, self.seat) { self.seated.pose(&mut rig, &mut self.upper, i, &s, self.time, self.left, self.sight, dt); if s.role == pal_core::vehicle::SeatRole::Driver && i.hold != Hold::Empty { self.swim.sling = 1.0 } else { self.swim.sling = 0.0 }
            self.lag = Vec2::ZERO; self.lean = Vec2::ZERO; self.reach = 0.0; self.gnd = 0.0; self.gait.hip_yaw = 0.0; for f in &mut self.gait.feet { f.planted = false } }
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
        if self.first { self.prev_palette.copy_from_slice(&self.palette); self.first = false; }
    }

    #[allow(clippy::too_many_arguments)]
    fn stand(&mut self, rig: &mut Rig, i: &AnimInput, v: Vec2, v3: Vec3, dyaw: f32, dt: f32, detail: u8, ground: &dyn Fn(f32, f32) -> f32, crouch: f32, sq: f32, sprint: f32, grounded: bool) {
        let d = def(i.hold); let speed = v.length(); let aimed = self.upper.aimed; let bladed = if d.gun { lerp(0.45, 1.0, aimed) } else if i.hold == Hold::Pickaxe { lerp(0.35, 0.95, self.upper.brace) } else if i.hold == Hold::Throwable { 0.8 * self.upper.brace } else { 0.0 };
        let blade = lerp(d.blade * 0.45, d.blade * 0.95, aimed) + self.upper.hip_yaw; let before = self.gait.shown(); let was = self.gait.moving;
        let st = self.gait.update(v, dyaw, dt, grounded, sprint, crouch, blade, bladed, i.yaw_rate); self.gait.settle(before, (was != self.gait.moving || self.gait.flip) && grounded, dt); self.gait.ground(if detail == 0 && grounded { Some(ground) } else { None }, dt);
        if self.gait.flip { self.soften(0.06) }
        // --- stopping: the hips sink back over the planted feet while the chest carries on, then both settle
        if was && !self.gait.moving && grounded { self.bdir = self.lag.normalize_or_zero(); self.brake.v += self.lag.length().min(8.0) * 0.50; } self.brake.update(0.0, 1.9, 0.62, dt); let brk = self.brake.x.clamp(-0.2, 0.35) * grounded as u8 as f32;
        // --- starting: the body loads over the standing foot and tips before the stride is up to speed
        if !was && self.gait.moving && grounded { self.fresh = 0.0; if self.squash.x < 0.05 { self.give = 2.7 } self.squash.v += lerp(2.6, 4.2, i.sprint as u8 as f32) } else { self.fresh += dt } self.rush = damp(self.rush, sprint * smoothstep(0.10, 0.40, self.fresh), 5.0, dt);
        // --- lean: into acceleration (lagged velocity), into speed, into turns, up slopes
        self.lag += (v - self.lag) * (1.0 - (-6.5 * dt).exp()); let slowing = v.length_squared() < self.lag.length_squared(); let acc = ((v - self.lag) * if slowing { 0.018 } else { 0.034 }).clamp_length_max(lerp(0.20, 0.12, sprint)); let dir = self.gait.dir; let steady = dir * ((curve(&[(0.5, 0.0), (3.0, 0.05), (5.6, 0.175), (7.8, 0.195)], self.gait.pose) + 0.138 * self.rush) * lerp(0.45, 1.0, saturate(st.fwd * 0.5 + 0.5)) * lerp(1.0, 0.55, aimed));
        self.bank = damp(self.bank, (i.yaw_rate * speed * 0.011).clamp(-0.16, 0.16), 8.0, dt); let fwdv = vec2(0.0, -1.0); let slope = i.slope.clamp(-0.7, 0.7) * 0.22 * st.mv * -dir.y.min(0.0);
        let air = !grounded as u8 as f32; let want = acc + self.bdir * brk + steady * lerp(1.0, 0.6, air) + vec2(-self.bank, 0.0) + fwdv * (slope + air * 0.05); self.lean += (want - self.lean) * (1.0 - (-lerp(34.0, 17.0, smoothstep(0.05, 0.20, self.fresh)) * dt).exp());
        // --- pelvis
        let t = self.time; let idle = (1.0 - st.mv) * (1.0 - air); self.shift = damp(self.shift, { let x = (t * 0.55).sin() + (t * 0.31 + 1.7).sin() * 0.7; x / (0.35 + x.abs()) * 1.2 } * lerp(1.0, 0.25, aimed.max(crouch)), 2.5, dt); let sh = self.shift * idle * (1.0 - self.upper.brace); let br = (t * TAU * 0.26).sin();
        let base = lerp(lerp(lerp(0.018, 0.050, aimed.max(bladed * 0.4)), lerp(0.045, 0.085, st.run), st.mv), 0.095, sprint); let drop = lerp(base, lerp(0.36, 0.25, st.mv), crouch) + sq * 0.31 * (1.0 - crouch * 0.6) + self.upper.drop + brk.max(0.0) * 0.36;
        let (cy, lift) = if self.celebrate > 0.001 { let c = celebrate_body(self.celebrate_t); (c.0 * self.celebrate, c.1 * self.celebrate) } else { (0.0, 0.0) };
        let mid = (self.gait.feet[L].ball + self.gait.feet[R].ball) * 0.5; let hyaw = self.gait.hip_yaw; let mut hp = vec3(st.sway * hyaw.cos() + sh * 0.040, 0.98 - drop + st.bob + 0.0035 * br * idle + cy - sh.abs() * 0.010, 0.0); { let w = 1.0 - 0.65 * st.mv; hp.x += self.upper.shift.x * w; hp.z -= self.upper.shift.y * w; }
        // idle: stand over the feet. moving: hips sit slightly behind the leaning chest
        self.over += (vec2((mid.x * 0.75).clamp(-0.12, 0.12), ((mid.y + 0.13) * 0.8).clamp(-0.14, 0.14)) * idle - self.over) * (1.0 - (-11.0 * dt).exp()); hp.x += self.over.x - self.bdir.x * brk * 0.30; hp.z += self.over.y - self.bdir.y * brk * 0.30 + 0.07 * crouch + 0.05 * sq; { let back = lerp(0.22, 0.08, st.run.max(sprint) * st.fwd.max(0.0)); hp.x -= self.lean.x * back; hp.z -= self.lean.y * back; }
        if air > 0.0 { hp.y = 0.96 + smoothstep(-6.0, 6.0, v3.y) * 0.02 - crouch * 0.2; }
        // --- ground adaptation
        let g = if grounded { let (a, b) = (self.gait.feet[L].gy, self.gait.feet[R].gy); let lo = a.min(b); let hi = a.max(b); lo.max(hi - 0.42) } else { 0.0 }; self.gnd = damp(self.gnd, g, 16.0, dt); hp.y += self.gnd;
        let mut feet = if grounded { let mut f = [L, R].map(|s| { let g = &mut self.gait.feet[s]; if !g.planted { g.roll *= (-13.0 * dt).exp() } else { let h = if s == R && !self.gait.moving { self.upper.heel } else { 0.0 }; g.roll = damp(g.roll, h, 30.0, dt) } let r = g.roll; self.gait.foot(s, r) }); for f in &mut f { f.p.y += lift.max(0.0); if lift > 0.0 { f.q = f.q * rx(-lift * 3.0); } } f } else { self.gait.air_feet(hp, v3.y, speed, self.base_t) };
        // lower the hips until every loaded leg reaches; this is what makes long strides and steps look weighted
        if grounded { let b = binds(); let mut need = 0.0f32; for s in 0..2 { let f = &self.gait.feet[s]; let w = if f.planted { 1.0 } else { 0.0 }; if w == 0.0 { continue } let hj = hp + ry(hyaw + st.pel_yaw) * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let r = vec2(hj.x - feet[s].p.x, hj.z - feet[s].p.z).length(); let m = b.leg[s].reach() * 0.985; let y = feet[s].p.y + (m * m - r * r).max(0.04).sqrt(); need = need.max(hj.y - y) }
            let need = need.clamp(0.0, 0.40); { let next = damp(self.reach, need, if need > self.reach { 45.0 } else { 8.0 }, dt); self.reach = next.clamp(self.reach - 0.75 * MAX_SINK * dt, self.reach + MAX_SINK * dt); } hp.y -= self.reach;
            // whatever is still missing comes from rolling further onto the ball of the foot, never from dragging it
            for s in 0..2 { if !self.gait.feet[s].planted || lift > 0.0 { continue } let hj = hp + ry(hyaw + st.pel_yaw) * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let r = b.leg[s].reach() - 0.022; let mut x = self.gait.feet[s].roll; let top = (x + 24.0 * dt).min(0.8); for _ in 0..3 { let over = feet[s].p.distance(hj) - r; if over <= 0.0 { break } x = (x + over * 9.0).min(top); feet[s] = self.gait.foot(s, x); } self.gait.feet[s].roll = x; } } else { self.reach = damp(self.reach, 0.0, 12.0, dt) }
        for f in &mut feet { f.p.y = f.p.y.min(hp.y - 0.33) }
        rig.hp = hp; rig.foot = feet;
        let ctx = Ctx { i, st: &st, time: t, hip_yaw: hyaw, lean: self.lean, hip_roll: st.pel_roll - sh * 0.050, left: self.left, sight: self.sight, air: air * smoothstep(0.0, 0.12, self.base_t), vy: v3.y, squash: sq.max(0.0) * (1.0 + 0.8 * self.heavy), lead: if self.gait.lead == L { 1.0 } else { -1.0 }, go: smoothstep(0.5, 4.0, speed) };
        self.upper.pose(rig, &ctx);
        // --- a hard landing: the free hand goes down to catch the weight, the other keeps the item
        if self.heavy > 0.0 && grounded { let k = self.heavy * smoothstep(0.12, 0.55, sq) * (1.0 - saturate(aimed * 2.0)) * matches!(i.action, ActionKind::None) as u8 as f32; if k > 0.0 { let h = &mut rig.hand[L]; h.p = h.p.lerp(vec3(hp.x - 0.27, self.gnd + 0.10, hp.z - 0.36), k); h.q = nlerp(h.q, hand_rot(L, vec3(-0.25, -0.45, -0.85), vec3(0.0, -0.95, 0.30)), k); } else if self.base_t > 0.6 { self.heavy = 0.0 } }
        if self.celebrate > 0.001 { celebrate_arms(rig, self.celebrate_t, i.hold == Hold::Empty, self.celebrate) }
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
        g[Weapon as usize] = rig.hand[R].q * rig.wq;
        // --- to local space, absorb discontinuities
        let mut lq = [Quat::IDENTITY; NJ]; for j in 1..NJ { lq[j] = g[JOINTS[j].1 as usize].conjugate() * g[j]; }
        let pend = self.pending.take(); let snap = self.first; let jump = (0.5 * (0.30 + 0.36 * (dt * 60.0).min(2.0))).cos(); let mut live = false; let inv = 1.0 / dt; let slew = (0.5 * MAX_SPIN * dt).min(1.57).cos();
        for j in 1..NJ { let t = lq[j];
            if snap { self.soled = false; self.out[j] = t; self.omega[j] = Vec3::ZERO; self.ofs[j] = Inert::ZERO; self.tgt[j] = t; continue }
            if j != Weapon as usize && (pend.is_some() || t.dot(self.tgt[j]).abs() < jump) { let o = &mut self.ofs[j]; let d = self.out[j] * t.conjugate(); let d = if d.w < 0.0 { -d } else { d }; o.x = d.to_scaled_axis(); o.k = pend.unwrap_or(26.0); let hinge = matches!(JOINTS[j].1 as usize, 7 | 14 | 20 | 24); o.v = if hinge { Vec3::ZERO } else { (self.omega[j] * 0.5).clamp_length_max(o.k * 0.3) }; }
            self.tgt[j] = t; let o = &mut self.ofs[j]; let r = if o.live() { live = true; o.decay(dt); (Quat::from_scaled_axis(o.x) * t).normalize() } else { t };
            // anatomical limits, then a slew limit far above any authored speed: whatever the inputs do, nothing can teleport
            let mut r = r; if matches!(j, 9 | 16 | 22 | 26) || (live && matches!(j, 8 | 15 | 21 | 25)) { let c = guard(j, r); if c.dot(r).abs() < 0.999_99 { live = true; r = c } }
            if j != Weapon as usize && r.dot(self.out[j]).abs() < slew { let a = 2.0 * r.dot(self.out[j]).abs().min(1.0).acos(); let m = MAX_SPIN * dt; if a > m { live = true; r = if matches!(j, 9 | 16 | 22 | 26) { let lg = |q: Quat| (if q.w < 0.0 { -q } else { q }).to_scaled_axis(); let (x, y) = (lg(self.out[j]), lg(r)); Quat::from_scaled_axis(x + (y - x).clamp_length_max(m)) } else { nlerp(self.out[j], r, m / a) }; } }
            // a foot is judged by how it turns against the body: an ankle leaving its limit must not whip round while the leg folds
            if matches!(j, 22 | 26) { let k = (j > 22) as usize; let mut up = Quat::IDENTITY; let mut p = JOINTS[j].1 as usize; while p > 0 { up = self.out[p] * up; p = JOINTS[p].1 as usize; } let q = up * r; let a = 2.0 * q.dot(self.sole[k]).abs().min(1.0).acos(); let m = MAX_FOOT * dt; let q = if a > m && self.soled { live = true; nlerp(self.sole[k], q, m / a) } else { q }; r = guard(j, (up.conjugate() * q).normalize()); self.sole[k] = up * r; }
            if detail < 2 || live { let d = r * self.out[j].conjugate(); self.omega[j] = d.xyz() * (2.0 * inv * d.w.signum()); } self.out[j] = r; }
        self.soled = !snap;
        let mut hp = rig.hp; if snap { self.hofs = Inert::ZERO } else if pend.is_some() || hp.distance(self.htgt) > 0.12 + 0.1 * dt * 60.0 { self.hofs = Inert { x: self.hout - hp, v: (self.hvel * 0.6).clamp_length_max(4.0), k: pend.unwrap_or(24.0) } }
        self.htgt = hp; if self.hofs.live() { live = true; self.hofs.decay(dt); hp += self.hofs.x } if !snap { let d = hp - self.hout; let m = MAX_HIP * dt; if d.length() > m { live = true; hp = self.hout + d.normalize() * m } } self.hvel = if snap { Vec3::ZERO } else { (hp - self.hout) * inv }; self.hout = hp;
        // --- forward kinematics (rotations are already known unless something is being blended)
        let mut p = [Vec3::ZERO; NJ]; if live { for j in 1..NJ { g[j] = (g[JOINTS[j].1 as usize] * self.out[j]).normalize(); } }
        p[Hips as usize] = hp; for j in 2..NJ { let a = JOINTS[j].1 as usize; p[j] = p[a] + g[a] * (JOINTS[j].2 - JOINTS[a].2); }
        // the weapon sits in the fist; while the bolt is worked it stays put instead
        let (hr, w) = (HandR as usize, Weapon as usize); p[w] = p[hr] + g[hr] * rig.wt; g[w] = (g[hr] * rig.wq).normalize(); if let Some((fp, fq, k)) = rig.wfree { p[w] = p[w].lerp(fp, k); g[w] = nlerp(g[w], fq, k); }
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
