//! Measures every registered mesh and prints one JSON object per line. Facts only: budgets and verdicts live in tools/asset_audit.py.
//! Usage: asset_audit [--world] [--textures] [--seed n]
use pal_core::{phys::*, *};
use std::{collections::HashMap, panic::{catch_unwind, AssertUnwindSafe}, time::Instant};

type Register = fn(&mut MeshRegistry);
fn groups() -> Vec<(&'static str, Register)> {
    #[allow(unused_mut)] let mut g: Vec<(&'static str, Register)> = vec![];
    #[cfg(feature = "gear")] g.push(("gear", pal_gear::register));
    #[cfg(feature = "props")] { g.push(("nature", pal_props::nature::register)); g.push(("kit", pal_props::kit::register)); g.push(("clutter", pal_props::clutter::register)); }
    #[cfg(feature = "build")] g.push(("build", pal_build::register));
    #[cfg(feature = "character")] g.push(("character", pal_character::register));
    g
}

fn esc(s: &str) -> String { s.chars().flat_map(|c| match c { '"' | '\\' => vec!['\\', c], c if (c as u32) < 32 => vec![' '], c => vec![c] }).collect() }
fn num(x: f32) -> String { if x.is_finite() { format!("{x:.4}") } else { "null".into() } }
fn list<T: ToString>(v: impl IntoIterator<Item = T>) -> String { format!("[{}]", v.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")) }
fn why(e: Box<dyn std::any::Any + Send>) -> String { e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "panic".into()) }
fn cutout(v: &Vertex) -> bool { (v.mat as usize) < material::MATS.len() && Mat::from_u8(v.mat).info().flags & material::M_CUTOUT != 0 }

#[derive(Default)]
struct LodFacts { verts: usize, tris: usize, bad_index: usize, nonfinite: usize, degenerate: usize, zero_normal: usize, flipped: usize, facing: usize, cards: usize, bad_mat: usize, bad_skin: usize, skinned: bool }

fn lod_facts(m: &MeshData) -> LodFacts {
    let n = m.verts.len(); let mut f = LodFacts { verts: n, tris: m.tris(), skinned: !m.skin.is_empty(), ..Default::default() };
    for v in &m.verts {
        if !v.pos.iter().chain(&v.uv).all(|x| x.is_finite() && x.abs() < 1e5) { f.nonfinite += 1 }
        if v.n().length() < 0.5 { f.zero_normal += 1 }
        if v.mat as usize >= material::MATS.len() { f.bad_mat += 1 }
    }
    if m.idx.len() % 3 != 0 { f.bad_index += 1 }
    for t in m.idx.chunks_exact(3) {
        if t.iter().any(|i| *i as usize >= n) { f.bad_index += 1; continue }
        let v = [0, 1, 2].map(|k| &m.verts[t[k] as usize]); let [a, b, c] = v.map(|v| v.p());
        let g = (b - a).cross(c - a); let e = (b - a).length_squared().max((c - a).length_squared()).max((c - b).length_squared());
        // Relative test: the height of the triangle is under 1/20000 of its longest edge, or it is under a tenth of a millimetre big.
        if !(g.length() > e * 5e-5 && e > 1e-8) { f.degenerate += 1; continue }
        if cutout(v[0]) { f.cards += 1; continue }
        f.facing += 1; let s = v[0].n() + v[1].n() + v[2].n(); if g.dot(s) < 0.0 { f.flipped += 1 }
    }
    if f.skinned { if m.skin.len() != n { f.bad_skin = n.max(1) } else { f.bad_skin = m.skin.iter().filter(|s| { let w: u32 = s.weights.iter().map(|x| *x as u32).sum(); !(250..=260).contains(&w) || s.joints.iter().zip(&s.weights).any(|(j, w)| *w > 0 && *j as usize >= skeleton::JN) }).count() } }
    f
}

/// Triangles in closed connected parts whose signed volume is negative (the part is inside out), and the number of closed parts.
fn inside_out(m: &MeshData) -> (usize, usize) {
    let n = m.verts.len(); if m.idx.iter().any(|i| *i as usize >= n) || m.verts.iter().any(|v| !v.p().is_finite()) { return (0, 0) }
    let mut weld: HashMap<[i64; 3], u32> = HashMap::new();
    let id: Vec<u32> = m.verts.iter().map(|v| { let l = weld.len() as u32; *weld.entry(v.pos.map(|x| (x as f64 * 8192.0).round() as i64)).or_insert(l) }).collect();
    let mut par: Vec<u32> = (0..weld.len() as u32).collect(); fn find(p: &mut [u32], mut i: u32) -> u32 { while p[i as usize] != i { p[i as usize] = p[p[i as usize] as usize]; i = p[i as usize] } i }
    let tris: Vec<[usize; 3]> = m.idx.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).filter(|t| { let [a, b, c] = t.map(|i| id[i]); a != b && b != c && a != c && !cutout(&m.verts[t[0]]) }).collect();
    let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
    for t in &tris { for k in 0..3 { let (a, b) = (id[t[k]], id[t[(k + 1) % 3]]); *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 }; let (x, y) = (find(&mut par, a), find(&mut par, b)); par[x as usize] = y } }
    let mut open = vec![false; par.len()]; for ((a, _), d) in &edges { if *d != 0 { let r = find(&mut par, *a); open[r as usize] = true } }
    let mut vol: HashMap<u32, (f64, f64, usize, Vec3)> = HashMap::new();
    for t in &tris { let r = find(&mut par, id[t[0]]); if open[r as usize] { continue } let p = t.map(|i| m.verts[i].p()); let v = vol.entry(r).or_insert((0.0, 0.0, 0, p[0]));
        let [a, b, c] = p.map(|q| q - v.3); v.0 += a.dot(b.cross(c)) as f64 / 6.0; v.1 += (b - a).cross(c - a).length() as f64; v.2 += 1 }
    // Ignore paper-thin double-sided sheets, whose volume is only rounding error.
    (vol.values().filter(|v| v.0 < -1e-4 * v.1.powf(1.5)).map(|v| v.2).sum(), vol.len())
}

/// Fingerprint of the shape alone: positions relative to the lowest corner in 0.1 mm steps, and the triangles. A recoloured or moved copy has the same one.
fn geometry(m: &MeshData) -> u64 {
    let mut h = 0xcbf29ce484222325u64; let mut e = |x: u32| for b in x.to_le_bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3) }; let lo = m.verts.iter().fold(Vec3::splat(f32::MAX), |a, v| a.min(v.p()));
    for v in &m.verts { for x in (v.p() - lo).to_array() { e((x * 1e4).round() as i32 as u32) } } for i in &m.idx { e(*i) } h
}

/// Can a standing player (radius 0.38, height 1.82) walk through the middle of the mesh along Z?
fn passable(s: &[Shape]) -> bool {
    let mut w = PhysWorld::new(HeightField::flat(9, 16.0, -50.0)); w.add_all(s, Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(0)); let mut out = vec![];
    (0..=20).all(|i| { let z = i as f32 * 0.1 - 1.0; w.capsule_contacts(vec3(0.0, 0.45, z), vec3(0.0, 1.44, z), RADIUS, &mut out, |_| false); out.is_empty() })
}
const RADIUS: f32 = 0.38;

fn shape_box(s: &Shape) -> (Vec3, Vec3) {
    match *s { Shape::Box { c, h, rot } => { let m = Mat3::from_quat(rot); let e = m.x_axis.abs() * h.x + m.y_axis.abs() * h.y + m.z_axis.abs() * h.z; (c - e, c + e) }
        Shape::Cyl { c, r, h } => (c - vec3(r, 0.0, r), c + vec3(r, h, r)), Shape::Sphere { c, r } => (c - r, c + r) }
}

fn audit(group: &str, a: &MeshAsset) {
    let l: Vec<LodFacts> = a.lods.iter().map(lod_facts).collect(); let (inv, closed) = a.lods.first().map_or((0, 0), inside_out);
    let excess = a.shapes.iter().map(shape_box).fold(0.0f32, |e, (lo, hi)| e.max((a.min - lo).max(hi - a.max).max_element()));
    let bad_shape = a.shapes.iter().filter(|s| { let (lo, hi) = shape_box(s); !(lo.is_finite() && hi.is_finite() && (hi - lo).min_element() > 0.0) }).count();
    let g = |f: &dyn Fn(&LodFacts) -> usize| list(l.iter().map(f));
    println!("{{\"mesh\":\"{}\",\"group\":\"{group}\",\"min\":{},\"max\":{},\"shapes\":{},\"bad_shapes\":{bad_shape},\"shape_excess\":{},\"passable\":{},\"lod_dist\":{},\"inside_out\":{inv},\"closed_parts\":{closed},\"skinned\":{},\"geo\":\"{:016x}\",\"verts\":{},\"tris\":{},\"bad_index\":{},\"nonfinite\":{},\"degenerate\":{},\"zero_normal\":{},\"flipped\":{},\"facing\":{},\"cards\":{},\"bad_mat\":{},\"bad_skin\":{}}}",
        esc(&a.name), list(a.min.to_array().map(num)), list(a.max.to_array().map(num)), a.shapes.len(), num(excess), passable(&a.shapes), list(a.lod_dist.iter().map(|x| num(*x))), l.first().is_some_and(|f| f.skinned), a.lods.first().map_or(0, geometry),
        g(&|f| f.verts), g(&|f| f.tris), g(&|f| f.bad_index), g(&|f| f.nonfinite), g(&|f| f.degenerate), g(&|f| f.zero_normal), g(&|f| f.flipped), g(&|f| f.facing), g(&|f| f.cards), g(&|f| f.bad_mat), g(&|f| f.bad_skin));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let has = |k: &str| args.iter().any(|a| a == k);
    let seed: u64 = args.iter().position(|a| a == "--seed").and_then(|i| args.get(i + 1)?.parse().ok()).unwrap_or(1);
    #[allow(unused_mut)] let mut all = MeshRegistry::new();
    for (name, f) in groups() {
        let t = Instant::now(); let mut r = MeshRegistry::new(); let e = catch_unwind(AssertUnwindSafe(|| f(&mut r))).err().map(why);
        let bytes: usize = r.meshes.iter().flat_map(|m| &m.lods).map(|l| l.verts.len() * 32 + l.idx.len() * 4 + l.skin.len() * 8).sum();
        println!("{{\"group\":\"{name}\",\"seconds\":{:.3},\"meshes\":{},\"mb\":{:.1},\"panic\":{}}}", t.elapsed().as_secs_f32(), r.meshes.len(), bytes as f32 / 1e6, e.map_or("null".into(), |e| format!("\"{}\"", esc(&e))));
        for m in &r.meshes { audit(name, m) }
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| all.merge(r))) { println!("{{\"error\":\"merging {name}: {}\"}}", esc(&why(e))) }
    }
    let _ = (&all, seed, has("--world"), has("--textures"));
    #[cfg(feature = "world")] if has("--world") {
        let hash = |w: &WorldData| { let mut h = 0xcbf29ce484222325u64; let mut e = |x: u32| h = (h ^ x as u64).wrapping_mul(0x100000001b3); for v in &w.terrain.hf.h { e(v.to_bits()) } for o in &w.objects { e(o.mesh.0); for x in o.pos.to_array().into_iter().chain(o.rot.to_array()).chain([o.scale]) { e(x.to_bits()) } } for l in &w.loot { for x in l.pos.to_array() { e(x.to_bits()) } } h };
        let t = Instant::now(); match catch_unwind(AssertUnwindSafe(|| pal_world::generate(seed, &all))) {
            Err(e) => println!("{{\"world\":{seed},\"panic\":\"{}\"}}", esc(&why(e))),
            Ok(w) => { let secs = t.elapsed().as_secs_f32(); let h = hash(&w); let again = catch_unwind(AssertUnwindSafe(|| pal_world::generate(seed, &all))).map(|w| hash(&w) == h).unwrap_or(false);
                let bad = w.objects.iter().filter(|o| !(o.pos.is_finite() && o.rot.is_normalized() && o.scale.is_finite() && o.scale > 0.0 && (o.mesh.0 as usize) < all.meshes.len())).count() + w.terrain.hf.h.iter().filter(|x| !x.is_finite()).count();
                let gnd = |p: Vec3| p.y - w.terrain.hf.height(p.x, p.z); let sunk = w.loot.iter().filter(|l| gnd(l.pos) < -0.5).count(); let wet = w.loot.iter().filter(|l| l.pos.y < 0.0).count(); let out = w.objects.iter().filter(|o| o.pos.x.abs().max(o.pos.z.abs()) > WORLD_HALF).count();
                let used: std::collections::HashSet<u32> = w.objects.iter().map(|o| o.mesh.0).collect(); let tris: usize = w.objects.iter().filter_map(|o| all.meshes.get(o.mesh.0 as usize)).filter_map(|m| m.lods.first()).map(|l| l.tris()).sum();
                println!("{{\"world\":{seed},\"seconds\":{secs:.3},\"objects\":{},\"solid\":{},\"loot\":{},\"pois\":{},\"invalid\":{bad},\"loot_below_ground\":{sunk},\"loot_below_sea\":{wet},\"outside\":{out},\"meshes_used\":{},\"mtris_lod0\":{:.1},\"deterministic\":{again}}}", w.objects.len(), w.objects.iter().filter(|o| o.solid).count(), w.loot.len(), w.pois.len(), used.len(), tris as f32 / 1e6) } }
    }
    #[cfg(feature = "textures")] if has("--textures") {
        let d = std::env::temp_dir().join(format!("pal_audit_tex_{}", std::process::id())); let _ = std::fs::create_dir_all(&d); let t = Instant::now();
        match catch_unwind(AssertUnwindSafe(|| pal_textures::build_materials(&d))) { Err(e) => println!("{{\"textures\":true,\"panic\":\"{}\"}}", esc(&why(e))),
            Ok(m) => { let secs = t.elapsed().as_secs_f32(); let want: usize = (0..m.mips).map(|i| { let s = (m.size >> i).max(1).div_ceil(4) as usize; s * s * 16 }).sum::<usize>() * m.layers as usize;
                println!("{{\"textures\":true,\"seconds\":{secs:.3},\"size\":{},\"mips\":{},\"layers\":{},\"want_layers\":{},\"mb\":{:.1},\"size_ok\":{}}}", m.size, m.mips, m.layers, material::MATS.len(), (m.albedo.len() + m.nrm.len()) as f32 / 1e6, m.albedo.len() == want && m.nrm.len() == want) } }
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod tests {
    use super::*; use pal_core::mesh::*;
    fn parts() -> Vec<(&'static str, MeshData)> { vec![("bbox", bbox(vec3(1.0, 2.0, 0.5), 0.05, 2)), ("sharp", bbox(vec3(1.0, 1.0, 1.0), 0.0, 1)), ("cylinder", cylinder(0.4, 0.3, 1.0, 16, 0.04)), ("sphere", sphere(0.5, 16)),
        ("tube", tube(&[Vec3::ZERO, Vec3::Y, vec3(0.5, 2.0, 0.0)], &[0.2, 0.1, 0.05], 10)), ("extrude", extrude(&[vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)], 0.3, 0.03))] }
    fn flip(mut m: MeshData) -> MeshData { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } m }
    #[test] fn toolkit_primitives_are_clean() { for (n, m) in parts() { let f = lod_facts(&m); assert_eq!((f.flipped, f.nonfinite, f.bad_index, f.zero_normal), (0, 0, 0, 0), "{n}"); let (inv, closed) = inside_out(&m); assert_eq!(inv, 0, "{n}"); assert!(closed >= 1, "{n} is not closed"); } }
    #[test] fn mirroring_stays_right_side_out() { for (n, m) in parts() { assert_eq!(inside_out(&m.mirrored_x().at(vec3(3.0, 0.0, 0.0))).0, 0, "{n}") } }
    #[test] fn inside_out_parts_are_found_even_when_normals_agree() { for (n, m) in parts() { let t = m.tris(); let bad = flip(m); assert!(lod_facts(&bad).flipped * 10 > t * 9, "{n}: winding against the normals");
        let agree = bad.smooth_normals(40.0); assert_eq!(lod_facts(&agree).flipped, 0, "{n}"); let whole = bbox(vec3(4.0, 4.0, 4.0), 0.1, 1).at(vec3(9.0, 0.0, 0.0)).with(agree); assert!(inside_out(&whole).0 * 10 >= t * 9, "{n}: signed volume") } }
    #[test] fn broken_data_is_counted() { let mut m = bbox(Vec3::ONE, 0.0, 1); m.verts[0].pos[1] = f32::NAN; m.verts[1].mat = 250; m.verts[2].nrm = [0; 4]; m.idx.extend([0, 1, 9999, 4, 4, 5]); m.skin = vec![SkinAttr { joints: [200, 0, 0, 0], weights: [255, 0, 0, 0] }; m.verts.len()];
        let f = lod_facts(&m); assert_eq!((f.nonfinite, f.bad_mat, f.zero_normal, f.bad_index), (1, 1, 1, 1)); assert!(f.degenerate >= 1 && f.bad_skin == m.verts.len()); assert_eq!(inside_out(&m), (0, 0)); }
    #[test] fn geometry_ignores_place_and_colour_but_not_shape() { let m = || cylinder(0.4, 0.3, 1.0, 16, 0.04); let g = geometry(&m()); assert_eq!(geometry(&m().at(vec3(0.5, 2.0, -1.0))), g);
        let mut c = m(); for v in &mut c.verts { v.col = [1, 2, 3, 4]; v.mat = 5 } assert_eq!(geometry(&c), g); let mut d = m(); d.verts[3].pos[0] += 0.002; assert_ne!(geometry(&d), g); assert_ne!(geometry(&cylinder(0.4, 0.3, 1.0, 17, 0.04)), g); }
    #[test] fn doorways() { let post = |x: f32, w: f32| Shape::boxy(vec3(x, 2.0, 0.0), vec3(w, 4.0, 0.25)); let top = Shape::boxy(vec3(0.0, 3.25, 0.0), vec3(1.3, 1.5, 0.25));
        assert!(passable(&[post(-1.575, 1.85), post(1.575, 1.85), top])); assert!(!passable(&[post(0.0, 5.0)])); assert!(!passable(&[post(-1.35, 2.0), post(1.35, 2.0)])); assert!(!passable(&[Shape::boxy(vec3(0.0, 1.6, 0.0), vec3(5.0, 0.2, 0.25))])); }
}
