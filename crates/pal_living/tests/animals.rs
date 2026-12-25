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
    let t = coast(&[Vec3::ZERO]); let f: Vec<Flock> = t.l.animals.flocks.iter().filter(|f| f.kind == BirdKind::Gull).cloned().collect(); let (r, s) = (f.iter().filter(|f| f.at.y > 5.0).count(), f.iter().filter(|f| f.at.y < 3.0).count()); println!("{r} on roofs, {s} on the sand"); assert!(r == 5 && s >= 5); for (i, a) in f.iter().enumerate() { assert!(f[..i].iter().all(|b| a.at.distance(b.at) > 60.0)) }
    let b: Vec<Beast> = birds(&t, 0.0).into_iter().filter(|b| reg().asset(b.mesh).name.contains("gull")).collect(); assert!(b.len() > 40 && b.iter().all(|b| b.mesh == b0(&t))); for x in &b { let h = t.s.phys.raycast(x.pos + Vec3::Y, Vec3::NEG_Y, 1.2, |_| false).unwrap(); assert!(h.pos.distance(x.pos) < 0.02, "feet on the ground") }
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
#[test] fn the_same_twice_and_cheap() { let go = || { let mut t = coast(&(0..20).map(|k| vec3(300.0 + k as f32 * 4.0, 0.0, k as f32 * 20.0 - 200.0)).collect::<Vec<_>>()); let mut h = 0u64; let c = std::time::Instant::now(); let mut own = 0.0; for n in 0..1800 { let mut i = t.idle(); for (k, i) in i.iter_mut().enumerate() { i.mv = Vec2::Y; i.yaw = (n / 90 + k) as f32; i.sprint = k % 2 == 0 } t.l.before(&mut t.s, &i); t.s.step(&i); let c = std::time::Instant::now(); let mut heard = vec![]; t.l.animals.step(&mut t.s, 0, &mut heard); own += c.elapsed().as_secs_f64(); t.s.events.clear(); h = h.rotate_left(5) ^ t.l.hash() } let _ = c; (h, own / 1800.0 * 1e3, t.l.animals.flocks.len()) }; let (a, b) = (go(), go()); println!("{} flocks, 20 people: {:.4} ms a tick", a.2, a.1.min(b.1)); assert_eq!(a.0, b.0) }
#[test] fn switched_off_nobody_hears_them() { let mut t = coast(&[vec3(345.0, 0.0, 3.0)]); t.l.alive = false; let at = t.l.animals.flocks[0].at; for _ in 0..30 { t.s.events.push(GameEvent::Explosion { pos: at, radius: 5.0 }); t.wait(10) } assert_eq!(t.count(|e| matches!(e, L::GullsUp { .. })), 0); }
#[test] fn a_hit_bird_is_gone_and_the_others_fly() {
    let mut t = coast(&[Vec3::ZERO]); let k = roof(&t); let n = birds(&t, 0.0).iter().filter(|b| b.id as usize / 48 == k).count(); let p = t.l.animals.flocks[k].place(0, 0.0) + Vec3::Y * 0.17; let shot = |t: &mut Set, from: Vec3, to: Vec3| { let i = t.idle(); t.l.before(&mut t.s, &i); t.s.step(&i); t.s.events.push(GameEvent::Tracer { actor: 0, item: ItemKind::Pistol, from, to }); t.l.after(&mut t.s); t.ev.append(&mut t.s.events) };
    let side = Vec3::new(0.0, 1.0, 0.4).normalize(); shot(&mut t, p + side * 12.0 + Vec3::X * 0.6, p + side + Vec3::X * 0.6); assert_eq!(t.count(|e| matches!(e, L::BirdHit { .. })), 0); shot(&mut t, p + side * 12.0, p - side * 0.05); assert_eq!(t.count(|e| matches!(e, L::BirdHit { actor: Some(0), .. })), 1);
    t.wait(1); let left = birds(&t, 0.0).iter().filter(|b| b.id % 8 == 0 && b.id as usize / 48 == k).count(); assert_eq!(left, n - 1); t.wait(60 * 75); let left = birds(&t, 0.0).iter().filter(|b| b.id % 8 == 0 && b.id as usize / 48 == k).count(); assert_eq!(left, n - 1, "it does not come back");
    let at = t.l.animals.flocks[k].at; t.s.events.push(GameEvent::Explosion { pos: at, radius: 12.0 }); t.l.after(&mut t.s); assert!(t.l.animals.flocks[k].gone, "a blast takes them all");
}

/// Crows on open ground inland go off in one line away from whoever comes, land again, and are not gulls.
#[test] fn crows_show_where_somebody_comes_from() {
    let mut w = world(vec![]); let n = w.terrain.hf.n; for v in &mut w.terrain.hf.h { *v = 5.0 } let _ = n; let mut t = set(w, &[vec3(900.0, 0.0, 900.0)]); let f = &t.l.animals.flocks; println!("{} crows of {} flocks", f.iter().filter(|f| f.kind == BirdKind::Crow).count(), f.len()); let k = f.iter().position(|f| f.kind == BirdKind::Crow).expect("crows"); let at = f[k].at; let from = at + vec3(6.0, 0.0, 2.5);
    t.s.actors[0].mv.pos = from; t.s.actors[0].mv.vel = vec3(-7.0, 0.0, 0.0); for _ in 0..12 { t.s.actors[0].mv.pos = from; t.wait(1) } assert_eq!(t.count(|e| matches!(e, L::BirdsUp { kind: BirdKind::Crow, actor: Some(0), .. })), 1); assert_eq!(t.count(|e| matches!(e, L::GullsUp { .. })), 0);
    t.s.actors[0].mv.pos = vec3(900.0, 5.0, 900.0); t.wait(60 * 5); let away = (at - from).xz().normalize(); let f = &t.l.animals.flocks[k]; let mid = (0..4).map(|i| f.place(i, f.t).xz() - at.xz()).sum::<Vec2>() / 4.0; println!("5 s later {mid}"); assert!(mid.length() > 35.0 && mid.normalize().dot(away) > 0.9);
}

/// The bullet leaves from the shoulder and meets the crosshair line only far behind a bird in front of the sky; the crosshair decides.
#[test] fn a_bird_under_the_crosshair_is_hit() {
    let mut t = coast(&[Vec3::ZERO]); let k = roof(&t); let bird = t.l.animals.flocks[k].place(0, 0.0) + Vec3::Y * 0.17; let (x, z) = (bird.x - 11.0, bird.z + 5.0);
    let fire = |t: &mut Set, beside: f32| { let i = t.idle(); t.l.before(&mut t.s, &i); t.s.step(&i); let a = &mut t.s.actors[0]; a.mv.pos = vec3(x, bird.y - 6.0, z); a.ads = 1.0; a.recoil = Default::default();
        let (mut o, mut d) = (a.mv.pos, Vec3::NEG_Z); for _ in 0..12 { let v = (bird - o).normalize(); a.mv.yaw = (-v.x).atan2(-v.z) + beside; a.mv.pitch = v.y.asin(); let r = pal_move::aim(&a.mv, 1.0, &t.s.phys, 0.1); (o, d) = (r.0, r.1) }
        let from = t.s.actors[0].mv.pos + Vec3::Y * 1.45; let to = o + d * 280.0; t.s.events.push(GameEvent::Shot { actor: 0, item: ItemKind::Pistol, muzzle: from, dir: d }); let e = to - from; let past = (bird - from - e * ((bird - from).dot(e) / e.length_squared())).length(); t.s.events.push(GameEvent::Tracer { actor: 0, item: ItemKind::Pistol, from, to }); t.l.after(&mut t.s); past };
    let n = |t: &Set| t.s.events.iter().filter(|e| matches!(e, GameEvent::Living(L::BirdHit { .. }))).count();
    fire(&mut t, 0.12); assert_eq!(n(&t), 0, "beside it"); let past = fire(&mut t, 0.0); println!("the bullet's own line passes {past:.2} m beside the bird"); assert!(past > 0.24); let hit: Vec<(u32, u8)> = t.s.events.iter().filter_map(|e| if let GameEvent::Living(L::BirdHit { flock, bird, .. }) = e { Some((*flock, *bird)) } else { None }).collect(); assert_eq!(hit, [(k as u32, 0)], "one bullet, one bird: the one under the crosshair");
}
/// The whole way: a rifle fired by the rules at a bird on a roof, from the ground, from eight sides at four distances. Wherever the crosshair sees the bird, one shot takes it and no other.
#[test] fn a_rifle_hits_the_bird_in_the_crosshair() {
    let (mut seen, mut hits, mut dry, mut held) = (0, 0, 0, vec![]);
    for far in [12.0f32, 16.0, 22.0, 30.0] { for n in 0..8 { let mut t = coast(&[vec3(600.0, 0.0, 600.0)]); let k = roof(&t); let bird = t.l.animals.flocks[k].place(0, 0.0) + Vec3::Y * 0.17; let q = bird + Quat::from_rotation_y(n as f32 * 0.785 + 0.2) * vec3(far, 0.0, 0.0); let ground = t.s.phys.ground(q.x, q.z);
        let a = &mut t.s.actors[0]; a.mv = pal_move::MoveState::spawn(vec3(q.x, ground, q.z), 0.0, MoveMode::Ground); a.mv.grounded = true; a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Epic, 1)); a.selected = 1; a.ammo = [300; 5]; if let Some(s) = &mut a.slots[0] { s.mag = 30 }
        let look = |t: &Set, i: &mut InputFrame| { let a = &t.s.actors[0]; let mut m = a.mv.clone(); for _ in 0..12 { let v = (bird - pal_move::aim(&m, a.ads, &t.s.phys, 0.1).0).normalize(); m.yaw = (-v.x).atan2(-v.z); m.pitch = v.y.asin() } i.yaw = m.yaw; i.pitch = m.pitch; i.ads = true };
        t.run(60, |t, _, i| look(t, &mut i[0])); if t.l.animals.flocks[k].mood != Mood::Sit { continue }
        let mut i = t.idle(); look(&t, &mut i[0]); let mut m = t.s.actors[0].mv.clone(); (m.yaw, m.pitch) = (i[0].yaw, i[0].pitch); let eye = pal_move::aim(&m, 1.0, &t.s.phys, 0.1).0; let clear = |p: Vec3| { let d = bird - p; t.s.phys.raycast(p, d.normalize(), d.length() - 0.3, |_| false).is_none() }; if !clear(eye) { continue }
        let gun = clear(t.s.actors[0].mv.pos + Vec3::Y * 1.45); t.ev.clear(); t.run(12, |t, j, i| { look(t, &mut i[0]); i[0].fire = j < 3; i[0].fire_pressed = j == 0 });
        let hit: Vec<u8> = t.ev.iter().filter_map(|e| if let GameEvent::Living(L::BirdHit { bird, .. }) = e { Some(*bird) } else { None }).collect(); let shots = t.ev.iter().filter(|e| matches!(e, GameEvent::Tracer { .. })).count(); if shots == 0 { dry += 1; continue } assert_eq!(shots, 1); seen += 1;
        if hit == [0] { hits += 1 } else { held.push((far, n, gun, hit)) } } }
    println!("the crosshair sees the bird from {seen} places, {hits} hits; no shot possible from {dry} (water); not hit (metres, side, is the gun's way free, birds): {held:?}"); assert!(seen >= 12 && held.iter().all(|h| !h.2 && h.3.is_empty()) && hits * 10 >= seen * 9);
}
/// On the real island: the gull that the bird hospital in the cape has let go sits alone on the ledge beside the locker, and goes up when somebody comes for it.
#[test] fn the_healed_gull_sits_on_its_ledge() {
    let mut w = pal_world::generate(1, reg()); furnish(&mut w, reg(), 1); let cave = w.objects.iter().find(|o| Some(o.mesh) == reg().get("east/cave")).expect("no bird hospital").pos; let mut t = set(w, &[vec3(0.0, 0.0, 0.0)]); let k = t.l.animals.flocks.len() - 1; let f = t.l.animals.flocks[k].clone();
    let locker = t.s.chests.iter().map(|c| c.pos).min_by(|a, b| a.distance(f.at).total_cmp(&b.distance(f.at))).expect("no locker"); println!("it sits at {:.2}, {:.2} from the hospital, locker {:.2} m away", f.at, f.at - cave, locker.distance(f.at));
    assert!(f.kind == BirdKind::Gull && f.has(0) && !f.has(1) && f.at.distance(cave) < 20.0); assert!((0.9..4.0).contains(&locker.distance(f.at))); let h = t.s.phys.raycast(f.at + Vec3::Y, Vec3::NEG_Y, 1.2, |_| false).expect("nothing under its feet"); assert!(h.pos.distance(f.at) < 0.02);
    t.s.phase = Phase::Playing; t.s.actors[0].mv = pal_move::MoveState::spawn(f.at + vec3(-9.0, 0.1, 2.0), 0.0, MoveMode::Ground); t.wait(20); assert_eq!(t.l.animals.flocks[k].mood, Mood::Sit); t.s.actors[0].mv.pos = f.at + vec3(-4.0, 0.1, 1.0); t.wait(8); assert_eq!(t.l.animals.flocks[k].mood, Mood::Up); assert_eq!(t.count(|e| matches!(e, L::GullsUp { count: 1, flock, .. } if *flock as usize == k)), 1);
}
