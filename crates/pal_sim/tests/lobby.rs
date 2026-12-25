//! The wait for the Courier: breaking and building work as in the match, and at departure nothing of it has happened.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use std::sync::Arc;
use GameEvent as E;

const PEOPLE: u32 = 24;
const WAIT: f32 = 45.0;

/// A small wood with loot on the ground, and round the start place blocks that carry a locker and loose loot.
fn start_place(r: &MeshRegistry) -> Arc<WorldData> {
    let mut w = world(r, true);
    for k in 0..6 {
        let p = Vec2::from_angle(k as f32 * 1.047) * 13.0;
        let at = vec3(p.x, Y, p.y);
        w.objects.push(WorldObject {
            mesh: r.id("block"),
            pos: at,
            rot: Quat::from_rotation_y(k as f32),
            scale: 1.0,
            tint: [255; 4],
            harvest: Some(Harvest { res: Resource::Brick, hp: 300.0, yield_: 40 }),
            surface: Surface::Brick,
            solid: true,
        });
        for (x, kind) in [(0.0, LootKind::Chest), (1.8, LootKind::Floor), (-1.8, LootKind::AmmoBox)] {
            let pos = at + Quat::from_rotation_y(k as f32) * vec3(x, 4.0, 0.0);
            w.loot.push(LootSpot { pos, yaw: 0.0, kind });
        }
    }
    Arc::new(w)
}

fn waiting(r: &MeshRegistry, w: &Arc<WorldData>) -> Sim {
    let mut s = Sim::new(w.clone(), r, &SimConfig { seed: 5, bots: PEOPLE - 1, ground_start: false });
    s.lobby_t = WAIT;
    s
}

fn hold(yaw: f32) -> InputFrame {
    InputFrame { yaw, ..Default::default() }
}

/// Everybody goes for the nearest thing that breaks, and now and then builds or edits with what it gave.
fn wild(s: &Sim, i: usize, t: usize) -> InputFrame {
    let a = &s.actors[i];
    let things = s.world.objects.iter().zip(&s.objects).filter(|(o, st)| st.alive && o.harvest.is_some());
    let Some((o, _)) = things.min_by(|x, y| x.0.pos.distance_squared(a.mv.pos).total_cmp(&y.0.pos.distance_squared(a.mv.pos))) else {
        return hold(0.0);
    };
    let mut inp = hold(0.0);
    let clock = (t + i * 37) % 240;
    look_at(s, i, vec3(o.pos.x, a.mv.pos.y + 1.2, o.pos.z), &mut inp);
    if clock < 50 && a.res.iter().any(|n| *n >= 10) {
        let kinds = [PieceKind::Wall, PieceKind::Ramp, PieceKind::Floor, PieceKind::Pyramid];
        inp.build_piece = (clock == 0).then(|| kinds[(t / 240 + i) % 4]);
        inp.fire = clock > 5;
        return inp;
    }
    inp.edit_pressed = clock == 60 || clock == 80;
    inp.build_toggle = a.build_piece.is_some() && clock == 90;
    inp.fire = clock > 66 && clock < 72 || clock > 95;
    inp.mv.y = if a.mv.pos.distance(o.pos) > 1.4 { 1.0 } else { 0.0 };
    inp.use_pressed = t % 50 == 0;
    inp.select_slot = match t % 200 {
        199 => Some(1),
        5 => Some(0),
        _ => None,
    };
    inp
}

/// Everything there is, as text: the order of the colliders too, because it decides ties.
fn portrait(s: &Sim) -> Vec<String> {
    let mut near = vec![];
    s.phys.gather(Vec3::splat(-1100.0), Vec3::splat(1100.0), &mut near);
    let mut v: Vec<String> = near.iter().map(|n| format!("{n:?}")).collect();
    v.extend(s.objects.iter().enumerate().map(|(i, o)| format!("object {i} {o:?}")));
    v.extend(s.pickups.iter().map(|p| format!("{p:?}")));
    v.extend(s.chests.iter().map(|p| format!("{p:?}")));
    v.extend(s.actors.iter().map(|a| {
        let mut a = a.clone();
        a.action.seq = 0;
        format!("{a:?}")
    }));
    v.push(format!("pieces {} supplies {} projectiles {}", s.build.pieces.len(), s.supplies.len(), s.projectiles.len()));
    v.push(format!("{:?} {:?} {:?} {}", s.rng, s.storm, s.transport, s.tick));
    v
}

fn same(a: &Sim, b: &Sim, when: &str) {
    let (x, y) = (portrait(a), portrait(b));
    if let Some((p, q)) = x.iter().zip(&y).find(|(p, q)| p != q) {
        panic!("{when}:\n  {p}\n  {q}");
    }
    assert_eq!(x.len(), y.len(), "{when}");
}

/// Play up to and with the tick of departure. The last thing that happens before is that a block breaks.
fn wait(s: &mut Sim, act: bool) -> Vec<GameEvent> {
    let mut ev = vec![];
    let mut t = 0;
    while s.phase == Phase::Lobby {
        let last = s.lobby_t <= DT * 2.0;
        let inp: Vec<_> = (0..s.actors.len()).map(|i| if act && !last { wild(s, i, t) } else { hold(0.0) }).collect();
        if act && s.lobby_t <= DT {
            let standing = s.objects.iter().rposition(|o| o.alive).expect("nothing left standing") as u32;
            s.harm_solid(phys::Owner::Object(standing), 1e6, Vec3::ZERO);
            assert!(!s.objects[standing as usize].alive);
        }
        s.step(&inp);
        ev.append(&mut s.events);
        t += 1;
    }
    ev
}

#[test]
fn a_wild_wait_leaves_no_trace() {
    let r = reg();
    let w = start_place(&r);
    let (mut a, mut b) = (waiting(&r, &w), waiting(&r, &w));
    let ev = wait(&mut a, true);
    wait(&mut b, false);
    let broken = count(&ev, |e| matches!(e, E::ObjectDestroyed { .. }));
    let built = count(&ev, |e| matches!(e, E::PiecePlaced { .. }));
    let edits = count(&ev, |e| matches!(e, E::EditConfirm { .. }));
    println!("wait: {broken} objects broken, {built} pieces built, {edits} edits, {} shown again", a.restored.len());
    assert!(broken > 40 && built > 40 && edits > 3, "the wait was not wild enough");
    // the block that broke in the last tick is shown again too, although nobody was told that it broke
    assert!(a.restored.len() == broken + 1 && a.objects.iter().all(|o| o.alive));
    assert!(b.restored.is_empty());
    same(&a, &b, "at departure");
    // the match that follows is the same one, tick for tick
    for t in 0..60 * 75 {
        let jump = |s: &Sim, i: usize| InputFrame { jump_pressed: s.transport.t > 4.0 + i as f32 * 0.1 && t % 2 == 0, ..wild(s, i, t) };
        let inp: Vec<_> = (0..a.actors.len()).map(|i| jump(&a, i)).collect();
        a.step(&inp);
        let inp: Vec<_> = (0..b.actors.len()).map(|i| jump(&b, i)).collect();
        b.step(&inp);
        let (x, y) = (std::mem::take(&mut a.events), std::mem::take(&mut b.events));
        assert_eq!(format!("{x:?}"), format!("{y:?}"), "events of tick {t}");
    }
    same(&a, &b, "after 75 s of the match");
}

#[test]
fn everybody_keeps_what_he_wears() {
    let r = reg();
    let mut s = waiting(&r, &start_place(&r));
    let wear = |n| Wear { back: Some(n), pickaxe: Some(n), glider: Some(n), colours: Some(n), person: n, trail: None };
    s.actors[0].wear = wear(1);
    s.actors[7].wear = wear(2);
    wait(&mut s, false);
    assert_eq!((s.actors[0].wear, s.actors[7].wear), (wear(1), wear(2)));
}

#[test]
fn the_same_wait_twice() {
    let r = reg();
    let w = start_place(&r);
    let go = || {
        let mut s = waiting(&r, &w);
        let ev = wait(&mut s, true);
        (format!("{ev:?}"), portrait(&s))
    };
    assert!(go() == go());
}

/// The same thing with the same blows, once while waiting and once in the match.
#[test]
fn harvesting_pays_the_same_as_in_the_match() {
    let blows = |waiting: bool| {
        let r = reg();
        let mut w = world(&r, false);
        w.objects.push(WorldObject {
            mesh: r.id("tree"),
            pos: vec3(0.0, Y, -1.6),
            rot: Quat::IDENTITY,
            scale: 1.0,
            tint: [255; 4],
            harvest: Some(Harvest { res: Resource::Wood, hp: 200.0, yield_: 30 }),
            surface: Surface::Wood,
            solid: true,
        });
        let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true });
        for (a, z) in s.actors.iter_mut().zip([0.0, 60.0]) {
            a.mv = pal_move::MoveState::spawn(vec3(0.0, Y, z), 0.0, MoveMode::Ground);
        }
        s.storm.active = false;
        if waiting {
            s.phase = Phase::Lobby;
            s.lobby_t = 100.0;
        }
        let ev = run(&mut s, 60 * 6, |s, _, i| {
            look_at(s, 0, vec3(0.0, Y + 1.2, -1.6), &mut i[0]);
            i[0].fire = true;
        });
        let of = |f: fn(&GameEvent) -> bool| ev.iter().filter(|e| f(e)).map(|e| format!("{e:?}")).collect::<Vec<_>>();
        (s.actors[0].res, of(|e| matches!(e, E::HarvestHit { .. })), of(|e| matches!(e, E::ObjectDestroyed { .. })), s.objects[0].alive)
    };
    let (wait, game) = (blows(true), blows(false));
    println!("wood {:?}, {} blows", wait.0, wait.1.len());
    assert_eq!(wait, game);
    assert!(wait.0[0] == 30 && !wait.3);
}

#[test]
fn nobody_is_hurt_and_nothing_is_opened() {
    let r = reg();
    let mut w = world(&r, false);
    w.loot.push(LootSpot { pos: vec3(0.0, Y, -1.2), yaw: 0.0, kind: LootKind::Chest });
    w.loot.push(LootSpot { pos: vec3(0.3, Y, 0.0), yaw: 0.0, kind: LootKind::Floor });
    let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: false });
    s.lobby_t = 100.0;
    for (a, p) in s.actors.iter_mut().zip([vec3(0.0, Y, 0.0), vec3(1.4, Y, 0.0)]) {
        a.mv = pal_move::MoveState::spawn(p, 0.0, MoveMode::Ground);
    }
    let loot = s.pickups.len() + 1; // one practice rifle
    let ev = run(&mut s, 60 * 5, |s, t, i| {
        aim_at(s, 0, 1, &mut i[0]);
        i[0].fire = t < 150;
        i[0].use_held = t >= 150;
    });
    assert_eq!(dealt(&ev, 1), 0.0);
    assert!(count(&ev, |e| matches!(e, E::Impact { surface: Surface::Flesh, .. })) > 2, "the blows did not reach");
    assert!(!s.chests[0].opened);
    // The rising edge of use_held can take one nearby gun, never open a chest.
    let held = s.actors[0].slots.iter().flatten().collect::<Vec<_>>();
    assert!(held.len() <= 1 && held.iter().all(|stack| stack.item.is_gun()));
    assert_eq!(s.pickups.len() + held.len(), loot);
}

/// People crowd round the same tree, even inside each other: every blow still reaches it.
#[test]
fn a_crowd_is_not_in_the_way() {
    let r = reg();
    let mut w = world(&r, false);
    w.objects.push(WorldObject {
        mesh: r.id("tree"),
        pos: vec3(0.0, Y, -1.6),
        rot: Quat::IDENTITY,
        scale: 1.0,
        tint: [255; 4],
        harvest: Some(Harvest { res: Resource::Wood, hp: 1200.0, yield_: 60 }),
        surface: Surface::Wood,
        solid: true,
    });
    let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 1, bots: 4, ground_start: false });
    s.lobby_t = 100.0;
    let spots = [vec3(0.0, Y, 0.0), vec3(0.0, Y, 0.0), vec3(0.3, Y, -0.2), vec3(0.0, Y, -0.7), vec3(-0.5, Y, -0.6)];
    for (a, p) in s.actors.iter_mut().zip(spots) {
        a.mv = pal_move::MoveState::spawn(p, 0.0, MoveMode::Ground);
    }
    let ev = run(&mut s, 60 * 2, |s, _, i| {
        for k in 0..5 {
            look_at(s, k, vec3(0.0, Y + 1.2, -1.6), &mut i[k]);
            i[k].fire = true;
        }
    });
    for k in 0..5 {
        let blows = count(&ev, |e| matches!(e, E::HarvestHit { actor, .. } if *actor == k));
        assert!(blows >= 3, "#{k} reached the tree {blows} times in 2 s");
    }
}

#[test]
fn practice_fire_hits_without_damage_and_resets() {
    let r = reg();
    let mut s = Sim::new(Arc::new(world(&r,false)), &r, &SimConfig {seed:1,bots:1,ground_start:false});
    s.lobby_t = 5.0;
    for (a,p) in s.actors.iter_mut().zip([vec3(0.,Y,0.),vec3(0.,Y,-5.)]) {
        a.mv = pal_move::MoveState::spawn(p,0.,MoveMode::Ground);
    }
    let initial = format!("{:?}",s.pickups);
    let ev=run(&mut s,100,|s,t,i| {
        aim_at(s,0,1,&mut i[0]);
        i[0].use_pressed=t==1;
        i[0].fire=t>32;
    });
    assert!(s.actors[0].gun().is_some());
    assert!(ev.iter().any(|e|matches!(e,E::Impact{surface:Surface::Flesh,..})));
    assert_eq!(s.actors[1].health,100.);
    assert_eq!(dealt(&ev,1),0.);
    s.lobby_t=DT;
    s.step(&[]);
    assert_eq!(s.phase,Phase::Transport);
    assert_eq!(format!("{:?}",s.pickups),initial);
    assert!(s.actors[0].slots.iter().all(Option::is_none));
    assert_eq!(s.actors[0].ammo,[0;5]);
}
