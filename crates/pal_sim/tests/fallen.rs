//! What a knocked-out player carried lands beside him, wherever he falls: on a plain, on a slope, by a wall, on a
//! roof and at the water.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use std::{f32::consts::TAU, sync::Arc};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Plain,
    Slope,
    Wall,
    Roof,
    Shore,
}

const SEA: f32 = 0.0;

/// Ground height over x for a place.
fn height(place: Place, x: f32) -> f32 {
    match place {
        Place::Slope => Y + x * 0.4,
        Place::Shore => 0.6 - x * 0.4,
        _ => Y,
    }
}

fn sim(place: Place, seed: u64) -> Sim {
    let r = reg();
    let mut w = world(&r, false);
    let hf = &mut w.terrain.hf;
    for k in 0..hf.h.len() {
        hf.h[k] = height(place, hf.origin.x + (k % hf.n) as f32 * hf.spacing);
    }
    // a wall of 6 m, its face 1.1 m from him; a roof of 6 x 7 m
    let blocks = match place {
        Place::Wall => vec![vec3(0.0, Y, -1.6)],
        Place::Roof => (-3..=3).map(|z| vec3(0.0, Y, z as f32)).collect(),
        _ => vec![],
    };
    w.objects.extend(blocks.into_iter().map(|pos| WorldObject { mesh: r.id("block"), pos, rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Brick, solid: true }));
    let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed, bots: 2, ground_start: true });
    s.storm.active = false;
    s.pickups.clear();
    s
}

struct Fall {
    /// what lies on the body although there was room, inside a wall, off the edge, under water
    faults: Vec<String>,
    nearest: f32,
    farthest: f32,
    /// from the body to his best thing, and how many things lie nearer
    best: f32,
    before_best: usize,
}

/// Actor 1 is hit from direction `from` while he runs with `run`; actor 0 gets the credit.
fn fall(place: Place, from: f32, run_with: Vec3, seed: u64) -> Fall {
    let mut s = sim(place, seed);
    let at = vec3(0.0, if place == Place::Roof { Y + 4.0 } else { height(place, 0.0) }, 0.0);
    let away = vec3(from.cos(), 0.0, from.sin()) * 30.0;
    for (i, p) in [away, at, vec3(300.0, 0.0, 300.0)].into_iter().enumerate() {
        let y = if i == 1 { p.y } else { s.phys.ground(p.x, p.z) };
        s.actors[i].mv = pal_move::MoveState::spawn(vec3(p.x, y + 0.01, p.z), 1.3 * from, MoveMode::Ground);
        s.actors[i].mv.grounded = true;
    }
    let a = &mut s.actors[1];
    a.slots = [(ItemKind::AssaultRifle, Rarity::Rare), (ItemKind::Sniper, Rarity::Epic), (ItemKind::PumpShotgun, Rarity::Common), (ItemKind::Medkit, Rarity::Rare), (ItemKind::Bandage, Rarity::Common)]
        .map(|(k, r)| Some(Stack::new(k, r, 1)));
    a.selected = 1;
    a.ammo = [30, 30, 0, 9, 0];
    a.res = [50, 0, 20];
    a.mv.vel = run_with;
    s.harm(1, Some(0), 999.0, at, None, true);
    let before = s.pickups.len();
    assert_eq!(before, 10, "nothing is lost and nothing added");
    let mut ticks = 0;
    while (s.pickups.iter().any(|p| !p.resting) || ticks < 90) && ticks < 400 {
        s.step(&idle(&s));
        ticks += 1;
    }
    judge(&s, place, before, at, run_with)
}

/// `at`, `run`: where and how he ran when he was hit; the body is drawn at least a fifth of a second further on.
fn judge(s: &Sim, place: Place, expected: usize, at: Vec3, run: Vec3) -> Fall {
    let body = s.actors[1].fallen.expect("he lies somewhere");
    let feet = s.actors[1].mv.pos;
    let way = run.normalize_or_zero();
    let hips = feet + way * (run.length() * 0.20 - (feet - at).dot(way)).max(0.0);
    let mut out = Fall { faults: vec![], nearest: f32::MAX, farthest: 0.0, best: f32::MAX, before_best: 0 };
    if s.pickups.len() != expected {
        out.faults.push("something is gone".into());
    }
    // a wall, a ledge or a steep rise stops him earlier; on open ground nothing does
    let least = if place == Place::Plain { 10 } else { 0 };
    let off = (least..=10).map(|k| body.distance(feet.lerp(hips, k as f32 / 10.0))).fold(f32::MAX, f32::min);
    if off > 0.25 {
        out.faults.push(format!("he slid {off:.2} m away from the line"));
    }
    if body.feet.distance(feet) > 0.25 {
        out.faults.push(format!("his feet stop {:.2} m from where they were expected", body.feet.distance(feet)));
    }
    for (a, b) in body.lines {
        let c = (a + b) * 0.5;
        let wrong = [(place == Place::Wall && c.z < -1.1 && c.z > -2.1 && c.x.abs() < 3.0, "in the wall"), (place == Place::Roof && (c.x.abs() > 3.0 || c.z.abs() > 3.5), "off the roof")];
        out.faults.extend(wrong.iter().filter(|w| w.0).map(|w| format!("the body {}: {c:.1}", w.1)));
    }
    if let Some(best) = s.pickups.iter().max_by_key(|p| p.stack.rarity as u8) {
        out.best = body.distance(best.pos);
        out.before_best = s.pickups.iter().filter(|p| body.distance(p.pos) < out.best - 0.05).count();
    }
    for p in &s.pickups {
        let (q, d) = (p.pos, body.distance(p.pos));
        out.nearest = out.nearest.min(d);
        out.farthest = out.farthest.max(q.distance(feet));
        let floor = s.surface_y(q.x, q.z, 60.0);
        let wrong = [
            (d < 0.7, "on the body"),
            (!p.resting, "still moving"),
            ((q.y - floor).abs() > 0.1, "not on the ground"),
            (place == Place::Wall && q.z < -1.1 && q.z > -2.1 && q.x.abs() < 3.0, "in the wall"),
            (place == Place::Roof && q.y < Y + 3.9, "off the roof"),
            (place == Place::Shore && q.y < SEA - 0.5, "under water"),
        ];
        out.faults.extend(wrong.iter().filter(|w| w.0).map(|w| format!("{:?} {}: {:.2} m, {q:.1}", p.stack.item, w.1, d)));
    }
    out
}

#[test]
fn loot_lies_beside_the_fallen_in_every_direction() {
    let mut total = 0;
    for place in [Place::Plain, Place::Slope, Place::Wall, Place::Roof, Place::Shore] {
        let (mut nearest, mut farthest, mut faults, mut falls) = (f32::MAX, 0.0f32, vec![], 0);
        let (mut best, mut before) = ((0.0f32, String::new()), 0);
        for k in 0..16 {
            let from = k as f32 / 16.0 * TAU;
            for speed in [0.0, 3.0, 6.5] {
                for way in 0..3 {
                    let turn = from + way as f32 / 3.0 * TAU;
                    let one = fall(place, from, vec3(turn.cos(), 0.0, turn.sin()) * speed, k * 7 + way);
                    falls += 1;
                    nearest = nearest.min(one.nearest);
                    farthest = farthest.max(one.farthest);
                    if one.best > best.0 {
                        best = (one.best, format!("hit from {from:.1}, run {speed} to {turn:.1}"));
                    }
                    before += one.before_best;
                    faults.extend(one.faults.into_iter().map(|f| format!("{place:?} hit from {from:.1}, run {speed} to {turn:.1}: {f}")));
                }
            }
        }
        println!("fallen: {place:?}, {falls} falls: nearest {nearest:.2} m, farthest {farthest:.1} m, {} faults", faults.len());
        println!("  the best thing: at most {:.2} m from the body ({}), {:.1} things nearer on average", best.0, best.1, before as f32 / falls as f32);
        // a long gun needs 0.87 m, a small box 0.76: boxes may lie a little nearer
        assert!(best.0 < 1.3, "{place:?}: the best thing lies {:.2} m off, {}", best.0, best.1);
        faults.iter().take(6).for_each(|f| println!("  {f}"));
        total += faults.len();
    }
    assert_eq!(total, 0);
}

/// Nobody has pushed him (the Squall, a fall): either side counts as taken.
#[test]
fn without_a_push_both_sides_stay_free() {
    for seed in 0..20 {
        let mut s = sim(Place::Plain, seed);
        s.actors[1].mv = pal_move::MoveState::spawn(vec3(0.0, Y, 0.0), seed as f32, MoveMode::Ground);
        s.actors[1].slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1));
        s.actors[1].ammo = [30, 30, 0, 9, 0];
        s.harm(1, None, 999.0, Vec3::ZERO, None, true);
        let body = s.actors[1].fallen.expect("he lies somewhere");
        let right = math::yaw_right(s.actors[1].mv.yaw);
        for side in [1.0, -1.0] {
            assert!(body.distance(s.actors[1].mv.pos + right * side) < 0.3);
        }
        run(&mut s, 120, |_, _, _| {});
        assert!(s.pickups.iter().all(|p| p.resting && body.distance(p.pos) >= 0.7));
    }
}

/// The same tick as before, and it can be taken as early as before.
#[test]
fn the_loot_starts_when_he_is_out() {
    let mut s = sim(Place::Plain, 1);
    s.actors[1].mv = pal_move::MoveState::spawn(vec3(0.0, Y, 0.0), 0.0, MoveMode::Ground);
    s.actors[1].slots[0] = Some(Stack::new(ItemKind::Smg, Rarity::Rare, 1));
    s.actors[1].selected = 1;
    s.harm(1, Some(0), 999.0, Vec3::ZERO, None, true);
    assert_eq!(s.pickups.len(), 1);
    assert!((s.pickups[0].pos.y - Y - 1.15).abs() < 0.05, "from the height of the hands");
}
