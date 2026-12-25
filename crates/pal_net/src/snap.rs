//! One message from the server, 30 times a second.
use crate::{bits::*, ent::*, fields::*, state::*, *};
use pal_core::GameEvent;

/// `back` = how many snapshots before this one the base is, 0 = none
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Delta { pub back: u32, pub raw: Vec<u8>, pub bits: usize }
#[derive(Clone, Debug, Default)]
pub struct Snapshot { pub tick: u32, /// newest input tick the server has, and how many ticks early inputs came at worst since the last snapshot
    pub got: u32, pub early: i32, /// every change to a built piece or a door up to this tick is in this or in confirmed snapshots
    pub whole: u32, pub global: (u32, Vec<u32>), pub own: (u32, Vec<u32>), /// (actor by the server's number, base, packed)
    pub bodies: Vec<(u32, u32, Vec<u32>)>, /// the same for vehicles
    pub cars: Vec<(u32, u32, Vec<u32>)>, pub ents: Vec<(Class, u32, Thing)>, /// (number, ticks before the snapshot, event)
    pub events: Vec<(u32, u32, GameEvent)> }
/// Looks up what was sent before: (what, snapshots back). What: 0 the match, 1 the own actor, 2 + n actor n, CARS + n vehicle n.
pub trait Bases { fn base(&self, what: u32, tick: u32) -> Option<Vec<u32>>; }

/// First number of a vehicle in [`Bases`]; actors have at most 8 bits.
pub const CARS: u32 = 1 << 10;
pub fn head(w: &mut Writer, tick: u32, got: u32, early: i32, whole: u32) { w.bits(Tag::Snapshot as u32, 8); w.bits(tick, 32); w.bits(got.wrapping_sub(tick).wrapping_add(128) & 255, 8); w.bits((early.clamp(-31, 32) + 31) as u32, 6); w.bits(tick.wrapping_sub(whole).min(1023), 10) }
pub fn delta(w: &mut Writer, widths: &[u8], back: u32, base: &[u32], v: &[u32]) { w.bits(back, 6); put_delta(w, widths, if back == 0 { &[] } else { base }, v) }
impl Snapshot {
    /// None: damaged, or built on something this client never got.
    pub fn read(p: &[u8], bases: &impl Bases, me: u32) -> Option<Snapshot> {
        let mut r = Reader::new(p); if r.bits(8)? != Tag::Snapshot as u32 { return None } let tick = r.bits(32)?; let got = tick.wrapping_add(r.bits(8)?).wrapping_sub(128); let early = r.bits(6)? as i32 - 31; let whole = tick.wrapping_sub(r.bits(10)?);
        let mut s = Snapshot { tick, got, early, whole, ..Default::default() };
        let get = |r: &mut Reader, what: u32, wd: &[u8]| -> Option<(u32, Vec<u32>)> { let back = r.bits(6)?; let b = if back == 0 { vec![] } else { bases.base(what, tick.wrapping_sub(back * EVERY))? }; Some((back, get_delta(r, wd, &b)?)) };
        s.global = get(&mut r, 0, &Global::widths())?; s.own = get(&mut r, 1, &Own::widths())?;
        let wd = Body::widths(); while r.bit()? { let id = r.bits(8)?; let (b, v) = get(&mut r, 2 + id, &wd)?; if s.bodies.len() > 255 { return None } s.bodies.push((id, b, v)) }
        let wd = pal_vehicle::wire::Seen::widths(); while r.bit()? { let id = r.bits(8)?; let (b, v) = get(&mut r, CARS + id, &wd)?; if s.cars.len() > 255 { return None } s.cars.push((id, b, v)) }
        while r.bit()? { let c = *CLASSES.get(r.bits(4)? as usize)?; let id = r.var()?; s.ents.push((c, id, Thing::read(&mut r, c, me)?)) }
        if r.bit()? { let mut n = r.bits(32)?; while r.bit()? { n = n.wrapping_add(r.var()?); let ago = r.var()?; s.events.push((n, ago, event::read(&mut r, me)?)) } } Some(s)
    }
}
