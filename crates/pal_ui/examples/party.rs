//! Every state of the party row and the friends panel over a painted menu, without a server -> shots/pal_ui/party/*.png
//! cargo run -p pal_ui --example party [name-filter] [WxH] [scale]
use pal_core::{scene::*, *};
use pal_ui::{soft::*, *};

fn backdrop(w: u32, h: u32) -> Image {
    let mut im = Image::new(w, h); let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] { let t = t.clamp(0.0, 1.0); std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) };
    for y in 0..h { for x in 0..w { let (u, v) = (x as f32 / h as f32, y as f32 / h as f32); let mut c = mix([70.0, 146.0, 222.0], [205.0, 230.0, 244.0], v * 1.9); let ridge = 0.50 + 0.035 * (u * 3.1).sin() + 0.02 * (u * 7.7 + 1.0).sin(); if v > ridge { c = mix([92.0, 140.0, 96.0], [118.0, 168.0, 84.0], (v - ridge) * 8.0) } if v > 0.64 + 0.02 * (u * 2.0).cos() { c = mix([196.0, 178.0, 132.0], [150.0, 132.0, 96.0], (v - 0.64) * 2.6) }
        // somebody stands here
        let (dx, dy) = ((u - 1.045).abs(), v); if dx < 0.045 && dy > 0.36 && dy < 0.80 || (u - 1.045).hypot(v - 0.32) < 0.035 { c = [84.0, 78.0, 92.0] } im.px[(y * w + x) as usize] = [c[0] as u8, c[1] as u8, c[2] as u8, 255] } } im
}
fn mate(n: &str, ready: bool, here: bool, friend: bool) -> MateView { MateView { name: n.into(), ready, here, friend, ..Default::default() } }
fn pals(n: usize) -> Vec<FriendView> { [("Marlow", FriendState::Here), ("Juniper Vance", FriendState::Party(2)), ("Bracken", FriendState::Match), ("Odessa", FriendState::Away), ("Tamsin Reyes", FriendState::Away), ("Kit", FriendState::Away), ("Wilhelmina Oxley", FriendState::Away), ("Pell", FriendState::Away)].iter().take(n).enumerate().map(|(i, (n, s))| FriendView { id: i as u16, name: n.to_string(), state: *s, sent: false }).collect() }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let filt = a.first().map_or("", |s| s.as_str()); let (w, h) = a.get(1).and_then(|s| { let (x, y) = s.split_once('x')?; Some((x.parse().ok()?, y.parse().ok()?)) }).unwrap_or((1280u32, 832u32)); let scale: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let me = || SocialView { on: true, name: "Ada".into(), ..Default::default() }; let party = |m: Vec<MateView>, leader, mode| PartyView { code: "7KD-WQ3".into(), mode, build: true, leader, you: 0, playing: false, mates: m, copied: false, chat: vec![] }; let ready = SocialLine::Ready;
    let shots: Vec<(&str, SocialView)> = vec![
        ("01_alone", me()), ("02_open_first", SocialView { open: true, ..me() }), ("03_open_friends", SocialView { open: true, friends: pals(8), line: ready, ..me() }),
        ("04_typing", SocialView { open: true, friends: pals(3), typing: Some((SocialField::Code, "7kdw".into())), line: ready, ..me() }), ("05_wrong_code", SocialView { open: true, friends: pals(3), typing: Some((SocialField::Code, "7KDWQ4".into())), note: Some(("No party has this code.".into(), true)), line: ready, ..me() }),
        ("06_waking", SocialView { open: true, line: SocialLine::Waking(17.3, 40.0), ..me() }), ("07_party_new", SocialView { open: true, friends: pals(5), line: ready, party: Some(party(vec![mate("Ada", false, true, false)], 0, 0)), ..me() }),
        ("08_party_leader", SocialView { open: true, line: ready, friends: { let mut f = pals(5); f.remove(0); f[0].sent = true; f }, party: Some(PartyView { copied: true, chat: vec![], build: false, ..party(vec![mate("Ada", true, true, false), mate("Marlow", false, true, true), mate("Wilhelmina Oxley", true, false, false)], 0, 2) }), ..me() }),
        ("09_party_full", SocialView { line: ready, party: Some(party(vec![mate("Ada", true, true, false), mate("Marlow", true, true, true), mate("Wilhelmina Oxley", true, true, false), mate("Kit", true, true, true)], 0, 3)), ..me() }),
        ("10_guest", SocialView { open: true, line: SocialLine::Quiet(4.2), friends: pals(3).split_off(1), party: Some(party(vec![mate("Ada", false, true, false), mate("Marlow", true, true, true)], 1, 1)), ..me() }),
        ("15_wants", SocialView { open: true, line: ready, friends: pals(4), wants: Some("Odessa".into()), ..me() }),
        ("11_asked", SocialView { open: true, line: ready, friends: pals(4), asked: Some("Juniper Vance".into()), ..me() }), ("12_name", SocialView { open: true, line: ready, friends: pals(4), typing: Some((SocialField::Name, "Ada of the Sho".into())), ..me() }), ("13_down", SocialView { open: true, line: SocialLine::Down, friends: pals(3), ..me() })];
    let (_, tex) = Ui::new(); let st = SoftTex { font: Some((tex.font.0, tex.font.1, &tex.font.2)), icons: Some(&tex.icons), items: None, map: None }; let bg = backdrop(w, h); let _ = std::fs::create_dir_all("shots/pal_ui/party"); let tail = if a.len() > 1 { format!("_{w}x{h}") } else { String::new() };
    for (name, v) in shots { if !name.contains(filt) { continue } let (mut ui, _) = Ui::new(); ui.outfit_names = vec!["Harbour Rigger".into(), "Ridge Ranger".into()]; let mut hud = HudState { screen: Screen::Loading, size: vec2(w as f32, h as f32), scale, dt: 1.0 / 60.0, time: 3.3, mouse: vec2(-9.0, -9.0), social: v, ..Default::default() }; let mut dl = UiDrawList::default(); ui.frame(&hud, &mut dl); hud.screen = Screen::Menu; for _ in 0..120 { ui.frame(&hud, &mut dl); }
        let t = std::time::Instant::now(); for _ in 0..200 { ui.frame(&hud, &mut dl); } let ms = t.elapsed().as_secs_f32() * 5.0; let mut im = bg.clone(); composite(&mut im, &dl, &st); let p = format!("shots/pal_ui/party/{name}{tail}.png"); if let Err(e) = im.save_png(&p) { eprintln!("{p}: {e}") } println!("{name:<18} {:>5} quads  frame() {ms:.3} ms", dl.verts.len() / 6) }
}
