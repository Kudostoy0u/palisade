use super::*;
use pal_core::math::*;
const DT: f32 = 1.0 / 60.0;

fn flat() -> PhysWorld { PhysWorld::new(HeightField::flat(129, 4.0, 0.0)) }
fn boxy(w: &mut PhysWorld, c: Vec3, size: Vec3, id: u32) -> ColliderId { w.add(&Shape::boxy(Vec3::ZERO, size), c, Quat::IDENTITY, 1.0, Owner::Piece(id)) }
/// Build ramp climbing 4 m over 5 m towards -Z; `p` = middle of the low edge, 0.2 m slab whose TOP plane runs corner to corner.
fn ramp(w: &mut PhysWorld, p: Vec3, id: u32) -> ColliderId { let a = (4.0f32 / 5.0).atan(); let q = Quat::from_rotation_x(a); let l = 41f32.sqrt(); let mid = p + vec3(0.0, 2.0, -2.5); w.add(&Shape::boxy(Vec3::ZERO, vec3(5.0, 0.2, l)), mid - q * Vec3::Y * 0.1, q, 1.0, Owner::Piece(id)) }
fn floor(w: &mut PhysWorld, p: Vec3, id: u32) -> ColliderId { boxy(w, p + vec3(0.0, -0.1, -2.5), vec3(5.0, 0.2, 5.0), id) }
struct T { s: MoveState, i: InputFrame, m: MoveMods, ev: Vec<MoveEvent> }
impl T {
    fn new(p: Vec3) -> T { T { s: MoveState::spawn(p, 0.0, MoveMode::Ground), i: InputFrame::default(), m: MoveMods::default(), ev: vec![] } }
    fn go(mv: Vec2, p: Vec3) -> T { let mut t = T::new(p); t.i.mv = mv; t }
    fn tick(&mut self, w: &PhysWorld) { step(&mut self.s, &self.i, w, &self.m, DT, &mut self.ev); self.i.jump_pressed = false; self.i.crouch_pressed = false; assert!(self.s.pos.is_finite() && self.s.vel.is_finite()) }
    fn run(&mut self, w: &PhysWorld, n: usize) { for _ in 0..n { self.tick(w) } }
    fn hs(&self) -> f32 { vec2(self.s.vel.x, self.s.vel.z).length() }
}
/// Deepest overlap of the wall capsule with anything.
fn pen(w: &PhysWorld, s: &MoveState) -> f32 { let lift = if s.grounded { STEP_UP } else { 0.3 }; let a = s.pos + Vec3::Y * (lift + RADIUS); let b = s.pos + Vec3::Y * (s.height() - RADIUS).max(lift + RADIUS); let mut c = vec![]; w.capsule_contacts(a, b, RADIUS, &mut c, |_| false); c.iter().map(|c| c.depth).fold(0.0, f32::max) }

#[test] fn starts_and_stops_fast() {
    let w = flat(); let mut t = T::new(Vec3::ZERO); t.run(&w, 5); assert!(t.s.grounded);
    for (sprint, top) in [(false, RUN), (true, SPRINT)] {
        t.i.mv = Vec2::Y; t.i.sprint = sprint; let mut n = 0; while t.hs() < top * 0.99 { t.tick(&w); n += 1; assert!(n < 20) } let up = n as f32 * DT; assert!((0.06..=0.12).contains(&up), "start {up}");
        t.run(&w, 30); assert!((t.hs() - top).abs() < 0.01 && t.s.sprinting == sprint); t.i.mv = Vec2::ZERO; n = 0; while t.hs() > 0.01 { t.tick(&w); n += 1; assert!(n < 20) } let down = n as f32 * DT; assert!((0.05..=0.11).contains(&down), "stop {down}"); println!("{top}: start {up:.3}s stop {down:.3}s");
    }
    t.i.sprint = false; t.i.mv = Vec2::X; t.run(&w, 30); assert!((t.hs() - RUN * 0.95).abs() < 0.01); t.i.mv = -Vec2::X; let mut n = 0; while t.s.vel.x > -RUN * 0.94 { t.tick(&w); n += 1 } println!("strafe reversal {:.3}s", n as f32 * DT); assert!(n <= 11);
}
#[test] fn speeds_by_direction_and_stance() {
    let w = flat(); let top = |mv: Vec2, sprint: bool, crouch: bool, ads: f32| { let mut t = T::go(mv, Vec3::ZERO); t.i.sprint = sprint; t.m.ads = ads; t.i.crouch_pressed = crouch; t.run(&w, 60); t.hs() };
    assert!((top(-Vec2::Y, false, false, 0.) - RUN * 0.9).abs() < 0.01); assert!((top(-Vec2::Y, true, false, 0.) - RUN * 0.9).abs() < 0.01); assert!((top(vec2(1., 1.), true, false, 0.) - SPRINT).abs() < 0.01); assert!(top(Vec2::X, true, false, 0.) < RUN);
    assert!((top(Vec2::Y, false, true, 0.) - CROUCH).abs() < 0.01); assert!((top(Vec2::Y, true, false, 1.) - RUN * 0.75).abs() < 0.01); assert!((top(vec2(0., 0.5), false, false, 0.) - RUN * 0.5).abs() < 0.01);
}
#[test] fn jump_apex_buffer_coyote() {
    let w = flat(); let apex = |mv: Vec2, sprint: bool| { let mut t = T::go(mv, Vec3::ZERO); t.i.sprint = sprint; t.run(&w, 30); t.i.jump_pressed = true; let (mut top, mut n) = (0f32, 0); loop { t.tick(&w); n += 1; top = top.max(t.s.pos.y); if t.s.grounded { break } } (top, n as f32 * DT, t) };
    let (a, air, t) = apex(Vec2::ZERO, false); let (b, _, u) = apex(Vec2::Y, true); println!("apex {a:.3} (sprint {b:.3}) air {air:.3}s"); assert!((a - JUMP_APEX).abs() < 0.03 && (a - b).abs() < 0.001); assert!(t.ev.contains(&MoveEvent::Jumped)); assert!((u.hs() - SPRINT).abs() < 0.05);
    // buffered press shortly before landing
    let mut t = T::new(Vec3::ZERO); t.run(&w, 5); t.i.jump_pressed = true; t.run(&w, 36); assert!(!t.s.grounded); t.i.jump_pressed = true; t.run(&w, 8); assert_eq!(t.ev.iter().filter(|e| **e == MoveEvent::Jumped).count(), 2);
    // coyote
    let mut w = flat(); boxy(&mut w, vec3(0., 1.5, 0.), vec3(4., 3., 4.), 1); let mut t = T::go(Vec2::Y, vec3(0., 3., 0.)); let mut n = 0; while t.s.grounded || t.s.air_time == 0.0 || n < 5 { t.tick(&w); n += 1 } t.run(&w, 3); t.i.jump_pressed = true; t.tick(&w); assert!(t.s.vel.y > 7.0); t.run(&w, 2); t.i.jump_pressed = true; t.tick(&w); assert!(t.s.vel.y < 8.0, "no double jump");
    let mut t = T::go(Vec2::Y, vec3(0., 3., 0.)); let mut n = 0; while t.s.grounded || n < 5 { t.tick(&w); n += 1 } t.run(&w, 8); t.i.jump_pressed = true; t.tick(&w); assert!(t.s.vel.y < 0.0, "too late");
}
#[test] fn hopping_never_gains_speed() {
    let w = flat(); let mut t = T::go(vec2(0.7, 0.7), Vec3::ZERO); t.i.sprint = true; let mut r = Rng::new(3); let mut top = 0f32;
    for k in 0..3000 { if k % 5 == 0 { t.i.jump_pressed = true } if k % 40 == 0 { t.i.mv = vec2(r.range(-1., 1.), r.range(-1., 1.)) * 3.0 } t.i.yaw += 0.05; if vec2(t.s.pos.x, t.s.pos.z).length() > 150. { t.s.pos = Vec3::ZERO } t.tick(&w); top = top.max(t.hs()) } println!("bhop max {top:.3}"); assert!(top <= SPRINT + 0.01);
}
#[test] fn ramp_chain_full_speed() {
    let mut w = flat(); ramp(&mut w, Vec3::ZERO, 1); floor(&mut w, vec3(0., 4., -5.), 2); ramp(&mut w, vec3(0., 4., -10.), 3); ramp(&mut w, vec3(0., 8., -15.), 4); floor(&mut w, vec3(0., 12., -20.), 5);
    for (sprint, top) in [(false, RUN), (true, SPRINT)] {
        let mut t = T::go(Vec2::Y, vec3(0.4, 0., 4.)); t.i.sprint = sprint; t.run(&w, 20); let (mut lo, mut vis, mut pv, mut acc, mut off, mut air) = (99f32, t.s.visual_pos().y, 0f32, 0f32, 0f32, 0);
        while t.s.pos.z > -24. { let z0 = t.s.pos.z; t.tick(&w); lo = lo.min((z0 - t.s.pos.z) / DT); let v = (t.s.visual_pos().y - vis) / DT; vis = t.s.visual_pos().y; if t.s.pos.z < 3.5 { acc = acc.max((v - pv).abs() / DT) } pv = v; off = off.max(t.s.step_offset.abs()); if !t.s.grounded { air += 1 }
            let z = -t.s.pos.z; let want = if z < 0. { 0. } else if z < 5. { z * 0.8 } else if z < 10. { 4. } else if z < 20. { 4. + (z - 10.) * 0.8 } else { 12. }; assert!((t.s.pos.y - want).abs() < 0.03, "z {z} y {} want {want}", t.s.pos.y); }
        println!("ramps at {top}: min horizontal speed {lo:.2}, airborne ticks {air}, visual accel {acc:.0}, max offset {off:.3}"); assert!(lo > top * 0.995 && air == 0 && acc < 260. && off < 0.16);
        // and back down without hopping
        t.i.mv = -Vec2::Y; t.i.sprint = false; t.i.yaw = 0.0; let mut air = 0; while t.s.pos.z < 3. { t.tick(&w); if !t.s.grounded { air += 1 } } assert_eq!(air, 0, "bounced"); assert!(t.s.pos.y.abs() < 1e-3);
    }
}
#[test] fn stairs_and_steps() {
    let mut w = flat(); for k in 0..12 { boxy(&mut w, vec3(0., 0.125 * (k + 1) as f32, -1.0 - 0.3 * k as f32 - 2.), vec3(3., 0.25 * (k + 1) as f32, 4.0), k); }
    let mut t = T::go(Vec2::Y, vec3(0., 0., 4.)); t.run(&w, 20); let (mut y, mut pv, mut acc, mut lo, mut raw, mut off) = (t.s.visual_pos().y, 0f32, 0f32, 99f32, 0f32, 0f32); let mut py = t.s.pos.y; let mut rv = 0f32;
    while t.s.pos.y < 2.99 { t.tick(&w); lo = lo.min(t.hs()); let v = (t.s.visual_pos().y - y) / DT; y = t.s.visual_pos().y; acc = acc.max((v - pv).abs() / DT); pv = v; let q = (t.s.pos.y - py) / DT; py = t.s.pos.y; raw = raw.max((q - rv).abs() / DT); rv = q; off = off.max(t.s.step_offset.abs()) }
    println!("stairs 0.25/0.30 at run: visual vertical accel max {acc:.0} m/s2 (unsmoothed {raw:.0}), offset max {off:.2}, min speed {lo:.2}"); assert!(acc < 220. && lo > RUN * 0.99 && off < 0.6);
    // 0.5 is a step, 0.6 is a wall
    let mut w = flat(); boxy(&mut w, vec3(0., 0.245, -4.), vec3(6., 0.49, 4.), 1); boxy(&mut w, vec3(20., 0.3, -4.), vec3(6., 0.6, 4.), 2);
    let mut t = T::go(Vec2::Y, vec3(0., 0., 0.)); t.run(&w, 30); assert!((t.s.pos.y - 0.49).abs() < 1e-3); let mut t = T::go(Vec2::Y, vec3(20., 0., 0.)); t.run(&w, 60); assert!(t.s.pos.y < 0.01 && t.s.pos.z > -2.0 + 0.1, "{:?}", t.s.pos);
}
#[test] fn walls_slide_and_never_tunnel() {
    let mut w = flat(); boxy(&mut w, vec3(0., 2., -5.), vec3(60., 4., 0.2), 1);
    let mut t = T::go(Vec2::Y, Vec3::ZERO); t.i.yaw = 0.7; t.i.sprint = true; t.run(&w, 90); assert!((t.s.pos.z - (-4.9 + RADIUS)).abs() < 0.01, "{:?}", t.s.pos); let v = t.hs(); println!("slide speed at 40 deg to wall {v:.2}"); assert!((v - SPRINT * 0.7f32.sin()).abs() < 0.2);
    for sp in [20., 50., 80.] { let mut t = T::new(vec3(0., 0.5, 0.)); t.s.vel = vec3(3., 0., -sp); t.run(&w, 60); assert!(t.s.pos.z > -4.9, "tunnelled at {sp}") }
    // falling at terminal speed onto a thin floor
    let mut w = flat(); floor(&mut w, vec3(0., 8., 2.5), 1); let mut t = T::new(vec3(0., 60., 0.)); t.s.vel.y = -49.; t.run(&w, 120); assert!((t.s.pos.y - 8.).abs() < 1e-3);
    // jump under a low ceiling
    let mut w = flat(); boxy(&mut w, vec3(0., 2.3, 0.), vec3(5., 0.2, 5.), 1); let mut t = T::new(Vec3::ZERO); t.run(&w, 3); t.i.jump_pressed = true; let mut top = 0f32; for _ in 0..60 { t.tick(&w); top = top.max(t.s.pos.y) } assert!(top + HEIGHT < 2.21 && top > 0.3 && t.s.grounded);
    // straight up through a floor built overhead is impossible
    let mut w = flat(); floor(&mut w, vec3(0., 3., 2.5), 1); let mut t = T::new(Vec3::ZERO); for k in 0..300 { t.i.jump_pressed = k % 3 == 0; t.tick(&w); assert!(t.s.pos.y < 1.1) }
}
#[test] fn crouch_and_clearance() {
    let mut w = flat(); boxy(&mut w, vec3(0., 2.4, -5.), vec3(8., 2., 6.), 1); let mut t = T::go(Vec2::Y, Vec3::ZERO); t.run(&w, 60); assert!(t.s.pos.z > -2.0 + 0.1, "stopped by low ceiling: {:?}", t.s.pos);
    t.i.crouch_pressed = true; t.run(&w, 40); assert!(t.s.crouch && t.s.pos.z < -2.5); t.i.mv = Vec2::ZERO; t.i.crouch_pressed = true; t.run(&w, 10); assert!(t.s.crouch, "no room to stand"); t.i.jump_pressed = true; t.run(&w, 3); assert!(t.s.grounded); t.i.mv = Vec2::Y; t.run(&w, 150); assert!(!t.s.crouch && t.s.pos.z < -8.0, "stands up on leaving");
}
#[test] fn built_on_top_of_player() {
    // ramp through the player: lifted on top, smoothly
    for z in [-1.0f32, -2.5, -3.5] { let mut w = flat(); let mut t = T::new(vec3(0., 0., z)); t.run(&w, 5); ramp(&mut w, Vec3::ZERO, 1); let y = -z * 0.8; let v0 = t.s.visual_pos().y; t.tick(&w); assert!((t.s.visual_pos().y - v0).abs() < 0.3, "pop"); t.run(&w, 60); if y < 2.0 { assert!((t.s.pos.y - y).abs() < 0.02 && t.s.grounded, "z {z}: {:?}", t.s.pos) } else { assert!(pen(&w, &t.s) < 0.02, "z {z} pen {}", pen(&w, &t.s)) } assert!(t.s.step_offset.abs() < 0.01) }
    // floor at waist height while jumping
    let mut w = flat(); let mut t = T::new(vec3(0., 0., 0.)); t.run(&w, 5); floor(&mut w, vec3(0., 1.2, 2.5), 1); t.run(&w, 30); assert!((t.s.pos.y - 1.2).abs() < 1e-3);
    // wall through the player: eased out sideways, no launch
    let mut w = flat(); let mut t = T::new(vec3(0., 0., 0.05)); t.run(&w, 5); boxy(&mut w, vec3(0., 2., 0.), vec3(5., 4., 0.2), 1); let mut most = 0f32; for _ in 0..20 { let p = t.s.pos; t.tick(&w); most = most.max((t.s.pos - p).length()) } println!("wall eject: max {most:.3} m/tick"); assert!(most < 0.16 && pen(&w, &t.s) < 0.01 && (t.s.pos.z - 0.48).abs() < 0.01, "{:?}", t.s.pos);
}
#[test] fn fall_and_footsteps() {
    let mut w = flat(); boxy(&mut w, vec3(0., 6., 0.), vec3(4., 12., 4.), 1); let mut t = T::go(Vec2::Y, vec3(0., 12., 0.)); t.run(&w, 180); let l = t.ev.iter().filter_map(|e| if let MoveEvent::Landed { speed, fall_height } = e { Some((*speed, *fall_height)) } else { None }).last().unwrap(); println!("fall 12 m: {l:?}, damage {:.0}", fall_damage(l.1)); assert!((l.1 - 12.).abs() < 0.05 && (l.0 - 24.).abs() < 0.6);
    let w = flat(); let mut t = T::go(Vec2::Y, Vec3::ZERO); t.run(&w, 600); let n = t.ev.iter().filter(|e| matches!(e, MoveEvent::Footstep { .. })).count(); assert!((26..=30).contains(&n), "{n} steps in 10 s");
}
fn hills(f: impl Fn(f32, f32) -> f32) -> PhysWorld { let n = 257; let s = 2.0; let o = -256.0; PhysWorld::new(HeightField { n, spacing: s, origin: vec2(o, o), h: (0..n * n).map(|k| f(o + (k % n) as f32 * s, o + (k / n) as f32 * s)).collect() }) }
#[test] fn slopes_steep_and_walkable() {
    let w = hills(|_, z| (-z).max(0.0) * 1.0); let mut t = T::go(Vec2::Y, vec3(0., 0., 3.)); t.run(&w, 180); assert!(t.s.pos.y > 10. && t.s.grounded, "45 deg is walkable: {:?}", t.s.pos);
    let w = hills(|_, z| (-z).max(0.0) * 1.6); let mut t = T::go(Vec2::Y, vec3(0., 0., 3.)); for k in 0..600 { t.i.jump_pressed = k % 7 == 0; t.tick(&w) } println!("58 deg climbed to {:.2}", t.s.pos.y); assert!(t.s.pos.y < 3.1);
    let mut t = T::new(vec3(0., 81., -50.)); let mut top = 0f32; for _ in 0..900 { t.tick(&w); top = top.max(t.s.vel.length()) } assert!(t.s.grounded && t.s.pos.y < 1.7, "{:?}", t.s.pos); let worst = t.ev.iter().filter_map(|e| if let MoveEvent::Landed { fall_height, .. } = e { Some(*fall_height) } else { None }).fold(0f32, f32::max); println!("slide top speed {top:.1}, fall height reported {worst:.1}"); assert!(worst < 10. && top < 14.);
    // run over bumpy ground: never airborne
    let w = hills(|x, z| fbm2(vec2(x, z) * 0.03, 3, 5) * 8.0 + 12.0); let mut t = T::go(Vec2::Y, vec3(0., 14., 0.)); t.i.sprint = true; t.run(&w, 60); let mut air = 0; for k in 0..1500 { t.i.yaw = k as f32 * 0.004; t.tick(&w); if !t.s.grounded { air += 1 } } println!("bumpy sprint airborne ticks {air}/1500"); assert!(air < 5);
}
#[test] fn sea_and_world_edge() {
    let w = hills(|_, z| z.clamp(-60., 60.) * 0.12 + 0.5); let mut t = T::go(Vec2::Y, vec3(0., 3., 10.)); t.run(&w, 30); let dry = t.hs(); while t.s.wade < 0.8 { t.tick(&w) } let wade = t.hs(); while !t.s.swimming { t.tick(&w) } t.run(&w, 60); let swim = t.hs(); t.run(&w, 1500); let deep = t.hs(); println!("dry {dry:.2} wade {wade:.2} swim {swim:.2} deep {deep:.2}"); assert!(dry > wade && wade > swim && swim > deep && deep > 1.5 && (t.s.pos.y + SWIM_DEPTH).abs() < 0.01);
    let w = flat(); let mut t = T::go(Vec2::Y, vec3(0., 0., -1000.)); t.run(&w, 600); assert!(t.s.pos.z >= -WORLD_HALF + 1.9 && t.s.vel.z.abs() < 1e-3);
}
#[test] fn drop_glide_land() {
    let mut w = flat(); boxy(&mut w, vec3(0., 5., 0.), vec3(20., 10., 20.), 7); let mut t = T::new(vec3(0., 400., 0.)); t.s.mode = MoveMode::Transport; t.tick(&w); assert_eq!(t.s.pos.y, 400.); t.s.drop_from_transport(vec3(30., 0., 0.)); t.i.mv = -Vec2::Y; t.run(&w, 240); let spread = -t.s.vel.y; assert!((spread - 28.).abs() < 0.3);
    let mut u = T::go(Vec2::Y, vec3(0., 900., 0.)); u.s.mode = MoveMode::Skydive; u.i.pitch = -1.4; u.run(&w, 240); println!("spread {spread:.1} dive {:.1} dive fwd {:.1}", -u.s.vel.y, u.hs()); assert!((-u.s.vel.y - 50.).abs() < 0.5);
    u.i.pitch = 0.; u.i.jump_pressed = true; u.run(&w, 90); assert_eq!(u.s.mode, MoveMode::Glide); println!("glide fwd {:.1} sink {:.1}", u.hs(), -u.s.vel.y); assert!((u.hs() - 16.).abs() < 0.5 && (u.s.vel.y + 7.).abs() < 0.1); u.i.jump_pressed = true; u.tick(&w); assert_eq!(u.s.mode, MoveMode::Skydive);
    t.i.mv = Vec2::ZERO; t.s.pos.x = 0.; t.s.pos.z = 5.; t.s.vel = vec3(0., -28., 0.); let mut open = 0.; while t.s.mode != MoveMode::Ground { t.tick(&w); if open == 0. && t.s.mode == MoveMode::Glide { open = t.s.pos.y; t.i.mv = vec2(0., -0.5); t.s.vel.x = 0.; t.s.vel.z = 0. } if t.s.mode == MoveMode::Glide && t.s.pos.y < 60. { t.i.jump_pressed = true } } println!("auto-open at {open:.1}"); assert!((79.0..=80.5).contains(&open) && t.s.grounded && (t.s.pos.y - 10.).abs() < 0.01, "{:?}", t.s.pos);
    let n = |e: MoveEvent| t.ev.iter().filter(|x| **x == e).count(); assert!(n(MoveEvent::GliderOpened) == 1 && n(MoveEvent::GliderClosed) == 1); assert!(t.ev.iter().any(|e| matches!(e, MoveEvent::Landed { fall_height, .. } if *fall_height == 0.0)));
}

/// Random clutter like a chaotic build fight.
fn arena(seed: u64) -> PhysWorld {
    let mut r = Rng::new(seed); let mut w = hills(|x, z| { let e = (vec2(x, z).abs().max_element() - 24.0).max(0.0); fbm2(vec2(x, z) * 0.05, 3, seed as u32) * 3.0 + 6.0 + e * 0.4 }); let mut id = 0;
    for _ in 0..90 { id += 1; let p = vec3(r.range(-22., 22.), 0.0, r.range(-22., 22.)); let g = w.ground(p.x, p.z); let q = Quat::from_rotation_y(r.below(8) as f32 * 0.785);
        match r.below(8) { 0 | 1 => { w.add(&Shape::boxy(vec3(0., 2., 0.), vec3(5., 4., 0.2)), p + Vec3::Y * g, q, 1.0, Owner::Piece(id)); } 2 => { let a = (0.8f32).atan(); w.add(&Shape::boxy(Vec3::ZERO, vec3(5., 0.2, 6.4)), p + Vec3::Y * (g + 1.9), q * Quat::from_rotation_x(a), 1.0, Owner::Piece(id)); }
            3 => { w.add(&Shape::boxy(Vec3::ZERO, vec3(5., 0.2, 5.)), p + Vec3::Y * (g + r.range(0.5, 5.)), q, 1.0, Owner::Piece(id)); } 4 => { w.add(&Shape::boxy(vec3(0., 0.4, 0.), vec3(r.range(0.5, 2.), r.range(0.3, 2.), r.range(0.5, 2.))), p + Vec3::Y * g, Quat::from_euler(EulerRot::YXZ, r.range(0., 6.), r.range(-0.5, 0.5), r.range(-0.5, 0.5)), 1.0, Owner::Object(id)); }
            5 => { w.add(&Shape::Cyl { c: Vec3::ZERO, r: r.range(0.1, 0.8), h: r.range(0.5, 6.) }, p + Vec3::Y * (g - 0.2), Quat::IDENTITY, 1.0, Owner::Object(id)); } 6 => { w.add(&Shape::Sphere { c: Vec3::ZERO, r: r.range(0.3, 2.) }, p + Vec3::Y * g, Quat::IDENTITY, 1.0, Owner::Object(id)); }
            _ => { for k in 0..5 { w.add(&Shape::boxy(vec3(0., 0.15 * (k + 1) as f32, 0.35 * k as f32), vec3(2., 0.3 * (k + 1) as f32, 0.35)), p + Vec3::Y * g, q, 1.0, Owner::Prop(id)); } } } }
    w
}
/// Free spot in an arena.
fn spawn_in(w: &PhysWorld, r: &mut Rng) -> MoveState { loop { let p = vec3(r.range(-20., 20.), 0., r.range(-20., 20.)); let s = MoveState::spawn(p + Vec3::Y * (w.ground(p.x, p.z) + r.range(0.1, 7.)), 0.0, MoveMode::Ground); let mut n = vec![]; w.gather(s.pos - Vec3::ONE, s.pos + vec3(1., 3., 1.), &mut n); if !n.iter().any(|c| capsule_shape(&c.shape, s.pos + Vec3::Y * 0.38, s.pos + Vec3::Y * 1.5, 0.4).is_some()) { return s } } }
/// Does the body axis pass through the primitive between two ticks (= tunnelled)?
fn crossed(w: &PhysWorld, a: Vec3, b: Vec3, height: f32) -> bool { let d = b - a; let l = d.length(); if l < 1e-5 { return false } [0.9f32, (height - 0.4).max(0.9)].iter().any(|h| w.raycast(a + Vec3::Y * *h, d / l, l, |o| o == Owner::Terrain).is_some()) }
#[test] fn fuzz_no_nan_tunnel_or_stuck() {
    let (mut worst, mut deep, mut stuck, mut windows, mut under, mut cross) = (0f32, 0, 0, 0, 0f32, 0);
    for seed in 0..12u64 { let w = arena(seed); let mut r = Rng::new(seed * 7 + 1); let mut t = T::new(Vec3::ZERO); t.s = spawn_in(&w, &mut r); let mut from = t.s.pos;
        for k in 0..10_000 {
            if k % 25 == 0 { t.i.mv = if r.chance(0.1) { Vec2::ZERO } else { let a = r.range(-3.14, 3.14); vec2(a.sin(), a.cos()) }; t.i.sprint = r.chance(0.5) } if r.chance(0.3) { t.i.yaw = wrap_angle(t.i.yaw + r.range(-0.3, 0.3)) } t.i.jump_pressed = r.chance(0.04); t.i.crouch_pressed = r.chance(0.01); if r.chance(0.002) { t.s.knock(vec3(r.range(-15., 15.), r.range(2., 14.), r.range(-15., 15.))) }
            let a = t.s.pos; t.tick(&w); let b = t.s.pos; let p = pen(&w, &t.s); worst = worst.max(p); if p > 0.05 { deep += 1 } under = under.max(w.ground(b.x, b.z) - b.y); if crossed(&w, a, b, t.s.height()) && t.s.step_offset > -0.4 { cross += 1; println!("cross seed {seed} tick {k} {a:?} -> {b:?} g {} off {}", t.s.grounded, t.s.step_offset) }
            if k % 600 == 599 { windows += 1; if (t.s.pos - from).length() < 0.05 { stuck += 1; println!("seed {seed} tick {k} stuck at {:?} grounded {} pen {p}", t.s.pos, t.s.grounded) } from = t.s.pos }
        } }
    println!("fuzz 120k ticks: worst overlap {worst:.3} m, >5 cm on {deep} ticks, below ground {under:.4}, axis crossings {cross}, stuck windows {stuck}/{windows}"); assert!(worst < 0.2 && deep < 60 && under < 0.02 && cross == 0 && stuck == 0);
}

/// Pieces appear on and around the player and vanish again while they run about.
#[test] fn fuzz_build_fight() {
    let (mut worst_late, mut bad, mut fast, mut stuck) = (0f32, 0, 0f32, 0);
    for seed in 0..8u64 { let mut w = hills(|x, z| fbm2(vec2(x, z) * 0.04, 2, seed as u32) * 2.0 + 2.0); let mut r = Rng::new(seed + 400); let mut t = T::new(vec3(0., 8., 0.)); let mut live: std::collections::VecDeque<ColliderId> = Default::default(); let mut since = 0; let mut from = t.s.pos;
        for k in 0..6000u32 { since += 1;
            if k % 20 == 0 { let a = r.range(-3.14, 3.14); t.i.mv = vec2(a.sin(), a.cos()); t.i.sprint = r.chance(0.6) } t.i.jump_pressed = r.chance(0.05); t.i.yaw = wrap_angle(t.i.yaw + r.range(-0.2, 0.2)); if vec2(t.s.pos.x, t.s.pos.z).length() > 100. { t.s.pos = vec3(0., 12., 0.); from = t.s.pos }
            if k % 45 == 0 { since = 0; let c = (vec3(t.s.pos.x, t.s.pos.y.max(0.0), t.s.pos.z) / vec3(5., 4., 5.)).floor() * vec3(5., 4., 5.) + vec3(2.5, 0., 2.5); let q = Quat::from_rotation_y(r.below(4) as f32 * std::f32::consts::FRAC_PI_2); let o = Owner::Piece(k);
                live.push_back(match r.below(5) { 0 | 1 => w.add(&Shape::boxy(vec3(0., 2., -2.5), vec3(5., 4., 0.2)), c, q, 1.0, o), 2 | 3 => { let a = 0.8f32.atan(); let rot = Quat::from_rotation_x(a); w.add(&Shape::Box { c: vec3(0., 2., 0.) - rot * Vec3::Y * 0.1, h: vec3(2.5, 0.1, 41f32.sqrt() * 0.5), rot }, c, q, 1.0, o) } _ => w.add(&Shape::boxy(vec3(0., -0.1, 0.), vec3(5., 0.2, 5.)), c + Vec3::Y * 4.0 * r.below(2) as f32, q, 1.0, o) }); if live.len() > 25 { if let Some(id) = live.pop_front() { w.remove(id) } } }
            let a = t.s.pos; let v = t.s.vel; t.tick(&w); let d = t.s.pos - a; fast = fast.max(vec2(d.x, d.z).length() - vec2(v.x, v.z).length().max(SPRINT) * DT); let p = pen(&w, &t.s); if since > 20 { worst_late = worst_late.max(p); if p > 0.05 { bad += 1 } } assert!(t.s.pos.y >= w.ground(t.s.pos.x, t.s.pos.z) - 1e-3);
            if k % 600 == 599 { if (t.s.pos - from).length() < 0.05 { stuck += 1 } from = t.s.pos } } }
    println!("build fight 48k ticks: overlap 1/3 s after a build {worst_late:.3} m, bad ticks {bad}, extra sideways shove {fast:.3} m/tick, stuck {stuck}"); assert!(bad < 100 && stuck == 0 && fast < 0.135);
}
#[test] fn fuzz_landing() {
    for seed in 0..40u64 { let w = arena(seed % 5); let mut r = Rng::new(seed); let mut t = T::new(vec3(r.range(-15., 15.), 160., r.range(-15., 15.))); t.s.mode = MoveMode::Skydive; let mut n = 0; while t.s.mode != MoveMode::Ground { if n % 30 == 0 { let a = r.range(-3.14, 3.14); t.i.mv = vec2(a.sin(), a.cos()); t.i.pitch = r.range(-1.5, 0.5) } if n % 90 == 0 { t.s.vel.x = -t.s.pos.x * 0.5; t.s.vel.z = -t.s.pos.z * 0.5 } t.tick(&w); n += 1; assert!(n < 3000, "never lands: {:?}", t.s); } assert!(pen(&w, &t.s) < 0.05); assert!(t.ev.iter().any(|e| matches!(e, MoveEvent::Landed { fall_height, .. } if *fall_height == 0.0))) }
}

// ---------------- camera ----------------
fn cam_in(s: &MoveState, ads: f32) -> CamInput { CamInput { pos: s.pos, yaw: s.yaw, pitch: s.pitch, mode: s.mode, crouch: s.crouch, sprint: s.sprinting, ads, scoped: false, building: false, fov_deg: 80., kick: Vec2::ZERO, vel: s.vel } }
fn clear_of(w: &PhysWorld, p: Vec3) -> f32 { let mut n = vec![]; w.gather(p - 1.0, p + 1.0, &mut n); n.iter().map(|c| probe::sdf(&c.shape, p)).fold(p.y - w.ground(p.x, p.z), f32::min) }
#[test] fn camera_never_in_geometry() {
    let (mut min, mut jump) = (9f32, 0f32);
    for seed in 0..6u64 { let w = arena(seed); let mut r = Rng::new(seed + 50); let mut t = T::new(Vec3::ZERO); t.s = spawn_in(&w, &mut r); let mut rig = CameraRig::default(); let mut ads = 0.0; let mut d0 = 0.0;
        for k in 0..6000 { if k % 40 == 0 { let a = r.range(-3.14, 3.14); t.i.mv = vec2(a.sin(), a.cos()); ads = if r.chance(0.3) { 1.0 } else { 0.0 } } t.i.yaw = wrap_angle(t.i.yaw + r.range(-0.12, 0.12)); t.i.pitch = (t.i.pitch + r.range(-0.08, 0.08)).clamp(-1.5, 1.5); t.i.jump_pressed = r.chance(0.02); t.i.crouch_pressed = r.chance(0.01); t.tick(&w); if r.chance(0.003) { rig.add_trauma(1.0) } if t.ev.iter().any(|e| matches!(e, MoveEvent::Landed { .. })) { rig.land(10.) } t.ev.clear();
            let c = rig.update(&cam_in(&t.s, ads), &w, DT); assert!(c.pos.is_finite() && c.rot.is_finite() && c.fov_y > 0.2); min = min.min(clear_of(&w, c.pos)); if k > 0 { jump = jump.max(rig.back - d0) } d0 = rig.back } }
    println!("camera clearance min {min:.3} m; fastest release {jump:.2} m/frame"); assert!(min > 0.05);
}
#[test] fn aim_is_screen_centre() {
    let (mut worst, mut n, mut differ) = (0f32, 0, 0);
    for seed in 0..4u64 { let w = arena(seed); let mut r = Rng::new(seed + 9); for _ in 0..1500 { let mut s = spawn_in(&w, &mut r); s.yaw = r.range(-3., 3.); s.pitch = r.range(-1.2, 1.2); s.crouch = r.chance(0.3); let ads = r.f(); let c = ideal_camera(&s, ads, 80., &w); let (o, d, p) = aim(&s, ads, &w, 300.);
        assert!((c.fwd() - d).length() < 1e-4); let q = c.project(p, vec2(2560., 1600.)); if (p - c.pos).length() > 1.0 { let q = q.unwrap(); worst = worst.max((vec2(q.x, q.y) - vec2(1280., 800.)).length()); n += 1 } assert!((o - c.pos).cross(d).length() < 2e-3); assert_eq!(aim(&s, ads, &w, 300.), (o, d, p));
            // and the first thing visible under the crosshair is what gets shot
            let v = w.raycast(c.pos, c.fwd(), 300., |_| false).map_or(c.pos + d * 300., |h| h.pos); if (v - p).length() > 0.05 && (p - o).length() < 295. { differ += 1 } } }
    println!("aim vs screen centre: worst {worst:.2} px over {n} poses at 2560x1600; visible point differs in {differ}"); assert!(worst < 3.0 && differ * 200 < n);
}
#[test] fn camera_is_smooth_on_steps_and_walls() {
    // climbing real steps: camera height must not pop
    let mut w = flat(); for k in 0..12 { boxy(&mut w, vec3(0., 0.125 * (k + 1) as f32, -3.0 - 0.3 * k as f32), vec3(3., 0.25 * (k + 1) as f32, 4.0), k); }
    let mut t = T::go(Vec2::Y, vec3(0., 0., 4.)); let mut rig = CameraRig::default(); t.run(&w, 10); let mut c0 = rig.update(&cam_in(&t.s, 0.), &w, DT).pos; let (mut v0, mut acc, mut lag) = (0f32, 0f32, 0f32); for k in 0..90 { t.tick(&w); let c = rig.update(&cam_in(&t.s, 0.), &w, DT).pos; let v = (c.y - c0.y) / DT; if k > 1 { acc = acc.max((v - v0).abs() / DT) } v0 = v; c0 = c; lag = lag.max((c.y - t.s.pos.y - 1.62).abs()) } println!("camera on stairs: accel {acc:.0} m/s2, lag {lag:.2} m"); assert!(acc < 260. && lag < 0.55);
    // strafing with the back to a wall: distance must stay steady
    let mut w = flat(); boxy(&mut w, vec3(0., 2., 1.5), vec3(80., 4., 0.2), 1); let mut t = T::go(Vec2::X, vec3(-20., 0., 0.)); let mut rig = CameraRig::default(); t.run(&w, 20); rig.update(&cam_in(&t.s, 0.), &w, DT); let mut j = 0f32; let mut p = rig.update(&cam_in(&t.s, 0.), &w, DT).pos.z; for _ in 0..200 { t.tick(&w); let c = rig.update(&cam_in(&t.s, 0.), &w, DT); j = j.max((c.pos.z - p).abs()); p = c.pos.z } println!("wall-hug jitter {j:.5} m"); assert!(j < 0.002);
    // tight 1x1 cell, spinning: bounded frame-to-frame movement
    let mut w = flat(); for (k, (p, s)) in [(vec3(0., 2., 0.7), vec3(1.6, 4., 0.2)), (vec3(0., 2., -0.7), vec3(1.6, 4., 0.2)), (vec3(0.7, 2., 0.), vec3(0.2, 4., 1.6)), (vec3(-0.7, 2., 0.), vec3(0.2, 4., 1.6)), (vec3(0., 2.2, 0.), vec3(1.6, 0.2, 1.6))].into_iter().enumerate() { boxy(&mut w, p, s, k as u32); }
    let mut t = T::new(Vec3::ZERO); let mut rig = CameraRig::default(); let (mut j, mut m, mut p) = (0f32, 9f32, Vec3::ZERO); for k in 0..720 { t.i.yaw = wrap_angle(k as f32 * 0.01); t.i.pitch = (k as f32 * 0.013).sin() * 0.8; t.tick(&w); let c = rig.update(&cam_in(&t.s, 0.), &w, DT); if k > 1 { let l = (c.pos - p).length(); j = j.max(l) } p = c.pos; m = m.min(clear_of(&w, c.pos)) } println!("tight cell: max move {j:.3} m/frame, clearance {m:.3}"); assert!(m > 0.1 && j < 0.1);
}
#[test] fn ads_and_fov_timing() {
    let w = flat(); let t = T::new(Vec3::ZERO); let mut rig = CameraRig::default(); let hip = rig.update(&cam_in(&t.s, 0.), &w, DT).fov_y; let mut n = 0; while rig.ads < 0.999 { rig.update(&cam_in(&t.s, 1.), &w, DT); n += 1 } let c = rig.update(&cam_in(&t.s, 1.), &w, DT); assert!((n as f32 * DT - 0.12).abs() < 0.02 && (c.fov_y / hip - 0.78).abs() < 0.001); let b = (c.pos - vec3(0.72, 1.76, 0.)).length(); assert!((b - 1.7).abs() < 0.02, "{b}");
}
#[test] fn muzzle_rays() {
    let mut w = flat(); boxy(&mut w, vec3(0., 2., -30.), vec3(40., 4., 0.2), 1); let mut s = MoveState::spawn(Vec3::ZERO, 0., MoveMode::Ground); let muzzle = vec3(0.25, 1.4, -0.8); let (o, d, p) = aim(&s, 0., &w, 300.); let m = muzzle_ray(&s, muzzle, o, d, p, &w, 300.); assert!(!m.blocked && m.origin == muzzle && (m.hit.unwrap().pos - p).length() < 0.01);
    // low cover in front of the muzzle but under the crosshair line
    boxy(&mut w, vec3(0., 0.75, -2.), vec3(1.0, 1.5, 0.2), 2); s.pitch = -0.02; let (o, d, p) = aim(&s, 0., &w, 300.); let m = muzzle_ray(&s, muzzle, o, d, p, &w, 300.); assert!(m.blocked, "{m:?} target {p:?}");
    // muzzle poking through a wall: fire from the chest, hit the near side
    let mut w = flat(); boxy(&mut w, vec3(0., 2., -0.6), vec3(5., 4., 0.2), 1); s.pitch = 0.; let (o, d, p) = aim(&s, 0., &w, 300.); let m = muzzle_ray(&s, muzzle, o, d, p, &w, 300.); assert!(m.origin != muzzle && m.hit.unwrap().pos.z > -0.51 && m.dir.dot(d) > 0.9, "{m:?}");
}

/// Four sloped roof slabs over the cell (0..5, 0..-5) with their eaves at `y`, all one piece.
fn tent(w: &mut PhysWorld, y: f32, id: u32) { let k = (0.8f32).atan(); let l = 2.5 / k.cos(); for i in 0..4 { let q = Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2) * Quat::from_rotation_x(k);
    // strips narrowing toward the apex
    for j in 0..6 { let t = (j as f32 + 0.5) / 6.0; let c = vec3(2.5, y, -2.5) + Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2) * vec3(0.0, 2.0 * t, 2.5 * (1.0 - t)); w.add(&Shape::boxy(Vec3::ZERO, vec3(5.0 * (1.0 - t) + 0.1, 0.22, l / 6.0 + 0.02)), c, q, 1.0, Owner::Piece(id)); } } }
/// Whatever is built on a standing actor, wherever they stand and however uneven the footing, they can walk afterwards, and only the new piece is passed.
#[test] fn never_trapped_by_new_geometry() {
    for kind in 0..3 { for boxed in [false, true] { for dy in [-0.4f32, -0.2, -0.08, 0.0, 0.1, 0.3] { for ix in 0..11 { for iz in 0..11 {
        let p = vec3(0.45 + ix as f32 * 0.41, 0.0, -0.45 - iz as f32 * 0.41); let mut w = flat(); let mut t = T::new(p); t.run(&w, 3);
        if boxed { for (c, s) in [(vec3(2.5, 4.0, 0.0), vec3(5.0, 8.0, 0.2)), (vec3(2.5, 4.0, -5.0), vec3(5.0, 8.0, 0.2)), (vec3(0.0, 4.0, -2.5), vec3(0.2, 8.0, 5.0)), (vec3(5.0, 4.0, -2.5), vec3(0.2, 8.0, 5.0))] { boxy(&mut w, c, s, 50); } }
        match kind { 0 => tent(&mut w, dy, 1), 1 => { ramp(&mut w, vec3(2.5, dy, 0.0), 1); } _ => { floor(&mut w, vec3(2.5, 1.0 + dy, 0.0), 1); } }
        t.run(&w, 12); let a = t.s.pos; let mut far = 0.0f32; for j in 0..150 { t.i.mv = vec2(0., 1.); t.i.yaw = j as f32 * 0.05; if j % 40 == 0 { t.i.jump_pressed = true } t.tick(&w); far = far.max(t.s.pos.distance(a)); if boxed { let q = t.s.pos; assert!(q.x > 0.0 && q.x < 5.0 && q.z < 0.0 && q.z > -5.0, "left the box: {q} from {p}") } }
        assert!(far > 0.3, "kind {kind} boxed {boxed} dy {dy}: stuck at {} (started {p}), moved {far}", t.s.pos); } } } } }
}
/// Pressing into walls, corners and low ceilings one may leave is not being trapped: nobody gets teleported.
#[test] fn pushing_into_corners_never_teleports() {
    let mut w = flat(); boxy(&mut w, vec3(0.0, 2.0, -2.0), vec3(8.0, 4.0, 0.2), 1); boxy(&mut w, vec3(2.0, 2.0, 0.0), vec3(0.2, 4.0, 8.0), 2); boxy(&mut w, vec3(0.0, 1.9, 2.0), vec3(8.0, 0.6, 1.5), 3);
    for a in 0..32 { let mut t = T::go(vec2(0.0, 1.0), Vec3::ZERO); t.i.yaw = a as f32 * 0.196; t.i.sprint = true; let mut last = t.s.pos; for j in 0..200 { if j % 50 == 49 { t.i.jump_pressed = true } t.tick(&w); assert!(t.s.pos.distance(last) < 0.4, "jumped from {last} to {}", t.s.pos); last = t.s.pos } }
}
/// Hanging level from a cable: airborne without falling must not be mistaken for being jammed, which brakes like the ground does.
#[test] fn a_carried_actor_keeps_its_speed() {
    let w = flat(); for carried in [true, false] { let mut t = T::new(vec3(0.0, 6.0, 0.0)); t.s.grounded = false; let mut slow = 99.0f32; for _ in 0..90 { t.s.vel = vec3(13.0, GRAVITY * DT * 0.5, 0.0); t.s.fall_from = t.s.pos.y; t.s.carried = carried; t.tick(&w); slow = slow.min(t.s.vel.x) } println!("carried {carried}: slowest {slow:.2} m/s of 13"); assert!(!carried || slow > 12.9, "{slow}"); }
}
/// Pixels between the crosshair and `p` on a 2560 px wide picture.
fn off_centre(c: &pal_core::scene::Camera, p: Vec3) -> f32 { let q = c.rot.inverse() * (p - c.pos); let f = 800.0 / (c.fov_y * 0.5).tan(); vec2(q.x, q.y).length() / -q.z * f }
/// FEEL.md rules 2 and 7: whatever the camera does for show, the crosshair stays on the point the shot goes to, and nothing exceeds the comfort limits.
#[test] fn cosmetic_motion_never_moves_the_crosshair() {
    let mut w = flat(); boxy(&mut w, vec3(0., 5., -14.), vec3(80., 10., 0.4), 1); let mut r = Rng::new(3); let mut worst = [0f32; 4];
    for shake in [1.0, 0.0] { for ads in [0.0f32, 1.0] { let mut t = T::new(Vec3::ZERO); let mut rig = CameraRig::default(); rig.set_shake(shake); t.i.pitch = 0.02; t.run(&w, 5); for _ in 0..30 { rig.update(&cam_in(&t.s, ads), &w, DT); }
        let calm = rig.clone(); for k in 0..900 {
            if k % 40 == 0 { rig.pulse(&Pulse { push: r.range(-0.05, 0.3), roll: r.range(-0.1, 0.1), zoom: r.range(-0.05, 0.05), trauma: r.range(0.0, 1.0), secs: r.range(0.1, 0.5) }); rig.land(r.range(2.0, 30.0)) }
            // stop and go, sideways and forward, so that the trailing has something to do
            let dir = [vec2(1., 0.), vec2(-1., 0.), vec2(0., 1.), vec2(0., -1.), Vec2::ZERO][(k / 25) % 5]; t.i.mv = dir; t.i.sprint = true; t.tick(&w); let mut i = cam_in(&t.s, ads); i.sprint = false; i.kick = vec2(0.03, -0.01) * ((k % 60) as f32 / 60.0);
            let c = rig.update(&i, &w, DT); let mut s2 = t.s.clone(); s2.yaw += i.kick.y; s2.pitch += i.kick.x; let (o, d, p) = aim(&s2, ads, &w, 300.);
            worst[0] = worst[0].max(off_centre(&c, p)); let flat = Vec3::Y.cross(-c.fwd()).normalize(); let roll = (c.rot * Vec3::X).angle_between(flat).to_degrees(); let along = -(c.pos - o).dot(d); let side = (c.pos - o + d * along).length(); let k0 = calm.clone().update(&i, &w, DT); let zoom = (c.fov_y / k0.fov_y - 1.0).abs();
            if shake > 0.0 { worst[1] = worst[1].max(roll); worst[2] = worst[2].max(side); worst[3] = worst[3].max(zoom) } else { assert!(roll < 0.02 && side < 0.003 && zoom < 1e-3, "setting 0 still moves: roll {roll} side {side} zoom {zoom}") } } } }
    println!("crosshair error {:.2} px; roll {:.2} deg, sideways {:.3} m, zoom {:.2} %", worst[0], worst[1], worst[2], worst[3] * 100.0); assert!(worst[0] < 1.0 && worst[1] < 1.52 && worst[2] < 0.24 && worst[3] < 0.025);
}
/// Aiming in and out must not slide the crosshair off a target.
#[test] fn hip_and_ads_share_one_crosshair() { let mut w = flat(); boxy(&mut w, vec3(0., 5., -10.), vec3(80., 10., 0.4), 1); let t = T::new(Vec3::ZERO); let p = aim(&t.s, 0.0, &w, 300.).2; let mut rig = CameraRig::default(); let mut m = 0f32; for k in 0..60 { let c = rig.update(&cam_in(&t.s, if k > 20 && k < 40 { 1.0 } else { 0.0 }), &w, DT); m = m.max(off_centre(&c, p)) } println!("crosshair slides {m:.2} px while aiming in and out"); assert!(m < 0.5); }
/// Running past posts, corners and trunks: the camera sees them coming.
#[test] fn camera_eases_in_before_obstacles() {
    let mut worst = [0f32; 2]; for size in [0.4f32, 1.2, 6.0] { for v in [RUN, SPRINT] { let mut w = flat(); boxy(&mut w, vec3(0., 2., 3.2), vec3(size, 4., 0.4), 1); let mut rig = CameraRig::default(); let mut s = MoveState::spawn(vec3(-9., 0., 0.), 0., MoveMode::Ground); s.grounded = true; s.vel = vec3(v, 0., 0.); let mut last = 0f32;
        for k in 0..240 { s.pos.x += v * DT; let c = rig.update(&cam_in(&s, 0.), &w, DT); let b = (c.pos - (s.pos + vec3(0.72, 1.76, 0.))).length(); if k > 0 { worst[0] = worst[0].max(last - b); worst[1] = worst[1].max(b - last) } last = b } } }
    println!("passing obstacles: pull-in {:.2} m/frame, release {:.2} m/frame", worst[0], worst[1]); assert!(worst[0] < 0.45 && worst[1] < 0.21);
}

/// QA-005 and QA-006, with the real sizes: a window 0.90 to 2.65 m in a 0.25 m wall, a crate stack 2.015 m high under a floor slab at 3.75 m, and gaps nobody fits in.
#[test] fn low_gaps_never_hold_or_teleport_anybody() {
    let bx = |w: &mut PhysWorld, k: u32, c: Vec3, h: Vec3| { w.add(&Shape::boxy(Vec3::ZERO, h * 2.0), c, Quat::IDENTITY, 1.0, Owner::Object(k)); };
    let window = |sill: f32, top: f32| { let mut w = flat(); bx(&mut w, 0, vec3(-1.65, 2.0, 0.0), vec3(0.85, 2.0, 0.125)); bx(&mut w, 1, vec3(1.65, 2.0, 0.0), vec3(0.85, 2.0, 0.125)); bx(&mut w, 2, vec3(0.0, sill * 0.5, 0.0), vec3(0.8, sill * 0.5, 0.125)); bx(&mut w, 3, vec3(0.0, (4.0 + top) * 0.5, 0.0), vec3(0.8, (4.0 - top) * 0.5, 0.125)); w };
    let crates = |ceiling: f32| { let mut w = flat(); bx(&mut w, 0, vec3(-0.55, 0.515, 0.0), vec3(0.5, 0.515, 0.5)); bx(&mut w, 1, vec3(0.56, 0.515, 0.05), vec3(0.5, 0.515, 0.5)); bx(&mut w, 2, vec3(-0.12, 1.525, 0.0), vec3(0.475, 0.49, 0.475)); bx(&mut w, 3, vec3(0.0, ceiling + 0.125, 0.0), vec3(4.0, 0.125, 4.0)); w };
    for (name, w, roof) in [("window 1.75", window(0.9, 2.65), 9.0), ("window 1.30", window(0.9, 2.2), 9.0), ("window 1.00", window(0.9, 1.9), 9.0), ("crates", crates(3.75), 3.75), ("crates, no room", crates(3.1), 3.1)] {
        let (mut stuck, mut pops, mut inside, mut ducked, mut through) = (0, 0, 0, 0, 0);
        for k in 0..240u64 { let mut r = pal_core::math::Rng::new(k); let a = r.range(-3.1, 3.1); let mut t = T::go(Vec2::Y, vec3(a.sin() * 2.2, 0.0, a.cos() * 2.2)); if t.s.pos.z.abs() < 0.7 { t.s.pos.z = 0.8 } let side = t.s.pos.z > 0.0; let mut crossed = false; let mut anchor = (t.s.pos, 0);
            for n in 0..1800 { // keeps running at the middle, jumping often, looking around now and then
                if n % 20 == 0 { let d = -t.s.pos; t.i.yaw = (-d.x).atan2(-d.z) + r.range(-0.8, 0.8) } if n % 97 == 0 { t.i.yaw = r.range(-3.1, 3.1) } t.i.sprint = n % 400 < 200; if r.chance(0.04) { t.i.jump_pressed = true }
                let p = t.s.pos; t.tick(&w); if t.s.pos.distance(p) > 0.62 { pops += 1 } if t.s.pos.y > roof - 0.1 { inside += 1 } if t.s.auto_crouch { ducked += 1 } if (t.s.pos.z > 0.6) != side && t.s.pos.z.abs() > 0.6 { crossed = true }
                let mut c = vec![]; w.capsule_contacts(t.s.pos + Vec3::Y * (STEP_UP + RADIUS), t.s.pos + Vec3::Y * (t.s.height() - RADIUS).max(STEP_UP + RADIUS), RADIUS, &mut c, |_| false); if c.iter().any(|c| c.depth > 0.05) { inside += 1 }
                if t.s.pos.distance(anchor.0) > 0.6 { anchor = (t.s.pos, n) } else if n - anchor.1 > 480 { stuck += 1; break } }
            if crossed { through += 1 } }
        println!("{name}: stuck {stuck}/240, jumps over 0.62 m {pops}, overlapping or above the ceiling {inside}, ticks ducked {ducked}, got to the other side {through}/240");
        assert!(stuck == 0 && pops == 0 && inside == 0, "{name}");
        if name == "window 1.75" || name == "crates" { assert!(ducked > 0, "{name}: a crouched body fits, so it should get in") } if name == "window 1.00" { assert_eq!(ducked, 0) }
    }
}
/// QA-007: whatever the headroom, the shoulder point and the camera stay below the ceiling, and `aim` starts there too.
#[test] fn camera_stays_under_the_ceiling() {
    for crouch in [false, true] { for k in 0..30 { let h = if crouch { CROUCH_HEIGHT } else { HEIGHT }; let roof = h + 0.004 + k as f32 * 0.02; let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(10.0, 0.25, 10.0)), vec3(0.0, roof + 0.125, 0.0), Quat::IDENTITY, 1.0, Owner::Piece(1));
        let mut t = T::new(Vec3::ZERO); t.s.crouch = crouch; let mut rig = CameraRig::default(); for p in -15..=15 { t.s.pitch = p as f32 * 0.1; for _ in 0..12 { let c = rig.update(&cam_in(&t.s, 0.), &w, DT); assert!(c.pos.y < roof - 0.02, "camera at {:.2} over a ceiling at {roof:.2}", c.pos.y) } let o = aim(&t.s, 0.0, &w, 100.0).0; assert!(o.y < roof - 0.02, "aim starts at {:.2}", o.y) } } }
}

/// Box fights: inside a 1x1 of walls the player's own body has to stay in the picture, and the crosshair line has to stay clear of it.
#[test] fn the_player_stays_visible_in_a_box() {
    let mut w = flat(); for (c, h) in [(vec3(0.0, 2.0, 2.5), vec3(5.0, 4.0, 0.2)), (vec3(0.0, 2.0, -2.5), vec3(5.0, 4.0, 0.2)), (vec3(2.5, 2.0, 0.0), vec3(0.2, 4.0, 5.0)), (vec3(-2.5, 2.0, 0.0), vec3(0.2, 4.0, 5.0))] { w.add(&Shape::boxy(Vec3::ZERO, h), c, Quat::IDENTITY, 1.0, Owner::Piece(1)); }
    let mut n = [0usize; 4]; let mut seen = [0usize; 4]; let mut r = pal_core::math::Rng::new(11);
    for _ in 0..4000 { let m = 2.4 - RADIUS - 0.01; let mut t = T::new(vec3(r.range(-m, m), 0.0, r.range(-m, m))); t.s.yaw = r.range(-3.14, 3.14); t.s.pitch = r.range(-0.35, 0.35); let mut rig = CameraRig::default(); let c = rig.update(&cam_in(&t.s, 0.), &w, DT);
        // room behind the player along the view, and whether head, chest or the near arm is inside a 16:10 picture and drawn
        let b = -yaw_dir(t.s.yaw); let room = [(b.x, t.s.pos.x), (b.z, t.s.pos.z)].iter().map(|(d, p)| if d.abs() < 1e-4 { 99.0 } else { (2.4 - p * d.signum()) / d.abs() }).fold(99.0f32, f32::min); let k = if room < 0.8 { 0 } else if room < 1.5 { 1 } else if room < 2.5 { 2 } else { 3 };
        let ty = (c.fov_y * 0.5).tan(); let hit = [vec3(0.0, 1.65, 0.0), vec3(0.0, 1.3, 0.0), yaw_right(t.s.yaw) * 0.2 + Vec3::Y * 1.4].iter().filter(|q| { let v = c.rot.inverse() * (t.s.pos + **q - c.pos); v.z < -0.1 && (v.x / -v.z).abs() < ty * 1.6 && (v.y / -v.z).abs() < ty }).count(); n[k] += 1; if hit >= 2 && rig.char_alpha > 0.5 { seen[k] += 1 }
        let (o, d, _) = aim(&t.s, 0.0, &w, 100.0); let q = c.rot.inverse() * (o + d * 2.0 - c.pos); assert!((q.x / -q.z).abs() < 1e-3 && (q.y / -q.z).abs() < 1e-3, "crosshair and aim differ"); }
    let pc = |k: usize| 100.0 * seen[k] as f32 / n[k].max(1) as f32; println!("player visible in a 1x1, by room behind: under 0.8 m {:.0} % of {}, under 1.5 m {:.0} % of {}, under 2.5 m {:.0} % of {}, more {:.0} % of {}", pc(0), n[0], pc(1), n[1], pc(2), n[2], pc(3), n[3]);
    // with the back flat against a wall there is nowhere to put the camera: that needs the wall behind it to fade
    assert!(pc(3) > 98.0 && pc(2) > 94.0 && pc(1) > 74.0 && pc(0) > 15.0);
}

/// QA-010: whatever the pitch, a camera inside the body never draws it.
#[test] fn the_camera_is_never_inside_a_drawn_body() {
    let w = flat(); let mut worst = 9.0f32; for crouch in [false, true] { for ads in [0.0, 1.0] { for p in -15..=15 { let mut t = T::new(Vec3::ZERO); t.s.crouch = crouch; t.s.pitch = p as f32 * 0.1; let mut rig = CameraRig::default(); for _ in 0..90 { let c = rig.update(&cam_in(&t.s, ads), &w, DT); let d = c.pos - t.s.pos; let axis = (d - Vec3::Y * d.y.clamp(0.3, t.s.height() - 0.2)).length(); if rig.char_alpha > 0.05 { worst = worst.min(axis) } } } } }
    println!("closest camera to the axis of a body that is drawn: {worst:.2} m"); assert!(worst > 0.32);
}
