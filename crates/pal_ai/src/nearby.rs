//! The collision shapes around one small square, collected once, for the many short tests `nav` makes there.
//!
//! `PhysWorld::raycast` looks through every shape of an 8 m cell for each ray. Measuring one 2 m square of the
//! walking map takes some hundred rays, so near a player's fort one square cost half a millisecond. Here the shapes
//! are collected once and most are turned away by their bounding box. The answers are the same.
use pal_core::phys::*;
use pal_core::*;

/// Rays longer than this would need the marching of `PhysWorld` to find the terrain (metres).
const LONGEST_RAY: f32 = 1.2;

/// A bounding box is rounded: a ray exactly along its edge may still hit the shape (metres).
const SLACK: f32 = 1e-3;

#[derive(Default)]
pub(crate) struct Nearby {
    shapes: Vec<Near>,
}

impl Nearby {
    /// Everything whose bounding box touches this box, door leaves included.
    pub fn collect(&mut self, phys: &PhysWorld, lo: Vec3, hi: Vec3) {
        phys.gather(lo, hi, &mut self.shapes);
    }

    /// Forget the shapes of these owners.
    pub fn drop_owners(&mut self, gone: impl Fn(Owner) -> bool) {
        self.shapes.retain(|s| !gone(s.owner));
    }

    /// Does any shape's bounding box touch this box?
    pub fn any_in(&self, lo: Vec3, hi: Vec3) -> bool {
        self.shapes.iter().any(|s| touches(s, lo, hi))
    }

    /// The first shape below `from` within `max` metres: height of the hit and its normal. The terrain is left out.
    pub fn below(&self, from: Vec3, max: f32) -> Option<(f32, Vec3)> {
        let (lo, hi) = (from - Vec3::Y * max - SLACK, from + SLACK);
        let mut best: Option<(f32, Vec3)> = None;
        for shape in self.shapes.iter().filter(|s| touches(s, lo, hi)) {
            let far = best.map_or(max, |b| b.0);
            if let Some((t, normal)) = ray_shape(&shape.shape, from, -Vec3::Y, far) {
                if t < far || best.is_none() {
                    best = Some((t, normal));
                }
            }
        }
        best.map(|(t, normal)| (from.y - t, normal))
    }

    /// Is the way from `from` along the unit vector `dir` free for `length` metres, terrain included? Short ways only.
    pub fn free(&self, hf: &HeightField, from: Vec3, dir: Vec3, length: f32) -> bool {
        debug_assert!(length <= LONGEST_RAY);
        let end = from + dir * length;
        let above = |p: Vec3| p.y >= hf.height(p.x, p.z);
        if above(from) && !above(end) {
            return false;
        }
        let (lo, hi) = (from.min(end) - SLACK, from.max(end) + SLACK);
        !self.shapes.iter().any(|s| touches(s, lo, hi) && ray_shape(&s.shape, from, dir, length).is_some())
    }

    /// Contacts of an upright or leaning capsule, like `PhysWorld::capsule_contacts`.
    pub fn capsule(&self, a: Vec3, b: Vec3, r: f32, out: &mut Vec<Contact>) {
        out.clear();
        let (lo, hi) = (a.min(b) - r, a.max(b) + r);
        for near in self.shapes.iter().filter(|s| touches(s, lo, hi)) {
            if let Some((nrm, depth)) = capsule_shape(&near.shape, a, b, r) {
                out.push(Contact { nrm, depth, owner: near.owner });
            }
        }
    }
}

fn touches(s: &Near, lo: Vec3, hi: Vec3) -> bool {
    !(s.lo.cmpgt(hi).any() || s.hi.cmplt(lo).any())
}
