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
    let w = hills(|_, z| (-z).max(0.0) * 0.75); let mut t = T::go(Vec2::Y, vec3(0., 0., 3.)); t.run(&w, 180); assert!(t.s.pos.y > 10. && t.s.grounded, "37 deg is walkable: {:?}", t.s.pos);
    let w = hills(|_, z| (-z).max(0.0));
    for mv in [Vec2::ZERO, Vec2::Y] {
        let mut t = T::go(mv, vec3(0., 20., -20.)); t.i.sprint = true;
        t.run(&w, 120); assert!(t.s.pos.y < 15., "automatic slide against {mv}: {:?}", t.s);
    }
    // One steep triangle between flat terraces: the averaged normal is gentle.
    let w = hills(|_, z| (-z).clamp(0., 2.));
    assert!(steep_terrain(&w.hf, 0., -1.));
    let mut t = T::go(Vec2::Y, vec3(0., 0., 3.)); t.i.sprint = true;
    t.run(&w, 180); assert!(t.s.pos.y < 0.05, "sprinted up a cliff: {:?}", t.s.pos);
    let w = hills(|_, z| (-z).max(0.0) * 1.6); let mut t = T::go(Vec2::Y, vec3(0., 0., 3.)); for k in 0..600 { t.i.jump_pressed = k % 7 == 0; t.tick(&w) } println!("58 deg climbed to {:.2}", t.s.pos.y); assert!(t.s.pos.y < 3.1);
    let mut t = T::new(vec3(0., 81., -50.)); let mut top = 0f32; for _ in 0..900 { t.tick(&w); top = top.max(t.s.vel.length()) } assert!(t.s.grounded && t.s.pos.y < 1.7, "{:?}", t.s.pos); let worst = t.ev.iter().filter_map(|e| if let MoveEvent::Landed { fall_height, .. } = e { Some(*fall_height) } else { None }).fold(0f32, f32::max); println!("slide top speed {top:.1}, fall height reported {worst:.1}"); assert!(worst < 10. && top < 14.);
    // run over bumpy ground: never airborne
    let w = hills(|x, z| fbm2(vec2(x, z) * 0.03, 3, 5) * 8.0 + 12.0); let mut t = T::go(Vec2::Y, vec3(0., 14., 0.)); t.i.sprint = true; t.run(&w, 60); let mut air = 0; for k in 0..1500 { t.i.yaw = k as f32 * 0.004; t.tick(&w); if !t.s.grounded { air += 1 } } println!("bumpy sprint airborne ticks {air}/1500"); assert!(air < 5);
}
#[test] fn sea_and_world_edge() {
    let w = hills(|_, z| z.clamp(-60., 60.) * 0.12 + 0.5); let mut t = T::go(Vec2::Y, vec3(0., 3., 10.)); t.run(&w, 30); let dry = t.hs(); while t.s.wade < 0.8 { t.tick(&w) } let wade = t.hs(); while !t.s.swimming { t.tick(&w) } t.run(&w, 60); let swim = t.hs(); t.run(&w, 1500); let deep = t.hs(); println!("dry {dry:.2} wade {wade:.2} swim {swim:.2} deep {deep:.2}"); assert!(dry > swim && swim > wade && wade > deep && deep > 1.5 && (t.s.pos.y + SWIM_DEPTH).abs() < 0.01);
    let w = flat(); let mut t = T::go(Vec2::Y, vec3(0., 0., -1000.)); t.run(&w, 600); assert!(t.s.pos.z >= -WORLD_HALF + 1.9 && t.s.vel.z.abs() < 1e-3);
}
#[test] fn drop_glide_land() {
    let mut w = flat(); boxy(&mut w, vec3(0., 5., 0.), vec3(120., 10., 120.), 7); let mut t = T::new(vec3(0., 400., 0.)); t.s.mode = MoveMode::Transport; t.tick(&w); assert_eq!(t.s.pos.y, 400.); t.s.drop_from_transport(vec3(30., 0., 0.)); t.i.mv = Vec2::ZERO; t.run(&w, 240); let spread = -t.s.vel.y; assert!((spread - 28.).abs() < 0.3);
    let mut u = T::go(Vec2::Y, vec3(0., 900., 0.)); u.s.mode = MoveMode::Skydive; u.i.pitch = -1.4; u.run(&w, 240); println!("spread {spread:.1} dive {:.1} dive fwd {:.1}", -u.s.vel.y, u.hs()); assert!((-u.s.vel.y - 50.).abs() < 0.5);
    u.i.pitch = 0.; u.i.jump_pressed = true; u.run(&w, 420); assert_eq!(u.s.mode, MoveMode::Glide); println!("glide fwd {:.1} sink {:.1}", u.hs(), -u.s.vel.y); assert!((u.hs() - 20.).abs() < 0.5 && (u.s.vel.y + 6.5).abs() < 0.1); u.i.jump_pressed = true; u.tick(&w); assert_eq!(u.s.mode, MoveMode::Skydive);
    t.i.mv = Vec2::ZERO; t.s.pos.x = 0.; t.s.pos.z = 5.; t.s.vel = vec3(0., -28., 0.); let mut open = 0.; while t.s.mode != MoveMode::Ground { t.tick(&w); if open == 0. && t.s.mode == MoveMode::Glide { open = t.s.pos.y; t.i.mv = Vec2::ZERO; t.s.vel.x = 0.; t.s.vel.z = 0. } if t.s.mode == MoveMode::Glide && t.s.pos.y < 60. { t.i.jump_pressed = true } } println!("auto-open at {open:.1}"); assert!((79.0..=80.5).contains(&open) && t.s.grounded && (t.s.pos.y - 10.).abs() < 0.01, "{:?}", t.s.pos);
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
/// Distance to anything but the one wall the view may pass through.
fn clear_of(w: &PhysWorld, p: Vec3, rig: &CameraRig) -> f32 { let mut n = vec![]; w.gather(p - 1.0, p + 1.0, &mut n); n.iter().filter(|c| rig.through.map_or(true, |t| c.owner != Owner::Piece(t.piece))).map(|c| probe::sdf(&c.shape, p)).fold(p.y - w.ground(p.x, p.z), f32::min) }
#[test] fn camera_never_in_geometry() {
    let (mut min, mut jump) = (9f32, 0f32);
    for seed in 0..6u64 { let w = arena(seed); let mut r = Rng::new(seed + 50); let mut t = T::new(Vec3::ZERO); t.s = spawn_in(&w, &mut r); let mut rig = CameraRig::default(); let mut ads = 0.0; let mut d0 = 0.0;
        for k in 0..6000 { if k % 40 == 0 { let a = r.range(-3.14, 3.14); t.i.mv = vec2(a.sin(), a.cos()); ads = if r.chance(0.3) { 1.0 } else { 0.0 } } t.i.yaw = wrap_angle(t.i.yaw + r.range(-0.12, 0.12)); t.i.pitch = (t.i.pitch + r.range(-0.08, 0.08)).clamp(-1.5, 1.5); t.i.jump_pressed = r.chance(0.02); t.i.crouch_pressed = r.chance(0.01); t.tick(&w); if r.chance(0.003) { rig.add_trauma(1.0) } if t.ev.iter().any(|e| matches!(e, MoveEvent::Landed { .. })) { rig.land(10.) } t.ev.clear();
            let c = rig.update(&cam_in(&t.s, ads), &w, DT); assert!(c.pos.is_finite() && c.rot.is_finite() && c.fov_y > 0.2); min = min.min(clear_of(&w, c.pos, &rig)); if k > 0 { jump = jump.max(rig.back - d0) } d0 = rig.back } }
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
    // a cell far smaller than any 1x1, part of the world, spinning: bounded frame-to-frame movement
    let mut w = flat(); for (k, (p, s)) in [(vec3(0., 2., 0.7), vec3(1.6, 4., 0.2)), (vec3(0., 2., -0.7), vec3(1.6, 4., 0.2)), (vec3(0.7, 2., 0.), vec3(0.2, 4., 1.6)), (vec3(-0.7, 2., 0.), vec3(0.2, 4., 1.6)), (vec3(0., 2.2, 0.), vec3(1.6, 0.2, 1.6))].into_iter().enumerate() { w.add(&Shape::boxy(Vec3::ZERO, s), p, Quat::IDENTITY, 1.0, Owner::Object(k as u32)); }
    let mut t = T::new(Vec3::ZERO); let mut rig = CameraRig::default(); let (mut j, mut m, mut p) = (0f32, 9f32, Vec3::ZERO); for k in 0..720 { t.i.yaw = wrap_angle(k as f32 * 0.01); t.i.pitch = (k as f32 * 0.013).sin() * 0.8; t.tick(&w); let c = rig.update(&cam_in(&t.s, 0.), &w, DT); if k > 1 { let l = (c.pos - p).length(); j = j.max(l) } p = c.pos; m = m.min(clear_of(&w, c.pos, &rig)) } println!("tight cell: max move {j:.3} m/frame, clearance {m:.3}"); assert!(m > 0.1 && j < 0.1);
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

fn boxed() -> PhysWorld { let mut w = flat(); for (k, (c, h)) in [(vec3(0.0, 2.0, 2.5), vec3(5.0, 4.0, 0.2)), (vec3(0.0, 2.0, -2.5), vec3(5.0, 4.0, 0.2)), (vec3(2.5, 2.0, 0.0), vec3(0.2, 4.0, 5.0)), (vec3(-2.5, 2.0, 0.0), vec3(0.2, 4.0, 5.0))].into_iter().enumerate() { w.add(&Shape::boxy(Vec3::ZERO, h), c, Quat::IDENTITY, 1.0, Owner::Piece(k as u32 + 1)); } w }
/// The view through the wall behind a boxed-in player: one piece, that piece only, and rivals outside stay as hidden as they were.
#[test] fn the_view_through_the_wall_behind_shows_no_rivals() {
    let w = boxed(); let mut r = pal_core::math::Rng::new(5); let (mut n, mut open, mut fail, mut far, mut leaks, mut looks, mut worst) = (0, 0, 0, 0.0f32, 0, 0, 0.0f32);
    for k in 0..6000 { let m = 2.4 - RADIUS - 0.01; let mut t = T::new(vec3(r.range(-m, m), 0.0, r.range(-m, m))); t.s.yaw = r.range(-3.14, 3.14); t.s.pitch = r.range(-0.4, 0.2); t.s.crouch = k % 5 == 0; let ads = if k % 4 == 0 { 1.0 } else { 0.0 }; let mut rig = CameraRig::default(); rig.see_through = true; let c = rig.update_with(&cam_in(&t.s, ads), &w, &|_| true, DT); n += 1;
        let side = yaw_right(t.s.yaw); let ty = (c.fov_y * 0.5).tan(); let sees = |q: Vec3, wide: f32| { let v = c.rot.inverse() * (q - c.pos); v.z < -c.near && (v.x / -v.z).abs() < ty * 1.6 * wide && (v.y / -v.z).abs() < ty * wide };
        let top = t.s.height(); if ads == 0.0 && ![t.s.pos + Vec3::Y * (top - 0.16), t.s.pos + Vec3::Y * (top - 0.4) + side * 0.22, t.s.pos + Vec3::Y * (top - 0.4) - side * 0.22].iter().all(|q| sees(*q, 1.0)) || rig.char_alpha < 0.5 { fail += 1 }
        let (o, d, _) = aim(&t.s, ads, &w, 100.0); let q = c.rot.inverse() * (o + d * 2.0 - c.pos); assert!((q.x / -q.z).abs() < 1e-3 && (q.y / -q.z).abs() < 1e-3, "crosshair and aim differ");
        // nothing but that one piece between the camera and the eye inside
        let Some(x) = rig.through else { assert!(w.line_clear(t.s.pos + Vec3::Y * 1.2, c.pos, |_| false)); continue }; open += 1; far = far.max(c.pos.distance(x.eye)); assert!(w.line_clear(x.eye, c.pos, |o| o == Owner::Piece(x.piece))); assert!(w.line_clear(t.s.pos + Vec3::Y * 1.2, x.eye, |_| false));
        for _ in 0..20 { let a = r.range(-3.14, 3.14); let e = T::new(vec3(a.sin(), 0.0, a.cos()) * r.range(3.0, 9.0)); if e.s.pos.x.abs() < 2.98 && e.s.pos.z.abs() < 2.98 { continue } looks += 1;
            // would this picture show any of the rival, with the wall gone?
            let pts = [1.7f32, 1.3, 0.9, 0.5, 0.1].iter().flat_map(|y| [-0.35f32, 0.0, 0.35].map(|x| e.s.pos + Vec3::Y * *y + side * x)); if pts.into_iter().any(|q| sees(q, 1.0) && w.line_clear(c.pos, q, |o| o == Owner::Piece(x.piece))) { leaks += 1; worst = worst.max(e.s.pos.length()); assert!(!seen_from(&w, x.eye, &e.s), "a boxed-in eye cannot see out") } } }
    println!("1x1: {n} views, through the wall {open}, camera at most {far:.2} m further out, own head or shoulders missing {:.1} %; rivals outside the picture would have shown: {leaks} of {looks}, all left out by seen_from", 100.0 * fail as f32 / n as f32); assert!(fail * 100 < n && open > 500);
}

/// Turning and strafing with the back to walls and corners of a real 1x1: the camera must not snap when the wall behind changes.
#[test] fn turning_in_a_corner_is_smooth() {
    let w = boxed(); let (mut worst, mut at, mut over, mut n) = (0.0f32, String::new(), 0, 0);
    for (x, z) in [(1.95, 1.95), (1.95, 1.5), (1.95, 0.0), (1.7, 1.9), (1.4, 1.4), (1.99, 1.0), (0.0, 0.0)] { for rate in [0.6f32, 1.5, 3.0] { let mut t = T::new(vec3(x, 0.0, z)); let mut rig = CameraRig::default(); rig.see_through = true; let mut p: Option<(Vec3, Vec3)> = None;
        for k in 0..900 { t.s.yaw = wrap_angle(k as f32 * rate * DT); let c = rig.update_with(&cam_in(&t.s, 0.), &w, &|_| true, DT); let rel = c.rot.inverse() * (c.pos - t.s.pos); if let Some((q, _)) = p { let l = (rel - q).length(); n += 1; if l > 0.06 { over += 1 } if l > worst { worst = l; at = format!("at ({x}, {z}) turning {rate} rad/s, yaw {:.2}, wall {:?}", t.s.yaw, rig.through.map(|t| t.piece)) } } p = Some((rel, c.pos)) } } }
    println!("1x1 turning: largest camera step in view space {worst:.3} m {at}; over 6 cm in {over} of {n} frames"); assert!(worst < 0.6);
}

/// At a locker beside a window: a wall behind, another at the right shoulder. The head must not stand in front of what is looked at.
#[test] fn the_head_never_covers_what_is_looked_at() {
    for (right, behind) in [(0.42f32, 0.5f32), (0.45, 0.8), (0.5, 1.0), (0.42, 1.2)] { let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(0.2, 4.0, 8.0)), vec3(right + 0.1, 2.0, 0.0), Quat::IDENTITY, 1.0, Owner::Object(0)); w.add(&Shape::boxy(Vec3::ZERO, vec3(8.0, 4.0, 0.2)), vec3(0.0, 2.0, behind + 0.1), Quat::IDENTITY, 1.0, Owner::Object(1));
        for p in [-0.6f32, -0.4, -0.2, 0.0] { let mut t = T::new(Vec3::ZERO); t.s.pitch = p; let mut rig = CameraRig::default(); let mut c = rig.update(&cam_in(&t.s, 0.0), &w, DT); for _ in 0..90 { c = rig.update(&cam_in(&t.s, 0.0), &w, DT) }
            let v = c.rot.inverse() * (t.s.pos + Vec3::Y * 1.64 - c.pos); let off = if v.z < -0.05 { (v.truncate().length() / -v.z).atan().to_degrees() - (0.15 / v.length()).min(1.0).asin().to_degrees() } else { 90.0 };
            println!("right {right} behind {behind} pitch {p}: camera {:.2} m away, edge of the head {off:.0} deg from the crosshair, opacity {:.2}", v.length(), rig.char_alpha); if v.length() < 1.2 && right < 0.5 { assert!(rig.char_alpha < 0.05, "covered") }; } }
    let w = flat(); let mut t = T::new(Vec3::ZERO); for p in -14..=14 { t.s.pitch = p as f32 * 0.1; let mut rig = CameraRig::default(); for _ in 0..90 { rig.update(&cam_in(&t.s, 0.0), &w, DT); } assert!(rig.char_alpha > 0.99, "in the open at {p}: {}", rig.char_alpha) }
}
/// Under a ramp, in a corner, in a box: the watched person is in the picture, unblocked, and the camera never flies through a wall.
#[test] fn watching_somebody_keeps_them_in_view() {
    use pal_core::math::Rng; let wall = |w: &mut PhysWorld, k: u32, p: Vec3, s: Vec3, q: Quat| { w.add(&Shape::boxy(Vec3::ZERO, s), p, q, 1.0, Owner::Piece(k)); };
    for case in 0..5 { let mut w = flat(); match case { 0 => wall(&mut w, 0, vec3(0.0, 2.0, 0.8), vec3(5.0, 0.2, 6.4), Quat::from_rotation_x(0.675)), 1 => wall(&mut w, 0, vec3(0.0, 2.0, -0.8), vec3(5.0, 0.2, 6.4), Quat::from_rotation_x(-0.675)),
            2 => { wall(&mut w, 0, vec3(0.0, 2.0, 0.6), vec3(5.0, 4.0, 0.2), Quat::IDENTITY); wall(&mut w, 1, vec3(0.6, 2.0, 0.0), vec3(0.2, 4.0, 5.0), Quat::IDENTITY) } _ => { for (k, (p, s)) in [(vec3(0.0, 2.0, 2.5), vec3(5.0, 4.0, 0.2)), (vec3(0.0, 2.0, -2.5), vec3(5.0, 4.0, 0.2)), (vec3(2.5, 2.0, 0.0), vec3(0.2, 4.0, 5.0)), (vec3(-2.5, 2.0, 0.0), vec3(0.2, 4.0, 5.0))].into_iter().enumerate() { wall(&mut w, k as u32, p, s, Quat::IDENTITY) } if case == 4 { wall(&mut w, 9, vec3(0.0, 4.0, 0.0), vec3(5.0, 0.2, 5.0), Quat::IDENTITY) } } }
        let mut r = Rng::new(5); let mut t = T::new(Vec3::ZERO); let mut cam = Watch::default(); let (mut last, mut step, mut near, mut cuts, mut out) = (None::<Vec3>, 0.0f32, 9.0f32, 0, 0);
        for f in 0..1200 { if f % 40 == 0 { t.s.yaw += r.range(-1.2, 1.2); t.s.pitch = r.range(-0.6, 0.9) } let c = cam.update(&cam_in(&t.s, 0.0), &w, &|_, _| true, DT); let head = t.s.pos + Vec3::Y * 1.5;
            let v = c.rot.inverse() * (head - c.pos); if !(v.z < -0.3 && (v.x / v.z).abs() < 0.3 && (v.y / v.z).abs() < 0.3 && w.line_clear(c.pos, head, |_| false)) { out += 1 } near = near.min(c.pos.distance(head));
            if let Some(l) = last { if cam.cut { cuts += 1 } else { step = step.max(c.pos.distance(l)) } } last = Some(c.pos); }
        println!("watch case {case}: nearest {near:.2} m, largest step {step:.2} m, cuts {cuts}, frames without a clear view {out} of 1200"); assert!(out == 0 && near > 1.2 && step < 0.6 && cuts < 12, "case {case}"); }
}

/// Shins look at the height where the person stands, not at the far edge of a big slab; boxes on their side or upside down still stop people.
#[test] fn leaning_floors_are_floors() {
    let mut late = vec![]; for deg in [3.0f32, 6.0, 10.0] { for way in [0.0f32, 0.7, 1.57, 2.4, 3.14, 4.7] { for size in [4.0f32, 8.0, 14.0] {
        let mut w = flat(); let q = Quat::from_rotation_y(0.3) * Quat::from_rotation_x(deg.to_radians()); let c = vec3(0.0, size * 0.15 + 0.3, 0.0); w.add(&Shape::boxy(Vec3::ZERO, vec3(size, 0.4, size)), c, q, 1.0, Owner::Object(0));
        let top = |x: f32, z: f32| w.raycast(vec3(x, 20.0, z), -Vec3::Y, 40.0, |_| false).map_or(0.0, |h| h.pos.y); let far = size * 0.42; let from = -yaw_dir(way) * far; let mut t = T::go(Vec2::Y, from.with_y(top(from.x, from.z) + 0.02)); t.i.yaw = way; t.s.yaw = way;
        let mut n = 0; while t.s.pos.dot(yaw_dir(way)) < far && n < 900 { t.tick(&w); n += 1 } let (secs, want) = (n as f32 * DT, 2.0 * far / RUN + 0.15); if secs > want * 1.05 { late.push(format!("{deg} deg, {size} m, way {way}: {secs:.2} s instead of {want:.2}")) } } } }
    assert!(late.is_empty(), "slow on {} slabs: {late:?}", late.len());
    for flip in [Quat::from_rotation_x(1.5708), Quat::from_rotation_z(1.5708), Quat::from_rotation_x(3.1416)] {
        let size = if flip.angle_between(Quat::from_rotation_x(3.1416)) < 0.1 { vec3(3.0, 0.7, 3.0) } else if (flip * Vec3::X).y.abs() > 0.9 { vec3(0.7, 3.0, 3.0) } else { vec3(3.0, 3.0, 0.7) };
        let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, size), vec3(0.0, 0.35, -5.0), flip, 1.0, Owner::Object(0)); let mut t = T::go(Vec2::Y, Vec3::ZERO); t.run(&w, 240);
        println!("box lying {:?}: stopped at z {:.2}, height {:.2}", flip.to_array(), t.s.pos.z, t.s.pos.y); assert!(t.s.pos.z > -3.5 + 0.2 && t.s.pos.y < 0.05, "walked into it: {}", t.s.pos); }
}

/// Driving: smooth over bumps, never inside a wall, never pushed in by the vehicle itself; a passenger aims past his own vehicle.
#[test] fn the_view_behind_the_wheel() {
    let mut w = flat(); let own = Owner::Prop((1 << 21) + 3); for k in 0..40 { w.add(&Shape::boxy(Vec3::ZERO, vec3(6.0, 9.0, 6.0)), vec3(if k % 2 == 0 { 7.5 } else { -7.5 }, 4.5, -(k as f32) * 7.0), Quat::IDENTITY, 1.0, Owner::Object(k)); }
    w.add(&Shape::boxy(Vec3::ZERO, vec3(16.0, 0.6, 8.0)), vec3(0.0, 4.2, -90.0), Quat::IDENTITY, 1.0, Owner::Object(99)); // a bridge
    let (mut rig, mut worst, mut clear, mut short, mut jerk) = (DriveRig::default(), 0.0f32, 99.0f32, 99.0f32, 0.0f32); let mut last: Option<(Vec3, f32)> = None; let mut body = None;
    for k in 0..900 { let t = k as f32 * DT; let v = 18.0; let bump = if (k / 20) % 2 == 0 { 0.12 } else { 0.0 }; let pos = vec3((t * 0.9).sin() * 2.0, bump, 10.0 - v * t); if let Some(b) = body.take() { w.remove(b) } body = Some(w.add(&Shape::boxy(Vec3::ZERO, vec3(2.2, 2.0, 5.8)), pos + Vec3::Y * 1.1, Quat::IDENTITY, 1.0, own));
        let i = DriveInput { pos, vel: vec3((t * 0.9).cos() * 1.8, 0.0, -v), yaw: (t * 0.7).sin() * 0.9, pitch: -0.18, up: 2.5, back: 7.4, own, fov_deg: 80.0 }; let c = rig.update(&i, &w, DT); let d = rig.reach();
        short = short.min(d); for q in w.overlap_owners(c.pos - 0.5, c.pos + 0.5) { if q != own { let _ = q; } } let mut cs = vec![]; w.capsule_contacts(c.pos, c.pos, 0.1, &mut cs, |o| o == own); if !cs.is_empty() { clear = 0.0 }
        if let Some((p, e)) = last { worst = worst.max((d - e).abs()); jerk = jerk.max(((c.pos.y - p.y) - 0.0).abs()) } last = Some((c.pos, d)) }
    println!("driving: nearest {short:.2} m, largest change of distance {worst:.2} m per frame, of height {jerk:.3} m, inside something: {}", clear == 0.0); assert!(clear > 0.0 && worst < 0.45 && short > 1.0);
    // a passenger in a closed box of a car
    let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(2.2, 2.4, 5.0)), vec3(0.0, 1.2, 0.0), Quat::IDENTITY, 1.0, own); let mut s = MoveState::spawn(vec3(0.0, 0.4, 0.0), 0.3, MoveMode::Vehicle); s.crouch = true; s.aboard = Some(own); let (o, d, hit) = aim(&s, 1.0, &w, 100.0);
    println!("passenger: aim starts at {o:.2}, reaches {:.1} m", o.distance(hit)); assert!((o - s.pos).length() > 1.2 && o.distance(hit) > 20.0 && d.is_finite());
    let mut rig = CameraRig::default(); rig.aboard = Some(own); let mut c = pal_core::scene::Camera::default(); for _ in 0..90 { c = rig.update(&cam_in(&s, 0.0), &w, DT) } let to = (c.pos - o).length(); assert!(rig.reach() > 4.0 && (to - rig.reach()).abs() < 0.2, "camera {to:.2} m from the aim point, reach {:.2}", rig.reach());
}

/// Nobody touches the mouse: the view comes round behind the way the vehicle takes, never jumps, and leaves the player's hand alone.
#[test] fn the_view_swings_behind_the_vehicle() {
    let mut r = DriveRig::default(); let (mut yaw, mut pitch, mut step) = (2.4f32, -0.5f32, 0.0f32); let nose = 0.3; let go = yaw_dir(nose + 0.4) * 15.0; for k in 0..60 { let (y, p) = r.follow(yaw, pitch, nose, go, -0.09, k < 5, DT); assert!(y == yaw && p == pitch); }
    for _ in 0..300 { let (y, p) = r.follow(yaw, pitch, nose, go, -0.09, false, DT); step = step.max(wrap_angle(y - yaw).abs()); (yaw, pitch) = (y, p) } println!("view {:.2} rad off the way, {step:.3} rad per frame at most, pitch {pitch:.2}", wrap_angle(yaw - nose - 0.4)); assert!(wrap_angle(yaw - nose - 0.4).abs() < 0.05 && step < 0.12 && (pitch + 0.09).abs() < 0.05);
    let still = yaw; for _ in 0..240 { yaw = r.follow(yaw, pitch, nose, -yaw_dir(nose) * 6.0, -0.09, false, DT).0 } assert!(wrap_angle(yaw - nose).abs() < 0.05 && wrap_angle(still - yaw).abs() > 0.3); assert_eq!(r.follow(1.0, 0.0, nose, Vec3::ZERO, -0.09, false, DT), (1.0, 0.0));
}

/// A machine that drives, turns and rocks: whoever stands on it stays on his place, a wall stops him, a jump keeps the speed.
#[test] fn a_moving_floor_takes_people_along() {
    let mut w = flat(); let place = |t: f32| { let a = t * 0.12; (vec3((a * 1.0).sin() * 9.0, 1.2 + (t * 2.0).sin() * 0.06, (a * 1.0).cos() * 9.0), Quat::from_rotation_y(a)) }; let me = vec3(0.6, 0.2, -0.9);
    let (p0, q0) = place(0.0); let mut id = w.add(&Shape::boxy(Vec3::ZERO, vec3(3.0, 0.4, 4.0)), p0, q0, 1.0, Owner::Object(7)); let mut t = T::new(p0 + q0 * me); t.s.grounded = true; let (mut off, mut fell, mut fast) = (0.0f32, 0, 0.0f32);
    for k in 1..=1800 { let (a, b) = (place((k - 1) as f32 * DT), place(k as f32 * DT)); w.remove(id); id = w.add(&Shape::boxy(Vec3::ZERO, vec3(3.0, 0.4, 4.0)), b.0, b.1, 1.0, Owner::Object(7)); let l = a.1.inverse() * (t.s.pos - a.0); t.s.floor_by += b.0 + b.1 * l - t.s.pos; t.s.floor_turn += 0.12 * DT; t.tick(&w); off = off.max((b.1.inverse() * (t.s.pos - b.0) - me).length()); if !t.s.grounded { fell += 1 } fast = fast.max(t.hs()); assert!(t.s.floor_by == Vec3::ZERO && t.s.floor_turn == 0.0) }
    println!("riding 30 s: at most {:.1} mm from his place, in the air {fell} ticks, own speed {fast:.3} m/s", off * 1000.0); assert!(off < 0.05 && fell == 0 && fast < 0.05);
    // a wall across the way holds him back
    let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(6.0, 4.0, 0.4)), vec3(0.0, 2.0, -3.0), Quat::IDENTITY, 1.0, Owner::Object(1)); let mut t = T::new(Vec3::ZERO); t.run(&w, 5); for _ in 0..240 { t.s.floor_by += vec3(0.0, 0.0, -0.02); t.tick(&w) } println!("held by a wall at z {:.2}", t.s.pos.z); assert!((-2.8 + RADIUS - 0.03..-2.3).contains(&t.s.pos.z));
    // jumping keeps the way of the floor
    let w = flat(); let mut t = T::new(Vec3::ZERO); t.run(&w, 5); t.s.floor_by = vec3(0.05, 0.0, 0.0); t.i.jump_pressed = true; t.tick(&w); println!("jumped off with {:.2} m/s", t.s.vel.x); assert!(t.s.vel.x > 2.4 && t.s.vel.x < 3.1);
}

/// A box on a slope: the walls stand low, the view passes over the own back wall, and that wall must not hide the body. Other people's walls stay solid.
#[test] fn own_low_walls_do_not_hide_the_body() {
    let mut w = flat(); for (k, (c, s)) in [(vec3(0.0, -0.4, 2.5), vec3(5.0, 4.0, 0.2)), (vec3(0.0, -0.4, -2.5), vec3(5.0, 4.0, 0.2)), (vec3(2.5, -0.4, 0.0), vec3(0.2, 4.0, 5.0)), (vec3(-2.5, -0.4, 0.0), vec3(0.2, 4.0, 5.0))].into_iter().enumerate() { boxy(&mut w, c, s, k as u32); }
    let t = T::new(vec3(0.0, 0.0, 0.5)); for own in [true, false] { let mut rig = CameraRig::default(); rig.see_through = true; for _ in 0..40 { rig.update_with(&cam_in(&t.s, 0.0), &w, &|_| own, DT); } println!("low wall, own {own}: lens {:.2} m back, veil behind {:.2}, in front {:.2}", rig.reach(), rig.veil(0), rig.veil(1)); assert!(if own { rig.veil(0) > 0.8 } else { rig.veil(0) == 0.0 } && rig.veil(1) == 0.0);
        // crouching behind the front wall: hidden for the lens and for the player, so not drawn while anything is faded. Between the lens and the back wall, or far off in the open: in sight with solid walls too
        let mut a = MoveState::spawn(vec3(0.0, 0.0, -3.0), 0.0, MoveMode::Ground); a.crouch = true; let mut near = MoveState::spawn(vec3(0.0, 0.0, 3.1), 0.0, MoveMode::Ground); near.crouch = true; let b = MoveState::spawn(vec3(0.0, 0.0, -20.0), 0.0, MoveMode::Ground); if own { assert!(!rig.shows(&w, &a), "seen through the own wall") } assert!(rig.shows(&w, &b) && rig.shows(&w, &near)); }
    // it comes and goes softly
    let mut rig = CameraRig::default(); rig.see_through = true; let mut t = T::new(vec3(0.0, 0.0, 0.5)); let (mut last, mut worst) = (None::<f32>, 0.0f32); for k in 0..240 { t.s.yaw = k as f32 * 0.03; rig.update_with(&cam_in(&t.s, 0.0), &w, &|_| true, DT); let v = rig.veil(0); if let Some(l) = last { worst = worst.max((v - l).abs()) } last = Some(v) } println!("veil changes by at most {worst:.2} per frame"); assert!(worst < 0.15);
}
/// Posts and rails do not push the camera in; the cone that may fade never holds anything solid.
#[test] fn posts_pass_and_walls_stay() {
    let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(0.12, 3.0, 0.12)), vec3(0.72, 1.5, 2.0), Quat::IDENTITY, 1.0, Owner::Object(0)); let t = T::new(Vec3::ZERO); let mut rig = CameraRig::default(); rig.indoor = true; rig.slim = true; for _ in 0..60 { rig.update(&cam_in(&t.s, 0.0), &w, DT); }
    println!("post behind: {:.2} m back, open {:.2}", rig.reach(), rig.open()); assert!(rig.reach() > 4.4 && rig.open() > 0.9);
    // the same post built by a player stops the view like any wall
    let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(0.12, 3.0, 0.12)), vec3(0.72, 1.5, 2.0), Quat::IDENTITY, 1.0, Owner::Piece(0)); let mut rig = CameraRig::default(); rig.indoor = true; rig.slim = true; for _ in 0..60 { rig.update(&cam_in(&t.s, 0.0), &w, DT); } assert!(rig.reach() < 2.0);
    // a 32 cm upright post passes too; the same thing lying behind him (a floor strip beside a stairwell) holds the lens
    let back = |size: Vec3, at: Vec3| { let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, size), at, Quat::IDENTITY, 1.0, Owner::Object(0)); let mut rig = CameraRig::default(); rig.indoor = true; rig.slim = true; for _ in 0..60 { rig.update(&cam_in(&t.s, 0.0), &w, DT); } rig.reach() };
    let (up, lying) = (back(vec3(0.31, 3.0, 0.31), vec3(0.72, 1.5, 2.0)), back(vec3(5.0, 0.25, 0.3), vec3(0.72, 1.7, 2.0))); println!("thick post: {up:.2} m back, floor strip: {lying:.2} m"); assert!(up > 4.4 && lying < 2.0);
    // rooms with walls all around: every point of the cone is outside every wall
    let mut r = Rng::new(77); let (mut n, mut used, mut bad) = (0, 0, 0); let mut sum = 0.0;
    for _ in 0..400 { let mut w = flat(); let mut walls = vec![]; for i in 0..5 { let s = vec3(r.range(1.5, 5.0), 3.0, 0.3); let p = vec3(r.range(-4.0, 4.0), 1.5, r.range(-4.0, 4.0)); let q = Quat::from_rotation_y(r.range(0.0, 3.1)); let near = q.inverse() * -p; if near.x.abs() < s.x * 0.5 + 0.5 && near.z.abs() < 0.65 { continue } w.add(&Shape::boxy(Vec3::ZERO, s), p, q, 1.0, Owner::Object(i)); walls.push((p, q, s * 0.5)) }
        let mut t = T::new(Vec3::ZERO); t.s.yaw = r.range(-3.1, 3.1); t.s.pitch = r.range(-0.7, 0.5); let mut rig = CameraRig::default(); rig.indoor = true; rig.slim = true; let mut c = rig.update(&cam_in(&t.s, 0.0), &w, DT); for _ in 0..40 { c = rig.update(&cam_in(&t.s, 0.0), &w, DT) }
        n += 1; let (d, o) = (rig.reach(), rig.open()); if o <= 0.0 { continue } used += 1; sum += o; let (f, x, y) = (c.rot * -Vec3::Z, c.rot * Vec3::X, c.rot * Vec3::Y);
        for _ in 0..300 { let z = r.range(0.0, 1.0) * (d - 0.35); let k = z / d; let a = r.range(0.0, 6.28); let q = c.pos + f * z - x * (0.34 * k) + (x * a.cos() + y * a.sin()) * (lerp(0.15, o, k) * r.range(0.0, 1.0).sqrt()); if walls.iter().any(|(p, r, h)| { let l = (r.inverse() * (q - *p)).abs(); l.cmplt(*h).all() }) { bad += 1 } } }
    println!("rooms: cone in {used} of {n} views, mean radius {:.2}, points inside a wall {bad} of {}", sum / used as f32, used * 300); assert!(used > n / 2 && bad == 0);
}
/// A door frame that brushes the right shoulder while the room behind is free does not hold the camera; an edge that comes in between brings it in fast, but not at once.
#[test] fn frames_do_not_hold_the_camera() {
    let post = |w: &mut PhysWorld, x: f32| { w.add(&Shape::boxy(Vec3::ZERO, vec3(1.0, 3.0, 0.3)), vec3(x + 0.5, 1.5, 0.45), Quat::IDENTITY, 1.0, Owner::Object(0)) };
    // walking through a door, its right edge anywhere between the body and well clear of the shoulder: [as before, now]
    let mut drop = [0.0f32; 2]; let mut jumps = [0; 2]; for (k, on) in [false, true].into_iter().enumerate() { for gap in 0..36 { let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(3.0, 3.0, 0.3)), vec3(0.42 + gap as f32 * 0.02 + 1.5, 1.5, 0.0), Quat::IDENTITY, 1.0, Owner::Object(0));
        let mut t = T::go(Vec2::Y, vec3(0.0, 0.0, 6.0)); let mut rig = CameraRig::default(); rig.indoor = on; rig.slim = on; let mut last = None::<f32>; for _ in 0..150 { t.tick(&w); rig.update(&cam_in(&t.s, 0.0), &w, DT); let d = rig.reach(); if let Some(l) = last { drop[k] = drop[k].max(l - d); if l - d > 1.0 { jumps[k] += 1 } } last = Some(d) } } }
    // the edge of an upper floor slides into the view while he climbs and looks down: the lens is never on the other side of it
    let (mut n, mut lost) = (0, 0); for k in 0..60 { let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(5.0, 0.25, 5.0)), vec3(0.0, 2.6, 2.6 + k as f32 * 0.02), Quat::IDENTITY, 1.0, Owner::Object(0)); let mut t = T::new(vec3(0.0, 0.0, -1.0)); t.s.pitch = -1.1; let mut rig = CameraRig::default(); rig.indoor = true; rig.slim = true;
        for f in 0..90 { t.s.pitch = -1.1 + f as f32 * 0.012; let c = rig.update(&cam_in(&t.s, 0.0), &w, DT); n += 1; let q = t.s.pos + Vec3::Y * t.s.height(); if [0.06, 0.36, 0.7, 1.1].iter().all(|d| !w.line_clear(q - Vec3::Y * *d, c.pos, |_| false)) { lost += 1 } } }
    println!("floor edge: lens behind it in {lost} of {n} frames"); assert_eq!(lost, 0);
    println!("36 doors: jumps over 1 m {} before, {} now; largest {:.2} m before, {:.2} m now", jumps[0], jumps[1], drop[0], drop[1]); assert!(jumps[0] > 0 && jumps[1] * 3 <= jumps[0]);
    let mut w = flat(); let t = T::new(Vec3::ZERO); let mut rig = CameraRig::default(); rig.indoor = true; rig.slim = true; for _ in 0..60 { rig.update(&cam_in(&t.s, 0.0), &w, DT); } let mut last = rig.reach(); let far = last; post(&mut w, 0.3); let (mut worst, mut n) = (0.0f32, 0); while rig.reach() > 0.6 && n < 60 { rig.update(&cam_in(&t.s, 0.0), &w, DT); worst = worst.max(last - rig.reach()); last = rig.reach(); n += 1 }
    println!("edge in between: from {far:.2} m in {n} frames, {worst:.2} m in one frame at most"); assert!(n >= 4 && n <= 12 && worst < far * 0.5);
}

/// Crouched in wheat the view rises softly over the ears; what the crosshair shows is what gets shot, at every distance and at every moment of the rise.
#[test] fn the_view_rises_over_a_crop_and_the_aim_with_it() {
    let w = flat(); let mut worst = 0.0f32;
    for (crop, crouch, want) in [(0.0f32, true, 1.24f32), (1.2, true, 1.45), (1.4, true, 1.65), (1.85, true, 2.10), (1.85, false, 2.10), (1.2, false, 1.76), (2.4, true, 1.24), (2.4, false, 1.76)] {
        let mut t = T::new(vec3(3.0, 0.0, 2.0)); t.i.yaw = 0.7; t.i.pitch = -0.1; t.s.crouch = crouch; t.s.see_over = true; let mut rig = CameraRig::default(); t.run(&w, 20); let (h0, mut last, mut step_max, mut slow) = (t.s.height(), None::<f32>, 0.0f32, 0);
        for k in 0..240 { if k == 30 { t.s.crop = crop } if k == 200 { t.s.crop = 0.0 } let ads = if (100..150).contains(&k) { 1.0 } else { 0.0 }; t.tick(&w); rig.raised = t.s.raised; let c = rig.update(&cam_in(&t.s, ads), &w, DT);
            let (o, d, _) = aim(&t.s, ads, &w, 300.0); let up = o.y - t.s.pos.y; if let Some(l) = last { if ads == 0.0 && !(100..=151).contains(&k) { step_max = step_max.max((up - l).abs()) } } last = Some(up); assert_eq!(t.s.height(), h0, "the body does not change");
            if k > 30 && k < 100 && (up - want).abs() > 0.05 { slow = k - 30 }
            if k == 99 || k == 199 { assert!((up - want).abs() < 0.01, "crop {crop}: {up:.2} instead of {want:.2}"); assert!((shoulder_of(&t.s, ads).1 - up).abs() < 1e-3) } if k == 149 { assert!((up - if crouch { 1.24 } else { 1.76 }).abs() < 1e-3, "aiming down sights stays as it is") }
            let m = t.s.pos + vec3(0.2, 1.0, -0.3); let mr = muzzle_ray(&t.s, m, o, d, o + d * 40.0, &w, 300.0); assert!(mr.origin.distance(m) < 1e-4, "the shot leaves from the muzzle as before");
            // the easing into and out of the sights is judged by `ads_and_fov_timing`; everywhere else the two lines are one
            if !(100..125).contains(&k) && !(150..175).contains(&k) { for far in [2.0f32, 5.0, 10.0, 40.0] { let q = c.rot.inverse() * (o + d * far - c.pos); let off = (vec2(q.x, q.y) / -q.z).length(); worst = worst.max(off); assert!(off < 1e-3, "crop {crop} tick {k}: crosshair beside the aim by {off:.4} at {far} m") } } }
        println!("crop {crop:.2} crouched {crouch}: view at {want:.2} m, within 5 cm after {slow} ticks, largest step {:.1} cm", step_max * 100.0); assert!(slow <= 24 && step_max < 0.06) }
    println!("crosshair against aim: {worst:.6}");
}
/// QA-019: legs in furniture. A seat (0.46 m high, 0.5 m deep) with a backrest, a small chair, a log and a boulder, approached from everywhere at a run, with and without a jump.
#[test] fn legs_stay_out_of_furniture() {
    let bx = |w: &mut PhysWorld, c: Vec3, size: Vec3| { w.add(&Shape::boxy(Vec3::ZERO, size), c, Quat::IDENTITY, 1.0, Owner::Object(0)); };
    let bench = |depth: f32, wide: f32, high: f32| { let mut w = flat(); bx(&mut w, vec3(0.0, high * 0.5, 0.0), vec3(wide, high, depth)); w.add(&Shape::Box { c: Vec3::ZERO, h: vec3(wide * 0.5, 0.23, 0.03), rot: Quat::IDENTITY }, vec3(0.0, high + 0.21, depth * 0.5 - 0.02), Quat::from_rotation_x(0.14), 1.0, Owner::Object(0)); w };
    let mut log = flat(); log.add(&Shape::Cyl { c: Vec3::ZERO, r: 0.3, h: 3.0 }, vec3(-1.5, 0.3, 0.0), Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2), 1.0, Owner::Object(0)); let mut rock = flat(); rock.add(&Shape::Sphere { c: Vec3::ZERO, r: 1.1 }, vec3(0.0, 0.1, 0.0), Quat::IDENTITY, 1.0, Owner::Object(0));
    for (name, w) in [("bench", bench(0.5, 1.8, 0.46)), ("chair", bench(0.45, 0.45, 0.46)), ("tall bench", bench(0.5, 1.8, 0.62)), ("log", log), ("rock", rock)] {
        let mut onto = 0u32;
        let (mut air, mut ground, mut worst, mut longest, mut runs) = (0u32, 0u32, 0.0f32, 0u32, 0u32); let mut show = String::new();
        for k in 0..6000u64 { let mut r = pal_core::math::Rng::new(k ^ 0x51); let a = r.range(-3.14, 3.14); let mut t = T::go(Vec2::Y, vec3(a.sin(), 0.0, a.cos()) * r.range(1.6, 3.0)); t.run(&w, 1); let d = vec3(r.range(-0.7, 0.7), 0.0, r.range(-0.5, 0.5)) - t.s.pos; t.i.yaw = (-d.x).atan2(-d.z); t.i.sprint = r.chance(0.7); let jump = if r.chance(0.6) { r.below(60) as i32 } else { -1 }; let turn = r.range(-1.5, 1.5); let mut n = 0u32; let mut bad = (false, false);
            for tick in 0..150 { if tick == jump { t.i.jump_pressed = true } t.i.yaw += turn / 60.0; t.tick(&w); let mut c = vec![]; w.capsule_contacts(t.s.pos + Vec3::Y * (RADIUS + 0.12), t.s.pos + Vec3::Y * (t.s.height() - RADIUS), RADIUS * 0.8, &mut c, |_| false); let deep = c.iter().max_by(|a, b| a.depth.total_cmp(&b.depth)).map_or((0.0, Vec3::ZERO), |c| (c.depth, c.nrm));
                if deep.0 > 0.12 { n += 1; if t.s.grounded { bad.1 = true } else { bad.0 = true } if deep.0 > worst { worst = deep.0; show = format!("run {k} tick {tick} jump {jump} at {:.2} v {:.1} grounded {} normal {:.2}", t.s.pos, t.s.vel, t.s.grounded, deep.1) } } }
            onto += (t.s.pos.y > 0.3) as u32; longest = longest.max(n); runs += (n > 0) as u32; air += bad.0 as u32; ground += bad.1 as u32 }
        println!("LEGS {name}: {onto} end on top of it, {runs} of 6000 runs deeper than 12 cm ({air} in the air, {ground} on the ground), deepest {worst:.2} m, longest {longest} ticks | {show}") }
}

/// Whoever can still walk is never carried away: ten seconds of running and jumping against a stack, from all sides.
#[test] fn a_bench_stops_a_slide_and_a_kerb_does_not() {
    for (high, stops) in [(0.15f32, false), (0.28, false), (0.46, true), (0.9, true)] { let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(3.0, high * 0.5, 0.25)), vec3(0.0, high * 0.5, -9.0), Quat::IDENTITY, 1.0, Owner::Object(0));
        let mut t = T::go(Vec2::Y, Vec3::ZERO); t.i.sprint = true; for _ in 0..40 { t.tick(&w) } t.i.crouch_pressed = true; let mut slid = false; for _ in 0..90 { t.tick(&w); slid |= t.s.slide > 0.0; if t.s.slide <= 0.0 && slid { break } }
        let past = t.s.pos.z < -9.3; println!("{high:.2} m high: slide ends at {:.2}", t.s.pos); assert!(slid && past != stops, "{high} m high, slid {slid}: ends at {:.2}", t.s.pos) }
}
#[test] fn a_wall_behind_a_truck_never_pushes_the_lens_into_it() {
    let size = vec3(2.24, 2.1, 5.8); let (up, back, rest) = DriveRig::view_of(size, false); let (mut inside, mut most, mut frames, mut worst) = (0, 0, 0, 0);
    // backing up to a house wall, looking ahead, along it and at the wall itself; and getting in where the wall already stands
    for turn in 0..16 { for start in [12.0f32, 3.4] { let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(12.0, 4.0, 0.3)), vec3(0.0, 4.0, start + 0.3), Quat::IDENTITY, 1.0, Owner::Object(0)); let mut r = DriveRig::default(); r.body = size; let mut run = 0;
        for n in 0..300 { let z = (n as f32 * DT * 4.0).min(start - 3.0); let c = r.update(&DriveInput { pos: vec3(0.0, 0.0, z), vel: if z < start - 3.0 { Vec3::Z * 4.0 } else { Vec3::ZERO }, yaw: turn as f32 * std::f32::consts::TAU / 16.0, pitch: rest, up, back, own: Owner::Object(9), fov_deg: 80.0 }, &w, DT); let d = c.pos - vec3(0.0, 0.0, z); frames += 1;
            if d.x.abs() < size.x * 0.5 + 0.1 && d.z.abs() < size.z * 0.5 + 0.1 && d.y < size.y + 0.1 { inside += 1; run += 1; most = most.max(run) } else { run = 0 } if c.pos.z > start { worst += 1 } } } }
    println!("truck at a wall: lens inside the body in {inside} of {frames} frames, {most} at a stretch, behind the wall {worst}"); assert!(inside == 0 && worst == 0);
}
#[test] fn a_boat_at_a_jetty_is_never_seen_from_under_water() {
    let mut w = hills(|_, _| -3.0); w.add(&Shape::boxy(Vec3::ZERO, vec3(2.5, 0.15, 20.0)), vec3(3.8, 0.95, 0.0), Quat::IDENTITY, 1.0, Owner::Object(0)); let (up, back, _) = DriveRig::view_of(vec3(2.0, 1.35, 5.3), true); let (mut low, mut close) = (9.0f32, 99.0f32);
    for k in 0..24 { for p in -10..=4 { let mut rig = DriveRig::default(); for _ in 0..30 { let c = rig.update(&DriveInput { pos: vec3(0.0, 0.05, 0.0), vel: Vec3::ZERO, yaw: k as f32 * std::f32::consts::TAU / 24.0, pitch: p as f32 * 0.1, up, back, own: Owner::Object(9), fov_deg: 80.0 }, &w, DT); low = low.min(c.pos.y); close = close.min(c.pos.with_y(0.0).length()); assert!(!c.pos.is_nan() && c.pos.y >= 0.4, "side {k} pitch {p}: lens at {:.2}", c.pos) } } }
    println!("lowest lens over the water {low:.2} m, never nearer than {close:.1} m to the middle of the boat");
}
#[test] fn the_way_out_never_leads_under_the_ground() {
    // a steep groove with a slab over it: straight up is blocked, so he is taken out along the face, whose edge stands above the direct line
    let groove = |x: f32| (x.abs() * 2.0).min(4.0); let mut w = hills(|x, _| groove(x)); w.add(&Shape::boxy(Vec3::ZERO, vec3(0.3, 0.1, 3.0)), vec3(0.0, 3.2, 0.0), Quat::IDENTITY, 1.0, Owner::Object(0));
    let mut t = T::new(vec3(0.0, 0.0, 0.0)); let mut straight = false;
    for n in 0..240 { if t.s.freeing.is_none() && t.s.pos.y < 3.0 { t.s.air.rest_for = 9.0 } t.tick(&w); straight |= t.s.freeing.is_some() && t.s.air.straight; let g = w.ground(t.s.pos.x, t.s.pos.z); assert!(t.s.pos.y > g - 0.03, "tick {n}: {:.2} m under the ground at {:.2}", g - t.s.pos.y, t.s.pos) }
    assert!(straight && t.s.pos.y > 3.9, "still in the groove at {:.2}, straight {straight}", t.s.pos);
}
#[test] fn a_walker_beside_a_stack_is_never_rescued() {
    let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(1.3, 2.6, 1.3)), vec3(0.0, 1.3, 0.0), Quat::from_rotation_y(0.4), 1.0, Owner::Object(0));
    for k in 0..24 { let a = k as f32 * std::f32::consts::TAU / 24.0; let at = vec3(a.sin(), 0.0, a.cos()) * 2.4; let mut t = T::go(Vec2::Y, at); t.s.yaw = a; t.i.yaw = a; for n in 0..600 { t.i.jump_pressed = n % 50 == 0; t.i.jump = n % 50 < 10; t.tick(&w); assert!(t.s.freeing.is_none(), "rescued from {:.2} after {n} ticks, side {k}", t.s.pos) } }
}

/// Getting in: behind the vehicle after 0.6 s even with the hand on the mouse, then the hand rules again. Crops: the lens is above them, never jumps, and comes down afterwards.
#[test] fn getting_in_and_driving_through_maize() {
    let mut r = DriveRig::default(); r.snap(); let (mut yaw, mut pitch, nose) = (2.0f32, -0.4f32, 0.3f32); for _ in 0..36 { (yaw, pitch) = r.follow(yaw + 0.002, pitch, nose, Vec3::ZERO, -0.09, true, DT) }
    println!("got in: {:.3} rad off the nose after 0.6 s", wrap_angle(yaw - nose)); assert!(wrap_angle(yaw - nose).abs() < 0.06 && (pitch + 0.09).abs() < 0.03); for _ in 0..3 { r.follow(yaw, pitch, nose, Vec3::ZERO, -0.09, true, DT); } assert_eq!(r.follow(1.0, 0.0, nose, Vec3::ZERO, -0.09, true, DT), (1.0, 0.0));
    let w = flat(); let own = Owner::Prop(7); for size in [vec3(2.24, 2.1, 5.8), vec3(1.98, 1.7, 3.5)] { let (up, back, rest) = DriveRig::view_of(size, false); let mut r = DriveRig::default(); let (mut last, mut step, mut low, mut first, mut end) = (f32::NAN, 0.0f32, 99.0f32, 0.0, 0.0);
        for k in 0..600 { r.over = if (60..300).contains(&k) { 2.5 } else { 0.0 }; let c = r.update(&DriveInput { pos: vec3(0.0, 0.0, -(k as f32) * 0.2), vel: vec3(0.0, 0.0, -12.0), yaw: 0.0, pitch: rest, up, back, own, fov_deg: 80.0 }, &w, DT); if last.is_finite() { step = step.max((c.pos.y - last).abs()) } last = c.pos.y; if k == 59 { first = c.pos.y } if (150..300).contains(&k) { low = low.min(c.pos.y) } end = c.pos.y }
        println!("maize 2.5 m: lens at {low:.2} m or higher, {step:.3} m per frame at most, {first:.2} m before and {end:.2} m afterwards"); assert!(low > 2.8 && step < 0.12 && (end - first).abs() < 0.05); }
    let (a, b) = (DriveRig::view_of(vec3(2.0, 1.35, 5.3), false), DriveRig::view_of(vec3(2.0, 1.35, 5.3), true)); assert!(b.0 > a.0 + 0.5 && b.1 > a.1);
}
#[test] fn two_in_one_spot_part_and_the_player_stays() {
    let w = flat(); let run = |a: Vec3, b: Vec3, player: bool, w: &PhysWorld| { let mut two = [T::new(a).s, T::new(b).s]; for s in &mut two { s.grounded = true } let mut out = vec![];
        for _ in 0..120 { let who = [0, 1].map(|k| Some(Stander { pos: two[k].pos, vel: Vec3::ZERO, player: player && k == 0 })); let was = two[0].pos; apart(&who, DT, &mut out); for (s, by) in two.iter_mut().zip(&out) { assert!(by.length() <= 1.5 * DT + 1e-5); nudge(s, *by, w); } if player { assert_eq!(was, two[0].pos) } }
        (two[0].pos, two[1].pos) };
    for b in [Vec3::ZERO, vec3(0.3, 0.0, 0.1), vec3(0.0, 0.0, -0.7)] { for player in [false, true] { let (p, q) = run(Vec3::ZERO, b, player, &w); assert!((p - q).length() > 0.9 && p.y == 0.0 && q.y == 0.0, "{b}: {p} {q}"); assert_eq!((p, q), run(Vec3::ZERO, b, player, &w)) } }
    // one floor above the other: left alone
    let mut out = vec![]; apart(&[Some(Stander { pos: Vec3::ZERO, vel: Vec3::ZERO, player: false }), Some(Stander { pos: Vec3::Y * 4.0, vel: Vec3::ZERO, player: false })], DT, &mut out); assert_eq!(out, [Vec2::ZERO; 2]);
}
#[test] fn a_push_ends_at_a_wall_and_at_an_edge() {
    let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(0.2, 4.0, 10.0)), vec3(1.0, 2.0, 0.0), Quat::IDENTITY, 1.0, Owner::Object(0)); let far = |w: &PhysWorld, by: Vec2, at: Vec3| { let mut s = T::new(at).s; s.grounded = true; for _ in 0..200 { nudge(&mut s, by, w); } s.pos };
    let p = far(&w, vec2(0.02, 0.0), Vec3::ZERO); assert!((0.45..0.54).contains(&p.x) && p.y == 0.0, "wall: {p}");
    let mut w = flat(); w.add(&Shape::boxy(Vec3::ZERO, vec3(4.0, 2.0, 4.0)), vec3(0.0, 1.0, 0.0), Quat::IDENTITY, 1.0, Owner::Object(0)); let p = far(&w, vec2(0.02, 0.0), vec3(0.0, 2.0, 0.0)); assert!(p.y == 2.0 && p.x <= 2.0 && p.x > 1.9, "edge: {p}");
    let p = far(&w, vec2(0.02, 0.0), vec3(-4.0, 0.0, 0.0)); assert!(p.y == 0.0 && p.x < -2.3, "never up: {p}");
    let w = hills(|x, _| x * 0.4); let p = far(&w, vec2(0.02, 0.0), Vec3::ZERO); assert!(p.x > 3.0 && (p.y - p.x * 0.4).abs() < 0.02, "slope: {p}");
}
/// Third animator, 24 Dec: is his body in the player's picture on a slope? Head of play: head and hips inside, never lower than the top edge of the health bar (652 of 720).
#[test] fn sliding_down_a_slope_he_stays_in_the_picture() {
    let bar = 1.0 - 2.0 * 652.0 / 720.0;
    for (name, crouch, sprint) in [("slide", true, true), ("sprint", false, true), ("crouched walk", true, false)] { for pitch in [0.0f32, 0.2, -0.2] { for deg in [0.0f32, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0] {
        let k = deg.to_radians().tan(); let mut hf = HeightField::flat(129, 4.0, 0.0); let (o, sp, n) = (hf.origin, hf.spacing, hf.n); for j in 0..n { for i in 0..n { hf.h[j * n + i] = (o.y + j as f32 * sp) * k } } let w = PhysWorld::new(hf);
        let mut t = T::go(Vec2::Y, vec3(0.3, 60.0 * k, 60.0)); t.i.sprint = sprint; t.i.pitch = pitch; let mut hill = Downhill::default(); let mut rig = CameraRig::default(); rig.indoor = true; rig.slim = true;
        let (mut low, mut out, mut under, mut n, mut near, mut nohead) = ([9.0f32; 2], 0, 0, 0, 9.0f32, 0);
        for f in 0..150 { if f == 60 && crouch { t.i.crouch_pressed = true } if name == "slide" && f > 62 && t.s.slide <= 0.0 { break } t.tick(&w); t.i.pitch = hill.tick(&t.s, t.i.pitch, false, DT); let mut ci = cam_in(&t.s, 0.0); ci.sprint |= t.s.slide > 0.0; rig.raised = t.s.raised; let c = rig.update(&ci, &w, DT); if f < 62 { continue }
            let body = match name { "slide" => [Vec3::Y * 0.69 + Vec3::Z * 0.376, Vec3::Y * 0.20], "sprint" => [vec3(0.0, 1.44, -0.13), Vec3::Y * 0.90], _ => [vec3(0.0, 1.22, -0.44), Vec3::Y * 0.62] };
            let q = if name == "slide" { Quat::from_rotation_x(-k.atan()) } else { Quat::IDENTITY };
            let ty = (c.fov_y * 0.5).tan(); let y = body.map(|p| { let v = c.rot.inverse() * (t.s.pos + q * p - c.pos); if v.z > -0.05 { -9.0 } else { v.y / -v.z / ty } });
            if name != "slide" || f > 62 + 20 { for i in 0..2 { low[i] = low[i].min(y[i]) } } n += 1; if y[1] < -1.0 { out += 1 } if y[0] < -1.0 { nohead += 1 } if y[0].min(y[1]) < bar { under += 1 } near = near.min(rig.reach()) }
        let px = |y: f32| 360.0 * (1.0 - y); println!("{name:14} look {pitch:+.1} slope {deg:2.0}: head lowest {:5.0} hips {:5.0} of 720; {n} frames, under the bar {under}, hips out {out}, head out {nohead}; camera nearest {near:.2} m", px(low[0]), px(low[1])); if name == "slide" && pitch <= 0.0 { assert!(nohead == 0 && (low[0] > bar) && (deg > 25.0 || low[1] > bar), "{deg} degrees, look {pitch}: {low:?}") }
    } } }
}
#[test] fn on_a_slippery_floor_one_slide_lasts() {
    assert!(slippery("south/barrel") && !slippery("south/barrel_stopper") && !slippery("south/barrel_rim"));
    // 90 m downhill at 6 degrees, then level
    let w = hills(|_, z| (z + 60.0).max(0.0) * 0.105); let go = |slick: bool| { let mut s = T::new(vec3(0.0, 90.0 * 0.105, 30.0)).s; s.grounded = true; let mut i = InputFrame { mv: Vec2::Y, sprint: true, ..Default::default() }; let m = MoveMods { slick, ..Default::default() }; let mut ev = vec![];
        for _ in 0..60 { step(&mut s, &i, &w, &m, DT, &mut ev) } i.crouch_pressed = true; step(&mut s, &i, &w, &m, DT, &mut ev); i.crouch_pressed = false; let from = s.pos; let mut top = 0.0f32; while s.slide > 0.0 && s.slide < 60.0 { step(&mut s, &i, &w, &m, DT, &mut ev); top = top.max(s.vel.with_y(0.0).length()) } (from.distance(s.pos), top, s.slide) };
    let (long, top, _) = go(true); let (short, ..) = go(false); println!("slippery: one slide of {long:.0} m, at most {top:.1} m/s; elsewhere {short:.0} m"); assert!(long > 150.0 && top < SLIDE_KICK + 0.15 && short < 40.0);
}
#[test] fn a_house_wall_behind_him_opens_without_blinking_and_shows_nobody() {
    assert!(house_wall("kit/suburb/wall_bay.b") && house_wall("kit/brick/inner_door") && !house_wall("kit/brick/floor_stairwell") && !house_wall("clutter/door_mat"));
    let mut w = flat(); for k in 0..8 { w.add(&Shape::boxy(Vec3::ZERO, vec3(5.0, 4.0, 0.2)), vec3(k as f32 * 5.0, 2.0, 0.0), Quat::IDENTITY, 1.0, Owner::Object(k)); }
    let mut rig = CameraRig::default(); rig.indoor = true; rig.see_through = true; let through = |o| matches!(o, Owner::Object(_)); let (mut shut, mut was, mut hidden, mut least) = (0, 0.0f32, 0, 9.0f32);
    // he runs along the wall with his back to it, swaying between 0.5 and 0.9 m from it
    for n in 0..600 { let t = n as f32 * DT; let mut s = T::new(vec3(1.0 + t * 3.0, 0.0, -0.8 + 0.2 * (t * 5.0).sin())).s; s.yaw = 0.0; rig.update_through(&cam_in(&s, 0.0), &w, &through, DT); let h = rig.holes(); let open = h[0].truncate().length();
        if n > 30 { assert!(h[0].z > 0.9 * open && h[2].w > 3.0, "tick {n}: {h:?} reach {}", rig.reach()); least = least.min(rig.reach()); if open < was - 0.3 { shut += 1 } let mut foe = s.clone(); foe.pos.z = 1.2; hidden += !rig.shows(&w, &foe) as u32; foe.pos.z = s.pos.z - 4.0; assert!(rig.shows(&w, &foe)) } was = open }
    println!("along a wall for 10 s: the wall shut {shut} times, lens never nearer than {least:.2} m, somebody behind it hidden in {hidden} of 569 frames"); assert!(shut == 0 && hidden == 569 && least > 1.2);
}
#[test] fn out_from_under_a_slab_the_lens_does_not_jump() {
    let mut w = flat(); boxy(&mut w, vec3(0.0, 1.5, -9.0), vec3(8.0, 0.4, 3.0), 1); let mut t = T::new(Vec3::ZERO); let mut rig = CameraRig::default(); rig.indoor = true; rig.slim = true; let mut i = InputFrame { mv: Vec2::Y, sprint: true, ..Default::default() }; let mut ev = vec![]; let (mut was, mut drop, mut near) = (f32::MAX, 0.0f32, f32::MAX);
    for n in 0..200 { i.crouch_pressed = n == 50; step(&mut t.s, &i, &w, &MoveMods::default(), DT, &mut ev); rig.update_with(&cam_in(&t.s, 0.0), &w, &|_| false, DT); let r = rig.reach(); if n > 20 { drop = drop.max(was - r); near = near.min(r) } was = r }
    println!("slab: he gets to {:.1}, lens never nearer than {near:.2} m, at most {drop:.2} m nearer from one frame to the next", t.s.pos.z); assert!(t.s.pos.z < -12.0 && near > 1.2 && drop < 0.6);
}

#[test]
fn glide_reverses_then_coasts_to_vertical() {
    let w = flat();
    let mut t = T::go(Vec2::Y, Vec3::Y * 500.);
    t.s.mode = MoveMode::Glide;
    t.run(&w, 180);
    assert!(t.s.vel.z < -19.);
    t.i.mv = -Vec2::Y;
    t.run(&w, 180);
    assert!(t.s.vel.z > 17. && t.s.vel.x.abs() < 0.2, "{:?}", t.s.vel);
    t.i.mv = Vec2::ZERO;
    let at = t.s.pos;
    t.i.yaw = 1.4;
    t.i.pitch = -1.2;
    t.tick(&w);
    assert!(t.s.vel.z > 16. && t.s.vel.z < 18.);
    t.run(&w, 220);
    assert!((6.0..10.0).contains(&(t.s.pos.z - at.z)));
    let stop = t.s.pos;
    t.run(&w, 120);
    assert_eq!(stop.x, t.s.pos.x);
    assert_eq!(stop.z, t.s.pos.z);
    assert!(t.s.pos.y < stop.y - 8.);
}

#[test]
fn swim_jump_boosts_and_reenters_water() {
    let w = hills(|_, _| -8.);
    let mut t = T::go(Vec2::Y, vec3(0., -SWIM_DEPTH, 0.));
    t.run(&w, 90);
    assert!(t.s.swimming);
    let from = t.s.pos;
    let speed = t.hs();
    t.i.jump_pressed = true;
    t.tick(&w);
    assert!(!t.s.swimming && -t.s.vel.z > speed * 1.5);
    let mut rise = 0.0f32;
    for _ in 0..90 {
        t.tick(&w);
        rise = rise.max(t.s.pos.y - from.y);
        if t.s.swimming { break }
    }
    assert!(t.s.swimming && (0.5*JUMP_APEX..0.90*JUMP_APEX).contains(&rise));
    assert!(from.z - t.s.pos.z > 3.0);
}
