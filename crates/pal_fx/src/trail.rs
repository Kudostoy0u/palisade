//! What a diver and a glider leave in the air: a cosmetic choice from the Locker. Seen from behind for half a minute, so every trail keeps to the two sides,
//! clear of the crosshair and the landing spot, and ends before it reaches the camera.
use crate::*;
use pal_core::math::smoothstep;

/// The order is data: a profile stores the index. New ones go to the end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trail { /// broken coral dashes, all blown one way
    CoralDashes, /// crimson seeds that tumble and hang
    CrimsonSeeds, /// short brass sparks
    BrassSparks, /// white streaks from the wing tips
    WhiteStreaks }
impl Trail {
    pub const ALL: [Trail; 4] = [Trail::CoralDashes, Trail::CrimsonSeeds, Trail::BrassSparks, Trail::WhiteStreaks];
    pub fn from_index(i: usize) -> Option<Trail> { Trail::ALL.get(i).copied() }
}
/// Somebody in the air. Send it every picture while he falls (`glide` = false) or glides; a trail that is not sent any more fades by itself.
#[derive(Clone, Copy, Debug)]
pub struct Flyer { pub actor: ActorId, /// feet, as drawn
    pub pos: Vec3, pub vel: Vec3, pub yaw: f32, pub glide: bool, pub trail: Trail, /// ends of the canvas in the world, left and right; `None` = those of the stock glider
    pub tips: Option<[Vec3; 2]> }
pub(crate) struct Flying { f: Flyer, seen: bool, acc: f32, side: bool }
const MAX_FLYERS: usize = 64;
/// Nobody makes out a trail farther away than this.
const REACH: f32 = 220.0;

impl Fx {
    pub fn flyer(&mut self, f: &Flyer) {
        if !(ok(f.pos) && ok(f.vel) && f.yaw.is_finite()) { return }
        if let Some(o) = self.flyers.iter_mut().find(|o| o.f.actor == f.actor) { o.f = *f; o.seen = true } else if self.flyers.len() < MAX_FLYERS { self.flyers.push(Flying { f: *f, seen: true, acc: 0.0, side: false }) }
    }
    pub(crate) fn step_flyers(&mut self, dt: f32) {
        let mut fl = std::mem::take(&mut self.flyers); fl.retain_mut(|o| std::mem::take(&mut o.seen)); if dt <= 0.0 { fl.iter_mut().for_each(|o| o.seen = true); self.flyers = fl; return }
        for o in &mut fl { self.fly(o, dt) } self.flyers = fl;
    }
    fn fly(&mut self, o: &mut Flying, dt: f32) {
        let f = o.f; let d = self.dist(f.pos); let speed = f.vel.length(); if d > REACH || speed < 5.0 { return }
        let right = math::yaw_right(f.yaw); let (wide, high) = if f.glide { (1.6, 2.4) } else { (0.85, 0.7) };
        let from = |s: f32| match f.tips { Some(t) if f.glide && ok(t[0]) && ok(t[1]) => t[(s > 0.0) as usize], _ => f.pos + Vec3::Y * high + right * s * wide };
        if f.trail == Trail::WhiteStreaks {
            for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() { self.lay_wide(0x7A11_0000_0000 + f.actor as u64 * 2 + i as u64, from(s), smoothstep(5.0, 11.0, speed)) } return
        }
        // close by a full trail, far away a short and thin one: fifty people jump at the same time
        let near = 1.0 - smoothstep(25.0, 90.0, d); let rate = match f.trail { Trail::CoralDashes => 26.0, Trail::CrimsonSeeds => 46.0, _ => 70.0 } * (0.2 + 0.8 * near);
        o.acc = (o.acc + rate * dt).min(4.0);
        // everything flies along for a while and falls back slowly. It is gone before it has come 5.5 m back, where the own camera is
        let keep = 0.6; let back = speed * (1.0 - keep); let life = (5.5 / back).clamp(0.25, 1.1) * (0.45 + 0.55 * near); let big = (d / 30.0).clamp(1.0, 3.0); let dir = f.vel / speed;
        while o.acc >= 1.0 {
            o.acc -= 1.0; o.side = !o.side; let s = if o.side { 1.0 } else { -1.0 }; let j = self.sph() * 0.16; let at = from(s) + j - f.vel * dt * self.r(0.0, 1.0); let out = right * s * self.r(0.1, 0.5);
            let q = match f.trail {
                Trail::CoralDashes => { // every dash lies the same way, whatever he does: the wind of one long flag
                    let lie = (-dir * 0.8 + right * 0.45 + Vec3::Y * 0.3).normalize_or(-dir); let l = self.r(0.3, 0.5) * big; let k = self.r(0.92, 1.06); let z = self.r(0.07, 0.1) * big;
                    Spawn { vel: f.vel * keep + out, size: (z, z * 0.7), life: life * self.r(0.8, 1.0), col: (hex(CORAL_AIR, 1.0) * k, hex(CORAL, 1.05) * k), sprite: spr::FABRIC, stretch: Stretch::Fixed(lie * l), lit: 0.35, fade: (0.06, 0.6), ..Default::default() }
                }
                Trail::CrimsonSeeds => {
                    let z = self.r(0.13, 0.22) * big; let c = hex(*self.rng.pick(&[0xC4152Fu32, 0xC4152F, 0xE02742, 0x8E1029]), 1.1); let v = f.vel * keep + out + self.sph() * 0.8;
                    Spawn { vel: v, size: (z, z * 0.85), life: life * self.r(0.75, 1.0), col: (c, c), sprite: spr::LEAF_B, rot: self.r(0.0, 6.28), spin: self.r(-7.0, 7.0), lit: 0.6, swirl: 1.4, fade: (0.06, 0.7), ..Default::default() }
                }
                _ => {
                    let j = self.sph() * 1.6; let inwards = (-j.dot(right) * s).max(0.0); // none flies in front of the crosshair
                    let v = f.vel * keep + out * 2.0 + j + right * s * inwards * 2.0 - dir * self.r(0.0, 2.5); let z = self.r(0.11, 0.17) * big; let l = self.r(0.45, 0.85) * big; let u = (v - f.vel).normalize_or(-dir);
                    Spawn { vel: v, size: (z, z * 0.4), life: life * self.r(0.45, 0.95), col: (hex(0xFFAE12, 1.9), hex(0xE0660E, 1.3)), sprite: spr::GLOW, stretch: Stretch::Fixed(u * l), additive: 0.0, accel: -3.0, fade: (0.0, 0.45), ..Default::default() }
                }
            };
            self.pool.add(&Spawn { pos: at, soft: 0.0, prio: Prio::Ambient, ..q });
        }
    }
}
