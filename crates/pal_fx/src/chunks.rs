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
pub const MAX_CHUNKS: usize = 120;
/// Seconds on the ground before a fragment shrinks away, and how long that takes.
const STAY: f32 = 3.8;
const LEAVE: f32 = 0.5;

pub(crate) struct Flying { c: Chunk, vel: Vec3, spin: Vec3, age: f32, stay: f32, floor: Option<f32>, bounce: f32, rest: bool, prev: Option<Mat4> }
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
        for c in chunks.iter().filter(|c| good(c)).take(MAX_CHUNKS) {
            if self.chunks.len() >= MAX_CHUNKS { self.chunks.remove(0); }
            let k = 1.0 / c.mass.clamp(0.3, 6.0).sqrt(); let out = ((c.pos - s.pos) / s.half.max(Vec3::splat(0.2))).normalize_or(Vec3::Y); let j = self.sph();
            let vel = (blow.map_or(out * vec3(1.6, 0.6, 1.6), |b| b * self.r(1.8, 4.0) + out * 0.9) + j * 0.8 + Vec3::Y * self.r(0.0, 1.8)) * k; let spin = self.sph() * self.r(1.0, 5.5) * k; let stay = STAY + self.r(-0.6, 0.6);
            self.chunks.push(Flying { c: Chunk { rot: c.rot.normalize(), ..*c }, vel, spin, age: 0.0, stay, floor, bounce, rest: false, prev: None });
        }
    }
    pub(crate) fn step_chunks(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32, out: &mut Vec<(MeshId, Instance)>) {
        if self.chunks.is_empty() { return } let mut list = std::mem::take(&mut self.chunks); let view = self.view;
        list.retain_mut(|f| {
            f.age += dt; if f.age > f.stay + LEAVE { return false }
            if dt > 0.0 && !f.rest {
                f.vel.y -= 17.0 * dt; f.c.pos += f.vel * dt; f.c.rot = (Quat::from_scaled_axis(f.spin * dt) * f.c.rot).normalize(); let g = ground(f.c.pos.x, f.c.pos.z); let y = if g.is_finite() { f.floor.map_or(g, |v| v.max(g)) } else { f.floor.unwrap_or(-1e4) }; let low = y + f.support();
                if f.c.pos.y < low {
                    f.c.pos.y = low; let hit = -f.vel.y; if hit > 2.2 { f.vel = vec3(f.vel.x * 0.55, hit * f.bounce, f.vel.z * 0.55); f.spin *= 0.55 } else { f.vel *= vec3((1.0 - dt * 9.0).max(0.0), 0.0, (1.0 - dt * 9.0).max(0.0)); f.spin *= (1.0 - dt * 12.0).max(0.0) }
                    // topple: gravity turns it onto its broad side while it touches the ground
                    let flat = f.flat(); f.c.rot = f.c.rot.slerp(flat, (dt * 9.0).min(1.0)).normalize(); f.c.pos.y = y + f.support(); if f.vel.length_squared() < 0.01 && f.c.rot.angle_between(flat) < 0.02 { f.rest = true }
                }
            }
            let k = ((f.stay + LEAVE - f.age) / LEAVE).clamp(0.0, 1.0); let k = k * k * (3.0 - 2.0 * k); let m = Mat4::from_scale_rotation_translation(Vec3::splat(k.max(0.01)), f.c.rot, f.c.pos - Vec3::Y * (1.0 - k) * f.support()); let prev = f.prev.replace(m).unwrap_or(m);
            if view.depth(f.c.pos, f.c.half.length() + 6.0).is_some() { out.push((f.c.mesh, Instance { prev, tint: f.c.tint, tint2: f.c.tint2, ..Instance::new(m) })) } true
        });
        self.chunks = list;
    }
}
