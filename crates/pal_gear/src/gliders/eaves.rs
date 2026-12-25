//! EAVES, the slate roof (model: `crate::wear::eaves`), as a glider made of pieces: the roof springs open as one, the gutter swings, loose slates clatter.
use super::common::*;
use super::*;
use crate::wear::eaves as e;
/// The loose slates are one mesh, drawn at seven places.
const FLAP: &str = "gear/glider_eaves_slate";
pub const GLIDER: Glider = Glider { name: "eaves", whole: "gear/glider_eaves", pieces: &["gear/glider_eaves_body", "gear/glider_eaves_gutter", FLAP, FLAP, FLAP, FLAP, FLAP, FLAP, FLAP], build, pose };
/// For the triangle count and the preview: roof, gutter, and the slate seven times in the place of the first one, as the meshes are.
fn build() -> Vec<Asm> { let [(_, body), (_, gutter), (_, flap), _] = e::pieces(); let mut v = vec![body, gutter]; v.extend((0..e::FLAPS).map(|_| Asm(flap.0.clone()))); v }
fn pose(i: usize, f: &Flight) -> Mat4 {
    // the roof trails behind him like a board in the wind, then flips over his head; the axis is the bar, which stays in the hands
    let k = smoothstep(0.42, 0.78, f.open); let over = 1.0 - f.stage(0.46, 0.96); let clatter = 4.0 * k * (1.0 - smoothstep(0.80, 1.0, f.open));
    let roof = Mat4::from_rotation_x(1.05 * over) * gather(Vec3::ZERO, vec3(lerp(0.15, 1.0, k), lerp(0.30, 1.0, k), lerp(0.20, 1.0, k)));
    match i { 0 => roof, 1 => roof * e::gutter(0.16 * f.bank + 0.10 * f.flutter(1.3, 0.0)), _ => roof * e::loose(i - 2, saturate(0.10 * f.speed + 0.25 * clatter * (0.6 + 0.4 * (i as f32 * 2.3).sin()) + 0.22 * f.flutter(4.0 + 0.4 * i as f32, 0.37 * i as f32).max(0.0) + 0.45 * f.brake)) }
}
