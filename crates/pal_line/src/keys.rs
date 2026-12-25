//! Keys as text, for the file the server writes at its start and for the answer that invites a player.
use ring::rand::SystemRandom;
use ring::signature::Ed25519KeyPair;
use rustls::crypto::ring::sign::any_eddsa_type;
use rustls::pki_types::{PrivatePkcs8KeyDer, SubjectPublicKeyInfoDer};
use rustls::sign::SigningKey;
use std::sync::Arc;

/// Longest text that is even looked at.
const LONGEST: usize = 400;

/// Why there is no key: the system gave no random numbers, or the text is not a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoKey;

impl std::fmt::Display for NoKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("not a usable key")
    }
}

/// A key pair. Its text is a secret.
#[derive(Clone)]
pub struct Pair {
    text: String,
    pub(crate) signer: Arc<dyn SigningKey>,
    public: Public,
}

/// The half that everybody may know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Public(pub(crate) SubjectPublicKeyInfoDer<'static>);

impl Pair {
    /// A fresh one from the system's random numbers.
    pub fn new() -> Result<Pair, NoKey> {
        let made = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).map_err(|_| NoKey)?;
        Pair::from_bytes(made.as_ref())
    }

    pub fn from_text(text: &str) -> Result<Pair, NoKey> {
        Pair::from_bytes(&from_hex(text)?)
    }

    fn from_bytes(bytes: &[u8]) -> Result<Pair, NoKey> {
        let signer = any_eddsa_type(&PrivatePkcs8KeyDer::from(bytes)).map_err(|_| NoKey)?;
        let public = Public(signer.public_key().ok_or(NoKey)?.into_owned());
        Ok(Pair { text: hex(bytes), signer, public })
    }

    /// The secret as text. Never into a log.
    pub fn secret_text(&self) -> &str {
        &self.text
    }

    pub fn public(&self) -> &Public {
        &self.public
    }
}

/// Shows the public half only, so that no secret gets into a log by accident.
impl std::fmt::Debug for Pair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pair({})", self.public.text())
    }
}

impl Public {
    pub fn text(&self) -> String {
        hex(self.0.as_ref())
    }

    pub fn from_text(text: &str) -> Result<Public, NoKey> {
        let bytes = from_hex(text)?;
        // what stands before the 32 bytes of every Ed25519 key, RFC 8410
        const HEAD: [u8; 12] = [0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];
        if bytes.len() == HEAD.len() + 32 && bytes.starts_with(&HEAD) {
            Ok(Public(SubjectPublicKeyInfoDer::from(bytes)))
        } else {
            Err(NoKey)
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(text: &str) -> Result<Vec<u8>, NoKey> {
    let text = text.trim().as_bytes();
    if text.is_empty() || text.len() > LONGEST || text.len() % 2 != 0 {
        return Err(NoKey);
    }
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    text.chunks_exact(2)
        .map(|pair| Some(digit(pair[0])? << 4 | digit(pair[1])?))
        .collect::<Option<Vec<u8>>>()
        .ok_or(NoKey)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_survive_as_text() {
        let pair = Pair::new().unwrap();
        assert_eq!(Pair::from_text(pair.secret_text()).unwrap().public(), pair.public());
        assert_eq!(&Public::from_text(&pair.public().text()).unwrap(), pair.public());
        assert_ne!(Pair::new().unwrap().public(), pair.public());
    }

    #[test]
    fn other_text_is_no_key() {
        let pair = Pair::new().unwrap();
        let (secret, public) = (pair.secret_text().to_string(), pair.public().text());
        for bad in ["", "0", "zz", "00", &public[2..], &secret[..secret.len() - 2], &"0".repeat(4000), "\u{e4}\u{e4}"] {
            assert!(Pair::from_text(bad).is_err(), "{bad}");
            assert!(Public::from_text(bad).is_err(), "{bad}");
        }
        assert!(Public::from_text(&secret).is_err());
        assert!(Pair::from_text(&public).is_err());
    }

    #[test]
    fn a_log_never_shows_the_secret() {
        let pair = Pair::new().unwrap();
        let shown = format!("{pair:?}");
        // the seed is the middle of the secret text; no 16 digits of it may appear
        let secret = pair.secret_text();
        assert!((32..80).all(|k| !shown.contains(&secret[k..k + 16])));
    }
}
