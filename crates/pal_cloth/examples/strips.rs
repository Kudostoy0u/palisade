//! Filmstrips and numbers: `cargo run -p pal_cloth --example strips -- [clip ...] [cell=320] [near] [every=1]` -> shots/pal_cloth/<clip>.png
//! One block of rows per camera; time runs left to right. The camera keeps its world direction, the actor turns.
use pal_character::*;
use pal_cloth::{body::*, rig::skinned, wardrobe::*, *};
use glam::Vec3A;
use pal_core::{math::*, mesh::*, *};
use rayon::prelude::*;
use std::{f32::consts::PI, sync::Arc};

struct Clip { name: &'static str, warm: f32, step: f32, frames: usize, views: &'static [(f32, f32)], f: fn(f32) -> AnimInput, air: bool }
/// A: behind and slightly above, like a player's camera. B: from behind and above. S: from the left side.
const A: (f32, f32) = (PI + 0.30, 0.20); const B: (f32, f32) = (PI + 0.35, 0.62); const S: (f32, f32) = (PI * 0.5, 0.08);
fn base() -> AnimInput { AnimInput { grounded: true, ..Default::default() } }
fn mv(z: f32) -> AnimInput { AnimInput { vel_local: vec3(0.0, 0.0, z), ..base() } }
fn jump(t: f32, z: f32) -> AnimInput { let vy = 8.0 - 24.0 * t; let y = 8.0 * t - 12.0 * t * t; if t < 0.0 || y < 0.0 { AnimInput { land_impact: if t > 0.0 && t < 0.70 { 8.0 } else { 0.0 }, ..mv(z) } } else { AnimInput { grounded: false, time_in_air: t, vel_local: vec3(0.0, vy, z), ..base() } } }
fn turn(t: f32, a: f32, d: f32, z: f32) -> AnimInput { let s = smoothstep(0.0, 1.0, saturate(t / d)); let e = 0.004; let r = (smoothstep(0.0, 1.0, saturate((t + e) / d)) - smoothstep(0.0, 1.0, saturate((t - e) / d))) / (2.0 * e); AnimInput { yaw: a * s, yaw_rate: a * r, ..mv(z) } }
fn swing(t: f32) -> AnimInput { let n = (t / 0.5).floor(); if t < 0.0 { AnimInput { hold: Hold::Pickaxe, ..base() } } else { AnimInput { hold: Hold::Pickaxe, action: ActionKind::Swing, action_t: (t / 0.5).fract(), action_seq: n as u32 + 1, ..base() } } }
fn clips() -> Vec<Clip> { let c = |name, warm, step, frames, views, f| Clip { name, warm, step, frames, views, f, air: false }; vec![
    c("idle", 3.0, 0.5, 6, &[A, S, (0.5, 0.1)], |_| base()), c("run", 2.0, 0.1, 12, &[A, S], |_| mv(5.6)), c("sprint", 2.0, 0.1, 12, &[A, S], |_| AnimInput { sprint: true, ..mv(7.8) }),
    c("stop", 1.5, 0.1, 12, &[A, S], |t| mv(5.6 * (1.0 - saturate(t / 0.10)))), c("turn90", 1.5, 0.1, 12, &[A, B], |t| turn(t, PI * 0.5, 0.25, 0.0)), c("turn180", 1.5, 0.1, 12, &[A, B], |t| turn(t, PI, 0.35, 0.0)), c("turn_run", 1.5, 0.1, 12, &[A, B], |t| turn(t, PI, 0.4, 5.6)),
    c("jump", 1.5, 0.1, 12, &[A, S, (0.6, 0.05)], |t| jump(t, 5.6)), c("land", 0.6, 0.1, 12, &[A, S], |t| if t < 0.2 { AnimInput { grounded: false, time_in_air: t + 0.8, vel_local: vec3(0.0, -18.0, 0.0), ..base() } } else { AnimInput { land_impact: if t < 0.22 { 18.0 } else { 0.0 }, ..base() } }),
    c("crouch", 0.5, 0.1, 12, &[A, (0.6, 0.05)], |t| AnimInput { crouch: t > 0.0, ..base() }), Clip { air: true, ..c("skydive", 2.5, 0.1, 12, &[A, B], |_| AnimInput { mode: MoveMode::Skydive, grounded: false, vel_local: vec3(0.0, -40.0, 8.0), ..Default::default() }) },
    Clip { air: true, ..c("glide", 3.0, 0.1, 12, &[B, S], |t| AnimInput { mode: MoveMode::Glide, grounded: false, vel_local: vec3((t * 1.6).sin() * 5.0, -5.0, 16.0), ..Default::default() }) }, c("swing", 1.0, 0.1, 12, &[A, S], swing),
] }
/// Outfit 0 without its stand-in cape and hem, split into body (hides under cloth) and gear (worn over it).
fn datum() -> (MeshData, MeshData) {
    let mut kit = pal_character::body::hero::Datum::new().kit(false, false); let list = std::env::var("PARTS").is_ok(); let mut gear = pal_character::body::rig::Kit::default(); let mut i = 0;
    kit.parts = kit.parts.into_iter().filter_map(|p| { let (a, b) = p.m.bounds(); if list { eprintln!("part {i}: {} tris {a:.2} {b:.2} col {:?} joints {:?}", p.m.tris(), p.m.verts.first().map(|v| v.col), p.m.skin.first().map(|v| v.joints)) } i += 1; let out = b.z > 0.27 || (a.y > 0.85 && b.y < 1.03) || (b.y < 1.12 && a.y > 0.80 && b.y - a.y < 0.24 && a.x.abs().max(b.x.abs()) > 0.17 && a.x * b.x > 0.0); if out { gear.parts.push(p); None } else { Some(p) } }).collect();
    (kit.finish(&pal_character::body::LOD_TRIS).swap_remove(0), gear.finish(&pal_character::body::LOD_TRIS).swap_remove(0))
}
fn pick() -> MeshData { let b = |x: f32, y: f32, z: f32, at: Vec3, c: [u8; 3]| bbox(vec3(x, y, z), 0.006, 1).at(at).paint(Mat::Flat, c); b(0.036, 0.8, 0.036, vec3(0.0, 0.18, 0.0), [170, 120, 70]).with(b(0.05, 0.06, 0.6, vec3(0.0, 0.5, 0.0), [150, 160, 175])) }
/// Body vertices that show through the outside of a garment: (count, deepest in metres). Arms are left out: they may be on either side.
fn poke(body: &[Vec3], sheets: &[MeshData]) -> (usize, f32, usize) {
    let tri: Vec<(Vec3, Vec3, Vec3, Vec3)> = sheets.iter().flat_map(|m| m.idx.chunks_exact(3).map(|t| { let p = |k: usize| m.verts[t[k] as usize].p(); let (a, b, c) = (p(0), p(1), p(2)); (a, b, c, (b - a).cross(c - a).normalize_or(Vec3::Z)) })).collect();
    let d: Vec<f32> = body.par_iter().map(|p| { let mut best = (0.06f32, 0.0f32); for (a, b, c, n) in &tri { let h = (*p - *a).dot(*n); if h.abs() >= best.0 { continue } let q = *p - *n * h; let s = |u: Vec3, v: Vec3| (v - u).cross(q - u).dot(*n) >= 0.0; if s(*a, *b) && s(*b, *c) && s(*c, *a) { best = (h.abs(), h) } } best.1 }).collect(); (d.iter().filter(|d| **d > 0.001).count(), d.iter().copied().fold(0.0, f32::max), (0..d.len()).max_by(|a, b| d[*a].total_cmp(&d[*b])).unwrap_or(0))
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let cell = args.iter().find_map(|a| a.strip_prefix("cell=").and_then(|s| s.parse().ok())).unwrap_or(320u32); let level = if args.iter().any(|a| a == "near") { Detail::Near } else if args.iter().any(|a| a == "far") { Detail::Far } else { Detail::Full }; let want: Vec<&String> = args.iter().filter(|a| !a.contains('=') && *a != "near" && *a != "far").collect();
    let (skin, gear) = datum(); let hero = pal_character::body::hero::Datum::new(); let mut caps = fit(&skin, |_| false); caps.extend(FIELD_BOOK); if std::env::var("PARTS").is_ok() { for c in &caps { eprintln!("{c:.3?}") } }
    let flat = |_: f32, _: f32| 0.0; let stand = { let mut a = Animator::new(); for _ in 0..120 { a.update(&base(), 1.0 / 60.0, 0, &flat) } a.palette.to_vec() };
    let clothes = vec![coat_hem(&hero.tail_pins(), &caps), survey_cape(&hero.cape_pins(), &caps, Some(TRIPOD))]; let t0 = std::time::Instant::now(); let rig = Arc::new(Rig::new(clothes, caps, &stand)); eprintln!("rig {:.0} ms, {} nodes, tris {:?}", t0.elapsed().as_secs_f32() * 1e3, rig.nodes(), rig.garments.iter().map(|g| g.lods.iter().map(|l| l.0.tris()).collect::<Vec<_>>()).collect::<Vec<_>>());
    let arm = |s: &SkinAttr| (0..4).filter(|k| ARMS >> s.joints[*k].min(63) & 1 == 1).map(|k| s.weights[k] as u32).sum::<u32>() > 90; let probe: Vec<usize> = skin.idx.iter().map(|i| *i as usize).filter(|i| !arm(&skin.skin[*i]) && skin.verts[*i].pos[0].abs() < 0.40).collect::<std::collections::BTreeSet<_>>().into_iter().step_by(3).collect();
    clips().into_par_iter().filter(|c| want.is_empty() || want.iter().any(|w| w.as_str() == c.name)).for_each(|c| {
        let dt = 1.0 / 60.0; let mut a = Animator::new(); let mut s = ClothSim::new(rig.clone()); let mut pos = Vec3::Y * if c.name == "land" { 14.4 } else { 0.0 }; let mut t = -c.warm; let mut frames = vec![]; let mut out = [(0f32, 0f32, 0usize, 0f32, Vec3::ZERO, 0f32, 0u32); 2]; let mut count = 0u32; let mut jit = 0f32; let mut last: Vec<Vec3A> = vec![]; let mut hem = vec![]; 
        while frames.len() < c.frames {
            let i = (c.f)(t); let r = Quat::from_rotation_y(i.yaw); pos += r * vec3(i.vel_local.x, i.vel_local.y, -i.vel_local.z) * dt; if i.grounded { pos.y = 0.0 } a.update(&i, dt, 0, &flat); let root = Mat4::from_rotation_translation(r, pos);
            s.update(&Inputs { bones: &a.palette, root, time: t + 20.0, wind: Wind::default(), ground: if c.air { None } else { Some((Vec3::ZERO, Vec3::Y)) }, extra: &[] }, dt, level);
            if t >= -1e-4 { let x = s.points(1); if last.len() == x.len() { jit = jit.max(x.iter().zip(&last).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)) } last = x.to_vec(); let h = x[x.len() - 13] - x[12]; hem.push(((h.x).atan2(h.z).to_degrees() - i.yaw.to_degrees(), vec2(h.x, h.z).length()));
                let posed = skinned(&skin, &a.palette); let pts: Vec<Vec3> = probe.iter().map(|k| posed.verts[*k].p()).collect(); for (g, m) in s.posed(2).iter().enumerate() { let top = if g == 0 { 0.96 } else { 1.28 }; let ks: Vec<usize> = (0..pts.len()).filter(|k| skin.verts[probe[*k]].pos[1] < top).collect(); let q: Vec<Vec3> = ks.iter().map(|k| pts[*k]).collect(); let (n, d, at) = poke(&q, &[outer(m, &rig.garments[g].cloth)]); let o = &mut out[g]; let (m, p) = s.stretch(g); o.0 = o.0.max(m); o.1 += p; o.2 = o.2.max(n); if d > o.3 { o.3 = d; o.4 = skin.verts[probe[ks[at]]].p(); o.5 = t } o.6 += (d > 0.005) as u32 } count += 1;
                if t + 1e-4 >= c.step * frames.len() as f32 { let turn = Mat4::from_quat(r); let mut v = vec![posed, skinned(&gear, &a.palette)]; if i.hold == Hold::Pickaxe { v.push(pick().transform(a.weapon_xform())) } v.extend(s.posed(0)); frames.push((v.into_iter().map(|m| m.transform(turn)).collect::<Vec<_>>(), pos.y)) } }
            t += dt; }
        let (w, h) = (cell, cell * 5 / 4); let per = 6usize; let rows = frames.len().div_ceil(per); let mut sheet = Image::new(w * per as u32, h * (rows * c.views.len()) as u32);
        let ims: Vec<(usize, usize, Image)> = (0..frames.len() * c.views.len()).into_par_iter().map(|k| { let (f, v) = (k / c.views.len(), k % c.views.len()); let (yaw, pitch) = c.views[v]; let d = look_dir(yaw, 0.0) * pitch.cos() + Vec3::Y * pitch.sin(); let g = if c.air { 0.0 } else { frames[f].1 }; let tg = vec3(0.0, 0.95, 0.0); let mv = Mat4::from_translation(Vec3::Y * g); let ms: Vec<MeshData> = frames[f].0.iter().map(|m| m.clone().transform(mv)).collect(); (f, v, pal_preview::render(&ms, &pal_preview::Shot { eye: tg + d * 5.0, target: tg + Vec3::Y * g * 0.6, fov_deg: 27.0, size: (w, h), ground: !c.air, transparent: false })) }).collect();
        for (f, v, im) in ims { sheet.blit(&im, (f % per) as u32 * w, ((f / per) + v * rows) as u32 * h) }
        let tag = match level { Detail::Full => "", Detail::Near => "_near", Detail::Far => "_far" }; let p = format!("shots/pal_cloth/{}{tag}.png", c.name); if let Err(e) = sheet.save_png(&p) { eprintln!("{p}: {e}") }
        let hs: Vec<String> = hem.iter().step_by(6).map(|h| format!("{:.0}", h.0)).collect(); println!("{:9} stretch  fastest node {:.0} mm/frame, resets {}, hem angle {}", c.name, jit * 1e3, s.resets(), hs.join(" ")); for (g, o) in out.iter().enumerate() { println!("   {} stretch max {:.1}% mean p99 {:.1}%; through: {} points at most, {:.0} mm at {:.2?} t {:.2}, in {:.0}% of frames", ["hem ", "cape"][g], o.0 * 100.0, o.1 * 100.0 / count as f32, o.2, o.3 * 1e3, o.4, o.5, o.6 as f32 * 100.0 / count as f32) }
    });
}
/// Outer sheets only of the third level (one quad per cell; outer, inner and rim come in that order per panel).
fn outer(m: &MeshData, c: &Cloth) -> MeshData { let mut o = m.clone(); o.idx.clear(); let mut at = 0; for p in &c.panels { let (w, h) = (p.cols - 1, p.rows - 1); let n = w * h * 6; o.idx.extend_from_slice(&m.idx[at..at + n]); at += n * 2 + 2 * (w + h) * 6 } o }
