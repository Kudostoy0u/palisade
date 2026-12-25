//! The two guns of the plane, one in each root of the lower wing. Pure state: heat instead of ammunition, a wind-up everybody hears, left and right in turn. plane.rs does the shooting.
use pal_core::{math::*, *};
use pal_sim::DT;

/// All numbers a balance pass may touch.
pub mod num {
    /// shots per second of both together; seconds from the trigger to the first shot, and until they stand still
    pub const RATE: f32 = 10.0; pub const WIND: f32 = 0.4; pub const STOP: f32 = 0.6;
    /// seconds of fire until too hot, seconds to cool from there; hot guns wait until the heat is down to this share
    pub const HOT: f32 = 3.0; pub const COOL: f32 = 4.0; pub const AGAIN: f32 = 0.35;
    /// both meet this far ahead; no shot goes farther than RANGE, m; spread, radians
    pub const MEET: f32 = 120.0; pub const RANGE: f32 = 260.0; pub const SPREAD: f32 = 0.007;
    /// damage of one shot to a person, to a vehicle, to a build or thing
    pub const DAMAGE: (f32, f32, f32) = (14.0, 26.0, 34.0);
}
use num::*;
/// Muzzles in model space, left and right: outside the propeller, whose tips turn 1.15 m round (0, 1.52).
pub const MUZZLES: [Vec3; 2] = [vec3(-1.34, 1.22, -2.82), vec3(1.34, 1.22, -2.82)];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Guns { /// the pilot holds the trigger
    pub want: bool, /// 0..1 how fast they turn; they fire at 1
    pub spin: f32, /// 0..1, and too hot to fire
    pub heat: f32, pub hot: bool, wait: f32, /// the next shot comes from the left one
    pub left: bool, /// all shots so far, for the spread
    pub shots: u32 }
/// What the guns did in a tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Did { pub wound: Option<bool>, /// a shot: from the left gun?
    pub shot: Option<bool> }
impl Guns {
    pub fn tick(&mut self, may: bool) -> Did {
        let on = self.want && may && !self.hot; let was = self.spin; self.spin = saturate(self.spin + if on { DT / WIND } else { -DT / STOP }); let mut d = Did::default();
        if on && was == 0.0 { d.wound = Some(true) } else if !on && was > 0.0 && self.spin == 0.0 { d.wound = Some(false) }
        self.wait = (self.wait - DT).max(-DT); if on && self.spin >= 1.0 { self.heat = (self.heat + DT / HOT).min(1.0); if self.wait <= 0.0 { self.wait += 1.0 / RATE; self.left = !self.left; self.shots = self.shots.wrapping_add(1); d.shot = Some(self.left) } if self.heat >= 1.0 { self.hot = true } }
        else { self.heat = (self.heat - DT / COOL).max(0.0); if self.heat <= AGAIN { self.hot = false } } d
    }
}
/// Direction of a shot from `muzzle`: towards the point both guns meet at, a little beside it. The same shot number always strays the same way.
pub fn aim(at: Vec3, nose: Vec3, muzzle: Vec3, shot: u32, id: u32) -> Vec3 {
    let d = (at + nose * MEET - muzzle).normalize_or(nose); let r = d.cross(Vec3::Y).normalize_or(Vec3::X); let u = r.cross(d); let a = hash2(shot as i32, id as i32, 17) * std::f32::consts::TAU; let k = hash2(shot as i32, id as i32, 18).sqrt() * SPREAD; (d + (r * a.cos() + u * a.sin()) * k).normalize()
}
