//! Worst-case single ticks: who allocates, and what a mass collapse costs. One test per binary run order matters, so everything lives in one test.
mod common;
mod script;
use common::*;
use pal_build::{Placement, SlotKey};
use pal_core::*;
use pal_sim::*;
use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell, sync::Arc, time::Instant};

struct Count; thread_local! { static N: Cell<(u64, u64)> = const { Cell::new((0, 0)) }; }
fn bump(b: usize) { let _ = N.try_with(|n| { let (a, s) = n.get(); n.set((a + 1, s + b as u64)) }); }
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { bump(l.size()); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l) }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { bump(n); System.realloc(p, l, n) }
}
#[global_allocator] static A: Count = Count;
/// (ms, allocations, bytes) of one step
fn timed(s: &mut Sim, i: &[InputFrame]) -> (f32, u64, u64) { let a = N.get(); let t = Instant::now(); s.step(i); let ms = t.elapsed().as_secs_f32() * 1e3; let b = N.get(); (ms, b.0 - a.0, b.1 - a.1) }
fn report(name: &str, v: &[(f32, u64, u64)]) -> (f32, u64) {
    let slow = v.iter().enumerate().max_by(|a, b| a.1 .0.total_cmp(&b.1 .0)).unwrap(); let big = v.iter().enumerate().max_by_key(|a| a.1 .1).unwrap(); let n = v.len() as f32;
    println!("{name}: avg {:.3} ms {:.1} allocs; slowest tick {} = {:.3} ms ({} allocs, {} KB); most allocs tick {} = {} ({} KB, {:.3} ms)", v.iter().map(|x| x.0).sum::<f32>() / n, v.iter().map(|x| x.1).sum::<u64>() as f32 / n, slow.0, slow.1 .0, slow.1 .1, slow.1 .2 / 1024, big.0, big.1 .1, big.1 .2 / 1024, big.1 .0);
    (slow.1 .0, big.1 .1)
}
#[test] fn bursts() {
    // The exact fight in which one capped laptop run showed a 5.7 ms tick. Same seed = same work every time, so a spike caused by the sim must repeat on the same tick.
    let r = reg(); let w = Arc::new(world(&r, true));
    for run in 0..3 {
        let mut s = Sim::new(w.clone(), &r, &SimConfig { seed: 21, bots: 49, ground_start: true }); s.storm.active = false; let mut sc = script::Script::new(50, 4); let mut inp = vec![InputFrame::default(); 50];
        let k = [ItemKind::AssaultRifle, ItemKind::Smg, ItemKind::PumpShotgun, ItemKind::TacShotgun, ItemKind::Sniper]; for i in 0..50 { arm(&mut s, i, k[i % 5]); s.actors[i].res = [500; 3]; }
        let mut v = vec![]; for _ in 0..1800 { sc.think(&s, &mut inp); for a in &mut s.actors { if a.alive { a.health = 100.0; a.ammo = [200; 5]; } } v.push(timed(&mut s, &inp)); s.events.clear(); }
        report(&format!("forest fight run {run}"), &v);
    }
    // ~1700 pieces hanging from one destructible pillar, loot lying all over them, pillar destroyed.
    let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("tree"), pos: vec3(2.5, Y, 2.5), rot: Quat::IDENTITY, scale: 1.4, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: 20.0, yield_: 10 }), surface: Surface::Wood, solid: true });
    let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 1, bots: 49, ground_start: true }); s.storm.active = false;
    for i in 0..50 { s.actors[i].mv = pal_move::MoveState::spawn(vec3(i as f32 * 3.0 - 75.0, Y, 110.0), 0.0, MoveMode::Ground); } s.actors[0].mv = pal_move::MoveState::spawn(vec3(2.5, Y, 9.0), 0.0, MoveMode::Ground); arm(&mut s, 0, ItemKind::AssaultRifle);
    let mut put = |kind, cell: IVec3, edge| s.build.place(&Placement { key: SlotKey { kind, cell, edge }, rot: 0, valid: true }, Resource::Wood, 0, &mut s.phys).is_some() as usize;
    let mut n = 0; for d in 0..=14i32 { for x in -d..=d { for z in -d..=d { if x.abs().max(z.abs()) == d { n += put(PieceKind::Floor, ivec3(x, 3, z), 0); } } } }
    for x in -14..=14 { for z in (-14..=14).step_by(2) { n += put(PieceKind::Wall, ivec3(x, 3, z), 0); } for z in -14..=14 { if (x + z) % 2 == 0 { n += put(PieceKind::Wall, ivec3(x, 3, z), 1); } } }
    println!("{n} pieces on one pillar"); assert!(n > 1200);
    for x in -14..14 { for z in -14..14 { s.spawn_pickup(Stack::new(ItemKind::Bandage, Rarity::Common, 1), vec3(x as f32 * 5.0 + 1.5, 13.0, z as f32 * 5.0 + 1.5), Vec3::ZERO); } }
    let mut v = vec![]; let mut most = 0; for _ in 0..240 { let i = idle(&s); v.push(timed(&mut s, &i)); s.events.clear(); } report("standing", &v); assert_eq!(s.build.pieces.len(), n);
    v.clear(); for t in 0..900 { let mut i = idle(&s); look_at(&s, 0, vec3(2.5, Y + 1.5, 2.5), &mut i[0]); i[0].fire = t < 5; v.push(timed(&mut s, &i)); most = most.max(count(&s.events, |e| matches!(e, GameEvent::PieceDestroyed { .. }))); s.events.clear(); }
    let (ms, _) = report("collapse", &v); println!("up to {most} pieces destroyed in one tick, {} left", s.build.pieces.len());
    assert!(!s.objects[0].alive && s.build.pieces.is_empty()); assert!(s.pickups.iter().all(|p| p.resting && (p.pos.y - Y).abs() < 0.1), "loot fell with it"); assert!(ms < 16.0, "collapse tick {ms} ms");
}
