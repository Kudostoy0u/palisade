//! Timings with 5000 pieces standing.
use pal_build::*;
use pal_core::{phys::*, *};
use std::time::Instant;
fn stats(name: &str, mut v: Vec<f64>) { v.sort_by(f64::total_cmp); let n = v.len(); println!("{name:<34} n {n:>5}  median {:>8.2} us  p99 {:>8.2} us  max {:>8.2} us", v[n / 2], v[n * 99 / 100], v[n - 1]) }
fn us(t: Instant) -> f64 { t.elapsed().as_secs_f64() * 1e6 }
fn main() {
    let mut ph = PhysWorld::new(HeightField::flat(513, 4.0, 0.0)); let mut b = BuildWorld::default(); let mut r = math::Rng::new(1); let mut place = vec![]; let mut ids = vec![];
    // a town of 1x1 towers, 10 levels, ramps, floors and walls, some of them joined by bridges
    'a: for l in 0..12 { for x in 0..13 { for z in 0..13 { for k in 0..4 { let c = ivec3(x * 2 - 12, l, z * 2 - 12); let key = match k { 0 | 1 => SlotKey::wall(c, (l as u8 + k) & 3), 2 => SlotKey::flat(PieceKind::Ramp, c), _ => SlotKey::flat(PieceKind::Floor, if l % 3 == 2 { c + IVec3::X } else { c + IVec3::Y }) };
        let t = Instant::now(); let id = b.place(&Placement { key, rot: (l & 3) as u8, valid: true }, Resource::Wood, 0, &mut ph); if let Some(i) = id { place.push(us(t)); ids.push(i) } if b.pieces.len() >= 5000 { break 'a } } } } }
    println!("{} pieces", b.pieces.len()); stats("place", place);
    let mut t0 = vec![]; for _ in 0..240 { let t = Instant::now(); b.tick(1.0 / 60.0, &mut ph); t0.push(us(t)) } stats("tick, all 5000 under construction", t0); let mut t1 = vec![]; for _ in 0..240 { let t = Instant::now(); b.tick(1.0 / 60.0, &mut ph); t1.push(us(t)) } stats("tick, idle", t1);
    let mut tg = vec![]; for i in 0..4000 { let p = vec3(r.range(-60., 60.), r.range(0., 44.), r.range(-60., 60.)); let k = [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid][i % 4]; let t = Instant::now(); std::hint::black_box(b.target(p, r.range(-3., 3.), r.range(-1., 1.), p, k, 0, &ph)); tg.push(us(t)) } stats("target", tg);
    let mut e = vec![]; for i in 0..1000 { let id = *r.pick(&ids); let m = *r.pick(legal_masks(b.pieces[&id].key.kind)); let t = Instant::now(); b.apply_edit(id, if i % 2 == 0 { m } else { 0 }, &mut ph); e.push(us(t)) } stats("edit", e);
    let mut h = vec![]; for _ in 0..1000 { let id = *r.pick(&ids); let t = Instant::now(); b.damage(id, 1.0, &mut ph); h.push(us(t)) } stats("damage, survives", h);
    let (mut d, mut c) = (vec![], vec![]); while b.pieces.len() > 1500 { let mut live: Vec<u32> = b.pieces.keys().copied().collect(); live.sort(); let id = *r.pick(&live); let t = Instant::now(); b.damage(id, 1e6, &mut ph); d.push(us(t)); for _ in 0..12 { let t = Instant::now(); let n = b.tick(1.0 / 60.0, &mut ph).len(); if n > 0 { c.push(us(t)) } } } stats("damage, destroys (support search)", d); stats("tick, dropping pieces", c);
    // worst case: one column carrying a 40 x 40 deck
    let mut b = BuildWorld::default(); let mut ph = PhysWorld::new(HeightField::flat(513, 4.0, 0.0)); let mut put = |b: &mut BuildWorld, k: SlotKey| b.place(&Placement { key: k, rot: 0, valid: true }, Resource::Wood, 0, &mut ph); let leg = put(&mut b, SlotKey::wall(ivec3(0, 0, 0), 0)); for x in 0..40 { for z in 0..40 { put(&mut b, SlotKey::flat(PieceKind::Floor, ivec3(x, 1, z))); } }
    let n = b.pieces.len(); let t = Instant::now(); if let Some(l) = leg { b.damage(l, 1e6, &mut ph); } println!("cutting the only leg of a {n}-piece deck: {:.0} us", us(t)); let mut worst = 0.0f64; let mut secs = 0.0; while !b.pieces.is_empty() && secs < 10.0 { let t = Instant::now(); b.tick(1.0 / 60.0, &mut ph); worst = worst.max(us(t)); secs += 1.0 / 60.0 } println!("  worst tick while it falls {worst:.0} us, gone after {secs:.1} s, {} left", b.pieces.len());
}
