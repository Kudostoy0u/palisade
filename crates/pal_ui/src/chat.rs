//! Chat with the own party on the home screen, at the foot on the left (docs/LOBBY.md, 5).
//!
//! Closed: the newest two lines, which fade, and two buttons. Open: the last lines, the field and eight ready phrases
//! for those who play with a controller. What is written comes from `SocialView`, wishes go back as `SocialAct`; the
//! letters themselves are collected by the app. Without a party nothing is drawn.
use crate::draw::*;
use crate::home::PLACE_COLOURS;
use crate::icons::Icon;
use crate::{Cx, Ui};
use pal_core::{vec2, ChatLine, PartyView, SocialAct, SocialField, SocialView, UiAction, CHAT_LETTERS, CHAT_PHRASES};

/// Ids: the field, the buttons, then one for each visible row and one for each phrase.
const FIELD_ID: u32 = 7300;
const PHRASES_ID: u32 = 7301;
const CLOSE_ID: u32 = 7302;
const SHOW_ID: u32 = 7303;
const ROW_ID: u32 = 7310;
const PHRASE_ID: u32 = 7330;

/// Width of the chat, on the old home screen and in the lobby.
const WIDTH: f32 = 440.0;
const LOBBY_WIDTH: f32 = 320.0;
/// Its left edge under the old menu, and what stays free at the right edge of the lobby.
const LEFT: f32 = 72.0;
const RIGHT: f32 = 32.0;
/// What stays free below the chat.
const FOOT: f32 = 24.0;
const PAD: f32 = 8.0;
const ROW: f32 = 21.0;
/// Most rows of text in view.
const ROWS: usize = 5;
/// Lower edge of "Quit" in `Ui::menu`: share of the screen's height, and points below that.
const MENU_FOOT: (f32, f32) = (0.46, 248.0);
const FIELD: f32 = 38.0;
const CLIPPED: f32 = 10.0;
const TEXT: f32 = 15.0;
/// Seconds a new line stays in view while the chat is closed, and how long it takes to fade.
const LINGER: f32 = 8.0;
const FADE: f32 = 1.0;
/// Lines in view while the chat is closed.
const LAST: usize = 2;
/// From so many letters on the field says how many there are.
const COUNT_FROM: usize = CHAT_LETTERS - 20;
/// A name longer than this is shortened, points.
const NAME_WIDTH: f32 = 130.0;

/// What the interface remembers about the chat between two frames.
#[derive(Default)]
pub(crate) struct State {
    /// The newest line seen, as its number and how many lines there were.
    newest: (u32, usize),
    /// Seconds since something new came.
    age: f32,
    /// Rows scrolled back from the newest.
    back: f32,
    /// The ready phrases are open.
    phrases: bool,
    /// Writers whose lines the player hides: number and name.
    muted: Vec<(u32, String)>,
}

impl State {
    fn follow(&mut self, chat: &[ChatLine], dt: f32) {
        let newest = (chat.iter().map(|line| line.id).max().unwrap_or(0), chat.len());
        self.age = if newest == self.newest { self.age + dt } else { 0.0 };
        self.newest = newest;
    }
}

/// One row on the screen: a line of the chat, or the rest of one that is too long for a row.
struct Row<'a> {
    line: &'a ChatLine,
    text: String,
    /// It begins with the name.
    first: bool,
}

fn ask(cx: &mut Cx, act: SocialAct) {
    cx.act.push(UiAction::Social(act));
}

/// `text` cut into pieces that fit: the first into `first`, the others into `width`. Breaks between words, and inside
/// a word only if it is longer than a row.
fn fold(painter: &Painter, style: T, text: &str, first: f32, width: f32) -> Vec<String> {
    let mut done: Vec<String> = Vec::new();
    let mut row = String::new();
    for word in text.split(' ') {
        let room = if done.is_empty() { first } else { width };
        let joined = if row.is_empty() { word.to_string() } else { format!("{row} {word}") };
        if painter.tw(style, &joined) <= room {
            row = joined;
            continue;
        }
        if !row.is_empty() {
            done.push(std::mem::take(&mut row));
        }
        for letter in word.chars() {
            let room = if done.is_empty() { first } else { width };
            let longer = format!("{row}{letter}");
            if !row.is_empty() && painter.tw(style, &longer) > room {
                done.push(std::mem::take(&mut row));
            }
            row.push(letter);
        }
    }
    done.push(row);
    done
}

/// The end of what is being typed, as much as fits.
fn tail<'a>(painter: &Painter, style: T, text: &'a str, width: f32) -> &'a str {
    let fits = |start: &usize| painter.tw(style, &text[*start..]) <= width;
    text.char_indices().map(|(start, _)| start).find(fits).map_or("", |start| &text[start..])
}

/// The beginning of a text with three dots if it does not fit.
fn head(painter: &Painter, style: T, text: &str, width: f32) -> String {
    if painter.tw(style, text) <= width {
        return text.to_string();
    }
    let mut short = text.to_string();
    while short.pop().is_some() {
        let dotted = format!("{}...", short.trim_end());
        if painter.tw(style, &dotted) <= width {
            return dotted;
        }
    }
    String::new()
}

/// A writer wears the colour of his place.
fn colour(party: &PartyView, line: &ChatLine) -> Col {
    let place = party.mates.iter().position(|mate| mate.name == line.name);
    place.and_then(|index| PLACE_COLOURS.get(index)).copied().unwrap_or(pal::CHALK)
}

fn name_of(painter: &Painter, line: &ChatLine) -> String {
    head(painter, T::label(TEXT), &line.name, NAME_WIDTH)
}

/// Rows from the newest upwards, at most `most`.
fn rows<'a>(painter: &Painter, chat: &'a [ChatLine], width: f32, most: usize) -> Vec<Row<'a>> {
    let mut found = Vec::new();
    for line in chat.iter().rev() {
        let named = painter.tw(T::label(TEXT), &name_of(painter, line)) + PAD;
        let pieces = fold(painter, T::ui(TEXT), &line.text, width - named, width);
        let pieces = pieces.into_iter().enumerate().rev();
        found.extend(pieces.map(|(index, text)| Row { line, text, first: index == 0 }));
        if found.len() >= most {
            break;
        }
    }
    found.truncate(most);
    found
}

/// Left edge and width: under the old menu, or at the right edge of the lobby below friends and party.
fn place(cx: &Cx) -> (f32, f32) {
    if cx.h.lobby.on {
        (cx.w - cx.s[2] - RIGHT - LOBBY_WIDTH, LOBBY_WIDTH)
    } else {
        (LEFT + cx.s[0], WIDTH)
    }
}

impl Ui {
    /// Called by the menu; `fade_in` is how solid the menu is by now.
    pub(crate) fn chat(&mut self, cx: &mut Cx, fade_in: f32) {
        let view = &cx.h.social;
        // The party panel covers the chat controls in this layout.
        if cx.h.lobby.on && view.open { return }
        let Some(party) = view.party.as_ref().filter(|_| view.on) else {
            // who is hidden stays hidden until the game is closed, so his name is kept too
            self.chat = State { muted: std::mem::take(&mut self.chat.muted), ..Default::default() };
            return;
        };
        self.chat.follow(&party.chat, cx.dt);
        let solid = cx.p.alpha;
        cx.p.alpha = solid * fade_in;
        match &view.typing {
            Some((SocialField::Chat, typed)) => self.chat_open(cx, view, party, Some(typed)),
            _ if self.chat.phrases => self.chat_open(cx, view, party, None),
            _ => self.chat_closed(cx, party),
        }
        cx.p.alpha = solid;
    }

    fn chat_closed(&mut self, cx: &mut Cx, party: &PartyView) {
        self.chat.back = 0.0;
        let foot = cx.hh - FOOT - cx.s[3];
        let (left, width) = place(cx);
        let button = r(left, foot - 32.0, 96.0, 32.0);
        if self.chat_button(cx, FIELD_ID, button, Some(Icon::Edit), "Chat") {
            ask(cx, SocialAct::Type(SocialField::Chat));
        }
        if self.chat_button(cx, PHRASES_ID, r(button.r() + 6.0, button.y, 96.0, 32.0), None, "Quick chat") {
            self.open_phrases();
        }
        let seen = 1.0 - ((self.chat.age - LINGER) / FADE).clamp(0.0, 1.0);
        if seen <= 0.0 {
            return;
        }
        let solid = cx.p.alpha;
        cx.p.alpha = solid * seen;
        for (index, line) in party.chat.iter().rev().take(LAST).enumerate() {
            let y = button.y - PAD - ROW * (index as f32 + 0.5);
            let name = name_of(&cx.p, line);
            let wide = cx.p.textc(T::label(TEXT).col(colour(party, line)).world(), left, y, &name) + PAD;
            let text = head(&cx.p, T::ui(TEXT), &line.text, width - wide);
            cx.p.textc(T::ui(TEXT).col(pal::CHALK).world(), left + wide, y, &text);
        }
        cx.p.alpha = solid;
    }

    /// With keys or a controller the first phrase is chosen at once.
    fn open_phrases(&mut self) {
        self.chat.phrases = true;
        self.focus = PHRASE_ID;
    }

    /// `typed`: what stands in the field; None while only the phrases are open.
    fn chat_open(&mut self, cx: &mut Cx, view: &SocialView, party: &PartyView, typed: Option<&String>) {
        let foot = cx.hh - FOOT - cx.s[3];
        let room = foot - (cx.hh * MENU_FOOT.0 + MENU_FOOT.1) - FIELD - 4.0 * PAD;
        let fitting = if self.chat.phrases || cx.h.lobby.on { ROWS } else { ((room / ROW) as usize).clamp(1, ROWS) };
        let height = fitting as f32 * ROW + FIELD + 3.0 * PAD;
        let (left, width) = place(cx);
        let area = r(left, foot - height, width, height);
        cx.p.shadow_cut(area, 12.0, 0.26, 16.0, Cut::Tr);
        cx.p.shape(area, Bx { cut: 16.0, top: fade(pal::INK, 0.93), bot: fade(pal::INK, 0.93), ..Bx::S });
        let text = r(area.x + 14.0, area.y + PAD, area.w - 28.0, fitting as f32 * ROW);
        if self.chat.phrases {
            self.chat_phrases(cx, text);
        } else {
            self.chat_lines(cx, text, fitting, view, party);
        }
        let field = r(area.x + PAD, area.b() - PAD - FIELD, area.w - 2.0 * PAD, FIELD);
        self.chat_field(cx, field, typed);
    }

    fn chat_lines(&mut self, cx: &mut Cx, area: R, fitting: usize, view: &SocialView, party: &PartyView) {
        if area.has(self.ptr.p) && !self.ghost && self.wheel.is_finite() {
            self.chat.back = (self.chat.back + self.wheel).max(0.0);
        }
        // the row at the top can be needed for a word to the player
        let refused = view.note.as_ref().map(|(words, _)| words.as_str());
        let hidden = self.chat.muted.last().cloned();
        let fitting = if refused.is_some() || hidden.is_some() { fitting.saturating_sub(1) } else { fitting };
        let rows = rows(&cx.p, &party.chat, area.w - ROW - 2.0, self.chat.back as usize + fitting);
        self.chat.back = self.chat.back.min(rows.len().saturating_sub(fitting) as f32);
        for (index, row) in rows.iter().skip(self.chat.back as usize).take(fitting).enumerate() {
            let y = area.b() - ROW * (index as f32 + 1.0);
            self.chat_row(cx, r(area.x, y, area.w, ROW), index as u32, row, colour(party, row.line));
        }
        if party.chat.is_empty() && refused.is_none() {
            let words = "Only your party reads this. Nothing is kept.";
            cx.p.textc(T::ui(TEXT).col(pal::DIM), area.x, area.b() - ROW * 0.5, words);
        }
        let y = area.y + ROW * 0.5;
        if let Some(words) = refused {
            let words = head(&cx.p, T::ui(TEXT), words, area.w);
            cx.p.textc(T::ui(TEXT).col(pal::AMBER), area.x, y, &words);
        } else if let Some((from, name)) = hidden {
            let words = format!("{} is hidden", head(&cx.p, T::ui(TEXT), &name, NAME_WIDTH));
            let wide = cx.p.textc(T::ui(TEXT).col(pal::DIM), area.x, y, &words);
            if self.chat_button(cx, SHOW_ID, r(area.x + wide + 10.0, area.y, 92.0, ROW), None, "Show again") {
                self.chat.muted.pop();
                ask(cx, SocialAct::Mute(from));
            }
        }
    }

    /// One row; behind the first one of somebody else stands the button that hides him.
    fn chat_row(&mut self, cx: &mut Cx, area: R, index: u32, row: &Row, colour: Col) {
        let line = row.line;
        let mut x = area.x;
        if row.first {
            let name = name_of(&cx.p, line);
            x += cx.p.textc(T::label(TEXT).col(colour), x, area.cy(), &name) + PAD;
        }
        let ink = if line.sent { pal::CHALK } else { pal::DIM };
        cx.p.textc(T::ui(TEXT).col(ink), x, area.cy(), &row.text);
        if !row.first || line.own {
            return;
        }
        let (lit, pressed) = self.hit(cx, ROW_ID + index, r(area.r() - ROW, area.y, ROW, ROW));
        let ink = mix(fade(pal::DIM, 0.55), pal::CORAL, lit);
        cx.p.icon(Icon::Blocked, vec2(area.r() - ROW * 0.5, area.cy()), 13.0, ink);
        if pressed && !self.chat.muted.iter().any(|(from, _)| *from == line.from) {
            self.chat.muted.push((line.from, line.name.clone()));
            ask(cx, SocialAct::Mute(line.from));
        }
    }

    fn chat_phrases(&mut self, cx: &mut Cx, area: R) {
        let columns = 2;
        let lines = CHAT_PHRASES.len().div_ceil(columns);
        let (wide, tall) = (area.w / columns as f32, area.h / lines as f32);
        for (index, words) in CHAT_PHRASES.iter().enumerate() {
            let at = vec2((index % columns) as f32 * wide, (index / columns) as f32 * tall);
            let place = r(area.x + at.x + 2.0, area.y + at.y + 2.0, wide - 4.0, tall - 4.0);
            if self.chat_button(cx, PHRASE_ID + index as u32, place, None, words) {
                self.chat.phrases = false;
                ask(cx, SocialAct::Phrase(index as u8));
            }
        }
    }

    fn chat_field(&mut self, cx: &mut Cx, area: R, typed: Option<&String>) {
        let close = r(area.r() - FIELD, area.y, FIELD, FIELD);
        let phrases = r(close.x - 90.0, area.y + 3.0, 84.0, FIELD - 6.0);
        let field = r(area.x, area.y, phrases.x - PAD - area.x, FIELD);
        let (lit, pressed) = self.hit(cx, FIELD_ID, field);
        if pressed {
            self.chat.phrases = false;
            if typed.is_none() {
                ask(cx, SocialAct::Type(SocialField::Chat));
            }
        }
        let ground = mix(hex(0x111A30), hex(0x1B2745), lit);
        cx.p.shape(field, Bx { cut: CLIPPED, top: ground, bot: ground, ..Bx::S });
        let foot = if typed.is_some() { pal::AMBER } else { fade(pal::CHALK, 0.3) };
        cx.p.rect(r(field.x, field.b() - 2.0, field.w, 2.0), 0.0, foot);
        self.chat_typed(cx, field, typed);
        let words = if self.chat.phrases { "Lines" } else { "Phrases" };
        if self.chat_button(cx, PHRASES_ID, phrases, None, words) {
            if self.chat.phrases {
                self.chat.phrases = false;
            } else {
                self.open_phrases();
            }
        }
        let (lit, pressed) = self.hit(cx, CLOSE_ID, close);
        cx.p.icon(Icon::Close, close.c(), 13.0, mix(pal::DIM, pal::CORAL, lit));
        if pressed {
            self.chat.phrases = false;
            if typed.is_some() {
                ask(cx, SocialAct::Cancel);
            }
        }
    }

    /// What stands in the field, with the cursor behind it.
    fn chat_typed(&mut self, cx: &mut Cx, field: R, typed: Option<&String>) {
        let (x, y) = (field.x + 11.0, field.cy() - 1.0);
        let words = typed.map_or("", String::as_str);
        let letters = words.chars().count();
        let mut room = field.w - 26.0;
        if letters >= COUNT_FROM {
            let ink = if letters >= CHAT_LETTERS { pal::AMBER } else { pal::DIM };
            let count = format!("{letters}/{CHAT_LETTERS}");
            room -= cx.p.tw(T::ui(TEXT), &count) + PAD;
            cx.p.textc(T::ui(TEXT).right().col(ink), field.r() - CLIPPED, y, &count);
        }
        if words.is_empty() {
            cx.p.textc(T::ui(TEXT).col(pal::DIM), x + 5.0, y, "Write to your party");
        }
        let shown = tail(&cx.p, T::ui(TEXT), words, room);
        let end = x + cx.p.textc(T::ui(TEXT).col(pal::CHALK), x, y, shown);
        if typed.is_some() && (self.still || cx.h.time.fract() < 0.55) {
            cx.p.rect(r(end + 1.5, y - 9.0, 2.0, 18.0), 0.0, pal::AMBER);
        }
    }

    fn chat_button(&mut self, cx: &mut Cx, id: u32, area: R, icon: Option<Icon>, words: &str) -> bool {
        let (lit, pressed) = self.hit(cx, id, area);
        let field = fade(mix(hex(0x31456C), hex(0x5471A6), lit), 0.94);
        cx.p.shape(area, Bx { cut: (area.h * 0.24).min(CLIPPED), top: field, bot: field, ..Bx::S });
        let style = T::label((area.h * 0.62).min(TEXT)).col(pal::CHALK);
        let sign = if icon.is_some() { 20.0 } else { 0.0 };
        let words = head(&cx.p, style, words, area.w - 10.0 - sign);
        let x = area.cx() - (cx.p.tw(style, &words) + sign) * 0.5;
        if let Some(icon) = icon {
            cx.p.icon(icon, vec2(x + 7.0, area.cy()), 13.0, pal::CHALK);
        }
        cx.p.textc(style, x + sign, area.cy(), &words);
        pressed
    }
}
