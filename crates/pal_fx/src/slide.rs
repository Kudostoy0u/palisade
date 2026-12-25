//! The sprint slide on the ground: what the front heel and the dragging hand throw up, and the groove they leave where the ground takes a print. Low and to the back, so that it never stands between
//! the player and what he aims at.
use crate::{events::{ground_dust, hitting}, sim::*, *};
use pal_core::math::smoothstep;

/// Off switch for everything in this file.
pub const SLIDE_DUST: bool = true;
/// Somebody on his hips. Send it every picture while he slides, for every player.
#[derive(Clone, Copy, Debug)]
pub struct Slide { pub actor: ActorId, /// where the front heel meets the ground, on the ground; `None` = in the air
    pub heel: Option<Vec3>, /// the same for the dragging hand
    pub hand: Option<Vec3>, pub vel: Vec3, /// of the ground under him
    pub nrm: Vec3, pub surface: Surface }
pub(crate) struct Sliding { s: Slide, seen: bool, last: [Option<Vec3>; 2], since: f32, acc: [f32; 4] }
const MAX_SLIDES: usize = 16;
/// Speed where the dust begins (nobody walks as fast) and where there is all of it, m/s.
const FROM: f32 = 3.0; const FULL: f32 = 8.5;

fn due(acc: &mut f32, n: f32) -> usize { *acc = (*acc + n.max(0.0)).min(12.0); let k = *acc as usize; *acc -= k as f32; k }

impl Fx {
    pub fn slide(&mut self, s: &Slide) {
        if !SLIDE_DUST || !(ok(s.vel) && ok(s.nrm)) { return } let s = Slide { heel: s.heel.filter(|p| ok(*p)), hand: s.hand.filter(|p| ok(*p)), ..*s };
        if let Some(o) = self.slides.iter_mut().find(|o| o.s.actor == s.actor) { o.s = s; o.seen = true } else if self.slides.len() < MAX_SLIDES { self.slides.push(Sliding { s, seen: true, last: [None; 2], since: 0.0, acc: [0.0; 4] }) }
    }
    pub(crate) fn step_slides(&mut self, dt: f32) {
        if self.slides.is_empty() || dt <= 0.0 { return } let mut all = std::mem::take(&mut self.slides); all.retain_mut(|o| std::mem::take(&mut o.seen)); for o in &mut all { self.drag(o, dt) } self.slides = all;
    }
    fn drag(&mut self, o: &mut Sliding, dt: f32) {
        use Surface as S; let s = o.s; let up = Vec3::Y; let level = vec3(s.vel.x, 0.0, s.vel.z); let sp = level.length(); let k = smoothstep(FROM, FULL, sp); let dir = level.normalize_or_zero(); let side = vec3(-dir.z, 0.0, dir.x);
        // downhill the ground falls away under anything thrown level: it would hang at the height of his own camera, which stands close behind him there
        let along = { let n = s.nrm.normalize_or(up); (dir - n * dir.dot(n)).normalize_or(dir) };
        let nrm = s.nrm.normalize_or(up); let soft = matches!(s.surface, S::Sand | S::Snow | S::Dirt); let green = matches!(s.surface, S::Grass | S::Foliage); let wet = s.surface == S::Water; let dust = match s.surface { S::Sand => hex(0xC79F62, 1.0), S::Snow => hex(0xB4CAE6, 1.0), S::Grass | S::Foliage => hex(0x9C8453, 1.0), x => ground_dust(x) }; let bits = hitting(s.surface);
        for (i, at) in [s.heel, s.hand].into_iter().enumerate() {
            let was = std::mem::replace(&mut o.last[i], at); let Some(p) = at else { continue }; if k < 0.01 { continue } let d = self.dist(p); if d > 110.0 { continue }
            let from = was.filter(|q| q.distance(p) < 1.5).unwrap_or(p); let part = if i == 0 { 1.0 } else { 0.38 }; let far = 1.0 - smoothstep(30.0, 110.0, d) * 0.75; /* 0 = the lens is right behind him: then the cloud is small, thin and soon gone */ let room = smoothstep(1.4, 4.2, d); /* so near is only the player's own camera: of the cloud behind him nothing stands between it and him; seen by others it is as big as ever */ let lens = if d < 5.5 { (d + 0.3).max(2.6) } else { 0.0 }; let steep = 1.0 - smoothstep(0.90, 0.97, s.nrm.normalize_or(up).y); let big = if i == 0 { 1.0 } else { 0.6 };
            // the cloud: most on loose ground, on asphalt only what lies on it
            let much = if soft { 1.0 } else if green { 0.5 } else if wet { 0.0 } else { 0.5 }; let n = due(&mut o.acc[i], dt * 74.0 * much * k * part * far);
            for _ in 0..n { let u = self.r(0.0, 1.0); let q = from.lerp(p, u) + up * 0.05; let out = self.r(-1.0, 1.0); let q = q + side * out.signum() * 0.32 * (1.0 - room); let v = along * sp * self.r(0.12, 0.42) + side * out * 1.9 + up * self.r(0.2, 1.1) * (0.5 + 0.5 * out.abs()) * (0.4 + 0.6 * room) * (1.0 - 0.7 * steep * (d < 5.5) as u8 as f32); let z = self.r(0.5, 0.95) * big * (0.6 + 0.4 * k) * (0.5 + 0.5 * room); let l = self.r(0.45, 0.9) * (0.5 + 0.5 * room); let c = Spawn { sprite: spr::DUST, lens, accel: -0.35, ..self.dust_of(q, v, (0.24 * big, z), l, dust, (if soft { 0.74 } else if green { 0.55 } else { 0.48 }) * (0.28 + 0.72 * room)) }; self.pool.add(&c) }
            // what flies out of it: blades of grass, crumbs of earth, clumps of snow, or water
            let many = if wet { 60.0 } else if green { 78.0 } else if soft { 52.0 } else { 0.0 }; let n = if d < 55.0 { due(&mut o.acc[2 + i], dt * many * k * part * far) } else { 0 };
            for _ in 0..n { let u = self.r(0.0, 1.0); let q = from.lerp(p, u) + up * 0.06; let v = along * sp * self.r(0.05, 0.5) + side * self.r(-2.0, 2.0) + up * self.r(1.0, 2.8);
                if wet { let z = self.r(0.03, 0.07); let w = hex(0xEAF6F6, 1.1); let c = Spawn { pos: q, vel: v * 1.3, size: (z, z * 0.7), life: 0.6, col: (w, w), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -10.0, stretch: Stretch::Vel(0.035, z, z * 4.0), hit: Hit::Die, ..Default::default() }; self.pool.add(&c) }
                else if !bits.chips.is_empty() { let sprite = *self.rng.pick(bits.chips); let z = bits.chip_size * self.r(0.7, 1.3); self.chip(sprite, q, v, z, 0.6, bits.chip_col) } }
            // the groove: soft dabs that overlap, so that no end of a piece is seen; darker than the ground everywhere, uneven in width, strength and age. The sprites are white: these are the colours themselves
            let (dark, col) = match s.surface { S::Snow => (0.52, vec3(0.36, 0.45, 0.60)), S::Sand => (0.52, vec3(0.34, 0.25, 0.15)), S::Dirt => (0.58, vec3(0.19, 0.14, 0.095)), S::Grass => (0.52, vec3(0.16, 0.125, 0.08)), _ => continue };
            if i == 1 || d > 50.0 { continue } let path = p - from; let len = path.length(); let gap = 0.23; let to = path.normalize_or_zero(); let mut t = gap - o.since;
            while t <= len { let aside = side * self.r(-0.06, 0.06); let turn = self.r(0.0, std::f32::consts::TAU); let size = self.r(0.34, 0.60); let a = dark * (0.5 + 0.5 * k) * self.r(0.45, 1.0); let life = self.r(4.5, 7.5); let sprite = *self.rng.pick(&[spr::GLOW, spr::SMOKE_B, spr::SMOKE_D]);
                self.decals.mark(from + to * t + aside, nrm, size, turn, sprite, col.extend(a), life); t += gap } o.since = (len - (t - gap)).clamp(0.0, gap);
        }
    }
    /// Steam over a hot cup: one thin pale wisp from the middle of its rim that rises a hand's width, widens and is gone. Call it about five times a second while the cup is held. Nothing beyond 25 m.
    pub fn steam(&mut self, at: Vec3) {
        if !ok(at) { return } let far = 1.0 - smoothstep(17.0, 25.0, self.dist(at)); if far <= 0.0 { return } let c = hex(0xF4F2EC, 1.0); let l = self.r(1.0, 1.5); let v = vec3(self.r(-0.02, 0.02), self.r(0.17, 0.23), self.r(-0.02, 0.02)); let o = vec3(self.r(-0.012, 0.012), 0.01, self.r(-0.012, 0.012));
        let q = Spawn { sprite: spr::WISP, wind: 0.12, drag: 0.25, accel: 0.0, swirl: 0.05, fade: (0.25, 0.4), stretch: Stretch::Fixed(Vec3::Y * 0.11), prio: Prio::Ambient, ..self.puff(at + o, v, (0.04, 0.10), l, (c, c), 0.26 * far) }; self.pool.add(&q)
    }
    /// Dust patted out of clothes: a pale puff the size of a hand that drifts off with the wind. `away` = from the body, where it is knocked to; `small` for a cough. Nothing beyond 40 m.
    pub fn pat_dust(&mut self, at: Vec3, away: Vec3, small: bool) {
        if !(ok(at) && ok(away)) || self.dist(at) > 40.0 { return } let away = away.normalize_or(Vec3::Y); let c = hex(0xCDB487, 1.0); let k = if small { 0.6 } else { 1.0 };
        for _ in 0..if small { 2 } else { 4 } { let o = self.sph() * 0.04 * k; let v = away * self.r(0.25, 0.8) + self.sph() * 0.22 + Vec3::Y * 0.12; let z = self.r(0.20, 0.33) * k; let l = self.r(0.52, 0.62); let q = Spawn { sprite: spr::DUST, accel: 0.05, wind: 0.8, prio: Prio::Ambient, ..self.dust_of(at + o, v, (0.08, z), l, c, 0.62) }; self.pool.add(&q) }
    }
}
