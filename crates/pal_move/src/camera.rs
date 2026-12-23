//! Over-the-right-shoulder camera rig and the gameplay aim that matches it.
//!
//! The camera always sits on the line `shoulder - look * distance`. Collision, build pull-back, ADS zoom-in and scopes only change
//! `distance`, so the point under the crosshair does not depend on them and `aim()` can ignore all of that easing.
//! Hip and ADS share one shoulder point: aiming in never slides the crosshair off the target.
//!
//! Cosmetic motion (`Pulse`, shake, landing dip, trailing) only moves along the view line, rolls, zooms, or shifts sideways and turns back so the
//! point under the crosshair stays there. Recoil is gameplay: it swings the whole boom, exactly like the mouse.
use crate::controller::with_near;
use crate::probe::Near3;
use crate::*;
use pal_core::math::*;
use pal_core::scene::Camera;

#[derive(Clone, Debug, Default)]
pub struct CameraRig { /// eased 0..1
    pub ads: f32, pub scope: f32, /// trauma 0..1; displayed shake is its square
    pub shake: f32,
    /// draw the player's own character with this opacity (0 = hide): the camera has been squeezed into the body, or a scope is up
    pub char_alpha: f32,
    /// this frame is a hard cut (first frame or teleport): reset temporal history
    pub cut: bool,
    /// zoom of the gun in hand when fully aimed (`GunStats::ads_fov_mul`); 0 = the default 0.78
    pub ads_fov: f32, /// 0..1 speed of whatever carries the player (cargo line): widens the view by up to 8 %
    pub ride: f32, /// steady lean in radians while carried, within the roll limit
    pub bank: f32,
    /// height of the water the player is in: the camera stays `ABOVE_WATER` over it by coming closer along the view line. None = dry
    pub water: Option<f32>,
    /// 1 - shake setting, so that the default (0) is full strength
    calm: f32, push: Kick, roll: Kick, zoom: Kick, dip: Kick, trail: [Kick; 2], vel: Vec3, room: f32,
    live: bool, last: Vec3, y: f32, vy: f32, climb: f32, h: f32, pub(crate) back: f32, side: f32, near: f32, up: f32, want: Frame, fov_mul: f32, t: f32 }
#[derive(Clone, Copy, Debug)]
pub struct CamInput { /// interpolated raw feet position (`MoveState::pos`, NOT `visual_pos()`)
    pub pos: Vec3, pub yaw: f32, pub pitch: f32, pub mode: MoveMode, pub crouch: bool, pub sprint: bool, /// 0..1, a step or an already eased ramp; followed at 1/0.12 s
    pub ads: f32, pub scoped: bool, pub building: bool, /// horizontal field of view on a 16:10 screen, degrees
    pub fov_deg: f32, /// recoil view kick (pitch, yaw) radians, visual only
    pub kick: Vec2, pub vel: Vec3 }

/// A cosmetic camera answer to one event. It shows at half strength on the first frame, peaks within 50 ms and returns without swinging through.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pulse { /// metres away from the scene (negative = forward)
    pub push: f32, /// radians; positive tips the camera to its left
    pub roll: f32, /// fraction of the view angle; positive = closer
    pub zoom: f32, /// added shake
    pub trauma: f32, /// seconds until 95 % of it is gone
    pub secs: f32 }
/// Critically damped return to 0.
#[derive(Clone, Copy, Debug, Default)]
struct Kick { x: f32, v: f32, w: f32 }
impl Kick {
    /// Half of `p` at once, a peak of exactly `p` at 0.77 / w.
    fn hit(&mut self, p: f32, secs: f32) { if p != 0.0 { self.w = 5.5 / secs.clamp(0.05, 2.0); self.x += p * 0.5; self.v += p * 1.65 * self.w } }
    /// Starts from rest, peaks at `p` after 1 / w.
    fn shove(&mut self, p: f32, w: f32) { self.w = w; self.v += p * w * std::f32::consts::E }
    fn update(&mut self, dt: f32) -> f32 { let k = self.v + self.w * self.x; let e = (-self.w * dt).exp(); self.x = (self.x + k * dt) * e; self.v = (self.v - self.w * k * dt) * e; self.x }
}

/// Rig offsets: pivot height, shoulder right, extra up, distance back.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Frame { h: f32, right: f32, up: f32, back: f32 }
const ADS_TIME: f32 = 0.12;
/// Smallest clearance of the camera at the end of its boom. Grows with the field of view, because the corners of the near plane move outwards.
const CAM_R: f32 = 0.15;
const NEAR: f32 = 0.08;
const ABOVE_WATER: f32 = 0.3;
/// On foot: how far back, under a low ceiling, and aimed.
const BACK: f32 = 4.5;
const BACK_ROOM: f32 = 3.5;
const BACK_ADS: f32 = 1.7;
/// The shoulder offset with no room behind, and the room from which on it is the full one (less than BACK_ADS, so aiming alone never changes it).
const SNUG: f32 = 0.36;
const SNUG_FROM: f32 = 1.6;
/// Full shake: roll in radians, sideways offset in metres.
const SHAKE_ROLL: f32 = 0.0244;
const SHAKE_OFS: f32 = 0.03;
const MAX_ROLL: f32 = 0.0262;
/// Seconds of running the camera looks ahead for obstacles.
const AHEAD: f32 = 0.18;
/// Directions beside the boom that warn of something about to swing in behind the player: (sin, cos, how little it counts).
const WHISKERS: [(f32, f32, f32); 4] = [(0.17, 0.985, 0.25), (-0.17, 0.985, 0.25), (0.34, 0.94, 0.65), (-0.34, 0.94, 0.65)];

/// Piecewise linear through sorted (x, y) points, flat outside.
fn curve(p: &[(f32, f32)], x: f32) -> f32 { let mut y = p[0].1; for w in p.windows(2) { if x > w[0].0 { y = remap(x, w[0].0, w[1].0, w[0].1, w[1].1) } } y }
fn ease(x: f32) -> f32 { smoothstep(0.0, 1.0, x) }
/// `ads` already eased.
fn framing(mode: MoveMode, crouch: bool, ads: f32) -> Frame {
    match mode {
        MoveMode::Ground => Frame { h: if crouch { 1.24 } else { 1.76 }, right: 0.72, up: 0.0, back: lerp(BACK, BACK_ADS, ads) },
        MoveMode::Transport => Frame { h: 2.0, right: 0.0, up: 3.5, back: 20.0 },
        MoveMode::Skydive => Frame { h: 1.3, right: 0.0, up: 0.9, back: 6.2 },
        MoveMode::Glide => Frame { h: 1.6, right: 0.0, up: 1.6, back: 7.5 },
        MoveMode::Dead => Frame { h: 0.9, right: 0.0, up: 0.9, back: 4.6 },
        // modes added later bring their own camera; until then, the view on foot
        #[allow(unreachable_patterns)] _ => framing(MoveMode::Ground, crouch, ads),
    }
}
/// Free point on the body's axis to start sweeping from, and the room around it. Never above the head: there may be a ceiling in between.
fn anchor(w: &Near3, pos: Vec3, h: f32) -> (Vec3, f32) {
    let top = h.min(1.4); let mut best = (pos + Vec3::Y * top, f32::MIN);
    for k in 0..8 { let y = top - 0.15 * k as f32; if y < 0.4 { break } let p = pos + Vec3::Y * y; let c = w.clearance(p); if c > best.1 { best = (p, c) } if c >= 0.2 { break } } best
}
/// Sweep axis -> pivot height -> shoulder -> lift. Radii shrink so each sweep starts clear of what stopped the one before. Returns (point, side reached, lift reached).
fn shoulder(w: &Near3, pos: Vec3, h: f32, yaw: f32, right: f32, up: f32) -> (Vec3, f32, f32) {
    let (mut p, c) = anchor(w, pos, h); let k = (c / 0.2).clamp(0.05, 1.0); let dy = pos.y + h - p.y; if dy.abs() > 1e-4 { let d = Vec3::Y * dy.signum(); p += d * w.sweep(p, d, dy.abs(), 0.19 * k) }
    let side = w.sweep(p, yaw_right(yaw), right, 0.18 * k); p += yaw_right(yaw) * side;
    // no room beside the head (right shoulder against a wall): look over it instead
    let lift = up + (right - side) * 0.6; let l = w.sweep(p, Vec3::Y, lift, 0.17 * k); (p + Vec3::Y * l, side, l)
}
/// How far to the right the view may sit when there is little room behind: with a wall at the player's back the camera stands beside them, and from the full
/// shoulder distance they would drop out of the picture. Part of the framing, not an effect: `aim` uses it too, so shots keep going to the crosshair.
fn snug(w: &Near3, pos: Vec3, yaw: f32, look: Vec3, f: &Frame) -> f32 {
    if f.right <= SNUG { return f.right } let p = shoulder(w, pos, f.h, yaw, f.right, f.up).0; lerp(SNUG, f.right, smoothstep(0.7, SNUG_FROM, w.sweep(p, -look, SNUG_FROM, 0.12)))
}
fn near_box(pos: Vec3, look: Vec3, f: &Frame) -> (Vec3, Vec3) { let a = pos + Vec3::Y * 0.3; let r = Vec3::splat(f.right + 0.4); let b = pos + Vec3::Y * (f.h + f.up + f.right); let e = b - look * f.back; (a.min(b).min(e) - r, a.max(b).max(e) + r) }

impl CameraRig {
    /// Forget all easing: the next `update` starts exactly on the un-eased camera. (Teleports are also detected automatically.)
    pub fn snap(&mut self) { self.live = false }
    pub fn add_trauma(&mut self, t: f32) { self.shake = (self.shake + t.max(0.0)).min(1.0) }
    /// Strength of all cosmetic motion (`Settings::shake`), 0 (none) to 1 (default). Recoil is not affected. Survives cuts.
    pub fn set_shake(&mut self, scale: f32) { self.calm = 1.0 - saturate(scale) }
    /// Answer an event. Pulses add up within the comfort limits; the newest one sets the pace.
    pub fn pulse(&mut self, p: &Pulse) { self.push.hit(p.push, p.secs); self.roll.hit(p.roll, p.secs); self.zoom.hit(p.zoom, p.secs); self.add_trauma(p.trauma) }
    /// Call for `MoveEvent::Landed`. Dip and shake follow the height of a free fall that ends at this speed.
    pub fn land(&mut self, speed: f32) { let h = speed * speed / (2.0 * GRAVITY); if !h.is_finite() { return }
        self.dip.shove(curve(&[(0.0, 0.0), (1.35, 0.028), (2.0, 0.032), (6.0, 0.07), (10.0, 0.10), (20.0, 0.14)], h), 21.0); self.add_trauma(curve(&[(2.0, 0.0), (6.0, 0.15), (10.0, 0.35), (18.0, 0.6)], h)) }
    /// Call for explosions: strong inside `radius`, fading out at six radii.
    pub fn explosion(&mut self, pos: Vec3, radius: f32) { let d = (pos - self.last).length() / radius.max(0.5); let k = saturate(1.0 - (d - 1.0).max(0.0) / 5.0); self.add_trauma(0.85 * k * k) }

    /// Per rendered frame. View angles are applied unsmoothed; only position/FOV ease.
    pub fn update(&mut self, i: &CamInput, phys: &PhysWorld, dt: f32) -> Camera {
        let dt = dt.clamp(0.0, 0.1); let ads_in = saturate(i.ads); self.cut = !self.live || (i.pos - self.last).length() > 6.0 + i.vel.length() * dt * 2.0;
        let mut goal = framing(i.mode, i.crouch, 0.0); let fov_goal = match i.mode { MoveMode::Ground => (if i.sprint { 1.06 } else { 1.0 }) * if i.building { 1.03 } else { 1.0 } * (1.0 + 0.08 * saturate(self.ride)), MoveMode::Skydive => 1.0 + 0.16 * remap(-i.vel.y, 28.0, 50.0, 0.25, 1.0), MoveMode::Glide => 1.05, _ => 1.0 };
        if i.building && i.mode == MoveMode::Ground { goal.back += 0.6 }
        let scope_goal = if i.scoped { 1.0 } else { 0.0 };
        if self.cut { *self = CameraRig { ads_fov: self.ads_fov, ride: self.ride, bank: self.bank, water: self.water, calm: self.calm, vel: i.vel, room: f32::NAN, ads: ads_in, scope: scope_goal * ads_in, shake: self.shake, cut: true, live: true, last: i.pos, y: i.pos.y, vy: i.vel.y, h: goal.h, want: goal, fov_mul: fov_goal, back: f32::MAX, side: f32::MAX, near: f32::MAX, up: f32::MAX, t: self.t, ..Default::default() } }
        // ---- easing
        let lin = dt / ADS_TIME; self.ads += (ads_in - self.ads).clamp(-lin, lin); self.scope += (scope_goal * ads_in - self.scope).clamp(-lin, lin); let ads = ease(self.ads);
        // vertical: critically damped towards the feet with velocity feed-forward, so there is no lag on slopes or jumps, only steps and kinks are rounded
        if !self.cut && dt > 1e-6 { let raw = (i.pos.y - self.last.y) / dt; self.climb = damp(self.climb, (raw - i.vel.y).clamp(-6.0, 6.0), 12.0, dt); let v = i.vel.y + self.climb;
            let w = 24.0; let y0 = i.pos.y - i.vel.y * dt - self.climb * dt; let e = self.y - y0; let k = (self.vy - v) + w * e; let x = (-w * dt).exp(); let e1 = (e + k * dt) * x; self.vy = v + ((self.vy - v) - w * k * dt) * x; self.y = i.pos.y + e1.clamp(-0.6, 0.6) }
        if i.mode != MoveMode::Ground { self.y = i.pos.y; self.vy = i.vel.y; self.climb = 0.0 }
        self.last = i.pos; let ground = i.mode == MoveMode::Ground; self.h = damp(self.h, goal.h, 18.5, dt); let slow = if ground { 10.0 } else { 3.5 };
        self.want.right = damp(self.want.right, goal.right, slow, dt); self.want.up = damp(self.want.up, goal.up, slow, dt); self.want.back = damp(self.want.back, goal.back, slow, dt); self.fov_mul = damp(self.fov_mul, fov_goal, if ground { 13.5 } else { 6.0 }, dt);
        // ---- recoil turns the boom with the view, so the shot goes where the picture says
        let (yaw, pitch) = (i.yaw + i.kick.y, (i.pitch + i.kick.x).clamp(-1.56, 1.56)); let look = look_dir(yaw, pitch); let (fwd, side_dir) = (yaw_dir(yaw), yaw_right(yaw)); let up_dir = side_dir.cross(look);
        // ---- cosmetic motion, all of it scaled by the player's setting
        let amount = 1.0 - self.calm; let dv = if ground { (i.vel - self.vel).with_y(0.0).clamp_length_max(14.0) } else { Vec3::ZERO }; self.vel = i.vel;
        for (t, d) in self.trail.iter_mut().zip([fwd, side_dir]) { t.w = 18.0; t.v -= dv.dot(d); t.update(dt); t.x = t.x.clamp(-0.18, 0.18) }
        self.t += dt; self.shake = (self.shake - 1.5 * dt).max(0.0); let s = self.shake * self.shake; let n = |k: u32| noise2(vec2(self.t * 17.0, k as f32 * 7.3 + 0.5), 90 + k);
        let roll = ((self.roll.update(dt) + n(2) * s * SHAKE_ROLL + self.bank) * amount).clamp(-MAX_ROLL, MAX_ROLL); let zoom = (self.zoom.update(dt) * amount).clamp(-0.02, 0.02); let tight = lerp(1.0, 0.35, ads);
        let away = ((self.push.update(dt).clamp(-0.05, 0.12) * tight - self.trail[0].x * tight) * amount).clamp(-0.18, 0.2);
        let slide = vec2(n(3), n(4)).clamp_length_max(1.0) * s * SHAKE_OFS; let ofs = vec2(slide.x + self.trail[1].x * 0.4 * tight, slide.y - self.dip.update(dt).clamp(0.0, 0.16) * tight) * amount;
        // ---- collision: whatever is behind the player wins at once, but whiskers see it coming and the way back is gentle
        let f = Frame { h: self.h, right: self.want.right, up: self.want.up, back: self.want.back }; let (mut lo, mut hi) = near_box(i.pos, look, &Frame { back: f.back + 0.25, ..f }); if ground { let m = vec3(0.35, 0.0, 0.35) * f.back + vec3(1.0, 0.0, 1.0) * 12.0 * AHEAD; lo -= m; hi += m; hi.y = hi.y.max(i.pos.y + 5.2) }
        let corner = { let t = (i.fov_deg.clamp(40.0, 120.0) * self.fov_mul * 0.5).to_radians().tan(); NEAR * (1.0 + t * t * 1.39).sqrt() }; let cam_r = CAM_R.max(corner + 0.012).min(0.17); let skin = (corner + 0.006).min(cam_r - 0.005);
        let mut pos = Vec3::ZERO; let mut dist = 0.0; let mut aimed = Vec3::ZERO;
        with_near(phys, lo - 0.7, hi + 0.7, 0.0, |w| {
            // under a ceiling the camera comes closer by itself, instead of scraping along walls. Only the distance changes, so `aim` is unaffected.
            let room = if ground { 1.0 - smoothstep(3.0, 4.7, 1.0 + w.sweep(i.pos + Vec3::Y, Vec3::Y, 3.9, 0.1)) } else { 0.0 }; self.room = if self.room.is_finite() { damp(self.room, room, 5.0, dt) } else { room };
            let base = f.back - (BACK - BACK_ROOM) * self.room; let back = lerp(base, base.min(BACK_ADS), ads) * (1.0 - ease(self.scope));
            let h = f.h + (self.y - i.pos.y); let near = if ground { snug(w, i.pos, yaw, look, &Frame { h, ..f }) } else { f.right }; self.near = if self.near == f32::MAX { near } else { damp(self.near, near, 22.0, dt) }; let f = Frame { right: self.near.min(f.right), ..f }; let right = f.right.min(self.side + (f.right - self.side) * (1.0 - (-10.0 * dt).exp()));
            let (p, side, l) = shoulder(w, i.pos, h, yaw, if self.side == f32::MAX { f.right } else { right }, f.up); self.side = side; self.up = l; aimed = p;
            let dry = match self.water { Some(y) if look.y > 1e-4 => ((p.y - y - ABOVE_WATER) / look.y).max(0.0), _ => f32::MAX };
            let free = w.sweep(p, -look, back, cam_r).min(dry); let mut soft = free; if ground && back > BACK_ADS { for (sn, cs, k) in WHISKERS { soft = soft.min(lerp(w.sweep(p, side_dir * sn - look * cs, back, cam_r), back, k)) }
                // and from where the player will be in a moment
                let v = i.vel.with_y(0.0).clamp_length_max(12.0); let sp = v.length(); if sp > 1.0 { let d = v / sp; let reach = w.sweep(p, d, sp * AHEAD, cam_r + 0.02); for k in [0.5, 1.0] { soft = soft.min(w.sweep(p + d * reach * k, -look, back, cam_r)) } } }
            self.back = if self.back == f32::MAX { soft } else if soft < self.back { (self.back - ((self.back - soft) * (1.0 - (-18.0 * dt).exp())).min(18.0 * dt)).min(free) } else { (self.back + ((soft - self.back) * (1.0 - (-6.0 * dt).exp())).min(12.0 * dt)).min(free) };
            dist = self.back; pos = p - look * self.back;
            let o = -look * away + side_dir * ofs.x + up_dir * ofs.y; let l = o.length(); if l > 1e-5 { pos += o / l * w.sweep(pos, o / l, l, skin) } });
        let c = pos - i.pos; let axis = (c - Vec3::Y * c.y.clamp(0.3, f.h.max(0.4) + 0.1)).length(); self.char_alpha = smoothstep(0.32, 0.5, axis) * (1.0 - self.scope); // by the distance to the body itself: looking steeply up brings a long boom right through it
        // ---- turn back to the point under the crosshair after a sideways shift
        let mut rot = look_rot(yaw, pitch);
        if ofs.length_squared() > 1e-9 { let d = phys.raycast(aimed, look, 150.0, |_| false).map_or(150.0, |h| h.t).max(1.5); let to = (aimed + look * d - pos).normalize_or(look);
            // (`from_rotation_arc` rounds angles of a pixel or less to nothing)
            let axis = look.cross(to); let l = axis.length(); if l > 1e-7 { rot = Quat::from_axis_angle(axis / l, l.atan2(look.dot(to))) * rot } }
        if roll != 0.0 { rot *= Quat::from_rotation_z(roll) }
        let hfov = (i.fov_deg.clamp(40.0, 120.0) * self.fov_mul * (1.0 - zoom)).to_radians(); let base = 2.0 * ((hfov * 0.5).tan() / 1.6).atan(); let gun = if self.ads_fov > 0.05 { self.ads_fov.min(1.0) } else { 0.78 }; let zoomed = ease(self.scope);
        Camera { pos, rot: rot.normalize(), fov_y: base * lerp(1.0, lerp(gun, 0.78, zoomed), ads) * lerp(1.0, 0.3, zoomed), near: NEAR }
    }
}
/// The camera `CameraRig` settles on for this state, with no easing, kick or shake.
pub fn ideal_camera(s: &MoveState, ads: f32, fov_deg: f32, phys: &PhysWorld) -> Camera {
    CameraRig::default().update(&CamInput { pos: s.pos, yaw: s.yaw, pitch: s.pitch, mode: s.mode, crouch: s.crouch, sprint: false, ads, scoped: false, building: false, fov_deg, kick: Vec2::ZERO, vel: s.vel }, phys, 0.0)
}
/// Where the crosshair ray starts when nothing is in the way: (to the right of the body's axis, above the feet). The same for hip and ADS.
/// Use this instead of copying the numbers: `aim`, the camera and anything that inverts them must agree.
pub fn shoulder_offset(crouch: bool) -> (f32, f32) { let f = framing(MoveMode::Ground, crouch, 0.0); (f.right, f.h) }
/// Deterministic gameplay aim: the ray the crosshair looks along (same offsets as the camera, no easing), and the point it hits.
/// The origin is the shoulder point, level with the character, so nothing between camera and player is ever targeted.
pub fn aim(s: &MoveState, ads: f32, phys: &PhysWorld, max: f32) -> (Vec3, Vec3, Vec3) {
    let f = framing(s.mode, s.crouch, ease(saturate(ads))); let dir = look_dir(s.yaw, s.pitch); let (lo, hi) = near_box(s.pos, dir, &Frame { back: SNUG_FROM, ..f });
    let o = with_near(phys, lo - 0.7, hi + 0.7, 0.0, |w| { let right = if s.mode == MoveMode::Ground { snug(w, s.pos, s.yaw, dir, &f) } else { f.right }; shoulder(w, s.pos, f.h, s.yaw, right, f.up).0 });
    let t = phys.raycast(o, dir, max, |_| false).map_or(max, |h| h.t); (o, dir, o + dir * t)
}

#[derive(Clone, Copy, Debug)]
pub struct MuzzleRay { /// where the bullet starts: the muzzle, or the chest when the muzzle pokes through something
    pub origin: Vec3, pub dir: Vec3, /// what the crosshair points at
    pub target: Vec3, /// first geometry on the bullet's own path
    pub hit: Option<RayHit>, /// cover near the muzzle stops the bullet well short of the crosshair target (draw a "blocked" marker at `hit`)
    pub blocked: bool }
/// Converts the crosshair ray to a muzzle -> target ray. `spread` is an offset already applied to the aim direction (pass the unmodified `aim().1` for none).
/// `max` is the weapon's range. Pass a closer `target` than `aim().2` when the crosshair ray hits an actor first.
pub fn muzzle_ray(s: &MoveState, muzzle: Vec3, aim_origin: Vec3, dir: Vec3, target: Vec3, phys: &PhysWorld, max: f32) -> MuzzleRay {
    let chest = s.pos + Vec3::Y * if s.crouch { 0.95 } else { 1.38 };
    let origin = if muzzle.is_finite() && phys.line_clear(chest, muzzle, |_| false) { muzzle } else { chest };
    // A target closer than the barrel would bend the shot sideways or backwards: aim further along the crosshair ray instead.
    let ahead = (target - origin).dot(dir); let near = 1.2; let target2 = if ahead < near { aim_origin + dir * ((origin - aim_origin).dot(dir) + near.max(ahead) + 1.0) } else { target };
    let d = (target2 - origin).normalize_or(dir); let hit = phys.raycast(origin, d, max, |_| false); let want = (target - origin).length();
    MuzzleRay { origin, dir: d, target, blocked: hit.map_or(false, |h| h.t < want - 0.5 && (h.pos - target).length() > 0.75), hit }
}
