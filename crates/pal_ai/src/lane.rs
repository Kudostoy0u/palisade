//! Where to run when a plane shoots along a line on the ground: `Bot::duck` asks here.
use crate::bot::Raid;
use crate::World;
use pal_core::{phys::PhysWorld, *};

/// This far from the line of fire nobody is hit any more (metres).
const CLEAR: f32 = 6.5;
/// Cover further away than this is not reached before the bullets arrive (metres).
pub(crate) const NEAR: f32 = 7.0;
/// Middle of a person above his feet (metres).
const MIDDLE: f32 = 1.0;
/// How far ahead of the plane its next position is looked at (metres).
const AHEAD: f32 = 60.0;

/// Distance of a person at `feet` from the line of fire (metres).
fn off(r: &Raid, feet: Vec3) -> f32 {
    let q = feet + Vec3::Y * MIDDLE - r.from;
    (q - r.dir * q.dot(r.dir)).length()
}

/// Out of the line, or hidden from the plane where it is now and where it will be.
pub(crate) fn safe(phys: &PhysWorld, r: &Raid, feet: Vec3) -> bool {
    let body = feet + Vec3::Y * MIDDLE;
    let left = (body - r.from).dot(r.dir);
    let next = r.from + r.dir * AHEAD.min(left * 0.6).max(0.0);
    let hidden = |eye: Vec3| !phys.line_clear(eye, body, |_| false);
    off(r, feet) > CLEAR || (hidden(r.from) && hidden(next))
}

/// The nearest place beside the line that can be reached in a straight run; if there is none, the nearest at all.
pub(crate) fn way_out(w: &World, r: &Raid, p: Vec3) -> Option<Vec3> {
    let phys = &w.sim.phys;
    let along = r.dir.with_y(0.0).normalize_or(Vec3::X);
    let side = vec3(-along.z, 0.0, along.x);
    let near_side = if (p - r.from).dot(side) < 0.0 { -side } else { side };
    let mut best: Option<(f32, Vec3)> = None;
    for turn in [0.0, 0.5, -0.5, 0.9, -0.9] {
        for out in [near_side, -near_side] {
            let way = Quat::from_rotation_y(turn) * out;
            for far in [8.0, 11.0, 15.0] {
                let Some(g) = w.nav.nearest(phys, p + way * far, 2.0) else { continue };
                if off(r, g) < CLEAR {
                    continue;
                }
                let detour = if w.nav.line_walk(phys, p, g) { 0.0 } else { 20.0 };
                let cost = g.distance(p) + detour;
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, g));
                }
            }
        }
    }
    best.map(|b| b.1)
}
