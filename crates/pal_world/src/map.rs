//! Painted top-down map: a surveyor's gouache chart of the generated island. 2048 x 2048, north (-Z) up, 1 px = 1 m, light from the north-west.
use crate::biome::{gfb, gn};
use crate::plan::*;
use crate::terrain::{Ground, NV};
use pal_core::math::*;
use pal_core::*;
use rayon::prelude::*;

const N: usize = 2048;
/// Paint per splat layer: grass, meadow, dirt, sand, rock, snow, road, farmland.
const PAINT: [Vec3; 8] = [vec3(126., 172., 80.), vec3(202., 188., 104.), vec3(186., 156., 110.), vec3(240., 219., 168.), vec3(158., 149., 158.), vec3(243., 247., 250.), vec3(120., 121., 134.), vec3(158., 116., 78.)];
const INK: Vec3 = vec3(52., 48., 84.);
/// Direction toward the painted light (x, up, z).
const SUN: Vec3 = vec3(-0.50, 0.72, -0.48);

/// Exact Euclidean distance (cells) to the nearest `true`, one row pass then one column pass, capped at `cap`.
fn distance(m: &[bool], n: usize, cap: f32) -> Vec<f32> {
    let mut g = vec![0.0f32; n * n]; g.par_chunks_mut(n).enumerate().for_each(|(j, r)| { let s = &m[j * n..(j + 1) * n]; let mut d = cap; for i in 0..n { d = if s[i] { 0.0 } else { (d + 1.0).min(cap) }; r[i] = d } d = cap; for i in (0..n).rev() { d = if s[i] { 0.0 } else { (d + 1.0).min(cap) }; r[i] = r[i].min(d) } });
    let mut o = vec![0.0f32; n * n]; let k = cap as i32; o.par_chunks_mut(n).enumerate().for_each(|(j, r)| { for v in r.iter_mut() { *v = cap * cap } for e in -k..=k { let q = j as i32 + e; if q < 0 || q >= n as i32 { continue } let s = &g[q as usize * n..(q as usize + 1) * n]; let ee = (e * e) as f32; for (v, d) in r.iter_mut().zip(s) { *v = v.min(d * d + ee) } } for v in r.iter_mut() { *v = v.sqrt() } }); o }
fn half_sample(f: &[f32], x: f32, y: f32) -> f32 { let n = N / 2; let (u, v) = ((x * 0.5 - 0.25).clamp(0.0, n as f32 - 1.001), (y * 0.5 - 0.25).clamp(0.0, n as f32 - 1.001)); let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let k = j * n + i; lerp(lerp(f[k], f[k + 1], a), lerp(f[k + n], f[k + n + 1], a), b) }

#[derive(Clone, Copy)]
enum Mark { /// crown: colour, conifer, radius factor
    Crown(Vec3, bool, f32), /// stone: colour
    Stone(Vec3), /// flat rectangle: colour, brighter edge line
    Slab(Vec3, f32), /// pitched roof panel, low edge at local -Z
    Slope(Vec3), Disc(Vec3), Skip }
fn mark(name: &str) -> (u8, Mark) { use Mark::*; let v = vec3; // (paint order, kind)
    let name = match name.strip_prefix("clutter/") { Some(n) => n.split('.').next().unwrap_or(n), None => name }; // `.b`, `.c`... are the same thing with another number
    if let Some(n) = name.strip_prefix("nature/") { let p = |s: &str| n.starts_with(s); return if p("oak_snow") { (5, Crown(v(206., 220., 226.), false, 1.0)) } else if p("oak") { (5, Crown(v(104., 156., 66.), false, 1.0)) } else if p("maple_c") || p("maple_old") { (5, Crown(v(188., 72., 62.), false, 1.0)) } else if p("poplar") { (5, Crown(v(118., 160., 72.), false, 1.1)) } else if p("maple_b") || p("maple_young") { (5, Crown(v(226., 142., 62.), false, 1.0)) } else if p("maple") { (5, Crown(v(126., 170., 74.), false, 1.0)) } else if p("birch") { (5, Crown(v(154., 186., 88.), false, 1.05)) } else if p("pine_snow") { (5, Crown(v(196., 217., 224.), true, 1.1)) } else if p("pine") { (5, Crown(v(66., 124., 92.), true, 1.15)) } else if p("palm") { (5, Crown(v(134., 180., 88.), true, 0.95)) } else if p("dead") { (5, Crown(v(158., 142., 122.), true, 0.6)) } else if p("bush_snow") { (4, Crown(v(214., 226., 232.), false, 1.0)) } else if p("bush") { (4, Crown(v(110., 158., 68.), false, 1.0)) } else if p("rock_snow") { (1, Stone(v(226., 232., 240.))) } else if p("rock") || p("cliff") || p("arch") || p("sea_stack") { (1, Stone(v(164., 154., 162.))) } else if p("reeds") { (4, Crown(v(188., 172., 98.), false, 0.8)) } else { (0, Skip) } }
    if let Some(k) = name.strip_prefix("kit/") { let (st, part) = k.split_once('/').unwrap_or((k, "")); let part = part.split('.').next().unwrap_or(part); let c = match st { "suburb" => v(112., 110., 146.), "brick" => v(206., 108., 72.), "barn" => v(160., 176., 182.), "modern" => v(228., 224., 208.), "industrial" => v(226., 212., 180.), "thatch" => v(196., 168., 112.), _ => v(134., 110., 98.) };
        return match part { "roof_slope" | "gable_end_l" | "gable_end_r" | "hip_l" | "hip_r" => (3, Slope(c)), "roof_flat" => (2, Slab(c * 0.96, 0.0)), "parapet" => (3, Slab(c * 1.08, 0.0)), "roof_ridge" | "ridge_end_l" | "ridge_end_r" => (4, Slab(c * 1.16, 0.0)), "porch" | "awning" => (2, Slab(v(226., 206., 176.), 0.0)), "chimney" => (4, Slab(v(150., 92., 78.), 0.0)), _ => (0, Skip) } }
    match name.rsplit('/').next().unwrap_or("") { "dam_wall" | "dam_pier" => (3, Slab(v(222., 117., 78.), 0.0)), "dock" | "dock_inner" => (1, Slab(v(196., 160., 114.), 0.12)), "bridge_segment" => (1, Slab(v(214., 200., 176.), 0.25)), "shipping_container" | "container_open" => (2, Slab(v(248., 248., 248.), 0.2)), "silo" | "water_tower" => (3, Disc(v(198., 208., 210.))), "lighthouse" => (3, Disc(v(248., 238., 214.))), "clock_tower" => (3, Slab(v(206., 122., 88.), 0.3)), "fountain" => (2, Disc(v(120., 196., 200.))), "crane" => (3, Slab(v(232., 92., 62.), 0.2)), "radio_mast" | "windpump" => (3, Slab(v(236., 110., 80.), 0.2)), "antenna_dish" => (3, Disc(v(238., 240., 240.))), "greenhouse" => (2, Slab(v(184., 224., 222.), 0.2)), "gas_canopy" => (3, Slab(v(238., 224., 196.), 0.2)), "solar_panel" => (2, Slab(v(74., 92., 142.), 0.1)), "car_sedan" | "car_pickup" | "van" | "tractor" | "boat_small" => (2, Slab(v(240., 236., 228.), 0.15)), "hay_round" | "hay_bale" | "bale_stack" | "bale_rounds" | "root_clamp" => (2, Disc(v(230., 200., 116.))), "hedge" => (2, Slab(v(92., 138., 66.), 0.0)), "wall_stone" | "stone_heap" | "sandbags" => (1, Slab(v(176., 168., 168.), 0.0)), "fence_wood" | "fence_picket" | "fence_chain" => (1, Slab(v(206., 190., 160.), 0.0)), "tent" => (2, Slab(v(232., 160., 72.), 0.2)), "market_stall" => (2, Slab(v(240., 226., 200.), 0.2)), "crate_stack" | "dumpster" => (1, Slab(v(184., 146., 98.), 0.1)), _ => (0, Skip) }
}
/// One thing to stamp on the map: centre, half extents along its axes, axis u, top height above ground.
struct Item { c: Vec2, h: Vec2, u: Vec2, top: f32, tint: Vec3, shade: f32, seed: f32, mark: Mark, order: u32 }

fn mixc(a: &mut Vec3, b: Vec3, k: f32) { *a += (b - *a) * k }

/// 2048 x 2048, north (-Z) up, 1 px = 1 m.
pub fn paint(g: &Ground, plan: &Plan, objs: &[WorldObject], reg: &MeshRegistry) -> Image {
    let hf = &g.t.hf.h; let n2 = N / 2; let hn = NV;
    let level = |x: f32, z: f32| g.water.iter().find(|w| (x - w.center.x).abs() <= w.half.x && (z - w.center.y).abs() <= w.half.y).map_or(0.0, |w| w.level);
    let wet: Vec<bool> = (0..n2 * n2).into_par_iter().map(|k| { let (i, j) = (k % n2 * 2 + 1, k / n2 * 2 + 1); hf[j * hn + i] < level(i as f32 - WORLD_HALF, j as f32 - WORLD_HALF) }).collect(); let dry: Vec<bool> = wet.iter().map(|w| !w).collect();
    let (to_land, to_water) = rayon::join(|| distance(&dry, n2, 44.0), || distance(&wet, n2, 6.0));
    // stamps
    let marks: Vec<(u8, Mark)> = reg.meshes.iter().map(|m| mark(&m.name)).collect();
    let mut items: Vec<Item> = objs.par_iter().enumerate().filter_map(|(k, o)| { let (ord, m) = marks[o.mesh.0 as usize]; if matches!(m, Mark::Skip) { return None } let a = reg.asset(o.mesh); let r = o.rot * Vec3::X; let f = o.rot * Vec3::Z; let c = o.pos + o.rot * ((a.min + a.max) * 0.5 * o.scale); let h = (a.max - a.min) * 0.5 * o.scale; let c = vec2(c.x, c.z); let gh = g.h(c).max(0.0);
        let shade = if matches!(m, Mark::Slope(_)) { (o.rot * vec3(0.0, 0.894, -0.447)).dot(SUN.normalize()) } else { 0.0 }; let _ = f;
        Some(Item { c, h: vec2(h.x, h.z), u: vec2(r.x, r.z).normalize_or(Vec2::X), top: (o.pos.y + a.max.y * o.scale - gh).clamp(0.0, 40.0), tint: vec3(o.tint[0] as f32, o.tint[1] as f32, o.tint[2] as f32) / 255.0, shade, seed: hash2(k as i32, 3, 19), mark: m, order: (ord as u32) << 24 | ((c.y + WORLD_HALF).clamp(0.0, 2047.0) as u32) << 8 | (k as u32 & 255) }) }).collect();
    items.par_sort_by_key(|i| i.order);
    // soft shadows thrown to the south-east, one buffer for everything that stands up
    let mut shadow = vec![0u8; N * N]; const BAND: usize = 64;
    let blds: Vec<(Vec2, Vec2, f32)> = plan.blds.iter().map(|b| { let (lo, hi) = b.rect(); (lo + WORLD_HALF, hi + WORLD_HALF, b.storeys as f32 * 4.0) }).collect();
    shadow.par_chunks_mut(N * BAND).enumerate().for_each(|(b, s)| { let (y0, y1) = ((b * BAND) as f32, ((b + 1) * BAND) as f32); let mut put = |lo: Vec2, hi: Vec2, f: &dyn Fn(Vec2) -> f32| { for y in lo.y.floor().max(y0) as i32..(hi.y.ceil().min(y1)) as i32 { for x in lo.x.floor().max(0.0) as i32..hi.x.ceil().min(N as f32) as i32 { let v = f(vec2(x as f32 + 0.5, y as f32 + 0.5)); if v > 0.0 { let k = (y as usize - b * BAND) * N + x as usize; s[k] = s[k].max((v.min(1.0) * 255.0) as u8) } } } };
        for (lo, hi, h) in &blds { let l = (h * 0.55).min(9.0); if hi.y + l + 1.0 < y0 || lo.y - 1.0 > y1 { continue } put(*lo - 1.0, *hi + l + 1.0, &|p| { let mut m = 0.0f32; for q in 0..=6 { let o = l * q as f32 / 6.0; let c = (lo.min(*hi) + *hi) * 0.5 + o; let e = (p - c).abs() - (*hi - *lo) * 0.5; m = m.max(saturate(0.8 - e.max_element())) } m * 0.75 }) }
        for i in &items { let r = i.h.max_element(); let l = (i.top * 0.42).min(7.0); let c = i.c + WORLD_HALF; if c.y + r + l + 2.0 < y0 || c.y - r - 2.0 > y1 { continue } match i.mark { Mark::Crown(_, _, f) => { let r = r * f; let q = c + l * 0.62; put(q - r - 1.0, q + r + 1.0, &|p| saturate((r - p.distance(q)) * 0.6 + 0.4) * 0.62) } Mark::Stone(_) | Mark::Disc(_) => { let r = i.h.element_sum() * 0.45; let q = c + l * 0.5; put(q - r - 1.0, q + r + 1.0, &|p| saturate((r - p.distance(q)) * 0.6 + 0.4) * 0.6) } Mark::Slab(..) if i.top > 1.2 && i.order >> 24 < 3 => { let q = c + (l * 0.6).max(1.0); let w = i.u.perp(); put(q - r - 1.5, q + r + 1.5, &|p| { let d = p - q; saturate(i.h.x + 0.5 - d.dot(i.u).abs()) * saturate(i.h.y + 0.5 - d.dot(w).abs()) * 0.55 }) } _ => {} } } });
    let mut im = Image::new(N as u32, N as u32); let sun = SUN.normalize();
    im.px.par_chunks_mut(N * BAND).enumerate().for_each(|(b, px)| { let mut buf = vec![Vec3::ZERO; px.len()];
        for (k, c) in buf.iter_mut().enumerate() { let (i, j) = (k % N, k / N + b * BAND); *c = ground(g, i, j, sun, &to_land, &to_water, shadow[j * N + i] as f32 / 255.0, &level) }
        let (y0, y1) = (b * BAND, ((b + 1) * BAND).min(N)); for f in &plan.paves { if f.cover == Cover::Field { field(g, f.lo + WORLD_HALF, f.hi + WORLD_HALF, y0, y1, &mut buf) } }
        for f in &plan.crops { crop(g, f, y0, y1, &mut buf) }
        for i in &items { stamp(i, y0, y1, &mut buf) }
        for (k, (o, c)) in px.iter_mut().zip(&buf).enumerate() { let (x, y) = ((k % N) as f32, (k / N + y0) as f32); let e = (vec2(x, y) / 1024.0 - 1.0).abs(); let v = 1.0 - 0.16 * smoothstep(0.86, 1.05, e.max_element()); let gr = 1.0 + 0.022 * (hash2(x as i32, y as i32, 77) - 0.5); let c = (*c * v * gr).clamp(Vec3::ZERO, Vec3::splat(255.0)); *o = [c.x as u8, c.y as u8, c.z as u8, 255] } });
    im
}

/// Land and sea colour of one pixel before anything is stamped on it.
#[allow(clippy::too_many_arguments)]
fn ground(g: &Ground, i: usize, j: usize, sun: Vec3, to_land: &[f32], to_water: &[f32], shadow: f32, level: &(impl Fn(f32, f32) -> f32 + Sync)) -> Vec3 {
    let hf = &g.t.hf.h; let q = j * NV + i; let h = hf[q]; let p = vec2(i as f32, j as f32); let lv = level(p.x - WORLD_HALF, p.y - WORLD_HALF); let at = |x: i32, y: i32| hf[(y.clamp(0, 2048) as usize) * NV + x.clamp(0, 2048) as usize]; let (x, y) = (i as i32, j as i32);
    if h < lv { // water: posterised depth washes with soft wobbling edges, foam rings along the shore
        let dl = half_sample(to_land, p.x, p.y) * 2.0; let dep = lv - h; let sea = lv == 0.0; let w = gfb(p / 46.0, 2, 501); let w2 = gn(p / 15.0, 503);
        let mut c = vec3(20., 92., 138.); let z = if sea { dep + 2.2 * w } else { dep * 0.85 + 0.9 };
        for (t, s, col) in [(17.5f32, 2.4f32, vec3(24., 112., 154.)), (11.0, 1.7, vec3(32., 138., 168.)), (6.4, 1.2, vec3(48., 164., 178.)), (3.3, 0.8, vec3(84., 192., 188.)), (1.5, 0.45, vec3(134., 217., 202.))] { let k = 1.0 - smoothstep(t - s, t + s, z); mixc(&mut c, col, k * 0.92) }
        mixc(&mut c, vec3(10., 70., 116.), 0.55 * smoothstep(20.0, 28.0, dep)); c *= 1.0 + 0.025 * w2 + 0.03 * w;
        let ring = |at: f32, wd: f32| 1.0 - smoothstep(wd * 0.4, wd, (dl - at).abs()); let foam = vec3(246., 250., 242.); let calm = sea && g.coast[q] > 12.0; mixc(&mut c, foam, if calm { 0.38 } else { 0.92 } * (1.0 - smoothstep(1.2, if calm { 2.2 } else { 2.8 }, dl + 0.5 * w2)));
        if sea && g.coast[q] < 8.0 { let br = smoothstep(-0.30, 0.10, gn(p / 21.0, 505)); mixc(&mut c, foam, 0.50 * br * ring(7.5 + 1.8 * w2 + 1.5 * w, 1.5)); let br = smoothstep(-0.05, 0.30, gn(p / 27.0, 507)); mixc(&mut c, foam, 0.30 * br * ring(15.0 + 3.0 * w2 + 3.0 * w, 1.4));
            if dl > 34.0 { let cell = (p / 40.0).floor(); let s = hash2(cell.x as i32, cell.y as i32, 511); if s > 0.80 { let o = (cell + 0.22 + 0.56 * vec2(hash2(cell.x as i32, cell.y as i32, 512), hash2(cell.x as i32, cell.y as i32, 513))) * 40.0; let d = p - o; let arc = d.y + 2.2 * (1.0 - (d.x / 6.5).powi(2)).max(0.0) * if d.x > 0.0 { 1.0 } else { 0.8 }; let k = (1.0 - smoothstep(0.35, 1.1, arc.abs())) * (1.0 - smoothstep(5.0, 7.5, d.x.abs())); mixc(&mut c, vec3(120., 190., 206.), 0.34 * k) } } }
        return c * (1.0 - 0.22 * shadow) }
    let (a, b, t) = (g.t.splat_a[q], g.t.splat_b[q], g.t.tint[q]); let mut c = Vec3::ZERO; for k in 0..4 { c += PAINT[k] * a[k] as f32 + PAINT[k + 4] * b[k] as f32 } c /= 255.0; let m = vec3(t[0] as f32, t[1] as f32, t[2] as f32) / 128.0; /* grass tint is scaled for the engine's exposure; the map keeps its hue, at map brightness */ let gs = saturate((a[0] as f32 + a[1] as f32) / 255.0); let m = m.lerp((m / vec3(0.92, 0.69, 0.50)).lerp(Vec3::ONE, 0.45), gs); let soft = (a[0] as f32 + a[1] as f32 * 0.7) / 255.0; c *= Vec3::ONE.lerp(m, 0.35 + 0.65 * soft);
    // relief: fine and broad slopes, warm in the light, violet in the shade, long shadows behind the massif
    let nrm = |r: i32| vec3(at(x - r, y) - at(x + r, y), 2.0 * r as f32 * 0.62, at(x, y - r) - at(x, y + r)).normalize(); let flat = sun.y; let l = (nrm(2).dot(sun) - flat) * 0.65 + (nrm(7).dot(sun) - flat) * 0.6; let mut cast = 0.0f32; if h > 5.0 { for s in [5.0f32, 10.0, 18.0, 30.0, 46.0, 66.0] { let r = at((p.x - s * 0.72) as i32, (p.y - s * 0.69) as i32) - h; cast = cast.max(r / s - 0.62) } } let cast = saturate(cast * 3.0);
    if l > 0.0 { mixc(&mut c, vec3(255., 247., 214.), (l * 0.95).min(0.5)) } let sh = (saturate(-l * 1.15) + cast * 0.38).min(0.80); c *= Vec3::ONE.lerp(vec3(0.40, 0.38, 0.62), sh);
    // brushwork
    let br = gfb(vec2(p.x * 0.8 + p.y * 0.6, p.y * 0.8 - p.x * 0.6) / vec2(30.0, 9.0), 2, 521); c *= 1.05 + 0.045 * br;
    // roads: dark casing
    let r = g.road[q] as f32 / 255.0; let mut ring = 0u8; for (dx, dy) in [(2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (-1, 1), (1, -1), (-1, -1)] { ring = ring.max(g.road[(y + dy).clamp(0, 2048) as usize * NV + (x + dx).clamp(0, 2048) as usize]) } let hard = b[2] as f32 / 255.0; let casing = (ring as f32 / 255.0 - r).max(0.0) * if hard > 0.1 || ring > 120 { 0.55 } else { 0.35 }; if r > 0.0 { let pale = if hard > 0.8 { vec3(148., 147., 158.) } else { vec3(222., 198., 152.) }; mixc(&mut c, pale, r * 0.8) } mixc(&mut c, INK * 1.35, casing);
    // ink contours every 20 m, heavier every 100 m
    let gr = vec2(at(x + 1, y) - at(x - 1, y), at(x, y + 1) - at(x, y - 1)).length() * 0.5; if h > 10.0 && gr > 0.025 && r < 0.2 { let f = h / 20.0; let n = f.round(); let d = (f - n).abs() * 20.0 / gr; let hv = (n as i32) % 5 == 0; mixc(&mut c, INK, (if hv { 0.50 } else { 0.34 }) * (1.0 - smoothstep(0.35, if hv { 1.5 } else { 1.05 }, d)) * (1.0 - smoothstep(1.4, 2.6, gr))) }
    // shore: thin cream rim, damp line behind it
    let dw = half_sample(to_water, p.x, p.y) * 2.0; if dw < 9.0 { let cliffy = smoothstep(0.7, 1.2, gr); mixc(&mut c, vec3(196., 164., 116.), 0.35 * (1.0 - smoothstep(1.5, 5.5, dw)) * (1.0 - cliffy)); mixc(&mut c, vec3(255., 244., 214.), if g.coast[q] > 14.0 { 0.40 } else { 0.85 } * (1.0 - smoothstep(0.9, 2.2, dw))); if cliffy > 0.0 { mixc(&mut c, INK, 0.35 * cliffy * (1.0 - smoothstep(1.0, 4.0, (dw - 3.0).abs()))) } }
    c * Vec3::ONE.lerp(vec3(0.50, 0.50, 0.70), shadow) }

/// A standing crop: its own colour, rows, lanes left open, a dark line where the field ends.
fn crop(g: &Ground, f: &CropField, y0: usize, y1: usize, buf: &mut [Vec3]) { if f.poly.len() < 3 { return } let (lo, hi) = f.bounds(); let (lo, hi) = (lo + WORLD_HALF, hi + WORLD_HALF); if hi.y < y0 as f32 || lo.y > y1 as f32 { return }
    let col = match f.kind { Crop::Wheat => vec3(232., 194., 92.), Crop::Barley => vec3(226., 206., 134.), Crop::Maize => vec3(126., 158., 62.), /* darker, so that it reads as a hedge with paths */ Crop::Maze => vec3(92., 128., 54.), Crop::Sunflower => vec3(244., 190., 48.), Crop::Lavender => vec3(158., 128., 204.), Crop::Poppy => vec3(222., 98., 74.), Crop::Reed => vec3(164., 168., 96.), Crop::Stubble => vec3(214., 184., 122.) }; let u = Quat::from_rotation_y(f.rows) * Vec3::X; let u = vec2(u.x, u.z);
    for y in (lo.y.max(y0 as f32) as usize)..=(hi.y.min(y1 as f32 - 1.0).max(0.0) as usize) { for x in lo.x.max(0.0) as usize..=hi.x.clamp(0.0, N as f32 - 1.0) as usize { let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - WORLD_HALF; let d = f.depth(p); if d <= 0.0 || y < y0 || g.road[y * NV + x] > 90 { continue } let mut c = col * (1.0 + 0.09 * (p.dot(u) * std::f32::consts::TAU / 5.0).sin()); if f.at(p) <= 0.0 { c = vec3(206., 176., 124.) } mixc(&mut c, vec3(112., 92., 60.), 0.5 * (1.0 - smoothstep(0.6, 2.0, d))); let k = &mut buf[(y - y0) * N + x]; let l = (k.element_sum() / 380.0).clamp(0.7, 1.1); mixc(k, c * l, 0.92) } } }
/// Furrows and crop colour of one farmland rectangle.
fn field(g: &Ground, lo: Vec2, hi: Vec2, y0: usize, y1: usize, buf: &mut [Vec3]) { if hi.y < y0 as f32 || lo.y > y1 as f32 { return } /* bare plough: what grows on it is painted by `crop` */ let crop = vec3(172., 128., 88.); let along = hash2(lo.x as i32, lo.y as i32, 542) > 0.5;
    for y in (lo.y.max(y0 as f32) as usize)..=(hi.y.min(y1 as f32 - 1.0) as usize) { for x in lo.x.max(0.0) as usize..=hi.x.min(N as f32 - 1.0) as usize { let w = g.t.splat_b[y * NV + x][3] as f32 / 255.0; if w < 0.02 { continue } let u = if along { x as f32 } else { y as f32 } + 0.8 * gn(vec2(x as f32, y as f32) / 40.0, 543); let st = (u * std::f32::consts::TAU / 5.0).sin(); let mut c = crop * (1.0 + 0.10 * st); let e = (x as f32 - lo.x).min(hi.x - x as f32).min(y as f32 - lo.y).min(hi.y - y as f32); mixc(&mut c, vec3(122., 104., 70.), 0.45 * (1.0 - smoothstep(0.8, 2.2, e))); let k = &mut buf[(y - y0) * N + x]; let l = (k.element_sum() / 380.0).clamp(0.6, 1.1); mixc(k, c * l, w * 0.9) } } }

fn stamp(i: &Item, y0: usize, y1: usize, buf: &mut [Vec3]) {
    let c = i.c + WORLD_HALF; let r = i.h.length() + 1.5; if c.y + r < y0 as f32 || c.y - r > y1 as f32 { return }
    let mut run = |f: &dyn Fn(Vec2, &mut Vec3)| for y in (c.y - r).floor().max(y0 as f32) as usize..(c.y + r).ceil().clamp(0.0, y1 as f32) as usize { for x in (c.x - r).floor().max(0.0) as usize..(c.x + r).ceil().clamp(0.0, N as f32) as usize { f(vec2(x as f32 + 0.5, y as f32 + 0.5) - c, &mut buf[(y - y0) * N + x]) } };
    let v = i.u.perp(); let cov = |d: Vec2| saturate(i.h.x + 0.5 - d.dot(i.u).abs()) * saturate(i.h.y + 0.5 - d.dot(v).abs());
    match i.mark {
        Mark::Crown(col, conifer, k) => { let r = i.h.max_element().min(i.h.element_sum() * 0.5 + 0.4) * k; let col = col * i.tint.lerp(Vec3::ONE, 0.25) * (0.93 + 0.14 * i.seed); let ph = i.seed * 40.0; run(&|d, o| { let l = d.length(); if l > r + 1.0 { return } let a = d.y.atan2(d.x); let rr = r * (1.0 + if conifer { 0.10 * (a * 7.0 + ph).sin() } else { 0.10 * (a * 4.0 + ph).sin() + 0.05 * (a * 7.0 - ph).sin() }); let k = saturate(rr - l + 0.5); if k <= 0.0 { return } let q = d / r; let lit = -(q.x * 0.62 + q.y * 0.62); let dome = (1.0 - q.length_squared()).max(0.0).sqrt(); let s = if conifer { 0.55 * lit + 0.35 * dome - 0.05 } else { 0.62 * lit + 0.30 * dome - 0.05 }; let mut c = col; if s > 0.0 { mixc(&mut c, vec3(250., 244., 178.), (s * 0.62).min(0.46)) } else { c *= Vec3::ONE.lerp(vec3(0.42, 0.50, 0.66), (-s * 1.25).min(0.85)) } c *= 1.0 - 0.22 * smoothstep(0.72, 1.0, l / rr); mixc(o, c, k * 0.97) }) }
        Mark::Stone(col) => { let ph = i.seed * 30.0; run(&|d, o| { let (a, b) = (d.dot(i.u) / i.h.x.max(0.4), d.dot(v) / i.h.y.max(0.4)); let l = (a * a + b * b).sqrt(); let t = b.atan2(a); let rr = 1.0 + 0.14 * (t * 5.0 + ph).sin(); let k = saturate((rr - l) * i.h.min_element().max(0.5) + 0.5); if k <= 0.0 { return } let s = -(d.x + d.y) / (i.h.element_sum()).max(0.8); let mut c = col * i.tint.lerp(Vec3::ONE, 0.5); if s > 0.05 { mixc(&mut c, vec3(255., 247., 226.), (s * 0.6).min(0.5)) } else { c *= Vec3::ONE.lerp(vec3(0.42, 0.40, 0.60), (0.12 - s).min(0.8)) } mixc(o, c, k) }) }
        Mark::Slab(col, edge) => { let col = col * i.tint; run(&|d, o| { let k = cov(d); if k <= 0.0 { return } let mut c = col; if edge > 0.0 { let e = (i.h.x - d.dot(i.u).abs()).min(i.h.y - d.dot(v).abs()); if e < 0.9 { if d.x + d.y < 0.0 { mixc(&mut c, vec3(255., 252., 240.), edge * 1.6) } else { c *= 1.0 - edge * 1.5 } } } mixc(o, c, k) }) }
        Mark::Slope(col) => { let col = col * i.tint; let s = i.shade - 0.72 * 0.894; run(&|d, o| { let k = cov(d); if k <= 0.0 { return } let mut c = col; if s > 0.0 { mixc(&mut c, vec3(255., 243., 214.), (s * 1.1).min(0.42)) } else { c *= Vec3::ONE.lerp(vec3(0.46, 0.44, 0.62), (-s * 1.9).min(0.75)) } let up = d.dot(v) * if i.u.perp().dot(v) > 0.0 { 1.0 } else { -1.0 }; c *= 1.0 + 0.05 * ((up * 2.6).sin()); mixc(o, c, k) }) }
        Mark::Disc(col) => { let r = i.h.element_sum() * 0.5; let col = col * i.tint; run(&|d, o| { let k = saturate(r - d.length() + 0.5); if k <= 0.0 { return } let s = -(d.x + d.y) / (r * 1.5).max(0.5); let mut c = col; if s > 0.0 { mixc(&mut c, Vec3::splat(255.0), s * 0.45) } else { c *= Vec3::ONE.lerp(vec3(0.5, 0.48, 0.66), -s * 0.8) } mixc(o, c, k) }) }
        Mark::Skip => {} } }
