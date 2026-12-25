//! Stands in for the encrypted line in a Mac program that was built without it (feature `mac_line`).
//!
//! The same names as the real thing, but there can be no key, and so no client and no server either: whoever asks for one is told why. Nothing is
//! ever sent without encryption instead. The types hold a value that cannot exist, so the compiler knows that the rest is never run.
use std::convert::Infallible;
use std::io::{Error, ErrorKind, Result};
use std::net::SocketAddr;
use std::time::Duration;

use keys::{Pair, Public};

fn missing<T>() -> Result<T> {
    Err(Error::new(ErrorKind::Unsupported, "this build has no encrypted line (pal_line, feature mac_line)"))
}

pub mod keys {
    use super::Infallible;

    /// Why there is no key: this build cannot use one.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct NoKey;

    impl std::fmt::Display for NoKey {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("this build cannot use keys")
        }
    }

    #[derive(Clone, Debug)]
    pub struct Pair {
        never: Infallible,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Public {
        never: Infallible,
    }

    impl Pair {
        pub fn new() -> Result<Pair, NoKey> {
            Err(NoKey)
        }

        pub fn from_text(_: &str) -> Result<Pair, NoKey> {
            Err(NoKey)
        }

        pub fn secret_text(&self) -> &str {
            match self.never {}
        }

        pub fn public(&self) -> &Public {
            match self.never {}
        }
    }

    impl Public {
        pub fn from_text(_: &str) -> Result<Public, NoKey> {
            Err(NoKey)
        }

        pub fn text(&self) -> String {
            match self.never {}
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Opening,
    Open,
    Closed(String),
}

pub struct Client {
    never: Infallible,
}

impl Client {
    pub fn open(_: SocketAddr, _: &Public, _: &Pair) -> Result<Client> {
        missing()
    }

    pub fn open_from(_: SocketAddr, _: SocketAddr, _: &Public, _: &Pair) -> Result<Client> {
        missing()
    }

    pub fn state(&self) -> &State {
        match self.never {}
    }

    pub fn round_trip(&self) -> Duration {
        match self.never {}
    }

    pub fn send(&mut self, _: &[u8]) {
        match self.never {}
    }

    pub fn receive(&mut self) -> Option<Vec<u8>> {
        match self.never {}
    }
}

pub struct Server {
    never: Infallible,
}

impl Server {
    pub fn open(_: SocketAddr, _: &Pair, _: &Public) -> Result<Server> {
        missing()
    }

    pub fn address(&self) -> Result<SocketAddr> {
        match self.never {}
    }

    pub fn open_lines(&self) -> usize {
        match self.never {}
    }

    pub fn receive(&mut self, _: impl FnMut(SocketAddr, &[u8])) {
        match self.never {}
    }

    pub fn send(&mut self, _: SocketAddr, _: &[u8]) {
        match self.never {}
    }

    pub fn flush(&mut self) {
        match self.never {}
    }
}
