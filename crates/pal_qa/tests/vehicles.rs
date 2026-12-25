//! Bots at the wheel in the city of the real island: from street to street, and out of the car at the end. 160 trips alone, 20 waves of eight drivers at once, 670 narrow places to get out.
//! The other island tests with vehicles stand on a stand-in island without the city.
use pal_core::{math::Rng, phys::Owner};
use pal_core::*;
use pal_qa::*;
use pal_sim::*;
use pal_vehicle::{bot::*, *};

/// The city's ground: docs/REGIONS.md, x 0..340, z -170..170.
fn in_city(p: Vec2) -> bool { (5.0..335.0).contains(&p.x) && (-165.0..165.0).contains(&p.y) }
/// Standing this long at the wheel while the driver still wants to go on counts as stuck.
const STUCK: u32 = 15 * 60;
struct Trip { kind: VehicleKind, from: Vec3, to: Vec3, end: DriveState, secs: f32, stood: u32, hurt: f32, left: f32, out: Out }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Out { /// stands free and can walk away
    Free, /// is still in the car after 3 s of pressing use
    StillIn, /// stands deeper than 15 cm in something
    Inside, /// cannot get 1.5 m away in any of 8 directions
    Trapped }

fn idle(s: &Sim) -> Vec<InputFrame> { s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }).collect() }
fn tick(v: &mut Vehicles, s: &mut Sim, i: InputFrame) { let mut all = idle(s); all[0] = i; tick_all(v, s, all) }
fn tick_all(v: &mut Vehicles, s: &mut Sim, mut all: Vec<InputFrame>) { v.before(s, &mut all); s.step(&all); v.after(s); s.events.clear(); for a in &mut s.actors { a.health = 100.0 } }

/// Presses use until the driver is out, then looks where he stands and whether he can walk away.
fn get_out(v: &mut Vehicles, s: &mut Sim) -> Out {
    for k in 0..180 { if v.aboard(0).is_none() { break } let yaw = s.actors[0].mv.yaw; tick(v, s, InputFrame { yaw, use_pressed: k % 30 == 0, use_held: k % 30 < 5, ..Default::default() }) }
    if v.aboard(0).is_some() { return Out::StillIn } for _ in 0..30 { let yaw = s.actors[0].mv.yaw; tick(v, s, InputFrame { yaw, ..Default::default() }) }
    let p = s.actors[0].mv.pos; let mut c = vec![]; s.phys.capsule_contacts(p + Vec3::Y * 0.5, p + Vec3::Y * 1.4, 0.35, &mut c, |o| o == Owner::Terrain); if c.iter().any(|c| c.depth > 0.15) { return Out::Inside }
    let mut far: f32 = 0.0; for d in 0..8 { let yaw = d as f32 * std::f32::consts::FRAC_PI_4; for _ in 0..60 { tick(v, s, InputFrame { yaw, mv: vec2(0.0, 1.0), ..Default::default() }); far = far.max(s.actors[0].mv.pos.distance(p)) } if far >= 1.5 { return Out::Free } }
    Out::Trapped
}

#[test] #[ignore] fn cars_in_the_city() {
    let mut c = Checks::new(); let (w, reg) = real_world(); let plan = real_plan(); let new = |seed: u64| { let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.events.clear(); s };
    let s0 = new(1); let map = DriveMap::build(&s0); let runs: usize = std::env::var("PAL_QA_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(if BOX { 160 } else { 4 });
    // points every 12 m along the city's roads where a car has room; the rest are counted: a street no car fits through is a finding too
    let mut at: Vec<(Vec3, f32)> = vec![]; let mut tight: Vec<Vec3> = vec![]; for r in &plan.roads { for q in r.pts.windows(2) { let (a, b) = (q[0], q[1]); let n = (a.distance(b) / 12.0).ceil().max(1.0) as usize; for k in 0..n { let p = a.lerp(b, k as f32 / n as f32); if !in_city(p) { continue } let g = vec3(p.x, s0.phys.ground(p.x, p.y), p.y); if map.room_at(g) == 2 { let d = b - a; at.push((g, (-d.x).atan2(-d.y))) } else { tight.push(g) } } } }
    println!("VEH-02 {} street points in the city with room for a car, {} without: {:.0?}", at.len(), tight.len(), &tight[..tight.len().min(40)]);
    let mut rng = Rng::new(77); let mut jobs = vec![]; let mut cut = 0; for _ in 0..runs * 40 { if jobs.len() >= runs || at.len() < 2 { break } let mut pick = || at[rng.u32() as usize % at.len()]; let (a, b) = (pick(), pick()); if !(60.0..450.0).contains(&a.0.distance(b.0)) { continue } if !map.reaches(a.0, b.0) { cut += 1; continue } jobs.push((if jobs.len() % 2 == 0 { VehicleKind::Truck } else { VehicleKind::Buggy }, a, b.0)) }
    let trips = seeds(0..jobs.len() as u64, |k| { let (kind, (from, yaw), to) = jobs[k as usize]; let mut s = new(k + 1); let mut v = Vehicles::new(&mut s, &[Spot { kind, pos: from, yaw }]); let mut t = Trip { kind, from, to, end: DriveState::Driving, secs: 0.0, stood: 0, hurt: 0.0, left: 0.0, out: Out::StillIn };
        if !v.board(&mut s, 0, 0, Some(0)) { return None } let (mut pl, mut d) = (Planner::new(), Driver::new(0, 1.0)); d.go(to, 9.0); let hp = v.cars[0].health; let mut still = 0;
        for n in 0..180 * 60 { pl.work(&map, 1500); let o = d.tick(&s, &v.cars[0], &map, &mut pl); t.end = o.state; t.secs = n as f32 / 60.0; if o.state != DriveState::Driving { break } tick(&mut v, &mut s, o.input); still = if v.cars[0].speed().abs() < 0.5 { still + 1 } else { 0 }; t.stood = t.stood.max(still) }
        let p = v.cars[0].middle(); t.left = vec2(p.x - to.x, p.z - to.z).length(); t.hurt = hp - v.cars[0].health; t.out = get_out(&mut v, &mut s); Some(t) });
    let none = trips.iter().filter(|t| t.is_none()).count(); let trips: Vec<Trip> = trips.into_iter().flatten().collect(); let n = trips.len().max(1) as f32; let count = |f: &dyn Fn(&Trip) -> bool| trips.iter().filter(|t| f(t)).count();
    println!("  {} trips, {cut} pairs without a way, {none} where nobody gets in: {} arrive, {} give up, {} still driving after 3 min; {} stood longer than 15 s; mean {:.0} s, {:.0} damage", trips.len(), count(&|t| t.end == DriveState::Arrived), count(&|t| matches!(t.end, DriveState::GetOut(_))), count(&|t| t.end == DriveState::Driving), count(&|t| t.stood > STUCK), trips.iter().map(|t| t.secs).sum::<f32>() / n, trips.iter().map(|t| t.hurt).sum::<f32>() / n);
    println!("  farthest from the goal at the end {:.0} m, {} farther than 12 m; longest stand {:.0} s\n  getting out: {} free, {} still in, {} inside something, {} cannot walk away", trips.iter().map(|t| t.left).fold(0.0, f32::max), count(&|t| t.left > 12.0), trips.iter().map(|t| t.stood).max().unwrap_or(0) as f32 / 60.0, count(&|t| t.out == Out::Free), count(&|t| t.out == Out::StillIn), count(&|t| t.out == Out::Inside), count(&|t| t.out == Out::Trapped));
    for t in trips.iter().filter(|t| t.end != DriveState::Arrived || t.stood > STUCK || t.out != Out::Free).take(40) { println!("  {:?} {:.0} -> {:.0}: {:?} after {:.0} s, {:.0} m left, stood {:.0} s, {:.0} damage, {:?}", t.kind, t.from, t.to, t.end, t.secs, t.left, t.stood as f32 / 60.0, t.hurt, t.out) }
    // ---- the same streets with the match's own parked cars and eight drivers at once, who meet at crossings
    let waves = seeds(0..(runs / 8).max(1) as u64, |k| { let mut s = Sim::new(w.clone(), reg, &SimConfig { seed: k + 1, bots: 7, ground_start: true }); s.storm.active = false; s.events.clear(); let parked: Vec<Spot> = spawn::plan_on(k + 1, &s, reg, &map).into_iter().filter(|p| in_city(vec2(p.pos.x, p.pos.z))).collect(); let mut rng = Rng::new(900 + k); let mut cars: Vec<Spot> = vec![]; let mut goals = vec![];
        for _ in 0..2000 { if cars.len() == 8 { break } let (a, b) = (at[rng.u32() as usize % at.len()], at[rng.u32() as usize % at.len()]); if a.0.distance(b.0) < 60.0 || cars.iter().chain(&parked).any(|c| c.pos.distance(a.0) < 10.0) || !map.reaches(a.0, b.0) { continue } cars.push(Spot { kind: if cars.len() % 2 == 0 { VehicleKind::Truck } else { VehicleKind::Buggy }, pos: a.0, yaw: a.1 }); goals.push(b.0) }
        let n = cars.len(); let here = parked.len(); cars.extend(parked); let mut v = Vehicles::new(&mut s, &cars); let mut pl = Planner::new(); let mut d: Vec<Option<Driver>> = (0..n).map(|i| v.board(&mut s, i as u32, i as u32, Some(0)).then(|| { let mut d = Driver::new(i as u32, 1.0); d.go(goals[i], 9.0); d })).collect(); let mut end = vec![(DriveState::Driving, 0.0f32); n]; let mut still = vec![(0u32, 0u32); n];
        for t in 0..240 * 60 { if end.iter().all(|e| e.0 != DriveState::Driving) { break } pl.work(&map, 1500); let mut all = idle(&s); for i in 0..n { let Some(d) = &mut d[i] else { continue }; let o = d.tick(&s, &v.cars[i], &map, &mut pl); all[i] = o.input; if end[i].0 == DriveState::Driving { end[i] = (o.state, t as f32 / 60.0); let q = &mut still[i]; q.0 = if v.cars[i].speed().abs() < 0.5 { q.0 + 1 } else { 0 }; q.1 = q.1.max(q.0) } } tick_all(&mut v, &mut s, all) }
        (k, here, (0..n).map(|i| (cars[i].kind, cars[i].pos, goals[i], end[i], still[i].1)).collect::<Vec<_>>()) });
    let all: Vec<_> = waves.iter().flat_map(|x| x.2.iter().map(move |t| (x.0, t))).collect(); let (met, came) = (all.len(), all.iter().filter(|t| t.1.3.0 == DriveState::Arrived).count()); println!("  eight at once, {:.0} parked cars in the city per match: {} of {} arrive, {} stood longer than 15 s", waves.iter().map(|x| x.1).sum::<usize>() as f32 / waves.len() as f32, all.iter().filter(|t| t.1.3.0 == DriveState::Arrived).count(), all.len(), all.iter().filter(|t| t.1.4 > STUCK).count());
    for (k, t) in all.iter().filter(|t| t.1.3.0 != DriveState::Arrived || t.1.4 > STUCK).take(20) { println!("  wave {k}: {:?} {:.0} -> {:.0}: {:?} after {:.0} s, stood {:.0} s", t.0, t.1, t.2, t.3.0, t.3.1, t.4 as f32 / 60.0) }
    // ---- getting out where it is narrow: on every metre in the city a car just fits on and something stands near, one in ten, a car in some direction
    let mut spots = vec![]; for x in 5..335 { for z in -165..165 { let (x, z) = (x as f32 + 0.5, z as f32 + 0.5); let g = vec3(x, s0.phys.ground(x, z), z); if map.room_at(g) == 1 { spots.push(g) } } } let all = spots.len(); let step = (all / (runs * 4).max(1)).max(1); let spots: Vec<Vec3> = spots.into_iter().step_by(step).collect();
    let outs = seeds(0..spots.len() as u64, |k| { let g = spots[k as usize]; let mut s = new(1); let mut v = Vehicles::new(&mut s, &[Spot { kind: if k % 2 == 0 { VehicleKind::Truck } else { VehicleKind::Buggy }, pos: g, yaw: k as f32 * 0.9 }]); if !v.board(&mut s, 0, 0, Some(0)) { return None } for _ in 0..60 { tick(&mut v, &mut s, InputFrame::default()) } let at = v.cars[0].middle(); Some((g, at, get_out(&mut v, &mut s), s.actors[0].mv.pos)) });
    let tried: Vec<_> = outs.iter().flatten().collect(); let of = |o: Out| tried.iter().filter(|t| t.2 == o).count(); println!("  getting out at narrow places, {} tried of {all}: {} free, {} still in, {} inside something, {} cannot walk away", tried.len(), of(Out::Free), of(Out::StillIn), of(Out::Inside), of(Out::Trapped)); for t in tried.iter().filter(|t| t.2 != Out::Free).take(20) { println!("  narrow {:.1}: car at {:.1}, driver at {:.1}: {:?}", t.0, t.1, t.3, t.2) }
    c.ok("VEH-02", "enough trips to judge", trips.len() * 2 >= runs && met >= runs / 2 && tried.len() >= runs, format!("{} alone, {met} together, {} narrow places", trips.len(), tried.len()));
    // limit: 160 of 160 alone and 159 of 160 together on 24 Dec; the same nine in ten that Vehicles' own island test asks for
    c.ok("VEH-02", "nine in ten arrive", count(&|t| t.end == DriveState::Arrived) * 10 >= trips.len() * 9 && came * 10 >= met * 9, format!("{} of {}, together {came} of {met}", count(&|t| t.end == DriveState::Arrived), trips.len()));
    // no limit to argue about: a driver put into a wall or locked in is a place without a way out
    c.ok("VEH-02", "everybody gets out and can walk away", count(&|t| t.out != Out::Free) == 0 && of(Out::Free) == tried.len(), format!("{} on the street, {} at narrow places do not", count(&|t| t.out != Out::Free), tried.len() - of(Out::Free))); c.done()
}
