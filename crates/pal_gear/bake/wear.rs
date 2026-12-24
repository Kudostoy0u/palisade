//! Painted surfaces of the wardrobe pieces (src/wear). Baked by `pal_gear/examples/bake_wear.rs`, so that no gun's pack hangs on a file of theirs.
//! One recipe per piece; paints are recognised by the colours in the model.
pub use pal_bake::*;
pub use pal_core::glam::*;
pub use pal_core::material::Mat;
pub use pal_bake::noise::{fbm3, noise2};
pub use pal_core::math::{lerp, saturate, smoothstep, worley2};
pub use pal_gear::guns::{paint_parts, PaintPart};
#[path = "eaves.rs"] mod eaves;
#[path = "gauge.rs"] mod gauge;
#[path = "kedge.rs"] mod kedge;
pub const ALL: [&str; 3] = ["glider_eaves_0", "backpack_gauge_0", "pickaxe_kedge_0"];
pub fn hero(asset: &str) -> Option<Hero<'static>> { match asset { "glider_eaves_0" => Some(eaves::hero()), "backpack_gauge_0" => Some(gauge::hero()), "pickaxe_kedge_0" => Some(kedge::hero()), _ => None } }

/// One part per paint, named after its group; returns the names.
pub fn add(h: &mut Hero<'static>, group: &str, a: pal_gear::tk::Asm, look: fn(&PaintPart) -> Look<'static>, density: fn(&PaintPart) -> f32, grain: fn(&PaintPart) -> Vec3) -> Vec<String> {
    paint_parts(a).into_iter().map(|p| { let n = format!("{group}_{:?}_{:06x}", p.mat, p.col); let (l, d, g) = (look(&p), density(&p), grain(&p)); h.parts.push(Part::new(&n, p.mesh, Src::Own).look(l).density(d).hard(62.0, 48.0).grain(g).no_shade_from(&["pane"])); n }).collect()
}
pub fn strs(v: &[String]) -> Vec<&str> { v.iter().map(|s| s.as_str()).collect() }

// ---------- layers ----------
/// Another material laid over by `k`.
pub fn over(o: &mut Px, k: f32, col: u32, rough: f32, metal: f32) { o.col = o.col.lerp(hex(col), k); o.rough = lerp(o.rough, rough, k); o.metal = lerp(o.metal, metal, k) }
/// Rust in spots that start in creases and at edges.
pub fn rusty(l: Look<'static>, k: f32, seed: u32) -> Look<'static> { l.with(move |s, o| { let n = fbm3(s.p * 34.0, 4, seed); let t = k * smoothstep(0.56, 0.70, n + 0.35 * (1.0 - s.ao) + 0.20 * s.edge.max(0.0)); let f = fbm3(s.p * 160.0, 3, seed + 1); over(o, t, if f > 0.52 { 0x7A472B } else { 0x57331F }, 0.90, 0.0); o.h += 0.00015 * t * f }) }
/// Smoke: from height `y0` to full at `y1`, in clouds.
pub fn smoke(l: Look<'static>, y0: f32, y1: f32, k: f32) -> Look<'static> { l.with(move |s, o| { let n = fbm3(s.p * 16.0, 4, 61) - 0.5; let t = k * smoothstep(y0, y1, s.p.y + n * 0.9 * (y1 - y0)); over(o, t, 0x1D1B1B, 0.93, 0.0) }) }
/// Skin and hand dirt round the given places (centre, radius).
pub fn handled(l: Look<'static>, v: Vec<(Vec3, f32)>, col: u32, k: f32) -> Look<'static> { l.with(move |s, o| { let g = v.iter().map(|(c, r)| (-(s.p.distance(*c) / r).powi(2)).exp()).fold(0.0, f32::max); let n = fbm3(s.p * 48.0, 3, 31); let t = saturate(g * (0.45 + 1.1 * n) * k); o.col = o.col.lerp(hex(col), t); o.rough -= 0.12 * t }) }
