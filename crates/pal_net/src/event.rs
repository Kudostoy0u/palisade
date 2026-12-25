//! Things that happen once: sounds, flashes, numbers. The same list of fields serves writing and reading.
use crate::{bits::*, fields::*, state::*};
use glam::*;
use pal_core::*;

const SURF: [Surface; 15] = { use Surface::*; [Grass, Dirt, Sand, Rock, Snow, Wood, Brick, Metal, Concrete, Glass, Foliage, Fabric, Water, Flesh, Shield] };
const STORES: [StoreKind; 4] = [StoreKind::Fridge, StoreKind::Till, StoreKind::ToolBag, StoreKind::CoolBox];
const BOXES: [Container; 4] = [Container::Locker, Container::AmmoCase, Container::SupplyCrate, Container::Bonded];
use pal_core::living::{LivingEvent as L, StoreKind};
use GameEvent as E;
const V: Vec3 = Vec3::ZERO; const S: Surface = Surface::Grass; const I: ItemKind = ItemKind::Pickaxe; const R: Rarity = Rarity::Common; const K: PieceKind = PieceKind::Wall; const M: Resource = Resource::Wood; const B: StoreKind = StoreKind::Fridge;
/// One of each kind that is ever sent; its place here is its number on the wire. Append only. Not here: what each client works out for itself
/// (steps in water, trails, warnings of the Squall, the end of the match). Those of vehicles are in cars.rs, then those of the sandbox in sand.rs, numbered after these.
static KNOWN: [GameEvent; 55] = [E::Shot { actor: 0, item: I, muzzle: V, dir: V }, E::Tracer { actor: 0, item: I, from: V, to: V }, E::Impact { pos: V, nrm: V, surface: S }, E::Damage { target: 0, by: None, amount: 0.0, head: false, shield: false, pos: V }, E::ShieldBreak { actor: 0, pos: V },
    E::Eliminated { actor: 0, by: None, item: None, pos: V }, E::Swing { actor: 0, pos: V }, E::HarvestHit { actor: 0, pos: V, nrm: V, surface: S, res: M, amount: 0, crit: false }, E::ObjectDestroyed { object: 0, pos: V, half: V, surface: S }, E::PiecePlaced { actor: 0, piece: 0, kind: K, res: M, pos: V }, E::PieceHit { piece: 0, pos: V, res: M },
    E::PieceDestroyed { piece: 0, kind: K, res: M, pos: V, half: V }, E::EditStart { actor: 0 }, E::EditSelect { actor: 0 }, E::EditConfirm { actor: 0, pos: V }, E::BuildDenied { actor: 0 }, E::Footstep { actor: 0, pos: V, surface: S, loud: 0.0 }, E::Jump { actor: 0, pos: V }, E::Land { actor: 0, pos: V, speed: 0.0, surface: S },
    E::ReloadStart { actor: 0, item: I, pos: V }, E::ReloadShell { actor: 0, pos: V }, E::ReloadEnd { actor: 0, item: I, pos: V }, E::PumpAction { actor: 0, pos: V }, E::DryFire { actor: 0 }, E::Swap { actor: 0, item: I, pos: V }, E::Pickup { actor: 0, item: I, rarity: R, pos: V }, E::Dropped { pos: V }, E::ChestOpened { pos: V }, E::SupplySpawned { pos: V }, E::SupplyLanded { pos: V },
    E::Explosion { pos: V, radius: 0.0 }, E::GrenadeThrown { actor: 0, pos: V, vel: V }, E::ConsumeStart { actor: 0, item: I, pos: V }, E::ConsumeEnd { actor: 0, item: I, pos: V }, E::ConsumeCancelled { actor: 0, item: I, pos: V }, E::GliderOpen { actor: 0, pos: V }, E::GliderClose { actor: 0, pos: V }, E::TransportJump { actor: 0, pos: V }, E::StormDamage { actor: 0 }, E::MatchWon { actor: 0 }, E::Opened { actor: 0, what: Container::Locker, best: R, pos: V },
    E::Living(L::DoorOpen { door: 0, actor: None, pos: V, surface: S, burst: false, loud: 0.0 }), E::Living(L::DoorClose { door: 0, actor: None, pos: V, surface: S, loud: 0.0 }), E::Living(L::DoorKnock { door: 0, actor: 0, pos: V, surface: S }), E::Living(L::DoorRattle { door: 0, actor: 0, pos: V, surface: S }), E::Living(L::SearchStart { object: 0, what: B, actor: 0, pos: V }), E::Living(L::SearchDone { object: 0, what: B, actor: 0, pos: V }),
    E::Spin { actor: 0, item: I, pos: V, up: false }, E::Shockwave { pos: V, radius: 0.0 }, E::TeamOut { team: 0, place: 0 },
    E::EmoteStart { actor: 0, emote: Emote::ALL[0], pos: V },
    E::Down { actor: 0, by: None, item: None, pos: V }, E::ReviveStarted { actor: 0, by: 0 }, E::ReviveStopped { actor: 0 }, E::Revived { actor: 0, by: 0, pos: V }];

// Appended after the vehicle and sandbox events to preserve every existing wire ID.
static EXTRA: [GameEvent; 1] = [E::DriverThanks { actor: 0 }];
fn same(a: &GameEvent, b: &GameEvent) -> bool { use std::mem::discriminant as d; match (a, b) { (E::Living(a), E::Living(b)) => d(a) == d(b), (E::Sandbox(a), E::Sandbox(b)) => d(a) == d(b), (E::Vehicle(a), E::Vehicle(b)) => d(a) == d(b), _ => d(a) == d(b) } }
fn visit(e: &mut GameEvent, c: &mut Cx) {
    fn sf(c: &mut Cx, s: &mut Surface) { c.e(s, &SURF, 4) } fn n(c: &mut Cx, v: &mut f32) { c.q(v, 0.0, 40.0, 10) } fn half(c: &mut Cx, v: &mut Vec3) { for k in 0..3 { c.q(&mut v[k], 0.0, 32.0, 10) } } fn a(c: &mut Cx, v: &mut u32) { c.actor(v) } fn p(c: &mut Cx, v: &mut Vec3) { c.pos(v) }
    match e {
        E::Shot { actor, item: i, muzzle, dir } => { a(c, actor); item(c, i); p(c, muzzle); c.dir(dir) } E::Tracer { actor, item: i, from, to } => { a(c, actor); item(c, i); p(c, from); p(c, to) } E::Impact { pos, nrm, surface } => { p(c, pos); c.dir(nrm); sf(c, surface) }
        E::Damage { target, by, amount, head, shield, pos } => { a(c, target); c.someone(by); c.q(amount, 0.0, 255.0, 12); c.b(head); c.b(shield); p(c, pos) }
        E::Eliminated { actor, by, item: i, pos } | E::Down { actor, by, item: i, pos } => { a(c, actor); c.someone(by); maybe_item(c, i); p(c, pos) }
        E::HarvestHit { actor, pos, nrm, surface, res: r, amount, crit } => { a(c, actor); p(c, pos); c.dir(nrm); sf(c, surface); res(c, r); c.u16(amount, 9); c.b(crit) } E::ObjectDestroyed { object, pos, half: h, surface } => { c.u(object, 24); p(c, pos); half(c, h); sf(c, surface) }
        E::PiecePlaced { actor, piece, kind: k, res: r, pos } => { a(c, actor); c.u(piece, 24); kind(c, k); res(c, r); p(c, pos) } E::PieceHit { piece, pos, res: r } => { c.u(piece, 24); p(c, pos); res(c, r) } E::PieceDestroyed { piece, kind: k, res: r, pos, half: h } => { c.u(piece, 24); kind(c, k); res(c, r); p(c, pos); half(c, h) }
        E::Footstep { actor, pos, surface, loud } => { a(c, actor); p(c, pos); sf(c, surface); c.q(loud, 0.0, 2.0, 6) } E::Land { actor, pos, speed, surface } => { a(c, actor); p(c, pos); n(c, speed); sf(c, surface) } E::Spin { actor, item: i, pos, up } => { a(c, actor); item(c, i); p(c, pos); c.b(up) } E::Explosion { pos, radius } | E::Shockwave { pos, radius } => { p(c, pos); n(c, radius) } E::GrenadeThrown { actor, pos, vel } => { a(c, actor); p(c, pos); c.vel(vel) }
        E::Pickup { actor, item: i, rarity: r, pos } => { a(c, actor); item(c, i); rarity(c, r); p(c, pos) } E::Opened { actor, what, best, pos } => { a(c, actor); c.e(what, &BOXES, 2); rarity(c, best); p(c, pos) }
        E::ReloadStart { actor, item: i, pos } | E::ReloadEnd { actor, item: i, pos } | E::Swap { actor, item: i, pos } | E::ConsumeStart { actor, item: i, pos } | E::ConsumeEnd { actor, item: i, pos } | E::ConsumeCancelled { actor, item: i, pos } => { a(c, actor); item(c, i); p(c, pos) }
        E::ShieldBreak { actor, pos } | E::Swing { actor, pos } | E::EditConfirm { actor, pos } | E::Jump { actor, pos } | E::ReloadShell { actor, pos } | E::PumpAction { actor, pos } | E::GliderOpen { actor, pos } | E::GliderClose { actor, pos } | E::TransportJump { actor, pos } => { a(c, actor); p(c, pos) }
        E::DriverThanks { actor } | E::EditStart { actor } | E::EditSelect { actor } | E::BuildDenied { actor } | E::DryFire { actor } | E::StormDamage { actor } | E::MatchWon { actor } => a(c, actor), E::Dropped { pos } | E::ChestOpened { pos } | E::SupplySpawned { pos } | E::SupplyLanded { pos } => p(c, pos),
        E::Living(L::DoorOpen { door, actor, pos, surface, burst, loud }) => { c.u(door, 24); c.someone(actor); p(c, pos); sf(c, surface); c.b(burst); c.q(loud, 0.0, 2.0, 6) } E::Living(L::DoorClose { door, actor, pos, surface, loud }) => { c.u(door, 24); c.someone(actor); p(c, pos); sf(c, surface); c.q(loud, 0.0, 2.0, 6) }
        E::Living(L::DoorKnock { door, actor, pos, surface }) | E::Living(L::DoorRattle { door, actor, pos, surface }) => { c.u(door, 24); a(c, actor); p(c, pos); sf(c, surface) } E::Living(L::SearchStart { object, what, actor, pos }) | E::Living(L::SearchDone { object, what, actor, pos }) => { c.u(object, 24); c.e(what, &STORES, 2); a(c, actor); p(c, pos) }
        E::TeamOut { team, place } => { c.u(team, 7); c.u(place, 8) }
        // when it ends is seen on the body
        E::Vehicle(v) => crate::cars::event(v, c, sf),
        E::ReviveStarted { actor, by } => { a(c, actor); a(c, by) } E::ReviveStopped { actor } => a(c, actor), E::Revived { actor, by, pos } => { a(c, actor); a(c, by); p(c, pos) }
        E::EmoteStart { actor, emote, pos } => { a(c, actor); let mut k = *emote as u32; c.u(&mut k, 8); *emote = Emote::ALL.get(k as usize).copied().unwrap_or(*emote); p(c, pos) }
        E::Sandbox(s) => crate::sand::event(s, c),
        _ => {}
    }
}
/// None for kinds that are not sent.
pub fn write(e: &GameEvent) -> Option<Bits> {
    let k = KNOWN.iter().chain(&crate::cars::EVENTS).chain(&crate::sand::EVENTS).chain(&EXTRA).position(|b| same(b, e))?; let mut e = *e; let (mut v, mut n) = (vec![], vec![]); visit(&mut e, &mut Cx::Put(&mut v)); visit(&mut e, &mut Cx::Width(&mut n));
    let mut w = Writer::new(); w.bits(k as u32, 7); put_all(&mut w, &n, &v); Some(w.done())
}
pub fn read(r: &mut Reader, me: u32) -> Option<GameEvent> {
    let mut e = *KNOWN.iter().chain(&crate::cars::EVENTS).chain(&crate::sand::EVENTS).chain(&EXTRA).nth(r.bits(7)? as usize)?; let mut n = vec![]; visit(&mut e, &mut Cx::Width(&mut n)); let v = get_all(r, &n)?; visit(&mut e, &mut Cx::Get(&v, 0, me)); Some(e)
}
/// Who hears or sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reach { Never, /// only the two it concerns
    Pair(Option<u32>, u32), Near(Vec3, f32), /// everybody, and repeated until confirmed
    All }
pub fn reach(e: &GameEvent) -> Reach {
    match e {
        E::Shot { muzzle, .. } => Reach::Near(*muzzle, 450.0), E::Tracer { to, .. } => Reach::Near(*to, 250.0), E::Impact { pos, .. } => Reach::Near(*pos, 70.0), E::Damage { target, by, .. } => Reach::Pair(*by, *target), E::DriverThanks { .. } | E::Eliminated { .. } | E::MatchWon { .. } | E::SupplySpawned { .. } | E::SupplyLanded { .. } | E::TeamOut { .. } | E::Down { .. } | E::Revived { .. } => Reach::All, E::ReviveStarted { actor, by } => Reach::Pair(Some(*by), *actor), E::ReviveStopped { actor } => Reach::Pair(None, *actor),
        E::StormDamage { actor } | E::DryFire { actor } | E::BuildDenied { actor } | E::EditSelect { actor } => Reach::Pair(None, *actor), E::EditStart { .. } => Reach::Never, E::Explosion { pos, .. } => Reach::Near(*pos, 700.0), E::Shockwave { pos, .. } => Reach::Near(*pos, 250.0), E::Spin { pos, .. } => Reach::Near(*pos, 120.0), E::ObjectDestroyed { pos, .. } | E::PieceDestroyed { pos, .. } => Reach::Near(*pos, 200.0),
        E::Vehicle(v) => crate::cars::reach(v).map_or(Reach::Never, |(p, r)| Reach::Near(p, r)),
        E::EmoteStart { pos, .. } => Reach::Near(*pos, 90.0), E::Footstep { pos, .. } => Reach::Near(*pos, 45.0), E::GliderOpen { pos, .. } | E::GliderClose { pos, .. } | E::TransportJump { pos, .. } => Reach::Near(*pos, 250.0),
        E::ShieldBreak { pos, .. } | E::Swing { pos, .. } | E::HarvestHit { pos, .. } | E::PiecePlaced { pos, .. } | E::PieceHit { pos, .. } | E::EditConfirm { pos, .. } | E::Jump { pos, .. } | E::Land { pos, .. } | E::ReloadStart { pos, .. } | E::ReloadShell { pos, .. } | E::ReloadEnd { pos, .. } | E::PumpAction { pos, .. } | E::Swap { pos, .. }
            | E::Pickup { pos, .. } | E::Dropped { pos } | E::ChestOpened { pos } | E::Opened { pos, .. } | E::GrenadeThrown { pos, .. } | E::ConsumeStart { pos, .. } | E::ConsumeEnd { pos, .. } | E::ConsumeCancelled { pos, .. } => Reach::Near(*pos, 90.0),
        E::Living(L::DoorOpen { pos, .. } | L::DoorClose { pos, .. } | L::DoorKnock { pos, .. } | L::DoorRattle { pos, .. } | L::SearchStart { pos, .. } | L::SearchDone { pos, .. }) => Reach::Near(*pos, 90.0), E::Sandbox(s) => crate::sand::reach(s), _ => Reach::Never }
}
/// Who moved a door by running into it, or rides, swings or was thrown up: his own client has shown that already.
pub fn runner(e: &GameEvent) -> Option<u32> { match e { E::Living(L::DoorOpen { actor, burst: true, .. }) => *actor, E::Living(L::DoorKnock { actor, .. }) => Some(*actor), E::Sandbox(s) => crate::sand::foreseen_by(s), _ => None } }
/// Does the client of the actor who caused it show this by itself, at the press?
pub fn foretold(e: &GameEvent) -> bool {
    matches!(e, E::Shot { .. } | E::Tracer { .. } | E::Impact { .. } | E::Swing { .. } | E::PiecePlaced { .. } | E::EditStart { .. } | E::EditSelect { .. } | E::EditConfirm { .. } | E::BuildDenied { .. } | E::Footstep { .. } | E::Jump { .. } | E::Land { .. } | E::ReloadStart { .. } | E::ReloadShell { .. } | E::ReloadEnd { .. }
        | E::PumpAction { .. } | E::DryFire { .. } | E::Spin { .. } | E::Swap { .. } | E::GrenadeThrown { .. } | E::ConsumeStart { .. } | E::ConsumeEnd { .. } | E::ConsumeCancelled { .. } | E::GliderOpen { .. } | E::GliderClose { .. } | E::TransportJump { .. } | E::EmoteStart { .. } | E::ReviveStarted { .. })
}
