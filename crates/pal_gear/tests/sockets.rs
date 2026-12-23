//! Hands, sights and muzzle flashes are placed from sockets(): they must sit on the real mesh within 5 mm.
use pal_core::*;
fn near(m: &MeshData, p: Vec3) -> f32 { m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); tri(p, a, b, c) }).fold(f32::MAX, f32::min) }
/// Distance from a point to a triangle.
fn tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let n = (b - a).cross(c - a); if n.length_squared() < 1e-16 { return p.distance(a).min(p.distance(b)).min(p.distance(c)) }
    let q = p - n * ((p - a).dot(n) / n.length_squared()); if [(a, b), (b, c), (c, a)].iter().all(|(u, v)| (*v - *u).cross(q - *u).dot(n) >= 0.0) { return p.distance(q) }
    [(a, b), (b, c), (c, a)].iter().map(|(u, v)| { let d = *v - *u; p.distance(*u + d * ((p - *u).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0)) }).fold(f32::MAX, f32::min)
}
#[test]
fn sockets_sit_on_geometry() {
    let e = pal_gear::entries(); let mut bad = vec![];
    for k in ItemKind::ALL.into_iter().filter(|k| k.is_gun()) {
        let f = e.iter().find(|e| e.0 == k.mesh_name()).expect("registered").1; let m = f().0; let s = pal_gear::sockets(k);
        // muzzle: the foremost ring around the bore axis is centred on the socket
        let ring: Vec<Vec3> = m.verts.iter().map(|v| v.p()).filter(|p| (p.z - s.muzzle.z).abs() < 0.004 && (*p - s.muzzle).truncate().length() < 0.09).collect();
        let c = ring.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(*p), a.1.max(*p))); let muzzle = if ring.is_empty() { f32::MAX } else { ((c.0 + c.1) * 0.5).distance(s.muzzle) };
        let front = m.bounds().0.z; if front < s.muzzle.z - 0.005 { bad.push(format!("{k:?}: geometry {:.3} m in front of the muzzle", s.muzzle.z - front)); }
        for (n, d) in [("muzzle", muzzle), ("left_hand", near(&m, s.left_hand)), ("sight", near(&m, s.sight)), ("eject", near(&m, s.eject))] { println!("{k:?} {n} {:.1} mm", d * 1000.0); if d > 0.005 { bad.push(format!("{k:?}: {n} is {:.1} mm off the mesh", d * 1000.0)); } }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
#[test]
fn every_item_is_registered_within_budget() {
    let mut r = MeshRegistry::new(); pal_gear::register(&mut r);
    for k in ItemKind::ALL { let id = r.get(k.mesh_name()).unwrap_or_else(|| panic!("{k:?} missing")); let a = r.asset(id); let t = a.lods[0].tris(); assert!(t <= 15_000, "{k:?} {t} tris"); for w in a.lods.windows(2) { assert!(w[1].tris() < w[0].tris(), "{k:?} LODs do not shrink") } }
}
