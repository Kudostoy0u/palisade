//! Real-time safety and correctness of the mixer. Everything renders to memory; no device is opened.
use pal_audio::{dsp, engine::*, sfx::*, *};
use pal_core::*;
mod events; use events::*;
use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell, sync::atomic::{AtomicU64, Ordering::*}};
struct Count; static ALLOCS: AtomicU64 = AtomicU64::new(0);
thread_local! { static ARMED: Cell<bool> = const { Cell::new(false) }; }
fn note() { if ARMED.try_with(|a| a.get()).unwrap_or(false) { ALLOCS.fetch_add(1, Relaxed); } }
unsafe impl GlobalAlloc for Count { unsafe fn alloc(&self, l: Layout) -> *mut u8 { note(); System.alloc(l) } unsafe fn dealloc(&self, p: *mut u8, l: Layout) { note(); System.dealloc(p, l) } }
#[global_allocator] static A: Count = Count;
const FRAME: usize = 800;
fn on() -> Settings { Settings { volume: 1.0, music: 0.0, ..Settings::default() } }
fn quiet() -> Ambient { Ambient { mode: MoveMode::Transport, storm_dist: 9999.0, ..Ambient::default() } }
fn run(a: &mut Audio, secs: f32, out: &mut Vec<f32>, l: &Listener, s: &Settings, m: MusicMood, amb: &Ambient) { let mut b = [0f32; FRAME * 2]; for _ in 0..(secs * 60.0) as usize { a.update_dt(1.0 / 60.0, l, s, m, amb); a.render(&mut b); out.extend_from_slice(&b) } }
fn rms(v: impl Iterator<Item = f32>) -> f32 { let (mut s, mut n) = (0f64, 0u32); for x in v { s += (x * x) as f64; n += 1 } (s / n.max(1) as f64).sqrt() as f32 }

#[test] fn hammer_is_finite_bounded_and_allocation_free() {
    let mut a = Audio::offline_shared(false); let mut r = math::Rng::new(9); let l = Listener { pos: vec3(3.0, 2.0, 1.0), ..Listener::default() };
    let amb = Ambient { mode: MoveMode::Glide, altitude: 60.0, in_storm: true, transport: Some(vec3(20.0, 50.0, 0.0)), chests: vec![vec3(6.0, 1.0, 2.0); 6], near_water: 1.0, forest: 1.0, low_health: true, ..Ambient::default() };
    let mut b = [0f32; FRAME * 2]; let mut pk = 0f32; let mut due = 0.0;
    for f in 0..60 * 20 { due += 200.0 / 60.0; while due >= 1.0 { due -= 1.0; let mut e = random_event(&mut r, l.pos); if f % 97 == 0 { e = GameEvent::Explosion { pos: Vec3::NAN, radius: f32::NAN } } a.event(&e, 0) }
        a.vehicles(&fleet(f as f32 / 60.0, l.pos)); a.swimmers(&swimmers(f as f32 / 60.0, l.pos), 0); a.update_dt(1.0 / 60.0, &l, &on(), MusicMood::None, &amb); ARMED.with(|x| x.set(true)); a.render(&mut b); ARMED.with(|x| x.set(false));
        for x in &b { assert!(x.is_finite()); pk = pk.max(x.abs()) } }
    let s = a.stats(); println!("{s:?} peak {pk}"); assert!(pk > 0.1 && pk <= 0.8901, "peak {pk}"); assert_eq!(ALLOCS.load(Relaxed), 0, "allocation in the audio callback"); assert_eq!(s.nan_resets, 0); assert_eq!(s.dropped_cmds, 0); assert!(s.peak_voices as usize > 64);
}
#[test] fn direction_height_and_distance_are_readable() {
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let l = Listener { pos: vec3(0.0, 1.5, 0.0), ..Listener::default() }; let mut w = vec![]; run(&mut a, 0.5, &mut w, &l, &on(), MusicMood::None, &quiet());
    let mut hear = |p: Vec3| { let mut v = vec![]; for k in 0..4 { let _ = k; a.event(&GameEvent::Footstep { actor: 7, pos: p, surface: Surface::Wood, loud: 1.0 }, 0); run(&mut a, 0.5, &mut v, &l, &on(), MusicMood::None, &quiet()) } v };
    let lr = |v: &[f32]| (rms(v.iter().step_by(2).copied()), rms(v.iter().skip(1).step_by(2).copied())); let hf = |v: &[f32]| { let m = dsp::S(v.chunks(2).map(|c| c[0] + c[1]).collect()); rms(m.clone().hp(1500.0).0.into_iter()) / rms(m.0.into_iter()) }; let lf = |v: &[f32]| { let m = dsp::S(v.chunks(2).map(|c| c[0] + c[1]).collect()); rms(m.clone().lp4(250.0).0.into_iter()) / rms(m.0.into_iter()) };
    let right = hear(vec3(6.0, 0.0, 0.0)); let (x, y) = lr(&right); assert!(y > x * 1.8, "right ear leads: {x} {y}"); let left = hear(vec3(-6.0, 0.0, 0.0)); let (x, y) = lr(&left); assert!(x > y * 1.8);
    // inter-aural delay: cross-correlation peak within 0.2..0.8 ms
    let lag = (0..48).max_by(|&i, &j| { let c = |d: usize| right.chunks(2).zip(right.chunks(2).skip(d)).map(|(a, b)| a[1] * b[0]).sum::<f32>(); c(i).total_cmp(&c(j)) }).unwrap(); println!("itd {lag} samples"); assert!((10..40).contains(&lag));
    let (level, up, down) = (hear(vec3(4.0, 0.0, -4.0)), hear(vec3(4.0, 4.5, -4.0)), hear(vec3(4.0, -4.5, -4.0))); println!("hf level {:.3} up {:.3} down {:.3}; lf {:.3} {:.3} {:.3}", hf(&level), hf(&up), hf(&down), lf(&level), lf(&up), lf(&down));
    assert!(lf(&up) < lf(&level) * 0.8, "above is thinner"); assert!(hf(&down) < hf(&level) * 0.6, "below is duller");
    let (n, f) = (lr(&hear(vec3(0.0, 0.0, -5.0))), lr(&hear(vec3(0.0, 0.0, -25.0)))); assert!(n.0 > f.0 * 2.0 && f.0 > 1e-4); let gone = lr(&hear(vec3(0.0, 0.0, -80.0))); assert!(gone.0 < n.0 * 0.05);
}
#[test] fn loops_have_no_seam_and_stop() {
    for s in Sfx::ALL.iter().filter(|s| s.def().looped) { let c = bank::render_clip(*s, 0); let n = c.data.len(); let step = |i: usize| (c.data[(i + 1) % n] as f32 - c.data[i] as f32).abs(); let mut d: Vec<f32> = (0..n - 1).map(step).collect(); d.sort_by(f32::total_cmp); assert!(step(n - 1) <= d[n * 999 / 1000] * 1.5 + 2.0, "{s:?} seam"); }
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let l = Listener::default(); let mut v = vec![];
    a.event(&GameEvent::ConsumeStart { actor: 0, item: ItemKind::ShieldBig, pos: Vec3::ZERO }, 0); run(&mut a, 1.0, &mut v, &l, &on(), MusicMood::None, &quiet()); let with = rms(v[48_000..].iter().copied());
    a.event(&GameEvent::Swap { actor: 0, item: ItemKind::Wood, pos: Vec3::ZERO }, 0); v.clear(); run(&mut a, 2.0, &mut v, &l, &on(), MusicMood::None, &quiet()); let after = rms(v[144_000..].iter().copied()); println!("consume {with} after {after}"); assert!(with > after * 3.0);
}
#[test] fn ring_is_ordered_across_threads() {
    let (mut p, mut c) = ring::ring::<u64>(256); let t = std::thread::spawn(move || { let mut n = 0u64; while n < 200_000 { if let Some(x) = c.pop() { assert_eq!(x, n); n += 1 } else { std::thread::yield_now() } } }); let mut i = 0; while i < 200_000 { if p.push(i) { i += 1 } else { std::thread::yield_now() } } t.join().unwrap();
}
#[test] fn attenuation_is_monotonic() { for d in DEFS { let mut p = 2.0; for i in 0..200 { let a = attenuation(i as f32 * d.far / 180.0, d.near, d.far); assert!(a <= p + 1e-6 && a >= 0.0); p = a } assert_eq!(p, 0.0) } }
#[test] fn weapons_sit_in_a_consistent_loudness_window() { let guns = [Sfx::ShotAr, Sfx::ShotPump, Sfx::ShotTac, Sfx::ShotSmg, Sfx::ShotPistol, Sfx::ShotSniper, Sfx::ShotLauncher, Sfx::ShotBattle, Sfx::ShotRotary, Sfx::ShotSpas, Sfx::ShotBullpup, Sfx::ShotCompact, Sfx::ShotCombat, Sfx::ShotHeavyPistol, Sfx::ShotHeavySniper, Sfx::ShotBurstRifle, Sfx::ShotRevolver, Sfx::ShotDouble, Sfx::ShotLobber]; for g in guns { for v in 0..g.def().vars as usize { let c = bank::render_clip(g, v); let f: Vec<f32> = c.data.iter().map(|x| *x as f32 * c.scale).collect(); let l = dsp::loudness(&f, 0.05); assert!((l - g.def().loud).abs() < 0.6 && (-15.0..=-7.5).contains(&l), "{g:?} {l}"); assert!(f.iter().all(|x| x.abs() <= 0.9)) } } }
#[test] fn events_follow_how_the_sim_emits_them() {
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let p = vec3(3.0, 0.0, -4.0); let l = Listener { pos: vec3(0.0, 4.0, 2.5), ..Listener::default() }; let mut v = vec![]; let step = |a: &mut Audio, ev: &[GameEvent]| -> Vec<Sfx> { run(a, 0.2, &mut vec![], &l, &on(), MusicMood::None, &quiet()); a.trace = Some(vec![]); for e in ev { a.event(e, 0) } a.trace.take().unwrap() };
    let gun = |item| GameEvent::Shot { actor: 0, item, muzzle: p, dir: Vec3::X }; let pump = GameEvent::PumpAction { actor: 0, pos: p };
    let s = step(&mut a, &[gun(ItemKind::Sniper), pump]); assert!(s.contains(&Sfx::BoltCycle) && !s.contains(&Sfx::PumpRack)); let s = step(&mut a, &[gun(ItemKind::PumpShotgun), pump]); assert!(s.contains(&Sfx::PumpRack) && !s.contains(&Sfx::BoltCycle));
    let hit = [GameEvent::Impact { pos: p, nrm: Vec3::Y, surface: Surface::Wood }, GameEvent::PieceHit { piece: 1, pos: p, res: Resource::Wood }]; assert_eq!(step(&mut a, &hit).len(), 1); assert_eq!(step(&mut a, &hit[1..]).len(), 1);
    let fly = |v: f32| GameEvent::ProjectileTrail { pos: p, vel: Vec3::X * v }; assert_eq!(step(&mut a, &[GameEvent::GrenadeThrown { actor: 0, pos: p, vel: Vec3::X * 24.0 }, fly(24.0)]), vec![Sfx::Throw]); assert_eq!(step(&mut a, &[fly(42.0)]), vec![]);
    // a cancelled heal stops its loop
    a.event(&GameEvent::ConsumeStart { actor: 0, item: ItemKind::Medkit, pos: p }, 0); run(&mut a, 0.8, &mut v, &l, &on(), MusicMood::None, &quiet()); let with = rms(v[v.len() - 24_000..].iter().copied()); a.event(&GameEvent::ConsumeCancelled { actor: 0, item: ItemKind::Medkit, pos: p }, 0); run(&mut a, 0.8, &mut v, &l, &on(), MusicMood::None, &quiet()); let after = rms(v[v.len() - 24_000..].iter().copied()); assert!(with > 1e-3 && after < with * 0.02, "{with} {after}");
}
#[test] fn enemy_steps_cut_through_the_ambience() {
    let mut a = Audio::offline_shared(false); let l = Listener { pos: vec3(0.0, 2.5, 3.0), ..Listener::default() }; let amb = Ambient { forest: 0.6, near_water: 0.4, storm_dist: 9999.0, ..Ambient::default() };
    let mono = |v: &[f32]| v.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect::<Vec<f32>>(); let mut v = vec![]; run(&mut a, 4.0, &mut v, &l, &on(), MusicMood::None, &amb); let bed = dsp::loudness(&mono(&v[192_000..]), 0.0);
    // steps alone against the resting bed: a step also ducks the bed while it sounds, so measuring the two together would hide it
    a.set_ambience(0.0); let amb = quiet(); run(&mut a, 1.0, &mut v, &l, &on(), MusicMood::None, &amb);
    for s in [Surface::Grass, Surface::Dirt, Surface::Sand, Surface::Rock, Surface::Snow, Surface::Wood, Surface::Metal, Surface::Water] { let mut snr = [0f32; 6]; for (k, (loud, d)) in [(1.0f32, 25.0f32), (0.6, 15.0), (0.6, 25.0), (0.15, 4.0), (0.15, 8.0), (0.15, 12.0)].into_iter().enumerate() {
        let mut v = vec![]; for i in 0..6 { a.event(&GameEvent::Footstep { actor: 4, pos: vec3(if i % 2 == 0 { 0.3 } else { -0.3 }, 0.0, 3.0 - d), surface: s, loud }, 0); run(&mut a, 0.33, &mut v, &l, &on(), MusicMood::None, &amb) }
        let m = mono(&v); let mut p: Vec<f32> = m.chunks(15_840).map(|c| dsp::loudness(c, 0.05)).collect(); p.sort_by(f32::total_cmp); snr[k] = p[2] - bed } println!("{s:?}: dB over the bed ({bed:.1}): sprint 25 m {:.1}, walk 15/25 m {:.1?}, crouch 4/8/12 m {:.1?}", snr[0], &snr[1..3], &snr[3..]);
        assert!(snr[0] > 3.0, "a sprint is clear at 25 m: {s:?} {snr:?}"); assert!(snr[1] > snr[2] && snr[2] > 3.0, "running (O10: clear at 30 m): {s:?} {snr:?}"); /* 8 m from the camera is about 4 m from the body, where a sneaker is meant to be heard (O10); 4 m further he is gone */ assert!(snr[4] < 11.0 && snr[5] < -1.0, "crouching hides: {s:?} {snr:?}") }
}
/// Own steps: heard on every surface and in every gait, different by surface, and quieter than an enemy's from the same place.
#[test] fn own_steps_are_present_but_below_an_enemys() {
    let l = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }; let amb = Ambient { forest: 0.6, near_water: 0.4, storm_dist: 9999.0, ..Ambient::default() }; let mono = |v: &[f32]| v.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect::<Vec<f32>>();
    let mut b = Audio::offline_shared(false); let mut v = vec![]; run(&mut b, 8.0, &mut v, &l, &on(), MusicMood::None, &amb); let bed = dsp::loudness(&mono(&v[192_000..]), 0.0); let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let mut tone: Vec<(Surface, Vec<f32>)> = vec![];
    for s in [Surface::Grass, Surface::Dirt, Surface::Sand, Surface::Rock, Surface::Snow, Surface::Wood, Surface::Metal, Surface::Water] { let mut row = vec![]; for loud in [1.0f32, 0.6, 0.15] { let mut lev = [0f32; 2]; for actor in [0u32, 4] { let mut v = vec![]; run(&mut a, 0.6, &mut v, &l, &on(), MusicMood::None, &quiet()); v.clear(); for _ in 0..6 { a.event(&GameEvent::Footstep { actor, pos: vec3(0.0, 0.0, -2.0), surface: s, loud }, 0); run(&mut a, 0.33, &mut v, &l, &on(), MusicMood::None, &quiet()) } let m = mono(&v); let mut p: Vec<f32> = m.chunks(15_840).map(|c| dsp::loudness(c, 0.05)).collect(); p.sort_by(f32::total_cmp); lev[(actor == 4) as usize] = p[2] - bed;
            if actor == 0 && loud == 1.0 { let e = |f: f32| dsp::to_db(rms(dsp::S(m.clone()).bp(f, 1.4).0.into_iter())); let mut t: Vec<f32> = [90.0, 180.0, 360.0, 720.0, 1440.0, 2900.0, 5800.0].map(e).to_vec(); let q = t.iter().cloned().fold(f32::MIN, f32::max); t.iter_mut().for_each(|x| *x = (*x - q).max(-40.0)); tone.push((s, t)) } } row.push(lev) }
        println!("{s:?}: own/enemy at 2 m, dB over the bed: sprint {:.1?} walk {:.1?} crouch {:.1?}", row[0], row[1], row[2]); for r in &row { assert!(r[0] > 0.0 && r[0] < r[1] - 2.0, "{s:?} {row:?}") } }
    let mut worst = (99f32, Surface::Grass, Surface::Grass); for i in 0..tone.len() { for j in 0..i { let d = (tone[i].1.iter().zip(&tone[j].1).map(|(a, b)| (a - b) * (a - b)).sum::<f32>() / 7.0).sqrt(); if d < worst.0 { worst = (d, tone[i].0, tone[j].0) } } } println!("closest surfaces: {worst:?}"); assert!(worst.0 > 2.0);
}

/// Each gun is its own: its shot is further from every other gun's than its own variations are from each other (dB over 9 bands and 6 stretches of time).
#[test] fn guns_can_be_told_apart() {
    let print = |id: Sfx, v: usize| { let c = bank::render_clip(id, v); let f: Vec<f32> = c.data.iter().map(|x| *x as f32 * c.scale).collect(); let mut o = vec![]; for b in [70.0f32, 150.0, 300.0, 600.0, 1200.0, 2400.0, 4800.0, 9000.0, 14000.0] { let x = dsp::S(f.clone()).bp(b, 1.4).0; for t in [0.0f32, 0.008, 0.025, 0.06, 0.13, 0.26, 0.5].windows(2) { let (i, j) = ((t[0] * 48e3) as usize, ((t[1] * 48e3) as usize).min(x.len())); let e = if i < j { x[i..j].iter().map(|x| x * x).sum::<f32>() / (j - i) as f32 } else { 0.0 }; o.push((10.0 * (e + 1e-9).log10()).max(-62.0)) } } o };
    let d = |a: &[f32], b: &[f32]| (a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / a.len() as f32).sqrt();
    for (set, least) in [([Sfx::ShotPistol, Sfx::ShotSmg, Sfx::ShotCompact, Sfx::ShotAr, Sfx::ShotBullpup, Sfx::ShotBattle, Sfx::ShotRotary, Sfx::ShotTac, Sfx::ShotCombat, Sfx::ShotPump, Sfx::ShotSpas, Sfx::ShotSniper, Sfx::ShotLauncher, Sfx::ShotHeavyPistol, Sfx::ShotHeavySniper, Sfx::ShotBurstRifle, Sfx::ShotRevolver, Sfx::ShotDouble, Sfx::ShotLobber], 2.5f32), ([Sfx::FarPistol, Sfx::FarLight, Sfx::FarCompact, Sfx::FarRifle, Sfx::FarBullpup, Sfx::FarBattle, Sfx::FarRotary, Sfx::FarTac, Sfx::FarCombat, Sfx::FarShotgun, Sfx::FarSpas, Sfx::FarSniper, Sfx::FarLauncher, Sfx::FarHeavyPistol, Sfx::FarHeavySniper, Sfx::FarBurstRifle, Sfx::FarRevolver, Sfx::FarDouble, Sfx::FarLobber], 2.0)] {
        let p: Vec<Vec<Vec<f32>>> = set.iter().map(|s| (0..s.def().vars as usize).map(|v| print(*s, v)).collect()).collect(); let m: Vec<Vec<f32>> = p.iter().map(|g| (0..g[0].len()).map(|i| g.iter().map(|v| v[i]).sum::<f32>() / g.len() as f32).collect()).collect();
        for i in 0..set.len() { let own = p[i].iter().map(|v| d(v, &m[i])).sum::<f32>() / p[i].len() as f32; let (near, j) = (0..set.len()).filter(|j| *j != i).map(|j| (d(&m[i], &m[j]), j)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap(); assert!(near >= least && near > own * 1.2, "{:?} is {near:.1} dB from {:?}, its own variations {own:.1}", set[i], set[j]) }
    }
}

/// The glider (3C's timing): a snap that is harder after a faster fall, wind that dies while the cloth fills and returns softly; then hardly any wind at 8 m/s and a whistle in the lines at 24.
#[test] fn the_canopy_snaps_fills_and_whistles() {
    let part = |v: &[f32], a: f32, b: f32| v[(a * 48e3) as usize * 2..(b * 48e3) as usize * 2].chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect::<Vec<f32>>(); let db = |v: Vec<f32>, f: f32| dsp::to_db(rms(dsp::S(v).bp(f, 1.2).0.into_iter())); let up = |mode| Ambient { mode, altitude: 90.0, ..quiet() };
    let open = |fall: f32| -> (Vec<f32>, Vec<f32>, Vec<f32>) { let mut a = Audio::offline_shared(false); let (mut before, mut key, mut after) = (vec![], vec![], vec![]); let l = |v: Vec3| Listener { pos: vec3(0.0, 90.0, 0.0), vel: v, ..Listener::default() }; run(&mut a, 2.0, &mut before, &l(vec3(0.0, -fall, 0.0)), &on(), MusicMood::None, &up(MoveMode::Skydive)); for _ in 0..9 { run(&mut a, 1.0 / 60.0, &mut key, &l(vec3(0.0, -fall, 0.0)), &on(), MusicMood::None, &up(MoveMode::Glide)) } a.event(&GameEvent::GliderOpen { actor: 0, pos: Vec3::ZERO }, 0);
        for i in 0..72 { let k = (i as f32 / 20.0).min(1.0); run(&mut a, 1.0 / 60.0, &mut after, &l(vec3(0.0, -fall + (fall - 7.0) * k, -14.0 * k)), &on(), MusicMood::None, &up(MoveMode::Glide)) } (before, after, key) };
    let (slow, fast) = (open(22.0), open(50.0)); let snap = [&slow, &fast].map(|o| db(part(&o.1, 0.0, 0.05), 1400.0)); let wind = [part(&fast.0, 1.5, 2.0), part(&fast.1, 0.38, 0.55), part(&fast.1, 0.95, 1.15)].map(|v| db(v, 4200.0)); let whump = [part(&fast.0, 1.8, 2.0), part(&fast.1, 0.12, 0.24)].map(|v| [db(v.clone(), 110.0), db(v, 300.0)]); // the roar before the pull, then the fill: in the deep and where a laptop plays
    let glide = |v: f32| { let mut a = Audio::offline_shared(false); let mut o = vec![]; run(&mut a, 3.0, &mut o, &Listener { pos: vec3(0.0, 90.0, 0.0), vel: vec3(0.0, -v * 0.35, -v * 0.94), ..Listener::default() }, &on(), MusicMood::None, &up(MoveMode::Glide)); let p = part(&o, 2.0, 3.0); [db(p.clone(), 1200.0), dsp::loudness(&p, 0.0)] }; let g = [8.0f32, 16.0, 24.0].map(glide);
    let land = |glided: bool| { let mut a = Audio::offline_shared(false); let mut o = vec![]; let l = Listener { pos: vec3(0.0, 2.0, 0.0), ..Listener::default() }; run(&mut a, 1.0, &mut o, &l, &on(), MusicMood::None, &if glided { up(MoveMode::Glide) } else { quiet() }); o.clear(); a.event(&GameEvent::Land { actor: 0, pos: Vec3::ZERO, speed: 3.5, surface: Surface::Grass }, 0); run(&mut a, 0.4, &mut o, &l, &on(), MusicMood::None, &quiet()); dsp::loudness(&part(&o, 0.0, 0.39), 0.05) }; let soft = land(true);
    println!("canopy: snap after 22 and 50 m/s {snap:.1?} dB; wind before, at 0.45 s, at 1.05 s {wind:.1?}; roar before and whump in the fill at 110 and 300 Hz {whump:.1?}; gliding at 8, 16, 24 m/s (lines, all) {g:.1?}; soft landing {soft:.1}");
    let held = db(part(&fast.2, 0.03, 0.14), 4200.0); assert!(held > wind[0] - 3.0, "the roar holds until the pull: {held} {wind:?}"); assert!(snap[1] > snap[0] + 2.0, "a faster fall snaps harder"); assert!(wind[1] < wind[0] - 12.0 && wind[2] > wind[1], "the wind dies and returns: {wind:?}"); assert!(whump[1][0] > whump[0][0] + 6.0 && whump[1][1] > whump[0][1] + 3.0, "the cloth fills: {whump:?}"); assert!(g[1][1] > g[0][1] + 2.0 && g[2][1] > g[1][1] + 2.0 && g[2][0] > g[0][0] + 12.0, "{g:?}"); assert!(soft > -34.0, "{soft}");
}

/// Nine gliders and the stock one: whoever hears one open knows its kind, all are about as loud, and they are out in time.
#[test]
fn every_glider_opens_with_its_own_sound() {
    let up = Ambient { mode: MoveMode::Transport, ..quiet() };
    let mut heard = vec![];
    for worn in 0..=9u8 {
        let mut a = Audio::offline_shared(false);
        a.set_ambience(0.0);
        a.glider(7, worn);
        a.event(&GameEvent::GliderOpen { actor: 7, pos: vec3(0.0, 2.0, -6.0) }, 0);
        let mut out = vec![];
        run(&mut a, 2.0, &mut out, &Listener { pos: vec3(0.0, 2.0, 0.0), ..Listener::default() }, &on(), MusicMood::None, &up);
        let v: Vec<f32> = out.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect();
        let part = |from: f32, to: f32| dsp::loudness(&v[(from * 48e3) as usize..(to * 48e3) as usize], 0.0);
        // how it looks in time and pitch from the pull until the shape stands
        let mut look = vec![];
        for f in [250.0f32, 700.0, 1700.0, 4200.0] { let band = dsp::S(v[..48_000].to_vec()).bp(f, 1.0).0; look.extend(band.chunks(4800).map(|c| dsp::loudness(c, 0.0).max(-70.0))) }
        println!("glider {worn}: opening {:.1} dB, after 1.4 s {:.1}", part(0.0, 0.8), part(1.4, 2.0));
        heard.push((part(0.0, 0.8), part(1.4, 2.0), look));
    }
    for (worn, h) in heard.iter().enumerate() { assert!((h.0 - heard[0].0).abs() < 3.0 && h.1 < h.0 - 18.0, "glider {worn}") }
    for a in 0..heard.len() { for b in 0..a {
        let gap = (heard[a].2.iter().zip(&heard[b].2).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / 40.0).sqrt();
        assert!(gap > 2.0, "gliders {b} and {a} are too alike: {gap:.1} dB");
    } }
}
