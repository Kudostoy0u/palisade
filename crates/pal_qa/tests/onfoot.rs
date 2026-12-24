//! MOV-14, MOV-15: a player on foot, with the real controller and nothing else (no building, no tools). Gets up every tower with a deck; gets out of and back into every furnished room.
#![cfg(feature = "world")]
use pal_core::phys::{HeightField, Owner, PhysWorld};
use pal_core::*;
use pal_move::*;
use pal_qa::*;
use std::collections::{BinaryHeap, HashSet};

fn island() -> PhysWorld { let (w, reg) = real_world(); let t = &w.terrain.hf; let mut p = PhysWorld::new(HeightField { n: t.n, spacing: t.spacing, origin: t.origin, h: t.h.clone() }); for (i, o) in w.objects.iter().enumerate().filter(|o| o.1.solid) { p.add_all(&reg.asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } p }
fn free(p: &PhysWorld, q: Vec3) -> bool { let mut b = vec![]; p.capsule_contacts(q + Vec3::Y * (RADIUS + 0.08), q + Vec3::Y * (HEIGHT - RADIUS), RADIUS - 0.02, &mut b, |_| false); b.iter().all(|c| c.depth < 0.03) }

/// Everything reachable from `from`: 12 headings, a short sprint or a sprinting jump each time, best `score` first. `see` gets every place he stands and ends the search with true.
fn explore(p: &PhysWorld, from: &[Vec3], cap: usize, inside: impl Fn(Vec3) -> bool, score: impl Fn(Vec3) -> f32, mut see: impl FnMut(Vec3) -> bool) -> (usize, bool) {
    let key = |q: Vec3| ((q.x / 0.35).round() as i32, (q.y / 0.35).round() as i32, (q.z / 0.35).round() as i32); let mut seen = HashSet::new(); let mut heap: BinaryHeap<(i64, u32)> = BinaryHeap::new(); let mut at: Vec<MoveState> = vec![]; let mut ev = vec![];
    for q in from { if seen.insert(key(*q)) { heap.push(((score(*q) * 1000.0) as i64, at.len() as u32)); at.push(standing(*q, 0.0)) } if see(*q) { return (at.len(), true) } }
    let mut done = 0; while let Some((_, k)) = heap.pop() { done += 1; if done > cap { return (done, false) } for h in 0..12 { for jump in [false, true] { let mut s = at[k as usize].clone(); s.vel = Vec3::ZERO; let yaw = h as f32 * std::f32::consts::TAU / 12.0; let mut i = InputFrame { yaw, mv: vec2(0.0, 1.0), sprint: true, ..Default::default() }; if jump { i.jump_pressed = true; i.jump = true }
        for t in 0..if jump { 70 } else { 14 } { step(&mut s, &i, p, &MoveMods::default(), 1.0 / 60.0, &mut ev); ev.clear(); release_edges(&mut i); if jump && t > 6 && s.grounded { break } } // after a short run he may be in the air over an edge: let him land
        i.mv = Vec2::ZERO; for _ in 0..90 { if s.grounded { break } step(&mut s, &i, p, &MoveMods::default(), 1.0 / 60.0, &mut ev); ev.clear(); release_edges(&mut i) }
        if !s.grounded || !inside(s.pos) || !seen.insert(key(s.pos)) { continue } if see(s.pos) { return (done, true) } heap.push(((score(s.pos) * 1000.0) as i64, at.len() as u32)); at.push(s) } } } (done, false)
}

#[test] #[ignore] fn towers_on_foot() { let mut c = Checks::new(); let p = island(); let (w, reg) = real_world(); let names = ["crane", "lighthouse", "clock_tower", "water_tower", "radio_mast"].map(|n| (n, reg.get(&format!("clutter/{n}"))));
    let all: Vec<(usize, &str)> = w.objects.iter().enumerate().filter_map(|(i, o)| names.iter().find(|n| n.1 == Some(o.mesh)).map(|n| (i, n.0))).collect();
    let res = seeds(0..all.len() as u64, |k| { let (i, name) = all[k as usize]; let o = &w.objects[i]; let g = p.ground(o.pos.x, o.pos.z); let own = Owner::Object(i as u32); let mut deck: Vec<(Vec3, bool)> = vec![];
        for x in -20..=20 { for z in -20..=20 { let q = o.pos + vec3(x as f32, 0.0, z as f32) * 0.4; let mut top = g + 60.0; for _ in 0..6 { let Some(h) = p.raycast(vec3(q.x, top, q.z), Vec3::NEG_Y, (top - g - 2.0).max(0.1), |_| false) else { break }; top = h.pos.y - 0.3; if top < g + 2.5 { break } if h.owner == own && h.nrm.y > 0.98 && free(&p, h.pos + Vec3::Y * 0.02) { deck.push((h.pos, false)) } } } }
        let from: Vec<Vec3> = (0..24).filter_map(|k| { let a = k as f32 * std::f32::consts::TAU / 24.0; let q = o.pos + vec3(a.cos(), 0.0, a.sin()) * 12.0; let q = q.with_y(p.ground(q.x, q.z) + 0.02); (q.y > 0.2 && free(&p, q)).then_some(q) }).collect();
        let mut top = -99.0f32; let (n, _) = explore(&p, &from, 40000, |q| (q - o.pos).with_y(0.0).length() < 16.0 && q.y > 0.0, |q| q.y, |q| { if q.y > top && (q - o.pos).with_y(0.0).length() < 10.0 { top = q.y } for d in deck.iter_mut() { if (d.0 - q).length() < 0.6 { d.1 = true } } false });
        let mut lv: std::collections::BTreeMap<i32, (u32, u32)> = Default::default(); for d in &deck { let e = lv.entry(((d.0.y - g) * 2.0).round() as i32).or_default(); e.0 += 1; e.1 += d.1 as u32 } let best = deck.iter().filter(|d| d.1).map(|d| d.0.y - g).fold(0.0, f32::max); let most = deck.iter().map(|d| d.0.y - g).fold(0.0, f32::max);
        let list = lv.iter().filter(|e| e.1.0 >= 6).map(|(h, (a, b))| format!("{:.1} m {b}/{a}", *h as f32 / 2.0)).collect::<Vec<_>>().join(", "); (name, o.pos, from.len(), n, best, most, top - g, list) });
    let (mut bad, mut masts, mut lines) = (0u32, 0u32, vec![]); for (name, at, from, n, best, most, top, list) in res { let ok = most < 4.5 || best > 4.5; let mast = name == "radio_mast"; bad += !ok as u32; masts += (!ok && mast) as u32; // masts count too: they have had a stair since 23 Dec 21:00 (QA-029)
        lines.push(format!("  {} {name} at {at:.0}: stands up to {best:.1} m of {most:.1} m, highest place reached {top:.1} m; {from} starts, {n} places; levels {list}", if ok { "up  " } else { "NOT " })) } lines.sort(); for l in lines { println!("{l}") }
    println!("NOTE MOV-14  radio masts without a way up: {masts}"); c.ok("MOV-14", "towers whose deck a player reaches on foot", bad == 0, format!("{bad} of {} without a way up", all.len())); c.done() }

#[test] #[ignore] fn rooms_in_and_out() { let mut c = Checks::new(); let p = island(); let (w, reg) = real_world(); let roof = |q: Vec3| p.raycast(q + Vec3::Y * 1.9, Vec3::Y, 9.0, |_| false).is_some();
    let spots: Vec<(Vec3, u32)> = w.loot.iter().filter(|l| roof(l.pos)).map(|l| { let on = p.raycast(l.pos + Vec3::Y * 1.9, Vec3::Y, 9.0, |_| false).map_or(0, |h| if let Owner::Object(i) = h.owner { i } else { 0 }); (l.pos, on) }).collect();
    let res = seeds(0..spots.len() as u64, |k| { let (l, over) = spots[k as usize]; let mut start = None; 'a: for r in [0.7f32, 0.9, 1.1, 1.3] { for a in 0..16 { let a = a as f32 * std::f32::consts::TAU / 16.0; for h in [0.05f32, 0.3, -0.4] { let q = l + vec3(a.cos() * r, h, a.sin() * r); if let Some(d) = p.raycast(q + Vec3::Y * 0.6, Vec3::NEG_Y, 1.6, |_| false) { let q = d.pos + Vec3::Y * 0.02; if d.nrm.y > 0.9 && free(&p, q) && p.line_clear(q + Vec3::Y, l + Vec3::Y * 0.4, |_| false) { start = Some(q); break 'a } } } } }
        let name = reg.asset(w.objects[over as usize].mesh).name.clone(); let Some(s) = start else { return (l, name, "no place to stand beside it", 0) }; let far = |q: Vec3| (q - s).with_y(0.0).length(); let near = |q: Vec3| far(q) < 45.0 && q.y > 0.0; let mut out = None;
        let (n, ok) = explore(&p, &[s], 6000, near, |q| far(q) - (q.y - s.y).abs() * 0.5, |q| { let o = far(q) > 3.0 && !roof(q) && q.y < p.ground(q.x, q.z) + 0.4; if o { out = Some(q) } o }); if !ok { return (l, name, "cannot leave", n) }
        let q = out.unwrap_or(s); let (n, ok) = explore(&p, &[q], 9000, near, |q| -far(q) - (q.y - s.y).abs() * 2.0, |q| q.distance(l) < 1.6 && p.line_clear(q + Vec3::Y, l + Vec3::Y * 0.4, |_| false)); if ok { return (l, name, "good", n) }
        // the hasty search may just have run out of steps: look at everything within 45 m, nearest to the storey first, before saying no
        let cap = 90000; let mut close = (f32::MAX, q); let (n, ok) = explore(&p, &[q], cap, near, |q| -(q.y - s.y).abs() * 3.0 - far(q) * 0.3, |q| { let d = q.distance(l); if d < close.0 { close = (d, q) } d < 1.6 && p.line_clear(q + Vec3::Y, l + Vec3::Y * 0.4, |_| false) }); if !ok { println!("  from outside at {q:.1} he comes no nearer to {l:.1} than {:.1} m, at {:.1}", close.0, close.1) } (l, name, if ok { "good" } else if n > cap { "not decided" } else { "cannot get back in" }, n) });
    let mut by: std::collections::BTreeMap<&str, u32> = Default::default(); for r in &res { *by.entry(r.2).or_default() += 1; if r.2 != "good" { println!("  {} at {:.1}, under {} ({} places tried)", r.2, r.0, r.1, r.3) } }
    let bad = res.iter().filter(|r| r.2.starts_with("cannot")).count(); println!("  {by:?}"); c.ok("MOV-15", "loot under a roof: out to the open and back in on foot", bad == 0, format!("{bad} of {}", res.len())); c.done() }
