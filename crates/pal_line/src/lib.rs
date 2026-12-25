//! The encrypted line between a player and the server over the internet: QUIC (`quinn-proto`) with TLS 1.3 (`rustls`, `ring`).
//! Knows nothing about the game. It carries single messages of up to [`LARGEST`] bytes that may get lost, like UDP; the game's protocol expects that.
//!
//! Who may talk to whom is settled by two keys, see [`keys`]:
//! * The server makes a key pair at every start. The player gets the public half from the address that starts the server, and accepts no other server.
//! * The server also makes tonight's key and hands it to that address, which gives it only to invited players. The server accepts nobody without it.
//!
//! Nobody is answered with more than he sent before his address is proved: the first answer is always a "Retry", smaller than the question.
//! There is no cryptography of our own here; this crate only says which keys count and drives the two libraries with plain sockets.

//!
//! A Mac program built without the feature `mac_line` has none of it: `off.rs` stands in, opens nothing and says why. It never falls back to an
//! open line. [`READY`] tells which of the two this is.

/// The real line: everywhere but on a Mac without the feature.
macro_rules! line {
    ($($item:item)*) => { $(#[cfg(any(not(target_os = "macos"), feature = "mac_line"))] $item)* };
}
line! {
    mod client;
    pub mod keys;
    mod server;
    mod settings;
    mod steady;
    pub use client::{Client, State};
    pub use server::Server;
}

#[cfg(all(target_os = "macos", not(feature = "mac_line")))]
mod off;
#[cfg(all(target_os = "macos", not(feature = "mac_line")))]
pub use off::{keys, Client, Server, State};

/// Whether this program can open an encrypted line at all.
pub const READY: bool = cfg!(any(not(target_os = "macos"), feature = "mac_line"));

/// The largest message in bytes. Fits into 1200 bytes with everything QUIC adds, and every way through the internet carries that much.
pub const LARGEST: usize = 1150;
