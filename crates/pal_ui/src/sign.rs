//! The Shoals sign alphabet: wide sturdy capitals with clipped corners, cut on one grid like stencilled survey boards.
//! Drawn here, not taken from a font. Units: cap height = 1, y up. Lower case maps to capitals.
type P = Vec<[f32; 2]>;
/// `add` pieces are joined, `cut` pieces removed.
#[derive(Default)] pub struct Letter { pub w: f32, pub add: Vec<P>, pub cut: Vec<P> }
pub const CAP: f32 = 0.70;
const S: f32 = 0.225; const W: f32 = 0.72; const C: f32 = 0.18; const H: f32 = 0.055; const GAP: f32 = 0.13;
/// Box with clipped corners: tl, tr, br, bl.
fn b(x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 4]) -> P {
    let mut v = vec![]; let mut k = |p: [f32; 2], q: [f32; 2]| { v.push(p); if p != q { v.push(q) } };
    k([x0, y1 - c[0]], [x0 + c[0], y1]); k([x1 - c[1], y1], [x1, y1 - c[1]]); k([x1, y0 + c[2]], [x1 - c[2], y0]); k([x0 + c[3], y0], [x0, y0 + c[3]]); v
}
const N: [f32; 4] = [0.0; 4];
/// A leaning bar of horizontal width `t` from (x0,0) to (x1,1).
fn lean(x0: f32, x1: f32, t: f32) -> P { vec![[x0, 0.], [x1, 1.], [x1 + t, 1.], [x0 + t, 0.]] }
pub fn letter(ch: char) -> Option<Letter> {
    let l = |w: f32, add: Vec<P>, cut: Vec<P>| Some(Letter { w, add, cut }); let hole = |x0, y0, x1, y1| b(x0, y0, x1, y1, [H; 4]); let m = 0.5; let hs = S * 0.5; let o = 0.3;
    match ch.to_ascii_uppercase() {
        'A' => l(W, vec![b(0., 0., W, 1., [0.30, 0., 0., 0.])], vec![b(S, 0.44, W - S, 1. - S, [0.13, 0., 0., 0.]), b(S, -o, W - S, 0.24, N)]),
        'B' => l(W, vec![b(0., 0., W, 0.56, [0., 0.10, C, 0.]), b(0., 0.44, W - 0.04, 1., [0., C, 0.10, 0.])], vec![hole(S, S, W - S, m - hs * 0.8), hole(S, m + hs * 0.8, W - S - 0.04, 1. - S)]),
        'C' => l(W - 0.04, vec![b(0., 0., W - 0.04, 1., [C, C, C, C])], vec![hole(S, S, W - S - 0.04, 1. - S), b(W - S - 0.1, 0.36, W + o, 0.64, N)]),
        'D' => l(W, vec![b(0., 0., W, 1., [0., 0.24, 0.24, 0.])], vec![b(S, S, W - S, 1. - S, [0., 0.09, 0.09, 0.])]),
        'E' => l(0.62, vec![b(0., 0., S, 1., N), b(0., 0., 0.62, S, N), b(0., m - hs, 0.55, m + hs, N), b(0., 1. - S, 0.62, 1., [0., 0.10, 0., 0.])], vec![]),
        'F' => l(0.60, vec![b(0., 0., S, 1., N), b(0., 0.38, 0.52, 0.38 + S, N), b(0., 1. - S, 0.60, 1., [0., 0.10, 0., 0.])], vec![]),
        'G' => l(W, vec![b(0., 0., W, 1., [C, C, 0., C])], vec![hole(S, S, W - S, 1. - S), b(W - S - 0.1, 0.54, W + o, 0.68, N)]).map(|mut g| { g.cut[0] = hole(S, S, W - S, 1. - S); g.add.push(b(0.40, 0.34, W, 0.54, N)); g }),
        'H' => l(W, vec![b(0., 0., S, 1., N), b(W - S, 0., W, 1., [0., 0.10, 0., 0.]), b(0., m - hs, W, m + hs, N)], vec![]),
        'I' => l(S, vec![b(0., 0., S, 1., [0., 0.10, 0., 0.])], vec![]),
        'J' => l(0.60, vec![b(0., 0., 0.60, 1., [0., 0.10, C, C])], vec![b(S, S, 0.60 - S, 1. + o, [0., 0., H, H]), b(-o, 0.38, S, 1. + o, N)]),
        'K' => l(W, vec![b(0., 0., S, 1., N), vec![[S - 0.02, 0.40], [W - 0.28, 1.], [W, 1.], [0.30, 0.42]], vec![[0.26, 0.60], [0.42, 0.66], [W + 0.03, 0.], [W - 0.26, 0.]], b(S - 0.05, 0.36, 0.38, 0.60, N)], vec![]),
        'L' => l(0.58, vec![b(0., 0., S, 1., [0., 0.10, 0., 0.]), b(0., 0., 0.58, S, N)], vec![]),
        'M' => l(0.94, vec![b(0., 0., S, 1., N), b(0.94 - S, 0., 0.94, 1., N), vec![[0., 1.], [0.26, 1.], [0.47, 0.62], [0.68, 1.], [0.94, 1.], [0.58, 0.28], [0.36, 0.28]]], vec![]),
        'N' => l(0.76, vec![b(0., 0., S, 1., N), b(0.76 - S, 0., 0.76, 1., [0., 0.10, 0., 0.]), vec![[0., 1.], [0.24, 1.], [0.76, 0.], [0.52, 0.]]], vec![]),
        'O' | '0' => l(W, vec![b(0., 0., W, 1., [C; 4])], vec![hole(S, S, W - S, 1. - S)]),
        'P' => l(0.68, vec![b(0., 0., S, 1., N), b(0., 0.34, 0.68, 1., [0., C, C, 0.])], vec![hole(S, 0.34 + S * 0.92, 0.68 - S, 1. - S)]),
        'Q' => l(W, vec![b(0., 0., W, 1., [C, C, 0., C])], vec![hole(S, S, W - S, 1. - S)]).map(|mut q| { q.add.push(vec![[0.34, 0.38], [0.50, 0.38], [0.66, 0.10], [0.50, 0.10]]); q }),
        'R' => l(0.70, vec![b(0., 0., S, 1., N), b(0., 0.36, 0.69, 1., [0., C, C, 0.]), vec![[0.24, 0.42], [0.50, 0.42], [0.73, 0.], [0.46, 0.]]], vec![hole(S, 0.36 + S * 0.9, 0.69 - S, 1. - S)]),
        'S' | '5' => l(0.68, vec![b(0., 0., 0.68, 1., [if ch == '5' { 0. } else { C }, C * 0.6, C, C * 0.6])], vec![b(S, m + hs * 0.95, 0.68 + o, 1. - S, [H, 0., 0., H]), b(-o, S, 0.68 - S, m - hs * 0.95, [0., H, H, 0.])]),
        'T' => l(0.68, vec![b(0., 1. - S, 0.68, 1., [0., 0.10, 0., 0.]), b(0.34 - hs, 0., 0.34 + hs, 1., N)], vec![]),
        'U' => l(W, vec![b(0., 0., W, 1., [0., 0.10, C, C])], vec![b(S, S, W - S, 1. + o, [0., 0., H, H])]),
        'V' => l(0.76, vec![lean(0.25, 0., 0.26), vec![[0.25, 0.], [0.50, 1.], [0.76, 1.], [0.51, 0.]]], vec![]),
        'W' => l(1.06, vec![vec![[0., 1.], [0.23, 1.], [0.32, 0.42], [0.42, 0.80], [0.64, 0.80], [0.74, 0.42], [0.83, 1.], [1.06, 1.], [0.88, 0.], [0.64, 0.], [0.53, 0.42], [0.42, 0.], [0.18, 0.]]], vec![]),
        'X' => l(0.74, vec![lean(0., 0.48, 0.26), lean(0.48, 0., 0.26)], vec![]),
        'Y' => l(0.74, vec![b(0.37 - hs, 0., 0.37 + hs, 0.52, N), vec![[0.26, 0.40], [0., 1.], [0.26, 1.], [0.48, 0.44]], vec![[0.26, 0.44], [0.48, 1.], [0.74, 1.], [0.48, 0.40]]], vec![]),
        'Z' => l(0.68, vec![b(0., 1. - S, 0.68, 1., N), b(0., 0., 0.68, S, N), vec![[0., 0.14], [0.40, 0.90], [0.68, 0.90], [0.28, 0.14]]], vec![]),
        '1' => l(0.42, vec![b(0.42 - S, 0., 0.42, 1., N), vec![[0., 0.66], [0., 0.80], [0.24, 1.], [0.42, 1.], [0.42, 0.66]]], vec![vec![[-0.1, 0.5], [-0.1, 0.72], [0.195, 0.72], [0.195, 0.5]]]),
        '2' => l(0.68, vec![b(0., 0., 0.68, 1., [C * 0.6, C, 0., 0.])], vec![b(-o, m + hs * 0.95, 0.68 - S, 1. - S, [0., H, H, 0.]), b(S, S, 0.68 + o, m - hs * 0.95, [H, 0., 0., 0.])]),
        '3' => l(0.68, vec![b(0., 0., 0.68, 1., [C * 0.6, C, C, C * 0.6])], vec![b(-o, m + hs * 0.9, 0.68 - S, 1. - S, [0., H, H, 0.]), b(-o, S, 0.68 - S, m - hs * 0.9, [0., H, H, 0.]), b(-o, 0.3, 0.16, 0.7, N)]),
        '4' => l(W, vec![b(W - S - 0.05, 0., W - 0.05, 1., N), b(0., 0.22, W, 0.22 + S * 0.92, N), vec![[0., 0.40], [0.30, 1.], [0.54, 1.], [0.24, 0.40]]], vec![]),
        '6' => l(W - 0.02, vec![b(0., 0., W - 0.02, 1., [C, C * 0.6, C, C])], vec![hole(S, S, W - S - 0.02, m - hs * 0.4), b(S, m + hs * 1.2, W + o, 1. - S, [H, 0., 0., 0.])]),
        '7' => l(0.66, vec![b(0., 1. - S, 0.66, 1., N), vec![[0.12, 0.], [0.38, 0.86], [0.66, 0.86], [0.38, 0.]]], vec![]),
        '8' => l(W, vec![b(0., 0., W, 0.56, [0.10, 0.10, C, C]), b(0.02, 0.44, W - 0.02, 1., [C, C, 0.10, 0.10])], vec![hole(S, S, W - S, m - hs * 0.8), hole(S, m + hs * 0.8, W - S, 1. - S)]),
        '9' => l(W - 0.02, vec![b(0., 0., W - 0.02, 1., [C, C, C, C * 0.6])], vec![hole(S, m + hs * 0.4, W - S - 0.02, 1. - S), b(-o, S, W - S - 0.02, m - hs * 1.2, [0., 0., H, 0.])]),
        '.' => l(S, vec![b(0., 0., S, S, N)], vec![]), ',' => l(S, vec![vec![[0., S], [S, S], [S, 0.05], [0.06, -0.18], [0., -0.18]]], vec![]),
        '-' => l(0.40, vec![b(0., m - hs * 0.9, 0.40, m + hs * 0.9, N)], vec![]), ':' => l(S, vec![b(0., 0.08, S, 0.08 + S, N), b(0., 0.62, S, 0.62 + S, N)], vec![]),
        '\'' | '’' => l(0.18, vec![vec![[0., 1.], [0.18, 1.], [0.18, 0.80], [0.04, 0.62], [0., 0.62]]], vec![]), '&' | ' ' => l(0.26, vec![], vec![]), _ => None,
    }
}
/// Signed distance to one polygon, positive inside.
fn poly(p: [f32; 2], v: &P) -> f32 {
    let n = v.len(); let (mut d, mut s) = (f32::MAX, -1.0f32);
    for i in 0..n { let (a, b) = (v[i], v[(i + n - 1) % n]); let (e, w) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]); let t = ((w[0] * e[0] + w[1] * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-9)).clamp(0., 1.); let q = [w[0] - e[0] * t, w[1] - e[1] * t]; d = d.min(q[0] * q[0] + q[1] * q[1]); let k = [p[1] >= a[1], p[1] < b[1], e[0] * w[1] > e[1] * w[0]]; if k.iter().all(|x| *x) || k.iter().all(|x| !*x) { s = -s } }
    s * d.sqrt()
}
/// One glyph: advance (em) and, unless blank, width, height, top-left offset (em, y down) and SDF pixels.
#[allow(clippy::type_complexity)]
pub fn raster(ch: char, em: f32, spread: f32) -> (f32, Option<(usize, usize, [f32; 2], Vec<u8>)>) {
    let Some(l) = letter(ch) else { return (0.3, None) }; let adv = (l.w + GAP) * CAP; if l.add.is_empty() { return (adv, None) } let k = CAP * em; let pad = (spread + 1.0).ceil();
    let (mut x1, mut y0, mut y1) = (0f32, 0f32, 0f32); for q in l.add.iter().flatten() { x1 = x1.max(q[0]); y0 = y0.min(q[1]); y1 = y1.max(q[1]) }
    let (w, top, bot) = ((x1 * k + 2. * pad).ceil() as usize, (y1 * k + pad).ceil(), (-y0 * k + pad).ceil()); let h = (top + bot) as usize; let mut px = vec![0u8; w * h];
    for j in 0..h { for i in 0..w { let p = [(i as f32 + 0.5 - pad) / k, (top - j as f32 - 0.5) / k]; let mut d = f32::MIN; for a in &l.add { d = d.max(poly(p, a)) } for c in &l.cut { d = d.min(-poly(p, c)) } px[j * w + i] = ((0.5 + d * k / (2. * spread)) * 255. + 0.5).clamp(0., 255.) as u8 } }
    (adv, Some((w, h, [(GAP * 0.5 * CAP * em - pad) / em, -top / em], px)))
}
