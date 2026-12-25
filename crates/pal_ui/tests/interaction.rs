//! Drives the real Ui with a scripted pointer.
use pal_core::{scene::*, *};
use pal_ui::*;
const SZ: Vec2 = Vec2::new(2560.0, 1664.0);
struct H { ui: Ui, h: HudState, dl: UiDrawList }
impl H {
    fn new(s: Screen) -> H { let mut h = HudState { screen: s, size: SZ, scale: 2.0, dt: 1.0 / 60.0, health: 100.0, mouse: vec2(-9., -9.), ..Default::default() }; h.slots[0] = SlotView { item: Some(ItemKind::AssaultRifle), rarity: Some(Rarity::Rare), count: 30, is_gun: true }; let mut t = H { ui: Ui::new().0, h, dl: Default::default() }; for _ in 0..180 { t.step(); } t }
    fn step(&mut self) -> Vec<UiAction> { let a = self.ui.frame(&self.h, &mut self.dl); self.h.mouse_clicked = false; a }
    fn down(&mut self, p: Vec2) -> Vec<UiAction> { self.h.mouse = p * 2.0; let mut a = self.step(); self.h.mouse_down = true; self.h.mouse_clicked = true; a.extend(self.step()); a }
    fn up(&mut self) -> Vec<UiAction> { self.h.mouse_down = false; self.step() }
    fn click(&mut self, p: Vec2) -> Vec<UiAction> { let mut a = self.down(p); a.extend(self.up()); a }
}
#[test] fn menu_buttons() { let mut t = H::new(Screen::Menu); let y = 832.0 * 0.46; let a = t.click(vec2(200.0, y + 38.0)); assert!(a.contains(&UiAction::Play) && a.contains(&UiAction::Click) && a.contains(&UiAction::Hover), "{a:?}"); assert!(t.click(vec2(200.0, y + 145.0)).contains(&UiAction::OpenSettings)); assert!(t.click(vec2(200.0, y + 209.0)).contains(&UiAction::Quit)); assert!(!t.click(vec2(700.0, 300.0)).iter().any(|a| matches!(a, UiAction::Play | UiAction::Quit))); let ox = 1280.0 * 0.68; assert!(t.click(vec2(ox + 155.0, 755.0)).contains(&UiAction::NextOutfit(1))); assert_eq!(t.ui.outfit, 1) } // limit: line under the Play button, 28 points, QA yes
#[test] fn press_elsewhere_then_release_on_button_is_not_a_click() { let mut t = H::new(Screen::Menu); let y = 832.0 * 0.46 + 38.0; t.down(vec2(700.0, 300.0)); t.h.mouse = vec2(200.0, y) * 2.0; let mut a = t.step(); a.extend(t.up()); assert!(!a.contains(&UiAction::Play), "{a:?}") }
#[test] fn same_frame_press_and_release_still_clicks() { let mut t = H::new(Screen::Menu); t.h.mouse = vec2(200.0, 832.0 * 0.46 + 38.0) * 2.0; t.step(); t.h.mouse_clicked = true; assert!(t.step().contains(&UiAction::Play)) }
#[test] fn settings_slider_and_toggle() { let mut t = H::new(Screen::Settings); let (qx, qy) = (180.0, (832.0 - 596.0) * 0.5); let cw = (920.0 - 80.0 - 56.0) * 0.5; let ty = qy + 104.0 + 22.0; t.down(vec2(qx + 40.0 + 60.0, ty + 40.0)); t.h.mouse = vec2(qx + 40.0 + cw + 50.0, ty + 90.0) * 2.0; let a = t.step(); let s = a.iter().find_map(|a| if let UiAction::SetSettings(s) = a { Some(*s) } else { None }).expect("slider follows the pointer off its track"); assert!((s.sens - 3.0).abs() < 1e-3); t.up();
    let a = t.click(vec2(qx + 40.0 + cw - 20.0, ty + 68.0 * 3.0 + 40.0 + 21.0)); assert!(a.iter().any(|a| matches!(a, UiAction::SetSettings(s) if !s.turbo_build)), "{a:?}"); assert!(t.click(vec2(qx + 920.0 - 100.0, qy + 596.0 - 55.0)).contains(&UiAction::Back)) }
/// Centre of the chart beside its notes column, and points per metre when it is fitted.
const MAP_C: Vec2 = Vec2::new(272.0 + 1008.0 * 0.5, 416.0); const MAP_K: f32 = (832.0 - 28.0) / (2.0 * WORLD_HALF);
fn pin(a: &[UiAction]) -> Option<Vec2> { a.iter().find_map(|a| if let UiAction::SetMarker(m) = a { Some(*m) } else { None }) }
#[test] fn map_click_pins_and_drag_pans() { let mut t = H::new(Screen::Map); let a = t.click(MAP_C + vec2(256.0 * MAP_K, 0.0)); let m = pin(&a).expect("pin"); assert!((m - vec2(256.0, 0.0)).length() < 3.0, "{m}");
    t.ui.scroll(4.0); t.h.mouse = MAP_C * 2.0; for _ in 0..60 { t.step(); } let mut a = t.down(MAP_C); t.h.mouse = (MAP_C + vec2(100.0, 0.0)) * 2.0; a.extend(t.step()); a.extend(t.up()); assert!(pin(&a).is_none()); let a = t.click(MAP_C); assert!(pin(&a).expect("pin").x < -50.0) }
#[test] fn inventory_swap_and_drop() { let mut t = H::new(Screen::Inventory); let w = 5.0 * 124.0 + 48.0 + 64.0; let (qx, qy) = ((1280.0 - w) * 0.5, (832.0 - 402.0) * 0.5 + 40.0); let sl = |i: f32| vec2(qx + 32.0 + i * 136.0 + 60.0, qy + 74.0 + 60.0); t.down(sl(0.0)); t.h.mouse = sl(2.0) * 2.0; t.step(); assert!(t.up().contains(&UiAction::SwapSlots(1, 3))); t.down(sl(0.0)); t.h.mouse = vec2(40.0, 780.0) * 2.0; t.step(); assert!(t.up().contains(&UiAction::DropSlot(1))); t.down(sl(0.0)); assert!(!t.up().iter().any(|a| matches!(a, UiAction::SwapSlots(..) | UiAction::DropSlot(_)))) }
/// The field kit without a mouse: pick up slot 1, walk to slot 3, put it down; then leave it behind.
#[test] fn carry_with_keys() { let mut t = H::new(Screen::Inventory); let go = |t: &mut H, n: Nav| { t.ui.nav(n); let mut a = t.step(); a.extend(t.step()); a }; for _ in 0..3 { t.step(); } go(&mut t, Nav::Right); go(&mut t, Nav::Left); go(&mut t, Nav::Left); let mut a = go(&mut t, Nav::Accept); assert!(!a.iter().any(|a| matches!(a, UiAction::SwapSlots(..)))); go(&mut t, Nav::Right); go(&mut t, Nav::Right); a = go(&mut t, Nav::Accept); assert!(a.contains(&UiAction::SwapSlots(1, 3)), "{a:?}"); }
#[test] fn every_screen_survives_odd_sizes_and_garbage() { for s in [Screen::Menu, Screen::Settings, Screen::Loading, Screen::Playing, Screen::Paused, Screen::Map, Screen::Inventory, Screen::Defeat, Screen::Victory] { let mut t = H::new(s); for sz in [vec2(0., 0.), vec2(320., 200.), vec2(800., 600.), vec2(5120., 1440.), vec2(1000., 2000.)] { t.h.size = sz; t.h.storm_secs = f32::INFINITY; t.h.mag = 9999; t.h.selected = 9; t.h.numbers = (0..40).map(|i| DamageNumber { pos: vec3(0., 0., -5.0 - i as f32), amount: 9999.0, head: i % 2 == 0, shield: false, age: 0.1 }).collect(); t.h.feed = (0..20).map(|_| KillFeed { killer: "Ünïcode ☃".into(), victim: "x".repeat(60), item: None, rarity: None, age: 0.5, mine: false, down: false }).collect(); t.step(); for v in &t.dl.verts { assert!(v.pos.iter().chain(&v.uv).chain(&v.rect).all(|f| f.is_finite()), "{s:?} {sz}") } let n: u32 = t.dl.cmds.iter().map(|c| c.count).sum(); assert_eq!(n as usize, t.dl.verts.len()); assert!(t.dl.verts.len() / 6 < 6000) } } }
/// The map image is clipped by the rounded chart frame; its two triangles must still meet exactly.
#[test] fn clipped_map_has_no_seam() {
    let mut t = H::new(Screen::Map); t.ui.set_pois(&[]); t.step(); let map = Image { w: 1, h: 1, px: vec![[255, 0, 255, 255]] }; let mut im = Image::new(2560, 1664);
    let dl = UiDrawList { verts: t.dl.verts.clone(), cmds: t.dl.cmds.iter().filter(|c| c.tex == UiTex::Map).cloned().collect() }; assert!(!dl.cmds.is_empty());
    soft::composite(&mut im, &dl, &soft::SoftTex { font: None, icons: None, items: None, map: Some(&map) });
    let mut holes = 0; for y in 200..1500usize { let row = &im.px[y * 2560..(y + 1) * 2560]; let (a, b) = (row.iter().position(|p| p[0] > 200), row.iter().rposition(|p| p[0] > 200)); if let (Some(a), Some(b)) = (a, b) { holes += row[a..=b].iter().filter(|p| p[0] < 200).count() } } assert_eq!(holes, 0);
}
/// Reduced motion: when something changes, everything on the HUD is either where it was or where it will stay. Nothing travels in between.
#[test] fn reduced_motion_never_moves_anything() {
    type Change = (&'static str, fn(&mut HudState)); use pal_core::{sandbox::{FishHud, FishStage as F}, vehicle::{SeatRole, SeatView, VehicleHud, VehicleKind}};
    // the rings that count down (a bite, a fuse) do shrink: they are clocks, not decoration
    let all: [Change; 13] = [("slot", |h| h.selected = 2), ("hurt", |h| { h.health = 40.0; h.shield = 0.0 }), ("heal", |h| h.health = 100.0), ("pick up", |h| h.res = [140, 60, 30]), ("build", |h| { h.build_mode = true; h.build_piece = Some(PieceKind::Wall); h.build_mat = Some(Resource::Wood) }), ("place", |h| h.res[0] -= 10),
        ("prompt", |h| { h.build_mode = false; h.prompt = Some(WorldPrompt { pos: h.cam.pos + h.cam.fwd() * 4.0, title: "Minigun".into(), sub: "Pick up".into(), rarity: Some(Rarity::Epic), key: "E".into(), progress: 0.0, item: Some(ItemKind::Smg) }) }),
        ("reel", |h| { h.prompt = None; h.sandbox.fish = Some(FishHud { stage: F::Reel, strain: 0.3, done: 0.4, ..Default::default() }) }), ("fish pulls", |h| h.sandbox.fish = Some(FishHud { stage: F::Reel, strain: 0.86, done: 0.4, pull: true, ..Default::default() })), ("catch", |h| h.sandbox.fish = Some(FishHud { stage: F::Show, caught: Some(ItemKind::ShieldSmall), ..Default::default() })),
        ("get in", |h| { h.sandbox.fish = None; let s = |me| SeatView { taken: me, me, role: if me { SeatRole::Driver } else { SeatRole::Open } }; h.vehicle = Some(VehicleHud { disc: 0, boosting: false, kind: VehicleKind::Truck, speed: 0.0, gear: 1, rpm: 0.2, fuel: 0.6, health: 0.8, stage: 0, fuse: None, seats: [s(true), s(false), s(false), s(false)], seat_count: 4, can_fire: false, flipped: false, flooded: false }) }),
        ("vehicle hit", |h| if let Some(v) = &mut h.vehicle { v.health = 0.2; v.stage = 2; v.speed = 60.0; v.gear = 3 }), ("get out", |h| h.vehicle = None)];
    let mut t = H::new(Screen::Playing); t.h.settings.reduced_motion = true; t.h.slots[1] = SlotView { item: Some(ItemKind::PumpShotgun), rarity: Some(Rarity::Epic), count: 5, is_gun: true }; t.h.selected = 1; t.h.health = 90.0; t.h.shield = 50.0; t.h.res = [90, 60, 30]; for _ in 0..180 { t.step(); }
    let at = |t: &H| -> std::collections::HashSet<[i32; 2]> { t.dl.verts.iter().map(|v| [v.pos[0].round() as i32, v.pos[1].round() as i32]).collect() };
    let mut bad = vec![]; for (name, f) in all { let was = at(&t); f(&mut t.h); let mut mid = vec![]; for _ in 0..40 { t.step(); mid.push(at(&t)) } for _ in 0..180 { t.step(); } let end = at(&t);
        // a word that comes, stands and goes is fine: only a place that is held for less than five frames is travel
        let near = |s: &std::collections::HashSet<[i32; 2]>, p: &[i32; 2]| (-1..=1).any(|x| (-1..=1).any(|y| s.contains(&[p[0] + x, p[1] + y]))); let stays = |p: &[i32; 2]| mid.windows(5).any(|w| w.iter().all(|s| near(s, p)));
        let n: std::collections::BTreeSet<[i32; 2]> = mid.iter().flatten().filter(|p| !near(&was, p) && !near(&end, p) && !stays(p)).copied().collect(); if !n.is_empty() { bad.push(format!("{name}: {} places, {:?}", n.len(), n.iter().step_by(n.len() / 12 + 1).collect::<Vec<_>>())) } }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test] fn the_two_keys_leave_after_the_first_seconds() {
    use pal_core::vehicle::{SeatRole, SeatView, VehicleHud, VehicleKind}; let mut t = H::new(Screen::Playing); let s = |me| SeatView { taken: me, me, role: if me { SeatRole::Driver } else { SeatRole::Cab } };
    t.h.vehicle = Some(VehicleHud { disc: 0, boosting: false, kind: VehicleKind::Truck, speed: 40.0, gear: 2, rpm: 0.4, fuel: 0.6, health: 0.8, stage: 0, fuse: None, seats: [s(true), s(false), s(false), s(false)], seat_count: 2, can_fire: false, flipped: false, flooded: false });
    let quads = |t: &mut H, s: f32| { for _ in 0..(s * 60.0) as i32 { t.step(); } t.dl.verts.len() }; let early = quads(&mut t, 2.0); let late = quads(&mut t, 6.0); assert!(late + 40 < early, "{early} {late}");
    if let Some(v) = &mut t.h.vehicle { v.fuel = 0.05 } assert!(quads(&mut t, 1.0) > late, "low fuel gets its word");
}

#[test] fn finds_survive_garbage_and_show_only_what_is_there() {
    let mut t = H::new(Screen::Playing); for _ in 0..60 { t.step(); } let bare = t.dl.verts.len(); let at = |t: &H, d: f32| t.h.cam.pos + t.h.cam.fwd() * d + vec3(0.0, 0.4 * d, 0.0);
    t.h.sandbox.lockers[0] = Some(at(&t, 12.0)); t.h.sandbox.lockers[5] = Some(at(&t, 30.0)); t.h.sandbox.chart = Some(at(&t, 80.0)); t.h.sandbox.glide = true; t.h.sandbox.hook = Some(true); t.h.sandbox.warm = true; for _ in 0..30 { t.step(); } assert!(t.dl.verts.len() > bare + 200);
    for bad in [f32::NAN, f32::INFINITY, 1e30, 0.0] { t.h.sandbox.lockers = [Some(Vec3::splat(bad)); 12]; t.h.sandbox.chart = Some(vec3(bad, 0.0, bad)); for s in [Screen::Playing, Screen::Map] { t.h.screen = s; for _ in 0..4 { t.step(); } assert!(t.dl.verts.iter().all(|v| v.pos.iter().all(|x| x.is_finite())), "{bad} {s:?}"); } t.h.screen = Screen::Playing; }
    t.h.sandbox = Default::default(); for _ in 0..90 { t.step(); } assert!(t.dl.verts.len() < bare + 200, "everything goes again");
}

#[test]
fn preview_zoom_and_media() {
    use pal_core::lobby::LobbyPage;
    let mut t = H::new(Screen::Menu);
    t.h.lobby.on = true;
    for page in [LobbyPage::Locker, LobbyPage::Shop] {
        t.h.lobby.page = page;
        for _ in 0..60 { t.step(); }
        assert_eq!(t.ui.inspect_zoom,0.0);
        t.h.mouse = vec2(970.,350.)*2.;
        t.ui.scroll(3.);
        t.step();
        assert!(t.ui.inspect_zoom>0.3);
        if page == LobbyPage::Locker {
            t.click(vec2(1140.,724.));
            t.click(vec2(1140.,769.));
            assert_eq!(t.ui.media,[1,1]);
            assert!(t.ui.media_changed);
        }
    }
}
