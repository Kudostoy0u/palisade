//! What somebody wears besides the outfit. One value for everybody who draws or sends a player: the match, the lobby, later online play.

/// In every field `None` comes with the outfit, `Some(0)` is the plain one (stock pickaxe, stock glider, empty back, no trail) and
/// `Some(n)` the n-th of its list, counted from 1. The lists are only ever added to at the end:
/// `connect::wardrobe` in the app (back pieces, pickaxes), `pal_gear::gliders`, `pal_fx` (trails).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Wear {
    pub back: Option<u8>,
    pub pickaxe: Option<u8>,
    pub glider: Option<u8>,
    pub trail: Option<u8>,
    /// Colours of the outfit, from `colourway::ways`; none and 0 = as made.
    pub colours: Option<u8>,
    /// Skin and hair, from `colourway::PEOPLE`; 0 = the person the outfit was made with.
    pub person: u8,
}
