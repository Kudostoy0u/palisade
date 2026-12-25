//! PLEAT: sailcloth pressed into knife pleats and flown for years. Creases worn pale and grey, cloth in the folds still clean, ink run into the hem;
//! laminated ribs under varnish, a quadrant of old brass with its scale of degrees. Colourings: 0 Spindrift, white with ink; 1 Gannet, white with black tips
//! that grow towards the ends of the wings; 2 one big sea chart over both fans.
use super::*;
use pal_gear::gliders::pleat as m;
pub fn recipe() -> Recipe { Recipe { glider: &m::GLIDER, look, density, grain } }
fn is(p: &PaintPart, q: pal_gear::tk::Pt) -> bool { p.col == q.col && p.mat == q.mat }
fn density(p: &PaintPart) -> f32 { if p.mat == Mat::Leather { 1.9 } else if is(p, m::SAIL) || is(p, m::CHART) { 1.45 } else if is(p, m::RIB) { 0.75 } else if is(p, m::BRASS) { 1.5 } else { 1.2 } }
fn grain(p: &PaintPart) -> Vec3 { if is(p, m::DARK) || is(p, m::YELLOW) { vec3(0.0, 0.58, -0.81) } else if p.mat == Mat::WoodPainted { Vec3::X } else { Vec3::Z } }

/// Where a point lies on the folds.
struct Spot { /// distance to the nearest crease in metres, and whether it is a ridge
    crease: f32, ridge: bool, /// metres from the pivot, metres to the cut edge
    r: f32, rim: f32, /// how far out: 0 at the pivot .. 1 at the cut edge, on this very ray
    t: f32, /// number of the face, counted from the mast
    face: usize, /// plane coordinates, and the same on the unfolded sheet over both fans, x to the right
    q: Vec2, flat: Vec2, /// stair, counted from the mast
    stair: usize }
fn spot(p: Vec3) -> Spot {
    let l = m::local(p); let q = vec2(l.x, l.y); let r = q.length(); let mut b = (f32::MAX, false); let mut face = 0; let mut rim = 0.5f32; let mut t = 0.0;
    for i in 0..m::STEPS { for k in 0..m::CREASES { let e = m::edge(i, k); let e2 = vec2(e.x, e.y); let d = e2.normalize_or(Vec2::X).perp_dot(q); if d.abs() < b.0 { b = (d.abs(), k % 2 == 1) } if d < 0.0 { face = i * (m::CREASES - 1) + k + 1 }
        if k > 0 { let a = m::edge(i, k - 1); let a = vec2(a.x, a.y); let s = e2 - a; if a.perp_dot(q) <= 0.0 && e2.perp_dot(q) >= 0.0 || i == 0 && k == 1 || i == m::STEPS - 1 && k == m::CREASES - 1 && d < 0.0 { t = q.perp_dot(s) / a.perp_dot(s).min(-1e-6) } let w = ((q - a).dot(s) / s.length_squared().max(1e-6)).clamp(0.0, 1.0); rim = rim.min(q.distance(a + s * w)) } } }
    Spot { crease: b.0, ridge: b.1, r, rim, t, face, q, flat: vec2(if p.x < 0.0 { -q.x } else { q.x }, q.y), stair: (face.saturating_sub(1) / (m::CREASES - 1)).min(m::STEPS - 1) }
}
/// Pressed sailcloth. `sheet` paints what is printed on it before wear.
fn folded(col: [u32; 3], sheet: impl Fn(&Surf, &mut Px, &Spot) + Sync + Send + 'static) -> Look<'static> {
    Look::new(col, 0.80, 0.0).mottle(0.12, 0.22, 3).mottle(0.10, 0.04, 6).weave(Weave::Plain, 0.0065, 0.6).with(move |s, o| {
        let t = spot(s.p); let up = s.gn.y > 0.0; sheet(s, o, &t); let n = fbm3(s.p * 6.0, 4, 9); let f = fbm3(s.p * 46.0, 3, 10);
        // the pleat has a sunny and a shaded side even at noon: the steep faces kept their dirt
        if t.face % 2 == 0 { o.col = o.col * vec3(0.80, 0.84, 0.92) }
        // the outer quarter of every blade was dipped in ink, folded: the edge of the dye repeats the stairs, crept a finger further along the valleys, and
        // a thin second line runs inside it
        let creep = 0.006 * (f - 0.5) + if t.ridge { 0.0 } else { 0.014 * (-t.crease / 0.012).exp() }; let edge = (if s.way == 1 { [0.955, 0.80, 0.60][t.stair] } else { 0.735 } - creep - t.t) * t.r.max(0.2) / t.t.max(0.2); let ink = smoothstep(0.0025, -0.0025, edge); let second = smoothstep(0.0025, -0.0025, (edge - 0.034).abs() - 0.0075);
        // on the chart there is no dye but the frame of degrees; Gannet's second line is gold
        let ink = match s.way { 0 => ink.max(second), 1 => { over(o, 0.9 * second, 0xD79F35, 0.84, 0.0); ink } _ => 0.0 }; let deep = if s.way == 1 { 0x1F2127 } else { 0x24356B }; if s.way == 2 { frame(s, o, &t) }
        over(o, 0.95 * ink, deep, 0.84, 0.0); o.col = tint(o.col, 0.16 * ink * (n - 0.45)); o.col = o.col.lerp(hex(if s.way == 1 { 0x5A5D66 } else { 0x5F70A2 }), 0.35 * ink * smoothstep(0.050, 0.0, t.rim) * f * 1.6);
        // creases: rubbed pale and open on the ridges, grey dirt in the valleys, a row of stitches holds the rib on either side
        let c = (-(t.crease / 0.005).powi(2)).exp(); if t.ridge { o.col = o.col.lerp(if ink > 0.5 { hex(if s.way == 1 { 0x7E8088 } else { 0x8793B4 }) } else { hex(0xFBF6EA) }, 0.75 * c * (0.4 + f)); o.h += 0.0008 * c } else { o.col = tint(o.col, -0.42 * c); o.ao *= 1.0 - 0.3 * c }
        let st = cov((t.crease - 0.021).abs() - 0.0018, s.px * 0.6) * smoothstep(0.62, 0.40, ((t.r / 0.018).fract() - 0.5).abs() * 1.24); o.col = o.col.lerp(if ink > 0.5 { hex(0xC9CFDD) } else { hex(0x7C8296) }, 0.8 * st); o.h += 0.0008 * st;
        // old cross folds: the fans were folded in three to be carried
        for x in [0.62f32, 1.12] { let k = (-((t.r - x) / 0.004).powi(2)).exp(); o.col = tint(o.col, -0.16 * k); o.h -= 0.0008 * k }
        // light through the single cloth from below, salt rings, soot near the pivot
        let under = smoothstep(0.15, -0.25, s.gn.y); o.col = o.col.lerp((o.col * vec3(1.35, 1.24, 1.05) + 0.04).min(Vec3::splat(0.93)), 0.55 * under); let ring = (-((n - 0.60) / 0.016).powi(2)).exp(); if up { o.col = o.col.lerp(hex(0xC9C0AC), 0.30 * ring * (1.0 - ink)) } o.col = tint(o.col, -0.45 * smoothstep(0.42, 0.12, t.r) * (0.5 + n)); o.rough += 0.06 * (n - 0.5)
    })
}
/// The old sea chart: soundings, a coast line, a grid of degrees; faded print on blue-grey cloth.
fn chart(s: &Surf, o: &mut Px, t: &Spot) {
    let q = t.flat; let line = |d: f32, w: f32| cov(d.abs() - w, s.px * 0.7); let g = |x: f32| ((x / 0.120).fract() - 0.5).abs() * 0.120; let grid = line(0.060 - g(q.x), 0.0012).max(line(0.060 - g(q.y), 0.0012)); over(o, 0.55 * grid, 0x51708A, 0.8, 0.0);
    let land = fbm3(vec3(q.x * 5.0, q.y * 5.0, 3.0), 4, 88) - 0.52; over(o, 0.75 * smoothstep(0.0, 0.006, land), 0xE3CB95, 0.8, 0.0); for k in 0..4 { let d = (land + 0.030 * k as f32) / 1.6; over(o, if k == 0 { 0.95 } else { 0.45 } * line(d, if k == 0 { 0.0022 } else { 0.0010 }), 0x2E4A6B, 0.8, 0.0) }
    let c = (q / 0.075).floor(); let h = noise2(c * 3.7 + 0.5, 5); if land < -0.02 && h > 0.45 { let w = (q - (c + 0.28) * 0.075) / 0.022; let d = ["7", "12", "9", "4", "15"][(h * 97.0) as usize % 5]; over(o, 0.7 * cov(stencil(d, w, 0.07) * 0.022, s.px * 0.7), 0x2E4A6B, 0.8, 0.0) }
}
/// The whole sheet of colouring 2: shoals and islands, soundings, a compass rose on the right fan, a course dotted from the left tip to the right one.
fn sea(s: &Surf, o: &mut Px, t: &Spot) {
    let q = t.flat; let line = |d: f32, w: f32| cov(d.abs() - w, s.px * 0.7); let g = |x: f32| ((x / 0.200).rem_euclid(1.0) - 0.5).abs() * 0.200; let print = 0x24466E;
    // depth in steps like on real charts: the shallower, the bluer; land in buff with a dark coast
    let land = 0.74 * fbm3(vec3(q.x * 1.8 + 3.0, q.y * 1.8, 5.0), 3, 91) + 0.26 * fbm3(vec3(q.x * 9.0, q.y * 9.0, 2.0), 3, 92) - 0.565; for (k, c) in [(0.095f32, 0xB4D6DB), (0.055, 0x8FC2CF), (0.022, 0x69A9BF)] { over(o, 0.9 * smoothstep(-0.002, 0.002, land + k), c, 0.8, 0.0); over(o, 0.40 * line((land + k) / 1.2, 0.0011), print, 0.8, 0.0) }
    over(o, 0.95 * smoothstep(-0.001, 0.001, land), 0xE9CC8C, 0.8, 0.0); over(o, 0.95 * line(land / 1.2, 0.0024), 0x4A3A22, 0.8, 0.0); let hill = land - 0.045; over(o, 0.5 * line(hill / 1.2, 0.0010).max(line((hill - 0.03) / 1.2, 0.0010)), 0x8A6A3A, 0.8, 0.0);
    let grid = line(0.100 - g(q.x), 0.0012).max(line(0.100 - g(q.y), 0.0012)); over(o, 0.55 * grid, print, 0.8, 0.0);
    // soundings, big enough to be read a few metres away
    let size = 0.036; let c = (q / 0.115).floor(); let h = noise2(c * 3.7 + 0.5, 5); let rose = q - vec2(0.80, 0.56); let rr = rose.length();
    if land < -0.03 && h > 0.40 && rr > 0.225 { let w = (q - (c + 0.25) * 0.115) / size; let d = ["7", "12", "9", "4", "15", "21", "6"][(h * 97.0) as usize % 7]; over(o, 0.8 * cov(stencil(d, w, 0.08) * size, s.px * 0.7), print, 0.8, 0.0) }
    // compass rose: eight points, one half of each dark, two rings with strokes
    if rr < 0.225 { over(o, 0.55, 0xEFE7CF, 0.8, 0.0); let point = |v: Vec2, r: f32, w: f32| { let v = if v.x.abs() > v.y.abs() { vec2(v.y, -v.x) } else { v }; ((v.x.abs() / w + v.y.abs() / r - 1.0) * w * 0.9, (v.x * v.y) > 0.0) }; let turned = Vec2::from_angle(std::f32::consts::FRAC_PI_4).rotate(rose);
        for (v, r, w, c) in [(turned, 0.115f32, 0.030f32, 0x4D7C96), (rose, 0.175, 0.038, 0xC2452F)] { let (d, dark) = point(v, r, w); over(o, cov(d, s.px), if dark { c } else { 0xF6F0DF }, 0.8, 0.0); over(o, 0.9 * line(d, 0.0013), print, 0.8, 0.0) }
        let a = rose.x.atan2(rose.y) / std::f32::consts::TAU * 72.0; let tick = cov(((a + 0.5).rem_euclid(1.0) - 0.5).abs() * rr * std::f32::consts::TAU / 72.0 - 0.0015, s.px) * cov((rr - 0.204).abs() - 0.008, s.px); over(o, 0.9 * tick.max(line(rr - 0.192, 0.0014)).max(line(rr - 0.218, 0.0022)), print, 0.8, 0.0) }
    // the course somebody sailed: red dashes with a small cross at every stop
    let y = 0.47 + 0.16 * (q.x * 1.9 + 0.6).sin(); let dash = cov((q.y - y).abs() * 0.92 - 0.0042, s.px) * smoothstep(0.34, 0.30, ((q.x / 0.052).rem_euclid(1.0) - 0.5).abs()); if rr > 0.225 { over(o, 0.9 * dash, 0xC2452F, 0.8, 0.0) }
}
/// Frame of the chart along the cut edge: a ladder of degrees, dark and light in turn, between two lines.
fn frame(s: &Surf, o: &mut Px, t: &Spot) {
    let d = t.rim - 0.030; if d > 0.040 || t.r < 0.3 { return } let line = |x: f32, w: f32| cov(x.abs() - w, s.px * 0.7); let along = if t.face.saturating_sub(1) % (m::CREASES - 1) < 4 { t.q.x } else { t.q.y }; let on = cov((((along / 0.120).rem_euclid(1.0)) - 0.5).abs() * 0.120 - 0.030, s.px);
    over(o, cov(d - 0.032, s.px), 0xF4EEDD, 0.8, 0.0); let bar = cov((d - 0.013).abs() - 0.009, s.px); over(o, 0.95 * bar * on, 0x24466E, 0.8, 0.0); over(o, 0.95 * line(d - 0.002, 0.0018).max(line(d - 0.024, 0.0018)).max(line(d - 0.033, 0.0032)), 0x24466E, 0.8, 0.0)
}
/// Varnish or enamel rubbed through where the cords cross and at the tips, a scratch or two elsewhere; `chips` would make a slat this thin look spotted.
fn worn(col: u32) -> impl Fn(&Surf, &mut Px) + Sync + Send + 'static { move |s, o| { let t = spot(s.p); let n = fbm3(vec3(t.r * 60.0, s.p.x * 9.0, s.p.y * 9.0), 3, 44); let f = fbm3(s.p * 130.0, 3, 45); let rub = [0.52f32, 0.86, 1.0].iter().map(|c| (-((t.t - c) / 0.030).powi(2)).exp()).fold(0.0, f32::max); over(o, 0.70 * smoothstep(0.62, 0.72, 0.62 * n + 0.42 * rub * (0.5 + f) + 0.10 * s.edge.max(0.0)), col, 0.78, 0.0) } }
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        _ if is(p, m::SAIL) => folded([0xF0EADC, 0xF4F0E6, 0xD5E6E4], |s, o, t| if s.way == 2 { sea(s, o, t) }),
        // the one stair that was replaced: a piece of an old chart, for Gannet plain yellowed cloth, on the big chart an older print on brown paper-like cloth
        _ if is(p, m::CHART) => folded([0xC4D8D6, 0xE9D6A0, 0xD8E0CE], |s, o, t| match s.way { 0 => chart(s, o, t), 1 => {} _ => { sea(s, o, t); o.col *= vec3(0.98, 0.93, 0.80) } }),
        _ if is(p, m::HEM) => Look::new([0x24335E, 0x2A2C33, 0x24335E], 0.86, 0.0).weave(Weave::Webbing, 0.008, 0.8).mottle(0.25, 0.05, 3).light(0.8).chips([0x8A94B0, 0x85868C, 0x8A94B0], 0.9, 0.0, 0.26, 5),
        _ if is(p, m::TAGGED) => Look::new([0xF2B32A, 0xF2B32A, 0xCF4A34], 0.84, 0.0).weave(Weave::Plain, 0.006, 0.7).mottle(0.25, 0.08, 3).light(0.8).with(|s, o| { // the streamer is folded like the fans: every second face in shade, creases, a hem on both sides
            let q = s.p - m::tie(); let t = (q.z - 0.02) / 0.46; if !(-0.02..=1.02).contains(&t) || q.y < -0.05 { return } let u = t * 9.0; o.col = tint(o.col, if u.rem_euclid(2.0) < 1.0 { 0.08 } else { -0.22 }); o.col = tint(o.col, -0.35 * (-((u - u.round()) / 0.06).powi(2)).exp()); let e = 0.023 - (q.x - 0.006).abs(); o.col = tint(o.col, -0.25 * (-((e - 0.007) / 0.0018).powi(2)).exp()); o.col = o.col.lerp(hex(if s.way == 2 { 0xEBA592 } else { 0xF9DC98 }), 0.45 * smoothstep(0.5, 1.0, t)) }),
        // three laminations with dark glue lines, varnish gone where the cord rubs
        _ if is(p, m::RIB) => Look::new(0xB9854F, 0.40, 0.0).timber(0x7A4E29, 0.7, 4).mottle(0.22, 0.12, 5).light(0.85).with(|s, o| { let r = m::local(s.p); let n = r.z / 0.0052; let g = smoothstep(0.42, 0.48, (n.rem_euclid(1.0) - 0.5).abs()) * smoothstep(0.75, 0.55, s.gn.y.abs()); o.col = tint(o.col, -0.45 * g) }).with(worn(0xD9C096)).dirt(0x2A1D14, 0.9),
        // the yellow line: enamel, chipped to the wood at the brass bands, a height mark every hand
        _ if is(p, m::YELLOW) => Look::new(0xF0B024, 0.40, 0.0).mottle(0.14, 0.10, 3).light(0.8).with(|s, o| { let y = m::local(s.p).y; let k = cov(((y / 0.10).rem_euclid(1.0) - 0.5).abs() * 0.10 - 0.0022, s.px * 0.7); over(o, 0.9 * k, 0x2A211C, 0.5, 0.0) }).with(worn(0x7A5638)).dirt(0x3A2A18, 0.8),
        _ if p.mat == Mat::WoodPainted => handled(Look::new(0x5A3B2A, 0.42, 0.0).timber(0x33201A, 0.75, 4).mottle(0.22, 0.12, 5).light(0.85).with(worn(0x9A7652)).dirt(0x1C130E, 0.9), vec![(Vec3::ZERO, 0.12)], 0x2A1C12, 0.5),
        // quadrant: scale of degrees engraved near the rim, long strokes every tenth
        _ if is(p, m::BRASS) => brass().with(|s, o| { let l = m::flat(s.p); let (x, y) = (l.x, l.y); let r = vec2(x, y).length(); if r > 0.187 || r < 0.06 || l.z < 0.050 || y < -0.02 { return } let a = x.atan2(y) / 0.0524; let k = (a.rem_euclid(1.0) - 0.5).abs() - 0.5; let ten = (a.round() as i32).rem_euclid(5) == 0; let stroke = cov(k.abs() * 0.0524 * r - 0.0014, s.px * 0.7) * smoothstep(if ten { 0.152 } else { 0.164 }, if ten { 0.154 } else { 0.166 }, r) * smoothstep(0.180, 0.178, r); let ring = cov((r - 0.150).abs() - 0.0010, s.px * 0.7); let e = stroke.max(ring); over(o, 0.9 * e, 0x231A12, 0.8, 0.1); o.h -= 0.0006 * e }),
        _ if is(p, m::CORD) => rope(0xDCCDA6, 0x5F4C30), _ if is(p, m::TARRED) => rope(0x5A4532, 0x241A12), _ if p.mat == Mat::Fabric => webbing(0x2A3A66).with(|s, o| if s.way == 1 { let l = o.col.dot(vec3(0.30, 0.59, 0.11)); o.col = hex(0x3A3D45) * (l / 0.225) }),
        _ if p.mat == Mat::Leather => leather(0x74482F), _ if p.mat == Mat::MetalBare => brass(),
        _ => rusty(Look::new(0x59616C, 0.45, 0.8).mottle(0.3, 0.03, 5).light(0.7).dirt(0x1C1815, 0.8), 0.5, 13),
    }
}
