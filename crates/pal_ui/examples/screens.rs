//! Renders every UI screen with the CPU reference rasteriser over a painted landscape -> shots/pal_ui/*.png
//! cargo run -p pal_ui --example screens [name-filter] [WxH]
use pal_core::{scene::*, *};
use pal_ui::{soft::*, *};
use std::time::Instant;

fn hash(x: i32, y: i32, s: i32) -> f32 { let n = (x.wrapping_mul(374761393)).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(69069)); let n = (n ^ (n >> 13)).wrapping_mul(1274126177); ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0 }
fn noise(x: f32, y: f32, s: i32) -> f32 { let (i, j) = (x.floor(), y.floor()); let f = |t: f32| t * t * (3. - 2. * t); let (u, v) = (f(x - i), f(y - j)); let (i, j) = (i as i32, j as i32); let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(hash(i, j, s), hash(i + 1, j, s), u), l(hash(i, j + 1, s), hash(i + 1, j + 1, s), u), v) }
fn fbm(x: f32, y: f32, s: i32) -> f32 { (0..5).map(|o| noise(x * 2f32.powi(o), y * 2f32.powi(o), s + o) * 0.5f32.powi(o + 1)).sum() }
fn mixc(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { let t = t.clamp(0., 1.); std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }

/// kind: 0 bright grass, 1 snow, 2 dusk, 3 sky (dropping)
fn backdrop(w: u32, h: u32, kind: u8) -> Image {
    let mut im = Image::new(w, h); let (gn, gf, zen, hor) = match kind { 1 => ([232., 240., 250.], [205., 220., 240.], [96., 160., 226.], [214., 232., 245.]), 2 => ([84., 104., 52.], [120., 110., 84.], [44., 62., 120.], [250., 170., 120.]), _ => ([132., 188., 60.], [164., 206., 96.], [62., 143., 224.], [191., 224., 242.]) };
    use std::sync::atomic::{AtomicUsize, Ordering}; let row = AtomicUsize::new(0); let rows: Vec<std::sync::Mutex<&mut [[u8; 4]]>> = im.px.chunks_mut(w as usize).map(std::sync::Mutex::new).collect();
    std::thread::scope(|s| { for _ in 0..8 { s.spawn(|| loop { let y = row.fetch_add(1, Ordering::Relaxed); if y >= h as usize { break } let Ok(mut r) = rows[y].lock() else { break }; for x in 0..w as usize { let (u, v) = (x as f32 / h as f32, y as f32 / h as f32); let mut c = mixc(zen, hor, v * 2.1); let cl = fbm(u * 2.2, v * 6.0, 5); c = mixc(c, [255., 252., 246.], (cl - 0.52) * 4.0 * (1.0 - v * 1.6).max(0.0));
        if kind != 3 { for (k, base, amp) in [(0, 0.40f32, 0.13f32), (1, 0.46, 0.08), (2, 0.53, 0.05)] { let ridge = base - amp * fbm(u * (2.0 + k as f32), k as f32 * 7.0, 20 + k); if v > ridge { let t = k as f32 / 2.0; let tree = fbm(u * 46.0, v * 90.0, 3 + k); let g = mixc(mixc(hor, gf, 0.4 + 0.3 * t), if kind == 1 { [150., 176., 196.] } else { [52., 104., 46.] }, (tree - 0.42) * 3.2 * (0.35 + 0.4 * t)); c = g } }
            let gy = 0.545 + 0.02 * fbm(u * 3.0, 1.0, 9); if v > gy { let d = 0.05 / (v - gy + 0.02); let n = noise(u * 30.0 * d + 40.0, d * 90.0, 2) * 0.5 + noise(u * 400.0 * d.max(0.15), v * 500.0 , 8) * 0.5; c = mixc(gn, gf, d * 0.7); let k = 0.80 + 0.36 * n; c = c.map(|v| (v * k).min(255.0)); let path = (u - 0.77 + (v - 0.55) * 0.5 * (v * 5.0).sin()).abs() * 6.0 / (v - gy + 0.05).max(0.01) * 0.1; if path < 0.5 { c = mixc(c, [214., 186., 128.], 0.8) } } }
        r[x] = [c[0] as u8, c[1] as u8, c[2] as u8, 255] } }); } }); im
}
fn mock_map() -> Image { let n = 1024u32; let mut im = Image::new(n, n); for y in 0..n { for x in 0..n { let (u, v) = (x as f32 / n as f32, y as f32 / n as f32); let d = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt(); let e = fbm(u * 5.0, v * 5.0, 40) + 0.22 - d * 1.15; let sh = (fbm(u * 5.0 + 0.012, v * 5.0 + 0.012, 40) - fbm(u * 5.0, v * 5.0, 40)) * 9.0; let mut c = if e < 0.18 { mixc([14., 95., 134.], [31., 163., 168.], (e + 0.1) * 3.5) } else if e < 0.205 { [227., 201., 143.] } else if v < 0.28 && e > 0.3 { [228., 236., 246.] } else if e > 0.52 { [148., 142., 150.] } else { mixc([118., 176., 66.], [92., 150., 56.], fbm(u * 14., v * 14., 3) * 2. - 0.5) }; if e > 0.205 { c = c.map(|q| (q * (1.0 + sh)).clamp(0., 255.)); let rd = (fbm(u * 2.6 + 9.0, v * 2.6, 70) - 0.5).abs(); if rd < 0.006 { c = [92., 92., 100.] } } im.px[(y * n + x) as usize] = [c[0] as u8, c[1] as u8, c[2] as u8, 255] } } im }
/// Item sheet: a real render if some crate has produced one, otherwise simple silhouettes.
fn items() -> Image {
    for p in ["shots/pal_icons/items_v2.png", "crates/pal_ui/plates/items_v2.png", "crates/pal_ui/plates/items.png", "shots/pal_gear/items.png", "shots/pal_gear/item_sheet.png"] { if let Some(im) = load(p) { eprintln!("items: {p}"); return im } }
    let s = 128u32; let mut im = Image::new(s * 8, s * (ITEM_KINDS as u32).div_ceil(8)); let bx = |p: Vec2, c: Vec2, h: Vec2, r: f32| { let q = (p - c).abs() - h + r; q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.) - r };
    for k in 0..ITEM_KINDS as u32 { for y in 0..s { for x in 0..s { let p0 = vec2(x as f32, y as f32) / s as f32 * 2. - 1.; let (sn, cs) = 0.5f32.sin_cos(); let p = vec2(p0.x * cs - p0.y * sn, p0.x * sn + p0.y * cs) * 1.02; let l = match k { 0 => bx(p, vec2(0.1, 0.0), vec2(0.75, 0.05), 0.02).min(bx(p, vec2(0.62, -0.05), vec2(0.09, 0.42), 0.08)), 1..=7 => { let len = [0.0, 0.8, 0.82, 0.7, 0.55, 0.42, 0.95, 0.85][k as usize]; bx(p, vec2(0.0, -0.08), vec2(len, if k == 7 { 0.17 } else { 0.10 }), 0.04).min(bx(p, vec2(-len * 0.75, 0.06), vec2(len * 0.25, 0.14), 0.05)).min(bx(p, vec2(0.05, 0.2), vec2(0.09, 0.24), 0.03)).min(if k == 6 { bx(p, vec2(0.0, -0.28), vec2(0.3, 0.07), 0.05) } else { 9.0 }) } _ => bx(p0, vec2(0., 0.05), vec2(0.42, 0.56), 0.14) };
        let c = [[190., 200., 210.], [70., 92., 116.], [150., 84., 52.], [96., 104., 60.], [210., 150., 60.], [120., 130., 140.], [84., 110., 74.], [90., 120., 90.], [90., 130., 70.], [238., 232., 214.], [226., 82., 66.], [80., 205., 240.], [60., 170., 235.]].get(k as usize).copied().unwrap_or([200., 190., 170.]); let px = 1.6 / s as f32; let a = (0.5 - (l - 0.03) / px).clamp(0., 1.); let i = (0.5 - l / px).clamp(0., 1.); let sh = 1.15 - 0.4 * p.y - 0.25 * ((l + 0.05) * 12.0).clamp(-1., 1.); let col: [f32; 3] = std::array::from_fn(|j| (24.0 + (c[j] * sh - 24.0) * i).clamp(0., 255.)); im.px[(((k / 8) * s + y) * s * 8 + (k % 8) * s + x) as usize] = [col[0] as u8, col[1] as u8, col[2] as u8, (a * 255.) as u8] } } } im
}
fn load(p: &str) -> Option<Image> { let d = png::Decoder::new(std::fs::File::open(p).ok()?); let mut r = d.read_info().ok()?; let mut b = vec![0; r.output_buffer_size()]; let i = r.next_frame(&mut b).ok()?; if i.color_type != png::ColorType::Rgba { return None } Some(Image { w: i.width, h: i.height, px: b.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect() }) }

fn base(size: Vec2, scale: f32) -> HudState {
    use ItemKind::*; let sl = |i, r, c, g| SlotView { item: Some(i), rarity: Some(r), count: c, is_gun: g };
    HudState { screen: Screen::Playing, size, scale, time: 3.3, dt: 1.0 / 60.0, fps: 60.0, gpu_ms: 8.4, cam: Camera { pos: vec3(120.0, 14.0, 80.0), rot: Quat::from_euler(EulerRot::YXZ, -0.62, -0.05, 0.0), ..Default::default() }, health: 76.0, shield: 60.0, slots: [sl(AssaultRifle, Rarity::Rare, 24, true), sl(PumpShotgun, Rarity::Epic, 5, true), sl(Sniper, Rarity::Legendary, 3, true), sl(ShieldSmall, Rarity::Uncommon, 4, false), SlotView::default()],
        selected: 1, mag: 24, reserve: 168, item_name: "Assault Rifle".into(), item_rarity: Some(Rarity::Rare), res: [340, 120, 8], crosshair: true, spread_px: 26.0, hit_age: -1.0, alive: 34, kills: 3, storm_label: "Squall closes in".into(), storm_secs: 84.0, player_pos: vec3(120.0, 12.0, 80.0), yaw: -0.62, zone: (vec2(60.0, -40.0), 420.0), next_zone: Some((vec2(-60.0, -120.0), 190.0)), marker: Some(vec2(200.0, 10.0)), mouse: vec2(-10., -10.), place: 7, damage_dealt: 642.0, accuracy: 0.31, survived: 742.0, ..Default::default() }
}
struct Shot { name: &'static str, bg: u8, h: HudState, pre: f32, setup: fn(&mut Ui, &mut HudState) }
fn shots(size: Vec2, sc: f32) -> Vec<Shot> {
    let b = || base(size, sc); let nop: fn(&mut Ui, &mut HudState) = |_, _| {}; let mut v = vec![]; let mut add = |name, bg, h: HudState, pre: f32, setup| v.push(Shot { name, bg, h, pre, setup }); let at = |h: &HudState, x: f32, y: f32, d: f32| { let a = h.size.x / h.size.y; let t = (h.cam.fov_y * 0.5).tan(); h.cam.pos + h.cam.rot * (vec3((x * 2. - 1.) * t * a, (1. - y * 2.) * t, -1.0) * d) };
    let feed = || vec![KillFeed { killer: "Marlow".into(), victim: "Juniper Vance".into(), item: Some(ItemKind::Sniper), rarity: None, age: 1.0, mine: false, down: false }, KillFeed { killer: "You".into(), victim: "Bracken".into(), item: Some(ItemKind::AssaultRifle), rarity: None, age: 1.4, mine: true, down: false }, KillFeed { killer: "".into(), victim: "Odessa".into(), item: None, rarity: None, age: 3.0, mine: false, down: false }, KillFeed { killer: "Tamsin Reyes".into(), victim: "Kit".into(), item: Some(ItemKind::PumpShotgun), rarity: None, age: 5.0, mine: false, down: false }];
    { let mut h = b(); h.feed = feed(); h.numbers = vec![DamageNumber { pos: at(&h, 0.53, 0.44, 24.0), amount: 30.0, head: false, shield: true, age: 0.35 }, DamageNumber { pos: at(&h, 0.53, 0.44, 24.0), amount: 48.0, head: true, shield: false, age: 0.10 }, DamageNumber { pos: at(&h, 0.53, 0.44, 24.0), amount: 30.0, head: false, shield: false, age: 0.55 }]; h.hit_age = 0.05; h.hit_head = true; h.damage_dirs = vec![(0.9, 0.3)]; h.banner = Some(("Squall forming".into(), "The safe circle is set. 1:24 to reach it.".into(), 1.2)); h.show_perf = true; add("hud_combat", 0, h, 0.0, |_, h: &mut HudState| { h.health = 52.0; }); }
    { let mut h = b(); h.selected = 2; h.mag = 1; h.shotgun = true; h.spread_px = 70.0; h.item_name = "Pump Shotgun".into(); h.item_rarity = Some(Rarity::Epic); h.progress = Some(("Reloading".into(), 0.62)); h.hit_kill = true; h.hit_age = 0.12; h.health = 22.0; h.shield = 0.0; h.in_storm = true; h.zone = (vec2(-300.0, -300.0), 260.0); h.storm_label = "Squall moving".into(); h.storm_secs = 23.0; h.elim_banner = Some(("Juniper Vance".into(), 0.6)); h.feed = feed(); add("hud_storm_low", 1, h, 1.0, nop); }
    { let mut h = b(); h.build_mode = true; h.build_piece = Some(PieceKind::Ramp); h.build_mat = Some(Resource::Wood); h.location = Some(("Copper Landing".into(), 1.6)); h.prompt = None; add("hud_build", 0, h, 1.0, |_, h: &mut HudState| h.res[0] += 24); }
    { let mut h = b(); h.build_mode = true; h.build_piece = Some(PieceKind::Wall); h.build_mat = Some(Resource::Wood); h.res = [212, 999, 740]; add("hud_gain", 0, h, 0.4, |_, h: &mut HudState| h.res = [452, 999, 980]); }
    for (n, c) in [("gain_one", (10, 0)), ("gain_two", (10, 10))] { let mut h = b(); h.build_mode = true; h.build_piece = Some(PieceKind::Wall); h.build_mat = Some(Resource::Wood); h.build_cost = Some(c); h.res = [0; 3]; h.prompt = None; add(n, 1, h, 0.4, if n == "gain_one" { |_, h: &mut HudState| h.res = [500, 500, 500] } else { |_, h: &mut HudState| h.res = [240, 120, 60] }); }
    // the margins of the six tiles: long, short, solid and thin things, an empty gun, the pickaxe in hand and not
    for (n, sel) in [("slots_pick", 0u8), ("slots_gun", 1), ("slots_cell", 4)] { let mut h = b(); let v = |i: ItemKind, r, c| SlotView { item: Some(i), rarity: Some(r), count: c, is_gun: i.is_gun() };
        h.slots = [v(ItemKind::Sniper, Rarity::Legendary, 5), v(ItemKind::Pistol, Rarity::Common, 0), v(ItemKind::Smg, Rarity::Epic, 30), v(ItemKind::ShieldBig, Rarity::Rare, 2), v(ItemKind::Grenade, Rarity::Uncommon, 4)]; h.selected = sel; h.mag = 5; h.reserve = 20; h.item_name.clear(); add(n, 1, h, 0.6, nop); }
    for (n, sel, mag, res) in [("guns_belt", 1u8, 100u32, 140u32), ("guns_hook", 2, 6, 0), ("guns_scar", 3, 7, 90)] { let mut h = b(); let v = |i: ItemKind, r, c| SlotView { item: Some(i), rarity: Some(r), count: c, is_gun: i.is_gun() };
        h.slots = [v(ItemKind::Minigun, Rarity::Legendary, 100), v(ItemKind::Grappler, Rarity::Epic, 6), v(ItemKind::BattleRifle, Rarity::Legendary, 7), v(ItemKind::AssaultRifle, Rarity::Uncommon, 30), v(ItemKind::Grenade, Rarity::Common, 4)]; h.selected = 4; h.mag = mag; h.reserve = res; h.item_name.clear(); h.item_rarity = h.slots[sel as usize - 1].rarity;
        h.feed = [(ItemKind::AssaultRifle, Some(Rarity::Uncommon), true), (ItemKind::BattleRifle, Some(Rarity::Legendary), false), (ItemKind::Launcher, None, false), (ItemKind::Minigun, Some(Rarity::Epic), false)].map(|(i, r, m)| KillFeed { killer: "Bramble".into(), victim: "Larkin".into(), item: Some(i), rarity: r, age: 1.0, mine: m, down: false }).to_vec(); add(n, 1, h, 0.4, if sel == 1 { |_, h: &mut HudState| h.selected = 1 } else if sel == 2 { |_, h: &mut HudState| h.selected = 2 } else { |_, h: &mut HudState| h.selected = 3 }); }
    { let mut h = b(); h.prompt = Some(WorldPrompt { pos: at(&h, 0.60, 0.60, 4.0), title: "Bolt-Action Sniper".into(), sub: "Swap with carbine".into(), rarity: Some(Rarity::Legendary), key: "E".into(), progress: 0.0, item: Some(ItemKind::Sniper) }); h.location = None; h.selected = 4; h.item_name = "Charge Cell".into(); h.item_rarity = Some(Rarity::Uncommon); h.progress = None; h.reserve = 0; add("hud_prompt", 1, h, 0.3, nop); }
    { let mut h = b(); h.prompt = Some(WorldPrompt { pos: at(&h, 0.40, 0.55, 4.0), title: "Salvage locker".into(), sub: "Hold to open".into(), rarity: None, key: "E".into(), progress: 0.55, item: None }); h.selected = 0; h.shield = 100.0; h.health = 100.0; h.slots[4] = SlotView { item: Some(ItemKind::Medkit), rarity: Some(Rarity::Uncommon), count: 1, is_gun: false }; add("hud_locker", 2, h, 0.3, nop); }
    // a reload with everything around it that could be in its way
    for (name, scope, captions) in [("reload_hip", 0.0, false), ("reload_captions", 0.0, true), ("reload_scoped", 1.0, false)] { let mut h = b(); h.progress = Some(("Reloading".into(), 0.55)); h.scope = scope; h.settings.captions = captions; if captions { h.captions = vec![("Footsteps, left".into(), 0.5)] }
        h.prompt = Some(WorldPrompt { pos: at(&h, 0.47, 0.70, 3.0), title: "Salvage locker".into(), sub: "Hold to open".into(), rarity: None, key: "E".into(), progress: 0.0, item: None }); add(name, 0, h, 1.0, nop); }
    // the three reticles, on grass, snow and at dusk in the Squall; the sun stands to the upper right of the view
    for (name, bg, pre) in [("scope_grass", 0u8, (|u: &mut Ui, h: &mut HudState| u.glass.sun = h.cam.rot * vec3(0.42, 0.40, -0.80).normalize()) as fn(&mut Ui, &mut HudState)), ("scope_snow", 1, |_, _| ()), ("scope_dusk", 2, |u, h| u.glass.sun = h.cam.rot * vec3(-0.35, 0.10, -0.90).normalize()),
        ("scope_step2", 0, |_, h| h.cam.fov_y = 0.11), ("scope_empty", 0, |_, h| h.mag = 0), ("scope_hit", 2, |_, h| { let pos = h.cam.pos + h.cam.fwd() * 200.0 - Vec3::Y * 3.2; h.numbers = vec![DamageNumber { pos, amount: 126.0, head: false, shield: true, age: 0.2 }] }),
        ("scope_heavy", 0, |u, _| u.glass.reticle = pal_ui::Reticle::Heavy), ("scope_marksman", 1, |u, _| { u.glass.reticle = pal_ui::Reticle::Marksman; u.glass.fall = [0.0; 5] })] {
        let mut h = b(); h.crosshair = true; h.selected = 3; h.scope = 1.0; h.ads = 1.0; h.cam.fov_y = 0.22; h.mag = 3; h.reserve = 12; h.item_name = "Bolt-Action Sniper".into(); h.item_rarity = Some(Rarity::Legendary); add(name, bg, h, 3.5, pre); }
    { let mut h = b(); h.build_mode = false; let mut cells = vec![]; for r in 0..3 { for c in 0..3 { let p = |x: f32, y: f32| at(&h, 0.36 + 0.115 * x, 0.30 + 0.16 * y, 6.0 + 0.5 * x); let (x, y) = (c as f32, r as f32); cells.push([p(x, y), p(x + 1., y), p(x + 1., y + 1.), p(x, y + 1.)]) } } h.edit = Some(EditView { kind: PieceKind::Wall, cols: 3, rows: 3, selected: vec![false, false, false, false, true, false, false, true, false], hover: Some(5), cells }); add("hud_edit", 0, h, 1.0, nop); }
    { let mut h = b(); h.altitude = Some(243.0); h.dt = 1.0 / 60.0; h.crosshair = false; h.transport = Some((vec2(-900., -500.), vec2(800., 700.), 0.55)); h.player_pos = vec3(35., 243., 160.); h.zone = (Vec2::ZERO, 1500.0); h.next_zone = None; h.storm_label = "First circle".into(); h.selected = 0; h.slots = Default::default(); h.res = [0; 3]; h.shield = 0.0; h.health = 100.0; add("hud_drop", 3, h, 1.0, nop); }
    { let mut h = b(); h.screen = Screen::Menu; h.mouse = vec2(0.13, 0.50) * size; add("menu", 0, h, 1.5, |u: &mut Ui, _| u.outfit_names = ["Harbour Rigger", "Ridge Ranger", "Chart Keeper", "Tide Mechanic", "Snowline Scout", "Orchard Hand", "Signal Runner", "Quarry Boss"].map(String::from).to_vec()); }
    for (name, team, fill, choice) in [
        ("home_solo", TeamSize::Solo, [Fill::Bot; 3], false),
        ("home_duo", TeamSize::Duo, [Fill::Bot; 3], false),
        ("home_squad", TeamSize::Squad, [Fill::Bot, Fill::Empty, Fill::Bot], false),
        ("home_switch", TeamSize::Squad, [Fill::Bot; 3], true),
    ] {
        let mut h = b();
        h.screen = Screen::Menu;
        h.cam = Camera { pos: vec3(0.0, 1.3, 0.0), fov_y: 0.62, ..Default::default() };
        h.home = HomeView::offline(MatchMode { team, build: true }, fill, 50, 0, 4);
        h.home.build_choice = choice;
        let ground = [vec3(1.37, 0.0, -8.2), vec3(2.13, 0.0, -9.0), vec3(1.0, 0.0, -9.2), vec3(0.49, 0.0, -10.0)];
        for (place, feet) in h.home.places.iter_mut().zip(ground) {
            place.feet = Some(feet);
        }
        add(name, 0, h, 1.5, |u: &mut Ui, _| u.outfit_names = ["Datum", "Tidewright", "Kilnhand", "Weatherglass"].map(String::from).to_vec());
    }
    // the setup runs before and after the wait; the keys of the first time are taken one per frame
    let shops: [(&'static str, fn(&mut Ui, &mut HudState)); 6] = [
        ("shop_buy", nop),
        ("shop_kinds", nop),
        ("shop_short", |ui, _| walk(ui, "DDLLLR")),
        ("shop_worn", |ui, _| walk(ui, "DDLLLRRR")),
        ("shop_earned", |ui, _| walk(ui, "DDLLLDDRR")),
        ("shop_bought", buy),
    ];
    for (name, setup) in shops {
        let mut h = b();
        (h.screen, h.mouse) = (Screen::Menu, vec2(-10.0, -10.0));
        h.lobby = LobbyView { on: true, page: LobbyPage::Shop, chits: Some(1_240), level: 12, level_done: 0.4, store: if name == "shop_kinds" { full_quay() } else { quay() }, ..Default::default() };
        add(name, 0, h, 2.2, setup);
    }
    { let mut h = b(); h.screen = Screen::Settings; h.mouse = vec2(0.33, 0.33) * size; add("settings", 0, h, 1.0, nop); }
    { let mut h = b(); h.screen = Screen::Loading; h.loading = ("Raising the islands".into(), 0.63); // the setup runs before and after the wait: only the first time starts the pictures
        fn start(u: &mut Ui, _: &mut HudState) { if u.outfit == 0 { u.outfit = 1; u.set_pictures(["shortcut", "keeper"].map(String::from).to_vec(), 0); while let Some((slot, _)) = u.wanted_picture() { u.picture_ready(slot, (2560, 1664), false) } } }
        add("loading_chart", 0, h.clone(), 1.0, nop); add("loading_one", 0, h.clone(), 3.0, start); add("loading_fade", 0, h.clone(), 6.6, start); add("loading_two", 0, h, 9.0, start); }
    { let mut h = b(); h.screen = Screen::Paused; add("paused", 0, h, 1.0, nop); }
    // a squad: one near, one far, one who needs help; the same over grass, snow and at dusk in the Squall
    let squad = |h: &HudState| { let me = h.player_pos; let mate = |place, name: &str, health, shield, state, pos| MateHud { actor: place as u32, name: name.into(), place, bot: true, health, shield, state, pos, marker: None };
        let mut team = vec![mate(1, "Wren", 100.0, 75.0, MateState::Up, at(h, 0.40, 0.56, 12.0) - Vec3::Y * 1.2), mate(2, "Juniper Hale", 24.0, 0.0, MateState::Up, at(h, 0.60, 0.47, 84.0)), mate(3, "Moss", 0.0, 0.0, MateState::Down { left: 0.62 }, me + vec3(-40.0, 0.0, 30.0))]; team[0].marker = Some(vec2(-300.0, 380.0)); team };
    for (name, bg) in [("team_grass", 0u8), ("team_snow", 1), ("team_squall", 2)] { let mut h = b(); h.team = squad(&h); h.in_storm = bg == 2; if bg == 1 { h.team[2].state = MateState::Out; h.team[1].state = MateState::Reviving { done: 0.4 } } add(name, bg, h, 1.0, nop); }
    { let mut h = b(); h.team = squad(&h); let back = h.cam.rot * Vec3::Z; let side = h.cam.rot * Vec3::X; for (mate, (b, s)) in h.team.iter_mut().zip([(8.0, 1.0), (9.0, -2.0), (4.0, 12.0)]) { mate.pos = h.player_pos + back * b + side * s; mate.state = MateState::Up } add("team_behind", 0, h, 1.0, nop); }
    { let mut h = b(); h.team = squad(&h); let ahead = h.cam.rot * -Vec3::Z; let side = h.cam.rot * Vec3::X; for (mate, (a, s)) in h.team.iter_mut().zip([(9.0, 3.0), (34.0, -8.0), (110.0, 22.0)]) { mate.pos = h.player_pos + ahead * a + side * s; mate.state = MateState::Up } add("team_ahead", 0, h, 1.0, nop); }
    { let mut h = b(); h.screen = Screen::Map; h.marker = Some(vec2(330., -390.)); h.team = squad(&h); h.team[1].pos += vec3(150.0, 0.0, 180.0); add("team_map", 0, h, 1.0, nop); }
    { let mut h = b(); h.screen = Screen::Map; h.marker = Some(vec2(330., -390.)); h.transport = Some((vec2(-900., -700.), vec2(800., 500.), 0.4)); add("map", 0, h, 1.0, |u: &mut Ui, _| u.set_pois(&[("Copper Landing", -300., 260.), ("Lantern Point", 420., -380.), ("Hollow Quay", -500., -180.), ("Saltpan Works", 160., 420.), ("Windrow Farm", 40., 20.), ("Frosthook", -60., -560.)].map(|(n, x, z)| Poi { name: n.into(), pos: vec2(x, z), radius: 60., named: true }))); }
    { let mut h = b(); h.item_names[ItemKind::Sniper as usize] = "Heavy Sniper Rifle"; h.item_names[ItemKind::AssaultRifle as usize] = "Suppressed Rifle"; h.slots[2] = SlotView { item: Some(ItemKind::Sniper), rarity: Some(Rarity::Legendary), count: 1, is_gun: true }; h.selected = 3; h.mag = 1; h.reserve = 168; h.item_name = "Heavy Sniper Rifle".into(); h.item_rarity = Some(Rarity::Legendary); h.res = [500; 3]; h.feed = feed();
        h.prompt = Some(WorldPrompt { pos: at(&h, 0.60, 0.60, 4.0), title: "Heavy Sniper Rifle".into(), sub: "Pick up".into(), rarity: Some(Rarity::Legendary), key: "E".into(), progress: 0.0, item: Some(ItemKind::Sniper) }); add("name_long", 1, h, 0.4, |_, h: &mut HudState| h.selected = 3); }
    { let mut h = b(); let l: Vec<Vec3> = [(0.30, 0.45, 12.0), (0.62, 0.40, 31.0), (0.70, 0.55, 8.0), (0.52, 0.50, 38.0)].iter().map(|&(x, y, d)| at(&h, x, y, d)).collect(); for (o, p) in h.sandbox.lockers.iter_mut().zip(l) { *o = Some(p) } h.sandbox.warm = true; h.health = 64.0; add("finds_lockers", 1, h, 0.6, nop); }
    { let mut h = b(); h.sandbox.chart = Some(at(&h, 0.36, 0.42, 84.0)); h.sandbox.hook = Some(true); add("finds_chart", 1, h, 0.6, nop); }
    { let mut h = b(); h.sandbox.hook = Some(false); h.sandbox.glide = true; add("finds_glide", 1, h, 0.6, nop); }
    for (n, c, res) in [("cost_one", (10, 0), 240), ("cost_two", (10, 10), 240), ("cost_short", (10, 10), 4), ("cost_next", (10, 10), 0)] { let mut h = b(); h.build_mode = true; h.build_piece = Some(PieceKind::Wall); h.build_mat = Some(Resource::Wood); h.build_cost = Some(c); h.res = if n == "cost_next" { [4, 30, 0] } else { [res; 3] }; h.prompt = None; h.build_hold = n != "cost_one"; add(n, 1, h, 0.6, nop); }
    { use pal_core::vehicle::{SeatRole, SeatView, VehicleHud, VehicleKind}; let seat = |taken, me, role| SeatView { taken, me, role }; let base = VehicleHud { disc: 0, boosting: false, kind: VehicleKind::Truck, speed: 64.0, gear: 3, rpm: 0.5, fuel: 0.62, health: 0.81, stage: 0, fuse: None, seats: [seat(true, true, SeatRole::Driver), seat(true, false, SeatRole::Cab), seat(false, false, SeatRole::Open), seat(false, false, SeatRole::Open)], seat_count: 4, can_fire: false, flipped: false, flooded: false };
        for (n, v) in [("drive_ok", base), ("drive_low", VehicleHud { fuel: 0.09, health: 0.24, stage: 2, speed: 7.0, flipped: true, ..base }), ("drive_fuse", VehicleHud { health: 0.0, stage: 3, fuse: Some(3.8), ..base }), ("drive_boat", VehicleHud { disc: 0, boosting: false, kind: VehicleKind::Skiff, seats: [seat(true, false, SeatRole::Driver), seat(true, true, SeatRole::Open), seat(false, false, SeatRole::Open), seat(false, false, SeatRole::Open)], seat_count: 3, can_fire: true, ..base }), ("drive_guest", VehicleHud { disc: 0, boosting: false, kind: VehicleKind::Buggy, seats: [seat(true, false, SeatRole::Driver), seat(true, true, SeatRole::Cab), seat(false, false, SeatRole::Open), seat(false, false, SeatRole::Open)], seat_count: 2, can_fire: true, health: 0.5, stage: 1, ..base })] { let mut h = b(); h.vehicle = Some(v); add(n, 1, h, 0.8, nop); } }
    { use pal_core::vehicle::{PilotHud, SeatRole, SeatView, VehicleHud, VehicleKind}; let seat = |taken, me, role| SeatView { taken, me, role }; let none = seat(false, false, SeatRole::Open); let v = VehicleHud { disc: 0, boosting: false, kind: VehicleKind::Plane, speed: 137.0, gear: 1, rpm: 0.8, fuel: 0.62, health: 0.81, stage: 0, fuse: None, seats: [seat(true, true, SeatRole::Driver), none, none, none], seat_count: 2, can_fire: false, flipped: false, flooded: false };
        for (n, height, heat, hot) in [("fly_cool", 43.0, 0.0, false), ("fly_warm", 27.0, 0.55, false), ("fly_hot", 8.0, 0.97, true)] { let mut h = b(); h.vehicle = Some(v); h.pilot = Some(PilotHud { aim: at(&h, 0.53, 0.46, 90.0), height, heat, hot, spin: if heat > 0.0 { 1.0 } else { 0.0 }, flying: true, ..Default::default() }); add(n, 1, h, 0.8, nop); } }
    // the red edge: clear at 30, more at 20, more again at 10, and without movement
    for (n, health, still) in [("low_30", 30.0, false), ("low_20", 20.0, false), ("low_10", 10.0, false), ("low_calm", 10.0, true)] {
        let mut h = b();
        (h.health, h.shield) = (health, 0.0);
        h.settings.reduced_motion = still;
        add(n, 1, h, 1.6, nop);
    }
    {
        use pal_core::vehicle::{SeatRole, SeatView, VehicleHud, VehicleKind};
        let seat = |taken, me, role| SeatView { taken, me, role };
        let base = VehicleHud { disc: 0, boosting: false, kind: VehicleKind::Plane, speed: 64.0, gear: 3, rpm: 0.5, fuel: 0.62, health: 0.81, stage: 0, fuse: None, seats: [seat(false, false, SeatRole::Open); 4], seat_count: 2, can_fire: true, flipped: false, flooded: false };
        // the pilot of a plane: rolling, in the air, guns nearly done, and too low
        use pal_core::vehicle::PilotHud; let plane = VehicleHud { disc: 0, boosting: false, kind: VehicleKind::Plane, seats: [seat(true, true, SeatRole::Driver), seat(true, false, SeatRole::Open), seat(false, false, SeatRole::Open), seat(false, false, SeatRole::Open)], seat_count: 2, ..base };
        let air = PilotHud { height: 84.0, heat: 0.25, spin: 1.0, boost: 0.1, flying: true, ..Default::default() };
        for (n, bg, v, f) in [
            ("pilot_roll", 1, VehicleHud { speed: 41.0, ..plane }, PilotHud { height: 0.0, heat: 0.0, boost: 0.0, spin: 0.0, flying: false, ..air }),
            ("pilot_air", 0, VehicleHud { speed: 137.0, ..plane }, air),
            ("pilot_hot", 1, VehicleHud { speed: 158.0, health: 0.22, stage: 2, ..plane }, PilotHud { heat: 0.7, hot: true, boost: 0.95, boost_hot: true, height: 122.0, ..air }),
            ("pilot_low", 1, VehicleHud { speed: 76.0, fuel: 0.10, ..plane }, PilotHud { height: 14.0, fall: 9.0, ..air }),
        ] { let mut h = b(); h.vehicle = Some(v); h.pilot = Some(PilotHud { aim: at(&h, 0.5, 0.42, 90.0), ..f }); h.prompt = None; add(n, bg, h, 0.8, nop); }
    }
    // the first weapon: a locker in view, one beside the picture, one far away
    for (n, x, metres, near) in [("loot_near", 0.62, 76.0, true), ("loot_beside", 0.62, 34.0, true), ("loot_far", 0.62, 212.0, false)] {
        let mut h = b();
        (h.slots, h.selected) = (Default::default(), 0);
        let ahead = at(&h, x, 0.52, metres);
        let pos = if n == "loot_beside" { h.cam.pos * 2.0 - ahead } else { ahead };
        h.loot = Some(pal_core::options::LootMark { pos, metres, near });
        add(n, 0, h, 0.8, nop);
    }
    // a match without building: the buffer full, half and gone, no materials
    for (n, points, shield) in [("low_buffer_50", 50.0, 100.0), ("low_buffer_20", 20.0, 50.0), ("low_buffer_0", 0.0, 0.0)] {
        let mut h = b();
        (h.health, h.shield, h.build_off, h.buffer) = (100.0, shield, true, Some((points, 50.0)));
        add(n, 0, h, 1.6, nop);
    }
    // learnt at the Squall Table: the circle after the next one, on both maps
    for (n, screen) in [("ring_map", Screen::Map), ("ring_play", Screen::Playing)] {
        let mut h = b();
        h.screen = screen;
        h.sandbox.next_ring = h.next_zone.map(|(middle, radius)| (middle + vec2(radius * 0.3, radius * 0.2), radius * 0.5));
        add(n, 0, h, 1.0, nop);
    }
    // supply crates on both maps: over grass, forest, snow and water, and one beside the player
    for (n, screen) in [("crate_map", Screen::Map), ("crate_play", Screen::Playing)] {
        let mut h = b();
        h.screen = screen;
        let here = vec2(h.player_pos.x, h.player_pos.z);
        h.supply_marks = vec![here + vec2(-45.0, -30.0), vec2(-330.0, -470.0), vec2(300.0, -420.0), vec2(-250.0, 380.0), vec2(420.0, 60.0)];
        add(n, 0, h, 1.0, nop);
    }
    { use pal_core::sandbox::{FishHud, FishStage as F}; for (n, f, pre) in [("fish_charge", FishHud { stage: F::Charge, power: 0.7, ..Default::default() }, 0.4), ("fish_bite", FishHud { stage: F::Bite, ..Default::default() }, 0.26), ("fish_reel", FishHud { stage: F::Reel, strain: 0.34, done: 0.4, ..Default::default() }, 0.6), ("fish_pull", FishHud { stage: F::Reel, strain: 0.86, done: 0.62, pull: true, ..Default::default() }, 0.6)] { let mut h = b(); h.sandbox.fish = Some(f); add(n, 1, h, pre, nop); } { let mut h = b(); h.sandbox.fish = Some(FishHud { stage: F::Show, caught: Some(ItemKind::ShieldSmall), ..Default::default() }); h.sandbox.effects = [Some((ItemKind::Medkit, 7.4, 0.74)), Some((ItemKind::ShieldBig, 2.2, 0.11)), None]; add("fish_show", 1, h, 0.5, nop); } }
    // the gesture wheel over grass, snow, and the Squall: nothing chosen, one chosen, one for two
    for (name, bg, pick, pointer) in [("emote_wheel_open", 0, None, Vec2::ZERO), ("emote_wheel_pick", 1, Some(3), vec2(0.6, -0.6)), ("emote_wheel_pair", 2, Some(5), vec2(-0.6, -0.6))] {
        let mut h = b();
        h.crosshair = false;
        let mut slots = [None; 8];
        for (slot, emote) in slots.iter_mut().zip(Emote::ALL.into_iter().filter(|e| e.ready())) {
            *slot = Some(emote);
        }
        h.emote_wheel = Some(EmoteWheel { slots, pick, pointer, hint: pick.is_none() });
        add(name, bg, h, 0.6, nop);
    }
    // the same on Home, on one that needs more room than the disc
    {
        let mut h = b();
        h.screen = Screen::Menu;
        h.emote_wheel = Some(EmoteWheel { slots: std::array::from_fn(|n| Some(Emote::ALL[n])), pick: Some(4), pointer: vec2(0.0, -0.9), hint: false });
        h.lobby = LobbyView { on: true, page: LobbyPage::Play, chits: Some(1_240), level: 12, level_done: 0.4, ..Default::default() };
        add("emote_wheel_home", 0, h, 0.6, nop);
    }
    { let mut h = b(); h.screen = Screen::Inventory; h.mouse = vec2(0.42, 0.45) * size; add("inventory", 0, h, 1.0, nop); }
    { let mut h = b(); h.screen = Screen::Inventory; h.mouse = vec2(0.42, 0.45) * size; add("inventory_drag", 1, h, 1.0, |_, h: &mut HudState| { h.mouse_down = true; if h.mouse_clicked { h.mouse_clicked = false } h.mouse = vec2(0.40, 0.44) * h.size; }); }
    { let mut h = b(); h.screen = Screen::Defeat; h.health = 0.0; add("defeat", 0, h, 3.0, nop); }
    { let mut h = b(); h.screen = Screen::Victory; h.place = 1; h.kills = 9; h.damage_dealt = 1874.0; h.survived = 1015.0; add("victory", 0, h, 3.0, nop); }
    { let mut h = b(); h.spectating = Some("Marlow".into()); h.feed = feed(); add("spectate", 2, h, 1.0, nop); }
    v
}
/// The stock of the first day, with one thing of every state.
fn quay() -> StoreView {
    let canvas = |id: &'static str, name: &str, line: &str, main: u32, trim: u32| {
        let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        WareRow { id, ware: Ware::Paint(id), name: name.into(), line: line.into(), set: Some("Canvas from the quay"), price: 200, state: WareState::Buy, rarity: Rarity::Uncommon, colours: Some([rgb(main), rgb(trim)]) }
    };
    let mut rows = vec![
        canvas("paint.glider.buoy", "Channel Buoy", "Marks the safe way in.", 0xF3D65B, 0x8C3140),
        canvas("paint.glider.night", "Night Sounding", "One lamp, forty fathoms.", 0x26345A, 0xFFB547),
        canvas("paint.glider.rust", "Hull Rust", "Cut from a wreck, still flying.", 0x9C4A2C, 0xE6D3A8),
        canvas("paint.glider.denim", "Deckhand Denim", "Washed in salt since the first survey.", 0x5F7FA6, 0xF1E6CE),
        canvas("paint.glider.dawn", "First Light", "The hour when the boats go out.", 0xF0B48C, 0x7A3F5E),
        canvas("paint.glider.zinc", "Boathouse Roof", "Beaten flat, bent back.", 0x8D9BA3, 0xF3D65B),
        canvas("paint.glider.tar", "Tarred Rope", "Smells of the yard. Holds for ever.", 0x6B4A3A, 0xF2C48A),
        canvas("paint.glider.oyster", "Oyster Shell", "Grey outside, rose within.", 0xD6B4B6, 0x4A5568),
    ];
    (rows[3].price, rows[3].state) = (2_500, WareState::Short(1_260));
    for bright in [1, 4] { rows[bright].rarity = Rarity::Rare }
    rows[5].state = WareState::Owned;
    rows[6].state = WareState::Worn;
    for (id, name, rank, main, trim) in [("glider.harbour", "Signal orange", 4, 0xE88A3A, 0xF6EBD2), ("glider.marigold", "Chart paper", 9, 0xEAD9B0, 0x3B5F7A), ("glider.tomato", "Deep water", 15, 0x1F5F7A, 0xF2E3C0), ("glider.cobalt", "Brass and ink", 22, 0xC99A4A, 0x1C2744), ("glider.straw", "Snow marker", 30, 0xEDF2F5, 0xC8402F)] {
        let mut row = canvas(id, name, "Survey Office issue. Never sold.", main, trim);
        (row.set, row.price, row.rarity) = (Some("Canvas from your levels"), 0, Rarity::Rare);
        row.state = if rank < 10 { WareState::Owned } else { WareState::Earned(format!("Comes with level {rank}")) };
        rows.push(row);
    }
    StoreView { chits: 1_240, per_match: Some(99.0), gives_way: None, rows, fresh: vec!["paint.glider.night", "paint.glider.rust"], can_return: vec!["paint.glider.zinc", "paint.glider.tar"], featured: vec!["paint.glider.dawn"], daily: vec!["paint.glider.night", "paint.glider.denim", "paint.glider.buoy", "paint.glider.tar"], change_in: Some(18_700) }
}
/// The page is open before the keys come: a new screen swallows what was pressed before.
fn open(ui: &mut Ui) {
    let (size, lobby) = (vec2(1280.0, 832.0), LobbyView { on: true, page: LobbyPage::Shop, store: quay(), ..Default::default() });
    let h = HudState { screen: Screen::Menu, size, scale: 1.0, dt: 1.0 / 60.0, mouse: vec2(-10.0, -10.0), lobby, ..Default::default() };
    for _ in 0..3 { ui.frame(&h, &mut UiDrawList::default()); }
}
/// Arrow keys by their first letters, in the first of the two calls. One is taken per frame.
fn walk(ui: &mut Ui, keys: &str) {
    if ui.shop_stand().id.is_some() { return }
    open(ui);
    for key in keys.chars() { ui.nav(match key { 'L' => Nav::Left, 'R' => Nav::Right, 'U' => Nav::Up, _ => Nav::Down }); }
}
/// Holds the button, and as the picture is taken the thing arrives.
fn buy(ui: &mut Ui, hud: &mut HudState) {
    if ui.shop_stand().id.is_none() { open(ui); ui.shop_keys(true, 0.0); ui.nav(Nav::Accept); return }
    let store = &mut hud.lobby.store; let front = store.featured[0];
    for row in store.rows.iter_mut().filter(|row| row.id == front) { row.state = WareState::Owned }
    store.chits -= 200; store.can_return.push(front); hud.lobby.chits = Some(1_040); hud.dt = 0.08;
}
/// Clean engine captures to draw on; fetched from shots/ or from the copy that travels to the build box.
fn plate(n: &str) -> Option<Image> { ["shots/pal_ui/plates", "crates/pal_ui/plates"].iter().find_map(|d| load(&format!("{d}/{n}.png"))) }
/// The HUD on clean captures: grass, snow (building), dark interior (low health), and inside the Squall. Two layouts of the slot row.
fn looks(st: &SoftTex, v2: bool) {
    use ItemKind::*; let sl = |i, r, c, g| SlotView { item: Some(i), rarity: Some(r), count: c, is_gun: g };
    for pn in ["grass", "snow", "interior", "squall", "swap"] { let Some(bg) = plate(if pn == "swap" { "snow" } else { pn }) else { eprintln!("no plate {pn}"); continue }; let size = vec2(bg.w as f32, bg.h as f32);
        { let look = 0u8; let mut h = base(size, 2.0); h.marker = None; h.res = [340, 120, 8]; h.storm_label = "Squall gathering".into(); let mut from = 2;
            match pn { "grass" => { h.slots = [sl(AssaultRifle, Rarity::Rare, 24, true), sl(PumpShotgun, Rarity::Uncommon, 5, true), sl(Sniper, Rarity::Legendary, 3, true), sl(ShieldSmall, Rarity::Uncommon, 4, false), sl(Medkit, Rarity::Rare, 2, false)]; h.health = 100.0; h.shield = 100.0 }
                "snow" => { h.slots = [sl(AssaultRifle, Rarity::Rare, 24, true), sl(PumpShotgun, Rarity::Uncommon, 0, true), SlotView::default(), sl(Medkit, Rarity::Uncommon, 2, false), SlotView::default()]; h.build_mode = true; h.build_piece = Some(PieceKind::Ramp); h.build_mat = Some(Resource::Wood); h.health = 63.0; h.shield = 38.0; from = 0 }
                "interior" => { h.slots = [sl(Smg, Rarity::Epic, 6, true), sl(Pistol, Rarity::Common, 12, true), sl(Grenade, Rarity::Common, 3, false), SlotView::default(), SlotView::default()]; h.mag = 6; h.reserve = 48; h.item_name = "Stitcher".into(); h.item_rarity = Some(Rarity::Epic); h.health = 22.0; h.shield = 0.0 }
                _ => { h.slots = [sl(Sniper, Rarity::Epic, 5, true), sl(Smg, Rarity::Rare, 30, true), sl(ShieldBig, Rarity::Rare, 2, false), sl(Bandage, Rarity::Common, 9, false), sl(Pistol, Rarity::Legendary, 14, true)]; h.selected = 3; h.item_name = "Heavy Charge Cell".into(); h.item_rarity = Some(Rarity::Rare); h.res = [500, 412, 60]; h.health = 81.0; h.shield = 50.0 } }
            let (mut ui, _) = Ui::new(); ui.new_items = v2; let mut dl = UiDrawList::default(); let mut boot = h.clone(); boot.screen = Screen::Loading; ui.frame(&boot, &mut dl); let mut pre = h.clone(); if pn == "interior" { pre.health = 54.0; pre.shield = 20.0 } pre.selected = from; for _ in 0..60 { ui.frame(&pre, &mut dl); } for _ in 0..(if pn == "interior" { 11 } else { 24 }) { ui.frame(&h, &mut dl); }
            let mut im = bg.clone(); composite(&mut im, &dl, st); let _ = std::fs::create_dir_all("shots/pal_ui/looks"); let _ = im.save_png(&format!("shots/pal_ui/looks/L{}_{pn}.png", look + 1)); println!("L{} {pn}: {} quads", look + 1, dl.verts.len() / 6) } }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let filt = args.first().map(|s| s.as_str()).unwrap_or(""); let (w, h) = args.get(1).and_then(|s| { let (a, b) = s.split_once('x')?; Some((a.parse().ok()?, b.parse().ok()?)) }).unwrap_or((2560u32, 1664u32)); let sc = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.0); let suffix = if args.len() > 1 { format!("_{w}x{h}") } else { String::new() };
    let t = Instant::now(); let (_, tex) = Ui::new(); println!("Ui::new {:.0} ms, font atlas {}x{}, icon atlas {}x{}", t.elapsed().as_secs_f32() * 1e3, tex.font.0, tex.font.1, tex.icons.w, tex.icons.h);
    let _ = std::fs::create_dir_all("shots/pal_ui"); if filt == "atlas" { let mut f = Image::new(tex.font.0, tex.font.1); for (p, v) in f.px.iter_mut().zip(&tex.font.2) { *p = [*v, *v, *v, 255] } let _ = f.save_png("shots/pal_ui/atlas_font.png"); let mut b = Image::new(tex.icons.w, 520); for (i, p) in b.px.iter_mut().enumerate() { let s = tex.icons.px[i]; let a = s[3] as f32 / 255.; *p = std::array::from_fn(|k| if k == 3 { 255 } else { (s[k] as f32 * a + [30., 48., 78.][k] * (1. - a)) as u8 }) } let _ = b.save_png("shots/pal_ui/atlas_icons.png"); return }
    let fits = |sheet: &Image| (sheet.w, sheet.h) == (ware_atlas::WIDTH, ware_atlas::HEIGHT);
    let sheets = ["shots/pal_icons/wares.png", "crates/pal_ui/plates/wares.png"];
    match sheets.iter().find_map(|path| load(path).filter(fits)) { Some(sheet) => set_wares(sheet), None => eprintln!("wares: no sheet, drawn canvas instead") }
    let (map, items) = (load("crates/pal_ui/plates/map.png").or_else(|| load("shots/pal_world/map.png")).unwrap_or_else(mock_map), items()); if items.w == item_atlas::WIDTH { pal_ui::draw::measure_items(&items.px, items.w) } let st = SoftTex { font: Some((tex.font.0, tex.font.1, &tex.font.2)), icons: Some(&tex.icons), items: Some(&items), map: Some(&map) }; if filt == "looks" { looks(&st, items.w == item_atlas::WIDTH && items.h == item_atlas::HEIGHT); return } let mut bgs: Vec<Option<Image>> = vec![None; 4];
    for s in shots(vec2(w as f32, h as f32), sc) { if !filt.is_empty() && filt != "all" && !s.name.contains(filt) { continue } let (mut ui, _) = Ui::new(); let mut hs = s.h.clone(); let mut dl = UiDrawList::default(); let mut boot = hs.clone(); boot.screen = Screen::Loading; ui.frame(&boot, &mut dl); ui.new_items = items.w == item_atlas::WIDTH; (s.setup)(&mut ui, &mut Default::default()); let n = (s.pre * 60.0) as usize + 1; for _ in 0..n { ui.frame(&hs, &mut dl); } (s.setup)(&mut ui, &mut hs); for i in 0..(if s.name == "hud_combat" { 14 } else { 5 }) { hs.mouse_clicked = i == 0 && s.name == "inventory_drag"; ui.frame(&hs, &mut dl); if s.name == "inventory_drag" { hs.mouse = vec2(0.60, 0.56) * hs.size } }
        let k = 400; let t = Instant::now(); for _ in 0..k { hs.dt = 0.0; ui.frame(&hs, &mut dl); } let ms = t.elapsed().as_secs_f32() * 1e3 / k as f32; let bg = bgs[s.bg as usize].get_or_insert_with(|| backdrop(w, h, s.bg)); let mut im = bg.clone(); composite(&mut im, &dl, &st); let p = format!("shots/pal_ui/{}{suffix}.png", s.name); let _ = im.save_png(&p); println!("{:<16} {:>5} quads {:>3} cmds  frame() {ms:.3} ms", s.name, dl.verts.len() / 6, dl.cmds.len()); }
}
/// The same page once more kinds are for sale: something of every size in front.
fn full_quay() -> StoreView {
    let mut store = quay();
    let wares = [
        ("outfit.4", Ware::Outfit(4), "Davit", "Lifts what the sea will not give back.", 800, Rarity::Legendary),
        ("glider.3", Ware::Glider(3), "Eaves", "Half a roof, chimney included.", 500, Rarity::Rare),
        ("glider.7", Ware::Glider(7), "Deck Chair", "Folds the wrong way first.", 400, Rarity::Uncommon),
        ("pickaxe.kedge", Ware::Pickaxe(1), "Kedge", "Holds in any ground.", 400, Rarity::Rare),
        ("back.pack_b", Ware::Back(2), "Tube Pack", "Every map but the right one.", 300, Rarity::Uncommon),
        ("back.pack_c", Ware::Back(3), "Frame Pack", "Carries more than you do.", 300, Rarity::Uncommon),
        ("level_best", Ware::Gesture(Emote::LevelBest), "Level Best", "Somebody has to straighten the horizon.", 150, Rarity::Rare),
        ("squall_watch", Ware::Gesture(Emote::SquallWatch), "Squall Watch", "Here it comes. Nobody runs yet.", 150, Rarity::Rare),
        ("stake_it", Ware::Gesture(Emote::StakeIt), "Stake It", "Long, short, short, long. It holds.", 90, Rarity::Uncommon),
        ("tides_in", Ware::Gesture(Emote::TidesIn), "Tide's In", "Both boots full, and no hurry.", 90, Rarity::Uncommon),
    ];
    for (id, ware, name, line, price, rarity) in wares {
        let (name, line, set) = (name.into(), line.into(), Some("From the wardrobe"));
        store.rows.push(WareRow { id, ware, name, line, set, price, state: WareState::Buy, rarity, colours: None });
    }
    store.featured = vec!["glider.3"];
    store.daily = vec!["glider.7", "pickaxe.kedge", "outfit.4", "back.pack_b", "paint.glider.night", "stake_it"];
    store
}
