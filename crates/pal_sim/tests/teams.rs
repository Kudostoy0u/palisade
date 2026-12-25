//! Teams: mates and their builds take no harm, the last team wins, and a place belongs to a team.
mod common;
mod script;
use common::*;
use pal_build::{Placement, SlotKey};
use pal_core::mode::{MatchMode, TeamPlan, TeamSize};
use pal_core::*;
use pal_sim::*;
use script::Script;
use std::sync::Arc;
use GameEvent as E;

/// Actors on an empty plain in teams of `size`: 0 and 1 are the first duo, 2 and 3 the second, and so on.
fn teams(size: TeamSize, spots: &[Vec3]) -> Sim {
    let r = reg();
    let plan = TeamPlan::new(size, size.people(), spots.len() as u32);
    let cfg = SimConfig { seed: 3, bots: spots.len() as u32 - 1, ground_start: true };
    let mode = MatchMode { team: size, build: true };
    let mut s = Sim::with_mode(Arc::new(world(&r, false)), &r, &cfg, &plan, mode);
    for (a, p) in s.actors.iter_mut().zip(spots) {
        a.mv = pal_move::MoveState::spawn(*p + Vec3::Y * Y, 0.0, MoveMode::Ground);
        a.mv.grounded = true;
    }
    s.storm.active = false;
    s.events.clear();
    s
}

/// Two duos: 0 looks at `target` from 5 m; the others stand far away.
fn facing(target: usize) -> Sim {
    let mut spots = [vec3(0.0, 0.0, 0.0), vec3(60.0, 0.0, 0.0), vec3(80.0, 0.0, 0.0), vec3(100.0, 0.0, 0.0)];
    spots[target] = vec3(0.0, 0.0, -5.0);
    teams(TeamSize::Duo, &spots)
}

fn out(s: &mut Sim, id: ActorId) {
    assert!(s.harm(id, None, 1000.0, Vec3::ZERO, None, true));
}

fn wall(s: &mut Sim, owner: ActorId) -> u32 {
    let key = SlotKey { cell: IVec3::new(0, 1, -1), kind: PieceKind::Wall, edge: 0 };
    let placed = s.build.place(&Placement { key, rot: 0, valid: true }, Resource::Wood, owner, &mut s.phys);
    let id = placed.expect("a wall on open ground");
    if let Some(p) = s.build.pieces.get_mut(&id) {
        p.built = 1.0;
        p.hp = p.max_hp;
    }
    id
}

/// The middle of a wall, at the height of the shoulder.
fn middle(s: &Sim, wall: u32) -> Vec3 {
    let at = s.build.xform(wall).w_axis;
    vec3(at.x, Y + 1.3, at.z)
}

#[test]
fn no_weapon_harms_a_mate_and_every_one_harms_a_rival() {
    use ItemKind::*;
    for item in [AssaultRifle, PumpShotgun, Sniper, Launcher, Pickaxe] {
        for (target, mate) in [(1, true), (2, false)] {
            let mut s = facing(target);
            if item == Pickaxe {
                s.actors[target].mv.pos.z = -1.4;
            } else {
                arm(&mut s, 0, item);
            }
            let ev = run(&mut s, 60 * 5, |s, t, i| {
                aim_at(s, 0, target, &mut i[0]);
                i[0].fire = t < 40 && t % 20 < 10;
            });
            let lost = dealt(&ev, target as u32);
            println!("teams: {item:?} at a {}: {lost:.0}", if mate { "mate" } else { "rival" });
            assert!(if mate { lost == 0.0 } else { lost > 0.0 }, "{item:?} at {target}: {lost}");
        }
    }
}

/// Throws one grenade from the same place in the same way; gives back where it went off and what happened.
fn throw(s: &mut Sim) -> (Vec3, Vec<E>) {
    arm(s, 0, ItemKind::Grenade);
    let ev = run(s, 60 * 6, |s, t, i| {
        look_at(s, 0, vec3(0.0, Y, -6.0), &mut i[0]);
        i[0].fire = (30..60).contains(&t);
    });
    let blast = ev.iter().find_map(|e| if let E::Explosion { pos, .. } = e { Some(*pos) } else { None });
    (blast.expect("it went off"), ev)
}

#[test]
fn a_grenade_harms_the_rival_and_not_the_mate_beside_him() {
    let far = [vec3(0.0, 0.0, 0.0), vec3(60.0, 0.0, 0.0), vec3(80.0, 0.0, 0.0), vec3(100.0, 0.0, 0.0)];
    let (at, _) = throw(&mut teams(TeamSize::Duo, &far));
    let mut near = far;
    near[1] = vec3(at.x + 1.5, 0.0, at.z);
    near[2] = vec3(at.x - 1.5, 0.0, at.z);
    let (_, ev) = throw(&mut teams(TeamSize::Duo, &near));
    println!("teams: grenade {:.0} m away, mate {:.0}, rival {:.0}", at.length(), dealt(&ev, 1), dealt(&ev, 2));
    assert!(dealt(&ev, 1) == 0.0 && dealt(&ev, 2) > 0.0);
}

/// What other crates report (vehicles, fuel) goes through `harm`.
#[test]
fn harm_from_other_crates_spares_mates() {
    let mut s = facing(1);
    assert!(!s.harm(1, Some(0), 60.0, Vec3::ZERO, None, false));
    assert_eq!(s.actors[1].health, 100.0);
    assert!(s.harm(2, Some(0), 60.0, Vec3::ZERO, None, false));
    assert!(s.harm(0, Some(0), 10.0, Vec3::ZERO, None, false), "nobody is spared by himself");
    assert!(s.harm(1, None, 10.0, Vec3::ZERO, None, false), "a fall or the Squall spares nobody");
}

#[test]
fn a_mate_in_the_line_of_fire_does_not_stop_the_shot() {
    for item in [ItemKind::AssaultRifle, ItemKind::Sniper] {
        let mut s = facing(1);
        s.actors[2].mv.pos = vec3(0.0, Y, -12.0);
        arm(&mut s, 0, item);
        let ev = run(&mut s, 120, |s, t, i| {
            aim_at(s, 0, 2, &mut i[0]);
            i[0].ads = true;
            i[0].fire = (60..65).contains(&t);
        });
        assert!(dealt(&ev, 2) > 0.0 && dealt(&ev, 1) == 0.0, "{item:?}");
    }
}

#[test]
fn builds_of_mates_stand_and_everybody_in_the_team_edits_them() {
    // owner of the wall: himself, his mate, a rival
    for (owner, breaks, edits) in [(0, true, true), (1, false, true), (2, true, false)] {
        for item in [ItemKind::AssaultRifle, ItemKind::Launcher, ItemKind::Pickaxe] {
            let mut s = teams(TeamSize::Duo, &[vec3(2.5, 0.0, -3.0), vec3(60.0, 0.0, 0.0), vec3(80.0, 0.0, 0.0), vec3(100.0, 0.0, 0.0)]);
            let id = wall(&mut s, owner);
            let mid = middle(&s, id);
            let full = s.build.pieces[&id].hp;
            if item != ItemKind::Pickaxe {
                arm(&mut s, 0, item);
            }
            run(&mut s, 90, |s, t, i| {
                look_at(s, 0, mid, &mut i[0]);
                i[0].fire = t < 60;
            });
            let hp = s.build.pieces.get(&id).map_or(0.0, |p| p.hp);
            assert_eq!(hp < full, breaks, "{item:?} at a wall of {owner}: {hp} of {full}, wall at {mid}");
        }
        let mut s = teams(TeamSize::Duo, &[vec3(2.5, 0.0, -3.0), vec3(60.0, 0.0, 0.0), vec3(80.0, 0.0, 0.0), vec3(100.0, 0.0, 0.0)]);
        let id = wall(&mut s, owner);
        let mid = middle(&s, id);
        let ev = run(&mut s, 2, |s, t, i| {
            look_at(s, 0, mid, &mut i[0]);
            i[0].edit_pressed = t == 1;
        });
        assert_eq!(count(&ev, |e| matches!(e, E::EditStart { actor: 0 })) == 1, edits, "wall of {owner}");
    }
}

#[test]
fn a_vehicle_can_ask_whose_wall_it_is() {
    let mut s = facing(1);
    let id = wall(&mut s, 1);
    let wall = phys::Owner::Piece(id);
    assert!(s.spares(Some(0), wall));
    assert!(!s.spares(Some(1), wall) && !s.spares(Some(2), wall) && !s.spares(None, wall));
}

#[test]
fn the_match_goes_on_until_one_team_is_left() {
    let spots: Vec<Vec3> = (0..6).map(|k| vec3(k as f32 * 30.0, 0.0, 0.0)).collect();
    let mut s = teams(TeamSize::Duo, &spots);
    s.downs = false; // a hit means out here; with people going down: tests/down.rs
    out(&mut s, 0);
    assert_eq!((s.actors[0].place, s.phase), (0, Phase::Playing), "his mate still plays: no place yet");
    out(&mut s, 2);
    out(&mut s, 3);
    assert_eq!((s.actors[2].place, s.actors[3].place, s.teams_left()), (3, 3, 2));
    assert_eq!(count(&s.events, |e| matches!(e, E::MatchLost { .. })), 0);
    out(&mut s, 5);
    assert_eq!(s.phase, Phase::Playing);
    out(&mut s, 4);
    assert_eq!((s.phase, s.winner), (Phase::Over, Some(1)));
    assert_eq!(s.actors.iter().map(|a| a.place).collect::<Vec<_>>(), [1, 1, 3, 3, 2, 2]);
    assert_eq!(count(&s.events, |e| matches!(e, E::MatchWon { actor: 0 | 1 })), 2, "the member who is out hears it too");
    assert_eq!(count(&s.events, |e| matches!(e, E::MatchWon { .. })), 2);
    let teams_out: Vec<(u32, u32)> = s.events.iter().filter_map(|e| if let E::TeamOut { team, place } = e { Some((*team, *place)) } else { None }).collect();
    assert_eq!(teams_out, [(1, 3), (2, 2)]);
}

#[test]
fn the_player_has_lost_when_his_team_is_out() {
    let mut s = facing(1);
    out(&mut s, 0);
    assert_eq!(count(&s.events, |e| matches!(e, E::MatchLost { .. })), 0);
    out(&mut s, 1);
    assert_eq!(count(&s.events, |e| matches!(e, E::MatchLost { place: 2 })), 1);
    assert_eq!((s.winner, s.actors[0].place, s.actors[1].place), (Some(2), 2, 2));
}

/// One blast, or one second of the Squall, that is deadly for everybody left.
#[test]
fn two_last_teams_falling_in_one_tick_leave_one_winner() {
    for squall in [true, false] {
        let mut s = teams(TeamSize::Duo, &[vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(2.0, 0.0, 0.0), vec3(1.0, 0.0, 1.0), vec3(200.0, 0.0, 0.0), vec3(210.0, 0.0, 0.0)]);
        out(&mut s, 4);
        out(&mut s, 5);
        s.actors.iter_mut().for_each(|a| a.health = 1.0);
        let ev = if squall {
            s.storm.active = true;
            s.storm.center = vec2(5000.0, 0.0);
            s.storm.radius = 1.0;
            s.storm.dps = 10.0;
            run(&mut s, 90, |_, _, _| {})
        } else {
            s.projectiles.push(Projectile { id: 9000, item: ItemKind::Grenade, rarity: Rarity::Common, owner: 0, pos: vec3(1.0, Y + 0.4, 0.4), vel: Vec3::ZERO, fuse: 0.01, age: 1.0, from: Vec3::ZERO });
            run(&mut s, 90, |_, _, _| {})
        };
        let winners: Vec<u32> = ev.iter().filter_map(|e| if let E::MatchWon { actor } = e { Some(*actor) } else { None }).collect();
        assert_eq!(s.phase, Phase::Over, "squall {squall}");
        assert_eq!(winners.len(), 2, "squall {squall}: {winners:?}");
        assert!(s.mates(winners[0], winners[1]) && s.winner.is_some_and(|w| s.actors[w as usize].alive));
        assert_eq!(s.actors[..4].iter().filter(|a| a.place == 1).count(), 2);
        assert_eq!(s.actors[..4].iter().filter(|a| a.place == 2).count(), 2);
    }
}

#[test]
fn whole_matches_in_every_size() {
    for (size, own, seed) in [(TeamSize::Duo, 2, 4), (TeamSize::Trio, 1, 5), (TeamSize::Squad, 4, 6), (TeamSize::Squad, 3, 7)] {
        let r = reg();
        let mode = MatchMode { team: size, build: true };
        let plan = TeamPlan::new(size, own, mode.players(50));
        let cfg = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: seed % 2 == 0 };
        let mut s = Sim::with_mode(Arc::new(world(&r, true)), &r, &cfg, &plan, mode);
        let mut players = Script::new(s.actors.len(), seed);
        let mut inputs = vec![InputFrame::default(); s.actors.len()];
        let (mut hits, mut ticks, mut won) = (0, 0, vec![]);
        while s.phase != Phase::Over && ticks < 60 * 60 * 20 {
            players.think(&s, &mut inputs);
            s.step(&inputs);
            ticks += 1;
            for e in std::mem::take(&mut s.events) {
                match e {
                    E::Damage { target, by: Some(by), .. } => {
                        hits += 1;
                        assert!(!s.mates(target, by), "{by} hurt his mate {target}");
                    }
                    E::MatchWon { actor } => won.push(actor),
                    _ => {}
                }
            }
        }
        println!("teams: {size:?}, own team {own}: {} teams, over after {:.1} min, {hits} hits, winners {won:?}", plan.teams(), s.time / 60.0);
        assert!(s.phase == Phase::Over && hits > 30);
        assert_eq!(won, plan.members(won[0]).collect::<Vec<_>>());
        let mut places: Vec<u32> = (0..plan.teams() as u32).map(|team| {
            let mut of_team = s.actors.iter().filter(|a| plan.team(a.id) == Some(team)).map(|a| a.place);
            let place = of_team.next().unwrap_or(0);
            assert!(of_team.all(|p| p == place), "one place per team");
            place
        }).collect();
        places.sort_unstable();
        assert_eq!(places, (1..=plan.teams() as u32).collect::<Vec<_>>());
    }
}

#[test]
fn a_plan_that_does_not_fit_harms_nobody() {
    let r = reg();
    let cfg = SimConfig { seed: 1, bots: 7, ground_start: true };
    for plan in [TeamPlan::default(), TeamPlan::new(TeamSize::Duo, 2, 4), TeamPlan::new(TeamSize::Squad, 4, 48)] {
        let s = Sim::with_mode(Arc::new(world(&r, false)), &r, &cfg, &plan, MatchMode { team: plan.size, build: true });
        assert_eq!(s.plan().actors(), 8);
    }
}
