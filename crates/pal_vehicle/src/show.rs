//! A pilot who flies points one after another through the same keys and view angles as a player: for films and tests, later the base of flying bots. No luck, no time.
use crate::fly::{num as f, *};
use pal_core::{math::*, *};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leg { /// full throttle, straight on, until this high above the start
    Climb(f32), /// fly to this point (`y` = height to fly at); done within so many metres
    To(Vec3, f32), /// one loop
    Loop, /// one roll, -1 left, 1 right
    Roll(i8), /// dive at this point and fire from so far away; pulls up at 45 m
    Strafe(Vec3, f32), /// come down on this point heading that way, and stop
    Land(Vec3, f32) }
#[derive(Clone, Debug)]
pub struct Show { pub legs: Vec<Leg>, pub at: usize, t: u32, start: f32, over: bool }
impl Show {
    pub fn new(legs: Vec<Leg>) -> Show { Show { legs, at: 0, t: 0, start: f32::NAN, over: false } }
    pub fn done(&self) -> bool { self.at >= self.legs.len() }
    /// Take-off along `yaw` from `p`, round over the field at 9 m, a loop beside it, and back onto the strip.
    pub fn first(p: Vec3, yaw: f32) -> Show {
        let (d, r) = (yaw_dir(yaw), yaw_right(yaw)); let q = |ahead: f32, side: f32, up: f32| p + d * ahead + r * side + Vec3::Y * up;
        Show::new(vec![Leg::Climb(9.0), Leg::To(q(230.0, -20.0, 14.0), 25.0), Leg::To(q(240.0, -110.0, 11.0), 25.0), Leg::To(q(120.0, -120.0, 9.0), 22.0), Leg::To(q(10.0, -60.0, 10.0), 22.0), Leg::To(q(20.0, 25.0, 14.0), 25.0), Leg::To(q(150.0, 30.0, 45.0), 25.0), Leg::Loop,
            Leg::To(q(330.0, 40.0, 50.0), 35.0), Leg::To(q(300.0, 160.0, 45.0), 35.0), Leg::To(q(0.0, 170.0, 40.0), 35.0), Leg::To(q(-260.0, 120.0, 34.0), 35.0), Leg::To(q(-260.0, 0.0, 28.0), 35.0), Leg::Land(q(10.0, 0.0, 0.0), yaw)])
    }
    /// What the player would press now. `a` is the plane he sits in.
    pub fn input(&mut self, a: &Air) -> InputFrame {
        let (ny, np) = dir_to_yaw_pitch(a.nose()); let mut i = InputFrame { yaw: ny, pitch: 0.0, ..Default::default() }; let gas = |v: f32, want: f32| if v < want - 0.5 { 1.0 } else if v > want + 0.5 { -1.0 } else { 0.0 }; if self.start.is_nan() { self.start = a.pos.y }
        let Some(leg) = self.legs.get(self.at).copied() else { if a.mode == Mode::Ground { i.mv.y = -1.0 } return i }; self.t += 1; let toward = |p: Vec3| dir_to_yaw_pitch(p - a.pos); let next;
        match leg {
            Leg::Climb(h) => { i.mv.y = 1.0; i.pitch = 0.2; next = a.pos.y > self.start + h }
            Leg::To(p, near) => { let (y, _) = toward(p); i.yaw = y; i.pitch = ((p.y - a.pos.y) * 0.035).clamp(-0.45, 0.42); i.mv.y = gas(a.speed, 31.0); let d = p - a.pos; next = vec2(d.x, d.z).length() < near }
            Leg::Loop => { i.mv.y = 1.0; if a.trick != Trick::Loop && self.t < 20 && a.speed < 30.0 { i.sprint = true } if a.up().y < -0.5 { self.over = true } i.jump = !(self.over && a.up().y > 0.9 && np > -0.35); next = !i.jump || self.t > 900 }
            Leg::Roll(s) => { i.mv.y = 1.0; i.mv.x = if self.t < 4 || (8..12).contains(&self.t) { s as f32 } else { 0.0 }; next = self.t > f::ROLL as u32 + 14 }
            Leg::Strafe(p, from) => { let (y, h) = toward(p - a.up() * 1.5); let d = p.distance(a.pos); // the guns look along the nose from 1.5 m up
                i.yaw = y; i.pitch = h; i.mv.y = gas(a.speed, 33.0); i.fire = d < from; next = d < 45.0 }
            Leg::Land(p, yaw) => { let d = p - a.pos; let ahead = d.dot(yaw_dir(yaw)); let side = d.dot(yaw_right(yaw)); i.yaw = yaw - (side * 0.02).clamp(-0.5, 0.5); let glide = p.y + (ahead * 0.105).max(0.0); i.pitch = (-0.10 + (glide - a.pos.y) * 0.05).clamp(-0.32, 0.15);
                i.mv.y = if a.mode == Mode::Ground || ahead < 35.0 { -1.0 } else { gas(a.speed, 24.0) }; next = a.mode == Mode::Ground && a.speed == 0.0 }
        }
        if next { self.at += 1; self.t = 0; self.over = false } i
    }
}
