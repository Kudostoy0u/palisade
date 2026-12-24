use crate::asset::*;
use crate::phys::HeightField;
use glam::*;

pub const WORLD_HALF: f32 = 1024.0;
/// Build grid: cells are GRID x GRID in plan and GRID_H tall, aligned to world origin and y = 0.
pub const GRID: f32 = 5.0;
pub const GRID_H: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Resource { Wood, Brick, Metal }
/// Drives impact FX, footsteps and harvest sounds.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Surface { Grass, Dirt, Sand, Rock, Snow, Wood, Brick, Metal, Concrete, Glass, Foliage, Fabric, Water, Flesh, Shield }

#[derive(Clone, Copy, Debug)]
pub struct WorldObject {
    pub mesh: MeshId, pub pos: Vec3, pub rot: Quat, pub scale: f32, pub tint: [u8; 4],
    /// None = indestructible scenery (no harvest)
    pub harvest: Option<Harvest>,
    pub surface: Surface,
    /// false for grass tufts, flowers, small decor: no colliders created
    pub solid: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Harvest { pub res: Resource, pub hp: f32, /// total resource awarded over full destruction
    pub yield_: u16 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LootKind { Floor, Chest, AmmoBox, /// one of the places where a bonded locker may stand: the match picks a few (`pal_sim`), the others hold an ordinary locker
    Bonded }
#[derive(Clone, Copy, Debug)]
pub struct LootSpot { pub pos: Vec3, pub yaw: f32, pub kind: LootKind }
#[derive(Clone, Debug)]
pub struct Poi { pub name: String, pub pos: Vec2, pub radius: f32, /// false = small unnamed landmark
    pub named: bool }
#[derive(Clone, Copy, Debug)]
pub struct WaterBody { pub center: Vec2, pub half: Vec2, pub level: f32 }

/// Splat layers: splat_a = [Grass, Meadow, Dirt, Sand], splat_b = [Rock, Snow, Asphalt/Gravel road, Farmland]; weights sum ~255.
pub struct Terrain {
    pub hf: HeightField,
    pub splat_a: Vec<[u8; 4]>, pub splat_b: Vec<[u8; 4]>,
    /// rgb macro tint (128 = neutral x1, i.e. multiplier = c/128), a = grass blade density
    pub tint: Vec<[u8; 4]>,
}
pub struct WorldData {
    pub terrain: Terrain, pub objects: Vec<WorldObject>, pub loot: Vec<LootSpot>, pub pois: Vec<Poi>,
    /// lakes above sea level; the ocean (y = 0) is implicit
    pub water: Vec<WaterBody>,
    /// top-down painted map, north (-Z) up, covering +-WORLD_HALF
    pub map: Image,
    /// open places for the pre-match lobby spawn
    pub lobby: Vec3,
}
