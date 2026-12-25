//! Pictures of the lobby without the engine: the real interface over a stand-in for the 3D picture, in which
//! grey figures and discs stand where the camera of the lobby has them.
//! cargo run -p pal_ui --example lobby [name-filter] -> shots/pal_ui/lobby_*.png, at 3:2 and at 16:9
use pal_core::{scene::*, *};
use pal_ui::{soft::*, *};

mod pages;
use pages::*;

/// Radius of a disc, metres.
const DISC: f32 = 0.85;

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
        for (shape, size) in [("3x2", vec2(2560.0, 1664.0)), ("16x9", vec2(2560.0, 1440.0)), ("16x10", vec2(2560.0, 1600.0)), ("4x3", vec2(2048.0, 1536.0))] {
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
