//! Furniture breaks into its own parts. Every piece's real mesh is cut into legs, boards, cushions, mugs and books; long parts snap in two.
//! `pal_fx::Fx::shatter` throws them. At the moment of the break they stand exactly where the whole thing stood.
use pal_core::{math::*, mesh::*, *};
use std::collections::HashMap;

/// (mesh, what is in it: which sound and dust go with the parts). The payout stays what `pal_sim` gives.
pub const LIST: [(&str, BreakKind); 37] = [
    ("clutter/chair", BreakKind::Timber), ("clutter/bench", BreakKind::Timber), ("clutter/counter", BreakKind::Timber), ("clutter/market_stall", BreakKind::Goods), ("clutter/pallet", BreakKind::Timber), ("clutter/crate_wood", BreakKind::Timber), ("clutter/crate_stack", BreakKind::Timber),
    ("clutter/fence_wood", BreakKind::Timber), ("clutter/fence_picket", BreakKind::Timber), ("clutter/campfire", BreakKind::Timber), ("clutter/table", BreakKind::Crockery), ("clutter/picnic_table", BreakKind::Crockery), ("clutter/cabinet", BreakKind::Crockery),
    ("clutter/desk", BreakKind::Books), ("clutter/bookshelf", BreakKind::Books), ("clutter/shelf_store", BreakKind::Goods), ("clutter/sofa", BreakKind::Cushion), ("clutter/armchair", BreakKind::Cushion), ("clutter/bed", BreakKind::Cushion), ("clutter/tent", BreakKind::Cushion),
    ("clutter/tv_stand", BreakKind::Screen), ("clutter/toilet", BreakKind::Plumbing), ("clutter/sink", BreakKind::Plumbing), ("clutter/bathtub", BreakKind::Plumbing), ("clutter/fridge", BreakKind::Appliance), ("clutter/stove", BreakKind::Appliance), ("clutter/floor_lamp", BreakKind::Lamp), ("clutter/lamp_post", BreakKind::Lamp),
    ("clutter/barrel", BreakKind::Tin), ("clutter/trash_can", BreakKind::Tin), ("clutter/mailbox", BreakKind::Tin), ("clutter/sign_road", BreakKind::Tin), ("clutter/hay_bale", BreakKind::Straw), ("clutter/hay_round", BreakKind::Straw),
    ("living/till", BreakKind::Tin), ("living/tool_bag", BreakKind::Goods), ("living/cool_box", BreakKind::Tin)];
/// Large parts, clumps of loose things (mugs, books, tins), and the most there may be after long parts have snapped.
const PARTS: usize = 9; const LOOSE: usize = 6; const MOST: usize = 20; const FEW: usize = 6;
/// A part longer than this snaps (metres).
const SNAP: f32 = 0.8;

pub fn kind(name: &str) -> Option<BreakKind> { let name = crate::undressed(name); LIST.iter().find(|l| l.0 == name).map(|l| l.1) }
fn name_of(whole: &str, k: usize) -> String { format!("bits/{whole}/{k}") }

fn of(m: &MeshData, tris: &[u32]) -> MeshData { let mut o = MeshData { verts: m.verts.clone(), ..Default::default() }; for t in tris { o.idx.extend_from_slice(&m.idx[*t as usize * 3..*t as usize * 3 + 3]) } o.compact() }
/// Triangles that hang together, as lists, biggest first.
fn joined(m: &MeshData) -> Vec<Vec<u32>> {
    let n = m.tris(); let mut up: Vec<u32> = (0..n as u32).collect(); fn root(up: &mut [u32], mut i: u32) -> u32 { while up[i as usize] != i { up[i as usize] = up[up[i as usize] as usize]; i = up[i as usize] } i }
    let mut at: HashMap<[i32; 3], u32> = HashMap::new(); for t in 0..n { for k in 0..3 { let p = m.verts[m.idx[t * 3 + k] as usize].pos.map(|x| (x * 5000.0).round() as i32); let o = *at.entry(p).or_insert(t as u32); let (a, b) = (root(&mut up, o), root(&mut up, t as u32)); if a != b { let (a, b) = (a.min(b), a.max(b)); up[b as usize] = a } } }
    let mut lists: std::collections::BTreeMap<u32, Vec<u32>> = Default::default(); for t in 0..n as u32 { let r = root(&mut up, t); lists.entry(r).or_default().push(t) } let mut v: Vec<Vec<u32>> = lists.into_values().collect(); let size = |l: &Vec<u32>| { let (a, b) = span(m, l); (b - a).length() }; v.sort_by(|a, b| size(b).total_cmp(&size(a)).then(a[0].cmp(&b[0]))); v
}
fn span(m: &MeshData, tris: &[u32]) -> (Vec3, Vec3) { let mut a = Vec3::splat(f32::MAX); let mut b = Vec3::splat(f32::MIN); for t in tris { for k in 0..3 { let p = m.verts[m.idx[*t as usize * 3 + k] as usize].p(); a = a.min(p); b = b.max(p) } } (a, b) }
/// How far two boxes are apart, then how much of the smaller one is outside: small things go with what they sit on.
fn apart(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> f32 { let gap = (a.0 - b.1).max(b.0 - a.1).max(Vec3::ZERO).length(); gap * 10.0 + ((a.0 + a.1) - (b.0 + b.1)).length() * 0.5 }

/// A sheet of glass breaks across into `ROWS` strips and each of these in two, all askew. Only the glass: its laths are too thin to be seen falling.
const ROWS: usize = 5;
fn sheet(m: &MeshData) -> Vec<MeshData> {
    let Some(l) = joined(m).into_iter().next() else { return vec![] }; let glass = of(m, &l); let (lo, hi) = glass.bounds(); let mid = (lo + hi) * 0.5;
    // along the slope: from the middle of one end to the middle of the other
    let end = |z: f32| { let v: Vec<Vec3> = glass.verts.iter().map(|v| v.p()).filter(|p| (p.z - z).abs() < 0.05).collect(); v.iter().sum::<Vec3>() / v.len().max(1) as f32 }; let way = end(hi.z) - end(lo.z); let d = way.normalize_or(Vec3::Z); let h = |i: usize, n: i32| hash2(i as i32, n, 77) - 0.5;
    let mut rest = glass; let mut out = vec![]; for k in 1..=ROWS { let strip = if k < ROWS { let n = (d + Vec3::X * h(k, 1) * 0.9).normalize_or(d); let at = mid + way * (k as f32 / ROWS as f32 - 0.5 + h(k, 2) * 0.05); let s = cut(&rest, at, -n); rest = cut(&rest, at, n); s } else { std::mem::take(&mut rest) }; if strip.idx.is_empty() { continue }
        let (a, b) = strip.bounds(); let n = (Vec3::X + d * h(k, 3) * 0.9).normalize_or(Vec3::X); let at = (a + b) * 0.5 + Vec3::X * h(k, 4) * 0.25; out.extend([cut(&strip, at, n), cut(&strip, at, -n)].into_iter().filter(|p| !p.idx.is_empty())) }
    out
}
/// The parts of a mesh, in its own space.
pub fn parts(m: &MeshData) -> Vec<MeshData> {
    let (lo, hi) = m.bounds(); let size = (hi - lo).max(Vec3::splat(0.01)); let whole = size.length();
    // black fillers that only stop the view into a closed thing would fall out as black boxes: they vanish
    let filler = |l: &Vec<u32>| { let (a, b) = span(m, l); let s = (b - a) / size; let big = [s.x, s.y, s.z].iter().filter(|x| **x > 0.6).count(); let dark = l.iter().map(|t| m.verts[m.idx[*t as usize * 3] as usize].col[..3].iter().map(|c| *c as u32).sum::<u32>()).sum::<u32>() / (l.len() as u32 * 3).max(1); big >= 2 && l.len() <= 60 && dark < 62 };
    let mut all = joined(m); if all.len() > 3 { all.retain(|l| !filler(l)) } if all.is_empty() { return vec![] } let boxes: Vec<_> = all.iter().map(|l| span(m, l)).collect();
    // stickers and straws are never parts of their own; loose things are small, solid, and as big as a hand
    let long = |b: &(Vec3, Vec3)| (b.1 - b.0).max_element(); let solid = |l: &Vec<u32>, b: &(Vec3, Vec3)| l.len() >= 12 && (b.1 - b.0).min_element() > 0.006; let loose = |l: &Vec<u32>, b: &(Vec3, Vec3)| l.len() >= 6 && long(b) < 0.36 && long(b) > 0.1 && (b.1 - b.0).min_element() > 0.018 && long(b) < whole * 0.4;
    let mut seeds: Vec<usize> = (0..all.len()).filter(|&i| solid(&all[i], &boxes[i]) && !loose(&all[i], &boxes[i]) && (boxes[i].1 - boxes[i].0).length() > whole * 0.07).take(PARTS).collect(); if seeds.is_empty() { seeds.push(0) } let large = seeds.len();
    let bits: Vec<usize> = (0..all.len()).filter(|&i| !seeds.contains(&i) && loose(&all[i], &boxes[i])).collect(); let mid = |i: usize| (boxes[i].0 + boxes[i].1) * 0.5;
    while seeds.len() < large + LOOSE { let Some((i, d)) = bits.iter().filter(|i| !seeds.contains(i)).map(|&i| (i, seeds[large..].iter().map(|&s| mid(s).distance(mid(i))).fold(9.0, f32::min))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))) else { break }; if d < 0.12 { break } seeds.push(i) }
    let mut groups: Vec<Vec<u32>> = seeds.iter().map(|&i| all[i].clone()).collect();
    for i in (0..all.len()).filter(|i| !seeds.contains(i)) { let r = if bits.contains(&i) && seeds.len() > large { large..seeds.len() } else { 0..large }; let k = r.min_by(|x, y| apart(boxes[i], boxes[seeds[*x]]).total_cmp(&apart(boxes[i], boxes[seeds[*y]])).then(x.cmp(y))).unwrap_or(0); groups[k].extend(&all[i]) }
    let mut out: Vec<MeshData> = groups.iter().map(|g| of(m, g)).collect();
    // the longest snap first
    while out.len() < MOST { let long = |p: &MeshData| { let (a, b) = p.bounds(); (b - a).max_element() }; let Some((k, l)) = out.iter().enumerate().map(|(i, p)| (i, long(p))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))) else { break }; if l < SNAP && (out.len() >= FEW || l < 0.3) { break }
        let p = out.swap_remove(k); let (a, b) = p.bounds(); let s = b - a; let ax = if s.x >= s.y && s.x >= s.z { Vec3::X } else if s.y >= s.z { Vec3::Y } else { Vec3::Z }; let h = |n: i32| hash2(k as i32 + out.len() as i32 * 7, n, 51) - 0.5;
        let n = (ax + vec3(h(1), h(2), h(3)) * 0.8).normalize_or(ax); let at = (a + b) * 0.5 + ax * l * h(4) * 0.3; let (x, y) = (cut(&p, at, n), cut(&p, at, -n)); if x.idx.is_empty() || y.idx.is_empty() { out.push(if x.idx.is_empty() { y } else { x }); break } out.push(x); out.push(y) }
    out
}
/// What lies on the side of the plane that `n` points to, with a raw broken face on every closed part.
pub(crate) fn cut(m: &MeshData, at: Vec3, n: Vec3) -> MeshData {
    let d = |v: &Vertex| (v.p() - at).dot(n); let mix = |a: &Vertex, b: &Vertex| { let (x, y) = (d(a), d(b)); let t = (x / (x - y)).clamp(0.0, 1.0); let mut v = *a; v.pos = a.p().lerp(b.p(), t).into(); v.uv = Vec2::from(a.uv).lerp(Vec2::from(b.uv), t).into(); v };
    let mut o = MeshData::new();
    for l in joined(m) { let mut edge: Vec<Vertex> = vec![];
        for t in &l { let v = [0, 1, 2].map(|k| m.verts[m.idx[*t as usize * 3 + k] as usize]); let mut p: Vec<Vertex> = Vec::with_capacity(4);
            for k in 0..3 { let (a, b) = (&v[k], &v[(k + 1) % 3]); if d(a) >= 0.0 { p.push(*a) } if (d(a) >= 0.0) != (d(b) >= 0.0) { let c = mix(a, b); edge.push(c); p.push(c) } }
            for k in 2..p.len() { let b = o.verts.len() as u32; o.verts.extend([p[0], p[k - 1], p[k]]); o.idx.extend([b, b + 1, b + 2]) } }
        // the broken face: a fan round the middle of every closed outline, for a plane may go through both posts of a frame. Our boards, legs and cushions are convex there.
        // Two neighbours in `edge` are one stretch of an outline
        let mut own: Vec<usize> = (0..edge.len() / 2).collect(); let key = |v: &Vertex| v.pos.map(|x| (x * 2000.0).round() as i32); let mut at: HashMap<[i32; 3], usize> = HashMap::new();
        for s in 0..own.len() { for v in &edge[s * 2..s * 2 + 2] { let o = *at.entry(key(v)).or_insert(s); let (a, b) = (own[o], own[s]); if a != b { for x in own.iter_mut() { if *x == a.max(b) { *x = a.min(b) } } } } }
        let whole = edge; for r in 0..own.len() { let mut edge: Vec<Vertex> = (0..own.len()).filter(|s| own[*s] == r).flat_map(|s| [whole[s * 2], whole[s * 2 + 1]]).collect();
        if edge.len() < 6 { continue }
        let c = edge.iter().map(|v| v.p()).sum::<Vec3>() / edge.len() as f32; let u = n.any_orthonormal_vector(); let w = n.cross(u); let ang = |v: &Vertex| { let q = v.p() - c; q.dot(w).atan2(q.dot(u)) }; edge.sort_by(|a, b| ang(a).total_cmp(&ang(b)));
        let raw = |mut v: Vertex| { v.set_n(-n); let q = v.p() - c; v.uv = [q.dot(u), q.dot(w)]; for k in 0..3 { v.col[k] = (v.col[k] as f32 * 0.62 + 92.0).min(255.0) as u8 } v.emis = 0; v }; let mut mid = edge[0]; mid.pos = c.into(); let mid = raw(mid); let b = o.verts.len() as u32; o.verts.push(mid); o.verts.extend(edge.iter().map(|v| raw(*v)));
        let k = edge.len() as u32; for i in 0..k { o.idx.extend([b, b + 1 + (i + 1) % k, b + 1 + i]) } } }
    o
}

/// Cut everything in [`LIST`] that the registry knows. After `models::register`. The box of a part says where it belongs in the whole; it is no collider.
pub fn register(reg: &mut MeshRegistry) {
    // every kind of door leaf too, in every finish: boards, frame, glass, handle
    let doors: Vec<String> = reg.meshes.iter().filter(|m| crate::furnish::is_door(&m.name)).map(|m| m.name.to_string()).collect();
    for whole in LIST.iter().map(|l| l.0).chain(doors.iter().map(|d| d.as_str())).chain([crate::panes::PANE]) { let Some(id) = reg.get(whole) else { continue }; if reg.get(&name_of(whole, 0)).is_some() { continue } let a = reg.asset(id); let Some(m) = a.lods.iter().find(|l| l.tris() <= 2200).or(a.lods.last()) else { continue };
        let p: Vec<MeshData> = if whole == crate::panes::PANE { sheet(m) } else { parts(m) }; for (k, p) in p.into_iter().enumerate() { let (lo, hi) = p.bounds(); let c = (lo + hi) * 0.5; let p = p.at(-c); let lods = if p.tris() > 120 { let far = p.simplified(0.3, 0.05); vec![(p, 14.0), (far, 90.0)] } else { vec![(p, 90.0)] }; reg.add_lods(&name_of(whole, k), lods, vec![Shape::boxy(c, hi - lo)]); } }
    crate::trees::register(reg); crate::remains::register(reg); crate::lamps::register(reg); crate::loads::register(reg); crate::swings::register(reg); crate::animals::register(reg); crate::clocks::register(reg);
}
/// One part at the moment of the break, in world space. The fields are those of `pal_fx::Chunk`.
#[derive(Clone, Copy, Debug)]
pub struct Bit { pub mesh: MeshId, pub pos: Vec3, pub rot: Quat, /// half extents in its own axes
    pub half: Vec3, /// relative: 1 = a stud
    pub mass: f32 }
/// What this object falls into. Empty: nothing of ours, or not registered; use the plain effect.
pub fn bits(reg: &MeshRegistry, o: &WorldObject) -> Vec<Bit> {
    let Some(a) = reg.meshes.get(o.mesh.0 as usize) else { return vec![] }; if kind(&a.name).is_none() && !crate::furnish::is_door(&a.name) && a.name != crate::panes::PANE { return vec![] } let heavy = match o.surface { Surface::Fabric => 0.5, Surface::Metal => 1.3, Surface::Concrete => 1.8, _ => 0.9 };
    (0..MOST).map_while(|k| { let id = reg.get(&name_of(crate::undressed(&a.name), k))?; let Some(Shape::Box { c, h, .. }) = reg.asset(id).shapes.first() else { return None }; let v = (h.x * h.y * h.z * 8.0).max(1e-5); Some(Bit { mesh: id, pos: o.pos + o.rot * (*c * o.scale), rot: o.rot, half: *h * o.scale, mass: (heavy * (v / 0.02).powf(0.4)).clamp(0.3, 5.0) }) }).collect()
}
/// Which meshes have which kind, by mesh id, for the match.
pub fn table(reg: &MeshRegistry) -> Vec<Option<BreakKind>> { let mut t = vec![None; reg.meshes.len()]; for (i, m) in reg.meshes.iter().enumerate() { t[i] = kind(&m.name) } t }
