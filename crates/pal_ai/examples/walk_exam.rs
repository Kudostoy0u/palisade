//! Navigation exam on the real island: a lone walker goes from outdoors to every locker. Prints success rate and where it fails.
use pal_ai::{nav::*, travel::*};
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::sync::Arc;
fn main() {
    let mut reg = MeshRegistry::new(); if std::env::var_os("PAL_PROXY").is_none() { pal_props::register(&mut reg); } pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg);
    let w = Arc::new(pal_world::generate(1, &reg)); let s0 = Sim::new(w.clone(), &reg, &SimConfig { seed: 1, bots: 1, ground_start: true }); let n = s0.chests.len(); let nav = NavGrid::build(&s0.phys, &w.water);
    let only: Option<usize> = std::env::args().nth(1).and_then(|s| s.parse().ok()); let out = std::env::args().any(|s| s == "out");
    if std::env::args().any(|s| s == "spots") { // places where bots were seen struggling
        for q in [vec3(520.1, 4.8, -112.3), vec3(-2.2, 4.8, 245.0), vec3(-140.0, 24.8, -312.9), vec3(-51.0, 11.9, -701.1), vec3(-56.5, 13.1, -690.5), vec3(-55.7, 12.5, -691.4), vec3(-140.7, 8.5, 401.1), vec3(-296.4, 47.4, -598.2), vec3(243.1, 13.0, -358.0), vec3(537.8, 12.5, -74.4), vec3(-407.3, 79.2, -579.5), vec3(568.0, 6.0, -72.0), vec3(-415.0, 107.0, -427.0), vec3(-59.5, 12.2, -707.2)] {
            let mut ps = PathService::new(); let to = nav.nearest(&s0.phys, vec3(q.x * 0.8, s0.phys.ground(q.x * 0.8, q.z * 0.8), q.z * 0.8), 20.0).unwrap_or(q); let mut o = String::new();
            for (n, t) in [("near", nav.nearest(&s0.phys, vec3(q.x + 20.0, s0.phys.ground(q.x + 20.0, q.z), q.z), 12.0).unwrap_or(q)), ("far", to)] { ps.request(1, q, t); for _ in 0..200 { ps.run(&nav, &s0.phys, 2000); } let r = ps.take(1); o += &format!(" {n} {t:.0}: {:?};", r.map(|(k, r)| (k, r.complete, r.pts.len(), r.pts.first().map(|p| p.p - q)))) }
            let own = |y: f32| { let mut c = vec![]; s0.phys.capsule_contacts(q + Vec3::Y * y, q + Vec3::Y * (y + 0.1), 0.6, &mut c, |_| false); c.iter().map(|c| match c.owner { phys::Owner::Object(i) => format!("{} {:?} d{:.2}", reg.meshes[s0.world.objects[i as usize].mesh.0 as usize].name, s0.world.objects[i as usize].pos - q, c.depth), o => format!("{o:?}") }).collect::<Vec<_>>() }; println!("reached what: at feet {:?} chest {:?} head {:?}", own(0.1), own(0.9), own(1.6)); println!("reached spot {q:.1} ground {:.1} slope {:.2} walkable {} nearest {:?}{o}{}", s0.phys.ground(q.x, q.z), s0.phys.hf.normal(q.x, q.z).y, nav.walkable(&s0.phys, q), nav.nearest(&s0.phys, q, 4.0).map(|p| p - q), nav.dump(&s0.phys, q, 5)) }
        return }
    let v: Vec<f32> = std::env::args().skip_while(|s| s != "line").skip(1).take(4).filter_map(|s| s.parse().ok()).collect();
    if let [x0, z0, x1, z1] = v[..] { // `line x0 z0 x1 z1`: one walker from the highest surface at one place to that at another, 90 s at most, with his track
        let on = |x: f32, z: f32| { let g = s0.phys.ground(x, z); nav.nearest(&s0.phys, vec3(x, s0.surface_y(x, z, g + 60.0), z), 6.0).unwrap_or(vec3(x, g, z)) }; let (a0, goal) = (on(x0, z0), on(x1, z1)); println!("line: {a0:.1} -> {goal:.1}, coarse points along it:");
        let mut s = Sim::new(w.clone(), &reg, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; let mut rng = math::Rng::new(5); let mut paths = PathService::new(); let mut tr = Travel::new(1); s.actors[1].mv = pal_move::MoveState::spawn(a0, 0.0, MoveMode::Ground); s.actors[1].mv.grounded = true; let mut inp = [InputFrame::default(); 2]; let mut bad = 0;
        for tick in 0..60 * 90 { let a = &s.actors[1]; let k = tr.go(&s, &nav, &mut paths, &mut rng, a, goal, 1.5); paths.run(&nav, &s.phys, 420); bad += k.failed as u32; if k.arrived { println!("line: ARRIVED after {:.1} s, stuck {:.1} s, failed on {bad} ticks", tick as f32 * DT, tr.stuck); return }
            if tick % 60 == 0 { println!("  {:4.0} s at {:.1} next {:?} failed {} | {}", tick as f32 * DT, a.mv.pos, tr.path_ahead().map(|p| (p - a.mv.pos).round()), k.failed, tr.debug(s.time)) } let yaw = if k.dir.length() > 0.1 { math::damp_angle(a.mv.yaw, math::dir_to_yaw_pitch(vec3(k.dir.x, 0.0, k.dir.y)).0, 9.0, DT) } else { a.mv.yaw }; let (f, r) = (math::yaw_dir(yaw), math::yaw_right(yaw));
            inp[1] = InputFrame { yaw, mv: vec2(k.dir.x * r.x + k.dir.y * r.z, k.dir.x * f.x + k.dir.y * f.z), jump: k.jump, jump_pressed: k.jump, sprint: true, ..Default::default() }; s.step(&inp); s.events.clear() } println!("line: NOT ARRIVED, stuck {:.1} s, failed on {bad} ticks", tr.stuck); return }
    let v: Vec<f32> = std::env::args().skip_while(|s| s != "from").skip(1).take(3).filter_map(|s| s.parse().ok()).collect();
    if let [x, y, z] = v[..] { // `from x y z`: put walkers into a corner somebody got stuck in, 48 starts within 0.5 m, and let each go 15 m in its own direction
        let r: Vec<(bool, f32, Vec3)> = (0..48usize).into_par_iter().map(|i| { let mut s = Sim::new(w.clone(), &reg, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; let mut rng = math::Rng::new(i as u64); let mut paths = PathService::new(); let mut tr = Travel::new(1);
            let o = rng.in_disc() * 0.5; let start = vec3(x + o.x, y + 0.05, z + o.y); let g = start + vec3((i as f32 * 0.1309).cos(), 0.0, (i as f32 * 0.1309).sin()) * 15.0; let goal = nav.nearest(&s.phys, vec3(g.x, s.phys.ground(g.x, g.z), g.z), 12.0).unwrap_or(g); s.actors[1].mv = pal_move::MoveState::spawn(start, 0.0, MoveMode::Ground); s.actors[1].mv.grounded = true; let mut inp = [InputFrame::default(); 2];
            for tick in 0..60 * 30 { let a = &s.actors[1]; let k = tr.go(&s, &nav, &mut paths, &mut rng, a, goal, 1.5); paths.run(&nav, &s.phys, 420); if k.arrived { return (true, tick as f32 * DT, Vec3::ZERO) } let yaw = if k.dir.length() > 0.1 { math::damp_angle(a.mv.yaw, math::dir_to_yaw_pitch(vec3(k.dir.x, 0.0, k.dir.y)).0, 9.0, DT) } else { a.mv.yaw }; let (f, r) = (math::yaw_dir(yaw), math::yaw_right(yaw));
                inp[1] = InputFrame { yaw, mv: vec2(k.dir.x * r.x + k.dir.y * r.z, k.dir.x * f.x + k.dir.y * f.z), jump: k.jump, jump_pressed: k.jump, sprint: true, ..Default::default() }; s.step(&inp); s.events.clear() } (false, 30.0, s.actors[1].mv.pos - start) }).collect();
        let ok = r.iter().filter(|r| r.0).count(); println!("reached from {x} {y} {z}: {ok}/48 got out and arrived, mean {:.1} s; the others moved {:?}", r.iter().filter(|r| r.0).map(|r| r.1).sum::<f32>() / ok.max(1) as f32, r.iter().filter(|r| !r.0).map(|r| (r.2.length() * 10.0).round() / 10.0).collect::<Vec<_>>()); println!("{}", nav.dump(&s0.phys, vec3(x, y, z), 5)); return }
    let r: Vec<(usize, bool, f32, f32, Vec3, String)> = (0..n).into_par_iter().filter(|i| only.map_or(true, |o| o == *i)).map(|i| {
        let mut s = Sim::new(w.clone(), &reg, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; let mut goal = s.chests[i].pos; let mut rng = math::Rng::new(i as u64); let mut paths = PathService::new(); let mut tr = Travel::new(1);
        // start 25-45 m away on open ground
        let mut start = goal; for k in 0..400 { let q = Vec2::from_angle(rng.f() * 6.28) * (if out { 60.0 } else { 24.0 } + k as f32 * 0.1); let (x, z) = (goal.x + q.x, goal.z + q.y); let g = s.phys.ground(x, z); if g > 0.3 && s.surface_y(x, z, g + 60.0) < g + 0.1 && nav.walkable(&s.phys, vec3(x, g, z)) { start = vec3(x, g, z); break } }
        if out { let g = nav.nearest(&s.phys, goal, 3.0).unwrap_or(goal); goal = start; start = g }
        s.actors[1].mv = pal_move::MoveState::spawn(start, 0.0, MoveMode::Ground); s.actors[1].mv.grounded = true; let mut log = String::new(); let mut ok = false; let mut inp = [InputFrame::default(); 2]; let mut t = 0.0;
        for tick in 0..60 * 40 { let a = &s.actors[1]; let k = tr.go(&s, &nav, &mut paths, &mut rng, a, goal, if out { 4.0 } else { 1.75 }); paths.run(&nav, &s.phys, 420); t = tick as f32 * DT; if k.arrived { ok = true; break }
            if only.is_some() && tick % 15 == 0 { log += &format!("\n   t{t:5.1} pos {:.2} vel {:.1} dir {:.2} lvl {} next {:?} failed {} dig {:?} jump {}", a.mv.pos, a.mv.vel, k.dir, tr.level, tr.path_ahead(), k.failed, k.dig.map(|d| d.owner), k.jump) }
            let yaw = if k.dir.length() > 0.1 { math::damp_angle(a.mv.yaw, math::dir_to_yaw_pitch(vec3(k.dir.x, 0.0, k.dir.y)).0, 9.0, DT) } else { a.mv.yaw }; let (f, r) = (math::yaw_dir(yaw), math::yaw_right(yaw));
            inp[1] = InputFrame { yaw, mv: vec2(k.dir.x * r.x + k.dir.y * r.z, k.dir.x * f.x + k.dir.y * f.z), jump: k.jump, jump_pressed: k.jump, sprint: true, ..Default::default() }; s.step(&inp); s.events.clear(); }
        if only.is_some() { log += &nav.dump(&s.phys, s.actors[1].mv.pos, 7); log += "\n--- goal\n"; log += &nav.dump(&s.phys, goal, 7) }
        (i, ok, t, tr.stuck, s.actors[1].mv.pos - goal, log)
    }).collect();
    let good = r.iter().filter(|x| x.1).count(); let slow = r.iter().filter(|x| x.1 && x.3 > 2.0).count();
    println!("reached {good}/{} ({:.1}%), {slow} with more than 2 s of trouble, mean time {:.1} s", r.len(), good as f32 / r.len() as f32 * 100.0, r.iter().filter(|x| x.1).map(|x| x.2).sum::<f32>() / good.max(1) as f32);
    for x in r.iter().filter(|x| !x.1 || x.3 > 4.0) { println!("chest {:3} {} ended {:.1} away, stuck {:.0}s at {:.0}{}", x.0, if x.1 { "slow" } else { "FAIL" }, x.4, x.3, s0.chests[x.0].pos, x.5) }
}
