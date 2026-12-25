//! How many matches fit on one core?  capacity [matches on this one thread] [actors] [sim seconds]
//! All matches run on ONE thread in turn, as a server core would run them, so their data compete for the same caches. Prints JSON.
use pal_server::{host::Host, island};
use std::time::Instant;
fn rss() -> f64 { std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1)?.parse::<f64>().ok()).map_or(0.0, |p| p * 4096.0 / 1048576.0) }
fn cpu() -> f64 { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 * 1e-6 }
fn q(v: &mut [f64], p: f64) -> f64 { v.sort_by(|a, b| a.total_cmp(b)); v.get(((v.len() as f64 - 1.0) * p) as usize).copied().unwrap_or(0.0) }
fn main() {
    let a: Vec<f64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let g = |i: usize, d: f64| a.get(i).copied().unwrap_or(d);
    let (n, actors, secs) = (g(0, 4.0) as usize, g(1, 50.0) as u32, g(2, 300.0));
    let t = Instant::now(); let isl = island::build(1); let (built, base) = (t.elapsed().as_secs_f64(), rss());
    let t = Instant::now(); let mut m: Vec<Host> = (0..n).map(|i| Host::new(&isl, 7 + i as u64, actors, 0, 0.5, false)).collect(); let make = t.elapsed().as_secs_f64() / n as f64; let per = (rss() - base) / n as f64;
    // matches of one server start at different times
    let (mut all, mut one, mut think, mut step) = (vec![], vec![], vec![], vec![]); let mut windows = vec![];
    for tick in 0..(secs * 60.0) as u64 {
        let t0 = cpu(); for (i, h) in m.iter_mut().enumerate() { if tick < i as u64 * 7 { continue } let a = cpu(); h.think(); let b = cpu(); h.step(); let c = cpu(); h.sim.events.clear(); one.push(c - a); think.push(b - a); step.push(c - b) }
        all.push(cpu() - t0);
        if tick % 3600 == 3599 { let w = &all[all.len() - 3600..]; windows.push(format!("{:.2}", w.iter().sum::<f64>() / 3600.0 / n as f64)) }
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64; let over = |ms: f64| all.iter().filter(|x| **x > ms).count(); let (o8, o16) = (over(8.33), over(16.67)); let alive: Vec<usize> = m.iter().map(|h| h.sim.alive()).collect(); let pieces: Vec<usize> = m.iter().map(|h| h.sim.build.pieces.len()).collect();
    println!("{{\"matches\":{n},\"actors\":{actors},\"sim_secs\":{secs},\"island_s\":{built:.1},\"island_mb\":{base:.0},\"match_make_s\":{make:.2},\"match_mb\":{per:.0},\"end_mb\":{:.0},\"round_ms\":{{\"mean\":{:.3},\"p95\":{:.3},\"p99\":{:.3},\"max\":{:.3}}},\"over_8ms\":{o8},\"over_16ms\":{o16},\"match_tick_ms\":{{\"mean\":{:.3},\"p95\":{:.3},\"p99\":{:.3},\"max\":{:.3}}},\"think_mean\":{:.3},\"step_mean\":{:.3},\"mean_by_minute\":[{}],\"alive\":{alive:?},\"pieces\":{pieces:?}}}",
        rss(), mean(&all), q(&mut all.clone(), 0.95), q(&mut all.clone(), 0.99), q(&mut all.clone(), 1.0), mean(&one), q(&mut one.clone(), 0.95), q(&mut one.clone(), 0.99), q(&mut one.clone(), 1.0), mean(&think), mean(&step), windows.join(","));
}
