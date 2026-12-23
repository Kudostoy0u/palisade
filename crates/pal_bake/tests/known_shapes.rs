//! The pipeline on shapes whose answer is known.
use pal_bake::unwrap::*;
use pal_bake::*;
use pal_core::glam::*;
use pal_core::hero;
use pal_core::mesh::*;

fn part(m: &MeshData) -> UnwrapPart<'_> { UnwrapPart { mesh: m, density: 1.0, hard: 60.0, label: None, cost: None, grain: Vec3::Y } }
fn area3(m: &MeshData) -> f32 { m.idx.chunks(3).map(|c| { let p = [0, 1, 2].map(|k| m.verts[c[k] as usize].p()); (p[1] - p[0]).cross(p[2] - p[0]).length() * 0.5 }).sum() }

#[test]
fn unwrap_never_overlaps_or_mirrors_and_keeps_every_triangle() {
    let shapes = [("cylinder", cylinder(0.1, 0.1, 0.5, 24, 0.0)), ("sphere", sphere(0.2, 24)), ("box", bbox(vec3(0.3, 0.2, 0.1), 0.01, 2)), ("torus", tube(&(0..=24).map(|i| { let a = i as f32 / 24.0 * std::f32::consts::TAU; vec3(a.cos() * 0.2, a.sin() * 0.2, 0.0) }).collect::<Vec<_>>(), &[0.05], 12))];
    for (n, m) in &shapes {
        let u = unwrap::unwrap(&[part(m)], 512, 4); assert!((area3(&u.mesh) - area3(m)).abs() < area3(m) * 1e-3, "{n}: lost area"); assert!(u.stretch < 0.30, "{n}: stretch {}", u.stretch);
        let mut own = vec![u32::MAX; 512 * 512];
        for (t, c) in u.mesh.idx.chunks(3).enumerate() { let q = [0, 1, 2].map(|k| Vec2::from(u.mesh.verts[c[k] as usize].uv) * 512.0); let a = (q[1] - q[0]).perp_dot(q[2] - q[0]); assert!(a > -1e-3, "{n}: mirrored triangle {a}"); if a < 1e-4 { continue } let (lo, hi) = (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2])); assert!(lo.min_element() >= 0.0 && hi.max_element() <= 512.0, "{n}: outside the atlas");
            for y in lo.y as usize..=(hi.y as usize).min(511) { for x in lo.x as usize..=(hi.x as usize).min(511) { let p = vec2(x as f32 + 0.5, y as f32 + 0.5); let (v, w) = ((q[2] - p).perp_dot(q[0] - p) / a, (q[0] - p).perp_dot(q[1] - p) / a); if v > 0.02 && w > 0.02 && v + w < 0.98 { let o = &mut own[y * 512 + x]; assert!(*o == u32::MAX || *o == t as u32, "{n}: overlap at {x},{y}"); *o = t as u32 } } } }
        // gap between charts: at least four texels
        for y in 0..512i32 { for x in 0..512i32 { let t = own[(y * 512 + x) as usize]; if t == u32::MAX { continue } for (dx, dy) in [(3, 0), (0, 3), (3, 3), (-3, 3)] { let (a, b) = (x + dx, y + dy); if a < 0 || a > 511 || b > 511 { continue } let s = own[(b * 512 + a) as usize]; if s != u32::MAX { assert_eq!(u.tri_chart[s as usize], u.tri_chart[t as usize], "{n}: charts closer than 4 texels") } } } }
    }
}
/// Texture normals decoded the way the shader does it must reproduce an analytic bump, on every island orientation.
#[test]
fn normals_survive_the_whole_chain() {
    let f = |p: Vec3| { let r = p.xz().length(); let a = p.z.atan2(p.x); (r - 0.1 - 0.003 * (a * 6.0).sin() * (p.y * 40.0).cos()).max(p.y - 0.4).max(-p.y) }; let low = sdf_mesh(vec3(-0.15, -0.05, -0.15), vec3(0.15, 0.45, 0.15), 0.012, |p| (p.xz().length() - 0.1).max(p.y - 0.4).max(-p.y), |_, _, _| {});
    let b = Hero::new("t", 512).part(Part::new("a", low, Src::field(f)).reach(0.012).look(Look::new(0x808080, 0.7, 0.0))).bake(); assert!(b.set.valid()); assert!(b.stats.missed < 0.02, "missed {}", b.stats.missed);
    let (mut n, mut bad, mut sum) = (0, 0, 0.0f32);
    for c in b.mesh.idx.chunks(3).step_by(3) { let v = [0, 1, 2].map(|k| b.mesh.verts[c[k] as usize]); let p = (v[0].p() + v[1].p() + v[2].p()) / 3.0; if p.y < 0.03 || p.y > 0.37 { continue } let q = (Vec2::from(v[0].uv) + Vec2::from(v[1].uv) + Vec2::from(v[2].uv)) / 3.0; let (mut nn, mut tt) = (Vec3::ZERO, Vec3::ZERO); for w in &v { let (a, t) = hero::decode(w.nrm); nn += a / 3.0; tt += t / 3.0 }
        let px = b.normal.px[((q.y * 512.0) as usize).min(511) * 512 + ((q.x * 512.0) as usize).min(511)]; let g = |i: usize| px[i] as f32 / 127.5 - 1.0; let (x, y) = (g(0), g(1)); let w = (tt * x + nn.cross(tt) * y + nn * (1.0 - x * x - y * y).max(0.0).sqrt()).normalize(); let truth = sculpt::grad(&f, p, 1e-4).normalize(); let e = w.dot(truth).clamp(-1.0, 1.0).acos().to_degrees(); n += 1; sum += e; if e > 12.0 { bad += 1 } }
    assert!(n > 200); assert!(sum / (n as f32) < 4.0 && bad * 25 < n, "mean error {} deg, {bad}/{n} off by more than 12", sum / n as f32);
}
/// A small knob on a plate: colour and detail must not leak between parts, but the knob must shade the plate.
#[test]
fn parts_do_not_bleed() {
    let plate = bbox(vec3(0.4, 0.4, 0.02), 0.0, 1); let knob = bbox(vec3(0.05, 0.05, 0.05), 0.0, 1).at(vec3(0.0, 0.0, -0.03));
    let b = Hero::new("t", 256).part(Part::new("plate", plate, Src::Own).look(Look::new(0xff0000, 0.7, 0.0))).part(Part::new("knob", knob, Src::Own).look(Look::new(0x0000ff, 0.3, 1.0))).bake();
    let tx = |u: Vec2| ((u.y * 256.0) as usize).min(255) * 256 + ((u.x * 256.0) as usize).min(255);
    for v in &b.mesh.verts { let q = b.albedo[0].px[tx(v.uv.into())]; let knob = v.p().x.abs() < 0.03 && v.p().y.abs() < 0.03; assert!(if knob { q[2] > 200 && q[0] < 40 } else { q[0] > 200 && q[2] < 40 }, "{:?} at {}", q, v.p()) }
    let ao = |p: Vec2| { let mut best = (f32::MAX, 0u8); for c in b.mesh.idx.chunks(3) { let v = [0, 1, 2].map(|k| b.mesh.verts[c[k] as usize]); if v.iter().any(|v| v.n().z > -0.9 || v.pos[2] < -0.02) { continue } for i in 0..=40 { for j in 0..=40 - i { let w = [i as f32 / 40.0, j as f32 / 40.0, (40 - i - j) as f32 / 40.0]; let q: Vec3 = (0..3).map(|k| v[k].p() * w[k]).sum(); let u: Vec2 = (0..3).map(|k| Vec2::from(v[k].uv) * w[k]).sum(); let d = q.xy().distance(p); if d < best.0 { best = (d, b.orm.px[tx(u)][0]) } } } } best.1 };
    let (near, far) = (ao(vec2(0.032, 0.0)), ao(vec2(0.17, 0.17))); assert!(near as u32 + 20 < far as u32 && far > 240, "near {near} far {far}");
}
#[test]
fn colourways_share_everything_but_albedo() {
    let b = Hero::new("t", 128).ways(3).part(Part::new("a", bbox(Vec3::splat(0.2), 0.01, 2), Src::Own).look(Look::new([0xff0000, 0x00ff00, 0x0000ff], 0.5, 0.0))).bake(); assert_eq!(b.albedo.len(), 3); assert!(b.set.valid()); let m: Vec<u32> = (0..3).map(|c| b.albedo[1].px.iter().map(|p| p[c] as u32).sum()).collect(); assert!(m[1] > m[0] * 4 && m[1] > m[2] * 4);
    let p = b.pack(30.0, vec![(bbox(Vec3::splat(0.2), 0.0, 1), 100.0)]); assert_eq!(p.reg.meshes[0].lods.len(), 2); assert_eq!(p.sets[0].lods, 1);
}
