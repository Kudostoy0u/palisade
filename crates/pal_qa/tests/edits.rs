//! BLD-23: a player builds a wall in front of himself with one click and presses Edit. Does the wall open for editing? 400 fixed places on the real island, looking level and 20 degrees down.
#![cfg(feature = "world")]
use pal_core::phys::Owner;
use pal_core::*;
use pal_qa::*;
use pal_sim::*;

struct Try { at: Vec3, yaw: f32, built: bool, level: bool, down: bool, /// top of the wall above the eye, metres; negative: he looks over it
    over: f32, /// what the level look meets first within 8 m
    first: String }

#[test] #[ignore] fn a_new_wall_can_be_edited() {
    let (w, reg) = real_world(); let mut spots = vec![]; let mut r = math::Rng::new(23);
    { let s = Sim::new(w.clone(), reg, &SimConfig { seed: 1, bots: 1, ground_start: true });
      while spots.len() < 400 { let (x, z, yaw) = (r.range(-900.0, 900.0), r.range(-900.0, 900.0), r.range(-3.1, 3.1)); let g = |x: f32, z: f32| s.phys.ground(x, z); let slope = vec2(g(x + 1.0, z) - g(x - 1.0, z), g(x, z + 1.0) - g(x, z - 1.0)).length() * 0.5; let p = vec3(x, g(x, z), z);
        // open ground, like the script's `spot open`: nothing solid within 6 m
        if p.y < 0.5 || slope > 0.35 || s.phys.overlap_owners(p - vec3(6.0, 0.5, 6.0), p + vec3(6.0, 4.0, 6.0)).into_iter().any(|o| matches!(o, Owner::Object(_))) { continue } spots.push((p, yaw)) } }
    let tries: Vec<Try> = seeds(0..40, |k| { let mut s = Sim::new(w.clone(), reg, &SimConfig { seed: 1, bots: 1, ground_start: true }); let mut out = vec![];
        for &(p, yaw) in &spots[k as usize * 10..k as usize * 10 + 10] { let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(p, yaw, MoveMode::Ground); a.mv.grounded = true; a.res = [300; 3]; a.health = 100.0; a.edit = None; a.build_piece = None;
            let run = |s: &mut Sim, n: usize, pitch: f32, f: &dyn Fn(usize, &mut InputFrame)| for t in 0..n { let mut i: Vec<InputFrame> = s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }).collect(); i[0].yaw = yaw; i[0].pitch = pitch; f(t, &mut i[0]); s.step(&i); s.actors[0].health = 100.0; };
            let before = s.build.pieces.len(); run(&mut s, 30, 0.0, &|_, _| {}); run(&mut s, 12, 0.0, &|t, i| if t == 0 { i.build_piece = Some(PieceKind::Wall) }); run(&mut s, 72, 0.0, &|t, i| { i.fire = t < 3; i.fire_pressed = t == 0 }); let built = s.build.pieces.len() == before + 1;
            let eye = s.actors[0].mv.eye(); let mut best = (f32::MAX, -9.0f32); for q in s.build.pieces.values() { let c = vec3((q.key.cell.x as f32 + 0.5) * GRID, eye.y, (q.key.cell.z as f32 + 0.5) * GRID); let d = c.distance(eye); let top = (q.key.cell.y + 1) as f32 * GRID_H - eye.y; if (d, top) < best { best = (d, top) } }
            let d = vec3(-yaw.sin(), 0.0, -yaw.cos()); let first = s.phys.raycast(eye, d, 8.0, |_| false).map_or("nothing".to_string(), |h| format!("{:?} at {:.1} m", h.owner, h.t));
            run(&mut s, 8, 0.0, &|t, i| i.edit_pressed = t == 0); let level = s.actors[0].edit.is_some(); if level { run(&mut s, 8, 0.0, &|t, i| i.edit_pressed = t == 0) }
            run(&mut s, 20, -0.35, &|_, _| {}); run(&mut s, 8, -0.35, &|t, i| i.edit_pressed = t == 0); let down = s.actors[0].edit.is_some(); if down { run(&mut s, 8, -0.35, &|t, i| i.edit_pressed = t == 0) }
            out.push(Try { at: p, yaw, built, level, down, over: best.1, first }) } out }).into_iter().flatten().collect();
    let n = tries.iter().filter(|t| t.built).count(); let of = |f: &dyn Fn(&Try) -> bool| tries.iter().filter(|t| t.built && f(t)).count(); let pc = |a: usize| 100.0 * a as f32 / n.max(1) as f32;
    println!("BLD-23 {n} of {} walls built with one click", tries.len()); println!("  Edit opens, looking level: {} ({:.1} %), 20 degrees down: {} ({:.1} %), neither: {}", of(&|t| t.level), pc(of(&|t| t.level)), of(&|t| t.down), pc(of(&|t| t.down)), of(&|t| !t.level && !t.down));
    println!("  he looks over the top of the wall: {}, of these level Edit opens {}; looks at the wall: {}, of these level Edit opens {}", of(&|t| t.over < 0.0), of(&|t| t.over < 0.0 && t.level), of(&|t| t.over >= 0.0), of(&|t| t.over >= 0.0 && t.level));
    for t in tries.iter().filter(|t| t.built && !(t.level && t.down)).take(24) { println!("  {:.1} yaw {:.2}: level {}, down {}, top {:+.2} m from the eye, first in the way: {}", t.at, t.yaw, t.level, t.down, t.over, t.first) }
    // limits: 400 of 400 both ways on 24 Dec 07:13; before the repair (QA-077) 361 and 317. Two places are left for an island that changes under the fixed spots, QA yes
    let mut c = Checks::new();
    c.ok("BLD-23", "one click builds the wall", n >= 398, format!("{n} of 400"));
    c.ok("BLD-23", "Edit opens the new wall, looking level", of(&|t| t.level) >= 398, format!("{} of {n}", of(&|t| t.level)));
    c.ok("BLD-23", "Edit opens the new wall, looking 20 degrees down", of(&|t| t.down) >= 398, format!("{} of {n}", of(&|t| t.down)));
    c.done();
}
