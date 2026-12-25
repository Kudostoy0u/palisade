//! The trails of a falling player on the tiles of the Locker: a stroke of what the trail is made of, in its colours, rising across the
//! tile. How they look in the air stands in `pal_fx/src/trail.rs`; whoever changes one changes the other.
use crate::draw::*;
use pal_core::{vec2, Vec2};

/// Pieces of a trail; the later ones lie nearer to its bright head. Few and large: a tile is small.
const PIECES: usize = 11;
/// Half the width of the stroke at its tail, against the height of the field.
const SPREAD: f32 = 0.22;
/// Two steps that never line up, so that the pieces look thrown and yet stand the same in every frame.
const SCATTER: f32 = 0.618_034;
const SECOND_SCATTER: f32 = 0.414_214;
/// How much wider the dark edge is than the piece, and how wide the light core in it.
const EDGE: f32 = 1.45;
const CORE: f32 = 0.36;

/// What a piece is made of: its edge, its own colour, its core. The edge keeps it apart from the colour of any tile.
struct Paint {
    edge: u32,
    body: u32,
    core: u32,
}

const CORAL_DASH: Paint = Paint { edge: 0x5E1A14, body: 0xFF6B4A, core: 0xFFE0D2 };
const CRIMSON_SEED: Paint = Paint { edge: 0x4A0614, body: 0xE02742, core: 0xFFC2CA };
const BRASS_SPARK: Paint = Paint { edge: 0x4E2406, body: 0xFFAE12, core: 0xFFF3C4 };
const WHITE_STREAK: u32 = 0xF6F8FA;

/// Draws the trail with this id into `field`; false: there is none of that name.
pub(super) fn draw(p: &mut Painter, field: R, id: &str, alpha: f32) -> bool {
    // the widest piece at the tail stays on the tile
    let tail = vec2(field.x + field.w * 0.24, field.b() - field.h * 0.24);
    let head = vec2(field.r() - field.w * 0.13, field.y + field.h * 0.18);
    let way = (head - tail).normalize_or(Vec2::X);
    let across = vec2(-way.y, way.x);
    let unit = field.h;
    if id == "trail.3" {
        for side in [-1.0, 1.0] {
            let shift = across * side * unit * 0.13;
            p.line2(tail + shift, head + shift, unit * 0.045, fade(hex(WHITE_STREAK), 0.0), fade(hex(WHITE_STREAK), alpha));
        }
        return true;
    }
    for piece in 0..PIECES {
        let along = (piece as f32 + 0.5) / PIECES as f32;
        let thrown = (piece as f32 * SCATTER).fract() * 2.0 - 1.0;
        let turned = (piece as f32 * SECOND_SCATTER).fract();
        let at = tail.lerp(head, along) + across * thrown * unit * SPREAD * (1.0 - 0.6 * along);
        let strength = alpha * (0.65 + 0.35 * along);
        // small at the tail, large at the head
        let size = unit * (0.55 + 0.45 * along);
        match id {
            "trail.0" => {
                let half = (way * 0.9 + across * 0.35).normalize_or(way) * size * (0.095 + 0.045 * turned);
                stroke(p, at, half, size * 0.055, &CORAL_DASH, strength);
            }
            "trail.1" => {
                let turn = turned * std::f32::consts::TAU;
                for (grown, col) in layers(&CRIMSON_SEED) {
                    seed(p, at, Vec2::from_angle(turn) * size * 0.100 * grown, 0.48, fade(hex(col), strength));
                }
            }
            "trail.2" => {
                let long = (way + across * thrown * 0.5).normalize_or(way) * size * (0.110 + 0.080 * turned);
                for (grown, col) in layers(&BRASS_SPARK) {
                    seed(p, at, long * grown.min(1.2), 0.24 * grown, fade(hex(col), strength));
                }
            }
            _ => return false,
        }
    }
    true
}

/// Edge, colour and core of a piece, from the lowest to the highest, each with its size.
fn layers(paint: &Paint) -> [(f32, u32); 3] {
    [(EDGE, paint.edge), (1.0, paint.body), (CORE, paint.core)]
}

/// A short stroke through `middle`, `half` to either side of it.
fn stroke(p: &mut Painter, middle: Vec2, half: Vec2, thick: f32, paint: &Paint, alpha: f32) {
    let way = half.normalize_or(Vec2::X);
    for (grown, col) in layers(paint) {
        // the edge is as wide at the ends as along the sides
        let reach = half + way * thick * (grown - 1.0) * 0.5;
        p.line(middle - reach, middle + reach, thick * grown, fade(hex(col), alpha));
    }
}

/// A pointed leaf shape around `middle`, `long` to its point; `slim` = half its width against its half length.
fn seed(p: &mut Painter, middle: Vec2, long: Vec2, slim: f32, col: Col) {
    let wide = vec2(-long.y, long.x) * slim;
    p.poly(&[middle - long, middle - long * 0.2 + wide, middle + long, middle - long * 0.2 - wide], col);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the tile of every trail there is a stroke, and nothing of it beside the tile.
    #[test]
    fn a_trail_stays_on_its_tile() {
        let field = r(100.0, 50.0, 136.0, 132.0);
        let ((font, _), (sheet, _)) = (crate::font::build(), crate::icons::build());
        for id in ["trail.0", "trail.1", "trail.2", "trail.3"] {
            let mut out = pal_core::scene::UiDrawList::default();
            assert!(draw(&mut Painter::new(&mut out, &font, &sheet, 1.0), field, id, 1.0), "{id}");
            assert!(!out.verts.is_empty(), "{id}");
            for at in out.verts.iter().map(|vertex| vertex.pos) {
                let inside = at[0] > field.x - 1.0 && at[0] < field.r() + 1.0 && at[1] > field.y - 1.0 && at[1] < field.b() + 1.0;
                assert!(inside, "{id}: {at:?}");
            }
        }
        let mut out = pal_core::scene::UiDrawList::default();
        assert!(!draw(&mut Painter::new(&mut out, &font, &sheet, 1.0), field, "trail.none", 1.0));
    }
}
