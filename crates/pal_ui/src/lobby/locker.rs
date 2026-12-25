//! The locker page (docs/HOME.md): at the left the parts, beside them the shelf with everything there is for the
//! open part. The figure in the scene wears a choice at once, so the page needs no button to confirm.
use super::{heading, shortened};
use crate::draw::*;
use crate::font::Font;
use crate::icons::Icon;
use crate::shelf::{Shelf, REACH};
use crate::shop_art::{fitted, flat, frame_ink, ground, rarity_stakes};
use crate::{Cx, Ui};
use pal_core::lobby::{LobbyAct, LockerAct, LockerColour, LockerItem, LockerPart, LockerView, WHEEL_PLACES};
use pal_core::{scene::UiTex, vec2, ware_atlas, Emote, UiAction, Vec2};

const PART_ID: u32 = 8500;
const WHEEL_ID: u32 = 8510;
/// Colours and wheel are never on the page together.
const COLOUR_ID: u32 = WHEEL_ID;
/// As many as there are ids. A canvas for the glider can come from every rank, story and shop.
const MOST_COLOURS: usize = 40;
const SWATCHES_IN_A_ROW: usize = 10;
const SWATCH: f32 = 42.0;
const ITEM_ID: u32 = COLOUR_ID + MOST_COLOURS as u32;
/// Ids for things on a shelf end before those of the shop.
const MOST_ITEMS: usize = 450;

/// Width of the page; the figure stands to the right of it.
const WIDTH: f32 = 608.0;
/// The column with the parts.
const RAIL: f32 = 136.0;
const RAIL_ROW: f32 = 54.0;
const RAIL_GAP: f32 = 8.0;
/// Name and sentence of what is worn, above the shelf.
const HEAD: f32 = 88.0;
const COLUMNS: usize = 3;
const GAP: f32 = 14.0;
const TILE_HEIGHT: f32 = 176.0;
const TILE_WIDTH: f32 = (WIDTH - RAIL - 2.0 * GAP - EDGE - (COLUMNS - 1) as f32 * GAP) / COLUMNS as f32;
/// Behind the sentence, so that it can be read over a light sky.
const GROUND: f32 = 0.62;
/// The strip with the name at the foot of a tile.
const STRIP: f32 = 44.0;
/// The way from one line of a name to the next.
const NAME_LINE: f32 = 16.0;
/// Letters of a name in one line and in two, and the smallest for one line.
const NAME: f32 = 18.0;
const NAME_OF_TWO: f32 = 16.0;
const SMALLEST_NAME: f32 = 15.0;
const CLIPPED: f32 = 16.0;
/// How the id of an empty choice ends, such as "back.none". It shows an empty outline.
const NOTHING: &str = ".none";
/// Height of the figure of a gesture against the field over the name.
const GESTURE_HIGH: f32 = 0.70;
/// Air round the fields inside the shelf, so that a lifted one is not cut off.
const EDGE: f32 = 6.0;
/// The gesture wheel as two rows of places.
const WHEEL_ROW: f32 = 46.0;
const WHEEL_COLUMNS: usize = 4;

/// What the page remembers between two frames.
#[derive(Default)]
pub(super) struct Locker {
    shelf: Shelf,
    /// The part that `shelf` belongs to.
    part: LockerPart,
    /// The place of the wheel that the next gesture goes to.
    place: usize,
    /// The thing on the shelf that is not his yet and was pressed: the head of the page says how it is earned.
    asked: Option<usize>,
}

impl Ui {
    pub(crate) fn page_locker(&mut self, cx: &mut Cx, area: R) {
        let view = &cx.h.lobby.locker;
        let start = area.x + WIDTH.min(area.w);
        self.inspect_stage(cx, r(start, area.y, area.r()-start, area.h));
        let x = area.r() - 218.0;
        let y = area.b() - 96.0;
        let tracks = ["Seabound", "High Tide", "Polar Lights", "First Flight"];
        let pictures = ["Rotate", "Pier Run", "Rig Rescue", "Aurora"];
        for (i, (name, list)) in [("Music", tracks.as_slice()), ("Art", pictures.as_slice())].into_iter().enumerate() {
            let label = format!("{}  /  {}", name, list[self.media[i] as usize]);
            if self.lobby_button(cx, 28860+i as u32, r(x,y+i as f32*45.0,218.0,39.0), &label, false) {
                self.media[i] = (self.media[i]+1) % list.len() as u8;
                self.media_changed = true;
            }
        }
        if view.shelf.is_empty() {
            return;
        }
        if view.part != self.lobby.locker.part {
            self.lobby.locker = Locker { part: view.part, place: self.lobby.locker.place, ..Default::default() };
        }
        self.locker_parts(cx, view, area.x, area.y);
        let left = area.x + RAIL + 2.0 * GAP;
        let body = r(left, area.y, WIDTH.min(area.w) - (left - area.x), area.h);
        locker_head(self, cx, view, body);
        let mut top = body.y + HEAD;
        if view.part == LockerPart::Gestures {
            top += self.locker_wheel(cx, view, r(body.x, top, body.w, 0.0));
        }
        if !view.colours.is_empty() {
            top += self.locker_colours(cx, view, r(body.x, top, body.w, SWATCH));
        }
        // the tiles, not the air round them, stand in line with the heading
        self.locker_shelf(cx, view, r(body.x - EDGE, top, body.w + EDGE, body.b() - top));
    }

    fn locker_parts(&mut self, cx: &mut Cx, view: &LockerView, x: f32, y: f32) {
        for (index, &part) in view.parts.iter().enumerate() {
            let row = r(x, y + index as f32 * (RAIL_ROW + RAIL_GAP), RAIL, RAIL_ROW);
            let (lit, pressed) = self.hit(cx, PART_ID + part as u32, row);
            let open = part == view.part;
            let back = if open { fade(hex(0x33497C), 0.96) } else { fade(mix(pal::INK, hex(0x33497C), 0.6 * lit), 0.82) };
            cx.p.shape(row, Bx { cut: 12.0, ..flat(back) });
            if open {
                cx.p.rect(r(row.x, row.y, 4.0, row.h), 0.0, pal::CORAL);
            }
            let ink = if open { pal::CHALK } else { fade(pal::TEXT, 0.80 + 0.20 * lit) };
            cx.p.icon(symbol(part), vec2(row.x + 27.0, row.cy()), 26.0, ink);
            let (style, words) = shortened(&cx.p, T::label(19.0).col(ink), part.title(), row.w - 58.0);
            cx.p.textc(style, row.x + 48.0, row.cy(), &words);
            if pressed && !open {
                cx.act.push(locker(LockerAct::Part(part)));
            }
        }
    }

    /// The eight places; the next gesture goes to the marked one. Returns the height it takes.
    fn locker_wheel(&mut self, cx: &mut Cx, view: &LockerView, area: R) -> f32 {
        let width = (area.w - (WHEEL_COLUMNS - 1) as f32 * RAIL_GAP) / WHEEL_COLUMNS as f32;
        for (place, name) in view.wheel.iter().enumerate() {
            let (column, line) = ((place % WHEEL_COLUMNS) as f32, (place / WHEEL_COLUMNS) as f32);
            let field = r(
                area.x + column * (width + RAIL_GAP),
                area.y + line * (WHEEL_ROW + RAIL_GAP),
                width,
                WHEEL_ROW,
            );
            let (lit, pressed) = self.hit(cx, WHEEL_ID + place as u32, field);
            if pressed {
                self.lobby.locker.place = place;
            }
            let marked = self.lobby.locker.place == place;
            cx.p.shape(field, Bx { cut: 10.0, ..flat(fade(mix(pal::INK, hex(0x33497C), lit), 0.86)) });
            if marked {
                cx.p.shape(field.grow(1.0), Bx { cut: 10.0, border: 3.0, ..flat(pal::CORAL) });
            }
            let number = T::label(17.0).col(pal::AMBER);
            cx.p.textc(number, field.x + 10.0, field.cy(), &(place + 1).to_string());
            let ink = if name.is_some() { pal::CHALK } else { fade(pal::TEXT, 0.72) };
            let words = name.unwrap_or("Free");
            let style = fitted(&cx.p, T::label(17.0).col(ink), field.w - 36.0, words);
            cx.p.textc(style, field.x + 28.0, field.cy(), words);
        }
        WHEEL_PLACES.div_ceil(WHEEL_COLUMNS) as f32 * (WHEEL_ROW + RAIL_GAP) + GAP
    }

    /// One field for each set of colours in rows, the name of the worn one behind the last. Returns the height it takes.
    fn locker_colours(&mut self, cx: &mut Cx, view: &LockerView, area: R) -> f32 {
        let shown = &view.colours[..view.colours.len().min(MOST_COLOURS)];
        let step = SWATCH + RAIL_GAP;
        let last = shown.len().saturating_sub(1);
        for (index, colour) in shown.iter().enumerate() {
            let (column, row) = (index % SWATCHES_IN_A_ROW, index / SWATCHES_IN_A_ROW);
            let field = r(area.x + column as f32 * step, area.y + row as f32 * step, SWATCH, SWATCH);
            let (lit, pressed) = self.hit(cx, COLOUR_ID + index as u32, field);
            swatch(&mut cx.p, field, colour, view.colour as usize == index, lit);
            if pressed {
                cx.act.push(locker(LockerAct::Colour(index as u8)));
            }
        }
        let x = area.x + (last % SWATCHES_IN_A_ROW + 1) as f32 * step;
        let below = (last / SWATCHES_IN_A_ROW) as f32 * step;
        if let Some(worn) = shown.get(view.colour as usize) {
            let style = fitted(&cx.p, T::label(19.0).col(pal::CHALK), area.r() - x - 20.0, worn.name);
            let strip = r(x + 2.0, area.y + below + 5.0, area.r() - x - 2.0, SWATCH - 10.0);
            cx.p.shape(strip, Bx { cut: 10.0, ..flat(fade(pal::INK, GROUND)) });
            cx.p.textc(style, strip.x + 10.0, strip.cy(), worn.name);
        }
        below + SWATCH + GAP
    }

    fn locker_shelf(&mut self, cx: &mut Cx, view: &LockerView, area: R) {
        let items = &view.shelf[..view.shelf.len().min(MOST_ITEMS)];
        let width = (area.w - 2.0 * EDGE - (COLUMNS - 1) as f32 * GAP) / COLUMNS as f32;
        // what does not fit ends between two rows, not in the middle of a picture
        let lines = ((area.h - EDGE) / (TILE_HEIGHT + GAP)).floor().max(1.0);
        let area = r(area.x, area.y, area.w, area.h.min(EDGE + lines * (TILE_HEIGHT + GAP) - 0.5 * GAP));
        // relative to the top of the shelf
        let fields: Vec<(u32, R)> = (0..items.len())
            .map(|index| {
                let (column, line) = ((index % COLUMNS) as f32, (index / COLUMNS) as f32);
                let place = vec2(EDGE + column * (width + GAP), EDGE + line * (TILE_HEIGHT + GAP));
                (ITEM_ID + index as u32, r(place.x, place.y, width, TILE_HEIGHT))
            })
            .collect();
        let total = fields.last().map_or(0.0, |last| last.1.b() + EDGE);
        let mut shelf = self.lobby.locker.shelf;
        self.move_shelf(cx, &mut shelf, area, total, &fields);
        self.lobby.locker.shelf = shelf;
        let at_once = self.lobby.locker.place;
        self.on_shelf(cx, shelf, area, total, &fields, |ui, cx| {
            for (index, (item, (id, place))) in items.iter().zip(&fields).enumerate() {
                let field = place.mv(area.x, area.y - shelf.at);
                if field.b() < area.y - REACH || field.y > area.b() + REACH {
                    continue;
                }
                let touch = ui.field(cx, *id, field);
                let pressed = touch.clicked || touch.keyed;
                if pressed {
                    ui.lobby.locker.asked = item.earn.is_some().then_some(index);
                }
                let worn = match view.part {
                    LockerPart::Gestures => match view.wheel.iter().position(|name| *name == Some(item.name)) {
                        Some(place) => Worn::On(place + 1),
                        None => Worn::No,
                    },
                    _ if view.chosen == Some(index as u8) => Worn::Yes,
                    _ => Worn::No,
                };
                let worn = if ui.lobby.locker.asked == Some(index) && item.earn.is_some() { Worn::Asked } else { worn };
                tile(ui, cx, field, item, worn, touch.lit);
                if pressed && item.earn.is_none() {
                    cx.act.push(locker(match view.part {
                        LockerPart::Gestures => LockerAct::Wheel { place: at_once as u8, gesture: index as u8 },
                        LockerPart::Backdrop => LockerAct::Backdrop(index as u8),
                        part => LockerAct::Choose(part, index as u8),
                    }));
                }
            }
        });
    }
}

fn locker(act: LockerAct) -> UiAction {
    UiAction::Lobby(LobbyAct::Locker(act))
}

fn symbol(part: LockerPart) -> Icon {
    match part {
        LockerPart::Outfit => Icon::Outfit,
        LockerPart::Back => Icon::Bag,
        LockerPart::Pickaxe => Icon::Wrench,
        LockerPart::Glider => Icon::Courier,
        LockerPart::Trail => Icon::Bolt,
        LockerPart::Gestures => Icon::Hand,
        LockerPart::Backdrop => Icon::Display,
    }
}

/// What is worn: its name large, a sentence below it. The wheel has a line of help instead. A thing that is not his yet and was pressed
/// goes before both: its name, and how it is earned.
fn locker_head(ui: &Ui, cx: &mut Cx, view: &LockerView, area: R) {
    let worn = view.chosen.and_then(|index| view.shelf.get(index as usize));
    let asked = ui.lobby.locker.asked.and_then(|index| view.shelf.get(index));
    let asked = asked.and_then(|item| Some((item.name, item.earn?)));
    let (title, line) = match (view.part, worn) {
        _ if asked.is_some() => asked.unwrap_or_default(),
        (LockerPart::Gestures, _) => ("Gestures", "Choose a place, then the gesture for it."),
        (_, Some(item)) => (item.name, item.line),
        (part, None) => (part.title(), ""),
    };
    heading(ui, cx, area.x, area.y + 34.0, 30.0, title);
    if line.is_empty() {
        return;
    }
    let strip = r(area.x, area.y + 50.0, area.w, 32.0);
    cx.p.shape(strip, Bx { cut: 10.0, ..flat(fade(pal::INK, GROUND)) });
    let (style, words) = shortened(&cx.p, T::ui(17.0).col(pal::CHALK), line, area.w - 24.0);
    cx.p.textc(style, strip.x + 12.0, strip.cy(), &words);
}

/// Is it worn? A gesture is on a place of the wheel, 1 to 8.
#[derive(Clone, Copy, PartialEq)]
enum Worn {
    No,
    Yes,
    On(usize),
    /// Not his yet, and the head of the page says how it is earned.
    Asked,
}

/// One thing on the colour of its rarity, its name below it. What is not his yet is paler and has a padlock.
fn tile(ui: &Ui, cx: &mut Cx, area: R, item: &LockerItem, worn: Worn, lit: f32) {
    let lift = if ui.still { 0.0 } else { 3.0 * lit };
    let area = area.mv(0.0, -lift);
    let (earned, on) = (item.earn.is_none(), matches!(worn, Worn::Yes | Worn::On(_)));
    let solid = if earned { 1.0 } else { 0.38 };
    cx.p.shadow_cut(area, 10.0 + 8.0 * lit, 0.30, CLIPPED, Cut::Tr);
    ground(&mut cx.p, area, item.rarity, CLIPPED);
    if !earned {
        cx.p.shape(area, Bx { cut: CLIPPED, ..flat(fade(pal::INK, 0.55)) });
    }
    let room = name_room(area.w, on || !earned);
    let (size, name) = name_lines(cx.p.font, item.name, room);
    let more = (name.len() - 1) as f32 * NAME_LINE;
    picture(&mut cx.p, r(area.x, area.y, area.w, area.h - STRIP), item, solid);
    rarity_stakes(&mut cx.p, area, item.rarity, !earned);
    let strip = r(area.x, area.b() - STRIP, area.w, STRIP);
    cx.p.rect(strip, 0.0, fade(pal::INK, 0.90));
    let alpha = cx.p.alpha;
    cx.p.alpha = alpha * ui.in_sight(strip.y, strip.b() - 10.0);
    let style = T::label(size).col(if on { pal::CHALK } else { fade(pal::TEXT, 0.92) });
    let first = strip.cy() - more * 0.5;
    for (index, words) in name.iter().enumerate() {
        cx.p.textc(style, strip.x + 12.0, first + index as f32 * NAME_LINE, words);
    }
    let mark = vec2(strip.r() - 18.0, strip.cy());
    match worn {
        Worn::Yes => cx.p.icon(Icon::Check, mark, 18.0, pal::HEALTH),
        Worn::On(place) => {
            cx.p.textc(T::label(20.0).col(pal::AMBER), mark.x - 5.0, mark.y, &place.to_string());
        }
        Worn::No | Worn::Asked if !earned => padlock(&mut cx.p, mark),
        Worn::No | Worn::Asked => {}
    }
    cx.p.alpha = alpha;
    if worn == Worn::Yes {
        frame_ink(&mut cx.p, area, CLIPPED);
    }
    if on || worn == Worn::Asked || lit > 0.01 {
        let (line, border) = match worn {
            Worn::Yes => (pal::CORAL, 4.0),
            Worn::On(_) => (pal::AMBER, 2.5),
            Worn::Asked => (pal::CHALK, 3.0),
            Worn::No => (fade(pal::CHALK, 0.85 * lit), 2.0),
        };
        cx.p.shape(area.grow(1.5), Bx { cut: CLIPPED, border, ..flat(line) });
    }
}

/// The name of a thing in the strip of its tile, never cut: its size and one or two lines. A second line comes before letters that
/// are too small to read.
fn name_lines<'n>(font: &Font, name: &'n str, room: f32) -> (f32, Vec<&'n str>) {
    let unit = T::label(1.0);
    let wide = |words: &str| font.width(unit.face, words, unit.track).max(0.01);
    let one = (room / wide(name)).min(NAME);
    if one >= SMALLEST_NAME {
        return (one, vec![name]);
    }
    // broken at the space that leaves the shorter longest line
    let halves = name.match_indices(' ').map(|(at, _)| (&name[..at], &name[at + 1..]));
    let longer = |(first, second): (&str, &str)| wide(first).max(wide(second));
    match halves.min_by(|a, b| longer(*a).total_cmp(&longer(*b))) {
        Some(half) => ((room / longer(half)).min(NAME_OF_TWO), vec![half.0, half.1]),
        None => (one, vec![name]),
    }
}

/// Size and lines of a name on a tile of the Locker, for whoever writes the names. `marked`: beside the check mark or the padlock.
pub fn locker_name<'n>(font: &Font, name: &'n str, marked: bool) -> (f32, Vec<&'n str>) {
    name_lines(font, name, name_room(TILE_WIDTH, marked))
}

fn name_room(tile: f32, marked: bool) -> f32 {
    tile - if marked { 48.0 } else { 24.0 }
}

/// The large colour, the second one along the foot.
fn swatch(p: &mut Painter, field: R, colour: &LockerColour, worn: bool, lit: f32) {
    let paint = |[red, green, blue]: [u8; 3]| flat([red, green, blue, 255]);
    p.shape(field, Bx { cut: 10.0, ..paint(colour.paint[0]) });
    p.shape(r(field.x, field.b() - field.h * 0.34, field.w, field.h * 0.34), paint(colour.paint[1]));
    let (line, border) = if worn { (pal::CORAL, 4.0) } else { (fade(pal::CHALK, 0.35 + 0.55 * lit), 2.0) };
    p.shape(field.grow(1.5), Bx { cut: 10.0, border, ..flat(line) });
}

fn padlock(p: &mut Painter, at: Vec2) {
    let ink = fade(pal::TEXT, 0.9);
    p.shape(r(at.x - 5.0, at.y - 10.0, 10.0, 12.0), Bx { rad: 5.0, border: 2.0, ..flat(ink) });
    p.rect(r(at.x - 7.5, at.y - 2.0, 15.0, 11.0), 2.0, ink);
}

/// Its picture; without one, a thing that is only a colour shows both of its colours, everything else its name in large letters.
/// A gesture is drawn as on the wheel.
fn picture(p: &mut Painter, above: R, item: &LockerItem, solid: f32) {
    if item.id.ends_with(NOTHING) {
        let side = above.h.min(above.w) * 0.52;
        let empty = r(above.cx() - side * 0.5, above.cy() - side * 0.5, side, side);
        p.shape(empty, Bx { cut: side * 0.18, border: 3.0, ..flat(fade(pal::CHALK, 0.70 * solid)) });
        return;
    }
    if let Some(cell) = ware_atlas::cell(item.id) {
        // the pictures bring their own margin; people are cut off at the knee and stand on the strip with the name
        let side = above.h.min(above.w);
        let place = r(above.cx() - side * 0.5, above.b() - side, side, side);
        p.image(UiTex::Wares, place, ware_atlas::uv(cell), fade([255; 4], solid));
        return;
    }
    if super::trails::draw(p, above, item.id, solid) || super::locker_art::place(p, above, item.id, solid) {
        return;
    }
    if let Some(gesture) = Emote::ALL.into_iter().find(|gesture| gesture.def().id == item.id) {
        // the figure of the wheel, so that both show the same
        let middle = vec2(above.cx(), above.cy() + 9.0);
        crate::emote_wheel::figure(p, gesture, middle, above.h * GESTURE_HIGH, fade(pal::CHALK, solid));
        return;
    }
    let field = r(above.x + 14.0, above.y + 12.0, above.w - 28.0, above.h - 24.0);
    let Some([main, trim]) = item.colours else {
        crate::shop_art::large_name(p, field, item.name, solid);
        return;
    };
    let side = field.h * 0.80;
    let card = r(field.cx() - side * 0.5, field.cy() - side * 0.5, side, side);
    let paint = |[red, green, blue]: [u8; 3]| flat(fade([red, green, blue, 255], solid));
    p.shape(card, Bx { cut: side * 0.22, ..paint(main) });
    p.shape(r(card.x, card.b() - side * 0.28, side, side * 0.28), paint(trim));
}
