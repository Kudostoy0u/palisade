//! Second authoring pass, run once buildings are assembled and door positions are known: worn paths from every door to the street,
//! doorsteps kept clear, lamps along streets, poles along country roads, planting and clutter at the foot of walls, fences cut where paths cross.
use crate::building::{BldInfo, Use};
use crate::plan::*;
use crate::terrain::{road_line, seg_dist};
use pal_core::math::Rng;
use pal_core::*;

/// Rough footprint radius used while dressing (exact bounds are checked by the layout test).
fn radius(m: &str) -> f32 { let n = m.rsplit('/').next().unwrap_or(m); match n { "car_sedan" | "car_pickup" | "van" | "tractor" | "boat_small" => 2.4, "shipping_container" | "container_open" => 3.2, "clock_tower" | "lighthouse" | "water_tower" | "fountain" | "crane" => 4.2, "silo" | "greenhouse" | "gas_canopy" => 3.4, "fence_wood" | "fence_chain" | "hedge" | "wall_stone" => 0.6, "market_stall" | "tent" | "picnic_table" | "swing_set" | "slide" | "crate_stack" | "dumpster" | "sandbags" => 1.6, "bale_stack" | "bale_rounds" | "stone_heap" | "log_stack" => 1.9, "root_clamp" | "farm_trailer" => 2.4, _ => 0.7 } }
/// Things a place or a system counts on: never moved, never dropped; paths go around them.
pub fn fixture(m: &str) -> bool { crate::places::regional(m) || matches!(m.rsplit('/').next().unwrap_or(m), "gas_pump" | "gas_canopy" | "clock_tower" | "lighthouse" | "water_tower" | "crane" | "radio_mast" | "silo" | "windpump" | "fountain" | "statue_surveyor" | "billboard" | "antenna_dish" | "courier") }
fn fence_half(m: &str) -> Option<f32> { Some(match m.rsplit('/').next().unwrap_or(m) { "fence_wood" | "fence_chain" | "hedge" | "wall_stone" => 2.5, "fence_picket" => 1.25, _ => return None }) }
fn in_rect(p: Vec2, r: (Vec2, Vec2), grow: f32) -> bool { p.cmpgt(r.0 - grow).all() && p.cmplt(r.1 + grow).all() }
impl Prop { /// > 0 for things a player cannot walk through
    pub fn solid_radius(&self) -> f32 { if crate::veg::class(&self.mesh) == Some(crate::veg::Class::Tree) && self.mesh.starts_with("nature/") { 0.7 * self.scale } else if self.mesh.starts_with("nature/") && !self.mesh.contains("rock") && !self.mesh.contains("log") { 0.0 } else if self.r > 0.0 { self.r * self.scale } else { radius(&self.mesh) * self.scale } } }

struct D { discs: Vec<(Vec2, f32)>, keep: Vec<(Vec2, Vec2, f32)>, rects: Vec<(Vec2, Vec2)> }
impl D {
    fn free(&self, p: Vec2, r: f32, wall: f32) -> bool { !self.rects.iter().any(|q| in_rect(p, *q, wall)) && !self.discs.iter().any(|d| d.0.distance(p) < d.1 + r) && !self.keep.iter().any(|k| seg_dist(p, k.0, k.1).0 < k.2 + r) }
    fn add(&mut self, plan: &mut Plan, m: &str, p: Vec2, yaw: f32, s: f32, tint: [u8; 3]) { self.discs.push((p, radius(m) * s)); plan.props.push(Prop { mesh: m.into(), p, y: Y::Ground, yaw, scale: s, tint, r: 0.0 }) }
}
fn way(pts: Vec<Vec2>, half: f32, cover: Cover, name: &str) -> Road { Road { pts, half, cover, pins: vec![], bridges: vec![], street: true, name: name.into() } }

/// Returns capsules (a, b, radius) that must stay free of anything solid: doorsteps and paths.
pub fn dress(plan: &mut Plan, infos: &[BldInfo], seed: u64) -> Vec<(Vec2, Vec2, f32)> {
    let mut rng = Rng::new(seed ^ 0xd2e55); let mut d = D { discs: vec![], keep: vec![], rects: plan.blds.iter().map(|b| b.rect()).collect() };
    let lines: Vec<(Vec<Vec2>, f32, bool)> = plan.roads.iter().map(|r| (road_line(r), r.half, r.street)).collect();
    // roads by 32 m tile; anything farther than 40 m counts as no road
    let tile = |v: f32| ((v + WORLD_HALF) / 32.0).clamp(0.0, 63.0) as usize; let mut bins: Vec<Vec<(Vec2, Vec2, f32)>> = vec![vec![]; 64 * 64]; for (l, h, _) in &lines { for w in l.windows(2) { let (a, b) = (w[0].min(w[1]) - 40.0, w[0].max(w[1]) + 40.0); for j in tile(a.y)..=tile(b.y) { for i in tile(a.x)..=tile(b.x) { bins[j * 64 + i].push((w[0], w[1], *h)) } } } }
    let near_road = |p: Vec2| -> (f32, Vec2) { let mut b = (999.0f32, p); for (u, v, h) in &bins[tile(p.y) * 64 + tile(p.x)] { let (q, t) = seg_dist(p, *u, *v); if q - h < b.0 { b = (q - h, u.lerp(*v, t)) } } b };
    let decked = |plan: &Plan, r: (Vec2, Vec2)| plan.decks.iter().any(|q| in_rect((r.0 + r.1) * 0.5, *q, 8.0));
    let fixed: Vec<(Vec2, f32)> = plan.props.iter().filter(|q| fixture(&q.mesh)).map(|q| (q.p, if q.mesh.ends_with("canopy") { 0.0 } else { q.solid_radius() * 0.8 })).collect();
    // ---- doors: apron and a path to the nearest street
    for (i, f) in infos.iter().enumerate() { let b = plan.blds[i]; let deck = b.piles || decked(plan, d.rects[i]); let reach = if matches!(b.usage, Use::House | Use::Cabin | Use::Inn | Use::Lab) { 32.0 } else { 20.0 }; let cover = if matches!(b.style, "barn" | "cabin") { Cover::Dirt } else { Cover::Gravel };
        for q in f.doors.iter().filter(|q| q.exterior && (q.pos.y - b.y).abs() < 1.0) { let p = vec2(q.pos.x, q.pos.z); let v = math::yaw_dir(q.yaw); let mut o = vec2(v.x, v.z); if (p - (d.rects[i].0 + d.rects[i].1) * 0.5).dot(o) < 0.0 { o = -o }
            d.keep.push((p, p + o * 5.5, q.half.max(0.8) + 0.5)); if deck { continue } let step = p + o * if b.porch { 4.2 } else { 2.2 }; let half = q.half.max(0.75) + 0.15; plan.paths.push(way(vec![p + o * 0.2, step], half, cover, "doorstep"));
            let (dist, t) = near_road(step); if dist < 0.5 || dist > reach { continue } let along = o * (t - step).dot(o);
            let side = o.perp(); let swing = |k: f32| { let m = step + side * k; vec![step, m, m + along, t + side * k] }; for r in [vec![step, step + along, t], vec![step, t - along, t], vec![step, t], swing(2.6), swing(-2.6), swing(5.0), swing(-5.0)] { let mut v: Vec<Vec2> = vec![]; for x in r { if v.last().is_none_or(|l| l.distance(x) > 0.3) { v.push(x) } }
                let blocked = v.windows(2).any(|w| { let n = (w[0].distance(w[1]) / 0.5).ceil() as i32; (0..=n).any(|k| { let x = w[0].lerp(w[1], k as f32 / n.max(1) as f32); d.rects.iter().enumerate().any(|(j, r)| in_rect(x, *r, if j == i { 0.3 } else { 0.8 })) }) }); if blocked || v.len() < 2 || v.windows(2).any(|w| fixed.iter().any(|q| seg_dist(q.0, w[0], w[1]).0 < q.1 + 0.95)) { continue }
                for w in v.windows(2) { d.keep.push((w[0], w[1], 0.9)) } plan.paths.push(way(v, if q.half > 1.0 { 1.7 } else { 0.85 }, cover, "path")); break } } }
    // ---- fences and small things give way to paths and streets
    let keep = &d.keep; let hit = |a: Vec2, b: Vec2, r: f32| keep.iter().any(|k| (0..=6).any(|i| seg_dist(a.lerp(b, i as f32 / 6.0), k.0, k.1).0 < k.2 + r));
    // yard goods belong outside: nothing that stands on the terrain may stick up through a floor or into stairs and bays
    let rects = d.rects.clone(); let annex: Vec<(Vec2, f32)> = infos.iter().flat_map(|f| f.annex.iter().copied()).collect();
    let bad = |p: Vec2, k: f32| rects.iter().any(|r| in_rect(p, *r, k * 0.6)) || annex.iter().any(|a| a.0.distance(p) < a.1 * 0.8 + k * 0.5); let authored = std::mem::take(&mut plan.props); let mut spots: Vec<(Vec2, f32)> = authored.iter().map(|q| (q.p, q.solid_radius())).collect();
    // a stack (hull on its cradle, woodpile) is one thing: a piece that rests on another belongs to the pieces placed right before it
    let mut units: Vec<Vec<usize>> = vec![]; for (n, q) in authored.iter().enumerate() { let near = units.last().is_some_and(|u| u.iter().any(|m| authored[*m].p.distance(q.p) < 2.0)); let stacked = matches!(q.y, Y::Up(_)) || (near && matches!(authored.get(n + 1).map(|x| x.y), Some(Y::Up(_))) && units.last().is_some_and(|u| matches!(authored[*u.last().unwrap_or(&n)].y, Y::Up(_)))); match units.last_mut() { Some(u) if near && stacked => u.push(n), _ => units.push(vec![n]) } }
    for u in &units { let q = &authored[u[0]]; let k = q.solid_radius(); if u.len() == 1 { if k == 0.0 || matches!(q.y, Y::Abs(_) | Y::Floor(_)) || fixture(&q.mesh) { if fixture(&q.mesh) && matches!(q.y, Y::Ground) && bad(q.p, k * 0.4) { plan.lost.push((q.mesh.clone(), q.p, "fixture inside a building")) } plan.props.push(q.clone()); continue }
        if let Some(h) = fence_half(&q.mesh) { let u = vec2(q.yaw.cos(), -q.yaw.sin()) * h * q.scale; if !hit(q.p - u, q.p + u, 0.15) && !(0..=4).any(|i| near_road(q.p + u * (i as f32 * 0.5 - 1.0)).0 < 0.3) && !bad(q.p, k) { plan.props.push(q.clone()) } continue } } // an opening in a fence is the point of a path
        let clear = |o: Vec2, moved: bool| u.iter().all(|m| { let q = &authored[*m]; let (p, k) = (q.p + o, q.solid_radius()); !hit(p, p, k * 0.6) && !bad(p, k) && (!moved || (near_road(p).0 > k * 0.5 && !spots.iter().enumerate().any(|(x, s)| !u.contains(&x) && s.1 > 0.0 && s.0.distance(p) < (s.1 + k) * 0.75))) });
        // step aside rather than vanish
        let to = if clear(Vec2::ZERO, false) { Some(Vec2::ZERO) } else { (1..=9).flat_map(|ring| (0..16).map(move |a| Vec2::from_angle(a as f32 * std::f32::consts::FRAC_PI_8) * ring as f32 * 0.5)).find(|o| clear(*o, true)) };
        for m in u { match to { Some(o) => { let mut q = authored[*m].clone(); q.p += o; spots[*m].0 = q.p; plan.props.push(q) } None => { spots[*m].1 = 0.0; plan.lost.push((authored[*m].mesh.clone(), authored[*m].p, "no room beside a path or building")) } } } }
    d.discs = plan.props.iter().map(|q| (q.p, if q.r > 0.0 { q.solid_radius() } else { radius(&q.mesh) * q.scale })).collect();
    d.discs.extend(infos.iter().flat_map(|f| f.annex.iter().copied()));
    // ---- street lamps and country poles
    for (ri, (l, half, street)) in lines.iter().enumerate() { if plan.roads[ri].cover != Cover::Asphalt || *half < 2.9 { continue } let (gap, off) = if *street { (24.0, 1.1) } else { (44.0, 4.2) }; let mut s = gap * 0.4; let mut n = 0;
        for w in l.windows(2) { let u = (w[1] - w[0]).normalize_or(Vec2::X); let mut len = w[0].distance(w[1]); let mut a = w[0];
            while s < len { a += u * s; len -= s; s = gap; let side = if *street && n % 2 == 1 { -1.0 } else { 1.0 }; n += 1; let p = a + u.perp() * side * (half + off);
                if plan.no_poles.iter().any(|q| q.0.distance(p) < q.1) || plan.roads[ri].bridges.iter().any(|b| seg_dist(p, b.0, b.1).0 < 14.0) || near_road(p).0 < 0.5 || !d.free(p, 0.6, if *street { 0.9 } else { 5.0 }) || (!*street && plan.pads.iter().any(|q| in_rect(p, (q.c - q.half, q.c + q.half), 0.0))) { continue }
                let f = -u.perp() * side; if *street { d.add(plan, "clutter/lamp_post", p, (-f.x).atan2(-f.y), 1.0, WHITE) } else { d.add(plan, "clutter/power_pole", p, (-u.x).atan2(-u.y), 1.0, WHITE) } } s -= len } }
    // ---- foot of walls: planting for homes, working clutter for works
    for i in 0..plan.blds.len() { let b = plan.blds[i]; let (lo, hi) = d.rects[i]; if b.piles || decked(plan, (lo, hi)) { continue } let homely = matches!(b.usage, Use::House | Use::Cabin | Use::Inn | Use::Shop); let snow = b.y > 80.0; let flower = *rng.pick(&[[255, 150, 120], [255, 240, 215], [255, 214, 110], [196, 170, 240]]);
        for side in 0..4 { let (a, u, o) = match side { 0 => (lo, Vec2::X, -Vec2::Y), 1 => (vec2(hi.x, lo.y), Vec2::Y, Vec2::X), 2 => (vec2(lo.x, hi.y), Vec2::X, Vec2::Y), _ => (lo, Vec2::Y, -Vec2::X) }; let len = if side % 2 == 0 { hi.x - lo.x } else { hi.y - lo.y }; let mut t = 1.0 + rng.f() * 1.5; let bed = rng.chance(0.65);
            while t < len - 0.6 { let r = rng.f(); let p = a + u * t + o * rng.range(0.8, 1.2); t += rng.range(1.1, 2.6); if near_road(p).0 < 0.4 { continue } let paved = plan.paves.iter().any(|q| in_rect(p, (q.lo, q.hi), 0.0) && matches!(q.cover, Cover::Asphalt | Cover::Gravel));
                let (m, s, tint): (&str, f32, [u8; 3]) = if homely && !paved { if !bed || snow { if r < 0.25 { (if snow { "nature/bush_snow" } else { "nature/bush_b" }, 0.6, WHITE) } else { continue } } else if r < 0.42 { (*rng.pick(&["nature/bush_a", "nature/bush_b"]), rng.range(0.42, 0.62), WHITE) } else if r < 0.78 { ("nature/flowers_b", rng.range(0.9, 1.25), flower) } else { ("nature/fern_a", rng.range(0.7, 1.0), WHITE) } }
                    else if homely { match r { r if r < 0.16 => ("clutter/planter", 1.0, WHITE), r if r < 0.24 => ("clutter/trash_can", 1.0, WHITE), r if r < 0.32 => ("clutter/bench", 1.0, WHITE), r if r < 0.38 => ("clutter/crate_wood", 0.9, WHITE), _ => continue } }
                    else { match r { r if r < 0.13 => ("clutter/barrel", 1.0, WHITE), r if r < 0.24 => ("clutter/pallet", 1.0, WHITE), r if r < 0.32 => ("clutter/crate_wood", 1.0, WHITE), r if r < 0.37 => ("clutter/dumpster", 1.0, WHITE), r if r < 0.5 && !paved && !snow => ("nature/bush_c", 0.45, WHITE), _ => continue } };
                let soft = m.starts_with("nature/"); let p = if m == "clutter/dumpster" { p + o * 0.5 } else { p }; if !d.free(p, if soft { 0.15 } else { radius(m) * s }, 0.45) { continue } let yaw = if soft { rng.f() * 6.28 } else { (-o.x).atan2(-o.y) + rng.range(-0.12, 0.12) }; d.add(plan, m, p, yaw, s, tint) } } }
    d.keep
}
