//! Plain UDP, for this machine only. It refuses any other address: over the internet nothing is sent without encryption, which will be another [`Link`].
use crate::*;
use std::{net::{Ipv4Addr, SocketAddr, UdpSocket}, time::{Duration, Instant}};

pub struct UdpLink { s: UdpSocket }
impl UdpLink {
    pub fn to(server: SocketAddr) -> std::io::Result<UdpLink> {
        if !server.ip().is_loopback() { return Err(std::io::Error::other("only servers on this machine can be reached without encryption")) }
        let s = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?; s.connect(server)?; s.set_nonblocking(true)?; Ok(UdpLink { s })
    }
}
impl Link for UdpLink {
    // a lost packet and one that could not be sent are the same thing to the protocol
    fn send(&mut self, p: &[u8]) { let _ = self.s.send(p); }
    fn recv(&mut self) -> Option<Vec<u8>> { let mut b = [0u8; 2048]; for _ in 0..64 { match self.s.recv(&mut b) { Ok(n) => return Some(b[..n].to_vec()), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return None, Err(_) => {} } } None }
}

/// A bad connection for tests: seconds of delay and of jitter each way, and the share of packets that get lost. All zero: nothing is held back.
pub struct Slow<L: Link> { pub link: L, delay: f32, jitter: f32, loss: f32, rng: pal_core::math::Rng, out: Vec<(Instant, Vec<u8>)>, inn: Vec<(Instant, Vec<u8>)> }
impl<L: Link> Slow<L> {
    pub fn new(link: L, delay: f32, jitter: f32, loss: f32) -> Self { let s = |v: f32| if v.is_finite() { v.clamp(0.0, 2.0) } else { 0.0 }; Slow { link, delay: s(delay), jitter: s(jitter), loss: s(loss), rng: pal_core::math::Rng::new(1), out: vec![], inn: vec![] } }
    fn when(&mut self) -> Option<Instant> { if self.rng.f() < self.loss { return None } Some(Instant::now() + Duration::from_secs_f32(self.delay + self.rng.f() * self.jitter)) }
    fn due(q: &mut Vec<(Instant, Vec<u8>)>) -> Option<Vec<u8>> { let now = Instant::now(); let k = (0..q.len()).filter(|k| q[*k].0 <= now).min_by_key(|k| q[*k].0)?; Some(q.remove(k).1) }
}
impl<L: Link> Link for Slow<L> {
    fn send(&mut self, p: &[u8]) { if let Some(t) = self.when() { self.out.push((t, p.to_vec())) } while let Some(p) = Self::due(&mut self.out) { self.link.send(&p) } }
    fn recv(&mut self) -> Option<Vec<u8>> {
        while let Some(p) = Self::due(&mut self.out) { self.link.send(&p) }
        while let Some(p) = self.link.recv() { if let Some(t) = self.when() { self.inn.push((t, p)) } if self.inn.len() > 4096 { break } } Self::due(&mut self.inn)
    }
}

/// Knocks until the server answers.
pub struct Knock { pub hello: Hello, wait: u32, pub tries: u32 }
pub enum Answer { Wait, In(Welcome), No(Refusal), /// ten seconds without a word
    Silent }
impl Knock {
    pub fn new(hello: Hello) -> Knock { Knock { hello, wait: 0, tries: 0 } }
    /// Once a frame at 60 per second.
    pub fn tick(&mut self, link: &mut impl Link) -> Answer {
        for _ in 0..64 { let Some(p) = link.recv() else { break }; match Tag::of(&p) { Some(Tag::Welcome) => if let Some(w) = Welcome::read(&p) { return Answer::In(w) }, Some(Tag::Refused) => if let Some(r) = p.get(1).and_then(|k| Refusal::ALL.get(*k as usize)) { return Answer::No(*r) }, _ => {} } }
        if self.wait == 0 { if self.tries >= 40 { return Answer::Silent } self.tries += 1; self.wait = 15; link.send(&self.hello.write()) } self.wait -= 1; Answer::Wait
    }
}
