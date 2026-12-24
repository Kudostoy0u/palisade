//! Presses use at both ends of every cargo line, from every side somebody can stand on, with pickaxe, gun and building plan in hand. Everybody must hang on the line within half a second.
//! `cargo run --release -p pal_sandbox --example grips [match seed] [world seed, 1]`
use glam::*;
use pal_core::*;
use pal_sandbox::*;
use pal_sim::*;
use std::sync::Arc;

fn main() {
    let arg = |k, d| std::env::args().nth(k).and_then(|s| s.parse().ok()).unwrap_or(d); let (seed, world): (u64, u64) = (arg(1, 7), arg(2, 1)); let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_build::register(&mut r); pal_world::register(&mut r); pal_sandbox::register(&mut r); let w = Arc::new(pal_world::generate(world, &r));
    let mut s = Sim::new(w, &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.phase = Phase::Playing; let mut sb = Sandbox::new(&mut s, &r, seed); s.actors[0].bot = false; s.actors[1].mv = pal_move::MoveState::spawn(vec3(0.0, s.phys.ground(0.0, 0.0), 0.0), 0.0, MoveMode::Ground); s.actors[0].res = [100; 3];
    let hands = ["pickaxe", "gun", "building plan"]; let looks = ["at the strap", "at the post", "along the line"]; let mut sum = [[(0, 0, 0); 3]; 3]; let mut bad = vec![]; let mut slow = 0; let mut places = 0;
    for k in 0..sb.lines.lines.len() { for end in 0..2 { let l = &sb.lines.lines[k]; let (here, there) = if end == 0 { (l.a, l.b) } else { (l.b, l.a) }; let len = l.len; let strap = l.at(if end == 0 { 0.9 } else { len - 0.9 }); let mut stood = 0;
        for a in 0..16 { for d in [0.7f32, 1.2, 1.7] { let q = here + Quat::from_rotation_y(a as f32 * 0.3927) * Vec3::NEG_Z * d; let Some(f) = s.phys.raycast(q + Vec3::Y * 1.2, Vec3::NEG_Y, 2.4, |_| false) else { continue }; if (f.pos.y - here.y).abs() > 0.7 { continue }
            let mut c = vec![]; s.phys.capsule_contacts(f.pos + Vec3::Y * 0.6, f.pos + Vec3::Y * 1.4, 0.36, &mut c, |o| o == phys::Owner::Terrain); if !c.is_empty() { continue } stood += 1; places += 1;
            for (h, hand) in hands.iter().enumerate() { for (v, look) in looks.iter().enumerate() {
                let to = match v { 0 => strap, 1 => here, _ => there }; let yaw = math::dir_to_yaw_pitch((to - f.pos).with_y(0.0).normalize_or(Vec3::X)).0; let me = &mut s.actors[0]; me.mv = pal_move::MoveState::spawn(f.pos + Vec3::Y * 0.02, yaw, MoveMode::Ground); me.health = 100.0; me.alive = true; me.slots = [None; 5]; me.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1)); me.build_piece = None; me.edit = None;
                for t in 0..36 { step(&mut s, &mut sb, InputFrame { yaw, select_slot: (t == 0).then_some((h == 1) as u8), build_piece: (t == 30 && h == 2).then_some(PieceKind::Wall), ..Default::default() }) }
                let offer = s.actors[0].offer.is_some_and(|o| o.title == "Cargo line"); let other = s.actors[0].interact.is_some() && !offer; let m = &mut sum[h][v]; m.0 += 1; m.1 += offer as u32; let at = s.actors[0].mv.pos;
                step(&mut s, &mut sb, InputFrame { yaw, use_pressed: true, use_held: true, ..Default::default() }); let mut t = 1; while sb.ride(0).is_none() && t < 30 { step(&mut s, &mut sb, InputFrame { yaw, use_held: t < 6, ..Default::default() }); t += 1 }
                if sb.ride(0).is_some() { m.2 += 1; slow = slow.max(t); step(&mut s, &mut sb, InputFrame { yaw, jump: true, jump_pressed: true, ..Default::default() }) } else { bad.push(format!("line {k} end {} {hand}, looking {look}: {:.1?} from the post, prompt {offer}, something else in reach {other}, build {:?}", ["a", "b"][end], at - here, s.actors[0].build_piece)) }
                let mut n = 0; while sb.ride(0).is_some() && n < 30 { step(&mut s, &mut sb, InputFrame { yaw, ..Default::default() }); n += 1 }
            } } } }
        if stood == 0 { bad.push(format!("line {k} end {}: nowhere to stand", ["a", "b"][end])) } } }
    for (h, hand) in hands.iter().enumerate() { for (v, look) in looks.iter().enumerate() { let m = sum[h][v]; println!("{hand}, looking {look}: {} tries, {} with the prompt, {} hang on the line", m.0, m.1, m.2) } }
    println!("{places} places, slowest grip {slow} ticks, {} failures", bad.len()); for b in bad.iter().step_by((bad.len() / 40).max(1)) { println!("FAIL {b}") }
}
fn step(s: &mut Sim, sb: &mut Sandbox, i: InputFrame) { let mut v = [i, InputFrame::default()]; sb.claim(0); sb.before(s, &mut v); s.step(&v); sb.after(s); s.events.clear(); sb.changed.clear() }
