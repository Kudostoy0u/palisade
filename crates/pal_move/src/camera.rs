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
    /// set while the view passes through a built wall right behind the player
    pub through: Option<Through>,
    /// The app draws `through` and leaves out whom `seen_from` denies. Off (the default), a built wall stops the camera like any other. Survives cuts.
    pub see_through: bool,
    /// The camera for rooms: door frames that brush the shoulder do not hold it, posts and rails do not count (the renderer thins them out, see `open`), and where an edge
    /// suddenly comes in between it hurries in instead of jumping. Off: as before. Survives cuts.
    pub indoor: bool,
    /// Posts, rails and trunks between the player and the lens do not push it in; what is drawn of them there fades (`open`). Survives cuts.
    pub slim: bool,
    /// colliders of the vehicle the player sits in (`Owner::Prop(VEHICLE_PROP + id)`): not in the way of the view. The same as `MoveState::aboard`. Survives cuts.
    pub aboard: Option<Owner>,
    /// `MoveState::raised` of the player: the view over a crop. Set it before every `update`. Survives cuts.
    pub raised: f32,
    /// `MoveState::wide` of the player, in the same way.
    pub wide: f32,
    /// this frame is a hard cut (first frame or teleport): reset temporal history
    pub cut: bool,
    /// zoom of the gun in hand when fully aimed (`GunStats::ads_fov_mul`); 0 = the default 0.78
    pub ads_fov: f32, /// 1 = the closer step of a scope, 0 = its first view. Eased within `ADS_TIME`; set it before every `update`. Survives cuts.
    pub scope_step: f32, /// how far the closer step has come, 0..1
    pub scope_in: f32, /// 0..1 speed of whatever carries the player (cargo line): widens the view by up to 8 %
    pub ride: f32, /// steady lean in radians while carried, within the roll limit
    pub bank: f32,
    /// height of the water the player is in: the camera stays `ABOVE_WATER` over it by coming closer along the view line. None = dry
    pub water: Option<f32>,
    /// 1 - shake setting, so that the default (0) is full strength
    /// own built pieces between lens and body, with how far each has faded
    pub house: Option<(f32, f32)>,
    /// house walls on their way out or back, 0..1
    gone: [Option<(Owner, f32)>; 4],
    planes: [Vec4; 2], /// seconds the lens has had room again while a house wall is open; how far the lens has sunk below the edge of a ceiling
    rest: f32, duck: f32, veils: [(u32, f32); VEILS], head: Vec3, eye: Vec3, lens: Vec3, turn: f32, yaw: f32, open: f32, calm: f32, push: Kick, roll: Kick, zoom: Kick, dip: Kick, trail: [Kick; 2], vel: Vec3, room: f32, lean: f32,
    live: bool, last: Vec3, y: f32, vy: f32, climb: f32, h: f32, /// height of the lens above his feet in the last frame, and seconds it has waited to rise
    tall: f32, stoop: f32, pub(crate) back: f32, side: f32, near: f32, up: f32, want: Frame, fov_mul: f32, t: f32 }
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
/// How much larger everything looks in the closer step of a scope than in its first (Head of play, 24 Dec).
const SCOPE_CLOSER: f32 = 2.0;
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
/// The ordinary shoulder offset, and the one with a gun in hand (`MoveState::wide`): there he stands farther to the left, so that aiming his back hides a quarter of the
/// picture and not a third. Hip and sights share it, or the target would slide from under the crosshair. It needs `WIDE_FROM` metres of room behind him, level, from none to all of it.
const NARROW: f32 = 0.72;
const WIDE: f32 = 0.98;
const WIDE_FROM: (f32, f32) = (1.9, 3.3);
fn widen(right: f32, wide: f32) -> f32 { right + (WIDE - NARROW) * ease(saturate(wide)) }
/// Shortest boom that still shows head and shoulders. A wall somebody built right behind the player may not make it shorter: the view goes through that wall.
const BACK_MIN: f32 = 0.85;
/// Hurrying in when something is suddenly in the way: share of the gap per second, and metres per second at least.
const RUSH: f32 = 22.0;
const RUSH_MIN: f32 = 14.0;
/// Full shake: roll in radians, sideways offset in metres.
const SHAKE_ROLL: f32 = 0.0244;
const SHAKE_OFS: f32 = 0.03;
const MAX_ROLL: f32 = 0.0262;
/// Share of the glider's own bank that the picture takes over (at most about 5 degrees).
const LEAN: f32 = 0.13;
/// Pieces that can be faded at a time, and how far.
const VEILS: usize = 8;
const VEIL: f32 = 0.82;
/// A house wall right behind the player gives way only when the body would otherwise drop out of the picture, and takes the lens this far out. It stays away until
/// there is that much room without it, so neither a step along the wall nor a small turn brings it back. Seconds until it is gone and until it is back.
pub const HOUSE_FROM: f32 = 1.15;
pub const HOUSE_OUT: f32 = 1.9;
const HOUSE_FADE: (f32, f32) = (0.12, 0.25);
/// A wall that is open stays open until the lens has had `HOUSE_ROOM` more than it needs for `HOUSE_REST` seconds: running along a wall it does not blink.
const HOUSE_ROOM: f32 = 0.15;
const HOUSE_REST: f32 = 0.3;
/// Running indoors, the wall that the lens is about to meet opens this many seconds before, so that the lens does not dive towards his neck and out again.
const HOUSE_LEAD: f32 = 0.25;
/// Only what is this near to the player (his chest) is taken out of the picture, not the house next door.
const HOUSE_HOLE: f32 = 3.6;
/// Nearer than this the lens has lost his body: it comes out of there quickly.
const SEEN: f32 = 0.8;
/// How far the lens sinks (at most) to look on under the edge of a ceiling, on a staircase or a landing.
const DUCK: [f32; 3] = [0.25, 0.5, 0.75];
/// Furniture as high as a man, which fills the picture just as a wall does.
const TALL: [&str; 5] = ["fridge", "bookshelf", "shelf_store", "cabinet", "ski_rack"];
/// May the view pass through this part of a house? Upright outer and inner walls with their doors and windows, tall furniture; never stairs, floors or roofs.
pub fn house_wall(name: &str) -> bool { TALL.iter().any(|t| name.rsplit('/').next().is_some_and(|n| n.starts_with(t))) || name.strip_prefix("kit/").is_some_and(|n| { let part = n.rsplit('/').next().unwrap_or(n); ["wall", "door", "window", "shutter", "gable", "pilaster", "corner", "downpipe"].iter().any(|w| part.contains(w)) }) }
/// Cone kept free of small things between lens and body (mirrored in mesh.metal `lens_view`).
const LENS_R: f32 = 0.15;
const LENS_LEFT: f32 = 0.34;
const LENS_MAX: f32 = 1.05;
/// Longest time the lens waits to stand up below something low, seconds.
const STOOP: f32 = 0.7;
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
        MoveMode::Ground => Frame { h: if crouch { 1.24 } else { 1.76 }, right: NARROW, up: 0.0, back: lerp(BACK, BACK_ADS, ads) },
        MoveMode::Transport => Frame { h: 2.0, right: 0.0, up: 3.5, back: 20.0 },
        MoveMode::Skydive => Frame { h: 1.3, right: 0.0, up: 0.9, back: 6.2 },
        MoveMode::Glide => Frame { h: 1.6, right: 0.0, up: 1.6, back: 7.5 },
        MoveMode::Dead => Frame { h: 0.9, right: 0.0, up: 0.9, back: 4.6 },
        // modes added later bring their own camera; until then, the view on foot
        #[allow(unreachable_patterns)] _ => framing(MoveMode::Ground, crouch, ads),
    }
}
/// Crops from here up hide a crouched player's own view, and up to there the view may rise over the ears. In maize one is meant to be blind.
const CROP: (f32, f32) = (0.9, 1.9);
const OVER_EARS: f32 = 0.25;
pub(crate) fn over_crop(crop: f32, crouch: bool) -> f32 { if crop > CROP.0 && crop < CROP.1 { (crop + OVER_EARS - framing(MoveMode::Ground, crouch, 0.0).h).max(0.0) } else { 0.0 } }
/// Metres the shoulder point lies above its usual height (standing crops). Camera, `aim` and everything that inverts them take the same value. `ads` 0..1.
pub fn raise(s: &MoveState, ads: f32) -> f32 { if s.mode == MoveMode::Ground { s.raised * (1.0 - ease(saturate(ads))) } else { 0.0 } }
/// `shoulder_offset` for somebody in particular: (right, above the feet) with the rise over a crop and the wider view of a gun in hand.
pub fn shoulder_of(s: &MoveState, ads: f32) -> (f32, f32) { let (r, h) = shoulder_offset(s.crouch); (if s.mode == MoveMode::Ground { widen(r, s.wide) } else { r }, h + raise(s, ads)) }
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
    if f.right <= SNUG { return f.right } let right = f.right.min(NARROW); let p = shoulder(w, pos, f.h, yaw, right, f.up).0; let near = lerp(SNUG, right, smoothstep(0.7, SNUG_FROM, w.sweep(p, -look, SNUG_FROM, 0.12)));
    if f.right <= right || near < right - 1e-3 { return near } near + (f.right - right) * smoothstep(WIDE_FROM.0, WIDE_FROM.1, w.sweep(p, -yaw_dir(yaw), WIDE_FROM.1, 0.12))
}
fn near_box(pos: Vec3, look: Vec3, f: &Frame) -> (Vec3, Vec3) { let a = pos + Vec3::Y * 0.3; let r = Vec3::splat(f.right + 0.4); let b = pos + Vec3::Y * (f.h + f.up + f.right); let e = b - look * f.back; let g = if f.right > NARROW { b - look.with_y(0.0).normalize_or_zero() * WIDE_FROM.1 } else { b }; (a.min(b).min(e).min(g) - r, a.max(b).max(e).max(g) + r) }

/// The view passes through one built wall because its player stands with the back to it (box fights). Draw that piece see-through by `amount`
/// (`Instance::fx.z = -amount`), and leave out everybody `seen_from(eye)` denies, so that it never shows more than a camera inside the box could.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Through { /// `u32::MAX`: not a built piece, see `wall`
    pub piece: u32, pub wall: Owner, /// 0..1
    pub amount: f32, /// where the camera would be if the wall had stopped it
    pub eye: Vec3 }
/// Could an eye at this point see any part of somebody?
pub fn seen_from(phys: &PhysWorld, eye: Vec3, who: &MoveState) -> bool {
    let (h, side) = (who.height(), yaw_right(who.yaw) * 0.3); let at = |y: f32| who.pos + Vec3::Y * y * h;
    [at(0.93), at(0.75) + side, at(0.75) - side, at(0.5), at(0.12) + side * 0.6, at(0.12) - side * 0.6].iter().any(|p| phys.line_clear(eye, *p, |_| false))
}
/// The upright thing that stopped a sphere at `at`: a built wall, or a house wall or tall furniture (not a floor or roof, not the ground).
/// The face of a wall that looks at `p`, a little in front of it: the way through it (roughly along `out`) and a point.
fn face(w: &Near3, wall: Owner, p: Vec3, out: Vec3) -> Option<(Vec3, Vec3)> {
    let mut best: Option<(f32, Vec3, Vec3)> = None;
    for c in w.shapes.iter().filter(|c| c.owner == wall) { let Shape::Box { c: mid, h, rot } = c.shape else { continue }; let k = if h.x < h.z { 0 } else { 2 }; let axis = rot * if k == 0 { Vec3::X } else { Vec3::Z }; let area = h.y * if k == 0 { h.z } else { h.x };
        let n = if axis.dot(mid - p).abs() > h[k] { axis * axis.dot(mid - p).signum() } else { axis * axis.dot(out).signum() }; if best.map_or(true, |b| area > b.0) { best = Some((area, n, mid - n * (h[k] + 0.04))) } }
    best.map(|b| (b.1, b.2))
}
fn wall_at(w: &Near3, at: Vec3) -> Option<Owner> {
    let mut best: Option<(f32, Owner)> = None; for c in w.shapes { if w.past.contains(&Some(c.owner)) || (w.lens && crate::probe::slight(c)) { continue } let d = crate::probe::sdf(&c.shape, at); if best.map_or(true, |b| d < b.0) { best = Some((d, c.owner)) } }
    let (d, id) = best?; if !matches!(id, Owner::Piece(_) | Owner::Object(_)) { return None } let off = |v: Vec3| w.shapes.iter().filter(|c| c.owner == id).map(|c| crate::probe::sdf(&c.shape, at + v)).fold(f32::MAX, f32::min) - d;
    (off(Vec3::Y * 0.02).abs() < 0.008).then_some(id)
}
/// Metres the lens needs behind the shoulder so that he is seen: `HOUSE_FROM` beside him, nearly as far as `covers` reaches when it stands right behind his neck.
fn enough(beside: f32) -> f32 { lerp(1.75, HOUSE_FROM, smoothstep(0.31, 0.355, beside)) }
/// 0..1: how much a head at `to` from the camera stands in front of what the player looks at. With a wall at the back and another at the right shoulder there is
/// no room to look past it, and a half transparent head is no better: the body goes. In a 1x1 the head stays `SNUG` off the line and counts as clear.
fn covers(to: Vec3, look: Vec3) -> f32 { let d = to.dot(look); if d < 0.0 { return 0.0 } (1.0 - smoothstep(0.31, 0.355, (to - look * d).length())) * (1.0 - smoothstep(1.2, 1.9, d)) }

/// Camera for watching somebody else. Nothing is aimed with it, so it may rise, change side or come closer until that person is in clear view.
#[derive(Clone, Debug)]
pub struct Watch { live: bool, last: Vec3, base: f32, tilt: f32, off: f32, pitch: f32, dist: f32, pick: usize, scores: [f32; VIEWS], next: usize, held: f32, /// this frame is a hard cut
    pub cut: bool, /// opacity of the watched person (a camera squeezed against them)
    pub char_alpha: f32 }
impl Default for Watch { fn default() -> Self { Watch { live: false, last: Vec3::ZERO, base: 0.0, tilt: 0.0, off: 0.0, pitch: 0.0, dist: f32::MAX, pick: 0, scores: [0.0; VIEWS], next: 0, held: 0.0, cut: false, char_alpha: 1.0 } } }
const TURNS: [f32; 11] = [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6, 2.3, -2.3, 2.9, -2.9];
const TILTS: [f32; 3] = [0.0, -0.45, -0.85];
const VIEWS: usize = TURNS.len() * TILTS.len();
const WATCH_BACK: f32 = 4.5;
impl Watch {
    /// Start over at the best view (a new person to watch).
    pub fn snap(&mut self) { self.live = false }
    fn way(&self, k: usize) -> (f32, f32) { (TURNS[k % TURNS.len()], self.tilt + TILTS[(k / TURNS.len()).min(2)]) }
    /// Room behind the person, open view past them, and staying near the normal view behind their back.
    fn score(&self, w: &Near3, phys: &PhysWorld, at: Vec3, k: usize, clear: &dyn Fn(Vec3, Vec3) -> bool) -> f32 {
        let (o, t) = self.way(k); let look = look_dir(self.base + o, t); let back = w.sweep(at, -look, WATCH_BACK, 0.17); let ahead = phys.raycast(at, look.with_y(0.0).normalize_or(look), 8.0, |_| false).map_or(8.0, |h| h.t);
        back / WATCH_BACK + 0.6 * (ahead / 8.0).sqrt() - 0.10 * o.abs() - 0.25 * (t - self.tilt).abs() - if back < 1.4 { 0.6 } else { 0.0 } - if clear(at - look * back, at) { 0.0 } else { 0.8 }
    }
    fn best(&self) -> usize { (0..VIEWS).fold(0, |a, k| if self.scores[k] > self.scores[a] { k } else { a }) }
    /// Per rendered frame, on foot (other ways of moving have open sky: use `CameraRig::update`). `clear(eye, head)` is asked about things without colliders (tree crowns).
    pub fn update(&mut self, i: &CamInput, phys: &PhysWorld, clear: &dyn Fn(Vec3, Vec3) -> bool, dt: f32) -> Camera {
        let dt = dt.clamp(0.0, 0.1); let at = i.pos + Vec3::Y * if i.crouch { 1.0 } else { 1.45 }; self.cut = !self.live || i.pos.distance(self.last) > 6.0 + i.vel.length() * dt * 2.0; self.last = i.pos;
        let tilt = (i.pitch * 0.35).clamp(-0.35, 0.12) - 0.16; let r = Vec3::splat(WATCH_BACK + 0.4);
        with_near(phys, at - r, at + r, 0.0, |w| {
            if self.cut { *self = Watch { live: true, cut: true, last: i.pos, base: i.yaw, tilt, ..Default::default() }; for k in 0..VIEWS { self.scores[k] = self.score(w, phys, at, k, clear) } self.pick = self.best(); let (o, t) = self.way(self.pick); self.off = o; self.pitch = t }
            self.base += wrap_angle(i.yaw - self.base) * (1.0 - (-5.0 * dt).exp()); self.tilt = damp(self.tilt, tilt, 3.0, dt); self.held += dt;
            for _ in 0..4 { let k = self.next % VIEWS; self.next = k + 1; self.scores[k] = self.score(w, phys, at, k, clear) } self.scores[self.pick] = self.score(w, phys, at, self.pick, clear);
            let b = self.best(); let gain = self.scores[b] - self.scores[self.pick];
            if gain > 0.25 && self.held > if gain > 0.8 { 0.15 } else { 0.6 } {
                let from = (self.off, self.pitch); self.pick = b; self.held = 0.0; let to = self.way(b);
                // swing round when the way is free, otherwise cut: never through a wall and never through the head
                if (1..5).any(|k| { let k = k as f32 / 4.0; w.sweep(at, -look_dir(self.base + lerp(from.0, to.0, k), lerp(from.1, to.1, k)), 1.6, 0.17) < 1.5 }) { self.off = to.0; self.pitch = to.1; self.dist = f32::MAX; self.cut = true } }
            let (o, t) = self.way(self.pick); self.off = damp(self.off, o, 4.0, dt); self.pitch = damp(self.pitch, t, 4.0, dt);
            let free = w.sweep(at, -look_dir(self.base + self.off, self.pitch), WATCH_BACK, 0.17); let was = self.dist; self.dist = if was == f32::MAX { free } else { damp(was, free, 4.0, dt).min(free) }; if was != f32::MAX && was - self.dist > 0.35 { self.cut = true } });
        let (yaw, pitch) = (self.base + self.off, self.pitch); self.char_alpha = smoothstep(0.35, 0.7, self.dist); let hfov = i.fov_deg.clamp(40.0, 120.0).to_radians();
        Camera { pos: at - look_dir(yaw, pitch) * self.dist, rot: look_rot(yaw, pitch), fov_y: 2.0 * ((hfov * 0.5).tan() / 1.6).atan(), near: NEAR }
    }
}

impl CameraRig {
    /// Metres from the camera to the shoulder of whoever it follows, after collision (`FrameScene::clear`).
    pub fn reach(&self) -> f32 { if self.back == f32::MAX { 0.0 } else { self.back } }
    /// Radius, around the followed body, of the widest cone from the lens with nothing solid in it (0 = none). What is drawn inside it is a lamp, a rail or a post,
    /// never a wall, so it may fade (`FrameScene::open`). The cone starts `LENS_R` wide and leans `LENS_LEFT` towards the body.
    pub fn open(&self) -> f32 { self.open }
    /// How much larger the scope shows everything than in its first step: 1 to `SCOPE_CLOSER`. The mouse has to slow down by as much.
    pub fn closer(&self) -> f32 { lerp(1.0, SCOPE_CLOSER, ease(self.scope_in) * ease(self.scope)) }
    /// Forget all easing: the next `update` starts exactly on the un-eased camera. (Teleports are also detected automatically.)
    pub fn snap(&mut self) { self.live = false; self.through = None; self.veils = Default::default() }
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

    /// How far to fade this built piece (0 = not at all): draw it with `Instance::fx.z = -veil`. Only ever pieces for which `mine` said yes, only for this player's own view.
    pub fn veil(&self, piece: u32) -> f32 { let t = self.through.filter(|t| t.piece == piece).map_or(0.0, |t| t.amount); self.veils.iter().filter(|v| v.0 == piece).fold(t, |a, v| a.max(v.1)) }
    /// `veil` for an object of the world (`Owner::Object`).
    pub fn veil_object(&self, object: u32) -> f32 { self.gone.iter().flatten().find(|g| g.0 == Owner::Object(object)).map_or(0.0, |g| smoothstep(0.0, 1.0, g.1) * VEIL) }
    /// All objects of the world that are faded at the moment.
    pub fn gone(&self) -> impl Iterator<Item = (u32, f32)> + '_ { self.gone.iter().flatten().filter_map(|g| if let Owner::Object(i) = g.0 { Some((i, smoothstep(0.0, 1.0, g.1) * VEIL)) } else { None }) }
    /// What to leave out of the picture while the view passes through house walls: two planes (normal towards the lens, times 0..1 how far the wall has gone; w = minus
    /// the distance, times the same) and the ball around the player in which they count (w = radius, 0 = nothing is open).
    pub fn holes(&self) -> [Vec4; 3] { let ball = if self.planes[0] == Vec4::ZERO { Vec4::ZERO } else { (self.last + Vec3::Y * 1.1).extend(HOUSE_HOLE) }; [self.planes[0], self.planes[1], ball] }
    /// May this rival be drawn? While pieces are faded, only those he would also see with solid walls. (Their name, marks and tracers must follow the same answer.)
    pub fn shows(&self, phys: &PhysWorld, who: &MoveState) -> bool {
        if let Some(t) = self.through { return if t.piece == u32::MAX { seen_from(phys, self.eye, who) || seen_from(phys, self.head, who) } else { seen_from(phys, t.eye, who) } } if self.veils.iter().all(|v| v.1 <= 0.0) { return true } seen_from(phys, self.lens, who) || seen_from(phys, self.eye, who)
    }
    /// `shows` for a thing: loot, a locker, a vehicle, a glider, a weapon nobody is drawn with. `half`: half its size, metres. Costs nothing while no wall is faded.
    pub fn shows_thing(&self, phys: &PhysWorld, centre: Vec3, half: Vec3) -> bool {
        const AT: [Vec3; 5] = [Vec3::ZERO, vec3(0.8, 0.8, 0.0), vec3(-0.8, 0.8, 0.0), vec3(0.0, 0.8, 0.8), vec3(0.0, 0.8, -0.8)];
        let n = if half.max_element() < 0.4 { 1 } else { 5 }; let seen = |eye: Vec3| AT[..n].iter().any(|a| { let q = centre + half * *a; let d = q - eye; let l = d.length(); l < 0.05 || phys.raycast(eye, d / l, l, |_| false).map_or(true, |h| (h.pos - centre).abs().cmple(half + 0.15).all()) });
        if let Some(t) = self.through { return if t.piece == u32::MAX { seen(self.eye) || seen(self.head) } else { seen(t.eye) } } if self.veils.iter().all(|v| v.1 <= 0.0) { return true } seen(self.lens) || seen(self.eye)
    }
    /// `update_with` for a view in which nothing built belongs to the player.
    pub fn update(&mut self, i: &CamInput, phys: &PhysWorld, dt: f32) -> Camera { self.update_with(i, phys, &|_| false, dt) }
    /// Per rendered frame. View angles are applied unsmoothed; only position/FOV ease. `mine`: did the player this view belongs to build that piece?
    pub fn update_with(&mut self, i: &CamInput, phys: &PhysWorld, mine: &dyn Fn(u32) -> bool, dt: f32) -> Camera { self.update_through(i, phys, &|o| if let Owner::Piece(id) = o { mine(id) } else { false }, dt) }
    /// The same for anything upright right behind the player, also a wall panel of a house or a tall shelf: `through` says which may be looked through (`see_through` on).
    /// Draw that object with `Instance::fx.z = -veil_object`, and rivals by the same rule as ever: only if `shows`.
    pub fn update_through(&mut self, i: &CamInput, phys: &PhysWorld, through: &dyn Fn(Owner) -> bool, dt: f32) -> Camera {
        let dt = dt.clamp(0.0, 0.1); let ads_in = saturate(i.ads); self.cut = !self.live || (i.pos - self.last).length() > 6.0 + i.vel.length() * dt * 2.0;
        let mut goal = framing(i.mode, i.crouch, 0.0); let fov_goal = match i.mode { MoveMode::Ground => (if i.sprint { 1.06 } else { 1.0 }) * if i.building { 1.03 } else { 1.0 } * (1.0 + 0.08 * saturate(self.ride)), MoveMode::Skydive => 1.0 + 0.16 * remap(i.vel.length(), 26.0, 52.0, 0.2, 1.0), MoveMode::Glide => 1.02 + 0.10 * smoothstep(12.0, 24.0, i.vel.with_y(0.0).length()), _ => 1.0 };
        if i.building && i.mode == MoveMode::Ground { goal.back += 0.6 }
        let scope_goal = if i.scoped { 1.0 } else { 0.0 };
        if self.cut { *self = CameraRig { see_through: self.see_through, house: self.house, indoor: self.indoor, slim: self.slim, aboard: self.aboard, raised: self.raised, wide: self.wide, ads_fov: self.ads_fov, scope_step: self.scope_step, scope_in: saturate(self.scope_step), ride: self.ride, bank: self.bank, water: self.water, calm: self.calm, vel: i.vel, room: f32::NAN, ads: ads_in, scope: scope_goal * ads_in, shake: self.shake, cut: true, live: true, last: i.pos, y: i.pos.y, vy: i.vel.y, h: goal.h, tall: f32::MAX, want: goal, fov_mul: fov_goal, back: f32::MAX, side: f32::MAX, near: f32::MAX, up: f32::MAX, t: self.t, ..Default::default() } }
        // ---- easing
        let lin = dt / ADS_TIME; self.ads += (ads_in - self.ads).clamp(-lin, lin); self.scope += (scope_goal * ads_in - self.scope).clamp(-lin, lin); self.scope_in += (saturate(self.scope_step) - self.scope_in).clamp(-lin, lin); let ads = ease(self.ads);
        let air = matches!(i.mode, MoveMode::Skydive | MoveMode::Glide); // there the body is thrown about and the camera follows softly: it sinks past when the canopy pulls him up, then comes back
        // vertical: critically damped towards the feet with velocity feed-forward, so there is no lag on slopes or jumps, only steps and kinks are rounded
        if !self.cut && dt > 1e-6 { let raw = (i.pos.y - self.last.y) / dt; self.climb = damp(self.climb, (raw - i.vel.y).clamp(-6.0, 6.0), 12.0, dt); let v = i.vel.y + self.climb;
            let (w, most) = if air { (11.0, 1.0) } else { (24.0, 0.6) }; let y0 = i.pos.y - i.vel.y * dt - self.climb * dt; let e = self.y - y0; let k = (self.vy - v) + w * e; let x = (-w * dt).exp(); let e1 = (e + k * dt) * x; self.vy = v + ((self.vy - v) - w * k * dt) * x; self.y = i.pos.y + e1.clamp(-most, most) }
        if i.mode != MoveMode::Ground && !air { self.y = i.pos.y; self.vy = i.vel.y; self.climb = 0.0 }
        self.last = i.pos; let ground = i.mode == MoveMode::Ground; self.h = damp(self.h, goal.h, 18.5, dt); let slow = if ground { 10.0 } else { 3.5 };
        self.want.right = damp(self.want.right, goal.right, slow, dt); self.want.up = damp(self.want.up, goal.up, slow, dt); self.want.back = damp(self.want.back, goal.back, slow, dt); self.fov_mul = damp(self.fov_mul, fov_goal, if ground { 13.5 } else { 6.0 }, dt);
        // ---- recoil turns the boom with the view, so the shot goes where the picture says
        let (yaw, pitch) = (i.yaw + i.kick.y, (i.pitch + i.kick.x).clamp(-1.56, 1.56)); let look = look_dir(yaw, pitch); self.turn = if self.cut || dt < 1e-6 { 0.0 } else { damp(self.turn, wrap_angle(yaw - self.yaw) / dt, 30.0, dt) }; self.yaw = yaw; let (fwd, side_dir) = (yaw_dir(yaw), yaw_right(yaw)); let up_dir = side_dir.cross(look);
        // ---- cosmetic motion, all of it scaled by the player's setting
        let amount = 1.0 - self.calm; let dv = if ground || air { (i.vel - self.vel).with_y(0.0).clamp_length_max(14.0) } else { Vec3::ZERO }; self.vel = i.vel; let give = if air { 0.5 } else { 0.18 };
        // it leans into the turns of the glider, a little into sideways falling
        let tip = if air && dt > 1e-6 && !self.cut { (dv.dot(side_dir) / dt / GRAVITY).atan().clamp(-0.8, 0.8) * if i.mode == MoveMode::Glide { LEAN } else { LEAN * 0.4 } } else { 0.0 }; self.lean = damp(self.lean, tip, if air { 5.0 } else { 9.0 }, dt);
        for (t, d) in self.trail.iter_mut().zip([fwd, side_dir]) { t.w = 18.0; t.v -= dv.dot(d); t.update(dt); t.x = t.x.clamp(-give, give) }
        self.t += dt; self.shake = (self.shake - 1.5 * dt).max(0.0); let s = self.shake * self.shake; let n = |k: u32| noise2(vec2(self.t * 17.0, k as f32 * 7.3 + 0.5), 90 + k);
        let roll = ((self.roll.update(dt) + n(2) * s * SHAKE_ROLL + self.bank) * amount).clamp(-MAX_ROLL, MAX_ROLL); let zoom = (self.zoom.update(dt) * amount).clamp(-0.02, 0.02); let tight = lerp(1.0, 0.35, ads);
        let away = ((self.push.update(dt).clamp(-0.05, 0.12) * tight - self.trail[0].x * tight) * amount).clamp(-give, give.max(0.2));
        let slide = vec2(n(3), n(4)).clamp_length_max(1.0) * s * SHAKE_OFS; let ofs = vec2(slide.x + self.trail[1].x * 0.4 * tight, slide.y - self.dip.update(dt).clamp(0.0, 0.16) * tight) * amount;
        // ---- collision: whatever is behind the player wins at once, but whiskers see it coming and the way back is gentle
        let rise = if ground && self.raised.is_finite() { self.raised.max(0.0) * (1.0 - ads) } else { 0.0 }; let f = Frame { h: self.h + rise, right: if ground { widen(self.want.right, self.wide) } else { self.want.right }, up: self.want.up, back: self.want.back }; let (mut lo, mut hi) = near_box(i.pos, look, &Frame { back: f.back + 0.25, ..f }); if ground { let m = vec3(0.35, 0.0, 0.35) * f.back + vec3(1.0, 0.0, 1.0) * 12.0 * AHEAD; lo -= m; hi += m; hi.y = hi.y.max(i.pos.y + 5.2) }
        let corner = { let t = (i.fov_deg.clamp(40.0, 120.0) * self.fov_mul * 0.5).to_radians().tan(); NEAR * (1.0 + t * t * 1.39).sqrt() }; let cam_r = CAM_R.max(corner + 0.012).min(0.17); let skin = (corner + 0.006).min(cam_r - 0.005);
        self.through = None; let mut pos = Vec3::ZERO; let mut dist = 0.0; let mut aimed = Vec3::ZERO;
        let mut open = LENS_MAX;
        let own = self.aboard; with_near(phys, lo - 0.7, hi + 0.7, 0.0, |w| {
            let w = &Near3 { own, ..*w };
            // under a ceiling the camera comes closer by itself, instead of scraping along walls. Only the distance changes, so `aim` is unaffected.
            let room = if ground { 1.0 - smoothstep(3.0, 4.7, 1.0 + w.sweep(i.pos + Vec3::Y, Vec3::Y, 3.9, 0.1)) } else { 0.0 }; self.room = if self.room.is_finite() { damp(self.room, room, 5.0, dt) } else { room };
            // under a roof chairs, posts and stair rails hold the lens as walls do: close to them their fading would fill the picture
            let b = &Near3 { lens: self.slim && self.room.max(room) < UNDER_ROOF, ..*w };
            let base = f.back - (BACK - BACK_ROOM) * self.room; let back = lerp(base, base.min(BACK_ADS), ads) * (1.0 - ease(self.scope));
            let h = f.h + (self.y - i.pos.y); let near = if ground { snug(w, i.pos, yaw, look, &Frame { h, ..f }) } else { f.right }; self.near = if self.near == f32::MAX { near } else { damp(self.near, near, 22.0, dt) }; let f = Frame { right: self.near.min(f.right), ..f }; let right = f.right.min(self.side + (f.right - self.side) * (1.0 - (-10.0 * dt).exp()));
            let (p, side, l) = shoulder(w, i.pos, h, yaw, if self.side == f32::MAX { f.right } else { right }, f.up); self.side = side; self.up = l; aimed = p;
            let dry = match self.water { Some(y) if look.y > 1e-4 => ((p.y - y - ABOVE_WATER) / look.y).max(0.0), _ => f32::MAX };
            // the edge of a ceiling right behind his head (stairs, a landing) stays solid: the lens looks on from below it
            let need = enough((p - i.pos).dot(side_dir).abs());
            let mut duck = 0.0; if self.see_through && ground && self.water.is_none() { let reach = |q: Vec3| b.boom(q, -look, HOUSE_OUT.min(back), cam_r, None); let r0 = reach(p); if r0 < need.min(back) { let free = |d: f32| { let q = p - Vec3::Y * d; let a = vec3(i.pos.x, q.y, i.pos.z); let l = (q - a).length(); q.y > i.pos.y + 0.4 && (l < 0.02 || w.sweep(a, (q - a) / l, l, cam_r * 0.6) >= l - 0.01) };
                if let Some(d) = DUCK.iter().find(|d| free(**d) && reach(p - Vec3::Y * **d) >= need.max(r0 + 0.35)) { duck = *d } } }
            self.duck = if self.cut { duck } else { damp(self.duck, duck, 10.0, dt) }; let p = p - Vec3::Y * self.duck;
            // he comes out from under something while the lens is still below it: it stays low and follows, instead of jumping to his neck
            let mut p = p; let now = p.y - self.y; if ground && now > self.tall + 1e-4 { let low = p - Vec3::Y * (now - self.tall);
                if self.stoop < STOOP && b.boom(p, -look, back, cam_r, None) < b.boom(low, -look, back, cam_r, None) - 0.5 { self.stoop += dt; p = low } else if self.stoop > 0.0 { let h = damp(self.tall, now, 14.0, dt); if now - h < 0.02 { self.stoop = 0.0 } p.y = self.y + h } } else { self.stoop = 0.0 }
            self.tall = p.y - self.y;
            let free = b.boom(p, -look, back, cam_r, None).min(dry); // a built wall right behind the player does not squeeze them out of the picture
            let (inside, mut free) = (free, free); let mut wall = None; let least = BACK_MIN.min(back);
            if self.see_through && ground && inside < least && self.water.is_none() { if let Some(id) = wall_at(w, p - look * inside).filter(|o| matches!(o, Owner::Piece(_)) && through(*o)) { free = b.boom(p, -look, least, cam_r, Some(id)).max(inside); wall = Some(id) } }
            // the wall of a house: the same, one to three panels at a time (a seam, a corner), and the lens waits until they have faded
            let (from, out) = self.house.unwrap_or((need, HOUSE_OUT)); let mut past = [None; 3]; let out = out.min(back); let was = self.gone.iter().flatten().any(|g| g.1 > 0.0);
            // the next panel of a wall that is open already goes with it: he runs along it and nothing blinks
            let gone = self.gone; let same = |o: &Owner| { let Some((n, at)) = face(w, *o, p, -look) else { return 0.0 }; gone.iter().flatten().filter(|g| face(w, g.0, p, -look).is_some_and(|(m, b)| m.dot(n) > 0.95 && (b - at).dot(n).abs() < 0.45)).map(|g| g.1).fold(0.0, f32::max) };
            self.rest = if was && inside >= from + HOUSE_ROOM { self.rest + dt } else { 0.0 }; let keep = was && self.rest < HOUSE_REST;
            if self.see_through && ground && wall.is_none() && (inside < from.min(back) || keep) && inside < out && self.water.is_none() {
                let mut far = inside; for k in 0..3 { let q = &Near3 { past, ..*b }; let Some(id) = wall_at(q, p - look * far).filter(|o| matches!(o, Owner::Object(_)) && through(*o)) else { break }; past[k] = Some(id); far = Near3 { past, ..*b }.boom(p, -look, out, cam_r, None); if far >= out { break } }
                // it has to be worth it: clear of the wall on the other side, and a good deal more than without
                if !keep && far < (inside + 0.35).max(need.min(out)) { past = [None; 3] } else { let k = past.iter().flatten().map(|o| self.gone.iter().flatten().find(|g| g.0 == *o).map_or_else(|| same(o), |g| g.1)).fold(1.0, f32::min); free = inside + (far - inside) * if self.cut { 1.0 } else { smoothstep(0.25, 1.0, k) } } }
            let v = i.vel.with_y(0.0).clamp_length_max(12.0); let mut early = false; if self.see_through && ground && wall.is_none() && past == [None; 3] && v.length() > 2.0 && self.room > 0.5 && self.water.is_none() {
                let d = v.normalize(); let q0 = p + d * w.sweep(p, d, v.length() * HOUSE_LEAD, cam_r + 0.02); let near = b.boom(q0, -look, out, cam_r, None); let (mut far, mut next) = (near, [None; 3]);
                if near < from.min(back) { for k in 0..3 { let q = &Near3 { past: next, ..*b }; let Some(id) = wall_at(q, q0 - look * far).filter(|o| matches!(o, Owner::Object(_)) && through(*o)) else { break }; next[k] = Some(id); far = Near3 { past: next, ..*b }.boom(q0, -look, out, cam_r, None); if far >= out { break } }
                    if far >= (near + 0.35).max(need.min(out)) { past = next; early = true; self.rest = 0.0 } } }
            for g in &mut self.gone { if let Some((o, k)) = g { *k += if past.contains(&Some(*o)) { dt / HOUSE_FADE.0 } else if keep && past == [None; 3] { 0.0 } else { -dt / HOUSE_FADE.1 }; *k = k.min(1.0); if *k <= 0.0 { *g = None } } }
            for o in past.iter().flatten() { if !self.gone.iter().flatten().any(|g| g.0 == *o) { if let Some(g) = self.gone.iter_mut().find(|g| g.is_none()) { *g = Some((*o, if self.cut { 1.0 } else { (dt / HOUSE_FADE.0).clamp(0.01, 1.0).max(same(o)) })) } } }
            let house = past.iter().flatten().next().copied().filter(|_| !early); let b = &Near3 { past, ..*b };
            self.planes = Default::default(); let mut most = self.gone; most.sort_by(|a, b| b.map_or(0.0, |g| g.1).total_cmp(&a.map_or(0.0, |g| g.1)));
            // panels, posts and pipes of the same wall share one plane, the innermost; so there is one left for the wall round the corner
            let mut flat: [Option<(f32, Vec3, f32)>; 2] = [None; 2];
            for (k, (n, at)) in most.iter().flatten().filter_map(|g| Some((g.1, face(w, g.0, p, -look)?))) { let d = n.dot(at);
                if let Some(f) = flat.iter_mut().flatten().find(|f| f.1.dot(n) > 0.95 && (f.2 - d).abs() < 0.45) { f.2 = f.2.min(d) } else if let Some(f) = flat.iter_mut().find(|f| f.is_none()) { *f = Some((k, n, d)) } }
            for ((k, n, d), plane) in flat.iter().flatten().zip(&mut self.planes) { *plane = n.extend(0.04 - *d) * smoothstep(0.0, 1.0, *k) }
            let mut soft = free; if ground && back > BACK_ADS { for (sn, cs, k) in WHISKERS { soft = soft.min(lerp(b.boom(p, side_dir * sn - look * cs, back, cam_r, None), back, k)) }
                // where the boom swings to when the player keeps turning like this
                if self.turn.abs() > 0.4 { for k in [0.5, 1.0] { soft = soft.min(b.boom(p, -look_dir(yaw + (self.turn * AHEAD).clamp(-0.7, 0.7) * k, pitch), back, cam_r, None)) } }
                // and from where the player will be in a moment
                let v = i.vel.with_y(0.0).clamp_length_max(12.0); let sp = v.length(); if sp > 1.0 { let d = v / sp; let reach = w.sweep(p, d, sp * AHEAD, cam_r + 0.02); for k in [0.5, 1.0] { soft = soft.min(b.boom(p + d * reach * k, -look, back, cam_r, None)) } } }
            // what stands beside the line may slow the lens down, but never bring it so near that he is gone, if the line itself is free (between built walls he turns to and fro all the time: there the smooth way stays)
            if !b.shapes.iter().any(|c| matches!(c.owner, Owner::Piece(_))) { soft = soft.max(need.min(free)) }
            // up to `near` there is room everywhere; beyond it a frame may stand beside the line, and the lens must not rest there
            let near = if wall.is_some() || house.is_some() { free } else { b.sweep(p, -look, free, cam_r) };
            if early { soft = soft.min(out) }
            if wall.is_some() || house.is_some() { soft = free } else if soft > near { soft = b.room_before(p, -look, soft, near, cam_r, None) }
            // An edge came between lens and shoulder at once (a door frame in passing): the lens is still in free air, so it hurries in along its line within a tenth
            // of a second instead of jumping, past every spot where it would be inside something.
            let rush = if self.indoor && wall.is_none() && ground && self.back != f32::MAX && self.back > free + 0.02 && [Vec3::ZERO, Vec3::Y * 0.1, Vec3::Y * -0.1, side_dir * 0.1, side_dir * -0.1].iter().all(|o| !w.built_between(p + *o, p + *o - look * self.back)) { let gap = self.back - free; let t = (self.back - (gap * (1.0 - (-RUSH * dt).exp())).max(RUSH_MIN * dt)).min(dry).min(back); let t = b.room_before(p, -look, t, free, cam_r, None);
                // never from behind a wall or a ceiling: only where head, neck or a shoulder is in plain sight of the lens
                let top = i.pos + Vec3::Y * (h - 0.06); let sees = |t: f32| { let c = p - look * t; [top, top - Vec3::Y * 0.3, top - Vec3::Y * 0.3 + side_dir * 0.32, top - Vec3::Y * 0.3 - side_dir * 0.32].iter().any(|q| phys.line_clear(*q, c, |o| own == Some(o))) };
                (0..5).map(|k| lerp(t, free, k as f32 / 5.0)).find(|t| sees(*t)).map_or(free, |t| b.room_before(p, -look, t, free, cam_r, None)) } else { free };
            self.back = if self.back == f32::MAX { soft } else if soft < self.back { (self.back - ((self.back - soft) * (1.0 - (-18.0 * dt).exp())).min(18.0 * dt)).min(rush) } else { (self.back + ((soft - self.back) * (1.0 - (if self.see_through && self.back < SEEN { -16.0 } else { -6.0f32 } * dt).exp())).min(12.0 * dt)).min(free) };
            if self.back > near + 0.002 && self.back < free { self.back = if self.back > soft { b.room_before(p, -look, self.back, near, cam_r, None) } else { b.room_after(p, -look, self.back, soft, cam_r, None) } }
            // Ducking behind a sill hides the whole body at once, while the shoulder still looks out over it: the lens comes in along its line to where he can be seen, if there is such a place. Own pieces do not count, they turn to glass.
            if ground && wall.is_none() && house.is_none() { let low = framing(i.mode, i.crouch, 0.0).h.min(h);
                let sees = |t: f32| { let c = p - look * t; [Vec3::Y * (low - 0.06), Vec3::Y * (low - 0.3), Vec3::Y * (low - 0.3) + side_dir * 0.32, Vec3::Y * (low - 0.3) - side_dir * 0.32, Vec3::Y * 0.6].iter().any(|q| phys.line_clear(i.pos + *q, c, |o| own == Some(o) || (self.see_through && matches!(o, Owner::Piece(_)) && through(o)))) };
                if !sees(self.back) { let far = self.back; if let Some(t) = (1..=12).map(|k| lerp(far, 0.25, k as f32 / 12.0)).map(|t| if t <= near { t } else { b.room_before(p, -look, t, near, cam_r, None) }).find(|t| sees(*t)) { self.back = t.min(far) } } }
            if let Some(wall) = wall { let amount = smoothstep(0.0, 0.08, self.back - inside); if amount > 0.0 { self.through = Some(Through { piece: if let Owner::Piece(p) = wall { p } else { u32::MAX }, wall, amount, eye: p - look * inside }) } }
            if self.through.is_none() { if let Some((o, k)) = self.gone.iter().flatten().max_by(|x, y| x.1.total_cmp(&y.1)) { self.through = Some(Through { piece: u32::MAX, wall: *o, amount: *k * VEIL, eye: p - look * inside }) } }
            dist = self.back; pos = p - look * self.back;
            let o = -look * away + side_dir * ofs.x + up_dir * ofs.y; let l = o.length(); if l > 1e-5 { pos += o / l * b.sweep(pos, o / l, l, skin) }
            let len = dist - 0.35; if !ground || len < 0.3 { open = 0.0 } else { for i in 1..=12 { let z = len * i as f32 / 12.0; let k = z / dist; let c = b.clearance_past(pos + look * z - side_dir * (LENS_LEFT * k), wall); open = open.min(LENS_R + (c - LENS_R - 0.04) / k) } if open < LENS_R { open = 0.0 } } });
        // own pieces that stand between the lens and the body, although the view passes over them (walls on a slope reach only to the waist)
        self.eye = aimed; self.lens = pos; self.head = i.pos + Vec3::Y * (self.h - 0.06); let mut hit = [u32::MAX; VEILS]; let mut n = 0;
        if self.see_through && ground { with_near(phys, lo - 0.7, hi + 0.7, 0.0, |w| for c in w.shapes { let Owner::Piece(id) = c.owner else { continue }; if n >= VEILS || hit[..n].contains(&id) { continue }
            let mid = i.pos + Vec3::Y * 0.9; let to = mid - pos; let side = to.cross(Vec3::Y).normalize_or_zero() * 0.22; let covers = [(1.6, 0.0), (1.2, 1.0), (1.2, -1.0), (0.8, 1.0), (0.8, -1.0), (0.35, 0.0)].iter().any(|(y, s)| { let d = i.pos + Vec3::Y * *y + side * *s - pos; let l = d.length(); l > 0.1 && ray_shape(&c.shape, pos, d / l, (l - 0.1).max(0.0)).is_some() });
            if covers && through(Owner::Piece(id)) { hit[n] = id; n += 1 } }) }
        for v in &mut self.veils { let on = v.1 > 0.0 && hit[..n].contains(&v.0); if on { for h in &mut hit[..n] { if *h == v.0 { *h = u32::MAX } } } v.1 = (v.1 + if on { dt / 0.12 } else { -dt / 0.18 }).clamp(0.0, VEIL) }
        for h in hit[..n].iter().filter(|h| **h != u32::MAX) { if let Some(v) = self.veils.iter_mut().find(|v| v.1 <= 0.0) { *v = (*h, if self.cut { VEIL } else { (dt / 0.12).clamp(0.01, VEIL) }) } }
        self.open = if open < self.open || self.cut { open } else { damp(self.open, open, 10.0, dt) };
        let c = pos - i.pos; let axis = (c - Vec3::Y * c.y.clamp(0.3, f.h.max(0.4) + 0.1)).length(); self.char_alpha = smoothstep(0.32, 0.5, axis) * (1.0 - self.scope) * if ground { 1.0 - if i.sprint { 0.4 } else { 1.0 } * covers(i.pos + Vec3::Y * (f.h - 0.12) - (aimed - look * dist), look) } else { 1.0 }; // by the distance to the body itself: looking steeply up brings a long boom right through it
        // ---- turn back to the point under the crosshair after a sideways shift
        let mut rot = look_rot(yaw, pitch);
        if ofs.length_squared() > 1e-9 { let d = phys.raycast(aimed, look, 150.0, |o| own == Some(o)).map_or(150.0, |h| h.t).max(1.5); let to = (aimed + look * d - pos).normalize_or(look);
            // (`from_rotation_arc` rounds angles of a pixel or less to nothing)
            let axis = look.cross(to); let l = axis.length(); if l > 1e-7 { rot = Quat::from_axis_angle(axis / l, l.atan2(look.dot(to))) * rot } }
        let roll = roll - self.lean * amount; if roll != 0.0 { rot *= Quat::from_rotation_z(roll) }
        let hfov = (i.fov_deg.clamp(40.0, 120.0) * self.fov_mul * (1.0 - zoom)).to_radians(); let base = 2.0 * ((hfov * 0.5).tan() / 1.6).atan(); let gun = if self.ads_fov > 0.05 { self.ads_fov.min(1.0) } else { 0.78 }; let zoomed = ease(self.scope);
        let fov_y = base * lerp(1.0, lerp(gun, 0.78, zoomed), ads) * lerp(1.0, 0.3, zoomed); let closer = self.closer();
        Camera { pos, rot: rot.normalize(), fov_y: if closer > 1.0 { 2.0 * ((fov_y * 0.5).tan() / closer).atan() } else { fov_y }, near: NEAR }
    }
}
/// The camera `CameraRig` settles on for this state, with no easing, kick or shake.
pub fn ideal_camera(s: &MoveState, ads: f32, fov_deg: f32, phys: &PhysWorld) -> Camera {
    let mut rig = CameraRig::default(); rig.aboard = s.aboard; rig.raised = s.raised; rig.update(&CamInput { pos: s.pos, yaw: s.yaw, pitch: s.pitch, mode: s.mode, crouch: s.crouch, sprint: false, ads, scoped: false, building: false, fov_deg, kick: Vec2::ZERO, vel: s.vel }, phys, 0.0)
}
/// Where the crosshair ray starts when nothing is in the way: (to the right of the body's axis, above the feet). The same for hip and ADS.
/// Use this instead of copying the numbers: `aim`, the camera and anything that inverts them must agree.
pub fn shoulder_offset(crouch: bool) -> (f32, f32) { let f = framing(MoveMode::Ground, crouch, 0.0); (f.right, f.h) }
/// Deterministic gameplay aim: the ray the crosshair looks along (same offsets as the camera, no easing), and the point it hits.
/// The origin is the shoulder point, level with the character, so nothing between camera and player is ever targeted.
pub fn aim(s: &MoveState, ads: f32, phys: &PhysWorld, max: f32) -> (Vec3, Vec3, Vec3) {
    let mut f = framing(s.mode, s.crouch, ease(saturate(ads))); f.h += raise(s, ads); if s.mode == MoveMode::Ground { f.right = widen(f.right, s.wide) } let dir = look_dir(s.yaw, s.pitch); let (lo, hi) = near_box(s.pos, dir, &Frame { back: if f.right > NARROW { WIDE_FROM.1 } else { SNUG_FROM }, ..f });
    let o = with_near(phys, lo - 0.7, hi + 0.7, 0.0, |w| { let w = &Near3 { own: s.aboard, ..*w }; let right = if s.mode == MoveMode::Ground { snug(w, s.pos, s.yaw, dir, &f) } else { f.right }; shoulder(w, s.pos, f.h, s.yaw, right, f.up).0 });
    let t = phys.raycast(o, dir, max, |w| s.aboard == Some(w)).map_or(max, |h| h.t); (o, dir, o + dir * t)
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

/// What the driver's view needs to know about the vehicle, between two ticks like everything drawn.
#[derive(Clone, Copy, Debug)]
pub struct DriveInput { /// origin of the vehicle (on the ground)
    pub pos: Vec3, pub vel: Vec3, /// where the player looks
    pub yaw: f32, pub pitch: f32, /// height of the point looked at, distance from it
    pub up: f32, pub back: f32, /// colliders of the vehicle itself: never in the way
    pub own: Owner, pub fov_deg: f32 }
/// The view from behind the wheel: behind and above the whole vehicle, turned by the mouse alone. Not tied to aiming (drivers do not shoot).
/// Slopes and bumps move the vehicle in the picture, not the picture; walls bring it closer quickly and let it out slowly; posts and rails do not count.
#[derive(Clone, Debug, Default)]
pub struct DriveRig { /// a hard cut: reset temporal history
    pub cut: bool, live: bool, last: Vec3, y: f32, vy: f32, back: f32, fast: f32, open: f32, idle: f32, /// seconds left of the turn behind the vehicle after getting in
    enter: f32, /// height of the plants around vehicle and lens (`CropMap`), set by the caller before `update`: the view rises until it looks over them
    pub over: f32, rise: f32, /// width, height and length of the vehicle, set by the caller; zero = unknown. The lens never enters this box
    pub body: Vec3, /// 0..1: something close behind leaves no room for the vehicle, so the view goes over its roof
    snug: f32 }
/// After getting in the view turns behind the vehicle within this time, whatever the mouse did.
const GET_IN: f32 = 0.6;
/// From this much `room` on (0 open sky, 1 a low ceiling) thin things hold the lens again.
const UNDER_ROOF: f32 = 0.02;
/// The lens of a driver stays this far above the sea.
const OVER_WATER: f32 = 0.45;
/// With a wall behind the vehicle the lens looks from this far above the roof, and this much steeper.
const OVER_ROOF: f32 = 1.0;
const ROOF_TILT: f32 = 0.35;
/// A boat is looked at from higher up and a little farther back: over engine and crew to the bow and the water ahead.
const AFLOAT: (f32, f32) = (0.6, 0.7);
/// The lens stays this far above standing crops, up to the tallest that grow (maize 2.5 m).
const OVER_CROP: f32 = 0.45;
impl DriveRig {
    /// `view` for something that has wheels or floats.
    pub fn view_of(size: Vec3, afloat: bool) -> (f32, f32, f32) { let (up, back, rest) = DriveRig::view(size); if afloat { (up + AFLOAT.0, back + AFLOAT.1, rest - 0.03) } else { (up, back, rest) } }
    /// Height looked at, distance and resting pitch for a vehicle of this size (width, height, length). Low enough to look under the roof at the driver's back.
    pub fn view(size: Vec3) -> (f32, f32, f32) { (size.y * 0.80, size.z * 0.62 + 3.9, -0.09) }
    /// Without mouse for 1.3 s the view swings behind the vehicle by itself: towards where it goes, not where its nose points, so that a slide reads as a slide.
    /// Backwards it stays behind the nose. Call it before `update` with the player's angles, take the result as his new ones. `nose`: yaw of the vehicle.
    pub fn follow(&mut self, yaw: f32, pitch: f32, nose: f32, vel: Vec3, rest: f32, mouse: bool, dt: f32) -> (f32, f32) {
        let dt = dt.clamp(0.0, 0.1); if self.enter > 0.0 { self.enter -= dt; self.idle = 0.0; return (damp_angle(yaw, nose, 9.0, dt), damp(pitch, rest, 9.0, dt)) } self.idle = if mouse { 0.0 } else { self.idle + dt }; let v = vel.with_y(0.0); let sp = v.length(); let k = smoothstep(1.3, 2.1, self.idle) * smoothstep(2.0, 7.0, sp); if k <= 0.0 { return (yaw, pitch) }
        let slip = if v.dot(yaw_dir(nose)) > 0.0 { wrap_angle(dir_to_yaw_pitch(v).0 - nose).clamp(-0.8, 0.8) * smoothstep(4.0, 10.0, sp) } else { 0.0 }; (damp_angle(yaw, nose + slip, 3.2 * k, dt), damp(pitch, rest, 1.6 * k, dt))
    }

    /// Forget all easing (somebody else drives, teleports).
    pub fn snap(&mut self) { self.live = false; self.enter = GET_IN }
    /// Metres from the lens to the point looked at, and the width of the free cone there (`FrameScene::clear`, `open`).
    pub fn reach(&self) -> f32 { if self.live { self.back } else { 0.0 } }
    pub fn open(&self) -> f32 { if self.live { self.open } else { 0.0 } }
    pub fn update(&mut self, i: &DriveInput, phys: &PhysWorld, dt: f32) -> Camera {
        let dt = dt.clamp(0.0, 0.1); let speed = i.vel.with_y(0.0).length(); self.cut = !self.live || (i.pos - self.last).length() > 6.0 + i.vel.length() * dt * 2.0; let fast = smoothstep(10.0, 28.0, speed);
        if self.cut { *self = DriveRig { cut: true, live: true, last: i.pos, y: i.pos.y, vy: i.vel.y, back: f32::MAX, fast, open: 0.0, idle: self.idle, enter: self.enter, over: self.over, rise: f32::NAN, body: self.body, snug: f32::NAN } }
        // height: critically damped, about 0.12 s behind on bumps, never more than half a metre off
        let w = 16.0; let e = self.y - i.pos.y; let k = self.vy + w * e; let x = (-w * dt).exp(); self.vy = (self.vy - w * k * dt) * x; self.y = i.pos.y + ((e + k * dt) * x).clamp(-0.5, 0.5); self.last = i.pos; self.fast = damp(self.fast, fast, 4.0, dt);
        let k = if self.snug.is_finite() { self.snug } else { 0.0 }; let pitch = i.pitch.clamp(-1.2, 0.35); let pitch = lerp(pitch, pitch.min(0.0), k); let look = look_dir(i.yaw, pitch); let side = yaw_right(i.yaw); let back = i.back * (1.0 + 0.08 * self.fast);
        // over the crops: as high as the lens has to be, no matter how steeply he looks, so that looking up and down does not pump
        let want = if self.over > 0.6 { (self.over.min(3.0) + OVER_CROP - i.up - 0.09 * back).max(0.0) } else { 0.0 }; self.rise = if self.rise.is_finite() { damp(self.rise, want, if want > self.rise { 5.0 } else { 1.5 }, dt) } else { want };
        let usual = i.up + self.rise; let roof = (self.body.y + OVER_ROOF - usual).max(0.0); let mid = i.pos.with_y(self.y) + Vec3::Y * usual; let mut pos = mid;
        let ahead = i.vel.with_y(0.0).clamp_length_max(30.0) * 0.2; let ext = Vec3::splat(1.0); let (a, b) = (mid - look * back, mid + ahead); let c = a + ahead; let (lo, hi) = (a.min(b).min(c).min(i.pos) - ext, a.max(b).max(c).max(mid) + ext + Vec3::Y * roof);
        with_near(phys, lo - 0.7, hi + 0.7, 0.0, |w| {
            let w = &Near3 { shapes: w.shapes, hf: w.hf, water: w.water, lens: true, own: Some(i.own), past: [None; 3] };
            // up from the seats, so that a low bridge is over the view and not between
            let low = i.pos + Vec3::Y * (i.up * 0.55); let mut from = low + Vec3::Y * w.sweep(low, Vec3::Y, mid.y - low.y, 0.2);
            // no room behind for the length of the vehicle: over the roof instead of into the cab
            if self.body.z > 0.0 { let need = self.body.z * 0.5 + 0.8; let want = 1.0 - smoothstep(need, need + 0.8, w.sweep(from, -look, back, 0.2)); self.snug = if self.snug.is_finite() { damp(self.snug, want, if want > self.snug { 12.0 } else { 2.5 }, dt) } else { want }; if self.snug > 0.001 { from.y += w.sweep(from, Vec3::Y, roof * self.snug, 0.2) } } else { self.snug = 0.0 }
            // looking up from a boat: the lens sinks to just above the water and stays there, only the look goes on; never under water or a jetty
            let look = if look.y > 0.0 { look_dir(i.yaw, pitch.min(((from.y - w.water - OVER_WATER) / back).clamp(0.0, 1.0).asin())) } else { look };
            let free = w.sweep(from, -look, back, 0.2); let mut soft = free;
            for (sn, cs, k) in WHISKERS { soft = soft.min(lerp(w.sweep(from, side * sn - look * cs, back, 0.2), back, k)) }
            let l = ahead.length(); if l > 0.3 { let r = w.sweep(from, ahead / l, l, 0.25); for k in [0.5, 1.0] { soft = soft.min(w.sweep(from + ahead / l * r * k, -look, back, 0.2)) } }
            self.back = if self.back == f32::MAX { soft } else if soft < self.back { (self.back - ((self.back - soft) * (1.0 - (-14.0 * dt).exp())).min(25.0 * dt)).min(free) } else { (self.back + ((soft - self.back) * (1.0 - (-3.0 * dt).exp())).min(6.0 * dt)).min(free) };
            pos = from - look * self.back; let mut open = 1.6f32; let len = self.back - 1.2; if len < 0.5 { open = 0.0 } else { for n in 1..=12 { let z = len * n as f32 / 12.0; let k = z / self.back; open = open.min(LENS_R + (w.clearance(pos + look * z - side * (LENS_LEFT * k)) - LENS_R - 0.04) / k) } if open < LENS_R { open = 0.0 } }
            self.open = if open < self.open || self.cut { open } else { damp(self.open, open, 10.0, dt) } });
        let hfov = (i.fov_deg.clamp(40.0, 120.0) + 9.0 * self.fast).to_radians(); Camera { pos, rot: look_rot(i.yaw, (pitch - ROOF_TILT * self.snug).max(-1.3)).normalize(), fov_y: 2.0 * ((hfov * 0.5).tan() / 1.6).atan(), near: NEAR }
    }
}
