//! The shapes that can be hit follow the drawn body (`pal_core::carried`, ANI-101).
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;

/// Shots at the middle of the head count as head hits from four sides; 10 cm past the drawn outline (0.15 m with hair) they do not.
#[test] fn shots_at_a_crouching_head_hit_what_is_drawn() {
    for (name, speed, ads, pitch) in [("still", 0.0, 0.0, 0.0), ("still, aiming", 0.0, 1.0, 0.0), ("creeping", 2.0, 0.0, 0.0), ("creeping, aiming down", 2.0, 1.0, -0.8), ("creeping, aiming up", 2.0, 1.0, 0.8)] { for turn in 0..4 { let yaw = turn as f32 * 1.5708;
        let mut s = arena(&[Vec3::ZERO, vec3(30.0, 0.0, 0.0)]); arm(&mut s, 0, ItemKind::Smg); { let a = &mut s.actors[0]; a.mv.yaw = yaw; a.mv.pitch = pitch; a.mv.crouch = true; a.crouch_t = 1.0; a.ads = ads; a.mv.vel = math::yaw_dir(yaw) * speed; }
        let hs = hit_shapes(&s.actors[0]); let head = hs.head; let h = head.y - s.actors[0].mv.pos.y; if turn == 0 { println!("pose {name}: head at {h:.2} m") } assert!((1.05..1.45).contains(&h), "{name}: head at {h}");
        for from in 0..4 { let d = -math::yaw_dir(from as f32 * 1.5708); let side = d.cross(Vec3::Y); let ray = |p: Vec3| hs.ray(p - d * 15.0, d, 30.0); assert!(ray(head).is_some(), "{name}, from {from}: the middle of the head");
            for off in [Vec3::Y * 0.25, side * 0.25, side * -0.25] { assert!(ray(head + off).is_none_or(|r| !r.1), "{name}, turned {turn}, from {from}: 10 cm past the head still counts as the head") } } } }
}
/// Going down and coming up, the head moves smoothly and never below the crouching height or above the standing one.
#[test] fn the_head_follows_the_crouch() {
    let mut s = arena(&[Vec3::ZERO, vec3(30.0, 0.0, 0.0)]); let top = hit_shapes(&s.actors[0]).head.y - s.actors[0].mv.pos.y; let mut last = top; let mut low = top;
    for t in 0..80 { run(&mut s, 1, |_, _, i| i[0].crouch_pressed = t == 5 || t == 40); let a = &s.actors[0]; let y = hit_shapes(a).head.y - a.mv.pos.y; assert!((y - last).abs() < 0.08, "{t}: {last} to {y}"); assert!(y <= top + 1e-3 && y > 1.10); low = low.min(y); last = y } assert!((low - 1.15).abs() < 0.02, "{low}"); assert!((last - top).abs() < 1e-3);
}
/// Nobody shoots over cover with his head behind it: crouched with the weapon raised, the middle of the head is not below the point he shoots from.
#[test] fn a_crouched_shooter_shows_his_head() {
    let mut s = arena(&[Vec3::ZERO]); arm(&mut s, 0, ItemKind::AssaultRifle); let a = &mut s.actors[0]; a.mv.crouch = true; a.crouch_t = 1.0; a.ads = 1.0;
    let (head, gun) = (hit_shapes(a).head.y - a.mv.pos.y, pal_move::shoulder_offset(true).1); assert!(head >= gun, "head at {head}, shots from {gun}");
}
/// Swimming, the head that can be hit is at the surface, where it is drawn, not a body's height above the feet.
#[test] fn a_swimmer_is_hit_at_the_surface() {
    let mut s = arena(&[Vec3::ZERO]); { let a = &mut s.actors[0]; a.mv.swimming = true; a.mv.water_level = a.mv.pos.y + 1.1; } let a = &s.actors[0]; let h = hit_shapes(a).head.y - a.mv.water_level; assert!((0.0..0.3).contains(&h), "{h}");
}
/// Whatever the numbers, no shape leaves the ball round the body in which shots look for it.
#[test] fn shapes_stay_with_the_body() {
    let mut r = math::Rng::new(4); let mut s = arena(&[Vec3::ZERO]); arm(&mut s, 0, ItemKind::Pistol); let kinds = [ActionKind::None, ActionKind::Fire, ActionKind::Throw, ActionKind::Swing, ActionKind::Open, ActionKind::Consume, ActionKind::Reload]; let mut most = 0.0f32;
    for _ in 0..200_000 { let a = &mut s.actors[0]; a.mv.yaw = r.range(-9.0, 9.0); a.mv.pitch = r.range(-1.5, 1.5); a.crouch_t = r.f(); a.ads = r.f(); a.mv.vel = r.on_sphere() * r.range(0.0, 30.0); a.mv.swimming = r.chance(0.2); a.mv.water_level = a.mv.pos.y + r.range(-1.0, 4.0); a.mv.swim.effort = r.f(); a.mv.mode = [MoveMode::Ground, MoveMode::Skydive, MoveMode::Glide][r.below(3)]; a.action.kind = kinds[r.below(7)]; a.action.dur = 1.0; a.action.t = r.f();
        let hs = hit_shapes(a); let mid = a.mv.pos + Vec3::Y * 0.95; for (p, r) in [(hs.head, hs.head_r), (hs.body[0].0, hs.body[0].2), (hs.body[0].1, hs.body[0].2), (hs.body[1].0, hs.body[1].2), (hs.body[1].1, hs.body[1].2)] { let far = p.distance(mid) + r; most = most.max(far); assert!(far < 1.45, "{far} m, {:?} {:?}", a.mv.mode, a.action.kind) } }
    println!("pose: farthest point of a shape {most:.2} m from the middle of the body");
}
/// The next movement state after `m`; a new one does not compile here until somebody says what its shapes are.
fn next(m: MoveMode) -> Option<MoveMode> { use MoveMode::*; match m { Ground => Some(Transport), Transport => Some(Skydive), Skydive => Some(Glide), Glide => Some(Vehicle), Vehicle => Some(Dead), Dead => None } }
/// Every movement state has shapes in one piece at a sensible height. Where the body is drawn in each of them is held against the same function by the animator's tests.
#[test] fn every_way_to_move_has_its_shapes() {
    let look = |name: &str, low: f32, high: f32, set: &dyn Fn(&mut Actor)| { let mut s = arena(&[Vec3::ZERO]); arm(&mut s, 0, ItemKind::AssaultRifle); set(&mut s.actors[0]); let a = &s.actors[0]; let hs = hit_shapes(a); let h = hs.head.y - a.mv.pos.y;
        println!("pose {name:<18} head {h:.2} m up, {:.2} m level", vec2(hs.head.x - a.mv.pos.x, hs.head.z - a.mv.pos.z).length()); assert!((low..high).contains(&h), "{name}: head at {h}"); assert!(hs.head.distance(hs.body[0].1).min(hs.head.distance(hs.body[0].0)) < 0.60, "{name}: the head is off the body"); };
    let mut m = Some(MoveMode::Ground); while let Some(mode) = m { m = next(mode); match mode {
        MoveMode::Ground => { look("standing", 1.6, 1.75, &|_| {}); look("crouched", 1.08, 1.25, &|a| { a.mv.crouch = true; a.crouch_t = 1.0 }); look("sprinting", 1.5, 1.7, &|a| { a.mv.sprinting = true; a.mv.vel = vec3(0.0, 0.0, -7.8) });
            look("jumping", 1.5, 1.75, &|a| { a.mv.grounded = false; a.mv.vel = vec3(0.0, 6.0, -5.0) }); look("falling", 1.5, 1.75, &|a| { a.mv.grounded = false; a.mv.air_time = 1.0; a.mv.vel = vec3(0.0, -15.0, 0.0) }); look("landing", 1.5, 1.75, &|a| a.land_impact = 12.0);
            look("swimming", 1.15, 1.35, &|a| { a.mv.swimming = true; a.mv.water_level = a.mv.pos.y + 1.1 }); look("swimming fast", 1.1, 1.35, &|a| { a.mv.swimming = true; a.mv.swim.effort = 1.0; a.mv.water_level = a.mv.pos.y + 1.1; a.mv.vel = vec3(0.0, 0.0, -4.5) }) }
        MoveMode::Skydive => { look("diving", 0.3, 1.3, &|a| { a.mv.mode = MoveMode::Skydive; a.mv.vel = vec3(0.0, -45.0, 0.0) }); look("skydive, slow", 1.0, 1.4, &|a| { a.mv.mode = MoveMode::Skydive; a.mv.vel = vec3(0.0, -20.0, 0.0) }) }
        MoveMode::Glide => look("gliding", 1.6, 1.85, &|a| { a.mv.mode = MoveMode::Glide; a.mv.vel = vec3(0.0, -5.0, -14.0) }),
        // on a seat the shapes follow the vehicle: tests/seats.rs, on a turning, tilting one; nobody shoots at people aboard the Courier or at those who are out
        MoveMode::Vehicle => {} MoveMode::Transport | MoveMode::Dead => {} } }
}
/// The same fight played twice gives the same shapes for everybody on every tick.
#[test] fn the_same_fight_gives_the_same_shapes() {
    let play = || { let mut s = arena(&[Vec3::ZERO, vec3(2.0, 0.0, -2.0), vec3(9.0, 0.0, 4.0)]); arm(&mut s, 0, ItemKind::PumpShotgun); arm(&mut s, 1, ItemKind::Smg); let mut all = vec![];
        for t in 0..300 { run(&mut s, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = t % 50 < 5; i[0].crouch_pressed = t % 70 == 0; aim_at(s, 1, 0, &mut i[1]); i[1].fire = t % 90 < 30; i[1].mv = vec2(0.0, 1.0); aim_at(s, 2, 1, &mut i[2]); i[2].fire = true; }); for a in &s.actors { all.push(format!("{:?}", hit_shapes(a))) } } all };
    assert_eq!(play(), play());
}
/// Out of a dive onto his feet the drawn head travels 1.4 m in a quarter of a second, hence 0.40 m.
/// From one state into the next the head eases like the drawn one: no jump within a tick, there within half a second, and somebody in one state for long stands exactly on his pose.
#[test] fn between_two_states_the_shapes_ease() {
    use MoveMode::*; let mut row = String::new();
    for (name, from, to) in [("dive to glide", Skydive, Glide), ("glide to ground", Glide, Ground), ("dive to ground", Skydive, Ground)] { let mut s = arena(&[Vec3::ZERO]); let put = |s: &mut Sim, m: MoveMode| { let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(vec3(0.0, if m == Ground { Y } else { 90.0 }, 0.0), 0.0, m); a.mv.grounded = m == Ground };
        put(&mut s, from); run(&mut s, 80, |_, _, _| {}); let rel = |s: &Sim| hit_shapes(&s.actors[0]).head - s.actors[0].mv.pos; let mut last = rel(&s); put(&mut s, to); let (mut most, mut all) = (0.0f32, vec![]); for _ in 0..90 { run(&mut s, 1, |_, _, _| {}); let h = rel(&s); most = most.max(h.distance(last)); last = h; all.push(h) }
        let end = all[89]; let late = all[40].distance(end); row += &format!("{name}: {most:.2} m in a tick at most, {late:.2} m left after 0.7 s; "); assert!(most < 0.40, "{name}: {most}"); assert!(late < 0.12, "{name}: {late}"); }
    println!("pose {row}");
}
/// On a cargo line he hangs from his right hand: head and chest beside the feet, not above them. Letting go and dying bring the shapes back.
#[test] fn a_rider_is_hit_where_he_hangs() {
    let mut s = arena(&[Vec3::ZERO, vec3(30.0, 0.0, 0.0)]); let head = |s: &Sim| { let a = &s.actors[0]; hit_shapes(a).head - a.mv.pos }; let foot = head(&s); let right = math::yaw_dir(s.actors[0].mv.yaw).cross(Vec3::Y);
    s.actors[0].line = Some((math::yaw_dir(s.actors[0].mv.yaw), 9.0)); run(&mut s, 90, |_, _, _| {}); let hung = head(&s); println!("pose: a rider's head {:.2} m to the right, {:.2} m high", hung.dot(right), hung.y);
    assert!((hung - foot).dot(right) > 0.14, "{foot} to {hung}"); assert!((1.45..1.60).contains(&hung.y), "{hung}");
    s.actors[0].line = None; run(&mut s, 90, |_, _, _| {}); assert!(head(&s).distance(foot) < 0.01, "{} instead of {foot}", head(&s));
    s.actors[0].line = Some((Vec3::NAN, f32::NAN)); run(&mut s, 5, |_, _, _| {}); assert!(head(&s).is_finite());
    s.harm(0, None, 1000.0, Vec3::ZERO, None, true); assert!(s.actors[0].line.is_none());
}
