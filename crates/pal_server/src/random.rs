//! Random numbers for what must not be guessed: keys of places, codes of parties. From the system; never from a generator whose next number follows from the last one.
use std::io::Read;

/// None only if the system has none to give: then nobody may be let in.
pub fn random() -> Option<u64> { let mut b = [0u8; 8]; std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).ok()?; Some(u64::from_le_bytes(b)) }

/// Where keys come from: the system, or for tests a list that is the same every time.
pub enum Source { System, Test(pal_core::math::Rng) }
impl Source { pub fn next(&mut self) -> Option<u64> { match self { Source::System => random(), Source::Test(r) => Some((r.u32() as u64) << 32 | r.u32() as u64) } } }
