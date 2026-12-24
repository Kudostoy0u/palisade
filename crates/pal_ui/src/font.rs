//! Glyph metrics, kerning, layout and packing for the SDF atlas. The letters come from CoreText on macOS (`font_mac.rs`, the player's own fonts);
//! other hosts (the Linux build box) draw our plain alphabet (`plain.rs`). No font and no picture of one is kept in the source.
#[path = "plain.rs"] mod plain;
use rayon::prelude::*;
/// 0 = condensed upright for numerals and titles, 1 = the same voice cut for small labels, 2 = sentences and captions, 3 = our own sign capitals (`sign.rs`)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face { Display, Label, Ui, Sign }
pub(crate) const FACE_COUNT: usize = 4;
pub(crate) const EXTRA: &[char] = &['°', '×', '–', '—', '’', '‘', '“', '”', '…', '·', '•', 'é', '±'];
pub(crate) const NCH: usize = 95 + EXTRA.len();
#[inline]
fn slot(c: char) -> Option<usize> { let u = c as u32; if (32..127).contains(&u) { Some(u as usize - 32) } else { EXTRA.iter().position(|&e| e == c).map(|i| i + 95) } }

#[derive(Clone, Copy, Default, Debug)]
/// All in em units except uv (0..1). `off` = quad top-left relative to the pen on the baseline, y down.
pub struct Glyph { pub adv: f32, pub off: [f32; 2], pub size: [f32; 2], pub uv: [f32; 4] }
pub struct FaceData { pub glyphs: Vec<Glyph>, pub(crate) kern: Vec<f32>, pub cap: f32, pub xh: f32, /// width of the 0..1 SDF range in em
    pub range: f32, pub name: String }
pub struct Font { pub faces: Vec<FaceData>, pub w: u32, pub h: u32, /// the moment face, see `display.rs`
    pub disp: crate::display::Disp }
impl Font {
    pub fn face(&self, f: Face) -> &FaceData { &self.faces[f as usize] }
    pub fn width(&self, f: Face, s: &str, track: f32) -> f32 {
        let fd = self.face(f); let mut w = 0.0; let mut prev = None; let mut n = 0;
        for c in s.chars() { let i = slot(c).unwrap_or(31); if let Some(p) = prev { w += fd.kern(p, i) } w += fd.glyphs[i].adv + track; prev = Some(i); n += 1 }
        if n > 0 { w - track } else { 0.0 }
    }
}
impl FaceData {
    #[inline] fn kern(&self, a: usize, b: usize) -> f32 { if a < 95 && b < 95 { self.kern[a * 95 + b] } else { 0.0 } }
    /// calls f(glyph, pen_x_em)
    pub fn layout(&self, s: &str, track: f32, mut f: impl FnMut(&Glyph, f32)) {
        let mut x = 0.0; let mut prev = None;
        for c in s.chars() { let i = slot(c).unwrap_or(31); if let Some(p) = prev { x += self.kern(p, i) } let g = &self.glyphs[i]; if g.size[0] > 0.0 { f(g, x) } x += g.adv + track; prev = Some(i) }
    }
}


/// All faces: the plain ones, and below them in the same picture the moment face, which is drawn in code on every host.
pub fn build() -> (Font, Vec<u8>) {
    let (mut f, mut px) = base(); if f.w < 512 { f.w = 1024; f.h = 1; px = vec![0; 1024] } let old = f.h; f.disp = crate::display::append(f.w, &mut f.h, &mut px);
    let k = old as f32 / f.h as f32; for g in f.faces.iter_mut().flat_map(|d| &mut d.glyphs) { g.uv[1] *= k; g.uv[3] *= k } (f, px)
}
#[cfg(target_os = "macos")]
pub(crate) fn base() -> (Font, Vec<u8>) { crate::font_mac::build() }
#[cfg(not(target_os = "macos"))]
pub(crate) fn base() -> (Font, Vec<u8>) { plain::build() }

/// One rasterised letter: distance field and where its upper left corner lies, in em from the pen.
pub(crate) struct Bmp { pub w: usize, pub h: usize, pub off: [f32; 2], pub px: Vec<u8> }
pub(crate) struct Cell { pub adv: f32, pub em: f32, pub bmp: Option<Bmp> }
/// Every character of a face, in atlas order.
pub(crate) fn chars() -> Vec<char> { (32u8..127).map(|c| c as char).chain(EXTRA.iter().copied()).collect() }
/// Our sign capitals; em size and spread are large because the face is used very large.
pub(crate) fn sign_face(faces: &mut Vec<FaceData>, cells: &mut Vec<Cell>) {
    let (em, spread) = (132.0, 14.0); cells.extend(chars().par_iter().map(|&c| { let (adv, g) = crate::sign::raster(if c.is_ascii_lowercase() { ' ' } else { c }, em, spread); Cell { adv, em, bmp: g.map(|(w, h, off, px)| Bmp { w, h, off, px }) } }).collect::<Vec<_>>());
    faces.push(FaceData { glyphs: vec![], kern: vec![0.0; 95 * 95], cap: crate::sign::CAP, xh: crate::sign::CAP, range: 2.0 * spread / em, name: "Shoals Sign".into() })
}
/// Shelf packing, tallest first. `cells` holds [`NCH`] letters per face. Digits come out tabular.
pub(crate) fn pack(mut faces: Vec<FaceData>, cells: Vec<Cell>) -> (Font, Vec<u8>) {
    let w = 1024usize; let mut order: Vec<usize> = (0..cells.len()).filter(|&i| cells[i].bmp.is_some()).collect(); order.sort_by_key(|&i| std::cmp::Reverse(cells[i].bmp.as_ref().map_or(0, |b| b.h)));
    let (mut x, mut y, mut row) = (1usize, 1usize, 0usize); let mut at = vec![(0usize, 0usize); cells.len()];
    for &i in &order { if let Some(b) = &cells[i].bmp { if x + b.w + 1 > w { x = 1; y += row + 1; row = 0 } at[i] = (x, y); x += b.w + 1; row = row.max(b.h) } }
    let h = (y + row + 1).next_multiple_of(64); let mut px = vec![0u8; w * h];
    for (fi, f) in faces.iter_mut().enumerate() { let dmax = (16..26).map(|d| cells[fi * NCH + d].adv).fold(0.0, f32::max);
        for i in 0..NCH { let k = fi * NCH + i; let r = &cells[k]; let mut g = Glyph { adv: r.adv, ..Default::default() };
            if let Some(b) = &r.bmp { let (bx, by) = at[k]; for j in 0..b.h { px[(by + j) * w + bx..][..b.w].copy_from_slice(&b.px[j * b.w..][..b.w]) } g.off = b.off; g.size = [b.w as f32 / r.em, b.h as f32 / r.em]; g.uv = [bx as f32 / w as f32, by as f32 / h as f32, (bx + b.w) as f32 / w as f32, (by + b.h) as f32 / h as f32] }
            if (16..26).contains(&i) { g.off[0] += (dmax - g.adv) * 0.5; g.adv = dmax } // tabular digits
            f.glyphs.push(g) } }
    (Font { faces, w: w as u32, h: h as u32, disp: Default::default() }, px)
}

/// Our own drawn alphabet, the same on every system.
pub(crate) fn drawn() -> (Font, Vec<u8>) { plain::build() }
const MAGIC: u32 = 0x5041_4C32;
/// Little-endian words: magic, w, h, glyphs per face; per face cap, xh, range, kerning, glyphs; then the R8 pixels.
pub fn encode(f: &Font, px: &[u8]) -> Vec<u8> {
    let mut o = vec![]; for v in [MAGIC, f.w, f.h, NCH as u32] { o.extend(v.to_le_bytes()) } let mut p = |v: f32| o.extend(v.to_le_bytes());
    for d in &f.faces { p(d.cap); p(d.xh); p(d.range); d.kern.iter().for_each(|&k| p(k)); for g in &d.glyphs { p(g.adv); g.off.iter().chain(&g.size).chain(&g.uv).for_each(|&v| p(v)) } }
    o.extend(px); o
}
/// None when the data is truncated or was made for another glyph set.
pub fn decode(b: &[u8]) -> Option<(Font, Vec<u8>)> {
    let mut at = 0usize; let mut word = || { let v = b.get(at..at + 4)?; at += 4; Some(u32::from_le_bytes(v.try_into().ok()?)) };
    if word()? != MAGIC { return None } let (w, h) = (word()?, word()?); if word()? as usize != NCH || w > 8192 || h > 8192 { return None } let mut f = || word().map(f32::from_bits).filter(|v| v.is_finite());
    let mut faces = vec![]; for _ in 0..FACE_COUNT { let (cap, xh, range) = (f()?, f()?, f()?); let kern = (0..95 * 95).map(|_| f()).collect::<Option<Vec<_>>>()?; let mut glyphs = vec![];
        for _ in 0..NCH { glyphs.push(Glyph { adv: f()?, off: [f()?, f()?], size: [f()?, f()?], uv: [f()?, f()?, f()?, f()?] }) } faces.push(FaceData { glyphs, kern, cap, xh, range, name: "atlas file".into() }) }
    let px = b.get(at..)?; (px.len() == (w * h) as usize).then(|| (Font { faces, w, h, disp: Default::default() }, px.to_vec()))
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Monospaced and empty.
    fn blank() -> (Font, Vec<u8>) { let f = || FaceData { glyphs: vec![Glyph { adv: 0.5, ..Default::default() }; NCH], kern: vec![0.0; 95 * 95], cap: 0.7, xh: 0.5, range: 0.25, name: "blank".into() }; (Font { faces: (0..FACE_COUNT).map(|_| f()).collect(), w: 1, h: 1, disp: Default::default() }, vec![0]) }
    #[test] fn atlas_file_round_trips() { let (f, px) = blank(); let b = encode(&f, &px); let (g, q) = decode(&b).expect("decodes"); assert_eq!((g.w, g.h, q), (1, 1, px)); assert_eq!(g.faces[2].glyphs[5].adv, 0.5); assert!(decode(&b[..b.len() - 1]).is_none()); assert!(decode(&[]).is_none()) }
    #[test] fn digits_are_tabular_and_text_has_width() { let (f, _) = build(); for d in &f.faces { let a = d.glyphs[16].adv; assert!(d.glyphs[16..26].iter().all(|g| (g.adv - a).abs() < 1e-5)) } assert!(f.width(Face::Ui, "Settings", 0.0) > 1.0); assert_eq!(f.width(Face::Ui, "", 0.0), 0.0) }
}
