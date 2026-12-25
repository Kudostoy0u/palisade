//! No grass grows through a floor. The density of the grass is painted with the terrain, before anything stands on it, and knows only the houses of
//! the plan; halls, sheds, terraces and stages that a region puts together from single pieces are found here, by their colliders, once all stands.
use crate::terrain::{Ground, NV};
use pal_core::*;

/// Off: grass everywhere the paint of the ground asks for it.
pub const ON: bool = true;
/// Tallest blade: a floor higher than this above the ground hides the grass below it.
const BLADE: f32 = 0.85;
/// Smallest half width of a floor with a bare rim. Boards, crates, stones and doorsteps lose only the blades that would come through them, or each would lie in a bare patch.
const LEAST: f32 = 0.75;
/// How far around a floor the grass stops: the density is read between points one metre apart.
const RIM: f32 = 0.7;

/// Takes the grass away under every solid floor that lies on the ground or up to `BLADE` above it.
pub fn clear_grass(g: &mut Ground, objs: &[WorldObject], reg: &MeshRegistry) {
    if !ON { return }
    for o in objs.iter().filter(|o| o.solid) {
        let a = reg.asset(o.mesh);
        let stone = a.name.starts_with("nature/");
        for s in &a.shapes {
            let (c, half, rot) = match *s {
                Shape::Box { c, h, rot } => (c, h * o.scale, o.rot * rot),
                Shape::Cyl { c, r, h } => (c + Vec3::Y * h * 0.5, vec3(r, h * 0.5, r) * o.scale, o.rot),
                Shape::Sphere { .. } => continue,
            };
            clear_under(g, o.pos + o.rot * (c * o.scale), half, rot, matches!(s, Shape::Cyl { .. }), stone);
        }
    }
}

/// One box (or upright cylinder in its box) around `c`; `tight`: no bare rim.
fn clear_under(g: &mut Ground, c: Vec3, half: Vec3, rot: Quat, round: bool, tight: bool) {
    let axes = [rot * Vec3::X, rot * Vec3::Y, rot * Vec3::Z];
    let reach = |half: Vec3| axes[0].abs() * half.x + axes[1].abs() * half.y + axes[2].abs() * half.z;
    let rim = if tight || reach(half).x.min(reach(half).z) < LEAST { 0.05 } else { RIM };
    let wide = Vec3::from_array(std::array::from_fn(|i| half[i] + rim * (1.0 - axes[i].y.abs())));
    let reach = reach(wide);
    let at = |v: f32| (v + WORLD_HALF).clamp(0.0, (NV - 1) as f32);
    for z in at(c.z - reach.z).ceil() as usize..=at(c.z + reach.z).floor() as usize {
        for x in at(c.x - reach.x).ceil() as usize..=at(c.x + reach.x).floor() as usize {
            let k = z * NV + x;
            if g.t.tint[k][3] == 0 { continue }
            let from = vec3(x as f32 - WORLD_HALF, c.y, z as f32 - WORLD_HALF) - c;
            if round && vec2(from.x, from.z).length() > wide.x { continue }
            // the box itself first: a leaning one that is made wider is higher as well
            if top(from, half, &axes).or_else(|| top(from, wide, &axes)).is_some_and(|y| (-0.02..BLADE).contains(&(c.y + y - g.t.hf.h[k]))) { g.t.tint[k][3] = 0 }
        }
    }
}

/// Height above the middle of a box at which a plumb line through `from` leaves it.
fn top(from: Vec3, half: Vec3, axes: &[Vec3; 3]) -> Option<f32> {
    let (mut lo, mut hi) = (f32::MIN, f32::MAX);
    for i in 0..3 {
        let (p, d) = (from.dot(axes[i]), axes[i].y);
        if d.abs() < 1e-5 { if p.abs() > half[i] { return None } continue }
        let (a, b) = ((-half[i] - p) / d, (half[i] - p) / d);
        lo = lo.max(a.min(b));
        hi = hi.min(a.max(b));
    }
    (lo <= hi).then_some(hi)
}
