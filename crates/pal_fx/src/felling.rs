//! A tree goes down: chips at the cut, leaves torn off on the way, dust and grass where it lies, and one dense burst when it comes apart.
use crate::{events::{ground_dust, hitting}, sim::*, *};
use std::f32::consts::TAU;
fn leaf_col(l: [u8; 3]) -> Vec3 { hex((l[0] as u32) << 16 | (l[1] as u32) << 8 | l[2] as u32, 1.0) }
const TURF: [u32; 4] = [0x8DB53A, 0x6E9A30, 0x5C8430, 0xC2B356];

impl Fx {
    /// The last blow. The plain burst of the same object, which follows in the same tick, is left out.
    pub(crate) fn tree_crack(&mut self, object: u32, p: Vec3, dir: Vec3, r: f32) {
        let t = self.time; self.felled.retain(|f| (t - f.1).abs() < 1.0); if self.felled.len() < 32 { self.felled.push((object, t)) }
        // the cut opens on the side away from the fall: chips jump out there, the rest crumbles round the trunk
        let back = -vec3(dir.x, 0.0, dir.z).normalize_or(Vec3::X); let r = r.clamp(0.05, 1.2); let w = hitting(Surface::Wood);
        for i in 0..self.n(26.0, p) {
            let n = if i % 3 == 0 { let a = self.r(0.0, TAU); vec3(a.cos(), 0.0, a.sin()) } else { back }; let v = cone(&mut self.rng, n + Vec3::Y * 0.35, 0.6) * self.r(1.8, 5.0);
            let (z, l) = (self.r(0.03, 0.12), self.r(0.6, 1.2)); let sp = *self.rng.pick(w.chips); let c = w.chip_col * self.r(0.85, 1.1); self.chip(sp, p + n * r, v, z, l, c)
        }
        for _ in 0..self.n(6.0, p) { let a = self.r(0.0, TAU); let n = vec3(a.cos(), 0.1, a.sin()); let v = n * self.r(0.6, 1.8); self.dust(p + n * r, v, (0.15, 0.7), 0.7, w.dust, 0.42) }
    }
    pub(crate) fn is_felled(&self, object: u32) -> bool { self.felled.iter().any(|f| f.0 == object && (self.time - f.1).abs() < 0.1) }
    /// A leaf or needle of this place in the colour of this tree.
    fn shed(&mut self, at: Vec3, v: Vec3, col: Vec3) { let (sp, own, big) = self.litter_of(at); let c = if sp == spr::SNOW_CLUMP { own } else { col * self.r(0.75, 1.2) }; let (z, l) = (self.r(0.12, 0.25) * big, self.r(1.3, 2.8)); self.leaf_as(sp, at, v, z, l, c) }
    pub(crate) fn tree_fall(&mut self, p: Vec3, dir: Vec3, height: f32) {
        let h = height.clamp(1.0, 30.0); let d = vec3(dir.x, 0.0, dir.z).normalize_or(Vec3::X); let bare = self.drift.as_ref().is_some_and(|m| { let m = m.at(p.x, p.z); m.leaves() + m.needles() + m.snow() < 0.02 }); if bare { return }
        for _ in 0..self.n(12.0, p) { let o = self.sph() * h * 0.2; let v = -d * self.r(0.3, 1.4) + self.sph() * 0.5; let (sp, c, big) = self.litter_of(p); let (z, l) = (self.r(0.12, 0.22) * big, self.r(1.6, 2.8)); self.leaf_as(sp, p + Vec3::Y * h * 0.28 + o, v, z, l, c) }
    }
    /// It hits the ground along a line: the air under it is pressed out to both sides, hardest at the tip, which is the fastest part.
    pub(crate) fn tree_down(&mut self, from: Vec3, to: Vec3, crown: f32, speed: f32, s: Surface, leaf: Option<[u8; 3]>) {
        let along = to - from; let len = along.length().min(40.0); let f = along.normalize_or(Vec3::X); let side = f.cross(Vec3::Y).normalize_or(Vec3::Z); let mid = (from + to) * 0.5; if self.dist(mid) > 260.0 { return }
        let k = (speed / 30.0).clamp(0.3, 1.2); let crown = crown.clamp(0.3, 6.0); let turf = matches!(s, Surface::Grass | Surface::Foliage); let c = if turf { hex(0x867550, 1.0) } else { ground_dust(s) };
        if s == Surface::Water { for i in 0..4 { let t = 0.25 + 0.25 * i as f32; self.splash(from + f * len * t, (0.7 + 0.6 * t) * k) } }
        else { for i in 0..self.n(18.0 + len * 2.2, mid) {
            let t = self.r(0.05, 1.0); let e = if i % 2 == 0 { 1.0 } else { -1.0 }; let q = from + f * len * t + side * e * (0.1 + crown * self.r(0.1, 0.75) * t); let v = (side * e * self.r(1.6, 4.2) + f * self.r(-0.4, 1.0)) * k * (0.45 + 0.75 * t) + Vec3::Y * self.r(0.3, 1.0);
            let z = self.r(1.0, 2.5) * (0.6 + 0.6 * t); let (l, a) = (self.r(0.7, 1.3), self.r(0.26, 0.46)); let o = self.dust_of(q + Vec3::Y * 0.15, v, (z * 0.35, z), l, c, a); let o = Spawn { col: (c * 0.88, c), ..o }; self.pool.add(&o)
        } }
        if turf { for _ in 0..self.n(18.0, mid) { let t = self.r(0.1, 1.0); let e = if self.rng.chance(0.5) { 1.0 } else { -1.0 }; let v = side * e * self.r(0.8, 2.8) + Vec3::Y * self.r(1.6, 3.6); let c = hex(*self.rng.pick(&TURF), 1.0); let z = self.r(0.05, 0.1); self.chip(spr::GRASS_BIT, from + f * len * t + side * e * crown * 0.4 * t + Vec3::Y * 0.05, v, z, 0.9, c) } }
        if let Some(l) = leaf { let g = leaf_col(l); let m = to - f * crown.min(len * 0.5); for _ in 0..self.n(30.0, mid) { let u = self.sph(); let q = m + u * crown * vec3(0.95, 0.5, 0.95) + Vec3::Y * crown * 0.35; let v = vec3(u.x, 0.0, u.z) * self.r(0.8, 3.0) + Vec3::Y * self.r(0.8, 3.0); self.shed(q, v, g) } }
    }
    /// The trunk rolls apart, at once and under dust that hides it; the crown goes from the outside in.
    pub(crate) fn tree_break(&mut self, from: Vec3, to: Vec3, crown: f32, leaf: Option<[u8; 3]>) {
        let along = to - from; let len = along.length().min(40.0); let f = along.normalize_or(Vec3::X); let side = f.cross(Vec3::Y).normalize_or(Vec3::Z); let mid = (from + to) * 0.5; if self.dist(mid) > 260.0 { return } let crown = crown.clamp(0.3, 6.0); let w = hitting(Surface::Wood); let m = 4.0 + len * 0.4;
        for i in 0..self.n(m, mid).max(4) { let t = ((i as f32 + self.r(0.0, 1.0)) / m).min(1.0); let q = from + f * len * t + side * self.r(-0.25, 0.25) + Vec3::Y * 0.2; let v = side * self.r(-1.1, 1.1) + Vec3::Y * self.r(0.2, 0.8); let z = self.r(0.7, 1.25); let l = self.r(0.6, 1.1); let long = f * self.r(1.1, 2.6) + Vec3::Y * self.r(-0.15, 0.25); let a = self.r(0.28, 0.46); let o = Spawn { fade: (0.0, 0.3), stretch: Stretch::Fixed(long), ..self.dust_of(q, v, (0.5, z), l, w.dust, a) }; self.pool.add(&o) }
        for _ in 0..self.n(10.0 + len, mid) { let t = self.r(0.0, 1.0); let v = self.sph() * self.r(0.8, 2.4) + Vec3::Y * self.r(1.0, 2.6); let (z, l) = (self.r(0.04, 0.12), self.r(0.6, 1.1)); let sp = *self.rng.pick(w.chips); self.chip(sp, from + f * len * t + Vec3::Y * 0.2, v, z, l, w.chip_col) }
        let Some(l) = leaf else { return }; let g = leaf_col(l); let m = to - f * crown.min(len * 0.5) + Vec3::Y * crown * 0.3; let haze = dull(g).lerp(hex(0x8A7C5C, 1.0), 0.45) * 0.8;
        // the crown goes in three shells, the outer one first, one every 0.2 s, as its mesh does: each throws its leaves as it sinks, with leaf-coloured dust between them
        for (k, (inner, outer, share)) in [(0.72f32, 1.0f32, 1.0f32), (0.42, 0.72, 0.62), (0.0, 0.42, 0.4)].into_iter().enumerate() {
            let beat = k as f32 * 0.2;
            for i in 0..self.n(9.0 * share, mid).max(3) { let a = i as f32 * 2.4 + beat * 9.0; let u = vec3(a.cos(), self.r(-0.2, 0.45), a.sin()) * self.r(inner, outer); let z = crown * self.r(0.5, 0.75); let v = u * self.r(0.4, 1.3); let l = self.r(0.6, 0.95); let c = haze * self.r(0.7, 1.1); let delay = beat + self.r(0.0, 0.12); let q = Spawn { delay, fade: (0.12, 0.3), ..self.puff(m + u * crown * vec3(0.8, 0.45, 0.8), v, (z * 0.7, z * 1.3), l, (c, c), 0.46) }; self.pool.add(&q) }
            for i in 0..self.n(80.0 * share, mid) {
                let a = self.r(0.0, TAU); let u = vec3(a.cos(), self.r(-0.5, 0.9), a.sin()) * self.r(inner, outer); let q = m + u * crown * vec3(1.0, 0.55, 1.0); let v = vec3(a.cos(), 0.0, a.sin()) * self.r(0.4, 2.6) * outer + Vec3::Y * self.r(0.1, 2.2);
                let (sp, own, big) = self.litter_of(q); let c = if sp == spr::SNOW_CLUMP { own } else { g * self.r(0.65, 1.15) }; let clump = i % 3 == 0; let z = if clump { self.r(0.26, 0.44) } else { self.r(0.12, 0.25) } * big.min(1.3);
                // every other one is still there when the logs are gone, and lies where it fell
                let l = if i % 2 == 0 { self.r(3.6, 5.2) } else { self.r(1.2, 2.4) }; let delay = beat + self.r(0.0, 0.22); let sink = self.r(-4.6, -3.2);
                let e = Spawn { pos: q, vel: v, delay, size: (z, z), life: l, col: (c, c * vec3(0.95, 0.9, 0.8)), sprite: sp, rot: self.r(0.0, TAU), spin: self.r(-4.0, 4.0), lit: 1.0, fade: (0.0, 0.85), drag: 2.2, accel: sink, wind: 0.6, swirl: 0.9, soft: 0.0, hit: Hit::Bounce(0.0), ..Default::default() }; self.pool.add(&e)
            }
        }
    }
}
