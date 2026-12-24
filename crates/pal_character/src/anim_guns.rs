//! How guns are held, aimed, fired and reloaded. One row of data per way of holding (`HoldDef`), one movement per family of guns, one `GunRig` per gun with
//! the points of its own mesh. Nothing here knows a particular gun.
use super::anim_math::*;
use super::anim_upper::*;
use pal_core::math::*;
use pal_core::skeleton::J;
use pal_core::*;

/// Long guns are carried at the high ready beside the right shoulder: from the camera behind him the player sees about two thirds of the gun past the body
/// (muzzle down across the chest showed 12 %), and it stays 3 degrees clear of the crosshair. Found by a search over 1080 poses, see the test.
pub const RIFLE: HoldDef = HoldDef { gun: true, two: true, two_run: true, blade: -0.62, turn: [-0.62, -0.50], cheek: [0.42, 0.26], seat: 0.0, aim: [0.17, -0.06, -0.32], ads: [0.05, -0.14], sight: 0.18, relax: [0.219, -0.087, -0.027, -0.306, -0.321, -0.268], sprint: [0.20, -0.07, -0.150, -0.25, 0.98, -0.14], work: [0.28, 0.0, -0.24, -0.35, -0.15, -0.60], left: [0.0, 0.03, -0.27], grip2: Grip2::Cradle, thick: 0.024, kick: [0.056, 0.040, 0.015, 0.037], freq: 6.5 };
pub const SHOTGUN: HoldDef = HoldDef { blade: -0.75, turn: [-0.85, -0.50], relax: [0.245, -0.10, 0.06, -0.20, -0.25, -0.25], aim: [0.17, -0.09, -0.24], ads: [0.05, -0.10], left: [0.0, 0.03, -0.31], kick: [0.170, 0.159, 0.037, 0.075], freq: 5.6, ..RIFLE };
pub const SMG: HoldDef = HoldDef { blade: -0.42, aim: [0.17, 0.03, -0.255], cheek: [0.20, 0.12], sight: 0.13, left: [0.0, 0.0, -0.18], kick: [0.029, 0.021, 0.012, 0.025], freq: 7.5, ..RIFLE };
pub const PISTOL: HoldDef = HoldDef { two_run: false, blade: -0.22, turn: [-0.077, 0.0], cheek: [0.10, 0.10], aim: [-0.145, 0.015, -0.455], ads: [0.0, -0.40], sight: 0.085, relax: [0.045, -0.10, -0.29, 0.15, -0.62, 0.0], sprint: [0.2, -0.1, -0.2, 0.2, 0.3, 0.0], left: [-0.02, -0.02, 0.0], grip2: Grip2::Wrap, kick: [0.042, 0.100, 0.019, 0.05], freq: 5.5, ..RIFLE };
pub const SNIPER: HoldDef = HoldDef { blade: -0.62, aim: [0.17, -0.06, -0.30], left: [0.0, 0.03, -0.30], kick: [0.170, 0.139, 0.025, 0.062], freq: 5.2, ..RIFLE };
/// The tube lies on the right shoulder, the head beside it: `aim` puts the grip 27 cm in front of the shoulder, so a tube 12 cm above the grip rests on it.
pub const LAUNCHER: HoldDef = HoldDef { blade: -0.42, turn: [-0.147, 0.0], cheek: [0.42, 0.26], seat: 0.040, aim: [-0.01, 0.10, -0.33], ads: [0.025, -0.35], sight: 0.13, relax: [0.18, 0.24, -0.27, 0.05, 0.20, 0.0], sprint: [0.16, -0.06, -0.18, 0.75, 0.30, -0.2], work: [0.19, 0.12, -0.22, 0.10, 0.30, -0.10], kick: [0.114, 0.080, 0.02, 0.05], freq: 3.4, ..RIFLE };
#[derive(Clone, Copy)]
pub enum At { /// weapon space offset from the default socket
    Fore(f32, f32, f32), /// weapon space, palm toward the weapon
    W(f32, f32, f32), /// chest space
    C(f32, f32, f32), /// weapon space: point the palm touches, knuckle direction, palm normal, wrist-to-point along the hand, curl
    P(Vec3, Vec3, Vec3, f32, f32) }
pub const MAG_RIFLE: &[(f32, At)] = &[(0.0, At::Fore(0.0, 0.0, 0.0)), (0.08, At::Fore(0.0, 0.0, 0.0)), (0.22, At::W(-0.01, -0.09, -0.115)), (0.28, At::W(-0.01, -0.09, -0.115)), (0.38, At::W(-0.05, -0.24, -0.08)), (0.50, At::C(-0.20, -0.30, -0.06)), (0.56, At::C(-0.20, -0.30, -0.06)), (0.68, At::W(-0.03, -0.20, -0.10)), (0.75, At::W(-0.01, -0.09, -0.115)), (0.79, At::W(-0.01, -0.085, -0.115)), (0.86, At::W(-0.045, 0.105, -0.095)), (0.91, At::W(-0.05, 0.105, -0.01)), (1.0, At::Fore(0.0, 0.0, 0.0))];
pub const MAG_PISTOL: &[(f32, At)] = &[(0.0, At::Fore(0.0, 0.0, 0.0)), (0.18, At::W(-0.03, -0.17, 0.02)), (0.42, At::C(-0.18, -0.30, -0.08)), (0.52, At::C(-0.18, -0.30, -0.08)), (0.68, At::W(-0.01, -0.20, 0.03)), (0.75, At::W(0.0, -0.125, 0.025)), (0.80, At::W(0.0, -0.125, 0.025)), (0.87, At::W(-0.015, 0.075, 0.03)), (0.92, At::W(-0.015, 0.075, 0.075)), (1.0, At::Fore(0.0, 0.0, 0.0))];
pub const TUBE_LAUNCHER: &[(f32, At)] = &[(0.0, At::Fore(0.0, 0.0, 0.0)), (0.12, At::Fore(0.0, 0.0, 0.0)), (0.32, At::C(-0.24, 0.10, 0.12)), (0.42, At::C(-0.24, 0.10, 0.12)), (0.60, At::W(-0.03, 0.06, -0.50)), (0.76, At::W(-0.03, 0.06, -0.40)), (0.84, At::W(-0.05, 0.05, -0.38)), (1.0, At::Fore(0.0, 0.0, 0.0))];
pub const SHELL: &[(f32, At)] = &[(0.0, At::W(-0.02, -0.035, -0.10)), (0.12, At::W(-0.01, -0.005, -0.15)), (0.22, At::W(-0.03, -0.06, -0.10)), (0.50, At::C(-0.17, -0.28, -0.10)), (0.60, At::C(-0.17, -0.28, -0.10)), (0.88, At::W(-0.03, -0.06, -0.09)), (1.0, At::W(-0.02, -0.035, -0.10))];
// ---------- the gun in hand ----------
/// What a moving part is, for the hands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role { Bolt, Mag, Charge, Pump, Barrels, Trigger, Rocket, Shell, Other }
impl Role { /// from the names `pal_gear` gives its parts
    pub fn of(name: &str) -> Role { match name { "bolt" | "slide" => Role::Bolt, "mag" => Role::Mag, "charge" | "handle" => Role::Charge, "pump" => Role::Pump, "barrels" => Role::Barrels, "trigger" => Role::Trigger, "rocket" => Role::Rocket, "shell" => Role::Shell, _ => Role::Other } } }
/// One moving part, in gun space (see `pal_gear::parts`, which the app hands over in the same order).
#[derive(Clone, Copy, Debug)]
pub struct RigPart { pub role: Role, pub pivot: Vec3, pub axis: Vec3, pub travel: f32, /// where a hand takes hold; the sign of x says from which side
    pub hand: Option<Vec3> }
pub const PARTS: usize = 6;
/// What the support hand holds: a rail or fore-end from below, an upright grip, a carrying handle from above, or whatever the way of holding says.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Fore { #[default] Usual, Rail, Post, Top, /// a thick round handguard: the hand lies lower and more open
    Round }
impl Fore { /// guns whose support hand does not lie under a fore-end
    pub fn of(mesh: &str) -> Fore { match mesh { "gear/bullpup_rifle" | "gear/launcher" => Fore::Post, "gear/minigun" => Fore::Top, "gear/ar" => Fore::Round, _ => Fore::Usual } } }
/// The points of the gun that is held: palm of the support hand, sight line, moving parts.
#[derive(Clone, Copy, Debug, Default)]
pub struct GunRig { pub left: Vec3, pub sight: f32, pub fore: Fore, pub parts: [Option<RigPart>; PARTS] }
/// Where a part is drawn, in gun space, from its place at rest. `shown` is false while there is no such part (between two magazines).
#[derive(Clone, Copy, Debug)]
pub struct PartPose { pub xf: Mat4, pub shown: bool }
impl PartPose { pub const REST: PartPose = PartPose { xf: Mat4::IDENTITY, shown: true }; }
impl GunRig {
    /// Where the left hand lies while nothing is loaded: at the rear end of a fore-end that slides, so that the arm has its whole way still before it.
    pub fn hold_at(&self) -> Vec3 { self.left + if self.find(Role::Pump).is_some() { vec3(0.0, 0.0, 0.020) } else { Vec3::ZERO } } /// an upright grip or a carrying handle: a closed fist, the palm on the side from which the arm comes
    fn fist(&self, slide: Vec3) -> Option<At> { let v = self.left + slide; match self.fore { Fore::Post => Some(At::P(if v.x.abs() < 0.004 { v + vec3(-0.0155, 0.0, -0.020) } else { v }, vec3(0.10, 0.05, -1.0), vec3(1.0, 0.0, 0.10), 0.072, 1.0)), Fore::Top => Some(At::P(v, vec3(0.93, -0.05, -0.36), vec3(0.0, -1.0, 0.12), 0.066, 1.0)), _ => None } }
    /// Where the support hand is while nothing else is asked of it.
    pub fn support(&self, at: At) -> At { match at { At::Fore(x, y, z) => self.fist(vec3(x, y, z)).unwrap_or(at), a => a } }
    pub fn find(&self, r: Role) -> Option<(usize, &RigPart)> { self.parts.iter().enumerate().find_map(|(n, p)| p.as_ref().filter(|p| p.role == r).map(|p| (n, p))) } }

/// The moments of a magazine reload as shares of the time the simulation gives it (Arsenal and Audio use the same three): magazine out, magazine in, bolt home.
pub const MAG_OUT: f32 = 0.30;
pub const MAG_IN: f32 = 0.85;
pub const BOLT_HOME: f32 = 0.95;
/// The hand closes on the magazine; it lets the old one fall; it is at the pouch; the new one is in the hand; it stands under the well; the hand has the handle; the handle is right back.
const GRAB: f32 = 0.18; const LET_GO: f32 = 0.335; const STOWED: f32 = 0.45; const FRESH: f32 = 0.51; const UNDER: f32 = 0.73; const HOOK: f32 = 0.915; const RACKED: f32 = 0.938;

/// Left hand on a box magazine: fist from the left, fingers round the front. Palm surface at `v`.
fn on_mag(v: Vec3) -> At { At::P(v, vec3(0.20, 0.30, -0.93), vec3(1.0, -0.05, 0.22), 0.072, 0.75) }
/// Fingers hooked over a charging handle on the left, from behind and above.
fn on_handle(v: Vec3) -> At { At::P(v + vec3(-0.010, 0.0, 0.0), vec3(0.62, 0.12, -0.76), vec3(0.55, -0.50, 0.62), 0.115, 0.80) }
/// Way of the left hand through a magazine reload.
pub fn mag_reload(g: &GunRig) -> Option<[(f32, At); 14]> {
    let (_, m) = g.find(Role::Mag)?; let grip = m.hand?; let out = m.axis * m.travel; let fore = At::Fore(0.0, 0.0, 0.0); let pouch = At::C(-0.21, -0.33, -0.05);
    let bolt = g.find(Role::Charge).or(g.find(Role::Bolt)).filter(|(_, b)| b.hand.is_some_and(|h| h.x < 0.0)); let (h, back) = match bolt { Some((_, b)) => (b.hand?, b.axis * b.travel), None => (vec3(-0.045, 0.06, grip.z - 0.02), Vec3::ZERO) };
    Some([(0.0, fore), (0.04, fore), (GRAB - 0.02, on_mag(grip)), (GRAB + 0.02, on_mag(grip)), (MAG_OUT, on_mag(grip + out)), (STOWED, pouch), (FRESH, pouch), (UNDER, on_mag(grip + out)), (MAG_IN, on_mag(grip)), (MAG_IN + 0.012, on_mag(grip)), (HOOK, on_handle(h)), (RACKED, on_handle(h + back)), (BOLT_HOME, on_handle(h + back * 0.72 + vec3(-0.03, 0.0, 0.01))), (1.0, fore)])
}
/// Pump and bolt of a pump gun: back, a short stop, forward.
pub fn pump_at(t: f32) -> f32 { curve(&[(0.0, 0.0), (0.10, 0.0), (0.36, 1.0), (0.46, 1.0), (0.74, 0.0), (1.0, 0.0)], t) }
/// Fingers and thumb on a shell from below and left.
fn on_shell(v: Vec3) -> At { At::P(v, vec3(0.42, 0.30, -0.86), vec3(0.62, 0.72, 0.30), 0.125, 0.60) }
/// One shell, over and over: pushed in at 0 and at 1, fetched from the belt between.
pub fn shell_reload(g: &GunRig) -> Option<[(f32, At); 7]> { let (_, s) = g.find(Role::Shell)?; let v = s.hand?; let out = s.axis * (s.travel + 0.03); let belt = At::C(-0.15, -0.27, -0.12); Some([(0.0, on_shell(v)), (0.14, on_shell(v + out)), (0.42, belt), (SHELL_TAKEN + 0.04, belt), (0.80, on_shell(v + out)), (0.95, on_shell(v)), (1.0, on_shell(v))]) }
const SHELL_TAKEN: f32 = 0.50;
/// Left hand round the motor of a rocket, behind the warhead.
fn on_rocket(v: Vec3) -> At { At::P(v, vec3(0.10, 0.62, -0.78), vec3(1.0, 0.0, 0.12), 0.080, 0.85) }
const ROCKET_TAKEN: f32 = 0.34; const ROCKET_FRONT: f32 = 0.62;
/// The rocket comes from the back, goes to the front of the tube and is pushed in until it clicks (`MAG_IN`).
pub fn rocket_reload(g: &GunRig) -> Option<[(f32, At); 9]> { let (_, r) = g.find(Role::Rocket)?; let v = r.hand?; let out = r.axis * r.travel; let fore = At::Fore(0.0, 0.0, 0.0); let back = At::C(-0.26, -0.22, 0.06); Some([(0.0, fore), (0.06, fore), (0.26, back), (ROCKET_TAKEN + 0.04, back), (ROCKET_FRONT, on_rocket(v + out)), (ROCKET_FRONT + 0.04, on_rocket(v + out)), (MAG_IN, on_rocket(v)), (MAG_IN + 0.02, on_rocket(v)), (1.0, fore)]) }
/// How far a magazine that runs in the well has come out, 0..1, and how much it belongs to the well rather than to the hand.
fn in_well(t: f32) -> (f32, f32) { if t < GRAB + 0.02 || t >= MAG_IN { (0.0, 1.0) } else if t < MAG_OUT { let u = ease((t - GRAB - 0.02) / (MAG_OUT - GRAB - 0.02)); (u, 1.0 - smoothstep(0.55, 1.0, u)) } else if t > UNDER { let u = 1.0 - ease((t - UNDER) / (MAG_IN - UNDER)); (u, 1.0 - smoothstep(0.55, 1.0, u)) } else { (1.0, 0.0) } }

/// A magazine the hand has let go: which part of the gun, its pose, speed (m/s) and spin (rad/s), model space.
#[derive(Clone, Copy, Debug)]
pub struct Dropped { pub part: usize, pub xf: Mat4, pub vel: Vec3, pub spin: Vec3 }

/// What the moving parts do. Lives beside `Upper`, runs after the joints are final so that a magazine is exactly where the drawn hand is.
#[derive(Clone, Copy, Debug)]
pub struct Works { pub out: [PartPose; PARTS], since: f32, spin: f32, mag: (Vec3, Quat), last: (f32, Vec3), pub dropped: Option<Dropped>, /// a round is in the tube: a launcher that has fired shows an empty one
    pub loaded: bool }
impl Default for Works { fn default() -> Self { Works { out: [PartPose::REST; PARTS], since: 9.0, spin: 0.0, mag: (Vec3::ZERO, Quat::IDENTITY), last: (0.0, Vec3::ZERO), dropped: None, loaded: true } } }
impl Works {
    pub fn fired(&mut self) { self.since = 0.0 }
    /// Is any part away from its place in the whole gun? (A shell belongs to the hand, not to the gun at rest.)
    pub fn apart(&self, g: &GunRig) -> bool { g.parts.iter().zip(&self.out).any(|(p, o)| p.as_ref().is_some_and(|p| if o.shown { !o.xf.abs_diff_eq(Mat4::IDENTITY, 1e-4) } else { p.role != Role::Shell })) }
    /// `gun`, `hand`: the weapon and the left hand as drawn. `spin` 0..1: how fast barrels turn.
    pub fn run(&mut self, g: &GunRig, i: &AnimInput, gun: &Mat4, hand: &Mat4, spin: f32, dt: f32) {
        self.since += dt; self.spin = (self.spin + spin * dt * 75.0) % std::f32::consts::TAU; let t = i.action_t; let mag_reload = i.action == ActionKind::Reload;
        // back at once, home in 50 ms: seen as one blurred step at full rate, and always closed again before the next round
        let shot = curve(&[(0.0, 0.0), (0.012, 1.0), (0.026, 1.0), (0.062, 0.0)], self.since);
        let rack = if mag_reload { if t < HOOK { 0.0 } else if t < RACKED { ease((t - HOOK) / (RACKED - HOOK)) } else { 1.0 - smoothstep(RACKED + 0.004, BOLT_HOME, t) } } else { 0.0 };
        let pumped = g.find(Role::Pump).is_some(); let cycle = if i.action == ActionKind::PumpCycle { pump_at(t) } else { 0.0 }; let rack = if g.find(Role::Mag).is_some() { rack } else { 0.0 };
        // a thing the hand carries: its place at rest moved along with the hand
        let carried = |p: &RigPart, grip: At| { let (hp, hq) = grip_frame(grip); let k = gun.inverse() * *hand; let (kp, kq) = (k.w_axis.truncate(), Quat::from_mat4(&k).normalize()); let q = (kq * hq.conjugate()).normalize(); let _ = p; (kp - q * hp, q) };
        for (n, p) in g.parts.iter().enumerate() { let Some(p) = p else { self.out[n] = PartPose::REST; continue }; let slide = |k: f32| PartPose { xf: Mat4::from_translation(p.axis * (p.travel * k)), shown: true };
            let about = |a: f32| PartPose { xf: Mat4::from_translation(p.pivot) * Mat4::from_axis_angle(p.axis.normalize_or(Vec3::NEG_Z), a) * Mat4::from_translation(-p.pivot), shown: true };
            self.out[n] = match p.role {
                Role::Bolt if pumped => slide(cycle), Role::Pump => slide(cycle), Role::Bolt => slide(shot.max(rack)), Role::Charge => slide(rack), Role::Barrels => about(self.spin),
                Role::Trigger => about(p.travel * (1.0 - smoothstep(0.03, 0.11, self.since))),
                Role::Mag => { let away = mag_reload && t > GRAB && t < MAG_IN; let (u, w) = in_well(t);
                    if away { let run = p.axis * (p.travel * u); let held = carried(p, on_mag(p.hand.unwrap_or(p.pivot)));
                        self.mag = (held.0.lerp(run, w), nlerp(held.1, Quat::IDENTITY, w)) }
                    // broken off: a magazine that is still at the well slides home, one that was further away is simply back
                    else { let near = self.mag.0.length() < 0.20; let k = if near && !mag_reload { (-22.0 * dt).exp() } else { 0.0 }; self.mag = (self.mag.0 * k, nlerp(Quat::IDENTITY, self.mag.1, k)) }
                    let xf = Mat4::from_rotation_translation(self.mag.1, self.mag.0); let m = *gun * xf; let at = m.w_axis.truncate(); if away && t >= LET_GO && t < FRESH && self.last.0 < LET_GO && self.last.0 > GRAB { let vel = ((at - self.last.1) / dt.max(1e-3)).clamp_length_max(2.5); self.dropped = Some(Dropped { part: n, xf: m, vel, spin: m.transform_vector3(Vec3::X) * -2.5 }) }
                    self.last = (if mag_reload { t } else { 0.0 }, at); PartPose { xf, shown: !(away && (LET_GO..FRESH).contains(&t)) } }
                Role::Rocket => { let load = i.action == ActionKind::Reload; if load && t > ROCKET_TAKEN && t < MAG_IN { let u = 1.0 - ease((t - ROCKET_FRONT - 0.04) / (MAG_IN - ROCKET_FRONT - 0.04)); let w = if t > ROCKET_FRONT + 0.04 { 1.0 - smoothstep(0.75, 1.0, u) } else { 0.0 }; let h = carried(p, on_rocket(p.hand.unwrap_or(p.pivot))); PartPose { xf: Mat4::from_rotation_translation(nlerp(h.1, Quat::IDENTITY, w), h.0.lerp(p.axis * (p.travel * u), w)), shown: true } }
                    else { PartPose { xf: Mat4::IDENTITY, shown: if load { t >= MAG_IN } else { self.loaded } } } }
                Role::Shell => { if i.action == ActionKind::ReloadShell && t > SHELL_TAKEN && t < 0.95 { let h = carried(p, on_shell(p.hand.unwrap_or(p.pivot))); PartPose { xf: Mat4::from_rotation_translation(h.1, h.0), shown: true } } else { PartPose { xf: Mat4::IDENTITY, shown: false } } }
                _ => PartPose::REST } }
    }
}
/// Wrist (position, rotation) of a left hand that holds the gun at `at`, in gun space.
pub fn grip_frame(at: At) -> (Vec3, Quat) { let b = binds(); match at { At::P(v, h, n, reach, _) => { let q = hand_rot(L, h, n); (v - q * (b.h0[L] * reach + b.p0[L] * 0.024), q) } _ => (Vec3::ZERO, Quat::IDENTITY) } }

/// The left hand of a rifle takes hold a little nearer than the middle of the handguard: turned sideways behind the gun his arm would not reach it, and the hand would slide along the gun with every stride.
pub fn within_reach(h: Hold, at: Vec3) -> Vec3 { let (near, last) = match h { Hold::Rifle => (0.04, -0.16), Hold::Sniper => (0.06, -0.16), Hold::Smg => (0.06, -0.14), _ => return at }; vec3(at.x, at.y, (at.z + near).min(at.z.max(last))) }

/// The pad of the finger lies on the front of the trigger, below its pivot.
/// Where the trigger turns on a gun whose mesh has none of its own.
pub const TRIGGER_USUAL: Vec3 = vec3(0.0, 0.048, -0.075);
pub const TRIGGER_FACE: Vec3 = vec3(-0.004, -0.030, -0.012);
/// Bends of the two joints of the right index finger that bring its pad closest to `t` (hand space).
/// Bends of the finger's two joints with which its tip comes nearest to `t` (hand space), and how far the whole finger is spread towards the thumb.
pub fn finger_on(t: Vec3) -> [f32; 3] {
    let x = binds().curl[R].0; let a = bp(J::IndexR) - bp(J::HandR); let l = bp(J::Index2R) - bp(J::IndexR); let tip = l.normalize() * 0.032; let mut best = (9.0f32, [0.0; 3]);
    for w in 0..=8 { let w = w as f32 * 0.05; for n in 0..=16 { let u = n as f32 * 0.075; let q = finger_turn(u, w); for m in 0..=16 { let v = 0.10 + m as f32 * 0.09; let p = a + q * (l + Quat::from_axis_angle(x, v) * tip); let e = p.distance(t) + (v - 0.8).abs() * 0.002 + w * 0.004; if e < best.0 { best = (e, [u, v, w]) } } } }
    best.1
}
/// First joint of the index finger in hand space: bent by `u`, spread towards the thumb by `w`.
pub fn finger_turn(u: f32, w: f32) -> Quat { let x = binds().curl[R].0; let l = (bp(J::Index2R) - bp(J::IndexR)).normalize(); Quat::from_axis_angle(x.cross(l).normalize() * finger_up(), w) * Quat::from_axis_angle(x, u) }
/// +1 or -1: the turn about the palm's normal that brings the finger towards the thumb.
fn finger_up() -> f32 { let x = binds().curl[R].0; let l = (bp(J::Index2R) - bp(J::IndexR)).normalize(); let n = x.cross(l).normalize(); if n.cross(l).dot(bp(J::ThumbR) - bp(J::HandR)) >= 0.0 { 1.0 } else { -1.0 } }
/// How much higher than on a plain pistol grip the hand of a long gun takes hold, so that the finger reaches a trigger that sits high; more than 2 cm and the hand would be in the receiver.
pub fn grip_rise(d: &HoldDef, g: Option<&GunRig>) -> f32 { match g.and_then(|g| g.find(Role::Trigger)) { Some((_, t)) if d.two_run && d.seat == 0.0 => (t.pivot.y + TRIGGER_FACE.y - 0.009).clamp(0.0, 0.020), _ => d.seat } }
