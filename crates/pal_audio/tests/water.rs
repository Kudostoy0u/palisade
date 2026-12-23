//! Swimming and wading follow the stroke phase, and the world goes dull at the surface.
use pal_audio::{dsp, sfx::*, *}; use pal_core::{water::*, *};
fn st() -> Settings { Settings { volume: 1.0, music: 0.0, ..Settings::default() } }
fn still() -> Ambient { Ambient { mode: MoveMode::Transport, storm_dist: 9999.0, ..Ambient::default() } }
fn rms(v: &[f32]) -> f32 { (v.iter().map(|x| (x * x) as f64).sum::<f64>() / v.len().max(1) as f64).sqrt() as f32 }
struct T { a: Audio, l: Listener, t: f32 }
impl T {
    fn new() -> T { let mut a = Audio::offline_sfx(); a.set_ambience(0.0); T { a, l: Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }, t: 0.0 } }
    fn go(&mut self, secs: f32, f: impl Fn(f32) -> Vec<Swimmer>) -> Vec<f32> { let mut b = [0f32; 1600]; let mut o = vec![]; for _ in 0..(secs * 60.0) as usize { self.t += 1.0 / 60.0; self.a.swimmers(&f(self.t), 0); self.a.update_dt(1.0 / 60.0, &self.l, &st(), MusicMood::None, &still()); self.a.render(&mut b); o.extend(b.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } o }
    fn heard(&mut self) -> Vec<Sfx> { self.a.trace.replace(vec![]).unwrap_or_default() }
}
fn at(actor: u32, x: f32, phase: f32, effort: f32, depth: f32, afloat: bool) -> Swimmer { Swimmer { actor, pos: vec3(x, -1.1, -4.0), water: SwimState { phase: phase.fract(), effort, depth, under: 3.0, level: 0.0, afloat } } }
fn count(v: &[Sfx], s: Sfx) -> usize { v.iter().filter(|x| **x == s).count() }

#[test] fn arms_are_heard_once_per_pull_and_treading_is_different() {
    let mut t = T::new(); t.go(0.1, |t| vec![at(0, 0.0, t, 0.5, 1.1, true)]); t.heard(); t.go(5.0, |t| vec![at(0, 0.0, t, 0.5, 1.1, true)]); let v = t.heard(); assert!((9..=11).contains(&count(&v, Sfx::SwimHandOut)) && count(&v, Sfx::SwimTread) == 0, "{v:?}");
    t.go(5.0, |t| vec![at(0, 0.0, t * 0.5, 0.0, 1.1, true)]); let v = t.heard(); assert!((4..=6).contains(&count(&v, Sfx::SwimTread)) && count(&v, Sfx::SwimHandOut) <= 1, "{v:?}");
    for (e, id) in [(0.5, Sfx::SwimStroke), (1.0, Sfx::SwimCrawl)] { t.a.water_event(&WaterEvent::Stroke { actor: 0, pos: Vec3::ZERO, left: true, effort: e }, 0, 0.0); assert_eq!(t.heard(), [id]) }
}
#[test] fn steps_follow_depth_and_stop_when_afloat() {
    let mut t = T::new(); t.a.trace = Some(vec![]); for (d, afloat, want) in [(0.1, false, Some(Sfx::WadeAnkle)), (0.5, false, Some(Sfx::WadeKnee)), (0.9, false, Some(Sfx::WadeWaist)), (1.1, true, None)] { t.go(0.1, |_| vec![at(4, 3.0, 0.1, 0.0, d, afloat)]); t.heard(); t.a.event(&GameEvent::Footstep { actor: 4, pos: vec3(3.0, 0.0, -4.0), surface: Surface::Water, loud: 0.6 }, 0); assert_eq!(t.heard().first().copied(), want, "{d} m") }
}
#[test] fn one_fall_one_splash_and_higher_is_bigger() {
    let mut t = T::new(); t.a.trace = Some(vec![]); let land = |s| GameEvent::Land { actor: 4, pos: vec3(3.0, 0.0, -4.0), speed: s, surface: Surface::Water }; let enter = |s| WaterEvent::Enter { actor: 4, pos: vec3(3.0, 0.0, -4.0), speed: s }; let mut lev = vec![];
    for (k, s) in [3.0f32, 8.0, 18.0].into_iter().enumerate() { t.go(2.0, |_| vec![]); t.heard(); if k % 2 == 0 { t.a.event(&land(s), 0); t.a.water_event(&enter(s), 0, 0.0) } else { t.a.water_event(&enter(s), 0, 0.0); t.a.event(&land(s), 0) } assert_eq!(t.heard(), [Sfx::SwimPlunge]); lev.push(dsp::loudness(&t.go(1.5, |_| vec![]), 0.05)) } println!("splash from 3, 8, 18 m/s: {lev:.1?} dB"); assert!(lev.windows(2).all(|w| w[1] > w[0] + 1.5));
    t.go(1.0, |_| vec![]); t.heard(); t.a.water_event(&enter(0.0), 0, 0.0); assert_eq!(t.heard(), [Sfx::SwimEnter]);
}
#[test] fn falling_in_cuts_a_reload_short() {
    let g = |swim: bool| { let mut t = T::new(); t.a.event(&GameEvent::ReloadStart { actor: 0, item: ItemKind::AssaultRifle, pos: Vec3::ZERO }, 0); t.go(0.5, |_| vec![]); if swim { t.a.event(&GameEvent::Water(WaterEvent::Enter { actor: 0, pos: Vec3::ZERO, speed: 0.0 }), 0) } t.go(1.0, |_| vec![]); rms(&t.go(0.5, |_| vec![])) }; let (dry, wet) = (g(false), g(true)); println!("magazine {dry}, after falling in {wet}"); assert!(dry > 1e-3 && wet < dry * 0.05);
}
#[test] fn wet_clothes_drip_then_dry() {
    let mut t = T::new(); t.a.trace = Some(vec![]); t.go(0.5, |_| vec![at(0, 0.0, 0.0, 0.0, 1.1, false)]); let dry = |_: f32| vec![at(0, 0.0, 0.0, 0.0, 0.0, false)]; t.heard(); t.go(3.0, dry); let a = count(&t.heard(), Sfx::Drip); t.go(5.0, dry); let b = count(&t.heard(), Sfx::Drip); t.go(3.0, dry); t.heard(); t.go(3.0, dry); let c = count(&t.heard(), Sfx::Drip); println!("drips {a} in 3 s, {b} in the next 5, {c} after 11 s"); assert!(a >= 5 && a > b * 3 / 5 && c == 0);
}
#[test] fn the_world_goes_dull_at_the_surface_and_comes_back() {
    let mut t = T::new(); let shot = |t: &mut T, swim: bool| { let f = move |_: f32| if swim { vec![at(0, 0.0, 0.1, 0.0, 1.1, true)] } else { vec![] }; t.go(1.0, f); t.a.event(&GameEvent::Shot { actor: 5, item: ItemKind::AssaultRifle, muzzle: vec3(6.0, 1.0, -20.0), dir: Vec3::Z }, 0); let v = dsp::S(t.go(0.4, f)); dsp::to_db(rms(&v.hp(2000.0).0)) };
    let dry = shot(&mut t, false); let over = shot(&mut t, true); t.l.pos.y = 0.1; let at = shot(&mut t, true); t.l.pos.y = -0.6; let under = shot(&mut t, true); t.l.pos.y = 1.7; t.go(1.5, |_| vec![]); let back = shot(&mut t, false); println!("shot above 2 kHz: dry {dry:.1}, swimming {over:.1}, camera at the surface {at:.1}, under {under:.1}, back {back:.1} dB"); assert!((over - dry).abs() < 2.0 && at < dry - 5.0 && under < at - 2.5 && (back - dry).abs() < 2.0);
    let mut t = T::new(); let bad = |_: f32| vec![Swimmer { actor: 0, pos: vec3(f32::NAN, 0.0, 0.0), water: SwimState::default() }, Swimmer { actor: 0, pos: Vec3::ZERO, water: SwimState { phase: f32::NAN, effort: f32::INFINITY, depth: f32::NAN, under: 0.0, level: f32::NAN, afloat: true } }]; assert!(t.go(0.5, bad).iter().all(|x| x.is_finite()));
}

#[test] fn a_fuel_alarm_is_heard_at_25_m_from_its_side_and_speeds_up() {
    use pal_core::sandbox::*; let mut a = Audio::offline_sfx(); let l = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }; let amb = Ambient { forest: 0.6, near_water: 0.4, storm_dist: 9999.0, ..Ambient::default() }; let mut b = [0f32; 1600];
    let mut go = |a: &mut Audio, secs: f32, f: &dyn Fn(f32) -> Vec<Ambience>| { let mut o = [vec![], vec![]]; for i in 0..(secs * 60.0) as usize { a.sandbox(&f(i as f32 / 60.0)); a.update_dt(1.0 / 60.0, &l, &st(), MusicMood::None, &amb); a.render(&mut b); for c in b.chunks(2) { o[0].push(c[0]); o[1].push(c[1]) } } o };
    go(&mut a, 6.0, &|_| vec![]); let bed = dsp::loudness(&go(&mut a, 4.0, &|_| vec![])[1], 0.0); a.set_ambience(0.0); go(&mut a, 1.0, &|_| vec![]); a.trace = Some(vec![]);
    let v = go(&mut a, 2.2, &|t| vec![Ambience { key: 9, kind: AmbienceKind::FuelAlarm, pos: vec3(24.0, 1.0, -7.0), dir: Vec3::Y, size: 1.0, k: t / 2.2 }]); let n = a.trace.take().map_or(0, |t| t.iter().filter(|s| **s == Sfx::FuelBell).count()); let (l_, r_) = (dsp::loudness(&v[0], 0.05), dsp::loudness(&v[1], 0.05)); println!("fuel alarm at 25 m: {:.1} dB over the ambience, right ear {:.1} dB louder, {n} strokes in 2.2 s", r_ - bed, r_ - l_); assert!(r_ - bed > 9.0 && r_ - l_ > 4.0 && n >= 9);
    go(&mut a, 1.0, &|_| vec![]); let off = go(&mut a, 0.3, &|_| vec![]); assert!(rms(&off[1]) < 1e-3);
}

#[test] fn doors_carry_as_far_as_the_bots_hear_them() {
    let l = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }; let mut b = [0f32; 1600]; let mut go = |a: &mut Audio, secs: f32, amb: &Ambient| { let mut o = vec![]; for _ in 0..(secs * 60.0) as usize { a.update_dt(1.0 / 60.0, &l, &st(), MusicMood::None, amb); a.render(&mut b); o.extend(b.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } o };
    let mut a = Audio::offline_sfx(); let out = Ambient { forest: 0.6, near_water: 0.4, storm_dist: 9999.0, ..Ambient::default() }; go(&mut a, 6.0, &out); let bed = dsp::loudness(&go(&mut a, 4.0, &out), 0.0); a.set_ambience(0.0); go(&mut a, 1.0, &still()); let mut bad: Vec<String> = vec![];
    for surface in [Surface::Wood, Surface::Metal] { let mut row = String::new(); for (n, want) in [("open", 14.0f32), ("shut", 14.0), ("burst", 28.0), ("knock", 10.0), ("rattle", 10.0)] { let mk = |d: f32| { let pos = vec3(d * 0.6, 1.0, -d * 0.8); let (door, actor, loud) = (1, Some(4), 0.65); GameEvent::Living(match n { "open" => LivingEvent::DoorOpen { door, actor, pos, surface, burst: false, loud }, "shut" => LivingEvent::DoorShut { door, pos, surface, loud }, "burst" => LivingEvent::DoorOpen { door, actor, pos, surface, burst: true, loud: 1.0 }, "knock" => LivingEvent::DoorKnock { door, actor: 4, pos, surface }, _ => LivingEvent::DoorRattle { door, actor: 4, pos, surface } }) };
        let mut snr = |d: f32| { let mut m = 0.0; for _ in 0..3 { go(&mut a, 1.0, &still()); a.event(&mk(d), 0); m += dsp::loudness(&go(&mut a, 0.6, &still()), 0.05) / 3.0 } m - bed }; let (at, past) = (snr(want), snr(want * 1.7)); let said = audible(&mk(want), l.pos, 0, 0.0) * 30.0; row += &format!("  {n} {want} m {at:.1} (told {said:.1}), {:.0} m {past:.1}", want * 1.7); if !((0.0..7.0).contains(&at) && past < 0.0 && (said - at).abs() < 3.5) { bad.push(format!("{surface:?} {n}")) } } println!("{surface:?} doors, dB over the ambience:{row}") } assert!(bad.is_empty(), "{bad:?}");
}

/// A pump 9 m away while everybody shoots under full music. For each 50 ms of the alarm: is some band of it above the fight, in at least one ear? And how soon does the first stroke get through, for a tank in a chain?
#[test] fn the_fuel_alarm_gets_through_a_gunfight() {
    use pal_core::sandbox::*; use GameEvent::*; let l = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }; let bands = [500.0f32, 800.0, 1250.0, 2500.0, 4000.0, 6000.0]; let me = vec3(0.0, 1.5, 0.0);
    let run = |fight: bool, bell: bool, start: u32, d: f32| -> [Vec<f32>; 2] { let mut a = Audio::offline(); if !fight { a.set_ambience(0.0) } a.standing(3); let set = Settings { volume: 0.8, music: if fight { 0.5 } else { 0.0 }, ..Settings::default() }; let amb = Ambient { forest: 0.5, storm_dist: 120.0, ..Ambient::default() }; let calm = still(); let mut b = [0f32; 1600]; let mut o = [vec![], vec![]]; let mut r = math::Rng::new(9);
        for f in 0..start + 132 { if fight { if f % 90 < 55 && f % 11 == 0 { a.event(&Shot { actor: 0, item: ItemKind::AssaultRifle, muzzle: me, dir: Vec3::Z }, 0); if r.chance(0.5) { a.event(&Damage { target: 5, by: Some(0), amount: 30.0, head: false, shield: false, pos: Vec3::ZERO }, 0) } } if f % 120 > 40 && f % 7 == 0 { a.event(&Shot { actor: 5, item: ItemKind::Smg, muzzle: vec3(14.0, 1.0, -20.0), dir: Vec3::Z }, 0) } if f % 47 == 0 { a.event(&Shot { actor: 6, item: ItemKind::PumpShotgun, muzzle: vec3(-22.0, 1.0, -9.0), dir: Vec3::Z }, 0) } }
            let pos = vec3(d * 0.8, 1.0, -d * 0.6); if bell && f == start { a.event(&Sandbox(SandboxEvent::FuelAlarm { tank: 1, pos, secs: 2.2 }), 0) } let k = f.saturating_sub(start) as f32 / 132.0; let v = if bell && f >= start { vec![Ambience { key: 1, kind: AmbienceKind::FuelAlarm, pos, dir: Vec3::Y, size: 1.0, k }] } else { vec![] }; a.sandbox(&v); a.update_dt(1.0 / 60.0, &l, &set, if fight { MusicMood::Tension } else { MusicMood::None }, if fight { &amb } else { &calm }); a.render(&mut b); for c in b.chunks(2) { o[0].push(c[0]); o[1].push(c[1]) } } o };
    let env = |v: &[f32], s: u32| -> Vec<Vec<f32>> { bands.iter().map(|f| dsp::S(v.to_vec()).bp(*f, 3.0).0[s as usize * 800..].chunks(2400).map(|c| dsp::to_db(rms(c))).collect()).collect() };
    for d in [5.0f32, 9.0, 15.0] { let (mut share, mut first, mut over) = (0.0, 0.0f32, vec![]); let starts = [600u32, 623, 647, 671, 700]; for s in starts { let (n, t) = (run(true, false, s, d), run(false, true, s, d)); let mut open = vec![-99f32; 44]; for ear in 0..2 { let (n, t) = (env(&n[ear], s), env(&t[ear], s)); for b in 0..bands.len() { for i in 0..44 { open[i] = open[i].max(t[b][i] - n[b][i]) } } } share += open.iter().filter(|x| **x > 3.0).count() as f32 / 44.0 / starts.len() as f32; first = first.max(open.iter().position(|x| *x > 6.0).unwrap_or(44) as f32 * 0.05); over.extend(open) } over.sort_by(f32::total_cmp);
        println!("fuel alarm at {d} m in a gunfight: stands out by >3 dB in {:.0} % of the time, typically by {:.0} dB; latest first clear stroke {:.2} s after the event", share * 100.0, over[over.len() / 2], first); if d < 10.0 { assert!(share > 0.6 && first <= 0.15, "{d} {share} {first}") } }
}

/// What the sound-direction ring is told about things that are about to blow up, against the mix.
#[test] fn warnings_are_told_as_loud_as_they_are() {
    use GameEvent::*; let l = Vec3::new(0.0, 1.7, 0.0); let mut b = Audio::offline_sfx(); let mut buf = [0f32; 1600]; let li = Listener { pos: l, ..Listener::default() }; let out = Ambient { forest: 0.6, near_water: 0.4, storm_dist: 9999.0, ..Ambient::default() }; let mut go = |a: &mut Audio, s: f32, amb: &Ambient| { let mut o = vec![]; for _ in 0..(s * 60.0) as usize { a.update_dt(1.0 / 60.0, &li, &st(), MusicMood::None, amb); a.render(&mut buf); o.extend(buf.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } o };
    go(&mut b, 6.0, &out); let bed = dsp::loudness(&go(&mut b, 4.0, &out), 0.0); let mut a = Audio::offline_sfx(); a.set_ambience(0.0); let mut bad = vec![];
    for d in [6.0f32, 12.0, 25.0, 50.0] { let pos = vec3(d * 0.6, 1.0, -d * 0.8); for (n, e) in [("fuel", Sandbox(sandbox::SandboxEvent::FuelAlarm { tank: 1, pos, secs: 2.2 })), ("wreck", Vehicle(VehicleEvent::FireWarning { vehicle: 9, secs: 4.0, pos })), ("start", Vehicle(VehicleEvent::EngineStart { vehicle: 9, pos })), ("crash", Vehicle(VehicleEvent::Impact { vehicle: 9, pos, nrm: Vec3::Y, speed: 12.0, surface: Surface::Metal }))] { go(&mut a, 1.8, &still()); a.event(&e, 0); let is = dsp::loudness(&go(&mut a, 1.0, &still()), 0.05) - bed; let told = audible(&e, l, 0, 0.0) * 30.0; println!("{n} at {d} m: told {told:.1}, is {is:.1} dB over the ambience"); if told - is > 4.0 || is - told > 9.0 { bad.push(format!("{n} {d}")) } } } assert!(bad.is_empty(), "{bad:?}");
}
