//! The way to a server: plain UDP on this machine, the encrypted line everywhere else. Whoever has no keys cannot leave the machine.
use crate::{udp::UdpLink, Link};
use pal_line::keys::{Pair, Public};
use std::{io::Result, net::SocketAddr};

/// Where a server listens, and what is needed to be let in.
#[derive(Clone, Debug)]
pub struct Place {
    pub at: SocketAddr,
    pub keys: Option<Keys>,
}

/// The server's public key and tonight's key. Both come from the address that starts the server, and only for an invitation.
#[derive(Clone, Debug)]
pub struct Keys {
    pub server: Public,
    pub tonight: Pair,
}

impl From<SocketAddr> for Place {
    fn from(at: SocketAddr) -> Place {
        Place { at, keys: None }
    }
}

pub enum Road {
    /// The server is not up yet. What is sent is lost.
    Nowhere,
    Here(UdpLink),
    Line(pal_line::Client),
}

impl Road {
    pub fn to(place: &Place) -> Result<Road> {
        match &place.keys {
            Some(k) => pal_line::Client::open(place.at, &k.server, &k.tonight).map(Road::Line),
            None => UdpLink::to(place.at).map(Road::Here),
        }
    }
}

/// While the line is still opening, what is sent is lost. The protocol repeats itself anyway.
impl Link for Road {
    fn send(&mut self, packet: &[u8]) {
        match self {
            Road::Nowhere => {}
            Road::Here(link) => link.send(packet),
            Road::Line(line) => line.send(packet),
        }
    }

    fn recv(&mut self) -> Option<Vec<u8>> {
        match self {
            Road::Nowhere => None,
            Road::Here(link) => link.recv(),
            Road::Line(line) => line.receive(),
        }
    }
}
