//! Whoever crouches at a wall and leans over is not hit through it, although head and arms reach further than his body collides.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;

/// Ticks to get down, walk up to the wall and settle.
const SETTLE: usize = 45;
/// Ticks watched after that: a whole blow, or a throw up to well after the release.
const WATCHED: usize = 40;

struct Case {
    name: &'static str,
    item: Option<ItemKind>,
    stick: Vec2,
    fire: bool,
}

/// Somebody close in front of a metal wall that he looks at, and one more actor who shoots.
fn at_a_wall() -> (Sim, f32, u32) {
    let mut s = arena(&[vec3(0.5, 0.0, 0.0), vec3(0.0, 0.0, 60.0)]);
    let feet = s.actors[0].mv.pos;
    let eye = feet + Vec3::Y * 1.62;
    let target = s.build.target_moving(None, eye, 0.0, 0.0, feet, Vec3::ZERO, PieceKind::Wall, 0, &s.phys);
    let id = s.build.place(&target, Resource::Metal, 0, &mut s.phys).expect("a wall on the empty plain");
    let hit = s.phys.raycast(eye, Vec3::NEG_Z, 10.0, |_| false).expect("the wall is ahead of him");
    s.actors[0].mv.pos.z = hit.pos.z + pal_move::RADIUS + 0.3;
    (s, hit.pos.z, id)
}

/// Shots from behind the wall at everything he could show, straight and slanting. How many hit him.
fn shots_through(s: &mut Sim, face: f32) -> usize {
    let feet = s.actors[0].mv.pos;
    let mut hits = 0;
    for up in 1..=15 {
        for side in -3..=3 {
            for slant in [-0.4f32, 0.0, 0.4] {
                let through = vec3(feet.x + side as f32 * 0.1, feet.y + up as f32 * 0.1, face);
                let dir = vec3(slant, 0.0, 1.0).normalize();
                s.actors[0].health = 100.0;
                s.events.clear();
                s.mounted_shot(1, through - dir * 5.0, dir, 6.0, (1.0, 0.0, 0.0));
                hits += (dealt(&s.events, 0) > 0.0) as usize;
            }
        }
    }
    s.events.clear();
    hits
}

#[test]
fn nobody_is_hit_through_the_wall_he_crouches_at() {
    let cases = [
        Case { name: "still", item: None, stick: Vec2::ZERO, fire: false },
        Case { name: "pushing", item: None, stick: Vec2::Y, fire: false },
        Case { name: "creeping sideways", item: None, stick: vec2(0.8, 0.5), fire: false },
        Case { name: "blow", item: None, stick: Vec2::Y, fire: true },
        Case { name: "throw", item: Some(ItemKind::Grenade), stick: Vec2::Y, fire: true },
    ];
    for case in cases {
        let mut without = 0;
        for pitch in [-1.4f32, -0.9, -0.4, 0.0, 0.7, 1.4] {
            let (mut s, face, wall) = at_a_wall();
            if let Some(item) = case.item {
                arm(&mut s, 0, item);
            }
            for t in 0..SETTLE + WATCHED {
                run(&mut s, 1, |_, _, i| {
                    i[0].crouch_pressed = t == 0;
                    i[0].pitch = pitch;
                    // up to the wall first; along it only for the ticks that are watched, so that he stays behind it
                    i[0].mv = if t < SETTLE - 10 { Vec2::Y } else { case.stick };
                    i[0].fire = case.fire && t >= SETTLE;
                });
                if t < SETTLE {
                    continue;
                }
                assert!(s.actors[0].mv.crouch && s.build.pieces.contains_key(&wall), "{} {pitch}: he or the wall is gone", case.name);
                let gap = s.actors[0].mv.pos.z - face;
                assert!(gap < pal_move::RADIUS + 0.05, "{} {pitch}: he stands {gap:.2} m from the wall", case.name);
                let hits = shots_through(&mut s, face);
                assert_eq!(hits, 0, "{}, pitch {pitch}, tick {t}: {hits} shots hit him through the wall", case.name);
            }
            // the same shots find him as soon as the wall is gone
            s.build.destroy(wall, &mut s.phys);
            without += shots_through(&mut s, face);
        }
        println!("wall cover, {}: 0 hits with the wall, {without} of {} shots without it", case.name, 6 * 15 * 7 * 3);
        assert!(without > 300, "{}: only {without} shots find him without the wall", case.name);
    }
}

/// The stop is for walls only: in the open every shot that the shapes catch still counts.
#[test]
fn in_the_open_nothing_is_stopped() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, 60.0)]);
    run(&mut s, 40, |_, t, i| i[0].crouch_pressed = t == 0);
    let shapes = hit_shapes(&s.actors[0]);
    for turn in 0..8 {
        let dir = math::yaw_dir(turn as f32 * std::f32::consts::FRAC_PI_4);
        for target in [shapes.head, shapes.body[0].0, shapes.body[1].0] {
            s.actors[0].health = 100.0;
            s.events.clear();
            s.mounted_shot(1, target - dir * 5.0, dir, 20.0, (1.0, 0.0, 0.0));
            assert!(dealt(&s.events, 0) > 0.0, "turn {turn}: a shot at {target} is stopped");
        }
    }
}
