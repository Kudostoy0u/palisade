//! The sandbox over the line: its records (what they mean is said in `pal_sandbox`, file online.rs) and everything that happens there once.
use crate::{event::Reach, fields::*};
use glam::*;
use pal_core::{sandbox::{Food, SandboxEvent as S}, *};
use pal_sandbox::Told;

impl Fields for Told {
    fn visit(&mut self, c: &mut Cx) {
        c.u8(&mut self.bits, 8);
        for n in &mut self.num { c.raw(n) }
    }
}

const P: Vec3 = Vec3::ZERO;
const F: Food = Food::ALL[0];
/// As in event.rs: the place in this list is the number on the wire. Append only.
pub(crate) static EVENTS: [GameEvent; 46] = {
    use GameEvent::Sandbox as E;
    [
        E(S::EatStart { actor: 0, food: F, pos: P }), E(S::EatEnd { actor: 0, food: F, amount: 0.0, shield: false, pos: P }), E(S::EatStop { actor: 0, food: F, pos: P }),
        E(S::FuelHit { tank: 0, by: None, pos: P, nrm: P }), E(S::FuelAlarm { tank: 0, pos: P, secs: 0.0 }), E(S::FuelBlast { tank: 0, by: None, pos: P, radius: 0.0, drum: false }), E(S::FireOut { pos: P }),
        E(S::RefuelStart { vehicle: 0, pos: P }), E(S::RefuelStop { vehicle: 0, pos: P }),
        E(S::PoolEnter { actor: 0, pos: P }), E(S::PoolLeave { actor: 0, pos: P }), E(S::PoolPulse { actor: 0, pos: P, amount: 0.0 }), E(S::PoolFull { actor: 0, pos: P }),
        E(S::CellBurst { by: None, pos: P, radius: 0.0, amount: 0.0 }),
        E(S::LineAttach { actor: 0, line: 0, pos: P }), E(S::LineRelease { actor: 0, line: 0, pos: P, vel: P }), E(S::LineBlocked { actor: 0, line: 0, pos: P }), E(S::LineSnap { line: 0, pos: P }),
        E(S::CastOut { actor: 0, pos: P, vel: P }), E(S::LureDown { actor: 0, pos: P, water: false }), E(S::LureBack { actor: 0, pos: P }),
        E(S::FishNibble { actor: 0, pos: P }), E(S::FishBite { actor: 0, pos: P }), E(S::FishHook { actor: 0, pos: P }), E(S::FishPull { actor: 0, pos: P }),
        E(S::FishLost { actor: 0, pos: P, snapped: false }), E(S::FishLanded { actor: 0, item: ItemKind::Pickaxe, pos: P }),
        E(S::RodTaken { actor: 0, pos: P }), E(S::FishEffect { actor: 0, item: ItemKind::Pickaxe, secs: 0.0 }),
        E(S::RoofBreak { pos: P, half: P, rot: Quat::IDENTITY, secs: 0.0 }), E(S::RoofDown { pos: P, half: P, rot: Quat::IDENTITY }),
        E(S::Dig { actor: 0, pos: P, left: 0 }), E(S::CastWind { actor: 0, pos: P }), E(S::CacheOpen { actor: 0, pos: P }), E(S::ChartFound { actor: 0, pos: P }),
        E(S::HookShot { actor: 0, pos: P, vel: P }), E(S::HookBite { actor: 0, pos: P, nrm: P }), E(S::HookMiss { actor: 0, pos: P }), E(S::HookOff { actor: 0, pos: P, vel: P }),
        E(S::Launched { actor: 0, pos: P, vel: P, pad: false }), E(S::PadPlaced { actor: 0, pos: P }), E(S::PadBroken { pos: P }),
        E(S::Blowhole { pos: P, jet: false, secs: 0.0 }), E(S::FireLit { actor: 0, pos: P }), E(S::FireDown { pos: P }),
        E(S::SquallSeen { actor: 0, pos: P }),
    ]
};

fn secs(c: &mut Cx, v: &mut f32) { c.q(v, 0.0, 63.75, 8) }
fn metres(c: &mut Cx, v: &mut f32) { c.q(v, 0.0, 40.0, 10) }
/// Further than `Cx::vel`: a hook flies 130 m/s.
fn speed(c: &mut Cx, v: &mut Vec3) { for k in 0..3 { c.q(&mut v[k], -160.0, 160.0, 14) } }
fn slab(c: &mut Cx, half: &mut Vec3, rot: &mut Quat) {
    for k in 0..3 { c.q(&mut half[k], 0.0, 32.0, 10) }
    let mut v = Vec4::from(*rot);
    for k in 0..4 { c.q(&mut v[k], -1.0, 1.0, 14) }
    if matches!(c, Cx::Get(..)) { *rot = if v.length_squared() > 0.1 { Quat::from_vec4(v).normalize() } else { Quat::IDENTITY } }
}

pub(crate) fn event(e: &mut S, c: &mut Cx) {
    match e {
        S::EatStart { actor, food, pos } | S::EatStop { actor, food, pos } => { c.actor(actor); c.e(food, &Food::ALL, 4); c.pos(pos) }
        S::EatEnd { actor, food, amount, shield, pos } => { c.actor(actor); c.e(food, &Food::ALL, 4); c.q(amount, 0.0, 255.0, 12); c.b(shield); c.pos(pos) }
        S::FuelHit { tank, by, pos, nrm } => { c.u(tank, 16); c.someone(by); c.pos(pos); c.dir(nrm) }
        S::FuelAlarm { tank, pos, secs: s } => { c.u(tank, 16); c.pos(pos); secs(c, s) }
        S::FuelBlast { tank, by, pos, radius, drum } => { c.u(tank, 16); c.someone(by); c.pos(pos); metres(c, radius); c.b(drum) }
        S::RefuelStart { vehicle, pos } | S::RefuelStop { vehicle, pos } => { c.u(vehicle, 16); c.pos(pos) }
        S::CellBurst { by, pos, radius, amount } => { c.someone(by); c.pos(pos); metres(c, radius); c.q(amount, 0.0, 255.0, 12) }
        S::PoolPulse { actor, pos, amount } => { c.actor(actor); c.pos(pos); c.q(amount, 0.0, 255.0, 12) }
        S::LineAttach { actor, line, pos } | S::LineBlocked { actor, line, pos } => { c.actor(actor); c.u(line, 16); c.pos(pos) }
        S::LineRelease { actor, line, pos, vel } => { c.actor(actor); c.u(line, 16); c.pos(pos); speed(c, vel) }
        S::LineSnap { line, pos } => { c.u(line, 16); c.pos(pos) }
        S::CastOut { actor, pos, vel } | S::HookShot { actor, pos, vel } | S::HookOff { actor, pos, vel } => { c.actor(actor); c.pos(pos); speed(c, vel) }
        S::HookBite { actor, pos, nrm } => { c.actor(actor); c.pos(pos); c.dir(nrm) }
        S::Launched { actor, pos, vel, pad } => { c.actor(actor); c.pos(pos); speed(c, vel); c.b(pad) }
        S::LureDown { actor, pos, water: flag } | S::FishLost { actor, pos, snapped: flag } => { c.actor(actor); c.pos(pos); c.b(flag) }
        S::FishLanded { actor, item: i, pos } => { c.actor(actor); crate::state::item(c, i); c.pos(pos) }
        S::FishEffect { actor, item: i, secs: s } => { c.actor(actor); crate::state::item(c, i); secs(c, s) }
        S::RoofBreak { pos, half, rot, secs: s } => { c.pos(pos); slab(c, half, rot); secs(c, s) }
        S::RoofDown { pos, half, rot } => { c.pos(pos); slab(c, half, rot) }
        S::Dig { actor, pos, left } => { c.actor(actor); c.pos(pos); c.u8(left, 4) }
        S::Blowhole { pos, jet, secs: s } => { c.pos(pos); c.b(jet); secs(c, s) }
        S::FireOut { pos } | S::PadBroken { pos } | S::FireDown { pos } => c.pos(pos),
        S::PoolEnter { actor, pos } | S::PoolLeave { actor, pos } | S::PoolFull { actor, pos } | S::LureBack { actor, pos } | S::FishNibble { actor, pos } | S::FishBite { actor, pos } | S::FishHook { actor, pos }
        | S::FishPull { actor, pos } | S::RodTaken { actor, pos } | S::CastWind { actor, pos } | S::CacheOpen { actor, pos } | S::ChartFound { actor, pos } | S::HookMiss { actor, pos } | S::PadPlaced { actor, pos }
        | S::FireLit { actor, pos } | S::SquallSeen { actor, pos } => { c.actor(actor); c.pos(pos) }
    }
}

/// Who hears or sees it. The chart shows its finder alone where the next cache lies, the Squall Table its reader alone the circle after the next.
pub(crate) fn reach(e: &S) -> Reach {
    match *e {
        S::ChartFound { actor, .. } | S::SquallSeen { actor, .. } | S::FishEffect { actor, .. } | S::PoolFull { actor, .. } => Reach::Pair(None, actor),
        S::FuelBlast { pos, .. } => Reach::Near(pos, 700.0),
        S::RoofBreak { pos, .. } | S::RoofDown { pos, .. } | S::Blowhole { pos, .. } | S::FuelAlarm { pos, .. } | S::Launched { pos, .. } => Reach::Near(pos, 250.0),
        S::CellBurst { pos, .. } | S::LineSnap { pos, .. } | S::HookShot { pos, .. } | S::HookBite { pos, .. } | S::HookMiss { pos, .. } | S::HookOff { pos, .. } => Reach::Near(pos, 150.0),
        S::EatStart { pos, .. } | S::EatEnd { pos, .. } | S::EatStop { pos, .. } | S::FuelHit { pos, .. } | S::FireOut { pos } | S::RefuelStart { pos, .. } | S::RefuelStop { pos, .. } | S::PoolEnter { pos, .. }
        | S::PoolLeave { pos, .. } | S::PoolPulse { pos, .. } | S::LineAttach { pos, .. } | S::LineRelease { pos, .. } | S::LineBlocked { pos, .. } | S::CastOut { pos, .. } | S::LureDown { pos, .. }
        | S::LureBack { pos, .. } | S::FishNibble { pos, .. } | S::FishBite { pos, .. } | S::FishHook { pos, .. } | S::FishPull { pos, .. } | S::FishLost { pos, .. } | S::FishLanded { pos, .. }
        | S::RodTaken { pos, .. } | S::Dig { pos, .. } | S::CastWind { pos, .. } | S::CacheOpen { pos, .. } | S::PadPlaced { pos, .. } | S::PadBroken { pos } | S::FireLit { pos, .. } | S::FireDown { pos } => Reach::Near(pos, 90.0),
    }
}

/// Whose own machine has shown it already: rides, hooks and throws of one's own body run ahead (`Sandbox::foresee`).
pub(crate) fn foreseen_by(e: &S) -> Option<ActorId> {
    match *e {
        S::HookShot { actor, .. } | S::HookBite { actor, .. } | S::HookMiss { actor, .. } | S::HookOff { actor, .. } | S::LineAttach { actor, .. } | S::LineRelease { actor, .. } | S::LineBlocked { actor, .. }
        | S::Launched { actor, .. } => Some(actor),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everything_that_happens_goes_over_the_line() {
        for e in &EVENTS {
            let bits = crate::event::write(e).expect("sent");
            let mut w = crate::bits::Writer::new();
            w.append(&bits);
            let bytes = w.finish();
            let back = crate::event::read(&mut crate::bits::Reader::new(&bytes), 0).expect("read");
            assert!(matches!((e, &back), (GameEvent::Sandbox(a), GameEvent::Sandbox(b)) if std::mem::discriminant(a) == std::mem::discriminant(b)), "{e:?} came back as {back:?}");
        }
    }
}
