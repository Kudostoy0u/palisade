//! Who wears what.
use crate::*;

impl Sim {
    /// Dress everybody for the match: actor 0 in `own`, the others evenly in the rest of the first `finished` outfits, dealt out by the match
    /// seed. Nobody else wears `own`, unless it is the only one. The simulation does not know which outfits are finished, so the caller
    /// says. Call it once after `new`; it draws nothing from the generator of the match.
    pub fn dress(&mut self, own: u8, finished: u8, seed: u64) {
        let finished = finished.max(1);
        let own = own % finished;
        let mut deck: Vec<u8> = (0..finished).filter(|o| *o != own).collect();
        if deck.is_empty() {
            deck.push(own);
        }
        let mut rng = math::Rng::new(seed ^ 0x4452_4553_53);
        for (i, a) in self.actors.iter_mut().enumerate() {
            if i == 0 {
                a.outfit = own;
                continue;
            }
            // every outfit once in a new order, then all of them again: the numbers differ by one at most
            let k = (i - 1) % deck.len();
            let j = k + rng.below(deck.len() - k);
            deck.swap(k, j);
            a.outfit = deck[k];
        }
    }
}
