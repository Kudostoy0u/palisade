//! Blindman's Maze at the farm: the only crop above 1.3 m (Director, 24 Dec 08:15). Its conditions, one test each: only there, paths wide enough, two exits to be told from inside,
//! and stalks that hide by the very map the bots look through. That bots walk the paths is tested in pal_ai.
use pal_core::{crops::CropMap, *};
use pal_world::{plan::{Crop, CropField, TALL_MAZE}, *};
use glam::*;
use std::sync::OnceLock;

/// Eye of somebody standing, metres above the ground; a path has to be free this far to either side; what counts as a landmark over 2.4 m of stalks.
const EYE: f32 = 1.76;
const FREE: f32 = 0.9;
const LANDMARK: f32 = 5.0;

struct Farm { reg: MeshRegistry, g: Generated, map: CropMap }
fn farm() -> &'static Farm {
    static F: OnceLock<Farm> = OnceLock::new();
    F.get_or_init(|| {
        let mut reg = MeshRegistry::new();
        pal_props::register(&mut reg);
        let g = generate_full(ISLAND_SEED, &reg);
        let map = CropMap::new(&g.world, &reg);
        Farm { reg, g, map }
    })
}
fn hedges() -> Vec<&'static CropField> { farm().g.plan.crops.iter().filter(|f| f.kind == Crop::Maze).collect() }
fn patches() -> impl Iterator<Item = (&'static WorldObject, &'static str)> {
    farm().g.world.objects.iter().map(|o| (o, farm().reg.asset(o.mesh).name.as_str())).filter(|o| o.1.starts_with("nature/crop_maze_"))
}
/// The lanes, each once: every part of the field carries the whole list.
fn lanes() -> Vec<(Vec2, Vec2, f32)> {
    let mut all: Vec<(Vec2, Vec2, f32)> = vec![];
    for l in hedges().iter().flat_map(|f| f.gaps.iter()) { if !all.contains(l) { all.push(*l) } }
    all
}
fn inside(p: Vec2) -> bool { hedges().iter().any(|f| f.depth(p) > 0.0) }
/// Lane ends that lie outside the hedges, with the way out.
fn mouths() -> Vec<(Vec2, Vec2)> {
    lanes().iter().flat_map(|l| [(l.0, l.0 - l.1), (l.1, l.1 - l.0)]).filter(|(p, d)| d.length() > 1.0 && !inside(*p)).map(|(p, d)| (p, d.normalize())).collect()
}
fn clearings() -> Vec<(Vec2, f32)> { lanes().iter().filter(|l| l.2 > 2.5).map(|l| (l.0, l.2)).collect() }

#[test]
fn it_stands_and_stays_where_it_belongs() {
    if !TALL_MAZE { return }
    let (a, s) = (patches().filter(|p| p.1.ends_with("_a")).count(), patches().filter(|p| p.1.ends_with("_s")).count());
    println!("{} parts, {a} patches of 4 m, {s} of 2 m, {} lanes, {} clearings, {} mouths", hedges().len(), lanes().len(), clearings().len(), mouths().len());
    assert!(a > 100 && clearings().len() >= 5 && mouths().len() >= 4);
    for (o, n) in patches() {
        let top = farm().reg.asset(o.mesh).max.y * o.scale;
        assert!((2.35..=2.45).contains(&top), "{n} at {}: {top} m high", o.pos);
        assert!((-433.0..=-317.0).contains(&o.pos.x) && (369.0..=485.0).contains(&o.pos.z), "{n} at {} is not in the maze", o.pos);
    }
}

#[test]
fn every_path_is_wide_enough() {
    if !TALL_MAZE { return }
    let mut narrow = vec![];
    for (a, b, _) in lanes() {
        let n = (a.distance(b) / 0.5).ceil().max(1.0) as i32;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            // distance to the nearest foliage: patch and 5 cm of leaves
            let near = patches().map(|(o, name)| {
                let half = if name.ends_with("_s") { 1.0 } else { 2.0 } * o.scale + 0.05;
                let q = o.rot.inverse() * vec3(p.x - o.pos.x, 0.0, p.y - o.pos.z);
                (vec2(q.x, q.z).abs() - half).max(Vec2::ZERO).length()
            }).fold(f32::MAX, f32::min);
            if near < FREE { narrow.push((p, near)) }
        }
    }
    assert!(narrow.is_empty(), "{} places with less than {} m of path: {:.2?}", narrow.len(), 2.0 * FREE, &narrow[..narrow.len().min(12)]);
}

#[test]
fn two_exits_show_from_every_clearing() {
    if !TALL_MAZE { return }
    let ground = |p: Vec2| farm().g.world.terrain.hf.height(p.x, p.y);
    // a landmark stands within 8 m of a mouth and is higher than the stalks
    let mut marks: Vec<Vec3> = mouths().iter().filter_map(|(m, _)| {
        farm().g.world.objects.iter().filter(|o| o.pos.xz().distance(*m) < 8.0).map(|o| o.pos + Vec3::Y * farm().reg.asset(o.mesh).max.y * o.scale)
            .filter(|t| t.y - ground(t.xz()) > LANDMARK).max_by(|a, b| a.y.total_cmp(&b.y))
    }).collect();
    // two lanes may leave by one mouth
    marks.sort_by(|a, b| a.x.total_cmp(&b.x));
    marks.dedup_by(|a, b| a.distance(*b) < 1.0);
    println!("landmarks at the mouths: {marks:.1?}");
    assert!(marks.len() >= 2, "only {} mouths have a landmark", marks.len());
    let mut seen = vec![0; marks.len()];
    for (c, r) in clearings() {
        // whoever walks about in the clearing: 16 places near its rim
        let spots: Vec<Vec2> = (0..16).map(|i| c + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0) * (r - 0.8)).filter(|p| farm().map.height(*p) == 0.0).collect();
        // half a metre of the mark has to stand clear of the stalks
        let sees = |t: Vec3| spots.iter().any(|p| farm().map.depth(vec3(p.x, ground(*p) + EYE, p.y), t - Vec3::Y * 0.5, ground) == 0.0);
        let which: Vec<usize> = (0..marks.len()).filter(|i| sees(marks[*i])).collect();
        println!("clearing {c}: sees marks {which:?}");
        assert!(!which.is_empty(), "no exit shows from the clearing at {c}");
        for i in which { seen[i] += 1 }
    }
    assert!(seen.iter().filter(|n| **n > 0).count() >= 2, "only one of the exits shows from inside: {seen:?}");
}

#[test]
fn the_stalks_hide_a_standing_man_and_the_path_does_not() {
    if !TALL_MAZE { return }
    let ground = |p: Vec2| farm().g.world.terrain.hf.height(p.x, p.y);
    let up = |p: Vec2, y: f32| vec3(p.x, ground(p) + y, p.y);
    let (mut open, mut shut) = (0, 0);
    for (a, b, half) in lanes() {
        if half > 2.5 || a.distance(b) < 6.0 || !inside(a) || !inside(b) { continue }
        // along the path nothing stands in the way
        let through = farm().map.depth(up(a, 1.62), up(b, 1.7), ground);
        assert!(through < 0.5, "{through} m of stalks on the path from {a} to {b}");
        open += 1;
        // across it, 4 m of hedge hide even his head from somebody standing: more than the 2.5 m a bot looks through
        let side = (b - a).normalize().perp();
        for o in [side, -side] {
            let (p, q) = ((a + b) * 0.5, (a + b) * 0.5 + o * 6.0);
            if (1..=9).any(|i| farm().map.height(p + o * (1.2 + 0.48 * i as f32)) < 2.0) { continue }
            let deep = farm().map.depth(up(p, 1.62), up(q, 1.75), ground);
            assert!(deep > 2.5, "only {deep} m of stalks between {p} and {q}");
            shut += 1;
        }
    }
    println!("{open} paths open along their length, {shut} times hidden across");
    assert!(open >= 10 && shut >= 5, "too little was looked at");
}
