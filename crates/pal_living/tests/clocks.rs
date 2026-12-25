mod common;
use common::*;
use std::sync::Arc;
use std::f32::consts::TAU;
const TOWER: &str = "clutter/clock_tower"; const STATION: &str = "city/clock"; const WALL: [&str; 2] = ["clutter/wall_clock_round", "clutter/wall_clock_case"];
fn strokes(t: &Set) -> usize { t.count(|e| matches!(e, LivingEvent::BellRung { .. })) }
fn near(a: (f32, f32), b: (f32, f32)) -> bool { (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01 }
/// Two hands of twelve triangles on each of the tower's four sides, two on the station's clock: exactly these leave the models, in every step of detail that has them.
#[test] fn the_painted_hands_are_gone_and_nothing_else() {
    let mut plain = MeshRegistry::new(); pal_props::register(&mut plain);
    for (n, sides, each) in [(TOWER, 4, 24), (STATION, 1, 24), (WALL[0], 1, 4), (WALL[1], 1, 4)] { let (a, b) = (plain.asset(plain.id(n)), reg().asset(reg().id(n))); assert_eq!((a.lods.len(), a.shapes.len()), (b.lods.len(), b.shapes.len())); let gone: Vec<usize> = a.lods.iter().zip(&b.lods).map(|(a, b)| a.tris() - b.tris()).collect(); println!("{n}: {gone:?} triangles less, of {:?}", a.lods.iter().map(|l| l.tris()).collect::<Vec<_>>());
        assert_eq!(gone[0], sides * each); assert!(gone.iter().all(|g| *g == 0 || *g == sides * each), "{gone:?}"); assert!(reg().get(&format!("clock/{n}/long/{}", sides - 1)).is_some() && reg().get(&format!("clock/{n}/long/{sides}")).is_none()) }
}
#[test] fn the_long_hand_goes_round_while_the_squall_waits() {
    let t = set(world(vec![obj(TOWER, Vec3::ZERO, 0.0)]), &[vec3(0.0, 0.0, -20.0)]); let mut s = t.s.storm; s.active = true; let first = STORM_PHASES[0].wait;
    let mut at = |phase: u32, shrinking: bool, timer: f32| { s.phase = phase; s.shrinking = shrinking; s.timer = timer; clocks::hands(&s) };
    assert!(near(at(0, false, first), (0.0, 0.0))); assert!(near(at(0, false, first * 0.75), (TAU / 48.0, TAU * 0.25)), "a quarter past twelve"); assert!(near(at(0, false, 0.0), (TAU / 12.0, TAU)));
    assert!(near(at(0, true, 100.0), (TAU / 12.0, 0.0)) && near(at(0, true, 3.0), (TAU / 12.0, 0.0)), "they stand at one while the wall moves"); assert!(near(at(1, false, STORM_PHASES[1].wait), (TAU / 12.0, 0.0)), "and go on from there");
    let (a, b) = at(STORM_PHASES.len() as u32, false, 0.0); assert!(a.is_finite() && b == 0.0);
}
/// The whole storm: one stroke at the first move, two at the second and so on, each clock from where it hangs, never while the wall stands.
#[test] fn it_strikes_as_often_as_the_wall_has_moved() {
    let mut t = set(world(vec![obj(TOWER, Vec3::ZERO, 0.0), obj(STATION, vec3(60.0, 10.0, 0.0), 0.0), obj(WALL[0], vec3(8.0, 2.0, 0.0), 0.0)]), &[vec3(0.0, 0.0, -20.0), vec3(30.0, 0.0, 0.0)]); t.s.storm.active = true; t.s.storm.dps = 0.0; let mut heard = vec![];
    for k in 0..4 { t.ev.clear(); t.s.storm.timer = 0.1; assert!(!t.s.storm.shrinking); t.wait(12); assert!(t.s.storm.shrinking); assert_eq!(strokes(&t), 2, "the first stroke comes with the wall"); t.wait(1100); heard.push(strokes(&t)); let at: Vec<Vec3> = t.ev.iter().filter_map(|e| match e { GameEvent::Living(LivingEvent::BellRung { pos, .. }) => Some(*pos), _ => None }).collect();
        assert!(at.iter().step_by(2).all(|p| p.distance(vec3(0.0, Y + 12.25, 0.0)) < 0.01) && at.iter().skip(1).step_by(2).all(|p| p.distance(vec3(60.0, Y + 10.0, 0.0)) < 0.01), "{at:?}");
        t.s.storm.timer = 0.05; t.wait(8); assert!(!t.s.storm.shrinking && t.s.storm.phase == k + 1, "{k}"); t.ev.clear(); t.wait(120); assert_eq!(strokes(&t), 0) }
    assert_eq!(heard, [2, 4, 6, 8]);
}
/// Somebody who joins while the wall moves hears no stroke for it. Hands are drawn on every side, close and far, and each side has a mesh of its own, or the picture before would be mixed up.
#[test] fn hands_on_every_side_and_no_stroke_for_a_latecomer() {
    let mut w = world(vec![obj(TOWER, Vec3::ZERO, 0.4)]); w.objects[0].scale = 1.2; let mut t = set(w, &[vec3(0.0, 0.0, -20.0)]); t.s.storm.active = true; t.s.storm.shrinking = true; t.s.storm.timer = 50.0; t.wait(200); assert_eq!(strokes(&t), 0);
    let draw = |t: &Set, eye: Vec3| { let mut v = vec![]; t.l.clocks.draw(&t.s.world, eye, 1.0, |_| true, |d| v.push(d)); v }; let v = draw(&t, vec3(0.0, 0.0, -200.0)); assert_eq!(v.len(), 8); assert!(draw(&t, vec3(0.0, 0.0, -300.0)).is_empty());
    let mut ids: Vec<u32> = v.iter().map(|d| d.mesh.0).collect(); ids.sort(); ids.dedup(); assert_eq!(ids.len(), 8); for d in &v { let r = d.pos - vec3(0.0, Y + 12.25 * 1.2, 0.0); assert!(r.y.abs() < 0.01 && (r.length() / 1.2 - 2.96).abs() < 0.05, "{r}"); assert!((d.rot * Vec3::NEG_Z).dot(r.normalize()) > 0.99, "the hands look outwards") }
}
#[test] fn there_are_clocks_on_the_island() {
    let w = pal_world::generate(1, reg()); let mut w = w; furnish(&mut w, reg(), 1); for n in [TOWER, STATION, WALL[0], WALL[1]] { let id = reg().id(n); println!("{n}: {:?}", w.objects.iter().filter(|o| o.mesh == id).map(|o| (o.pos.round(), (o.rot * Vec3::NEG_Z).round())).take(3).collect::<Vec<_>>()) }
    let s = Sim::new(Arc::new(w), reg(), &SimConfig { seed: 1, bots: 1, ground_start: true }); let n = { let l = Living::new(&s, reg()); let t = std::time::Instant::now(); let mut seen = 0; for _ in 0..1000 { l.clocks.draw(&s.world, s.actors[0].mv.pos, 1.0, |_| true, |_| seen += 1) } println!("{:.1} us a frame", t.elapsed().as_secs_f64() * 1e3); l.clocks.count() }; println!("{n} clocks run"); assert!(n > 100);
}
