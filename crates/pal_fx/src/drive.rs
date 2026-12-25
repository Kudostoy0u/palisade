//! What a vehicle shows besides its wheels: lamps that light the road, the brake light, and the first thin smoke of a hurt engine.
use crate::{sim::*, vehicles::Car, *};
use pal_core::math::smoothstep;

/// Off switch: the lamps light the road ahead as strongly as real ones; `false` = the weak pool of light of before.
pub const LAMPS_REACH: bool = true;

/// Middle of the body box over the body's origin (pal_vehicle/src/tune.rs, `mid`): `VehicleSnapshot::pos` is that middle.
fn middle(k: VehicleKind) -> Vec3 { match k { VehicleKind::Truck => vec3(0.0, 1.35, 0.0), VehicleKind::Buggy => vec3(0.0, 0.98, 0.0), VehicleKind::Skiff => vec3(0.0, 0.66, 0.0), VehicleKind::Plane => vec3(0.0, 1.40, 0.2) } }
/// A place given in the body's own space, in the world.
fn place(s: &VehicleSnapshot, p: Vec3) -> Vec3 { s.pos + s.rot * (p - middle(s.kind)) }
/// Only the nearest so many vehicles light their surroundings; the glass of all others still shines.
pub(crate) const LIT: usize = 4;
/// Below this share of health the engine smokes thinly; the thick smoke starts at 30 %.
const HURT: f32 = 0.35;
const WARM: u32 = 0xFFE2AE; const RED: u32 = 0xFF2A18;

impl Fx {
    /// `rank` = how many vehicles are nearer.
    pub(crate) fn lamps(&mut self, c: &Car, d: f32, rank: usize) {
        use VehicleKind as K; let s = c.s; let up = Vec3::Y; if d > 260.0 { return } let far = 1.0 - smoothstep(200.0, 260.0, d); let ahead = s.rot * Vec3::NEG_Z; let to = (self.cam.pos - s.pos).normalize_or(up);
        if s.lights {
            let (x, p) = match s.kind { K::Truck => (0.905, vec3(0.0, 1.030, -2.708)), K::Buggy => (0.350, vec3(0.0, 0.650, -1.660)), K::Skiff => (0.0, vec3(0.0, 1.18, -2.32)), K::Plane => return };
            // straight into the lamp it dazzles, from the side one sees the glass and the beam in the haze
            let face = smoothstep(0.1, 0.95, ahead.dot(to)); let z = d.max(3.0) * 0.012;
            for m in [-1.0f32, 1.0] { if x == 0.0 && m > 0.0 { continue } let q = place(&s, p + Vec3::X * x * m) + ahead * 0.06; self.draw(q, 0.34 + z + 0.9 * face, spr::GLOW, hex(WARM, 1.6), (0.3 + 0.4 * face) * far, 1.0, Vec3::ZERO, 0.0); self.draw(q, 0.16 + 0.6 * z + 0.12 * face, spr::GLOW_CORE, hex(0xFFF3D8, 4.0), 0.9 * far, 1.0, Vec3::ZERO, 0.0);
                if d < 90.0 { for (from, len, w, a) in [(0.1, 2.6, 0.55, 0.11), (1.4, 5.0, 1.3, 0.075), (4.5, 9.0, 2.4, 0.045)] { self.draw(q + ahead * (from + len * 0.5), w, spr::GLOW, hex(WARM, 1.2), a * (1.0 - 0.7 * face), 0.9, ahead * len, 0.0) } } }
            // two pools on the road, low enough that the ground takes nearly all of it. One lies before each lamp and well to its side: from the driver's camera the cab covers what lies straight ahead, and the light has to show on both sides of it
            if rank < LIT { let foot = (s.wheels[0].contact + s.wheels[1].contact) * 0.5; let k = if s.kind == K::Skiff { 0.7 } else { 1.0 }; let side = s.rot * Vec3::X; let pools: [(f32, f32, f32, f32, f32); 2] = if LAMPS_REACH { [(10.5, -3.8, 11.0, 2.2, 34.0), (10.5, 3.8, 11.0, 2.2, 34.0)] } else { [(5.4, 0.0, 6.5, 1.2, 10.0), (11.0, 0.0, 9.5, 2.0, 9.0)] };
                for (at, aside, r, up_by, i) in pools { self.held.push(PointLight { pos: foot + ahead * at + side * aside + up * up_by, radius: r, color: hex(WARM, i) * k * far }) } }
        }
        if s.brake && s.occupied && !matches!(s.kind, K::Skiff | K::Plane) {
            let (x, p) = if s.kind == K::Truck { (0.835, vec3(0.0, 0.915, 2.84)) } else { (0.448, vec3(0.0, 0.780, 1.63)) }; let face = smoothstep(-0.2, 0.8, -ahead.dot(to)); let z = d.max(3.0) * 0.01;
            for m in [-1.0f32, 1.0] { let q = place(&s, p + Vec3::X * x * m) - ahead * 0.05; self.draw(q, 0.21 + 0.5 * z, spr::GLOW, hex(RED, 2.0), 0.55 * face * far, 0.9, Vec3::ZERO, 0.0) }
            if rank < LIT && d < 80.0 { self.held.push(PointLight { pos: place(&s, p) - ahead * 0.45 - up * 0.35, radius: 2.2, color: hex(RED, 0.45) }) }
        }
    }
    /// Light grey threads out of the bonnet, thin but tall enough to be told from thirty metres.
    pub(crate) fn hurt_smoke(&mut self, c: &mut Car, e: f32) {
        let s = c.s; if s.stage >= 2 || s.health >= HURT || s.health <= 0.0 { return } let (a, b) = (hex(0x969295, 1.0), hex(0xB4B1B3, 1.0));
        for _ in 0..c.tick(13, e * 9.0) { let o = self.sph() * 0.14; let v = Vec3::Y * self.r(1.0, 1.7) + s.vel * 0.3 + o; let l = self.r(1.5, 2.2); let q = Spawn { accel: 0.6, drag: 0.8, wind: 1.0, swirl: 0.5, fade: (0.12, 0.3), ..self.puff(s.bonnet + o + Vec3::Y * 0.1, v, (0.28, 1.25), l, (a, b), 0.46) }; self.pool.add(&q) }
    }
}
