//! Painter: design-unit primitives -> UiVertex triangles. One design unit = `u` pixels (1 pt on a 1280x832 pt display).
use crate::{font::{Face, Font}, icons::{Icon, IconSheet}};
use pal_core::{scene::*, *};

pub type Col = [u8; 4];
pub const fn hex(c: u32) -> Col { [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255] }
#[inline] pub fn fade(c: Col, a: f32) -> Col { [c[0], c[1], c[2], (c[3] as f32 * a.clamp(0.0, 1.0) + 0.5) as u8] }
pub fn mix(a: Col, b: Col, t: f32) -> Col { let t = t.clamp(0.0, 1.0); std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t + 0.5) as u8) }
/// Palette (docs/ART_BIBLE.md section 9)
pub mod pal {
    use super::{hex, Col};
    pub const TEXT: Col = hex(0xF7F0E1); pub const DIM: Col = [0xF7, 0xF0, 0xE1, 182]; pub const FAINT: Col = [0xF7, 0xF0, 0xE1, 112];
    /// panel ink, and the deeper ink used for shadows and dark edges
    pub const INK: Col = hex(0x131C33); pub const DEEP: Col = hex(0x0A1020); pub const NAVY: Col = hex(0x1B2745); pub const NAVY2: Col = hex(0x243358); pub const LINE: Col = hex(0x3A5378);
    pub const CORAL: Col = hex(0xFF6B4A); pub const CORAL_D: Col = hex(0xD94E30); pub const AMBER: Col = hex(0xFFB547); pub const HEALTH: Col = hex(0x9BD36A); pub const HEALTH_D: Col = hex(0x6FAE45);
    pub const SHIELD: Col = hex(0x58D6E8); pub const SHIELD_D: Col = hex(0x2FA6BE); pub const AQUA: Col = hex(0x6FE0D2); pub const CHALK: Col = hex(0xFBFAF4); pub const WHITE: Col = hex(0xFFFFFF); pub const SEA: Col = hex(0x0D476F);
}
/// The three text sizes of the HUD: numerals, labels, captions.
pub const NUM: f32 = 34.0; pub const LAB: f32 = 19.0; pub const CAP: f32 = 12.5;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const fn r(x: f32, y: f32, w: f32, h: f32) -> R { R { x, y, w, h } }
impl R {
    pub fn r(&self) -> f32 { self.x + self.w } pub fn b(&self) -> f32 { self.y + self.h } pub fn cx(&self) -> f32 { self.x + self.w * 0.5 } pub fn cy(&self) -> f32 { self.y + self.h * 0.5 } pub fn c(&self) -> Vec2 { vec2(self.cx(), self.cy()) }
    pub fn grow(&self, d: f32) -> R { r(self.x - d, self.y - d, self.w + 2. * d, self.h + 2. * d) }
    pub fn has(&self, p: Vec2) -> bool { p.x >= self.x && p.x < self.r() && p.y >= self.y && p.y < self.b() }
    pub fn mv(&self, dx: f32, dy: f32) -> R { r(self.x + dx, self.y + dy, self.w, self.h) }
    pub fn scale(&self, k: f32) -> R { let c = self.c(); r(c.x - self.w * k * 0.5, c.y - self.h * k * 0.5, self.w * k, self.h * k) }
}
/// Which corner is clipped.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Cut { Tl, Tr, Bl, Br }
#[derive(Clone, Copy)]
pub struct Bx { pub rad: f32, pub border: f32, pub soft: f32, pub cut: f32, pub corner: Cut, pub skew: f32, pub top: Col, pub bot: Col, pub horiz: bool }
impl Bx {/// neutral base for struct update
    pub const S: Bx = Bx { rad: 0.0, border: 0.0, soft: 0.0, cut: 0.0, corner: Cut::Tr, skew: 0.0, top: pal::WHITE, bot: pal::WHITE, horiz: false }; }
/// Text style. size = em in design units.
#[derive(Clone, Copy)]
pub struct T { pub face: Face, pub size: f32, pub col: Col, pub ax: f32, pub track: f32, pub ow: f32, pub os: f32, pub oc: Col, pub al: f32, /// how far the shadow draws back at the top of the letters, 0..1 of its reach: light falls from above, so it lies below them and is no ring
    pub dr: f32, /// strength of the soft ink shadow one unit below the text
    pub sh: f32 }
impl T {
    const fn new(face: Face, size: f32) -> T { T { face, size, col: pal::TEXT, ax: 0.0, track: 0.0, ow: 0.0, os: 0.0, oc: pal::DEEP, al: 1.0, sh: 0.0, dr: 0.0 } }
    pub const fn disp(size: f32) -> T { let mut t = T::new(Face::Display, size); t.track = 0.0; t } pub const fn label(size: f32) -> T { let mut t = T::new(Face::Label, size); t.track = 0.012; t } pub const fn ui(size: f32) -> T { T::new(Face::Ui, size) }
    pub fn col(mut self, c: Col) -> T { self.col = c; self } pub fn a(mut self, a: f32) -> T { self.al *= a.clamp(0.0, 1.0); self } pub fn mid(mut self) -> T { self.ax = 0.5; self } pub fn right(mut self) -> T { self.ax = 1.0; self } pub fn track(mut self, t: f32) -> T { self.track = t; self }
    /// our sign capitals: titles and place names, two words at most
    pub const fn sign(size: f32) -> T { let mut t = T::new(Face::Sign, size); t.track = 0.0; t }
    /// text drawn straight over the world: a soft ink shadow, never an outline
    pub fn world(mut self) -> T { self.sh = 0.95; self }
    pub fn shade(mut self, a: f32) -> T { self.sh = a; self }
    pub fn halo(mut self, c: Col, w: f32, s: f32) -> T { self.oc = c; self.ow = w; self.os = s; self }
}

/// The longer side of an item's visible outline in a tile, in tile sides: at least 14 % stays free on every side, also in the slot in hand.
pub const ITEM_SIDE: f32 = 0.72;
/// Where the visible part of a portrait lies in its cell, in cell sizes: offset of its middle, its longer side, and how much of its box it covers.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Fit { pub mid: Vec2, pub side: f32, pub full: f32 }
/// Until the sheet has been measured: no portrait is painted larger than this.
const UNKNOWN: Fit = Fit { mid: Vec2::ZERO, side: 1.0, full: 0.4 };
static FITS: std::sync::OnceLock<Vec<Fit>> = std::sync::OnceLock::new();
/// Read the outlines from the item sheet, once, when the app has loaded it. Without this call every item gets the same careful size.
pub fn measure_items(px: &[[u8; 4]], w: u32) { let _ = FITS.set(ItemKind::ALL.iter().map(|k| measure(px, w, item_atlas::portrait(*k)).unwrap_or(UNKNOWN)).collect()); }
/// Only what is more than half opaque counts, so soft shadows may lie in the margin.
fn measure(px: &[[u8; 4]], w: u32, c: item_atlas::Cell) -> Option<Fit> {
    let (mut lo, mut hi, mut n) = ([u32::MAX; 2], [0u32; 2], 0u32); for y in 0..c[3] { let at = ((c[1] + y) * w + c[0]) as usize; let row = px.get(at..at + c[2] as usize)?; for (x, _) in row.iter().enumerate().filter(|p| p.1[3] > 127) { let p = [x as u32, y]; for i in 0..2 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i] + 1) } n += 1 } }
    if n < 64 { return None } let s = c[2] as f32; let (a, b) = (Vec2::from(lo.map(|v| v as f32)) / s, Vec2::from(hi.map(|v| v as f32)) / s); let d = b - a; Some(Fit { mid: (a + b) * 0.5 - 0.5, side: d.x.max(d.y), full: n as f32 / (s * s * d.x * d.y) })
}
/// The size of the whole cell and the middle of the outline for a tile of side 1. Solid shapes look larger than thin ones and stay a little smaller.
fn fitted(f: Fit) -> (f32, Vec2) { let s = ITEM_SIDE * (1.0 - 0.12 * ((f.full - 0.42) / 0.30).clamp(0.0, 1.0)) / f.side; (s, f.mid * s) }
#[cfg(test)]
mod fit_tests {
    use super::*;
    #[test] fn an_item_keeps_its_margin_wherever_it_lies_in_its_cell() {
        let c = [8, 8, 100, 100]; let mut px = vec![[0u8; 4]; 128 * 128]; for y in 20..40 { for x in 10..100 { px[y * 128 + x] = [255; 4] } } for p in px.iter_mut().skip(110 * 128) { *p = [0, 0, 0, 90] }
        let f = measure(&px, 128, c).unwrap(); assert!((f.side - 0.90).abs() < 1e-5 && f.full > 0.99 && f.mid.distance(vec2(-0.03, -0.28)) < 1e-5, "{f:?}"); let (s, m) = fitted(f); let half = f.side * s * 0.5; assert!(half <= ITEM_SIDE * 0.5 + 1e-5); assert!((f.mid * s - m).length() < 1e-6);
        assert_eq!(measure(&vec![[0; 4]; 128 * 128], 128, c), None); assert_eq!(measure(&px, 128, [100, 100, 100, 100]), None, "a cell outside the sheet"); assert!(UNKNOWN.side * fitted(UNKNOWN).0 <= ITEM_SIDE + 1e-5);
    }
}

pub struct Painter<'a> { pub out: &'a mut UiDrawList, pub font: &'a Font, pub sheet: &'a IconSheet, pub u: f32, scissor: Option<[f32; 4]>, clip: Vec<Vec3>, scratch: Vec<UiVertex> , /// global opacity multiplier
    pub alpha: f32, /// see `Ui::new_items`
    pub sheet2: bool }
const BIG: f32 = 1.0e5;
fn vert(p: Vec2, uv: [f32; 2], c: Col, mode: u32, rect: [f32; 4], extra: [f32; 4]) -> UiVertex { UiVertex { pos: [p.x, p.y], uv, color: c, mode, rect, extra } }
fn lerpv(a: &UiVertex, b: &UiVertex, t: f32) -> UiVertex { let l = |x: f32, y: f32| x + (y - x) * t; UiVertex { pos: std::array::from_fn(|i| l(a.pos[i], b.pos[i])), uv: std::array::from_fn(|i| l(a.uv[i], b.uv[i])), color: mix(a.color, b.color, t), mode: a.mode, rect: std::array::from_fn(|i| l(a.rect[i], b.rect[i])), extra: a.extra } }

impl<'a> Painter<'a> {
    pub fn new(out: &'a mut UiDrawList, font: &'a Font, sheet: &'a IconSheet, u: f32) -> Self { Painter { out, font, sheet, u, scissor: None, clip: vec![], scratch: vec![], alpha: 1.0, sheet2: false } }
    fn begin(&mut self, tex: UiTex) {
        if let Some(c) = self.out.cmds.last_mut() { if c.scissor == self.scissor && (tex == UiTex::None || c.tex == tex || c.tex == UiTex::None) { if tex != UiTex::None { c.tex = tex } return } }
        self.out.cmds.push(UiCmd { tex, first: self.out.verts.len() as u32, count: 0, scissor: self.scissor });
    }
    fn tri(&mut self, a: UiVertex, b: UiVertex, c: UiVertex) {
        if self.clip.is_empty() { self.out.verts.extend_from_slice(&[a, b, c]); if let Some(k) = self.out.cmds.last_mut() { k.count += 3 } return }
        let inside = |v: &UiVertex, p: &Vec3| p.x * v.pos[0] + p.y * v.pos[1] + p.z >= 0.0; let mut full = true;
        for p in &self.clip { let n = inside(&a, p) as u8 + inside(&b, p) as u8 + inside(&c, p) as u8; if n == 0 { return } if n < 3 { full = false } }
        if full { self.out.verts.extend_from_slice(&[a, b, c]); if let Some(k) = self.out.cmds.last_mut() { k.count += 3 } return }
        let mut poly = std::mem::take(&mut self.scratch); poly.clear(); poly.extend_from_slice(&[a, b, c]); let mut nx: Vec<UiVertex> = Vec::with_capacity(12);
        for p in &self.clip { nx.clear(); let n = poly.len(); for i in 0..n { let (s, e) = (&poly[i], &poly[(i + 1) % n]); let d = |v: &UiVertex| p.x * v.pos[0] + p.y * v.pos[1] + p.z; let (ds, de) = (d(s), d(e)); if ds >= 0.0 { nx.push(*s) } if (ds >= 0.0) != (de >= 0.0) { /* always from the inside vertex: triangles sharing this edge get bit-identical points, so no crack */ nx.push(if ds >= 0.0 { lerpv(s, e, ds / (ds - de)) } else { lerpv(e, s, de / (de - ds)) }) } } std::mem::swap(&mut poly, &mut nx); if poly.len() < 3 { break } }
        for i in 1..poly.len().saturating_sub(1) { self.out.verts.extend_from_slice(&[poly[0], poly[i], poly[i + 1]]); if let Some(k) = self.out.cmds.last_mut() { k.count += 3 } }
        self.scratch = poly;
    }
    fn quad(&mut self, v: [UiVertex; 4]) { self.tri(v[0], v[1], v[2]); self.tri(v[0], v[2], v[3]) }
    #[inline] fn c(&self, c: Col) -> Col { if self.alpha >= 1.0 { c } else { fade(c, self.alpha) } }
    #[inline] fn snap(&self, v: f32) -> f32 { (v * self.u).round() }
    pub fn quads(&self) -> usize { self.out.verts.len() / 6 }

    // ---- clipping
    pub fn set_scissor(&mut self, a: Option<R>) { self.scissor = a.map(|a| { let (x, y) = ((a.x * self.u).floor().max(0.0), (a.y * self.u).floor().max(0.0)); [x, y, (a.r() * self.u).ceil() - x, (a.b() * self.u).ceil() - y] }) }
    /// Geometric clip against a rounded rectangle with one clipped corner.
    pub fn set_clip(&mut self, a: Option<(R, f32, f32, Cut)>) {
        self.clip.clear(); let Some((q, rad, cut, corner)) = a else { return }; let u = self.u; let mut pts: Vec<Vec2> = vec![];
        for (i, (c, k)) in [(vec2(q.x, q.y), Cut::Tl), (vec2(q.r(), q.y), Cut::Tr), (vec2(q.r(), q.b()), Cut::Br), (vec2(q.x, q.b()), Cut::Bl)].into_iter().enumerate() {
            let (din, dout) = [(vec2(0., 1.), vec2(1., 0.)), (vec2(-1., 0.), vec2(0., 1.)), (vec2(0., -1.), vec2(-1., 0.)), (vec2(1., 0.), vec2(0., -1.))][i];
            if k == corner && cut > 0.0 { pts.push(c + din * cut); pts.push(c + dout * cut) } else { let o = c + (din + dout) * rad; for s in 0..=4 { let t = s as f32 / 4.0 * std::f32::consts::FRAC_PI_2; pts.push(o - dout * rad * t.cos() - din * rad * t.sin()) } } }
        for i in 0..pts.len() { let (a, b) = (pts[i] * u, pts[(i + 1) % pts.len()] * u); let d = b - a; if d.length() < 0.01 { continue } let n = vec2(-d.y, d.x).normalize(); self.clip.push(vec3(n.x, n.y, -n.dot(a))) }
    }
    // ---- shapes
    pub fn shape(&mut self, q: R, s: Bx) {
        self.begin(UiTex::None); let u = self.u; let (x0, y0, x1, y1) = (self.snap(q.x), self.snap(q.y), self.snap(q.r()), self.snap(q.b())); if x1 <= x0 || y1 <= y0 { return }
        let h = vec2(x1 - x0, y1 - y0) * 0.5; let c = vec2(x0 + x1, y0 + y1) * 0.5; let soft = (s.soft * u).max(1.0); let m = soft * 0.5 + 1.0; let e = h + m; let (fx, fy) = match s.corner { Cut::Tr => (1., 1.), Cut::Tl => (-1., 1.), Cut::Br => (1., -1.), Cut::Bl => (-1., -1.) };
        let ex = [(s.rad * u).min(h.x).min(h.y), if s.border > 0.0 { (s.border * u).max(1.0).round() } else { 0.0 }, soft, s.cut * u]; let (ct, cb) = (self.c(s.top), self.c(s.bot));
        self.quad([(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(sx, sy): (f32, f32)| { let l = vec2(sx * e.x, sy * e.y); let t = if s.horiz { sx } else { sy }; vert(c + l + vec2(-l.y * s.skew, 0.0), [0.; 2], if t < 0.0 { ct } else { cb }, 0, [l.x * fx, l.y * fy, h.x, h.y], ex) }));
    }
    pub fn rect(&mut self, q: R, rad: f32, c: Col) { self.shape(q, Bx { rad, top: c, bot: c, ..Bx::S }) }
    pub fn vgrad(&mut self, q: R, a: Col, b: Col) { self.shape(q, Bx { top: a, bot: b, ..Bx::S }) }
    pub fn hgrad(&mut self, q: R, a: Col, b: Col) { self.shape(q, Bx { top: a, bot: b, horiz: true, ..Bx::S }) }
    pub fn border(&mut self, q: R, rad: f32, w: f32, c: Col) { self.shape(q, Bx { rad, border: w, top: c, bot: c, ..Bx::S }) }
    pub fn shadow(&mut self, q: R, soft: f32, a: f32) { self.shadow_cut(q, soft, a, 0.0, Cut::Tr) }
    pub fn shadow_cut(&mut self, q: R, soft: f32, a: f32, cut: f32, corner: Cut) { self.shape(q.mv(0.0, soft * 0.22), Bx { rad: 6.0, soft, cut: if cut > 0.0 { cut + 3.0 } else { 0.0 }, corner, top: fade(pal::DEEP, a), bot: fade(pal::DEEP, a), ..Bx::S }) }
    /// The house panel: flat ink, one clipped corner whose edge catches the light, a hairline and a soft shadow.
    pub fn panel(&mut self, q: R, cut: f32, corner: Cut, a: f32) {
        // one flat ink sheet with a soft shadow; the clipped corner is drawn by the shape alone
        self.shadow_cut(q, 12.0, 0.22 * a, cut, corner); let k = fade(hex(0x18233F), (0.80 * a).min(0.94)); self.shape(q, Bx { cut, corner, top: k, bot: k, ..Bx::S });
    }
    /// Enamel chip: navy, teal when `on`, coral when `warn`; lit top edge, darker foot, one clipped corner.
    pub fn chip(&mut self, q: R, on: f32, warn: f32) {
        // one flat ink field: no outline, no gloss; it changes colour when it has something to say
        let c = mix(mix(fade(hex(0x18233F), 0.86), hex(0x23727C), on), hex(0xD94C30), warn); self.shape(q, Bx { cut: (q.h * 0.28).min(16.0), top: c, bot: c, ..Bx::S });
    }
    /// Light along the clipped corner.
    pub fn clip_edge(&mut self, q: R, cut: f32, corner: Cut, c: Col, w: f32) { if cut < 2.0 { return } let i = w * 0.36; let (a, b) = match corner { Cut::Tr => (vec2(q.r() - cut - i, q.y + i), vec2(q.r() - i, q.y + cut + i)), Cut::Tl => (vec2(q.x + cut + i, q.y + i), vec2(q.x + i, q.y + cut + i)), Cut::Br => (vec2(q.r() - i, q.b() - cut - i), vec2(q.r() - cut - i, q.b() - i)), Cut::Bl => (vec2(q.x + i, q.b() - cut - i), vec2(q.x + cut + i, q.b() - i)) }; self.line(a, b, w, c) }
    /// Ranging band: coral, cream and ink in the unequal 3:1:1 rhythm of a survey rod. `k` = how much of it is drawn.
    pub fn band(&mut self, q: R, vertical: bool, k: f32) {
        let k = k.clamp(0., 1.); for (a, b, c) in [(0.0, 0.6, pal::CORAL), (0.6, 0.8, pal::TEXT), (0.8, 1.0, pal::DEEP)] { let (a, b) = (a * k, b * k); if b - a < 1e-3 { continue } self.rect(if vertical { r(q.x, q.y + q.h * a, q.w, q.h * (b - a)) } else { r(q.x + q.w * a, q.y, q.w * (b - a), q.h) }, 0.0, c) }
    }
    /// Lot plate: coral enamel with a cream inner line and one clipped corner. Returns the width.
    pub fn plate(&mut self, x: f32, cy: f32, h: f32, ax: f32, s: &str) -> f32 {
        let t = T::label(h * 0.70).mid().col(pal::CHALK); let w = self.tw(t, s) + h * 0.72; let q = r(x - w * ax, cy - h * 0.5, w, h); let cut = h * 0.28; self.shape(q, Bx { rad: 1.0, cut, top: hex(0xF9684A), bot: hex(0xE85A3B), ..Bx::S }); self.shape(q.grow(-1.8), Bx { rad: 0.5, cut: cut * 0.92, border: 0.9, top: fade(pal::TEXT, 0.75), bot: fade(pal::TEXT, 0.75), ..Bx::S }); self.textc(t, q.cx(), q.cy(), s); w
    }
    /// Rarity without colour (docs/POLISH.md, "Slot row", 4): `n` upright stakes of one height, tops cut left and right in turn. Never under two pixels wide. Returns the width.
    pub fn stakes(&mut self, x: f32, bot: f32, n: usize, w: f32, gap: f32, h: f32, c: Col) -> f32 {
        let px = 1.0 / self.u.max(0.1); let w = w.max(2.0 * px); let step = w + gap.max(px); for i in 0..n { self.stake(x + i as f32 * step, bot, w, h, if i % 2 == 0 { w } else { -w }, c) } n as f32 * step - (step - w)
    }
    /// One stake: `cut` > 0 slopes the top down to the right, < 0 to the left (45 degrees at |cut| = w).
    pub fn stake(&mut self, x: f32, bot: f32, w: f32, h: f32, cut: f32, c: Col) { if h < 0.5 { return } let d = cut.abs().min(h); let (l, rr) = if cut > 0.0 { (0.0, d) } else { (d, 0.0) }; self.poly(&[vec2(x, bot), vec2(x, bot - h + l), vec2(x + w, bot - h + rr), vec2(x + w, bot)], c) }
    /// The Palisade mark, animated: heights 5:7:4:6, one rail at 40 %. `rise` per stake, `rail` 0..1; a felled stake lies against its neighbour.
    pub fn mark(&mut self, x: f32, bot: f32, h: f32, rise: [f32; 4], rail: f32, fell: Option<usize>, c: Col) {
        let w = h * 0.205; let g = h * 0.075; let rh = h * 0.085;
        for i in 0..4 { let sx = x + i as f32 * (w + g); let hh = h * [5.0, 7.0, 4.0, 6.0][i] / 7.0; let cut = if i % 2 == 0 { w } else { -w }; if fell == Some(i) { let k = rise[i]; let a = 0.62 * k; let o = vec2(sx, bot); let f = |p: Vec2| { let (s, cs) = a.sin_cos(); o + vec2(p.x * cs - p.y * s, p.x * s + p.y * cs) }; self.stake(sx, bot, w, hh * 0.24, w * 0.6, c); let up = hh * 0.30; self.poly(&[f(vec2(0.1 * w, -up)), f(vec2(0., -hh)), f(vec2(w, -hh - w * 0.4)), f(vec2(w, -up - w * 0.5))], c) } else { self.stake(sx, bot, w, hh * rise[i], cut, c) } }
        let full = 4.0 * w + 3.0 * g + 2.0 * w * 0.34; if rail > 0.01 { self.rect(r(x - w * 0.34, bot - h * 0.40 - rh * 0.5, full * rail, rh), 0.0, c) }
    }
    /// Width of [`Painter::mark`] for a height, without the rail ends.
    pub fn mark_w(h: f32) -> f32 { h * (0.205 * 4.0 + 0.075 * 3.0) }
    /// Coral hatching of a refused spot.
    pub fn hatch(&mut self, q: R, gap: f32, w: f32, c: Col) { let mut t = gap * 0.5; while t < q.w + q.h { let a = vec2(q.x + t.min(q.w), q.y + (t - q.w).max(0.0)); let b = vec2(q.x + (t - q.h).max(0.0), q.y + t.min(q.h)); self.line(a, b, w, c); t += gap } }
    pub fn circle(&mut self, c: Vec2, rad: f32, col: Col) { self.disc(c, rad, 0.0, 0.0, col) }
    pub fn disc(&mut self, c: Vec2, rad: f32, border: f32, soft: f32, col: Col) {
        self.begin(UiTex::None); let u = self.u; let h = rad * u; let c = c * u; let s = (soft * u).max(1.0); let e = h + s * 0.5 + 1.0; let col = self.c(col); let ex = [h, border * u, s, 0.0];
        self.quad([(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, y): (f32, f32)| { let l = vec2(x, y) * e; vert(c + l, [0.; 2], col, 0, [l.x, l.y, h, h], ex) }));
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, w: f32, c0: Col) { self.line2(a, b, w, c0, c0) }
    pub fn line2(&mut self, a: Vec2, b: Vec2, w: f32, c0: Col, c1: Col) {
        let u = self.u; let (a, b) = (a * u, b * u); let d = b - a; let len = d.length(); if len < 0.01 { return } self.begin(UiTex::None); let d = d / len; let n = vec2(-d.y, d.x); let (hx, hy) = (len * 0.5, (w * u * 0.5).max(0.5)); let (ex, ey) = (hx + 1.0, hy + 1.0); let c = (a + b) * 0.5; let (c0, c1) = (self.c(c0), self.c(c1));
        self.quad([(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, y): (f32, f32)| vert(c + d * x * ex + n * y * ey, [0.; 2], if x < 0. { c0 } else { c1 }, 0, [x * ex, y * ey, hx, hy], [0., 0., 1., 0.])));
    }
    /// Mitred open/closed strip with exact AA. `col(t)` with t in 0..1 along the point index. NaN points break the strip.
    pub fn strip(&mut self, p: &[Vec2], w: f32, closed: bool, col: impl Fn(f32) -> Col) {
        let n = p.len(); if n < 2 { return } self.begin(UiTex::None); let u = self.u; let hw = (w * u * 0.5).max(0.5); let e = hw + 1.0; let segs = if closed { n } else { n - 1 };
        let nor = |i: usize| -> Vec2 { let a = if i == 0 { if closed { p[n - 1] } else { p[0] } } else { p[i - 1] }; let b = if i + 1 == n { if closed { p[0] } else { p[i] } } else { p[i + 1] }; let (d0, d1) = ((p[i] - a).normalize_or_zero(), (b - p[i]).normalize_or_zero()); let d = (d0 + d1).normalize_or(d1); let q = if d1 == Vec2::ZERO { d0 } else { d1 }; let m = vec2(-d.y, d.x); m / m.dot(vec2(-q.y, q.x)).abs().max(0.5) };
        let mut prev = (p[0] * u, nor(0)); let mut c0 = self.c(col(0.0));
        for i in 0..segs { let j = (i + 1) % n; let nx = (p[j] * u, nor(j)); let c1 = self.c(col((i + 1) as f32 / segs as f32));
            if c0[3] > 0 || c1[3] > 0 { let rc = |y: f32| [0.0, y, BIG, hw]; let ex = [0., 0., 1., 0.];
                self.quad([vert(prev.0 - prev.1 * e, [0.; 2], c0, 0, rc(-e), ex), vert(nx.0 - nx.1 * e, [0.; 2], c1, 0, rc(-e), ex), vert(nx.0 + nx.1 * e, [0.; 2], c1, 0, rc(e), ex), vert(prev.0 + prev.1 * e, [0.; 2], c0, 0, rc(e), ex)]) }
            prev = nx; c0 = c1 }
    }
    /// Angles clockwise from screen-up, radians.
    pub fn arc(&mut self, c: Vec2, rad: f32, w: f32, a0: f32, a1: f32, n: usize, col: impl Fn(f32) -> Col) {
        let n = n.max(1); let full = (a1 - a0).abs() > std::f32::consts::TAU - 1e-3; let k = if full { n } else { n + 1 }; let pts: Vec<Vec2> = (0..k).map(|i| { let a = a0 + (a1 - a0) * i as f32 / n as f32; c + vec2(a.sin(), -a.cos()) * rad }).collect(); self.strip(&pts, w, full, col)
    }
    /// Filled convex polygon with 1 px feather (any winding).
    pub fn poly(&mut self, p: &[Vec2], col: Col) { self.poly_c(p, |_| col) }
    pub fn poly_c(&mut self, p: &[Vec2], col: impl Fn(usize) -> Col) {
        let n = p.len(); if n < 3 { return } self.begin(UiTex::None); let u = self.u; let c = p.iter().fold(Vec2::ZERO, |a, b| a + *b) / n as f32 * u; let area: f32 = (0..n).map(|i| p[i].perp_dot(p[(i + 1) % n])).sum(); let sg = if area > 0. { 1. } else { -1. };
        let off = |i: usize, d: f32| { let (a, b, e) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]); let (d0, d1) = ((b - a).normalize_or_zero(), (e - b).normalize_or_zero()); let (n0, n1) = (vec2(d0.y, -d0.x) * sg, vec2(d1.y, -d1.x) * sg); let m = (n0 + n1).normalize_or(n1); b * u + m * (d / m.dot(n1).max(0.35)) };
        let rc = [0., 0., BIG, BIG]; let ex = [0., 0., 1., 0.]; let v = |q: Vec2, c: Col| vert(q, [0.; 2], c, 0, rc, ex); let mc = self.c(col(0));
        for i in 0..n { let j = (i + 1) % n; let (ci, cj) = (self.c(col(i)), self.c(col(j))); let (a, b, ao, bo) = (off(i, -0.5), off(j, -0.5), off(i, 0.5), off(j, 0.5)); self.tri(v(c, mc), v(a, ci), v(b, cj)); self.quad([v(a, ci), v(ao, fade(ci, 0.)), v(bo, fade(cj, 0.)), v(b, cj)]) }
    }
    /// Screen-edge vignette with an eased falloff (no visible band edge).
    pub fn vignette(&mut self, w: f32, h: f32, d: f32, c: Col) {
        self.begin(UiTex::None); const N: usize = 5; let rc = [0., 0., BIG, BIG]; let ex = [0., 0., 1., 0.]; let u = self.u; let ring = |i: usize| { let t = i as f32 / N as f32; let k = d * t; ([vec2(k, k * 0.7), vec2(w - k, k * 0.7), vec2(w - k, h - k * 0.7), vec2(k, h - k * 0.7)], (1.0 - t) * (1.0 - t)) };
        for i in 0..N { let ((a, fa), (b, fb)) = (ring(i), ring(i + 1)); let (ca, cb) = (self.c(fade(c, fa)), self.c(fade(c, fb))); for j in 0..4 { let k = (j + 1) % 4; let v = |p: Vec2, c: Col| vert(p * u, [0.; 2], c, 0, rc, ex); self.quad([v(a[j], ca), v(a[k], ca), v(b[k], cb), v(b[j], cb)]) } }
    }
    /// Unfeathered ring used for masks (inner feather only).
    pub fn mask_ring(&mut self, c: Vec2, r0: f32, r1: f32, feather: f32, n: usize, col: Col) {
        self.begin(UiTex::None); let u = self.u; let c = c * u; let rc = [0., 0., BIG, BIG]; let ex = [0., 0., 1., 0.]; let col = self.c(col); let z = fade(col, 0.); let v = |a: f32, q: f32, k: Col| vert(c + vec2(a.sin(), -a.cos()) * q * u, [0.; 2], k, 0, rc, ex);
        for i in 0..n { let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU); self.quad([v(a, r0, z), v(b, r0, z), v(b, r0 + feather, col), v(a, r0 + feather, col)]); self.quad([v(a, r0 + feather, col), v(b, r0 + feather, col), v(b, r1, col), v(a, r1, col)]) }
    }
    /// Raw coloured quad in design units, no AA (gradients, projected cells).
    pub fn quad4(&mut self, p: [Vec2; 4], c: [Col; 4]) { self.begin(UiTex::None); let u = self.u; let c = c.map(|c| self.c(c)); self.quad(std::array::from_fn(|i| vert(p[i] * u, [0.; 2], c[i], 0, [0., 0., BIG, BIG], [0., 0., 1., 0.]))) }

    // ---- images & icons
    pub fn image(&mut self, tex: UiTex, q: R, uv: [f32; 4], c: Col) { self.image_rot(tex, q, vec2((uv[0] + uv[2]) * 0.5, (uv[1] + uv[3]) * 0.5), vec2(uv[2] - uv[0], uv[3] - uv[1]) * 0.5, 0.0, c, 0.0, 0.0, Cut::Tr) }
    /// Image with uv window centre/half-extent rotated by `rot`, masked by a rounded, corner-clipped rect.
    pub fn image_rot(&mut self, tex: UiTex, q: R, uc: Vec2, uh: Vec2, rot: f32, c: Col, rad: f32, cut: f32, corner: Cut) {
        self.begin(tex); let u = self.u; let c = self.c(c); let h = vec2(q.w, q.h) * 0.5 * u; let m = q.c() * u; let (sn, cs) = rot.sin_cos(); let (fx, fy) = match corner { Cut::Tr => (1., 1.), Cut::Tl => (-1., 1.), Cut::Br => (1., -1.), Cut::Bl => (-1., -1.) }; let masked = rad > 0.0 || cut > 0.0; let asp = h.y / h.x; let k = uh.y / uh.x.max(1e-9) / asp;
        self.quad([(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, y): (f32, f32)| { let l = vec2(x, y * asp); let ro = vec2(l.x * cs - l.y * sn, l.x * sn + l.y * cs); vert(m + vec2(x, y) * h, [uc.x + ro.x * uh.x, uc.y + ro.y * uh.x * k], c, 2, if masked { [x * h.x * fx, y * h.y * fy, h.x, h.y] } else { [0.; 4] }, [rad * u, 0., 1., cut * u]) }));
    }
    /// Icon centred at c with edge length `s`.
    pub fn icon(&mut self, i: Icon, c: Vec2, s: f32, col: Col) { self.icon_rot(i, c, s, 0.0, col) }
    pub fn icon_rot(&mut self, i: Icon, c: Vec2, s: f32, rot: f32, col: Col) {
        self.begin(UiTex::Icons); let uv = self.sheet.uv(i, s * self.u); let col = self.c(col); let (sn, cs) = rot.sin_cos(); let h = s * 0.5; let u = self.u;
        self.quad([(-1., -1., uv[0], uv[1]), (1., -1., uv[2], uv[1]), (1., 1., uv[2], uv[3]), (-1., 1., uv[0], uv[3])].map(|(x, y, a, b): (f32, f32, f32, f32)| vert((c + vec2(x * cs - y * sn, x * sn + y * cs) * h) * u, [a, b], col, 2, [0.; 4], [0.; 4])));
    }
    /// Icon with a dark halo for use straight over the world.
    pub fn icon_w(&mut self, i: Icon, c: Vec2, s: f32, col: Col) { let a = col[3] as f32 / 255.0; self.disc(c, s * 0.28, 0.0, s * 0.5, fade(pal::DEEP, 0.40 * a)); self.icon(i, c + vec2(0.0, 1.0), s * 1.03, fade(pal::DEEP, 0.70 * a)); self.icon(i, c, s, col) }
    /// Large portrait of an item.
    pub fn item(&mut self, k: ItemKind, c: Vec2, s: f32, col: Col) { /* an unfinished item shows what it borrows from */ let k = k.borrows().unwrap_or(k); let q = r(c.x - s * 0.5, c.y - s * 0.5, s, s); if self.sheet2 { let i = 10.0; let c = item_atlas::portrait(k); let f = s * i / c[2] as f32; let e = i as u32; self.image(UiTex::Items, q.grow(-f), item_atlas::uv([c[0] + e, c[1] + e, c[2] - 2 * e, c[3] - 2 * e]), col); return } let i = k as usize; let (cx, cy) = ((i % 8) as f32, (i / 8) as f32); let (w, h) = (1.0 / 8.0, 1.0 / 3.0); self.image(UiTex::Items, q, [cx * w, cy * h, (cx + 1.) * w, (cy + 1.) * h], col) }
    /// An item in a tile of side `e` around `c`: its visible outline is centred and keeps the margin of [`ITEM_SIDE`]. `k` shrinks it further, 1 = full.
    pub fn item_in(&mut self, i: ItemKind, c: Vec2, e: f32, k: f32, col: Col) { let i = i.borrows().unwrap_or(i); let f = if self.sheet2 { FITS.get().and_then(|v| v.get(i as usize)).copied().unwrap_or(UNKNOWN) } else { UNKNOWN }; let (s, m) = fitted(f); self.item(i, c - m * e * k, s * e * k, col) }
    /// Small outlined picture for counters and prompts; `or` is the drawn icon used with the old sheet.
    pub fn small(&mut self, k: ItemKind, or: Option<Icon>, c: Vec2, s: f32, col: Col) { let k = k.borrows().unwrap_or(k); if self.sheet2 { self.image(UiTex::Items, r(c.x - s * 0.5, c.y - s * 0.5, s, s), item_atlas::uv(item_atlas::small(k)), col) } else if let Some(i) = or { self.icon(i, c, s * 0.84, col) } else { self.item(k, c, s, col) } }
    /// Side profile, 2:1, for one-line places.
    pub fn profile(&mut self, k: ItemKind, c: Vec2, w: f32, col: Col) { let k = k.borrows().unwrap_or(k); if self.sheet2 { self.image(UiTex::Items, r(c.x - w * 0.5, c.y - w * 0.25, w, w * 0.5), item_atlas::uv(item_atlas::feed(k)), col) } else { self.item(k, c, w, col) } }
    /// A build piece in one of the three materials.
    pub fn build_piece(&mut self, k: PieceKind, res: usize, c: Vec2, s: f32, col: Col) { if self.sheet2 { let b = item_atlas::piece(k, res); let f = s * 5.0 / b[2] as f32; self.image(UiTex::Items, r(c.x - s * 0.5, c.y - s * 0.5, s, s).grow(-f), item_atlas::uv([b[0] + 5, b[1] + 5, b[2] - 10, b[3] - 10]), col) } else { self.icon(crate::hud::PIECE_ICON[(k as usize).min(3)], c, s * 0.82, col) } }
    /// Rarity ground of a slot over the whole tile.
    pub fn back(&mut self, q: R, b: item_atlas::Backdrop, cut: f32, corner: Cut, a: f32) {
        use item_atlas::Backdrop as B; if self.sheet2 { let u = item_atlas::uv(item_atlas::backdrop(b)); let asp = q.h / q.w; let (hx, hy) = ((u[2] - u[0]) * 0.5, (u[3] - u[1]) * 0.5); let (hx, hy) = if asp > 1.0 { (hx / asp, hy) } else { (hx, hy * asp) }; self.image_rot(UiTex::Items, q, vec2((u[0] + u[2]) * 0.5, (u[1] + u[3]) * 0.5), vec2(hx, hy), 0.0, fade(pal::WHITE, a), 1.0, cut, corner); return }
        let (hi, mid, lo) = match b { B::Common => (0xC3CCD4, 0x8996A3, 0x55616E), B::Uncommon => (0xB4E86A, 0x5FB23A, 0x2C6E2E), B::Rare => (0x7FD0FF, 0x2F8DDC, 0x1B4E9C), B::Epic => (0xE0A2FF, 0xA44FD8, 0x5C2794), B::Legendary => (0xFFD37A, 0xF0932B, 0xA14E14), B::Tool => (0x9FE3DA, 0x3E9C9A, 0x1F5868), _ => (0x9AAAC4, 0x5A6C8C, 0x33425F) }; let (hi, mid, lo) = (hex(hi), hex(mid), hex(lo));
        self.shape(q, Bx { rad: 1.0, cut, corner, top: fade(lo, a), bot: fade(mid, a), ..Bx::S }); let old = std::mem::take(&mut self.clip); self.set_clip(Some((q, 1.0, cut, corner))); for i in 0..3 { let x = q.x + q.w * (0.05 + 0.36 * i as f32); self.poly(&[vec2(x, q.b()), vec2(x + q.w * 0.55, q.y), vec2(x + q.w * 0.71, q.y), vec2(x + q.w * 0.16, q.b())], fade(hi, 0.13 * a)) } self.disc(vec2(q.cx(), q.cy() + q.h * 0.05), q.w * 0.34, 0.0, q.w * 0.55, fade(hi, 0.80 * a)); self.vgrad(r(q.x, q.b() - q.h * 0.07, q.w, q.h * 0.07), fade(hi, 0.9 * a), fade(hi, a)); self.set_clip(None); self.clip = old;
    }

    // ---- text
    pub fn tw(&self, t: T, s: &str) -> f32 { self.font.width(t.face, s, t.track) * t.size }
    /// Baseline-anchored text; returns the advance width in design units.
    pub fn text(&mut self, t: T, x: f32, y: f32, s: &str) -> f32 {
        let w = self.tw(t, s); if s.is_empty() || t.al <= 0.004 { return w }
        if t.sh > 0.0 && t.ow == 0.0 && t.os == 0.0 { let k = (t.size / 24.0).clamp(0.8, 2.4); /* small text needs 4.5:1 on snow, large text 3:1: the shadow gets lighter with size, so a big number never looks outlined */ let b = ((t.size - 18.0) / 14.0).clamp(0.0, 1.0); /* a wide, faint shade holds the tops of the letters on snow */ if t.sh > 0.94 { let sa = (0.34 - 0.20 * b) * t.al; let ch = t.size * self.font.face(t.face).cap; let q = r(x - w * t.ax - 1.0, y - ch, w + 2.0, ch + 1.0).grow(ch * 0.16); self.shape(q, Bx { rad: q.h * 0.5, soft: ch * 0.95, top: fade(pal::DEEP, sa), bot: fade(pal::DEEP, sa), ..Bx::S }) } self.text(T { sh: 0.0, col: fade(t.col, 0.0), oc: fade(pal::DEEP, (0.97 - 0.18 * b) * t.sh), ow: 0.0, os: 5.2 * k, dr: 0.34, ..t }, x, y + 1.0 * k, s); }
        // on top of the soft shadow a tight ink edge, two pixels on our screen: on snow the shadow alone only greys the letters
        let t = if t.sh > 0.0 && t.ow == 0.0 && t.os == 0.0 { T { ow: 1.0, os: 0.35, oc: fade(pal::DEEP, 0.80), ..t } } else { t };
        self.begin(UiTex::Font); let font = self.font; let fd = font.face(t.face); let em = t.size * self.u; let x0 = (x - w * t.ax) * self.u; let y0 = (y * self.u).round(); let rng = fd.range * em; let col = self.c(fade(t.col, t.al));
        let oa = if t.ow > 0.0 || t.os > 0.0 { t.oc[3] as f32 / 255.0 * t.al * self.alpha } else { 0.0 }; let ow = (t.ow * self.u / rng).min(0.42); let os = (t.os * self.u / rng).min((0.48 - ow).max(0.0));
        let ch = (fd.cap * em).max(1.0); let rv = |y: f32| { let up = ((y0 - y) / ch).clamp(-0.4, 1.4); [ow - t.dr * os * up, 0.0, rng, os] }; let ex = [t.oc[0] as f32 / 255.0, t.oc[1] as f32 / 255.0, t.oc[2] as f32 / 255.0, oa];
        fd.layout(s, t.track, |g, px| { let (a, b) = (x0 + (px + g.off[0]) * em, y0 + g.off[1] * em); let (c, d) = (a + g.size[0] * em, b + g.size[1] * em); let v = g.uv; let (rt, rb) = (rv(b), rv(d)); self.quad([vert(vec2(a, b), [v[0], v[1]], col, 1, rt, ex), vert(vec2(c, b), [v[2], v[1]], col, 1, rt, ex), vert(vec2(c, d), [v[2], v[3]], col, 1, rb, ex), vert(vec2(a, d), [v[0], v[3]], col, 1, rb, ex)]) }); w
    }
    /// Vertically centred on cap height.
    pub fn textc(&mut self, t: T, x: f32, cy: f32, s: &str) -> f32 { let cap = self.font.face(t.face).cap * t.size; self.text(t, x, cy + cap * 0.5, s) }
    /// Greedy word wrap; returns the height used.
    pub fn wrap(&mut self, t: T, x: f32, y: f32, w: f32, lh: f32, s: &str) -> f32 {
        let lines = self.lines(t, w, s);
        for (i, line) in lines.iter().enumerate() {
            self.text(t, x, y + lh * i as f32, line);
        }
        lh * lines.len() as f32
    }
    /// Breaks `s` at its spaces into lines of at most `w` design units. A single longer word stays whole.
    pub fn lines(&self, t: T, w: f32, s: &str) -> Vec<String> {
        let (mut done, mut line) = (vec![], String::new());
        for word in s.split(' ') {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if self.tw(t, &longer) > w && !line.is_empty() {
                done.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = longer;
            }
        }
        done.push(line);
        done
    }
    /// Keycap chip centred at c: ink with a cream line, coral while held. Returns its width.
    pub fn key(&mut self, c: Vec2, h: f32, label: &str, hot: f32) -> f32 {
        let icon = match label { "LMB" => Some(Icon::MouseL), "RMB" => Some(Icon::MouseR), "MMB" => Some(Icon::Mouse), _ => None }; if let Some(i) = icon { self.icon_w(i, c, h * 1.25, mix(pal::TEXT, pal::CORAL, hot)); return h * 1.1 }
        let t = key_t(h, label); let w = (self.tw(t, label) + h * 0.6).max(h); let q = r(c.x - w * 0.5, c.y - h * 0.5, w, h); let b = Bx { rad: h * 0.10, cut: h * 0.24, ..Bx::S };
        self.shape(q, Bx { top: mix(fade(pal::DEEP, 0.80), pal::CORAL, hot), bot: mix(fade(pal::DEEP, 0.80), pal::CORAL, hot), ..b }); self.shape(q, Bx { border: 1.2, top: fade(pal::TEXT, 0.85), bot: fade(pal::TEXT, 0.85), ..b }); self.textc(t.mid(), c.x, c.y, label); w
    }
}
/// Width a keycap of height h will take.
pub fn key_w(p: &Painter, h: f32, label: &str) -> f32 { if matches!(label, "LMB" | "RMB" | "MMB") { return h * 1.1 } (p.tw(key_t(h, label), label) + h * 0.6).max(h) }
fn key_t(h: f32, label: &str) -> T { T::label(h * if label.chars().count() > 1 { 0.66 } else { 0.78 }).track(0.0) }
