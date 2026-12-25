//! White water of the boat, laid out on the real sections of her hull: foam where she stands in the water, the thin sheet that peels off the bow and falls outwards,
//! drops along its upper edge, boiling water behind the stern. Nothing is born inside the hull, nothing stands higher than the rubbing strake, and on land there is only sand.
use crate::{events::ground_dust, sim::*, vehicles::Car, *};
use pal_core::math::{lerp, smoothstep};

/// Middle of the body box over the keel's zero (pal_vehicle/src/tune.rs): `VehicleSnapshot::pos` is that middle.
const MIDDLE: Vec3 = vec3(0.0, 0.66, 0.0);
/// Heights at which `SECTIONS` gives the outside half width.
const AT: [f32; 5] = [0.10, 0.20, 0.30, 0.45, 0.60];
/// From stem to stern (bow at -z): z, keel height, half widths at `AT`. Printed from pal_vehicle/src/models/skiff.rs.
const SECTIONS: [(f32, f32, [f32; 5]); 14] = [
    (-2.60, 0.640, [0.000, 0.000, 0.000, 0.000, 0.000]), (-2.45, 0.350, [0.000, 0.000, 0.000, 0.019, 0.051]), (-2.30, 0.217, [0.000, 0.000, 0.026, 0.074, 0.124]), (-2.15, 0.150, [0.000, 0.022, 0.067, 0.133, 0.196]),
    (-1.80, 0.077, [0.024, 0.125, 0.204, 0.297, 0.371]), (-1.60, 0.062, [0.060, 0.209, 0.307, 0.403, 0.471]), (-1.10, 0.043, [0.227, 0.454, 0.565, 0.649, 0.687]), (-0.90, 0.043, [0.292, 0.532, 0.636, 0.714, 0.746]),
    (-0.20, 0.036, [0.395, 0.631, 0.727, 0.803, 0.835]), (0.40, 0.035, [0.419, 0.656, 0.752, 0.828, 0.862]), (0.80, 0.038, [0.405, 0.653, 0.751, 0.828, 0.862]), (1.50, 0.051, [0.313, 0.608, 0.721, 0.802, 0.835]),
    (1.70, 0.057, [0.272, 0.585, 0.705, 0.787, 0.820]), (2.45, 0.080, [0.112, 0.480, 0.619, 0.703, 0.732])];
const STERN: f32 = -2.45;
/// Places along the hull where its water line is looked up.
const STATIONS: usize = 14;

/// Outside half width of the hull at this place of the boat's own space; None before the stem, behind the stern and under the keel.
pub(crate) fn half_width(z: f32, y: f32) -> Option<f32> {
    let i = SECTIONS.windows(2).position(|w| z >= w[0].0 && z <= w[1].0)?; let (a, b) = (&SECTIONS[i], &SECTIONS[i + 1]); let t = (z - a.0) / (b.0 - a.0); if y <= lerp(a.1, b.1, t) { return None }
    let w = |k: usize| lerp(a.2[k], b.2[k], t); let Some(k) = AT.iter().position(|h| y < *h) else { return Some(w(4)) }; Some(if k == 0 { w(0) } else { lerp(w(k - 1), w(k), (y - AT[k - 1]) / (AT[k] - AT[k - 1])) })
}

/// One place on the water line: metres ahead of the middle, half width there.
#[derive(Clone, Copy)]
struct Station { along: f32, half: f32 }

/// The water she lies in, for this frame.
struct Sea { on: Vec3, ahead: Vec3, right: Vec3, line: Vec<Station>, /// her speed to the right, m/s: in a turn she pushes against the water on one side
    drift: f32 }
impl Sea {
    /// Place and half width `t` = 0 where the stem cuts the water .. 1 at the stern, and how much the hull widens per metre there.
    fn at(&self, t: f32) -> (Station, f32) { let n = self.line.len() - 1; let x = t.clamp(0.0, 1.0) * n as f32; let i = (x as usize).min(n - 1); let (a, b) = (self.line[i], self.line[i + 1]); let u = x - i as f32; (Station { along: lerp(a.along, b.along, u), half: lerp(a.half, b.half, u) }, (b.half - a.half) / (a.along - b.along).max(0.02)) }
    fn point(&self, q: Station, m: f32, off: f32) -> Vec3 { self.on + self.ahead * q.along + self.right * m * (q.half + off) }
}

impl Fx {
    /// Height of the water she is in: from her points that are wet, never from the boat itself. None on land.
    pub(crate) fn afloat(s: &VehicleSnapshot, ground: &dyn Fn(f32, f32) -> f32) -> Option<f32> {
        let (sum, n) = s.wheels.iter().filter(|w| w.grounded).fold((0.0, 0.0), |a, w| (a.0 + w.contact.y, a.1 + 1.0)); if n == 0.0 { return None } let y: f32 = sum / n; (ground(s.pos.x, s.pos.z) <= y + 0.02).then_some(y)
    }
    /// `k` 0..1 by speed, `e` the time step after thinning out.
    pub(crate) fn boat_water(&mut self, c: &mut Car, e: f32, k: f32, y: f32, dir: Vec3, sp: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let s = c.s; let up = Vec3::Y; let right = s.rot * Vec3::X; let right = vec3(right.x, 0.0, right.z).normalize_or(Vec3::X); let ahead = up.cross(right); let on = vec3(s.pos.x, y + 0.02, s.pos.z); let back = s.rot.inverse(); let white = hex(0xF4FAF8, 1.16);
        let mut line = Vec::with_capacity(STATIONS); for j in 0..STATIONS { let along = lerp(2.55, STERN, j as f32 / (STATIONS - 1) as f32); let p = on + ahead * along; if ground(p.x, p.z) > y { continue } let q = back * (p - s.pos) + MIDDLE; if let Some(half) = half_width(q.z, q.y) { line.push(Station { along, half }) } }
        let wet_stern = { let p = on + ahead * (STERN - 0.6); ground(p.x, p.z) <= y }; if wet_stern { self.stern_water(c, e, k, on, ahead, right, dir, sp) }
        if line.len() < 3 { return } let drift = s.vel.dot(right); let sea = Sea { on, ahead, right, line, drift }; let hard = smoothstep(1.0, 4.5, drift.abs()) * k; let n = sea.line.len() - 1;
        for (i, m) in [(8usize, -1.0f32), (10, 1.0)] {
            let outer = if drift * m > 0.0 { hard } else { 0.0 }; let time = self.time;
            // foam where the hull stands in the water
            let mut last: Option<Vec3> = None; for j in 0..=n { let q = sea.point(sea.line[j], m, 0.04 + 0.02 * (time * 5.0 + j as f32 * 1.9).sin()); if let Some(p) = last { self.crest(p, q, 0.055, 0.3 + 0.4 * k) } last = Some(q) }
            // where the sheet comes down again: torn foam that leaves the hull like the arm of a V
            let mut last: Option<Vec3> = None; for j in 0..=12 { let t = j as f32 / 12.0; let (q, _) = sea.at(t); let wob = (time * 8.0 + j as f32 * 2.1 + m).sin() * 0.06; let q = sea.point(q, m, 0.10 + (0.35 + 0.35 * k) * t.sqrt() + 0.35 * outer * t + wob * t); if let Some(p) = last { self.crest(p, q, 0.09 + 0.10 * t, 0.75 * k * smoothstep(0.0, 0.1, t)) } last = Some(q) }
            // the sheet itself, a torn lip that stands off the hull and thins out aft; its holes run back along her side
            for (rise, off, w, a) in [(0.07f32, 0.10f32, 0.13f32, 0.9f32), (0.17, 0.20, 0.11, 0.75), (0.25, 0.32, 0.07, 0.6)] { let mut last: Option<Vec3> = None; for j in 0..=16 { let t = j as f32 / 16.0 * 0.62; let (q, _) = sea.at(t); let run = q.along * 5.0 + time * (4.0 + 0.6 * sp); let torn = 0.5 + 0.5 * ((run * 1.7 + m).sin() * 0.6 + (run * 3.9 + off * 9.0).sin() * 0.4); let stem = 1.0 + 0.9 * (1.0 - t / 0.16).max(0.0); let tall = (1.0 + (stem - 1.0) * 0.5 * (1.0 - outer.min(1.0))) * (k + 0.5 * outer) * (0.55 + 0.6 * torn) * (1.0 - t / 0.62).powf(0.6);
                let p1 = sea.point(q, m, 0.03 + off * stem * stem * (0.6 + 0.8 * outer)) + up * rise * tall; if let Some(p0) = last { self.thread(p0, p1, w * (0.6 + 0.7 * torn), white, a * k * smoothstep(0.12, 0.6, torn + 0.25 * outer) * (1.0 - t / 0.62), 0.0, 1.0) } last = Some(p1) } }
            // and many streaks that leave the water line together, rise a hand's breadth or two and fall outwards
            for _ in 0..c.tick(i, e * (300.0 + 180.0 * outer) * k) { let r = self.r(0.0, 1.0); let t = r * r * 0.75; let q = self.r(0.12, 0.22); self.peel(&sea, m, t, k, outer, dir, sp, (q, 0.85), (0.9, 2.1), spr::GLOW, white) }
            // the curl at the stem, thrown outwards half a metre high
            for _ in 0..c.tick(if m < 0.0 { 6 } else { 7 }, e * 150.0 * k * k) { let t = self.r(0.0, 0.10); let drop = self.rng.chance(0.4); let q = if drop { self.r(0.04, 0.08) } else { self.r(0.13, 0.24) }; self.peel(&sea, m, t, k, 0.45 + 0.4 * outer, dir, sp, (q, 0.9), (1.7, 2.25), if drop { spr::DROPLET } else { spr::GLOW }, white) }
            // bright drops off its upper edge
            for _ in 0..c.tick(i + 1, e * (95.0 + 130.0 * outer) * k) { let r = self.r(0.0, 1.0); let t = r * r * 0.8; let q = self.r(0.03, 0.065); self.peel(&sea, m, t, k, outer, dir, sp, (q, 1.0), (1.7, 2.8), spr::DROPLET, white) }
            // a faint rest of mist behind it
            for _ in 0..c.tick(if m < 0.0 { 4 } else { 5 }, e * (9.0 + 12.0 * outer) * k) { let t = self.r(0.25, 0.8); let (q, _) = sea.at(t); let off = self.r(0.35, 0.6); let v = right * m * (self.r(0.8, 1.6) + (drift * m).max(0.0) * 0.4) + dir * sp * 0.6 + up * 0.25; let z = self.r(0.35, 0.55); let q = Spawn { sprite: spr::DUST, accel: -0.6, drag: 1.2, fade: (0.12, 0.5), ..self.puff(sea.point(q, m, off) + up * 0.12, v, (0.2, z), 0.42, (white, white), 0.13) }; self.pool.add(&q) }
        }
    }
    /// One piece of the bow's sheet. It moves off faster than the hull widens towards it, so it can never end up inside.
    fn peel(&mut self, sea: &Sea, m: f32, t: f32, k: f32, outer: f32, dir: Vec3, sp: f32, (z, alpha): (f32, f32), rise: (f32, f32), sprite: u32, white: Vec3) {
        let (q, widen) = sea.at(t); let with = self.r(0.68, 0.86); let out = widen.max(0.0) * 1.4 * sp * (1.0 - with) + (sea.drift * m).max(0.0) * (1.0 - with) + self.r(0.8, 2.0) * (0.5 + 0.5 * k) + self.r(0.5, 2.4) * outer; let rise = (self.r(rise.0, rise.1) * (0.45 + 0.55 * k) * (1.0 - 0.35 * t) + 0.35 * outer).min(2.9);
        let v = sea.right * m * out + dir * sp * with + Vec3::Y * rise; let l = (2.0 * rise / 10.0 + 0.07).min(0.62); let l = l * self.r(0.8, 1.0); let at = sea.point(q, m, if sprite == spr::DROPLET { 0.12 } else { 0.05 + z * 0.5 }) + Vec3::Y * 0.03; let c = white * self.r(0.94, 1.06);
        // stretched along what one sees from the boat: its way outwards and up, and only a little of her speed
        let look = sea.right * m * out + Vec3::Y * rise * 0.6 - dir * sp * (1.0 - with) * 0.5; let stretch = if sprite == spr::DROPLET { Stretch::Vel(0.02, z, z * 4.5) } else { Stretch::Fixed(look.clamp_length(0.8, 4.0) * 0.17) };
        self.pool.add(&Spawn { pos: at, vel: v, size: (z, z * 0.8), life: l, col: (c, c), alpha, sprite, lit: 1.0, soft: 0.0, accel: -10.0, fade: (0.04, 0.35), stretch, floor: sea.on.y - 0.05, ..Default::default() })
    }
    /// Boiling water behind the stern, as wide as she is: hides her bottom and the screw, and becomes the wake after a boat's length.
    fn stern_water(&mut self, c: &mut Car, e: f32, k: f32, on: Vec3, ahead: Vec3, right: Vec3, dir: Vec3, sp: f32) {
        let white = hex(0xF4FAF8, 1.16); let up = Vec3::Y; let time = self.time;
        // foam lying on the water: torn patches, each of them there for a fifth of a second and then somewhere else, so that it boils and never shows rows
        let h = |n: f32| (n.sin() * 43758.547).fract().abs(); let many = if self.dist(on) > 40.0 { 24 } else { 64 };
        for j in 0..many { let own = h(j as f32 * 12.9898); let beat = time * (4.0 + 3.0 * own) + own * 7.0; let (n, age) = (beat.floor() * 3.17 + j as f32 * 7.31, beat.fract()); let (a, b, g, l) = (h(n), h(n + 1.7), h(n + 3.1), h(n + 4.9));
            let back = 2.3 * a.powf(1.4) + 0.35 * age; let side = (b * 2.0 - 1.0) * (0.66 + 0.10 * back); let turn = (g - 0.5) * 2.6; let d = (right * turn.cos() + ahead * turn.sin()) * (0.10 + 0.13 * l); let m = on + ahead * (STERN - 0.16 - back) + right * side;
            self.crest(m - d, m + d, 0.15 + 0.12 * l, k * (0.9 - 0.3 * back) * (age * 6.0).min(1.0) * (1.0 - age * age)) }
        for _ in 0..c.tick(14, e * 170.0 * k) { let o = self.r(-0.74, 0.74); let b = self.r(0.02, 0.9); let rise = self.r(0.7, 2.1) * (1.0 - 0.5 * o.abs()); let v = dir * sp * self.r(0.15, 0.4) + right * (o * 0.9 + self.r(-0.4, 0.4)) + up * rise; let z = self.r(0.12, 0.24); let l = self.r(0.2, 0.4); let q = Spawn { pos: on + ahead * (STERN - 0.08 - b) + right * o, vel: v, size: (z, z * 1.3), life: l, col: (white, white), alpha: 0.7, sprite: spr::GLOW, lit: 1.0, soft: 0.0, accel: -10.0, fade: (0.04, 0.35), stretch: Stretch::Fixed((v - dir * sp * 0.5).clamp_length(0.1, 3.0) * 0.12), ..Default::default() }; self.pool.add(&q) }
        for _ in 0..c.tick(12, e * 34.0 * k) { let o = self.r(-0.6, 0.6); let b = self.r(0.1, 0.8); let v = dir * sp * 0.25 + right * o * 0.5 + up * self.r(0.2, 0.7); let z = self.r(0.32, 0.5); let l = self.r(0.25, 0.45); let q = Spawn { sprite: spr::DUST, accel: -3.0, drag: 1.0, wind: 0.1, fade: (0.05, 0.4), ..self.puff(on + ahead * (STERN - 0.2 - b) + right * o + up * 0.04, v, (0.2, z), l, (white, white), 0.34) }; self.pool.add(&q) }
    }
    /// She slides over a beach: sand from under the keel, no water.
    pub(crate) fn boat_on_sand(&mut self, c: &mut Car, e: f32, sp: f32, dir: Vec3, ground: &dyn Fn(f32, f32) -> f32) {
        let k = smoothstep(1.2, 8.0, sp); if k <= 0.0 { return } let s = c.s; let right = s.rot * Vec3::X; let col = ground_dust(Surface::Sand);
        for _ in 0..c.tick(7, e * 34.0 * k) { let m = if self.rng.chance(0.5) { 1.0 } else { -1.0 }; let p = s.pos + right * m * self.r(0.9, 1.05) + s.rot * Vec3::Z * self.r(-0.8, 2.3); let p = vec3(p.x, ground(p.x, p.z) + 0.06, p.z); if (p.y - s.pos.y).abs() > 1.6 { continue } let v = right * m * self.r(0.5, 1.6) + dir * sp * 0.3 + Vec3::Y * self.r(0.3, 0.9); let z = self.r(0.5, 0.95); let l = self.r(0.6, 1.1); self.dust(p, v, (0.2, z), l, col, 0.4) }
    }
}

#[cfg(test)] mod tests {
    use super::*;
    /// The table is read as printed, is closed at stem, stern and keel, and never jumps.
    #[test] fn the_hull_is_as_drawn() {
        assert_eq!((half_width(-2.7, 0.3), half_width(2.6, 0.3), half_width(0.4, 0.02)), (None, None, None)); assert!((half_width(0.4, 0.30).unwrap_or(0.0) - 0.752).abs() < 1e-3 && (half_width(-0.55, 0.45).unwrap_or(0.0) - 0.7585).abs() < 1e-3);
        for y in [0.2f32, 0.26, 0.5, 0.9] { let mut last = half_width(-2.4, y).unwrap_or(0.0); for i in 0..=480 { let w = half_width(-2.4 + i as f32 * 0.01, y).unwrap_or(0.0); assert!((w - last).abs() < 0.03, "{y} {i} {w} {last}"); last = w } }
    }
}
