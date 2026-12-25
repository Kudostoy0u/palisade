//! GLASSHOUSE: opaque painted glass (sky lying in it, dirt in the laps, blue-green edges, cracks), limewash, white paint that flakes off grey timber, cast iron.
use super::*;
use pal_gear::gliders::glasshouse as m;
use pal_gear::tk::Pt;
pub fn recipe() -> Recipe { Recipe { glider: &m::GLIDER, look, density, grain } }
const GLASSES: [Pt; 4] = [m::GLASS, m::OLD, m::LIME, m::RUBY]; const WOODS: [Pt; 2] = [m::BARS, m::BOARD]; const PAINTS: [Pt; 2] = [m::TEAL, m::CRIMSON]; const IRONS: [Pt; 2] = [m::LEAD, m::IRON];
/// The paint of a part: small parts may carry the colour of their worn edges, so the nearest one of the same material counts.
fn paint_of(p: &PaintPart) -> Option<u32> { let list: &[Pt] = match p.mat { Mat::Plastic => &GLASSES, Mat::WoodPainted => &WOODS, Mat::MetalPainted => &PAINTS, Mat::GunMetal => &IRONS, _ => return None }; list.iter().min_by(|a, b| hex(a.col).distance(hex(p.col)).total_cmp(&hex(b.col).distance(hex(p.col)))).map(|q| q.col) }
fn density(p: &PaintPart) -> f32 { match p.mat { Mat::Plastic => 1.0, Mat::WoodPainted => 1.15, Mat::MetalPainted => 1.35, Mat::Leather => 1.9, _ => 1.2 } }
fn grain(_: &PaintPart) -> Vec3 { Vec3::X }

/// Old glass. `deep` is its colour where one looks into the edge.
fn glass(col: u32, deep: u32, seed: u32) -> Look<'static> {
    Look::new(col, 0.13, 0.0).mottle(0.14, 0.30, seed).with(move |s, o| {
        // where on its pane: on the roof the pane's own metres, elsewhere (ventilator, loose panes) metres in space
        let at = m::pane_at(s.p); let (id, down, across) = match at { Some((side, k, r, u, d)) => (side * 31.0 + k as f32 * 7.0 + r as f32 * 13.0, u, d), None => (50.0 + (s.p.x * 1.9).round() * 5.0, 1.8 - s.p.y, s.p.x) };
        let h = noise2(vec2(id * 1.37, 2.5), seed); o.col = tint(o.col, 0.34 * (h - 0.5));
        // sky lying in the glass: two slanting bands of light, wavy because old glass is not flat
        let wave = 0.030 * noise2(vec2(down * 9.0, across * 7.0 + id), 5); let t = down * 0.80 + across * 1.15 + wave + h * 0.21; let band = |c: f32, w: f32| smoothstep(w, w * 0.45, ((t - c) / 0.42 - ((t - c) / 0.42).round()).abs() * 0.42); let far = if at.is_some() { smoothstep(0.02, m::ROW, down) } else { 0.4 }; let sky = 0.30 * far + 0.42 * band(0.10, 0.045) + 0.30 * band(0.195, 0.014); o.col = o.col.lerp(hex(0xDDEFF2), sky * smoothstep(0.35, 0.8, s.gn.y.abs().max(s.gn.z.abs())));
        // seeds and faint draw lines
        o.h += 0.00012 * (noise2(vec2(across * 60.0, down * 2.0 + id), 8) - 0.5);
        // dirt: washed down the pane, held at its lower lap and along the bars
        if at.is_some() { let n = fbm3(s.p * 16.0, 4, 21); let edge = (across - 0.010).min(m::BAY - 0.010 - across).max(0.0); let bar = smoothstep(0.034, 0.002, edge + 0.018 * (n - 0.5)); let lap = smoothstep(m::ROW - 0.075, m::ROW, down + 0.05 * (n - 0.5)) * smoothstep(0.35, 0.60, n + 0.2); let run = smoothstep(0.50, 0.75, noise2(vec2(across * 70.0, down * 2.5 + id), 9)) * smoothstep(0.0, 0.25, down); over(o, 0.55 * bar.max(lap) + 0.12 * run, 0x6A6E62, 0.70, 0.0); over(o, 0.30 * smoothstep(0.045, 0.0, down), 0x3E4A48, 0.6, 0.0) }
        else { let n = fbm3(s.p * 18.0, 4, 22); let low = noise2(vec2(s.p.x * 60.0, s.p.y * 4.0), 9); over(o, 0.40 * smoothstep(0.62, 0.82, 0.55 * n + 0.45 * low + 0.35 * (1.0 - s.ao)), 0x6A6E62, 0.70, 0.0) }
        // a few panes are cracked: straight pieces with kinks that run from one corner, bright on one side
        if at.is_some() && (id.abs() as i32) % 9 == 2 { let c = vec2(m::ROW, 0.02); let q = vec2(down, across) - c; let r = q.length(); let a = q.y.atan2(-q.x); for (i, g) in [0.32f32, 0.71, 1.02].into_iter().enumerate() { let part = r / (0.052 + 0.013 * i as f32); let kink = |k: f32| pal_core::math::hash2(k as i32 + i as i32 * 17, id as i32, 6) - 0.5; let bend = 0.34 * lerp(kink(part.floor()), kink(part.floor() + 1.0), part.fract()) * smoothstep(0.0, 0.05, r); let d = (a - g - bend) * r; let reach = smoothstep([0.30, 0.22, 0.15][i], [0.27, 0.19, 0.12][i], r); over(o, 0.92 * reach * cov(d.abs() - 0.0009, s.px * 0.6), 0xEAF5F3, 0.3, 0.0); over(o, 0.5 * reach * cov((d - 0.0032).abs() - 0.0012, s.px * 0.7), 0x2F5E62, 0.3, 0.0) } }
        // looking into the edge: deep colour, bright arris
        let rim = match at { Some((side, ..)) => 1.0 - (m::half(side).inverse().transform_vector3(s.gn).z.abs()), None => saturate(s.edge * 1.2) }; over(o, smoothstep(0.45, 0.75, rim), deep, 0.10, 0.0); o.col = tint(o.col, 0.45 * saturate(s.edge));
        // from below the pane is darker and shows the grime against the light
        o.col = tint(o.col, -0.12 * smoothstep(0.0, -0.6, s.gn.y));
    })
}
/// Limewash brushed on against the summer sun, thin at the bristles and washed off in places.
fn limewash() -> Look<'static> { glass(0x93BDBB, 0x2C7A7B, 6).with(|s, o| { let (u, v) = match m::pane_at(s.p) { Some((_, k, r, u, d)) => (d + k as f32, u + r as f32), None => (s.p.x, s.p.y + s.p.z) }; let brush = fbm3(vec3(u * 95.0, v * 5.0, 1.0), 4, 14); let gone = fbm3(s.p * 9.0, 4, 15); let k = smoothstep(0.26, 0.46, brush) * smoothstep(0.74, 0.62, gone); over(o, 0.93 * k, 0xE4E6DA, 0.90, 0.0); o.h += 0.0004 * k * brush }).dirt(0x5E6255, 0.6) }
/// White lead paint on softwood: it cracks along the grain, curls at the edge of every flake and leaves silver-grey timber.
fn flaking(seed: u32) -> Look<'static> {
    Look::new(0x958776, 0.86, 0.0).timber(0x5E5145, 0.8, seed).mottle(0.25, 0.06, seed + 1).with(move |s, o| {
        // water gets in at the ends of a bar, in its joints and along its lower edge; elsewhere the paint holds
        let h = m::half(if s.p.x < 0.0 { -1.0 } else { 1.0 }).inverse().transform_point3(s.p); let end = smoothstep(m::LONG - 0.20, m::LONG, h.x).max(smoothstep(0.16, 0.0, h.x)).max(0.15 * smoothstep(m::DEEP - 0.09, m::DEEP, h.y.abs()));
        let n = fbm3(vec3(s.p.x * 24.0, s.p.y * 70.0, s.p.z * 58.0), 5, seed + 2) + 0.14 * end + 0.07 * (s.edge.max(0.0)) + 0.10 * (1.0 - s.ao) + 0.03 * saturate(-s.gn.y) - 0.05 * noise2(vec2(s.p.x * 3.0, s.p.z * 3.0), 3); let paint = smoothstep(0.705, 0.693, n); let lip = (-((n - 0.695) / 0.012).powi(2)).exp();
        let craze = noise2(vec2(s.q.x * 260.0, s.q.y * 24.0), seed + 4); let green = hex(0x3A5F62) * (0.93 + 0.09 * craze); o.col = o.col.lerp(green, paint); o.rough = lerp(o.rough, 0.60, paint); o.h += 0.0011 * paint + 0.0006 * lip * paint; o.col = tint(o.col, -0.30 * lip * (1.0 - paint)); }).light(0.8).with(|s, o| { let n = fbm3(s.p * 21.0, 4, 44); over(o, 0.34 * smoothstep(0.56, 0.80, n + 0.4 * (1.0 - s.ao)), 0x8A8672, 0.85, 0.0) }).dirt(0x3B382F, 0.8)
}
/// The board: two pieces of an old crate, with half of its stencilled mark.
fn board() -> Look<'static> { Look::new(0xB08A5E, 0.80, 0.0).timber(0x6E4E32, 0.9, 7).mottle(0.28, 0.08, 9).light(0.8).with(|s, o| { let n = fbm3(s.p * 13.0, 4, 5); o.col = o.col.lerp(hex(0x958B7E), 0.55 * smoothstep(0.40, 0.65, n)); if let Some((_, _, _, u, d)) = m::pane_at(s.p) { if s.gn.y > 0.5 { let q = vec2(u - 0.152, m::BAY * 0.5 - d) / 0.118; stencil_on(o, 0.90 * cov(mark(q) * 0.118, s.px * 0.7), 0x263450, s.p) } } }).chips(0xD0B48C, 0.85, 0.0, 0.25, 6).dirt(0x2E2218, 0.85) }
/// Enamel on cast iron: brush, drift, chips to red primer, then iron; rust below the chips.
fn enamel(col: u32, seed: u32) -> Look<'static> { rusty(Look::new(col, 0.42, 0.0).mottle(0.26, 0.12, seed).with(|s, o| { let b = fbm3(s.p * 70.0, 3, 9) - 0.5; o.h += 0.00022 * b; o.rough += 0.18 * b; o.col = tint(o.col, 0.12 * b) }).light(0.85).chips(0x9A5B45, 0.70, 0.0, 0.30, seed + 5).chips(0x55504C, 0.6, 0.5, 0.14, seed + 6), 0.22, seed + 9).dirt(0x1C211F, 0.9) }
fn look(p: &PaintPart) -> Look<'static> {
    match paint_of(p) {
        Some(c) if c == m::GLASS.col => glass(0x9DC3C2, 0x2F8484, 3), Some(c) if c == m::OLD.col => glass(0x64999C, 0x1F666B, 4), Some(c) if c == m::RUBY.col => glass(0xB43546, 0x6E1826, 5), Some(c) if c == m::LIME.col => limewash(),
        Some(c) if c == m::BARS.col => flaking(5), Some(c) if c == m::BOARD.col => board(), Some(c) if c == m::TEAL.col => enamel(0x265E67, 4), Some(c) if c == m::CRIMSON.col => enamel(0xAC303D, 7),
        Some(c) if c == m::LEAD.col => Look::new(0x7C858A, 0.62, 0.35).mottle(0.3, 0.05, 5).hammered(0.045, 0.0002, 4).light(0.85).with(|s, o| { let n = fbm3(s.p * 14.0, 4, 8); over(o, 0.55 * smoothstep(0.50, 0.70, n), 0xB9BFBE, 0.85, 0.0) }).dirt(0x2A2D2D, 0.8),
        Some(_) => rusty(Look::new(0x43474D, 0.58, 0.45).mottle(0.3, 0.04, 5).light(0.75), 0.9, 13).dirt(0x1B1714, 0.8),
        None if p.mat == Mat::Leather => leather(0x74482F), None if p.mat == Mat::MetalBare => brass(), None if p.col == m::ROPE.col => rope(0xD8CBA9, 0x5F5138), None if p.col == m::TARRED.col => rope(0x556464, 0x222A2A), None => webbing(if hex(p.col).x > 0.5 { 0xB03A44 } else { 0x2A525A }),
    }
}
