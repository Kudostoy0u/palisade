//! Geometry of a hinged leaf and what gets in its way.
use pal_core::phys::*;
use pal_core::*;
use pal_sim::Actor;

/// Leaf of `kit/*/door_panel`: hinge at local x = 0, 1.26 m wide, 2.46 m high (pal_props kit_misc). The opening is 1.3 m.
pub const WIDTH: f32 = 1.26;
pub const HEIGHT: f32 = 2.46;
pub const THICK: f32 = 0.06;
/// Fully open. A little short of square, so the leaf rests beside the jamb and not inside it.
pub const OPEN: f32 = 1.52;
/// How far somebody can push an open leaf round, towards the wall it hangs on.
pub const WIDE: f32 = 2.66;
/// Below this a body does not fit through (needs 0.76 m).
pub const MIN_OPEN: f32 = 1.2;
/// Resolution of a sweep: the free edge moves 10 cm per step.
const SWEEP: f32 = 0.08;

/// Where a leaf hangs. Angle 0 = closed; positive swings to local -Z (out of the building), negative to +Z.
#[derive(Clone, Copy, Debug)]
pub struct Hinge { pub pos: Vec3, pub yaw: f32 }
impl Hinge {
    pub fn rot(&self, angle: f32) -> Quat { Quat::from_rotation_y(self.yaw + angle) }
    /// Direction from the hinge to the free edge.
    pub fn along(&self, angle: f32) -> Vec3 { let (s, c) = (self.yaw + angle).sin_cos(); vec3(c, 0.0, -s) }
    /// Local +Z of the frame (into the room for an outside wall).
    pub fn inward(&self) -> Vec3 { let (s, c) = self.yaw.sin_cos(); vec3(s, 0.0, c) }
    /// (along the frame from the hinge, distance towards the inside, height) of a world point.
    pub fn local(&self, p: Vec3) -> Vec3 { let d = p - self.pos; vec3(d.dot(self.along(0.0)), d.y, d.dot(self.inward())) }
    pub fn middle(&self, angle: f32) -> Vec3 { self.pos + self.along(angle) * (WIDTH * 0.5) + Vec3::Y * 1.15 }
    pub fn shape(&self, angle: f32) -> Shape { Shape::Box { c: self.pos + self.along(angle) * (WIDTH * 0.5) + Vec3::Y * (HEIGHT * 0.5 + 0.0125), h: vec3(WIDTH, HEIGHT - 0.025, THICK) * 0.5, rot: self.rot(angle) } }
    /// How deep the leaf at `angle` is in this body (radius grown by `margin`); 0 = free.
    pub fn in_body(&self, angle: f32, a: &Actor, margin: f32) -> f32 {
        let r = pal_move::RADIUS; let (p, q) = (a.mv.pos + Vec3::Y * r, a.mv.pos + Vec3::Y * (a.mv.height() - r).max(r + 0.01));
        capsule_shape(&self.shape(angle), p, q, r + margin).map_or(0.0, |c| c.1)
    }
    /// Can this body touch the leaf at any angle?
    pub fn near_body(&self, a: &Actor) -> bool { let d = a.mv.pos - self.pos; a.alive && d.x * d.x + d.z * d.z < 1.75 * 1.75 && d.y < HEIGHT && d.y > -2.0 }
    /// Box around everything the leaf can reach.
    pub fn reach(&self) -> (Vec3, Vec3) { let r = vec3(WIDTH + 0.1, 0.0, WIDTH + 0.1); (self.pos - r + Vec3::Y * 0.2, self.pos + r + Vec3::Y * HEIGHT) }
    /// Solid things meet the leaf at this angle. Things under shin height do not count: the leaf clears doormats and thresholds.
    fn hits(&self, angle: f32, near: &[Near], hf: &HeightField) -> bool {
        const R: f32 = 0.03; let d = self.along(angle); let tip = self.pos + d * (WIDTH - 0.06); if hf.height(tip.x, tip.z) > self.pos.y + 0.3 { return true }
        [0.3f32, 0.7, 1.15, 1.6, 2.05, 2.36].into_iter().any(|y| { let (a, b) = (self.pos + d * 0.16 + Vec3::Y * y, tip + Vec3::Y * y); let (lo, hi) = (a.min(b) - R, a.max(b) + R);
            near.iter().any(|n| !(n.lo.cmpgt(hi).any() || n.hi.cmplt(lo).any()) && capsule_shape(&n.shape, a, b, R).is_some()) })
    }
    /// The first solid thing the leaf meets at this angle.
    pub fn blocker(&self, angle: f32, phys: &PhysWorld, near: &mut Vec<Near>, skip: impl Fn(Owner) -> bool) -> Option<Owner> {
        let (lo, hi) = self.reach(); phys.gather(lo, hi, near); let tip = self.pos + self.along(angle) * (WIDTH - 0.06); if phys.hf.height(tip.x, tip.z) > self.pos.y + 0.3 { return Some(Owner::Terrain) }
        near.iter().filter(|n| !skip(n.owner)).find(|n| self.hits(angle, std::slice::from_ref(*n), &phys.hf)).map(|n| n.owner)
    }
    /// Swing from `from` towards `to` through the world and return the last free angle. `skip` = what belongs to the door itself.
    pub fn sweep(&self, from: f32, to: f32, phys: &PhysWorld, near: &mut Vec<Near>, skip: impl Fn(Owner) -> bool) -> f32 {
        let (lo, hi) = self.reach(); phys.gather(lo, hi, near); near.retain(|n| !skip(n.owner));
        let n = ((to - from).abs() / SWEEP).ceil().max(1.0) as i32; let mut last = from;
        for k in 0..=n { let a = from + (to - from) * k as f32 / n as f32; if self.hits(a, near, &phys.hf) { return last } last = a }
        to
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn signs() {
        let h = Hinge { pos: Vec3::ZERO, yaw: 0.0 };
        assert!((h.along(OPEN) - vec3(0.05, 0.0, -1.0)).length() < 0.01 && h.along(-OPEN).z > 0.99 && h.inward().z > 0.99);
        for yaw in [0.0, 0.7, 2.0, -1.571] { let h = Hinge { pos: vec3(3.0, 1.0, -2.0), yaw }; let q = h.rot(0.4); assert!((q * Vec3::X - h.along(0.4)).length() < 1e-5); assert!((h.local(h.pos + h.along(0.0) * 0.5 + h.inward() * 0.3 + Vec3::Y) - vec3(0.5, 1.0, 0.3)).length() < 1e-5) }
    }
    #[test] fn sweep_stops_at_a_crate() {
        let mut w = PhysWorld::new(HeightField::flat(33, 4.0, 0.0)); let h = Hinge { pos: vec3(2.0, 0.0, 2.0), yaw: 0.0 }; let mut v = vec![];
        assert_eq!(h.sweep(0.0, OPEN, &w, &mut v, |_| false), OPEN);
        w.add(&Shape::boxy(vec3(2.7, 0.5, 1.0), Vec3::splat(0.6)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(4));
        let a = h.sweep(0.0, OPEN, &w, &mut v, |_| false); assert!(a > 0.1 && a < 1.2, "{a}"); assert_eq!(h.sweep(0.0, -OPEN, &w, &mut v, |_| false), -OPEN); assert_eq!(h.sweep(0.0, OPEN, &w, &mut v, |o| o == Owner::Object(4)), OPEN);
    }
}
