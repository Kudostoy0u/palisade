//! Pictures of the lobby without the engine: the real interface over a stand-in for the 3D picture, in which
//! grey figures and discs stand where the camera of the lobby has them.
//! cargo run -p pal_ui --example lobby [name-filter] -> shots/pal_ui/lobby_*.png, at 3:2 and at 16:9
use pal_core::{lobby::*, rehearsal::Rehearsal, scene::*, *};
use pal_ui::{soft::*, *};

/// Eye of the lobby camera, metres, and its opening: 1.8 m of figure fill 66 % of the height.
const EYE: Vec3 = vec3(0.0, 1.036, 0.0);
const FOV: f32 = 0.577;
const TALL: f32 = 1.8;
/// Where the discs stand, metres.
const DISCS: [Vec3; PLACES] =
    [vec3(0.0, 0.0, -4.6), vec3(-1.02, 0.0, -7.0), vec3(1.12, 0.0, -7.0), vec3(2.02, 0.0, -9.2)];
const DISC: f32 = 0.85;

struct Sample {
    name: &'static str,
    page: LobbyPage,
    mode: MatchMode,
    /// A scene of [`Rehearsal`]; empty: a build without friends.
    people: &'static str,
    /// Opens the page with the modes, or asks "Quit?".
    press: Option<Vec2>,
    /// Where the pointer rests, design units.
    pointer: Vec2,
}

fn samples() -> Vec<Sample> {
    let mode = |team, build| MatchMode { team, build };
    let away = vec2(-50.0, -50.0);
    let card = vec2(160.0, 620.0);
    let play = |name, mode, people, press, pointer| Sample { name, page: LobbyPage::Play, mode, people, press, pointer };
    let page = |name, page| Sample { name, page, mode: mode(TeamSize::Solo, true), people: "", press: None, pointer: away };
    vec![
        play("solo", mode(TeamSize::Solo, true), "alone", None, away),
        play("duo", mode(TeamSize::Duo, false), "duo", None, vec2(180.0, 720.0)),
        play("squad", mode(TeamSize::Squad, true), "full", None, vec2(430.0, 30.0)),
        play("asked", mode(TeamSize::Trio, true), "asked", None, away),
        play("modes", mode(TeamSize::Solo, true), "", Some(card), vec2(500.0, 620.0)),
        play("quit", mode(TeamSize::Duo, true), "duo", Some(vec2(1228.0, 54.0)), vec2(730.0, 490.0)),
        page("locker", LobbyPage::Locker),
        page("wheel", LobbyPage::Locker),
    ]
}

/// A shelf for pictures only; the application shows what exists.
fn locker(part: LockerPart) -> LockerView {
    use Rarity::*;
    let item = |id, name, line, rarity, earn| LockerItem { id, name, line, rarity, earn, colours: None };
    let outfits = vec![
        item("outfit.0", "Datum", "Surveyor. Knows where the ground begins.", Common, None),
        item("outfit.1", "Tidewright", "Repairs boats between two tides.", Uncommon, None),
        item("outfit.2", "Kilnhand", "Smells of clay and hot brick.", Rare, None),
        item("outfit.3", "Weatherglass", "Reads the Squall an hour early.", Epic, None),
        item("outfit.4", "Davit", "Lifts what others leave behind.", Rare, None),
        item("outfit.5", "Leadline", "Has measured every channel twice.", Uncommon, None),
        item("outfit.6", "Dulse", "At home where the kelp is.", Legendary, Some("Reach rank 12")),
    ];
    let names = [
        "Wave", "Salute", "Point", "Shrug", "Cheer", "Bow", "Drum roll", "Plumb line", "Heave ho", "Tide dance",
        "Hammer time", "Sit down",
    ];
    let gestures = names.map(|name| item("gesture", name, "Shown on the wheel in a match and here.", Rare, None));
    let wheel = [Some("Wave"), Some("Salute"), Some("Bow"), None, None, None, None, None];
    let shelf = if part == LockerPart::Gestures { gestures.to_vec() } else { outfits };
    let parts = LockerPart::ALL.to_vec();
    LockerView { part, parts, shelf, chosen: Some(4), wheel, backdrops_ready: 1, ..Default::default() }
}

/// What the application would hand over.
fn view(sample: &Sample, size: Vec2) -> HudState {
    let mut state = HudState { screen: Screen::Menu, size, scale: 2.0, time: 1.7, dt: 1.0 / 60.0, ..Default::default() };
    state.cam = Camera { pos: EYE, fov_y: FOV, ..Default::default() };
    state.home = HomeView::offline(sample.mode, [Fill::Bot; PLACES - 1], 50, 0, 4);
    state.home.build_choice = true;
    if !sample.people.is_empty() {
        state.social = Rehearsal::at("Ada", sample.people).view().clone();
    }
    let quest = |text: &str, done, goal, reward| TodayQuest { text: text.into(), done, goal, reward };
    state.lobby = LobbyView {
        on: true,
        chits: Some(1240),
        level: 12,
        level_done: 0.62,
        page: sample.page,
        locker: locker(if sample.name == "wheel" { LockerPart::Gestures } else { LockerPart::Outfit }),
        today: vec![
            quest("Open 5 salvage lockers", 3, 5, 80),
            quest("Hit 3 targets beyond 100 m", 3, 3, 120),
            quest("Drive 2 km in one match", 0, 2, 60),
        ],
        ..Default::default()
    };
    let mates = state.social.party.as_ref().map(|party| party.mates.clone()).unwrap_or_default();
    for (index, disc) in state.lobby.discs.iter_mut().enumerate() {
        disc.feet = Some(DISCS[index]);
        disc.head = Some(DISCS[index] + vec3(0.0, TALL, 0.0));
        let guest = |mate: &MateView| DiscGuest { name: mate.name.clone(), level: mate.level.into(), ready: mate.ready, here: mate.here };
        disc.who = match mates.get(index) {
            Some(mate) => Some(guest(mate)),
            None if index == 0 => Some(DiscGuest { name: "Ada".into(), level: 12, ready: false, here: true }),
            None => None,
        };
        if disc.who.is_none() && index < sample.mode.team.people() {
            disc.note = "Bot joins".into();
        }
    }
    state
}

fn blend(pixel: &mut [u8; 4], colour: [f32; 3], a: f32) {
    let a = a.clamp(0.0, 1.0);
    for (now, to) in pixel.iter_mut().zip(colour) {
        *now = (*now as f32 * (1.0 - a) + to * a) as u8;
    }
}

/// Evening over water, far away and soft; then discs and figures from back to front.
fn stand_in(state: &HudState) -> Image {
    let (w, h) = (state.size.x as u32, state.size.y as u32);
    let mut image = Image::new(w, h);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
        let t = t.clamp(0.0, 1.0);
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
    };
    for (index, pixel) in image.px.iter_mut().enumerate() {
        let x = (index as u32 % w) as f32 / h as f32;
        let y = (index as u32 / w) as f32 / h as f32;
        let sky = mix([74.0, 112.0, 172.0], [255.0, 206.0, 158.0], y * 1.9);
        let ridge = 0.47 - 0.05 * (x * 3.1).sin() - 0.03 * (x * 7.7 + 1.0).sin();
        let hill = mix([112.0, 126.0, 150.0], [92.0, 118.0, 104.0], (y - ridge) * 8.0);
        let mut colour = mix(sky, hill, (y - ridge) * 60.0);
        colour = mix(colour, mix([126.0, 146.0, 110.0], [58.0, 74.0, 60.0], (y - 0.55) * 2.4), (y - 0.545) * 40.0);
        *pixel = [colour[0] as u8, colour[1] as u8, colour[2] as u8, 255];
    }
    let mut order: Vec<usize> = (0..PLACES).collect();
    order.sort_by(|a, b| DISCS[*a].z.total_cmp(&DISCS[*b].z));
    for index in order {
        let at = |lift: f32| state.cam.project(DISCS[index] + vec3(0.0, lift, 0.0), state.size);
        let (Some(feet), Some(head)) = (at(0.0), at(TALL)) else { continue };
        let metre = (feet.y - head.y) / TALL;
        let flat = EYE.y / -DISCS[index].z;
        let stands = state.lobby.discs[index].who.is_some();
        for y in (head.y - 10.0).max(0.0) as u32..((feet.y + DISC * metre * flat + 20.0) as u32).min(h) {
            for x in (feet.x - DISC * metre * 1.2).max(0.0) as u32..((feet.x + DISC * metre * 1.2) as u32).min(w) {
                let pixel = &mut image.px[(y * w + x) as usize];
                let to = vec2(x as f32 - feet.x, y as f32 - feet.y) / metre;
                let round = vec2(to.x, to.y / flat).length() / DISC;
                blend(pixel, [142.0, 148.0, 158.0], (1.0 - round) * 60.0);
                if index == 0 {
                    blend(pixel, [255.0, 214.0, 138.0], 1.0 - ((round - 0.88) * 22.0).abs());
                }
                if stands {
                    let up = -to.y;
                    let half = match up {
                        u if u > 1.52 => (0.0196 - (u - 1.66).powi(2)).max(0.0).sqrt(),
                        u if u > 0.85 => 0.19 + 0.05 * ((u - 0.85) / 0.6).min(1.0),
                        _ => 0.20,
                    };
                    let gap = up < 0.82 && to.x.abs() < 0.035;
                    if up > 0.0 && !gap {
                        let shade = 0.75 + 0.5 * (to.x / 0.24);
                        let tone = [96.0 * shade, 108.0 * shade, 134.0 * shade];
                        blend(pixel, tone, (half - to.x.abs()) * metre * 0.7);
                    }
                }
            }
        }
    }
    image
}

fn read_png(path: &str) -> Option<Image> {
    let mut reader = png::Decoder::new(std::fs::File::open(path).ok()?).read_info().ok()?;
    let mut bytes = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut bytes).ok()?;
    let px = bytes.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
    (frame.color_type == png::ColorType::Rgba).then_some(Image { w: frame.width, h: frame.height, px })
}

fn main() {
    let filter = std::env::args().nth(1).unwrap_or_default();
    let (_, atlas) = Ui::new();
    let load = |name: &str| read_png(&format!("crates/pal_ui/plates/{name}.png"));
    let (Some(items), Some(map)) = (load("items_v2"), load("map")) else {
        eprintln!("lobby: crates/pal_ui/plates is missing");
        std::process::exit(2);
    };
    draw::measure_items(&items.px, items.w);
    let font = Some((atlas.font.0, atlas.font.1, &atlas.font.2[..]));
    let textures = SoftTex { font, icons: Some(&atlas.icons), items: Some(&items), map: Some(&map) };
    let _ = std::fs::create_dir_all("shots/pal_ui");
    for sample in samples().iter().filter(|sample| sample.name.contains(&filter)) {
        for (shape, size) in [("3x2", vec2(2560.0, 1664.0)), ("16x9", vec2(2560.0, 1440.0))] {
            let mut state = view(sample, size);
            let (mut ui, _) = Ui::new();
            ui.new_items = true;
            let mut list = UiDrawList::default();
            let unit = Ui::unit(size, state.scale);
            if let Some(press) = sample.press {
                // the card stands on the lower edge, so its place is counted from there
                state.mouse = vec2(press.x, size.y / unit - (832.0 - press.y)) * unit;
                for frame in 0..70 {
                    state.mouse_down = frame == 60;
                    ui.frame(&state, &mut list);
                }
            }
            state.mouse = sample.pointer * unit;
            for _ in 0..90 {
                ui.frame(&state, &mut list);
            }
            let mut picture = stand_in(&state);
            composite(&mut picture, &list, &textures);
            let path = format!("shots/pal_ui/lobby_{}_{shape}.png", sample.name);
            match picture.save_png(&path) {
                Ok(()) => println!("{path}  {} quads", list.verts.len() / 6),
                Err(error) => eprintln!("{path}: {error}"),
            }
        }
    }
}
