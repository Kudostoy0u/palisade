//! N9: all finished outfits, evenly, and the player's own on nobody else.
mod common;
use common::*;
use pal_sim::*;
use std::sync::Arc;

fn worn(own: u8, finished: u8, bots: u32, seed: u64) -> Vec<u8> {
    let r = reg();
    let mut s = Sim::new(Arc::new(world(&r, false)), &r, &SimConfig { seed, bots, ground_start: true });
    s.dress(own, finished, seed);
    s.actors.iter().map(|a| a.outfit).collect()
}

#[test]
fn every_finished_outfit_evenly_and_the_own_one_once() {
    for finished in [1u8, 2, 4, 10, 24] {
        for own in [0, finished - 1] {
            for seed in 0..4 {
                let w = worn(own, finished, 49, seed);
                let count = |o: u8| w.iter().filter(|x| **x == o).count();
                assert_eq!(w[0], own);
                if finished == 1 {
                    assert_eq!(count(0), 50);
                    continue;
                }
                assert_eq!(count(own), 1, "{finished} outfits, own {own}: {w:?}");
                let n: Vec<usize> = (0..finished).filter(|o| *o != own).map(count).collect();
                let (lo, hi) = (n.iter().min().unwrap(), n.iter().max().unwrap());
                assert!(*lo > 0 && hi - lo <= 1 && n.iter().sum::<usize>() == 49, "{finished} outfits, own {own}: {n:?}");
            }
        }
    }
    assert_eq!(worn(1, 4, 49, 3), worn(1, 4, 49, 3), "same seed, same clothes");
    assert_ne!(worn(1, 4, 49, 3), worn(1, 4, 49, 4), "another match, another order");
}

/// Old replays stay comparable: dressing draws nothing from the generator of the match.
#[test]
fn dressing_leaves_the_match_alone() {
    let r = reg();
    let w = Arc::new(world(&r, true));
    let new = || Sim::new(w.clone(), &r, &SimConfig { seed: 9, bots: 20, ground_start: true });
    let (mut a, mut b) = (new(), new());
    b.dress(2, 4, 9);
    assert_eq!(a.rng.u32(), b.rng.u32());
    assert!(a.actors.iter().zip(&b.actors).all(|(x, y)| x.mv.pos == y.mv.pos));
    // a number that does not exist does no harm
    b.dress(200, 0, 9);
    assert!(b.actors.iter().all(|a| a.outfit == 0));
}
