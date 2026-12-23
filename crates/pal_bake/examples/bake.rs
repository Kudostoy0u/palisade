//! Bakes hero packs: `cargo run --release -p pal_bake --features character,gear --example bake -- --all` or names from key::PACKS, `--draft` for quick looks, `--list` for the parts.
//! Writes shots/hero/hero_<asset>_<key>.bin plus PNG sheets.
use pal_bake::*;
use pal_bake::preview::*;
use pal_core::glam::*;
use pal_bake::noise::{fbm2, fbm3, noise2};
use pal_core::math::{lerp, saturate, smoothstep};
use pal_core::mesh::*;
use pal_core::{Image, Mat};
use std::path::Path;
#[cfg(feature = "gear")] #[path = "../../pal_gear/bake/guns.rs"] mod guns;

#[cfg(feature = "gear")]
fn pickaxe() -> (Hero<'static>, String) {
    let mut h = Hero::new("gear/pickaxe", 2048);
    let ink = 0x26345a; let coral = 0xe4603f; let cream = 0xefe3c8;
    for p in pal_gear::guns::pickaxe::sculpt() {
        let own = || Look::mesh(vec![], 0.6, 0.0);
        let look = match p.kind {
            "timber" => Look::new(0x8a5c34, 0.62, 0.0).mottle(0.35, 0.16, 4).timber(0x4c2c18, 0.8, 6).light(0.85).wear(0xc79a66, 0.5, 0.0, 0.45, 3).dirt(0x2e2018, 0.7),
            "leather" => Look::new(0x5a3a2c, 0.66, 0.0).mottle(0.4, 0.05, 7).hide(0.0120, 0.7).light(0.9).with(|s, o| { let t = smoothstep(-0.09, -0.03, s.p.y) * smoothstep(0.10, 0.03, s.p.y); let n = fbm3(s.p * 40.0, 2, 9); let k = t * (0.65 + 0.35 * smoothstep(0.35, 0.65, n)); o.h *= 1.0 - 0.85 * t; o.rough -= 0.22 * k; o.col = o.col.lerp(hex(0x3f271d), 0.62 * k) }).wear(0xa8764e, 0.5, 0.0, 0.5, 5).dirt(0x20160f, 0.8),
            "cord" => own().light(0.9).weave(Weave::Twill, 0.0022, 0.8).fade(0.5).dirt(0x3a2a1c, 0.8),
            "enamel" if p.name == "band" => Look::new(cream, 0.42, 0.0).with(move |s, o| { let y = (s.p.y - 0.118) / 0.029; o.col = if y < 3.0 { hex(coral) } else if y < 4.0 { hex(cream) } else { hex(ink) }; let e = [0.0f32, 3.0, 4.0, 5.0].iter().map(|k| (y - k).abs() * 0.029).fold(1.0, f32::min); let g = (-(e / 0.0012).powi(2)).exp(); o.col = tint(o.col, -0.5 * g); o.h -= 0.0002 * g }).mottle(0.30, 0.04, 3).light(0.9).scuffs(0xf2c0a0, 0.030, 0.8, 5).with(|s, o| { let n = fbm3(s.p * 70.0, 3, 4); let t = smoothstep(0.128 + 0.014 * n, 0.118 + 0.006 * n, s.p.y); o.col = o.col.lerp(hex(0x8a8478), t * smoothstep(0.42, 0.52, n)); o.rough += 0.2 * t }).with(|s, o| { let n = fbm3(s.p * 45.0, 3, 14); let t = smoothstep(0.175, 0.112, s.p.y + (n - 0.5) * 0.05); o.col = o.col.lerp(hex(0x8c3a2a), 0.55 * t); o.rough += 0.12 * t }).wear(0xa09a90, 0.40, 0.85, 0.5, 12).dirt(0x2c211a, 0.7),
            "enamel" => own().mottle(0.2, 0.04, 3).light(0.8).chips(0x8f949a, 0.36, 0.9, 0.34, 12).dirt(0x2a211b, 0.8),
            "cast" => Look::new(0xc98422, 0.50, 0.05).mottle(0.35, 0.07, 5).grain(0.0013, 0.5, 2).light(0.9).wear(0xbdbbb2, 0.32, 0.95, 0.58, 8).dirt(0x33241a, 0.9),
            "forged" => Look::new(0x7b7d7c, 0.50, 0.85).mottle(0.5, 0.06, 5).hammered(0.013, 0.00022, 3).light(0.8).brushed(0.35, 9).scuffs(0xaeb0ac, 0.05, 0.6, 3).wear(0xd6d9d6, 0.25, 1.0, 0.58, 8).dirt(0x2b241f, 0.7),
            "steel_edge" => Look::new(0xdcdcd6, 0.26, 1.0).mottle(0.25, 0.05, 5).brushed(1.0, 4).light(0.6).wear(0xdfe4e4, 0.20, 1.0, 0.55, 8).dirt(0x3b332c, 0.6),
            "tag" => { let (lo, hi) = p.low.bounds(); let c = (lo + hi) * 0.5; let e = hi - lo; let u = e.y.max(e.z) * 0.9; Look::new(0xefe3c8, 0.45, 0.0).with(move |s, o| { if s.n.x.abs() < 0.6 { return } let q = vec2(-(s.p.z - c.z) * s.n.x.signum(), s.p.y - c.y) / u; let i = ((q.y + 0.5) * 9.0).round().clamp(1.0, 8.0); let ty = (q.y + 0.5 - i / 9.0).abs() - 0.012; let len = if i as i32 % 4 == 0 { 0.30 } else { 0.17 }; let tick = ty.max(-0.5 * e.z / u + 0.06 - q.x).max(q.x + 0.5 * e.z / u - 0.06 - len) * u; let k = cov(tick, s.px * 0.7); let band = cov((q.y + 0.30) * u, s.px * 0.7); o.col = o.col.lerp(hex(coral), band).lerp(hex(0x26345a), k); o.h -= 0.0003 * k }).light(0.7) }.wear(0xb9b2a4, 0.4, 0.6, 0.5, 2).dirt(0x2c241c, 0.7),
            _ => Look::new(0x9a9f9f, 0.36, 0.95).mottle(0.3, 0.03, 5).brushed(0.6, 4).light(0.7).wear(0xc6ccce, 0.25, 1.0, 0.5, 8).dirt(0x2a221c, 0.9),
        };
        let d = match p.kind { "timber" => 0.85, "leather" | "cast" => 1.0, "tag" => 2.0, _ => 1.1 };
        h = h.part(Part::new(p.name, p.low, Src::Mesh(p.high)).look(look).density(d).reach(0.006).hard(60.0, 38.0).grain(Vec3::Y));
    }
    (h, "pickaxe_0".into())
}

#[cfg(feature = "character")] mod palette { pub type Pal = [u32; 2];
pub const INK: Pal = [0x34466f, 0x8a4030]; pub const DEEP: Pal = [0x26345a, 0x5a2a28]; pub const CORAL: Pal = [0xee6345, 0xe2ae44]; pub const IVORY: Pal = [0xe9dcc2, 0xdfe2da]; pub const DRIFT: Pal = [0x8a7458, 0x4c586a]; pub const HIDE: Pal = [0x9a6236, 0x9a6236]; }
#[cfg(feature = "character")] use palette::*;
/// Outfit 0. Shapes and masks belong to Characters (body_hero*.rs); only the paint lives here.
#[cfg(feature = "character")]
fn outfit(list: bool) -> (Hero<'static>, String) {
    use pal_character::{hero::Datum, rig::{arm_co, leg_x}, sculpt::ax, face::Head};
    let d: &'static Datum = Box::leak(Box::new(Datum::new())); let k = d.kit(false, true); let mut h = Hero::new("outfit/0", 2048).ways(2); let mut cloth = 0; let mut cap = false;
    let soil = 0x6b5238; let dust = 0xb09a76; let thread: Pal = [0x5d6f9c, 0xb06a54];
    for (i, p) in k.parts.into_iter().enumerate() {
        let (lo, hi) = p.m.bounds(); let c = (lo + hi) * 0.5; let m0 = Mat::from_u8(p.m.verts[0].mat);
        if list { let mut c = std::collections::BTreeMap::new(); for v in &p.m.verts { *c.entry((v.mat, [v.col[0], v.col[1], v.col[2]])).or_insert(0) += 1 } let mut c: Vec<_> = c.into_iter().collect(); c.sort_by_key(|x| -x.1); println!("{i:3} chart {} tris {:5} last {} lo {lo:.2} hi {hi:.2}  {}", p.chart as u8, p.m.tris(), p.last, c.iter().take(3).map(|((m, c), n)| format!("{:?} {:02x}{:02x}{:02x} x{n}", Mat::from_u8(*m), c[0], c[1], c[2])).collect::<Vec<_>>().join(", ")); continue }
        let id = if p.chart { cloth += 1; cloth } else { 0 }; let n = format!("p{i}");
        let part = match id {
            1 => Part::new("head", p.m, Src::field(move |p| d.face(p))).reach(0.006).density(1.9).hard(180.0, 0.0).cost(|p| if p.z > 0.02 { 0.12 } else { 6.0 }).look(Look::mesh(vec![], 0.70, 0.0).light(0.6).skin(vec![]).with(|s, o| { let q = Head::local(s.p); let oil = (-((q - vec3(0.0, 0.02, 0.10)).length() / 0.05).powi(2)).exp(); o.rough -= 0.10 * oil; })),
            2 => Part::new("knit", p.m, Src::field(move |p| d.knit(p, true))).reach(0.010).density(1.1).look(Look::new([0xd8b27a, 0xc9c2b0], 0.94, 0.0).light(1.0).mottle(0.2, 0.05, 2).weave(Weave::Knit, 0.0052, 0.9).fade(0.5).dirt(soil, 0.4)),
            3 => Part::new("coat", p.m, Src::field(move |p| d.coat(p, true))).reach(0.012).density(1.12).label(|p, _| { let c = arm_co(ax(p)); if c.x > 0.052 && c.y > -0.10 { 1 + (p.x > 0.0) as u32 } else { 0 } }).cost(|p| { let c = arm_co(ax(p)); if c.x > 0.052 { if c.y < 0.0 { 0.15 } else { 3.0 } } else if ax(p).x > 0.10 { 0.2 } else { 3.0 } })
                .look(Look::new(INK, 0.92, 0.0).mottle(0.12, 0.30, 3).with(move |s, o| { let k = cov(d.yoke(s.p), s.px); o.col = o.col.lerp(Tone::from(DEEP).at(s.way), k); let k = cov(d.cuff(s.p), s.px); o.col = o.col.lerp(Tone::from(IVORY).at(s.way), k) }).light(0.75).fall(DEEP, 0.98, 1.30, 0.45)
                    .thread(move |p| (p.z < 0.0 && ax(p).x < 0.2).then(|| (Datum::lap(p), p.y)), Stitch::double(thread)).thread(move |p| Some((-d.yoke(p), p.x + p.z)), Stitch { depth: 0.0004, ..Stitch::double(thread) })
                    .thread(move |p| (p.z > 0.0 && d.yoke(p) > 0.004 && ax(p).x < 0.03).then_some((p.x, p.y)), Stitch { depth: 0.0004, ..Stitch::felled(thread) }).thread(move |p| (p.z > 0.0 && d.yoke(p) > 0.004 && arm_co(ax(p)).x < 0.0).then(|| (ax(p).x - 0.118 - 0.04 * (1.30 - p.y), p.y)), Stitch { depth: 0.0003, ..Stitch::felled(thread) })
                    .thread(move |p| { let c = arm_co(ax(p)); (c.y > -0.11 && d.yoke(p) > 0.003).then(|| (c.x - 0.052, c.z.atan2(c.y) * 0.075)) }, Stitch { depth: 0.0003, one_side: true, ..Stitch::felled(thread) }).thread(move |p| { let c = arm_co(ax(p)); Some((c.x - 0.3985, c.z.atan2(c.y) * 0.067)) }, Stitch { depth: 0.0, off: 0.007, ..Stitch::double([0x9a8a68, 0x8a8f88]) })
                    .fade(0.40).dirt(soil, 0.55).weave(Weave::Twill, 0.0031, 0.45)),
            4 => Part::new("cape_yoke", p.m, Src::field(move |p| d.cape_yoke(p))).reach(0.010).look(Look::new(CORAL, 0.88, 0.0).mottle(0.28, 0.10, 6).light(1.0).fade(0.9).dirt(soil, 0.5).weave(Weave::Plain, 0.0034, 0.5)),
            5 => Part::new("hem", p.m, Src::field(move |p| d.hem_panels(p, true))).reach(0.012).look(Look::pick(vec![(INK[0], INK.into()), (CORAL[0], CORAL.into())], 0.92, 0.0).mottle(0.12, 0.30, 3).light(0.75).with(|s, o| o.col = o.col.lerp(o.col * 0.86, 0.6 * (s.way == 0) as u32 as f32)).thread(|p| Some((p.y - 0.897, p.x.atan2(-p.z) * 0.2)), Stitch { depth: 0.0003, ..Stitch::double(thread) }).fade(1.0).dust(dust, 0.84, 1.0, 0.35).dirt(soil, 0.5).weave(Weave::Twill, 0.0031, 0.45)),
            6 => Part::new("breeches", p.m, Src::field(move |p| d.trousers(p, true))).reach(0.013).density(0.95).label(|p, _| if p.y < 0.79 { 1 + (p.x > 0.0) as u32 } else { 0 }).cost(|p| if (ax(p).x - leg_x(p.y)) < -0.03 { 0.12 } else { 2.0 }).look(Look::new(DRIFT, 0.92, 0.0).mottle(0.18, 0.22, 9).panel(move |p| d.knee(p), 0x7a4e2c, 0.66, 0.0, 0.0004).light(1.0).thread(|p| (ax(p).x > 0.13).then_some((p.z - 0.004, p.y)), Stitch { depth: 0.0004, ..Stitch::felled(0xa8916c) }).thread(move |p| (p.z < 0.0).then(|| (-d.knee(p), p.x + p.y)), Stitch { depth: 0.0003, ..Stitch::double(0xb89a68) }).fade(1.0).dust(dust, 0.42, 0.72, 0.45).dirt(soil, 0.55).weave(Weave::Plain, 0.0033, 0.5)),
            7 => Part::new("gaiter", p.m, Src::field(move |p| d.gaiter(p, true))).reach(0.010).density(0.95).cost(|p| if ax(p).x < 0.09 { 0.12 } else { 2.0 }).look(Look::new(IVORY, 0.90, 0.0).mottle(0.35, 0.09, 4).light(1.0).fade(0.6).dust(soil, 0.06, 0.34, 0.75).dirt(soil, 0.7).weave(Weave::Plain, 0.0036, 0.5)),
            8 => Part::new("boots", p.m, Src::field(move |p| d.boots(p))).reach(0.008).look(Look::new(HIDE, 0.52, 0.0).mottle(0.4, 0.06, 5).with(|s, o| { let k = cov(Datum::toe_cap(s.p).min(Datum::heel_cap(s.p)), s.px); o.col = o.col.lerp(hex(0x5f3c21), k) }).hide(0.0065, 0.7).light(1.0).thread(|p| Some((-Datum::toe_cap(p), p.x + p.y)), Stitch { depth: 0.0004, ..Stitch::double(0xb8905c) }).thread(|p| Some((-Datum::heel_cap(p), p.y + p.z)), Stitch { depth: 0.0004, ..Stitch::double(0xb8905c) }).wear(0xc99a68, 0.60, 0.0, 0.5, 6).dust(dust, 0.02, 0.15, 0.65).dirt(0x3a2a1e, 0.8)),
            9 => Part::new("soles", p.m, Src::field(move |p| d.boot.sole_f(p))).reach(0.008).density(0.45).look(Look::new(0x3b3430, 0.86, 0.0).light(0.8).grain(0.002, 0.8, 3).dust(dust, 0.0, 0.05, 0.8)),
            10 => Part::new("gloves", p.m, Src::Own).density(1.35).look(Look::mesh(vec![], 0.60, 0.0).mottle(0.3, 0.03, 5).hide(0.0050, 0.6).light(1.0).chips(0xb98a5a, 0.62, 0.0, 0.36, 6).dirt(0x33241a, 0.8)),
            _ => {
                let pal = vec![(INK[0], Tone::from(INK)), (DEEP[0], DEEP.into()), (CORAL[0], CORAL.into()), (IVORY[0], IVORY.into())];
                if m0 == Mat::Hair && !cap && hi.y - lo.y > 0.10 { cap = true; let hf = d.hair(); Part::new("hair", p.m, Src::field(hf)).reach(0.006).density(1.5).grain(vec3(0.0, -0.5, 1.0)).look(Look::new([0x8a857f, 0x3a2a22], 0.58, 0.0).with(|s, o| { let a = fbm2(vec2(s.q.x * 900.0, s.q.y * 14.0), 3, 5) - 0.5; let b = noise2(vec2(s.q.x * 210.0, s.q.y * 6.0), 8) - 0.5; o.col = tint(o.col, a * 0.7 + b * 0.55 - (1.0 - smoothstep(0.0, 0.5, s.ao)) * 0.4); o.h += a * 0.0005 + b * 0.0004; o.rough += a * 0.2 }).light(1.1)) }
                else if m0 == Mat::Hair && hi.y - lo.y > 0.10 { Part::new("locks", p.m, Src::Own).density(1.5).grain(Vec3::ZERO).look(Look::new([0xa6a29f, 0x4a372c], 0.56, 0.0).with(|s, o| { let a = fbm2(vec2(s.q.x * 1100.0, s.q.y * 12.0), 3, 5) - 0.5; let b = noise2(vec2(s.q.x * 260.0, s.q.y * 5.0), 8) - 0.5; o.col = tint(o.col, a * 0.7 + b * 0.5 - (1.0 - smoothstep(0.1, 0.7, s.ao)) * 0.55); o.h += a * 0.0006 + b * 0.0005; o.rough += a * 0.2 }).light(1.1)) }
                else if m0 == Mat::Hair { Part::new(&n, p.m, Src::Own).density(1.5).look(Look::mesh(vec![], 0.66, 0.0).with(|s, o| { let a = noise2(vec2(s.q.x * 1500.0, s.q.y * 60.0), 5) - 0.5; o.col = tint(o.col, a * 0.5) })) }
                else if m0 == Mat::Plastic && c.y > 1.6 { Part::new(&n, p.m, Src::Own).density(2.2).look(Look::mesh(vec![], 0.10, 0.0)) }
                else { let big = p.m.tris() > 1500; Part::new(&n, p.m, Src::Own).density(if big { 0.8 } else { 1.1 }).look(Look::mesh(pal, 0.7, 0.0)
                    .on(Mat::Fabric, Look::new(0, 0.90, 0.0).mottle(0.28, 0.10, 6).light(1.0).fade(0.9).dirt(soil, 0.5).weave(Weave::Plain, 0.0034, 0.5)).on(Mat::Leather, Look::new(0, 0.58, 0.0).mottle(0.35, 0.05, 5).hide(0.0060, 0.8).light(1.0).chips(0xb98a5a, 0.60, 0.0, 0.40, 6).dirt(0x33241a, 0.8))
                    .on(Mat::MetalBare, Look::new(0, 0.32, 1.0).mottle(0.3, 0.02, 5).light(0.7).brushed(0.5, 3).wear(0xf2d79a, 0.22, 1.0, 0.5, 6).dirt(0x3a2818, 0.9)).on(Mat::GunMetal, Look::new(0, 0.46, 0.8).mottle(0.4, 0.03, 5).light(0.8).brushed(0.4, 3).wear(0xc6c9c4, 0.28, 1.0, 0.65, 6).dirt(0x2c241e, 0.8))
                    .on(Mat::WoodPainted, Look::new(0, 0.50, 0.0).mottle(0.25, 0.05, 5).light(0.9).timber(0x6b4a2c, 0.12, 4).chips(0x9a7346, 0.66, 0.0, 0.34, 6).dirt(0x3a2a1e, 0.8)).on(Mat::Plastic, Look::new(0, 0.40, 0.0).light(0.9).dirt(0x3a2a1e, 0.8)).on(Mat::Flat, Look::new(0, 0.7, 0.0).light(0.8))) }
            } };
        h = h.part(part);
    }
    (h, "outfit_0".into())
}

fn sheet(b: &Baked, asset: &str) {
    let (lo, hi) = b.mesh.bounds(); let c = (lo + hi) * 0.5; let r = (hi - lo).length() * 0.5; let sun = vec3(0.5, 0.62, -0.6); let held = !asset.starts_with("outfit");
    let v = |d: Vec3, at: Vec3, dist: f32, fov: f32, mode: u32, sun: Vec3| render(b, &View { sun, mode, ..View::new(at + d.normalize() * dist, at, fov, 720, 960) });
    if held { row(&[v(vec3(1.0, 0.15, -0.35), c, r * 2.5, 48.0, 0, sun), v(vec3(1.0, 0.15, -0.35), c, r * 2.5, 48.0, 2, sun), v(vec3(-1.0, 0.25, -0.5), c, r * 2.5, 48.0, 0, vec3(-0.5, 0.6, -0.6)), v(vec3(1.0, 0.15, -0.35), c, r * 2.5, 48.0, 0, Vec3::ZERO)]).save_png(format!("shots/hero/{asset}.png")).unwrap();
        let hd = if asset.starts_with("pick") { vec3(0.0, hi.y - 0.12, 0.0) } else { c }; row(&[v(vec3(1.0, 0.25, -0.5), hd, 0.55, 40.0, 0, sun), v(vec3(-0.8, 0.4, -0.7), hd, 0.55, 40.0, 0, vec3(-0.5, 0.6, -0.6)), v(vec3(1.0, 0.1, -0.2), vec3(0.0, 0.05, 0.0), 0.45, 40.0, 0, sun)]).save_png(format!("shots/hero/{asset}_near.png")).unwrap() }
    else { let shade = Vec3::ZERO; let mid = vec3(0.0, 0.95, 0.0); let up = vec3(0.0, 1.42, 0.0); let (f, bk) = (vec3(0.45, 0.12, -1.0), vec3(-0.4, 0.15, 1.0)); let sb = vec3(-0.5, 0.62, 0.6);
        row(&[v(f, mid, 3.1, 40.0, 2, sun), v(bk, mid, 3.1, 40.0, 2, sb), v(f, up, 1.15, 40.0, 2, sun)]).save_png(format!("shots/hero/{asset}_clay.png")).unwrap();
        row(&[v(f, mid, 3.1, 40.0, 0, sun), v(bk, mid, 3.1, 40.0, 0, sb), v(f, mid, 3.1, 40.0, 0, shade)]).save_png(format!("shots/hero/{asset}.png")).unwrap(); row(&[v(f, up, 1.15, 40.0, 0, sun), v(bk, up, 1.15, 40.0, 0, sb), v(f, vec3(0.0, 0.45, 0.0), 1.2, 44.0, 0, sun)]).save_png(format!("shots/hero/{asset}_near.png")).unwrap();
        row(&[v(vec3(0.35, 0.02, -1.0), vec3(0.0, 1.68, 0.0), 0.62, 32.0, 0, sun), v(vec3(1.0, 0.1, -0.5), vec3(0.28, 1.42, 0.0), 0.75, 36.0, 0, sun), v(f, vec3(0.0, 1.05, -0.1), 0.7, 40.0, 0, sun)]).save_png(format!("shots/hero/{asset}_detail.png")).unwrap() }
    if b.albedo.len() > 1 { let at = if held { c } else { vec3(0.0, 0.95, 0.0) }; let w = |way| render(b, &View { sun, way, ..View::new(at + vec3(0.45, 0.12, -1.0).normalize() * 3.1, at, 40.0, 720, 960) }); row(&[w(0), w(1)]).save_png(format!("shots/hero/{asset}_ways.png")).unwrap() }
    let t = |i: &Image| half(i); row(&[t(&b.albedo[0]), t(&b.normal), t(&b.orm), t(&b.layout)]).save_png(format!("shots/hero/{asset}_maps.png")).unwrap();
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let has = |s: &str| a.iter().any(|x| x == s); std::fs::create_dir_all("shots/hero").unwrap(); let list = has("--list"); let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for (asset, _) in key::PACKS { if !has("--all") && !has(asset) { continue } let t = std::time::Instant::now(); let (mut h, name): (Hero, String) = match *asset {
            #[cfg(feature = "character")] "outfit_0" => outfit(list),
            #[cfg(feature = "gear")] "pickaxe_0" => pickaxe(),
            #[cfg(feature = "gear")] gun if guns::hero(gun).is_some() => (guns::hero(gun).unwrap(), gun.to_string()),
            _ => { println!("{asset}: skipped, build with --features character,gear"); continue } }; let g = t.elapsed().as_secs_f32(); if list || h.parts.is_empty() { continue } if has("--draft") { h = h.draft() }
        let b = h.bake(); println!("{name}: sculpt {g:.1}s; {}", b.stats); sheet(&b, &name); let near = 11.0; let f = format!("shots/hero/{}", key::file_name(asset, key::key(&crates, asset))); b.pack(near, vec![]).save(Path::new(&f)).unwrap(); println!("wrote {f}") }
}
