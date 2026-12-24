//! The mode without building: no piece, no material, and a buffer in front of the shield that comes back.
mod common;
mod script;
use common::*;
use pal_core::mode::{MatchMode, TeamPlan, TeamSize};
use pal_core::*;
use pal_sim::*;
use script::Script;
use std::sync::Arc;
use GameEvent as E;

fn no_build(size: TeamSize, own: usize, seed: u64, forest: bool) -> Sim {
    let r = reg();
    let mode = MatchMode { team: size, build: false };
    let plan = TeamPlan::new(size, own, if forest { mode.players(50) } else { 3 });
    let cfg = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: !forest };
    let mut s = Sim::with_mode(Arc::new(world(&r, forest)), &r, &cfg, &plan, mode);
    if !forest {
        s.storm.active = false;
        s.events.clear();
    }
    s
}

fn hurt(s: &mut Sim, amount: f32, direct: bool) {
    assert!(s.harm(0, Some(1), amount, Vec3::ZERO, None, direct));
}

#[test]
fn the_buffer_goes_first_and_comes_back() {
    let mut s = no_build(TeamSize::Solo, 1, 3, false);
    run(&mut s, 5, |_, _, _| {});
    s.actors[0].shield = 40.0;
    assert_eq!(s.buffer(0), Some((BUFFER, BUFFER)));
    hurt(&mut s, 30.0, false);
    assert_eq!((s.buffer(0), s.actors[0].shield, s.actors[0].health), (Some((20.0, BUFFER)), 40.0, 100.0));
    assert_eq!(count(&s.events, |e| matches!(e, E::ShieldBreak { .. })), 0);
    hurt(&mut s, 70.0, false);
    assert_eq!((s.actors[0].buffer, s.actors[0].shield, s.actors[0].health), (0.0, 0.0, 90.0));
    assert_eq!(count(&s.events, |e| matches!(e, E::ShieldBreak { actor: 0, .. })), 1);
    assert_eq!(dealt(&s.events, 0), 100.0);

    let wait = (BUFFER_WAIT / DT) as usize;
    run(&mut s, wait - 3, |_, _, _| {});
    assert_eq!(s.actors[0].buffer, 0.0, "not before {BUFFER_WAIT} s");
    run(&mut s, (BUFFER_FILL / DT / 2.0) as usize, |_, _, _| {});
    assert!((s.actors[0].buffer - BUFFER / 2.0).abs() < 1.5, "{}", s.actors[0].buffer);
    run(&mut s, (BUFFER_FILL / DT) as usize, |_, _, _| {});
    assert_eq!(s.actors[0].buffer, BUFFER);

    hurt(&mut s, 20.0, true);
    assert_eq!((s.actors[0].buffer, s.actors[0].health), (BUFFER, 70.0), "the Squall and falls go past it");
    hurt(&mut s, 1000.0, false);
    assert!(!s.actors[0].alive && s.actors[0].buffer == 0.0);
}

#[test]
fn with_building_there_is_no_buffer() {
    let mut s = arena(&[Vec3::ZERO, vec3(20.0, 0.0, 0.0), vec3(40.0, 0.0, 0.0)]);
    run(&mut s, 60, |_, _, _| {});
    assert_eq!((s.buffer(0), s.actors[0].buffer), (None, 0.0));
}

#[test]
fn the_squall_and_falls_go_past_the_buffer() {
    let mut s = no_build(TeamSize::Solo, 1, 3, false);
    hurt(&mut s, 20.0, false);
    let left = s.actors[0].buffer;
    s.actors[0].mv.pos.y = Y + 18.0;
    s.actors[0].mv.fall_from = Y + 18.0;
    s.actors[0].mv.grounded = false;
    run(&mut s, 180, |_, _, _| {});
    let landed = s.actors[0].health;
    assert!(landed < 100.0 && s.actors[0].buffer == left, "a fall: {landed}, {}", s.actors[0].buffer);

    // Squall over everybody: it takes health every second and does not hold the buffer back
    s.storm.active = true;
    (s.storm.center, s.storm.radius, s.storm.timer) = (Vec2::splat(9000.0), 1.0, 60.0);
    s.actors.iter_mut().for_each(|a| a.health = 100.0);
    run(&mut s, ((BUFFER_WAIT + BUFFER_FILL) / DT) as usize - 180, |_, _, _| {});
    assert!(s.actors[0].in_storm && s.actors[0].health < 100.0);
    assert_eq!(s.actors[0].buffer, BUFFER, "full on time in the middle of the Squall");
}

/// A field with one of each thing, 20 m apart; the actors stand far away.
fn things(names: &[&str], build: bool) -> Sim {
    let mut r = reg();
    for name in names {
        r.add(name, mesh::bbox(vec3(5.0, 4.0, 0.4), 0.0, 1).at(Vec3::Y * 2.0), vec![Shape::boxy(Vec3::Y * 2.0, vec3(5.0, 4.0, 0.4))]);
    }
    let mut w = world(&r, false);
    let harvest = Some(Harvest { res: Resource::Wood, hp: 200.0, yield_: 26 });
    for (i, name) in names.iter().enumerate() {
        let pos = vec3(i as f32 * 20.0, Y, -1.7);
        w.objects.push(WorldObject { mesh: r.id(name), pos, rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest, surface: Surface::Wood, solid: true });
    }
    let cfg = SimConfig { seed: 5, bots: 1, ground_start: true };
    let mode = MatchMode { team: TeamSize::Solo, build };
    let mut s = Sim::with_mode(Arc::new(w), &r, &cfg, &TeamPlan::solo(2), mode);
    s.storm.active = false;
    s.events.clear();
    for (i, x) in [(0, 0.0), (1, 300.0)] {
        s.actors[i].mv = pal_move::MoveState::spawn(vec3(x, Y, 0.0), 0.0, MoveMode::Ground);
        s.actors[i].mv.grounded = true;
    }
    s
}

/// Blows of 25 from outside the sim (vehicles, fuel) until object `i` is gone.
fn blows(s: &mut Sim, i: u32) -> u32 {
    let mut n = 0;
    while s.objects[i as usize].alive && n < 1000 {
        s.harm_solid(phys::Owner::Object(i), 25.0, Vec3::ZERO);
        n += 1;
    }
    n
}

/// Ticks of holding the trigger until the wall in front of actor 0 is gone.
fn ticks_to_open(build: bool, item: Option<ItemKind>) -> u32 {
    let mut s = things(&["kit/brick/wall_window.c"], build);
    if let Some(item) = item {
        arm(&mut s, 0, item);
        s.actors[0].slots[0] = s.actors[0].slots[0].map(|stack| Stack { mag: 500, ..stack });
    }
    let mut n = 0;
    while s.objects[0].alive && n < 3000 {
        run(&mut s, 1, |s, _, i| {
            look_at(s, 0, vec3(0.0, Y + 1.3, -1.5), &mut i[0]);
            i[0].fire = true;
        });
        n += 1;
    }
    n
}

#[test]
fn walls_are_stronger_in_this_mode_only() {
    let names = ["kit/brick/wall_window.c", "clutter/wall_stone", "nature/rock_m_a", "nature/oak_a", "clutter/car_sedan", "clutter/fence_wood", "kit/brick/hood"];
    let mut with = things(&names, true);
    let mut without = things(&names, false);
    let count = |s: &mut Sim| (0..names.len() as u32).map(|i| blows(s, i)).collect::<Vec<_>>();
    assert_eq!(count(&mut with), [8; 7]);
    assert_eq!(count(&mut without), [24, 24, 24, 8, 8, 8, 8], "walls {WALL_FACTOR} times, nothing else");

    let mut other = things(&names, false);
    other.set_no_build_rules(NoBuildRules { buffer: 75.0, walls: 2.0 });
    assert_eq!((other.buffer(0), other.actors[1].buffer), (Some((75.0, 75.0)), 75.0));
    assert_eq!(count(&mut other), [16, 16, 16, 8, 8, 8, 8]);
    let mut build = things(&names, true);
    build.set_no_build_rules(NoBuildRules { buffer: 75.0, walls: 2.0 });
    assert_eq!((build.actors[0].buffer, count(&mut build)), (0.0, vec![8; 7]), "no effect with building");
}

#[test]
fn bullets_and_rockets_need_longer_and_the_pickaxe_does_not() {
    let rifle = |build| ticks_to_open(build, Some(ItemKind::AssaultRifle));
    let (with, without) = (rifle(true), rifle(false));
    assert!((2.5..3.5).contains(&(without as f32 / with as f32)), "rifle {with} and {without} ticks");
    assert_eq!(ticks_to_open(true, None), ticks_to_open(false, None), "pickaxe");
    println!("a house wall falls to a rifle after {:.1} s with building, {:.1} s without", with as f32 * DT, without as f32 * DT);
}

#[test]
fn whole_matches_without_a_piece_or_a_material() {
    for (size, own, seed) in [(TeamSize::Solo, 1, 11), (TeamSize::Squad, 2, 12)] {
        let mut s = no_build(size, own, seed, true);
        let mut players = Script::new(s.actors.len(), seed);
        let mut inputs = vec![InputFrame::default(); s.actors.len()];
        let (mut ticks, mut harvested, mut broken) = (0, 0, 0);
        while s.phase != Phase::Over && ticks < 60 * 60 * 20 {
            players.think(&s, &mut inputs);
            for (i, input) in inputs.iter_mut().enumerate() {
                // everybody hammers on the build keys as well
                let turn = (ticks + i) % 240;
                input.build_toggle = turn == 0;
                input.build_piece = (turn == 20).then_some(PieceKind::Ramp);
                input.edit_pressed = turn == 40;
                input.cycle_material = turn == 60;
            }
            s.step(&inputs);
            ticks += 1;
            for e in std::mem::take(&mut s.events) {
                match e {
                    E::HarvestHit { amount, .. } => {
                        harvested += 1;
                        assert_eq!(amount, 0);
                    }
                    E::ShieldBreak { .. } => broken += 1,
                    E::EditStart { .. } | E::PiecePlaced { .. } => panic!("{e:?}"),
                    _ => {}
                }
            }
            assert!(s.build.pieces.is_empty());
            if ticks % 60 == 0 {
                assert!(s.pickups.iter().all(|p| !matches!(p.stack.item, ItemKind::Wood | ItemKind::Brick | ItemKind::Metal)));
                assert!(s.actors.iter().all(|a| a.res == [0; 3] && a.build_piece.is_none() && (0.0..=BUFFER).contains(&a.buffer)));
            }
        }
        println!("no build: {size:?} over after {:.1} min, {harvested} harvest hits, {broken} guards broken", s.time / 60.0);
        assert_eq!(s.phase, Phase::Over);
    }
}
