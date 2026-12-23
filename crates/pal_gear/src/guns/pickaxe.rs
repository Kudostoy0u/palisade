//! HAGSTANE "Tidebreaker" salvage maul-pick. A cast amber head holds a broad forged pry blade in bolted jaws; behind it a blunt maul rides on two
//! guide rods against a coil spring, so the tool kicks twice per blow; a keeper pawl on the right flank locks the maul for prying.
//! Every part is ONE distance field: the game mesh (`low`) and the dense sculpt for pal_bake (`high`) are meshed from the same shape.
//! Field space: x right, y up from the palm, z = FORWARD (world z = -f). The haft runs along +Y through the palm; the maul (mesh +Z) strikes and the blade trails: the
//! animator turns the tool half a turn about its haft, so do not rotate the mesh. `muzzle` is the centre of the maul face.
use super::*;
use pal_core::math::{fbm3, sdf::*};
use pal_core::mesh::{rgb, sdf_mesh, mix_rgb};
use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

/// Head centre above the palm, blade tip and maul face distances, foot of the haft.
const HEAD: f32 = 0.432; const TIP: f32 = 0.325; const MAUL: f32 = 0.264; const FOOT: f32 = -0.222;
/// The head fields are drawn at forged size and scaled up about the head centre.
const BIG: f32 = 1.13;
fn up(p: Vec3) -> Vec3 { let c = vec3(0.0, HEAD, 0.0); c + (p - c) / BIG }
/// Blade droop at the tip.
const DROOP: f32 = 0.090;
pub const S: Sockets = Sockets { muzzle: g(0.0, HEAD, -MAUL * BIG), left_hand: g(0.0, -0.15, sweep(-0.15)), eject: g(0.0, HEAD, 0.0), mag: g(0.0, HEAD, 0.0), sight: g(0.0, HEAD + 0.078 * BIG, 0.0) };

/// One bakeable part: game mesh, dense sculpt of the same shape, material family for the painter.
pub struct SculptPart { pub name: &'static str, pub low: MeshData, pub high: MeshData, pub kind: &'static str }

/// Forward sweep of the haft axis: straight through the palm and the head, kicked forward at the foot.
const fn sweep(y: f32) -> f32 { if y < -0.055 { let d = y + 0.055; 0.95 * d * d } else { 0.0 } }

// ---------- paints (Art director: worn amber, never lemon) ----------
const AMBER_CAST: u32 = 0xC98422; const FORGED: u32 = 0x4E5963; const EDGE_ST: u32 = 0xA7B1B5; const IRON: u32 = 0x3B3F4D; const ASH: u32 = 0x93653B; const STEEL_FIT: u32 = 0x7D878E; const CORAL_PT: u32 = 0xE4603F; const HIDE: u32 = 0x5A3A2C; const CORD: u32 = 0xD9C9A2;

// ---------- field helpers ----------
type V = Vec3;
/// Capped cylinder along an axis (0 x, 1 y, 2 z) with rounded rims.
fn cyl(p: V, c: V, ax: usize, r: f32, h: f32, b: f32) -> f32 { let q = p - c; let (l, a) = match ax { 0 => (vec2(q.y, q.z).length(), q.x), 1 => (vec2(q.x, q.z).length(), q.y), _ => (vec2(q.x, q.y).length(), q.z) }; let d = vec2(l - r + b, a.abs() - h + b); d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0) - b }
/// Hexagonal prism (bolt head) along an axis, across-flats radius `r`.
fn hex(p: V, c: V, ax: usize, r: f32, h: f32) -> f32 { let q = p - c; let (u, a) = match ax { 0 => (vec2(q.y, q.z), q.x), 1 => (vec2(q.x, q.z), q.y), _ => (vec2(q.x, q.y), q.z) }; let u = u.abs(); si((u.x * 0.866 + u.y * 0.5).max(u.y) - r, si(a.abs() - h, u.length() + a.abs() * 0.5 - r * 1.08 - h * 0.5, 0.001), 0.0015) }
/// Planished hammer facets: distance to the nearest jittered cell centre, 0..~0.8.
fn facet(p: V, cell: f32, seed: i32) -> f32 { let q = p / cell; let b = q.floor(); let mut m = 9.0f32; for k in -1..=1 { for j in -1..=1 { for i in -1..=1 { let c = b + vec3(i as f32, j as f32, k as f32); let h = |s: i32| pal_core::math::hash2(c.x as i32 * 57 + c.y as i32, c.z as i32 * 131 + s, seed as u32); m = m.min((c + vec3(h(1), h(2), h(3)) - q).length_squared()); } } } m.sqrt().min(1.0) }
/// Knocks and edge bruises: (centre, radius). Irregular bowls, never deeper than 2.1 mm, so they read as dents and not as drilled holes.
fn knocks(d: f32, p: V, at: &[(V, f32)]) -> f32 { at.iter().fold(d, |d, (c, r)| { let b = sphere(p, *c, *r * 1.5); if b > 0.004 { return d }
    let b = b + 0.45 * r * fbm3(p * (1.1 / r), 2, 29); d + 0.0021 * smoothstep(0.0, r * 0.95, -b) }) }

// ---------- the parts ----------
/// Oval haft radius scale: waist in the palm, shoulder under the head, knob at the foot.
fn haft_k(y: f32) -> f32 { 0.96 + 0.26 * smoothstep(0.11, 0.29, y) + 0.30 * smoothstep(-0.165, FOOT, y) + 0.035 * smoothstep(-0.14, -0.02, y) * (1.0 - smoothstep(-0.02, 0.09, y)) }
fn oval(p: V) -> f32 { let k = haft_k(p.y); let q = vec2(p.x / 0.0196, (p.z - sweep(p.y)) / 0.0240); (q.length() - k) * 0.0196 }
fn haft(p: V, hi: bool) -> f32 {
    let mut d = si(oval(p), (p.y - (HEAD + 0.074 * BIG)).max(FOOT - p.y), 0.006);
    if hi { d += 0.0009 * facet(vec3(p.x, p.y * 0.30, p.z), 0.013, 3) - 0.0004; d = knocks(d, p, &[(vec3(0.029, 0.276, 0.006), 0.0085), (vec3(-0.027, 0.272, 0.012), 0.0070), (vec3(0.004, 0.279, 0.0350), 0.0085), (vec3(-0.012, 0.100, -0.0300), 0.0080)]) }
    d }
/// Leather strap wound as a helix; every turn laps over the one below, so the edge is a real step.
fn wrap(p: V, hi: bool) -> f32 {
    let z = p.z - sweep(p.y); let a = z.atan2(p.x) / TAU; let pitch = 0.0310; let s = (p.y + 0.0016 * (a * TAU * 2.0 + p.y * 40.0).sin()) / pitch - a; let u = s - s.floor(); let turn = s.floor() as i32;
    let lap = smoothstep(0.0, 0.10, u) * (1.0 - 0.55 * u); let thick = 0.0022 + 0.0036 * lap;
    let mut d = si(oval(p) - thick, (p.y + 0.0340).abs() - 0.122, 0.004) * 0.8;
    if hi { d += 0.0005 * fbm3(p * 90.0, 2, 7) + 0.0006 * pal_core::math::hash2(turn, 3, 5); d -= 0.0007 * smoothstep(0.78, 0.90, u) * (1.0 - smoothstep(0.93, 0.99, u)); }
    d }
/// Cord whipping that ties the strap down at both ends, with a knot on the right.
fn cord(p: V, hi: bool) -> f32 {
    let mut d = 1.0f32; let r = 0.0030; for (y0, n) in [(0.0820f32, 5), (-0.1580, 4)] { for i in 0..n { let y = y0 + 0.0052 * i as f32 + 0.0010 * (p.z * 60.0 + i as f32).sin(); let o = oval(vec3(p.x, y0, p.z + sweep(y0) - sweep(p.y))) - 0.0062; d = d.min(vec2(o, p.y - y).length() - r); } }
    let k = vec3(0.0285, 0.0935, -0.004); d = su(d, sphere(p, k, 0.0066), 0.002); d = su(d, capsule(p, k, k + vec3(0.006, -0.026, 0.005), 0.0027), 0.002); d = su(d, capsule(p, k, k + vec3(0.003, -0.034, -0.007), 0.0025), 0.002);
    if hi { d += 0.0005 * ((p.x + p.z) * 900.0 + p.y * 700.0).sin() } d * 0.85 }
/// Ranging band 3:1:1: three enamelled sleeves, slightly proud, chipped at the rims.
const BAND_Y: f32 = 0.118; const BAND_U: f32 = 0.0290;
fn enamel(p: V, hi: bool) -> f32 {
    let mut d = 1.0f32; let mut y = BAND_Y; let mut rim = 1.0f32; for n in [3.0f32, 1.0, 1.0] { let h = n * BAND_U; d = d.min(si(oval(p) - 0.0018, (p.y - y - h * 0.5).abs() - h * 0.5 + 0.0007, 0.0012)); rim = rim.min((p.y - y).abs()).min((p.y - y - h).abs()); y += h }
    // enamel flaked off along the rims, down to the primer step
    if hi { d += 0.0015 * smoothstep(0.02, 0.14, fbm3(p * 85.0, 2, 11)) * (1.0 - smoothstep(0.0020, 0.0075, rim)) } d }
/// The casting: stout wedge, two depth steps on each flank, collar with a lip, gusset webs, spring flange, one clipped corner at the upper rear.
fn casting(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z); let (x, y, f) = (q.x, q.y, q.z); let k = 0.006;
    let side = 0.0410 - 0.11 * (f - 0.030).max(0.0) - 0.05 * (y - 0.030).max(0.0);
    let mut d = si(x - side, si(y - (0.0570 - 0.16 * (f - 0.012).max(0.0)), si(-y - (0.0560 - 0.30 * (f - 0.030).max(0.0)), si(f - 0.1040, -f - 0.0760, k), k), k), k);
    d = si(d, (y - f) * FRAC_1_SQRT_2 - 0.0790, 0.004);
    // depth step 1: wide pocket with its own clipped corner; step 2: deeper slot in front of the pawl boss
    let pocket = |c: Vec2, h: Vec2, cut: f32| { let r = (vec2(f, y) - c).abs() - h; si(r.x.max(r.y), ((y - c.y) - (f - c.x)) * FRAC_1_SQRT_2 - cut, 0.003) };
    d = ss(d, si(pocket(vec2(-0.004, -0.001), vec2(0.0560, 0.0390), 0.052), side - 0.0045 - x, 0.002), 0.003); d = ss(d, si(pocket(vec2(0.0300, -0.001), vec2(0.0150, 0.0240), 0.024), side - 0.0095 - x, 0.002), 0.003);
    d = su(d, cyl(q, vec3(0.034, 0.0, -0.020), 0, 0.0195, 0.0090, 0.002), 0.004);
    // collar, lip, webs
    let r = vec2(p.x * 1.12, f).length(); let col = si(r - lerp(0.0310, 0.0360, saturate((y + 0.130) / 0.08)), (y + 0.0900).abs() - 0.0440, 0.004); d = su(d, col, 0.016); d = su(d, cyl(vec3(p.x * 1.10, y, f), vec3(0.0, -0.1240, 0.0), 1, 0.0365, 0.0085, 0.003), 0.004);
    let web = |s: f32| si(x - 0.0065, si((s * f) * 0.80 + -y * 0.60 - 0.0905, si(-s * f, y + 0.020, 0.003), 0.003), 0.003); d = su(d, web(1.0).min(web(-1.0)), 0.007);
    // twin cast ribs run the load from the body down the collar, either side of the haft pin
    d = su(d, cone(vec3(x, y, f.abs()), vec3(side.min(0.0410) - 0.0030, -0.0480, 0.0290), vec3(0.0265, -0.1130, 0.0195), 0.0068, 0.0048), 0.005);
    // the four stakes (5:7:4:6, cut tops, one rail) cast proud on the front cheek; order runs towards the blade on the right flank and mirrors on the left; relief for the bake only, because the reduced mesh cannot hold it cleanly
    if hi {
        let u = 0.0052; let m = vec2((f - 0.0745) * p.x.signum(), y + 0.0010); let mut mark = si(m.x.abs() - 3.25 * u, (m.y + 0.7 * u).abs() - 0.48 * u, 0.0006);
        for (i, n) in [5.0f32, 7.0, 4.0, 6.0].into_iter().enumerate() { let c = (i as f32 - 1.5) * 1.72 * u; let cut = if i % 2 == 0 { 1.0 } else { -1.0 }; mark = mark.min(((m.x - c).abs() - 0.60 * u).max(-3.5 * u - m.y).max((m.y - (n - 4.0) * u - cut * (m.x - c)) * FRAC_1_SQRT_2)); }
        d = su(d, si(mark, x - side - 0.0024, 0.0010).max(side - 0.004 - x), 0.0012);
    }
    // jaws: lips above and below the blade root, dark gap between; spring flange behind; raised eye on top
    d = su(d, rbox(q, vec3(0.0, 0.0, 0.0950), vec3(0.0355, 0.0370, 0.0130), 0.005), 0.005); d = ss(d, rbox(q, vec3(0.0, 0.003, 0.110), vec3(0.0300, 0.0262, 0.0200), 0.003), 0.002);
    d = su(d, rbox(q, vec3(0.0, 0.0, -0.0800), vec3(0.0460, 0.0430, 0.0060), 0.005), 0.005); d = su(d, cyl(q, vec3(0.0, 0.0560, 0.0), 1, 0.0310, 0.0100, 0.003), 0.007); d = ss(d, cyl(q, vec3(0.0, 0.0670, 0.0), 1, 0.0240, 0.0080, 0.001), 0.002);
    if hi {
        d += 0.0007 * fbm3(p * 55.0, 3, 21) + 0.0003 * facet(p, 0.0075, 5); // sand-cast skin
        d = su(d, si(x - 0.0008, d - 0.0008, 0.0006), 0.0010); // mould parting line
        d = knocks(d, q, &[(vec3(0.046, 0.057, -0.020), 0.0080), (vec3(0.044, -0.060, 0.022), 0.0075), (vec3(0.036, 0.036, 0.112), 0.0080), (vec3(0.050, 0.046, -0.086), 0.0080), (vec3(0.050, -0.030, -0.088), 0.0060), (vec3(0.012, 0.066, 0.034), 0.0080)]);
    } d * 0.9 }
/// Blade centre line and half width at forward distance f.
fn blade_y(f: f32) -> f32 { let t = saturate((f - 0.07) / (TIP - 0.07)); HEAD + 0.004 + 0.013 * (t * PI).sin() - (DROOP + 0.004) * t * t }
fn blade_w(f: f32) -> f32 { let t = saturate((f - 0.07) / (TIP - 0.07)); lerp(0.0275, 0.0240, smoothstep(0.0, 0.30, t)) + 0.0340 * smoothstep(0.28, 1.0, t) }
const WELD: f32 = TIP - 0.048;
/// Half depth: deep at the root, thin at the bit; below, a rolled heel is the fulcrum for prying.
fn blade_h(t: f32, y: f32) -> f32 { let c = (t - 0.34) / 0.17; lerp(0.0225, 0.0056, t.powf(0.72)) + if y < 0.0 { 0.0185 * (-c * c).exp() } else { 0.0 } }
fn blade_body(p: V) -> f32 {
    let (x, y, f) = (p.x.abs(), p.y - blade_y(p.z), p.z); let t = saturate((f - 0.07) / (TIP - 0.07)); let h = blade_h(t, y); let k = 0.0065 * (1.0 - t) + 0.0028;
    let mut d = si(x - blade_w(f), y.abs() - h - 0.0030 * (1.0 - (x / 0.05).powi(2)), k);
    let nt = (TIP - f) / 0.062; if nt < 1.2 { d = ss(d, (x - 0.0150 * (1.0 - nt)) * 0.97, 0.002) }
    d = ss(d, vec2(x, f - (TIP - 0.060)).length() - 0.0085, 0.002); // pry notch with a round root
    let fu = vec2(x, (f - (0.175f32)).abs() - 0.056).max(Vec2::ZERO).length() - 0.0090; ss(d, fu.max(h - 0.0012 - y), 0.003) }
fn blade(p: V, hi: bool) -> f32 {
    let mut d = si(blade_body(p), (p.z - WELD).max(0.0700 - p.z), 0.0015); let x = p.x.abs(); let y = p.y - blade_y(p.z);
    let h = blade_h(saturate((p.z - 0.07) / (TIP - 0.07)), y); let ring = blade_body(p).abs().max((p.z - WELD).abs() - 0.0032); // fire-weld bead at the steel bit
    d = su(d, ring - 0.0012, 0.002).max(x - 0.062).max(y.abs() - h - 0.006);
    if hi { d += 0.0013 * (facet(p, 0.0165, 9) - 0.45); d = knocks(d, p, &[(vec3(0.031, blade_y(0.20) + 0.012, 0.200), 0.0070), (vec3(-0.036, blade_y(0.25) + 0.008, 0.248), 0.0080), (vec3(0.028, blade_y(0.13) - 0.016, 0.135), 0.0060)]); }
    d * 0.8 }
/// Tool-steel bit: same section, ground to a thin bevelled edge, rounded corners.
fn bit(p: V, hi: bool) -> f32 {
    let (x, y, f) = (p.x.abs(), p.y - blade_y(p.z), p.z); let u = TIP - 0.055 * (x * x * 6.0).min(0.02) * 2.0 - f; let wedge = y.abs() - 0.0009 - 0.215 * u.max(0.0);
    let mut d = si(si(blade_body(p), wedge * 0.97, 0.0010), (-u).max(WELD - 0.002 - f), 0.0010); d = si(d, (x + f - TIP) * FRAC_1_SQRT_2 - 0.0345, 0.004);
    if hi { d = knocks(d, p, &[(vec3(0.036, blade_y(TIP) + 0.002, TIP + 0.0030), 0.0050), (vec3(-0.026, blade_y(TIP) - 0.002, TIP + 0.0026), 0.0042), (vec3(-0.049, blade_y(TIP), TIP - 0.012), 0.0050)]); }
    d * 0.8 }
/// Clipped octagon block with a waist and an amber keeper band seat; the pawl stud sits on the right.
fn octo(p: V, h: f32, cut: f32) -> f32 { let q = vec2(p.x, p.y - HEAD); let a = q.abs(); let mut d = si(a.x.max(a.y) - h, (a.x + a.y) * FRAC_1_SQRT_2 - (h * 2.0 - cut) * FRAC_1_SQRT_2, 0.004); d = si(d, (q.x + q.y) * FRAC_1_SQRT_2 - (h * 2.0 - cut * 1.9) * FRAC_1_SQRT_2, 0.004); d }
fn maul(p: V, hi: bool) -> f32 {
    let f = -p.z; let c = (f - 0.202) / 0.038; let mut d = si(octo(p, 0.0560 - 0.0055 * (1.0 - (c * c).min(1.0)), 0.0210), (0.1640 - f).max(f - (MAUL - 0.018)), 0.0045);
    d = su(d, si(octo(p, 0.0430, 0.016), (0.1560 - f).max(f - 0.168), 0.002), 0.003); d = ss(d, (-octo(p, 0.0512, 0.019)).max((f - 0.232).abs() - 0.0022), 0.0015);
    d = su(d, cyl(p, vec3(0.0510, HEAD, -0.196), 0, 0.0085, 0.0130, 0.002), 0.003);
    if hi { d += 0.0009 * (facet(p, 0.0200, 13) - 0.45) + 0.0003 * fbm3(p * 70.0, 2, 4); d = knocks(d, p, &[(vec3(0.058, HEAD + 0.038, -0.168), 0.0085), (vec3(-0.040, HEAD + 0.059, -0.240), 0.0080), (vec3(-0.060, HEAD - 0.022, -0.168), 0.0085)]); }
    d * 0.9 }
/// Striking face: polished, slightly domed, mushroomed lip where years of blows rolled the rim.
fn face(p: V, hi: bool) -> f32 {
    let f = -p.z; let r2 = (p.x * p.x + (p.y - HEAD).powi(2)) / 0.0025; let mut d = si(octo(p, 0.0520, 0.0200), (MAUL - 0.020 - f).max(f - (MAUL - 0.0030 * r2)), 0.0040); d = su(d, si(octo(p, 0.0552, 0.0208), (f - (MAUL - 0.0085)).abs() - 0.0036, 0.0030), 0.003);
    if hi { d += 0.0010 * fbm3(vec3(p.x, p.y, 0.0) * 60.0, 2, 17) * smoothstep(MAUL - 0.012, MAUL - 0.004, f); d = knocks(d, p, &[(vec3(0.020, HEAD + 0.014, -MAUL - 0.0060), 0.0085), (vec3(-0.016, HEAD - 0.022, -MAUL - 0.0055), 0.0075), (vec3(0.057, HEAD - 0.012, -MAUL + 0.006), 0.0060), (vec3(-0.030, HEAD + 0.056, -MAUL + 0.007), 0.0062)]); }
    d * 0.9 }
/// Coil spring between flange and maul, squared off at both ends.
fn spring(p: V, _hi: bool) -> f32 { let q = vec2(p.x, p.y - HEAD); let f = -p.z; let (f0, f1, n) = (0.0850f32, 0.1580f32, 3.4f32); let a = q.y.atan2(q.x) / TAU; let pitch = (f1 - f0) / n; let s = (f - f0) / pitch - a; let e = (s - s.round()) * pitch; let r = vec2(q.length() - 0.0285, e * 0.97).length() - 0.0066; si(r, (f0 - f).max(f - f1), 0.001) * 0.8 }
/// Bright steel fittings: guide rods with nuts, jaw bolts, haft pin, pawl pivot, cap wedge, lower hose clamp, foot ring.
fn fittings(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z); let mut d = cyl(q, vec3(0.0, 0.0, -0.1200), 2, 0.0135, 0.0480, 0.001);
    let f = 0.0700; let top = 0.0575 - 0.16 * (f - 0.012); d = d.min(cyl(q, vec3(0.0150, top, f), 1, 0.0125, 0.0022, 0.0006)).min(hex(q, vec3(0.0150, top + 0.0056, f), 1, 0.0094, 0.0050));
    d = d.min(hex(q, vec3(0.0370, -0.0920, 0.0), 0, 0.0098, 0.0050)).min(cyl(q, vec3(0.0390, -0.0920, 0.0), 0, 0.0052, 0.0072, 0.0015)); // haft pin
    d = d.min(cyl(q, vec3(0.0430, 0.0, -0.0200), 0, 0.0135, 0.0030, 0.0008)); let r = vec3(p.x, q.y, q.z); d = d.min(hex(r, vec3(0.0600, 0.0, -0.0200), 0, 0.0100, 0.0050)).min(cyl(r, vec3(0.0630, 0.0, -0.0200), 0, 0.0048, 0.0058, 0.0012)).min(hex(r, vec3(-0.0470, 0.0, -0.0200), 0, 0.0100, 0.0050));
    d = d.min(rbox(q, vec3(0.0, 0.0740, 0.0), vec3(0.0032 + 0.0014 * saturate((q.y - 0.070) / 0.012), 0.0080, 0.0190), 0.0010)); // wedge driven into the eye
    if hi { d += 0.0002 * facet(p, 0.0060, 31) } d }
/// Hose clamp above the foot with its screw housing, and the hanging ring.
fn rigging(p: V, _hi: bool) -> f32 {
    // hose clamp above the foot, screw housing on the right
    let y = -0.1760; let o = oval(p); let mut d = si((o - 0.0046).max(-(o - 0.0020)), (p.y - y).abs() - 0.0065, 0.0008); d = d.min(rbox(p, vec3(0.0300, y, sweep(y)), vec3(0.0050, 0.0058, 0.0105), 0.0015)).min(hex(p, vec3(0.0305, y, sweep(y) + 0.0135), 2, 0.0052, 0.0040));
    let c = vec3(0.0, FOOT - 0.0330, sweep(FOOT) + 0.0030); d = d.min(torus(p, c, Vec3::X, 0.0185, 0.0043));
    d }
/// Cast foot cap: follows the swept knob, with a drilled lug for the ring.
fn foot(p: V, hi: bool) -> f32 { let o = oval(p); let mut d = si(o - 0.0040, (FOOT - 0.0080 - p.y).max(p.y - (FOOT + 0.0300)), 0.0050); d = su(d, si(o - 0.0068, (p.y - (FOOT + 0.0260)).abs() - 0.0045, 0.0025), 0.003); let c = sweep(FOOT) + 0.003; d = su(d, rbox(p, vec3(0.0, FOOT - 0.0140, c), vec3(0.0065, 0.0130, 0.0120), 0.004), 0.006); d = ss(d, cyl(p, vec3(0.0, FOOT - 0.0180, c), 0, 0.0056, 0.02, 0.0), 0.0015); if hi { d += 0.0006 * fbm3(p * 60.0, 3, 23); d = knocks(d, p, &[(vec3(0.028, FOOT + 0.000, c + 0.010), 0.0075), (vec3(-0.020, FOOT - 0.006, c + 0.024), 0.0080)]) } d * 0.85 }
/// Keeper pawl on the right flank: pivots on the boss, spans the spring, hooks the maul stud; coral thumb tab.
fn pawl(p: V, hi: bool) -> f32 {
    let q = vec2(-p.z, p.y - HEAD); let x = p.x - 0.0545; let seg = |a: Vec2, b: Vec2, ra: f32, rb: f32| { let t = saturate((q - a).dot(b - a) / (b - a).length_squared()); (q - a - (b - a) * t).length() - lerp(ra, rb, t) };
    let mut o = seg(vec2(0.0200, 0.0), vec2(0.0800, 0.0125), 0.0165, 0.0095); o = su(o, seg(vec2(0.0800, 0.0125), vec2(0.1880, 0.0140), 0.0095, 0.0085), 0.004); o = su(o, seg(vec2(0.1920, 0.0140), vec2(0.2110, -0.0040), 0.0085, 0.0060), 0.004); o = ss(o, (q - vec2(0.1960, 0.0)).length() - 0.0096, 0.0015);
    let mut d = si(o, x.abs() - 0.0048, 0.0022); d = ss(d, si(seg(vec2(0.0560, 0.0085), vec2(0.1300, 0.0138), 0.0042, 0.0036), 0.0024 - x, 0.0008), 0.0010); if hi { d += 0.0006 * (facet(p, 0.0120, 41) - 0.45) } d }
fn tab(p: V, _hi: bool) -> f32 { let q = vec3(p.x - 0.0560, p.y - HEAD - 0.0270, -p.z - 0.0990); let mut d = rbox(vec3(q.x, q.y, q.z + q.y * 0.35), Vec3::ZERO, vec3(0.0075, 0.0120, 0.0130), 0.0030); for i in -1..=1 { d = ss(d, vec2(q.y - 0.0125, q.z + 0.0042 - i as f32 * 0.0070).length() - 0.0017, 0.0008) } d }
/// Rarity tag: enamel plate with one clipped corner in the forward pocket on both flanks.
fn tag(p: V, _hi: bool) -> f32 { let q = vec2(p.z - 0.0300, p.y - HEAD + 0.001); let r = q.abs() - vec2(0.0115, 0.0195); si(si(r.x.max(r.y), (q.y - q.x) * FRAC_1_SQRT_2 - 0.0155, 0.001), (p.x.abs() - 0.0325).abs() - 0.0018, 0.0008) }

type Field = fn(Vec3, bool) -> f32;
/// name, kind, paint, wear strength, bounds (min, max) in field space, low cell, target triangles, high cell, field
struct Def { name: &'static str, kind: &'static str, mat: Mat, col: u32, wear: f32, lo: V, hi: V, cell: f32, tris: usize, fine: f32, f: Field }
fn defs() -> Vec<Def> {
    let h = |x: f32, y0: f32, y1: f32, f0: f32, f1: f32| (vec3(-x, y0, f0), vec3(x, y1, f1)); let k = |x: f32, y0: f32, y1: f32, f0: f32, f1: f32| (vec3(-x, HEAD + y0, f0) * vec3(BIG, 1.0, BIG) + vec3(0.0, y0 * (BIG - 1.0), 0.0), vec3(x, HEAD + y1, f1) * vec3(BIG, 1.0, BIG) + vec3(0.0, y1 * (BIG - 1.0), 0.0));
    let d = |name, kind, mat, col, wear, b: (V, V), cell, tris, fine, f: Field| Def { name, kind, mat, col, wear, lo: b.0, hi: b.1, cell, tris, fine, f };
    vec![
        d("haft", "timber", Mat::WoodPainted, ASH, 0.12, h(0.034, FOOT - 0.004, HEAD + 0.090, -0.036, 0.066), 0.0028, 560, 0.0013, haft),
        d("wrap", "leather", Mat::Leather, HIDE, 0.22, h(0.034, -0.160, 0.092, -0.038, 0.048), 0.0018, 1500, 0.0008, wrap),
        d("cord", "cord", Mat::Fabric, CORD, 0.12, h(0.044, -0.166, 0.112, -0.038, 0.048), 0.0014, 1000, 0.0007, cord),
        d("band", "enamel", Mat::MetalPainted, 0xFFFFFF, 0.0, h(0.032, BAND_Y - 0.006, BAND_Y + BAND_U * 5.0 + 0.006, -0.036, 0.036), 0.0018, 420, 0.0009, enamel),
        d("casting", "cast", Mat::MetalPainted, AMBER_CAST, 0.30, k(0.058, -0.142, 0.074, -0.094, 0.116), 0.0020, 2750, 0.0011, |p, q| casting(up(p), q) * BIG),
        d("blade", "forged", Mat::GunMetal, FORGED, 0.30, k(0.066, -0.080, 0.050, 0.064, WELD + 0.008), 0.0021, 1080, 0.0010, |p, q| blade(up(p), q) * BIG),
        d("bit", "steel_edge", Mat::MetalBare, EDGE_ST, 0.15, k(0.066, -0.110, 0.004, WELD - 0.008, TIP + 0.006), 0.0016, 460, 0.0008, |p, q| bit(up(p), q) * BIG),
        d("maul", "forged", Mat::GunMetal, IRON, 0.25, k(0.070, -0.064, 0.064, -MAUL + 0.010, -0.150), 0.0022, 760, 0.0010, |p, q| maul(up(p), q) * BIG),
        d("face", "steel_edge", Mat::MetalBare, EDGE_ST, 0.15, k(0.062, -0.062, 0.062, -MAUL - 0.006, -MAUL + 0.026), 0.0020, 420, 0.0008, |p, q| face(up(p), q) * BIG),
        d("spring", "enamel", Mat::MetalPainted, CORAL_PT, 0.20, k(0.038, -0.038, 0.038, -0.164, -0.080), 0.0018, 900, 0.0008, |p, q| spring(up(p), q) * BIG),
        d("fittings", "steel", Mat::MetalBare, STEEL_FIT, 0.25, k(0.072, -0.110, 0.088, -0.172, 0.090), 0.0017, 1000, 0.0009, |p, q| fittings(up(p), q) * BIG),
        d("rigging", "steel", Mat::MetalBare, STEEL_FIT, 0.25, h(0.040, FOOT - 0.060, -0.164, -0.040, 0.066), 0.0016, 560, 0.0007, rigging),
        d("foot", "cast", Mat::MetalPainted, AMBER_CAST, 0.30, h(0.040, FOOT - 0.034, FOOT + 0.038, -0.018, 0.070), 0.0020, 420, 0.0008, foot),
        d("pawl", "forged", Mat::GunMetal, 0x66717A, 0.30, k(0.064, -0.024, 0.030, -0.222, 0.002), 0.0018, 380, 0.0007, |p, q| pawl(up(p), q) * BIG),
        d("tab", "enamel", Mat::MetalPainted, 0xF1E6CE, 0.20, k(0.068, 0.008, 0.044, -0.120, -0.078), 0.0016, 160, 0.0007, |p, q| tab(up(p), q) * BIG),
        d("tag", "tag", Mat::Plastic, 0xF6F3EC, 0.0, k(0.038, -0.026, 0.022, 0.014, 0.046), 0.0014, 60, 0.0009, |p, q| tag(up(p), q) * BIG),
    ]
}
/// Mesh a field: `cell` 0 = game mesh.
fn mesh(d: &Def, dense: bool) -> MeshData {
    let f = d.f; let w = |p: V| vec3(p.x, p.y, -p.z); let (lo, hi) = (vec3(d.lo.x, d.lo.y, -d.hi.z), vec3(d.hi.x, d.hi.y, -d.lo.z)); let cell = if dense { d.fine } else { d.cell };
    let m = sdf_mesh(lo, hi, cell, |p| f(w(p), dense), |_, _, _| {}); let m = if dense { m } else { m.simplified(d.tris as f32 / m.tris().max(1) as f32, 0.02).smooth_normals(46.0) };
    let mut m = m.paint(d.mat, rgb(d.col)); let hot = mix_rgb(rgb(d.col), [255, 246, 226], d.wear); let band = d.name == "band";
    // unbaked fallback paint: lighter on convex edges, darker in creases, from the curvature of the field itself
    for v in &mut m.verts { let p = w(v.p()); let e = 0.0030; let l = ([Vec3::X, Vec3::Y, Vec3::Z].iter().map(|a| f(p + *a * e, false) + f(p - *a * e, false)).sum::<f32>() - 6.0 * f(p, false)) / e;
        let (base, hot) = if band { let k = (p.y - BAND_Y) / BAND_U; let c = rgb(BAND[if k < 3.0 { 0 } else if k < 4.0 { 1 } else { 2 }].col); (c, mix_rgb(c, [255, 246, 226], d.wear)) } else { (rgb(d.col), hot) };
        let k = smoothstep(0.55, 1.3, l + 0.35 * fbm3(p * 40.0, 2, 5)); let c = mix_rgb(base, hot, k); let s = 1.0 - 0.16 * smoothstep(0.25, 1.0, -l); v.col[..3].copy_from_slice(&c.map(|c| (c as f32 * s) as u8)); v.wind = 0; if d.kind == "tag" { v.flags |= 1 } }
    m
}
/// Dense sculpt plus game mesh for every part; called by pal_bake on the build box (too slow for launch).
pub fn sculpt() -> Vec<SculptPart> { defs().iter().map(|d| SculptPart { name: d.name, low: mesh(d, false), high: mesh(d, true), kind: d.kind }).collect() }
pub fn build() -> Built { use rayon::prelude::*; let mut a = Asm::default(); for m in defs().par_iter().map(|d| (d.name, mesh(d, false))).collect::<Vec<_>>() { if std::env::var_os("PAL_PARTS").is_some() { eprintln!("part {} {}", m.0, m.1.tris()) } a.0.append(&m.1); } finish(a) }

#[cfg(test)]
mod tests {
    use super::*; use pal_core::mesh::TriBvh;
    /// Limits agreed with pal_bake: 8-15k game triangles, 0.3-2 M dense ones, dense surface within 6 mm of the game mesh.
    #[test]
    fn sculpt_fits_the_bake() {
        let t = std::time::Instant::now(); let p = sculpt(); let (mut lo, mut hi) = (0, 0); println!("sculpt {:.1} s", t.elapsed().as_secs_f32());
        for s in &p {
            let bvh = TriBvh::new(&s.low); let step = (s.high.verts.len() / 4000).max(1);
            let far: Vec<f32> = s.high.verts.iter().step_by(step).map(|v| [v.n(), -v.n()].iter().filter_map(|d| bvh.hit(v.p(), *d, 0.02)).fold(0.02f32, f32::min)).collect(); let miss = far.iter().filter(|d| **d > 0.006).count() as f32 / far.len() as f32;
            let (a, b) = (s.low.bounds(), s.high.bounds()); let e = (a.0 - b.0).abs().max((a.1 - b.1).abs()).max_element();
            println!("{:9} {:10} low {:5} high {:7} bounds off {:.1} mm, over 6 mm {:.1} %", s.name, s.kind, s.low.tris(), s.high.tris(), e * 1000.0, miss * 100.0); assert!(!s.low.idx.is_empty() && !s.high.idx.is_empty(), "{} is empty", s.name); assert!(miss < 0.06, "{}: {:.0} % of the dense surface is over 6 mm away", s.name, miss * 100.0); assert!(e < 0.006, "{}: bounds differ {:.1} mm", s.name, e * 1000.0); lo += s.low.tris(); hi += s.high.tris();
        }
        println!("total low {lo} high {hi}"); assert!((8_000..=15_000).contains(&lo), "{lo} game triangles"); assert!((300_000..=2_000_000).contains(&hi), "{hi} dense triangles");
    }
    /// `cargo test --release -p pal_gear --lib sculpt_picture -- --ignored`: close views of the dense sculpt, flat grey so that only form shows.
    #[test]
    #[ignore = "writes shots/pal_gear/pickaxe_sculpt.png"]
    fn sculpt_picture() {
        use pal_preview::*; let mut m = MeshData::new(); for s in sculpt() { m.append(&s.high); } let m = m.map(|v| { v.mat = Mat::GunPolymer as u8; v.col = [178, 172, 164, 255]; v.emis = 0 });
        let mut o = Image::new(1800, 1400); let head = vec3(0.0, HEAD - 0.02, 0.0);
        for (i, (eye, at, fov)) in [(vec3(1.5, 0.35, -0.5), head, 24.0f32), (vec3(0.95, 0.75, 1.15), head, 24.0), (vec3(-0.9, 0.6, -1.2), head, 24.0), (vec3(1.2, 0.10, 0.5), vec3(0.0, -0.02, 0.0), 19.0)].into_iter().enumerate() {
            o.blit(&render(std::slice::from_ref(&m), &Shot { eye: at + eye, target: at, fov_deg: fov, size: (900, 700), ground: false, transparent: false }), (i as u32 % 2) * 900, (i as u32 / 2) * 700); }
        let _ = o.save_png("../../shots/pal_gear/pickaxe_sculpt.png");
    }
}
