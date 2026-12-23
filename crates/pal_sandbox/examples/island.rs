//! Plans the sandbox on the real island: counts, a map, and the time per tick. `cargo run --release -p pal_sandbox --example island [seed]`
use pal_core::*;
use pal_sandbox::*;
use pal_sim::*;
use std::{sync::Arc, time::Instant};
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
    let mut im = Image::new(1000, 1000); let k = 1000.0 / (2.0 * WORLD_HALF); for y in 0..1000 { for x in 0..1000 { let (wx, wz) = (x as f32 / k - WORLD_HALF, y as f32 / k - WORLD_HALF); let h = s.phys.ground(wx, wz); let c = if s.water_level(wx, wz).is_some_and(|l| l > h) || h < 0.0 { [40, 70, 100, 255] } else { let v = (90.0 + h * 1.6).min(210.0) as u8; [v, v, v - 10, 255] }; im.px[y * 1000 + x] = c } }
    for f in &sites.food { let c = [[230, 40, 30, 255], [250, 120, 200, 255], [40, 190, 250, 255], [40, 220, 60, 255]][f.food as usize]; let (x, y) = (((f.pos.x + WORLD_HALF) * k) as i32, ((f.pos.z + WORLD_HALF) * k) as i32); for j in -2..=2 { for i in -2..=2 { if let Some(p) = im.px.get_mut(((y + j) * 1000 + x + i).max(0) as usize) { *p = c } } } }
    std::fs::create_dir_all("shots/pal_sandbox").ok(); im.save_png("shots/pal_sandbox/map.png").ok();
    // everybody on the ground beside food and searching every 40 ticks
    let mut sb = Sandbox::with_sites(&mut s, sites, seed); let mut a = bots::Assist::new(&s); s.phase = Phase::Playing; let n = sb.food.items.len();
    if n == 0 { println!("no food placed"); return }
    for (k, x) in s.actors.iter_mut().enumerate() { let p = sb.food.items[(k * n / 50).min(n - 1)].pos; x.mv = pal_move::MoveState::spawn(p + glam::Vec3::X, 0.0, MoveMode::Ground); x.health = 60.0; }
    let (mut t0, mut worst) = (0.0f64, 0.0f64); let n = 3600; for i in 0..n { let mut inp: Vec<InputFrame> = s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, use_pressed: i % 40 == 0, ..Default::default() }).collect();
        let t = Instant::now(); a.run(&mut sb, &s, &mut inp, &|_| true); for k in 0..50 { sb.claim(k) } sb.before(&mut s, &mut inp); let mut d = t.elapsed().as_secs_f64(); s.step(&inp); let t = Instant::now(); sb.after(&mut s); d += t.elapsed().as_secs_f64(); t0 += d; worst = worst.max(d); s.events.clear(); }
    println!("tick mean {:.4} ms, worst {:.4} ms, bots ate {} gave up {}", t0 / n as f64 * 1e3, worst * 1e3, a.eaten, a.given_up);
}
