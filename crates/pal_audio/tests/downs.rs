//! The cues of going down and getting up: each in its place in the mix, on its frame, and none mistaken for another.
use pal_audio::{dsp, sfx::Sfx, *}; use pal_core::*;
fn quiet() -> Audio { let mut a = Audio::offline_shared(false); a.set_ambience(0.0); a }
fn run(a: &mut Audio, secs: f32) -> Vec<f32> { let (st, amb, l) = (Settings { music: 0.0, ..Settings::default() }, Ambient { storm_dist: 9999.0, ..Ambient::default() }, Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }); let mut b = [0f32; 1600]; let mut o = vec![]; for _ in 0..(secs * 60.0) as usize { a.update_dt(1.0 / 60.0, &l, &st, MusicMood::None, &amb); a.render(&mut b); o.extend(b.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } o }
fn cue(s: UiSound, secs: f32) -> Vec<f32> { let mut a = quiet(); run(&mut a, 0.1); a.ui_sound(s); run(&mut a, secs) }
fn rms(v: &[f32]) -> f32 { (v.iter().map(|x| x * x).sum::<f32>() / v.len().max(1) as f32).sqrt() }
fn at(v: &[f32], a: f32, b: f32) -> f32 { dsp::to_db(rms(&v[(a * 48e3) as usize..((b * 48e3) as usize).min(v.len())])) }
/// the strongest pitch between `lo` and `hi`
fn pitch(v: &[f32], lo: f32, hi: f32) -> f32 { let mut best = (0.0, 0.0); let mut f = lo; while f < hi { let w = std::f32::consts::TAU * f / 48e3; let (mut c, mut s) = (0.0f32, 0.0f32); for (i, x) in v.iter().enumerate() { let p = w * i as f32; c += x * p.cos(); s += x * p.sin() } let e = c * c + s * s; if e > best.0 { best = (e, f) } f *= 1.006 } best.1 }
#[test] fn the_cues_of_down_and_up() {
    let level = |s: UiSound| dsp::loudness(&cue(s, 1.6), 0.05); use UiSound::*;
    let l = [Down, DownLands, StakeFalls(8), StakeFalls(0), RingCloses, RingBreaks, BackUp, MateDown].map(|s| (s, level(s))); println!("{l:.1?}"); let of = |s: UiSound| l.iter().find(|x| x.0 == s).unwrap().1;
    for (s, x) in l { assert!((-36.0..-10.0).contains(&x), "{s:?} {x}") } for s in [DownLands, StakeFalls(8), RingCloses, RingBreaks, MateDown] { assert!(of(s) < of(Down) - 1.5 && of(s) < of(BackUp) - 1.5, "{s:?} {l:?}") } assert!(of(StakeFalls(0)) > of(StakeFalls(8)) + 1.0 && of(RingBreaks) < of(RingCloses) - 6.0);
    // they start on their frame, and the stake lies half a second later
    for s in [Down, DownLands, StakeFalls(5), RingCloses, BackUp] { let v = cue(s, 0.5); let pk = v.iter().fold(0f32, |a, x| a.max(x.abs())); let on = v.iter().position(|x| x.abs() > pk * 0.15).unwrap() as f32 / 48.0; println!("{s:?} starts after {on:.1} ms"); assert!(on < 12.0, "{s:?} {on}") }
    let v = cue(StakeFalls(8), 1.2); assert!(at(&v, 0.55, 0.62) > at(&v, 0.40, 0.52) + 6.0, "it lies: {} {}", at(&v, 0.40, 0.52), at(&v, 0.55, 0.62));
    // the fall ends on the D from which the way up starts
    let (d, u) = (cue(Down, 1.6), cue(BackUp, 1.6)); let low = pitch(&d[(0.6 * 48e3) as usize..(1.0 * 48e3) as usize], 120.0, 260.0); let first = pitch(&u[..(0.075 * 48e3) as usize], 200.0, 420.0); println!("down rests on {low:.0} Hz, up starts on {first:.0} Hz"); assert!((low - 146.8).abs() < 5.0 && (first - 293.7).abs() < 22.0, "{low} {first}"); assert!(at(&u, 0.5, 0.9) > at(&u, 1.45, 1.6), "it lets go");
    // not to be taken for an elimination
    let elim = { let mut a = quiet(); run(&mut a, 0.1); a.event(&GameEvent::Eliminated { actor: 5, by: Some(0), item: None, pos: vec3(0.0, 0.0, -300.0) }, 0); run(&mut a, 0.9) }; let hit = pal_audio::bank::render_clip(Sfx::DownHit, 0); let hit: Vec<f32> = hit.data.iter().map(|x| *x as f32 * hit.scale).collect(); let late = |v: &[f32]| at(v, 0.3, 0.5) - at(v, 0.0, 0.12); println!("ring after 0.3 s: elimination {:.1} dB, down {:.1} dB", late(&elim), late(&hit)); assert!(late(&elim) > late(&hit) + 6.0);
}
