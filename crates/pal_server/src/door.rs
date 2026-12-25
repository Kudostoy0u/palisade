//! The way in: one UDP socket, addresses, and which seat they belong to. This machine only, until packets are encrypted.
use crate::room::Room;
use pal_net::*;
use std::{collections::BTreeMap, net::{Ipv4Addr, SocketAddr, UdpSocket}};

/// Addresses we remember at once, and new ones let in per second.
const GUESTS: usize = 128;
const KNOCKS: u32 = 20;
pub struct Door { s: UdpSocket, guests: BTreeMap<SocketAddr, (usize, Vec<u8>)>, knocks: u32, clock: u32, pub build: u64, pub island: u64 }
impl Door {
    pub fn open(port: u16, build: u64, island: u64) -> std::io::Result<Door> { let s = UdpSocket::bind((Ipv4Addr::LOCALHOST, port))?; s.set_nonblocking(true)?; Ok(Door { s, guests: BTreeMap::new(), knocks: 0, clock: 0, build, island }) }
    pub fn port(&self) -> u16 { self.s.local_addr().map_or(0, |a| a.port()) }
    /// Before each tick of the match.
    pub fn listen(&mut self, room: &mut Room) {
        self.clock += 1; if self.clock % 60 == 0 { self.knocks = 0; self.guests.retain(|_, g| room.seats.get(g.0).is_some_and(|s| s.here)) } let mut b = [0u8; 2048];
        for _ in 0..4096 { let (n, from) = match self.s.recv_from(&mut b) { Ok(x) => x, Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return, Err(_) => continue }; let p = &b[..n];
            match Tag::of(p) {
                Some(Tag::Hello) => {
                    if let Some(g) = self.guests.get(&from) { let _ = self.s.send_to(&g.1, from); continue } // the answer was lost
                    if self.knocks >= KNOCKS || self.guests.len() >= GUESTS { continue } self.knocks += 1; let Some(h) = Hello::read(p) else { continue };
                    let r = if h.build != self.build { Err(Refusal::Version) } else if h.island != self.island { Err(Refusal::Island) } else { room.join(&h) };
                    match r { Ok((seat, w)) => { self.guests.retain(|_, g| g.0 != seat); let w = w.write(); let _ = self.s.send_to(&w, from); self.guests.insert(from, (seat, w)); }
                        Err(e) => { let _ = self.s.send_to(&[Tag::Refused as u8, Refusal::ALL.iter().position(|x| *x == e).unwrap_or(0) as u8], from); } }
                }
                Some(Tag::Input) => if let Some(g) = self.guests.get(&from) { room.packet(g.0, p) },
                Some(Tag::Bye) => if let Some(g) = self.guests.remove(&from) { room.leave(g.0) }, _ => {}
            } }
    }
    /// After each tick.
    pub fn tell(&mut self, room: &mut Room) { for (k, p) in room.out.drain(..) { if let Some((a, _)) = self.guests.iter().find(|g| g.1.0 == k) { let _ = self.s.send_to(&p, a); } } }
}
