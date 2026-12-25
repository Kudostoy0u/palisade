//! What a free disc offers while there is no line to the online service: one honest sentence, and in a team the
//! choice between a bot and an empty place.
use super::{heading, NARROW};
use crate::draw::*;
use crate::motion::{ease, step, SLOW};
use crate::{Cx, Ui};
use pal_core::{Fill, HomeAct, PlaceKind, UiAction};

const BOT_ID: u32 = 8420;
const EMPTY_ID: u32 = 8421;
const CLOSE_ID: u32 = 8422;

const WORDS: &str = "Playing with friends needs the online service. It is not reachable right now.";
/// Size of the panel without and with the choice, design units.
const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 198.0;
const CHOICE: f32 = 84.0;
const INSIDE: f32 = 30.0;
const BUTTON: f32 = 42.0;
const LINE: f32 = 23.0;

#[derive(Default)]
pub(super) struct State {
    /// The disc that was pressed.
    disc: Option<usize>,
    /// The disc the panel speaks of, also while it closes.
    shown: usize,
    /// How far the panel is open, 0 to 1.
    k: f32,
}

impl State {
    pub(super) fn open(&mut self, disc: usize) {
        self.disc = Some(disc);
        self.shown = disc;
    }

    pub(super) fn is_open(&self) -> bool {
        self.disc.is_some()
    }

    pub(super) fn close(&mut self) {
        self.disc = None;
    }
}

/// What happens to a place nobody has taken, where the player can decide it.
fn choice(kind: Option<PlaceKind>) -> Option<Fill> {
    match kind {
        Some(PlaceKind::Bot) => Some(Fill::Bot),
        Some(PlaceKind::Empty) => Some(Fill::Empty),
        _ => None,
    }
}

impl Ui {
    pub(super) fn offline_panel(&mut self, cx: &mut Cx) {
        let open = self.lobby.offline.is_open();
        step(&mut self.lobby.offline.k, open, SLOW, cx.dt);
        let k = if self.still { open as u8 as f32 } else { ease(self.lobby.offline.k) };
        if k <= 0.01 {
            return;
        }
        let disc = self.lobby.offline.shown;
        let now = choice(cx.h.home.places.get(disc).map(|place| place.kind));
        let high = HEIGHT + if now.is_some() { CHOICE } else { 0.0 };
        let solid = std::mem::replace(&mut cx.p.alpha, k);
        cx.p.rect(r(0.0, 0.0, cx.w, cx.hh), 0.0, fade(pal::DEEP, 0.50));
        let panel = r((cx.w - WIDTH) * 0.5, (cx.hh - high) * 0.5 + 14.0 * (1.0 - k), WIDTH, high);
        cx.p.panel(panel, 26.0, Cut::Tr, 1.15);
        let left = panel.x + INSIDE;
        let wide = panel.w - 2.0 * INSIDE;
        heading(self, cx, left, panel.y + 54.0, 23.0, "INVITE A FRIEND");
        cx.p.wrap(T::ui(16.0).col(pal::CHALK), left, panel.y + 92.0, wide, LINE, WORDS);
        if open {
            self.offline_buttons(cx, panel, disc, now);
        }
        cx.p.alpha = solid;
    }

    fn offline_buttons(&mut self, cx: &mut Cx, panel: R, disc: usize, now: Option<Fill>) {
        let left = panel.x + INSIDE;
        let wide = panel.w - 2.0 * INSIDE;
        if let Some(now) = now {
            let row = panel.b() - INSIDE - 2.0 * BUTTON - 14.0;
            cx.p.textc(T::label(NARROW).col(pal::DIM), left, row - 16.0, "Until then this place");
            let half = (wide - 12.0) * 0.5;
            let choices = [(BOT_ID, "Goes to a bot", Fill::Bot), (EMPTY_ID, "Stays empty", Fill::Empty)];
            for (index, (id, words, fill)) in choices.into_iter().enumerate() {
                let area = r(left + index as f32 * (half + 12.0), row, half, BUTTON);
                if self.lobby_button(cx, id, area, words, fill == now) && fill != now {
                    cx.act.push(UiAction::Home(HomeAct::Fill(disc as u8, fill)));
                }
            }
        }
        let close = r(left, panel.b() - INSIDE - BUTTON + 4.0, wide, BUTTON);
        let beside = self.ptr.press && !panel.has(self.ptr.p);
        if self.lobby_button(cx, CLOSE_ID, close, "Close", now.is_none()) || beside {
            self.lobby.offline.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_place_in_the_team_offers_a_choice() {
        assert!(choice(Some(PlaceKind::Bot)) == Some(Fill::Bot) && choice(Some(PlaceKind::Empty)) == Some(Fill::Empty));
        assert!(choice(None).is_none(), "in Solo there is no such place");
        assert!(choice(Some(PlaceKind::Friend { ready: true, here: true })).is_none());
    }
}
