//! Guns only strong bots may have. On Easy and Normal a bot leaves them on the ground and does not count them as
//! weapons, so that nobody carries a gun he never fires. What counts is the level the match was started with, not
//! how good the single bot turned out.
use crate::bot::Bot;
use pal_core::{phys::PhysWorld, BotRole, ItemKind, Vec3};

/// The guns only bots on Hard and Expert take and fire.
pub const HEAVY: &[ItemKind] = &[ItemKind::HeavySniper];
/// From this level on (`AiConfig::skill`; Normal is 0.5, Hard 0.75) a bot may use them.
const HARD: f32 = 0.7;
/// Nobody fires an explosive round when it would go off nearer than this (metres).
const ROCKET_FROM: f32 = 6.5;
const CHARGE_FROM: f32 = 8.0;

/// May a bot of this level take and fire `item`?
pub fn may_use(level: f32, item: ItemKind) -> bool {
    level >= HARD || !HEAVY.contains(&item)
}

/// A rifle that is fired shot by shot through a scope with lines.
pub(crate) fn scoped(item: ItemKind) -> bool {
    matches!(item, ItemKind::Sniper | ItemKind::HeavySniper)
}

/// A gun whose rounds explode: it is aimed at the feet and hurts the shooter as well up close.
pub(crate) fn explosive(item: ItemKind) -> bool {
    item.is_gun() && item.def().bot.role == BotRole::Blast
}

/// The nearest a bot fires `item` at (metres).
pub(crate) fn from(item: ItemKind) -> f32 {
    match item {
        ItemKind::Launcher => ROCKET_FROM,
        k if explosive(k) => CHARGE_FROM,
        _ => 0.0,
    }
}

/// Is the way along the look free far enough that the round does not go off at the shooter's own feet?
pub(crate) fn clear_of_me(phys: &PhysWorld, eye: Vec3, dir: Vec3, item: ItemKind) -> bool {
    let near = from(item);
    near <= 0.0 || phys.raycast(eye, dir, near, |_| false).is_none()
}

impl Bot {
    /// May this bot take and fire `item`?
    pub(crate) fn may_use(&self, item: ItemKind) -> bool {
        may_use(self.level, item)
    }
}

#[cfg(test)]
mod t {
    use super::*;
    use crate::loot::dps;
    use pal_core::Rarity;
    use pal_sim::gun;

    #[test]
    fn heavy_guns_are_for_hard_and_expert() {
        for k in ItemKind::ALL {
            let heavy = HEAVY.contains(&k);
            assert_eq!([0.2, 0.5, 0.75, 1.0].map(|level| may_use(level, k)), [!heavy, !heavy, true, true], "{k:?}");
        }
    }

    #[test]
    fn a_heavy_rifle_is_judged_like_a_sniper_rifle() {
        for k in HEAVY.iter().copied().filter(|k| scoped(*k)) {
            let Some(g) = gun(k, Rarity::Epic) else { panic!("{k:?} has no numbers") };
            let at = |d: f32| dps(&g, k, d, 0.008);
            assert!(at(20.0) < at(30.0) * 0.5, "{k:?}: {} at 20 m, {} at 30 m", at(20.0), at(30.0));
        }
    }

    #[test]
    fn nobody_blows_himself_up() {
        for k in ItemKind::ALL.into_iter().filter(|k| explosive(*k)) {
            assert!(from(k) >= if k == ItemKind::Launcher { 6.5 } else { 8.0 }, "{k:?} from {} m", from(k));
            let Some(g) = gun(k, Rarity::Epic) else { panic!("{k:?} has no numbers") };
            assert!(dps(&g, k, from(k) - 0.5, 0.008) <= 2.0, "{k:?} is chosen too close");
        }
    }
}
