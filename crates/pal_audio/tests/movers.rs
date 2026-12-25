//! Old Patience: heard across the field, never over the steps of somebody near, and silent when nobody names her any more.
use pal_audio::*; use pal_core::*;
fn rms(v: &[f32]) -> f32 { (v.iter().map(|x| x * x).sum::<f32>() / v.len().max(1) as f32).sqrt() }
struct T { a: Audio, l: Listener, amb: Ambient }
impl T { fn go(&mut self, s: f32, m: &[MoverSound]) -> Vec<f32> { let mut b = [0f32; 1600]; let st = Settings { volume: 0.8, music: 0.0, ..Settings::default() }; let mut o = vec![]; for _ in 0..(s * 60.0) as usize { self.a.movers(m); self.a.update_dt(1.0 / 60.0, &self.l, &st, MusicMood::None, &self.amb); self.a.render(&mut b); o.extend(b.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } o } }
#[test] fn the_harvester_works_the_field() {
    let l = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }; let mut t = T { a: Audio::offline_shared(false), l, amb: Ambient { forest: 0.6, near_water: 0.4, storm_dist: 9999.0, ..Ambient::default() } }; t.go(6.0, &[]); let bed = dsp::loudness(&t.go(4.0, &[]), 0.0); t.a.set_ambience(0.0); t.amb = Ambient { storm_dist: 9999.0, mode: MoveMode::Ground, ..Ambient::default() };
    let m = |d: f32, share: f32, held: bool, kind| MoverSound { object: 3, kind, pos: vec3(d * 0.6, 0.0, -d * 0.8), vel: Vec3::X, share, held }; let h = MoverVoice::Harvester; let at = |t: &mut T, x: MoverSound| { t.go(2.5, &[x]); let r = dsp::loudness(&t.go(4.0, &[x]), 0.0) - bed; t.go(2.5, &[]); r };
    let run: Vec<f32> = [8.0f32, 25.0, 60.0, 100.0, 120.0, 150.0].iter().map(|d| at(&mut t, m(*d, 1.0, false, h))).collect(); let idle = at(&mut t, m(8.0, 0.0, true, h)); let drum: Vec<f32> = [10.0f32, 60.0, 120.0].iter().map(|d| at(&mut t, m(*d, 1.0, false, MoverVoice::Drum))).collect(); let gone = dsp::loudness(&t.go(1.0, &[]), 0.05);
    let one = |t: &mut T, f: &dyn Fn(&mut Audio, Vec3), d: f32| { f(&mut t.a, vec3(d * 0.6, 1.0, -d * 0.8)); let r = dsp::loudness(&t.go(1.6, &[]), 0.05) - bed; t.go(0.5, &[]); r }; let horn: Vec<f32> = [10.0f32, 80.0, 80.0, 80.0].iter().map(|d| one(&mut t, &|a, p| a.mover_hold(3, h, p), *d)).collect(); let start = one(&mut t, &|a, p| a.mover_start(3, h, p), 20.0); let rest = one(&mut t, &|a, p| a.mover_rest(4, MoverVoice::Drum, p), 40.0);
    let step = one(&mut t, &|a, p| a.event(&GameEvent::Footstep { actor: 6, pos: p, surface: Surface::Dirt, loud: 0.6 }, 0), 8.0);
    println!("dB over the ambience: running at 8/25/60/100/120/150 m {run:.1?}, idling at 8 m {idle:.1}; drum at 10/60/120 m {drum:.1?}; horn 1st at 10 m, 2nd to 4th at 80 m {horn:.1?}; start at 20 m {start:.1}, drum rests at 40 m {rest:.1}; an enemy walking 8 m away {step:.1}; gone {gone:.0} dB");
    assert!(run.windows(2).all(|w| w[1] < w[0]) && run[3] > -6.0 && run[5] < -6.0 && idle < run[0] - 2.0 && run[0] < step + 6.0 && horn[1] > 0.0 && horn[3] < horn[1] - 2.0 && gone < -70.0);
    // she stands beside somebody who walks: his steps must still come out in one band at least
    let near = m(12.0, 1.0, false, h); let hum = t.go(3.0, &[near]); t.go(2.5, &[]); let mut steps = vec![]; for _ in 0..6 { t.a.event(&GameEvent::Footstep { actor: 6, pos: vec3(-6.0, 0.0, -5.0), surface: Surface::Dirt, loud: 0.6 }, 0); steps.extend(t.go(0.5, &[])) }
    let over = [500.0f32, 1000.0, 2000.0, 4000.0].iter().map(|f| { let b = |v: &[f32]| dsp::S(v.to_vec()).bp(*f, 2.0).0; let q = dsp::to_db(rms(&b(&hum))); let s = b(&steps); let mut p: Vec<f32> = s.chunks(24_000).map(|c| c.chunks(1200).map(|x| dsp::to_db(rms(x))).fold(-99.0, f32::max)).collect(); p.sort_by(f32::total_cmp); p[p.len() / 2] - q }).fold(-99.0, f32::max); println!("steps 8 m away over the harvester 12 m away: {over:.1} dB in the best band"); assert!(over > 6.0, "{over}");
}
/// The same through the game's events: start, horn that softens from the third call, rest; and gulls that give somebody away, but not across the island.
#[test] fn events_reach_the_ear() {
    let l = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }; let mut t = T { a: Audio::offline_shared(false), l, amb: Ambient { storm_dist: 9999.0, ..Ambient::default() } }; t.a.set_ambience(0.0); t.go(1.0, &[]);
    let mut hear = |e: LivingEvent| { t.a.event(&GameEvent::Living(e), 0); let r = dsp::loudness(&t.go(1.6, &[]), 0.05); t.go(1.5, &[]); r }; let at = |d: f32| vec3(d * 0.6, 1.0, -d * 0.8); let what = MoverKind::Harvester;
    let start = hear(LivingEvent::MoverStart { object: 9, what, pos: at(20.0), actor: None }); let horn: Vec<f32> = (0..3).map(|_| hear(LivingEvent::MoverHold { object: 9, what, pos: at(20.0) })).collect(); let rest = hear(LivingEvent::MoverRest { object: 9, what, pos: at(20.0), stop: 1 }); let drum = hear(LivingEvent::MoverHold { object: 8, what: MoverKind::Drum, pos: at(20.0) });
    let up = |d: f32| LivingEvent::GullsUp { flock: 0, pos: at(d), count: 7, actor: None }; let gulls: Vec<f32> = [10.0f32, 40.0, 100.0, 200.0].iter().map(|d| hear(up(*d))).collect(); let bad = hear(LivingEvent::GullsUp { flock: 0, pos: Vec3::NAN, count: 7, actor: None });
    let told: Vec<f32> = [10.0f32, 40.0, 100.0, 200.0].iter().map(|d| audible(&GameEvent::Living(up(*d)), l.pos, 0, 0.0)).collect();
    println!("events at 20 m: start {start:.1}, horn {horn:.1?}, rest {rest:.1}, drum held {drum:.0}; gulls up at 10/40/100/200 m {gulls:.1?} dB, told {told:.1?}; bad place {bad:.0}");
    assert!(start > -45.0 && rest > -45.0 && horn[0] > -40.0 && horn[2] < horn[0] - 2.0 && drum < -90.0 && bad < -90.0); assert!(gulls[0] > gulls[1] + 3.0 && gulls[1] > gulls[2] && gulls[2] > -60.0 && gulls[3] < -80.0 && told[3] <= 0.0);
}
/// Wheat and maize: running through is heard about 20 m away, crouching about 6 m, over the usual background. Standing still is silent.
#[test] fn a_crop_gives_a_runner_away() {
    let l = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }; let field = Ambient { forest: 0.25, storm_dist: 9999.0, mode: MoveMode::Ground, ..Ambient::default() }; let quiet = Ambient { storm_dist: 9999.0, ..Ambient::default() }; const B: [f32; 6] = [500.0, 1000.0, 2000.0, 3200.0, 5000.0, 7500.0];
    let bands = |v: &[f32]| -> Vec<f32> { B.iter().map(|f| dsp::to_db(rms(&dsp::S(v.to_vec()).bp(*f, 1.4).0) + 1e-7)).collect() }; let mut t = T { a: Audio::offline_shared(false), l, amb: field }; t.go(8.0, &[]); let bed = bands(&t.go(10.0, &[]));
    let mut t = T { a: Audio::offline_shared(false), l, amb: quiet }; t.a.set_ambience(0.0); let mut walk = |actor: u32, d: f32, speed: f32| -> f32 { t.go(0.6, &[]); let mut v = vec![]; for _ in 0..180 { t.a.body(actor, BodySound::Crop { speed }, vec3(d * 0.6, 0.0, -d * 0.8), 0); v.extend(t.go(0.0168, &[])) } let e = bands(&v[24_000..]); (0..B.len()).map(|k| e[k] - bed[k]).fold(-99.0, f32::max) };
    let far = [4.0f32, 6.0, 9.0, 13.0, 20.0, 28.0, 40.0]; let run: Vec<f32> = far.iter().map(|d| walk(4, *d, 5.6)).collect(); let sprint: Vec<f32> = far.iter().map(|d| walk(4, *d, 7.8)).collect(); let crouch: Vec<f32> = far.iter().map(|d| walk(4, *d, 3.0)).collect(); let (own, still) = (walk(0, 0.0, 5.6), walk(4, 4.0, 0.0));
    println!("crop, dB over the background in the best band at {far:?} m: run {run:.1?}, sprint {sprint:.1?}, crouch {crouch:.1?}; own {own:.1}, standing {still:.0}");
    assert!(run[4] > 3.0 && run[6] < 0.0 && crouch[1] > 3.0 && crouch[3] < 1.0 && sprint[4] > run[4] && still < -30.0);
}
/// The four bells of the tower climb with every one that is struck, ring for seconds, and carry across the city.
#[test]
fn bells_climb_and_carry() {
    use pal_audio::{dsp, *};
    use pal_core::*;
    let ring = |count: u8, d: f32| {
        let mut a = Audio::offline_shared(false);
        a.set_ambience(0.0);
        a.bell(vec3(0.0, 2.0, -d), count);
        let mut block = [0f32; 1600];
        let mut out = vec![];
        for _ in 0..480 {
            a.update_dt(1.0 / 60.0, &Listener { pos: vec3(0.0, 2.0, 0.0), ..Listener::default() }, &Settings { music: 0.0, ..Settings::default() }, MusicMood::None, &Ambient { storm_dist: 9999.0, ..Ambient::default() });
            a.render(&mut block);
            out.extend(block.chunks(2).map(|c| (c[0] + c[1]) * 0.5));
        }
        out
    };
    // the strike note is the loudest partial an octave above the prime
    let pitch = |v: &[f32]| (230..480).map(|f| (dsp::loudness(&dsp::S(v[24_000..96_000].to_vec()).bp(f as f32, 40.0).0, 0.0), f)).max_by(|a, b| a.0.total_cmp(&b.0)).map_or(0, |x| x.1);
    let notes: Vec<i32> = (1..=4).map(|n| pitch(&ring(n, 20.0))).collect();
    let near = ring(1, 20.0);
    let (start, late) = (dsp::loudness(&near[..48_000], 0.0), dsp::loudness(&near[48_000 * 5..48_000 * 6], 0.0));
    let (far, tank) = (dsp::loudness(&ring(1, 180.0)[..96_000], 0.0), dsp::loudness(&ring(0, 20.0)[..48_000], 0.0));
    println!("bells: notes {notes:?} Hz, first second {start:.1}, sixth {late:.1}, at 180 m {far:.1}, tank {tank:.1} dB");
    assert!(notes.windows(2).all(|n| n[1] > n[0] + 15));
    assert!(late > -62.0 && late < start - 8.0 && far > -45.0);
}
