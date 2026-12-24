//! The eight painted rocks: standing, painted, and the number tells the truth.
use pal_core::*;
use pal_world::places::landmarks::{self, ROCKS};
use pal_world::*;

/// Every rock and its paint stand where the plan says, and a locker waits within a step of where the number sends the reader, off the road.
#[test]
fn numbers_lead_to_lockers() {
    let reg = proxy::dev_registry();
    let g = generate_full(ISLAND_SEED, &reg);
    let w = &g.world;
    let mut bad = vec![];
    for (i, r) in ROCKS.iter().enumerate() {
        let stands = |name: &str| w.objects.iter().any(|o| reg.asset(o.mesh).name == name && vec2(o.pos.x, o.pos.z).distance(r.at) < 0.1);
        if !stands("nature/rock_l_b") { bad.push(format!("no rock at {}", r.at)) }
        if !stands(&landmarks::mark_name(i)) { bad.push(format!("no paint at {}", r.at)) }
        // the direction the paint was given is the one the locker was placed by
        let Some(mark) = w.objects.iter().find(|o| reg.asset(o.mesh).name == landmarks::mark_name(i)) else { continue };
        let f = mark.rot * -Vec3::Z;
        let (want, _) = r.locker(vec2(f.x, f.z));
        let near = w.loot.iter().filter(|l| l.kind == LootKind::Chest).map(|l| vec2(l.pos.x, l.pos.z).distance(want)).fold(f32::MAX, f32::min);
        let road = g.plan.roads.iter().flat_map(|q| terrain::road_line(q).windows(2).map(|s| terrain::seg_dist(r.at, s[0], s[1]).0 - q.half).collect::<Vec<_>>()).fold(f32::MAX, f32::min);
        println!("painted rock {i} at {}: {} steps, locker {near:.2} m from there, {road:.0} m off the road, height {:.1}, slope {:.2}", r.at, r.steps, mark.pos.y, w.terrain.hf.normal(r.at.x, r.at.y).y);
        let eye = r.at + vec2(f.x, f.z) * 9.0 - vec2(f.z, -f.x) * 1.6; // left of the number, so a picture from here shows it beside the player
        println!("camera {i} {:.1} {:.1} {:.0}", eye.x, eye.y, f.x.atan2(f.z).to_degrees());
        if near > 0.8 { bad.push(format!("rock at {}: the nearest locker is {near:.1} m from where the number sends you", r.at)) }
        if road < 6.0 { bad.push(format!("rock at {} stands {road:.1} m from a road", r.at)) }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
