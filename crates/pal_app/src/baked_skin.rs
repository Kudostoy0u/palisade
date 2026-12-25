//! The painted surface of a mesh (`hero::HeroSet`), unpacked for the path tracer of the pictures.
//!
//! The renderer reads the same textures as BC7 and BC5 blocks on the GPU (`mesh.metal`, `K_HERO`); this is
//! the processor's version of that lookup.
use pal_core::hero::{self, HeroSet};
use pal_core::{MeshData, Vec2, Vec3};
use rayon::prelude::*;

/// Pictures are a few hundred pixels wide: finer levels than this only cost memory.
const SIDE_MAX: u32 = 1024;
/// The uv of vertices that are not on the baked surface although the rest of the mesh is: they keep their material.
pub const BARE: [f32; 2] = [-9.0, -9.0];
/// Is this uv on the surface?
pub fn painted(uv: Vec2) -> bool {
    uv.x > -1.0
}

pub struct Skin {
    side: usize,
    /// sRGB colour.
    albedo: Vec<[u8; 4]>,
    /// Tangent-space x and y, 0..255.
    normal: Vec<[f32; 2]>,
    /// Occlusion, roughness, metal.
    orm: Vec<[u8; 4]>,
}

/// The surfaces that a round of pictures needs. Each is unpacked once, however many pictures use it.
pub struct Skins(Vec<(String, u32, Skin, u64)>);

impl Skins {
    /// For meshes by name, each with its colourway; names without a baked surface are left out.
    pub fn unpack<'a>(sets: &[HeroSet], wanted: impl Iterator<Item = (&'a str, u32)>) -> Skins {
        let mut list: Vec<(&HeroSet, u32)> = vec![];
        for (set, way) in wanted.filter_map(|(mesh, way)| surface(sets, mesh, way)) {
            if !list.iter().any(|(s, w)| s.name == set.name && *w == way) {
                list.push((set, way));
            }
        }
        let read = |(set, way): (&HeroSet, u32)| {
            let skin = Skin::new(set, way)?;
            let key = skin.key();
            Some((set.name.clone(), way, skin, key))
        };
        Skins(list.into_par_iter().filter_map(read).collect())
    }

    /// Place in this list, for [`Skins::get`] and [`Skins::key`].
    pub fn find(&self, sets: &[HeroSet], mesh: &str, way: u32) -> Option<usize> {
        let (set, way) = surface(sets, mesh, way)?;
        self.0.iter().position(|(name, w, ..)| *name == set.name && *w == way)
    }

    pub fn get(&self, place: usize) -> &Skin {
        &self.0[place].2
    }

    /// Changes when the painting changes; 0 = no surface.
    pub fn key(&self, place: Option<usize>) -> u64 {
        place.map_or(0, |i| self.0[i].3)
    }
}

/// The set a mesh is painted with, and the colourway of it that exists.
fn surface<'a>(sets: &'a [HeroSet], mesh: &str, way: u32) -> Option<(&'a HeroSet, u32)> {
    let set = sets.iter().find(|s| s.name == mesh || s.also.iter().any(|a| a == mesh))?;
    Some((set, way.min(set.ways.saturating_sub(1))))
}

/// What the surface is at one point.
pub struct Paint {
    /// Linear.
    pub colour: Vec3,
    /// Tangent space, unit length.
    pub normal: Vec3,
    pub open: f32,
    pub rough: f32,
    pub metal: f32,
}

impl Skin {
    /// Colourway `way` of a set. `None` for a damaged set.
    pub fn new(set: &HeroSet, way: u32) -> Option<Skin> {
        if !set.valid() || way >= set.ways {
            return None;
        }
        let drop = (0..set.mips).find(|m| set.size >> m <= SIDE_MAX)?;
        let blocks = |mip: u32| ((set.size >> mip).max(1).div_ceil(4) as usize).pow(2) * 16;
        let start: usize = (0..drop).map(blocks).sum();
        let side = (set.size >> drop).max(1) as usize;
        let level = |bytes: &[u8], layer: usize| -> Option<Vec<u8>> {
            let from = layer * set.layer_bytes() + start;
            Some(bytes.get(from..from + blocks(drop))?.to_vec())
        };
        Some(Skin {
            side,
            albedo: pal_textures::bc7::decode(&level(&set.albedo, way as usize)?, side),
            normal: bc5(&level(&set.normal, 0)?, side),
            orm: pal_textures::bc7::decode(&level(&set.orm, 0)?, side),
        })
    }

    /// Changes whenever the surface does; part of the key of a picture.
    pub fn key(&self) -> u64 {
        let fold = |h: u64, v: u64| (h ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
        let words = self.albedo.iter().chain(&self.orm).map(|p| u64::from(u32::from_le_bytes(*p)));
        let normals = self.normal.iter().map(|n| u64::from(n[0].to_bits()) << 32 | u64::from(n[1].to_bits()));
        words.chain(normals).fold(self.side as u64, fold)
    }

    fn mix<const N: usize>(&self, uv: Vec2, texel: impl Fn(usize) -> [f32; N]) -> [f32; N] {
        let p = uv * self.side as f32 - 0.5;
        let corner = p.floor();
        let t = p - corner;
        let last = self.side as i64 - 1;
        let place = |dx: i64, dy: i64| {
            let x = (corner.x as i64 + dx).clamp(0, last) as usize;
            let y = (corner.y as i64 + dy).clamp(0, last) as usize;
            y * self.side + x
        };
        let mut out = [0.0; N];
        for (dx, dy, weight) in
            [(0, 0, (1.0 - t.x) * (1.0 - t.y)), (1, 0, t.x * (1.0 - t.y)), (0, 1, (1.0 - t.x) * t.y), (1, 1, t.x * t.y)]
        {
            for (sum, v) in out.iter_mut().zip(texel(place(dx, dy))) {
                *sum += v * weight;
            }
        }
        out
    }

    pub fn colour(&self, uv: Vec2) -> Vec3 {
        Vec3::from(self.mix(uv, |i| {
            let p = self.albedo[i];
            [0, 1, 2].map(|c| crate::item_icons::byte_lin(p[c]))
        }))
    }

    pub fn at(&self, uv: Vec2) -> Paint {
        let [x, y] = self.mix(uv, |i| self.normal[i]).map(|v| v / 255.0 * 2.0 - 1.0);
        let [open, rough, metal] = self.mix(uv, |i| [0, 1, 2].map(|c| f32::from(self.orm[i][c]) / 255.0));
        let normal = Vec3::new(x, y, (1.0 - x * x - y * y).max(0.0).sqrt()).normalize_or(Vec3::Z);
        Paint { colour: self.colour(uv), normal, open, rough, metal }
    }
}

/// The tangent of every vertex: it is packed relative to the normal, so it has to be read before a mesh is turned.
pub fn tangents(mesh: &MeshData) -> Vec<Vec3> {
    mesh.verts.iter().map(|v| hero::decode(v.nrm).1).collect()
}

/// Two-channel blocks to texels.
fn bc5(bytes: &[u8], side: usize) -> Vec<[f32; 2]> {
    let across = side.div_ceil(4);
    (0..side * side)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % side, i / side);
            let block = (y / 4 * across + x / 4) * 16;
            [0, 8].map(|channel| bc4(&bytes[block + channel..block + channel + 8], y % 4 * 4 + x % 4))
        })
        .collect()
}

/// One texel of a one-channel block.
fn bc4(block: &[u8], texel: usize) -> f32 {
    let (a, b) = (f32::from(block[0]), f32::from(block[1]));
    let bits = block[2..8].iter().rev().fold(0u64, |v, byte| v << 8 | u64::from(*byte));
    let index = (bits >> (3 * texel) & 7) as f32;
    match index as u32 {
        0 => a,
        1 => b,
        _ if block[0] > block[1] => ((8.0 - index) * a + (index - 1.0) * b) / 7.0,
        6 => 0.0,
        7 => 255.0,
        _ => ((6.0 - index) * a + (index - 1.0) * b) / 5.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_channel_block() {
        // ends 200 and 60, texel 0 = first end, texel 1 = second end, texel 2 = the step after the first
        let bits: u64 = 1 << 3 | 2 << 6;
        let mut block = vec![200, 60];
        block.extend(&bits.to_le_bytes()[..6]);
        assert_eq!(bc4(&block, 0), 200.0);
        assert_eq!(bc4(&block, 1), 60.0);
        assert_eq!(bc4(&block, 2), 180.0);
    }

    #[test]
    fn a_plain_surface_reads_back() {
        let side = 8u32;
        let mut set = HeroSet { name: "a".into(), size: side, mips: 1, ways: 1, lods: 1, ..Default::default() };
        let encode = |p: [u8; 4]| {
            let mut out = vec![0; 64];
            pal_textures::bc7::encode(&[p; 64], side as usize, &[1.0; 4], &mut out);
            out
        };
        set.albedo = encode([200, 100, 50, 255]);
        set.orm = encode([255, 128, 0, 255]);
        set.normal = [128u8, 127, 0, 0, 0, 0, 0, 0].repeat(8);
        let paint = Skin::new(&set, 0).unwrap().at(Vec2::splat(0.5));
        assert!((paint.rough - 0.5).abs() < 0.02 && paint.metal < 0.02 && paint.open > 0.98);
        assert!(paint.normal.z > 0.99 && (paint.colour.x - crate::item_icons::byte_lin(200)).abs() < 0.02);
        assert!(Skin::new(&set, 1).is_none());
    }
}
