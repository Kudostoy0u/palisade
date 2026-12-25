//! Vehicles as a player hears them: which one, how hard it works, when to run. Offline and measured.
use pal_audio::{dsp, sfx::*, *}; use pal_core::*;
mod events; use events::*;
fn st() -> Settings { Settings { volume: 1.0, music: 0.0, ..Settings::default() } }
fn still() -> Ambient { Ambient { mode: MoveMode::Transport, storm_dist: 9999.0, ..Ambient::default() } }
fn ear() -> Listener { Listener { pos: vec3(0.0, 2.0, 0.0), ..Listener::default() } }
fn rms(v: &[f32]) -> f32 { (v.iter().map(|x| (x * x) as f64).sum::<f64>() / v.len().max(1) as f64).sqrt() as f32 }
/// mono, with `f` making this frame's vehicles from the time
fn drive(a: &mut Audio, secs: f32, amb: &Ambient, mut f: impl FnMut(f32) -> Vec<VehicleSnapshot>) -> Vec<f32> { let mut b = [0f32; 1600]; let mut o = vec![]; for i in 0..(secs * 60.0) as usize { a.vehicles(&f(i as f32 / 60.0)); a.update_dt(1.0 / 60.0, &ear(), &st(), MusicMood::None, amb); a.render(&mut b); o.extend(b.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } o }
fn plain(a: &mut Audio, secs: f32) -> Vec<f32> { let mut b = [0f32; 1600]; let mut o = vec![]; for _ in 0..(secs * 60.0) as usize { a.update_dt(1.0 / 60.0, &ear(), &st(), MusicMood::None, &still()); a.render(&mut b); o.extend(b.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } o }
fn new() -> Audio { let mut a = Audio::offline_shared(false); a.set_ambience(0.0); a }
fn car(kind: VehicleKind, rpm: f32, load: f32, d: f32) -> VehicleSnapshot { let mut v = snapshot(3, kind, vec3(0.0, 0.5, -d)); v.rpm = rpm; v.load = load; v.plane = rpm; v }
/// strongest repetition rate of the sound between `lo` and `hi` Hz
fn pulse(v: &[f32], lo: f32, hi: f32) -> f32 { let v: Vec<f32> = dsp::S(v.to_vec()).lp(900.0).0.iter().step_by(4).copied().collect(); let n = 24_000.min(v.len() / 2); let c = |l: usize| (0..n).map(|i| v[i] * v[i + l]).sum::<f32>(); let (a, b) = ((12_000.0 / hi) as usize, (12_000.0 / lo) as usize); let l = (a..=b).max_by(|x, y| c(*x).total_cmp(&c(*y))).unwrap(); 12_000.0 / l as f32 }
fn spec(v: &[f32]) -> Vec<f32> { let mut t: Vec<f32> = [70.0f32, 130.0, 240.0, 450.0, 830.0, 1500.0, 2800.0, 5200.0].iter().map(|f| dsp::to_db(rms(&dsp::S(v.to_vec()).bp(*f, 1.4).0))).collect(); let q = t.iter().cloned().fold(f32::MIN, f32::max); t.iter_mut().for_each(|x| *x = (*x - q).max(-40.0)); t }
fn dist(a: &[f32], b: &[f32]) -> f32 { (a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / a.len() as f32).sqrt() }

#[test] fn three_engines_three_characters() {
    let mut a = new(); for (what, rpm, load) in [("idle", 0.0, 0.0), ("pulling", 0.7, 1.0)] {
        let s: Vec<Vec<f32>> = VehicleKind::ALL.iter().map(|k| { drive(&mut a, 1.0, &still(), |_| vec![]); drive(&mut a, 1.2, &still(), |_| vec![car(*k, rpm, load, 10.0)]); spec(&drive(&mut a, 2.0, &still(), |_| vec![car(*k, rpm, load, 10.0)])) }).collect(); let mut d = vec![]; for i in 0..s.len() { for j in 0..i { d.push(dist(&s[i], &s[j])) } } println!("{what}: every pair of kinds {d:.1?} dB; spectra {s:.0?}"); assert!(d.iter().all(|x| *x > 4.0), "{what} {d:?}") }
}
#[test] fn pitch_follows_the_engine_without_a_jump() {
    let mut a = new(); for (k, lo, hi) in [(VehicleKind::Truck, 23.0f32, 92.0f32), (VehicleKind::Buggy, 34.0, 176.0), (VehicleKind::Skiff, 32.0, 148.0), (VehicleKind::Plane, 24.0, 104.0)] { let mut row = vec![]; for rpm in [0.1f32, 0.3, 0.45, 0.6, 0.9] { let want = lo + (hi - lo) * rpm; drive(&mut a, 1.0, &still(), |_| vec![car(k, rpm, 0.8, 8.0)]); let v = drive(&mut a, 4.1, &still(), |_| vec![car(k, rpm, 0.8, 8.0)]); let two = if k == VehicleKind::Buggy { 2.0 } else { 1.0 }; let p = pulse(&v, want * 0.8 / two, want * 1.25 / two) * two; // the twin fires unevenly: it repeats every second pulse
         row.push((want, p, dsp::to_db(rms(&v)))); assert!((p / want - 1.0).abs() < 0.05, "{k:?} {rpm}: {p} for {want}") }
        println!("{k:?}: pulses wanted/heard Hz and level {row:.1?}"); let (a0, b0) = row.iter().fold((f32::MAX, f32::MIN), |m, x| (m.0.min(x.2), m.1.max(x.2))); assert!(b0 - a0 < 7.0, "layers leave a hole: {row:?}") }
}
#[test] fn load_opens_the_exhaust_and_overrun_whines() {
    let mut a = new(); let hf = |v: &[f32]| rms(&dsp::S(v.to_vec()).hp(1200.0).0) / rms(v);
    for k in VehicleKind::ALL { let mut go = |load: f32| { let v = move |_: f32| { let mut v = car(k, 0.6, load, 8.0); v.plane = 0.8; vec![v] }; drive(&mut a, 1.0, &still(), v); drive(&mut a, 1.5, &still(), v) }; let (pull, coast) = (go(1.0), go(0.0)); println!("{k:?}: full throttle against coasting {:.1} dB, brighter x{:.2}", dsp::to_db(rms(&pull) / rms(&coast)), hf(&pull) / hf(&coast)); assert!(rms(&pull) > rms(&coast) * 1.35 && hf(&pull) > hf(&coast) * 1.2) }
    let whine = |a: &mut Audio, load: f32| { let v = |_: f32| { let mut v = car(VehicleKind::Buggy, 0.5, load, 8.0); v.vel = Vec3::X * 14.0; vec![v] }; drive(a, 1.0, &still(), v); let v = drive(a, 1.5, &still(), v); rms(&dsp::S(v).bp(755.0, 9.0).bp(755.0, 9.0).0) }; let (o, c) = (whine(&mut a, -1.0), whine(&mut a, 0.2)); println!("buggy whine on overrun x{:.2}", o / c); assert!(o > c * 1.3);
}
#[test] fn engines_end_when_switched_off_or_no_longer_reported() {
    let mut a = new(); let v = |on: bool| move |_: f32| { let mut v = car(VehicleKind::Truck, 0.4, 0.5, 6.0); v.engine = on; vec![v] }; let on = rms(&drive(&mut a, 2.0, &still(), v(true))[48_000..]); drive(&mut a, 1.4, &still(), v(false)); let off = rms(&drive(&mut a, 0.5, &still(), v(false))); drive(&mut a, 2.0, &still(), v(true)); plain(&mut a, 0.8); let lost = rms(&plain(&mut a, 0.5)); println!("running {on} off {off} not reported {lost}"); assert!(on > 1e-2 && off < on * 0.01 && lost < on * 0.01);
    // a wild list never breaks it, and only the four nearest get voices
    let bad = |_: f32| { let mut f = fleet(1.0, Vec3::ZERO); f[0].pos = Vec3::NAN; f[2].rpm = f32::NAN; f[3].vel = Vec3::splat(f32::INFINITY); f }; assert!(drive(&mut a, 1.0, &still(), bad).iter().all(|x| x.is_finite())); drive(&mut a, 1.0, &still(), |t| fleet(t, Vec3::ZERO)); let n = a.stats().voices; println!("six vehicles, {n} voices"); assert!(n <= 32);
}
#[test] fn a_burning_wreck_tells_you_to_run() {
    let mut a = new(); let v = |t: f32| { let mut v = car(VehicleKind::Truck, 0.0, 0.0, 7.0); v.engine = false; v.stage = 3; v.fuse = Some(4.0 - t); vec![v] }; drive(&mut a, 1.0, &still(), |_| { let mut v = v(0.0); v[0].fuse = None; v }); a.event(&GameEvent::Vehicle(VehicleEvent::FireWarning { vehicle: 3, secs: 4.0, pos: vec3(0.0, 0.5, -7.0) }), 0); let s = drive(&mut a, 4.0, &still(), v);
    let sec: Vec<f32> = [1.3f32, 2.0, 2.7, 3.4].iter().map(|t| dsp::to_db(rms(&dsp::S(s[(*t * 48e3) as usize..((*t + 0.55) * 48e3) as usize].to_vec()).hp(1500.0).0))).collect(); println!("hiss through the last seconds {sec:.1?} dB"); assert!(sec.windows(2).all(|w| w[1] > w[0]) && sec[3] > sec[0] + 4.0);
}
#[test] fn enemy_vehicles_carry_and_the_own_engine_hides_no_threat() {
    let mut b = Audio::offline_shared(false); let amb = Ambient { forest: 0.6, near_water: 0.4, storm_dist: 9999.0, ..Ambient::default() }; drive(&mut b, 4.0, &amb, |_| vec![]); let bed = dsp::loudness(&drive(&mut b, 6.0, &amb, |_| vec![]), 0.0); let mut a = new();
    for k in VehicleKind::ALL { let mut row = String::new(); for (rpm, load) in [(0.0, 0.0), (0.6, 0.8)] { let mut last = 0.0; let mut said = 0.0; for d in [20.0f32, 40.0, 60.0, 80.0, 100.0, 130.0, 160.0, 200.0] { let v = car(k, rpm, load, d); drive(&mut a, 0.9, &still(), |_| vec![v]); let x = dsp::loudness(&drive(&mut a, 0.8, &still(), |_| vec![v]), 0.4) - bed; let p = vehicle_audible(&v, ear().pos) * 30.0; if x > 0.0 { last = d } if p > 0.0 { said = d; assert!(p - x < 4.0, "{k:?} {rpm} at {d} m: said {p:.1}, is {x:.1}") } } row += &format!("  rpm {rpm}: heard to {last} m, told {said} m"); if rpm > 0.0 { let far = if k == VehicleKind::Plane { 100.0..=200.0 } else { 80.0..=160.0 }; assert!(far.contains(&last), "{k:?} {last}") /* a plane must be heard before it is over you */  } } println!("{k:?}:{row}") }
    // sitting in a truck at full throttle: a shot at 60 m and steps right beside must still stand out
    let mut a = new(); a.event(&GameEvent::Vehicle(VehicleEvent::Enter { vehicle: 3, actor: 0, seat: 0, pos: Vec3::ZERO }), 0); let own = |_: f32| { let mut v = car(VehicleKind::Truck, 0.8, 1.0, 5.0); v.vel = Vec3::X * 15.0; vec![v] }; drive(&mut a, 2.0, &still(), own); let base = dsp::loudness(&drive(&mut a, 1.0, &still(), own), 0.05); a.event(&GameEvent::Shot { actor: 7, item: ItemKind::AssaultRifle, muzzle: vec3(40.0, 1.0, -45.0), dir: Vec3::Z }, 0); let bands = [350.0f32, 700.0, 1400.0, 2800.0, 5000.0]; let crack = |v: Vec<f32>| bands.map(|f| dsp::to_db(dsp::S(v.clone()).bp(f, 1.4).0.chunks(2400).map(rms).fold(0.0, f32::max))); let shot = crack(drive(&mut a, 0.6, &still(), own)); drive(&mut a, 2.0, &still(), own); let calm = crack(drive(&mut a, 0.6, &still(), own));
    // the shot also pushes the engine down while it sounds, so the sum grows less than the shot does; what counts is one band where it is plain
    let rise: Vec<f32> = shot.iter().zip(&calm).map(|(a, b)| a - b).collect(); println!("own truck flat out {base:.1} dB; a rifle at 60 m lifts 350 700 1400 2800 5000 Hz by {rise:.1?} dB"); assert!(rise.iter().any(|x| *x > 4.0) && base < -17.0, "{base} {calm:?} {shot:?}");
}
#[test] fn events_play_what_happened() {
    let mut a = new(); let p = vec3(2.0, 0.0, -5.0); let three = |_: f32| VehicleKind::ALL.iter().enumerate().map(|(i, k)| { let mut v = snapshot(i as u32, *k, p + Vec3::X * i as f32 * 6.0); v.engine = false; v }).collect::<Vec<_>>(); drive(&mut a, 0.2, &still(), three);
    let mut step = |e: &[GameEvent]| { drive(&mut a, 0.3, &still(), three); a.trace = Some(vec![]); for e in e { a.event(e, 0) } a.trace.take().unwrap() }; use VehicleEvent::*; let v = GameEvent::Vehicle; let hit = |speed| v(Impact { vehicle: 0, pos: p, nrm: Vec3::Z, speed, surface: Surface::Wood });
    assert_eq!(step(&[v(EngineStart { vehicle: 0, pos: p }), v(EngineStart { vehicle: 1, pos: p }), v(EngineStart { vehicle: 2, pos: p })]), [Sfx::StartTruck, Sfx::StartBuggy, Sfx::StartSkiff]); assert_eq!(step(&[v(Enter { vehicle: 0, actor: 4, seat: 0, pos: p }), v(Exit { vehicle: 1, actor: 4, pos: p })]), [Sfx::VehicleDoor, Sfx::VehicleHop]);
    assert_eq!(step(&[hit(14.0), hit(13.0), hit(6.0)]), [Sfx::CrashHeavy, Sfx::ImpactWood], "one wall, one crash"); assert_eq!(step(&[hit(4.0)])[0], Sfx::CrashLight); assert!(step(&[hit(0.5)]).is_empty()); assert_eq!(step(&[v(Land { vehicle: 2, pos: p, speed: 6.0, air: 0.4, surface: Surface::Water })]), [Sfx::HullSlap]); assert_eq!(step(&[v(Land { vehicle: 1, pos: p, speed: 6.0, air: 0.4, surface: Surface::Dirt })]), [Sfx::WheelsDown]);
    let blast = step(&[GameEvent::Explosion { pos: p, radius: 5.0 }, v(WreckBlast { vehicle: 0, kind: VehicleKind::Truck, pos: p })]); assert_eq!(blast.iter().filter(|s| **s == Sfx::Explosion).count(), 1); assert!(blast.contains(&Sfx::WreckFall));
    // a tap on the horn lasts even if no snapshot ever showed it
    drive(&mut a, 3.0, &still(), three); a.event(&v(Horn { vehicle: 1, on: true, pos: p }), 0); a.event(&v(Horn { vehicle: 1, on: false, pos: p }), 0); let on = rms(&drive(&mut a, 0.2, &still(), three)); drive(&mut a, 0.5, &still(), three); let off = rms(&drive(&mut a, 0.2, &still(), three)); println!("horn tap {on} then {off}"); assert!(on > 5e-3 && off < on * 0.02);
}
#[test] fn the_guns_of_a_plane_sound_left_and_right() {
    let ears = |left: bool| { let mut a = new(); drive(&mut a, 0.2, &still(), |_| vec![car(VehicleKind::Plane, 0.5, 0.5, 8.0)]); a.event(&GameEvent::Vehicle(VehicleEvent::Enter { vehicle: 3, actor: 0, seat: 0, pos: vec3(0.0, 1.0, -8.0) }), 0); plain(&mut a, 1.5); let x = if left { -1.34 } else { 1.34 }; a.event(&GameEvent::Vehicle(VehicleEvent::Gun { vehicle: 3, actor: 0, left, muzzle: vec3(x, 1.2, -10.0), to: vec3(0.0, 1.0, -120.0) }), 0); balance(&mut a, 0.15) };
    let (l, r) = (ears(true), ears(false)); println!("left gun {l:.1} dB to the left, right gun {r:.1} dB"); assert!(l > 3.0 && r < -3.0, "{l} {r}");
}
/// how much louder the left ear is than the right, in dB
fn balance(a: &mut Audio, secs: f32) -> f32 { let mut b = [0f32; 1600]; let (mut l, mut r) = (vec![], vec![]); for _ in 0..(secs * 60.0) as usize { a.update_dt(1.0 / 60.0, &ear(), &st(), MusicMood::None, &still()); a.render(&mut b); for c in b.chunks(2) { l.push(c[0]); r.push(c[1]) } } dsp::to_db(rms(&l)) - dsp::to_db(rms(&r)) }

/// From the seat of a plane: slow flight shakes, a bullet rings in the metal, and a crash is not taken for one.
#[test]
fn a_plane_warns_of_a_stall_and_tells_of_hits() {
    let fly = |speed: f32, health: f32| { let mut v = car(VehicleKind::Plane, 0.5, 0.5, 1.0); v.vel = vec3(0.0, 0.0, -speed); v.airborne = true; v.health = health; for w in &mut v.wheels { w.grounded = false } v };
    let mut a = new();
    drive(&mut a, 0.2, &still(), |_| vec![fly(30.0, 1.0)]);
    a.event(&GameEvent::Vehicle(VehicleEvent::Enter { vehicle: 3, actor: 0, seat: 0, pos: vec3(0.0, 1.0, -1.0) }), 0);
    drive(&mut a, 2.0, &still(), |_| vec![fly(30.0, 1.0)]);
    let deep = |v: &[f32]| dsp::to_db(rms(&dsp::S(v.to_vec()).lp4(160.0).0));
    let fast = deep(&drive(&mut a, 2.0, &still(), |_| vec![fly(26.0, 1.0)]));
    drive(&mut a, 0.6, &still(), |_| vec![fly(12.5, 1.0)]);
    let slow = deep(&drive(&mut a, 2.0, &still(), |_| vec![fly(12.5, 1.0)]));
    println!("plane from the seat: shaking below 160 Hz {fast:.1} dB at 26 m/s, {slow:.1} at 12.5");
    assert!(slow > fast + 3.0);
    let hits = |a: &mut Audio, health: f32| { a.trace = Some(vec![]); drive(a, 0.4, &still(), |_| vec![fly(26.0, health)]); a.trace.take().unwrap_or_default().iter().filter(|id| **id == Sfx::BodyHit).count() };
    assert_eq!([hits(&mut a, 1.0), hits(&mut a, 0.96), hits(&mut a, 0.96)], [0, 1, 0]);
    a.event(&GameEvent::Vehicle(VehicleEvent::Impact { vehicle: 3, pos: vec3(0.0, 1.0, -2.0), nrm: Vec3::Z, speed: 8.0, surface: Surface::Dirt }), 0);
    assert_eq!(hits(&mut a, 0.8), 0, "a crash has its own sound");
}
