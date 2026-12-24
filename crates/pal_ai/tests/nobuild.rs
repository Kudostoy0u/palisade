//! Bots in a match without building: what counts as cover, how they use it, and that nobody ever builds.
use pal_ai::{bot::Act, cover, *};
use pal_core::{mode::*, *};
use pal_sim::*;
use std::sync::{Arc, OnceLock};

type Island = (MeshRegistry, Arc<WorldData>);

fn island() -> &'static Island {
    static ISLAND: OnceLock<Island> = OnceLock::new();
    ISLAND.get_or_init(|| {
        let mut reg = MeshRegistry::new();
        pal_world::proxy::fill(&mut reg);
        let world = pal_world::generate(1, &reg);
        (reg, Arc::new(world))
    })
}

/// A flat field with one `name` of the given shape at (0, 0); actor 0 is a bot at `bot`, actor 1 a person at `person`.
fn field(shape: Shape, bot: Vec3, person: Vec3) -> (Sim, AiDirector, Vec<InputFrame>) {
    let mut reg = MeshRegistry::new();
    let thing = reg.add("clutter/wall_stone", mesh::bbox(vec3(6.0, 2.5, 0.6), 0.0, 1).at(Vec3::Y * 1.25), vec![shape]);
    let object = WorldObject { mesh: thing, pos: Vec3::ZERO, rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true };
    let terrain = Terrain { hf: phys::HeightField::flat(65, 32.0, 0.0), splat_a: vec![], splat_b: vec![], tint: vec![] };
    let world = WorldData { terrain, objects: vec![object], loot: vec![], pois: vec![], water: vec![], map: Image::new(1, 1), lobby: Vec3::ZERO };
    let config = SimConfig { seed: 3, bots: 1, ground_start: true };
    let mut sim = Sim::with_mode(Arc::new(world), &reg, &config, &TeamPlan::solo(2), MatchMode { team: TeamSize::Solo, build: false });
    sim.storm.active = false;
    for (actor, at) in sim.actors.iter_mut().zip([bot, person]) {
        actor.mv = pal_move::MoveState::spawn(at, 0.0, MoveMode::Ground);
        actor.mv.grounded = true;
        actor.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1));
        actor.selected = 1;
        actor.ammo = [200; 5];
    }
    let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, 3);
    ai.drive(&sim, 0, true);
    ai.drive(&sim, 1, false);
    let inputs = vec![InputFrame::default(); 2];
    (sim, ai, inputs)
}

/// The person stands still and hits the bot four times a second for `seconds`; true if the bot was hidden for a second.
fn takes_cover(shape: Shape, seconds: f32) -> bool {
    let person = vec3(0.0, 0.0, -30.0);
    let (mut sim, mut ai, mut inputs) = field(shape, vec3(3.0, 0.0, 5.0), person);
    let mut hidden = 0.0f32;
    for tick in 0..(seconds / DT) as u32 {
        ai.think(&sim, &mut inputs);
        let bot = sim.actors[0].mv.pos;
        let in_view = !cover::hidden(&sim, person + Vec3::Y * 1.6, bot);
        if tick % 15 == 0 && in_view {
            sim.harm(0, Some(1), 8.0, bot, Some(ItemKind::AssaultRifle), false);
        }
        // the person looks at him and does not move
        let (yaw, pitch) = math::dir_to_yaw_pitch(bot - person);
        inputs[1] = InputFrame { yaw, pitch, ..Default::default() };
        sim.actors[0].health = 100.0;
        sim.actors[1].health = 100.0;
        sim.step(&inputs);
        sim.events.clear();
        hidden = if in_view { 0.0 } else { hidden + DT };
        if hidden > 1.0 {
            return true;
        }
    }
    false
}

#[test]
fn a_wall_is_cover_and_a_trunk_is_not() {
    let wall = Shape::boxy(vec3(0.0, 1.25, 0.0), vec3(6.0, 2.5, 0.6));
    let trunk = Shape::Cyl { c: Vec3::ZERO, r: 0.3, h: 6.0 };
    let kerb = Shape::boxy(vec3(0.0, 0.4, 0.0), vec3(6.0, 0.8, 0.6));
    let eye = vec3(0.0, 1.6, -20.0);
    let behind = |shape| cover::hidden(&field(shape, Vec3::Z * 50.0, Vec3::X * 90.0).0, eye, vec3(0.0, 0.0, 1.2));
    assert_eq!((behind(wall), behind(trunk), behind(kerb)), (true, false, false));
}

#[test]
fn under_fire_a_bot_runs_behind_the_wall() {
    let wall = Shape::boxy(vec3(0.0, 1.25, 0.0), vec3(6.0, 2.5, 0.6));
    assert!(takes_cover(wall, 12.0));
}

#[test]
fn a_match_without_building_ends_with_nothing_built() {
    let (reg, world) = island();
    let config = SimConfig { seed: 7, bots: 49, ground_start: false };
    let mode = MatchMode { team: TeamSize::Solo, build: false };
    let play = || {
        let mut sim = Sim::with_mode(world.clone(), reg, &config, &TeamPlan::solo(50), mode);
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, 7);
        ai.drive(&sim, 0, true);
        let mut inputs = vec![InputFrame::default(); sim.actors.len()];
        while sim.phase != Phase::Over && sim.time < 1320.0 {
            ai.think(&sim, &mut inputs);
            sim.step(&inputs);
            assert!(sim.build.pieces.is_empty());
            assert!(sim.actors.iter().all(|a| a.res == [0; 3]), "materials at {:.0} s", sim.time);
            assert!((0..50).all(|id| ai.bot(id).is_none_or(|b| !matches!(b.act, Act::Harvest(_)))), "somebody chops wood");
            sim.events.clear();
        }
        assert_eq!(sim.phase, Phase::Over, "not finished");
        (sim.tick, sim.actors.iter().map(|a| a.mv.pos.x.to_bits() as u64).fold(0u64, |h, x| h.rotate_left(7) ^ x))
    };
    assert_eq!(play(), play(), "the same match twice");
}
