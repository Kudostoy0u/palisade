//! Why a trampoline stands where it stands: what the people left beside it who jumped last. Skis and poles stuck in the snow, or shoes on a crate, and a string of pennants behind them either way.
//! Everything stands on its long side (+Z), inside the 2.1 m that `Sites` keeps clear, and reaches into the ground because the ground may slope a little.
use crate::models::*;
use pal_core::{mesh::*, *};
use std::f32::consts::{PI, TAU};

/// Off: the trampolines stand alone again.
pub const COMPANY: bool = true;
/// The crate with the shoes: middle and size, metres. The skis are too thin to be in anybody's way.
pub(crate) const CRATE: (Vec3, Vec3) = (vec3(0.35, 0.05, 1.62), vec3(0.95, 0.34, 0.38));
const CORAL: [u8; 3] = [0xEE, 0x63, 0x45]; const CREAM: [u8; 3] = [0xE9, 0xDD, 0xC3]; const INK: [u8; 3] = [0x26, 0x34, 0x5A]; const TEAL: [u8; 3] = [0x1F, 0x9A, 0x94]; const MUSTARD: [u8; 3] = [0xE8, 0xA9, 0x3C]; const WOOD: [u8; 3] = [0xC9, 0xA2, 0x6B];

pub fn register(reg: &mut MeshRegistry) {
    for (k, m) in [(WITH_SKIS, skis as fn(usize) -> MeshData), (WITH_SHOES, shoes)] { reg.add_lods(NAMES[k], vec![(m(0).bake_ao(48, 0.4, true), 18.0), (m(1), 50.0), (m(2), 160.0)], vec![]); }
}
/// Does snow lie here? The second layer of the ground's second map is snow.
pub(crate) fn cold(w: &WorldData, p: Vec3) -> bool {
    let t = &w.terrain; let q = ((vec2(p.x, p.z) - t.hf.origin) / t.hf.spacing).round().clamp(Vec2::ZERO, Vec2::splat(t.hf.n as f32 - 1.0)); t.splat_b.get(q.y as usize * t.hf.n + q.x as usize).is_some_and(|s| s[1] > 110)
}
/// Two canes with a sagging string of pennants between them.
fn pennants(m: &mut MeshData, far: usize) {
    let (a, b) = (vec3(-1.15, 1.62, 1.72), vec3(1.2, 1.55, 1.66)); let n = [7, 5, 4][far];
    for (p, lean) in [(a, 0.05f32), (b, -0.04)] { m.append(&tube(&[vec3(p.x + lean, -0.16, p.z), p + Vec3::Y * 0.06], &[0.02], n).paint(Mat::WoodPainted, WOOD)); }
    let at = |t: f32| a.lerp(b, t) - Vec3::Y * 0.22 * (4.0 * t * (1.0 - t)); let line: Vec<Vec3> = (0..=8).map(|i| at(i as f32 / 8.0)).collect(); m.append(&tube(&line, &[0.008], 3).paint(Mat::Fabric, CREAM));
    for i in 0..9 { let p = at((i as f32 + 0.5) / 9.0); let c = [CORAL, CREAM, TEAL][i % 3]; let kick = 0.05 * (i as f32 * 2.1).sin(); // a flat three-sided cone: both sides of the cloth
        m.append(&cylinder(0.002, 0.085, 0.2, 3, 0.0).paint(Mat::Fabric, c).map(|v| { let mut q = v.p(); q.z = q.z * 0.12 + kick * (0.2 - q.y) * 5.0; v.pos = q.to_array() }).at(p - Vec3::Y * 0.2)); }
}
fn skis(far: usize) -> MeshData {
    let mut m = MeshData::new(); pennants(&mut m, far); let bevel = if far == 0 { 0.006 } else { 0.0 };
    for (x, c, lean, turn) in [(-0.62f32, CORAL, 0.09f32, 0.25f32), (0.55, TEAL, -0.07, -0.2)] { for s in [-1.0f32, 1.0] {
        // tail in the snow, the tip bent forward
        let ski = bbox(vec3(0.085, 1.5, 0.022), bevel, 1).at(vec3(0.0, 0.56, 0.0)).with(bbox(vec3(0.085, 0.2, 0.02), bevel, 1).at(Vec3::Y * 0.09).rx(-0.5).at(vec3(0.0, 1.29, 0.0))).paint(Mat::Plastic, c);
        let bind = bbox(vec3(0.075, 0.2, 0.06), bevel, 1).at(vec3(0.0, 0.52, -0.035)).paint(Mat::Rubber, INK);
        m.append(&ski.with(bind).rz(s * 0.05 + lean).ry(turn).at(vec3(x + s * 0.075, 0.0, 1.62 + s * 0.02)));
        let pole = tube(&[vec3(0.0, -0.14, 0.0), vec3(0.0, 1.12, 0.0)], &[0.011], [7, 5, 3][far]).paint(Mat::MetalBare, [196, 198, 206]).with(tube(&[vec3(0.0, 1.0, 0.0), vec3(0.0, 1.15, 0.0)], &[0.02], [7, 5, 3][far]).paint(Mat::Rubber, INK)).with(cylinder(0.05, 0.05, 0.012, [12, 8, 5][far], 0.0).paint(Mat::Plastic, MUSTARD).at(Vec3::Y * 0.05));
        m.append(&pole.rz(-s * 0.13).at(vec3(x + 0.27 + s * 0.05, 0.0, 1.68)));
    } } m
}
/// One trainer, toe to -Z, sole on y = 0.
fn shoe(c: [u8; 3], far: usize) -> MeshData {
    let b = if far == 0 { 0.022 } else { 0.0 }; let n = 1;
    bbox(vec3(0.105, 0.03, 0.29), if far == 0 { 0.012 } else { 0.0 }, n).at(Vec3::Y * 0.015).paint(Mat::Rubber, CREAM).with(bbox(vec3(0.095, 0.06, 0.27), b, n).at(vec3(0.0, 0.055, 0.0)).paint(Mat::Fabric, c)).with(bbox(vec3(0.088, 0.085, 0.13), b, n).at(vec3(0.0, 0.1, 0.065)).paint(Mat::Fabric, c)).with(bbox(vec3(0.06, 0.012, 0.09), 0.0, 1).at(vec3(0.0, 0.142, 0.07)).paint(Mat::Fabric, INK))
}
fn shoes(far: usize) -> MeshData {
    let mut m = MeshData::new(); pennants(&mut m, far); let (c, d) = CRATE; let top = c.y + d.y * 0.5; let bevel = if far == 0 { 0.008 } else { 0.0 };
    // an upturned crate: three boards on top, two along each side
    for i in 0..3 { m.append(&bbox(vec3(d.x, 0.022, d.z / 3.0 - 0.012), bevel, 1).at(vec3(c.x, top - 0.011, c.z + (i as f32 - 1.0) * d.z / 3.0)).paint(Mat::WoodPainted, WOOD)); }
    for s in [-1.0f32, 1.0] { for y in [top - 0.085, top - 0.215] { m.append(&bbox(vec3(d.x - 0.02, 0.11, 0.02), bevel, 1).at(vec3(c.x, y, c.z + s * (d.z * 0.5 - 0.012))).paint(Mat::WoodPainted, WOOD)); m.append(&bbox(vec3(0.02, 0.11, d.z - 0.04), bevel, 1).at(vec3(c.x + s * (d.x * 0.5 - 0.012), y, c.z)).paint(Mat::WoodPainted, WOOD)); } }
    if far == 2 { return m }
    for (i, (x, c2)) in [(-0.3f32, CORAL), (0.02, TEAL), (0.33, MUSTARD)].into_iter().enumerate() { for s in [-1.0f32, 1.0] { let tipped = i == 2 && s > 0.0; let one = shoe(c2, far).ry(0.12 * s + 0.1 * i as f32); m.append(&if tipped { one.rz(PI * 0.5).ry(TAU * 0.1).at(vec3(c.x + x + 0.06, top + 0.052, c.z)) } else { one.at(vec3(c.x + x + s * 0.062, top, c.z)) }); } } m
}
