//! Drives the party row and the friends panel with a scripted pointer and with keys.
use pal_core::{scene::*, *};
use pal_ui::*;
struct H { ui: Ui, h: HudState, dl: UiDrawList }
impl H {
    fn new(v: SocialView) -> H { let mut t = H { ui: Ui::new().0, h: HudState { screen: Screen::Menu, size: vec2(2560.0, 1664.0), scale: 2.0, dt: 1.0 / 60.0, mouse: vec2(-9.0, -9.0), social: v, home: HomeView { build_choice: true, ..Default::default() }, ..Default::default() }, dl: Default::default() }; for _ in 0..90 { t.step(); } t }
    fn step(&mut self) -> Vec<UiAction> { let a = self.ui.frame(&self.h, &mut self.dl); self.h.mouse_clicked = false; a }
    fn click(&mut self, x: f32, y: f32) -> Vec<SocialAct> { self.h.mouse = vec2(x, y) * 2.0; let mut a = self.step(); self.h.mouse_down = true; self.h.mouse_clicked = true; a.extend(self.step()); self.h.mouse_down = false; a.extend(self.step()); a.iter().filter_map(|a| if let UiAction::Social(s) = a { Some(*s) } else { None }).collect() }
    /// Everything the panel can be asked for, found by clicking all over it.
    fn sweep(&mut self) -> Vec<SocialAct> { let mut out = vec![]; let mut y = 30.0; while y < 800.0 { let mut x = 845.0; while x < 1248.0 { for a in self.click(x, y) { if !out.contains(&a) { out.push(a) } } x += 13.0 } y += 9.0 } out }
}
fn me() -> SocialView { SocialView { on: true, name: "Ada".into(), line: SocialLine::Ready, ..Default::default() } }
fn mate(n: &str) -> MateView { MateView { name: n.into(), here: true, ..Default::default() } }
fn party(leader: u8, you: u8) -> PartyView { PartyView { code: "7KD-WQ3".into(), mode: 3, build: true, leader, you, playing: false, mates: vec![mate("Ada"), mate("Marlow")], copied: false, chat: vec![] } }
fn friend(id: u16, state: FriendState) -> FriendView { FriendView { id, name: format!("Friend {id}"), state, sent: false } }

#[test] fn without_online_play_the_menu_is_untouched() { let a = H::new(SocialView::default()); let b = H::new(SocialView { open: true, party: Some(party(0, 0)), ..Default::default() }); assert_eq!(a.dl.verts.len(), b.dl.verts.len()); let c = H::new(me()); assert!(c.dl.verts.len() > a.dl.verts.len()) }
#[test] fn a_free_place_opens_the_panel() { let mut t = H::new(me()); assert_eq!(t.click(1100.0, 90.0), [SocialAct::Open(true)]); assert!(t.click(1100.0, 300.0).is_empty(), "nothing answers while the panel is closed") }
#[test] fn alone_with_friends() { let mut t = H::new(SocialView { open: true, friends: vec![friend(4, FriendState::Here), friend(9, FriendState::Party(2)), friend(11, FriendState::Match)], ..me() }); let a = t.sweep(); for w in [SocialAct::Open(false), SocialAct::Start, SocialAct::Type(SocialField::Code), SocialAct::Type(SocialField::Name), SocialAct::Invite(4), SocialAct::Join(9)] { assert!(a.contains(&w), "{w:?} missing in {a:?}") } assert!(!a.contains(&SocialAct::Enter) && !a.contains(&SocialAct::Invite(11)) && !a.contains(&SocialAct::Join(11)), "{a:?}") }
#[test] fn only_a_full_code_can_be_sent() { for (s, can) in [("7kdw", false), ("7kdwq3", true)] { let mut t = H::new(SocialView { open: true, typing: Some((SocialField::Code, s.into())), ..me() }); assert_eq!(t.sweep().contains(&SocialAct::Enter), can, "{s}") } }
#[test] fn the_leader_decides() { let mut t = H::new(SocialView { open: true, party: Some(party(0, 0)), ..me() }); let a = t.sweep(); for w in [SocialAct::Copy, SocialAct::Mode(1), SocialAct::Mode(2), SocialAct::Build(false), SocialAct::Kick(1), SocialAct::Befriend(1), SocialAct::Leave] { assert!(a.contains(&w), "{w:?} missing in {a:?}") } assert!(!a.contains(&SocialAct::Mode(0)) && !a.contains(&SocialAct::Kick(0)), "{a:?}");
    let mut t = H::new(SocialView { open: true, party: Some(party(1, 0)), ..me() }); let a = t.sweep(); assert!(a.contains(&SocialAct::Leave) && !a.iter().any(|a| matches!(a, SocialAct::Mode(_) | SocialAct::Build(_) | SocialAct::Kick(_))), "{a:?}") }
#[test] fn an_invitation_is_answered() { let mut t = H::new(SocialView { open: true, asked: Some("Marlow".into()), ..me() }); let a = t.sweep(); assert!(a.contains(&SocialAct::Answer(true)) && a.contains(&SocialAct::Answer(false)), "{a:?}") }
#[test] fn waiting_and_no_answer() { let mut t = H::new(SocialView { open: true, line: SocialLine::Waking(12.0, 40.0), ..me() }); assert!(t.sweep().contains(&SocialAct::Leave)); let mut t = H::new(SocialView { open: true, line: SocialLine::Down, ..me() }); assert!(t.sweep().contains(&SocialAct::Again)) }
#[test] fn keys_reach_every_friend_in_a_long_list() { let mut t = H::new(SocialView { open: true, friends: (0..30).map(|i| friend(i, FriendState::Here)).collect(), ..me() }); let mut seen = vec![]; for _ in 0..80 { t.ui.nav(Nav::Next); t.step(); for _ in 0..3 { t.step(); } t.ui.nav(Nav::Accept); for a in t.step() { if let UiAction::Social(SocialAct::Invite(i)) = a { if !seen.contains(&i) { seen.push(i) } } } } assert_eq!(seen.len(), 30, "{seen:?}") }
#[test] fn odd_sizes_and_garbage() { let long = "W".repeat(200); for sz in [vec2(0.0, 0.0), vec2(320.0, 200.0), vec2(800.0, 600.0), vec2(5120.0, 1440.0), vec2(1000.0, 2000.0)] { for line in [SocialLine::Waking(f32::NAN, f32::NAN), SocialLine::Waking(1e30, 0.0), SocialLine::Quiet(f32::INFINITY), SocialLine::Ready] { for still in [false, true] {
    let mut v = SocialView { open: true, line, name: long.clone(), asked: Some(long.clone()), note: Some((long.clone(), true)), typing: Some((SocialField::Name, long.clone())), friends: (0..200).map(|i| friend(i, FriendState::Party(9))).collect(), party: Some(PartyView { code: long.clone(), mode: 9, build: false, leader: 200, you: 201, playing: false, mates: (0..9).map(|_| mate(&long)).collect(), copied: true, chat: vec![] }), ..me() };
    let mut t = H::new(v.clone()); t.h.settings.reduced_motion = still; t.h.size = sz; for _ in 0..20 { t.step(); } v.party = None; v.typing = Some((SocialField::Code, "é7ß-漢字12345678".into())); t.h.social = v; for _ in 0..20 { t.step(); } } } } }

#[test]
fn add_friend_by_username_from_the_panel() {
    let mut t = H::new(SocialView { open: true, ..me() });
    assert!(t.sweep().contains(&SocialAct::Type(SocialField::Friend)));
    t.h.social.typing = Some((SocialField::Friend, "Parker".into()));
    assert!(t.sweep().contains(&SocialAct::Enter));
}
