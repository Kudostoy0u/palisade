mod common;
use common::*;
use pal_living::movers::*;
use LivingEvent as L;
use std::f32::consts::PI;

/// Stand-ins: a tractor on its rounds, a wall that turns about its left edge.
static DRIVE: [Spec; 1] = [Spec { keep: None, mesh: "clutter/tractor", what: MoverKind::Harvester, way: Way::Ring { centre: Vec2::ZERO, radii: Vec2::new(20.0, 14.0), turn: 1.0 }, speed: 1.15, ahead: 6.0, start: Start::Always, parts: &[] }];
static GATE: [Spec; 1] = [Spec { keep: None, mesh: "kit/suburb/wall", what: MoverKind::Drum, way: Way::Hinge { pivot: Vec3::new(-2.5, 0.0, 0.0), axis: Vec3::Y, stops: &[0.0, 1.5] }, speed: 0.2, ahead: 0.0, start: Start::Use { at: Vec3::new(-3.2, 1.2, 0.8), title: "Gate", verb: "Turn" }, parts: &[] }];
fn with(objects: Vec<WorldObject>, list: &[Spec], spots: &[Vec3]) -> Set { let mut w = world(objects); for o in &mut w.objects { o.harvest = None } let mut t = set(w, spots); t.l.movers = Movers::new(&t.s, reg(), list); t }
fn drive(spots: &[Vec3], more: Vec<WorldObject>) -> Set { let mut o = vec![obj("clutter/tractor", vec3(20.0, 0.0, 0.0), 0.0)]; o.extend(more); with(o, &DRIVE, spots) }
/// Deepest overlap of any body with the colliders of object 0, standing on it not counted.
fn overlap(t: &Set) -> f32 { let mut c = vec![]; let r = pal_move::RADIUS; let mut d = 0.0f32; for a in t.s.actors.iter().filter(|a| a.alive) { t.s.phys.capsule_contacts(a.mv.pos + Vec3::Y * r, a.mv.pos + Vec3::Y * (a.mv.height() - r), r, &mut c, |o| o != Owner::Object(0)); for k in &c { if k.nrm.y < 0.7 { d = d.max(k.depth) } } } d }

#[test] fn it_drives_round_and_comes_back() {
    let mut t = drive(&[vec3(0.0, 0.0, 0.0)], vec![]); let from = t.l.movers.all[0].now; assert!(from.pos.distance(vec3(20.0, Y, 0.0)) < 0.3, "{from:?}"); let (mut way, mut last, mut turn, mut back) = (0.0, from, 0.0f32, None);
    for k in 0..7200 { t.wait(1); let n = t.l.movers.all[0].now; let d = n.pos - last.pos; way += d.length(); turn = turn.max(n.rot.angle_between(last.rot)); if d.length() > 1e-4 { assert!((n.rot * Vec3::NEG_Z).dot(d.normalize()) > 0.98, "it goes where it looks") } last = n; if k > 1200 && back.is_none() && n.pos.distance(from.pos) < 0.05 { back = Some(way) } }
    println!("a round of {back:?} m, sharpest turn {:.3} degrees a tick", turn.to_degrees()); assert!((104.0..112.0).contains(&back.expect("never came back"))); assert!(turn < 0.01); assert_eq!(t.count(|e| matches!(e, L::MoverStart { .. })), 1); assert_eq!(t.count(|e| matches!(e, L::MoverHold { .. })), 0); t.l.movers.sounds(|x| assert!(!x.held && x.share > 0.99 && (x.vel.length() - 1.15).abs() < 0.1 && x.vel.normalize().dot(last.rot * Vec3::NEG_Z) > 0.95, "{x:?}"));
    // its colliders came along
    let p = last.pos; assert!(t.s.phys.raycast(p + Vec3::Y * 6.0, Vec3::NEG_Y, 5.5, |_| false).is_some_and(|h| h.owner == Owner::Object(0))); assert!(!t.s.objects[0].colliders.is_empty());
}
#[test] fn it_stops_for_a_person_and_goes_on() {
    let mut m = drive(&[Vec3::ZERO], vec![]); m.wait(800); let ahead = m.l.movers.all[0].now.pos - Vec3::Y * Y; let mut t = drive(&[ahead], vec![]); while !t.l.movers.all[0].held { t.wait(1); assert!(t.s.tick < 1500) } t.wait(120); let d = t.pos(0).distance(t.l.movers.all[0].now.pos); let at = t.l.movers.all[0].at; assert!(t.l.movers.all[0].held && (4.0..9.0).contains(&d), "{d}"); assert_eq!(t.count(|e| matches!(e, L::MoverHold { .. })), 1, "it says so"); assert!(t.pos(0).distance(ahead + Vec3::Y * Y) < 0.01, "nobody pushed them"); t.wait(10); assert_eq!(t.l.movers.all[0].at, at); let mut n = vec![]; t.l.movers.sounds(|x| n.push(x)); assert!(n.len() == 1 && n[0].held && n[0].share == 0.0 && n[0].vel == Vec3::ZERO && n[0].what == MoverKind::Harvester);
    t.s.actors[0].mv.pos = vec3(0.0, Y, 0.0); t.wait(60); assert_eq!(t.l.movers.all[0].at, at, "it waits a moment"); t.wait(180); assert!(t.l.movers.all[0].at > at + 1.0 && !t.l.movers.all[0].held); assert_eq!(t.count(|e| matches!(e, L::MoverStart { .. })), 2);
}
/// Who stays where he is does not hold her up for the rest of the match: she stops, waits, goes on and moves him out of her lane, unhurt and never inside her.
#[test] fn who_stays_in_front_of_her_is_moved_aside() {
    let mut m = drive(&[Vec3::ZERO], vec![]); m.wait(800); let n = m.l.movers.all[0].now; for x in [-1.2f32, -0.3, 0.0, 0.6, 1.4] {
        let ahead = n.pos + n.rot * vec3(x, 0.0, 0.0) - Vec3::Y * Y; let mut t = drive(&[ahead], vec![]); while !t.l.movers.all[0].held { t.wait(1); assert!(t.s.tick < 1500) } let mut stood = 0; while t.l.movers.all[0].held { t.wait(1); stood += 1; assert!(stood < 600) } let at = t.l.movers.all[0].at;
        let (mut deep, mut step, mut again) = (0.0f32, 0.0f32, 0); let from = t.pos(0); for _ in 0..60 * 25 { let was = t.pos(0); t.wait(1); step = step.max(t.pos(0).distance(was)); deep = deep.max(overlap(&t)); again += t.l.movers.all[0].held as u32; }
        let far = t.pos(0).distance(from); println!("{x}: she stood {:.1} s, went on {:.1} m, he was moved {far:.1} m, at most {:.0} mm a tick, {:.0} mm inside her, stopped again for {again} ticks", stood as f32 * DT, t.l.movers.all[0].at - at, step * 1e3, deep * 1e3);
        assert!((3.0..5.0).contains(&(stood as f32 * DT)) && t.l.movers.all[0].at > at + 20.0, "she does not get past"); assert!(deep < 0.01 && step < 0.05 && far < 9.0); assert_eq!((t.s.actors[0].health, t.s.actors[0].alive), (100.0, true)); assert_eq!(t.count(|e| matches!(e, L::MoverHold { .. })), 2)
    }
}
/// No room on either side nor behind: she waits, however long it takes.
#[test] fn without_room_she_waits() {
    let mut m = drive(&[Vec3::ZERO], vec![]); m.wait(800); let n = m.l.movers.all[0].now; let mut t = drive(&[n.pos - Vec3::Y * Y], vec![]); let r = pal_move::RADIUS + 0.27;
    // kerbs too high to step over, and lower than she looks for things
    for (p, h) in [(vec3(r, 0.0, 0.0), vec3(0.4, 1.16, 1.4)), (vec3(-r, 0.0, 0.0), vec3(0.4, 1.16, 1.4)), (vec3(0.0, 0.0, -r), vec3(1.4, 1.16, 0.4))] { t.s.phys.add(&Shape::boxy(Vec3::ZERO, h), n.pos + n.rot * p, n.rot, 1.0, Owner::Object(9)); }
    let mut deep = 0.0f32; let from = t.pos(0); for _ in 0..60 * 60 { t.wait(1); deep = deep.max(overlap(&t)) } let went = t.pos(0).distance(from); println!("boxed in: moved {went:.2} m to {:.2} from the start as she saw it, {:.0} mm inside her, held {}, {} signals", n.rot.inverse() * (t.pos(0) - from), deep * 1e3, t.l.movers.all[0].held, t.count(|e| matches!(e, L::MoverHold { .. }))); assert!(deep < 0.01 && went < 0.3); assert_eq!(t.s.actors[0].health, 100.0); assert!(t.l.movers.all[0].now.pos.distance(t.pos(0)) < 9.0, "she went through"); assert!(t.count(|e| matches!(e, L::MoverHold { .. })) >= 3);
}
#[test] fn it_stops_for_a_thing_in_its_way() {
    let mut m = drive(&[Vec3::ZERO], vec![]); m.wait(600); let ahead = m.l.movers.all[0].now.pos - Vec3::Y * Y; let mut t = drive(&[Vec3::ZERO], vec![obj("kit/suburb/wall", ahead, 0.0)]); t.wait(1200); assert!(t.l.movers.all[0].held); let c = t.s.objects[1].colliders.clone(); t.s.objects[1].alive = false; for c in c { t.s.phys.remove(c) } let at = t.l.movers.all[0].at; t.wait(300); assert!(t.l.movers.all[0].at > at + 1.0, "the wall is gone, it goes on");
}
#[test] fn nobody_is_ever_hurt_or_caught() {
    // five people run about it for five minutes: into it, in front of it, over it. The same crowd round one that stands still is the measure
    let run = |seed: u64, moves: bool, carry: bool| { let spots: Vec<Vec3> = (0..5).map(|k| vec3(20.0 + (k as f32).sin() * 5.0, 0.0, (k as f32 * 1.7).cos() * 6.0 - 5.0)).collect(); let mut t = drive(&spots, vec![]); if !moves { t.l.movers = Movers::new(&t.s, reg(), &[]) } t.l.movers.carry = carry; let mut r = Rng::new(seed + 5); let mut aim = vec![(0.0f32, false, false); 5]; let (mut worst, mut deep) = (0.0f32, 0); let h: Vec<f32> = t.s.actors.iter().map(|a| a.health).collect(); let mut went = 0.0; let mut stuck = [0usize; 5]; let mut longest = 0;
        for k in 0..18_000 { let mut i = t.idle(); let m = t.l.movers.all.first().map_or(vec3(20.0, Y, 0.0), |m| m.now.pos); for a in 0..5 { if r.chance(0.012) { let d = m - t.pos(a); let to = (-d.x).atan2(-d.z); aim[a] = (if r.chance(0.45) { to + r.range(-0.5, 0.5) } else { r.range(-PI, PI) }, r.chance(0.5), r.chance(0.8)) } let (yaw, sprint, walk) = aim[a]; i[a].yaw = yaw; i[a].sprint = sprint; i[a].mv = if walk { Vec2::Y } else { Vec2::ZERO }; i[a].jump = r.chance(0.02) }
            let at = t.l.movers.all.first().map_or(0.0, |m| m.at); t.tick(&i); went += t.l.movers.all.first().map_or(0.0, |m| (m.at - at).max(0.0)); if k > 60 { let d = overlap(&t); worst = worst.max(d); if d > 0.05 { deep += 1 } } for a in 0..5 { if overlap(&t) > 0.05 { stuck[a] += 1 } else { stuck[a] = 0 } longest = longest.max(stuck[a]) } }
        println!("seed {seed} {}: drove {went:.0} m, deepest overlap {:.0} mm, {deep} ticks over 50 mm, longest at a stretch {longest}, {} holds", if carry { "moving with riders" } else if moves { "moving" } else { "parked" }, worst * 1e3, t.count(|e| matches!(e, L::MoverHold { .. }))); assert_eq!(h, t.s.actors.iter().map(|a| a.health).collect::<Vec<_>>()); (worst, deep, went) };
    for seed in 0..3 { let p = run(seed, false, false); for carry in [false, true] { let m = run(seed, true, carry); assert!(m.0 < p.0.max(0.05) + 0.05 && m.1 <= p.1 * 2 + 120, "{m:?} moving, {p:?} parked"); assert!(m.2 > 20.0, "it hardly moved") } }
}
#[test] fn a_lever_turns_it_and_it_waits_for_people() {
    let wall = || vec![obj("kit/suburb/wall", Vec3::ZERO, 0.0)]; let mut t = with(wall(), &GATE, &[vec3(-3.2, 0.0, 1.9), vec3(8.0, 0.0, 8.0)]); let mut seen = 0; let pull = |t: &mut Set| { let mut i = t.idle(); let d = vec3(-3.2, Y + 1.2, 0.8) - t.s.actors[0].mv.eye(); i[0].yaw = (-d.x).atan2(-d.z); i[0].pitch = d.y.atan2(d.xz().length()); i[0].use_pressed = true; i[0].use_held = true; t.tick(&i) };
    t.l.offers(&t.s.actors[0], |o| { seen += 1; assert_eq!((o.title, o.verb), ("Gate", "Turn")) }); assert_eq!(seen, 1); pull(&mut t); let mut ticks = 0; while t.l.movers.all[0].moving { t.wait(1); ticks += 1; assert!(ticks < 1200) } println!("turned in {:.1} s", ticks as f32 * DT); assert!((7.0..11.0).contains(&(ticks as f32 * DT))); assert!((t.l.movers.all[0].at - 1.5).abs() < 1e-4); assert_eq!(t.count(|e| matches!(e, L::MoverRest { stop: 1, .. })), 1);
    // somebody stands where it comes back to
    t.s.actors[1].mv.pos = vec3(1.0, Y, 0.0); pull(&mut t); let mut none = 0; t.wait(30); t.l.offers(&t.s.actors[0], |_| none += 1); assert_eq!(none, 0, "no prompt while it turns"); t.wait(1500); let m = &t.l.movers.all[0]; println!("held at {:.2} rad", m.at); assert!(m.held && m.moving && m.at > 0.05); assert!(overlap(&t) < 0.01); assert!(t.pos(1).distance(vec3(1.0, Y, 0.0)) < 0.01); assert!(t.count(|e| matches!(e, L::MoverHold { .. })) >= 2);
    t.s.actors[1].mv.pos = vec3(8.0, Y, 8.0); t.wait(900); let m = &t.l.movers.all[0]; assert!(!m.moving && m.at == 0.0 && m.now.pos.distance(m.was.pos) < 1e-4); assert!(m.now.pos.distance(vec3(0.0, Y, 0.0)) < 1e-3, "exactly where the world placed it");
}
#[test] fn a_build_piece_stops_the_hinge_and_a_kept_place_too() {
    let pull = |t: &mut Set| { let k = t.l.movers.all[0].object; let mut l = std::mem::replace(&mut t.l.movers, Movers::new(&t.s, reg(), &[])); l.pull(&mut t.s, 0, k); t.l.movers = l; };
    let mut t = with(vec![obj("kit/suburb/wall", Vec3::ZERO, 0.0)], &GATE, &[vec3(8.0, 0.0, 8.0)]); t.wait(5); let key = pal_build::SlotKey::wall(ivec3(-1, 1, -1), 0); let id = t.s.build.place(&pal_build::Placement { key, rot: 0, valid: true }, Resource::Wood, 0, &mut t.s.phys).expect("no piece"); t.wait(120); pull(&mut t); t.wait(1200); let m = &t.l.movers.all[0]; println!("jammed at {:.2} rad", m.at); assert!(m.held && (0.9..1.45).contains(&m.at)); assert!(t.s.build.pieces.contains_key(&id), "it breaks nothing");
    let p = t.s.build.pieces.remove(&id).unwrap(); for c in p.colliders { t.s.phys.remove(c) } t.wait(400); assert!(!t.l.movers.all[0].moving && t.l.movers.all[0].at == 1.5);
    static KEPT: [Spec; 1] = [Spec { keep: Some(Keep { r: [4.0, 6.0], y: [0.0, 2.0], a: [0.0, 1.0] }), ..GATE[0] }]; let mut t = with(vec![obj("kit/suburb/wall", Vec3::ZERO, 0.0)], &KEPT, &[vec3(-1.0, 0.0, 4.7), vec3(9.0, 0.0, 9.0)]); t.wait(5); pull(&mut t); t.wait(300); assert!(t.l.movers.all[0].held && t.l.movers.all[0].at == 0.0); t.s.actors[0].mv.pos = vec3(-5.0, Y, 4.7); t.wait(900); assert_eq!(t.l.movers.all[0].at, 1.5);
}
/// A flat place on top of it, half a metre from anything higher.
fn top(t: &Set) -> Vec3 {
    let n = t.l.movers.all[0].now; let at = |x: f32, z: f32| t.s.phys.raycast(n.pos + n.rot * vec3(x, 6.0, z), Vec3::NEG_Y, 5.9, |_| false).map_or(Vec3::ZERO, |h| h.pos);
    for k in 0..40 { let z = -1.9 + k as f32 * 0.08; let p = at(0.0, z); if p.y > Y + 0.5 && (0..8).all(|j| { let a = j as f32 * 0.785; at(a.cos() * 0.5, z + a.sin() * 0.5).y < p.y + 0.02 }) { return p } } panic!("no flat place on it")
}
fn put_on(t: &mut Set, p: Vec3) { t.s.actors[0].mv = pal_move::MoveState::spawn(p, 0.0, MoveMode::Ground); t.s.actors[0].mv.grounded = true }
/// Where somebody is, seen from the machine.
fn aboard(t: &Set, a: usize) -> Vec3 { let n = t.l.movers.all[0].now; n.rot.inverse() * (t.pos(a) - n.pos) }
#[test] fn riders_go_along_and_walk_off() {
    // 3C's measure: standing still for 30 s stays within 5 cm, walking off is normal
    static TURN: [Spec; 1] = [Spec { keep: None, mesh: "clutter/tractor", what: MoverKind::Drum, way: Way::Hinge { pivot: Vec3::new(4.0, 0.0, 0.0), axis: Vec3::Y, stops: &[0.0, 2.6] }, speed: 0.078, ahead: 0.0, start: Start::Use { at: Vec3::new(3.0, 1.2, 0.0), title: "Drum", verb: "Turn" }, parts: &[] }];
    for turning in [false, true] { let mut t = if turning { with(vec![obj("clutter/tractor", vec3(20.0, 0.0, 0.0), 0.0)], &TURN, &[Vec3::ZERO]) } else { drive(&[Vec3::ZERO], vec![]) }; t.l.movers.carry = true; t.wait(120); let p = top(&t); put_on(&mut t, p); t.wait(10); if turning { let mut l = std::mem::replace(&mut t.l.movers, Movers::new(&t.s, reg(), &[])); l.pull(&mut t.s, 0, 0); t.l.movers = l }
        let (at, from) = (aboard(&t, 0), t.pos(0)); let (mut off, mut air) = (0.0f32, 0); for _ in 0..1800 { t.wait(1); off = off.max(aboard(&t, 0).distance(at)); if !t.s.actors[0].mv.grounded { air += 1 } } let far = t.pos(0).distance(from); println!("{}: carried {far:.1} m, drifted {:.1} cm, {air} ticks not on the ground, holds {}", if turning { "turning" } else { "driving" }, off * 100.0, t.count(|e| matches!(e, L::MoverHold { .. }))); assert!(far > 3.0 && off < 0.05 && air == 0); assert!(!t.l.movers.all[0].held);
        // off to the side, onto the ground, and away
        let side = t.l.movers.all[0].now.rot * Vec3::X; t.run(150, |_, _, i| { i[0].yaw = (-side.x).atan2(-side.z); i[0].mv = Vec2::Y }); let a = &t.s.actors[0]; let d = aboard(&t, 0); println!("    walked off to {d:.2}"); assert!(a.mv.grounded && a.mv.pos.y < Y + 0.1 && d.x > 2.0); assert_eq!(a.health, 100.0) }
}
#[test] fn who_stands_on_it_is_told_how_the_floor_moves() {
    let mut t = drive(&[Vec3::ZERO], vec![]); t.wait(120); t.s.actors[0].mv.pos = t.l.movers.all[0].now.pos + vec3(-4.0, 0.0, 0.0); t.wait(1);
    let top = top(&t);
    t.s.actors[0].mv = pal_move::MoveState::spawn(top, 0.0, MoveMode::Ground); t.s.actors[0].mv.grounded = true; t.l.movers.carry = true; let i = t.idle(); t.l.before(&mut t.s, &i); { let m = &t.l.movers.all[0]; println!("top {top} now {:?} was {:?} held {} phase {:?} grounded {}", m.now.pos, m.was.pos, m.held, t.s.phase, t.s.actors[0].mv.grounded) } let mut got = vec![]; t.l.movers.rides(&t.s, |a, o, d, y| got.push((a, o, d, y))); println!("{got:?}"); assert_eq!(got.len(), 1); assert_eq!((got[0].0, got[0].1), (0, 0)); assert!((got[0].2.xz().length() - 1.15 * DT).abs() < 0.004 && got[0].3.abs() < 0.01); assert!(!t.l.movers.all[0].held, "a rider is not in the way");
}
#[test] fn it_waits_quietly_while_somebody_stands_on_it() {
    let mut t = drive(&[Vec3::ZERO], vec![]); t.l.movers.carry = false; t.wait(120); let n = t.l.movers.all[0].now; let h = t.s.phys.raycast(n.pos + n.rot * vec3(0.0, 6.0, -1.7), Vec3::NEG_Y, 5.9, |_| false).unwrap().pos; t.s.actors[0].mv = pal_move::MoveState::spawn(h, 0.0, MoveMode::Ground); t.s.actors[0].mv.grounded = true; t.wait(5); let at = t.l.movers.all[0].at; let p = t.pos(0); t.wait(600); assert!(t.l.movers.all[0].held && t.l.movers.all[0].at == at); assert!(t.pos(0).distance(p) < 0.02, "nobody slides off"); assert_eq!(t.count(|e| matches!(e, L::MoverHold { .. })), 0, "no horn for its rider"); t.s.actors[0].mv.pos = vec3(0.0, Y, 0.0); t.wait(200); assert!(t.l.movers.all[0].at > at + 1.0);
}
/// A barrel and a chair stand in for wheels: one placed by the world, one that only we draw.
static PARTS: [Spec; 1] = [Spec { parts: &[Part { mesh: "clutter/barrel", at: Vec3::new(0.0, 0.5, 2.6), axis: Vec3::X, rate: -1.0 }, Part { mesh: "clutter/chair", at: Vec3::new(0.0, 0.5, -2.9), axis: Vec3::X, rate: -2.0 }], ..DRIVE[0] }];
#[test] fn its_parts_go_with_it_and_there_is_one_of_each() {
    let mut t = with(vec![obj("clutter/tractor", vec3(20.0, 0.0, 0.0), 0.0), obj("clutter/barrel", vec3(20.0, 0.5, 2.6), 0.0)], &PARTS, &[Vec3::ZERO]); t.wait(600); assert!(t.s.objects[1].colliders.is_empty(), "its colliders are part of the whole"); assert!(!t.l.movers.all[0].held); let mut hidden = vec![]; t.l.movers.drain_visible(|o, v| hidden.push((o, v))); assert_eq!(hidden, [(0, false), (1, false)]);
    let mut got = vec![]; let w = &t.s.world; t.l.movers.draw(Vec3::ZERO, 100.0, 1.0, |d| got.push(d), |o| w.objects.get(o as usize).map(|o| o.mesh)); assert_eq!(got.iter().map(|d| d.object).collect::<Vec<_>>(), [0, 1, 0]); let n = t.l.movers.all[0].now; assert!(got[1].pos.distance(n.pos + n.rot * vec3(0.0, 0.5, 2.6)) < 1e-3); assert!(got[1].rot.angle_between(n.rot) > 0.01, "it turns");
    // solid where the wheel is now
    let p = n.pos + n.rot * vec3(0.0, 4.0, 2.6); assert!(t.s.phys.raycast(p, Vec3::NEG_Y, 3.6, |_| false).is_some_and(|h| h.owner == Owner::Object(0)));
}
#[test] fn it_goes_equally_fast_everywhere() { static LONG: [Spec; 1] = [Spec { way: Way::Ring { centre: Vec2::ZERO, radii: Vec2::new(48.0, 28.0), turn: 1.0 }, ..DRIVE[0] }]; let mut t = with(vec![obj("clutter/tractor", vec3(0.0, 0.0, 28.0), -1.571)], &LONG, &[Vec3::ZERO]); t.wait(200); let from = t.l.movers.all[0].now; assert!((from.rot * Vec3::NEG_Z).x > 0.95, "east first"); let (mut lo, mut hi) = (9.0f32, 0.0f32); let mut last = from.pos; for _ in 0..13_000 { t.wait(1); let p = t.l.movers.all[0].now.pos; let d = p.distance(last) * 60.0; lo = lo.min(d); hi = hi.max(d); last = p } println!("{lo:.3} to {hi:.3} m/s"); assert!(lo > 1.1 && hi < 1.2) }
#[test] fn without_a_mesh_or_a_list_everything_stands_still() { let t = with(vec![obj("clutter/tractor", vec3(20.0, 0.0, 0.0), 0.0)], &[], &[Vec3::ZERO]); assert!(t.l.movers.all.is_empty()); static NO: [Spec; 1] = [Spec { keep: None, mesh: "farm/not_built_yet", ..DRIVE[0] }]; let t = with(vec![obj("clutter/tractor", vec3(20.0, 0.0, 0.0), 0.0)], &NO, &[Vec3::ZERO]); assert!(t.l.movers.all.is_empty()) }
#[test] fn the_same_twice_and_cheap() {
    let go = || { let o: Vec<WorldObject> = (0..25).map(|_| obj("clutter/tractor", vec3(20.0, 0.0, 0.0), 0.0)).collect(); let mut t = with(o, &DRIVE, &[Vec3::ZERO, vec3(18.0, 0.0, -6.0)]); for (k, m) in t.l.movers.all.iter_mut().enumerate() { if let Way::Ring { centre, .. } = &mut m.spec.way { *centre = vec2((k % 5) as f32 * 60.0 - 120.0, (k / 5) as f32 * 60.0 - 120.0) } } let mut h = 0u64; let mut sum = 0.0; for _ in 0..1800 { let i = t.idle(); let c = std::time::Instant::now(); t.l.before(&mut t.s, &i); sum += c.elapsed().as_secs_f64(); t.s.step(&i); t.l.after(&mut t.s); t.s.events.clear(); h = h.rotate_left(7) ^ t.l.hash() } (h, sum / 1800.0 * 1e3) }; let (a, b) = (go(), go()); println!("25 movers: {:.4} ms a tick", a.1.min(b.1)); assert_eq!(a.0, b.0);
}
/// The Island director, 24 Dec 01:38: they run in a match. `RUNNING = &[]` is the way back, and then nothing stirs.
#[test] fn in_a_match_they_run_and_with_an_empty_list_they_stay_parked() {
    for s in LIST { assert!(RUNNING.iter().any(|r| r.mesh == s.mesh), "{} is not running", s.mesh) }
    // a server does not call `run`: nothing drives there that its players cannot see
    let mut w = pal_world::generate(1, reg()); furnish(&mut w, reg(), 1); let s = Sim::new(std::sync::Arc::new(w), reg(), &SimConfig { seed: 1, bots: 1, ground_start: true }); let mut l = Living::new(&s, reg()); assert!(l.movers.all.is_empty() && l.harvest.count().1 == 0); l.run(&s, reg()); assert!(!l.movers.all.is_empty() && l.harvest.count().1 > 0);
    let mut t = with(vec![obj("clutter/tractor", vec3(20.0, 0.0, 0.0), 0.0)], &[], &[Vec3::ZERO]); t.wait(600); assert!(t.l.movers.all.is_empty()); assert_eq!(t.count(|e| matches!(e, LivingEvent::MoverStart { .. })), 0);
}
/// The great dish as it stands on the island: the lever on the platform turns it to the boats and back, with people on the platform, in the vault, on the stairs and on the gallery; nobody is hurt, moved into
/// a wall or left inside something, and the vault's own door stays open either way.
#[test] fn the_great_dish_turns_both_ways_on_the_island() {
    let mut w = pal_world::generate(1, reg()); furnish(&mut w, reg(), 1); let id = reg().get("east/drum").expect("no dish"); let base = w.objects.iter().find(|o| o.mesh == id).map(|o| (o.pos, o.rot)).expect("no dish on the island"); let at = |r: f32, a: f32, y: f32| base.0 + base.1 * vec3(a.sin() * r, y, a.cos() * r);
    let mut t = set(w, &[Vec3::ZERO; 14]); t.l.run(&t.s, reg()); t.s.phase = Phase::Playing; t.s.storm.active = false; let k = t.l.movers.all.iter().position(|m| m.spec.mesh == "east/drum").expect("it is not in the list"); let object = t.l.movers.all[k].object;
    // one at the lever, eight round the platform, two in the vault, one on the stair to the gallery, two on the gallery
    let mut spots = vec![base.0 + base.1 * vec3(1.95, 4.3, 7.35)]; for i in 0..8 { spots.push(at(9.4, i as f32 * 0.785 + 0.5, 4.3)) } spots.push(at(3.0, 1.9, 0.3)); spots.push(at(6.5, 4.0, 0.3)); spots.push(at(9.4, 0.2, 6.5)); spots.push(at(7.1, 2.5, 12.3)); spots.push(at(7.1, 5.0, 12.3));
    for (a, p) in t.s.actors.iter_mut().zip(&spots) { a.mv = pal_move::MoveState::spawn(*p, 0.0, MoveMode::Ground); a.mv.grounded = true } t.wait(90); for (i, p) in spots.iter().enumerate() { let q = base.1.inverse() * (t.pos(i) - base.0); println!("{i}: {q:.2}, asked for {:.2}", base.1.inverse() * (*p - base.0)) }
    let deep = |t: &Set| { let (mut c, mut most) = (vec![], (0.0f32, 0)); let r = pal_move::RADIUS; for (i, a) in t.s.actors.iter().enumerate() { t.s.phys.capsule_contacts(a.mv.pos + Vec3::Y * r, a.mv.pos + Vec3::Y * (a.mv.height() - r), r, &mut c, |_| false); let d = c.iter().filter(|k| k.nrm.y < 0.7).map(|k| k.depth).fold(0.0, f32::max); if d > most.0 { most = (d, i) } } most };
    let hp: Vec<f32> = t.s.actors.iter().map(|a| a.health).collect(); let home = t.l.movers.all[k].now.rot; let before = deep(&t);
    for goal in [-0.8244f32, 0.0] { t.wait(90); let mut o = false; t.l.movers.offers(&t.s.actors[0], |x| o |= x.title == "Dish"); assert!(o, "the lever offers nothing"); t.l.movers.pull(&mut t.s, 0, object); let (mut n, mut most) = (0, (0.0f32, 0)); while (n == 0 || t.l.movers.all[k].moving) && n < 60 * 40 { t.wait(1); n += 1; let d = deep(&t); if d.0 > most.0 { most = d } }
        let m = &t.l.movers.all[k]; println!("to {goal}: {:.1} s, deepest {:.3} m (nr {}), before {:.3}", n as f32 / 60.0, most.0, most.1, before.0); assert!(!m.moving && (m.at - goal).abs() < 1e-3); assert!((600..1100).contains(&n), "{n}"); assert!(most.0 < 0.1 + before.0, "{most:?}"); }
    assert!(t.l.movers.all[k].now.rot.angle_between(home) < 1e-3); for (i, a) in t.s.actors.iter().enumerate() { assert_eq!(a.health, hp[i], "{i} was hurt") }
    // the service door in the plinth: a straight walk from outside into the vault, whichever way the dish stands
    let a = 14.5 * std::f32::consts::TAU / 24.0; let (o, i) = (at(14.6, a, 0.9), at(8.0, a, 0.9)); assert!(t.s.phys.raycast(o, (i - o).normalize(), o.distance(i), |_| false).is_none(), "the vault's door is blocked");
}
