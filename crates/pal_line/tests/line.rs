//! The line over real sockets on this machine: friends get in, strangers do not, and nobody is answered with more than he sent.
#![cfg(any(not(target_os = "macos"), feature = "mac_line"))]
use pal_line::keys::{Pair, Public};
use pal_line::{Client, Server, State, LARGEST};
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

const HERE: &str = "127.0.0.1:0";

struct Evening {
    server: Server,
    at: SocketAddr,
    own: Public,
    tonight: Pair,
    got: Vec<(SocketAddr, Vec<u8>)>,
}

impl Evening {
    fn new() -> Evening {
        let (own, tonight) = (Pair::new().unwrap(), Pair::new().unwrap());
        let server = Server::open(HERE.parse().unwrap(), &own, tonight.public()).unwrap();
        let at = server.address().unwrap();
        Evening { server, at, own: own.public().clone(), tonight, got: vec![] }
    }

    fn player(&self) -> Client {
        Client::open(self.at, &self.own, &self.tonight).unwrap()
    }

    fn tick(&mut self) {
        let got = &mut self.got;
        self.server.receive(|from, m| got.push((from, m.to_vec())));
        self.server.flush();
    }

    /// Runs both ends until `done` or for `seconds`.
    fn until(&mut self, client: &mut Client, seconds: u64, mut done: impl FnMut(&mut Evening, &mut Client) -> bool) -> bool {
        let end = Instant::now() + Duration::from_secs(seconds);
        while Instant::now() < end {
            self.tick();
            if done(self, client) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        false
    }

    fn opens(&mut self, client: &mut Client, seconds: u64) -> bool {
        self.until(client, seconds, |_, c| {
            c.receive();
            *c.state() == State::Open
        })
    }
}

/// Cheap numbers for tests, the same in every run.
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// The first packet a player would send.
fn first_packet(e: &Evening) -> Vec<u8> {
    let ear = UdpSocket::bind(HERE).unwrap();
    ear.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let _client = Client::open(ear.local_addr().unwrap(), &e.own, &e.tonight).unwrap();
    let mut b = [0u8; 2048];
    let n = ear.recv(&mut b).unwrap();
    b[..n].to_vec()
}

/// Everything that has come back to this socket.
fn answers(s: &UdpSocket) -> Vec<usize> {
    s.set_read_timeout(Some(Duration::from_millis(30))).unwrap();
    let (mut b, mut all) = ([0u8; 4096], vec![]);
    while let Ok(n) = s.recv(&mut b) {
        all.push(n);
    }
    all
}

#[test]
fn messages_go_both_ways_up_to_the_largest() {
    let mut e = Evening::new();
    let mut c = e.player();
    assert!(e.opens(&mut c, 5), "{:?}", c.state());
    for size in [1, 200, LARGEST] {
        let m = vec![size as u8; size];
        c.send(&m);
        assert!(e.until(&mut c, 2, |e, _| e.got.last().is_some_and(|g| g.1 == m)), "{size} to the server");
        let name = e.got.last().unwrap().0;
        e.server.send(name, &m);
        assert!(e.until(&mut c, 2, |_, c| c.receive().is_some_and(|g| g == m)), "{size} to the player");
    }
}

#[test]
fn without_tonights_key_nobody_gets_in() {
    let mut e = Evening::new();
    let mut c = Client::open(e.at, &e.own, &Pair::new().unwrap()).unwrap();
    assert!(e.until(&mut c, 5, |_, c| {
        c.send(b"let me in");
        c.receive();
        matches!(c.state(), State::Closed(_))
    }));
    assert_eq!(e.server.open_lines(), 0);
    assert!(e.got.is_empty());
}

#[test]
fn a_false_server_is_not_believed() {
    let mut e = Evening::new();
    let mut c = Client::open(e.at, Pair::new().unwrap().public(), &e.tonight).unwrap();
    let mut was_open = false;
    assert!(e.until(&mut c, 5, |_, c| {
        c.receive();
        was_open |= *c.state() == State::Open;
        matches!(c.state(), State::Closed(_))
    }));
    assert!(!was_open);
    assert!(e.got.is_empty());
}

#[test]
fn strangers_get_no_more_than_they_send() {
    let mut e = Evening::new();
    let first = first_packet(&e);
    let mut dice = Dice(7);
    let s = UdpSocket::bind(HERE).unwrap();
    let mut worst = 0.0f64;
    let mut kinds: Vec<Vec<u8>> = vec![first.clone(), first[..600].to_vec(), first[..64].to_vec()];
    // another version, short headers of every size, and pure noise
    let mut other = first.clone();
    other[1..5].copy_from_slice(&[0x1a, 0x2a, 0x3a, 0x4a]);
    kinds.extend([other.clone(), other[..100].to_vec(), other[..30].to_vec()]);
    for size in [1usize, 5, 21, 22, 30, 41, 42, 43, 60, 100, 500, 1200, 1472] {
        let mut b: Vec<u8> = (0..size).map(|_| dice.roll() as u8).collect();
        b[0] = 0x40 | b[0] & 0x3f;
        kinds.push(b.clone());
        b[0] |= 0x80;
        kinds.push(b);
    }
    for k in kinds {
        s.send_to(&k, e.at).unwrap();
        std::thread::sleep(Duration::from_millis(3));
        e.tick();
        let back: usize = answers(&s).iter().sum();
        assert!(back <= k.len(), "{} bytes answered with {back}", k.len());
        worst = worst.max(back as f64 / k.len() as f64);
    }
    println!("largest answer: {worst:.2} of the question");
    // and it stays quiet afterwards
    for _ in 0..50 {
        e.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(answers(&s).is_empty());
}

#[test]
fn noise_harms_nobody() {
    let mut e = Evening::new();
    let first = first_packet(&e);
    let mut c = e.player();
    assert!(e.opens(&mut c, 5));
    let s = UdpSocket::bind(HERE).unwrap();
    let mut dice = Dice(99);
    for k in 0..300_000u32 {
        let mut b = if k % 2 == 0 { first.clone() } else { vec![0; dice.roll() as usize % 1400] };
        if k % 2 == 0 {
            for _ in 0..1 + dice.roll() % 8 {
                let i = dice.roll() as usize % b.len().min(80);
                b[i] = dice.roll() as u8;
            }
            b.truncate(1 + dice.roll() as usize % 1200);
        } else {
            b.iter_mut().for_each(|x| *x = dice.roll() as u8);
        }
        let _ = s.send_to(&b, e.at);
        if k % 64 == 0 {
            e.tick();
            c.receive();
        }
    }
    assert_eq!(*c.state(), State::Open);
    c.send(b"still here");
    assert!(e.until(&mut c, 2, |e, _| e.got.last().is_some_and(|g| g.1 == b"still here")));
    assert_eq!(e.server.open_lines(), 1);
    let mut late = e.player();
    assert!(e.opens(&mut late, 5), "a new player after the noise");
}

/// A stranger at a real address, without the key, tries all the time from many ports. A friend at another address gets in at once.
#[test]
#[cfg_attr(target_os = "macos", ignore = "a Mac has no second loopback address")]
fn one_stranger_cannot_fill_the_lines() {
    let mut e = Evening::new();
    let wrong = Pair::new().unwrap();
    let mut strangers = vec![];
    // The server looks at its socket all the while, as a real one does: this is about lines and handshakes, not about the size of Linux's buffer.
    for k in 0..150 {
        strangers.push(Client::open_from("127.0.0.2:0".parse().unwrap(), e.at, &e.own, &wrong).unwrap());
        if k % 16 == 0 {
            e.tick();
        }
    }
    let mut friend = e.player();
    let open = e.until(&mut friend, 3, |e, c| {
        for some in strangers.chunks_mut(16) {
            some.iter_mut().for_each(|s| {
                s.receive();
            });
            e.tick();
        }
        c.receive();
        *c.state() == State::Open
    });
    assert!(open, "{:?}", friend.state());
}

/// A way that loses packets, as a home network does.
#[test]
fn a_bad_way_still_works() {
    let mut e = Evening::new();
    let (front, back) = (UdpSocket::bind(HERE).unwrap(), UdpSocket::bind(HERE).unwrap());
    front.set_nonblocking(true).unwrap();
    back.set_nonblocking(true).unwrap();
    back.connect(e.at).unwrap();
    let mut c = Client::open(front.local_addr().unwrap(), &e.own, &e.tonight).unwrap();
    let (mut dice, mut player, mut b) = (Dice(5), None, [0u8; 2048]);
    let mut carry = move || {
        while let Ok((n, from)) = front.recv_from(&mut b) {
            player = Some(from);
            if dice.roll() % 10 >= 3 {
                let _ = back.send(&b[..n]);
            }
        }
        while let Ok(n) = back.recv(&mut b) {
            if let (Some(p), true) = (player, dice.roll() % 10 >= 3) {
                let _ = front.send_to(&b[..n], p);
            }
        }
    };
    let opened = e.until(&mut c, 20, |_, c| {
        carry();
        c.receive();
        *c.state() == State::Open
    });
    assert!(opened, "{:?}", c.state());
    let mut sent = 0u32;
    let mut last = Instant::now();
    e.until(&mut c, 5, |_, c| {
        carry();
        c.receive();
        if last.elapsed() >= Duration::from_millis(16) {
            last = Instant::now();
            sent += 1;
            c.send(&sent.to_le_bytes());
        }
        false
    });
    let got = e.got.len() as f32 / sent as f32;
    println!("{sent} sent, {got:.2} arrived");
    // each message is sent once: what is late is not repeated, and what is lost does not hold up the others
    assert!((0.55..0.85).contains(&got), "{got}");
}

#[test]
fn a_player_who_leaves_is_gone_at_once() {
    let mut e = Evening::new();
    let mut c = e.player();
    assert!(e.opens(&mut c, 5));
    assert!(e.until(&mut c, 2, |e, _| e.server.open_lines() == 1));
    drop(c);
    e.tick();
    std::thread::sleep(Duration::from_millis(5));
    e.tick();
    assert_eq!(e.server.open_lines(), 0);
}

#[test]
fn last_words_arrive() {
    let mut e = Evening::new();
    let mut c = e.player();
    assert!(e.opens(&mut c, 5));
    assert!(e.until(&mut c, 2, |e, _| e.server.open_lines() == 1));
    c.send(b"bye");
    drop(c);
    std::thread::sleep(Duration::from_millis(5));
    e.tick();
    assert_eq!(e.got.last().map(|g| g.1.as_slice()), Some(b"bye".as_slice()));
}
