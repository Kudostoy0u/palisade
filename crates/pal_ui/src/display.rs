//! The moment face: heavy italic capitals and figures for the few seconds that matter (placement, eliminations, rank-up, a place reached).
//! Drawn here from corners, not taken from any font. Voice: stakes cut with an axe. Stems are wider at the foot, bars are thinner than stems, free tops are
//! chiselled, and every round letter loses exactly one corner (upper right), like everything man-made on the Shoals.
//! Units: cap height = 1, baseline y = 0, y up while drawing; the slant comes last, so each corner is corrected for what the slant does to it.
use crate::draw::*;
use pal_core::{scene::*, *};
use rayon::prelude::*;

/// Horizontal lean per unit of height.
pub const SLANT: f32 = 0.22;
/// Atlas pixels per cap height, and reach of the distance field in pixels to each side of the edge.
const CAP_PX: f32 = 128.0; const SPREAD: f32 = 18.0;
/// Glyphs of the face. A capital followed by `~` is the alternate used for the second of two equal letters.
const SET: &[&str] = &["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9",
    ".", ",", "'", "!", "?", "-", ":", "/", "+", "×", "&", "%", "E~", "L~", "O~", "S~", "T~", "N~", "R~", "0~", "1~"];
const SPACE: f32 = 0.33;

/// Corner: x, y, and how much is taken off it. Positive = rounded over that length, negative = cut straight.
type K = (f32, f32, f32);
#[derive(Default)] struct Shape { ops: Vec<(bool, Vec<Vec2>)> }
impl Shape {
    fn add(mut self, k: &[K]) -> Self { self.ops.push((true, path(k))); self }
    fn cut(mut self, k: &[K]) -> Self { self.ops.push((false, path(k))); self }
    fn inside(&self, p: Vec2) -> bool { let mut on = false; for (add, q) in &self.ops { if on != *add && within(q, p) { on = *add } } on }
}
fn within(q: &[Vec2], p: Vec2) -> bool { let mut c = false; let mut j = q.len() - 1; for i in 0..q.len() { let (a, b) = (q[i], q[j]); if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x { c = !c } j = i } c }
/// A hand held the axe: edges wander by a few thousandths, slowly, so nothing is ruler-straight at 400 px and nothing shows at 28.
fn hand(p: Vec2) -> Vec2 { let f = |a: f32, b: f32, s: f32| ((p.x * a + s).sin() + (p.y * b + s * 1.7).sin() + ((p.x + p.y) * (a + b) * 0.8 + s * 2.3).sin()) / 3.0; p + vec2(f(7.0, 9.0, 1.3), f(8.0, 6.0, 4.1)) * 0.0055 }
fn path(k: &[K]) -> Vec<Vec2> {
    let n = k.len(); let v = |i: usize| vec2(k[i % n].0, k[i % n].1); let mut raw = vec![];
    for i in 0..n { let (p, a, b, r) = (v(i), v(i + n - 1), v(i + 1), k[i].2); if r == 0.0 { raw.push(p); continue }
        let t = r.abs(); let (da, db) = ((a - p).normalize_or_zero(), (b - p).normalize_or_zero()); let (s, e) = (p + da * t.min((a - p).length() * 0.98), p + db * t.min((b - p).length() * 0.98)); raw.push(s);
        if r > 0.0 { let (c1, c2) = (s.lerp(p, 0.62), e.lerp(p, 0.62)); for j in 1..12 { let t = j as f32 / 12.0; let u = 1.0 - t; raw.push(s * u * u * u + c1 * 3.0 * u * u * t + c2 * 3.0 * u * t * t + e * t * t * t) } } raw.push(e) }
    let mut out = vec![]; for i in 0..raw.len() { let (a, b) = (raw[i], raw[(i + 1) % raw.len()]); let m = ((b - a).length() / 0.05).ceil().max(1.0) as usize; for j in 0..m { out.push(hand(a.lerp(b, j as f32 / m as f32))) } } out
}

// Stem at the foot and at the head, thin bar, overshoot of round shapes.
const S: f32 = 0.268; const ST: f32 = 0.240; const T: f32 = 0.172; const O: f32 = 0.014;
/// Upright from x, foot flat, head chiselled up to the right.
fn stem(x: f32) -> [K; 4] { [(x, 0., 0.), (x + S, 0., 0.), (x + S - 0.012, 1.0, 0.), (x + S - 0.012 - ST, 0.945, 0.)] }
/// Outside of a round letter: the slant sharpens lower left and upper right, so those take more off.
fn round(w: f32) -> [K; 4] { [(0., -O, 0.27), (w, -O, 0.21), (w, 1. + O, -0.185), (0., 1. + O, 0.21)] }
fn slot(x0: f32, y0: f32, x1: f32, y1: f32) -> [K; 4] { [(x0, y0, 0.065), (x1, y0, 0.05), (x1, y1, -0.045), (x0, y1, 0.05)] }
fn shape(g: &str) -> Shape {
    let s = Shape::default; let w = 0.675; let far = 1.4;
    match g {
        "A" => s().add(&[(-0.01, 0., 0.), (0.79, 0., 0.), (0.60, 1., -0.05), (0.205, 1., 0.)]).cut(&[(0.255, -0.3, 0.), (0.285, 0.185, 0.), (0.498, 0.185, 0.), (0.515, -0.3, 0.)]).cut(&[(0.312, 0.345, 0.), (0.478, 0.345, 0.), (0.425, 0.77, 0.03), (0.382, 0.77, 0.03)]),
        "B" => s().add(&[(0., 0., 0.), (w + 0.01, 0., 0.20), (w + 0.01, 0.565, 0.15), (0., 0.565, 0.)]).add(&[(0., 0.45, 0.), (w - 0.03, 0.45, 0.14), (w - 0.03, 1., -0.15), (0., 1., 0.)]).cut(&slot(S, T, w - 0.225, 0.415)).cut(&slot(S - 0.005, 0.60, w - 0.25, 0.835)),
        "C" => s().add(&round(w - 0.01)).cut(&slot(S, T, w - 0.245, 1. - T)).cut(&[(w - 0.26, 0.40, 0.), (far, 0.27, 0.), (far, 0.76, 0.), (w - 0.26, 0.61, 0.)]),
        "D" => s().add(&[(0., 0., 0.), (w + 0.005, 0., 0.23), (w + 0.005, 1., -0.20), (0., 1., 0.)]).cut(&slot(S, T, w - 0.25, 1. - T)),
        "E" => s().add(&[(0., 0., 0.), (0.575, 0., 0.), (0.605, T + 0.015, 0.), (S, T + 0.01, 0.), (S - 0.003, 0.41, 0.), (0.515, 0.41, 0.), (0.535, 0.578, 0.), (S - 0.008, 0.578, 0.), (S - 0.01, 1. - T, 0.), (0.575, 1. - T, 0.), (0.61, 1., 0.), (0., 1., 0.)]),
        "E~" => s().add(&[(0., 0., 0.), (0.60, 0., 0.), (0.615, T + 0.015, 0.), (S, T + 0.01, 0.), (S - 0.003, 0.425, 0.), (0.485, 0.425, 0.), (0.51, 0.59, 0.), (S - 0.008, 0.59, 0.), (S - 0.01, 1. - T, 0.), (0.545, 1. - T, 0.), (0.575, 1., 0.), (0., 1., 0.)]),
        "F" => s().add(&[(0., 0., 0.), (S, 0., 0.), (S - 0.003, 0.375, 0.), (0.505, 0.375, 0.), (0.53, 0.548, 0.), (S - 0.008, 0.548, 0.), (S - 0.01, 1. - T, 0.), (0.565, 1. - T, 0.), (0.60, 1., 0.), (0., 1., 0.)]),
        "G" => s().add(&round(w)).cut(&slot(S, T, w - 0.24, 1. - T)).cut(&[(w - 0.26, 0.50, 0.), (far, 0.50, 0.), (far, 0.76, 0.), (w - 0.26, 0.64, 0.)]).add(&[(0.375, 0.365, 0.), (w, 0.365, 0.), (w, 0.535, 0.), (0.395, 0.535, 0.)]),
        "H" => s().add(&stem(0.)).add(&stem(0.445)).add(&[(0.1, 0.405, 0.), (0.6, 0.405, 0.), (0.6, 0.580, 0.), (0.1, 0.580, 0.)]),
        "I" => s().add(&stem(0.)),
        "J" => s().add(&[(0., -O, 0.24), (0.55, -O, 0.21), (0.55, 1., 0.), (0.55 - ST, 0.945, 0.), (0.285, 0.165, 0.06), (0.235, 0.165, 0.045), (0.24, 0.335, 0.), (0., 0.31, 0.)]),
        "K" => s().add(&stem(0.)).add(&[(0.18, 0.36, 0.), (0.36, 0.36, 0.), (0.775, 1., 0.), (0.475, 1., 0.), (0.18, 0.56, 0.)]).add(&[(0.27, 0.56, 0.), (0.47, 0.66, 0.), (0.79, 0., 0.), (0.485, 0., 0.)]),
        "L" => s().add(&[(0., 0., 0.), (0.545, 0., 0.), (0.575, T + 0.02, 0.), (S, T + 0.012, 0.), (S - 0.012, 1., 0.), (S - 0.012 - ST, 0.945, 0.)]),
        "L~" => s().add(&[(0., 0., 0.), (0.515, 0., 0.), (0.575, T + 0.035, 0.), (S, T + 0.012, 0.), (S - 0.012, 0.975, 0.), (S - 0.012 - ST, 1.0, 0.)]),
        "M" => s().add(&[(0., 0., 0.), (0.235, 0., 0.), (0.23, 1., 0.), (0.012, 1., 0.)]).add(&[(0.695, 0., 0.), (0.95, 0., 0.), (0.938, 1., 0.), (0.70, 1., 0.)]).add(&[(0.012, 1., 0.), (0.285, 1., 0.), (0.475, 0.50, 0.), (0.665, 1., 0.), (0.938, 1., 0.), (0.565, 0.09, 0.), (0.375, 0.09, 0.)]),
        "N" => s().add(&[(0., 0., 0.), (0.24, 0., 0.), (0.225, 1., 0.), (0.012, 1., 0.)]).add(&[(0.49, 0., 0.), (0.715, 0., 0.), (0.703, 1., 0.), (0.475, 0.945, 0.)]).add(&[(0.012, 1., 0.), (0.262, 1., 0.), (0.715, 0., 0.), (0.455, 0., 0.)]),
        "N~" => s().add(&[(0., 0., 0.), (0.24, 0., 0.), (0.225, 1., 0.), (0.012, 1., 0.)]).add(&[(0.49, 0., 0.), (0.715, 0., 0.), (0.703, 0.965, 0.), (0.475, 1.0, 0.)]).add(&[(0.012, 1., 0.), (0.25, 1., 0.), (0.715, 0., 0.), (0.47, 0., 0.)]),
        "O" => s().add(&round(w + 0.01)).cut(&slot(S - 0.005, T, w - 0.25, 1. - T)),
        "O~" => s().add(&[(0., -O, 0.24), (w - 0.005, -O, 0.24), (w - 0.005, 1. + O, -0.215), (0., 1. + O, 0.19)]).cut(&slot(S - 0.005, T + 0.01, w - 0.265, 1. - T + 0.008)),
        "P" => s().add(&[(0., 0., 0.), (S, 0., 0.), (S, 0.345, 0.), (w, 0.345, 0.19), (w, 1., -0.17), (0., 1., 0.)]).cut(&slot(S - 0.004, 0.515, w - 0.25, 1. - T)),
        "Q" => s().add(&round(w + 0.01)).cut(&slot(S - 0.005, T, w - 0.25, 1. - T)).add(&[(0.36, 0.25, 0.), (0.56, 0.25, 0.), (0.80, -0.115, 0.), (0.545, -0.115, 0.)]),
        "R" => s().add(&[(0., 0., 0.), (S, 0., 0.), (S, 0.375, 0.), (w, 0.375, 0.16), (w, 1., -0.17), (0., 1., 0.)]).cut(&slot(S - 0.004, 0.535, w - 0.25, 1. - T)).add(&[(0.30, 0.42, 0.), (0.555, 0.46, 0.), (0.735, 0., 0.), (0.445, 0., 0.)]),
        "R~" => s().add(&[(0., 0., 0.), (S, 0., 0.), (S, 0.39, 0.), (w - 0.01, 0.39, 0.17), (w - 0.01, 1., -0.19), (0., 1., 0.)]).cut(&slot(S - 0.004, 0.55, w - 0.26, 1. - T)).add(&[(0.31, 0.44, 0.), (0.55, 0.47, 0.), (0.755, 0.035, 0.), (0.70, 0., 0.), (0.455, 0., 0.)]),
        "S" | "S~" => { let (w, m) = if g == "S" { (0.645, 0.) } else { (0.63, 0.012) }; s().add(&[(0., 1. + O, 0.20), (w, 1. + O, -0.165), (w, 0.695, 0.), (w - 0.25, 0.672, 0.), (w - 0.25, 1. - T, 0.045), (0.255, 1. - T, 0.055), (0.255, 0.655 - m, 0.05), (w + 0.005, 0.548 - m, 0.19), (w + 0.005, -O, 0.21), (0., -O, 0.25), (0., 0.30, 0.), (0.252, 0.325, 0.), (0.252, T, 0.05), (w - 0.255, T, 0.055), (w - 0.255, 0.345 - m, 0.05), (0., 0.452 - m, 0.19)]) }
        "T" => s().add(&[(0., 1. - T - 0.012, 0.), (0.215, 1. - T, 0.), (0.205, 0., 0.), (0.205 + S, 0., 0.), (0.205 + S - 0.01, 1. - T, 0.), (0.66, 1. - T, 0.), (0.69, 1., 0.), (0.018, 1., 0.)]),
        "T~" => s().add(&[(0.01, 1. - T, 0.), (0.205, 1. - T, 0.), (0.195, 0., 0.), (0.195 + S, 0., 0.), (0.195 + S - 0.01, 1. - T, 0.), (0.655, 1. - T - 0.018, 0.), (0.67, 1., 0.), (0.0, 1., 0.)]),
        "U" => s().add(&[(0., -O, 0.27), (w + 0.01, -O, 0.215), (w, 1., 0.), (w - ST, 0.945, 0.), (w - 0.25, T, 0.06), (S, T, 0.065), (S - 0.012, 1., 0.), (S - 0.012 - ST, 0.945, 0.)]),
        "V" => s().add(&[(0., 1., 0.), (0.268, 1., 0.), (0.385, 0.30, 0.), (0.515, 1., 0.), (0.765, 1., 0.), (0.535, 0., 0.), (0.225, 0., 0.)]),
        "W" => s().add(&[(0., 1., 0.), (0.25, 1., 0.), (0.32, 0.32, 0.), (0.425, 0.93, 0.), (0.645, 0.93, 0.), (0.735, 0.32, 0.), (0.835, 1., 0.), (1.065, 1., 0.), (0.885, 0., 0.), (0.615, 0., 0.), (0.525, 0.52, 0.), (0.435, 0., 0.), (0.165, 0., 0.)]),
        "X" => s().add(&[(-0.015, 0., 0.), (0.262, 0., 0.), (0.765, 1., 0.), (0.495, 1., 0.)]).add(&[(0.01, 1., 0.), (0.295, 1., 0.), (0.785, 0., 0.), (0.485, 0., 0.)]),
        "Y" => s().add(&[(0., 1., 0.), (0.275, 1., 0.), (0.385, 0.625, 0.), (0.505, 1., 0.), (0.76, 1., 0.), (0.518, 0.39, 0.), (0.522, 0., 0.), (0.255, 0., 0.), (0.258, 0.39, 0.)]),
        "Z" => s().add(&[(0.01, 1., 0.), (0.63, 1., 0.), (0.63, 0.80, 0.), (0.305, T + 0.01, 0.), (0.61, T + 0.01, 0.), (0.59, 0., 0.), (0., 0., 0.), (0., 0.205, 0.), (0.325, 1. - T, 0.), (0.035, 1. - T, 0.)]),
        "0" => s().add(&round(0.655)).cut(&slot(0.258, T, 0.405, 1. - T)),
        "0~" => s().add(&[(0., -O, 0.24), (0.645, -O, 0.235), (0.645, 1. + O, -0.21), (0., 1. + O, 0.19)]).cut(&slot(0.258, T + 0.01, 0.395, 1. - T + 0.008)),
        "1" => s().add(&[(0., 0.655, 0.), (0.15, 0.735, 0.), (0.145, 0., 0.), (0.145 + S, 0., 0.), (0.145 + S - 0.012, 1., 0.), (0.225, 1., 0.), (0.0, 0.84, 0.)]),
        "1~" => s().add(&[(0.015, 0.635, 0.), (0.15, 0.715, 0.), (0.145, 0., 0.), (0.145 + S, 0., 0.), (0.145 + S - 0.012, 0.975, 0.), (0.215, 1., 0.), (0.0, 0.81, 0.)]),
        "2" => s().add(&[(0., 1. + O, 0.20), (0.63, 1. + O, -0.17), (0.63, 0.515, 0.10), (0.335, T + 0.02, 0.), (0.615, T + 0.02, 0.), (0.60, 0., 0.), (0., 0., 0.), (0., 0.215, 0.), (0.378, 0.575, 0.045), (0.378, 1. - T, 0.045), (0.25, 1. - T, 0.045), (0.25, 0.675, 0.), (0., 0.645, 0.)]),
        "3" => s().add(&[(0., 1. + O, 0.20), (0.62, 1. + O, -0.155), (0.62, 0.53, 0.10), (0.57, 0.508, 0.), (0.638, 0.475, 0.10), (0.638, -O, 0.21), (0., -O, 0.25), (0., 0.305, 0.), (0.25, 0.33, 0.), (0.25, T, 0.045), (0.385, T, 0.045), (0.385, 0.42, 0.05), (0.195, 0.42, 0.), (0.195, 0.588, 0.), (0.372, 0.588, 0.05), (0.372, 1. - T, 0.04), (0.25, 1. - T, 0.045), (0.25, 0.70, 0.), (0., 0.68, 0.)]),
        "4" => s().add(&[(0., 0.16, 0.), (0., 0.36, 0.), (0.265, 1., 0.), (0.585, 1., 0.), (0.59, 0.335, 0.), (0.69, 0.335, 0.), (0.67, 0.16, 0.), (0.59, 0.16, 0.), (0.592, 0., 0.), (0.335, 0., 0.), (0.337, 0.16, 0.)]).cut(&[(0.205, 0.335, 0.), (0.337, 0.335, 0.), (0.337, 0.66, 0.)]),
        "5" => s().add(&[(0.03, 1., 0.), (0.615, 1., 0.), (0.585, 1. - T - 0.01, 0.), (0.255, 1. - T - 0.01, 0.), (0.252, 0.635, 0.), (0.64, 0.635, 0.20), (0.64, -O, 0.21), (0., -O, 0.25), (0., 0.285, 0.), (0.25, 0.31, 0.), (0.25, T, 0.045), (0.385, T, 0.05), (0.385, 0.462, 0.05), (0.01, 0.462, 0.)]),
        "6" => s().add(&[(0., 1. + O, 0.21), (0.645, 1. + O, -0.17), (0.645, 0.70, 0.), (0.392, 0.675, 0.), (0.392, 1. - T, 0.045), (0.258, 1. - T, 0.05), (0.258, 0.61, 0.), (0.65, 0.61, 0.17), (0.65, -O, 0.21), (0., -O, 0.27)]).cut(&slot(0.258, T, 0.392, 0.445)),
        "7" => s().add(&[(0.01, 1., 0.), (0.61, 1., 0.), (0.61, 0.775, 0.), (0.335, 0., 0.), (0.055, 0., 0.), (0.34, 1. - T - 0.01, 0.), (0.035, 1. - T - 0.01, 0.)]),
        "8" => s().add(&[(0.018, 0.455, 0.12), (0.625, 0.455, 0.12), (0.625, 1. + O, -0.17), (0.018, 1. + O, 0.19)]).add(&[(0., -O, 0.25), (0.65, -O, 0.21), (0.65, 0.555, 0.13), (0., 0.555, 0.12)]).cut(&slot(0.26, T - 0.01, 0.392, 0.418)).cut(&slot(0.262, 0.592, 0.378, 1. - T + 0.008)),
        "9" => s().add(&[(0., 1. + O, 0.21), (0.65, 1. + O, -0.18), (0.65, -O, 0.21), (0.005, -O, 0.25), (0.005, 0.30, 0.), (0.255, 0.325, 0.), (0.255, T, 0.045), (0.392, T, 0.05), (0.392, 0.39, 0.), (0., 0.39, 0.17)]).cut(&slot(0.258, 0.555, 0.392, 1. - T)),
        "." => s().add(&[(0., 0., 0.), (0.245, 0., 0.), (0.245, 0.235, -0.06), (0., 0.235, 0.)]), "," => s().add(&[(0., 0., 0.), (0.07, 0., 0.), (0.0, -0.17, 0.), (0.13, -0.17, 0.), (0.25, 0.05, 0.), (0.25, 0.235, -0.06), (0., 0.235, 0.)]),
        "'" => s().add(&[(0.045, 0.62, 0.), (0.185, 0.62, 0.), (0.245, 1., 0.), (0., 1., 0.)]), "!" => s().add(&[(0.05, 0.315, 0.), (0.225, 0.315, 0.), (0.285, 1., 0.), (0., 0.945, 0.)]).add(&[(0.015, 0., 0.), (0.26, 0., 0.), (0.26, 0.225, -0.06), (0.015, 0.225, 0.)]),
        "?" => s().add(&[(0., 1. + O, 0.20), (0.60, 1. + O, -0.17), (0.60, 0.545, 0.10), (0.415, 0.42, 0.), (0.41, 0.315, 0.), (0.175, 0.315, 0.), (0.175, 0.505, 0.), (0.35, 0.60, 0.04), (0.35, 1. - T, 0.045), (0.245, 1. - T, 0.045), (0.245, 0.69, 0.), (0., 0.665, 0.)]).add(&[(0.17, 0., 0.), (0.415, 0., 0.), (0.415, 0.225, -0.06), (0.17, 0.225, 0.)]),
        "-" => s().add(&[(0., 0.375, 0.), (0.30, 0.375, 0.), (0.325, 0.565, 0.), (0.01, 0.565, 0.)]), ":" => s().add(&[(0., 0.03, 0.), (0.235, 0.03, 0.), (0.235, 0.26, -0.06), (0., 0.26, 0.)]).add(&[(0., 0.52, 0.), (0.235, 0.52, 0.), (0.235, 0.75, -0.06), (0., 0.75, 0.)]),
        "/" => s().add(&[(0., -0.08, 0.), (0.2, -0.08, 0.), (0.42, 1.06, 0.), (0.22, 1.06, 0.)]), "+" => s().add(&[(0., 0.355, 0.), (0.195, 0.355, 0.), (0.195, 0.15, 0.), (0.395, 0.15, 0.), (0.395, 0.355, 0.), (0.59, 0.355, 0.), (0.60, 0.535, 0.), (0.395, 0.535, 0.), (0.395, 0.755, 0.), (0.195, 0.735, 0.), (0.195, 0.535, 0.), (0.01, 0.535, 0.)]),
        "×" => s().add(&[(0., 0.17, 0.), (0.13, 0.06, 0.), (0.53, 0.56, 0.), (0.39, 0.68, 0.)]).add(&[(0.01, 0.56, 0.), (0.14, 0.68, 0.), (0.53, 0.17, 0.), (0.39, 0.06, 0.)]),
        "&" => s().add(&[(0.05, 1. + O, 0.18), (0.57, 1. + O, -0.15), (0.57, 0.60, 0.12), (0.45, 0.52, 0.), (0.80, 0.0, 0.), (0.50, 0., 0.), (0.47, 0.05, 0.), (0.40, -O, 0.05), (0., -O, 0.24), (0., 0.50, 0.12), (0.10, 0.56, 0.), (0.05, 0.64, 0.05)]).cut(&slot(0.25, 0.155, 0.37, 0.41)).cut(&slot(0.275, 0.66, 0.365, 0.86)).add(&[(0.60, 0.22, 0.), (0.80, 0.42, 0.), (0.62, 0.42, 0.), (0.52, 0.30, 0.)]),
        "%" => s().add(&[(0., 0.50, 0.12), (0.36, 0.50, 0.11), (0.36, 1. + O, -0.10), (0., 1. + O, 0.11)]).cut(&slot(0.135, 0.61, 0.225, 0.90)).add(&[(0.54, -O, 0.12), (0.90, -O, 0.11), (0.90, 0.50, -0.10), (0.54, 0.50, 0.11)]).cut(&slot(0.675, 0.095, 0.765, 0.385)).add(&[(0.17, 0., 0.), (0.33, 0., 0.), (0.73, 1., 0.), (0.57, 1., 0.)]),
        _ => s(),
    }
}

#[derive(Clone, Copy, Default, Debug)] pub struct Glyph { /// quad relative to the pen on the baseline, y down, cap heights
    pub off: [f32; 2], pub size: [f32; 2], pub uv: [f32; 4] }
#[derive(Default)]
pub struct Disp { pub glyphs: Vec<Glyph>, /// pen distance from glyph a to glyph b
    pub(crate) step: Vec<f32>, pub(crate) wide: Vec<f32> }
/// Width of the 0..1 distance range in cap heights.
pub const RANGE: f32 = 2.0 * SPREAD / CAP_PX;
const BANDS: usize = 40;
struct Cell { w: usize, h: usize, off: [f32; 2], px: Vec<u8>, left: [f32; BANDS], right: [f32; BANDS] }
fn raster(g: &str) -> Cell {
    let s = shape(g); let mut segs: Vec<[Vec2; 2]> = vec![]; let lean = |p: Vec2| vec2(p.x + p.y * SLANT, p.y);
    // keep only the pieces of all contours that really separate inside from outside
    for (_, q) in &s.ops { for i in 0..q.len() { let (a, b) = (q[i], q[(i + 1) % q.len()]); let m = ((b - a).length() / 0.012).ceil().max(1.0) as usize; for j in 0..m { let (u, v) = (a.lerp(b, j as f32 / m as f32), a.lerp(b, (j + 1) as f32 / m as f32)); let c = (u + v) * 0.5; let n = (v - u).perp().normalize_or_zero() * 0.0012; if s.inside(c + n) != s.inside(c - n) { segs.push([lean(u), lean(v)]) } } } }
    let (mut lo, mut hi) = (Vec2::splat(9.0), Vec2::splat(-9.0)); for e in &segs { for p in e { lo = lo.min(*p); hi = hi.max(*p) } } if segs.is_empty() { lo = Vec2::ZERO; hi = Vec2::ZERO }
    let pad = (SPREAD + 1.0) / CAP_PX; let o = ((lo - pad) * CAP_PX).floor(); let e = ((hi + pad) * CAP_PX).ceil(); let (w, h) = ((e.x - o.x) as usize, (e.y - o.y) as usize); let mut px = vec![0u8; w * h];
    for j in 0..h { for i in 0..w { let p = (o + vec2(i as f32 + 0.5, (h - 1 - j) as f32 + 0.5)) / CAP_PX; let mut d = f32::MAX; for [a, b] in &segs { let ab = *b - *a; let t = ((p - *a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0); d = d.min((p - *a - ab * t).length_squared()) }
        let d = d.sqrt() * CAP_PX * if s.inside(vec2(p.x - p.y * SLANT, p.y)) { 1.0 } else { -1.0 }; px[j * w + i] = ((0.5 + d / (2.0 * SPREAD)) * 255.0 + 0.5).clamp(0.0, 255.0) as u8 } }
    let (mut left, mut right) = ([f32::INFINITY; BANDS], [f32::NEG_INFINITY; BANDS]); for e in &segs { for p in e { let b = ((p.y + 0.1) / 1.2 * BANDS as f32) as isize; let x = p.x - p.y * SLANT; for b in [b - 1, b, b + 1] { if (0..BANDS as isize).contains(&b) { let b = b as usize; left[b] = left[b].min(x); right[b] = right[b].max(x) } } } }
    Cell { w, h, off: [o.x / CAP_PX, -(o.y + h as f32) / CAP_PX], px, left, right }
}
/// Pen step that gives the two shapes the same white between them as every other pair: open areas count only to a limit, and nothing comes closer than a hair.
fn fit_pair(a: &Cell, b: &Cell) -> f32 {
    const WHITE: f32 = 0.062; const DEEP: f32 = 0.17; const NEAR: f32 = 0.030; let own = a.right.iter().copied().filter(|v| v.is_finite()).fold(0.0, f32::max); let (mut lo, mut hi) = (own * 0.62, 2.0f32); // no letter slides further than a third under its neighbour
   
    let gaps = |x: f32| { let (mut s, mut n, mut least) = (0.0, 0, f32::MAX); for i in 0..BANDS { let (r, l) = (a.right[i], b.left[i]); if !r.is_finite() && !l.is_finite() { continue } let g = if r.is_finite() && l.is_finite() { x - r + l } else { 9.0 }; least = least.min(g); s += g.clamp(-0.2, DEEP); n += 1 } (s / n.max(1) as f32, least) };
    for _ in 0..24 { let m = (lo + hi) * 0.5; let (g, least) = gaps(m); if g < WHITE || least < NEAR { lo = m } else { hi = m } } hi
}
/// Draw the face and put it below what `px` already holds.
pub(crate) fn append(w: u32, h: &mut u32, px: &mut Vec<u8>) -> Disp {
    if w < 300 { return Disp::default() } let cells: Vec<Cell> = SET.par_iter().map(|g| raster(g)).collect(); let w = w as usize; let mut order: Vec<usize> = (0..cells.len()).collect(); order.sort_by_key(|&i| std::cmp::Reverse(cells[i].h));
    let (mut x, mut y, mut row) = (1usize, *h as usize + 1, 0usize); let mut at = vec![(0, 0); cells.len()]; for &i in &order { let c = &cells[i]; if x + c.w + 1 > w { x = 1; y += row + 1; row = 0 } at[i] = (x, y); x += c.w + 1; row = row.max(c.h) }
    let nh = (y + row + 1).next_multiple_of(64); px.resize(w * nh, 0);
    let glyphs = cells.iter().zip(&at).map(|(c, &(x, y))| { for j in 0..c.h { px[(y + j) * w + x..][..c.w].copy_from_slice(&c.px[j * c.w..][..c.w]) } Glyph { off: c.off, size: [c.w as f32 / CAP_PX, c.h as f32 / CAP_PX], uv: [x as f32 / w as f32, y as f32 / nh as f32, (x + c.w) as f32 / w as f32, (y + c.h) as f32 / nh as f32] } }).collect(); *h = nh as u32;
    let step = (0..cells.len() * cells.len()).into_par_iter().map(|i| fit_pair(&cells[i / cells.len()], &cells[i % cells.len()])).collect(); let wide = cells.iter().map(|c| c.right.iter().copied().filter(|v| v.is_finite()).fold(0.0, f32::max)).collect(); Disp { glyphs, step, wide }
}

fn index(c: char, alt: bool) -> Option<usize> { let c = match c { '’' => '\'', '–' | '—' => '-', c => c.to_uppercase().next().unwrap_or(c) }; let find = |alt: bool| SET.iter().position(|g| { let mut i = g.chars(); i.next() == Some(c) && i.next().is_some() == alt }); if alt { find(true).or_else(|| find(false)) } else { find(false) } }
/// True when every letter of `s` is in the face; names of players may not be.
pub fn can(s: &str) -> bool { s.chars().all(|c| c == ' ' || index(c, false).is_some()) }
impl Disp {
    /// Calls `f(glyph, pen x)` in cap heights and returns the width. Letters the face does not have leave a gap.
    pub fn layout(&self, s: &str, track: f32, mut f: impl FnMut(usize, f32)) -> f32 {
        let n = SET.len(); if self.glyphs.len() != n { return 0.0 } let mut x = 0.0f32; let mut prev: Option<(usize, char, bool)> = None; let mut end = 0.0f32;
        for c in s.chars() { let same = prev.is_some_and(|p| p.1 == c && !p.2); let Some(i) = index(c, same) else { x = x.max(end) + SPACE + track.max(0.0) * 1.5; prev = None; continue }; if let Some(p) = prev { x += self.step[p.0 * n + i] + track } f(i, x); end = x + self.wide[i]; prev = Some((i, c, same)) }
        end
    }
}

/// How a line of the moment face is made. Sizes are cap heights in design units.
#[derive(Clone, Copy)]
pub struct Style { pub cap: f32, /// upper and lower colour of the front
    pub top: Col, pub bot: Col, /// colour of the side, seen below and to the right
    pub side: Col, /// length of the side, and width of the ink line round everything, in cap heights
    pub deep: f32, pub line: f32, /// 0 fresh .. 1 worn paint
    pub wear: f32, /// 0 = not there yet, 1 = painted from left to right with a torn edge
    pub reveal: f32, /// where a streak of light stands, in widths of the line; outside 0..1 = none
    pub shine: f32, pub track: f32, /// strength of the soft shadow on whatever is behind
    pub shadow: f32, pub alpha: f32 }
impl Style {
    const fn of(cap: f32, top: Col, bot: Col, side: Col) -> Style { Style { cap, top, bot, side, deep: 0.055, line: 0.030, wear: 0.55, reveal: 1.0, shine: -1.0, track: 0.0, shadow: 0.55, alpha: 1.0 } }
    /// cream over ink
    pub const fn cream(cap: f32) -> Style { Style::of(cap, hex(0xFFFBF0), hex(0xE6D6B4), hex(0x131C33)) }
    /// a loss, a blow
    pub const fn coral(cap: f32) -> Style { Style::of(cap, hex(0xFF8A63), hex(0xE2482C), hex(0x4A1322)) }
    /// a win
    pub const fn gold(cap: f32) -> Style { Style::of(cap, hex(0xFFE08A), hex(0xE8982A), hex(0x4C2412)) }
    /// one flat rarity colour, kept bright at the head
    pub fn tint(cap: f32, c: Col) -> Style { Style::of(cap, mix(c, pal::WHITE, 0.30), mix(c, pal::DEEP, 0.10), mix(c, pal::DEEP, 0.78)) }
    pub fn wear(mut self, w: f32) -> Style { self.wear = w; self } pub fn a(mut self, a: f32) -> Style { self.alpha *= a.clamp(0.0, 1.0); self } pub fn reveal(mut self, r: f32) -> Style { self.reveal = r; self } pub fn shine(mut self, s: f32) -> Style { self.shine = s; self } pub fn track(mut self, t: f32) -> Style { self.track = t; self }
}
/// What motion does to one letter: offset in cap heights, scale about its foot, turn, opacity.
#[derive(Clone, Copy)] pub struct Pose { pub off: Vec2, pub scale: Vec2, pub turn: f32, pub a: f32 }
impl Pose { pub const REST: Pose = Pose { off: Vec2::ZERO, scale: Vec2::ONE, turn: 0.0, a: 1.0 }; }

/// Small lines get air between the letters: nothing above 60 px, 0.06 cap heights at 20.
fn air(cap_px: f32) -> f32 { ((60.0 - cap_px) / 40.0).clamp(0.0, 1.0) * 0.06 }
pub fn width(p: &Painter, s: Style, t: &str) -> f32 { p.font.disp.layout(t, s.track + air(s.cap * p.u), |_, _| {}) * s.cap }
/// Draw `t` with its left foot at (x, y) on the baseline. Every letter is asked for its pose. Returns the width.
pub fn line(p: &mut Painter, s: Style, x: f32, y: f32, t: &str, pose: impl Fn(usize) -> Pose) -> f32 {
    let f = p.font; let d = &f.disp; let mut run: Vec<(usize, f32)> = Vec::with_capacity(t.len()); let w = d.layout(t, s.track + air(s.cap * p.u), |g, x| run.push((g, x))); let all = p.alpha * s.alpha; if run.is_empty() || all <= 0.0 { return w * s.cap }
    let u = p.u; let cap = s.cap * u; let range = RANGE * cap; let seed = (t.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 97) as f32;
    // the field reaches 0.14 cap heights; the ink line of a small text stays at least a pixel wide
    let rim = (s.line.max(1.1 / cap) / RANGE).min(0.42); let deep = s.deep * cap; let steps = ((deep / 1.6).ceil() as usize).clamp(1, 12); let out = &mut *p.out;
    let mut pass = |shift: Vec2, top: Col, bot: Col, ex: [f32; 4]| for (n, &(g, gx)) in run.iter().enumerate() {
        let q = pose(n); if q.a <= 0.003 { continue } let g = &d.glyphs[g]; let foot = vec2(gx + g.size[0] * 0.5 + g.off[0], 0.0); let (sn, cs) = q.turn.sin_cos(); let mut v = [UiVertex { pos: [0.0; 2], uv: [0.0; 2], color: [0; 4], mode: 3, rect: [0.0; 4], extra: ex }; 4];
        for (k, (a, b)) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)].into_iter().enumerate() { let l = vec2(gx + g.off[0] + g.size[0] * a, g.off[1] + g.size[1] * b); let r = (l - foot) * q.scale; let r = vec2(r.x * cs - r.y * sn, r.x * sn + r.y * cs) + foot + q.off; let at = vec2(x, y) * u + r * cap + shift; v[k].pos = [at.x, at.y]; v[k].uv = [g.uv[0] + (g.uv[2] - g.uv[0]) * a, g.uv[1] + (g.uv[3] - g.uv[1]) * b];
            // colours run over the cap height, not over the padded quad
            v[k].color = fade(mix(top, bot, l.y + 1.0), all * q.a); v[k].rect = [l.x + seed, l.y, (range * q.scale.x.abs().min(q.scale.y.abs())).max(1.0), if s.reveal >= 1.0 { 2.0 } else { s.reveal * (w + 1.0) - (l.x + l.y * SLANT) }] }
        quad(out, v);
    };
    if s.shadow > 0.0 { let c = fade(pal::DEEP, s.shadow); pass(vec2(deep * 0.9, deep * 1.25 + cap * 0.02), c, c, [rim, 0.0, -2.0, 0.0]) }
    for i in (0..=steps).rev() { let k = i as f32 / steps as f32; let c = mix(s.side, pal::DEEP, 0.15 + 0.60 * k); pass(vec2(deep * 0.62, deep) * k, c, c, [rim, 0.0, -1.0, 0.0]) }
    pass(Vec2::ZERO, s.top, s.bot, [0.0, if (0.0..=1.0).contains(&s.shine) { s.shine * (w + 0.8) - 0.4 + seed } else { -99.0 }, s.wear, seed]); w * s.cap
}
/// Four corners as two triangles, on the font texture.
pub(crate) fn quad(o: &mut UiDrawList, v: [UiVertex; 4]) {
    match o.cmds.last_mut() { Some(c) if c.scissor.is_none() && matches!(c.tex, UiTex::Font | UiTex::None) => { c.tex = UiTex::Font; c.count += 6 } _ => o.cmds.push(UiCmd { tex: UiTex::Font, first: o.verts.len() as u32, count: 6, scissor: None }) }
    o.verts.extend_from_slice(&[v[0], v[1], v[2], v[0], v[2], v[3]]);
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn every_letter_has_a_body_and_pairs_are_sane() { let (mut h, mut px) = (0, vec![]); let d = append(1024, &mut h, &mut px); assert_eq!(px.len(), 1024 * h as usize); for (i, g) in d.glyphs.iter().enumerate() { assert!(g.size[0] > 0.3 && d.wide[i] > 0.1, "{}", SET[i]) }
        for (i, s) in d.step.iter().enumerate() { assert!((0.06..1.6).contains(s), "{}{} {s}", SET[i / SET.len()], SET[i % SET.len()]) } let mut n = vec![]; let w = d.layout("EE L", 0.0, |g, _| n.push(SET[g])); assert_eq!(n, ["E", "E~", "L"]); assert!(w > 1.5); assert!(can("2ND OF 60") && !can("é漢")) }
}
