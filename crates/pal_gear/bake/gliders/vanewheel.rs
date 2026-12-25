//! VANEWHEEL: galvanised sheet with zinc flowers and rust running outwards from every rivet, old enamel, oily cast iron.
use super::*;
use pal_gear::gliders::vanewheel as m;
use pal_gear::tk::Pt;
pub fn recipe() -> Recipe { Recipe { glider: &m::GLIDER, look, density, grain } }
const METALS: [Pt; 6] = [m::ZINC, m::ZINC_D, m::ZINC_L, m::BRASS, m::COPPER, m::STEEL]; const PAINTS: [Pt; 4] = [m::AMBER, m::PLATE, m::CREAM, m::EMBER]; const IRONS: [Pt; 2] = [m::IRON, m::CAST];
/// The paint of a part: small parts may carry the colour of their worn edges, so the nearest one of the same material counts.
fn paint_of(p: &PaintPart) -> Option<u32> { let list: &[Pt] = match p.mat { Mat::MetalBare => &METALS, Mat::MetalPainted => &PAINTS, Mat::GunMetal => &IRONS, _ => return None }; list.iter().min_by(|a, b| hex(a.col).distance(hex(p.col)).total_cmp(&hex(b.col).distance(hex(p.col)))).map(|q| q.col) }
fn density(p: &PaintPart) -> f32 { match paint_of(p) { Some(c) if c == m::PLATE.col || c == m::CREAM.col => 1.35, Some(c) if c == m::AMBER.col => 1.15, Some(c) if c == m::EMBER.col => 1.5, Some(c) if c == m::IRON.col => 0.9, Some(c) if c == m::CAST.col => 1.3, Some(_) if p.mat == Mat::MetalBare => 1.05, _ if p.mat == Mat::Leather => 1.9, _ => 1.4 } }
fn grain(p: &PaintPart) -> Vec3 { if paint_of(p) == Some(m::CREAM.col) { Vec3::Z } else { Vec3::X } }

/// What every sheet of a wheel gets: pressed beads, rivets along the spoke, rust thrown outwards by the turning, grease near the hub, bright edges.
/// `under` is the colour below the finish, shown at rivets and edges.
fn sheet(l: Look<'static>, under: u32, rust: f32) -> Look<'static> {
    l.with(move |s, o| {
        let (side, i, r, x) = m::vane_at(s.p); if !(0.20..0.83).contains(&r) { return } let id = i as f32 * 3.7 + side * 11.0; let w = m::chord(r); let v = x / w + m::AHEAD;
        // every sheet has its own age; streaks run from the hub outwards
        o.col = tint(o.col, 0.16 * (noise2(vec2(id, 4.5), 3) - 0.5)); let run = fbm3(vec3(x * 46.0, r * 3.2, id), 4, 17) - 0.5; o.col = tint(o.col, 0.42 * run); o.rough += 0.20 * run;
        // two pressed beads stiffen the sheet
        for at in [0.13f32, 0.74] { let d = (v - at) * w; if r > 0.31 && r < 0.70 { let end = smoothstep(0.31, 0.33, r) * smoothstep(0.70, 0.68, r); let b = (-(d / 0.0062).powi(2)).exp() * end; let foot = (-((d.abs() - 0.0125) / 0.0050).powi(2)).exp() * end; o.h += 0.0030 * b; o.col = tint(o.col, 0.26 * b - 0.34 * foot); o.ao *= 1.0 - 0.25 * foot } }
        // rivets on the spoke and at the hoop, each with a washer, a dark ring and its own run of rust
        for (rr, xx) in [(0.268f32, 0.0f32), (0.350, 0.0), (0.450, 0.0), (0.545, 0.0), (0.640, 0.0), (0.724, -0.026), (0.724, 0.030)] {
            let q = vec2(r - rr, x - xx); let d = q.length(); let n = fbm3(vec3(q.x * 26.0, q.y * 120.0, id + rr * 40.0), 3, 7);
            // one die per rivet: half of them never bled, the others differ in length, width and slant
            let dice = |k: u32| pal_core::math::hash2(i as i32 * 2 + (side > 0.0) as i32, (rr * 1000.0 + xx * 9000.0) as i32, k);
            if q.x > -0.004 { let own = dice(3); let slant = q.y - q.x * 0.9 * (dice(5) - 0.5); let k = rust * smoothstep(0.52, 0.80, own) * smoothstep(0.02 + 0.15 * own * own, 0.0, q.x) * (-(slant / (0.005 + 0.004 * dice(7) + 0.05 * q.x)).powi(2)).exp() * smoothstep(0.32, 0.62, n); over(o, 0.85 * k, 0x8E4A29, 0.88, 0.0) }
            let head = cov(d - 0.0088, s.px * 0.8); let ring = (-((d - 0.0115) / 0.0034).powi(2)).exp(); o.col = tint(o.col, -0.50 * ring); o.ao *= 1.0 - 0.35 * ring; o.h += 0.0020 * (1.0 - (d / 0.0095).powi(2)).max(0.0).sqrt(); over(o, 0.85 * head, 0x8D9398, 0.42, 0.75) }
        // grease and soot thrown from the hub, thickest where the sheet is narrow
        let g = fbm3(vec3(x * 30.0, r * 9.0, id), 3, 23); over(o, 0.80 * smoothstep(0.42, 0.24, r + 0.12 * (g - 0.5)), 0x2E2925, 0.52, 0.1);
        // bitten edges: finish gone, rust behind it
        let e = (v * w).min((1.0 - v) * w).min(m::REACH - r).max(0.0); let n = fbm3(s.p * 38.0, 4, 41); let bite = smoothstep(0.026, 0.002, e) * smoothstep(0.44, 0.60, n); over(o, 0.90 * bite * rust, 0x7E4327, 0.90, 0.0); over(o, smoothstep(0.0075, 0.0025, e) * smoothstep(0.40, 0.52, n), under, 0.45, 0.6);
        // the lee side never sees the sun
        o.col = tint(o.col, -0.16 * smoothstep(0.1, -0.4, s.gn.y));
    }).dirt(0x2A2624, 0.7)
}
/// Zinc coating: crystals like frost flowers, whitish bloom.
fn zinc(col: u32, seed: u32) -> Look<'static> { sheet(Look::new(col, 0.52, 0.42).mottle(0.22, 0.16, seed).with(move |s, o| { let q = vec2(s.p.x + s.p.y * 0.31, s.p.z - s.p.y * 0.47) / 0.030; let (a, b, id) = worley2(q, seed); let k = (id - 0.5) * 0.17 - 0.05 * smoothstep(0.10, 0.0, b - a); o.col = tint(o.col, k); o.rough -= 0.14 * (id - 0.5); let n = fbm3(s.p * 7.0, 4, seed + 3); over(o, 0.42 * smoothstep(0.52, 0.72, n), 0xC9CFCC, 0.74, 0.15) }).light(0.8), 0xD3D8D8, 0.85) }
/// Old enamel or machine paint: brush, drift, chips to cream primer, then to iron.
fn enamel(col: u32, seed: u32) -> Look<'static> { Look::new(col, 0.44, 0.0).mottle(0.24, 0.18, seed).with(|s, o| { let b = fbm3(s.p * 60.0, 3, 9) - 0.5; o.h += 0.00020 * b; o.rough += 0.18 * b; o.col = tint(o.col, 0.10 * b) }).light(0.8).chips(0xE8DCC2, 0.60, 0.0, 0.32, seed + 5).chips(0x6A5146, 0.80, 0.2, 0.22, seed + 6) }
/// Sheet cut from an old plate: plain red, only its old screw hole tells.
fn plate(l: Look<'static>) -> Look<'static> { l.with(|s, o| { let (_, _, r, x) = m::vane_at(s.p); if s.gn.y < 0.1 { return } let d = vec2(r - 0.665, x + m::AHEAD * m::chord(r) - 0.215).length(); over(o, cov(d - 0.0085, s.px * 0.7), 0x2A211C, 0.9, 0.0) }) }
/// Tail: ranging band 3:1:1 at the free end, number and mark in front of it, brush strokes along the wind.
fn tail_sheet() -> Look<'static> {
    enamel(0xE9DDC3, 9).with(|s, o| { let flat = m::tail_flat(); let (p, n) = (flat.transform_point3(s.p), flat.transform_vector3(s.gn)); let z = p.z; let band = |a: f32, b: f32| cov((z - (a + b) * 0.5).abs() - (b - a) * 0.5, s.px * 0.8); stencil_on(o, 0.97 * band(0.905, 1.02), 0xC04E30, s.p); stencil_on(o, 0.97 * band(0.832, 0.870), 0x27324F, s.p); if n.x.abs() < 0.6 { return }
        // reads from both sides; the shaft of the frame at z 0.62 stays free
        let way = -n.x.signum(); let x = (z - 0.745) * way; stencil_on(o, 0.95 * cov(mark(vec2(x / 0.140, (p.y - 1.632) / 0.140)) * 0.140, s.px * 0.7), 0x27324F, s.p)
    }).streaks(0x7A4A30, 0.35, 12).with(|s, o| { let n = fbm3(vec3(s.p.x * 5.0, s.p.y * 34.0, s.p.z * 5.0), 4, 6); over(o, 0.35 * smoothstep(0.56, 0.72, n), 0xB79A72, 0.75, 0.0) }).dirt(0x2A211C, 0.85)
}
fn forged(col: u32, rust: f32) -> Look<'static> { Look::new(col, 0.62, 0.30).mottle(0.30, 0.10, 5).light(0.75).with(move |s, o| { let n = fbm3(s.p * 5.0, 4, 27); let f = fbm3(s.p * 90.0, 3, 28); over(o, rust * (0.16 + 0.44 * smoothstep(0.42, 0.72, n) + 0.55 * saturate(1.0 - s.ao)) * (0.6 + 0.8 * f), 0x74432C, 0.90, 0.0); over(o, 0.55 * rust * smoothstep(0.66, 0.74, fbm3(s.p * 30.0, 4, 13)), 0x9A5531, 0.92, 0.0) }).chips(0x7E8184, 0.45, 0.80, 0.10, 6).dirt(0x1B1714, 0.8) }
/// Rough cast skin, thinned grey paint, oil that weeps out of the joint and holds the dust.
fn cast(col: u32) -> Look<'static> {
    Look::new(col, 0.70, 0.35).mottle(0.30, 0.09, 4).grain(0.0045, 0.8, 19).light(0.85).chips(0xA9ADAE, 0.45, 0.8, 0.34, 8).with(|s, o| { if s.p.x.abs() < 0.21 { let y = 1.518 - s.p.y; let a = s.p.x * 55.0 + s.p.z * 47.0; let n = noise2(vec2(a, s.p.y * 3.0), 5) * noise2(vec2(a * 2.7, s.p.y * 6.0), 6); over(o, 0.85 * smoothstep(0.0, 0.02, y) * smoothstep(0.16, 0.0, y) * smoothstep(0.16, 0.42, n), 0x1F1A18, 0.26, 0.1) } let r = fbm3(s.p * 26.0, 4, 33); over(o, 0.55 * smoothstep(0.56, 0.72, r + 0.25 * (1.0 - s.ao)), 0x7A4730, 0.9, 0.0) }).dirt(0x211C1A, 0.95)
}
fn look(p: &PaintPart) -> Look<'static> {
    match paint_of(p) {
        Some(c) if c == m::ZINC.col => zinc(0x98A09F, 3), Some(c) if c == m::ZINC_D.col => zinc(0x71797C, 5), Some(c) if c == m::ZINC_L.col => zinc(0xC0C3BD, 8),
        Some(c) if c == m::AMBER.col => sheet(enamel(0xDF9C36, 4), 0x6A5146, 0.75), Some(c) if c == m::PLATE.col => sheet(plate(enamel(0xE2603F, 6)), 0xE8DCC2, 0.45), Some(c) if c == m::CREAM.col => tail_sheet(),
        Some(c) if c == m::EMBER.col => enamel(0xB0472C, 7).with(|s, o| { let n = fbm3(s.p * 30.0, 4, 3); over(o, 0.5 * smoothstep(0.50, 0.70, n) * smoothstep(0.75, 0.45, s.ao), 0x241C19, 0.4, 0.1) }).dirt(0x231A17, 0.95),
        Some(c) if c == m::IRON.col => forged(0x37393F, 0.80), Some(c) if c == m::CAST.col => cast(0x5B5C5F), Some(c) if c == m::BRASS.col => brass(),
        Some(c) if c == m::COPPER.col => Look::new(0xB0623A, 0.38, 0.92).mottle(0.35, 0.04, 8).hammered(0.018, 0.0004, 5).light(0.8).with(|s, o| { let n = fbm3(s.p * 34.0, 4, 12); over(o, 0.55 * smoothstep(0.54, 0.74, n + 0.35 * (1.0 - s.ao)), 0x4C7A6C, 0.78, 0.1) }).dirt(0x2A1610, 0.85),
        Some(_) => rusty(Look::new(if p.col == 0x6F757C { 0x767C83 } else { 0xA5A7A5 }, 0.40, 0.90).mottle(0.3, 0.03, 5).brushed(0.7, 4).light(0.8).dirt(0x241F1C, 0.85), 0.55, 13),
        None if p.mat == Mat::Leather => leather(0x6B3F2B), None if p.col == m::ROPE.col => rope(0xCDBB8E, 0x54432C), None if p.col == m::TARRED.col => rope(0x5F4630, 0x2A1F16), None => webbing(if hex(p.col).x > 0.5 { 0xD08433 } else { 0x40363A }),
    }
}
