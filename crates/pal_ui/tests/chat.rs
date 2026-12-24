//! The chat of a party on the home screen, with a scripted pointer and with keys alone.
use pal_core::{scene::UiDrawList, *};
use pal_ui::*;

/// Pixels of a 1280 x 832 point screen at scale 2.
const SIZE: Vec2 = Vec2::new(2560.0, 1664.0);
const SCALE: f32 = 2.0;
/// Frames until everything has faded in.
const SETTLE: usize = 120;
/// Where the chat can be, in points: left, top, right, bottom.
const CORNER: [f32; 4] = [72.0, 600.0, 512.0, 812.0];
const MARLOW: u32 = 7;

struct Chat {
    ui: Ui,
    hud: HudState,
    list: UiDrawList,
}

fn line(id: u32, from: u32, name: &str, text: &str) -> ChatLine {
    ChatLine { id, from, name: name.into(), text: text.into(), own: from == 0, sent: id != 0 }
}

fn view(chat: Vec<ChatLine>, typed: Option<&str>) -> SocialView {
    let mate = |name: &str| MateView { name: name.into(), here: true, ..Default::default() };
    let party = PartyView { mates: vec![mate("Ada"), mate("Marlow")], chat, ..Default::default() };
    let typing = typed.map(|text| (SocialField::Chat, text.to_string()));
    SocialView { on: true, name: "Ada".into(), line: SocialLine::Ready, party: Some(party), typing, ..Default::default() }
}

impl Chat {
    fn new(social: SocialView) -> Chat {
        let mouse = vec2(-9.0, -9.0);
        let hud = HudState { screen: Screen::Menu, size: SIZE, scale: SCALE, dt: 1.0 / 60.0, mouse, social, ..Default::default() };
        let mut chat = Chat { ui: Ui::new().0, hud, list: Default::default() };
        chat.wait(SETTLE);
        chat
    }

    fn wait(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame();
        }
    }

    fn frame(&mut self) -> Vec<SocialAct> {
        let actions = self.ui.frame(&self.hud, &mut self.list);
        self.hud.mouse_clicked = false;
        actions.into_iter().filter_map(|act| if let UiAction::Social(act) = act { Some(act) } else { None }).collect()
    }

    fn click(&mut self, at: Vec2) -> Vec<SocialAct> {
        self.hud.mouse = at * SCALE;
        let mut acts = self.frame();
        (self.hud.mouse_down, self.hud.mouse_clicked) = (true, true);
        acts.extend(self.frame());
        self.hud.mouse_down = false;
        acts.extend(self.frame());
        acts
    }

    /// Everything that answers to a click in the chat's corner, in reading order.
    fn sweep(&mut self) -> Vec<SocialAct> {
        let mut acts = Vec::new();
        for y in (CORNER[1] as i32..CORNER[3] as i32).step_by(7) {
            for x in (CORNER[0] as i32..CORNER[2] as i32).step_by(11) {
                acts.extend(self.click(vec2(x as f32, y as f32)));
            }
        }
        acts
    }

    fn drawn(&mut self) -> usize {
        self.hud.mouse = vec2(-9.0, -9.0);
        self.wait(SETTLE);
        self.list.verts.len()
    }
}

#[test]
fn without_a_party_there_is_no_chat() {
    let mut alone = Chat::new(SocialView { party: None, ..view(vec![], None) });
    assert!(!alone.sweep().iter().any(|act| matches!(act, SocialAct::Type(SocialField::Chat) | SocialAct::Phrase(_))));
}

#[test]
fn a_press_opens_the_field_and_the_cross_closes_it() {
    let mut chat = Chat::new(view(vec![], None));
    assert!(chat.sweep().contains(&SocialAct::Type(SocialField::Chat)));
    let mut chat = Chat::new(view(vec![], Some("hel")));
    assert!(chat.sweep().contains(&SocialAct::Cancel));
}

#[test]
fn others_can_be_hidden_and_shown_again_but_never_oneself() {
    let lines = vec![line(1, 0, "Ada", "hello"), line(2, MARLOW, "Marlow", "hi there")];
    let mut chat = Chat::new(view(lines, Some("")));
    let acts = chat.sweep();
    assert!(acts.contains(&SocialAct::Mute(MARLOW)) && !acts.contains(&SocialAct::Mute(0)), "{acts:?}");
    let mut chat = Chat::new(view(vec![line(2, MARLOW, "Marlow", "hi there")], Some("")));
    while !chat.sweep().contains(&SocialAct::Mute(MARLOW)) {}
    chat.hud.social = view(vec![], Some(""));
    assert!(chat.sweep().contains(&SocialAct::Mute(MARLOW)), "no way to show him again");
}

#[test]
fn keys_alone_send_a_phrase() {
    let mut chat = Chat::new(view(vec![], None));
    let mut said = Vec::new();
    for _ in 0..120 {
        chat.ui.nav(Nav::Next);
        said.extend(chat.frame());
        chat.ui.nav(Nav::Accept);
        said.extend(chat.frame());
        said.extend(chat.frame());
    }
    assert!(said.iter().any(|act| matches!(act, SocialAct::Phrase(index) if usize::from(*index) < CHAT_PHRASES.len())));
}

#[test]
fn a_new_line_is_seen_for_a_while() {
    let mut chat = Chat::new(view(vec![line(1, MARLOW, "Marlow", "hi there")], None));
    let fresh = chat.drawn();
    chat.wait(600);
    let later = chat.drawn();
    assert!(later < fresh, "still {later} of {fresh}");
}

#[test]
fn long_lines_and_garbage_do_no_harm() {
    let wide = "W".repeat(CHAT_LETTERS);
    let odd = ["", " ", "   a  b ", "\u{202e}\u{0}\n\t", "\u{1f600}\u{1f468}\u{200d}\u{1f469}", wide.as_str()];
    let lines: Vec<ChatLine> = (0..55).map(|n| line(n % 50, n % 5, odd[n as usize % odd.len()], odd[(n as usize + 1) % odd.len()])).collect();
    for size in [vec2(320.0, 200.0), vec2(1000.0, 2000.0), vec2(5120.0, 1440.0), SIZE] {
        for typed in [None, Some(""), Some(wide.as_str()), Some("\u{1f600}é漢")] {
            let mut social = view(lines.clone(), typed);
            social.note = Some((wide.repeat(3), true));
            let mut chat = Chat::new(social);
            chat.hud.size = size;
            chat.hud.mouse = size * vec2(0.2, 0.9);
            for wheel in [3.0, 1.0e9, -1.0e9, f32::NAN, 50.0] {
                chat.ui.scroll(wheel);
                chat.wait(3);
            }
            assert!(chat.list.verts.iter().all(|vertex| vertex.pos.iter().all(|v| v.is_finite())));
        }
    }
}
