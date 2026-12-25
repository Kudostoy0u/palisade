//! Where vehicles stand at the start of a match.
//!
//! The rule, for a place chosen by hand ([`Ground::check`]) as for one found here ([`plan`]):
//! * Trucks stand where work is done: on or beside a road or yard in a named place. Buggies stand on open ground (grass, sand, dirt) at the edge of
//!   places and at small landmarks. Skiffs lie alongside low docks with water under the whole hull, or off a beach, bow to the sea, where one wades out to them.
//! * The port and the rig have a skiff in every match ([`HARBOURS`]), then the beaches ([`SANDS`]), then whatever other docks there are.
//! * Never in front of a door, never on loot, never so that a road is shut: a truck still gets past on one side.
//! * Level enough to stay (12 degrees), dry, nothing solid within 0.9 m, on land with room to drive (no islets), room to get in on the driver's side, and 9 m of free way ahead or behind.
//! * Never where no road leads out: from a truck or buggy one can drive to most places on the island (a quarry's benches are level enough, but there is no way down).
//! * Not two of a kind within [`APART`], so that a landing finds one and not five.
//!
//! Same island and seed, same places. Runs once, after `Sim::new` and before `Vehicles::new`.
use crate::{bot::DriveMap, tune::spec, Spot};
use pal_core::{math::*, phys::*, *};
use pal_sim::Sim;

/// How many of truck, buggy, skiff at most.
pub const COUNT: [usize; 3] = [18, 18, 18];
/// Harbours that are never without a skiff: middle (x, z) and how far around it to look, m. Port Ballast, the rig "Soundings".
pub const HARBOURS: [(Vec2, f32); 2] = [(vec2(610.0, 740.0), 130.0), (vec2(-880.0, 615.0), 40.0)];
/// Middles of the beaches' waterlines (pal_world, places/beaches.rs). A beach that has moved, or has no water of the right depth, gets no skiff. Empty = no skiffs at beaches.
pub const SANDS: [Vec2; 6] = [vec2(593.0, 254.0), vec2(716.0, -42.0), vec2(-410.0, 705.0), vec2(-716.0, 543.0), vec2(-248.0, -784.0), vec2(-734.0, 63.0)];
/// How far from such a middle a skiff may lie, and the most that is given to beaches in one match.
const SAND_REACH: f32 = 34.0; const AT_SANDS: usize = 5;
/// Depth under a skiff off a beach, and how deep somebody may stand who gets in there.
const SHALLOW: f32 = 0.45; const WADE: f32 = 1.0;
/// Planes at the air station, beside its runway and facing it. 0 = none are placed: the switch until Integration opens them.
pub const PLANES: usize = 3;
/// The runway of Windsock Field: from, to (x, z), and how far beside its middle a plane stands, m.
pub const RUNWAY: (Vec2, Vec2, f32) = (vec2(-785.0, 363.0), vec2(-542.0, 363.0), 17.0);
/// Metres between two of a kind, and between any two.
pub const APART: (f32, f32) = (95.0, 22.0);
/// Free depth under a skiff.
const DEPTH: f32 = 0.8;
/// Way a truck needs to pass a parked vehicle.
const LANE: f32 = 3.0;
/// From the footprint to the middle of a doorway.
const DOOR: f32 = 3.0;

/// What the rule needs to know about the island besides `Sim`: doorways and docks, by mesh name.
pub struct Ground { pub doors: Vec<Vec3>, /// middle of a dock segment and its yaw
    pub docks: Vec<(Vec3, f32)>, /// cells of CELL metres on dry land that is large enough to be worth a drive
    pub wide: Vec<bool> }
const CELL: f32 = 8.0;
const N: usize = (2.0 * WORLD_HALF / CELL) as usize;
/// Dry land smaller than this is an islet, m2.
const ISLET: f32 = 60_000.0;
/// Of eight points this far around a place at least five must be dry, m.
const SHORE: f32 = 9.0;
/// A wall one walks or drives through. Painted versions of a part carry a suffix after a dot: `kit/brick/wall_door.b`.
pub fn is_door(mesh: &str) -> bool { let n = mesh.split('.').next().unwrap_or(mesh); ["wall_door", "wall_wide", "shutter_front", "water_door", "shell_door", "shell_wide", "door_glazed"].iter().any(|d| n.ends_with(d)) }
/// From one cell to the next a car gets up or down this far: a plateau behind cliffs is an islet too.
const CLIFF: f32 = 4.0;
/// Does this place belong to a beach: shallow, and reached on foot through the water?
fn sandy(p: Vec3) -> bool { SANDS.iter().any(|b| b.distance(vec2(p.x, p.z)) < SAND_REACH) }
impl Ground {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Ground {
        let w = &sim.world; let mut g = Ground { doors: vec![], docks: vec![], wide: vec![false; N * N] };
        let mid = |i: usize| (i as f32 + 0.5) * CELL - WORLD_HALF; let dry: Vec<bool> = (0..N * N).map(|k| sim.water_level(mid(k % N), mid(k / N)).is_none()).collect(); let high: Vec<f32> = (0..N * N).map(|k| sim.phys.ground(mid(k % N), mid(k / N))).collect(); let mut seen = vec![false; N * N];
        for k in 0..N * N { if !dry[k] || seen[k] { continue } let mut q = vec![k]; seen[k] = true; let mut i = 0; while i < q.len() { let c = q[i]; i += 1; let (x, z) = (c % N, c / N); for (ok, d) in [(x > 0, c.wrapping_sub(1)), (x + 1 < N, c + 1), (z > 0, c.wrapping_sub(N)), (z + 1 < N, c + N)] { if ok && dry[d] && !seen[d] && (high[c] - high[d]).abs() < CLIFF { seen[d] = true; q.push(d) } } } if q.len() as f32 * CELL * CELL >= ISLET { for c in q { g.wide[c] = true } } }
        for o in &w.objects { let n = &reg.asset(o.mesh).name; if is_door(n) { g.doors.push(o.pos) } else if n == "clutter/dock" { g.docks.push((o.pos, dir_to_yaw_pitch(o.rot * Vec3::NEG_Z).0)) } } g
    }
    /// Why this place breaks the rule, or fine.
    pub fn check(&self, sim: &Sim, s: &Spot) -> Result<(), &'static str> {
        let sp = spec(s.kind); let half = sp.size * 0.5; let (f, r) = (yaw_dir(s.yaw), yaw_right(s.yaw)); let p = |x: f32, z: f32| s.pos + r * x - f * z; if s.pos.x.abs().max(s.pos.z.abs()) > WORLD_HALF - 20.0 { return Err("edge of the world") }
        let boat = sp.wheels.is_empty(); let grid = |hx: f32, hz: f32| (0..15).map(move |i| ((i % 3) as f32 - 1.0, (i / 3) as f32 * 0.5 - 1.0)).map(move |(a, b)| (a * hx, b * hz));
        let base = if boat {
            let Some(l) = sim.water_level(s.pos.x, s.pos.z) else { return Err("no water") };
            for (x, z) in grid(half.x, half.z) { let q = p(x, z); if l - sim.phys.ground(q.x, q.z) < if sandy(s.pos) { SHALLOW } else { DEPTH } { return Err("too shallow") } } l + 0.1
        } else {
            let (mut lo, mut hi) = (f32::MAX, f32::MIN); for (x, z) in grid(half.x, half.z) { let q = p(x, z); if sim.water_level(q.x, q.z).is_some() { return Err("wet") } let h = sim.phys.ground(q.x, q.z); lo = lo.min(h); hi = hi.max(h) }
            // 12 degrees, or a bump the springs cannot level out
            let a = p(0.0, -half.z); let b = p(0.0, half.z); let c = p(-half.x, 0.0); let d = p(half.x, 0.0); let g = |q: Vec3| sim.phys.ground(q.x, q.z); let slope = (((g(a) - g(b)) / (2.0 * half.z)).powi(2) + ((g(c) - g(d)) / (2.0 * half.x)).powi(2)).sqrt();
            if slope > 0.21 || hi - lo > 1.1 { return Err("too steep") } hi + 0.12
        };
        if !boat { let c = ((vec2(s.pos.x, s.pos.z) + WORLD_HALF) / CELL).floor().clamp(Vec2::ZERO, Vec2::splat(N as f32 - 1.0)); if !self.wide[c.y as usize * N + c.x as usize] { return Err("islet") }
            // a dry strip between two arms of water is no place to drive from, however large the land behind it
            let dry = (0..8).filter(|i| { let q = s.pos + yaw_dir(*i as f32 * std::f32::consts::FRAC_PI_4) * SHORE; sim.water_level(q.x, q.z).is_none() }).count(); if dry < 5 { return Err("water all around") } }
        for d in &self.doors { if (d.y - s.pos.y).abs() > 3.0 { continue } let q = *d - s.pos; let (x, z) = (q.dot(r).abs() - half.x, q.dot(f).abs() - half.z); if vec2(x.max(0.0), z.max(0.0)).length() < DOOR { return Err("door") } }
        for l in &sim.world.loot { let q = l.pos - s.pos; if q.y.abs() < 3.0 && q.dot(r).abs() < half.x + 0.9 && q.dot(f).abs() < half.z + 0.9 { return Err("loot") } }
        // solid things: slices of the box, 0.9 m larger, up to its height
        let mut near = vec![]; let m = s.pos; let reach = Vec3::splat(half.z + 10.0); sim.phys.gather(m - reach, m + reach, &mut near); near.retain(|n| n.owner != Owner::Terrain);
        let hits = |a: Vec3, b: Vec3, rad: f32| near.iter().any(|n| capsule_shape(&n.shape, a, b, rad).is_some());
        let margin = if boat { 0.12 } else { 0.9 }; let rad = 0.35; let mut y = base + rad; while y < base + sp.size.y { let n = (half.x * 2.0 / 0.6).ceil(); for k in 0..=n as i32 { let x = (k as f32 / n * 2.0 - 1.0) * (half.x + margin - rad); let up = Vec3::Y * (y - s.pos.y); if hits(p(x, -(half.z + margin - rad)) + up, p(x, half.z + margin - rad) + up, rad) { return Err("no room") } } y += 0.6 }
        // somebody gets in on the driver's side (or from the dock)
        if !boat { let q = p(-(half.x + 0.7), sp.seats[0].hip.z); let g = sim.phys.ground(q.x, q.z); if (g - s.pos.y).abs() > 0.9 || hits(vec3(q.x, g + 0.5, q.z), vec3(q.x, g + 1.5, q.z), 0.4) { return Err("no way in") } }
        if boat && self.footing(sim, s).is_none() { return Err("no way in") }
        // and drives off
        let way = |s1: f32| (1..=9).all(|k| { let z = s1 * (half.z + k as f32); let q = p(0.0, z); let g = sim.phys.ground(q.x, q.z); let ok = if boat { base - 0.1 - g > DEPTH * 0.7 } else { sim.water_level(q.x, q.z).is_none() && (g - s.pos.y).abs() < 0.45 * (half.z + k as f32) }; let y = if boat { base + 0.5 } else { g + 0.95 }; let e = r * (half.x - 0.3); ok && !hits(vec3(q.x, y, q.z) - e, vec3(q.x, y, q.z) + e, 0.5) });
        if !way(-1.0) && !(way(1.0) && !boat) { return Err("shut in") }
        // a road under it must stay open on one side
        if !boat && road(sim, s.pos) { let open = |d: f32| { let mut w = 0.0; let mut x = half.x + 0.25; while x < half.x + LANE + 1.0 && road(sim, p(d * x, 0.0)) { w += 0.25; x += 0.25 } w }; if open(1.0) < LANE && open(-1.0) < LANE { return Err("blocks the road") } }
        Ok(())
    }
    /// Where a person can stand beside a boat and step in: room for a whole body, not only a surface, and clear of the boat itself (off a beach the bottom goes on under her). At most 3.3 m from its middle, 2 m above the water.
    pub fn footing(&self, sim: &Sim, s: &Spot) -> Option<Vec3> {
        let m = s.pos; let deep = if sandy(m) { WADE } else { 0.3 }; let reach = Vec3::splat(6.0); let mut near = vec![]; sim.phys.gather(m - reach, m + reach, &mut near); near.retain(|n| n.owner != Owner::Terrain);
        let half = spec(s.kind).size * 0.5 + 0.36; let (f, r) = (yaw_dir(s.yaw), yaw_right(s.yaw));
        for k in 4..=11 { for i in 0..32 { let d = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 32.0) * k as f32 * 0.3; let q = m + vec3(d.x, 2.2, d.y); if (q - m).dot(r).abs() < half.x && (q - m).dot(f).abs() < half.z { continue }
            let Some(h) = sim.phys.raycast(q, Vec3::NEG_Y, 2.2 + deep.max(0.2), |_| false) else { continue }; if h.nrm.y < 0.7 || h.pos.y > m.y + 2.0 || sim.water_level(q.x, q.z).is_some_and(|l| h.pos.y < l - deep) { continue }
            let (a, b) = (h.pos + Vec3::Y * 0.5, h.pos + Vec3::Y * 1.45); if near.iter().all(|n| capsule_shape(&n.shape, a, b, 0.35).is_none()) { return Some(h.pos) } } }
        None
    }
}
fn at(sim: &Sim, p: Vec3) -> Option<usize> { let t = &sim.world.terrain; let q = ((vec2(p.x, p.z) - t.hf.origin) / t.hf.spacing).round(); let m = t.hf.n as f32 - 1.0; (q.x >= 0.0 && q.y >= 0.0 && q.x <= m && q.y <= m).then(|| q.y as usize * t.hf.n + q.x as usize) }
/// share of driven surface, 0..1: asphalt and gravel, and the beaten earth of lanes and yards
fn paved(sim: &Sim, p: Vec3) -> f32 { let t = &sim.world.terrain; at(sim, p).and_then(|i| Some((t.splat_a.get(i)?, t.splat_b.get(i)?))).map_or(0.0, |(a, b)| ((a[2] as f32 + b[2] as f32) / 255.0).min(1.0)) }
fn road(sim: &Sim, p: Vec3) -> bool { paved(sim, p) > 0.5 }
/// Direction along the edge of the nearest road: across the sum of the surface's slope. None far from any road.
fn along(sim: &Sim, p: Vec3) -> Option<f32> {
    let (mut a, mut b, mut c) = (0.0f32, 0.0f32, 0.0f32); for j in -4..=4 { for i in -4..=4 { let q = p + vec3(i as f32 * 1.5, 0.0, j as f32 * 1.5); let gx = paved(sim, q + Vec3::X) - paved(sim, q - Vec3::X); let gz = paved(sim, q + Vec3::Z) - paved(sim, q - Vec3::Z); a += gx * gx; b += gz * gz; c += gx * gz } }
    (a + b > 0.6).then(|| { let n = 0.5 * (2.0 * c).atan2(a - b); let d = vec3(-n.sin(), 0.0, n.cos()); dir_to_yaw_pitch(d).0 }) }

/// A skiff alongside a dock segment: the first of its four sides, bow either way, that is `ok`.
fn beside(sim: &Sim, (p, yaw): &(Vec3, f32), ok: impl Fn(&Spot) -> bool) -> Option<Spot> {
    let off = 2.5 + spec(VehicleKind::Skiff).size.x * 0.5 + 0.35;
    (0..8).map(|k| { let side = yaw + (k % 4) as f32 * std::f32::consts::FRAC_PI_2; let q = *p + yaw_right(side) * off; Spot { kind: VehicleKind::Skiff, pos: vec3(q.x, sim.water_level(q.x, q.z).unwrap_or(0.0), q.z), yaw: wrap_angle(side + if k > 3 { std::f32::consts::PI } else { 0.0 }) } }).find(|s| ok(s))
}
/// A skiff in the shallows off the beach around `c`, bow towards the deeper water. The shallowest good place of 160 tries, so that one wades and does not swim.
fn off_beach(sim: &Sim, c: Vec2, rng: &mut Rng, ok: impl Fn(&Spot) -> bool) -> Option<Spot> {
    let depth = |q: Vec2| sim.water_level(q.x, q.y).map_or(0.0, |l| l - sim.phys.ground(q.x, q.y)); let mut best: Option<(f32, Spot)> = None;
    for _ in 0..160 { let q = c + Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * SAND_REACH * 0.95 * rng.f().sqrt(); let d = depth(q); if !(SHALLOW..1.6).contains(&d) || best.as_ref().is_some_and(|b| b.0 <= d) { continue }
        let sea = (0..16).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0)).fold(Vec2::ZERO, |a, u| a + u * (depth(q + u * 7.0) - d)); if sea.length_squared() < 1e-4 { continue }
        let s = Spot { kind: VehicleKind::Skiff, pos: vec3(q.x, sim.water_level(q.x, q.y).unwrap_or(0.0), q.y), yaw: wrap_angle(dir_to_yaw_pitch(vec3(sea.x, 0.0, sea.y).normalize()).0 + rng.range(-0.3, 0.3)) }; if ok(&s) { best = Some((d, s)) } }
    best.map(|b| b.1)
}

/// Room for the wings, which the box of the body in [`Ground::check`] does not know.
fn wings(sim: &Sim, s: &Spot) -> bool { let r = yaw_right(s.yaw) * 5.0; let mut near = vec![]; let reach = Vec3::splat(8.0); sim.phys.gather(s.pos - reach, s.pos + reach, &mut near); near.retain(|n| n.owner != Owner::Terrain); [1.2, 2.7].iter().all(|y| [-1.4, 0.4].iter().all(|z| { let m = s.pos + Vec3::Y * *y - yaw_dir(s.yaw) * *z; near.iter().all(|n| capsule_shape(&n.shape, m - r, m + r, 0.6).is_none()) })) }
/// Places for a whole match, trucks first. Fewer than [`COUNT`] when the island has no more good ones.
pub fn plan(seed: u64, sim: &Sim, reg: &MeshRegistry) -> Vec<Spot> { plan_on(seed, sim, reg, &DriveMap::build(sim)) }
/// The same with the map the drivers use, for a caller that has built it already.
pub fn plan_on(seed: u64, sim: &Sim, reg: &MeshRegistry, map: &DriveMap) -> Vec<Spot> {
    let main = map.mainland(); let g = Ground::new(sim, reg); let mut rng = Rng::new(seed ^ 0x7665_6869); let mut out: Vec<Spot> = vec![];
    let free = |out: &[Spot], s: &Spot| out.iter().all(|o| o.pos.distance(s.pos) > if o.kind == s.kind { APART.0 } else { APART.1 });
    // ---- land: candidates around every place, a round for each place in turn so that no town takes all
    for kind in [VehicleKind::Truck, VehicleKind::Buggy] {
        let want = COUNT[kind as usize]; let mut have = 0; let mut order: Vec<usize> = (0..sim.world.pois.len()).filter(|i| kind == VehicleKind::Buggy || sim.world.pois[*i].named).collect(); for i in (1..order.len()).rev() { order.swap(i, rng.below(i + 1)) }
        for _ in 0..3 { for &i in &order { if have >= want { break } let poi = &sim.world.pois[i]; let mut best: Option<(f32, Spot)> = None;
            for _ in 0..220 { let a = rng.range(0.0, std::f32::consts::TAU); let d = if kind == VehicleKind::Truck { rng.range(0.1, 1.0) } else { rng.range(0.55, 1.35) } * poi.radius.max(18.0); let q = vec3(poi.pos.x + a.cos() * d, 0.0, poi.pos.y + a.sin() * d); let pave = paved(sim, q); let line = along(sim, q);
                // trucks hug a road; buggies stand off it
                let fit = match kind { VehicleKind::Truck => match line { Some(_) => 1.0 - 2.2 * (pave - 0.5).abs(), None if pave > 0.5 => 0.2, None => continue }, _ => { if pave > 0.3 { continue } if line.is_some() { 0.9 } else { 0.5 } } };
                let yaw = line.unwrap_or(a) + if rng.chance(0.5) { std::f32::consts::PI } else { 0.0 } + rng.range(-0.05, 0.05) * if kind == VehicleKind::Truck { 1.0 } else { 5.0 };
                let score = fit + rng.range(0.0, 0.35); if best.as_ref().is_some_and(|b| b.0 >= score) { continue }
                let s = Spot { kind, pos: vec3(q.x, sim.phys.ground(q.x, q.z), q.z), yaw: wrap_angle(yaw) }; if free(&out, &s) && map.part_at(s.pos) == main && g.check(sim, &s).is_ok() { best = Some((score, s)) } }
            if let Some((_, s)) = best { out.push(s); have += 1 } } }
    }
    // ---- water: the harbours first, then the beaches, then the other low docks
    let mut docks: Vec<(Vec3, f32)> = g.docks.iter().copied().filter(|(p, _)| sim.water_level(p.x, p.z).is_some_and(|l| (0.3..2.0).contains(&(p.y - l)))).collect(); for i in (1..docks.len()).rev() { docks.swap(i, rng.below(i + 1)) }
    let ok = |out: &[Spot], s: &Spot| free(out, s) && g.check(sim, s).is_ok(); let mut have = 0;
    for (c, r) in HARBOURS { if let Some(s) = docks.iter().filter(|d| c.distance(vec2(d.0.x, d.0.z)) < r).find_map(|d| beside(sim, d, |s| ok(&out, s))) { out.push(s); have += 1 } }
    let mut sands = SANDS; for i in (1..sands.len()).rev() { sands.swap(i, rng.below(i + 1)) } let most = have + AT_SANDS;
    for c in sands { if have >= most { break } if let Some(s) = off_beach(sim, c, &mut rng, |s| ok(&out, s)) { out.push(s); have += 1 } }
    for d in &docks { if have >= COUNT[2] { break } if let Some(s) = beside(sim, d, |s| ok(&out, s)) { out.push(s); have += 1 } }
    // ---- planes, last, so that nothing above moves: both sides of the runway, nose towards it and half along it, so that one rolls out in a curve and away
    let (a, b, off) = RUNWAY; let d = (b - a).normalize(); let side = d.perp(); let mut spots: Vec<(f32, f32)> = (0..10).flat_map(|k| [(k as f32, 1.0), (k as f32, -1.0)]).collect(); for i in (1..spots.len()).rev() { spots.swap(i, rng.below(i + 1)) }
    let mut have = 0; for (k, s) in spots { if have >= PLANES { break } let q = a + d * (18.0 + k * 23.0) + side * s * off; let west = if k < 5.0 { 1.0 } else { -1.0 }; let n = d * west - side * s; let yaw = dir_to_yaw_pitch(vec3(n.x, 0.0, n.y)).0;
        let s = Spot { kind: VehicleKind::Plane, pos: vec3(q.x, sim.phys.ground(q.x, q.y), q.y), yaw: wrap_angle(yaw) }; if out.iter().all(|o| o.pos.distance(s.pos) > if o.kind == s.kind { 40.0 } else { APART.1 }) && g.check(sim, &s).is_ok() && wings(sim, &s) { out.push(s); have += 1 } }
    // Disperse aircraft away from the airfield. Keep the last two clearings
    // and the offshore pad together so the initial fleet can mark its rotorcraft.
    // Surveyed takeoff lanes. Fly them in tests/spawn.rs instead of running
    // hundreds of physics steps for each candidate during match startup.
    let lanes = [(175.,402.,-146f32),(315.,-435.,50.),(-392.,387.,-155.),
                 (-107.,-672.,11.),(-366.,671.,50.),(140.,291.,24.),
                 (378.,-390.,71.),(50.,545.,-147.),(-385.,466.,172.),
                 (-400.,627.,-150.),(69.,154.,-153.)];
    let mut planes = 0;
    for i in 0..lanes.len() {
        let (x,z,deg) = lanes[(i + (seed % lanes.len() as u64) as usize) % lanes.len()];
        let s = Spot { kind:VehicleKind::Plane, pos:vec3(x,sim.phys.ground(x,z),z), yaw:deg.to_radians() };
        if out.iter().any(|o| o.pos.distance(s.pos) < if o.kind == s.kind { 175.0 } else { 18.0 }) { continue }
        if g.check(sim,&s).is_ok() && wings(sim,&s) {
            out.push(s);
            planes += 1;
            if planes == 3 { break }
        }
    }
    let mut extra = 0;
    for _ in 0..8000 {
        if extra == 2 { break }
        let x = rng.range(-780.0,780.0);
        let z = rng.range(-780.0,780.0);
        let s = Spot { kind:VehicleKind::Plane, pos:vec3(x,sim.phys.ground(x,z),z), yaw:rng.range(-3.14,3.14) };
        if out.iter().any(|o| o.pos.distance(s.pos) < if o.kind == s.kind { 195.0 } else { 35.0 }) { continue }
        if g.check(sim,&s).is_ok() && wings(sim,&s) {
            out.push(s); extra+=1;
        }
    }
    if let Some(o) = sim.world.objects.iter().find(|o| reg.asset(o.mesh).name == "rig/helipad") {
        out.push(Spot { kind:VehicleKind::Plane, pos:o.pos+o.rot*vec3(14.0,14.05,-14.0), yaw:0.0 });
    }
    out
}
