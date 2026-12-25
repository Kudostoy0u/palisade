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
    for k in ItemKind::ALL.into_iter().filter(|k| k.is_gun() && (k.def().ready || e.iter().any(|e| e.0 == k.mesh_name()))) { // unfinished guns count from the day their model is registered
        let f = e.iter().find(|e| e.0 == k.mesh_name()).expect("registered").1; let m = f().0; let s = pal_gear::sockets(k);
        // muzzle: the foremost ring around the bore axis is centred on the socket
        // a rocket in the tube is not part of the barrel, so the muzzle is measured on the gun without its moving parts; the minigun's barrels turn and the heavy sniper's slides back, they are one
        let tube = e.iter().find(|e| !matches!(k, ItemKind::Minigun | ItemKind::HeavySniper) && e.0 == format!("{}_body", k.mesh_name())).map_or_else(|| m.clone(), |e| e.1().0);
        let ring: Vec<Vec3> = tube.verts.iter().map(|v| v.p()).filter(|p| (p.z - s.muzzle.z).abs() < 0.004 && (*p - s.muzzle).truncate().length() < 0.09).collect();
        let off = |ring: &[Vec3]| { let c = ring.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(*p), a.1.max(*p))); if ring.is_empty() { f32::MAX } else { ((c.0 + c.1) * 0.5).distance(s.muzzle) } };
        // these two have a bore that does not sit in the middle of the front face (square slide, ejector housing): there a closed circle round the socket counts, points on one radius in every direction
        let out = |p: &Vec3| (*p - s.muzzle).truncate().length(); let far: Vec<Vec3> = ring.iter().copied().filter(|p| out(p) > 0.0025).collect(); let inner = far.iter().map(out).fold(f32::MAX, f32::min);
        let bore: Vec<Vec3> = far.into_iter().filter(|p| out(p) < inner + 0.0008).collect();
        let mut turn: Vec<f32> = bore.iter().map(|p| (p.y - s.muzzle.y).atan2(p.x - s.muzzle.x)).collect(); turn.sort_by(f32::total_cmp);
        let gap = turn.iter().zip(turn.iter().cycle().skip(1)).map(|(a, b)| (b - a).rem_euclid(std::f32::consts::TAU)).fold(0.0, f32::max);
        let closed = turn.len() >= 8 && gap < 1.0;
        let muzzle = match k { ItemKind::HeavyPistol | ItemKind::Revolver => if closed { off(&bore) } else { f32::MAX }, _ => off(&ring) };
        let front = tube.bounds().0.z; if front < s.muzzle.z - 0.005 { bad.push(format!("{k:?}: geometry {:.3} m in front of the muzzle", s.muzzle.z - front)); }
        for (n, d) in [("muzzle", muzzle), ("left_hand", near(&m, s.left_hand)), ("sight", near(&m, s.sight)), ("eject", near(&m, s.eject))] { println!("{k:?} {n} {:.1} mm", d * 1000.0); if d > 0.005 { bad.push(format!("{k:?}: {n} is {:.1} mm off the mesh", d * 1000.0)); } }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
#[test]
fn every_item_is_registered_within_budget() {
    let mut r = MeshRegistry::new(); pal_gear::register(&mut r);
    for k in ItemKind::ALL.into_iter().filter(|k| *k as u8 <= ItemKind::BuildPlan as u8) { let id = r.get(k.mesh_name()).unwrap_or_else(|| panic!("{k:?} missing")); let a = r.asset(id); let t = a.lods[0].tris(); assert!(t <= 15_000, "{k:?} {t} tris"); for w in a.lods.windows(2) { assert!(w[1].tris() < w[0].tris(), "{k:?} LODs do not shrink") } }
}

/// Every moving part has a mesh and is in the gun; hands take hold of the part itself; whole gun = body + parts; the measured size is printed.
#[test]
fn moving_parts_are_real() {
    let e = pal_gear::entries(); let mut bad = vec![]; let get = |n: &str| e.iter().find(|e| e.0 == n).map(|e| e.1().0);
    for g in pal_gear::guns::parts::GUNS {
        let whole = get(g.mesh).expect("registered"); let (lo, hi) = whole.bounds(); let d = hi - lo; println!("{} {:.1} long {:.1} high {:.1} wide mm", g.mesh, d.z * 1000.0, d.y * 1000.0, d.x * 1000.0);
        let mut tris = get(&format!("{}_body", g.mesh)).expect("body").tris();
        for p in g.parts { let Some(m) = get(&format!("{}_{}", g.mesh, p.name)) else { bad.push(format!("{} {}: no mesh", g.mesh, p.name)); continue };
            if m.tris() == 0 { bad.push(format!("{} {}: empty", g.mesh, p.name)); continue } tris += m.tris(); if (p.axis.length() - 1.0).abs() > 1e-3 { bad.push(format!("{} {}: axis", g.mesh, p.name)); }
            if (p.moves == pal_gear::Moves::Spin) != (p.travel == 0.0) { bad.push(format!("{} {}: travel", g.mesh, p.name)); }
            if let Some(h) = p.hand { let d = near(&m, h); println!("{} {} hand {:.1} mm", g.mesh, p.name, d * 1000.0); if d > 0.005 { bad.push(format!("{} {}: hand {:.1} mm off the part", g.mesh, p.name, d * 1000.0)); } } }
        if g.entries.iter().filter(|e| e.0 != g.mesh).count() != g.parts.len() + 1 { bad.push(format!("{}: entries and PARTS differ", g.mesh)); }
        if (tris as f32 / whole.tris() as f32 - 1.0).abs() > 0.02 { bad.push(format!("{}: body + parts {tris}, whole {}", g.mesh, whole.tris())); }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
