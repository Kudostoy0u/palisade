//! The view when watching somebody else: pal_move::Watch keeps that person in clear view instead of following their aim.
use crate::play::Match;
use pal_core::{phys::PhysWorld, scene::Camera, *};
use pal_move::{CamInput, CameraRig, Watch};

/// Somebody on foot is watched with `Watch`; everything else (gliding, falling, the end) has open sky and keeps the rig. The rig carries what the rest of
/// the application asks about: opacity of the body and hard cuts.
pub fn camera(watch: &mut Watch, rig: &mut CameraRig, i: &CamInput, alive: bool, phys: &PhysWorld, leaves: &dyn Fn(Vec3, Vec3) -> bool, dt: f32) -> Option<Camera> {
    if i.mode != MoveMode::Ground || !alive { watch.snap(); return None }
    let c = watch.update(i, phys, leaves, dt); rig.snap(); rig.char_alpha = watch.char_alpha; rig.cut = watch.cut; Some(c)
}
/// The view passes through the player's own wall, and somebody that wall should hide did something: heard, not shown.
pub fn veiled(m: &Match, e: &GameEvent) -> bool {
    use GameEvent::*; if !m.rig_view || !m.cam_walls { return false }
    let who = match *e { Shot { actor, .. } | Footstep { actor, .. } | ReloadStart { actor, .. } | ConsumeStart { actor, .. } | Swap { actor, .. } | Land { actor, .. } | Jump { actor, .. } | GrenadeThrown { actor, .. } => actor, _ => return false };
    who != m.view_of && m.sim.actors.get(who as usize).is_some_and(|a| !m.rig.shows(&m.sim.phys, &a.mv))
}
#[cfg(test)]
mod t {
    use super::*; use pal_core::phys::*;
    /// Back against a wall, the case that wedged the old view.
    #[test] fn a_wall_at_the_back_does_not_hide_the_watched_player() {
        let mut p = PhysWorld::new(HeightField::flat(9, 32.0, 0.0)); p.add_all(&[Shape::boxy(vec3(0.0, 2.0, 0.0), vec3(12.0, 4.0, 0.3))], vec3(0.0, 0.0, 0.7), Quat::IDENTITY, 1.0, Owner::Prop(1));
        let i = CamInput { pos: Vec3::ZERO, yaw: 0.0, pitch: 0.0, mode: MoveMode::Ground, crouch: false, sprint: false, ads: 0.0, scoped: false, building: false, fov_deg: 80.0, kick: Vec2::ZERO, vel: Vec3::ZERO };
        let (mut w, mut r) = (Watch::default(), CameraRig::default()); let mut last = Camera::default(); let mut cuts = 0;
        for _ in 0..180 { last = camera(&mut w, &mut r, &i, true, &p, &|_, _| true, 1.0 / 60.0).expect("on foot"); cuts += r.cut as u32 }
        let head = Vec3::Y * 1.45; assert!(last.pos.distance(head) > 2.0, "wedged at {}", last.pos); assert!(p.line_clear(last.pos, head, |_| false)); assert!(r.char_alpha > 0.9); assert!((1..3).contains(&cuts), "{cuts} cuts in three seconds");
        assert!(camera(&mut w, &mut r, &CamInput { mode: MoveMode::Glide, ..i }, true, &p, &|_, _| true, 1.0 / 60.0).is_none());
    }
}
