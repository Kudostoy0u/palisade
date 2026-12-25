//! BLD-22: how much of a standing player does one wall click hide, on 2,000 fixed spots of the real island? Compares rules, and judges the wall that is really built.
#![cfg(feature = "world")]
use pal_build::*;
use pal_core::phys::{HeightField, Owner, PhysWorld};
use pal_core::*;
use pal_qa::*;

/// A lower wall that ends less than this above the feet hides less than half of a standing player.
const HALF: f32 = 0.91;

#[test] #[ignore] fn one_click_cover() { for square in [false, true] { cover(square) } }

/// `square`: the enemy stands straight in front of the wall; otherwise where the player looks, which may be up to 45 degrees off and past the wall's end.
fn cover(square: bool) { println!("NOTE BLD-22  enemy {}", if square { "straight in front of the wall" } else { "where the player looks" });
    let (w, _) = real_world(); let t = &w.terrain.hf; let mut ph = PhysWorld::new(HeightField { n: t.n, spacing: t.spacing, origin: t.origin, h: t.h.clone() });
    let mut r = math::Rng::new(22); let names = ["no wall", "one grid level (calculated)", "upper if supported", "upper always", "both walls if under half", "both walls if too low"];
    let mut real = [[0u32; 3]; 2]; let mut seen = [[0u32; 3]; 6]; let mut head = [[0u32; 3]; 6]; let (mut n, mut low, mut half, mut held, mut moved) = (0u32, 0u32, 0u32, 0u32, 0u32); let mut gap = [0.0f32; 2]; let mut why = std::collections::BTreeMap::new();
    while n < 2000 { let (x, z, yaw) = (r.range(-900.0, 900.0), r.range(-900.0, 900.0), r.range(-3.1, 3.1)); let g = ph.ground(x, z); let e = 1.0; let slope = vec2(ph.ground(x + e, z) - ph.ground(x - e, z), ph.ground(x, z + e) - ph.ground(x, z - e)).length() * 0.5; if g < 0.5 || slope > 0.7 { continue }
        let mut b = BuildWorld::default(); let feet = vec3(x, g, z); let first = b.target_moving(None, feet + Vec3::Y * 1.62, yaw, 0.0, feet, Vec3::ZERO, PieceKind::Wall, 0, &ph); if !first.valid { continue } n += 1;
        let top = (first.key.cell.y + 1) as f32 * GRID_H - g; let up = Placement { key: SlotKey { cell: first.key.cell + IVec3::Y, ..first.key }, ..first }; low += (top < 2.1) as u32; let under = top < HALF; half += under as u32;
        let ok = under && { let q = b.refusal(&up, true, &ph); if q.is_some() { *why.entry(format!("{q:?}")).or_insert(0) += 1 } q.is_none() }; held += ok as u32; moved += (top < 0.0) as u32; if under { gap[0] += top.max(0.0); gap[1] = gap[1].max(top) }
        let sets: [Vec<Placement>; 6] = [vec![], vec![first], vec![if ok { up } else { first }], vec![if under { up } else { first }], if under { vec![first, up] } else { vec![first] }, if top < 2.1 { vec![first, up] } else { vec![first] }];
        let built = b.place(&first, Resource::Wood, 0, &mut ph).expect("a valid place"); let a = if square { (yaw / std::f32::consts::FRAC_PI_2).round() * std::f32::consts::FRAC_PI_2 } else { yaw }; let fwd = vec3(-a.sin(), 0.0, -a.cos()); for (k, d) in [10.0f32, 25.0, 50.0].into_iter().enumerate() { let q = feet + fwd * d; let eye = vec3(q.x, ph.ground(q.x, q.z) + 1.62, q.z);
            for i in 0..8 { let p = feet + Vec3::Y * (0.1 + i as f32 * 0.22); let v = p - eye; let l = v.length(); if ph.raycast(eye, v / l, l - 0.05, |o: Owner| matches!(o, Owner::Object(_) | Owner::Piece(_))).is_some() { continue }
                if ph.raycast(eye, v / l, l - 0.05, |o: Owner| !matches!(o, Owner::Piece(_))).is_none() { real[0][k] += 1; if i == 7 { real[1][k] += 1 } }
                for (s, set) in sets.iter().enumerate() { let hit = set.iter().any(|w| { let m = BuildWorld::placement_xform(w).inverse(); let (a, c) = (m.transform_point3(eye), m.transform_point3(p)); if a.z * c.z > 0.0 { return false } let h = a + (c - a) * (a.z / (a.z - c.z)); h.x.abs() <= 2.5 && (0.0..=GRID_H).contains(&h.y) }); if !hit { seen[s][k] += 1; if i == 7 { head[s][k] += 1 } } } } } b.destroy(built, &mut ph); }
    let pc = |a: u32| a as f32 * 100.0 / n as f32; println!("NOTE BLD-22  {n} spots, slope up to 35 degrees: first wall under 2.1 m on {low} ({:.0} %), under half a player on {half} ({:.1} %), below the feet {moved}; the upper wall has support on {held} of those {half}, refused {why:?}; its gap above the feet: mean {:.2} m, most {:.2} m", pc(low), pc(half), gap[0] / half.max(1) as f32, gap[1]);
    println!("NOTE BLD-22  one wall, as really built   head in view from 10/25/50 m: {:.1} / {:.1} / {:.1} %; share of the body in view: {:.1} / {:.1} / {:.1} % (shots at its colliders, closed part below the foot included)", pc(real[1][0]), pc(real[1][1]), pc(real[1][2]), pc(real[0][0]) / 8.0, pc(real[0][1]) / 8.0, pc(real[0][2]) / 8.0);
    for s in 0..6 { println!("NOTE BLD-22  {:<27} head in view from 10/25/50 m: {:.1} / {:.1} / {:.1} %; share of the body in view: {:.1} / {:.1} / {:.1} %", names[s], pc(head[s][0]), pc(head[s][1]), pc(head[s][2]), pc(seen[s][0]) / 8.0, pc(seen[s][1]) / 8.0, pc(seen[s][2]) / 8.0) }
    // limit: measured 0.1 on 24 Dec, was 16.3 before N2, QA yes
    if square { let body = pc(real[0][0]) / 8.0; assert!(body <= 2.0, "BLD-22  one wall hides too little: {body:.1} % of the body in view from straight ahead at 10 m, limit 2.0") }
}
