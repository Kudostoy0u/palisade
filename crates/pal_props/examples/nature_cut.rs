//! How much of the cut-out area of the plants is empty (texture alpha under 0.5)? The GPU shades those pixels only to throw them away.
//!   cargo run --release -p pal_props --example nature_cut
//! `-- outline` prints only the tight outlines: the hull of everything painted (mips 0..n, one texel of margin), brought down to few corners from outside.
//! First the textures: painted share per mip and how much of a full card four cut corners would save; then every plant and level, by real card area.
use pal_core::{material::*, math::*, mesh::*, *};

const CUTS: [Mat; 4] = [Mat::Leaves, Mat::Needles, Mat::Fern, Mat::Flower];
struct Alpha { n: usize, a: Vec<bool> }
impl Alpha { fn at(&self, u: Vec2) -> bool { let f = |v: f32| ((v - v.floor()) * self.n as f32) as usize % self.n; self.a[f(u.y) * self.n + f(u.x)] } }
fn levels(m: Mat) -> Vec<Alpha> { pal_textures::mip_chain(pal_textures::paint(m)).0.iter().take(7).map(|l| Alpha { n: l.len().isqrt(), a: l.iter().map(|p| p[3] >= 128).collect() }).collect() }
/// Largest triangle a straight cut may take off corner `(cx, cy)` without touching a painted texel (grown by a whole texel, as far as filtering reaches): area, cut on x, cut on y.
fn corner(ls: &[Alpha], cx: f32, cy: f32) -> (f32, f32, f32) {
    let mut pts = vec![]; for l in ls { let px = 1.0 / l.n as f32; for y in 0..l.n { for x in 0..l.n { if l.a[y * l.n + x] { let u = vec2((x as f32 + 0.5) * px, (y as f32 + 0.5) * px); pts.push(vec2((u.x - cx).abs() - px, (u.y - cy).abs() - px).max(Vec2::ZERO)) } } } }
    (1..90).map(|d| { let (s, c) = (d as f32).to_radians().sin_cos(); let k = pts.iter().map(|p| p.x * c + p.y * s).fold(f32::MAX, f32::min); let (x, y) = ((k / c).min(1.0), (k / s).min(1.0)); (x * y * 0.5, x, y) }).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or_default()
}
fn cross(o: Vec2, a: Vec2, b: Vec2) -> f32 { (a - o).perp_dot(b - o) }
fn poly_area(p: &[Vec2]) -> f32 { (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum::<f32>() * 0.5 }
/// Convex hull of all painted texels, each grown by one texel, inside the card. Counter-clockwise in (u, v).
fn hull(ls: &[Alpha]) -> Vec<Vec2> {
    let mut p = vec![]; for l in ls { let px = 1.0 / l.n as f32; for y in 0..l.n { let row = &l.a[y * l.n..][..l.n]; let (Some(a), Some(b)) = (row.iter().position(|v| *v), row.iter().rposition(|v| *v)) else { continue };
        for (x, s) in [(a, -1.0f32), (b, 1.0)] { for t in [-1.0f32, 1.0] { p.push(vec2((x as f32 + 0.5 + s) * px, (y as f32 + 0.5 + t) * px).clamp(Vec2::ZERO, Vec2::ONE)) } } } }
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y))); p.dedup(); let half = |it: &mut dyn Iterator<Item = &Vec2>| { let mut h: Vec<Vec2> = vec![]; for q in it { while h.len() > 1 && cross(h[h.len() - 2], h[h.len() - 1], *q) <= 0.0 { h.pop(); } h.push(*q) } h.pop(); h };
    let mut h = half(&mut p.iter()); h.extend(half(&mut p.iter().rev())); h
}
/// Drop edges one by one, always the one that adds least area when its neighbours are drawn out to meet. The outline only ever grows.
fn fewer(mut h: Vec<Vec2>, k: usize) -> Vec<Vec2> {
    while h.len() > k { let n = h.len(); let best = (0..n).filter_map(|i| { let (a, b, c, d) = (h[(i + n - 1) % n], h[i], h[(i + 1) % n], h[(i + 2) % n]); let (u, v) = (b - a, c - d); let den = u.perp_dot(v); if den.abs() < 1e-9 { return None } let t = (d - a).perp_dot(v) / den; let q = a + u * t; if t < 1.0 || (d - q).dot(c - q) < 0.0 || q.min_element() < -1e-4 || q.max_element() > 1.0001 { return None } Some((cross(b, q, c).abs() * 0.5, i, q)) }).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i, q)) = best else { return h }; h[i] = q; h.remove((i + 1) % n); }
    h
}
fn main() {
    if std::env::args().any(|a| a == "outline") { for m in CUTS { let l = levels(m); for upto in [1, 4, 5, 6, 7] { let h = hull(&l[..upto]); println!("{m:?} mips 0..{upto}: hull {:.3}, {}", poly_area(&h), (4..=9).map(|k| { let f = fewer(h.clone(), k); format!("{}:{:.3}", f.len(), poly_area(&f)) }).collect::<Vec<_>>().join("  "));
        if upto >= 5 { for k in [7, 9] { println!("   {k}: [{}]", fewer(h.clone(), k).iter().map(|p| format!("[{:.4}, {:.4}]", p.x, p.y)).collect::<Vec<_>>().join(", ")) } } } } return }
    let tex: Vec<Vec<Alpha>> = CUTS.iter().map(|m| levels(*m)).collect(); let mut saved = [0.0f32; 4];
    for (i, m) in CUTS.iter().enumerate() {
        let cov: Vec<String> = tex[i].iter().map(|l| format!("{:.0}", 100.0 * l.a.iter().filter(|a| **a).count() as f32 / l.a.len() as f32)).collect(); println!("{m:?}: painted % per mip {}", cov.join(" "));
        for upto in [1, 3, 5] { let c: Vec<_> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].iter().map(|(x, y)| corner(&tex[i][..upto], *x, *y)).collect(); let sum: f32 = c.iter().map(|c| c.0).sum(); if upto == 3 { saved[i] = sum }
            println!("   safe for mips 0..{upto}: corners take {:.1} % of the card: {}", sum * 100.0, c.iter().map(|c| format!("{:.1} (u {:.3} v {:.3})", c.0 * 100.0, c.1, c.2)).collect::<Vec<_>>().join(", ")) }
    }
    let mut reg = MeshRegistry::new(); pal_props::nature::register(&mut reg); println!("{:<18} lod  tris  cards  area m2  empty %  after corner cuts %", "mesh");
    for a in &reg.meshes { for (li, m) in a.lods.iter().enumerate() {
        let (mut area, mut empty, mut cards, mut cut) = (0.0f32, 0.0f32, 0, 0.0f32);
        for t in m.idx.chunks(3) { let v = [0, 1, 2].map(|k| &m.verts[t[k] as usize]); let Some(i) = CUTS.iter().position(|c| *c as u8 == v[0].mat) else { continue };
            let s = (v[1].p() - v[0].p()).cross(v[2].p() - v[0].p()).length() * 0.5; let uv = v.map(|v| Vec2::from(v.uv)); let mut miss = 0; const N: usize = 32;
            for x in 0..N { for y in 0..N { let (mut a, mut b) = ((x as f32 + 0.5) / N as f32, (y as f32 + 0.5) / N as f32); if a + b > 1.0 { (a, b) = (1.0 - a, 1.0 - b) } if !tex[i][0].at(uv[0] + (uv[1] - uv[0]) * a + (uv[2] - uv[0]) * b) { miss += 1 } } }
            area += s; empty += s * miss as f32 / (N * N) as f32; let full = ((uv[1] - uv[0]).perp_dot(uv[2] - uv[0]).abs() - 1.0).abs() < 0.01; if full { cards += 1; cut += s * saved[i] } }
        if area > 0.0 { println!("{:<18} {li} {:>6} {:>6} {:>8.1} {:>7.1} {:>7.1}", a.name.trim_start_matches("nature/"), m.tris(), cards / 2, area, empty / area * 100.0, (empty - cut) / (area - cut) * 100.0) }
    } }
}
