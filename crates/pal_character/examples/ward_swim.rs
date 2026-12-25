//! Wardrobe review of the High Summer outfits: cargo run -p pal_character --example ward_swim -- <mode>...
//! heads: the heads of the game above our two, bald in one skin; hair: both with hair; figures: both beside Datum, same scale and light;
//! dulse, leadline: one sheet about one of them; motion: the game's own poses; back: shoulders under four suns, a real dent stays where it is, a shadow wanders; stride: sprint and
//! crouch walk close up; shade: dark outlines; reach, under, stances print measurements: hands to tools, skin through the cloth, crouch and launcher limits. Pictures go to shots/pal_character/ward_<mode>.png
use pal_character::body::{self, rig::{attr, Kit, Mask}, sculpt, swim, swim_gear};
use pal_core::{math::*, mesh::*, *};
use pal_preview::*;

/// Turns the figure so that the preview sun reaches the face.
const TURN: f32 = 2.75;
const HEAD: Vec3 = Vec3::new(0.0, 1.69, 0.0);
const MIDDLE: Vec3 = Vec3::new(0.0, 0.92, 0.0);

/// The preview clips bright paint per channel, the game does not: darken it first.
fn expo(m: &MeshData) -> MeshData {
    m.clone().map(|v| v.col[..3].iter_mut().for_each(|c| *c = (*c as f32 * 0.76) as u8))
}

fn cam(m: &MeshData, turn: f32, yaw: f32, pitch: f32, at: Vec3, dist: f32, fov: f32, size: (u32, u32)) -> Image {
    let m = expo(m).ry(turn);
    let (yaw, at) = (yaw + turn, Quat::from_rotation_y(turn) * at);
    let d = vec3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()) * dist;
    render(&[m], &Shot { eye: at + d, target: at, fov_deg: fov, size, ground: true, transparent: false })
}

fn skinned(m: &MeshData, pal: &[Mat4]) -> MeshData {
    let mut o = m.clone();
    for (v, s) in o.verts.iter_mut().zip(&m.skin) {
        let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..4 {
            let (b, w) = (&pal[s.joints[k] as usize], s.weights[k] as f32 / 255.0);
            p += b.transform_point3(v.p()) * w;
            n += b.transform_vector3(v.n()) * w;
        }
        v.pos = p.into();
        v.set_n(n.normalize_or(Vec3::Y));
    }
    o
}

fn near(k: Kit) -> MeshData {
    let tris = k.tris();
    let m = k.finish(&[]).swap_remove(0);
    println!("{tris} triangles");
    m
}

/// Leadline with her tattoo as a thin extra layer: the game gets it from the texture, the preview has no textures.
fn leadline() -> MeshData {
    let mut m = near(swim::leadline_body());
    let w = swim::Woman::new(swim::leadline_face());
    let skin = |p: Vec3| w.body(p) - 0.0016;
    for (lo, hi, mask) in [(vec3(-0.58, 1.08, -0.08), vec3(-0.17, 1.52, 0.09), Mask::Body), (vec3(0.02, 0.13, -0.13), vec3(0.22, 0.75, 0.13), Mask::Leg)] {
        let mut ink = sculpt::set_paint(sculpt::nets(lo, hi, 0.0022, 0.002, &skin), Mat::Skin, rgb(0x2C3A5C));
        let wet: Vec<bool> = ink.verts.iter().map(|v| swim_gear::sea_chart(v.p()) > 0.35).collect();
        ink.idx = ink.idx.chunks(3).filter(|t| t.iter().filter(|i| wet[**i as usize]).count() > 1).flatten().copied().collect();
        ink = ink.compact();
        ink.skin = ink.verts.iter().map(|v| attr(v.p(), mask)).collect();
        m.append(&ink);
    }
    m
}

fn animated(inp: AnimInput, seconds: f32) -> pal_character::Animator {
    let mut an = pal_character::Animator::new();
    for _ in 0..(seconds * 60.0) as usize {
        an.update(&inp, 1.0 / 60.0, 0, &|_, _| 0.0);
    }
    an
}

fn posed(m: &MeshData, inp: AnimInput, seconds: f32) -> MeshData {
    skinned(m, &animated(inp, seconds).palette)
}

const STILL: AnimInput = AnimInput { down: None, mode: MoveMode::Ground, vel_local: Vec3::ZERO, yaw: 0.0, aim_pitch: 0.0, yaw_rate: 0.0, grounded: true, crouch: false, sprint: false, ads: 0.0, time_in_air: 0.0, land_impact: 0.0, hold: Hold::Pickaxe, action: ActionKind::None, action_t: 0.0, action_seq: 0, slope: 0.0, slide: 0.0, drop: 0.0, emote: None };

/// Prints how far the skin under the swimwear comes out of the cloth in the game's own movements, over one second each.
/// Slide and climbing have no pose in the animator yet.
fn under(name: &str, kit: &Kit) {
    let mut cloth = MeshData::new();
    kit.parts.iter().filter(|p| p.name == body::hem::OVER).for_each(|p| { cloth.append(&p.m); });
    let Some(body) = kit.parts.first().map(|p| &p.m) else { return };
    let mut covered = body.clone();
    covered.idx = body.idx.chunks(3).filter(|t| t.iter().map(|i| swim::under_suit(body.verts[*i as usize].p())).sum::<f32>() / 3.0 < -0.002).flatten().copied().collect();
    let covered = covered.compact();
    let crouch = AnimInput { crouch: true, hold: Hold::Rifle, ..STILL };
    let air = AnimInput { grounded: false, time_in_air: 2.0, ..STILL };
    let set = [
        ("run", AnimInput { vel_local: vec3(0.0, 0.0, 5.6), ..STILL }), ("sprint", AnimInput { vel_local: vec3(0.0, 0.0, 7.8), sprint: true, ..STILL }),
        ("strafe", AnimInput { vel_local: vec3(5.0, 0.0, 0.0), ..STILL }), ("crouch", crouch), ("crouch walk", AnimInput { vel_local: vec3(0.0, 0.0, 2.6), ..crouch }),
        ("fall", AnimInput { vel_local: vec3(0.0, -12.0, 3.0), ..air }), ("skydive", AnimInput { mode: MoveMode::Skydive, vel_local: vec3(0.0, -40.0, 20.0), ..air }), ("glide", AnimInput { mode: MoveMode::Glide, vel_local: vec3(0.0, -6.0, 14.0), ..air }),
    ];
    for (what, inp) in set {
        let (mut worst, mut most, mut place) = (0.0f32, 0usize, Vec3::ZERO);
        for step in 0..24 {
            let an = animated(inp, 2.0 + step as f32 / 24.0);
            let (skin, suit) = (skinned(&covered, &an.palette), skinned(&cloth, &an.palette));
            let out = skin.idx.chunks(3).filter(|t| {
                let c = t.iter().map(|i| skin.verts[*i as usize].p()).sum::<Vec3>() / 3.0;
                let Some(v) = suit.verts.iter().min_by(|a, b| a.p().distance_squared(c).total_cmp(&b.p().distance_squared(c))) else { return false };
                let d = (c - v.p()).dot(v.n());
                if d > worst {
                    worst = d;
                    place = t.iter().map(|i| covered.verts[*i as usize].p()).sum::<Vec3>() / 3.0;
                }
                d > 0.0005
            }).count();
            most = most.max(out);
        }
        println!("under {name} {what}: at most {most} of {} skin triangles in front of the cloth, worst {:.1} mm at {place:.3?} of the bind pose", covered.tris(), worst * 1000.0);
    }
}

/// Prints the limits that depend on a stance: crouched height over the bare skull, and how far things reach into the launcher's tube.
fn stances(name: &str, kit: &Kit, bald: &MeshData) {
    let launcher = AnimInput { hold: Hold::Launcher, ads: 1.0, ..STILL };
    let crouch = AnimInput { crouch: true, hold: Hold::Rifle, ..STILL };
    let walk = AnimInput { vel_local: vec3(0.0, 0.0, 2.6), ..crouch };
    let set = [
        ("crouch", crouch), ("crouch aiming", AnimInput { ads: 1.0, ..crouch }), ("crouch walk", walk), ("crouch launcher", AnimInput { crouch: true, ..launcher }),
        ("launcher ahead", launcher), ("launcher up", AnimInput { aim_pitch: 0.9, ..launcher }), ("launcher down", AnimInput { aim_pitch: -0.9, ..launcher }),
    ];
    for (what, inp) in set {
        // height over the skull, depth in the tube of hair and of gear
        let (mut over, mut hair, mut gear, mut place) = (f32::MIN, 0.0f32, 0.0f32, Vec3::ZERO);
        for step in 0..12 {
            let an = animated(inp, 2.0 + step as f32 / 12.0);
            let top = |m: &MeshData| m.verts.iter().map(|v| v.pos[1]).fold(f32::MIN, f32::max);
            let skull = top(&skinned(bald, &an.palette));
            let gun = an.weapon_xform().inverse();
            for p in kit.parts.iter().filter(|p| p.name != "hands") {
                let m = skinned(&p.m, &an.palette);
                let is_hair = p.m.verts.first().is_some_and(|v| v.mat == Mat::Hair as u8);
                let is_skin = p.m.verts.first().is_some_and(|v| v.mat == Mat::Skin as u8);
                if !is_skin {
                    over = over.max(top(&m) - skull);
                }
                if inp.hold == Hold::Launcher && !is_skin {
                    for (v, bind) in m.verts.iter().zip(&p.m.verts) {
                        // tube of pal_gear's launcher: axis 12 cm above the palm, from 0.206 m in front to 0.744 m behind, funnel at the rear
                        let q = gun.transform_point3(v.p());
                        if (-0.206..0.744).contains(&q.z) {
                            let r = lerp(0.030, 0.065, smoothstep(0.60, 0.744, q.z));
                            let deep = r - vec2(q.x, q.y - 0.120).length();
                            if !is_hair && deep > gear {
                                place = bind.p();
                            }
                            let worst = if is_hair { &mut hair } else { &mut gear };
                            *worst = worst.max(deep);
                        }
                    }
                }
            }
        }
        let tube = if inp.hold == Hold::Launcher { format!(", in the tube: hair {:.0} mm, gear {:.0} mm at {place:.3?} of the bind pose", hair * 1000.0, gear * 1000.0) } else { String::new() };
        println!("stance {name} {what}: {:.1} cm above the bare skull{tube}", over * 100.0);
    }
}

/// Prints how close a hand comes to the tools on the belt (parts tagged "tools") over one second of running and sprinting.
fn reach(name: &str, kit: &Kit) {
    let part = |tag: &str| {
        let mut m = MeshData::new();
        kit.parts.iter().filter(|p| p.name == tag).for_each(|p| { m.append(&p.m); });
        m
    };
    let (hands, tools) = (part("hands"), part("tools"));
    let still = AnimInput { grounded: true, hold: Hold::Pickaxe, ..Default::default() };
    for (gait, inp) in [("run", AnimInput { vel_local: vec3(0.0, 0.0, 5.6), ..still }), ("sprint", AnimInput { vel_local: vec3(0.0, 0.0, 7.8), sprint: true, ..still })] {
        let mut nearest = (f32::MAX, 0.0f32, Vec3::ZERO);
        for step in 0..30 {
            let t = 2.0 + step as f32 / 30.0;
            let (h, o) = (posed(&hands, inp, t), posed(&tools, inp, t));
            for v in &h.verts {
                let d = o.verts.iter().map(|n| n.p().distance_squared(v.p())).fold(f32::MAX, f32::min).sqrt();
                if d < nearest.0 {
                    nearest = (d, t, v.p());
                }
            }
        }
        println!("reach {name} {gait}: hand and tools {:.0} mm apart at {:.2} s, place {:.3?}", nearest.0 * 1000.0, nearest.1, nearest.2);
    }
}

fn main() {
    for mode in std::env::args().skip(1) {
        let Some(picture) = draw(&mode) else {
            if !["reach", "under", "stances"].contains(&mode.as_str()) {
                println!("modes: bald, heads, hair, figures, dulse, leadline, motion, stride, review, close, back, shade, reach, under, stances");
            }
            continue;
        };
        let name = format!("shots/pal_character/ward_{mode}.png");
        match picture.save_png(&name) {
            Ok(()) => println!("{name}"),
            Err(e) => println!("{name}: {e}"),
        }
    }
}

fn draw(mode: &str) -> Option<Image> {
    let grid = |cols: u32, size: (u32, u32), all: Vec<Image>| {
        let rows = (all.len() as u32).div_ceil(cols);
        let mut o = Image::new(cols * size.0, rows * size.1);
        for (i, p) in all.iter().enumerate() {
            o.blit(p, i as u32 % cols * size.0, i as u32 / cols * size.1);
        }
        o
    };
    let face = |m: &MeshData, yaw: f32| cam(m, TURN, yaw, 0.02, HEAD, 1.6, 13.5, (500, 560));
    let pair = || [near(swim::dulse_body()), leadline()];
    Some(match mode {
        "bald" | "heads" => {
            let skin = [0xC8, 0x98, 0x72];
            let ours = [swim::bald(swim::dulse_face(), skin), swim::bald(swim::leadline_face(), skin)].map(near);
            let mut all = vec![];
            if mode == "heads" {
                all.extend((0..4).map(|i| face(&near(body::build(i)), 0.0)));
            }
            all.extend([face(&ours[0], 0.0), face(&ours[1], 0.0), face(&ours[0], -0.75), face(&ours[1], -0.75)]);
            grid(4, (500, 560), all)
        }
        "hair" => {
            let p = pair();
            let mut all = vec![];
            for m in &p {
                all.extend([0.0f32, -0.75, 1.57, 2.6].map(|y| cam(m, TURN, y, 0.05, vec3(0.0, 1.60, 0.0), 1.9, 17.5, (500, 640))));
            }
            grid(4, (500, 640), all)
        }
        "figures" => {
            let still = AnimInput { grounded: true, hold: Hold::Pickaxe, ..Default::default() };
            let p = [near(body::build(0)), near(swim::dulse_body()), leadline()].map(|m| posed(&m, still, 2.0));
            let size = (420, 800);
            let mut all = vec![];
            for y in [0.0f32, -0.75, 3.14] {
                all.extend(p.iter().map(|m| cam(m, TURN, y, 0.05, MIDDLE, 5.0, 22.5, size)));
            }
            all.extend(p.iter().map(|m| cam(m, TURN, -0.35, 0.03, vec3(0.0, 1.55, 0.0), 2.4, 15.5, size)));
            grid(6, size, all)
        }
        "motion" => {
            let still = AnimInput { grounded: true, hold: Hold::Pickaxe, ..Default::default() };
            let sprint = AnimInput { vel_local: vec3(0.0, 0.0, 7.8), sprint: true, ..still };
            let run = AnimInput { vel_local: vec3(0.0, 0.0, 5.6), hold: Hold::Rifle, ..still };
            let crouch = AnimInput { crouch: true, hold: Hold::Rifle, ..still };
            let set = [(still, 2.0f32), (run, 2.10), (sprint, 2.24), (sprint, 2.42), (crouch, 2.0)];
            let mut all = vec![];
            for m in &pair() {
                all.extend(set.map(|(inp, t)| cam(&posed(m, inp, t), 0.35, 3.0, 0.16, MIDDLE, 4.5, 24.0, (400, 680))));
            }
            grid(5, (400, 680), all)
        }
        "dulse" | "leadline" => {
            let m = if mode == "dulse" { near(swim::dulse_body()) } else { leadline() };
            let still = AnimInput { grounded: true, hold: Hold::Pickaxe, ..Default::default() };
            let sprint = AnimInput { vel_local: vec3(0.0, 0.0, 7.8), sprint: true, ..still };
            let stand = posed(&m, still, 2.0);
            let size = (475, 640);
            let mut all: Vec<Image> = [0.0f32, -0.75, 1.57, 2.6].iter().map(|y| cam(&stand, TURN, *y, 0.05, vec3(0.0, 1.50, 0.0), 2.3, 19.0, size)).collect();
            all.extend([(TURN, 0.0f32), (0.5, 3.14)].map(|(turn, y)| cam(&stand, turn, y, 0.05, MIDDLE, 5.0, 22.5, size)));
            all.push(cam(&stand, 0.5, 3.14, 0.10, vec3(0.0, 1.22, 0.0), 2.4, 19.0, size));
            all.push(cam(&posed(&m, sprint, 2.42), 0.35, 3.0, 0.16, MIDDLE, 4.5, 24.0, size));
            grid(4, size, all)
        }
        "back" => {
            let still = AnimInput { grounded: true, hold: Hold::Pickaxe, ..Default::default() };
            let bald_back = |k: Kit| near(Kit { parts: k.parts.into_iter().filter(|p| p.m.verts.first().is_some_and(|v| v.mat != Mat::Hair as u8)).collect() });
            let mut all = vec![];
            for k in [swim::dulse_body(), swim::leadline_body()] {
                let m = posed(&bald_back(k), still, 2.0);
                all.extend([-0.9f32, -0.2, 0.6, 1.3].map(|t| cam(&m, t, 3.14, 0.12, vec3(0.0, 1.30, 0.0), 2.6, 17.0, (475, 560))));
            }
            grid(4, (475, 560), all)
        }
        "stride" => {
            // sprint and crouch walk from behind and from the side, one stride in eight pictures
            let sprint = AnimInput { vel_local: vec3(0.0, 0.0, 7.8), sprint: true, ..STILL };
            let low = AnimInput { vel_local: vec3(0.0, 0.0, 2.6), crouch: true, hold: Hold::Rifle, ..STILL };
            let mut all = vec![];
            for m in &pair() {
                all.extend((0..5).map(|i| cam(&posed(m, sprint, 2.10 + 0.08 * i as f32), 0.35, 3.0, 0.10, vec3(0.0, 0.92, 0.0), 2.6, 24.0, (380, 420))));
                all.extend((0..3).map(|i| cam(&posed(m, low, 2.10 + 0.16 * i as f32), 0.35, 2.7, 0.10, vec3(0.0, 0.72, 0.0), 2.6, 24.0, (380, 420))));
            }
            grid(8, (380, 420), all)
        }
        "review" => {
            // the sheet for the review: Dulse whole from five sides and in the longest stride, below that head and shoulders
            let m = near(swim::dulse_body());
            let still = AnimInput { hold: Hold::Pickaxe, ..STILL };
            let sprint = AnimInput { vel_local: vec3(0.0, 0.0, 7.8), sprint: true, ..still };
            let stand = posed(&m, still, 2.0);
            let run = posed(&m, sprint, 2.42);
            let views = [(TURN, 0.0f32), (TURN, -0.75), (TURN, 1.57), (TURN, -1.57), (0.5, 3.14)];
            let size = (315, 600);
            let mut all: Vec<Image> = views.iter().map(|(turn, y)| cam(&stand, *turn, *y, 0.05, MIDDLE, 5.0, 22.5, size)).collect();
            all.push(cam(&run, 0.5, 2.6, 0.05, MIDDLE, 5.0, 22.5, size));
            all.extend(views.iter().map(|(turn, y)| cam(&stand, *turn, *y, 0.05, vec3(0.0, 1.46, 0.0), 2.4, 24.0, size)));
            all.push(cam(&run, 0.5, 3.6, 0.05, MIDDLE, 5.0, 22.5, size));
            grid(6, size, all)
        }
        "close" => {
            // hems from near: cup edge under the arm from two sides, seat and leg hem in the longest stride and in the crouch walk
            let sprint = AnimInput { vel_local: vec3(0.0, 0.0, 7.8), sprint: true, ..STILL };
            let low = AnimInput { vel_local: vec3(0.0, 0.0, 2.6), crouch: true, hold: Hold::Rifle, ..STILL };
            let p = pair();
            let mut all: Vec<Image> = p.iter().map(|m| cam(m, TURN, -1.1, 0.0, vec3(0.13, 1.30, -0.04), 1.2, 17.0, (475, 420))).collect();
            all.extend(p.iter().map(|m| cam(m, TURN, -2.0, 0.0, vec3(0.13, 1.28, 0.02), 1.2, 17.0, (475, 420))));
            for (inp, t, y) in [(sprint, 2.10f32, 0.88f32), (sprint, 2.42, 0.88), (low, 2.10, 0.66), (low, 2.42, 0.66)] {
                all.push(cam(&posed(&p[1], inp, t), 0.35, 3.0, 0.10, vec3(0.0, y, 0.05), 1.5, 19.0, (475, 420)));
            }
            grid(4, (475, 420), all)
        }
        "shade" => {
            // plain dark outlines, front and three-quarter: two people must stay two people without paint
            let p = pair().map(|m| posed(&m, STILL, 2.0).map(|v| { v.mat = Mat::Flat as u8; v.col = [16, 18, 24, 255]; }));
            let mut all = vec![];
            for y in [0.0f32, -0.75] {
                all.extend(p.iter().map(|m| cam(m, TURN, y, 0.05, MIDDLE, 5.0, 22.5, (420, 800))));
            }
            grid(4, (420, 800), all)
        }
        "reach" | "under" | "stances" => {
            for (name, kit, face) in [("dulse", swim::dulse_body(), swim::dulse_face()), ("leadline", swim::leadline_body(), swim::leadline_face())] {
                match mode {
                    "reach" => reach(name, &kit),
                    "under" => under(name, &kit),
                    _ => stances(name, &kit, &swim::bald(face, [0xC8, 0x98, 0x72]).merged()),
                }
            }
            return None;
        }
        _ => return None,
    })
}
