//! Painted surfaces of the back pieces (src/backs). Baked by `examples/bake_back.rs`, one recipe per piece; paints are recognised by the colours in the
//! model. The layers that cloth, rope, leather and brass share are the gliders'.
pub use pal_bake::noise::{fbm3, noise2};
pub use pal_bake::*;
pub use pal_core::glam::*;
pub use pal_core::material::Mat;
pub use pal_core::math::{lerp, saturate, smoothstep};
pub use pal_gear::backs::Back;
pub use pal_gear::guns::{paint_parts, PaintPart};
#[path = "../gliders/layers.rs"] #[allow(dead_code)] mod layers; pub use layers::*;
#[path = "birdbox.rs"] mod birdbox;
#[path = "lantern.rs"] mod lantern;
#[path = "platecam.rs"] mod platecam;
#[path = "boxkite.rs"] mod boxkite;

/// How one piece is painted: its look, how many texels a paint deserves (1 = average) and which way its grain runs.
pub struct Recipe { pub back: &'static Back, pub look: fn(&PaintPart) -> Look<'static>, pub density: fn(&PaintPart) -> f32, pub grain: fn(&PaintPart) -> Vec3 }
pub fn all() -> Vec<Recipe> { vec![birdbox::recipe(), lantern::recipe(), platecam::recipe(), boxkite::recipe()] }
pub fn is(p: &PaintPart, q: pal_gear::tk::Pt) -> bool { p.col == q.col && p.mat == q.mat }
/// Edges flatter than this many degrees are shaded round: wires and cords all round, boards and slates flat right up to their bevel.
fn soft(p: &PaintPart) -> f32 {
    use pal_gear::backs::{birdbox, boxkite, lantern, platecam}; if [birdbox::HAY, lantern::CAGE, lantern::COPPER, boxkite::CORD, boxkite::LINE, platecam::CORD].iter().any(|q| is(p, *q)) { 75.0 } else if matches!(p.mat, Mat::WoodRough | Mat::Rock) { 28.0 } else { 48.0 }
}
/// The pack `back_<name>_0`: the whole and its pieces share one texture set. Body and moving piece throw no baked shade on each other, or it
/// would stay behind when the piece moves.
pub fn hero(asset: &str) -> Option<(Hero<'static>, &'static Back)> {
    let r = all().into_iter().find(|r| asset == format!("back_{}_0", r.back.name))?; let mut h = Hero::new(r.back.whole, 1024); let mut names: Vec<Vec<String>> = vec![];
    let parts: Vec<Vec<PaintPart>> = (r.back.build)().into_iter().map(paint_parts).collect(); let name = |i: usize, p: &PaintPart| format!("p{i}_{:?}_{:06x}", p.mat, p.col); let moving: Vec<String> = parts.iter().enumerate().skip(1).flat_map(|(i, v)| v.iter().map(move |p| name(i, p))).collect(); let body: Vec<String> = parts[0].iter().map(|p| name(0, p)).collect(); let (moving, body): (Vec<&str>, Vec<&str>) = (moving.iter().map(|s| s.as_str()).collect(), body.iter().map(|s| s.as_str()).collect());
    for (i, v) in parts.into_iter().enumerate() { names.push(v.into_iter().map(|p| { let n = name(i, &p); let (l, d, g, e) = ((r.look)(&p), (r.density)(&p), (r.grain)(&p), soft(&p)); // boards: a face is one chart that ends at its bevel, else the bevel bends the light on the whole face
        let edge = if matches!(p.mat, Mat::WoodRough) || is(&p, pal_gear::backs::birdbox::MEND) { 40.0 } else { 80.0 }; let part = Part::new(&n, p.mesh, Src::Own).look(l).density(d).hard(edge, e).grain(g); h.parts.push(part.no_shade_from(if i == 0 { &moving } else { &body })); n }).collect()) }
    for (mesh, v) in r.back.pieces.iter().zip(&names) { h = h.only(mesh, &v.iter().map(|s| s.as_str()).collect::<Vec<_>>()) } Some((h, r.back))
}
