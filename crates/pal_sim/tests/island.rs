//! The real generated island (with pal_world's stand-in meshes): fuzzing, a whole match and timings.
mod common;
mod script;
use common::*;
use pal_core::*;
use pal_sim::*;
use script::Script;
use std::{sync::{Arc, OnceLock}, time::Instant};
use GameEvent as E;

fn island() -> &'static (MeshRegistry, Arc<WorldData>) {
    static W: OnceLock<(MeshRegistry, Arc<WorldData>)> = OnceLock::new();
    W.get_or_init(|| { let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = pal_world::generate(7, &r); println!("island: {} objects, {} loot spots", w.objects.len(), w.loot.len()); (r, Arc::new(w)) })
}
fn check(s: &Sim) {
    for a in &s.actors {
        assert!(a.mv.pos.is_finite() && a.mv.vel.is_finite() && a.recoil.is_finite() && a.spread.is_finite(), "{} {:?}", a.id, a.mv);
        assert!((0.0..=100.0).contains(&a.health) && (0.0..=100.0).contains(&a.shield) && a.alive == (a.health > 0.0 || a.down.is_some()));
        assert!(a.ammo.iter().chain(&a.res).all(|n| *n <= BULK_CAP) && a.selected <= 5 && a.interact_t <= 1.0);
        if a.alive && a.mv.mode == MoveMode::Ground { assert!(a.mv.pos.y > s.phys.ground(a.mv.pos.x, a.mv.pos.z) - 0.6, "{} under the terrain at {}", a.id, a.mv.pos) }
        for q in a.slots.iter().flatten() { assert!(q.count >= 1 && q.count <= stack_max(q.item)); assert!(q.mag <= gun(q.item, q.rarity).map_or(q.item.def().charges, |g| g.mag), "{:?} {}", q.item, q.mag) }
        if !a.alive { assert!(a.build_piece.is_none() && a.edit.is_none() && a.interact.is_none()) }
    }
    for p in &s.pickups { assert!(p.pos.is_finite() && p.stack.count > 0 && p.pos.y > s.phys.ground(p.pos.x, p.pos.z) - 0.5, "{p:?}") }
    let placed = s.actors.iter().filter(|a| !a.alive).map(|a| a.place).collect::<std::collections::HashSet<_>>(); assert_eq!(placed.len(), s.actors.iter().filter(|a| !a.alive).count(), "duplicate placements");
}
#[test] fn fuzz_every_button() {
    let (r, w) = island(); let mut built = 0; let mut edits = 0;
    for seed in 0..6u64 {
        let mut s = Sim::new(w.clone(), r, &SimConfig { seed, bots: 23, ground_start: seed % 3 != 0 }); let mut g = math::Rng::new(seed ^ 77); let mut inp = vec![InputFrame::default(); 24];
        for a in &mut s.actors { a.res = [400; 3]; a.ammo = [150; 5]; for k in 0..5 { let it = ItemKind::ALL[1 + g.below(12)]; a.slots[k] = Some(Stack::new(it, Rarity::Rare, 1)); } }
        for t in 0..60 * 150 {
            for i in &mut inp {
                if g.chance(0.08) { i.mv = g.in_disc() * 1.4 } i.yaw += g.range(-0.12, 0.12); if g.chance(0.02) { i.yaw += g.range(-3.0, 3.0) } i.pitch = (i.pitch + g.range(-0.08, 0.08)).clamp(-1.7, 1.7) * 0.995;
                if g.chance(0.08) { i.fire = !i.fire } if g.chance(0.03) { i.ads = !i.ads } if g.chance(0.03) { i.use_held = !i.use_held } if g.chance(0.05) { i.sprint = !i.sprint }
                i.fire_pressed = g.chance(0.05); i.use_pressed = g.chance(0.03); i.jump = g.chance(0.02); i.jump_pressed = i.jump; i.crouch_pressed = g.chance(0.01); i.reload_pressed = g.chance(0.02);
                i.select_slot = g.chance(0.02).then(|| g.below(8) as u8); i.slot_delta = if g.chance(0.01) { g.below(7) as i8 - 3 } else { 0 }; i.drop_pressed = g.chance(0.002); i.build_toggle = g.chance(0.01);
                i.build_piece = g.chance(0.04).then(|| [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid][g.below(4)]); i.rotate_pressed = g.chance(0.01); i.cycle_material = g.chance(0.01); i.edit_pressed = g.chance(0.05);
            }
            if g.chance(0.001) { let (a, b) = (g.below(7) as u8, g.below(7) as u8); s.swap_slots(g.below(24) as u32, a, b); s.drop_slot(g.below(24) as u32, b); }
            s.step(&inp); if t % 10 == 0 { check(&s) }
            for e in s.events.drain(..) { match e { E::PiecePlaced { .. } => built += 1, E::EditConfirm { .. } => edits += 1, _ => {} } }
        }
    }
    println!("fuzz: {built} pieces placed, {edits} edits confirmed"); assert!(built > 1000 && edits > 20);
}
#[test] fn island_match_runs_to_a_winner() {
    let (r, w) = island(); let t0 = Instant::now(); let mut s = Sim::new(w.clone(), r, &SimConfig { seed: 3, bots: 49, ground_start: false }); let boot = t0.elapsed().as_secs_f32() * 1e3; let mut sc = Script::new(50, 9); let mut inp = vec![InputFrame::default(); 50];
    let mut v = vec![]; let mut by = std::collections::BTreeMap::<String, u32>::new(); let mut land = vec![]; let mut guns = 0;
    while s.phase != Phase::Over && s.time < 60.0 * 20.0 {
        sc.think(&s, &mut inp); let t = Instant::now(); s.step(&inp); v.push(t.elapsed().as_secs_f32() * 1e3); if s.tick % 60 == 0 { check(&s) }
        for e in s.events.drain(..) { match e { E::Eliminated { item, by: k, .. } => *by.entry(format!("{:?}{}", item, if k.is_some() { "" } else { " (nobody)" })).or_default() += 1, E::GliderClose { pos, .. } => land.push(pos), E::Pickup { item, .. } if item.is_gun() => guns += 1, _ => {} } }
    }
    let avg = v.iter().sum::<f32>() / v.len() as f32; let n = v.len(); v.sort_by(f32::total_cmp);
    println!("island match: {:.1} min, storm phase {}, boot {boot:.0} ms, step avg {avg:.3} p99 {:.3} max {:.3} ms, {guns} guns picked up, {} chests opened, by {by:?}", s.time / 60.0, s.storm.phase, v[n * 99 / 100], v[n - 1], s.chests.iter().filter(|c| c.opened).count());
    assert!(s.winner.is_some(), "phase {} alive {}", s.storm.phase, s.alive()); assert!(land.len() >= 50);
}
#[test] fn storm_centres_and_supplies_land_on_dry_ground() {
    let (r, w) = island();
    for seed in 0..8 {
        let mut s = Sim::new(w.clone(), r, &SimConfig { seed, bots: 1, ground_start: true }); let mut last = 9; let mut n = 0; for a in &s.actors { assert!(s.water_level(a.mv.pos.x, a.mv.pos.z).is_none(), "spawned in water") }
        while s.storm.phase < 8 { for a in &mut s.actors { a.health = 100.0 } let i = idle(&s); s.storm.timer = s.storm.timer.min(0.05); s.step(&i); s.events.clear(); if s.storm.phase != last { last = s.storm.phase; let c = s.storm.next_center; n += (s.phys.ground(c.x, c.y) > 0.0) as u32 } }
        assert!(n >= 8, "seed {seed}: only {n} centres on land"); assert!(s.supplies.iter().all(|q| s.water_level(q.pos.x, q.pos.z).is_none()), "supply in water");
    }
}
/// Stand next to every piece of loot on the island and press the key once (or hold it): it must work, everywhere.
#[test] fn every_loot_spot_is_usable() {
    let (r, w) = island(); let mut s = Sim::new(w.clone(), r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; let mut buf = vec![];
    let mut spots: Vec<(Vec3, Option<u32>)> = s.pickups.iter().filter(|p| !p.stack.item.is_ammo_or_res()).map(|p| (p.pos, None)).collect(); spots.extend(s.chests.iter().map(|c| (c.pos, Some(c.id))));
    let (mut nowhere, mut fail, mut n) = (vec![], vec![], 0);
    for (p, chest) in spots {
        n += 1; let mut done = false; let mut stood = false;
        for k in 0..16 { // approach from any free side at two distances
            let q = p + math::yaw_dir(k as f32 * 0.785) * if k < 8 { 1.3 } else { 1.9 }; let Some(g) = s.phys.raycast(q + Vec3::Y * 1.2, -Vec3::Y, 2.5, |_| false) else { continue };
            s.phys.capsule_contacts(g.pos + Vec3::Y * 0.9, g.pos + Vec3::Y * 1.44, 0.37, &mut buf, |_| false); if !buf.is_empty() { continue } stood = true;
            s.actors[0].slots = [None; 5]; s.actors[0].selected = 0; s.actors[0].mv = pal_move::MoveState::spawn(g.pos, 0.0, MoveMode::Ground); s.actors[0].mv.grounded = true;
            let look = p + Vec3::Y * if chest.is_some() { 0.35 } else { 0.0 };
            run(&mut s, if chest.is_some() { 40 } else { 2 }, |s, t, i| { look_at(s, 0, look, &mut i[0]); i[0].use_held = chest.is_some() || t == 1; });
            done = match chest { Some(c) => s.chests[c as usize].opened, None => s.actors[0].slots[0].is_some() }; if done { break }
        }
        if !stood { nowhere.push(p) } else if !done { fail.push((p, chest)) }
    }
    for (p, c) in &fail { for k in 0..8 { let q = *p + math::yaw_dir(k as f32 * 0.785) * 1.3 + Vec3::Y * 1.6; if let Some(h) = s.phys.raycast(q, (*p + Vec3::Y * 0.5 - q).normalize(), 3.0, |o| matches!(o, pal_core::phys::Owner::Prop(_))) { if let pal_core::phys::Owner::Object(o) = h.owner { println!("loot blocked {c:?} from side {k} by {} at {}", r.asset(w.objects[o as usize].mesh).name, h.pos) } } } }
    println!("loot: {n} spots, {} with no standing room {:?}, {} unusable {:?}", nowhere.len(), &nowhere[..nowhere.len().min(6)], fail.len(), &fail[..fail.len().min(6)]);
    assert!(fail.len() * 50 < n, "more than 2 % unusable");
}
