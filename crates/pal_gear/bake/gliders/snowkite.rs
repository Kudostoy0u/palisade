//! SNOWKITE: storm cloth in ink and off-white with taped seams, orange end panels, varnished ash, posts striped like ranging poles; hoar frost on every
//! edge that met the wind. Second colouring, Trig: sand and slate, coral panels, blown sand where the frost was.
use super::*;
use pal_gear::gliders::snowkite as m;
pub fn recipe() -> Recipe { Recipe { glider: &m::GLIDER, look, density, grain } }
fn is(p: &PaintPart, q: pal_gear::tk::Pt) -> bool { p.col == q.col && p.mat == q.mat }
fn density(p: &PaintPart) -> f32 { if p.mat == Mat::Leather { 1.9 } else if is(p, m::PLATE) { 1.8 } else if is(p, m::CORD) || is(p, m::TARRED) { 1.3 } else if p.mat == Mat::Fabric { 1.0 } else { 1.2 } }
fn grain(p: &PaintPart) -> Vec3 { if is(p, m::POST) { Vec3::Y } else if p.mat == Mat::WoodPainted { Vec3::X } else { Vec3::Z } }

/// Where a point lies on the cloth.
struct Spot { /// cell and deck (1 = upper)
    cell: usize, deck: usize, /// 0 left .. 1 right end of the cell; metres aft of its front edge
    u: f32, d: f32, /// band 0 front, 1 rear; metres from its front and its rear edge
    band: usize, hem: [f32; 2] }
fn spot(p: Vec3) -> Spot {
    let q = m::local(p); let mut b = (f32::MAX, 0, 0);
    for (i, c) in m::CELLS.iter().enumerate() { let d = q.z - c.d; let side = (c.x(0.0, d) - q.x).max(q.x - c.x(1.0, d)).max(0.0); for k in 0..2 { let e = side * 3.0 + (q.y - c.h - k as f32 * m::H).abs(); if e < b.0 { b = (e, i, k) } } }
    let c = &m::CELLS[b.1]; let d = q.z - c.d; let u = saturate((q.x - c.x(0.0, d)) / (c.x(1.0, d) - c.x(0.0, d)).max(0.1)); let band = (d > m::D * 0.5) as usize; let (d0, d1) = m::BANDS[band];
    let hollow = 0.016 * ((u * m::BAYS as f32).fract() * std::f32::consts::PI).sin().max(0.0); Spot { cell: b.1, deck: b.2, u, d, band, hem: [d - d0 - hollow, d1 - hollow - d] }
}
/// Nearest seam of a band: hems front and rear, the ribs at both ends and in the middle.
fn seam(p: Vec3) -> (f32, f32) { let s = spot(p); let w = m::CELLS[s.cell].x(1.0, s.d) - m::CELLS[s.cell].x(0.0, s.d); let hem = s.hem[0].min(s.hem[1]).max(0.0); let rib = [0.0f32, 0.5, 1.0].iter().map(|r| (s.u - r).abs() * w).fold(f32::MAX, f32::min); if hem < rib { (hem, p.x + 4.0) } else { (rib, s.d + 4.0) } }
/// Nearest seam of a side panel: its four edges.
fn side_seam(p: Vec3) -> (f32, f32) { let q = m::local(p); let mut b = (0.3f32, 0.0); for c in &m::CELLS { let (h, d) = (q.y - c.h, q.z - c.d); if !(-0.03..=m::H + 0.03).contains(&h) { continue } if (q.x - c.x(0.0, d)).abs().min((q.x - c.x(1.0, d)).abs()) > 0.06 { continue } for (d0, d1) in m::BANDS { if d < d0 - 0.02 || d > d1 + 0.02 { continue } let v = h.min(m::H - h).max(0.0); let e = (d - d0).min(d1 - d).max(0.0); b = if v < e { (v, d + 4.0) } else { (e, h + 4.0) } } } b }
/// One of two colours by colouring.
fn pick(s: &Surf, a: u32, b: u32) -> u32 { if s.way == 0 { a } else { b } }
/// Dyes finished cloth of colour `old` again for the second colouring: light and dark of folds, seams and thread stay.
fn redye(l: Look<'static>, old: u32, new: u32) -> Look<'static> { let lum = |c: Vec3| c.dot(vec3(0.30, 0.59, 0.11)); l.with(move |s, o| { if s.way == 0 { return } let k = lum(o.col) / lum(hex(old)).max(0.05); let c = hex(new); o.col = if k < 1.0 { c * lerp(k, 1.0, 0.25) } else { c.lerp(hex(0xFAF1DE), 0.75 * (1.0 - 1.0 / (1.0 + 0.55 * (k - 1.0)))) } }) }
/// Hoar frost: feathers that grew into the wind from an edge `d` metres away.
fn frost(s: &Surf, o: &mut Px, d: f32, reach: f32) {
    let n = fbm3(vec3(s.p.x * 26.0, s.p.y * 9.0, s.p.z * 9.0), 4, 61); let f = fbm3(vec3(s.p.x * 120.0, s.p.y * 40.0, s.p.z * 40.0), 3, 62); let r = reach * (0.35 + 1.3 * n); let k = smoothstep(r, r * 0.35, d) * smoothstep(0.30, 0.55, f + 0.35 * smoothstep(r, 0.0, d));
    over(o, 0.92 * k, pick(s, 0xE9F1F8, 0xF3E4C2), 0.72, 0.0); o.h += 0.0010 * k * f; let sp = smoothstep(0.70, 0.76, fbm3(s.p * 190.0, 2, 63)) * smoothstep(reach * 3.0, reach, d); over(o, 0.55 * sp, pick(s, 0xE9F1F8, 0xF3E4C2), 0.72, 0.0)
}
/// Band cloth. `dark` = ink: pale thread and visible tide marks; off-white: grey-blue shade and soot at the seams.
/// `sand` = the colour in the second colouring, where ink becomes the light cloth and off-white the dark one.
fn band(col: u32, thread: u32, dark: bool, sand: u32) -> Look<'static> {
    redye(sailcloth(col, thread, if dark { 0.55 } else { 0.70 }, seam, |p| { let s = spot(p); smoothstep(0.052, 0.049, s.hem[0].min(s.hem[1])) }), col, sand).with(move |s, o| {
        let t = spot(s.p); let up = s.gn.y > 0.0;
        // corner patches of doubled cloth where the poles pull
        let w = m::CELLS[t.cell].x(1.0, t.d) - m::CELLS[t.cell].x(0.0, t.d); let side = t.u.min(1.0 - t.u) * w; let e = side + t.hem[0].min(t.hem[1]).max(0.0) - 0.115; o.h += 0.0009 * smoothstep(0.002, -0.002, e); let lip = (-(e / 0.003).powi(2)).exp(); o.col = tint(o.col, -0.35 * lip); let st = cov((e + 0.009).abs() - 0.0020, s.px * 0.6); o.col = o.col.lerp(hex(thread), 0.6 * st);
        // folds from years in the bag: faint pale creases across the band
        for x in [0.23f32, 0.77] { let c = (t.u - x).abs() * w; let k = (-(c / 0.004).powi(2)).exp(); o.col = tint(o.col, if dark { 0.22 } else { -0.13 } * k); o.h += 0.0010 * k }
        if up { frost(s, o, t.hem[0].max(0.0), if t.deck == 1 && t.band == 0 { 0.050 } else { 0.020 }) }
        // snow water ran aft and dried
        let run = fbm3(vec3(s.p.x * 38.0, 1.0, t.d * 3.0), 3, 64); o.col = tint(o.col, if dark { 0.24 } else { -0.16 } * smoothstep(0.56, 0.72, run));
        // number of the kite on the right cell, the mark on the middle one: both on the upper rear band, read from behind
        if up && t.deck == 1 && t.band == 1 {
            let c = &m::CELLS[t.cell]; let y = (m::BANDS[1].0 + m::BANDS[1].1) * 0.5 - t.d;
            if t.cell == 2 { let q = vec2(s.p.x - c.x(0.75, t.d) + 0.088, y + 0.0575) / 0.115; stencil_on(o, 0.92 * cov(stencil("14", q, 0.12) * 0.115, s.px * 0.7), pick(s, 0x263A6E, 0xF4E9D0), s.p) }
            if t.cell == 0 { let q = vec2(s.p.x - c.x(0.75, t.d), y) / 0.122; stencil_on(o, 0.92 * cov(mark(q) * 0.122, s.px * 0.7), pick(s, 0xDB5A22, 0xEE7A5E), s.p) }
        }
    })
}
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        _ if is(p, m::INK) => band(0x2B4078, 0xCFD3DC, true, 0xE2B276), _ if is(p, m::PALE) => band(0xEDE8DC, 0x9AA0AE, false, 0x4A5763),
        // sewn in later from the canvas of an old tent, big hand stitches
        _ if is(p, m::MEND) => Look::new([0xC99C56, 0xB9C3C4], 0.88, 0.0).weave(Weave::Twill, 0.008, 1.0).mottle(0.3, 0.06, 4).mottle(0.2, 0.3, 9).light(0.8).with(|s, o| { let (d, a) = seam(s.p); let st = cov((d - 0.020).abs() - 0.010, s.px) * smoothstep(0.30, 0.22, ((a / 0.034).fract() - 0.5).abs()); over(o, 0.9 * st, pick(s, 0xF1E9D8, 0xD8503F), 0.9, 0.0); o.h += 0.0014 * st; let t = spot(s.p); if s.gn.y > 0.0 { frost(s, o, t.hem[0].max(0.0), 0.025) } }).dirt(0x5A3E1C, 0.7),
        _ if is(p, m::ORANGE) => redye(sailcloth(0xE8622A, 0xF6D9B8, 0.80, side_seam, |_| 0.0), 0xE8622A, 0xD8503F).with(|s, o| { let n = fbm3(s.p * 5.0, 3, 71); o.col = o.col.lerp(hex(pick(s, 0xF29A62, 0xE98672)), 0.30 * smoothstep(0.45, 0.70, n)) }),
        _ if is(p, m::TELLTALE) => Look::new([0xEE7434, 0xF2EAD8], 0.84, 0.0).weave(Weave::Plain, 0.006, 0.7).mottle(0.25, 0.08, 3).light(0.8).with(|s, o| {
            // hemmed on both sides, dark in the folds, bleached and frayed towards the free end
            let t = saturate((s.p.z - m::streamer(0.0).z) / m::STREAM); let e = 0.025 - (s.p.x - m::streamer(t).x).abs(); let n = fbm3(s.p * 30.0, 3, 72); o.col = tint(o.col, 0.30 * (t * 10.0 + 0.6).sin() * (0.4 + 0.6 * t)); o.col = o.col.lerp(hex(0xF6C49A), 0.55 * smoothstep(0.35, 1.0, t + 0.5 * (n - 0.5)));
            let hem = smoothstep(0.0085, 0.0075, e); o.h += 0.0008 * hem; o.col = tint(o.col, -0.30 * (-((e - 0.0085) / 0.0016).powi(2)).exp()); let st = cov((e - 0.0055).abs() - 0.0010, s.px * 0.6) * smoothstep(0.30, 0.22, ((t * m::STREAM / 0.012).fract() - 0.5).abs()); o.col = o.col.lerp(hex(0xFBEBD6), 0.8 * st);
            let fray = smoothstep(0.955, 0.985, t + 0.05 * (n - 0.5)); o.col = o.col.lerp(hex(0xF8E3CC), 0.7 * fray) }),
        // needles and grains of ice, blue in the depth
        _ if is(p, m::RIME) => Look::new([0xF1F6FB, 0xEBD6A6], 0.55, 0.0).mottle(0.10, 0.02, 3).light(0.6).with(|s, o| { let n = fbm3(s.p * 150.0, 3, 66); o.h += 0.0022 * n; o.col = o.col.lerp(hex(pick(s, 0xA9C4DE, 0xB98F55)), 0.65 * smoothstep(0.52, 0.34, n)) }).dirt([0x8FB0D0, 0xA07A45], 0.6),
        _ if is(p, m::CORD) => rope(0xE6D9B4, 0x5F4C30), _ if is(p, m::TARRED) => rope(0x6B5236, 0x2C2016), _ if p.mat == Mat::Fabric => redye(webbing(0x2A3A66), 0x2A3A66, 0x55626C),
        // ranging pole: two hands of orange, two of white, paint worn through at the lashings
        _ if is(p, m::POST) => Look::new(0xEDE6D8, 0.44, 0.0).mottle(0.10, 0.10, 3).with(|s, o| { let h = m::local(s.p).y + 0.06; let k = cov(((h / 0.24).fract() - 0.5).abs() * 0.24 - 0.06, s.px * 0.8); over(o, k, pick(s, 0xDD5A24, 0xC23A2E), 0.44, 0.0); let b = noise2(vec2(s.p.x * 300.0, s.p.y * 8.0), 4) - 0.5; o.h += 0.00015 * b; o.rough += 0.1 * b }).light(0.8).chips(0xA9865C, 0.78, 0.0, 0.34, 7).dirt(0x2A211C, 0.8),
        _ if p.mat == Mat::WoodPainted => handled(Look::new(0xC2935C, 0.42, 0.0).timber(0x86592F, 0.75, 4).mottle(0.22, 0.12, 5).light(0.85).chips(0xD9C09A, 0.75, 0.0, 0.10, 6).dirt(0x2A1D14, 0.9), vec![(Vec3::ZERO, 0.12)], 0x4A3220, 0.5),
        // enamel plate with the number of the station; the cups are the same enamel
        _ if is(p, m::PLATE) => Look::new(0xF0EADC, 0.30, 0.0).mottle(0.10, 0.05, 3).light(0.7).with(|s, o| { let c = { let q = m::local(s.p) - m::SIGN; vec2(q.x, q.y) }; if c.x.abs() > 0.14 || c.y.abs() > 0.09 { return }
            let f = (c.x.abs() - 0.114).max(c.y.abs() - 0.054).abs() - 0.0028; stencil_on(o, 0.95 * cov(f, s.px * 0.7), 0x263A6E, s.p); if s.gn.z.abs() < 0.6 { return } let q = vec2(c.x * s.gn.z.signum() + 0.090, c.y + 0.031) / 0.062; stencil_on(o, 0.95 * cov(stencil("P-14", q, 0.10) * 0.062, s.px * 0.7), 0x263A6E, s.p) }).chips(0x5A3A26, 0.85, 0.2, 0.34, 6).dirt(0x3A2A20, 0.6),
        c if p.mat == Mat::MetalPainted => Look::new(if c == 0xE9662C { [0xE4602A, 0xC23A2E] } else { [c, c] }, 0.32, 0.0).mottle(0.12, 0.05, 3).light(0.7).chips(0x5A3A26, 0.85, 0.2, 0.32, 6).dirt(0x3A2A20, 0.6),
        _ if p.mat == Mat::Leather => leather(0x74482F), _ if p.mat == Mat::MetalBare => brass(),
        _ => rusty(Look::new(0x6B737D, 0.42, 0.8).mottle(0.3, 0.03, 5).light(0.7).dirt(0x1C1815, 0.8), 0.5, 13),
    }
}
