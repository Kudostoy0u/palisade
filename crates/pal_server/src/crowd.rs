//! Self-play: invented players inside the server's own program, to measure how many matches a machine carries. No packet of theirs ever leaves it and no port is open.
//! They go the way of real ones: party, ready, start, key, match, and a new match when one is over. In a match they run, jump and shoot. Only the encryption is missing.
use pal_core::InputFrame;
use pal_net::{call::Caller, lobby::*, *};
use std::collections::VecDeque;
use std::net::SocketAddr;

/// People in one party, and one party in each match.
const FOUR: usize = 4;
/// Ticks that a packet is on its way, each way: a round trip of 200 ms, so that the server keeps as much in mind as for real players.
const FAR: u64 = 6;

/// Collects what one of them sends.
#[derive(Default)]
struct Pipe {
    out: Vec<Vec<u8>>,
    inn: VecDeque<Vec<u8>>,
}

impl Link for Pipe {
    fn send(&mut self, packet: &[u8]) {
        self.out.push(packet.to_vec())
    }

    fn recv(&mut self) -> Option<Vec<u8>> {
        self.inn.pop_front()
    }
}

/// What he knows of his match.
struct Match {
    key: u64,
    inside: bool,
    /// The newest message, and which of those before it have arrived.
    ack: u32,
    mask: u32,
}

struct One {
    menu: SocketAddr,
    game: SocketAddr,
    caller: Caller,
    pipe: Pipe,
    playing: Option<Match>,
}

pub struct Crowd {
    build: u64,
    island: u64,
    clock: u64,
    all: Vec<One>,
    /// Packets on their way: when they arrive, whether at the server, from or to whom.
    way: VecDeque<(u64, bool, SocketAddr, Vec<u8>)>,
}

impl Crowd {
    /// As many people as `games` matches need. `build` and `island` are the server's own numbers.
    pub fn new(games: usize, build: u64, island: u64) -> Crowd {
        let one = |k: usize| {
            // every party comes from an address of its own, from the range for documentation
            let at = |port: u16| SocketAddr::from(([192, 0, 2, (k / FOUR) as u8 + 1], port + (k % FOUR) as u16));
            One { menu: at(4000), game: at(5000), caller: Caller::new(build, &format!("Test {}", k + 1), k as u8, vec![]), pipe: Pipe::default(), playing: None }
        };
        Crowd { build, island, clock: 0, all: (0..games * FOUR).map(one).collect(), way: VecDeque::new() }
    }

    /// People who are in a match now.
    pub fn inside(&self) -> usize {
        self.all.iter().filter(|o| o.playing.as_ref().is_some_and(|m| m.inside)).count()
    }

    /// One tick of all of them; `each` gets what reaches the server now.
    pub fn receive(&mut self, mut each: impl FnMut(SocketAddr, &[u8])) {
        self.clock += 1;
        for k in 0..self.all.len() {
            self.lobby(k);
            self.play(k);
        }
        // everything travels equally long, so the queue is in the order of arrival
        while self.way.front().is_some_and(|p| p.0 <= self.clock) {
            let Some((_, up, at, packet)) = self.way.pop_front() else { break };
            if up {
                each(at, &packet)
            } else {
                self.hear(at, packet)
            }
        }
    }

    pub fn send(&mut self, packets: impl Iterator<Item = (SocketAddr, Vec<u8>)>) {
        self.way.extend(packets.map(|(to, packet)| (self.clock + FAR, false, to, packet)));
    }

    fn up(&mut self, from: SocketAddr, packet: Vec<u8>) {
        self.way.push_back((self.clock + FAR, true, from, packet))
    }

    fn hear(&mut self, at: SocketAddr, packet: Vec<u8>) {
        if let Some(one) = self.all.iter_mut().find(|o| o.menu == at) {
            return one.pipe.inn.push_back(packet);
        }
        let Some(m) = self.all.iter_mut().find(|o| o.game == at).and_then(|o| o.playing.as_mut()) else { return };
        match Tag::of(&packet) {
            Some(Tag::Welcome) => m.inside = true,
            Some(Tag::Snapshot) => {
                let mut r = bits::Reader::new(&packet);
                let Some(tick) = r.bits(8).and_then(|_| r.bits(32)).filter(|t| *t > m.ack) else { return };
                let steps = (tick - m.ack) / EVERY;
                m.mask = if m.ack == 0 || steps == 0 || steps > 32 { 0 } else { m.mask.checked_shl(steps).unwrap_or(0) | 1 << (steps - 1) };
                m.ack = tick;
            }
            _ => {}
        }
    }

    /// Parties of four, always ready, and a new match as soon as the last one is over.
    fn lobby(&mut self, k: usize) {
        let code = match self.all[k / FOUR * FOUR].caller.word.as_ref().map(|w| &w.tell) {
            Some(Tell::Party(p)) => Some(p.code),
            _ => None,
        };
        let one = &mut self.all[k];
        one.caller.tick(&mut one.pipe);
        if self.clock % 60 == 0 && !one.caller.waiting() {
            let name = one.caller.name.clone();
            let wish = match (one.caller.word.as_ref().map(|w| &w.tell), k % FOUR, code) {
                (None, ..) | (Some(Tell::Alone), 1.., None) => None,
                (Some(Tell::Party(p)), _, _) if p.playing => None,
                (Some(Tell::Party(p)), 0, _) => (p.friends.len() == FOUR && p.friends.iter().enumerate().all(|(i, f)| f.ready || i as u8 == p.you)).then_some(Ask::Start),
                (Some(Tell::Party(p)), ..) => (!p.friends.get(p.you as usize).is_some_and(|f| f.ready)).then_some(Ask::Ready(true)),
                (Some(_), 0, _) => Some(Ask::Open { name, outfit: 0 }),
                (Some(_), _, Some(code)) => Some(Ask::Join { code, name, outfit: 0 }),
                _ => None,
            };
            if let Some(wish) = wish {
                one.caller.ask(wish)
            }
        }
        let go = one.caller.word.as_ref().and_then(|w| w.go);
        if one.playing.as_ref().map(|m| m.key) != go {
            one.playing = go.map(|key| Match { key, inside: false, ack: 0, mask: 0 });
        }
        let (from, packets) = (one.menu, std::mem::take(&mut one.pipe.out));
        packets.into_iter().for_each(|p| self.up(from, p));
    }

    fn play(&mut self, k: usize) {
        let (clock, one) = (self.clock, &self.all[k]);
        let Some(m) = &one.playing else { return };
        let packet = if !m.inside {
            if (clock + k as u64) % 30 != 0 {
                return;
            }
            Hello { protocol: PROTOCOL, build: self.build, island: self.island, key: m.key, name: one.caller.name.clone(), outfit: 0 }.write()
        } else {
            // his own time runs ahead of what he has heard by the way there and back
            let first = m.ack + 2 * FAR as u32;
            let inputs = (first..first + 6).map(|t| NetInput { frame: keys(k as u32, t), ..Default::default() }).collect();
            let mut w = bits::Writer::new();
            w.bits(Tag::Input as u32, 8);
            InputPacket { ack: m.ack, mask: m.mask, first, inputs }.write(&mut w);
            w.finish()
        };
        let from = one.game;
        self.up(from, packet)
    }
}

/// Runs in wide curves, jumps now and then (also out of the plane), shoots every few seconds, picks up what lies there.
fn keys(who: u32, tick: u32) -> InputFrame {
    let t = tick.wrapping_add(who * 97);
    let turn = std::f32::consts::TAU / 900.0;
    InputFrame {
        mv: glam::vec2(0.0, 1.0),
        yaw: (t % 900) as f32 * turn - std::f32::consts::PI,
        sprint: true,
        jump: t % 240 < 4,
        jump_pressed: t % 240 == 0,
        fire: t % 300 < 60,
        fire_pressed: t % 300 == 0,
        use_pressed: t % 90 == 0,
        reload_pressed: t % 600 == 299,
        ..Default::default()
    }
}
