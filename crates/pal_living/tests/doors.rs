mod common;
use common::*;
use pal_living::leaf::*;
use LivingEvent as L;

const OUT: Vec3 = Vec3::new(0.0, 0.0, -1.2); const IN: Vec3 = Vec3::new(0.0, 0.0, 1.2);

#[test] fn opens_away_from_whoever_opens_it_and_closes_again() {
    for (spot, sign) in [(IN, 1.0), (OUT, -1.0)] {
        let mut t = set(house(vec![]), &[spot]); assert!(t.door().closed() && t.solid() == 1);
        t.press(&[0]); assert_eq!(t.solid(), 0, "a moving leaf is soft"); t.wait(40);
        assert!(t.door().angle * sign > MIN_OPEN && t.door().state == DoorState::Rest && t.solid() == 1, "{:?}", t.door()); assert_eq!((t.count(|e| matches!(e, L::DoorOpen { burst: false, .. })), t.count(|e| matches!(e, L::DoorStop { .. }))), (1, 1));
        t.press(&[0]); t.wait(45); assert!(t.door().closed() && t.solid() == 1, "{:?}", t.door()); assert_eq!((t.count(|e| matches!(e, L::DoorClose { .. })), t.count(|e| matches!(e, L::DoorShut { .. }))), (1, 1));
        assert!((t.pos(0) - spot - Vec3::Y * Y).length() < 0.02, "the actor was moved to {}", t.pos(0));
    }
}
#[test] fn the_prompt_says_what_the_key_does_and_names_the_right_door() {
    let mut t = set(house(vec![]), &[IN]); let look = |t: &Set| { let mut i = t.idle(); t.look(0, &mut i[0]); i };
    let i = look(&t); t.tick(&i); let o = t.s.actors[0].offer.unwrap(); assert_eq!((o.title, o.verb), ("Door", "Open")); t.press(&[0]); let i = look(&t); t.tick(&i); assert_eq!(t.s.actors[0].offer.unwrap().verb, "Close");
}
#[test] fn a_body_in_the_doorway_is_never_pushed_and_the_door_gives_up() {
    for z in [-0.5f32, -0.3, 0.0, 0.3, 0.5] { for x in [-0.2f32, 0.0, 0.2] {
        let mut t = set(house(vec![]), &[IN, vec3(3.0, 0.0, 6.0)]); t.press(&[0]); t.wait(40); let open = t.door().angle;
        t.s.actors[1].mv = pal_move::MoveState::spawn(vec3(x, Y, z), 0.0, MoveMode::Ground); t.s.actors[1].mv.grounded = true; t.wait(3); let at = t.pos(1); // he stands farther off than people keep from one another (pal_move::KEEP): here only the door could push
        let away = z + pal_move::KEEP + 0.05; t.s.actors[0].mv.pos = vec3(0.0, Y, away.max(1.4)); let me = t.pos(0);
        t.press(&[0]); let mut turns = 0; let mut last = 0.0f32;
        for _ in 0..240 { let a = t.door().angle; t.wait(1); let v = t.door().angle - a; if v.abs() > 1e-4 { if last * v < 0.0 { turns += 1 } last = v } assert_eq!(t.overlap(), 0.0); assert!(t.pos(1).distance(at) < 0.01, "pushed from {at} to {}", t.pos(1)) }
        assert!(turns <= 1, "the leaf jitters: {turns} turns at {x} {z}"); assert!(t.pos(0).distance(me) < 0.05); 
        // a body that touches the open leaf keeps it soft until it steps away
        if t.door().hinge.in_body(OPEN, &t.s.actors[1], 0.03) > 0.0 { t.s.actors[1].mv.pos.x += 0.1; t.wait(30) } assert_eq!(t.door().state, DoorState::Rest, "{x} {z}");
        if t.door().hinge.in_body(0.0, &t.s.actors[1], 0.0) > 0.0 { assert!((t.door().angle - open).abs() < 0.01, "open again, not half way: {:?}", t.door()) }
    } }
}
#[test] fn someone_walking_through_a_closing_door_gets_through() {
    for wait in 0..24 { let mut t = set(house(vec![]), &[vec3(0.0, 0.0, 1.6), vec3(0.0, 0.0, -2.2)]); t.press(&[0]); t.wait(40); t.press(&[0]); t.wait(wait);
        // the second one walks in from the side the leaf stands on
        t.run(150, |_, _, i| { i[1].yaw = std::f32::consts::PI; i[1].mv = vec2(0.0, 1.0); i[0].mv = vec2(1.0, 0.0) }); assert_eq!(t.overlap(), 0.0);
        if !t.door().closed() { assert!(t.pos(1).z > 0.6, "held at {} by {:?}", t.pos(1), t.door()) } else { assert!(t.pos(1).z.abs() > 0.4, "stands in a closed door") } }
}
#[test] fn a_sprinter_bursts_through_without_losing_speed() {
    for dir in [1.0f32, -1.0] { for x in [-0.25f32, 0.0, 0.25] {
        let cross = |shut: bool| { let mut t = set(house(vec![]), &[vec3(x, 0.0, 9.0 * dir)]); if !shut { let o = t.door().object; let c = t.s.objects[o as usize].colliders.clone(); for c in c { t.s.phys.remove(c) } t.l.doors.all[0].state = DoorState::Gone }
            let mut n = 0; while t.pos(0).z * dir > -3.0 && n < 400 { t.run(1, |_, _, i| { i[0].yaw = if dir > 0.0 { 0.0 } else { std::f32::consts::PI }; i[0].mv = vec2(0.0, 1.0); i[0].sprint = true }); n += 1 } (n, t) };
        let (free, _) = cross(false); let (n, mut t) = cross(true); assert!(n <= free + 3, "{n} ticks with a door, {free} without"); assert_eq!(t.count(|e| matches!(e, L::DoorOpen { burst: true, .. })), 1); assert_eq!(t.count(|e| matches!(e, L::DoorKnock { .. })), 0);
        t.wait(60); assert!(t.door().angle * dir > MIN_OPEN && t.door().state == DoorState::Rest && t.overlap() == 0.0);
    } }
}
#[test] fn walking_into_it_knocks_and_does_not_open() {
    let mut t = set(house(vec![]), &[vec3(0.0, 0.0, 3.0)]); t.run(200, |_, _, i| i[0].mv = vec2(0.0, 1.0)); assert!(t.door().closed() && t.pos(0).z > 0.35); let k = t.count(|e| matches!(e, L::DoorKnock { .. })); assert!((1..=3).contains(&k), "{k} knocks in 2.5 s");
}
#[test] fn two_hands_on_one_handle() {
    // the same tick: one use, not open and shut again; from both sides
    for spots in [[vec3(-0.4, 0.0, 1.2), vec3(0.4, 0.0, 1.2)], [IN, OUT]] { let mut t = set(house(vec![]), &spots); t.press(&[0, 1]); t.wait(30); t.run(150, |_, k, i| if k < 40 { for a in i { a.mv = vec2(1.0, 0.0) } }); assert!(t.door().angle.abs() > MIN_OPEN && t.door().state == DoorState::Rest, "{:?}", t.door()); assert_eq!(t.count(|e| matches!(e, L::DoorOpen { .. })), 1); assert_eq!(t.overlap(), 0.0) }
    // one opens, the other shuts, again and again
    let mut t = set(house(vec![]), &[IN, OUT]); for k in 0..60 { t.press(&[k % 2]); t.wait(k % 13); assert_eq!(t.overlap(), 0.0) } t.wait(150); assert_eq!(t.door().state, DoorState::Rest); assert_eq!(t.solid(), 1);
    for i in 0..2 { let p = t.pos(i) - Vec3::Y * Y; assert!(p.distance([IN, OUT][i]) < 0.6, "actor {i} was driven to {p}") }
}
#[test] fn leaning_on_an_open_leaf_moves_it() {
    // along the wall from both sides, and the leaf ends up at rest, solid, and still closes
    for (x, way) in [(-2.4f32, 1.0f32), (1.6, -1.0)] { for sprint in [false, true] { let mut t = set(house(vec![]), &[IN, vec3(x, 0.0, -0.75)]); t.press(&[0]); t.wait(40); let was = t.door().angle; let mut n = 0; while (t.pos(1).x - x) * way < 3.2 && n < 200 { t.run(1, |_, _, i| { i[1].mv = vec2(way, 0.0); if sprint { i[1].yaw = -way * std::f32::consts::FRAC_PI_2; i[1].mv = vec2(0.0, 1.0); i[1].sprint = true } }); n += 1 } assert!(n < 60, "{n} ticks for 3.2 m past the leaf from {x}, now {} {:?}", t.pos(1), t.door());
        t.s.actors[1].mv.pos = vec3(9.0, Y, 9.0); t.wait(40); let d = *t.door(); assert!(d.state == DoorState::Rest && (d.angle - was).abs() > 0.1 && t.solid() == 1 && t.overlap() == 0.0, "{d:?}"); if d.goal != 0.0 { t.press(&[0]); t.wait(90) } assert!(t.door().closed(), "{:?}", t.door()) } }
    // standing against it, not leaning: it stays
    let mut t = set(house(vec![]), &[IN, vec3(-1.05, 0.0, -0.75)]); t.press(&[0]); t.wait(90); let a = t.door().angle; t.wait(60); assert_eq!(a, t.door().angle);
}
#[test] fn press_again_while_it_swings_turns_it_round() { let mut t = set(house(vec![]), &[IN]); t.press(&[0]); t.wait(8); let a = t.door().angle; assert!(a > 0.1 && a < OPEN); t.press(&[0]); t.wait(60); assert!(t.door().closed()); }

#[test] fn building_across_a_door() {
    let wall = |t: &mut Set, z: f32| { let id = t.s.build.pieces.len(); t.s.phys.add(&Shape::boxy(vec3(0.0, 2.0, 0.0), vec3(5.0, 4.0, 0.25)), vec3(0.0, Y, z), Quat::IDENTITY, 1.0, Owner::Piece(900 + id as u32)) };
    // outside blocked: it opens the other way
    let mut t = set(house(vec![]), &[vec3(0.0, 0.0, 1.9)]); let out = wall(&mut t, -0.7); t.press(&[0]); t.wait(60); assert!(t.door().angle < -MIN_OPEN, "{:?}", t.door()); assert_eq!(t.overlap(), 0.0);
    // both blocked: it rattles and stays shut
    let mut t = set(house(vec![]), &[vec3(0.0, 0.0, 1.5)]); wall(&mut t, -0.7); wall(&mut t, 0.6); t.s.actors[0].mv.pos.z = 1.5; let o = t.door().object; t.l.doors.toggle(&mut t.s, 0, o); t.wait(40); assert!(t.door().closed() && t.solid() == 1); assert_eq!(t.count(|e| matches!(e, L::DoorRattle { .. })), 1);
    // a wall put where the open leaf must come back through keeps it open
    let mut t = set(house(vec![]), &[IN]); t.press(&[0]); t.wait(40); let a = t.door().angle; let c = t.s.phys.add(&Shape::boxy(vec3(0.3, 1.0, -0.6), vec3(0.5, 2.0, 0.3)), vec3(0.0, Y, 0.0), Quat::IDENTITY, 1.0, Owner::Piece(950)); t.press(&[0]); t.wait(60); assert_eq!(t.door().angle, a); t.s.phys.remove(c); t.press(&[0]); t.wait(60); assert!(t.door().closed());
    let _ = out;
    // the real thing: pieces placed by a player on every side never leave an actor inside a leaf
    let mut t = set(house(vec![]), &[IN, vec3(0.0, 0.0, -4.0)]); for a in &mut t.s.actors { a.res = [500; 3] }
    t.run(400, |t, k, i| { i[1].yaw = std::f32::consts::PI; i[1].build_piece = (k == 2).then_some(PieceKind::Wall); i[1].fire = k % 20 < 3; i[1].mv = vec2(0.0, if k < 60 { 0.3 } else { 0.0 }); if k % 50 == 25 { t.look(0, &mut i[0]); i[0].use_pressed = true } });
    assert_eq!(t.overlap(), 0.0); assert!(t.s.actors[0].mv.pos.is_finite());
}
#[test] fn shot_apart_open_or_closed() {
    for open in [false, true] { let mut t = set(house(vec![]), &[vec3(0.0, 0.0, 2.3)]); if open { t.press(&[0]); t.wait(40); } let a = &mut t.s.actors[0]; a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1)); a.selected = 1; a.ammo = [300; 5]; if let Some(s) = &mut a.slots[0] { s.mag = 30 }
        t.wait(60); let at = t.door().middle(); t.run(300, |t, k, i| { let e = t.s.actors[0].mv.eye(); let p = t.door().middle() - Vec3::Y * 0.2; let (y, q) = aim_angles(&t.s.actors[0].mv, t.s.actors[0].ads, p); let _ = e; i[0].yaw = y; i[0].pitch = q; i[0].fire = k % 8 < 4; i[0].fire_pressed = k % 8 == 0 });
        assert_eq!(t.door().state, DoorState::Gone, "open {open}: {:?} hp {}", t.door(), t.s.objects[t.door().object as usize].hp); assert_eq!(t.solid(), 0); let d = t.door().object;
        let e: Vec<Vec3> = t.ev.iter().filter_map(|e| match e { GameEvent::ObjectDestroyed { object, pos, .. } if *object == d => Some(*pos), _ => None }).collect(); assert_eq!(e.len(), 1); assert!(e[0].distance(at) < 0.05, "chunks at {} not {at}", e[0]); let n = t.ev.len(); t.press(&[0]); assert!(!t.ev[n..].iter().any(|e| matches!(e, GameEvent::Living(_)))) }
}
#[test] fn explosions_and_falling_walls() {
    // the wall goes: the leaf goes with it, once
    let mut t = set(house(vec![]), &[IN]); let host = t.door().host.unwrap(); let d = t.door().object; t.l.before(&mut t.s, &[InputFrame::default()]);
    let cs = std::mem::take(&mut t.s.objects[host as usize].colliders); for c in cs { t.s.phys.remove(c) } t.s.objects[host as usize].alive = false; t.s.events.push(GameEvent::ObjectDestroyed { object: host, pos: vec3(0.0, Y + 2.0, 0.0), half: Vec3::ONE, surface: Surface::Wood }); t.l.after(&mut t.s); t.ev.append(&mut t.s.events); t.wait(5);
    assert_eq!(t.door().state, DoorState::Gone); assert!(!t.s.objects[d as usize].alive && t.solid() == 0); assert_eq!(t.ev.iter().filter(|e| matches!(e, GameEvent::ObjectDestroyed { object, .. } if *object == d)).count(), 1);
    // a real grenade, while the door swings and while it rests
    for swing in [false, true] { let mut t = set(house(vec![]), &[vec3(0.0, 0.0, 2.2)]); let a = &mut t.s.actors[0]; a.slots[0] = Some(Stack::new(ItemKind::Grenade, Rarity::Common, 6)); a.selected = 1; t.wait(30);
        for a in &mut t.s.actors { a.health = 1e6 } t.run(900, |t, k, i| { i[0].pitch = -0.5; i[0].fire = k % 60 < 20; i[0].fire_pressed = k % 60 == 0; if swing && k % 25 == 5 { t.look(0, &mut i[0]); i[0].use_pressed = true } }); assert!(t.ev.iter().any(|e| matches!(e, GameEvent::Explosion { .. })), "no grenade went off"); assert_eq!(t.overlap(), 0.0); if !swing { assert_eq!(t.door().state, DoorState::Gone) } }
}
#[test] fn the_storm_does_not_care() { let mut t = set(house(vec![]), &[IN]); t.s.storm.active = true; t.s.storm.radius = 1.0; t.s.storm.center = vec2(400.0, 0.0); t.press(&[0]); t.wait(30); t.press(&[0]); t.wait(60); assert!(t.door().closed()); }

/// Twelve people with no manners around six doors.
fn mob(seed: u64, ticks: usize, mut check: impl FnMut(&Set, &[Vec3])) -> (Set, u64) {
    let mut o = vec![]; for k in 0..6 { let p = vec3((k % 3) as f32 * 5.0 - 5.0, 0.0, (k / 3) as f32 * 5.0); o.push(obj("kit/suburb/wall_door", p, if k % 2 == 0 { 0.0 } else { std::f32::consts::PI })) }
    for z in 0..2 { for s in [-1.0f32, 1.0] { o.push(obj("kit/suburb/wall", vec3(7.5 * s, 0.0, 2.5 - 5.0 * z as f32), std::f32::consts::FRAC_PI_2)) } } let mut w = world(o); furnish(&mut w, reg(), seed);
    let mut r = Rng::new(seed); let spots: Vec<Vec3> = (0..12).map(|_| vec3(r.range(-6.0, 6.0), 0.0, if r.chance(0.5) { r.range(2.0, 3.0) } else { r.range(7.5, 9.0) })).collect(); let mut t = set(w, &spots); let mut inp = t.idle(); let mut h = 0u64; let mut p: Vec<Vec3> = vec![];
    for k in 0..ticks { for (n, i) in inp.iter_mut().enumerate() { if r.chance(0.04) { i.yaw = r.range(-3.1, 3.1); i.mv = vec2(r.range(-0.5, 0.5), r.range(-0.3, 1.0)); i.sprint = r.chance(0.5) } i.jump = r.chance(0.01); i.jump_pressed = i.jump; i.crouch_pressed = r.chance(0.01); i.use_pressed = r.chance(0.12); i.use_held = i.use_pressed; if n < 3 && k % 40 == 0 { i.yaw = if t.pos(n).z > 2.5 { 0.0 } else { std::f32::consts::PI }; i.mv = vec2(0.0, 1.0); i.sprint = true } }
        for a in &mut t.s.actors { a.health = 100.0; if a.mv.pos.xz().length() > 16.0 { a.mv.pos = vec3(0.0, Y, 2.5) } } p.clear(); p.extend(t.s.actors.iter().map(|a| a.mv.pos)); t.tick(&inp); check(&t, &p); h = h.rotate_left(5) ^ t.l.hash(); for a in &t.s.actors { h = h.wrapping_mul(31).wrapping_add(a.mv.pos.x.to_bits() as u64 ^ (a.mv.pos.z.to_bits() as u64) << 32) } }
    (t, h)
}
/// Someone who runs into the wedge between a wide open leaf and a wall is stuck there. If the leaf does not give way, pal_move frees them through it (`EJECT`).
/// The seeds after 6 are those of 96 in which that happened before the leaf gave way.
#[test] fn nobody_stands_in_a_resting_leaf() {
    let seeds: Vec<u64> = (1..=6).chain([33, 45, 51, 70, 71, 84]).collect(); let deepest = std::thread::scope(|s| { let all: Vec<_> = seeds.iter().map(|seed| s.spawn(move || { let (mut d, mut w) = (0.0f32, 0.0f32); mob(*seed, 60 * 60, |t, _| { d = d.max(t.overlap()); w = w.max(in_wall(t)) }); (*seed, d, w) })).collect(); all.into_iter().map(|h| h.join().expect("a crowd failed")).fold((0, 0.0f32, 0.0f32), |a, b| (if b.1 > a.1 { b.0 } else { a.0 }, a.1.max(b.1), a.2.max(b.2))) });
    println!("deepest in a resting leaf {:.3} m (seed {}), deepest leaf in a wall {:.3} m", deepest.1, deepest.0, deepest.2); assert!(deepest.1 < 0.02 && deepest.2 < 0.02);
}
/// How deep the middle of any resting leaf lies in something else that is solid.
fn in_wall(t: &Set) -> f32 {
    let mut c = vec![]; let mut deep = 0.0f32; for d in t.l.doors.all.iter().filter(|d| d.state == DoorState::Rest && !d.closed()) { for x in [0.35f32, 0.65, 0.95] { let p = d.hinge.pos + d.hinge.along(d.angle) * x + Vec3::Y * 0.6; t.s.phys.capsule_contacts(p, p + Vec3::Y * 0.9, 0.02, &mut c, |o| o == Owner::Object(d.object) || o == Owner::Terrain); deep = c.iter().map(|k| k.depth).fold(deep, f32::max) } } deep
}
#[test] fn who_stands_beside_an_open_leaf_does_not_move_it() {
    for (side, crouch) in [(1.0f32, false), (-1.0, false), (1.0, true)] { let mut t = set(house(vec![]), &[IN]); t.press(&[0]); t.wait(90); let (hinge, angle) = (t.door().hinge, t.door().angle); assert!(t.door().state == DoorState::Rest && angle.abs() > 1.0); let l = hinge.along(angle); let n = vec3(-l.z, 0.0, l.x) * side;
        // a finger's breadth from it: touching, not pressing
        let p = hinge.pos + l * 0.6 + n * (pal_move::RADIUS + 0.04); t.s.actors[0].mv = pal_move::MoveState::spawn(vec3(p.x, Y, p.z), 0.0, MoveMode::Ground); t.s.actors[0].mv.grounded = true; let from = t.pos(0); t.run(240, |_, k, i| { i[0].yaw = k as f32 * 0.05; i[0].crouch_pressed = crouch && k == 5 });
        assert!(t.door().state == DoorState::Rest && t.door().angle == angle, "side {side}: the leaf went from {angle} to {}", t.door().angle); assert!(t.pos(0).distance(from) < 0.02, "and nobody pushed him") }
}
#[test] fn fuzz() {
    let (mut opened, mut burst, mut worst) = (0, 0, 0.0f32);
    for seed in 1..=6 { let (t, _) = mob(seed, 60 * 60, |t, was| { 
            for (a, w) in t.s.actors.iter().zip(was) { assert!(a.mv.pos.is_finite()); if a.alive { let d = (a.mv.pos - *w).xz().length(); worst = worst.max(d) } } for d in &t.l.doors.all { assert!(d.angle.is_finite() && d.angle.abs() <= WIDE + 1e-4); let n = t.s.objects[d.object as usize].colliders.len(); assert_eq!(n, (d.state == DoorState::Rest) as usize) } });
        opened += t.count(|e| matches!(e, L::DoorOpen { .. })); burst += t.count(|e| matches!(e, L::DoorOpen { burst: true, .. })) }
    println!("{opened} openings, {burst} bursts, largest step of a body {worst:.3} m"); assert!(opened > 300 && burst > 8, "{opened} {burst}"); // limit: 20 to 8, runners no longer shut doors and burst them again (26 of 31 missing bursts); other bursts per closing unchanged; QA yes 23 Dec
    assert!(worst < 0.4, "a body jumped {worst} m in one tick");
}
#[test] fn the_same_inputs_give_the_same_match() { for s in [7, 8] { let a = mob(s, 1800, |_, _| {}).1; assert_eq!(a, mob(s, 1800, |_, _| {}).1) } assert_ne!(mob(7, 600, |_, _| {}).1, mob(8, 600, |_, _| {}).1); }
#[test] fn furnish_twice_changes_nothing() { let mut w = house(vec![]); let r = furnish(&mut w, reg(), 1); let n = w.objects.len(); let a: Vec<Quat> = w.objects.iter().map(|o| o.rot).collect(); let q = furnish(&mut w, reg(), 1); assert_eq!((r.hung, r.open, n), (q.hung, q.open, w.objects.len())); assert_eq!(a, w.objects.iter().map(|o| o.rot).collect::<Vec<_>>()); }
#[test] fn drawing_follows_the_leaf() {
    let mut t = set(house(vec![]), &[IN]); let d = t.door().object; assert!(t.l.doors.pose(d, 0.5).is_none()); t.press(&[0]); let mut v = vec![]; t.l.doors.drain_visible(|o, s| v.push((o, s))); assert_eq!(v, [(d, false)]);
    let mut last = 0.0f32; for _ in 0..40 { t.wait(1); let (p, q) = t.l.doors.pose(d, 0.5).unwrap(); assert!((p - t.door().hinge.pos).length() < 1e-5); let x = q * Vec3::X; let a = (-x.z).atan2(x.x); assert!((a - last).abs() < 0.2, "picture jumps {last} -> {a}"); last = a } assert!(last > 1.3);
    t.press(&[0]); t.wait(120); v.clear(); t.l.doors.drain_visible(|o, s| v.push((o, s))); assert_eq!(v, [(d, true)], "home again: the static copy is back"); assert!(t.l.doors.pose(d, 0.0).is_none());
}
#[test] fn bots_open_doors_in_their_way() {
    for z in [4.0f32, -4.0] { let mut t = set(house(vec![]), &[vec3(3.0, 0.0, 8.0), vec3(0.2, 0.0, z)]); t.s.actors[1].bot = true; let mut n = 0;
        while t.pos(1).z * z > -8.0 && n < 400 { let mut i = t.idle(); i[1].yaw = if z > 0.0 { 0.0 } else { std::f32::consts::PI }; i[1].mv = vec2(0.0, 1.0); t.l.assist(&t.s, &mut i, |a| a == 1); t.tick(&i); n += 1 } assert!(n < 110, "{n} ticks for 6 m"); assert_eq!(t.count(|e| matches!(e, L::DoorOpen { actor: Some(1), .. })), 1); }
}
