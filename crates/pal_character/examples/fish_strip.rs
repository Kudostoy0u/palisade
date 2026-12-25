//! Fishing, all seven stages in one run: `cargo run -p pal_character --example fish_strip -- [outfit=N] [crouch]` -> shots/pal_character/fish_side.png (from the right) and fish_eye.png (over the shoulder).
//! The rod is a stand-in of the real size; a red mark shows where the fist belongs, a teal one where the catch lies.
use pal_character::*;
use pal_core::{math::*, mesh::*, sandbox::{BodyPose, FishStage::{self, *}}, *};
use rayon::prelude::*;

const DT: f32 = 1.0 / 60.0;
/// stage, seconds, pictures
const RUN: [(FishStage, f32, usize); 7] = [(Charge, 0.95, 4), (Fly, 0.90, 5), (Wait, 1.2, 1), (Bite, 0.60, 3), (Reel, 2.4, 6), (Land, 0.55, 2), (Show, 1.1, 3)];
fn skin(m: &MeshData, pal: &[Mat4]) -> MeshData { let mut o = m.clone(); for (v, s) in o.verts.iter_mut().zip(&m.skin) { let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO); for k in 0..4 { let w = s.weights[k] as f32 / 255.0; if w > 0.0 { let j = pal[s.joints[k] as usize]; p += j.transform_point3(v.p()) * w; n += j.transform_vector3(v.n()) * w; } } v.pos = p.into(); v.set_n(n); } o.skin.clear(); o }
fn rod() -> MeshData { let b = |s: Vec3, z: f32, y: f32, c: [u8; 3]| bbox(s, 0.003, 1).at(vec3(0.0, y, -z)).paint(Mat::Flat, c);
    b(vec3(0.036, 0.036, 0.39), -0.115, 0.0, [185, 134, 86]).with(b(vec3(0.034, 0.034, 0.152), 0.156, 0.0, [40, 45, 62])).with(b(vec3(0.060, 0.10, 0.11), 0.150, 0.055, [225, 215, 190])).with(b(vec3(0.034, 0.034, 0.136), 0.300, 0.0, [185, 134, 86])).with(b(vec3(0.016, 0.016, 0.60), 0.67, 0.0, [235, 225, 200])).with(b(vec3(0.010, 0.010, 0.62), 1.27, 0.0, [235, 110, 85])) }

fn main() {
    let outfit = std::env::args().skip(1).find_map(|a| a.strip_prefix("outfit=").map(String::from)).unwrap_or_else(|| "0".into()); let mut reg = MeshRegistry::new(); register(&mut reg);
    let body = reg.get(&format!("outfit/{outfit}")).or_else(|| reg.get("outfit/0")).map(|id| reg.asset(id).lods[0].clone()).expect("an outfit"); let rod = rod();
    let mut a = Animator::new(); let low = std::env::args().any(|a| a == "crouch"); let i = AnimInput { hold: Hold::Pickaxe, grounded: true, crouch: low, ..Default::default() }; for _ in 0..80 { a.update(&i, DT, 0, &|_, _| 0.0) }
    let mut frames: Vec<Vec<MeshData>> = vec![];
    for (stage, len, pics) in RUN { let n = (len / DT) as usize; for f in 1..=n { let t = f as f32 * DT; let k = match stage { Charge => saturate(t / 0.9), Reel => 0.5 + 0.5 * (t * 2.0).sin(), _ => 0.0 }; a.set_body_pose(Some(BodyPose::Fish { stage, t, k, lure: vec3(1.5, -1.0, -9.0) })); a.update(&i, DT, 0, &|_, _| 0.0);
        if f * pics / n != (f - 1) * pics / n { let mark = |p: Vec3, c: [u8; 3]| bbox(Vec3::splat(0.03), 0.0, 1).at(p).paint(Mat::Flat, c); let mut v = vec![skin(&body, &a.palette), rod.clone().transform(a.weapon_xform()), mark(a.held_point(Vec3::ZERO), [230, 60, 50])]; if stage == Show { v.push(bbox(vec3(0.09, 0.13, 0.42), 0.03, 2).rot(Quat::from_rotation_y(1.35) * Quat::from_rotation_x(0.5)).at(a.left_palm() + Vec3::Y * 0.05).paint(Mat::Flat, [70, 170, 175])) } frames.push(v) } } }
    for (name, dir, dist) in [("side", vec3(1.0, 0.10, -0.15), 6.6), ("eye", vec3(0.28, 0.30, 1.0), 6.6)] { let (w, h, per) = (300u32, 380u32, 8usize); let mut sheet = Image::new(w * per as u32, h * frames.len().div_ceil(per) as u32); let at = vec3(0.0, 1.25, -0.15);
        let ims: Vec<Image> = frames.par_iter().map(|m| pal_preview::render(m, &pal_preview::Shot { eye: at + dir.normalize() * dist, target: at, fov_deg: 30.0, size: (w, h), ground: true, transparent: false })).collect();
        for (k, im) in ims.iter().enumerate() { sheet.blit(im, (k % per) as u32 * w, (k / per) as u32 * h) } let p = format!("shots/pal_character/fish_{name}{}.png", if low { "_crouch" } else { "" }); if let Err(e) = sheet.save_png(&p) { eprintln!("{p}: {e}") } else { println!("{p}") } }
}
