//! Plants give way to whoever moves through them: a field of damped springs on the ground, one per metre, around the camera.
//! How long a lane stays open is a rule of play (Head of play, 24 Dec): see `lane`. It is the same at every graphics level and for players and bots.
//! Whoever hides in a crop gives himself away by moving fast; crouched, or standing still, he does not.
use pal_core::glam::*;

/// cells per side; must be a power of two and match `trace_at` in common.metal
pub const N: usize = 128;
/// people farther than this from the camera leave no trace
pub const REACH: f32 = 60.0;
/// metres that a value of 32767 stands for
const FULL: f32 = 1.5;
/// half the width of a lane, metres: sprinting and driving, running
const WIDTH: f32 = 1.7;
const NARROW: f32 = 1.0;

/// Half the width that a vehicle presses flat. Cells of a metre are too coarse for wheel tracks, so its lean carries how far a cell lies from the
/// middle: `TOP` there, `SLOPE` less per metre. Plants lie flat from 1.1 on, so nobody sees the difference; `wheels` in mesh.metal reads it back.
const CAR: f32 = 2.0;
const TOP: f32 = 1.485;
const SLOPE: f32 = 0.15;
/// a blast bends less than that, or it would look like a wheel track
const FLAT: f32 = 1.2;

/// What somebody leaves behind: how far the plants lean (metres), half the width, seconds fully open, seconds of standing up again.
struct Lane { lean: f32, half: f32, open: f32, rise: f32 }
fn ramp(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// Crouching (3.0 m/s) only stirs the stalks, running (5.6) opens 2 + 2 s, sprinting (7.8) 3 + 3 s, a vehicle 8 + 2 s. In between it blends.
fn lane(speed: f32, vehicle: bool) -> Lane {
    if vehicle { return Lane { lean: TOP, half: CAR, open: 8.0, rise: 2.0 } } let (run, sprint) = (ramp(3.4, 4.8, speed), ramp(5.9, 7.0, speed)); let mix = |a: f32, b: f32, c: f32| a + (b - a) * run + (c - b) * sprint;
    Lane { lean: mix(0.16, 0.90, 1.05), half: mix(1.0, NARROW, WIDTH), open: mix(0.0, 2.0, 3.0), rise: mix(0.8, 2.0, 3.0) }
}
/// Around somebody who stands still the plants are up again after this many seconds, however he came.
const HIDDEN: f32 = 1.6;

#[derive(Clone, Copy, Default)]
struct Cell { at: IVec2, off: Vec2, vel: Vec2, /// trodden to here, while `left` seconds remain; over the last `rise` of them it stands up
    want: Vec2, left: f32, rise: f32, near: f32, on: bool, /// trodden down by somebody passing: comes back slowly, so that a lane stays behind him; a blast swings instead
    slow: bool }
/// a push on its way outward: `age` seconds since it began
#[derive(Clone, Copy)]
struct Wave { p: pal_core::scene::PlantPush, age: f32 }
pub struct Trace { waves: Vec<Wave>, cells: Vec<Cell>, live: Vec<u32>, out: Vec<[i16; 4]> }
impl Default for Trace { fn default() -> Self { Trace { waves: Vec::new(), cells: vec![Cell::default(); N * N], live: Vec::new(), out: vec![[0; 4]; N * N] } } }

fn slot(p: IVec2) -> usize { let m = N as i32 - 1; (((p.y & m) as usize) * N) + (p.x & m) as usize }
fn pack(v: Vec2) -> [i16; 2] { let q = |x: f32| (x / FULL * 32767.0).clamp(-32767.0, 32767.0) as i16; [q(v.x), q(v.y)] }

impl Trace {
    pub fn clear(&mut self) { for &k in &self.live { if let Some(c) = self.cells.get_mut(k as usize) { *c = Cell::default() } if let Some(o) = self.out.get_mut(k as usize) { *o = [0; 4] } } self.live.clear(); self.waves.clear() }
    pub fn push(&mut self, p: pal_core::scene::PlantPush) { if self.waves.len() < 32 && p.radius > 0.1 && p.strength > 0.0 && p.pos.is_finite() && p.dir.is_finite() { self.waves.push(Wave { p: pal_core::scene::PlantPush { radius: p.radius.min(16.0), ..p }, age: 0.0 }) } }
    /// `movers`: feet, velocity on the ground, vehicle or not; those who stand still too. Returns whether anything bends.
    pub fn step(&mut self, eye: Vec2, dt: f32, movers: &[(Vec2, Vec2, bool)]) -> bool {
        let dt = dt.clamp(0.0, 1.0 / 15.0);
        for &k in &self.live { if let Some(c) = self.cells.get_mut(k as usize) { c.near = 0.0 } }
        for (p, v, vehicle) in movers { let speed = v.length(); if !(speed < 60.0) || p.distance(eye) > REACH { continue } let still = speed < 0.6; if still && *vehicle { continue } let Lane { lean, half, open, rise } = lane(speed, *vehicle); let half = if still { WIDTH } else { half };
            let ahead = v.normalize_or_zero(); let (lo, hi) = ((*p - half).ceil().as_ivec2(), (*p + half).floor().as_ivec2());
            for y in lo.y..=hi.y { for x in lo.x..=hi.x { let at = ivec2(x, y); let d = at.as_vec2() - *p; let l = d.length(); if l >= half { continue }
                let k = { let q = ((half - l) / (half * 0.5)).min(1.0); q * q * (3.0 - 2.0 * q) }; let s = slot(at); let (Some(c), Some(o)) = (self.cells.get_mut(s), self.out.get_mut(s)) else { continue };
                if still { if c.at == at && c.left > HIDDEN { c.left = HIDDEN; c.rise = HIDDEN * 0.75 } continue }
                if !c.on || c.at != at { if !c.on { self.live.push(s as u32) } *c = Cell { at, on: true, ..Cell::default() }; *o = [0; 4] }
                let want = if *vehicle { ahead * (TOP - SLOPE * d.perp_dot(ahead).abs()) } else { (d / l.max(0.3) * 0.22 + ahead) * (lean * k) }; if want.length_squared() >= c.want.length_squared() { c.want = want; c.slow = true } c.near = c.near.max(k); if open + rise > c.left { c.left = open + rise; c.rise = rise } } } }
        // the edge of each push runs outward and kicks every spring it passes once
        let (cells, out, live) = (&mut self.cells, &mut self.out, &mut self.live);
        self.waves.retain_mut(|w| { let r = w.p.radius; let front = |t: f32| if w.p.time > 0.01 { r * (t / w.p.time).min(1.0) } else { r }; let (a, b) = (if w.age > 0.0 { front(w.age) } else { -1.0 }, front(w.age + dt)); w.age += dt; let c0 = vec2(w.p.pos.x, w.p.pos.z);
            if c0.distance(eye) > REACH + r { return false } let (lo, hi) = ((c0 - b).ceil().as_ivec2(), (c0 + b).floor().as_ivec2());
            for y in lo.y..=hi.y { for x in lo.x..=hi.x { let at = ivec2(x, y); let d = at.as_vec2() - c0; let l = d.length(); if l <= a || l > b || at.as_vec2().distance(eye) > REACH { continue }
                let fall = 1.0 - (l / r).powi(6); /* nearly full strength up to the rim */ let full = 0.75 + 0.45 * (1.0 - l / (0.4 * r)).max(0.0); /* nearly flat only right at the blast */ let kick = full * (1.0 - (-0.9 * w.p.strength * fall).exp()) * 12.0;
                let dir = if w.p.dir.length_squared() > 1e-4 { w.p.dir.normalize() } else { d / l.max(0.3) }; let s = slot(at); let (Some(c), Some(o)) = (cells.get_mut(s), out.get_mut(s)) else { continue };
                if !c.on || c.at != at { if !c.on { live.push(s as u32) } *c = Cell { at, on: true, ..Cell::default() }; *o = [0; 4] }
                if kick > c.vel.dot(dir) { c.slow = false; c.left = 0.0; c.vel += dir * (kick - c.vel.dot(dir)) } } } b < r });
        let steps = (dt * 120.0).ceil().max(1.0) as u32; let h = dt / steps as f32; let (cells, out) = (&mut self.cells, &mut self.out);
        self.live.retain(|&k| { let (Some(c), Some(o)) = (cells.get_mut(k as usize), out.get_mut(k as usize)) else { return false };
            let gone = c.at.as_vec2().distance(eye) > REACH + 3.0; c.left = (c.left - dt).max(0.0); if c.left <= 0.0 { c.want = Vec2::ZERO } let goal = c.want * (c.left / c.rise.max(0.1)).min(1.0); let (w, z) = if c.slow { (14.0, 1.0) } else { (7.4, 0.38) };
            for _ in 0..steps { c.vel += ((goal - c.off) * (w * w) - c.vel * (2.0 * z * w)) * h; c.off += c.vel * h }
            let prev = [o[0], o[1]]; let still = c.left <= 0.0 && c.off.length_squared() < 1.6e-5 && c.vel.length_squared() < 4e-4;
            // one more frame at rest, so that the motion vectors end at zero as well
            if gone || (still && prev == [0; 2]) || !c.off.is_finite() { *c = Cell::default(); *o = [0; 4]; return false }
            let now = if still { [0; 2] } else { pack(if c.slow { c.off } else { c.off.clamp_length_max(FLAT) }) }; *o = [now[0], now[1], prev[0], prev[1]]; true });
        !self.live.is_empty()
    }
    pub fn table(&self) -> &[[i16; 4]] { &self.out }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(t: &Trace, x: i32, y: i32) -> f32 { let o = t.table()[slot(ivec2(x, y))]; vec2(o[0] as f32, o[1] as f32).length() / 32767.0 * FULL }
    #[test]
    fn a_push_runs_outward_bends_and_is_gone() {
        let mut t = Trace::default(); let dt = 1.0 / 60.0; t.push(pal_core::scene::PlantPush { pos: vec3(-20.0, 0.0, 10.0), radius: 5.5, strength: 3.0, time: 0.3, dir: Vec2::ZERO }); let (mut near, mut far, mut first, mut last) = (0.0f32, 0.0f32, [0; 2], 0);
        for i in 1..240 { t.step(vec2(-20.0, 0.0), dt, &[]); let (a, b) = (at(&t, -19, 10), at(&t, -16, 10)); if a > 0.02 && first[0] == 0 { first[0] = i } if b > 0.02 && first[1] == 0 { first[1] = i } near = near.max(a); far = far.max(b); if a.max(b) > 0.05 { last = i } }
        println!("near {near:.2} m, 4 m {far:.2} m, starts {first:?}, over 5 cm until {:.2} s", last as f32 * dt);
        assert!(first[1] > first[0] + 6 && near > far && far > 0.15 && near < FULL && last < 110); assert!(t.live.is_empty() && t.table().iter().all(|o| *o == [0; 4]));
    }
    #[test]
    fn a_runner_leaves_a_trace_and_standing_does_not() {
        let mut t = Trace::default(); let dt = 1.0 / 60.0; for i in 0..60 { t.step(Vec2::ZERO, dt, &[(vec2(-3.0 + i as f32 * 0.1, 4.0), vec2(6.0, 0.0), false)]) ; } let r = at(&t, 2, 4); /* on his track: since 24 Dec a running man's lane ends 1 m beside it */ t.clear();
        for _ in 0..60 { assert!(!t.step(Vec2::ZERO, dt, &[(vec2(3.0, 4.0), Vec2::ZERO, false)])) } println!("runner {r:.2} m"); assert!(r > 0.1);
    }
    /// The rule of play: seconds until the plants beside the track stand again, and nothing for somebody who crouches or has stopped.
    #[test]
    fn a_lane_lasts_as_long_as_the_rule_says() {
        let dt = 1.0 / 60.0; let lasts = |v: f32, vehicle: bool, stop: bool| { let mut t = Trace::default(); let mut last = 0.0f32; for i in 0..60 * 16 { let s = i as f32 * dt - 3.0; let x = if stop { (v * s).min(0.0) } else { (v * s).min(40.0) }; let v = if stop && s > 0.0 { 0.0 } else { v };
            t.step(Vec2::ZERO, dt, &[(vec2(x, 0.0), vec2(v, 0.0), vehicle)]); if at(&t, 0, 0) > 0.2 { last = s } } last };
        let (crouch, run, sprint, car, stopped) = (lasts(3.0, false, false), lasts(5.6, false, false), lasts(7.8, false, false), lasts(12.0, true, false), lasts(7.8, false, true)); println!("crouch {crouch:.1} run {run:.1} sprint {sprint:.1} vehicle {car:.1} stopped {stopped:.1}");
        assert!(crouch <= 0.0 && (3.0..4.3).contains(&run) && (4.8..6.3).contains(&sprint) && (8.8..10.3).contains(&car) && stopped < 2.0);
    }
    /// Flat over the whole width, and the distance from the middle can be read back; nothing outside, and a blast never looks like a wheel.
    #[test]
    fn a_car_presses_two_tracks() {
        let dt = 1.0 / 60.0; let mut t = Trace::default(); for i in 0..60 { t.step(Vec2::ZERO, dt, &[(vec2(-6.0 + i as f32 * 0.2, 0.0), vec2(12.0, 0.0), true)]); } let row = [-3, -2, -1, 0, 1, 2, 3].map(|y| at(&t, 0, y)); println!("across a car's lane {row:.2?}");
        let near = |a: f32, b: f32| (a - b).abs() < 0.01; assert!(near(row[3], TOP) && near(row[2], TOP - SLOPE) && near(row[4], TOP - SLOPE) && row[0] < 0.1 && row[6] < 0.1);
        t.clear(); t.push(pal_core::scene::PlantPush { pos: Vec3::ZERO, radius: 6.0, strength: 9.0, time: 0.0, dir: Vec2::ZERO }); let mut top = 0.0f32; for _ in 0..90 { t.step(Vec2::ZERO, dt, &[]); for y in -6..=6 { for x in -6..=6 { top = top.max(at(&t, x, y)) } } } println!("strongest blast {top:.2}"); assert!(top <= FLAT + 0.01);
    }
}
