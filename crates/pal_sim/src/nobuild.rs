//! The mode without building: the build keys do nothing, there are no materials, and everybody has a buffer
//! instead of walls.
//!
//! The buffer lies on top of shield and health and comes back by itself after a while without a hit. The Squall
//! and falls go past it, as they go past the shield. World walls hold longer, because nobody can put up a new one.
//! With building nobody has a buffer, walls are as strong as the island says, and nothing here runs.
use crate::*;

/// Points of a full buffer. This and the two times are starting values, to be set by playing.
pub const BUFFER: f32 = 50.0;
/// World walls hold this many times what they hold with building (shots, explosions, vehicles; not the pickaxe).
pub const WALL_FACTOR: f32 = 3.0;
/// Seconds without a hit before it begins to come back. The Squall and falls do not count as hits.
pub const BUFFER_WAIT: f32 = 6.0;
/// Seconds from empty to full.
pub const BUFFER_FILL: f32 = 5.0;

/// Parts of a house kit, besides `WALLS`, that people take cover behind.
const HOUSE_COVER: [&str; 5] = ["corner", "corner_l", "pilaster", "parapet", "chimney"];
/// Stone and brick that people take cover behind: how the last part of the mesh name begins.
const STONE_COVER: [&str; 10] = ["wall_stone", "dam_", "rock_l", "rock_m", "rock_snow", "brick_stack", "well", "trough", "fountain", "statue_"];

/// The numbers of this mode that are still being measured. Every match starts with the default.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NoBuildRules {
    /// points of a full buffer
    pub buffer: f32,
    /// how many times stronger world walls are
    pub walls: f32,
}

impl Default for NoBuildRules {
    fn default() -> Self {
        NoBuildRules { buffer: BUFFER, walls: WALL_FACTOR }
    }
}

/// The rules of this match and which meshes are walls.
pub(crate) struct NoBuild {
    rules: NoBuildRules,
    /// by mesh id; empty in a match with building
    walls: Vec<bool>,
}

impl NoBuild {
    pub(crate) fn new(mode: MatchMode, reg: &MeshRegistry) -> NoBuild {
        let walls = if mode.build { vec![] } else { reg.meshes.iter().map(|m| is_wall(&m.name)).collect() };
        NoBuild { rules: NoBuildRules::default(), walls }
    }
}

/// Is this mesh a wall, or stone that serves as one? Trees, furniture, vehicles, containers and lockers are not.
pub(crate) fn is_wall(mesh: &str) -> bool {
    let last = mesh.rsplit('/').next().unwrap_or(mesh);
    if mesh.starts_with("kit/") {
        let part = last.split('.').next().unwrap_or(last);
        return WALLS.contains(&part) || HOUSE_COVER.contains(&part);
    }
    STONE_COVER.iter().any(|stone| last.starts_with(stone))
}

impl Sim {
    /// Other numbers than the default, for measuring. Call right after `with_mode`: it fills every buffer and
    /// mends every wall. Does nothing in a match with building.
    pub fn set_no_build_rules(&mut self, rules: NoBuildRules) {
        if self.mode().build {
            return;
        }
        self.no_build.rules = rules;
        self.actors.iter_mut().for_each(|a| a.buffer = rules.buffer);
        self.strengthen_walls();
    }

    /// How many times stronger this world object is than the island says: 1 for everything but walls, and 1 for
    /// walls in a match with building. `ObjState::hp` counts it in, `Harvest::hp` does not.
    pub fn wall_strength(&self, object: u32) -> f32 {
        let mesh = self.world.objects.get(object as usize).map_or(usize::MAX, |o| o.mesh.0 as usize);
        if self.no_build.walls.get(mesh) == Some(&true) {
            self.no_build.rules.walls
        } else {
            1.0
        }
    }

    /// Gives every standing wall the strength it has in this mode.
    pub(crate) fn strengthen_walls(&mut self) {
        if self.mode().build {
            return;
        }
        for i in 0..self.objects.len() {
            let Some(harvest) = self.world.objects.get(i).and_then(|o| o.harvest) else { continue };
            self.objects[i].hp = harvest.hp.max(1.0) * self.wall_strength(i as u32);
        }
    }

    /// (points left, points when full); None in a match with building.
    pub fn buffer(&self, id: ActorId) -> Option<(f32, f32)> {
        if self.mode().build {
            return None;
        }
        self.actors.get(id as usize).map(|a| (a.buffer, self.no_build.rules.buffer))
    }

    pub(crate) fn refill_buffers(&mut self) {
        if self.mode().build {
            return;
        }
        let (now, full) = (self.time, self.no_build.rules.buffer);
        for a in self.actors.iter_mut().filter(|a| a.stands() && now - a.buffer_hit >= BUFFER_WAIT) {
            a.buffer = (a.buffer + full / BUFFER_FILL * DT).min(full);
        }
    }

    /// What lies on the ground instead of this: ammunition where a match with building has materials. Every item
    /// that comes into the world passes here, also those of other crates.
    pub(crate) fn loot_for_mode(&self, stack: Stack) -> Stack {
        if self.mode().build {
            return stack;
        }
        match stack.item {
            ItemKind::Wood => inventory::ammo_pack(0),
            ItemKind::Brick => inventory::ammo_pack(1),
            ItemKind::Metal => inventory::ammo_pack(3),
            _ => stack,
        }
    }
}

/// Is there anything in front of his health? Then a hit rings instead of thudding.
pub(crate) fn guarded(a: &Actor) -> bool {
    a.shield > 0.0 || a.buffer > 0.0
}

/// Takes everything that has to do with building out of the buttons.
pub(crate) fn without_building(input: &mut InputFrame) {
    input.build_toggle = false;
    input.build_piece = None;
    input.edit_pressed = false;
    input.rotate_pressed = false;
    input.cycle_material = false;
}
