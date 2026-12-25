//! MOV-12, one prop at a time: 1,500 walkers run at a prop on flat ground, turn, climb and jump on it for 20 s. How many are pressed into it, and where?
//! `roam.rs` asks the same of the whole island, but meets most props only a few times. Thin things at knee height are the usual fault: they press people
//! into themselves instead of stopping them, so give such a part a collider that goes down to the ground, or none.
//!
//! `cargo test --release -p pal_qa --features world --test prop_walk -- --ignored --nocapture`, about 25 s. `PROPS=boat_small,tractor` for single ones.
//! Places are printed in the prop's own coordinates, metres.
#![cfg(feature = "world")]
use pal_core::{phys::*, *};
use pal_move::*;
use pal_qa::*;
use std::collections::BTreeMap;

const WALKERS: u64 = 1500;
/// Deeper than this is a fault, metres; the same number as in `roam.rs`.
const DEEP: f32 = 0.12;
/// So many of [`WALKERS`] may be pressed in for a moment, landing on an edge: 1 %.
const FEW: usize = 15;
/// Props that are worse than [`FEW`] today, and how bad they may be: what was measured, rounded up to ten. This list may only get shorter.
// limit: measured 24 Dec, QA yes
const KNOWN: [(&str, usize); 9] = [
    ("boat_small", 170), ("bathtub", 50), ("stone_heap", 40), ("radio_mast", 40), ("root_clamp", 40),
    ("toilet", 30), ("log_stack", 30), ("beehive_skep", 20), ("field_gate_wide_open", 20),
];

/// One walker who was pressed in: how deep, and where he stood.
type Pressed = (f32, Vec3);

/// Sends the walkers at `shapes`, which stand on flat ground at the origin.
fn walk(shapes: &[Shape]) -> Vec<Pressed> {
    const GROUND: f32 = 2.0; // above the sea
    let mut p = PhysWorld::new(HeightField::flat(65, 1.0, GROUND));
    p.add_all(shapes, Vec3::Y * GROUND, Quat::IDENTITY, 1.0, Owner::Object(0));
    // how much ground the prop covers, felt from above
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for x in -40..40 { for z in -40..40 {
        let from = vec3(x as f32 * 0.25, 30.0, z as f32 * 0.25);
        if let Some(h) = p.raycast(from, -Vec3::Y, 30.0 - GROUND - 0.05, |_| false) { lo = lo.min(h.pos); hi = hi.max(h.pos) }
    } }
    if lo.x > hi.x { return vec![] }
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    let one = |seed: u64| -> Option<Pressed> {
        let mut r = math::Rng::new(seed);
        let (a, far) = (r.range(0.0, std::f32::consts::TAU), half.x.max(half.z) + 1.6);
        let mut s = standing(vec3(mid.x + a.sin() * far, GROUND + 0.02, mid.z + a.cos() * far), 0.0);
        let mut i = InputFrame { mv: vec2(0.0, 1.0), sprint: seed % 3 != 0, ..Default::default() };
        let (mut events, mut touching) = (vec![], vec![]);
        for tick in 0..1200 {
            release_edges(&mut i);
            if tick % 40 == 0 {
                let to = vec3(mid.x + r.range(-1.0, 1.0) * half.x, 0.0, mid.z + r.range(-1.0, 1.0) * half.z) - s.pos;
                i.yaw = (-to.x).atan2(-to.z) + r.range(-0.4, 0.4)
            }
            if r.chance(0.02) { i.jump_pressed = true; i.jump = true }
            step(&mut s, &i, &p, &MoveMods::default(), 1.0 / 60.0, &mut events);
            events.clear();
            if tick % 5 != 0 { continue }
            let tall = if s.crouch { CROUCH_HEIGHT } else { HEIGHT };
            p.capsule_contacts(s.pos + Vec3::Y * (RADIUS + 0.12), s.pos + Vec3::Y * (tall - RADIUS), RADIUS * 0.8, &mut touching, |_| false);
            let deep = touching.iter().map(|c| c.depth).fold(0.0f32, f32::max);
            if deep > DEEP { return Some((deep, s.pos - Vec3::Y * GROUND)) }
        }
        None
    };
    seeds(0..WALKERS, one).into_iter().flatten().collect()
}
/// The three places where most of them were pressed in.
fn places(v: &[Pressed]) -> String {
    let mut cells: BTreeMap<[i32; 3], (usize, f32)> = BTreeMap::new();
    for (deep, at) in v { let c = cells.entry((*at / 0.2).round().as_ivec3().to_array()).or_default(); c.0 += 1; c.1 = c.1.max(*deep) }
    let mut c: Vec<_> = cells.into_iter().collect();
    c.sort_by_key(|c| std::cmp::Reverse(c.1.0));
    c.iter().take(3).map(|(k, n)| format!("{} at [{:.1}, {:.1}, {:.1}] up to {:.2} m", n.0, k[0] as f32 * 0.2, k[1] as f32 * 0.2, k[2] as f32 * 0.2, n.1)).collect::<Vec<_>>().join("; ")
}
#[test] #[ignore] fn props_do_not_press_people_in() {
    // control: the bed of a cart with two shafts 60 cm apart, which people are squeezed between; the hand cart once was like that
    let shaft = |x: f32| Shape::boxy(vec3(x, 0.60, -1.03), vec3(0.05, 0.06, 0.66));
    let control = walk(&[Shape::boxy(vec3(0.0, 0.69, 0.03), vec3(0.88, 0.28, 1.34)), shaft(0.30), shaft(-0.30)]);
    println!("control: {} of {WALKERS}", control.len());
    assert!(control.len() > FEW, "the trial no longer finds a prop that is known to be bad");
    let (_, reg) = real_world();
    let only = std::env::var("PROPS").unwrap_or_default();
    let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
    let mut bad = 0;
    for (name, id) in reg.names_with("clutter/") {
        let short = name.trim_start_matches("clutter/");
        if !only.is_empty() && !only.contains(&short) { continue }
        let v = walk(&reg.asset(id).shapes);
        let known = KNOWN.iter().find(|k| k.0 == short).map(|k| k.1);
        if v.len() > known.unwrap_or(FEW) { bad += 1; println!("FAIL {short}: {} of {WALKERS}, {} allowed: {}", v.len(), known.unwrap_or(FEW), places(&v)) }
        else if known.is_some() && v.len() <= FEW { println!("better {short}: {} of {WALKERS}, take it out of KNOWN", v.len()) }
        else if !v.is_empty() { println!("     {short}: {} of {WALKERS}: {}", v.len(), places(&v)) }
    }
    assert_eq!(bad, 0, "props that press people in, see FAIL above");
}
/// Can somebody get stuck in the chute of the bathing raft? 200 people start in it, spread over its length, and want to get away: each holds one direction, sprinting, crouched or jumping, and takes another one when he has not moved for half a second.
/// After 10 s nobody may be left on the raft. Control: the same people in the same chute between walls 3 m high, with an end one cannot leave.
#[test] #[ignore] fn nobody_stays_in_the_chute() {
    const G: f32 = 2.0; let (_, reg) = real_world(); let Some(id) = reg.get("clutter/raft_slide") else { println!("no raft"); return }; let shapes = &reg.asset(id).shapes;
    let on = |q: Vec3| q.y > 0.2 && q.x.abs() < 2.7 && q.z < 3.2 && q.z > -4.9;
    let left = |shapes: &[Shape]| -> Vec<Vec3> { let mut p = PhysWorld::new(HeightField::flat(65, 1.0, G)); p.add_all(shapes, Vec3::Y * G, Quat::IDENTITY, 1.0, Owner::Object(0));
        let one = |seed: u64| -> Option<Vec3> { let mut r = math::Rng::new(seed * 7 + 1); let z = -1.1 - 3.3 * (seed % 40) as f32 / 40.0; let x = 0.35 + 0.05 * ((seed / 40) as f32 - 2.0); let y = p.raycast(vec3(x, 30.0, z), -Vec3::Y, 40.0, |_| false).map_or(G, |h| h.pos.y);
            let mut s = standing(vec3(x, y + 0.03, z), 0.0); let mut i = InputFrame { mv: vec2(0.0, 1.0), sprint: seed % 3 == 0, yaw: r.range(0.0, std::f32::consts::TAU), ..Default::default() }; let mut events = vec![]; let mut mark = s.pos;
            for tick in 0..600 { release_edges(&mut i); if tick == 0 && seed % 3 == 1 { i.crouch_pressed = true } if tick % 30 == 29 { if s.pos.distance(mark) < 0.25 { i.yaw = r.range(0.0, std::f32::consts::TAU) } mark = s.pos } if seed % 3 == 2 && tick % 45 == 20 { i.jump_pressed = true; i.jump = true } step(&mut s, &i, &p, &MoveMods::default(), 1.0 / 60.0, &mut events); events.clear(); if !on(s.pos - Vec3::Y * G) { return None } }
            Some(s.pos - Vec3::Y * G) }; seeds(0..200, one).into_iter().flatten().collect() };
    let wall = |x: f32, z: f32, w: f32, l: f32| Shape::boxy(vec3(x, 2.8, z), vec3(w, 5.6, l)); let mut shut = shapes.to_vec(); shut.extend([wall(-0.4, -2.6, 0.2, 4.4), wall(1.1, -2.6, 0.2, 4.4), wall(0.35, -4.7, 1.7, 0.2), wall(0.35, -0.5, 1.7, 0.2)]);
    let (control, l) = (left(&shut), left(shapes)); println!("CHUTE: of 200 people {} are still on the raft after 10 s; control, the chute walled in: {}", l.len(), control.len()); for q in l.iter().take(5) { println!("  at {q:.2?}") }
    assert!(control.len() > 180, "the trial no longer notices a chute without a way out"); assert!(l.is_empty(), "{} people are stuck on the raft", l.len());
}
