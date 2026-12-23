//! CPU of the mixer under load, bank build time, a mixed scenario WAV, and (with --device) a volume-zero run on the real output.
//! Run the binary directly (target/release/examples/stress) for honest timings.
use pal_audio::*; use pal_core::*; use std::time::{Duration, Instant};
#[path = "../tests/events.rs"] mod events; use events::*;
fn busy() -> Ambient { Ambient { mode: MoveMode::Glide, altitude: 60.0, in_storm: true, transport: Some(vec3(20.0, 50.0, 0.0)), chests: (0..6).map(|i| vec3(6.0 + i as f32, 1.0, 2.0)).collect(), near_water: 1.0, forest: 1.0, indoors: 0.3, low_health: true, ..Ambient::default() } }
/// CPU time of this thread: immune to other processes stealing the core
fn cpu() -> f64 { #[repr(C)] struct T { s: i64, n: i64 } extern "C" { fn clock_gettime(id: i32, t: *mut T) -> i32; } let mut t = T { s: 0, n: 0 }; unsafe { clock_gettime(if cfg!(target_os = "macos") { 16 } else { 3 }, &mut t); } t.s as f64 + t.n as f64 * 1e-9 }
fn main() {
    let l = Listener { pos: vec3(3.0, 2.0, 1.0), yaw: 0.4, vel: vec3(5.0, -7.0, 14.0) }; let s = Settings { volume: 1.0, music: 1.0, ..Settings::default() };
    if std::env::args().any(|a| a == "--device") {
        for (n, per_s, amb) in [("hammer 200 ev/s, every loop on", 200.0, busy()), ("heavy fight 30 ev/s", 30.0, Ambient { forest: 0.6, near_water: 0.3, storm_dist: 150.0, chests: vec![l.pos + Vec3::X * 5.0], ..Ambient::default() })] {
            let t = Instant::now(); let mut a = Audio::new(); let open = t.elapsed(); let z = Settings { volume: 0.0, music: 0.0, ..s }; let mut r = math::Rng::new(3); let mut ready = None; let mut due = 0.0;
            while t.elapsed() < Duration::from_secs(9) { if ready.is_none() && a.ready() { ready = Some(t.elapsed()) } due += per_s * 0.016; while due >= 1.0 { due -= 1.0; a.event(&random_event(&mut r, l.pos), 0) } a.vehicles(&fleet(t.elapsed().as_secs_f32(), l.pos)); a.swimmers(&swimmers(t.elapsed().as_secs_f32(), l.pos), 0); a.update(&l, &z, MusicMood::Tension, &amb); std::thread::sleep(Duration::from_millis(16)) }
            println!("{n}: new() {open:.0?}, sfx ready {ready:.0?}\n  {:?}", a.stats());
        }
        return
    }
    let t = Instant::now(); let mut a = Audio::offline(); println!("bank total {:?}  {:?} MB", t.elapsed(), a.stats().bank_bytes / 1_000_000); println!("sfx {} ms, music {} ms", a.stats().bank_ms, a.stats().music_ms);
    // cost by component, steady state
    if std::env::args().any(|a| a == "--parts") {
        let quiet = Ambient { mode: MoveMode::Transport, storm_dist: 9999.0, ..Ambient::default() }; let mut b = [0f32; 1024];
        let mut go = |n: &str, amb: &Ambient, mood: MusicMood, shots: u32, spatial: bool, bed: f32| { a.stop_all(); a.set_ambience(bed); let mut tot = 0.0; let mut vs = 0; for k in 0..1200u32 { for j in 0..shots { let actor = if spatial { 3 } else { 0 }; if k % 4 == j % 4 { a.event(&GameEvent::Impact { pos: l.pos + vec3(6.0, 0.0, j as f32), nrm: Vec3::Y, surface: [Surface::Metal, Surface::Glass, Surface::Rock, Surface::Wood, Surface::Water, Surface::Brick, Surface::Sand, Surface::Snow][j as usize % 8] }, actor) } } a.update_dt(512.0 / 48e3, &l, &s, mood, amb); let t = cpu(); a.render(&mut b); if k > 400 { tot += cpu() - t; vs += a.stats().voices } } println!("{n:<22} {:.2}%  voices {}", tot / (799.0 * 512.0 / 48e3) * 100.0, vs / 799) };
        go("engine idle", &quiet, MusicMood::None, 0, false, 0.0); go("3 tension stems", &Ambient { in_storm: true, ..quiet.clone() }, MusicMood::Tension, 0, false, 0.0); go("all beds + loops", &busy(), MusicMood::None, 0, false, 1.0); go("impacts", &quiet, MusicMood::None, 24, true, 0.0); return
    }
    let mut r = math::Rng::new(5); let mut b = [0f32; 1024]; let (mut tot, mut each) = (0f64, vec![]); let mut due = 0.0; let mut pk = 0f32;
    let dt = 512.0 / 48_000.0; for k in 0..(60.0 / dt) as usize { due += 200.0 * dt; while due >= 1.0 { due -= 1.0; a.event(&random_event(&mut r, l.pos), 0) } a.vehicles(&fleet(k as f32 * dt, l.pos)); a.swimmers(&swimmers(k as f32 * dt, l.pos), 0); a.update_dt(dt, &l, &s, MusicMood::Tension, &busy()); let t = cpu(); a.render(&mut b); let e = cpu() - t; if k > 8 { tot += e; each.push(e) } for x in b { assert!(x.is_finite()); pk = pk.max(x.abs()) } }
    each.sort_by(f64::total_cmp); let n = each.len(); let us = |q: f64| each[((n - 1) as f64 * q) as usize] * 1e6;
    println!("200 ev/s for 60 s: callback CPU {:.2}% of a core (best-quartile {:.2}%), median {:.0} us, p99 {:.0} us, max {:.0} us of a 10667 us buffer, peak {pk:.3}\n{:?}", tot / (n as f64 * dt as f64) * 100.0, us(0.25) / 106.67, us(0.5), us(0.99), us(1.0), a.stats());
}
