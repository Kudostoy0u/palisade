//! Wheat falls behind the harvester, ring by ring.
mod common;
use common::*;
use pal_core::crops::CropMap;
use pal_living::{harvest::Harvest, movers::*};
use LivingEvent as L;
use std::sync::Arc;

static ROUNDS: [Spec; 1] = [Spec { keep: None, mesh: "clutter/tractor", what: MoverKind::Harvester, way: Way::Rounds { centre: Vec2::ZERO, radii: Vec2::new(26.0, 16.0), turn: 1.0, step: 1.6, inset: Vec2::splat(11.0) }, speed: 4.0, ahead: 6.0, start: Start::Always, parts: &[] }];
fn wheat(p: Vec3) -> WorldObject { WorldObject { harvest: None, solid: false, surface: Surface::Foliage, ..obj("nature/crop_wheat_a", p, 0.0) } }
/// A field of 48 x 28 m, the machine in the south, looking east. `more`: patches it never gets to.
fn field(spots: &[Vec3]) -> Set { field_with(spots, vec![]) }
fn field_with(spots: &[Vec3], more: Vec<WorldObject>) -> Set {
    let mut o = vec![WorldObject { harvest: None, ..obj("clutter/tractor", vec3(0.0, 0.0, 16.0), -std::f32::consts::FRAC_PI_2) }]; for j in -3..=3 { for i in -5..=5 { let p = vec2(i as f32, j as f32) * 4.0; if (p / vec2(22.0, 12.5)).length() < 1.0 { o.push(wheat(vec3(p.x, 0.0, p.y))) } } } o.push(wheat(vec3(60.0, 0.0, 0.0))); o.extend(more);
    let mut t = set(world(o), spots); t.l.movers = Movers::new(&t.s, reg(), &ROUNDS); t.l.harvest = Harvest::new(&t.s, reg(), &t.l.movers); t
}
#[test] fn it_drives_inwards_and_rests() {
    let mut t = field(&[vec3(80.0, 0.0, 80.0)]); let whole = t.l.movers.all[0].whole(); let mut last = t.l.movers.all[0].now; let (mut turn, mut gap) = (0.0f32, 0.0f32); assert!(last.pos.distance(vec3(0.0, Y, 16.0)) < 0.3 && (last.rot * Vec3::NEG_Z).x > 0.9, "{last:?}");
    let mut n = 0; while t.count(|e| matches!(e, L::MoverRest { .. })) == 0 { t.wait(1); n += 1; assert!(n < 30_000, "it never comes to rest: {:?} of {whole}", t.l.movers.all[0].at); let m = t.l.movers.all[0].now; turn = turn.max(m.rot.angle_between(last.rot)); gap = gap.max(m.pos.distance(last.pos)); last = m }
    println!("{whole:.0} m in {:.0} s, sharpest turn {:.2} degrees a tick, longest step {:.3} m", n as f32 * DT, turn.to_degrees(), gap); assert!(gap < 4.4 * DT && turn < 0.035); let at = t.l.movers.all[0].at; t.wait(300); let m = &t.l.movers.all[0]; assert!(!m.moving && m.at == at && at == whole); assert_eq!(t.count(|e| matches!(e, L::MoverStart { .. })), 1, "it does not start again"); let mut n = 0; t.l.movers.sounds(|_| n += 1); assert_eq!(n, 0, "the engine is off")
}
#[test] fn what_it_drove_over_is_gone_for_eyes_and_bots() {
    let mut t = field(&[vec3(80.0, 0.0, 80.0)]); let mut map = CropMap::new(&t.s.world, reg()); let (none, all) = t.l.harvest.count(); assert!(none == 0 && all > 20, "{all}"); let far = vec2(60.0, 0.0); let stands = |m: &CropMap, o: &WorldObject| m.height(o.pos.xz()) > 0.5; let w = t.s.world.clone(); assert!(w.objects[1..].iter().all(|o| stands(&map, o)));
    let mut hidden = vec![]; let (mut quarter, mut events) = (0, 0); let whole = t.l.movers.all[0].whole();
    for k in 0..(whole / 4.0 * 60.0) as usize + 300 { t.wait(1); for c in t.l.harvest.mown() { map.mow(*c) } t.l.drain_visible(|o, v| if o != 0 { assert!(!v); hidden.push(o) }); if k == (whole / 8.0 * 60.0) as usize { quarter = t.l.harvest.count().0 }
        // what still stands hides, and what is drawn as stubble does not
        if k % 600 == 0 { for (o, at) in t.l.harvest.plan() { if at > t.l.movers.all[0].at { assert!(stands(&map, &w.objects[o as usize]), "patch {o} still stands") } } } }
    events += t.count(|e| matches!(e, L::Mown { .. })); let (cut, all) = t.l.harvest.count(); println!("{all} patches, {quarter} after half the way, {events} puffs"); assert_eq!(cut, all); assert!((1..all * 3 / 4).contains(&quarter), "ring by ring, not all at once"); assert!(events > all / 4);
    hidden.sort(); hidden.dedup(); assert_eq!(hidden.len(), all, "each static copy is hidden"); for o in &hidden { assert_eq!(map.height(w.objects[*o as usize].pos.xz()), 0.0) } assert!(map.height(far) > 0.5, "a field elsewhere stands");
    let stub = reg().id("nature/crop_stubble_a"); let mut seen = 0; t.l.harvest.draw(&w, Vec3::Y * Y, 100.0, |d| if d.mesh == stub { seen += 1 }); assert_eq!(seen, all);
}
#[test] fn it_follows_from_the_distance_alone() {
    // one with somebody who gets in the way for a while, one without: at the same distance the same is cut
    let mut a = field(&[vec3(80.0, 0.0, 80.0)]); let way = a.l.movers.all[0].on(30.0); let mut b = field(&[vec3(way.x, 0.0, way.y)]); a.wait(4800); let far = a.l.movers.all[0].at; let (mut n, mut stood) = (0, 0); while b.l.movers.all[0].at < far { stood += b.l.movers.all[0].held as u32; if stood == 100 { b.s.actors[0].mv.pos = vec3(80.0, Y, 80.0) } b.wait(1); n += 1; assert!(n < 20_000) } println!("the same distance after {n} ticks instead of 4800, she stood {stood}"); assert!(stood >= 100 && n >= 4900); assert!(a.l.harvest.count().0.abs_diff(b.l.harvest.count().0) <= 1);
}
#[test] fn stalks_go_down_gradually() {
    let mut t = field(&[vec3(80.0, 0.0, 80.0)]); let w = t.s.world.clone(); let wheat = reg().id("nature/crop_wheat_a"); let mut lows = vec![]; for _ in 0..6000 { t.wait(1); t.l.harvest.draw(&w, Vec3::Y * Y, 100.0, |d| if d.mesh == wheat { lows.push(d.flat[1]) }) } let lo = lows.iter().copied().fold(1.0, f32::min); let hi = lows.iter().copied().fold(0.0, f32::max); println!("{} pictures of falling stalks, {hi:.2} to {lo:.2}", lows.len()); assert!(hi > 0.9 && lo < 0.25 && lows.len() > 100);
}
/// A heap of stones in the wheat: she steers round it, on both sides of it, and still finishes.
#[test] fn she_drives_round_a_heap_of_stones() {
    let at = vec3(-20.0, 0.0, 1.0); let mut t = field_with(&[vec3(80.0, 0.0, 80.0)], vec![WorldObject { harvest: None, ..obj("nature/rock_s_a", at, 0.0) }]); let m = &t.l.movers.all[0]; let whole = m.whole(); assert_eq!(whole, m.planned()); let near = (0..whole as usize * 2).map(|k| m.on(k as f32 * 0.5).distance(at.xz())).fold(f32::MAX, f32::min); let turn = (4..whole as usize * 2 - 4).map(|k| { let s = k as f32 * 0.5; (m.on(s + 1.0) - m.on(s)).angle_to(m.on(s) - m.on(s - 1.0)).abs() }).fold(0.0, f32::max);
    println!("{whole:.0} m, never nearer than {near:.2} m to the stones, sharpest bend {:.1} m", 1.0 / turn); assert!(near > 2.0 && turn < 0.35); t.wait((whole / 4.0 * 60.0) as usize + 400); assert_eq!((t.count(|e| matches!(e, L::MoverHold { .. })), t.count(|e| matches!(e, L::MoverRest { .. }))), (0, 1)); let (cut, all) = t.l.harvest.count(); assert_eq!(cut, all); assert!(all > 25, "{all}");
}
/// Somebody closes the whole ring with walls: she ends her way before them and rests, instead of waiting there with her horn.
#[test] fn her_way_ends_before_a_wall_across_the_ring() {
    let walls = (0..7).map(|k| WorldObject { harvest: None, ..obj("clutter/wall_stone", vec3(-38.0 + k as f32 * 5.0, 0.0, 0.0), 0.0) }).collect(); let mut t = field_with(&[vec3(80.0, 0.0, 80.0)], walls); let m = &t.l.movers.all[0]; let whole = m.whole(); println!("{whole:.0} m of {:.0}", m.planned()); assert!(whole > 40.0 && whole < m.planned() - 20.0);
    t.wait((whole / 4.0 * 60.0) as usize + 300); assert_eq!((t.count(|e| matches!(e, L::MoverHold { .. })), t.count(|e| matches!(e, L::MoverRest { .. }))), (0, 1)); }
/// Somebody builds in front of her: horn, eight seconds, then she leans on it and it breaks. And a bot in her way steps aside when she sounds the horn.
#[test] fn she_leans_on_what_is_built_and_bots_step_aside() {
    let mut t = field(&[vec3(80.0, 0.0, 80.0)]); t.wait(5); let key = pal_build::SlotKey::wall(ivec3(3, 1, 2), 3); let id = t.s.build.place(&pal_build::Placement { key, rot: 0, valid: true }, Resource::Metal, 0, &mut t.s.phys).expect("no piece"); let mut held = 0; let mut n = 0; while t.s.build.pieces.contains_key(&id) && n < 60 * 90 { t.wait(1); n += 1; if t.l.movers.all[0].held { held += 1 } } println!("built piece gone after {:.1} s, {:.1} s of it waiting", n as f32 * DT, held as f32 * DT); assert!(held > 60 * 8 && n < 60 * 90); let at = t.l.movers.all[0].at; t.wait(300); assert!(t.l.movers.all[0].at > at + 5.0);
    let mut t = field(&[vec3(12.0, 0.0, 15.0)]); let mut n = 0; while t.l.movers.all[0].at < 25.0 && n < 60 * 60 { let mut i = t.idle(); t.l.assist(&t.s, &mut i, |_| true); t.tick(&i); n += 1 } println!("past the bot after {:.1} s", n as f32 * DT); assert!(n < 60 * 25); assert_eq!(t.s.actors[0].health, 100.0);
}
/// If this one is red, something solid was put on her way round the wheat of Barrowmead: move it, or move her rounds (`LIST` in movers.rs).
#[test] fn on_the_island_nothing_stands_in_her_way() {
    let mut w = pal_world::generate(1, reg()); furnish(&mut w, reg(), 1); let s = Sim::new(Arc::new(w), reg(), &SimConfig { seed: 1, bots: 1, ground_start: true }); let m = Movers::new(&s, reg(), LIST); let h = Harvest::new(&s, reg(), &m); let m = m.all.iter().find(|m| matches!(m.spec.way, Way::Rounds { .. })).expect("no harvester"); let end = m.on(m.whole());
    println!("{:.0} m of {:.0}, ends at {end:.0}, {} of {} patches fall", m.whole(), m.planned(), h.plan().filter(|p| p.1.is_finite()).count(), h.count().1); assert_eq!(m.whole(), m.planned(), "something stands on her way after {:.0} m, at {end:.1}", m.whole()); assert!(h.count().1 > 180);
}
/// Between her reel and her front wheels one can stand, and the way out is to the side: a person gets out walking, a bot that would rather walk through her is led out.
#[test] fn nobody_stays_between_reel_and_wheels() {
    let real = LIST.iter().find(|s| s.mesh == "farm/patience").expect("no harvester"); let list = [Spec { way: Way::Rounds { centre: Vec2::ZERO, radii: Vec2::new(40.0, 30.0), turn: 1.0, step: 6.0, inset: Vec2::splat(20.0) }, ..*real }]; let e = -std::f32::consts::FRAC_PI_2;
    for bot in [false, true] { let still = |m: &str, p: Vec3| WorldObject { harvest: None, ..obj(m, p, e) }; let mut t = set(world(vec![still("farm/patience", vec3(0.0, 0.0, 30.0))]), &[vec3(80.0, 0.0, 80.0)]); t.l.movers = Movers::new(&t.s, reg(), &list); t.wait(60 * 12); let m = &t.l.movers.all[0]; assert!(!m.held && m.at > 5.0); let n = m.now; let p = n.pos + n.rot * vec3(-1.3, 0.05, -2.35); t.s.actors[0].mv = pal_move::MoveState::spawn(p, 0.0, MoveMode::Ground); t.s.actors[0].mv.grounded = true; let h = t.s.actors[0].health; let (back, left) = (n.rot * Vec3::Z, n.rot * Vec3::NEG_X); let mut out = None;
        for k in 0..60 * 8 { let mut i = t.idle(); let d = if bot { back } else { left }; i[0].yaw = (-d.x).atan2(-d.z); i[0].mv = vec2(0.0, 1.0); if bot { t.l.assist(&t.s, &mut i, |_| true) } t.tick(&i); let m = &t.l.movers.all[0]; let q = m.now.rot.inverse() * (t.pos(0) - m.now.pos); if k % 60 == 0 && out.is_none() { println!("  {k}: {q:.2} from her, she stands {} for {:.1} s", m.held, m.stood) } if q.x < -3.6 && out.is_none() { out = Some(k) } }
        println!("bot {bot}: out after {:?} ticks", out); assert!(out.is_some_and(|k| k < 60 * if bot { 5 } else { 2 })); assert_eq!(t.s.actors[0].health, h) }
}
/// A wall close beside the end of her reel: a bot in the narrow gap is not pressed into the wall, it walks out of the gap forwards.
#[test] fn nobody_is_pressed_into_a_wall_beside_her() {
    let real = LIST.iter().find(|s| s.mesh == "farm/patience").expect("no harvester"); let list = [Spec { way: Way::Rounds { centre: Vec2::ZERO, radii: Vec2::new(40.0, 30.0), turn: 1.0, step: 6.0, inset: Vec2::splat(20.0) }, ..*real }]; let e = -std::f32::consts::FRAC_PI_2;
    let still = |m: &str, p: Vec3| WorldObject { harvest: None, ..obj(m, p, e) }; let mut t = set(world(vec![still("farm/patience", vec3(0.0, 0.0, 30.0))]), &[vec3(80.0, 0.0, 80.0), vec3(80.0, 0.0, 84.0)]); t.l.movers = Movers::new(&t.s, reg(), &list); t.wait(60 * 12); let n = t.l.movers.all[0].now; let at = |x: f32, z: f32| n.pos + n.rot * vec3(x, 0.05, z);
    // somebody stands in front of her, so she waits; the wall is one metre from her reel's end, the bot between them
    let r = pal_move::RADIUS; let end = (0..60).map(|k| 2.0 + k as f32 * 0.05).find(|x| t.s.phys.raycast(at(*x, -4.4) + Vec3::Y * 4.0, Vec3::NEG_Y, 3.6, |_| false).is_none()).expect("no end"); let mid = end + r * 0.9;
    t.s.phys.add(&Shape::boxy(Vec3::ZERO, vec3(1.0, 3.0, 3.2)), at(mid + r * 0.9 + 0.5, -4.0) + Vec3::Y, n.rot, 1.0, Owner::Piece(900));
    for (i, p) in [at(mid, -4.4), at(0.0, -7.0)].into_iter().enumerate() { t.s.actors[i].mv = pal_move::MoveState::spawn(p, 0.0, MoveMode::Ground); t.s.actors[i].mv.grounded = true } let mut out = None; let mut held = false; let back = n.rot * vec3(1.0, 0.0, 0.3);
    for k in 0..60 * 10 { let mut i = t.idle(); i[0].yaw = (-back.x).atan2(-back.z); i[0].mv = vec2(0.0, 1.0); t.l.assist(&t.s, &mut i, |a| a == t.s.actors[0].id); t.tick(&i); held |= t.l.movers.all[0].held; let q = n.rot.inverse() * (t.pos(0) - n.pos); if k % 60 == 0 && out.is_none() { println!("  {k}: {q:.2} from her, held {}", t.l.movers.all[0].held) } if out.is_none() && q.z < -5.6 { out = Some(k) } }
    println!("reel ends at {end:.2}, out of the gap after {out:?} ticks"); assert!(held); assert!(out.is_some_and(|k| k < 60 * 4));
}
/// While everybody waits for the Courier she stands and nothing is cut; when it leaves she starts from the same place.
#[test] fn she_waits_for_the_courier() {
    let mut w = pal_world::generate(1, reg()); furnish(&mut w, reg(), 1); let mut s = Sim::new(std::sync::Arc::new(w), reg(), &SimConfig { seed: 1, bots: 1, ground_start: true }); let mut l = Living::new(&s, reg()); l.run(&s, reg()); let k = l.movers.all.iter().position(|m| m.spec.mesh == "farm/patience").expect("no harvester"); let home = l.movers.all[k].now.pos;
    s.phase = Phase::Lobby; for _ in 0..600 { l.movers.step(&mut s); l.harvest.step(&mut s, &l.movers) } assert_eq!(l.movers.all[k].now.pos, home); assert_eq!(l.harvest.count().0, 0);
    s.phase = Phase::Playing; for _ in 0..600 { l.movers.step(&mut s); s.tick += 1 } assert!(l.movers.all[k].now.pos.distance(home) > 3.0);
}
