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
        let crown: Vec<&MeshAsset> = (0..3).filter_map(|k| reg().get(&format!("bits/{name}/shell{k}"))).map(|m| reg().asset(m)).collect(); assert!(crown.is_empty() || crown.len() == 3); let high = crown.iter().map(|m| m.max.y).fold(top.max.y, f32::max);
        assert!(high > a.max.y - 0.05 && stump.min.y < -0.3 && stump.max.y < 0.45, "{name}: {} {} {}", high, stump.min.y, stump.max.y); assert_eq!(top.lods.len(), a.lods.len()); assert!(top.lods[0].tris() + crown.iter().map(|m| m.lods[0].tris()).sum::<usize>() + 200 > a.lods[0].tris() - stump.lods[0].tris()) } assert!(n >= 14, "{n}");
}
#[test] fn it_falls_away_from_the_axe_and_lies_down() {
    for m in [OAK, "nature/pine_a", "nature/birch_a", "nature/palm_a", "nature/dead_tree"] { let mut t = set(world(vec![tree(m, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO]); chop(&mut t, 0, 0); assert!(t.s.objects[0].colliders.is_empty(), "{m}: collision goes with the last blow"); let (_, dir) = crack(&t, 0); assert!(dir.z < -0.95, "{m}: {dir}");
        // the crack comes directly before the plain event, so effects can leave the burst out
        let k = t.ev.iter().position(|e| matches!(e, GameEvent::Living(L::TreeCrack { .. }))).unwrap(); assert!(matches!(t.ev[k + 1], GameEvent::ObjectDestroyed { object: 0, .. }));
        let (h, mut last, mut turn, mut ticks) = (t.s.actors[0].health, 0.0, 0.0f32, 0); while t.count(|e| matches!(e, L::TreeDown { .. })) == 0 { t.wait(1); ticks += 1; assert!(ticks < 420, "{m} never lands"); if let Some(f) = t.l.trees.falls.first() { assert!(f.angle >= last - 1e-5); turn = turn.max(f.angle - last); last = f.angle } }
        let Some(GameEvent::Living(L::TreeDown { from, to, crown, speed, surface, leaf, .. })) = t.ev.iter().find(|e| matches!(e, GameEvent::Living(L::TreeDown { .. }))).copied() else { unreachable!() };
        println!("{m}: down after {:.2} s at {:.0} degrees, tip {speed:.1} m/s, fastest step {:.1} degrees, leaf {leaf:?}, crown {crown:.1}", ticks as f32 * DT, last.to_degrees(), turn.to_degrees());
        assert!((1.0..5.0).contains(&(ticks as f32 * DT)) && turn < 0.12 && to.z < from.z && to.y > Y - 0.6 && to.y < Y + 2.5 && speed > 2.0 && surface == Surface::Grass, "{m}: {from} {to} {speed}"); assert_eq!(leaf.is_none(), m == "nature/dead_tree", "{m}"); assert_eq!(t.s.actors[0].health, h);
        // limit: 90, was 80: the crown breaks up over 0.8 to 1.2 s, measured 87, QA yes 24 Dec
        t.wait(90); assert!(t.l.trees.falls.is_empty(), "{m}: gone 1.5 s after it is down"); assert_eq!(t.l.trees.stumps, [0]); for (n, k) in [(t.count(|e| matches!(e, L::TreeFall { .. })), 1), (t.count(|e| matches!(e, L::TreeBreak { .. })), 1), (t.s.objects[0].colliders.len(), 0)] { assert_eq!(n, k, "{m}") } }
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
/// The app empties all meshes after the upload, and only then the match begins.
#[test] fn it_knows_leaves_and_trunk_without_the_vertices() {
    let mut bare = fresh(); for m in &mut bare.meshes { for l in &mut m.lods { *l = MeshData::default() } } let mut seen = vec![];
    for r in [reg(), &bare] { let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO]); t.l.trees = pal_living::trees::Trees::new(&t.s, r); chop(&mut t, 0, 0); t.wait(300);
        let mut v = (0.0, None); for e in &t.ev { match e { GameEvent::Living(L::TreeCrack { radius, .. }) => v.0 = *radius, GameEvent::Living(L::TreeBreak { leaf, .. }) => v.1 = *leaf, _ => {} } } println!("trunk {:.2} m, leaves {:?}", v.0, v.1); assert!(v.0 > 0.2 && v.1.is_some()); seen.push(v) } assert_eq!(seen[0], seen[1]);
}
/// On the ground the crown gives by about a fifth and springs back; then the shells come down, the outer one first, all within 1.5 s.
#[test] fn the_crown_gives_and_goes_from_the_outside_in() {
    let mut t = set(world(vec![tree(OAK, vec3(0.0, 0.0, -1.6))]), &[Vec3::ZERO]); chop(&mut t, 0, 0); let mut n = 0; while t.count(|e| matches!(e, L::TreeDown { .. })) == 0 && n < 400 { t.wait(1); n += 1 }
    let id = |k: usize| reg().get(&format!("bits/{OAK}/shell{k}")).expect("no shell"); let ids = [id(0), id(1), id(2)]; let (mut low, mut back, mut gone, mut size) = (1.0f32, 0.0f32, [0.0f32; 3], vec![]);
    for k in 0..100 { let d = k as f32 * DT; let mut flat = [None; 3]; t.l.draw(&t.s.world.clone(), Vec3::ZERO, 100.0, 0.0, |d| { if let Some(i) = ids.iter().position(|m| *m == d.mesh) { flat[i] = Some(d.flat[1]); assert!(d.matrix(1.0).is_finite()) } });
        if d < 0.4 { low = low.min(flat[0].unwrap()); if low < 0.75 { back = back.max(flat[0].unwrap()) } } for i in 0..3 { if flat[i].is_some() { gone[i] = d } } if k % 9 == 0 { size.push(flat.map(|f| (f.unwrap_or(0.0) * 100.0).round())) } t.wait(1) }
    println!("lowest {low:.2}, back up to {back:.2}, last seen after {gone:.2?} s; every 0.15 s: {size:?}"); assert!((0.66..0.8).contains(&low) && back > 0.8 && back < 0.9 && gone[0] < gone[1] && gone[1] < gone[2] && gone[2] < 1.55);
}
/// The same tree above and below the cut: what stays is as thick as what falls, and as the tree was.
#[test] fn the_stump_is_as_thick_as_the_trunk() {
    // across the wood in a level plane, from the edges that pass through it
    let across = |m: MeshId, y: f32| { let l = &reg().asset(m).lods[0]; let mut v: Vec<Vec3> = vec![]; for t in l.idx.chunks_exact(3) { let q = [0, 1, 2].map(|k| l.verts[t[k] as usize]); if Mat::from_u8(q[0].mat).info().flags & material::M_FOLIAGE != 0 { continue } for k in 0..3 { let (a, b) = (q[k].p(), q[(k + 1) % 3].p()); if (a.y - y) * (b.y - y) < 0.0 { v.push(a.lerp(b, (y - a.y) / (b.y - a.y))) } } } v.iter().flat_map(|a| v.iter().map(move |b| a.distance(*b))).fold(0.0f32, f32::max) };
    for n in ["nature/oak_a", "nature/oak_b", "nature/pine_a", "nature/pine_b", "nature/birch_a", "nature/palm_a"] { let Some(whole) = reg().get(n) else { println!("no {n}"); continue }; let part = |k: &str| reg().id(&format!("bits/{n}/{k}")); let cut = 0.35 - 0.02;
        let (low, stump, over, falls) = (across(whole, 0.1), across(part("stump"), 0.1), across(whole, cut + 0.04), across(part("top"), cut + 0.04)); println!("{n}: 0.1 m above the ground {low:.2} m across, its stump {stump:.2} m; just over the cut {over:.2}, the falling trunk {falls:.2}"); assert!(low > 0.1 && (low - stump).abs() < 0.03 && (over - falls).abs() < 0.03 + over * 0.15, "{n}") }
}
