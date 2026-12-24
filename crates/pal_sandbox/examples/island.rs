//! Plans the sandbox on the real island: counts, a map, and the time per tick. `cargo run --release -p pal_sandbox --example island [seed]`
use pal_core::*;
use pal_sandbox::*;
use pal_sim::*;
use std::{sync::Arc, time::Instant};
/// Counts heap requests while `ON`, to show that a tick makes none.
struct Count;
static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false); static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
use std::{alloc::{GlobalAlloc, Layout, System}, sync::atomic::Ordering::Relaxed};
unsafe impl GlobalAlloc for Count { unsafe fn alloc(&self, l: Layout) -> *mut u8 { if ON.load(Relaxed) { N.fetch_add(1, Relaxed); } System.alloc(l) } unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l) } }
#[global_allocator]
static A: Count = Count;
fn main() {
    let seed = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(7u64);
    let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_world::register(&mut r); pal_sandbox::register(&mut r);
    let w = Arc::new(pal_world::generate(seed, &r)); let mut s = Sim::new(w.clone(), &r, &SimConfig { seed, bots: 49, ground_start: false });
    let t = Instant::now(); let sites = Sites::plan(&w, &r, &s.phys, seed); println!("plan {:.0} ms", t.elapsed().as_secs_f32() * 1e3);
    for f in Food::ALL { println!("{:?}: {}", f, sites.food.iter().filter(|s| s.food == f).count()) }
    for k in [TankKind::Pump, TankKind::Drum] { println!("{:?}s: {}", k, sites.tanks.iter().filter(|t| t.kind == k).count()) }
    println!("Works: {:?}", sites.works);
    for t in sites.tanks.iter().filter(|t| t.kind == TankKind::Pump) { println!("Pump at {:.0} {:.0} {:.0}", t.pos.x, t.pos.y, t.pos.z) }
    println!("Lines: {}", sites.lines.len()); for l in &sites.lines { println!("Line {:.0},{:.0} y {:.0} -> {:.0},{:.0} y {:.0}, {:.0} m, on {:?}", l.a.x, l.a.z, l.a.y, l.b.x, l.b.z, l.b.y, l.a.distance(l.b), l.on[0]) }
    println!("Ripples: {}  Racks: {}  Spared roofs: {}  Caches: {}", sites.ripples.len(), sites.racks.len(), sites.spare.len(), sites.caches.len()); for (p, y) in &sites.racks { println!("Rack {:.0} {:.1} {:.0} yaw {:.2}", p.x, p.y, p.z, y) }
    let mut im = Image::new(1000, 1000); let k = 1000.0 / (2.0 * WORLD_HALF); for y in 0..1000 { for x in 0..1000 { let (wx, wz) = (x as f32 / k - WORLD_HALF, y as f32 / k - WORLD_HALF); let h = s.phys.ground(wx, wz); let c = if s.water_level(wx, wz).is_some_and(|l| l > h) || h < 0.0 { [40, 70, 100, 255] } else { let v = (90.0 + h * 1.6).min(210.0) as u8; [v, v, v - 10, 255] }; im.px[y * 1000 + x] = c } }
    for f in &sites.food { let c = [[230, 40, 30, 255], [250, 120, 200, 255], [40, 190, 250, 255], [40, 220, 60, 255]][f.food as usize]; let (x, y) = (((f.pos.x + WORLD_HALF) * k) as i32, ((f.pos.z + WORLD_HALF) * k) as i32); for j in -2..=2 { for i in -2..=2 { if let Some(p) = im.px.get_mut(((y + j) * 1000 + x + i).max(0) as usize) { *p = c } } } }
    for (p, c, r) in sites.ripples.iter().map(|p| (*p, [120, 240, 255, 255], 3)).chain(sites.racks.iter().map(|p| (p.0, [255, 170, 40, 255], 3))).chain(sites.caches.iter().map(|p| (p.0, [255, 80, 255, 255], 4))) { let (x, y) = (((p.x + WORLD_HALF) * k) as i32, ((p.z + WORLD_HALF) * k) as i32); for j in -r..=r { for i in -r..=r { if let Some(p) = im.px.get_mut(((y + j) * 1000 + x + i).max(0) as usize) { *p = c } } } }
    std::fs::create_dir_all("shots/pal_sandbox").ok(); im.save_png("shots/pal_sandbox/map.png").ok();
    { let sb = Sandbox::with_sites(&mut Sim::new(w.clone(), &r, &SimConfig { seed, bots: 1, ground_start: true }), Sites { ripples: sites.ripples.clone(), racks: sites.racks.clone(), ..Default::default() }, seed); let mut n = 0; for q in &sites.racks { if let Some((k, p, y, secs)) = sb.fishing_place(&s, q.0) { if k == q.0 { n += 1; println!("Fishing place {:.1} {:.1} {:.1} yaw {y:.2} hold {secs:.2} s, rack {:.1} m away", p.x, p.y, p.z, k.distance(p)) } } } println!("{n} of {} racks have a place to cast from", sites.racks.len()) }
    // everybody on the ground beside food and searching every 40 ticks
    let mut sb = Sandbox::with_sites(&mut s, sites, seed); let mut a = bots::Assist::new(&s); s.phase = Phase::Playing; let n = sb.food.items.len();
    if n == 0 { println!("no food placed"); return }
    for (k, x) in s.actors.iter_mut().enumerate() { let p = sb.food.items[(k * n / 50).min(n - 1)].pos; x.mv = pal_move::MoveState::spawn(p + glam::Vec3::X, 0.0, MoveMode::Ground); x.health = 60.0; }
    let (mut t0, mut worst) = (0.0f64, 0.0f64); let n = 3600; for i in 0..n { let mut inp: Vec<InputFrame> = s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, use_pressed: i % 40 == 0, ..Default::default() }).collect();
        let t = Instant::now(); a.run(&mut sb, &s, &mut inp, &|_| true); for k in 0..50 { sb.claim(k) } sb.before(&mut s, &mut inp); let mut d = t.elapsed().as_secs_f64(); s.step(&inp); let t = Instant::now(); sb.after(&mut s); d += t.elapsed().as_secs_f64(); t0 += d; worst = worst.max(d); s.events.clear(); }
    println!("tick mean {:.4} ms, worst {:.4} ms, bots ate {} gave up {}", t0 / n as f64 * 1e3, worst * 1e3, a.eaten, a.given_up);
    // everything at once: 14 riders, 14 anglers, 10 bathers, the rest eat, and every second another tank blows up
    let w2 = sb.pools.pools.first().map(|p| p.pos); let (ends, racks): (Vec<_>, Vec<_>) = (sb.lines.lines.iter().map(|l| (l.a, l.b)).collect(), sb.fish.racks.iter().map(|r| r.pos).collect()); let mut fire = [false; 50];
    let place = |s: &mut Sim, k: usize, p: glam::Vec3, to: glam::Vec3| { let yaw = math::dir_to_yaw_pitch(to - p).0; let x = &mut s.actors[k]; x.mv = pal_move::MoveState::spawn(p, yaw, MoveMode::Ground); x.health = 60.0; x.shield = 0.0; x.bot = false };
    let (mut t0, mut worst, mut slow, mut allocs, mut most, mut rides, mut pulls, mut blasts) = (0.0f64, 0.0f64, 0, 0u64, 0u64, 0, 0, 0); let n = 7200;
    for i in 0..n { if i % 900 == 0 { for k in 0..50 { if k < 14 && !ends.is_empty() { let (a, b) = ends[k % ends.len()]; let d = (b - a).normalize_or(glam::Vec3::X); let p = a + glam::vec3(d.x, 0.0, d.z) * 1.6 + glam::Vec3::Y * 0.2; place(&mut s, k, p, b) } else if k < 28 && !racks.is_empty() { let r = racks[k % racks.len()]; let q = sb.fish.spots.iter().map(|q| q.pos).min_by(|a, b| a.distance(r).total_cmp(&b.distance(r))).unwrap_or(r); let mut p = r + (q - r).normalize_or(glam::Vec3::X) * 1.0; p.y = r.y; place(&mut s, k, p, q); s.actors[k].slots = [None; 5]; s.actors[k].slots[0] = Some(Stack::new(pal_sandbox::kinds::TideRod, Rarity::Common, 1)); s.actors[k].selected = 1 } else if let (true, Some(p)) = (k < 38, w2) { place(&mut s, k, p + glam::vec3((k % 3) as f32 * 0.6 - 0.6, 0.3, (k % 4) as f32 * 0.5 - 0.7), p) } } }
        if i % 60 == 0 { if let Some(t) = sb.fuel.tanks.iter_mut().find(|t| !t.dead && t.fuse.is_none()) { t.fuse = Some((0.2, 0.2)); blasts += 1 } }
        let mut inp: Vec<InputFrame> = s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: 0.0, use_pressed: i % 40 == 5, ..Default::default() }).collect();
        for k in 14..28 { let was = fire[k]; fire[k] = match sb.cast(k as ActorId) { None => !was, Some(c) => match c.stage { FishStage::Charge => c.power < 0.75, FishStage::Bite => c.t > 0.3, FishStage::Reel => { pulls += 1; c.strain < if c.pulling() { 0.35 } else { 0.7 } } _ => false } }; inp[k].fire = fire[k]; inp[k].fire_pressed = fire[k] && !was }
        rides += (0..14).filter(|k| sb.ride(*k).is_some()).count(); N.store(0, Relaxed); ON.store(true, Relaxed); let t = Instant::now(); sb.before(&mut s, &mut inp); let mut d = t.elapsed().as_secs_f64(); ON.store(false, Relaxed); s.step(&inp); ON.store(true, Relaxed); let t = Instant::now(); sb.after(&mut s); d += t.elapsed().as_secs_f64(); ON.store(false, Relaxed);
        let a = N.load(Relaxed); allocs += a; most = most.max(a); t0 += d; worst = worst.max(d); slow += (d > 0.0003) as u32; if d > 0.0003 { println!("tick {i}: {:.3} ms", d * 1e3) } s.events.clear(); }
    println!("{} tanks left of {}", sb.fuel.tanks.iter().filter(|t| !t.dead).count(), sb.fuel.tanks.len()); println!("busy: mean {:.4} ms, worst {:.4} ms, {slow} ticks over 0.3 ms; {rides} rider ticks, {pulls} reeling ticks, {} landed, {blasts} blasts; {allocs} allocations, at most {most} in one tick", t0 / n as f64 * 1e3, worst * 1e3, sb.fish.landed);
}
