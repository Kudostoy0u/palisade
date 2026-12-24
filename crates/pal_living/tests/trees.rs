mod common;
use common::*;
use LivingEvent as L;

const OAK: &str = "nature/oak_a";
fn tree(m: &str, p: Vec3) -> WorldObject { let mut o = obj(m, p, 0.4); o.harvest = Some(Harvest { res: Resource::Wood, hp: 60.0, yield_: 30 }); o }
/// Swing at the tree until it is cut through. Ticks it took.
fn chop(t: &mut Set, a: usize, object: u32) -> usize { for k in 0..1200 { if !t.s.objects[object as usize].alive { return k } let mut i = t.idle(); let d = t.s.world.objects[object as usize].pos + Vec3::Y * 1.2 - t.s.actors[a].mv.eye(); i[a].yaw = (-d.x).atan2(-d.z); i[a].pitch = d.y.atan2(d.xz().length()); i[a].fire = true; i[a].fire_pressed = k == 0; t.tick(&i) } panic!("never cut through") }
fn crack(t: &Set, o: u32) -> (Vec3, Vec3) { t.ev.iter().find_map(|e| match e { GameEvent::Living(L::TreeCrack { object, pos, dir, .. }) if *object == o => Some((*pos, *dir)), _ => None }).expect("no crack") }

#[test] fn every_tree_on_the_list_can_fall() {
    let mut n = 0; for (name, id) in reg().names_with("nature/") { if !["oak", "maple", "pine", "birch", "palm", "dead_tree"].iter().any(|k| name["nature/".len()..].starts_with(k)) { continue } n += 1; let a = reg().asset(id); let (top, stump) = (reg().asset(reg().id(&format!("bits/{name}/top"))), reg().asset(reg().id(&format!("bits/{name}/stump"))));
        assert!(top.max.y > a.max.y - 0.05 && stump.min.y < -0.3 && stump.max.y < 0.45, "{name}: {} {} {}", top.max.y, stump.min.y, stump.max.y); assert_eq!(top.lods.len(), a.lods.len()); assert!(top.lods[0].tris() + 200 > a.lods[0].tris() - stump.lods[0].tris()) } assert!(n >= 14, "{n}");
}
#[test] fn it_falls_away_from_the_axe_and_lies_down() {
    for m in [OAK, "nature/pine_a", "nature/birch_a", "nature/palm_a", "nature/dead_tree"] { let mut t = set(world(vec![tree(m, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO]); chop(&mut t, 0, 0); assert!(t.s.objects[0].colliders.is_empty(), "{m}: collision goes with the last blow"); let (_, dir) = crack(&t, 0); assert!(dir.z < -0.95, "{m}: {dir}");
        // the crack comes directly before the plain event, so effects can leave the burst out
        let k = t.ev.iter().position(|e| matches!(e, GameEvent::Living(L::TreeCrack { .. }))).unwrap(); assert!(matches!(t.ev[k + 1], GameEvent::ObjectDestroyed { object: 0, .. }));
        let (h, mut last, mut turn, mut ticks) = (t.s.actors[0].health, 0.0, 0.0f32, 0); while t.count(|e| matches!(e, L::TreeDown { .. })) == 0 { t.wait(1); ticks += 1; assert!(ticks < 420, "{m} never lands"); if let Some(f) = t.l.trees.falls.first() { assert!(f.angle >= last - 1e-5); turn = turn.max(f.angle - last); last = f.angle } }
        let Some(GameEvent::Living(L::TreeDown { from, to, crown, speed, surface, leaf, .. })) = t.ev.iter().find(|e| matches!(e, GameEvent::Living(L::TreeDown { .. }))).copied() else { unreachable!() };
        println!("{m}: down after {:.2} s at {:.0} degrees, tip {speed:.1} m/s, fastest step {:.1} degrees, leaf {leaf:?}, crown {crown:.1}", ticks as f32 * DT, last.to_degrees(), turn.to_degrees());
        assert!((1.0..5.0).contains(&(ticks as f32 * DT)) && turn < 0.12 && to.z < from.z && to.y > Y - 0.6 && to.y < Y + 2.5 && speed > 2.0 && surface == Surface::Grass, "{m}: {from} {to} {speed}"); assert_eq!(leaf.is_none(), m == "nature/dead_tree", "{m}"); assert_eq!(t.s.actors[0].health, h);
        t.wait(80); assert!(t.l.trees.falls.is_empty(), "{m}: gone 1.3 s after it is down"); assert_eq!(t.l.trees.stumps, [0]); for (n, k) in [(t.count(|e| matches!(e, L::TreeFall { .. })), 1), (t.count(|e| matches!(e, L::TreeBreak { .. })), 1), (t.s.objects[0].colliders.len(), 0)] { assert_eq!(n, k, "{m}") } }
}
#[test] fn the_wood_comes_with_the_last_blow() { let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO]); chop(&mut t, 0, 0); let m = t.s.actors[0].res; assert!(m[0] > 0); t.wait(300); assert_eq!(t.s.actors[0].res, m) }
#[test] fn switched_off_nothing_falls() { let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO]); t.l.fell = false; chop(&mut t, 0, 0); t.wait(200); assert!(t.l.trees.stumps.is_empty() && t.l.trees.falls.is_empty()); assert_eq!(t.count(|e| matches!(e, L::TreeCrack { .. } | L::TreeFall { .. } | L::TreeDown { .. } | L::TreeBreak { .. })), 0); let mut n = 0; t.l.draw(&t.s.world, Vec3::ZERO, 170.0, 1.0, |_| n += 1); assert_eq!(n, 0) }
#[test] fn a_stump_stops_nobody() { let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO]); chop(&mut t, 0, 0); t.wait(60); t.run(120, |_, _, i| { i[0].mv = vec2(0.0, 1.0); i[0].yaw = 0.0 }); assert!(t.pos(0).z < -5.0 && t.pos(0).x.abs() < 0.05, "{}", t.pos(0)); assert!(t.s.phys.raycast(vec3(0.0, Y + 0.1, 0.0), Vec3::NEG_Z, 5.0, |_| false).is_none()) }
#[test] fn it_turns_aside_for_people() {
    // somebody stands exactly where it would come down
    let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO, vec3(0.0, 0.0, -7.0)]); chop(&mut t, 0, 0); let (pos, dir) = crack(&t, 0); let d = t.pos(1) - pos; let side = vec3(-dir.z, 0.0, dir.x); assert!(d.dot(side).abs() > 1.2 || d.dot(dir) < 0.0, "it falls on them: {dir}"); let (h, p) = (t.s.actors[1].health, t.pos(1)); t.wait(400); assert_eq!(t.s.actors[1].health, h); assert!(t.pos(1).distance(p) < 1e-3);
    // people all around: it still falls, and hurts nobody
    let mut spots = vec![Vec3::ZERO]; spots.extend((0..12).map(|k| { let a = k as f32 * 0.5236; vec3(a.sin() * 5.0, 0.0, -1.6 - a.cos() * 5.0) }).filter(|p| p.z < -1.0)); let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -1.6))]), &spots); chop(&mut t, 0, 0); let h: Vec<f32> = t.s.actors.iter().map(|a| a.health).collect(); t.wait(400); assert_eq!(t.count(|e| matches!(e, L::TreeDown { .. })), 1); assert_eq!(h, t.s.actors.iter().map(|a| a.health).collect::<Vec<_>>());
}
#[test] fn it_leans_on_a_wall() {
    let w: Vec<WorldObject> = std::iter::once(tree(OAK, vec3(0.0, 0.0, -1.6))).chain((-6..=6).map(|k| obj("kit/suburb/wall", vec3(k as f32 * 5.0, 0.0, -5.0), 0.0))).collect(); let mut t = set(world(w), &[Vec3::ZERO]); chop(&mut t, 0, 0); t.wait(300); let Some(GameEvent::Living(L::TreeDown { to, .. })) = t.ev.iter().find(|e| matches!(e, GameEvent::Living(L::TreeDown { .. }))).copied() else { panic!() }; println!("rests with its tip at {to}"); assert!(to.y > Y + 2.0, "it went through the wall: {to}");
}
#[test] fn a_blast_throws_it_away_from_itself() {
    let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -9.0))]), &[Vec3::ZERO]); let half = Vec3::ONE; t.s.events.push(GameEvent::Explosion { pos: vec3(3.0, Y, -9.0), radius: 5.0 }); t.s.events.push(GameEvent::ObjectDestroyed { object: 0, pos: vec3(0.0, Y + 2.0, -9.0), half, surface: Surface::Wood }); let i = t.idle(); t.l.before(&mut t.s, &i); t.s.used.clear(); t.l.after(&mut t.s); t.ev.append(&mut t.s.events); let (_, dir) = crack(&t, 0); assert!(dir.x < -0.95, "{dir}");
}
#[test] fn bots_hear_it_land() { let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO]); chop(&mut t, 0, 0); let mut far = 0.0f32; for _ in 0..300 { t.wait(1); t.l.noises(|who, _, r| { assert_eq!(who, 0); far = far.max(r) }) } assert!((20.0..=46.0).contains(&far), "{far}") }
#[test] fn a_whole_wood_at_once_is_the_same_twice() {
    let go = || { let w: Vec<WorldObject> = (0..90).map(|k| tree(["nature/oak_a", "nature/pine_b", "nature/birch_b", "nature/maple_a"][k % 4], vec3((k % 10) as f32 * 4.0 - 18.0, 0.0, -4.0 - (k / 10) as f32 * 4.0))).collect(); let mut t = set(world(w), &[Vec3::ZERO, vec3(3.0, 0.0, 2.0)]); let mut h = 0u64; let mut worst = 0.0f32;
        for k in 0..900u32 { if k < 90 { let o = &t.s.world.objects[k as usize]; let pos = o.pos + Vec3::Y * 2.0; t.s.events.push(GameEvent::ObjectDestroyed { object: k, pos, half: Vec3::ONE, surface: Surface::Wood }) } let i = t.idle(); t.l.before(&mut t.s, &i); t.s.step(&i); let c = std::time::Instant::now(); t.l.after(&mut t.s); worst = worst.max(c.elapsed().as_secs_f32() * 1e3); t.ev.append(&mut t.s.events); assert!(t.l.trees.falls.len() <= 48); h = h.rotate_left(5) ^ t.l.hash() } (h, t.l.trees.stumps.len(), worst) };
    let (a, b) = (go(), go()); println!("90 trees in 90 ticks: worst step {:.3} ms", a.2.min(b.2)); assert_eq!((a.0, a.1), (b.0, b.1)); assert_eq!(a.1, 90);
}
