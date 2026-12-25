//! Supply crates on both maps: the picture of the crate from the item sheet, with its own dark rim.

use crate::{draw::*, icons::Icon, *};
use pal_core::item_atlas::{self, Mark};

/// Side of the picture on the opened map, on the small one and in the notes beside the map, design units.
pub(crate) const ON_CHART: f32 = 28.0;
pub(crate) const ON_MINIMAP: f32 = 18.0;
pub(crate) const IN_NOTES: f32 = 22.0;
/// Radius of the light ground behind the picture, as a share of its side, and the dark edge around it, design units.
const GROUND: f32 = 0.54;
const EDGE: f32 = 1.5;

/// One crate around `at`. Without the baked sheet the drawn locker stands in for it.
pub(crate) fn draw(p: &mut Painter, at: Vec2, size: f32) {
    if !at.is_finite() {
        return;
    }
    if !p.sheet2 {
        p.icon_w(Icon::Locker, at, size, pal::AMBER);
        return;
    }
    // light ground, or the brown crate passes for one of the drawn houses; the dark edge outside it holds it on snow
    p.disc(at, size * GROUND + EDGE, 0.0, 1.0, fade(pal::DEEP, 0.92));
    p.disc(at, size * GROUND, 0.0, 0.6, pal::CHALK);
    let place = r(at.x - size * 0.5, at.y - size * 0.5, size, size);
    p.image(UiTex::Items, place, item_atlas::uv(item_atlas::mark(Mark::SupplyCrate)), pal::WHITE);
}
