//! Supply crates: everybody has the marks on the map, however far away; that one was opened learns only who is near.
mod two;
use glam::*;
use two::{Mac, Two};

#[test]
fn everybody_has_the_marks_and_only_who_is_near_learns_of_the_opening() {
    let mut two = Two::new(|r| r.host.sim.actors[0].mv.pos);
    assert!(two.ada.sim.supply_on_map() && two.ada.sim.supply_marks().is_empty(), "the first word is an empty list");
    // one crate beside Bo, on the ground; Ada is far away
    let p = two.at();
    let far = two.room.host.cars.cars.iter().map(|c| c.body.pos).max_by(|a, b| a.distance(p).total_cmp(&b.distance(p))).unwrap();
    assert!(far.distance(p) > 400.0);
    two.room.host.sim.actors[two.a].mv = pal_move::MoveState::spawn(far + vec3(0.0, 2.0, 5.0), 0.0, pal_core::MoveMode::Ground);
    let crate_ = pal_sim::Supply { id: 0, pos: p + vec3(6.0, 0.0, 0.0), ground_y: p.y, landed: true, opened: false, hp: 0.0 };
    two.room.host.sim.set_supply(0, crate_);
    two.run(60, |_, _| Default::default());
    let marks = |mac: &Mac| mac.sim.supply_marks();
    let there = vec2(p.x + 6.0, p.z);
    for (name, mac) in [("Ada", &two.ada), ("Bo", &two.bo)] {
        assert_eq!(marks(mac).len(), 1, "{name}");
        assert!(marks(mac)[0].distance(there) < 0.5, "{name}: {:?} instead of {there:?}", marks(mac));
    }
    two.room.host.sim.supplies[0].opened = true;
    two.run(60, |_, _| Default::default());
    assert!(two.bo.sim.supplies[0].opened, "Bo stands beside it");
    assert!(two.ada.sim.supplies.iter().all(|s| !s.opened), "Ada is far away");
    two.run(60 * 18, |_, _| Default::default());
    assert_eq!([marks(&two.ada).len(), marks(&two.bo).len()], [1, 1], "19 seconds after the opening");
    two.run(60 * 2, |_, _| Default::default());
    assert_eq!([marks(&two.ada).len(), marks(&two.bo).len()], [0, 0], "21 seconds after it");
    assert!(two.ada.sim.supplies.iter().all(|s| !s.opened), "still nothing for Ada");
}
