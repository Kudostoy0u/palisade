//! The scope: tells the interface how the round of the gun in hand really flies, and keeps the step of the magnification.

use crate::play::{current_gun, Match};
use pal_core::{ItemKind, Vec3};
use pal_input::Zoom;
use pal_ui::{Glass, Reticle, RANGES};

/// The glass for whoever the camera follows.
pub fn view(m: &Match) -> Option<Glass> {
    let actor = m.viewed();
    glass(actor.held()?, &current_gun(actor)?, crate::scene::SUN)
}

/// Is this player looking through a scope?
pub fn up(actor: &pal_sim::Actor) -> bool {
    actor.alive && actor.ads > 0.5 && actor.build_piece.is_none() && current_gun(actor).is_some_and(|gun| gun.scoped)
}

/// Is the scope on its closer step after this tick? Every time it is raised it starts on the first one.
/// Only the picture changes: the simulation, the bots and other players know nothing of it.
pub fn step(closer: bool, asked: Option<Zoom>, up: bool) -> bool {
    match asked {
        _ if !up => false,
        Some(Zoom::Closer) => true,
        Some(Zoom::Back) => false,
        Some(Zoom::Other) => !closer,
        None => closer,
    }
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

/// The thermal rifle retains the original wire ID of the revolver.
fn reticle(item: ItemKind) -> Reticle {
    match item {
        ItemKind::Sniper => Reticle::Bolt,
        ItemKind::HeavySniper => Reticle::Heavy,
        ItemKind::Revolver => Reticle::Thermal,
        _ => Reticle::Marksman,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::{phys::HeightField, *};
    use pal_sim::{gun, Projectile, Sim, SimConfig};
    use std::sync::Arc;

    #[test]
    fn thermal_has_no_drop_marks_and_heavy_uses_its_own_glass() {
        let sight = |item| glass(item, &gun(item, Rarity::Epic).unwrap(), Vec3::Y).unwrap();
        let thermal = sight(ItemKind::Revolver);
        assert_eq!(thermal.reticle, Reticle::Thermal);
        assert_eq!(thermal.fall, [0.0; RANGES.len()]);
        assert_eq!(thermal.lead, [0.0; 2]);
        let heavy = sight(ItemKind::HeavySniper);
        assert_eq!(heavy.reticle, Reticle::Heavy);
        assert!(heavy.fall.iter().all(|drop| *drop > 0.0));
    }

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
    fn a_scope_starts_on_its_first_step() {
        assert!(step(false, Some(Zoom::Other), true) && step(false, Some(Zoom::Closer), true) && step(true, None, true));
        assert!(!step(true, Some(Zoom::Other), true) && !step(true, Some(Zoom::Back), true));
        assert!(!step(true, None, false) && !step(false, Some(Zoom::Closer), false));
    }

    /// What `aim 1 on` in a script is for: a picture of the glint that the player sees.
    #[test]
    fn a_bot_told_to_aim_glints_for_the_player() {
        use crate::{play::{MatchCfg, ME}, cli::Start};
        let cfg = MatchCfg {
            seed: 3,
            lineup: crate::connect::teams::Lineup { plan: mode::TeamPlan::solo(2), outfits: vec![] },
            mode: Default::default(),
            skill: 0.5,
            start: Start::Ground,
            autoplay: false,
            outfit: 0,
            time_scale: 1.0,
            realtime: false,
            join: None,
        };
        let mut game = Match::with(field(), Default::default(), None, cfg);
        for (actor, z) in [(0, 0.0), (1, -200.0)] {
            game.sim.actors[actor].mv = pal_move::MoveState::spawn(vec3(0.0, 5.0, z), 0.0, MoveMode::Ground);
        }
        let bot = &mut game.sim.actors[1];
        bot.slots[0] = Some(pal_sim::Stack::new(ItemKind::Sniper, Rarity::Rare, 1));
        bot.selected = 1;
        let (mut input, settings) = (pal_input::Input::new(), Settings::default());
        let mut glint_after = |aiming: Vec<ActorId>| {
            game.aiming = aiming;
            for _ in 0..90 {
                game.advance(1.0 / 60.0, &mut input, pal_input::Gate::None, &settings, &mut vec![]);
            }
            game.sim.glint(1, ME, game.me().mv.eye())
        };
        assert_eq!(glint_after(vec![]), 0.0);
        assert!(glint_after(vec![1]) > 0.999);
        assert_eq!(glint_after(vec![]), 0.0);
        assert_eq!(glint_after(vec![77]), 0.0, "nobody there is no crash");
    }

    /// The camera of the game on both steps: the mark covers the round at its range, and the second step shows twice as much.
    #[test]
    fn the_marks_are_true_on_both_steps() {
        let stats = gun(ItemKind::Sniper, Rarity::Rare).expect("the sniper is a gun");
        let glass = glass(ItemKind::Sniper, &stats, Vec3::Y).expect("the sniper has a scope");
        let (speed, gravity) = stats.projectile.expect("its round travels");
        let sim = field();
        let mut seen = vec![];
        for closer in [false, true] {
            let mut rig = pal_move::CameraRig::default();
            (rig.scope_step, rig.ads_fov) = (closer as u8 as f32, stats.ads_fov_mul);
            let look = pal_move::CamInput {
                pos: Vec3::new(0.0, 5.0, 0.0), yaw: 0.0, pitch: 0.0, mode: MoveMode::Ground, crouch: false, sprint: false,
                ads: 1.0, scoped: true, building: false, fov_deg: 80.0, kick: Vec2::ZERO, vel: Vec3::ZERO,
            };
            let mut cam = rig.update(&look, &sim.phys, pal_sim::DT);
            for _ in 0..60 {
                cam = rig.update(&look, &sim.phys, pal_sim::DT);
            }
            let edge = (cam.fov_y * 0.5).tan();
            for (metres, fall) in RANGES.iter().zip(glass.fall) {
                // step by step as the simulation flies it
                let (mut at, mut vel) = (cam.pos, cam.fwd() * speed);
                while cam.pos.distance(at) < *metres {
                    vel.y -= gravity * pal_sim::DT;
                    let left = metres - cam.pos.distance(at);
                    at += vel * pal_sim::DT.min(left / speed + 1e-5);
                }
                let view = cam.rot.inverse() * (at - cam.pos);
                let (round, mark) = (view.y / view.z / edge, fall / metres / edge);
                let off = (round - mark).abs() * edge * metres;
                assert!(off < 0.15, "closer {closer}, {metres} m: {off} m beside the mark");
            }
            seen.push(edge);
        }
        assert!((seen[0] / seen[1] - 2.0).abs() < 1e-3, "{seen:?}");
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
