mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::*;
use pal_sim::*;

const APPLE: (Food, Vec3) = (Food::Apple, vec3(0.0, 0.0, -1.2));
fn one(food: &[(Food, Vec3)]) -> (Sim, Sandbox) { let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, 300.0)]); s.actors[0].health = 50.0; s.actors[0].shield = 0.0; let sb = Sandbox::with_sites(&mut s, sites(food), 1); (s, sb) }
fn eat(s: &Sim, t: usize, i: &mut [InputFrame]) { look_at(s, 0, vec3(0.0, Y + 0.1, -1.2), &mut i[0]); if t == 2 { i[0].use_pressed = true; i[0].use_held = true } }
fn starts(e: &[GameEvent]) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(SandboxEvent::EatStart { .. }))) }
fn ends(e: &[GameEvent]) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(SandboxEvent::EatEnd { .. }))) }
fn stops(e: &[GameEvent]) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(SandboxEvent::EatStop { .. }))) }

#[test]
fn every_food_does_what_its_rule_says_in_its_time() {
    for f in Food::ALL { let (mut s, mut sb) = one(&[(f, APPLE.1)]); let r = forage::rule(f); let n = (r.secs * 60.0) as usize;
        let e = play(&mut sb, &mut s, n, |s, _, t, i| eat(s, t, i)); assert_eq!((starts(&e), ends(&e)), (1, 0), "{f:?} too fast");
        let e = play(&mut sb, &mut s, 5, |_, _, _, _| {}); assert_eq!(ends(&e), 1, "{f:?} too slow"); let a = &s.actors[0];
        assert_eq!((a.health, a.shield), if r.shield { (50.0, r.amount) } else { (50.0 + r.amount, 0.0) }, "{f:?}"); assert!(sb.food.items[0].gone); }
}
#[test]
fn walking_does_not_interrupt_a_meal_but_hands_do() {
    let (mut s, mut sb) = one(&[APPLE]); let x = s.actors[0].mv.pos;
    let e = play(&mut sb, &mut s, 80, |s, _, t, i| if t < 4 { eat(s, t, i) } else { i[0].mv = vec2(1.0, 0.0); i[0].sprint = true }); assert_eq!(ends(&e), 1); assert!(s.actors[0].mv.pos.distance(x) > 3.0, "eating must not root you");
    for k in 0..6 { let (mut s, mut sb) = one(&[APPLE]); arm(&mut s, 0, ItemKind::Pistol); s.actors[0].selected = 0;
        let e = play(&mut sb, &mut s, 90, |s, _, t, i| { eat(s, t, i); if t == 30 { match k { 0 => { i[0].fire = true; i[0].fire_pressed = true } 1 => i[0].select_slot = Some(1), 2 => i[0].build_toggle = true, 3 => i[0].reload_pressed = true, 4 => i[0].slot_delta = 1, _ => i[0].edit_pressed = true } } });
        assert_eq!((starts(&e), ends(&e), stops(&e)), (1, 0, 1), "case {k}"); assert_eq!(s.actors[0].health, 50.0); let m = sb.food.items[0]; assert!(!m.gone && m.pos.distance(s.actors[0].mv.pos) < 0.5, "it lies at the feet") }
}
#[test]
fn a_put_down_piece_can_be_eaten_again_and_only_once() {
    let (mut s, mut sb) = one(&[APPLE]); let e = play(&mut sb, &mut s, 400, |s, _, t, i| { let p = s.actors[0].mv.pos; if t < 100 { eat(s, t, i); if t == 20 || t == 30 { i[0].build_toggle = true } } else { look_at(s, 0, p + vec3(0.0, 0.0, -0.3), &mut i[0]); if t % 90 == 10 { i[0].use_pressed = true } } });
    assert_eq!((starts(&e), stops(&e), ends(&e)), (2, 1, 1)); assert_eq!(s.actors[0].health, 57.0);
}
#[test]
fn dying_with_a_full_mouth_drops_the_food() {
    let (mut s, mut sb) = one(&[APPLE]); let e = play(&mut sb, &mut s, 55, |s, _, t, i| eat(s, t, i)); assert_eq!(ends(&e), 0);
    s.actors[0].alive = false; let e = play(&mut sb, &mut s, 60, |_, _, _, _| {}); assert_eq!((stops(&e), ends(&e)), (1, 0)); assert!(!sb.food.items[0].gone); assert_eq!(sb.bodies[0].busy, Busy::Free);
}
#[test]
fn full_people_are_told_so_and_keep_the_food() {
    let (mut s, mut sb) = one(&[APPLE]); s.actors[0].health = 100.0; let e = play(&mut sb, &mut s, 20, |s, _, t, i| eat(s, t, i)); assert_eq!(starts(&e), 0); assert_eq!(count(&e, |e| matches!(e, GameEvent::BuildDenied { .. })), 1);
    assert_eq!(s.actors[0].offer.map(|o| (o.title, o.verb, o.enabled)), Some(("Windfall apple", "Health is full", false)));
}
#[test]
fn only_what_was_missing_is_restored() {
    let (mut s, mut sb) = one(&[APPLE]); let _ = play(&mut sb, &mut s, 30, |s, _, t, i| eat(s, t, i)); s.actors[0].health = 97.0; let e = play(&mut sb, &mut s, 60, |_, _, _, _| {});
    assert_eq!(s.actors[0].health, 100.0); assert!(e.iter().any(|e| matches!(e, GameEvent::Sandbox(SandboxEvent::EatEnd { amount, .. }) if (*amount - 3.0).abs() < 1e-4)));
}
#[test]
fn two_people_one_apple() {
    let mut s = arena(&[vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, -2.4)]); for a in &mut s.actors { a.health = 50.0; a.bot = false } let mut sb = Sandbox::with_sites(&mut s, sites(&[APPLE]), 1);
    let e = play(&mut sb, &mut s, 90, |s, _, t, i| for k in 0..2 { look_at(s, k, vec3(0.0, Y + 0.1, -1.2), &mut i[k]); i[k].use_pressed = t == 5 }); assert_eq!((starts(&e), ends(&e)), (1, 1)); assert_eq!(s.actors[0].health + s.actors[1].health, 107.0);
}
/// What pal_sim will do: the same completed use twice, a foreign owner, an id that never existed.
#[test]
fn completed_uses_are_checked() {
    let (mut s, mut sb) = one(&[APPLE]); let mut v = vec![]; sb.offers(&s, 0, &mut v); assert_eq!(v.len(), 1); assert!(v[0].enabled); let d = |actor, owner, id| UseDone { actor, target: UseTarget { owner, id } };
    for x in [d(0, UseOwner::Vehicle, 0), d(0, UseOwner::Sandbox, 99), d(77, UseOwner::Sandbox, 0)] { sb.used(&mut s, x) } assert!(s.events.is_empty());
    for a in [0, 0, 1] { s.actors[1].health = 10.0; sb.used(&mut s, d(a, UseOwner::Sandbox, 0)) } assert_eq!(starts(&s.events), 1); v.clear(); sb.offers(&s, 0, &mut v); assert!(v.is_empty(), "no offers with a full mouth");
}
#[test]
fn not_through_a_wall_and_not_behind_the_back() {
    let r = reg(); let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(0.0, Y, -1.1), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 0, ground_start: true }); s.actors[0].mv = pal_move::MoveState::spawn(vec3(0.0, Y, 0.0), 0.0, MoveMode::Ground); s.actors[0].health = 50.0;
    let mut sb = Sandbox::with_sites(&mut s, sites(&[(Food::Apple, vec3(0.0, 0.0, -1.9))]), 1); let e = play(&mut sb, &mut s, 30, |s, _, t, i| { look_at(s, 0, vec3(0.0, Y + 0.1, -1.9), &mut i[0]); i[0].use_pressed = t == 5 }); assert_eq!(starts(&e), 0);
    let (mut s, mut sb) = one(&[(Food::Apple, vec3(0.0, 0.0, 1.9))]); let e = play(&mut sb, &mut s, 30, |_, _, t, i| i[0].use_pressed = t == 5); assert_eq!(starts(&e), 0);
}
#[test]
fn the_key_takes_what_is_looked_at() {
    for (gun, want) in [(true, (0, 1)), (false, (1, 0))] { let (mut s, mut sb) = one(&[(Food::Apple, vec3(0.0, 0.0, -1.7))]); s.spawn_pickup(Stack::new(ItemKind::Pistol, Rarity::Common, 1), vec3(0.6, Y + 0.3, -1.7), Vec3::ZERO);
        let e = play(&mut sb, &mut s, 60, |s, _, t, i| { let p = s.pickups.first().filter(|_| gun).map_or(vec3(0.0, Y + 0.1, -1.7), |p| p.pos); if t <= 40 { look_at(s, 0, p, &mut i[0]) } i[0].use_pressed = t == 40 }); assert_eq!((starts(&e), count(&e, |e| matches!(e, GameEvent::Pickup { .. }))), want) }
}
#[test]
fn hurt_bots_walk_over_and_eat_and_stay_away_when_watched() {
    let run = |enemy: Vec3| { let mut s = arena(&[vec3(500.0, 0.0, 500.0), Vec3::ZERO, enemy]); s.actors[1].health = 60.0; s.actors[1].last_damage_time = -99.0; let mut sb = Sandbox::with_sites(&mut s, sites(&[(Food::Apple, vec3(6.0, 0.0, -5.0)), (Food::Cabbage, vec3(7.0, 0.0, -5.0))]), 1); let mut a = bots::Assist::new(&s);
        let e = play(&mut sb, &mut s, 900, |s, sb, _, i| a.run(sb, s, i, &|_| true)); (ends(&e), s.actors[1].health, a.eaten) };
    assert_eq!(run(vec3(300.0, 0.0, 0.0)), (2, 79.0, 2)); assert_eq!(run(vec3(30.0, 0.0, 0.0)).0, 0);
}
/// Random keys from everybody: no panic, nothing out of range, every start has exactly one end, and the same twice.
#[test]
fn fuzz_and_determinism() {
    let run = |seed: u64| { let r = reg(); let mut s = Sim::new(std::sync::Arc::new(world(&r, true)), &r, &SimConfig { seed, bots: 39, ground_start: true }); let mut g = math::Rng::new(seed); let mut food = vec![];
        for (k, a) in s.actors.iter_mut().enumerate() { a.mv = pal_move::MoveState::spawn(vec3((k % 8) as f32 * 5.0, Y, (k / 8) as f32 * 5.0), 0.0, MoveMode::Ground); a.health = 40.0 } for _ in 0..600 { let p = g.in_disc() * 45.0; food.push((Food::ALL[g.below(4)], vec3(p.x + 17.0, 0.0, p.y + 12.0))) }
        let mut sb = Sandbox::with_sites(&mut s, sites(&food), seed); let mut h = 0u64; let (mut st, mut en, mut sp) = (0, 0, 0);
        for _ in 0..3600 { let mut i = idle(&s); for (k, f) in i.iter_mut().enumerate() { f.yaw += g.range(-0.2, 0.2); f.pitch = g.range(-1.2, 0.3); f.mv = vec2(g.range(-1.0, 1.0), g.range(-0.3, 1.0)); f.use_pressed = g.chance(0.1); f.use_held = g.chance(0.3); f.fire = g.chance(0.01); f.jump = g.chance(0.02); f.build_toggle = g.chance(0.004); f.drop_pressed = g.chance(0.003); if g.chance(0.01) { f.select_slot = Some(g.below(6) as u8) } if f.use_pressed { sb.claim(k as u32) } }
            tick(&mut sb, &mut s, &mut i); let e = std::mem::take(&mut s.events); st += starts(&e); en += ends(&e); sp += stops(&e); h = h.rotate_left(5) ^ sb.hash(); for a in &s.actors { assert!(a.health <= 100.0 && a.shield <= 100.0 && a.health.is_finite()) } }
        let held = sb.bodies.iter().filter(|b| b.busy != Busy::Free).count(); assert_eq!(st, en + sp + held); assert!(en > 50, "only {en} eaten"); assert!(sb.food.items.iter().filter(|m| m.gone).count() >= en); (h, st, en, sp) };
    for seed in [1, 2] { assert_eq!(run(seed), run(seed)) } assert_ne!(run(1).0, run(2).0);
}
#[test]
fn bots_get_a_list_that_agrees_with_what_is_offered() {
    let spots = vec![FoodSpot { food: Food::Apple, pos: vec3(0.0, Y, -1.2), yaw: 0.0, scale: 1.0 }, FoodSpot { food: Food::Tincap, pos: vec3(0.0, Y, 30.0), yaw: 0.0, scale: 1.0 }]; let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, 200.0)]); s.actors[0].bot = true; s.actors[0].health = 50.0;
    let mut sb = Sandbox::with_sites(&mut s, Sites { food: spots, ..Default::default() }, 1); let list = |sb: &Sandbox| { let mut v = vec![]; sb.food.uses(|id, p, r, h, sh| v.push((id, p, r, h, sh))); v }; let v = list(&sb); assert_eq!(v.len(), 2); let q = v.iter().find(|q| q.3 > 0.0).unwrap(); assert_eq!(q.3, forage::rule(Food::Apple).amount); let was = sb.food.version;
    let mut o = vec![]; sb.food.offers(&s.actors[0], &mut o); assert_eq!((o[0].target.id, o[0].pos, o[0].reach), (q.0, q.1, q.2)); s.actors[0].bot = false; play(&mut sb, &mut s, 3, |s, _, _, i| look_at(s, 0, vec3(0.0, Y + 0.1, -1.2), &mut i[0])); let m = s.actors[0].offer.unwrap().pos; assert!(m.x > 0.2 && m.y > q.1.y, "the mark stands beside the fruit: {m}"); // limit: the mark stands at the edge of the fruit, and apples are drawn 1.5 instead of 2.1 times their real size; what guards it now is the_mark_stands_beside_the_fruit_as_drawn, QA yes
    play(&mut sb, &mut s, 120, |s, _, t, i| { i[0].use_pressed = t == 10; i[0].pitch = math::dir_to_yaw_pitch(vec3(0.0, Y, -1.2) - s.actors[0].mv.eye()).1 }); assert!(s.actors[0].health > 55.0); assert_eq!(list(&sb).len(), 1); assert!(sb.food.version > was);
}

/// Whatever size a fruit is drawn in, its mark stands beside it: at least half its drawn width from its middle.
#[test]
fn the_mark_stands_beside_the_fruit_as_drawn() {
    let mut r = MeshRegistry::new(); pal_sandbox::register(&mut r); let mut on = vec![];
    for f in Food::ALL { let (mut s, mut sb) = one(&[(f, APPLE.1)]); play(&mut sb, &mut s, 3, |s, _, _, i| look_at(s, 0, vec3(0.0, Y + 0.1, -1.2), &mut i[0])); let fruit = sb.food.items[0].pos; let m = s.actors[0].offer.unwrap().pos;
        let mut half = 0.0f32; sb.draw(fruit, 30.0, |k, at, _, scale| if at.distance(fruit) < 0.5 { let b = &r.meshes[r.id(models::NAMES[k]).0 as usize]; half = half.max(b.max.x.max(-b.min.x).max(b.max.z).max(-b.min.z) * scale) });
        let aside = vec2(m.x - fruit.x, m.z - fruit.z).length(); println!("mark {f:?}: {aside:.2} m aside, fruit {half:.2} m to its edge"); assert!(half > 0.03, "{f:?} is drawn"); if aside < half { on.push((f, aside, half)) } }
    assert!(on.is_empty(), "the mark stands on the fruit: {on:?}");
}
