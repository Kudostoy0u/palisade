//! A second machine that decides nothing and hears only what the server tells has to see, and stand on, the same things.
mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::{fuel::*, launch::*, line::*, *};
use pal_sim::*;
use std::sync::Arc;

const PEOPLE: usize = 10;
/// Everything at once within sixty metres, under one sky.
fn all() -> (Sim, Sites) {
    let mut r = reg(); r.add("canopy", mesh::bbox(vec3(10.0, 0.5, 7.0), 0.0, 1).at(Vec3::Y * 4.85), vec![Shape::boxy(vec3(0.0, 4.85, 0.0), vec3(10.0, 0.5, 7.0)), Shape::Cyl { c: vec3(3.6, 0.2, 0.0), r: 0.23, h: 4.4 }, Shape::Cyl { c: vec3(-3.6, 0.2, 0.0), r: 0.23, h: 4.4 }]);
    let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("canopy"), pos: vec3(30.0, Y, 0.0), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Metal, solid: true });
    w.water.push(WaterBody { center: vec2(0.0, 55.0), half: vec2(30.0, 12.0), level: Y + 1.5 });
    let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 3, bots: PEOPLE as u32 - 1, ground_start: true }); s.storm.active = false; s.events.clear(); for (i, a) in s.actors.iter_mut().enumerate() { a.mv = pal_move::MoveState::spawn(vec3(i as f32 * 3.0, Y, 12.0), 0.0, MoveMode::Ground); a.mv.grounded = true }
    let tank = |kind, x: f32, z: f32| TankSpot { kind, pos: vec3(x, Y, z), rot: Quat::from_rotation_y(x), object: None }; let g = |x: f32, z: f32| vec3(x, Y, z);
    let mut food = vec![]; for i in 0..24 { food.push(FoodSpot { food: Food::ALL[i % 4], pos: g(-10.0 + (i % 6) as f32 * 1.5, 14.0 + (i / 6) as f32 * 1.5), yaw: 0.0, scale: 1.0 }) }
    let sites = Sites { rifts: vec![], food, ponds: vec![], tanks: vec![tank(TankKind::Pump, 28.0, 0.0), tank(TankKind::Drum, 31.0, 2.0), tank(TankKind::Drum, 24.0, 8.0), tank(TankKind::Pump, -30.0, -30.0)], works: vec![(g(-60.0, 0.0), 0.3)], lines: vec![LineSpot { a: g(0.0, -5.0), b: g(0.0, -75.0), on: [None; 2] }, LineSpot { a: g(-12.0, -5.0), b: g(-40.0, -65.0), on: [None; 2] }],
        ripples: vec![vec3(0.0, Y + 1.5, 52.0), vec3(8.0, Y + 1.5, 52.0)], racks: vec![(g(0.0, 38.0), 0.0), (g(6.0, 38.0), 0.0)], spare: vec![0], falls: true, caches: vec![(g(14.0, 25.0), 0.4), (g(-20.0, 26.0), 1.0), (g(130.0, 130.0), 1.0)],
        springs: vec![SpringSpot { kind: Spring::Trampoline, pos: g(10.0, 30.0), yaw: 0.4 }, SpringSpot { kind: Spring::Blowhole, pos: g(18.0, 30.0), yaw: 0.0 }], fires: vec![(g(-8.0, 28.0), 0.0), (g(-14.0, 6.0), 0.0)], barrels: vec![barrel::BarrelSpot { pos: g(-20.0, 30.0), yaw: 0.6, lit: true }], heaps: vec![heap::Heap { pos: g(-34.0, 34.0), rot: Quat::IDENTITY }], table: None };
    (s, sites)
}
fn known(s: &Sites) -> Sites { Sites { rifts: s.rifts.clone(), food: s.food.clone(), tanks: s.tanks.clone(), works: s.works.clone(), ponds: s.ponds.clone(), lines: s.lines.clone(), ripples: s.ripples.clone(), racks: s.racks.clone(), spare: s.spare.clone(), falls: s.falls, caches: vec![], springs: s.springs.clone(), fires: s.fires.clone(), heaps: s.heaps.clone(), table: s.table, barrels: s.barrels.clone() } }
/// Somebody who tries everything: every second or so somewhere else with something else in hand.
fn fool(sb: &Sandbox, s: &mut Sim, sites: &Sites, g: &mut math::Rng, t: usize, inp: &mut [InputFrame]) {
    use ItemKind::*; for i in 0..PEOPLE { let q = &mut inp[i]; let a = &mut s.actors[i];
        // one eats up, one digs, one fishes with sense
        if i < 3 { let n = t % 900; a.health = 50.0; a.shield = 20.0; if n == 0 { let to = [sites.food[12 + t / 900].pos, sites.caches[t / 900 % 2].0 + vec3(0.0, 0.0, 1.7), vec3(0.0, Y, 42.2)][i]; a.mv = pal_move::MoveState::spawn(to + Vec3::Y * 0.2, if i == 2 { std::f32::consts::PI } else { 0.0 }, MoveMode::Ground); a.bot = false; a.slots = Default::default(); if i == 2 { a.slots[0] = Some(Stack::new(TideRod, Rarity::Common, 1)) } a.selected = (i == 2) as u8 }
            q.yaw = a.mv.yaw; match i { 0 => { q.use_pressed = n == 20; q.use_held = n == 20 } 1 => { q.pitch = -0.75; q.fire = n > 10 && n < 300; q.fire_pressed = n == 11 } _ => { let c = sb.cast(2).map(|c| (c.stage, c.t, c.strain)); q.fire = match c { None => n % 40 > 20, Some((FishStage::Charge, t, _)) => t < 0.4, Some((FishStage::Bite, t, _)) => t > 0.2, Some((FishStage::Reel, _, s)) => s < 0.7, _ => false }; q.fire_pressed = false } } continue } if !a.alive { a.alive = true; a.health = 100.0 } a.health = a.health.clamp(20.0, 60.0); a.shield = a.shield.min(60.0); a.res = [500; 3];
        if (t + i * 17) % 150 == 0 {
            let mut to: Vec<Vec3> = sites.food.iter().map(|f| f.pos).collect(); to.truncate(6); to.extend([sites.lines[0].a, sites.lines[0].b, sites.lines[1].a, sites.lines[1].b, sites.fires[0].0, sites.fires[1].0, sites.springs[0].pos, sites.springs[1].pos, sites.racks[0].0, sites.racks[1].0, sites.caches[0].0, sites.caches[1].0, vec3(0.0, Y, 43.0), vec3(6.0, Y, 43.0), vec3(0.0, Y, 43.0), vec3(-60.0, Y, 0.0), vec3(-50.0, Y, 3.0), vec3(30.0, Y, 5.0), vec3(8.0, Y, 4.0)]);
            let k = g.below(to.len()); let p = to[k] + vec3(g.range(-1.2, 1.2), 0.3, g.range(-1.2, 1.2)); a.mv = pal_move::MoveState::spawn(p, g.range(-3.1, 3.1), MoveMode::Ground); a.bot = false;
            let item = [TideRod, Grappler, LaunchPad, AssaultRifle, FishWireling, FishPerch][if (18..21).contains(&(k.wrapping_sub(0))) { 0 } else { g.below(6) }]; a.slots = Default::default(); a.slots[0] = Some(Stack::new(item, Rarity::Common, 1)); if item == Grappler || item == AssaultRifle { a.slots[0].as_mut().unwrap().mag = 8 } a.selected = if g.chance(0.3) { 0 } else { 1 };
            if k >= 18 { a.mv.yaw = std::f32::consts::PI } }
        let p = (t + i * 17) % 150; let r = (i + (t + i * 17) / 150) % 5; q.yaw = a.mv.yaw; q.pitch = [0.0, 0.5, -0.4, 0.2, -1.0][r]; q.use_pressed = p % 50 == 5; q.use_held = p % 50 >= 5 && p % 50 < 48; q.fire = p > 8 && (p / 30) % 2 == 0; q.fire_pressed = q.fire && p % 30 == 0 || p == 9; q.jump_pressed = p == 120; q.mv = vec2(0.0, if p > 60 && p < 110 { 1.0 } else { 0.0 }); if p == 140 { q.select_slot = Some(0) } }
}
/// (server, its sandbox, the other machine, its sandbox)
struct Pair { s: Sim, sb: Sandbox, c: Sim, cb: Sandbox, sites: Sites, rev: Vec<u32>, sent: usize }
impl Pair {
    fn new() -> Pair { let (mut s, sites) = all(); let mut c = all().0; let mut full = known(&sites); full.caches = sites.caches.clone(); let mut sb = Sandbox::with_sites(&mut s, full, 77); let cb = Sandbox::with_sites(&mut c, known(&sites), 0); sb.tell(); assert_eq!(sb.told_len(), cb.told_len()); let n = sb.told_len(); Pair { s, sb, c, cb, sites, rev: vec![0; n], sent: 0 } }
    /// The other machine's tick: it has the bodies from the server, and hears whatever has a new number.
    fn hear(&mut self, late: f32) {
        let mut a = self.s.actors.clone(); for (a, o) in a.iter_mut().zip(&self.c.actors) { a.ext_speed = o.ext_speed; a.ext_storm = o.ext_storm } self.c.actors = a; self.c.tick = self.s.tick; self.c.time = self.s.time; self.cb.coast_told(&mut self.c); let quiet = self.c.events.len();
        for k in 0..self.rev.len() { let (r, t) = self.sb.told(k); if r != self.rev[k] { self.rev[k] = r; self.sent += 1; self.cb.set_told(&mut self.c, k, &t, late) } } assert_eq!(self.c.events.len(), quiet, "it says nothing");
    }
    fn drawn(sb: &Sandbox) -> Vec<(usize, Vec3)> { let mut v = vec![]; sb.draw(vec3(0.0, Y, 0.0), 200.0, |m, p, _, _| v.push((m, p))); v }
    /// Do both draw the same?
    fn alike(&self, t: usize) {
        let (a, mut b) = (Self::drawn(&self.sb), Self::drawn(&self.cb)); assert!(a.len() > 60); let skip = |m: usize| m == models::RAG || m == models::STRING || m == models::STAKE;
        for (m, p) in a.iter().filter(|q| !skip(q.0)) { let near = b.iter().enumerate().filter(|(_, q)| q.0 == *m).map(|(k, q)| (q.1.distance(*p), k)).min_by(|a, b| a.0.total_cmp(&b.0)); let Some((d, k)) = near else { panic!("tick {t}: {} at {p} is missing on the other machine; {:?}", models::NAMES[*m], self.sb.bodies.iter().zip(&self.cb.bodies).filter(|b| b.0.busy != Busy::Free || b.1.busy != Busy::Free).map(|b| (b.0.busy, b.1.busy)).collect::<Vec<_>>()) }; assert!(d < 1.6, "tick {t}: {} is {d} m off, at {p}", models::NAMES[*m]); b.swap_remove(k); }
        if let Some(q) = b.iter().find(|q| !skip(q.0)) { panic!("tick {t}: {} at {} is only on the other machine", models::NAMES[q.0], q.1) }
        // and the same to walk into
        for x in -34..20 { for z in -20..16 { let o = vec3(x as f32 * 2.0 + 0.3, Y + 7.0, z as f32 * 2.0 + 0.7); let f = |s: &Sim| s.phys.raycast(o, Vec3::NEG_Y, 20.0, |_| false).map_or(0.0, |h| h.t); let (a, b) = (f(&self.s), f(&self.c)); assert!((a - b).abs() < 0.02, "tick {t}: at {o} one stands on {a}, the other on {b}") } }
    }
}
#[test]
fn another_machine_sees_the_same() {
    let mut p = Pair::new(); let mut g = math::Rng::new(4); let mut seen = std::collections::BTreeMap::new();
    for t in 0..5400 {
        let mut i = idle(&p.s); fool(&p.sb, &mut p.s, &p.sites, &mut g, t, &mut i); if t == 1500 { let q = p.sb.fuel.tanks[0].mid(); p.sb.fuel.damage(&mut p.s, 0, None, 90.0, q, Vec3::X) } if t == 3000 { p.sb.lines.lines[1].hp[0] = 0.0 }
        if t % 700 == 650 { let q = p.sb.pools.cells[t / 700 % 6].pos; let o = p.s.phys.raycast(q + Vec3::Y * 2.0, Vec3::NEG_Y, 2.5, |_| false).map(|h| h.owner); p.sb.before(&mut p.s, &mut i); p.s.step(&i); if let Some(o) = o { p.s.harm_solid(o, 50.0, q) } p.sb.after(&mut p.s) } else { tick(&mut p.sb, &mut p.s, &mut i) }
        for e in p.s.events.drain(..) { if let GameEvent::Sandbox(e) = e { let n = format!("{e:?}"); *seen.entry(n.split([' ', '{']).next().unwrap().to_string()).or_insert(0) += 1 } } p.hear(0.0); if t % 10 == 9 { p.alike(t) }
        for i in 0..PEOPLE { let (a, b) = (&p.s.actors[i], &p.c.actors[i]); assert!((a.ext_speed - b.ext_speed).abs() < 1e-6 && (a.ext_storm - b.ext_storm).abs() < 1e-6); let (a, b) = (p.sb.hud(&p.s, i as u32), p.cb.hud(&p.c, i as u32)); assert_eq!(a.chart, b.chart); assert_eq!(a.lockers, b.lockers); assert_eq!(a.effects.map(|e| e.is_some()), b.effects.map(|e| e.is_some())); assert_eq!(a.fish.map(|f| f.stage), b.fish.map(|f| f.stage), "tick {t}, actor {i}"); if let (Some(a), Some(b)) = (a.fish, b.fish) { assert!((a.strain - b.strain).abs() < 0.05 && a.pull == b.pull && a.caught == b.caught) } }
    }
    println!("{seen:?}\n{} records sent in 90 s, {} a second, {} records in all", p.sent, p.sent / 90, p.rev.len()); for k in ["EatEnd", "EatStop", "LineAttach", "LineRelease", "LineSnap", "FuelBlast", "RoofDown", "CellBurst", "Dig", "CacheOpen", "RodTaken", "CastOut", "FishBite", "FishHook", "FishLanded", "HookBite", "PadPlaced", "Launched", "FireLit", "FireDown", "FishEffect"] { if !kinds::LIVE && (k.starts_with("Fish") || k == "CastOut") { continue } assert!(seen.contains_key(k), "{k} never happened") }
}
#[test]
fn whoever_comes_late_gets_everything_at_once() {
    let mut p = Pair::new(); let mut g = math::Rng::new(5); for t in 0..2400 { let mut i = idle(&p.s); fool(&p.sb, &mut p.s, &p.sites, &mut g, t, &mut i); if t == 2200 { let q = p.sb.fuel.tanks[0].mid(); p.sb.fuel.damage(&mut p.s, 0, None, 90.0, q, Vec3::X) } tick(&mut p.sb, &mut p.s, &mut i); p.s.events.clear() }
    p.hear(0.0); p.alike(2400);
}
#[test]
fn nonsense_from_outside_does_no_harm() {
    let mut p = Pair::new(); let mut g = math::Rng::new(6); let n = p.cb.told_len(); let odd = [f32::NAN, f32::INFINITY, -f32::MAX, 1e30, -1.0, 0.0, 0.5, 3.0, 255.0, 1e9];
    for t in 0..6000 { let k = g.below(n + 3); let num = std::array::from_fn(|_| if g.chance(0.6) { odd[g.below(odd.len())] } else { g.range(-300.0, 300.0) }); p.cb.set_told(&mut p.c, k, &Told { num, bits: g.below(256) as u8 }, odd[g.below(odd.len())]); let id = g.below(PEOPLE + 2) as u32; let go = Go::unpack(&std::array::from_fn(|_| if g.chance(0.7) { odd[g.below(odd.len())] } else { g.range(-300.0, 300.0) })); p.cb.set_go(&mut p.c, id, &go); let mut q = InputFrame { fire: g.chance(0.5), fire_pressed: g.chance(0.2), ..Default::default() }; p.cb.foresee(&mut p.c, id, &mut q, g.chance(0.5)); p.cb.foreseen(&mut p.c, id, false);
        if t % 5 == 0 { p.cb.coast_told(&mut p.c); let _ = Pair::drawn(&p.cb); p.cb.ambience(Vec3::ZERO, 400.0, |_| {}); for i in 0..PEOPLE as u32 { let _ = (p.cb.hud(&p.c, i), p.cb.pose(i, 0.0)); } p.c.events.clear(); p.cb.changed.clear() } }
    for a in &p.c.actors { assert!(a.mv.pos.is_finite() && a.mv.vel.is_finite(), "{} {}", a.mv.pos, a.mv.vel) }
}
/// Rides, swings and throws of one's own body on one's own machine: the same place as on the server, tick by tick, and again after going back.
#[test]
fn ones_own_body_runs_ahead() {
    for case in 0..3 {
        let make = || { let mut s = arena(&[vec3(0.4, 0.0, if case == 2 { 5.0 } else { -6.6 }), vec3(300.0, 0.0, 300.0)]); s.phys.add_all(&[Shape::boxy(vec3(40.0, 6.0, 0.0), vec3(4.0, 12.0, 30.0))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Object(9000)); let g = |x: f32, z: f32| vec3(x, Y, z);
            let sb = Sandbox::with_sites(&mut s, Sites { lines: vec![LineSpot { a: g(0.0, -5.0) + Vec3::Y * 0.0, b: g(0.0, -75.0), on: [None; 2] }], springs: vec![SpringSpot { kind: Spring::Trampoline, pos: g(0.4, 0.0), yaw: 0.0 }], ..Default::default() }, 1); if case == 1 { arm(&mut s, 0, ItemKind::Grappler); s.actors[0].slots[0].as_mut().unwrap().mag = 4 } (s, sb) };
        let ((mut s, mut sb), (mut c, mut cb)) = (make(), make()); cb.ahead = Some(0); let mut worst = 0.0f32; let mut moved = 0; let mut far = 0.0f32;
        for t in 0..420usize { let mut i = idle(&s); let q = &mut i[0]; match case { 0 => { q.use_pressed = t == 2; q.jump_pressed = t == 200; q.mv.y = if t > 60 { 1.0 } else { 0.0 } } 1 => { if t < 6 { look_at(&s, 0, vec3(38.0, Y + 11.4, -4.0), q) } q.fire = t == 3; q.fire_pressed = t == 3; q.mv.x = 0.6 } _ => q.mv.y = if t < 60 { 1.0 } else { 0.2 } }
            let mut j = i.clone(); tick(&mut sb, &mut s, &mut i); cb.foresee(&mut c, 0, &mut j[0], false); c.step(&j); cb.foreseen(&mut c, 0, false); for k in 0..cb.springs.list.len() { cb.springs.list[k].kick = 0.0 }
            moved += (cb.go(0).busy != Busy::Free) as u32; let d = s.actors[0].mv.pos.distance(c.actors[0].mv.pos); worst = worst.max(d); far = far.max(s.actors[0].mv.pos.y - Y); assert!(d < 0.01, "case {case}, tick {t}: {d} m apart"); assert!(cb.go(0).near(&sb.go(0)), "case {case}, tick {t}: {:?} {:?}", cb.go(0), sb.go(0)); }
        println!("case {case}: worst {worst} m, {moved} ticks on line or hook, {far} m up"); assert!(if case == 2 { far > 6.0 } else { moved > 50 });
    }
}
#[test]
fn ticks_run_again_end_in_the_same_place_and_say_nothing() {
    let mut s = arena(&[vec3(0.4, 0.0, -6.6), vec3(300.0, 0.0, 300.0)]); let g = |z: f32| vec3(0.0, Y, z); let mut sb = Sandbox::with_sites(&mut s, Sites { lines: vec![LineSpot { a: g(-5.0), b: g(-75.0), on: [None; 2] }], ..Default::default() }, 1); play(&mut sb, &mut s, 80, |_, _, t, i| i[0].use_pressed = t == 2); assert!(sb.ride(0).is_some()); sb.ahead = Some(0);
    let keep = (sb.go(0), s.actors[0].clone(), s.tick, s.time); let mut ends = vec![]; for k in 0..4 { sb.set_go(&mut s, 0, &keep.0); s.actors[0] = keep.1.clone(); s.tick = keep.2; s.time = keep.3; s.events.clear(); let mut n = 0; for t in 0..40 { let mut i = idle(&s); i[0].mv.y = 1.0; i[0].jump_pressed = t == 25; let a = s.events.len(); sb.foresee(&mut s, 0, &mut i[0], k > 0); n += s.events.len() - a; s.step(&i); let a = s.events.len(); sb.foreseen(&mut s, 0, k > 0); n += s.events.len() - a } ends.push(s.actors[0].mv.pos); assert_eq!(n > 0, k == 0, "round {k}: {n} events") } assert!(ends.iter().all(|e| *e == ends[0]), "{ends:?}");
}
/// A seventh of a second under way, as over a real connection: once things calm down both agree again.
#[test]
fn a_slow_connection_catches_up() {
    let mut p = Pair::new(); let mut g = math::Rng::new(8); let mut way: std::collections::VecDeque<(usize, usize, Told)> = Default::default(); const LAG: usize = 9;
    for t in 0..3000 {
        let mut i = idle(&p.s); if t < 2200 { fool(&p.sb, &mut p.s, &p.sites, &mut g, t, &mut i) } if t == 1500 { let q = p.sb.fuel.tanks[0].mid(); p.sb.fuel.damage(&mut p.s, 0, None, 90.0, q, Vec3::X) } tick(&mut p.sb, &mut p.s, &mut i); p.s.events.clear();
        let mut a = p.s.actors.clone(); for (a, o) in a.iter_mut().zip(&p.c.actors) { a.ext_speed = o.ext_speed; a.ext_storm = o.ext_storm } p.c.actors = a; p.c.tick = p.s.tick; p.c.time = p.s.time; p.cb.coast_told(&mut p.c); for k in 0..p.rev.len() { let (r, q) = p.sb.told(k); if r != p.rev[k] { p.rev[k] = r; way.push_back((t + LAG, k, q)) } }
        while way.front().is_some_and(|w| w.0 <= t) { let (_, k, q) = way.pop_front().unwrap(); p.cb.set_told(&mut p.c, k, &q, LAG as f32 * DT) } if t > 2900 { p.alike(t) }
    }
}

/// A player is number 0 on his own machine, and whoever is 0 on the server gets his number: every record about a person has to find its place.
#[test]
fn records_about_people_change_places() {
    let p = Pair::new(); let sb = &p.sb; let people = p.s.actors.len() as u32; let mut about = 0;
    for k in 0..sb.told_len() { let Some(i) = sb.told_person(k) else { assert_eq!((sb.told_of(k, 1), sb.told_only(k)), (k, None)); continue }; about += 1;
        for to in 0..people { let q = sb.told_of(k, to); assert_eq!(sb.told_person(q), Some(to)); assert_eq!(sb.told_of(q, i), k, "and back"); assert_eq!(sb.told_only(q).is_some(), sb.told_only(k).is_some()) }
        assert_eq!(sb.told_of(k, people), k); if let Some(o) = sb.told_only(k) { assert_eq!(o, i) } }
    assert!(about > 0 && about % people == 0); assert_eq!(sb.told_person(sb.told_len()), None);
}
