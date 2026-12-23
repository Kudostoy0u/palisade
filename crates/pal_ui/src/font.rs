//! Glyph metrics, kerning and layout for the SDF atlas. The atlas itself comes from CoreText on macOS (`font_mac.rs`); other hosts
//! (the Linux build box) read the copy saved by `cargo run -p pal_ui --example export_font`, which is a development aid and is never shipped.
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
pub struct Font { pub faces: Vec<FaceData>, pub w: u32, pub h: u32 }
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


#[cfg(target_os = "macos")]
pub fn build() -> (Font, Vec<u8>) { crate::font_mac::build() }
#[cfg(not(target_os = "macos"))]
pub fn build() -> (Font, Vec<u8>) {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/font_atlas.bin");
    std::fs::read(p).ok().and_then(|b| decode(&b)).unwrap_or_else(|| { eprintln!("pal_ui: {p} missing or stale, text will be blank"); blank() })
}
/// Monospaced, invisible stand-in: layout still works, nothing is drawn.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn blank() -> (Font, Vec<u8>) { let f = || FaceData { glyphs: vec![Glyph { adv: 0.5, ..Default::default() }; NCH], kern: vec![0.0; 95 * 95], cap: 0.7, xh: 0.5, range: 0.25, name: "blank".into() }; (Font { faces: (0..FACE_COUNT).map(|_| f()).collect(), w: 1, h: 1 }, vec![0]) }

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
    let px = b.get(at..)?; (px.len() == (w * h) as usize).then(|| (Font { faces, w, h }, px.to_vec()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn atlas_file_round_trips() { let (f, px) = blank(); let b = encode(&f, &px); let (g, q) = decode(&b).expect("decodes"); assert_eq!((g.w, g.h, q), (1, 1, px)); assert_eq!(g.faces[2].glyphs[5].adv, 0.5); assert!(decode(&b[..b.len() - 1]).is_none()); assert!(decode(&[]).is_none()) }
    #[test] fn digits_are_tabular_and_text_has_width() { let (f, _) = build(); for d in &f.faces { let a = d.glyphs[16].adv; assert!(d.glyphs[16..26].iter().all(|g| (g.adv - a).abs() < 1e-5)) } assert!(f.width(Face::Ui, "Settings", 0.0) > 1.0); assert_eq!(f.width(Face::Ui, "", 0.0), 0.0) }
}
