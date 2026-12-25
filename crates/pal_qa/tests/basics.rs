//! What a stranger would notice in five seconds (qa/BASICS.md), measured instead of looked for.
use pal_character::Animator;
use pal_core::phys::{HeightField, Owner, PhysWorld};
use pal_core::skeleton::J;
use pal_core::*;
use pal_qa::*;
use pal_world::plan::{Cover, Plan};
use pal_world::terrain::{road_line, seg_dist};
use pal_world::veg::{class, Class};
use std::collections::BTreeMap;

fn off(p: Vec2, l: &[Vec2]) -> f32 { l.windows(2).map(|w| seg_dist(p, w[0], w[1]).0).fold(f32::MAX, f32::min) }
fn near_place(p: Vec2) -> String { let (w, _) = real_world(); w.pois.iter().map(|q| (q.pos.distance(p), &q.name)).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(String::new(), |(d, n)| format!("{n} ({d:.0} m)")) }

/// BAS-01: no tree or bush in a planted field or on a road. A bush only counts when its middle is inside.
#[test] #[ignore] fn plants_out_of_place() { let mut c = Checks::new(); let (w, reg) = real_world(); let plan: &Plan = real_plan();
    let roads: Vec<(Vec<Vec2>, f32, &str)> = plan.roads.iter().map(|r| (road_line(r), r.half, r.name.as_str())).collect(); let mut bad: BTreeMap<&str, Vec<String>> = BTreeMap::new(); let mut n = 0;
    for o in &w.objects { let name = &reg.asset(o.mesh).name; if !name.starts_with("nature/") || !matches!(class(name), Some(Class::Tree | Class::Bush)) { continue } n += 1; let p = vec2(o.pos.x, o.pos.z); let at = || format!("{name} at ({:.0}, {:.0}), {}", p.x, p.y, near_place(p));
        if plan.crops.iter().any(|f| f.depth(p) > 0.5) { bad.entry("in a crop field").or_default().push(at()) }
        if plan.paves.iter().any(|q| q.cover == Cover::Field && p.cmpgt(q.lo + 0.5).all() && p.cmplt(q.hi - 0.5).all()) { bad.entry("in a ploughed field").or_default().push(at()) }
        if let Some(r) = roads.iter().find(|r| off(p, &r.0) < r.1) { bad.entry("on a road").or_default().push(format!("{} [{}]", at(), r.2)) } }
    println!("  {n} trees and bushes, {} crop fields, {} field paves, {} roads", plan.crops.len(), plan.paves.iter().filter(|q| q.cover == Cover::Field).count(), roads.len());
    for k in ["in a crop field", "in a ploughed field", "on a road"] { let v = bad.get(k).cloned().unwrap_or_default(); c.ok("BAS-01", &format!("trees and bushes {k}"), v.is_empty(), format!("{} {:?}", v.len(), &v[..v.len().min(8)])) } c.done() }

/// BAS-02: an asphalt road ends at asphalt, a bridge or an asphalt yard, or its surface fades out. Fading is read from the painted ground itself: half
/// tar or less within 3 m of the end and at least 6 m of mixed surface, a third of the length on short roads. Only tar counts as tar: what the gravel roads
/// themselves show of the tar layer per part of dirt layer is measured and taken off (promotion 3 painted gravel 46 % with the tar layer, so gravel passed for fading tar).
/// A faded end 15 m or less from another asphalt road is still a gap.
#[test] #[ignore] fn road_ends() { let mut c = Checks::new(); let plan = real_plan(); let (w, _) = real_world(); let lines: Vec<Vec<Vec2>> = plan.roads.iter().map(road_line).collect(); let (mut ends, mut faded, mut bad) = (0, 0, vec![]); let n = w.terrain.hf.n;
    let paint = |q: Vec2| { let (x, z) = ((q.x + WORLD_HALF).round().max(0.0) as usize, (q.y + WORLD_HALF).round().max(0.0) as usize); let k = z.min(n - 1) * n + x.min(n - 1); (w.terrain.splat_b[k][2] as f32 / 255.0, w.terrain.splat_a[k][2] as f32 / 255.0) };
    // gravel roads away from asphalt: tar layer over dirt layer, the middle value
    let mut g: Vec<f32> = plan.roads.iter().enumerate().filter(|(_, r)| r.cover == Cover::Gravel).flat_map(|(i, _)| lines[i].clone()).filter(|p| plan.roads.iter().enumerate().all(|(k, r)| r.cover != Cover::Asphalt || off(*p, &lines[k]) > r.half + 6.0)).map(paint).filter(|v| v.1 > 0.2).map(|v| v.0 / v.1).collect();
    g.sort_by(f32::total_cmp); let share = g.get(g.len() / 2).copied().unwrap_or(0.0); c.ok("BAS-02", "gravel roads were found to read the ground paint from", g.len() >= 20, format!("{} points, tar layer {share:.2} per part of dirt layer", g.len()));
    let hard = |q: Vec2| { let (tar, dirt) = paint(q); (tar - share * dirt).max(0.0) };
    for (i, r) in plan.roads.iter().enumerate().filter(|(_, r)| r.cover == Cover::Asphalt) { if lines[i].len() < 2 { continue } for start in [true, false] { let mut l = lines[i].clone(); if !start { l.reverse() } let p = l[0]; ends += 1;
        let gap = plan.roads.iter().enumerate().filter(|(k, q)| *k != i && q.cover == Cover::Asphalt).map(|(k, q)| off(p, &lines[k]) - q.half).fold(f32::MAX, f32::min);
        let bridge = plan.roads.iter().flat_map(|q| &q.bridges).any(|b| seg_dist(p, b.0, b.1).0 < 6.0); let yard = plan.paves.iter().any(|q| q.cover == Cover::Asphalt && p.cmpgt(q.lo - 1.0).all() && p.cmplt(q.hi + 1.0).all()); if gap < 1.0 || bridge || yard { continue }
        let (mut s, mut end, mut mixed) = (0.0f32, 0.0f32, 0.0f32); for q in l.windows(2) { let (d, v) = (q[0].distance(q[1]), hard(q[0])); if s < 3.0 { end = end.max(v) } if s < 26.0 && (0.03..0.93).contains(&v) { mixed += d } s += d }
        let ok = end <= 0.5 && mixed >= (s / 3.0).min(6.0); if ok && gap > 15.0 { faded += 1 } else { bad.push(format!("{} at ({:.0}, {:.0}), {}: {}", if r.name.is_empty() { "unnamed" } else { &r.name }, p.x, p.y, near_place(p), if ok { format!("fades out {gap:.0} m short of the next asphalt") } else { format!("asphalt {end:.2} at the end, {mixed:.0} m mixed, road {s:.0} m") })) } } }
    c.ok("BAS-02", &format!("{ends} ends of asphalt roads, {faded} fade out, the others join something"), bad.is_empty(), format!("{} stop bluntly: {bad:?}", bad.len())); c.done() }

/// BAS-03: the striking face of the pickaxe looks away from the body at rest; in the two-way swing it leads: at contact it looks where the tool goes (30 degrees),
/// never back at the chest. Sideways blows on an arc around him have the face square to the line from the chest (cosine 0; QA yes, 24 Dec). No part of the real mesh comes within 10 cm of
/// the head or the legs. Head: 11 cm ball. Thigh and shin: bones 8 and 6 cm thick.
#[test] fn tool_in_hand() { let mut c = Checks::new(); let reg = small_registry(); let id = reg.get(ItemKind::Pickaxe.mesh_name()).expect("pickaxe mesh"); let mesh: Vec<Vec3> = reg.asset(id).lods[0].verts.iter().step_by(3).map(|v| Vec3::from(v.pos)).collect(); let s = pal_gear::guns::sockets(ItemKind::Pickaxe);
    let flat = |_: f32, _: f32| 0.0; let base = AnimInput { hold: Hold::Pickaxe, grounded: true, ..Default::default() }; let go = |z: f32, sprint: bool| AnimInput { vel_local: vec3(0.0, 0.0, z), sprint, ..base };
    let seg = |p: Vec3, a: Vec3, b: Vec3| { let e = b - a; (p - a - e * ((p - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0)).length() };
    for (name, inp, swing) in [("idle", base, false), ("walk", go(2.5, false), false), ("run", go(5.6, false), false), ("sprint", go(7.8, true), false), ("swing", base, true), ("swing while running", go(5.6, false), true)] {
        let mut a = Animator::new(); a.set_item(Some(ItemKind::Pickaxe)); let mut i = inp; let (mut head, mut legs) = ((9.0f32, 0.0f32), (9.0f32, 0.0f32)); let mut rest = 9.0f32; let mut hits = vec![]; let mut last = Vec3::ZERO;
        for t in 0..300 { if swing && t >= 60 { let k = (t - 60) % 30; i.action = ActionKind::Swing; i.action_seq = 1 + (t as u32 - 60) / 30; i.action_t = k as f32 / 30.0 } a.update(&i, 1.0 / 60.0, 0, &flat); if t < 60 { continue }
            let j = |k: J| a.joints[k as usize].w_axis.truncate(); let x = a.weapon_xform(); let (h, chest) = (j(J::Head) + Vec3::Y * 0.10, j(J::Chest)); let bones = [(j(J::ThighL), j(J::ShinL), 0.08), (j(J::ShinL), j(J::FootL), 0.06), (j(J::ThighR), j(J::ShinR), 0.08), (j(J::ShinR), j(J::FootR), 0.06)];
            for v in &mesh { let p = x.transform_point3(*v); let d = p.distance(h) - 0.11; if d < head.0 { head = (d, t as f32 / 60.0) } for b in &bones { let d = seg(p, b.0, b.1) - b.2; if d < legs.0 { legs = (d, t as f32 / 60.0) } } }
            // cosine between where the maul face looks and the way from the chest to the tool's head
            let (mid, face) = (x.transform_point3(s.eject), x.transform_point3(s.muzzle)); let out = ((mid - chest).normalize_or(Vec3::NEG_Z)).dot((face - mid).normalize_or(Vec3::NEG_Z)); if !swing { rest = rest.min(out) } else if (t - 60) % 30 == 9 { let way = (mid - last).normalize_or(Vec3::ZERO); hits.push((way.dot((face - mid).normalize_or(Vec3::NEG_Z)), out)) } last = mid }
        if swing { let (lead, w) = hits.iter().fold((9.0f32, 9.0f32), |a, h| (a.0.min(h.0), a.1.min(h.1))); c.ok("BAS-03", &format!("pickaxe {name}: maul face leads at contact"), hits.len() >= 8 && lead > 0.86, format!("worst {:.0} degrees off its way", lead.clamp(-1.0, 1.0).acos().to_degrees())); c.ok("BAS-03", &format!("pickaxe {name}: maul face does not look back at the chest at contact"), hits.len() >= 8 && w > -0.17, format!("worst cosine {w:.2}, {} blows", hits.len())) } else { c.ok("BAS-03", &format!("pickaxe {name}: maul face looks away from the chest"), rest >= 0.3, format!("worst cosine {rest:.2}, {:.0} degrees off (limit 0.3, 73 degrees)", rest.clamp(-1.0, 1.0).acos().to_degrees())) }
        c.ok("BAS-03", &format!("pickaxe {name}: clear of the head by 10 cm"), head.0 >= 0.10, format!("closest {:.1} cm at {:.2} s", head.0 * 100.0, head.1)); c.ok("BAS-03", &format!("pickaxe {name}: clear of the legs by 10 cm"), legs.0 >= 0.10, format!("closest {:.1} cm at {:.2} s", legs.0 * 100.0, legs.1)) }
    c.done() }

/// Circle under an item as scene.rs draws it: 70 % of half the longer side of its mesh (items turn on the spot).
fn rad(k: ItemKind) -> f32 { let reg = small_registry(); reg.get(k.mesh_name()).map_or(0.1, |m| { let a = reg.asset(m); let e = a.max - a.min; e.x.max(e.z) * 0.35 * if k.is_gun() { 1.15 } else if k.is_ammo_or_res() { 1.3 } else { 1.4 } }) }
/// BAS-04: things dropped together lie side by side. Footprints of the real item meshes at the size scene.rs draws them, as circles of 70 % of
/// half their longer side (they turn on the spot).
#[test] fn drops_apart() { let mut c = Checks::new(); let r = seeds(0..64, |k| { let mut g = Rig::flat(3); let mut r = math::Rng::new(k); g.give(0, 1, ItemKind::AssaultRifle, Rarity::Common, 1); g.give(0, 2, ItemKind::PumpShotgun, Rarity::Rare, 1); g.give(0, 3, ItemKind::Medkit, Rarity::Common, 1); g.stock(0, 60 + r.below(60) as u32, 200); g.put(0, vec3(0.0, GROUND + 60.0, 0.0), r.f() * 6.0); g.sim.actors[0].mv.grounded = false; g.sim.actors[0].health = 1.0; g.sim.actors[0].shield = 0.0; let mut mixed = 0; for _ in 0..500 { g.tick(); let v = &g.sim.pickups; if (0..v.len()).any(|a| (0..a).any(|b| v[a].pos.distance(v[b].pos) < rad(v[a].stack.item) + rad(v[b].stack.item))) { mixed += 1 } }
        let v: Vec<(ItemKind, Vec3)> = g.sim.pickups.iter().map(|p| (p.stack.item, p.pos)).collect(); let (mut pairs, mut bad, mut worst) = (0, 0, (0.0f32, String::new())); for a in 0..v.len() { for b in 0..a { pairs += 1; let d = v[a].1.distance(v[b].1); let need = rad(v[a].0) + rad(v[b].0); if d < need { bad += 1; if need - d > worst.0 { worst = (need - d, format!("{:?} and {:?} {d:.2} m apart, need {need:.2}", v[a].0, v[b].0)) } } } } (v.len(), pairs, bad, worst, mixed) });
    let m = r.iter().map(|x| x.4).max().unwrap_or(0); println!("  things dropped together stay inside each other for up to {m} ticks ({:.2} s) while they fly apart", m as f32 / 60.0);
    let bad: usize = r.iter().map(|x| x.2).sum(); let w = r.iter().max_by(|a, b| a.3.0.total_cmp(&b.3.0)).map(|x| x.3.1.clone()).unwrap_or_default(); let n: usize = r.iter().map(|x| x.0).sum(); assert!(n > 64, "nothing was dropped"); c.ok("BAS-04", &format!("{n} items dropped by 64 players do not overlap"), bad == 0, format!("{bad} of {} pairs overlap, worst: {w}", r.iter().map(|x| x.1).sum::<usize>())); c.done() }
/// BAS-04 for the loot that lies about when a match starts on the real island: a gun and its ammo are two things, not one.
#[test] #[ignore] fn floor_loot_apart() { let mut c = Checks::new(); let (w, reg) = real_world(); let g = Rig::on(w.clone(), reg, 1, 1); let v = &g.sim.pickups; let mut bad = vec![]; for a in 0..v.len() { for b in 0..a { let d = v[a].pos.distance(v[b].pos); let need = rad(v[a].stack.item) + rad(v[b].stack.item); if d < need { bad.push((d, format!("{:?} and {:?} {d:.2} m apart (need {need:.2}) at {:.0}", v[a].stack.item, v[b].stack.item, v[a].pos))) } } }
    let same = bad.iter().filter(|x| x.0 < 0.02).count(); c.ok("BAS-04", &format!("{} floor items of a new match do not overlap", v.len()), bad.is_empty(), format!("{} pairs, {same} of them on the same spot: {:?}", bad.len(), bad.iter().take(5).map(|x| &x.1).collect::<Vec<_>>())); c.done() }
fn island() -> PhysWorld { let (w, reg) = real_world(); let hf = HeightField { n: w.terrain.hf.n, spacing: w.terrain.hf.spacing, origin: w.terrain.hf.origin, h: w.terrain.hf.h.clone() }; let mut p = PhysWorld::new(hf); for (i, o) in w.objects.iter().enumerate().filter(|o| o.1.solid) { p.add_all(&reg.asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } p }
/// BLD-21, a number and not a verdict: on how much of the island does ONE wall in front of the player end lower than 2.1 m above his feet (pal_build's COVER)?
#[test] #[ignore] fn one_wall_covers() { let mut p = island(); let (w, _) = real_world(); let mut r = math::Rng::new(5); // the wall the game really builds there: its lowest and highest point above the feet
    let mut wall = |q: Vec2| { let f = p.ground(q.x, q.y); if f <= 0.3 { return None } let feet = vec3(q.x, f, q.y); let mut b = pal_build::BuildWorld::default(); let t = b.target_moving(None, feet + Vec3::Y * 1.62, 0.0, 0.0, feet, Vec3::ZERO, PieceKind::Wall, 0, &p); if !t.valid { return None }
        let id = b.place(&t, Resource::Wood, 0, &mut p)?; let (mid, half) = b.bounds(id)?; b.destroy(id, &mut p); Some((mid.y - half.y - f, mid.y + half.y - f)) };
    let mut share = |v: Vec<Vec2>| { let s: Vec<(f32, f32)> = v.into_iter().filter_map(&mut wall).collect(); let n = s.len().max(1) as f32; format!("{:.0} % of {} (lowest point above the feet on average {:.2} m, highest {:.2} m)", s.iter().filter(|x| x.1 < 2.1).count() as f32 * 100.0 / n, s.len(), s.iter().map(|x| x.0).sum::<f32>() / n, s.iter().map(|x| x.1).sum::<f32>() / n) };
    let open: Vec<Vec2> = (0..20000).map(|_| vec2(r.range(-900.0, 900.0), r.range(-900.0, 900.0))).collect(); let town: Vec<Vec2> = w.pois.iter().filter(|q| q.named).flat_map(|q| (0..400).map(|_| q.pos + r.in_disc() * q.radius * 0.6).collect::<Vec<_>>()).collect();
    println!("NOTE BLD-21  one wall is too low to hide a standing player: whole island {}, inside named places {}", share(open), share(town)); }
/// BAS-04 where fights end: five loaded players go down on the same square metre, one after the other. At rest nothing may lie in anything else.
#[test] fn five_deaths_on_one_spot() { let mut c = Checks::new(); let r = seeds(0..24, |k| { let mut g = Rig::flat(9); let mut r = math::Rng::new(k + 900); for i in 0..5usize { g.give(i, 1, ItemKind::AssaultRifle, Rarity::Common, 1); g.give(i, 2, ItemKind::PumpShotgun, Rarity::Rare, 1); g.give(i, 3, ItemKind::Medkit, Rarity::Common, 1); g.stock(i, 60, 200) }
    for i in 0..5usize { let o = r.in_disc() * 0.5; g.put(i, vec3(o.x, GROUND + 60.0, o.y), 0.0); let a = &mut g.sim.actors[i]; a.mv.grounded = false; a.health = 1.0; a.shield = 0.0; g.run(150 + r.below(120) as usize) } g.run(900);
    let v: Vec<(ItemKind, Vec3)> = g.sim.pickups.iter().map(|p| (p.stack.item, p.pos)).collect(); let dead = g.sim.actors[..5].iter().filter(|a| !a.alive).count(); let mut bad = vec![]; for a in 0..v.len() { for b in 0..a { let d = v[a].1.distance(v[b].1); if d < rad(v[a].0) + rad(v[b].0) { bad.push(format!("seed {k}: {:?} and {:?} {d:.2} m apart", v[a].0, v[b].0)) } } } (dead, v.len(), bad, v.iter().map(|x| x.1.with_y(0.0).length()).fold(0.0, f32::max)) });
    let bad: Vec<&String> = r.iter().flat_map(|x| &x.2).collect(); assert!(r.iter().all(|x| x.0 == 5), "not everybody went down: {:?}", r.iter().map(|x| x.0).collect::<Vec<_>>()); c.ok("BAS-04", "five eliminations on one square metre, 24 times: nothing overlaps at rest", bad.is_empty(), format!("{} overlapping pairs among {} items, spread up to {:.1} m; {:?}", bad.len(), r.iter().map(|x| x.1).sum::<usize>(), r.iter().map(|x| x.3).fold(0.0, f32::max), bad.iter().take(4).collect::<Vec<_>>())); c.done() }
