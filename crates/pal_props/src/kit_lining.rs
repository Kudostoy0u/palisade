//! Room finishes: thin linings between the panelling and the picture rail, one per wall face, plus the free rectangles where things can hang.
//! A lining has the position and yaw of the panel it covers; on the far face of an `inner_wall` or `inner_door` turn it by PI.
use super::geo::*;
use super::style::*;
use super::wall::{self, casing_gap, tb, Op, DOOR, K, T, TI, WIDE};
use pal_core::*;
use std::f32::consts::PI;

/// Bedroom, study, living room, kitchen or shop, hall and stairs, workshop or store.
pub const ROOMS: [&str; 6] = ["bed", "study", "living", "kitchen", "hall", "store"];
/// Styles with plastered rooms. Barn, industrial and cabin rooms show their own boards or sheet metal and take no lining.
pub const LINED: [&str; 3] = ["suburb", "brick", "modern"];
/// Panels a lining exists for.
pub const LINED_PARTS: [&str; 9] = ["wall", "wall_window", "wall_window2", "wall_door", "wall_wide", "wall_half", "wall_bay", "inner_wall", "inner_door"];
/// Lower edge of the picture rail; the frieze starts above it.
pub const RAIL: f32 = 2.40;
/// The lining stands this far in front of the bare wall.
const OFF: f32 = 0.006;

/// Colours for `WorldObject.tint` of a lining. Rooms of one house should not share an entry.
pub fn tints(room: &str) -> &'static [[u8; 4]] {
    match room {
        "bed" => &[[210, 217, 182, 255], [232, 202, 192, 255], [198, 212, 226, 255]],
        "study" => &[[150, 184, 158, 255], [168, 196, 150, 255]], "living" => &[[232, 204, 150, 255], [236, 190, 172, 255]],
        "kitchen" => &[[250, 240, 214, 255], [238, 236, 220, 255]],
        "hall" => &[[176, 200, 206, 255], [214, 196, 166, 255], [196, 206, 180, 255]],
        _ => &[[250, 244, 230, 255], [226, 206, 178, 255]],
    }
}
/// Tint of a room's lining for one house: chosen from the building's seed, so a street does not repeat itself.
pub fn tint_for(room: &str, seed: u32) -> [u8; 4] { let t = tints(room); let i = match room { "bed" => seed as usize % t.len(), "living" => usize::from((seed / 3) % 3 == 2), /* ochre in two houses of three */ _ => (seed / 3) as usize % t.len() }; t[i] }
/// Mesh name of a lining, or None where the style shows its own wall or the part has no room side.
pub fn lining(style: &str, part: &str, room: &str) -> Option<String> { let p = super::base_part(part); (LINED.contains(&style) && LINED_PARTS.contains(&p) && ROOMS.contains(&room)).then(|| format!("kit/{style}/lining_{room}_{p}")) }

fn ops(st: St, part: &str) -> Option<Vec<Op>> { Some(match part { "wall" | "wall_half" | "inner_wall" => vec![], "wall_window" => wall::window(st), "wall_window2" => wall::window2(st), "wall_door" | "inner_door" => vec![DOOR], "wall_wide" => vec![WIDE], "wall_bay" => vec![Op { r: super::extra::BAY, k: K::Win, mx: 0, my: 0, shut: 0 }], _ => return None }) }
/// Top of the chair rail (or skirting), where the upper wall starts.
fn foot(st: St) -> f32 { match st { St::Suburb => 0.95, St::Brick => 1.1, St::Modern => 0.06, _ => 0.0 } }

pub fn mesh(st: St, lod: u8, part: &str, room: &str) -> Option<MeshData> {
    let ops = ops(st, part)?; let inner = part.starts_with("inner"); let (x0, x1) = if part == "wall_half" { (0.0, 2.5) } else { (-2.5, 2.5) }; let t = if inner { TI } else { T } + OFF; let (y0, y1) = (foot(st), RAIL + 0.03); let p = pal(st); let gap = casing_gap(st);
    let holes: Vec<Rect> = ops.iter().map(|o| o.r).collect(); let mut g = G::new(lod); let fit = vec2(5.0, 4.0); let line = y0.max(0.95) + 0.42;
    let field = |g: &mut G, a: f32, b: f32, q: Paint| g.sheet(&Sheet { side: 1.0, off: t, along_y: true, segs: &flat(a, b, q), c0: x0, c1: x1, holes: &holes, cw: -1.0, clip: None, fit });
    match room {
        // striped paper: two tones, 8.3 cm wide, meeting the next panel in rhythm
        "bed" if lod == 0 => { let n = ((x1 - x0) * 12.0).round() as i32; let d = 1.0 / 12.0; let segs: Vec<Seg> = (0..n).map(|i| { let x = x0 + i as f32 * d; seg(x, 0.0, x + d, 0.0, prim(Mat::Flat, 255, 253, 248).k(if i % 2 == 0 { 1.0 } else { 0.925 })) }).collect(); g.sheet(&Sheet { side: 1.0, off: t, along_y: false, segs: &segs, c0: y0, c1: y1, holes: &holes, cw: -1.0, clip: None, fit }) }
        "bed" => field(&mut g, y0, y1, prim(Mat::Flat, 248, 246, 241)),
        "study" | "living" => field(&mut g, y0, y1, prim(Mat::Wallpaper, 255, 252, 246)),
        "kitchen" => { // three rows of small glazed tiles; above them one calm colour up to the ceiling moulding, crossed only by the picture rail in the trim colour
            let k = 5.0 / 36.0; let b = y0.max(0.95) + 0.05; let c = b + 3.0 * k; let wall = prim(Mat::Flat, 255, 251, 242); let tile = fixed(Mat::Flat, 226, 238, 230); if y0 < 0.9 { field(&mut g, y0, b, wall) } field(&mut g, c, 3.66, wall);
            if lod > 0 { field(&mut g, b - 0.05, c, tile.k(0.97)) } else {
                field(&mut g, b - 0.05, c, fixed(Mat::Flat, 186, 196, 190)); let n = ((x1 - x0) / k).round() as i32; let j = 0.004; // grout, then the tiles
                for i in 0..n { for r in 0..3 { let (a, e) = (x0 + i as f32 * k + j, x0 + (i + 1) as f32 * k - j); let (y, z) = (b + r as f32 * k + j, b + (r + 1) as f32 * k - j); let mut cut = vec![(a, e)]; for h in &holes { if h.y0 < z && h.y1 > y { cut = cut.into_iter().flat_map(|(a, e)| [(a, e.min(h.x0 - 0.02)), (a.max(h.x1 + 0.02), e)]).filter(|q| q.1 - q.0 > 0.01).collect() } }
                    let s = 0.93 + 0.08 * math::hash2(i + (x0 * 10.0) as i32, r, 61) - if math::hash2(i, r, 62) > 0.93 { 0.07 } else { 0.0 }; for (a, e) in cut { let zf = t + 0.005; g.quad([vec3(a, y, zf), vec3(e, y, zf), vec3(e, z, zf), vec3(a, z, zf)], Vec3::Z, tile.k(s)) } } }
                wall::band(&mut g, 1.0, x0, x1, c - 0.008, c + 0.03, t, 0.014, 0.005, &ops, gap, p.trim_in) } }
        "hall" => { field(&mut g, y0, line, prim(Mat::Flat, 206, 204, 200)); field(&mut g, line, y1, fixed(Mat::Plaster, 222, 196, 150)); /* floor, dado, wall, frieze, trim: each a step lighter */ if lod == 0 { wall::band(&mut g, 1.0, x0, x1, line - 0.022, line + 0.022, t, 0.008, 0.0, &ops, gap, INK) } }
        "store" => { field(&mut g, y0, y1, prim(Mat::WoodPainted, 255, 250, 240)); if lod == 0 { let n = ((x1 - x0) / 1.25).round() as i32; for i in 0..n { let x = x0 + (i as f32 + 0.5) * 1.25; if ops.iter().all(|o| x + 0.05 < o.r.x0 - gap || x - 0.05 > o.r.x1 + gap) { tb(&mut g, 1.0, rect(x - 0.035, x + 0.035, y0 + 0.055, RAIL - 0.004), t, 0.014, 0.005, NY | PY, p.trim_in) } } } }
        _ => return None,
    }
    // frieze: the ceiling's white with a tenth of the room's own colour, so it is neither the same in every room nor cold
    if room != "kitchen" && matches!(st, St::Suburb | St::Brick) { let c = tints(room)[0]; let k = |i: usize, w: f32| (w * (0.9 + 0.1 * c[i] as f32 / 255.0)) as u8; field(&mut g, RAIL + 0.065, 3.66, fixed(Mat::Plaster, k(0, 255.0), k(1, 248.0), k(2, 232.0))) }
    let mut m = g.m; // contact shade like the bare wall: under the rail, at the ends and above the chair rail
    for v in &mut m.verts { if room == "kitchen" { break } let (x, y) = (v.pos[0], v.pos[1]); if y < y0 + 0.01 || (y > y1 - 0.01 && y < y1 + 0.02) || (inner || part != "wall_half") && x.abs() > 2.49 { v.col[3] = v.col[3].min(226) } }
    Some(m)
}

/// A free rectangle on the room side of a panel, in the panel's own frame. `pos` is its centre on the finished face; an object with its back at z = 0 that
/// sticks out toward -Z goes there with `yaw` added to the panel's yaw. Anything up to `w` x `h` fits and may slide inside.
#[derive(Clone, Copy, Debug)]
pub struct Hang { pub pos: Vec3, pub yaw: f32, pub w: f32, pub h: f32 }
/// Where things can hang on a panel: between floor trim and picture rail, 6 cm clear of frames and posts, 20 cm clear of the panel ends. Inner parts list both faces.
pub fn hangs(style: &str, part: &str) -> Vec<Hang> {
    let Some((st, _)) = STYLES.iter().find(|s| s.1 == style) else { return vec![] }; let st = *st; let part = super::base_part(part); let Some(ops) = ops(st, part) else { return vec![] }; let inner = part.starts_with("inner"); let gap = casing_gap(st) + 0.06;
    let (a, b) = if part == "wall_half" { (0.2, 2.3) } else { (-2.3, 2.3) }; let (y0, y1) = match st { St::Suburb => (1.05, 2.36), St::Brick => (1.2, 2.36), St::Modern => (0.15, 2.36), St::Barn => (1.2, 2.56), St::Industrial => (1.61, 2.6), St::Cabin => (0.24, 2.36) };
    let mut cut: Vec<(f32, f32)> = ops.iter().map(|o| { let g = if o.k == K::Wide { gap.max(0.21) } else { gap }; /* roller door tracks */ (o.r.x0 - g, o.r.x1 + g) }).collect(); if st == St::Barn { for x in [-1.25f32, 1.25] { cut.push((x - 0.14, x + 0.14)) } } cut.sort_by(|p, q| p.0.total_cmp(&q.0)); cut.push((b, b));
    let mut out = vec![]; let mut at = a; let z = if inner { TI } else { T } + if LINED.contains(&style) { OFF } else { 0.0 };
    for (l, r) in cut { if l - at > 0.25 { let (x, w, h) = ((at + l) * 0.5, l - at, y1 - y0); let y = (y0 + y1) * 0.5; out.push(Hang { pos: vec3(x, y, z), yaw: PI, w, h }); if inner { out.push(Hang { pos: vec3(x, y, -z), yaw: 0.0, w, h }) } } at = at.max(r) }
    out
}
