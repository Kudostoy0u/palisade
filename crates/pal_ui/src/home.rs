//! The places of the team on the home screen: a plate at the feet of every figure, and a pegged-out patch
//! of ground where nobody stands. The figures themselves are part of the 3D picture; the application says
//! where they stand (`PlaceView::feet`), so plate and figure can never drift apart.
use crate::draw::*;
use crate::icons::Icon;
use crate::{Cx, Ui};
use pal_core::{vec2, vec3, Fill, HomeAct, PlaceKind, PlaceView, SocialAct, UiAction, Vec2, Vec3};

/// Place 1 to 4: a colour, and always as many stakes, so that nobody has to tell colours apart.
pub(crate) use crate::team::PLACE_COLOURS;
/// Controls, see `Ui::hit`: 60 to 63 are the plates.
const PLATE_ID: u32 = 60;

const PLATE_WIDTH: f32 = 118.0;
const PLATE_HEIGHT: f32 = 66.0;
/// The button in the lower part of a plate that offers something, and its distance from the plate's sides.
const BUTTON_HEIGHT: f32 = 27.0;
const BUTTON_INSET: f32 = 6.0;
/// Free space between two plates when the figures stand close.
const PLATE_GAP: f32 = 6.0;
/// From the soles to the plate, and what stays free at the right edge.
const BELOW_FEET: f32 = 20.0;
const EDGE: f32 = 20.0;
/// Free space between the soles and the line to the plate.
const LEADER_GAP: f32 = 5.0;
const CLIPPED: f32 = 13.0;
/// Where the player's own figure stands when he is alone, as a share of the width.
const ALONE_X: f32 = 0.68;
/// Half the side of the pegged-out patch, metres.
const PATCH: f32 = 0.28;
const PEG_HEIGHT: f32 = 0.16;

/// What the plate says below the name. Empty: the name stands alone in the middle.
fn second_line(kind: PlaceKind) -> &'static str {
    match kind {
        PlaceKind::You => "",
        PlaceKind::Friend { here: false, .. } => "Connection lost",
        PlaceKind::Friend { ready: true, .. } => "Ready",
        PlaceKind::Friend { ready: false, .. } => "Not ready",
        PlaceKind::Bot => "Remove bot",
        PlaceKind::Empty => "Add bot",
        PlaceKind::Free => "Invite",
    }
}

fn first_line(place: &PlaceView) -> &str {
    match place.kind {
        PlaceKind::You => "You",
        PlaceKind::Friend { .. } => &place.name,
        PlaceKind::Bot => "Bot",
        PlaceKind::Empty | PlaceKind::Free => "Empty",
    }
}

/// What a press on the plate changes; None: the plate only informs.
fn change(kind: PlaceKind) -> Option<Fill> {
    match kind {
        PlaceKind::Bot => Some(Fill::Empty),
        PlaceKind::Empty => Some(Fill::Bot),
        PlaceKind::You | PlaceKind::Friend { .. } | PlaceKind::Free => None,
    }
}

/// A point of the island in design units.
fn on_screen(cx: &Cx, point: Vec3) -> Option<Vec2> {
    let pixel = cx.h.cam.project(point, cx.h.size)?;
    let at = vec2(pixel.x, pixel.y) / cx.p.u;
    at.is_finite().then_some(at)
}

/// Centres of a row of plates under figures at `wanted`, from left to right: the same distance between all, none
/// covers its neighbour. The row stands in the middle under the team, unless its last plate would leave the picture.
fn spread(wanted: &[f32], right_edge: f32) -> Vec<f32> {
    let (Some(first), Some(last)) = (wanted.first(), wanted.last()) else { return Vec::new() };
    let gaps = wanted.len().saturating_sub(1).max(1) as f32;
    let limit = right_edge - PLATE_WIDTH * 0.5;
    let step = ((last.min(limit) - first) / gaps).max(PLATE_WIDTH + PLATE_GAP);
    let length = step * (wanted.len() - 1) as f32;
    let start = ((first + last - length) * 0.5).min(limit - length);
    (0..wanted.len()).map(|index| start + step * index as f32).collect()
}

impl Ui {
    /// Centre of the player's own figure, for the outfit arrows below it.
    pub(crate) fn own_figure_x(&self, cx: &Cx) -> f32 {
        let places = &cx.h.home.places;
        let own = places.first().filter(|_| places.len() > 1).and_then(|place| place.feet);
        own.and_then(|feet| on_screen(cx, feet)).map_or(cx.w * ALONE_X, |at| at.x.clamp(0.0, cx.w))
    }

    /// Plates for a team; nothing for somebody who plays alone.
    pub(crate) fn home_places(&mut self, cx: &mut Cx) {
        let view = cx.h;
        let places = &view.home.places;
        if places.len() < 2 {
            return;
        }
        let feet: Option<Vec<Vec2>> = places.iter().map(|p| on_screen(cx, p.feet?)).collect();
        let Some(feet) = feet else { return };
        let lowest = feet.iter().map(|at| at.y).fold(0.0, f32::max);
        let top = (lowest + BELOW_FEET).min(cx.hh - PLATE_HEIGHT - EDGE);
        // the plates stand in the order of the figures in the picture, whatever their numbers are
        let mut row: Vec<(usize, (&PlaceView, Vec2))> = places.iter().zip(feet).enumerate().collect();
        row.sort_by(|(_, (_, a)), (_, (_, b))| a.x.total_cmp(&b.x));
        let wanted: Vec<f32> = row.iter().map(|(_, (_, at))| at.x).collect();
        let centres = spread(&wanted, cx.w - EDGE);
        for ((index, (place, at)), centre) in row.into_iter().zip(centres) {
            if let (false, Some(ground)) = (place.kind.stands(), place.feet) {
                pegged_patch(cx, ground);
            }
            let area = r(centre - PLATE_WIDTH * 0.5, top, PLATE_WIDTH, PLATE_HEIGHT);
            leader(cx, at, area, PLACE_COLOURS[index % PLACE_COLOURS.len()]);
            self.plate(cx, index, place, area);
        }
    }

    fn plate(&mut self, cx: &mut Cx, index: usize, place: &PlaceView, area: R) {
        let change = change(place.kind);
        // a free place of a party opens the panel with code and friends
        let offer = change.or((place.kind == PlaceKind::Free).then_some(Fill::Bot));
        let mut lit = 0.0;
        if offer.is_some() {
            let (hover, pressed) = self.hit(cx, PLATE_ID + index as u32, area);
            lit = hover;
            if pressed {
                cx.act.push(match change {
                    Some(fill) => UiAction::Home(HomeAct::Fill(index as u8, fill)),
                    None => UiAction::Social(SocialAct::Open(true)),
                });
            }
        }
        let colour = PLACE_COLOURS[index % PLACE_COLOURS.len()];
        let field = fade(pal::INK, 0.90);
        cx.p.shadow_cut(area, 10.0, 0.24, CLIPPED, Cut::Tr);
        cx.p.shape(area, Bx { cut: CLIPPED, top: field, bot: field, ..Bx::S });
        cx.p.rect(r(area.x, area.b() - 3.0, area.w, 3.0), 0.0, colour);
        let stakes_foot = if second_line(place.kind).is_empty() { area.cy() + 6.0 } else { area.y + 25.0 };
        let stakes = cx.p.stakes(area.x + 11.0, stakes_foot, index + 1, 4.5, 3.0, 15.0, colour);
        let name_x = area.x + 11.0 + stakes + 8.0;
        let mut name = T::label(18.0).col(pal::CHALK);
        let room = area.r() - CLIPPED - name_x;
        let wide = cx.p.tw(name, first_line(place));
        if wide > room {
            name.size *= room / wide;
        }
        let below = second_line(place.kind);
        let name_y = if below.is_empty() { area.cy() - 1.5 } else { area.y + 17.5 };
        cx.p.textc(name, name_x, name_y, first_line(place));
        match offer {
            Some(fill) => plate_button(cx, area, fill, below, lit),
            None => {
                cx.p.textc(T::ui(12.5).col(pal::DIM), area.x + 11.0, area.y + 44.0, below);
            }
        }
    }
}

/// A line from below somebody's feet to his plate, which can stand a little to the side of him.
fn leader(cx: &mut Cx, feet: Vec2, plate: R, colour: Col) {
    let from = feet + vec2(0.0, LEADER_GAP);
    let to = vec2(feet.x.clamp(plate.x + CLIPPED, plate.r() - 2.0 * CLIPPED), plate.y);
    if to.y > from.y {
        cx.p.line(from, to, 5.0, fade(pal::INK, 0.55));
        cx.p.line(from, to, 2.5, colour);
    }
}

/// The part of a plate that looks like what it is: something to press. `lit` = 1 with the pointer on it.
fn plate_button(cx: &mut Cx, plate: R, fill: Fill, words: &str, lit: f32) {
    let y = plate.b() - 3.0 - BUTTON_INSET - BUTTON_HEIGHT;
    let area = r(plate.x + BUTTON_INSET, y, plate.w - 2.0 * BUTTON_INSET, BUTTON_HEIGHT);
    let field = mix(hex(0x3D5588), pal::CORAL, lit);
    cx.p.shape(area, Bx { cut: 7.0, top: field, bot: field, ..Bx::S });
    let sign = if fill == Fill::Bot { Icon::Plus } else { Icon::Minus };
    cx.p.icon(sign, vec2(area.x + 13.0, area.cy()), 13.0, pal::CHALK);
    cx.p.textc(T::label(15.0).col(pal::CHALK), area.x + 24.0, area.cy(), words);
}

/// Four pegs and a line around the ground where somebody could stand.
fn pegged_patch(cx: &mut Cx, ground: Vec3) {
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let foot = corners.map(|(x, z)| on_screen(cx, ground + vec3(x * PATCH, 0.0, z * PATCH)));
    let head = corners.map(|(x, z)| on_screen(cx, ground + vec3(x * PATCH, PEG_HEIGHT, z * PATCH)));
    for index in 0..corners.len() {
        let next = (index + 1) % corners.len();
        if let (Some(from), Some(to)) = (head[index], head[next]) {
            cx.p.line(from, to, 2.0, fade(pal::CHALK, 0.85));
        }
    }
    for (foot, head) in foot.into_iter().zip(head) {
        if let (Some(foot), Some(head)) = (foot, head) {
            cx.p.line(foot, head + (head - foot) * 0.25, 4.5, pal::CORAL);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plates_never_cover_each_other_nor_leave_the_picture() {
        let right = 1260.0;
        for wanted in [[790.0, 918.0, 1060.0, 1160.0], [700.0, 710.0, 720.0, 730.0], [900.0, 1100.0, 1250.0, 1300.0]] {
            let centres = spread(&wanted, right);
            for pair in centres.windows(2) {
                assert!(pair[1] - pair[0] >= PLATE_WIDTH + PLATE_GAP - 0.01, "{centres:?}");
            }
            assert!(centres[3] + PLATE_WIDTH * 0.5 <= right + 0.01, "{centres:?}");
            assert!((centres[1] - centres[0] - (centres[3] - centres[2])).abs() < 0.01, "{centres:?}");
        }
    }

    #[test]
    fn a_crowded_row_stands_in_the_middle_under_the_team() {
        let centres = spread(&[704.0, 781.0, 858.0, 947.0], 1260.0);
        assert!(((centres[0] + centres[3]) * 0.5 - (704.0 + 947.0) * 0.5).abs() < 0.01, "{centres:?}");
    }

    #[test]
    fn a_plate_that_offers_something_says_what() {
        assert_eq!((change(PlaceKind::Bot), second_line(PlaceKind::Bot)), (Some(Fill::Empty), "Remove bot"));
        assert_eq!((change(PlaceKind::Empty), second_line(PlaceKind::Empty)), (Some(Fill::Bot), "Add bot"));
        assert_eq!(change(PlaceKind::You), None);
    }
}
