//! TATTER: indigo-dyed storm cloth, bleached where the sun reached it, dark in the folds, frayed white at every torn edge; laminated bow under old varnish.
use super::*;
use pal_gear::gliders::tatter as m;
pub fn recipe() -> Recipe { Recipe { glider: &m::GLIDER, look, density, grain } }
fn is(p: &PaintPart, q: pal_gear::tk::Pt) -> bool { p.col == q.col && p.mat == q.mat }
fn density(p: &PaintPart) -> f32 { if p.mat == Mat::Leather { 1.9 } else if p.mat == Mat::Fabric { if is(p, m::HEMP) { 1.2 } else { 1.0 } } else { 1.4 } }
fn grain(p: &PaintPart) -> Vec3 { if p.mat == Mat::Fabric { Vec3::Z } else { Vec3::X } }
/// (strip, metres from the nearest long edge, metres from the bow) of a point: the nearest of 21 cross lines of every strip, then three times closer in.
fn on_strip(p: Vec3) -> (usize, f32, f32) {
    let at = |i: usize, t: f32| { let (a, b) = (m::strip(i, 0.0, t), m::strip(i, 1.0, t)); let e = b - a; let v = ((p - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0); (p.distance(a + e * v), v.min(1.0 - v) * e.length()) };
    let (mut best, mut near) = ((0usize, 0.0f32), f32::MAX); for i in 0..m::STRIPS { for k in 0..=20 { let t = k as f32 / 20.0; let d = at(i, t).0; if d < near { near = d; best = (i, t) } } }
    let (i, mut t) = best; let mut step = 0.05; for _ in 0..3 { let mid = t; for k in -4..=4 { let q = (mid + step * k as f32 / 4.0).clamp(0.0, 1.0); let d = at(i, q).0; if d < near { near = d; t = q } } step *= 0.28 }
    (i, at(i, t).1, t * m::strip(i, 0.5, 0.0).distance(m::strip(i, 0.5, 1.0)))
}
fn storm(col: u32, thread: u32, seed: u32) -> Look<'static> {
    Look::new(col, 0.84, 0.0).mottle(0.20, 0.18, seed).mottle(0.12, 0.035, seed + 1).weave(Weave::Plain, 0.0070, 0.8).light(0.9).with(move |s, o| {
        let (i, edge, run) = on_strip(s.p); let under = smoothstep(0.15, -0.25, s.gn.y); let n = fbm3(s.p * 7.0, 4, seed + 3); let f = fbm3(s.p * 60.0, 3, seed + 4);
        // light through the single cloth from below; dye washed out on the crests, still deep near the bow and in the folds
        o.col = o.col.lerp((o.col * vec3(1.5, 1.4, 1.2) + 0.06).min(Vec3::splat(0.93)), 0.6 * under); let crest = saturate(s.form * 2.0 + 0.5 * n - 0.10); o.col = o.col.lerp(o.col * 0.55 + hex(0xC9D0DC) * 0.45, 0.26 * crest * (1.0 - under)); o.col = tint(o.col, -0.30 * saturate(-s.form * 2.2));
        // tide lines: the strip has been wet and dried many times, higher on some than on others
        let wet = run - 0.35 - 0.10 * (i % 3) as f32 + 0.10 * (n - 0.5); let ring = (-(wet / 0.012).powi(2)).exp() + 0.6 * (-((wet - 0.17) / 0.010).powi(2)).exp(); o.col = o.col.lerp(hex(0xDAD6C8), 0.24 * ring * (0.5 + n)); o.rough += 0.05 * ring;
        // raw edge: pale broken threads for a finger's width, a row of old stitches further in, partly gone
        let fray = smoothstep(0.018, 0.0, edge + 0.012 * (f - 0.5)); o.col = o.col.lerp(hex(thread), 0.60 * fray); o.h += 0.0006 * fray * f; let dash = smoothstep(0.62, 0.40, ((run / 0.021).fract() - 0.5).abs() * 1.24); let gone = smoothstep(0.50, 0.56, fbm3(vec3(run * 5.0, i as f32, 0.5), 2, 41)); let st = cov((edge - 0.032).abs() - 0.0022, s.px * 0.6) * dash * (1.0 - gone); o.col = o.col.lerp(hex(thread), 0.85 * st); o.h += 0.0008 * st; let holes = cov((edge - 0.032).abs() - 0.0018, s.px * 0.6) * dash * gone; o.col = tint(o.col, -0.5 * holes);
        // the seam where two cloths met before it tore
        let mid = (edge - 0.098).abs(); let lap = (-(mid / 0.0035).powi(2)).exp(); o.col = tint(o.col, -0.40 * lap); o.h += 0.0010 * smoothstep(0.004, 0.0, edge - 0.098)
    }).dirt(0x1A2036, 0.5)
}
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        _ if is(p, m::INDIGO) => storm(0x26356C, 0xC9CBD2, 3), _ if is(p, m::FADED) => storm(0x4C66A8, 0xE4E3DC, 11), _ if is(p, m::CORAL) => storm(0xE2512E, 0xF6DCC6, 23),
        _ if is(p, m::MEND) => Look::new(0xD8A342, 0.88, 0.0).weave(Weave::Twill, 0.008, 1.0).mottle(0.3, 0.05, 4).light(0.8).with(|s, o| { let q = s.q / 0.030; let cross = ((q.x + q.y).fract() - 0.5).abs().min(((q.x - q.y).fract() - 0.5).abs()); let e = saturate(1.0 - s.ao); over(o, 0.8 * e * smoothstep(0.10, 0.05, cross), 0x3A2A1A, 0.9, 0.0); o.h += 0.0008 * e }).dirt(0x5A3E1C, 0.7),
        _ if is(p, m::HEMP) => rope(0xD2C096, 0x5F4C30), _ if is(p, m::TARRED) => rope(0x70552F, 0x33261A), _ if is(p, m::WRAP) => Look::new(0xEDE3CC, 0.86, 0.0).weave(Weave::Plain, 0.006, 0.8).mottle(0.3, 0.05, 4).light(0.8).dirt(0x6B5638, 0.8),
        _ if p.mat == Mat::Fabric => webbing(0x2B3A60),
        // varnish: glossy, crazed, gone where the lashings chafed and at the belly of the bow
        _ if p.mat == Mat::WoodPainted => { let ash = is(p, m::ASH); handled(Look::new(if ash { 0xC69A62 } else { 0x70442B }, 0.34, 0.0).timber(if ash { 0x8A5F36 } else { 0x3E2417 }, 0.7, 4).mottle(0.22, 0.12, 5).light(0.85).with(|s, o| { let n = fbm3(vec3(s.p.x * 5.0, s.p.y * 40.0, s.p.z * 40.0), 4, 14); let k = smoothstep(0.55, 0.66, n); over(o, 0.55 * k, 0xB9A588, 0.80, 0.0) }).chips(0xD9C09A, 0.75, 0.0, 0.34, 6).dirt(0x2A1D14, 0.9), vec![(Vec3::ZERO, 0.12)], 0x4A3220, 0.5) }
        _ if p.mat == Mat::Leather => leather(0x74482F), _ if p.mat == Mat::MetalBare => brass(),
        _ => rusty(Look::new(0x4B525C, 0.52, 0.7).mottle(0.3, 0.03, 5).light(0.7).dirt(0x1C1815, 0.8), 0.7, 13),
    }
}
