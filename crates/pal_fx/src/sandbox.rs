//! Fuel stops, burning ground, charge pools, hoses and cargo lines (`pal_core::sandbox`). Lasting things arrive as `Ambience` every frame.
use crate::{sim::*, *};
use pal_core::{math::{saturate, smoothstep}, sandbox::{Ambience, AmbienceKind, Food, SandboxEvent}};
use std::f32::consts::TAU;

pub(crate) struct Lasting { pub(crate) a: Ambience, seen: bool, pub(crate) age: f32, acc: [f32; 4], /// phase of the warning beat; summed up, because its speed rises
    beat: f32 }
const MAX_LASTING: usize = 64;
impl Lasting { pub(crate) fn tick(&mut self, i: usize, n: f32) -> usize { self.acc[i] = (self.acc[i] + n.max(0.0)).min(10.0); let k = self.acc[i] as usize; self.acc[i] -= k as f32; k } }
#[allow(unreachable_patterns)] // new kinds may arrive in pal_core before they are drawn here
pub(crate) fn sane(e: &SandboxEvent) -> bool {
    use SandboxEvent as S;
    match *e {
        S::FuelHit { pos, nrm, .. } => ok(pos) && ok(nrm), S::FuelBlast { pos, radius, .. } | S::CellBurst { pos, radius, .. } => ok(pos) && radius.is_finite(), S::LineRelease { pos, vel, .. } => ok(pos) && ok(vel),
        S::EatStart { pos, .. } | S::EatEnd { pos, .. } | S::EatStop { pos, .. } | S::FuelAlarm { pos, .. } | S::FireOut { pos } | S::RefuelStart { pos, .. } | S::RefuelStop { pos, .. } | S::PoolEnter { pos, .. } | S::PoolLeave { pos, .. } | S::PoolPulse { pos, .. } | S::PoolFull { pos, .. } | S::LineAttach { pos, .. } | S::LineBlocked { pos, .. } | S::LineSnap { pos, .. }
        | S::LureDown { pos, .. } | S::LureBack { pos, .. } | S::FishNibble { pos, .. } | S::FishBite { pos, .. } | S::FishHook { pos, .. } | S::FishPull { pos, .. } | S::FishLost { pos, .. } | S::FishLanded { pos, .. } | S::RodTaken { pos, .. } => ok(pos),
        S::CastOut { pos, vel, .. } => ok(pos) && ok(vel),
        _ => crate::yard::sane(e).unwrap_or(true),
    }
}
fn flame_pair(i: bool) -> u32 { if i { spr::FLAME_A } else { spr::FLAME_B } }

impl Fx {
    /// Everything of the sandbox that lasts, every frame before `update`. What is no longer in the list stops by itself.
    pub fn sandbox(&mut self, all: &[Ambience]) {
        for a in all { if !(ok(a.pos) && ok(a.dir) && a.size.is_finite() && a.k.is_finite()) { continue } let a = Ambience { size: a.size.clamp(0.0, 40.0), k: saturate(a.k), dir: a.dir.normalize_or(Vec3::Y), ..*a };
            if let Some(l) = self.lasting.iter_mut().find(|l| l.a.key == a.key && l.a.kind == a.kind) { l.a = a; l.seen = true } else if self.lasting.len() < MAX_LASTING { self.lasting.push(Lasting { a, seen: true, age: 0.0, acc: [0.0; 4], beat: 0.0 }) } }
    }
    #[allow(unreachable_patterns)]
    pub(crate) fn step_sandbox(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let mut all = std::mem::take(&mut self.lasting); all.retain(|l| l.seen);
        for l in &mut all { l.seen = false; let d = self.dist(l.a.pos); match l.a.kind { AmbienceKind::Fire => self.burning(l, dt, d), AmbienceKind::Campfire => self.campfire(l, dt, d), AmbienceKind::FuelLeak => self.leak(l, dt, d, ground), AmbienceKind::FuelAlarm => self.alarm(l, dt, d), AmbienceKind::Hose => self.hose(l, d), AmbienceKind::Pool => self.pool_of_charge(l, dt, d), AmbienceKind::Trolley => self.trolley(l, dt, d),
            AmbienceKind::Ripple => { if d < 130.0 { let (a, k) = (l.a, 0.45 + 0.55 * l.a.k); let n = [l.tick(0, dt * 0.75 * k), l.tick(1, dt * 1.7 * k), l.tick(2, dt * 0.34 * k)]; self.good_water(a, n, d) } }
            AmbienceKind::Blowhole => self.wet_rest(l, dt, d, ground), AmbienceKind::TableLamp => self.table_lamp(&l.a, d), _ => {} } l.age += dt }
        self.lasting = all;
    }
    /// Burning ground: the flames fill the circle that hurts and stop at its edge, tall in the middle and low at the rim. One light for the whole patch.
    fn burning(&mut self, l: &mut Lasting, dt: f32, d: f32) {
        let a = l.a; if d > 200.0 { return } let r = a.size.clamp(0.3, 8.0); let k = a.k * smoothstep(0.0, 0.25, l.age + dt); let up = Vec3::Y; let t = self.time + (a.key % 97) as f32 * 0.7; let beat = 1.0 + 0.14 * (t * 9.0).sin() + 0.09 * (t * 21.0).sin(); let lod = 1.0 - 0.6 * smoothstep(30.0, 140.0, d); let area = r * r;
        self.held.push(PointLight { pos: a.pos + up * 0.9, radius: 3.0 + r * 2.4, color: hex(0xFF8E3C, 4.2) * k * beat }); if let Some(z) = self.view.depth(a.pos + up * 0.6, r * 1.5) { let c = hex(0xFF7A30, 0.8); self.now.push((z, Particle { pos: (a.pos + up * 0.6).to_array(), size: r * 2.3, color: [c.x, c.y, c.z, 0.3 * k * beat], stretch: [0.0; 3], rot: 0.0, sprite: spr::GLOW, additive: 1.0, lit: 0.0, soft: 1.2 })) }
        // a carpet of low broad flames that touch each other, and taller tongues standing in it
        for _ in 0..l.tick(0, dt * (26.0 + 15.0 * area) * k * lod) { let tall = self.rng.chance(0.62);
            // it burns in tongues that wander: high and close together in some places, low in between, so that no row of equal flames can form
            let u = self.r(0.0, 1.0).sqrt(); let g = self.r(0.0, TAU); let rim = smoothstep(0.35, 1.0, u); let (gx, gz) = (g.cos() * u * r, g.sin() * u * r); let lick = 0.5 + 0.5 * ((gx * 1.9 + t * 0.9).sin() * (gz * 1.6 - t * 0.7).cos() + 0.45 * (gx * 0.8 - gz * 1.1 + t * 1.7).sin()) / 1.45; let few = self.r(0.0, 1.0); let h = (0.5 + 0.3 * r) * if tall { (0.4 + 0.5 * few + 0.4 * few * few * few) * (0.55 + 0.9 * lick) * (1.25 - 0.6 * rim) } else { self.r(0.7, 1.15) * (0.62 - 0.2 * rim) } * (0.45 + 0.55 * k); let one = self.rng.chance(0.5); let broad = tall && self.rng.chance(0.4); let w = if broad { h * self.r(0.9, 1.2) } else if tall { h * self.r(0.5, 0.95) } else { h * self.r(2.0, 3.0) }; let e = (r * u).min((r - w * 0.4).max(0.0)); let sp = if tall { flame_pair(one) } else if one { spr::FIRE_A } else { spr::FIRE_B }; let life = self.r(0.36, 0.56);
            let s = Spawn { pos: a.pos + vec3(g.cos() * e, if tall { -0.2 * h } else { 0.0 }, g.sin() * e), vel: up * 0.3 + self.wind * 0.1, size: (w, w * 0.55), life, col: if tall { (vec3(1.45, 1.25, 1.0), hex(0xFF8A48, 1.15)) } else { (vec3(1.5, 0.95, 0.6), hex(0xB83A1C, 0.9)) }, alpha: if tall { 1.0 } else { 0.42 }, sprite: sp, additive: 0.2, fade: (0.18, 0.4), soft: 0.22, stretch: Stretch::Anchored((up + self.wind * 0.12 + vec3((t * 2.3 + gz).sin(), 0.0, (t * 1.9 + gx).cos()) * 0.16) * h * if tall { 1.2 } else { 1.0 }, 0.5, 1.15), ..Default::default() }; self.pool.add(&s) }
        for _ in 0..l.tick(1, dt * (1.5 + 1.1 * r) * k * lod) { let o = self.rng.in_disc() * r * 0.5; let v = up * self.r(1.4, 2.2); let life = self.r(1.8, 2.8); let c = hex(0x4B4648, 1.0); let z = 0.4 + 0.22 * r; let s = Spawn { accel: 0.7, drag: 0.5, wind: 1.0, swirl: 0.4, fade: (0.2, 0.3), ..self.puff(a.pos + vec3(o.x, 0.7 + 0.25 * r, o.y), v, (z, z * 3.0), life, (c, c.lerp(Vec3::splat(0.5), 0.5)), 0.42) }; self.pool.add(&s) }
        if d < 60.0 { for _ in 0..l.tick(2, dt * 5.0 * r * k) { let o = self.rng.in_disc() * r * 0.7; let v = vec3(o.x * 0.2, self.r(1.5, 3.4), o.y * 0.2) + self.wind * 0.5; let life = self.r(0.6, 1.3); self.spark(a.pos + vec3(o.x, 0.3, o.y), v, 0.026, life, hex(0xFFA54A, 6.0), 0.8) } }
    }
    /// A thin jet that sags to the ground, weaker as the tank empties, with a stain that grows where it lands.
    fn leak(&mut self, l: &mut Lasting, dt: f32, d: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let a = l.a; if d > 110.0 || a.k < 0.02 { return } let v = a.dir * (a.size.max(0.3) * (0.4 + 0.6 * a.k) / 0.5) + Vec3::Y * 0.4; let c = hex(0xE3BE7C, 1.1); let run = self.time * 9.0; let at = |t: f32| a.pos + v * t - Vec3::Y * 4.9 * t * t; let floor = |p: Vec3| ground(p.x, p.z).max(a.pos.y - 3.0); let mut p = a.pos; let mut end = p; let wob = 1.0 + 0.12 * (self.time * 37.0).sin();
        for i in 1..=12 { let q = at(i as f32 * 0.055); let m = (p + q) * 0.5; let s = q - p; let n = s.length(); if n > 1e-3 { let w = (0.08 + 0.011 * i as f32).max(d * 0.0095) * wob; // lumps run down the jet, so that it pours and does not hang there like a rope; towards the ground it breaks up
            let u = i as f32; let lump = (u * 2.3 - run * 2.3).sin() * 0.6 + (u * 4.1 - run * 3.7).sin() * 0.4; let side = vec3(-v.z, 0.0, v.x).normalize_or(Vec3::X) * lump * 0.012 * u; let w = w * (1.0 + 0.3 * lump); self.draw(m + side, w * 2.4, spr::VEIL, c, 0.2, 0.0, s * 1.15, 0.0); self.draw(m + side, w * 0.8, spr::VEIL, c * 1.15, (0.8 - 0.035 * u) * (0.8 + 0.2 * lump), 0.1, s * 1.07, 0.0) } end = q; if q.y <= floor(q) { end.y = floor(q); break } p = q }
        if d > 45.0 { return }
        for _ in 0..l.tick(0, dt * 26.0 * (0.4 + 0.6 * a.k)) { let o = self.sph() * vec3(1.0, 0.4, 1.0); let z = self.r(0.014, 0.034); let s = Spawn { pos: end + Vec3::Y * 0.03, vel: o + Vec3::Y * self.r(0.7, 1.7), size: (z, z * 0.7), life: 0.5, col: (c, c), alpha: 0.9, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -10.0, stretch: Stretch::Vel(0.03, z, z * 3.0), hit: Hit::Die, floor: end.y, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
        // the patch grows for as long as it runs; the mist stands around the jet and where it lands
        for _ in 0..l.tick(1, dt * 1.6) { let wide = 0.9 + (l.age * 0.42).min(2.3); let o = self.rng.in_disc() * 0.3 * wide; let rot = self.r(0.0, TAU); let z = wide * self.r(0.85, 1.2); self.decals.add(end + vec3(o.x, 0.0, o.y), Vec3::Y, z, rot, spr::GLOW, vec4(0.055, 0.042, 0.03, 0.55), 14.0) }
        for i in 0..l.tick(2, dt * 15.0 * (0.4 + 0.6 * a.k)) { let q = if i % 2 == 0 { end + Vec3::Y * 0.12 } else { a.pos.lerp(end, self.r(0.2, 0.9)) }; let v = v * 0.18 + self.sph() * 0.35 + Vec3::Y * 0.3; let life = self.r(0.5, 0.9); let c = hex(0xF3DDB0, 1.05); let s = self.puff(q, v, (0.14, 0.62), life, (c, c), 0.26); self.pool.add(&s) }
    }
    /// About to blow: a flare beats on top of the tank, faster and faster, a white plume whistles out and in the end flames lick after it. Made to be read in full sun from 40 m.
    fn alarm(&mut self, l: &mut Lasting, dt: f32, d: f32) {
        let a = l.a; if d > 200.0 { return } let k = a.k; let up = Vec3::Y; // `size` is the reach of the blast to come: 8 m for a pump, 5 m for a drum. That tells how high the thing stands above its middle
        let pump = a.size > 6.5; let (z, high) = if pump { (1.0, 0.9) } else { (0.7, 0.5) }; let m = a.pos + up * high * 0.5; let top = a.pos + up * high;
        l.beat += dt * (11.0 + 27.0 * k); let on = smoothstep(-0.35, 0.45, l.beat.sin()); let grow = smoothstep(0.0, 0.12, l.age + dt);
        self.held.push(PointLight { pos: top, radius: 5.5 + 2.5 * k, color: hex(0xFF5A30, 2.0 + 7.0 * k) * on });
        // mostly paint and little light: a purely added glow would vanish before a bright sky. Never smaller than a fixed part of the picture
        let r = (0.95 + 1.0 * k).max(d * (0.036 + 0.02 * k)) * grow * (0.72 + 0.28 * on); let halo = hex(CORAL_AIR, 1.7); let core = hex(0xFFD9A0, 5.0); let lift = top + up * r * 0.12;
        self.draw(lift, r * 2.3, spr::GLOW, halo * vec3(1.0, 0.8, 0.5), (0.3 + 0.6 * on) * (0.75 + 0.25 * k), 0.0, Vec3::ZERO, 0.0); self.draw(lift, r * 1.25, spr::GLOW, halo * vec3(1.35, 1.1, 0.6), 0.3 + 0.7 * on, 0.05, Vec3::ZERO, 0.0); self.draw(lift, r * 0.85, spr::GLOW, halo * 1.8, 0.2 + 0.8 * on, 0.2, Vec3::ZERO, 0.0); self.draw(lift, r * 0.55, spr::GLOW_CORE, core, 0.15 + 0.85 * on, 0.8, Vec3::ZERO, 0.0);
        for _ in 0..l.tick(0, dt * (5.0 + 14.0 * k)) { let o = self.rng.in_disc() * 0.4 * z; let h = self.r(0.7, 1.4); let v = up * self.r(1.0, 2.0); let s = Spawn { pos: m + vec3(o.x, 0.3, o.y), vel: v, size: (0.3, 0.7), life: 0.8, col: (hex(0xFFE2C0, 1.2), hex(0xFFD8C0, 1.1)), alpha: 0.1 + 0.12 * k, sprite: spr::WISP, additive: 0.5, swirl: 0.9, fade: (0.3, 0.4), stretch: Stretch::Fixed(up * h), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
        // the plume stands 3 m high at half time; it greys and glows from below towards the end
        for _ in 0..l.tick(1, dt * (16.0 + 34.0 * k) * smoothstep(0.02, 0.15, k)) { let o = self.rng.in_disc() * 0.1; let v = up * self.r(5.0, 7.4) * (0.62 + 0.75 * k) + self.sph() * 0.45; let life = self.r(0.85, 1.35); let c = (Vec3::ONE * 1.12).lerp(hex(0xB9AFA8, 1.0), smoothstep(0.55, 1.0, k)); let hot = c.lerp(hex(0xFFB070, 1.5), 0.75 * smoothstep(0.45, 0.9, k)); let s = Spawn { drag: 1.5, wind: 0.7, fade: (0.04, 0.3), ..self.puff(top + vec3(o.x, 0.0, o.y), v, (0.2, 1.0 + 0.75 * k), life, (hot, c * 0.96), 0.78) }; self.pool.add(&s) }
        for i in 0..l.tick(2, dt * (6.0 + 74.0 * k * k)) { if i % 2 == 0 { let v = (self.sph() * 0.8 + up) * self.r(2.0, 6.0); let life = self.r(0.4, 0.75); self.spark(top, v, 0.034, life, hex(0xFFB45C, 8.0), -9.0) }
            if k > 0.5 { let h = self.r(0.55, 1.05) * (0.5 + 1.1 * smoothstep(0.5, 1.0, k)); let o = self.rng.in_disc() * 0.16; let w = h * self.r(0.7, 0.95); let life = self.r(0.2, 0.34); let one = self.rng.chance(0.5); let s = Spawn { pos: top + vec3(o.x, -0.12, o.y), vel: up * 0.8, size: (w, w * 0.5), life, col: (vec3(1.5, 1.25, 0.95), hex(0xFF8A48, 1.2)), sprite: flame_pair(one), additive: 0.2, fade: (0.12, 0.4), soft: 0.08, stretch: Stretch::Anchored((up + self.wind * 0.1) * h, 0.5, 1.2), prio: Prio::High, ..Default::default() }; self.pool.add(&s) } }
    }
    fn hose(&mut self, l: &mut Lasting, d: f32) {
        let a = l.a; if d > 90.0 || a.size < 0.05 { return } let n = 10; let b = a.pos + a.dir * a.size; let sag = (0.12 + 0.12 * a.size).min(0.8); let at = |i: usize| { let t = i as f32 / n as f32; a.pos.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t) }; let c = hex(0x2C2A31, 1.0);
        for i in 0..n { let (p, q) = (at(i), at(i + 1)); if let Some(z) = self.view.depth((p + q) * 0.5, 0.5) { self.now.push((z, Particle { pos: ((p + q) * 0.5).to_array(), size: 0.1, color: [c.x, c.y, c.z, 0.96], stretch: ((q - p) * 1.1).to_array(), rot: 0.0, sprite: spr::VEIL, additive: 0.0, lit: 1.0, soft: 0.0 })) } }
    }
    fn pool_of_charge(&mut self, l: &mut Lasting, dt: f32, d: f32) {
        let a = l.a; if d > 120.0 { return } let r = a.size.clamp(0.4, 12.0); let c = hex(AQUA, 1.0); let near = 1.0 - smoothstep(80.0, 120.0, d); let beat = 0.85 + 0.15 * (self.time * 1.7 + a.key as f32).sin(); let up = Vec3::Y;
        self.held.push(PointLight { pos: a.pos + up * 0.5, radius: r + 2.5, color: c * (1.2 + 1.6 * a.k) * beat * near }); if d > 55.0 { return }
        // bubbles swell, burst and leave a small ring; motes of charge drift up from there
        for _ in 0..l.tick(0, dt * (0.9 + 0.5 * r) * (1.0 + 1.5 * a.k)) { let o = self.rng.in_disc() * r * 0.82; let p = a.pos + vec3(o.x, 0.0, o.y); let z = self.r(0.05, 0.12); let s = Spawn { pos: p + up * 0.02, size: (z * 0.3, z), life: 0.55, col: (c * 1.3, c * 1.6), alpha: 0.7, sprite: spr::DROPLET, lit: 0.4, soft: 0.0, ease: 2.0, fade: (0.2, 0.9), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s); self.ripple_in(p, 0.55, (z * 0.5, z * 4.0), 0.03, 0.4, 0.8) }
        for _ in 0..l.tick(1, dt * (1.5 + r) * (0.6 + 1.8 * a.k)) { let o = self.rng.in_disc() * r * 0.85; let z = self.r(0.03, 0.07); let v = up * self.r(0.25, 0.6); let s = Spawn { pos: a.pos + vec3(o.x, 0.05, o.y), vel: v, size: (z, z * 0.3), life: 1.9, col: (c * 4.0, hex(CYAN, 2.5)), sprite: spr::SPARKLE, additive: 1.0, soft: 0.0, swirl: 0.3, fade: (0.2, 0.5), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
    }
    fn trolley(&mut self, l: &mut Lasting, dt: f32, d: f32) { let a = l.a; if d > 70.0 { return } for _ in 0..l.tick(0, dt * 14.0 * smoothstep(0.68, 0.95, a.k)) { let v = -a.dir * self.r(1.0, 4.0) + self.sph() * 0.9; self.spark(a.pos, v, 0.02, 0.28, hex(0xFFC46A, 6.0), -8.0) } }

    #[allow(unreachable_patterns)]
    pub(crate) fn sandbox_event(&mut self, e: &SandboxEvent) {
        if self.yard(e) { return }
        use SandboxEvent as S; let up = Vec3::Y;
        match *e {
            S::FuelHit { pos, nrm, .. } => { let n = nrm.normalize_or(up); let c = hex(0xF0C470, 1.25); for _ in 0..self.n(12.0, pos) { let v = cone(&mut self.rng, n, 0.45) * self.r(2.0, 6.0); let z = self.r(0.02, 0.05); let s = Spawn { pos: pos + n * 0.03, vel: v, size: (z, z * 0.6), life: 0.6, col: (c, c), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -10.0, stretch: Stretch::Vel(0.03, z, z * 4.0), hit: Hit::Die, ..Default::default() }; self.pool.add(&s) } }
            // the explosion itself is `GameEvent::Explosion`; this is the fuel it throws about
            S::FuelBlast { pos, radius, drum, .. } => { let r = radius.clamp(1.0, 12.0); let foot = pos - up * if drum { 0.45 } else { 1.0 };
                // what stays: burnt ground, blackest where the tank stood, ragged at the edge. The event gives the middle of the tank, the marks belong on the ground under it
                for (k, a, life) in [(0.95, 0.95, 120.0), (0.55, 0.9, 120.0)] { let t = self.r(0.0, TAU); self.decals.add(foot, up, r * k, t, spr::SCORCH, vec4(0.8, 0.8, 0.8, a), life) }
                for i in 0..if drum { 3 } else { 6 } { let t = i as f32 * 1.05 + self.r(-0.3, 0.3); let q = foot + vec3(t.cos(), 0.0, t.sin()) * r * self.r(0.32, 0.58); let z = r * self.r(0.22, 0.42); let t = self.r(0.0, TAU); self.decals.add(q, up, z, t, spr::SCORCH, vec4(0.9, 0.9, 0.9, 0.7), 100.0) }
                 for i in 0..self.n(if drum { 10.0 } else { 18.0 }, pos).max(4) { let g = i as f32 * 2.4 + self.r(-0.3, 0.3); let v = vec3(g.cos(), 0.0, g.sin()) * r * self.r(0.5, 1.25) + up * self.r(4.0, 9.5); let z = self.r(0.3, 0.62); let life = self.r(0.8, 1.3); let sp = flame_pair(i % 2 == 0);
                let s = Spawn { pos: pos + up * 0.8, vel: v, delay: 0.03, size: (z, z * 0.4), life, col: (hex(0xFFE2B0, 2.6), hex(0xFF7A34, 1.3)), sprite: sp, additive: 0.35, soft: 0.05, accel: -13.0, drag: 0.35, stretch: Stretch::Vel(-0.09, z, z * 2.8), hit: Hit::Bounce(0.12), fade: (0.0, 0.6), prio: Prio::High, ..Default::default() }; self.pool.add(&s) } }
            S::FireOut { pos } => { for _ in 0..self.n(7.0, pos) { let o = self.rng.in_disc() * 1.2; let v = up * self.r(0.5, 1.3); let life = self.r(1.4, 2.4); let c = hex(0xA8A3A2, 1.0); let s = Spawn { accel: 0.4, wind: 1.0, fade: (0.15, 0.3), ..self.puff(pos + vec3(o.x, 0.15, o.y), v, (0.3, 1.4), life, (c, c), 0.36) }; self.pool.add(&s) } }
            S::EatEnd { food, pos, .. } => { if self.dist(pos) > 30.0 { return } let c = match food { Food::Apple => hex(0xF2E3AE, 1.0), Food::Saltberry => hex(0x7A5AA8, 1.0), Food::Tincap => hex(0xE6D8C2, 1.0), Food::Cabbage => hex(0xA8CC6A, 1.0) }; for _ in 0..self.n(6.0, pos) { let v = self.sph() * 0.5 + up * 0.5; let z = self.r(0.015, 0.035); self.chip(spr::STONE_CHIP, pos + up * 1.52, v, z, 0.7, c) } }
            S::PoolEnter { pos, .. } => self.splash(pos, 0.45), S::PoolLeave { pos, .. } => self.ripple(pos, (0.2, 1.1), 0.06, 0.4, 1.0),
            S::PoolPulse { pos, .. } => { self.ripple(pos, (0.25, 1.4), 0.07, 0.5, 0.9); self.motes(pos, 7.0, 0.45) }
            S::PoolFull { pos, .. } => { self.motes(pos, 16.0, 0.55); self.lights.add(pos + up, 3.5, hex(AQUA, 2.6), 0.35) }
            S::CellBurst { pos, radius, .. } => { let r = radius.clamp(0.5, 12.0); self.flash(spr::SHIELD_WEB, pos + up * 0.4, (0.5, 1.5), 0.2, hex(AQUA, 2.4), 0.8); self.lights.add(pos + up * 0.5, r + 2.0, hex(AQUA, 5.0), 0.35); self.ripple(pos + up * 0.03, (0.3, r), 0.13, 0.55, 0.55);
                for _ in 0..self.n(16.0, pos) { let v = (self.sph() + up * 0.7) * self.r(2.0, 5.5); let z = self.r(0.05, 0.13); self.shard(pos + up * 0.4, v, z, 0.6, 2.4) } for _ in 0..self.n(18.0, pos) { let v = cone(&mut self.rng, up, 0.8) * self.r(2.0, 5.0); let z = self.r(0.03, 0.07); let c = hex(AQUA, 1.2); let s = Spawn { pos: pos + up * 0.3, vel: v, size: (z, z * 0.6), life: 0.8, col: (c, c), sprite: spr::DROPLET, lit: 0.6, soft: 0.0, accel: -11.0, stretch: Stretch::Vel(0.03, z, z * 3.4), hit: Hit::Die, floor: pos.y, ..Default::default() }; self.pool.add(&s) } }
            S::LineAttach { pos, .. } => self.grind(pos, 5.0), S::LineBlocked { pos, .. } => self.grind(pos, 10.0), S::LineSnap { pos, .. } => self.grind(pos, 18.0),
            S::EatStart { .. } | S::EatStop { .. } | S::FuelAlarm { .. } | S::RefuelStart { .. } | S::RefuelStop { .. } => {}
            S::LineRelease { pos, vel, .. } => {
                let violet = hex(0xB068FF, 1.0);
                for h in [0.25, 0.85, 1.4] {
                    self.flash(spr::RING, pos + Vec3::Y * h + vel * 0.03, (0.4, 1.9), 0.42, violet * 2.2, 0.85);
                }
            }
            S::LureDown { .. } | S::FishNibble { .. } | S::FishBite { .. } | S::FishHook { .. } | S::FishPull { .. } | S::FishLost { .. } | S::FishLanded { .. } => self.fishing(e),
            _ => {}
        }
    }
    fn motes(&mut self, p: Vec3, n: f32, r: f32) { for i in 0..self.n(n, p) { let g = i as f32 * 2.4; let h = self.r(0.1, 1.2); let z = self.r(0.05, 0.11); let v = Vec3::Y * self.r(0.9, 1.9); let s = Spawn { pos: p + vec3(g.cos() * r, h, g.sin() * r), vel: v, size: (z, z * 0.3), life: 0.7, col: (hex(AQUA, 4.0), hex(CYAN, 2.6)), sprite: spr::SPARKLE, additive: 1.0, soft: 0.0, fade: (0.15, 0.5), ..Default::default() }; self.pool.add(&s) } }
    fn grind(&mut self, p: Vec3, n: f32) { for _ in 0..self.n(n, p) { let v = (self.sph() + Vec3::Y * 0.3) * self.r(1.5, 5.0); self.spark(p, v, 0.024, 0.35, hex(0xFFC46A, 7.0), -10.0) } }
}
