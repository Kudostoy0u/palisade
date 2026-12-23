//! `gear` = register timing + table. `gear turn name..` = 2x2 turnaround. `gear side name..` = big orthographic-ish side views.
//! `gear lods name..` = LOD strip. `gear sheet [prefix]` = contact sheet. Names omit `gear/`. TINT=0..4 picks a rarity (default 2).
use pal_core::*;
use pal_preview::*;
fn tinted(m: &MeshData) -> MeshData { let r = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary][std::env::var("TINT").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(2).min(4)].color();
    m.clone().map(|v| if v.flags & 1 != 0 { for c in 0..3 { v.col[c] = (v.col[c] as u32 * r[c] as u32 / 255) as u8 } }) }
fn build(n: &str) -> MeshData { let full = format!("gear/{n}"); match pal_gear::entries().into_iter().find(|e| e.0 == full) { Some(e) => tinted(&e.1().0), None => { eprintln!("no mesh {full}"); std::process::exit(1) } } }
fn view(m: &MeshData, yaw: f32, pitch: f32, k: f32, size: (u32, u32)) -> Image { let (a, b) = m.bounds(); let c = (a + b) * 0.5; let r = (b - a).length() * 0.5; let d = vec3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()); render(std::slice::from_ref(m), &Shot { eye: c + d * r * k, target: c, fov_deg: 20.0, size, ground: a.y > -0.02, transparent: false }) }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let dir = "shots/pal_gear"; let mode = a.first().map(|s| s.as_str()).unwrap_or("");
    match mode {
        "turn" => for n in &a[1..] { let m = build(n); println!("{n}: {} tris {} verts {:?}", m.tris(), m.verts.len(), m.bounds()); turnaround(&m, &format!("{dir}/{n}_turn.png")) },
        // right side (as the player camera sees it), left 3/4 front, rear 3/4 over the shoulder
        "side" => for n in &a[1..] { let m = build(n); println!("{n}: {} tris {} verts {:?}", m.tris(), m.verts.len(), m.bounds()); let mut o = Image::new(1500, 1100); let (lo, hi) = m.bounds(); let e = hi - lo; let k0 = (e.y * 0.56).max(e.z * 0.56 * 550.0 / 1500.0) / (0.17633 * e.length() * 0.5) + e.x / e.length();
            o.blit(&view(&m, -1.5708, 0.0, k0, (1500, 550)), 0, 0); o.blit(&view(&m, 0.75, 0.3, 4.3 * (e.y / e.z.max(0.01)).clamp(1.0, 1.75), (750, 550)), 0, 550); o.blit(&view(&m, -2.5, 0.45, 4.3 * (e.y / e.z.max(0.01)).clamp(1.0, 1.75), (750, 550)), 750, 550); let _ = o.save_png(format!("{dir}/{n}_side.png")); },
        // third person hip view, ADS view, 64 px icon (x4) and black silhouette at 64 px (x4), as the game frames them
        "ctx" => for n in &a[1..] { let m = build(n); println!("ctx {n}: {} tris", m.tris()); let mut o = Image::new(1640, 520); let gun = |m: &MeshData| m.clone().at(vec3(0.17, 1.40, -0.36)); let body = |c: u32| { let p = |r: f32, h: f32, y: f32, x: f32| pal_core::mesh::cylinder(r, r * 1.12, h, 16, r * 0.4).at(vec3(x, y, 0.0)).paint(Mat::Fabric, pal_core::mesh::rgb(c)); p(0.17, 0.55, 0.95, 0.0).with(p(0.10, 0.24, 1.58, 0.0)).with(p(0.085, 0.95, 0.0, -0.1)).with(p(0.085, 0.95, 0.0, 0.1)) };
            let shot = |eye: Vec3, target: Vec3, fov: f32| render(&[gun(&m), body(0x7A5A48)], &Shot { eye, target, fov_deg: fov, size: (560, 520), ground: true, transparent: false });
            o.blit(&shot(vec3(0.62, 1.82, 3.4), vec3(0.25, 1.30, -0.4), 17.0), 0, 0); o.blit(&shot(vec3(0.62, 1.72, 1.6), vec3(0.22, 1.42, -0.5), 24.0), 560, 0);
            let long = !matches!(n.as_str(), "pistol") || n == "pickaxe"; let (lo, hi) = m.bounds(); let r = (hi - lo).length() * 0.5; let mut c = m.clone().at(-(lo + hi) * 0.5); let look = if long { c = c.rx(0.42); vec3(0.94, 0.22, -0.26) } else { vec3(0.55, 0.45, -0.75) }.normalize();
            for (i, dark) in [false, true].into_iter().enumerate() { let c = if dark { c.clone().map(|v| { v.col = [0, 0, 0, 0]; v.emis = 0; v.flags = 0; v.mat = Mat::Flat as u8; }) } else { c.clone() }; let im = render(&[c], &Shot { eye: look * r * 5.9, target: Vec3::ZERO, fov_deg: 20.0, size: (512, 512), ground: false, transparent: true });
                for y in 0..64u32 { for x in 0..64u32 { let mut q = [0u32; 4]; for j in 0..8 { for k in 0..8 { let p = im.px[((y * 8 + j) * 512 + x * 8 + k) as usize]; for z in 0..3 { q[z] += if dark { 0 } else { p[z] as u32 } * p[3] as u32 / 255; } q[3] += p[3] as u32; } } let al = q[3] / 64; let bg = if dark { [225u32, 228, 230] } else { [30, 40, 64] }; let px = std::array::from_fn(|z| if z == 3 { 255 } else { (q[z] / 64 + bg[z] * (255 - al) / 255).min(255) as u8 });
                    for j in 0..4 { for k in 0..4 { o.px[((i as u32 * 260 + y * 4 + j) * 1640 + 1130 + x * 4 + k) as usize] = px } } o.px[((i as u32 * 260 + y + 90) * 1640 + 1430 + x) as usize] = px } } } let p = format!("{dir}/{n}_ctx.png"); match o.save_png(&p) { Ok(()) => println!("{p}"), Err(e) => println!("{p}: {e}") }; },
        "lods" => { let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); for n in &a[1..] { let Some(id) = reg.get(&format!("gear/{n}")) else { continue }; let s = reg.asset(id); let mut o = Image::new(700 * s.lods.len() as u32, 500); for (i, l) in s.lods.iter().enumerate() { println!("{n} lod{i}: {} tris to {:.0} m", l.tris(), s.lod_dist[i]); o.blit(&view(&tinted(l), 0.9, 0.25, 4.3, (700, 500)), i as u32 * 700, 0) } let _ = o.save_png(format!("{dir}/{n}_lods.png")); } }
        // last LOD of everything at once: silhouettes must survive
        "far" => { let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); let ms: Vec<MeshData> = reg.meshes.iter().filter_map(|m| m.lods.last()).map(tinted).collect(); sheet(&ms.iter().collect::<Vec<_>>(), 7, &format!("{dir}/far.png")) }
        "sheet" => { let p = format!("gear/{}", a.get(1).map(|s| s.as_str()).unwrap_or("")); let ms: Vec<MeshData> = pal_gear::entries().iter().filter(|e| e.0.starts_with(&p)).map(|e| tinted(&e.1().0)).collect(); sheet(&ms.iter().collect::<Vec<_>>(), 6, &format!("{dir}/sheet.png")) }
        _ => { let t = std::time::Instant::now(); let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); let el = t.elapsed();
            for m in &reg.meshes { let s = m.max - m.min; println!("{:22} {:?} size {:.2}x{:.2}x{:.2} shapes {}", m.name, m.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), s.x, s.y, s.z, m.shapes.len()) }
            for k in ItemKind::ALL { assert!(reg.get(k.mesh_name()).is_some(), "{k:?} missing") } println!("{} meshes, register {:.2} s", reg.meshes.len(), el.as_secs_f32()) }
    }
}
