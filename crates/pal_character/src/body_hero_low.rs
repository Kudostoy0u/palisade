//! Hero Datum: coat hem panels, breeches, gaiters, boots, and the lines simulated cloth hangs from.
use super::{fold::*, form::*, hero::*, rig::*, sculpt::*, wear::*};
use pal_core::math::sdf::{si, ss, su};
use pal_core::math::*;
use pal_core::*;

/// Straight hem of the short field coat.
pub const HEM: f32 = 0.865;
const GAITER: f32 = 0.450;

impl Datum {
    /// Coat below the belt (stand-in until pal_cloth supplies it): heavy canvas 8 mm thick with a thicker straight hem, buttoned front, vented behind.
    pub fn hem_panels(&self, p: Vec3, fine: bool) -> f32 {
        let y = p.y; if !(HEM - 0.05..=1.10).contains(&y) { return (y - 1.07).max(HEM - y).max(0.02) }
        let [a, f, b] = self.hem.at(y); let t = (BELT - y) / (BELT - HEM); let th = p.x.atan2(-p.z); let q = ax(p); let h = y - HEM;
        let mut o = super_ell(p.x, -p.z, a, f, b, 2.2) - flutes(th + 0.35, t, 6.0, 0.0100, 31) * smoothstep(-0.2, 0.5, -th.cos() + 0.4) - 0.0030 * smoothstep(0.034, 0.028, h);
        if p.z < 0.0 { let l = Self::lap(p); o -= 0.0050 * smoothstep(0.0025, -0.0015, l) * smoothstep(-0.052, -0.048, l) }
        if fine { o -= seam(h - 0.032, th * 0.2, 0.0016) + 0.0007 * noise3(p * 45.0, 3) }
        let d = o.max(-(o + 0.0080 + 0.045 * smoothstep(0.020, 0.060, h))); let d = ss(d, (q.x - 0.002 - 0.030 * t.max(0.0)).max(-p.z).max(y - 0.985), 0.004); si(d, (y - BELT - 0.012).max(-h), 0.004)
    }
    fn leg_folds(&self, p: Vec3) -> f32 {
        let uv = leg_uv(p); let r = p.x >= 0.0; let sd = if r { 101 } else { 131 }; let f = |d: f32| d.to_radians() * 0.08; let c = LEG_CIRC;
        let mut s = Fan { at: vec2(f(-62.0), 0.080), dir: vec2(1.0, 0.10), spread: 0.80, len: 0.230, n: 3.0, h: 0.0120, seed: sd }.at(uv, c) // crotch across the thigh
            + Fan { at: vec2(f(-75.0), 0.120), dir: vec2(0.45, 1.0), spread: 0.50, len: 0.300, n: 2.0, h: 0.0110, seed: sd + 1 }.at(uv, c) // down the inner thigh
            + Fan { at: vec2(f(170.0), 0.105), dir: vec2(0.5, 1.0), spread: 0.90, len: 0.230, n: 3.0, h: 0.0120, seed: sd + 2 }.at(uv, c); // under the seat
        for (i, dx) in [1.0f32, -1.0].into_iter().enumerate() { s += Fan { at: vec2(f(180.0), 0.435), dir: vec2(dx, -0.35), spread: 0.75, len: 0.210, n: 3.0, h: 0.0125, seed: sd + 3 + i as u32 }.at(uv, c) } // back of the knee
        s + Buckle { y0: 0.360, y1: 0.492, pitch: 0.044, corners: 4.0, zig: 0.018, h: 0.0130, phase: if r { 0.3 } else { 1.7 }, seed: sd + 6 }.at(uv, c)
    }
    /// Stitched knee panel mask.
    pub fn knee(&self, p: Vec3) -> f32 { let q = ax(p); let k = vec2(q.x - leg_x(p.y), p.y - 0.560); (vec2(k.x.abs() - 0.034, k.y.abs() - 0.060).max(Vec2::ZERO).length() - 0.018).max(p.z) }
    /// Full-thighed breeches that blouse over the gaiter tops.
    pub fn trousers(&self, p: Vec3, fine: bool) -> f32 {
        let y = p.y; let q = ax(p); if y > 1.09 { return y - 1.05 } let t = 0.010 + 0.010 * bump(y - 0.70, 0.12) + 0.019 * bump(y - 0.495, 0.045) + 0.011 * smoothstep(0.462, 0.425, y);
        let mut d = su(self.fr.leg(p) - t, self.fr.torso(p) - 0.011, 0.035);
        if d < 0.035 { d -= self.leg_folds(p) * smoothstep(1.00, 0.93, y) * smoothstep(0.430, 0.470, y); let kp = self.knee(p); d -= 0.0038 * smoothstep(0.002, -0.002, kp);
            if fine { if q.x > 0.13 { d -= seam(q.z - 0.004, y, 0.0022) } if p.z < 0.0 { d -= seam(kp + 0.007, q.x + y, 0.0011) } d -= 0.0009 * noise3(p * 30.0, 6) } }
        // under the coat skirt the cloth keeps 15 mm away from its outside, so no fold shows through it in any stride
        if y > HEM - 0.02 && d < 0.03 { let [a, f, b] = self.hem.at(y.min(1.10)); let s = smoothstep(HEM - 0.02, HEM + 0.045, y); d = d.max(super_ell(p.x, -p.z, a, f, b, 2.2) + lerp(-0.060, 0.015, s)) }
        d = ss(d, (q.x - 0.007).max(y - 0.800), 0.012); si(d, (y - 1.05).max(0.402 - y), 0.006)
    }
    /// Canvas gaiter, taut over the calf, peaked over the shin, spreading on the boot.
    pub fn gaiter(&self, p: Vec3, fine: bool) -> f32 {
        let y = p.y; let leg = self.fr.leg(p) - 0.0125 + 0.0085 * smoothstep(0.408, 0.424, y) - 0.004 * smoothstep(0.20, 0.13, y); let mut d = su(leg, self.boot.upper(p) - 0.0100, 0.030); if d > 0.03 { return d }
        let uv = leg_uv(p); d -= Buckle { y0: 0.690, y1: 0.825, pitch: 0.038, corners: 4.0, zig: 0.012, h: 0.0085, phase: 1.1, seed: 151 }.at(uv, LEG_CIRC);
        let top = GAITER; d -= 0.0038 * smoothstep(top - 0.026, top - 0.022, y); // folded top band
        if fine { d -= seam(uv.x - 0.028, y, 0.0022) + seam(uv.x + 0.036, y, 0.0022) + 0.0009 * noise3(p * 34.0, 12) + 0.0016 * bump(top - 0.026 - y, 0.0020) }
        let foot = 0.118 - 0.040 * smoothstep(-0.03, -0.12, p.z); si(d, (y - top).max(foot - y), 0.004)
    }
    pub fn toe_cap(p: Vec3) -> f32 { p.z + 0.118 - 0.55 * (p.y - 0.035).max(0.0) }
    pub fn heel_cap(p: Vec3) -> f32 { (0.040 - p.z).max(p.y - 0.118 - 0.25 * (p.z - 0.04)) }
    /// Boot upper with toe cap, heel counter, flex creases and welt. The sole is `boot.sole_f`.
    pub fn boots(&self, p: Vec3) -> f32 {
        let b = &self.boot; let mut d = b.upper(p); if d > 0.03 { return d }
        d -= 0.0034 * smoothstep(0.002, -0.002, Self::toe_cap(p)) + 0.0032 * smoothstep(0.002, -0.002, Self::heel_cap(p));
        d -= 0.0045 * ridge((p.z + 0.5 * p.y) / 0.024) * bump(p.z + 0.092, 0.022) * smoothstep(0.055, 0.085, p.y);
        d - 0.0055 * bump(p.y - b.sole - 0.006, 0.0050)
    }
    // ---------- attachment lines for simulated cloth ----------
    /// Height of the cape yoke's lower edge at x (back side).
    pub fn cape_edge(x: f32) -> f32 { 1.350 - 0.045 * smoothstep(-0.20, 0.10, x) }
    /// Pin line of the shoulder cape, left end first: 2 cm above the lower edge of the coral cape yoke, 6 mm off the coat.
    pub fn cape_pins(&self) -> Vec<Vec3> { let cf = |p: Vec3| self.coat(p, false); (0..13).map(|i| { let x = lerp(-0.215, 0.105, i as f32 / 12.0); over(&cf, x, Self::cape_edge(x) + 0.020, 1.0, 0.006) }).collect() }
    /// Pin line of the coat hem panels: from the front centre round the right, back and left to the front, at y 1.035.
    pub fn tail_pins(&self) -> Vec<Vec3> { let cf = |p: Vec3| self.coat(p, false); (0..33).map(|i| { let a = i as f32 / 32.0 * std::f32::consts::TAU; let o = vec3(a.sin(), 0.0, -a.cos()); let c = vec3(0.0, BELT - 0.010, 0.0); cast(&cf, c + o * 0.35, -o, 0.35, 0.002).unwrap_or(c + o * 0.15) }).collect() }
}
