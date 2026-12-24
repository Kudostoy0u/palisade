//! CPU renders of places. `cargo run -p pal_world --example shots -- Carillon [top|bird|street x z yaw_deg pitch_deg|view ex ey ez tx ty tz]` (no args: bird's-eye of every named place)
use pal_core::*;
use pal_world::*;
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let f = |i: usize| a.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0); let reg = proxy::dev_registry(); let w = generate(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64), &reg); let dir = "shots/pal_world"; let slug = |s: &str| s.to_lowercase().replace([' ', '\''], "_");
    if a.first().map(|s| s.as_str()) == Some("view") { return debug::view(&w, &reg, vec3(f(1), f(2), f(3)), vec3(f(4), f(5), f(6)), 55.0, (1280, 800), 260.0).save_png(format!("{dir}/view.png")).unwrap() }
    for p in w.pois.iter().filter(|p| if a.is_empty() { p.named } else { p.name.to_lowercase().contains(&a[0].to_lowercase()) }) { let n = slug(&p.name); match a.get(1).map(|s| s.as_str()) {
        Some("top") => debug::debug_top_down(&w, &reg, p.pos + vec2(f(3), f(4)), if f(2) > 0.0 { f(2) } else { p.radius }, 3.2, 1400).save_png(format!("{dir}/{n}_top.png")).unwrap(),
        Some("street") => debug::street(&w, &reg, p.pos + vec2(f(2), f(3)), f(4).to_radians(), f(5).to_radians(), (1280, 800)).save_png(format!("{dir}/{n}_street.png")).unwrap(),
        _ => debug::birds_eye(&w, &reg, p.pos, p.radius, f(2).to_radians() + 0.35, (1280, 860)).save_png(format!("{dir}/{n}_bird.png")).unwrap() } println!("{n}") } }
