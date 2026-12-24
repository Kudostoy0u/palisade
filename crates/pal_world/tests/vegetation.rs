//! Contract of the natural scatter, checked on the proxy registry (independent of the real meshes).
use pal_core::*;
use pal_world::*;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use veg::{class, Class};

struct World { w: WorldData, plan: plan::Plan, g: terrain::Ground, reg: MeshRegistry }
fn build() -> World {
    let mut reg = MeshRegistry::new(); proxy::fill(&mut reg); let (w, tm, plan) = generate_timed(1, &reg); println!("{:?}", tm.0);
    let g = terrain::build(7, &plan); World { w, plan, g, reg }
}
fn world() -> &'static World { static W: OnceLock<World> = OnceLock::new(); W.get_or_init(build) }
impl World {
    /// Scattered natural objects only: anything authored in the plan is somebody else's responsibility.
    fn wild(&self) -> Vec<(&WorldObject, Class)> {
        let key = |p: Vec2| ((p.x * 20.0).round() as i32, (p.y * 20.0).round() as i32);
        let authored: HashSet<_> = self.plan.props.iter().filter(|p| p.mesh.starts_with("nature/")).map(|p| key(p.p)).collect();
        self.w.objects.iter().filter_map(|o| { let n = &self.reg.asset(o.mesh).name; if !n.starts_with("nature/") || authored.contains(&key(xz(o))) { return None } class(n).map(|c| (o, c)) }).collect()
    }
}
fn xz(o: &WorldObject) -> Vec2 { vec2(o.pos.x, o.pos.z) }

#[test]
fn counts_are_in_budget() {
    let v = world().wild(); let n = |f: &dyn Fn(Class) -> bool| v.iter().filter(|o| f(o.1)).count();
    let (t, b, p, r) = (n(&|c| c == Class::Tree), n(&|c| c == Class::Bush), n(&|c| c == Class::Plant), n(&|c| matches!(c, Class::Rock | Class::Cliff | Class::Wood)));
    println!("trees {t} bushes {b} plants {p} rocks+cliffs+wood {r} total {}", v.len());
    assert!((22_000..=34_000).contains(&v.len())); assert!((7_000..=10_000).contains(&t), "{t} trees"); assert!((4_500..=7_000).contains(&b), "{b} bushes");
    assert!((7_000..=12_000).contains(&p), "{p} plants"); assert!((2_000..=4_600).contains(&r), "{r} rocks");
}

#[test]
fn deterministic_whatever_the_thread_count() {
    let a = world(); let b = rayon::ThreadPoolBuilder::new().num_threads(3).build().unwrap().install(build); assert_eq!(a.w.objects.len(), b.w.objects.len());
    for (x, y) in a.w.objects.iter().zip(&b.w.objects) { assert!(x.mesh == y.mesh && x.pos == y.pos && x.rot == y.rot && x.scale == y.scale && x.tint == y.tint) }
}

#[test]
fn nothing_solid_on_roads() {
    let w = world(); let bad: Vec<_> = w.wild().into_iter().filter(|o| o.0.solid && w.g.road[terrain::Ground::idx(xz(o.0))] > 40).map(|o| (w.reg.asset(o.0.mesh).name.clone(), xz(o.0))).collect();
    assert!(bad.is_empty(), "{} on roads: {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

#[test]
fn trees_stand_on_dry_ground_clear_of_buildings() {
    let w = world(); let hf = &w.w.terrain.hf;
    for (o, c) in w.wild() { let p = xz(o); let h = hf.height(p.x, p.y); match c {
        Class::Tree => { let d = o.pos.y - h; assert!((-1.2..=0.05).contains(&d), "tree base {d} at {p}"); assert!(w.g.water_at(p).is_none() && h > 0.0, "tree in water at {p}"); assert!((o.rot * Vec3::Y).y > 0.995, "tree leans too far at {p}");
            for b in &w.plan.blds { let (lo, hi) = b.rect(); assert!((p.clamp(lo, hi) - p).length() > 1.0, "tree at a building, {p}") } }
        Class::Bush => assert!(w.g.water_at(p).is_none(), "bush in water at {p}"),
        Class::Plant => assert!(w.g.water_at(p).is_none_or(|l| l - h <= 0.45), "plant under water at {p}"),
        _ => {} } }
}

#[test]
fn trunks_keep_their_distance() {
    let mut m: HashMap<(i32, i32), Vec<Vec2>> = HashMap::new();
    for (o, _) in world().wild().iter().filter(|o| o.1 == Class::Tree) { let p = xz(o); let (i, j) = ((p.x / 4.0).floor() as i32, (p.y / 4.0).floor() as i32);
        for a in -1..=1 { for b in -1..=1 { for q in m.get(&(i + a, j + b)).into_iter().flatten() { assert!(q.distance(p) >= 1.6, "trunks {p} and {q}") } } } m.entry((i, j)).or_default().push(p) }
}

/// No rock, log or cliff shows its underside: terrain covers the base plane (for cliffs: most of the skirt below it) at the centre and towards every side of the footprint.
#[test]
fn rocks_do_not_float() {
    let w = world(); let hf = &w.w.terrain.hf; let l2 = |a: f32, b: f32, t: f32| a + (b - a) * (t * 0.5 + 0.5);
    for (o, c) in w.wild() { if !matches!(c, Class::Rock | Class::Wood | Class::Cliff) { continue } let a = w.reg.asset(o.mesh);
        for (x, z) in [(0.0, 0.0), (0.7, 0.0), (-0.7, 0.0), (0.0, 0.7), (0.0, -0.7)] { let q = o.pos + o.rot * (vec3(l2(a.min.x, a.max.x, x), 0.0, l2(a.min.z, a.max.z, z)) * o.scale); let gap = q.y - hf.height(q.x, q.z) + a.min.y * o.scale * if c == Class::Cliff { 0.8 } else { 0.0 }; assert!(gap < 0.12, "{} floats by {gap:.2} at {}", a.name, o.pos) } }
}

/// Battle-royale balance: a healthy share of dry land has no tree within 9 m, yet some cover within 26 m almost everywhere.
#[test]
fn open_ground_with_cover() {
    let w = world(); let hf = &w.w.terrain.hf; const N: i32 = 256; let mut near = [vec![false; 65536], vec![false; 65536]]; let at = |i: i32, j: i32| vec2(i as f32, j as f32) * 8.0 - 1020.0;
    let mut mark = |g: usize, p: Vec2, r: f32| { let q = |v: f32| (((v + 1024.0) / 8.0) as i32).clamp(0, N - 1); for j in q(p.y - r)..=q(p.y + r) { for i in q(p.x - r)..=q(p.x + r) { if at(i, j).distance(p) < r { near[g][(j * N + i) as usize] = true } } } };
    for (o, c) in w.wild() { if c == Class::Tree { mark(0, xz(o), 9.0) } if c != Class::Plant { mark(1, xz(o), 26.0) } }
    let land: Vec<usize> = (0..65536).filter(|k| { let c = at(*k as i32 % N, *k as i32 / N); hf.height(c.x, c.y) > 3.0 && w.g.water_at(c).is_none() && w.g.road[terrain::Ground::idx(c)] < 40 }).collect();
    let share = |f: &dyn Fn(usize) -> bool| land.iter().filter(|k| f(**k)).count() as f32 / land.len() as f32; let (open, bare) = (share(&|k| !near[0][k]), share(&|k| !near[0][k] && !near[1][k]));
    println!("open {:.0} %, open without cover {:.1} %", open * 100.0, bare * 100.0); assert!((0.35..0.75).contains(&open) && bare < 0.12, "open {open} bare {bare}");
}

/// No wild tree or bush stands in or at the edge of a ploughed or planted field: from the air it would look like a mistake.
#[test]
fn fields_are_free_of_trees() {
    let w = world(); assert!(w.plan.paves.iter().any(|p| p.cover == plan::Cover::Field) || !w.plan.crops.is_empty(), "no field to check");
    let bad: Vec<_> = w.wild().into_iter().filter(|(o, c)| matches!(c, Class::Tree | Class::Bush) && w.plan.no_wild(xz(o), 3.0)).map(|(o, _)| (w.reg.asset(o.mesh).name.clone(), xz(o))).collect();
    assert!(bad.is_empty(), "{} in fields: {:?}", bad.len(), &bad[..bad.len().min(5)]);
}
/// Woods are groves of one kind: the nearest neighbour of a tree is nearly always its own kind.
#[test]
fn groves_are_one_kind() {
    let g = world(); let kind = |n: &str| -> Option<&'static str> { let n = n.strip_prefix("nature/")?; Some(match n { "maple_a" => "green maple", "maple_c" | "maple_old" => "crimson", _ if n.starts_with("maple") => "gold", _ if n.starts_with("pine_c") => "upland", _ if n.starts_with("pine_snow") => "snow", _ if n.starts_with("pine") => "pine", _ if n.starts_with("oak") => "oak", _ if n.starts_with("birch") => "birch", _ if n.starts_with("poplar") => "poplar", _ => return None }) };
    let t: Vec<(Vec2, &str)> = g.w.objects.iter().filter_map(|o| kind(&g.reg.asset(o.mesh).name).map(|k| (vec2(o.pos.x, o.pos.z), k))).collect(); let mut tally: std::collections::BTreeMap<&str, usize> = Default::default(); for q in &t { *tally.entry(q.1).or_default() += 1 }
    let near: Vec<(f32, bool)> = t.iter().enumerate().filter_map(|(i, a)| t.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, b)| (a.0.distance(b.0), a.1 == b.1)).min_by(|x, y| x.0.total_cmp(&y.0))).collect();
    let mut d: Vec<f32> = near.iter().map(|x| x.0).collect(); d.sort_by(f32::total_cmp); let close: Vec<&(f32, bool)> = near.iter().filter(|x| x.0 < 8.0).collect(); let same = close.iter().filter(|x| x.1).count() as f32 / close.len() as f32;
    println!("groves: {tally:?}; nearest neighbour median {:.1} m; {:.1} % of {} close neighbours are the same kind", d[d.len() / 2], same * 100.0, close.len()); assert!(same > 0.88 && d[d.len() / 2] < 8.0);
}
