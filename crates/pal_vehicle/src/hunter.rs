//! A pilot who hunts: he climbs, looks for somebody in the open, dives, fires, pulls away and comes round again, and jumps out when the plane is done for.
//! He presses the same keys as a player, sees only along a clear line and uses neither luck nor time. The runs that measure how much a plane decides
//! (pal_app/examples/plane_matches.rs) fly with him; he aims better than most people, so what he reaches is an upper bound.
use crate::{fly::*, world::Car};
use pal_core::{math::*, *};
use pal_sim::Sim;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does { /// away from the ground, then round the middle of the match until somebody shows
    Seek, /// an attack run on this one
    Dive(ActorId), /// straight on after a run, to come back from far enough
    Away }
#[derive(Clone, Debug)]
pub struct Hunter { pub does: Does, /// ticks in this state, and without moving on the ground
    t: u32, stuck: u32, /// where he rolls to take off
    roll: Option<f32>, /// on the runway: towards its second end
    way: Option<bool>, /// attack runs so far
    pub runs: u32 }
/// An attack run starts from at least and at most so far away, fires from so near and ends here, m.
const FROM: (f32, f32) = (80.0, 330.0); const FIRE: f32 = 150.0; const END: f32 = 50.0;
/// He fires when the line of the nose passes this near, m.
const NEAR: f32 = 2.2;
/// Height above everything below: cruising, and the least in a dive.
const CRUISE: f32 = 40.0; const LEAST: f32 = 11.0;
/// Below this share of its health the plane is given up.
const GIVE_UP: f32 = 0.25;

/// Highest thing under a point: ground, water, roof, tree.
fn top(sim: &Sim, c: &Car, p: Vec3) -> f32 { let g = sim.phys.ground(p.x, p.z).max(c.water().unwrap_or(f32::MIN)); sim.phys.raycast(vec3(p.x, 260.0, p.z), Vec3::NEG_Y, 260.0, |o| o == c.owner()).map_or(g, |h| h.pos.y.max(g)) }

impl Default for Hunter { fn default() -> Self { Hunter { does: Does::Seek, t: 0, stuck: 0, roll: None, way: None, runs: 0 } } }
impl Hunter {
    fn to(&mut self, d: Does) { self.does = d; self.t = 0 }
    /// What he presses now. `foe` says who may be shot at; people in vehicles are left alone.
    pub fn input(&mut self, sim: &Sim, c: &Car, a: &Air, foe: impl Fn(ActorId) -> bool) -> InputFrame {
        let nose = a.nose(); let (ny, _) = dir_to_yaw_pitch(nose); let mut i = InputFrame { yaw: ny, ..Default::default() }; self.t += 1;
        let gas = |v: f32, want: f32| if v < want - 0.5 { 1.0 } else if v > want + 0.5 { -1.0 } else { 0.0 };
        let done = c.stage >= 2 || c.health < GIVE_UP * c.spec().health || c.fuel <= 0.0; let floor = top(sim, c, a.pos);
        self.stuck = if a.speed < 5.0 { self.stuck + 1 } else { 0 };
        match a.mode {
            Mode::Float | Mode::Sunk => { i.use_pressed = self.t % 20 == 0; return i }
            Mode::Ground => { if done || self.stuck > 480 { i.use_pressed = self.t % 20 == 0; i.mv.y = -1.0; return i }
                // the longest free run for the whole span, the smaller turn if two are alike
                let run = |yaw: f32| { let (d, r) = (yaw_dir(yaw), yaw_right(yaw)); [-5.2f32, 0.0, 5.2].iter().map(|s| sim.phys.raycast(a.pos + Vec3::Y * 1.6 + r * *s, d, 160.0, |o| o == c.owner()).map_or(160.0, |h| h.t)).fold(160.0, f32::min) };
                let yaw = *self.roll.get_or_insert_with(|| (-9..=9).map(|k| (run(ny + k as f32 * 0.1745) - (k as f32).abs(), ny + k as f32 * 0.1745)).fold((f32::MIN, ny), |a, b| if b.0 > a.0 { b } else { a }).1);
                // at the air station: along the middle of the runway, whichever way is longer
                let ((s, e), p) = ((crate::spawn::RUNWAY.0, crate::spawn::RUNWAY.1), vec2(a.pos.x, a.pos.z)); let d = (e - s).normalize_or(Vec2::X); let t = (p - s).dot(d); let len = s.distance(e); let yaw = if (0.0..len).contains(&t) && (p - s - d * t).length() < 45.0 { let on = *self.way.get_or_insert(t < len * 0.5); let q = s + d * (t + if on { 32.0 } else { -32.0 }) - p; dir_to_yaw_pitch(vec3(q.x, 0.0, q.y).normalize_or(nose)).0 } else { yaw };
                i.yaw = yaw; i.mv.y = if wrap_angle(yaw - ny).abs() > 0.5 && a.speed > 9.0 { 0.0 } else { 1.0 }; i.pitch = 0.2; return i }
            Mode::Air if self.stuck > 180 => { i.use_pressed = self.t % 20 == 0; return i } Mode::Air => {} }
        self.roll = None; self.way = None;
        // out, high enough for the glider
        if done { i.pitch = 0.2; i.mv.y = 1.0; i.use_pressed = a.pos.y - floor > 22.0 && self.t % 20 == 0; return i }
        // straight on until the wings are clear of the ground
        if a.pos.y - floor < 16.0 && self.does == Does::Seek { i.pitch = 0.22; i.mv.y = 1.0; return i }
        let flat = vec3(a.vel.x, 0.0, a.vel.z); let over = |most: i32| (0..=most * 4).map(|s| top(sim, c, a.pos + flat * (s as f32 * 0.25))).fold(floor, f32::max);
        let hold = |i: &mut InputFrame, y: f32| i.pitch = ((y - a.pos.y) * 0.035).clamp(-0.35, 0.42);
        let sees = |id: ActorId| sim.actors.get(id as usize).filter(|x| x.alive && x.mv.mode == MoveMode::Ground && x.line.is_none()).map(|x| x.mv.pos + Vec3::Y * 0.9).filter(|p| sim.phys.line_clear(a.pos + Vec3::Y * 1.5, *p, |o| o == c.owner()));
        // something stands in the way: up and to the side that is free for longer
        let free = |yaw: f32| { let d = look_dir(yaw, dir_to_yaw_pitch(a.vel.normalize_or(nose)).1.max(0.0)); sim.phys.raycast(a.pos + Vec3::Y * 1.5, d, 95.0, |o| o == c.owner()).map_or(95.0, |h| h.t) };
        if !matches!(self.does, Does::Dive(_)) && free(ny).min(free(ny + 0.10)).min(free(ny - 0.10)) < 90.0 { let k = if free(ny + 0.5) >= free(ny - 0.5) { 1.0 } else { -1.0 }; i.yaw = ny + 1.2 * k; i.pitch = 0.42; i.mv.y = 1.0; return i }
        match self.does {
            Does::Dive(id) => {
                let Some(p) = sees(id) else { self.to(Does::Away); hold(&mut i, over(4) + CRUISE); i.mv.y = 1.0; return i }; let d = p.distance(a.pos); let v = sim.actors.get(id as usize).map_or(Vec3::ZERO, |x| x.mv.vel); let lead = p + v * 0.30; let (y, h) = dir_to_yaw_pitch(lead - a.up() * 1.5 - a.pos); i.yaw = y; i.pitch = h; i.mv.y = gas(a.speed, 30.0);
                let at = (p - a.at(vec3(0.0, 1.5, -2.0))).normalize_or(nose).dot(nose); i.fire = d < FIRE && at > 0.0 && at.min(1.0).acos() * d < NEAR; if d < END || c.guns.hot || self.t > 720 || a.pos.y < over(1) + LEAST { self.to(Does::Away) }
            }
            Does::Away => { hold(&mut i, over(4) + CRUISE); i.mv.y = 1.0; if self.t > 330 { self.to(Does::Seek) } }
            Does::Seek => {
                let m = sim.storm.center; let r = vec3(m.x - a.pos.x, 0.0, m.y - a.pos.z); let (y, _) = dir_to_yaw_pitch(r.normalize_or(nose)); i.yaw = if r.length() > 170.0 { y } else { y + 1.7 }; hold(&mut i, over(4) + CRUISE); i.mv.y = gas(a.speed, 33.0);
                if self.t % 12 == 0 && a.pos.y > floor + CRUISE * 0.6 {
                    let near = sim.actors.iter().filter(|x| x.alive && x.mv.mode == MoveMode::Ground && foe(x.id)).filter_map(|x| { let v = x.mv.pos - a.pos; let d = v.length(); let turn = nose.angle_between(v); ((FROM.0..FROM.1).contains(&d) && turn < 1.4).then_some((d + turn * 120.0, x.id)) });
                    let mut near: Vec<(f32, ActorId)> = near.collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))); if let Some(t) = near.into_iter().take(6).find(|t| sees(t.1).is_some()) { self.runs += 1; self.to(Does::Dive(t.1)) }
                }
            }
        }
        i
    }
}
