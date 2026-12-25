//! Online play, client side and protocol (docs/ONLINE.md). The server runs the match and decides everything. A client sends one input per tick, runs its
//! own actor ahead with the same code (`Sim::predict`), shows the others a moment late, and starts again from the server's word where the two differ.
//!
//! No sockets and no clock in here: `Client::tick` is called 60 times a second (a little faster or slower: `Client::rate`), packets come and go through [`Link`].
//! Every packet is treated as hostile: decoding returns None instead of panicking, counts are limited, numbers are finite.
pub mod bits;
pub mod call;
mod cars;
pub mod chat;
pub mod client;
pub mod ent;
pub mod event;
pub mod fields;
pub mod input;
pub mod lobby;
pub mod road;
mod sand;
pub mod snap;
pub mod state;
pub mod udp;
pub use client::{Client, Stats};
pub use input::{InputPacket, NetInput};

use pal_core::{MatchMode, TeamPlan};

/// Raised whenever a message changes its meaning.
pub const PROTOCOL: u32 = 1;
/// Largest packet, so that no router has to cut it.
pub const MAX_PACKET: usize = pal_line::LARGEST;
/// Stands for the sources of the simulation and the protocol (build.rs). Both ends of a match must have the same.
pub fn build_name() -> &'static str { env!("PAL_BUILD") }
pub fn build() -> u64 { u64::from_str_radix(build_name(), 16).unwrap_or(0) }
/// Ticks between two snapshots.
pub const EVERY: u32 = 2;

/// Unreliable, unordered packets, like UDP. Encryption lives behind this, not in front of it.
pub trait Link { fn send(&mut self, packet: &[u8]); /// the next packet that has arrived
    fn recv(&mut self) -> Option<Vec<u8>>; }

/// First byte of every packet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Tag { Hello = 1, Welcome, Refused, Input, Snapshot, Bye, /// lobby, from and to the player
    Call, Word, /// the chat of a party, from and to the player
    Talk, Lines }
impl Tag { pub fn of(p: &[u8]) -> Option<Tag> { Some(match p.first()? { 1 => Tag::Hello, 2 => Tag::Welcome, 3 => Tag::Refused, 4 => Tag::Input, 5 => Tag::Snapshot, 6 => Tag::Bye, 7 => Tag::Call, 8 => Tag::Word, 9 => Tag::Talk, 10 => Tag::Lines, _ => return None }) } }

/// Names are shown to others: 2 to 16 printable characters, no control or direction marks, single spaces. None = not acceptable.
pub fn clean_name(s: &str) -> Option<String> {
    let mut o = String::new(); for c in s.chars().take(64) { if c.is_whitespace() { if !o.is_empty() && !o.ends_with(' ') { o.push(' ') } } else if c.is_alphanumeric() || "-_.'!".contains(c) { o.push(c) } }
    let o: String = o.trim().chars().take(16).collect(); let o = o.trim_end().to_string(); (o.chars().count() >= 2).then_some(o)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { Version, Island, Full, Name, Over, Unknown }
impl Refusal { pub const ALL: [Refusal; 6] = [Refusal::Version, Refusal::Island, Refusal::Full, Refusal::Name, Refusal::Over, Refusal::Unknown];
    pub fn text(self) -> &'static str { match self { Refusal::Version => "This server runs another version. Update to join.", Refusal::Island => "Your island differs from the server's. Update to join.", Refusal::Full => "This match is full.", Refusal::Name => "Please choose a name of 2 to 16 letters.", Refusal::Over => "This match is over.", Refusal::Unknown => "This match is not running any more." } } }
/// The first packet. `key` is 0, or the one from an earlier `Welcome` to get the same place back.
#[derive(Clone, Debug, PartialEq)]
pub struct Hello { pub protocol: u32, pub build: u64, pub island: u64, pub key: u64, pub name: String, pub outfit: u8 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Welcome { pub me: u32, pub actors: u32, pub key: u64, pub tick: u32, /// where food, fuel drums and fishing spots lie in this match. Public and drawn on its own: the seed of the match never leaves the server
    pub sites: u64, /// what is played: whoever comes back into a running match learns it here
    pub mode: MatchMode, /// people in the player's own team, bots included; every other team is full
    pub own: u8 }
pub(crate) fn u64_(w: &mut bits::Writer, v: u64) { w.bits(v as u32, 32); w.bits((v >> 32) as u32, 32) }
pub(crate) fn r64(r: &mut bits::Reader) -> Option<u64> { Some(r.bits(32)? as u64 | (r.bits(32)? as u64) << 32) }
impl Hello {
    /// Padded, so that a stranger cannot use a server to send somebody else more than they sent.
    pub fn write(&self) -> Vec<u8> { let mut w = bits::Writer::new(); w.bits(Tag::Hello as u32, 8); w.bits(self.protocol, 32); u64_(&mut w, self.build); u64_(&mut w, self.island); u64_(&mut w, self.key); w.bits(self.outfit as u32, 8);
        let b: Vec<u8> = self.name.bytes().take(80).collect(); w.bits(b.len() as u32, 7); for x in b { w.bits(x as u32, 8) } let mut v = w.finish(); v.resize(v.len().max(200), 0); v }
    pub fn read(p: &[u8]) -> Option<Hello> { if p.len() < 200 { return None } let mut r = bits::Reader::new(p); if r.bits(8)? != Tag::Hello as u32 { return None } let protocol = r.bits(32)?; let (build, island, key) = (r64(&mut r)?, r64(&mut r)?, r64(&mut r)?); let outfit = r.bits(8)? as u8;
        let n = r.bits(7)?; if n > 80 { return None } let b: Option<Vec<u8>> = (0..n).map(|_| r.bits(8).map(|x| x as u8)).collect(); Some(Hello { protocol, build, island, key, name: String::from_utf8(b?).ok()?, outfit }) }
}
impl Welcome {
    /// Who belongs together, exactly as the server has it.
    pub fn plan(&self) -> TeamPlan { let missing = (self.mode.team.people() as u32).saturating_sub(self.own as u32); TeamPlan::new(self.mode.team, self.own as usize, self.actors + missing) }
    pub fn write(&self) -> Vec<u8> { let mut w = bits::Writer::new(); w.bits(Tag::Welcome as u32, 8); w.bits(self.me, 8); w.bits(self.actors, 8); u64_(&mut w, self.key); w.bits(self.tick, 32); u64_(&mut w, self.sites); w.bits(self.mode.team as u32, 2); w.bit(self.mode.build); w.bits(self.own.clamp(1, 4) as u32 - 1, 2); w.finish() }
    pub fn read(p: &[u8]) -> Option<Welcome> { let mut r = bits::Reader::new(p); if r.bits(8)? != Tag::Welcome as u32 { return None } let w = Welcome { me: r.bits(8)?, actors: r.bits(8)?, key: r64(&mut r)?, tick: r.bits(32)?, sites: r64(&mut r)?, mode: MatchMode { team: lobby::mode(&mut r)?, build: r.bit()? }, own: r.bits(2)? as u8 + 1 }; (w.me < w.actors && w.actors <= 128).then_some(w) }
}
/// Every bit of an island: objects, loot and ground. Equal on two computers only if both calculate exactly alike; for finding out whether they do.
pub fn island_bits(w: &pal_core::WorldData) -> [u64; 3] {
    let f = |v: &mut dyn Iterator<Item = f32>| v.fold(0xcbf2_9ce4_8422_2325u64, |h, x| { let h = (h ^ x.to_bits() as u64).wrapping_mul(0x0000_0100_0000_01B3); h ^ h >> 31 });
    [f(&mut w.objects.iter().flat_map(|o| [o.pos.x, o.pos.y, o.pos.z, o.rot.x, o.rot.y, o.rot.z, o.rot.w, o.scale])), f(&mut w.loot.iter().flat_map(|l| [l.pos.x, l.pos.y, l.pos.z, l.yaw])), f(&mut w.terrain.hf.h.iter().copied())]
}
/// Fingerprint of an island: what stands there, in which order. Not the last digits of positions, which may differ between two makes of computer.
pub fn island_mark(w: &pal_core::WorldData, reg: &pal_core::MeshRegistry) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64; let mut u = |b: u8| { h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3) };
    for o in &w.objects { for b in reg.meshes.get(o.mesh.0 as usize).map_or("", |m| m.name.as_str()).bytes() { u(b) } u(o.solid as u8); u(o.harvest.is_some() as u8) } for l in &w.loot { u(l.kind as u8) } for p in &w.pois { for b in p.name.bytes() { u(b) } } h
}
