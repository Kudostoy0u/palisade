//! Furniture for island homes and shops: stout, repaired, a little crooked. Origin = footprint centre on the floor, front -Z, back flat at +Z.
//! Soft pieces use `puff` (crowned rounded box), `pillow` and `sheet`; ceramics use `rings`; stacked goods use cheap painted quads (`Goods`).
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

pub static PROPS: &[Prop] = &[
    px("sofa", sofa, 1.1, 0.75, true, false),
    px("armchair", armchair, 0.7, 0.62, true, false),
    px("bed", bed, 1.3, 1.1, true, false),
    px("table", table, 1.0, 0.95, true, false),
    px("chair", chair, 0.55, 0.4, true, false),
    px("fridge", fridge, 1.0, 0.9, true, false),
    px("stove", stove, 0.65, 0.62, true, false),
    px("counter", counter, 0.9, 0.85, true, false),
    px("cabinet", cabinet, 1.0, 0.8, true, false),
    px("bookshelf", bookshelf, 1.1, 0.8, true, false),
    px("tv_stand", tv_stand, 0.95, 0.85, true, false),
    px("toilet", toilet, 0.5, 0.4, true, false),
    px("sink", sink, 0.6, 0.5, true, false),
    px("bathtub", bathtub, 1.0, 0.9, true, false),
    px("floor_lamp", floor_lamp, 0.9, 0.6, true, false),
    px("rug", rug, 1.6, 0.8, true, false),
    px("desk", desk, 0.9, 0.85, true, false),
    px("shelf_store", shelf_store, 1.6, 1.3, true, false),
    px("picnic_table", picnic_table, 1.2, 1.0, true, false),
    px("bench", bench, 1.0, 1.0, true, false),
];

// ---- colours ----
const CLOTH: S = s(Mat::Fabric, 0xF3EEE2).tint();
const CLOTH_D: S = s(Mat::Fabric, 0xC4BDB0).tint();
const LINEN: S = s(Mat::Fabric, 0xEFE6D2);
const F_CORAL: S = s(Mat::Fabric, 0xE8694C);
const F_INK: S = s(Mat::Fabric, 0x33456E);
const K_AMBER: S = s(Mat::Knit, 0xDFA243);
const K_CREAM: S = s(Mat::Knit, 0xEFE3CB);
const OAK: S = s(Mat::WoodRough, 0xBE8D5A);
const PINE: S = s(Mat::WoodRough, 0xD3AC76);
const WALNUT: S = s(Mat::WoodRough, 0x865C3E);
const W_BLUE: S = s(Mat::WoodPainted, 0x7FA3BD);
const W_CREAM: S = s(Mat::WoodPainted, 0xEADFC6);
const W_CORAL: S = s(Mat::WoodPainted, 0xE2674A);
const W_TEAL: S = s(Mat::WoodPainted, 0x3F8E8A);
const MINT: S = s(Mat::MetalPainted, 0xA9CDB0);
const ENAMEL: S = s(Mat::Plastic, 0xF1EADB);
const BRASS: S = s(Mat::MetalBare, 0xDDA84C);
const PAPER: S = s(Mat::Flat, 0xF2EAD6);
const SOOT: S = s(Mat::MetalPainted, 0x343A4A);
const GAP: S = s(Mat::Flat, 0x3A3540);
const LEAF: S = s(Mat::Flat, 0x6E9B45);
const F_FLAT: S = s(Mat::Flat, 0xF4EEDF);

// ---- soft and ceramic helpers ----
/// Bulge of a crowned box at p (box half extents h): each face swells by crown[axis], fading to zero at its edges.
fn swell(h: Vec3, crown: Vec3, p: Vec3) -> Vec3 { let q = (p / h).clamp(-Vec3::ONE, Vec3::ONE); let e = Vec3::ONE - (q * q) * (q * q); p + vec3(q.x * crown.x * e.y * e.z, q.y * crown.y * e.x * e.z, q.z * crown.z * e.x * e.y) }
// face bits
const FX: u8 = 1; const NX: u8 = 2; const UP: u8 = 4; const DN: u8 = 8; const BK: u8 = 16; const FR: u8 = 32; // BK = +Z, FR = -Z
/// Rounded box with crowned faces; `faces` skips hidden sides. ~50-70 tris per face at LOD0, 18 at LOD1, 2 at LOD2.
fn puff(k: &mut K, m: Mat4, size: Vec3, r: f32, crown: Vec3, faces: u8, p: S) {
    let h = size * 0.5; let b = r.min(h.min_element() * 0.98); let lod = k.lod;
    let co = |ax: usize| -> Vec<f32> { let w = h[ax]; match lod { 0 => { let mut v = vec![-w, -w + b * 0.4, -w + b]; if w - b > 0.12 && crown.max_element() > 0.0 { v.push(0.0) } if w - b > 0.004 { v.push(w - b) } v.extend([w - b * 0.4, w]); v } 1 => vec![-w, -w + b, w - b, w], _ => vec![-w, w] } };
    let mut o = MeshData::new();
    for f in 0..6usize { if faces >> f & 1 == 0 { continue } let ax = f / 2; let sg = if f % 2 == 0 { 1.0 } else { -1.0 }; let (u, v) = ((ax + 1) % 3, (ax + 2) % 3); let (cu, cv) = (co(u), co(v)); let base = o.verts.len() as u32; let w = cu.len() as u32;
        for y in &cv { for x in &cu { let mut q = Vec3::ZERO; q[ax] = sg * h[ax]; q[u] = *x; q[v] = *y; if lod < 2 { let inn = q.clamp(-h + b, h - b); q = swell(h, crown, inn + (q - inn).normalize_or(Vec3::Y) * b) } o.verts.push(Vertex::new(q, Vec3::Y, Vec2::ZERO)) } }
        for j in 0..cv.len() as u32 - 1 { for i in 0..w - 1 { let a = base + j * w + i; let q = [a, a + 1, a + w + 1, a + w]; if sg > 0.0 { o.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]) } else { o.idx.extend([q[0], q[2], q[1], q[0], q[3], q[2]]) } } } }
    k.put(o.smooth_normals(if lod < 2 { 80.0 } else { 40.0 }).uv_box().transform(m), p);
}
/// Cloth with real thickness: the front face is pushed out a few millimetres so front and back never fight.
fn cloth(m: MeshData) -> MeshData { let mut b = m.clone(); for v in &mut b.verts { let n = -v.n(); v.set_n(n) } for c in b.idx.chunks_mut(3) { c.swap(1, 2) } m.map(|v| v.pos = (v.p() + v.n() * 0.006).into()).with(b) }
/// Short capped cylinder without a hidden underside (knobs, discs, plugs): a third of the cost of `k.c`.
fn disc(k: &mut K, c: Vec3, r0: f32, r1: f32, h: f32, segs: u32, bev: f32, p: S) { let m = cyl(r0, r1, h, k.segs(segs), k.bev(bev), 2).at(c); k.put(m, p) }
/// Low triangular ring lying flat.
fn hob(k: &mut K, c: Vec3, r: f32, w: f32, segs: u32, p: S) { k.lathe(c, &[(r + w, 0.0), (r, w * 1.3), (r - w, 0.0)], segs, p) }
/// Closed cord through `path` (LOD0 only).
fn cord(k: &mut K, m: Mat4, path: &[Vec3], r: f32, segs: usize, p: S) {
    if !k.hi() { return } let n = path.len(); let c = path.iter().sum::<Vec3>() / n as f32;
    let g = grid(&lin(0.0, n as f32, n), &lin(0.0, TAU, segs), 80.0, |u, v| { let i = u.round() as usize % n; let q = path[i]; let tn = (path[(i + 1) % n] - path[(i + n - 1) % n]).normalize_or(Vec3::X); let rad = (q - c).reject_from(tn).normalize_or(Vec3::Y); let up = rad.cross(tn); q + (rad * v.cos() + up * v.sin()) * r });
    k.put(g.transform(m), p);
}
/// Piping around the rim of a `puff` face: `ax`/`sg` pick the face the rim belongs to.
fn piping(k: &mut K, m: Mat4, size: Vec3, r: f32, crown: Vec3, ax: usize, sg: f32, cr: f32, p: S) {
    if !k.hi() { return } let h = size * 0.5; let b = r.min(h.min_element() * 0.98); let (u, v) = ((ax + 1) % 3, (ax + 2) % 3); let mut path = vec![];
    for (q, (su, sv)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0f32)].into_iter().enumerate() {
        for i in 0..3 { let a = (q as f32 + i as f32 * 0.5) * PI * 0.5; let mut c = Vec3::ZERO; c[ax] = sg * (h[ax] - b + b * 0.72); c[u] = su * (h[u] - b) + a.cos() * b * 0.72; c[v] = sv * (h[v] - b) + a.sin() * b * 0.72; path.push(swell(h, crown, c)) }
        let mut c = Vec3::ZERO; c[ax] = sg * (h[ax] - b * 0.28); if q % 2 == 0 { c[v] = sv * (h[v] - b * 0.28) } else { c[u] = su * (h[u] - b * 0.28) } path.push(swell(h, crown, c)) }
    cord(k, m, &path, cr, 3, p);
}
fn pil(w: f32, d: f32, th: f32, dent: f32, u: f32, v: f32, sg: f32) -> Vec3 { let e = ((1.0 - u * u) * (1.0 - v * v)).max(0.0).powf(0.42); vec3(u * w * 0.5 * (1.0 - 0.07 * (1.0 - v * v)), sg * th * 0.5 * e - if sg > 0.0 { dent * (-(u * u * 1.6 + v * v * 2.4) * 2.2).exp() } else { 0.0 }, v * d * 0.5 * (1.0 - 0.07 * (1.0 - u * u))) }
/// Plump cushion lying in XZ with pulled corners; `dent` sinks the middle of the top; `trim` adds an edge cord.
fn pillow(k: &mut K, m: Mat4, w: f32, d: f32, th: f32, dent: f32, p: S, trim: Option<S>) {
    let n: &[f32] = match k.lod { 0 => &[-1.0, -0.86, -0.45, 0.0, 0.45, 0.86, 1.0], 1 => &[-1.0, -0.6, 0.6, 1.0], _ => &[-1.0, 0.0, 1.0] };
    let g = grid(n, n, 180.0, |u, v| pil(w, d, th, dent, u, -v, 1.0)).with({ let n: &[f32] = if k.lod == 0 { &[-1.0, -0.7, 0.0, 0.7, 1.0] } else { n }; grid(n, n, 180.0, |u, v| pil(w, d, th, dent, u, v, -1.0)) }).smooth_normals(120.0); k.put(g.transform(m), p);
    if let Some(c) = trim { let mut q = vec![]; for (a, b) in [((-1.0, -1.0), (1.0, -1.0)), ((1.0, -1.0), (1.0, 1.0)), ((1.0, 1.0), (-1.0, 1.0)), ((-1.0, 1.0), (-1.0, -1.0f32))] { for i in 0..3 { let f = i as f32 / 3.0; q.push(pil(w, d, th, 0.0, lerp(a.0, b.0, f), lerp(a.1, b.1, f), 1.0)) } } cord(k, m, &q, 0.009, 3, c) }
}
/// Decorative band laid on the top of a pillow between u0..u1.
fn pillow_band(k: &mut K, m: Mat4, w: f32, d: f32, th: f32, dent: f32, u0: f32, u1: f32, p: S) { if k.lod > 0 { return } let g = grid(&[u0, u1], &[-0.98, -0.86, -0.45, 0.0, 0.45, 0.86, 0.98], 180.0, |u, v| pil(w, d, th, dent, u, -v, 1.0) + Vec3::Y * 0.004); k.put(g.transform(m), p) }
/// Stack of superellipse rings [y, half x, half z front, half z back, centre z, power]; list them going up the outside, over the rim, down the inside.
fn rings(k: &mut K, m: Mat4, rs: &[[f32; 6]], segs: u32, hard: f32, p: S) {
    let sg = k.segs(segs) as usize; let nz = |a: f32| if a.abs() < 1e-4 { 0.0 } else { a };
    let g = grid(&lin(0.0, TAU, sg), &lin(0.0, rs.len() as f32 - 1.0, rs.len() - 1), hard, |u, v| { let r = rs[v.round() as usize]; let (c, n) = (nz(u.cos()), nz(-u.sin())); let e = 2.0 / r[5]; vec3(c.signum() * c.abs().powf(e) * r[1], r[0], n.signum() * n.abs().powf(e) * if n < 0.0 { r[2] } else { r[3] } + r[4]) });
    k.put(g.transform(m), p);
}
/// Flat plank-like leg, square section, tapering from `wt` at the top to `wb` at the foot.
fn leg(k: &mut K, top: Vec3, foot: Vec3, wt: f32, wb: f32, p: S) {
    let h = top.y - foot.y; let b = k.bev(0.01); let m = cbox(vec3(wt, h, wt), b, true).map(|v| { let f = v.pos[1] / h + 0.5; let q = lerp(wb / wt, 1.0, f); let c = foot.lerp(top, f); v.pos = [v.pos[0] * q + c.x, foot.y + f * h, v.pos[2] * q + c.z] }); k.put(m, p)
}
/// Cabinet door or drawer front: slab + raised field with one clipped corner. `c` = centre of its front plane, `d` thickness.
fn front(k: &mut K, c: Vec3, w: f32, h: f32, p: S, field: S) {
    let e = (w.min(h) * 0.2).clamp(0.03, 0.06); k.b(c + Vec3::Z * 0.011, vec3(w, h, 0.022), 0.006, p); if k.lod > 1 { return }
    let (fw, fh) = (w - e * 2.0, h - e * 2.0); k.ex(&clipped(fw, fh, fw.min(fh) * 0.24), 0.02, 0.007, t(c.x, c.y, c.z - 0.004), field)
}
fn knob(k: &mut K, c: Vec3, r: f32, p: S) { if k.lod > 1 { return } let m = cyl(r * 0.55, r, r * 1.5, k.segs(8), k.bev(r * 0.3), 2).rx(-PI * 0.5).at(c); k.put(m, p) }
/// Bow handle between a and b standing `d` proud toward -Z.
fn pull(k: &mut K, a: Vec3, b: Vec3, d: f32, r: f32, p: S) { if k.lod > 1 { return } let q = -Vec3::Z * d; let u = (b - a) * 0.12; k.pipe(&[a, a + q * 0.85 + u * 0.35, a + q + u, b + q - u, b + q * 0.85 - u * 0.35, b], 0.0, r, 6, p) }
/// Flat printed lettering facing -Z.
fn txt(k: &mut K, c: Vec3, s: &str, h: f32, p: S) { if k.lod > 0 { return } k.put(lettering(s, h, 0.0, 1.3, false).ry(PI).at(c), p) }
/// Coarse LOD2 blocks.
// Far blocks. An end buried in a neighbour would bake black and darken the whole face, so it is pulled back to that neighbour's skin.
fn lo(k: &mut K, l: &[([f32; 3], [f32; 3], S)]) {
    for (i, (c, z, p)) in l.iter().enumerate() {
        let (mut a, mut b) = (Vec3::from(*c) - Vec3::from(*z) * 0.5, Vec3::from(*c) + Vec3::from(*z) * 0.5);
        for x in 0..3 { let (u, v) = ((x + 1) % 3, (x + 2) % 3); for (j, (d, w, _)) in l.iter().enumerate() { if i == j { continue } let (e, f) = (Vec3::from(*d) - Vec3::from(*w) * 0.5, Vec3::from(*d) + Vec3::from(*w) * 0.5);
            if a[u] < e[u] - 1e-4 || b[u] > f[u] + 1e-4 || a[v] < e[v] - 1e-4 || b[v] > f[v] + 1e-4 { continue } let len = b[x] - a[x];
            if b[x] > e[x] && b[x] <= f[x] && e[x] - a[x] > len * 0.6 { b[x] = e[x] - 0.002 } if a[x] < f[x] && a[x] >= e[x] && b[x] - f[x] > len * 0.6 { a[x] = f[x] + 0.002 } } }
        k.b((a + b) * 0.5, b - a, 0.0, *p)
    }
}
/// Lathe with smooth sides at low segment counts; edges sharper than 64 deg stay crisp.
fn turned(k: &mut K, at: Vec3, prof: &[(f32, f32)], segs: u32, p: S) { let n = k.segs(segs) as usize; let m = grid(&lin(0.0, TAU, n), &lin(0.0, prof.len() as f32 - 1.0, prof.len() - 1), 64.0, |u, v| { let q = prof[v.round() as usize]; let i = (u / TAU * n as f32).round() as usize % n; let a = i as f32 / n as f32 * TAU; vec3(a.cos() * q.0, q.1, -a.sin() * q.0) }); k.put(m.at(at), p) }
/// Smooth ball, round even at 7-8 segments.
fn orb(k: &mut K, c: Vec3, r: f32, segs: u32, p: S) { let h = if k.hi() { 5 } else { 3 }; let prof: Vec<(f32, f32)> = (0..=h).map(|i| { let a = (i as f32 / h as f32 - 0.5) * PI; (if i == 0 || i == h { 0.0 } else { a.cos() * r }, a.sin() * r) }).collect(); let n = k.segs(segs) as usize; let m = grid(&lin(0.0, TAU, n), &lin(0.0, h as f32, h), 180.0, |u, v| { let q = prof[v.round() as usize]; let i = (u / TAU * n as f32).round() as usize % n; let a = i as f32 / n as f32 * TAU; vec3(a.cos() * q.0, q.1, -a.sin() * q.0) }); k.put(m.at(c), p) }

/// Cheap painted boxes, tins, books: only the faces a player can see, coloured per quad.
struct Goods(MeshData);
impl Goods {
    fn new() -> Goods { Goods(MeshData::new()) }
    fn quad(&mut self, q: [Vec3; 4], p: S) { let n = (q[1] - q[0]).cross(q[2] - q[0]); let mut m = MeshData::new(); for v in q { m.verts.push(Vertex::new(v, n, Vec2::ZERO)) } m.idx = vec![0, 1, 2, 0, 2, 3]; self.0.append(&m.uv_box().paint(p.m, p.c).flag(p.f).emissive(p.e)); }
    /// Box with base centre at the frame origin. faces: FX|NX|UP|DN|BK|FR
    fn bx(&mut self, x: Mat4, z: Vec3, faces: u8, p: S) { self.bx2(x, z, faces, p, p) }
    fn bx2(&mut self, x: Mat4, z: Vec3, faces: u8, p: S, top: S) {
        let c = |i: u8| x.transform_point3(vec3(if i & 1 > 0 { z.x } else { -z.x } * 0.5, if i & 2 > 0 { z.y } else { 0.0 }, if i & 4 > 0 { z.z } else { -z.z } * 0.5));
        for (bit, q) in [(FX, [1, 3, 7, 5]), (NX, [4, 6, 2, 0]), (UP, [2, 6, 7, 3]), (DN, [0, 1, 5, 4]), (BK, [5, 7, 6, 4]), (FR, [0, 2, 3, 1])] { if faces & bit > 0 { self.quad(q.map(c), if bit == UP { top } else { p }) } }
    }
    /// Label on the front face of such a box: x0..x1, y0..y1 as fractions.
    fn label(&mut self, x: Mat4, z: Vec3, r: [f32; 4], p: S) { let q = [(r[0], r[1]), (r[0], r[3]), (r[2], r[3]), (r[2], r[1])].map(|(a, b)| x.transform_point3(vec3((a - 0.5) * z.x, b * z.y, -z.z * 0.5 - 0.003))); self.quad(q, p) }
    /// Tin: the half facing -Z (turned by yaw), stacked colour bands plus lid.
    fn tin(&mut self, at: Vec3, yaw: f32, r: f32, h: f32, n: usize, body: S, label: S, lid: S, detail: bool) {
        let ring = |y0: f32, y1: f32, r0: f32, r1: f32, p: S, o: &mut MeshData| { let g = grid(&lin(yaw - PI * 0.06, yaw + PI * 1.06, n), &[y0, y1], 80.0, |u, v| vec3(u.cos() * if v == y0 { r0 } else { r1 }, v, -u.sin() * if v == y0 { r0 } else { r1 }) + at); o.append(&g.paint(p.m, p.c)); };
        if detail { ring(0.0, h * 0.16, r, r, body, &mut self.0); ring(h * 0.16, h * 0.84, r * 1.02, r * 1.02, label, &mut self.0); ring(h * 0.84, h, r, r * 0.97, body, &mut self.0) } else { ring(0.0, h, r, r, label, &mut self.0) }
        let mut m = MeshData::new(); for i in 0..=n { let a = yaw + PI * lerp(-0.06, 1.06, i as f32 / n as f32); m.verts.push(Vertex::new(at + vec3(a.cos() * r * 0.97, h, -a.sin() * r * 0.97), Vec3::Y, Vec2::ZERO)) } for i in 1..n as u32 { m.idx.extend([0, i, i + 1]) } self.0.append(&m.uv_box().paint(lid.m, lid.c));
    }
    /// Upright book, spine toward -Z, base centre at the frame origin.
    fn book(&mut self, x: Mat4, z: Vec3, cover: S, band: S, hi: bool, sides: u8) { self.bx2(x, z, FR | UP | sides, cover, PAPER.k(0.93)); if hi { self.label(x, z, [0.08, 0.68, 0.92, 0.82], band); if z.x > 0.035 { self.label(x, z, [0.08, 0.12, 0.92, 0.2], band) } } }
}
const SPINES: [u32; 9] = [0xA8443A, 0x2B9A98, 0x33456E, 0xD9993A, 0x7C4A6B, 0xE2674A, 0x6E8B52, 0xE4D7BA, 0x7FA3BD];
/// Row of books from x0 to x1 standing at y, spines at z. Returns nothing; leaves honest gaps by leaning the last one.
fn row(g: &mut Goods, r: &mut Rng, lod: u8, x0: f32, x1: f32, y: f32, zf: f32, hmax: f32, lean: bool) {
    let mut x = x0; let mut i = 0;
    while x < x1 - 0.02 { let w = r.range(0.028, 0.062).min(x1 - x); let h = hmax * r.range(0.68, 0.97); let d = r.range(0.15, 0.2); let c = *r.pick(&SPINES); let b = *r.pick(&[0xE9DDC3u32, 0xD9A348, 0x26345A]); let j = r.range(0.92, 1.06); let push = r.range(0.0, 0.025);
        let last = x + w > x1 - 0.05; let p = s(Mat::Flat, c).k(j);
        let m = if last && lean { t(x + w * 0.5 + 0.055, y, zf + push + d * 0.5) * rz(0.24) } else { t(x + w * 0.5, y, zf + push + d * 0.5) };
        if lod == 0 { g.book(m, vec3(w - 0.002, h, d), p, s(Mat::Flat, b), true, FX | NX) } else { g.book(m, vec3(w, h, d), p, p, false, if last { NX } else { 0 }) }
        x += w; i += 1; if i > 40 { break } }
}

// ---- seating ----
/// Rolled arm: extruded section with piping and a rosette. Centre x, inner side toward -x.
fn roll_arm(k: &mut K, sc: f32, z0: f32, z1: f32, h: f32) {
    let r = 0.118 * sc; let mut q = vec![vec2(0.1 * sc, 0.1), vec2(0.088 * sc, h - r * 1.75)]; let n = if k.hi() { 8 } else { 4 };
    for i in 0..=n { let a = lerp(-0.5, PI + 0.5, i as f32 / n as f32); q.push(vec2(a.cos() * r + 0.004, h - r + a.sin() * r)) } q.extend([vec2(-0.082 * sc, h - r * 1.75), vec2(-0.09 * sc, 0.1)]);
    k.ex(&q, z1 - z0, 0.028, t(0.0, 0.0, (z0 + z1) * 0.5), CLOTH);
    if k.hi() { let p: Vec<Vec3> = q.iter().map(|v| { let c = vec2(0.004, h - r); let d = *v - c; let w = if v.y > h - r * 1.4 { c + d * (1.0 - 0.012 / d.length()) } else { vec2(v.x - 0.012 * v.x.signum(), v.y) }; vec3(w.x, w.y, z0 + 0.007) }).collect(); k.tube(&p, &[0.009], 4, CLOTH_D); k.at(t(0.004, h - r, z0) * rx(-PI * 0.5), |k| { k.dome(vec3(0.0, -0.004, 0.0), 0.034, 0.02, 8, CLOTH_D) }) }
}
/// Blanket laid over an arm: (x, y) path swept along z with woven stripes and a fringe at the outer end.
fn throw(k: &mut K, path: &[Vec2], z0: f32, z1: f32, main: S, stripe: S) {
    let np = path.len(); let us = |a: f32, b: f32| vec![a, b];
    let f = |z: f32, v: f32| { let i = (v.floor() as usize).min(np - 2); let q = path[i].lerp(path[i + 1], v - i as f32); let w = (v / (np - 1) as f32 - 0.5).abs() * 2.0; let rip = (z * 34.0 + v * 0.5).sin() * 0.007 * w; vec3(q.x + rip, q.y, z + (v * 1.3).sin() * 0.008 + (z - (z0 + z1) * 0.5) * 0.1 * w) };
    let vs = lin(0.0, (np - 1) as f32, np - 1); let l = z1 - z0;
    let cuts: &[(f32, f32, bool)] = if k.lod == 0 { &[(0.0, 0.12, false), (0.12, 0.3, true), (0.3, 0.36, false), (0.36, 0.42, true), (0.42, 0.7, false), (0.7, 0.88, true), (0.88, 1.0, false)] } else { &[(0.0, 0.12, false), (0.12, 0.42, true), (0.42, 0.7, false), (0.7, 0.88, true), (0.88, 1.0, false)] };
    let grids: Vec<_> = cuts.iter().map(|c| (grid(&us(z0 + l * c.0, z0 + l * c.1), &vs, 80.0, |z, v| f(z, v)), c.2)).collect();
    for (g, st) in grids { k.put(cloth(g), if st { stripe } else { main }) }
    if k.hi() { for i in 0..9 { let z = z0 + l * (0.05 + i as f32 / 8.0 * 0.9); let a = f(z, 0.0); k.br(a - Vec3::Y * 0.022 + Vec3::X * 0.002, vec3(0.008, 0.05, 0.016), 0.0, Quat::from_rotation_x((i as f32 * 2.4).sin() * 0.25), main) } }
}
fn sofa(k: &mut K) {
    k.sb(vec3(0.0, 0.23, -0.03), vec3(2.1, 0.46, 0.86)); k.sb(vec3(0.0, 0.63, 0.32), vec3(2.0, 0.42, 0.26)); k.mir(|k| k.sb(vec3(0.94, 0.33, -0.02), vec3(0.24, 0.66, 0.9)));
    if k.lod == 2 { lo(k, &[([0.0, 0.25, -0.04], [1.7, 0.42, 0.84], CLOTH), ([0.0, 0.5, 0.33], [1.8, 0.68, 0.24], CLOTH), ([-0.94, 0.36, -0.02], [0.23, 0.6, 0.9], CLOTH), ([0.94, 0.36, -0.02], [0.23, 0.6, 0.9], CLOTH), ([0.94, 0.54, -0.1], [0.27, 0.26, 0.38], K_AMBER), ([-0.55, 0.63, 0.05], [0.4, 0.38, 0.14], F_CORAL)]); return }
    k.mir(|k| { for z in [-0.39, 0.36] { leg(k, vec3(0.9, 0.12, z), vec3(0.93, 0.0, z * 1.04), 0.085, 0.055, WALNUT) } });
    k.b(vec3(0.0, 0.135, -0.43), vec3(1.7, 0.05, 0.04), 0.01, WALNUT);
    k.b(vec3(0.0, 0.225, -0.02), vec3(1.74, 0.17, 0.86), 0.025, CLOTH);
    let (cs, cc) = (vec3(0.835, 0.17, 0.8), vec3(0.0, 0.042, 0.022)); let (bs, bc) = (vec3(0.82, 0.45, 0.2), vec3(0.012, 0.03, 0.05));
    for (i, x) in [-0.418, 0.418].into_iter().enumerate() { let f = i as f32; let side = if i == 0 { FX } else { NX };
        let m = t(x, 0.375, -0.075) * ry(0.012 - 0.03 * f) * rz(0.008 - 0.02 * f); puff(k, m, cs, 0.06, cc, UP | FR | side, CLOTH); piping(k, m, cs, 0.06, cc, 1, 1.0, 0.009, CLOTH_D);
        let m = t(x, 0.665 - 0.008 * f, 0.19) * rx(0.17 + 0.03 * f) * rz(0.02 - 0.035 * f); puff(k, m, bs, 0.075, bc, UP | FR | FX | NX, CLOTH); piping(k, m, bs, 0.075, bc, 2, -1.0, 0.009, CLOTH_D) }
    puff(k, t(0.0, 0.49, 0.37), vec3(1.86, 0.7, 0.15), 0.06, vec3(0.0, 0.01, 0.0), UP | BK | FX | NX, CLOTH);
    k.mir(|k| k.at(t(0.94, 0.0, 0.0), |k| roll_arm(k, 1.0, -0.47, 0.44, 0.66)));
    let r = 0.133; let mut p = vec![vec2(1.052, 0.27), vec2(1.048, 0.4)]; for i in 0..=5 { let a = lerp(-0.25, PI + 0.3, i as f32 / 5.0); p.push(vec2(0.944 + a.cos() * r, 0.542 + a.sin() * r)) } p.push(vec2(0.79, 0.475)); throw(k, &p, -0.33, 0.02, K_AMBER, K_CREAM);
    let m = t(-0.56, 0.645, 0.0) * ry(0.35) * rx(-1.2) * ry(0.12); pillow(k, m, 0.44, 0.44, 0.17, 0.0, F_CORAL, Some(LINEN)); pillow_band(k, m, 0.44, 0.44, 0.17, 0.0, -0.32, -0.1, LINEN); pillow_band(k, m, 0.44, 0.44, 0.17, 0.0, 0.0, 0.08, LINEN);
}
fn armchair(k: &mut K) {
    k.sb(vec3(0.0, 0.23, -0.04), vec3(0.94, 0.46, 0.86)); k.sb(vec3(0.0, 0.68, 0.3), vec3(0.84, 0.5, 0.26)); k.mir(|k| k.sb(vec3(0.41, 0.325, -0.04), vec3(0.18, 0.65, 0.84)));
    if k.lod == 2 { lo(k, &[([0.0, 0.25, -0.04], [0.7, 0.42, 0.84], CLOTH), ([0.0, 0.56, 0.31], [0.78, 0.74, 0.24], CLOTH), ([-0.41, 0.35, -0.04], [0.18, 0.6, 0.86], CLOTH), ([0.41, 0.35, -0.04], [0.18, 0.6, 0.86], CLOTH), ([0.0, 0.86, 0.28], [0.4, 0.2, 0.26], LINEN)]); return }
    k.mir(|k| { turned(k, vec3(0.38, 0.0, -0.4), &[(0.02, 0.0), (0.028, 0.015), (0.022, 0.05), (0.04, 0.1), (0.04, 0.125)], 8, WALNUT); leg(k, vec3(0.37, 0.12, 0.34), vec3(0.38, 0.0, 0.4), 0.065, 0.045, WALNUT) });
    k.b(vec3(0.0, 0.135, -0.425), vec3(0.64, 0.05, 0.035), 0.01, WALNUT); k.b(vec3(0.0, 0.225, -0.02), vec3(0.7, 0.17, 0.84), 0.025, CLOTH);
    let (cs, cc) = (vec3(0.655, 0.18, 0.76), vec3(0.0, 0.035, 0.02)); let m = t(0.0, 0.38, -0.085) * ry(0.03); puff(k, m, cs, 0.065, cc, UP | FR, CLOTH); piping(k, m, cs, 0.065, cc, 1, 1.0, 0.008, CLOTH_D);
    let (bs, bc) = (vec3(0.68, 0.6, 0.2), vec3(0.0, 0.03, 0.035)); let m = t(0.0, 0.65, 0.25) * rx(0.15); puff(k, m, bs, 0.085, bc, UP | FR | FX | NX, CLOTH); piping(k, m, bs, 0.085, bc, 2, -1.0, 0.008, CLOTH_D);
    if k.hi() { k.at(m, |k| for (x, y) in [(-0.22, 0.02), (-0.075, 0.02), (0.075, 0.02), (0.22, 0.02), (-0.15, -0.1), (0.15, -0.1)] { k.at(t(x, y, -0.127) * rx(-PI * 0.5), |k| k.dome(Vec3::ZERO, 0.018, 0.012, 7, CLOTH_D)) }) }
    k.b(vec3(0.0, 0.52, 0.385), vec3(0.76, 0.79, 0.11), 0.035, CLOTH);
    k.mir(|k| { puff(k, t(0.365, 0.72, 0.2) * ry(0.12) * rx(0.1), vec3(0.095, 0.42, 0.3), 0.045, vec3(0.012, 0.0, 0.01), UP | FR | FX | NX, CLOTH); k.at(t(0.41, 0.0, 0.0), |k| roll_arm(k, 0.8, -0.46, 0.4, 0.62)) });
    // antimacassar with a scalloped, striped edge
    let top = [vec2(0.36, 0.86), vec2(0.35, 0.955), vec2(0.29, 0.985), vec2(0.21, 0.965), vec2(0.16, 0.9), vec2(0.13, 0.8), vec2(0.118, 0.74)]; let us = if k.hi() { lin(-0.2, 0.2, 8) } else { lin(-0.2, 0.2, 2) };
    let g = grid(&us, &lin(0.0, 6.0, 6), 80.0, |x, v| { let q = top[v.round() as usize]; let e = v / 6.0; vec3(-x, q.y - if v > 5.5 { 0.012 * (x * 62.0).sin().abs() } else { 0.0 } - 0.02 * (x / 0.34).powi(2), q.x - 0.008 - 0.004 * e) }); k.put(cloth(g), LINEN); let g = grid(&us, &[4.7, 4.35], 80.0, |x, v| { let q = top[4].lerp(top[5], v - 4.0); vec3(-x, q.y - 0.02 * (x / 0.34).powi(2), q.x - 0.0195) }); k.put(g, F_CORAL);
    k.at(t(-0.412, 0.628, -0.2) * ry(0.35), |k| { k.b(vec3(0.0, 0.014, 0.0), vec3(0.15, 0.022, 0.2), 0.0, PAPER); k.b(vec3(0.0, 0.028, 0.0), vec3(0.16, 0.007, 0.21), 0.0, F_INK); k.b(vec3(0.078, 0.015, 0.0), vec3(0.007, 0.03, 0.21), 0.0, F_INK); k.b(vec3(0.0, 0.032, 0.03), vec3(0.09, 0.003, 0.05), 0.0, PAPER) });
}
/// Section of cloth hanging over a mattress of half width `w`: distance d from the middle -> (x, y drop), corner radius r.
fn hang(d: f32, w: f32, r: f32) -> (Vec2, Vec2) { let a = d.abs(); let sg = d.signum(); let f = w - r; if a <= f { (vec2(d, 0.0), Vec2::Y) } else { let q = (a - f) / r; if q < PI * 0.5 { (vec2(sg * (f + q.sin() * r), -(1.0 - q.cos()) * r), vec2(sg * q.sin(), q.cos())) } else { (vec2(sg * w, -r - (a - f - r * PI * 0.5)), vec2(sg, 0.0)) } } }
fn bed(k: &mut K) {
    k.sb(vec3(0.0, 0.29, -0.03), vec3(1.64, 0.58, 2.04)); k.sb(vec3(0.0, 0.58, 1.0), vec3(1.72, 1.16, 0.12));
    if k.lod == 2 { lo(k, &[([0.0, 0.25, -0.02], [1.6, 0.2, 2.0], WALNUT), ([0.0, 0.45, -0.32], [1.7, 0.34, 1.34], CLOTH), ([0.0, 0.46, 0.6], [1.56, 0.2, 0.76], LINEN), ([0.0, 0.6, 0.32], [1.7, 0.06, 0.3], LINEN), ([0.0, 0.62, 0.72], [1.4, 0.14, 0.4], LINEN), ([0.0, 0.62, 1.01], [1.66, 1.0, 0.07], OAK), ([0.0, 0.3, -1.02], [1.66, 0.42, 0.06], OAK), ([0.0, 0.46, -0.7], [1.73, 0.36, 0.36], K_AMBER)]); return }
    let r = 0.05; let q = if k.hi() { 0.0 } else { 1.0 }; // posts; mid LOD parts stop short of each other (buried corners bake black)
    k.mir(|k| { for (z, h) in [(1.0, 1.12), (-1.02, 0.52)] { leg(k, vec3(0.8, h, z), vec3(0.805, 0.0, z), 0.085, 0.07, OAK); k.b(vec3(0.8, h + 0.012, z), vec3(0.11, 0.03, 0.11), 0.01, OAK); orb(k, vec3(0.8, h + 0.05, z), 0.042, 7, WALNUT) } k.b(vec3(0.8, 0.27, 0.0), vec3(r, 0.17, 1.95 - q * 0.045), 0.014, OAK) });
    k.b(vec3(0.0, 0.98, 1.0), vec3(1.54 - q * 0.036, 0.13, 0.055), 0.016, OAK); k.b(vec3(0.0, 0.5, 1.0), vec3(1.54 - q * 0.036, 0.09, 0.05), 0.014, OAK); k.ex(&clipped(1.2, 0.12, 0.06), 0.045, 0.012, t(0.0, 1.095, 1.0), OAK); k.mark(vec3(0.0, 1.095, 0.974), 0.075, 0.008, WALNUT);
    for i in 0..7 { let x = (i as f32 - 3.0) * 0.205; let w = [0.12, 0.13, 0.115, 0.14, 0.12, 0.13, 0.118][i]; let m = cbox(vec3(w, 0.4 - q * 0.036, 0.028), 0.0, true); let m = if k.hi() { tess(m, 0.22) } else { m }; k.put(m.rz([0.01, -0.012, 0.0, 0.008, -0.02, 0.012, 0.0][i]).at(vec3(x, 0.73, 1.0)), if i == 4 { W_CORAL } else { PINE }) }
    k.ex(&clipped(1.54 - q * 0.036, 0.27, 0.07), 0.05, 0.014, t(0.0, 0.36, -1.02), OAK); k.b(vec3(0.0, 0.36, -1.047), vec3(1.2, 0.13, 0.014), 0.005, PINE);
    k.b(vec3(0.0, 0.3, 0.0), vec3(1.54, 0.05, 1.95), 0.0, WALNUT);
    puff(k, t(0.0, 0.42, 0.035), vec3(1.55, 0.22, 1.86), 0.06, vec3(0.0, 0.012, 0.0), UP | FX | NX | BK, LINEN);
    // duvet: draped surface with broad folds radiating from the turned-back corner
    let hi = k.hi(); let ds = if hi { vec![-0.985, -0.9, -0.81, -0.735, -0.66, -0.42, -0.2, 0.0, 0.2, 0.42, 0.66, 0.735, 0.81, 0.9, 0.985] } else { vec![-0.985, -0.81, -0.68, -0.25, 0.25, 0.68, 0.81, 0.985] };
    let fold = move |d: f32, z: f32| { let n = fbm2(vec2(d * 2.3 + 3.0, z * 2.1), 2, 5); let rg = (d * 5.0 + z * 9.0 + n * 4.5).sin() * 0.5 + 0.5; let side = smoothstep(0.7, 1.05, d.abs()); 0.012 + n * 0.03 + rg * rg * 0.036 * (1.0 - side) + side * (z * 15.0 + d.signum() * 1.3).sin() * 0.018 };
    let duv = move |d: f32, z: f32, o: f32| { let (q, n) = hang(d, 0.8, 0.09); let q = q + n * (o + fold(d, z)); let hem = smoothstep(0.85, 0.985, d.abs()) * (z * 7.0).sin() * 0.014; vec3(q.x, 0.565 + q.y + hem, z) };
    let zs = if hi { vec![-0.985, -0.97, -0.9, -0.78, -0.64, -0.5, -0.35, -0.2, -0.05, 0.1, 0.2, 0.285] } else { vec![-0.985, -0.95, -0.7, -0.4, -0.1, 0.15, 0.285] };
    let g = grid(&ds, &zs, 180.0, |d, z| { let e = smoothstep(-0.95, -0.985, z); duv(-d, z, 0.0) - vec3(0.0, e * 0.18 * (1.0 - smoothstep(0.7, 0.9, d.abs())), 0.0) }); k.put(g, CLOTH);
    // turned-back end: thick roll showing the lining
    let roll = [(0.3, 0.0), (0.345, 0.012), (0.36, 0.034), (0.34, 0.056), (0.28, 0.06), (0.14, 0.05), (0.06, 0.046), (0.035, 0.034), (0.045, 0.008)]; 
    let band = |k: &mut K, a: usize, b: usize, p: S| { let g = grid(&ds, &lin(a as f32, b as f32, b - a), 100.0, |d, v| { let i = v.round() as usize; let (z, o) = roll[i]; let w = 0.012 * (d * 9.0).sin() * smoothstep(0.3, 0.05, z); duv(d * 0.985, z + w, o + 0.004) }); k.put(g, p) };
    band(k, 0, 4, LINEN); band(k, 4, 5, LINEN); band(k, 5, 6, F_CORAL); band(k, 6, 8, LINEN);
    // knitted blanket across the foot
    let dz: &[f32] = if hi { &[-0.86, -0.855, -0.78, -0.72, -0.58, -0.52, -0.46, -0.455] } else { &[-0.86, -0.78, -0.72, -0.52, -0.455] }; let n = dz.len();
    for i in 0..n - 1 { let cream = if hi { i == 2 || i == 4 } else { i == 1 }; let zz = vec![dz[i], dz[i + 1]]; let edge = move |z: f32| if z < -0.857 || z > -0.4555 { 0.0 } else { 0.022 };
        let g = grid(&ds, &zz, 180.0, |d, z| duv(-d * 0.96, z + 0.02 * (d * 3.0).sin(), edge(z) + 0.008)); k.put(g, if cream { K_CREAM } else { K_AMBER }) }
    for (x, y, a, tl) in [(-0.39, 0.6, 0.06, 0.0), (0.38, 0.605, -0.1, 0.05)] { pillow(k, t(x, y, 0.71) * ry(a) * rx(-0.16 - tl), 0.7, 0.44, 0.2, 0.05, LINEN, Some(F_INK)) }
    pillow(k, t(0.05, 0.7, 0.6) * ry(0.15) * rx(-0.72), 0.4, 0.3, 0.14, 0.0, CLOTH, None);
}

// ---- tables and chairs ----
fn mug(k: &mut K, c: Vec3, p: S) { k.at(t(c.x, c.y, c.z), |k| { let seg = 9; turned(k, Vec3::ZERO, &[(0.034, 0.0), (0.041, 0.01), (0.043, 0.1), (0.036, 0.1), (0.034, 0.03), (0.0, 0.028)], seg, p); if k.hi() { k.pipe(&[vec3(0.04, 0.08, 0.0), vec3(0.075, 0.075, 0.0), vec3(0.075, 0.04, 0.0), vec3(0.04, 0.028, 0.0)], 0.0, 0.007, 4, p) } }) }
fn table(k: &mut K) {
    k.sb(vec3(0.0, 0.725, 0.0), vec3(1.7, 0.09, 0.95)); for x in [-0.73, 0.73] { for z in [-0.36, 0.36] { k.sb(vec3(x, 0.34, z), vec3(0.11, 0.68, 0.11)) } }
    if k.lod == 2 { lo(k, &[([0.0, 0.735, 0.0], [1.7, 0.07, 0.95], PINE), ([0.0, 0.64, 0.0], [1.44, 0.12, 0.74], OAK), ([-0.73, 0.35, -0.36], [0.1, 0.7, 0.1], OAK), ([0.73, 0.35, -0.36], [0.1, 0.7, 0.1], OAK), ([-0.73, 0.35, 0.36], [0.1, 0.7, 0.1], OAK), ([0.73, 0.35, 0.36], [0.1, 0.7, 0.1], OAK), ([0.05, 0.772, 0.0], [0.42, 0.006, 0.96], F_CORAL), ([0.05, 0.82, 0.02], [0.24, 0.08, 0.24], W_CREAM)]); return }
    let cols = [PINE, OAK.k(1.06), PINE.k(0.94), PINE.k(1.04), OAK]; let w = [0.185, 0.2, 0.18, 0.19, 0.185]; let mut z = -0.473;
    for i in 0..5 { k.br(vec3(0.0, 0.735 + [0.0, 0.002, -0.002, 0.001, 0.0][i], z + w[i] * 0.5), vec3(1.46, 0.066, w[i] - 0.006), 0.01, Quat::from_rotation_y([0.0, 0.002, -0.002, 0.0, 0.001][i]), cols[i]); z += w[i] + 0.0015 }
    k.mir(|k| { k.b(vec3(0.787, 0.735, 0.0), vec3(0.115, 0.072, 0.95), 0.014, OAK); for z in [-0.3, 0.0, 0.3] { k.bolt(vec3(0.787, 0.77, z), Vec3::Y, 0.014, WALNUT) } });
    for z in [-0.37, 0.37] { k.b(vec3(0.0, 0.64, z), vec3(1.36, 0.125, 0.032), 0.008, OAK) } k.mir(|k| k.b(vec3(0.735, 0.64, 0.0), vec3(0.032, 0.125, 0.66), 0.008, OAK));
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0f32)] { leg(k, vec3(0.725 * sx, 0.7, 0.36 * sz), vec3(0.745 * sx, 0.0, 0.375 * sz), 0.115, 0.075, OAK) }
    // drawer with a clipped front, and one splinted leg
    k.at(t(-0.05, 0.64, -0.386), |k| { front(k, Vec3::ZERO, 0.42, 0.105, PINE, PINE.k(1.05)); knob(k, vec3(0.0, 0.0, -0.014), 0.018, BRASS) });
    k.b(vec3(0.742, 0.24, -0.42), vec3(0.05, 0.3, 0.02), 0.006, PINE); if k.hi() { for y in [0.13, 0.155, 0.33, 0.355] { k.b(vec3(0.742, y, -0.377), vec3(0.094 + y * 0.03, 0.02, 0.112 + y * 0.03), 0.0, LINEN.k(0.9)) } }
    // runner, bowl of fruit, mug, chart
    let rz_: Vec<f32> = if k.hi() { vec![-0.505, -0.492, -0.47, -0.2, 0.1, 0.47, 0.492, 0.505] } else { vec![-0.505, -0.485, 0.485, 0.505] };
    let ry_ = |z: f32| if z.abs() > 0.5 { 0.62 } else if z.abs() > 0.485 { 0.758 } else { 0.7745 };
    for (a, b, p) in [(-0.21, -0.15, F_CORAL), (-0.15, -0.12, LINEN), (-0.12, 0.12, F_CORAL), (0.12, 0.15, LINEN), (0.15, 0.21, F_CORAL)] { let g = grid(&[-b, -a], &rz_, 60.0, |x, z| vec3(-x + 0.06 + z * 0.06, ry_(z), z)); k.put(g.map(|v| if v.n().y < -0.5 { let n = -v.n(); v.set_n(n) }), p) }
    k.at(t(0.06, 0.775, 0.02), |k| { turned(k, Vec3::ZERO, &[(0.07, 0.0), (0.07, 0.015), (0.12, 0.045), (0.165, 0.095), (0.155, 0.1), (0.11, 0.055), (0.0, 0.04)], 14, W_TEAL);
        for (x, y, z, r, p) in [(-0.05, 0.085, -0.03, 0.045, s(Mat::Flat, 0xE8B33C)), (0.045, 0.085, -0.045, 0.043, s(Mat::Flat, 0xD8503C)), (0.05, 0.085, 0.05, 0.045, s(Mat::Flat, 0xE8B33C)), (-0.045, 0.085, 0.055, 0.042, s(Mat::Flat, 0x9BB64A)), (0.0, 0.13, 0.0, 0.043, s(Mat::Flat, 0xDE5A40))] { orb(k, vec3(x, y, z), r, 8, p) } });
    mug(k, vec3(-0.42, 0.771, -0.2), CREAM);
    k.at(t(0.48, 0.773, -0.12) * ry(0.3), |k| chart(k, 0.34, 0.26));
}
/// A folded survey chart lying flat, front edge toward -Z.
fn chart(k: &mut K, w: f32, d: f32) {
    k.b(vec3(0.0, 0.003, 0.0), vec3(w, 0.006, d), 0.0, PAPER); if !k.hi() { return } let up = rx(-PI * 0.5) * ry(0.0);
    k.line(&[vec2(-w * 0.4, -d * 0.1), vec2(-w * 0.2, d * 0.22), vec2(w * 0.05, d * 0.12), vec2(w * 0.12, d * 0.36), vec2(w * 0.38, d * 0.2)], 0.012, 0.0, t(0.0, 0.0075, 0.0) * up, s(Mat::Flat, 0x4FA8A6)); k.line(&[vec2(-w * 0.3, -d * 0.34), vec2(w * 0.05, -d * 0.16), vec2(w * 0.32, -d * 0.3)], 0.006, 0.0, t(0.0, 0.0075, 0.0) * up, CORAL);
    k.b(vec3(w * 0.32, 0.0075, d * -0.1), vec3(0.03, 0.003, 0.03), 0.0, s(Mat::Flat, 0x33456E));
}
fn chair(k: &mut K) {
    // backrest higher than one step above the seat, see the bench
    k.sb(vec3(0.0, 0.24, 0.0), vec3(0.45, 0.48, 0.45)); k.sb(vec3(0.0, 0.755, 0.21), vec3(0.44, 0.55, 0.07));
    if k.lod == 2 { lo(k, &[([0.0, 0.45, -0.01], [0.45, 0.07, 0.45], K_AMBER), ([-0.18, 0.21, -0.18], [0.045, 0.42, 0.045], OAK), ([0.18, 0.21, -0.18], [0.045, 0.42, 0.045], OAK), ([-0.19, 0.49, 0.21], [0.045, 0.98, 0.045], OAK), ([0.19, 0.49, 0.21], [0.045, 0.98, 0.045], OAK), ([0.0, 0.88, 0.21], [0.36, 0.15, 0.03], OAK), ([0.0, 0.67, 0.21], [0.36, 0.08, 0.025], OAK)]); return }
    k.mir(|k| { leg(k, vec3(0.178, 0.43, -0.175), vec3(0.2, 0.0, -0.2), 0.054, 0.038, OAK); k.beam(vec3(0.19, 0.0, 0.225), vec3(0.18, 0.46, 0.175), 0.044, 0.05, 0.008, OAK); k.beam(vec3(0.18, 0.44, 0.175), vec3(0.193, 0.9, 0.228), 0.044, 0.046, 0.01, OAK); k.b(vec3(0.187, 0.2, 0.015), vec3(0.028, 0.034, 0.36), 0.006, WALNUT); k.b(vec3(0.18, 0.395, 0.0), vec3(0.03, 0.06, 0.32), 0.006, OAK) });
    k.b(vec3(0.0, 0.395, -0.178), vec3(0.32, 0.06, 0.03), 0.006, OAK); k.b(vec3(0.0, 0.395, 0.178), vec3(0.32, 0.06, 0.03), 0.006, OAK); k.b(vec3(0.0, 0.15, -0.19), vec3(if k.hi() { 0.35 } else { 0.336 }, 0.036, 0.03), 0.007, WALNUT); k.b(vec3(0.0, 0.24, 0.2), vec3(0.34, 0.034, 0.028), 0.007, OAK);
    k.b(vec3(0.0, 0.44, 0.0), vec3(0.45, 0.032, 0.44), 0.011, OAK);
    let bk = |y: f32| 0.175 + (y - 0.44) * 0.116; for (y, h) in [(0.6, 0.065), (0.73, 0.07)] { k.br(vec3(0.0, y, bk(y) + 0.006), vec3(0.314, h, 0.022), 0.007, Quat::from_rotation_x(0.115), if y < 0.7 { OAK } else { W_CORAL }) }
    k.at(t(0.0, 0.915, bk(0.915) + 0.002) * rx(0.115), |k| { k.ex(&clipped(0.465, 0.17, 0.05), 0.056, 0.012, Mat4::IDENTITY, OAK.k(1.04)); k.mark(vec3(0.0, 0.0, -0.028), 0.075, 0.005, WALNUT) });
    let (z, c) = (vec3(0.4, 0.05, 0.385), vec3(0.0, 0.02, 0.0)); let m = t(0.0, 0.48, -0.015) * ry(0.04); puff(k, m, z, 0.022, c, UP | FR | FX | NX | BK, K_AMBER); piping(k, m, z, 0.022, c, 1, 1.0, 0.006, K_CREAM);
    if k.hi() { k.dome(vec3(0.0, 0.521, -0.015), 0.018, 0.01, 7, K_CREAM); k.mir(|k| { k.beam(vec3(0.17, 0.5, 0.15), vec3(0.19, 0.44, 0.235), 0.02, 0.006, 0.0, K_CREAM); k.b(vec3(0.182, 0.478, 0.192), vec3(0.056, 0.016, 0.058), 0.004, K_CREAM) }) }
}

// ---- kitchen ----
fn fridge(k: &mut K) {
    k.sb(vec3(0.0, 0.9, 0.0), vec3(0.78, 1.8, 0.72));
    if k.lod == 2 { lo(k, &[([0.0, 0.93, 0.05], [0.76, 1.72, 0.6], MINT), ([0.0, 0.64, -0.3], [0.74, 1.06, 0.11], MINT.k(1.05)), ([0.0, 1.5, -0.3], [0.74, 0.58, 0.11], MINT.k(1.05)), ([0.0, 0.06, 0.02], [0.68, 0.1, 0.6], SOOT), ([0.31, 0.95, -0.39], [0.03, 0.3, 0.03], CHROME), ([-0.14, 1.88, 0.12], [0.3, 0.16, 0.26], AMBER)]); return }
    puff(k, t(0.0, 0.93, 0.045), vec3(0.765, 1.73, 0.635), 0.05, Vec3::ZERO, FX | NX | UP | BK, MINT); k.b(vec3(0.0, 0.93, -0.262), vec3(0.715, 1.66, 0.03), 0.0, GAP);
    k.b(vec3(0.0, 0.05, 0.03), vec3(0.68, 0.09, 0.58), 0.008, SOOT); k.mir(|k| disc(k, vec3(0.28, 0.0, -0.2), 0.03, 0.026, 0.03, 8, 0.004, BLACK));
    if k.hi() { for i in 0..4 { k.b(vec3(0.0, 0.026 + i as f32 * 0.02, -0.262), vec3(0.6, 0.009, 0.012), 0.0, STEEL) } }
    let cr = vec3(0.0, 0.0, 0.022); let (a, b) = (vec3(0.755, 1.08, 0.105), vec3(0.755, 0.56, 0.105)); let (ca, cb) = (vec3(0.0, 0.645, -0.325), vec3(0.0, 1.48, -0.325));
    puff(k, t(ca.x, ca.y, ca.z), a, 0.045, cr, FR | FX | NX | UP | DN, MINT.k(1.05)); puff(k, t(cb.x, cb.y, cb.z), b, 0.045, cr, FR | FX | NX | UP | DN, MINT.k(1.05));
    // chrome: trim lines, lever handles, hinges, badge
    let zf = |c: Vec3, s: Vec3, x: f32, y: f32| -> f32 { swell(s * 0.5, cr, vec3(x - c.x, y - c.y, -s.z * 0.5)).z + c.z };
    let handle = |k: &mut K, y0: f32, y1: f32, c: Vec3, s: Vec3| { let x = -0.3; let z = zf(c, s, x, (y0 + y1) * 0.5); for y in [y0, y1] { k.b(vec3(x, y, z - 0.012), vec3(0.055, 0.075, 0.04), 0.012, CHROME) } k.b(vec3(x, (y0 + y1) * 0.5, z - 0.044), vec3(0.036, y1 - y0 + 0.05, 0.026), 0.011, CHROME) };
    handle(k, 0.86, 1.09, ca, a); handle(k, 1.3, 1.46, cb, b);
    k.b(vec3(0.0, 1.27, zf(cb, b, 0.0, 1.27) - 0.002), vec3(0.62, 0.014, 0.01), 0.003, CHROME); if k.hi() { for y in [1.2, 1.76] { k.b(vec3(0.355, y, -0.33), vec3(0.05, 0.03, 0.08), 0.006, CHROME) } }
    let z = zf(cb, b, 0.12, 1.66); k.at(t(0.14, 1.66, z - 0.002), |k| { k.b(Vec3::ZERO, vec3(0.27, 0.062, 0.012), 0.004, INK); txt(k, vec3(0.0, 0.0, -0.0075), "LUMBRY", 0.034, CHROME) });
    // note, tide table and child's boat drawing with magnets
    let note = |k: &mut K, x: f32, y: f32, w: f32, h: f32, r: f32, p: S, m: S| { let (c, s) = if y > 1.2 { (cb, b) } else { (ca, a) }; let z = zf(c, s, x, y) - 0.004; k.at(t(x, y, z) * rz(r), |k| { k.b(Vec3::ZERO, vec3(w, h, 0.004), 0.0, p); if k.hi() { k.at(t(0.0, h * 0.42, -0.002) * rx(-PI * 0.5), |k| disc(k, Vec3::ZERO, 0.017, 0.013, 0.012, 7, 0.003, m)) } }) };
    note(k, 0.12, 1.44, 0.2, 0.15, 0.05, PAPER, CORAL); note(k, 0.17, 0.98, 0.15, 0.2, -0.06, PAPER, TEAL); note(k, -0.04, 1.02, 0.1, 0.1, 0.1, s(Mat::Flat, 0xF0C55A), INK);
    if k.hi() { let z = zf(cb, b, 0.12, 1.44) - 0.0075; k.at(t(0.12, 1.435, z) * rz(0.05) * ry(PI), |k| { let w = s(Mat::Flat, 0x3E9FB0); k.line(&[vec2(-0.08, -0.04), vec2(-0.04, -0.028), vec2(0.0, -0.04), vec2(0.04, -0.028), vec2(0.08, -0.04)], 0.008, 0.0, Mat4::IDENTITY, w); k.line(&[vec2(-0.045, -0.018), vec2(0.045, -0.018)], 0.018, 0.0, Mat4::IDENTITY, CORAL); k.line(&[vec2(0.0, -0.01), vec2(0.0, 0.045), vec2(0.035, 0.0), vec2(0.0, 0.0)], 0.006, 0.0, Mat4::IDENTITY, INK) });
        let z = zf(ca, a, 0.17, 0.98) - 0.0075; k.at(t(0.17, 0.98, z) * rz(-0.06) * ry(PI), |k| for i in 0..5 { let y = 0.045 - i as f32 * 0.027; k.line(&[vec2(-0.055, y), vec2(-0.055 + [0.11, 0.08, 0.1, 0.06, 0.09][i], y)], 0.007, 0.0, Mat4::IDENTITY, if i == 0 { CORAL } else { INK }) }) }
    // on top: bread tin and a cereal box
    k.at(t(-0.15, 1.795, 0.1) * ry(0.12), |k| { puff(k, t(0.0, 0.085, 0.0), vec3(0.34, 0.17, 0.24), 0.05, Vec3::ZERO, FX | NX | UP | FR | BK, AMBER); k.b(vec3(0.0, 0.105, -0.004), vec3(0.348, 0.012, 0.246), 0.003, INK); txt(k, vec3(0.0, 0.055, -0.1225), "OATS", 0.045, INK) });
    k.at(t(0.2, 1.795, 0.14) * ry(-0.3), |k| { k.b(vec3(0.0, 0.13, 0.0), vec3(0.18, 0.26, 0.07), 0.004, s(Mat::Flat, 0xE6B345)); k.b(vec3(0.0, 0.15, -0.036), vec3(0.14, 0.11, 0.004), 0.0, s(Mat::Flat, 0x33456E)) });
}
fn stove(k: &mut K) {
    k.sb(vec3(0.0, 0.46, 0.0), vec3(0.78, 0.92, 0.66));
    let e = s(Mat::MetalPainted, 0xEFE6D2);
    if k.lod == 2 { lo(k, &[([0.0, 0.48, 0.01], [0.77, 0.84, 0.62], e), ([0.0, 0.04, 0.03], [0.7, 0.08, 0.54], SOOT), ([0.0, 0.91, 0.0], [0.77, 0.03, 0.64], SOOT), ([0.0, 0.98, 0.3], [0.77, 0.16, 0.05], e), ([0.0, 0.52, -0.315], [0.5, 0.26, 0.02], SOOT), ([0.2, 1.02, 0.12], [0.2, 0.17, 0.2], CORAL), ([-0.18, 0.95, -0.14], [0.24, 0.06, 0.24], STEEL)]); return }
    k.b(vec3(0.0, 0.48, 0.025), vec3(0.775, if k.hi() { 0.8 } else { 0.77 }, 0.6), 0.016, e); k.b(vec3(0.0, 0.05, 0.04), vec3(0.7, 0.1, 0.52), 0.01, SOOT); k.mir(|k| k.b(vec3(0.33, 0.03, -0.25), vec3(0.07, 0.06, 0.07), 0.01, SOOT));
    // oven door: bowed enamel slab, clipped window, towel on the rail
    k.b(vec3(0.0, 0.445, -0.294), vec3(0.72, 0.5, 0.054), 0.016, e.k(1.02));
    k.ex(&clipped(0.5, 0.25, 0.06), 0.024, 0.007, t(0.0, 0.415, -0.318), CHROME.k(0.9)); k.ex(&clipped(0.44, 0.19, 0.045), 0.012, 0.003, t(0.0, 0.415, -0.327), s(Mat::Plastic, 0x3A3138)); if k.hi() { for y in [0.38, 0.44] { k.b(vec3(0.0, y, -0.334), vec3(0.38, 0.007, 0.002), 0.0, s(Mat::Flat, 0xC98A45)) } }
    k.b(vec3(0.0, 0.15, -0.288), vec3(0.72, 0.075, 0.035), 0.01, e.k(0.97)); k.b(vec3(0.0, 0.15, -0.31), vec3(0.2, 0.02, 0.016), 0.0, CHROME);
    k.mir(|k| k.b(vec3(0.29, 0.645, -0.335), vec3(0.03, 0.035, 0.06), 0.0, CHROME)); k.rod(vec3(-0.325, 0.645, -0.366), vec3(0.325, 0.645, -0.366), 0.015, 8, CHROME);
    let us = if k.hi() { lin(-0.105, 0.105, 4) } else { vec![-0.105, 0.105] }; let tw = [(-0.348, 0.48), (-0.348, 0.63), (-0.355, 0.66), (-0.37, 0.668), (-0.384, 0.655), (-0.386, 0.62), (-0.387, 0.45), (-0.386, 0.41), (-0.387, 0.385), (-0.386, 0.36)];
    for (a, b, p) in [(0, 6, LINEN), (6, 7, F_CORAL), (7, 8, LINEN), (8, 9, F_CORAL)] { let g = grid(&us, &lin(a as f32, b as f32, b - a), 80.0, |x, v| { let (z, y) = tw[v.round() as usize]; let q = smoothstep(4.0, 9.0, v); vec3(-x - 0.14, y - 0.008 * q * (x * 20.0).sin(), z - 0.008 * q * (x * 60.0).sin()) }); k.put(cloth(g), p) }
    // sloped control strip with five knobs
    k.at(t(0.0, 0.79, -0.297) * rx(0.2), |k| { k.b(Vec3::ZERO, vec3(0.755, 0.13, 0.05), 0.012, e); for i in 0..5 { let x = (i as f32 - 2.0) * 0.13; let p = if i == 2 { CORAL } else { SOOT }; k.at(t(x, 0.0, -0.025) * rx(-PI * 0.5), |k| { disc(k, Vec3::ZERO, 0.037, 0.034, 0.006, 8, 0.0, CHROME); disc(k, vec3(0.0, 0.006, 0.0), 0.027, 0.022, 0.026, 7, 0.004, p); if k.hi() { k.at(ry([0.0, 0.7, 0.0, -0.5, 0.0][i]), |k| k.b(vec3(0.0, 0.034, 0.008), vec3(0.007, 0.004, 0.026), 0.0, CREAM)) } }) } });
    k.b(vec3(0.0, 0.895, 0.01), vec3(0.785, 0.045, 0.64), 0.012, e.k(1.02)); k.b(vec3(0.0, 0.915, -0.01), vec3(0.7, 0.012, 0.54), 0.004, SOOT);
    for (x, z, r) in [(-0.18, -0.15, 0.1), (0.18, -0.15, 0.08), (-0.18, 0.12, 0.08), (0.18, 0.12, 0.1)] { disc(k, vec3(x, 0.92, z), r * 0.5, r * 0.42, 0.016, 8, 0.0, STEEL); hob(k, vec3(x, 0.921, z), r, 0.011, 12, BLACK); if k.hi() { for a in 0..2 { k.br(vec3(x, 0.937, z), vec3(r * 2.4, 0.012, 0.013), 0.0, Quat::from_rotation_y(a as f32 * PI * 0.5), SOOT.k(0.8)) } } }
    // splash back with clock and clipped corner
    k.ex(&clipped(0.78, 0.2, 0.05), 0.045, 0.012, t(0.0, 1.0, 0.3), e); k.at(t(-0.2, 1.01, 0.277) * rx(-PI * 0.5), |k| { disc(k, Vec3::ZERO, 0.055, 0.052, 0.014, 12, 0.004, CHROME); disc(k, vec3(0.0, 0.0135, 0.0), 0.044, 0.044, 0.002, 12, 0.0, PAPER) }); if k.hi() { k.b(vec3(-0.2, 1.024, 0.26), vec3(0.006, 0.03, 0.002), 0.0, INK); k.b(vec3(-0.19, 1.01, 0.26), vec3(0.024, 0.006, 0.002), 0.0, INK); k.b(vec3(0.12, 1.01, 0.276), vec3(0.34, 0.018, 0.008), 0.003, CORAL) }
    kettle(k, t(0.18, 0.943, 0.12) * ry(0.5));
    k.at(t(-0.18, 0.943, -0.15) * ry(0.9), |k| { turned(k, Vec3::ZERO, &[(0.0, 0.002), (0.1, 0.0), (0.115, 0.012), (0.128, 0.055), (0.12, 0.055), (0.106, 0.014), (0.0, 0.012)], 12, SOOT.k(1.2)); k.beam(vec3(0.12, 0.045, 0.0), vec3(0.29, 0.062, 0.0), 0.028, 0.016, 0.005, WALNUT);
        disc(k, vec3(-0.03, 0.013, 0.02), 0.05, 0.045, 0.004, 9, 0.0, F_FLAT); k.dome(vec3(-0.03, 0.017, 0.02), 0.02, 0.013, 8, s(Mat::Flat, 0xF0AE3A)) });
}
fn kettle(k: &mut K, m: Mat4) { k.at(m, |k| {
    turned(k, Vec3::ZERO, &[(0.075, 0.0), (0.098, 0.008), (0.104, 0.035), (0.095, 0.08), (0.07, 0.115), (0.045, 0.126), (0.043, 0.134), (0.0, 0.145)], 12, CORAL); orb(k, vec3(0.0, 0.153, 0.0), 0.014, 7, INK);
    k.tube(&[vec3(0.08, 0.05, 0.0), vec3(0.12, 0.075, 0.0), vec3(0.14, 0.115, 0.0), vec3(0.158, 0.122, 0.0)], &[0.026, 0.02, 0.014, 0.013], 7, CORAL);
    k.pipe(&[vec3(0.062, 0.115, 0.0), vec3(0.064, 0.175, 0.0), vec3(0.04, 0.2, 0.0), vec3(-0.04, 0.2, 0.0), vec3(-0.064, 0.175, 0.0), vec3(-0.062, 0.115, 0.0)], 0.0, 0.008, 5, CHROME); k.b(vec3(0.0, 0.2, 0.0), vec3(0.075, 0.022, 0.024), 0.007, WALNUT) }) }
/// Storage jar with contents, cork lid and paper label.
fn jar(k: &mut K, c: Vec3, r: f32, h: f32, fill: S, f: f32) { k.at(t(c.x, c.y, c.z), |k| {
    turned(k, Vec3::ZERO, &[(r * 0.94, 0.0), (r, 0.01), (r, h * f), (0.0, h * f)], 10, fill); turned(k, Vec3::ZERO, &[(r * 1.003, h * f), (r * 1.003, h * 0.8), (r * 0.8, h * 0.92), (r * 0.8, h)], 10, s(Mat::Glass, 0xBFE0E2)); disc(k, vec3(0.0, h - 0.004, 0.0), r * 0.84, r * 0.9, 0.028, 10, 0.004, PINE);
    if k.hi() { let g = grid(&[-0.5, 0.0, 0.5], &[h * 0.3, h * 0.6], 60.0, |a, y| vec3(-a.sin() * r * 1.03, y, -a.cos() * r * 1.03)); k.put(g, PAPER) } }) }
fn counter(k: &mut K) {
    k.sb(vec3(0.0, 0.46, 0.0), vec3(1.6, 0.92, 0.65));
    if k.lod == 2 { lo(k, &[([0.0, 0.47, 0.03], [1.56, 0.8, 0.57], W_BLUE), ([0.0, 0.05, 0.06], [1.5, 0.1, 0.48], GAP), ([0.0, 0.89, 0.0], [1.62, 0.065, 0.66], OAK), ([0.0, 0.42, -0.262], [1.48, 0.5, 0.02], W_BLUE.k(1.1)), ([0.42, 1.02, 0.17], [0.42, 0.2, 0.12], s(Mat::Flat, 0xD9B98A)), ([-0.45, 1.05, 0.25], [0.34, 0.26, 0.03], PINE)]); return }
    k.b(vec3(0.0, 0.48, 0.035), vec3(1.56, if k.hi() { 0.78 } else { 0.754 }, 0.57), 0.012, W_BLUE); k.b(vec3(0.0, 0.05, 0.06), vec3(1.5, 0.1, 0.48), 0.0, SOOT);
    let n = 5; for i in 0..n { let w = 0.66 / n as f32; k.b(vec3(0.0, 0.8925 + [0.0, 0.001, -0.001, 0.001, 0.0][i], -0.33 + w * (i as f32 + 0.5)), vec3(1.62, 0.065, w - 0.002), 0.008, [OAK, PINE, OAK.k(1.07), OAK.k(0.95), PINE.k(0.96)][i]) }
    for i in 0..3 { let x = (i as f32 - 1.0) * 0.512; k.at(t(x, 0.0, -0.268), |k| { front(k, vec3(0.0, 0.755, 0.0), 0.495, 0.15, W_BLUE.k(1.04), W_BLUE.k(1.1)); let bent = if i == 0 { 0.012 } else { 0.0 }; k.at(rz(bent * 0.6), |k| front(k, vec3(0.0, 0.4, 0.0), 0.495, 0.535, W_BLUE.k(1.04), if i == 1 { W_CREAM } else { W_BLUE.k(1.1) }));
        // cup pull and door knob
        k.at(t(0.0, 0.765, -0.014), |k| { let g = grid(&lin(0.0, PI, if k.hi() { 6 } else { 3 }), &lin(0.0, PI * 0.5, 2), 60.0, |a, b| vec3(-a.cos() * 0.05, b.cos() * 0.028 - 0.012, -a.sin() * 0.03 * b.sin().max(0.25))); k.put(cloth(g), BRASS) });
        knob(k, vec3(if i == 2 { 0.19 } else { -0.19 }, 0.58, -0.012), 0.018, BRASS) }) }
    // tile upstand
    if k.hi() { for i in 0..8 { k.b(vec3(-0.7 + i as f32 * 0.2, 0.975, 0.313), vec3(0.194, 0.1, 0.02), 0.0, if i % 4 == 1 { s(Mat::Plastic, 0x3A9693) } else { ENAMEL }) } } else { k.b(vec3(0.0, 0.975, 0.313), vec3(1.59, 0.1, 0.02), 0.0, ENAMEL) }
    jar(k, vec3(0.6, 0.925, 0.18), 0.065, 0.2, s(Mat::Flat, 0xE8D9B0), 0.68); jar(k, vec3(0.45, 0.925, 0.2), 0.058, 0.16, s(Mat::Flat, 0xB9543C), 0.6); jar(k, vec3(0.32, 0.925, 0.19), 0.05, 0.125, s(Mat::Flat, 0x7D9A4C), 0.7);
    k.at(t(-0.42, 0.925, 0.245) * rx(0.17), |k| { k.ex(&clipped(0.38, 0.27, 0.07), 0.026, 0.007, t(0.0, 0.135, 0.0), PINE) });
    k.at(t(-0.22, 0.925, -0.03) * ry(0.25), |k| { k.b(vec3(0.0, 0.012, 0.0), vec3(0.34, 0.024, 0.21), 0.007, WALNUT); // loaf and knife
        puff(k, t(-0.04, 0.068, 0.02), vec3(0.2, 0.1, 0.11), 0.045, vec3(0.0, 0.01, 0.0), UP | FR | BK | FX | NX, s(Mat::Flat, 0xC98A48)); if k.hi() { for i in 0..3 { k.br(vec3(-0.095 + i as f32 * 0.055, 0.127, 0.02), vec3(0.014, 0.006, 0.075), 0.0, Quat::from_rotation_y(0.35), s(Mat::Flat, 0xEBC98E)) } } k.b(vec3(0.0, 0.028, -0.07), vec3(0.16, 0.004, 0.022), 0.0, CHROME); k.b(vec3(0.13, 0.03, -0.07), vec3(0.1, 0.014, 0.022), 0.004, W_CORAL) });
    mug(k, vec3(-0.68, 0.925, 0.05), TEAL);
}

// ---- storage ----
fn cabinet(k: &mut K) {
    k.sb(vec3(0.0, 0.95, 0.0), vec3(1.1, 1.9, 0.5));
    if k.lod == 2 { lo(k, &[([0.0, 0.98, 0.02], [1.04, 1.7, 0.44], W_TEAL), ([0.0, 1.855, 0.0], [1.12, 0.09, 0.5], OAK), ([0.0, 0.1, 0.01], [1.08, 0.1, 0.47], OAK), ([-0.25, 1.17, -0.21], [0.4, 1.12, 0.02], s(Mat::WoodPainted, 0x9FC2B0)), ([0.25, 1.17, -0.21], [0.4, 1.12, 0.02], s(Mat::WoodPainted, 0x9FC2B0)), ([0.0, 0.32, -0.21], [0.9, 0.24, 0.02], s(Mat::WoodPainted, 0x9FC2B0))]); return }
    k.mir(|k| for z in [-0.19, 0.19] { turned(k, vec3(0.47, 0.0, z), &[(0.028, 0.0), (0.045, 0.02), (0.05, 0.05), (0.035, 0.08)], 8, WALNUT) });
    k.b(vec3(0.0, 0.11, 0.0), vec3(1.09, 0.08, 0.49), 0.016, OAK); k.b(vec3(0.0, 0.976, 0.025), vec3(1.05, if k.hi() { 1.68 } else { 1.642 }, 0.44), 0.012, W_TEAL); k.b(vec3(0.0, 1.03, -0.197), vec3(0.98, 1.5, 0.01), 0.0, GAP);
    k.b(vec3(0.0, 1.825, 0.0), vec3(1.08, 0.05, 0.47), 0.012, OAK); k.ex(&[vec2(-0.565, 0.0), vec2(0.565, 0.0), vec2(0.565, 0.05), vec2(-0.52, 0.05), vec2(-0.565, 0.005)], 0.5, 0.01, t(0.0, 1.85, 0.0), OAK.k(1.05));
    let f = W_TEAL.k(1.05); let pan = s(Mat::WoodPainted, 0x9FC2B0); k.mir(|k| k.ex(&clipped(0.32, 1.42, 0.07), 0.02, 0.007, t(0.527, 1.0, 0.03) * ry(PI * 0.5), W_TEAL.k(1.12)));
    let door = |k: &mut K, m: f32| { k.b(vec3(0.0, 0.0, 0.012), vec3(0.488, 1.24, 0.026), 0.008, f); k.at(Mat4::from_scale(vec3(m, 1.0, 1.0)), |k| { k.ex(&clipped(0.37, 0.62, 0.085), 0.022, 0.008, t(0.0, 0.24, -0.005), pan); k.b(vec3(0.0, -0.35, -0.005), vec3(0.37, 0.4, 0.022), 0.008, pan) }) };
    k.at(t(-0.249, 1.17, -0.215), |k| door(k, 1.0)); k.at(t(0.495, 1.17, -0.215) * ry(-0.085) * t(-0.246, 0.0, 0.0), |k| door(k, -1.0)); // right-hand leaf does not quite shut
    for (x, z) in [(-0.045, -0.23), (0.045, -0.265)] { k.b(vec3(x, 1.14, z), vec3(0.034, 0.15, 0.008), 0.003, BRASS); knob(k, vec3(x, 1.16, z - 0.004), 0.02, BRASS) }
    if k.hi() { for y in [0.68, 1.66] { for x in [-0.497, 0.497] { k.b(vec3(x, y, -0.222), vec3(0.022, 0.09, 0.03), 0.004, BRASS) } } }
    front(k, vec3(0.0, 0.345, -0.215), 0.985, 0.35, f, pan); k.mir(|k| pull(k, vec3(0.31, 0.35, -0.228), vec3(0.17, 0.35, -0.228), 0.035, 0.009, BRASS));
    // sleeve caught in the door, lot tag, straw hat on top
    let g = grid(&lin(-0.05, 0.05, if k.hi() { 4 } else { 1 }), &lin(0.0, 3.0, 3), 80.0, |x, v| { let q = v / 3.0; vec3(-x * (1.0 - 0.35 * q) - 0.003, 0.66 - q * 0.17, -0.236 - 0.03 * (q * PI).sin() - 0.008 * (x * 90.0).sin() * q) }); k.put(cloth(g.at(vec3(0.012, 0.0, -0.012))), F_CORAL);
    k.board(vec3(-0.25, 1.655, -0.236), 0.17, 0.085, 0.012, CORAL, None); txt(k, vec3(-0.25, 1.65, -0.2435), "K 7", 0.045, CREAM);
    k.at(t(0.16, 1.9, 0.02) * ry(0.1), |k| { k.b(vec3(0.0, 0.085, 0.0), vec3(0.58, 0.17, 0.36), 0.022, s(Mat::Leather, 0xB4703F)); if k.hi() { k.b(vec3(0.0, 0.105, 0.0), vec3(0.588, 0.012, 0.368), 0.0, s(Mat::Leather, 0x6E4630)) } for x in [-0.17, 0.17] { k.b(vec3(x, 0.086, 0.0), vec3(0.04, 0.18, 0.37), 0.0, s(Mat::Leather, 0x6E4630)); k.b(vec3(x, 0.105, -0.188), vec3(0.03, 0.03, 0.01), 0.0, BRASS) } pull(k, vec3(0.07, 0.075, -0.18), vec3(-0.07, 0.075, -0.18), 0.035, 0.01, WALNUT) });
}
fn bookshelf(k: &mut K) {
    k.sb(vec3(0.0, 1.05, 0.0), vec3(1.1, 2.1, 0.36));
    let ys = [0.1, 0.5, 0.9, 1.29, 1.67]; let (zf, wi) = (-0.13, 0.485); let c = OAK.k(0.9);
    if k.lod == 2 { lo(k, &[([0.0, 1.05, 0.15], [1.08, 2.08, 0.05], c.k(0.72)), ([-0.525, 1.05, 0.0], [0.05, 2.08, 0.34], c), ([0.525, 1.05, 0.0], [0.05, 2.08, 0.34], c), ([0.0, 2.05, 0.0], [1.12, 0.08, 0.37], c)]);
        let mut g = Goods::new(); let cc = [0xA8443Au32, 0x2B9A98, 0xD9993A, 0x33456E, 0xE4D7BA, 0x7C4A6B, 0x6E8B52, 0xE2674A, 0x7FA3BD, 0xD9993A]; for (i, y) in ys.iter().enumerate() { g.bx(t(0.0, y - 0.035, 0.0), vec3(1.0, 0.035, 0.33), FR | UP, c); for (j, (x, w, h)) in [(-0.27, 0.42, 0.26), (0.21, 0.38, 0.23)].into_iter().enumerate() { g.bx(t(x, *y, 0.0), vec3(w, h, 0.22), FR | UP, s(Mat::Flat, cc[i * 2 + j]).k(0.92)) } } k.raw(g.0); return }
    k.mir(|k| { k.b(vec3(0.522, 1.04, 0.0), vec3(0.055, if k.hi() { 2.04 } else { 1.99 }, 0.35), 0.012, c); k.b(vec3(0.522, 0.05, -0.005), vec3(0.066, 0.1, 0.36), 0.012, WALNUT) }); k.b(vec3(0.0, 1.05, 0.165), vec3(1.0, 1.98, 0.022), 0.0, c.k(0.74));
    k.b(vec3(0.0, 2.065, 0.0), vec3(1.13, 0.05, 0.38), 0.014, c.k(1.05)); k.ex(&clipped(1.0, 0.085, 0.045), 0.03, 0.009, t(0.0, 2.0, -0.155), c.k(1.05)); k.mark(vec3(0.0, 2.0, -0.17), 0.055, 0.006, WALNUT); k.b(vec3(0.0, 0.035, -0.12), vec3(0.99, 0.07, 0.03), 0.008, WALNUT);
    for (i, y) in ys.iter().enumerate() { k.br(vec3(0.0, y - 0.0175, 0.0), vec3(if k.hi() { 0.992 } else { 0.98 }, 0.036, 0.325), 0.008, Quat::from_rotation_z([0.0, 0.004, -0.005, 0.003, 0.0][i]), if i == 2 { PINE } else { c }) }
    let mut g = Goods::new(); let mut r = Rng::new(77); let l = k.lod; let hi = k.hi();
    row(&mut g, &mut r, l, -wi, 0.12, ys[0], zf, 0.34, true); row(&mut g, &mut r, l, -0.13, wi, ys[1], zf, 0.31, false); row(&mut g, &mut r, l, -wi, -0.12, ys[2], zf, 0.31, true); row(&mut g, &mut r, l, 0.2, wi, ys[2], zf, 0.3, false); row(&mut g, &mut r, l, -wi, 0.05, ys[3], zf, 0.29, true); row(&mut g, &mut r, l, -0.05, wi, ys[4], zf, 0.27, false);
    // flat stacks
    let mut stack = |g: &mut Goods, x: f32, y: f32, n: usize, w: f32| -> f32 { let mut yy = y; for _ in 0..n { let th = r.range(0.028, 0.048); let ww = w * r.range(0.85, 1.0); let p = s(Mat::Flat, *r.pick(&SPINES)); let m = t(x + r.range(-0.012, 0.012), yy, zf + 0.1 + r.range(0.0, 0.02)) * ry(r.range(-0.12, 0.12)); g.bx2(m, vec3(ww, th - 0.001, 0.18), FR | FX | NX | UP, p, p); if hi { g.label(m, vec3(ww, th, 0.18), [0.62, 0.0, 0.72, 0.97], s(Mat::Flat, 0xE9DDC3)) } yy += th } yy };
    let top = stack(&mut g, -0.3, ys[1], 4, 0.28); let t2 = stack(&mut g, -0.27, ys[4], 3, 0.27); let _ = stack(&mut g, 0.31, ys[3], 2, 0.24); k.raw(g.0);
    // map box on the bottom shelf, globe, trophy, ship's lantern, plant
    k.at(t(0.32, ys[0], -0.01), |k| { k.b(vec3(0.0, 0.12, 0.0), vec3(0.3, 0.24, 0.26), 0.008, W_CORAL); k.b(vec3(0.0, 0.225, -0.002), vec3(0.314, 0.05, 0.274), 0.006, W_CORAL.k(1.08)); k.b(vec3(0.0, 0.11, -0.132), vec3(0.12, 0.055, 0.006), 0.0, PAPER); txt(k, vec3(0.0, 0.11, -0.1365), "MAPS", 0.03, INK) });
    k.at(t(0.04, ys[2], -0.03), |k| { disc(k, Vec3::ZERO, 0.06, 0.045, 0.022, 10, 0.005, WALNUT); disc(k, vec3(0.0, 0.02, 0.0), 0.009, 0.009, 0.05, 6, 0.0, BRASS); k.at(t(0.0, 0.165, 0.0) * rz(0.4), |k| { orb(k, Vec3::ZERO, 0.095, 12, s(Mat::Flat, 0x3FA0A4)); if k.hi() { for (a, b, w) in [(0.2, 0.3, 0.05), (-0.5, -0.1, 0.045), (0.55, -0.35, 0.035)] { k.at(ry(a) * rx(b), |k| k.at(t(0.0, 0.0, -0.0885) * rx(-PI * 0.5), |k| k.dome(Vec3::ZERO, w, 0.01, 7, s(Mat::Flat, 0xE3C98F)))) } k.at(rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.108, 0.005, 14, BRASS)) } }) });
    k.at(t(0.3, ys[3] + 0.08, -0.02), |k| { // brass regatta cup
        k.b(vec3(0.0, 0.015, 0.0), vec3(0.085, 0.03, 0.085), 0.006, WALNUT); turned(k, vec3(0.0, 0.03, 0.0), &[(0.032, 0.0), (0.012, 0.015), (0.011, 0.04), (0.04, 0.06), (0.056, 0.1), (0.06, 0.15), (0.052, 0.15), (0.045, 0.09), (0.0, 0.07)], 12, BRASS); if k.hi() { k.mir(|k| k.pipe(&[vec3(0.055, 0.165, 0.0), vec3(0.095, 0.16, 0.0), vec3(0.09, 0.115, 0.0), vec3(0.045, 0.1, 0.0)], 0.0, 0.006, 4, BRASS)) } });
    k.at(t(-0.3, top, -0.03), |k| { turned(k, Vec3::ZERO, &[(0.04, 0.0), (0.055, 0.07), (0.058, 0.07), (0.058, 0.085), (0.045, 0.083), (0.0, 0.075)], 9, s(Mat::Plastic, 0xD98A5E)); if k.hi() { for i in 0..7 { let a = i as f32 * 0.9; k.at(t(0.0, 0.07, 0.0) * ry(a) * rx(0.5 + (i % 3) as f32 * 0.22), |k| { let g = grid(&[-1.0, 0.0, 1.0], &lin(0.0, 1.0, 3), 60.0, |x, v| { let w = 0.026 * (v * PI).sin().max(0.08); vec3(x * w, v * 0.13, v * v * 0.03 + x.abs() * 0.008) }); k.put(cloth(g), LEAF) }) } } else { orb(k, vec3(0.0, 0.11, 0.0), 0.065, 6, LEAF) } });
    k.at(t(-0.27, t2, -0.01) * ry(0.3), |k| { k.b(vec3(0.0, 0.055, 0.0), vec3(0.16, 0.11, 0.1), 0.01, W_CREAM); k.b(vec3(0.0, 0.055, -0.052), vec3(0.09, 0.07, 0.008), 0.003, WALNUT); if k.hi() { k.at(t(0.0, 0.055, -0.056) * rx(-PI * 0.5), |k| { disc(k, Vec3::ZERO, 0.028, 0.028, 0.004, 10, 0.0, PAPER); k.b(vec3(0.0, 0.005, 0.008), vec3(0.004, 0.002, 0.02), 0.0, INK) }) } });
}
fn tv_stand(k: &mut K) {
    k.sb(vec3(0.0, 0.25, 0.0), vec3(1.6, 0.5, 0.42)); k.sb(vec3(0.0, 0.9, 0.05), vec3(1.26, 0.76, 0.2));
    if k.lod == 2 { lo(k, &[([0.0, 0.29, 0.01], [1.56, 0.38, 0.38], WALNUT), ([0.0, 0.485, 0.0], [1.6, 0.04, 0.42], OAK), ([-0.5, 0.29, -0.19], [0.5, 0.3, 0.02], W_CREAM), ([0.5, 0.29, -0.19], [0.5, 0.3, 0.02], W_CREAM), ([0.0, 0.91, 0.03], [1.28, 0.72, 0.16], W_CREAM), ([0.09, 0.93, -0.06], [0.98, 0.56, 0.02], s(Mat::Plastic, 0x2C3A4A)), ([0.0, 0.9, 0.13], [0.9, 0.5, 0.12], SOOT)]); return }
    k.mir(|k| for z in [-0.15, 0.15] { leg(k, vec3(0.7, 0.12, z), vec3(0.735, 0.0, z * 1.15), 0.06, 0.04, WALNUT) });
    k.b(vec3(0.0, 0.485, 0.0), vec3(1.6, 0.045, 0.43), 0.013, OAK); k.b(vec3(0.0, 0.125, 0.005), vec3(1.54, 0.036, 0.4), 0.01, WALNUT); k.b(vec3(0.0, 0.3, 0.19), vec3(1.5, 0.34, 0.02), 0.0, WALNUT.k(0.7)); k.mir(|k| { k.b(vec3(0.76, 0.3, 0.005), vec3(0.034, 0.33, 0.4), 0.008, WALNUT); k.b(vec3(0.26, 0.3, 0.01), vec3(0.028, 0.33, 0.38), 0.005, WALNUT) });
    k.at(t(-0.51, 0.3, -0.185), |k| { front(k, Vec3::ZERO, 0.465, 0.31, W_CREAM, W_CREAM.k(1.05)); knob(k, vec3(0.19, 0.0, -0.014), 0.017, BRASS) }); k.at(t(0.51, 0.0, -0.185), |k| for y in [0.378, 0.222] { front(k, vec3(0.0, y, 0.0), 0.465, 0.15, W_CREAM, W_CREAM.k(1.05)); knob(k, vec3(0.0, y, -0.014), 0.017, BRASS) });
    // open bay: tape player, stacked cartridges
    k.b(vec3(0.0, 0.31, 0.02), vec3(0.49, 0.02, 0.33), 0.004, OAK); k.at(t(-0.02, 0.143, 0.0), |k| { k.b(vec3(0.0, 0.05, 0.0), vec3(0.4, 0.085, 0.27), 0.008, SOOT); k.b(vec3(0.06, 0.065, -0.137), vec3(0.2, 0.02, 0.006), 0.0, BLACK); if k.hi() { for (i, p) in [CORAL, CREAM, CREAM].into_iter().enumerate() { k.b(vec3(-0.15 + i as f32 * 0.035, 0.04, -0.138), vec3(0.022, 0.014, 0.01), 0.0, p) } } });
    let mut g = Goods::new(); let mut r = Rng::new(9); row(&mut g, &mut r, k.lod, -0.23, 0.08, 0.32, -0.12, 0.13, true); g.bx(t(0.15, 0.32, 0.0) * ry(0.1), vec3(0.13, 0.03, 0.17), FR | FX | NX | UP, s(Mat::Flat, 0x7C4A6B)); g.bx(t(0.155, 0.35, 0.0) * ry(-0.12), vec3(0.13, 0.03, 0.17), FR | FX | NX | UP, s(Mat::Flat, 0xE6B345)); k.raw(g.0);
    // the set: thick cream cabinet with one clipped corner, dark screen, control column
    let c = W_CREAM.mat(Mat::Plastic); k.at(t(0.0, 0.0, 0.0), |k| { k.mir(|k| k.at(t(0.36, 0.507, 0.04) * rz(0.12), |k| k.b(vec3(0.0, 0.025, 0.0), vec3(0.07, 0.07, 0.2), 0.012, WALNUT)));
        let o = clipped(1.3, 0.72, 0.15); k.ex(&o, 0.17, 0.028, t(0.0, 0.915, 0.03), c); k.ex(&clipped(0.96, 0.52, 0.1), 0.16, 0.04, t(0.0, 0.9, 0.15), SOOT); if k.hi() { for i in 0..5 { k.b(vec3(0.0, 0.76 + i as f32 * 0.07, 0.231), vec3(0.6, 0.016, 0.006), 0.0, BLACK) } }
        let sc: Vec<Vec2> = clipped(1.0, 0.58, 0.115); k.ex(&sc, 0.02, 0.0, t(0.105, 0.925, -0.05), s(Mat::Plastic, 0x222C3A)); let mut lp: Vec<Vec2> = clipped(1.03, 0.61, 0.12).iter().map(|v| vec2(-v.x, v.y)).collect(); lp.push(lp[0]); k.line(&lp, 0.034, 0.022, t(0.105, 0.925, -0.052) * ry(PI), s(Mat::Plastic, 0x4A4654)); 
        k.ex(&clipped(0.985, 0.565, 0.11), 0.006, 0.0, t(0.105, 0.925, -0.0625), GLASS_D); if k.hi() { for (x, w) in [(0.2, 0.11), (0.05, 0.035)] { let q = [vec2(x - 0.17, -0.25), vec2(x - 0.17 + w, -0.25), vec2(x + 0.17 + w, 0.25), vec2(x + 0.17, 0.25)]; k.ex(&q, 0.001, 0.0, t(0.105, 0.925, -0.0668), s(Mat::Glass, 0x7FA6B8)) } }
        // the control column sits on the reader's right
        k.at(t(-0.525, 0.0, -0.055), |k| { for (y, p) in [(1.05, SOOT), (0.94, CORAL)] { k.at(t(0.0, y, 0.0) * rx(-PI * 0.5), |k| { disc(k, Vec3::ZERO, 0.045, 0.043, 0.008, 12, 0.002, CHROME); disc(k, vec3(0.0, 0.008, 0.0), 0.034, 0.028, 0.03, 10, 0.005, p) }) } for i in 0..5 { k.b(vec3(0.0, 0.66 + i as f32 * 0.035, -0.002), vec3(0.11, 0.013, 0.01), 0.0, SOOT) } });
        k.at(t(0.12, 1.275, 0.05), |k| { k.dome(Vec3::ZERO, 0.055, 0.035, 10, SOOT); if k.hi() { k.rod(vec3(0.0, 0.02, 0.0), vec3(0.2, 0.26, 0.02), 0.005, 5, CHROME); k.rod(vec3(0.0, 0.02, 0.0), vec3(-0.12, 0.29, 0.02), 0.005, 5, CHROME); orb(k, vec3(0.2, 0.26, 0.02), 0.011, 6, CORAL); orb(k, vec3(-0.12, 0.29, 0.02), 0.011, 6, CORAL) } }) });
    k.at(t(-0.7, 0.507, -0.05), |k| { turned(k, Vec3::ZERO, &[(0.04, 0.0), (0.058, 0.03), (0.05, 0.09), (0.025, 0.13), (0.032, 0.155), (0.024, 0.155), (0.0, 0.12)], 10, s(Mat::Plastic, 0x3FA0A4)); if k.hi() { for (i, p) in [CORAL, AMBER, CREAM].into_iter().enumerate() { let a = i as f32 * 2.1; let q = vec3(a.cos() * 0.05, 0.29 - i as f32 * 0.025, a.sin() * 0.05); k.rod(vec3(0.0, 0.12, 0.0), q, 0.004, 4, LEAF); orb(k, q, 0.028, 6, p.mat(Mat::Flat)) } } });
}

// ---- bathroom ----
fn tap(k: &mut K, c: Vec3, h: f32, reach: f32) { k.at(t(c.x, c.y, c.z), |k| { disc(k, Vec3::ZERO, 0.024, 0.02, 0.03, 8, 0.004, CHROME); k.pipe(&[vec3(0.0, 0.02, 0.0), vec3(0.0, h, 0.0), vec3(0.0, h + 0.005, -reach), vec3(0.0, h - 0.045, -reach - 0.005)], if k.hi() { 0.035 } else { 0.0 }, 0.012, 7, CHROME) }) }
fn cross_tap(k: &mut K, c: Vec3, dot: S) { k.at(t(c.x, c.y, c.z), |k| { disc(k, Vec3::ZERO, 0.02, 0.015, 0.045, 8, 0.004, CHROME); for a in [0.4, 0.4 + PI * 0.5] { k.br(vec3(0.0, 0.052, 0.0), vec3(0.075, 0.014, 0.016), 0.0, Quat::from_rotation_y(a), CHROME) } k.dome(vec3(0.0, 0.058, 0.0), 0.013, 0.006, 7, dot) }) }
fn toilet(k: &mut K) {
    k.sb(vec3(0.0, 0.215, -0.1), vec3(0.4, 0.43, 0.5)); k.sb(vec3(0.0, 0.62, 0.26), vec3(0.44, 0.4, 0.2));
    if k.lod == 2 { rings(k, Mat4::IDENTITY, &[[0.0, 0.13, 0.2, 0.2, -0.04, 2.6], [0.2, 0.14, 0.2, 0.2, -0.05, 2.5], [0.4, 0.2, 0.27, 0.2, -0.1, 2.2], [0.42, 0.0, 0.0, 0.0, -0.1, 2.2]], 20, 50.0, ENAMEL); lo(k, &[([0.0, 0.6, 0.27], [0.43, 0.38, 0.18], ENAMEL), ([0.0, 0.81, 0.265], [0.47, 0.05, 0.21], ENAMEL), ([0.0, 0.62, 0.13], [0.36, 0.4, 0.03], OAK), ([0.0, 0.21, 0.2], [0.22, 0.4, 0.2], ENAMEL)]); return }
    let full = [[0.0, 0.135, 0.2, 0.22, -0.03, 2.8], [0.02, 0.14, 0.205, 0.225, -0.03, 2.8], [0.035, 0.122, 0.185, 0.21, -0.03, 2.6], [0.14, 0.108, 0.165, 0.2, -0.03, 2.4], [0.22, 0.125, 0.19, 0.19, -0.05, 2.3], [0.3, 0.17, 0.25, 0.19, -0.08, 2.2], [0.365, 0.193, 0.275, 0.195, -0.1, 2.2], [0.395, 0.196, 0.28, 0.198, -0.1, 2.2], [0.405, 0.186, 0.27, 0.188, -0.1, 2.2], [0.402, 0.14, 0.215, 0.135, -0.1, 2.15], [0.375, 0.132, 0.205, 0.128, -0.1, 2.1], [0.28, 0.1, 0.15, 0.1, -0.1, 2.0], [0.24, 0.07, 0.09, 0.07, -0.09, 2.0]];
    let few: Vec<[f32; 6]> = [0, 3, 5, 7, 9, 12].iter().map(|i| full[*i]).collect(); if k.hi() { rings(k, Mat4::IDENTITY, &full, 20, 50.0, ENAMEL) } else { rings(k, Mat4::IDENTITY, &few, 18, 60.0, ENAMEL) }
    rings(k, Mat4::IDENTITY, &[[0.262, 0.088, 0.125, 0.088, -0.095, 2.0], [0.2625, 0.0, 0.0, 0.0, -0.095, 2.0]], 16, 60.0, s(Mat::Plastic, 0x8FD0D6));
    // timber seat (down) and lid leaning on the cistern
    let seat = [[0.408, 0.198, 0.283, 0.19, -0.1, 2.2], [0.416, 0.205, 0.29, 0.196, -0.1, 2.2], [0.428, 0.2, 0.285, 0.19, -0.1, 2.2], [0.432, 0.17, 0.25, 0.16, -0.1, 2.2], [0.426, 0.128, 0.2, 0.12, -0.1, 2.15], [0.408, 0.122, 0.195, 0.114, -0.1, 2.15]]; if k.hi() { rings(k, Mat4::IDENTITY, &seat, 20, 60.0, OAK) } else { rings(k, Mat4::IDENTITY, &[seat[1], seat[3], seat[5]], 18, 60.0, OAK) }
    k.at(t(0.0, 0.432, 0.1) * rx(PI * 0.5 + 0.045) * t(0.0, 0.0, -0.2), |k| { let l = [[-0.011, 0.18, 0.27, 0.185, 0.0, 2.2], [-0.007, 0.197, 0.285, 0.2, 0.0, 2.2], [0.007, 0.197, 0.285, 0.2, 0.0, 2.2], [0.012, 0.18, 0.268, 0.184, 0.0, 2.2], [0.013, 0.0, 0.0, 0.0, 0.0, 2.2]]; let b = [-0.0112, 0.0, 0.0, 0.0, 0.0, 2.2]; let mut a = vec![b]; a.extend(l); if k.hi() { rings(k, t(0.0, 0.0, 0.0), &a, 18, 50.0, OAK.k(1.05)) } else { rings(k, Mat4::IDENTITY, &[a[0], a[2], a[3], a[5]], 16, 50.0, OAK.k(1.05)) } });
    k.mir(|k| k.b(vec3(0.075, 0.43, 0.1), vec3(0.045, 0.03, 0.04), 0.008, CHROME));
    k.b(vec3(0.0, 0.39, 0.23), vec3(0.3, 0.07, 0.22), 0.02, ENAMEL); k.b(vec3(0.0, 0.2, 0.22), vec3(0.17, 0.36, 0.2), 0.03, ENAMEL.k(0.97));
    // cistern tapers toward its foot
    let m = if k.hi() { bbox(vec3(0.45, 0.37, 0.185), 0.03, 2) } else { cbox(vec3(0.45, 0.37, 0.185), 0.02, false) }.map(|v| { let f = v.pos[1] / 0.37 + 0.5; v.pos[0] *= 0.88 + 0.12 * f; v.pos[2] = v.pos[2] * (0.86 + 0.14 * f) + 0.013 * (1.0 - f) }).at(vec3(0.0, 0.6, 0.255)); k.put(m, ENAMEL);
    k.b(vec3(0.0, 0.807, 0.253), vec3(0.485, 0.046, 0.215), 0.016, ENAMEL.k(1.02)); disc(k, vec3(0.0, 0.829, 0.25), 0.036, 0.034, 0.007, 10, 0.0, CHROME); disc(k, vec3(0.0, 0.836, 0.25), 0.026, 0.023, 0.007, 9, 0.0, CHROME.k(1.05));
    if k.hi() { k.mir(|k| k.dome(vec3(0.125, 0.02, 0.05), 0.013, 0.012, 7, CHROME)) }
    k.at(t(-0.145, 0.83, 0.25), |k| { disc(k, Vec3::ZERO, 0.056, 0.056, 0.1, 12, 0.006, F_FLAT); disc(k, vec3(0.0, 0.0995, 0.0), 0.02, 0.02, 0.002, 8, 0.0, s(Mat::Flat, 0xA9835C)) }); k.at(t(0.14, 0.83, 0.25), |k| { turned(k, Vec3::ZERO, &[(0.032, 0.0), (0.043, 0.072), (0.048, 0.074), (0.048, 0.09), (0.038, 0.088), (0.0, 0.08)], 9, W_BLUE.mat(Mat::Plastic)); if k.hi() { for i in 0..4 { let a = i as f32 * 1.7; k.at(t(0.0, 0.08, 0.0) * ry(a) * rx(0.4), |k| k.put(cloth(grid(&[-1.0, 1.0], &lin(0.0, 1.0, 2), 60.0, |x, v| vec3(x * 0.018 * (0.15 + (v * PI).sin()), v * 0.12, v * v * 0.03))), LEAF)) } } });
    k.pipe(&[vec3(-0.17, 0.42, 0.29), vec3(-0.17, 0.14, 0.3), vec3(-0.17, 0.14, 0.345)], 0.02, 0.008, 5, CHROME);
}
fn sink(k: &mut K) {
    k.sb(vec3(0.0, 0.78, 0.0), vec3(0.7, 0.2, 0.5)); k.sb(vec3(0.0, 0.34, 0.08), vec3(0.26, 0.68, 0.26));
    if k.lod == 2 { rings(k, Mat4::IDENTITY, &[[0.0, 0.15, 0.13, 0.13, 0.08, 3.0], [0.66, 0.1, 0.09, 0.09, 0.08, 3.0], [0.7, 0.26, 0.19, 0.17, 0.05, 3.2], [0.86, 0.35, 0.25, 0.25, 0.0, 5.0], [0.87, 0.27, 0.18, 0.1, -0.02, 3.0], [0.78, 0.0, 0.0, 0.0, -0.02, 2.0]], 20, 50.0, ENAMEL); lo(k, &[([0.0, 0.93, 0.225], [0.68, 0.13, 0.05], ENAMEL), ([0.0, 0.93, 0.13], [0.04, 0.12, 0.12], CHROME), ([0.33, 0.66, -0.1], [0.06, 0.36, 0.2], F_CORAL)]); return }
    let ped = [[0.0, 0.16, 0.14, 0.13, 0.09, 3.4], [0.035, 0.16, 0.14, 0.13, 0.09, 3.4], [0.06, 0.13, 0.115, 0.11, 0.09, 3.2], [0.3, 0.1, 0.09, 0.09, 0.09, 3.0], [0.58, 0.105, 0.095, 0.095, 0.09, 3.0], [0.68, 0.15, 0.13, 0.12, 0.08, 3.0]];
    let bas = [[0.665, 0.14, 0.12, 0.13, 0.07, 3.0], [0.7, 0.25, 0.18, 0.17, 0.05, 3.2], [0.76, 0.325, 0.235, 0.22, 0.01, 4.0], [0.83, 0.345, 0.25, 0.245, 0.0, 5.0], [0.865, 0.348, 0.252, 0.246, 0.0, 5.5], [0.877, 0.335, 0.24, 0.235, 0.0, 5.5], [0.876, 0.275, 0.18, 0.115, -0.035, 3.0], [0.86, 0.262, 0.17, 0.105, -0.035, 2.8], [0.8, 0.23, 0.145, 0.09, -0.035, 2.6], [0.755, 0.15, 0.1, 0.06, -0.035, 2.2], [0.745, 0.0, 0.0, 0.0, -0.035, 2.0]];
    let sub = |r: &[[f32; 6]], i: &[usize]| -> Vec<[f32; 6]> { i.iter().map(|j| r[*j]).collect() };
    if k.hi() { rings(k, Mat4::IDENTITY, &ped, 16, 50.0, ENAMEL); rings(k, Mat4::IDENTITY, &bas, 24, 50.0, ENAMEL) } else { rings(k, Mat4::IDENTITY, &sub(&ped, &[0, 2, 4, 5]), 13, 50.0, ENAMEL); rings(k, Mat4::IDENTITY, &sub(&bas, &[0, 2, 4, 6, 8, 10]), 20, 50.0, ENAMEL) }
    disc(k, vec3(0.0, 0.745, -0.035), 0.026, 0.024, 0.005, 10, 0.002, CHROME); if k.hi() { disc(k, vec3(0.0, 0.7505, -0.035), 0.013, 0.013, 0.001, 8, 0.0, GAP) }
    k.ex(&clipped(0.69, 0.13, 0.04), 0.035, 0.01, t(0.0, 0.925, 0.228), ENAMEL); if k.hi() { k.b(vec3(0.0, 0.94, 0.2095), vec3(0.6, 0.014, 0.004), 0.0, TEAL.mat(Mat::Plastic)) }
    tap(k, vec3(0.0, 0.876, 0.155), 0.1, 0.11); cross_tap(k, vec3(-0.12, 0.876, 0.155), CORAL); cross_tap(k, vec3(0.12, 0.876, 0.155), s(Mat::Flat, 0x3E7FB0));
    k.at(t(0.245, 0.876, 0.14), |k| { turned(k, Vec3::ZERO, &[(0.036, 0.0), (0.04, 0.085), (0.034, 0.085), (0.03, 0.02)], 9, s(Mat::Plastic, 0x3FA0A4)); if k.hi() { for (a, p) in [(0.25, CORAL), (-0.3, AMBER)] { k.at(t(0.0, 0.02, 0.0) * rz(a), |k| { k.b(vec3(0.0, 0.085, 0.0), vec3(0.01, 0.17, 0.007), 0.0, p.mat(Mat::Plastic)); k.b(vec3(0.0, 0.158, -0.01), vec3(0.012, 0.028, 0.014), 0.0, F_FLAT) }) } } });
    k.b(vec3(-0.25, 0.884, 0.14), vec3(0.11, 0.014, 0.075), 0.005, s(Mat::Plastic, 0x3FA0A4)); k.rb(vec3(-0.25, 0.902, 0.14), vec3(0.075, 0.026, 0.048), 0.012, 1, s(Mat::Plastic, 0xF0B9A0));
    // towel rail and towel on the left side seen from the front
    k.pipe(&[vec3(0.33, 0.8, 0.1), vec3(0.385, 0.8, 0.1), vec3(0.385, 0.8, -0.16), vec3(0.33, 0.8, -0.16)], 0.02, 0.008, 6, CHROME);
    let tw = [(0.362, 0.55), (0.368, 0.78), (0.374, 0.805), (0.385, 0.815), (0.397, 0.805), (0.402, 0.77), (0.404, 0.6), (0.404, 0.555), (0.404, 0.53), (0.402, 0.485)]; let us = if k.hi() { lin(-0.125, 0.07, 6) } else { vec![-0.125, 0.07] };
    for (a, b, p) in [(0, 6, F_CORAL), (6, 7, LINEN), (7, 9, F_CORAL)] { let g = grid(&us, &lin(a as f32, b as f32, b - a), 80.0, |z, v| { let (x, y) = tw[v.round() as usize]; let q = smoothstep(4.0, 9.0, v) + smoothstep(1.5, 0.0, v); vec3(x + 0.005 * q * (z * 65.0).sin(), y + 0.006 * (z * 30.0).sin() * q, -z - 0.03) }); k.put(cloth(g), p) }
    k.pipe(&[vec3(0.0, 0.7, 0.17), vec3(0.0, 0.42, 0.2), vec3(0.0, 0.42, 0.248)], 0.03, 0.016, 7, CHROME);
}
/// Body, rim, feet, drain and colliders of a bathtub as it leaves the factory: no taps, nothing on it. `out` = the outside.
pub(crate) fn tub(k: &mut K, out: S) {
    for z in [-0.35, 0.35] { k.sb(vec3(0.0, 0.34, z), vec3(1.74, 0.54, 0.09)) } for x in [-0.82, 0.82] { k.sb(vec3(x, 0.34, 0.0), vec3(0.1, 0.54, 0.62)) } k.sb(vec3(0.0, 0.14, 0.0), vec3(1.56, 0.12, 0.62));
    if k.lod == 2 { rings(k, Mat4::IDENTITY, &[[0.09, 0.62, 0.22, 0.22, 0.0, 3.0], [0.57, 0.82, 0.35, 0.35, 0.0, 3.6]], 20, 60.0, out); rings(k, Mat4::IDENTITY, &[[0.57, 0.82, 0.35, 0.35, 0.0, 3.6], [0.6, 0.875, 0.4, 0.4, 0.0, 3.6], [0.58, 0.78, 0.31, 0.31, 0.0, 3.4], [0.2, 0.62, 0.22, 0.22, 0.0, 3.0], [0.19, 0.0, 0.0, 0.0, 0.0, 3.0]], 20, 50.0, ENAMEL); return }
    let hi = k.hi(); let shell = [[0.085, 0.3, 0.1, 0.1, 0.0, 3.0], [0.095, 0.58, 0.19, 0.19, 0.0, 3.0], [0.15, 0.68, 0.255, 0.255, 0.0, 3.2], [0.32, 0.76, 0.305, 0.305, 0.0, 3.4], [0.5, 0.8, 0.335, 0.335, 0.0, 3.6], [0.565, 0.815, 0.345, 0.345, 0.0, 3.6]];
    let rim = [[0.555, 0.812, 0.342, 0.342, 0.0, 3.6], [0.55, 0.85, 0.375, 0.375, 0.0, 3.6], [0.562, 0.872, 0.397, 0.397, 0.0, 3.6], [0.585, 0.876, 0.4, 0.4, 0.0, 3.6], [0.602, 0.862, 0.387, 0.387, 0.0, 3.6], [0.604, 0.83, 0.357, 0.357, 0.0, 3.6], [0.585, 0.795, 0.325, 0.325, 0.0, 3.5], [0.48, 0.765, 0.3, 0.3, 0.0, 3.4], [0.26, 0.7, 0.26, 0.26, 0.0, 3.2], [0.18, 0.6, 0.2, 0.2, 0.0, 3.0], [0.165, 0.4, 0.12, 0.12, 0.0, 2.6], [0.16, 0.0, 0.0, 0.0, 0.0, 2.0]];
    let sg = 26; if hi { rings(k, Mat4::IDENTITY, &shell, sg, 60.0, out); rings(k, Mat4::IDENTITY, &rim, sg, 60.0, ENAMEL) } else { rings(k, Mat4::IDENTITY, &[shell[0], shell[2], shell[4]], sg, 60.0, out); rings(k, Mat4::IDENTITY, &[shell[4], rim[2], rim[4], rim[6], rim[8], rim[9], rim[11]], sg, 60.0, ENAMEL) }
    if hi { rings(k, Mat4::IDENTITY, &[[0.4, 0.784, 0.324, 0.324, 0.0, 3.5], [0.43, 0.791, 0.331, 0.331, 0.0, 3.5]], sg, 60.0, CREAM) }
    // brass feet: curled brackets on ball toes
    for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0f32)] { let a = vec3(0.5 * sx, 0.2, 0.2 * sz); let d = vec3(0.55 * sx, 0.0, 0.83 * sz).normalize(); k.tube(&[a, a + d * 0.075 - Vec3::Y * 0.05, a + d * 0.085 - Vec3::Y * 0.11, a + d * 0.05 - Vec3::Y * 0.155], &[0.045, 0.038, 0.024, 0.026], 6, BRASS); orb(k, a + d * 0.06 + vec3(0.0, -0.166, 0.0), 0.034, 7, BRASS) }
    disc(k, vec3(0.4, 0.163, 0.0), 0.034, 0.032, 0.006, 10, 0.002, CHROME);
}
fn bathtub(k: &mut K) {
    tub(k, s(Mat::MetalPainted, 0x2F8F92)); if k.lod == 2 { return } let hi = k.hi();
    // taps at the +X end
    k.at(t(0.835, 0.6, 0.0) * ry(PI * 0.5), |k| { tap(k, vec3(0.0, 0.0, 0.0), 0.15, 0.13); cross_tap(k, vec3(-0.1, 0.0, 0.0), CORAL); cross_tap(k, vec3(0.1, 0.0, 0.0), s(Mat::Flat, 0x3E7FB0)) });
    if hi { k.at(t(0.772, 0.47, 0.0) * rz(PI * 0.5), |k| disc(k, Vec3::ZERO, 0.035, 0.032, 0.012, 10, 0.003, CHROME)); k.tube(&[vec3(0.76, 0.46, 0.0), vec3(0.7, 0.3, 0.05), vec3(0.6, 0.19, 0.06), vec3(0.45, 0.175, 0.02)], &[0.004], 4, CHROME); disc(k, vec3(0.44, 0.168, 0.015), 0.024, 0.02, 0.025, 8, 0.003, BLACK) }
    // duckboard rack with brush, soap, sponge; towel over the rim; bath mat edge
    k.at(t(-0.12, 0.61, 0.0), |k| { for x in [-0.075, 0.0, 0.075] { k.b(vec3(x, 0.012, 0.0), vec3(0.055, 0.02, 0.84), 0.0, PINE) } for z in [-0.36, 0.36] { k.b(vec3(0.0, -0.004, z * 0.78), vec3(0.2, 0.014, 0.04), 0.0, OAK) }
        k.rb(vec3(0.0, 0.043, -0.12), vec3(0.1, 0.045, 0.07), 0.018, 1, s(Mat::Flat, 0xEDBE58)); k.rb(vec3(0.01, 0.036, 0.02), vec3(0.055, 0.03, 0.085), 0.012, 1, s(Mat::Plastic, 0xF0B9A0)); k.br(vec3(0.0, 0.036, 0.2), vec3(0.036, 0.016, 0.24), 0.006, Quat::from_rotation_y(0.15), W_CORAL); k.br(vec3(0.012, 0.052, 0.28), vec3(0.05, 0.02, 0.09), 0.0, Quat::from_rotation_y(0.15), F_FLAT) });
    let tw = [(-0.3, 0.42), (-0.315, 0.58), (-0.34, 0.612), (-0.385, 0.612), (-0.408, 0.59), (-0.412, 0.54), (-0.41, 0.36), (-0.408, 0.33), (-0.408, 0.305), (-0.405, 0.26)]; let us = if hi { lin(-0.17, 0.17, 5) } else { vec![-0.17, 0.17] };
    for (a, b, p) in [(0, 6, LINEN), (6, 7, F_CORAL), (7, 8, LINEN), (8, 9, F_INK)] { let g = grid(&us, &lin(a as f32, b as f32, b - a), 80.0, |x, v| { let (z, y) = tw[v.round() as usize]; let q = smoothstep(4.0, 9.0, v); vec3(-x * (1.0 + 0.04 * q) - 0.5, y + 0.004 + 0.012 * q * (x * 9.0).sin(), z - 0.004 - (0.5 + 0.5 * (x * 42.0).sin()) * 0.018 * q) }); k.put(cloth(g), p) }
}

// ---- light, floor, study ----
fn floor_lamp(k: &mut K) {
    k.sb(vec3(0.0, 0.62, 0.0), vec3(0.09, 1.24, 0.09)); k.sc(vec3(0.0, 1.3, 0.0), 0.2, 0.34);
    let shade = s(Mat::Fabric, 0xF3DDB0).glow(16); let legs: [(f32, f32); 3] = [(PI * 0.5, 0.0), (PI * 0.5 + TAU / 3.0, 0.0), (PI * 0.5 - TAU / 3.0, 0.0)]; let ft = |a: f32, r: f32, y: f32| vec3(a.cos() * r, y, -a.sin() * r);
    if k.lod == 2 { for (a, _) in legs { k.beam(ft(a, 0.23, 0.0), ft(a, 0.03, 1.1), 0.04, 0.03, 0.0, OAK) } k.c(vec3(0.0, 1.3, 0.0), 0.215, 0.145, 0.33, 20, 0.0, shade); k.c(vec3(0.0, 1.08, 0.0), 0.05, 0.03, 0.22, 12, 0.0, BRASS); return }
    for (i, (a, _)) in legs.into_iter().enumerate() { let (f, u) = (ft(a, 0.235, 0.0), ft(a, 0.045, 1.13)); let q = |g: f32| f.lerp(u, g); k.beam(q(0.03), q(1.0), 0.034, 0.03, 0.007, OAK); k.cone(q(0.0), q(0.06), 0.008, 0.021, 7, BRASS); // survey-tripod legs with 3:1:1 bands
        if i == 0 { for (g0, g1, p) in [(0.3, 0.48, CORAL), (0.48, 0.54, CREAM), (0.54, 0.6, INK)] { k.beam(q(g0), q(g1), 0.037, 0.033, 0.0, p) } } else { k.beam(q(0.47), q(0.51), 0.04, 0.036, 0.004, BRASS) } }
    k.around(3, |k, _| { let p = ft(PI * 0.5, 0.1385, 0.555); let q = ry(TAU / 3.0).transform_point3(p); k.rod(p, q, 0.006, 5, BRASS) });
    turned(k, vec3(0.0, 1.08, 0.0), &[(0.03, 0.0), (0.058, 0.012), (0.062, 0.04), (0.05, 0.06), (0.03, 0.075), (0.022, 0.12), (0.022, 0.17), (0.034, 0.18), (0.034, 0.21), (0.0, 0.215)], 12, BRASS); k.around(3, |k, _| k.at(t(0.0, 1.105, -0.058) * rx(-PI * 0.5), |k| disc(k, Vec3::ZERO, 0.017, 0.013, 0.02, 7, 0.003, INK)));
    disc(k, vec3(0.0, 1.28, 0.0), 0.02, 0.02, 0.05, 8, 0.0, CREAM); orb(k, vec3(0.0, 1.385, 0.0), 0.05, 10, LAMP);
    // shade: pleated drum, hollow, with bound rims
    let n = if k.hi() { 24 } else { 12 }; let (y0, y1, r0, r1) = (1.3, 1.63, 0.215, 0.145); let hi = k.hi();
    let sh = |in_: f32| move |u: f32, y: f32| { let f = (y - y0) / (y1 - y0); let i = (u / TAU * n as f32).round() as i32; let r = lerp(r0, r1, f) - in_ + if hi && i % 2 == 0 { 0.006 } else { 0.0 }; let (s_, c_) = if i == n { (0.0, 1.0) } else { u.sin_cos() }; vec3(c_ * r, y, -s_ * r) };
    let us = lin(0.0, TAU, n as usize); k.put(grid(&us, &[y0, (y0 + y1) * 0.5, y1], if hi { 20.0 } else { 60.0 }, sh(0.0)), shade); let mut inn = grid(&us, &[y0, y1], 60.0, sh(0.008)); for c in inn.idx.chunks_mut(3) { c.swap(1, 2) } let inn = inn.map(|v| { let n = -v.n(); v.set_n(n) }); k.put(inn, s(Mat::Fabric, 0xFFE3AE).glow(40));
    k.ring(vec3(0.0, y0, 0.0), r0 + 0.001, 0.009, 24, F_CORAL); k.ring(vec3(0.0, y1, 0.0), r1 + 0.001, 0.008, 20, F_CORAL); if hi { for a in [0.0, PI * 0.5] { k.br(vec3(0.0, 1.6, 0.0), vec3(0.28, 0.006, 0.006), 0.0, Quat::from_rotation_y(a), BRASS) } k.rod(vec3(0.0, 1.45, 0.0), vec3(0.0, 1.66, 0.0), 0.005, 5, BRASS); orb(k, vec3(0.0, 1.67, 0.0), 0.015, 7, BRASS); k.rod(vec3(0.05, 1.33, -0.04), vec3(0.052, 1.17, -0.041), 0.0025, 4, CREAM); orb(k, vec3(0.052, 1.165, -0.041), 0.011, 6, CORAL) }
}
fn rug(k: &mut K) {
    // woven bands and motifs are thin inlaid slabs, rippled together at the end
    let (w, d) = (2.6, 1.8); let c1 = s(Mat::Carpet, 0xF1ECE0).tint(); let c2 = s(Mat::Carpet, 0xBDB6AA).tint(); let cr = s(Mat::Carpet, 0xEFE3CB); let co = s(Mat::Carpet, 0xE07257); let ik = s(Mat::Carpet, 0x34466E); let am = s(Mat::Carpet, 0xE2AA4C);
    if k.lod == 2 { lo(k, &[([0.0, 0.005, 0.0], [w - 0.16, 0.01, d], c1), ([0.0, 0.008, 0.0], [2.1, 0.01, 1.46], cr), ([0.0, 0.011, 0.0], [1.98, 0.01, 1.34], c1), ([0.0, 0.014, 0.0], [0.62, 0.01, 0.86], cr), ([-0.68, 0.014, 0.0], [0.4, 0.01, 0.6], co), ([0.68, 0.014, 0.0], [0.4, 0.01, 0.6], co)]); return }
    let hi = k.hi(); let l0 = w - 0.18; let start = k.m.verts.len();
    let slab = |k: &mut K, p: &[Vec2], y: f32, c: S| { let hi = hi && y > 0.007; // flat polygon with a short skirt
        let mut q = p.to_vec(); let a: f32 = (0..q.len()).map(|i| q[i].perp_dot(q[(i + 1) % q.len()])).sum(); if a < 0.0 { q.reverse() } let mut m = MeshData::new(); for v in &q { m.verts.push(Vertex::new(vec3(v.x, y, -v.y), Vec3::Y, vec2(v.x, v.y))) } m.idx = triangulate(&q);
        if hi { for i in 0..q.len() { let j = (i + 1) % q.len(); let o = m.verts.len() as u32; let n = (q[j] - q[i]).perp() * -1.0; for (v, h) in [(q[i], y - 0.004), (q[j], y - 0.004), (q[j], y), (q[i], y)] { m.verts.push(Vertex::new(vec3(v.x, h, -v.y), vec3(n.x, 0.0, -n.y), vec2(v.x, v.y))) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } } k.put(m, c) };
    let rect = |x: f32, z: f32, w: f32, h: f32| vec![vec2(x - w * 0.5, z - h * 0.5), vec2(x + w * 0.5, z - h * 0.5), vec2(x + w * 0.5, z + h * 0.5), vec2(x - w * 0.5, z + h * 0.5)];
    let base = grid(&lin(-l0 * 0.5, l0 * 0.5, if hi { 14 } else { 5 }), &lin(d * 0.5, -d * 0.5, if hi { 8 } else { 3 }), 180.0, |x, z| vec3(x, 0.008, z)); k.put(base, c1); for z in [-1.0, 1.0f32] { let g = grid(&[-l0 * 0.5, l0 * 0.5], &[0.0, 0.0085], 60.0, |x, y| vec3(x * z, y, z * (d * 0.5 + 0.014 - y * 1.7))).map(|v| v.set_n(vec3(0.0, 1.0, z * 0.4))); k.put(g, cr) }
    // borders: wide tinted edge, cream line, ink line, coral end bands (3:1:1 again)
    for z in [-1.0, 1.0] { slab(k, &rect(0.0, z * 0.73, 2.14, 0.05), 0.012, cr); slab(k, &rect(0.0, z * 0.66, 2.02, 0.03), 0.012, ik) } for x in [-1.0, 1.0] { slab(k, &rect(x * 1.045, 0.0, 0.05, 1.41), 0.012, cr); slab(k, &rect(x * 0.995, 0.0, 0.03, 1.29), 0.012, ik); slab(k, &rect(x * 1.16, 0.0, 0.05, d - 0.02), 0.012, co) }
    // saw-tooth along the long edges
    if hi { for i in 0..15 { let x = (i as f32 - 7.0) * 0.14; for z in [-1.0, 1.0] { slab(k, &[vec2(x - 0.05, z * 0.79), vec2(x + 0.05, z * 0.79), vec2(x, z * 0.85)], 0.012, am) } } }
    // three clipped medallions with stake glyphs
    for (i, x) in [-0.64, 0.0, 0.64].into_iter().enumerate() { let mid = i == 1; let (a, b) = if mid { (0.31, 0.5) } else { (0.24, 0.4) }; let dia = |f: f32| { let c = 0.3; vec![vec2(x, -b * f), vec2(x + a * f, 0.0), vec2(x, b * f), vec2(x - a * f * (1.0 - c), b * f * c), vec2(x - a * f * (1.0 - c), -b * f * c)] };
        slab(k, &dia(1.0), 0.012, if mid { cr } else { co }); slab(k, &dia(0.84), 0.015, if mid { ik } else { cr }); slab(k, &dia(0.66), 0.018, if mid { co } else { c2 });
        if hi { for (j, h) in [5.0, 7.0, 4.0, 6.0].into_iter().enumerate() { let u = if mid { 0.021 } else { 0.013 }; let xx = x + (j as f32 - 1.5) * u * 1.9; slab(k, &rect(xx, (h - 7.0) * u * 0.5, u, h * u), 0.021, cr) } } }
    if hi { for x in [-0.32, 0.32] { for z in [-0.42, 0.42] { slab(k, &[vec2(x - 0.07, z), vec2(x, z - 0.1), vec2(x + 0.07, z), vec2(x, z + 0.1)], 0.012, am); slab(k, &[vec2(x - 0.03, z), vec2(x, z - 0.045), vec2(x + 0.03, z), vec2(x, z + 0.045)], 0.015, ik) } } for x in [-0.86, 0.86] { for z in [-0.5, 0.5] { slab(k, &[vec2(x - 0.06, z), vec2(x, z - 0.08), vec2(x + 0.06, z), vec2(x, z + 0.08)], 0.012, cr) } } }
    // tassels
    let n = if hi { 26 } else { 0 }; for x in [-1.0, 1.0f32] { for i in 0..n { let z = (i as f32 / (n - 1) as f32 - 0.5) * (d - 0.04); let j = hash2(i, x as i32, 4) - 0.5; let l = 0.078 + 0.02 * hash2(i, 9, 4); let q = [vec2(x * l0 * 0.5, -z - 0.009), vec2(x * l0 * 0.5, -z + 0.009), vec2(x * (l0 * 0.5 + l), -z + 0.017 + j * 0.03), vec2(x * (l0 * 0.5 + l), -z - 0.017 + j * 0.03)]; slab(k, &q, 0.006, cr) } if !hi { slab(k, &rect(x * (l0 * 0.5 + 0.035), 0.0, 0.07, d - 0.05), 0.004, cr) } }
    for v in &mut k.m.verts[start..] { let (x, z) = (v.pos[0], v.pos[2]); if v.pos[1] > 0.005 { v.pos[1] += 0.0035 * noise2(vec2(x * 2.5, z * 2.5), 8).abs() } v.pos[2] += 0.012 * (x * 2.2 + 0.6).sin(); v.pos[0] += 0.01 * (z * 2.6).sin() }
}
fn desk(k: &mut K) {
    k.sb(vec3(0.0, 0.735, 0.0), vec3(1.5, 0.06, 0.7)); k.sb(vec3(-0.53, 0.355, 0.01), vec3(0.4, 0.71, 0.62)); k.sb(vec3(0.69, 0.355, 0.01), vec3(0.07, 0.71, 0.62));
    if k.lod == 2 { lo(k, &[([0.0, 0.74, 0.0], [1.5, 0.05, 0.7], OAK), ([-0.53, 0.36, 0.01], [0.4, 0.7, 0.6], WALNUT), ([0.69, 0.36, 0.01], [0.07, 0.7, 0.6], WALNUT), ([-0.53, 0.37, -0.3], [0.35, 0.6, 0.02], W_CREAM), ([0.08, 0.4, 0.29], [0.9, 0.4, 0.03], WALNUT), ([0.0, 0.77, -0.05], [0.5, 0.01, 0.36], PAPER), ([0.55, 0.97, 0.16], [0.2, 0.4, 0.2], CORAL), ([-0.55, 0.82, 0.2], [0.26, 0.12, 0.2], s(Mat::Flat, 0x2B9A98))]); return }
    for i in 0..3 { let w = 0.7 / 3.0; k.b(vec3(0.0, 0.7375 + [0.0, 0.0012, -0.001][i], -0.35 + w * (i as f32 + 0.5)), vec3(1.51, 0.055, w - 0.002), 0.012, [OAK, OAK.k(1.07), OAK.k(0.96)][i]) }
    k.b(vec3(-0.53, 0.38, 0.015), vec3(0.4, 0.66, 0.6), 0.012, WALNUT); k.b(vec3(-0.53, 0.03, 0.02), vec3(0.36, 0.06, 0.54), 0.0, SOOT);
    for (i, (y, h)) in [(0.61, 0.165), (0.435, 0.165), (0.21, 0.265)].into_iter().enumerate() { let o = if i == 1 { 0.045 } else { 0.0 }; k.at(t(-0.53, y, -0.292 - o), |k| { front(k, Vec3::ZERO, 0.365, h, W_CREAM, W_CREAM.k(1.05)); if o > 0.0 { k.b(vec3(0.0, 0.0, 0.05), vec3(0.32, h - 0.035, 0.06), 0.0, PINE); k.br(vec3(0.05, h * 0.5 - 0.012, 0.035), vec3(0.16, 0.05, 0.003), 0.0, Quat::from_rotation_z(0.06), PAPER) } pull(k, vec3(0.06, 0.0, -0.013), vec3(-0.06, 0.0, -0.013), 0.028, 0.008, BRASS) }) }
    for z in [-0.255, 0.27] { leg(k, vec3(0.69, 0.71, z), vec3(0.7, 0.0, z * 1.05), 0.08, 0.055, WALNUT) } k.b(vec3(0.695, 0.17, 0.01), vec3(0.036, 0.05, 0.5), 0.01, WALNUT); k.b(vec3(0.69, 0.66, 0.01), vec3(0.04, 0.09, 0.48), 0.008, WALNUT);
    k.b(vec3(0.17, 0.5, 0.285), vec3(1.02, 0.38, 0.025), 0.007, WALNUT.k(0.92)); k.b(vec3(0.17, 0.665, -0.29), vec3(1.0, 0.09, 0.028), 0.008, WALNUT); k.ex(&clipped(0.42, 0.075, 0.03), 0.018, 0.006, t(0.17, 0.665, -0.307), W_CREAM); knob(k, vec3(0.17, 0.665, -0.316), 0.014, BRASS);
    let y = 0.766; // work in progress: blotter, chart, papers, rolled charts, mug of pencils, books, lamp
    k.b(vec3(0.06, y + 0.002, -0.09), vec3(0.62, 0.005, 0.42), 0.0, s(Mat::Leather, 0x2F6F72)); k.at(t(0.04, y + 0.0045, -0.08) * ry(0.06), |k| chart(k, 0.44, 0.31)); k.br(vec3(0.33, y + 0.005, -0.16), vec3(0.2, 0.004, 0.27), 0.0, Quat::from_rotation_y(-0.25), PAPER.k(0.97)); if k.hi() { k.at(t(0.33, y + 0.0085, -0.16) * ry(-0.25) * rx(-PI * 0.5), |k| for i in 0..6 { let yy = 0.1 - i as f32 * 0.034; k.line(&[vec2(-0.075, yy), vec2(-0.075 + [0.1, 0.15, 0.14, 0.15, 0.12, 0.07][i], yy)], 0.006, 0.0, Mat4::IDENTITY, INK) }) }
    k.br(vec3(0.27, y + 0.013, -0.2), vec3(0.16, 0.012, 0.012), 0.003, Quat::from_rotation_y(0.7), CORAL);
    k.at(t(0.1, y, 0.24) * ry(0.05), |k| { for (x, yy, z, r, l, p) in [(0.0, 0.028, 0.0, 0.028, 0.56, PAPER), (0.04, 0.026, -0.058, 0.026, 0.48, PAPER.k(0.94)), (-0.03, 0.074, -0.028, 0.025, 0.5, s(Mat::Flat, 0xDCE4DA))] { k.rod(vec3(x - l * 0.5, yy, z), vec3(x + l * 0.5, yy, z), r, 9, p); if k.hi() { k.rod(vec3(x - 0.02, yy, z), vec3(x + 0.02, yy, z), r + 0.002, 9, F_CORAL); for e in [-1.0, 1.0f32] { k.at(t(x + e * (l * 0.5 + 0.001), yy, z) * rz(-e * PI * 0.5), |k| disc(k, Vec3::ZERO, r * 0.62, r * 0.6, 0.001, 7, 0.0, GAP)) } } } });
    k.at(t(-0.3, y, 0.2), |k| { disc(k, Vec3::ZERO, 0.042, 0.045, 0.1, 10, 0.004, TEAL); if k.hi() { for (i, p) in [CORAL, AMBER, INK, CREAM].into_iter().enumerate() { let a = i as f32 * 1.6; k.rod(vec3(a.cos() * 0.012, 0.03, a.sin() * 0.012), vec3(a.cos() * 0.045, 0.17 + 0.01 * i as f32, a.sin() * 0.045), 0.006, 5, p.mat(Mat::Flat)) } } });
    let mut g = Goods::new(); let mut yy = y; for (i, (c, th, a)) in [(0x33456Eu32, 0.045, 0.1), (0xE2674A, 0.035, -0.12), (0xE4D7BA, 0.03, 0.2)].into_iter().enumerate() { let z = vec3(0.27 - i as f32 * 0.02, th, 0.19); g.bx(t(-0.56, yy, 0.15) * ry(a), z, FR | FX | NX | UP, s(Mat::Flat, c)); g.label(t(-0.56, yy, 0.15) * ry(a), z, [0.06, 0.15, 0.94, 0.85], PAPER.k(0.92)); yy += th } k.raw(g.0);
    // jointed lamp in coral enamel
    k.at(t(0.56, y, 0.17), |k| { disc(k, Vec3::ZERO, 0.085, 0.075, 0.028, 12, 0.007, CORAL); let (a, b, c) = (vec3(0.0, 0.03, 0.0), vec3(0.05, 0.24, 0.05), vec3(-0.08, 0.42, -0.04)); for d in [-0.012, 0.012] { k.rod(a + Vec3::Z * d, b + Vec3::Z * d, 0.0065, 5, CHROME) } k.rod(b, c, 0.008, 6, CHROME); orb(k, b, 0.022, 8, INK); orb(k, c, 0.02, 8, INK);
        k.at(t(c.x, c.y, c.z) * rz(-0.55) * rx(0.35), |k| { turned(k, vec3(0.0, -0.115, 0.0), &[(0.085, 0.0), (0.078, 0.035), (0.05, 0.075), (0.028, 0.09), (0.026, 0.12), (0.0, 0.125)], 12, CORAL); let mut m = lathe(&[vec2(0.082, 0.0), vec2(0.046, 0.07), vec2(0.0, 0.075)], k.segs(12)); for c in m.idx.chunks_mut(3) { c.swap(1, 2) } let m = m.map(|v| { let n = -v.n(); v.set_n(n) }).at(vec3(0.0, -0.115, 0.0)); k.put(m, s(Mat::Flat, 0xFFE9BE).glow(24)); orb(k, vec3(0.0, -0.085, 0.0), 0.03, 8, LAMP) }) });
}
fn shelf_store(k: &mut K) {
    k.sb(vec3(0.0, 0.1, 0.0), vec3(2.4, 0.2, 0.9)); k.sb(vec3(0.0, 0.9, 0.0), vec3(2.4, 1.8, 0.6));
    let ys = [0.17, 0.6, 1.0, 1.37]; let dep = [0.4, 0.33, 0.31, 0.28]; let fr = W_CREAM; let mus = s(Mat::MetalPainted, 0xDDA43C);
    if k.lod == 2 { lo(k, &[([0.0, 0.085, 0.0], [2.36, 0.16, 0.88], W_TEAL), ([0.0, 0.96, 0.0], [2.3, 1.58, 0.05], fr), ([-1.178, 0.9, 0.0], [0.05, 1.76, 0.76], OAK), ([1.178, 0.9, 0.0], [0.05, 1.76, 0.76], OAK), ([0.0, 1.845, 0.0], [1.5, 0.23, 0.07], mus)]); let mut g = Goods::new(); let cc = [0xDDA43Cu32, 0xE2674A, 0x3A9693, 0xE4D7BA, 0x33456E, 0xD8584A, 0xC9B07A, 0x7FA3BD]; for sd in 0..2 { let m = ry(sd as f32 * PI); for (i, y) in ys.iter().enumerate() { g.bx(m * t(-0.57, *y, -dep[i] * 0.5), vec3(1.12, 0.25, dep[i] - 0.05), FR | UP, s(Mat::Flat, cc[(i + sd * 3) % 8]).k(0.9)); g.bx(m * t(0.57, *y, -dep[i] * 0.5), vec3(1.1, 0.22, dep[i] - 0.05), FR | UP, s(Mat::Flat, cc[(i + sd * 3 + 4) % 8]).k(0.9)) } } k.raw(g.0); return }
    // frame
    k.b(vec3(0.0, 0.075, 0.0), vec3(2.34, 0.15, 0.84), 0.0, W_TEAL.k(0.85)); k.b(vec3(0.0, 0.158, 0.0), vec3(2.36, 0.026, 0.9), 0.008, fr); k.b(vec3(0.0, 0.96, 0.0), vec3(2.3, 1.6, 0.03), 0.0, s(Mat::WoodPainted, 0xBFD0C8));
    k.mir(|k| { let sidep = [vec2(-0.44, 0.0), vec2(0.44, 0.0), vec2(0.44, 0.3), vec2(0.34, 1.76), vec2(-0.27, 1.76), vec2(-0.345, 1.66), vec2(-0.44, 0.3)]; k.ex(&sidep, 0.045, 0.012, t(1.178, 0.0, 0.0) * ry(PI * 0.5), OAK) });
    for sd in 0..2 { k.at(ry(sd as f32 * PI), |k| { for i in 0..4 { let (y, d) = (ys[i], dep[i]); if i > 0 { k.b(vec3(0.0, y - 0.013, -d * 0.5), vec3(2.31, 0.026, d), 0.0, fr) } let zz = -d - if i == 0 { 0.052 } else { 0.004 }; k.b(vec3(0.0, y - 0.014, zz), vec3(2.3, 0.042, 0.008), 0.0, W_CORAL); if k.hi() { let mut g = Goods::new(); for j in 0..6 { let x = -0.98 + j as f32 * 0.38 + (i as f32 * 0.07); g.bx(t(x, y - 0.032, zz - 0.004), vec3(0.075, 0.036, 0.002), FR, PAPER) } k.raw(g.0) } } }) }
    // goods
    let mut r = Rng::new(31); let hi = k.hi(); let mut g = Goods::new(); let lab = [0xDDA43Cu32, 0xD8584A, 0x3A9693, 0x33456E, 0x7C4A6B, 0x6E8B52]; let fl = |c: u32| s(Mat::Flat, c); let zinc = s(Mat::MetalBare, 0xC6CFD0);
    for sd in 0..2 { let m = ry(sd as f32 * PI); for i in 0..4 { let (y, d) = (ys[i], dep[i]); let room = if i < 3 { ys[i + 1] - y - 0.05 } else { 0.3 }; let mut x = -1.1; let mut n = 0;
        while x < 1.02 { let kind = (sd * 3 + i * 5 + n * 7 + [0, 2, 1, 3][i]) % 5; n += 1; let c = lab[(sd + i * 2 + n) % 6]; let run = r.range(0.34, 0.5).min(1.12 - x); if run < 0.16 { break } let used;
            match kind {
                0 | 3 => { let rad = if kind == 0 { 0.06 } else { 0.072 }; let h = if kind == 0 { 0.14 } else { 0.18 }; let cnt = ((run / (rad * 2.12)) as i32).max(1); used = cnt as f32 * rad * 2.12; let two = room > h * 2.0 + 0.02 && kind == 0; for q in 0..cnt { if r.chance(0.06) { continue } let cx = x + rad + q as f32 * rad * 2.12; for st in 0..if two && q < cnt - 1 { 2 } else { 1 } { let ox = if st == 1 { rad } else { 0.0 }; let p = m.transform_point3(vec3(cx + ox, y + st as f32 * h, -d + rad + 0.03 + r.range(0.0, 0.015))); g.tin(p, sd as f32 * PI, rad, h, if hi { 4 } else { 3 }, zinc, fl(c).k(r.range(0.95, 1.05)), zinc.k(0.92), hi && st == 0) } } }
                1 | 4 => { let w = if kind == 1 { 0.15 } else { 0.2 }; let h = room.min(if kind == 1 { 0.27 } else { 0.19 }); let cnt = ((run / (w + 0.012)) as i32).max(1); used = cnt as f32 * (w + 0.012); for q in 0..cnt { let hh = h * r.range(0.97, 1.0); let mm = m * t(x + w * 0.5 + q as f32 * (w + 0.012), y, -d * 0.5 - 0.02 + r.range(-0.012, 0.012)) * ry(r.range(-0.06, 0.06)); let z = vec3(w, hh, d * 0.62); let body = fl(if kind == 1 { c } else { 0xE9DDC3 }); g.bx(mm, z, FR | UP | FX | NX, body); if kind == 1 { let (pale, ink) = (fl(0xF2EAD6), fl(0x33456E)); g.label(mm, z, [0.0, 0.0, 1.0, 0.46], pale); g.label(mm, z, [0.14, 0.72, 0.86, 0.84], pale); if hi { let q = [(0.66, 0.2), (0.34, 0.2), (0.18, 0.44), (0.82, 0.44)].map(|(a, b)| mm.transform_point3(vec3((a - 0.5) * z.x, b * z.y, -z.z * 0.5 - 0.006))); g.quad(q, ink) } } else { g.label(mm, z, [0.0, 0.3, 1.0, 0.62], fl(c)); if hi { g.label(mm * t(0.0, 0.0, -0.002), z, [0.1, 0.42, 0.62, 0.52], fl(0xF2EAD6)) } } } }
                _ => { let w = 0.17; let cnt = ((run / (w + 0.02)) as i32).max(1); used = cnt as f32 * (w + 0.02); for q in 0..cnt { let mm = m * t(x + w * 0.5 + q as f32 * (w + 0.02), y, -d * 0.5 - 0.03); let h = 0.2; if hi { let c3 = fl([0xD9BE8C, 0xE8DCC0][q as usize % 2]); let f = |a: f32, b: f32, y: f32, z: f32| mm.transform_point3(vec3(a, y, b + z * 0.0)); let (a, b) = (w * 0.5, 0.075); let (at, bt) = (w * 0.36, 0.03); // paper sacks: tapered with folded top
                    let lo_: [Vec3; 4] = [f(-a, -b, 0.0, 0.0), f(a, -b, 0.0, 0.0), f(a, b, 0.0, 0.0), f(-a, b, 0.0, 0.0)]; let md: [Vec3; 4] = [f(-a, -b, h * 0.62, 0.0), f(a, -b, h * 0.62, 0.0), f(a, b, h * 0.62, 0.0), f(-a, b, h * 0.62, 0.0)]; let up: [Vec3; 4] = [f(-at, -bt, h, 0.0), f(at, -bt, h, 0.0), f(at, bt, h, 0.0), f(-at, bt, h, 0.0)];
                    for j in [0usize, 1, 3] { let e = (j + 1) % 4; g.quad([lo_[j], md[j], md[e], lo_[e]], c3); g.quad([md[j], up[j], up[e], md[e]], c3.k(1.05)) } g.quad([up[0], up[3], up[2], up[1]], c3.k(0.8)); g.label(mm, vec3(w, h, 0.15), [0.2, 0.18, 0.8, 0.55], fl(c)) } else { g.bx(mm, vec3(w * 0.92, h * 0.9, 0.14), FR | UP | FX, fl(0xD9BE8C)) } } } }
            x += used + 0.035 } } }
    k.raw(g.0);
    // header board, both faces
    k.mir(|k| k.b(vec3(0.5, 1.74, 0.0), vec3(0.04, 0.12, 0.03), 0.0, STEEL)); k.ex(&clipped(1.52, 0.24, 0.07), 0.04, 0.01, t(0.0, 1.84, 0.0), mus);
    for sd in 0..2 { k.at(ry(sd as f32 * PI), |k| { let x = 0.12; if k.hi() { k.put(lettering("GANNET & OATS", 0.095, 0.0, 1.35, false).ry(PI).at(vec3(-x, 1.84, -0.0225)), INK.mat(Mat::Flat)) } else { k.b(vec3(-x, 1.84, -0.021), vec3(1.0, 0.07, 0.002), 0.0, INK.mat(Mat::Flat)) }
        if k.hi() { k.at(t(0.6, 1.835, -0.023) * ry(PI), |k| { let i = INK.mat(Mat::Flat); let mut b: Vec<Vec2> = (0..=6).map(|j| { let a = PI + j as f32 / 6.0 * PI; vec2(a.cos() * 0.07, a.sin() * 0.06) }).collect(); b.extend([vec2(0.05, 0.022), vec2(0.024, 0.004), vec2(0.0, 0.022), vec2(-0.026, 0.004), vec2(-0.05, 0.022)]); k.ex(&b, 0.002, 0.0, Mat4::IDENTITY, i); k.b(vec3(0.0, -0.066, 0.0), vec3(0.06, 0.016, 0.002), 0.0, i) }) } }) }
}

// ---- outdoor ----
fn picnic_table(k: &mut K) {
    k.sb(vec3(0.0, 0.745, 0.0), vec3(1.9, 0.07, 0.8)); for z in [-0.72, 0.72] { k.sb(vec3(0.0, 0.445, z), vec3(1.9, 0.07, 0.3)) } for x in [-0.66, 0.66] { k.sb(vec3(x, 0.36, 0.0), vec3(0.1, 0.72, 0.9)) }
    let w = TIMBER; if k.lod == 2 { lo(k, &[([0.0, 0.75, 0.0], [1.9, 0.055, 0.8], w), ([0.0, 0.45, -0.72], [1.9, 0.055, 0.3], w), ([0.0, 0.45, 0.72], [1.9, 0.055, 0.3], w), ([-0.66, 0.385, 0.0], [0.05, 0.1, 1.6], TIMBER_D), ([0.66, 0.385, 0.0], [0.05, 0.1, 1.6], TIMBER_D)]); for x in [-0.66, 0.66] { for z in [-1.0, 1.0] { k.beam(vec3(x, 0.0, z * 0.66), vec3(x, 0.72, z * 0.24), 0.05, 0.1, 0.0, TIMBER_D) } } return }
    let col = [w, w.k(0.93), w.k(1.06), W_TEAL.k(1.05), w.k(0.98)]; let mut z = -0.4; for (i, bw) in [0.155, 0.15, 0.158, 0.148, 0.155].into_iter().enumerate() { let a = [0.001, -0.002, 0.002, -0.001, 0.001][i]; k.br(vec3([0.0, 0.012, -0.01, 0.005, -0.004][i], 0.7525 + [0.0, 0.002, -0.002, 0.003, 0.0][i], z + bw * 0.5), vec3(1.9 - [0.0, 0.03, 0.01, 0.05, 0.02][i], 0.05, bw), 0.012, Quat::from_rotation_y(a), col[i]); z += bw + 0.0085 }
    for sz in [-1.0, 1.0f32] { for (i, zz) in [0.648, 0.795].into_iter().enumerate() { k.br(vec3([0.0, 0.01][i] * sz, 0.452, zz * sz), vec3(1.9 - 0.02 * i as f32, 0.05, 0.14), 0.012, Quat::from_rotation_y(0.002 * sz), if i == 0 { w.k(0.96) } else { w.k(1.04) }) } }
    k.mir(|k| { let x = 0.66; k.b(vec3(x, 0.385, 0.0), vec3(0.05, 0.09, 1.7), 0.012, TIMBER_D); k.b(vec3(x, 0.7, 0.0), vec3(0.05, 0.065, 0.76), 0.01, TIMBER_D); for z in [-1.0, 1.0f32] { k.beam(vec3(x - 0.045, 0.0, z * 0.68), vec3(x - 0.045, 0.715, z * 0.23), 0.044, 0.105, 0.012, TIMBER_D); k.bolt(vec3(x + 0.026, 0.385, z * 0.42), Vec3::X, 0.017, GALV); k.bolt(vec3(x + 0.026, 0.7, z * 0.26), Vec3::X, 0.017, GALV); for (px_, pz) in [(x, 0.32), (x, 0.16)] { k.bolt(vec3(px_, 0.777, pz * z), Vec3::Y, 0.01, GALV) } k.bolt(vec3(x, 0.477, z * 0.72), Vec3::Y, 0.012, GALV) } k.beam(vec3(x - 0.03, 0.39, 0.0), vec3(0.12, 0.715, 0.0), 0.07, 0.042, 0.01, TIMBER_D) });
    k.b(vec3(0.0, 0.708, 0.0), vec3(0.07, 0.045, 0.72), 0.008, TIMBER_D);
    // repair cleat with rope lashing, lunch things
    k.at(t(-0.3, 0.7785, 0.152) * ry(0.02), |k| { k.b(vec3(0.0, 0.004, 0.0), vec3(0.16, 0.008, 0.11), 0.002, GALV); for x in [-0.055, 0.055] { for z in [-0.035, 0.035] { k.bolt(vec3(x, 0.008, z), Vec3::Y, 0.009, STEEL) } } });
    let y = 0.779; k.at(t(0.36, y, -0.12) * ry(0.4), |k| { let g = grid(&if k.hi() { lin(-0.21, 0.21, 6) } else { vec![-0.21, 0.21] }, &if k.hi() { lin(0.17, -0.17, 5) } else { vec![0.17, -0.17] }, 90.0, |x, z| vec3(x, 0.004 + 0.007 * noise2(vec2(x * 9.0, z * 9.0), 3).abs(), z)); k.put(g.clone(), F_CORAL); if k.hi() { for i in 0..2 { let a = -0.14 + i as f32 * 0.28; k.b(vec3(a, 0.0095, 0.0), vec3(0.035, 0.006, 0.335), 0.0, LINEN); k.b(vec3(0.0, 0.0105, a * 0.75), vec3(0.415, 0.006, 0.03), 0.0, LINEN) } }
        turned(k, vec3(-0.03, 0.012, 0.01), &[(0.06, 0.0), (0.075, 0.004), (0.11, 0.02), (0.106, 0.024), (0.07, 0.01), (0.0, 0.008)], 14, CREAM); k.rbr(vec3(-0.045, 0.047, 0.01), vec3(0.11, 0.045, 0.08), 0.018, 1, Quat::from_rotation_y(0.4), s(Mat::Flat, 0xD39A55)); orb(k, vec3(0.03, 0.05, 0.03), 0.032, 8, s(Mat::Flat, 0xD8503C)) });
    mug(k, vec3(0.05, y, -0.2), TEAL); k.at(t(-0.62, y, -0.05), |k| lantern(k)); 
}
/// Small storm lantern.
fn lantern(k: &mut K) { disc(k, Vec3::ZERO, 0.066, 0.055, 0.045, 10, 0.006, INK); disc(k, vec3(0.0, 0.045, 0.0), 0.046, 0.04, 0.09, 8, 0.0, s(Mat::Glass, 0xBFE0E2)); disc(k, vec3(0.0, 0.045, 0.0), 0.014, 0.004, 0.05, 6, 0.0, LAMP); disc(k, vec3(0.0, 0.135, 0.0), 0.056, 0.03, 0.035, 10, 0.006, CORAL); disc(k, vec3(0.0, 0.17, 0.0), 0.02, 0.02, 0.015, 8, 0.003, INK); if k.hi() { k.mir(|k| k.rod(vec3(0.056, 0.03, 0.0), vec3(0.05, 0.145, 0.0), 0.005, 4, INK)); k.pipe(&[vec3(0.052, 0.14, 0.0), vec3(0.055, 0.24, 0.0), vec3(-0.055, 0.24, 0.0), vec3(-0.052, 0.14, 0.0)], 0.04, 0.004, 4, GALV) } }
fn bench(k: &mut K) {
    // the backrest ends more than one step (0.50 m) above the seat: lower, and a player who stands on the seat walks into it instead of being stopped (QA-019)
    k.sb(vec3(0.0, 0.24, -0.02), vec3(1.8, 0.48, 0.46)); k.sbr(vec3(0.0, 0.74, 0.222), vec3(1.8, 0.57, 0.06), Quat::from_rotation_x(0.14));
    let w = TIMBER; if k.lod == 2 { lo(k, &[([0.0, 0.455, -0.02], [1.8, 0.05, 0.46], w)]); for y in [0.64, 0.90] { k.br(vec3(0.0, y, 0.12 + y * 0.14), vec3(1.8, 0.19, 0.04), 0.0, Quat::from_rotation_x(0.14), w) } for x in [-0.78, 0.78] { lo(k, &[([x, 0.22, -0.2], [0.06, 0.44, 0.07], INK), ([x, 0.22, 0.2], [0.06, 0.44, 0.07], INK), ([x, 0.66, -0.02], [0.06, 0.05, 0.42], INK)]); } return }
    // cast ends: one curved frame, foot pads, arm rest
    k.mir(|k| k.at(t(0.78, 0.0, 0.0), |k| { let x = t(0.0, 0.0, 0.0) * ry(-PI * 0.5); // polygon in (z, y)
        let leg_f = [vec2(-0.25, 0.0), vec2(-0.17, 0.0), vec2(-0.165, 0.2), vec2(-0.12, 0.36), vec2(-0.02, 0.4), vec2(0.1, 0.36), vec2(0.17, 0.2), vec2(0.19, 0.0), vec2(0.27, 0.0), vec2(0.25, 0.25), vec2(0.21, 0.42), vec2(0.305, 1.035), vec2(0.25, 1.05), vec2(0.15, 0.455), vec2(-0.22, 0.44), vec2(-0.235, 0.24)];
        k.ex(&leg_f, 0.055, 0.012, x, INK); k.b(vec3(0.0, 0.014, -0.21), vec3(0.085, 0.028, 0.12), 0.008, INK); k.b(vec3(0.0, 0.014, 0.23), vec3(0.085, 0.028, 0.12), 0.008, INK);
        k.pipe(&[vec3(0.0, 0.43, -0.2), vec3(0.0, 0.66, -0.215), vec3(0.0, 0.67, 0.2)], 0.07, 0.02, 7, INK); k.b(vec3(0.0, 0.69, -0.035), vec3(0.075, 0.032, 0.35), 0.011, w.k(0.95)); if k.hi() { k.at(t(0.0, 0.322, 0.0), |k| k.at(rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.075, 0.012, 14, INK))) } }));
    for (i, z) in [-0.195, -0.095, 0.005, 0.105].into_iter().enumerate() { k.br(vec3([0.0, 0.006, -0.008, 0.003][i], 0.468 - [0.006, 0.0, 0.001, 0.004][i], z), vec3(1.8, 0.042, 0.09), 0.012, Quat::from_rotation_x([0.08, 0.0, 0.0, -0.05][i]), [w, w.k(1.05), W_CORAL, w.k(0.94)][i]) }
    for (i, y) in [0.585, 0.71, 0.84, 0.965].into_iter().enumerate() { k.br(vec3([0.004, -0.006, 0.0, 0.005][i], y, 0.185 + (y - 0.5) * 0.145 - 0.035), vec3(1.8, [0.1, 0.1, 0.115, 0.1][i], 0.036), 0.012, Quat::from_rotation_x(0.145), [w.k(0.96), w.k(1.03), w, w.k(1.05)][i]) }
    k.mir(|k| { for y in [0.585, 0.71, 0.84, 0.965] { k.bolt(vec3(0.78, y, 0.185 + (y - 0.5) * 0.145 - 0.054), vec3(0.0, 0.145, -1.0).normalize(), 0.013, BRASS) } for z in [-0.195, -0.095, 0.005, 0.105] { k.bolt(vec3(0.78, 0.488, z), Vec3::Y, 0.012, BRASS) } });
    k.at(t(0.0, 0.84, 0.185 + 0.34 * 0.145 - 0.0545) * rx(0.145), |k| { k.ex(&clipped(0.2, 0.07, 0.02), 0.006, 0.002, Mat4::IDENTITY, BRASS); if k.hi() { k.b(vec3(0.0, 0.01, -0.004), vec3(0.13, 0.008, 0.001), 0.0, INK); k.b(vec3(0.0, -0.01, -0.004), vec3(0.09, 0.006, 0.001), 0.0, INK) } });
}
