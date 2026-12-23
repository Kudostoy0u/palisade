//! Renders every sound and music stem to WAV + spectrogram PNG and prints objective statistics. Makes no sound.
//! `cargo run -p pal_audio --release --example audition [name-filter] [--no-music] [--no-wav]`
use pal_audio::{bank::*, dsp::*, music, sfx::*};
use rayon::prelude::*;
use std::{fs, path::Path};

mod common; use common::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let has = |f: &str| args.iter().any(|a| a == f); let filt = args.iter().find(|a| !a.starts_with("--")).cloned().unwrap_or_default().to_lowercase();
    let dir = Path::new("shots/pal_audio"); for d in ["wav", "png"] { if let Err(e) = fs::create_dir_all(dir.join(d)) { eprintln!("{e}"); return } }
    let t = std::time::Instant::now(); let ids: Vec<Sfx> = Sfx::ALL.iter().copied().filter(|s| s.def().name.to_lowercase().contains(&filt)).collect();
    let rows: Vec<(Row, Img, f32)> = ids.par_iter().map(|&s| {
        let d = s.def(); let clips: Vec<Clip> = (0..d.vars as usize).map(|v| render_clip(s, v)).collect(); let fl = |c: &Clip| c.data.iter().map(|x| *x as f32 * c.scale).collect::<Vec<f32>>();
        if !has("--no-wav") { let mut all = vec![]; for c in &clips { all.extend(fl(c)); if !d.looped { all.extend(vec![0.0; 9600]) } } wav(&dir.join(format!("wav/{}.wav", d.name)), 1, &all) }
        let v = fl(&clips[0]); let im = picture(d.name, &v, 300); im.save(&dir.join(format!("png/{}.png", d.name)));
        let spread = { let l: Vec<f32> = clips.iter().map(|c| loudness(&fl(c), if d.looped { 0.4 } else { 0.05 })).collect(); l.iter().cloned().fold(f32::MIN, f32::max) - l.iter().cloned().fold(f32::MAX, f32::min) };
        (analyse(d.name, &v, d.looped, if d.looped { 0.4 } else { 0.05 }), im, spread) }).collect();
    println!("{:<15}{:>6}{:>7}{:>7}{:>6}{:>9}{:>7}{:>7}  {:>4}{:>5}{:>5}{:>5}{:>5}{:>5}{:>6}{:>6}{:>6}", "sound", "s", "peak", "loud", "tgt", "dc", "atk ms", "cent", "<120", "-500", "-2k", "-6k", ">6k", "clip", "tail", "seam", "var±");
    let mut bad = 0;
    for ((r, _, sp), s) in rows.iter().zip(&ids) { let d = s.def(); let warn = r.dc.abs() > 0.003 || r.clip > 0 || (!d.looped && r.tail > -60.0) || r.seam > 1.5 || (r.loud - d.loud).abs() > 1.5 || *sp > 1.0; bad += warn as u32;
        println!("{:<15}{:>6.2}{:>7.1}{:>7.1}{:>6.1}{:>9.5}{:>7.2}{:>7.0}  {:>4.0}{:>5.0}{:>5.0}{:>5.0}{:>5.0}{:>5}{:>6.0}{:>6.2}{:>6.2}{}", r.name, r.secs, r.peak, r.loud, d.loud, r.dc, r.atk, r.cent, r.bands[0], r.bands[1], r.bands[2], r.bands[3], r.bands[4], r.clip, r.tail.max(-99.0), r.seam, sp, if warn { "  <-- check" } else { "" }) }
    for (k, ch) in rows.chunks(20).enumerate() { let mut m = Img::new(5 * 304, ch.len().div_ceil(5) * 200); for (i, (_, im, _)) in ch.iter().enumerate() { m.blit(im, i % 5 * 304, i / 5 * 200) } m.save(&dir.join(format!("sheet_{k:02}.png"))) }
    println!("{} sounds, {} flagged, {:.2}s", rows.len(), bad, t.elapsed().as_secs_f32());
    if has("--no-music") { return }
    for tr in music::Track::ALL { let name = format!("{tr:?}"); if !format!("music{}", name.to_lowercase()).contains(&filt) { continue } let t = std::time::Instant::now(); let s = music::render(tr); let ms = t.elapsed().as_millis(); let v: Vec<f32> = s.data.iter().map(|x| *x as f32 * s.scale).collect(); if !has("--no-wav") { wav(&dir.join(format!("wav/Music{name}.wav")), 2, &v) }
        let (l, r): (Vec<f32>, Vec<f32>) = v.chunks(2).map(|c| (c[0], c[1])).unzip(); let mono: Vec<f32> = l.iter().zip(&r).map(|(a, b)| (a + b) * 0.5).collect(); picture(&format!("MUSIC {name}"), &mono, 1200).save(&dir.join(format!("png/Music{name}.png")));
        let a = analyse(&name, &mono, s.looped, 0.4); let corr = { let (mut x, mut y, mut z) = (0f64, 0f64, 0f64); for (a, b) in l.iter().zip(&r) { x += (a * b) as f64; y += (a * a) as f64; z += (b * b) as f64 } x / (y * z).sqrt().max(1e-9) };
        println!("music {:<10}{:>6.1}s peak {:>5.1} integrated {:>5.1} max400ms {:>5.1} dc {:>8.5} cent {:>5.0} bands {:>3.0}/{:.0}/{:.0}/{:.0}/{:.0} clip {} seam {:.2} L/R corr {:.2} render {ms} ms", name, a.secs, to_db(v.iter().fold(0f32, |m, x| m.max(x.abs()))), music::stereo_loudness(&l, &r), a.loud, a.dc, a.cent, a.bands[0], a.bands[1], a.bands[2], a.bands[3], a.bands[4], a.clip, a.seam, corr) }
}
