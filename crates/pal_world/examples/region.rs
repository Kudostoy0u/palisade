//! Previews for region designers, world coordinates (x east, z south). Pictures go to shots/regions/<key>/<name>.png, so nobody overwrites anybody.
//!   cargo run -p pal_world --example region -- <key> bird x z radius yaw_deg [name] | street x z yaw_deg pitch_deg [name] | view ex ey ez tx ty tz [name] | top x z half cut_height [name] | list
//! With `--features props` the meshes come from the live pal_props sources (your own region_<key>.rs included); without it from the cache of the last `cache_props` run.
//! Without anything it draws the island the game builds (`places::NEW_ON`). `NEW=farm,kerf` anywhere among the arguments builds the new version of only those
//! regions, `NEW=none` the old island. As a variable it only works on the machine that runs the example: tools/remote.sh does not pass variables on.
use pal_core::*;
use pal_world::*;
fn registry() -> MeshRegistry {
    #[cfg(feature = "props")]
    { let mut r = MeshRegistry::new(); pal_props::register(&mut r); register(&mut r); let n = r.meshes.len(); proxy::fill(&mut r); println!("registry: {n} live + {} proxy meshes", r.meshes.len() - n); r }
    #[cfg(not(feature = "props"))]
    proxy::dev_registry()
}
fn main() {
    let (opt, a): (Vec<String>, Vec<String>) = std::env::args().skip(1).partition(|s| s.starts_with("NEW=")); let on = opt.last().map(|s| s[4..].to_string()).or_else(|| std::env::var("NEW").ok()).unwrap_or_else(|| places::NEW_ON.join(","));
    let on: Vec<&str> = on.split(',').map(str::trim).filter(|k| !k.is_empty() && *k != "none").collect(); println!("new versions asked for: {}", if on.is_empty() { "none".to_string() } else { on.join(", ") });
    let key = a.first().cloned().unwrap_or_default(); if !places::REGIONS.iter().any(|r| r.0 == key) { eprintln!("first argument: one of {:?}", places::REGIONS.iter().map(|r| r.0).collect::<Vec<_>>()); std::process::exit(2) }
    let mode = a.get(1).map_or("list", |s| s.as_str()); let f = |i: usize, d: f32| a.get(i + 2).and_then(|s| s.parse::<f32>().ok()).unwrap_or(d); let reg = registry(); let g = generate_layout(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64), &reg, &on); let w = &g.world; let dir = format!("shots/regions/{key}"); std::fs::create_dir_all(&dir).unwrap(); let size = (1280, 800);
    let (im, n) = match mode {
        "bird" => (debug::birds_eye(w, &reg, vec2(f(0, 0.), f(1, 0.)), f(2, 60.), f(3, 20.).to_radians(), size), 4), "street" => (debug::street(w, &reg, vec2(f(0, 0.), f(1, 0.)), f(2, 0.).to_radians(), f(3, 0.).to_radians(), size), 4),
        "view" => (debug::view(w, &reg, vec3(f(0, 0.), f(1, 30.), f(2, 0.)), vec3(f(3, 0.), f(4, 0.), f(5, 0.)), 55.0, size, 260.0), 6), "top" => (debug::debug_top_down(w, &reg, vec2(f(0, 0.), f(1, 0.)), f(2, 60.), f(3, 3.2), 1400), 4),
        _ => { let mine = |p: Vec2| places::region_of(p) == key; for p in g.plan.pois.iter().filter(|p| mine(p.pos)) { println!("{} {:<22} ({:.0}, {:.0}) r {:.0}, ground {:.1}", if p.named { "place" } else { "site " }, p.name, p.pos.x, p.pos.y, p.radius, w.terrain.hf.height(p.pos.x, p.pos.y)) }
            println!("{} buildings, {} props planned, {} loot, {} objects", g.plan.blds.iter().filter(|b| { let r = b.rect(); mine((r.0 + r.1) * 0.5) }).count(), g.plan.props.iter().filter(|q| mine(q.p)).count(), w.loot.iter().filter(|l| mine(vec2(l.pos.x, l.pos.z))).count(), w.objects.iter().filter(|o| mine(vec2(o.pos.x, o.pos.z))).count()); for l in g.plan.lost.iter().filter(|l| mine(l.1)) { println!("NOT PLACED {} at ({:.0}, {:.0}): {}", l.0, l.1.x, l.1.y, l.2) } return } };
    let name: String = a.get(n + 2).cloned().unwrap_or_else(|| mode.to_string()).chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect(); let p = format!("{dir}/{name}.png"); im.save_png(&p).unwrap(); println!("{p}");
}
