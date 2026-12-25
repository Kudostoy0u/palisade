//! MOV-14 for the tower crane in the city: a player on foot (real controller, no building) gets from the yard to the ring, to the locker in the cab and out to the end of the walk.
#![cfg(feature = "world")]
use pal_core::*;
use pal_qa::foot::Land;
use pal_qa::*;

#[test] #[ignore] fn the_city_crane_on_foot() { let mut c = Checks::new(); let (w, reg) = real_world(); let Some(o) = w.objects.iter().find(|o| reg.asset(o.mesh).name == "crane/mast") else { println!("the crane is switched off"); return };
    let goals: Vec<(String, Vec3)> = w.loot.iter().filter(|l| (l.pos - o.pos).with_y(0.0).length() < 40.0 && l.pos.y > o.pos.y + 30.0).map(|l| (format!("{:?}", l.kind), l.pos)).collect(); let (o, reg) = (o.clone(), reg); let land = Land::new(w, reg); let p = &land.phys;
    let from: Vec<Vec3> = (0..24).filter_map(|k| { let a = k as f32 * std::f32::consts::TAU / 24.0; let q = o.pos + vec3(a.cos(), 0.0, a.sin()) * 12.0; let q = q.with_y(p.ground(q.x, q.z) + 0.02); land.free(q).then_some(q) }).collect();
    let mut near = vec![99.0f32; goals.len()]; let mut top = -99.0f32; let mut levels = std::collections::BTreeSet::new();
    let (n, _) = land.explore(&from, 200000, |q| (q - o.pos).with_y(0.0).length() < 42.0 && q.y > o.pos.y - 1.0 && (q.y > o.pos.y + 34.0 || (q - o.pos).with_y(0.0).length() < 14.0), |q| q.y, |q| { top = top.max(q.y); levels.insert(((q.y - o.pos.y) * 0.5).floor() as i32); for (i, g) in goals.iter().enumerate() { near[i] = near[i].min(g.1.distance(q)) } false });
    println!("{} starts, {n} places, highest {:.2} m over the street, {} of 18 flights seen", from.len(), top - o.pos.y, levels.iter().filter(|l| (0..18).contains(*l)).count());
    c.ok("MOV-14", "ring of the crane reached on foot", top > o.pos.y + 36.0, format!("{:.2} m", top - o.pos.y)); c.ok("MOV-14", "loot up there", goals.len() == 2, format!("{goals:?}"));
    for (g, d) in goals.iter().zip(&near) { c.ok("MOV-14", &format!("{} at {:.1} within reach", g.0, g.1), *d < 1.5, format!("{d:.2} m")) }
    // and down again from the end of the walk, on foot, highest places first, so that every flight is trodden
    let at = |v: Vec3| o.pos + o.rot * v; let end = goals.iter().map(|g| g.1).find(|g| (*g - o.pos).with_y(0.0).length() > 12.0).unwrap_or(at(vec3(0.0, 36.4, -20.0))); let mut low = 99.0f32; let mut lv = std::collections::BTreeSet::new();
    let starts: Vec<Vec3> = (0..9).map(|k| end + vec3((k % 3) as f32 - 1.0, 0.0, (k / 3) as f32 - 1.0) * 0.3 + Vec3::Y * 0.05).filter(|q| land.free(*q)).collect();
    land.explore(&starts, 200000, |q| { let l = o.rot.inverse() * (q - o.pos); l.y > 35.5 || l.x.abs().max(l.z.abs()) < 2.5 }, |q| q.y, |q| { low = low.min(q.y); lv.insert(((q.y - o.pos.y) * 0.5).floor() as i32); q.y < o.pos.y + 1.0 });
    let seen = lv.iter().filter(|l| (0..18).contains(*l)).count(); c.ok("MOV-14", "from the end of the walk down to the yard", low < o.pos.y + 1.0 && seen == 18, format!("{} starts, down to {:.2} m, {seen} of 18 flights", starts.len(), low - o.pos.y));
    // the cab is no bunker: head and chest of somebody standing in it can be hit from many places round about
    let mut hit = [0usize; 2]; let mut all = [0usize; 2]; for (band, h, far) in [(0usize, 1.6f32, [35.0f32, 60.0, 90.0]), (1, 20.0, [40.0, 70.0, 110.0])] { for k in 0..48 { for r in far { let a = k as f32 * std::f32::consts::TAU / 48.0; let q = o.pos + vec3(a.cos(), 0.0, a.sin()) * r; let g = p.ground(q.x, q.z); let eye = q.with_y(g + h); all[band] += 1;
        if [1.0f32, 1.55].iter().any(|y| [2.9f32, 3.6, 4.3].iter().any(|x| { let t = at(vec3(*x, 36.35 + y, 0.0)); let d = t - eye; let l = d.length(); p.raycast(eye, d / l, l - 0.35, |_| false).is_none() })) { hit[band] += 1 } } } }
    println!("somebody in the cab can be hit from {} of {} places in the street and {} of {} at roof height", hit[0], all[0], hit[1], all[1]); c.ok("MOV-14", "the cab is no bunker", hit[0] >= 5 && hit[1] >= 20, format!("{hit:?} of {all:?}")); c.done() }
