//! Procedural hand-painted material library: every `Mat` layer painted on the CPU, BC7 mode-6 encoded and cached on disk.
//!
//! **Start with** [`MaterialSet`] (the finished arrays), [`Canvas`](canvas::Canvas) (one layer while it is painted), [`paint`] (which function paints
//! which `Mat`).
//!
//! **Not here:** textures of a single outfit or gun (pal_bake), pictures of items (pal_app `item_icons.rs`), and `Mat` itself (pal_core
//! `material.rs`).
//!
//! Conventions (needed by the renderer and by anyone placing UVs):
//! * Image row 0 is v = 0 and rows grow with +V. The mesh toolkit emits v = -height on vertical faces, so on walls +V points DOWN:
//!   clapboard laps, shingle butts, brick shading and drips all assume "+V = down the wall / down the roof".
//! * Normal R = N.(dP/du), G = N.(dP/dv), i.e. n = T*r + B*g + N*z with T, B from screen-space UV derivatives (no green flip).
//! * Player-structure tiles (BuildWood/Brick/Metal): u 0..1 across the 5 m piece, v 0 at the TOP of a wall and 0.8 at its foot.
//! * Two resolutions: the layers in `HI` are painted at 2048 (what players see close up), the rest at 1024. `build_material_set` returns both arrays plus
//!   a slot table; `build_materials` returns the older uniform 1024 array, assembled from the same data (2K layers minus their top mip).
//! * Layers with an entry in `target()` have exactly that linear-average colour, and tile-scale light/dark patches are levelled so repeats do not show.
//! * Cutouts: reference alpha is 0.5 at every mip (coverage is preserved against that threshold).
pub mod bc7;
pub mod canvas;
mod build;
mod edge;
mod foliage;
mod ground;
mod house;
mod masonry;
mod metal;
mod region;
mod road;
mod soft;
mod wood;

use canvas::{hex, Baked, N};
use pal_core::{material::*, Vec3};
use rayon::prelude::*;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const SIZE: u32 = N as u32;
pub const MIPS: u32 = 11;
/// Alpha-test reference the cutout mips preserve coverage for.
pub const ALPHA_REF: f32 = 0.5;
const ALB_W: [f32; 4] = [0.9, 1.0, 0.7, 0.35];
const CUT_W: [f32; 4] = [0.7, 0.9, 0.5, 1.2];
const NRM_W: [f32; 4] = [1.0, 1.0, 0.35, 0.45];

/// Layers painted at 2048: what fills the screen, i.e. terrain splats and player structures. (Cloth, leather and gun metal repeat every 0.3-0.5 m, so 1024 already gives them 2000+ px/m.) Order = layer order in `MaterialSet::hi`.
pub const HI: [Mat; 17] = [Mat::Grass, Mat::Meadow, Mat::Dirt, Mat::Sand, Mat::Rock, Mat::Snow, Mat::Asphalt, Mat::Farmland, Mat::Gravel, Mat::Stubble, Mat::LeafLitter, Mat::WetMud, Mat::SaltCrust, Mat::Cinder, Mat::BuildWood, Mat::BuildBrick, Mat::BuildMetal];
/// Set in `MaterialSet::slot` when the layer lives in `hi`; the low 7 bits are the layer index inside its array.
pub const SLOT_HI: u8 = 0x80;
/// All materials at their best resolution. `hi`: 2048, 12 mips. `base`: 1024, 11 mips. `slot[Mat as usize]` says where a material is.
pub struct MaterialSet { pub hi: MaterialTextures, pub base: MaterialTextures, pub slot: Vec<u8> }
pub fn is_hi(m: Mat) -> bool { HI.contains(&m) }
pub fn slots() -> Vec<u8> { let mut b = 0u8; MATS.iter().map(|m| match HI.iter().position(|h| *h == m.mat) { Some(i) => SLOT_HI | i as u8, None => { b += 1; b - 1 } }).collect() }

/// Byte size of one 1024 layer (all mips) in either array.
pub fn layer_bytes() -> usize { bytes_for(SIZE as usize) }
pub fn mip_bytes(m: u32) -> usize { let b = (SIZE >> m).max(1).div_ceil(4) as usize; b * b * 16 }
/// Byte size of a full mip chain for a square layer of `n` pixels.
pub fn bytes_for(n: usize) -> usize { let (mut n, mut s) = (n, 0); loop { let b = n.div_ceil(4); s += b * b * 16; if n <= 1 { return s } n /= 2 } }
/// Byte offset of (layer, mip) in the uniform 1024 array.
pub fn offset(layer: usize, mip: u32) -> usize { layer * layer_bytes() + (0..mip).map(mip_bytes).sum::<usize>() }

/// Linear-average albedo (sRGB hex) from the art bible for layers that carry their own colour.
pub fn target(m: Mat) -> Option<u32> {
    Some(match m { Mat::Grass => 0x75A32A, Mat::Meadow => 0xA49C42, Mat::Dirt => 0xB28F58, Mat::Sand => 0xE3C98F, Mat::Rock => 0x8E8791, Mat::Snow => 0xE9F1F6, Mat::Asphalt => 0x55565E, Mat::Farmland => 0x8A5C3C, Mat::Brick => 0xB8674F, Mat::Hay => 0xE3BE63, Mat::Stubble => 0xC8AA5C, Mat::LeafLitter => 0x935236, Mat::WetMud => 0x4B3E32, Mat::SaltCrust => 0xD9CDC3, Mat::Setts => 0x958C84, Mat::SlateSlab => 0x4B545E, Mat::Ice => 0x93A9B2, Mat::ShellPavement => 0xD3C7B1, Mat::Cinder => 0x4C484A, _ => return None })
}
/// Averages other crates balance their colours against (`kit_buildings values`): repainting these layers must not move them. sRGB, 0..255.
fn pinned(m: Mat) -> Option<Vec3> { Some(match m { Mat::WoodPlanks => Vec3::new(211.52, 198.49, 179.41), Mat::WoodRough => Vec3::new(214.11, 201.36, 183.41), Mat::Flat => Vec3::new(216.47, 216.51, 216.57), Mat::WoodFloor => Vec3::new(218.41, 204.27, 183.70), Mat::WoodPainted => Vec3::new(217.63, 213.80, 207.84), Mat::Gravel => GRAVEL, _ => return None } / 255.0) }
/// How much of the tile-scale colour drift to remove (0..1).
fn level(m: Mat) -> f32 { match m { Mat::Rock | Mat::Dirt | Mat::Asphalt | Mat::Concrete | Mat::Gravel | Mat::Cinder | Mat::LeafLitter | Mat::Stubble | Mat::SaltCrust => 0.85, Mat::WetMud | Mat::Ice | Mat::ShellPavement | Mat::Setts | Mat::SlateSlab => 0.8, Mat::Grass | Mat::Meadow | Mat::Plaster | Mat::Hay => 0.7, Mat::Sand | Mat::Snow | Mat::BrickPainted => 0.6, _ => 0.0 } }

/// Level low frequencies (coarser than about 1/8 tile) and set the exact mean, both in linear light.
fn grade(b: &mut Baked, m: Mat) {
    let (k, t) = (level(m), pinned(m).or(target(m).map(hex))); if k <= 0.0 && t.is_none() { return } let n = b.alb.len().isqrt(); const G: usize = 16; let c = n / G; let l = luts(); let lin = |v: f32| l.lin[(v.clamp(0.0, 1.0) * 4096.0) as usize];
    let mut g: Vec<Vec3> = (0..G * G).into_par_iter().map(|i| { let mut s = Vec3::ZERO; for y in 0..c { for p in &b.alb[(i / G * c + y) * n + i % G * c..][..c] { s += Vec3::new(lin(p[0]), lin(p[1]), lin(p[2])) } } s / (c * c) as f32 }).collect();
    let mean = g.iter().sum::<Vec3>() / g.len() as f32; let want = t.map_or(mean, |h| { Vec3::new(to_lin(h.x), to_lin(h.y), to_lin(h.z)) });
    for _ in 0..2 { let s = g.clone(); let at = |x: usize, y: usize| s[(y & (G - 1)) * G + (x & (G - 1))]; for y in 0..G { for x in 0..G { let mut a = Vec3::ZERO; for (dy, wy) in [(G - 1, 1.0), (0, 2.0), (1, 1.0)] { for (dx, wx) in [(G - 1, 1.0), (0, 2.0), (1, 1.0)] { a += at(x + dx, y + dy) * (wx * wy / 16.0) } } g[y * G + x] = a } } }
    let gain: Vec<Vec3> = g.iter().map(|v| (mean / *v).powf(k)).collect(); let at = |x: usize, y: usize| gain[(y & (G - 1)) * G + (x & (G - 1))]; let sm = |t: f32| t * t * (3.0 - 2.0 * t);
    let row = |y: usize, f: &mut dyn FnMut(usize, Vec3)| { let fy = (y as f32 + 0.5) / c as f32 - 0.5 + G as f32; let (iy, ty) = (fy as usize, sm(fy.fract())); for x in 0..n { let fx = (x as f32 + 0.5) / c as f32 - 0.5 + G as f32; let (ix, tx) = (fx as usize, sm(fx.fract())); f(x, at(ix, iy).lerp(at(ix + 1, iy), tx).lerp(at(ix, iy + 1).lerp(at(ix + 1, iy + 1), tx), ty)) } };
    let enc = |v: f32| if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    // two passes: clipping at white moves the mean slightly, the second pass corrects it
    let mut scale = want / mean; for pass in 0..2 {
        let s: Vec3 = b.alb.par_chunks(n).enumerate().map(|(y, r)| { let mut a = Vec3::ZERO; row(y, &mut |x, q| a += (Vec3::new(lin(r[x][0]), lin(r[x][1]), lin(r[x][2])) * q * scale).min(Vec3::splat(0.97))); a }).collect::<Vec<_>>().into_iter().sum::<Vec3>() / (n * n) as f32; // summed in row order: identical on every run
        scale *= want / s;
        if pass == 1 { b.alb.par_chunks_mut(n).enumerate().for_each(|(y, r)| row(y, &mut |x, q| { let v = (Vec3::new(lin(r[x][0]), lin(r[x][1]), lin(r[x][2])) * q * scale).min(Vec3::splat(0.97)); r[x][0] = enc(v.x); r[x][1] = enc(v.y); r[x][2] = enc(v.z); })) }
    }
}

/// Single bright blades flicker at distance: roll everything above L* 72 off so that nothing passes L* 80.
fn cap(b: &mut Baked) { let l = luts(); let lin = |v: f32| l.lin[(v.clamp(0.0, 1.0) * 4096.0) as usize]; const A: f32 = 0.437; const B: f32 = 0.555; b.alb.par_iter_mut().for_each(|p| { let y = lin(p[0]) * 0.2126 + lin(p[1]) * 0.7152 + lin(p[2]) * 0.0722; if y > A { let k = ((A + (B - A) * (1.0 - (-(y - A) / (B - A)).exp())) / y).powf(1.0 / 2.4); for c in &mut p[..3] { *c *= k } } }) }
/// Skirts lie on another layer: scale the whole strip so that its inner part (v < 0.5) has the average of that ground. Linear light.
/// `median`: match the bare earth between the stones instead of the average of both.
fn seat(b: &mut Baked, want: Vec3, median: bool) {
    let l = luts(); let lin = |v: f32| l.lin[(v.clamp(0.0, 1.0) * 4096.0) as usize]; let enc = |v: f32| if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }; let n = b.alb.len().isqrt();
    let (mut s, mut k) = (Vec3::ZERO, 0.0f32); for r in b.alb[..n * n / 2].chunks(n) { let (mut a, mut c) = (Vec3::ZERO, 0.0f32); for p in r.iter().filter(|p| p[3] > 0.5) { a += Vec3::new(lin(p[0]), lin(p[1]), lin(p[2])); c += 1.0 } s += a; k += c } if k < 1.0 { return } let mut have = s / k;
    if median { let q: Vec<&[f32; 4]> = b.alb[..n * n / 2].iter().step_by(13).filter(|p| p[3] > 0.5).collect(); if !q.is_empty() { for c in 0..3 { let mut v: Vec<f32> = q.iter().map(|p| lin(p[c])).collect(); v.sort_by(f32::total_cmp); have[c] = v[v.len() / 2] } } }
    let g = Vec3::new(to_lin(want.x), to_lin(want.y), to_lin(want.z)) / have; b.alb.par_iter_mut().for_each(|p| { let v = (Vec3::new(lin(p[0]), lin(p[1]), lin(p[2])) * g).min(Vec3::splat(0.97)); p[0] = enc(v.x); p[1] = enc(v.y); p[2] = enc(v.z) });
}
/// Average of the Gravel layer, sRGB 0..255; gravel strips are matched to it.
const GRAVEL: Vec3 = Vec3::new(142.0, 130.7, 121.7);

/// Paint one material at 1024 (no compression).
pub fn paint(m: Mat) -> Baked { paint_at(m, 1) }
/// Paint one material at 1024 * k pixels, k = 1 or 2.
pub fn paint_at(m: Mat, k: usize) -> Baked { let mut b = canvas::with_scale(k.clamp(1, 2), || paint_raw(m)); grade(&mut b, m); match m { Mat::Grass | Mat::Meadow => cap(&mut b), Mat::EdgeSoil => if let Some(t) = target(Mat::Dirt) { seat(&mut b, hex(t), true) }, Mat::EdgeGravel => seat(&mut b, GRAVEL / 255.0, false), _ => {} } b }
fn paint_raw(m: Mat) -> Baked {
    use Mat::*;
    match m {
        Flat => soft::flat(), Grass => ground::grass(), Meadow => ground::meadow(), Dirt => ground::dirt(), Sand => ground::sand(), Rock => ground::rock(), Snow => ground::snow(),
        Gravel => ground::gravel(), Asphalt => ground::asphalt(), Farmland => ground::farmland(), Hay => ground::hay(),
        Concrete => masonry::concrete(), Brick => masonry::brick(), BrickPainted => masonry::brick_painted(), StoneBlock => masonry::stone_block(), Plaster => masonry::plaster(),
        WoodPlanks => wood::planks(), WoodRough => wood::rough(), WoodPainted => wood::painted(), WoodFloor => wood::floor(), Bark => wood::bark(),
        Leaves => foliage::leaves(), Needles => foliage::needles(), Fern => foliage::fern(), Flower => foliage::flower(),
        Shingle => house::shingle(), RoofTile => house::roof_tile(), Siding => house::siding(), Wallpaper => house::wallpaper(), TileFloor => house::tile_floor(), Carpet => house::carpet(),
        MetalPanel => metal::panel(), Corrugated => metal::corrugated(), MetalPainted => metal::painted(), MetalBare => metal::bare(), GunMetal => metal::gun_metal(), GunPolymer => metal::gun_polymer(),
        Fabric => soft::fabric(), Knit => soft::knit(), Leather => soft::leather(), Skin => soft::skin(), Hair => soft::hair(), Plastic => soft::plastic(), Rubber => soft::rubber(),
        Glass => soft::glass(), Emissive => soft::emissive(),
        BuildWood => build::wood(), BuildBrick => build::brick(), BuildMetal => build::metal(),
        EdgeSoil => edge::soil(), EdgeGravel => edge::gravel(), EdgeScree => edge::scree(),
        RutTrack => road::ruts(), EdgeAsphalt => road::broken(), RoadWear => road::wear(),
        Stubble => region::stubble(), LeafLitter => region::litter(), WetMud => region::mud(), SaltCrust => region::salt(), Cinder => region::cinder(),
        Setts => region::setts(), SlateSlab => region::slate(), Ice => region::ice(), ShellPavement => region::pavement(), EdgeLitter => region::drift(),
    }
}

// ---------- mips + encoding ----------
fn to_lin(c: f32) -> f32 { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
struct Srgb { lin: Vec<f32>, srgb: Vec<u8> }
fn luts() -> &'static Srgb {
    static L: std::sync::OnceLock<Srgb> = std::sync::OnceLock::new();
    // srgb table is indexed by sqrt(linear) so the dark end keeps precision
    L.get_or_init(|| Srgb { lin: (0..=4096).map(|i| to_lin(i as f32 / 4096.0)).collect(), srgb: (0..=4096).map(|i| { let l = (i as f32 / 4096.0).powi(2); let s = if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 }; (s * 255.0 + 0.5) as u8 }).collect() })
}
fn down(src: &[[f32; 4]], n: usize, f: impl Fn(&[[f32; 4]; 4]) -> [f32; 4] + Sync) -> Vec<[f32; 4]> {
    let h = n / 2; let mut o = vec![[0.0f32; 4]; h * h];
    o.par_chunks_mut(h).enumerate().for_each(|(y, o)| { let (r0, r1) = (&src[y * 2 * n..][..n], &src[(y * 2 + 1) * n..][..n]); for x in 0..h { o[x] = f(&[r0[x * 2], r0[x * 2 + 1], r1[x * 2], r1[x * 2 + 1]]) } });
    o
}
fn avg(t: &[[f32; 4]; 4]) -> [f32; 4] { let mut o = [0.0; 4]; for c in 0..4 { o[c] = (t[0][c] + t[1][c] + t[2][c] + t[3][c]) * 0.25 } o }

/// Full mip chain as RGBA8: (albedo levels, normal levels).
pub fn mip_chain(mut b: Baked) -> (Vec<Vec<[u8; 4]>>, Vec<Vec<[u8; 4]>>) {
    let l = luts(); let cut = b.cutout; let size = b.alb.len().isqrt();
    b.alb.par_iter_mut().with_min_len(1 << 15).for_each(|p| for c in 0..3 { p[c] = l.lin[(p[c].clamp(0.0, 1.0) * 4096.0) as usize] });
    let mut al = vec![b.alb]; let mut n = size;
    while n > 1 {
        let last = &al[al.len() - 1];
        // cutouts average colour weighted by coverage so background never bleeds into leaf edges
        let next = if cut { down(last, n, |t| { let w: f32 = t.iter().map(|p| p[3]).sum(); if w < 1e-4 { return avg(t) } let mut o = [0.0; 4]; for p in t { for c in 0..3 { o[c] += p[c] * p[3] / w } } o[3] = w * 0.25; o }) } else { down(last, n, avg) };
        al.push(next); n /= 2;
    }
    let mut scale = vec![1.0f32; al.len()];
    if cut {
        // pull: fill uncovered texels from the next coarser level (dilation for bilinear + BC7 friendliness)
        for m in (0..al.len() - 1).rev() { let (f, c) = al.split_at_mut(m + 1); let (f, c) = (&mut f[m], &c[0]); let n = size >> m; for y in 0..n { for x in 0..n { let p = &mut f[y * n + x]; if p[3] < 0.35 { let q = c[(y / 2) * (n / 2).max(1) + x / 2]; let k = p[3] / 0.35; for i in 0..3 { p[i] = q[i] + (p[i] - q[i]) * k } } } } }
        // coverage-preserving alpha scale per level
        let cover = |v: &Vec<[f32; 4]>, s: f32| v.iter().filter(|p| p[3] * s > ALPHA_REF).count() as f32 / v.len() as f32; let want = cover(&al[0], 1.0);
        for m in 1..al.len() { if (size >> m) < 4 { scale[m] = scale[m - 1]; continue } let (mut a, mut b) = (0.5f32, 4.0f32); for _ in 0..14 { let s = (a + b) * 0.5; if cover(&al[m], s) > want { b = s } else { a = s } } scale[m] = (a + b) * 0.5; }
    }
    let alb = al.iter().enumerate().map(|(m, v)| v.par_iter().with_min_len(1 << 15).map(|p| { let s = |c: f32| l.srgb[((c.clamp(0.0, 1.0)).sqrt() * 4096.0) as usize]; [s(p[0]), s(p[1]), s(p[2]), ((p[3] * scale[m]).clamp(0.0, 1.0) * 255.0 + 0.5) as u8] }).collect()).collect();
    drop(al);
    let enc = |v: &Vec<[f32; 4]>| -> Vec<[u8; 4]> { v.par_iter().with_min_len(1 << 15).map(|p| { let s = |c: f32| (c.clamp(-1.0, 1.0) * 127.0 + 128.0 + 0.5) as u8; [s(p[0]), s(p[1]), (p[2] * 255.0 + 0.5) as u8, (p[3] * 255.0 + 0.5) as u8] }).collect() };
    let mut cur = b.nrm; let mut nrm = vec![enc(&cur)]; let mut n = size;
    while n > 1 {
        // average full normals; lost length becomes extra roughness so distant bumpy surfaces do not sparkle
        cur = down(&cur, n, |t| { let mut s = [0.0f32; 3]; let (mut r, mut a) = (0.0, 0.0); for p in t { s[0] += p[0]; s[1] += p[1]; s[2] += (1.0 - p[0] * p[0] - p[1] * p[1]).max(0.0).sqrt(); r += p[2] * p[2]; a += p[3] }
            let l = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt().max(1e-5); [s[0] / l, s[1] / l, (r * 0.25 + (1.0 - (l * 0.25).min(1.0)) * 0.6).sqrt().min(1.0), a * 0.25] });
        nrm.push(enc(&cur)); n /= 2;
    }
    (alb, nrm)
}

/// Paint and compress one layer (1024 * k pixels) into its slices of the two arrays.
pub fn build_layer(m: Mat, k: usize, alb: &mut [u8], nrm: &mut [u8]) {
    let b = paint_at(m, k); let w = if b.cutout { CUT_W } else { ALB_W }; let (a, n) = mip_chain(b); let mut o = 0; let mut s = N * k;
    for (a, n) in a.iter().zip(&n) { let e = o + s.div_ceil(4).pow(2) * 16; bc7::encode(a, s, &w, &mut alb[o..e]); bc7::encode(n, s, &NRM_W, &mut nrm[o..e]); o = e; s /= 2; }
}

/// Generate everything, ignoring the cache.
pub fn generate_set() -> MaterialSet {
    let base: Vec<Mat> = MATS.iter().map(|m| m.mat).filter(|m| !is_hi(*m)).collect(); let (lh, lb) = (bytes_for(2 * N), bytes_for(N));
    let new = |size: u32, mips: u32, n: usize, l: usize| MaterialTextures { size, mips, layers: n as u32, albedo: vec![0; l * n], nrm: vec![0; l * n] }; let (mut hi, mut lo) = (new(SIZE * 2, MIPS + 1, HI.len(), lh), new(SIZE, MIPS, base.len(), lb));
    for k in [1, 2] { canvas::with_scale(k, canvas::Strokes::get); }
    {
        // A 2K canvas with its float buffers is about 350 MB, so only three are open at once; idle workers help inside them (all heavy loops are parallel).
        type Job<'a> = (Mat, usize, &'a mut [u8], &'a mut [u8]); fn jobs<'a>(m: &[Mat], k: usize, l: usize, t: &'a mut MaterialTextures) -> Vec<Job<'a>> { m.iter().zip(t.albedo.chunks_mut(l).zip(t.nrm.chunks_mut(l))).map(|(m, (a, b))| (*m, k, a, b)).collect() }
        let (qh, ql) = (std::sync::Mutex::new(jobs(&HI, 2, lh, &mut hi)), std::sync::Mutex::new(jobs(&base, 1, lb, &mut lo))); let n = rayon::current_num_threads();
        let run = |q: &std::sync::Mutex<Vec<Job>>| loop { let j = match q.lock() { Ok(mut q) => q.pop(), Err(_) => None }; let Some((m, k, a, b)) = j else { break }; build_layer(m, k, a, b) };
        rayon::scope(|s| { for i in 0..n.max(2) { let (qh, ql, run) = (&qh, &ql, &run); s.spawn(move |_| if i < 3 { run(qh); run(ql) } else { run(ql) }) } });
    }
    MaterialSet { hi, base: lo, slot: slots() }
}
/// The uniform 1024 array in `Mat` order, assembled from a set (2K layers lose their top mip).
pub fn flatten(s: &MaterialSet) -> MaterialTextures {
    let (lh, lb) = (bytes_for(2 * N), bytes_for(N)); let pick = |h: &[u8], b: &[u8]| -> Vec<u8> { let mut o = vec![0u8; lb * s.slot.len()]; o.par_chunks_mut(lb).zip(&s.slot).for_each(|(o, k)| { let i = (k & !SLOT_HI) as usize; o.copy_from_slice(if k & SLOT_HI != 0 { &h[(i + 1) * lh - lb..(i + 1) * lh] } else { &b[i * lb..(i + 1) * lb] }) }); o };
    MaterialTextures { size: SIZE, mips: MIPS, layers: s.slot.len() as u32, albedo: pick(&s.hi.albedo, &s.base.albedo), nrm: pick(&s.hi.nrm, &s.base.nrm) }
}
pub fn generate_all() -> MaterialTextures { flatten(&generate_set()) }

// ---------- disk cache ----------
const MAGIC: u64 = 0x3258_4554_4C41_50; // "PALTEX2"
/// Hash of this crate's painting code and the material table: any edit invalidates old caches automatically.
pub fn cache_key() -> u64 {
    let mut h = 0xcbf29ce484222325u64; let mut eat = |b: &[u8]| for &x in b { h = (h ^ x as u64).wrapping_mul(0x100000001b3) };
    for s in [include_str!("lib.rs"), include_str!("bc7.rs"), include_str!("canvas.rs"), include_str!("build.rs"), include_str!("edge.rs"), include_str!("foliage.rs"), include_str!("ground.rs"), include_str!("house.rs"), include_str!("masonry.rs"), include_str!("metal.rs"), include_str!("region.rs"), include_str!("road.rs"), include_str!("soft.rs"), include_str!("wood.rs")] { eat(s.as_bytes()) }
    for m in MATS { eat(m.name.as_bytes()); eat(&m.flags.to_le_bytes()) }
    h
}
pub fn cache_path(dir: &Path) -> PathBuf { dir.join(format!("materials_{:016x}.bin", cache_key())) }

fn load(p: &Path) -> Option<MaterialSet> {
    let nb = MATS.len() - HI.len(); let (th, tb) = (bytes_for(2 * N) * HI.len(), bytes_for(N) * nb); let len = std::fs::metadata(p).ok()?.len(); if len != 24 + 2 * (th + tb) as u64 { return None }
    let mut hd = [0u8; 24]; std::fs::File::open(p).ok()?.read_exact(&mut hd).ok()?;
    let rd = |i: usize| u64::from_le_bytes([hd[i], hd[i + 1], hd[i + 2], hd[i + 3], hd[i + 4], hd[i + 5], hd[i + 6], hd[i + 7]]);
    if rd(0) != MAGIC || rd(8) != cache_key() || rd(16) != MATS.len() as u64 { return None }
    let part = |at: usize, total: usize| -> Option<Vec<u8>> {
        use std::os::unix::fs::FileExt; let mut v = vec![0u8; total]; let ch = 8 << 20; let f = std::fs::File::open(p).ok()?;
        v.par_chunks_mut(ch).enumerate().all(|(k, c)| f.read_exact_at(c, (24 + at + k * ch) as u64).is_ok()).then_some(v)
    };
    let hi = MaterialTextures { size: SIZE * 2, mips: MIPS + 1, layers: HI.len() as u32, albedo: part(0, th)?, nrm: part(th, th)? };
    Some(MaterialSet { hi, base: MaterialTextures { size: SIZE, mips: MIPS, layers: nb as u32, albedo: part(2 * th, tb)?, nrm: part(2 * th + tb, tb)? }, slot: slots() })
}
fn store(p: &Path, t: &MaterialSet) -> std::io::Result<()> {
    let dir = p.parent().unwrap_or(Path::new(".")); std::fs::create_dir_all(dir)?;
    for e in std::fs::read_dir(dir)?.flatten() { let n = e.file_name(); let n = n.to_string_lossy(); if n.starts_with("materials_") && (n.ends_with(".bin") || n.ends_with(".tmp")) { let _ = std::fs::remove_file(e.path()); } }
    let tmp = p.with_extension("tmp"); let mut f = std::fs::File::create(&tmp)?;
    for v in [MAGIC, cache_key(), MATS.len() as u64] { f.write_all(&v.to_le_bytes())? }
    for v in [&t.hi.albedo, &t.hi.nrm, &t.base.albedo, &t.base.nrm] { f.write_all(v)? } drop(f); std::fs::rename(tmp, p)
}

/// Generates (or loads from `cache_dir`) every layer at its best resolution. Cache problems are never fatal: it just regenerates.
pub fn build_material_set(cache_dir: &Path) -> MaterialSet {
    let p = cache_path(cache_dir); if let Some(t) = load(&p) { return t }
    let t = generate_set(); if let Err(e) = store(&p, &t) { eprintln!("pal_textures: could not write cache {}: {e}", p.display()) } t
}
/// Same content as one uniform 1024 array with a layer per `Mat`, for renderers that do not use the 2K set.
pub fn build_materials(cache_dir: &Path) -> MaterialTextures { flatten(&build_material_set(cache_dir)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn slots_cover_every_material_once() {
        let s = slots(); assert_eq!(s.len(), MATS.len()); let mut seen = std::collections::BTreeSet::new(); for (i, k) in s.iter().enumerate() { assert!(seen.insert(*k)); if k & SLOT_HI != 0 { assert_eq!(HI[(k & 0x7f) as usize] as usize, i) } }
        assert_eq!(s.iter().filter(|k| **k & SLOT_HI == 0).count(), MATS.len() - HI.len()); assert_eq!(bytes_for(2048) - bytes_for(1024), 512 * 512 * 16);
    }
    #[test] fn terrain_means_match_the_art_bible() {
        for m in [Mat::Grass, Mat::Snow, Mat::Asphalt] { let b = paint(m); let n = b.alb.len() as f32; let t = hex(target(m).unwrap_or(0)); for c in 0..3 { let mean = b.alb.iter().map(|p| to_lin(p[c])).sum::<f32>() / n; let want = to_lin(t[c]); assert!((mean - want).abs() < 0.01, "{m:?} channel {c}: {mean} vs {want}") } }
    }
}
