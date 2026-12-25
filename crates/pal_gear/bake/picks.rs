//! Painted surfaces of the wardrobe pickaxes (src/picks) and the pictures they are judged on. A part's `kind` chooses its finish here; a pickaxe
//! whose part needs more has a recipe of its own in bake/picks/<name>.rs. Colourway 0 and 1 are the two sets of docs/WARDROBE.md that carry it. Used by examples/bake_picks.rs only, so no gun's pack hangs on it.
#![allow(dead_code, unused_imports)] // some finishes and noises wait for their pickaxe
pub use pal_bake::noise::{fbm2, fbm3, noise2, noise3};
pub use pal_bake::*;
pub use pal_core::glam::*;
pub use pal_core::math::{hash2, lerp, saturate, smoothstep, worley2};
use pal_bake::preview::{half, row, View};
use pal_core::Image;
pub use pal_gear::picks::kit::SculptPart;
use pal_gear::picks::kit::{sweep, Pick, HEAD};
use std::path::Path;

#[path = "picks/adze.rs"] mod adze;
#[path = "picks/conductor.rs"] mod conductor;
#[path = "picks/gaff.rs"] mod gaff;
#[path = "picks/icebeak.rs"] mod icebeak;
#[path = "picks/mattock.rs"] mod mattock;
#[path = "picks/sieve.rs"] mod sieve;
#[path = "picks/stakemaul.rs"] mod stakemaul;
#[path = "picks/striker.rs"] mod striker;
/// The recipe of a pickaxe by its short name.
pub fn recipe(name: &str) -> Recipe {
    match name {
        "adze" => adze::recipe, "conductor" => conductor::recipe, "gaff" => gaff::recipe, "icebeak" => icebeak::recipe,
        "mattock" => mattock::recipe, "sieve" => sieve::recipe, "stakemaul" => stakemaul::recipe, "striker" => striker::recipe, _ => |_| None,
    }
}

/// Another material laid over by `k`.
pub fn over(o: &mut Px, k: f32, col: u32, rough: f32, metal: f32) {
    o.col = o.col.lerp(hex(col), k);
    o.rough = lerp(o.rough, rough, k);
    o.metal = lerp(o.metal, metal, k);
}
/// Skin and sweat where hands hold the handle: darker and smoother round palm and left hand.
pub fn held(l: Look<'static>, col: u32, k: f32) -> Look<'static> {
    l.with(move |s, o| {
        let near = |y: f32, r: f32| (-((s.p.y - y) / r).powi(2)).exp();
        let t = saturate((near(0.0, 0.055) + near(-0.150, 0.045)) * (0.45 + 1.1 * fbm3(s.p * 48.0, 3, 31)) * k);
        o.col = o.col.lerp(hex(col), t);
        o.rough -= 0.14 * t;
    })
}
/// Rust in spots that start in creases and on edges.
pub fn rusty(l: Look<'static>, k: f32, seed: u32) -> Look<'static> {
    l.with(move |s, o| {
        let t = k * smoothstep(0.56, 0.70, fbm3(s.p * 34.0, 4, seed) + 0.35 * (1.0 - s.ao) + 0.20 * s.edge.max(0.0));
        let f = fbm3(s.p * 160.0, 3, seed + 1);
        over(o, t, if f > 0.52 { 0x7A472B } else { 0x57331F }, 0.90, 0.0);
        o.h += 0.00015 * t * f;
    })
}
/// How the iron of one head rusts: strength, share of corners, share of edges, how much sits in the open, grain of the spots (1/m; stretched along the handle = runs).
pub struct Rust { k: f32, corner: f32, edge: f32, open: f32, grain: Vec3, seed: u32 }
fn rust_of(mesh: &str) -> Rust {
    let (k, corner, edge, open, grain, seed) = match mesh.rsplit('_').next().unwrap_or_default() {
        "striker" => (0.45, 0.90, 0.02, 0.0, Vec3::splat(85.0), 101),                // looked after: thin lines in the corners
        "stakemaul" => (0.75, 0.80, 0.16, 0.18, Vec3::splat(120.0), 211),              // fine freckles round rivets and hoop edges
        "conductor" => (0.80, 0.85, 0.06, 0.0, vec3(80.0, 14.0, 80.0), 307),          // years in the rain: it runs down
        "mattock" => (0.85, 0.95, 0.10, 0.06, Vec3::splat(40.0), 401),                 // broad and flaky out of the bolts' corners
        "gaff" => (0.95, 0.75, 0.24, 0.12, Vec3::splat(65.0), 503),                    // salt water: edges first
        "icebeak" => (0.50, 0.85, 0.05, 0.0, Vec3::splat(95.0), 601),
        "adze" => (0.60, 1.00, 0.04, 0.0, vec3(70.0, 24.0, 70.0), 701),
        _ => (0.90, 0.80, 0.16, 0.10, Vec3::splat(52.0), 809),
    };
    Rust { k, corner, edge, open, grain, seed }
}
fn corroded(l: Look<'static>, r: Rust) -> Look<'static> {
    l.with(move |s, o| {
        let n = fbm3(s.p * r.grain, 4, r.seed);
        let t = r.k * smoothstep(0.42, 0.66, r.open + 0.50 * n + r.corner * (1.0 - s.ao) + r.edge * s.edge.max(0.0));
        let f = fbm3(s.p * 210.0, 3, r.seed + 1);
        over(o, t, if f > 0.52 { 0x7F4A2C } else { 0x553220 }, 0.90, 0.0);
        o.h += 0.00018 * t * f;
    })
}
/// Metal beaten and scraped bright where it strikes: from `z0` to `z1` along the blow, world z (positive = the striking side).
pub fn struck(l: Look<'static>, z0: f32, z1: f32, col: u32, k: f32) -> Look<'static> {
    l.with(move |s, o| {
        let n = fbm2(vec2(s.p.x * 420.0, s.p.y * 300.0 + s.p.z * 25.0), 3, 31) - 0.5;
        let t = k * smoothstep(z0, z1, s.p.z + (fbm3(s.p * 55.0, 3, 21) - 0.5) * (z1 - z0));
        o.col = o.col.lerp(hex(col) * (0.94 + 0.25 * n), t);
        o.rough = lerp(o.rough, 0.36 + 0.2 * n, t);
        o.metal = lerp(o.metal, 1.0, t);
        o.h -= 0.00005 * t;
    })
}

/// Solid wood: growth rings round a pith run through the whole piece, so every face, cut and bend shows the grain a real one would.
/// `blow` = the fibres follow the blow (heads) instead of the handle and its bent foot.
pub fn wood(l: Look<'static>, dark: u32, k: f32, blow: bool, seed: u32) -> Look<'static> {
    l.with(move |s, o| {
        let (a, c) = if blow { (s.p.z, vec2(s.p.x - 0.010, s.p.y - HEAD + 0.014)) } else { (s.p.y, vec2(s.p.x - 0.027, -s.p.z - sweep(s.p.y) + 0.034)) };
        let bend = |n: u32| fbm3(vec3(c.x * 22.0, c.y * 22.0, a * 4.5), 3, seed + n) - 0.5;
        let r = ((c + vec2(bend(0), bend(1)) * 0.013).length() / 0.0040).rem_euclid(1.0);
        let late = smoothstep(0.35, 0.92, r) * smoothstep(1.0, 0.94, r);
        let pore = noise3(vec3(c.x * 900.0, c.y * 900.0, a * 38.0), seed + 2);
        let t = saturate(late * 0.72 + (pore - 0.60).max(0.0) * 0.9) * k;
        o.col = tint(o.col.lerp(hex(dark), t), (fbm3(vec3(c.x * 60.0, c.y * 60.0, a * 6.0), 2, seed + 3) - 0.5) * 0.30);
        o.h -= (late * 0.00014 + (pore - 0.6).max(0.0) * 0.0002) * k;
        o.rough += t * 0.14;
    })
}

/// Finish by material family. `col` = one colour, or one per colourway.
pub fn finish(kind: &str, col: impl Into<Tone>) -> Look<'static> {
    match kind {
        // forge scale: dark, warm and barely metallic; bright only on the edges that knock on stone
        "forged" => Look::new(col, 0.56, 0.45).mottle(0.34, 0.035, 5).light(0.9).wear(0xA3A29C, 0.38, 1.0, 0.50, 8).dirt(0x231C17, 0.85),
        "steel_edge" => Look::new(col, 0.33, 1.0).mottle(0.25, 0.05, 5).brushed(1.0, 4).light(0.6).wear(0xC2C7C7, 0.30, 1.0, 0.45, 8).dirt(0x3B332C, 0.6),
        "steel" => Look::new(col, 0.40, 0.95).mottle(0.32, 0.03, 5).brushed(0.6, 4).light(0.7).wear(0xA9B0B3, 0.34, 1.0, 0.40, 8).dirt(0x241D18, 0.95),
        "cast" => Look::new(col, 0.62, 0.35).mottle(0.40, 0.06, 5).grain(0.0013, 0.9, 2).light(0.9).wear(0x9FA2A2, 0.36, 1.0, 0.50, 8).dirt(0x211A15, 0.9),
        "brass" => Look::new(col, 0.36, 1.0).mottle(0.42, 0.05, 6).brushed(0.35, 5).light(0.8)
            // tarnish gathers low and in corners, brown first, a breath of verdigris in the deepest ones
            .with(|s, o| {
                let n = fbm3(s.p * 30.0, 4, 17);
                let t = saturate(smoothstep(0.42, 0.72, n + 0.75 * (1.0 - s.ao) - 0.35 * s.edge.max(0.0)));
                over(o, 0.62 * t, 0x6B4A22, 0.60, 0.55);
                over(o, 0.55 * smoothstep(0.55, 0.95, (1.0 - s.ao) * 1.5 + (n - 0.5)), 0x5E8274, 0.85, 0.0);
            })
            .wear(0xF1D38C, 0.24, 1.0, 0.55, 8).dirt(0x2C1F10, 0.75),
        "enamel" => Look::new(col, 0.40, 0.0).mottle(0.20, 0.04, 3).light(0.85).chips(0x8F949A, 0.36, 0.9, 0.32, 12).dirt(0x2A211B, 0.8),
        "timber" | "timber_z" => held(wood(Look::new(col, 0.58, 0.0).mottle(0.25, 0.12, 4), 0x3B2114, 0.48, kind == "timber_z", 6).light(0.95).wear(0xB08A60, 0.5, 0.0, 0.24, 3).dirt(0x24170F, 0.85), 0x3A2416, 0.42),
        "leather" => held(Look::new(col, 0.66, 0.0).mottle(0.4, 0.05, 7).hide(0.0021, 0.40).light(1.0).wear(0xA8764E, 0.5, 0.0, 0.34, 5).dirt(0x20160F, 0.85), 0x2E1D15, 0.38),
        "cord" => held(Look::new(col, 0.90, 0.0).weave(Weave::Twill, 0.0022, 0.8).mottle(0.30, 0.03, 4).light(0.9).fade(0.4).dirt(0x3A2A1C, 0.9), 0x3A2B1B, 1.2),
        // hemp soaked in tar: nearly black in the lay, brown and dry where hands and stone rub it
        "tarred" => held(Look::new(col, 0.72, 0.0).mottle(0.45, 0.03, 4).light(1.0).fade(0.55).wear(0x9A7B55, 0.92, 0.0, 0.30, 9).dirt(0x1F1815, 0.8), 0x33261E, 0.6),
        "webbing" => Look::new(col, 0.88, 0.0).weave(Weave::Twill, 0.0024, 1.0).mottle(0.25, 0.03, 4).light(0.9).fade(0.5).dirt(0x3A2A20, 0.8),
        "copper" => Look::new(col, 0.42, 1.0).mottle(0.50, 0.04, 6).light(0.8)
            .with(|s, o| {
                let n = fbm3(s.p * 42.0, 4, 23);
                over(o, 0.60 * smoothstep(0.45, 0.70, n), 0x5A3524, 0.60, 0.5);
                over(o, 0.50 * smoothstep(0.60, 0.74, n + 0.25 * (1.0 - s.ao)), 0x5C8A7C, 0.85, 0.0);
            })
            .wear(0xE0A070, 0.30, 1.0, 0.45, 8).dirt(0x2A1C14, 0.6),
        "rubber" => Look::new(col, 0.80, 0.0).mottle(0.22, 0.03, 4).grain(0.0011, 1.0, 7).light(0.7).fade(0.25).dirt(0x6A5A46, 0.35),
        // bone-white resin over glass cloth: faint weave under the gloss, scratched where it is set down
        "resin" => held(Look::new(col, 0.38, 0.0).mottle(0.14, 0.05, 3).weave(Weave::Plain, 0.0030, 0.25).light(0.85).scuffs(0x9C9280, 0.030, 0.5, 5).wear(0xA79F8E, 0.70, 0.0, 0.35, 6).dirt(0x4B3F31, 0.75), 0x8B7F69, 0.6),
        "ceramic" => Look::new(col, 0.16, 0.0).mottle(0.10, 0.04, 3).light(0.75).chips(0xC7B49A, 0.85, 0.0, 0.20, 12).dirt(0x3B332C, 0.7),
        _ => Look::new(col, 0.60, 0.0).mottle(0.2, 0.04, 3).light(0.8).dirt(0x2A221C, 0.8),
    }
}

/// Paint in place of bare wood or metal: a band between `a` and `b` of `along(p)`, its edges broken by wear.
pub fn painted(l: Look<'static>, along: fn(Vec3) -> f32, a: f32, b: f32, col: impl Into<Tone>) -> Look<'static> {
    let col = col.into();
    l.with(move |s, o| {
        let t = along(s.p) + 0.0012 * (fbm3(s.p * 90.0, 2, 3) - 0.5);
        let inside = cov((t - a).abs().max((b - t).abs()) - (b - a), 0.0006);
        // rubbed off on edges and in long patches
        let gone = smoothstep(0.62, 0.70, fbm3(s.p * 95.0, 4, 61) + 0.45 * s.edge.max(0.0) + 0.10 * s.form);
        let grain = o.col.dot(vec3(0.3, 0.59, 0.11)) * 0.7 + 0.55;
        let k = inside * (1.0 - 0.92 * gone);
        o.col = o.col.lerp(col.at(s.way) * grain.clamp(0.72, 0.96), k);
        o.rough = lerp(o.rough, 0.52, k);
        o.metal = lerp(o.metal, 0.0, k);
    })
}

/// A recipe of the pickaxe's own for one part; None = the finish of its family.
pub type Recipe = fn(&SculptPart) -> Option<Look<'static>>;

pub fn hero(pick: &Pick, recipe: Recipe, ways: u32) -> (Hero<'static>, Vec<(pal_core::MeshData, f32)>) {
    let parts = pick.sculpt();
    let far = Pick::far(&parts);
    let mut h = Hero::new(pick.mesh, 2048).ways(ways);
    for p in parts {
        let look = recipe(&p).unwrap_or_else(|| finish(p.kind, p.col));
        let look = if matches!(p.kind, "forged" | "cast") { corroded(look, rust_of(pick.mesh)) } else { look };
        h = h.part(Part::new(p.name, p.low, Src::Mesh(p.high)).look(look).reach(0.006).hard(60.0, 38.0).grain(p.grain));
    }
    (h, far)
}

/// Bake one pickaxe: pack in shots/hero/, sheets in shots/picks/. `name` is the short one ("striker").
pub fn run(name: &str, pick: &Pick, recipe: Recipe, ways: u32) {
    let draft = std::env::args().any(|a| a == "--draft");
    let asset = format!("pickaxe_{name}_0");
    let dir = "shots/picks";
    for d in [dir, "shots/hero"] { let _ = std::fs::create_dir_all(d); }
    let (h, far) = hero(pick, recipe, ways);
    for p in &h.parts { println!("  {:10} {} triangles", p.name, p.mesh.tris()) }
    let b = if draft { h.draft() } else { h }.bake();
    println!("{asset}: {}", b.stats);
    sheets(&b, &format!("{dir}/{name}"));
    if draft { return }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let file = format!("shots/hero/{}", key::file_name(&asset, key::key(&crates, &asset)));
    match b.pack(11.0, far).save(Path::new(&file)) {
        Ok(()) => println!("wrote {file}"),
        Err(e) => { eprintln!("{file}: {e}"); std::process::exit(1) }
    }
}

/// `_whole`: both sides, front, back, the player's view. `_near`: head from three sides, joint, grip, foot. `_shape`: clay and the slot-size outline.
fn sheets(b: &Baked, path: &str) {
    let v = |x: f32, y: f32, z: f32| vec3(x, y, z);
    let shot = |d: Vec3, at: Vec3, half_height: f32, mode: u32, way: usize, size: (u32, u32)| {
        let far = 14.0f32;
        let side = if d.x < 0.0 { -1.0 } else { 1.0 };
        let sun = v(0.75 * side, 0.62, if d.z > 0.3 { 0.35 } else { -0.25 });
        preview::render(b, &View { sun, mode, way, ..View::new(at + d.normalize() * far, at, (half_height / far).atan().to_degrees() * 2.0, size.0, size.1) })
    };
    let save = |im: Image, what: &str| { let p = format!("{path}_{what}.png"); if let Err(e) = im.save_png(&p) { eprintln!("{p}: {e}") } };
    let middle = v(0.0, 0.122, 0.0);
    let last = b.albedo.len() - 1;
    let whole = [(Vec3::X, 0), (v(-0.8, 0.35, 0.8), last), (v(0.10, 0.12, 1.0), 0), (v(0.55, 0.40, -0.9), 0)];
    save(row(&whole.map(|(d, way)| shot(d, middle, 0.43, 0, way, (740, 900)))), "whole");
    let head = v(0.0, HEAD, 0.0);
    let near = [(v(1.0, 0.30, 0.65), head + v(0.0, 0.0, 0.15), 0.155), (v(1.0, 0.35, -0.7), head + v(0.0, -0.02, -0.15), 0.165), (v(-1.0, 0.45, 0.5), head, 0.17),
        (v(1.0, 0.10, 0.25), v(0.0, 0.30, 0.0), 0.12), (v(1.0, 0.15, 0.2), v(0.0, 0.03, 0.0), 0.12), (v(1.0, 0.10, -0.3), v(0.0, -0.18, 0.0), 0.10)];
    let mut o = Image::new(2100, 1240);
    for (i, (d, at, k)) in near.into_iter().enumerate() { o.blit(&shot(d, at, k, 0, 0, (700, 620)), i as u32 % 3 * 700, i as u32 / 3 * 620) }
    save(o, "near");
    let mut o = row(&[shot(v(1.0, 0.25, 0.45), middle, 0.42, 2, 0, (700, 860)), shot(v(1.0, 0.35, 0.65), head, 0.20, 2, 0, (860, 860)), Image::new(400, 860)]);
    for (n, d) in [Vec3::X, v(0.55, 0.40, -0.9)].into_iter().enumerate() { outline(b, d, middle, &mut o, (1580, 20 + n as u32 * 420)) }
    save(o, "shape");
    save(row(&[half(&b.albedo[0]), half(&b.normal), half(&b.orm), half(&b.layout)]), "maps");
}
/// Black outline at 64 pixels, five times enlarged and once at its real size.
fn outline(b: &Baked, d: Vec3, at: Vec3, o: &mut Image, corner: (u32, u32)) {
    use pal_preview::Shot;
    let dark = b.mesh.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = pal_core::Mat::Flat as u8; v.emis = 0 });
    let im = pal_preview::render(&[dark], &Shot { eye: at + d.normalize() * 4.4, target: at, fov_deg: 11.0, size: (512, 512), ground: false, transparent: true });
    for y in 0..64u32 { for x in 0..64u32 {
        let cover: u32 = (0..64).map(|k| im.px[((y * 8 + k / 8) * 512 + x * 8 + k % 8) as usize][3] as u32).sum();
        let g = 228 - (cover / 64 * 228 / 255) as u8;
        for j in 0..5 { for i in 0..5 { let at = ((corner.1 + y * 5 + j) * o.w + corner.0 + x * 5 + i) as usize; o.px[at] = [g, g, g, 255] } }
        let at = ((corner.1 + 340 + y) * o.w + corner.0 + 130 + x) as usize;
        o.px[at] = [g, g, g, 255];
    } }
}
