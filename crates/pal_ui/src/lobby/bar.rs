//! The bar along the top: wordmark, the pages, chits and level, Settings and Quit.
use super::{MARGIN, SMALL};
use crate::display::{self, Pose, Style};
use crate::draw::*;
use crate::icons::Icon;
use crate::motion::{ease, glide, step, SLOW};
use crate::{shop_art, Cx, Ui};
use pal_core::lobby::{LobbyAct, LobbyPage};
use pal_core::{vec2, UiAction};

/// Numbers of all controls of the lobby.
const LOBBY_IDS: std::ops::Range<u32> = 8000..10_000;
const TAB_ID: u32 = 8000;
const SETTINGS_ID: u32 = 8010;
const QUIT_ID: u32 = 8011;
const LEAVE_ID: u32 = 8012;
const STAY_ID: u32 = 8013;

/// Height of the bar on a plain screen, and below a camera housing, which already takes a strip of its own.
const HEIGHT: f32 = 64.0;
const HEIGHT_BELOW_HOUSING: f32 = 44.0;
const WORDMARK: f32 = 38.0;
/// Capitals of the page names, and free space on both sides of each.
const TAB_CAP: f32 = 15.0;
const TAB_PAD: f32 = 19.0;
const UNDERLINE: f32 = 4.0;
/// Seconds the coral line takes to the next page.
const GLIDE: f32 = 0.16;
const LEVEL_BAR: f32 = 156.0;

/// Height of the bar without the strip of the camera housing.
pub(super) fn height(cx: &Cx) -> f32 {
    if cx.s[1] > 10.0 { HEIGHT_BELOW_HOUSING } else { HEIGHT }
}

/// The pages in the bar: those the application names as finished, or all.
pub(super) fn pages(named: &[LobbyPage]) -> &[LobbyPage] {
    if named.is_empty() { &LobbyPage::ALL } else { named }
}

/// Whether left or right may lead from one control to another: not between bar and page, and on a page only to
/// what lies beside a control, not to something narrower above or below it.
pub(crate) fn beside(from: (u32, R), to: (u32, R)) -> bool {
    if !LOBBY_IDS.contains(&from.0) {
        return true;
    }
    let in_bar = |id: u32| (TAB_ID..=QUIT_ID).contains(&id);
    in_bar(from.0) == in_bar(to.0) && (to.1.c().x - from.1.c().x).abs() > from.1.w * 0.5
}

impl Ui {
    pub(super) fn lobby_bar(&mut self, cx: &mut Cx) {
        let top = cx.s[1];
        let high = height(cx);
        let foot = top + high;
        cx.p.vgrad(r(0.0, 0.0, cx.w, foot), fade(hex(0x0B1224), 0.95), fade(hex(0x1A2747), 0.90));
        cx.p.vgrad(r(0.0, foot, cx.w, 22.0), fade(pal::DEEP, 0.34), fade(pal::DEEP, 0.0));
        cx.p.rect(r(0.0, foot - 1.0, cx.w, 1.0), 0.0, fade(pal::WHITE, 0.16));
        let left = MARGIN + cx.s[0];
        let mark = WORDMARK.min(high * 0.72);
        let mark = Self::wordmark(cx, left - 4.0, top + high * 0.5 + mark * 0.26, mark, 1.0);
        self.tabs(cx, left + mark + 40.0, top);
        self.purse(cx, cx.w - MARGIN - cx.s[2], top + high * 0.5);
    }

    /// The cap of a key that turns the pages, with its left edge at `left`; returns its width.
    fn page_key(cx: &mut Cx, left: f32, middle: f32, label: &str) -> f32 {
        const HIGH: f32 = 22.0;
        let wide = crate::draw::key_w(&cx.p, HIGH, label);
        cx.p.key(vec2(left + wide * 0.5, middle), HIGH, label, 0.0);
        wide
    }

    fn tabs(&mut self, cx: &mut Cx, start: f32, top: f32) {
        let high = height(cx);
        let middle = top + high * 0.5;
        let mut x = start + Self::page_key(cx, start, middle, &self.keys.page_prev) + 10.0;
        let mut goal = None;
        for &page in pages(&cx.h.lobby.pages) {
            let style = Style { deep: 0.06, line: 0.05, shadow: 0.35, ..Style::cream(TAB_CAP) };
            let word = page.title().to_uppercase();
            let width = display::width(&cx.p, style, &word);
            let area = r(x, top, width + 2.0 * TAB_PAD, high);
            let open = page == cx.h.lobby.page;
            let (lit, clicked) = self.hit(cx, TAB_ID + page as u32, area);
            if clicked && !open {
                cx.act.push(UiAction::Lobby(LobbyAct::Page(page)));
            }
            if open {
                goal = Some([area.x, area.w]);
            }
            let lift = if self.still || open { 0.0 } else { 2.0 * lit };
            let ink = style.a(if open { 1.0 } else { 0.62 + 0.38 * lit });
            let base = middle + TAB_CAP * 0.5 - lift;
            display::line(&mut cx.p, ink, area.x + TAB_PAD, base, &word, |_| Pose::REST);
            if !open && lit > 0.01 {
                let line = area.w * 0.5 * lit;
                cx.p.rect(r(area.cx() - line * 0.5, area.b() - 2.0, line, 2.0), 0.0, fade(pal::CHALK, 0.7));
            }
            x = area.r();
        }
        Self::page_key(cx, x + 10.0, middle, &self.keys.page_next);
        let Some(goal) = goal else { return };
        let mut line = self.lobby.line.unwrap_or(goal);
        for (now, to) in line.iter_mut().zip(goal) {
            if self.still { *now = to } else { glide(now, to, GLIDE, cx.dt) }
        }
        self.lobby.line = Some(line);
        // the open page stands in a glow that rises from its line
        let glow = r(line[0], top + high * 0.30, line[1], high * 0.70);
        cx.p.vgrad(glow, fade(pal::CORAL, 0.0), fade(pal::CORAL, 0.34));
        cx.p.rect(r(line[0], top + high - UNDERLINE, line[1], UNDERLINE), 0.0, pal::CORAL);
        cx.p.rect(r(line[0], top + high - UNDERLINE, line[1], 1.0), 0.0, hex(0xFFC2A8));
    }

    /// From the right: Quit, Settings, level, chits.
    fn purse(&mut self, cx: &mut Cx, right: f32, middle: f32) {
        let square = |x: f32| r(x, middle - 20.0, 40.0, 40.0);
        if self.bar_square(cx, QUIT_ID, square(right - 40.0), Icon::Exit) {
            self.lobby.leave = true;
        }
        if self.bar_square(cx, SETTINGS_ID, square(right - 86.0), Icon::Gear) {
            cx.act.push(UiAction::OpenSettings);
        }
        let view = &cx.h.lobby;
        let mut x = right - 106.0;
        if view.level > 0 {
            x -= LEVEL_BAR;
            cx.p.textc(T::label(17.0).col(pal::CHALK), x, middle - 8.0, &format!("Level {}", view.level));
            // where the bar stands, in numbers: an empty bar alone looks broken
            let [marks, whole] = view.level_marks;
            if whole > 0 {
                let words = format!("{} / {}", shop_art::grouped(marks), shop_art::grouped(whole));
                let style = T::ui(SMALL).right().col(hex(0xC9D2E4));
                cx.p.textc(style, x + LEVEL_BAR, middle - 7.5, &words);
            }
            let done = if view.level_done.is_finite() { view.level_done.clamp(0.0, 1.0) } else { 0.0 };
            cx.p.rect(r(x, middle + 8.0, LEVEL_BAR, 5.0), 0.0, fade(pal::WHITE, 0.18));
            cx.p.hgrad(r(x, middle + 8.0, LEVEL_BAR * done, 5.0), hex(0x7FD8D0), pal::AQUA);
            x -= 26.0;
        }
        let Some(chits) = view.chits else { return };
        // it counts down when something is bought, and up after a match
        let purse = self.lobby.purse.get_or_insert_with(|| shop_art::Counter::at(chits));
        let number = shop_art::grouped(purse.follow(chits, cx.dt, self.still));
        x -= cx.p.textc(T::label(21.0).right().col(pal::CHALK), x, middle, &number) + 17.0;
        chit(cx, x, middle, 20.0);
    }

    fn bar_square(&mut self, cx: &mut Cx, id: u32, area: R, icon: Icon) -> bool {
        let (lit, clicked) = self.hit(cx, id, area);
        if lit > 0.01 {
            let field = fade(hex(0x4A669F), 0.85 * lit);
            cx.p.shape(area, Bx { cut: 10.0, top: field, bot: field, ..Bx::S });
        }
        let turn = if icon == Icon::Gear && !self.still { 0.5 * lit } else { 0.0 };
        cx.p.icon_rot(icon, area.c(), 23.0, turn, mix(hex(0xC9D2E4), pal::WHITE, lit));
        clicked
    }

    /// "Quit" asks once, in the middle of the screen.
    pub(super) fn leave_question(&mut self, cx: &mut Cx) {
        step(&mut self.lobby.leave_k, self.lobby.leave, SLOW, cx.dt);
        let k = if self.still { self.lobby.leave as u8 as f32 } else { ease(self.lobby.leave_k) };
        if k <= 0.01 {
            return;
        }
        let solid = std::mem::replace(&mut cx.p.alpha, k);
        cx.p.rect(r(0.0, 0.0, cx.w, cx.hh), 0.0, fade(pal::DEEP, 0.62));
        let panel = r(cx.w * 0.5 - 220.0, cx.hh * 0.5 - 100.0 + 14.0 * (1.0 - k), 440.0, 200.0);
        cx.p.panel(panel, 26.0, Cut::Tr, 1.15);
        super::heading(self, cx, panel.x + 32.0, panel.y + 60.0, 27.0, "QUIT PALISADE?");
        let party = cx.h.social.party.as_ref().is_some_and(|party| party.mates.len() > 1);
        let words = if party { "Your party goes on without you." } else { "See you on the Shoals." };
        cx.p.textc(T::ui(16.0).col(pal::DIM), panel.x + 32.0, panel.y + 96.0, words);
        if self.lobby.leave {
            let half = (panel.w - 64.0 - 14.0) * 0.5;
            let button = r(panel.x + 32.0, panel.b() - 72.0, half, 44.0);
            if self.lobby_button(cx, STAY_ID, button, "Stay", true) {
                self.lobby.leave = false;
            }
            if self.lobby_button(cx, LEAVE_ID, button.mv(half + 14.0, 0.0), "Quit", false) {
                cx.act.push(UiAction::Quit);
            }
        }
        cx.p.alpha = solid;
    }
}

/// A chit `size` high. `x` = its right edge.
pub(super) fn chit(cx: &mut Cx, x: f32, middle: f32, size: f32) {
    shop_art::chit(&mut cx.p, vec2(x - size * 0.40, middle), size, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: R = r(100.0, 100.0, 400.0, 100.0);
    const BELOW: R = r(420.0, 300.0, 60.0, 60.0);
    const RIGHT: R = r(700.0, 100.0, 80.0, 40.0);

    #[test]
    fn left_and_right_stay_on_the_page_and_go_only_to_what_lies_beside() {
        assert!(beside((9101, WIDE), (9001, RIGHT)));
        assert!(!beside((9101, WIDE), (9102, BELOW)));
        assert!(!beside((9101, WIDE), (TAB_ID, RIGHT)));
        assert!(beside((TAB_ID, WIDE), (SETTINGS_ID, RIGHT)));
    }

    #[test]
    fn a_page_that_is_not_finished_is_left_out() {
        assert_eq!(pages(&[]), LobbyPage::ALL);
        assert_eq!(pages(&[LobbyPage::Play, LobbyPage::Quests]), [LobbyPage::Play, LobbyPage::Quests]);
    }

    /// Settings, bag, map and all the others have numbers of their own and keep the search they had.
    #[test]
    fn screens_outside_the_lobby_are_not_restricted() {
        for id in [1, 7300, LOBBY_IDS.start - 1, LOBBY_IDS.end, u32::MAX] {
            assert!(beside((id, WIDE), (id, BELOW)) && beside((id, WIDE), (TAB_ID, RIGHT)));
        }
    }
}
