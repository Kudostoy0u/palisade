//! A start on foot never puts anybody into the sea, also when a named place stands in it (QA-043).
use pal_core::*;
use pal_sim::*;
use std::sync::Arc;

/// Where the salvage rig Soundings stands.
const RIG: Vec2 = vec2(-880.0, 615.0);

fn island() -> (MeshRegistry, WorldData) {
    let mut r = MeshRegistry::new();
    pal_world::proxy::fill(&mut r);
    let w = pal_world::generate(1, &r);
    (r, w)
}

fn starts(r: &MeshRegistry, w: &Arc<WorldData>, seed: u64) -> Vec<Vec3> {
    let s = Sim::new(w.clone(), r, &SimConfig { seed, bots: 9, ground_start: true });
    s.actors.iter().map(|a| a.mv.pos).collect()
}

#[test]
fn a_start_on_foot_is_on_land() {
    let (r, mut w) = island();
    w.pois.retain(|p| p.pos.distance(RIG) > 60.0);
    let names: Vec<(String, Vec2)> = w.pois.iter().filter(|p| p.named).map(|p| (p.name.clone(), p.pos)).collect();
    w.pois.push(Poi { name: "Soundings".into(), pos: RIG, radius: 26.0, named: true });
    let w = Arc::new(w);
    let mut used = vec![0; names.len()];
    for seed in 0..200 {
        let at = starts(&r, &w, seed);
        for p in &at {
            assert!(w.terrain.hf.height(p.x, p.z) > 0.3, "seed {seed}: somebody starts in the sea at {p:.1}");
            assert!(p.distance(vec3(RIG.x, p.y, RIG.y)) > 100.0, "seed {seed}: a start on the rig at {p:.1}");
        }
        let first = vec2(at[0].x, at[0].z);
        let near = (0..names.len()).min_by(|a, b| first.distance(names[*a].1).total_cmp(&first.distance(names[*b].1)));
        used[near.expect("named places")] += 1;
    }
    let never: Vec<&str> = names.iter().zip(&used).filter(|(_, n)| **n == 0).map(|(n, _)| n.0.as_str()).collect();
    println!("start on land: {} named places, never used in 200 matches: {never:?}", names.len());
    assert!(never.is_empty(), "places on land that nobody starts at any more");
}
