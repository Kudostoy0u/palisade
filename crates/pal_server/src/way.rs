//! How packets get in and out of the server.
use std::io::{ErrorKind, Result};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

pub enum Way {
    /// Plain UDP. Listens on 127.0.0.1 only, so nothing of it ever leaves the machine.
    Here(UdpSocket),
    /// The encrypted line: the only way in from outside.
    Line(pal_line::Server),
    /// No way in at all: invented players inside this program, see [`crate::crowd`].
    Within(Box<crate::crowd::Crowd>),
}

impl Way {
    pub fn here(port: u16) -> Result<Way> {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, port))?;
        socket.set_nonblocking(true)?;
        Ok(Way::Here(socket))
    }

    /// Everything that has arrived, with the address it came from.
    pub fn receive(&mut self, mut each: impl FnMut(SocketAddr, &[u8])) {
        match self {
            Way::Line(line) => line.receive(each),
            Way::Within(crowd) => crowd.receive(each),
            Way::Here(socket) => {
                let mut packet = [0u8; 2048];
                for _ in 0..4096 {
                    match socket.recv_from(&mut packet) {
                        Ok((n, from)) => each(from, &packet[..n]),
                        Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                        Err(_) => {}
                    }
                }
            }
        }
    }

    /// A packet that cannot be sent is a lost packet; the protocol expects those.
    pub fn send(&mut self, packets: impl Iterator<Item = (SocketAddr, Vec<u8>)>) {
        match self {
            Way::Line(line) => {
                packets.for_each(|(to, packet)| line.send(to, &packet));
                line.flush();
            }
            Way::Within(crowd) => crowd.send(packets),
            Way::Here(socket) => packets.for_each(|(to, packet)| {
                let _ = socket.send_to(&packet, to);
            }),
        }
    }
}
