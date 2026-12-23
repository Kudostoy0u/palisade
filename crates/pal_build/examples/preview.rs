//! Contact sheets and scenes into shots/pal_build/. Args: any of sheets, hero, fort, tower, lods, all.
use pal_build::*;
use pal_core::*;
use pal_preview::*;
use PieceKind::*;
const RES: [Resource; 3] = [Resource::Wood, Resource::Brick, Resource::Metal];
const DIR: &str = "shots/pal_build";
fn put(v: &mut Vec<MeshData>, k: PieceKind, r: Resource, mask: u16, c: [i32; 3], rot: u8) { let key = if k == Wall { SlotKey::wall(c.into(), rot) } else { SlotKey::flat(k, c.into()) }; v.push(piece_mesh(k, r, mask, 0).transform(BuildWorld::placement_xform(&Placement { key, rot, valid: true }))) }
fn main() {
    let want: Vec<String> = std::env::args().skip(1).collect(); let on = |s: &str| want.is_empty() || want.iter().any(|w| w == s || w == "all");
    let t = std::time::Instant::now(); let mut reg = MeshRegistry::new(); register(&mut reg); let el = t.elapsed();
    let (mut n, mut lo, mut hi, mut bytes) = (0, usize::MAX, 0, 0); for (_, id) in reg.names_with("build/") { let a = reg.asset(id); let t = a.lods[0].tris(); n += 1; lo = lo.min(t); hi = hi.max(t); bytes += a.lods.iter().map(|l| l.verts.len() * 32 + l.idx.len() * 4).sum::<usize>() }
    println!("register: {n} meshes in {:.2} s, lod0 tris {lo}..{hi}, {:.1} MB", el.as_secs_f32(), bytes as f32 / 1e6);
    for k in [Wall, Floor, Ramp, Pyramid] { for r in RES { let id = reg.id(&mesh_name(k, r, 0)); let a = reg.asset(id); println!("{k:?} {r:?}: tris {:?} verts {} colliders {}", a.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), a.lods[0].verts.len(), a.shapes.len()) } }
    if on("hero") { for r in RES { let mut im = Image::new(1600, 1200); for (i, k) in [Wall, Floor, Ramp, Pyramid].into_iter().enumerate() { let m = piece_mesh(k, r, 0, 0); let (a, b) = m.bounds(); let c = (a + b) * 0.5; im.blit(&render(&[m], &Shot { eye: c + vec3(-4.2, if k == Wall { 1.5 } else { 4.5 }, if k == Ramp { 9.0 } else { -9.0 }), target: c, fov_deg: 38.0, size: (800, 600), ground: k != Floor, transparent: false }), i as u32 % 2 * 800, i as u32 / 2 * 600) } im.save_png(format!("{DIR}/hero_{r:?}.png")).unwrap() } }
    if on("sheets") { for r in RES { for k in [Wall, Floor, Ramp, Pyramid] { let ms: Vec<MeshData> = legal_masks(k).iter().map(|m| piece_mesh(k, r, *m, 0)).collect(); if r != Resource::Wood && k == Wall { continue } sheet(&ms.iter().collect::<Vec<_>>(), if k == Wall { 7 } else { 5 }, &format!("{DIR}/sheet_{k:?}_{r:?}.png")) } }
        for r in [Resource::Brick, Resource::Metal] { let ms: Vec<MeshData> = legal_masks(Wall).iter().step_by(3).map(|m| piece_mesh(Wall, r, *m, 0)).collect(); sheet(&ms.iter().collect::<Vec<_>>(), 5, &format!("{DIR}/sheet_Wall_{r:?}.png")) } }
    if on("lods") { let ms: Vec<MeshData> = RES.iter().flat_map(|r| (0..3).map(move |l| piece_mesh(Wall, *r, 0b10010, l))).chain(RES.iter().flat_map(|r| (0..3).map(move |l| piece_mesh(Ramp, *r, 0, l)))).collect(); sheet(&ms.iter().collect::<Vec<_>>(), 6, &format!("{DIR}/lods.png")) }
    if on("fort") { use Resource::*; let mut v = vec![];
        for x in 0..2 { for z in 0..2 { put(&mut v, Floor, [Wood, Metal][(x + z) as usize % 2], 0, [x, 1, z], 0) } }
        put(&mut v, Wall, Brick, 0b10010, [0, 0, 0], 0); put(&mut v, Wall, Brick, 1 << 4, [1, 0, 0], 0); put(&mut v, Wall, Brick, 0, [0, 0, 0], 1); put(&mut v, Wall, Wood, 0, [0, 0, 1], 1); put(&mut v, Wall, Wood, 0, [0, 0, 1], 2); put(&mut v, Wall, Metal, 0, [1, 0, 1], 2); put(&mut v, Wall, Metal, 1 << 3 | 1 << 5, [1, 0, 1], 3); put(&mut v, Wall, Wood, 0, [1, 0, 0], 3);
        put(&mut v, Wall, Wood, 1 << 3 | 1 << 6 | 1 << 7, [0, 1, 0], 0); put(&mut v, Wall, Wood, 0b111 << 6, [1, 1, 0], 0); put(&mut v, Wall, Metal, 0b111111 << 3, [0, 1, 0], 1); put(&mut v, Wall, Wood, 0, [0, 1, 1], 1); put(&mut v, Wall, Brick, 0b10010, [1, 1, 1], 2); put(&mut v, Wall, Wood, 0, [0, 1, 1], 2);
        put(&mut v, Pyramid, Wood, 0, [0, 2, 1], 0); put(&mut v, Pyramid, Brick, 0, [1, 2, 1], 0); put(&mut v, Ramp, Wood, 0, [-1, 0, 0], 3); put(&mut v, Ramp, Metal, 0, [2, 0, 1], 1);
        for (n, eye) in [("a", vec3(-9.0, 7.0, -13.0)), ("b", vec3(16.0, 9.0, 21.0)), ("c", vec3(3.0, 2.0, -9.0))] { render(&v, &Shot { eye, target: vec3(5.0, if n == "c" { 2.5 } else { 4.0 }, 5.0), fov_deg: 48.0, size: (1500, 1000), ground: true, transparent: false }).save_png(format!("{DIR}/fort_{n}.png")).unwrap() } }
    if on("tower") { let mut v = vec![]; for l in 0..5 { let r = RES[(l as usize) % 3]; let d = (l % 4) as u8; put(&mut v, Ramp, r, 0, [0, l, 0], d); put(&mut v, Wall, r, 0, [0, l, 0], d); put(&mut v, Wall, r, 0, [0, l, 0], (d + 3) % 4); if l > 0 { put(&mut v, Floor, r, 0, [0, l, 0], 0) } }
        for (n, eye) in [("a", vec3(-14.0, 14.0, 16.0)), ("b", vec3(18.0, 12.0, -14.0))] { render(&v, &Shot { eye, target: vec3(2.5, 10.0, 2.5), fov_deg: 55.0, size: (1000, 1200), ground: true, transparent: false }).save_png(format!("{DIR}/tower_{n}.png")).unwrap() } }
    println!("previews in {:.1} s", t.elapsed().as_secs_f32());
}
