//! Where a bonded locker may stand: exactly one place in every region, so that a match can never hold two in the same one.
//! A match picks three of these places (`pal_sim`, by its own seed); an ordinary locker stands in the others.
use super::*;

/// The salvage rig is a region of its own (docs/REGIONS.md), although it lies inside the area of the plains.
const RIG: (Vec2, f32) = (Vec2::new(-880.0, 615.0), 120.0);
/// Region of a bonded locker.
pub fn region(p: Vec2) -> &'static str { if p.distance(RIG.0) < RIG.1 { "rig" } else { region_of(p) } }
/// Runs once all loot has settled. A place that a designer has marked with `LootKind::Bonded` stays, the first one in its region; further ones become ordinary lockers.
/// In a region without a mark, the locker that stands loneliest becomes the place: it should be worth a walk, not one more thing in the richest street.
pub fn choose(loot: &mut [LootSpot]) {
    let xz = |l: &LootSpot| vec2(l.pos.x, l.pos.z); let mut done: Vec<&str> = vec![];
    for l in loot.iter_mut().filter(|l| l.kind == LootKind::Bonded) { let r = region(xz(l)); if done.contains(&r) { l.kind = LootKind::Chest } else { done.push(r) } }
    // the lockers of the painted rocks stay ordinary: everybody learns those eight places, a bonded one has to be found
    let rock = |l: &LootSpot| super::landmarks::ROCKS.iter().any(|r| r.at.distance(xz(l)) < 8.0);
    let mut best: Vec<(&str, usize, usize)> = vec![];
    for (i, l) in loot.iter().enumerate().filter(|(_, l)| l.kind == LootKind::Chest && !rock(l)) {
        let r = region(xz(l)); if done.contains(&r) { continue } let n = loot.iter().filter(|o| o.pos.distance_squared(l.pos) < 45.0 * 45.0).count();
        match best.iter_mut().find(|b| b.0 == r) { Some(b) => if n < b.1 { *b = (r, n, i) }, None => best.push((r, n, i)) }
    }
    for b in best { loot[b.2].kind = LootKind::Bonded }
}
