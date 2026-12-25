//! Tall landmarks you can climb: lighthouse, clock tower, water tower, harbour crane, radio mast. Plus shared stair/rail/arc helpers.
use super::util::*;
use super::{px, Prop};
use pal_core::math::lerp;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

pub static PROPS: &[Prop] = &[px("lighthouse", lighthouse, 15.0, 1.3, true, true), px("clock_tower", clock_tower, 12.0, 2.4, true, true), px("water_tower", water_tower, 9.0, 1.3, true, true), px("crane", crane, 18.0, 2.2, true, true), px("radio_mast", radio_mast, 17.5, 1.6, true, true)];

pub const STONE: S = s(Mat::StoneBlock, 0xF6E9D2);
pub const TRIM: S = s(Mat::Concrete, 0xE1D2B4);
pub const BRONZE: S = s(Mat::MetalBare, 0x8A683C);
pub const SLATE: S = s(Mat::Shingle, 0x625F80);
const WALL: S = s(Mat::BrickPainted, 0xF4EBD3);
const ROSE: S = s(Mat::Brick, 0xFFF0E4);
const TREAD: S = s(Mat::WoodRough, 0xB58657);
/// Frame whose +X points radially outward at angle a (from +X toward +Z), +Z tangential.
pub fn pol(a: f32) -> Mat4 { ry(-a) }
pub fn at_ang(a: f32, r: f32, y: f32) -> Vec3 { vec3(a.cos() * r, y, a.sin() * r) }
/// Curved slab swept about Y; `sec(a)` gives (inner r, outer r, bottom y, top y).
pub fn arc(a0: f32, a1: f32, n: usize, sec: impl Fn(f32) -> [f32; 4]) -> MeshData {
    let a = lin(a0, a1, n); let u = [0.0, 1.0]; let pt = |a: f32, r: f32, y: f32| { let q = sec(a); at_ang(a, lerp(q[0], q[1], r), lerp(q[2], q[3], y)) };
    let mut m = grid(&a, &u, 40.0, |a, r| pt(a, r, 1.0)); m.append(&grid(&u, &a, 40.0, |r, a| pt(a, r, 0.0))); m.append(&grid(&u, &a, 40.0, |y, a| pt(a, 1.0, y))); m.append(&grid(&a, &u, 40.0, |a, y| pt(a, 0.0, y)));
    if (a1 - a0).abs() < TAU - 1e-3 { m.append(&grid(&u, &u, 40.0, |y, r| pt(a0, r, y))); m.append(&grid(&u, &u, 40.0, |r, y| pt(a1, r, y))); } m
}
/// Beam with a matching collider.
pub fn sbeam(k: &mut K, a: Vec3, b: Vec3, w: f32, h: f32, bev: f32, p: S) { k.beam(a, b, w, h, bev, p); cbeam(k, a, b, w, h) }
pub fn cbeam(k: &mut K, a: Vec3, b: Vec3, w: f32, h: f32) { let z = (b - a).normalize_or(Vec3::Z); let x = if z.y.abs() > 0.999 { Vec3::X } else { Vec3::Y.cross(z).normalize() }; k.sbr((a + b) * 0.5, vec3(w, h, a.distance(b)), Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))) }
/// Guard rail: posts, top and middle bar. Colliders are just the bars, so shots pass between them but players do not.
pub fn rail(k: &mut K, pts: &[Vec3], h: f32, step: f32, post: S, bar: S) {
    let up = Vec3::Y; for w in pts.windows(2) { let l = w[0].distance(w[1]); let n = (l / step).round().max(1.0) as usize; if k.lod < 2 { for i in 0..n { let q = w[0].lerp(w[1], i as f32 / n as f32); k.b(q + up * h * 0.5, vec3(0.055, h, 0.055), 0.0, post) } k.beam(w[0] + up * h * 0.52, w[1] + up * h * 0.52, 0.04, 0.04, 0.0, post) }
        k.beam(w[0] + up * h, w[1] + up * h, 0.085, 0.065, 0.0, bar); cbeam(k, w[0] + up * h, w[1] + up * h, 0.08, 0.08); cbeam(k, w[0] + up * h * 0.5, w[1] + up * h * 0.5, 0.05, 0.05) }
    if k.lod < 2 { let q = pts[pts.len() - 1]; k.b(q + up * h * 0.5, vec3(0.055, h, 0.055), 0.0, post) }
}
/// Straight open stair: treads, stringers, walkable ramp collider, optional rails (left/right of travel).
pub fn flight(k: &mut K, a: Vec3, b: Vec3, w: f32, rails: (bool, bool), tr: S, st: S) {
    let d = b - a; let f = vec3(d.x, 0.0, d.z).normalize(); let sd = f.cross(Vec3::Y); let n = (d.y / 0.3).round().max(2.0) as usize; let yaw = Quat::from_rotation_arc(Vec3::Z, f);
    if k.lod < 2 { for i in 0..n { let q = a + d * ((i as f32 + 0.5) / n as f32); k.br(vec3(q.x, a.y + d.y * (i as f32 + 0.75) / n as f32 - 0.03, q.z), vec3(w - 0.1, 0.07, (d.x.hypot(d.z) / n as f32) * 1.12), 0.0, yaw, tr) } } else { k.beam(a - Vec3::Y * 0.1, b - Vec3::Y * 0.1, w, 0.1, 0.0, tr) }
    for q in [-1.0, 1.0] { let o = sd * (w * 0.5 * q) - Vec3::Y * 0.12; k.beam(a + o, b + o, 0.08, 0.26, 0.0, st) }
    k.sramp(a, b, w, 0.22); if rails.0 { let o = sd * -w * 0.5; rail(k, &[a + o, b + o], 1.0, 1.3, st, AMBER) } if rails.1 { let o = sd * w * 0.5; rail(k, &[a + o, b + o], 1.0, 1.3, st, AMBER) }
}
/// Slab with collider, top at c.y.
pub fn deck(k: &mut K, c: Vec3, sz: Vec2, th: f32, p: S) { let (q, z) = (c - Vec3::Y * th * 0.5, vec3(sz.x, th, sz.y)); k.b(q, z, 0.03, p); k.sb(q, z) }
/// Wrap a flat +Z-facing mesh around a cylinder of radius r (front = -Z after wrapping).
pub fn wrap(m: MeshData, r: f32) -> MeshData { m.map(|v| { let p = v.p(); let a = p.x / r; let q = Quat::from_rotation_y(a); v.pos = (q * vec3(0.0, p.y, r + p.z)).into(); let n = q * v.n(); v.set_n(n) }).ry(PI) }
/// Coral lot plate with cream number, facing -Z.
pub fn plate(k: &mut K, c: Vec3, txt: &str) { k.board(c, 0.46, 0.3, 0.03, CORAL, Some(CREAM)); if k.hi() { k.text(c - Vec3::Z * 0.016, txt, 0.13, 0.008, CREAM) } }
/// Small framed window facing -Z: stone surround, sill, recessed dark glass, glazing bar.
fn window(k: &mut K, c: Vec3, w: f32, h: f32, glow: bool) {
    k.b(c, vec3(w, h, 0.1), 0.0, DARK); k.b(c - Vec3::Z * 0.06, vec3(w - 0.06, h - 0.06, 0.03), 0.0, if glow { s(Mat::Emissive, 0xE8A85C).glow(26) } else { GLASS_D });
    for q in [-1.0, 1.0] { k.b(c + vec3(q * (w * 0.5 + 0.08), 0.0, -0.06), vec3(0.18, h + 0.1, 0.24), 0.025, TRIM) } k.b(c + vec3(0.0, h * 0.5 + 0.11, -0.08), vec3(w + 0.46, 0.22, 0.3), 0.03, TRIM); k.b(c + vec3(0.0, -h * 0.5 - 0.07, -0.12), vec3(w + 0.5, 0.14, 0.38), 0.03, TRIM);
    if k.hi() { k.b(c - Vec3::Z * 0.09, vec3(0.05, h, 0.05), 0.0, INK); k.b(c - Vec3::Z * 0.09, vec3(w, 0.05, 0.05), 0.0, INK) }
}

fn lighthouse(k: &mut K) {
    const H: f32 = 20.0; const A0: f32 = -PI / 3.0; const SPAN: f32 = 3.0 * PI; let tr = |y: f32| lerp(3.25, 2.3, ((y - 1.4) / 17.8).clamp(0.0, 1.0)); let sy = |a: f32| (a - A0) / SPAN * H;
    // plinth and painted shaft, ranging bands 3:1:1
    k.lathe(Vec3::ZERO, &[(3.75, -0.5), (3.75, 0.35), (3.6, 0.45), (3.45, 1.3), (3.25, 1.45)], 24, STONE);
    for (y0, y1, p) in [(1.4, 11.2, WALL), (11.2, 14.2, CORAL.mat(Mat::BrickPainted)), (14.2, 15.2, WALL), (15.2, 16.2, INK.mat(Mat::BrickPainted)), (16.2, 19.25, WALL)] { k.lathe(Vec3::ZERO, &[(tr(y0), y0), (tr((y0 + y1) * 0.5), (y0 + y1) * 0.5), (tr(y1), y1)], 24, p) }
    for (y, r) in [(1.5, 0.09), (11.2, 0.07), (16.2, 0.07)] { k.ring(vec3(0.0, y, 0.0), tr(y) + 0.02, r, 24, TRIM) }
    for i in 0..5 { let y = 1.4 + i as f32 * 3.7; k.sc(vec3(0.0, if i == 0 { -0.5 } else { y }, 0.0), if i == 0 { 3.45 } else { tr(y + 1.2) }, if i == 0 { 5.7 } else { 3.75 }) }
    // spiral stair: one and a half turns from the door side to the gallery
    let rin = |y: f32| tr(y) + if y < 1.5 { 0.22 } else { 0.06 }; let w = 1.35; let n = 36;
    let sweep = if k.hi() { n } else { n / 2 }; let soff = arc(A0, A0 + SPAN, sweep, |a| { let y = sy(a); let r = rin(y); [r - 0.03, r + w, y - 0.3, y - 0.1] }); k.put(soff, if k.lod == 2 { TREAD.k(0.7) } else { INK });
    let kerb = arc(A0, A0 + SPAN, sweep, |a| { let y = sy(a); let r = rin(y) + w; [r - 0.02, r + 0.07, y - 0.36, y + 0.12] }); k.put(kerb, CREAM);
    for i in 0..n { let (a, b) = (A0 + SPAN * i as f32 / n as f32, A0 + SPAN * (i + 1) as f32 / n as f32); let (ya, yb) = (sy(a), sy(b)); let rm = |y: f32| rin(y) + w * 0.5; let (p, q) = (at_ang(a, rm(ya), ya), at_ang(b, rm(yb), yb)); let e = (q - p) * 0.12; k.sramp(p - e, q + e, w, 0.25);
        if k.lod < 2 { for j in 0..2 { let f = a + (b - a) * (j as f32 + 0.5) / 2.0; let y = sy(f) + 0.05; let r = rin(y); k.at(pol(f), |k| k.b(vec3(r + w * 0.5, y, 0.0), vec3(w - 0.02, 0.11, (r + w) * (b - a) * 0.47), 0.0, TREAD)) } }
        let ro = |y: f32| rin(y) + w + 0.02; let (p, q) = (at_ang(a, ro(ya), ya), at_ang(b, ro(yb), yb)); let u = Vec3::Y; if k.lod < 2 { k.b(p + u * 0.55, vec3(0.06, 1.1, 0.06), 0.0, INK); k.beam(p + u * 0.55, q + u * 0.55, 0.035, 0.035, 0.0, INK) } k.beam(p + u * 1.05, q + u * 1.05, 0.09, 0.07, 0.0, AMBER); cbeam(k, p + u * 1.05, q + u * 1.05, 0.08, 0.08); cbeam(k, p + u * 0.5, q + u * 0.5, 0.05, 0.05);
        if i % 3 == 1 && ya > 1.6 { k.at(pol(a), |k| k.beam(vec3(tr(ya) - 0.1, ya - 1.35, 0.0), vec3(rin(ya) + w - 0.1, ya - 0.28, 0.0), 0.14, 0.16, 0.02, INK)) } }
    // first-step plinth
    k.at(pol(A0 - 0.16), |k| { k.b(vec3(4.12, 0.02, 0.0), vec3(1.5, 0.24, 0.9), 0.04, STONE) });
    // porch and door facing -Z
    k.b(vec3(0.0, 1.35, -3.45), vec3(2.3, 3.0, 1.1), 0.05, STONE); k.sb(vec3(0.0, 1.45, -3.5), vec3(2.3, 2.9, 1.15)); k.ex(&[vec2(-1.4, 2.8), vec2(1.4, 2.8), vec2(1.4, 3.0), vec2(0.0, 3.75), vec2(-1.4, 3.0)], 1.35, 0.05, t(0.0, 0.0, -3.45), TRIM); k.sb(vec3(0.0, 3.1, -3.45), vec3(2.4, 0.6, 1.2));
    k.b(vec3(0.0, 1.2, -4.0), vec3(1.3, 2.4, 0.08), 0.0, INK); for i in 0..4 { k.b(vec3(-0.44 + i as f32 * 0.293, 1.15, -4.05), vec3(0.27, 2.2, 0.06), 0.012, CORAL.mat(Mat::WoodPainted)) } for y in [0.45, 1.85] { k.b(vec3(0.0, y, -4.09), vec3(1.16, 0.1, 0.03), 0.008, INK) } k.ball(vec3(0.42, 1.15, -4.12), 0.05, 8, AMBER); k.b(vec3(0.0, -0.03, -4.4), vec3(1.7, 0.22, 0.8), 0.04, STONE);
    k.b(vec3(0.0, 2.78, -4.12), vec3(0.24, 0.3, 0.24), 0.03, INK); k.b(vec3(0.0, 2.7, -4.12), vec3(0.18, 0.16, 0.27), 0.0, LAMP); plate(k, vec3(-0.9, 1.75, -4.02), "K 7");
    // windows on the side away from the stair
    for y in [4.6, 8.4, 12.7, 17.6f32] { let a = A0 + SPAN * y / H + PI; k.at(ry(-a - PI * 0.5) * t(0.0, y, -tr(y) - 0.01), |k| window(k, Vec3::ZERO, 0.62, 1.15, y < 10.0)) }
    // keeper's lean-to under the stair
    k.at(pol(A0 + SPAN * 8.6 / H), |k| { k.ex(&[vec2(2.9, -0.3), vec2(6.1, -0.3), vec2(6.1, 2.78), vec2(2.9, 3.68)], 3.6, 0.05, Mat4::IDENTITY, STONE); k.sb(vec3(4.5, 1.2, 0.0), vec3(3.2, 3.0, 3.6)); k.beam(vec3(2.7, 3.75, 0.0), vec3(6.5, 2.7, 0.0), 4.1, 0.2, 0.04, SLATE); k.sramp(vec3(2.7, 3.85, 0.0), vec3(6.5, 2.8, 0.0), 4.1, 0.25); k.b(vec3(5.3, 3.6, 1.2), vec3(0.6, 1.6, 0.6), 0.04, ROSE); k.b(vec3(5.3, 4.45, 1.2), vec3(0.76, 0.16, 0.76), 0.03, TRIM); k.c(vec3(5.3, 4.5, 1.2), 0.14, 0.12, 0.4, 8, 0.02, RUST); k.sb(vec3(5.3, 3.7, 1.2), vec3(0.7, 1.7, 0.7));
        k.at(t(6.1, 1.5, -0.5) * ry(-PI * 0.5), |k| window(k, Vec3::ZERO, 0.9, 0.9, true)); for z in [-1.72, 1.72] { k.b(vec3(6.05, 1.2, z), vec3(0.32, 3.0, 0.3), 0.04, TRIM) }
        k.at(t(4.4, 0.0, -1.8), |k| { k.b(vec3(0.0, 1.0, -0.02), vec3(1.0, 2.1, 0.1), 0.02, TEAL.mat(Mat::WoodPainted)); k.b(vec3(0.0, 2.15, -0.06), vec3(1.4, 0.2, 0.24), 0.03, TRIM) }); k.c(vec3(6.4, -0.1, 1.4), 0.34, 0.38, 1.0, 14, 0.03, TIMBER_D.mat(Mat::WoodPlanks)); k.ring(vec3(6.4, 0.7, 1.4), 0.375, 0.02, 14, STEEL) });
    // gallery with a stairwell gap for the last sixth of a turn
    let (g0, g1) = (A0 + SPAN, A0 + SPAN + TAU - 1.08); let gn = if k.hi() { 24 } else { 12 }; k.put(arc(g0, g1, gn, |_| [2.15, 3.95, H - 0.3, H]), INK); k.put(arc(g0, g1, gn, |_| [2.28, 3.86, H - 0.02, H + 0.025]), TRIM.mat(Mat::Concrete)); k.lathe(Vec3::ZERO, &[(2.3, 19.1), (2.42, 19.3), (2.42, 19.6), (2.28, 19.98), (1.85, 19.99)], 24, TRIM);
    let m = 12; for i in 0..m { let (a, b) = (lerp(g0, g1, i as f32 / m as f32), lerp(g0, g1, (i + 1) as f32 / m as f32)); k.at(pol((a + b) * 0.5), |k| { k.sb(vec3(3.05, H - 0.15, 0.0), vec3(1.8, 0.35, 3.95 * (b - a) * 1.02)); k.beam(vec3(2.25, 18.5, 0.0), vec3(3.75, 19.72, 0.0), 0.2, 0.22, 0.03, INK); k.b(vec3(3.0, 19.62, 0.0), vec3(1.6, 0.18, 0.2), 0.03, INK) }) }
    let rp: Vec<Vec3> = (0..=m * 2).map(|i| at_ang(lerp(g0, g1, i as f32 / (m * 2) as f32), 3.84, H)).collect(); rail(k, &rp, 1.05, 1.2, INK, AMBER);
    // lantern room
    k.lathe(vec3(0.0, H, 0.0), &[(2.0, 0.0), (2.0, 0.12), (1.88, 0.2), (1.84, 1.1), (1.98, 1.16), (1.98, 1.28), (1.8, 1.3)], 20, INK); let gl = cyl(1.72, 1.72, 2.5, 10, 0.0, 0).at(vec3(0.0, H + 1.2, 0.0)); k.put(gl, GLASS);
    k.around(10, |k, _| { k.b(vec3(1.73, H + 2.45, 0.0), vec3(0.1, 2.5, 0.1), 0.015, INK); if k.lod < 2 { k.at(ry(PI / 10.0), |k| k.b(vec3(1.655, H + 2.3, 0.0), vec3(0.05, 0.05, 1.02), 0.0, INK)) } });
    k.c(vec3(0.0, H + 0.9, 0.0), 0.5, 0.4, 0.6, 12, 0.04, AMBER); k.lathe(vec3(0.0, H + 1.5, 0.0), &[(0.3, 0.0), (0.62, 0.25), (0.78, 0.8), (0.62, 1.35), (0.3, 1.6), (0.0, 1.65)], 16, s(Mat::Emissive, 0xFFC861).glow(110)); if k.hi() { for y in [0.35, 0.8, 1.25] { k.ring(vec3(0.0, H + 1.5 + y, 0.0), 0.8, 0.04, 16, BRONZE) } }
    k.lathe(vec3(0.0, H + 3.7, 0.0), &[(1.7, -0.04), (2.3, 0.0), (2.34, 0.16), (2.2, 0.26), (1.75, 0.75), (1.2, 1.35), (0.72, 1.8), (0.42, 2.2), (0.4, 2.45), (0.0, 2.5)], 20, INK); k.around(10, |k, _| if k.lod < 2 { k.beam(vec3(2.16, H + 4.02, 0.0), vec3(1.2, H + 5.1, 0.0), 0.07, 0.07, 0.0, INK.k(1.35)); k.beam(vec3(1.2, H + 5.1, 0.0), vec3(0.45, H + 5.95, 0.0), 0.07, 0.07, 0.0, INK.k(1.35)) });
    k.ball(vec3(0.0, H + 6.35, 0.0), 0.33, 12, AMBER); k.rod(vec3(0.0, H + 6.5, 0.0), vec3(0.0, H + 8.2, 0.0), 0.05, 8, INK); k.ex(&clipped(1.1, 0.5, 0.2), 0.05, 0.01, t(-0.35, H + 7.7, 0.0), CORAL); k.b(vec3(0.5, H + 7.7, 0.0), vec3(0.7, 0.07, 0.05), 0.0, AMBER);
    k.sc(vec3(0.0, H, 0.0), 1.95, 3.7); k.sc(vec3(0.0, H + 3.7, 0.0), 2.3, 0.35); k.sc(vec3(0.0, H + 4.05, 0.0), 1.55, 0.9); k.sc(vec3(0.0, H + 4.95, 0.0), 0.8, 1.3);
}

fn dial(k: &mut K) { // local: front = +Y, up = +Z (see caller)
    k.lathe(Vec3::ZERO, &[(1.5, 0.0), (1.5, 0.14), (1.4, 0.22), (1.28, 0.22), (1.22, 0.1)], 24, TRIM); k.c(vec3(0.0, 0.0, 0.0), 1.24, 1.24, 0.09, 24, 0.0, s(Mat::Plastic, 0xF4EBD3).glow(3)); if k.lod > 1 { return }
    k.put(arc(PI * 0.62, PI * 1.12, 10, |_| [0.86, 1.02, 0.08, 0.11]), CORAL); k.put(arc(-PI * 0.38, PI * 0.12, 10, |_| [0.86, 1.02, 0.08, 0.11]), TEAL);
    for i in 0..12 { k.at(ry(i as f32 / 12.0 * TAU), |k| k.b(vec3(0.0, 0.1, 1.1), vec3(if i % 3 == 0 { 0.13 } else { 0.06 }, 0.04, if i % 3 == 0 { 0.2 } else { 0.13 }), 0.0, INK)) }
    k.beam(vec3(0.12, 0.15, -0.2), vec3(-0.42, 0.15, 0.62), 0.1, 0.03, 0.0, INK); k.beam(vec3(-0.2, 0.19, -0.1), vec3(0.88, 0.19, 0.36), 0.07, 0.03, 0.0, INK); k.c(vec3(0.0, 0.1, 0.0), 0.11, 0.09, 0.14, 10, 0.02, AMBER);
}
fn clock_tower(k: &mut K) {
    let (o, i, y1) = (2.8, 2.3, 14.4); let mid = (o + i) * 0.5; let th = o - i;
    // plinth
    for (c, z) in [(vec3(0.0, 0.0, 3.0), vec3(6.4, 1.5, 0.5)), (vec3(-3.0, 0.0, 0.0), vec3(0.5, 1.5, 6.4)), (vec3(3.0, 0.0, 0.0), vec3(0.5, 1.5, 6.4)), (vec3(-1.98, 0.0, -3.0), vec3(2.44, 1.5, 0.5)), (vec3(1.98, 0.0, -3.0), vec3(2.44, 1.5, 0.5))] { k.b(c, z, 0.08, STONE); k.sb(c, z) }
    k.b(vec3(0.0, -0.2, 0.0), vec3(5.4, 0.4, 5.4), 0.0, TRIM.k(0.85)); k.sb(vec3(0.0, -0.2, 0.0), vec3(5.4, 0.4, 5.4));
    // walls, real doorway 1.5 x 2.7
    k.jit = 0.0; let wall = |k: &mut K, c: Vec3, z: Vec3| { k.b(c, z, 0.0, ROSE); k.sb(c, z) };
    wall(k, vec3(0.0, y1 * 0.5, mid), vec3(o * 2.0, y1, th)); for q in [-mid, mid] { wall(k, vec3(q, y1 * 0.5, 0.0), vec3(th, y1, i * 2.0)) }
    for q in [-1.0, 1.0] { wall(k, vec3(q * (o + 0.75) * 0.5, 1.35, -mid), vec3(o - 0.75, 2.7, th)) } wall(k, vec3(0.0, (y1 + 2.7) * 0.5, -mid), vec3(o * 2.0, y1 - 2.7, th)); // one panel above the door, so baked AO has no vertical seams
    k.jit = 0.05;
    // door surround, step, open leaf, lamp, plate
    for q in [-1.0, 1.0] { k.b(vec3(q * 0.92, 1.35, -2.95), vec3(0.34, 2.8, 0.7), 0.05, TRIM); k.b(vec3(q * 0.95, 0.35, -3.05), vec3(0.5, 0.9, 0.8), 0.05, TRIM) } let mut ar: Vec<Vec2> = vec![vec2(1.25, 2.7), vec2(1.25, 3.15), vec2(0.0, 3.75), vec2(-1.25, 3.15), vec2(-1.25, 2.7)]; ar.reverse(); k.ex(&ar, 0.75, 0.05, t(0.0, 0.0, -2.95), TRIM); k.mark(vec3(0.0, 3.13, -3.33), 0.42, 0.05, CORAL);
    k.b(vec3(0.0, -0.05, -3.2), vec3(1.46, 0.26, 1.5), 0.04, STONE); k.sb(vec3(0.0, -0.05, -3.2), vec3(1.46, 0.26, 1.5)); k.at(t(-0.6, 0.0, -2.25) * ry(-1.35), |k| { k.b(vec3(0.7, 1.32, 0.0), vec3(1.4, 2.6, 0.09), 0.02, TEAL.mat(Mat::WoodPainted)); for y in [0.5, 2.1] { k.b(vec3(0.7, y, -0.06), vec3(1.2, 0.12, 0.04), 0.01, INK) } });
    plate(k, vec3(-1.55, 1.9, -2.83), "C 4"); for q in [-1.55, 1.55] { k.b(vec3(q, 2.75, -2.95), vec3(0.22, 0.34, 0.26), 0.03, INK); k.b(vec3(q, 2.72, -3.0), vec3(0.15, 0.22, 0.22), 0.0, LAMP) }
    // quoins and string courses
    let n = if k.lod == 2 { 0 } else { 15 }; for q in 0..4 { k.at(ry(q as f32 * PI * 0.5), |k| { for j in 0..n { let y = 0.98 + j as f32 * 0.9; let a = j % 2 == 0; k.b(vec3(o - if a { 0.32 } else { 0.18 }, y + 0.2, o - if a { 0.18 } else { 0.32 }), vec3(if a { 0.86 } else { 0.56 }, 0.84, if a { 0.56 } else { 0.86 }), if y < 3.2 { 0.04 } else { 0.0 }, TRIM) } if n == 0 { k.b(vec3(o - 0.2, y1 * 0.5, o - 0.2), vec3(0.6, y1, 0.6), 0.0, TRIM) }
        for (y, h, e) in [(5.6, 0.22, 0.12), (10.55, 0.26, 0.16), (14.0, 0.3, 0.2), (14.3, 0.34, 0.42)] { k.b(vec3(0.0, y, -o - e * 0.5 + 0.05), vec3((o + e) * 2.0, h, e + 0.1), 0.04, TRIM) } if k.lod < 2 { for j in 0..8 { k.b(vec3(-2.6 + j as f32 * 0.743, 13.7, -o - 0.12), vec3(0.22, 0.34, 0.26), 0.0, TRIM) } }
        k.at(t(0.0, 12.25, -o) * rx(-PI * 0.5), dial); if q != 0 { window(k, vec3(0.0, 3.3, -o - 0.02), 0.8, 1.7, false) } window(k, vec3(0.0, 8.0, -o - 0.02), 0.7, 1.8, q % 2 == 0);
        k.text(vec3(0.0, 12.75, -o - 0.1), "HIGH", 0.17, 0.015, TEAL); k.text(vec3(0.0, 11.72, -o - 0.1), "LOW", 0.17, 0.015, CORAL) }) }
    k.sb(vec3(0.0, 14.3, -3.0), vec3(6.4, 0.34, 0.5)); k.sb(vec3(0.0, 14.3, 3.0), vec3(6.4, 0.34, 0.5)); k.sb(vec3(-3.0, 14.3, 0.0), vec3(0.5, 0.34, 6.4)); k.sb(vec3(3.0, 14.3, 0.0), vec3(0.5, 0.34, 6.4));
    // six flights hugging the walls, corner landings
    let c = 1.75; let cs = [vec2(-c, -c), vec2(-c, c), vec2(c, c), vec2(c, -c)]; for f in 0..6 { let (a, b) = (cs[f % 4], cs[(f + 1) % 4]); let d = (b - a).normalize(); let (y, y2) = (f as f32 * 2.4, (f + 1) as f32 * 2.4); let (p, q) = (a + d * 0.55, b - d * 0.55); let sd = vec3(d.x, 0.0, d.y).cross(Vec3::Y); let inner_right = sd.dot(vec3(-(a.x + b.x), 0.0, -(a.y + b.y))) > 0.0;
        flight(k, vec3(p.x, y, p.y), vec3(q.x, y2, q.y), 1.05, (!inner_right && f < 5, inner_right && f < 5), TREAD, INK); if f == 5 { let o = sd * if inner_right { 0.525 } else { -0.525 }; let (p, q) = (vec3(p.x, y, p.y) + o, vec3(q.x, y2, q.y) + o); rail(k, &[p, p.lerp(q, 0.68)], 1.0, 1.3, INK, AMBER) } // the last rail stops short to leave room to step off
         if f < 5 { deck(k, vec3(b.x, y2, b.y), vec2(1.1, 1.1), 0.16, TIMBER.mat(Mat::WoodPlanks)); k.rod(vec3(b.x * 0.72, 0.0, b.y * 0.72), vec3(b.x * 0.72, y2 - 0.1, b.y * 0.72), 0.06, 8, INK) } }
    for (y, a) in [(3.4, 0.6), (8.4, 2.4), (12.6, 4.4f32)] { k.b(vec3(a.cos() * 2.2, y, a.sin() * 2.2), vec3(0.16, 0.24, 0.16), 0.02, LAMP) }
    // belfry floor with the stairwell along the back wall
    let fl = TIMBER.mat(Mat::WoodPlanks); deck(k, vec3(0.0, y1, -0.6), vec2(4.7, 3.5), 0.22, fl); deck(k, vec3(1.75, y1, 1.725), vec2(1.2, 1.15), 0.22, fl); deck(k, vec3(-1.75, y1, 1.725), vec2(1.2, 1.15), 0.22, fl); rail(k, &[vec3(0.9, y1, 1.15), vec3(-1.15, y1, 1.15), vec3(-1.15, y1, 2.2)], 0.95, 1.0, INK, AMBER);
    for q in 0..4 { k.at(ry(q as f32 * PI * 0.5), |k| { k.b(vec3(2.3, 16.25, 2.3), vec3(1.0, 3.7, 1.0), 0.05, ROSE); k.sb(vec3(2.3, 16.25, 2.3), vec3(1.0, 3.7, 1.0)); k.b(vec3(2.3, 14.75, 2.3), vec3(1.16, 0.4, 1.16), 0.05, TRIM); k.b(vec3(2.3, 16.35, 2.3), vec3(1.14, 0.2, 1.14), 0.04, TRIM);
        k.b(vec3(0.0, 14.85, -2.58), vec3(3.7, 0.8, 0.34), 0.03, ROSE); k.b(vec3(0.0, 15.3, -2.58), vec3(3.7, 0.14, 0.5), 0.03, TRIM); k.sb(vec3(0.0, 14.9, -2.58), vec3(3.7, 0.95, 0.44));
        let m = if k.hi() { 12 } else { 6 }; let mut p = vec![vec2(1.85, 16.35), vec2(1.85, 18.1), vec2(-1.85, 18.1), vec2(-1.85, 16.35)]; p.extend((0..=m).map(|j| { let a = PI - PI * j as f32 / m as f32; vec2(a.cos() * 1.35, 16.35 + a.sin() * 1.35) })); k.ex(&p, 0.62, 0.04, t(0.0, 0.0, -2.42), ROSE); k.b(vec3(0.0, 17.75, -2.45), vec3(0.36, 0.55, 0.76), 0.04, TRIM); k.sb(vec3(0.0, 17.75, -2.42), vec3(2.4, 0.7, 0.62)) }) }
    // bell
    k.beam(vec3(-2.6, 17.75, 0.0), vec3(2.6, 17.75, 0.0), 0.28, 0.32, 0.03, TIMBER_D); k.lathe(vec3(0.0, 16.15, 0.0), &[(0.72, 0.0), (0.74, 0.08), (0.6, 0.3), (0.48, 0.65), (0.42, 1.0), (0.26, 1.2), (0.0, 1.24)], 18, BRONZE); k.lathe(vec3(0.0, 16.15, 0.0), &[(0.0, 1.12), (0.36, 0.9), (0.44, 0.5), (0.66, 0.01), (0.72, 0.0)].map(|p| (p.0, p.1)), 18, BRONZE.k(0.5)); k.ball(vec3(0.0, 16.12, 0.0), 0.13, 8, INK); k.b(vec3(0.0, 17.5, 0.0), vec3(0.4, 0.25, 0.3), 0.03, INK); k.sc(vec3(0.0, 16.2, 0.0), 0.6, 1.5);
    // roof
    k.b(vec3(0.0, 18.27, 0.0), vec3(6.3, 0.34, 6.3), 0.06, TRIM); k.sb(vec3(0.0, 18.27, 0.0), vec3(6.3, 0.36, 6.3)); k.b(vec3(0.0, 18.02, 0.0), vec3(5.9, 0.2, 5.9), 0.04, TRIM); let q2 = 2.0f32.sqrt();
    k.at(ry(PI * 0.25), |k| { let m = lathe(&[vec2(3.3 * q2, 18.42), vec2(3.3 * q2, 18.52), vec2(2.45 * q2, 19.15), vec2(1.6 * q2, 20.3), vec2(0.3 * q2, 22.35), vec2(0.0, 22.4)], 4); k.put(m, SLATE); if k.lod < 2 { k.around(4, |k, _| { k.beam(vec3(3.3 * q2, 18.55, 0.0), vec3(2.45 * q2, 19.18, 0.0), 0.16, 0.14, 0.0, STEEL); k.beam(vec3(2.45 * q2, 19.18, 0.0), vec3(1.6 * q2, 20.33, 0.0), 0.16, 0.14, 0.0, STEEL); k.beam(vec3(1.6 * q2, 20.33, 0.0), vec3(0.3 * q2, 22.38, 0.0), 0.16, 0.14, 0.0, STEEL) }) } });
    k.around(4, |k, _| { k.b(vec3(0.0, 19.6, -1.95), vec3(0.8, 0.9, 0.9), 0.03, TRIM); k.b(vec3(0.0, 19.6, -2.41), vec3(0.54, 0.62, 0.04), 0.0, INK); k.ex(&[vec2(-0.55, 20.0), vec2(0.55, 20.0), vec2(0.0, 20.5)], 1.1, 0.03, t(0.0, 0.0, -1.95), SLATE) });
    k.ball(vec3(0.0, 22.5, 0.0), 0.26, 10, AMBER); k.rod(vec3(0.0, 22.5, 0.0), vec3(0.0, 24.0, 0.0), 0.045, 6, INK); k.ex(&clipped(0.95, 0.42, 0.18), 0.05, 0.01, t(-0.3, 23.6, 0.0), CORAL);
    for (y, h, z) in [(18.45, 0.6, 5.2), (19.05, 0.9, 3.8), (19.95, 1.1, 2.4), (21.05, 1.2, 1.1)] { k.sb(vec3(0.0, y + h * 0.5, 0.0), vec3(z, h, z)) }
}

fn water_tower(k: &mut K) {
    let tank = s(Mat::MetalPainted, 0x4C9C9B); let y0 = 9.2;
    // splayed legs, footings, bracing
    let leg = |x: f32, z: f32, y: f32| { let f = lerp(3.1, 2.25, y / 9.2); vec3(x * f, y, z * f) };
    for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] { k.b(leg(x, z, 0.05), vec3(1.0, 0.7, 1.0), 0.08, CONC); k.sb(leg(x, z, 0.05), vec3(1.0, 0.7, 1.0)); sbeam(k, leg(x, z, 0.3), leg(x, z, 9.1), 0.36, 0.36, 0.05, STEEL); k.b(leg(x, z, 4.6), vec3(0.52, 0.5, 0.52), 0.05, STEEL.k(0.85)) }
    let cs = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0f32)]; for i in 0..4 { let (a, b) = (cs[i], cs[(i + 1) % 4]); for y in [4.6, 8.8] { k.beam(leg(a.0, a.1, y), leg(b.0, b.1, y), 0.2, 0.24, 0.03, STEEL) } for (p, q) in [(0.6, 4.4), (4.9, 8.6)] { k.rod(leg(a.0, a.1, p), leg(b.0, b.1, q), 0.045, 6, CORAL); k.rod(leg(a.0, a.1, q), leg(b.0, b.1, p), 0.045, 6, CORAL); let m = (leg(a.0, a.1, p) + leg(b.0, b.1, q)) * 0.5; k.b(m, vec3(0.26, 0.26, 0.26), 0.05, STEEL) } }
    // riser pipe, valve box
    k.c(vec3(0.0, -0.2, 0.0), 0.34, 0.34, 9.0, 14, 0.0, CREAM); k.sc(vec3(0.0, -0.2, 0.0), 0.36, 9.2); for y in [1.2, 4.6, 7.6] { k.c(vec3(0.0, y, 0.0), 0.44, 0.44, 0.16, 14, 0.03, STEEL) } k.bands(vec3(0.0, 1.9, 0.0), vec3(0.0, 3.4, 0.0), 0.355, 14); k.b(vec3(0.0, 0.55, -0.55), vec3(0.8, 1.1, 0.7), 0.05, TEAL); k.at(t(0.0, 0.9, -0.95) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.22, 0.03, 14, CORAL); k.b(Vec3::ZERO, vec3(0.42, 0.03, 0.05), 0.0, CORAL); k.b(Vec3::ZERO, vec3(0.05, 0.03, 0.42), 0.0, CORAL) });
    // tank
    k.lathe(Vec3::ZERO, &[(0.35, 8.5), (1.6, 8.9), (2.7, 9.35), (3.0, 9.62)], 24, tank.k(0.85)); k.lathe(Vec3::ZERO, &[(3.0, 9.6), (2.97, 10.5)], 24, tank); k.lathe(Vec3::ZERO, &[(2.97, 10.5), (2.93, 12.4)], 24, CREAM); k.lathe(Vec3::ZERO, &[(2.93, 12.4), (2.88, 13.7)], 24, tank);
    for (y, r) in [(9.7, 0.09), (10.5, 0.06), (12.4, 0.06), (13.62, 0.09)] { k.ring(vec3(0.0, y, 0.0), 2.97 - (y - 9.6) * 0.02, r, 24, INK) } k.around(12, |k, _| k.b(vec3(2.93, 13.0, 0.0), vec3(0.1, 1.15, 0.12), 0.0, tank.k(0.8)));
    k.lathe(Vec3::ZERO, &[(2.8, 13.66), (3.3, 13.7), (3.32, 13.84), (1.9, 14.6), (0.5, 15.35), (0.45, 15.6), (0.0, 15.65)], 24, CORAL); k.around(12, |k, _| if k.lod < 2 { k.beam(vec3(3.25, 13.92, 0.0), vec3(0.5, 15.4, 0.0), 0.07, 0.06, 0.0, CORAL.k(0.82)) }); k.rod(vec3(0.0, 15.6, 0.0), vec3(0.0, 16.3, 0.0), 0.04, 6, INK); k.ball(vec3(0.0, 16.3, 0.0), 0.12, 8, LAMP);
    k.sc(vec3(0.0, 9.5, 0.0), 2.98, 4.2); k.sc(vec3(0.0, 13.7, 0.0), 3.3, 0.18); k.sc(vec3(0.0, 13.88, 0.0), 2.1, 0.55); k.sc(vec3(0.0, 14.4, 0.0), 1.1, 0.8);
    if k.lod < 2 { let hi = k.hi(); for a in [0.0, PI] { k.at(ry(a), |k| { k.put(wrap(lettering("SHOALS", 0.95, 0.03, 1.3, hi).at(vec3(0.0, 11.45, 0.0)), 2.965), INK) }) } k.at(ry(PI * 0.5) * t(0.0, 11.45, -2.96), |k| k.mark(Vec3::ZERO, 1.3, 0.09, CORAL)); k.at(ry(-PI * 0.5) * t(0.0, 11.45, -2.96), |k| k.mark(Vec3::ZERO, 1.3, 0.09, CORAL)) }
    // catwalk
    let n = 16; k.put(arc(0.0, TAU, if k.hi() { 32 } else { 16 }, |_| [2.4, 4.3, y0 - 0.14, y0]), TIMBER_G.mat(Mat::WoodPlanks)); k.put(arc(0.0, TAU, if k.hi() { 32 } else { 16 }, |_| [4.28, 4.38, y0 - 0.3, y0 + 0.1]), INK); for i in 0..n { let a = i as f32 / n as f32 * TAU; k.at(pol(a), |k| { k.sb(vec3(3.4, y0 - 0.1, 0.0), vec3(1.86, 0.2, 1.72)); if i % 2 == 0 { k.beam(vec3(2.2, 8.75, 0.0), vec3(4.2, 8.98, 0.0), 0.14, 0.18, 0.0, INK) } }) }
    let rp: Vec<Vec3> = (0..=22).map(|i| at_ang(lerp(2.66, 1.98 + TAU, i as f32 / 22.0), 4.3, y0)).collect(); rail(k, &rp, 1.05, 1.3, INK, AMBER);
    // stair wrapped around two sides
    let l1 = vec3(4.75, 4.6, 4.75); let l2 = vec3(-3.6, y0, 4.2); flight(k, vec3(4.75, 0.0, -2.6), vec3(4.75, 4.6, 4.05), 1.2, (true, true), TREAD, INK); deck(k, l1, vec2(1.4, 1.4), 0.18, STEEL); flight(k, vec3(4.05, 4.6, 4.75), vec3(-2.75, y0, 4.75), 1.2, (true, false), TREAD, INK); deck(k, l2, vec2(1.7, 2.4), 0.18, STEEL);
    rail(k, &[vec3(5.42, 4.6, 4.08), vec3(5.42, 4.6, 5.42), vec3(4.08, 4.6, 5.42)], 1.0, 1.3, INK, AMBER); rail(k, &[vec3(-2.75, y0, 5.38), vec3(-4.42, y0, 5.38), vec3(-4.42, y0, 3.02), vec3(-3.4, y0, 3.02)], 1.0, 1.3, INK, AMBER);
    for (x, z, h) in [(5.3, 5.3, 4.45), (4.2, 5.3, 4.45), (5.3, 4.2, 4.45), (-4.3, 5.25, 9.05), (-2.9, 5.25, 9.05)] { k.b(vec3(x, h * 0.5, z), vec3(0.18, h, 0.18), 0.02, STEEL); k.sb(vec3(x, h * 0.5, z), vec3(0.18, h, 0.18)); k.b(vec3(x, 0.05, z), vec3(0.5, 0.3, 0.5), 0.04, CONC) } for (a, b) in [(vec3(-4.3, 0.6, 5.25), vec3(-2.9, 4.6, 5.25)), (vec3(-2.9, 4.6, 5.25), vec3(-4.3, 8.8, 5.25)), (vec3(-4.3, 5.0, 5.25), leg(-1.0, 1.0, 4.6))] { k.beam(a, b, 0.1, 0.1, 0.0, STEEL) }
}

fn crane(k: &mut K) {
    let c1 = s(Mat::MetalPainted, 0xE8593C); let u = Vec3::Y; let dy = 8.6;
    // portal: four tapered legs on bogies, sills, knee braces
    for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0f32)] { let (a, b) = (vec3(x * 3.7, 0.9, z * 3.6), vec3(x * 3.3, 8.2, z * 3.3)); sbeam(k, a, b, 0.86, 0.86, 0.07, c1); k.b(vec3(x * 3.7, 0.95, z * 3.6), vec3(1.05, 0.5, 1.9), 0.06, INK); k.b(vec3(x * 3.7, 0.55, z * 3.6), vec3(0.7, 0.5, 2.2), 0.05, DARK); k.sb(vec3(x * 3.7, 0.6, z * 3.6), vec3(1.05, 1.2, 2.2)); for w in [-0.65, 0.65] { k.rod(vec3(x * 3.7 - 0.22, 0.36, z * 3.6 + w), vec3(x * 3.7 + 0.22, 0.36, z * 3.6 + w), 0.36, 14, STEEL); k.rod(vec3(x * 3.7 - 0.3, 0.36, z * 3.6 + w), vec3(x * 3.7 + 0.3, 0.36, z * 3.6 + w), 0.12, 8, AMBER) }
        k.beam(a.lerp(b, 0.72), vec3(x * 1.4, 8.1, z * 3.3), 0.4, 0.4, 0.04, c1); k.beam(a.lerp(b, 0.72), vec3(x * 3.3, 8.1, z * 1.4), 0.4, 0.4, 0.04, c1); let (p, q) = (a.lerp(b, 0.24), a.lerp(b, 0.42)); for (f0, f1, col) in [(0.0, 0.6, CREAM), (0.6, 0.8, INK), (0.8, 1.0, CREAM)] { k.beam(p.lerp(q, f0), p.lerp(q, f1), 0.89, 0.89, 0.0, col) } }
    for q in [-1.0, 1.0] { sbeam(k, vec3(q * 3.68, 1.45, -3.4), vec3(q * 3.68, 1.45, 3.4), 0.5, 0.62, 0.05, c1); k.beam(vec3(-3.4, 7.75, q * 3.35), vec3(3.4, 7.75, q * 3.35), 0.5, 0.8, 0.05, c1); k.beam(vec3(q * 3.35, 7.75, -3.4), vec3(q * 3.35, 7.75, 3.4), 0.5, 0.8, 0.05, c1); k.b(vec3(q * 3.7, -0.02, 0.0), vec3(0.16, 0.14, 11.0), 0.0, STEEL); k.sb(vec3(0.0, 7.75, q * 3.35), vec3(7.2, 0.8, 0.5)); k.sb(vec3(q * 3.35, 7.75, 0.0), vec3(0.5, 0.8, 7.2)) }
    deck(k, vec3(0.0, dy, 0.0), vec2(8.4, 8.4), 0.4, STEEL.k(0.8)); k.b(vec3(0.0, dy - 0.2, -4.22), vec3(8.5, 0.5, 0.12), 0.02, AMBER); k.b(vec3(0.0, dy - 0.2, 4.22), vec3(8.5, 0.5, 0.12), 0.02, AMBER); for x in [-4.22, 4.22] { k.b(vec3(x, dy - 0.2, 0.0), vec3(0.12, 0.5, 8.3), 0.02, AMBER) }
    let e = 4.12; rail(k, &[vec3(-1.05, dy, -e), vec3(-e, dy, -e), vec3(-e, dy, e), vec3(e, dy, e)], 1.05, 1.4, INK, AMBER); rail(k, &[vec3(e, dy, 2.8), vec3(e, dy, -e), vec3(1.05, dy, -e)], 1.05, 1.4, INK, AMBER);
    // switchback stair on the +X side
    flight(k, vec3(5.05, 0.0, 2.9), vec3(5.05, 4.3, -2.4), 1.05, (true, true), STEEL, INK); deck(k, vec3(5.6, 4.3, -3.05), vec2(2.3, 1.35), 0.18, STEEL); flight(k, vec3(6.2, 4.3, -2.4), vec3(6.2, dy, 2.9), 1.05, (true, true), STEEL, INK); deck(k, vec3(5.47, dy, 3.55), vec2(2.55, 1.35), 0.18, STEEL); rail(k, &[vec3(4.5, 4.3, -2.4), vec3(4.5, 4.3, -3.68), vec3(6.7, 4.3, -3.68), vec3(6.7, 4.3, -2.4)], 1.0, 1.2, INK, AMBER); rail(k, &[vec3(6.7, dy, 2.9), vec3(6.7, dy, 4.18), vec3(4.2, dy, 4.18)], 1.0, 1.2, INK, AMBER);
    for (x, z, h) in [(6.68, -3.66, 4.2), (4.52, -3.66, 4.2), (6.68, 4.16, 8.5), (6.68, 2.95, 8.5)] { k.b(vec3(x, h * 0.5, z), vec3(0.2, h, 0.2), 0.02, c1); k.sb(vec3(x, h * 0.5, z), vec3(0.2, h, 0.2)) } k.beam(vec3(6.68, 4.4, 4.16), vec3(3.6, 7.6, 3.6), 0.14, 0.14, 0.0, c1);
    // slew ring and machinery house
    k.c(vec3(0.0, dy - 0.02, 0.6), 2.75, 2.75, 0.24, 28, 0.04, DARK); k.sc(vec3(0.0, dy, 0.6), 2.75, 0.22); let hc = vec3(0.0, 10.45, 1.5); let hs = [vec2(-1.9, 8.8), vec2(1.9, 8.8), vec2(1.78, 11.75), vec2(1.4, 12.1), vec2(-1.78, 12.1)]; k.ex(&hs, 5.0, 0.07, t(0.0, 0.0, 1.5), CREAM); k.sb(hc, vec3(3.65, 3.3, 5.0)); k.b(vec3(0.0, 12.14, 1.5), vec3(3.3, 0.1, 5.3), 0.03, INK); k.b(vec3(0.0, 9.15, 1.5), vec3(3.92, 0.5, 5.06), 0.03, INK);
    for z in [-0.2, 1.2, 2.6] { k.mir(|k| { for j in 0..5 { if k.lod < 2 { k.br(vec3(1.87, 10.2 + j as f32 * 0.16, z), vec3(0.08, 0.11, 0.9), 0.0, Quat::from_rotation_z(-0.5), STEEL) } } }) } k.at(ry(PI * 0.5) * t(-2.2, 11.42, -1.83), |k| k.text(Vec3::ZERO, "CRANE 4", 0.5, 0.03, INK)); k.at(ry(-PI * 0.5) * t(1.5, 11.42, -1.84), |k| k.text(Vec3::ZERO, "CRANE 4", 0.5, 0.03, INK));
    k.b(vec3(0.0, 10.4, 4.65), vec3(3.5, 2.2, 1.3), 0.1, CONC); k.sb(vec3(0.0, 10.4, 4.65), vec3(3.5, 2.2, 1.3)); k.text_b(vec3(0.0, 10.4, 5.31), "20 T", 0.8, 0.03, INK); k.b(vec3(0.0, 9.35, 4.4), vec3(3.0, 0.4, 1.2), 0.04, c1); k.c(vec3(1.2, 12.1, 3.2), 0.16, 0.14, 1.1, 10, 0.02, INK); k.c(vec3(-0.9, 12.15, 0.0), 0.5, 0.5, 0.25, 14, 0.04, STEEL);
    // operator cab on the far side from the stair, so there is a clear walk to the boom
    let cb = vec3(-2.75, 10.15, -1.3); k.at(t(cb.x, cb.y, cb.z), |k| { k.b(vec3(0.0, -0.95, 0.0), vec3(1.6, 0.5, 2.0), 0.05, c1); k.b(vec3(0.0, 1.05, 0.0), vec3(1.75, 0.2, 2.2), 0.05, INK); k.b(vec3(0.0, 0.1, 0.92), vec3(1.55, 1.8, 0.14), 0.03, c1); for x in [-0.72, 0.72] { k.beam(vec3(x, -0.7, -0.92), vec3(x, 1.0, -1.02), 0.1, 0.1, 0.0, INK); k.b(vec3(x, 0.15, 0.0), vec3(0.03, 1.6, 1.75), 0.0, GLASS) } k.beam(vec3(0.0, -0.7, -0.92), vec3(0.0, 0.95, -1.02), 1.4, 0.03, 0.0, GLASS); k.b(vec3(0.0, -0.35, 0.3), vec3(0.6, 0.7, 0.6), 0.08, DARK); k.b(vec3(0.0, 0.2, 0.58), vec3(0.6, 0.8, 0.14), 0.05, DARK); k.b(vec3(0.0, -0.45, -0.6), vec3(1.2, 0.5, 0.3), 0.04, STEEL) }); k.sb(cb, vec3(1.7, 2.3, 2.1)); k.beam(vec3(-1.7, 9.0, -0.7), vec3(-2.75, 9.0, -1.1), 0.5, 0.35, 0.03, c1);
    // A-frame and pendants
    let ap = vec3(0.0, 17.2, 2.9); for q in [-1.0, 1.0] { k.beam(vec3(q * 1.4, 12.1, -0.5), ap + vec3(q * 0.35, 0.0, 0.0), 0.26, 0.26, 0.03, c1); k.beam(vec3(q * 1.4, 12.1, 3.7), ap + vec3(q * 0.35, 0.0, 0.0), 0.3, 0.3, 0.03, c1); k.beam(vec3(q * 1.4, 12.1, -0.5).lerp(ap, 0.45), vec3(q * 1.4, 12.1, 3.7).lerp(ap, 0.45), 0.14, 0.14, 0.0, c1) } k.rod(ap - Vec3::X * 0.6, ap + Vec3::X * 0.6, 0.34, 14, AMBER); k.b(vec3(0.0, 14.4, 3.35), vec3(1.5, 0.2, 0.2), 0.0, c1); cbeam(k, vec3(0.0, 12.1, 3.6), ap, 1.4, 0.5);
    // luffing boom: a walkable 40 degree lattice from the deck to the head
    let (a, b) = (vec3(0.0, 8.62, -3.1), vec3(0.0, 25.3, -22.9)); let d = b - a; let nrm = vec3(0.0, -d.z, d.y).normalize() * -1.0; let nrm = if nrm.y < 0.0 { -nrm } else { nrm }; let dep = |f: f32| if f < 0.35 { lerp(0.55, 1.5, f / 0.35) } else { lerp(1.5, 0.6, (f - 0.35) / 0.65) }; let pt = |f: f32, x: f32, lo: bool| a + d * f + Vec3::X * x * if lo { 0.62 } else { 0.92 } - nrm * if lo { dep(f) + 0.1 } else { 0.1 };
    let n = 12; for i in 0..n { let (f, g) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let fr = f; let col = if (fr * 5.0).fract() < 0.6 { c1 } else if (fr * 5.0).fract() < 0.8 { CREAM } else { INK };
        for x in [-1.0, 1.0] { k.beam(pt(f, x, false), pt(g, x, false), 0.17, 0.17, 0.0, col); k.beam(pt(f, x, true), pt(g, x, true), 0.15, 0.15, 0.0, col); if k.lod < 2 { k.beam(pt(f, x, false), pt(f, x, true), 0.09, 0.09, 0.0, col); let (p, q) = if i % 2 == 0 { (pt(f, x, true), pt(g, x, false)) } else { (pt(f, x, false), pt(g, x, true)) }; k.beam(p, q, 0.09, 0.09, 0.0, col) } }
        if k.lod < 2 { k.beam(pt(f, -1.0, true), pt(g, 1.0, true), 0.08, 0.08, 0.0, col); k.beam(pt(f, -1.0, true), pt(f, 1.0, true), 0.1, 0.1, 0.0, col); if k.hi() { for j in 0..4 { let h = f + (g - f) * (j as f32 + 0.5) / 4.0; let q = a + d * h; k.beam(q - Vec3::X * 0.8 - nrm * 0.015, q + Vec3::X * 0.8 - nrm * 0.015, 0.09, 0.07, 0.0, AMBER) } } } }
    k.beam(a - nrm * 0.075, b - nrm * 0.075, 1.68, 0.05, 0.0, STEEL.k(0.85)); k.sramp(a - d * 0.004, b, 1.9, 0.5); { let c = (a + b) * 0.5 - nrm * 0.75; k.sbr(c, vec3(1.3, 0.9, d.length() * 0.75), Quat::from_rotation_arc(Vec3::Z, d.normalize())) }
    for x in [-0.95, 0.95] { let o = Vec3::X * x; rail(k, &[a + o + d * 0.05, a + o + d * 0.98], 0.95, 1.6, INK, AMBER) } for x in [-0.55, 0.55] { k.b(a + vec3(x, -0.05, 0.05), vec3(0.4, 0.7, 0.7), 0.05, INK) }
    // head platform, sheaves, cables, hook
    deck(k, b + vec3(0.0, 0.02, -0.75), vec2(2.1, 1.7), 0.2, STEEL); rail(k, &[b + vec3(-1.0, 0.0, 0.05), b + vec3(-1.0, 0.0, -1.55), b + vec3(1.0, 0.0, -1.55), b + vec3(1.0, 0.0, 0.05)], 1.0, 1.0, INK, AMBER); let sh = b + vec3(0.0, -0.75, -0.7); for x in [-0.28, 0.28] { k.rod(sh + Vec3::X * (x - 0.07), sh + Vec3::X * (x + 0.07), 0.48, 18, AMBER) } k.b(sh + u * 0.2, vec3(1.0, 0.7, 0.5), 0.05, c1); k.b(b + vec3(0.85, 1.2, -1.45), vec3(0.2, 0.26, 0.2), 0.03, s(Mat::Emissive, 0xFF6B4A).glow(80));
    let hk = vec3(0.0, 12.6, sh.z - 0.48); for x in [-0.28, 0.28] { k.rod(vec3(x, sh.y, hk.z), vec3(x, hk.y, hk.z), 0.03, 5, DARK) } k.ex(&[vec2(-0.5, -0.5), vec2(0.5, -0.5), vec2(0.5, 0.55), vec2(-0.25, 0.55), vec2(-0.5, 0.3)], 0.5, 0.05, t(hk.x, hk.y - 0.4, hk.z), AMBER); k.b(hk - u * 0.45, vec3(1.04, 0.2, 0.54), 0.0, INK); k.sb(hk - u * 0.4, vec3(1.0, 1.1, 0.5)); k.c(hk - u * 1.25, 0.1, 0.1, 0.4, 8, 0.0, STEEL); let hp: Vec<Vec3> = (0..=10).map(|i| { let a = PI * 0.5 - i as f32 / 10.0 * PI * 1.45; hk + vec3(a.cos() * 0.34, -1.6 + a.sin() * 0.34, 0.0) }).collect(); k.tube(&hp, &[0.1, 0.11, 0.12, 0.13, 0.13, 0.13, 0.12, 0.11, 0.1, 0.08, 0.05], 8, STEEL);
    for x in [-0.35, 0.35] { k.rod(ap + Vec3::X * x, a + d * 0.55 + Vec3::X * x * 2.4, 0.035, 5, DARK); k.rod(ap + Vec3::X * x, a + d * 0.97 + Vec3::X * x * 2.4, 0.035, 5, DARK); k.rod(ap + Vec3::X * x * 0.5, vec3(x * 0.5, 12.1, 0.6), 0.025, 5, DARK) }
}

/// The mast's stair: height of the balcony, angle where it starts, how far it turns, and how far the balcony goes round.
const MAST_DECK: f32 = 11.9; const MAST_A0: f32 = 1.75; const MAST_SPAN: f32 = 1.85 * TAU; const MAST_BALCONY: f32 = 2.6;
fn radio_mast(k: &mut K) {
    let r = 0.78; let top = 32.0; let v = |i: usize, y: f32| at_ang(i as f32 / 3.0 * TAU + PI / 6.0, r * lerp(1.0, 0.72, y / top), y); let bays = 20;
    let col = |f: f32| { let q = (f * 5.0).fract(); if q < 0.6 { CORAL } else if q < 0.8 { CREAM } else { INK } };
    k.c(vec3(0.0, -0.4, 0.0), 0.98, 0.9, 0.75, 12, 0.05, CONC); k.sc(vec3(0.0, -0.4, 0.0), 0.9, 0.75);
    // far away single struts fall under the size limit of the pen: all bands of a colour go in as one part
    if k.lod == 2 { for (f, g, c) in [(0.0f32, 0.6f32, CORAL), (0.6, 0.8, CREAM), (0.8, 1.0, INK)] { let mut m = MeshData::new(); for b in 0..5 { let (y, z) = (0.3 + (b as f32 + f) * top / 5.0, 0.3 + (b as f32 + g) * top / 5.0); for i in 0..3 { let (p, q) = (v(i, y), v(i, z)); let d = q - p; m.append(&cyl(0.12, 0.12, d.length(), 4, 0.0, 0).rot(Quat::from_rotation_arc(Vec3::Y, d.normalize())).at(p)); } } k.put(m, c) } }
    for b in 0..bays { let (f, g) = (b as f32 / bays as f32, (b + 1) as f32 / bays as f32); let (y, z) = (0.3 + f * top, 0.3 + g * top); let c = col(f + 0.001); for i in 0..3 { let j = (i + 1) % 3; k.rod(v(i, y), v(i, z), 0.075, 7, c); if k.lod < 2 { k.beam(v(i, y), v(j, y), 0.06, 0.06, 0.0, c); let (p, q) = if b % 2 == 0 { (v(i, y), v(j, z)) } else { (v(j, y), v(i, z)) }; k.beam(p, q, 0.05, 0.05, 0.0, c) } } }
    // cable run up one face; a cylinder keeps people out of the lattice
    if k.lod < 2 { for x in [-0.1, 0.0, 0.1] { k.rod(vec3(x, 0.3, -0.34), vec3(x, 0.3 + top, -0.26), 0.028, 5, INK) } if k.hi() { for j in 0..16 { k.b(vec3(0.0, 1.2 + j as f32 * 2.0, -0.33), vec3(0.34, 0.05, 0.05), 0.0, STEEL) } } } k.sc(vec3(0.0, 0.3, 0.0), 0.72, 32.0);
    // spiral stair to a lookout balcony. The smallest mast on the island stands at 0.55 of this size, so the way is 1.6 m wide here.
    let (h, a0, span) = (MAST_DECK, MAST_A0, MAST_SPAN); let (r0, r1) = (0.86f32, 2.48f32); let rm = (r0 + r1) * 0.5; let n = 26; let sy = |a: f32| (a - a0) / span * h; let sweep = [n * 2, n, n / 2][k.lod as usize];
    k.put(arc(a0, a0 + span, sweep, |a| { let y = sy(a); [r1 - 0.05, r1 + 0.04, y - 0.3, y + 0.06] }), INK); k.put(arc(a0, a0 + span, sweep, |a| { let y = sy(a); [r0 - 0.04, r0 + 0.05, y - 0.26, y + 0.04] }), INK);
    if k.lod == 2 { k.put(arc(a0, a0 + span, sweep, |a| { let y = sy(a); [r0, r1, y - 0.12, y] }), STEEL) } else { for i in 0..40 { let f = a0 + span * (i as f32 + 0.5) / 40.0; k.at(pol(f), |k| k.b(vec3(rm, h * (i as f32 + 0.75) / 40.0 - 0.03, 0.0), vec3(r1 - r0 - 0.06, 0.06, 0.52), 0.0, STEEL)) } }
    let u = Vec3::Y; for i in 0..n { let (a, b) = (a0 + span * i as f32 / n as f32, a0 + span * (i + 1) as f32 / n as f32); let (p, q) = (at_ang(a, rm, sy(a)), at_ang(b, rm, sy(b))); let e = (q - p) * 0.12; k.sramp(p - e, q + e, r1 - r0, 0.2);
        if i == 0 { continue } let (p, q) = (at_ang(a, r1, sy(a)), at_ang(b, r1, sy(b))); if k.lod < 2 { k.b(p + u * 0.55, vec3(0.06, 1.1, 0.06), 0.0, INK); k.beam(p + u * 0.55, q + u * 0.55, 0.035, 0.035, 0.0, INK) } k.beam(p + u * 1.05, q + u * 1.05, 0.08, 0.07, 0.0, AMBER); cbeam(k, p + u * 1.05, q + u * 1.05, 0.08, 0.08); cbeam(k, p + u * 0.5, q + u * 0.5, 0.05, 0.05);
        if i % 3 == 1 { let y = sy(a); k.at(pol(a), |k| k.beam(vec3(0.6, y - 1.0, 0.0), vec3(r1 - 0.06, y - 0.2, 0.0), 0.09, 0.1, 0.0, INK)) } }
    // the balcony takes less than half the circle: the last turn of the stair needs the headroom below
    let (b0, bs, br) = (a0 + span, MAST_BALCONY, 2.9f32); let seg = 6; k.put(arc(b0, b0 + bs, [18, 10, 5][k.lod as usize], |_| [0.66, br, h - 0.1, h]), STEEL); k.put(arc(b0, b0 + bs, [18, 10, 5][k.lod as usize], |_| [br - 0.02, br + 0.07, h - 0.24, h + 0.08]), CORAL);
    for i in 0..seg { let w = bs / seg as f32; let a = b0 + (i as f32 + 0.5) * w; k.at(pol(a), |k| { k.sb(vec3(0.62 + (br - 0.62) * 0.5, h - 0.1, 0.0), vec3(br - 0.62, 0.2, 2.0 * br * (w * 0.5).tan())); k.beam(vec3(0.6, h - 1.5, 0.0), vec3(br - 0.15, h - 0.2, 0.0), 0.12, 0.12, 0.0, INK) }) }
    let mut rp = vec![at_ang(b0, r1, h), at_ang(b0, br, h)]; rp.extend((1..=seg).map(|i| at_ang(b0 + bs * i as f32 / seg as f32, br, h))); rp.push(at_ang(b0 + bs, 0.8, h)); rail(k, &rp, 1.05, 1.3, INK, AMBER);
    // survey scope on the balcony, higher up an antenna ring without a deck: nothing up there promises a way
    k.at(pol(b0 + bs * 0.62) * t(br - 0.32, h, 0.0), |k| { k.rod(Vec3::ZERO, vec3(0.0, 1.15, 0.0), 0.05, 8, INK); k.c(vec3(0.0, 0.0, 0.0), 0.17, 0.13, 0.05, 10, 0.0, INK); k.rod(vec3(-0.24, 1.2, 0.0), vec3(0.3, 1.27, 0.0), 0.075, 10, CORAL); k.rod(vec3(0.3, 1.27, 0.0), vec3(0.38, 1.28, 0.0), 0.095, 10, AMBER) });
    if k.lod < 2 { k.ring(vec3(0.0, 23.1, 0.0), 1.35, 0.045, 24, STEEL); for i in 0..6 { k.at(pol(i as f32 / 6.0 * TAU + 0.3), |k| { k.beam(vec3(0.5, 23.1, 0.0), vec3(1.35, 23.1, 0.0), 0.06, 0.06, 0.0, STEEL); k.rod(vec3(1.35, 22.2, 0.0), vec3(1.35, 24.1, 0.0), 0.05, 6, CREAM) }) } }
    // guys and anchors
    for i in 0..3 { let a = i as f32 / 3.0 * TAU + PI / 3.0; let an = at_ang(a, 7.4, 0.55); k.at(pol(a) * t(7.4, 0.0, 0.0), |k| { k.b(vec3(0.0, 0.15, 0.0), vec3(1.0, 0.9, 1.1), 0.1, CONC); k.sb(vec3(0.0, 0.15, 0.0), vec3(1.0, 0.9, 1.1)); k.br(vec3(-0.15, 0.7, 0.0), vec3(0.16, 0.6, 0.5), 0.03, Quat::from_rotation_z(0.5), INK) }); for y in [22.4, 31.4] { let m = at_ang(a, 0.55, y); k.rod(an + u * 0.2, m, 0.028, 5, DARK); if k.hi() { let q = an.lerp(m, 0.1) + u * 0.18; k.beam(q, q + (m - an) * 0.05, 0.09, 0.09, 0.0, AMBER) } } }
    // dishes, panels, beacon
    for (y, a, d) in [(17.0, 0.5, 0.85), (19.0, 2.7, 0.65), (24.9, 4.4, 0.75), (27.0, 1.2, 0.5f32)] { k.at(pol(a) * t(0.7, y, 0.0), |k| { k.rod(Vec3::ZERO, vec3(0.45, 0.0, 0.0), 0.07, 8, STEEL); k.at(t(0.45, 0.0, 0.0) * rz(-PI * 0.5), |k| { k.lathe(Vec3::ZERO, &[(0.0, -0.02), (d * 0.6, 0.04), (d, 0.26), (d + 0.03, 0.4)], 20, CREAM); k.lathe(Vec3::ZERO, &[(d + 0.03, 0.4), (d * 0.92, 0.42), (d * 0.5, 0.3), (0.0, 0.24)], 20, CREAM.k(0.85)); k.c(vec3(0.0, 0.2, 0.0), 0.05, 0.05, 0.35, 6, 0.0, INK); k.c(vec3(0.0, 0.5, 0.0), 0.1, 0.07, 0.1, 8, 0.0, CORAL) }) }) }
    for i in 0..3 { k.at(pol(i as f32 / 3.0 * TAU + PI / 2.0) * t(0.72, 29.7, 0.0), |k| { k.b(vec3(0.16, 0.0, 0.0), vec3(0.16, 2.0, 0.34), 0.03, CREAM); k.b(vec3(0.0, 0.6, 0.0), vec3(0.3, 0.06, 0.06), 0.0, STEEL); k.b(vec3(0.0, -0.6, 0.0), vec3(0.3, 0.06, 0.06), 0.0, STEEL) }) }
    k.c(vec3(0.0, 32.25, 0.0), 0.7, 0.6, 0.16, 12, 0.03, INK); k.rod(vec3(0.0, 32.3, 0.0), vec3(0.0, 35.0, 0.0), 0.05, 7, CREAM); k.c(vec3(0.3, 32.4, 0.0), 0.12, 0.12, 0.34, 10, 0.03, s(Mat::Emissive, 0xFF6B4A).glow(120)); for y in [33.2, 33.8, 34.4] { k.b(vec3(0.0, y, 0.0), vec3(0.9 - (y - 33.2) * 0.4, 0.05, 0.05), 0.0, CREAM) }
    // equipment hut
    k.at(t(3.5, 0.0, 0.0), |k| { k.b(vec3(0.0, 0.0, 0.0), vec3(3.5, 0.5, 2.9), 0.06, CONC); k.b(vec3(0.0, 1.45, 0.0), vec3(3.1, 2.5, 2.5), 0.05, s(Mat::Siding, 0xF1ECE0)); k.sb(vec3(0.0, 1.35, 0.0), vec3(3.1, 2.8, 2.5)); k.beam(vec3(0.0, 2.72, 1.6), vec3(0.0, 3.05, -1.7), 3.6, 0.16, 0.03, TEAL.mat(Mat::Corrugated)); k.sramp(vec3(0.0, 2.8, 1.6), vec3(0.0, 3.13, -1.7), 3.6, 0.3); k.sb(vec3(0.0, 0.0, 0.0), vec3(3.5, 0.5, 2.9));
        k.b(vec3(-0.7, 1.25, -1.27), vec3(1.15, 2.1, 0.12), 0.02, INK); k.ex(&clipped(0.95, 1.95, 0.2), 0.08, 0.015, t(-0.7, 1.24, -1.32), CORAL); k.ball(vec3(-0.38, 1.2, -1.4), 0.045, 8, AMBER); for j in 0..5 { k.br(vec3(0.75, 1.6 + j as f32 * 0.14, -1.28), vec3(1.0, 0.1, 0.05), 0.0, Quat::from_rotation_x(0.5), STEEL) } k.mark(vec3(0.75, 1.0, -1.26), 0.5, 0.03, INK); plate(k, vec3(-1.4, 1.95, -1.27), "R 35"); k.b(vec3(0.6, 3.25, 0.3), vec3(1.0, 0.6, 0.8), 0.06, STEEL); k.sb(vec3(0.6, 3.2, 0.3), vec3(1.0, 0.7, 0.8)); k.pipe(&[vec3(-1.6, 1.6, 0.4), vec3(-1.95, 1.6, 0.4), vec3(-1.95, 0.35, 0.4), vec3(-3.0, 0.35, 0.2)], 0.2, 0.06, 8, INK); k.b(vec3(1.62, 1.0, 0.2), vec3(0.2, 1.0, 0.7), 0.03, STEEL) });
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::math::Rng;
    use pal_core::phys::*;
    fn shapes(n: &str) -> Vec<Shape> { super::super::all().into_iter().find(|p| p.name == n).map(|p| super::super::build(p).1).unwrap_or_default() }
    /// Follow a route the way pal_move does: feet on the surface below (step 0.5), body capsule from step height up must stay clear.
    fn walk(n: &str, pts: &[Vec3]) { walk_at(n, pts, 1.0) }
    fn walk_at(n: &str, pts: &[Vec3], sc: f32) { let mut steep = 0;
        let mut w = PhysWorld::new(HeightField::flat(65, 4.0, 0.0)); w.add_all(&shapes(n), Vec3::ZERO, Quat::IDENTITY, sc, Owner::Object(0)); let mut y = pts[0].y; let mut c = vec![];
        for s in pts.windows(2) { let l = s[0].distance(s[1]); for i in 0..=(l / 0.08) as usize { let p = s[0].lerp(s[1], (i as f32 * 0.08 / l).min(1.0)); let h = w.raycast(vec3(p.x, y + 0.5, p.z), -Vec3::Y, 2.0, |_| false).unwrap_or_else(|| panic!("{n}: nothing underfoot at {p}")); assert!((h.pos.y - y).abs() < 0.5, "{n}: step from {y} to {} at {p}", h.pos.y); steep = if h.nrm.y > 0.64 { 0 } else { steep + 1 }; assert!(steep < 2, "{n}: too steep at {p}"); y = h.pos.y; // one sample may meet the end face of the next ramp piece; the controller steps over that
            w.capsule_contacts(vec3(p.x, y + 0.88, p.z), vec3(p.x, y + 1.44, p.z), 0.38, &mut c, |_| false); if let Some(x) = c.iter().find(|x| x.depth > 0.07) { panic!("{n}: body blocked at {p} (feet {y}): {x:?}") } } }
        let e = pts[pts.len() - 1]; assert!((y - e.y).abs() < 0.4, "{n}: ended at {y}, wanted {}", e.y);
    }
    #[test] fn climb_lighthouse() { let (a0, sp) = (-PI / 3.0, 3.0 * PI); let mut p = vec![at_ang(a0 - 0.12, 4.15, 0.0)]; for i in 1..=120 { let f = i as f32 / 120.0; let y = f * 20.0; let r = lerp(3.25, 2.3, ((y - 1.4) / 17.8f32).clamp(0.0, 1.0)); p.push(at_ang(a0 + sp * f, r + if y < 1.5 { 0.22 } else { 0.06 } + 0.72, y)) } for i in 1..=20 { p.push(at_ang(a0 + sp + i as f32 * 0.24, 3.0, 20.0)) } walk("lighthouse", &p) }
    #[test] fn climb_clock_tower() { let c = 1.75; let mut p = vec![vec3(0.0, 0.0, -5.0), vec3(0.0, 0.08, -3.2), vec3(0.0, 0.0, -1.7), vec3(-c, 0.0, -c)]; for (i, q) in [(-c, c), (c, c), (c, -c), (-c, -c), (-c, c), (c, c)].iter().enumerate() { p.push(vec3(q.0, (i + 1) as f32 * 2.4, q.1)) } p.pop(); p.push(vec3(1.22, 14.4, c)); p.push(vec3(1.38, 14.4, 1.4)); p.push(vec3(1.6, 14.4, 0.6)); p.push(vec3(1.4, 14.4, -1.6)); p.push(vec3(0.0, 14.4, -1.6)); walk("clock_tower", &p) }
    #[test] fn climb_water_tower() { let mut p = vec![vec3(4.75, 0.0, -3.4), vec3(4.75, 0.0, -2.6), vec3(4.75, 4.6, 4.1), vec3(4.75, 4.6, 4.75), vec3(4.1, 4.6, 4.75), vec3(-2.75, 9.2, 4.75), vec3(-3.6, 9.2, 4.6), vec3(-3.2, 9.2, 3.4), vec3(-2.75, 9.2, 2.55)]; for i in 0..10 { p.push(at_ang(2.4 + 0.5 + i as f32 * 0.5, 3.65, 9.2)) } walk("water_tower", &p) }
    #[test] fn climb_crane() { walk("crane", &[vec3(5.05, 0.0, 3.6), vec3(5.05, 0.0, 2.9), vec3(5.05, 4.3, -2.4), vec3(5.05, 4.3, -3.0), vec3(6.2, 4.3, -3.0), vec3(6.2, 4.3, -2.4), vec3(6.2, 8.6, 2.9), vec3(6.1, 8.6, 3.5), vec3(3.4, 8.6, 3.5), vec3(3.3, 8.6, -3.4), vec3(0.0, 8.6, -3.0), vec3(0.0, 8.62, -3.1), vec3(0.0, 25.3, -22.9), vec3(0.0, 25.3, -23.6)]) }
    /// The island has masts at 0.55, 0.7, 0.9 and full size: the player stays the same size, so the smallest is the narrow one.
    #[test] fn climb_radio_mast() { for sc in [0.55f32, 0.7, 0.9, 1.0] { let (h, r) = (MAST_DECK, 1.655); let mut p = vec![vec3(0.9, 0.0, 3.6), at_ang(MAST_A0 - 0.1, r, 0.0)]; for i in 1..=160 { let f = i as f32 / 160.0; p.push(at_ang(MAST_A0 + MAST_SPAN * f, r, h * f)) } for i in 1..=12 { p.push(at_ang(MAST_A0 + MAST_SPAN + (MAST_BALCONY - 0.5) * i as f32 / 12.0, 1.8, h)) } let p: Vec<Vec3> = p.iter().map(|q| *q * sc).collect(); walk_at("radio_mast", &p, sc) } }
    /// The renderer culls back faces: rays from outside must meet front faces.
    #[test] fn faces_point_outward() { let mut fails = vec![]; for q in PROPS.iter().chain(super::super::site::PROPS) { for (lod, (m, _)) in super::super::build(q).0.iter().enumerate() { let bvh = TriBvh::new(m); let (a, b) = m.bounds(); let c = (a + b) * 0.5; let mut g = Rng::new(5); let (mut hit, mut bad) = (0usize, vec![]);
        for _ in 0..8000 { let mut d = g.on_sphere(); d.y = -d.y.abs(); let p = c + (b - a) * 0.5 * vec3(g.range(-1., 1.), g.range(-1., 1.), g.range(-1., 1.)); let o = p - d * 80.0; if let Some((dist, i)) = bvh.hit_tri(o, d, 200.0) { let t = &m.idx[i as usize * 3..][..3]; if Mat::from_u8(m.verts[t[0] as usize].mat).info().flags & material::M_CUTOUT != 0 { continue } hit += 1; let w = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (w[1] - w[0]).cross(w[2] - w[0]).dot(d) > 0.0 { bad.push((o + d * dist, m.verts[t[0] as usize].col)) } } }
        if bad.len() > 9 && bad.len() * 150 > hit { fails.push(format!("{} lod{lod}: {} of {hit}, e.g. {:?}", q.name, bad.len(), &bad[..bad.len().min(4)])) } } } assert!(fails.is_empty(), "back faces visible:\n{}", fails.join("\n")) }
}
