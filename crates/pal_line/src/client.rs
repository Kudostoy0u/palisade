//! A player's end of the line.
use crate::keys::{Pair, Public};
use crate::{settings, LARGEST};
use quinn_proto::{Connection, ConnectionHandle, DatagramEvent, Endpoint, EndpointConfig, Event, VarInt};
use std::io::{Error, ErrorKind, Result};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// both sides are proving who they are
    Opening,
    Open,
    /// for good, with the reason in the library's words (for the log, not for the player)
    Closed(String),
}

/// Works on every call; there is no thread behind it. Call [`Client::receive`] every frame, also while nothing is expected.
pub struct Client {
    socket: UdpSocket,
    endpoint: Endpoint,
    handle: ConnectionHandle,
    connection: Connection,
    state: State,
}

impl Client {
    /// Begins to open a line to `at`. `server` and `tonight` come from the address that starts the server.
    pub fn open(at: SocketAddr, server: &Public, tonight: &Pair) -> Result<Client> {
        let any: SocketAddr = if at.is_ipv4() { (Ipv4Addr::UNSPECIFIED, 0).into() } else { (Ipv6Addr::UNSPECIFIED, 0).into() };
        Client::open_from(any, at, server, tonight)
    }

    /// The same from a given address of this computer.
    pub fn open_from(from: SocketAddr, at: SocketAddr, server: &Public, tonight: &Pair) -> Result<Client> {
        let config = settings::client(server, tonight).map_err(Error::other)?;
        let socket = UdpSocket::bind(from)?;
        socket.connect(at)?;
        socket.set_nonblocking(true)?;
        let mut endpoint = Endpoint::new(Arc::new(EndpointConfig::default()), None, false, None);
        let (handle, connection) = endpoint.connect(Instant::now(), config, at, settings::NAME).map_err(Error::other)?;
        let mut client = Client { socket, endpoint, handle, connection, state: State::Opening };
        client.drive();
        Ok(client)
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Round trip of the line as QUIC measures it.
    pub fn round_trip(&self) -> std::time::Duration {
        self.connection.rtt()
    }

    /// Sends one message at once. It may get lost; before the line is open it is dropped.
    pub fn send(&mut self, message: &[u8]) {
        debug_assert!(message.len() <= LARGEST, "{} bytes", message.len());
        if self.state == State::Open {
            let _ = self.connection.datagrams().send(message.to_vec().into(), true);
            self.drive();
        }
    }

    /// The next message, if there is one.
    pub fn receive(&mut self) -> Option<Vec<u8>> {
        if let Some(m) = self.connection.datagrams().recv() {
            return Some(m.to_vec());
        }
        self.listen();
        self.drive();
        self.connection.datagrams().recv().map(|m| m.to_vec())
    }

    fn listen(&mut self) {
        let now = Instant::now();
        let mut packet = [0u8; 2048];
        for _ in 0..256 {
            let n = match self.socket.recv(&mut packet) {
                Ok(n) => n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => continue, // "nobody listens there" arrives as an error of the socket; QUIC tries again by itself
            };
            let mut answer = Vec::new();
            let Ok(from) = self.socket.peer_addr() else { break };
            if let Some(DatagramEvent::ConnectionEvent(_, event)) = self.endpoint.handle(now, from, None, None, packet[..n].into(), &mut answer) {
                self.connection.handle_event(event);
            }
        }
    }

    fn drive(&mut self) {
        let now = Instant::now();
        let c = &mut self.connection;
        if c.poll_timeout().is_some_and(|t| t <= now) {
            c.handle_timeout(now);
        }
        while let Some(event) = c.poll_endpoint_events() {
            if let Some(event) = self.endpoint.handle_event(self.handle, event) {
                c.handle_event(event);
            }
        }
        while let Some(event) = c.poll() {
            match event {
                Event::Connected => self.state = State::Open,
                Event::ConnectionLost { reason } => self.state = State::Closed(reason.to_string()),
                _ => {}
            }
        }
        let mut out = Vec::with_capacity(1500);
        while let Some(t) = c.poll_transmit(now, 1, &mut out) {
            let _ = self.socket.send(&out[..t.size.min(out.len())]);
            out.clear();
        }
    }
}

/// Tells the server, so that it does not have to wait for silence.
impl Drop for Client {
    fn drop(&mut self) {
        self.connection.close(Instant::now(), VarInt::from_u32(0), Default::default());
        self.drive();
    }
}
