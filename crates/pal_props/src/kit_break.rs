//! What a building part turns into when it breaks: a few chunk meshes per style and the layout that fills the panel at the moment of impact.
//! Agreed with VFX: longest axis X, thinnest Z, origin at the centre of the bounds, 20-120 triangles, mass relative to a stud (1).
use super::geo::*;
use super::style::*;
use pal_core::*;

pub const CHUNKS: [&str; 6] = ["chunk_a", "chunk_b", "chunk_c", "chunk_d", "chunk_e", "chunk_f"];
/// One piece of a broken part, local to that part (same frame as the `WorldObject`). `mesh` is a full registry name.
#[derive(Clone, Debug)]
pub struct Chunk { pub mesh: String, pub pos: Vec3, pub rot: Quat, pub mass: f32 }

/// Flat fragment: star-shaped outline in XY, `t` thick, separate finishes for front (-Z), back and broken edge.
fn slab(g: &mut G, o: &[Vec2], t: f32, front: Paint, back: Paint, edge: Paint) {
    let n = o.len(); let c = o.iter().copied().sum::<Vec2>() / n as f32; for i in 0..n { let (a, b) = (o[i], o[(i + 1) % n]); for (s, q) in [(-1.0f32, front), (1.0, back)] { let z = s * t * 0.5; g.poly(&[c.extend(z), a.extend(z), b.extend(z)], Vec3::Z * s, q) } let mut e = (b - a).perp().normalize_or(Vec2::Y); if e.dot(a - c) < 0.0 { e = -e } g.quad([a.extend(-t * 0.5), b.extend(-t * 0.5), b.extend(t * 0.5), a.extend(t * 0.5)], e.extend(0.0), edge) }
}
/// Fragments of the wall skin and the lining stay under 0.85 m, so that none covers the player on screen.
const BIT: f32 = 0.6;
/// Board outline with a torn end on each side.
fn torn(l: f32, h: f32, teeth: usize, seed: i32) -> Vec<Vec2> { let mut o = vec![]; for s in [1.0f32, -1.0] { for i in 0..=teeth { let f = i as f32 / teeth as f32; let d = if i % 2 == 0 { 0.0 } else { 0.5 + math::hash2(i as i32, seed + s as i32, 3) * 0.5 } * l * 0.14; o.push(vec2(s * (l * 0.5 - d), s * (f - 0.5) * h)) } } o }
pub fn chunk(st: St, name: &str) -> MeshData {
    let p = pal(st); let mut g = G::new(0); let masonry = matches!(st, St::Brick | St::Modern); let metal = st == St::Industrial;
    match name {
        // the skin of the wall
        "chunk_a" if masonry => { let o = [vec2(-0.62, -0.3), vec2(-0.2, -0.38), vec2(0.36, -0.3), vec2(0.62, -0.06), vec2(0.44, 0.3), vec2(0.06, 0.24), vec2(-0.36, 0.4), vec2(-0.55, 0.12)].map(|q| q * BIT); slab(&mut g, &o, 0.2, p.ext, p.wall_in, p.raw) }
        "chunk_a" => { let t = if metal { 0.03 } else { 0.05 }; slab(&mut g, &torn(0.85, 0.3, 3, 5), t, p.ext, p.raw, p.raw); if !metal { g.board(vec3(-0.29, -0.035, -t * 0.5), vec3(0.24, 0.0, -t * 0.5 - 0.022), 0.0, PZ, 0, p.ext.k(0.86)) } else { for x in [-0.24, 0.0, 0.24] { g.board(vec3(x - 0.035, -0.135, -t * 0.5), vec3(x + 0.035, 0.135, -t * 0.5 - 0.035), 0.0, PZ, 0, p.ext.mat(Mat::MetalPainted)) } } }
        // the inner lining
        "chunk_b" => { let o = [vec2(-0.5, -0.22), vec2(-0.1, -0.34), vec2(0.4, -0.28), vec2(0.52, 0.08), vec2(0.18, 0.33), vec2(-0.3, 0.3)].map(|q| q * BIT); slab(&mut g, &o, 0.045, p.wall_in, fixed(Mat::Plaster, 214, 204, 186), fixed(Mat::Plaster, 240, 232, 216)); if !masonry { for y in [-0.09f32, 0.05] { g.board(vec3(-0.21, y, 0.0225), vec3(0.2, y + 0.035, 0.045), 0.0, NZ, 0, p.raw) } } }
        // structure: splintered stud, steel angle or a clump of blocks
        "chunk_c" if masonry => { let q = if st == St::Brick { p.raw } else { p.far }; for (x, y, w) in [(-0.13f32, -0.2f32, 0.6f32), (0.1, 0.0, 0.7), (-0.06, 0.2, 0.52)] { g.board(vec3(x - w * 0.5, y - 0.1, -0.11), vec3(x + w * 0.5, y + 0.1, 0.11), 0.0, 0, 0, q.k(0.92 + x.abs())) } }
        "chunk_c" => { let q = if metal { p.beam } else { p.raw }; g.board(vec3(-0.72, -0.055, -0.045), vec3(0.5, 0.055, 0.045), 0.0, 0, 0, q); if metal { g.board(vec3(-0.72, -0.055, -0.045), vec3(0.5, 0.115, -0.03), 0.0, 0, 0, q) } else { for (y, x) in [(-0.055f32, 0.82f32), (-0.018, 0.66), (0.018, 0.78)] { g.board(vec3(0.5, y, -0.045), vec3(x, y + 0.035, 0.03), 0.0, NX, 0, q.k(1.08)) } } }
        // window or door frame corner
        "chunk_d" => { let f = p.frame; g.board(vec3(-0.45, -0.3, -0.035), vec3(0.45, -0.22, 0.035), 0.0, 0, 0, f); g.board(vec3(-0.45, -0.22, -0.035), vec3(-0.37, 0.3, 0.035), 0.0, NY, 0, f); g.board(vec3(0.02, -0.22, -0.02), vec3(0.06, 0.12, 0.02), 0.0, NY, 0, f); g.poly(&[vec3(-0.37, -0.22, 0.0), vec3(0.02, -0.22, 0.0), vec3(0.02, 0.02, 0.0), vec3(-0.2, -0.06, 0.0), vec3(-0.37, 0.16, 0.0)], -Vec3::Z, p.glass) }
        // trim board, coping or lintel half
        "chunk_e" => { let (h, t) = if masonry { (0.24, 0.16) } else { (0.16, 0.045) }; slab(&mut g, &torn(if masonry { 0.95 } else { 1.3 }, h, 3, 11), t, p.trim, p.trim, if masonry { p.trim } else { p.raw }) }
        _ => { let q = if masonry { p.raw } else if metal { p.base } else { p.ext }; let (a, b) = (vec3(0.17, 0.12, 0.09), 0.72f32); let v = |x: f32, y: f32, z: f32| vec3(x, y, z) * a; let top = [v(-b, 1.0, -b), v(0.9, 0.8, -b), v(b, 1.0, b), v(-1.0, 0.7, b)]; let bot = [v(-1.0, -1.0, -1.0), v(1.0, -0.8, -b), v(b, -1.0, 1.0), v(-b, -0.9, 1.0)]; let mut face = |p: [Vec3; 4]| { let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y); let c = (p[0] + p[1] + p[2] + p[3]) * 0.25; let n = if n.dot(c) < 0.0 { -n } else { n }; g.poly(&[p[0], p[1], p[2]], n, q); g.poly(&[p[0], p[2], p[3]], n, q) }; face(top); face(bot); for i in 0..4 { let j = (i + 1) % 4; face([bot[i], bot[j], top[j], top[i]]) }
            for (x, y) in [(-0.11f32, 0.05f32), (0.1, -0.04)] { g.board(vec3(x - 0.05, y - 0.03, -0.11), vec3(x + 0.05, y + 0.03, -0.05), 0.0, PZ, 0, p.stone) } }
    }
    let (a, b) = g.m.bounds(); g.m.at(-(a + b) * 0.5)
}
const MASS: [f32; 6] = [0.8, 0.6, 1.0, 0.7, 0.6, 0.5];
/// Pieces of a destroyed `kit/{style}/{part}` (any finish suffix). Empty for unknown names. At t = 0 they fill the part.
pub fn debris(style: &str, part: &str) -> Vec<Chunk> {
    // shophouse parts fall apart into the pieces of the standard part that comes closest: timber from the cabin, plaster from the modern kit
    if style == "thatch" { return match part.split('.').next().unwrap_or("") { "roof_slope" | "gable_end_l" | "gable_end_r" | "hip_l" | "hip_r" => debris("cabin", "roof_slope"), "roof_ridge" | "ridge_end_l" | "ridge_end_r" => debris("cabin", "roof_ridge"), _ => vec![] } }
    if style == "kilnhouse" { let (b, s) = part.split_once('.').unwrap_or((part, "")); let p = match b { "shell_window" => "wall_window", "shell_door" | "door_glazed" => "wall_door", "shell_wide" => "wall_wide", _ => return vec![] }; return debris("brick", &if s.is_empty() { p.to_string() } else { format!("{p}.{s}") }) }
    if style == "shophouse" { let (s, p) = match part.split('.').next().unwrap_or("") { "shutter_front" | "water_door" => ("modern", "wall_door"), "upper_a" | "upper_b" | "upper_c" => ("modern", "wall_window"), "side_wall" | "side_plain" | "side_shut" | "side_band" | "side_pipe" | "side_barrel" | "side_scar_l" | "side_scar_r" => ("modern", "wall"), "wall_step" => ("modern", "parapet"), "party_l" => ("modern", "gable_l"), "party_r" => ("modern", "gable_r"), "arcade" | "arcade_corner" => ("cabin", "porch"), "drydeck" | "drydeck_long" => ("cabin", "floor"), "gallery_rail" => ("cabin", "parapet"), "roof_slope" | "eave_end_l" | "eave_end_r" => ("cabin", "roof_slope"), "roof_ridge" | "ridge_end_l" | "ridge_end_r" => ("modern", "roof_ridge"), "skirt_roof" | "well_eave" => ("cabin", "balcony"), _ => return vec![] }; return debris(s, p) }
    let Some((st, sn)) = STYLES.iter().find(|s| s.1 == style).copied() else { return vec![] }; let (base, sfx) = part.split_once('.').map_or((part, ""), |(a, b)| (a, b)); let base = if super::closed::PANELS.iter().any(|p| p.0 == base) { "wall" } else { base }; if base.starts_with("chunk") { return vec![] } let heavy = if matches!(st, St::Brick | St::Modern) { 2.4 } else if st == St::Industrial { 1.4 } else { 1.0 };
    let mut o: Vec<Chunk> = vec![]; let mut put = |k: usize, p: Vec3, r: Quat| { let i = o.len() as i32; let j = |s: u32| math::hash2(i, k as i32, s) - 0.5; let mesh = if sfx.is_empty() { format!("kit/{sn}/{}", CHUNKS[k]) } else { format!("kit/{sn}/{}.{sfx}", CHUNKS[k]) }; o.push(Chunk { mesh, pos: p, rot: r * Quat::from_euler(EulerRot::XYZ, j(1) * 0.25, j(2) * 0.25, j(3) * 0.5), mass: MASS[k] * if k == 3 { 1.0 } else { heavy } }) };
    let up = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2); let lie = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    match base {
        "wall" | "wall_window" | "wall_window2" | "wall_door" | "wall_wide" | "wall_bay" | "inner_wall" | "inner_door" => { let inner = base.starts_with("inner"); let open = !matches!(base, "wall" | "inner_wall"); let skin = if inner { 1 } else { 0 };
            for (x, y) in [(-2.05f32, 0.45f32), (-1.45, 0.8), (2.0, 0.5), (1.45, 1.05), (-2.0, 1.95), (2.05, 2.25), (-1.75, 2.9), (1.7, 3.05), (-0.8, 3.45), (0.8, 3.5)] { put(skin, vec3(x, y, -0.06), Quat::IDENTITY) } for x in [-2.1f32, 2.1] { put(2, vec3(x, 2.0, 0.0), up) } for (x, y) in [(-1.9f32, 1.3f32), (1.9, 2.8), (-1.6, 2.4), (1.75, 1.5)] { put(1, vec3(x, y, 0.08), Quat::IDENTITY) } put(4, vec3(0.0, 3.8, -0.1), Quat::IDENTITY);
            if open && !inner { put(3, vec3(-0.5, 1.8, 0.0), Quat::IDENTITY); put(3, vec3(0.5, 2.2, 0.0), Quat::from_rotation_z(3.1)) } else { for (x, y) in [(0.0f32, 0.6f32), (-0.4, 1.5), (0.45, 2.1), (-0.1, 2.8)] { put(skin, vec3(x, y, -0.06), Quat::IDENTITY) } } }
        "wall_half" | "wall_stub" | "wall_low" => { let s = if base == "wall_half" { 1.25 } else if base == "wall_stub" { -1.25 } else { 0.0 }; for (k, x, y) in [(0, -0.6f32, 0.4f32), (0, 0.5, 0.7), (0, -0.4, 1.3), (0, 0.5, 1.8), (0, -0.5, 2.3), (2, 0.8, 1.4), (1, 0.2, 1.1), (1, 0.1, 2.0), (4, 0.0, 2.6)] { put(k, vec3(s + x, y, 0.0), if k == 2 { up } else { Quat::IDENTITY }) } }
        "gable_l" | "gable_r" => { let s = if base == "gable_l" { 1.0 } else { -1.0 }; for (k, x, y) in [(0, 2.0f32, 0.4f32), (0, 1.3, 0.7), (0, 1.8, 1.5), (0, 0.9, 1.3), (0, 0.3, 0.5), (0, -0.7, 0.4), (4, 0.6, 1.4), (2, 2.1, 1.1)] { put(k, vec3(s * x, y, 0.0), if k == 2 { up } else { Quat::IDENTITY }) } }
        "floor" | "floor_stairwell" | "roof_flat" | "foundation" => for (k, x, z) in [(2, -1.6f32, -1.5f32), (2, 1.5, -1.4), (2, -1.4, 1.6), (2, 1.7, 1.5), (4, 0.0, -2.0), (4, 0.2, 2.1), (1, -0.6, -0.4), (1, 0.8, 0.4), (5, 0.0, 0.0), (5, -2.0, 0.2)] { put(k, vec3(x, -0.12, z), lie) },
        "roof_slope" | "dormer" => { let q = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 - 0.4636); for (k, x, z) in [(2, -1.6f32, -1.6f32), (2, 1.6, -1.5), (2, 0.0, 1.4), (4, -1.7, -2.6), (4, 1.6, -2.6), (4, -0.4, 0.2), (1, -1.3, 0.6), (1, 1.4, 0.8), (5, 0.4, -0.8), (5, 2.0, 1.8)] { put(k, vec3(x, (z + 2.5) * 0.5 + 0.12, z), q) } }
        "stairs" | "stairs_ext" => for i in 0..6 { let f = (i as f32 + 0.5) / 6.0; let p = if base == "stairs" { vec3((i % 2) as f32 - 0.5, f * 4.0, 2.5 - f * 5.0) } else { vec3(2.5 - f * 5.0, f * 4.0, -1.2 + (i % 2) as f32 * 0.8 - 0.4) }; put(if i % 3 == 2 { 2 } else { 4 }, p, lie) },
        "corner" | "corner_l" | "corner_re" | "pilaster" => for (k, y) in [(4, 0.6f32), (4, 2.0), (4, 3.4), (5, 1.3)] { put(k, vec3(0.0, y, 0.0), up) },
        "chimney" => for (k, y) in [(if st == St::Industrial { 0 } else { 5 }, 0.3f32), (5, 0.7), (5, 1.1), (4, 1.4), (5, 1.6)] { put(k, vec3(0.0, y, 0.0), Quat::IDENTITY) },
        "porch" | "leanto" => for (k, x, y, z) in [(2, -2.2f32, 1.4f32, -2.2f32), (2, 2.2, 1.4, -2.2), (4, -1.0, 2.9, -1.6), (4, 1.0, 2.9, -1.6), (4, 0.0, 0.1, -1.2), (0, 0.0, 1.0, -1.4)] { put(k, vec3(x, y, z), if k == 2 { up } else { Quat::IDENTITY }) },
        "balcony" | "landing" => for (k, x, y) in [(4, -1.4f32, 0.0f32), (4, 0.0, 0.0), (4, 1.4, 0.0), (2, -1.0, 0.9), (2, 1.0, 0.9), (5, 0.5, -0.3)] { put(k, vec3(x, y, -1.1), Quat::IDENTITY) },
        _ => for (k, x) in [(4, -0.5f32), (4, 0.4), (5, 0.0)] { put(k, vec3(x, match base { "awning" | "awning_small" | "hood" => 2.8, "parapet" => 0.5, "door_panel" | "door_inner" | "door_inner_b" => 1.2, _ => 0.2 }, 0.0), Quat::IDENTITY) },
    }
    o
}
