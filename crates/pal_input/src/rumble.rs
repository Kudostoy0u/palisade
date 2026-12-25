//! Which events shake the controller, and how much. Numbers follow the weight order in docs/FEEL.md: often = faint, rare = strong.
use glam::Vec3;
use pal_core::{ActorId, GameEvent, ItemKind, VehicleEvent};
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rumble { /// slow heavy motor, 0..1
    pub low: f32, /// fast light motor, 0..1
    pub high: f32, pub secs: f32 }
const fn r(low: f32, high: f32, secs: f32) -> Option<Rumble> { Some(Rumble { low, high, secs }) }
/// Answer to one event for the player `me` standing at `pos`. Other players' shots never shake anything.
pub fn rumble_for(e: &GameEvent, me: ActorId, pos: Vec3) -> Option<Rumble> {
    use GameEvent as G; use ItemKind as I;
    match *e {
        G::Shot { actor, item, .. } if actor == me => match item { I::Smg => r(0.0, 0.16, 0.035), I::BullpupRifle => r(0.06, 0.24, 0.040), I::CompactSmg => r(0.00, 0.16, 0.030), I::BurstRifle => r(0.06, 0.24, 0.040), I::HeavyShotgun => r(0.58, 0.48, 0.120), I::CombatShotgun => r(0.30, 0.36, 0.070), I::Minigun => r(0.14, 0.22, 0.045), I::HeavyPistol => r(0.22, 0.36, 0.070), I::Revolver | I::AssaultRifle => r(0.06, 0.24, 0.045), I::Pistol => r(0.06, 0.28, 0.05), I::TacShotgun => r(0.35, 0.40, 0.08), I::PumpShotgun => r(0.65, 0.50, 0.13), I::HeavySniper | I::Sniper => r(0.70, 0.45, 0.15), I::Launcher => r(0.70, 0.30, 0.16), _ => None },
        G::Damage { target, amount, .. } if target == me => { let k = (amount / 80.0).clamp(0.0, 1.0); r(0.20 + 0.45 * k, 0.25 + 0.25 * k, 0.08 + 0.10 * k) } G::ShieldBreak { actor, .. } if actor == me => r(0.45, 0.75, 0.18),
        G::Eliminated { actor, .. } if actor == me => r(0.8, 0.4, 0.40), G::Eliminated { by: Some(b), .. } if b == me => r(0.15, 0.45, 0.10),
        G::Explosion { pos: p, radius } => { let k = 1.0 - (p.distance(pos) / (radius.max(0.5) * 6.0)).clamp(0.0, 1.0); if k > 0.05 { r(0.9 * k, 0.45 * k, 0.12 + 0.28 * k) } else { None } }
        G::HarvestHit { actor, crit, .. } if actor == me => if crit { r(0.12, 0.42, 0.06) } else { r(0.10, 0.20, 0.045) }, G::PiecePlaced { actor, .. } if actor == me => r(0.0, 0.14, 0.03),
        G::Land { actor, speed, .. } if actor == me && speed > 9.0 => { let k = ((speed - 9.0) / 14.0).clamp(0.0, 1.0); r(0.2 + 0.5 * k, 0.1 + 0.15 * k, 0.07 + 0.10 * k) } G::GliderOpen { actor, .. } if actor == me => r(0.35, 0.30, 0.16),
        G::DryFire { actor } if actor == me => r(0.0, 0.10, 0.025), G::Vehicle(VehicleEvent::Impact { pos: p, speed, .. }) if p.distance(pos) < 4.0 => { let k = (speed / 18.0).clamp(0.0, 1.0); r(0.25 + 0.6 * k, 0.2 + 0.3 * k, 0.08 + 0.17 * k) }
        _ => None,
    }
}
/// Keeps a faint answer from cutting off a strong one that still runs.
#[derive(Default)]
pub struct Mixer { now: Rumble, left: f32 }
impl Mixer {
    /// The rumble to start on the device, or None to let the current one run on. `strength` is the player's setting.
    pub fn offer(&mut self, r: Rumble, strength: f32) -> Option<Rumble> {
        let k = if strength.is_finite() { strength.clamp(0.0, 1.0) } else { 0.0 }; let c = |v: f32| if v.is_finite() { (v * k).clamp(0.0, 1.0) } else { 0.0 }; let s = Rumble { low: c(r.low), high: c(r.high), secs: if r.secs.is_finite() { r.secs.clamp(0.0, 1.0) } else { 0.0 } };
        if s.low + s.high < 0.01 || s.secs <= 0.0 { return None } if self.left > 0.0 && s.low + s.high < (self.now.low + self.now.high) * 0.8 { return None } self.now = s; self.left = s.secs; Some(s)
    }
    pub fn update(&mut self, dt: f32) { self.left = (self.left - dt.max(0.0)).max(0.0) }
}
#[cfg(test)]
mod t { use super::*;
    #[test] fn own_events_only() { let s = |actor| GameEvent::Shot { actor, item: ItemKind::PumpShotgun, muzzle: Vec3::ZERO, dir: Vec3::X }; assert!(rumble_for(&s(1), 1, Vec3::ZERO).is_some() && rumble_for(&s(2), 1, Vec3::ZERO).is_none()); let b = |d| rumble_for(&GameEvent::Explosion { pos: Vec3::X * d, radius: 4.0 }, 1, Vec3::ZERO); assert!(b(2.0).unwrap().low > b(12.0).unwrap().low && b(40.0).is_none()) }
    #[test] fn strength_and_priority() { let mut m = Mixer::default(); let big = Rumble { low: 0.8, high: 0.4, secs: 0.2 }; let small = Rumble { low: 0.0, high: 0.2, secs: 0.05 }; assert_eq!(m.offer(big, 0.0), None); assert_eq!(m.offer(big, 0.5), Some(Rumble { low: 0.4, high: 0.2, secs: 0.2 })); assert_eq!(m.offer(small, 1.0), None); m.update(0.25); assert!(m.offer(small, 1.0).is_some()); assert_eq!(m.offer(Rumble { low: f32::NAN, high: 0.0, secs: 1.0 }, 1.0), None) }
}
