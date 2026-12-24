//! People in the water: plunge, strokes, wake, ripples, wading, and the wet person afterwards.
//! Everything that lies on the surface is drawn as flat strips. A `Decal` cannot do it: decals are part of the opaque pass and would lie on the bed.
use crate::{sim::*, *};
use pal_core::{math::{saturate, smoothstep}, water::{SwimState, WaterEvent}};
use std::{collections::VecDeque, f32::consts::TAU};

/// One person, once per frame before `Fx::update`. Send everybody who is near the camera, dry or not: whoever was in the water stays wet for a while.
#[derive(Clone, Copy, Debug)]
pub struct Swimmer { pub actor: ActorId, /// feet
    pub pos: Vec3, pub vel: Vec3, pub yaw: f32, pub swim: SwimState,
    /// drawn hands (left, right) in world space when the app has them; otherwise estimated from yaw
    pub hands: Option<[Vec3; 2]> }
/// `trail`: point on the path, sideways drift, age, strength
pub(crate) struct Soaked { s: Swimmer, seen: bool, idle: f32, /// 0..1, dries in `DRY` seconds
    wet: f32, bob: f32, walk: f32, acc: [f32; 3], trail: VecDeque<(Vec3, Vec3, f32, f32)> }
/// An expanding ripple. `open` < 1 leaves only the part of the circle that faces `dir`.
#[derive(Clone, Copy)]
pub(crate) struct Ripple { c: Vec3, r: (f32, f32), w: f32, a: f32, age: f32, life: f32, dir: Vec3, open: f32, seed: f32 }
const DRY: f32 = 9.0; const MAX_RIPPLES: usize = 160; const MAX_SOAKED: usize = 40; const WAKE_SECS: f32 = 1.25;
pub(crate) fn sane(e: &WaterEvent) -> bool { match *e { WaterEvent::Enter { pos, speed, .. } => ok(pos) && speed.is_finite(), WaterEvent::Exit { pos, .. } => ok(pos), WaterEvent::Stroke { pos, effort, .. } => ok(pos) && effort.is_finite() } }
fn foam() -> Vec3 { hex(0xEAF6F5, 1.06) }
/// the trough behind a crest
fn deep() -> Vec3 { hex(0x0F5F74, 0.8) }
impl Soaked { fn tick(&mut self, i: usize, n: f32) -> usize { self.acc[i] = (self.acc[i] + n.max(0.0)).min(8.0); let k = self.acc[i] as usize; self.acc[i] -= k as f32; k } }

impl Fx {
    pub fn swimmer(&mut self, s: &Swimmer) {
        let w = s.swim; if !(ok(s.pos) && ok(s.vel) && s.yaw.is_finite() && [w.phase, w.effort, w.depth, w.level].iter().all(|x| x.is_finite()) && s.hands.is_none_or(|h| ok(h[0]) && ok(h[1]))) { return }
        if let Some(f) = self.facing.iter_mut().find(|f| f.0 == s.actor) { f.1 = s.yaw } else { if self.facing.len() >= 64 { self.facing.remove(0); } self.facing.push((s.actor, s.yaw)) }
        if let Some(c) = self.soaked.iter_mut().find(|c| c.s.actor == s.actor) { c.s = *s; c.seen = true; c.idle = 0.0 }
        else if w.depth > 0.03 && self.soaked.len() < MAX_SOAKED { self.soaked.push(Soaked { s: *s, seen: true, idle: 0.0, wet: 0.0, bob: 0.0, walk: 0.0, acc: [0.0; 3], trail: VecDeque::new() }) }
    }
    /// Height of the surface around somebody, if he stands or swims in water.
    pub(crate) fn surface_at(&self, a: ActorId) -> Option<f32> { self.soaked.iter().find(|c| c.s.actor == a && c.s.swim.depth > 0.03).map(|c| c.s.swim.level) }
    pub(crate) fn wetness(&self, a: ActorId) -> f32 { self.soaked.iter().find(|c| c.s.actor == a && c.s.swim.depth <= 0.03).map_or(0.0, |c| c.wet) }
    /// A plunge is announced by `Enter` and by `Land`; whichever comes first is drawn.
    pub(crate) fn plunge(&mut self, a: ActorId, p: Vec3, speed: f32) {
        let t = self.time; if let Some(x) = self.plunged.iter_mut().find(|x| x.0 == a) { if (t - x.1).abs() < 0.25 { return } x.1 = t } else { if self.plunged.len() > 100 { self.plunged.remove(0); } self.plunged.push((a, t)) }
        if self.dist(p) > 160.0 { return } let k = saturate(speed / 16.0); let c = foam();
        if speed < 1.5 { self.ripple(p, (0.3, 1.5), 0.07, 0.4, 1.3); return }
        // the crown: sheets of water leaning outwards, uneven, tallest a moment after the body went through
        let h = 0.55 + 1.9 * k; let m = self.n(4.0 + 2.0 * k, p).max(4); let a0 = self.r(0.0, TAU);
        for i in 0..m { let a = a0 + (i as f32 + self.r(-0.3, 0.3)) / m as f32 * TAU; let u = vec3(a.cos(), 0.0, a.sin()); let l = h * self.r(0.6, 1.1); let w = l * self.r(1.1, 1.5); let life = self.r(0.42, 0.62) + 0.15 * k; let s = Spawn { pos: p + u * (0.22 + 0.2 * k) - Vec3::Y * 0.06, vel: u * (0.5 + 1.1 * k), delay: self.r(0.0, 0.04), size: (w * 0.5, w), life, col: (c, c), alpha: 0.9, sprite: spr::SPLASH, lit: 1.0, ease: 3.0, fade: (0.0, 0.35), drag: 1.5, soft: 0.1, stretch: Stretch::Anchored((Vec3::Y + u * 0.45) * l, 0.2, 1.0), ..Default::default() }; self.pool.add(&s) }
        // the column that shoots up when the hole closes
        if k > 0.3 { let l = h * 1.15; let s = Spawn { pos: p, delay: 0.16, size: (0.22, 0.5 + 0.4 * k), life: 0.6, col: (c, c), alpha: 0.8, sprite: spr::SPLASH, lit: 1.0, ease: 3.0, fade: (0.0, 0.3), stretch: Stretch::Anchored(Vec3::Y * l, 0.15, 1.0), ..Default::default() }; self.pool.add(&s) }
        for _ in 0..self.n(4.0 + 6.0 * k, p) { let o = self.rng.in_disc() * (0.3 + 0.4 * k); let z = 0.35 + 0.7 * k; let v = vec3(o.x * 1.6, self.r(1.0, 2.6) * (0.6 + k), o.y * 1.6); let s = Spawn { accel: -5.0, fade: (0.05, 0.2), ..self.puff(p + vec3(o.x, 0.1, o.y), v, (z * 0.5, z * 1.5), 0.7, (c, c), 0.34) }; self.pool.add(&s) }
        for _ in 0..self.n(12.0 + 34.0 * k, p) { let v = cone(&mut self.rng, Vec3::Y, 0.75) * self.r(1.6, 3.6 + 4.5 * k); self.drop(p, v, 1.0 + 0.5 * k) }
        for _ in 0..self.n(3.0 + 5.0 * k, p) { let o = self.rng.in_disc() * (0.4 + 0.7 * k); self.foam_patch(p + vec3(o.x, 0.0, o.y), vec3(o.x, 0.0, o.y) * 0.7, 0.5 + 0.6 * k, 1.6 + k, 0.5) }
        let r = 1.6 + 2.6 * k; self.ripple(p, (0.35, r), 0.12 + 0.08 * k, 0.6, 1.3 + 0.5 * k); self.ripple_in(p, 0.22, (0.3, r * 0.75), 0.08, 0.45, 1.5 + 0.5 * k); self.ripple_in(p, 0.5, (0.2, r * 0.5), 0.06, 0.3, 1.5);
    }
    pub(crate) fn water_event(&mut self, e: &WaterEvent) {
        match *e {
            WaterEvent::Enter { actor, pos, speed } => self.plunge(actor, pos, speed.max(0.0)),
            WaterEvent::Exit { pos, jumped, .. } => { if self.dist(pos) > 90.0 { return } self.ripple(pos, (0.35, 1.7), 0.08, 0.4, 1.2); if jumped { for _ in 0..self.n(16.0, pos) { let v = cone(&mut self.rng, Vec3::Y, 0.4) * self.r(1.5, 4.2); let o = self.sph() * 0.25; self.drop(pos + vec3(o.x, 0.0, o.z), v, 1.0) } } }
            WaterEvent::Stroke { actor, pos, left, effort } => {
                if self.dist(pos) > 80.0 { return } let k = saturate(effort); let who = self.soaked.iter().find(|c| c.s.actor == actor).map(|c| c.s); let p = who.and_then(|s| s.hands).map(|h| h[!left as usize]).filter(|h| h.distance(pos) < 1.6).map_or(pos, |h| vec3(h.x, pos.y, h.z));
                let v = who.map_or(Vec3::ZERO, |s| vec3(s.vel.x, 0.0, s.vel.z)); let f = v.normalize_or(who.map_or(-Vec3::Z, |s| Quat::from_rotation_y(s.yaw) * -Vec3::Z)); let c = foam();
                // the breaststroke parts the water, the crawl cuts and throws it
                self.ripple(p, (0.08, 0.55 + 0.35 * k), 0.05, 0.3 + 0.15 * k, 0.9); if k < 0.3 { return }
                let l = 0.2 + 0.4 * k; let s = Spawn { pos: p - Vec3::Y * 0.03, vel: v * 0.5, size: (l * 0.6, l * 1.1), life: 0.3, col: (c, c), alpha: 0.8 * k, sprite: spr::SPLASH, lit: 1.0, ease: 3.0, fade: (0.0, 0.35), stretch: Stretch::Anchored((Vec3::Y + f * 0.5) * l, 0.25, 1.0), ..Default::default() }; self.pool.add(&s);
                for _ in 0..self.n(3.0 + 7.0 * k, p) { let d = cone(&mut self.rng, (Vec3::Y + f * 0.7).normalize_or(Vec3::Y), 0.5) * self.r(1.0, 2.6) * (0.6 + 0.5 * k); self.drop(p, d + v * 0.4, 0.75) }
                self.foam_patch(p, v * 0.15, 0.3 + 0.2 * k, 1.1, 0.3 * k);
            }
        }
    }
    pub(crate) fn step_water(&mut self, dt: f32) {
        let mut all = std::mem::take(&mut self.soaked);
        all.retain_mut(|c| { if !std::mem::take(&mut c.seen) { c.idle += dt; if c.idle > 1.0 { return false } } else if dt > 0.0 { self.person(c, dt) } self.wake_of(c, dt); c.s.swim.depth > 0.03 || c.wet > 0.0 || !c.trail.is_empty() });
        self.soaked = all;
        let mut rs = std::mem::take(&mut self.ripples); rs.retain_mut(|r| { if r.age >= 0.0 { self.draw_ripple(r) } r.age += dt; r.age < r.life }); self.ripples = rs;
    }
    fn person(&mut self, c: &mut Soaked, dt: f32) {
        let s = c.s; let w = s.swim; let d = self.dist(s.pos); let v = vec3(s.vel.x, 0.0, s.vel.z); let sp = v.length(); let f = v.normalize_or(Quat::from_rotation_y(s.yaw) * -Vec3::Z); let up = Vec3::Y; let top = vec3(s.pos.x, w.level, s.pos.z);
        if w.depth > 0.03 { c.wet = (c.wet + dt * 3.0).min(saturate(w.depth / 0.7).max(c.wet)) } else { c.wet = (c.wet - dt / DRY).max(0.0) } if d > 90.0 { return }
        if w.afloat {
            // treading: a ripple leaves the shoulders with every half turn of the arms
            let still = 1.0 - smoothstep(0.4, 1.4, sp); c.bob += dt; if still > 0.3 && c.bob > 0.85 { c.bob = 0.0; let o = f.cross(up) * self.r(-0.12, 0.12); self.ripple(top + o, (0.3, 1.35), 0.06, 0.34 * still, 1.7) }
            // the kick churns behind a swimmer
            let kick = smoothstep(0.35, 1.0, w.effort) * smoothstep(0.8, 2.5, sp); for _ in 0..c.tick(0, dt * 16.0 * kick) { let o = f.cross(up) * self.r(-0.2, 0.2); let q = top - f * self.r(1.0, 1.35) + o; self.foam_patch(q, v * 0.1 + o * 0.5, 0.34, 1.3, 0.42 * kick) }
            for _ in 0..c.tick(1, dt * 16.0 * kick) { let p = top - f * self.r(1.0, 1.4); let u = cone(&mut self.rng, up, 0.6) * self.r(0.8, 2.3); self.drop(p, u + v * 0.3, 0.7) }
        } else if w.depth > 0.03 {
            // wading: rings from the shins, then a crest in front of the thighs, more water moved the deeper it is
            let deep = saturate(w.depth / 1.1); c.walk += sp * dt; if sp > 0.4 && c.walk > 1.35 { c.walk = 0.0; let side = f.cross(up) * if self.rng.chance(0.5) { 0.12 } else { -0.12 }; self.ripple(top + side, (0.12 + 0.12 * deep, 0.55 + 0.9 * deep), 0.05 + 0.04 * deep, 0.28 + 0.2 * deep, 1.0 + 0.4 * deep) }
            let push = (0.35 + 0.65 * deep) * smoothstep(1.0, 4.0, sp); for _ in 0..c.tick(0, dt * 7.0 * push) { self.arc(top + f * 0.12, (0.26, 0.5 + 0.25 * deep), 0.08, 0.45 * push, 0.45, f, 0.42) }
            for _ in 0..c.tick(1, dt * 22.0 * smoothstep(1.5, 5.0, sp) * (1.0 - 0.5 * deep)) { let o = self.sph() * 0.16; let u = f * sp * self.r(0.3, 0.7) + up * self.r(0.8, 2.3) + o * 5.0; self.drop(top + vec3(o.x, 0.0, o.z), u, 0.75) }
        }
        // running off: a stream at first, then single drops from hands and hem
        let run = c.wet * c.wet * (1.0 - saturate(w.depth)); if run > 0.02 && !w.afloat { for _ in 0..c.tick(2, dt * 46.0 * run) { let h = self.r(0.35, 1.35); let a = self.r(0.0, TAU); let hand = self.rng.chance(0.3); let q = match s.hands { Some(h) if hand => h[self.rng.below(2) as usize], _ => s.pos + vec3(a.cos() * 0.24, h, a.sin() * 0.24) }; let z = self.r(0.016, 0.03); let k = Spawn { pos: q, vel: v * 0.85 - up * 0.3, size: (z, z * 0.8), life: 0.6, col: (foam() * 0.95, foam() * 0.95), alpha: 0.85, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -9.8, stretch: Stretch::Vel(0.03, z * 1.5, z * 6.0), hit: Hit::Die, floor: s.pos.y, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&k) } }
    }
    /// Two arms that leave the shoulders and drift apart: one V, not a row of puffs.
    fn wake_of(&mut self, c: &mut Soaked, dt: f32) {
        for q in &mut c.trail { q.2 += dt } while c.trail.front().is_some_and(|q| q.2 > WAKE_SECS) { c.trail.pop_front(); }
        let s = c.s; let v = vec3(s.vel.x, 0.0, s.vel.z); let sp = v.length(); let k = smoothstep(0.8, 3.0, sp) * smoothstep(0.15, 0.9, s.swim.depth); let head = vec3(s.pos.x, s.swim.level + 0.015, s.pos.z);
        if c.idle == 0.0 && k > 0.01 && dt > 0.0 && c.trail.back().is_none_or(|q| q.0.distance(head) > 0.22) { c.trail.push_back((head, v.normalize_or(Vec3::X).cross(Vec3::Y) * (0.32 + 0.1 * sp), 0.0, k)); if c.trail.len() > 40 { c.trail.pop_front(); } }
        if self.dist(s.pos) > 90.0 { return }
        // Broken water, not a ruled line: each arm is a row of soft crests that wander, come in clumps with gaps, and open up as they die. The pattern hangs on the place, so nothing flickers.
        let near = |p: Vec3, c: Vec3| smoothstep(1.2, 2.8, p.distance(c));
        for m in [1.0f32, -1.0] { let mut a: Option<(Vec3, f32, f32)> = None; for q in c.trail.iter().rev() {
            let t = q.2 / WAKE_SECS; let u = q.0.x * 2.9 + q.0.z * 3.7 + m * 1.3; let wob = (u * 1.7).sin() * 0.6 + (u * 4.1 + 1.0).sin() * 0.4; let clump = 0.5 + 0.5 * ((u * 2.3 + 0.7).sin() * 0.6 + (u * 5.3).sin() * 0.4);
            let out = q.1.normalize_or(Vec3::X); let b = q.0 + (q.1 * q.2 * (1.0 - 0.3 * t) + out * (0.2 + wob * (0.03 + 0.14 * t))) * m; let gate = smoothstep(0.1 + 0.55 * t, 0.45 + 0.5 * t, clump) * q.3;
            if let Some((p, pt, pg)) = a { if p.distance(b) < 2.0 { let (t, g) = ((t + pt) * 0.5, (gate + pg) * 0.5); let k = 0.62 * g * smoothstep(0.0, 0.05, t) * (1.0 - t).powf(1.3) * near(b, self.cam.pos); let w = (0.06 + 0.1 * t) * (0.7 + 0.6 * clump);
                self.crest(p, b, w, k); if t < 0.55 { let i = out * m * (-0.16 - 0.2 * t); self.crest(p + i, b + i * (1.0 + 0.4 * wob), w * 0.55, k * 0.5 * (1.0 - clump)) } } }
            a = Some((b, t, gate)) } }
    }
    /// One soft crest of foam lying on the water between two points; it reaches past both, so neighbours melt together.
    pub(crate) fn crest(&mut self, a: Vec3, b: Vec3, w: f32, alpha: f32) {
        let v = b - a; let l = v.length(); if l < 1e-3 || alpha < 0.006 { return } let d = v / l; let m = (a + b) * 0.5; let e = self.cam.pos - m; let e = e - d * e.dot(d); let w = (w * 2.0 * (e.y.abs() / e.length().max(1e-3)).max(0.12)).min(l * 0.9); let st = d * l * 2.3; let c = foam();
        if let Some(z) = self.view.depth(m, l) { self.now.push((z, Particle { pos: m.to_array(), size: w, color: [c.x, c.y, c.z, alpha], stretch: st.to_array(), rot: 0.0, sprite: spr::GLOW, additive: 0.1, lit: 1.0, soft: 0.0 })) }
    }
    /// A strip that lies flat on the surface. Particles turn to the camera, so the width is reduced to what a flat strip would show from here.
    fn strip(&mut self, a: Vec3, b: Vec3, w: f32, alpha: f32, c: Vec3) {
        let v = b - a; let l = v.length(); if l < 1e-3 || alpha < 0.004 { return } let d = v / l; let m = (a + b) * 0.5; let e = self.cam.pos - m; let e = e - d * e.dot(d); let w = (w * (e.y.abs() / e.length().max(1e-3)).max(0.12)).min(l * 0.9); let alpha = alpha * smoothstep(0.4, 1.4, self.dist(m)); let st = d * l * 1.075;
        if let Some(z) = self.view.depth(m, l) { self.now.push((z, Particle { pos: m.to_array(), size: w, color: [c.x, c.y, c.z, alpha], stretch: st.to_array(), rot: 0.0, sprite: spr::VEIL, additive: 0.1, lit: 1.0, soft: 0.0 })) }
    }
    pub(crate) fn ripple(&mut self, c: Vec3, r: (f32, f32), w: f32, a: f32, life: f32) { self.ripple_in(c, 0.0, r, w, a, life) }
    pub(crate) fn ripple_in(&mut self, c: Vec3, delay: f32, r: (f32, f32), w: f32, a: f32, life: f32) { let seed = self.r(0.0, TAU); self.add_ripple(Ripple { c: c + Vec3::Y * 0.015, r, w, a, age: -delay, life, dir: Vec3::X, open: 1.0, seed }) }
    fn arc(&mut self, c: Vec3, r: (f32, f32), w: f32, a: f32, life: f32, dir: Vec3, open: f32) { let seed = self.r(0.0, TAU); self.add_ripple(Ripple { c: c + Vec3::Y * 0.02, r, w, a, age: 0.0, life, dir, open, seed }) }
    fn add_ripple(&mut self, r: Ripple) { if self.ripples.len() < MAX_RIPPLES && self.dist(r.c) < 120.0 { self.ripples.push(r) } }
    fn draw_ripple(&mut self, q: &Ripple) {
        let t = q.age / q.life; let e = 1.0 - (1.0 - t) * (1.0 - t); let r = math::lerp(q.r.0, q.r.1, e); let d = self.dist(q.c); if self.view.depth(q.c, r * 2.0).is_none() { return }
        let n = ((18.0 + 12.0 * r) * (1.0 - smoothstep(12.0, 70.0, d) * 0.6) * q.open).clamp(5.0, 72.0) as usize; let base = q.dir.z.atan2(q.dir.x); let span = TAU * q.open; let fade = smoothstep(0.0, 0.08, t) * (1.0 - t).powf(1.3); let w = (q.w * (1.2 + 0.4 * t)).min(0.115); let w = if q.w >= 0.1 { w.max((d * 0.0035).min(0.3)) } else { w };
        // never a perfect circle: the radius wanders a little and the crest breaks up as it dies
        let at = |i: usize| { let a = base - span * 0.5 + span * i as f32 / n as f32; let k = 1.0 + 0.022 * (a * 2.0 + q.seed).sin() + 0.012 * (a * 5.0 - q.seed * 2.0).sin(); (q.c + vec3(a.cos(), 0.0, a.sin()) * r * k, a) };
        for i in 0..n { let (a, u) = at(i); let (b, _) = at(i + 1); let broken = saturate(0.5 + 0.75 * (u * 2.0 + q.seed * 3.0).sin() * (u * 3.0 + q.seed).cos()); let ends = if q.open < 1.0 { let x = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0; 1.0 - x * x } else { 1.0 }; let k = q.a * fade * ends * math::lerp(1.0, broken, 0.5 + 0.5 * t); let g = |p: Vec3| q.c + (p - q.c) * (1.0 - 1.1 * w / r.max(w * 1.5)); self.strip(g(a), g(b), w * 1.3, k * 0.55, deep()); self.strip(a, b, w, k, foam()) }
    }
    fn drop(&mut self, p: Vec3, v: Vec3, k: f32) { let z = self.r(0.025, 0.065) * k; let c = foam(); let s = Spawn { pos: p + Vec3::Y * 0.03, vel: v, size: (z, z * 0.7), life: 1.1, col: (c, c), alpha: 0.95, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -11.5, stretch: Stretch::Vel(0.03, z, z * 3.4), hit: Hit::Die, floor: p.y, ..Default::default() }; self.pool.add(&s) }
    /// A good fishing spot: slow rings, bubbles, now and then a fish that rises, and its shadow. `n` = how many rings, bubbles and rises start in this frame.
    pub(crate) fn good_water(&mut self, a: pal_core::sandbox::Ambience, n: [usize; 3], d: f32) {
        let r = (a.size * 0.5).clamp(0.5, 6.0); let k = 0.45 + 0.55 * a.k; let c = foam();
        for _ in 0..n[0] { let o = self.rng.in_disc() * r * 0.45; let p = a.pos + vec3(o.x, 0.0, o.y); let to = r * self.r(0.55, 0.95); self.ripple(p, (0.15, to), 0.1, 0.5 * k, 3.4) }
        // from afar flat rings are only a hair line: the small jump of water is what tells the place
        for _ in 0..n[2] { let o = self.rng.in_disc() * r * 0.6; let p = a.pos + vec3(o.x, 0.0, o.y); let h = self.r(0.32, 0.45) * (1.0 + smoothstep(20.0, 60.0, d) * 1.3); self.splash(p, h); self.ripple_in(p, 0.25, (0.1, 0.9), 0.08, 0.4 * k, 1.8) }
        if d > 45.0 { return }
        for _ in 0..n[1] { let o = self.rng.in_disc() * r * 0.5; let p = a.pos + vec3(o.x, 0.02, o.y); let z = self.r(0.03, 0.07); let s = Spawn { pos: p, size: (z * 0.3, z), life: 0.6, col: (c, c), alpha: 0.7, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, ease: 2.0, fade: (0.2, 0.9), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s); self.ripple_in(p, 0.6, (0.03, 0.22), 0.03, 0.35, 0.7) }
        // the shadow crosses the spot on a bend every nine seconds: three pieces of a body, thickest in front
        let t = (self.time / 9.0 + (a.key % 97) as f32 * 0.37).fract() / 0.4; if t >= 1.0 { return } let turn = (a.key % 13) as f32 + (self.time / 9.0).floor() * 2.4; let show = smoothstep(0.0, 0.2, t) * smoothstep(1.0, 0.8, t) * smoothstep(45.0, 30.0, d) * k * smoothstep(0.08, 0.3, (self.cam.pos.y - a.pos.y) / d.max(0.1));
        let at = |t: f32| { let g = turn + (t - 0.5) * 1.5; let u = (t - 0.5) * 1.5 * r; a.pos + vec3(g.cos() * u + (g * 0.7).sin() * r * 0.2, 0.01, g.sin() * u) };
        for (i, w) in [0.4, 0.54, 0.3].into_iter().enumerate() { let q = t - i as f32 * 0.17 / r; let (p, f) = (at(q), (at(q + 0.02) - at(q)).normalize_or(Vec3::X)); self.draw(p, w, spr::GLOW_CORE, deep() * 0.3, 0.8 * show, 0.0, f * 0.62, 0.0) }
    }
    pub(crate) fn fishing(&mut self, e: &pal_core::sandbox::SandboxEvent) {
        use pal_core::sandbox::SandboxEvent as S; let up = Vec3::Y;
        match *e {
            S::LureDown { pos, water: true, .. } => self.splash(pos, 0.22),
            S::LureDown { pos, .. } => for _ in 0..self.n(4.0, pos) { let v = self.sph() * 0.6 + up * 0.3; self.dust(pos + up * 0.04, v, (0.06, 0.22), 0.4, hex(0xC8BFA4, 1.0), 0.35) },
            S::FishNibble { pos, .. } => self.ripple(pos, (0.04, 0.4), 0.05, 0.5, 0.8),
            // press now: the only plop with a crown and two rings
            S::FishBite { pos, .. } => { self.splash(pos, 0.62); self.ripple_in(pos, 0.14, (0.1, 1.2), 0.1, 0.6, 1.1); for _ in 0..self.n(7.0, pos) { let v = cone(&mut self.rng, up, 0.6) * self.r(1.8, 3.4); self.drop(pos, v, 1.0) } }
            S::FishHook { pos, .. } => { self.splash(pos, 0.4); self.foam_patch(pos, Vec3::ZERO, 0.4, 1.0, 0.4) }
            S::FishPull { pos, .. } => { let a = self.r(0.0, TAU); let side = vec3(a.cos(), 0.0, a.sin()); for _ in 0..self.n(11.0, pos) { let v = cone(&mut self.rng, (up + side * 0.8).normalize_or(up), 0.35) * self.r(1.6, 3.8); self.drop(pos, v, 0.9) } self.arc(pos, (0.12, 0.8), 0.09, 0.6, 0.7, side, 0.45); self.foam_patch(pos, side * 0.4, 0.35, 0.9, 0.4) }
            S::FishLanded { pos, .. } => { self.splash(pos, 1.15); self.ripple_in(pos, 0.18, (0.3, 2.3), 0.11, 0.55, 1.6); self.foam_patch(pos, Vec3::ZERO, 0.9, 1.6, 0.5); for _ in 0..self.n(16.0, pos) { let v = cone(&mut self.rng, up, 0.5) * self.r(2.4, 5.2); self.drop(pos, v, 1.1) } }
            // it turns and is gone: two curls that chase each other, no crown
            S::FishLost { pos, .. } => { let a = self.r(0.0, TAU); let u = vec3(a.cos(), 0.0, a.sin()); for (s, r) in [(1.0, 0.45), (-1.0, 0.45), (1.0, 0.2)] { self.arc(pos + u * s * 0.08, (r * 0.4, r * 1.3), 0.07, 0.55, 0.9, u * s, 0.38) } }
            _ => {}
        }
    }
    /// Foam on the surface: a few short broken curls that open and thin out. Flat, so never a puff standing on the water.
    fn foam_patch(&mut self, p: Vec3, v: Vec3, z: f32, life: f32, a: f32) { for _ in 0..3 { let u = self.r(0.0, TAU); let o = self.rng.in_disc() * z * 0.5; let r = z * self.r(0.25, 0.7); let (w, l, open) = (self.r(0.035, 0.07), life * self.r(0.7, 1.2), self.r(0.16, 0.42)); let k = a * self.r(0.7, 1.2); self.arc(p + vec3(o.x, 0.0, o.y) + v * 0.2, (r * 0.7, r * 1.35), w, k, l, vec3(u.cos(), 0.0, u.sin()), open) } }
}
