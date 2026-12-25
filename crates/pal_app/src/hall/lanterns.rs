//! Lanternmouth at blue hour: in the lobby every paper lantern over the harbour is lit. In a match it is day and they are dark, so
//! the light is not part of the mesh: a warm glow stands in front of each of them here.
use super::{camera, Ground};
use pal_core::{
    asset::{MeshAsset, MeshRegistry},
    scene::*,
    world::WorldData,
    *,
};

/// The switch for the light in the lanterns (Head of look said yes to the picture on 24 Dec); `PALISADE_LANTERNS=1` lights them in any program.
const LIT: bool = true;

pub fn lit() -> bool {
    LIT || std::env::var_os("PALISADE_LANTERNS").is_some()
}

/// The meshes with lanterns: all that hang on the lines, in one mesh, and the one at a house door.
const LINES: &str = "lantern/fan";
const DOOR: &str = "lantern/house_lantern";
/// Middle of the lantern at a house door above the origin of its mesh, metres.
const DOOR_MIDDLE: Vec3 = vec3(0.0, 0.79, 0.0);
/// Lanterns on the lines hang at least this far apart, metres; what lies closer together belongs to one of them.
const ONE: f32 = 1.4;
/// Beyond this nobody sees them, metres.
const FAR: f32 = 260.0;

/// The burning paper: across in metres, linear colour. Then the air around it.
const PAPER: (f32, Vec4) = (1.05, vec4(2.6, 0.92, 0.22, 0.85));
const AIR: (f32, Vec4) = (3.2, vec4(0.80, 0.27, 0.06, 0.30));
/// The glow stands this far in front of the lantern's middle, metres, so that the paper does not hide it.
const BEFORE: f32 = 0.55;

/// A glow before each of these lanterns (`Assets::lanterns`).
pub fn draw(lanterns: &[Vec3], ground: &Ground, time: f32, out: &mut FrameScene) {
    let lens = ground.at(0.0, -camera::DISTANCE, camera::EYE);
    for (index, &middle) in lanterns.iter().enumerate() {
        let to_lens = lens - middle;
        let Some(ahead) = to_lens.try_normalize().filter(|_| to_lens.length() < FAR) else { continue };
        // every flame breathes at its own pace
        let pace = 0.7 + 0.13 * (index % 7) as f32;
        let breath = 0.93 + 0.07 * (time * pace + index as f32 * 1.7).sin();
        for (size, colour) in [PAPER, AIR] {
            out.particles.push(Particle {
                pos: (middle + ahead * BEFORE).to_array(),
                size,
                color: (colour.truncate() * breath).extend(colour.w).to_array(),
                stretch: [0.0; 3],
                rot: 0.0,
                sprite: pal_fx::spr::GLOW,
                additive: 1.0,
                lit: 0.0,
                soft: 0.0,
            });
        }
    }
}

/// The middle of every paper lantern on the island. To be asked while the content loads: once the graphics card has the meshes, their
/// corners are gone (`assets::make_renderer_at`).
pub fn find(reg: &MeshRegistry, world: &WorldData) -> Vec<Vec3> {
    let mut found = Vec::new();
    for object in &world.objects {
        let mesh = reg.asset(object.mesh);
        let place = Mat4::from_scale_rotation_translation(Vec3::splat(object.scale), object.rot, object.pos);
        match mesh.name.as_str() {
            LINES => found.extend(lumps(mesh).into_iter().map(|middle| place.transform_point3(middle))),
            DOOR => found.push(place.transform_point3(DOOR_MIDDLE)),
            _ => {}
        }
    }
    found
}

/// The middles of the separate things in a mesh that lie at least [`ONE`] apart, from its coarsest version.
fn lumps(mesh: &MeshAsset) -> Vec<Vec3> {
    let mut lumps: Vec<(Vec3, Vec3)> = Vec::new();
    for vertex in mesh.lods.last().iter().flat_map(|lod| &lod.verts) {
        let at = Vec3::from_array(vertex.pos);
        match lumps.iter_mut().rev().find(|(low, high)| ((*low + *high) * 0.5).distance(at) < ONE) {
            Some((low, high)) => (*low, *high) = (low.min(at), high.max(at)),
            None => lumps.push((at, at)),
        }
    }
    lumps.into_iter().map(|(low, high)| (low + high) * 0.5).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::mesh::{MeshData, Vertex};

    #[test]
    fn two_lanterns_are_two_lumps() {
        let corner = |x: f32, y: f32| Vertex { pos: [x, y, 0.0], ..Default::default() };
        let verts = [0.0, 5.0].into_iter().flat_map(|x| [corner(x - 0.4, 0.0), corner(x + 0.4, 0.0), corner(x, -1.0)]).collect();
        let lod = MeshData { verts, ..Default::default() };
        let mesh = MeshAsset { name: LINES.into(), lods: vec![lod], lod_dist: vec![], shapes: vec![], min: Vec3::ZERO, max: Vec3::ZERO };
        let middles = lumps(&mesh);
        assert_eq!(middles.len(), 2);
        assert!(middles[1].distance(vec3(5.0, -0.5, 0.0)) < 0.01, "{middles:?}");
    }
}
