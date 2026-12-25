//! Down and revive on four backgrounds, drawn by the processor -> shots/pal_ui/moments/down_*.png
//! cargo run -p pal_ui --example downed        A design aid. What counts is the capture from the game.
use pal_core::{options::LessonPart, scene::*, *};
use pal_ui::{soft::*, *};

const DT: f32 = 1.0 / 60.0;

fn load(path: &str) -> Option<Image> {
    let mut reader = png::Decoder::new(std::fs::File::open(path).ok()?).read_info().ok()?;
    let mut bytes = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut bytes).ok()?;
    let n = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        _ => return None,
    };
    Some(Image { w: info.width, h: info.height, px: bytes.chunks_exact(n).map(|c| [c[0], c[1], c[2], 255]).collect() })
}

/// A picture from the game to draw on, or one flat colour when it is not there.
fn plate(name: &str, flat: [u8; 4]) -> Image {
    let found = ["shots/pal_ui/plates", "crates/pal_ui/plates"].iter().find_map(|dir| load(&format!("{dir}/{name}.png")));
    found.unwrap_or_else(|| {
        eprintln!("no plate {name}");
        let mut image = Image::new(2560, 1664);
        image.px.fill(flat);
        image
    })
}

fn mate(actor: ActorId, name: &str, state: MateState, pos: Vec3) -> MateHud {
    MateHud { actor, name: name.into(), place: actor as u8, health: 80.0, state, pos, ..Default::default() }
}

/// The use prompt over the mate, with the key held.
fn help_up(progress: f32) -> WorldPrompt {
    let place = vec3(9.0, 0.6, -14.0);
    WorldPrompt { pos: place, title: "Team mate".into(), sub: "Help up".into(), key: "E".into(), progress, rarity: None, item: None }
}

/// What the player's display is told `t` seconds after the scene began.
fn scene(name: &str, t: f32, h: &mut HudState) {
    let up = MateState::Up;
    let (near, far) = (vec3(9.0, 0.0, -14.0), vec3(-40.0, 0.0, 22.0));
    h.health = 100.0;
    h.shield = 45.0;
    h.team = vec![mate(1, "Tamsin Reyes", up, near), mate(2, "Odell", up, far), mate(3, "Bramwell-Okafor", up, far)];
    match name {
        // the player goes down, takes a hit after 2 s, is helped from 3.4 s, stands at 9.4 s
        "me" | "still" => {
            if (0.2..9.4).contains(&t) {
                let gone = (t.min(3.4) - 0.2) / 60.0 + if t > 2.0 { 0.24 } else { 0.0 };
                let left = 1.0 - gone;
                let helper = (t >= 3.4).then_some(1);
                h.health = 0.0;
                h.shield = 0.0;
                h.down = Some(DownView { left, times: 1, by: None, reviver: helper, done: (t - 3.4) / 6.0 });
            }
        }
        // the third time down: 20 s in all, nearly over
        "last" => {
            let left = (0.42 - t / 20.0).max(0.0);
            h.health = 0.0;
            h.shield = 0.0;
            h.down = Some(DownView { left, times: 3, ..Default::default() });
        }
        // a mate goes down, the player helps from 3 s and lets go at 5 s
        "help" => {
            if t > 0.2 {
                h.team[0].state = MateState::Down { left: 0.67 };
            }
            if (3.0..5.0).contains(&t) {
                h.team[0].state = MateState::Reviving { done: (t - 3.0) / 6.0 };
                h.prompt = Some(help_up(t));
            }
        }
        // a bot has set out to him; the line about crawling leaves after 4 s
        "coming" => {
            h.health = 0.0;
            h.shield = 0.0;
            h.down = Some(DownView { left: 1.0 - t / 60.0, times: 1, ..Default::default() });
            h.team[1].pos = far.lerp(near, (t / 6.0).min(1.0));
            h.down_help.coming = (t > 1.0).then_some(2);
            h.down_help.crawl = ["W", "A", "S", "D"].map(|k| LessonPart::Key(k.into())).to_vec();
        }
        "pad" => {
            h.health = 0.0;
            h.down = Some(DownView { left: 1.0 - t / 60.0, times: 1, ..Default::default() });
            h.down_help.crawl = vec![LessonPart::Key("Left stick".into())];
        }
        // the last one falls, and with him the team
        "team" | "both" => {
            if name == "both" {
                h.team.truncate(1);
            }
            h.place = 9;
            if t > 0.2 {
                h.health = 0.0;
                h.shield = 0.0;
                for m in &mut h.team {
                    m.state = MateState::Out;
                }
                h.ending = Some(Ending { age: t - 0.2, by: "Halvard".into(), item: Some(ItemKind::AssaultRifle), distance: 41.0, players: 50, teams: 17, teams_left: 8, can_continue: t > 1.4, ..Default::default() });
            }
        }
        // helped to the end
        "done" => {
            h.team[0].state = MateState::Down { left: 0.8 };
            if (0.2..6.2).contains(&t) {
                h.team[0].state = MateState::Reviving { done: (t - 0.2) / 6.0 };
                h.prompt = Some(help_up(t));
            } else if t >= 6.2 {
                h.team[0].state = up;
            }
        }
        // two at once, then one is out
        _ => {
            if t > 0.2 {
                h.team[2].state = MateState::Down { left: 0.9 };
            }
            if t > 0.7 {
                h.team[1].state = MateState::Down { left: 0.9 };
            }
            if t > 2.4 {
                h.team[2].state = MateState::Out;
            }
        }
    }
}

fn main() {
    let ((font, letters), (_, icons)) = (font::build(), icons::build());
    let tex = SoftTex { font: Some((font.w, font.h, &letters)), icons: Some(&icons), items: None, map: None };
    let plates = [
        plate("grass", [118, 168, 66, 255]),
        plate("snow", [226, 234, 244, 255]),
        plate("interior", [64, 48, 38, 255]),
        plate("forest", [70, 96, 52, 255]),
    ];
    let scenes: [(&str, &[f32]); 10] = [
        ("coming", &[0.60, 1.60, 3.00, 4.80]),
        ("pad", &[1.60, 3.00]),
        ("team", &[0.30, 0.50, 0.90, 1.60, 1.80, 2.30]),
        ("both", &[0.90, 1.80]),
        ("me", &[0.36, 0.70, 1.02, 1.12, 1.80, 2.10, 2.35, 3.60, 6.00, 9.30, 9.55, 9.90]),
        ("last", &[1.50, 3.10, 5.00, 7.60]),
        ("help", &[0.30, 0.45, 1.50, 3.10, 4.80, 5.15]),
        ("done", &[3.00, 6.10, 6.30, 6.50]),
        ("still", &[0.30, 6.00]),
        ("two", &[0.60, 0.95, 2.30, 2.80]),
    ];
    let only = std::env::args().nth(1);
    let _ = std::fs::create_dir_all("shots/pal_ui/moments");
    for (name, times) in scenes {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        draw(name, times, &plates, &tex);
    }
    println!("ok");
}

/// Runs the scene frame by frame, as the game does, and keeps the frames at `times`.
fn draw(name: &str, times: &[f32], plates: &[Image; 4], tex: &SoftTex) {
    let (cell_w, cell_h) = (1280, plates[0].h / 2);
    let mut sheet = Image::new(cell_w * 2, cell_h * times.len().div_ceil(2) as u32);
    let (mut ui, _) = Ui::new();
    ui.moments = true;
    let mut list = UiDrawList::default();
    let mut frame = 0;
    for (n, &at) in times.iter().enumerate() {
        let plate = &plates[n % 4];
        while frame as f32 * DT <= at {
            let t = frame as f32 * DT;
            let mut h = HudState { screen: Screen::Playing, size: vec2(plate.w as f32, plate.h as f32), scale: 2.0, dt: DT, time: t, cam: Camera { pos: vec3(0.0, 1.8, 4.5), ..Default::default() }, crosshair: true, spread_px: 24.0, hit_age: -1.0, alive: 23, ..Default::default() };
            h.settings.reduced_motion = name == "still";
            scene(name, t, &mut h);
            ui.frame(&h, &mut list);
            frame += 1;
        }
        let mut image = Image { w: plate.w, h: plate.h, px: plate.px.clone() };
        composite(&mut image, &list, tex);
        if (name, n) == ("me", 8) || (name, n) == ("help", 2) {
            let _ = image.save_png(&format!("shots/pal_ui/moments/down_{name}_full.png"));
        }
        let (ox, oy) = (n as u32 % 2 * cell_w, n as u32 / 2 * cell_h);
        for y in 0..cell_h {
            for x in 0..cell_w {
                sheet.px[((oy + y) * sheet.w + ox + x) as usize] = half(&image, x, y);
            }
        }
    }
    let _ = sheet.save_png(&format!("shots/pal_ui/moments/down_{name}.png"));
}

/// Four pixels of the large picture become one.
fn half(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let px = |dx: u32, dy: u32| image.px[((y * 2 + dy).min(image.h - 1) * image.w + (x * 2 + dx).min(image.w - 1)) as usize];
    let four = [px(0, 0), px(1, 0), px(0, 1), px(1, 1)];
    std::array::from_fn(|c| (four.iter().map(|p| p[c] as u32).sum::<u32>() / 4) as u8)
}
