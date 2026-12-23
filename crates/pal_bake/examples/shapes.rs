//! Known shapes that prove the bake: a test plate (bump, dent, arrows), a sleeve with folds and stitching, a worn metal block. Writes shots/hero/.
use pal_bake::*;
use pal_bake::preview::*;
use pal_core::glam::*;
use pal_core::math::sdf;
use pal_core::mesh::*;

fn bump(p: Vec3) -> f32 { let b = 0.018 * (-((p.xy() - vec2(-0.12, 0.38)).length() / 0.045).powi(4)).exp(); let d = 0.018 * (-((p.xy() - vec2(0.12, 0.38)).length() / 0.045).powi(4)).exp(); b - d }
fn plate() -> Hero<'static> {
    // front faces -Z; u should run to the viewer's right or be rotated, never mirrored
    let slab = |x: f32, y: f32, w: f32, h: f32| bbox(vec3(w, h, 0.02), 0.0, 1).at(vec3(x, y, 0.0)); let arrows = |s: &Surf, o: &mut Px| { let q = s.q; let g = (q * 20.0).fract_gl(); if g.min_element() < 0.06 { o.col = vec3(0.25, 0.25, 0.28) } if s.n.z < -0.4 && s.p.xy().distance(vec2(0.0, 0.42)) < 0.09 { let l = s.p - vec3(0.0, 0.42, s.p.z); if l.dot(s.x) > 0.0 && l.dot(s.y).abs() < 0.006 { o.col = vec3(0.9, 0.15, 0.1) } if l.dot(s.y) > 0.0 && l.dot(s.x).abs() < 0.006 { o.col = vec3(0.1, 0.75, 0.2) } } };
    let mut h = Hero::new("hero_testplate", 1024).part(Part::new("plate", slab(0.0, 0.3, 0.5, 0.5), Src::field(|p| sdf::rbox(p, vec3(0.0, 0.3, 0.0), vec3(0.25, 0.25, 0.01), 0.0) - if p.z < 0.0 { bump(p) } else { 0.0 })).look(Look::new([0xc8c4b8, 0xe0805a], 0.55, 0.0).with(arrows)).reach(0.03));
    for (i, a) in [0.0f32, 0.6, 1.3, 2.4].into_iter().enumerate() { let ax = vec3(a.sin(), a.cos(), 0.0); // ridges run across the grain, so each tile must show them turned
        h = h.part(Part::new(&format!("tile{i}"), slab(-0.18 + i as f32 * 0.12, 0.62, 0.09, 0.09), Src::Own).grain(ax).look(Look::new([0xd05040u32, 0x40a060, 0x4060c0, 0xc0a040][i], 0.5, 0.0).with(|s, o| o.h += 0.001 * (s.q.y * 420.0).sin()))) }
    h
}
fn sleeve() -> Hero<'static> {
    let (a, b, c) = (vec3(-0.02, 0.62, 0.0), vec3(0.0, 0.34, 0.0), vec3(0.05, 0.08, -0.10)); let body = move |p: Vec3| sdf::su(sdf::cone(p, a, b, 0.075, 0.058), sdf::cone(p, b, c, 0.058, 0.046), 0.03);
    let mut f = sculpt::Folds::new(); f.bunch(b, a - c, 0.058, vec3(0.0, 0.0, -1.0), 5, 0.026, 0.011, 4).pull(vec3(0.05, 0.60, -0.05), vec3(-0.05, 0.42, -0.04), vec3(0.0, 0.05, 0.03), 4, 0.013, 0.008, 9).bunch(c + (b - c) * 0.2, b - c, 0.05, vec3(-0.5, 0.0, 1.0), 3, 0.022, 0.007, 11);
    let low = sdf_mesh(vec3(-0.12, 0.0, -0.2), vec3(0.14, 0.72, 0.12), 0.012, |p| (body(p) - 0.002).max(p.y - 0.62).max(0.09 - p.y), |_, _, _| {}).simplified(0.35, 0.01); let g = move |p: Vec3| if p.z > 0.0 { p.x - 0.02 * (p.y * 4.0).sin() - 0.01 } else { 1.0 }; let line = sculpt::contour(&low, &g).into_iter().filter(|l| l.len() > 6).collect();
    Hero::new("sleeve", 1024).ways(2).part(Part::new("cloth", low, Src::field(move |p| (body(p) - f.at(p)).max(p.y - 0.62).max(0.09 - p.y))).reach(0.02).seams(line, 0).look(Look::new([0x34466f, 0x9a5038], 0.88, 0.0).mottle(0.25, 0.12, 3).light(1.0).panel(move |p| p.y - 0.145, [0xe0603fu32, 0xe6dcc0], 0.86, 0.0, 0.0012).dirt(0x4a3a2c, 0.5).fade(0.9).weave(Weave::Twill, 0.0032, 0.55).sewn(vec![Stitch::felled([0xd8c8a0u32, 0xf0e8d0])])))
}
fn block() -> Hero<'static> {
    let f = |p: Vec3| { let b = sdf::rbox(p, vec3(0.0, 0.12, 0.0), vec3(0.16, 0.07, 0.06), 0.012); let cut = sdf::rbox(p, vec3(0.05, 0.12, -0.07), vec3(0.06, 0.035, 0.022), 0.006); let bolt = sdf::rbox(p, vec3(-0.10, 0.12, -0.06), vec3(0.018, 0.018, 0.010), 0.004); let ding = pal_core::math::fbm3(p * 26.0, 2, 3) * 0.004; sdf::su(sdf::ss(b, cut, 0.004), bolt, 0.004) + ding - 0.002 };
    let low = sdf_mesh(vec3(-0.2, 0.0, -0.12), vec3(0.2, 0.22, 0.12), 0.008, f, |_, _, _| {}).simplified(0.3, 0.004);
    Hero::new("block", 1024).part(Part::new("steel", low, Src::field(f)).reach(0.008).hard(70.0, 40.0).grain(Vec3::X).look(Look::new([0xe0a030], 0.52, 0.0).mottle(0.2, 0.08, 5).light(0.8).with(|s, o| { let q = vec2(-(s.p.x) + 0.02, s.p.y - 0.062) / 0.016; if s.n.z < -0.6 { let d = stencil("PL-07", q, 0.09); o.col = o.col.lerp(hex(0x26345a), cov(d * 0.016, s.px * 0.7) * 0.9) } }).grain(0.0016, 0.6, 2).wear(0xb4b0a6, 0.34, 0.95, 0.62, 8).dirt(0x35291e, 0.8)))
}
fn show(h: Hero, eye: Vec3, at: Vec3, fov: f32) -> Baked {
    let n = h.name.clone(); let b = h.bake(); println!("{n}: {}", b.stats); let v = |sun, mode, way| render(&b, &View { sun, mode, way, ..View::new(eye, at, fov, 700, 800) }); let s = vec3(0.55, 0.65, -0.55);
    row(&[v(s, 0, 0), v(s, 2, 0), v(Vec3::ZERO, 0, b.albedo.len() - 1)]).save_png(format!("shots/hero/{n}.png")).unwrap(); let t = |i: &pal_core::Image| if i.w > 1024 { half(i) } else { let mut o = pal_core::Image::new(i.w, i.h); o.blit(i, 0, 0); o }; row(&[t(&b.albedo[0]), t(&b.normal), t(&b.orm), t(&b.layout)]).save_png(format!("shots/hero/{n}_maps.png")).unwrap(); b
}
fn main() {
    std::fs::create_dir_all("shots/hero").unwrap();
    let b = show(plate(), vec3(0.15, 0.55, -1.2), vec3(0.0, 0.38, 0.0), 40.0); b.pack(60.0, vec![]).save(std::path::Path::new("shots/hero/hero_testplate.bin")).unwrap();
    show(sleeve(), vec3(0.25, 0.45, -0.95), vec3(0.0, 0.36, -0.02), 42.0); show(block(), vec3(0.18, 0.34, -0.55), vec3(0.0, 0.11, 0.0), 38.0);
}
