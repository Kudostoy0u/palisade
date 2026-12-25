//! One handler per GameEvent family.
use crate::{sim::*, *};
use pal_core::math::smoothstep;
use std::f32::consts::TAU;

struct Muzzle { star: f32, jet: (f32, f32), light: f32, smoke: usize, sparks: usize, casing: Option<(f32, Vec3)>, col: Vec3, life: f32 }
/// A gun that has no row in `muzzle` yet looks like the one it borrows from.
fn lent(i: ItemKind) -> ItemKind { if muzzle(i).star > 0.0 || i == ItemKind::Minigun { i } else { i.borrows().unwrap_or(i) } }
/// Cosine of 10 degrees: a barrel nearer than this to the line of the shot counts as raised.
pub(crate) const UP: f32 = 0.985;
/// Seconds from the throw to the bang; the sim's own number is 2.4.
const FUSE: f32 = 2.45;
/// The same for a charge out of the six-shot launcher.
pub(crate) const DRUM_FUSE: f32 = 2.05;
/// Seconds from the start of the reload until the two barrels stand open.
const BREECH_OPENS: f32 = 0.13;
/// The number of an empty case: the drawn one is 0.84 times as long, in metres. That is about three quarters of life size, because it flies past close to the lens (a real rifle case is 45 to 51 mm long).
fn muzzle(i: ItemKind) -> Muzzle {
    use ItemKind::*; let brass = hex(0xC2924E, 1.05); let red = hex(0xD8452E, 1.0); let warm = hex(0xFFC46A, 9.0); let m = |star, jet, light, smoke, sparks, casing, col, life| Muzzle { star, jet, light, smoke, sparks, casing, col, life };
    match i {
        AssaultRifle => m(0.46, (0.56, 0.23), 4.2, 1, 2, Some((0.040, brass)), warm, 0.04),
        // the heavy one of the two rifles: longer fire and a cross of side jets through the slots of the flash hider; seen from the own camera `near` keeps it off the sights
        BattleRifle => m(0.62, (0.86, 0.38), 7.0, 2, 4, Some((0.045, brass)), hex(0xFFB04A, 9.5), 0.052),
        // long barrel in a short gun: slim and clean
        BullpupRifle | Revolver => m(0.42, (0.68, 0.17), 3.8, 1, 2, Some((0.040, brass)), hex(0xFFD088, 9.0), 0.036),
        Smg => m(0.36, (0.4, 0.18), 3.2, 1, 1, Some((0.022, brass)), hex(0xFFD98A, 9.0), 0.034),
        // short barrel, small round, fast: a small round ball, never a wall of light
        CompactSmg => m(0.32, (0.3, 0.2), 3.0, 1, 1, Some((0.022, brass)), hex(0xFFDFA0, 9.0), 0.032),
        Pistol => m(0.38, (0.34, 0.18), 3.2, 1, 2, Some((0.024, brass)), warm, 0.034),
        // big slow round from a short barrel: a round ball twice the pistol's
        HeavyPistol => m(0.42, (0.46, 0.25), 5.0, 2, 4, Some((0.030, brass)), hex(0xFFB458, 9.5), 0.046),
        // brake with side jets and a large case thrown out by the shot itself
        HeavySniper => m(1.0, (1.9, 0.62), 9.0, 5, 6, Some((0.085, brass)), hex(0xFFD090, 11.0), 0.070),
        // slotted hider, three in quick succession: short, so that the target stays in sight between the rounds
        BurstRifle => m(0.44, (0.6, 0.2), 4.0, 1, 2, Some((0.040, brass)), hex(0xFFCC7C, 9.0), 0.034),
        PumpShotgun => m(0.68, (0.86, 0.46), 6.6, 4, 9, None, hex(0xFFB050, 10.0), 0.06),
        // the hull leaves at the pump stroke, not here
        HeavyShotgun => m(0.72, (0.90, 0.48), 7.0, 4, 9, None, hex(0xFFA545, 10.0), 0.058),
        // fires on and on: smaller and shorter than the others, so that the target stays in sight
        CombatShotgun => m(0.62, (0.66, 0.42), 5.6, 1, 5, Some((0.056, red)), hex(0xFFAE55, 9.0), 0.044),
        TacShotgun => m(0.66, (0.74, 0.42), 6.0, 2, 6, Some((0.056, red)), hex(0xFFB050, 9.0), 0.05),
        Sniper => m(0.8, (1.7, 0.34), 7.5, 4, 4, None, hex(0xFFE0A8, 11.0), 0.066),
        // two wide short barrels: more breadth than length, the largest of the shotguns. The cases stay in until it is broken open
        SawnOff => m(0.98, (0.92, 0.80), 8.0, 5, 11, None, hex(0xFFA848, 10.0), 0.062),
        // a thump, not a bang: hardly any fire, a round puff
        DrumLauncher => m(0.26, (0.24, 0.28), 2.6, 4, 2, None, hex(0xFFA860, 6.0), 0.045),
        Launcher => m(0.85, (0.7, 0.6), 7.0, 3, 6, None, hex(0xFF9A4A, 8.0), 0.083),
        _ => m(0.0, (0.0, 0.0), 0.0, 0, 0, None, warm, 0.0),
    }
}
pub(crate) struct Hitting { pub chips: &'static [u32], pub chip_col: Vec3, chip_n: f32, pub chip_size: f32, pub dust: Vec3, dust_a: f32, dust_n: f32, sparks: f32, decal: Option<(u32, f32)>, decal_col: Vec3 }
impl Hitting {
    /// Pieces torn off by a car, not by a bullet or a pickaxe: wood breaks away in longer lengths.
    pub fn torn(&self) -> f32 { if self.chips.first() == Some(&spr::SPLINTER_A) { self.chip_size * 3.0 } else { self.chip_size } }
}
pub(crate) fn hitting(s: Surface) -> Hitting {
    use Surface::*; let w = Vec3::ONE; let m = |chips, chip_col, chip_n, chip_size, dust, dust_a, dust_n, sparks, decal, decal_col| Hitting { chips, chip_col, chip_n, chip_size, dust, dust_a, dust_n, sparks, decal, decal_col };
    match s {
        Grass => m(&[spr::GRASS_BIT, spr::GRASS_BIT, spr::LEAF_B], hex(0x9CC34E, 1.0), 9.0, 0.11, hex(0x9A7B52, 1.0), 0.75, 3.0, 0.0, Some((spr::HOLE_DIRT, 0.3)), w * 0.9),
        Dirt => m(&[spr::STONE_CHIP], hex(0x8A6440, 1.0), 6.0, 0.06, hex(0xA98257, 1.0), 0.85, 4.0, 0.0, Some((spr::HOLE_DIRT, 0.32)), w),
        Sand => m(&[spr::STONE_CHIP], hex(0xE3C98F, 1.0), 4.0, 0.04, hex(0xEBD5A0, 1.05), 0.9, 5.0, 0.0, Some((spr::HOLE_DIRT, 0.34)), vec3(2.6, 2.3, 1.7)),
        Snow => m(&[spr::SNOW_CLUMP], w, 7.0, 0.09, hex(0xF2F7FF, 1.05), 0.9, 5.0, 0.0, Some((spr::HOLE_DIRT, 0.3)), vec3(3.4, 4.0, 5.0)),
        Rock => m(&[spr::STONE_CHIP], hex(0xB9B2BC, 1.0), 7.0, 0.085, hex(0xB5AEB8, 1.0), 0.6, 3.0, 2.0, Some((spr::HOLE_STONE, 0.24)), vec3(0.50, 0.48, 0.52)),
        Concrete => m(&[spr::STONE_CHIP], hex(0xE6E4DE, 1.0), 7.0, 0.07, hex(0xCFCBC2, 1.0), 0.6, 3.0, 2.0, Some((spr::HOLE_STONE, 0.22)), /* the chipped rim has the colour of the stone; in white three holes looked like eyes */ vec3(0.56, 0.52, 0.45)),
        Brick => m(&[spr::BRICK_CHIP_A, spr::BRICK_CHIP_B], w, 6.0, 0.1, hex(0xD6AC88, 1.0), 0.72, 5.0, 0.0, Some((spr::HOLE_STONE, 0.22)), vec3(1.0, 0.62, 0.5)),
        Wood => m(&[spr::SPLINTER_A, spr::SPLINTER_B, spr::SPLINTER_A], w * 1.1, 11.0, 0.062, hex(0xD2A26A, 1.0), 0.45, 1.0, 0.0, Some((spr::HOLE_WOOD, 0.22)), w),
        Metal => m(&[spr::METAL_SHARD_A], w, 2.0, 0.05, hex(0xB9BEC4, 1.0), 0.25, 0.0, 14.0, Some((spr::HOLE_METAL, 0.18)), w),
        Glass => m(&[spr::GLASS_SHARD], w * 1.2, 11.0, 0.1, hex(0xDDEFF2, 1.0), 0.3, 1.0, 1.0, Some((spr::HOLE_GLASS, 0.5)), w),
        Foliage => m(&[spr::LEAF_A, spr::LEAF_B], hex(0x7DB23E, 1.0), 8.0, 0.16, hex(0x8FA868, 1.0), 0.3, 1.0, 0.0, None, w),
        Fabric => m(&[spr::FABRIC], hex(0xE8DCC4, 1.0), 5.0, 0.08, hex(0xD8D2C4, 1.0), 0.6, 2.0, 0.0, None, w),
        Water => m(&[], w, 0.0, 0.0, w, 0.0, 0.0, 0.0, None, w),
        Flesh | Shield => m(&[], w, 0.0, 0.0, w, 0.0, 0.0, 0.0, None, w),
    }
}
/// Rejects events carrying unusable vectors (see `ok`).
pub(crate) fn sane(e: &GameEvent) -> bool {
    use GameEvent as E;
    match *e {
        E::Shot { muzzle, dir, .. } => ok(muzzle) && ok(dir), E::Tracer { from, to, .. } => ok(from) && ok(to), E::Impact { pos, nrm, .. } | E::HarvestHit { pos, nrm, .. } => ok(pos) && ok(nrm),
        E::ObjectDestroyed { pos, half, .. } | E::PieceDestroyed { pos, half, .. } => ok(pos) && ok(half), E::ProjectileTrail { pos, vel } | E::GrenadeThrown { pos, vel, .. } => ok(pos) && ok(vel), E::ItemLanded { pos, nrm, speed, .. } => ok(pos) && ok(nrm) && speed.is_finite(), E::Explosion { pos, radius } | E::Shockwave { pos, radius } => ok(pos) && radius.is_finite(),
        E::Damage { pos, amount, .. } => ok(pos) && amount.is_finite(), E::Footstep { pos, loud, .. } => ok(pos) && loud.is_finite(), E::Land { pos, speed, .. } => ok(pos) && speed.is_finite(),
        E::Down { pos, .. } | E::Revived { pos, .. } | E::ShieldBreak { pos, .. } | E::Eliminated { pos, .. } | E::Swing { pos, .. } | E::PiecePlaced { pos, .. } | E::PieceHit { pos, .. } | E::EditConfirm { pos, .. } | E::Jump { pos, .. } | E::ReloadStart { pos, .. } | E::ReloadShell { pos, .. } | E::ReloadEnd { pos, .. }
        | E::PumpAction { pos, .. } | E::Swap { pos, .. } | E::Pickup { pos, .. } | E::Dropped { pos } | E::ChestOpened { pos } | E::SupplySpawned { pos } | E::SupplyLanded { pos } | E::GrenadeBounce { pos } | E::ConsumeStart { pos, .. } | E::ConsumeEnd { pos, .. } | E::ConsumeCancelled { pos, .. } | E::TransportJump { pos, .. } | E::GliderOpen { pos, .. } | E::GliderClose { pos, .. } => ok(pos),
        E::Vehicle(ref v) => crate::vehicles::sane(v), E::Water(ref w) => crate::water::sane(w), E::Sandbox(ref w) => crate::sandbox::sane(w),
        _ => true,
    }
}
/// How debris of a material moves: gravity, restitution, spin, air drag, share of the outward push.
fn heft(s: Surface) -> (f32, f32, f32, f32, f32) { match s { Surface::Wood | Surface::Fabric | Surface::Foliage => (-15.0, 0.42, 7.0, 0.5, 1.15), Surface::Brick | Surface::Concrete | Surface::Rock => (-22.0, 0.17, 5.0, 0.12, 0.62), Surface::Metal => (-17.0, 0.5, 12.0, 0.7, 1.0), _ => (-16.0, 0.36, 14.0, 0.25, 1.0) } }
/// Colour variation of build-piece debris (multiplies the painted sprite), matching the kits: honey boards, clay blocks with one in five cream, worn teal over zinc.
fn piece_tint(r: Resource, k: f32, v: f32) -> Vec3 { (match r { Resource::Wood => if k < 0.3 { vec3(0.62, 0.5, 0.42) } else { vec3(1.08, 0.98, 0.84) }, Resource::Brick => if k < 0.2 { vec3(1.3, 3.3, 3.2) } else { vec3(0.92, 1.12, 1.05) }, Resource::Metal => if k < 0.62 { vec3(0.22, 0.56, 0.49) } else { vec3(0.8, 0.8, 0.7) } }) * v }
pub(crate) fn ground_dust(s: Surface) -> Vec3 { use Surface::*; match s { Grass | Foliage => hex(0xA9A070, 1.0), Dirt => hex(0xA98257, 1.0), Sand => hex(0xEBD5A0, 1.05), Snow => hex(0xF4F8FF, 1.1), Wood => hex(0xC9AE85, 1.0), Brick => hex(0xC09080, 1.0), _ => hex(0xC4C1BC, 1.0) } }
fn res_surface(r: Resource) -> Surface { match r { Resource::Wood => Surface::Wood, Resource::Brick => Surface::Brick, Resource::Metal => Surface::Metal } }

impl Fx {
    pub(crate) fn on_event(&mut self, e: &GameEvent, local: ActorId) {
        use GameEvent as E;
        match *e {
            E::Shot { actor, item, muzzle, dir } => { self.last_gun.insert(actor, item); self.aim.insert(actor, dir.normalize_or(-Vec3::Z)); let d = dir.normalize_or(-Vec3::Z); self.later(held::Shot::Fire { actor, item, muzzle, dir: d, mine: actor == local }) }
            E::Spin { actor, up, .. } => self.barrel_spin(actor, up), E::Shockwave { pos, radius } => self.shockwave(pos, radius),
            E::Tracer { actor, item, from, to } => self.later(held::Shot::Tracer { actor, item, from, to, mine: actor == local }),
            E::Impact { pos, nrm, surface } => self.impact(pos, nrm.normalize_or(Vec3::Y), surface),
            E::Damage { target, by, head, shield, pos, amount, .. } => { match by.filter(|b| *b != target).and_then(|b| self.aim.get(&b)) { Some(d) => { let d = *d; self.hit_dir.insert(target, d); } None => { self.hit_dir.remove(&target); } } if target != local { let d = self.hit_dir.get(&target).copied(); self.damage(pos, amount, head, shield, d) } else if self.dist(pos) > 1.8 { let d = self.hit_dir.get(&target).copied(); let (u, f) = self.across(pos, d); let c = if shield { hex(CYAN, 4.0) } else { hex(0xFFD9B4, 4.0) }; for _ in 0..5 { let v = cone(&mut self.rng, u, 0.5) * self.r(2.0, 5.0); let l = self.r(0.12, 0.22); self.spark(pos + f * 0.25, v, 0.024, l, c, -9.0) } } }
            E::ShieldBreak { actor, pos } => { let d = self.hit_dir.get(&actor).copied(); self.shield_break(pos, actor == local, d) },
            E::Down { pos, .. } => self.went_down(pos), E::Revived { pos, .. } => self.helped_up(pos),
            E::Eliminated { actor, pos, .. } => { let d = self.hit_dir.remove(&actor); self.eliminated(pos, d) },
            E::HarvestHit { pos, nrm, surface, res, crit, .. } => self.harvest(pos, nrm.normalize_or(Vec3::Y), surface, res, crit),
            E::ObjectDestroyed { object, pos, half, .. } if self.is_felled(object) => { self.mark_gone(pos, half); self.decals.remove_box(pos, half) }
            E::ObjectDestroyed { pos, half, surface, .. } => self.object_destroyed(pos, half, surface, false),
            E::PiecePlaced { kind, res, pos, .. } => { self.placed(kind, res, pos); if self.parts.len() >= 1024 { self.parts.remove(0); } self.parts.push((pos, kind)) }
            E::PieceHit { pos, res, .. } => self.piece_hit(pos, res),
            E::PieceDestroyed { kind, res, pos, half, .. } => { self.parts.retain(|p| p.1 != kind || p.0.distance_squared(pos) > 0.01); self.piece_destroyed(kind, res, pos, half) }
            E::ItemLanded { item, pos, nrm, speed, surface, .. } => self.item_landed(item, pos, nrm.normalize_or(Vec3::Y), speed, surface),
            E::EditConfirm { pos, .. } => self.edit_confirm(pos),
            E::Footstep { pos, surface, loud, actor } => self.footstep(pos, surface, loud, actor),
            E::Jump { pos, .. } => for _ in 0..self.n(4.0, pos) { let a = self.r(0.0, TAU); let d = vec3(a.cos(), 0.0, a.sin()); self.dust(pos + d * 0.18 + Vec3::Y * 0.08, d * 1.1 + Vec3::Y * 0.3, (0.14, 0.4), 0.25, hex(0xC8BFA4, 1.0), 0.34) },
            E::Land { actor, pos, speed, surface } => if surface == Surface::Water { let y = self.surface_at(actor).unwrap_or(pos.y); self.plunge(actor, vec3(pos.x, y, pos.z), speed) } else { // the glider comes down slowly but fast over the ground: heels dig in, so it raises more than the fall alone would
                let glided = self.folded.is_some_and(|(a, t)| a == actor && (self.time - t).abs() < 0.05); self.land(pos, if glided { speed.max(16.5) } else { speed }, surface) },
            E::Water(ref w) => self.water_event(w), E::Sandbox(ref w) => self.sandbox_event(w),
            E::PumpAction { actor, pos } => { let (sz, c) = match self.last_gun.get(&actor) { Some(ItemKind::Sniper) => (0.075, hex(0xE8B65A, 1.1)), _ => (0.07, hex(0xD8452E, 1.0)) }; let a = self.aim.get(&actor).copied().unwrap_or(self.cam.fwd()); let side = a.cross(Vec3::Y).normalize_or(Vec3::X); self.later(held::Shot::Case { actor, pos: pos + Vec3::Y * 0.42 + a * 0.34 + side * 0.2, right: side, size: sz, col: c }) }
            E::Pickup { rarity, pos, item, .. } => self.pickup(pos, rarity, item),
            E::Dropped { pos } => for _ in 0..self.n(3.0, pos) { let v = self.sph() * 0.6; self.dust(pos, v, (0.12, 0.4), 0.4, hex(0xC8BFA4, 1.0), 0.35) },
            E::ChestOpened { pos } => self.chest(pos),
            E::SupplySpawned { pos } => { self.flash(spr::SPARKLE, pos, (6.0, 10.0), 0.6, hex(AMBER, 6.0), 1.0); self.burst(BurstKind::SmokeColumn(-1.0), pos, 1.2) }
            E::SupplyLanded { pos } => { self.land(pos, 16.0, Surface::Dirt); self.ground_ring(pos, 5.0, hex(0xEADBB8, 1.0), 0.5); for _ in 0..self.n(16.0, pos) { let a = self.r(0.0, TAU); let d = vec3(a.cos(), 0.12, a.sin()); let s = self.r(4.0, 7.0); self.dust(pos + d * 0.8, d * s, (0.6, 1.9), 1.3, hex(0xC9B58A, 1.0), 0.6) } }
            E::Explosion { pos, radius } => { self.thrown.retain(|g| (g.0 - pos).length() > 1.5); self.explosion(pos, radius) }
            E::ProjectileTrail { pos, vel } => self.trail(pos, vel),
            E::ReloadStart { actor, item: ItemKind::SawnOff, pos } => self.later(held::Shot::Breech { actor, pos, left: BREECH_OPENS }),
            E::GrenadeBounce { pos } => { if let Some(g) = self.thrown.iter_mut().find(|g| (g.0 - pos).length() < 1.6) { *g = (pos, Vec3::ZERO, self.time, g.3) } for _ in 0..3 { let v = self.sph() * 1.2 + Vec3::Y; self.dust(pos, v, (0.1, 0.3), 0.35, hex(0xC8BFA4, 1.0), 0.4) } for _ in 0..3 { let v = self.sph() * 2.0 + Vec3::Y * 1.5; self.spark(pos, v, 0.025, 0.25, hex(AMBER, 5.0), -9.0) } }
            E::GrenadeThrown { pos, vel, .. } => self.throw(pos, vel),
            E::Vehicle(ref v) => self.vehicle_event(v),
            E::ConsumeCancelled { item, pos, .. } => self.heal_lost(pos, matches!(item, ItemKind::ShieldSmall | ItemKind::ShieldBig)),
            E::ConsumeEnd { item, pos, .. } => self.healed(pos, matches!(item, ItemKind::ShieldSmall | ItemKind::ShieldBig)),
            E::TransportJump { pos, .. } => for _ in 0..self.n(8.0, pos) { let v = self.sph() * 2.0; let s = self.puff(pos + v * 0.3, v, (0.5, 1.8), 0.9, (Vec3::ONE, Vec3::ONE), 0.35); self.pool.add(&s) },
            E::GliderOpen { pos, .. } => { let t = self.time; self.opened.retain(|o| t - o.1 < 0.2); self.opened.push((pos, t)) }
            E::GliderClose { actor, .. } => self.folded = Some((actor, self.time)),
            E::StormDamage { actor } => if actor == local { let p = self.cam.pos + self.cam.fwd() * 2.6; for _ in 0..7 { let o = self.sph() * vec3(1.6, 1.1, 1.6); self.spark(p + o, self.wind * 2.0 + o, 0.03, 0.4, hex(CORAL, 6.0), 0.5) } },
            _ => {}
        }
    }

    pub(crate) fn shot(&mut self, actor: ActorId, item: ItemKind, p: Vec3, dir: Vec3, aim: Vec3, mine: bool, gun: Option<held::GunAt>) {
        let down = item == ItemKind::CompactSmg; // its cases leave through the underside
        let item = lent(item);
        let m = muzzle(item); if m.star == 0.0 { return } let k = self.r(0.85, 1.2); let star = spr::STAR_A + self.rng.below(2) as u32; let p = if gun.is_some() { p } else { p - dir * 0.07 }; /* nobody tells where the gun goes: the kick pulls it back while the flash stands */ let d = self.dist(p); let near = if mine { 0.4 + 0.45 * math::smoothstep(1.6, 4.6, d) } else { 1.0 };
        // far muzzle flashes stay visible as a glint
        let far = (d / 60.0).clamp(1.0, 3.0);
        // the fire hangs on the gun, see held.rs: its parts are placed from the muzzle
        let mut fire = vec![self.flash_of(star, dir * 0.06, (m.star * k * near * far, m.star * k * 0.7 * far), m.life, m.col, 1.0), self.flash_of(spr::GLOW, dir * 0.1, (m.star * 1.5 * near * far, m.star * 1.1 * near), m.life, m.col * 0.07, 0.5)];
        let l = m.jet.0 * k; let jet = Spawn { pos: dir * l * 0.46, vel: dir * 3.0, size: (m.jet.1, m.jet.1 * 0.7), life: m.life * 1.1, col: (m.col * 0.9, m.col * vec3(0.9, 0.5, 0.3)), sprite: spr::JET, additive: 1.0, soft: 0.0, fade: (0.0, 0.4), stretch: Stretch::Fixed(dir * l), prio: Prio::High, ..Default::default() }; fire.push(jet);
        self.lights.add(p + dir * 0.4, m.light, m.col * 0.55, m.life + 0.03); if d > 160.0 { self.hang(actor, p, dir, fire); return }
        if matches!(item, ItemKind::PumpShotgun | ItemKind::TacShotgun | ItemKind::HeavyShotgun | ItemKind::CombatShotgun | ItemKind::SawnOff) { let side = dir.cross(Vec3::Y).normalize_or(Vec3::X); for s in [-1.0, 1.0] { let u = (dir * 0.9 + side * s * 0.65).normalize(); fire.push(Spawn { pos: u * l * 0.27, size: (m.jet.1 * 0.5, m.jet.1 * 0.4), stretch: Stretch::Fixed(u * l * 0.6), ..jet }) } }
        if item == ItemKind::BattleRifle { let side = dir.cross(Vec3::Y).normalize_or(Vec3::X); let up = side.cross(dir); // through the slots: aside, and up as well where it does not stand before the own sights
            for u in [side, -side, up] { if mine && u == up { continue } let u = (dir * 0.55 + u).normalize_or(dir); fire.push(Spawn { pos: u * 0.1, size: (0.24, 0.15), stretch: Stretch::Fixed(u * 0.52 * k), ..jet }); } }
        self.hang(actor, p, dir, fire);
        if let Some((s, c)) = m.casing { self.casing(gun.map_or(p - dir * 0.42, |g| g.port), if down { Vec3::ZERO } else { dir.cross(Vec3::Y).normalize_or(Vec3::X) }, s, c) }
        if gun.is_some() && aim.dot(dir) < UP { self.later(held::Shot::Exhaust { actor, item, pos: p, dir: aim, left: 0.05, mine }) } else { self.shot_smoke(item, p, dir, mine) }
    }
    /// Sparks and smoke of a shot. Unlike the fire they do not hang on the gun, so they leave only once the barrel points where it shoots.
    pub(crate) fn shot_smoke(&mut self, item: ItemKind, p: Vec3, dir: Vec3, mine: bool) {
        let m = muzzle(item);
        if item == ItemKind::BattleRifle { let side = dir.cross(Vec3::Y).normalize_or(Vec3::X); for u in [side, -side] { let u = (dir * 0.55 + u).normalize_or(dir); let v = u * self.r(1.2, 3.4) + dir * self.r(0.2, 1.4); let c = hex(0xDCD8D0, 1.0); let l = self.r(0.2, 0.38); let q = Spawn { sprite: spr::WISP, drag: 4.0, accel: 0.7, stretch: Stretch::Fixed(u * l), ..self.puff(p + u * 0.14, v, (0.12, 0.6), 0.5, (c, c), 0.42) }; self.pool.add(&q) } }
        for _ in 0..self.n(m.sparks as f32, p) { let v = cone(&mut self.rng, dir, 0.3) * self.r(9.0, 22.0); self.spark(p, v, 0.022, 0.16, m.col, -6.0) }
        for i in 0..if item == ItemKind::BattleRifle { 0 } else { self.n(m.smoke as f32, p).max((m.smoke > 1) as usize) } { let s = self.r(0.8, 3.4) * if m.smoke > 2 { 1.5 } else { 1.0 }; let v = cone(&mut self.rng, dir, 0.3) * s + Vec3::Y * 0.25; let z = 0.1 + 0.05 * m.smoke as f32; let c = hex(0xDCD8D0, 1.0);
            let q = Spawn { delay: 0.016 * (1 + i / 2) as f32, sprite: if i == 0 { spr::WISP } else { self.smoke_sprite() }, drag: 4.5, accel: 0.9, ..self.puff(p + dir * 0.12, v, (z, z * 3.4), match item { ItemKind::TacShotgun => 0.4, ItemKind::PumpShotgun | ItemKind::HeavyShotgun | ItemKind::SawnOff => 0.6, ItemKind::DrumLauncher => 0.7, ItemKind::Launcher => 0.55, _ => 0.55 }, (c, c), 0.34) }; self.pool.add(&q) }
        if item == ItemKind::Sniper { let c = hex(0xE6E2DA, 1.0); for i in 0..10 { let a = i as f32 / 10.0 * TAU; let side = dir.cross(Vec3::Y).normalize_or(Vec3::X); let u = side * a.cos() + side.cross(dir) * a.sin(); let q = Spawn { drag: 5.0, ..self.puff(p + dir * 0.35 + u * 0.06, dir * 2.2 + u * 2.3, (0.08, 0.3), 0.5, (c, c), 0.34) }; self.pool.add(&q) } }
        if item == ItemKind::Launcher { self.back_blast(p, dir, mine) }
    }
    /// One empty case that falls out of an open cylinder.
    pub fn case_falls(&mut self, p: Vec3) { if p.is_finite() { self.casing(p, Vec3::ZERO, 0.030, hex(0xC2924E, 1.05)) } }
    /// An empty case: to the right, up and slightly back; with `right` = zero it drops out of the underside.
    pub(crate) fn casing(&mut self, p: Vec3, right: Vec3, size: f32, col: Vec3) {
        if self.dist(p) > 16.0 { return } let v = if right == Vec3::ZERO { Vec3::Y * self.r(-1.2, -0.6) + self.sph() * 0.3 } else { right * self.r(1.6, 2.6) + Vec3::Y * self.r(1.8, 2.7) + right.cross(Vec3::Y) * self.r(0.2, 0.7) + self.sph() * 0.35 };
        let s = Spawn { pos: p, vel: v, size: (size, size), life: 1.6, col: (col, col), sprite: spr::CASING, rot: self.r(0.0, 6.28), spin: self.r(-22.0, 22.0), lit: 0.85, fade: (0.0, 0.85), accel: -14.0, soft: 0.0, hit: Hit::Bounce(0.42), floor: p.y - 1.5, ..Default::default() }; self.pool.add(&s)
    }
    pub(crate) fn tracer(&mut self, item: ItemKind, from: Vec3, to: Vec3, mine: bool) {
        use ItemKind::*; let item = lent(item); let d = to - from; let len = d.length(); if len < 0.8 { return } let dir = d / len;
        // seconds until the streak is gone. A shotgun sends a whole fan, so each of its streaks is thinner and shorter
        let (w, life, c): (f32, f32, Vec3) = match item { PumpShotgun | TacShotgun | HeavyShotgun | CombatShotgun | SawnOff => (0.034, 0.055, hex(0xFFB25E, 3.0)), BattleRifle => (0.07, 0.095, hex(0xFFC070, 4.4)), CompactSmg => (0.042, 0.07, hex(0xFFE2A6, 3.6)), Smg => (0.048, 0.075, hex(0xFFDC96, 3.6)), Pistol => (0.05, 0.075, hex(0xFFD08A, 3.6)), _ => (0.06, 0.085, hex(0xFFC878, 4.2)) };
        self.tracers.add(Tracer { from, dir, len, age: 0.0, life, width: if mine { w * 0.55 } else { w * 1.35 }, col: if mine { c } else { c * vec3(1.15, 0.8, 0.7) }, bare: false });
    }
    /// The sniper's round flies: one call for every piece of its real path, drop included. The slug glows on the piece it is on, and a thin thread of vapour stays behind for 0.6 s.
    pub(crate) fn slug(&mut self, from: Vec3, to: Vec3, mine: bool) {
        let d = to - from; let len = d.length(); if len < 0.05 { return } let dir = d / len; let c = hex(0xFFE9C8, 5.0);
        self.tracers.add(Tracer { from, dir, len, age: 0.0, life: 0.034, width: if mine { 0.045 } else { 0.08 }, col: if mine { c } else { c * vec3(1.15, 0.8, 0.7) }, bare: true });
        // the round itself: a small hot point at the head of the piece
        let far = self.dist(to); if far < 500.0 { let z = (0.16 + far * 0.004) * smoothstep(1.0, 6.0, far); let s = Spawn { pos: to, size: (z, z), life: 0.034, col: (c * 0.9, c * 0.9), sprite: spr::GLOW_CORE, additive: 1.0, soft: 0.0, fade: (0.0, 1.0), prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
        let m = (from + to) * 0.5; let far = self.dist(m); let near = smoothstep(2.0, 12.0, far); if near <= 0.0 || far > 500.0 { return }
        // never thinner than about a pixel. The shooter looks along it: fainter for him. It does not drift: pieces of different age would come apart
        let z = far * 0.0011; let s = Spawn { pos: m, size: (0.03 + z, 0.1 + z), life: 0.6, col: (Vec3::ONE, Vec3::ONE), alpha: near * if mine { 0.3 } else { 0.5 }, sprite: spr::VEIL, stretch: Stretch::Fixed(dir * len * JOIN), lit: 0.6, soft: 0.0, fade: (0.0, 0.1), prio: Prio::High, ..Default::default() }; self.pool.add(&s)
    }

    fn impact(&mut self, p: Vec3, n: Vec3, s: Surface) {
        let d = self.dist(p); if d > 260.0 { return }
        match s { Surface::Water => return self.splash(p, 0.55), Surface::Shield => return self.shield_hit(p, 10.0, None), Surface::Flesh => return, _ => {} }
        let h = hitting(s); let o = p + n * 0.03;
        let st = spr::STAR_A + self.rng.below(2) as u32; let hot = h.sparks > 0.0 || matches!(s, Surface::Glass); if hot { self.flash(st, o + n * 0.04, (0.3, 0.16), 0.05, hex(0xFFE2B0, if h.sparks > 3.0 { 8.0 } else { 3.0 }), 0.9) }
        for _ in 0..self.n(h.chip_n, p) { let sp = *self.rng.pick(h.chips); let v = cone(&mut self.rng, n, 0.85) * self.r(1.8, 5.2) + Vec3::Y * 0.8; let c = h.chip_col * self.r(0.62, 1.12); let (z, l) = (h.chip_size * self.r(0.5, 1.15), self.r(0.5, 1.0)); if matches!(s, Surface::Foliage) { self.leaf(o, v * 0.6, z, l * 2.0, c) } else { self.chip(sp, o, v, z, l, c) } }
        for i in 0..self.n(h.dust_n + 2.0, p) { let u = i as f32 / (h.dust_n + 2.0); let v = cone(&mut self.rng, n, 0.5 - 0.3 * u) * (0.3 + 2.7 * u); self.dust(o, v, (0.09, 0.46 - 0.2 * u), 0.5 - 0.2 * u, h.dust, h.dust_a) }
        for _ in 0..self.n(h.sparks, p) { let v = cone(&mut self.rng, n, 0.9) * self.r(3.0, 10.0); self.spark(o, v, 0.026, self.rng.clone().range(0.15, 0.42), hex(0xFFC46A, 8.0), -14.0) }
        match s {
            // wood: pale flecks spit out along the grain
            Surface::Wood => for _ in 0..self.n(5.0, p) { let v = n * self.r(2.0, 5.0) + vec3(self.r(-0.5, 0.5), self.r(-3.0, 3.4), self.r(-0.5, 0.5)); let (z, l) = (self.r(0.03, 0.07), self.r(0.3, 0.6)); self.chip(spr::SPLINTER_A, o, v, z, l, vec3(1.5, 1.45, 1.3)) },
            // masonry: a trickle of crumbs runs down the wall after the hit
            Surface::Brick | Surface::Rock | Surface::Concrete => for i in 0..self.n(6.0, p) { let v = n * self.r(0.15, 0.6) + Vec3::Y * self.r(-0.6, 0.4) + self.sph() * 0.25; let z = self.r(0.02, 0.045); let (sp, c) = if s == Surface::Brick { (spr::BRICK_CHIP_B, vec3(1.0, 1.3, 1.3)) } else { (spr::STONE_CHIP, h.chip_col) }; let q = Spawn { delay: 0.05 + 0.045 * i as f32, ..self.chip_of(sp, o + n * 0.02, v, z, 0.7, c) }; self.pool.add(&q) },
            _ => {}
        }
        if h.sparks > 3.0 { self.lights.add(o + n * 0.15, 1.8, hex(0xFFC46A, 2.0), 0.07) }
        if let Some((sp, z)) = h.decal { if d < 90.0 { let (k, r) = (self.r(0.85, 1.2), if sp == spr::HOLE_WOOD { self.r(-0.2, 0.2) } else { self.r(0.0, TAU) }); self.decals.add(p, n, z * k, r, sp, h.decal_col.extend(1.0), 22.0) } }
    }
    /// Struck metal rings: two hairline waves in quick succession.
    fn clang(&mut self, p: Vec3, size: f32) { let c = hex(0xDCEBEE, 1.1); let big = size > 1.0; for (delay, k, a) in [(0.0, 1.0, if big { 0.2 } else { 0.3 }), (0.055, 0.66, if big { 0.12 } else { 0.18 })] { let s = Spawn { pos: p, delay, size: (size * 0.25, size * k), life: 0.15, col: (c, c), alpha: a, sprite: spr::RING, additive: 0.3, soft: 0.0, ease: 2.0, fade: (0.0, 0.1), ..Default::default() }; self.pool.add(&s) } }
    fn leaf(&mut self, p: Vec3, v: Vec3, size: f32, life: f32, col: Vec3) { let sp = if self.rng.chance(0.5) { spr::LEAF_A } else { spr::LEAF_B }; self.leaf_as(sp, p, v, size, life, col) }
    pub(crate) fn leaf_as(&mut self, sprite: u32, p: Vec3, v: Vec3, size: f32, life: f32, col: Vec3) { let s = Spawn { pos: p, vel: v, size: (size, size), life, col: (col, col * vec3(0.95, 0.9, 0.8)), sprite, rot: self.r(0.0, 6.28), spin: self.r(-5.0, 5.0), lit: 1.0, fade: (0.02, 0.8), drag: 2.2, accel: -3.6, wind: 1.0, swirl: 1.1, soft: 0.0, hit: Hit::Bounce(0.0), ..Default::default() }; self.pool.add(&s) }
    pub(crate) fn splash(&mut self, p: Vec3, k: f32) {
        let c = hex(0xDDF3F5, 1.1); let s = Spawn { pos: p - Vec3::Y * k * 0.05, size: (k * 0.6, k * 1.25), life: 0.42, col: (c, c), sprite: spr::SPLASH, lit: 1.0, ease: 3.0, fade: (0.0, 0.35), stretch: Stretch::Anchored(Vec3::Y * k * 1.45, 0.25, 1.0), ..Default::default() }; self.pool.add(&s);
        self.ripple(p, (k * 0.2, k * 1.6), 0.06 + 0.04 * k, 0.5, 1.1);
        for _ in 0..self.n(9.0 * k.max(0.6), p) { let v = cone(&mut self.rng, Vec3::Y, 0.55) * self.r(1.8, 4.4) * k.sqrt(); let z = self.r(0.03, 0.075) * k.sqrt(); let s = Spawn { pos: p, vel: v, size: (z, z * 0.7), life: 0.7, col: (c, c), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -13.0, stretch: Stretch::Vel(0.03, z, z * 3.0), hit: Hit::Die, ..Default::default() }; self.pool.add(&s) }
        self.dust(p + Vec3::Y * 0.1, Vec3::Y * 0.9 * k, (0.2 * k, 0.9 * k), 0.5, Vec3::ONE, 0.35);
    }

    /// A hit on a body: a small hot mark where it landed and a short spray that carries on the way the shot went. Nothing larger than a hand, so the target stays in view.
    fn damage(&mut self, p: Vec3, amount: f32, head: bool, shield: bool, hit: Option<Vec3>) {
        if shield { return self.shield_hit(p, amount, hit) }
        let (d, f) = self.across(p, hit); let c = if head { hex(AMBER, 7.0) } else { hex(0xFFD9B4, 4.5) }; let k = 0.8 + (amount / 60.0).min(1.0) * 0.5; let p = p - f * 0.1;
        let s = Spawn { pos: p + d * 0.1, size: (0.34 * k, 0.16), life: 0.07, col: (c, c * vec3(1.0, 0.7, 0.5)), sprite: spr::STAR_B, rot: self.r(0.0, TAU), additive: 0.9, soft: 0.0, fade: (0.0, 0.3), prio: Prio::High, ..Default::default() }; self.pool.add(&s);
        if head { for a in [-0.35f32, 0.0, 0.35] { let u = Quat::from_axis_angle(f, a) * d; let l = 0.62 - 0.5 * a.abs(); let s = Spawn { pos: p + u * 0.1, vel: u * 1.5, size: (0.4, 0.22), life: 0.15, col: (Vec3::splat(1.7), Vec3::ONE), sprite: spr::TONGUE, additive: 0.1, soft: 0.0, ease: 2.0, stretch: Stretch::Anchored(u * l, 0.5, 1.0), fade: (0.0, 0.4), prio: Prio::High, ..Default::default() }; self.pool.add(&s) } }
        for _ in 0..self.n(8.0 * k, p) { let v = cone(&mut self.rng, d, 0.6) * self.r(2.0, 6.5); let l = self.r(0.14, 0.28); self.spark(p, v, 0.03, l, c, -9.0) }
        // what the shot knocks out of the clothes: a puff of dust and loose fibres that leave on the far side. A heavy hit throws about 0.6 m of it, one bullet of a burst a third as much
        let w = (amount / 60.0).clamp(0.3, 1.15); let far = (self.dist(p) / 22.0).clamp(1.0, 1.9); let o = p + f * 0.22;
        for i in 0..self.n(3.0 + 4.0 * w, p).max(2) { let u = i as f32 / 6.0; let v = cone(&mut self.rng, d, 0.42) * (1.2 + 5.2 * u) * w.sqrt(); let z = (0.16 + 0.24 * w) * self.r(0.8, 1.15) * far; let l = self.r(0.15, 0.21); let c = hex(*self.rng.pick(&[0xE9DFC9, 0xD8C8AA]), 1.0); let s = Spawn { drag: 7.0, soft: 0.0, fade: (0.0, 0.25), prio: Prio::High, ..self.puff(o + d * 0.12, v, (z * 0.45, z), l, (c, c * 0.85), 0.62) }; self.pool.add(&s) }
        for _ in 0..self.n(4.0 + 9.0 * w, p) { let v = cone(&mut self.rng, d, 0.62) * self.r(2.0, 6.0); let z = self.r(0.03, 0.065) * far; let c = hex(*self.rng.pick(&[0xF4EEDF, 0xE3D6BC, 0xBFAF92]), 1.0); let l = self.r(0.14, 0.24); let s = Spawn { pos: o, vel: v, size: (z, z * 0.7), life: l, col: (c, c), sprite: if self.rng.chance(0.6) { spr::FABRIC } else { spr::SPLINTER_A }, rot: self.r(0.0, TAU), spin: self.r(-14.0, 14.0), lit: 1.0, soft: 0.0, fade: (0.0, 0.5), drag: 4.0, accel: -4.0, prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
    }
    pub(crate) fn shard(&mut self, p: Vec3, v: Vec3, z: f32, life: f32, k: f32) { let c = hex(CYAN, k); let s = Spawn { pos: p, vel: v, size: (z, z * 0.55), life, col: (c, hex(0x3F8CFF, k * 0.6)), sprite: if self.rng.chance(0.5) { spr::SHIELD_SHARD_A } else { spr::SHIELD_SHARD_B }, rot: self.r(0.0, 6.28), spin: self.r(-9.0, 9.0), additive: 0.6, soft: 0.0, fade: (0.0, 0.45), drag: 2.4, accel: -5.0, ..Default::default() }; self.pool.add(&s) }
    fn shield_hit(&mut self, p: Vec3, amount: f32, hit: Option<Vec3>) {
        let (d, f) = self.across(p, hit); let k = 0.8 + (amount / 60.0).min(1.0) * 0.4; let p = p - f * 0.1; self.flash(spr::SHIELD_WEB, p, (0.24 * k, 0.6 * k), 0.17, hex(CYAN, 2.2), 0.8);
        for _ in 0..self.n(6.0 * k, p) { let v = cone(&mut self.rng, d, 0.9) * self.r(1.8, 4.6); let z = self.r(0.05, 0.11); self.shard(p, v, z, 0.36, 2.4) }
        self.lights.add(p, 2.4, hex(CYAN, 1.6), 0.12);
    }
    fn shield_break(&mut self, p: Vec3, mine: bool, hit: Option<Vec3>) {
        // accepts feet or chest positions: the shell is centred about a metre above whatever the lower one is
        let c = p + Vec3::Y * 0.25; if mine { // the camera sits right behind the player: keep the screen clear, just a rim of shards
            for _ in 0..16 { let o = self.sph(); self.shard(c + o * 0.7, o * 3.2, 0.13, 0.5, 2.0) } for i in 0..5 { let a = i as f32 * 1.26 + 0.6; let o = vec3(a.cos(), 0.35, a.sin()); let z = self.r(0.3, 0.42); self.shard(c + o * 0.8, o * 2.2, z, 0.4, 1.5) } self.lights.add(c, 5.0, hex(CYAN, 3.0), 0.25); return }
        // the shell gives way on the far side: plates peel off the outline of the body and are carried on by the shot, a few arcs jump across the hole
        let (d, f) = self.across(c, hit); let side = d.cross(f).normalize_or(Vec3::X); let b = c + f * 0.36; self.flash(spr::SHIELD_WEB, b, (1.1, 2.1), 0.2, hex(CYAN, 1.7), 0.8);
        for i in 0..self.n(24.0, p).max(8) { let a = (i as f32 * 2.4 + self.r(-0.2, 0.2)).sin() * 2.6; let u = d * a.cos() + side * a.sin(); let lead = 0.5 + 0.5 * a.cos(); let q = b + u * vec3(0.5, 0.85, 0.5); let v = u * self.r(1.4, 3.0) + d * self.r(1.0, 5.6) * lead; let (z, l) = (self.r(0.07, 0.14) + 0.12 * lead * self.r(0.2, 1.0), self.r(0.32, 0.6)); self.shard(q, v, z, l, 2.4) }
        for i in 0..4 { let u = (d + side * self.r(-0.9, 0.9)).normalize_or(d); let l = self.r(0.5, 0.95); let s = Spawn { pos: b + u * 0.7, delay: 0.017 * i as f32, vel: u * 2.4, size: (0.34, 0.24), life: 0.1, col: (hex(CYAN, 3.4), hex(CYAN, 2.4)), sprite: spr::ARC_A, additive: 0.8, soft: 0.0, stretch: Stretch::Fixed(u * l * if i % 2 == 0 { 1.0 } else { -1.0 }), fade: (0.0, 0.5), prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
        for _ in 0..self.n(9.0, p) { let v = cone(&mut self.rng, d, 0.7) * self.r(4.0, 9.0); self.spark(b, v, 0.032, 0.26, hex(CYAN, 6.0), -4.0) } self.lights.add(b, 5.0, hex(CYAN, 3.2), 0.2);
    }
    /// Direction of a blow as it reads on screen: what is left of `d` in the picture plane, leaned up, never edge-on.
    fn across(&self, c: Vec3, d: Option<Vec3>) -> (Vec3, Vec3) {
        let f = (c - self.cam.pos).normalize_or(-Vec3::Z); let rt = f.cross(Vec3::Y).normalize_or(Vec3::X); let up = rt.cross(f);
        let Some(d) = d else { return (up, f) }; let x = d.dot(rt); let y = d.dot(up); ((rt * (x + 0.75 * if x < 0.0 { -1.0 } else { 1.0 }) + up * (0.62 + y.max(-0.3))).normalize_or(up), f)
    }
    /// Our elimination signature: the last blow goes through. Torn tongues, cream to amber to coral to plum, tear out of the far side of the body in the
    /// direction of the shot. Everything large stays BEHIND the body, so the figure is a clean silhouette in front of it. All gone within 0.6 s.
    fn eliminated(&mut self, p: Vec3, hit: Option<Vec3>) {
        let c = p + Vec3::Y * 1.05; let (d, f) = self.across(c, hit); let d = (d + (self.cam.rot * Vec3::Y) * 0.55).normalize_or(d); // more up than sideways: beside him there may be a rock or a wall, above him there is air
        let side = d.cross(f).normalize_or(Vec3::X); let away = self.dist(p); let q = math::smoothstep(10.0, 40.0, away); let far = (1.0 + 1.05 * q) * (away / 40.0).clamp(1.0, 2.0); let back = c + f * 0.42; let ang = |a: f32| d * a.cos() + side * a.sin();
        // the crest: one long leader and its followers overlap at the root, so it stays ONE shape; it opens, then burns away from the edges inwards
        for (i, (a, l)) in [(0.02f32, 1.9f32), (-0.2, 1.5), (0.25, 1.42), (-0.43, 1.12), (0.5, 0.98), (-0.7, 0.8), (0.8, 0.62)].into_iter().take(if q > 0.6 { 5 } else { 7 }).enumerate() { let u = ang(a * (1.0 - 0.15 * q) + self.r(-0.05, 0.05)); let l = l * far * self.r(0.9, 1.1); let w = l * (self.r(0.78, 0.98) + 0.22 * q) + 0.14;
            let s = Spawn { pos: back - u * 0.1 + f * 0.02 * i as f32, vel: u * 0.9, delay: 0.006 * i as f32, size: (w, w * 0.55), life: (0.36 - 0.024 * i as f32) * (1.0 + 0.3 * q), col: (Vec3::splat(1.55 + 0.7 * q), vec3(1.0, 0.82, 0.9) * (1.0 + 0.35 * q)), sprite: spr::TONGUE, additive: 0.06, soft: 0.08, ease: 3.0, stretch: Stretch::Anchored(u * l, 0.4, 1.0), drag: 3.0, fade: (0.0, 0.5), prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
        let st = Spawn { pos: back - f * 0.05 + d * 0.12, size: (0.95 * far, 0.5 * far), life: 0.075, col: (hex(0xFFE9C4, 2.6), hex(0xFFB070, 2.0)), sprite: spr::STAR_B, rot: self.r(0.0, TAU), additive: 0.7, soft: 0.05, fade: (0.0, 0.3), prio: Prio::High, ..Default::default() }; self.pool.add(&st); self.lights.add(back + d * 0.5, 5.5, hex(0xFF8450, 3.4), 0.2);
        // hot splinters race ahead of the fan
        for _ in 0..self.n(15.0, p) { let v = cone(&mut self.rng, d, 0.5) * self.r(5.0, 12.5); let l = self.r(0.2, 0.42); let s = Spawn { stretch: Stretch::Vel(0.05, 0.06, 0.55), drag: 3.2, prio: Prio::High, ..Self::spark_of(back + v * 0.02, v, 0.05 * far, l, hex(0xFFB45C, 5.0), -7.0) }; self.pool.add(&s) }
        // scraps come off the whole length of the figure and are swept the same way
        for _ in 0..self.n(18.0, p) { let u = self.r(0.0, 1.0); let q = p + vec3(self.r(-0.26, 0.26), 0.5 + 1.2 * u, self.r(-0.12, 0.12)) + f * 0.34; let v = d * self.r(1.6, 5.2) + self.sph() * 0.9; let z = self.r(0.05, 0.12) * far; let k = self.r(0.0, 1.0); let (a, b) = if k < 0.45 { (hex(CORAL_AIR, 1.25), hex(0x6A2C5A, 1.0)) } else if k < 0.8 { (hex(AMBER, 1.5), hex(CORAL, 1.0)) } else { (hex(0x5A2A58, 1.0), hex(0x33254A, 1.0)) };
            let s = Spawn { pos: q, vel: v, delay: 0.05 * (1.0 - u), size: (z, z * 0.55), life: self.r(0.32, 0.52), col: (a, b), sprite: *self.rng.pick(&[spr::EMBER, spr::FABRIC, spr::METAL_SHARD_A]), rot: self.r(0.0, TAU), spin: self.r(-12.0, 12.0), additive: 0.0, soft: 0.0, fade: (0.0, 0.6), drag: 3.4, accel: -3.0, swirl: 0.8, prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
    }

    fn harvest(&mut self, p: Vec3, n: Vec3, s: Surface, res: Resource, crit: bool) {
        let s2 = match s { Surface::Foliage | Surface::Wood | Surface::Metal | Surface::Brick | Surface::Rock | Surface::Glass | Surface::Concrete => s, _ => res_surface(res) }; let h = hitting(s2); let o = p + n * 0.05; let k = if crit { 1.6 } else { 1.0 };
        let wood = if s2 == Surface::Wood { 1.8 } else { 1.4 }; let big = if s2 == Surface::Wood { 1.9 } else { 1.35 }; // small chips, many of them: none longer than a hand
        for _ in 0..self.n(9.0 * k * wood, p) { let sp = *self.rng.pick(h.chips); let v = cone(&mut self.rng, n, 0.8) * self.r(2.2, 5.5) + Vec3::Y * 1.6; let (z, l, c) = (h.chip_size * self.r(0.45, 1.0) * big, self.r(0.6, 1.2), h.chip_col * self.r(0.85, 1.15)); self.chip(sp, o, v, z, l, c) }
        // a hand's breadth of dust, in several small puffs that fly apart along the surface: it must not hide the next blow, nor fly into his face
        // Thin wisps, each drawn out along its own way over the surface: round puffs hung there as separate balls of cotton. They begin a little behind the point of the hit, because a trunk is rounder than its collider
        let from = p - n * 0.07; let c = dull(h.dust);
        for _ in 0..self.n(15.0, p) { let u = self.sph(); let u = (u - n * u.dot(n)).normalize_or(Vec3::Y); let far = self.r(0.3, 1.0); let off = n * self.r(0.1, 0.5); let (z, l) = (self.r(0.10, 0.19), self.r(0.22, 0.42)); let s = Spawn { sprite: spr::WISP, drag: 5.0, accel: -0.4, fade: (0.05, 0.1), soft: 0.04, stretch: Stretch::Fixed(u * (0.10 + 0.24 * far)), ..self.puff(from + u * 0.05, u * 2.6 * far + off, (0.05, z), l, (c, c), h.dust_a * 0.85) }; self.pool.add(&s) }
        for _ in 0..self.n(h.sparks * 0.9, p) { let v = cone(&mut self.rng, n, 0.9) * self.r(3.0, 8.0); self.spark(o, v, 0.03, 0.28, hex(0xFFC46A, 7.0), -12.0) }
        if matches!(s2, Surface::Metal | Surface::Rock | Surface::Glass) { self.flash(spr::STAR_B, o, (0.36, 0.2), 0.05, hex(0xFFEFD0, 3.0), 0.8) }
        if s2 == Surface::Metal { self.clang(o + n * 0.05, if crit { 1.0 } else { 0.7 }) }
        // the painted mark is knocked off the surface: its strokes fly apart and the powder hangs for a moment
        if crit { let c = hex(CHALK, 1.0); let side = n.cross(Vec3::Y).normalize_or(Vec3::X); for i in 0..8 { let a = i as f32 * 0.785 + 0.4; let u = side * a.cos() + side.cross(n) * a.sin(); let q = Spawn { pos: o + n * 0.12 + u * 0.12, vel: u * self.r(2.6, 3.8) + n * 0.8, size: (0.1, 0.05), life: 0.26, col: if i % 2 == 0 { (c * 1.4, c * 1.2) } else { (hex(CORAL, 1.3), hex(CORAL, 1.1)) }, sprite: spr::STREAK, additive: 0.15, soft: 0.0, drag: 4.0, fade: (0.0, 0.4), stretch: Stretch::Vel(0.11, 0.1, 0.42), prio: Prio::High, ..Default::default() }; self.pool.add(&q) }
            for _ in 0..self.n(7.0, p) { let u = self.sph(); self.dust(o, (u - n * u.dot(n)) * 2.2 + n * 0.2, (0.05, 0.2), 0.28, c, 0.35) } self.lights.add(o + n * 0.3, 2.2, hex(CHALK, 1.4), 0.12) }
        if s2 == Surface::Wood && p.y > 0.0 { for _ in 0..self.n(3.0, p) { let q = p + vec3(self.r(-1.3, 1.3), self.r(2.2, 3.6), self.r(-1.3, 1.3)); let c = hex(0x7DB23E, 1.0) * self.r(0.8, 1.2); self.leaf(q, Vec3::ZERO, 0.13, 2.4, c) } }
    }
    /// `tint` gives each big piece its colour; `s` decides how it moves and what it does when it comes down.
    fn debris(&mut self, c: Vec3, half: Vec3, big: &[u32], small: &[u32], n_big: f32, n_small: f32, size: f32, tint: &dyn Fn(f32, f32) -> Vec3, push: f32, s: Surface) {
        let (g, bounce, spin, drag, share) = heft(s); let base = c.y - half.y; let near = self.dist(c) < 45.0;
        for i in 0..self.n(n_big, c) {
            let u = vec3(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)); let v = (u * half).normalize_or(Vec3::Y) * self.r(0.4, 1.0) * push * share + self.sph() * 1.3 * share + Vec3::Y * self.r(0.4, 3.2) * share; let (z, l) = (size * self.r(0.6, 1.25), self.r(1.2, 2.2)); let col = tint(self.rng.f(), self.rng.clone().range(0.84, 1.12)); let sp = *self.rng.pick(big);
            let e = Spawn { spin: self.r(-spin, spin), accel: g, drag, hit: Hit::Bounce(bounce), ..self.chip_of(sp, c + u * half * 0.92, v, z, l, col) }; self.pool.add(&e); if near && i % 2 == 0 { self.settle(e.pos, v, -g, base, z, s) }
        }
        for _ in 0..self.n(n_small, c) { let u = vec3(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)); let v = self.sph() * self.r(1.0, 4.5) * share + Vec3::Y * 2.2 * share; let (z, l) = (size * self.r(0.16, 0.42), self.r(0.6, 1.3)); let col = tint(self.rng.f(), self.rng.clone().range(0.86, 1.15)); let sp = *self.rng.pick(small); let e = Spawn { accel: g, drag, hit: Hit::Bounce(bounce), ..self.chip_of(sp, c + u * half * 0.95, v, z, l, col) }; self.pool.add(&e) }
    }
    /// Second impact: works out where and when a falling chunk lands and leaves sparks, powder or sawdust there.
    fn settle(&mut self, p: Vec3, v: Vec3, g: f32, base: f32, z: f32, s: Surface) {
        let h = (p.y - base).max(0.0); let t = (v.y + (v.y * v.y + 2.0 * g * h).max(0.0).sqrt()) / g; if !(0.08..1.6).contains(&t) { return } let q = vec3(p.x + v.x * t * 0.88, base + 0.07, p.z + v.z * t * 0.88);
        match s {
            Surface::Metal => for _ in 0..3 { let u = self.sph() * self.r(1.2, 3.6) + Vec3::Y * 1.6; let e = Spawn { delay: t, ..Self::spark_of(q, u, 0.026, 0.24, hex(0xFFC46A, 7.0), -12.0) }; self.pool.add(&e) },
            Surface::Brick | Surface::Rock | Surface::Concrete => { let u = vec3(v.x * 0.2, 0.5, v.z * 0.2); let e = Spawn { delay: t, ..self.dust_of(q, u, (z * 0.5, z * 2.2), 0.75, hitting(s).dust, 0.55) }; self.pool.add(&e) }
            Surface::Wood => { let e = Spawn { delay: t, ..self.dust_of(q, Vec3::Y * 0.4, (z * 0.3, z * 1.1), 0.45, hitting(s).dust, 0.3) }; self.pool.add(&e) }
            _ => {}
        }
    }
    /// `real`: mesh fragments fly as well, so the sprites only add the small stuff.
    /// The chalk mark goes with the thing it was drawn on.
    fn mark_gone(&mut self, p: Vec3, half: Vec3) { if let Some(q) = self.emitters.values().find_map(|e| e.is_mark_in(p, half)) { self.mark_off = Some(q) } }
    pub(crate) fn object_destroyed(&mut self, p: Vec3, half: Vec3, s: Surface, real: bool) {
        self.mark_gone(p, half);
        self.decals.remove_box(p, half); let r = half.length(); let thin = half.x.min(half.z); let tree = s == Surface::Foliage || (s == Surface::Wood && half.y > 1.9 && thin > 0.7); let h = hitting(s); let area = (half.x * half.y + half.z * half.y + half.x * half.z).max(0.05); let k = (area.sqrt() * 9.0).clamp(7.0, 40.0) / (1.0 + self.load * 0.12); self.load += 3.0;
        let size = (r * 0.2).clamp(0.12, 0.62); let plain = |_: f32, v: f32| Vec3::splat(v);
        if tree {
            let trunk = vec3(thin * 0.12, half.y * 0.55, thin * 0.12).max(Vec3::splat(0.12)); if s == Surface::Wood { self.debris(p - Vec3::Y * half.y * 0.4, trunk, &[spr::SPLINTER_B, spr::SPLINTER_A], &[spr::SPLINTER_A, spr::SPLINTER_B], 14.0, 28.0, size.clamp(0.3, 0.38), &plain, 2.4, s) }
            // what comes out of the crown is what these trees carry: leaves in their own colours, needles, or the snow that lay on them
            let crown = if self.drift.as_ref().is_some_and(|d| d.at(p.x, p.z).snow() > 0.5) { hex(0xF4F8FF, 1.05) } else { hex(0x9DB071, 1.0) }; let c = p + Vec3::Y * half.y * 0.3; let e = half * vec3(0.8, 0.6, 0.8); for _ in 0..self.n(k * 2.8, p) { let o = self.sph() * self.r(0.2, 1.0) * e; let (sp, g, big) = self.litter_of(p); let g = g * self.r(0.75, 1.15); let (z, l) = (self.r(0.12, 0.26) * big, self.r(1.4, 3.0)); let v = o.normalize_or(Vec3::Y) * self.r(0.5, 3.0); self.leaf_as(sp, c + o, v, z, l, g) }
            for _ in 0..self.n(6.0, p) { let o = self.sph() * e * 0.7; self.dust(c + o, o.normalize_or(Vec3::Y) * 1.4, (r * 0.2, r * 0.5), 0.9, crown, 0.4) }
        } else {
            let (big, small, sparks): (&[u32], &[u32], f32) = match s { Surface::Wood | Surface::Fabric => (&[spr::PLANK, spr::SPLINTER_B, spr::PLANK], &[spr::SPLINTER_A, spr::SPLINTER_B], 0.0), Surface::Brick => (&[spr::BRICK, spr::BRICK_CHIP_A], &[spr::BRICK_CHIP_A, spr::BRICK_CHIP_B], 0.0), Surface::Metal => (&[spr::SCRAP, spr::METAL_SHARD_B], &[spr::METAL_SHARD_A, spr::METAL_SHARD_B], 14.0), Surface::Glass => (&[spr::GLASS_SHARD], &[spr::GLASS_SHARD], 2.0), Surface::Snow => (&[spr::SNOW_CLUMP], &[spr::SNOW_CLUMP], 0.0), _ => (&[spr::STONE_CHIP], &[spr::STONE_CHIP], 2.0) };
            let base = if matches!(s, Surface::Rock | Surface::Metal | Surface::Glass) { Vec3::ONE } else { h.chip_col }; self.debris(p, half, if real { small } else { big }, small, if real { k * 0.15 } else { k * 0.6 }, k, if real { size * 0.6 } else { size }, &move |_, v| base * v, 2.0 + r * 0.6, s); if s == Surface::Metal { self.clang(p, (r * 1.3).min(3.0)) } for _ in 0..self.n(sparks, p) { let v = self.sph() * self.r(3.0, 9.0); self.spark(p, v, 0.035, 0.45, hex(0xFFC46A, 8.0), -12.0) }
        }
        // a wall: the dust stays low, so that one sees through the gap at once
        let wall = !tree && half.y > 0.9 && half.x.min(half.z) < 0.6;
        /* glass leaves no dust: a white cloud would hide the falling sheets */ let puffs = if s == Surface::Glass { 0.0 } else { (6.0 + k * 0.3).min(17.0) };
        for i in 0..self.n(puffs, p) { let u = self.sph() * self.r(0.2, 1.0); let low = i % 2 == 0; let q = if low { p + vec3(u.x * half.x, 0.25 - half.y, u.z * half.z) } else if wall { p + vec3(u.x * half.x * 0.95, 0.2 - half.y + 0.25 * u.y.abs(), u.z * half.z) } else { p + u * half * vec3(0.7, 0.8, 0.7) }; let v = if low { vec3(u.x, 0.1, u.z) * (2.2 + r) } else if wall { vec3(u.x, 0.15, u.z) * 1.3 } else { u * 1.1 }; let z = if wall { 0.4 } else { 1.0 }; self.dust(q, v, ((r * 0.3).clamp(0.2, 1.3) * z, (r * 0.8).clamp(0.6, 3.4) * z), if wall { 0.6 } else { 1.0 }, if tree { hex(0xB9AD8C, 1.0) } else { h.dust }, 0.5) }
            }

    /// Half extents and centre of a build piece from its grid position; walls on a -Z edge have z on the grid line.
    fn piece_box(kind: PieceKind, p: Vec3) -> (Vec3, Vec3) {
        let on = |x: f32, g: f32| { let m = (x / g).rem_euclid(1.0); m.min(1.0 - m) < 0.1 }; let base = on(p.y, GRID_H);
        match kind { PieceKind::Wall => (if base { p + Vec3::Y * 2.0 } else { p }, if on(p.z, GRID) || !on(p.x, GRID) { vec3(2.5, 2.0, 0.12) } else { vec3(0.12, 2.0, 2.5) }), PieceKind::Floor => (p, vec3(2.5, 0.12, 2.5)), _ => (if base { p + Vec3::Y * if kind == PieceKind::Ramp { 2.0 } else { 1.0 } } else { p }, vec3(2.5, if kind == PieceKind::Ramp { 2.0 } else { 1.0 }, 2.5)) }
    }
    fn placed(&mut self, kind: PieceKind, res: Resource, p: Vec3) {
        let (c, h) = Self::piece_box(kind, p); let s = hitting(res_surface(res)); let base = c.y - h.y;
        // a skirt of dust hugging the bottom edge, thrown outwards: a heave for blocks, a puff of sawdust for boards, next to nothing for plate
        let (n_dust, z, a_dust) = match res { Resource::Wood => (18.0, 0.9, 0.42), Resource::Brick => (26.0, 1.25, 0.72), Resource::Metal => (8.0, 0.8, 0.4) };
        for _ in 0..self.n(n_dust, p) { let (o, out) = self.skirt(h); let v = if h.min_element() == h.y { o.normalize_or(Vec3::X) } else { out } * self.r(1.0, 2.2) + Vec3::Y * 0.35; self.dust(vec3(c.x, base + 0.12, c.z) + o, v, (0.3, z), 0.3 + 0.24 * z, s.dust, a_dust) }
        match res {
            Resource::Wood => for _ in 0..self.n(9.0, p) { let o = vec3(self.r(-1.0, 1.0), *self.rng.pick(&[-0.5, 0.5]), self.r(-1.0, 1.0)) * h; let v = self.sph() * 2.0 + Vec3::Y * 1.8; let z = self.r(0.07, 0.17); self.chip(spr::SPLINTER_A, c + o, v, z, 0.6, Vec3::ONE * 1.15) },
            Resource::Brick => for i in 0..self.n(12.0, p) { let o = vec3(self.r(-1.0, 1.0), self.r(-0.8, 0.9), self.r(-1.0, 1.0)) * h; let v = self.sph() * 0.7; let z = self.r(0.04, 0.09); let t = piece_tint(Resource::Brick, self.rng.f(), 1.0); let e = Spawn { delay: 0.02 * (i % 6) as f32, accel: -20.0, ..self.chip_of(spr::BRICK_CHIP_B, c + o, v, z, 0.7, t) }; self.pool.add(&e) },
            Resource::Metal => { for _ in 0..self.n(12.0, p) { let (o, out) = self.skirt(h); let v = out * self.r(1.0, 3.5) + self.sph() * 1.6 + Vec3::Y * self.r(1.0, 3.2); self.spark(vec3(c.x, base + 0.08, c.z) + o, v, 0.028, 0.3, hex(0xFFC46A, 7.0), -12.0) } }
        }
        // drawn in chalk, then solid: the line reaches the top at 200 ms (docs/FEEL.md BLD-2)
        self.burst(BurstKind::BuildSparkle(h), c, 0.2); self.sweep(c, h, hex(CHALK, 1.0).lerp(hex(AQUA, 1.0), 0.45) * 1.9, 0.2);
    }
    /// Random point on the bottom outline of a piece and the direction away from it.
    fn skirt(&mut self, h: Vec3) -> (Vec3, Vec3) {
        let (a, b) = (self.r(-1.0, 1.0), if self.rng.chance(0.5) { 1.0 } else { -1.0 });
        if h.z < 0.2 { (vec3(a * h.x, 0.0, b * 0.15), Vec3::Z * b) } else if h.x < 0.2 { (vec3(b * 0.15, 0.0, a * h.z), Vec3::X * b) } else if self.rng.chance(0.5) { (vec3(a * h.x, 0.0, b * h.z), Vec3::Z * b) } else { (vec3(b * h.x, 0.0, a * h.z), Vec3::X * b) }
    }
    /// A line of light that runs up the piece while it assembles.
    fn sweep(&mut self, c: Vec3, h: Vec3, col: Vec3, life: f32) {
        let ax = if h.x >= h.z { Vec3::X * h.x } else { Vec3::Z * h.z }; let flat = h.y < 0.2; let (from, vel) = if flat { (c - Vec3::Z * h.z + Vec3::Y * 0.1, Vec3::Z * (2.0 * h.z / life)) } else { (c - Vec3::Y * h.y, Vec3::Y * (2.0 * h.y / life)) };
        for (w, k) in [(0.85, 0.4), (0.13, 1.5)] { let s = Spawn { pos: from, vel, size: (w, w), life, col: (col * k, col * k), sprite: spr::GLOW, additive: 0.8, stretch: Stretch::Fixed(ax * 2.5), fade: (0.0, 0.55), soft: 0.0, prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
    }
    fn piece_hit(&mut self, p: Vec3, res: Resource) {
        let s = hitting(res_surface(res)); let to = (self.cam.pos - p).normalize_or(Vec3::Y); let o = p + to * 0.1;
        for _ in 0..self.n(match res { Resource::Metal => 2.0, Resource::Wood => 8.0, _ => 4.0 }, p) { let sp = *self.rng.pick(s.chips); let v = cone(&mut self.rng, to, 0.9) * self.r(1.5, 4.0) + Vec3::Y; let z = s.chip_size * self.r(0.6, 1.2); let c = piece_tint(res, self.rng.f(), 1.0); self.chip(sp, o, v, z, 0.7, c) }
        match res { Resource::Metal => for _ in 0..self.n(4.0, p) { let v = cone(&mut self.rng, to, 0.9) * self.r(2.0, 6.0); self.spark(o, v, 0.024, 0.24, hex(0xFFC46A, 7.0), -13.0) }, Resource::Brick => for _ in 0..2 { self.dust(o, to * 1.2, (0.16, 0.74), 0.6, s.dust, 0.6) }, Resource::Wood => self.dust(o, to, (0.12, 0.45), 0.4, s.dust, 0.35) }
    }
    fn piece_destroyed(&mut self, _kind: PieceKind, res: Resource, p: Vec3, half: Vec3) {
        self.decals.remove_box(p, half); let half = half.max(Vec3::splat(0.12)); let k = 1.0 / (1.0 + self.load * 0.16); self.load += 1.0; let sf = res_surface(res); let dc = hitting(sf).dust; let tint = move |a: f32, v: f32| piece_tint(res, a, v); let base = p.y - half.y;
        match res {
            // boards burst off the rails, tumble end over end and clatter
            Resource::Wood => self.debris(p, half, &[spr::PLANK, spr::PLANK, spr::SPLINTER_B], &[spr::SPLINTER_A, spr::SPLINTER_B], 18.0 * k, 24.0 * k, 0.95, &tint, 3.2, sf),
            // blocks drop almost straight down and the wall becomes a cloud that rolls out along the ground
            Resource::Brick => { self.debris(p, half, &[spr::BRICK, spr::BRICK, spr::BRICK_CHIP_A], &[spr::BRICK_CHIP_A, spr::BRICK_CHIP_B], 26.0 * k, 26.0 * k, 0.52, &tint, 2.0, sf); for i in 0..self.n(16.0 * k, p) { let (o, out) = self.skirt(half); let v = out * self.r(1.6, 3.6) + Vec3::Y * 0.3; let q = Spawn { delay: 0.12 + 0.015 * (i % 12) as f32, ..self.dust_of(vec3(p.x, base + 0.3, p.z) + o, v, (0.6, 2.3), 0.95, dc, 0.6) }; self.pool.add(&q) } }
            // plates spin off flashing, the seams spark, the whole sheet rings
            Resource::Metal => { self.debris(p, half, &[spr::SCRAP, spr::SCRAP, spr::METAL_SHARD_B], &[spr::METAL_SHARD_A, spr::METAL_SHARD_B], 16.0 * k, 14.0 * k, 0.8, &tint, 3.0, sf); for _ in 0..self.n(24.0 * k, p) { let o = vec3(self.r(-1.0, 1.0), *self.rng.pick(&[-1.0, 0.0, 1.0]), self.r(-1.0, 1.0)) * half; let v = self.sph() * self.r(3.0, 9.0); self.spark(p + o, v, 0.035, 0.5, hex(0xFFC46A, 8.0), -12.0) } if k > 0.4 { self.clang(p, 3.4) } }
        }
        let (n, z, a) = match res { Resource::Wood => (9.0, 1.5, 0.38), Resource::Brick => (20.0, 2.2, 0.62), Resource::Metal => (6.0, 1.4, 0.3) };
        let tall = half.y > 0.9; let z = if tall { z * 0.36 } else { z }; // the dust of a wall stays low: whoever broke it wants to see through at once
        for _ in 0..self.n(n * k, p) { let o = vec3(self.r(-1.0, 1.0), if tall { -0.95 + 0.3 * self.rng.f().powi(2) } else { self.r(-1.0, 0.8) }, self.r(-1.0, 1.0)) * half; let v = self.sph() * vec3(1.6, 0.6, 1.6) - Vec3::Y * 0.4; let life = self.r(0.55, 0.9); self.dust(p + o, v, (z * 0.35, z), life, dc, a) }
        if k > 0.5 && res != Resource::Metal { self.burst(BurstKind::DustFall(half, dc), p, if res == Resource::Brick { 0.5 } else { 0.25 }) }
    }
    /// A build piece has just dropped to its next worn look (`stage` 1 or 2, see `BuildWorld::wear_stage`): what came off falls down. Centre and half extents as in `PieceDestroyed`.
    /// Far below a break in size, a little more at the second stage.
    pub fn piece_worn(&mut self, res: Resource, pos: Vec3, half: Vec3, stage: u8, cam: &Camera) {
        if !(ok(pos) && ok(half)) || stage == 0 { return } self.cam = *cam; self.view = View::new(cam); if self.dist(pos) > 90.0 { return }
        let half = half.abs().max(Vec3::splat(0.12)); let k = if stage > 1 { 1.4 } else { 1.0 } / (1.0 + self.load * 0.16); self.load += 0.3; let sf = res_surface(res); let dc = hitting(sf).dust; let tint = move |a: f32, v: f32| piece_tint(res, a, v);
        let (big, small, n, m, z): (&[u32], &[u32], f32, f32, f32) = match res { Resource::Wood => (&[spr::PLANK, spr::SPLINTER_B], &[spr::SPLINTER_A, spr::SPLINTER_B], 3.0, 7.0, 0.6), Resource::Brick => (&[spr::BRICK, spr::BRICK_CHIP_A], &[spr::BRICK_CHIP_A, spr::BRICK_CHIP_B], 4.0, 8.0, 0.4), Resource::Metal => (&[spr::METAL_SHARD_B], &[spr::METAL_SHARD_A, spr::METAL_SHARD_B], 2.0, 5.0, 0.42) };
        self.debris(pos, half * 0.8, big, small, n * k, m * k, z, &tint, 1.5, sf);
        for _ in 0..self.n(if res == Resource::Brick { 5.0 } else { 2.5 } * k, pos) { let o = vec3(self.r(-0.8, 0.8), self.r(-0.7, 0.7), self.r(-0.8, 0.8)) * half; let v = self.sph() * 0.6 - Vec3::Y * 0.3; self.dust(pos + o, v, (0.25, 0.85), 0.6, dc, 0.34) }
        if res == Resource::Metal { for _ in 0..self.n(6.0 * k, pos) { let o = vec3(self.r(-0.8, 0.8), self.r(-0.8, 0.8), self.r(-0.8, 0.8)) * half; let v = self.sph() * self.r(2.0, 5.0); self.spark(pos + o, v, 0.028, 0.35, hex(0xFFC46A, 7.0), -12.0) } }
    }
    fn edit_confirm(&mut self, p: Vec3) {
        let kind = self.parts.iter().rev().find(|q| q.0.distance_squared(p) < 0.01).map_or(PieceKind::Wall, |q| q.1); let (c, h) = Self::piece_box(kind, p); let h = if self.dist(p) > 40.0 { h * 0.8 } else { h }; self.sweep(c, h, hex(AQUA, 1.0).lerp(hex(CHALK, 1.0), 0.5) * 1.9, 0.17); if h.y > 1.0 { self.sweep(c, h, hex(AMBER, 2.0), 0.24) }
        for _ in 0..self.n(30.0, p) { let u = self.r(-1.0, 1.0); let q = c + vec3(self.r(-1.0, 1.0) * h.x, u * h.y, self.r(-1.0, 1.0) * h.z); let z = self.r(0.2, 0.5); let s = Spawn { pos: q, vel: Vec3::Y * 0.7, delay: (u * 0.5 + 0.5) * 0.14, size: (z, z * 0.3), life: 0.38, col: (hex(CHALK, 1.8), hex(AMBER, 2.2)), sprite: spr::SPARKLE, rot: self.r(-0.3, 0.3), additive: 0.5, fade: (0.15, 0.4), soft: 0.0, ..Default::default() }; self.pool.add(&s) }
    }

    fn footstep(&mut self, p: Vec3, s: Surface, loud: f32, actor: ActorId) {
        let d = self.dist(p); if d > 45.0 { return } if let Some(y) = self.surface_at(actor) { return self.splash(vec3(p.x, y, p.z), 0.22 + 0.2 * (y - p.y).clamp(0.0, 0.9)) } if s == Surface::Water { return self.splash(p, 0.38) }
        let hard = matches!(s, Surface::Concrete | Surface::Metal | Surface::Wood | Surface::Brick | Surface::Rock | Surface::Glass); let loud = loud.clamp(0.0, 1.0); let c = ground_dust(s); let loose = matches!(s, Surface::Sand | Surface::Snow | Surface::Dirt); let (left, f, off) = self.amb.foot(actor, p, self.time);
        // ten of these a second: a wisp at most, nothing when creeping; only the push-off step (MOV-1) is meant to be noticed
        let k = loud * if loose { 1.0 } else if hard { 0.35 } else { 0.6 } * if off { 2.0 } else { 1.0 };
        for _ in 0..self.n(2.4 * k, p) { let v = vec3(self.r(-0.4, 0.4), self.r(0.2, 0.6), self.r(-0.4, 0.4)) - f * 0.7; self.dust(p + Vec3::Y * 0.05, v, (0.08, 0.2 + 0.14 * k), 0.38, c, 0.3 * k.min(1.2)) }
        if s == Surface::Grass && loud > 0.6 && self.rng.chance(if off { 1.0 } else { 0.4 }) { let v = vec3(self.r(-0.8, 0.8), self.r(1.0, 1.8), self.r(-0.8, 0.8)); self.chip(spr::GRASS_BIT, p + Vec3::Y * 0.06, v, 0.07, 0.5, hex(0x9CC34E, 1.0)) }
        // wet soles: dark prints that dry, clear on hard ground, faint where the ground itself takes the mark
        let wet = self.wetness(actor); if wet > 0.08 && d < 28.0 { let side = if left { -0.13 } else { 0.13 }; let r = vec3(-f.z, 0.0, f.x).normalize_or(Vec3::X); let a = if hard { 0.6 } else { 0.3 } * wet.sqrt(); self.decals.add(p + r * side, Vec3::Y, 0.36, (-f.x).atan2(-f.z), spr::FOOTPRINT, vec4(0.12, 0.13, 0.15, a), 5.0 + 6.0 * wet) }
        if matches!(s, Surface::Sand | Surface::Snow | Surface::Dirt) && d < 28.0 { let side = if left { -0.13 } else { 0.13 }; let y = (-f.x).atan2(-f.z); let r = vec3(-f.z, 0.0, f.x).normalize_or(Vec3::X); let (c, a) = if s == Surface::Snow { (vec3(3.2, 4.0, 5.6), 0.55) } else { (vec3(1.6, 1.25, 0.9), 0.5) }; self.decals.add(p + r * side, Vec3::Y, 0.36, y, spr::FOOTPRINT, c.extend(a), 14.0) }
    }
    /// The canopy catching or dropping the air: thin strips that slide off its edge, above and beside the person, never in front of the back.
    /// The jerk of the opening glider: one burst of torn mist at the shoulders, gone after 0.3 s. It flies along with him, or he would fall out of it at once.
    pub(crate) fn gust_open(&mut self, p: Vec3, vel: Vec3) {
        let a0 = self.r(0.0, TAU); for i in 0..10 { let a = a0 + (i as f32 + self.r(-0.3, 0.3)) * TAU / 10.0; let u = vec3(a.cos(), self.r(0.15, 0.6), a.sin()).normalize(); let z = self.r(0.1, 0.2); let life = self.r(0.18, 0.3);
            let long = self.r(0.4, 0.85); /* he brakes hard under the wing; air that kept his speed would fall away below his feet */ let v = vel * 0.4 + u * self.r(3.0, 5.5); let s = Spawn { sprite: spr::WISP, /* a veil stretched to a strip has straight edges and looks like rolled paper */ drag: 0.8, fade: (0.0, 0.25), stretch: Stretch::Fixed(u * long), ..self.puff(p + Vec3::Y * 2.3 + u * 0.7, v, (z, z * 2.6), life, (Vec3::ONE, Vec3::ONE), 0.45) }; self.pool.add(&s) }
    }
    /// The same under a wing with a frame, `tips` = its two ends: the air it has just caught spills out below it along its whole width, down and to both sides. Nothing of it starts at the man.
    pub(crate) fn gust_under(&mut self, tips: [Vec3; 2], vel: Vec3) {
        let mid = (tips[0] + tips[1]) * 0.5; let half = (tips[1] - tips[0]) * 0.5; let wide = half.normalize_or(Vec3::X);
        for i in 0..18 { let t = ((i as f32 + self.r(0.2, 0.8)) / 18.0 * 2.0 - 1.0) * 0.92; let u = (wide * (t * 1.1 + self.r(-0.15, 0.15)) - Vec3::Y * self.r(0.5, 0.9)).normalize_or(Vec3::NEG_Y); let z = self.r(0.14, 0.28); let life = self.r(0.18, 0.3); let long = self.r(0.4, 0.85);
            let v = vel * 0.95 + u * self.r(2.0, 3.6); let s = Spawn { sprite: spr::WISP, drag: 0.0, fade: (0.0, 0.25), stretch: Stretch::Fixed(u * long), ..self.puff(mid + half * t + u * 0.25, v, (z, z * 2.6), life, (Vec3::splat(1.1), Vec3::splat(1.1)), 0.7) }; self.pool.add(&s) }
    }
    fn land(&mut self, p: Vec3, speed: f32, s: Surface) {
        if s == Surface::Water { return self.splash(p, (speed * 0.12).clamp(0.5, 1.8)) } let k = ((speed - 6.0) / 16.0).clamp(0.05, 1.0); let turf = matches!(s, Surface::Grass | Surface::Foliage);
        // the colour of the ground itself: turf throws up the dry earth under it, never a grey steam. Lighter than earth is, or it reads as a stain on the lawn
        let c = if turf { hex(0xBFA878, 1.05) } else { ground_dust(s) }; let c = if turf { c } else { c.lerp(dull(c), 0.6) };
        // by fall height at 24 m/s2: reach 0.5 m below 2 m, 1 m from 6 m, 1.3 m from 10 m (docs/FEEL.md MOV-6 to MOV-9).
        // It starts under the soles and is kicked out in four or five uneven tongues with clear gaps between them, not as a ring. Many small puffs strung along each tongue: a few large ones melt into a ball
        let r = 0.35 + 0.95 * k; let m = 4 + self.rng.below(2) as usize; let a0 = self.r(0.0, TAU); let mut tongue = [(0.0f32, 0.0f32); 5]; for (i, t) in tongue.iter_mut().enumerate() { *t = (a0 + (i as f32 + self.r(-0.2, 0.2)) * TAU / m as f32, self.r(0.7, 1.2)) }
        for i in 0..self.n(6.0 + 30.0 * k, p) { let (ta, q) = tongue[i % m]; let a = ta + self.r(-0.2, 0.2); let d = vec3(a.cos(), 0.0, a.sin()); let u = ((i / m) as f32 + self.r(0.2, 0.8)) * m as f32 / (6.0 + 30.0 * k); let v = d * (0.6 + 4.6 * u) * q * r + Vec3::Y * self.r(0.2, 0.75) * (1.2 - u); let z = self.r(0.8, 1.2) * (1.2 - 0.6 * u); let life = (0.36 + 0.44 * k) * self.r(0.75, 1.2); let (y, big, dense) = if turf { (0.22, 1.25, 0.14) } else { (0.06, 1.0, 0.0) };
            let o = self.dust_of(p + d * (0.12 + 0.3 * u * q) + Vec3::Y * y, v, (0.1 * big, (0.2 + 0.26 * k) * z * big), life, c, 0.26 + 0.3 * k + dense); let o = Spawn { col: (c * 0.9, c), soft: if turf { 0.1 } else { o.soft }, ..o }; self.pool.add(&o) }
        if k > 0.3 { let h = hitting(s); if turf {
                // torn blades, mostly straw and pale undersides, because green on green is not seen; and crumbs of the earth they stood in
                for i in 0..self.n(8.0 + 14.0 * k, p) { let (ta, q) = tongue[i % m]; let a = ta + self.r(-0.5, 0.5); let v = vec3(a.cos(), 0.0, a.sin()) * self.r(0.8, 2.8) * q + Vec3::Y * self.r(1.7, 2.6 + 1.8 * k); let c = hex(*self.rng.pick(&[0xDCD08A, 0xC9D86A, 0x6E9A30, 0xE6DCA6, 0xB9C24E]), 1.0); let z = self.r(0.09, 0.17); self.chip(spr::GRASS_BIT, p + Vec3::Y * 0.3, v, z, 0.85, c) }
                for i in 0..self.n(3.0 + 7.0 * k, p) { let (ta, q) = tongue[i % m]; let a = ta + self.r(-0.35, 0.35); let v = vec3(a.cos(), 0.0, a.sin()) * self.r(1.2, 3.2) * q + Vec3::Y * self.r(1.2, 2.4 + k); let z = self.r(0.04, 0.09); self.chip(spr::STONE_CHIP, p + Vec3::Y * 0.2, v, z, 0.75, hex(0x7A5B3A, 1.0)) }
            } else if !h.chips.is_empty() { for _ in 0..self.n(4.0 + 7.0 * k, p) { let sp = *self.rng.pick(h.chips); let v = cone(&mut self.rng, Vec3::Y, 0.9) * self.r(1.4, 2.0 + 2.2 * k); self.chip(sp, p + Vec3::Y * 0.05, v, h.chip_size * 0.8, 0.7, h.chip_col) } } }
    }
    pub(crate) fn ground_ring(&mut self, p: Vec3, r: f32, c: Vec3, a: f32) { let rot = self.r(0.0, TAU); self.decals.anim(p, Vec3::Y, (r * 0.4, r * 2.0), rot, spr::DUST_RING, dull(c).extend(a), 0.5) }

    fn explosion(&mut self, p: Vec3, r: f32) {
        let r = r.clamp(1.0, 9.0); let s = r * 0.42; let c = p + Vec3::Y * s * 0.35;
        // close up the white of the first moment must not take the whole picture: the player and the edge of the screen stay readable
        let w = (self.dist(c) / (s * 5.5)).clamp(0.45, 1.0); self.flash(spr::GLOW_CORE, c, (s * 3.4 * w, s * 4.6 * w), 0.06, hex(0xFFF0CC, 11.0) * w, 1.0); self.flash(spr::STAR_C, c, (s * 5.0 * w, s * 6.4 * w), 0.06, hex(0xFFD08A, 9.0) * w, 1.0);
        self.flash(spr::GLOW, c, (r * 2.6, r * 2.0), 0.4, hex(0xFF8A3A, 1.6), 0.7); self.lights.add(c + Vec3::Y * 0.6, r * 4.2, hex(0xFFA050, 16.0), 0.5); self.decals.anim(p, Vec3::Y, (r * 0.5, r * 2.9), 0.0, spr::RING, vec4(1.6, 1.5, 1.3, 0.55), 0.3);
        self.decals.add(p, Vec3::Y, r * 1.15, self.rng.clone().range(0.0, TAU), spr::SCORCH, vec4(1.0, 1.0, 1.0, 0.92), 30.0);
        for i in 0..self.n(17.0, p).max(8) { let u = (self.sph() + Vec3::Y * 0.35).normalize_or(Vec3::Y); let life = self.r(0.32, 0.62); let z = s * self.r(0.75, 1.3); let v = u * self.r(1.2, 3.4) * s; let q = Spawn { pos: c + u * s * 0.35, vel: v, delay: 0.012 * (i % 4) as f32, size: (z * 0.55, z * 1.25), life, col: (hex(0xFFE9C0, 3.6), hex(0xC04A22, 0.8)), sprite: if i % 2 == 0 { spr::FIRE_A } else { spr::FIRE_B }, rot: self.r(0.0, 6.28), spin: self.r(-1.6, 1.6), ease: 3.0, additive: 0.25, soft: 0.5, fade: (0.0, 0.5), drag: 3.2, accel: 2.0, prio: Prio::High, ..Default::default() }; self.pool.add(&q) }
        for i in 0..self.n(15.0, p).max(5) { let u = (self.sph() + Vec3::Y * 0.5).normalize_or(Vec3::Y); let life = self.r(1.3, 2.5); let z = s * self.r(0.85, 1.35); let dark = self.r(0.0, 1.0); let a = hex(0x4A4448, 1.0).lerp(hex(0x7B7478, 1.0), dark); let v = u * self.r(1.0, 3.0) * s; let q = Spawn { delay: 0.1 + 0.012 * i as f32, accel: 1.3, drag: 2.1, fade: (0.14, 0.3), prio: Prio::High, ..self.puff(c + u * s * 0.55, v, (z * 0.7, z * 1.9), life, (a, a.lerp(Vec3::splat(0.62), 0.6)), 0.82) }; self.pool.add(&q) }
        for i in 0..self.n(20.0, p) { let a = i as f32 * 2.4; let d = vec3(a.cos(), 0.07, a.sin()); let v = d * self.r(4.5, 8.5) * s; self.dust(p + d * s * 0.5 + Vec3::Y * 0.2, v, (s * 0.4, s * 1.15), 1.1, hex(0xC7B08A, 1.0), 0.55) }
        for _ in 0..self.n(30.0, p) { let v = (self.sph() + Vec3::Y * 0.6) * self.r(5.0, 14.0) * s.sqrt(); let l = self.r(0.4, 1.1); self.spark(c, v, 0.1, l, hex(0xFFA54A, 9.0), -11.0) }
        for _ in 0..self.n(12.0, p) { let v = (self.sph() + Vec3::Y * 0.9) * self.r(3.0, 8.0); let k = hex(0x6B5A48, 1.0); self.chip(spr::STONE_CHIP, p + Vec3::Y * 0.2, v, self.rng.clone().range(0.1, 0.24), 1.5, k) }
        self.burst(BurstKind::SmokeColumn(s), p, 0.9); self.burst(BurstKind::Embers(s), c, 1.3);
    }
    /// The pin pops off, and a wisp of air stands an arm's length ahead, never at the face.
    fn throw(&mut self, p: Vec3, v: Vec3) {
        if self.thrown.len() >= 32 { self.thrown.remove(0); } self.thrown.push((p, v, self.time, self.time)); let dir = v.normalize_or(Vec3::Y);
        for _ in 0..self.n(2.0, p) { let u = dir * self.r(0.8, 2.0) + self.sph() * 0.3; self.dust(p + dir * 1.2, u, (0.08, 0.26), 0.3, hex(0xE4E0D6, 1.0), 0.3) } if self.n(1.0, p) > 0 { let u = Vec3::Y * 1.8 - dir * 0.6 + self.sph() * 0.5; self.spark(p, u, 0.022, 0.22, hex(AMBER, 5.0), -9.0) }
    }
    /// A trail belongs to a thrown grenade if it continues one in place and direction (any direction right after a bounce, stored as zero velocity). Speed alone cannot tell: a grenade thrown on the run is as fast as a slow rocket.
    /// A grenade that has come to rest says no more, and in high grass nobody sees it: its fuse smokes until it goes off, above the tips of the blades, with a glint that beats faster and faster.
    pub(crate) fn step_fuses(&mut self, dt: f32) {
        let now = self.time; if self.thrown.is_empty() || dt <= 0.0 { return } self.thrown.retain(|g| now - g.3 < FUSE && now >= g.2);
        for i in 0..self.thrown.len() { let (p, _, last, born) = self.thrown[i]; let d = self.dist(p); if now - last < 0.05 || d > 70.0 { continue } let age = math::saturate((now - born) / FUSE); let big = (d / 11.0).clamp(1.0, 2.6);
            let turn = now * 9.0 + p.x * 3.0; let lean = vec3(turn.sin(), 0.0, turn.cos()) * 0.1; let l = self.r(0.55, 0.85); let v = Vec3::Y * self.r(1.0, 1.6) + lean + self.wind * 0.15; let c = hex(0xF2EEE6, 1.05); if self.rng.chance((dt * 38.0).min(1.0)) { let q = Spawn { sprite: spr::WISP, drag: 0.7, accel: 0.4, swirl: 0.4, fade: (0.08, 0.3), stretch: Stretch::Fixed(Vec3::Y * 0.3 * big + lean), ..self.puff(p + Vec3::Y * 0.12, v, (0.07 * big, 0.26 * big), l, (c, c), 0.6) }; self.pool.add(&q) }
            if self.rng.chance((dt * 22.0).min(1.0)) { let v = Vec3::Y * self.r(1.2, 2.6) + self.sph() * 0.9; let l = self.r(0.18, 0.34); self.spark(p + Vec3::Y * 0.1, v, 0.022 * big, l, hex(0xFFB45A, 7.0), -5.0) }
            if d < 40.0 { /* the grass round it lights up with every beat */ let b = (std::f32::consts::TAU * (3.0 * age + 5.0 * age * age) * FUSE * 0.5).sin().max(0.0); self.held.push(PointLight { pos: p + Vec3::Y * 0.45, radius: 2.8, color: hex(CORAL, 5.5) * b * b }) }
            let beat = (std::f32::consts::TAU * (3.0 * age + 5.0 * age * age) * FUSE * 0.5).sin().max(0.0); let k = 0.35 + 0.65 * beat; self.draw(p + Vec3::Y * 0.3, 0.3 * big * k, spr::GLOW_CORE, hex(CORAL, 6.0), 0.9 * k, 1.0, Vec3::ZERO, 0.0); self.draw(p + Vec3::Y * 0.3, 1.2 * big, spr::GLOW, hex(CORAL, 1.1), 0.45 * k, 1.0, Vec3::ZERO, 0.0) }
    }
    /// Seconds since it was thrown, if this trail belongs to a grenade.
    fn is_grenade(&mut self, p: Vec3, v: Vec3) -> Option<f32> {
        let now = self.time; self.thrown.retain(|g| now - g.3 < FUSE && now >= g.2); let Some(g) = self.thrown.iter_mut().find(|g| now - g.2 < 0.5 && (g.0 - p).length() < 1.6 && (g.1 == Vec3::ZERO || (g.1 - v).length() < 4.0)) else { return None }; *g = (p, v, now, g.3); Some(now - g.3)
    }
    /// A heal broken off: what had gathered loses its colour and drops. No ring, no light: nothing was gained.
    fn heal_lost(&mut self, p: Vec3, shield: bool) {
        let c = if shield { hex(CYAN, 1.0) } else { hex(LEAF, 1.0) }; let grey = Vec3::splat(c.dot(vec3(0.3, 0.6, 0.1)) * 0.8);
        for i in 0..self.n(6.0, p) { let a = i as f32 * 2.4; let o = vec3(a.cos(), 0.0, a.sin()) * self.r(0.35, 0.55); let z = self.r(0.09, 0.16); let life = self.r(0.4, 0.6); let s = Spawn { pos: p + o + Vec3::Y * self.r(0.6, 1.3), vel: o * 0.8, size: (z, z * 0.5), life, col: (c, grey), alpha: 0.8, sprite: if shield { spr::SHIELD_SHARD_B } else { spr::STAKE }, rot: self.r(-0.3, 0.3), spin: self.r(-3.0, 3.0), accel: -5.0, drag: 0.6, fade: (0.05, 0.4), soft: 0.05, ..Default::default() }; self.pool.add(&s) }
    }
    /// A charge out of the six-shot launcher bounces and smoulders like a grenade. By its speed alone it would be taken for a rocket.
    pub(crate) fn lob(&mut self, p: Vec3) { if self.thrown.len() >= 32 { self.thrown.remove(0); } self.thrown.push((p, Vec3::ZERO, self.time, self.time - (FUSE - DRUM_FUSE))) }
    /// Smoke that stood in the barrels climbs out of the open breech: two threads side by side, one for each barrel.
    pub(crate) fn breech_smoke(&mut self, p: Vec3, dir: Vec3) {
        if self.dist(p) > 30.0 { return } let side = dir.cross(Vec3::Y).normalize_or(Vec3::X); let c = hex(0xDCD8D0, 1.0);
        for i in 0..8 { let s = if i % 2 == 0 { 0.02 } else { -0.02 }; let z = self.r(0.035, 0.05); let v = Vec3::Y * self.r(0.45, 0.8) - dir * self.r(0.1, 0.35) + side * s * 4.0; let l = self.r(0.55, 0.85);
            let q = Spawn { delay: 0.07 * (i / 2) as f32, sprite: spr::WISP, drag: 1.4, accel: 0.4, swirl: 0.3, fade: (0.1, 0.3), stretch: Stretch::Fixed(Vec3::Y * 0.12), ..self.puff(p + side * s, v, (z, z * 3.6), l, (c, c), 0.5) }; self.pool.add(&q) }
    }
    /// Called every tick per projectile. Rockets and sniper rounds are told apart by speed.
    fn trail(&mut self, p: Vec3, v: Vec3) {
        let sp = v.length(); if sp < 0.5 { return } let flying = self.is_grenade(p, v); let grenade = flying.is_some(); /* it leaves at the shoulder: no trail until it is well clear of the thrower's face */ let clear = flying.map_or(1.0, |t| smoothstep(1.4, 3.0, t * sp)); let dir = v / sp; let step = v / 60.0; let d = self.dist(p); if d > 350.0 { return }
        if sp > 120.0 && !grenade { let c = hex(0xF2F4F6, 1.0); let l = step.length() * 1.5; let s = Spawn { pos: p - step * 0.5, size: (0.12, 0.42), life: 0.7, col: (c, c), alpha: 0.6, sprite: spr::GLOW, stretch: Stretch::Fixed(dir * l * 1.4), lit: 0.6, fade: (0.0, 0.1), ..Default::default() }; self.pool.add(&s); let len = step.length() * 1.6; self.draw(p, 0.13, spr::STREAK, hex(0xFFE9C8, 6.0), 1.0, 1.0, dir * len, 0.0) }
        else if sp > 26.0 && !grenade {
            let back = p - dir * 0.45; self.lights.add(back, 5.0, hex(0xFFA050, 5.0), 0.05); let q = Spawn { pos: back - dir * 0.22, vel: v, size: (0.5, 0.3), life: 0.034, col: (hex(0xFFC070, 8.0), hex(0xFFC070, 8.0)), sprite: spr::JET, additive: 1.0, stretch: Stretch::Fixed(-dir * self.rng.clone().range(1.1, 1.6)), prio: Prio::High, ..Default::default() }; self.pool.add(&q); let g = Spawn { pos: back, size: (0.9, 0.7), sprite: spr::GLOW, stretch: Stretch::None, col: (hex(0xFF9A4A, 2.4), hex(0xFF9A4A, 2.4)), ..q }; self.pool.add(&g);
            let steps = if d < 80.0 { 2 } else { 1 }; for i in 0..steps { let o = back - step * (i as f32 / steps as f32); let u = self.sph() * 0.35 - dir * 1.5; let c = hex(0xEDEAE4, 1.0); let l = self.r(0.8, 1.3); let hot = hex(0xFFB070, 1.6); let s = Spawn { col: (hot, c), ..self.puff(o, u, (0.3, 1.25), l, (c, c), 0.7) }; self.pool.add(&s) }
            if self.rng.chance(0.6) { let u = self.sph() * 1.6 - dir * 4.0; self.spark(back, u, 0.03, 0.3, hex(0xFFA54A, 7.0), -5.0) }
        } else if clear > 0.0 { let c = hex(0xD8D4CC, 1.0); let s = Spawn { pos: p, size: (0.16, 0.36), life: 0.45, col: (c, c), alpha: 0.75 * clear, sprite: spr::GLOW, stretch: Stretch::Fixed(dir * (step.length() * 1.7).max(0.1)), lit: 1.0, fade: (0.0, 0.0), ..Default::default() }; self.pool.add(&s); if self.rng.chance(0.25) { self.spark(p, self.wind * 0.2, 0.03, 0.2, hex(CORAL, 6.0), -2.0) } }
    }

    /// A dropped thing meets the ground: weight shows in the dust and in what it presses down. Called for the fall and again for the small bounce after it, which is slower and so draws less.
    fn item_landed(&mut self, item: ItemKind, p: Vec3, n: Vec3, speed: f32, s: Surface) {
        let d = self.dist(p); let k = smoothstep(0.6, 5.0, speed) * if item.is_gun() { 1.0 } else if item.is_ammo_or_res() { 0.5 } else { 0.7 }; if d > 60.0 || k < 0.04 { return }
        if s == Surface::Water { return self.splash(p, 0.2 + 0.3 * k) } let hard = matches!(s, Surface::Metal | Surface::Rock | Surface::Brick); let col = ground_dust(s); let side = n.any_orthonormal_vector(); let fwd = n.cross(side);
        for i in 0..self.n(3.0 + 8.0 * k, p) { let a = i as f32 * 2.4 + self.r(-0.3, 0.3); let u = side * a.cos() + fwd * a.sin(); let v = u * self.r(0.7, 1.9) * (0.5 + k) + n * self.r(0.15, 0.5); let l = self.r(0.3, 0.55); self.dust(p + u * 0.14 + n * if s == Surface::Grass { 0.16 } else { 0.06 }, v, (0.09, 0.26 + 0.3 * k), l, col, if hard { 0.26 } else { 0.46 }) }
        // turf gives way under it and springs back; on earth, sand and snow a dent stays for a while
        match s {
            Surface::Grass | Surface::Foliage => { for _ in 0..self.n(5.0 * k, p) { let v = cone(&mut self.rng, n, 0.8) * self.r(0.9, 2.3); self.chip(spr::GRASS_BIT, p + n * 0.1, v, 0.075, 0.6, hex(0x9CC34E, 1.0)) } let rot = self.r(0.0, TAU); self.decals.add(p + n * 0.01, n, 0.75, rot, spr::GLOW, vec4(0.10, 0.13, 0.03, 0.34 * k), 6.0) }
            Surface::Dirt | Surface::Sand | Surface::Snow => { let rot = self.r(0.0, TAU); let c = if s == Surface::Snow { vec4(0.42, 0.5, 0.66, 0.4 * k) } else { vec4(0.16, 0.11, 0.07, 0.36 * k) }; self.decals.add(p + n * 0.01, n, 0.6, rot, spr::GLOW, c, 9.0) }
            _ => if hard && item.is_gun() && k > 0.35 { for _ in 0..self.n(3.0, p) { let v = cone(&mut self.rng, n, 0.7) * self.r(1.2, 2.8); self.spark(p, v, 0.018, 0.2, hex(0xFFC46A, 5.0), -8.0) } },
        }
    }
    fn pickup(&mut self, p: Vec3, r: Rarity, item: ItemKind) {
        let [a, b, c] = r.color(); let k = if item.is_ammo_or_res() { 0.7 } else { 1.0 }; let col = hex((a as u32) << 16 | (b as u32) << 8 | c as u32, 1.0).lerp(Vec3::ONE, 0.12); let p = p + Vec3::Y * 0.15;
        self.flash(spr::RING, p, (0.15, 1.0 * k), 0.22, col * 3.0, 0.8); self.flash(spr::SPARKLE, p, (0.9 * k, 0.3), 0.2, col.lerp(Vec3::ONE, 0.5) * 4.0, 1.0);
        for _ in 0..self.n(9.0 * k, p) { let v = cone(&mut self.rng, Vec3::Y, 0.8) * self.r(1.0, 2.8); let z = self.r(0.05, 0.12); let s = Spawn { pos: p, vel: v, size: (z, 0.02), life: 0.5, col: (col * 5.0, col * 3.0), sprite: spr::SPARKLE, additive: 1.0, soft: 0.0, drag: 3.0, accel: 1.2, spin: 2.0, ..Default::default() }; self.pool.add(&s) }
    }
    fn chest(&mut self, p: Vec3) {
        let c = p + Vec3::Y * 0.55; let gold = hex(AMBER, 1.0); self.flash(spr::GLOW, c, (0.9, 1.5), 0.26, gold * 1.3, 0.7); let rt = self.cam.rot * Vec3::X; let seam = Spawn { pos: c, size: (0.16, 0.05), life: 0.34, col: (hex(0xFFE3A8, 4.0), gold * 1.8), sprite: spr::GLOW, additive: 0.9, soft: 0.0, stretch: Stretch::Fixed(rt * 1.7), fade: (0.0, 0.2), prio: Prio::High, ..Default::default() }; self.pool.add(&seam); self.lights.add(c + Vec3::Y * 0.4, 6.5, gold * 6.0, 0.7);
        for i in 0..self.n(16.0, p) { let o = self.r(-0.6, 0.6); let z = self.r(0.05, 0.13); let e = Spawn { pos: c + rt * o + Vec3::Y * 0.05, vel: Vec3::Y * self.r(0.7, 1.9), delay: 0.02 * (i % 12) as f32, size: (z, z * 0.4), life: self.rng.clone().range(1.0, 1.7), col: (hex(0xFFE3A8, 4.0), gold * 3.0), sprite: if i % 3 == 0 { spr::SPARKLE } else { spr::EMBER }, additive: 0.9, soft: 0.0, drag: 0.7, swirl: 0.25, fade: (0.05, 0.5), prio: Prio::High, ..Default::default() }; self.pool.add(&e) }
        for _ in 0..self.n(24.0, p) { let v = cone(&mut self.rng, Vec3::Y, 0.45) * self.r(2.0, 5.6); let (z, l) = (self.r(0.05, 0.14), self.r(0.6, 1.3)); let s = Spawn { pos: c, vel: v, size: (z, z * 0.3), life: l, col: (hex(0xFFE3A8, 7.0), hex(0xFF9A3A, 5.0)), sprite: if self.rng.chance(0.55) { spr::SPARKLE } else { spr::EMBER }, spin: self.r(-3.0, 3.0), additive: 1.0, soft: 0.0, drag: 1.5, accel: -4.0, swirl: 0.6, hit: Hit::Bounce(0.4), prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
        for _ in 0..self.n(6.0, p) { let v = self.sph() * vec3(1.6, 0.4, 1.6); self.dust(p + Vec3::Y * 0.15, v, (0.25, 0.9), 0.7, hex(0xD9CDB2, 1.0), 0.4) }
    }
    fn healed(&mut self, p: Vec3, shield: bool) {
        let c = if shield { hex(CYAN, 3.6) } else { hex(LEAF, 1.7) }; let m = p + Vec3::Y * 0.9; self.decals.anim(p, Vec3::Y, (0.6, 2.6), 0.0, spr::RING, (c * 0.6).extend(0.9), 0.5); self.lights.add(m, 3.5, c, 0.4); let pl = Spawn { pos: p - Vec3::Y * 0.12, size: (1.3, 1.5), life: 0.6, col: (c * 0.6, c * 0.6), alpha: 0.6, sprite: spr::PILLAR, additive: 0.8, ease: 3.0, stretch: Stretch::Anchored(Vec3::Y * 2.3, 0.3, 1.0), fade: (0.1, 0.3), ..Default::default() }; self.pool.add(&pl);
        for i in 0..self.n(18.0, p) { let a = i as f32 * 2.4; let o = vec3(a.cos(), 0.0, a.sin()) * self.r(0.35, 0.6); let z = self.r(0.12, 0.26); let s = Spawn { pos: p + o + Vec3::Y * self.r(0.1, 0.9), vel: Vec3::Y * self.r(1.0, 2.2) + o.cross(Vec3::Y) * 1.6, delay: self.r(0.0, 0.22), size: (z, z * 0.5), life: 0.8, col: (c, c), sprite: if shield { if i % 2 == 0 { spr::SHIELD_SHARD_A } else { spr::SPARKLE } } else if i % 3 == 0 { spr::SPARKLE } else { spr::STAKE }, rot: if shield { 0.0 } else { self.r(-0.12, 0.12) }, additive: if shield { 0.9 } else { 0.15 }, fade: (0.12, 0.5), drag: 1.0, soft: 0.05, ..Default::default() }; self.pool.add(&s) }
    }

    pub(crate) fn step_bursts(&mut self, dt: f32) {
        let mut bs = std::mem::take(&mut self.bursts);
        bs.retain_mut(|b| {
            b.age += dt; let t = b.age / b.life; if t >= 1.0 { return false }
            let rate = match b.kind { BurstKind::SmokeColumn(_) => 20.0, BurstKind::Embers(s) => 22.0 * s, BurstKind::BuildSparkle(..) => 110.0, BurstKind::DustFall(..) => 26.0, BurstKind::Rainbow => { self.rainbow(b.pos, t); return true } }; b.acc += rate * dt; let p = b.pos;
            while b.acc >= 1.0 { b.acc -= 1.0; match b.kind {
                BurstKind::Rainbow => {}
                BurstKind::SmokeColumn(s) => if s > 0.0 { let o = self.sph() * s * 0.35; let g = self.r(0.0, 1.0); let a = hex(0x565055, 1.0).lerp(hex(0x8A8387, 1.0), g); let q = Spawn { accel: 2.2, drag: 1.2, wind: 0.8, fade: (0.15, 0.3), ..self.puff(p + o + Vec3::Y * s * 0.3, Vec3::Y * self.rng.clone().range(1.4, 3.0) + o, (s * 0.55, s * 1.6), 1.9, (a, a.lerp(Vec3::splat(0.66), 0.6)), 0.6 * (1.0 - t)) }; self.pool.add(&q) } else { let o = self.sph() * 0.8; let c = hex(AMBER, 1.0).lerp(Vec3::ONE, 0.3); let q = self.puff(p + o, o, (1.0, 3.0), 1.6, (c, c), 0.6); self.pool.add(&q) },
                BurstKind::Embers(s) => { let o = self.sph() * s * 0.9; let v = vec3(o.x, self.r(1.2, 3.6), o.z); let z = self.r(0.08, 0.2); let q = Spawn { pos: p + o, vel: v, size: (z, z * 0.3), life: self.rng.clone().range(0.7, 1.7), col: (hex(0xFFB055, 8.0), hex(0xE0451E, 4.0)), sprite: spr::EMBER, additive: 1.0, swirl: 1.8, drag: 0.9, accel: 0.9, wind: 0.8, soft: 0.0, ..Default::default() }; self.pool.add(&q) }
                BurstKind::BuildSparkle(h) => { let e = -1.0 + 2.0 * t; let o = vec3(self.r(-1.0, 1.0), e + self.r(-0.12, 0.12), self.r(-1.0, 1.0)); let o = if h.y < 0.2 { vec3(o.x, 1.0, o.z) } else { o }; let c = if self.rng.chance(0.45) { hex(AQUA, 2.0) } else { hex(CHALK, 1.7) }; let z = self.r(0.12, 0.34); let q = Spawn { pos: p + o * h, vel: Vec3::Y * 0.5, size: (z, z * 0.3), life: 0.32, col: (c, c), sprite: spr::SPARKLE, additive: 1.0, soft: 0.0, fade: (0.15, 0.4), ..Default::default() }; if self.dist(p) < 90.0 { self.pool.add(&q) } }
                BurstKind::DustFall(h, c) => { let tall = h.y > 0.9; let o = vec3(self.r(-1.0, 1.0), if tall { self.r(-0.95, -0.7) } else { self.r(-1.0, 0.4) }, self.r(-1.0, 1.0)) * h; let (d, z, l) = if tall { (0.0, 0.6, 0.6) } else { (1.4, 1.0, 0.9) }; self.dust(p + o - Vec3::Y * t * d, Vec3::Y * if tall { 0.1 } else { -1.2 }, (0.4 * z, 1.5 * z), l, c, 0.4 * (1.0 - t)) }
            } }
            true
        });
        bs.append(&mut self.bursts); self.bursts = bs;
    }
}

#[cfg(test)]
mod every_gun {
    use super::*;
    #[test] fn finished_guns_have_their_own_muzzle_flash() { for d in pal_core::items::ITEMS.iter().filter(|d| d.class == ItemClass::Gun) { let k = lent(d.kind); assert!(k == ItemKind::Minigun || muzzle(k).star > 0.0 && muzzle(k).life > 0.0, "{:?} has no muzzle flash", d.kind); assert!(k == d.kind, "{:?} still borrows its flash", d.kind) } }
}
