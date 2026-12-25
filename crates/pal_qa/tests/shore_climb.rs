//! MOV-15 for the large things on the beaches: a player on foot (real controller, no building) gets into the sand castle, up to its wall and out by either gate; a swimmer gets onto the raft, up to the platform and down the slide.
#![cfg(feature = "world")]
use pal_core::*;
use pal_qa::foot::Land;
use pal_qa::*;

#[test] #[ignore] fn the_big_things_on_the_beach() { let mut c = Checks::new(); let (w, reg) = real_world();
    let find = |n: &str| w.objects.iter().find(|o| reg.asset(o.mesh).name == n).cloned(); let (Some(fort), Some(raft)) = (find("clutter/sand_fort"), find("clutter/raft_slide")) else { println!("the beaches are switched off"); return };
    let chest = w.loot.iter().filter(|l| (l.pos - fort.pos).length() < 5.0).map(|l| l.pos).collect::<Vec<_>>(); let land = Land::new(w, reg); let p = &land.phys;
    let near = |o: &WorldObject, q: Vec3| o.rot.inverse() * (q - o.pos); let ground = |q: Vec3| q.with_y(p.ground(q.x, q.z) + 0.05);
    // from outside in: the wall and the chest
    let from: Vec<Vec3> = (0..16).map(|k| { let a = k as f32 * std::f32::consts::TAU / 16.0; ground(fort.pos + vec3(a.cos(), 0.0, a.sin()) * 7.5) }).filter(|q| land.free(*q)).collect(); let (mut top, mut reach) = (-9.0f32, vec![99.0f32; chest.len()]); let mut wall: Vec<Vec3> = vec![];
    let (n, _) = land.explore(&from, 60000, |q| (q - fort.pos).with_y(0.0).length() < 9.0, |q| q.y, |q| { let l = near(&fort, q); top = top.max(l.y); if (2.35..2.6).contains(&l.y) { wall.push(q) } for (r, g) in reach.iter_mut().zip(&chest) { *r = r.min(g.distance(q)) } false });
    println!("castle: {} starts, {n} places, highest {top:.2} m", from.len()); c.ok("MOV-15", "up to the castle's wall", top > 2.3, format!("{top:.2} m")); c.ok("MOV-15", "loot in the castle within reach", !chest.is_empty() && reach.iter().all(|r| *r < 1.5), format!("{reach:.2?}"));
    // from the court out: each gate alone, staying on the ground
    for (name, out) in [("the gate to the sea", Vec3::NEG_Z), ("the gate at the side", Vec3::X)] { let start = ground(fort.pos + fort.rot * vec3(0.3, 0.0, -0.3)); let side = vec3(out.z.abs(), 0.0, out.x.abs()); let mut far = 0.0f32;
        land.explore(&[start], 20000, |q| { let l = near(&fort, q); l.y < 1.0 && (l.x.abs().max(l.z.abs()) < 2.2 || (l.dot(out) > 0.0 && l.dot(side).abs() < 1.0)) }, |q| near(&fort, q).dot(out), |q| { far = far.max(near(&fort, q).dot(out)); far > 5.5 }); c.ok("MOV-15", &format!("out by {name}"), far > 5.5, format!("{far:.1} m from the middle")) }
    // from the wall down again, without going back the way of the test: from places on the wall that the climber found, highest first
    let tops: Vec<Vec3> = wall.iter().step_by((wall.len() / 6).max(1)).copied().collect(); println!("{} places on the wall, e.g. {:.1?}", wall.len(), tops.iter().map(|q| near(&fort, *q)).collect::<Vec<_>>()); let mut low = 9.0f32; land.explore(&tops, 20000, |q| (q - fort.pos).with_y(0.0).length() < 9.0, |q| q.y, |q| { low = low.min(near(&fort, q).y); low < 0.5 }); c.ok("MOV-15", "and down from the wall", !tops.is_empty() && low < 0.5, format!("{} starts, down to {low:.2} m", tops.len()));
    // the raft: out of the water, up, and down the slide into it
    let from: Vec<Vec3> = [vec3(-1.4, -1.0, 5.5), vec3(0.0, -1.0, 6.0), vec3(5.0, -1.0, 0.0), vec3(-5.0, -1.0, 0.0)].iter().map(|v| raft.pos + raft.rot * *v).filter(|q| land.free(*q)).collect(); let (mut top, mut deck) = (-9.0f32, false);
    let (n, _) = land.explore(&from, 60000, |q| (q - raft.pos).with_y(0.0).length() < 8.0, |q| q.y, |q| { let l = near(&raft, q); top = top.max(l.y); deck |= (0.3..0.7).contains(&l.y) && l.x.abs() < 2.2 && l.z.abs() < 2.8; false });
    println!("raft: {} starts in the water, {n} places, highest {top:.2} m", from.len()); c.ok("MOV-15", "a swimmer gets onto the raft", deck, deck); c.ok("MOV-15", "and up to its platform", top > 2.3, format!("{top:.2} m"));
    let start = raft.pos + raft.rot * vec3(0.35, 2.45, -0.5); let mut end = 9.0f32; land.explore(&[start], 20000, |q| { let l = near(&raft, q); (l.x - 0.35).abs() < 0.6 && l.z < 0.4 }, |q| -near(&raft, q).z, |q| { end = end.min(near(&raft, q).z); end < -5.0 }); c.ok("MOV-15", "down the slide into the water", end < -5.0, format!("{:.1} m from the middle", -end));
    c.done() }

/// What `Shore` in places/beaches.rs may leave out, and why: mesh, place, metres round it.
const MAY_GO: &[(&str, Vec2, f32, &str)] = &[];
/// The same thing, also in another finish: the island sets `clutter/crate_stack.b` where the plan says `clutter/crate_stack`, so that neighbours are no twins.
fn same(stands: &str, meant: &str) -> bool { stands.strip_prefix(meant).is_some_and(|rest| rest.is_empty() || matches!(rest.as_bytes(), [b'.', b'a'..=b'z'])) }
/// Every single piece that the beaches were given stands on the finished island, within the few metres that `dress` may move it. `Shore` skips ground that belongs to somebody else, and without this nobody hears of it (QA-061).
#[test] #[ignore] fn nothing_is_missing_on_the_beaches() { let mut c = Checks::new(); let (w, reg) = real_world(); let plan = real_plan(); let xz = |p: Vec3| vec2(p.x, p.z); let mut gone = vec![]; let mut moved = 0;
    for (m, q) in &plan.meant { let d = if m == "loot" { w.loot.iter().map(|l| xz(l.pos).distance(*q)).fold(f32::MAX, f32::min) } else { w.objects.iter().filter(|o| same(&reg.asset(o.mesh).name, m)).map(|o| xz(o.pos).distance(*q)).fold(f32::MAX, f32::min) };
        moved += (d > 0.5 && d < 4.0) as usize; if d >= 4.0 && !MAY_GO.iter().any(|g| g.0 == m && g.1.distance(*q) < g.2) { println!("  MISSING {m} at {:.1} {:.1}, the next one {d:.0} m away", q.x, q.y); gone.push(m.clone()) } }
    println!("{} pieces meant, {moved} moved by up to 4 m", plan.meant.len()); c.ok("VIS-06", "every piece given to the beaches stands there", gone.is_empty() && !plan.meant.is_empty(), format!("{} missing", gone.len())); c.done() }
