//! A shelf of things to look through: shared by the shop and the locker.
//!
//! The caller lays out its fields once per frame as `(control, rectangle)` pairs relative to the top of the
//! shelf, in rows or as a grid, and then
//! 1. calls [`Ui::move_shelf`]: wheel, and following the field that the keys have reached,
//! 2. draws inside [`Ui::on_shelf`], which cuts off what sticks out and keeps the pointer inside,
//! 3. asks [`Ui::field`] what the player did with each field and draws it, for example with
//!    [`Ui::ware_tile`].
use crate::draw::*;
use crate::motion::{glide, SLOW};
use crate::shop_art::{fitted, flat, frame_ink, ground, picture, rarity_stakes, tile_state, words};
use crate::{Cx, Ui};
use pal_core::{Vec2, Ware, WareRow, WareState};

/// Fields further out of sight than this need not be drawn; closer ones must be, so that keys can reach them.
pub(crate) const REACH: f32 = 140.0;
/// Air kept above and below the field that the keys stand on, so that the next one can be seen.
const AIR: f32 = 68.0;
const WHEEL_STEP: f32 = 52.0;
/// Radians the thing on the stand turns for one design unit of dragging.
const DRAG_TURN: f32 = 0.009;

/// Height of the strip with name and state at the foot of a tile.
const STRIP: f32 = 60.0;
const CLIPPED: f32 = 18.0;
/// How solid the ink is under the words of a tile.
const PANEL: f32 = 0.90;
/// Share of a very wide tile that its picture takes; the words have the rest.
const PICTURE_SHARE: f32 = 0.48;

/// A row that the foot of the shelf cuts fades into ink over this height.
const FOOT_FADE: f32 = 40.0;
/// Words come and go over this way at the edges of the shelf.
const WORDS_FADE: f32 = 10.0;
/// The arrow that says that the shelf goes on: size of its field, distance of its middle from the foot.
const ARROW: Vec2 = Vec2::new(40.0, 18.0);
const ARROW_BELOW: f32 = 10.0;

/// How solid the picture of a thing is that has not been earned yet.
const EARNED_PICTURE: f32 = 0.84;

/// How far a shelf is scrolled, design units.
#[derive(Clone, Copy, Default)]
pub(crate) struct Shelf {
    pub at: f32,
    to: f32,
}

/// What the player did with a field in this frame.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Touch {
    /// 0 to 1: under the pointer or reached by the keys.
    pub lit: f32,
    /// The keys stand on it.
    pub reached: bool,
    /// Clicked with the pointer.
    pub clicked: bool,
    /// Pressed with a key or a controller button.
    pub keyed: bool,
}

/// Turning a thing on the 3D stand by dragging or stick. The app adds [`Turn::angle`] to its own turning.
#[derive(Clone, Copy, Default)]
pub(crate) struct Turn {
    /// Radians, eased.
    pub angle: f32,
    to: f32,
    from: Option<f32>,
}

impl Turn {
    pub fn by(&mut self, radians: f32) {
        self.to += radians;
    }
}

impl Ui {
    pub(crate) fn move_shelf(&self, cx: &Cx, shelf: &mut Shelf, view: R, total: f32, fields: &[(u32, R)]) {
        let most = (total - view.h).max(0.0);
        if view.has(self.ptr.p) {
            shelf.to -= self.wheel * WHEEL_STEP;
        }
        let reached = fields.iter().find(|field| self.foc_vis && field.0 == self.focus);
        if let Some((_, place)) = reached {
            let (low, high) = (place.b() + AIR - view.h, place.y - AIR);
            shelf.to = shelf.to.clamp(low.min(high), high.max(low));
        }
        shelf.to = shelf.to.clamp(0.0, most);
        if self.still {
            shelf.at = shelf.to;
        } else {
            glide(&mut shelf.at, shelf.to, SLOW, cx.dt);
        }
        shelf.at = shelf.at.clamp(0.0, most);
    }

    /// Runs `draw` with everything outside `view` cut off and out of the pointer's reach, then draws the bar. While
    /// more follows below, a row that is cut fades out and an arrow stands at the foot. `fields` as in
    /// [`Ui::move_shelf`]. What is drawn asks [`Ui::in_sight`] before it writes words.
    pub(crate) fn on_shelf(
        &mut self,
        cx: &mut Cx,
        shelf: Shelf,
        view: R,
        total: f32,
        fields: &[(u32, R)],
        draw: impl FnOnce(&mut Ui, &mut Cx),
    ) {
        let pointer = self.ptr.p;
        if !view.has(pointer) {
            self.ptr.p = Vec2::splat(-1e4);
        }
        cx.p.set_scissor(Some(view));
        self.lobby.sight = Some([view.y, view.b()]);
        draw(self, cx);
        self.lobby.sight = None;
        for (_, place) in fields {
            foot(&mut cx.p, place.mv(view.x, view.y - shelf.at), view.b());
        }
        cx.p.set_scissor(None);
        self.ptr.p = pointer;
        if total > view.h {
            let share = view.h / total;
            let bar = r(view.r() - 4.0, view.y + 4.0 + shelf.at * share, 4.0, view.h * share - 8.0);
            cx.p.rect(bar, 2.0, fade(pal::TEXT, 0.30));
            let more = ((total - view.h - shelf.at) / FOOT_FADE).clamp(0.0, 1.0);
            let middle = (view.b() + ARROW_BELOW).min(cx.hh - ARROW.y * 0.5 - 4.0);
            arrow(&mut cx.p, Vec2::new(view.cx(), middle), more);
        }
    }

    /// 0 to 1: how solid words between `top` and `foot` are on the shelf that is being drawn. A line that the edge
    /// would cut is not there at all.
    pub(crate) fn in_sight(&self, top: f32, foot: f32) -> f32 {
        let Some([upper, lower]) = self.lobby.sight else { return 1.0 };
        ((top - upper).min(lower - foot) / WORDS_FADE).clamp(0.0, 1.0)
    }

    /// Pointer and keys on one field.
    pub(crate) fn field(&mut self, cx: &mut Cx, id: u32, area: R) -> Touch {
        let (lit, pressed) = self.hit(cx, id, area);
        let keyed = pressed && self.fire == id;
        Touch { lit, reached: self.foc_vis && self.focus == id, clicked: pressed && !keyed, keyed }
    }

    /// One thing as a tile: its picture on the colour of its rarity, below it name and state. A very wide tile has
    /// the picture at the left and the words beside it. The state shows a price only if there is one.
    pub(crate) fn ware_tile(&self, cx: &mut Cx, area: R, row: &WareRow, chosen: bool, fresh: bool, lit: f32) {
        let wide = area.w > area.h * 2.4;
        let (lift, grown) = if self.still { (0.0, 1.0) } else { (3.0 * lit, 1.0 + 0.05 * lit) };
        let area = area.mv(0.0, -lift);
        cx.p.shadow_cut(area, 10.0 + 8.0 * lit, 0.30, CLIPPED, Cut::Tr);
        ground(&mut cx.p, area, row.rarity, CLIPPED);
        let earned = matches!(row.state, WareState::Earned(_));
        let solid = if earned { EARNED_PICTURE } else { 1.0 };
        if wide {
            let field = r(area.x + 12.0, area.y + 10.0, area.w * PICTURE_SHARE - 24.0, area.h - 20.0);
            picture(&mut cx.p, grown_field(field, row, area.b(), grown), row, solid);
            let left = area.x + area.w * PICTURE_SHARE;
            let panel = r(left, area.y, area.r() - left, area.h);
            cx.p.shape(panel, Bx { cut: CLIPPED, ..flat(fade(pal::INK, PANEL)) });
            wide_words(&mut cx.p, r(panel.x + 22.0, panel.y, panel.w - 40.0, panel.h), row);
        } else {
            let field = r(area.x + 8.0, area.y + 10.0, area.w - 16.0, area.h - STRIP - 14.0);
            picture(&mut cx.p, grown_field(field, row, area.b() - STRIP, grown), row, solid);
            let strip = r(area.x, area.b() - STRIP, area.w, STRIP);
            cx.p.rect(strip, 0.0, fade(pal::INK, PANEL));
            let alpha = cx.p.alpha;
            cx.p.alpha = alpha * self.in_sight(strip.y + 6.0, strip.b() - WORDS_FADE);
            let name = T::label(20.0).col(if earned { fade(pal::TEXT, 0.80) } else { pal::CHALK });
            let name = fitted(&cx.p, name, strip.w - 24.0, &row.name);
            cx.p.textc(name, strip.x + 12.0, strip.y + 19.0, &row.name);
            tile_state(&mut cx.p, strip.x + 12.0, strip.y + 42.0, row, 1.0);
            cx.p.alpha = alpha;
        }
        rarity_stakes(&mut cx.p, area, row.rarity, false);
        if fresh {
            // clear of the clipped corner, and on the picture's side of a wide tile
            let right = if wide { area.x + area.w * PICTURE_SHARE - 10.0 } else { area.r() - CLIPPED - 4.0 };
            cx.p.plate(right, area.y + 20.0, 22.0, 1.0, "New");
        }
        if chosen || lit > 0.01 {
            let line = if chosen { pal::CORAL } else { fade(pal::CHALK, 0.85 * lit) };
            let border = if chosen { 4.0 } else { 2.0 };
            if chosen {
                frame_ink(&mut cx.p, area, CLIPPED);
            }
            cx.p.shape(area.grow(1.5), Bx { cut: CLIPPED, border, ..flat(line) });
        }
    }

    /// Dragging in `area` turns the thing that stands there. `id` is a control of its own for the drag.
    pub(crate) fn turn_by_hand(&mut self, cx: &Cx, id: u32, area: R, turn: &mut Turn) {
        if area.has(self.ptr.p) && self.held == 0 && self.ptr.press {
            self.held = id;
            turn.from = Some(self.ptr.p.x);
        }
        if !self.ptr.down {
            turn.from = None;
        }
        if let Some(from) = turn.from {
            turn.to += (self.ptr.p.x - from) * DRAG_TURN;
            turn.from = Some(self.ptr.p.x);
        }
        // `glide` lands within 0.02, which is a visible step for an angle: approach without landing
        let share = if self.still { 1.0 } else { 1.0 - (-cx.dt * 14.0).exp() };
        turn.angle += (turn.to - turn.angle) * share;
    }
}

/// Darkens the lower end of a field that the foot of the shelf cuts. Nothing on a field that fits exactly.
fn foot(p: &mut Painter, field: R, edge: f32) {
    let cut = (edge - field.y).min(field.b() - edge);
    if cut <= 0.0 {
        return;
    }
    let solid = (cut / FOOT_FADE).min(1.0);
    let top = field.y.max(edge - FOOT_FADE);
    p.vgrad(r(field.x, top, field.w, edge - top), fade(pal::INK, 0.0), fade(pal::INK, 0.94 * solid));
}

/// A small arrow downwards on ink, `solid` from 0 to 1.
fn arrow(p: &mut Painter, middle: Vec2, solid: f32) {
    if solid <= 0.0 {
        return;
    }
    let plate = r(middle.x - ARROW.x * 0.5, middle.y - ARROW.y * 0.5, ARROW.x, ARROW.y);
    p.shape(plate, Bx { cut: 6.0, ..flat(fade(pal::INK, 0.92 * solid)) });
    let (wide, high) = (7.0, 3.5);
    let tip = Vec2::new(middle.x, middle.y + high);
    for side in [-1.0, 1.0] {
        p.line(Vec2::new(middle.x + side * wide, middle.y - high), tip, 2.4, fade(pal::CHALK, solid));
    }
}

/// Name, kind, sentence and state on the panel of a wide tile.
fn wide_words(p: &mut Painter, area: R, row: &WareRow) {
    let kind = T::label(18.0).col(fade(pal::TEXT, 0.84));
    p.textc(kind, area.x, area.y + area.h * 0.17, words(row.ware).kind);
    let name = fitted(p, T::label(38.0).col(pal::CHALK), area.w, &row.name);
    p.textc(name, area.x, area.y + area.h * 0.33, &row.name);
    p.wrap(T::ui(17.0).col(fade(pal::TEXT, 0.94)), area.x, area.y + area.h * 0.51, area.w, 22.0, &row.line);
    tile_state(p, area.x, area.b() - 36.0, row, 1.25);
}

/// The field of a picture, `grown` under the pointer. A person stands on `edge`, everything else floats.
fn grown_field(field: R, row: &WareRow, edge: f32, grown: f32) -> R {
    if !matches!(row.ware, Ware::Outfit(_)) {
        return field.scale(grown);
    }
    let (wide, high) = (field.w * grown, (edge - field.y) * grown);
    r(field.cx() - wide * 0.5, edge - high, wide, high)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_the_edge_would_cut_is_not_there() {
        let (mut ui, _) = Ui::new();
        assert_eq!(ui.in_sight(0.0, 1.0), 1.0, "outside a shelf nothing is hidden");
        ui.lobby.sight = Some([100.0, 500.0]);
        assert_eq!(ui.in_sight(300.0, 320.0), 1.0);
        for (top, foot) in [(490.0, 510.0), (480.0, 500.0), (90.0, 110.0), (520.0, 540.0)] {
            assert_eq!(ui.in_sight(top, foot), 0.0, "{top} to {foot}");
        }
        assert!((0.4..0.6).contains(&ui.in_sight(475.0, 495.0)));
    }
}
