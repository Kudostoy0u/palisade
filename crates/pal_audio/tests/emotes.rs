//! The noises of gestures: heard by those who stand around, gone at 15 m, and no two alike.
use pal_audio::*;
use pal_audio::sfx::Sfx;
use pal_core::emote::EmoteSound::{self, *};
use pal_core::*;
const ALL: [EmoteSound; 12] = [Cloth, Pat, Thump, Breath, Sigh, Blow, Sip, Cough, Snap, Stamp, Rope, Drip];
/// one noise at `d` metres from the player, whose camera is 4.5 m behind; quiet surroundings, no music
fn heard(s: EmoteSound, d: f32) -> Vec<f32> {
    let mut a = Audio::offline_shared(false); a.set_ambience(0.0); let l = Listener { pos: vec3(0.0, 1.7, 4.5), ..Listener::default() }; let st = Settings { music: 0.0, ..Settings::default() }; let amb = Ambient { mode: MoveMode::Ground, storm_dist: 9999.0, ..Ambient::default() };
    let mut o = vec![]; let mut b = [0.0f32; 1600]; for i in 0..66 { if i == 6 { a.emote(s, vec3(0.0, 0.0, -d)) } a.update_dt(1.0 / 60.0, &l, &st, MusicMood::None, &amb); a.render(&mut b); if i >= 6 { o.extend(b.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } } o
}
#[test] fn gestures_are_heard_nearby_and_not_beyond() {
    let level = |v: &[f32]| dsp::loudness(v, 0.05); let mut prints: Vec<(EmoteSound, Vec<f32>)> = vec![];
    for s in ALL {
        let (near, mid, gone) = (level(&heard(s, 2.0)), level(&heard(s, 8.0)), level(&heard(s, 15.6))); println!("{s:?}: at 2, 8 and past 15 m {near:.1} {mid:.1} {gone:.1} dB");
        assert!((-40.0..-22.0).contains(&near), "{s:?} {near}"); assert!(mid > -52.0 && mid < near - 4.0, "{s:?} {mid}"); assert!(gone < -70.0, "{s:?} {gone}");
        let v = heard(s, 2.0); let mut p = vec![]; for f in [120.0f32, 300.0, 750.0, 1900.0, 4700.0, 9500.0] { let x = dsp::S(v.clone()).bp(f, 1.2).0; for t in [0.0f32, 0.05, 0.13, 0.3, 0.6, 0.95].windows(2) { let w = &x[(t[0] * 48e3) as usize..(t[1] * 48e3) as usize]; p.push((10.0 * (w.iter().map(|x| x * x).sum::<f32>() / w.len() as f32 + 1e-9).log10()).max(-80.0)) } } prints.push((s, p));
    }
    let mut worst = (99.0f32, Cloth, Cloth); for i in 0..prints.len() { for j in 0..i { let d = (prints[i].1.iter().zip(&prints[j].1).map(|(a, b)| (a - b) * (a - b)).sum::<f32>() / 30.0).sqrt(); if d < worst.0 { worst = (d, prints[i].0, prints[j].0) } } }
    println!("closest gestures: {worst:?}"); assert!(worst.0 > 3.0, "{worst:?}"); assert!(Sfx::EmoteSnap.def().vars >= 3);
    let mut a = Audio::offline_shared(false); a.emote(Snap, vec3(f32::NAN, 0.0, 0.0));
}

/// The tunes of three gestures: heard like the other noises, and every piece ends in time for the next.
#[test]
fn tunes_fit_their_gestures() {
    let pieces = [(PumpTuneA, 2.0), (PumpTuneB, 2.0), (PumpTuneC, 2.0), (PumpTuneD, 2.0), (BuoyTuneA, 2.4), (BuoyTuneB, 2.4), (BuoyTuneC, 2.4), (PiperTuneA, 1.6), (PiperTuneB, 1.6), (PiperTuneC, 1.6), (PiperTuneD, 1.6)];
    for (piece, secs) in pieces {
        let (near, gone) = (dsp::loudness(&heard(piece, 2.0), 0.4), dsp::loudness(&heard(piece, 15.6), 0.4));
        println!("{piece:?}: at 2 and past 15 m {near:.1} {gone:.1} dB");
        assert!((-40.0..-22.0).contains(&near) && gone < -70.0);
        let id = Sfx::ALL.iter().copied().find(|id| id.def().name == format!("{piece:?}")).expect("its row");
        let clip = bank::render_clip(id, 0);
        let long = clip.data.len() as f32 / 48_000.0;
        assert!(long > secs - 0.3 && long <= secs + 0.16, "{piece:?} is {long:.2} s");
    }
}
