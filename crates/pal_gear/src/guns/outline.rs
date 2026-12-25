//! Solids from side outlines and cross-sections, for guns whose bodies are drawn rather than put together from boxes. Outlines are anticlockwise in
//! (forward, height), cross-sections in (right, height), metres.
use super::*;

/// Right half of a cross-section, bottom to top, mirrored to a closed outline.
pub fn both(h: &[(f32, f32)]) -> Vec<Vec2> { h.iter().map(|p| vec2(p.0, p.1)).chain(h.iter().rev().map(|p| vec2(-p.0, p.1))).collect() }
/// Cross-section drawn out between two end faces whose forward position may change with height.
pub fn prism(o: &[Vec2], back: impl Fn(f32) -> f32, front: impl Fn(f32) -> f32) -> MeshData {
    let ring = |f: &dyn Fn(f32) -> f32| o.iter().map(|p| g(p.x, p.y, f(p.y))).collect::<Vec<Vec3>>(); skin(&[ring(&back), ring(&front)], 20.0)
}
/// Forward position at height `y` on straight lines through (height, forward) points.
pub fn along(p: &[(f32, f32)], y: f32) -> f32 { let i = p.windows(2).position(|w| y <= w[1].0).unwrap_or(p.len() - 2); let (a, b) = (p[i], p[i + 1]); lerp(a.1, b.1, saturate((y - a.0) / (b.0 - a.0))) }
/// Outline moved inwards by `b`, point for point. Where a corner is tighter than `b` allows, folded edges are drawn together to one point: no flipped faces.
pub fn shrink(p: &[Vec2], b: f32) -> Vec<Vec2> {
    let n = p.len(); let mut q: Vec<Vec2> = (0..n).map(|i| { let (u, w) = ((p[i] - p[(i + n - 1) % n]).normalize_or_zero().perp(), (p[(i + 1) % n] - p[i]).normalize_or_zero().perp()); p[i] + (u + w) / (1.0 + u.dot(w)).max(0.5) * b }).collect();
    for _ in 0..12 { for i in 0..n { let k = (i + 1) % n; if (q[k] - q[i]).dot(p[k] - p[i]) < 0.0 { let m = (q[i] + q[k]) * 0.5; q[i] = m; q[k] = m } } }
    q
}
/// Side outline with softly rounded edges: `steps` are (half width, inset) from the middle outwards. The flat sides are fans round `hub`, which must see the whole outline.
pub fn pillow(o: &[Vec2], hub: Vec2, steps: &[(f32, f32)]) -> MeshData {
    let last = steps[steps.len() - 1]; let ring = |x: f32, inset: f32| shrink(o, inset).iter().map(|p| g(x, p.y, p.x)).collect::<Vec<Vec3>>(); let middle = |x: f32| vec![g(x, hub.y, hub.x); o.len()];
    let mut rings = vec![middle(0.006 - last.0)]; rings.extend(steps.iter().rev().map(|s| ring(-s.0, s.1))); rings.extend(steps.iter().map(|s| ring(s.0, s.1))); rings.push(middle(last.0 - 0.006)); let mut m = skin(&rings, 50.0);
    for x in [last.0, -last.0] {
        let n = Vec3::X * x.signum(); let mut f = MeshData::new(); f.verts.push(Vertex::new(g(x, hub.y, hub.x), n, hub)); for (p, q) in ring(x, last.1).into_iter().zip(shrink(o, last.1)) { f.verts.push(Vertex::new(p, n, q)) }
        let k = o.len() as u32; for i in 0..k { let (a, b) = (1 + i, 1 + (i + 1) % k); f.idx.extend(if x > 0.0 { [0, a, b] } else { [0, b, a] }) } m = m.with(f)
    }
    m
}
