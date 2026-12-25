//! The page driven by a pointer and by keys, on a view that the test changes as the profile would.
use super::*;
use crate::Nav;
use pal_core::lobby::LobbyView;
use pal_core::{scene::UiDrawList, HudState, Rarity, Screen, Vec2, Ware};

const SIZE: Vec2 = Vec2::new(1280.0, 832.0);
const FRAME: f32 = 1.0 / 60.0;

struct Visit {
    ui: Ui,
    hud: HudState,
    list: UiDrawList,
}

fn row(id: &'static str, price: u32, state: WareState) -> WareRow {
    let (ware, rarity, set) = (Ware::Paint(id), Rarity::Rare, Some("Set"));
    let (name, line, colours) = (id.into(), "A line.".into(), Some([[200, 180, 90], [40, 50, 90]]));
    WareRow { id, ware, name, line, set, price, state, rarity, colours }
}

impl Visit {
    fn new(chits: u32, rows: Vec<WareRow>) -> Visit {
        let store = StoreView { chits, rows, ..Default::default() };
        let mouse = Vec2::splat(-9.0);
        let lobby = LobbyView { on: true, page: LobbyPage::Shop, store, ..Default::default() };
        let screen = Screen::Menu;
        let hud = HudState { screen, size: SIZE, scale: 1.0, dt: FRAME, mouse, lobby, ..Default::default() };
        let mut visit = Visit { ui: Ui::new().0, hud, list: UiDrawList::default() };
        visit.wait(0.5);
        visit
    }

    fn frame(&mut self) -> Vec<StoreAct> {
        self.hud.time += FRAME;
        let act = self.ui.frame(&self.hud, &mut self.list);
        self.hud.mouse_clicked = false;
        let mine = |act| match act {
            UiAction::Lobby(LobbyAct::Trade(act)) => Some(act),
            _ => None,
        };
        act.into_iter().filter_map(mine).collect()
    }

    fn wait(&mut self, seconds: f32) -> Vec<StoreAct> {
        (0..(seconds / FRAME).ceil() as usize).flat_map(|_| self.frame()).collect()
    }

    fn key(&mut self, key: Nav) -> Vec<StoreAct> {
        self.ui.nav(key);
        self.frame()
    }

    /// Where a control was drawn in the last frame.
    fn place(&self, id: u32) -> Option<Vec2> {
        self.ui.foc.iter().find(|control| control.0 == id).map(|control| control.1.c())
    }

    fn press(&mut self, id: u32) {
        self.hud.mouse = self.place(id).expect("the control is on the page") * Ui::unit(SIZE, 1.0);
        self.frame();
        (self.hud.mouse_down, self.hud.mouse_clicked) = (true, true);
    }
}

fn stock() -> Vec<WareRow> {
    vec![
        row("a", 200, WareState::Buy),
        row("b", 200, WareState::Buy),
        row("c", 900, WareState::Short(400)),
        row("d", 200, WareState::Owned),
        row("e", 0, WareState::Earned("Comes with level 40".into())),
    ]
}

#[test]
fn buying_takes_the_whole_hold_and_happens_once() {
    let mut visit = Visit::new(500, stock());
    visit.press(BUY_ID);
    assert_eq!(visit.wait(HOLD_TIME - 0.1), []);
    let asked = (0..12).any(|_| visit.frame() == [StoreAct::Buy("a")]);
    assert!(asked);
    assert!(visit.ui.shop_stand().bought.is_none(), "nothing has arrived yet");
    visit.hud.lobby.store.rows[0].state = WareState::Owned;
    visit.frame();
    assert!(visit.ui.shop_stand().bought.is_some());
    assert_eq!(visit.wait(1.0), [], "still held long after");
    visit.hud.mouse_down = false;
    assert_eq!(visit.wait(0.2), [], "letting go must not press the button that stands there now");
    visit.wait(JOY_TIME);
    assert!(visit.ui.shop_stand().bought.is_none());
}

#[test]
fn letting_go_early_buys_nothing() {
    let mut visit = Visit::new(500, stock());
    visit.press(BUY_ID);
    visit.wait(HOLD_TIME * 0.7);
    visit.hud.mouse_down = false;
    assert_eq!(visit.wait(1.0), []);
    assert_eq!(visit.ui.shop_stand().hold, 0.0);
}

#[test]
fn keys_choose_hold_and_wear() {
    let mut visit = Visit::new(500, stock());
    visit.key(Nav::Down);
    assert_eq!(visit.key(Nav::Right), [StoreAct::Look("b")]);
    visit.ui.shop_keys(true, 0.0);
    let mut act = visit.key(Nav::Accept);
    act.extend(visit.wait(0.8));
    assert_eq!(act, [StoreAct::Buy("b")]);
    visit.ui.shop_keys(false, 0.0);
    assert_eq!(visit.key(Nav::Right), [StoreAct::Look("c")]);
    assert_eq!(visit.key(Nav::Accept), [], "too expensive");
    assert_eq!(visit.key(Nav::Right), [StoreAct::Look("d")]);
    assert_eq!(visit.key(Nav::Accept), [StoreAct::Wear("d")]);
    for key in [Nav::Left, Nav::Left, Nav::Left, Nav::Down] {
        visit.key(key);
    }
    assert_eq!(visit.ui.shop_stand().id, Some("e"));
    assert_eq!(visit.key(Nav::Accept), [], "never sold");
}

#[test]
fn a_tap_of_a_key_buys_nothing() {
    let mut visit = Visit::new(500, stock());
    visit.ui.shop_keys(true, 0.0);
    visit.key(Nav::Accept);
    visit.ui.shop_keys(false, 0.0);
    assert_eq!(visit.wait(1.0), []);
}

#[test]
fn keys_come_back_from_the_card_to_the_chosen_thing() {
    let mut visit = Visit::new(500, stock());
    for key in [Nav::Down, Nav::Right, Nav::Right, Nav::Right] {
        visit.key(key);
    }
    assert_eq!(visit.ui.shop_stand().id, Some("d"));
    visit.key(Nav::Right);
    assert_eq!(visit.ui.focus, WEAR_ID);
    visit.key(Nav::Left);
    visit.frame();
    assert_eq!(visit.ui.shop_stand().id, Some("d"));
    assert_eq!(visit.ui.focus, TILE_ID + 4);
}

#[test]
fn taking_back_is_offered_only_while_it_is_possible() {
    let mut visit = Visit::new(500, stock());
    visit.press(TILE_ID + 4);
    visit.frame();
    visit.hud.mouse_down = false;
    visit.wait(0.1);
    assert_eq!(visit.ui.shop_stand().id, Some("d"));
    assert!(visit.place(RETURN_ID).is_none());
    visit.hud.lobby.store.can_return = vec!["d"];
    visit.frame();
    visit.press(RETURN_ID);
    visit.frame();
    visit.hud.mouse_down = false;
    assert_eq!(visit.frame(), [StoreAct::Return("d")]);
}

/// Every row can be reached with the keys, and the chosen one is always in sight.
#[test]
fn a_long_list_scrolls_with_the_keys() {
    let name = |index| &*Box::leak(format!("thing{index}").into_boxed_str());
    let names: Vec<&'static str> = (0..40).map(name).collect();
    let mut visit = Visit::new(500, names.iter().map(|id| row(id, 200, WareState::Buy)).collect());
    visit.key(Nav::Down);
    for name in names.iter().step_by(4).skip(1) {
        visit.key(Nav::Down);
        visit.wait(0.4);
        assert_eq!(visit.ui.shop_stand().id, Some(*name));
        let y = visit.place(visit.ui.focus).expect("on the page").y;
        assert!((80.0..SIZE.y - 32.0).contains(&y), "{name} at {y}");
    }
}

#[test]
fn odd_views_are_survived() {
    for size in [vec2(640.0, 400.0), vec2(1280.0, 800.0), vec2(2560.0, 1440.0), vec2(3440.0, 1440.0)] {
        for rows in [vec![], stock()] {
            let mut visit = Visit::new(u32::MAX, rows);
            visit.hud.size = size;
            visit.wait(0.1);
            visit.key(Nav::Accept);
            visit.key(Nav::Next);
            visit.hud.lobby.store.rows.clear();
            visit.wait(0.1);
            assert_eq!(visit.ui.shop_stand().id, None);
        }
    }
}

#[test]
fn right_leads_from_the_large_thing_to_the_card_and_not_into_the_bar() {
    let mut visit = Visit::new(500, stock());
    visit.hud.lobby.store.featured = vec!["a"];
    visit.frame();
    visit.key(Nav::Down);
    assert_eq!(visit.ui.shop_stand().id, Some("a"));
    visit.key(Nav::Right);
    assert_eq!(visit.ui.focus, BUY_ID);
}

/// The first thing is chosen by the page: a gesture there is not heard before the player touches it.
#[test]
fn the_page_tells_who_chose() {
    let mut visit = Visit::new(500, stock());
    let shown = visit.ui.shop_stand();
    assert!(shown.id.is_some() && !shown.picked);
    visit.press(TILE_ID + 1);
    visit.frame();
    visit.hud.mouse_down = false;
    visit.wait(0.1);
    assert!(visit.ui.shop_stand().picked);
}

#[test]
fn what_is_missing_is_said_in_matches_and_fits() {
    assert_eq!(to_go(300, Some(8)), "300 to go, about 8 matches");
    assert_eq!(to_go(12, Some(1)), "12 to go, about 1 match");
    assert_eq!(to_go(1_200, None), "1,200 to go");
    // the longest line at its full size, on the button as it is drawn at 1280 x 832
    let mut visit = Visit::new(500, stock());
    let button = 1280.0 - 2.0 * 32.0 - GOODS_WIDTH - CARD_GAP - 48.0;
    let painter = Painter::new(&mut visit.list, &visit.ui.font, &visit.ui.sheet, 1.0);
    let wide = painter.tw(T::label(23.0), &to_go(100_000, Some(99)));
    assert!(wide < button - 36.0, "{wide} of {button}");
}
