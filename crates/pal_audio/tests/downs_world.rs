//! Down and helped up, heard by others: at its place, with a loop that rises until he stands.
use pal_audio::{dsp, *}; use pal_core::{GameEvent::*, *};
fn run(a: &mut Audio, secs: f32) -> [Vec<f32>; 2] { let (st, amb, l) = (Settings { music: 0.0, ..Settings::default() }, Ambient { storm_dist: 9999.0, ..Ambient::default() }, Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }); let mut b = [0f32; 1600]; let mut o = [vec![], vec![]]; for _ in 0..(secs * 60.0) as usize { a.update_dt(1.0 / 60.0, &l, &st, MusicMood::None, &amb); a.render(&mut b); for c in b.chunks(2) { o[0].push(c[0]); o[1].push(c[1]) } } o }
fn quiet() -> Audio { let mut a = Audio::offline_shared(false); a.set_ambience(0.0); run(&mut a, 0.1); a }
fn db(v: &[f32]) -> f32 { dsp::to_db((v.iter().map(|x| x * x).sum::<f32>() / v.len().max(1) as f32).sqrt()) }
#[test] fn others_hear_who_goes_down_and_who_helps() {
    let p = vec3(9.0, 0.0, -3.0); let mut a = quiet(); a.event(&Down { actor: 7, by: Some(4), item: None, pos: p }, 0); let o = run(&mut a, 0.6); println!("drops: left {:.1} right {:.1} dB", db(&o[0]), db(&o[1])); assert!(db(&o[1]) > db(&o[0]) + 3.0 && db(&o[1]) > -50.0); assert!(audible(&Down { actor: 7, by: Some(4), item: None, pos: p }, vec3(0.0, 1.7, 0.0), 0, 0.0) > 0.2);
    // crawling is no walking: quieter than a sprint, there all the same
    a.event(&Footstep { actor: 7, pos: p, loud: 0.15, surface: Surface::Grass }, 0); let crawl = db(&run(&mut a, 0.5)[1]); let mut b = quiet(); b.event(&Footstep { actor: 7, pos: p, loud: 1.0, surface: Surface::Grass }, 0); let sprint = db(&run(&mut b, 0.5)[1]); println!("crawl {crawl:.1}, sprint {sprint:.1} dB"); assert!(crawl < sprint && crawl > -56.0);
    // helping: louder and higher until the end, then gone
    a.event(&ReviveStarted { actor: 7, by: 8 }, 0); let first = run(&mut a, 1.5); run(&mut a, 3.0); let last = run(&mut a, 1.4); let (f, l) = (db(&first[1]), db(&last[1])); let hi = |v: &[f32]| db(&dsp::S(v.to_vec()).hp(500.0).0) - db(&dsp::S(v.to_vec()).lp(350.0).0); println!("helping: {f:.1} then {l:.1} dB, balance {:.1} then {:.1}", hi(&first[1]), hi(&last[1])); assert!(l > f + 1.0 && f > -60.0 && hi(&last[1]) > hi(&first[1]));
    a.event(&Revived { actor: 7, by: 8, pos: p }, 0); let up = db(&run(&mut a, 0.6)[1]); run(&mut a, 1.5); let after = db(&run(&mut a, 0.5)[1]); println!("stands {up:.1}, after {after:.1}"); assert!(up > -52.0 && after < -90.0);
    // stopped, lost and unknown: nothing stays behind, nothing breaks
    a.event(&Down { actor: 7, by: Some(0), item: None, pos: p }, 0); a.event(&ReviveStarted { actor: 7, by: 0 }, 0); run(&mut a, 1.0); a.event(&ReviveStopped { actor: 7 }, 0); run(&mut a, 1.6); assert!(db(&run(&mut a, 0.4)[0]) < -90.0, "stopped");
    a.event(&ReviveStarted { actor: 7, by: 8 }, 0); run(&mut a, 9.0); assert!(db(&run(&mut a, 0.4)[1]) < -90.0, "lost"); for i in 20..40 { a.event(&ReviveStarted { actor: i, by: i + 50 }, 0) } a.event(&Down { actor: 9, by: None, item: None, pos: vec3(f32::NAN, 0.0, 0.0) }, 0); a.event(&ReviveStarted { actor: 9, by: 3 }, 0); assert!(run(&mut a, 0.5)[0].iter().all(|x| x.is_finite()));
}
