//! Bakes hero packs: `cargo run --release -p pal_bake --features character,gear,cloth --example bake -- --all` or names from key::PACKS, `--draft` for quick looks, `--list` for the parts.
//! Writes shots/hero/hero_<asset>_<key>.bin plus PNG sheets.
use pal_bake::*;
use pal_bake::preview::*;
use pal_core::glam::*;
use pal_bake::noise::{fbm2, fbm3, noise2, noise3};
use pal_core::math::{hash2, lerp, saturate, smoothstep};
use pal_core::mesh::*;
use pal_core::{Image, Mat};
use std::path::Path;
#[cfg(feature = "gear")] #[path = "../../pal_gear/bake/guns.rs"] mod guns;
#[cfg(feature = "character")] #[path = "../bake/outfit_0.rs"] mod outfit_0;

#[cfg(feature = "gear")]
fn pickaxe() -> (Hero<'static>, String) {
    let mut h = Hero::new("gear/pickaxe", 2048);
    let ink = 0x26345a; let coral = 0xe4603f; let cream = 0xefe3c8;
    for p in pal_gear::guns::pickaxe::sculpt() {
        let own = || Look::mesh(vec![], 0.6, 0.0);
        let look = match p.kind {
            "timber" => Look::new(0x8a5c34, 0.62, 0.0).mottle(0.35, 0.16, 4).timber(0x4c2c18, 0.8, 6).light(0.85).wear(0xc79a66, 0.5, 0.0, 0.45, 3).dirt(0x2e2018, 0.7),
            "leather" => Look::new(0x5a3a2c, 0.66, 0.0).mottle(0.4, 0.05, 7).hide(0.0120, 0.7).light(0.9).with(|s, o| { let t = smoothstep(-0.09, -0.03, s.p.y) * smoothstep(0.10, 0.03, s.p.y); let n = fbm3(s.p * 40.0, 2, 9); let k = t * (0.65 + 0.35 * smoothstep(0.35, 0.65, n)); o.h *= 1.0 - 0.85 * t; o.rough -= 0.22 * k; o.col = o.col.lerp(hex(0x3f271d), 0.62 * k) }).wear(0xa8764e, 0.5, 0.0, 0.5, 5).dirt(0x20160f, 0.8),
            "cord" => own().light(0.9).weave(Weave::Twill, 0.0022, 0.8).fade(0.5).dirt(0x3a2a1c, 0.8),
            "enamel" if p.name == "band" => Look::new(cream, 0.42, 0.0).with(move |s, o| { let y = (s.p.y - 0.118) / 0.029; o.col = if y < 3.0 { hex(coral) } else if y < 4.0 { hex(cream) } else { hex(ink) }; let e = [0.0f32, 3.0, 4.0, 5.0].iter().map(|k| (y - k).abs() * 0.029).fold(1.0, f32::min); let g = (-(e / 0.0012).powi(2)).exp(); o.col = tint(o.col, -0.5 * g); o.h -= 0.0002 * g }).mottle(0.30, 0.04, 3).light(0.9).scuffs(0xf2c0a0, 0.030, 0.8, 5).with(|s, o| { let n = fbm3(s.p * 70.0, 3, 4); let t = smoothstep(0.128 + 0.014 * n, 0.118 + 0.006 * n, s.p.y); o.col = o.col.lerp(hex(0x8a8478), t * smoothstep(0.42, 0.52, n)); o.rough += 0.2 * t }).with(|s, o| { let n = fbm3(s.p * 45.0, 3, 14); let t = smoothstep(0.175, 0.112, s.p.y + (n - 0.5) * 0.05); o.col = o.col.lerp(hex(0x8c3a2a), 0.55 * t); o.rough += 0.12 * t }).wear(0xa09a90, 0.40, 0.85, 0.5, 12).dirt(0x2c211a, 0.7),
            "enamel" => own().mottle(0.2, 0.04, 3).light(0.8).chips(0x8f949a, 0.36, 0.9, 0.34, 12).dirt(0x2a211b, 0.8),
            "cast" => Look::new(0xc98422, 0.50, 0.05).mottle(0.35, 0.07, 5).grain(0.0013, 0.5, 2).light(0.9).wear(0xbdbbb2, 0.32, 0.95, 0.52, 8).dirt(0x33241a, 0.9),
            // forge scale is an oxide: dark, warm and barely metallic; bright only where it was ground or knocks on stone
            "forged" if p.name == "blade" => Look::new(0x3d3834, 0.58, 0.30).mottle(0.55, 0.05, 5).hammered(0.013, 0.00022, 3).light(0.8).with(|s, o| { let f = s.p.z.abs(); let n = fbm2(vec2(s.p.x * 420.0, f * 22.0), 3, 31) - 0.5; let t = smoothstep(0.246, 0.284, f + n * 0.07) * 0.95; o.col = o.col.lerp(hex(0xc9c3b6) * (0.92 + 0.3 * n), t); o.rough = lerp(o.rough, 0.36 + 0.2 * n, t); o.metal = lerp(o.metal, 1.0, t); o.h -= 0.00005 * t }).wear(0xdedacf, 0.26, 1.0, 0.72, 8).dirt(0x231c17, 0.8),
            "forged" => Look::new(0x7b7d7c, 0.50, 0.85).mottle(0.5, 0.06, 5).hammered(0.013, 0.00022, 3).light(0.8).brushed(0.35, 9).scuffs(0xaeb0ac, 0.05, 0.6, 3).wear(0xd6d9d6, 0.25, 1.0, 0.58, 8).dirt(0x2b241f, 0.7),
            "steel_edge" => Look::new(0xdad4c8, 0.32, 1.0).mottle(0.25, 0.05, 5).brushed(1.0, 4).light(0.6).wear(0xdfe4e4, 0.20, 1.0, 0.55, 8).dirt(0x3b332c, 0.6),
            "tag" => { let (lo, hi) = p.low.bounds(); let c = (lo + hi) * 0.5; let e = hi - lo; let u = e.y.max(e.z) * 0.9; Look::new(0xefe3c8, 0.45, 0.0).with(move |s, o| { if s.n.x.abs() < 0.6 { return } let q = vec2(-(s.p.z - c.z) * s.n.x.signum(), s.p.y - c.y) / u; let i = ((q.y + 0.5) * 9.0).round().clamp(1.0, 8.0); let ty = (q.y + 0.5 - i / 9.0).abs() - 0.012; let len = if i as i32 % 4 == 0 { 0.30 } else { 0.17 }; let tick = ty.max(-0.5 * e.z / u + 0.06 - q.x).max(q.x + 0.5 * e.z / u - 0.06 - len) * u; let k = cov(tick, s.px * 0.7); let band = cov((q.y + 0.30) * u, s.px * 0.7); o.col = o.col.lerp(hex(coral), band).lerp(hex(0x26345a), k); o.h -= 0.0003 * k }).light(0.7) }.wear(0xb9b2a4, 0.4, 0.6, 0.5, 2).dirt(0x2c241c, 0.7),
            _ => Look::new(0x9a9f9f, 0.36, 0.95).mottle(0.3, 0.03, 5).brushed(0.6, 4).light(0.7).wear(0xc6ccce, 0.25, 1.0, 0.5, 8).dirt(0x2a221c, 0.9),
        };
        let d = match p.kind { "timber" => 0.85, "leather" | "cast" => 1.0, "tag" => 2.0, _ => 1.1 };
        h = h.part(Part::new(p.name, p.low, Src::Mesh(p.high)).look(look).density(d).reach(0.006).hard(60.0, 38.0).grain(Vec3::Y).no_shade_from(match p.name { "blade" => &["bit"], "bit" => &["blade"], _ => &[] }));
    }
    (h, "pickaxe_0".into())
}

fn sheet(b: &Baked, asset: &str) {
    let (lo, hi) = b.mesh.bounds(); let c = (lo + hi) * 0.5; let r = (hi - lo).length() * 0.5; let sun = vec3(0.5, 0.62, -0.6); let held = !asset.starts_with("outfit");
    let v = |d: Vec3, at: Vec3, dist: f32, fov: f32, mode: u32, sun: Vec3| render(b, &View { sun, mode, ..View::new(at + d.normalize() * dist, at, fov, 720, 960) });
    if asset.starts_with("cape") { let sb = vec3(-0.5, 0.62, 0.6); row(&[v(vec3(0.0, 0.0, 1.0), c, r * 2.6, 48.0, 0, sb), v(vec3(0.0, 0.0, 1.0), c - Vec3::Y * r * 0.45, r * 1.1, 48.0, 0, sb), v(vec3(0.0, 0.0, -1.0), c, r * 2.6, 48.0, 0, sun)]).save_png(format!("shots/hero/{asset}.png")).unwrap() } else if held { row(&[v(vec3(1.0, 0.15, -0.35), c, r * 2.5, 48.0, 0, sun), v(vec3(1.0, 0.15, -0.35), c, r * 2.5, 48.0, 2, sun), v(vec3(-1.0, 0.25, -0.5), c, r * 2.5, 48.0, 0, vec3(-0.5, 0.6, -0.6)), v(vec3(1.0, 0.15, -0.35), c, r * 2.5, 48.0, 0, Vec3::ZERO)]).save_png(format!("shots/hero/{asset}.png")).unwrap();
        let hd = if asset.starts_with("pick") { vec3(0.0, hi.y - 0.12, 0.0) } else { c }; row(&[v(vec3(1.0, 0.25, -0.5), hd, 0.55, 40.0, 0, sun), v(vec3(-0.8, 0.4, -0.7), hd, 0.55, 40.0, 0, vec3(-0.5, 0.6, -0.6)), v(vec3(1.0, 0.1, -0.2), vec3(0.0, 0.05, 0.0), 0.45, 40.0, 0, sun)]).save_png(format!("shots/hero/{asset}_near.png")).unwrap(); if asset.starts_with("pick") { let tip = vec3(0.0, hi.y - 0.15, lo.z + 0.10); row(&[v(vec3(0.15, 0.30, -1.0), tip, 0.62, 40.0, 0, sun), v(vec3(0.9, 0.7, -0.6), tip, 0.50, 40.0, 0, sun), v(vec3(0.15, 0.30, -1.0), tip, 0.62, 40.0, 2, sun)]).save_png(format!("shots/hero/{asset}_blade.png")).unwrap() } }
    else { let shade = Vec3::ZERO; let mid = vec3(0.0, 0.95, 0.0); let up = vec3(0.0, 1.42, 0.0); let (f, bk) = (vec3(0.45, 0.12, -1.0), vec3(-0.4, 0.15, 1.0)); let sb = vec3(-0.5, 0.62, 0.6);
        row(&[v(f, mid, 3.1, 40.0, 2, sun), v(bk, mid, 3.1, 40.0, 2, sb), v(f, up, 1.15, 40.0, 2, sun)]).save_png(format!("shots/hero/{asset}_clay.png")).unwrap();
        row(&[v(f, mid, 3.1, 40.0, 0, sun), v(bk, mid, 3.1, 40.0, 0, sb), v(f, mid, 3.1, 40.0, 0, shade)]).save_png(format!("shots/hero/{asset}.png")).unwrap(); row(&[v(f, up, 1.15, 40.0, 0, sun), v(bk, up, 1.15, 40.0, 0, sb), v(f, vec3(0.0, 0.45, 0.0), 1.2, 44.0, 0, sun)]).save_png(format!("shots/hero/{asset}_near.png")).unwrap();
        row(&[v(vec3(0.35, 0.02, -1.0), vec3(0.0, 1.68, 0.0), 0.62, 32.0, 0, sun), v(vec3(1.0, 0.1, -0.5), vec3(0.28, 1.42, 0.0), 0.75, 36.0, 0, sun), v(f, vec3(0.0, 1.05, -0.1), 0.7, 40.0, 0, sun)]).save_png(format!("shots/hero/{asset}_detail.png")).unwrap();
        let calf = vec3(0.0, 0.25, 0.0); let bd = vec3(0.0, 0.10, 1.0); let side = vec3(0.85, 0.45, -0.10); row(&[v(bd, calf, 1.0, 34.0, 0, side), v(bd, calf, 1.0, 34.0, 1, side), v(bd, calf, 1.0, 34.0, 0, shade)]).save_png(format!("shots/hero/{asset}_calf.png")).unwrap();
        let nk = vec3(-0.03, 1.58, 0.05); let b1 = vec3(-0.35, 0.05, 1.0); row(&[v(b1, nk, 0.55, 30.0, 0, vec3(-0.5, 0.6, 0.6)), v(b1, nk, 0.55, 30.0, 3, sb), v(vec3(0.10, 0.02, -1.0), vec3(0.0, 1.70, 0.0), 0.50, 30.0, 0, sun)]).save_png(format!("shots/hero/{asset}_neck.png")).unwrap() }
    if b.albedo.len() > 1 { let at = if held { c } else { vec3(0.0, 0.95, 0.0) }; let w = |way| render(b, &View { sun, way, ..View::new(at + vec3(0.45, 0.12, -1.0).normalize() * 3.1, at, 40.0, 720, 960) }); row(&[w(0), w(1)]).save_png(format!("shots/hero/{asset}_ways.png")).unwrap() }
    let t = |i: &Image| half(i); row(&[t(&b.albedo[0]), t(&b.normal), t(&b.orm), t(&b.layout)]).save_png(format!("shots/hero/{asset}_maps.png")).unwrap();
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let has = |s: &str| a.iter().any(|x| x == s); std::fs::create_dir_all("shots/hero").unwrap(); let list = has("--list"); let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for (asset, _) in key::PACKS.iter().chain(key::LATER) { let later = key::LATER.iter().any(|l| l.0 == *asset); if (later || !has("--all")) && !has(asset) { continue } let t = std::time::Instant::now(); let (mut h, name): (Hero, String) = match *asset {
            #[cfg(feature = "character")] "outfit_0" => outfit_0::outfit(list),
            #[cfg(all(feature = "character", feature = "cloth"))] "cape_0" => (outfit_0::survey_cape(), "cape_0".into()),
            #[cfg(feature = "gear")] "pickaxe_0" => pickaxe(),
            #[cfg(feature = "gear")] gun if guns::hero(gun).is_some() => (guns::hero(gun).unwrap(), gun.to_string()),
            _ => { println!("{asset}: skipped, build with --features character,gear,cloth"); continue } }; let g = t.elapsed().as_secs_f32(); if list || h.parts.is_empty() { continue } if has("--draft") { h = h.draft() }
        let b = h.bake(); println!("{name}: sculpt {g:.1}s; {}", b.stats); let j = seam_jump(&b); println!("    light jump at chart borders: median {:.1}, 95% {:.1}, worst {:.1} degrees at {:.3}", j.0, j.1, j.2, j.3); #[cfg(feature = "character")] outfit_0::means(); sheet(&b, &name); let near = 11.0; let f = format!("shots/hero/{}", key::file_name(asset, key::key(&crates, asset))); b.pack(near, vec![]).save(Path::new(&f)).unwrap(); println!("wrote {f}") }
}
