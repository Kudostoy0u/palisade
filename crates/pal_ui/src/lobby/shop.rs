//! The Item Shop, a page of the lobby. On the left the goods as tiles: one large thing of the week, four of
//! the day, everything else below them. On the right the thing itself stands in 3D
//! (`pal_app/src/hall/sale.rs`), and under it a card with what it costs and what can be done with it.
//!
//! * Shows a [`StoreView`] and answers with [`StoreAct`]; prices, money and ownership live in `pal_profile`.
//! * Buying takes holding the button for [`HOLD_TIME`]. The page never says "bought" by itself: the moment
//!   begins when the view comes back with the thing in it.
//! * No real money and no chance. What stands in front changes every day, but everything stays for sale at
//!   the same price, and the page says so.
//!
//! Start at [`Ui::page_shop`]. The app reads [`Ui::shop_stand`] every frame: what to show and how to turn it.
use crate::display::{self, Pose, Style};
use crate::draw::*;
use crate::hud::rar_word;
use crate::motion::{ease, SLOW};
use crate::shelf::{Shelf, Turn, REACH};
use crate::shop_art::{chit, fitted, flat, grouped, note, stamp, words};
use crate::{Cx, Ui};
use super::BELOW_BAR;
use layout::{Layout, Placed};
use pal_core::lobby::{LobbyAct, LobbyPage, StoreAct, StoreView};
use pal_core::{vec2, UiAction, Ware, WareRow, WareState};

mod layout;
#[cfg(test)]
mod tests;

/// Seconds the button is held to buy.
pub const HOLD_TIME: f32 = 0.6;
/// Seconds the moment after buying lasts.
const JOY_TIME: f32 = 1.6;
/// Not drawn for this many seconds: the next picture of the page is a new visit.
const AWAY: f32 = 0.3;

/// The goods, from the left edge of the page.
const GOODS_WIDTH: f32 = 728.0;
/// A heading fades out over this way below the top bar, design units.
const HEADING_FADE: f32 = 16.0;
/// How dark the world is behind the goods.
const SHADE: f32 = 0.80;
const CARD_GAP: f32 = 24.0;
const CARD_HEIGHT: f32 = 218.0;

/// A quiet button under the pointer, upper and lower edge.
const LIT_TOP: Col = hex(0x435C8C);
const LIT_FOOT: Col = hex(0x2C3E66);

/// Controls, see `Ui::hit`. The shop has 9000 to 9499.
const STAND_ID: u32 = 9000;
const BUY_ID: u32 = 9001;
const WEAR_ID: u32 = 9002;
const RETURN_ID: u32 = 9003;
const TILE_ID: u32 = 9100;
/// More tiles than this would run into the next page's controls.
const TILES_MAX: usize = 399;

/// What the 3D stand needs to know.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ShopStand {
    /// The chosen thing; None in an empty shop.
    pub id: Option<&'static str>,
    /// How far the player has turned it, radians; add it to the slow turning of the stand.
    pub turn: f32,
    /// 0 to 1 while the button is held.
    pub hold: f32,
    /// Seconds since the chosen thing was bought; None outside the moment.
    pub bought: Option<f32>,
    /// The player chose it himself; the page alone chooses the first one. A gesture is heard only then.
    pub picked: bool,
}

/// State of the page between frames.
#[derive(Default)]
pub(crate) struct Page {
    chosen: Option<&'static str>,
    picked: bool,
    shelf: Shelf,
    /// Seconds this visit has lasted.
    age: f32,
    /// The clock at the last picture of the page.
    drawn: Option<f32>,
    /// Seconds the button has been held.
    hold: f32,
    /// The key or controller button is down; told by the app.
    key_down: bool,
    /// The hold began with a key.
    key_hold: bool,
    /// Sent to be bought, waiting for the view to show it.
    asked: Option<&'static str>,
    /// Bought in this visit, and how long ago.
    joy: Option<(&'static str, f32)>,
    /// Seconds since a press that could do nothing.
    refused: f32,
    /// Seconds since another thing was chosen.
    since: f32,
    turn: Turn,
    /// The keys stood on something outside the goods in the last frame.
    key_outside: bool,
}

/// What the player did, as the app gets it.
fn act(act: StoreAct) -> UiAction {
    UiAction::Lobby(LobbyAct::Trade(act))
}

impl Page {
    /// A new visit starts with what stands in front.
    fn enter(&mut self, store: &StoreView) {
        let front = store.featured.first().or(store.daily.first()).copied();
        let chosen = front.or(store.rows.first().map(|row| row.id));
        *self = Page { chosen, refused: 9.0, key_down: self.key_down, ..Page::default() };
    }

    fn choose(&mut self, id: &'static str, out: &mut Vec<UiAction>) {
        self.picked = true;
        if self.chosen == Some(id) {
            return;
        }
        (self.chosen, self.hold, self.key_hold, self.since) = (Some(id), 0.0, false, 0.0);
        out.push(act(StoreAct::Look(id)));
    }

    /// Goes on with the clocks, and begins the moment when a thing asked for has arrived.
    fn advance(&mut self, store: &StoreView, dt: f32) {
        self.age += dt;
        self.refused += dt;
        self.since += dt;
        self.joy = self.joy.map(|(id, age)| (id, age + dt)).filter(|(_, age)| *age < JOY_TIME);
        if let Some(id) = self.asked.filter(|id| store.row(id).is_some_and(|row| row.state.have())) {
            (self.asked, self.joy) = (None, Some((id, 0.0)));
        }
        if self.chosen.is_none_or(|id| store.row(id).is_none()) {
            self.chosen = store.rows.first().map(|row| row.id);
        }
    }

    /// Seconds since this thing was bought, during the moment.
    fn joy_of(&self, id: &str) -> Option<f32> {
        self.joy.filter(|(bought, _)| *bought == id).map(|(_, age)| age)
    }
}

impl Ui {
    /// What the stand shows. Valid after [`Ui::frame`] with the shop open.
    pub fn shop_stand(&self) -> ShopStand {
        let page = &self.lobby.shop;
        let bought = page.chosen.and_then(|id| page.joy_of(id));
        let hold = (page.hold / HOLD_TIME).min(1.0);
        ShopStand { id: page.chosen, turn: page.turn.angle, hold, bought, picked: page.picked }
    }

    /// What every other page does not need, once per frame before [`Ui::frame`]. `holding`: the key or button
    /// that chooses is down, because buying needs a hold. `turn`: radians from the right stick.
    pub fn shop_keys(&mut self, holding: bool, turn: f32) {
        let here = self.lobby.page == LobbyPage::Shop;
        self.lobby.shop.key_down = holding && here;
        if here && turn != 0.0 {
            self.lobby.shop.turn.by(turn);
        }
    }

    /// Second action of keys and controller: gives the chosen thing back, if it still can be.
    pub fn shop_return(&self, store: &StoreView) -> Option<UiAction> {
        let id = self.lobby.shop.chosen.filter(|_| self.lobby.page == LobbyPage::Shop)?;
        store.can_return.contains(&id).then_some(act(StoreAct::Return(id)))
    }

    /// The page in `area`, which is everything below the bar inside the margins; made for 1216 by 720 units.
    pub(crate) fn page_shop(&mut self, cx: &mut Cx, area: R) {
        let h = cx.h;
        let store = &h.lobby.store;
        let away = self.lobby.shop.drawn.is_none_or(|last| !(0.0..AWAY).contains(&(h.time - last)));
        if away {
            self.lobby.shop.enter(store);
            if let Some(id) = self.lobby.shop.chosen {
                cx.act.push(act(StoreAct::Look(id)));
            }
        }
        self.lobby.shop.drawn = Some(h.time);
        self.lobby.shop.advance(store, cx.dt);

        let goods = r(area.x, area.y, GOODS_WIDTH.min(area.w * 0.62), area.h);
        let x = goods.r() + CARD_GAP;
        let stage = r(x, area.y, area.r() - x, area.h - CARD_HEIGHT);
        self.inspect_stage(cx, stage);
        let mut turn = self.lobby.shop.turn;
        self.turn_by_hand(cx, STAND_ID, stage, &mut turn);
        self.lobby.shop.turn = turn;
        self.goods(cx, goods);
        self.card(cx, r(x, area.b() - CARD_HEIGHT, area.r() - x, CARD_HEIGHT));
    }

    fn goods(&mut self, cx: &mut Cx, area: R) {
        // a little wider than the tiles, so that the ring of the keys is not cut off
        // and up to the bar and the window's edge, under which they pass
        let view = r(area.x - 10.0, area.y - BELOW_BAR, area.w + 20.0, cx.hh - area.y + BELOW_BAR);
        // the picture behind the goods is quiet, and clear again beside them
        let quiet = area.x + area.w * 0.62;
        cx.p.rect(r(0.0, 0.0, quiet, cx.hh), 0.0, fade(pal::INK, SHADE));
        cx.p.hgrad(r(quiet, 0.0, area.r() + 120.0 - quiet, cx.hh), fade(pal::INK, SHADE), fade(pal::INK, 0.0));
        let h = cx.h;
        let layout = Layout::of(&h.lobby.store, area.w);
        let height = BELOW_BAR + layout.height + cx.hh - area.b();
        let numbered = || layout.placed.iter().enumerate().take(TILES_MAX);
        let tiles = numbered().filter(|(_, placed)| placed.row().is_some());
        let id_of = |index: usize| TILE_ID + index as u32;
        let fields: Vec<(u32, R)> = tiles.map(|(index, placed)| (id_of(index), placed.area().mv(0.0, BELOW_BAR))).collect();
        let mut shelf = self.lobby.shop.shelf;
        self.move_shelf(cx, &mut shelf, view, height, &fields);
        self.lobby.shop.shelf = shelf;
        self.keys_to_chosen(&layout);

        self.on_shelf(cx, shelf, view, height, &fields, |ui, cx| {
            for (index, placed) in numbered() {
                let turn = 0.025 * index.min(9) as f32;
                let late = if ui.still { 1.0 } else { ease((ui.lobby.shop.age - turn) / SLOW) };
                let place = placed.area().mv(area.x, area.y - shelf.at + 22.0 * (1.0 - late));
                if place.b() + REACH < view.y || place.y - REACH > view.b() {
                    continue;
                }
                let alpha = cx.p.alpha;
                cx.p.alpha = alpha * late;
                if matches!(placed, Placed::Heading(..)) {
                    cx.p.alpha *= ui.in_sight(place.y.max(view.y + 10.0), place.y + 32.0);
                }
                match placed {
                    Placed::Heading(_, name, note) => heading(cx, place, view.y, name, note),
                    Placed::Large(_, row) | Placed::Tile(_, row) => ui.good(cx, place, id_of(index), row),
                }
                cx.p.alpha = alpha;
            }
        });
        if layout.placed.is_empty() {
            cx.p.text(T::label(24.0).world(), area.x, area.y + 40.0, "Nothing on the quay today.");
        }
    }

    /// Coming back from the bar or the card, the keys land on the chosen thing, not on the nearest.
    fn keys_to_chosen(&mut self, layout: &Layout) {
        let on_goods = |id: u32| (TILE_ID..TILE_ID + TILES_MAX as u32).contains(&id);
        if self.foc_vis && on_goods(self.focus) && self.lobby.shop.key_outside {
            let mut rows = layout.placed.iter().map(Placed::row);
            let chosen = rows.position(|row| row.is_some_and(|row| Some(row.id) == self.lobby.shop.chosen));
            self.focus = chosen.map_or(self.focus, |index| TILE_ID + index as u32);
        }
        self.lobby.shop.key_outside = self.foc_vis && !on_goods(self.focus);
    }

    /// One thing among the goods, large or small.
    fn good(&mut self, cx: &mut Cx, area: R, id: u32, row: &WareRow) {
        let touch = self.field(cx, id, area);
        if touch.clicked || touch.reached {
            self.lobby.shop.choose(row.id, &mut cx.act);
        }
        let chosen = self.lobby.shop.chosen == Some(row.id);
        if chosen {
            self.primary = id;
            if touch.keyed {
                self.press_main(cx, row, true);
            }
        }
        let fresh = !chosen && cx.h.lobby.store.fresh.contains(&row.id);
        self.ware_tile(cx, area, row, chosen, fresh, touch.lit);
        let joy = self.lobby.shop.joy_of(row.id).map_or(0.0, |age| 1.0 - ease(age / 0.5));
        if joy > 0.0 {
            cx.p.shape(area, Bx { cut: 18.0, ..flat(fade(pal::AMBER, 0.60 * joy)) });
        }
    }

    /// Name, price and the buttons for the chosen thing.
    fn card(&mut self, cx: &mut Cx, area: R) {
        let h = cx.h;
        let store = &h.lobby.store;
        let Some(row) = self.lobby.shop.chosen.and_then(|id| store.row(id)) else { return };
        let alpha = cx.p.alpha;
        if let Some(age) = self.lobby.shop.joy_of(row.id) {
            cx.p.alpha = alpha * ease((JOY_TIME - age) / SLOW);
            stamp(&mut cx.p, vec2(area.cx(), area.y - 34.0), age, self.still, "YOURS");
        }
        cx.p.alpha = alpha;
        cx.p.shadow_cut(area, 26.0, 0.34, 24.0, Cut::Tr);
        cx.p.shape(area, Bx { cut: 24.0, ..flat(fade(pal::INK, 0.90)) });
        let inner = r(area.x + 24.0, area.y, area.w - 48.0, area.h);
        cx.p.alpha = alpha * if self.still { 1.0 } else { ease(self.lobby.shop.since / SLOW) };
        // the large tile already says the sentence, so the card says something else worth knowing
        let line = if store.featured.contains(&row.id) { note(row.ware) } else { &row.line };
        card_name(&mut cx.p, inner, row, line);
        cx.p.alpha = alpha;
        let returnable = store.can_return.contains(&row.id);
        card_words(&mut cx.p, r(inner.x, area.y + 116.0, inner.w, 0.0), row, store);

        let mut main = r(inner.x, area.b() - 78.0, inner.w, 58.0);
        if returnable {
            let back = r(main.x, main.y, 146.0, main.h);
            if self.shop_button(cx, RETURN_ID, back, "Take back", false) {
                cx.act.push(act(StoreAct::Return(row.id)));
            }
            main = r(back.r() + 12.0, main.y, main.w - 158.0, main.h);
        }
        self.main_button(cx, main, row);
        self.move_hold(cx, row);
    }

    fn main_button(&mut self, cx: &mut Cx, area: R, row: &WareRow) {
        match &row.state {
            WareState::Buy => self.buy_button(cx, area),
            WareState::Short(missing) => self.short_button(cx, area, row, *missing),
            WareState::Owned | WareState::Worn => {
                let resting = row.state == WareState::Owned;
                let label = if resting { words(row.ware).put_on } else { words(row.ware).take_off };
                if self.shop_button(cx, WEAR_ID, area, label, resting) {
                    cx.act.push(act(StoreAct::Wear(row.id)));
                }
            }
            WareState::Earned(how) => {
                cx.p.shape(area, Bx { cut: 16.0, border: 1.5, ..flat(fade(pal::TEXT, 0.30)) });
                cx.p.textc(T::label(21.0).mid().col(fade(pal::TEXT, 0.86)), area.cx(), area.cy(), how);
            }
        }
    }

    /// Coral when it is the thing to do, otherwise quiet.
    fn shop_button(&mut self, cx: &mut Cx, id: u32, area: R, label: &str, strong: bool) -> bool {
        let (lit, pressed) = self.hit(cx, id, area);
        let area = area.mv(0.0, 2.0 * self.pressed(id));
        let ground = if strong { mix(pal::CORAL, hex(0xFF8A6C), lit) } else { mix(pal::NAVY2, LIT_TOP, lit) };
        let foot = if strong { pal::CORAL_D } else { mix(pal::NAVY, LIT_FOOT, lit) };
        cx.p.shape(area, Bx { cut: 16.0, top: ground, bot: foot, ..Bx::S });
        cx.p.textc(T::label(24.0).mid().col(pal::CHALK), area.cx(), area.cy(), label);
        pressed
    }

    fn buy_button(&mut self, cx: &mut Cx, area: R) {
        let (lit, _) = self.hit(cx, BUY_ID, area);
        self.lobby.shop.key_hold |= self.fire == BUY_ID;
        let share = (self.lobby.shop.hold / HOLD_TIME).min(1.0);
        let area = area.mv(0.0, 4.0 * share.min(0.5));
        let (top, bot) = (mix(hex(0x8F3A2C), hex(0xA8452F), lit), hex(0x74291F));
        cx.p.shape(area, Bx { cut: 16.0, top, bot, ..Bx::S });
        // at rest the button is whole coral; while it is held the colour runs in from the left
        let filled = if share > 0.0 { share } else { 1.0 };
        cx.p.set_clip(Some((area, 0.0, 16.0, Cut::Tr)));
        let ground = mix(pal::CORAL, hex(0xFF8A6C), lit);
        let cut = if filled > 0.94 { 16.0 } else { 0.0 };
        let fill = Bx { cut, top: ground, bot: pal::CORAL_D, ..Bx::S };
        cx.p.shape(r(area.x, area.y, area.w * filled, area.h), fill);
        cx.p.set_clip(None);
        let by_key = self.foc_vis && self.keys.accept == "LMB";
        let label = if by_key { "ENTER".to_string() } else { self.keys.accept.clone() };
        let text = T::label(24.0).col(pal::CHALK);
        let (key, words) = (key_w(&cx.p, 28.0, &label), cx.p.tw(text, "Hold to buy"));
        let left = area.cx() - (key + 14.0 + words) * 0.5;
        cx.p.key(vec2(left + key * 0.5, area.cy()), 28.0, &label, 0.0);
        cx.p.textc(text, left + key + 14.0, area.cy(), "Hold to buy");
    }

    /// Not enough yet: how much there is already, and what is missing.
    fn short_button(&mut self, cx: &mut Cx, area: R, row: &WareRow, missing: u32) {
        let (_, pressed) = self.hit(cx, BUY_ID, area);
        if pressed {
            self.press_main(cx, row, false);
        }
        let shake = (1.0 - self.lobby.shop.refused / 0.3).max(0.0);
        let swing = if self.still { 0.0 } else { (self.lobby.shop.refused * 60.0).sin() * 5.0 * shake };
        let area = area.mv(swing, 0.0);
        cx.p.shape(area, Bx { cut: 16.0, ..flat(pal::NAVY) });
        let have = 1.0 - missing as f32 / row.price.max(1) as f32;
        let track = r(area.x + 18.0, area.b() - 18.0, area.w - 36.0, 6.0);
        cx.p.rect(track, 0.0, fade(pal::TEXT, 0.16));
        cx.p.rect(r(track.x, track.y, track.w * have.clamp(0.0, 1.0), track.h), 0.0, pal::AMBER);
        let ink = mix(fade(pal::TEXT, 0.88), pal::CORAL, shake);
        let words = to_go(missing, cx.h.lobby.store.matches_to(missing));
        let style = fitted(&cx.p, T::label(23.0).mid().col(ink), area.w - 36.0, &words);
        cx.p.textc(style, area.cx(), area.cy() - 9.0, &words);
    }

    /// The main thing to do with a row, asked for by key or button.
    fn press_main(&mut self, cx: &mut Cx, row: &WareRow, by_key: bool) {
        match row.state {
            WareState::Buy => self.lobby.shop.key_hold = by_key,
            WareState::Owned | WareState::Worn => cx.act.push(act(StoreAct::Wear(row.id))),
            WareState::Short(_) | WareState::Earned(_) => self.lobby.shop.refused = 0.0,
        }
    }

    /// Holding the button; at the end of it the thing is asked for, once.
    fn move_hold(&mut self, cx: &mut Cx, row: &WareRow) {
        let by_mouse = self.held == BUY_ID && self.ptr.down;
        self.lobby.shop.key_hold &= self.lobby.shop.key_down;
        let page = &mut self.lobby.shop;
        let can = row.state == WareState::Buy && page.asked.is_none();
        if can && (by_mouse || page.key_hold) {
            page.hold += cx.dt;
            if page.hold >= HOLD_TIME {
                (page.hold, page.key_hold, page.asked) = (0.0, false, Some(row.id));
                cx.act.push(act(StoreAct::Buy(row.id)));
                self.held = 0;
            }
        } else {
            page.hold = (page.hold - cx.dt * 3.0).max(0.0);
            // nobody answered, for example because the profile could not be saved: allow another try
            if page.asked.is_some() && !by_mouse && !page.key_down {
                page.asked = None;
            }
        }
    }
}

/// Name of a group and a note at the right end, straight over the world. It is gone before it reaches `bar`,
/// the lower edge of the top bar: display letters are not cut off by a scroll area.
fn heading(cx: &mut Cx, area: R, bar: f32, name: &str, note: &str) {
    let seen = ((area.y - bar) / HEADING_FADE).clamp(0.0, 1.0);
    if seen <= 0.0 {
        return;
    }
    let alpha = cx.p.alpha;
    cx.p.alpha = alpha * seen;
    let line = area.y + 21.0;
    let words = name.to_uppercase();
    if display::can(&words) {
        display::line(&mut cx.p, Style::cream(19.0), area.x, line + 9.0, &words, |_| Pose::REST);
    } else {
        cx.p.textc(T::label(24.0).col(pal::CHALK).world(), area.x, line, name);
    }
    cx.p.textc(T::label(18.0).right().col(fade(pal::TEXT, 0.88)).world(), area.r(), line, note);
    cx.p.alpha = alpha;
}

fn card_name(p: &mut Painter, area: R, row: &WareRow, sentence: &str) {
    let name = row.name.to_uppercase();
    let line = area.y + 48.0;
    if display::can(&name) {
        let mut style = Style::cream(27.0);
        style.cap *= ((area.w - 12.0) / display::width(p, style, &name)).min(1.0);
        display::line(p, style, area.x, line, &name, |_| Pose::REST);
    } else {
        p.text(T::label(32.0).col(pal::CHALK), area.x, line, &row.name);
    }
    let tone = rar_word(Some(row.rarity));
    let after = p.text(T::label(18.0).col(tone), area.x, line + 32.0, words(row.ware).kind);
    let text = fitted(p, T::ui(16.0).col(fade(pal::TEXT, 0.88)), area.w - after - 12.0, sentence);
    p.text(text, area.x + after + 12.0, line + 31.0, sentence);
}

/// What is missing, and about how much playing that is.
fn to_go(missing: u32, matches: Option<u32>) -> String {
    let missing = grouped(missing);
    match matches {
        Some(1) => format!("{missing} to go, about 1 match"),
        Some(matches) => format!("{missing} to go, about {matches} matches"),
        None => format!("{missing} to go"),
    }
}

/// One line that says what will be left, what is missing, what makes room, or what can still be undone.
fn card_words(p: &mut Painter, area: R, row: &WareRow, store: &StoreView) {
    let returnable = store.can_return.contains(&row.id);
    let (x, line) = (area.x, area.y);
    let text = T::ui(16.0).col(fade(pal::TEXT, 0.92));
    let words = match &row.state {
        WareState::Buy => {
            let costs = p.textc(text, x, line, "Costs");
            chit(p, vec2(x + costs + 17.0, line), 17.0, 1.0);
            let at = x + costs + 31.0;
            let price = p.textc(T::label(21.0).col(pal::AMBER), at, line, &grouped(row.price));
            let left = format!("Leaves you {}.", grouped(store.chits.saturating_sub(row.price)));
            p.textc(text.col(fade(pal::TEXT, 0.80)), at + price + 16.0, line, &left);
            return;
        }
        WareState::Short(_) => {
            format!("Costs {}. Four points in a match make one chit.", grouped(row.price))
        }
        WareState::Owned if matches!(row.ware, Ware::Gesture(_)) && store.gives_way.is_some() => {
            format!("On the wheel it takes the place of {}.", store.gives_way.unwrap_or_default())
        }
        WareState::Owned | WareState::Worn if returnable => {
            format!("Take it back for {} until your next match starts.", grouped(row.price))
        }
        WareState::Worn => format!("{}.", self::words(row.ware).in_use),
        WareState::Owned => "Yours to keep.".to_string(),
        WareState::Earned(_) => "You get it by playing.".to_string(),
    };
    p.textc(fitted(p, text, area.w, &words), x, line, &words);
}
