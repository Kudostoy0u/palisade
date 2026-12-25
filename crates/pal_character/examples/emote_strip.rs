//! Gestures as strips of 24 pictures: `cargo run -p pal_character --release --example emote_strip -- [outfit=N] [view=front|side|back|far|close|closeside|hands|handsback] [at=x,y,z] [from=S] [to=S] [gesture ...]`
//! `film=30`: not a strip but numbered pictures, so many a second, in `shots/pal_character/emote/film/<gesture>/` for `tools/encode.sh`.
//! -> `shots/pal_character/emote/<gesture>_<view>.png`, time left to right and down. Without `outfit` a mannequin
//! (left side teal, right side orange). `far` is how somebody 15 m away sees it, `close` a hand (or whatever is at `at`),
//! `hands` the right and the left hand by turns, the camera goes with them (`handsback` from behind). Pairs are drawn together.
use pal_character::*;
use pal_core::{math::*, mesh::*, skeleton::J, *};
use rayon::prelude::*;

#[allow(dead_code)]
#[path = "anim_strip.rs"]
mod anim_strip;

const FRAMES: usize = 24;
const COLUMNS: usize = 8;
const FPS: f32 = 60.0;
/// The mate of a pair stands this far in front and looks back.
const PAIR_APART: f32 = 2.6;

fn flat(_: f32, _: f32) -> f32 {
    0.0
}

fn skinned(mesh: &MeshData, palette: &[Mat4], root: Mat4) -> MeshData {
    let mut out = mesh.clone();
    for (vertex, skin) in out.verts.iter_mut().zip(&mesh.skin) {
        let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..4 {
            let weight = skin.weights[k] as f32 / 255.0;
            if weight > 0.0 {
                let joint = root * palette[skin.joints[k] as usize];
                p += joint.transform_point3(vertex.p()) * weight;
                n += joint.transform_vector3(vertex.n()) * weight;
            }
        }
        vertex.pos = p.into();
        vertex.set_n(n);
    }
    out.skin.clear();
    out
}

/// The figure of one moment and where its left and its right hand are.
type Seen = (MeshData, [Vec3; 2]);

/// Runs a gesture from standing about and returns the figure of every asked moment.
fn perform(emote: Emote, second: bool, moments: &[f32], body: &MeshData, things: &MeshRegistry, root: Mat4) -> Vec<Seen> {
    let def = emote.def();
    let mut animator = Animator::new();
    animator.set_emote_mate(def.pair.then_some(Vec3::NEG_Z * PAIR_APART));
    let idle = AnimInput { grounded: true, ..Default::default() };
    for _ in 0..90 {
        animator.update(&idle, 1.0 / FPS, 0, &flat);
    }
    let mut out = vec![];
    let mut frame = 0;
    for &moment in moments {
        while (frame as f32) / FPS <= moment {
            let t = frame as f32 / FPS;
            let emote = (!def.over(t)).then_some(EmotePose { emote, t, second });
            let vel_local = vec3(0.0, 0.0, if emote.is_some() { def.speed_at(t) } else { 0.0 });
            animator.update(&AnimInput { emote, vel_local, crouch: emote.is_some() && def.crouch, ..idle }, 1.0 / FPS, 0, &flat);
            frame += 1;
        }
        let mut figure = skinned(body, &animator.palette, root);
        for thing in animator.emote_props() {
            if let Some(id) = things.get(thing.mesh) {
                figure.append(&things.asset(id).lods[0].clone().transform(root * thing.at));
            }
        }
        let hands = [J::FingersL, J::FingersR].map(|j| root.transform_point3(animator.joints[j as usize].w_axis.truncate()));
        out.push((figure, hands));
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |key: &str| args.iter().find_map(|a| a.strip_prefix(key).map(str::to_string));
    let number = |key: &str| value(key).and_then(|v| v.parse::<f32>().ok());
    let wanted: Vec<Emote> = args.iter().filter_map(|a| Emote::parse(a)).collect();
    let wanted = if wanted.is_empty() { Emote::ALL.to_vec() } else { wanted };
    let body = match number("outfit=") {
        Some(n) => build(n as usize).finish(&LOD_TRIS).swap_remove(0),
        None => anim_strip::mannequin(),
    };
    let mut things = MeshRegistry::new();
    register_emote_props(&mut things);
    let tag = number("outfit=").map_or(String::new(), |n| format!("_o{n}"));
    let at: Vec<f32> = value("at=").unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect();
    let at = if let [x, y, z] = at[..] { vec3(x, y, z) } else { vec3(0.05, 1.50, -0.52) };
    let views = value("view=").unwrap_or("front,side".into());
    for emote in wanted {
        let def = emote.def();
        let (from, to) = (number("from=").unwrap_or(0.0), number("to=").unwrap_or(def.enter + def.seconds + 0.3));
        let film = number("film=").filter(|fps| *fps >= 1.0);
        let count = film.map_or(FRAMES, |fps| ((to - from) * fps) as usize);
        let moments: Vec<f32> = (0..count).map(|n| lerp(from, to, n as f32 / (count - 1).max(1) as f32)).collect();
        let first = perform(emote, false, &moments, &body, &things, Mat4::IDENTITY);
        let mate = def.pair.then(|| {
            let root = Mat4::from_translation(vec3(0.0, 0.0, -PAIR_APART)) * Mat4::from_rotation_y(std::f32::consts::PI);
            perform(emote, true, &moments, &body, &things, root)
        });
        for view in views.split(',') {
            let (yaw, pitch, away) = match view {
                "side" => (-1.5708, 0.05, 1.0),
                "back" => (2.6, 0.12, 1.0),
                "far" => (-0.55, 0.06, 3.0),
                _ => (-0.55, 0.06, 1.0),
            };
            let hands = view.starts_with("hands");
            let close = hands || view.starts_with("close");
            let (yaw, wide) = if close {
                (match view { "closeside" => -1.5708, "handsback" => 2.79, _ => -0.35 }, if hands { 0.15 } else { 0.27 })
            } else if def.pair {
                (-1.5708 + 0.35, 1.2)
            } else {
                (yaw, 1.0)
            };
            let bigger = if film.is_some() { 2 } else { 1 };
            let (w, h) = (bigger * if def.pair { 400 } else { 250 }, bigger * 320u32);
            let target = if close { at } else { vec3(0.0, 1.12, if def.pair { -PAIR_APART * 0.5 } else { 0.0 }) };
            let shot = pal_preview::Shot {
                eye: target + look_dir(yaw, pitch) * 4.9 * away * wide,
                target,
                fov_deg: if view == "far" { 27.0 } else { 28.0 },
                size: (w, h),
                ground: true,
                transparent: false,
            };
            let draw = |n: usize| {
                let (figure, reach) = &first[n];
                let mut figures = vec![figure.clone()];
                figures.extend(mate.as_ref().map(|m| m[n].0.clone()));
                let target = if hands { reach[(n + 1) % 2] } else { shot.target };
                pal_preview::render(&figures, &pal_preview::Shot { eye: shot.eye - shot.target + target, target, ..shot })
            };
            if film.is_some() {
                let folder = format!("shots/pal_character/emote/film/{}{tag}_{view}", def.id);
                let failed = (0..count).into_par_iter().filter(|n| draw(*n).save_png(format!("{folder}/shot_{n:04}.png")).is_err()).count();
                println!("{folder}  {count} pictures, {failed} not written");
                continue;
            }
            let mut sheet = Image::new(w * COLUMNS as u32, h * FRAMES.div_ceil(COLUMNS) as u32);
            let images: Vec<Image> = (0..FRAMES)
                .into_par_iter()
                .map(draw)
                .collect();
            for (n, image) in images.iter().enumerate() {
                sheet.blit(image, (n % COLUMNS) as u32 * w, (n / COLUMNS) as u32 * h);
            }
            let path = format!("shots/pal_character/emote/{}{tag}_{view}.png", def.id);
            match sheet.save_png(&path) {
                Ok(()) => println!("{path}  {from:.2} to {to:.2} s"),
                Err(e) => eprintln!("{path}: {e}"),
            }
        }
    }
}
