//! MOV-14, MOV-15: a player on foot, with the real controller and nothing else (no building, no tools). Gets up every tower with a deck; gets out of and back into every furnished room.
#![cfg(feature = "world")]
use pal_core::phys::Owner;
use pal_core::*;
use pal_qa::foot::Land;
use pal_qa::*;

fn island() -> Land { let (w, reg) = real_world(); Land::new(w, reg) }

#[test] #[ignore] fn towers_on_foot() { let mut c = Checks::new(); let land = island(); let p = &land.phys; let (w, reg) = real_world(); let names = ["crane", "lighthouse", "clock_tower", "water_tower", "radio_mast"].map(|n| (n, reg.get(&format!("clutter/{n}"))));
    let all: Vec<(usize, &str)> = w.objects.iter().enumerate().filter_map(|(i, o)| names.iter().find(|n| n.1 == Some(o.mesh)).map(|n| (i, n.0))).collect();
    let res = seeds(0..all.len() as u64, |k| { let (i, name) = all[k as usize]; let o = &w.objects[i]; let g = p.ground(o.pos.x, o.pos.z); let own = Owner::Object(i as u32); let mut deck: Vec<(Vec3, bool)> = vec![];
        for x in -20..=20 { for z in -20..=20 { let q = o.pos + vec3(x as f32, 0.0, z as f32) * 0.4; let mut top = g + 60.0; for _ in 0..6 { let Some(h) = p.raycast(vec3(q.x, top, q.z), Vec3::NEG_Y, (top - g - 2.0).max(0.1), |_| false) else { break }; top = h.pos.y - 0.3; if top < g + 2.5 { break } if h.owner == own && h.nrm.y > 0.98 && land.free(h.pos + Vec3::Y * 0.02) { deck.push((h.pos, false)) } } } }
        let from: Vec<Vec3> = (0..24).filter_map(|k| { let a = k as f32 * std::f32::consts::TAU / 24.0; let q = o.pos + vec3(a.cos(), 0.0, a.sin()) * 12.0; let q = q.with_y(p.ground(q.x, q.z) + 0.02); (q.y > 0.2 && land.free(q)).then_some(q) }).collect();
        let mut top = -99.0f32; let (n, _) = land.explore(&from, 40000, |q| (q - o.pos).with_y(0.0).length() < 16.0 && q.y > 0.0, |q| q.y, |q| { if q.y > top && (q - o.pos).with_y(0.0).length() < 10.0 { top = q.y } for d in deck.iter_mut() { if (d.0 - q).length() < 0.6 { d.1 = true } } false });
        let mut lv: std::collections::BTreeMap<i32, (u32, u32)> = Default::default(); for d in &deck { let e = lv.entry(((d.0.y - g) * 2.0).round() as i32).or_default(); e.0 += 1; e.1 += d.1 as u32 } let best = deck.iter().filter(|d| d.1).map(|d| d.0.y - g).fold(0.0, f32::max); let most = deck.iter().map(|d| d.0.y - g).fold(0.0, f32::max);
        let list = lv.iter().filter(|e| e.1.0 >= 6).map(|(h, (a, b))| format!("{:.1} m {b}/{a}", *h as f32 / 2.0)).collect::<Vec<_>>().join(", "); (name, o.pos, from.len(), n, best, most, top - g, list) });
    let (mut bad, mut masts, mut lines) = (0u32, 0u32, vec![]); for (name, at, from, n, best, most, top, list) in res { let ok = most < 4.5 || best > 4.5; let mast = name == "radio_mast"; bad += !ok as u32; masts += (!ok && mast) as u32; // masts count too: they have had a stair since 23 Dec 21:00 (QA-029)
        lines.push(format!("  {} {name} at {at:.0}: stands up to {best:.1} m of {most:.1} m, highest place reached {top:.1} m; {from} starts, {n} places; levels {list}", if ok { "up  " } else { "NOT " })) } lines.sort(); for l in lines { println!("{l}") }
    println!("NOTE MOV-14  radio masts without a way up: {masts}"); c.ok("MOV-14", "towers whose deck a player reaches on foot", bad == 0, format!("{bad} of {} without a way up", all.len())); c.done() }

#[test] #[ignore] fn rooms_in_and_out() { let mut c = Checks::new(); let land = island(); let p = &land.phys; let (w, reg) = real_world(); let roof = |q: Vec3| p.raycast(q + Vec3::Y * 1.9, Vec3::Y, 9.0, |_| false).is_some();
    let spots: Vec<(Vec3, u32)> = w.loot.iter().filter(|l| roof(l.pos)).map(|l| { let on = p.raycast(l.pos + Vec3::Y * 1.9, Vec3::Y, 9.0, |_| false).map_or(0, |h| if let Owner::Object(i) = h.owner { i } else { 0 }); (l.pos, on) }).collect();
    let res = seeds(0..spots.len() as u64, |k| { let (l, over) = spots[k as usize]; let mut start = None; 'a: for r in [0.7f32, 0.9, 1.1, 1.3] { for a in 0..16 { let a = a as f32 * std::f32::consts::TAU / 16.0; for h in [0.05f32, 0.3, -0.4] { let q = l + vec3(a.cos() * r, h, a.sin() * r); if let Some(d) = p.raycast(q + Vec3::Y * 0.6, Vec3::NEG_Y, 1.6, |_| false) { let q = d.pos + Vec3::Y * 0.02; if d.nrm.y > 0.9 && land.free(q) && p.line_clear(q + Vec3::Y, l + Vec3::Y * 0.4, |_| false) { start = Some(q); break 'a } } } } }
        let name = reg.asset(w.objects[over as usize].mesh).name.clone(); let Some(s) = start else { return (l, name, "no place to stand beside it", 0) }; let far = |q: Vec3| (q - s).with_y(0.0).length(); let near = |q: Vec3| far(q) < 45.0 && q.y > -1.5; /* the open sea counts as outside too: he has to get into the water and out of it again */ let mut out = None; let hasty = 6000; let cap = 90000;
        // running out of steps is no proof that there is no way out: then search again, wide, and say "not decided" if even that is not enough
        let (mut n, mut ok) = (0, false); for limit in [hasty, cap] { (n, ok) = land.explore(&[s], limit, near, |q| far(q) - (q.y - s.y).abs() * 0.5, |q| { let o = far(q) > 3.0 && !roof(q) && (q.y < p.ground(q.x, q.z) + 0.4 || land.afloat(q)); if o { out = Some(q) } o }); if ok || n <= limit { break } }
        if !ok { return (l, name, if n > cap { "not decided" } else { "cannot leave" }, n) }
        let q = out.unwrap_or(s); let (n, ok) = land.explore(&[q], 9000, near, |q| -far(q) - (q.y - s.y).abs() * 2.0, |q| q.distance(l) < 1.6 && p.line_clear(q + Vec3::Y, l + Vec3::Y * 0.4, |_| false)); if ok { return (l, name, "good", n) }
        // the hasty search may just have run out of steps: look at everything within 45 m, nearest to the storey first, before saying no
        let mut close = (f32::MAX, q); let (n, ok) = land.explore(&[q], cap, near, |q| -(q.y - s.y).abs() * 3.0 - far(q) * 0.3, |q| { let d = q.distance(l); if d < close.0 { close = (d, q) } d < 1.6 && p.line_clear(q + Vec3::Y, l + Vec3::Y * 0.4, |_| false) }); if !ok { println!("  from outside at {q:.1} he comes no nearer to {l:.1} than {:.1} m, at {:.1}", close.0, close.1) } (l, name, if ok { "good" } else if n > cap { "not decided" } else { "cannot get back in" }, n) });
    let mut by: std::collections::BTreeMap<&str, u32> = Default::default(); for r in &res { *by.entry(r.2).or_default() += 1; if r.2 != "good" { println!("  {} at {:.1}, under {} ({} places tried)", r.2, r.0, r.1, r.3) } }
    let bad = res.iter().filter(|r| r.2.starts_with("cannot")).count(); println!("  {by:?}"); c.ok("MOV-15", "loot under a roof: out to the open and back in on foot", bad == 0, format!("{bad} of {}", res.len()));
    let open = res.iter().filter(|r| r.2 == "not decided").count(); c.ok("MOV-15", "every search came to an end (a search that ran out of steps proves nothing)", open == 0, format!("{open} of {}", res.len())); c.done() }
