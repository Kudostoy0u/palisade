//! What a stranger would notice in five seconds (qa/BASICS.md), measured instead of looked for.
use pal_character::Animator;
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

/// BAS-02: an asphalt road ends at asphalt, a bridge, an asphalt yard, or under a piece whose mesh name contains `road_fade`; not
/// bluntly on gravel, dirt or grass. No such piece exists on 23 Dec.
#[test] #[ignore] fn road_ends() { let mut c = Checks::new(); let plan = real_plan(); let (w, reg) = real_world(); let lines: Vec<Vec<Vec2>> = plan.roads.iter().map(road_line).collect(); let (mut ends, mut bad) = (0, vec![]);
    for (i, r) in plan.roads.iter().enumerate().filter(|(_, r)| r.cover == Cover::Asphalt) { let l = &lines[i]; if l.len() < 2 { continue } for p in [l[0], l[l.len() - 1]] { ends += 1;
        let met = |hard: bool| plan.roads.iter().enumerate().any(|(k, q)| k != i && (q.cover == Cover::Asphalt) == hard && off(p, &lines[k]) < q.half + 1.0); let road = met(true); let bridge = plan.roads.iter().flat_map(|q| &q.bridges).any(|b| seg_dist(p, b.0, b.1).0 < 6.0);
        let yard = plan.paves.iter().any(|q| q.cover == Cover::Asphalt && p.cmpgt(q.lo - 1.0).all() && p.cmplt(q.hi + 1.0).all());
        let faded = w.objects.iter().any(|o| reg.asset(o.mesh).name.contains("road_fade") && vec2(o.pos.x, o.pos.z).distance(p) < 8.0);
        if !(road || bridge || yard || faded) { bad.push(format!("{}: {} at ({:.0}, {:.0}), {}", if met(false) { "blunt end on gravel or dirt" } else { "on nothing" }, if r.name.is_empty() { "unnamed" } else { &r.name }, p.x, p.y, near_place(p))) } } }
    c.ok("BAS-02", &format!("{ends} ends of asphalt roads lead somewhere"), bad.is_empty(), format!("{} do not: {bad:?}", bad.len())); c.done() }

/// BAS-03: the striking face of the pickaxe looks away from the body at rest and at contact, and no part of the real mesh comes within 10 cm of
/// the head or the legs. Head: 11 cm ball. Thigh and shin: bones 8 and 6 cm thick.
#[test] fn tool_in_hand() { let mut c = Checks::new(); let reg = small_registry(); let id = reg.get(ItemKind::Pickaxe.mesh_name()).expect("pickaxe mesh"); let mesh: Vec<Vec3> = reg.asset(id).lods[0].verts.iter().step_by(3).map(|v| Vec3::from(v.pos)).collect(); let s = pal_gear::guns::sockets(ItemKind::Pickaxe);
    let flat = |_: f32, _: f32| 0.0; let base = AnimInput { hold: Hold::Pickaxe, grounded: true, ..Default::default() }; let go = |z: f32, sprint: bool| AnimInput { vel_local: vec3(0.0, 0.0, z), sprint, ..base };
    let seg = |p: Vec3, a: Vec3, b: Vec3| { let e = b - a; (p - a - e * ((p - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0)).length() };
    for (name, inp, swing) in [("idle", base, false), ("walk", go(2.5, false), false), ("run", go(5.6, false), false), ("sprint", go(7.8, true), false), ("swing", base, true), ("swing while running", go(5.6, false), true)] {
        let mut a = Animator::new(); a.set_item(Some(ItemKind::Pickaxe)); let mut i = inp; let (mut head, mut legs) = ((9.0f32, 0.0f32), (9.0f32, 0.0f32)); let mut rest = 9.0f32; let mut hits = vec![];
        for t in 0..300 { if swing && t >= 60 { let k = (t - 60) % 30; i.action = ActionKind::Swing; i.action_seq = 1 + (t as u32 - 60) / 30; i.action_t = k as f32 / 30.0 } a.update(&i, 1.0 / 60.0, 0, &flat); if t < 60 { continue }
            let j = |k: J| a.joints[k as usize].w_axis.truncate(); let x = a.weapon_xform(); let (h, chest) = (j(J::Head) + Vec3::Y * 0.10, j(J::Chest)); let bones = [(j(J::ThighL), j(J::ShinL), 0.08), (j(J::ShinL), j(J::FootL), 0.06), (j(J::ThighR), j(J::ShinR), 0.08), (j(J::ShinR), j(J::FootR), 0.06)];
            for v in &mesh { let p = x.transform_point3(*v); let d = p.distance(h) - 0.11; if d < head.0 { head = (d, t as f32 / 60.0) } for b in &bones { let d = seg(p, b.0, b.1) - b.2; if d < legs.0 { legs = (d, t as f32 / 60.0) } } }
            // cosine between where the maul face looks and the way from the chest to the tool's head
            let (mid, face) = (x.transform_point3(s.eject), x.transform_point3(s.muzzle)); let out = ((mid - chest).normalize_or(Vec3::NEG_Z)).dot((face - mid).normalize_or(Vec3::NEG_Z)); if !swing { rest = rest.min(out) } else if (t - 60) % 30 == 9 { hits.push(out) } }
        if swing { let w = hits.iter().copied().fold(9.0, f32::min); c.ok("BAS-03", &format!("pickaxe {name}: maul face looks away from the chest at contact"), w > 0.0, format!("worst cosine {w:.2} of {:?}", hits.iter().map(|h| (h * 100.0).round() / 100.0).collect::<Vec<_>>())) } else { c.ok("BAS-03", &format!("pickaxe {name}: maul face looks away from the chest"), rest >= 0.3, format!("worst cosine {rest:.2}, {:.0} degrees off (limit 0.3, 73 degrees)", rest.clamp(-1.0, 1.0).acos().to_degrees())) }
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
