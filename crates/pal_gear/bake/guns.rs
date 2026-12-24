//! Painted surfaces of the weapons for pal_bake. Shapes come from `pal_gear::guns::*::asm()`; each paint becomes one part with its own `Look`.
//! Included by path from `pal_gear/examples/bake_gun.rs` (and pal_bake's bake example), because pal_gear itself must not depend on the baker.
//! Rules (Art director): three clearly different materials per gun, light falls from top to bottom on every large plane, wear only on edges and where
//! hands, slings and cases touch (5-10 % of the surface), grime in seams. Roughness: bare steel 0.35, enamel 0.45, wood 0.6, rubber and cork 0.85.
use pal_bake::*;
use pal_core::glam::*;
use pal_core::material::Mat;
use pal_core::math::*;
use pal_core::math::{fbm3, noise2}; // the signed originals; pal_bake exports 0..1 versions under the same names
use pal_gear::guns::{self, PaintPart};
use pal_gear::style::*;
use pal_gear::tk::Pt;
#[path = "list.rs"] mod list; // the real gun types: a new one changes only list.rs, on which no pack hangs

/// Texture set of one weapon, or None if the asset is not a weapon of ours.
pub fn hero(asset: &str) -> Option<Hero<'static>> {
    if asset == "glider_0" { return Some(glider()) }
    let (mesh, asm, look): (&str, fn() -> pal_gear::tk::Asm, fn(&PaintPart) -> Look<'static>) = list::find(asset)?;
    let mut h = Hero::new(mesh, list::size(asset));
    let part = |h: Hero<'static>, name: String, p: PaintPart, skip: &[String]| { let l = look(&p); let d = if let Some(k) = list::share(asset, &p) { k } else if is(&p, IVORY) { 1.15 } else if is(&p, VOID) { 0.35 } else if p.mat == Mat::Rubber { 0.8 } else { 1.0 }; let mut q = Part::new(&name, p.mesh, Src::Own).look(l).density(d).hard(62.0, 48.0).grain(Vec3::Z); q.ao_skip.extend_from_slice(skip); h.part(q) };
    let tag = |p: &PaintPart| format!("{:?}_{:06x}", p.mat, p.col);
    let Some(groups) = list::pieces(asset) else { for p in guns::paint_parts(asm()) { h = part(h, tag(&p), p, &[]); } return Some(h) };
    // A gun in pieces: every piece is painted on its own, so faces that another piece hides at rest are there when it moves. All pieces and the whole
    // gun share one set of textures.
    let groups: Vec<(&str, Vec<(String, PaintPart)>)> = groups.into_iter().map(|(g, a)| (g, guns::paint_parts(a).into_iter().map(|p| (format!("{g}/{}", tag(&p)), p)).collect())).collect();
    let names: Vec<(&str, Vec<String>)> = groups.iter().map(|(g, v)| (*g, v.iter().map(|x| x.0.clone()).collect())).collect();
    for (g, v) in groups { let skip: Vec<String> = names.iter().filter(|n| n.0 != g && apart(asset, g, n.0)).flat_map(|n| n.1.iter().cloned()).collect(); for (n, p) in v { h = part(h, n, p, &skip); } }
    for (g, v) in &names { h = h.only(&format!("{mesh}_{g}"), &v.iter().map(String::as_str).collect::<Vec<_>>()); }
    Some(h)
}
/// Does `piece` take no shade from `other`? Shade is painted once, for the gun at rest: a magazine that leaves would carry the dark of its well along,
/// and what lies open under a moving pump, or under the magazine on top of the small bullpup, would stay black.
fn apart(asset: &str, piece: &str, other: &str) -> bool {
    let leaves = |p: &str| matches!(p, "mag" | "shell" | "rocket" | "belt" | "box"); let open = match asset { "compact_smg_0" => other == "mag" || other == "handle" || piece == "handle", "combat_shotgun_0" => other == "mag",
        "light_machine_gun_0" => matches!(other, "cover" | "belt" | "box"), "heavy_pistol_0" => other == "slide", _ => false };
    leaves(piece) || piece == "pump" || other == "pump" || open
}
fn is(p: &PaintPart, q: Pt) -> bool { p.col == q.col && p.mat == q.mat }
/// (forward, height) of a point.
fn fy(p: Vec3) -> Vec2 { vec2(-p.z, p.y) }

/// pal_core noise is signed (about -1..1, fbm3 mostly within +-0.35); painting wants 0..1 with a usable spread.
fn fb(p: Vec3, oct: u32, seed: u32) -> f32 { saturate(0.5 + 1.35 * fbm3(p, oct, seed)) }

// ---------- shared layers ----------
#[allow(dead_code)] // some layers wait for their gun
trait Gun: Sized {
    fn seams(self, v: Vec<(Vec2, Vec2)>, w: f32) -> Self;
    fn studs(self, v: Vec<(f32, f32, f32)>) -> Self;
    fn rub(self, v: Vec<(Vec3, f32)>, col: u32, rough: f32, metal: f32, amt: f32) -> Self;
    fn hands(self, v: Vec<(Vec3, f32)>, k: f32) -> Self;
    fn granules(self) -> Self;
    fn chip(self, col: u32, rough: f32, metal: f32, th: f32, seed: u32) -> Self;
    fn text(self, s: &'static str, at: Vec2, h: f32, side: f32, col: u32) -> Self;
    fn strike(self, col: u32, rough: f32, metal: f32, th: f32, seed: u32) -> Self;
    fn sheen(self, k: f32) -> Self;
}
impl Gun for Look<'static> {
    /// Panel gaps along (forward, height) segments, running through both flanks: groove, settled grime, lit lower lip.
    fn seams(self, v: Vec<(Vec2, Vec2)>, w: f32) -> Self { self.with(move |s, o| { let q = fy(s.p); let mut d = f32::MAX; for (a, b) in &v { let e = *b - *a; let t = ((q - *a).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0); d = d.min((q - *a - e * t).length()) }
        let g = (-(d / (w * 0.6).max(s.px * 0.8)).powi(2)).exp(); o.h -= 0.0007 * g; o.col = o.col.lerp(hex(0x3A2E26), 0.86 * g); o.ao *= 1.0 - 0.6 * g; o.rough = lerp(o.rough, 0.9, g); let n = fb(s.p * 70.0, 3, 17); let grime = (-(d / (w * 3.6)).powi(2)).exp() * saturate(n * 1.9 - 0.45); o.col = o.col.lerp(o.col * vec3(0.62, 0.55, 0.47), grime * 0.75 * (1.0 - g)); o.rough += grime * 0.12;
        let r = (-((d - w * 1.25) / (w * 0.45)).powi(2)).exp(); o.col = tint(o.col, 0.4 * r); o.h += 0.00010 * r }) }
    /// Slotted fasteners pressed into the flanks at (forward, height, radius), each turned differently, with a grime ring.
    fn studs(self, v: Vec<(f32, f32, f32)>) -> Self { self.with(move |s, o| { if s.gn.x.abs() < 0.6 { return } let q = fy(s.p); for (i, (f, y, r)) in v.iter().enumerate() { let e = q - vec2(*f, *y); let d = e.length(); if d > r * 2.6 { continue } let k = cov(d - r, s.px * 0.7); let ring = (-((d - r * 1.06) / (r * 0.16)).powi(2)).exp(); let halo = if d > *r { (-((d - r) / (r * 0.7)).powi(2)).exp() } else { 0.0 };
        o.col = tint(o.col, -0.55 * halo); o.col = o.col.lerp(hex(0x8C949B), k); o.rough = lerp(o.rough, 0.34, k); o.metal = lerp(o.metal, 1.0, k); o.h += 0.0005 * smoothstep(*r, r * 0.72, d); o.col = o.col.lerp(hex(0x241C18), 0.85 * ring); o.metal *= 1.0 - 0.8 * ring; o.h -= 0.0005 * ring;
        let t = Vec2::from_angle(hash2(i as i32, 4, 9) * 3.0).rotate(e); let sl = k * cov(t.x.abs() - r * 0.15, s.px * 0.7) * cov(t.y.abs() - r * 0.78, s.px); o.col = o.col.lerp(hex(0x15120F), 0.9 * sl); o.metal *= 1.0 - sl; o.h -= 0.0006 * sl } }) }
    /// Paint rubbed through around the given spots (centre, radius): solid in the middle, broken towards the rim.
    fn rub(self, v: Vec<(Vec3, f32)>, col: u32, rough: f32, metal: f32, amt: f32) -> Self { self.with(move |s, o| { let mut g = 0.0f32; for (c, r) in &v { g = g.max((-(s.p.distance(*c) / r).powi(2)).exp()) } if g < 0.05 { return } let n = fb(s.p * 90.0, 4, 23); let st = fb(vec3(s.p.x * 60.0, s.p.y * 420.0, s.p.z * 45.0), 2, 8); let e = g * (0.55 + 0.5 * saturate(s.edge * 2.0)) + (n * 0.6 + st * 0.4 - 0.5) * 0.85; bare(o, e, 1.0 - amt * 0.62, col, rough, metal, n); o.rough -= 0.10 * g }) }
    /// Paint chipped off convex edges in short broken runs. `th` = curvature where it starts: 0.45 light, 0.30 heavy.
    fn chip(self, col: u32, rough: f32, metal: f32, th: f32, seed: u32) -> Self { self.with(move |s, o| { if s.edge < 0.05 { return } let n = fb(s.p * 170.0, 5, seed); let big = fb(s.p * 26.0, 2, seed + 9); bare(o, s.edge * (0.35 + 1.15 * big) + (n - 0.5) * 0.46, th, col, rough, metal, n) }) }
    /// Skin oil: darker, smoother, without breaking the paint.
    fn hands(self, v: Vec<(Vec3, f32)>, k: f32) -> Self { self.with(move |s, o| { let mut g = 0.0f32; for (c, r) in &v { g = g.max((-(s.p.distance(*c) / r).powi(2)).exp()) } let n = fb(s.p * 42.0, 3, 31); let t = g * (0.55 + 0.9 * n) * k; o.col = tint(o.col, -0.5 * t); o.rough -= 0.24 * t }) }
    /// Pressed cork: pale and dark granules of 6 mm with small pits.
    fn granules(self) -> Self { self.with(|s, o| { let q = s.q + (vec2(noise2(s.q * 260.0, 1), noise2(s.q * 260.0, 2)) - 0.5) * 0.0026; let (a, b, id) = worley2(q / 0.0046, 14); let gap = 1.0 - smoothstep(0.03, 0.16, b - a); let (c, _, i2) = worley2(q / 0.0125, 41); let pit = if i2 > 0.93 { smoothstep(0.24, 0.10, c) } else { 0.0 }; o.col = tint(o.col, (id - 0.5) * 0.34).lerp(hex(0x5A3820), gap * 0.24 + pit * 0.7); o.h -= gap * 0.00010 + pit * 0.00055; o.ao *= 1.0 - 0.4 * pit; o.rough += (id - 0.5) * 0.08 }) }
    /// Like `chip`, but in a few large groups a hand apart with clean edge between them, never a dotted line.
    fn strike(self, col: u32, rough: f32, metal: f32, th: f32, seed: u32) -> Self { self.with(move |s, o| { if s.edge < 0.05 { return } let m = smoothstep(0.60, 0.66, fb(s.p * 9.0, 2, seed + 31)); if m <= 0.0 { return } let n = fb(s.p * 95.0, 5, seed); let big = fb(s.p * 26.0, 2, seed + 9); bare(o, (s.edge * (0.75 + 0.7 * big) + (n - 0.5) * 0.55) * m, th, col, rough, metal, n) }) }
    /// Painted reflection for metal: bright towards the sky, a dark horizon on upright faces, a little light from the ground. Held items get
    /// little mirror light in the engine, and without this brass reads as yellow plastic.
    fn sheen(self, k: f32) -> Self { self.with(move |s, o| { let y = s.n.y; let v = 0.66 + 0.62 * smoothstep(0.02, 0.62, y) + 0.16 * smoothstep(-0.25, -0.85, y); o.col *= lerp(1.0, v, k) }) }
    /// Stamped and paint-filled lettering, `h` metres tall, starting at (forward, height). side = +1 right flank, -1 left flank.
    fn text(self, t: &'static str, at: Vec2, h: f32, side: f32, col: u32) -> Self { self.with(move |s, o| { if s.gn.x * side < 0.6 { return } let q = fy(s.p); let u = vec2((q.x - at.x) * side, q.y - at.y) / h; if u.y < -0.3 || u.y > 1.3 || u.x < -0.5 { return } let d = stencil(t, u, 0.085) * h; let n = fb(s.p * 120.0, 3, 77); let k = cov(d, s.px * 0.7); o.h -= 0.00022 * k; o.col = o.col.lerp(hex(col), k * lerp(0.55, 1.0, smoothstep(0.10, 0.35, n))); o.ao *= 1.0 - 0.25 * k }) }
}
/// Where `e` passes `th` the coat is gone: bare material, a dark primer line around it, a lit lip outside.
fn bare(o: &mut Px, e: f32, th: f32, col: u32, rough: f32, metal: f32, n: f32) { let t = smoothstep(th, th + 0.05, e); let rim = smoothstep(th - 0.07, th - 0.02, e) * (1.0 - t); let lip = smoothstep(th - 0.15, th - 0.08, e) * (1.0 - smoothstep(th - 0.07, th - 0.02, e)); o.col = tint(o.col, 0.22 * lip - 0.62 * rim).lerp(hex(col) * (0.78 + 0.44 * n), t); o.rough = lerp(o.rough, rough + (n - 0.5) * 0.16, t); o.metal = lerp(o.metal, metal, t); o.h -= 0.00016 * t; o.worn = o.worn.max(t) }
/// Finishing pass common to every paint: a vertical fall towards `low` between two heights, then painted light.
fn lit(l: Look<'static>, low: u32, y0: f32, y1: f32, k: f32) -> Look<'static> { l.fall(low, y0, y1, k).light(0.85) }

// ---------- SKERROW materials ----------
fn ivory(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0xEFE3C8, 0.45, 0.0).mottle(0.22, 0.06, 3).grain(0.0008, 0.5, 2), 0xA48D70, y0, y1, 0.58) }
fn ink(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0x26345A, 0.58, 0.0).mottle(0.28, 0.05, 6).grain(0.0009, 1.0, 4), 0x141B33, y0, y1, 0.6) }
fn blued(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0x3B434F, 0.34, 0.85).mottle(0.35, 0.05, 5).brushed(0.7, 9).sheen(0.5), 0x20242D, y0, y1, 0.5) }
fn brass() -> Look<'static> { Look::new(0xB07C2C, 0.32, 0.95).sheen(1.0).mottle(0.45, 0.018, 8).brushed(0.45, 3).light(0.8).chip(0xE8C478, 0.26, 1.0, 0.52, 6).dirt(0x2C1F10, 0.95) }
fn steel() -> Look<'static> { Look::new(0x747E88, 0.32, 1.0).sheen(0.9).mottle(0.3, 0.03, 5).brushed(0.8, 4).light(0.7).chip(0xD3D9DA, 0.22, 1.0, 0.45, 8).dirt(0x2A231D, 0.85) }
fn rubber(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0x2A2C31, 0.88, 0.0).mottle(0.3, 0.03, 4).grain(0.0011, 1.2, 7), 0x17181C, y0, y1, 0.5).chip(0x45464A, 0.85, 0.0, 0.46, 5).dirt(0x6A5A46, 0.45) }
fn glass() -> Look<'static> { Look::new(0x123240, 0.08, 0.35).with(|s, o| { let t = saturate(s.n.y * 0.5 + 0.5); o.col = hex(0x0A1626).lerp(hex(0x3A6C8E), t * t) }) }
fn other(p: &PaintPart) -> Look<'static> {
    if is(p, DIAL) { brass() } else if is(p, VOID) { Look::new(0x101216, 0.9, 0.0) } else if is(p, STEEL) || is(p, STEEL_LT) { steel() } else if is(p, STEEL_DK) { blued(-1.0, -0.9).chip(0xB4BCC1, 0.28, 1.0, 0.42, 8).dirt(0x1C1815, 0.7) } else if is(p, LENS) { glass() }
    else if is(p, BAND[0]) || is(p, BAND[1]) || is(p, BAND[2]) { Look::mesh(vec![], 0.45, 0.0).mottle(0.25, 0.03, 3).light(0.8).chip(0x5C6268, 0.42, 0.7, 0.38, 12).dirt(0x2A211B, 0.8) }
    else if is(p, TAG) { Look::new(0xF6F3EC, 0.3, 0.0).light(0.5).dirt(0x4A4038, 0.4) }
    else { Look::mesh(vec![], 0.6, 0.0).light(0.8).dirt(0x2A211B, 0.6) }
}

// ---------- "Meridian" rifle ----------

// ---------- "Plumb" sidearm: bare brushed slide, ivory frame, walnut panels ----------

// ---------- "Long Sight" rifle: canvas-wrapped fore-end, blued heavy barrel, saddle-leather cheek ----------
fn canvas(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0xB7A077, 0.86, 0.0).mottle(0.3, 0.03, 4).weave(Weave::Plain, 0.0026, 0.9), 0x6E5A3C, y0, y1, 0.55) }
fn leather(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0x7C4C31, 0.62, 0.0).mottle(0.3, 0.03, 7).hide(0.0060, 0.32), 0x44261A, y0, y1, 0.45) }
fn sniper(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let l = |f0: f32, y0: f32, f1: f32, y1: f32| (vec2(f0, y0), vec2(f1, y1));
    if is(p, IVORY) {
        ivory(-0.010, 0.120).seams(vec![l(0.006, 0.060, 0.012, 0.126), l(0.110, 0.050, 0.118, 0.122), l(-0.086, 0.050, -0.086, 0.115), l(-0.166, 0.020, -0.160, 0.112), l(-0.300, -0.020, -0.300, 0.100), l(-0.160, 0.0985, -0.300, 0.0985)], 0.0011)
            .studs(vec![(-0.1000, 0.0720, 0.0030), (-0.1000, 0.0990, 0.0030), (0.1900, 0.0900, 0.0028), (-0.3150, 0.0060, 0.0030), (-0.3150, 0.0740, 0.0030)]).text("1140", vec2(-0.292, 0.0080), 0.0090, 1.0, 0x3B4668).text("1140", vec2(-0.262, 0.0080), 0.0090, -1.0, 0x3B4668)
            .hands(vec![(at(0.0, 0.085, -0.110), 0.045)], 0.8).rub(vec![(at(0.020, -0.012, -0.325), 0.026), (at(-0.020, -0.012, -0.325), 0.026), (at(0.018, 0.104, -0.315), 0.018), (at(-0.018, 0.104, -0.315), 0.018), (at(0.024, 0.112, -0.020), 0.014), (at(0.024, 0.062, 0.196), 0.016), (at(-0.024, 0.062, 0.196), 0.016)], 0x565D64, 0.42, 0.7, 0.72)
            .chip(0x565D64, 0.42, 0.7, 0.30, 12).dirt(0x3A2D22, 0.9)
    } else if is(p, IVORY_DK) { ivory(0.050, 0.110).with(|_, o| o.col *= vec3(0.86, 0.82, 0.74)).chip(0x565D64, 0.42, 0.7, 0.34, 13).dirt(0x3A2D22, 0.95) }
    else if is(p, CANVAS) { canvas(0.040, 0.085)
            .thread(|q| { let (f, y) = (-q.z, q.y); if !(0.250..0.381).contains(&f) { return None } Some((y - 0.0735, f)) }, Stitch::saddle(0xEFE3C8)).thread(|q| { let f = -q.z; if q.y > 0.0735 { return None } if f < 0.30 { Some((f - 0.2520, q.y)) } else { Some((0.3785 - f, q.y)) } }, Stitch::double(0xEFE3C8))
            .hands(vec![(at(0.0, 0.042, 0.300), 0.045)], 1.1).fade(0.6).dirt(0x3B2C1C, 0.8) }
    else if is(p, LEATHER) { leather(-0.05, 0.135).thread(|q| if q.y > 0.11 { Some((q.y - 0.1275, -q.z)) } else { None }, Stitch::saddle(0xD8C49A)).hands(vec![(at(0.0, 0.138, -0.19), 0.04), (at(0.0, 0.0, 0.0), 0.03)], 1.0).chip(0xA87850, 0.6, 0.0, 0.40, 4).dirt(0x20130C, 0.85) }
    else if is(p, BLUED) { blued(-0.02, 0.10).with(|s, o| { let f = -s.p.z; if f < 0.74 { return } let n = 0.012 * fbm3(s.p * 40.0, 2, 3); let g = |c: f32, w: f32| (-((f + n - c) / w).powi(2)).exp(); o.col = o.col.lerp(hex(0x8A6334), 0.5 * g(0.770, 0.010)).lerp(hex(0x5B3A66), 0.5 * g(0.784, 0.009)).lerp(hex(0x2E5B8C), 0.5 * g(0.800, 0.011)); let soot = smoothstep(0.822, 0.842, f); o.col = o.col.lerp(hex(0x17171A), 0.7 * soot); o.metal *= 1.0 - 0.7 * soot; o.rough = lerp(o.rough, 0.8, soot) }).chip(0xB4BCC1, 0.28, 1.0, 0.46, 8).dirt(0x1C1815, 0.7) }
    else if is(p, INK) || is(p, INK_LT) || is(p, INK_DK) { ink(0.030, 0.170).rub(vec![(at(0.0, 0.215, 0.285), 0.022)], 0x4F5E84, 0.5, 0.0, 0.6).chip(0x4F5E84, 0.5, 0.0, 0.42, 5).dirt(0x57493A, 0.55) }
    else if is(p, RUBBER) || is(p, COAL) { rubber(-0.02, 0.10) }
    else { other(p) }
}

// ---------- BRACK shotguns (pump and tac): brushed teal enamel over cream undercoat, oiled boat timber, tarred line ----------

// ---------- LUMBRY "Porchlight" machine pistol: deep plum bakelite on bare steel, butterscotch magazine ----------
/// Straw, violet, blue in the order steel takes them on, between forward `f0` and `f1`.
fn heat(o: &mut Px, f: f32, f0: f32, f1: f32, k: f32) { let t = (f - f0) / (f1 - f0); let g = |c: f32| (-((t - c) / 0.20).powi(2)).exp(); o.col = o.col.lerp(hex(0x94703C), k * g(0.25)).lerp(hex(0x5E416A), k * g(0.58)).lerp(hex(0x34587F), k * g(0.90)); }

// ---------- HAGSTANE "Quarry Bell" launcher: worn amber drum in charcoal straps ----------

// ---------- glider ----------
/// Sail cloth takes nearly all the area, so hardware gets four times its share of texels.
fn glider() -> Hero<'static> {
    let mut h = Hero::new("gear/glider", 2048); let sail = [0xFFFFFF, 0xFDFDFD, 0x26345A];
    for p in guns::paint_parts(pal_gear::props::glider_asm()) { let big = p.mat == Mat::Fabric && sail.contains(&p.col); let l = if big { sailcloth(p.col) } else if p.mat == Mat::Fabric { Look::new(p.col, 0.85, 0.0).mottle(0.3, 0.02, 3).light(0.8).dirt(0x3B2C1C, 0.8) } else if p.mat == Mat::MetalBare && p.col == 0xD39A3C { Look::new(0xB07C2C, 0.34, 0.95).sheen(0.9).mottle(0.3, 0.03, 8).light(0.8).dirt(0x2C1F10, 0.8) } else if p.mat == Mat::MetalBare { Look::new(0x9AA3AA, 0.34, 1.0).mottle(0.25, 0.04, 5).light(0.8).dirt(0x2A231D, 0.7) } else if is(&p, STEEL_DK) { Look::new(0x3B434F, 0.36, 0.85).mottle(0.3, 0.05, 5).light(0.6) } else if is(&p, RUBBER) { rubber(-0.03, 0.03) } else { other(&p) };
        h = h.part(Part::new(&format!("{:?}_{:06x}", p.mat, p.col), p.mesh, Src::Own).look(l).density(if big { 1.0 } else { 2.2 }).hard(62.0, 48.0).grain(Vec3::X)); }
    h
}
/// Doped cloth: double-stitched seams over the battens, stitched reinforcing patches where lines pull, creases fanning out from them, and an
/// underside that is lit through the cloth: bright in the middle of a cell, darker wherever the cloth is doubled.
fn sailcloth(col: u32) -> Look<'static> {
    let seams: Vec<f32> = (0..=3).map(|k| pal_gear::props::sail(k as f32 / 3.0, 0.5).x).collect(); let pins: Vec<Vec2> = pal_gear::props::SAIL_PINS.iter().map(|(k, c)| { let q = pal_gear::props::sail(*k as f32 / 3.0, *c); vec2(q.x, q.z) }).collect(); let thread = if col == 0x26345A { 0xF2E6CC } else { 0xCFCBC2 };
    Look::new(if col == 0x26345A { col } else { 0xF1F0ED }, 0.78, 0.0).mottle(0.12, 0.25, 3).weave(Weave::Plain, 0.007, 0.5).with(move |s, o| {
        if s.p.y < 0.42 { return } let q = vec2(s.p.x.abs(), s.p.z); let under = smoothstep(0.1, -0.3, s.gn.y); let base = o.col;
        let ds = seams.iter().map(|x| (q.x - x).abs()).fold(f32::MAX, f32::min); let (mut dp, mut pin) = (f32::MAX, pins[0]); for c in &pins { let e = q - *c; let d = (e.x.abs() + e.y.abs() * 0.62).max(e.length() * 0.94); if d < dp { dp = d; pin = *c } }
        // light through single cloth, shadow of doubled cloth and battens
        let cell = smoothstep(0.0, 0.26, ds); let double = (1.0 - smoothstep(0.019, 0.022, ds)).max(1.0 - smoothstep(0.088, 0.092, dp));
        o.col = base.lerp((base * vec3(1.30, 1.20, 1.02)).min(Vec3::splat(0.95)), under * (0.45 + 0.55 * cell)) * (1.0 - under * 0.20 * double) * (1.0 - 0.07 * double);
        // lot number on the left middle cell, readable from behind both above and below
        if col == 0xFFFFFF && s.p.x < 0.0 { let u = vec2(s.p.x + 1.06, if under > 0.5 { s.p.z + 0.13 } else { -s.p.z + 0.03 }) / 0.24; if u.y > -0.3 && u.y < 1.3 && u.x > -0.5 { let k = cov(stencil("07", u, 0.10) * 0.24, s.px * 0.7); o.col = o.col.lerp(hex(0x26345A), k * 0.92 * lerp(0.7, 1.0, smoothstep(0.15, 0.4, fb(s.p * 40.0, 4, 77)))) } }
        // two rows of stitches along each seam, one row around each patch
        let row = |d: f32, along: f32| cov(d.abs() - 0.0024, s.px * 0.6) * smoothstep(0.62, 0.40, ((along / 0.021).fract() - 0.5).abs() * 2.0 * 0.62);
        let e = q - pin; let st = row(ds - 0.007, q.y).max(row(ds - 0.016, q.y)).max(row(dp - 0.080, (e.y.atan2(e.x)) * 0.080)); o.col = o.col.lerp(hex(thread), 0.85 * st); o.h += 0.0008 * st + 0.0009 * double;
        let edge = (-((ds - 0.021) / 0.003).powi(2)).exp().max((-((dp - 0.090) / 0.003).powi(2)).exp()); o.col = tint(o.col, -0.45 * edge); o.ao *= 1.0 - 0.3 * edge;
        // creases fan out from the pull of each line and die off after a hand's length
        let a = e.y.atan2(e.x); let fan = (a * 9.0 + 1.6 * fb(vec3(q.x * 7.0, q.y * 7.0, 0.3), 2, 5)).sin(); let k = smoothstep(0.06, 0.12, dp) * (-(dp / 0.24)).exp(); o.h += 0.0040 * fan * k; o.col = tint(o.col, 0.16 * fan * k);
        // handling grime at the patches, sun-bleach on top
        let n = fb(s.p * 14.0, 4, 9); o.col = o.col.lerp(hex(0x8A7350), 0.16 * smoothstep(0.55, 0.9, n) * (1.0 - smoothstep(0.03, 0.16, dp.min(ds * 1.6)))); o.col = tint(o.col, 0.06 * (1.0 - under) * (n - 0.5));
    })
}
