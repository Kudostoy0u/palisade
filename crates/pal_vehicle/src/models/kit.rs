//! Modelling kit for vehicles: sheet-metal panels with real shut lines and rolled edges, pads, straps, tyres, and the final paint-and-wear pass.
//! `K` is the pen: the same drawing code runs at three detail levels and, for bodies, at several damage levels (`dmg`).
use pal_core::material::*;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Dirt of the road on a part: none, by height (metres from the ground to the part's own origin), on the tread and flank of a tyre of this radius, or the dull band at the waterline of a hull (metres over the keel).
#[derive(Clone, Copy, PartialEq)]
pub enum Road { Clean, Above(f32), Tyre(f32), Water(f32) }
/// One registered mesh. `dmg`: 0 whole, 1 battered, 2 smoking, 3 wreck.
#[derive(Clone, Copy)]
pub struct Part { pub name: &'static str, pub f: fn(&mut K), pub r: f32, pub far: [f32; 3], pub dmg: u8, pub ground: bool, pub road: Road }
pub const fn part(name: &'static str, f: fn(&mut K), r: f32, far: [f32; 3]) -> Part { Part { name, f, r, far, dmg: 0, ground: false, road: Road::Clean } }
impl Part { pub const fn dmg(mut self, d: u8) -> Part { self.dmg = d; self } pub const fn ground(mut self) -> Part { self.ground = true; self.road = Road::Above(0.0); self } pub const fn road(mut self, r: Road) -> Part { self.road = r; self } }
pub fn build(p: &Part) -> Vec<(MeshData, f32)> {
    (0..3u8).map(|lod| { let mut k = K::new(lod, p.r); k.dmg = p.dmg; k.thrift = !p.name.starts_with("vehicle/skiff"); (p.f)(&mut k); (finish(k, p), p.far[lod as usize]) }).collect()
}

/// Surface: material, sRGB colour, paint flags, glow, wear on its rolled edges (0 none .. 3 bare hands every day).
#[derive(Clone, Copy)]
pub struct S { pub m: Mat, pub c: [u8; 3], pub f: u8, pub e: u8, pub w: u8 }
pub const fn s(m: Mat, hex: u32) -> S { S { m, c: [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8], f: 0, e: 0, w: 0 } }
impl S {
    pub const fn tint(mut self) -> S { self.f |= 1; self }
    pub const fn tint2(mut self) -> S { self.f |= 2; self }
    pub const fn glow(mut self, e: u8) -> S { self.e = e; self }
    pub const fn wear(mut self, w: u8) -> S { self.w = w; self }
    pub fn k(mut self, k: f32) -> S { self.c = mul_rgb(self.c, k); self }
}
/// Main paint. Below white, so worn edges have room to be lighter; `Rig::paints` allows for it.
pub const PAINT: S = s(Mat::MetalPainted, 0xD6D3CD).tint().wear(1);
pub const PAINT_IN: S = s(Mat::MetalPainted, 0xB4B2AE).tint();
pub const CREAM: S = s(Mat::MetalPainted, 0xE6DABF).tint2().wear(1);
pub const INK: S = s(Mat::MetalPainted, 0x2C3B62).wear(1);
pub const INK_D: S = s(Mat::MetalPainted, 0x252F4B);
pub const CORAL: S = s(Mat::MetalPainted, 0xE86044).wear(1);
pub const AMBER: S = s(Mat::MetalPainted, 0xDFA03C).wear(1);
pub const TEAL: S = s(Mat::MetalPainted, 0x2B9A98).wear(1);
pub const ZINC: S = s(Mat::MetalBare, 0xA9B5BA);
pub const ZINC_D: S = s(Mat::MetalBare, 0x74818C);
pub const CHROME: S = s(Mat::MetalBare, 0xD6DCE0);
pub const IRON: S = s(Mat::MetalPainted, 0x4C5569);
pub const RUST: S = s(Mat::MetalPainted, 0xA9552F);
/// Fine grain without ribs: `Mat::Rubber` has a floor mat's lines, which read as wood on a tyre.
pub const TYRE: S = s(Mat::GunPolymer, 0x383A43);
pub const SEAM: S = s(Mat::Rubber, 0x262B3C);
pub const DASH: S = s(Mat::Plastic, 0x3D4257);
pub const TIMBER: S = s(Mat::WoodRough, 0xAC8658);
pub const TIMBER_D: S = s(Mat::WoodRough, 0x7F5E42);
pub const TAN: S = s(Mat::Leather, 0xAE6F47);
pub const CANVAS: S = s(Mat::Fabric, 0xD9C8A4);
pub const ROPE: S = s(Mat::Fabric, 0xDCC9A0);
pub const WEB: S = s(Mat::Fabric, 0x36486F);
pub const LENS: S = s(Mat::Plastic, 0xF3EAD2);
pub const TAIL: S = s(Mat::Plastic, 0xB62F28);
pub const INDIC: S = s(Mat::Plastic, 0xE8963A);
pub const GLASS: S = s(Mat::Glass, 0xA9D2D8);

pub fn t(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
pub fn rx(a: f32) -> Mat4 { Mat4::from_rotation_x(a) }
pub fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
pub fn rz(a: f32) -> Mat4 { Mat4::from_rotation_z(a) }
pub fn lin(a: f32, b: f32, n: usize) -> Vec<f32> { (0..=n).map(|i| lerp(a, b, i as f32 / n as f32)).collect() }
pub fn spline(t: &[(f32, f32)], x: f32) -> f32 {
    let n = t.len(); let x = x.clamp(t[0].0, t[n - 1].0); let i = t[1..n - 1].iter().take_while(|k| k.0 < x).count(); let sl = |a: usize, b: usize| (t[b].1 - t[a].1) / (t[b].0 - t[a].0);
    let tan = |i: usize| if i == 0 { sl(0, 1) } else if i == n - 1 { sl(n - 2, n - 1) } else { (sl(i - 1, i) + sl(i, i + 1)) * 0.5 };
    let h = t[i + 1].0 - t[i].0; let k = saturate((x - t[i].0) / h); let (k2, k3) = (k * k, k * k * k); t[i].1 * (2.0 * k3 - 3.0 * k2 + 1.0) + tan(i) * h * (k3 - 2.0 * k2 + k) + t[i + 1].1 * (3.0 * k2 - 2.0 * k3) + tan(i + 1) * h * (k3 - k2)
}
/// Replace path corners by arcs.
pub fn bend(p: &[Vec3], r: f32, n: usize) -> Vec<Vec3> {
    let mut o = vec![p[0]]; for i in 1..p.len() - 1 { let (a, b, c) = (p[i - 1], p[i], p[i + 1]); let (u, w) = ((a - b).normalize_or_zero(), (c - b).normalize_or_zero()); let r = r.min(a.distance(b) * 0.48).min(c.distance(b) * 0.48);
        for k in 0..=n { let q = k as f32 / n as f32; let (s0, s1) = (b + u * r, b + w * r); o.push(s0.lerp(b, q).lerp(b.lerp(s1, q), q)) } } o.push(p[p.len() - 1]); o
}
/// Polygon with a radius per corner: (x, y, r). `n` segments per rounded corner.
pub fn poly(p: &[(f32, f32, f32)], n: usize) -> Vec<Vec2> {
    let l = p.len(); let q = |i: usize| vec2(p[i % l].0, p[i % l].1); let mut o = vec![];
    for i in 0..l { let (a, b, c) = (q(i + l - 1), q(i), q(i + 1)); let (u, w) = ((a - b).normalize_or_zero(), (c - b).normalize_or_zero()); let r = p[i].2; if r < 1e-4 { o.push(b); continue }
        let half = (u.dot(w).clamp(-1.0, 1.0).acos() * 0.5).max(0.05); let cut = (r / half.tan()).min(a.distance(b) * 0.49).min(c.distance(b) * 0.49); let (s0, s1) = (b + u * cut, b + w * cut);
        for k in 0..=n { let q = k as f32 / n as f32; o.push(s0.lerp(b, q).lerp(b.lerp(s1, q), q)) } }
    o.dedup_by(|a, b| a.distance(*b) < 1e-4); if o.len() > 2 && o[0].distance(o[o.len() - 1]) < 1e-4 { o.pop(); } o
}
/// w x h rectangle with radius r, the upper corner on the `side` (-1 or 1) cut at 45 degrees by c.
pub fn clip_rect(w: f32, h: f32, r: f32, c: f32, side: f32) -> Vec<(f32, f32, f32)> { let (x, y) = (w * 0.5, h * 0.5); let mut o = vec![(-x, -y, r), (x, -y, r), (x, y - c, r * 0.6), (x - c, y, r * 0.6), (-x, y, r)]; if side < 0.0 { for p in &mut o { p.0 = -p.0 } o.reverse() } o }
pub fn circle(r: f32, n: usize) -> Vec<Vec2> { (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; vec2(a.cos() * r, a.sin() * r) }).collect() }
fn area2(p: &[Vec2]) -> f32 { (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum() }

// ---------------------------------------------------------------- raw meshes
/// Chamfered box, face-weighted normals. The chamfers own their vertices, marked for edge wear by `mark`. `long_v`: texture V along the longest side (wood).
/// `step`: the long side gets a row of vertices this often, so occlusion and wear have somewhere to live.
pub fn cbox(size: Vec3, bevel: f32, long_v: bool, mark: u8, step: f32) -> MeshData {
    let h = size * 0.5; let b = bevel.min(h.min_element() * 0.9).max(0.0); let mut m = MeshData::new(); let long = if size.x >= size.y && size.x >= size.z { 0 } else if size.y >= size.z { 1 } else { 2 }; let cuts = if step > 0.0 { (size[long] / step).round().max(1.0) as usize } else { 1 };
    for own in 0..if b > 0.0 { 2 } else { 1 } { for ax in 0..3 { for c in 0..8usize { let sg = vec3(if c & 1 == 0 { -1.0 } else { 1.0 }, if c & 2 == 0 { -1.0 } else { 1.0 }, if c & 4 == 0 { -1.0 } else { 1.0 }); let mut p = sg * (h - b); p[ax] = sg[ax] * h[ax]; let mut n = Vec3::ZERO; n[ax] = sg[ax];
        let (u, v) = match ax { 0 => (2, 1), 1 => (0, 2), _ => (0, 1) }; let (u, v) = if long_v && u == long { (v, u) } else { (u, v) }; let mut q = Vertex::new(p, n, vec2(p[u], -p[v])); if own == 1 { q.wind = mark } m.verts.push(q); } } }
    let id = |own: usize, ax: usize, c: usize| (own * 24 + ax * 8 + c) as u32; let MeshData { verts, idx, .. } = &mut m;
    let mut tri = |verts: &[Vertex], q: &[u32]| { let p: Vec<Vec3> = q.iter().map(|&i| verts[i as usize].p()).collect(); let c = p.iter().sum::<Vec3>() / p.len() as f32; let n = (p[1] - p[0]).cross(p[2] - p[0]); let fl = n.dot(c) < 0.0; for i in 1..q.len() - 1 { if fl { idx.extend([q[0], q[i + 1], q[i]]) } else { idx.extend([q[0], q[i], q[i + 1]]) } } };
    let mut face = |verts: &mut Vec<Vertex>, q: [u32; 4]| { let l = |a: u32, b: u32| (verts[a as usize].pos[long] - verts[b as usize].pos[long]).abs() > size[long] * 0.6; let q = if l(q[0], q[1]) { q } else if l(q[1], q[2]) { [q[1], q[2], q[3], q[0]] } else { return tri(verts, &q) }; if cuts < 2 { return tri(verts, &q) }
        let mut prev = (q[0], q[3]); for i in 1..=cuts { let next = if i == cuts { (q[1], q[2]) } else { let k = i as f32 / cuts as f32; let mut mk = |a: u32, b: u32| { let (a, b) = (verts[a as usize], verts[b as usize]); let mut v = a; v.pos = a.p().lerp(b.p(), k).into(); v.uv = [lerp(a.uv[0], b.uv[0], k), lerp(a.uv[1], b.uv[1], k)]; verts.push(v); verts.len() as u32 - 1 }; (mk(q[0], q[1]), mk(q[3], q[2])) }; tri(verts, &[prev.0, next.0, next.1, prev.1]); prev = next } };
    for ax in 0..3 { let (u, v) = (1usize << ((ax + 1) % 3), 1usize << ((ax + 2) % 3)); for sd in [0usize, 1 << ax] { face(verts, [id(0, ax, sd), id(0, ax, sd | u), id(0, ax, sd | u | v), id(0, ax, sd | v)]) } }
    if b > 0.0 { for ax in 0..3 { let (u, v) = ((ax + 1) % 3, (ax + 2) % 3); for k in 0..4usize { let c = ((k & 1) << u) | ((k >> 1) << v); let e = 1 << ax; face(verts, [id(1, u, c), id(1, u, c | e), id(1, v, c | e), id(1, v, c)]) } } for c in 0..8 { tri(verts, &[id(1, 0, c), id(1, 1, c), id(1, 2, c)]) } }
    m
}
/// Chamfered bar along axis `ax`: the four long edges are chamfered, the ends are flat, or left out (`caps`) where they butt into something.
pub fn bar(size: Vec3, ax: usize, bevel: f32, long_v: bool, mark: u8, step: f32, caps: bool) -> MeshData {
    let h = size * 0.5; let (u, v) = ((ax + 1) % 3, (ax + 2) % 3); let b = bevel.min(h[u].min(h[v]) * 0.9).max(0.0); let cuts = if step > 0.0 { (size[ax] / step).round().max(1.0) as usize } else { 1 }; let mut m = MeshData::new();
    let p3 = |l: f32, q: Vec2| { let mut p = Vec3::ZERO; p[ax] = l; p[u] = q.x; p[v] = q.y; p }; let (a, c) = (h[u], h[v]); let f = [(vec2(a, -c + b), vec2(a, c - b), Vec2::X), (vec2(a - b, c), vec2(-a + b, c), Vec2::Y), (vec2(-a, c - b), vec2(-a, -c + b), -Vec2::X), (vec2(-a + b, -c), vec2(a - b, -c), -Vec2::Y)];
    let mut run = 0.0; let mut strip = |m: &mut MeshData, q0: Vec2, n0: Vec2, q1: Vec2, n1: Vec2, mk: u8| { let o = m.verts.len() as u32; let w = q0.distance(q1); for i in 0..=cuts { let l = lerp(-h[ax], h[ax], i as f32 / cuts as f32); for (q, n, s) in [(q0, n0, run), (q1, n1, run + w)] { let mut x = Vertex::new(p3(l, q), p3(0.0, n), if long_v { vec2(s, -l) } else { vec2(l, -s) }); x.wind = mk; m.verts.push(x) } } run += w; for i in 0..cuts as u32 { let k = o + i * 2; m.idx.extend([k, k + 1, k + 3, k, k + 3, k + 2]) } };
    for i in 0..4 { let (q0, q1, n) = f[i]; strip(&mut m, q0, n, q1, n, 0); if b > 0.0 { let (r0, _, n1) = f[(i + 1) % 4]; strip(&mut m, q1, n, r0, n1, mark) } }
    // the strips run (u, v) counter-clockwise about +ax, so stepping along ax first gives inward faces
    for c in m.idx.chunks_mut(3) { let q = [0, 1, 2].map(|i| m.verts[c[i] as usize]); if (q[1].p() - q[0].p()).cross(q[2].p() - q[0].p()).dot(q[0].n() + q[1].n() + q[2].n()) < 0.0 { c.swap(1, 2) } }
    if caps { for sg in [-1.0f32, 1.0] { let o = m.verts.len() as u32; let l: Vec<Vec2> = f.iter().flat_map(|q| if b > 0.0 { vec![q.0, q.1] } else { vec![q.0] }).collect(); for q in &l { m.verts.push(Vertex::new(p3(sg * h[ax], *q), p3(sg, Vec2::ZERO), vec2(q.x, -q.y))) } for i in 1..l.len() as u32 - 1 { if sg > 0.0 { m.idx.extend([o, o + i, o + i + 1]) } else { m.idx.extend([o, o + i + 1, o + i]) } } } }
    m
}
/// Cylinder or cone along +Y from y = 0. `caps` bit0 bottom, bit1 top.
pub fn cyl(r0: f32, r1: f32, h: f32, segs: u32, bevel: f32, caps: u8) -> MeshData {
    let mut m = MeshData::new(); let b = bevel.min(h * 0.45).min(r0.max(r1) * 0.6); let sl = (r0 - r1) / h; let (b0, b1) = (b.min(r0 * 0.9), b.min(r1 * 0.9));
    let mut ring = |r: f32, y: f32, nf: &dyn Fn(f32) -> Vec3, cap: bool| { let o = m.verts.len() as u32; for i in 0..=segs { let a = i as f32 / segs as f32 * TAU; let p = vec3(a.cos() * r, y, a.sin() * r); m.verts.push(Vertex::new(p, nf(a), if cap { vec2(p.x, p.z) } else { vec2(a * r0.max(r1), -y) })) } o };
    let side = |a: f32| vec3(a.cos(), sl, a.sin()); let up = |_: f32| Vec3::Y; let dn = |_: f32| -Vec3::Y;
    let s0 = ring(r0, if caps & 1 > 0 { b0 } else { 0.0 }, &side, false); let s1 = ring(r1, if caps & 2 > 0 { h - b1 } else { h }, &side, false);
    let c0 = if caps & 1 > 0 { Some(ring((r0 - b0).max(1e-4), 0.0, &dn, true)) } else { None }; let c1 = if caps & 2 > 0 { Some(ring((r1 - b1).max(1e-4), h, &up, true)) } else { None };
    let idx = &mut m.idx; let mut band = |lo: u32, hi: u32| for i in 0..segs { let (a, d) = (lo + i, hi + i); idx.extend([a, d, a + 1, a + 1, d, d + 1]) };
    band(s0, s1); if b > 0.0 { if let Some(c) = c0 { band(c, s0) } if let Some(c) = c1 { band(s1, c) } }
    if let Some(c) = c0 { for i in 1..segs - 1 { m.idx.extend([c, c + i, c + i + 1]) } } if let Some(c) = c1 { for i in 1..segs - 1 { m.idx.extend([c, c + i + 1, c + i]) } }
    m
}
/// Quad sheet over an index grid, outward = di x dj, uv in metres along the grid.
pub fn sheet(nu: usize, nv: usize, hard: f32, p: impl Fn(usize, usize) -> Vec3) -> MeshData {
    let mut m = MeshData::new(); for j in 0..nv { for i in 0..nu { m.verts.push(Vertex::new(p(i, j), Vec3::Y, Vec2::ZERO)) } }
    for j in 0..nv { let mut l = 0.0; for i in 0..nu { if i > 0 { l += m.verts[j * nu + i].p().distance(m.verts[j * nu + i - 1].p()) } m.verts[j * nu + i].uv[0] = l } }
    for i in 0..nu { let mut l = 0.0; for j in 0..nv { if j > 0 { l += m.verts[j * nu + i].p().distance(m.verts[(j - 1) * nu + i].p()) } m.verts[j * nu + i].uv[1] = -l } }
    let mut idx = vec![]; { let mut tri = |a: usize, b: usize, c: usize| { let q = [a, b, c].map(|i| m.verts[i].p()); if (q[1] - q[0]).cross(q[2] - q[0]).length_squared() > 1e-14 { idx.extend([a as u32, b as u32, c as u32]) } };
        for j in 0..nv - 1 { for i in 0..nu - 1 { let a = j * nu + i; tri(a, a + 1, a + nu + 1); tri(a, a + nu + 1, a + nu) } } } m.idx = idx; m.smooth_normals(hard)
}
pub fn flip(mut m: MeshData) -> MeshData { for c in m.idx.chunks_mut(3) { c.swap(1, 2) } for v in &mut m.verts { let n = -v.n(); v.set_n(n) } m }
/// A thin sheet seen from both sides, 4.5 mm thick so the faces never fight.
pub fn two_sided(m: MeshData) -> MeshData { let o = flip(m.clone()).map(|v| { let n = v.n(); v.pos = (v.p() + n * 0.0045).into() }); m.with(o) }
/// Turn every triangle toward the direction wanted at its centroid.
pub fn face(mut m: MeshData, hard: f32, want: impl Fn(Vec3) -> Vec3) -> MeshData { for c in m.idx.chunks_mut(3) { let q = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); if (q[1] - q[0]).cross(q[2] - q[0]).dot(want((q[0] + q[1] + q[2]) / 3.0)) < 0.0 { c.swap(1, 2) } } m.smooth_normals(hard) }
/// Closed section swept along a path with a fixed frame per point: `at(i)` gives (origin, section x axis, section y axis). Capped. Section counter-clockwise seen from the path's start looking back at you... orientation is fixed up.
pub fn sweep(n: usize, sec: &[Vec2], hard: f32, at: impl Fn(usize) -> (Vec3, Vec3, Vec3)) -> MeshData { skin(n, sec, true, true, hard, at) }
/// Like `sweep`; an open section leaves out the side from its last point back to the first, where nobody can look.
pub fn skin(n: usize, sec: &[Vec2], closed: bool, caps: bool, hard: f32, at: impl Fn(usize) -> (Vec3, Vec3, Vec3)) -> MeshData {
    let c = sec.iter().sum::<Vec2>() / sec.len() as f32; let ns = sec.len(); let p = |i: usize, q: Vec2| { let (o, x, y) = at(i); o + x * q.x + y * q.y }; let mut m = sheet(n, if closed { ns + 1 } else { ns }, hard, |i, j| p(i, sec[j % ns]));
    let k = m.idx.len() / 3; let mut s = 0.0; for t in m.idx.chunks(3).take(k) { let q = [0, 1, 2].map(|i| m.verts[t[i] as usize].p()); let g = (q[0] + q[1] + q[2]) / 3.0; let near = (0..n).map(|i| p(i, c)).min_by(|a, b| a.distance_squared(g).total_cmp(&b.distance_squared(g))).unwrap_or(g); s += (q[1] - q[0]).cross(q[2] - q[0]).dot(g - near).signum() } if s < 0.0 { m = flip(m) }
    if caps { for (i, j) in [(0, 1), (n - 1, n - 2)] { let d = p(i, c) - p(j, c); let mut f = MeshData::new(); for q in sec { f.verts.push(Vertex::new(p(i, *q), Vec3::Y, *q)) } let sc: Vec<Vec2> = if area2(sec) < 0.0 { let mut v = sec.to_vec(); v.reverse(); v } else { sec.to_vec() }; let rev = area2(sec) < 0.0; f.idx = triangulate(&sc).iter().map(|i| if rev { ns as u32 - 1 - i } else { *i }).collect(); m.append(&face(f, 30.0, |_| d)); } }
    m
}
// ---------------------------------------------------------------- lettering
const FONT: &[(char, &str)] = &[('A', "00 05 16 36 45 40|03 43"), ('B', "03 33 44 45 36 06 00 30 41 42 33"), ('C', "45 36 16 05 01 10 30 41"), ('D', "00 06 36 45 41 30 00"), ('E', "40 00 06 46|03 33"), ('F', "00 06 46|03 33"), ('G', "45 36 16 05 01 10 30 41 43 23"), ('H', "00 06|40 46|03 43"), ('I', "00 06"), ('K', "00 06|46 03 40"), ('L', "06 00 40"), ('M', "00 06 23 46 40"), ('N', "00 06 40 46"), ('O', "01 05 16 36 45 41 30 10 01"), ('Q', "01 05 16 36 45 41 30 10 01|22 40"), ('P', "00 06 36 45 44 33 03"), ('R', "00 06 36 45 44 33 03|23 40"), ('S', "45 36 16 05 04 13 33 42 41 30 10 01"), ('T', "06 46|26 20"), ('U', "06 01 10 30 41 46"), ('V', "06 20 46"), ('W', "06 10 23 30 46"), ('Y', "06 23 46|23 20"), ('0', "01 05 16 36 45 41 30 10 01"), ('1', "04 26 20|00 40"), ('2', "05 16 36 45 44 00 40"), ('3', "05 16 36 45 44 33 42 41 30 10 01|13 33"), ('4', "36 02 42|30 36"), ('5', "46 06 03 33 42 41 30 00"), ('6', "45 36 16 05 01 10 30 41 42 33 03"), ('7', "06 46 10"), ('8', "13 04 05 16 36 45 44 33 13 02 01 10 30 41 42 33"), ('9', "01 10 30 41 45 36 16 05 04 13 43"), ('-', "13 33"), ('.', "00 01"), ('+', "13 33|22 24")];
/// Flat mitred stroke along a polyline in XY facing +Z at height d. First = last point closes it.
pub fn ribbon(p: &[Vec2], w: f32, d: f32) -> MeshData {
    let n = p.len(); let closed = n > 2 && p[0].distance(p[n - 1]) < 1e-4; let e = |a: usize, b: usize| (p[b] - p[a]).normalize_or_zero().perp(); let mut m = MeshData::new();
    for i in 0..n { let (a, b) = if closed && (i == 0 || i == n - 1) { (e(n - 2, n - 1), e(0, 1)) } else if i == 0 { (e(0, 1), e(0, 1)) } else if i == n - 1 { (e(n - 2, n - 1), e(n - 2, n - 1)) } else { (e(i - 1, i), e(i, i + 1)) }; let q = (a + b).normalize_or(a); let o = q * (w * 0.5 / q.dot(a).max(0.45)); for s in [1.0, -1.0] { let v = p[i] + o * s; m.verts.push(Vertex::new(v.extend(d), Vec3::Z, vec2(v.x, -v.y))) } }
    for i in 0..n as u32 - 1 { let a = i * 2; m.idx.extend([a + 1, a + 3, a + 2, a + 1, a + 2, a]) } m
}
/// Block capitals centred on the origin, facing +Z.
pub fn lettering(txt: &str, h: f32, weight: f32) -> MeshData {
    let u = h / 6.0; let mut x = 0.0; let mut m = MeshData::new();
    for ch in txt.chars() { if ch == ' ' { x += 3.0 * u; continue } let Some((_, d)) = FONT.iter().find(|f| f.0 == ch) else { continue }; let mut w = 0.0f32;
        for l in d.split('|') { let p: Vec<Vec2> = l.split(' ').map(|c| { let b = c.as_bytes(); let q = vec2((b[0] - b'0') as f32, (b[1] - b'0') as f32); w = w.max(q.x); vec2(x + q.x * u, q.y * u) }).collect(); m.append(&ribbon(&p, weight * u, 0.0)); } x += (w + 2.0) * u; }
    m.at(vec3(-(x - 2.0 * u) * 0.5, -h * 0.5, 0.0))
}

// ---------------------------------------------------------------- the pen
/// Options of one sheet-metal panel: mesh cell, bevel width, depth of the turned-in edge, offset along the surface normal.
#[derive(Clone, Copy)]
pub struct Pn { pub cx: f32, pub cy: f32, pub b: f32, pub d: f32, pub off: f32, pub back: bool, /// explicit grid lines instead of even cells, for creased surfaces
    pub xs: &'static [f32], pub ys: &'static [f32] }
pub const PN: Pn = Pn { cx: 0.22, cy: 0.22, b: 0.009, d: 0.024, off: 0.0, back: false, xs: &[], ys: &[] };
impl Pn { pub const fn xs(mut self, l: &'static [f32]) -> Pn { self.xs = l; self } pub const fn ys(mut self, l: &'static [f32]) -> Pn { self.ys = l; self } pub const fn cell(mut self, x: f32, y: f32) -> Pn { self.cx = x; self.cy = y; self } pub const fn bev(mut self, b: f32, d: f32) -> Pn { self.b = b; self.d = d; self } pub const fn off(mut self, o: f32) -> Pn { self.off = o; self } pub const fn back(mut self) -> Pn { self.back = true; self } }
pub type Surf<'a> = &'a dyn Fn(f32, f32) -> Vec3;

pub struct K { pub lod: u8, pub dmg: u8, pub m: MeshData, pub r: f32, xf: Vec<Mat4>, n: u32, /// draw even what is normally too small for this level
    pub keep: bool, /// fewer segments, no faces inside joints: the land vehicles carry far more parts than the boat
    pub thrift: bool, /// rods and pipes without end caps, their ends are buried in something
    open: bool, /// directions (model space) nobody can look from while these parts are drawn
    blind: Vec<Vec3> }
impl K {
    pub fn new(lod: u8, r: f32) -> K { K { lod, dmg: 0, m: MeshData::new(), r, xf: vec![Mat4::IDENTITY], n: 0, keep: false, thrift: false, open: false, blind: vec![] } }
    pub fn hi(&self) -> bool { self.lod == 0 }
    /// Not the far block-out.
    pub fn mid(&self) -> bool { self.lod < 2 }
    /// Draw with open ends: the tubes run into something.
    pub fn open(&mut self, f: impl FnOnce(&mut K)) { let was = self.open; self.open = self.thrift; f(self); self.open = was }
    /// Draw without the faces that look toward any of `d`: they lie on something.
    pub fn blind(&mut self, d: &[Vec3], f: impl FnOnce(&mut K)) { let n = self.blind.len(); if self.thrift { let x = self.xf[self.xf.len() - 1]; self.blind.extend(d.iter().map(|d| x.transform_vector3(*d).normalize_or(Vec3::Y))) } f(self); self.blind.truncate(n) }
    /// Sides of a tube of radius `r`.
    fn tseg(&self, n: u32, r: f32) -> u32 { if !self.thrift { return self.segs(n) } match self.lod { 0 => if r < 0.0095 { 4 } else if r < 0.0170 { 5 } else { self.segs(n) }, 1 => if r < 0.012 { 3 } else if r < 0.021 { 4 } else { self.segs(n) }, _ => 3 } }
    fn uncapped(&self, r: f32) -> bool { self.open || self.thrift && self.lod > 0 && r < 0.04 }
    pub fn segs(&self, n: u32) -> u32 { match self.lod { 0 => (n * 4).div_ceil(5).max(5), 1 => (n / 2).max(5), _ => (n / 3).max(4) } }
    pub fn pick<T: Copy>(&self, a: T, b: T, c: T) -> T { [a, b, c][self.lod.min(2) as usize] }
    pub fn at(&mut self, m: Mat4, f: impl FnOnce(&mut K)) { let q = self.xf[self.xf.len() - 1] * m; self.xf.push(q); f(self); self.xf.pop(); }
    pub fn mir(&mut self, f: impl Fn(&mut K)) { f(self); self.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), &f) }
    pub fn both(&mut self, f: impl Fn(&mut K, f32)) { f(self, 1.0); self.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| f(k, -1.0)) }
    pub fn hash(&mut self) -> f32 { self.n += 1; hash2(self.n as i32, 71, 5) }
    /// Paint and append a mesh with uvs in metres. Parts too small to see vanish at LOD1/2.
    pub fn put(&mut self, m: MeshData, p: S) { self.lay(m, p, false) }
    /// A sheet or sweep of timber (its length runs along U) with the grain along it and its whole width out of one board, so that no seam crosses it.
    pub fn put_long(&mut self, m: MeshData, p: S) { self.lay(m, p, true) }
    fn lay(&mut self, m: MeshData, p: S, long: bool) {
        let j = self.hash(); if m.idx.is_empty() { return } let (a, b) = m.bounds(); let mut e = (b - a).to_array(); e.sort_by(|x, y| y.total_cmp(x));
        if self.lod > 0 && !self.keep && (e[0] * e[1].max(e[0] * 0.02)).sqrt() < self.r * if self.lod == 1 { 0.034 } else { 0.085 } { return }
        let (m, off) = if long { (lengthwise(m, p.m, j), vec2(0.0, (j * 91.7).fract() * 5.0)) } else { (m, vec2(j * 7.3, (j * 91.7).fract() * 5.0)) }; let kk = 1.0 + (j - 0.5) * if p.f != 0 { 0.03 } else { 0.09 };
        let weave = if p.m == Mat::Fabric { 2.6 } else { 1.0 }; // the tile is cut for clothes; canvas on a vehicle is woven finer
        let m = m.map(|v| v.uv = [(v.uv[0] + off.x) * weave, (v.uv[1] + off.y) * weave]).paint(p.m, mul_rgb(p.c, kk)).flag(p.f).emissive(p.e);
        let x = self.xf[self.xf.len() - 1]; let mut m = m.transform(x);
        if !self.blind.is_empty() { let idx: Vec<u32> = m.idx.chunks(3).filter(|c| { let [a, b, d] = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); let n = (b - a).cross(d - a).normalize_or_zero(); self.blind.iter().all(|q| q.dot(n) < 0.72) }).flatten().copied().collect(); m.idx = idx; m = m.compact(); if m.idx.is_empty() { return } }
        self.m.append(&m);
    }
    fn woody(p: S) -> bool { matches!(p.m, Mat::WoodPlanks | Mat::WoodRough | Mat::WoodPainted | Mat::WoodFloor) }
    fn bev(&self, b: f32) -> f32 { if self.lod == 0 { b } else { 0.0 } }
    pub fn b(&mut self, c: Vec3, size: Vec3, bev: f32, p: S) { self.br(c, size, bev, Quat::IDENTITY, p) }
    pub fn br(&mut self, c: Vec3, size: Vec3, bev: f32, q: Quat, p: S) { let mut e = size.to_array(); e.sort_by(f32::total_cmp); let bev = if e[1] < 0.080 && p.w < 2 || e[2] < 0.13 { 0.0 } else { bev }; let m = self.stick(size, bev, p); self.put(m.rot(q).at(c), p) }
    /// Box in the cheapest form that looks the same: a long one only gets its long edges chamfered, an `open` one has no ends.
    fn stick(&self, size: Vec3, bev: f32, p: S) -> MeshData { let ax = if size.x >= size.y && size.x >= size.z { 0 } else if size.y >= size.z { 1 } else { 2 }; let two = size[(ax + 1) % 3].max(size[(ax + 2) % 3]); let b = self.bev(bev); if self.thrift && (self.open || b > 0.0 && size[ax] > two * 2.2) { bar(size, ax, b, Self::woody(p), p.w * 80, self.pick(if self.dmg > 0 { 0.8 } else { 1.2 }, 0.0, 0.0), !self.open) } else { cbox(size, b, Self::woody(p), p.w * 80, self.pick(0.80, 0.0, 0.0)) } }
    /// Upright box between two other things: only its four sides.
    pub fn post(&mut self, c: Vec3, size: Vec3, bev: f32, p: S) { let m = bar(size, 1, self.bev(bev), Self::woody(p), p.w * 80, 0.0, false); self.put(m.at(c), p) }
    /// Board along Z lying on something: no underside.
    pub fn board(&mut self, c: Vec3, w: f32, h: f32, len: f32, bev: f32, p: S) { let (x, y, b) = (w * 0.5, h * 0.5, self.bev(bev)); let sec: Vec<Vec2> = if b > 0.0 { vec![vec2(x, -y), vec2(x, y - b), vec2(x - b, y), vec2(b - x, y), vec2(-x, y - b), vec2(-x, -y)] } else { vec![vec2(x, -y), vec2(x, y), vec2(-x, y), vec2(-x, -y)] }; let n = if self.hi() { (len / 1.1).round().max(1.0) as usize } else { 1 };
        let m = skin(n + 1, &sec, false, true, 30.0, |i| (vec3(0.0, 0.0, len * (i as f32 / n as f32 - 0.5)), Vec3::X, Vec3::Y)).map(|v| { v.uv = [v.pos[0] + v.pos[1], -v.pos[2]]; if b > 0.0 && (v.pos[1] - y).abs() < b * 0.5 && v.pos[0].abs() > x - b * 1.5 { v.wind = p.w * 80 } }); self.put(m.at(c), p) }
    /// Flat strip on a surface: one face only, toward `n`.
    pub fn patch(&mut self, c: Vec3, u: Vec3, v: Vec3, p: S) { let mut m = MeshData::new(); for (a, b) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { m.verts.push(Vertex::new(c + u * a + v * b, u.cross(v).normalize_or(Vec3::Y), vec2(a * u.length(), -b * v.length()))) } m.idx = vec![0, 1, 2, 0, 2, 3]; self.put(m, p) }
    /// Band round something of radius `big`: only the outside.
    pub fn cuff(&mut self, c: Vec3, q: Quat, big: f32, r: f32, segs: u32, p: S) { let n = self.segs(segs) as usize; let m = sheet(n + 1, 3, 50.0, |i, j| { let u = i as f32 / n as f32 * TAU; let (b, y) = [(big - r * 0.4, -r), (big + r, 0.0), (big - r * 0.4, r)][j]; vec3(u.cos() * b, y, u.sin() * b) }); let m = face(m, 50.0, |v| vec3(v.x, 0.0, v.z)); self.put(m.rot(q).at(c), p) }
    /// Plain box: no chamfer, no extra rows. For what hangs in the dark.
    pub fn raw(&mut self, c: Vec3, size: Vec3, p: S) { let m = cbox(size, 0.0, Self::woody(p), 0, 0.0); self.put(m.at(c), p) }
    /// Box from a to b: `w` across (level), `h` thick.
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, bev: f32, p: S) { let d = b - a; let z = d.normalize_or(Vec3::Z); let x = if z.y.abs() > 0.999 { Vec3::X } else { Vec3::Y.cross(z).normalize() }; let y = z.cross(x); let bev = if w.max(h) < 0.04 && p.w < 2 { 0.0 } else { bev }; let l = d.length(); let m = if self.thrift && (self.open || self.bev(bev) > 0.0) { bar(vec3(w, h, l), 2, self.bev(bev), Self::woody(p), p.w * 80, self.pick(if self.dmg > 0 { 0.8 } else { 1.2 }, 0.0, 0.0), !self.open) } else { cbox(vec3(w, h, l), self.bev(bev), Self::woody(p), p.w * 80, self.pick(0.80, 0.0, 0.0)) }; self.put(m.transform(Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), ((a + b) * 0.5).extend(1.0))), p) }
    /// Properly rounded box.
    pub fn rb(&mut self, c: Vec3, size: Vec3, r: f32, segs: u32, p: S) { self.rbr(c, size, r, segs, Quat::IDENTITY, p) }
    pub fn rbr(&mut self, c: Vec3, size: Vec3, r: f32, segs: u32, q: Quat, p: S) { let m = match self.lod { 0 if self.thrift && segs < 2 => self.stick(size, r * 0.85, S { w: 0, ..p }), 0 => bbox(size, r, segs), 1 if self.thrift => cbox(size, 0.0, false, 0, 0.0), 1 => cbox(size, r * 0.7, false, 0, 0.0), _ => cbox(size, 0.0, false, 0, 0.0) }; self.put(m.rot(q).at(c), p) }
    /// Upright cylinder from its base centre.
    pub fn c(&mut self, base: Vec3, r0: f32, r1: f32, h: f32, segs: u32, bev: f32, p: S) { let m = cyl(r0, r1, h, self.segs(segs), if self.thrift && r0 < 0.04 { 0.0 } else { self.bev(bev) }, 3); self.put(m.at(base), p) }
    /// Like `c`, standing on something: no bottom, no chamfer.
    pub fn cap(&mut self, base: Vec3, r0: f32, r1: f32, h: f32, segs: u32, p: S) { let m = cyl(r0, r1, h, self.segs(segs), 0.0, 2); self.put(m.at(base), p) }
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, segs: u32, p: S) { self.cone(a, b, r, r, segs, p) }
    pub fn cone(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, segs: u32, p: S) { let d = b - a; let l = d.length().max(1e-4); let m = cyl(r0, r1, l, self.tseg(segs, r0), if r0 > if self.thrift { 0.03 } else { 0.012 } && !self.open { self.bev(r0.min(r1) * 0.25) } else { 0.0 }, if self.open { 0 } else if self.lod == 0 || r0 > 0.05 { 3 } else { 0 }); self.put(m.rot(Quat::from_rotation_arc(Vec3::Y, d / l)).at(a), p) }
    /// Swept pipe with rounded corners.
    pub fn pipe(&mut self, pts: &[Vec3], bendr: f32, r: f32, segs: u32, p: S) { let path = if bendr > 0.0 && (self.lod == 0 || self.lod == 1 && !(self.thrift && r < 0.02)) { bend(pts, bendr, if !self.hi() { 1 } else if self.thrift && r < 0.02 { 2 } else { 3 }) } else { pts.to_vec() }; let sg = self.tseg(segs, r); let mut m = tube(&path, &[r], sg); if self.uncapped(r) { m.idx.truncate(m.idx.len() - sg as usize * 6) } self.put(m, p) }
    pub fn tube(&mut self, pts: &[Vec3], radii: &[f32], segs: u32, p: S) { let r = radii.iter().fold(0.0f32, |a, b| a.max(*b)); let sg = self.tseg(segs, r); let mut m = tube(pts, radii, sg); if self.uncapped(r) { m.idx.truncate(m.idx.len() - sg as usize * 6) } self.put(m, p) }
    /// Surface of revolution about Y, (radius, y) bottom to top.
    pub fn lathe(&mut self, at: Vec3, prof: &[(f32, f32)], segs: u32, p: S) { let q: Vec<Vec2> = prof.iter().map(|a| vec2(a.0, a.1)).collect(); let m = lathe(&q, self.segs(segs)); self.put(m.at(at), p) }
    /// Extruded XY polygon, thickness along Z, centred, placed by x.
    pub fn ex(&mut self, poly: &[Vec2], depth: f32, bev: f32, x: Mat4, p: S) { let m = extrude(poly, depth, self.bev(bev)); let m = if p.w > 0 && self.hi() && bev > 0.0 { let h = depth * 0.5; m.map(|v| if v.pos[2].abs() < h - 1e-5 && v.nrm[2].abs() < 118 { v.wind = p.w * 80 }) } else { m }; self.put(m.transform(x), p) }
    pub fn ball(&mut self, c: Vec3, r: f32, segs: u32, p: S) { let m = sphere(r, self.segs(segs).max(6)); self.put(m.at(c), p) }
    pub fn ring(&mut self, c: Vec3, q: Quat, big: f32, r: f32, segs: u32, p: S) { let n = self.segs(segs) as usize; let k = if r < 0.007 || self.thrift && self.lod > 0 { 3 } else if self.thrift && r < 0.0145 { 4 } else { self.pick(5, 4, 3) }; let m = sheet(n + 1, k + 1, 85.0, |i, j| { let (u, v) = (i as f32 / n as f32 * TAU, j as f32 / k as f32 * TAU); let b = big + r * v.cos(); vec3(u.cos() * b, -v.sin() * r, u.sin() * b) }); self.put(m.rot(q).at(c), p) }
    /// Bolt or rivet head, close view only.
    pub fn bolt(&mut self, c: Vec3, n: Vec3, r: f32, p: S) { if self.lod > 0 { return } self.put(cyl(r, r * 0.78, r * 0.65, if self.thrift { 4 } else { 5 }, 0.0, 2).rot(Quat::from_rotation_arc(Vec3::Y, n.normalize_or(Vec3::Y))).at(c), p) }
    /// Flat strap following a path; `side` = direction of its width.
    pub fn strap(&mut self, pts: &[Vec3], side: Vec3, w: f32, th: f32, p: S) { let n = pts.len(); let sec = [vec2(w * 0.5, th), vec2(w * 0.5, 0.0), vec2(-w * 0.5, 0.0), vec2(-w * 0.5, th)]; let m = skin(n, &sec, !self.open, !self.open, 30.0, |i| { let d = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Z); let x = (side - d * side.dot(d)).normalize_or(Vec3::X); (pts[i], x, d.cross(x)) }); self.put(m, p) }
    /// Upholstery (behind the truck's glass the channels are simpler): footprint w (x) by h (y), thickness d toward +Z from z = 0, soft edge r, `ch` stitched channels across x.
    pub fn pad(&mut self, w: f32, h: f32, d: f32, r: f32, ch: usize, x: Mat4, p: S) {
        if self.lod > 0 { let m = cbox(vec3(w, h, d), if self.lod == 1 && !self.thrift { r * 0.6 } else { 0.0 }, false, 0, 0.0).at(vec3(0.0, 0.0, d * 0.5)); return self.put(m.transform(x), p) }
        let e = 2; let edge = |half: f32, mid: &[f32]| -> Vec<(f32, f32)> { let mut o = vec![(-half, 0.0)]; for i in 0..=e { let a = i as f32 / e as f32 * FRAC_PI_2; o.push((-half + r * (1.0 - a.cos()), a.sin())) } for q in mid { o.push((*q, 1.0)) } for i in 0..=e { let a = (1.0 - i as f32 / e as f32) * FRAC_PI_2; o.push((half - r * (1.0 - a.cos()), a.sin())) } o.push((half, 0.0)); o };
        let (iw, n) = (w * 0.5 - r, ch.max(1)); let mut mx = vec![]; for c in 0..n { for q in if self.thrift && self.r > 2.5 { &[0.0, 0.5][..] } else { &[0.0, 0.16, 0.84] }.iter().copied() { if c == 0 && q == 0.0 { continue } mx.push(-iw + 2.0 * iw * (c as f32 + q) / n as f32) } } let us = edge(w * 0.5, &mx); let vs = edge(h * 0.5, &[0.0]);
        let m = sheet(us.len(), vs.len(), 60.0, |i, j| { let (u, v) = (us[i], vs[j]); let f = ((u.0 + iw) / (2.0 * iw) * n as f32).fract(); let gr = if n > 1 && u.0.abs() < iw * 0.999 { 1.0 - 0.16 * (1.0 - (f * PI).sin().abs().powf(0.35)) } else { 1.0 }; let belly = 1.0 + 0.10 * (1.0 - (v.0 / (h * 0.5)).powi(2)); let base = d - r; let lift = u.1.min(v.1); vec3(u.0, v.0, if lift <= 0.0 { 0.0 } else { base + r * lift } * if lift >= 1.0 { gr * belly } else { 1.0 }) });
        self.put(m.transform(x), p)
    }
    /// A sheet of metal on surface `f(a, b)` (parameters roughly in metres) inside `outer` minus `holes`, facing `out`: rolled edge, turned-in flange, own mesh grid.
    /// Neighbouring panels are drawn a finger's width apart: that gap over a dark backing is the shut line.
    pub fn panel(&mut self, f: Surf, out: Vec3, outer: &[Vec2], holes: &[Vec<Vec2>], o: Pn, p: S) {
        let (lo, hi) = outer.iter().fold((Vec2::MAX, Vec2::MIN), |q, v| (q.0.min(*v), q.1.max(*v))); let c = (lo + hi) * 0.5; let e = 0.004;
        let cross = |q: Vec2, sg: f32| { let g = |a: f32, b: f32| f(a * sg, b); (g(q.x + e, q.y) - g(q.x - e, q.y)).cross(g(q.x, q.y + e) - g(q.x, q.y - e)) }; let sg = if cross(c, 1.0).dot(out) < 0.0 { -1.0 } else { 1.0 };
        let fix = |l: &[Vec2], ccw: bool| -> Vec<Vec2> { let mut l: Vec<Vec2> = l.iter().map(|q| vec2(q.x * sg, q.y)).collect(); if (area2(&l) > 0.0) != ccw { l.reverse() } l };
        let g = |q: Vec2, h: f32| { let n = cross(q, sg).normalize_or(out); f(q.x * sg, q.y) + n * h }; let (lo, hi) = if sg < 0.0 { (vec2(-hi.x, lo.y), vec2(-lo.x, hi.y)) } else { (lo, hi) };
        let kf = self.pick(1.35, 2.6, 9.0); let b = if self.lod == 0 { o.b } else { 0.0 }; let nx = ((hi.x - lo.x) / (o.cx * kf)).ceil().max(1.0) as usize; let ny = ((hi.y - lo.y) / (o.cy * kf)).ceil().max(1.0) as usize; let lines = |l: &[f32], a: f32, b: f32, n: usize, sg: f32| -> Vec<f32> { if l.is_empty() || self.lod > 1 && l.len() < 15 { return lin(a, b, n) } let mut o: Vec<f32> = l.iter().map(|v| v * sg).filter(|v| *v > a + 0.004 && *v < b - 0.004).collect(); o.extend([a, b]); o.sort_by(f32::total_cmp); if self.lod > 0 { let k = o.len(); let st = self.pick(1, 2, 4); o = o.into_iter().enumerate().filter(|(i, _)| i % st == 0 || *i + 1 == k).map(|q| q.1).collect() } o }; let (xs, ys) = (lines(o.xs, lo.x, hi.x, nx, sg), lines(o.ys, lo.y, hi.y, ny, 1.0)); let (nx, ny) = (xs.len() - 1, ys.len() - 1);
        // loops as (point on the flat, point on the rim)
        let mut loops: Vec<Vec<(Vec2, Vec2)>> = vec![];
        for (li, l) in std::iter::once(outer).chain(holes.iter().map(|h| h.as_slice())).enumerate() { let l = fix(l, li == 0); let n = l.len();
            let ins: Vec<Vec2> = (0..n).map(|i| { let e0 = (l[i] - l[(i + n - 1) % n]).normalize_or_zero(); let e1 = (l[(i + 1) % n] - l[i]).normalize_or_zero(); let (n0, n1) = (e0.perp(), e1.perp()); let m = (n0 + n1).normalize_or(n0); l[i] + m * (b / m.dot(n0).max(0.4)) }).collect(); let mut q = vec![];
            for i in 0..n { let j = (i + 1) % n; let (a, d) = (ins[i], ins[j]); let mut ts = vec![0.0f32]; for x in &xs { let k = (x - a.x) / (d.x - a.x); if k.is_finite() && k > 0.02 && k < 0.98 { ts.push(k) } } for y in &ys { let k = (y - a.y) / (d.y - a.y); if k.is_finite() && k > 0.02 && k < 0.98 { ts.push(k) } }
                ts.sort_by(f32::total_cmp); ts.dedup_by(|a, b| (*a - *b).abs() < 1e-4); for k in ts { q.push((a.lerp(d, k), l[i].lerp(l[j], k))) } }
            loops.push(q); }
        let mut m = MeshData::new(); let vert = |m: &mut MeshData, q: Vec2, h: f32, w: u8| { let mut v = Vertex::new(g(q, h), Vec3::Y, vec2(q.x, -q.y)); v.wind = w; m.verts.push(v); m.verts.len() as u32 - 1 };
        let ring: Vec<Vec2> = loops[0].iter().map(|q| q.0).collect(); let cut: Vec<Vec<Vec2>> = loops[1..].iter().map(|h| { let mut c: Vec<Vec2> = h.iter().map(|q| q.0).collect(); c.reverse(); c }).collect(); // holes must be convex; now counter-clockwise
        let half = |p: &[Vec2], a: Vec2, d: Vec2, inside: bool| -> Vec<Vec2> { let n = p.len(); let s = |q: Vec2| { let k = (d - a).normalize_or_zero().perp_dot(q - a); if inside { k } else { -k } }; let mut o = vec![]; for i in 0..n { let (u, v) = (p[i], p[(i + 1) % n]); let (du, dv) = (s(u), s(v)); if du >= -1e-6 { o.push(u) } if (du > 1e-6 && dv < -1e-6) || (du < -1e-6 && dv > 1e-6) { o.push(u.lerp(v, du / (du - dv))) } } o };
        let clean = |mut c: Vec<Vec2>| -> Vec<Vec2> { loop { let n = c.len(); if n < 3 { return vec![] } let bad = (0..n).find(|&i| { let (a, b, d) = (c[(i + n - 1) % n], c[i], c[(i + 1) % n]); a.distance_squared(b) < 1e-10 || ((b - a).perp_dot(d - b).abs() < 1e-9 && (b - a).dot(d - b) < 0.0) }); match bad { Some(i) => { c.remove(i); } None => return if area2(&c) < 1e-7 { vec![] } else { c } } } };
        let clip = |p: &[Vec2], ax: usize, v: f32, keep_hi: bool| -> Vec<Vec2> { let mut o = vec![]; let n = p.len(); for i in 0..n { let (a, b) = (p[i], p[(i + 1) % n]); let (da, db) = if keep_hi { (a[ax] - v, b[ax] - v) } else { (v - a[ax], v - b[ax]) }; if da >= -1e-6 { o.push(a) } if (da > 1e-6 && db < -1e-6) || (da < -1e-6 && db > 1e-6) { let mut q = a.lerp(b, da / (da - db)); q[ax] = v; o.push(q) } } o };
        for i in 0..nx { let col = clip(&clip(&ring, 0, xs[i], true), 0, xs[i + 1], false); if col.len() < 3 { continue } for j in 0..ny { let c = clip(&clip(&col, 1, ys[j], true), 1, ys[j + 1], false);
            // take the holes out: slice off what lies outside each hole edge, the rest falls into the hole
            let mut todo = vec![clean(c)]; for h in &cut { let (hl, hh) = h.iter().fold((Vec2::MAX, Vec2::MIN), |q, v| (q.0.min(*v), q.1.max(*v))); let mut next = vec![]; for p in todo { if p.is_empty() || p.iter().all(|q| q.x <= hl.x) || p.iter().all(|q| q.x >= hh.x) || p.iter().all(|q| q.y <= hl.y) || p.iter().all(|q| q.y >= hh.y) { next.push(p); continue } let mut rest = p; let n = h.len(); for e in 0..n { if rest.is_empty() { break } let (a, d) = (h[e], h[(e + 1) % n]); if a.distance_squared(d) < 1e-10 { continue } let o = clean(half(&rest, a, d, false)); if !o.is_empty() { next.push(o) } rest = clean(half(&rest, a, d, true)); } } todo = next }
            for c in todo { if c.len() < 3 { continue } let base = m.verts.len() as u32; for q in &c { vert(&mut m, *q, o.off, 0); } for t in triangulate(&c).chunks(3) { let q = [0, 1, 2].map(|k| c[t[k] as usize]); if (q[1] - q[0]).perp_dot(q[2] - q[0]) > 1e-9 { m.idx.extend(t.iter().map(|i| base + i)) } } } } }
        if o.back { let n = m.verts.len(); let mut bk = m.clone(); for (v, q) in bk.verts.iter_mut().zip(m.verts.clone()) { v.pos = g(vec2(q.uv[0], -q.uv[1]), o.off - o.d).into() } for c in bk.idx.chunks_mut(3) { c.swap(1, 2) } debug_assert!(n == bk.verts.len()); m.append(&bk); }
        if self.lod < 2 { let w = if self.lod == 0 { p.w * 80 } else { 0 }; let mut rings: Vec<(f32, f32, u8)> = if b > 0.0 { if b > if self.thrift { 0.0135 } else { 0.0115 } { vec![(0.0, 0.0, 0), (0.0, 0.0, w), (0.70, -b * 0.30, w), (1.0, -b, w), (1.0, -b, 0), (1.0, -o.d, 0)] } else { vec![(0.0, 0.0, 0), (0.0, 0.0, w), (1.0, -b, w), (1.0, -b, 0), (1.0, -o.d, 0)] } } else { vec![(1.0, 0.0, 0), (1.0, -o.d, 0)] }; if self.thrift && (o.off > 0.0 && o.off <= b + 0.0025 || self.lod == 1 && !o.back && o.d < 0.055) { rings.truncate(rings.len() - 2) } else if self.thrift && o.d <= 0.0 { rings.truncate(rings.len() - 2) }
            for l in &loops { let n = l.len(); let id: Vec<Vec<u32>> = rings.iter().map(|r| l.iter().map(|q| vert(&mut m, q.0.lerp(q.1, r.0), o.off + r.1, r.2)).collect()).collect();
                for (r, w) in id.windows(2).enumerate() { if rings[r].0 == rings[r + 1].0 && rings[r].1 == rings[r + 1].1 { continue } for i in 0..n { let j = (i + 1) % n; m.idx.extend([w[0][i], w[1][i], w[1][j], w[0][i], w[1][j], w[0][j]]) } } } }
        self.put(m.smooth_normals(50.0), p)
    }
    /// Lay a flat drawing (XY, facing +Z) onto surface `f`, `h` above it. `place` maps drawing x, y to surface parameters.
    pub fn decal(&mut self, m: MeshData, f: Surf, out: Vec3, h: f32, place: impl Fn(Vec2) -> Vec2, p: S) {
        if self.lod > 1 { return } let h = if self.dmg == 1 || self.dmg == 2 { h + 0.006 } else { h }; let e = 0.004; let g = |q: Vec2| { let n = (f(q.x + e, q.y) - f(q.x - e, q.y)).cross(f(q.x, q.y + e) - f(q.x, q.y - e)).normalize_or(out); f(q.x, q.y) + n * h * n.dot(out).signum() };
        let mut m = m; for v in &mut m.verts { v.pos = g(place(vec2(v.pos[0], v.pos[1]))).into() } let m = face(m, 30.0, |_| out); self.put(m, p)
    }
    /// Ranging band: coral / cream / ink cuffs, 3:1:1.
    pub fn bands(&mut self, a: Vec3, b: Vec3, r: f32, segs: u32) { for (f0, f1, p) in [(0.0, 0.6, CORAL), (0.6, 0.8, s(Mat::MetalPainted, 0xE9DDC3)), (0.8, 1.0, INK)] { let (p0, p1) = (a.lerp(b, f0), a.lerp(b, f1)); let m = cyl(r, r, p0.distance(p1), self.segs(segs), 0.0, 3); self.put(m.rot(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y))).at(p0), p) } }
    /// Ragged scrape down to undercoat and metal on surface `f`, centred at c, half length a along the first parameter, half height b.
    pub fn scrape(&mut self, f: Surf, out: Vec3, c: Vec2, a: f32, b: f32, seed: i32) { self.scrape_in(f, out, c, a, b, seed, [s(Mat::MetalPainted, 0x57483F), ZINC]) }
    /// Paint rubbed through along the longer of `a` and `b`: a few overlapping slivers, first the undercoat, then what lies below it.
    pub fn scrape_in(&mut self, f: Surf, out: Vec3, c: Vec2, a: f32, b: f32, seed: i32, coats: [S; 2]) {
        if self.lod > 1 { return } let (long, wide, turn) = if a >= b { (a, b, false) } else { (b, a, true) }; let wide = wide.min(long * 0.34); let n = self.pick(if self.thrift { 4 } else { 6 }, if self.thrift { 2 } else { 3 }, 0);
        for (i, p) in coats.into_iter().enumerate() { if self.lod == 1 && i == 1 { continue } let mut m = MeshData::new(); let n = if i == 0 { n } else { n.min(if self.thrift { 2 } else { 4 }) };
            for q in 0..n { let h = |s: u32| hash2(q as i32, seed, s); let row = (q as f32 + 0.5) / n as f32 * 2.0 - 1.0; let l = long * (0.45 + 0.55 * h(1)) * (1.0 - 0.45 * row * row) * if i == 0 { 1.0 } else { 0.62 }; let x0 = (h(2) - 0.5) * long * 0.55; let y0 = row * wide * 0.8; let w = wide * (0.09 + 0.11 * h(3)) * if i == 0 { 2.0 } else { 0.8 };
                let l: Vec<Vec2> = [(-1.0, 0.1), (-0.55, -0.7), (0.05, -1.0), (0.6, -0.55), (1.0, -0.1), (0.5, 0.8), (-0.1, 0.9), (-0.6, 0.6)].iter().enumerate().map(|(e, v)| { let v = vec2(x0 + v.0 * l, y0 + v.1 * w * (0.7 + 0.6 * h(10 + e as u32)) + v.0 * wide * 0.10); if turn { vec2(-v.y, v.x) } else { v } }).collect();
                let b0 = m.verts.len() as u32; for v in &l { m.verts.push(Vertex::new(v.extend(0.0), Vec3::Z, vec2(v.x, -v.y))) } for e in 1..7u32 { m.idx.extend([b0, b0 + e, b0 + e + 1]) } }
            self.decal(m, f, out, 0.0052 + 0.0014 * i as f32, |q| c + q, p) }
    }

    // ---- shared parts
    /// Road wheel about X, outer face toward +X. `n` lugs per side.
    pub fn wheel(&mut self, r: f32, w: f32, n: u32, rim_r: f32, rim: S, hub: S) { self.wheel_round(r, w, n, rim_r, 32, rim, hub) }
    /// The same with `round` segments on the rim from near by; tyre, hub and holes follow it.
    pub fn wheel_round(&mut self, r: f32, w: f32, n: u32, rim_r: f32, round: u32, rim: S, hub: S) {
        let lay = |m: MeshData| m.rz(-FRAC_PI_2); let la = |p: &[(f32, f32)], sg: u32| lathe(&p.iter().map(|q| vec2(q.0, q.1)).collect::<Vec<_>>(), sg); let h = w * 0.5; let rr = rim_r;
        if self.lod == 2 { self.put(lay(la(&[(0.0, -h * 0.7), (r * 0.98, -h * 0.9), (r * 0.98, h * 0.9), (rr, h * 0.86)], 9)), TYRE); self.put(lay(la(&[(rr, h * 0.86), (0.0, h * 0.5)], 9)), rim); return }
        if self.thrift && !self.hi() { return self.wheel_mid(r, w, rim_r, rim, hub) }
        let hi = self.hi(); let fine = round > 24; let sg = if !hi { 14 } else if fine { 28 } else { 20 }; let base = r - 0.024 - r * 0.012;
        let tyre: Vec<(f32, f32)> = if hi { let mut p = vec![(rr - 0.01, -h * 0.85), (r * 0.915, -h), (base, -h * 0.80), (base, h * 0.80), (r * 0.915, h * 0.98), (r * 0.825, h * 1.005), (r * 0.800, h * 1.005 + 0.010), (r * 0.745, h * 1.02), (rr + 0.004, h * 0.95)]; if !fine { p.remove(5); } /* the ring keeps its inner step */ p } else { vec![(rr, -h * 0.85), (r * 0.93, -h), (r, -h * 0.75), (r, h * 0.75), (r * 0.93, h), (rr, h * 0.88)] };
        self.put(lay(la(&tyre, sg)), TYRE);
        if hi { // staggered shoulder lugs with a wrapped-over toe, and a zig-zag centre rib of blocks
            let mut m = MeshData::new(); let mut block = |x: [f32; 3], rad: [f32; 3], a: f32, hw: f32, skew: f32| { let rib = rad[0] == rad[2]; // x stations from the centre outward, radius at each, half angle, skew over the block
                let lowr = base - 0.012; let at = |i: usize, s: f32, top: bool, sh: f32| { let (xx, rt) = (x[i], if top { rad[i] } else { (lowr).min(rad[i] - 0.015) }); let ang = a + skew * i as f32 * 0.5 + s * (hw + if top { 0.0 } else { 0.012 }) * sh; vec3(xx, rt * ang.cos(), rt * ang.sin()) };
                let mut q = |p: [Vec3; 4]| { let c = (p[0] + p[2]) * 0.5; let o = m.verts.len() as u32; for v in p { m.verts.push(Vertex::new(v, Vec3::Y, vec2(v.x, v.y + v.z))) } let mid = { let am = a + skew * 0.5; vec3((x[0] + x[2]) * 0.5, (rad[0] - 0.02) * am.cos(), (rad[0] - 0.02) * am.sin()) }; if (p[1] - p[0]).cross(p[2] - p[0]).dot(c - mid) > 0.0 { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } else { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } };
                for i in 0..2 { let (s0, s1) = (1.0, 1.0); q([at(i, -1.0, true, s0), at(i, 1.0, true, s0), at(i + 1, 1.0, true, s1), at(i + 1, -1.0, true, s1)]); for s in [-1.0, 1.0] { if rib && i == 1 { continue } if rib { q([at(0, s, true, s0), at(0, s, false, s0), at(2, s, false, s1), at(2, s, true, s1)]) } else { q([at(i, s, true, s0), at(i, s, false, s0), at(i + 1, s, false, s1), at(i + 1, s, true, s1)]) } } }
                q([at(0, -1.0, true, 1.0), at(0, 1.0, true, 1.0), at(0, 1.0, false, 1.0), at(0, -1.0, false, 1.0)]); };
            let st = TAU / n as f32; for i in 0..n { let a = i as f32 * st; for (sd, ph) in [(1.0f32, 0.0), (-1.0, 0.5)] { let long = if i % 2 == 0 { 0.20 } else { 0.34 }; block([sd * h * long, sd * h * 0.86, sd * h * 1.012], [r, r - 0.004, r * 0.845], a + ph * st, st * 0.27, 0.10 * sd); } if i % 2 == 0 { block([-h * 0.12, 0.0, h * 0.12], [r, r, r], a + st * 0.25, st * 0.42, 0.12) } }
            self.put(lay_x(m.smooth_normals(28.0)), TYRE.k(1.06));
        }
        // rim: outer lip, barrel, dished disc with oval holes, hub and nuts
        let d0 = h * 0.42; let prof: Vec<(f32, f32)> = if hi { vec![(rr + 0.012, h * 0.86), (rr + 0.006, h * 0.94), (rr - 0.014, h * 0.89), (rr - 0.034, d0 + 0.01), (rr * 0.80, d0 - 0.006), (rr * 0.27, d0 + 0.024)] } else { vec![(rr + 0.004, h * 0.90), (rr - 0.02, h * 0.86), (rr - 0.034, d0), (rr * 0.40, d0 + 0.03), (0.0, d0 + 0.05)] };
        self.put(lay(la(&prof, if hi { round } else { 12 })), rim); if !hi { self.keep = true; self.put(lay(la(&[(rr * 0.31, d0 + 0.02), (rr * 0.26, d0 + 0.07), (0.0, d0 + 0.08)], 7)), hub); self.keep = false } self.put(lay(la(&[(0.0, -h * 0.35), (rr, -h * 0.80)], 8)), IRON);
        if hi { let nh = 8; for i in 0..nh { let a = i as f32 / nh as f32 * TAU; let rad = rr * 0.72; let nc = if fine { 12 } else { 10 }; let l: Vec<Vec2> = circle(1.0, nc).iter().map(|q| vec2(q.x * rr * 0.115, q.y * rr * 0.15)).collect(); let mut m = MeshData::new(); for q in &l { m.verts.push(Vertex::new(vec3(0.0, q.x, q.y), Vec3::X, *q)) } for q in 1..nc as u32 - 1 { m.idx.extend([0, q, q + 1]) } let x0 = d0 + 0.0075; self.put(face(m, 30.0, |_| Vec3::X).at(vec3(x0, rad, 0.0)).rx(a), SEAM); }
            let m = lay(la(&[(rr * 0.30, d0 + 0.012), (rr * 0.29, d0 + 0.055), (rr * 0.20, d0 + 0.072), (0.0, d0 + 0.080)], round / 2 + 2)); self.put(m, hub); for i in 0..6 { let a = i as f32 / 6.0 * TAU; self.bolt(vec3(d0 + 0.015, rr * 0.46 * a.cos(), rr * 0.46 * a.sin()), Vec3::X, rr * 0.055, CHROME) } }
    }
    /// The wheel from 25 m: the lugs are a toothed shoulder, light on the teeth and dark between them, half a step apart left and right.
    fn wheel_mid(&mut self, r: f32, w: f32, rr: f32, rim: S, hub: S) {
        let lay = |m: MeshData| m.rz(-FRAC_PI_2); let la = |p: &[(f32, f32)], sg: u32| lathe(&p.iter().map(|q| vec2(q.0, q.1)).collect::<Vec<_>>(), sg); let h = w * 0.5; let n = 24usize; let d0 = h * 0.42;
        let tooth = |i: usize, off: usize| if (i + off) % 2 == 0 { r * 0.99 } else { r * 0.905 };
        let ring = |i: usize, x: f32, q: f32| { let a = i as f32 / n as f32 * TAU; vec3(x, q * a.cos(), q * a.sin()) };
        let tread = sheet(n + 1, 2, 22.0, |i, j| if j == 0 { ring(i, -h * 0.97, tooth(i, 1)) } else { ring(i, h * 0.97, tooth(i, 0)) }); self.put(face(tread, 22.0, |p| vec3(0.0, p.y, p.z)).map(|v| { let q = v.p(); if q.y.hypot(q.z) < r * 0.95 { v.wind = GROOVE } }), TYRE.k(1.15));
        self.put(face(sheet(n + 1, 2, 40.0, |i, j| if j == 0 { ring(i, -h * 0.97, tooth(i, 1)) } else { ring(i, -h * 0.90, r * 0.78) }), 40.0, |_| -Vec3::X), TYRE); self.put(face(sheet(n + 1, 2, 40.0, |i, j| if j == 0 { ring(i, h * 0.97, tooth(i, 0)) } else { ring(i, h * 0.95, rr) }), 40.0, |_| Vec3::X), TYRE);
        self.put(lay(la(&[(0.0, -h * 0.5), (rr, -h * 0.84), (r * 0.83, -h * 0.89)], 10)), TYRE); self.put(lay(la(&[(rr + 0.003, h * 0.93), (rr - 0.034, d0), (rr * 0.40, d0 + 0.03), (0.0, d0 + 0.05)], 9)), rim);
        self.keep = true; self.put(lay(la(&[(rr * 0.31, d0 + 0.02), (rr * 0.26, d0 + 0.07), (0.0, d0 + 0.08)], 6)), hub); self.keep = false
    }
    /// Lamp facing -Z at `c`: deep bowl, bezel, domed lens with ribs. `glow` replaces the lens by a lit one.
    pub fn lamp(&mut self, c: Vec3, r: f32, depth: f32, body: S, lens: S) {
        self.at(t(c.x, c.y, c.z) * rx(-FRAC_PI_2), |k| { let sg = if r > 0.07 { 20 } else { 13 };
            if k.thrift { let sg = lens_seg(k, r); let was = k.keep; if k.lod == 2 { k.keep = r > 0.07; let m = lathe(&[vec2(r * 0.6, -depth), vec2(r, 0.0)], sg); k.put(m, body) } else { let p: &[(f32, f32)] = if r > 0.07 && k.lod == 0 { &[(0.55, -depth), (1.02, -depth * 0.40), (1.07, 0.002), (0.98, 0.016), (0.89, -0.002)] } else if k.lod == 0 { &[(0.85, -depth), (1.09, 0.003), (0.92, 0.008)] } else { &[(0.60, -depth), (1.06, 0.004), (0.93, 0.006)] }; let m = lathe(&p.iter().map(|q| vec2(q.0 * r, q.1)).collect::<Vec<_>>(), sg); if k.lod == 0 || r > 0.07 { k.put(m, body) } k.keep = true } let m = lathe(&lens_prof(k, r, 0.0), sg); k.put(m, lens); k.keep = was; return }
            if k.lod == 2 { k.c(vec3(0.0, -depth, 0.0), r * 0.9, r, depth, 12, 0.0, body); k.lathe(vec3(0.0, 0.002, 0.0), &[(r * 0.88, 0.0), (0.0, 0.004)], 12, lens); return }
            k.lathe(Vec3::ZERO, &[(r * 0.55, -depth), (r * 0.98, -depth * 0.45), (r * 1.06, 0.002), (r * 0.99, 0.014), (r * 0.90, -0.002)], sg, body); let was = k.keep; k.keep = true; k.lathe(Vec3::ZERO, &[(r * 0.94, 0.0), (r * 0.62, r * 0.15), (0.0, r * 0.22)], sg, lens); k.keep = was; })
    }
    /// Plate w x h facing -Z with one clipped corner (upper right when read), dark rim and lettering.
    pub fn plate(&mut self, x: Mat4, w: f32, h: f32, txt: &str, face_: S, ink: S) { if self.lod > 1 { return } self.at(x, |k| { let c = h * 0.24; if k.thrift && !k.hi() { let l = clip_rect(w, h, 0.0, c, -1.0); let mut m = MeshData::new(); for q in &l { m.verts.push(Vertex::new(vec3(q.0, q.1, -0.006), -Vec3::Z, vec2(q.0, -q.1))) } m.idx = vec![0, 1, 2, 0, 2, 3, 0, 3, 4]; return k.put(face(m, 30.0, |_| -Vec3::Z), face_) } if k.thrift { let l = poly(&clip_rect(w, h, 0.010, c, -1.0), 1); let n = l.len(); let mut m = MeshData::new(); for q in &l { m.verts.push(Vertex::new(q.extend(-0.006), -Vec3::Z, vec2(q.x, -q.y))) } for i in 1..n as u32 - 1 { m.idx.extend([0, i, i + 1]) } let m = face(m, 30.0, |_| -Vec3::Z).with(face(sheet(n + 1, 2, 60.0, |i, j| l[i % n].extend(if j == 0 { -0.006 } else { 0.008 })), 60.0, |p| vec3(p.x * h / w, p.y, 0.0))); k.put(m, face_) } else { k.ex(&poly(&clip_rect(w, h, 0.012, c, -1.0), 2), 0.012, 0.003, Mat4::IDENTITY, face_) } if k.hi() { let l = clip_rect(w - 0.018, h - 0.018, 0.0, c - 0.006, -1.0); let mut q: Vec<Vec2> = l.iter().map(|p| vec2(-p.0, p.1)).collect(); q.push(q[0]); k.put(ribbon(&q, 0.006, 0.0068).ry(PI), ink); k.put(lettering(txt, h * 0.56, 1.35).at(vec3(0.0, 0.0, 0.0072)).ry(PI), ink) } }) }
    /// Coil spring hanging from y = 0 to -l with its damper.
    pub fn coil(&mut self, l: f32, r: f32, wire: f32, turns: f32, p: S) {
        let (y0, y1) = (-0.05, -l + 0.07);
        if self.thrift { let (turns, wire) = if self.hi() { (turns, wire) } else { (turns * 0.67, wire * 1.3) }; let up = [Vec3::Y, -Vec3::Y]; let n = self.pick((turns * 6.0) as usize, (turns * 3.0) as usize, 0); if n > 0 { let pts: Vec<Vec3> = (0..=n).map(|i| { let q = i as f32 / n as f32; let a = q * turns * TAU; vec3(a.cos() * r, lerp(y0 - wire, y1 + wire, q), a.sin() * r) }).collect(); let sg = self.pick(4, 3, 3); let mut m = tube(&pts, &[wire], sg); m.idx.truncate(m.idx.len() - sg as usize * 6); self.put(m.smooth_normals(95.0), p) } else { let m = cyl(r * 1.1, r * 1.1, y0 - y1, 4, 0.0, 0); self.put(m.at(vec3(0.0, y1, 0.0)), p); return }
            if self.hi() { for (y, d) in [(y0, 1), (y1, 0)] { let m = cyl(r * 1.25, r * 1.25, 0.012, self.segs(12), 0.0, 3); self.blind(&up[d..d + 1], |k| k.put(m.at(vec3(0.0, y - 0.006, 0.0)), ZINC)) } }
            self.open(|k| k.rod(vec3(0.0, y0, 0.0), vec3(0.0, -l * 0.55, 0.0), r * 0.30, 8, CHROME)); let m = cyl(r * 0.52, r * 0.52, l * 0.5 - 0.01, self.segs(10), 0.0, 2); self.put(m.at(vec3(0.0, -l + 0.01, 0.0)), AMBER); for y in [0.0, -l] { let m = cyl(0.022, 0.022, 0.052, self.segs(9), 0.0, 3); self.put(m.at(vec3(0.0, -0.026, 0.0)).rx(FRAC_PI_2).at(vec3(0.0, y, 0.0)), IRON) } return }
        let n = self.pick((turns * 7.0) as usize, (turns * 3.0) as usize, 0); if n > 0 { let pts: Vec<Vec3> = (0..=n).map(|i| { let q = i as f32 / n as f32; let a = q * turns * TAU; vec3(a.cos() * r, lerp(y0 - wire, y1 + wire, q), a.sin() * r) }).collect(); self.tube(&pts, &[wire], 5, p) } else { self.c(vec3(0.0, y1, 0.0), r, r, y0 - y1, 12, 0.0, p) }
        self.c(vec3(0.0, y0 - 0.006, 0.0), r * 1.25, r * 1.25, 0.012, 12, 0.003, ZINC); self.c(vec3(0.0, y1 - 0.006, 0.0), r * 1.25, r * 1.25, 0.012, 12, 0.003, ZINC); self.rod(vec3(0.0, -0.01, 0.0), vec3(0.0, -l * 0.55, 0.0), r * 0.30, 8, CHROME); self.rod(vec3(0.0, -l * 0.5, 0.0), vec3(0.0, -l + 0.01, 0.0), r * 0.52, 10, AMBER);
        for y in [0.0, -l] { self.rod(vec3(0.0, y, -0.026), vec3(0.0, y, 0.026), 0.022, 9, IRON) }
    }
    /// Coil of rope lying around +Y at c.
    pub fn rope_coil(&mut self, c: Vec3, big: f32, r: f32, rows: usize, layers: usize, p: S) { if self.lod == 2 { self.lathe(c, &[(big - r, 0.0), (big + r * 2.0 * rows as f32, 0.0), (big + r * 2.0 * rows as f32, r * 2.0 * layers as f32), (big - r, r * 2.0 * layers as f32)], 12, p); return } for l in 0..layers { for q in 0..rows { let j = self.hash() - 0.5; if self.lod == 1 && q % 2 == 1 { continue } let tilt = Quat::from_euler(EulerRot::XYZ, j * 0.10, 0.0, -j * 0.08); self.ring(c + vec3(j * r, r + l as f32 * r * 1.8, -j * r), tilt, big + q as f32 * r * 1.9, r * if self.lod == 1 { 1.8 } else { 1.0 }, 22, p.k(1.0 + j * 0.12)) } } }
}
fn lens_seg(k: &K, r: f32) -> u32 { if r > 0.07 { k.pick(14, 8, 5) } else { k.pick(9, 6, 5) } }
fn lens_prof(k: &K, r: f32, up: f32) -> Vec<Vec2> { let mut o = vec![vec2(r * 0.94, up)]; if r > 0.07 && k.lod < 2 { o.push(vec2(r * 0.62, r * 0.15 + up)) } o.push(vec2(0.0, r * 0.22 + up)); o }
/// Lit lens lying just over the one `K::lamp` drew.
pub fn disc(k: &mut K, c: Vec3, r: f32, p: S) { if k.thrift { return k.at(t(c.x, c.y, c.z) * rx(-FRAC_PI_2), |k| { let m = lathe(&lens_prof(k, r, 0.006), lens_seg(k, r)); k.put(m, p) }) }
    k.at(t(c.x, c.y, c.z) * rx(-FRAC_PI_2), |k| { let sg = k.pick(18, 12, 12); let m = lathe(&[vec2(r * 0.94, 0.006), vec2(r * 0.72, r * 0.13 + 0.006), vec2(r * 0.40, r * 0.20 + 0.006), vec2(0.0, r * 0.22 + 0.006)], sg); k.put(m, p) }) }
/// Tyre blocks are drawn about X already.
fn lay_x(m: MeshData) -> MeshData { m }

/// A blow: everything within `r` of `c` moves by up to `d`, with crumples.
#[derive(Clone, Copy)]
pub struct Dent { pub c: Vec3, pub r: f32, pub d: Vec3 }
pub const fn dent(c: [f32; 3], r: f32, d: [f32; 3]) -> Dent { Dent { c: Vec3::from_array(c), r, d: Vec3::from_array(d) } }
/// Bend the whole mesh by blows. Normals are rebuilt.
pub fn batter(m: MeshData, ds: &[Dent], crumple: f32) -> MeshData { if ds.is_empty() && crumple <= 0.0 { return m } m.map(|v| { let p0 = v.p(); let mut p = p0; for d in ds { let q = p0.distance(d.c) / d.r; if q < 1.0 { let f = (1.0 - q * q).powi(2); p += d.d * f * (1.0 + 0.55 * noise3(p0 * 6.0, 31)) } } if crumple > 0.0 { p += vec3(noise3(p0 * 3.1, 5), noise3(p0 * 2.7, 6), noise3(p0 * 3.3, 7)) * crumple } v.pos = p.into() }).smooth_normals(42.0) }

/// Turn the texture of a sheet by a quarter: boards run along V in pal_textures (8 across the painted tile, 6 across the rough one). `j` picks the board.
fn lengthwise(m: MeshData, mat: Mat, j: f32) -> MeshData {
    let n = if mat == Mat::WoodRough { 6.0 } else { 8.0 }; let board = mat.info().tile_m / n; let wide = m.verts.iter().fold(1e-4f32, |w, v| w.max(v.uv[1].abs())); let row = (j * n).floor();
    m.map(|v| { let [along, across] = v.uv; v.uv = [(row + 0.5 + (across.abs() / wide - 0.5) * 0.84) * board, along] })
}
/// Vertex mark: the dark bottom of a tyre groove or of a joint between planks.
pub const GROOVE: u8 = 7;
/// Paint drift, road dirt, worn edges, soot for the wreck, then ambient occlusion.
/// Dust and dried mud: thick at the sills, gone at the belt, in tongues and not as a straight line. Paint cannot turn lighter under its tint, so there the mud is a warm darkening; bare parts take the dust's own colour.
fn road_dirt(road: Road, p: Vec3, c: [u8; 3], painted: bool) -> [u8; 3] {
    const DUST: [u8; 3] = [150, 124, 92];
    const DARK: u8 = 90; // rubber and the holes in the disc stay clean inside the rim
    let g = match road {
        Road::Clean => return c,
        Road::Above(y0) => { let tongue = 0.20 * noise3(p * vec3(1.6, 0.5, 2.6), 13) + 0.09 * noise3(p * 6.5, 14); let g = 1.0 - smoothstep(0.42, 1.12, p.y + y0 + tongue); g * (0.85 + 0.3 * noise3(p * 3.1, 15)) }
        Road::Water(y0) => { let y = p.y - y0 + 0.030 * noise3(p * vec3(2.0, 0.5, 2.4), 18); smoothstep(-0.12, -0.03, y) * (1.0 - smoothstep(0.0, 0.13, y)) * (0.75 + 0.35 * noise3(p * 5.0, 19)) }
        // splashed in patches: flank and rim, thickest under the shoulder, the blocks rubbed clean on top
        Road::Tyre(r) => { let q = vec2(p.y, p.z).length() / r; let patch = smoothstep(-0.42, 0.40, noise3(p * vec3(2.0, 5.5, 5.5), 16) + 0.45 * noise3(p * 15.0, 17)); let flank = smoothstep(0.55, 0.88, q) * (1.0 - 0.50 * smoothstep(0.94, 0.99, q)); let rim = if c[0] < DARK { 0.0 } else { 0.42 } * smoothstep(0.24, 0.56, q) * (1.0 - smoothstep(0.58, 0.64, q)); (flank * (0.30 + 0.70 * patch)).max(rim * patch) }
    }.clamp(0.0, 1.0);
    if painted { let d = mul_rgb(c, 1.0 - 0.52 * g); [d[0], (d[1] as f32 * (1.0 - 0.08 * g)) as u8, (d[2] as f32 * (1.0 - 0.28 * g)) as u8] } else { mix_rgb(c, DUST, g * 0.62) }
}
/// Shade where the tyre dives behind the rim: the bead sits lower than the flank.
fn bead_shade(road: Road, p: Vec3, mat: u8) -> f32 { match road { Road::Tyre(r) if mat == TYRE.m as u8 => 1.0 - 0.28 * (1.0 - smoothstep(0.60, 0.72, vec2(p.y, p.z).length() / r)), _ => 1.0 } }
/// Soot round the engine, so that a hurt vehicle is told from a sound one at 30 m; `size` is the part's radius: a smudge when battered, black over the hood (truck) or the engine and the bars right round it (buggy) when smoking. 0 = clean paint, 0.8 = nearly black.
fn soot(p: Vec3, heat: Vec3, size: f32, dmg: u8) -> f32 {
    let (reach, most) = if dmg == 1 { (size * 0.36, 0.62) } else { (size * 0.75 - 0.69, 0.86) }; let q = p - heat; let away = heat.z.signum() * -q.z;
    // the wind draws it towards the other end
    let d = vec3(q.x * 0.85, q.y * 0.9, if away > 0.0 { q.z * 0.62 } else { q.z }).length() / reach; let d = d + 0.24 * noise3(p * vec3(4.2, 3.0, 1.5), 61) + 0.10 * noise3(p * 11.0, 62);
    let near = most * (1.0 - smoothstep(0.35, 1.0, d));
    if dmg == 1 { // it seeps out at the edges and the grille, in patches: the middle of the bonnet keeps its paint
        let edge = 0.55 * (q.x.abs() / 0.6).min(1.0).powi(2) + 0.55 * smoothstep(0.05, 0.45, -away) - 0.30; return near * smoothstep(-0.12, 0.26, edge + 0.55 * noise3(p * 3.6, 63) + 0.25 * noise3(p * 9.0, 64)) }
    // behind a long bonnet the smoke also stains the cab from the shoulder up, out to its rear wall
    let cab = if size > 2.5 { 0.52 * smoothstep(1.35, 1.95, p.y + 0.25 * noise3(p * 2.4, 65)) * (1.0 - smoothstep(2.15, 2.75, away)) * smoothstep(-0.35, 0.30, noise3(p * vec3(2.6, 1.4, 2.6), 66)) } else { 0.0 }; near.max(cab)
}
fn finish(k: K, part: &Part) -> MeshData {
    let (lod, r, dmg) = (k.lod, k.r, k.dmg); let wreck = dmg > 2;
    // where it burns: the same point the smoke comes from (tune.rs)
    let heat = (part.ground && (1..=2).contains(&dmg)).then(|| VehicleKind::ALL.into_iter().find(|k| part.name.split('/').nth(1) == Some(super::rig(*k).name))).flatten().map(|k| super::super::tune::spec(k).bonnet);
    let km = k.m; let own = km.verts.len();
    let m = km.map(|v| { let mark = v.wind; v.wind = 0; let fl = Mat::from_u8(v.mat).info().flags; if v.emis > 0 || fl & (M_GLASS | M_CUTOUT) != 0 { return } let p = v.p(); let mut c = [v.col[0], v.col[1], v.col[2]];
        c = mul_rgb(c, 1.0 + 0.10 * fbm3(p * 0.9, 2, 11) + 0.03 * noise3(p * 4.0, 12));
        c = mul_rgb(road_dirt(part.road, p, c, v.flags & 3 != 0), bead_shade(part.road, p, v.mat));
        if let Some(h) = heat { c = mul_rgb(c, 1.0 - soot(p, h, r, dmg)) }
        if mark == GROOVE { c = mul_rgb(c, 0.55) } else if mark > 0 && !wreck { let lvl = mark as f32 / 80.0; let n = noise3(p * 7.0, 21) * 0.6 + noise3(p * 23.0, 22) * 0.55 + noise3(p * 1.3, 23) * 0.35; let th = 0.62 - 0.19 * lvl - [0.0, 0.20, 0.26, 0.30][dmg.min(3) as usize]; let wood = matches!(Mat::from_u8(v.mat), Mat::WoodRough | Mat::WoodPainted | Mat::WoodPlanks);
            if n > th + 0.30 && !wood && lvl > 1.5 { c = [150, 160, 166]; v.flags &= !3 } else if n > th + 0.16 && !wood { c = [214, 202, 176]; v.flags &= !3 } else if n > th - 0.12 { c = mul_rgb(c, 1.17) } }
        if wreck { let l = (c[0] as f32 * 0.3 + c[1] as f32 * 0.55 + c[2] as f32 * 0.15) / 255.0; let n = fbm3(p * 1.7, 3, 41); let base = mul_rgb([74, 72, 80], 0.72 + 0.55 * l); let c2 = if n > 0.16 { mix_rgb(base, [139, 84, 58], ((n - 0.16) * 4.5).min(0.85)) } else if n < -0.20 { mix_rgb(base, [152, 148, 146], ((-0.20 - n) * 4.0).min(0.7)) } else { base }; c = c2; v.flags = 0; if matches!(Mat::from_u8(v.mat), Mat::Leather | Mat::Fabric | Mat::MetalBare | Mat::Plastic) { v.mat = Mat::MetalPainted as u8 } }
        v.col[..3].copy_from_slice(&c) });
    let fl = [0.30f32, 0.42, 0.55][lod.min(2) as usize]; let mut m = m.bake_ao([24, 16, 10][lod.min(2) as usize], (r * 0.45).clamp(0.12, 1.3), part.ground);
    if m.verts.len() > own { m.verts.truncate(own); m.idx.retain(|i| (*i as usize) < own) }
    for v in &mut m.verts { v.col[3] = if v.mat == Mat::Glass as u8 || v.emis > 0 { 255 } else { ((fl + (1.0 - fl) * v.col[3] as f32 / 255.0) * 255.0) as u8 } }
    // the renderer tints meshes without any flag as a whole: one degenerate flagged triangle opts out
    if m.verts.iter().all(|v| v.flags & 3 == 0) { if let Some(v) = m.verts.first().copied() { let mut v = v; v.flags |= 2; let n = m.verts.len() as u32; m.verts.push(v); m.idx.extend([n, n, n]) } }
    m
}
