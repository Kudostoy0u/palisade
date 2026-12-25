//! Hits on a server: a shooter sees the others a moment late, so what counts is where they stood then, walls included.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;

/// Ticks in each of the two places, few enough that the server still remembers the first.
const STAY: usize = 6;

/// A metal wall and, behind the target, a player who sees the past. Returns the match and where the wall's far face is.
fn arena_with_wall() -> (Sim, f32) {
    let mut s = arena(&[vec3(0.5, 0.0, 0.0), vec3(0.0, 0.0, 60.0)]);
    s.net.record = true;
    s.net.view = vec![None; 2];
    let feet = s.actors[0].mv.pos;
    let eye = feet + Vec3::Y * 1.62;
    let target = s.build.target_moving(None, eye, 0.0, 0.0, feet, Vec3::ZERO, PieceKind::Wall, 0, &s.phys);
    s.build.place(&target, Resource::Metal, 0, &mut s.phys).expect("a wall on the empty plain");
    let hit = s.phys.raycast(eye, Vec3::NEG_Z, 10.0, |_| false).expect("the wall is ahead of him");
    (s, hit.pos.z)
}

/// Keeps the target at this place for `STAY` ticks, crouched and bent forward. Returns the last of them.
fn stand(s: &mut Sim, z: f32) -> f64 {
    let place = vec3(s.actors[0].mv.pos.x, s.actors[0].mv.pos.y, z);
    for _ in 0..STAY {
        s.actors[0].mv.pos = place;
        s.actors[0].mv.vel = Vec3::ZERO;
        run(s, 1, |_, _, i| i[0].pitch = -1.0);
    }
    s.tick as f64
}

/// Shots from in front of the wall at all of him; how many hit when the shooter sees that moment (None: now).
fn hits(s: &mut Sim, face: f32, seen: Option<f64>) -> usize {
    let feet = s.actors[0].mv.pos;
    let mut hits = 0;
    for up in 1..=15 {
        for side in -3..=3 {
            let from = vec3(feet.x + side as f32 * 0.1, feet.y + up as f32 * 0.1, face - 6.0);
            s.net.view[1] = seen;
            s.actors[0].health = 100.0;
            s.events.clear();
            s.mounted_shot(1, from, Vec3::Z, 9.0, (1.0, 0.0, 0.0));
            hits += usize::from(dealt(&s.events, 0) > 0.0);
        }
    }
    hits
}

#[test]
fn who_has_just_gone_behind_a_wall_is_hit_where_he_was_seen() {
    let (mut s, face) = arena_with_wall();
    run(&mut s, 40, |_, t, i| i[0].crouch_pressed = t == 0);
    let open = stand(&mut s, face - 1.5);
    stand(&mut s, face + pal_move::RADIUS);
    assert_eq!(hits(&mut s, face, None), 0, "now he is behind the wall");
    let then = hits(&mut s, face, Some(open));
    assert!(then > 10, "only {then} shots hit him where he was seen");
}

#[test]
fn who_was_seen_behind_the_wall_is_not_hit_through_it() {
    let (mut s, face) = arena_with_wall();
    run(&mut s, 40, |_, t, i| i[0].crouch_pressed = t == 0);
    let cover = stand(&mut s, face + pal_move::RADIUS);
    stand(&mut s, face - 1.5);
    assert_eq!(hits(&mut s, face, Some(cover)), 0, "what sticks through the wall counted");
    let now = hits(&mut s, face, None);
    assert!(now > 10, "only {now} shots hit him in the open");
}
