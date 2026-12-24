//! `fish_view all` = the catch at one scale, at rest on the ground, and as 64 px pictures. `fish_view rod` = tide rod side, reel, 64 px.
//! `fish_view side name..` = big single views. `fish_view lods name..` = LOD strip at equal size, and each LOD at its switch distance. Names omit `gear/`.
use pal_core::*;
use pal_preview::*;
const FISH: [&str; 7] = ["fish_sprat", "fish_dab", "fish_bream", "fish_brass", "fish_wireling", "fish_char", "fish_perch"];
const DIR: &str = "shots/pal_gear";
fn build(n: &str) -> MeshData { let full = format!("gear/{n}"); pal_gear::fish::list().into_iter().find(|e| e.0 == full).map(|e| e.1().0).unwrap_or_default() }
fn cam(eye: Vec3, target: Vec3, fov: f32, size: (u32, u32), ground: bool, clear: bool) -> Shot { Shot { eye, target, fov_deg: fov, size, ground, transparent: clear } }
fn save(o: &Image, n: &str) { let p = format!("{DIR}/{n}.png"); match o.save_png(&p) { Ok(()) => println!("{p}"), Err(e) => println!("{p}: {e}") } }
/// Seen from its right side (yaw 90 = straight), framed on its length.
fn look(m: &MeshData, yaw: f32, pitch: f32, k: f32, size: (u32, u32)) -> Image { let (a, b) = m.bounds(); let c = (a + b) * 0.5; let r = (b - a).length() * 0.5; let (y, p) = (yaw.to_radians(), pitch.to_radians()); render(std::slice::from_ref(m), &cam(c + vec3(y.sin() * p.cos(), p.sin(), -y.cos() * p.cos()) * r * k, c, 20.0, size, false, false)) }
/// Item picture: 64 px on a tile, colour and grey, each at true size and enlarged.
fn icons(o: &mut Image, m: &MeshData, x0: u32, y0: u32, roll: f32) {
    let (lo, hi) = m.bounds(); let c = m.clone().at(-(lo + hi) * 0.5); let d = vec3(0.93, 0.24, -0.28).normalize(); let r = (hi - lo).length() * 0.5; let c = c.rx(roll); let im = render(&[c], &cam(d * r * 5.9, Vec3::ZERO, 20.0, (512, 512), false, true));
    for y in 0..64u32 { for x in 0..64u32 { let mut q = [0u32; 4]; for j in 0..8 { for k in 0..8 { let p = im.px[((y * 8 + j) * 512 + x * 8 + k) as usize]; for z in 0..3 { q[z] += p[z] as u32 * p[3] as u32 / 255 } q[3] += p[3] as u32 } }
        let al = q[3] / 64; let bg = [61u32, 174, 234]; let c: [u32; 3] = std::array::from_fn(|z| (q[z] / 64 + bg[z] * (255 - al) / 255).min(255)); let g = (c[0] * 54 + c[1] * 183 + c[2] * 19) / 256;
        for (i, c) in [c, [g; 3]].into_iter().enumerate() { let px = [c[0] as u8, c[1] as u8, c[2] as u8, 255]; let mut put = |x: u32, y: u32| { let k = (y * o.w + x) as usize; if let Some(p) = o.px.get_mut(k) { *p = px } }; for j in 0..3 { for k in 0..3 { put(x0 + i as u32 * 200 + x * 3 + k, y0 + y * 3 + j) } } put(x0 + 410 + i as u32 * 72 + x, y0 + 64 + y) } } }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(|s| s.as_str()).unwrap_or("all") {
        "side" => for n in &a[1..] { let m = build(n); println!("{n}: {} tris", m.tris()); let mut o = Image::new(1800, 1500); o.blit(&look(&m, 90.0, 0.0, 5.0, (1800, 800)), 0, 0); o.blit(&look(&m, 40.0, 18.0, 5.2, (900, 700)), 0, 800); o.blit(&look(&m, 90.0, 78.0, 5.6, (900, 700)), 900, 800); save(&o, &format!("{n}_side")) },
        "head" => for n in &a[1..] { let m = build(n); let (lo, hi) = m.bounds(); let l = hi.z - lo.z; let c = vec3((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, lo.z + l * 0.17); let mut o = Image::new(1600, 700); for (i, d) in [vec3(1.0, 0.1, -0.25), vec3(0.55, 0.35, -1.0)].into_iter().enumerate() { o.blit(&render(std::slice::from_ref(&m), &cam(c + d.normalize() * l * 1.35, c, 20.0, (800, 700), false, false)), i as u32 * 800, 0) } save(&o, &format!("{n}_head")) },
        "lods" => for n in &a[1..] { let l = pal_gear::tk::part_lods(&build(n)); let mut o = Image::new(700 * l.len() as u32, 900); for (i, (m, d)) in l.iter().enumerate() { println!("{n} lod{i}: {} tris to {d:.0} m", m.tris()); o.blit(&look(m, 65.0, 12.0, 5.2, (700, 450)), i as u32 * 700, 0);
            // as seen at the distance where this LOD starts, game lens, 3x enlarged
            let at = if i == 0 { 3.0 } else { l[i - 1].1 }; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; let im = render(std::slice::from_ref(m), &cam(c + vec3(0.9, 0.25, -0.4).normalize() * at, c, 60.0 * 150.0 / 1440.0, (233, 150), false, false)); for y in 0..450 { for x in 0..699 { o.px[((450 + y) * o.w + i as u32 * 700 + x) as usize] = im.px[((y / 3) * 233 + x / 3) as usize] } } } save(&o, &format!("{n}_lods")) },
        "rod" => { let m = build("tide_rod"); println!("tide_rod: {} tris", m.tris()); let mut o = Image::new(1800, 1560); o.px.fill([44, 50, 62, 255]); let c = vec3(0.0, 0.05, -0.64); o.blit(&render(std::slice::from_ref(&m), &cam(c + Vec3::X * 12.0, c, 2.45, (1800, 420), false, false)), 0, 0);
            let r = vec3(0.0, 0.055, -0.13); o.blit(&render(std::slice::from_ref(&m), &cam(r + vec3(0.8, 0.18, -0.12).normalize() * 1.1, r, 16.0, (900, 620), false, false)), 0, 420); o.blit(&render(std::slice::from_ref(&m), &cam(r + vec3(-0.45, 0.42, 0.75).normalize() * 1.1, r, 16.0, (900, 620), false, false)), 900, 420);
            let t = vec3(0.0, 0.05, -0.80); o.blit(&render(std::slice::from_ref(&m), &cam(t + vec3(0.8, 0.35, 0.5).normalize() * 1.5, t, 16.0, (1100, 520), false, false)), 0, 1040); icons(&mut o, &m, 1130, 1060, 0.72); save(&o, "tide_rod") }
        _ => { let ms: Vec<MeshData> = FISH.iter().map(|n| build(n)).collect(); let mut o = Image::new(1800, 2020); o.px.fill([44, 50, 62, 255]);
            // one scale, side on: 1 px = 1 mm
            let put = [(0usize, 0.66f32, 0.60f32), (1, 0.12, 0.60), (6, 0.12, 0.30), (3, 0.66, 0.31), (2, 1.24, 0.44), (5, 0.36, 0.07), (4, 1.10, 0.09)]; let wall: Vec<MeshData> = put.iter().map(|(i, x, y)| { let (a, b) = ms[*i].bounds(); ms[*i].clone().at(vec3(-(a.x + b.x) * 0.5, y - (a.y + b.y) * 0.5, -x - b.z)) }).collect();
            let c = vec3(0.0, 0.36, -0.90); let fov = (0.40f32 / 20.0).atan().to_degrees() * 2.0; o.blit(&render(&wall, &cam(c + Vec3::X * 20.0, c, fov, (1800, 800), false, false)), 0, 0);
            // lying on the ground, seen from standing height about 3 m away
            let floor: Vec<MeshData> = FISH.iter().zip(&ms).enumerate().filter_map(|(i, (n, m))| { let t = pal_gear::fish::fish_rest(&format!("gear/{n}"))?; Some(m.clone().transform(Mat4::from_translation(vec3((i as f32 - 3.0) * 0.36, 0.0, 0.0)) * Mat4::from_rotation_y(0.35) * t)) }).collect(); o.blit(&render(&floor, &cam(vec3(0.0, 1.65, 2.6), vec3(0.0, 0.0, 0.0), 16.0, (1800, 600), true, false)), 0, 800);
            for (i, m) in ms.iter().enumerate() { println!("{}: {} tris", FISH[i], m.tris()); icons(&mut o, m, 10 + (i as u32 % 3) * 590, 1410 + (i as u32 / 3) * 205, 0.55) } save(&o, "fish_all") }
    }
}
