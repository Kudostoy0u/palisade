//! QA-030 through the keys only: inside four own walls Edit opens the wall in front, and afterwards the player holds what he held before.
use pal_core::*;
use pal_qa::*;
use std::f32::consts::FRAC_PI_2;

const IN: Vec3 = vec3(2.5, GROUND, 2.5); // the middle of a build cell
/// Four walls built by turning and clicking, then `slot` in the hand (0 pickaxe, 1 rifle) or a building piece.
fn boxed(slot: u8, piece: Option<PieceKind>, at: Vec3) -> Rig {
    let mut g = Rig::flat(1); g.give(0, 0, ItemKind::AssaultRifle, Rarity::Common, 1); g.stock(0, 200, 500); g.put(1, vec3(300., GROUND, 0.), 0.0); g.put(0, IN, 0.0); g.run(30);
    for k in 0..4 { g.inp[0].yaw = k as f32 * FRAC_PI_2; g.press(|i| i.build_piece = Some(PieceKind::Wall)); g.run(12); g.inp[0].fire = true; g.inp[0].fire_pressed = true; g.run(3); g.inp[0].fire = false; g.run(20) }
    assert_eq!(g.sim.build.pieces.len(), 4, "four walls stand"); g.put(0, at, 0.0); match piece { Some(_) => g.press(|i| i.build_piece = piece), None => g.press(|i| i.select_slot = Some(slot)) } g.run(90); g }
/// The wall whose middle lies most nearly in the direction of view.
fn ahead(g: &Rig, yaw: f32) -> u32 { let f = math::look_dir(yaw, 0.0); let mut v: Vec<(f32, u32)> = g.sim.build.pieces.keys().map(|id| { let m = g.sim.build.xform(*id).w_axis.truncate() - IN; (-m.with_y(0.0).normalize_or_zero().dot(f), *id) }).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))); v[0].1 }

#[test] fn edit_opens_the_wall_in_front() { let mut c = Checks::new(); let mut rows = vec![]; let (mut n, mut wrong, mut none, mut ex) = (0, 0, 0, vec![]);
    for pitch in [-0.5f32, -0.3, -0.1, 0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7] { let r = seeds(0..36, |k| { let off = vec3((k / 4 % 3) as f32 - 1.0, 0.0, (k / 12) as f32 - 1.0) * 1.2; let yaw = (k % 4) as f32 * FRAC_PI_2; let mut g = boxed(1, None, IN + off); g.inp[0].yaw = yaw; g.inp[0].pitch = pitch; g.run(5); let want = ahead(&g, yaw); g.press(|i| i.edit_pressed = true); g.run(2); (g.a().edit.as_ref().map(|e| e.piece), want, off, yaw) });
        let (w, o) = (r.iter().filter(|x| x.0.is_some_and(|p| p != x.1)).count(), r.iter().filter(|x| x.0.is_none()).count()); n += r.len(); wrong += w; none += o; rows.push(format!("pitch {pitch:+.1}: {} right, {w} wrong, {o} nothing", r.len() - w - o)); ex.extend(r.iter().filter(|x| x.0 != Some(x.1)).map(|x| format!("pitch {pitch} yaw {:.2} at {:.1},{:.1} -> {:?}", x.3, x.2.x, x.2.z, x.0)).take(1)); }
    println!("NOTE BLD-23  {}", rows.join("; ")); c.ok("BLD-23", "inside four own walls Edit opens the wall in front", wrong + none == 0, format!("{n} cases, {wrong} another wall, {none} nothing; {:?}", &ex[..ex.len().min(3)])); c.done() }

#[derive(Clone, Copy, Debug, PartialEq)] enum End { Cut, NoChange, WallGone, WalkedOff, BuildKey }
/// (edit over, in hand before, in hand after, shots, swings, building attempts) for one ending; `held` = the trigger never let go.
fn play(slot: u8, piece: Option<PieceKind>, end: End, held: bool) -> (bool, (usize, Option<PieceKind>), (usize, Option<PieceKind>), usize, usize, usize) {
    let mut g = boxed(slot, piece, IN); let hand = |g: &Rig| (g.a().selected as usize, g.a().build_piece); let before = hand(&g); g.press(|i| i.edit_pressed = true); g.run(6); let id = g.a().edit.as_ref().expect("the edit opens").piece;
    if held || end == End::Cut { g.inp[0].fire = true; g.inp[0].fire_pressed = true; g.run(6); if !held { g.inp[0].fire = false; g.run(4) } }
    match end { End::Cut | End::NoChange => g.press(|i| i.edit_pressed = true), End::WallGone => { let s = &mut g.sim; s.build.damage(id, 1e6, &mut s.phys); g.run(2) } End::WalkedOff => { g.sim.actors[0].mv.pos.z += 40.0; g.run(2) } End::BuildKey => g.press(|i| i.build_toggle = true) }
    let over = g.a().edit.is_none(); let after = hand(&g); g.log.clear();
    if held { g.run(40) } else { g.run(3); g.inp[0].fire = true; g.inp[0].fire_pressed = true; g.run(2); g.inp[0].fire = false; g.run(40) }
    let k = |f: fn(&GameEvent) -> bool| g.count(f); (over, before, after, k(|e| matches!(e, GameEvent::Shot { actor: 0, .. })), k(|e| matches!(e, GameEvent::Swing { actor: 0, .. })), k(|e| matches!(e, GameEvent::PiecePlaced { actor: 0, .. } | GameEvent::BuildDenied { actor: 0 }))) }

#[test] fn edit_gives_the_hand_back() { let mut c = Checks::new(); use End::*; let hands = [("rifle", 1u8, None), ("pickaxe", 0, None), ("ramp", 1, Some(PieceKind::Ramp)), ("floor", 1, Some(PieceKind::Floor))];
    for (name, slot, piece) in hands { let (mut bad, mut held_bad) = (vec![], vec![]);
        for end in [Cut, NoChange, WallGone, WalkedOff] { let r = play(slot, piece, end, false); let first = match (piece, slot) { (Some(_), _) => (0, 0, 1), (None, 0) => (0, 1, 0), _ => (1, 0, 0) }; if !r.0 || r.1 != r.2 || (r.3, r.4, r.5) != first { bad.push(format!("{end:?} {r:?}")) }
            let h = play(slot, piece, end, true); if !h.0 || h.3 + h.4 + h.5 > 0 { held_bad.push(format!("{end:?} {h:?}")) } }
        c.ok("BLD-24", &format!("{name} before an edit: the same after it, and the first click works, 4 endings"), bad.is_empty(), format!("{bad:?}")); c.ok("BLD-24", &format!("{name}: a trigger still held from marking does nothing"), held_bad.is_empty(), format!("{held_bad:?}"));
        let b = play(slot, piece, BuildKey, false); println!("NOTE BLD-24  {name}, build key during the edit: over {}, hand {:?} -> {:?}", b.0, b.1, b.2); c.ok("BLD-24", &format!("{name}: the build key closes the edit"), b.0, format!("{b:?}")); } c.done() }
