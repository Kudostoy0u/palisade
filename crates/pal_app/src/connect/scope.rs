//! The scope's marks: tells the interface how the round of the gun in hand really flies.

use crate::play::{current_gun, Match};
use pal_core::{ItemKind, Vec3};
use pal_ui::{Glass, Reticle, RANGES};

/// The glass for whoever the camera follows.
pub fn view(m: &Match) -> Option<Glass> {
    let actor = m.viewed();
    glass(actor.held()?, &current_gun(actor)?, crate::scene::SUN)
}

/// Metres a round has fallen below its line when it has flown `metres`; 0 for rounds that hit at once.
/// The test compares it with a flight in the simulation, so it fails when the rounds learn to fly otherwise.
pub fn fall(gun: &pal_sim::GunStats, metres: f32) -> f32 {
    let Some((speed, gravity)) = gun.projectile else { return 0.0 };
    let seconds = metres / speed.max(1.0);
    // the simulation adds gravity before it moves the round, so every step falls half a step further
    0.5 * gravity * seconds * (seconds + pal_sim::DT)
}

/// Reticle, marks and light for the scoped gun in hand. None: no scope there, the last picture stays while it fades.
pub fn glass(item: ItemKind, gun: &pal_sim::GunStats, sun: Vec3) -> Option<Glass> {
    if !gun.scoped {
        return None;
    }
    let lead = |pace: f32| gun.projectile.map_or(0.0, |(speed, _)| pace / speed.max(1.0));
    Some(Glass {
        reticle: reticle(item),
        fall: RANGES.map(|metres| fall(gun, metres)),
        lead: [lead(pal_move::RUN), lead(pal_move::SPRINT)],
        sun,
    })
}

/// The heavy rifle and the marksman rifle get their arm here as soon as pal_core knows them.
fn reticle(item: ItemKind) -> Reticle {
    match item {
        ItemKind::Sniper => Reticle::Bolt,
        _ => Reticle::Marksman,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::{phys::HeightField, *};
    use pal_sim::{gun, Projectile, Sim, SimConfig};
    use std::sync::Arc;

    /// Two kilometres of flat ground with nothing in the way.
    fn field() -> Sim {
        let mut reg = MeshRegistry::new();
        reg.add("post", mesh::bbox(Vec3::ONE, 0.1, 1), vec![]);
        let hf = HeightField::flat(65, 32.0, 5.0);
        let place = |i: usize| Poi {
            name: format!("P{i}"),
            pos: Vec2::from_angle(i as f32 * 1.3) * 300.0,
            radius: 70.0,
            named: true,
        };
        let world = WorldData {
            terrain: Terrain { hf, splat_a: vec![], splat_b: vec![], tint: vec![] },
            objects: vec![],
            loot: vec![],
            pois: (0..5).map(place).collect(),
            water: vec![],
            map: Image::new(1, 1),
            lobby: vec3(0.0, 5.0, 0.0),
        };
        let mut sim = Sim::new(Arc::new(world), &reg, &SimConfig { seed: 3, bots: 1, ground_start: true });
        sim.storm.active = false;
        sim
    }

    #[test]
    fn the_marks_show_where_a_round_of_the_simulation_is() {
        let stats = gun(ItemKind::Sniper, Rarity::Rare).expect("the sniper is a gun");
        let glass = glass(ItemKind::Sniper, &stats, Vec3::Y).expect("the sniper has a scope");
        let (speed, _) = stats.projectile.expect("its round travels");
        let start = Vec3::new(0.0, 60.0, 0.0);
        let mut sim = field();
        sim.projectiles.push(Projectile {
            id: 9000,
            item: ItemKind::Sniper,
            rarity: Rarity::Rare,
            owner: 0,
            pos: start,
            vel: Vec3::NEG_Z * speed,
            fuse: 6.0,
            age: 0.0,
            from: start,
        });
        let inputs = vec![InputFrame::default(); sim.actors.len()];
        let (mut last, mut next) = (start, 0);
        while next < RANGES.len() {
            sim.step(&inputs);
            let round = sim.projectiles.iter().find(|p| p.id == 9000).expect("the round is still in the air");
            while next < RANGES.len() && -round.pos.z >= RANGES[next] {
                let part = (RANGES[next] + last.z) / (last.z - round.pos.z);
                let fallen = start.y - (last.y + (round.pos.y - last.y) * part);
                let off = (fallen - glass.fall[next]).abs();
                assert!(off < 0.02, "{} m: fell {fallen}, the mark says {}", RANGES[next], glass.fall[next]);
                next += 1;
            }
            last = round.pos;
        }
    }
}
