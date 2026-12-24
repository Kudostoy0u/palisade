//! Where to stand for pictures on the fixed island: a free view of a fuel pump, food, a cache, a trampoline, a blowhole, a fire. Prints `tp X Z` and `face YAW PITCH` for scripts.
//! `cargo run --release -p pal_sandbox --example spots [match seed] [world seed, 1]`
use glam::*;
use pal_core::*;
use pal_sandbox::*;
use pal_sim::*;
use std::sync::Arc;

fn main() {
    let arg = |k, d| std::env::args().nth(k).and_then(|s| s.parse().ok()).unwrap_or(d); let (seed, world): (u64, u64) = (arg(1, 7), arg(2, 1)); let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_build::register(&mut r); pal_world::register(&mut r); pal_sandbox::register(&mut r); let w = Arc::new(pal_world::generate(world, &r));
    let mut s = Sim::new(w, &r, &SimConfig { seed, bots: 1, ground_start: true }); let sites = Sites::plan(&s.world, &r, &s.phys, seed); if let Some(c) = r.get("clutter/gas_canopy") { for o in s.world.objects.iter().filter(|o| o.mesh == c) { println!("canopy at {:.0?}, pumps {:.0?}", o.pos, sites.tanks.iter().filter(|t| t.kind == TankKind::Pump && t.pos.distance(o.pos) < 15.0).map(|t| t.pos).collect::<Vec<_>>()) } } for f in Food::ALL { println!("{f:?}: {}", sites.food.iter().filter(|s| s.food == f).count()) } println!("lines {}, caches {}, springs {}", sites.lines.len(), sites.caches.len(), sites.springs.len());
    let mut goal: Vec<(String, Vec3, f32)> = sites.tanks.iter().filter(|t| t.kind == TankKind::Pump).map(|t| ("pump".to_string(), t.pos + Vec3::Y, 12.0)).collect(); for f in Food::ALL { goal.extend(sites.food.iter().filter(|s| s.food == f).step_by(9).take(3).map(|s| (format!("{f:?}"), s.pos + Vec3::Y * 0.15, 3.5))) }
    goal.extend(sites.caches.iter().take(4).map(|c| ("cache".to_string(), c.0 + Vec3::Y * 0.3, 4.0))); goal.extend(sites.springs.iter().map(|c| (format!("{:?}", c.kind), c.pos + Vec3::Y * 0.5, 6.0))); let _ = Sandbox::with_sites(&mut s, sites, seed);
    for (name, p, d) in goal { let mut out = None; for k in 0..32 { let a = k as f32 * 0.19635; let q = p + vec3(a.cos(), 0.0, a.sin()) * d; let g = s.phys.ground(q.x, q.z); let Some(h) = s.phys.raycast(vec3(q.x, p.y.max(g) + 2.5, q.z), Vec3::NEG_Y, 5.0, |_| false) else { continue }; if (h.pos.y - g).abs() > 0.3 || (g - p.y).abs() > 2.0 { continue }
            // from the head and from where the camera is
            let eye = h.pos + Vec3::Y * 1.6; let to = (p - eye).normalize_or(Vec3::NEG_Z); let cam = eye - to * 3.5 + Vec3::Y * 0.6; let free = |e: Vec3| s.phys.line_clear(e, p - to * 0.9, |_| false); if free(eye) && free(cam) { let (y, t) = math::dir_to_yaw_pitch(to); out = Some(format!("tp {:.1} {:.1}; face {:.0} {:.0}", q.x, q.z, y.to_degrees(), t.to_degrees())); break } }
        println!("{name}: {}", out.unwrap_or("no free view".into())) }
}
