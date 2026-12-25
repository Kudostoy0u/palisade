//! Whole-bot tests on the generated island (stand-in meshes): matches finish at a healthy pace, runs repeat exactly, generic use works.
use pal_ai::*;
use pal_core::{interact::*, *};
use pal_sim::*;
use rayon::prelude::*;
use std::sync::{Arc, OnceLock};

fn island() -> &'static (MeshRegistry, Arc<WorldData>) { static W: OnceLock<(MeshRegistry, Arc<WorldData>)> = OnceLock::new(); W.get_or_init(|| { let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = pal_world::generate(1, &r); (r, Arc::new(w)) }) }
fn start(seed: u64, bots: usize, ground: bool) -> (Sim, AiDirector, Vec<InputFrame>) { let (r, w) = island(); let s = Sim::new(w.clone(), r, &SimConfig { seed, bots: bots as _, ground_start: ground }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, seed); ai.drive(&s, 0, true); let n = s.actors.len(); (s, ai, vec![InputFrame::default(); n]) }

/// From the Courier to the last one standing. Limits are wide: they catch a broken pace, not a tuned one.
#[test] fn full_matches_have_a_healthy_pace() {
    for seed in [11, 12, 13] {
        let (mut s, mut ai, mut inp) = start(seed, 49, false); let (mut armed, mut early, mut landed) = (0, 50, 0.0f32);
        while s.phase != Phase::Over && s.time < 1200.0 { ai.think(&s, &mut inp); for i in &inp { assert!(i.yaw.is_finite() && i.pitch.is_finite() && i.mv.is_finite() && i.mv.length() < 1.5) } s.step(&inp); s.events.clear();
            if s.actors.iter().any(|a| a.alive && matches!(a.mv.mode, MoveMode::Transport | MoveMode::Skydive | MoveMode::Glide)) || s.phase == Phase::Lobby { landed = s.time } else if (s.time - landed - 45.0).abs() < DT { armed = s.actors.iter().filter(|a| a.alive && loot::armed(a)).count(); } else if (s.time - landed - 180.0).abs() < DT { early = s.alive() } }
        println!("seed {seed}: {:.1} min, armed 45 s after landing {armed}, alive after 3 min {early}", s.time / 60.0);
        assert!(s.phase == Phase::Over, "seed {seed} never ended"); assert!(s.time > 11.0 * 60.0, "over after {:.1} min", s.time / 60.0); assert!(armed >= 30, "only {armed} armed"); assert!((22..=45).contains(&early), "{early} alive after three minutes");
    }
}
#[test] fn same_seed_same_match() {
    let run = || { let (mut s, mut ai, mut inp) = start(5, 49, false); let mut h = 0xcbf2_9ce4_8422_2325u64; while s.time < 240.0 { ai.think(&s, &mut inp); s.step(&inp); s.events.clear(); if s.tick % 30 == 0 { for a in &s.actors { for v in [a.mv.pos.x, a.mv.pos.y, a.mv.pos.z, a.health, a.mv.yaw] { h = (h ^ v.to_bits() as u64).wrapping_mul(0x100_0000_01b3) } } } } (h, s.alive()) };
    assert_eq!(run(), run());
}
/// A made-up machine gives shield after holding the key: a hurt bot walks there and completes it without any code for that machine.
#[test] fn uses_whatever_a_feature_offers() {
    for hold in [0.0, 0.8] {
        let (mut s, mut ai, mut inp) = start(3, 1, true); ai.drive(&s, 0, false); let p = s.actors[1].mv.pos; let t = UseTarget { owner: UseOwner::Sandbox, id: 7 };
        let g = (0..40).filter_map(|k| { let q = p + vec3((k as f32 * 2.4).cos(), 0.0, (k as f32 * 2.4).sin()) * 9.0; ai.nav().nearest(&s.phys, vec3(q.x, s.phys.ground(q.x, q.z), q.z), 2.0) }).find(|q| ai.nav().line_walk(&s.phys, p, *q)).expect("open ground"); let pos = g + Vec3::Y * 0.8;
        ai.uses = vec![UseSpot { target: t, pos, reach: USE_REACH, hold, loot: 400.0, health: 0.0, shield: 100.0 }]; let mut done = false;
        for _ in 0..60 * 25 { s.storm.active = false; ai.think(&s, &mut inp); inp[0] = InputFrame::default(); if s.actors[1].alive { s.offer(1, UseOffer { target: t, pos, reach: USE_REACH, bias: 0.0, hold, title: "Tank", verb: "Drink", rarity: None, enabled: true }) } s.step(&inp); if s.used.iter().any(|u| u.actor == 1 && u.target == t) { done = true; break } }
        assert!(done, "hold {hold}: never used it, last act {:?} {:.1} m away", ai.bot(1).map(|b| b.act), s.actors[1].mv.pos.distance(pos));
    }
}
#[test] fn calm_and_outside_noise() {
    let (s, mut ai, mut inp) = start(4, 3, true); assert!(!ai.is_calm(99)); ai.drive(&s, 0, false); assert!(!ai.is_calm(0)); ai.noise(0, vec3(f32::NAN, 0.0, 0.0), 10.0); ai.noise(0, s.actors[1].mv.pos, 20.0); ai.mark_dirty(vec3(-1.0, 0.0, -1.0), Vec3::ONE); ai.set_doors(&s, &[0, 5, u32::MAX]); ai.think(&s, &mut inp);
}
/// Dropped into deep water next to an enemy: swims to land without wasting a button on weapons, tools or building.
#[test] fn swims_out_and_nothing_else() {
    let (mut s, mut ai, mut inp) = start(6, 2, true); ai.drive(&s, 0, false); let h = pal_core::WORLD_HALF - 40.0;
    let spot = (0..4000).map(|k| { let a = k as f32 * 2.39996; let r = h * (k as f32 / 4000.0).sqrt(); vec2(a.cos(), a.sin()) * r }).find(|q| ai.nav().deep_water(&s.phys, q.x, q.y) && (0..8).any(|i| { let e = *q + Vec2::from_angle(i as f32 * 0.785) * 30.0; !ai.nav().deep_water(&s.phys, e.x, e.y) })).expect("deep water near a shore");
    for i in [1usize, 2] { let m = &mut s.actors[i].mv; m.pos = vec3(spot.x + i as f32 * 3.0, 0.0, spot.y); m.vel = Vec3::ZERO; m.mode = MoveMode::Ground }
    let mut swam = 0; for _ in 0..60 * 40 { ai.think(&s, &mut inp); inp[0] = InputFrame::default(); let was = s.actors[1].mv.swimming; if was { swam += 1; let i = &inp[1]; assert!(!i.fire && !i.fire_pressed && !i.use_held && !i.reload_pressed && !i.edit_pressed && i.build_piece.is_none() && i.select_slot.is_none(), "{i:?}") } s.step(&inp); if swam > 0 && s.actors[1].alive && s.actors[1].mv.grounded && !s.actors[1].mv.swimming { break } }
    println!("swam {:.1} s", swam as f32 / 60.0); assert!(swam > 10, "never in the water"); assert!(!s.actors[1].mv.swimming, "still swimming at {}", s.actors[1].mv.pos);
}

/// First 2 m cell of a crop of about this height whose neighbours towards +Z are open ground for 6 m, and which is crop for 8 m towards -Z and 4 m to both sides.
fn edge(s: &Sim, m: &CropMap, lo: f32, hi: f32) -> Option<Vec2> {
    let n = (WORLD_HALF as i32 - 20) / 2; let crop = |q: Vec2| (lo..hi).contains(&m.height(q));
    (-n..n).flat_map(|z| (-n..n).map(move |x| vec2(x as f32 * 2.0 + 1.0, z as f32 * 2.0 + 1.0))).find(|q| (-2..=2).all(|x| (0..5).all(|z| crop(*q + vec2(x as f32 * 2.0, z as f32 * -2.0)))) && (1..=3).all(|z| m.height(*q + vec2(0.0, z as f32 * 2.0)) == 0.0) && (hi > 1.95 || (0..8).all(|x| (1..5).all(|z| m.height(*q + vec2(x as f32, -(z as f32)) * 2.0) >= lo))) && { let g = |z: f32| s.phys.ground(q.x, q.y + z); (g(-2.0) - g(5.0)).abs() < 0.3 && s.phys.line_clear(vec3(q.x, g(-6.0) + 0.9, q.y - 6.0), vec3(q.x, g(5.0) + 0.9, q.y + 5.0), |_| false) })
}
/// What one bot standing at `from` makes of actor 0 at `at`; `walk` m/s sideways (to and fro over 3 m), silent.
fn watch(s: &mut Sim, m: Option<&CropMap>, from: Vec2, at: Vec2, crouch: bool, walk: f32, secs: f32) -> (bool, Option<sense::Contact>) {
    let mut e = sense::Senses::new(); let mut rng = math::Rng::new(9); let mut rays = 0; let mut ever = false; let g = |s: &Sim, q: Vec2| vec3(q.x, s.phys.ground(q.x, q.y), q.y);
    for t in 0..(secs * 10.0) as i32 { s.time += 0.1; let u = (t as f32 * 0.1 * walk) % 6.0; let (p0, p1) = (g(s, at + vec2(if u < 3.0 { u } else { 6.0 - u } - if walk > 0.0 { 1.5 } else { 0.0 }, 0.0)), g(s, from)); let a = &mut s.actors[0].mv; a.mode = MoveMode::Ground; a.pos = p0; a.crouch = crouch; a.vel = vec3(walk, 0.0, 0.0); a.grounded = true;
        s.actors[0].crouch_t = crouch as u32 as f32; let (yaw, pitch) = math::dir_to_yaw_pitch(p0 - p1); let b = &mut s.actors[1].mv; b.mode = MoveMode::Ground; b.pos = p1; b.crouch = false; b.yaw = yaw; b.pitch = pitch * 0.5; let me = s.actors[1].clone(); e.look_in(s, &me, &sense::Eyes { range: 160.0, notice: 1.0 }, m, &mut rng, &mut rays); ever |= e.get(0).is_some_and(|k| k.visible) }
    (ever, e.get(0).copied())
}
/// Hiding in a crop: same bot, same distance, 3 m of wheat between: crouched and still = not seen, standing = head and shoulders, moving = roughly where.
#[test] fn three_metres_of_wheat() {
    // the same fields with the wheat scaled, so that the rule is tested and not today's planting
    let r = &island().0; let mut w = pal_world::generate(1, r); let mut grown = |h: f32| { for o in &mut w.objects { if r.asset(o.mesh).name.starts_with("nature/crop_wheat") { o.scale = h / r.asset(o.mesh).max.y } } CropMap::new(&w, r) };
    let (mut s, _, _) = start(2, 1, true); let mut hides = vec![];
    for h in [1.2, 1.3, 1.4, 1.5] { let m = grown(h); let q = edge(&s, &m, h - 0.15, h + 0.05).expect("a wheat field"); let (at, from) = (q + vec2(0.0, 1.0 - 3.1), q + vec2(0.0, 1.0 + 4.0));
        assert!(watch(&mut s, None, from, at, true, 0.0, 6.0).0, "without the crop map he must be seen, or this proves nothing");
        let (still, k0) = watch(&mut s, Some(&m), from, at, true, 0.0, 6.0); let (stand, k1) = watch(&mut s, Some(&m), from, at, false, 0.0, 6.0); let (moving, k2) = watch(&mut s, Some(&m), from, at, true, 2.0, 12.0); let off = k2.map(|k| k.pos.distance(s.actors[0].mv.pos)); let near = watch(&mut s, Some(&m), at + vec2(0.0, 1.8), at, true, 0.0, 4.0).0;
        println!("wheat {h} m, 3 m of it, {:.1} m apart, ground {:+.2} m: crouched still seen {still} known {:?}; standing seen {stand} head {:?} body {:?}; crouched moving seen {moving} known {:?} place off by {off:.1?} m; at 1.8 m seen {near}", at.distance(from), s.phys.ground(at.x, at.y) - s.phys.ground(from.x, from.y), k0.map(|k| k.aware), k1.map(|k| k.head), k1.map(|k| k.body), k2.map(|k| k.aware));
        if h >= 1.4 { assert!(!still && k0.is_none_or(|k| k.aware < 1.0)); let k = k1.expect("standing"); assert!(stand && k.head && !k.body); let k = k2.expect("moving"); assert!(!moving && k.aware > 0.5 && k.err > 0.5 && off.is_some_and(|o| o < 6.0)); assert!(near, "at arm's length he is found") } assert!(h < 1.25 || !still, "crouched and still in {h} m of wheat, and seen"); hides.push((h, !still)) }
    println!("hides a crouched player: {hides:?}"); { // and the wheat as it is planted today
        let m = CropMap::new(&island().1, r); let q = edge(&s, &m, 1.0, 1.9).expect("a wheat field"); let (at, from) = (q + vec2(0.0, 1.0 - 3.1), q + vec2(0.0, 1.0 + 4.0)); println!("today's wheat, {:.1} m at {q:.0}: crouched still seen {}", m.height(at), watch(&mut s, Some(&m), from, at, true, 0.0, 6.0).0) }
    // no field crop hides somebody who stands, not even the tallest that is planted today; only the maze does (tests/maze.rs)
    let m = CropMap::new(&island().1, r);
    let field = |low: f32| edge(&s, &m, low, (low + 0.9).min(AiDirector::TALL_CROP));
    let tallest = (8..19).rev().map(|h| h as f32 * 0.1 - 0.05).find_map(field).expect("a crop");
    let (at, from) = (tallest + vec2(0.0, 1.0 - 3.1), tallest + vec2(0.0, 5.0));
    let (seen, k) = watch(&mut s, Some(&m), from, at, false, 0.0, 6.0);
    println!("standing in the tallest crop, {:.1} m: seen {seen}", m.height(tallest));
    assert!(seen && k.is_some_and(|k| k.head), "somebody standing is hidden by {:.1} m of crop", m.height(tallest));
}
/// A real bot with a rifle meets somebody at the edge of the wheat who ducks 6 m into it. With crops it loses him, searches the place, and finds him mostly when he moves.
#[test] fn lost_and_searched_in_wheat() {
    let r = &island().0; let mut w = pal_world::generate(1, r); for o in &mut w.objects { if r.asset(o.mesh).name.starts_with("nature/crop_wheat") { o.scale = 1.4 / r.asset(o.mesh).max.y } } let w = Arc::new(w); const N: u64 = 24;
    let trial = |seed: u64, crops: bool, moves: bool, slip: f32| -> (f32, f32, f32) { // seconds seen while hidden, seconds spent searching within 12 m, first time found again (99 = never) over 25 s
        let mut s = Sim::new(w.clone(), r, &SimConfig { seed, bots: 1, ground_start: true }); let m = CropMap::new(&w, r); let q = edge(&s, &m, 1.25, 1.45).expect("a wheat field"); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, seed); if crops { ai.set_crops(m) } ai.tune.appetite = [1.0; 8]; ai.tune.close = 1.0; ai.tune.caution = [0.0; 8];
        let g = |s: &Sim, q: Vec2| vec3(q.x, s.phys.ground(q.x, q.y) + 0.02, q.y); for (i, p, yaw) in [(0, q + vec2(0.0, 1.5), 0.0), (1, q + vec2(1.0, 5.5), 0.0)] { let p = g(&s, p); s.actors[i].mv = pal_move::MoveState::spawn(p, yaw, MoveMode::Ground); }
        s.actors[1].slots[0] = Some(Stack { item: ItemKind::AssaultRifle, rarity: Rarity::Rare, count: 1, mag: 30 }); s.actors[1].ammo = [200; 5]; s.actors[1].selected = 1; let mut inp = vec![InputFrame::default(); 2]; let (mut seen, mut near, mut found, mut hidden) = (0.0, 0.0, 99.0, f32::MAX);
        for t in 0..60 * 32 { s.storm.active = false; for i in 0..2 { s.actors[i].health = 100.0; s.actors[i].shield = 100.0 } ai.think(&s, &mut inp); let time = t as f32 * DT; let a = &s.actors[0]; let deep = q.y - a.mv.pos.z; let aside = (a.mv.pos.x - q.x).abs(); let go = time > 1.5 && deep < 6.0 && hidden == f32::MAX; let sly = !go && aside < slip && hidden == f32::MAX; if deep >= 6.0 && aside >= slip && hidden == f32::MAX { hidden = time }
            let side = moves && time > hidden + 5.0 && ((time - hidden) / 1.5) as i32 % 2 == 0; inp[0] = InputFrame { mv: if go { vec2(0.0, 1.0) } else if sly && time > 1.5 { vec2(1.0, 0.0) } else if side { vec2(if (time / 6.0) as i32 % 2 == 0 { 1.0 } else { -1.0 }, 0.0) } else { Vec2::ZERO }, crouch_pressed: time > 1.6 && !a.mv.crouch && t % 30 == 0, ..Default::default() };
            s.step(&inp); s.events.clear(); let since = time - hidden; if since > 1.0 && since < 26.0 { let v = ai.bot(1).and_then(|b| b.senses.get(0).copied()).is_some_and(|k| k.visible); if v { seen += DT; if since > 5.0 && found > 90.0 { found = since } } if s.actors[1].mv.pos.distance(s.actors[0].mv.pos) < 12.0 { near += DT } } }
        (seen, near, found) };
    let mut rate = vec![]; for (name, crops, moves, slip) in [("no crop map, still", false, false, 0.0), ("still, 6 m in", true, false, 0.0), ("moving, 6 m in", true, true, 0.0), ("6 m in, slipped 12 m aside, then still", true, false, 12.0), ("6 m in, slipped 12 m aside, moving", true, true, 12.0)] { let v: Vec<_> = (0..N).into_par_iter().map(|k| trial(k + 40, crops, moves, slip)).collect(); let avg = |f: &dyn Fn(&(f32, f32, f32)) -> f32| v.iter().map(f).sum::<f32>() / N as f32; let f = avg(&|x| (x.2 < 90.0) as u32 as f32); println!("hiding: {name}: seen {:.1} of 25 s, bot within 12 m {:.1} s, found again {:.0}%", avg(&|x| x.0), avg(&|x| x.1), f * 100.0); rate.push((avg(&|x| x.0), avg(&|x| x.1), f)) }
    assert!(rate[0].0 > 2.0 * rate[1].0, "crops make no difference: {rate:?}"); assert!(rate[1].1 > 6.0, "does not search: {rate:?}"); assert!(rate[4].2 >= rate[3].2 && rate[3].2 < 0.7, "slipping away must pay, moving must not: {rate:?}");
}
/// On sloping ground one wall may end below the head: the builder adds the upper one. Same spots with and without it, shooter 25 m away at the same height.
#[test] fn walls_cover_a_standing_bot() {
    let (r, w) = island(); let mut rng = math::Rng::new(3); let mut s = Sim::new(w.clone(), r, &SimConfig { seed: 3, bots: 1, ground_start: true }); let (mut n, mut before, mut after, mut two) = (0, 0, 0, 0);
    for _ in 0..9000 { if n == 300 { break } let q = rng.in_disc() * 700.0; let g = s.phys.ground(q.x, q.y); if g < 2.0 || s.phys.hf.normal(q.x, q.y).y < 0.9 { continue } let feet = vec3(q.x, g + 0.02, q.y); let yaw = rng.below(4) as f32 * std::f32::consts::FRAC_PI_2; let eye = feet + math::yaw_dir(yaw) * 25.0 + Vec3::Y * 1.65;
        if !s.phys.line_clear(eye, feet + Vec3::Y * 1.68, |_| false) || !s.phys.line_clear(eye, feet + Vec3::Y * 0.9, |_| false) { continue }
        s.storm.active = false; s.phase = Phase::Playing; s.actors[0].health = 100.0; let a = &mut s.actors[1]; a.alive = true; a.mv = pal_move::MoveState::spawn(feet, yaw, MoveMode::Ground); a.mv.grounded = true; a.res = [300; 3]; a.health = 100.0; let mut b = build::Builder::new(); let mut aim = aim::AimCtl::new(yaw, 0.0); b.wall(yaw); let had: std::collections::BTreeSet<u32> = s.build.pieces.keys().copied().collect();
        for _ in 0..90 { let mut c = bot::Cmd::default(); let a = s.actors[1].clone(); b.tick(&s, &a, &aim, 0.6, &mut c); if let Some((y, p)) = c.look { aim.track(y, p, c.grip, DT) } let mut inp = [InputFrame::default(); 2]; inp[1] = InputFrame { yaw: aim.yaw, pitch: aim.pitch, fire: c.fire, fire_pressed: c.press, build_piece: c.build, ..Default::default() }; s.step(&inp); s.events.clear() }
        let mut new: Vec<u32> = s.build.pieces.keys().copied().filter(|k| !had.contains(k)).collect(); new.sort_unstable(); if new.is_empty() { continue } n += 1; two += (new.len() > 1) as u32; let first = new[0]; let head = s.actors[1].mv.pos + Vec3::Y * 1.68;
        before += s.phys.line_clear(eye, head, |o| matches!(o, phys::Owner::Piece(p) if p != first)) as u32; after += s.phys.line_clear(eye, head, |_| false) as u32 }
    println!("cover: match time {:.0} s, {n} spots, head open to the shooter with the first wall only {before}, with the rule {after}; {two} needed a second wall", s.time); assert!(n >= 200 && after * 4 <= before.max(4), "{before} -> {after}");
}
/// One attack run: is the bot out of the lane or behind something after three seconds, and does somebody far beside it not care?
fn attack_run(seed: u64) -> (bool, bool) {
    let (mut s, mut ai, mut inp) = start(40 + seed, 6, true);
    ai.drive(&s, 0, false);
    let mut step = |s: &mut Sim, ai: &mut AiDirector| {
        ai.think(s, &mut inp);
        s.step(&inp);
        s.events.clear();
    };
    for _ in 0..60 {
        step(&mut s, &mut ai);
    }
    let p = s.actors[1].mv.pos;
    let heading = seed as f32 * 0.7;
    let from = p - vec3(heading.cos(), 0.0, heading.sin()) * 150.0 + Vec3::Y * 45.0;
    let dir = (p - from).normalize();
    let far = s.actors.iter().skip(2).find(|a| a.mv.pos.distance(p) > 60.0).map(|a| a.id);
    for k in 0..180 {
        ai.raid(&s, 0, from + dir * (k as f32 * DT * 30.0), dir);
        step(&mut s, &mut ai);
    }
    let plane = from + dir * 90.0;
    let feet = s.actors[1].mv.pos;
    let q = feet + Vec3::Y * 0.8 - plane;
    let off = (q - dir * q.dot(dir)).length();
    let hidden = !s.phys.line_clear(plane, feet + Vec3::Y, |_| false);
    let calm = far.is_some_and(|f| ai.bot(f).is_some_and(|b| b.raid.is_none()));
    for _ in 0..240 {
        step(&mut s, &mut ai);
    }
    assert!(ai.bot(1).is_some_and(|b| b.raid.is_none()) || !s.actors[1].alive, "seed {seed}: never goes back to its day");
    (off > 5.0 || hidden, calm)
}

/// Attack runs from the air: whoever stands in the lane has left it, or stands behind something, three seconds later.
#[test]
fn an_attack_run_clears_the_lane() {
    const SPOTS: u64 = 240;
    island();
    // built before the parallel part: a worker that builds it waits for the others, and they wait for the island
    island();
    let runs: Vec<(bool, bool)> = (0..SPOTS).into_par_iter().map(attack_run).collect();
    let left = runs.iter().filter(|r| r.0).count();
    let calm = runs.iter().filter(|r| r.1).count();
    println!("{left} of {SPOTS} out of the lane or behind something after 3 s, {calm} others calm");
    // the share was 9 of 12; more spots, not a lower share (the Director, 24 Dec 04:14)
    assert!(left * 4 >= SPOTS as usize * 3, "{left} of {SPOTS}");
}

/// Crops of 1.3 m: whoever crouches there with his gun silent is hidden from beyond 8 m, but not from near, not after a
/// shot, not standing, and not where the crop is too low.
#[test]
fn crouching_in_low_crops_hides() {
    let assets = &island().0;
    let mut world = pal_world::generate(1, assets);
    let mut grown = |tip: f32| {
        for o in &mut world.objects {
            let asset = assets.asset(o.mesh);
            if asset.name.starts_with("nature/crop") {
                o.scale = tip / asset.max.y;
            }
        }
        CropMap::new(&world, assets)
    };
    let (mut s, _, _) = start(2, 1, true);
    let (low, right) = (grown(0.8), grown(1.3));
    let field = edge(&s, &right, 0.95, 1.35).expect("a field");
    // 5 m inside the field, seen from `away` metres
    let hider = field + vec2(0.0, 1.0 - 5.0);
    let mut seen = |crops: &CropMap, away: f32, crouch: bool, quiet: bool| {
        s.actors[0].since_shot = if quiet { 100_000 } else { 0 };
        watch(&mut s, Some(crops), hider + vec2(0.0, away), hider, crouch, 0.0, 6.0).0
    };
    let cases = [
        ("crouched, 12 m", seen(&right, 12.0, true, true), false),
        ("standing, 12 m", seen(&right, 12.0, false, true), true),
        ("just fired, 12 m", seen(&right, 12.0, true, false), true),
        ("crouched in 0.8 m, 12 m", seen(&low, 12.0, true, true), true),
    ];
    println!("crop 1.3 m (map {:.1} m), seen: {cases:?}", right.height(hider));
    for (what, seen, wanted) in cases {
        assert_eq!(seen, wanted, "{what}");
    }
}
