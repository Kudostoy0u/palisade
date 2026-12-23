//! macOS only: system-font outlines through a tiny hand-written CoreText FFI, rasterised to the SDF atlas.
use crate::font::*;
use rayon::prelude::*;
use std::ffi::c_void;

type Ref = *const c_void;
#[repr(C)] #[derive(Clone, Copy, Default)] struct Pt { x: f64, y: f64 }
#[repr(C)] struct PathEl { kind: i32, pts: *const Pt }
#[repr(C)] #[derive(Clone, Copy)] struct Range { loc: isize, len: isize }
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFStringCreateWithBytes(a: Ref, b: *const u8, n: isize, enc: u32, ext: u8) -> Ref;
    fn CFStringGetCString(s: Ref, b: *mut u8, n: isize, enc: u32) -> u8;
    fn CFRelease(r: Ref);
    fn CFNumberCreate(a: Ref, ty: isize, v: *const c_void) -> Ref;
    fn CFDictionaryCreate(a: Ref, k: *const Ref, v: *const Ref, n: isize, kc: *const c_void, vc: *const c_void) -> Ref;
    fn CFAttributedStringCreate(a: Ref, s: Ref, d: Ref) -> Ref;
    fn CFArrayGetCount(a: Ref) -> isize;
    fn CFArrayGetValueAtIndex(a: Ref, i: isize) -> Ref;
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" { fn CGPathApply(p: Ref, info: *mut c_void, f: extern "C" fn(*mut c_void, *const PathEl)); }
#[link(name = "CoreText", kind = "framework")]
extern "C" {
    fn CTFontCreateWithName(n: Ref, size: f64, m: *const c_void) -> Ref;
    fn CTFontCopyPostScriptName(f: Ref) -> Ref;
    fn CTFontGetGlyphsForCharacters(f: Ref, c: *const u16, g: *mut u16, n: isize) -> u8;
    fn CTFontGetAdvancesForGlyphs(f: Ref, o: u32, g: *const u16, a: *mut Pt, n: isize) -> f64;
    fn CTFontCreatePathForGlyph(f: Ref, g: u16, m: *const c_void) -> Ref;
    fn CTFontGetCapHeight(f: Ref) -> f64;
    fn CTFontGetXHeight(f: Ref) -> f64;
    fn CTLineCreateWithAttributedString(s: Ref) -> Ref;
    fn CTLineGetGlyphRuns(l: Ref) -> Ref;
    fn CTRunGetGlyphCount(r: Ref) -> isize;
    fn CTRunGetAdvances(r: Ref, range: Range, a: *mut Pt);
    static kCTFontAttributeName: Ref;
    static kCTLigatureAttributeName: Ref;
}
const UTF8: u32 = 0x0800_0100;
fn cfstr(s: &str) -> Ref { unsafe { CFStringCreateWithBytes(std::ptr::null(), s.as_ptr(), s.len() as isize, UTF8, 0) } }

const FACES: [(&[&str], f32, f32); 3] = [
    (&["DINCondensed-Bold", "AvenirNextCondensed-Bold", "HelveticaNeue-CondensedBold"], 92.0, 11.0),
    (&["DINCondensed-Bold", "AvenirNextCondensed-Bold", "HelveticaNeue-CondensedBold"], 56.0, 9.0),
    (&["DINAlternate-Bold", "AvenirNext-DemiBold", "HelveticaNeue-Medium"], 50.0, 8.0),
];
/// em size and spread of the sign face (it is used very large)
const SIGN: (f32, f32) = (132.0, 14.0);

#[derive(Default)] struct Flat { segs: Vec<[f32; 4]>, cur: Pt, start: Pt }
impl Flat { fn to(&mut self, p: Pt) { self.segs.push([self.cur.x as f32, self.cur.y as f32, p.x as f32, p.y as f32]); self.cur = p } }
extern "C" fn walk(info: *mut c_void, e: *const PathEl) {
    // SAFETY: CGPathApply hands back our own `Flat` pointer and a valid element with the documented number of points.
    let (f, e) = unsafe { (&mut *(info as *mut Flat), &*e) }; let p = |i: usize| unsafe { *e.pts.add(i) };
    match e.kind {
        0 => { f.cur = p(0); f.start = p(0) }
        1 => f.to(p(0)),
        2 => { let (a, b, c) = (f.cur, p(0), p(1)); for i in 1..=8 { let t = i as f64 / 8.0; let u = 1.0 - t; f.to(Pt { x: u * u * a.x + 2. * u * t * b.x + t * t * c.x, y: u * u * a.y + 2. * u * t * b.y + t * t * c.y }) } }
        3 => { let (a, b, c, d) = (f.cur, p(0), p(1), p(2)); for i in 1..=10 { let t = i as f64 / 10.0; let u = 1.0 - t; let (k0, k1, k2, k3) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t); f.to(Pt { x: k0 * a.x + k1 * b.x + k2 * c.x + k3 * d.x, y: k0 * a.y + k1 * b.y + k2 * c.y + k3 * d.y }) } }
        _ => { let s = f.start; if (s.x - f.cur.x).abs() + (s.y - f.cur.y).abs() > 1e-6 { f.to(s) } }
    }
}

struct Raw { adv: f32, segs: Vec<[f32; 4]>, em: f32, spread: f32 }
struct Bmp { w: usize, h: usize, off: [f32; 2], px: Vec<u8> }

fn sdf(r: &Raw) -> Option<Bmp> {
    if r.segs.is_empty() { return None }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for s in &r.segs { x0 = x0.min(s[0]).min(s[2]); x1 = x1.max(s[0]).max(s[2]); y0 = y0.min(s[1]).min(s[3]); y1 = y1.max(s[1]).max(s[3]) }
    let pad = r.spread + 1.0; let (ox, oy) = ((x0 - pad).floor(), (y0 - pad).floor()); let (w, h) = (((x1 + pad).ceil() - ox) as usize, ((y1 + pad).ceil() - oy) as usize);
    let mut px = vec![0u8; w * h];
    for j in 0..h { let y = oy + (h - 1 - j) as f32 + 0.5; for i in 0..w { let x = ox + i as f32 + 0.5; let (mut d2, mut wind) = (f32::MAX, 0i32);
        for s in &r.segs { let (ax, ay, bx, by) = (s[0], s[1], s[2], s[3]); let (dx, dy) = (bx - ax, by - ay); let (qx, qy) = (x - ax, y - ay);
            let t = ((qx * dx + qy * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0); let (ex, ey) = (qx - dx * t, qy - dy * t); d2 = d2.min(ex * ex + ey * ey);
            if (ay <= y) != (by <= y) { let c = dx * qy - qx * dy; if by > ay { if c > 0.0 { wind += 1 } } else if c < 0.0 { wind -= 1 } } }
        // the test above counts crossings to one side; non-zero = inside
        let d = d2.sqrt() * if wind != 0 { 1.0 } else { -1.0 }; px[j * w + i] = ((0.5 + d / (2.0 * r.spread)) * 255.0 + 0.5).clamp(0.0, 255.0) as u8; } }
    Some(Bmp { w, h, off: [ox / r.em, -(oy + h as f32) / r.em], px })
}

pub fn build() -> (Font, Vec<u8>) {
    let mut faces = vec![]; let mut raws: Vec<Raw> = vec![];
    for (names, em, spread) in FACES {
        // SAFETY: plain CoreText calls on objects created and released here; buffers are sized to the counts passed.
        unsafe {
            let mut font: Ref = std::ptr::null(); let mut got = String::new();
            for n in names { let s = cfstr(n); let f = CTFontCreateWithName(s, em as f64, std::ptr::null()); CFRelease(s); let ps = CTFontCopyPostScriptName(f); let mut b = [0u8; 128]; CFStringGetCString(ps, b.as_mut_ptr(), 128, UTF8); CFRelease(ps);
                got = String::from_utf8_lossy(&b[..b.iter().position(|&x| x == 0).unwrap_or(0)]).into_owned(); if !font.is_null() { CFRelease(font) } font = f; if got == *n { break } }
            let chars: Vec<u16> = (32u16..127).chain(EXTRA.iter().map(|&c| c as u16)).collect(); let mut gl = vec![0u16; NCH]; CTFontGetGlyphsForCharacters(font, chars.as_ptr(), gl.as_mut_ptr(), NCH as isize);
            let mut adv = vec![Pt::default(); NCH]; CTFontGetAdvancesForGlyphs(font, 0, gl.as_ptr(), adv.as_mut_ptr(), NCH as isize);
            for i in 0..NCH { let mut fl = Flat::default(); if gl[i] != 0 { let p = CTFontCreatePathForGlyph(font, gl[i], std::ptr::null()); if !p.is_null() { CGPathApply(p, &mut fl as *mut _ as *mut c_void, walk); CFRelease(p) } } raws.push(Raw { adv: adv[i].x as f32 / em, segs: fl.segs, em, spread }) }
            // kerning: typeset "aAaBaC..." once per first letter and compare advances with the unkerned ones
            let mut kern = vec![0f32; 95 * 95]; let zero = 0i32; let num = CFNumberCreate(std::ptr::null(), 3, &zero as *const i32 as *const c_void);
            let keys = [kCTFontAttributeName, kCTLigatureAttributeName]; let vals = [font, num]; let dict = CFDictionaryCreate(std::ptr::null(), keys.as_ptr(), vals.as_ptr(), 2, &kCFTypeDictionaryKeyCallBacks as *const _ as *const c_void, &kCFTypeDictionaryValueCallBacks as *const _ as *const c_void);
            for a in 0..95usize { if (16..26).contains(&a) { continue } let mut s = String::new(); for b in 0..95u8 { s.push((a as u8 + 32) as char); s.push((b + 32) as char) }
                let cs = cfstr(&s); let at = CFAttributedStringCreate(std::ptr::null(), cs, dict); let line = CTLineCreateWithAttributedString(at); let runs = CTLineGetGlyphRuns(line); let mut all: Vec<Pt> = vec![];
                for r in 0..CFArrayGetCount(runs) { let run = CFArrayGetValueAtIndex(runs, r); let n = CTRunGetGlyphCount(run); let mut v = vec![Pt::default(); n as usize]; CTRunGetAdvances(run, Range { loc: 0, len: 0 }, v.as_mut_ptr()); all.extend(v) }
                if all.len() == 190 { for b in 0..95usize { if (16..26).contains(&b) { continue } let k = (all[b * 2].x - adv[a].x) as f32 / em; if k.abs() < 0.25 { kern[a * 95 + b] = k } } }
                CFRelease(line); CFRelease(at); CFRelease(cs) }
            faces.push(FaceData { glyphs: vec![], kern, cap: CTFontGetCapHeight(font) as f32 / em, xh: CTFontGetXHeight(font) as f32 / em, range: 2.0 * spread / em, name: got }); CFRelease(dict); CFRelease(num); CFRelease(font);
        }
    }
    let mut bmps: Vec<Option<Bmp>> = raws.par_iter().map(sdf).collect();
    { let (em, spread) = SIGN; let cs: Vec<char> = (32u8..127).map(|c| c as char).chain(EXTRA.iter().copied()).collect(); let out: Vec<_> = cs.par_iter().map(|&c| crate::sign::raster(if c.is_ascii_lowercase() { ' ' } else { c }, em, spread)).collect();
        for (adv, g) in out { raws.push(Raw { adv, segs: vec![], em, spread }); bmps.push(g.map(|(w, h, off, px)| Bmp { w, h, off, px })) }
        faces.push(FaceData { glyphs: vec![], kern: vec![0.0; 95 * 95], cap: crate::sign::CAP, xh: crate::sign::CAP, range: 2.0 * spread / em, name: "Shoals Sign".into() }) }
    // shelf packing, tallest first
    let w = 1024usize; let mut order: Vec<usize> = (0..bmps.len()).filter(|&i| bmps[i].is_some()).collect(); order.sort_by_key(|&i| std::cmp::Reverse(bmps[i].as_ref().map_or(0, |b| b.h)));
    let (mut x, mut y, mut row) = (1usize, 1usize, 0usize); let mut at = vec![(0usize, 0usize); bmps.len()];
    for &i in &order { if let Some(b) = &bmps[i] { if x + b.w + 1 > w { x = 1; y += row + 1; row = 0 } at[i] = (x, y); x += b.w + 1; row = row.max(b.h) } }
    let h = (y + row + 1).next_multiple_of(64); let mut px = vec![0u8; w * h];
    for (fi, f) in faces.iter_mut().enumerate() { let dmax = (16..26).map(|d| raws[fi * NCH + d].adv).fold(0.0, f32::max);
        for i in 0..NCH { let k = fi * NCH + i; let r = &raws[k]; let mut g = Glyph { adv: r.adv, ..Default::default() };
            if let Some(b) = &bmps[k] { let (bx, by) = at[k]; for j in 0..b.h { px[(by + j) * w + bx..][..b.w].copy_from_slice(&b.px[j * b.w..][..b.w]) } g.off = b.off; g.size = [b.w as f32 / r.em, b.h as f32 / r.em]; g.uv = [bx as f32 / w as f32, by as f32 / h as f32, (bx + b.w) as f32 / w as f32, (by + b.h) as f32 / h as f32] }
            if (16..26).contains(&i) { g.off[0] += (dmax - g.adv) * 0.5; g.adv = dmax } // tabular digits
            f.glyphs.push(g) } }
    (Font { faces, w: w as u32, h: h as u32 }, px)
}
