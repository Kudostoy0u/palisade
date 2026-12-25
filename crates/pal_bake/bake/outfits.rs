//! What every outfit of `examples/bake_outfits.rs` goes through before and after the bake. Part of the key of all their packs.
use pal_bake::Hero;
use pal_core::glam::Vec3;
use pal_core::mesh::MeshData;

/// View distance in metres at which the first far version takes over; as in `examples/bake.rs`.
pub const NEAR: f32 = 11.0;

/// Repairs that belong to the mesh reduction and not to one outfit.
pub fn prepare(hero: &mut Hero) {
    for part in &mut hero.parts {
        part.mesh = facing(std::mem::take(&mut part.mesh));
    }
}

/// Turns the few triangles that a mesh reduction folded over: seen from outside they would be holes.
fn facing(mut mesh: MeshData) -> MeshData {
    let verts = &mesh.verts;
    for corner in mesh.idx.chunks_exact_mut(3) {
        let [a, b, c] = [0, 1, 2].map(|k| &verts[corner[k] as usize]);
        let outward: Vec3 = [a, b, c].iter().map(|v| pal_core::hero::decode(v.nrm).0).sum();
        // the same limit as in `pal_bake::flipped`, which reports them
        let face = (b.p() - a.p()).cross(c.p() - a.p()).normalize_or_zero();
        if face.dot(outward.normalize_or_zero()) < -0.2 {
            corner.swap(1, 2);
        }
    }
    mesh
}
