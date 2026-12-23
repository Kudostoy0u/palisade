//! A match under way must not allocate: counts every allocation of this process, so it is the only test in this file.
use pal_core::*;
use pal_profile::*;
use std::{alloc::*, sync::atomic::{AtomicU64, Ordering::Relaxed}};
struct Count; static N: AtomicU64 = AtomicU64::new(0);
unsafe impl GlobalAlloc for Count { unsafe fn alloc(&self, l: Layout) -> *mut u8 { N.fetch_add(1, Relaxed); System.alloc(l) } unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l) } }
#[global_allocator] static A: Count = Count;
#[test] fn a_match_does_not_allocate() {
    let pois: Vec<Poi> = (0..16).map(|i| Poi { name: format!("Place {i}"), pos: vec2(i as f32 * 200.0, 0.0), radius: 80.0, named: true }).collect(); let mut p = Profile::new(1); p.set_places(&pois); p.begin(MatchInfo { local: 0, players: 50, ..Default::default() }); p.event(&GameEvent::TransportStart); p.event(&GameEvent::TransportJump { actor: 0, pos: Vec3::ZERO });
    let before = N.load(Relaxed); let t = std::time::Instant::now(); let frames = 60 * 60 * 15u32;
    for f in 0..frames { let a = f % 50; let pos = vec3(f as f32 * 0.06, 0.0, 0.0);
        for e in [GameEvent::Footstep { actor: a, pos, surface: Surface::Grass, loud: 1.0 }, GameEvent::Shot { actor: a, item: ItemKind::Smg, muzzle: pos, dir: Vec3::Z }, GameEvent::Damage { target: (a + 1) % 50, by: Some(a), amount: 17.0, head: a == 0, shield: false, pos }, GameEvent::PiecePlaced { actor: a, piece: f, kind: PieceKind::Ramp, res: Resource::Brick, pos },
            GameEvent::HarvestHit { actor: a, pos, nrm: Vec3::Y, surface: Surface::Wood, res: Resource::Wood, amount: 9, crit: true }, GameEvent::Eliminated { actor: 1 + a % 49, by: Some(a), item: None, pos }] { p.event(&e) }
        if f % 500 == 0 { p.opened(Found::Locker) } p.tick(&LocalTick { dt: 1.0 / 60.0, pos, mode: MoveMode::Ground, circle: f / 6800 }); std::hint::black_box(p.notice().map(|n| n.line.marks)); p.take_dirty(); }
    let (n, us) = (N.load(Relaxed) - before, t.elapsed().as_secs_f64() * 1e6 / frames as f64); println!("{n} allocations, {us:.3} us per frame with 6 events"); assert_eq!(n, 0);
}
