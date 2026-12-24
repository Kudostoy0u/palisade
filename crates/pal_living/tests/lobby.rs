//! What breaks, falls or opens while everybody waits for the Courier is whole again at departure.
mod common;
use common::*;

fn waiting() -> Set {
    let things = vec![
        obj("nature/oak_a", vec3(14.0, 0.0, 0.0), 0.0),
        obj("nature/oak_a", vec3(-14.0, 0.0, 0.0), 0.0),
        obj("nature/rock_m_a", vec3(0.0, 0.0, 12.0), 0.0),
        obj("clutter/fridge", vec3(6.0, 0.0, 12.0), 0.0),
    ];
    let mut t = set(house(things), &[vec3(0.0, 0.0, 30.0)]);
    t.l.alive = false;
    t.s.phase = Phase::Lobby;
    t.s.lobby_t = 6.0;
    t
}

fn named(t: &Set, name: &str) -> u32 {
    t.s.world.objects.iter().position(|o| o.mesh == reg().id(name)).expect(name) as u32
}

fn strike(t: &mut Set, object: u32) {
    t.s.harm_solid(Owner::Object(object), 1e6, Vec3::Y * Y);
    assert!(!t.s.objects[object as usize].alive);
}

fn depart(t: &mut Set, last: Option<u32>) {
    while t.s.lobby_t > DT {
        t.wait(1);
    }
    if let Some(o) = last {
        strike(t, o);
    }
    t.wait(1);
    assert!(t.s.phase == Phase::Transport);
}

/// Colliders in order, objects, and the living crate's own state.
fn portrait(t: &Set) -> (String, u64) {
    let mut near = vec![];
    t.s.phys.gather(Vec3::splat(-1000.0), Vec3::splat(1000.0), &mut near);
    let loot: Vec<String> = t.s.pickups.iter().map(|p| format!("{p:?}")).collect();
    (format!("{near:?} {:?} {loot:?}", t.s.objects), t.l.hash())
}

#[test]
fn whatever_broke_is_whole_at_departure() {
    let mut quiet = waiting();
    let first = portrait(&quiet);
    depart(&mut quiet, None);
    assert!(portrait(&quiet) == first);
    let door = quiet.door().object;
    let (wall, oak) = (named(&quiet, "kit/suburb/wall_door"), named(&quiet, "nature/oak_a"));
    let (rock, fridge) = (named(&quiet, "nature/rock_m_a"), named(&quiet, "clutter/fridge"));
    let cases: [(&str, Vec<u32>, Option<u32>); 5] = [
        ("the leaf", vec![door], None),
        ("the wall it hangs in", vec![wall], None),
        ("tree, rock and fridge", vec![oak, rock, fridge], None),
        ("a tree in the very last moment", vec![], Some(oak)),
        ("everything", vec![door, wall, oak, rock, fridge], Some(oak + 1)),
    ];
    for (what, early, last) in cases {
        let mut t = waiting();
        t.wait(30);
        for o in early {
            strike(&mut t, o);
            t.wait(20);
        }
        depart(&mut t, last);
        assert!(t.s.objects.iter().all(|o| o.alive), "{what}");
        assert!(t.l.trees.falls.is_empty() && t.l.trees.stumps.is_empty() && t.l.remains.all.is_empty(), "{what}");
        assert_eq!(portrait(&t), first, "{what}");
        // a tree breaks and falls once more in the match
        t.s.phase = Phase::Playing;
        t.ev.clear();
        strike(&mut t, oak);
        t.wait(240);
        assert_eq!(t.count(|e| matches!(e, LivingEvent::TreeDown { .. })), 1, "{what}");
    }
}

#[test]
fn an_open_door_is_shut_again_and_shown() {
    let mut t = waiting();
    let first = portrait(&t);
    let door = t.door().object;
    assert!(t.l.doors.open(&mut t.s, 0, 1.0, None, true, 1.0));
    t.wait(90);
    assert!(t.door().angle.abs() > 1.0);
    let mut seen = vec![];
    t.l.drain_visible(|o, show| seen.push((o, show)));
    assert_eq!(seen, [(door, false)]);
    depart(&mut t, None);
    assert_eq!(portrait(&t), first);
    seen.clear();
    t.l.drain_visible(|o, show| seen.push((o, show)));
    assert_eq!(seen, [(door, true)]);
}

/// Ball, cone and castle kicked over, a lamp shot out, a swing set going: all of it as the island was built, and shown there.
#[test]
fn what_was_moved_lies_at_its_place() {
    let names = ["clutter/beach_ball", "clutter/traffic_cone", "clutter/sand_castle", "clutter/lamp_post", "clutter/swing_set"];
    let things = names.iter().enumerate().map(|(k, m)| obj(m, vec3(k as f32 * 8.0, 0.0, 0.0), 0.3)).collect();
    let mut t = set(world(things), &[vec3(60.0, 0.0, 60.0)]);
    t.l.alive = false;
    t.s.phase = Phase::Lobby;
    t.s.lobby_t = 4.0;
    let first = portrait(&t);
    let mut shown = [true; 5];
    // a blast at each of them, inside the tick as in the game
    for k in 0..5 {
        for up in [0.2, 1.0, 2.0, 3.0, 4.0] {
            let i = t.idle();
            t.l.before(&mut t.s, &i);
            t.s.step(&i);
            t.s.events.push(GameEvent::Explosion { pos: vec3(k as f32 * 8.0 + 0.4, Y + up, 0.5), radius: 1.5 });
            t.l.after(&mut t.s);
            t.s.events.clear();
        }
    }
    t.wait(60);
    t.l.drain_visible(|o, show| shown[o as usize] = show);
    assert_eq!(shown, [false; 5], "all five were touched");
    assert!(portrait(&t) != first);
    depart(&mut t, None);
    t.l.drain_visible(|o, show| shown[o as usize] = show);
    assert_eq!(shown, [true; 5]);
    assert_eq!(portrait(&t), first);
    assert!(t.l.lamps.out.is_empty() && t.l.lamps.count() == 1);
}
