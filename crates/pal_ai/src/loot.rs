//! How much things are worth to a bot, which weapon fits which distance.
use pal_core::{math::*, *};
use pal_sim::*;
use ItemKind::*;

/// Worth of a single stack on its own; an item that is not finished yet is worth nothing to a bot.
pub fn item_value(s: &Stack) -> f32 { let d = s.item.def(); if d.ready { d.worth(s.rarity, s.count) } else { 0.0 } }
/// 0 close, 1 mid, 2 long, 3 explosive, 4 shield, 5 health and the rest, 6 escape
fn class(k: ItemKind) -> usize { match k.def().bot.role { BotRole::Close => 0, BotRole::Mid => 1, BotRole::Long => 2, BotRole::Blast => 3, BotRole::Shield => 4, BotRole::Escape => 6, BotRole::Health | BotRole::None => 5 } }
/// Worth of a whole set: a second item of the same role counts for much less, so bots end up with varied loadouts.
pub fn loadout_value(slots: &[Option<Stack>; 5]) -> f32 {
    let mut v: [(usize, f32); 5] = [(9, 0.0); 5]; for (o, s) in v.iter_mut().zip(slots) { if let Some(s) = s { *o = (class(s.item), item_value(s)) } }
    v.sort_by(|a, b| b.1.total_cmp(&a.1)); let mut n = [0u8; 10]; let mut t = 0.0;
    for (c, x) in v { let k = match (c, n[c]) { (_, 0) => 1.0, (1, 1) => 0.5, (4 | 5, 1) => 0.45, _ => 0.12 }; n[c] += 1; t += x * k }
    t
}
/// Gain from taking a stack and the slot (1..=5) it should replace, or 0 when there is room.
pub fn gain(a: &Actor, s: &Stack) -> (f32, u8) {
    let base = loadout_value(&a.slots); let mut t = a.slots;
    if stack_max(s.item) > 1 { if let Some(q) = t.iter_mut().flatten().find(|q| q.item == s.item && q.rarity == s.rarity) { let room = stack_max(s.item).saturating_sub(q.count); if room > 0 { q.count += s.count.min(room); return (loadout_value(&t) - base, 0) } } }
    if let Some(k) = t.iter().position(|q| q.is_none()) { t[k] = Some(*s); return (loadout_value(&t) - base, 0) }
    let mut best = (0.0, 0u8);
    for k in 0..5 { let old = t[k]; t[k] = Some(*s); let g = loadout_value(&t) - base; if g > best.0 { best = (g, k as u8 + 1) } t[k] = old }
    best
}
/// 0 (nothing) .. 1 (two good guns and healing)
pub fn readiness(a: &Actor) -> f32 {
    let armed = a.slots.iter().flatten().filter(|s| has_ammo(a, s)).map(item_value).fold(0.0, f32::max);
    saturate(armed / 70.0) * 0.55 + saturate(loadout_value(&a.slots) / 260.0) * 0.45
}
/// Distance this actor can fight from with something other than a shotgun (0 = only shotguns or nothing); sniper rifles do not count, they need room.
pub fn reach(a: &Actor) -> f32 { a.slots.iter().flatten().filter(|s| s.item.is_gun() && !s.item.is_shotgun() && has_ammo(a, s)).map(|s| s.item.def().bot.range).filter(|r| *r < 60.0).fold(0.0, f32::max) }
/// How much somebody with this bag likes a fight at distance `d` that he may also let go: 1.7 where one of his guns is at its best.
pub fn suits(a: &Actor, d: f32) -> f32 {
    let far = a.slots.iter().flatten().any(|s| s.item.def().bot.role == BotRole::Long && has_ammo(a, s));
    if d < 12.0 { 0.8 } else if d < 45.0 && reach(a) >= 20.0 || d >= 35.0 && far { 1.7 } else if d < 20.0 { 1.15 } else { 0.7 }
}
/// A finished gun with something to shoot.
pub fn has_ammo(a: &Actor, s: &Stack) -> bool { s.item.def().ready && gun(s.item, s.rarity).is_some_and(|g| s.mag > 0 || a.ammo[g.ammo] > 0) }
pub fn armed(a: &Actor) -> bool { a.slots.iter().flatten().any(|s| has_ammo(a, s)) }

/// Expected damage per second of a gun against a body at distance `d` for a shooter whose hand is off by `err` radians.
pub fn dps(g: &GunStats, item: ItemKind, d: f32, err: f32) -> f32 {
    let ads = if d > 14.0 { 0.9 } else { 0.0 }; let cone = g.spread(g.bloom_max * 0.35, ads, 2.0, false, false);
    let size = (0.30 / d.max(1.0)).atan(); let p = saturate(size / (cone * cone * if g.pellets > 1 { 0.6 } else { 0.35 } + err * err).sqrt()).powi(2).min(1.0);
    match item {
        Sniper | HeavySniper => { let miss = saturate(size * 2.2 / err.max(1e-3)).min(0.85); g.damage * g.rate * miss * if d < 25.0 { 0.35 } else { 1.0 } }
        Launcher => if d < 8.0 { 2.0 } else { g.damage * g.rate * 0.5 * remap(d, 25.0, 80.0, 1.0, 0.15) },
        k if crate::heavy::explosive(k) => if d < crate::heavy::from(k) { 0.0 } else { g.damage * g.rate * 0.5 * remap(d, 25.0, 80.0, 1.0, 0.15) },
        _ => { let burst = g.damage * g.pellets as f32 * g.falloff_mul(d) * p; burst * g.rate + if g.pellets > 1 && d < 9.0 { burst * 0.9 } else { 0.0 } }
    }
}
/// Best slot (1..=5) for a distance and its expected dps. `skip` excludes one slot (just fired pump).
pub fn best_gun(a: &Actor, d: f32, err: f32, skip: u8) -> Option<(u8, f32)> { best_gun_for(a, d, err, 0.0, skip, |_| 1.0) }
/// The same for somebody in a fight: `track` is how far the aim trails a moving target (radians), which costs a gun that has to stay on it most of its
/// bullets but a shotgun, fired when the sight is on, almost nothing. `taste` is what this bot believes about each slot (0..5), 1 = the truth, below 0 = he may not fire it.
pub fn best_gun_for(a: &Actor, d: f32, err: f32, track: f32, skip: u8, taste: impl Fn(usize) -> f32) -> Option<(u8, f32)> {
    let mut best: Option<(u8, f32)> = None;
    for (i, s) in a.slots.iter().enumerate() { let k = i as u8 + 1; let Some(s) = s else { continue }; if k == skip || !has_ammo(a, s) || taste(i) < 0.0 { continue } let Some(g) = gun(s.item, s.rarity) else { continue };
        let e = if g.pellets > 1 { err } else { (err * err + track * track).sqrt() };
        let mut v = dps(&g, s.item, d, e) * taste(i) * if s.mag == 0 { 0.35 } else { 1.0 }; if k == a.selected { v *= 1.2 } if best.map_or(true, |b| v > b.1) { best = Some((k, v)) } }
    best
}
/// Healing to use now, best first for the situation: (slot, seconds).
pub fn best_heal(a: &Actor, quick: bool) -> Option<(u8, f32)> {
    let mut best: Option<(u8, f32, f32)> = None;
    for (i, s) in a.slots.iter().enumerate() { let Some(s) = s else { continue }; let Some(c) = consumable(s.item) else { continue };
        let cur = if c.shield { a.shield } else { a.health }; let got = (c.cap - cur).min(c.amount); if got < 1.0 || (s.item == Medkit && a.health > 65.0) { continue }
        let v = got / (c.time + if quick { 0.5 } else { 2.5 }) * if !c.shield && a.health < 45.0 { 1.8 } else { 1.0 }; if best.map_or(true, |b| v > b.2) { best = Some((i as u8 + 1, c.time, v)) } }
    best.map(|b| (b.0, b.1))
}
/// Pieces the actor can still pay for.
pub fn mats(a: &Actor) -> u32 { a.res.iter().map(|r| r / 10).sum::<u32>() }

#[cfg(test)]
mod t {
    use super::*;
    fn g(k: ItemKind, r: Rarity) -> Option<Stack> { Some(Stack::new(k, r, 1)) }
    #[test] fn weapon_by_distance() {
        let d = |k, dist| dps(&gun(k, Rarity::Common).unwrap(), k, dist, 0.008);
        assert!(d(PumpShotgun, 4.0) > d(AssaultRifle, 4.0) && d(AssaultRifle, 35.0) > d(PumpShotgun, 35.0) * 3.0 && d(AssaultRifle, 45.0) > d(Smg, 45.0) && d(Sniper, 130.0) > d(AssaultRifle, 130.0));
    }
    #[test] fn only_finished_items_count() {
        for k in ItemKind::ALL { let d = k.def(); let v = item_value(&Stack::new(k, d.rarity.0, 1)); assert!(if d.ready { v == d.worth(d.rarity.0, 1) } else { v == 0.0 }, "{k:?} is worth {v}") }
    }
    #[test] fn varied_loadouts() {
        let two = loadout_value(&[g(AssaultRifle, Rarity::Rare), g(AssaultRifle, Rarity::Common), None, None, None]); let mix = loadout_value(&[g(AssaultRifle, Rarity::Rare), g(TacShotgun, Rarity::Common), None, None, None]); assert!(mix > two + 10.0);
    }
}
