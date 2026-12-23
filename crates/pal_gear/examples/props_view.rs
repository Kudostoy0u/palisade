//! Art-review cameras for props: `props_view courier|drop|glider|chest|far`. PNGs go to shots/pal_gear/view_*.png.
use pal_core::mesh::sphere;
use pal_core::*;
use pal_preview::*;
fn get(n: &str) -> MeshData { let f = format!("gear/{n}"); let t = Rarity::Rare.color(); pal_gear::entries().into_iter().find(|e| e.0 == f).map(|e| e.1().0).unwrap_or_default().map(|v| if v.flags & 1 != 0 { for c in 0..3 { v.col[c] = (v.col[c] as u32 * t[c] as u32 / 255) as u8 } }) }
fn cam(m: &[MeshData], eye: Vec3, target: Vec3, fov: f32, size: (u32, u32), ground: bool) -> Image { render(m, &Shot { eye, target, fov_deg: fov, size, ground, transparent: false }) }
fn grid(ims: &[Image], cols: u32, name: &str) { let (w, h) = (ims[0].w, ims[0].h); let mut o = Image::new(w * cols, h * (ims.len() as u32).div_ceil(cols)); for (i, im) in ims.iter().enumerate() { o.blit(im, i as u32 % cols * w, i as u32 / cols * h) } let _ = o.save_png(format!("shots/pal_gear/view_{name}.png")); }
fn main() {
    let s = (900, 620); for a in std::env::args().skip(1) { match a.as_str() {
        "courier" => { let mut m = vec![get("courier")]; for (i, h) in pal_gear::COURIER_HUBS.iter().enumerate() { m.push(get("courier_rotor").ry(0.5 + i as f32 * 1.3).at(*h)) }
            m.push(sphere(0.12, 10).at(pal_gear::COURIER_RAMP).paint(Mat::Flat, [255, 0, 255])); let z = Vec3::ZERO;
            grid(&[cam(&m, vec3(-22.0, 9.0, -30.0), z, 36.0, s, false), cam(&m, vec3(20.0, 12.0, 30.0), z, 36.0, s, false), cam(&m, vec3(-14.0, -26.0, -20.0), z, 38.0, s, false), cam(&m, vec3(0.0, 0.0, -42.0), z, 34.0, s, false)], 2, "courier");
            grid(&[cam(&m, vec3(-7.0, 2.0, -17.0), vec3(0.0, 0.4, -7.5), 42.0, s, false), cam(&m, vec3(3.6, 0.6, 19.0), vec3(0.0, -0.3, 6.0), 40.0, s, false), cam(&m, vec3(0.6, 0.2, 8.6), vec3(-0.2, -0.4, -3.0), 62.0, s, false), cam(&m, vec3(14.0, 1.0, -7.0), vec3(3.0, 0.4, 0.5), 45.0, s, false)], 2, "courier_close"); }
        "drop" => { let m = [get("supply_crate"), get("supply_chute")]; grid(&[cam(&m, vec3(-9.0, 5.0, -13.0), vec3(0.0, 2.9, 0.0), 28.0, s, true), cam(&m, vec3(-3.0, 0.5, -4.0), vec3(0.0, 3.4, 0.0), 65.0, s, true), cam(&m, vec3(2.2, 2.2, -2.6), vec3(0.0, 0.8, 0.0), 40.0, s, true), cam(&m, vec3(-14.0, 14.0, 12.0), vec3(0.0, 3.0, 0.0), 24.0, s, true)], 2, "drop"); }
        "glider" => { let m = [get("glider")]; let t = vec3(0.0, 0.4, 0.0); grid(&[cam(&m, vec3(0.6, 1.5, 4.2), t, 42.0, s, false), cam(&m, vec3(-1.6, -2.0, 2.4), t, 52.0, s, false), cam(&m, vec3(0.0, 0.6, -5.0), t, 40.0, s, false), cam(&m, vec3(0.01, 5.2, 0.0), t, 42.0, s, false)], 2, "glider"); }
        "chest" => { let (c, o, b) = (get("chest_closed"), get("chest_open"), get("ammo_box")); let t = vec3(0.0, 0.35, 0.0); grid(&[cam(&[c.clone()], vec3(-1.1, 1.7, -2.4), t, 34.0, s, true), cam(&[o.clone()], vec3(-1.1, 1.7, -2.4), vec3(0.0, 0.5, 0.0), 34.0, s, true), cam(&[o], vec3(0.1, 1.9, -1.0), vec3(0.0, 0.4, 0.0), 50.0, s, true), cam(&[b.at(vec3(-0.8, 0.0, 0.0)), c.at(vec3(0.5, 0.0, 0.0))], vec3(0.5, 1.6, -4.0), vec3(-0.1, 0.35, 0.0), 32.0, s, true)], 2, "chest"); }
        // 40 m read test at a narrow field of view: automatic LODs above, hand-tuned LODs below
        "far" => { let names = ["chest_closed", "chest_open", "ammo_box", "supply_crate"]; let put = |i: usize, m: MeshData| m.ry(0.5).at(vec3(2.8 - i as f32 * 1.9, 0.0, 0.0)); let mut auto = vec![]; let mut hand = vec![];
            for (i, n) in names.iter().enumerate() { let mut reg = MeshRegistry::new(); let id = reg.add("m", get(n), vec![]); let a = reg.asset(id); let l = a.lod_dist.iter().position(|d| *d > 40.0).unwrap_or(0); auto.push(put(i, a.lods[l].clone()));
                if let Some(h) = pal_gear::props::lods(&format!("gear/{n}")) { println!("{n}: auto {:?} hand {:?}", a.lods.iter().map(|m| m.tris()).collect::<Vec<_>>(), h.iter().map(|m| (m.0.tris(), m.1)).collect::<Vec<_>>()); hand.push(put(i, h[l].0.clone())) } }
            let c = |m: &[MeshData]| cam(m, vec3(0.0, 4.0, -40.0), vec3(0.0, 0.55, 0.0), 6.0, (1500, 380), true); grid(&[c(&auto), c(&hand)], 1, "far"); }
        "lods" => { let mut ims = vec![]; for n in ["chest_closed", "chest_open", "ammo_box", "supply_crate", "courier", "glider", "supply_chute", "courier_rotor"] { if let Some(h) = pal_gear::props::lods(&format!("gear/{n}")) { let tint = Rarity::Rare.color(); let h: Vec<_> = h.into_iter().map(|(m, d)| (m.map(|v| if v.flags & 1 != 0 { for c in 0..3 { v.col[c] = (v.col[c] as u32 * tint[c] as u32 / 255) as u8 } }), d)).collect(); println!("{n}: {:?}", h.iter().map(|m| (m.0.tris(), m.1)).collect::<Vec<_>>()); for (m, _) in h { let (a, b) = m.bounds(); let c = (a + b) * 0.5; let r = (b - a).length() * 0.5; ims.push(cam(&[m], c + vec3(-0.75, 0.55, -1.0).normalize() * r * 4.2, c, 28.0, (600, 420), !matches!(n, "courier" | "glider" | "courier_rotor"))) } } } grid(&ims, 3, "lods"); }
        _ => eprintln!("unknown view {a}"),
    } }
}
