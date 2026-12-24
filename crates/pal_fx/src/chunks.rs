//! Mesh fragments of broken building parts: they fall, bounce once or twice, lie down flat, and leave after a few seconds.
use crate::*;

/// One fragment, in world space at the moment of the break.
#[derive(Clone, Copy, Debug)]
pub struct Chunk { pub mesh: MeshId, pub pos: Vec3, pub rot: Quat, /// half extents of the mesh in its own axes
    pub half: Vec3, /// relative: 1 = a stud, about 0.5 to 4
    pub mass: f32, pub tint: Vec4, pub tint2: Vec4 }
/// What broke. `from` = where the blow came from (shooter, blast); `floor` = top of the slab under the part, when it does not stand on the terrain.
#[derive(Clone, Copy, Debug)]
pub struct Shatter { pub pos: Vec3, pub half: Vec3, pub surface: Surface, pub from: Option<Vec3>, pub floor: Option<f32> }
pub const MAX_CHUNKS: usize = 340; // limit: more and smaller wall pieces, Art director; 340 cost 0.078 ms on the build box, GPU not measured yet, QA yes 23 Dec
/// Above this many the oldest start to leave early, so that a room full of broken furniture never makes pieces pop away.
const CROWDED: usize = 240; // limit: more and smaller wall pieces, Art director; counted 240, GPU not measured yet, QA yes 23 Dec
/// Seconds on the ground before a fragment shrinks away, and how long that takes.
const STAY: f32 = 3.8;
const LEAVE: f32 = 0.5;
/// A plate longer than twice this breaks into a grid of smaller pieces of the same area, so that none can hide a person.
const PLATE: f32 = 0.45;
/// Seconds in which a piece that gets into the way of the camera shrinks to nothing.
const YIELD: f32 = 0.15;

pub(crate) struct Flying { c: Chunk, /// of the mesh; and what is left of the piece while it gives way to the camera
    scale: f32, room: f32, vel: Vec3, spin: Vec3, age: f32, stay: f32, floor: Option<f32>, bounce: f32, rest: bool, prev: Option<Mat4>, /// middle of the mesh in its own axes; a fragment has it at its origin
    mid: Vec3 }
impl Flying {
    /// Height of the centre above the lowest corner in the current attitude.
    fn support(&self) -> f32 { let m = Mat3::from_quat(self.c.rot); (m.x_axis.y * self.c.half.x).abs() + (m.y_axis.y * self.c.half.y).abs() + (m.z_axis.y * self.c.half.z).abs() }
    /// Turn needed to bring the thinnest axis upright, that is, to lie flat.
    fn flat(&self) -> Quat { let h = self.c.half; let ax = if h.z <= h.x && h.z <= h.y { Vec3::Z } else if h.y <= h.x { Vec3::Y } else { Vec3::X }; let w = self.c.rot * ax; let up = if w.y < 0.0 { -Vec3::Y } else { Vec3::Y }; (Quat::from_rotation_arc(w, up) * self.c.rot).normalize() }
}
fn good(c: &Chunk) -> bool { ok(c.pos) && ok(c.half) && c.half.min_element() >= 0.0 && c.rot.is_finite() && c.rot.length_squared() > 0.5 && c.mass.is_finite() && c.tint.is_finite() && c.tint2.is_finite() }

impl Fx {
    /// Call instead of `event` for an `ObjectDestroyed` whose mesh fragments are known. Without fragments it looks exactly like the event.
    pub fn shatter(&mut self, s: &Shatter, chunks: &[Chunk], cam: &Camera) {
        if !(ok(s.pos) && ok(s.half)) { return } self.cam = *cam; self.view = View::new(cam); let far = self.dist(s.pos) > 140.0; let real = !far && chunks.iter().any(good);
        self.object_destroyed(s.pos, s.half, s.surface, real); if !real { return }
        let blow = s.from.filter(|f| ok(*f)).map(|f| ((s.pos - f) * vec3(1.0, 0.25, 1.0)).normalize_or_zero()); let floor = s.floor.filter(|f| f.is_finite()); let bounce = match s.surface { Surface::Wood | Surface::Fabric => 0.32, Surface::Metal => 0.4, _ => 0.14 };
        // plates that are still too long are divided into a grid along their two broad axes, boards along their length only; compact lumps stay whole
        let cut = |h: Vec3, limit: f32| -> (Vec3, Vec3, i32, i32) {
            let mut ax = [(h.x, Vec3::X), (h.y, Vec3::Y), (h.z, Vec3::Z)]; ax.sort_by(|a, b| b.0.total_cmp(&a.0)); let n = if ax[2].0 < 0.25 * ax[0].0 { ((ax[0].0 / limit).ceil() as i32).clamp(1, 4) } else { 1 }; (ax[0].1, ax[1].1, n, if ax[1].0 < 0.1 { 1 } else { n }) };
        let usable = || chunks.iter().filter(|c| good(c)).take(MAX_CHUNKS); let mut limit = PLATE; while limit < 2.0 && usable().map(|c| { let q = cut(c.half, limit); (q.2 * q.3) as usize }).sum::<usize>() > 170 { limit *= 1.25 }
        let mut parts: Vec<(Chunk, f32)> = vec![]; for c in usable() {
            let h = c.half; let (a, b, n, m) = cut(h, limit); let k = 1.0 / n as f32;
            for i in 0..n { for j in 0..m { let (u, v) = ((i as f32 * 2.0 + 1.0) * k - 1.0, (j as f32 * 2.0 + 1.0) / m as f32 - 1.0); let q = c.rot * (a * h.dot(a) * u + b * h.dot(b) * v); let own = k * if n > 1 { self.r(0.8, 1.15) } else { 1.0 }; parts.push((Chunk { pos: c.pos + q, half: h * own, mass: c.mass * k, ..*c }, own)) } }
        }
        let more = self.fill(s, chunks, &parts, blow, 1.0 / (1.0 + self.load * 0.12)); parts.extend(more);
        // short dust along the foot of the part, where the pieces come down
        if s.half.y > 0.9 && self.dist(s.pos) < 60.0 { let foot = s.floor.unwrap_or(s.pos.y - s.half.y).max(s.pos.y - s.half.y); let col = events::ground_dust(s.surface); for _ in 0..self.n(9.0, s.pos) { let q = vec3(s.pos.x + s.half.x * self.r(-1.0, 1.0), foot + 0.12, s.pos.z + s.half.z * self.r(-1.0, 1.0)); let v = blow.unwrap_or(Vec3::ZERO) * self.r(0.4, 1.6) + vec3(self.r(-0.7, 0.7), self.r(0.1, 0.4), self.r(-0.7, 0.7)); let l = self.r(0.45, 0.8); self.dust(q, v, (0.25, 0.85), l, col, 0.42) } }
        for (c, scale) in parts {
            if self.chunks.len() >= MAX_CHUNKS { self.chunks.remove(0); }
            let k = 1.0 / c.mass.clamp(0.3, 6.0).sqrt(); let out = ((c.pos - s.pos) / s.half.max(Vec3::splat(0.2))).normalize_or(Vec3::Y); let j = self.sph();
            let mut vel = (blow.map_or(out * vec3(1.6, 0.6, 1.6), |b| b * self.r(2.6, 5.2) + out * 0.7) + j * 0.7 + Vec3::Y * self.r(0.0, 0.9)) * k;
            // the part gives way from the top: the higher a piece sat, the faster it starts downwards, so that the view is free after a third of a second
            let up = (c.pos.y - s.pos.y) / s.half.y.max(0.1); if up > -0.6 { vel.y = -(1.2 + 4.6 * up.clamp(0.0, 1.0)) * self.r(0.85, 1.2) }
            let spin = self.sph() * self.r(1.0, 5.5) * k; let stay = STAY + self.r(-0.6, 0.6);
            self.chunks.push(Flying { c: Chunk { rot: c.rot.normalize(), ..c }, scale, room: 1.0, vel, spin, age: 0.0, stay, floor, bounce, rest: false, prev: None, mid: Vec3::ZERO });
        }
        let over = self.chunks.len().saturating_sub(CROWDED); for f in self.chunks.iter_mut().take(over) { f.stay = f.stay.min(f.age) }
    }
    /// The mesh pieces leave holes, most of all in the middle, and a hole that is there from the first picture reads as a wall switched off.
    /// Small copies of the nearest piece stand in them, so the rubble has the colours and the make of this very wall, with some crumbs; all drop with the rest. Where a window was, its glass comes out first.
    fn fill(&mut self, s: &Shatter, chunks: &[Chunk], parts: &[(Chunk, f32)], blow: Option<Vec3>, much: f32) -> Vec<(Chunk, f32)> {
        let mut more = vec![];
        let h = s.half; let thin = h.x.min(h.z); if h.y < 0.9 || thin > 0.6 || self.dist(s.pos) > 45.0 { return more } let (side, wide, out) = if h.x > h.z { (Vec3::X, h.x, Vec3::Z) } else { (Vec3::Z, h.z, Vec3::X) }; let push = blow.unwrap_or(Vec3::ZERO); let from = push.dot(out);
        // corners of a window or door frame, known by their shape (`chunk_d` of the kits)
        let frames = || chunks.iter().filter(|c| good(c) && (c.half - vec3(0.45, 0.3, 0.035)).abs().max_element() < 0.03); let n = frames().count(); let mid = if n > 0 { frames().map(|c| c.pos).sum::<Vec3>() / n as f32 } else { s.pos }; let pane = if n > 0 { vec2((wide * 0.5).min(1.15), (h.y * 0.5).min(0.95)) } else { Vec2::ZERO };
        for i in 0..if n > 0 { self.n(54.0 * much, mid) } else { 0 } {
            let (u, v) = (self.r(-1.0, 1.0), self.r(-1.0, 1.0)); let q = mid + side * u * pane.x + Vec3::Y * v * pane.y; let vel = push * self.r(1.2, 4.6) + side * u * self.r(0.2, 1.6) + out * self.r(-0.9, 0.9) - Vec3::Y * (self.r(0.4, 2.4) + 1.8 * (v + 1.0)); let z = if i % 2 == 0 { self.r(0.2, 0.42) } else { self.r(0.06, 0.16) }; let l = self.r(0.7, 1.2);
            let e = Spawn { accel: -14.0, hit: Hit::Bounce(0.22), spin: self.r(-9.0, 9.0), prio: Prio::High, ..self.chip_of(spr::GLASS_SHARD, q, vel, z, l, Vec3::splat(1.08)) }; self.pool.add(&e);
            if i % 6 == 0 { let g = Spawn { pos: q, vel, size: (0.09, 0.02), life: 0.22, col: (hex(0xEAFBFF, 5.0), hex(0xEAFBFF, 2.0)), sprite: spr::STREAK, additive: 1.0, soft: 0.0, accel: -10.0, ..Default::default() }; self.pool.add(&g) }
        }
        let skin: Vec<Chunk> = chunks.iter().filter(|c| good(c) && (c.half - vec3(0.45, 0.3, 0.035)).abs().max_element() >= 0.03 && c.half.max_element() < 0.6).copied().collect(); let w = events::hitting(s.surface); let step = 0.5; let (nx, ny) = (((wide * 2.0 / step) as i32).clamp(1, 12), ((h.y * 2.0 / step) as i32).clamp(1, 10));
        for ix in 0..nx { for iy in 0..ny { let q = s.pos + side * ((ix as f32 + 0.5) / nx as f32 * 2.0 - 1.0) * wide + Vec3::Y * ((iy as f32 + 0.5) / ny as f32 * 2.0 - 1.0) * h.y; let d = q - mid; if n > 0 && d.dot(side).abs() < pane.x && d.y.abs() < pane.y { continue }
            if parts.iter().any(|c| { let d = c.0.pos - q; vec2(d.dot(side), d.y).length() < 0.2 + c.0.half.max_element() * 0.6 }) { continue }
            if self.rng.chance(much) { if let Some(c) = skin.iter().min_by(|a, b| a.pos.distance_squared(q).total_cmp(&b.pos.distance_squared(q))) { let k = self.r(0.42, 0.72); let o = side * self.r(-0.14, 0.14) + Vec3::Y * self.r(-0.14, 0.14); let rot = Quat::from_axis_angle(out, self.r(-1.2, 1.2)) * c.rot; more.push((Chunk { pos: q + o, rot, half: c.half * k, mass: c.mass * k, ..*c }, k)) } }
            if w.chips.is_empty() { continue } let up = (q.y - s.pos.y) / h.y; for _ in 0..self.n(1.3 * much, q) { let o = side * self.r(-0.24, 0.24) + Vec3::Y * self.r(-0.24, 0.24) + out * self.r(-0.5, 0.5) * thin; let v = push * self.r(1.0, 4.0) + self.sph() * 0.6 - Vec3::Y * (1.2 + 6.4 * up.clamp(0.0, 1.0)) * self.r(0.75, 1.2); let z = self.r(0.08, 0.2); let l = self.r(0.8, 1.4); let sp = *self.rng.pick(w.chips); let c = w.chip_col * self.r(0.82, 1.1); let e = Spawn { hit: Hit::Bounce(0.2), ..self.chip_of(sp, q + o + out * from * 0.05, v, z, l, c) }; self.pool.add(&e) } } }
        more
    }
    /// One real mesh that somebody lets go, for example an empty magazine: it falls, bounces, lies flat and leaves after some seconds. `floor` = top of the slab below it when he does not stand on the terrain.
    pub fn drop_part(&mut self, c: Chunk, vel: Vec3, spin: Vec3, floor: Option<f32>) {
        if !(good(&c) && ok(vel) && ok(spin)) || self.dist(c.pos) > 60.0 { return } if self.chunks.len() >= MAX_CHUNKS { self.chunks.remove(0); } let stay = STAY + self.r(-0.6, 0.6);
        self.chunks.push(Flying { c: Chunk { rot: c.rot.normalize(), ..c }, scale: 1.0, room: 1.0, vel, spin, age: 0.0, stay, floor: floor.filter(|f| f.is_finite()), bounce: 0.3, rest: false, prev: None, mid: Vec3::ZERO })
    }
    /// The same for a mesh that does not lie round its origin, like a part modelled in the space of its gun. `mid` = its middle in its own axes; `c.pos` is where that middle is in the world.
    pub fn drop_mesh(&mut self, c: Chunk, mid: Vec3, vel: Vec3, spin: Vec3, floor: Option<f32>) { self.drop_part(c, vel, spin, floor); if mid.is_finite() { if let Some(f) = self.chunks.last_mut().filter(|f| f.age == 0.0 && f.c.mesh == c.mesh && f.c.pos == c.pos) { f.mid = mid } } }
    pub(crate) fn step_chunks(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32, out: &mut Vec<(MeshId, Instance)>) {
        if self.chunks.is_empty() { return } let mut list = std::mem::take(&mut self.chunks); let view = self.view; let cam = self.cam;
        list.retain_mut(|f| {
            f.age += dt; if f.age > f.stay + LEAVE { return false }
            // nothing near the lens, and nothing between it and the back of the player: that is a cone round the view line, 3.5 m deep. Once it gives way it does not come back
            if !f.rest || f.room < 1.0 { let v = f.c.pos - cam.pos; let z = v.dot(view.fwd); let side = (v.length_squared() - z * z).max(0.0).sqrt(); let r = f.c.half.length(); if f.room < 1.0 || v.length() < 1.5 + r || (z > 0.0 && z < 3.5 && side < 0.35 + 0.22 * z + r) { f.room -= dt / YIELD; if f.room <= 0.0 { return false } } }
            if dt > 0.0 && !f.rest {
                f.vel.y -= 17.0 * dt; f.c.pos += f.vel * dt; f.c.rot = (Quat::from_scaled_axis(f.spin * dt) * f.c.rot).normalize(); let g = ground(f.c.pos.x, f.c.pos.z); let y = if g.is_finite() { f.floor.map_or(g, |v| v.max(g)) } else { f.floor.unwrap_or(-1e4) }; let low = y + f.support();
                if f.c.pos.y < low {
                    f.c.pos.y = low; let hit = -f.vel.y; if hit > 2.2 { f.vel = vec3(f.vel.x * 0.55, hit * f.bounce, f.vel.z * 0.55); f.spin *= 0.55 } else { f.vel *= vec3((1.0 - dt * 9.0).max(0.0), 0.0, (1.0 - dt * 9.0).max(0.0)); f.spin *= (1.0 - dt * 12.0).max(0.0) }
                    // topple: gravity turns it onto its broad side while it touches the ground
                    let flat = f.flat(); f.c.rot = f.c.rot.slerp(flat, (dt * 9.0).min(1.0)).normalize(); f.c.pos.y = y + f.support(); if f.vel.length_squared() < 0.01 && f.c.rot.angle_between(flat) < 0.02 { f.rest = true }
                }
            }
            let k = ((f.stay + LEAVE - f.age) / LEAVE).clamp(0.0, 1.0); let k = k * k * (3.0 - 2.0 * k) * f.room * f.room * (3.0 - 2.0 * f.room); let m = Mat4::from_scale_rotation_translation(Vec3::splat((k * f.scale).max(0.01)), f.c.rot, f.c.pos - Vec3::Y * (1.0 - k) * f.support()) * Mat4::from_translation(-f.mid); let prev = f.prev.replace(m).unwrap_or(m);
            if view.depth(f.c.pos, f.c.half.length() + 6.0).is_some() { out.push((f.c.mesh, Instance { prev, tint: f.c.tint, tint2: f.c.tint2, ..Instance::new(m) })) } true
        });
        self.chunks = list;
    }
}
