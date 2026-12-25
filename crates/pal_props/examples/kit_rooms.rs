//! Look at the furniture of the rooms (`kit::room`) on the build box. `kit_rooms [NAME..]` = contact sheets from eye height with a 1.82 m figure; `kit_rooms turn NAME..` = four sides.
//! PNGs land in shots/pal_props/rooms_*.png.
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use pal_preview::*;
use pal_props::clutter::{build, Prop};
use pal_props::kit::room::all;
const DYE: [u32; 3] = [206, 122, 92];
fn mesh(p: &Prop) -> MeshData { build(p).0.remove(0).0.map(|v| if v.flags & 1 != 0 { for i in 0..3 { v.col[i] = (v.col[i] as u32 * DYE[i] / 255) as u8 } }) }
/// Seen from the front (-Z), as somebody in the room would.
fn view(p: &Prop, yaw: f32, pitch: f32, size: (u32, u32)) -> Image {
    let m = mesh(p); let hung = p.name.starts_with("hang_"); let (a, b) = m.bounds(); let c = (a + b) * 0.5; let r = ((b - a).length() * 0.5).max(0.35); let mut v = vec![m];
    if hung { v.push(bbox(vec3(r * 2.6, r * 2.0, 0.1), 0.0, 1).at(vec3(0.0, 0.0, 0.051)).paint(Mat::Plaster, [214, 204, 178])) }
    let turn = std::f32::consts::PI; let v: Vec<_> = v.into_iter().map(|m| m.ry(turn)).collect(); let t = Quat::from_rotation_y(turn) * c; let d = vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()); render(&v, &Shot { eye: t + d * r * 3.4, target: t, fov_deg: 34.0, size, ground: !hung, transparent: false })
}
fn sheet(ims: &[Image], cols: u32, f: &str) { let (w, h) = (ims[0].w, ims[0].h); let mut o = Image::new(cols * w, (ims.len() as u32).div_ceil(cols) * h); for (i, im) in ims.iter().enumerate() { o.blit(im, i as u32 % cols * w, i as u32 / cols * h) } o.save_png(f).expect("shots folder is writable"); println!("{f}") }
/// The doors inside: both leaves of all six styles, handle side toward the viewer.
fn doors(dir: &str) { let ims: Vec<Image> = pal_props::kit::style::STYLES.iter().flat_map(|(st, _)| [false, true].map(|b| (*st, b))).map(|(st, b)| { let m = pal_props::kit::misc::door_inner(st, b, 0); let t = vec3(0.63, 1.23, 0.0); render(&[m], &Shot { eye: t + vec3(-1.6, 0.5, -4.2), target: t, fov_deg: 36.0, size: (360, 460), ground: true, transparent: true }) }).collect(); sheet(&ims, 6, &format!("{dir}/rooms_doors.png")) }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let turn = a.first().is_some_and(|x| x == "turn"); let names = &a[turn as usize..]; let dir = "shots/pal_props"; std::fs::create_dir_all(dir).ok();
    if a.first().is_some_and(|x| x == "doors") { return doors(dir) } if a.is_empty() { doors(dir) }
    let v: Vec<&Prop> = all().filter(|p| names.is_empty() || names.iter().any(|n| n == p.name)).collect();
    if turn { for p in v { sheet(&[(0.5, 0.25), (-0.6, 0.2), (2.6, 0.3), (-0.3, 1.0)].map(|(y, q)| view(p, y, q, (700, 540))), 2, &format!("{dir}/rooms_{}.png", p.name)) } return }
    for (i, c) in v.chunks(20).enumerate() { let ims: Vec<Image> = c.iter().map(|p| view(p, 0.55, 0.3, (400, 320))).collect(); sheet(&ims, 5, &format!("{dir}/rooms_sheet{i}.png")); println!("  {}", c.iter().map(|p| p.name).collect::<Vec<_>>().join(" ")) }
}
