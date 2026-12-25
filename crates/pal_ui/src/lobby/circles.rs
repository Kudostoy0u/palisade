//! What stands on the four discs: a plate above the head of everybody who is there, and a plus with "Invite"
//! over a disc that is free. The discs themselves are part of the 3D picture (`LobbyView::discs`).
use super::{people, shortened, NARROW};
use crate::draw::*;
use crate::home::PLACE_COLOURS;
use crate::icons::Icon;
use crate::{Cx, Ui};
use pal_core::lobby::{DiscGuest, DiscView, LobbyAct};
use pal_core::{vec2, vec3, Fill, HomeAct, PlaceKind, UiAction, Vec2, Vec3};

/// Four for "Invite", four for what happens to a free place.
const INVITE_ID: u32 = 8400;
const FILL_ID: u32 = 8410;

/// `DiscView::head` lies this far above the hair, metres.
const ABOVE_HAIR: f32 = 0.07;
/// Free space between the hair and the plate: the same for everybody, near or far; design units.
const OVER_HEAD: f32 = 32.0;
/// From the middle of a disc up to the middle of its plus, design units: the same for all, near or far, so low that one sees on
/// which disc a friend will stand. A little more if a line about the free place stands under "Invite".
const OVER_DISC: f32 = 88.0;
const OVER_NOTE: f32 = 26.0;
/// Radius of the ring around the plus, metres.
const RING: f32 = 0.24;
const PLATE_HEIGHT: f32 = 46.0;
const NAME_WIDTH: f32 = 118.0;
const BETWEEN: f32 = 8.0;
const WAITING: Col = hex(0xB9C2D4);
/// Free space between two plates, and between the last one and the friends at the right edge.
const PLATE_GAP: f32 = 8.0;
const COLUMN_GAP: f32 = 14.0;

/// A point of the scene in design units.
fn on_screen(cx: &Cx, point: Vec3) -> Option<Vec2> {
    let pixel = cx.h.cam.project(point, cx.h.size)?;
    let at = vec2(pixel.x, pixel.y) / cx.p.u;
    at.is_finite().then_some(at)
}

/// The second line of a plate, in pieces of one colour. In a party readiness counts, alone only the level.
fn state(guest: &DiscGuest, party: bool, own: bool) -> Vec<(String, Col)> {
    if !guest.here {
        return vec![("Connection lost".into(), pal::AMBER)];
    }
    let mut words = vec![];
    if own && !guest.name.is_empty() {
        words.push(("You".into(), pal::AMBER));
    }
    if party {
        words.push(if guest.ready { ("Ready".into(), pal::HEALTH) } else { ("Not ready".into(), WAITING) });
    }
    if guest.level > 0 {
        words.push((format!("Level {}", guest.level), pal::CHALK));
    }
    words
}

impl Ui {
    pub(super) fn circles(&mut self, cx: &mut Cx, area: R) {
        let view = cx.h;
        // the ones behind first
        for index in (1..view.lobby.discs.len()).rev() {
            if let Some(disc) = view.lobby.discs.get(index).filter(|disc| disc.who.is_none()) {
                self.free_disc(cx, index, disc);
            }
        }
        let mut plates: Vec<Plate> = Vec::with_capacity(PLACE_COLOURS.len());
        for (index, disc) in view.lobby.discs.iter().enumerate() {
            let own = index == 0;
            let Some(guest) = disc.who.clone().or_else(|| own.then(|| me(cx))) else { continue };
            let Some(hair) = disc.head.and_then(|head| on_screen(cx, head - vec3(0.0, ABOVE_HAIR, 0.0))) else {
                continue;
            };
            plates.push(Plate::new(cx, index, hair - vec2(0.0, OVER_HEAD), &guest));
        }
        let edge = match (cx.h.social.on, cx.h.social.open) {
            (false, _) => area.r(),
            (true, false) => people::column(cx, area).x - COLUMN_GAP,
            (true, true) => Self::party_window(cx).x - COLUMN_GAP,
        };
        apart(&mut plates, edge);
        for plate in plates.iter().rev() {
            plate.draw(cx);
        }
    }

    /// A plus in a ring, "Invite" under it, and in a team what happens to the place if nobody comes.
    fn free_disc(&mut self, cx: &mut Cx, index: usize, disc: &DiscView) {
        let Some(feet) = disc.feet else { return };
        let (Some(ground), Some(above)) = (on_screen(cx, feet), on_screen(cx, feet + vec3(0.0, 1.0, 0.0))) else { return };
        let metre = ground.y - above.y;
        let noted = cx.h.lobby.discs.iter().any(|disc| !disc.note.is_empty());
        let middle = vec2(ground.x, ground.y - OVER_DISC - if noted { OVER_NOTE } else { 0.0 });
        let ring = (RING * metre).clamp(20.0, 44.0);
        let window = Self::party_window(cx);
        if cx.h.social.on && cx.h.social.open && middle.x + ring * 1.5 > window.x && middle.y - ring * 1.3 < window.b() {
            return;
        }
        let id = INVITE_ID + index as u32;
        let area = r(middle.x - ring * 1.5, middle.y - ring * 1.3, ring * 3.0, ring * 2.6 + 26.0);
        let (lit, clicked) = self.hit(cx, id, area);
        let float = if self.still { 0.0 } else { 3.0 * (cx.h.time * 1.4 + index as f32 * 1.9).sin() };
        let at = middle + vec2(0.0, float - 3.0 * lit + 2.0 * self.pressed(id));
        let size = ring * (1.0 + 0.10 * lit);
        cx.p.disc(at, size * 0.7, 0.0, size * 1.3, fade(pal::DEEP, 0.42));
        cx.p.circle(at, size, fade(mix(hex(0x1B2A4C), pal::CORAL, lit), 0.80));
        cx.p.disc(at, size, 2.5, 0.0, mix(fade(pal::CHALK, 0.80), pal::WHITE, lit));
        cx.p.icon(Icon::Plus, at, size * 0.92, pal::WHITE);
        let words = at.y + size + 17.0;
        cx.p.textc(T::label(20.0).mid().col(pal::WHITE).world(), middle.x, words, "Invite");
        if clicked && cx.h.social.on {
            cx.act.push(UiAction::Lobby(LobbyAct::Invite(index as u8)));
        } else if clicked {
            self.lobby.offline.open(index);
        }
        if disc.note.is_empty() {
            return;
        }
        let next = match cx.h.home.places.get(index).map(|place| place.kind) {
            Some(PlaceKind::Bot) => Some(Fill::Empty),
            Some(PlaceKind::Empty) => Some(Fill::Bot),
            _ => None,
        };
        let style = T::label(NARROW).mid().world();
        let width = cx.p.tw(style, &disc.note) + if next.is_some() { 36.0 } else { 20.0 };
        let row = r(middle.x - width * 0.5, words + 14.0, width, 24.0);
        let id = FILL_ID + index as u32;
        let (lit, clicked) = if next.is_some() { self.hit(cx, id, row) } else { (0.0, false) };
        let field = fade(pal::INK, 0.58 + 0.30 * lit);
        cx.p.shape(row, Bx { cut: 7.0, top: field, bot: field, ..Bx::S });
        let ink = mix(hex(0xD6DCE8), pal::WHITE, lit);
        let Some(next) = next else {
            cx.p.textc(style.col(ink), row.cx(), row.cy(), &disc.note);
            return;
        };
        cx.p.textc(style.col(ink), row.cx() - 8.0, row.cy(), &disc.note);
        cx.p.icon(Icon::Rotate, vec2(row.r() - 14.0, row.cy()), 12.0, mix(pal::DIM, pal::CORAL, lit));
        if clicked {
            cx.act.push(UiAction::Home(HomeAct::Fill(index as u8, next)));
        }
    }
}

/// The player himself, for a disc that does not say who stands on it.
fn me(cx: &Cx) -> DiscGuest {
    let party = cx.h.social.party.as_ref();
    let ready = party.and_then(|party| party.mates.get(party.you as usize)).is_some_and(|mate| mate.ready);
    DiscGuest { name: cx.h.social.name.clone(), level: cx.h.lobby.level, ready, here: true }
}

/// Name and state above a head, on the colour of the place.
struct Plate {
    index: usize,
    /// The point above the hair; the foot of the plate stays there when the plate moves aside.
    head: Vec2,
    /// Middle of the plate, and its size.
    x: f32,
    wide: f32,
    tall: f32,
    name: (T, String),
    line: Vec<(String, Col)>,
}

impl Plate {
    fn new(cx: &Cx, index: usize, head: Vec2, guest: &DiscGuest) -> Plate {
        let own = index == 0;
        let line = state(guest, cx.h.social.party.is_some(), own);
        let called = if own && guest.name.is_empty() { "You" } else { &guest.name };
        let name = shortened(&cx.p, T::label(21.0).col(pal::WHITE), called, NAME_WIDTH);
        let below: f32 = line.iter().map(|(words, _)| cx.p.tw(T::label(NARROW), words) + BETWEEN).sum();
        let wide = (cx.p.tw(name.0, &name.1) + stakes_width(index)).max(below - BETWEEN) + 32.0;
        // without a second line the name stands alone on a lower plate
        let tall = if line.is_empty() { PLATE_HEIGHT - 14.0 } else { PLATE_HEIGHT };
        Plate { index, head, x: head.x, wide, tall, name, line }
    }

    fn draw(&self, cx: &mut Cx) {
        let colour = PLACE_COLOURS[self.index % PLACE_COLOURS.len()];
        let area = r(self.x - self.wide * 0.5, self.head.y - self.tall, self.wide, self.tall);
        cx.p.shadow_cut(area, 12.0, 0.34, 13.0, Cut::Tr);
        let (top, bot) = (fade(hex(0x24355C), 0.94), fade(hex(0x141E38), 0.94));
        cx.p.shape(area, Bx { cut: 13.0, top, bot, ..Bx::S });
        cx.p.rect(r(area.x, area.y, area.w - 13.0, 1.2), 0.0, fade(pal::WHITE, 0.28));
        cx.p.rect(r(area.x, area.b() - 3.0, area.w, 3.0), 0.0, colour);
        // the small foot points to whom the plate belongs, also when the plate had to move
        let foot = vec2(self.head.x.clamp(area.x + 9.0, (area.r() - 9.0).max(area.x + 9.0)), area.b());
        cx.p.poly(&[foot + vec2(-6.0, 0.0), foot + vec2(6.0, 0.0), foot + vec2(0.0, 7.0)], colour);
        cx.p.stakes(area.x + 13.0, area.y + 23.0, self.index + 1, 4.5, 3.0, 13.0, colour);
        cx.p.textc(self.name.0, area.x + 13.0 + stakes_width(self.index), area.y + 16.5, &self.name.1);
        let mut x = area.x + 13.0;
        for (words, ink) in &self.line {
            x += cx.p.textc(T::label(NARROW).col(*ink), x, area.y + 33.0, words) + BETWEEN;
        }
    }
}

/// Room for the stakes in front of the name.
fn stakes_width(index: usize) -> f32 {
    7.5 * (index + 1) as f32 + 8.0
}

/// Moves plates sideways until none covers its neighbour and none passes `edge` on the right. They keep the order of the heads.
fn apart(plates: &mut [Plate], edge: f32) {
    plates.sort_by(|a, b| a.head.x.total_cmp(&b.head.x));
    for _ in 0..12 {
        for next in 1..plates.len() {
            let (left, right) = (&plates[next - 1], &plates[next]);
            let missing = (left.wide + right.wide) * 0.5 + PLATE_GAP - (right.x - left.x);
            if missing > 0.0 {
                plates[next - 1].x -= missing * 0.5;
                plates[next].x += missing * 0.5;
            }
        }
    }
    let mut free_until = edge;
    for plate in plates.iter_mut().rev() {
        plate.x = plate.x.min(free_until - plate.wide * 0.5);
        free_until = plate.x - plate.wide * 0.5 - PLATE_GAP;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_says_who_holds_the_match_back() {
        let guest = |ready, here| DiscGuest { name: "Marlow".into(), level: 12, ready, here };
        let line = |guest: &DiscGuest, party, own| {
            state(guest, party, own).into_iter().map(|(words, _)| words).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(line(&guest(false, true), true, false), "Not ready Level 12");
        assert_eq!(line(&guest(true, true), true, true), "You Ready Level 12");
        assert_eq!(line(&guest(true, false), true, false), "Connection lost");
        assert_eq!(line(&guest(false, true), false, false), "Level 12");
    }

    #[test]
    fn plates_stand_side_by_side() {
        let plate = |index, x: f32, wide| {
            let name = (T::label(15.0), String::new());
            Plate { index, head: vec2(x, 100.0), x, wide, tall: 46.0, name, line: vec![] }
        };
        let mut plates =
            [plate(3, 960.0, 150.0), plate(0, 640.0, 160.0), plate(2, 830.0, 170.0), plate(1, 430.0, 120.0)];
        apart(&mut plates, 1280.0);
        for pair in plates.windows(2) {
            let free = pair[1].x - pair[0].x - (pair[0].wide + pair[1].wide) * 0.5;
            assert!(free > PLATE_GAP - 1.0, "{free} between {} and {}", pair[0].index, pair[1].index);
        }
        assert_eq!(plates[0].x, 430.0, "nobody moves without need");

        // the friends' column begins further left: the last plate gives way, and its neighbours with it
        apart(&mut plates, 1000.0);
        assert!(plates.iter().all(|plate| plate.x + plate.wide * 0.5 <= 1000.0));
        for pair in plates.windows(2) {
            assert!(pair[1].x - pair[0].x - (pair[0].wide + pair[1].wide) * 0.5 > PLATE_GAP - 1.0);
        }
    }
}
