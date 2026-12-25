//! The circle after the next one, for whoever stands at the Squall Table: a thin dashed ring on both maps.
//!
//! It must not be taken for the next circle, which is a full pale line: this one is dashed and lilac, a colour
//! that neither the island nor another line on the map has.

use crate::{draw::*, *};
use std::f32::consts::TAU;

/// Length of a dash with its gap, design units, and the part of it that is drawn.
const DASH: f32 = 15.0;
const DRAWN: f32 = 0.60;
/// Width of the line and of the dark edge under it, design units on the large map.
const LINE: f32 = 2.4;
const EDGE: f32 = 4.8;
const LILAC: u32 = 0xF2B4FF;
/// On the small map the lines never get thinner than this share of it.
const SMALLEST: f32 = 0.85;

/// `size` is the scale of lines on this map, 1 on the large one.
pub(crate) fn draw(p: &mut Painter, centre: Vec2, radius: f32, size: f32) {
    if !(centre.is_finite() && radius.is_finite() && radius > 1.0) {
        return;
    }
    let size = size.max(SMALLEST);
    let count = (TAU * radius / DASH).clamp(16.0, 120.0) as usize;
    let step = TAU / count as f32;
    for (width, colour) in [(EDGE, fade(pal::DEEP, 0.62)), (LINE, hex(LILAC))] {
        for dash in 0..count {
            let from = dash as f32 * step;
            p.arc(centre, radius, width * size, from, from + step * DRAWN, 4, |_| colour);
        }
    }
}
