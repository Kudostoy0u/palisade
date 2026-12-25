//! The dam: brick skin over its downstream face and a low brick wall on both sides of the crest road.
//! The low wall is made here. It looks the same from both sides and closes with a pier wherever a run ends;
//! the kit's roof parapet, which stood here before, has a cornice and brackets on one side only.
use crate::out::Out;
use crate::plan::{Dam, N, S, WHITE};
use crate::terrain::Ground;
use pal_core::*;

const WALL: &str = "world/dam_wall";
const PIER: &str = "world/dam_pier";
/// Length of one piece of wall in metres, the kit's panel length.
const PIECE: f32 = 5.0;
/// The brick reaches this far below the crest, so no gap shows where the ground beside the road sinks.
const FOOT: f32 = 1.6;
/// Every fourth piece on the lake side is left out, so people get down to the water.
const GAP: (i32, i32) = (4, 1);

/// Places the skin, the walls and the piers.
pub fn build(d: &Dam, g: &Ground, out: &mut Out) {
    let pieces = ((d.x1 - d.x0) / PIECE).round() as i32;
    let middle = |i: i32| d.x0 + PIECE * (i as f32 + 0.5);
    for i in 0..pieces {
        let x = middle(i);
        let ground = g.h(vec2(x - 2.4, d.z + 1.2)).min(g.h(vec2(x + 2.4, d.z + 1.2)));
        let mut y = d.crest - 4.0;
        while y + 4.0 > ground { out.yaw("kit/brick/wall_plain", vec3(x, y, d.z + 0.15), S, WHITE); y -= 4.0 }
    }
    let stands_by_the_lake = |i: i32| (0..pieces).contains(&i) && i % GAP.0 != GAP.1;
    let stands_by_the_drop = |i: i32| (0..pieces).contains(&i);
    low_wall(pieces, &middle, vec2(d.crest, d.z + 0.13), S, stands_by_the_drop, out);
    low_wall(pieces, &middle, vec2(d.crest, d.z - 11.0), N, stands_by_the_lake, out);
}

/// One line of wall; `at` is its height and its z. A pier stands at every end of a run.
fn low_wall(pieces: i32, middle: &impl Fn(i32) -> f32, at: Vec2, yaw: f32, stands: impl Fn(i32) -> bool, out: &mut Out) {
    for i in 0..pieces { if stands(i) { out.yaw(WALL, vec3(middle(i), at.x, at.y), yaw, WHITE) } }
    for i in 0..=pieces { if stands(i - 1) != stands(i) { out.yaw(PIER, vec3(middle(i) - PIECE * 0.5, at.x, at.y), yaw, WHITE) } }
}

/// Makes the two meshes of the low wall.
pub fn register(reg: &mut MeshRegistry) {
    if reg.get(WALL).is_none() {
        let solid = Shape::boxy(vec3(0.0, (0.92 - FOOT) * 0.5, 0.0), vec3(PIECE, 0.92 + FOOT, 0.42));
        reg.add_lods(WALL, vec![(wall(true), 40.0), (wall(false), 900.0)], vec![solid]);
    }
    if reg.get(PIER).is_none() {
        let solid = Shape::boxy(vec3(0.0, (1.14 - FOOT) * 0.5, 0.0), vec3(0.62, 1.14 + FOOT, 0.62));
        reg.add_lods(PIER, vec![(pier(true), 40.0), (pier(false), 900.0)], vec![solid]);
    }
}

const BRICK: [u8; 3] = [255, 246, 238];
const STONE: [u8; 3] = [232, 219, 188];

/// A box between two heights, standing over the origin.
fn block(x: f32, (y0, y1): (f32, f32), size: Vec2, bevel: f32, mat: Mat, colour: [u8; 3]) -> MeshData {
    let m = mesh::bbox(vec3(size.x, y1 - y0, size.y), bevel, 1).at(vec3(x, (y0 + y1) * 0.5, 0.0));
    m.uv_box().paint(mat, colour)
}

/// Brick body, a flat course and four coping stones with narrow joints.
fn wall(near: bool) -> MeshData {
    let bevel = |b: f32| if near { b } else { 0.0 };
    let mut m = block(0.0, (-FOOT, 0.74), vec2(PIECE, 0.36), 0.0, Mat::Brick, BRICK);
    m.append(&block(0.0, (0.74, 0.79), vec2(PIECE, 0.41), 0.0, Mat::Concrete, mesh::mul_rgb(STONE, 0.93)));
    let stones = if near { 4 } else { 1 };
    let length = PIECE / stones as f32;
    for k in 0..stones {
        let x = (k as f32 + 0.5) * length - PIECE * 0.5;
        let shade = if k % 2 == 0 { 1.0 } else { 0.965 };
        m.append(&block(x, (0.79, 0.92), vec2(length, 0.46), bevel(0.018), Mat::Concrete, mesh::mul_rgb(STONE, shade)));
    }
    if near { m.bake_ao(24, 0.4, false) } else { m }
}

/// A square pier, a little wider and higher than the wall, with a cap in two steps.
fn pier(near: bool) -> MeshData {
    let bevel = |b: f32| if near { b } else { 0.0 };
    let mut m = block(0.0, (-FOOT, 0.94), vec2(0.54, 0.54), 0.0, Mat::Brick, BRICK);
    m.append(&block(0.0, (0.94, 1.06), vec2(0.68, 0.68), bevel(0.018), Mat::Concrete, STONE));
    m.append(&block(0.0, (1.06, 1.14), vec2(0.5, 0.5), bevel(0.03), Mat::Concrete, STONE));
    if near { m.bake_ao(24, 0.4, false) } else { m }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every run of wall closes with a pier at both ends, and a gap leaves both of its sides closed.
    #[test]
    fn runs_end_with_piers() {
        let mut reg = MeshRegistry::new();
        register(&mut reg);
        let mut out = Out::new(&reg);
        low_wall(6, &|i| PIECE * (i as f32 + 0.5), vec2(0.0, 0.0), N, |i| (0..6).contains(&i) && i != 1, &mut out);
        let x_of = |name: &str| -> Vec<f32> { out.objs.iter().filter(|o| reg.asset(o.mesh).name == name).map(|o| o.pos.x).collect() };
        assert_eq!(x_of(WALL), [2.5, 12.5, 17.5, 22.5, 27.5]);
        assert_eq!(x_of(PIER), [0.0, 5.0, 10.0, 30.0]);
    }
}
