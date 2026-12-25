//! The server's end: one socket, many players.
use crate::keys::{Pair, Public};
use crate::{settings, LARGEST};
use quinn_proto::{Connection, ConnectionHandle, DatagramEvent, Endpoint, EndpointConfig, Event, Incoming, VarInt};
use std::collections::BTreeMap;
use std::io::{Error, ErrorKind, Result};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Lines at once, half-open ones included. The game lets 32 people in, each with two lines (menu and match).
const LINES: usize = 96;
/// Handshakes a second: from everybody together, and from one address. Each costs a fraction of a millisecond, also when it fails.
const HANDSHAKES: u32 = 40;
const HANDSHAKES_EACH: u32 = 12;
/// Unfinished handshakes of one address at once, and how long one may take. So a stranger cannot fill all the lines.
const HALF_OPEN: usize = 8;
const HANDSHAKE_TIME: Duration = Duration::from_secs(5);
/// Packets taken from the socket in one go.
const PACKETS: usize = 4096;

struct Line {
    connection: Connection,
    /// where it was opened from; stays its name even if the player's router gives him another port
    name: SocketAddr,
    open: bool,
    since: Instant,
}

/// Call [`Server::receive`] before and [`Server::flush`] after each tick.
pub struct Server {
    socket: UdpSocket,
    endpoint: Endpoint,
    lines: BTreeMap<usize, Line>,
    second: Instant,
    handshakes: u32,
    /// the same for each address, in this second
    knocks: BTreeMap<IpAddr, u32>,
}

impl Server {
    /// `own`: this server's key, new at every start. `guests`: the public half of tonight's key.
    pub fn open(at: SocketAddr, own: &Pair, guests: &Public) -> Result<Server> {
        let config = settings::server(own, guests).map_err(Error::other)?;
        let socket = UdpSocket::bind(at)?;
        socket.set_nonblocking(true)?;
        let endpoint = Endpoint::new(Arc::new(EndpointConfig::default()), Some(Arc::new(config)), false, None);
        Ok(Server { socket, endpoint, lines: BTreeMap::new(), second: Instant::now(), handshakes: 0, knocks: BTreeMap::new() })
    }

    pub fn address(&self) -> Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Lines whose player has proved that he is invited.
    pub fn open_lines(&self) -> usize {
        self.lines.values().filter(|l| l.open).count()
    }

    /// Everything that has arrived, with the name of the line it came by. Only messages of players who have shown tonight's key get here.
    pub fn receive(&mut self, mut message: impl FnMut(SocketAddr, &[u8])) {
        let now = Instant::now();
        if now.duration_since(self.second).as_secs() >= 1 {
            self.second = now;
            self.handshakes = 0;
            self.knocks.clear();
        }
        let mut packet = [0u8; 2048];
        for _ in 0..PACKETS {
            let (n, from) = match self.socket.recv_from(&mut packet) {
                Ok(got) => got,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => continue,
            };
            let mut answer = Vec::new();
            match self.endpoint.handle(now, from, None, None, packet[..n].into(), &mut answer) {
                Some(DatagramEvent::ConnectionEvent(handle, event)) => {
                    if let Some(line) = self.lines.get_mut(&handle.0) {
                        line.connection.handle_event(event);
                    }
                }
                Some(DatagramEvent::NewConnection(incoming)) => self.knock(incoming, now),
                Some(DatagramEvent::Response(t)) => {
                    let _ = self.socket.send_to(&answer[..t.size.min(answer.len())], t.destination);
                }
                None => {}
            }
        }
        self.drive(now, &mut message);
    }

    /// Somebody wants a line. Until he has shown that he receives at his address, he only gets a "Retry".
    fn knock(&mut self, incoming: Incoming, now: Instant) {
        let mut answer = Vec::new();
        if !incoming.remote_address_validated() {
            if let Ok(t) = self.endpoint.retry(incoming, &mut answer) {
                let _ = self.socket.send_to(&answer[..t.size.min(answer.len())], t.destination);
            }
            return;
        }
        let name = incoming.remote_address();
        let half_open = self.lines.values().filter(|l| !l.open && l.name.ip() == name.ip()).count();
        let knocks = self.knocks.get(&name.ip()).copied().unwrap_or(0);
        if self.lines.len() >= LINES || self.handshakes >= HANDSHAKES || half_open >= HALF_OPEN || knocks >= HANDSHAKES_EACH {
            // no answer: a player's packet comes again by itself
            self.endpoint.ignore(incoming);
            return;
        }
        self.handshakes += 1;
        self.knocks.insert(name.ip(), knocks + 1);
        match self.endpoint.accept(incoming, now, &mut answer, None) {
            Ok((handle, connection)) => {
                // a new line from the same place: the old one is dead
                for old in self.lines.values_mut().filter(|l| l.name == name) {
                    old.connection.close(now, VarInt::from_u32(0), Default::default());
                    old.open = false;
                }
                self.lines.insert(handle.0, Line { connection, name, open: false, since: now });
            }
            Err(e) => {
                if let Some(t) = e.response {
                    let _ = self.socket.send_to(&answer[..t.size.min(answer.len())], t.destination);
                }
            }
        }
    }

    /// Sends one message. It may get lost; one that is too large or for a closed line is dropped.
    pub fn send(&mut self, to: SocketAddr, message: &[u8]) {
        debug_assert!(message.len() <= LARGEST, "{} bytes", message.len());
        if let Some(line) = self.lines.values_mut().find(|l| l.open && l.name == to) {
            let _ = line.connection.datagrams().send(message.to_vec().into(), true);
        }
    }

    /// Puts everything on the line that [`Server::send`] has taken.
    pub fn flush(&mut self) {
        self.drive(Instant::now(), &mut |_, _| {});
    }

    fn drive(&mut self, now: Instant, message: &mut dyn FnMut(SocketAddr, &[u8])) {
        let mut out = Vec::with_capacity(1500);
        let (endpoint, socket) = (&mut self.endpoint, &self.socket);
        self.lines.retain(|&k, line| {
            let c = &mut line.connection;
            if c.poll_timeout().is_some_and(|t| t <= now) {
                c.handle_timeout(now);
            }
            if c.is_handshaking() && now.duration_since(line.since) > HANDSHAKE_TIME {
                c.close(now, VarInt::from_u32(0), Default::default());
            }
            while let Some(event) = c.poll_endpoint_events() {
                if let Some(event) = endpoint.handle_event(ConnectionHandle(k), event) {
                    c.handle_event(event);
                }
            }
            // the last words of a player who has just left still count
            let mut known = line.open;
            while let Some(event) = c.poll() {
                match event {
                    Event::Connected => (line.open, known) = (true, true),
                    Event::ConnectionLost { .. } => line.open = false,
                    _ => {}
                }
            }
            while let Some(m) = c.datagrams().recv() {
                if known {
                    message(line.name, &m);
                }
            }
            while let Some(t) = c.poll_transmit(now, 1, &mut out) {
                let _ = socket.send_to(&out[..t.size.min(out.len())], t.destination);
                out.clear();
            }
            !c.is_drained()
        });
    }
}
