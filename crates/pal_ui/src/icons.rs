//! Original vector icons, drawn per pixel from small signed-distance functions and packed at three sizes
//! (128/64/32 px) so the renderer needs no mipmaps. White/grey icons are meant to be tinted; resources carry colour.
use pal_core::{Image, Vec2, vec2};
use rayon::prelude::*;

macro_rules! icons { ($($n:ident),* $(,)?) => { #[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)] pub enum Icon { $($n),* } impl Icon { pub const ALL: &'static [Icon] = &[$(Icon::$n),*]; } } }
icons!(Logo, Health, Shield, Wood, Brick, Metal, Wall, Floor, Ramp, Pyramid, AmmoLight, AmmoMedium, AmmoHeavy, AmmoShells, AmmoRockets, Alive, Elim, Squall, Pin, Arrow, Courier, Gear, Mouse, MouseL, MouseR,
    Edit, Rotate, Clock, Target, Play, Exit, ChevL, ChevR, Check, Close, Plus, Minus, Down, Speaker, Note, Display, Star, Drop, Home, Bolt, Hand, Safe, Reload, Ruler, Outfit, North, // a full pack
    Bag, // refused
    Blocked, // one upright stake
    Stake, // survey pennant
    Flag, // vehicle panel
    Wrench, Can, // finds: a buried cache, a closed locker; beside a fire
    Dig, Locker, Flame);

const TIERS: [u32; 3] = [128, 64, 32];
#[derive(Default)]
pub struct IconSheet { w: f32, h: f32, at: Vec<[[f32; 3]; 3]> }
impl IconSheet {
    pub fn uv(&self, i: Icon, px: f32) -> [f32; 4] { let t = if px <= 34.0 { 2 } else if px <= 72.0 { 1 } else { 0 }; let [x, y, s] = self.at[i as usize][t]; [x / self.w, y / self.h, (x + s) / self.w, (y + s) / self.h] }
}
type C = [f32; 4];
const W: C = [1., 1., 1., 1.]; const G: C = [1., 1., 1., 0.55]; const F: C = [1., 1., 1., 0.28];
/// opaque greys: tinting darkens them without letting the world show through
const G1: C = [0.70, 0.70, 0.74, 1.]; const G2: C = [0.48, 0.48, 0.54, 1.];
const fn c(h: u32) -> C { [(h >> 16 & 255) as f32 / 255., (h >> 8 & 255) as f32 / 255., (h & 255) as f32 / 255., 1.] }

fn circ(p: Vec2, x: f32, y: f32, r: f32) -> f32 { (p - vec2(x, y)).length() - r }
fn bx(p: Vec2, x: f32, y: f32, hx: f32, hy: f32, r: f32) -> f32 { let q = (p - vec2(x, y)).abs() - vec2(hx - r, hy - r); q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r }
fn seg(p: Vec2, a: (f32, f32), b: (f32, f32), r: f32) -> f32 { let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let (pa, ba) = (p - a, b - a); (pa - ba * (pa.dot(ba) / ba.length_squared()).clamp(0., 1.)).length() - r }
fn poly(p: Vec2, v: &[(f32, f32)]) -> f32 { let n = v.len(); let mut d = f32::MAX; let mut s = 1.0; for i in 0..n { let (a, b) = (vec2(v[i].0, v[i].1), vec2(v[(i + n - 1) % n].0, v[(i + n - 1) % n].1)); let e = b - a; let w = p - a; let q = w - e * (w.dot(e) / e.length_squared()).clamp(0., 1.); d = d.min(q.length_squared()); let k = [p.y >= a.y, p.y < b.y, e.x * w.y > e.y * w.x]; if k.iter().all(|x| *x) || k.iter().all(|x| !*x) { s = -s } } s * d.sqrt() }
fn rot(p: Vec2, a: f32) -> Vec2 { let (s, c) = a.sin_cos(); vec2(p.x * c + p.y * s, -p.x * s + p.y * c) }
/// Ring segment, angles clockwise from up.
fn arc(p: Vec2, r: f32, w: f32, a0: f32, a1: f32) -> f32 { let m = (a0 + a1) * 0.5; let h = (a1 - a0) * 0.5; let q = rot(p, m); let a = q.x.atan2(-q.y); if a.abs() <= h { (q.length() - r).abs() - w } else { let e = vec2(h.sin() * q.x.signum(), -h.cos()) * r; (q - e).length() - w } }
fn sub(a: f32, b: f32) -> f32 { a.max(-b) }

struct Ink { px: f32, o: [f32; 4] }
impl Ink { fn f(&mut self, d: f32, c: C) { let a = (0.5 - d / self.px).clamp(0., 1.) * c[3]; for i in 0..3 { self.o[i] = c[i] * a + self.o[i] * (1. - a) } self.o[3] = a + self.o[3] * (1. - a) } fn cut(&mut self, d: f32) { let a = 1. - (0.5 - d / self.px).clamp(0., 1.); for v in &mut self.o { *v *= a } } }

fn iso(x: f32, y: f32, z: f32) -> (f32, f32) { ((x - z) * 0.47, (x + z) * 0.25 - y * 0.62 + 0.02) }
fn bullet(k: &mut Ink, p: Vec2, x: f32, y: f32, w: f32, h: f32) { // case + ogive tip
    let q = p - vec2(x, y); k.f(bx(q, 0., h * 0.38, w, h * 0.50, w * 0.25), G); k.f(bx(q, 0., h * 0.90, w * 1.12, h * 0.10, 0.02), W);
    let tip = (q - vec2(-w * 1.6, -h * 0.14)).length() - w * 2.6; let tip2 = (q - vec2(w * 1.6, -h * 0.14)).length() - w * 2.6; k.f(tip.max(tip2).max(q.y + h * 0.16), W) }

fn draw(i: Icon, p: Vec2, k: &mut Ink) {
    use Icon::*; use std::f32::consts::{PI, TAU};
    match i {
        Logo => { // the Palisade mark: heights 5:7:4:6, tops cut at alternating 45 degrees, one rail at 40 % height, one flat colour
            let (w, g, h) = (0.375, 0.118, 1.74); let x0 = -(4. * w + 3. * g) * 0.5; for (i, n) in [5.0f32, 7.0, 4.0, 6.0].into_iter().enumerate() { let x = x0 + i as f32 * (w + g); let t = 0.87 - h * n / 7.0; let (l, r) = if i % 2 == 0 { (t, t + w) } else { (t + w, t) }; k.f(poly(p, &[(x, 0.87), (x, l), (x + w, r), (x + w, 0.87)]), W) } k.f(bx(p, 0., 0.87 - h * 0.40, 1.0, 0.075, 0.), W) }
        Health => { // a mended stake: a slim post with a cut top, three turns of cloth round the break and the loose end hanging
            k.f(poly(p, &[(-0.34, 0.94), (-0.34, -0.94), (0.34, -0.30), (0.34, 0.94)]), W); let t = rot(p - vec2(0., 0.26), -0.16); k.cut(bx(t, 0., 0., 0.70, 0.47, 0.04)); for y in [-0.27, 0.0, 0.27] { k.f(bx(t, 0., y, 0.60, 0.105, 0.05), W) } k.f(poly(p, &[(0.44, 0.34), (0.66, 0.30), (0.80, 0.82), (0.56, 0.74)]), W) }
        Shield => { // a faceted charge cell: hex body with a bright core notch
            let hx = |s: f32| poly(p, &[(0., -0.92 * s), (0.78 * s, -0.48 * s), (0.78 * s, 0.40 * s), (0., 0.95 * s), (-0.78 * s, 0.40 * s), (-0.78 * s, -0.48 * s)]); k.f(hx(1.0) - 0.02, W); k.cut(sub(hx(0.76), hx(0.60))); k.cut(poly(p, &[(0.12, -0.40), (-0.26, 0.10), (-0.02, 0.10), (-0.12, 0.44), (0.27, -0.08), (0.03, -0.08)])) }
        Wood => { for (y, x) in [(-0.46, 0.08), (0.02, -0.06), (0.50, 0.06)] { k.f(bx(p, x, y, 0.80, 0.22, 0.10), c(0x5E3717)); k.f(bx(p, x, y - 0.02, 0.76, 0.17, 0.08), c(0xC98644)); k.f(bx(p, x - 0.06, y - 0.05, 0.52, 0.028, 0.02), c(0xE8B06B)); k.f(circ(p, x + 0.60, y - 0.02, 0.135), c(0xF2CC8E)); k.f(circ(p, x + 0.60, y - 0.02, 0.06), c(0xB87437)) } }
        Brick => { for (x, y, w) in [(-0.42, -0.50, 0.38), (0.42, -0.50, 0.38), (-0.62, 0.0, 0.19), (0.0, 0.0, 0.36), (0.62, 0.0, 0.19), (-0.42, 0.50, 0.38), (0.42, 0.50, 0.38)] { k.f(bx(p, x, y, w + 0.02, 0.235, 0.05), c(0x6E2A1B)); k.f(bx(p, x, y - 0.02, w - 0.02, 0.18, 0.04), c(0xD4684A)); k.f(bx(p, x, y - 0.13, w - 0.07, 0.03, 0.02), c(0xF09A78)) } }
        Metal => { // I-beam end
            let o = [(-0.72, -0.78), (0.72, -0.78), (0.72, -0.40), (0.24, -0.26), (0.24, 0.26), (0.72, 0.40), (0.72, 0.78), (-0.72, 0.78), (-0.72, 0.40), (-0.24, 0.26), (-0.24, -0.26), (-0.72, -0.40)]; k.f(poly(p, &o) - 0.06, c(0x3C4A58)); k.f(poly(p, &o), c(0x9FB3C4)); k.f(bx(p, 0., -0.67, 0.64, 0.06, 0.02), c(0xE4EEF5)); k.f(bx(p, -0.13, 0., 0.05, 0.36, 0.02), c(0xD0DEE8)); for x in [-0.52, 0.52] { k.f(circ(p, x, 0.60, 0.07), c(0x54677A)) } }
        // build pieces: one shared isometric projection, lit from the left; opaque shades so they read on any panel colour
        Wall => { let o = 0.36; let m = |v: &[(f32, f32)]| v.iter().map(|a| ((a.0 + 0.02) * 1.34, (a.1 + 0.30) * 1.24)).collect::<Vec<_>>(); let _ = o; let (h, z0, z1) = (1.30, 0.20, -0.16); k.f(poly(p, &m(&[iso(-1., 0., z0), iso(1., 0., z0), iso(1., h, z0), iso(-1., h, z0)])), W); k.f(poly(p, &m(&[iso(-1., h, z0), iso(1., h, z0), iso(1., h, z1), iso(-1., h, z1)])), G1); k.f(poly(p, &m(&[iso(1., 0., z0), iso(1., 0., z1), iso(1., h, z1), iso(1., h, z0)])), G2); for t in [0.34, 0.67] { let v = m(&[iso(-1., h * t, z0), iso(1., h * t, z0)]); k.f(seg(p, v[0], v[1], 0.022).max(poly(p, &m(&[iso(-1., 0., z0), iso(1., 0., z0), iso(1., h, z0), iso(-1., h, z0)]))), G2) } }
        Floor => { let o = -0.02; let t = |v: [(f32, f32); 4]| v.map(|a| (a.0, a.1 + o)); k.f(poly(p, &t([iso(-1., 0., 1.), iso(1., 0., 1.), iso(1., -0.26, 1.), iso(-1., -0.26, 1.)])), G1); k.f(poly(p, &t([iso(1., 0., -1.), iso(1., 0., 1.), iso(1., -0.26, 1.), iso(1., -0.26, -1.)])), G2); let top = t([iso(-1., 0., -1.), iso(1., 0., -1.), iso(1., 0., 1.), iso(-1., 0., 1.)]); k.f(poly(p, &top), W); let v = t([iso(-1., 0., 0.), iso(1., 0., 0.), iso(0., 0., -1.), iso(0., 0., 1.)]); k.f(seg(p, v[0], v[1], 0.020).min(seg(p, v[2], v[3], 0.020)).max(poly(p, &top)), G2) }
        Ramp => { let o = 0.32; let t = |v: &[(f32, f32)]| v.iter().map(|a| (a.0, a.1 + o)).collect::<Vec<_>>(); let h = 1.35; let face = t(&[iso(-1., 0., 1.), iso(1., 0., 1.), iso(1., h, -1.), iso(-1., h, -1.)]); k.f(poly(p, &t(&[iso(1., 0., 1.), iso(1., h, -1.), iso(1., 0., -1.)])), G2); k.f(poly(p, &face), W); for z in [0.5, 0.0, -0.5] { let y = (1. - z) * h * 0.5; let v = t(&[iso(-1., y, z), iso(1., y, z)]); k.f(seg(p, v[0], v[1], 0.022).max(poly(p, &face)), G2) } }
        Pyramid => { let o = 0.26; let t = |v: [(f32, f32); 3]| v.map(|a| (a.0, a.1 + o)); let ap = iso(0., 1.30, 0.); k.f(poly(p, &t([iso(-1., 0., -1.), iso(-1., 0., 1.), ap])), G1); k.f(poly(p, &t([iso(-1., 0., 1.), iso(1., 0., 1.), ap])), W); k.f(poly(p, &t([iso(1., 0., 1.), iso(1., 0., -1.), ap])), G2) }
        AmmoLight => { for x in [-0.56, 0., 0.56] { bullet(k, p, x, -0.02, 0.22, 0.72) } }
        AmmoMedium => { for x in [-0.38, 0.38] { bullet(k, p, x, -0.06, 0.27, 0.90) } }
        AmmoHeavy => { bullet(k, rot(p, 0.45), 0., -0.06, 0.32, 1.0) }
        AmmoShells => { for x in [-0.38, 0.38] { k.f(bx(p, x, -0.18, 0.28, 0.58, 0.09), G); k.f(bx(p, x, 0.60, 0.30, 0.20, 0.04), W); k.f(bx(p, x, -0.60, 0.28, 0.12, 0.05), W) } }
        AmmoRockets => { let q = rot(p, PI * 0.25); k.f(bx(q, 0., 0.18, 0.21, 0.50, 0.04), G); k.f(circ(q, -0.34, -0.30, 0.56).max(circ(q, 0.34, -0.30, 0.56)).max(q.y + 0.30), W); for s in [-1.0f32, 1.0] { k.f(poly(q, &[(0.21 * s, 0.34), (0.48 * s, 0.62), (0.48 * s, 0.86), (0.21 * s, 0.70)]), W) } k.f(bx(q, 0., 0.80, 0.13, 0.07, 0.02), W) }
        Alive => { k.f(poly(p, &[(-0.30, -0.84), (0.12, -0.84), (0.32, -0.64), (0.32, -0.22), (0.14, -0.06), (-0.14, -0.06), (-0.32, -0.24), (-0.32, -0.82)]), W); k.f(poly(p, &[(-0.70, 0.86), (-0.70, 0.36), (-0.42, 0.08), (0.42, 0.08), (0.70, 0.36), (0.70, 0.86)]), W) }
        Elim => { // a felled stake: the stump still stands, the top has come down across it
            k.f(poly(p, &[(-0.62, 0.90), (-0.62, 0.02), (-0.40, 0.22), (-0.26, 0.06), (-0.14, 0.30), (-0.14, 0.90)]), W); let q = rot(p - vec2(0.20, -0.16), 0.95); k.f(poly(q, &[(-0.24, 0.66), (-0.24, -0.98), (0.24, -0.50), (0.24, 0.42), (0.08, 0.60), (-0.06, 0.40)]), W); k.f(bx(p, 0., 0.90, 0.92, 0.06, 0.), W) }
        Squall => { for (r, a, w) in [(0.80, 0.0, 0.10), (0.80, PI, 0.10), (0.48, 0.9, 0.095), (0.48, 0.9 + PI, 0.095)] { k.f(arc(p, r, w * 0.9, a + 0.25, a + 2.35), W) } k.f(poly(p, &[(0.10, -0.32), (-0.20, 0.06), (-0.02, 0.06), (-0.10, 0.34), (0.21, -0.06), (0.03, -0.06)]), W) }
        Pin => { let h = circ(p, 0., -0.32, 0.54); let t = poly(p, &[(-0.47, -0.05), (0.47, -0.05), (0., 0.94)]); k.f(h.min(t), W); k.cut(circ(p, 0., -0.32, 0.22)) }
        Arrow => { k.f(poly(p, &[(0., -0.90), (0.66, 0.78), (0., 0.42), (-0.66, 0.78)]), W) }
        Courier => { k.f(bx(p, 0., 0.02, 0.17, 0.78, 0.17), W); k.f(bx(p, 0., -0.10, 0.80, 0.13, 0.05), W); k.f(bx(p, 0., 0.72, 0.38, 0.09, 0.04), W); for x in [-0.70, 0.70] { k.f(circ(p, x, -0.16, 0.30), F); k.f(sub(circ(p, x, -0.16, 0.30), circ(p, x, -0.16, 0.24)), G); k.f(bx(p, x, -0.14, 0.09, 0.22, 0.05), W) } }
        Gear => { let a = p.x.atan2(-p.y); let s = TAU / 8.0; let b = (a / s).round() * s; let q = rot(p, b); let t = poly(q, &[(-0.20, -0.60), (-0.14, -0.92), (0.14, -0.92), (0.20, -0.60)]); k.f(circ(p, 0., 0., 0.68).min(t), W); k.cut(circ(p, 0., 0., 0.29)) }
        Mouse | MouseL | MouseR => { let b = bx(p, 0., 0., 0.58, 0.88, 0.54); k.f(b, W); k.cut(bx(p, 0., 0., 0.47, 0.77, 0.44)); let half = |s: f32| bx(p, 0., 0., 0.47, 0.77, 0.44).max(p.y + 0.10).max(-(p.x * s) + 0.05); if i == MouseL { k.f(half(-1.), W) } else if i == MouseR { k.f(half(1.), W) } k.f(bx(p, 0., -0.42, 0.05, 0.34, 0.), if i == Mouse { W } else { [1., 1., 1., 0.] }); k.f(bx(p, 0., -0.06, 0.48, 0.05, 0.), W) }
        Edit => { for (x, y) in [(-0.60, -0.60), (0., -0.60), (0.60, -0.60), (-0.60, 0.), (-0.60, 0.60), (0., 0.60)] { k.f(bx(p, x, y, 0.25, 0.25, 0.05), G) } let q = rot(p - vec2(0.24, 0.24), PI * 0.25); k.cut(bx(q, 0., 0.02, 0.28, 0.92, 0.05)); k.f(bx(q, 0., -0.20, 0.16, 0.54, 0.03), W); k.f(poly(q, &[(-0.16, 0.38), (0.16, 0.38), (0., 0.74)]), W) }
        Rotate | Reload => { let s = if i == Rotate { vec2(p.x, p.y) } else { vec2(-p.x, p.y) }; k.f(arc(s, 0.62, 0.11, 0.55, 5.2), W); k.f(poly(s, &[(0.02, -0.98), (0.56, -0.60), (0.02, -0.22)]), W) }
        Clock => { k.f(circ(p, 0., 0.05, 0.80), W); k.cut(circ(p, 0., 0.05, 0.63)); k.f(seg(p, (0., 0.05), (0., -0.36), 0.085).min(seg(p, (0., 0.05), (0.28, 0.20), 0.085)), W); k.f(bx(p, 0., -0.88, 0.22, 0.08, 0.03), W) }
        Target => { k.f(circ(p, 0., 0., 0.70), W); k.cut(circ(p, 0., 0., 0.53)); for a in 0..4 { let q = rot(p, a as f32 * PI * 0.5); k.f(bx(q, 0., -0.70, 0.075, 0.26, 0.02), W) } k.f(circ(p, 0., 0., 0.16), W) }
        Play => { k.f(poly(p, &[(-0.46, -0.66), (0.62, 0.), (-0.46, 0.66)]) - 0.10, W) }
        Exit => { k.f(bx(p, -0.22, 0., 0.56, 0.82, 0.08), W); k.cut(bx(p, -0.22, 0., 0.40, 0.66, 0.02)); k.cut(bx(p, 0.36, 0., 0.24, 0.36, 0.)); k.f(seg(p, (-0.10, 0.), (0.72, 0.), 0.085), W); k.f(seg(p, (0.46, -0.28), (0.76, 0.), 0.085).min(seg(p, (0.46, 0.28), (0.76, 0.), 0.085)), W) }
        ChevL => { k.f(seg(p, (0.30, -0.62), (-0.32, 0.), 0.15).min(seg(p, (-0.32, 0.), (0.30, 0.62), 0.15)), W) }
        ChevR => { k.f(seg(p, (-0.30, -0.62), (0.32, 0.), 0.15).min(seg(p, (0.32, 0.), (-0.30, 0.62), 0.15)), W) }
        Check => { k.f(seg(p, (-0.62, 0.04), (-0.18, 0.48), 0.15).min(seg(p, (-0.18, 0.48), (0.64, -0.44), 0.15)), W) }
        Close => { k.f(seg(p, (-0.52, -0.52), (0.52, 0.52), 0.14).min(seg(p, (0.52, -0.52), (-0.52, 0.52), 0.14)), W) }
        Plus => { k.f(bx(p, 0., 0., 0.66, 0.13, 0.05).min(bx(p, 0., 0., 0.13, 0.66, 0.05)), W) }
        Minus => { k.f(bx(p, 0., 0., 0.66, 0.13, 0.05), W) }
        Down => { k.f(poly(p, &[(-0.62, -0.30), (0.62, -0.30), (0., 0.50)]) - 0.08, W) }
        Speaker => { k.f(poly(p, &[(-0.84, -0.26), (-0.48, -0.26), (-0.04, -0.66), (-0.04, 0.66), (-0.48, 0.26), (-0.84, 0.26)]) - 0.04, W); k.f(arc(p - vec2(-0.02, 0.), 0.42, 0.075, 0.95, 2.19).min(arc(p - vec2(-0.02, 0.), 0.76, 0.075, 0.80, 2.34)), W) }
        Note => { k.f(circ(p, -0.46, 0.58, 0.27).min(circ(p, 0.50, 0.40, 0.27)), W); k.f(bx(p, -0.27, -0.06, 0.075, 0.66, 0.).min(bx(p, 0.69, -0.24, 0.075, 0.66, 0.)), W); k.f(poly(p, &[(-0.345, -0.72), (0.765, -0.92), (0.765, -0.56), (-0.345, -0.36)]), W) }
        Display => { k.f(bx(p, 0., -0.14, 0.88, 0.60, 0.10), W); k.cut(bx(p, 0., -0.14, 0.72, 0.44, 0.03)); k.f(bx(p, 0., 0.58, 0.12, 0.16, 0.), W); k.f(bx(p, 0., 0.76, 0.44, 0.08, 0.04), W) }
        Star | Flag => { k.f(bx(p, -0.52, 0., 0.09, 0.92, 0.), W); k.f(poly(p, &[(-0.34, -0.86), (0.80, -0.86), (0.46, -0.42), (0.80, 0.02), (-0.34, 0.02)]), W); k.cut(bx(p, 0.10, -0.42, 0.20, 0.075, 0.)) }
        Stake => { k.f(poly(p, &[(-0.27, 0.92), (-0.27, -0.92), (0.27, -0.38), (0.27, 0.92)]), W) }
        Bag => { k.f(poly(p, &[(-0.74, 0.84), (-0.74, -0.34), (0.50, -0.34), (0.74, -0.10), (0.74, 0.84)]), W); k.f(sub(bx(p, -0.08, -0.52, 0.36, 0.34, 0.06), bx(p, -0.08, -0.46, 0.22, 0.26, 0.)), W); k.cut(bx(p, 0., 0.10, 0.80, 0.055, 0.)); k.cut(bx(p, 0., 0.24, 0.13, 0.16, 0.)) }
        Blocked => { let o = |s: f32| poly(p, &[(-0.84 * s, -0.84 * s), (0.44 * s, -0.84 * s), (0.84 * s, -0.44 * s), (0.84 * s, 0.84 * s), (-0.84 * s, 0.84 * s)]); k.f(sub(o(1.0), o(0.78)), W); k.f(seg(p, (-0.50, 0.50), (0.42, -0.42), 0.12), W) }
        Drop => { k.f(poly(p, &[(-0.34, -0.14), (0.34, -0.14), (0., 0.30)]) - 0.05, W); k.f(bx(p, 0., -0.50, 0.13, 0.40, 0.03), W); k.f(sub(bx(p, 0., 0.52, 0.82, 0.36, 0.06), bx(p, 0., 0.36, 0.64, 0.36, 0.02)), W) }
        Home => { k.f(poly(p, &[(0., -0.84), (0.86, -0.04), (-0.86, -0.04)]) - 0.04, W); k.f(bx(p, 0., 0.38, 0.58, 0.46, 0.05), W); k.cut(bx(p, 0., 0.52, 0.17, 0.34, 0.03)) }
        Bolt => { k.f(poly(p, &[(0.22, -0.94), (-0.52, 0.14), (-0.06, 0.14), (-0.22, 0.94), (0.54, -0.18), (0.08, -0.18)]), W) }
        Hand => { k.f(bx(p, 0.02, 0.40, 0.46, 0.44, 0.22), W); for (x, y) in [(-0.33, -0.18), (-0.10, -0.38), (0.13, -0.40), (0.36, -0.22)] { k.f(seg(p, (x, y), (x, 0.4), 0.105), W) } k.f(seg(p, (-0.68, 0.12), (-0.30, 0.52), 0.12), W) }
        Safe => { k.f(sub(circ(p, 0., 0., 0.86), circ(p, 0., 0., 0.70)), W); k.f(circ(p, 0., 0., 0.26), W); k.f(sub(circ(p, 0., 0., 0.54), circ(p, 0., 0., 0.44)), G) }
        Ruler => { let q = rot(p, -PI * 0.25); k.f(bx(q, 0., 0., 0.94, 0.32, 0.05), W); for j in -3..=3 { k.cut(bx(q, j as f32 * 0.25, -0.20, 0.035, if j % 2 == 0 { 0.20 } else { 0.13 }, 0.)) } }
        Outfit => { k.f(poly(p, &[(-0.36, -0.72), (-0.92, -0.38), (-0.70, 0.10), (-0.48, 0.00), (-0.48, 0.78), (0.48, 0.78), (0.48, 0.00), (0.70, 0.10), (0.92, -0.38), (0.36, -0.72)]) - 0.03, W); k.cut(circ(p, 0., -0.80, 0.27)); k.cut(bx(p, 0., 0.24, 0.03, 0.7, 0.)) }
        Wrench => { let q = rot(p, PI * 0.25); k.f(bx(q, 0., 0.24, 0.17, 0.66, 0.06).min(circ(q, 0., -0.50, 0.42)).min(circ(q, 0., 0.74, 0.24)), W); k.cut(bx(q, 0., -0.80, 0.17, 0.34, 0.)); k.cut(circ(q, 0., 0.74, 0.09)) }
        Can => { let p = p * 1.12 + vec2(0.0, 0.03); k.f(poly(p, &[(-0.66, 0.88), (-0.66, -0.36), (-0.44, -0.58), (0.34, -0.58), (0.66, -0.26), (0.66, 0.88)]) - 0.03, W); k.f(sub(bx(p, -0.20, -0.72, 0.34, 0.22, 0.05), bx(p, -0.20, -0.68, 0.19, 0.12, 0.)), W); k.f(rot(p - vec2(0.56, -0.62), PI * 0.25).abs().x.max(rot(p - vec2(0.56, -0.62), PI * 0.25).abs().y - 0.14) - 0.13, W); for s in [-1.0f32, 1.0] { k.cut(seg(p, (-0.36 * s, -0.16), (0.36 * s, 0.56), 0.055)) } }
        Dig => { k.f(seg(p, (-0.62, -0.58), (0.62, 0.60), 0.21).min(seg(p, (0.60, -0.62), (-0.60, 0.62), 0.21)), W) }
        Locker => { k.f(poly(p, &[(-0.54, 0.80), (-0.54, -0.90), (0.22, -0.90), (0.54, -0.58), (0.54, 0.80)]) - 0.03, W); for x in [-0.40f32, 0.40] { k.f(bx(p, x, 0.90, 0.13, 0.08, 0.), W) } for y in [-0.62f32, -0.44, -0.26] { k.cut(bx(p, -0.10, y, 0.26, 0.048, 0.)) } k.cut(bx(p, 0.30, 0.20, 0.075, 0.24, 0.03)) }
        Flame => { let t = p - vec2(0., 0.24); let body = circ(t, 0., 0.08, 0.56).min(poly(p, &[(-0.54, 0.22), (-0.30, -0.22), (0.06, -0.94), (0.26, -0.40), (0.55, 0.20)]) - 0.03); k.f(body, W); k.cut(circ(p, 0.02, 0.50, 0.24).min(poly(p, &[(-0.21, 0.44), (0.04, 0.02), (0.25, 0.44)]))) }
        North => { k.f(poly(p, &[(0., -0.92), (0.44, 0.10), (-0.44, 0.10)]), W); k.f(poly(p, &[(0., 0.92), (0.44, 0.10), (-0.44, 0.10)]), G) }
    }
}
pub fn build() -> (IconSheet, Image) {
    let n = Icon::ALL.len(); let mut at = vec![[[0f32; 3]; 3]; n]; let w = 1024u32; let (mut x, mut y, mut row) = (0u32, 0u32, 0u32);
    let mut jobs = vec![]; for (t, s) in TIERS.iter().enumerate() { for i in 0..n { let cell = s + 4; if x + cell > w { x = 0; y += row; row = 0 } at[i][t] = [(x + 2) as f32, (y + 2) as f32, *s as f32]; jobs.push((i, x + 2, y + 2, *s)); x += cell; row = row.max(cell) } }
    let h = (y + row).next_multiple_of(4); let mut img = Image::new(w, h);
    let tiles: Vec<Vec<[u8; 4]>> = jobs.par_iter().map(|&(i, _, _, s)| { let mut v = Vec::with_capacity((s * s) as usize); for j in 0..s { for q in 0..s { let p = vec2((q as f32 + 0.5) / s as f32 * 2. - 1., (j as f32 + 0.5) / s as f32 * 2. - 1.) * 1.06; let mut k = Ink { px: 2.12 / s as f32, o: [0.; 4] }; draw(Icon::ALL[i], p, &mut k); let a = k.o[3]; v.push(if a > 0.002 { [(k.o[0] / a * 255. + 0.5) as u8, (k.o[1] / a * 255. + 0.5) as u8, (k.o[2] / a * 255. + 0.5) as u8, (a * 255. + 0.5) as u8] } else { [255, 255, 255, 0] }) } } v }).collect();
    for ((_, x, y, s), t) in jobs.iter().zip(&tiles) { for j in 0..*s { let o = ((y + j) * w + x) as usize; img.px[o..o + *s as usize].copy_from_slice(&t[(j * s) as usize..((j + 1) * s) as usize]) } }
    // fully transparent texels stay white so bilinear filtering of straight alpha never darkens edges
    for p in img.px.iter_mut() { if p[3] == 0 && *p != [255, 255, 255, 0] { *p = [255, 255, 255, 0] } }
    (IconSheet { w: w as f32, h: h as f32, at }, img)
}
