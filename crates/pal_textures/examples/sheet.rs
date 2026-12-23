//! cargo run -p pal_textures --example sheet -- [all | Name Name ...]
//! Writes shots/textures/*.png: albedo/normal/lit/2x2 contact sheets, decoded from the real BC7 output, and prints error + seam + mean stats.
use pal_core::{material::*, vec3, Image, Vec3};
use pal_textures::*;
use rayon::prelude::*;
use std::time::Instant;

fn psnr(a: &[[u8; 4]], b: &[[u8; 4]], ch: std::ops::Range<usize>) -> f32 { let n = ch.len(); let mut s = 0u64; for (p, q) in a.iter().zip(b) { for c in ch.clone() { let d = p[c] as i64 - q[c] as i64; s += (d * d) as u64 } } let m = s as f64 / (a.len() * n) as f64; if m == 0.0 { 99.0 } else { (10.0 * (65025.0 / m).log10()) as f32 } }
/// Mean step across the wrap edge relative to the mean interior step (1.0 = invisible).
fn seam(p: &[[u8; 4]], n: usize) -> f32 { let d = |a: usize, b: usize| (0..3).map(|c| (p[a][c] as f32 - p[b][c] as f32).abs()).sum::<f32>(); let (mut e, mut i) = (0.0, 0.0); for k in 0..n { e += d(k * n, k * n + n - 1) + d(k, (n - 1) * n + k); for j in [101usize, 333, 517, 760, 903] { i += (d(k * n + j, k * n + j - 1) + d(j * n + k, (j - 1) * n + k)) / 5.0 } } e / i.max(1e-3) }
fn img(p: &[[u8; 4]], n: usize) -> Image { let mut o = Image::new(n as u32, n as u32); o.px.copy_from_slice(p); o }
fn opaque(mut i: Image, cut: bool) -> Image { let w = i.w; for (k, p) in i.px.iter_mut().enumerate() { if cut { let a = p[3] as f32 / 255.0; let bg = if (k as u32 % w / 32 + k as u32 / w / 32) & 1 == 0 { 70.0 } else { 90.0 }; for c in 0..3 { p[c] = (p[c] as f32 * a + bg * (1.0 - a)) as u8 } } p[3] = 255 } i }
fn lin(c: u8) -> f32 { (c as f32 / 255.0).powf(2.2) }
/// Simple sun + sky shading with the documented normal convention; light from the upper left (-U, -V).
fn lit(a: &[[u8; 4]], n: &[[u8; 4]], sz: usize, info: &MatInfo) -> Image {
    let tint = match info.mat { Mat::Leaves | Mat::Fern => vec3(0.36, 0.60, 0.13), Mat::Needles => vec3(0.16, 0.36, 0.16), _ => Vec3::ONE }; let l = vec3(-0.5, -0.65, 0.62).normalize(); let h = (l + Vec3::Z).normalize(); let mut o = Image::new(sz as u32, sz as u32);
    for i in 0..a.len() { let (x, y) = (n[i][0] as f32 / 127.5 - 1.0, n[i][1] as f32 / 127.5 - 1.0); let nn = vec3(x, y, (1.0 - x * x - y * y).max(0.05).sqrt()); let al = vec3(lin(a[i][0]), lin(a[i][1]), lin(a[i][2])) * tint; let r = n[i][2] as f32 / 255.0; let ao = n[i][3] as f32 / 255.0; let a2 = (r * r).max(0.01).powi(2); let nh = nn.dot(h).max(0.0); let d = a2 / (3.14 * (nh * nh * (a2 - 1.0) + 1.0).powi(2)); let c = al * (nn.dot(l).max(0.0) * 1.25 * vec3(1.0, 0.95, 0.85) + vec3(0.30, 0.36, 0.46) * ao) + Vec3::splat(d * 0.02);
        let f = |v: f32| ((v / (1.0 + v * 0.12)).min(1.0).powf(1.0 / 2.2) * 255.0) as u8; o.px[i] = [f(c.x), f(c.y), f(c.z), a[i][3]] }
    opaque(o, info.flags & M_CUTOUT != 0)
}
/// CIE L* of an sRGB texel.
fn lstar(p: &[u8; 4]) -> f32 { let l = |c: u8| { let v = c as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; let y = l(p[0]) * 0.2126 + l(p[1]) * 0.7152 + l(p[2]) * 0.0722; if y > 0.008856 { 116.0 * y.cbrt() - 16.0 } else { 903.3 * y } }
/// Exact mean (linear light, printed as sRGB 0..255) and how far the deepest 2 % by height (gaps, joints) sit below the median surface.
fn depth(a: &[[u8; 4]], n: &[[u8; 4]]) -> String {
    let l = |c: u8| { let v = c as f64 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; let m: Vec<f64> = (0..3).map(|c| { let v = a.iter().map(|p| l(p[c])).sum::<f64>() / a.len() as f64; (if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0 }).collect();
    let mut id: Vec<usize> = (0..a.len()).collect(); let k = a.len() / 50; id.select_nth_unstable_by_key(k, |i| a[*i][3]); let med = |mut v: Vec<f32>| { v.sort_by(f32::total_cmp); v[v.len() / 2] }; let all = med(a.iter().step_by(7).map(lstar).collect()); let low = med(id[..k].iter().map(|i| lstar(&a[*i])).collect()); let ao = med(id[..k].iter().map(|i| n[*i][3] as f32 / 255.0).collect());
    format!("mean {:.2} {:.2} {:.2} | L* surface {all:.1} gaps {low:.1} ({:+.1}) gap ao {ao:.2}", m[0], m[1], m[2], low - all)
}
/// Mean colour as CIE L* C h.
fn lch(m: Vec3) -> String { let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 }; let x = f(m.dot(vec3(0.41246, 0.35758, 0.18044)) / 0.95047); let y = f(m.dot(vec3(0.21267, 0.71515, 0.07217))); let z = f(m.dot(vec3(0.01933, 0.11919, 0.95030)) / 1.08883); let (a, b) = (500.0 * (x - y), 200.0 * (y - z)); format!("L* {:.1} C {:.1} h {:.0}", 116.0 * y - 16.0, a.hypot(b), b.atan2(a).to_degrees().rem_euclid(360.0)) }
/// Mean of the rows between two depths (opaque texels only), plus the share of texels above L* 80 and the brightest one.
fn tone(a: &[[u8; 4]], sz: usize, cut: bool, v: (f32, f32)) -> String { let l = |c: u8| { let v = c as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; let r = &a[(v.0 * sz as f32) as usize * sz..(v.1 * sz as f32) as usize * sz]; let it = || r.iter().filter(|p| !cut || p[3] > 127); let n = it().count().max(1); let m = it().fold([0.0f64; 3], |s, p| std::array::from_fn(|c| s[c] + l(p[c]) as f64)).map(|s| (s / n as f64) as f32); format!("{} | above L* 80: {:.3} %, max {:.0}", lch(Vec3::from(m)), it().filter(|p| lstar(p) > 80.0).count() as f32 / n as f32 * 100.0, it().map(lstar).fold(0.0, f32::max)) }
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let all = args.is_empty() || args[0] == "all"; let out = "shots/textures"; std::fs::create_dir_all(out).unwrap();
    let pick: Vec<&MatInfo> = MATS.iter().filter(|m| all || args.iter().any(|a| a == m.name)).collect();
    let res: Vec<_> = pick.par_iter().map(|m| {
        let t = Instant::now(); let k = 1 + is_hi(m.mat) as usize; let sz = 1024 * k; let b = paint_at(m.mat, k); let tp = t.elapsed(); let t = Instant::now(); let cut = b.cutout; let (a, n) = mip_chain(b); let tm = t.elapsed(); let t = Instant::now(); let l0 = (sz / 4) * (sz / 4) * 16; let (mut ba, mut bn) = (vec![0u8; l0], vec![0u8; l0]);
        let w = if cut { [0.7, 0.9, 0.5, 1.2] } else { [0.9, 1.0, 0.7, 0.35] }; bc7::encode(&a[0], sz, &w, &mut ba); bc7::encode(&n[0], sz, &[1.0, 1.0, 0.35, 0.45], &mut bn); let te = t.elapsed();
        let (da, dn) = (bc7::decode(&ba, sz), bc7::decode(&bn, sz)); let mean = (0..3).map(|c| { let v = a[0].iter().filter(|p| !cut || p[3] > 127).map(|p| lin(p[c]) as f64).sum::<f64>() / a[0].iter().filter(|p| !cut || p[3] > 127).count().max(1) as f64; v.powf(1.0 / 2.2) }).collect::<Vec<_>>(); let cov: Vec<f32> = [0, 2, 4, 6].iter().map(|&k: &usize| a[k].iter().filter(|p| p[3] > 127).count() as f32 / a[k].len() as f32).collect();
        println!("{:12} paint {:4} ms mips {:3} enc {:3} | rgb {:.1} dB  h/a {:.1}  nrm.xy {:.1}  r/ao {:.1} | seam {:.2} | mean {:.2} {:.2} {:.2}{}", m.name, tp.as_millis(), tm.as_millis(), te.as_millis(), psnr(&a[0], &da, 0..3), psnr(&a[0], &da, 3..4), psnr(&n[0], &dn, 0..2), psnr(&n[0], &dn, 2..4), seam(&a[0], sz), mean[0], mean[1], mean[2], if cut { format!(" cover {cov:.2?}") } else { String::new() });
        if !all { if cut { println!("{:12} inner edge {}", m.name, tone(&a[0], sz, true, (0.0, 0.15))); println!("{:12} middle     {}", m.name, tone(&a[0], sz, true, (0.15, 0.5))) } else { println!("{:12} {}", m.name, depth(&a[0], &n[0])); println!("{:12} {}", m.name, tone(&a[0], sz, false, (0.0, 1.0))) } }
        // everything below works on 1024 images; 2K layers keep their full-size decode only for the crop
        let crop = { let f = lit(&da, &dn, sz, m); let mut o = Image::new(512, 512); for y in 0..512 { for x in 0..512 { o.px[y * 512 + x] = f.px[y * sz + x] } } o }; let (a, n) = if k == 2 { (a[1..].to_vec(), n[1..].to_vec()) } else { (a, n) }; let (da, dn) = if k == 2 { (a[0].clone(), n[0].clone()) } else { (da, dn) };
        (da, dn, a, n, *m, crop)
    }).collect();
    let sheet = |name: &str, cols: u32, cell: u32, f: &(dyn Fn(&(Vec<[u8; 4]>, Vec<[u8; 4]>, Vec<Vec<[u8; 4]>>, Vec<Vec<[u8; 4]>>, &MatInfo, Image)) -> Image + Sync)| { let rows = (res.len() as u32).div_ceil(cols); let mut o = Image::new(cols * (cell + 6), rows * (cell + 6)); for p in &mut o.px { *p = [20, 20, 24, 255] } for (i, r) in res.iter().enumerate() { o.blit(&f(r), i as u32 % cols * (cell + 6), i as u32 / cols * (cell + 6)) } o.save_png(&format!("{out}/{name}.png")).unwrap() };
    if all {
        sheet("albedo", 8, 256, &|r| opaque(img(&r.2[2], 256), r.4.flags & M_CUTOUT != 0)); sheet("normal", 8, 256, &|r| opaque(img(&r.3[2], 256), false)); sheet("lit", 8, 256, &|r| lit(&r.2[2], &r.3[2], 256, r.4));
        sheet("tiling2x2", 8, 256, &|r| { let t = opaque(img(&r.2[3], 128), r.4.flags & M_CUTOUT != 0); let mut o = Image::new(256, 256); for k in 0..4 { o.blit(&t, k % 2 * 128, k / 2 * 128) } o });
    } else {
        // native-resolution lit crops of everything requested
        sheet("crops", 4, 512, &|r| { let mut o = Image::new(512, 512); o.px.copy_from_slice(&r.5.px); o });
        for r in &res { let cut = r.4.flags & M_CUTOUT != 0; let mut o = Image::new(2060, 1024); for p in &mut o.px { *p = [20, 20, 24, 255] } o.blit(&opaque(img(&r.0, 1024), cut), 0, 0); o.blit(&lit(&r.0, &r.1, 1024, r.4), 1036, 0); o.save_png(&format!("{out}/{}.png", r.4.name)).unwrap() }
    }
}
