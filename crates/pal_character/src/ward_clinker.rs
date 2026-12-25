//! Clinker: a furnace out of the kiln town that got up and fights. Nobody is inside: fired brick laid round a real hollow with the fire in it, a square kiln for a head
//! with an iron stoke door, a second door on the chest and a crooked stack over the left shoulder. Every brick is one stiff piece; a whole course hangs on one place of the spine.
use super::{form::*, rig::*, sculpt::*, wear::*};
use pal_core::math::sdf::{si, su, torus};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::{J, JN};
use pal_core::*;
use std::f32::consts::{PI, TAU};

const BRICK: [Rgb; 5] = [[0x9A, 0x55, 0x3E], [0xAC, 0x64, 0x47], [0x89, 0x4B, 0x3A], [0x7B, 0x44, 0x37], [0xB5, 0x72, 0x53]];
const MEND: Rgb = [0xD2, 0xA0, 0x74]; // the one new brick
const PALE: Rgb = [0xD3, 0xA2, 0x82]; // rubbed edges and fresh breaks
const JOINT: Rgb = [0x7E, 0x62, 0x55];
const BLACK: Rgb = [0x3E, 0x35, 0x36]; // what the smoke leaves
const SOOT: Rgb = [0x4A, 0x43, 0x46];
const IRON: Rgb = [0x48, 0x46, 0x48];
const DARK: Rgb = [0x3C, 0x3B, 0x3F];
const BARE: Rgb = [0x8E, 0x8A, 0x86]; // iron that is handled: hinge pins and latch
const HIDE: Rgb = [0x70, 0x57, 0x48];
const EMBER: Rgb = [0xFF, 0x7A, 0x2E];
/// Everything that glows carries the second tint slot: `Instance.tint2` = 1 leaves it as it is, any other value breathes the fire without touching the brick.
const FIRE: u8 = 2;

// ---------- pieces laid in a curved space: a map takes (along, up, out) to the model ----------
type Map<'a> = dyn Fn(Vec3) -> Vec3 + 'a;
/// How one block looks: colour, rubbed edges 0..1, chance of a knocked-off corner, chamfer (m), unevenness (m), glow of its inner end.
/// `bed` > 0: laid in mortar that deep below the face, so it needs no side walls (16 triangles instead of 28).
#[derive(Clone, Copy)]
struct Look { c: Rgb, wear: f32, chip: f32, cham: f32, jit: f32, deep: u8, bed: f32, mat: Mat }
impl Look {
    fn fired(c: Rgb) -> Self { Look { c, wear: 0.55, chip: 0.16, cham: 0.0036, jit: 0.0010, deep: 0, bed: 0.010, mat: Mat::Concrete } }
    fn iron(c: Rgb) -> Self { Look { c, wear: 0.35, chip: 0.0, cham: 0.0026, jit: 0.0, deep: 0, bed: 0.0, mat: Mat::GunMetal } }
}
fn paint_v(v: &mut Vertex, c: Rgb, emis: u8) { v.col[..3].copy_from_slice(&c); v.emis = emis; if emis > 0 { v.flags |= FIRE } }
fn hue(v: &Vertex) -> Rgb { [v.col[0], v.col[1], v.col[2]] }
const RIM: [(f32, f32); 6] = [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0), (0.0, 1.0)];
const CORNER: [usize; 6] = [0, 0, 1, 2, 2, 3];
/// One block without its unseen back: 28 triangles, two columns wide so that it can follow a curve. `k` = metres per unit along and up.
fn block(map: &Map, lo: Vec3, hi: Vec3, k: Vec2, l: &Look, r: &mut Rng) -> MeshData {
    let j = l.jit; let cor: [Vec3; 4] = std::array::from_fn(|_| vec3(r.range(-j, j), r.range(-j, j), r.range(-j, j)));
    let mut cut = [l.cham; 4]; if r.chance(l.chip) { cut[r.below(4)] = r.range(0.009, 0.017) } if r.chance(l.chip * 0.4) { cut[r.below(4)] = r.range(0.007, 0.012) }
    // six points round the face: the corners and the two middles
    let at = |i: usize, ring: u8| -> Vec3 { let (x, y) = RIM[i]; let c = CORNER[i]; let mid = i == 1 || i == 4; let q = if mid { (cor[c] + cor[(c + 1) % 4]) * 0.5 } else { cor[c] }; let ch = if mid { l.cham } else { cut[c] }; let inset = if ring == 0 { ch } else { 0.0 };
        let (sx, sy) = (if mid { 0.0 } else if x < 0.5 { 1.0 } else { -1.0 }, if y < 0.5 { 1.0 } else { -1.0 }); let w = match ring { 0 => hi.z + q.z, 1 => if l.bed > 0.0 { hi.z - l.bed } else { hi.z + q.z - ch * 0.8 }, _ => lo.z };
        map(vec3(lerp(lo.x, hi.x, x) + (q.x + sx * inset) / k.x, lerp(lo.y, hi.y, y) + (q.y + sy * inset) / k.y, w)) };
    let p: [[Vec3; 6]; 3] = [0u8, 1, 2].map(|g| std::array::from_fn(|i| at(i, g))); let mut m = MeshData::new(); let (ou, ov) = (r.f() * 3.0, r.f() * 3.0); let side = mul_rgb(l.c, 0.80); let back = if l.deep > 0 { mix_rgb(mul_rgb(l.c, 0.5), EMBER, 0.55) } else { mul_rgb(l.c, 0.74) };
    let quad = |q: [Vec3; 4], uv: [Vec2; 4], c: [Rgb; 4], e: [u8; 4], m: &mut MeshData| { let o = m.verts.len() as u32; for i in 0..4 { let mut v = Vertex::new(q[i], Vec3::Y, (uv[i] + vec2(ou, ov)) * 2.5 / l.mat.info().tile_m); v.mat = l.mat as u8; paint_v(&mut v, c[i], e[i]); m.verts.push(v) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) };
    let uvf = |i: usize| { let (x, y) = RIM[i]; vec2(x * (hi.x - lo.x) * k.x, -y * (hi.y - lo.y) * k.y) }; let tone: [Rgb; 6] = std::array::from_fn(|_| mul_rgb(l.c, 1.0 + r.range(-0.07, 0.07)));
    for q in [[0usize, 1, 4, 5], [1, 2, 3, 4]] { quad(q.map(|i| p[0][i]), q.map(uvf), q.map(|i| tone[i]), [0; 4], &mut m) }
    let rub: [Rgb; 6] = std::array::from_fn(|i| { let big = i != 1 && i != 4 && cut[CORNER[i]] > l.cham + 1e-4; mix_rgb(l.c, if l.mat == Mat::GunMetal { [0x80, 0x7C, 0x7A] } else { PALE }, if big { 0.75 } else { l.wear * r.range(0.25, 1.0) }) });
    for i in 0..6 { let n = (i + 1) % 6; quad([p[1][i], p[1][n], p[0][n], p[0][i]], [i, n, n, i].map(uvf), if l.bed > 0.0 { [side, side, rub[n], rub[i]] } else { [rub[i], rub[n], rub[n], rub[i]] }, [0; 4], &mut m); if l.bed > 0.0 { continue }
        let d = vec2(0.0, 0.04); quad([p[2][i], p[2][n], p[1][n], p[1][i]], [uvf(i) + d, uvf(n) + d, uvf(n), uvf(i)], [back, back, side, side], [l.deep, l.deep, 0, 0], &mut m); }
    let c = (lo + hi) * 0.5; let out = map(vec3(c.x, c.y, hi.z + 0.01)) - map(vec3(c.x, c.y, hi.z)); let q = [0, 1, 2].map(|i| m.verts[i].p()); if (q[1] - q[0]).cross(q[2] - q[0]).dot(out) < 0.0 { turn(&mut m) }
    m.smooth_normals(26.0)
}
/// The same brick for the far models: a plain face a finger's breadth behind the real one, hidden by it up close. Bricks and joints stay out of the far models, this skin stays in.
fn far(map: &Map, lo: Vec3, hi: Vec3, cols: usize, c: Rgb) -> MeshData { let us: Vec<f32> = (0..=cols).map(|i| lerp(lo.x, hi.x, i as f32 / cols as f32)).collect(); let w = hi.z - 0.0125; let c = mix_rgb(c, JOINT, 0.10); panel(map, &us, &[lo.y, hi.y], w, w, Mat::Concrete, &|_, _| true, &|_| (c, 0)) }
/// The fire behind one opening: a dark sill at its lower edge `w.0`, a low bed of coals that lies far in at `w.1`, then a black back wall. `k` = metres per unit along.
fn hearth(map: &Map, u: (f32, f32), y: (f32, f32), w: (f32, f32), k: f32, n: usize, r: &mut Rng) -> MeshData {
    let (nu, nv) = (n, 7usize); let h = y.1 - y.0; let sd = r.range(0.0, 40.0); let lump = |x: f32, t: f32| noise3(vec3(x * k * 44.0 + sd, t * 4.0, 3.0), 17); let mut m = MeshData::new();
    // t: along the profile; height above the sill, way in, heat
    let prof = [(0.0f32, 0.0f32, 0.0f32), (0.03, 0.45, 0.16), (0.10, 0.78, 0.62), (0.22, 0.95, 1.0), (0.34, 1.0, 0.86), (0.52, 1.0, 0.55), (0.74, 1.0, 0.26), (1.04, 1.0, 0.05)];
    for (j, (a, b, heat)) in prof.iter().enumerate() { let t = j as f32 / nv as f32; for i in 0..=nu { let e = i as f32 / nu as f32; let x = lerp(u.0, u.1, e); let g = lump(x, t); let side = smoothstep(0.0, 0.22, e) * smoothstep(1.0, 0.78, e); let q = vec3(x, y.0 - 0.004 + h * a + if j > 0 && j < 5 { 0.009 * g } else { 0.0 }, lerp(w.0, w.1, *b) + if j > 0 && j < 4 { 0.006 * g } else { 0.0 }); let hot = heat * (0.45 + 0.55 * side) * (0.72 + 0.28 * smoothstep(0.35, -0.35, g)); let c = mix_rgb([0x1E, 0x13, 0x10], mix_rgb(EMBER, [0xFF, 0xA0, 0x4C], 0.5 * smoothstep(0.75, 1.0, hot)), smoothstep(0.0, 0.7, hot)); let mut v = Vertex::new(map(q), Vec3::Y, vec2(x * k, t * 0.1) * 6.0); v.mat = Mat::Cinder as u8; paint_v(&mut v, c, (1.0 + 215.0 * hot.powf(1.6)) as u8); m.verts.push(v); } }
    for j in 0..nv { for i in 0..nu { let a = (j * (nu + 1) + i) as u32; let b = a + nu as u32 + 1; m.idx.extend([a, a + 1, b + 1, a, b + 1, b]); } }
    let c = vec3((u.0 + u.1) * 0.5, y.1, w.1); let out = map(c + Vec3::Z * 0.01) - map(c); let l = m.idx.len(); let q = [l - 3, l - 2, l - 1].map(|i| m.verts[m.idx[i] as usize].p()); if (q[1] - q[0]).cross(q[2] - q[0]).dot(out) < 0.0 { turn(&mut m) } let ends = [(u.0, 0), (u.1, nu)].map(|(x, i)| (x, (0..=nv).filter_map(|j| m.verts.get(j * (nu + 1) + i).map(|v| v.p())).collect::<Vec<Vec3>>())); let mut m = m.smooth_normals(50.0);
    for (x, edge) in ends { let mid = map(vec3((u.0 + u.1) * 0.5, y.0 + h * 0.5, w.1 * 0.5)); let mut f = MeshData::new(); let top = map(vec3(x, y.1, w.0)); let nr = (mid - top).normalize_or(Vec3::Y);
        for e in edge.windows(2) { let o = f.verts.len() as u32; for p in [top, e[0], e[1]] { let mut v = Vertex::new(p, nr, vec2(p.x + p.z, p.y) * 6.0); v.mat = Mat::Cinder as u8; let low = smoothstep(y.0 + h * 0.5, y.0, p.y); paint_v(&mut v, mix_rgb([0x1C, 0x11, 0x0E], [0x9A, 0x40, 0x1C], low), (1.0 + 70.0 * low * low) as u8); f.verts.push(v) } if (e[0] - top).cross(e[1] - top).dot(nr) < 0.0 { f.idx.extend([o, o + 2, o + 1]) } else { f.idx.extend([o, o + 1, o + 2]) } }
        m.append(&f); }
    for i in 0..n / 2 { let e = (i as f32 + r.range(0.2, 0.8)) / (n / 2) as f32; let b = r.range(0.50, 0.90); let z = r.range(0.0075, 0.0125); let q = map(vec3(lerp(u.0, u.1, lerp(0.10, 0.90, e)), y.0 + h * lerp(0.05, 0.20, (b - 0.5) * 2.5) + z * 0.4, lerp(w.0, w.1, b))); let lit = r.range(0.6, 1.0);
        m.append(&lathe(&[vec2(0.0, -z * 0.8), vec2(z, -z * 0.25), vec2(z * 0.85, z * 0.45), vec2(0.0, z * 0.75)], 4).ry(r.f() * 3.0).rz(r.range(-0.5, 0.5)).at(q).map(|v| { v.mat = Mat::Cinder as u8; let t = smoothstep(0.55, -0.45, (v.p().y - q.y) / z) * lit; paint_v(v, mix_rgb([0x48, 0x2C, 0x24], [0xFF, 0x90, 0x3E], t), (6.0 + 220.0 * t * t) as u8) })); } m
}
fn turn(m: &mut MeshData) { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } }
/// Sheet in a curved space with cells left out; the edges of every opening get walls down to `w0`.
#[allow(clippy::too_many_arguments)]
fn panel(map: &Map, us: &[f32], vs: &[f32], w1: f32, w0: f32, mat: Mat, keep: &dyn Fn(usize, usize) -> bool, tint: &dyn Fn(Vec3) -> (Rgb, u8)) -> MeshData {
    let mut m = MeshData::new(); let (nu, nv) = (us.len() - 1, vs.len() - 1); let k = |i: i32, j: i32| i >= 0 && j >= 0 && (i as usize) < nu && (j as usize) < nv && keep(i as usize, j as usize);
    let mut quad = |q: [Vec3; 4]| { let p = q.map(map); let o = m.verts.len() as u32; for i in 0..4 { let uv = vec2(p[i].x + p[i].z, -p[i].y) * 2.5 / mat.info().tile_m; let mut v = Vertex::new(p[i], Vec3::Y, uv); v.mat = mat as u8; let (c, e) = tint(q[i]); paint_v(&mut v, c, e); m.verts.push(v) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) };
    for j in 0..nv { for i in 0..nu { if !keep(i, j) { continue } let (a, b, c, d) = (us[i], us[i + 1], vs[j], vs[j + 1]); let (x, y) = (i as i32, j as i32); quad([vec3(a, c, w1), vec3(b, c, w1), vec3(b, d, w1), vec3(a, d, w1)]); if w0 >= w1 { continue }
        if !k(x - 1, y) { quad([vec3(a, c, w0), vec3(a, c, w1), vec3(a, d, w1), vec3(a, d, w0)]) } if !k(x + 1, y) { quad([vec3(b, c, w1), vec3(b, c, w0), vec3(b, d, w0), vec3(b, d, w1)]) }
        if !k(x, y - 1) { quad([vec3(a, c, w0), vec3(b, c, w0), vec3(b, c, w1), vec3(a, c, w1)]) } if !k(x, y + 1) { quad([vec3(a, d, w1), vec3(b, d, w1), vec3(b, d, w0), vec3(a, d, w0)]) } } }
    if m.idx.is_empty() { return m } let c = vec3((us[0] + us[nu]) * 0.5, (vs[0] + vs[nv]) * 0.5, w1); let e = 1e-3; let (o, x, y, z) = (map(c), map(c + Vec3::X * e), map(c + Vec3::Y * e), map(c + Vec3::Z * e)); if (x - o).cross(y - o).dot(z - o) < 0.0 { turn(&mut m) }
    m.smooth_normals(32.0)
}
/// Surface through rows of (up, out) over `n` steps along u0..u1. `out` tells which way is outside of the first strip.
#[allow(clippy::too_many_arguments)]
fn sweep(map: &Map, u0: f32, u1: f32, n: usize, prof: &[Vec2], angle: f32, mat: Mat, out: &dyn Fn(Vec3) -> Vec3, tint: &dyn Fn(Vec3) -> (Rgb, u8)) -> MeshData {
    let w = prof.len(); let mut m = MeshData::new(); for i in 0..=n { let u = lerp(u0, u1, i as f32 / n as f32); let mut len = 0.0; for (j, q) in prof.iter().enumerate() { let at = vec3(u, q.x, q.y); let p = map(at); if j > 0 { len += p.distance(m.verts[m.verts.len() - 1].p()) } let mut v = Vertex::new(p, Vec3::Y, vec2(i as f32 / n as f32 * (u1 - u0) * 0.12, len) * 2.0 / mat.info().tile_m); v.mat = mat as u8; let (c, e) = tint(at); paint_v(&mut v, c, e); m.verts.push(v) } }
    for i in 0..n { for j in 0..w - 1 { let a = (i * w + j) as u32; let b = a + w as u32; m.idx.extend([a, b, a + 1, a + 1, b, b + 1]) } }
    let mut s = 0.0; for t in m.idx.chunks(3) { let q = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); s += (q[1] - q[0]).cross(q[2] - q[0]).dot(out((q[0] + q[1] + q[2]) / 3.0)) } if s < 0.0 { turn(&mut m) }
    m.smooth_normals(angle)
}
/// Iron ring of flat section between y.0..y.1 and w.0..w.1.
fn hoop(map: &Map, n: usize, y: (f32, f32), w: (f32, f32), c: Rgb, out: &dyn Fn(Vec3) -> Vec3) -> MeshData { let b = 0.0028; let e = mix_rgb(c, [0x80, 0x7C, 0x7A], 0.30); sweep(map, 0.0, TAU, n, &[vec2(y.0, w.0), vec2(y.0, w.1 - b), vec2(y.0 + b, w.1), vec2(y.1 - b, w.1), vec2(y.1, w.1 - b), vec2(y.1, w.0)], 28.0, Mat::GunMetal, out, &|q| (if q.z >= w.1 - 1e-5 { mul_rgb(c, 1.0 + 0.10 * noise3(vec3(q.x * 2.1, q.y * 9.0, 0.0), 5)) } else { e }, 0)) }
fn from_axis(p: Vec3) -> Vec3 { vec3(p.x, 0.0, p.z) }
fn rivet_at(p: Vec3, n: Vec3, r: f32, c: Rgb) -> MeshData { dye(lathe(&[vec2(r, -0.001), vec2(r * 0.80, r * 0.50), vec2(0.0, r * 0.72)], 5), Mat::GunMetal, c).rot(face(n, Vec3::Y)).at(p) }
/// Cast iron: uneven tone and a brown bloom in patches.
fn forged(m: MeshData, seed: u32) -> MeshData { m.map(|v| { if v.emis > 0 || v.mat != Mat::GunMetal as u8 { return } let p = v.p(); let g = fbm3(p * 16.0, 2, seed); let c = mul_rgb(hue(v), 1.0 + 0.22 * g); let rust = smoothstep(0.10, 0.45, fbm3(p * 11.0 + 7.0, 2, seed + 3)) * 0.35; let soot = if p.z < -0.08 { 0.65 * bump(p.x, 0.12) * (smoothstep(1.24, 1.34, p.y) * smoothstep(1.43, 1.38, p.y)).max(smoothstep(1.66, 1.72, p.y)) } else if p.z > 0.08 && p.x < -0.15 { 0.6 * smoothstep(1.50, 1.58, p.y) } else { 0.0 }; v.col[..3].copy_from_slice(&mix_rgb(mix_rgb(c, [0x6A, 0x4C, 0x40], rust), BLACK, soot)) }) }
// ---------- walls ----------
/// A hollow brick shaft: rounded box in every section. y -> half width, front, back, roundness (2 = round, 5 = nearly square).
pub struct Drum { p: Prof<4> }
impl Drum {
    pub fn body() -> Self { Drum { p: Prof::new(&[(0.50, [0.226, 0.168, 0.186, 2.4]), (0.80, [0.200, 0.152, 0.164, 2.5]), (0.98, [0.176, 0.138, 0.134, 2.6]), (1.05, [0.176, 0.140, 0.130, 2.7]), (1.14, [0.192, 0.151, 0.138, 2.8]), (1.24, [0.216, 0.164, 0.151, 2.9]), (1.34, [0.236, 0.169, 0.159, 3.0]), (1.40, [0.232, 0.158, 0.154, 2.8]), (1.46, [0.196, 0.127, 0.132, 2.5]), (1.50, [0.155, 0.112, 0.117, 2.3])]) } }
    /// Angle 0 = front, + towards the right, pi = back.
    pub fn at(&self, th: f32, y: f32, w: f32) -> Vec3 { let [a, f, b, n] = self.p.at(y); let (s, c) = th.sin_cos(); let d = if c > 0.0 { f } else { b }; let (u, v) = ((s.abs() / a).max(1e-5), (c.abs() / d).max(1e-5)); let r = (u.powf(n) + v.powf(n)).powf(-1.0 / n);
        let g = vec2(s.signum() * (u * r).powf(n - 1.0) / a, -c.signum() * (v * r).powf(n - 1.0) / d).normalize_or(Vec2::X); vec3(s * r + g.x * w, y, -c * r + g.y * w) }
    /// Length along the wall for every degree.
    fn walk(&self, y: f32, w: f32) -> Vec<f32> { let mut o = vec![0.0]; let mut l = 0.0; let mut a = self.at(0.0, y, w); for i in 1..=360 { let b = self.at((i as f32).to_radians(), y, w); l += a.distance(b); o.push(l); a = b } o }
}
fn angle_at(t: &[f32], s: f32) -> f32 { let l = t[t.len() - 1]; let turns = (s / l).floor(); let s = s - turns * l; let i = t.partition_point(|x| *x <= s).clamp(1, t.len() - 1); let u = (s - t[i - 1]) / (t[i] - t[i - 1]).max(1e-6); ((i - 1) as f32 + u).to_radians() + turns * TAU }
fn norm_deg(a: f32) -> f32 { (a + 180.0).rem_euclid(360.0) - 180.0 }
/// How a wall is laid. `gaps`: bricks that fell out (course, degrees). `cuts`: what is not brick (y from, y to, degrees from, to). `smoke`: places soot rises from.
struct Wall<'a> { y0: f32, pitch: f32, rows: usize, len: f32, face: f32, gaps: &'a [(usize, f32)], cuts: &'a [(f32, f32, f32, f32)], smoke: &'a [Vec3], mend: Option<(usize, f32)>, skip: &'a dyn Fn(Vec3) -> bool }
/// Courses from the bottom up: (height of the middle, bricks, bed joint, skin for the far models).
fn lay(d: &Drum, s: &Wall, r: &mut Rng) -> Vec<(f32, MeshData, MeshData, MeshData)> {
    let holes: Vec<Vec3> = s.gaps.iter().map(|(j, a)| d.at(a.to_radians(), s.y0 + s.pitch * (*j as f32 + 0.5), s.face)).collect();
    let sooty = |p: Vec3| -> f32 { let mut o = 0.0f32; for h in holes.iter().chain(s.smoke) { let up = p.y - h.y; if up < -0.02 { continue } let q = vec2(p.x - h.x, p.z - h.z).length(); o = o.max(bump(q, 0.042 + 0.10 * up.max(0.0)) * smoothstep(0.17, 0.015, up)) } o };
    let map = |q: Vec3| d.at(q.x, q.y, q.z); let mut out = vec![];
    for j in 0..s.rows {
        let y = s.y0 + s.pitch * j as f32; let (y0, y1) = (y + 0.0034, y + s.pitch - 0.0034); let ym = y + s.pitch * 0.5; let t = d.walk(ym, s.face); let len = t[360]; let n = ((len / s.len).round() as usize).max(3); let first = (j % 2) as f32 * 0.5 * len / n as f32; let mut ends = vec![first]; for i in 0..n { ends.push(first + len * (i + 1) as f32 / n as f32 + if i + 1 < n { r.range(-0.025, 0.025) * s.len } else { 0.0 }) }
        let mut ring = MeshData::new(); let mut skin = MeshData::new(); let mut us = vec![]; let mut open = vec![];
        for i in 0..n {
            let (a, b) = (angle_at(&t, ends[i]), angle_at(&t, ends[i + 1])); let mid = ((a + b) * 0.5).to_degrees(); us.extend([a, (a + b) * 0.5]);
            let gone = s.gaps.iter().any(|(g, x)| *g == j && norm_deg(x - a.to_degrees()) >= 0.0 && norm_deg(x - b.to_degrees()) < 0.0); open.extend([gone, gone]); if gone { continue }
            let c = d.at((a + b) * 0.5, ym, s.face); if (s.skip)(c) { continue }
            let ku = (ends[i + 1] - ends[i]) / (b - a); let gap = 0.0036 / ku; let (mut a, mut b) = (a + gap, b - gap);
            for (lo, hi, x0, x1) in s.cuts { if ym < *lo || ym > *hi { continue } let m = (x0 + x1) * 0.5; let off = mid - m - norm_deg(mid - m); let (x0, x1) = ((x0 + off).to_radians(), (x1 + off).to_radians()); if b <= x0 || a >= x1 { continue } if a < x0 && b > x1 { b = x0 } else if a >= x0 && b <= x1 { b = a } else if a < x0 { b = x0 } else { a = x1 } }
            if (b - a) * ku < 0.015 { continue }
            let by = holes.iter().any(|h| h.distance(c) < 0.105) || s.cuts.iter().any(|(lo, hi, x0, x1)| ym > *lo && ym < *hi && norm_deg(mid - (x0 + x1) * 0.5).abs() < (x1 - x0) * 0.5 + 24.0); let loose = holes.iter().any(|h| h.distance(c) < 0.075) && r.chance(0.22); let mut l = Look::fired(BRICK[r.weighted(&[1.0, 1.0, 1.0, 0.7, 0.7])]); if s.mend.is_some_and(|(g, x)| g == j && norm_deg(mid - x).abs() < 0.5 * (ends[i + 1] - ends[i]) / ku * 57.3) { l.c = MEND; l.chip = 0.0; l.wear = 0.2 } if by { l.bed = 0.0 } if holes.iter().any(|h| h.distance(c) < 0.105) || (by && s.cuts.iter().any(|q| q.2 < 0.0 && ym > q.0 && ym < q.1 && c.z < 0.0)) { l.deep = 20 } if loose { l.jit = 0.0030; l.chip = 0.7 }
            let w1 = s.face + r.range(-0.0016, 0.0022) + if loose { r.range(0.004, 0.009) } else { 0.0 }; let tilt = if loose { r.range(-0.10, 0.10) } else { r.range(-0.006, 0.006) }; let um = (a + b) * 0.5; let tm = |q: Vec3| map(vec3(q.x, q.y + (q.x - um) * ku * tilt, q.z));
            ring.append(&block(&tm, vec3(a, y0, -0.016), vec3(b, y1, w1), vec2(ku, 1.0), &l, r)); skin.append(&far(&map, vec3(a - gap, y - 0.004, 0.0), vec3(b + gap, y + s.pitch + 0.004, s.face), 1, l.c));
        }
        // the bed joint behind the faces; neighbours overlap by 16 mm so that a bend never opens the wall
        us.push(us[0] + TAU); let w = s.face - 0.0058 + 0.0008 * (j % 2) as f32; let us2 = us.clone(); let cut = |i: usize| { let m = ((us2[i] + us2[i + 1]) * 0.5).to_degrees(); s.cuts.iter().any(|(lo, hi, a, b)| ym > *lo && ym < *hi && norm_deg(m - (a + b) * 0.5).abs() < (b - a) * 0.5 - if *a > 0.0 { 6.0 } else { 1.0 }) };
        let bed = panel(&map, &us, &[y - 0.008, y + s.pitch + 0.008], w, w, Mat::Concrete, &|i, _| !open[i] && !cut(i), &|q| (mul_rgb(JOINT, 0.95 + 0.12 * noise3(vec3(q.x * 6.0, q.y * 30.0, 0.0), 8)), 0));
        let smoke = |m: MeshData, k: f32| m.map(|v| { if v.emis > 0 { return } let c = mix_rgb(hue(v), BLACK, (sooty(v.p()) * k).max(0.85 * smoothstep(0.125, 0.095, ax(v.p()).distance(SH)))); v.col[..3].copy_from_slice(&c) }); out.push((ym, smoke(ring, 0.78), smoke(bed, 0.7), smoke(skin, 0.7)));
    }
    out
}
/// Weights that depend on the height alone: a whole course turns as one ring and never tears sideways.
fn spine(kit: &mut Kit, m: MeshData, y: f32, imp: f32, last: u8) { kit.stiff(m, vec3(0.0, y, 0.0), Mask::Torso, imp, last) }
fn wed(p: &[(J, f32)]) -> [f32; JN] { let mut w = [0.0; JN]; for (j, k) in p { w[*j as usize] += *k } w }

const Y0: f32 = 1.046; // first course of the body
const PITCH: f32 = 0.0505;
const DOOR: (f32, f32) = (1.142, 1.360);
fn torso(k: &mut Kit, d: &Drum, r: &mut Rng) {
    let s = Wall { y0: Y0, pitch: PITCH, rows: 8, len: 0.088, face: 0.031, gaps: &[(2, 164.0), (3, 177.0)], cuts: &[(DOOR.0 - 0.01, DOOR.1 + 0.005, -39.0, 39.0), (1.245, 1.345, 125.0, 154.0)], smoke: &[vec3(-0.045, 1.33, -0.20), vec3(0.045, 1.33, -0.20)], mend: Some((3, 98.0)), skip: &|c| ax(c).distance(SH) < 0.082 };
    for (y, b, m, f) in lay(d, &s, r) { spine(k, b, y, 1.0, 0); spine(k, m, y, 1.0, 0); spine(k, f, y, 1.9, 3) }
    // the inside of the wall, seen through an opening: no daylight through him
    let us: Vec<f32> = [-39.0f32, 0.0, 39.0, 72.0, 105.0, 130.0, 166.0, 202.0, 232.0, 262.0, 291.0, 321.0].iter().map(|a| a.to_radians()).collect(); let mut m = panel(&|q: Vec3| d.at(q.x, q.y, q.z), &us, &[1.05, 1.138, 1.252, 1.364, 1.44], -0.010, -0.010, Mat::Cinder, &|i, j| !(i < 2 && (j == 1 || j == 2) || (i == 5 || i == 6) && j == 1), &|_| ([0x22, 0x18, 0x15], 0)); turn(&mut m); k.custom(m.smooth_normals(80.0), false, |p| weigh(vec3(0.0, p.y, 0.0), Mask::Torso), 0.3, 0);
    // one hearth behind the hole in the back, one behind the door
    let map = |q: Vec3| d.at(q.x, q.y, 0.0) * vec3(1.0 + q.z / 0.17, 1.0, 1.0 + q.z / 0.17); let f = hearth(&map, (2.20, 3.50), (1.142, 1.256), (0.004, -0.072), 0.17, 10, r); spine(k, f, 1.20, 12.0, 1); let map = |q: Vec3| d.at(q.x, q.y, q.z); let f = hearth(&map, (-0.74, 0.74), (DOOR.0 + 0.004, DOOR.1 - 0.004), (0.004, -0.085), 0.17, 10, r); spine(k, f, 1.25, 12.0, 1);
    // the stamped block between the shoulder blades: a brick laid with its hollow outwards
    let (a, b) = (126.5f32.to_radians(), 152.5f32.to_radians()); let (y0, y1) = (1.2515, 1.3445); let ku = d.at(a, 1.30, 0.03).distance(d.at(b, 1.30, 0.03)) / (b - a); let map = |q: Vec3| d.at(q.x, q.y, q.z); let l = Look { chip: 0.0, wear: 0.5, bed: 0.0, ..Look::fired(BRICK[4]) }; let e = 0.013;
    let mut m = block(&map, vec3(a, y0, -0.016), vec3(b, y1, 0.031), vec2(ku, 1.0), &Look { c: mul_rgb(BRICK[1], 0.92), ..l }, r); for (p, q) in [(vec3(a, y0, 0.020), vec3(b, y0 + e, 0.0385)), (vec3(a, y1 - e, 0.020), vec3(b, y1, 0.0385)), (vec3(a, y0 + e, 0.020), vec3(a + e / ku, y1 - e, 0.0385)), (vec3(b - e / ku, y0 + e, 0.020), vec3(b, y1 - e, 0.0385))] { m.append(&block(&map, p, q, vec2(ku, 1.0), &Look { jit: 0.0004, cham: 0.0028, ..l }, r)); }
    spine(k, m, 1.30, 1.0, 2); let c = d.at((a + b) * 0.5, 1.297, 0.0315); let n = d.at((a + b) * 0.5, 1.297, 0.05) - c; spine(k, mark(0.054, [0xE3, 0xB9, 0x97]).rot(facez(vec3(n.x, 0.0, n.z), Vec3::Y)).at(c), 1.30, 0.3, 0);
    // tie plates: the round iron washers that hold old walls together
    for (a, y) in [(127.0f32, 1.172f32), (260.0, 1.222), (98.0, 1.300)] { let a = a.to_radians(); let p = d.at(a, y, 0.034); let n = (d.at(a, y, 0.06) - p).normalize_or(Vec3::Z); let m = dye(lathe(&[vec2(0.031, -0.004), vec2(0.031, 0.004), vec2(0.026, 0.008), vec2(0.013, 0.010), vec2(0.012, 0.018), vec2(0.0, 0.019)], 8), Mat::GunMetal, DARK).rot(face(n, Vec3::Y)).at(p); spine(k, forged(m, 4), y, 0.6, 1) }
}

/// An iron stoke door in the plane given by `map` (metres across, up, out): leaf with slits, strap hinges on his left, a latch on his right.
/// `slits` lie between `s.0` and `s.1` of the height. The fire shows through them and round the edge.
fn leaf(map: &Map, hw: f32, y: (f32, f32), slits: &[(f32, f32)], s: (f32, f32), straps: [f32; 2], grip: f32, r: &mut Rng) -> MeshData {
    let f = |v: f32| lerp(y.0, y.1, v); let mut us = vec![-hw]; for (a, b) in slits { us.extend([*a, *b]) } us.push(hw); let vs = [y.0, f(s.0), f((s.0 + s.1) * 0.5), f(s.1), y.1]; let n = Vec2::ONE;
    let mut m = panel(map, &us, &vs, 0.014, -0.004, Mat::GunMetal, &|i, j| !(i % 2 == 1 && (j == 1 || j == 2)), &|q| if q.z < 0.0 { (mix_rgb(DARK, EMBER, 0.7), 26) } else { (IRON, 0) }); let lip = Look { cham: 0.0016, ..Look::iron(DARK) }; let o = 0.0006; // everything laid on stands a little proud of the leaf: faces in one place would flicker
    for (a, b) in slits { for (p, q) in [((a - 0.0065, s.0 - 0.03), (*a + o, s.1 + 0.03)), ((*b - o, s.0 - 0.03), (b + 0.0065, s.1 + 0.03))] { m.append(&block(map, vec3(p.0, f(p.1), 0.008), vec3(q.0, f(q.1), 0.0195), n, &lip, r)); } }
    let edge = Look { cham: 0.0024, ..Look::iron(DARK) }; let e = 0.010; for (p, q) in [((-hw - o, y.0 - o), (hw + o, y.0 + e)), ((-hw - o, y.1 - e), (hw + o, y.1 + o)), ((-hw - o, y.0 + e), (-hw + e, y.1 - e)), ((hw - e, y.0 + e), (hw + o, y.1 - e))] { m.append(&block(map, vec3(p.0, p.1, -0.004), vec3(q.0, q.1, 0.0200), n, &edge, r)); }
    let nrm = |x: f32, y: f32| (map(vec3(x, y, 0.03)) - map(vec3(x, y, 0.0))).normalize_or(Vec3::NEG_Z); let w = (y.1 - y.0) * 0.045 + 0.003;
    for v in straps { m.append(&block(map, vec3(-hw - 0.012, f(v) - w, 0.012), vec3(hw * 0.62, f(v) + w, 0.0215), n, &Look::iron(mul_rgb(IRON, 0.86)), r)); for x in [-0.70f32, -0.05, 0.50] { m.append(&rivet_at(map(vec3(hw * x, f(v), 0.0215)), nrm(hw * x, f(v)), w * 0.50, DARK)); } let p = map(vec3(-hw - 0.014, f(v), 0.016)); let h = w * 3.4; m.append(&dye(cylinder(w * 1.02, w * 1.02, h, 8, 0.002).at(p - Vec3::Y * h * 0.5), Mat::GunMetal, BARE)); }
    // latch: a bar on a pivot, dropped into its keeper, with a wrapped handle
    let c = map(vec3(hw * 0.86, f(grip), 0.018)); let nn = nrm(hw * 0.86, f(grip)); let q = facez(nn, vec3(0.26, 1.0, 0.0)); let l = (y.1 - y.0) * 0.50; m.append(&dye(cylinder(l * 0.125, l * 0.11, 0.012, 10, 0.002).rx(PI * 0.5), Mat::GunMetal, DARK).rot(q).at(c)); let o = c + nn * 0.010 - Vec3::Y * l * 0.15; let bar = |p: Vec3| o + q * p; m.append(&block(&bar, vec3(-l * 0.058, -l * 0.5, 0.0), vec3(l * 0.058, l * 0.5, 0.010), n, &Look::iron(BARE), r)); m.append(&dye(cylinder(l * 0.090, l * 0.076, l * 0.42, 8, 0.003), Mat::Leather, SOOT).at(vec3(0.0, -l * 0.86, 0.016)).rot(q).at(c + nn * 0.008)); m
}
fn chest_door(k: &mut Kit, r: &mut Rng) {
    let (y0, y1) = DOOR; let map = |q: Vec3| { let t = ((q.y - y0) / (y1 - y0)).clamp(-0.2, 1.2); vec3(q.x, q.y, -(lerp(0.160, 0.172, t) + 0.026 - 0.95 * q.x * q.x) - q.z) }; let mut m = leaf(&map, 0.096, (y0 + 0.013, y1 - 0.013), &[(-0.044, -0.022), (0.022, 0.044)], (0.23, 0.77), [0.115, 0.885], 0.50, r); let fr = Look { cham: 0.0040, ..Look::iron(DARK) };
    for s in [-1.0f32, 1.0] { let (a, b) = if s < 0.0 { (-0.127, -0.104) } else { (0.104, 0.127) }; m.append(&block(&map, vec3(a, y0 - 0.010, -0.034), vec3(b, y1 + 0.010, 0.019), Vec2::ONE, &fr, r)); for v in [0.02f32, 0.34, 0.66, 0.98] { let p = map(vec3((a + b) * 0.5, lerp(y0, y1, v), 0.019)); m.append(&rivet_at(p, vec3(-1.9 * a, 0.0, -1.0).normalize(), 0.0062, IRON)); } }
    for (a, b) in [(y0 - 0.010, y0 + 0.007), (y1 - 0.007, y1 + 0.012)] { m.append(&block(&map, vec3(-0.104, a, -0.034), vec3(0.104, b, 0.018), Vec2::ONE, &fr, r)); } spine(k, forged(m, 11), 1.262, 2.4, 3);
}

/// The stack over the left shoulder: brick courses that lost their plumb line, two iron bands, a clay pot with the glow in it.
/// It climbs close to the spine as far as the shoulder blades and swings out above them: nowhere else is it clear of his own elbow in a sprint, and of his head.
/// Every course: height, out to his left, back, turned (rad). Moved by hand it soon stands in the way of one of them.
const STACK: [(f32, f32, f32, f32); 12] = [(1.2385, 0.078, 0.197, 0.00), (1.2855, 0.075, 0.203, 0.00), (1.3325, 0.069, 0.210, 0.01), (1.3795, 0.060, 0.220, 0.03), (1.4265, 0.059, 0.234, 0.05), (1.4735, 0.072, 0.253, 0.05), (1.5205, 0.108, 0.276, 0.02), (1.5675, 0.157, 0.276, -0.05), (1.6145, 0.196, 0.254, -0.03), (1.6615, 0.231, 0.232, 0.03), (1.7085, 0.257, 0.203, 0.06), (1.8000, 0.283, 0.181, 0.09)];
fn stack_at(y: f32) -> (Vec3, f32) { let i = STACK.iter().rposition(|q| q.0 <= y).unwrap_or(0).min(STACK.len() - 2); let (a, b) = (STACK[i], STACK[i + 1]); let u = ((y - a.0) / (b.0 - a.0)).clamp(-0.6, 1.0); (vec3(-lerp(a.1, b.1, u), y, lerp(a.2, b.2, u)), lerp(a.3, b.3, u.max(0.0))) }
fn stack_path(y: f32) -> Vec3 { stack_at(y).0 }
/// Place and lean of the stack at one height.
fn stack_frame(y: f32, yaw: f32) -> (Vec3, Quat) { let up = (stack_path(y + 0.03) - stack_path(y - 0.03)).normalize_or(Vec3::Y); let (c, turn) = stack_at(y); (c, Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(yaw + turn)) }
/// The loose upper courses give way when he turns or lifts his head: from the fourth on each goes a little further with the neck. `y` = height in the stack.
fn stack_hold(y: f32) -> SkinAttr { let w = 0.70 * ((y - STACK[3].0) / (STACK[9].0 - STACK[3].0)).clamp(0.0, 1.0); pack(&wed(&[(J::Chest, 1.0 - w), (J::Neck, w)])) }
/// One stiff piece of the stack.
fn loose(mut m: MeshData, y: f32) -> MeshData { m.skin = vec![stack_hold(y); m.verts.len()]; m }
fn chimney(k: &mut Kit, r: &mut Rng) {
    const T: f32 = 0.040; let mut m = MeshData::new(); let mut skin = MeshData::new(); let mut y = 1.215; let step = 0.047; let n = 10; let frame = stack_frame;
    let half = |i: usize| -> (f32, f32) { let g = [-0.010, -0.004, 0.0, 0.0, 0.0, -0.002, -0.005, -0.008, -0.007, -0.004][i.min(9)]; (0.059 + g, 0.054 + g) };
    for i in 0..n { let (c, q) = frame(y + step * 0.5, r.range(-0.05, 0.05) * 0.4 + if i == 5 { 0.03 } else { 0.0 }); let c = c + q * vec3(r.range(-0.0015, 0.0015), 0.0, r.range(-0.0015, 0.0015)); let (hx, hz) = half(i); let mir = if i % 2 == 0 { 1.0 } else { -1.0 }; let mid = y + step * 0.5;
        for s in 0..4 { let (hu, hw) = if s % 2 == 0 { (hx, hz) } else { (hz, hx) }; let rot = Quat::from_rotation_y(s as f32 * PI * 0.5); let map = |p: Vec3| c + q * (rot * vec3(p.x * mir, p.y, p.z));
            let l = Look { bed: 0.0, chip: 0.22, ..Look::fired(mul_rgb(BRICK[r.below(5)], lerp(1.0, 0.74, smoothstep(5.0, 9.0, i as f32) * r.range(0.4, 1.0)))) }; m.append(&loose(block(&map, vec3(-hu, -step * 0.5 + 0.003, hw - T), vec3(hu - T - 0.005, step * 0.5 - 0.003, hw + r.range(-0.001, 0.002)), Vec2::ONE, &l, r), mid)); skin.append(&loose(far(&map, vec3(-hu + 0.012, -step * 0.5 - 0.002, 0.0), vec3(hu - 0.012, step * 0.5 + 0.002, hw), 1, l.c), mid)); }
        y += step; }
    // mortar inside the stack
    { let (lo, hi) = (1.215f32, y); let rows = ((hi - lo) / step).round() as usize; let map = |p: Vec3| { let (c, q) = frame(p.y, 0.0); let a = (p.x + 0.5) * PI * 0.5; let k = std::f32::consts::SQRT_2; let i = ((p.y - 1.215) / step + 0.5) as usize; let (hx, hz) = (half(i.min(n - 1)).0.min(half(i.saturating_sub(1).min(n - 1)).0), half(i.min(n - 1)).1.min(half(i.saturating_sub(1).min(n - 1)).1)); c + q * vec3(a.sin() * k * (hx - 0.0085), 0.0, -a.cos() * k * (hz - 0.0085)) }; let prof: Vec<Vec2> = (0..=rows).map(|j| vec2(lerp(lo, hi, j as f32 / rows as f32), 0.0)).collect(); let mut core = sweep(&map, 0.0, 4.0, 4, &prof, 30.0, Mat::Concrete, &|p| from_axis(p - stack_path(p.y)), &|_| (JOINT, 0)); core.skin = core.verts.iter().map(|v| stack_hold(v.p().y)).collect(); m.append(&core); }
    let (c, q) = frame(y, 0.0); m.append(&loose(dye(lathe(&[vec2(0.0560, -0.006), vec2(0.0552, 0.006), vec2(0.0520, 0.019), vec2(0.046, 0.022)], 10), Mat::Concrete, [0x6E, 0x61, 0x5B]).rot(q).at(c), y));
    let pot = lathe(&[vec2(0.0530, 0.010), vec2(0.0525, 0.030), vec2(0.0455, 0.036), vec2(0.0420, 0.088), vec2(0.0445, 0.100), vec2(0.0530, 0.106), vec2(0.0545, 0.122), vec2(0.0500, 0.131), vec2(0.0400, 0.128), vec2(0.0365, 0.100), vec2(0.0350, 0.055), vec2(0.0, 0.050)], 12);
    let pot = dye(pot, Mat::Concrete, BRICK[4]).map(|v| { let p = v.p(); if vec2(p.x, p.z).length() < 0.0405 && p.y > 0.045 && v.n().dot(from_axis(p)) <= 0.0 { let t = smoothstep(0.128, 0.070, p.y); paint_v(v, mix_rgb([0x9A, 0x40, 0x20], EMBER, t), lerp(14.0, 96.0, t) as u8) } else { let s = smoothstep(0.060, 0.128, p.y) * (0.75 + 0.5 * noise3(p * 40.0, 3)); v.col[..3].copy_from_slice(&mix_rgb(BRICK[4], BLACK, (s * 0.85).clamp(0.0, 0.85))) } });
    let mut held = |m: MeshData, imp: f32, last: u8| k.parts.push(Part { m, name: "", imp, last, chart: false }); held(m, 1.0, 0); held(skin, 1.9, 3); held(loose(pot.scaled(vec3(0.90, 0.33, 0.90)).rot(q).at(c), y), 3.0, 3);
    // held by two iron brackets that lie on the courses of the back, a band higher up, and a shoe under the first course
    let d = Drum::body(); let mut m = MeshData::new(); let mut iron = |lo: Vec3, hi: Vec3, map: &Map, r: &mut Rng| m.append(&block(map, lo, hi, Vec2::ONE, &Look { cham: 0.0022, ..Look::iron(DARK) }, r)).tris(); let h = 0.0105; let ear = |x: f32, y: f32| { let (mut a, mut b) = (PI * 0.8, PI * 1.5); for _ in 0..18 { let m = (a + b) * 0.5; if d.at(m, y, 0.03).x > x { a = m } else { b = m } } (a + b) * 0.5 };
    for y in [Y0 + PITCH * 5.0, Y0 + PITCH * 7.0] { let (c, q) = frame(y, 0.0); let wall = true; for s in 0..4 { if wall && s == 0 { continue } let (hu, hw) = if s % 2 == 0 { (0.0675, 0.0605) } else { (0.0505, 0.0655) }; let rot = Quat::from_rotation_y(s as f32 * PI * 0.5); let map = |p: Vec3| c + q * (rot * p); iron(vec3(-hu, -h, hw - 0.010), vec3(hu, h, hw + 0.002), &map, r); } }
    for y in [Y0 + PITCH * 5.0, Y0 + PITCH * 7.0] { let c = stack_path(y); { let s = 1.0f32; let map = |p: Vec3| d.at(ear(c.x + s * 0.080 + p.x, p.y), p.y, p.z); iron(vec3(-0.022, y - h, 0.024), vec3(0.022, y + h, 0.0385), &map, r); } }
    let (x, z) = (0.058f32, 0.053f32); let shoe = extrude(&[vec2(-x, -z), vec2(x, -z), vec2(x, z), vec2(-x, z)], 0.018, 0.0022).rx(PI * 0.5); m.append(&dye(shoe, Mat::GunMetal, DARK).at(stack_path(1.215) - Vec3::Y * 0.007)); for _ in 0..112 { r.f(); } // the bricks that follow keep their look
    for y in [Y0 + PITCH * 5.0, Y0 + PITCH * 7.0] { let c = stack_path(y); { let s = 1.0f32; let a = ear(c.x + s * 0.086, y); let p = d.at(a, y, 0.0385); m.append(&rivet_at(p, p - d.at(a, y, 0.0), 0.0072, IRON)); } let (c, q) = frame(y, 0.0); for x in [-0.040f32, 0.040] { m.append(&rivet_at(c + q * vec3(x, 0.0, 0.0625), q * Vec3::Z, 0.0062, IRON)); } }
    k.bone(forged(m, 21), J::Chest, 1.0, 1);
    // the band higher up, over the joint of two courses, goes with them
    let y = 1.591; let (c, q) = frame(y, 0.0); let mut m = MeshData::new(); for s in 0..4 { let (hu, hw) = if s % 2 == 0 { (0.0585, 0.0515) } else { (0.0415, 0.0565) }; let rot = Quat::from_rotation_y(s as f32 * PI * 0.5); let map = |p: Vec3| c + q * (rot * p); m.append(&block(&map, vec3(-hu, -h, hw - 0.010), vec3(hu, h, hw + 0.002), Vec2::ONE, &Look { cham: 0.0022, ..Look::iron(DARK) }, r)); }
    k.parts.push(Part { m: loose(forged(m, 22), y), name: "", imp: 1.0, last: 1, chart: false });
}

/// A small square kiln: five courses with real corners, one iron band over the door, a flat cap slab. The stoke door does not close any more. Hollow, with its own fire.
fn head(k: &mut Kit, r: &mut Rng) {
    const HX: f32 = 0.118; const HZ: f32 = 0.121; const T: f32 = 0.046; const P: f32 = 0.0455; let base = 1.5570f32; let (y0, y1) = (base + P, base + 4.0 * P); let (mut m, mut bed, mut skin) = (MeshData::new(), MeshData::new(), MeshData::new());
    for j in 0..5usize { let (a, b) = (base + P * j as f32, base + P * (j + 1) as f32); for s in 0..4usize {
        let (hu, hw) = if s % 2 == 0 { (HX, HZ) } else { (HZ, HX) }; let mir = if j % 2 == 0 { 1.0f32 } else { -1.0 }; let rot = Quat::from_rotation_y(s as f32 * PI * 0.5); let map = |p: Vec3| rot * vec3(p.x * mir, p.y, -p.z); let door = s == 0 && (1..4).contains(&j);
        let runs: &[(f32, f32)] = if door { &[(-HX, -0.070)] } else { &[(-hu, -hu + 0.098), (-hu + 0.098, hu - T)] }; let mut us = vec![-hu + 0.005]; let mut shut = vec![];
        for (i, (x0, x1)) in runs.iter().enumerate() { shut.push(true); us.push(*x1); let l = Look { deep: if door { 30 } else { 0 }, bed: if i == 0 || door { 0.0 } else { 0.010 }, cham: 0.0042, chip: 0.20, ..Look::fired(BRICK[r.weighted(&[1.0, 1.0, 1.0, 0.7, 0.7])]) };
            m.append(&block(&map, vec3(x0 + if i == 0 { 0.0 } else { 0.0018 }, a + 0.0032, hw - T), vec3(x1 - 0.0018, b - 0.0032, hw + r.range(-0.0010, 0.0016)), Vec2::ONE, &l, r)); skin.append(&far(&map, vec3(x0 + if i == 0 { 0.012 } else { 0.0 }, a, 0.0), vec3(if i == 1 { hu - 0.012 } else { *x1 }, b, hw), 1, l.c)); }
        if door { us.extend([0.070, hu - 0.005]); shut.extend([false, true]) } else { us.push(hu - 0.005); shut.push(true) } let w = hw - 0.0058; bed.append(&panel(&map, &us, &[a, b], w, if door { w - 0.034 } else { w }, Mat::Concrete, &|i, _| shut[i], &|q| (if q.z < w { mul_rgb(JOINT, 0.45) } else { JOINT }, 0))); } }
    let smoke = |m: MeshData| m.map(|v| { let p = v.p(); if v.emis > 0 && p.x.abs() > 0.10 { let c = mul_rgb(BRICK[0], 0.74); paint_v(v, c, 0); v.flags &= !FIRE } if v.emis > 0 || p.z > -0.09 { return } let s = 0.75 * bump(p.x, 0.075) * smoothstep(y1 - 0.004, y1 + 0.012, p.y) + 0.35 * bump(p.x, 0.10) * smoothstep(y1 - 0.05, y1, p.y); let c = mix_rgb(hue(v), BLACK, s.min(0.8)); v.col[..3].copy_from_slice(&c) }); k.bone(smoke(m), J::Head, 1.0, 0); k.bone(smoke(bed), J::Head, 1.0, 0); k.bone(smoke(skin), J::Head, 1.9, 3);
    let front = |q: Vec3| vec3(q.x, q.y, -q.z); k.bone(hearth(&front, (-0.078, 0.078), (y0 - 0.002, y1 + 0.002), (HZ - 0.030, -0.010), 1.0, 10, r), J::Head, 12.0, 1);
    // door: hung a little askew, so that the fire stands in the gap all round
    let ym = (y0 + y1) * 0.5; let hang = |q: Vec3| { let (x, y) = (q.x + 0.064, q.y - ym); let a = 0.030f32; vec3(x * a.cos() - y * a.sin() - 0.064, ym - x * a.sin() + y * a.cos(), -HZ + 0.002 - q.z - 0.11 * (q.x + 0.064).max(0.0)) };
    let mut m = leaf(&hang, 0.0645, (y0 + 0.004, y1 - 0.013), &[(-0.0430, -0.0310), (-0.0170, -0.0050), (0.0090, 0.0210), (0.0340, 0.0450)], (0.27, 0.73), [0.135, 0.865], 0.50, r);
    // one band, laid on the joint over the door; tray with a jutting ash lip; cap slab
    for s in 0..4usize { let (hu, hw) = if s % 2 == 0 { (HX, HZ) } else { (HZ, HX) }; let rot = Quat::from_rotation_y(s as f32 * PI * 0.5); let map = |p: Vec3| rot * vec3(p.x, p.y, -p.z); let end = hu + if s % 2 == 0 { 0.007 } else { -0.010 }; /* inside its neighbour: two faces in one place would flicker */ m.append(&block(&map, vec3(-end, y1 - 0.0105, hw - 0.010), vec3(end, y1 + 0.0105, hw + 0.007), Vec2::ONE, &Look { cham: 0.0022, ..Look::iron(DARK) }, r)); for x in [-0.088f32, 0.0, 0.088] { m.append(&rivet_at(map(vec3(x, y1, hw + 0.007)), rot * Vec3::NEG_Z, 0.0060, IRON)); } }
    let plate = |x: f32, z0: f32, z1: f32, h: f32, y: f32| dye(extrude(&[vec2(-x, z0), vec2(x, z0), vec2(x, z1), vec2(-x, z1)], h, 0.0035).rx(PI * 0.5).at(vec3(0.0, y, 0.0)), Mat::GunMetal, DARK); k.bone(forged(m, 31), J::Head, 2.4, 3);
    let mut m = plate(HX + 0.009, -HZ - 0.026, HZ + 0.008, 0.017, 1.5485); // the slab ends almost flush and has its corners cut: aiming in a crouch he lays his head on the stock, and a corner up there would show over cover
    let (x, z, cx, cz) = (HX + 0.006, HZ + 0.006, 0.040, 0.057); let slab = [vec2(cx - x, -z), vec2(x - cx, -z), vec2(x, cz - z), vec2(x, z - cz), vec2(x - cx, z), vec2(cx - x, z), vec2(-x, z - cz), vec2(-x, cz - z)];
    m.append(&dye(extrude(&slab, 0.0135, 0.0030).rx(PI * 0.5).rot(Quat::from_rotation_z(0.012)).at(vec3(0.0, 1.7905, 0.0)), Mat::GunMetal, DARK)); k.bone(forged(m, 41), J::Head, 3.0, 3);
}

/// Iron yoke that closes the brick shaft, and a ribbed leather neck.
fn yoke(k: &mut Kit, d: &Drum) {
    let map = |q: Vec3| { let (s, c) = q.x.sin_cos(); let ring = vec3(s * 0.112, 1.497, 0.006 - c * 0.112); let t = q.y; if t <= 0.0 { d.at(q.x, 1.4555 + t, 0.024 + q.z) } else if t <= 1.0 { d.at(q.x, 1.4555, 0.024).lerp(ring, t) + vec3(0.0, 0.010 * (t * PI).sin() + q.z, 0.0) } else { ring + vec3(s * q.z, t - 1.0, -c * q.z) } };
    let p = [vec2(-0.014, -0.012), vec2(-0.014, 0.0), vec2(0.0, 0.0), vec2(0.34, 0.0), vec2(0.70, 0.0), vec2(1.0, 0.0), vec2(1.016, 0.0), vec2(1.021, 0.008), vec2(1.030, 0.008), vec2(1.034, 0.001), vec2(1.031, -0.010), vec2(1.000, -0.012)]; let mut m = sweep(&map, 0.0, TAU, 24, &p, 34.0, Mat::GunMetal, &|p| p - vec3(0.0, 1.40, 0.0), &|q| (if q.y > 1.012 { IRON } else { DARK }, 0));
    for i in 0..18 { let a = (i as f32 + 0.5) / 18.0 * TAU; if a.sin().abs() > 0.93 { continue } let q = map(vec3(a, 0.16, 0.0)); let n = (map(vec3(a + 0.05, 0.16, 0.0)) - map(vec3(a - 0.05, 0.16, 0.0))).cross(map(vec3(a, 0.24, 0.0)) - map(vec3(a, 0.08, 0.0))).normalize_or(Vec3::Y); m.append(&rivet_at(q, if n.y < 0.0 { -n } else { n }, 0.0066, IRON)); } k.bone(forged(m, 51), J::Chest, 1.4, 3);
    // bellows from the ring to the head's tray: the foot goes with the ring, the top with the head, the folds share the way
    let nk = |q: Vec3| { let (s, c) = q.x.sin_cos(); let rr = lerp(0.094, 0.100, smoothstep(1.485, 1.552, q.y)) + q.z; vec3(s * rr, q.y, 0.004 - c * rr) }; let p: Vec<Vec2> = (0..11).map(|i| vec2(lerp(1.478, 1.553, i as f32 / 10.0), if i % 2 == 0 { -0.006 } else { 0.004 })).collect(); k.custom(sweep(&nk, 0.0, TAU, 13, &p, 70.0, Mat::Leather, &from_axis, &|q| (mul_rgb(SOOT, if q.z > 0.0 { 1.35 } else { 0.85 }), 0)), false, |p| { let t = ((p.y - 1.490) / 0.056).clamp(0.0, 1.0); let mid = 2.0 * t * (1.0 - t); wed(&[(J::Chest, (1.0 - t) * (1.0 - mid)), (J::Neck, mid), (J::Head, t * (1.0 - mid))]) }, 0.6, 2);
}

/// Sleeves in even rings (never reduced, so the elbow has rows to bend with), firebrick shoulders, brick cuffs between iron rings, foundry gloves.
fn arms(k: &mut Kit, f: &Form, dr: &Drape, r: &mut Rng) {
    for s in [1.0f32, -1.0] {
        let around = |a: f32, u: f32, rr: f32| { let (sn, cs) = a.sin_cos(); let p = arm_pt(u, cs * rr, sn * rr); vec3(p.x * s, p.y, p.z) }; let off_arm = |p: Vec3| { let q = arm_pt(arm_co(ax(p)).x, 0.0, 0.0); p - vec3(q.x * s, q.y, q.z) };
        // upper sleeve, six leather bellows over the elbow, lower sleeve into the cuff
        let mut rows: Vec<f32> = vec![-0.060, -0.030, 0.0, 0.030, 0.060, 0.085, 0.110, 0.135, 0.160, 0.180]; let (b0, b1, ribs) = (0.196f32, 0.360f32, 6usize); for i in 0..=ribs * 3 { rows.push(lerp(b0, b1, i as f32 / (ribs * 3) as f32)) } rows.extend([0.385, 0.430, 0.500]);
        let rib = |u: f32| if u < b0 || u > b1 { 0.0 } else { ((u - b0) / (b1 - b0) * ribs as f32 * PI).sin().abs() }; let rad = |u: f32| (f.arm_r(u) + 0.011).min(lerp(0.12, 0.052, smoothstep(0.16, 0.34, u))) + 0.005 * bump(u - ELBOW, 0.05) + 0.0085 * rib(u).powf(0.6); let p: Vec<Vec2> = rows.iter().map(|u| vec2(*u, 0.0)).collect();
        let map = |q: Vec3| { let u = q.y; let mut rr = rad(u) + q.z; if u < b0 { rr += dr.arm(around(q.x, u, rr)).clamp(-0.004, 0.010) * smoothstep(b0, b0 - 0.03, u) } if u < -0.02 { rr *= 1.0 - 0.35 * smoothstep(-0.02, -0.06, u) } around(q.x, u, rr) };
        k.gear(sweep(&map, 0.0, TAU, 16, &p, 80.0, Mat::Leather, &off_arm, &|q| (mul_rgb(SOOT, if q.y >= b0 && q.y <= b1 { 0.74 + 0.46 * rib(q.y) } else { 1.04 + 0.16 * noise3(vec3(q.x, q.y * 22.0, s), 9) }), 0)), Mask::Arm, 1.2, 3);
        // shoulder: four overlapping courses, each a little tighter, handed over from the collar bone to the arm
        let (cl, up) = if s > 0.0 { (J::ClavR, J::UpArmR) } else { (J::ClavL, J::UpArmL) };
        for j in 0..4usize { let u0 = -0.036 + 0.047 * j as f32; let l = 0.058; let r0 = rad((u0 + 0.030).max(0.0)) + 0.010; let nb = [4usize, 5, 4, 5][j]; let open = [98.0f32, 108.0, 106.0, 100.0][j].to_radians(); let mut m = MeshData::new(); let mut skin = MeshData::new(); let map = |q: Vec3| around(q.x, q.y, r0 + 0.006 * (q.y - u0) / l + q.z); let step = 2.0 * open / nb as f32;
            for i in 0..nb { let a = -open + step * i as f32; let look = Look { cham: 0.0050, chip: 0.22, bed: 0.0, ..Look::fired(BRICK[r.weighted(&[1.0, 1.1, 1.0, 0.7, 0.8])]) }; let e = r.range(-0.003, 0.003); m.append(&block(&map, vec3(a + 0.028, u0 + e, -0.006), vec3(a + step - 0.028, u0 + l + e, 0.023 + r.range(-0.001, 0.0015)), vec2(0.128, 1.0), &look, r)); skin.append(&far(&map, vec3(a, u0, 0.0), vec3(a + step, u0 + l, 0.024), 2, look.c)); }
            m.append(&panel(&map, &(0..=8).map(|i| lerp(-open, open, i as f32 / 8.0) * 0.97).collect::<Vec<_>>(), &[u0 + 0.004, u0 + l - 0.006], 0.015, 0.015, Mat::Concrete, &|_, _| true, &|_| (JOINT, 0)));
            let t = [0.62f32, 0.80, 0.93, 1.0][j]; let w = wed(&[(up, t), (cl, (1.0 - t) * 0.75), (J::Chest, (1.0 - t) * 0.25)]); k.custom(m, false, |_| w, 1.0, 0); k.custom(skin, false, |_| w, 1.9, 3); }
        { let (u0, l) = (-0.074f32, 0.090f32); let r0 = rad(0.0) + 0.004; let open = 140.0f32.to_radians(); let nb = 6usize; let step = 2.0 * open / nb as f32; let map = |q: Vec3| around(q.x, q.y, r0 + 0.10 * (q.y + 0.008).min(0.0) + q.z); let mut m = panel(&map, &(0..=8).map(|i| lerp(-open, open, i as f32 / 8.0) * 0.97).collect::<Vec<_>>(), &[u0, u0 + l], 0.008, 0.008, Mat::Concrete, &|_, _| true, &|_| (JOINT, 0));
            for i in 0..nb { let a = -open + step * i as f32; let look = Look { bed: 0.008, chip: 0.10, ..Look::fired(BRICK[r.below(5)]) }; m.append(&block(&map, vec3(a + 0.03, u0, 0.0), vec3(a + step - 0.03, u0 + l, 0.0150), vec2(0.128, 1.0), &look, r)); } let w = wed(&[(cl, 0.55), (J::Chest, 0.20), (up, 0.25)]); k.custom(m, false, |_| w, 1.0, 0); }
        // forearm: three courses, the first one cut away where the arm folds
        let fa = if s > 0.0 { J::ForeArmR } else { J::ForeArmL }; let rr = |u: f32| lerp(0.055, 0.050, smoothstep(0.36, 0.51, u)); let map = |q: Vec3| around(q.x, q.y, rr(q.y) + q.z); let mut m = MeshData::new(); let mut skin = MeshData::new(); let y = [0.376f32, 0.418, 0.460, 0.502]; let n = 7usize; let one = TAU / n as f32;
        for j in 0..3 { let off = (j % 2) as f32 * 0.5; for i in 0..n { let a = (i as f32 + off) * one; if j == 0 && (a + one * 0.5).sin() > 0.62 { continue } let look = Look { chip: 0.25, ..Look::fired(BRICK[r.below(5)]) }; m.append(&block(&map, vec3(a + 0.040, y[j] + 0.0025, -0.004), vec3(a + one - 0.040, y[j + 1] - 0.0025, 0.0165 + r.range(-0.001, 0.002)), vec2(0.068, 1.0), &look, r)); skin.append(&far(&map, vec3(a, y[j], 0.0), vec3(a + one, y[j + 1], 0.0185), 1, look.c)); } m.append(&panel(&map, &(0..=n * 2).map(|i| (i as f32 * 0.5 + off) * one).collect::<Vec<_>>(), &[y[j] - 0.002, y[j + 1] + 0.002], 0.0112, 0.0112, Mat::Concrete, &|i, _| j > 0 || ((i as f32 + 0.5) * 0.5 * one).sin() < 0.62, &|_| (JOINT, 0))); }
        k.bone(m, fa, 1.0, 0); k.bone(skin, fa, 1.9, 3); let ring = |q: Vec3| { let cut = 0.034 * smoothstep(0.25, 0.85, q.x.sin()); around(q.x, q.y + if q.y < 0.40 { cut } else { 0.0 }, rr(q.y) + q.z) }; let mut m = hoop(&ring, 14, (0.360, 0.3765), (0.000, 0.0205), IRON, &off_arm); m.append(&hoop(&ring, 14, (0.501, 0.516), (0.000, 0.0195), IRON, &off_arm)); for i in 0..5 { let a = i as f32 / 5.0 * TAU + 0.4; let p = ring(vec3(a, 0.5085, 0.0195)); m.append(&rivet_at(p, p - ring(vec3(a, 0.5085, -0.03)), 0.0050, DARK)); } k.bone(forged(m, 61), fa, 1.0, 1);
    }
    gloves(k, 1.27, Mat::Leather, SOOT, Some(mul_rgb(HIDE, 0.9)), 0.0, SOOT, 700);
    for s in [1.0f32, -1.0] { let gm = |p: Vec3| hand(vec3(p.x * s, p.y, p.z), 1.27, 0.0016); let c = arm_pt(WRIST + 0.068, 0.02, 0.002); let c = vec3(c.x * s, c.y, c.z); let n = vec3(AP.x * s, AP.y, 0.0); let u = vec3(AD.x * s, AD.y, 0.0); let hj = if s > 0.0 { J::HandR } else { J::HandL };
        let o = densify(&[vec2(-0.040, -0.034), vec2(0.040, -0.034), vec2(0.046, 0.020), vec2(0.030, 0.032), vec2(-0.030, 0.032), vec2(-0.046, 0.020)], 0.045); let mut m = dye(plate(&gm, c, n, u, &o, &Plate { thick: 0.0065, puff: 0.002, inset: 0.004, rows: 1, lift: 0.0 }), Mat::GunMetal, DARK); for x in [-0.026f32, 0.0, 0.026] { let (p, q) = touch(&gm, c + u * 0.012 + Vec3::Z * x, n); m.append(&rivet_at(p + q * 0.0075, q, 0.0062, IRON)); } k.bone(forged(m, 63), hj, 0.8, 1) }
}

/// Leather trousers, iron knees, brick shins between bands, heavy boots with iron toes, belt and apron.
fn below(k: &mut Kit, d: &Drum, f: &Form, dr: &Drape, r: &mut Rng) {
    let tr = Trousers { f, d: dr, top: 1.030, hem: 0.415, loose: 0.004, flare: 0.0 }; let trf = |p: Vec3| tr.sdf(p); let bt = Boot { top: 0.232, shaft: 1.14, wide: 1.40, sole: 0.056, toe: 1.36 };
    let m = nets(vec3(-0.30, 0.39, -0.24), vec3(0.30, 1.05, 0.25), 0.0085, 0.0045, &trf); let m = reduce(&cull_inside(m, &|p: Vec3| bt.upper(p), 0.006), 1100, &|_| 0.22); k.cloth(worn(set_paint(m, Mat::Leather, [0x55, 0x4D, 0x50]), &trf, 4, 0.36, [0x9A, 0x8A, 0x82]), Mask::Body, 1.0, 3);
    // boots: the shared builder cuts its box at 195 mm, these are wider
    let (lo, hi) = (vec3(0.022, -0.012, -0.265), vec3(0.215, 0.272, 0.135)); let top = bt.top; let up = |p: Vec3| su(bt.upper(p), torus(p, foot_pt(0.0, top - 0.010, 0.020), Vec3::Y, 0.044 * bt.shaft, 0.0100), 0.006); let m = reduce(&nets(lo, hi, 0.0052, 0.0028, &up), 460, &|_| 0.22); k.cloth(both(paint_zones(m, Mat::Leather, [0x52, 0x49, 0x4B], &[zone(Mat::Leather, mul_rgb(HIDE, 0.85), move |p: Vec3| top - 0.022 - p.y)])), Mask::Boot, 1.0, 3);
    let so = reduce(&nets(lo, vec3(hi.x, bt.sole + 0.014, hi.z), 0.0046, 0.0022, &|p| bt.sole_f(p)), 280, &|_| 0.12); k.cloth(both(set_paint(so, Mat::Rubber, [0x3A, 0x36, 0x3C])), Mask::Boot, 0.8, 3);
    let cap = |p: Vec3| { let u = bt.upper(p); let e = p.z + 0.128 - 0.35 * (p.y - 0.04).max(0.0); si((u - 0.0095).max(-(u + 0.004)), e, 0.003).max(0.064 - p.y) }; let m = reduce(&nets(vec3(0.035, 0.040, -0.245), vec3(0.210, 0.135, -0.105), 0.0046, 0.0026, &cap), 190, &|_| 0.2); k.cloth(both(forged(set_paint(m, Mat::GunMetal, DARK), 71)), Mask::Boot, 0.9, 1);
    let rl = |y: f32| lerp(0.061, 0.069, smoothstep(0.20, 0.40, y)); // calf
    for s in [1.0f32, -1.0] {
        let around = |q: Vec3| { let c = vec3(leg_x(q.y) * s, q.y, 0.002); let o = vec3(q.x.sin() * s, 0.0, -q.x.cos()); c + o * (rl(q.y) + q.z) }; let shin = if s > 0.0 { J::ShinR } else { J::ShinL }; let off_leg = |p: Vec3| vec3(p.x - leg_x(p.y) * s, 0.0, p.z);
        let mut m = MeshData::new(); let mut skin = MeshData::new(); for j in 0..4usize { let y = 0.216 + 0.0515 * j as f32; let n = 6usize; let step = TAU / n as f32; let open = PI - (j % 2) as f32 * 0.5 * step; for i in 0..n { let a = -open + step * i as f32; let look = Look { chip: 0.22, cham: 0.0045, ..Look::fired(BRICK[r.weighted(&[1.0, 1.0, 1.0, 0.8, 0.5])]) }; m.append(&block(&around, vec3(a + 0.03, y + 0.003, -0.006), vec3(a + step - 0.03, y + 0.0485, 0.0230 + r.range(-0.001, 0.0015)), vec2(0.080, 1.0), &look, r)); skin.append(&far(&around, vec3(a, y, 0.0), vec3(a + step, y + 0.0515, 0.023), 2, look.c)); }
            m.append(&panel(&around, &(0..=12).map(|i| i as f32 / 12.0 * TAU).collect::<Vec<_>>(), &[y - 0.004, y + 0.055], 0.0166, 0.0166, Mat::Concrete, &|_, _| true, &|_| (JOINT, 0))); }
        skin.append(&panel(&around, &(0..=8).map(|i| i as f32 / 8.0 * TAU).collect::<Vec<_>>(), &[0.205, 0.432], 0.0075, 0.0075, Mat::Concrete, &|_, _| true, &|_| (mul_rgb(JOINT, 0.8), 0)));
        k.bone(skin, shin, 1.9, 3); k.bone(m.map(|v| { let t = smoothstep(0.34, 0.20, v.p().y) * 0.35; let c = mix_rgb(hue(v), [0x8A, 0x72, 0x58], t); v.col[..3].copy_from_slice(&c) }), shin, 1.0, 0);
        let mut m = hoop(&around, 18, (0.196, 0.214), (0.000, 0.0285), DARK, &off_leg); m.append(&hoop(&around, 18, (0.4235, 0.4400), (0.000, 0.0280), DARK, &off_leg)); for y in [0.205f32, 0.432] { for a in [-1.1f32, 0.0, 1.1] { let p = around(vec3(a, y, 0.028)); m.append(&rivet_at(p, p - around(vec3(a, y, 0.0)), 0.0056, IRON)); } } k.bone(forged(m, 81), shin, 1.0, 1);
        // knee: a forged cup with one bolt on a strap
        let c = vec3(leg_x(0.512) * s, 0.512, -0.09); let n0 = vec3(0.06 * s, 0.06, -1.0); let o = densify(&[vec2(-0.038, 0.062), vec2(0.038, 0.062), vec2(0.060, 0.030), vec2(0.062, -0.022), vec2(0.038, -0.060), vec2(-0.038, -0.060), vec2(-0.062, -0.022), vec2(-0.060, 0.030)], 0.034); let mut m = dye(plate(&trf, c, n0, Vec3::Y, &o, &Plate { thick: 0.020, puff: 0.017, inset: 0.012, rows: 3, lift: 0.0 }), Mat::GunMetal, DARK); let (p, n) = touch(&trf, c, n0); m.append(&rivet_at(p + n * 0.0355, n, 0.0115, IRON)); let w = weigh(c - Vec3::Y * 0.004, Mask::Leg); k.custom(forged(m, 91), false, |_| w, 1.3, 1);
        let g = girdle(&trf, vec3(leg_x(0.520) * s, 0.520, 0.0), Vec3::Y, 0.12, 16); k.gear(dye(strap(&trf, &g, &Strap { width: 0.024, thick: 0.0045, lift: 0.001, closed: true, taut: 0.8 }), Mat::Leather, HIDE), Mask::Leg, 0.5, 1);
    }
    // belt: a barrel hoop with a bolted lug
    let map = |q: Vec3| d.at(q.x, q.y, q.z); let mut m = hoop(&map, 26, (0.992, 1.050), (0.004, 0.0330), DARK, &from_axis); let lug = |q: Vec3| { let p = d.at(q.x / 0.17, q.y, 0.0); vec3(q.x, p.y, p.z - q.z) }; let l = Look { cham: 0.0045, ..Look::iron(IRON) }; for x in [-0.034f32, 0.034] { m.append(&block(&lug, vec3(x - 0.027, 0.986, 0.020), vec3(x + 0.027, 1.056, 0.046), Vec2::ONE, &l, r)); m.append(&rivet_at(lug(vec3(x, 1.021, 0.046)), Vec3::NEG_Z, 0.0115, DARK)); }
    for i in 0..14 { let a = (i as f32 + 0.5) / 14.0 * TAU; if a.cos() > 0.93 { continue } let p = d.at(a, 1.021, 0.033); m.append(&rivet_at(p, p - d.at(a, 1.021, 0.0), 0.0075, IRON)); } spine(k, forged(m, 101), 1.021, 1.4, 1);
    // apron: two hides, front and back, scorched towards a bitten hem
    let hide = |m: MeshData, seed: u32| dye(m, Mat::Leather, HIDE).map(|v| { let p = v.p(); let g = fbm3(p * 13.0, 2, seed); let s = smoothstep(0.78, 0.58, p.y + 0.07 * g); let c = mix_rgb(mul_rgb(HIDE, 1.0 + 0.30 * g), [0x46, 0x3C, 0x3C], s * 0.9); let rub = smoothstep(0.18, 0.42, fbm3(p * vec3(22.0, 9.0, 22.0) + 3.0, 2, seed + 1)) * 0.35; v.col[..3].copy_from_slice(&mix_rgb(c, [0xA8, 0x8A, 0x72], rub)) });
    let cloth = |a0: f32, a1: f32, y1: f32, folds: f32, ph: f32, u: f32, v: f32| { let seat = if a0 > 90.0 { 0.009 * smoothstep(0.02, 0.22, v) } else { 0.0 }; let a = lerp(a0, a1, u).to_radians(); let hem = y1 + 0.018 * noise3(vec3(u * 9.0, ph, 0.0), 6) + 0.030 * bump(u - 0.72, 0.045) * smoothstep(0.7, 1.0, v); let y = lerp(1.004, hem, v); let o = seat + 0.013 + 0.012 * smoothstep(0.0, 0.12, v) + 0.012 * v.powf(1.3) + 0.013 * v.powf(0.8) * (folds * TAU * u + ph + 0.9 * v).sin() + 0.004 * v * (folds * 2.3 * TAU * u + ph * 2.0).sin(); d.at(a, y, o) };
    k.custom(hide(sheet(17, 8, 0.0065, Vec3::NEG_Z, |u, v| cloth(-47.0, 47.0, 0.600, 2.5, 0.6, u, v)), 61), false, |p| weigh(p, Mask::Coat), 1.3, 3);
    let swing = |p: Vec3| { let (a, b) = (weigh(p, Mask::Body), dangle(p, Mask::Coat, 0.35)); let t = 0.62 * smoothstep(0.90, 0.64, p.y); let mut w = a; for j in 0..JN { w[j] = a[j] * (1.0 - t) + b[j] * t } w }; k.custom(hide(sheet(17, 8, 0.0065, Vec3::Z, |u, v| cloth(127.0, 233.0, 0.560, 2.5, 2.1, u, v)), 67), false, swing, 1.3, 3);
}

/// The whole outfit in the bind pose.
pub fn clinker() -> Kit {
    let mut k = Kit::default(); let mut r = Rng::new(0xC11A); let d = Drum::body(); let f = Form::new(Build { fem: 0.0, bulk: 1.62, belly: 0.0, hand: 1.27 }); let dr = Drape::new(&DrapeCfg { seed: 63, depth: 0.95, cuff: 0.0, ankle: 0.23, waist: 1.03, noise: 0.0016 });
    torso(&mut k, &d, &mut r); chest_door(&mut k, &mut r); chimney(&mut k, &mut r); head(&mut k, &mut r); yoke(&mut k, &d); arms(&mut k, &f, &dr, &mut r); let f = Form::new(Build { fem: 0.0, bulk: 1.25, belly: 0.0, hand: 1.27 }); below(&mut k, &d, &f, &dr, &mut r); k
}

// ---------- seen from far away ----------
/// All versions, near to far. The last two are built, not reduced: he is boxes and pipes anyway, and like this every border between two colours lies on an edge.
pub fn levels(targets: &[usize]) -> Vec<MeshData> {
    let mut o = clinker().finish(&targets[..targets.len().min(1)]);
    for i in 1..targets.len() { let m = match o.first() { Some(m) => distant(m, i == 1), None => break }; o.push(m) }
    o
}
/// What a surface is made of; each keeps its own tone from far away.
#[derive(Clone, Copy, PartialEq)]
enum Of { Brick, Iron, Dark, Hide, Fire }
fn made_of(v: &Vertex) -> Option<Of> { match Mat::from_u8(v.mat) { _ if v.emis > 0 => None, Mat::Concrete => Some(Of::Brick), Mat::GunMetal => Some(Of::Iron), Mat::Leather if v.col[0] as i32 - v.col[2] as i32 > 20 => Some(Of::Hide), Mat::Leather | Mat::Rubber => Some(Of::Dark), _ => None } }
type Weights<'a> = dyn Fn(Vec3) -> [f32; JN] + 'a;
/// Collects the plain pieces of a far version and gives them the tones of the full one, `near`.
struct Distant<'a> { near: &'a MeshData, out: MeshData }
impl Distant<'_> {
    /// Tone and shade at `p`: the mean of what the full version has there of the same stuff and on the same side.
    fn tone(&self, p: Vec3, n: Vec3, of: Of) -> Option<[u8; 4]> { let (mut c, mut s) = ([0.0f32; 4], 0.0f32); for v in &self.near.verts { let d = v.p().distance_squared(p); if d > 0.03 || v.n().dot(n) < 0.0 || made_of(v) != Some(of) { continue } let w = (d + 0.0005).powi(-2); s += w; for (a, b) in c.iter_mut().zip(v.col) { *a += b as f32 * w } } (s > 0.0).then(|| c.map(|x| (x / s) as u8)) }
    fn put(&mut self, m: MeshData, of: Of, w: &Weights) {
        let (mat, c) = match of { Of::Brick => (Mat::Concrete, BRICK[0]), Of::Iron => (Mat::GunMetal, IRON), Of::Dark => (Mat::Leather, SOOT), Of::Hide => (Mat::Leather, HIDE), Of::Fire => (Mat::Cinder, EMBER) }; let mut m = set_paint(m.uv_box(), mat, c);
        for v in &mut m.verts { if of == Of::Fire { paint_v(v, EMBER, 80) } else { v.col = self.tone(v.p(), v.n(), of).unwrap_or([c[0], c[1], c[2], 200]) } } m.skin = m.verts.iter().map(|v| pack(&w(v.p()))).collect(); self.out.append(&m);
    }
    /// Flat face, seen from the side `n` points to.
    fn face(&mut self, q: &[Vec3], n: Vec3, of: Of, w: &Weights) { if q.len() < 3 { return } let f = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(n); let turned = f.dot(n) < 0.0; let mut m = MeshData::new(); for p in q { m.verts.push(Vertex::new(*p, if turned { -f } else { f }, Vec2::ZERO)) } for i in 1..q.len() as u32 - 1 { m.idx.extend(if turned { [0, i + 1, i] } else { [0, i, i + 1] }) } self.put(m, of, w) }
    /// A pipe through rings of equally many points; `ends` closes them, None where nobody sees it; `of` says what every stretch is made of. `flat`: with real corners.
    fn pipe(&mut self, rows: &[Vec<Vec3>], of: &[Of], ends: [Option<Of>; 2], flat: bool, w: &Weights) {
        let n = rows.iter().map(|r| r.len()).min().unwrap_or(0); if n < 3 || rows.len() < 2 { return } let mid = |r: &[Vec3]| r.iter().copied().sum::<Vec3>() / r.len().max(1) as f32;
        let across = |j: usize, k: usize, far: usize| { let (r, t) = (&rows[j], &rows[j + 1]); (r[(k + 1) % n] + t[(k + 1) % n] - r[(k + far) % n] - t[(k + far) % n]).cross(t[k] + t[(k + 1) % n] - r[k] - r[(k + 1) % n]) };
        let side: f32 = (0..rows.len() - 1).flat_map(|j| (0..n).map(move |k| (j, k))).map(|(j, k)| across(j, k, 0).dot(rows[j][k] + rows[j][(k + 1) % n] - mid(&rows[j]) * 2.0)).sum::<f32>().signum();
        for (j, of) in of.iter().enumerate().take(rows.len() - 1) { let (r, t) = (&rows[j], &rows[j + 1]);
            if flat { for k in 0..n { let l = (k + 1) % n; self.face(&[r[k], r[l], t[l], t[k]], (r[l] - r[k]).cross(t[k] - r[k]) * side, *of, w) } continue }
            let mut m = MeshData::new(); for k in 0..n { let nn = ((r[(k + 1) % n] - r[(k + n - 1) % n] + t[(k + 1) % n] - t[(k + n - 1) % n]).cross(t[k] - r[k]) * side).normalize_or(Vec3::Y); for p in [r[k], t[k]] { m.verts.push(Vertex::new(p, nn, Vec2::ZERO)) } }
            for k in 0..n as u32 { let (a, b, c, d) = (k * 2, (k + 1) % n as u32 * 2, (k + 1) % n as u32 * 2 + 1, k * 2 + 1); m.idx.extend(if side > 0.0 { [a, b, c, a, c, d] } else { [a, c, b, a, d, c] }) } self.put(m, *of, w) }
        let l = rows.len(); if let Some(of) = ends[0] { self.face(&rows[0], mid(&rows[0]) - mid(&rows[1]), of, w) } if let Some(of) = ends[1] { self.face(&rows[l - 1], mid(&rows[l - 1]) - mid(&rows[l - 2]), of, w) }
    }
    /// Ring of `n` points round everything of the full version that `at` places inside the slice: it gives (across, across, along) and None for what does not count.
    fn round(&self, n: usize, at: &dyn Fn(&Vertex, u8) -> Option<Vec3>, back: &dyn Fn(Vec2) -> Vec3) -> Vec<Vec3> {
        let (mut lo, mut hi) = (Vec2::splat(9.0), Vec2::splat(-9.0)); for (v, s) in self.near.verts.iter().zip(&self.near.skin) { let j = (0..4).max_by_key(|k| s.weights[*k]).map_or(0, |k| s.joints[k]); if let Some(q) = at(v, j) { if q.z.abs() < 0.012 { lo = lo.min(q.truncate()); hi = hi.max(q.truncate()) } } } if lo.x > hi.x { (lo, hi) = (Vec2::splat(-0.05), Vec2::splat(0.05)) }
        let k = if n < 5 { 0.88 } else { 0.97 } / (PI / n as f32).cos(); (0..n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * TAU; back((lo + hi) * 0.5 + (hi - lo) * 0.5 * k * vec2(a.cos(), a.sin())) }).collect()
    }
}
fn square(c: Vec3, x: f32, z: f32) -> Vec<Vec3> { [(-x, -z), (x, -z), (x, z), (-x, z)].map(|(a, b)| c + vec3(a, 0.0, b)).to_vec() }
/// He from far away (`close`: the third version, else the last): body, head, doors, stack, limbs and apron, each a pipe, a box or a sheet.
fn distant(near: &MeshData, close: bool) -> MeshData {
    use Of::*; let mut f = Distant { near, out: MeshData::new() }; let d = Drum::body(); let (head, chest) = (|_: Vec3| wed(&[(J::Head, 1.0)]), |_: Vec3| wed(&[(J::Chest, 1.0)]));
    // body on the spine, the collar handed over to the head
    let n = if close { 10 } else { 8 }; let ring = |y: f32, w: f32| -> Vec<Vec3> { (0..n).map(|i| d.at((i as f32 + 0.5) / n as f32 * TAU, y, w)).collect() }; let neck = |y: f32, r: f32| -> Vec<Vec3> { (0..n).map(|i| { let (s, c) = ((i as f32 + 0.5) / n as f32 * TAU).sin_cos(); vec3(s * r, y, 0.005 - c * r) }).collect() };
    let spine = |p: Vec3| if p.y > 1.4985 { let t = smoothstep(1.499, 1.552, p.y); wed(&[(J::Chest, 1.0 - t), (J::Head, t)]) } else { weigh(vec3(0.0, p.y, 0.0), Mask::Torso) };
    if close { f.pipe(&[ring(0.800, -0.004), ring(0.990, 0.000), ring(0.992, 0.036), ring(1.050, 0.036), ring(1.160, 0.034), ring(1.300, 0.034), ring(1.400, 0.034), ring(1.4555, 0.032), neck(1.4970, 0.116), neck(1.4990, 0.100), neck(1.5520, 0.104)], &[Dark, Iron, Iron, Brick, Brick, Brick, Brick, Iron, Iron, Iron], [None; 2], false, &spine) }
    else { f.pipe(&[ring(0.800, -0.022), ring(0.990, -0.018), ring(0.992, 0.036), ring(1.050, 0.036), ring(1.300, 0.034), ring(1.4555, 0.030), neck(1.5520, 0.104)], &[Dark, Iron, Iron, Brick, Brick, Iron], [None; 2], false, &spine) }
    // head: tray, kiln, band, cap slab; the door stands a little off the fire
    let sq = |y: f32, x: f32, z: f32, dz: f32| square(vec3(0.0, y, dz), x, z);
    if close { f.pipe(&[sq(1.5405, 0.127, 0.138, -0.009), sq(1.5570, 0.127, 0.138, -0.009), sq(1.5575, 0.118, 0.121, 0.0), sq(1.7285, 0.118, 0.121, 0.0), sq(1.7290, 0.126, 0.129, 0.0), sq(1.7495, 0.126, 0.129, 0.0), sq(1.7835, 0.118, 0.121, 0.0), sq(1.7838, 0.122, 0.125, 0.0), sq(1.7970, 0.122, 0.125, 0.0)], &[Iron, Iron, Brick, Iron, Iron, Brick, Iron, Iron], [Some(Iron); 2], true, &head) }
    else { f.pipe(&[sq(1.5480, 0.122, 0.125, 0.0), sq(1.7800, 0.119, 0.122, 0.0), sq(1.7838, 0.122, 0.125, 0.0), sq(1.7970, 0.122, 0.125, 0.0)], &[Brick, Iron, Iron], [None, Some(Iron)], true, &head) }
    let pane = |x: (f32, f32), y: (f32, f32), z: &dyn Fn(f32, f32) -> f32| [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)].map(|(x, y)| vec3(x, y, z(x, y))); let front = Vec3::NEG_Z; let hang = |x: f32| -0.139 - 0.11 * (x + 0.064).max(0.0);
    if close { f.face(&pane((-0.077, 0.077), (1.602, 1.727), &|_, _| -0.1235), front, Fire, &head); let leaf: Vec<Vec<Vec3>> = [0.016f32, 0.0].iter().map(|o| pane((-0.0645, 0.0645), (1.6065, 1.726), &|x, _| hang(x) + o).to_vec()).collect(); f.pipe(&leaf, &[Iron], [None, Some(Iron)], true, &head); for x in [(-0.043, -0.031), (-0.017, -0.005), (0.009, 0.021), (0.034, 0.045)] { f.face(&pane(x, (1.639, 1.694), &|x, _| hang(x) - 0.0015), front, Fire, &head) } }
    else { f.face(&pane((-0.070, 0.070), (1.604, 1.728), &|x, _| hang(x) + 0.010), front, Iron, &head); f.face(&pane((-0.038, 0.040), (1.650, 1.684), &|x, _| hang(x) + 0.008), front, Fire, &head) }
    // chest door in its frame, with the glow in its slits
    let door = |x: f32, y: f32| -(lerp(0.160, 0.172, ((y - DOOR.0) / (DOOR.1 - DOOR.0)).clamp(0.0, 1.0)) + 0.026 - 0.95 * x * x); let frame: Vec<Vec<Vec3>> = [-0.016f32, 0.019].iter().map(|o| pane((-0.127, 0.127), (1.132, 1.372), &|_, y| door(0.0, y) - o).to_vec()).collect(); f.pipe(&frame, &[Iron], [None, Some(Iron)], true, &chest);
    for x in [(-0.046, -0.020), (0.020, 0.046)] { f.face(&pane(x, (1.199, 1.303), &|_, y| door(0.0, y) - 0.021), front, Fire, &chest) }
    if close { let q = [(162.0f32, 1.150f32), (178.0, 1.150), (178.0, 1.205), (162.0, 1.205)].map(|(a, y)| d.at(a.to_radians(), y, 0.036)); f.face(&q, Vec3::Z, Fire, &chest) }
    // stack: its crooked line and the pot with the glow in it
    let hold = |p: Vec3| { let s = stack_hold(p.y); let mut w = [0.0; JN]; for k in 0..4 { w[s.joints[k] as usize] += s.weights[k] as f32 / 255.0 } w }; let course = |y: f32, h: f32| -> Vec<Vec3> { let (c, q) = stack_frame(y, 0.0); square(Vec3::ZERO, 0.0600 * h, 0.0550 * h).into_iter().map(|p| c + q * p).collect() };
    let (c, q) = stack_frame(1.685, 0.0); let lip = |y: f32, h: f32| -> Vec<Vec3> { square(vec3(0.0, y, 0.0), h, h).into_iter().map(|p| c + q * p).collect() };
    if close { f.pipe(&[course(1.200, 0.92), course(1.2855, 0.95), course(1.3795, 1.0), course(1.4735, 1.0), course(1.5205, 0.96), course(1.5675, 0.90), course(1.6145, 0.90), course(1.685, 0.94), lip(0.002, 0.046), lip(0.043, 0.046)], &[Brick; 9], [Some(Iron), Some(Fire)], true, &hold) } else { f.pipe(&[course(1.200, 0.95), course(1.4265, 1.0), course(1.5440, 0.94), course(1.6300, 0.92), lip(0.040, 0.050)], &[Brick; 4], [Some(Iron), Some(Fire)], true, &hold) }
    // limbs: rings fitted round the full version
    for s in [1.0f32, -1.0] {
        let n = if close { 6 } else { 4 }; let of_arm: &[J] = if s > 0.0 { &[J::ClavR, J::UpArmR, J::ForeArmR, J::HandR, J::FingersR, J::Fingers2R, J::IndexR, J::Index2R] } else { &[J::ClavL, J::UpArmL, J::ForeArmL, J::HandL, J::FingersL, J::Fingers2L] }; let of_leg: &[J] = if s > 0.0 { &[J::ThighR, J::ShinR, J::FootR, J::ToeR] } else { &[J::ThighL, J::ShinL, J::FootL, J::ToeL] }; let mine = |l: &[J], j: u8| l.iter().any(|x| *x as u8 == j);
        let arm = |u: f32| f.round(n, &|v, j| { let q = arm_co(ax(v.p())); mine(of_arm, j).then(|| vec3(q.y, q.z, q.x - u)) }, &|q| { let p = arm_pt(u, q.x, q.y); vec3(p.x * s, p.y, p.z) });
        let leg = |y: f32| f.round(n, &|v, j| { let p = v.p(); (mine(of_leg, j) && made_of(v) != Some(Hide) && (y < 0.46 || made_of(v) != Some(Iron))).then(|| vec3(p.x, p.z, p.y - y)) }, &|q| vec3(q.x, y, q.y)); let thigh = |y: f32, r: f32| -> Vec<Vec3> { (0..n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * TAU; vec3(leg_x(y) * s + a.cos() * r, y, a.sin() * r * 1.08) }).collect() };
        let (arms, of_a, legs, of_l): (Vec<Vec<Vec3>>, &[Of], Vec<Vec<Vec3>>, &[Of]) = if close { ([-0.050f32, 0.010, 0.075, 0.140, 0.185, 0.240, 0.290, 0.345, 0.385, 0.495, 0.530, 0.590, 0.650, 0.705].map(arm).to_vec(), &[Brick, Brick, Brick, Dark, Dark, Dark, Dark, Iron, Brick, Iron, Dark, Dark, Dark], vec![thigh(0.900, 0.100), thigh(0.700, 0.096), thigh(0.560, 0.090), leg(0.500), leg(0.455), leg(0.425), leg(0.222), leg(0.185), leg(0.115), leg(0.055), leg(0.004)], &[Dark, Dark, Dark, Dark, Iron, Brick, Iron, Dark, Dark, Dark]) }
            else { ([-0.050f32, 0.040, 0.140, 0.285, 0.375, 0.500, 0.700].map(arm).to_vec(), &[Brick, Brick, Dark, Dark, Brick, Dark], vec![thigh(0.880, 0.118), thigh(0.500, 0.108), leg(0.425), leg(0.215), leg(0.095), leg(0.004)], &[Dark, Dark, Brick, Dark, Dark]) };
        let (hj, f1, f2) = if s > 0.0 { (J::HandR, J::FingersR, J::Fingers2R) } else { (J::HandL, J::FingersL, J::Fingers2L) }; f.pipe(&arms, of_a, [Some(Brick), Some(Dark)], false, &|p| { let u = arm_co(ax(p)).x; if u < 0.515 { weigh(p, Mask::Arm) } else { wed(&[(if u < 0.625 { hj } else if u < 0.680 { f1 } else { f2 }, 1.0)]) } });
        f.pipe(&legs, of_l, [None, Some(Dark)], false, &|p| weigh(p, if p.y > 0.23 { Mask::Leg } else { Mask::Boot }));
        if close { let (x, z) = (leg_x(0.512) * s, -0.092); let cup = [(0.056f32, 0.0f32), (0.040, -0.040)].map(|(h, o)| [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(a, b)| vec3(x + a, 0.512 + b, z + o)).to_vec()); let w = weigh(vec3(x, 0.508, -0.09), Mask::Leg); f.pipe(&cup, &[Iron], [None, Some(Iron)], true, &|_| w) }
    }
    // apron: two sheets, seen from both sides
    let swing = |p: Vec3| { let (a, b) = (weigh(p, Mask::Body), dangle(p, Mask::Coat, 0.35)); let t = 0.62 * smoothstep(0.90, 0.64, p.y); let mut w = a; for j in 0..JN { w[j] = a[j] * (1.0 - t) + b[j] * t } w }; let front = |p: Vec3| weigh(p, Mask::Coat);
    for (a0, a1, hem, w) in [(-47.0f32, 47.0f32, 0.600f32, &front as &Weights), (127.0, 233.0, 0.560, &swing)] { let (nu, nv) = if close { (4usize, 2usize) } else { (2, 1) }; let at = |i: usize, j: usize| { let v = j as f32 / nv as f32; d.at(lerp(a0, a1, i as f32 / nu as f32).to_radians(), lerp(1.004, hem, v), 0.030 + 0.014 * v.powf(1.3) + if close { 0.010 * v * (i as f32 * PI).cos() } else { 0.0 }) };
        for i in 0..nu { for j in 0..nv { let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]; let out = from_axis(at(i, j) + at(i + 1, j)); f.face(&q, out, Hide, w); f.face(&q.map(|p| p - out * 0.004), -out, Hide, w) } } }
    f.out
}
