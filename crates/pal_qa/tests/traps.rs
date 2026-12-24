//! MOV-16: every place a player can get into is left again on foot (a step of 0.5 m, a jump of 1.35 m, no climbing, no building).
//!
//! Two stages. A grid of half a metre over the whole island finds suspects: places from which careful steps and jumps between neighbouring
//! columns do not lead to open country. It is stricter than a player, so it names too many. Then the real controller tries to leave each of them.
//! What the pickaxe could open does not count as a way out, and is not marked.
#![cfg(feature = "world")]
use pal_core::*;
use pal_qa::foot::Land;
use pal_qa::*;
use rayon::prelude::*;
use std::collections::{BTreeMap, VecDeque};

/// Width of a column, and columns along one side of the island.
const COL: f32 = 0.5;
const N: i32 = (2.0 * WORLD_HALF / COL) as i32;
/// Storeys looked at in one column.
const LAYERS: usize = 12;
/// What the grid believes a player gets up from one column to the next. The controller jumps 1.35 m; the rest is left to the second stage.
const UP: f32 = 1.0;
/// Smallest place that counts, in columns: 1 square metre.
const SMALLEST: usize = 4;
/// Places tried by the controller: a hasty search first, then a wide one.
const TRIES: [usize; 2] = [3000, 60_000];

/// Every place to stand, sorted by column; `first[c]..first[c + 1]` are the places of column `c`, highest first.
struct Grid { first: Vec<u32>, y: Vec<f32> }

impl Grid {
    fn new(land: &Land) -> Self {
        let rows: Vec<Vec<Vec<f32>>> = (0..N).into_par_iter().map(|z| (0..N).map(|x| storeys(land, x, z)).collect()).collect();
        let (mut first, mut y) = (vec![0], vec![]);
        for column in rows.into_iter().flatten() {
            y.extend(column);
            first.push(y.len() as u32);
        }
        Grid { first, y }
    }
    fn places(&self, x: i32, z: i32) -> std::ops::Range<usize> {
        if !(0..N).contains(&x) || !(0..N).contains(&z) { return 0..0 }
        let c = (z * N + x) as usize;
        self.first[c] as usize..self.first[c + 1] as usize
    }
    /// Column of a place.
    fn column(&self, k: usize) -> (i32, i32) {
        let c = self.first.partition_point(|f| *f as usize <= k) as i32 - 1;
        (c % N, c / N)
    }
    fn at(&self, k: usize) -> Vec3 {
        let (x, z) = self.column(k);
        vec3(middle(x), self.y[k], middle(z))
    }
    /// Places of the eight columns around `k` for which `ok(from, to)` holds.
    fn around(&self, k: usize, ok: impl Fn(f32, f32) -> bool) -> Vec<usize> {
        let (x, z) = self.column(k);
        (0..9).filter(|d| *d != 4).flat_map(|d| self.places(x + d % 3 - 1, z + d / 3 - 1)).filter(|j| ok(self.y[k], self.y[*j])).collect()
    }
    /// Everything connected to `from` by steps for which `ok` holds, marked with `mark`.
    fn flood(&self, from: usize, mark: u32, marks: &mut [u32], ok: impl Fn(f32, f32) -> bool) -> Vec<usize> {
        marks[from] = mark;
        let (mut todo, mut out) = (VecDeque::from([from]), vec![from]);
        while let Some(k) = todo.pop_front() {
            for j in self.around(k, &ok) {
                if marks[j] == 0 {
                    marks[j] = mark;
                    out.push(j);
                    todo.push_back(j);
                }
            }
        }
        out
    }
}

fn middle(c: i32) -> f32 { (c as f32 + 0.5) * COL - WORLD_HALF }

/// Heights at which a player can stand or swim in this column.
fn storeys(land: &Land, x: i32, z: i32) -> Vec<f32> {
    let (x, z) = (middle(x), middle(z));
    let (ground, float) = (land.phys.ground(x, z), land.water_level(x, z) - pal_move::SWIM_DEPTH);
    let (mut top, mut out) = (400.0f32, vec![]);
    for _ in 0..LAYERS {
        let Some(h) = land.phys.raycast(vec3(x, top, z), Vec3::NEG_Y, top - ground + 1.0, |_| false) else { break };
        if h.pos.y < float { break }
        if h.nrm.y > 0.7 && land.free(h.pos + Vec3::Y * 0.02) { out.push(h.pos.y) }
        top = h.pos.y - 0.3;
        if top < ground { break }
    }
    if ground < float && land.free(vec3(x, float, z)) { out.push(float) }
    out
}

/// One suspect after the controller had its try.
struct Suspect { at: Vec3, area: f32, places: usize, left: bool }

/// Both stages on one island.
fn search(land: &Land) -> Vec<Suspect> {
    let t = std::time::Instant::now();
    let g = Grid::new(land);
    println!("  {} places to stand or swim in, {:.0} s", g.y.len(), t.elapsed().as_secs_f32());

    // open country: the largest piece in which one can walk to and fro, and everything that leads to it
    let both = |a: f32, b: f32| (a - b).abs() <= UP;
    let mut piece = vec![0u32; g.y.len()];
    let mut largest = vec![];
    let mut n = 0;
    for k in 0..g.y.len() {
        if piece[k] != 0 { continue }
        n += 1;
        let all = g.flood(k, n, &mut piece, both);
        if all.len() > largest.len() { largest = all }
    }
    let mut open = vec![0u32; g.y.len()];
    g.flood(largest[0], 1, &mut open, |to, from| to - from <= UP); // backwards: from the goal to where one can come from
    drop(largest);

    // suspects: what is left over, piece by piece
    let mut done = vec![0u32; g.y.len()];
    let mut suspects = vec![];
    for k in 0..g.y.len() {
        if open[k] != 0 || done[k] != 0 { continue }
        let all = g.flood(k, 1, &mut done, both);
        if all.len() < SMALLEST { continue }
        // can he get in: from above, or from a neighbouring place that is higher?
        let sky = |k: &usize| land.phys.raycast(g.at(*k) + Vec3::Y * 1.0, Vec3::Y, 300.0, |_| false).is_none();
        let from_beside = |k: &usize| g.around(*k, |a, b| b > a + UP).iter().any(|j| {
            // the way down must be open: no roof or wall between the higher place and the air above the lower one
            let (low, high) = (g.at(*k), g.at(*j));
            let above = vec3(low.x, high.y + 1.0, low.z);
            piece[*j] != piece[*k] && land.phys.line_clear(low + Vec3::Y, above, |_| false) && land.phys.line_clear(above, high + Vec3::Y, |_| false)
        });
        if all.iter().any(|k| sky(k) || from_beside(k)) { suspects.push(all) }
    }
    println!("  {} suspects of 1 square metre or more, {:.0} s", suspects.len(), t.elapsed().as_secs_f32());

    // the controller has the last word: he is out when he stands on a place that leads to open country
    let out = |q: Vec3| {
        let (x, z) = (((q.x + WORLD_HALF) / COL).floor() as i32, ((q.z + WORLD_HALF) / COL).floor() as i32);
        g.places(x, z).any(|k| open[k] != 0 && (g.y[k] - q.y).abs() < 0.4)
    };
    let found = seeds(0..suspects.len() as u64, |i| {
        let all = &suspects[i as usize];
        let centre = all.iter().map(|k| g.at(*k)).sum::<Vec3>() / all.len() as f32;
        let start = all.iter().map(|k| g.at(*k)).min_by(|a, b| a.distance(centre).total_cmp(&b.distance(centre))).unwrap_or(centre) + Vec3::Y * 0.02;
        let near = |q: Vec3| q.distance(start) < 60.0;
        let mut r = (0, false);
        for cap in TRIES {
            r = land.explore(&[start], cap, near, |q| q.distance(start), out);
            if r.1 || r.0 <= cap { break }
        }
        Suspect { at: start, area: all.len() as f32 * COL * COL, places: r.0, left: r.1 }
    });
    println!("  controller finished, {:.0} s", t.elapsed().as_secs_f32());
    found
}

#[test] #[ignore]
fn every_place_has_a_way_out() {
    let mut c = Checks::new();
    let (w, reg) = real_world();
    let mut land = Land::new(w, reg);
    let found = search(&land);

    let name = |q: Vec3| w.pois.iter().min_by_key(|p| p.pos.distance(vec2(q.x, q.z)) as u32).map_or("?", |p| p.name.as_str());
    let mut by: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let (mut trapped, mut undecided) = (0, 0);
    for Suspect { at: q, area, places, .. } in found.iter().filter(|s| !s.left) {
        let ran_out = *places > TRIES[1];
        if ran_out { undecided += 1 } else { trapped += 1 }
        let under = land.phys.raycast(*q + Vec3::Y * 0.3, Vec3::NEG_Y, 1.0, |_| false).and_then(|h| if let phys::Owner::Object(o) = h.owner { Some(reg.asset(w.objects[o as usize].mesh).name.as_str()) } else { None }).unwrap_or("ground");
        by.entry(name(*q)).or_default().push(format!("{} {q:.1}, {area:.0} m2, on {under}, {:.1} m above ground", if ran_out { "not decided" } else { "TRAP" }, q.y - land.phys.ground(q.x, q.z)));
    }
    for (place, list) in &by {
        println!("  {place}: {}", list.len());
        for l in list { println!("    {l}") }
    }
    c.ok("MOV-16", &format!("{} suspects, places he cannot leave on foot", found.len()), trapped == 0, trapped);
    c.ok("MOV-16", "every search came to an end", undecided == 0, undecided);

    // control: a pen of four walls, 3 m high and open above, set up on open ground, must be found
    let site = (0..200).map(|k| math::yaw_dir(k as f32 * 2.4) * (k as f32 * 4.0)).map(|q| q.with_y(land.phys.ground(q.x, q.z))).find(|q| {
        q.y > 1.0 && (0..16).all(|k| { let p = *q + math::yaw_dir(k as f32 * 0.4) * 3.0; (land.phys.ground(p.x, p.z) - q.y).abs() < 0.3 && land.free(p.with_y(land.phys.ground(p.x, p.z) + 0.05)) })
    });
    let site = site.expect("no level spot for the control");
    for (x, z, hx, hz) in [(2.0, 0.0, 0.1, 2.1), (-2.0, 0.0, 0.1, 2.1), (0.0, 2.0, 2.1, 0.1), (0.0, -2.0, 2.1, 0.1)] {
        land.phys.add_all(&[Shape::Box { c: vec3(x, 1.0, z), h: vec3(hx, 2.0, hz), rot: Quat::IDENTITY }], site, Quat::IDENTITY, 1.0, phys::Owner::Object(u32::MAX));
    }
    let seen = search(&land).iter().any(|s| !s.left && s.at.distance(site) < 2.0);
    c.ok("MOV-16", &format!("control: a pen without a door at {site:.0} is found"), seen, seen);
    c.done()
}

/// Diagnosis: how far the controller gets from PAL_QA_AT="x,y,z;x,y,z", and what stops him there.
#[test] #[ignore]
fn from_here() {
    let (w, reg) = real_world();
    let land = Land::new(w, reg);
    for at in std::env::var("PAL_QA_AT").unwrap_or_default().split(';') {
        let v: Vec<f32> = at.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        let [x, y, z] = v[..] else { println!("PAL_QA_AT needs x,y,z;x,y,z"); return };
        let start = vec3(x, y, z);
        let (mut lo, mut hi, mut far) = (start, start, start);
        let (n, _) = land.explore(&[start], 20_000, |q| q.distance(start) < 60.0, |q| q.distance(start), |q| {
            lo = lo.min(q);
            hi = hi.max(q);
            if q.distance(start) > far.distance(start) { far = q }
            false
        });
        println!("from {start:.1}: {n} places, between {lo:.1} and {hi:.1}, furthest {far:.1}; free {}, water {:.1}, ground {:.1}", land.free(start), land.water_level(x, z), land.phys.ground(x, z));
        for k in 0..8 {
            let d = math::yaw_dir(k as f32 * std::f32::consts::FRAC_PI_4);
            let what = |h: f32| land.phys.raycast(start + Vec3::Y * h, d, 30.0, |_| false).map_or("nothing".into(), |h| {
                let n = if let phys::Owner::Object(o) = h.owner { reg.asset(w.objects[o as usize].mesh).name.as_str() } else { "ground" };
                format!("{n} at {:.1} m", h.t)
            });
            println!("    yaw {:3.0}: knee {}, chest {}", k as f32 * 45.0, what(0.4), what(1.2));
        }
    }
}

/// Water where nobody sees any: a lake is a box in the rules (`Sim`), and ground inside that box below its level counts as water, whether or not it is
/// part of the lake.
#[test] #[ignore]
fn no_water_outside_the_lakes() {
    let mut c = Checks::new();
    let (w, reg) = real_world();
    let land = Land::new(w, reg);
    let mut stray = 0;
    for b in &w.water {
        let (nx, nz) = ((b.half.x * 2.0) as usize, (b.half.y * 2.0) as usize);
        let at = |k: usize| vec2(b.center.x - b.half.x + (k % nx) as f32 + 0.5, b.center.y - b.half.y + (k / nx) as f32 + 0.5);
        // deep enough to swim in, in squares of one metre; the lake itself is the largest connected piece
        let deep: Vec<bool> = (0..nx * nz).map(|k| land.phys.ground(at(k).x, at(k).y) < b.level - pal_move::SWIM_DEPTH).collect();
        let mut seen = vec![false; nx * nz];
        let mut pieces = vec![];
        for k in 0..nx * nz {
            if !deep[k] || seen[k] { continue }
            seen[k] = true;
            let (mut todo, mut size) = (vec![k], 0);
            while let Some(j) = todo.pop() {
                size += 1;
                let (x, z) = (j % nx, j / nx);
                for n in [(x > 0).then(|| j - 1), (x + 1 < nx).then(|| j + 1), (z > 0).then(|| j - nx), (z + 1 < nz).then(|| j + nx)].into_iter().flatten() {
                    if deep[n] && !seen[n] {
                        seen[n] = true;
                        todo.push(n);
                    }
                }
            }
            pieces.push((size, k));
        }
        pieces.sort_by(|a, b| b.0.cmp(&a.0));
        let rest: usize = pieces.iter().skip(1).map(|s| s.0).sum();
        stray += rest;
        println!("  lake at {:.0}, half {:.0}, level {:.1}: {} m2 deep; apart from it {rest} m2 in {} pieces", b.center, b.half, b.level, pieces.first().map_or(0, |s| s.0), pieces.len().saturating_sub(1));
        for s in pieces.iter().skip(1).take(6) { println!("    {} m2 at {:.0}, ground {:.1}", s.0, at(s.1), land.phys.ground(at(s.1).x, at(s.1).y)) }
    }
    c.ok("MOV-17", "ground outside a lake that the rules flood, m2", stray == 0, stray);
    c.done()
}

/// Diagnosis: what the real rules do with a player put at PAL_QA_AT="x,y,z;x,y,z".
#[test] #[ignore]
fn put_here() {
    let (w, reg) = real_world();
    for at in std::env::var("PAL_QA_AT").unwrap_or_default().split(';') {
        let v: Vec<f32> = at.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        let [x, y, z] = v[..] else { println!("PAL_QA_AT needs x,y,z;x,y,z"); return };
        let mut g = Rig::on(w.clone(), reg, 1, 1);
        g.put(0, vec3(x, y, z), 0.0);
        g.run(120);
        let m = &g.a().mv;
        println!("  put at {x:.1}, {y:.1}, {z:.1}: after 2 s at {:.1}, swimming {}, water level {:.1}", m.pos, m.swimming, m.water_level);
    }
}
