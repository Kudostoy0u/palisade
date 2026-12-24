//! Build pieces with the real material textures (normal maps included), sun, shadow and sky: the closest offline view to what players see.
//! Args: any of wood, brick, metal, worn, edits, fort, near, board, scars, count (default all but the last four). Writes shots/pal_build/tex_*.png.
use pal_build::*;
use pal_core::{material::*, *};
use rayon::prelude::*;
use PieceKind::*;
const RES: [Resource; 3] = [Resource::Wood, Resource::Brick, Resource::Metal];
const DIR: &str = "shots/pal_build";

type Mip = Vec<Vec<[f32; 4]>>;
struct Tex { al: Mip, nr: Mip, n: usize, tile: f32, metal: f32 }
fn lin(c: f32) -> f32 { c.max(0.0).powf(2.2) }
fn mips(mut l: Vec<[f32; 4]>, mut n: usize) -> Mip { let mut o = vec![]; loop { let h = n / 2; let next: Vec<[f32; 4]> = (0..h * h).map(|i| { let (x, y) = (i % h * 2, i / h * 2); std::array::from_fn(|k| (l[y * n + x][k] + l[y * n + x + 1][k] + l[(y + 1) * n + x][k] + l[(y + 1) * n + x + 1][k]) * 0.25) }).collect(); o.push(l); if h == 0 { return o } l = next; n = h } }
fn load() -> Vec<Option<Tex>> { let want = [Mat::BuildWood, Mat::BuildBrick, Mat::BuildMetal, Mat::WoodRough, Mat::Concrete, Mat::MetalPainted, Mat::WoodPainted, Mat::MetalBare];
    let v: Vec<(usize, Tex)> = want.par_iter().map(|m| { let b = pal_textures::paint_at(*m, 1); let n = (b.alb.len() as f32).sqrt() as usize; (*m as usize, Tex { al: mips(b.alb.iter().map(|c| [lin(c[0]), lin(c[1]), lin(c[2]), c[3]]).collect(), n), nr: mips(b.nrm, n), n, tile: m.info().tile_m, metal: m.info().metallic }) }).collect();
    let mut o: Vec<Option<Tex>> = (0..256).map(|_| None).collect(); for (i, t) in v { o[i] = Some(t) } o }
fn samp(m: &Mip, n: usize, uv: Vec2, l: f32) -> [f32; 4] { let i = (l.max(0.0) as usize).min(m.len() - 1); let n = (n >> i) as i32; let p = uv * n as f32 - 0.5; let f = p - p.floor(); let (x, y) = (p.x.floor() as i32, p.y.floor() as i32); let q = |a: i32, b: i32| m[i][(b.rem_euclid(n) * n + a.rem_euclid(n)) as usize]; let (a, b, c, d) = (q(x, y), q(x + 1, y), q(x, y + 1), q(x + 1, y + 1)); std::array::from_fn(|k| (a[k] * (1.0 - f.x) + b[k] * f.x) * (1.0 - f.y) + (c[k] * (1.0 - f.x) + d[k] * f.x) * f.y) }

struct View { eye: Vec3, look: Vec3, fov: f32, size: (usize, usize), sun: Vec3 }
/// Visit every covered pixel of every front-facing triangle: (pixel index in the band, perspective-correct weights, triangle).
fn raster(m: &MeshData, vp: Mat4, w: usize, h: usize, y0: usize, y1: usize, z: &mut [f32], mut f: impl FnMut(usize, [f32; 3], &[u32])) {
    let sp: Vec<Vec4> = m.verts.iter().map(|v| vp * v.p().extend(1.0)).collect();
    for t in m.idx.chunks(3) { let c = [sp[t[0] as usize], sp[t[1] as usize], sp[t[2] as usize]]; if c.iter().any(|c| c.w < 0.02) { continue } let s = c.map(|c| vec2((c.x / c.w * 0.5 + 0.5) * w as f32, (0.5 - c.y / c.w * 0.5) * h as f32)); let ar = (s[1] - s[0]).perp_dot(s[2] - s[0]); if ar >= -1e-6 { continue }
        let (lo, hi) = (s[0].min(s[1]).min(s[2]), s[0].max(s[1]).max(s[2])); if hi.x < 0.0 || hi.y < y0 as f32 { continue }
        for y in (lo.y.max(y0 as f32) as usize)..=(hi.y as usize).min(y1 - 1) { for x in (lo.x.max(0.0) as usize)..=(hi.x as usize).min(w - 1) { let p = vec2(x as f32 + 0.5, y as f32 + 0.5); let b = [(s[1] - p).perp_dot(s[2] - p) / ar, (s[2] - p).perp_dot(s[0] - p) / ar, (s[0] - p).perp_dot(s[1] - p) / ar]; if b.iter().any(|b| *b < 0.0) { continue }
            let iw = b[0] / c[0].w + b[1] / c[1].w + b[2] / c[2].w; let i = (y - y0) * w + x; if iw <= z[i] { continue } z[i] = iw; f(i, [b[0] / c[0].w / iw, b[1] / c[1].w / iw, b[2] / c[2].w / iw], t) } } }
}
fn render(ms: &[MeshData], v: &View, tx: &[Option<Tex>]) -> Image {
    let mut all = MeshData::new(); for m in ms { all.append(m); } let (lo, hi) = all.bounds(); let c = (lo + hi) * 0.5; let r = (hi - lo).length() * 0.6;
    let gr = 60; let o = all.verts.len() as u32; for j in 0..=gr { for i in 0..=gr { let mut q = Vertex::new(vec3(v.look.x + (i - gr / 2) as f32 * 1.5, -0.01, v.look.z + (j - gr / 2) as f32 * 1.5), Vec3::Y, Vec2::ZERO); q.col = [122, 150, 70, 255]; q.mat = 255; all.verts.push(q) } } let w = gr as u32 + 1; for j in 0..gr as u32 { for i in 0..gr as u32 { let a = o + j * w + i; all.idx.extend([a, a + w, a + 1, a + 1, a + w, a + w + 1]) } }
    const SN: usize = 2048; let lv = Mat4::orthographic_rh(-r, r, -r, r, 0.0, r * 4.0) * Mat4::look_at_rh(c + v.sun * r * 2.0, c, Vec3::Y); let mut sh = vec![0.0f32; SN * SN];
    let sp: Vec<Vec3> = all.verts.iter().map(|q| { let p = lv.transform_point3(q.p()); vec3((p.x * 0.5 + 0.5) * SN as f32, (0.5 - p.y * 0.5) * SN as f32, 1.0 - p.z) }).collect();
    for t in all.idx.chunks(3) { let s = [sp[t[0] as usize], sp[t[1] as usize], sp[t[2] as usize]]; let q = s.map(|s| s.truncate()); let ar = (q[1] - q[0]).perp_dot(q[2] - q[0]); if ar.abs() < 1e-6 { continue } let (a, b) = (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2])); if b.x < 0.0 || b.y < 0.0 { continue }
        for y in (a.y.max(0.0) as usize)..=(b.y as usize).min(SN - 1) { for x in (a.x.max(0.0) as usize)..=(b.x as usize).min(SN - 1) { let p = vec2(x as f32 + 0.5, y as f32 + 0.5); let w = [(q[1] - p).perp_dot(q[2] - p) / ar, (q[2] - p).perp_dot(q[0] - p) / ar, (q[0] - p).perp_dot(q[1] - p) / ar]; if w.iter().any(|w| *w < 0.0) { continue } let z = s[0].z * w[0] + s[1].z * w[1] + s[2].z * w[2]; let i = y * SN + x; if z > sh[i] { sh[i] = z } } } }
    let (w, h) = (v.size.0 * 2, v.size.1 * 2); let vp = Mat4::perspective_infinite_rh(v.fov.to_radians(), w as f32 / h as f32, 0.05) * Mat4::look_at_rh(v.eye, v.look, Vec3::Y); let band = h.div_ceil(64); let px = v.fov.to_radians() / h as f32;
    let bands: Vec<Vec<Vec3>> = (0..h.div_ceil(band)).into_par_iter().map(|b| { let (y0, y1) = (b * band, ((b + 1) * band).min(h)); let mut z = vec![0.0f32; w * (y1 - y0)]; let mut col: Vec<Vec3> = (0..w * (y1 - y0)).map(|i| vec3(0.24, 0.45, 0.72).lerp(vec3(0.60, 0.74, 0.82), (y0 + i / w) as f32 / h as f32)).collect();
        raster(&all, vp, w, h, y0, y1, &mut z, |i, b, t| { let q = [&all.verts[t[0] as usize], &all.verts[t[1] as usize], &all.verts[t[2] as usize]]; let l3 = |f: &dyn Fn(&Vertex) -> Vec3| f(q[0]) * b[0] + f(q[1]) * b[1] + f(q[2]) * b[2]; let p = l3(&|v| v.p()); let mut n = l3(&|v| v.n()).normalize_or(Vec3::Y); let uv = l3(&|v| vec3(v.uv[0], v.uv[1], 0.0)).truncate(); let to = (v.eye - p).normalize(); let dist = (v.eye - p).length();
            let mut alb = l3(&|v| vec3(lin(v.col[0] as f32 / 255.0), lin(v.col[1] as f32 / 255.0), lin(v.col[2] as f32 / 255.0))); let mut ao = l3(&|v| Vec3::splat(v.col[3] as f32 / 255.0)).x; let (mut ro, mut me) = (0.9, 0.0);
            if let Some(tx) = &tx[q[0].mat as usize] { let (e1, e2) = (q[1].p() - q[0].p(), q[2].p() - q[0].p()); let (u1, u2) = (Vec2::from(q[1].uv) - Vec2::from(q[0].uv), Vec2::from(q[2].uv) - Vec2::from(q[0].uv)); let det = u1.perp_dot(u2); let lod = (dist * px / tx.tile * tx.n as f32 / n.dot(to).max(0.3)).max(1.0).log2(); let a = samp(&tx.al, tx.n, uv, lod); let nr = samp(&tx.nr, tx.n, uv, lod);
                alb *= vec3(a[0], a[1], a[2]); ro = nr[2]; ao *= 0.35 + 0.65 * nr[3]; me = tx.metal; if det.abs() > 1e-12 { let tg = ((e1 * u2.y - e2 * u1.y) / det).normalize_or_zero(); let bt = ((e2 * u1.x - e1 * u2.x) / det).normalize_or_zero(); let nz = (1.0 - nr[0] * nr[0] - nr[1] * nr[1]).max(0.05).sqrt(); n = (tg * nr[0] + bt * nr[1] + n * nz).normalize_or(n) } }
            let gn = (q[1].p() - q[0].p()).cross(q[2].p() - q[0].p()).normalize_or(n); let s = lv.transform_point3(p + gn * r * 0.004); let (sx, sy) = ((s.x * 0.5 + 0.5) * SN as f32, (0.5 - s.y * 0.5) * SN as f32); let mut lit = 0.0; for dy in -1..=1 { for dx in -1..=1 { let (x, y) = (sx as i32 + dx, sy as i32 + dy); if x < 0 || y < 0 || x >= SN as i32 || y >= SN as i32 || 1.0 - s.z > sh[y as usize * SN + x as usize] - 0.0012 { lit += 1.0 / 9.0 } } }
            let nl = n.dot(v.sun).max(0.0) * lit; let hv = (v.sun + to).normalize(); let a2 = (ro * ro).max(0.02).powi(2); let nh = n.dot(hv).max(0.0); let spec = a2 / (3.14 * (nh * nh * (a2 - 1.0) + 1.0).powi(2)) * (0.04 + 0.4 * me) * nl * 0.35; let sky = vec3(0.34, 0.38, 0.34).lerp(vec3(0.56, 0.66, 0.84), n.y * 0.5 + 0.5) * ao;
            col[i] = alb * (vec3(1.0, 0.93, 0.80) * nl * 1.7 + sky * 0.75) + Vec3::splat(spec) });
        col }).collect();
    let mut o = Image::new(v.size.0 as u32, v.size.1 as u32); let get = |x: usize, y: usize| bands[y / band][(y % band) * w + x];
    for y in 0..v.size.1 { for x in 0..v.size.0 { let c = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(a, b)| { let c = get(x * 2 + a, y * 2 + b) * 0.95; let t = (c * (c * 2.51 + 0.03) / (c * (c * 2.43 + 0.59) + 0.14)).clamp(Vec3::ZERO, Vec3::ONE); c.min(Vec3::ONE).lerp(t, 0.55) }).sum::<Vec3>() * 0.25; let g = |c: f32| (c.powf(1.0 / 2.2) * 255.0) as u8; o.px[y * v.size.0 + x] = [g(c.x), g(c.y), g(c.z), 255] } } o
}

fn piece(k: PieceKind, r: Resource, mask: u16, stage: u8, c: [i32; 3], rot: u8) -> MeshData { let key = if k == Wall { SlotKey::wall(c.into(), rot) } else { SlotKey::flat(k, c.into()) }; (if k == Wall && r == Resource::Wood { let e = if c[0].rem_euclid(2) == 0 { 2 } else { 1 }; wall_with_ends(mask, stage, e) } else { piece_mesh_worn(k, r, mask, 0, stage) }).transform(BuildWorld::placement_xform(&Placement { key, rot, valid: true })) }
/// Nine finished walls three cells ahead of cell `c0`, outsides facing back: wood, brick, metal from the ground up; whole, worn, nearly gone from left to right.
/// Middle column first, and a row of whole wood walls below wherever the ground falls away, so a slope cannot leave a column without support.
fn wear_board(b: &mut BuildWorld, phys: &mut phys::PhysWorld, c0: IVec3, dir: u8) -> usize {
    let right = dir_step((dir + 3) & 3); let mut n = 0; for (j, r) in [(-1, Resource::Wood), (0, Resource::Wood), (1, Resource::Brick), (2, Resource::Metal)] { for (i, hp) in [(0, 0.5f32), (-1, 1.0), (1, 0.2)] {
        let key = SlotKey::wall(c0 + dir_step(dir) * 3 + right * i + IVec3::Y * j, dir);
        if let Some(id) = b.place(&Placement { key, rot: (dir + 2) & 3, valid: true }, r, 0, phys) { if let Some(p) = b.pieces.get_mut(&id) { p.built = 1.0; p.hp = p.max_hp * if j < 0 { 1.0 } else { hp }; n += (j >= 0) as usize } } } }
    n
}
fn save(i: Image, n: &str) { let f = format!("{DIR}/{n}.png"); if let Err(e) = i.save_png(&f) { eprintln!("{f}: {e}") } }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let on = |s: &str| a.is_empty() && !["near", "board", "scars", "count"].contains(&s) || a.iter().any(|x| x == s); let tx = load(); let sun = vec3(-0.45, 0.72, -0.55).normalize(); let back = vec3(-0.4, 0.75, 0.5).normalize();
    let shot = |v: &[MeshData], eye: Vec3, look: Vec3, fov: f32, size: (usize, usize), sun: Vec3| render(v, &View { eye, look, fov, size, sun }, &tx);
    for r in RES { let n = format!("{r:?}"); if on(&n.to_lowercase()) { let s = (800usize, 640usize); let (w, h) = (s.0 as u32, s.1 as u32); let mut o = Image::new(w * 2, h * 2);
        let walls: Vec<MeshData> = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(x, y)| piece(Wall, r, 0, 0, [*x, *y, 0], 0)).collect();
        o.blit(&shot(&walls, vec3(1.2, 2.2, -7.5), vec3(4.6, 3.1, 0.0), 50.0, s, sun), 0, 0); o.blit(&shot(&walls, vec3(8.0, 1.7, 5.0), vec3(4.4, 2.6, 0.0), 55.0, s, back), w, 0);
        o.blit(&shot(&[piece(Floor, r, 0, 0, [0, 0, 0], 0), piece(Ramp, r, 0, 0, [1, 0, 0], 0), piece(Floor, r, 0, 0, [2, 1, 0], 0)], vec3(3.0, 7.0, 13.0), vec3(7.5, 1.4, 2.5), 48.0, s, back), 0, h);
        o.blit(&shot(&[piece(Pyramid, r, 0, 0, [0, 0, 0], 0), piece(Floor, r, 0, 0, [1, 1, 0], 0), piece(Ramp, r, 0, 0, [2, 0, 0], 2)], vec3(-3.5, 3.2, -8.0), vec3(6.6, 1.9, 2.5), 48.0, s, sun), w, h); save(o, &format!("tex_{n}")) } }
    if on("worn") { let s = (560usize, 460usize); let mut o = Image::new(560 * 3, 460 * 3); for (j, r) in RES.into_iter().enumerate() { for t in 0..3u8 { let v = [piece(Wall, r, 0, t, [0, 0, 0], 0), piece(Ramp, r, 0, t, [1, 0, 0], 0)]; o.blit(&shot(&v, vec3(5.2, 3.6, -7.4), vec3(4.6, 1.6, 0.0), 58.0, s, sun), t as u32 * 560, j as u32 * 460) } } save(o, "tex_worn") }
    if on("edits") { let s = (400usize, 330usize); let ms = [0b10010u16, 1 << 4, 0b111 << 6, 1 << 3 | 1 << 6 | 1 << 7, 0b111111 << 3, 1 << 3 | 1 << 5, 64]; let mut o = Image::new(400 * 7, 330 * 3); for (j, r) in RES.into_iter().enumerate() { for (i, m) in ms.into_iter().enumerate() { if !legal_masks(Wall).contains(&m) { continue } o.blit(&shot(&[piece(Wall, r, m, 0, [0, 0, 0], 0)], vec3(1.2, 2.4, -6.6), vec3(2.5, 1.95, 0.0), 44.0, s, sun), i as u32 * 400, j as u32 * 330) } } save(o, "tex_edits") }
    if on("flat_edits") { let s = (400usize, 300usize); for r in RES { let mut o = Image::new(400 * 5, 300 * 3); for (j, k) in [Floor, Ramp, Pyramid].into_iter().enumerate() { let l = legal_masks(k); for i in 0..5 { let m = l[(i * l.len() / 5 + 1).min(l.len() - 1)]; o.blit(&shot(&[piece(k, r, m, 0, [0, 0, 0], 0)], vec3(-1.6, 5.2, -5.4), vec3(2.5, 0.9, 2.3), 42.0, s, sun), i as u32 * 400, j as u32 * 300) } } save(o, &format!("tex_flat_edits_{r:?}")) } }
    if on("fort") { use Resource::*; let mut v = vec![]; let mut put = |k, r, m, c, rot| v.push(piece(k, r, m, 0, c, rot));
        for x in 0..2 { for z in 0..2 { put(Floor, [Wood, Metal][(x + z) as usize % 2], 0, [x, 1, z], 0) } } put(Wall, Brick, 0b10010, [0, 0, 0], 0); put(Wall, Brick, 1 << 4, [1, 0, 0], 0); put(Wall, Brick, 0, [0, 0, 0], 1); put(Wall, Wood, 0, [0, 0, 1], 1); put(Wall, Metal, 0, [1, 0, 0], 3); put(Wall, Metal, 1 << 3 | 1 << 5, [1, 0, 1], 3); put(Wall, Wood, 0, [0, 0, 1], 2); put(Wall, Metal, 0, [1, 0, 1], 2);
        put(Wall, Wood, 1 << 3 | 1 << 6 | 1 << 7, [0, 1, 0], 0); put(Wall, Wood, 0b111 << 6, [1, 1, 0], 0); put(Wall, Metal, 0b111111 << 3, [0, 1, 0], 1); put(Wall, Wood, 0, [0, 1, 1], 1); put(Pyramid, Wood, 0, [0, 2, 1], 0); put(Pyramid, Brick, 0, [1, 2, 1], 0); put(Ramp, Wood, 0, [-1, 0, 0], 3); put(Ramp, Metal, 0, [2, 0, 1], 1);
        save(shot(&v, vec3(-7.0, 5.5, -11.0), vec3(5.0, 4.0, 4.0), 50.0, (1500, 1000), sun), "tex_fort") }
    // battered walls close up, and the two damaged stages beside a whole one at 30 m with the level the game draws there
    if on("scars") { for r in RES { let mut o = Image::new(1800, 1500); let w = |t: u8| vec![piece(Wall, r, 0, t, [0, 0, 0], 0)]; let sz = (900usize, 700usize);
        o.blit(&shot(&w(2), vec3(1.4, 1.7, -4.4), vec3(2.5, 2.0, 0.0), 58.0, sz, sun), 0, 0); o.blit(&shot(&w(2), vec3(3.6, 1.7, 4.4), vec3(2.5, 2.0, 0.0), 58.0, sz, back), 900, 0);
        let far: Vec<MeshData> = (0..3u8).map(|t| { let mut m = piece_mesh_worn(Wall, r, 0, 1, t); m = m.transform(BuildWorld::placement_xform(&Placement { key: SlotKey::wall(ivec3(t as i32, 0, 0), 0), rot: 0, valid: true })); m }).collect(); let near: Vec<MeshData> = (0..3u8).map(|t| piece(Wall, r, 0, t, [t as i32, 0, 0], 0)).collect();
        o.blit(&shot(&near, vec3(7.5, 1.7, -30.0), vec3(7.5, 2.0, 0.0), 30.0, (900, 400), sun), 0, 700); o.blit(&shot(&far, vec3(7.5, 1.7, -30.0), vec3(7.5, 2.0, 0.0), 30.0, (900, 400), sun), 900, 700);
        o.blit(&shot(&far, vec3(7.5, 1.7, -60.0), vec3(7.5, 2.0, 0.0), 30.0, (900, 400), sun), 0, 1100); save(o, &format!("tex_scars_{r:?}")) } }
    if on("count") { for k in [Wall, Floor, Ramp, Pyramid] { for r in RES { let t = |l: u8, w: u8| legal_masks(k).iter().map(|m| (piece_mesh_worn(k, r, *m, l, w).tris(), *m)).max().unwrap_or((0, 0)); println!("tris {k:?} {r:?}: whole {:?}, worn {:?}, battered {:?}; level 1 {:?} {:?} {:?}; uncut {} {} {}", t(0, 0), t(0, 1), t(0, 2), t(1, 0), t(1, 1), t(1, 2), piece_mesh_worn(k, r, 0, 0, 0).tris(), piece_mesh_worn(k, r, 0, 0, 1).tris(), piece_mesh_worn(k, r, 0, 0, 2).tris()) } } }
    if on("near") { for r in RES { let v: Vec<MeshData> = (0..2).map(|x| piece(Wall, r, 0, 0, [x, 0, 0], 0)).collect(); save(shot(&v, vec3(3.4, 1.65, -2.4), vec3(4.4, 1.75, 0.0), 60.0, (1400, 900), sun), &format!("tex_near_{r:?}")) } }
    // the capture scenarios build_wear and build_wear_back, drawn here from the same cameras: every wall must stand and be in its stage
    if on("board") { let mut reg = MeshRegistry::new(); register(&mut reg); let mut o = Image::new(1600, 2000); for dir in 0..4u8 { for slope in [0.0f32, 0.35, -0.35] { let mut b = BuildWorld::new(&reg); let mut hf = phys::HeightField::flat(513, 4.0, 0.0); let (n, org, sp, side) = (hf.n, hf.origin, hf.spacing, dir_step((dir + 3) & 3).as_vec3());
        for (i, h) in hf.h.iter_mut().enumerate() { let q = org + vec2((i % n) as f32, (i / n) as f32) * sp; *h = (vec2(q.x - 2.5, q.y - 2.5).dot(vec2(side.x, side.z)) * slope).clamp(-20.0, 20.0) } // falls away to one side
        let mut ph = phys::PhysWorld::new(hf); assert_eq!(wear_board(&mut b, &mut ph, IVec3::ZERO, dir), 9, "facing {dir}, slope {slope}"); for _ in 0..180 { assert!(b.tick(1.0 / 60.0, &mut ph).is_empty(), "a wall fell") }
        let mut ids: Vec<u32> = b.pieces.keys().copied().filter(|i| b.pieces[i].key.cell.y >= 0).collect(); ids.sort(); let mut st: Vec<(u8, u8)> = ids.iter().map(|i| (b.pieces[i].res as u8, BuildWorld::wear_stage(&b.pieces[i]))).collect(); st.sort(); let want: Vec<(u8, u8)> = (0..3).flat_map(|r| (0..3).map(move |s| (r, s))).collect(); assert_eq!(st, want, "facing {dir}, slope {slope}");
        println!("facing {dir}, slope {slope}: nine walls, {} below ground level", b.pieces.len() - 9); if slope != 0.0 { continue }
        if dir == 0 { let v: Vec<MeshData> = ids.iter().map(|i| reg.asset(b.mesh_of(&b.pieces[i])).lods[0].clone().transform(b.xform(*i))).collect(); let c = vec3(2.5, 6.0, 2.5 - 17.5);
            for (n, deg) in [14.0f32, 164.0].into_iter().enumerate() { let d = math::look_dir(deg.to_radians(), -4f32.to_radians()); o.blit(&shot(&v, c - d * 17.0, c, 54.4, (1600, 1000), vec3(-0.4, 0.75, 0.5).normalize()), 0, n as u32 * 1000) } } } }
        println!("board: nine walls in their stages, all four directions, flat and on slopes"); save(o, "tex_board") }
}
