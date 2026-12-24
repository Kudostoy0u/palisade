mod common;
use common::*;
use pal_living::animals::*;
use LivingEvent as L;

/// An island in the sea with a row of roofs along the shore.
fn coast(spots: &[Vec3]) -> Set {
    let mut w = world(vec![]); let hf = &mut w.terrain.hf; for z in 0..hf.n { for x in 0..hf.n { let p = hf.origin + vec2(x as f32, z as f32) * hf.spacing; hf.h[z * hf.n + x] = (400.0 - p.length()) * 0.08 } }
    for i in 0..5 { let mut o = obj("kit/suburb/roof_ridge", vec3(345.0, 0.0, i as f32 * 100.0 - 200.0), 0.3); o.pos.y = 9.0; w.objects.push(o) } let mut t = set(w, spots); for (a, p) in t.s.actors.iter_mut().zip(spots) { a.mv.pos = vec3(p.x, t.s.phys.ground(p.x, p.z), p.z) } t
}
fn birds(t: &Set, alpha: f32) -> Vec<Beast> { let mut v = vec![]; t.l.animals.draw(Vec3::ZERO, 2000.0, alpha, |b| v.push(b)); v }
fn roof(t: &Set) -> usize { t.l.animals.flocks.iter().position(|f| f.at.y > 5.0).expect("no flock on a roof") }

#[test] fn they_sit_on_roofs_and_sand_by_the_water() {
    let t = coast(&[Vec3::ZERO]); let f = &t.l.animals.flocks; let (r, s) = (f.iter().filter(|f| f.at.y > 5.0).count(), f.iter().filter(|f| f.at.y < 3.0).count()); println!("{r} on roofs, {s} on the sand"); assert!(r == 5 && s >= 5); for (i, a) in f.iter().enumerate() { assert!(f[..i].iter().all(|b| a.at.distance(b.at) > 60.0)) }
    let b = birds(&t, 0.0); assert!(b.len() > 40 && b.iter().all(|b| b.mesh == b0(&t))); for x in &b { let h = t.s.phys.raycast(x.pos + Vec3::Y, Vec3::NEG_Y, 1.2, |_| false).unwrap(); assert!(h.pos.distance(x.pos) < 0.02, "feet on the ground") }
}
fn b0(_: &Set) -> MeshId { reg().id(NAMES[0]) }
#[test] fn they_go_up_for_a_runner_and_come_back() {
    let mut t = coast(&[Vec3::ZERO]); let k = roof(&t); let at = t.l.animals.flocks[k].at; t.wait(120); assert_eq!(t.count(|e| matches!(e, L::GullsUp { .. })), 0);
    let g = t.s.phys.ground(at.x + 4.0, at.z); t.s.actors[0].mv.pos = vec3(at.x + 4.0, at.y - 1.0, at.z); let mut heard = 0; for _ in 0..12 { t.wait(1); t.l.noises(|a, p, r| { assert!(a == 0 && p == at && r > 20.0); heard += 1 }) } assert_eq!((t.count(|e| matches!(e, L::GullsUp { actor: Some(0), .. })), heard), (1, 1)); t.s.actors[0].mv.pos = vec3(0.0, t.s.phys.ground(0.0, 0.0), 0.0); let _ = g;
    // smooth all the way, up and down: no bird jumps, none goes through the ground
    let mut last: Vec<(u32, Vec3)> = vec![]; let (mut fast, mut high, mut back) = (0.0f32, 0.0f32, 0); for n in 0..60 * 75 { t.wait(1); let now: Vec<(u32, Vec3)> = birds(&t, 0.0).iter().filter(|b| b.id % 8 == 0 && b.id as usize / 48 == k).map(|b| (b.id, b.pos)).collect(); for (i, p) in &now { if let Some(q) = last.iter().find(|q| q.0 == *i) { fast = fast.max(p.distance(q.1) * 60.0) } high = high.max(p.y - at.y); assert!(p.y > t.s.phys.ground(p.x, p.z) - 0.05) } last = now; if t.l.animals.flocks[k].mood == Mood::Sit { back = n; break } }
    println!("up to {fast:.1} m/s, {high:.1} m above the roof, back after {:.0} s", back as f32 / 60.0); assert!(back > 0 && fast < 19.0 && high > 9.0); assert_eq!(t.count(|e| matches!(e, L::GullsUp { .. })), 1);
}
#[test] fn a_crouching_visitor_and_steps_far_below_do_not_count() { let mut t = coast(&[Vec3::ZERO]); let k = roof(&t); let at = t.l.animals.flocks[k].at; let s = t.l.animals.flocks[k].clone(); t.run(200, |_, _, i| i[0].crouch_pressed = true); let mut a = t.s.actors[0].clone(); a.mv.pos = at + vec3(6.0, 0.0, 0.0); a.mv.crouch = true; t.s.actors[0] = a; t.run(30, |_, _, i| i[0].crouch_pressed = true); assert_eq!(t.l.animals.flocks[k].mood, Mood::Sit, "{s:?}") }
#[test] fn shots_and_blasts_frighten_them_and_a_lost_roof_for_good() {
    let mut t = coast(&[Vec3::ZERO]); let k = roof(&t); let at = t.l.animals.flocks[k].at; let shot = |t: &mut Set, d: f32| { let i = t.idle(); t.l.before(&mut t.s, &i); t.s.step(&i); t.s.events.push(GameEvent::Shot { actor: 0, item: ItemKind::Pistol, muzzle: at + Vec3::X * d, dir: Vec3::X }); t.l.after(&mut t.s) }; shot(&mut t, 60.0); assert_eq!(t.l.animals.flocks[k].mood, Mood::Sit); shot(&mut t, 30.0); assert_eq!(t.l.animals.flocks[k].mood, Mood::Up);
    let o = (0..t.s.objects.len()).find(|&o| t.s.world.objects[o].pos.distance(at) < 4.0).unwrap(); t.s.objects[o].alive = false; t.wait(5); assert_eq!(t.l.animals.flocks[k].mood, Mood::Leave); t.wait(60 * 18); let n = birds(&t, 0.0).iter().filter(|b| b.id as usize / 48 == k).count(); assert_eq!(n, 0, "they do not come back to nothing"); t.wait(60);
}
#[test] fn the_same_twice_and_cheap() { let go = || { let mut t = coast(&(0..20).map(|k| vec3(300.0 + k as f32 * 4.0, 0.0, k as f32 * 20.0 - 200.0)).collect::<Vec<_>>()); let mut h = 0u64; let c = std::time::Instant::now(); let mut own = 0.0; for n in 0..1800 { let mut i = t.idle(); for (k, i) in i.iter_mut().enumerate() { i.mv = Vec2::Y; i.yaw = (n / 90 + k) as f32; i.sprint = k % 2 == 0 } t.l.before(&mut t.s, &i); t.s.step(&i); let c = std::time::Instant::now(); let mut heard = vec![]; t.l.animals.step(&mut t.s, &mut heard); own += c.elapsed().as_secs_f64(); t.s.events.clear(); h = h.rotate_left(5) ^ t.l.hash() } let _ = c; (h, own / 1800.0 * 1e3, t.l.animals.flocks.len()) }; let (a, b) = (go(), go()); println!("{} flocks, 20 people: {:.4} ms a tick", a.2, a.1.min(b.1)); assert_eq!(a.0, b.0) }
#[test] fn switched_off_nobody_hears_them() { let mut t = coast(&[vec3(345.0, 0.0, 3.0)]); t.l.alive = false; let at = t.l.animals.flocks[0].at; for _ in 0..30 { t.s.events.push(GameEvent::Explosion { pos: at, radius: 5.0 }); t.wait(10) } assert_eq!(t.count(|e| matches!(e, L::GullsUp { .. })), 0); }
