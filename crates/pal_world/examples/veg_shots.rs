//! Vegetation review renders: `cargo run -p pal_world --example veg_shots -- [filter]`. Spots are found from the generated world, not fixed coordinates.
//! `-- at x z yaw_deg pitch_deg` = eye-height view, `-- bird x z radius yaw_deg` = 3/4 view, `-- map` = dot map of everything scattered.
use pal_core::*;
use pal_world::*;
use veg::{class, Class};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let f = |i: usize| a.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0); let reg = proxy::dev_registry(); let t = std::time::Instant::now(); let (w, tm, _) = generate_timed(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64), &reg);
    println!("world {:.0} ms {:?}", t.elapsed().as_secs_f32() * 1000.0, tm.0); let name = |o: &WorldObject| reg.asset(o.mesh).name.clone();
    let mut n = std::collections::BTreeMap::new(); for o in &w.objects { if let Some(c) = class(&name(o)) { *n.entry(format!("{c:?}")).or_insert(0) += 1 } } println!("nature {:?} total {}", n, n.values().sum::<i32>());
    let save = |im: Image, s: &str| { im.save_png(format!("shots/pal_world/veg_{s}.png")).unwrap(); println!("shots/pal_world/veg_{s}.png") }; let (sz, bz) = ((1280, 760), (1280, 860));
    match a.first().map(|s| s.as_str()) {
        Some("at") => return save(debug::street(&w, &reg, vec2(f(1), f(2)), f(3).to_radians(), f(4).to_radians(), sz), "at"),
        Some("bird") => return save(debug::birds_eye(&w, &reg, vec2(f(1), f(2)), f(3).max(20.0), f(4).to_radians(), bz), "bird"),
        // closest view of the tallest exposed cliff walls: `-- walls`
        Some("walls") => { let mut c: Vec<&WorldObject> = w.objects.iter().filter(|o| name(o).contains("cliff_")).collect(); c.sort_by(|a, b| b.scale.total_cmp(&a.scale)); let mut done: Vec<Vec3> = vec![]; for o in c { if done.len() == 6 { break } if done.iter().any(|d| d.distance(o.pos) < 250.0) { continue } done.push(o.pos); let d = o.rot * -Vec3::Z; let t = o.pos + Vec3::Y * 6.0; let e = t + vec3(d.x, 0.0, d.z).normalize() * 34.0 + vec3(-d.z, 0.0, d.x) * 14.0; let e = if hf_(&w, e) > e.y + 2.0 { t + vec3(d.x, 0.2, d.z) * 40.0 } else { e }; let e = vec3(e.x, (w.terrain.hf.height(e.x, e.z).max(0.0) + 3.0).max(t.y - 4.0), e.z); println!("wall {} {} scale {:.2}", name(o), o.pos, o.scale); save(debug::view(&w, &reg, e, t, 60.0, sz, 110.0), &format!("wall{}", done.len())) } return }
        // up close with the densest patches of one small plant: `-- flora flowers_b`
        Some("flora") => { let k = a.get(1).cloned().unwrap_or_else(|| "flowers_b".into()); let v: Vec<Vec3> = w.objects.iter().filter(|o| name(o).ends_with(&k)).map(|o| o.pos).collect(); let mut s: Vec<(usize, Vec3)> = v.iter().step_by(3).map(|p| (v.iter().filter(|q| q.distance(*p) < 3.5).count(), *p)).collect(); s.sort_by_key(|x| std::cmp::Reverse(x.0)); let mut done: Vec<Vec3> = vec![];
            for (n, p) in s { if done.len() == 4 { break } if done.iter().any(|d| d.distance(p) < 120.0) { continue } done.push(p); println!("{k} x{n} at {p}"); save(debug::view(&w, &reg, vec3(p.x + 3.0, w.terrain.hf.height(p.x + 3.0, p.z + 8.0) + 2.4, p.z + 8.0), p + Vec3::Y * 0.4, 60.0, sz, 60.0), &format!("flora{}", done.len())) } return }
        Some("map") => return save(dots(&w, &reg), "map"), _ => {} }
    let hf = &w.terrain.hf; let trees: Vec<Vec2> = w.objects.iter().filter(|o| class(&name(o)) == Some(Class::Tree)).map(|o| vec2(o.pos.x, o.pos.z)).collect(); let within = |p: Vec2, r: f32| trees.iter().filter(|t| t.distance(p) < r).count() as f32;
    let near = |p: Vec2, r: f32, k: &str| w.objects.iter().filter(|o| vec2(o.pos.x, o.pos.z).distance(p) < r && name(o).contains(k)).count() as f32;
    // best-scoring grid point for each subject; the camera looks along `yaw`
    let best = |score: &dyn Fn(Vec2, f32, &biome::Biome) -> f32| { let mut b = (f32::MIN, Vec2::ZERO); for j in 0..56 { for i in 0..56 { let p = vec2(i as f32, j as f32) * 34.0 - 935.0; let h = hf.height(p.x, p.y); if h < 0.6 { continue } let s = score(p, h, &biome::biome(p, h)); if s > b.0 { b = (s, p) } } } b.1 };
    let quiet = |p: Vec2| near(p, 45.0, "kit/") * 0.5 + within(p, 4.5) * 200.0 + near(p, 3.0, "bush") * 60.0 + near(p, 13.0, "cliff") * 60.0; let want = |s: &str| a.is_empty() || a.iter().any(|q| s.contains(q.as_str()));
    // turns from p towards the direction with the most (or fewest) trees 10-50 m away.
    let look = |p: Vec2, sign: f32| (0..16).map(|i| i as f32 * std::f32::consts::TAU / 16.0).max_by(|a, b| { let s = |y: f32| { let d = math::yaw_dir(y); let d = vec2(d.x, d.z); within(p + d * 32.0, 20.0) * sign }; s(*a).total_cmp(&s(*b)) }).unwrap_or(0.0);
    for (n, bird) in [("interior_pine", false), ("interior_broad", false), ("autumn", false), ("edge", false), ("meadow", false), ("beach", false), ("wetland", false), ("mountain", true), ("cliff", true), ("snow", false), ("forest_bird", true), ("autumn_bird", true), ("meadow_bird", true), ("river_bird", true), ("shore_bird", true)] { if !want(n) { continue }
        let p = match n { "interior_pine" => best(&|p, _, b| within(p, 30.0) * b.pine * (1.0 - b.snow) - quiet(p)), "interior_broad" => best(&|p, _, b| within(p, 30.0) * b.broad - quiet(p)), "autumn" | "autumn_bird" => best(&|p, _, b| within(p, 45.0) * b.autumn - quiet(p)), "edge" => best(&|p, _, b| (b.broad > 0.5) as i32 as f32 * (within(p, 55.0) - 8.0 * within(p, 16.0)) - quiet(p)),
            "meadow" | "meadow_bird" => best(&|p, _, b| b.meadow * 30.0 + near(p, 30.0, "flowers") * 0.3 - within(p, 25.0) * 2.0 - quiet(p)), "beach" | "shore_bird" => best(&|p, h, b| b.palm * 20.0 - (h - 2.5).abs() * 5.0 + near(p, 40.0, "palm") * 2.0 - quiet(p)), "wetland" => best(&|p, h, b| b.wet * 60.0 - h * 3.0 + near(p, 35.0, "reeds") - quiet(p)),
            "mountain" => best(&|p, h, b| b.pine * 10.0 + near(p, 60.0, "cliff") * (h > 40.0 && b.snow < 0.6) as i32 as f32 + within(p, 60.0) * 0.1), "cliff" => best(&|p, h, _| near(p, 60.0, "cliff") - h * 1.2 + near(p, 90.0, "sea_stack") * 4.0), "snow" => best(&|p, _, b| b.snow * within(p, 40.0) - quiet(p)), "forest_bird" => best(&|p, _, b| within(p, 80.0) * b.broad - quiet(p)), _ => best(&|p, _, _| near(p, 60.0, "reeds") * 0.3 + near(p, 60.0, "birch") - quiet(p)) };
        println!("{n}: {:.0} {:.0} h {:.1} biome {:?}", p.x, p.y, hf.height(p.x, p.y), biome::biome(p, hf.height(p.x, p.y)));
        if bird { save(debug::birds_eye(&w, &reg, p, if n == "mountain" { 75.0 } else { 62.0 }, 0.5, bz), n) } else { let y = if n == "beach" { look(p, 1.0) } else { look(p, if n.starts_with("interior") { -1.0 } else { 1.0 }) }; save(debug::street(&w, &reg, p, y, -0.03, sz), n) } }
}
/// Map with one dot per scattered object: green trees, dark bushes, grey rocks, white cliffs, pink plants, brown wood.
fn dots(w: &WorldData, reg: &MeshRegistry) -> Image {
    let mut im = Image { w: w.map.w, h: w.map.h, px: w.map.px.iter().map(|p| [p[0] / 2 + 60, p[1] / 2 + 60, p[2] / 2 + 60, 255]).collect() };
    for pass in 0..2 { for o in &w.objects { let n = &reg.asset(o.mesh).name; let Some(c) = class(n) else { continue }; let small = matches!(c, Class::Plant | Class::Bush); if small != (pass == 0) { continue }
        let (col, r) = match c { Class::Tree => (if n.contains("pine") { [14, 74, 58, 255] } else if n.contains("maple_b") { [226, 110, 30, 255] } else if n.contains("palm") { [30, 170, 40, 255] } else if n.contains("dead") { [90, 60, 40, 255] } else { [30, 110, 24, 255] }, 2), Class::Bush => ([70, 130, 20, 255], 1), Class::Plant => ([236, 120, 180, 255], 0), Class::Rock => ([70, 66, 84, 255], 1), Class::Cliff => ([250, 250, 250, 255], 4), Class::Wood => ([120, 70, 30, 255], 1) };
        let (x, y) = ((o.pos.x + WORLD_HALF) as i32, (o.pos.z + WORLD_HALF) as i32); for j in -r..=r { for i in -r..=r { let (u, v) = (x + i, y + j); if i * i + j * j <= r * r + 1 && u >= 0 && v >= 0 && u < im.w as i32 && v < im.h as i32 { im.px[(v * im.w as i32 + u) as usize] = col } } } } }
    im
}
fn hf_(w: &WorldData, p: Vec3) -> f32 { w.terrain.hf.height(p.x, p.z) }
