//! Nobody lies on side or roof for longer than five seconds: the key, the automatic turn, and what they may not do to anybody.
mod common;
use common::*;
use pal_build::{Placement, SlotKey};
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{drive, tune::spec, *};
use std::{sync::{Arc, OnceLock}, time::Instant};
use VehicleKind::*;

fn recovers(ev: &[GameEvent]) -> usize { vehicle(ev, |e| matches!(e, VehicleEvent::Recover { .. })) }
/// One vehicle at the origin with actor 0 at the wheel, laid down with this roll (1.57 on its left side, 3.14 on its roof).
fn laid(w: impl FnOnce(&MeshRegistry) -> WorldData, k: VehicleKind, yaw: f32, roll: f32, up: f32, people: &[Vec3]) -> (Sim, Vehicles) {
    let r = reg(); let mut at = vec![vec3(30.0, 0.0, 0.0)]; at.extend(people); at.push(vec3(80.0, 0.0, 80.0)); let mut s = arena_in(&r, w(&r), &at); let p = spot(&s, k, 0.0, 0.0, yaw); let mut v = Vehicles::new(&mut s, &[p]); assert!(v.board(&mut s, 0, 0, Some(0)));
    let b = &mut v.cars[0].body; b.rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll); b.pos.y += up; b.vel = Vec3::ZERO; (s, v)
}
fn flat(r: &MeshRegistry) -> WorldData { world(r, 32.0, |_, _| Y, true, &[]) }

/// Turned back by itself with somebody inside, never when empty; and it looks like a turn: no jump from one tick to the next.
#[test] fn by_itself_when_somebody_is_inside() {
    for k in [Truck, Buggy] { for roll in [1.57, -1.57, 3.14] {
        let (mut s, mut v) = laid(flat, k, 0.3, roll, 0.9, &[]); let mut lie = Lying::default(); let mut most = (0.0f32, 0.0f32); let mut was = (v.cars[0].body.pos, v.cars[0].body.rot); let mut n = 0;
        for _ in 0..480 { let turning = v.cars[0].turning.is_some(); n += recovers(&hold(&mut v, &mut s, 1, 0.0, 0.0, false)); let c = &v.cars[0]; lie.see(c, s.water_level(c.body.pos.x, c.body.pos.z)); if turning || c.turning.is_some() { most = (most.0.max(c.body.rot.angle_between(was.1).to_degrees()), most.1.max(c.body.pos.distance(was.0))) } was = (c.body.pos, c.body.rot) }
        let c = &v.cars[0]; println!("{k:?} roll {roll}: {n} turns, lay {:.2} s, at most {:.1} degrees and {:.3} m a tick, up {:.2}", lie.most, most.0, most.1, c.body.up().y); assert!(c.body.up().y > 0.97 && lie.most < LONGEST && n <= 1 && most.0 < 10.0 && most.1 < 0.12);
        // nobody inside: it stays as it is
        let (mut s, mut v) = laid(flat, k, 0.3, 3.14, 0.9, &[]); hold(&mut v, &mut s, 60, 0.0, 0.0, false); play(&mut v, &mut s, 1, |_, _, _, i| i[0].use_pressed = true); assert!(v.aboard(0).is_none()); let ev = hold(&mut v, &mut s, 600, 0.0, 0.0, false); assert!(recovers(&ev) == 0 && v.cars[0].body.up().y < 0.45);
    } }
}
/// It tips over the edge of its own wheels and comes down on its springs with weight: the lower wheels stay on the ground from its side on, it sinks in, rocks and stands.
#[test] fn heavy_over_its_own_wheels() {
    for k in [Truck, Buggy] { for roll in [1.57, -1.57, 3.14, -2.9] { let (mut s, mut v) = laid(flat, k, 0.3, 0.0, 0.0, &[]); hold(&mut v, &mut s, 120, 0.0, 0.0, false); let rest = v.cars[0].body.pos.y;
        let (mut s, mut v) = laid(flat, k, 0.3, roll, 0.9, &[]); let (mut gap, mut high, mut ys, mut began) = (0.0f32, 0.0f32, vec![], false); for _ in 0..600 { let key = !began && roll.abs() < 2.0; hold(&mut v, &mut s, 1, 0.0, 0.0, key); let c = &v.cars[0]; if c.turning.is_some() { began = true; high = high.max(c.body.pos.y - rest); if c.body.up().y > -0.05 { gap = gap.max(wheels_over(c, Y).0) } } else if began { ys.push(c.body.pos.y - rest) } }
        let sinks = -ys.iter().copied().fold(0.0, f32::min); let after = &ys[ys.iter().position(|y| *y <= -sinks + 1e-4).unwrap_or(0)..]; let rocks = after.windows(3).filter(|w| w[1] >= w[0] && w[1] > w[2] && w[1] > 0.005).count(); let c = &v.cars[0];
        println!("{k:?} roll {roll}: turned {began}, highest {high:.2} m over rest, lower wheels at most {:.0} cm off the ground, sinks {:.1} cm, rocks {rocks} times, up {:.2}", gap * 100.0, sinks * 100.0, c.body.up().y);
        assert!(c.body.up().y > 0.97); if !began { assert!(k == Buggy && roll.abs() < 2.0); continue } assert!(gap < 0.10 && high < 0.94 && rocks <= 2); if k == Truck { assert!((0.06..=0.10).contains(&sinks) && rocks >= 1) } } }
}
/// Being helped up never takes it anywhere worse: not over an edge, off a bridge or a pier, into water, onto somebody's building or onto anybody, whichever team. It takes the other side then, or turns on the spot.
#[test] fn only_onto_good_ground() {
    // how far from the middle to each side the ground is good
    let mut rolled = [0, 0]; for k in [Truck, Buggy] { for roll in [3.14f32, -3.0, 1.57, -1.57] { for (what, left, right) in [("open", 99.0f32, 99.0f32), ("edge left", 2.4, 99.0), ("edge right", 99.0, 2.4), ("ridge", 2.4, 2.4), ("bridge", 2.6, 2.6), ("pier", 2.6, 99.0), ("water left", 2.4, 99.0), ("water both", 2.4, 2.4), ("wall left", 2.4, 99.0), ("walls both", 2.4, 2.4), ("built floor", 2.4, 2.4), ("mate left", 1.9, 99.0), ("foe right", 99.0, 1.9), ("people both", 1.9, 1.9)] {
        let edge = matches!(what, "edge left" | "edge right" | "ridge"); let deck = matches!(what, "bridge" | "pier"); let wet = what.starts_with("water"); let who: &[f32] = match what { "mate left" => &[-1.9], "foe right" => &[1.9], "people both" => &[-1.9, 1.9], _ => &[] }; let people: Vec<Vec3> = who.iter().map(|x| vec3(*x, 0.0, 0.0)).collect();
        // the deck is a row of blocks, 4 m high, over low ground
        let mut things: Vec<Thing> = vec![]; if deck { for z in -8..=8 { for x in if what == "pier" { [0.0f32, 6.0, 12.0] } else { [0.0, 0.0, 0.0] } { if things.iter().any(|t| t.1.x == x && t.1.z == z as f32) { continue } things.push(("block", vec3(x, 0.0, z as f32), 0.0, 0.0)) } } }
        let ground = |x: f32, _: f32| { let far = if x < 0.0 { -x > left } else { x > right }; if edge && far { Y - 6.0 } else if wet && far { Y - 0.5 } else { Y } }; let make = |r: &MeshRegistry| { let mut w = world(r, 0.5, ground, true, &things); if wet { w.water.push(WaterBody { center: Vec2::ZERO, half: Vec2::splat(900.0), level: Y - 0.1 }) } w };
        let (mut s, mut v) = laid(make, k, 0.0, roll, 0.9, &people); if deck { v.cars[0].body.pos.y = Y + 4.0 + 1.3 } if what == "mate left" { friends(&mut v) }
        let mut put = |key: SlotKey| { let id = s.build.place(&Placement { key, rot: 0, valid: true }, Resource::Wood, 1, &mut s.phys); if let Some(p) = id.and_then(|i| s.build.pieces.get_mut(&i)) { p.built = 1.0 } };
        if what.starts_with("wall") { put(SlotKey::wall(ivec3(0, 1, 0), 1)); if what == "walls both" { put(SlotKey::wall(ivec3(0, 1, 0), 3)) } v.cars[0].body.pos += vec3(2.5, 0.0, 2.5) } if what == "built floor" { for k in -2..=1 { for key in [SlotKey::wall(ivec3(k, 1, -2), 0), SlotKey::wall(ivec3(k, 1, 1), 2), SlotKey::wall(ivec3(-2, 1, k), 1), SlotKey::wall(ivec3(1, 1, k), 3)] { put(key) } } for x in -2..=1 { for z in -2..=1 { put(SlotKey::flat(PieceKind::Floor, ivec3(x, 2, z))) } } v.cars[0].body.pos.y = 8.0 + 1.4 }
        let at = v.cars[0].body.pos; let mut from = None; let mut way = 0.0f32; let mut low = 0.0f32; let mut hurt = 0; let mut swum = false; for _ in 0..600 { let key = from.is_none() && roll.abs() < 2.0; let ev = hold(&mut v, &mut s, 1, 0.0, 0.0, key); hurt += ev.iter().filter(|e| matches!(e, GameEvent::Damage { .. })).count(); let c = &v.cars[0]; if from.is_none() && c.turning.is_some() { from = c.turning.map(|t| t.1) } if let Some(f) = from { let d = c.body.pos.x - f.x; if d.abs() > way.abs() { way = d } low = low.max(f.y - c.body.pos.y); swum |= s.water_level(c.body.pos.x, c.body.pos.z).is_some_and(|l| c.body.origin().y < l - 0.1) } }
        let c = &v.cars[0]; let base = if deck { Y + 4.0 } else if what == "built floor" { 8.0 } else { Y }; let y = c.body.origin().y; println!("{k:?} roll {roll} {what}: {} moved {way:.1} m, stands at {:.1} m, {:.2} m over the ground it lay on, up {:.2}", if from.is_some() { "turned," } else { "fell back by itself," }, c.body.pos.x, y - base, c.body.up().y);
        assert!(c.body.up().y > 0.9 && y > base - 0.35 && hurt == 0 && !swum, "{what}: {at} -> {}", c.body.pos); if from.is_some() { rolled[(way.abs() > 1.2) as usize] += 1; assert!(way < right && -way < left, "{what}: moved {way:.1}"); if left < 9.0 && right < 9.0 { assert!(way.abs() < 0.6, "{what}: moved {way:.1}") } if roll.abs() > 2.0 && left.max(right) > 9.0 { assert!(way.abs() > 2.0, "{what}: does not take the free side") } }
    } } } println!("{} rolled over, {} turned on the spot", rolled[1], rolled[0]); assert!(rolled[0] > 8 && rolled[1] > 8);
}
/// b) Between two walls that are closer together than it is wide. Upright it fits in nowhere there, so it has to come down beside them.
#[test] fn between_walls_too_close_for_it() {
    for k in [Truck, Buggy] { let sp = spec(k); let gap = sp.size.y + 0.06; let x = gap * 0.5 + 0.5; let wall: Vec<Thing> = [-x, x].iter().map(|x| ("block", vec3(*x, 0.0, 0.0), std::f32::consts::FRAC_PI_2, 0.0)).collect();
        let (mut s, mut v) = laid(|r| world(r, 32.0, |_, _| Y, true, &wall), k, 0.0, 1.57, 0.25, &[]); let mut lie = Lying::default(); let mut n = 0; for _ in 0..480 { n += recovers(&hold(&mut v, &mut s, 1, 0.0, 0.0, false)); lie.see(&v.cars[0], None) }
        let c = &v.cars[0]; println!("{k:?} in a gap of {gap:.2} m: lay {:.2} s, {n} turns, stands at {} up {:.2}, stranded {}", lie.most, c.body.pos, c.body.up().y, v.stranded); assert!(c.body.up().y > 0.9 && lie.most < LONGEST && v.stranded == 0 && v.aboard(0).is_some()); }
}
/// Shut in on all sides with no room to stand upright: the driver gets out and stands beside it. Never locked in.
#[test] fn nowhere_to_stand() {
    let (gap, end) = (spec(Buggy).size.y + 0.06, 3.4); let x = gap * 0.5 + 0.5; let q = std::f32::consts::FRAC_PI_2; let mut wall: Vec<Thing> = vec![]; for y in [0.0, 4.0, 8.0] { for s in [-1.0, 1.0] { wall.push(("block", vec3(x * s, y, -3.0), q, 0.0)); wall.push(("block", vec3(x * s, y, 3.0), q, 0.0)); wall.push(("block", vec3(0.0, y, (end + 0.5) * s), 0.0, 0.0)) } }
    let (mut s, mut v) = laid(|r| world(r, 32.0, |_, _| Y, true, &wall), Buggy, 0.0, 1.57, 0.25, &[]); let mut out = None; for t in 0..480 { hold(&mut v, &mut s, 1, 0.0, 0.0, false); if out.is_none() && v.aboard(0).is_none() { out = Some(t) } }
    let c = &v.cars[0]; let a = &s.actors[0]; let q = (c.body.rot.inverse() * (a.mv.pos + Vec3::Y * 0.9 - c.middle())).abs() - c.spec().size * 0.5; println!("out after {out:?} ticks at {}, vehicle at {} up {:.2}, {:.2} m from it, health {}", a.mv.pos, c.body.pos, c.body.up().y, q.max_element(), a.health); assert!(out.is_some_and(|t| t < 300) && v.stranded == 1 && q.max_element() > 0.0 && a.health >= 100.0);
}
/// c) On a slope it is set down tilted like the ground, and stays there.
#[test] fn set_down_like_the_ground() {
    for k in [Truck, Buggy] { for slope in [0.2f32, 0.4, 0.5] { for yaw in [0.0, 0.8, 1.57] {
        let (mut s, mut v) = laid(|r| world(r, 4.0, |x, _| 700.0 + x * slope, true, &[]), k, yaw, 3.14, 1.2, &[]); let n = vec3(-slope, 1.0, 0.0).normalize(); let mut end = None; let mut turns = 0; let mut lie = Lying::default();
        for _ in 0..600 { let was = v.cars[0].turning.is_some(); let key = v.cars[0].flipped(); turns += recovers(&hold(&mut v, &mut s, 1, 0.0, 0.0, key)); let c = &v.cars[0]; lie.see(c, s.water_level(c.body.pos.x, c.body.pos.z)); if was && c.turning.is_none() && end.is_none() { end = Some(c.body.up().angle_between(n).to_degrees()) } }
        let c = &v.cars[0]; println!("{k:?} slope {slope} yaw {yaw}: set down {end:.1?} degrees off the ground, {turns} turns, lay {:.2} s, later {:.1} degrees off", lie.most, c.body.up().angle_between(n).to_degrees()); assert!(end.is_none_or(|e| e < 4.0) && turns <= 1 && lie.most < LONGEST && c.body.up().dot(n) > 0.95);
    } } }
}
/// d) Hung up on two low walls with all wheels in the air.
#[test] fn off_what_it_hangs_on() {
    for k in [Truck, Buggy] { let rail: Vec<Thing> = [-0.35, 0.35].iter().map(|x| ("fence", vec3(*x, 0.0, 0.0), std::f32::consts::FRAC_PI_2, 0.0)).collect();
        let (mut s, mut v) = laid(|r| world(r, 32.0, |_, _| Y, true, &rail), k, 0.0, 0.0, 1.0, &[]); let mut n = 0; let mut hint = None; let mut hung = 0; for t in 0..480 { n += recovers(&hold(&mut v, &mut s, 1, 0.0, 0.0, false)); let on = v.cars[0].tyres.iter().filter(|w| w.on).count(); if on < 2 && v.cars[0].turning.is_none() { hung += 1 } if hint.is_none() && v.hud(0).is_some_and(|h| h.flipped) { hint = Some(t) } }
        let c = &v.cars[0]; let on = c.tyres.iter().filter(|w| w.on).count(); println!("{k:?} on two rails: hung {hung} ticks, key shown at {hint:?}, {n} turns, stands at {} on {on} wheels", c.body.pos); assert!(hung > 60, "it does not hang, the test shows nothing"); assert!(on == 4 && c.body.up().y > 0.97 && n == 1 && hung < 300 && v.stranded == 0); }
}
/// The key while it already turns starts nothing anew.
#[test] fn the_key_during_the_turn() {
    for from in 0..60 { let (mut s, mut v) = laid(flat, Buggy, 0.0, 3.14, 0.9, &[]); let mut n = 0; let mut since = None; for t in 0..420 { if v.cars[0].turning.is_some() && since.is_none() { since = Some(t) } let key = since.is_some_and(|a| t >= a + from && t < a + from + 90); n += recovers(&hold(&mut v, &mut s, 1, 0.0, 0.0, key)) } assert!(n == 1 && v.cars[0].body.up().y > 0.97, "key {from} ticks after the start: {n} turns") }
}
/// Out at any moment, before, at and during the turn: he stands beside it, never under it, and is not hurt. Somebody else stays inside, so that it does turn.
#[test] fn out_while_it_lies_or_turns() {
    let mut worst = (9.0f32, String::new()); let mut tipped = 9.0f32; for k in [Truck, Buggy] { for roll in [1.57, -1.57, 3.14] { for t0 in (30..230).step_by(3) {
        let (mut s, mut v) = laid(flat, k, 0.0, roll, 0.9, &[vec3(30.0, 0.0, 3.0)]); friends(&mut v); let up = v.cars[0].body; v.cars[0].body.rot = Quat::IDENTITY; assert!(v.board(&mut s, 0, 1, None)); v.cars[0].body = up; let mut out = false; let mut turned = false;
        for t in 0..420 { play(&mut v, &mut s, 1, |_, _, _, i| i[0].use_pressed = t == t0); if t == t0 { out = v.aboard(0).is_none() } if !out { continue } let c = &v.cars[0]; let sp = c.spec(); let half = sp.size * 0.5; let m = c.middle(); let feet = s.actors[0].mv.pos;
            // the middle of his body, from the box of the vehicle; it may brush him for a moment while it pushes him aside
            let q = (c.body.rot.inverse() * (feet + Vec3::Y * 0.9 - m)).abs() - half; let away = q.max_element(); turned |= c.turning.is_some(); if turned { if away < worst.0 { worst = (away, format!("{k:?} {roll}, out at tick {t0}, {} ticks later, turning {:?}", t - t0, c.turning.map(|t| t.0))) } } else { tipped = tipped.min(away) } }
        assert!(out, "{k:?} {roll}: no way out at {t0}"); let c = &v.cars[0]; let q = (c.body.rot.inverse() * (s.actors[0].mv.pos + Vec3::Y * 0.9 - c.middle())).abs() - c.spec().size * 0.5; assert!(q.max_element() > 0.2, "{k:?} {roll} out at {t0}: under it, {q}"); assert!(s.actors[0].health >= 100.0, "{k:?} {roll} out at {t0}: hurt, {}", s.actors[0].health); assert!(c.body.up().y > 0.9);
    } } } println!("closest to the middle of a man's body from the start of a turn on: {:.2} m ({}); without a turn, while it still tips over by its own weight: {tipped:.2} m", worst.0, worst.1); assert!(worst.0 > 0.15 && tipped > -0.1);
}
/// A turning vehicle is no weapon: people beside it are moved aside unhurt, a wall next to it keeps its strength.
#[test] fn the_turn_hurts_nobody() {
    for k in [Truck, Buggy] { for roll in [2.9, -2.9, 3.14] { let round: Vec<Vec3> = (0..10).map(|i| { let a = i as f32 * 0.628; vec3(2.5 + a.sin() * 2.0, 0.0, 2.5 + a.cos() * 3.6) }).collect(); let (mut s, mut v) = laid(flat, k, 0.0, roll, 1.2, &round); v.cars[0].body.pos += vec3(2.5, 0.0, 2.5);
        // a wooden wall close by on each side
        let ids: Vec<_> = [(ivec3(0, 1, 0), Resource::Wood), (ivec3(1, 1, 0), Resource::Wood)].into_iter().filter_map(|(c, res)| s.build.place(&Placement { key: SlotKey::wall(c, 1), rot: 0, valid: true }, res, 0, &mut s.phys)).collect(); for id in &ids { if let Some(p) = s.build.pieces.get_mut(id) { p.built = 1.0 } }
        hold(&mut v, &mut s, 60, 0.0, 0.0, false); for a in &mut s.actors { a.health = 100.0; a.shield = 0.0 } let beside = [Vec3::X, -Vec3::X].map(|d| { let me = v.cars[0].owner(); s.phys.raycast(v.cars[0].middle(), d, 6.0, |o| o == me || !matches!(o, phys::Owner::Piece(_))).map_or(9.0, |h| h.t) }); assert!(beside.iter().all(|d| *d < 3.2), "no walls beside it: {beside:?}, {} pieces of {}, car at {} up {:.2}", s.build.pieces.len(), ids.len(), v.cars[0].middle(), v.cars[0].body.up().y); let hp: Vec<_> = ids.iter().map(|i| s.build.pieces.get(i).map(|p| p.hp)).collect(); let mut ev = vec![]; let mut fast = 0.0f32;
        for _ in 0..240 { let e = hold(&mut v, &mut s, 1, 0.0, 0.0, false); if recovers(&ev) + recovers(&e) > 0 { ev.extend(e) } if v.cars[0].turning.is_some() { for a in &s.actors[1..=10] { fast = fast.max(vec2(a.mv.vel.x, a.mv.vel.z).length()) } } }
        let rams = vehicle(&ev, |e| matches!(e, VehicleEvent::Ram { .. })); let hurt = ev.iter().filter(|e| matches!(e, GameEvent::Damage { .. })).count(); let c = &v.cars[0]; let half = c.spec().size * 0.5; let inside = s.actors[1..=10].iter().filter(|a| ((c.body.rot.inverse() * (a.mv.pos + Vec3::Y * 0.9 - c.middle())).abs() - half).max_element() < 0.0).count();
        println!("{k:?} roll {roll}: {} turns, {rams} rams, {hurt} hurt, people moved at up to {fast:.1} m/s, {inside} inside it afterwards", recovers(&ev)); assert_eq!((recovers(&ev), rams, hurt, inside), (1, 0, 0, 0)); assert!(s.actors[1..=10].iter().all(|a| a.health >= 100.0) && fast < 4.5, "{fast}"); assert_eq!(hp, ids.iter().map(|i| s.build.pieces.get(i).map(|p| p.hp)).collect::<Vec<_>>());
    } }
}
/// The panel shows the key only after half a second on its side, so that it does not flash up in a jump.
#[test] fn the_hint_waits() {
    let (mut s, mut v) = laid(flat, Buggy, 0.0, 3.14, 0.9, &[]); let (mut over, mut hint) = (None, None); for t in 0..110 { hold(&mut v, &mut s, 1, 0.0, 0.0, false); if over.is_none() && v.cars[0].flipped() && v.cars[0].contact { over = Some(t) } if hint.is_none() && v.hud(0).is_some_and(|h| h.flipped) { hint = Some(t) } } let (a, b) = (over.expect("lies"), hint.expect("shown")); println!("lies at tick {a}, key shown at {b}"); assert!((29..=33).contains(&(b - a)));
    // a roll through the air, over again before it lands
    let (mut s, mut v) = laid(flat, Buggy, 0.0, 0.0, 9.0, &[]); v.cars[0].body.ang = vec3(0.0, 0.0, 6.0); for _ in 0..60 { hold(&mut v, &mut s, 1, 0.0, 0.0, false); if v.cars[0].contact { break } assert!(v.hud(0).is_some_and(|h| !h.flipped)) }
}

fn island() -> &'static (MeshRegistry, Arc<WorldData>) { static W: OnceLock<(MeshRegistry, Arc<WorldData>)> = OnceLock::new(); W.get_or_init(|| { let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = pal_world::generate(1, &r); (r, Arc::new(w)) }) }
const SORTS: [&str; 6] = ["anywhere", "in a town", "on a slope", "in shallow water", "between two walls", "under a roof"];
type Lay = (usize, f32, usize, String);
/// `count` places from this seed: sort, longest time lying, turns, what is wrong. `us` gets what the vehicles cost in every tick.
fn places(seed: u64, count: usize, us: &mut Vec<f32>) -> Vec<Lay> {
    let (reg, w) = island(); let mut s = Sim::new(w.clone(), reg, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; let mut g = math::Rng::new(seed); let mut near = vec![]; let mut t = vec![]; let mut out = vec![];
        for run in 0..count { let sort = run % 6; let k = if sort == 3 && run % 4 == 1 { Skiff } else { [Truck, Buggy][run / 6 % 2] }; let sp = spec(k); let mut place = None;
            'look: for _ in 0..60_000 { let p = if sort == 1 || sort > 3 { let q = &w.pois[g.below(w.pois.len())]; q.pos + g.in_disc() * q.radius } else { g.in_disc() * 900.0 }; let y = s.phys.ground(p.x, p.y); let n = s.phys.hf.normal(p.x, p.y).y; let wet = s.water_level(p.x, p.y).map_or(0.0, |l| l - y); let yaw = g.range(0.0, 6.28);
                if match sort { 2 => !(0.72..0.93).contains(&n) || wet > 0.0, 3 => !(0.1..0.7).contains(&wet), _ => wet > 0.0 || n < 0.8 } { continue }
                let c = vec3(p.x, y + 1.2, p.y); let hit = |d: Vec3, far: f32| s.phys.raycast(c, d, far, |o| o == phys::Owner::Terrain).is_some();
                if sort == 4 { let r = Quat::from_rotation_y(yaw) * Vec3::X; if !hit(r, 2.6) || !hit(-r, 2.6) { continue } } if sort == 5 && !hit(Vec3::Y, 5.0) { continue }
                let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z([1.57, -1.57, 3.14, g.range(1.3, 5.0)][g.below(4)]) * Quat::from_rotation_x(g.range(-0.3, 0.3));
                for up in [0.3, 0.6, 0.9, 1.2, 1.6, 2.2] { let mut b = drive::Body::new(sp, vec3(p.x, y, p.y), rot); b.pos = vec3(p.x, y + up, p.y); s.phys.gather(b.pos - 4.0, b.pos + 4.0, &mut near); drive::touches(sp, &b, &s.phys.hf, &near, &mut t); if t.is_empty() { place = Some((b, yaw)); break 'look } } }
            let Some((b, yaw)) = place else { out.push((sort, 0.0, 0, format!("{seed}/{run} no place {}", SORTS[sort]))); continue }; let floor = s.phys.ground(b.pos.x, b.pos.z); let mut v = Vehicles::new(&mut s, &[Spot { kind: k, pos: vec3(b.pos.x, floor, b.pos.z), yaw }]); s.actors[0].mv.mode = MoveMode::Ground; s.actors[0].health = 100.0; v.cars[0].body = drive::Body::new(sp, b.pos, Quat::from_rotation_y(yaw)); /* upright while he gets in, whatever it stands on */ if !v.board(&mut s, 0, 0, Some(0)) { out.push((sort, 0.0, 0, format!("{seed}/{run} {k:?} no seat"))); v.remove_all(&mut s); continue } v.cars[0].body = b;
            let mut lie = Lying::default(); let mut turns = 0; let mut bad = String::new(); let mut at = 0; for tick in 0..720 { v.cars[0].health = 1e9; for a in &mut s.actors { a.health = 100.0 } let mut keys = idle(&s); let clock = Instant::now(); v.before(&mut s, &mut keys); let a = clock.elapsed(); s.step(&keys); let clock = Instant::now(); v.after(&mut s); us.push((a + clock.elapsed()).as_secs_f32() * 1e6); turns += recovers(&s.events); s.events.clear(); let was = lie.most; let c = &v.cars[0]; lie.see(c, s.water_level(c.body.pos.x, c.body.pos.z)); if lie.most > was { at = tick } let b = &c.body; if bad.is_empty() { s.phys.gather(b.pos - 4.0, b.pos + 4.0, &mut near); let me = c.owner(); near.retain(|q| q.owner != me); if !b.sane() { bad = "not a number".into() } else if v.aboard(0).is_none() { bad = "put out".into() } else if drive::buried(sp, b, &near) { bad = format!("inside something at tick {tick}") } else if b.pos.y < s.phys.ground(b.pos.x, b.pos.z) { bad = format!("under the ground at tick {tick}") } } }
            let c = &v.cars[0]; if bad.is_empty() && lie.most > LONGEST { bad = "too long".into() } if bad.is_empty() && v.stranded > 0 { bad = "no place found".into() } if bad.is_empty() && c.flipped() { bad = "still lying after 12 s".into() } if !bad.is_empty() { bad = format!("{seed}/{run} {k:?} {} at {:.1}: {bad}, lay {:.2} s until tick {at}, {turns} turns, up {:.2}, started {:.1}", SORTS[sort], c.body.pos, lie.most, c.body.up().y, b.pos) } out.push((sort, lie.most, turns, bad)); v.remove_all(&mut s); s.events.clear() } out
}
/// Capsized out on the water it touches nothing and is turned all the same; whoever sits in it stays in.
#[test] fn capsized_on_open_water() {
    for roll in [3.14f32, 2.6, -2.2, 1.6] { for (speed, deep) in [(0.0f32, 6.0f32), (9.0, 6.0), (0.0, 1.2)] {
        let sea = |r: &MeshRegistry| { let mut w = world(r, 32.0, |_, _| Y - deep, false, &[]); w.water.push(WaterBody { center: Vec2::ZERO, half: Vec2::splat(900.0), level: Y }); w }; let (mut s, mut v) = laid(sea, Skiff, 0.0, roll, deep + 0.4, &[]); v.cars[0].body.vel = vec3(speed, 0.0, 0.0);
        let mut lie = Lying::default(); let mut dry = 0; let mut turns = 0; for _ in 0..600 { let ev = hold(&mut v, &mut s, 1, 0.0, 0.0, false); turns += recovers(&ev); let c = &v.cars[0]; lie.see(c, s.water_level(c.body.pos.x, c.body.pos.z)); dry += (c.flipped() && !c.contact) as usize }
        let c = &v.cars[0]; println!("skiff roll {roll}, {speed} m/s, {deep} m of water: lay {:.2} s, {dry} ticks without touching the ground, {turns} turns, up {:.2}", lie.most, c.body.up().y); assert!(c.body.up().y > 0.9 && lie.most <= LONGEST && v.aboard(0).is_some() && turns <= 1);
    } }
}
/// What a tick costs while a vehicle lies, looks for a place and turns; one match alone.
#[test] fn price_of_a_turn() {
    let mut us = vec![]; for seed in 1..=4 { places(seed, 50, &mut us); } us.sort_by(f32::total_cmp); let n = us.len(); println!("vehicles, one of them lying, {n} ticks: median {:.0} us, p99 {:.0}, p99.9 {:.0}, worst {:.0} (box, one match)", us[n / 2], us[n * 99 / 100], us[n * 999 / 1000], us[n - 1]); assert!(us[n * 99 / 100] < 1000.0);
}
/// 1,000 random places on the island, somebody inside, on side, roof or anything between; he presses nothing. Nobody may lie longer than five seconds and nobody may be put out.
#[test] fn a_thousand_places() {
    let _ = island(); let r: Vec<_> = std::thread::scope(|q| { let h: Vec<_> = (0..20u64).map(|i| q.spawn(move || places(i + 1, 50, &mut vec![]))).collect(); h.into_iter().flat_map(|h| h.join().expect("thread")).collect() });
    for (i, n) in SORTS.iter().enumerate() { let q: Vec<_> = r.iter().filter(|r| r.0 == i).collect(); println!("{n:18} {} places, longest {:.2} s, {} turned more than once, {} failures", q.len(), q.iter().map(|r| r.1).fold(0.0, f32::max), q.iter().filter(|r| r.2 > 1).count(), q.iter().filter(|r| !r.3.is_empty()).count()) }
    let bad: Vec<_> = r.iter().filter(|r| !r.3.is_empty()).collect(); println!("{} places, {} of them turned, {} rolled back by themselves, longest {:.2} s, {} failures", r.len(), r.iter().filter(|r| r.2 > 0).count(), r.iter().filter(|r| r.2 == 0).count(), r.iter().map(|r| r.1).fold(0.0, f32::max), bad.len()); for b in bad.iter().take(25) { println!("  {}", b.3) } assert!(r.len() == 1000 && bad.is_empty());
}
