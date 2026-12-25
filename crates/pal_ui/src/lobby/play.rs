//! The page Play: quests of the day at the upper left, the chosen mode as a card and the large button below,
//! people at the right. The figures stand in the middle, see circles.rs.
use super::{bar::chit, heading, modes, shortened, NARROW, READ};
use crate::draw::*;
use crate::icons::Icon;
use crate::motion::{ease, step, SLOW};
use crate::{Cx, Ui};
use pal_core::{vec2, LobbyAct, LobbyPage, LobbyView, QuestAct, QuestList, QuestState, UiAction};

const PLAY_ID: u32 = 8100;
const MODE_ID: u32 = 8101;
/// First of the buttons that take the reward of a quest.
const TAKE_ID: u32 = 8110;

/// Width of the left column: a share of the screen within these limits. The left disc begins right of it.
const COLUMN: f32 = 0.195;
const COLUMN_LIMITS: [f32; 2] = [248.0, 272.0];
const PLAY_HEIGHT: f32 = 80.0;
const CARD_HEIGHT: f32 = 104.0;
const GAP: f32 = 14.0;
/// The line under the button.
const HINT: f32 = 30.0;
const QUEST: f32 = 50.0;
/// More room under a row whose button hangs lower than a bar does.
const UNDER_TAKE: f32 = 8.0;
/// Quests of the day in view.
const QUESTS: usize = 3;
/// The button of a finished quest, in the second line of its row.
const TAKE: [f32; 2] = [98.0, 23.0];

impl Ui {
    pub(super) fn page_play(&mut self, cx: &mut Cx, area: R) {
        step(&mut self.lobby.modes_k, self.lobby.modes, SLOW, cx.dt);
        let modes = if self.still { self.lobby.modes as u8 as f32 } else { ease(self.lobby.modes_k) };
        let solid = cx.p.alpha;
        let below = self.ghost;
        if modes < 0.99 {
            self.ghost |= self.lobby.modes;
            cx.p.alpha = solid * (1.0 - modes);
            shade(cx);
            let column = (cx.w * COLUMN).clamp(COLUMN_LIMITS[0], COLUMN_LIMITS[1]);
            self.circles(cx, area);
            self.today(cx, r(area.x, area.y + 22.0, column, 0.0));
            self.start(cx, r(area.x, area.y, column, area.h));
            self.people(cx, area);
            self.ghost = below;
        }
        if modes > 0.01 {
            self.ghost |= !self.lobby.modes;
            cx.p.alpha = solid * modes;
            self.modes_page(cx, area, modes);
            self.ghost = below;
        }
        cx.p.alpha = solid;
    }

    /// Mode card and the large button, standing on the lower edge of `column`.
    fn start(&mut self, cx: &mut Cx, column: R) {
        let home = &cx.h.home;
        // both rise into place, the button a little later than the card
        let (still, age) = (self.still, self.screen_t);
        let rise = |delay: f32| if still { 0.0 } else { 30.0 * (1.0 - ease((age - delay) * 2.6)) };
        let foot = column.b() - HINT - PLAY_HEIGHT;
        let button = r(column.x, foot + rise(0.12), column.w, PLAY_HEIGHT);
        let card = r(column.x, foot - GAP - CARD_HEIGHT + rise(0.04), column.w, CARD_HEIGHT);

        let (lit, clicked) = self.hit(cx, MODE_ID, card);
        modes::card(self, cx, card, home.mode, lit, true);
        let change = r(card.r() - 92.0, card.b() - 27.0, 84.0, 22.0);
        let style = T::label(NARROW).right().col(mix(hex(0xC9D2E4), pal::WHITE, lit));
        cx.p.textc(style, change.r() - 16.0, change.cy(), "Change");
        let tip = vec2(change.r() - 5.0, change.cy());
        cx.p.icon(Icon::ChevR, tip, 12.0, mix(pal::AMBER, pal::CORAL, lit));
        if clicked {
            self.lobby.modes = true;
        }

        if home.can_play {
            // the button lights what is around it, a little more under the pointer
            let beat = if self.still { 0.5 } else { self.pulse(cx.h.time, 0.28) };
            let glow = fade(pal::CORAL, 0.20 + 0.10 * beat);
            cx.p.shape(button.grow(12.0), Bx { rad: 20.0, soft: 44.0, top: glow, bot: glow, ..Bx::S });
        }
        let solid = cx.p.alpha;
        cx.p.alpha = solid * if home.can_play { 1.0 } else { 0.58 };
        let icon = if home.can_play { Icon::Play } else { Icon::Clock };
        self.primary = PLAY_ID;
        if self.play(cx, PLAY_ID, button, icon, &home.play) {
            if home.can_play {
                cx.act.push(UiAction::Play);
            } else {
                self.refused = true;
            }
        }
        cx.p.alpha = solid;
        let (style, hint) = shortened(&cx.p, T::label(17.0).col(pal::CHALK).world(), &home.hint, column.w);
        cx.p.textc(style, column.x + 2.0, column.b() - 6.0, &hint);
    }

    /// The quests of the day: what to do, how far it is, what it brings.
    fn today(&mut self, cx: &mut Cx, area: R) {
        let quests = &cx.h.lobby.today;
        if quests.is_empty() {
            return;
        }
        heading(self, cx, area.x, area.y + 18.0, 18.0, "TODAY");
        let mut y = area.y + 44.0;
        for (index, quest) in quests.iter().enumerate().take(QUESTS) {
            let all = quest.goal.max(1);
            let done = quest.done.min(all);
            let ready = done == all;
            let act = if ready { taking(&cx.h.lobby, index) } else { None };
            if let Some(act) = act {
                let (style, text) = shortened(&cx.p, T::label(19.0).col(pal::CHALK).world(), &quest.text, area.w);
                cx.p.textc(style, area.x, y + 10.0, &text);
                let button = r(area.r() - TAKE[0], y + 22.0, TAKE[0], TAKE[1]);
                let track = r(area.x, button.cy() - 3.0, area.w - TAKE[0] - 14.0, 6.0);
                cx.p.rect(track.grow(1.0), 0.0, fade(pal::DEEP, 0.55));
                cx.p.hgrad(track, mix(pal::HEALTH, pal::WHITE, 0.25), pal::HEALTH);
                if self.take_button(cx, TAKE_ID + index as u32, button, quest.reward) {
                    cx.act.push(UiAction::Lobby(act));
                }
                y += QUEST + UNDER_TAKE;
                continue;
            }
            let reward = quest.reward.to_string();
            let style = T::label(17.0).right().col(pal::CHALK).world();
            let width = cx.p.textc(style, area.r(), y + 8.0, &reward);
            chit(cx, area.r() - width - 6.0, y + 8.0, 15.0);
            let room = area.w - width - 40.0;
            let (style, text) = shortened(&cx.p, T::label(19.0).col(pal::CHALK).world(), &quest.text, room);
            cx.p.textc(style, area.x, y + 10.0, &text);
            let track = r(area.x, y + 26.0, area.w - 66.0, 6.0);
            cx.p.rect(track.grow(1.0), 0.0, fade(pal::DEEP, 0.55));
            let colour = if ready { pal::HEALTH } else { pal::AMBER };
            let part = track.w * done as f32 / all as f32;
            cx.p.hgrad(R { w: part, ..track }, mix(colour, pal::WHITE, 0.25), colour);
            let count = if ready { "Done".into() } else { format!("{done} / {all}") };
            cx.p.textc(T::ui(READ).right().col(pal::CHALK).world(), area.r(), track.cy() + 1.5, &count);
            y += QUEST;
        }
    }
}

/// What the button of a finished quest of the day does: it takes the reward. None: it was taken. As long as the
/// application has not said which, the button opens the page that knows.
fn taking(lobby: &LobbyView, index: usize) -> Option<LobbyAct> {
    match lobby.quests.day.get(index).map(|row| row.state) {
        Some(QuestState::Paid) => None,
        Some(QuestState::Ready) => Some(LobbyAct::Quests(QuestAct::Claim(QuestList::Day, index as u8))),
        _ => Some(LobbyAct::Page(LobbyPage::Quests)),
    }
}

/// Darkens the picture where type stands on it: at the left and a little at the foot. The middle stays clear.
fn shade(cx: &mut Cx) {
    let ink = hex(0x0C1428);
    cx.p.hgrad(r(0.0, 0.0, cx.w * 0.36, cx.hh), fade(ink, 0.66), fade(ink, 0.0));
    cx.p.hgrad(r(cx.w * 0.72, 0.0, cx.w * 0.28, cx.hh), fade(ink, 0.0), fade(ink, 0.46));
    cx.p.vgrad(r(0.0, cx.hh - 120.0, cx.w, 120.0), fade(ink, 0.0), fade(ink, 0.40));
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::QuestRow;

    #[test]
    fn a_finished_quest_offers_its_reward_once() {
        let state = |state| {
            let mut lobby = LobbyView::default();
            lobby.quests.day = vec![QuestRow::default(), QuestRow { state, ..Default::default() }];
            taking(&lobby, 1)
        };
        assert_eq!(state(QuestState::Ready), Some(LobbyAct::Quests(QuestAct::Claim(QuestList::Day, 1))));
        assert_eq!(state(QuestState::Paid), None, "taken already");
        assert_eq!(taking(&LobbyView::default(), 0), Some(LobbyAct::Page(LobbyPage::Quests)), "the page knows");
    }
}
