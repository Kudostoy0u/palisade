//! Pooled particle simulation (hot data split into flat arrays), tracers, transient lights, decals.
use crate::atlas::spr;
use pal_core::math::{lerp, smoothstep, Rng};
use pal_core::{scene::*, *};

/// Hard particle cap, simulated and submitted.
pub const MAX_PARTICLES: usize = 12_000;
pub const MAX_LIGHTS: usize = 32;
pub const MAX_DECALS: usize = 224;
/// Tyre marks have their own ring, so a drifting truck cannot wipe the bullet holes.
pub const MAX_MARKS: usize = 144;
const MAX_TRACERS: usize = 160;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stretch { /// camera-facing quad
    None, /// along velocity: length = clamp(speed * k, min, max)
    Vel(f32, f32, f32), /// constant world vector (length = full quad length)
    Fixed(Vec3), /// like Fixed but `pos` is the tail end; length grows from .1 to .2 times the vector over life
    Anchored(Vec3, f32, f32) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit { None, /// restitution
    Bounce(f32), /// disappears on touching the ground
    Die }
/// Drop order when the pool fills up: ambience first, gameplay-critical last.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Prio { Ambient, Normal, High }

/// Spawn description. `Default` is an invisible-safe neutral particle; use struct update syntax.
#[derive(Clone, Copy, Debug)]
pub struct Spawn {
    pub pos: Vec3, pub vel: Vec3, pub life: f32, /// seconds before it appears
    pub delay: f32,
    /// full width in metres, start -> end
    pub size: (f32, f32), /// 1 = linear, 2..3 = fast start then settle
    pub ease: f32,
    /// linear HDR, start -> end
    pub col: (Vec3, Vec3), pub alpha: f32, /// fraction of life spent fading in / fraction at which fading out starts
    pub fade: (f32, f32),
    pub rot: f32, pub spin: f32, pub sprite: u32, pub additive: f32, pub lit: f32, pub soft: f32,
    /// 1/s velocity damping (towards wind * `wind`), m/s^2 upward acceleration (negative falls), random swirl m/s
    pub drag: f32, pub accel: f32, pub wind: f32, pub swirl: f32,
    pub stretch: Stretch, pub hit: Hit, /// raise the collision floor above terrain (standing on a building)
    pub floor: f32, pub prio: Prio, /// > 0: gone at a third of this many metres from the lens and whole beyond it, for what would stand between the player and himself
    pub lens: f32,
}
impl Default for Spawn {
    fn default() -> Self { Spawn { pos: Vec3::ZERO, vel: Vec3::ZERO, life: 1.0, delay: 0.0, size: (0.1, 0.1), ease: 1.0, col: (Vec3::ONE, Vec3::ONE), alpha: 1.0, fade: (0.0, 0.6), rot: 0.0, spin: 0.0, sprite: spr::GLOW, additive: 0.0, lit: 0.0, soft: 0.2, drag: 0.0, accel: 0.0, wind: 0.0, swirl: 0.0, stretch: Stretch::None, hit: Hit::None, floor: f32::MIN, prio: Prio::Normal, lens: 0.0 } }
}

#[derive(Clone, Copy)]
struct Look { lens: f32, c0: Vec3, s0: f32, c1: Vec3, s1: f32, alpha: f32, fin: f32, fout: f32, ease: f32, st: [f32; 3], mode: u8, hit: u8, prio: u8, sprite: u8, add: f32, lit: f32, soft: f32, floor: f32, grow: [f32; 2], /// 1 when there is no fade-in: full alpha at age 0
    instant: f32 }
#[derive(Clone, Copy)]
struct Dyn { age: f32, inv_life: f32, drag: f32, accel: f32, wind: f32, swirl: f32, bounce: f32, ground: f32 }

#[derive(Default)]
pub struct Pool { /// detail minus one, see [`Pool::add`], and what is left over from the last particle
    pub extra: f32, owed: f32,
    pos: Vec<Vec4>, vel: Vec<Vec4>, dy: Vec<Dyn>, look: Vec<Look>, frame: u32, evict: usize }

/// View parameters used for culling and depth sorting.
#[derive(Clone, Copy)]
pub struct View { pub pos: Vec3, pub fwd: Vec3, sin: f32, cos: f32 }
impl View {
    pub fn new(c: &Camera) -> View { let t = (c.fov_y * 0.5).tan(); let h = (t * (1.0 + 2.4f32 * 2.4).sqrt()).atan(); View { pos: c.pos, fwd: c.fwd(), sin: h.sin(), cos: h.cos() } }
    /// Depth along the view axis if a sphere at `p` may be visible.
    #[inline] pub fn depth(&self, p: Vec3, r: f32) -> Option<f32> {
        let d = p - self.pos; let z = d.dot(self.fwd); if z < -r { return None } let lat2 = d.length_squared() - z * z;
        // sphere vs cone: distance outside the cone side must stay below r
        let lat = lat2.max(0.0).sqrt(); if lat * self.cos - z * self.sin > r { None } else { Some(z) }
    }
}

impl Pool {
    pub fn new() -> Pool { let mut p = Pool::default(); p.pos.reserve(MAX_PARTICLES); p.vel.reserve(MAX_PARTICLES); p.dy.reserve(MAX_PARTICLES); p.look.reserve(MAX_PARTICLES); p }
    pub fn len(&self) -> usize { self.pos.len() }
    pub fn is_empty(&self) -> bool { self.pos.is_empty() }
    pub fn clear(&mut self) { self.pos.clear(); self.vel.clear(); self.dy.clear(); self.look.clear() }
    /// Chips, sparks, leaves and motes come in the chosen number. Everything that can hide somebody or tells the player something (smoke, dust, flashes, tracers, foam,
    /// spent cases, whatever is `Prio::High`) is the same at every setting.
    pub fn add(&mut self, s: &Spawn) {
        if self.extra == 0.0 || !decorates(s) { return self.put(s) }
        self.owed += 1.0 + self.extra; if self.owed >= 1.0 { self.owed -= 1.0; self.put(s) }
        // the additional one flies another way; only what drifts on the wind may also start elsewhere, a spark of a locker stays at the locker
        if self.owed >= 1.0 { self.owed -= 1.0; let drifts = s.prio == Prio::Ambient && s.wind > 0.0; if !drifts && s.vel.length_squared() < 1e-4 { return } let a = Vec2::from_angle(self.pos.len() as f32 * 2.4); let (x, z) = (s.vel.x * a.x - s.vel.z * a.y, s.vel.x * a.y + s.vel.z * a.x);
            self.put(&Spawn { pos: if drifts { s.pos + vec3(a.x, 0.3 * a.y, a.y) * 1.4 } else { s.pos }, vel: vec3(x, s.vel.y * 0.85, z), rot: s.rot + 2.1, ..*s }) }
    }
    fn put(&mut self, s: &Spawn) {
        let n = self.pos.len(); let cap = match s.prio { Prio::Ambient => MAX_PARTICLES * 55 / 100, Prio::Normal => MAX_PARTICLES * 9 / 10, Prio::High => MAX_PARTICLES };
        let (mode, st) = match s.stretch { Stretch::None => (0, [0.0; 3]), Stretch::Vel(k, a, b) => (1, [k, a, b]), Stretch::Fixed(v) => (2, v.to_array()), Stretch::Anchored(v, ..) => (3, v.to_array()) }; let grow = if let Stretch::Anchored(_, a, b) = s.stretch { [a, b] } else { [1.0; 2] };
        let (hit, bounce) = match s.hit { Hit::None => (0, 0.0), Hit::Bounce(b) => (1, b), Hit::Die => (2, 0.0) };
        let l = Look { lens: s.lens, c0: s.col.0, s0: s.size.0, c1: s.col.1, s1: s.size.1, alpha: s.alpha, fin: 1.0 / s.fade.0.max(1e-4), fout: 1.0 / (1.0 - s.fade.1).max(1e-4), ease: s.ease, st, mode, hit, prio: s.prio as u8, sprite: s.sprite as u8, add: s.additive, lit: s.lit, soft: s.soft, floor: s.floor, grow, instant: (s.fade.0 <= 0.0) as u8 as f32 };
        let d = Dyn { age: -s.delay, inv_life: 1.0 / s.life.max(0.01), drag: s.drag, accel: s.accel, wind: s.wind, swirl: s.swirl, bounce, ground: f32::NAN };
        let (p, v) = (s.pos.extend(s.rot), s.vel.extend(s.spin)); if !(p.is_finite() && v.is_finite()) { return }
        if n < cap { self.pos.push(p); self.vel.push(v); self.dy.push(d); self.look.push(l); return }
        if s.prio == Prio::Ambient { return }
        // full: replace something less important, probing a few slots
        for _ in 0..12 { self.evict = (self.evict + 797) % n; let i = self.evict; if self.look[i].prio < s.prio as u8 { self.pos[i] = p; self.vel[i] = v; self.dy[i] = d; self.look[i] = l; return } }
    }
    fn kill(&mut self, i: usize) { self.pos.swap_remove(i); self.vel.swap_remove(i); self.dy.swap_remove(i); self.look.swap_remove(i); }

    /// Emit the current state into `out` (depth, particle), then advance by `dt`. A fresh particle is therefore always shown at age 0.
    pub fn step(&mut self, dt: f32, time: f32, wind: Vec3, v: &View, ground: &dyn Fn(f32, f32) -> f32, out: &mut Vec<(f32, Particle)>) {
        self.frame = self.frame.wrapping_add(1); let mut i = 0; let fr = self.frame as usize;
        // cheap divergence-free-ish swirl field phases, shared by all particles this frame
        let (ta, tb) = (time * 1.3, time * 0.9 + 2.0);
        while i < self.pos.len() {
            let d = self.dy[i]; if d.age < 0.0 { self.dy[i].age = d.age + dt; if self.dy[i].age > 0.0 { self.dy[i].age = 0.0 } i += 1; continue }
            let t = d.age * d.inv_life; if t >= 1.0 { self.kill(i); continue }
            let p = self.pos[i]; let mut vel = self.vel[i]; let p3 = p.truncate(); let l = &self.look[i];
            // ---- emit
            let e = if l.ease == 1.0 { t } else if l.ease == 2.0 { t * (2.0 - t) } else { let q = 1.0 - t; 1.0 - q * q * q }; let size = l.s0 + (l.s1 - l.s0) * e;
            let a = l.alpha * (t * l.fin + l.instant).min(1.0) * ((1.0 - t) * l.fout).min(1.0);
            let mut at = p3; let (mut stretch, reach) = match l.mode { 0 => (Vec3::ZERO, size), 1 => { let u = vel.truncate(); let sp = u.length(); let len = (sp * l.st[0]).clamp(l.st[1], l.st[2]); (if sp > 1e-3 { u * (len / sp) } else { Vec3::Y * len }, len.max(size)) } m => { let u = Vec3::from(l.st) * (l.grow[0] + (l.grow[1] - l.grow[0]) * e); if m == 3 { at += u * 0.5 } (u, u.length().max(size)) } };
            // a leaf that has come to rest lies on the ground: long side along the ground, width as much as one sees of a flat thing from here, but never a mere line, because real leaves are curled. Facing the camera it would stand on edge
            let mut wide = size; if l.mode == 0 && l.hit == 1 && vel == Vec4::ZERO && d.accel == 0.0 && matches!(l.sprite as u32, spr::LEAF_A | spr::LEAF_B | spr::GRASS_BIT) {
                let (sn, cs) = p.w.sin_cos(); let long = vec3(cs, 0.0, sn); let across = long.cross(at - v.pos).normalize_or(Vec3::X); wide = size * (across.x * sn - across.z * cs).abs().max(0.3); at.y -= size * 0.24; stretch = long * size; }
            if a > 0.004 { if let Some(z) = v.depth(at, reach * 0.71) { if reach > z * 0.0007 {
                // dissolve sprites that would fill the screen; keeps readability and bounds overdraw
                // solid chips leave earlier: one that passes the lens must never look like a plank
                let near = if l.soft == 0.0 && l.lit > 0.0 && l.mode != 2 { let z1 = 0.45 + size * 7.0; smoothstep(z1 * 0.5, z1, z) } else { smoothstep(0.12 + size * 0.12, 0.3 + size * 0.55, z) }; let a = a * near * if l.lens > 0.0 { smoothstep(l.lens * 0.34, l.lens, z) } else { 1.0 }
                    // what only drifts past stays away from the lens, and leaves the crosshair alone unless it is far behind the fight
                    * if l.prio == Prio::Ambient as u8 && l.mode == 0 && l.lit > 0.0 && l.soft == 0.0 { let d = at - v.pos; let off = (d.length_squared() - z * z).max(0.0).sqrt() / z.max(0.1); smoothstep(1.4 + size * 9.0, 2.8 + size * 18.0, z) * smoothstep(0.02, 0.055, off).max(smoothstep(14.0, 22.0, z)) } else { 1.0 }; if a > 0.004 { let c = l.c0 + (l.c1 - l.c0) * t;
                    out.push((z, Particle { pos: at.to_array(), size: wide, color: [c.x, c.y, c.z, a], stretch: stretch.to_array(), rot: p.w, sprite: l.sprite as u32, additive: l.add, lit: l.lit, soft: l.soft })) } } } }
            // ---- integrate
            let mut target = wind * d.wind;
            if d.swirl != 0.0 { let q = p3 * 0.9; target += vec3((q.y * 1.7 + ta).sin() + (q.z * 1.1 - tb).cos(), ((q.x * 1.3 - ta).cos() + (q.z * 1.9 + tb).sin()) * 0.6, (q.x * 1.5 + tb).sin() + (q.y * 1.2 + ta).cos()) * (d.swirl * 0.7) }
            let k = 1.0 / (1.0 + d.drag * dt); let u = target + (vel.truncate() - target) * k + vec3(0.0, d.accel * dt, 0.0); vel = u.extend(vel.w * (1.0 - (1.0 - k) * 0.5));
            let mut np = p + vel * dt; let mut dead = false;
            if l.hit != 0 {
                let mut g = d.ground; if g.is_nan() || (i + fr) & 7 == 0 { g = ground(np.x, np.z).max(0.0); if l.floor > g && np.y > l.floor - 0.6 { g = l.floor } self.dy[i].ground = g }
                let r = size * 0.32; if np.y < g + r && vel.y < 0.0 { if l.hit == 2 { dead = true } else { np.y = g + r; vel.y = -vel.y * d.bounce; vel.x *= 0.62; vel.z *= 0.62; vel.w *= 0.55; if vel.y < 0.7 { vel = Vec4::ZERO; self.dy[i].accel = 0.0; self.dy[i].swirl = 0.0; self.dy[i].wind = 0.0 } } }
            }
            self.pos[i] = np; self.vel[i] = vel; self.dy[i].age = d.age + dt; if dead { self.kill(i); continue } i += 1;
        }
    }
}

/// Stable back-to-front ordering with a two-pass 8-bit radix over quantised log depth.
#[derive(Default)]
pub struct Sorter { a: Vec<(u16, u16)>, b: Vec<(u16, u16)> }
impl Sorter {
    pub fn flush(&mut self, v: &[(f32, Particle)], out: &mut Vec<Particle>) {
        let v = &v[..v.len().min(u16::MAX as usize)]; self.a.clear(); let base = 0.05f32.to_bits();
        self.a.extend(v.iter().enumerate().map(|(i, (z, _))| (!((z.max(0.05).to_bits() - base) >> 11).min(65535) as u16, i as u16))); self.b.clear(); self.b.resize(self.a.len(), (0, 0));
        for sh in [0, 8] { let mut h = [0usize; 257]; for &(k, _) in &self.a { h[((k >> sh) & 255) as usize + 1] += 1 } for i in 0..256 { h[i + 1] += h[i] } for &e in &self.a { let c = &mut h[((e.0 >> sh) & 255) as usize]; self.b[*c] = e; *c += 1 } std::mem::swap(&mut self.a, &mut self.b) }
        out.reserve(v.len()); out.extend(self.a.iter().map(|&(_, i)| v[i as usize].1));
    }
}

#[derive(Clone, Copy)]
/// A bullet's streak. The hit is decided in the tick of the shot, so the streak is no flying thing: it stands over the whole way in the first picture, end and impact
/// together, and fades within `life` seconds. (A rear end that runs after the tip shrinks into the crosshair at once for the shooter, who looks along it.)
pub struct Tracer { pub from: Vec3, pub dir: Vec3, pub len: f32, pub age: f32, pub life: f32, pub width: f32, pub col: Vec3, /// no halo: for a piece whose end is seen from close by
    pub bare: bool }
#[derive(Default)]
pub struct Tracers(pub Vec<Tracer>);
impl Tracers {
    pub fn add(&mut self, t: Tracer) { if self.0.len() >= MAX_TRACERS { self.0.remove(0); } self.0.push(t) }
    pub fn step(&mut self, dt: f32, v: &View, out: &mut Vec<(f32, Particle)>) {
        self.0.retain_mut(|t| {
            if t.age >= t.life { return false } let u = t.age / t.life;
            // Laid in pieces that grow with the distance. Seen from behind the gun the first five metres fill most of the way on the screen, so one long picture with soft ends would show the shooter nothing.
            // The rear end follows by the same measure: for the shooter it runs up to the target, evenly
            let fade = (1.0 - u).powf(1.3); let mut a = (t.len + 1.0).powf(u * u.sqrt()) - 1.0;
            while a < t.len - 0.02 {
                let mut b = (a * 1.9 + 1.2).min(t.len); if t.len - b < 0.6 { b = t.len } let l = b - a; let c = t.from + t.dir * (a + b) * 0.5; let far = (a + b) * 0.5 / t.len; a = b;
                if let Some(z) = v.depth(c, l * 0.5 + 0.2) {
                    // never thinner than ~1.5 px so distant fire stays readable; fade only when crossing the lens
                    let near = (c + t.dir * (v.pos - c).dot(t.dir).clamp(-l * 0.5, l * 0.5) - v.pos).length(); let w = t.width.max(near * 0.0016).min(t.width * 6.0).min(l * 0.3); let k = smoothstep(0.1, 0.5, near) * fade * (0.45 + 0.55 * far.sqrt());
                    // the renderer adds one width to the length, and a cell keeps 1/16 empty at its ends
                    let q = |w: f32, col: Vec3, a: f32| Particle { pos: c.to_array(), size: w, color: [col.x, col.y, col.z, a], stretch: (t.dir * (l * crate::JOIN - w).max(0.01)).to_array(), rot: 0.0, sprite: spr::VEIL, additive: 1.0, lit: 0.0, soft: 0.0 };
                    if !t.bare { out.push((z, q(w * 3.0, t.col * 0.5, k * 0.45))) } out.push((z - 0.01, q(w, t.col * 1.6 + Vec3::splat(t.col.max_element() * 0.7), k)));
                }
            }
            t.age += dt; true
        })
    }
}

#[derive(Clone, Copy)]
pub struct LightFx { pub pos: Vec3, pub radius: f32, pub col: Vec3, pub age: f32, pub life: f32 }
#[derive(Default)]
pub struct Lights { pub v: Vec<LightFx>, tmp: Vec<(f32, PointLight)> }
impl Lights {
    pub fn add(&mut self, pos: Vec3, radius: f32, col: Vec3, life: f32) { if self.v.len() < 128 { self.v.push(LightFx { pos, radius, col, age: 0.0, life }) } }
    /// `held` lights live for this frame only (emitters).
    pub fn step(&mut self, dt: f32, v: &View, held: &[PointLight], out: &mut Vec<PointLight>) {
        self.tmp.clear(); let tmp = &mut self.tmp;
        let mut push = |p: PointLight| { let d = (p.pos - v.pos).length(); if d < 150.0 && v.depth(p.pos, p.radius).is_some() { tmp.push((p.color.element_sum() * p.radius * p.radius / (4.0 + d * d), p)) } };
        self.v.retain_mut(|l| { let t = l.age / l.life; if t >= 1.0 { return false } let k = (1.0 - t) * (1.0 - t); push(PointLight { pos: l.pos, radius: l.radius, color: l.col * k }); l.age += dt; true });
        held.iter().for_each(|l| push(*l)); let room = MAX_LIGHTS.saturating_sub(out.len());
        self.tmp.sort_unstable_by(|a, b| b.0.total_cmp(&a.0)); out.extend(self.tmp.iter().take(room).map(|x| x.1));
    }
}

#[derive(Clone, Copy)]
pub struct DecalFx { pub d: Decal, pub age: f32, pub life: f32, /// grows from size to this (shock rings)
    pub size1: f32, pub fade_from: f32 }
#[derive(Default)]
pub struct Decals { v: Vec<DecalFx>, head: usize, /// short-lived animated ones, never evicted by bullet holes
    fast: Vec<DecalFx>, /// drawn this frame only
    pub once: Vec<Decal>, marks: std::collections::VecDeque<DecalFx> }
impl Decals {
    pub fn add(&mut self, pos: Vec3, nrm: Vec3, size: f32, rot: f32, sprite: u32, color: Vec4, life: f32) {
        let d = DecalFx { d: Decal { pos, nrm, size, rot, sprite, color }, age: 0.0, life, size1: size, fade_from: 0.8 };
        if self.v.len() < MAX_DECALS { self.v.push(d) } else { self.head = (self.head + 1) % MAX_DECALS; self.v[self.head] = d }
    }
    pub fn mark(&mut self, pos: Vec3, nrm: Vec3, size: f32, rot: f32, sprite: u32, color: Vec4, life: f32) {
        let d = DecalFx { d: Decal { pos, nrm, size, rot, sprite, color }, age: 0.0, life, size1: size, fade_from: 0.55 }; if self.marks.len() >= MAX_MARKS { self.marks.pop_front(); } self.marks.push_back(d)
    }
    pub fn anim(&mut self, pos: Vec3, nrm: Vec3, size: (f32, f32), rot: f32, sprite: u32, color: Vec4, life: f32) { if self.fast.len() < 48 { self.fast.push(DecalFx { d: Decal { pos, nrm, size: size.0, rot, sprite, color }, age: 0.0, life, size1: size.1, fade_from: 0.15 }) } }
    pub fn len(&self) -> usize { self.v.len() }
    pub fn is_empty(&self) -> bool { self.v.is_empty() }
    pub fn clear(&mut self) { self.v.clear(); self.fast.clear(); self.once.clear(); self.marks.clear(); self.head = 0 }
    /// Forget marks that were stuck to something that no longer exists.
    pub fn remove_box(&mut self, c: Vec3, half: Vec3) { let h = half + 0.2; self.v.retain(|d| { let q = (d.d.pos - c).abs(); q.x > h.x || q.y > h.y || q.z > h.z }); self.head = 0 }
    pub fn step(&mut self, dt: f32, v: &View, out: &mut Vec<Decal>) {
        out.append(&mut self.once);
        let mut one = |x: &mut DecalFx| { let t = x.age / x.life; if t >= 1.0 { return false } let e = 1.0 - (1.0 - t).powi(3); let size = lerp(x.d.size, x.size1, e); let k = 1.0 - smoothstep(x.fade_from, 1.0, t);
            if let Some(z) = v.depth(x.d.pos, size) { let far = 1.0 - smoothstep(size * 130.0, size * 190.0, z); if far > 0.0 { let mut d = x.d; d.size = size; d.color.w *= k * far; out.push(d) } } x.age += dt; true };
        self.marks.retain_mut(&mut one); self.v.retain_mut(&mut one); self.fast.retain_mut(&mut one);
    }
}

/// Only decoration, so its number may follow the player's setting.
fn decorates(s: &Spawn) -> bool {
    let cloud = matches!(s.sprite, spr::SMOKE_A..=spr::DUST); let case = s.sprite == spr::CASING;
    s.prio != Prio::High && !cloud && !case && (matches!(s.hit, Hit::Bounce(_)) || (s.prio == Prio::Ambient && matches!(s.stretch, Stretch::None)))
}

/// Unit vector within a cone around `n`; spread 0 = exact, 1 = about a hemisphere.
pub fn cone(r: &mut Rng, n: Vec3, spread: f32) -> Vec3 { (n + r.on_sphere() * spread).normalize_or(n) }

#[cfg(test)]
mod tests {
    use super::*;
    fn count(extra: f32, s: &Spawn) -> usize { let mut p = Pool::new(); p.extra = extra; for _ in 0..1000 { p.add(s) } p.len() }
    #[test] fn detail_changes_only_what_decorates() {
        let d = Spawn::default; let v = Vec3::X; let decor = [Spawn { hit: Hit::Bounce(0.4), vel: v, sprite: spr::STONE_CHIP, ..d() }, Spawn { prio: Prio::Ambient, vel: v, sprite: spr::LEAF_A, ..d() }];
        let fixed = [Spawn { sprite: spr::SMOKE_B, ..d() }, Spawn { sprite: spr::SMOKE_B, prio: Prio::Ambient, ..d() }, Spawn { sprite: spr::DUST, prio: Prio::Ambient, ..d() }, Spawn { sprite: spr::CASING, hit: Hit::Bounce(0.4), vel: v, ..d() }, Spawn { sprite: spr::EMBER, hit: Hit::Bounce(0.4), prio: Prio::High, vel: v, ..d() }];
        for (extra, want) in [(0.0, 1000), (-0.55, 450), (-0.3, 700), (0.4, 1400)] { for s in &decor { assert!(count(extra, s).abs_diff(want) <= 1) } for s in &fixed { assert_eq!(count(extra, s), 1000) } }
    }
}
