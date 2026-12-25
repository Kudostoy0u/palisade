//! Forearms and the trunk: in a blow the arm that reaches across the chest must pass in front of it. The hand stays where the tool needs it;
//! the elbow gives way, turned about the line from shoulder to hand by as much as the forearm lies too deep.
use super::anim_math::*;
use pal_core::{math::smoothstep, skeleton::*, *};

/// The bare trunk as three upright ellipses, in the bind pose of hips, spine and chest: bone, from, to, half widths (to the side, ahead, behind), metres.
pub const TRUNK: [(J, f32, f32, [f32; 3]); 3] = [(J::Hips, 0.82, 1.00, [0.165, 0.110, 0.120]), (J::Spine, 1.00, 1.16, [0.140, 0.100, 0.100]), (J::Chest, 1.16, 1.42, [0.165, 0.115, 0.120])];

/// Where the trunk is now: position and rotation of hips, spine and chest.
pub type Frames = [(Vec3, Quat); 3];

/// How deep a point lies in the trunk (below 0: outside, None: above, below or more than `gap` beside it) and the way out, forward rather than back.
fn depth(at: &Frames, x: Vec3, gap: f32) -> Option<(f32, Vec3)> { let mut most: Option<(f32, Vec3)> = None;
    for ((j, lo, hi, r), (p, q)) in TRUNK.iter().zip(at) { let b = q.conjugate() * (x - *p) + bp(*j); if b.y < *lo || b.y >= *hi { continue }
        let z = if b.z < 0.0 { r[1] } else { r[2] }; let (v, least) = (vec2(b.x / r[0], b.z / z), r[0].min(z)); let far = 1.001 + gap / least; if v.length_squared() > far * far { continue } let d = (1.0 - v.length()) * least;
        if most.is_none_or(|m| d > m.0) { most = Some((d, *q * vec3(b.x / r[0], 0.0, b.z / z - 0.35).normalize_or(Vec3::NEG_Z))) } } most }

/// The pole that keeps the forearm `gap` metres outside the trunk, as near to `pole` as that allows.
pub fn clear(arm: &Limb, sh: Vec3, hand: Vec3, pole: Vec3, at: &Frames, gap: f32) -> Vec3 { let mut pole = pole; let way = (hand - sh).normalize_or(Vec3::NEG_Y);
    for _ in 0..4 { let (_, _, _, elbow, end) = arm.bend(sh, hand, pole); let mut most = (0.0f32, Vec3::ZERO);
        // a point near the hand hardly moves with the elbow: it counts for less
        for k in 0..10 { let s = k as f32 / 12.0; if let Some((d, out)) = depth(at, elbow.lerp(end, s), gap) { let need = (d + gap) * (1.0 - s * 0.6); if need > most.0 { most = (need, out / (1.0 - s).max(0.35)) } } }
        if most.0 < 0.001 { break } let e = elbow - sh; let side = e - way * e.dot(way) + most.1 * most.0; let side = side - way * side.dot(way); if side.length_squared() < 1e-6 { break } pole = side.normalize() }
    pole }

/// Room for a hand that passes the belly, from the middle of the trunk: to the side and ahead, metres. Clothes stand out 17 cm, the widest apron 21 cm; the hand itself is 4 cm thick.
const PAST: (f32, f32) = (0.27, 0.27);
/// How far a hand has to give way to the front so that it goes round the belly and not through it: `points` = places on the hand. A hand beside the hips or behind them has nothing in its way.
pub fn past(at: &Frames, points: [Vec3; 2]) -> Vec3 { let mut most = (0.0f32, Vec3::ZERO);
    for ((j, ..), (p, q)) in TRUNK.iter().zip(at) { for x in points { let b = q.conjugate() * (x - *p) + bp(*j); let wide = 1.0 - (b.x / PAST.0) * (b.x / PAST.0); if wide <= 0.0 { continue }
        let need = (b.z + PAST.1 * wide.sqrt()) * smoothstep(0.08, 0.0, b.z); if need > most.0 { most = (need, *q * vec3(0.0, 0.0, -need)) } } } most.1 }

/// Room for a hand above a thigh, from the line between hip and knee: to the side and away from it, metres. The leg is 10 cm thick there, trousers and the flap of an apron lie on top.
const OVER: (f32, f32) = (0.17, 0.23);
/// The same for the thighs of somebody who crouches (`legs` = hip and knee): the hand gives way square to the thigh, so upwards over one that is raised. `ahead` = where the hips look. Nothing behind the leg or beyond its ends.
pub fn over(legs: &[(Vec3, Vec3); 2], ahead: Vec3, points: [Vec3; 2]) -> Vec3 {
    let mut most = (0.0f32, Vec3::ZERO);
    for (hip, knee) in legs {
        let long = hip.distance(*knee).max(0.1); let axis = (*knee - *hip) / long; let out = (ahead - axis * ahead.dot(axis)).normalize_or(Vec3::Y); let side = axis.cross(out);
        for x in points {
            let d = x - *hip; let (s, l, h) = (d.dot(axis), d.dot(side) / OVER.0, d.dot(out)); let wide = 1.0 - l * l; if wide <= 0.0 { continue }
            let need = (OVER.1 * wide.sqrt() - h) * smoothstep(-0.12, 0.0, h) * smoothstep(-0.10, 0.05, s) * smoothstep(long + 0.12, long, s);
            if need > most.0 { most = (need, out * need) }
        }
    }
    most.1
}
