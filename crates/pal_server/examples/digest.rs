//! Fingerprint of whole AI matches: the same before and after a change means that offline play did not change by a bit.
use pal_server::{host::Host, island};
fn main() {
    let isl = island::build(1); for seed in [7u64, 8] { let mut h = Host::new(&isl, seed, 50, 0, 0.5, false); let mut x = 0xcbf2_9ce4_8422_2325u64; let mut u = |v: u64| { x = (x ^ v).wrapping_mul(0x0000_0100_0000_01B3); x ^= x >> 31 };
        for t in 0..60 * 420u64 { h.think(); h.step(); u(h.sim.events.len() as u64); h.sim.events.clear();
            if t % 30 == 0 { for a in &h.sim.actors { for f in [a.mv.pos.x, a.mv.pos.y, a.mv.pos.z, a.health, a.shield, a.recoil.y, a.bloom] { u(f.to_bits() as u64) } } let mut k: Vec<_> = h.sim.build.pieces.values().map(|p| (p.id, p.mask, p.hp.to_bits())).collect(); k.sort(); for p in k { u(p.0 as u64); u(p.1 as u64); u(p.2 as u64) } u(h.sim.pickups.len() as u64); u(h.sim.rng.clone().u32() as u64) } }
        println!("seed {seed}: {x:016x} alive {} pieces {}", h.sim.alive(), h.sim.build.pieces.len()); }
}
