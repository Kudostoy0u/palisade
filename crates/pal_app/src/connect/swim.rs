//! Swimming: from the movement state to the pose and the camera. The strokes follow the phase of the simulation, so arms, splashes and speed agree.
use pal_character::Swim;
use pal_move::{CameraRig, MoveState};

/// What the body shows: also while wading, None on dry land.
pub fn pose(m: &MoveState) -> Option<Swim> { let s = &m.swim; (s.depth > 0.0).then_some(Swim { phase: s.phase, effort: s.effort, depth: s.depth, under: s.under, afloat: s.afloat }) }
/// The camera stays above the surface the viewed actor is in. Call before `CameraRig::update`.
pub fn camera(m: &MoveState, rig: &mut CameraRig) { rig.water = (m.swim.depth > 0.0).then_some(m.swim.level) }
/// `swim [DEPTH]`: into the sea, at the nearest place with that much water, looking back at the land.
pub fn cheat(m: &mut crate::play::Match, a: &crate::autorun::Args) -> Result<(), String> {
    use glam::*; let d = a.opt(1, 4.0)?; let me = m.me().mv.pos; let sea = |p: Vec2, d: f32| m.sim.phys.ground(p.x, p.y) < -d;
    let at = (1..240).flat_map(|r| (0..48).map(move |k| (r as f32 * 8.0, k as f32 * std::f32::consts::TAU / 48.0))).map(|(r, t)| vec2(me.x, me.z) + vec2(t.cos(), t.sin()) * r)
        .find(|&p| sea(p, d) && (0..8).all(|k| { let t = k as f32 * std::f32::consts::FRAC_PI_4; sea(p + vec2(t.cos(), t.sin()) * 3.0, d * 0.6) })).ok_or("no deep water near")?;
    crate::cheats::put(m, 0, vec3(at.x, -1.2, at.y)); crate::cheats::aim_at(m, vec3(me.x, 3.0, me.z)); Ok(())
}
