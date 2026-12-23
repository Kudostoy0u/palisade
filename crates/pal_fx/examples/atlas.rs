//! Bakes the atlas and an inspection sheet (left half over dark, right half over grass green): shots/pal_fx/atlas*.png
use pal_core::*;
fn main() {
    let t = std::time::Instant::now(); let im = pal_fx::atlas::build(); println!("atlas {:.0} ms", t.elapsed().as_secs_f32() * 1e3);
    im.save_png("shots/pal_fx/atlas.png").expect("write");
    for (name, bg) in [("dark", [38.0f32, 42.0, 52.0]), ("grass", [118.0, 142.0, 92.0])] { let mut o = im.clone(); for (i, p) in o.px.iter_mut().enumerate() { let (x, y) = (i as u32 % im.w, i as u32 / im.w); let a = p[3] as f32 / 255.0; let g = if x % 256 == 0 || y % 256 == 0 { 40.0 } else { 0.0 }; for k in 0..3 { p[k] = (p[k] as f32 * a + bg[k] * (1.0 - a) + g).min(255.0) as u8 } p[3] = 255 }
        let mut h = Image::new(1024, 1024); for y in 0..1024u32 { for x in 0..1024u32 { let mut s = [0u32; 3]; for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let q = o.px[((y * 2 + dy) * 2048 + x * 2 + dx) as usize]; for k in 0..3 { s[k] += q[k] as u32 } } h.px[(y * 1024 + x) as usize] = [(s[0] / 4) as u8, (s[1] / 4) as u8, (s[2] / 4) as u8, 255] } } h.save_png(format!("shots/pal_fx/atlas_{name}.png")).expect("write") }
}
