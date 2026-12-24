//! The lobby (docs/HOME.md): a bar along the top, five pages under it, and the player's figure in the middle.
//!
//! The figures and their discs are part of the 3D picture. The application says where they stand
//! (`LobbyView::discs`) and which page is open (`LobbyView::page`), so that camera and page change together.
//! This file holds what all pages share; each page has a file of its own.
use crate::draw::*;
use crate::motion::{ease, step, BASE};
use crate::{Cx, Ui};
use pal_core::lobby::{LobbyAct, LobbyPage};
use pal_core::UiAction;

mod bar;
mod circles;
mod locker;
mod modes;
mod people;
mod play;
mod profile;
mod quests;
mod shop;

/// Free space at the left, right and lower edge, and where the pages begin; design units.
const MARGIN: f32 = 32.0;
/// Free space between the bar and a page.
const BELOW_BAR: f32 = 16.0;
/// Seconds one page takes to follow another, and how far it comes in from the side.
const TURN_TIME: f32 = 0.18;
const TURN_WAY: f32 = 36.0;
/// Radians the figure turns for each unit the mouse is dragged: 180 degrees for 400 units.
const TURN_PER_UNIT: f32 = 0.0079;
/// The figure can be taken hold of within this distance from the middle.
const FIGURE_HALF: f32 = 170.0;

/// What the lobby remembers between two frames.
#[derive(Default)]
pub(crate) struct State {
    page: LobbyPage,
    /// Seconds since the page came, and from which side: 1 = from the right.
    age: f32,
    side: f32,
    /// The page with the eight modes lies over Play; `modes_k` = how far it is open.
    modes: bool,
    modes_k: f32,
    /// "Quit?" is being asked.
    leave: bool,
    leave_k: f32,
    /// The coral line in the bar: left edge and width.
    line: Option<[f32; 2]>,
    /// The Quests page: the story in view, a reward being celebrated.
    quests: quests::State,
    /// Where the mouse was while it turns the figure.
    drag: Option<f32>,
}

impl State {
    fn follow(&mut self, page: LobbyPage, dt: f32) {
        if page == self.page {
            self.age += dt;
            return;
        }
        self.side = if (page as u8) > (self.page as u8) { 1.0 } else { -1.0 };
        self.page = page;
        self.age = 0.0;
        self.modes = false;
    }
}

impl Ui {
    /// Steps to the neighbouring page: Q and E, or the shoulder buttons.
    pub fn lobby_step(&mut self, by: i8) -> Option<UiAction> {
        if self.lobby.leave || self.lobby.modes {
            return None;
        }
        let next = self.lobby.page.step(by.into());
        (next != self.lobby.page).then_some(UiAction::Lobby(LobbyAct::Page(next)))
    }

    /// Esc or B: closes what lies on top, else goes back to Play. None: there is nothing to go back from.
    pub fn lobby_back(&mut self) -> Option<UiAction> {
        if self.lobby.leave {
            self.lobby.leave = false;
        } else if self.lobby.modes {
            self.lobby.modes = false;
        } else if self.lobby.page != LobbyPage::Play {
            return Some(UiAction::Lobby(LobbyAct::Page(LobbyPage::Play)));
        }
        None
    }

    /// The whole screen.
    pub(crate) fn lobby(&mut self, cx: &mut Cx) {
        let view = cx.h;
        self.lobby.follow(view.lobby.page, cx.dt);
        let come = if self.still { 1.0 } else { ease(self.lobby.age / TURN_TIME) };
        let solid = cx.p.alpha;
        let top = bar::height(cx) + BELOW_BAR + cx.s[1];
        let width = cx.w - 2.0 * MARGIN - cx.s[0] - cx.s[2];
        let area = r(MARGIN + cx.s[0], top, width, cx.hh - top - MARGIN - cx.s[3]);
        let moved = area.mv(self.lobby.side * TURN_WAY * (1.0 - come), 0.0);

        let asked = self.lobby.leave;
        self.ghost |= asked;
        cx.p.alpha = solid * come;
        match self.lobby.page {
            LobbyPage::Play => self.page_play(cx, moved),
            LobbyPage::Locker => self.page_locker(cx, moved),
            LobbyPage::Shop => self.page_shop(cx, moved),
            LobbyPage::Quests => self.page_quests(cx, moved),
            LobbyPage::Profile => self.page_profile(cx, moved),
        }
        cx.p.alpha = solid;
        // the chat belongs to the page with the party, not to the page of modes that lies over it
        if self.lobby.page == LobbyPage::Play && self.lobby.modes_k < 1.0 {
            let below = self.ghost;
            self.ghost |= self.lobby.modes;
            self.chat(cx, come * (1.0 - self.lobby.modes_k));
            self.ghost = below;
        }
        self.lobby_bar(cx);
        self.social(cx);
        if !self.build.is_empty() {
            let style = T::label(14.0).right().col(pal::CORAL).world();
            cx.p.textc(style, area.r(), cx.hh - 14.0 - cx.s[3], &self.build);
        }
        if asked {
            self.ghost = false;
        }
        self.leave_question(cx);
        self.turn_figure(cx);
    }

    /// Dragging beside every control turns the figure.
    fn turn_figure(&mut self, cx: &mut Cx) {
        let free = self.hovered == 0 && !self.lobby.modes && !self.lobby.leave;
        let under_bar = self.ptr.p.y > cx.s[1] + bar::height(cx);
        let near = under_bar && (self.ptr.p.x - cx.w * 0.5).abs() < FIGURE_HALF;
        if self.ptr.press && free && near {
            self.lobby.drag = Some(self.ptr.p.x);
        }
        if !self.ptr.down {
            self.lobby.drag = None;
        }
        if let Some(was) = self.lobby.drag.replace_if_some(self.ptr.p.x) {
            let by = (self.ptr.p.x - was) * TURN_PER_UNIT;
            if by != 0.0 {
                cx.act.push(UiAction::Lobby(LobbyAct::Turn(by)));
            }
        }
    }

    /// A small button: `strong` in coral, else in ink. Returns whether it was pressed.
    fn lobby_button(&mut self, cx: &mut Cx, id: u32, area: R, words: &str, strong: bool) -> bool {
        let (lit, clicked) = self.hit(cx, id, area);
        let sink = if self.still { 0.0 } else { 1.5 * self.pressed(id) };
        let face = area.mv(0.0, sink);
        let cut = face.h * 0.26;
        let (top, foot) = if strong {
            (mix(hex(0xFF8A62), hex(0xFFA27C), lit), mix(hex(0xF4553A), hex(0xFF6B4C), lit))
        } else {
            (mix(hex(0x3A5082), hex(0x5673AE), lit), mix(hex(0x2A3C66), hex(0x3F588E), lit))
        };
        let side = mix(foot, pal::DEEP, 0.62);
        cx.p.shape(area.mv(0.0, 3.0), Bx { cut, top: side, bot: side, ..Bx::S });
        cx.p.shape(face, Bx { cut, top, bot: foot, ..Bx::S });
        cx.p.rect(r(face.x, face.y, face.w - cut, 1.2), 0.0, fade(pal::WHITE, 0.30));
        let (style, text) = shortened(&cx.p, T::label((face.h * 0.46).min(20.0)).mid(), words, face.w - 14.0);
        cx.p.textc(style.col(pal::CHALK), face.cx(), face.cy(), &text);
        clicked
    }

    /// How far something is on, 0 to 1, remembered under `id`.
    fn lobby_fade(&mut self, id: u32, on: bool, dt: f32) -> f32 {
        let still = self.still;
        let state = self.hot.entry(id).or_insert([0.0; 3]);
        if still {
            state[0] = on as u8 as f32;
        } else {
            step(&mut state[0], on, BASE, dt);
        }
        ease(state[0])
    }
}

/// `Option::replace`, but only where something stands already.
trait ReplaceIfSome {
    fn replace_if_some(&mut self, value: f32) -> Option<f32>;
}

impl ReplaceIfSome for Option<f32> {
    fn replace_if_some(&mut self, value: f32) -> Option<f32> {
        self.as_mut().map(|old| std::mem::replace(old, value))
    }
}

/// Text that fits `width`: first a little smaller, then cut off with three dots.
fn shortened(p: &Painter, mut style: T, text: &str, width: f32) -> (T, String) {
    let full = p.tw(style, text);
    if full <= width {
        return (style, text.into());
    }
    style.size *= (width / full).max(0.82);
    let mut rest = text.to_string();
    while p.tw(style, &rest) > width && rest.pop().is_some() {
        let short = format!("{}...", rest.trim_end());
        if p.tw(style, &short) <= width {
            return (style, short);
        }
    }
    (style, rest)
}

/// A heading in the large face with a dry stroke of coral under it. Returns its width.
fn heading(ui: &Ui, cx: &mut Cx, x: f32, base: f32, cap: f32, words: &str) -> f32 {
    let style = crate::display::Style::cream(cap).wear(0.35);
    let width = crate::display::line(&mut cx.p, style, x, base, words, |_| crate::display::Pose::REST);
    let from = pal_core::vec2(x + 1.0, base + cap * 0.42);
    ui.stroke(cx, from, width * 0.94, cap * 0.20, pal::CORAL, 1.0, 5.0, 0.5);
    width
}
