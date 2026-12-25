use super::*;
use pal_core::mesh::TriBvh;
use pal_move::{MoveEvent, MoveMods, MoveState};
use std::collections::BTreeSet;
use std::f32::consts::FRAC_PI_2;
use PieceKind::*;
use Resource::*;

fn flat(y: f32) -> PhysWorld { PhysWorld::new(HeightField::flat(513, 4.0, y)) }
fn put(b: &mut BuildWorld, ph: &mut PhysWorld, key: SlotKey, rot: u8) -> Option<u32> { b.place(&Placement { key, rot, valid: true }, Wood, 0, ph) }
fn w(x: i32, y: i32, z: i32, d: u8) -> SlotKey { SlotKey::wall(ivec3(x, y, z), d) }
fn f(k: PieceKind, x: i32, y: i32, z: i32) -> SlotKey { SlotKey::flat(k, ivec3(x, y, z)) }

// ---------------------------------------------------------------- a player: the real controller plus the sim's build order (move, then build)
struct Player { b: BuildWorld, ph: PhysWorld, m: MoveState, i: InputFrame, last: Option<Placement>, log: Vec<(u32, SlotKey, u8)>, tick: u32, cd: u32, ev: Vec<MoveEvent>, deepest: f32, top: f32, /// aim with velocity, as the sim should
    moving: bool }
impl Player {
    fn new(pos: Vec3, yaw: f32) -> Self { Player { b: BuildWorld::default(), ph: flat(0.0), m: MoveState::spawn(pos, yaw, MoveMode::Ground), i: InputFrame { yaw, ..Default::default() }, last: None, log: vec![], tick: 0, cd: 0, ev: vec![], deepest: 0.0, top: pos.y, moving: true } }
    fn aim(&self, k: PieceKind) -> Placement { if self.moving { self.b.target_moving(self.last.as_ref(), self.m.eye(), self.i.yaw, self.i.pitch, self.m.pos, self.m.vel, k, 0, &self.ph) } else { self.b.target_sticky(self.last.as_ref(), self.m.eye(), self.i.yaw, self.i.pitch, self.m.pos, k, 0, &self.ph) } }
    /// One tick; `held` = piece whose build button is down (turbo repeat every 3 ticks, a change of piece is immediate).
    fn step(&mut self, held: Option<PieceKind>) -> bool {
        self.tick += 1; self.cd = self.cd.saturating_sub(1); self.m.yaw = self.i.yaw; self.m.pitch = self.i.pitch;
        pal_move::step(&mut self.m, &self.i, &self.ph, &MoveMods::default(), 1.0 / 60.0, &mut self.ev); self.i.jump_pressed = false; self.top = self.top.max(self.m.pos.y); self.deepest = self.deepest.max(self.top - self.m.pos.y);
        self.b.tick(1.0 / 60.0, &mut self.ph); let Some(k) = held else { return false };
        if self.last.is_some_and(|l| l.key.kind != k) { self.cd = 0 } let p = self.aim(k); self.last = Some(p);
        if self.cd == 0 && p.valid { assert!(self.b.place(&p, Wood, 0, &mut self.ph).is_some(), "a valid preview must place: {p:?}"); self.log.push((self.tick, p.key, p.rot)); self.cd = 3; self.last = Some(self.aim(k)); return true } false
    }
    fn run(&mut self, n: u32, held: Option<PieceKind>) { for _ in 0..n { self.step(held); } }
    /// Fraction of the ramp under the feet that has been run up, 0 when not on one facing up it.
    fn climbed(&self) -> f32 { let c = cell_of(self.m.pos + Vec3::Y * 0.35); let d = ((self.i.yaw / FRAC_PI_2).round() as i32).rem_euclid(4) as u8; let mid = (vec3(c.x as f32, 0.0, c.z as f32) + vec3(0.5, 0.0, 0.5)) * GRID;
        let u = (self.m.pos - mid).dot(dir_step(d).as_vec3()) / GRID + 0.5; for y in [c.y, c.y - 1] { if (self.m.pos.y - (y as f32 + u) * GRID_H - TOP).abs() < 0.15 && self.b.at(&f(Ramp, c.x, y, c.z)).is_some_and(|r| r.rot == d) { return u } } 0.0 }
    fn keys(&self, k: PieceKind) -> Vec<IVec3> { self.log.iter().filter(|l| l.1.kind == k).map(|l| l.1.cell).collect() }
    fn has(&self, k: SlotKey) -> bool { self.b.slots.contains_key(&k) }
}

#[test] fn first_piece_on_open_ground() {
    let b = BuildWorld::default(); let ph = flat(0.0); let at = |k, yaw: f32, pitch: f32, p: Vec3| b.target(p + Vec3::Y * 1.62, yaw, pitch, p, k, 0, &ph); let mid = vec3(2.5, 0.0, 2.5);
    for d in 0..4u8 { let yaw = d as f32 * FRAC_PI_2; let c = ivec3(0, 0, 0); let ahead = c + dir_step(d);
        for wob in [-0.7f32, -0.3, 0.0, 0.3, 0.7] { let t = at(Wall, yaw + wob, 0.0, mid); assert!(t.valid && t.key == SlotKey::wall(c, d) && t.rot == d, "{t:?}"); let r = at(Ramp, yaw + wob, 0.1, mid); assert!(r.valid && r.key == SlotKey::flat(Ramp, ahead) && r.rot == d) }
        let fl = at(Floor, yaw, 0.0, mid); assert!(fl.valid && fl.key == SlotKey::flat(Floor, ahead)); assert_eq!(at(Floor, yaw, -0.9, mid).key, SlotKey::flat(Floor, c)); assert_eq!(at(Pyramid, yaw, 0.0, mid).key, SlotKey::flat(Pyramid, ahead)); assert_eq!(at(Pyramid, yaw, -0.9, mid).key, SlotKey::flat(Pyramid, c)) }
    // at the back of a cell the ramp starts right in front of the toes instead of a whole cell away
    assert_eq!(at(Ramp, 0.0, 0.0, vec3(2.5, 0.0, 4.6)).key, f(Ramp, 0, 0, 0));
    // standing on the line: next edge, not one through the body
    assert_eq!(at(Wall, 0.0, 0.0, vec3(2.5, 0.0, 0.1)).key, w(0, 0, -1, 0));
    // yaw wraps
    assert_eq!(at(Wall, 0.1 + 40.0 * std::f32::consts::PI, 0.0, mid).key, w(0, 0, 0, 0)); assert_eq!(at(Wall, -FRAC_PI_2 * 3.0, 0.0, mid).key, w(0, 0, 0, 1));
}

#[test] fn pitch_moves_walls_and_floors_a_level() {
    let (mut b, mut ph) = (BuildWorld::default(), flat(0.0)); let p = vec3(2.5, 0.0, 2.5); let e = p + Vec3::Y * 1.62;
    // nothing to stand on up there yet: falls back to the buildable one
    assert_eq!(b.target(e, 0.0, 0.8, p, Wall, 0, &ph).key, w(0, 0, 0, 0)); put(&mut b, &mut ph, w(0, 0, 0, 0), 0).unwrap();
    let t = b.target(e, 0.0, 0.8, p, Wall, 0, &ph); assert!(t.valid && t.key == w(0, 1, 0, 0)); let t = b.target(e, 0.0, 0.0, p, Wall, 0, &ph); assert!(!t.valid && t.key == w(0, 0, 0, 0), "level view must not stack walls: {t:?}");
    let t = b.target(e, 0.0, 0.9, p, Floor, 0, &ph); assert!(t.valid && t.key == f(Floor, 0, 1, 0)); let t = b.target(e, 0.0, 0.9, p, Pyramid, 0, &ph); assert!(t.valid && t.key == f(Pyramid, 0, 1, 0));
}

#[test] fn uneven_terrain() {
    // feet 2.9 m into a layer: the first wall takes the level above and closes the 1.1 m below it, all in one piece
    let mut b = BuildWorld::default(); let mut ph = flat(2.9); let p = vec3(2.5, 2.9, 2.5); let e = p + Vec3::Y * 1.62; let t = b.target(e, 0.0, 0.0, p, Wall, 0, &ph); assert!(t.valid && t.key == w(0, 1, 0, 0)); let id = b.place(&t, Wood, 0, &mut ph).unwrap(); assert!((b.pieces[&id].legs - 1.35).abs() < 1e-3); assert!(!b.target(e, 0.0, 0.0, p, Wall, 0, &ph).valid);
    // a cliff rising ahead: the wall at foot level is underground, use the next layer
    let n = 65; let mut hf = HeightField::flat(n, 4.0, 1.0); for j in 0..n { for i in 0..n { if hf.origin.y + j as f32 * 4.0 < 1.0 { hf.h[j * n + i] = 5.0 } } } let ph = PhysWorld::new(hf); let b = BuildWorld::default(); let p = vec3(2.5, 1.0, 4.9); let t = b.target(p + Vec3::Y * 1.62, 0.0, 0.0, p, Wall, 0, &ph); assert!(t.valid && t.key == w(0, 1, 0, 0), "{t:?}");
}

#[test] fn ramp_rush_ramps_only() {
    let mut p = Player::new(vec3(2.5, 0.0, 2.5), 0.0); p.i.pitch = 0.1; p.i.mv = vec2(0.0, 1.0); p.i.sprint = true; let mut n = 0; while p.m.pos.y < 40.0 && n < 1500 { p.step(Some(Ramp)); n += 1 }
    let c = p.keys(Ramp); assert!(p.m.pos.y >= 40.0, "climbed {:.1}", p.m.pos.y); for (i, k) in c.iter().enumerate() { assert_eq!(*k, ivec3(0, i as i32, -1 - i as i32)) } assert!(p.deepest < 0.3, "fell {}", p.deepest);
}
#[test] fn ramp_rush_ramp_wall_floor() {
    for order in [[Ramp, Wall, Floor], [Ramp, Floor, Wall], [Floor, Wall, Ramp], [Wall, Ramp, Floor]] { for phase in 0..5 {
        let mut p = Player::new(vec3(2.5, 0.0, 2.5 + phase as f32 * 0.45), 0.0); p.i.mv = vec2(0.0, 1.0); p.i.sprint = true; p.i.pitch = 0.05; p.run(1, Some(Ramp)); let mut n = 0; while p.m.pos.y < 36.0 && n < 1200 { p.step(Some(order[(n / 4 % 3) as usize])); n += 1 }
        assert!(p.m.pos.y >= 36.0, "{order:?}/{phase}: stuck at {} after {n}, {:?}", p.m.pos, p.log); assert!(p.deepest < 0.6);
        // every climbed cell from the second level on is a full set: ramp, floor under it, wall at its high end
        let r = p.keys(Ramp); for c in r.iter().filter(|c| c.y >= 1 && c.y < 8) { assert!(p.has(SlotKey::wall(*c, 0)) && p.has(SlotKey::flat(Floor, *c)), "{order:?}: gap at {c}") }
        assert!(p.keys(Wall).iter().all(|c| !r.contains(c) || p.has(SlotKey::wall(*c, 0))), "wall across the path") } }
}

/// Two walls and a ramp per level, jump and turn left at the top, floor underneath, repeat: a 1x1 turning tower.
#[test] fn turning_tower() {
    for side in [1i32, -1] { // left-hand and right-hand turns
        let s = side as f32; let mut p = Player::new(vec3(2.5 + 1.7 * s, 0.0, 4.4), 0.0); p.i.sprint = true; let mut worst = 0;
        for lvl in 0..8 { let d = (lvl * side).rem_euclid(4) as u8; let yaw = d as f32 * FRAC_PI_2; let t0 = p.tick; let fwd = dir_step(d).as_vec3(); let outer = (d as i32 - side).rem_euclid(4) as u8;
            if lvl > 0 { let mut k = 0; while !p.has(f(Floor, 0, lvl, 0)) && k < 20 { p.step(Some(Floor)); k += 1 } assert!(p.has(f(Floor, 0, lvl, 0)), "level {lvl}: no floor under the turn, at {}", p.m.pos) }
            p.i.yaw = yaw; p.i.pitch = 0.0; p.i.mv = Vec2::ZERO; let mut k = 0; while !p.has(w(0, lvl, 0, d)) && k < 6 { p.step(Some(Wall)); k += 1 } assert!(p.has(w(0, lvl, 0, d)), "level {lvl}: front wall, at {} last {:?}", p.m.pos, p.last);
            p.i.yaw = outer as f32 * FRAC_PI_2; p.step(Some(Wall)); p.run(3, Some(Wall)); assert!(p.has(w(0, lvl, 0, outer)), "level {lvl}: outer wall {:?}", p.last);
            p.i.yaw = yaw; p.run(2, Some(Ramp)); let r = p.b.at(&f(Ramp, 0, lvl, 0)); assert!(r.is_some_and(|r| r.rot == d), "level {lvl}: ramp in the same cell, at {} got {:?}", p.m.pos, p.last);
            // up the ramp along the outer wall, turn at the top
            p.i.mv = vec2(0.0, 1.0); let mut n = 0; while p.m.pos.y < lvl as f32 * 4.0 + 3.55 && n < 90 { let along = (p.m.pos - vec3(2.5, 0., 2.5)).dot(fwd); if along > 1.2 && p.m.grounded { p.i.jump_pressed = true; p.i.jump = true } p.step((along > 1.55).then_some(Wall)); n += 1 } p.i.jump = false; assert!(p.has(w(0, lvl + 1, 0, d)), "level {lvl}: wall ahead of the turn while still climbing"); assert!(n < 90, "level {lvl}: stuck climbing at {}", p.m.pos);
            p.i.mv = Vec2::ZERO; p.i.yaw = ((lvl + 1) * side).rem_euclid(4) as f32 * FRAC_PI_2; worst = worst.max(p.tick - t0); }
        assert!(p.m.pos.y > 31.0 && worst < 80, "{} worst level {worst} ticks", p.m.pos); assert!(p.log.iter().all(|l| l.1.cell.x.abs() <= 1 && l.1.cell.z.abs() <= 1)); }
}

#[test] fn box_up_while_spinning() {
    for start in [vec3(2.5, 0.0, 2.5), vec3(1.2, 0.0, 3.6), vec3(3.9, 0.0, 1.0)] { for dir in [1.0f32, -1.0] { let mut p = Player::new(start, 0.3); for k in 0..24 { p.i.yaw = 0.3 + dir * k as f32 * std::f32::consts::TAU / 24.0; p.step(Some(Wall)); }
        assert_eq!(p.log.len(), 4, "{:?}", p.log); for d in 0..4 { assert!(p.has(w(0, 0, 0, d))) } p.step(Some(Ramp)); assert!(p.has(f(Ramp, 0, 0, 0)), "ramp belongs inside the box {:?}", p.last); p.step(Some(Pyramid)); assert!(p.has(f(Pyramid, 0, 1, 0)), "roof closes the box {:?}", p.last); assert!(p.tick <= 30);
        // and the player is not left stuck inside the ramp
        p.i.mv = vec2(0.3, 1.0).normalize(); let a = p.m.pos; p.run(30, None); let q = p.m.pos; assert!(q.x > 0.1 && q.x < 4.9 && q.z > 0.1 && q.z < 4.9 && q.is_finite() && q.y > -0.05, "{a} -> {q}") } }
}

#[test] fn side_jump() {
    for d in [1u8, 3] { let mut p = Player::new(vec3(2.5, 0.0, 2.5), 0.0); p.i.mv = vec2(0.0, 1.0); p.i.sprint = true; let mut n = 0; while p.m.pos.y < 11.2 && n < 600 { p.step(Some(Ramp)); n += 1 } let from = p.m.pos; let c = cell_of(from);
        // leave the ramp sideways near its top, ramp under the landing while in the air
        p.i.yaw = d as f32 * FRAC_PI_2; p.i.jump_pressed = true; p.i.jump = true; let mut placed = None; for _ in 0..20 { if p.step(Some(Ramp)) { placed = p.log.last().copied(); break } } let (_, k, rot) = placed.expect("no ramp during the side jump"); assert_eq!((k.cell, rot), (ivec3(c.x, 3, c.z) + dir_step(d), d), "from {from}");
        p.i.jump = false; p.top = 0.0; let mut n = 0; while p.m.pos.y < from.y + 6.0 && n < 240 { p.step(Some(Ramp)); n += 1 } assert!(p.m.pos.y >= from.y + 6.0, "fell to {}", p.m.pos) }
}

#[test] fn bridging_and_turbo_floors() {
    let mut p = Player::new(vec3(2.5, 0.0, 2.5), 0.0); p.i.mv = vec2(0.0, 1.0); p.i.sprint = true; let mut n = 0; while p.m.pos.y < 8.2 && n < 400 { p.step(Some(Ramp)); n += 1 } let z = p.m.pos.z; let y = p.m.pos.y; p.i.pitch = 0.0; p.log.clear(); p.top = y; p.deepest = 0.0;
    // stop climbing: run a level bridge straight on
    let mut n = 0; while z - p.m.pos.z < 60.0 && n < 900 { p.step(Some(Floor)); n += 1 } assert!(p.m.pos.y > 8.0, "fell off the bridge to {}", p.m.pos); let zs: BTreeSet<i32> = p.keys(Floor).iter().map(|c| c.z).collect(); assert_eq!(zs.len() as i32, zs.last().unwrap() - zs.first().unwrap() + 1); assert!(zs.len() >= 11);
    let mut p = Player::new(vec3(2.5, 0.0, 2.5), 0.0); p.i.pitch = -0.5; p.i.mv = vec2(0.0, 1.0); p.i.sprint = true; for _ in 0..600 { p.step(Some(Floor)); } let zs: BTreeSet<i32> = p.keys(Floor).iter().map(|c| c.z).collect(); assert!(zs.len() >= 15 && zs.len() as i32 == zs.last().unwrap() - zs.first().unwrap() + 1);
}

#[test] fn preview_is_stable_near_boundaries() {
    let (b, ph) = (BuildWorld::default(), flat(0.0)); let mut r = math::Rng::new(3); let mut prev: Option<Placement> = None; let mut flips = 0; let p = vec3(2.5, 0.0, 2.5);
    for _ in 0..500 { let t = b.target_sticky(prev.as_ref(), p, std::f32::consts::FRAC_PI_4 + r.range(-0.05, 0.05), 0.0, p, Wall, 0, &ph); if prev.is_some_and(|q| q.key != t.key) { flips += 1 } prev = Some(t) } assert_eq!(flips, 0);
    for k in [Wall, Floor, Ramp, Pyramid] { for _ in 0..4000 { let p = vec3(r.range(-9., 9.), r.range(-1., 30.), r.range(-9., 9.)); let t = b.target(p, r.range(-9., 9.), r.range(-1.6, 1.6), p, k, 0, &ph); let (c, h) = bounds(&t.key); assert!(t.key.kind == k && ((p - c).abs() - h).max(Vec3::ZERO).length() < 7.6, "reach {p} {t:?}") } }
}

#[test] fn slots_are_shared_and_exclusive() {
    let (mut b, mut ph) = (BuildWorld::default(), flat(0.0)); assert_eq!(w(0, 0, 0, 2), w(0, 0, 1, 0)); assert_eq!(w(0, 0, 0, 3), w(1, 0, 0, 1)); let id = put(&mut b, &mut ph, w(0, 0, 0, 2), 2).unwrap(); assert!(put(&mut b, &mut ph, w(0, 0, 1, 0), 0).is_none());
    // mismatched rot is snapped to the wall's own axis
    let id2 = put(&mut b, &mut ph, w(3, 0, 0, 1), 0).unwrap(); assert_eq!(b.pieces[&id2].rot & 1, 1); let h = ph.raycast(vec3(2.5, 2.0, 8.0), -Vec3::Z, 20.0, |_| false).unwrap(); assert!(h.owner == Owner::Piece(id) && (h.pos.z - 5.11).abs() < 1e-3);
    assert!(put(&mut b, &mut ph, f(Floor, 0, 3, 0), 0).is_none(), "floating"); assert!(put(&mut b, &mut ph, w(0, -2, 0, 0), 0).is_none(), "underground"); assert!(put(&mut b, &mut ph, f(Floor, 0, 1, 9999), 0).is_none());
    let m = b.xform(id); assert_eq!(m.transform_point3(vec3(2.5, 0.0, 0.0)), vec3(0.0, 0.0, 5.0));
}

#[test] fn world_objects_support_until_removed() {
    let (mut b, mut ph) = (BuildWorld::default(), flat(0.0)); let post = ph.add(&Shape::boxy(vec3(2.5, 6.0, 2.5), vec3(3.0, 12.0, 3.0)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(7)); let near = ph.add(&Shape::Sphere { c: vec3(12.5, 9.3, 2.5), r: 1.0 }, Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(8));
    assert!(put(&mut b, &mut ph, f(Floor, 2, 2, 0), 0).is_none(), "close but not touching"); ph.remove(near); let a = put(&mut b, &mut ph, f(Floor, 0, 2, 0), 0).unwrap(); let c = put(&mut b, &mut ph, f(Floor, 1, 2, 0), 0).unwrap();
    ph.remove(post); b.object_removed(7, &ph); assert!(b.is_falling(a) && b.is_falling(c)); let mut gone = vec![]; for _ in 0..60 { gone.extend(b.tick(1.0 / 60.0, &mut ph).iter().map(|d| d.id)) } assert_eq!(gone, [a, c]); assert!(ph.overlap_owners(Vec3::splat(-50.), Vec3::splat(50.)).is_empty());
}

#[test] fn construction_and_damage() {
    for (r, hp, secs) in [(Wood, 150.0, 3.5), (Brick, 300.0, 9.0), (Metal, 450.0f32, 15.0f32)] { let (mut b, mut ph) = (BuildWorld::default(), flat(0.0)); let id = b.place(&Placement { key: w(0, 0, 0, 0), rot: 0, valid: true }, r, 5, &mut ph).unwrap(); let p = &b.pieces[&id]; assert!(p.hp >= hp * 0.4 && p.hp <= hp * 0.551 && p.max_hp == hp && p.built == 0.0 && p.owner == 5);
        let mut t = 0.0; while b.pieces[&id].built < 1.0 { b.tick(1.0 / 60.0, &mut ph); t += 1.0 / 60.0 } assert!((t - secs).abs() < 0.05 && (b.pieces[&id].hp - hp).abs() < 0.1, "{t}");
        assert!(b.damage(id, 30.0, &mut ph).is_empty() && b.pieces[&id].hit_flash == 1.0); assert!(b.damage(id, f32::NAN, &mut ph).is_empty() && b.damage(id, -5.0, &mut ph).is_empty()); assert!((b.pieces[&id].hp - hp + 30.0).abs() < 0.1); for _ in 0..30 { b.tick(1.0 / 60.0, &mut ph); } assert_eq!(b.pieces[&id].hit_flash, 0.0); assert!(b.active.is_empty());
        let d = b.damage(id, 1e6, &mut ph); assert!(d.len() == 1 && d[0].id == id && d[0].res == r && d[0].center == vec3(2.5, 2.0, 0.0)); assert!(b.damage(id, 1e6, &mut ph).is_empty() && b.pieces.is_empty() && b.slots.is_empty()) }
    // damage during construction stays lost
    let (mut b, mut ph) = (BuildWorld::default(), flat(0.0)); let id = put(&mut b, &mut ph, w(0, 0, 0, 0), 0).unwrap(); b.damage(id, 40.0, &mut ph); for _ in 0..240 { b.tick(1.0 / 60.0, &mut ph); } assert!((b.pieces[&id].hp - 110.0).abs() < 0.2);
}

#[test] fn strength_and_refusals_reach_the_hud() {
    let mut p = Player::new(vec3(2.5, 0.0, 2.5), 0.0); let id = put(&mut p.b, &mut p.ph, w(0, 0, 0, 0), 0).unwrap(); let far = put(&mut p.b, &mut p.ph, w(0, 0, -4, 0), 0).unwrap(); let eye = p.m.eye(); let see = |p: &Player, o: Vec3, d: Vec3| p.b.strengths(o, d, eye, 60.0, &p.ph);
    let s = see(&p, eye, -Vec3::Z); assert!(s.len() == 1 && s[0].piece == id && s[0].aimed && s[0].hit_age.is_none() && s[0].hp < s[0].max_hp && s[0].built == 0.0, "{s:?}");
    assert_eq!(see(&p, eye + Vec3::Z * 3.5, -Vec3::Z).len(), 1, "the camera behind the player does not shorten the reach"); assert!(see(&p, eye, Vec3::Z).is_empty());
    // hit pieces show for 1.5 s wherever the crosshair is, freshest first, and only near ones
    p.b.damage(far, 10.0, &mut p.ph); p.run(6, None); p.b.damage(id, 10.0, &mut p.ph); let s = see(&p, eye, Vec3::Z); assert!(s.len() == 2 && s[0].piece == id && s[1].piece == far && !s[0].aimed && s[1].hit_age.unwrap() > 0.09, "{s:?}"); assert_eq!(p.b.strengths(eye, Vec3::Z, eye, 8.0, &p.ph).len(), 1);
    p.run(80, None); assert_eq!(see(&p, eye, Vec3::Z).len(), 2); p.run(12, None); assert!(see(&p, eye, Vec3::Z).is_empty()); p.b.damage(id, 1.0, &mut p.ph); p.b.destroy(id, &mut p.ph); assert!(see(&p, eye, Vec3::Z).is_empty());
    // one beyond 12 m is out of reach
    let q = eye + vec3(0.0, 0.0, -3.0); assert_eq!(p.b.strengths(q, -Vec3::Z, q, 60.0, &p.ph).len(), 0); let q = eye + vec3(0.0, 0.0, -11.0); assert_eq!(p.b.strengths(q, -Vec3::Z, q, 60.0, &p.ph).len(), 1);
    // wear follows strength against what the piece should have by now, so a young piece is not drawn damaged
    let x = &p.b.pieces[&far]; assert_eq!(BuildWorld::wear_stage(x), 0); p.run(300, None); let full = p.b.pieces[&far].hp; p.b.damage(far, full * 0.5, &mut p.ph); assert_eq!(BuildWorld::wear_stage(&p.b.pieces[&far]), 1); p.b.damage(far, full * 0.3, &mut p.ph); assert_eq!(BuildWorld::wear_stage(&p.b.pieces[&far]), 2);
    let r = |p: &Player, k, m| p.b.refusal(&Placement { key: k, rot: 0, valid: true }, m, &p.ph); assert_eq!(r(&p, w(0, 0, 0, 0), true), None); assert_eq!(r(&p, w(0, 0, 0, 0), false), Some(BuildRefusal::NoMaterial)); assert_eq!(r(&p, w(0, 0, -4, 0), false), Some(BuildRefusal::Blocked)); assert_eq!(r(&p, f(Floor, 0, 3, 0), true), Some(BuildRefusal::NoSupport));
}

#[test] fn collapse_ripples_and_can_be_saved() {
    let (mut b, mut ph) = (BuildWorld::default(), flat(0.0)); let col: Vec<u32> = (0..6).map(|y| put(&mut b, &mut ph, w(0, y, 0, 0), 0).unwrap()).collect(); let fl = put(&mut b, &mut ph, f(Floor, 0, 6, 0), 0).unwrap(); let far = put(&mut b, &mut ph, w(4, 0, 0, 0), 0).unwrap();
    assert_eq!(b.damage(col[0], 999.0, &mut ph).len(), 1); let mut when = vec![]; for t in 0..120 { for d in b.tick(1.0 / 60.0, &mut ph) { when.push((t, d.id)) } } let ids: Vec<u32> = when.iter().map(|x| x.1).collect(); assert_eq!(ids, [&col[1..], &[fl][..]].concat(), "in order, bottom to top"); assert!(when.windows(2).all(|p| (2..=9).contains(&(p[1].0 - p[0].0))), "{when:?}"); assert!(b.pieces.len() == 1 && b.pieces.contains_key(&far));
    // two legs: losing one is fine
    let l = put(&mut b, &mut ph, w(0, 0, 0, 1), 1).unwrap(); let r = put(&mut b, &mut ph, w(0, 0, 0, 3), 3).unwrap(); let top = put(&mut b, &mut ph, f(Floor, 0, 1, 0), 0).unwrap(); b.damage(l, 999., &mut ph); assert!(!b.is_falling(top)); b.damage(r, 999., &mut ph); assert!(b.is_falling(top));
    // a new leg slipped in before it drops catches it; a piece hung on doomed ones is refused
    assert!(put(&mut b, &mut ph, f(Floor, 1, 1, 0), 0).is_none()); put(&mut b, &mut ph, w(0, 0, 0, 1), 1).unwrap(); assert!(!b.is_falling(top)); for _ in 0..60 { assert!(b.tick(1.0 / 60.0, &mut ph).is_empty()) } b.graph.audit();
}

#[test] fn support_matches_brute_force() {
    let mut r = math::Rng::new(11); let mut fell = 0; for _ in 0..12 { let (mut b, mut ph) = (BuildWorld::default(), flat(0.0));
        for step in 0..1500 { let c = ivec3(r.below(5) as i32, r.below(9) as i32, r.below(5) as i32); let rot = r.below(4) as u8;
            if r.chance(if step / 150 % 2 == 0 { 0.9 } else { 0.1 }) { let key = match r.below(4) { 0 | 1 => SlotKey::wall(c, rot), 2 => SlotKey::flat(Floor, c), _ => SlotKey::flat(if r.chance(0.8) { Ramp } else { Pyramid }, c) }; put(&mut b, &mut ph, key, rot); }
            else { let mut ids: Vec<u32> = b.pieces.keys().copied().collect(); ids.sort(); if !ids.is_empty() { let mut id = *r.pick(&ids); for _ in 0..3 { let o = *r.pick(&ids); if b.pieces[&o].key.cell.y < b.pieces[&id].key.cell.y { id = o } } if r.chance(0.2) { let l = legal_masks(b.pieces[&id].key.kind); b.apply_edit(id, *r.pick(l), &mut ph); } else { b.damage(id, 1e4, &mut ph); } } }
            fell += b.tick(1.0 / 60.0, &mut ph).len(); if step % 10 == 0 { b.graph.audit(); let s = b.graph.standing(); for id in b.pieces.keys() { assert_eq!(b.is_falling(*id), !s.contains(id), "piece {id} at step {step}") } assert_eq!(b.falling.len(), b.pieces.len() - s.len()) } }
        for _ in 0..400 { b.tick(1.0 / 60.0, &mut ph); } let mut ids: Vec<u32> = b.pieces.keys().copied().collect(); ids.sort(); for id in ids { b.damage(id, 1e6, &mut ph); } for _ in 0..400 { b.tick(1.0 / 60.0, &mut ph); }
        assert!(b.pieces.is_empty() && b.slots.is_empty() && b.falling.is_empty() && ph.overlap_owners(Vec3::splat(-99.), Vec3::splat(99.)).is_empty()) } assert!(fell > 60, "only {fell} pieces ever collapsed");
}

// ---------------------------------------------------------------- editing
#[test] fn edit_vocabulary() {
    for (k, n) in [(Wall, 9), (Floor, 4), (Ramp, 4), (Pyramid, 4)] { let l = legal_masks(k); let s: BTreeSet<u16> = l.iter().copied().collect(); assert!(s.len() == l.len() && l[0] == 0 && l.iter().all(|m| *m < (1 << n) - 1)); let (c, r) = BuildWorld::edit_dims(k); assert_eq!((c * r) as usize, n);
        // mirror images are always available too
        for m in l { let mut q = 0; for i in 0..n { if m >> i & 1 == 1 { q |= 1 << (i / c as usize * c as usize + (c as usize - 1 - i % c as usize)) } } assert!(s.contains(&q), "{k:?} {m:b} has no mirror") } }
    let bits = |b: &[u16]| b.iter().fold(0u16, |a, i| a | 1 << i); for (b, ok) in [(&[1, 4][..], true), (&[0, 3], true), (&[2, 5], true), (&[4], true), (&[0, 1, 3, 4], true), (&[6, 7, 8], true), (&[3, 4, 5, 6, 7, 8], true), (&[3, 6, 7], true), (&[0, 8], false), (&[1], false), (&[0, 1, 2], false), (&[1, 3, 5, 7], false)] { assert_eq!(BuildWorld::edit_legal(Wall, bits(b)), ok, "{b:?}") }
}
#[test] fn removed_cells_are_open_and_the_rest_is_solid() {
    for &m in legal_masks(Wall) { for i in 0..9 { let q = edit::cells(Wall)[i]; let c = (q[0] + q[2]) * 0.5; let open = piece_shapes(Wall, m).iter().all(|s| ray_shape(s, c + Vec3::Z * 3.0, -Vec3::Z, 6.0).is_none()); if m >> i & 1 == 1 { assert!(open, "wall {m:b} cell {i} blocked"); for q in q { let p = c.lerp(q, 0.9); assert!(piece_shapes(Wall, m).iter().all(|s| ray_shape(s, p + Vec3::Z * 3.0, -Vec3::Z, 6.0).is_none()), "wall {m:b} cell {i} corner blocked") } } } }
    for &m in legal_masks(Floor) { for i in 0..4 { let q = edit::cells(Floor)[i]; let c = (q[0] + q[2]) * 0.5; let open = piece_shapes(Floor, m).iter().all(|s| ray_shape(s, c + Vec3::Y * 3.0, -Vec3::Y, 6.0).is_none()); assert_eq!(open, m >> i & 1 == 1) } }
}
#[test] fn edit_round_trip_and_picking() {
    let (mut b, mut ph) = (BuildWorld::default(), flat(0.0)); for d in 0..4u8 { let id = put(&mut b, &mut ph, w(0, 0, 0, d), d).unwrap(); b.damage(id, 20.0, &mut ph); let hp = b.pieces[&id].hp; let eye = vec3(2.5, 1.6, 2.5); let cells = b.edit_cells(id); assert_eq!(cells.len(), 9);
        for (i, q) in cells.iter().enumerate() { let c = (q[0] + q[2]) * 0.5; assert_eq!(b.edit_pick(id, eye, (c - eye).normalize()), Some(i as u8)) } let out = dir_step(d).as_vec3(); let n = (cells[0][1] - cells[0][0]).cross(cells[0][3] - cells[0][0]).normalize(); assert!(n.dot(out) > 0.99, "cells wind CCW seen from outside");
        assert!(!b.apply_edit(id, 0b101, &mut ph) && b.pieces[&id].mask == 0); assert!(b.apply_edit(id, 0b10010, &mut ph)); assert_eq!(b.pieces[&id].hp, hp); let c = vec3(2.5, 1.0, 2.5); assert!(ph.raycast(c, out, 4.0, |_| false).is_none(), "door is open"); assert!(b.edit_pick(id, c, out) == Some(1), "removed cells can be picked");
        assert!(b.apply_edit(id, 0, &mut ph)); assert!(ph.raycast(c, out, 4.0, |_| false).is_some()); assert_eq!(b.edit_pick(id, c, -out), None) }
    for k in [Floor, Ramp, Pyramid] { let id = put(&mut b, &mut ph, f(k, 4, 0, 4), 1).unwrap(); let eye = vec3(22.5, 7.0, 22.6); for (i, q) in b.edit_cells(id).iter().enumerate() { let c = (q[0] + q[1] + q[2] + q[3]) * 0.25; assert_eq!(b.edit_pick(id, eye, (c - eye).normalize()), Some(i as u8), "{k:?}") } }
}
/// Walk every edited ramp from its low edge: the real controller must come out at the top.
#[test] fn edited_ramps_are_walkable() {
    // way points in local plan coordinates (x right, z toward the builder)
    let far = |m: u16| -> Vec<Vec2> { let q = 1.25; match m { 0 => vec![vec2(0., 2.8), vec2(0., -2.4)], 5 => vec![vec2(q, 2.8), vec2(q, -2.4)], 10 => vec![vec2(-q, 2.8), vec2(-q, -2.4)], 1 => vec![vec2(q, 2.8), vec2(q, -q), vec2(-2.4, -q)], 2 => vec![vec2(-q, 2.8), vec2(-q, -q), vec2(2.4, -q)], 4 => vec![vec2(-2.8, q), vec2(q, q), vec2(q, -2.4)], 8 => vec![vec2(2.8, q), vec2(-q, q), vec2(-q, -2.4)], 3 => vec![vec2(2.8, -q), vec2(-2.4, -q)], 12 => vec![vec2(-2.8, q), vec2(2.4, q)], 9 => vec![vec2(q, 2.8), vec2(q, -q), vec2(-q, -q), vec2(-q, 2.4)], _ => vec![vec2(-q, 2.8), vec2(-q, -q), vec2(q, -q), vec2(q, 2.4)] } };
    for &m in legal_masks(Ramp) { for rot in 0..4u8 { let way = far(m); let mut p = Player::new(Vec3::ZERO, 0.0); let id = put(&mut p.b, &mut p.ph, f(Ramp, 0, 0, 0), rot).unwrap(); assert!(p.b.apply_edit(id, m, &mut p.ph)); let x = p.b.xform(id); let at = |q: Vec2| x.transform_point3(vec3(q.x, 0.0, q.y)); p.m.pos = at(way[0]);
        for q in &way[1..] { let g = at(*q); let mut n = 0; while (g - p.m.pos).with_y(0.0).length() > 0.25 && n < 200 { p.i.yaw = math::dir_to_yaw_pitch((g - p.m.pos).with_y(0.0)).0; p.i.mv = vec2(0., 1.); p.step(None); n += 1 } assert!(n < 200, "ramp {m:04b} rot {rot}: stuck at {} going to {g}", p.m.pos) } assert!(p.m.pos.y > 3.7, "ramp {m:04b} rot {rot} ends at {}", p.m.pos) } }
}
#[test] fn doors_are_walkable() { for (m, x) in [(0b10010u16, 0.0f32), (0b1001, 1.667), (0b100100, -1.667), (0b11011, 0.8), (0b10010010, 0.0)] { for floor in [false, true] { let mut p = Player::new(vec3(2.5 + x, 0.0, 2.0), 0.0); let id = put(&mut p.b, &mut p.ph, w(0, 0, 0, 0), 0).unwrap(); if floor { put(&mut p.b, &mut p.ph, f(Floor, 0, 0, 0), 0); put(&mut p.b, &mut p.ph, f(Floor, 0, 0, -1), 0); } assert!(p.b.apply_edit(id, m, &mut p.ph)); p.i.mv = vec2(0., 1.); p.run(60, None); assert!(p.m.pos.z < -1.5, "{m:b}: {}", p.m.pos) } } }

// ---------------------------------------------------------------- geometry
/// Shoot a grid of rays at every shape, both ways: what you see is what stops a bullet.
#[test] fn meshes_match_colliders() {
    use rayon::prelude::*; let all: Vec<(PieceKind, u16)> = KINDS.iter().flat_map(|k| legal_masks(*k).iter().map(move |m| (*k, *m))).collect();
    all.par_iter().for_each(|&(k, m)| for r in RES { for (lod, worn) in [(0, 0), (1, 0), (2, 0), (0, 1), (0, 2)] { let mesh = piece_mesh_worn(k, r, m, lod, worn); let bvh = TriBvh::new(&mesh); let sh = piece_shapes(k, m); let (mut bad, mut n, mut deep) = (0, 0, 0.0f32); const N: i32 = 46;
        for i in 0..N { for j in 0..N { let (u, v) = ((i as f32 + 0.5) / N as f32 - 0.5, (j as f32 + 0.5) / N as f32 - 0.5); for s in [1.0f32, -1.0] { let (o, d) = if k == Wall { (vec3(u * GRID, (v + 0.5) * GRID_H, 3.0 * s), -Vec3::Z * s) } else { (vec3(u * GRID, 2.0 + 5.0 * s, v * GRID), -Vec3::Y * s) };
            let a = bvh.hit(o, d, 20.0); let b = sh.iter().filter_map(|q| ray_shape(q, o, d, 20.0)).map(|h| h.0).min_by(f32::total_cmp); n += 1; match (a, b) { (Some(a), Some(b)) => { deep = deep.max((a - b).abs()); if (a - b).abs() > 0.2 { bad += 1 } } (None, None) => {} _ => bad += 1 } } } }
        assert!((bad as f32) < n as f32 * 0.03, "{k:?} {r:?} {m:b} lod {lod} worn {worn}: {bad}/{n} rays disagree, worst depth {deep:.2}") } });
}
#[test] fn mesh_quality() {
    let mut reg = MeshRegistry::new(); register(&mut reg); for k in KINDS { for r in RES { for m in legal_masks(k) { let a = reg.asset(reg.id(&mesh_name(k, r, *m))); let t = a.lods[0].tris(); assert!((60..=1200).contains(&t), "{} has {t} tris", a.name); assert!(a.lods.len() == 3 && a.lods[1].tris() < 200 && a.lods[2].tris() <= 64, "{} {} {}", a.name, a.lods[1].tris(), a.lods[2].tris());
        for l in &a.lods { for v in &l.verts { assert!(v.p().is_finite() && v.uv[0].is_finite() && v.uv[1].is_finite()) } for c in l.idx.chunks(3) { let [p, q, s] = [0, 1, 2].map(|i| l.verts[c[i] as usize]); let n = (q.p() - p.p()).cross(s.p() - p.p()); if n.length() > 1e-5 { assert!(n.normalize().dot((p.n() + q.n() + s.n()).normalize()) > 0.2, "{}: normal against winding", a.name) } } }
        assert!(a.min.x >= -2.6 && a.max.x <= 2.6 && a.min.z >= -2.6 && a.max.z <= 2.6 && a.min.y >= -0.3 && a.max.y <= 4.15, "{} {} {}", a.name, a.min, a.max) } } }
    // worn stages: registered for every piece, within budget, visibly different, same outline (colliders do not change with damage)
    let mut most = (0, String::new()); for k in KINDS { for r in RES { for m in legal_masks(k) { let whole = reg.asset(reg.id(&mesh_name(k, r, *m))); let mut last = whole.lods[0].clone(); for s in 1..STAGES as u8 { let a = reg.asset(reg.id(&stage_name(k, r, *m, s))); assert!(a.lods.len() == 3 && a.lods[1].tris() < 200 && a.lods[1].tris() > 0, "{}: the second shadow range draws level 1", a.name); let l = &a.lods[0]; if l.tris() > most.0 { most = (l.tris(), a.name.clone()) } 
        let cap = if r == Brick { 2000 } else { 1500 }; // limit: 2000 open exception since 23 Dec, waits for the measurement of 200 walls (at most +0.3 ms)
        assert!(l.tris() <= cap, "{} has {} tris, {cap} allowed", a.name, l.tris());
        assert!(l.verts.len() != last.verts.len() || l.verts.iter().zip(&last.verts).any(|(a, b)| a.pos != b.pos), "{} looks like the stage before", a.name); assert!((a.min - whole.min).abs().max_element() < 0.12 && (a.max - whole.max).abs().max_element() < 0.12, "{} {} {}", a.name, a.min - whole.min, a.max - whole.max); last = l.clone();
        for c in l.idx.chunks(3) { let [p, q, s] = [0, 1, 2].map(|i| l.verts[c[i] as usize]); let n = (q.p() - p.p()).cross(s.p() - p.p()); if n.length() > 1e-5 { assert!(n.normalize().dot((p.n() + q.n() + s.n()).normalize()) > 0.2, "{}: normal against winding", a.name) } } } } } }
    println!("largest worn piece: {most:?}");
    // the part below a wall's foot: there for every row of open bottom cells and stage of wear, fills its slot, within the budget of a wall
    for r in RES { for open in 0..7 { for s in 0..STAGES as u8 { let a = reg.asset(reg.id(&ground::legs_name(r, open, s, 0))); let cap = if r == Brick { 2000 } else { 1500 }; assert!(a.lods.len() == 3 && (12..=cap).contains(&a.lods[0].tris()), "{} has {} tris", a.name, a.lods[0].tris()); assert!(a.min.y.abs() < 0.1 && (a.max.y - GRID_H).abs() < 0.1, "{} {} {}", a.name, a.min, a.max) } } }
    for n in 1..3u8 { let a = reg.asset(reg.id(&ground::tall_ghost_name(n))); assert!((a.min.y + GRID_H * n as f32).abs() < 0.01 && (a.max.y - GRID_H).abs() < 0.01, "{} {} {}", a.name, a.min, a.max) }
    let b = BuildWorld::new(&reg); assert_eq!(b.mesh(Wall, Metal, 0b10010), reg.id("build/metal/wall/18")); assert_eq!(b.mesh(Floor, Wood, 0), reg.id("build/wood/floor/0")); for k in KINDS { assert_eq!(b.ghost(k), reg.id(ghost_name(k))); }
}

/// Hold ramp and forward, tap wall in between, turn a quarter as soon as `at` of a level has been climbed: QA-004.
#[test] fn quarter_turns_climb_from_70_percent() {
    let mut bad = vec![]; let mut tally = std::collections::BTreeMap::new(); for flick in [false, true] { for moving in [true, false] { for side in [1.0f32, -1.0] { for at in [0.7f32, 0.75, 0.8, 0.85, 0.9, 0.96] { for jump in [0u32, 1, 5] { for x in [1.8f32, 2.5, 3.2] {
        let mut p = Player::new(vec3(x, 0.0, 2.5), 0.0); p.moving = moving; p.i.mv = vec2(0.0, 1.0); p.i.sprint = true; let mut last = 0.0f32; let mut turns = 0; let mut due = 0; while p.m.pos.y < 24.0 && p.tick < 1200 { let y = p.m.pos.y; let last0 = last; let k = p.tick % 6; let up = if flick { p.climbed() >= at } else { y - last > GRID_H * at }; if up { last = (last + GRID_H).min(y); p.i.yaw += side * FRAC_PI_2; due = jump; turns += 1 } if due > 0 { due -= 1; p.i.jump_pressed = due == 0 } if k % 3 == 0 { p.cd = 0 } p.step(Some(if y - if flick { last0 } else { last } > 0.8 && k < 3 { Wall } else { Ramp })); }
        let s = format!("wall on turn tick {flick} vel {moving} side {side} at {at} jump {jump} x {x}: {:.1} m in {:.1} s, {turns} turns, fell {:.1}", p.m.pos.y, p.tick as f32 / 60.0, p.deepest); println!("{s}"); if p.m.pos.y < 24.0 || p.tick > 720 { *tally.entry((flick, moving, jump)).or_insert(0) += 1; bad.push(s) } } } } } } }
    println!("failures of 36 by (wall on turn tick, velocity known, jump delay): {tally:?}"); let n = |f: bool, v: bool| [0u32, 1, 5].iter().map(|j| tally.get(&(f, v, *j)).copied().unwrap_or(0)).sum::<i32>();
    // turn, then ramp: always climbs once the sim passes the velocity, nearly always without it
    assert_eq!(n(false, true), 0, "{bad:#?}"); assert!(n(false, false) <= 4, "{bad:#?}");
    // turn with the wall key still down. Without a jump, a turn below 85% cannot reach the next foot (it is too high to step onto); with one it climbs, and
    // the player's own wall never shuts them in after landing low on the next ramp. The rest are blind scripts that drift over a corner
    assert!(tally.get(&(true, true, 1)).is_none() && n(true, true) <= 18, "{} of 108: {bad:#?}", n(true, true));
}

/// Coral rail caps sit only at the two ends of a run of wood walls, whichever way the walls face.
#[test] fn rail_caps_only_where_a_run_ends() {
    let mut reg = MeshRegistry::new(); register(&mut reg); for dir in 0..2u8 { for flip in [0u8, 2] { let mut b = BuildWorld::new(&reg); let mut ph = Player::new(Vec3::ZERO, 0.0).ph; let step = if dir == 0 { IVec3::X } else { IVec3::Z };
        let ids: Vec<u32> = (0..3).map(|i| put(&mut b, &mut ph, SlotKey::wall(step * i, dir), dir + flip).unwrap()).collect(); let ends: Vec<u8> = ids.iter().map(|i| b.wall_ends(&b.pieces[i])).collect();
        assert_eq!(ends[1], 0, "{dir} {flip} {ends:?}"); assert!(ends[0].count_ones() == 1 && ends[2].count_ones() == 1 && ends[0] != ends[2], "{dir} {flip} {ends:?}");
        // the cap is on the outer side in the world
        for (i, out) in [(0usize, -1.0f32), (2, 1.0)] { let x = b.xform(ids[i]); let mid = b.bounds(ids[i]).unwrap().0; let m = &reg.asset(b.mesh_of(&b.pieces[&ids[i]])).lods[0]; let coral: Vec<f32> = m.verts.iter().filter(|v| v.mat == Mat::MetalPainted as u8).map(|v| (x.transform_point3(v.p()) - mid).dot(step.as_vec3()) * out).collect();
            assert!(!coral.is_empty() && coral.iter().all(|c| *c > 2.0), "{dir} {flip} wall {i}: coral at {:?}", coral.first()) }
        let p = &b.pieces[&ids[1]]; assert_eq!(b.mesh_of(p), reg.id("build/wood/wall/0")); assert_eq!(b.mesh_of(&b.pieces[&ids[0]]), reg.id(&end_name(0, 0, ends[0])));
    } }
    for m in legal_masks(Wall) { for s in 0..STAGES as u8 { for e in 1..4 { let t = reg.asset(reg.id(&end_name(*m, s, e))).lods[0].tris(); assert!(t <= if s == 0 { 1200 } else { 1500 }, "{m} {s} {e}: {t}") } } }
}

/// Hull plates carry painted numerals: no side of any metal piece may show its picture mirrored, near or far, whole or worn.
#[test] fn plating_never_reads_mirrored() {
    for k in KINDS { for m in legal_masks(k) { for (lod, worn) in [(0u8, 0u8), (0, 1), (0, 2), (1, 0), (2, 0)] { let d = piece_mesh_worn(k, Metal, *m, lod, worn); let (mut n, mut sides) = (0, [0; 2]);
        for t in d.idx.chunks(3) { let v = [0, 1, 2].map(|i| &d.verts[t[i] as usize]); if v.iter().any(|v| v.mat != Mat::BuildMetal as u8) { continue } let (a, b) = (v[1].p() - v[0].p(), v[2].p() - v[0].p()); let g = a.cross(b); if g.length() < 2e-3 || (k == Wall && g.normalize().z.abs() < 0.9) { continue }
            let u = v.map(|v| Vec2::from(v.uv)); let h = (u[1] - u[0]).perp_dot(u[2] - u[0]); if h.abs() < 1e-7 { continue } assert!(h < 0.0, "{k:?} {m} lod {lod} worn {worn}: mirrored at {:?}", v[0].pos); n += 1; if k == Wall { sides[(g.z > 0.0) as usize] += 1 } }
        assert!(n > 0 || k != Wall || *m == 511, "{k:?} {m} {lod}"); if k == Wall && *m == 0 { assert!(sides[0] > 0 && sides[1] > 0) } } } }
}

/// On any ground, a wall and what the preview shows on top of it hide a standing player, and a held key builds exactly that: rolling hills, 3000 spots.
#[test] fn two_levels_shown_are_two_levels_built() {
    let mut hf = HeightField::flat(257, 4.0, 0.0); let (n, o) = (hf.n, hf.origin); for (i, h) in hf.h.iter_mut().enumerate() { let q = o + vec2((i % n) as f32, (i / n) as f32) * 4.0; *h = 20.0 + 9.0 * (q.x * 0.021).sin() * (q.y * 0.017).cos() + 2.5 * (q.x * 0.07 + q.y * 0.05).sin() } let mut ph = PhysWorld::new(hf);
    let mut r = math::Rng::new(19); let (mut low, mut shown) = (0, 0); for _ in 0..3000 { let mut b = BuildWorld::default(); let (x, z, yaw) = (r.range(-450.0, 450.0), r.range(-450.0, 450.0), r.range(-3.1, 3.1)); let feet = vec3(x, ph.ground(x, z), z); let eye = feet + Vec3::Y * 1.62;
        let first = b.target_moving(None, eye, yaw, 0.0, feet, Vec3::ZERO, Wall, 0, &ph); assert!(first.valid, "{feet} {yaw}"); let top = |p: &Placement| (p.key.cell.y + 1) as f32 * GRID_H - feet.y; let more = b.cover_above(&first, feet, 9); assert!(b.cover_above(&first, feet, 1).is_none());
        low += (top(&first) < target::COVER) as u32; shown += more.is_some() as u32; assert_eq!(more.is_some(), top(&first) < target::COVER, "{feet} {yaw} {first:?}"); assert!(top(more.as_ref().unwrap_or(&first)) >= target::COVER, "still too low at {feet}");
        let a = b.place(&first, Wood, 0, &mut ph).unwrap(); let next = b.target_moving(Some(&first), eye, yaw, 0.0, feet, Vec3::ZERO, Wall, 0, &ph); match more { Some(m) => { assert!(next.valid && next.key == m.key && next.rot == m.rot, "shown {m:?}, a held key builds {next:?} at {feet} {yaw}"); assert!(b.cover_above(&next, feet, 9).is_none()) } None => assert!(!next.valid, "a second wall nobody showed: {next:?} at {feet}") }
        b.destroy(a, &mut ph); }
    println!("first wall too low: {low} of 3000, second level shown: {shown}"); assert!(low <= 30, "one click covers: {low}"); // measured 22 on 24 Dec, limit set after seeing it; the Director's limit is 60, QA yes
}

/// A wall pressed while sprinting across a ramp, wherever on it, places something: counts the presses that are refused.
#[test] fn walls_across_a_ramp_are_not_refused() {
    let mut out = vec![]; for level in [0, 2] { for u in [0.1f32, 0.3, 0.5, 0.7, 0.8, 0.9] { let (mut no, mut near, mut far) = (0, 0, 0); for side in [1u8, 3] { for t in [0.15f32, 0.35, 0.55, 0.75, 0.9] { for sp in [0.0f32, 7.5] { let (mut b, mut ph) = (BuildWorld::default(), flat(0.0)); for l in 0..=level { put(&mut b, &mut ph, f(Ramp, 0, l, -l), 0).unwrap(); }
        let c = ivec3(0, level, -level); let s = dir_step(side).as_vec3(); let feet = vec3(2.5, level as f32 * GRID_H + u * GRID_H + TOP, (c.z as f32 + 1.0 - u) * GRID) + s * ((t - 0.5) * GRID); let p = b.target_moving(None, feet + Vec3::Y * 1.62, side as f32 * FRAC_PI_2, 0.0, feet, s * sp, Wall, 0, &ph);
        if sp > 5.0 { if !p.valid { no += 1 } else if p.key == SlotKey::wall(c, side) { near += 1 } else { far += 1 } } } } } assert!(no == 0 || level > 0 && u > 0.6, "level {level}, {u}: {no} refused"); out.push(format!("level {level}, {:.0} % up: refused {no}, near {near}, elsewhere {far} of 10", u * 100.0)) } } for l in &out { println!("across {l}") }
}

/// From 30 to 85 m the game draws level 1: a damaged wall must still look damaged there, on both sides, and the worse stage worse.
#[test] fn damage_reads_at_thirty_metres() {
    let mut reg = MeshRegistry::new(); register(&mut reg); let dark = |m: &MeshData, s: f32| { let mut a = 0.0; for c in m.idx.chunks(3) { let [p, q, r] = [0, 1, 2].map(|i| m.verts[c[i] as usize]); let n = (q.p() - p.p()).cross(r.p() - p.p()); if n.z * s > 0.0 && p.col[..3].iter().map(|v| *v as u32).sum::<u32>() < 270 { a += n.z.abs() * 0.5 } } a };
    for r in RES { let lods = |st: u8| { let n = if st == 0 { mesh_name(Wall, r, 0) } else { stage_name(Wall, r, 0, st) }; reg.asset(reg.id(&n)).lods.clone() }; for s in [1.0f32, -1.0] { let a: Vec<f32> = (0..3u8).map(|t| dark(&lods(t)[1], s) - dark(&lods(0)[1], s)).collect(); println!("{r:?} side {s}: dark area at 30 m {a:?} m2"); assert!(a[1] > 0.5 && a[2] > a[1], "{r:?} side {s}: {a:?}") } for st in 1..3 { assert!(lods(st)[1].tris() < 200, "{r:?} {st}") } }
}

/// Damage grows, it never heals in one place and opens in another: what is dark in the first stage is dark in the second.
#[test] fn damage_grows_where_it_started() {
    for r in RES { for f in [1.0f32, -1.0] { let tris = |st: u8| -> Vec<[Vec2; 3]> { let m = piece_mesh_worn(Wall, r, 0, 1, st); m.idx.chunks(3).filter_map(|c| { let v = [0, 1, 2].map(|i| m.verts[c[i] as usize]); let n = (v[1].p() - v[0].p()).cross(v[2].p() - v[0].p()); (n.z * f > 0.0 && v[0].col[..3].iter().map(|x| *x as u32).sum::<u32>() < 270).then(|| v.map(|q| vec2(q.pos[0], q.pos[1]))) }).collect() };
        let (a, b) = (tris(1), tris(2)); let inside = |t: &[Vec2; 3], p: Vec2| { let e = [0, 1, 2].map(|i| (t[(i + 1) % 3] - t[i]).perp_dot(p - t[i])); e.iter().all(|x| *x >= -1e-3) || e.iter().all(|x| *x <= 1e-3) };
        let (mut n, mut kept) = (0, 0); for i in 0..100 { for j in 0..80 { let p = vec2((i as f32 + 0.5) / 100.0 * GRID - 2.5, (j as f32 + 0.5) / 80.0 * GRID_H); if a.iter().any(|t| inside(t, p)) { n += 1; kept += b.iter().any(|t| inside(t, p)) as u32 } } }
        println!("{r:?} side {f}: {kept} of {n} damaged points stay damaged"); assert!(n > 50 && kept as f32 > n as f32 * 0.85, "{r:?} side {f}: {kept} of {n}") } }
}

/// Where the ground falls away under a wall, looking down at its foot shows the wall below and one click builds it there; a level view never does, nor any
/// view where the wall stands on the ground. Rolling hills, 4000 spots.
#[test] fn looking_down_closes_the_gap_under_a_wall() {
    let mut hf = HeightField::flat(257, 4.0, 0.0); let (n, o) = (hf.n, hf.origin); for (i, h) in hf.h.iter_mut().enumerate() { let q = o + vec2((i % n) as f32, (i / n) as f32) * 4.0; *h = 20.0 + 9.0 * (q.x * 0.021).sin() * (q.y * 0.017).cos() + 2.5 * (q.x * 0.07 + q.y * 0.05).sin() } let mut ph = PhysWorld::new(hf);
    let mut r = math::Rng::new(23); let (mut hang, mut down, mut slight, mut stands, mut closed) = (0, 0, 0, 0, 0); for _ in 0..4000 { let mut b = BuildWorld::default(); let (x, z, yaw) = (r.range(-450.0, 450.0), r.range(-450.0, 450.0), r.range(-3.1, 3.1)); let feet = vec3(x, ph.ground(x, z), z); let eye = feet + Vec3::Y * 1.62;
        let aim = |b: &BuildWorld, ph: &PhysWorld, prev: Option<&Placement>, pitch: f32| b.target_moving(prev, eye, yaw, pitch, feet, Vec3::ZERO, Wall, 0, ph); let first = aim(&b, &ph, None, 0.0); if !first.valid { continue }
        assert_eq!(aim(&b, &ph, None, -0.3).key, first.key, "nothing stands yet, so nothing hangs"); let e = BuildWorld::placement_xform(&first); let gap = [-2.4f32, -1.2, 0.0, 1.2, 2.4].iter().map(|x| { let q = e.transform_point3(vec3(*x, 0.0, 0.0)); q.y - ph.ground(q.x, q.z) }).fold(f32::MIN, f32::max);
        let id = b.place(&first, Wood, 0, &mut ph).unwrap(); let below = SlotKey { cell: first.key.cell - IVec3::Y, ..first.key }; let is = |p: Placement| p.valid && p.key == below; assert!(!is(aim(&b, &ph, None, 0.0)), "level view at {feet}");
        let steep = aim(&b, &ph, None, -1.0); if gap > 0.4 && b.pieces[&id].legs > 0.0 { closed += 1; assert!(!is(steep), "legs fill the slot below at {feet}") } else if gap > 0.4 { hang += 1; slight += is(aim(&b, &ph, None, -0.6)) as u32; if is(steep) { down += 1; b.place(&steep, Wood, 0, &mut ph).unwrap(); assert!(!is(aim(&b, &ph, Some(&steep), -1.0))) } } else if gap < 0.3 { stands += 1; assert!(!is(steep), "nothing hangs at {feet}: {gap}") }
        let _ = id; let mut ids: Vec<u32> = b.pieces.keys().copied().collect(); ids.sort(); for i in ids { b.destroy(i, &mut ph); } }
    println!("hanging walls {hang}, wall below offered at pitch -0.6: {slight}, at -1.0: {down}; walls on the ground {stands}, closed by their own legs {closed}"); assert!(closed > 2000 && hang < 10);
    // over a drop too deep for legs a wall does hang, and there the wall below is still offered and built: a cliff of 12 m along x = 1, wall across it
    let mut offered = 0; for deep in [9.0f32, 12.0, 16.0] { let mut hf = HeightField::flat(65, 1.0, 0.0); let (n, o) = (hf.n, hf.origin); for (i, h) in hf.h.iter_mut().enumerate() { *h = if o.x + (i % n) as f32 > 1.0 { 20.0 } else { 20.0 - deep } } let mut ph = PhysWorld::new(hf); let mut b = BuildWorld::default();
        let feet = vec3(3.5, 20.0, 2.5); let eye = feet + Vec3::Y * 1.62; let aim = |b: &BuildWorld, ph: &PhysWorld, pitch: f32| b.target_moving(None, eye, 0.0, pitch, feet, Vec3::ZERO, Wall, 0, ph); let first = aim(&b, &ph, 0.0); assert!(first.valid); let id = b.place(&first, Wood, 0, &mut ph).unwrap(); assert_eq!(b.pieces[&id].legs, 0.0, "{deep} m deep");
        let t = aim(&b, &ph, -1.0); offered += (t.valid && t.key == SlotKey { cell: first.key.cell - IVec3::Y, ..first.key }) as u32 }
    assert_eq!(offered, 3, "the wall below a hanging one is offered when looking down");
}

/// Legs: closed for bullets down to the ground, open under a door, gone with the wall, never shared with another piece, and one lower wall per ramp behind.
#[test] fn legs_close_the_way_to_the_ground() {
    let (mut b, mut ph) = (BuildWorld::default(), flat(2.0)); let p = vec3(2.5, 2.0, 2.5); let e = p + Vec3::Y * 1.62; let hit = |ph: &PhysWorld, x: f32, y: f32| ph.raycast(vec3(x, y, 3.0), -Vec3::Z, 6.0, |o| matches!(o, Owner::Terrain)).map(|h| h.owner);
    let t = b.target(e, 0.0, 0.0, p, Wall, 0, &ph); assert_eq!(t.key, w(0, 1, 0, 0)); let id = b.place(&t, Wood, 0, &mut ph).unwrap(); for x in [0.2, 1.3, 2.5, 3.9, 4.8] { for y in [2.05, 2.6, 3.4, 3.99, 4.01, 6.0, 7.9] { assert_eq!(hit(&ph, x, y), Some(Owner::Piece(id)), "{x} {y}") } }
    assert!(!matches!(b.check(&w(0, 0, 0, 0), 0, &ph), Slot::Free(_))); assert!(b.apply_edit(id, 0b010_010, &mut ph)); for y in [2.05, 3.0, 3.99, 4.01, 6.0] { assert_eq!(hit(&ph, 2.5, y), None, "door at {y}"); assert_eq!(hit(&ph, 0.8, y), Some(Owner::Piece(id))) } assert!(b.apply_edit(id, 0, &mut ph)); assert_eq!(hit(&ph, 2.5, 3.0), Some(Owner::Piece(id)));
    // a ramp of the same builder: the wall steps down to it; somebody else's wall stays
    let r = b.target(e, 0.0, 0.0, p, Ramp, 0, &ph); assert_eq!(r.key, f(Ramp, 0, 0, 0)); b.place(&r, Wood, 0, &mut ph).unwrap(); assert!(b.at(&w(0, 1, 0, 0)).is_none() && b.at(&w(0, 0, 0, 0)).is_some()); let mut ids: Vec<u32> = b.pieces.keys().copied().collect(); ids.sort(); for i in ids { b.destroy(i, &mut ph); } assert!(b.legs.is_empty() && b.slots.is_empty());
    let id = b.place(&t, Wood, 1, &mut ph).unwrap(); b.place(&r, Wood, 0, &mut ph).unwrap(); assert!(b.pieces.contains_key(&id)); b.destroy(id, &mut ph); assert_eq!(hit(&ph, 0.8, 7.0), None); assert!(b.legs.is_empty());
}
/// Which walls step down to a ramp behind them, and what stays the same when they do.
#[test] fn only_a_free_own_wall_steps_down() {
    let p = vec3(2.5, 2.0, 2.5); let e = p + Vec3::Y * 1.62; let tall = w(0, 1, 0, 0); let low = w(0, 0, 0, 0);
    // (what, what else stands there, does the wall step down)
    let cases: [(&str, &[(SlotKey, u8)], bool); 8] = [("alone", &[], true), ("neighbour wall", &[(w(1, 1, 0, 0), 0)], false), ("corner wall", &[(w(0, 1, 0, 1), 1)], false), ("wall on top", &[(w(0, 2, 0, 0), 0)], false), ("floor on top", &[(f(Floor, 0, 2, 0), 0)], false), ("roof on top", &[(f(Pyramid, 0, 2, 0), 0)], false), ("floor at its foot", &[(f(Floor, 0, 1, -1), 0)], false), ("box", &[(w(0, 1, 0, 1), 1), (w(0, 1, 0, 2), 2), (w(0, 1, 0, 3), 3)], false)];
    for (what, extra, drops) in cases {
        let (mut b, mut ph) = (BuildWorld::default(), flat(2.0)); let id = put(&mut b, &mut ph, tall, 0).unwrap(); for (k, r) in extra { assert!(put(&mut b, &mut ph, *k, *r).is_some(), "{what}: {k:?}"); }
        for _ in 0..600 { b.tick(1.0 / 60.0, &mut ph); } b.damage(id, 37.0, &mut ph); let hp = b.pieces[&id].hp; put(&mut b, &mut ph, f(Ramp, 0, 0, 0), 0).unwrap();
        assert_eq!(b.at(&tall).is_none() && b.at(&low).is_some(), drops, "{what}"); assert_eq!(b.at(&if drops { low } else { tall }).unwrap().hp, hp, "{what}: health"); if drops { assert_eq!(b.pieces.len(), 2 + extra.len()); assert_eq!(b.at(&low).unwrap().id, id, "{what}: the same piece") }
    }
    // an edited wall stays; the hits are at the new place at once, the drawing follows within 0.12 s and only downward
    let (mut b, mut ph) = (BuildWorld::default(), flat(2.0)); let id = put(&mut b, &mut ph, tall, 0).unwrap(); assert!(b.apply_edit(id, 0b010_000, &mut ph)); put(&mut b, &mut ph, f(Ramp, 0, 0, 0), 0).unwrap(); assert!(b.pieces.contains_key(&id));
    let (mut b, mut ph) = (BuildWorld::default(), flat(2.0)); let t = b.target(e, 0.0, 0.0, p, Wall, 0, &ph); assert_eq!(t.key, tall); b.place(&t, Wood, 0, &mut ph).unwrap(); let shot = |ph: &PhysWorld, y: f32| ph.raycast(vec3(2.5, y, -3.0), Vec3::Z, 3.5, |o| matches!(o, Owner::Terrain)).map(|h| h.owner);
    assert!(shot(&ph, 6.0).is_some()); put(&mut b, &mut ph, f(Ramp, 0, 0, 0), 0).unwrap(); let id = b.at(&low).unwrap().id; assert_eq!(shot(&ph, 6.0), None); assert_eq!(shot(&ph, 3.0), Some(Owner::Piece(id)));
    let y = |b: &BuildWorld| b.drawn(&b.pieces[&id]).w_axis.y; let mut last = y(&b); assert_eq!(last, 4.0); let mut ticks = 0; while y(&b) > 0.0 { b.tick(1.0 / 60.0, &mut ph); ticks += 1; assert!(y(&b) < last && ticks < 20); last = y(&b) } assert!((7..=8).contains(&ticks), "{ticks} ticks"); assert_eq!(b.drawn(&b.pieces[&id]), b.xform(id));
}
/// What the preview shows is what gets built: the same place, the same top edge, down to the same ground.
#[test] fn the_preview_has_the_final_height() {
    let mut reg = MeshRegistry::new(); register(&mut reg); let p = vec3(2.5, 0.0, 2.5);
    for ground in [0.0f32, 0.7, 1.4, 1.7, 2.0, 2.9, 3.6, 5.1, 7.3] { for yaw in [0.0, FRAC_PI_2, 2.0 * FRAC_PI_2, -FRAC_PI_2] { let mut b = BuildWorld::new(&reg); let mut ph = flat(ground); let p = p + Vec3::Y * ground;
        let t = b.target(p + Vec3::Y * 1.62, yaw, 0.0, p, Wall, 0, &ph); assert!(t.valid); let (ghost, at) = (reg.asset(b.preview(&t, &ph)), BuildWorld::placement_xform(&t).w_axis.y); let (top, foot) = (at + ghost.max.y, at + ghost.min.y);
        let id = b.place(&t, Wood, 0, &mut ph).unwrap(); let q = &b.pieces[&id]; assert!((top - (b.drawn(q).w_axis.y + GRID_H)).abs() < 0.01, "ground {ground}: shown to {top}"); assert!(foot <= ground + 0.02 && top >= ground + 2.4 - 0.01, "ground {ground}: {foot} to {top}");
        if let Some((_, at)) = b.legs_mesh(q) { let lowest = at.into_iter().flatten().map(|m| m.w_axis.y).fold(f32::MAX, f32::min); assert!((lowest - foot).abs() < 0.01, "ground {ground}: built to {lowest}, shown to {foot}") } } }
}
/// The guide lines come only when the top edge has left the picture, grow without a jump, and lie on the wall's posts and on the ground.
#[test] fn guides_show_posts_and_ground_when_the_top_is_out_of_view() {
    let mut reg = MeshRegistry::new(); register(&mut reg); let b = BuildWorld::new(&reg); for ground in [0.0f32, 1.7, 2.9] { for (rot, yaw) in [(0u8, 0.0f32), (1, FRAC_PI_2)] { let ph = flat(ground); let p = vec3(2.5, ground, 2.5); let t = b.target(p + Vec3::Y * 1.62, yaw, 0.0, p, Wall, 0, &ph); assert!(t.valid && t.rot == rot);
        let cam = |pitch: f32| scene::Camera { pos: p + Vec3::Y * 1.8 - math::look_dir(yaw, 0.0) * 1.5, rot: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch), fov_y: 0.95, near: 0.08 }; let wide = |g: &[Option<(MeshId, Mat4)>; 7]| g[0].map_or(0.0, |l| l.1.x_axis.length());
        assert!(b.guides(&t, &cam(0.8), 1.6, &ph).iter().all(|l| l.is_none()), "top in view"); let low = b.guides(&t, &cam(-0.6), 1.6, &ph); assert!(low.iter().all(|l| l.is_some()));
        let x = BuildWorld::placement_xform(&t); let top = x.w_axis.y + GRID_H; for (n, l) in low.iter().enumerate() { let m = l.unwrap().1; let end = |y: f32| x.inverse().transform_point3(m.transform_point3(vec3(ground::GUIDE_AT, y, 0.0))) + Vec3::Y * x.w_axis.y; let (a, z) = (end(0.0), end(ground::GUIDE_LONG));
            assert!((a.y - ground - 0.05).abs() < 0.02 && a.x.abs() < 2.46 && a.z.abs() < 0.2, "{n}: {a}"); if n < 2 { assert!((z.y - top).abs() < 0.02 && (a.x.abs() - 2.45).abs() < 0.01 && (z.x - a.x).abs() < 0.01, "post {n}: {a} {z}") } else { assert!((z.y - a.y).abs() < 0.01) } }
        let mut last = 0.0; for i in 0..=140 { let w = wide(&b.guides(&t, &cam(0.8 - i as f32 * 0.01), 1.6, &ph)); assert!(w + 1e-4 >= last && w - last < 0.6, "jumps from {last} to {w}"); last = w } assert!(last > 2.0) } }
}

/// QA-048: on open ground a floor often has its place in the grid under the grass. It is refused then, the player is told why, and the red preview lies
/// on the grass where he sees it. With a wall already there he is told something else, if the floor still does not go.
#[test] fn a_floor_under_the_grass_is_refused_in_sight() {
    let hill = |x: f32, z: f32| 2.1 + 0.1 * x - 0.05 * z; let mut ph = flat(0.0); let n = 513; let hf = &mut ph.hf; let s = hf.spacing;
    for j in 0..n { for i in 0..n { let (x, z) = ((i as f32 - (n - 1) as f32 * 0.5) * s, (j as f32 - (n - 1) as f32 * 0.5) * s); hf.h[j * n + i] = if x.abs() < 40.0 && z.abs() < 40.0 { hill(x.clamp(-5.0, 5.0), z.clamp(-5.0, 5.0)) } else { 0.0 } } }
    let mut b = BuildWorld::default(); let feet = vec3(2.0, ph.ground(2.0, 2.0), 2.0); let eye = feet + Vec3::Y * 1.62; let aim = |b: &BuildWorld, ph: &PhysWorld, k, pitch| b.target(eye, 0.0, pitch, feet, k, 0, ph);
    for k in [Floor, Pyramid] { let p = aim(&b, &ph, k, 0.0); assert!(!p.valid, "{p:?}, feet {feet}, ground {:?}", [-5.0, 0.0, 5.0].map(|x| [-5.0, 0.0, 5.0].map(|z| ph.ground(x, z)))); assert_eq!(b.refusal(&p, true, &ph), Some(BuildRefusal::Underground));
        let m = b.preview_xform(&p, &ph); let mid = BuildWorld::placement_xform(&p).w_axis; let mut low = f32::MAX;
        for x in [-2.4, 0.0, 2.4] { for z in [-2.4, 0.0, 2.4] { let q = m.transform_point3(vec3(x, 0.0, z)); let over = q.y - ph.ground(q.x, q.z); low = low.min(over); assert!((0.1..0.6).contains(&over), "{k:?}: {over} m above the grass"); assert!((q.x - mid.x).abs() < 2.45 && (q.z - mid.z).abs() < 2.45) } } assert!(low < 0.2, "it floats"); }
    // from every place in the cell, also from its edge, where the wall goes one cell further on
    for t in [0.1, 1.0, 2.5, 4.0, 4.9] { let feet = vec3(2.0, ph.ground(2.0, t), t); let aim = |b: &BuildWorld, ph: &PhysWorld, k| b.target(feet + Vec3::Y * 1.62, 0.0, 0.0, feet, k, 0, ph);
        let p = aim(&b, &ph, Wall); assert!(p.valid); assert_eq!(b.preview_xform(&p, &ph), BuildWorld::placement_xform(&p)); let id = b.place(&p, Wood, 0, &mut ph).unwrap();
        let f = aim(&b, &ph, Floor); assert!(f.valid || b.refusal(&f, true, &ph) == Some(BuildRefusal::UnderGroundHere), "after a wall, from z {t}: {f:?}"); b.destroy(id, &mut ph); }
}
/// On a slope the first floor goes one level up when an edge of it comes near the ground there; it is one piece, stands by itself, and nothing attached is raised.
#[test] fn the_first_floor_hangs_low_on_a_slope() {
    let hill = |top: f32, rise: f32| { let mut ph = flat(0.0); let hf = &mut ph.hf; let (n, s) = (hf.n, hf.spacing); for j in 0..n { for i in 0..n { let z = (j as f32 - (n - 1) as f32 * 0.5) * s; hf.h[j * n + i] = top - rise * z.clamp(-20.0, 20.0) } } ph };
    let aim_at = |b: &BuildWorld, ph: &PhysWorld, yaw| { let feet = vec3(2.5, ph.ground(2.5, 2.5), 2.5); b.target(feet + Vec3::Y * 1.62, yaw, 0.0, feet, Floor, 0, ph) }; let mut b = BuildWorld::default();
    let steep = hill(2.2, 0.25); let p = aim_at(&b, &steep, 0.0); assert!(!p.valid && p.key.cell.y == 0 && b.refusal(&p, true, &steep) == Some(BuildRefusal::Underground), "its near edge would hang 1.8 m above the ground: {p:?}");
    let mut ph = hill(2.9, 0.12); let aim = aim_at;
    let p = aim(&b, &ph, 0.0); assert!(p.valid && p.key.cell == ivec3(0, 1, -1), "{p:?}"); let gaps = edge_gaps(&p.key, &ph); assert!(gaps[0] <= HANG && gaps[2] <= HANG_NEAR, "{gaps:?}");
    let down = aim(&b, &ph, std::f32::consts::PI); assert!(!down.valid || down.key.cell.y == 0, "downhill it would hang high: {down:?}");
    let id = b.place(&p, Wood, 0, &mut ph).unwrap(); assert_eq!(b.pieces.len(), 1); let w = b.place(&Placement { key: SlotKey::wall(p.key.cell, 0), rot: 0, valid: true }, Wood, 0, &mut ph).unwrap(); b.destroy(w, &mut ph); assert!(b.pieces.contains_key(&id) && !b.is_falling(id), "it stands by itself");
    // the same with the wall first, and on a client that has both pieces from the server
    b.destroy(id, &mut ph); let wall = Placement { key: SlotKey::wall(p.key.cell, 0), rot: 0, valid: true };
    let w = b.place(&wall, Wood, 0, &mut ph).unwrap(); let id = b.place(&p, Wood, 0, &mut ph).unwrap(); b.destroy(w, &mut ph); assert!(b.pieces.contains_key(&id) && !b.is_falling(id), "wall first, then the floor");
    let w = b.place(&wall, Wood, 0, &mut ph).unwrap(); for i in [w, id] { let q = b.take(i, &mut ph).unwrap(); assert!(b.put_back(q, &mut ph)) } b.destroy(w, &mut ph); assert!(b.pieces.contains_key(&id) && !b.is_falling(id), "on a client"); b.destroy(id, &mut ph);
    // a wall at the floor's own level: from now on the floor keeps that level
    b.place(&Placement { key: SlotKey::wall(ivec3(0, 0, -1), 0), rot: 0, valid: true }, Wood, 0, &mut ph).expect("a wall in the slope"); let q = aim(&b, &ph, 0.0); assert!(q.key.cell.y == 0 || !q.valid, "{q:?}");
}
