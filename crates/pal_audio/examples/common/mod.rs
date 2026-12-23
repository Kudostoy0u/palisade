//! WAV, spectrogram and statistics helpers shared by the examples.
#![allow(dead_code)]
use pal_audio::dsp::*;
use std::{fs, io::Write, path::Path};

pub fn wav(p: &Path, ch: u16, v: &[f32]) {
    let mut o = Vec::with_capacity(44 + v.len() * 2); let n = (v.len() * 2) as u32;
    o.extend(b"RIFF"); o.extend((36 + n).to_le_bytes()); o.extend(b"WAVEfmt "); o.extend(16u32.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend(ch.to_le_bytes()); o.extend(48_000u32.to_le_bytes()); o.extend((48_000 * ch as u32 * 2).to_le_bytes()); o.extend((ch * 2).to_le_bytes()); o.extend(16u16.to_le_bytes()); o.extend(b"data"); o.extend(n.to_le_bytes());
    for x in v { o.extend(((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()) } if let Err(e) = fs::File::create(p).and_then(|mut f| f.write_all(&o)) { eprintln!("{p:?}: {e}") }
}
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len(); let mut j = 0; for i in 1..n { let mut b = n >> 1; while j & b != 0 { j ^= b; b >>= 1 } j |= b; if i < j { re.swap(i, j); im.swap(i, j) } }
    let mut len = 2; while len <= n { let a = -TAU / len as f32; for i in (0..n).step_by(len) { for k in 0..len / 2 { let (s, c) = (a * k as f32).sin_cos(); let (p, q) = (i + k, i + k + len / 2); let (x, y) = (re[q] * c - im[q] * s, re[q] * s + im[q] * c); re[q] = re[p] - x; im[q] = im[p] - y; re[p] += x; im[p] += y } } len <<= 1 }
}
const N: usize = 2048;
fn spec(v: &[f32], at: isize) -> Vec<f32> { let (mut r, mut i) = (vec![0.0; N], vec![0.0; N]); for k in 0..N { let p = at + k as isize - N as isize / 2; if p >= 0 && (p as usize) < v.len() { r[k] = v[p as usize] * (0.5 - 0.5 * (TAU * k as f32 / N as f32).cos()) } } fft(&mut r, &mut i); (0..N / 2).map(|k| (r[k] * r[k] + i[k] * i[k]).sqrt() * 4.0 / N as f32).collect() }
pub struct Img { w: usize, h: usize, d: Vec<u8> }
impl Img {
    pub fn new(w: usize, h: usize) -> Img { Img { w, h, d: vec![14; w * h * 3] } }
    fn px(&mut self, x: usize, y: usize, c: [u8; 3]) { if x < self.w && y < self.h { let i = (y * self.w + x) * 3; self.d[i..i + 3].copy_from_slice(&c) } }
    fn text(&mut self, x: usize, y: usize, s: &str) { for (i, c) in s.chars().enumerate() { let g = glyph(c); for r in 0..5 { for b in 0..3 { if g[r] >> (2 - b) & 1 == 1 { for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { self.px(x + i * 8 + b * 2 + dx, y + r * 2 + dy, [240, 235, 220]) } } } } } }
    pub fn save(&self, p: &Path) { let Ok(f) = fs::File::create(p) else { return }; let mut e = png::Encoder::new(std::io::BufWriter::new(f), self.w as u32, self.h as u32); e.set_color(png::ColorType::Rgb); if let Ok(mut w) = e.write_header() { let _ = w.write_image_data(&self.d); } }
    pub fn blit(&mut self, o: &Img, x0: usize, y0: usize) { for y in 0..o.h { for x in 0..o.w { let i = (y * o.w + x) * 3; self.px(x0 + x, y0 + y, [o.d[i], o.d[i + 1], o.d[i + 2]]) } } }
}
fn glyph(c: char) -> [u8; 5] { match c.to_ascii_uppercase() { 'A' => [2, 5, 7, 5, 5], 'B' => [6, 5, 6, 5, 6], 'C' => [3, 4, 4, 4, 3], 'D' => [6, 5, 5, 5, 6], 'E' => [7, 4, 6, 4, 7], 'F' => [7, 4, 6, 4, 4], 'G' => [3, 4, 5, 5, 3], 'H' => [5, 5, 7, 5, 5], 'I' => [7, 2, 2, 2, 7], 'J' => [1, 1, 1, 5, 2], 'K' => [5, 5, 6, 5, 5], 'L' => [4, 4, 4, 4, 7], 'M' => [5, 7, 7, 5, 5], 'N' => [6, 5, 5, 5, 5], 'O' => [2, 5, 5, 5, 2], 'P' => [6, 5, 6, 4, 4], 'Q' => [2, 5, 5, 6, 3], 'R' => [6, 5, 6, 5, 5], 'S' => [3, 4, 2, 1, 6], 'T' => [7, 2, 2, 2, 2], 'U' => [5, 5, 5, 5, 7], 'V' => [5, 5, 5, 5, 2], 'W' => [5, 5, 7, 7, 5], 'X' => [5, 5, 2, 5, 5], 'Y' => [5, 5, 2, 2, 2], 'Z' => [7, 1, 2, 4, 7], '0' => [7, 5, 5, 5, 7], '1' => [2, 6, 2, 2, 7], '2' => [6, 1, 2, 4, 7], '3' => [6, 1, 2, 1, 6], '4' => [5, 5, 7, 1, 1], '5' => [7, 4, 6, 1, 6], '6' => [3, 4, 7, 5, 7], '7' => [7, 1, 2, 2, 2], '8' => [7, 5, 7, 5, 7], '9' => [7, 5, 7, 1, 6], '.' => [0, 0, 0, 0, 2], '-' => [0, 0, 7, 0, 0], _ => [0; 5] } }
fn heat(x: f32) -> [u8; 3] { let x = x.clamp(0.0, 1.0); let s = |a: f32, b: f32| (((x - a) / (b - a)).clamp(0.0, 1.0) * 255.0) as u8; [s(0.25, 0.7), s(0.5, 0.95), if x < 0.45 { (x / 0.45 * 150.0) as u8 } else { (150.0 * (1.0 - (x - 0.45) / 0.3)).max(0.0) as u8 + s(0.85, 1.0) / 2 }] }
/// waveform on top, log-frequency spectrogram (30 Hz..20 kHz, 90 dB range) below; grid lines at 100, 1k, 10k
pub fn picture(name: &str, v: &[f32], w: usize) -> Img {
    let (wh, sh) = (46, 150); let mut m = Img::new(w, wh + sh); let pk = v.iter().fold(1e-6f32, |a, x| a.max(x.abs()));
    for x in 0..w { let (a, b) = (v.len() * x / w, (v.len() * (x + 1) / w).max(v.len() * x / w + 1).min(v.len())); let (mut lo, mut hi) = (0f32, 0f32); for s in &v[a.min(b)..b] { lo = lo.min(*s); hi = hi.max(*s) } let y = |s: f32| ((0.5 - 0.48 * s / pk) * wh as f32) as usize; for q in y(hi)..=y(lo) { m.px(x, q, [255, 107, 74]) } }
    let cols: Vec<Vec<f32>> = (0..w).map(|x| spec(v, (v.len() * x / w) as isize)).collect(); let top = cols.iter().flatten().fold(1e-9f32, |a, x| a.max(*x));
    for (x, c) in cols.iter().enumerate() { for y in 0..sh { let f = |y: f32| 30.0 * (20_000f32 / 30.0).powf(1.0 - y / sh as f32); let (a, b) = (f(y as f32 + 1.0) / SR * N as f32, f(y as f32) / SR * N as f32); let mut g = 0f32; for k in a as usize..=(b as usize).min(N / 2 - 1) { g = g.max(c[k]) } m.px(x, wh + y, heat(1.0 + to_db(g / top) / 75.0)) } }
    for f in [100.0f32, 1000.0, 10_000.0] { let y = wh + ((1.0 - (f / 30.0).ln() / (20_000f32 / 30.0).ln()) * sh as f32) as usize; for x in (0..w).step_by(6) { m.px(x, y, [90, 110, 130]) } }
    m.text(4, 3, name); m.text(w - 50, 3, &format!("{:.2}S", v.len() as f32 / SR)); m
}
pub struct Row { pub name: String, pub secs: f32, pub peak: f32, pub loud: f32, pub dc: f32, pub atk: f32, pub cent: f32, pub bands: [f32; 5], pub clip: usize, pub tail: f32, pub seam: f32 }
pub fn analyse(name: &str, v: &[f32], looped: bool, win: f32) -> Row {
    let pk = v.iter().fold(0f32, |a, x| a.max(x.abs())); let dc = v.iter().sum::<f32>() / v.len().max(1) as f32;
    let on = v.iter().position(|x| x.abs() > pk * 0.1).unwrap_or(0); let top = v.iter().position(|x| x.abs() > pk * 0.9).unwrap_or(0);
    let mut e = [0f64; 5]; let (mut num, mut den) = (0f64, 0f64); let mut p = 0; while p < v.len() { for (k, m) in spec(v, p as isize).iter().enumerate().skip(1) { let f = k as f32 * SR / N as f32; let q = (m * m) as f64; num += q * f as f64; den += q; e[if f < 120.0 { 0 } else if f < 500.0 { 1 } else if f < 2000.0 { 2 } else if f < 6000.0 { 3 } else { 4 }] += q } p += N / 2 }
    // loop seam: step across the join relative to the signal's own 99.9th percentile step
    let seam = if looped { let mut d: Vec<f32> = v.windows(2).map(|w| (w[1] - w[0]).abs()).collect(); d.sort_by(f32::total_cmp); (v[0] - v[v.len() - 1]).abs() / d[(d.len() as f32 * 0.999) as usize].max(1e-9) } else { 0.0 };
    Row { name: name.into(), secs: v.len() as f32 / SR, peak: to_db(pk), loud: loudness(v, win), dc, atk: (top as f32 - on as f32).max(0.0) / 48.0, cent: (num / den.max(1e-12)) as f32, bands: e.map(|x| (x / den.max(1e-12) * 100.0) as f32), clip: v.iter().filter(|x| x.abs() >= 0.999).count(), tail: to_db(v.iter().rev().take(24).fold(0f32, |a, x| a.max(x.abs()))), seam }
}
