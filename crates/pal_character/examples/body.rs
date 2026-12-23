//! Character review sheets: cargo run -p pal_character --example body -- <mode> <outfit>
//! modes: sheet (everything on one page, cheapest way to review), look (front, 3/4, back 3/4, back + face), face, pose, lod, time
use pal_character::body::{self, rig::*};
use pal_core::{mesh::*, skeleton::*, *};
use pal_preview::*;

const TURN: f32 = 2.75; // face the preview sun
fn cam(m: &MeshData, yaw: f32, pitch: f32, c: Vec3, dist: f32, fov: f32, size: (u32, u32)) -> Image {
    let m = &expo(m); let yaw = yaw + TURN; let c = Quat::from_rotation_y(TURN) * c; let d = vec3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()) * dist;
    render(std::slice::from_ref(m), &Shot { eye: c + d, target: c, fov_deg: fov, size, ground: true, transparent: false })
}
/// pal_preview clips bright paint per channel (hue drifts, ochre goes yellow); the game's curve keeps hue. Darken paint before previewing so hues stay true.
fn expo(m: &MeshData) -> MeshData { let mut o = m.clone(); for v in &mut o.verts { for c in &mut v.col[..3] { *c = (*c as f32 * 0.76) as u8 } } o }
fn deg(x: f32, y: f32, z: f32) -> Quat { Quat::from_rotation_z(z.to_radians()) * Quat::from_rotation_y(y.to_radians()) * Quat::from_rotation_x(x.to_radians()) }
/// CPU skinning with model-axis local rotations.
fn pose(m: &MeshData, rot: &[(J, Quat)], hips: Vec3) -> MeshData {
    let mut w = vec![Mat4::IDENTITY; JN];
    for (i, (_, par, pos)) in JOINTS.iter().enumerate() { let q = rot.iter().find(|r| r.0 as usize == i).map(|r| r.1).unwrap_or(Quat::IDENTITY);
        w[i] = if *par < 0 { Mat4::from_rotation_translation(q, *pos) } else { let pp = JOINTS[*par as usize].2; w[*par as usize] * Mat4::from_rotation_translation(q, *pos - pp + if i == J::Hips as usize { hips } else { Vec3::ZERO }) }; }
    let pal: Vec<Mat4> = w.iter().zip(JOINTS).map(|(w, j)| *w * Mat4::from_translation(-j.2)).collect();
    let mut o = m.clone();
    for (v, s) in o.verts.iter_mut().zip(&m.skin) { let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO); for k in 0..4 { let wt = s.weights[k] as f32 / 255.0; if wt == 0.0 { continue } let b = &pal[s.joints[k] as usize]; p += b.transform_point3(v.p()) * wt; n += b.transform_vector3(v.n()) * wt } v.pos = p.into(); v.set_n(n); }
    o
}
fn skinned(m: &MeshData, pal: &[Mat4]) -> MeshData { let mut o = m.clone(); for (v, s) in o.verts.iter_mut().zip(&m.skin) { let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO); for k in 0..4 { let w = s.weights[k] as f32 / 255.0; if w == 0.0 { continue } let b = &pal[s.joints[k] as usize]; p += b.transform_point3(v.p()) * w; n += b.transform_vector3(v.n()) * w; } v.pos = p.into(); v.set_n(n.normalize_or(Vec3::Y)); } o }
fn poses() -> Vec<(&'static str, Vec<(J, Quat)>, Vec3)> {
    use J::*;
    vec![
        ("t", vec![(UpArmL, deg(0., 0., -40.)), (UpArmR, deg(0., 0., 40.))], Vec3::ZERO),
        ("run", vec![(Hips, deg(-6., 6., 0.)), (Chest, deg(-8., -14., 0.)), (Head, deg(10., 8., 0.)), (UpArmL, deg(50., 10., 38.)), (ForeArmL, deg(80., 0., 10.)), (UpArmR, deg(-45., 0., -38.)), (ForeArmR, deg(75., 0., -10.)), (ThighR, deg(62., 0., 0.)), (ShinR, deg(-80., 0., 0.)), (ThighL, deg(-28., 0., 0.)), (ShinL, deg(-50., 0., 0.)), (FootL, deg(-25., 0., 0.)), (Back1, deg(10., 0., 0.)), (Back2, deg(-28., 0., 0.)), (Back3, deg(-20., 0., 0.))], vec3(0.0, 0.02, 0.0)),
        ("aim", vec![(Chest, deg(-4., 25., 0.)), (Head, deg(2., -22., 4.)), (ClavR, deg(0., 12., 0.)), (UpArmR, deg(35., 48., -20.)), (ForeArmR, deg(35., 62., 0.)), (UpArmL, deg(55., -46., 14.)), (ForeArmL, deg(12., -38., 0.)), (ThighL, deg(14., 6., 0.)), (ShinL, deg(-16., 0., 0.)), (ThighR, deg(-10., -14., 0.)), (ShinR, deg(-8., 0., 0.)), (FingersL, deg(0., 0., 40.)), (Fingers2L, deg(0., 0., 50.)), (FingersR, deg(0., 0., -45.)), (Fingers2R, deg(0., 0., -55.))], vec3(0.0, -0.02, 0.0)),
        ("crouch", vec![(Hips, deg(-18., 0., 0.)), (Spine, deg(-10., 0., 0.)), (Chest, deg(-8., 0., 0.)), (Head, deg(28., 0., 0.)), (UpArmR, deg(40., 25., -10.)), (ForeArmR, deg(50., 35., 0.)), (UpArmL, deg(40., -25., 10.)), (ForeArmL, deg(50., -35., 0.)), (ThighR, deg(100., -12., 0.)), (ShinR, deg(-118., 0., 0.)), (FootR, deg(34., 0., 0.)), (ThighL, deg(62., 12., 0.)), (ShinL, deg(-122., 0., 0.)), (FootL, deg(40., 0., 0.)), (ToeL, deg(40., 0., 0.)), (Back2, deg(12., 0., 0.)), (Back3, deg(18., 0., 0.))], vec3(0.0, -0.40, 0.0)),
    ]
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let mode = a.first().map(|s| s.as_str()).unwrap_or("look"); let i: usize = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(match a.get(1).map(|s| s.as_str()) { Some("h") => 90, Some("hh") => 91, _ => 0 }); // h = hero game mesh, hh = dense sculpt
    let dir = "shots/pal_character";
    if mode == "time" { let mut r = MeshRegistry::new(); let t = std::time::Instant::now(); body::register(&mut r); println!("register {:?}", t.elapsed()); for m in &r.meshes { println!("{} {:?} verts {} bounds {:.2}..{:.2}", m.name, m.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), m.lods[0].verts.len(), m.min, m.max); for l in &m.lods { assert!(l.skin.len() == l.verts.len() && l.skin.iter().all(|s| s.weights.iter().map(|w| *w as u32).sum::<u32>() == 255 && s.joints.iter().all(|j| (*j as usize) < JN)) && l.verts.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())), "bad vertex data in {}", m.name) } } return }
    let t = std::time::Instant::now(); let sel = a.get(1).map(|s| s.as_str()).unwrap_or(""); let k: Kit = match sel { "h" => body::hero::Datum::new().kit(false, true), "hh" => body::hero_kit::high(), _ => body::build(i) }; let tb = t.elapsed();
    if mode == "holes" { // open edges and faces that point against their own vertex normals, for the chart parts (closed sculpts apart from planned cuts)
        for (pi, p) in k.parts.iter().filter(|p| p.chart).enumerate() { use std::collections::BTreeMap; let m = &p.m; let key = |i: u32| { let v = m.verts[i as usize].pos; [(v[0] * 2e5).round() as i32, (v[1] * 2e5).round() as i32, (v[2] * 2e5).round() as i32] };
            let mut e: BTreeMap<([i32; 3], [i32; 3]), i32> = BTreeMap::new(); let mut flips = vec![];
            for t in m.idx.chunks_exact(3) { let k = [key(t[0]), key(t[1]), key(t[2])]; if k[0] == k[1] || k[1] == k[2] || k[2] == k[0] { continue } for j in 0..3 { let (x, y) = (k[j], k[(j + 1) % 3]); if x < y { *e.entry((x, y)).or_default() += 1 } else { *e.entry((y, x)).or_default() -= 1 } }
                let q = [0, 1, 2].map(|j| m.verts[t[j] as usize].p()); let g = (q[1] - q[0]).cross(q[2] - q[0]); let n: Vec3 = (0..3).map(|j| m.verts[t[j] as usize].n()).sum(); if g.normalize_or_zero().dot(n.normalize_or_zero()) < -0.1 { flips.push(((q[0] + q[1] + q[2]) / 3.0, g.length() * 0.5e6)) } }
            let open: Vec<Vec3> = e.iter().filter(|(_, c)| **c != 0).map(|(k, _)| (vec3(k.0[0] as f32, k.0[1] as f32, k.0[2] as f32)) / 2e5).collect(); println!("part {pi}: {} tris, {} unmatched edges, {} flipped", m.tris(), open.len(), flips.len());
            if pi == 0 { for q in open.iter().filter(|q| q.y > 1.50).take(12) { println!("   open {q:.4}") } } for (q, a) in flips.iter().take(12) { println!("   flip {q:.4} {a:.1} mm2") } }
        return }
    if a.get(2).is_some() { for p in &k.parts { println!("  {:6} {:?}", p.m.tris(), Mat::from_u8(p.m.verts[0].mat)) } }
    let l = k.finish(if mode != "lod" { &[] } else { &body::LOD_TRIS }); println!("outfit {i}: build {tb:?} total {:?} lods {:?}", t.elapsed(), l.iter().map(|m| m.tris()).collect::<Vec<_>>());
    let m = l[0].clone().ry(TURN); let mid = vec3(0.0, 0.93, 0.0); let fc = vec3(0.0, 1.70, 0.0);
    match mode {
        "sheet" => { let mut o = Image::new(2000, 1740); for (j, y) in [0.0f32, -0.75, 2.5, 3.14].iter().enumerate() { o.blit(&cam(&m, *y, 0.08, mid, 5.0, 24.0, (400, 860)), j as u32 * 400, 0) }
            let ps = poses(); let q = pose(&l[0], &ps[1].1, ps[1].2).ry(TURN); o.blit(&cam(&q, 2.5, 0.10, mid, 5.4, 24.0, (400, 860)), 1600, 0); let q = pose(&l[0], &ps[3].1, ps[3].2).ry(TURN);
            o.blit(&cam(&m, -0.25, 0.0, fc, 1.25, 22.0, (480, 880)), 0, 860); o.blit(&cam(&m, -1.15, 0.0, fc, 1.25, 22.0, (360, 880)), 480, 860); o.blit(&cam(&m, 2.75, 0.12, vec3(0.0, 1.30, 0.0), 2.3, 24.0, (760, 880)), 840, 860); o.blit(&cam(&q, -0.8, 0.10, mid - Vec3::Y * 0.2, 4.4, 24.0, (400, 880)), 1600, 860); o.save_png(format!("{dir}/sheet{i}.png")).unwrap(); }
        "look" => { let mut o = Image::new(2000, 1000); for (j, y) in [0.0f32, -0.75, 2.5, 3.14].iter().enumerate() { o.blit(&cam(&m, *y, 0.08, mid, 5.0, 23.0, (500, 1000)), j as u32 * 500, 0) } o.save_png(format!("{dir}/look{i}.png")).unwrap(); }
        "face" => { let mut o = Image::new(2000, 800); for (j, y) in [0.0f32, -0.7, 1.57, 2.7].iter().enumerate() { o.blit(&cam(&m, *y, 0.03, fc, 1.25, 20.0, (500, 800)), j as u32 * 500, 0) } o.save_png(format!("{dir}/face{i}.png")).unwrap(); }
        "torso" => { let mut o = Image::new(2000, 900); for (j, y) in [-0.4f32, 2.6].iter().enumerate() { o.blit(&cam(&m, *y, 0.12, vec3(0.0, 1.22, 0.0), 2.4, 24.0, (1000, 900)), j as u32 * 1000, 0) } o.save_png(format!("{dir}/torso{i}.png")).unwrap(); }
        "legs" => { let mut o = Image::new(2000, 900); for (j, y) in [-0.6f32, 2.6].iter().enumerate() { o.blit(&cam(&m, *y, 0.12, vec3(0.0, 0.48, 0.0), 2.6, 24.0, (1000, 900)), j as u32 * 1000, 0) } o.save_png(format!("{dir}/legs{i}.png")).unwrap(); }
        "hand" => { let mut o = Image::new(2000, 900); for (j, (y, p)) in [(-0.9f32, 0.3f32), (0.6, -0.2)].iter().enumerate() { o.blit(&cam(&m, *y, *p, vec3(0.62, 1.07, 0.0), 0.9, 22.0, (1000, 900)), j as u32 * 1000, 0) } o.save_png(format!("{dir}/hand{i}.png")).unwrap(); }
        "pose" => { let mut o = Image::new(2000, 1600); for (j, (_, r, h)) in poses().iter().enumerate() { let q = pose(&l[0], r, *h).ry(TURN); for (row, y) in [-0.7f32, 2.5].iter().enumerate() { o.blit(&cam(&q, *y, 0.10, mid, 5.6, 23.0, (500, 800)), j as u32 * 500, row as u32 * 800) } } o.save_png(format!("{dir}/pose{i}.png")).unwrap(); }
        "lod" => { let mut o = Image::new(2000, 1600); for (j, m) in l.iter().enumerate() { let m = m.clone().ry(TURN); for (row, y) in [-0.7f32, 2.5].iter().enumerate() { o.blit(&cam(&m, *y, 0.10, mid, 5.6, 23.0, (500, 800)), j as u32 * 500, row as u32 * 800) } } o.save_png(format!("{dir}/lod{i}.png")).unwrap(); }
        "game" => { // the view that counts: Animation's own poses, third-person camera, sun then shade
            let mut o = Image::new(2100, 1320); let mk = |v: Vec3, hold: Hold, ads: f32, crouch: bool, sprint: bool, air: bool| AnimInput { grounded: !air, vel_local: v, hold, ads, crouch, sprint, time_in_air: if air { 0.3 } else { 0.0 }, ..Default::default() };
            let set = [(mk(Vec3::ZERO, Hold::Rifle, 0.0, false, false, false), 2.0f32), (mk(vec3(0., 0., 5.6), Hold::Rifle, 0.0, false, false, false), 2.10), (mk(vec3(0., 0., 7.8), Hold::Pickaxe, 0.0, false, true, false), 2.24), (mk(vec3(-4., 0., 2.), Hold::Shotgun, 1.0, false, false, false), 2.05), (mk(vec3(0., 0., 3.), Hold::Rifle, 0.3, true, false, false), 2.3), (mk(vec3(0., 3., 5.6), Hold::Rifle, 0.0, false, false, true), 0.4)];
            let mut lid = bbox(vec3(9.0, 0.2, 9.0), 0.01, 1).at(vec3(0.0, 4.6, 0.0)); lid = lid.paint(Mat::Flat, [120, 120, 120]);
            for (j, (inp, t)) in set.iter().enumerate() { let mut an = pal_character::Animator::new(); if !inp.grounded { let g = AnimInput { grounded: true, vel_local: vec3(0., 0., 5.6), ..*inp }; for _ in 0..60 { an.update(&g, 1.0 / 60.0, 0, &|_, _| 0.0) } } for _ in 0..(t * 60.0) as usize { an.update(inp, 1.0 / 60.0, 0, &|_, _| 0.0) }
                let q = expo(&skinned(&l[0], &an.palette)); for row in 0..2 { let y = if row == 0 { 0.42f32 } else { -0.30 }; let c = vec3(0.0, 1.02, 0.0); let e = c + vec3(y.sin() * 3.4, 0.75, y.cos() * 3.4); let ms = if row == 0 { vec![q.clone()] } else { vec![q.clone(), lid.clone()] };
                    o.blit(&render(&ms, &Shot { eye: e, target: c, fov_deg: 36.0, size: (350, 660), ground: true, transparent: false }), j as u32 * 350, row * 660) } }
            o.save_png(format!("{dir}/game{i}.png")).unwrap(); }
        _ => println!("unknown mode"),
    }
}
