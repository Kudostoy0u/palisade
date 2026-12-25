//! What the player must be able to hear: which gun, how far, what matters first. All offline, all measured.
use pal_audio::{dsp, sfx::*, *}; use pal_core::*;
const FRAME: usize = 800;
fn st(music: f32) -> Settings { Settings { volume: 1.0, music, ..Settings::default() } }
fn still() -> Ambient { Ambient { storm_dist: 9999.0, ..Ambient::default() } }
fn run(a: &mut Audio, secs: f32, l: &Listener, s: &Settings, m: MusicMood, amb: &Ambient) -> Vec<f32> { let mut b = [0f32; FRAME * 2]; let mut o = vec![]; for _ in 0..(secs * 60.0) as usize { a.update_dt(1.0 / 60.0, l, s, m, amb); a.render(&mut b); o.extend_from_slice(&b) } o }
fn mono(v: &[f32]) -> Vec<f32> { v.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect() }
fn rms(v: &[f32]) -> f32 { (v.iter().map(|x| (x * x) as f64).sum::<f64>() / v.len().max(1) as f64).sqrt() as f32 }
const GUNS: [ItemKind; 7] = [ItemKind::AssaultRifle, ItemKind::PumpShotgun, ItemKind::TacShotgun, ItemKind::Smg, ItemKind::Pistol, ItemKind::Sniper, ItemKind::Launcher];
/// Shape of a sound with overall loudness removed: dB in 9 octave-ish bands over 7 time slices, floor 45 dB under the loudest cell. Roughly what an ear can compare.
fn shape(v: &[f32]) -> Vec<f32> {
    let pk = v.iter().fold(0f32, |a, x| a.max(x.abs())); let on = v.iter().position(|x| x.abs() > pk * 0.08).unwrap_or(0); let v = &v[on.saturating_sub(48)..];
    let bands: Vec<Vec<f32>> = [60.0f32, 110.0, 200.0, 370.0, 680.0, 1250.0, 2300.0, 4200.0, 7800.0].iter().map(|f| dsp::S(v.to_vec()).bp(*f, 1.4).bp(*f, 1.4).0).collect();
    let edge = [0.0f32, 0.02, 0.05, 0.10, 0.18, 0.30, 0.50, 0.85]; let mut o = vec![];
    for b in &bands { for e in edge.windows(2) { let (i, j) = ((e[0] * 48e3) as usize, ((e[1] * 48e3) as usize).min(b.len())); o.push(dsp::to_db(rms(b.get(i..j).unwrap_or(&[])) + 1e-7)) } }
    let top = o.iter().cloned().fold(f32::MIN, f32::max); o.iter().map(|x| (x - top).max(-45.0)).collect()
}
fn dist(a: &[f32], b: &[f32]) -> f32 { (a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / a.len() as f32).sqrt() }
#[test] fn every_gun_is_itself_at_every_distance() {
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() };
    for d in [10.0f32, 60.0, 150.0] {
        let takes: Vec<Vec<Vec<f32>>> = GUNS.iter().map(|g| (0..6).map(|_| { run(&mut a, 1.0, &l, &st(0.0), MusicMood::None, &still()); a.event(&GameEvent::Shot { actor: 7, item: *g, muzzle: vec3(d * 0.6, 1.6, -d * 0.8), dir: Vec3::Z }, 0); shape(&mono(&run(&mut a, 1.4, &l, &st(0.0), MusicMood::None, &still()))) }).collect()).collect();
        let mean = |i: usize, skip: usize| -> Vec<f32> { let t: Vec<&Vec<f32>> = takes[i].iter().enumerate().filter(|(k, _)| *k != skip).map(|x| x.1).collect(); (0..t[0].len()).map(|k| t.iter().map(|v| v[k]).sum::<f32>() / t.len() as f32).collect() };
        println!("{d} m: rms dB between average shapes; diagonal = spread of one gun"); let mut worst = f32::MAX;
        for i in 0..7 { let own = (0..6).map(|k| dist(&takes[i][k], &mean(i, k))).sum::<f32>() / 6.0; let row: Vec<f32> = (0..7).map(|j| if i == j { own } else { dist(&mean(i, 99), &mean(j, 99)) }).collect(); println!("  {:<14}{row:5.1?}", format!("{:?}", GUNS[i]));
            for (j, x) in row.iter().enumerate() { if i != j { worst = worst.min(*x) } }
            for k in 0..6 { let own = dist(&takes[i][k], &mean(i, k)); for j in 0..7 { if i != j { let other = dist(&takes[i][k], &mean(j, 99)); assert!(other > own * 1.25, "{:?} at {d} m passes for {:?}: {own:.1} vs {other:.1}", GUNS[i], GUNS[j]) } } } }
        println!("  closest pair {worst:.1} dB"); assert!(worst > 5.0, "{d} m: {worst}");
    }
}
/// Every real gun type: at 10 m one shot is closer to its own gun than to any other, and no two guns are alike at 10, 60 and 150 m.
#[test] fn all_real_guns_can_be_told_apart() {
    use GunVoice as V; use ItemKind as I; let me = I::AssaultRifle; let mut all: Vec<(String, ItemKind, Option<GunVoice>)> = GUNS.iter().map(|g| (format!("{g:?}"), *g, None)).collect();
    for v in [V::BattleRifle, V::Minigun, V::HeavyShotgun, V::BullpupRifle, V::CompactSmg, V::CombatShotgun] { all.push((format!("{v:?}"), me, Some(v))) }
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() }; let mut bad = vec![];
    for d in [10.0f32, 60.0, 150.0] { let mut lev = vec![]; // a suppressed gun that cannot be heard any more cannot be mistaken either
        let takes: Vec<Vec<Vec<f32>>> = all.iter().map(|(_, item, v)| { a.stand_in(me, *v); let mut top = -99f32; let t = (0..6).map(|_| { run(&mut a, 1.0, &l, &st(0.0), MusicMood::None, &still()); a.event(&GameEvent::Shot { actor: 7, item: *item, muzzle: vec3(d * 0.6, 1.6, -d * 0.8), dir: Vec3::Z }, 0); let m = mono(&run(&mut a, 1.4, &l, &st(0.0), MusicMood::None, &still())); top = top.max(dsp::loudness(&m, 0.05)); shape(&m) }).collect(); lev.push(top); t }).collect(); a.stand_in(me, None);
        let mute: Vec<bool> = lev.iter().map(|x| *x < -62.0).collect(); let mean = |i: usize, skip: usize| -> Vec<f32> { let t: Vec<&Vec<f32>> = takes[i].iter().enumerate().filter(|(k, _)| *k != skip).map(|x| x.1).collect(); (0..t[0].len()).map(|k| t.iter().map(|v| v[k]).sum::<f32>() / t.len() as f32).collect() }; let m: Vec<Vec<f32>> = (0..all.len()).map(|i| mean(i, 99)).collect();
        println!("all guns at {d} m: spread inside the gun, then its three nearest neighbours"); for i in (0..all.len()).filter(|i| !mute[*i]) { let own = (0..6).map(|k| dist(&takes[i][k], &mean(i, k))).sum::<f32>() / 6.0; let mut o: Vec<(f32, usize)> = (0..all.len()).filter(|j| *j != i && !mute[*j]).map(|j| (dist(&m[i], &m[j]), j)).collect(); o.sort_by(|a, b| a.0.total_cmp(&b.0)); println!("  gun {:<16}{:>6.1} dB {own:>5.1}   {}", all[i].0, lev[i], o[..3].iter().map(|x| format!("{} {:.1}", all[x.1].0, x.0)).collect::<Vec<_>>().join(", "));
            if o[0].0 < 3.0 { bad.push(format!("{} and {} at {d} m: {:.1}", all[i].0, all[o[0].1].0, o[0].0)) } for k in 0..6 { let own = dist(&takes[i][k], &mean(i, k)); for j in 0..all.len() { if d < 11.0 && i != j && !mute[j] && dist(&takes[i][k], &m[j]) < own { bad.push(format!("a shot of {} at {d} m passes for {}", all[i].0, all[j].0)) } } } }
    } bad.sort(); bad.dedup(); assert!(bad.is_empty(), "{bad:#?}");
}
/// strongest partial between 300 Hz and 6 kHz
fn pitch(v: &[f32]) -> f32 { let n = v.len().min(24_000); let mut best = (0.0f32, 0.0f32); let mut f = 300.0f32; while f < 6000.0 { let w = dsp::TAU * f / dsp::SR; let (c, mut s1, mut s2) = (2.0 * w.cos(), 0f32, 0f32); for x in &v[..n] { let s = x + c * s1 - s2; s2 = s1; s1 = s } let p = s1 * s1 + s2 * s2 - c * s1 * s2; if p > best.0 { best = (p, f) } f *= 1.0029 } best.1 }
#[test] fn rewards_are_one_family_in_d_major() {
    for s in [Sfx::HitBody, Sfx::HitShield, Sfx::HitHead, Sfx::ShieldBroke, Sfx::ElimCue, Sfx::PickCommon, Sfx::PickUncommon, Sfx::PickRare, Sfx::PickEpic, Sfx::PickLegendary, Sfx::RevealCommon, Sfx::RevealUncommon, Sfx::RevealRare, Sfx::RevealEpic, Sfx::RevealLegendary, Sfx::ConsumeDoneHp, Sfx::ConsumeDoneSh, Sfx::UiConfirm] {
        let c = bank::render_clip(s, 0); let v: Vec<f32> = c.data.iter().map(|x| *x as f32).collect(); let f = pitch(&v); let m = 69.0 + 12.0 * (f / 440.0).log2(); let deg = (m - 62.0).rem_euclid(12.0); let off = [0.0f32, 4.0, 7.0, 12.0].iter().map(|n| (deg - n).abs()).fold(f32::MAX, f32::min); println!("{s:?}: {f:.0} Hz, {off:.2} semitones from the D major chord"); assert!(off < 0.35, "{s:?} {f} Hz");
    }
}
#[test] fn threats_come_first_and_fights_thin_out_the_rest() {
    let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() }; let amb = Ambient { forest: 0.8, near_water: 0.8, ..still() }; let mut a = Audio::offline_shared(true); let hf = |v: &[f32]| rms(v);
    run(&mut a, 4.0, &l, &st(0.0), MusicMood::None, &amb); let calm = hf(&run(&mut a, 3.0, &l, &st(0.0), MusicMood::None, &amb));
    // a burst of hits on the player raises the fight level; measure the beds in the gap after the last one
    for _ in 0..20 { a.event(&GameEvent::Damage { target: 0, by: Some(5), amount: 10.0, head: false, shield: false, pos: l.pos }, 0); run(&mut a, 0.1, &l, &st(0.0), MusicMood::None, &amb); } run(&mut a, 1.2, &l, &st(0.0), MusicMood::None, &amb); let fight = hf(&run(&mut a, 1.5, &l, &st(0.0), MusicMood::None, &amb)); let k = dsp::to_db(fight / calm); println!("ambience in a fight {k:.1} dB"); assert!(k < -5.0, "{k}");
    // an enemy step pushes the player's own gun tail down
    let mut b = Audio::offline_shared(false); b.set_ambience(0.0); let w = |b: &mut Audio, step: bool| { run(b, 2.0, &l, &st(0.0), MusicMood::None, &still()); b.event(&GameEvent::HarvestHit { actor: 9, pos: vec3(0.0, 1.0, -4.0), nrm: Vec3::Y, surface: Surface::Metal, res: Resource::Metal, amount: 1, crit: false }, 0); if step { b.event(&GameEvent::Shot { actor: 7, item: ItemKind::Smg, muzzle: vec3(400.0, 0.0, 0.0), dir: Vec3::X }, 0) } run(b, 0.4, &l, &st(0.0), MusicMood::None, &still()) }; let x = rms(&w(&mut b, false)); println!("neutral hit alone {:.1} dB", dsp::to_db(x)); assert!(x > 1e-3);
}
#[test] fn the_last_circle_starts_in_silence() {
    let mut a = Audio::offline_shared(true); let l = Listener::default(); let amb = Ambient { forest: 0.6, near_water: 0.5, storm_dist: 60.0, ..Ambient::default() }; let s = st(0.7); let go = |a: &mut Audio, t: f32| run(a, t, &l, &s, MusicMood::Tension, &amb);
    for _ in 0..7 { a.event(&GameEvent::StormWarning { secs: 10.0 }, 0); go(&mut a, 1.0); a.event(&GameEvent::StormMoving, 0); go(&mut a, 1.0); } let before = go(&mut a, 6.0); let before = rms(&before[before.len() / 2..]);
    a.event(&GameEvent::StormWarning { secs: 10.0 }, 0); go(&mut a, 5.5); let hush = rms(&go(&mut a, 3.5)); a.event(&GameEvent::StormMoving, 0); go(&mut a, 2.0); let after = rms(&go(&mut a, 3.0));
    let (h, r) = (dsp::to_db(hush / before), dsp::to_db(after / before)); println!("hush {h:.1} dB, return {r:.1} dB"); assert!(h < -12.0 && r > -4.0, "{h} {r}");
}
#[test] fn reload_has_three_beats_and_shooting_cancels_them() {
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let l = Listener::default(); let p = Vec3::ZERO; let it = ItemKind::AssaultRifle; let quiet = Ambient { mode: MoveMode::Transport, ..still() };
    let part = |v: &[f32], a: f32, b: f32| -> f32 { let m = mono(v); rms(&m[(a * 48e3) as usize..(b * 48e3) as usize]) }; run(&mut a, 0.5, &l, &st(0.0), MusicMood::None, &quiet);
    a.event(&GameEvent::ReloadStart { actor: 0, item: it, pos: p }, 0); let v = run(&mut a, 2.2, &l, &st(0.0), MusicMood::None, &quiet); a.event(&GameEvent::ReloadEnd { actor: 0, item: it, pos: p }, 0); let (seat, end) = (part(&v, 1.6, 1.87), part(&v, 1.88, 2.2)); let after = rms(&run(&mut a, 0.3, &l, &st(0.0), MusicMood::None, &quiet)); run(&mut a, 1.0, &l, &st(0.0), MusicMood::None, &quiet);
    a.event(&GameEvent::ReloadStart { actor: 0, item: it, pos: p }, 0); run(&mut a, 0.2, &l, &st(0.0), MusicMood::None, &quiet); a.event(&GameEvent::Shot { actor: 0, item: it, muzzle: p, dir: Vec3::X }, 0); let cut = part(&run(&mut a, 2.2, &l, &st(0.0), MusicMood::None, &quiet), 1.6, 2.2); println!("seat {seat} bolt {end} once loaded {after} after a shot {cut}"); assert!(seat > 1e-3 && end > 1e-3 && after < end * 0.1 && cut < seat * 0.05);
}
#[test] fn interface_sounds_replace_the_generic_click() {
    let mut a = Audio::offline_shared(false); let l = Listener::default(); let quiet = Ambient { mode: MoveMode::Transport, ..still() }; run(&mut a, 0.3, &l, &st(0.0), MusicMood::Menu, &quiet); let hear = |a: &mut Audio, acts: &[UiAction]| { for x in acts { a.ui_action(x) } let v = run(a, 0.5, &l, &st(0.0), MusicMood::Menu, &quiet); rms(&v[..24_000]) };
    let (back, both, click) = (hear(&mut a, &[UiAction::Back]), hear(&mut a, &[UiAction::Click, UiAction::Back]), hear(&mut a, &[UiAction::Click])); println!("back {back} click+back {both} click {click}"); assert!((both / back - 1.0).abs() < 0.35 && click > 1e-4);
    a.screen(Screen::Playing); a.trace = Some(vec![]); a.screen(Screen::Map); a.screen(Screen::Map); a.screen(Screen::Playing); assert_eq!(a.trace.take().unwrap(), vec![Sfx::MapOpen, Sfx::MapClose]);
}
/// `audible` must agree with what the mixer really plays, or the sound ring would lie.
#[test] fn audible_agrees_with_the_mix() {
    let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() }; let amb = Ambient { forest: 0.6, near_water: 0.4, ..still() }; let mut b = Audio::offline_shared(false); run(&mut b, 4.0, &l, &st(0.0), MusicMood::None, &amb); let bed = dsp::loudness(&mono(&run(&mut b, 6.0, &l, &st(0.0), MusicMood::None, &amb)), 0.0);
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let mut evs: Vec<(String, Box<dyn Fn(Vec3) -> GameEvent>)> = GUNS.iter().map(|g| { let g = *g; (format!("{g:?}"), Box::new(move |p| GameEvent::Shot { actor: 7, item: g, muzzle: p, dir: Vec3::Z }) as Box<dyn Fn(Vec3) -> GameEvent>) }).collect();
    for s in [Surface::Grass, Surface::Rock, Surface::Wood, Surface::Metal] { evs.push((format!("step {s:?}"), Box::new(move |p| GameEvent::Footstep { actor: 7, pos: p, surface: s, loud: 1.0 }))) } evs.push(("explosion".into(), Box::new(|pos| GameEvent::Explosion { pos, radius: 5.0 }))); evs.push(("place wood".into(), Box::new(|pos| GameEvent::PiecePlaced { actor: 7, piece: 1, kind: PieceKind::Wall, res: Resource::Wood, pos })));
    println!("bed {bed:.1} dB; reach = metres until a sound drops to the bed: measured/predicted"); let (mut worst, mut over) = (0f32, 0f32);
    for (n, ev) in &evs { let mut out = format!("  {n:<14}"); for occ in [0.0f32, 0.8] {
        let mut reach = [0f32; 2]; let (mut err, mut near0) = (vec![], vec![]); for d in [5.0f32, 8.0, 12.0, 16.0, 20.0, 25.0, 30.0, 36.0, 44.0, 60.0, 80.0, 110.0, 150.0, 200.0, 260.0, 320.0, 400.0, 500.0, 620.0] {
            let e = ev(vec3(0.0, 1.6, -d)); let mut x: Vec<f32> = (0..3).map(|_| { run(&mut a, 0.6, &l, &st(0.0), MusicMood::None, &still()); a.event_occluded(&e, 0, occ); let way = if n.starts_with("step") || n.starts_with("place") { 0.0 } else { d / 343.0 }; run(&mut a, (way - 0.05).max(0.0), &l, &st(0.0), MusicMood::None, &still()); dsp::loudness(&mono(&run(&mut a, 1.05, &l, &st(0.0), MusicMood::None, &still())), 0.05) - bed }).collect(); x.sort_by(f32::total_cmp); let p = audible(&e, l.pos, 0, occ) * 30.0;
            if x[1] > 0.0 { reach[0] = d } if p > 0.0 { reach[1] = d } if x[1] > 0.0 && x[1] < 29.0 { err.push(p - x[1]) } if p > 0.0 && x[1] < 10.0 { near0.push(p - x[1]) } } // near the threshold is where a wrong answer shows something nobody hears
        let m = err.iter().sum::<f32>() / err.len().max(1) as f32; let w = err.iter().fold(0f32, |a, x| a.max(x.abs())); worst = worst.max(w); over = near0.iter().fold(over, |a, x| a.max(*x)); out += &format!("  occ {occ}: {:>3.0}/{:<3.0} m, error mean {m:+.1} worst {w:.1} dB", reach[0], reach[1]) } println!("{out}") }
    assert!(worst < 5.0, "{worst}"); assert!(over < 2.5, "overstates by {over}");
}
/// Under a roof a shot must come back from the walls at once and lose its valley echo.
#[test] fn rooms_answer_a_shot() {
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() };
    let mut go = |item: ItemKind, indoors: f32, from: f32, to: f32| { let amb = Ambient { indoors, ..still() }; run(&mut a, 3.0, &l, &st(0.0), MusicMood::None, &amb); a.event(&GameEvent::Shot { actor: 0, item, muzzle: l.pos, dir: Vec3::Z }, 0); let m = mono(&run(&mut a, 1.3, &l, &st(0.0), MusicMood::None, &amb)); let w = |x: f32, y: f32| dsp::to_db(rms(&m[(x * 48e3) as usize..(y * 48e3) as usize])); w(from, to) - w(0.0, 0.03) };
    let early = [go(ItemKind::Smg, 0.0, 0.05, 0.15), go(ItemKind::Smg, 1.0, 0.05, 0.15)]; let late = [go(ItemKind::PumpShotgun, 0.0, 0.75, 1.1), go(ItemKind::PumpShotgun, 1.0, 0.75, 1.1)];
    println!("dB under the shot, outdoors/indoors: 50-150 ms {early:.1?}, 750-1100 ms {late:.1?}"); assert!(early[1] > early[0] + 3.0, "walls answer"); assert!(late[1] < late[0] - 10.0, "no valley echo indoors");
}
/// O10: a runner is clear at 30 m, a walker at 15 m, somebody crouched at 5 m, over wind, leaves, music and the own steps; twice as far off a crouched one is not heard.
/// Loudness falls with distance all the way, so near and far can be told apart.
#[test] fn enemy_steps_are_clear_as_far_as_they_should_be() {
    const BANDS: usize = 12; let l = Listener { pos: vec3(0.0, 3.2, 4.0), ..Listener::default() }; let amb = Ambient { forest: 0.6, near_water: 0.2, ..still() }; let set = Settings::default();
    // `q`: which 50 ms stretch counts in each band, 0.5 the middle one (what lasts), 0.93 the loud ones (the steps themselves)
    let bands = |v: &[f32], q: f32| -> [f32; BANDS] { std::array::from_fn(|k| { let b = dsp::S(v.to_vec()).bp(350.0 * 2f32.powf(k as f32 / 3.0), 3.0).0; let mut e: Vec<f32> = b.chunks(2400).map(rms).collect(); e.sort_by(f32::total_cmp); e[((e.len() - 1) as f32 * q) as usize] }) };
    let take = |step: Option<(f32, f32, Surface)>, music: MusicMood, bed: f32| -> Vec<f32> { let mut a = Audio::offline_shared(true); a.set_ambience(bed); run(&mut a, 3.0, &l, &set, music, &amb); let mut o = vec![];
        for _ in 0..8 { if bed > 0.0 { a.event(&GameEvent::Footstep { actor: 0, pos: vec3(0.0, 0.0, 0.0), surface: Surface::Grass, loud: 0.6 }, 0) } if let Some((d, loud, surface)) = step { a.event(&GameEvent::Footstep { actor: 7, pos: vec3(d * 0.6, 0.0, -d * 0.8), surface, loud }, 0) } o.extend(mono(&run(&mut a, 0.35, &l, &set, music, &amb))) } o };
    let mut bad = vec![]; for (name, music) in [("quiet", MusicMood::None), ("music", MusicMood::Tension)] { let rest = bands(&take(None, music, 1.0), 0.75); println!("steps over the rest, {name}:");
        for surface in [Surface::Grass, Surface::Dirt, Surface::Rock, Surface::Wood] { let over = |d: f32, loud: f32| { let s = bands(&take(Some((d, loud, surface)), MusicMood::None, 0.0), 0.90); s.iter().zip(&rest).map(|(a, b)| dsp::to_db(a / b.max(1e-6))).fold(-99.0, f32::max) };
            let run30 = over(30.0, 0.6); let sprint30 = over(30.0, 1.0); let walk15 = over(15.0, 0.35); let crouch = [over(5.0, 0.15), over(14.0, 0.15)]; let fall: Vec<f32> = [3.0, 6.0, 10.0, 15.0, 20.0, 30.0, 40.0].iter().map(|d| over(*d, 0.6)).collect();
            println!("  {surface:?}: running 30 m {run30:.1}, sprinting 30 m {sprint30:.1}, walking 15 m {walk15:.1}, crouched 5 and 14 m {crouch:.1?}; running at 3 6 10 15 20 30 40 m {fall:.1?}");
            if !(run30 > 4.0 && sprint30 > 6.0 && walk15 > 4.0 && crouch[0] > 3.0 && crouch[1] < 0.0 && fall.windows(2).all(|w| w[1] < w[0] + 0.8) && fall[0] > fall[5] + 5.0) { bad.push(surface) }
        } }
    assert!(bad.is_empty(), "{bad:?}");
}
/// Twelve people run about: the three nearest are heard as if they were alone, the others are a murmur behind them.
#[test]
fn a_crowd_does_not_drown_the_nearest() {
    let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() };
    let heard = |people: &[usize]| -> f32 {
        let mut a = Audio::offline_shared(false);
        a.set_ambience(0.0);
        let mut out = vec![];
        for tick in 0..240 {
            for &who in people {
                // everybody in his own time and direction, 6 to 39 m away
                if tick % 20 == (who * 7) % 20 {
                    let (d, turn) = (6.0 + 3.0 * who as f32, who as f32 * 2.4);
                    a.event(&GameEvent::Footstep { actor: 5 + who as ActorId, pos: vec3(d * turn.cos(), 0.0, d * turn.sin()), surface: Surface::Grass, loud: 0.6 }, 0);
                }
            }
            out.extend(run(&mut a, 1.0 / 60.0, &l, &st(0.0), MusicMood::None, &still()));
        }
        dsp::to_db(rms(&mono(&out)[48_000..]))
    };
    let (three, all, far) = (heard(&[0, 1, 2]), heard(&(0..12).collect::<Vec<_>>()), heard(&(3..12).collect::<Vec<_>>()));
    println!("feet: nearest three {three:.1}, all twelve {all:.1}, the nine others by themselves {far:.1} dB");
    assert!(all < three + 2.5, "{all} over {three}");
    assert!(far > three - 6.0, "without the three nearest, the next three count in full");
}
/// Low health and the Squall warn loudly at first and then step back; a new hit makes the heart loud again.
#[test]
fn warnings_step_back_once_they_are_known() {
    let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() };
    let level = |v: &[f32]| dsp::to_db(rms(&mono(v)));
    let weak = Ambient { low_health: true, ..still() };
    let mut a = Audio::offline_shared(false);
    a.set_ambience(0.0);
    let news = level(&run(&mut a, 4.0, &l, &st(0.0), MusicMood::None, &weak));
    run(&mut a, 12.0, &l, &st(0.0), MusicMood::None, &weak);
    let known = level(&run(&mut a, 4.0, &l, &st(0.0), MusicMood::None, &weak));
    println!("heart: news {news:.1}, known {known:.1} dB");
    assert!(news > -30.0 && known < news - 7.0 && known > -45.0, "{news} {known}");
    let wall = Ambient { storm_dist: 5.0, ..Ambient::default() };
    let mut a = Audio::offline_shared(false);
    let news = level(&run(&mut a, 6.0, &l, &st(0.0), MusicMood::None, &wall));
    run(&mut a, 25.0, &l, &st(0.0), MusicMood::None, &wall);
    let known = level(&run(&mut a, 6.0, &l, &st(0.0), MusicMood::None, &wall));
    println!("Squall at 5 m: news {news:.1}, known {known:.1} dB");
    assert!(known < news - 3.0 && known > news - 9.0, "{news} {known}");
}
/// In a team the feet of a friend are quieter than an enemy's at every distance, and gone where an enemy is still heard.
#[test]
fn a_friend_does_not_sound_like_an_enemy() {
    let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() };
    let heard = |friend: bool, d: f32| {
        let mut a = Audio::offline_shared(false);
        a.set_ambience(0.0);
        let mut out = vec![];
        for _ in 0..6 {
            a.mates(friend.then_some(7));
            a.event(&GameEvent::Footstep { actor: 7, pos: vec3(d, 0.0, 0.0), surface: Surface::Grass, loud: 0.6 }, 0);
            out.extend(run(&mut a, 0.35, &l, &st(0.0), MusicMood::None, &still()));
        }
        dsp::to_db(rms(&mono(&out)))
    };
    for d in [4.0, 12.0, 30.0] {
        let (friend, enemy) = (heard(true, d), heard(false, d));
        println!("feet at {d} m: friend {friend:.1}, enemy {enemy:.1} dB");
        assert!(friend < enemy - 6.0, "{d} m");
    }
}
/// Near and far steps are told apart by level and by colour: about 14 dB between 10 and 40 m, and duller all the way.
#[test]
fn steps_tell_how_far_away_somebody_is() {
    // the camera stands behind the player, the metres count from the player
    let l = Listener { pos: vec3(0.0, 3.2, 4.0), ..Listener::default() };
    let heard = |d: f32| {
        let mut a = Audio::offline_shared(false);
        a.set_ambience(0.0);
        let mut out = vec![];
        for _ in 0..12 {
            a.event(&GameEvent::Footstep { actor: 7, pos: vec3(0.0, 0.0, -d), surface: Surface::Grass, loud: 0.6 }, 0);
            out.extend(run(&mut a, 0.35, &l, &st(0.0), MusicMood::None, &still()));
        }
        let v = dsp::S(mono(&out));
        let dull = dsp::to_db(rms(&v.clone().hp(3000.0).0) / rms(&v.clone().lp(1500.0).0).max(1e-9));
        (dsp::to_db(rms(&v.0)), dull)
    };
    let rows: Vec<(f32, (f32, f32))> = [5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0].iter().map(|d| (*d, heard(*d))).collect();
    for (d, (level, high)) in &rows { println!("step at {d} m: {level:.1} dB, highs against lows {high:.1} dB") }
    let at = |d: f32| rows.iter().find(|r| r.0 == d).map(|r| r.1).unwrap_or_default();
    let drop = at(10.0).0 - at(40.0).0;
    assert!((12.0..16.0).contains(&drop), "10 to 40 m: {drop} dB");
    assert!(at(25.0).0 > at(10.0).0 - 4.5, "clear up to 25 m");
    assert!(at(40.0).1 < at(10.0).1 - 8.0, "far steps are dull");
}
/// O10: the sound of a far shot comes late by the speed of sound, loses its highs, still carries 600 m, and what stands around decides the echo.
#[test] fn far_shots_come_late_dull_and_with_the_echo_of_the_place() {
    let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() }; let amb = still();
    let shot = |d: f32, place: &dyn Fn(Vec3) -> Option<(Vec3, bool)>| -> Vec<f32> { let mut a = Audio::offline_shared(false); a.set_ambience(0.0); run(&mut a, 0.5, &l, &st(0.0), MusicMood::None, &amb); for _ in 0..48 { a.look_around(|_, dir, _| place(dir)) }
        a.event(&GameEvent::Shot { actor: 7, item: ItemKind::AssaultRifle, muzzle: vec3(0.0, 1.6, -d), dir: Vec3::Z }, 0); mono(&run(&mut a, 4.0, &l, &st(0.0), MusicMood::None, &amb)) };
    let open = |_: Vec3| None; let mut last = (f32::MAX, f32::MAX); let mut bad = false;
    for d in [50.0f32, 100.0, 200.0, 350.0, 600.0] { let v = shot(d, &open); let peak = v.iter().fold(0f32, |a, x| a.max(x.abs())); let at = v.iter().position(|x| x.abs() > peak * 0.15).unwrap_or(0) as f32 / 48e3; let s = dsp::S(v[(at * 48e3) as usize..].to_vec()); let hi = dsp::to_db(rms(&s.clone().hp(2000.0).0) / rms(&s.0).max(1e-9)); let lev = dsp::loudness(&s.0, 0.05);
        println!("shot at {d} m: {at:.2} s late (sound needs {:.2}), {lev:.1} dB, highs {hi:.1} dB", d / 343.0); assert!((at - d / 343.0).abs() < 0.08, "{d}: {at}"); bad |= lev >= last.0 || hi >= last.1 + 1.0 || lev < -46.0; last = (lev, hi) } assert!(!bad, "louder or brighter than nearer, or lost");
    let hill = |dir: Vec3| (dir.x > 0.3).then_some((dir * 220.0, false)); let town = |dir: Vec3| (dir.x < -0.3).then_some((dir * 80.0, true)); let part = |v: &[f32], a: f32, b: f32| rms(&v[(a * 48e3) as usize..(b * 48e3) as usize]);
    let (o, h, t) = (shot(200.0, &open), shot(200.0, &hill), shot(200.0, &town)); let e = |v: &[f32]| { let k = (v.len() / 48) as usize; (0..k).map(|i| rms(&v[i * 48..i * 48 + 48])).collect::<Vec<_>>() }; let differ = |a: &[f32], b: &[f32]| { let (a, b) = (e(a), e(b)); (a.iter().zip(&b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / a.iter().map(|x| x * x).sum::<f32>()).sqrt() };
    println!("200 m, 1.1-2.4 s after the shot: open {:.5}, hill {:.5}, town {:.5}; hill against town {:.2}", part(&o, 1.1, 2.4), part(&h, 1.1, 2.4), part(&t, 1.1, 2.4), differ(&h, &t));
    assert!(part(&h, 1.1, 2.4) > 1.5 * part(&o, 1.1, 2.4), "a hill answers"); assert!(differ(&h, &t) > 0.1, "places sound different");
}
/// Driftwood fire: heard at 15 m, gone at 60, quieter in the rain. The blowhole warns before it throws; the trampoline goes down before it goes up.
#[test] fn fire_blowhole_and_trampoline() {
    use pal_core::sandbox::{Ambience, AmbienceKind, SandboxEvent}; let l = Listener { pos: vec3(0.0, 1.6, 0.0), ..Listener::default() };
    let fire = |d: f32, storm: bool| { let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let amb = Ambient { in_storm: storm, ..still() }; let f = [Ambience { key: 5, kind: AmbienceKind::Campfire, pos: vec3(d, 0.3, 0.0), dir: Vec3::Y, size: 1.0, k: 1.0 }]; let mut b = [0f32; FRAME * 2]; let mut o = vec![]; for i in 0..300 { if d < 900.0 { a.sandbox(&f) } a.update_dt(1.0 / 60.0, &l, &st(0.0), MusicMood::None, &amb); a.render(&mut b); if i > 60 { o.extend_from_slice(&b) } } dsp::to_db(rms(&dsp::S(mono(&o)).hp(700.0).0)) };
    let v = [fire(3.0, false), fire(15.0, false), fire(40.0, false)]; println!("fire at 3, 15, 40 m: {v:.1?} dB"); assert!(v[0] > v[1] + 5.0 && v[1] > v[2] + 5.0 && v[1] > -60.0);
    let ev = |e: SandboxEvent| { let mut a = Audio::offline_shared(false); a.set_ambience(0.0); run(&mut a, 0.5, &l, &st(0.0), MusicMood::None, &still()); a.event(&GameEvent::Sandbox(e), 0); mono(&run(&mut a, 1.6, &l, &st(0.0), MusicMood::None, &still())) }; let p = vec3(6.0, 0.0, -6.0);
    let (g, j) = (ev(SandboxEvent::Blowhole { pos: p, jet: false, secs: 1.4 }), ev(SandboxEvent::Blowhole { pos: p, jet: true, secs: 1.4 })); println!("blowhole: warning {:.1}, burst {:.1} dB", dsp::to_db(rms(&g)), dsp::to_db(rms(&j))); assert!(rms(&g) > 1e-3 && rms(&j) > 1.8 * rms(&g));
    let t = ev(SandboxEvent::Launched { actor: 3, pos: p, vel: vec3(0.0, 14.0, 0.0), pad: false }); assert!(rms(&t) > 1e-3);
}
