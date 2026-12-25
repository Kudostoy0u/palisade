//! VEH-07: the skiff floats, drives, runs ashore gently and never becomes a car. Sea level is 0.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{drive, tune::spec, *};
use VehicleKind::*;

fn sea(h: impl Fn(f32, f32) -> f32, th: &[Thing]) -> (Sim, Vehicles) { let r = reg(); let mut s = arena_in(&r, world(&r, 4.0, h, true, th), &[vec3(300.0, 0.0, 0.0), vec3(320.0, 0.0, 80.0)]); let at = spot(&s, Skiff, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); assert!(v.board(&mut s, 0, 0, Some(0))); (s, v) }

/// The same without waves: the numbers of the hull are measured on calm water.
fn pond(h: impl Fn(f32, f32) -> f32, th: &[Thing]) -> (Sim, Vehicles) { let (s, mut v) = sea(h, th); v.waves = 0.0; (s, v) }
#[test] fn floats_level_and_still() {
    let (mut s, mut v) = sea(|_, _| -8.0, &[]); /* nobody aboard: no waves for her */ v.remove_all(&mut s); let at = spot(&s, Skiff, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); let p = v.cars[0].body.pos; hold(&mut v, &mut s, 1200, 0.0, 0.0, false); let c = &v.cars[0]; let o = c.body.origin(); println!("keel {:.3} m under the surface, up {:.4}, drift {:.3} m", -o.y, c.body.up().y, p.distance(c.body.pos)); assert!((-o.y - drive::DRAUGHT).abs() < 0.08 && c.body.up().y > 0.995 && p.distance(c.body.pos) < 0.1);
    // one crew each side of the boat makes no difference to the numbers, but a push does and settles again
    v.outside(&mut s, 0, 0.0, 0.0, vec3(2.0, 3.0, 0.0), None); hold(&mut v, &mut s, 600, 0.0, 0.0, false); assert!(v.cars[0].body.up().y > 0.995 && v.cars[0].body.vel.length() < 0.1);
    // with the crew aboard, on calm water: as level and as deep
    let (mut s, mut v) = pond(|_, _| -8.0, &[]); let p = v.cars[0].body.pos; for t in 0..1200 { hold(&mut v, &mut s, 1, 0.0, 0.0, false); let c = &v.cars[0]; let o = c.body.origin(); if t > 120 { assert!((-o.y - drive::DRAUGHT).abs() < 0.05 && c.body.up().y.acos().to_degrees() < 2.0 && p.distance(c.body.pos) < 0.2, "tick {t}: keel at {:.3}, up {:.4}, drift {:.3} m", o.y, c.body.up().y, p.distance(c.body.pos)) } }
}
#[test] fn numbers_on_water() {
    let sp = spec(Skiff); let (mut s, mut v) = pond(|_, _| -8.0, &[]); let mut t = 0; while v.cars[0].speed() < sp.top * 0.95 && t < 3000 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); t += 1 } hold(&mut v, &mut s, 600, 0.0, 1.0, false); let top = v.cars[0].speed(); let c = &v.cars[0]; println!("0 to 95 % {:.2} s, top {top:.2} of {}, plane {:.2}, origin {:.2}, nose {:.3}, x {:.2}", t as f32 / 60.0, sp.top, c.plane, c.body.origin().y, c.body.fwd().y, c.body.pos.x); assert!((top / sp.top - 1.0).abs() < 0.05); assert!(c.body.pos.x.abs() < 1.0);
    let a = v.cars[0].body.pos; let mut n = 0; while v.cars[0].speed() > 0.5 && n < 1200 { hold(&mut v, &mut s, 1, 0.0, -1.0, false); n += 1 } println!("stops in {:.1} m, {:.1} s", a.distance(v.cars[0].body.pos), n as f32 / 60.0); hold(&mut v, &mut s, 400, 0.0, -1.0, false); println!("reverse {:.2} of {}", -v.cars[0].speed(), sp.back); assert!((-v.cars[0].speed() / sp.back - 1.0).abs() < 0.05);
    let (mut s, mut v) = pond(|_, _| -8.0, &[]); hold(&mut v, &mut s, 400, 0.0, 1.0, false); let mut p = vec![]; let mut low = 1.0f32; for t in 0..1500 { hold(&mut v, &mut s, 1, 1.0, 1.0, false); if t > 200 { p.push(v.cars[0].body.pos) } low = low.min(v.cars[0].body.up().y) } let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p))); println!("full circle {:.1} m at {:.1} m/s, least up {low:.3}", hi.x - lo.x, v.cars[0].body.vel.length()); assert!(low > 0.9 && hi.x - lo.x < 45.0); assert!(v.cars[0].body.pos.x > 0.0, "turned the wrong way");
}
#[test] fn runs_ashore_and_stays_there() {
    // beaches from flat to steep, and a cliff
    for (name, rise) in [("flat beach", 0.05), ("beach", 0.15), ("steep", 0.4), ("cliff", 3.0)] { let shore = -90.0; let h = move |_: f32, z: f32| ((shore - z) * rise).clamp(-6.0, 60.0); let (mut s, mut v) = sea(h, &[]); let mut high = 0.0f32; let mut up = 1.0f32; let mut far = 0.0f32;
        for _ in 0..1500 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); let c = &v.cars[0]; let o = c.body.origin(); high = high.max(o.y - s.phys.ground(o.x, o.z).max(0.0)); up = up.min(c.body.up().y); far = far.max(shore - c.body.pos.z) } let at = v.cars[0].body.pos;
        println!("{name:<10}: {far:5.1} m past the water line, at most {high:.2} m in the air, least up {up:.2}, then {:.2} m/s, health {:.0}", v.cars[0].body.vel.length(), v.cars[0].health); assert!(high < 0.8, "{name}: launched {high}"); assert!(far < 3.0, "{name}: drove {far} m inland"); assert!(v.cars[0].body.vel.length() < 0.3);
        for _ in 0..600 { hold(&mut v, &mut s, 1, 1.0, 1.0, false); } assert!(shore - v.cars[0].body.pos.z < far + 0.5, "{name}: creeps inland"); if rise < 1.0 { assert!(v.cars[0].body.pos.distance(at) < 3.0, "{name}: creeps over land") } hold(&mut v, &mut s, 1500, 0.0, -1.0, false); let back = v.cars[0].body.pos.z - at.z; println!("            25 s of reverse: {back:.1} m back"); assert!(back > 20.0 || rise > 1.0, "{name}: cannot get off again") }
}
#[test] fn over_a_sandbank_and_into_a_rock() {
    let (mut s, mut v) = pond(|_, z| if (z + 60.0).abs() < 5.0 { -0.1 } else { -5.0 }, &[("block", vec3(0.0, 3.0, -120.0), 0.0, 0.0)]); let mut high = 0.0f32; for _ in 0..900 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); let c = &v.cars[0]; high = high.max(c.body.origin().y); 
        // QA yes 24 Dec: past the corner with the whole hull, never through (the rock is 6 m wide)
        assert!(c.body.pos.z > -120.0 || c.body.pos.x.abs() > 3.5, "through the rock at {}", c.body.pos) } println!("bank: {high:.2} m up, ends at {} with {:.0} health", v.cars[0].body.pos, v.cars[0].health); assert!(high < 1.2);
}
#[test] fn cars_drown() {
    for k in [Truck, Buggy] { let r = reg(); let mut s = arena_in(&r, world(&r, 4.0, |_, z| (2.0 + z * 0.12).max(-6.0), true, &[]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); v.board(&mut s, 0, 0, Some(0)); let ev = hold(&mut v, &mut s, 900, 0.0, 1.0, false); let c = &v.cars[0]; println!("{k:?}: stalls {:.2} m deep at {}", c.wade, c.body.pos); assert!(c.flooded && !c.engine && v.hud(0).is_some_and(|h| h.flooded)); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::EngineStall { .. })), 1); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::Splash { .. })), 1); assert!(c.wade < 6.5) }
}
/// Under power the bow rises first, then she comes onto the plane and levels out; without gas she settles by the head. In a bend she leans inwards and slides outwards.
#[test] fn bow_up_then_on_the_plane() {
    let deg = |c: &Car| c.body.fwd().y.asin().to_degrees(); let stern = |c: &Car| -c.body.at(vec3(-0.6, 0.0, 2.3)).y.max(c.body.at(vec3(0.6, 0.0, 2.3)).y); let screw = |c: &Car| -c.body.at(drive::SCREW).y;
    // 1. pulling away: up to about 6 degrees at 5 to 8 m/s, 2.5 to 3 on the plane
    let (mut s, mut v) = pond(|_, _| -8.0, &[]); let rest = (deg(&v.cars[0]), stern(&v.cars[0])); let mut hump = (0.0f32, 0.0); let mut under = 9.0f32; for _ in 0..600 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); let c = &v.cars[0]; if deg(c) > hump.0 { hump = (deg(c), c.speed()) } under = under.min(screw(c)) }
    // 2. steady running: how deep the stern is
    let (mut top, mut deep) = (0.0f32, 9.0f32); for _ in 0..600 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); let c = &v.cars[0]; top += deg(c) / 600.0; deep = deep.min(stern(c)); under = under.min(screw(c)) }
    // 3. the gas goes, or the brake comes: a short nod
    let nod = |y: f32, screw_under: &mut f32| { let (mut s, mut v) = pond(|_, _| -8.0, &[]); hold(&mut v, &mut s, 900, 0.0, 1.0, false); let mut n = (0.0f32, 0.0, 0); for _ in 0..480 { let y = if v.cars[0].speed() > 0.5 { y } else { 0.0 }; hold(&mut v, &mut s, 1, 0.0, y, false); let c = &v.cars[0]; if deg(c) < n.0 { n.0 = deg(c); n.1 = c.speed() } n.2 += (deg(c) < -0.7) as u32; *screw_under = screw_under.min(screw(c)) } (n, deg(&v.cars[0])) }; let off = nod(0.0, &mut under); let brake = nod(-1.0, &mut under);
    // 4. a bend: she leans inward and keeps the bow up
    let (mut s, mut v) = pond(|_, _| -8.0, &[]); hold(&mut v, &mut s, 600, 0.0, 1.0, false); let (mut lean, mut slip, mut bow) = (0.0, 0.0, 0.0); for t in 0..360 { hold(&mut v, &mut s, 1, 1.0, 1.0, false); let c = &v.cars[0]; under = under.min(screw(c)); if t >= 180 { let b = &c.body; let l = b.rot.inverse() * b.vel; lean += -(b.rot * Vec3::X).y.asin().to_degrees() / 180.0; slip += (-l.x).atan2(-l.z).to_degrees() / 180.0; bow += deg(c) / 180.0 } }
    println!("trim: at rest {:.1} degrees, stern {:.2} m deep; bow {:.1} up at {:.1} m/s; on the plane {top:.1}, stern {deep:.2} m deep at least; gas off {:.1} at {:.1} m/s for {:.1} s, then {:.1}; brake {:.1} at {:.1} m/s for {:.1} s; full right at {:.1} m/s: leans {lean:.1} inward, bow {bow:.1} up, slides {slip:.1} outward; screw never less than {under:.2} m under", rest.0, rest.1, hump.0, hump.1, off.0.0, off.0.1, off.0.2 as f32 / 60.0, off.1, brake.0.0, brake.0.1, brake.0.2 as f32 / 60.0, v.cars[0].body.vel.length());
    assert!((5.0..7.0).contains(&hump.0) && (5.0..8.0).contains(&hump.1), "{hump:?}"); assert!((2.5..3.05).contains(&top), "{top}"); assert!(deep >= 0.20 && under > 0.0, "{deep} {under}");
    for (n, end) in [off, brake] { assert!((-3.0..-1.2).contains(&n.0) && n.2 < 180 && end.abs() < 0.8, "{n:?} {end}") } assert!((6.0..16.0).contains(&lean) && bow > 1.0 && (5.0..35.0).contains(&slip));
}
/// Waves lift her and throw a little spray at speed, but she never flies, gains nothing from nowhere and hurts nobody; with nobody aboard she lies still.
#[test] fn rides_the_waves() {
    let mut most = 0.0f32; for deep in 0..40 { for k in 0..400 { most = most.max(drive::swell(k as f32 * 0.7, k as f32 * -1.3, 8.0, deep as f32 * 0.37).abs()) } } assert!((0.05..0.08).contains(&most) && drive::swell(3.0, 4.0, 0.4, 5.0) == 0.0, "{most}");
    for (name, x, y) in [("lying", 0.0, 0.0), ("slow", 0.0, 0.3), ("full ahead", 0.0, 1.0), ("circles", 1.0, 1.0)] { let (mut s, mut v) = sea(|_, _| -8.0, &[]); hold(&mut v, &mut s, 420, x, y, false); let mut t = Thrown::default(); let (mut lo, mut hi, mut out, mut air) = (9.0f32, -9.0f32, 0, 0.0f32); let mut spray = vec![]; let n = 3600;
        for _ in 0..n { let ev = hold(&mut v, &mut s, 1, x, y, false); let c = &v.cars[0]; assert!(t.see(c, &s).is_none(), "{name}: thrown"); let h = c.body.origin().y; lo = lo.min(h); hi = hi.max(h); air = air.max(c.air); if c.body.at(drive::STEM).y > 0.12 { out += 1 } for e in &ev { if let GameEvent::Vehicle(VehicleEvent::Splash { speed, .. }) = e { spray.push(*speed) } } }
        println!("{name:<10}: keel {lo:.2} to {hi:.2} m, bow clear of the water {:.0} %, longest in the air {air:.2} s, {} sprays a minute up to {:.1} m/s, +{:.1} from nowhere, crew {:.0}", out as f32 * 100.0 / n as f32, spray.len(), spray.iter().fold(0.0f32, |a, b| a.max(*b)), t.most, s.actors[0].health);
        assert!(hi < 0.75 && air < 0.5 && s.actors[0].health == 100.0 && v.cars[0].health == spec(Skiff).health); if name == "full ahead" { assert!((4..60).contains(&spray.len()), "{} sprays", spray.len()) } if name == "lying" { assert!(spray.is_empty() && hi - lo > 0.04) } }
}
/// Moored and empty she rocks on the waves, in the picture only: at most 5 cm and 2 degrees, asleep all the time, and without a jump when somebody gets in or out.
#[test] fn rocks_at_her_mooring() {
    // the angle between two attitudes, rad, exact for the smallest ones too
    let off = |a: Quat, b: Quat| (a * Vec3::Y).distance(b * Vec3::Y).max((a * Vec3::Z).distance(b * Vec3::Z));
    let (mut s, _) = sea(|_, _| -8.0, &[]); let at = spot(&s, Skiff, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); hold(&mut v, &mut s, 400, 0.0, 0.0, false); assert!(v.cars[0].asleep); let look = |v: &Vehicles, a: f32| { let l = v.look(0, a).expect("a boat"); (l.pos, l.rot) }; let rest = (v.cars[0].body.origin(), v.cars[0].body.rot); let (hash, snap) = (v.hash(), v.snapshots[0].pos);
    let (mut lo, mut hi, mut tilt, mut step, mut turn) = (9.0f32, -9.0f32, 0.0f32, 0.0f32, 0.0f32); let mut was = look(&v, 1.0); for _ in 0..3600 { hold(&mut v, &mut s, 1, 0.0, 0.0, false); let l = look(&v, 1.0); let start = look(&v, 0.0); assert!(start.0.distance(was.0) < 1e-4 && off(start.1, was.1) < 1e-4, "a gap between two ticks: {} m, {} rad", start.0.distance(was.0), off(start.1, was.1)); lo = lo.min(l.0.y - rest.0.y); hi = hi.max(l.0.y - rest.0.y); tilt = tilt.max((l.1 * Vec3::Y).distance(rest.1 * Vec3::Y).to_degrees()); step = step.max(l.0.distance(was.0)); turn = turn.max(off(l.1, was.1).to_degrees()); was = l }
    assert!(v.cars[0].asleep && v.hash() == hash && v.snapshots[0].pos == snap, "the simulation moved"); assert!(lo < -0.01 && hi > 0.01 && lo >= -0.05 && hi <= 0.05 && (0.3..2.0).contains(&tilt), "{lo} {hi} {tilt}");
    // in, and out again: no tick moves the picture much more than the waves themselves do
    let (mut jump, mut twist) = (0.0f32, 0.0f32); assert!(v.board(&mut s, 0, 0, Some(0))); for t in 0..900 { let mut i = idle(&s); i[0].use_pressed = t == 400; tick(&mut v, &mut s, &mut i); let l = look(&v, 1.0); jump = jump.max(l.0.distance(was.0)); twist = twist.max(off(l.1, was.1).to_degrees()); was = l } assert!(v.aboard(0).is_none());
    println!("moored: {:.1} to {:.1} cm, {tilt:.1} degrees, at most {:.2} cm and {turn:.2} degrees a tick; getting in and out {:.2} cm and {twist:.2} degrees", lo * 100.0, hi * 100.0, step * 100.0, jump * 100.0); assert!(jump < 0.012 && twist < 0.25, "{jump} {twist}");
}
/// Running onto the sand slowly costs nothing; faster she slides up it and stops.
#[test] fn a_soft_landing() {
    for rise in [0.05f32, 0.15, 0.4] { for fast in [3.0f32, 4.5, 6.0, 12.0] { let (mut s, mut v) = sea(move |_, z| ((-90.0 - z) * rise).clamp(-6.0, 60.0), &[]); for _ in 0..3600 { let on = v.cars[0].speed() < fast; hold(&mut v, &mut s, 1, 0.0, if on { 1.0 } else { 0.0 }, false); let b = v.cars[0].body.at(drive::STEM); if s.phys.ground(b.x, b.z) > b.y - 0.02 { break } } let at = v.cars[0].speed(); hold(&mut v, &mut s, 300, 0.0, 0.0, false); let c = &v.cars[0]; println!("beach {rise}: touches at {at:.1} m/s, stops {:.1} m past the water line, boat {:.0}, crew {:.0}", -90.0 - c.body.pos.z, c.health, s.actors[0].health); assert!(c.body.vel.length() < 0.35, "{}", c.body.vel); if fast <= 6.0 { assert!(c.health == spec(Skiff).health && s.actors[0].health == 100.0, "damage at {at:.1} m/s") } } }
}
/// Six real beaches of the island, forward held from full speed: she comes to rest with the bow on the sand, at most one length past the water line, and Back has her afloat again within 8 s.
#[test] fn ashore_on_the_island() {
    let r = common::island_meshes(); let w = std::sync::Arc::new(pal_world::generate(1, &r)); let new = || { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; s.events.clear(); s }; let base = new(); let mut at: Vec<Spot> = vec![];
    for seed in 1..=24 { for p in spawn::plan(seed, &base, &r) { if p.kind == Skiff && at.iter().all(|a| a.pos.distance(p.pos) > 100.0) && line(&base, p.pos, -math::yaw_dir(p.yaw)).is_some_and(|l| l < 40.0) { at.push(p) } } } println!("{} beaches", at.len()); let mut seen = 0; let mut bad = vec![];
    for p in &at { let mut s = new(); let sea = math::yaw_dir(p.yaw); let Some(out) = (30..90).rev().map(|d| p.pos + sea * d as f32).find(|q| (0..60).all(|k| { let q = q.lerp(p.pos, k as f32 / 60.0); s.water_level(q.x, q.z).is_some_and(|l| l - s.phys.ground(q.x, q.z) > 0.4) })) else { continue }; seen += 1;
        let mut v = Vehicles::new(&mut s, &[Spot { kind: Skiff, pos: out, yaw: p.yaw + std::f32::consts::PI }]); assert!(v.board(&mut s, 0, 0, Some(0))); let mut fast = 0.0f32; let mut rest = 0; let mut t = 0; while rest < 60 && t < 3000 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); fast = fast.max(v.cars[0].speed()); rest = if v.cars[0].body.vel.length() < 0.15 { rest + 1 } else { 0 }; t += 1 }
        let b = v.cars[0].body; let stem = b.at(vec3(0.0, 0.0, -2.6)); let past = inland(&s, stem, -b.fwd()); let (_, q) = v.cars[0].between(1.0); let side = (q * Vec3::X).y.asin().to_degrees() - (b.rot * Vec3::X).y.asin().to_degrees(); let ashore = b.up().y; let hurt = spec(Skiff).health - v.cars[0].health; let mut back = None; for t in 0..1200 { hold(&mut v, &mut s, 1, 0.0, -1.0, false); let c = &v.cars[0]; let o = c.body.origin(); if s.water_level(o.x, o.z).is_some_and(|l| l - s.phys.ground(o.x, o.z) > drive::DRAUGHT + 0.05) { back = Some(t as f32 / 60.0); break } }
        println!("ashore at [{:.0}, {:.0}]: {fast:.1} m/s, bow {past:.1} m past the water line, up {ashore:.2}, leaning {side:.1} degrees, {hurt:.0} damage, afloat again after {back:.1?} s", b.pos.x, b.pos.z); if past > 5.3 || back.is_none_or(|t| t > 8.0) || rest < 60 { bad.push(p.pos) } }
    assert!(seen >= 6, "only {seen} beaches"); assert!(bad.is_empty(), "{bad:.0?}");
}
/// Metres from `p` along `d` to the water line, if there is one within 60 m; and how far `p` lies on land, looking back along `d`.
fn line(s: &Sim, p: Vec3, d: Vec3) -> Option<f32> { (0..240).map(|k| k as f32 * 0.25).find(|t| { let q = p + d * *t; s.water_level(q.x, q.z).is_none_or(|l| s.phys.ground(q.x, q.z) >= l) }) }
fn inland(s: &Sim, p: Vec3, d: Vec3) -> f32 { (0..240).map(|k| k as f32 * 0.25).find(|t| { let q = p + d * *t; s.water_level(q.x, q.z).is_some_and(|l| s.phys.ground(q.x, q.z) < l) }).unwrap_or(60.0) }
/// A bank just under the surface: she slides over it slowly or sticks, never at full speed.
#[test] fn a_bank_under_the_surface() {
    for (deep, wide) in [(0.05f32, 12.0f32), (0.1, 12.0), (0.2, 12.0), (0.2, 24.0)] { let (mut s, mut v) = pond(move |_, z| if (z + 60.0).abs() < wide * 0.5 { -deep } else { -5.0 }, &[]); let mut off = None; for _ in 0..1200 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); if off.is_none() && v.cars[0].body.pos.z < -60.0 - wide * 0.5 + 1.0 { off = Some(v.cars[0].speed()) } } println!("bank {deep} m under, {wide} m wide: leaves it at {off:.1?} m/s, ends at {:.0}", v.cars[0].body.pos.z); assert!(off.is_none_or(|v| v < spec(Skiff).top * 0.6), "{off:?}"); if off.is_none() { let a = v.cars[0].body.pos; hold(&mut v, &mut s, 900, 0.0, -1.0, false); assert!(v.cars[0].body.pos.z > a.z + 6.0, "stuck on the bank") } }
}
/// Beached and empty: somebody on foot pushes her off from the bow with the use key; from the stern he boards her.
#[test] fn pushed_off_the_beach() {
    let (mut s, mut v) = sea(|_, z| ((-60.0 - z) * 0.12).clamp(-6.0, 60.0), &[]); hold(&mut v, &mut s, 900, 0.0, 1.0, false); for t in 0..120 { let mut i = idle(&s); i[0].use_pressed = t == 60; tick(&mut v, &mut s, &mut i) } assert!(v.aboard(0).is_none()); let from = v.cars[0].body.pos; let mut pushes = 0; let mut verbs = std::collections::BTreeSet::new(); let mut secs = None;
    // he walks along beside the bow, as a player would
    for t in 0..3600 { let b = v.cars[0].body; let at = b.at(vec3(-1.5, 0.0, -1.6)); s.actors[0].mv.pos = vec3(at.x, s.phys.ground(at.x, at.z), at.z); s.actors[0].mv.vel = Vec3::ZERO; let mut i = idle(&s); let to = v.cars[0].middle() - s.actors[0].mv.pos; i[0].yaw = math::dir_to_yaw_pitch(to.normalize()).0; let o = s.actors[0].offer.filter(|o| o.enabled); if let Some(o) = o.filter(|_| t > 10) { verbs.insert(o.verb); if o.verb == "Drive" { secs = Some(t as f32 / 60.0); break } } i[0].use_held = o.is_some_and(|o| o.verb == "Push off"); i[0].use_pressed = i[0].use_held && t % 60 == 0; let was = s.used.len(); tick(&mut v, &mut s, &mut i); pushes += (s.used.len() > was) as u32 }
    println!("pushed {:.1} m in {secs:.1?} s, {pushes} pushes, offers {verbs:?}, afloat {:.2} m deep", from.distance(v.cars[0].body.pos), -v.cars[0].body.origin().y); assert!(verbs.contains("Push off") && secs.is_some_and(|t| t < 40.0));
    for t in 0..10 { let mut i = idle(&s); i[0].use_pressed = t == 5; i[0].use_held = t >= 5; tick(&mut v, &mut s, &mut i) } if v.aboard(0).is_none() { assert!(v.board(&mut s, 0, 0, Some(0))) } let a = v.cars[0].body.pos; hold(&mut v, &mut s, 300, 0.0, -1.0, false); assert!(a.distance(v.cars[0].body.pos) > 5.0, "she still sits on the sand");
}
