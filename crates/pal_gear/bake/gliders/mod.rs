//! Painted surfaces of the gliders (src/gliders). Baked by `examples/bake_glider.rs`. One recipe per glider; paints are recognised by the colours in the
//! model. Rules (docs/ART_BIBLE.md): base colour, broad drift, brushed direction, wear on edges, stain. Three or more materials that differ in grey.
pub use pal_bake::noise::{fbm3, noise2};
pub use pal_bake::*;
pub use pal_core::glam::*;
pub use pal_core::material::Mat;
#[allow(unused_imports)] pub use pal_core::math::{lerp, saturate, smoothstep, worley2};
pub use pal_gear::gliders::Glider;
pub use pal_gear::guns::{paint_parts, PaintPart};
#[path = "layers.rs"] mod layers; pub use layers::*;
#[path = "bellcanopy.rs"] mod bellcanopy;
#[path = "keelwing.rs"] mod keelwing;
#[path = "vanewheel.rs"] mod vanewheel;
#[path = "glasshouse.rs"] mod glasshouse;
#[path = "oddment.rs"] mod oddment;
#[path = "snowkite.rs"] mod snowkite;
#[path = "pleat.rs"] mod pleat;
#[path = "tatter.rs"] mod tatter;

/// How one glider is painted: its look, how many texels a paint deserves (1 = average) and which way its grain runs.
pub struct Recipe { pub glider: &'static Glider, pub look: fn(&PaintPart) -> Look<'static>, pub density: fn(&PaintPart) -> f32, pub grain: fn(&PaintPart) -> Vec3 }
pub fn all() -> Vec<Recipe> { vec![keelwing::recipe(), tatter::recipe(), bellcanopy::recipe(), vanewheel::recipe(), glasshouse::recipe(), oddment::recipe(), snowkite::recipe(), pleat::recipe()] }
/// Colourings of a glider: colour layers of the same pack, `Instance.fx.y = -n` picks one. Snowkite: 0 Cornice, 1 Trig in sand. Pleat: 0 Spindrift,
/// 1 Gannet with black tips, 2 sea chart. A recipe asks `Surf::way`.
pub fn ways(glider: &str) -> u32 { match glider { "snowkite" => 2, "pleat" => 3, _ => 1 } }
/// The pack `glider_<name>_0`: the whole glider and its pieces share one texture set.
pub fn hero(asset: &str) -> Option<(Hero<'static>, &'static Glider)> {
    let r = all().into_iter().find(|r| asset == format!("glider_{}_0", r.glider.name))?; let mut h = Hero::new(r.glider.whole, 2048).ways(ways(r.glider.name)); let mut names = vec![];
    for (i, a) in (r.glider.build)().into_iter().enumerate() { names.push(paint_parts(a).into_iter().map(|p| { let n = format!("p{i}_{:?}_{:06x}", p.mat, p.col); let (l, d, g) = ((r.look)(&p), (r.density)(&p), (r.grain)(&p)); h.parts.push(Part::new(&n, p.mesh, Src::Own).look(l).density(d).hard(62.0, 48.0).grain(g)); n }).collect::<Vec<_>>()) }
    for (mesh, v) in r.glider.pieces.iter().zip(&names) { h = h.only(mesh, &v.iter().map(|s| s.as_str()).collect::<Vec<_>>()) } Some((h, r.glider))
}
