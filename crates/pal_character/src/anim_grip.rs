//! How the left hand closes round the fore-end of each gun: fitted to the real mesh, so that palm and finger pads touch it and no finger goes through it.
//! `anim_grip_tests.rs` measures all five fingers on every gun with a two-handed hold, and its ignored test `fit_the_grips` prints new rows for the table.
use super::anim_math::*;
use pal_core::*;
/// `palm`: from the middle of the fore-end to the skin of the palm (m); of a fist, how far it stays back from its grip. `roll`: the whole hand turned about the barrel, `yaw`: in its own plane, fingers more across the gun (rad). `fingers`: bend at the knuckle and at the middle joint. `thumb`: bend towards the palm, and spread away from the fingers. `ahead`: how much nearer to the muzzle than the place where the arm rests easily (m).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fit { pub palm: f32, pub roll: f32, pub yaw: f32, pub fingers: [f32; 2], pub thumb: [f32; 2], pub ahead: f32, /// how much further ahead a gun with a long stock is held in the sights, so that its butt stands in front of the shoulder (m)
    pub butt: f32 }
impl Fit {
    pub const fn row(v: [f32; 7]) -> Fit { Fit { palm: v[0], roll: v[1], yaw: v[2], fingers: [v[3], v[4]], thumb: [v[5], v[6]], ahead: 0.0, butt: 0.0 } }
    pub const fn ahead(self, m: f32) -> Fit { Fit { ahead: m, ..self } }
    pub const fn butt(self, m: f32) -> Fit { Fit { butt: m, ..self } }
    /// Where knuckles and palm point, in gun space: under a fore-end, and any other hand turned the same way.
    pub fn hand(&self) -> (Vec3, Vec3) { self.turn(vec3(0.50, 0.24, -0.83), vec3(0.30, 0.93, 0.22)) }
    pub fn turn(&self, h: Vec3, n: Vec3) -> (Vec3, Vec3) { let q = rz(self.roll); (q * (Quat::from_axis_angle(n.normalize(), self.yaw) * h), q * n) }
    /// The same closing as one number, for whoever poses the hand without its fingers.
    pub fn curl(&self) -> f32 { ((self.fingers[0] - 0.06) / 1.15).clamp(0.0, 1.0) }
    /// Rotations of knuckles, middle joints and thumb, each against its parent.
    pub fn joints(&self) -> [Quat; 3] { let b = binds(); let (x, t) = b.curl[L]; let a = Quat::from_axis_angle; [a(x, self.fingers[0]), a(x, self.fingers[1]), a(b.p0[L], self.thumb[1]) * a(t, self.thumb[0])] }
}
/// One row per gun, found by `fit_the_grips`. A gun that is not here takes the first row: an open hand that clears any handguard.
pub const FITS: &[(&str, Fit)] = &[
    ("", Fit::row([0.040, 0.0, 0.0, 0.50, 0.60, 0.0, 0.0])),
    ("gear/ar", Fit::row([0.026, 0.03, -0.57, 0.94, 0.45, -0.32, 0.47]).ahead(0.054)),
    ("gear/pump", Fit::row([0.027, 0.37, -0.58, 0.89, 0.45, 0.05, 0.58]).ahead(0.018).butt(0.120)),
    ("gear/tac", Fit::row([0.017, 0.04, -0.62, 0.78, 0.45, -0.12, 0.87]).butt(0.060)),
    ("gear/smg", Fit::row([0.026, -0.07, -0.64, 0.91, 0.47, 0.09, 0.87]).butt(0.050)),
    ("gear/sniper", Fit::row([0.032, -0.45, -0.46, 0.66, 0.88, -0.00, 0.58]).butt(0.060)),
    ("gear/battle_rifle", Fit::row([0.026, -0.25, -0.61, 1.17, 0.45, -0.05, 0.89]).ahead(0.043)),
    ("gear/heavy_shotgun", Fit::row([0.023, 0.15, -0.76, 1.04, 0.14, -0.09, 0.90]).butt(0.060)),
    ("gear/compact_smg", Fit::row([0.022, -0.34, -0.23, 0.92, 0.91, 0.16, 0.33])),
    ("gear/combat_shotgun", Fit::row([0.025, -0.12, -0.58, 1.01, 0.54, -0.10, 0.75])),
    ("gear/light_machine_gun", Fit::row([0.026, -0.10, -0.64, 0.96, 0.47, -0.02, 0.90])),
    ("gear/burst_rifle", Fit::row([0.037, -0.55, -0.41, 1.34, 0.45, -0.19, 0.72])),
    ("gear/heavy_sniper", Fit::row([0.029, -0.55, -0.32, 1.15, 0.64, 0.11, 0.63]).ahead(0.067).butt(0.080)),
    ("gear/grappler", Fit::row([0.041, -0.38, -0.37, 0.78, 0.76, -0.47, 0.47])),
    ("gear/marksman_rifle", Fit::row([0.027, -0.25, -0.56, 1.22, 0.28, 0.00, 0.79]).butt(0.060)),
    // fists: round an upright grip, in a carrying handle
    ("gear/launcher", Fit::row([-0.004, 0.13, 0.27, 0.91, 1.01, -0.31, -0.33])),
    ("gear/minigun", Fit::row([-0.005, -0.20, 0.20, 0.94, 0.42, 0.05, 0.50])), // a fist from above round the carrying handle
    ("gear/bullpup_rifle", Fit::row([-0.004, 0.11, 0.40, 1.10, 0.96, -0.23, 0.08])),
];
/// Number of a gun's row.
pub fn fit_of(mesh: &str) -> u8 { FITS.iter().position(|f| f.0 == mesh).unwrap_or(0) as u8 }
