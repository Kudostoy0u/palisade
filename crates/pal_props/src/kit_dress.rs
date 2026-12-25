//! What makes one window differ from the next: curtains, a blind half down, a flower box, a lit room, boards. Small separate meshes in the frame of the
//! window panel, so any panel takes any state and its colour comes from the instance tint.
use super::geo::*;
use super::style::*;
use super::wall::{self, Op, K, T};
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::PI;

pub const STATES: [&str; 5] = ["curtain", "blind", "plant", "lit", "boarded"];
pub const PARTS: [&str; 3] = ["wall_window", "wall_window2", "wall_bay"];
/// Tints for curtains, blinds and flower boxes.
pub const CLOTH: [[u8; 4]; 6] = [[232, 108, 84, 255], [92, 124, 168, 255], [236, 186, 92, 255], [148, 184, 150, 255], [248, 238, 214, 255], [186, 128, 150, 255]];

/// Mesh name of a window state, or None where it makes no sense (no curtains or flowers on a workshop, no boards over a bay).
pub fn dress(style: &str, part: &str, state: &str) -> Option<String> {
    let p = super::base_part(part); let ok = STYLES.iter().any(|s| s.1 == style) && PARTS.contains(&p) && STATES.contains(&state) && !(style == "industrial" && matches!(state, "curtain" | "plant")) && !(p == "wall_bay" && matches!(state, "plant" | "boarded")) && !(style == "brick" && p == "wall_window2" && matches!(state, "plant" | "curtain"));
    ok.then(|| format!("kit/{style}/win_{state}_{p}{}", if matches!(state, "curtain" | "blind" | "lit") { "_ns" } else { "" })) // _ns: the renderer draws no shadow for what hangs inside the opening
}
/// State for window number `col` (counted along the front) on storey `floor`: side by side and one above the other always differ. None leaves the bare window.
pub fn pick(seed: u32, col: u32, floor: u32) -> Option<&'static str> { const R: [Option<&str>; 8] = [Some("curtain"), None, Some("blind"), Some("plant"), Some("lit"), None, Some("curtain"), Some("plant")]; R[((seed as u64 + col as u64 * 3 + floor as u64) % 8) as usize] }

fn ops(st: St, part: &str) -> Vec<Op> { match part { "wall_window" => wall::window(st), "wall_window2" => wall::window2(st), "wall_bay" => vec![Op { r: super::extra::BAY, k: K::Win, mx: 0, my: 0, shut: 0 }], _ => vec![] } }

/// The pane's haze washes out whatever hangs behind it, so the face seen from the street lies just in front of the glass, behind the glazing bars.
const PANE: f32 = -0.034;
/// Hanging cloth between x0 and x1, visible from both sides. `tie` pulls it toward x0 a third of the way up.
fn cloth(g: &mut G, x0: f32, x1: f32, y0: f32, y1: f32, z: f32, tie: f32, p: Paint) { let grid = match (g.lod, tie > 0.0) { (2.., _) => (1, 1), (0, true) => (8, 4), (0, false) => (12, 1), (_, true) => (1, 3), _ => (1, 1) }; cloth_grid(g, grid, x0, x1, y0, y1, [PANE, z], tie, p) }
#[allow(clippy::too_many_arguments)]
fn cloth_grid(g: &mut G, (nu, nv): (usize, usize), x0: f32, x1: f32, y0: f32, y1: f32, [front, back]: [f32; 2], tie: f32, p: Paint) {
    let w = x1 - x0; let folds = (w.abs() / 0.13).round().max(2.0); let amp = if g.lod == 0 { 0.022 } else { 0.0 };
    let at = |u: f32, v: f32| { let pinch = 1.0 - tie * (1.0 - ((v - 0.36) / 0.45).powi(2)).clamp(0.0, 1.0); (vec3(x0 + w * u * pinch, lerp(y0, y1, v), amp * (u * folds * PI).sin()), (u * folds * PI).cos() * amp * folds * PI / w) };
    for s in [-1.0f32, 1.0] { if s > 0.0 && g.lod > 1 { continue } for i in 0..nu { for j in 0..nv { let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(a, b)| { let (u, v) = (a as f32 / nu as f32, b as f32 / nv as f32); let (q, d) = at(u, v); (vec3(q.x, q.y, if s < 0.0 { front + q.z * 0.25 } else { back + q.z }), (vec3(-d, 0.0, 1.0) * s).normalize(), vec2(u * w.abs(), -v * (y1 - y0)) / p.mat.info().tile_m) });
        let fold = if g.lod == 0 { 0.94 + 0.08 * ((i as f32 + 0.5) / nu as f32 * folds * PI).sin() } else { 0.96 }; g.fan(&c, p.k(if s < 0.0 { fold * 0.9 } else { fold })) } } }
}
/// Off switch for what hangs in every window of a lived-in style: false leaves the bare panes.
const HUNG: bool = true;
/// Curtains or a blind that belong to the window panel itself. They cost triangles but no draw call, unlike the separate states above. One opening gets tied
/// curtains, a pair gets blinds, and every finish has its own cloth, so two houses of one style differ in their windows too.
/// Shopfronts, barns and workshops keep the clear pane. They hang behind glass and glazing bars, so a separate state (in front of the pane) can still be put over them.
pub fn hung(st: St, part: &str, finish: u8, lod: u8) -> Option<MeshData> {
    let blind = match (st, part) { _ if !HUNG => return None, (St::Suburb | St::Brick | St::Cabin, "wall_window") => false, (St::Suburb | St::Cabin | St::Modern, "wall_window2") | (St::Modern, "wall_window") => true, _ => return None };
    let mut g = G::new(lod); let c = CLOTH[(finish as usize + st as usize) % CLOTH.len()].map(|v| (v as u16 * 9 / 10) as u8); let linen = if blind { fixed(Mat::Fabric, 214, 184, 134) } else { fixed(Mat::Fabric, c[0], c[1], c[2]) }; let rod = fixed(Mat::WoodPainted, 120, 84, 60); let e = 0.02; let (f, z) = (0.004, 0.034);
    for (i, o) in ops(st, part).iter().enumerate() { let r = o.r; let (a, b, top) = (r.x0 + e, r.x1 - e, r.y1 - 0.04); let mut face = |x0: f32, x1: f32, y0: f32, y1: f32, p: Paint| { g.quad([vec3(x0, y0, f), vec3(x1, y0, f), vec3(x1, y1, f), vec3(x0, y1, f)], -Vec3::Z, p); if lod < 2 { g.quad([vec3(x0, y0, z), vec3(x1, y0, z), vec3(x1, y1, z), vec3(x0, y1, z)], Vec3::Z, p) } };
        if blind { let low = top - (r.y1 - r.y0) * (0.2 + 0.16 * hash2(i as i32, st as i32 * 7 + finish as i32, 71)); face(a, b, low, top, linen); if lod < 2 { face(a, b, low - 0.035, low, rod) } }
        else { let k = r.w() * 0.27; if lod > 1 { face(a, a + k, r.y0 + 0.03, top, linen.k(0.92)); face(b - k, b, r.y0 + 0.03, top, linen.k(0.92)) } else { face(a, b, top - 0.15, top, linen.k(0.84)); let grid = if lod == 0 { (3, 3) } else { (1, 3) }; for (x0, x1) in [(a, a + k), (b, b - k)] { cloth_grid(&mut g, grid, x0, x1, r.y0 + 0.03, top - 0.15, [f, z], 0.45, linen) } } } }
    Some(g.m)
}
/// Upright cutout card rooted at its lower edge; the texture's stem end is v = 1.
fn card(g: &mut G, c: Vec3, w: f32, h: f32, yaw: f32, lean: f32, p: Paint) {
    let r = vec3(yaw.cos(), 0.0, -yaw.sin()) * w * 0.5; let up = vec3(0.0, h, -lean); let n = vec3(yaw.sin() * 0.4, 0.8, -0.6).normalize(); g.fan(&[(c - r, n, vec2(0.0, 1.0)), (c + r, n, vec2(1.0, 1.0)), (c + r + up, n, vec2(1.0, 0.0)), (c - r + up, n, vec2(0.0, 0.0))], p)
}
/// How far the sill or frame stands out from the wall's centre line.
fn sill_front(st: St) -> f32 { match st { St::Modern => T + 0.1, St::Cabin => T + 0.11, _ => T + 0.09 } }

pub fn mesh(st: St, lod: u8, part: &str, state: &str) -> MeshData {
    let mut g = G::new(lod); let linen = prim(Mat::Fabric, 252, 248, 240); let rod = fixed(Mat::WoodPainted, 120, 84, 60);
    for (i, o) in ops(st, part).iter().enumerate() { let r = o.r; let (w, h) = (r.w(), r.y1 - r.y0); let z = 0.062; let e = 0.02;
        match state {
            "curtain" => { let k = (w * 0.3).min(0.62); let top = r.y1 - 0.05; cloth(&mut g, r.x0 + e, r.x0 + e + k, r.y0 + 0.03, top, z, 0.45, linen); cloth(&mut g, r.x1 - e, r.x1 - e - k, r.y0 + 0.03, top, z, 0.45, linen); g.board(vec3(r.x0 + e, top - 0.14, PANE - 0.007), vec3(r.x1 - e, top + 0.02, z - 0.026), 0.0, 0, 0, linen.k(0.86)) }
            "blind" => { let down = h * (0.42 + 0.13 * hash2(i as i32, st as i32, 71)); let (a, b) = (r.y1 - down, r.y1 - 0.09); let n = if lod == 0 { ((b - a) / 0.11).round() as usize } else { 1 };
                for s in [-1.0f32, 1.0] { let sg = if lod == 0 { laps(a, b, n, 0.006, 0.0, linen, 0.05, 9) } else { flat(a, b, linen) }; g.sheet(&Sheet { side: s, off: if s < 0.0 { -PANE - 0.004 } else { z }, along_y: true, segs: &sg, c0: r.x0 + e, c1: r.x1 - e, holes: &[], cw: -1.0, clip: None, fit: vec2(w, h) }) }
                g.board(vec3(r.x0 + e, r.y1 - 0.09, PANE - 0.007), vec3(r.x1 - e, r.y1 - 0.01, z + 0.03), 0.01, 0, 0, linen.k(0.8)); g.board(vec3(r.x0 + e, a - 0.035, PANE - 0.008), vec3(r.x1 - e, a + 0.005, z + 0.012), 0.0, 0, 0, rod); if lod == 0 { g.board(vec3(r.cx() - 0.004, a - 0.22, z - 0.004), vec3(r.cx() + 0.004, a - 0.03, z + 0.004), 0.0, 0, 0, rod) } }
            "plant" => { let (a, b) = (r.x0 + 0.05, r.x1 - 0.05); let f = -sill_front(st) + 0.03; let (y0, y1) = (r.y0 + 0.004, r.y0 + 0.17); g.board(vec3(a, y0, f - 0.17), vec3(b, y1, f), 0.014, 0, 0, prim(Mat::WoodPainted, 250, 246, 238)); if lod == 0 { g.board(vec3(a - 0.015, y1 - 0.035, f - 0.185), vec3(b + 0.015, y1, f + 0.012), 0.008, 0, 0, prim(Mat::WoodPainted, 226, 220, 210)) }
                if lod > 1 { card(&mut g, vec3(r.cx(), y1 - 0.03, f - 0.085), b - a, 0.3, 0.0, 0.1, Paint { mat: Mat::Fern, col: [104, 160, 78], flag: 2, h: false, emis: 0 }); continue }
                let step = if lod == 0 { 0.2 } else { 0.36 }; let n = ((b - a) / step).round().max(2.0) as i32; let bloom = [[250u8, 128, 104], [255, 214, 104], [244, 236, 240]][(i + st as usize) % 3];
                for k in 0..n { let q = |s: i32| hash2(k * 13 + i as i32, s, st as u32 + 31); let c = vec3(a + (b - a) * (k as f32 + 0.5) / n as f32 + (q(1) - 0.5) * 0.05, y1 - 0.03, f - 0.085); let s = if lod == 0 { 1.0 } else { 1.7 }; let green = [92 + (q(2) * 36.0) as u8, 150 + (q(3) * 26.0) as u8, 74]; let leaf = |k: f32| Paint { mat: Mat::Fern, col: green, flag: 2, h: false, emis: 0 }.k(k);
                    card(&mut g, c, 0.34 * s, 0.24 + q(4) * 0.08, q(5) * 0.8 - 0.4, 0.09, leaf(1.0)); if lod == 0 { card(&mut g, c - Vec3::Z * 0.03, 0.3, 0.2, 1.3 + q(6) * 0.5, 0.05, leaf(0.88)) } card(&mut g, c - Vec3::Z * 0.045, 0.3 * s, 0.3 + q(7) * 0.1, q(8) * 0.7 - 0.35, 0.11, Paint { mat: Mat::Flower, col: bloom, flag: 2, h: false, emis: 0 }) } }
            "lit" => { let mut p = fixed(Mat::Fabric, 255, 214, 148); p.emis = 70; let k = w * 0.47; cloth(&mut g, r.x0 + e, r.x0 + e + k, r.y0 + 0.03, r.y1 - 0.04, z, 0.0, p); cloth(&mut g, r.x1 - e, r.x1 - e - k, r.y0 + 0.03, r.y1 - 0.04, z, 0.0, p) }
            "boarded" => { let n = ((h - 0.1) / 0.34).floor().max(3.0) as i32; let f = -sill_front(st) - 0.012; for k in 0..n { let q = |s: i32| hash2(k * 5 + i as i32 * 3, s, st as u32 + 57); let y = r.y0 + h * (k as f32 + 0.5) / n as f32; let l = w * 0.5 + 0.06 + q(1) * 0.12; let m = Mat4::from_translation(vec3(r.cx() + (q(2) - 0.5) * 0.08, y, f - 0.004 * (k % 2) as f32)) * Mat4::from_rotation_z((q(3) - 0.5) * 0.13);
                g.xf(m, |g| { g.board(vec3(-l, -0.105, -0.034), vec3(l, 0.105, 0.0), 0.008, 0, 0, fixed(Mat::WoodRough, 226, 196, 152).k(0.82 + q(4) * 0.26)); if g.lod == 0 { for (x, y) in [(-w * 0.5 - 0.03, 0.03), (w * 0.5 + 0.03, -0.03)] { g.board(vec3(x - 0.012, y - 0.012, -0.04), vec3(x + 0.012, y + 0.012, -0.034), 0.0, PZ, 0, DARK) } } }) } }
            _ => {}
        } }
    g.m
}
pub fn shapes(st: St, part: &str, state: &str) -> Vec<Shape> { if state != "boarded" { return vec![] } ops(st, part).iter().map(|o| { let f = -sill_front(st) - 0.03; Shape::boxy(vec3(o.r.cx(), (o.r.y0 + o.r.y1) * 0.5, f), vec3(o.r.w() + 0.1, o.r.y1 - o.r.y0 - 0.06, 0.05)) }).collect() }

pub fn register(reg: &mut MeshRegistry) { for (st, s) in STYLES { for p in PARTS { for state in STATES { if let Some(name) = dress(s, p, state) { reg.add_lods(&name, vec![(mesh(st, 0, p, state), 18.0), (mesh(st, 1, p, state), 40.0), (mesh(st, 2, p, state), 120.0)], shapes(st, p, state)); } } } } }
