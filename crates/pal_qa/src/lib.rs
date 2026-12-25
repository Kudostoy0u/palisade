//! QA harness: synthetic worlds, an InputFrame pilot over `Sim`, invariant checks and a pass/fail collector.
//! Tests may write public Sim fields to set a scene up; everything measured afterwards is driven only by InputFrames.
//!
//! **Start with** [`Rig`] (a small world with a match in it), [`Checks`] (collects every failure before it stops), [`Clips`] (what the camera saw
//! that it should not).
//!
//! **Not here:** tests of one crate alone: those stay in that crate.
use pal_core::*;
pub use pal_core;
/// Everything that needs the simulation. `--no-default-features` leaves only the controller and camera suites, so they run while the sim is mid-edit.
#[cfg(feature = "sim")] mod rig;
#[cfg(feature = "sim")] pub use rig::*;
#[cfg(feature = "sim")] pub use pal_sim;
/// Where a player gets on foot.
pub mod foot;
#[cfg(feature = "world")] pub mod hang;
#[cfg(feature = "world")] mod island;
#[cfg(feature = "world")] pub use island::*;

/// Ground height of the flat fixture: one build-grid level up, so floors and ramps meet the ground and it is not the sea.
pub const GROUND: f32 = GRID_H;

// ---------------------------------------------------------------- result collector
/// Records every criterion (ids from qa/TESTPLAN.md) so that one failure does not hide the remaining measurements.
/// True on the Linux build box (docs/ORG.md, "Where work runs"), false on a laptop, where simulations must never run side by side.
pub const BOX: bool = cfg!(target_os = "linux");
/// Run independent seeds: in parallel on the build box, one after another anywhere else. Results keep seed order.
pub fn seeds<T: Send>(r: std::ops::Range<u64>, f: impl Fn(u64) -> T + Sync + Send) -> Vec<T> { use rayon::prelude::*;
    // Build shared fixtures before the workers start: a worker that builds one inside a OnceLock can steal a job that waits for the same lock, and the run hangs.
    #[cfg(feature = "sim")] rig::small_registry();
    if BOX { r.into_par_iter().map(f).collect() } else { r.map(f).collect() } }
/// Off the build box this holds a process-wide lock while alive, so only one simulation runs at a time whatever --test-threads says.
/// Create it before any simulation work, and only one per test.
pub struct Checks { fails: Vec<String>, _turn: Option<std::sync::MutexGuard<'static, ()>> }
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
impl Checks {
    pub fn new() -> Self { Checks { fails: vec![], _turn: (!BOX).then(|| TURN.lock().unwrap_or_else(|e| e.into_inner())) } }
    pub fn ok(&mut self, id: &str, what: &str, pass: bool, detail: impl std::fmt::Display) {
        let l = format!("{} {id:7} {what}: {detail}", if pass { "PASS" } else { "FAIL" }); println!("{l}"); if !pass { self.fails.push(l) } }
    pub fn near(&mut self, id: &str, what: &str, got: f32, want: f32, frac: f32) { self.ok(id, what, (got - want).abs() <= want.abs() * frac + 1e-6, format!("{got:.3} (target {want:.3} +-{:.0}%)", frac * 100.0)) }
    pub fn within(&mut self, id: &str, what: &str, got: f32, lo: f32, hi: f32) { self.ok(id, what, got >= lo && got <= hi, format!("{got:.3} (allowed {lo:.3}..{hi:.3})")) }
    pub fn done(self) { assert!(self.fails.is_empty(), "\n{} criteria failed:\n{}\n", self.fails.len(), self.fails.join("\n")) }
}

/// Clear one-tick edges, keep held state.
pub fn release_edges(i: &mut InputFrame) { i.jump_pressed = false; i.crouch_pressed = false; i.fire_pressed = false; i.reload_pressed = false; i.use_pressed = false; i.select_slot = None; i.slot_delta = 0; i.drop_pressed = false;
    i.build_toggle = false; i.build_piece = None; i.rotate_pressed = false; i.cycle_material = false; i.edit_pressed = false; }
/// A still, grounded controller state (MoveState has private fields, so it cannot be written as a literal here).
pub fn standing(pos: Vec3, yaw: f32) -> pal_move::MoveState { let mut m = pal_move::MoveState::default(); m.pos = pos; m.yaw = yaw; m.grounded = true; m.ground_nrm = Vec3::Y; m.fall_from = pos.y; m }

/// CAM-07: a player turning, running, aiming and building at random with the real camera rig. Counts frames in which the picture would show a clip.
#[derive(Clone, Debug, Default)]
pub struct Clips { pub frames: usize, /// something solid between the camera and every part of the player
    pub behind: usize, /// part of the near plane inside geometry
    pub near: usize, /// inside the own body while it is still drawn
    pub body: usize, /// largest camera move in one frame that the player did not cause (m)
    pub jump: f32, pub first: Vec<String>, pub mean_back: f32 }
pub fn camera_walk(p: &pal_core::phys::PhysWorld, start: pal_core::Vec3, seed: u64, ticks: usize, stay: Option<f32>) -> Clips { use pal_core::*; use pal_move::*;
    let mut o = Clips::default(); let mut r = math::Rng::new(seed ^ 0xca3); let mut s = standing(start, r.range(-3., 3.)); let mut i = InputFrame { yaw: s.yaw, mv: vec2(0., 1.), ..Default::default() }; let mut rig = CameraRig::default(); let mut ev = vec![]; let mut buf = vec![]; let (mut spin, mut ads, mut build) = (0.0f32, 0.0f32, false); let mut aim_in = 0.0; let mut last: Option<(Vec3, Vec3)> = None;
    for t in 0..ticks { release_edges(&mut i); if r.chance(0.03) { spin = r.range(-6.0, 6.0) } if r.chance(0.03) { spin = 0.0 } i.yaw += spin / 60.0; if r.chance(0.02) { i.pitch = r.range(-1.3, 1.3) } if r.chance(0.02) { i.mv = vec2(r.range(-1., 1.), r.range(-1., 1.)).clamp_length_max(1.0) } if r.chance(0.01) { i.sprint = !i.sprint } if r.chance(0.01) { i.jump_pressed = true } if r.chance(0.004) { i.crouch_pressed = true } if r.chance(0.01) { aim_in = 1.0 - aim_in } if r.chance(0.01) { build = !build } ads += (aim_in - ads).clamp(-0.14, 0.14);
        if let Some(reach) = stay { let d = start - s.pos; if d.with_y(0.0).length() > reach { let (y, _) = math::dir_to_yaw_pitch(d.with_y(0.0)); i.yaw = y; i.mv = vec2(0., 1.) } }
        let a = s.pos; step(&mut s, &i, p, &MoveMods { ads, ..Default::default() }, 1.0 / 60.0, &mut ev); ev.clear(); let cam = rig.update(&CamInput { pos: s.pos, yaw: i.yaw, pitch: i.pitch, mode: s.mode, crouch: s.crouch, sprint: s.sprinting, ads, scoped: false, building: build, fov_deg: 80.0, kick: Vec2::ZERO, vel: s.vel }, p, 1.0 / 60.0); o.frames += 1;
        let head = s.pos + Vec3::Y * (s.height() - 0.42); // clear from any part of the body, the shoulder or just above the head: a door jamb crossing one line is normal, being cut off from all of them is not
        let side = math::yaw_right(i.yaw); let bad_line = [head, s.pos + Vec3::Y * 0.6, s.pos + Vec3::Y * (s.height() + 0.45), head + side * 0.34, head - side * 0.34, head + side * 0.7, s.pos + Vec3::Y * (s.height() + 0.1) + side * 0.34].iter().all(|b| !p.line_clear(*b, cam.pos, |_| false)); let v = (cam.fov_y * 0.5).tan(); let corner = cam.near * (1.0 + v * v * (1.0 + 1.6 * 1.6)).sqrt(); p.capsule_contacts(cam.pos, cam.pos + Vec3::Y * 1e-3, corner, &mut buf, |_| false); let deep = buf.iter().fold(0.0f32, |m, c| m.max(c.depth)); let bad_near = deep > 0.003; let c = cam.pos - s.pos; let axis = (c - Vec3::Y * c.y.clamp(0.3, s.height() - 0.2)).length(); let bad_body = axis < 0.3 && rig.char_alpha > 0.15;
        o.behind += bad_line as usize; o.near += bad_near as usize; o.body += bad_body as usize; o.mean_back += (cam.pos - s.pos).length(); if let Some((lc, lp)) = last { let _ = lp; o.jump = o.jump.max((cam.pos - lc).length() - (s.pos - a).length() - (spin.abs() / 60.0) * 5.8) } last = Some((cam.pos, s.pos)); if (bad_line || bad_near || bad_body) && o.first.len() < 2 { o.first.push(format!("seed {seed} tick {t}: player {:.2} yaw {:.2} pitch {:.2} ads {ads:.1} cam {:.2} line {bad_line} near {deep:.3} body {bad_body}", s.pos, i.yaw, i.pitch, cam.pos)) } }
    o.mean_back /= o.frames.max(1) as f32; o }
/// Adds up many walks and reports them as CAM-07.
pub fn report_clips(c: &mut Checks, what: &str, v: &[Clips]) { let f: usize = v.iter().map(|x| x.frames).sum(); let s = |g: fn(&Clips) -> usize| v.iter().map(g).sum::<usize>(); let ex: Vec<&String> = v.iter().flat_map(|x| &x.first).take(3).collect(); let back = v.iter().map(|x| x.mean_back).sum::<f32>() / v.len().max(1) as f32; c.ok("CAM-07", what, f > 0 && s(|x| x.behind) + s(|x| x.near) + s(|x| x.body) == 0, format!("{f} frames, behind a wall {}, near plane in geometry {}, inside drawn body {}, mean distance {back:.2} m {ex:?}", s(|x| x.behind), s(|x| x.near), s(|x| x.body))) }
