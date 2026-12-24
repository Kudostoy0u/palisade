//! The plain alphabet: our own pen-drawn letters for hosts without CoreText (tests and previews on the build box). The game on a Mac uses the player's system fonts.
//! Each letter is a set of pen strokes on a grid: baseline 0, small letters 7, capitals 10. Corners are rounded unless a stroke starts with `!`; `c` closes a stroke.
//! Widths come near the faces on the Mac but are not the same: judge line lengths in the engine.
use crate::font::*;
use rayon::prelude::*;
const CAP: f32 = 0.70;
/// Per face: atlas pixels per em, reach of the distance field in pixels, then in em: grid step, half a stroke, side bearing.
const FACES: [(f32, f32, f32, f32, f32); 3] = [(92.0, 11.0, 0.054, 0.056, 0.026), (56.0, 9.0, 0.054, 0.052, 0.026), (50.0, 8.0, 0.088, 0.048, 0.040)];
fn strokes(c: char) -> &'static str {
    match c {
        'A' => "!0,0 2,10 4,0|0.7,3 3.3,3", 'B' => "0,0 0,10|0,10 3.6,10 3.6,5.4 0,5.4|0,5.4 4,5.4 4,0 0,0", 'C' => "4,7.5 4,10 0,10 0,0 4,0 4,2.5", 'D' => "0,0 0,10|0,10 4,10 4,0 0,0", 'E' => "!3.4,10 0,10 0,0 3.4,0|0,5.2 3,5.2",
        'F' => "!3.4,10 0,10 0,0|0,5 3,5", 'G' => "4,7.5 4,10 0,10 0,0 4,0 4,4.8|4,4.8 2.2,4.8", 'H' => "0,0 0,10|4,0 4,10|0,5.2 4,5.2", 'I' => "0,0 0,10", 'J' => "3.4,10 3.4,0 0,0 0,2.5", 'K' => "0,0 0,10|4,10 0,4.4|1.4,6 4,0", 'L' => "!0,10 0,0 3.4,0",
        'M' => "!0,0 0,10 2.6,3.5 5.2,10 5.2,0", 'N' => "!0,0 0,10 4,0 4,10", 'O' | '0' => "c0,0 0,10 4,10 4,0", 'P' => "0,0 0,10|0,10 4,10 4,4.6 0,4.6", 'Q' => "c0,0 0,10 4,10 4,0|2.4,2.4 4.4,-0.6", 'R' => "0,0 0,10|0,10 4,10 4,4.6 0,4.6|2,4.6 4,0",
        'S' => "4,7.8 4,10 0,10 0,5.3 4,5.3 4,0 0,0 0,2.2", 'T' => "0,10 4,10|2,10 2,0", 'U' => "0,10 0,0 4,0 4,10", 'V' => "!0,10 2,0 4,10", 'W' => "!0,10 1.4,0 2.8,8 4.2,0 5.6,10", 'X' => "0,10 4,0|0,0 4,10", 'Y' => "!0,10 2,4.6 4,10|2,4.6 2,0", 'Z' => "!0,10 4,10 0,0 4,0",
        'a' => "0.2,5.6 0.2,7 3.4,7 3.4,0|3.4,4.2 0,4.2 0,0 3.4,0", 'b' => "0,0 0,10|0,7 3.5,7 3.5,0 0,0", 'c' => "3.4,5.2 3.4,7 0,7 0,0 3.4,0 3.4,1.8", 'd' => "3.5,0 3.5,10|3.5,7 0,7 0,0 3.5,0", 'e' => "3.4,1.7 3.4,0 0,0 0,7 3.5,7 3.5,3.5|0,3.5 3.5,3.5",
        'f' => "2.8,10 1,10 1,0|0,7 2.6,7", 'g' => "3.5,7 0,7 0,0 3.5,0|3.5,7 3.5,-3 0.2,-3", 'h' => "0,0 0,10|0,7 3.5,7 3.5,0", 'i' => "0,0 0,7|0,9.9 0,10", 'j' => "1,7 1,-3 0,-3|1,9.9 1,10", 'k' => "0,0 0,10|3.3,7 0,3|1.1,4.2 3.4,0", 'l' => "0,10 0,0 1,0",
        'm' => "0,0 0,7|0,7 2.8,7 2.8,0|2.8,7 5.6,7 5.6,0", 'n' => "0,0 0,7|0,7 3.5,7 3.5,0", 'o' => "c0,0 0,7 3.5,7 3.5,0", 'p' => "0,-3 0,7|0,7 3.5,7 3.5,0 0,0", 'q' => "3.5,-3 3.5,7|3.5,7 0,7 0,0 3.5,0", 'r' => "0,0 0,7|0,5.4 0.6,7 2.4,7",
        's' => "3.3,5.6 3.3,7 0,7 0,3.6 3.3,3.6 3.3,0 0,0 0,1.4", 't' => "1,9.4 1,0 2.6,0|0,7 2.6,7", 'u' => "0,7 0,0 3.5,0|3.5,7 3.5,0", 'v' => "!0,7 1.7,0 3.4,7", 'w' => "!0,7 1.2,0 2.5,5.6 3.8,0 5,7", 'x' => "0,7 3.4,0|0,0 3.4,7", 'y' => "0,7 1.8,0.2|!3.5,7 1.2,-3 0.2,-3", 'z' => "!0,7 3.3,7 0,0 3.3,0",
        '1' => "!0.6,8 2.2,10 2.2,0", '2' => "0,7.6 0,10 4,10 4,5.6|!4,5.6 0,0 4,0", '3' => "0,8 0,10 3.8,10 3.8,5.3 1.4,5.3|1.4,5.3 4,5.3 4,0 0,0 0,2", '4' => "!2.6,10 0,2.8 4.2,2.8|3,5.5 3,0", '5' => "!3.7,10 0.2,10 0.2,5.8|0.2,5.8 4,5.8 4,0 0,0 0,2",
        '6' => "3.8,8 3.8,10 0,10 0,0 4,0 4,5.6 0,5.6", '7' => "!0,10 4,10 1.4,0", '8' => "c0.2,5.3 0.2,10 3.8,10 3.8,5.3|c0,0 0,5.3 4,5.3 4,0", '9' => "0.2,2 0.2,0 4,0 4,10 0,10 0,4.4 4,4.4",
        '!' => "0,10 0,3.2|0,0 0,0.1", '"' => "0,10 0,7|1.8,10 1.8,7", '#' => "1,0 1.8,10|3,0 3.8,10|0,3.2 4.4,3.2|0.3,6.8 4.7,6.8", '$' => "4,7.8 4,10 0,10 0,5.3 4,5.3 4,0 0,0 0,2.2|2,11.4 2,-1.4", '%' => "c0,6 0,10 1.8,10 1.8,6|c3.8,0 3.8,4 5.6,4 5.6,0|4.6,10 1,0",
        '&' => "4.4,0 0.8,7.4 0.8,10 2.9,10 2.9,7.2 0,4 0,0 2.8,0 4.2,4", '\'' => "0,10 0,7", '(' => "1.4,11 0,8.5 0,1 1.4,-1.5", ')' => "0,11 1.4,8.5 1.4,1 0,-1.5", '*' => "1.5,10 1.5,6|0,9 3,7|0,7 3,9", '+' => "2,1.6 2,7.2|0,4.4 4,4.4", ',' => "0.5,0.2 0,-1.8", '-' => "0,4.2 2.2,4.2", '.' => "0,0 0,0.1",
        '/' => "0,-0.5 2.8,10.5", ':' => "0,0 0,0.1|0,6.2 0,6.3", ';' => "0.5,0.2 0,-1.8|0.5,6.2 0.5,6.3", '<' => "!3.4,7.4 0,4.4 3.4,1.4", '=' => "0,3 3.6,3|0,6 3.6,6", '>' => "!0,7.4 3.4,4.4 0,1.4", '?' => "0,8 0,10 3.8,10 3.8,5.8 1.9,5.8 1.9,3.2|1.9,0 1.9,0.1",
        '@' => "3.8,3 1.6,3 1.6,7 3.8,7|3.8,7.4 3.8,2.6 5.4,2.6 5.4,10 0,10 0,0 4.6,0", '[' => "!1.5,11 0,11 0,-1.5 1.5,-1.5", '\\' => "0,10.5 2.8,-0.5", ']' => "!0,11 1.5,11 1.5,-1.5 0,-1.5", '^' => "!0,7.4 1.6,10 3.2,7.4", '_' => "0,-1.6 4.4,-1.6", '`' => "0,10.6 1,9",
        '{' => "1.8,11 0.8,11 0.8,4.8 0,4.8|0,4.8 0.8,4.8 0.8,-1.5 1.8,-1.5", '|' => "0,11 0,-1.5", '}' => "0,11 1,11 1,4.8 1.8,4.8|1.8,4.8 1,4.8 1,-1.5 0,-1.5", '~' => "0,4 0,5.4 1.8,5.4 1.8,4 3.6,4 3.6,5.4",
        '°' => "c0,7.4 0,10 1.9,10 1.9,7.4", '×' => "0,1.6 3.6,6.6|0,6.6 3.6,1.6", '–' => "0,4.2 3.6,4.2", '—' => "0,4.2 6.4,4.2", '’' => "0.6,10.2 0,7.8", '‘' => "0,10.2 0.6,7.8", '“' => "0,10.2 0.6,7.8|1.8,10.2 2.4,7.8", '”' => "0.6,10.2 0,7.8|2.4,10.2 1.8,7.8",
        '…' => "0,0 0,0.1|2,0 2,0.1|4,0 4,0.1", '·' => "0,4.4 0,4.5", '•' => "c0,4 0,4.8 0.8,4.8 0.8,4", 'é' => "3.4,1.7 3.4,0 0,0 0,7 3.5,7 3.5,3.5|0,3.5 3.5,3.5|1.3,8.8 2.4,10.6", '±' => "2,3 2,8.2|0,5.6 4,5.6|0,0.4 4,0.4", _ => "",
    }
}
type P = [f32; 2];
fn lerp(a: P, b: P, t: f32) -> P { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }
/// Pen path of one letter in em, already flattened, and the width of the drawing.
fn pen(c: char, step: f32, hw: f32) -> (f32, Vec<[f32; 4]>) {
    let (mut segs, mut wide) = (vec![], 0.0f32); let round = step * 1.7;
    for s in strokes(c).split('|').filter(|s| !s.is_empty()) {
        let (sharp, closed) = (s.starts_with('!'), s.starts_with('c')); let pts: Vec<P> = s.trim_start_matches(['!', 'c']).split(' ').filter_map(|q| { let (x, y) = q.split_once(',')?; Some([x.parse::<f32>().ok()? * step, hw + y.parse::<f32>().ok()? * 0.1 * (CAP - 2.0 * hw)]) }).collect();
        let n = pts.len(); if n == 0 { continue } for p in &pts { wide = wide.max(p[0]) } let mut path: Vec<P> = vec![];
        for i in 0..n { let p = pts[i]; if sharp || !closed && (i == 0 || i + 1 == n) { path.push(p); continue } let (a, b) = (pts[(i + n - 1) % n], pts[(i + 1) % n]);
            let cut = |q: P| { let d = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-6); lerp(p, q, (round / d).min(0.5)) }; let (u, v) = (cut(a), cut(b)); for k in 0..=6 { let t = k as f32 / 6.0; path.push(lerp(lerp(u, p, t), lerp(p, v, t), t)) } }
        if closed || path.len() == 1 { let f = path[0]; path.push(f) } segs.extend(path.windows(2).map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]])) }
    (wide, segs)
}
fn raster(segs: &[[f32; 4]], hw: f32, em: f32, spread: f32) -> Option<Bmp> {
    if segs.is_empty() { return None } let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]); for s in segs { for k in 0..2 { lo[k] = lo[k].min(s[k]).min(s[k + 2]); hi[k] = hi[k].max(s[k]).max(s[k + 2]) } }
    let pad = hw * em + spread + 1.0; let (ox, oy) = ((lo[0] * em - pad).floor(), (lo[1] * em - pad).floor()); let (w, h) = (((hi[0] * em + pad).ceil() - ox) as usize, ((hi[1] * em + pad).ceil() - oy) as usize); let mut px = vec![0u8; w * h];
    for j in 0..h { let y = (oy + (h - 1 - j) as f32 + 0.5) / em; for i in 0..w { let x = (ox + i as f32 + 0.5) / em; let mut d2 = f32::MAX;
        for s in segs { let (dx, dy, qx, qy) = (s[2] - s[0], s[3] - s[1], x - s[0], y - s[1]); let t = ((qx * dx + qy * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0); d2 = d2.min((qx - dx * t).powi(2) + (qy - dy * t).powi(2)) }
        px[j * w + i] = ((0.5 + (hw - d2.sqrt()) * em / (2.0 * spread)) * 255.0 + 0.5).clamp(0.0, 255.0) as u8 } }
    Some(Bmp { w, h, off: [ox / em, -(oy + h as f32) / em], px })
}
pub(crate) fn build() -> (Font, Vec<u8>) {
    let cs = chars(); let (mut faces, mut cells) = (vec![], vec![]);
    for (n, (em, spread, step, hw, side)) in FACES.into_iter().enumerate() {
        cells.extend(cs.par_iter().map(|&c| { if c == ' ' { return Cell { adv: step * 2.4 + side, em, bmp: None } } let (w, mut segs) = pen(c, step, hw); let dx = side + hw; for s in &mut segs { s[0] += dx; s[2] += dx } Cell { adv: w + 2.0 * dx, em, bmp: raster(&segs, hw, em, spread) } }).collect::<Vec<_>>());
        faces.push(FaceData { glyphs: vec![], kern: vec![0.0; 95 * 95], cap: CAP, xh: hw * 0.6 + CAP * 0.7, range: 2.0 * spread / em, name: format!("Shoals Plain {n}") }) }
    sign_face(&mut faces, &mut cells); pack(faces, cells)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn every_letter_is_drawn_and_no_two_are_alike() {
        let cs = &chars()[1..]; for &c in cs { assert!(!pen(c, 0.07, 0.05).1.is_empty(), "{c} has no strokes") }
        for (i, a) in cs.iter().enumerate() { for b in &cs[i + 1..] { assert!((*a, *b) == ('0', 'O') || strokes(*a) != strokes(*b), "{a} is drawn like {b}") } }
        let (f, px) = build(); assert_eq!(px.len(), (f.w * f.h) as usize); for d in &f.faces[..3] { assert_eq!(d.glyphs.len(), NCH); assert!(d.glyphs[1..].iter().all(|g| g.size[0] > 0.0 && g.adv > 0.05 && g.uv.iter().all(|v| (0.0..=1.0).contains(v)))) }
    }
}
