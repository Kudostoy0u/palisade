//! The step into a pickaxe blow. The simulation owns it, the hit shapes stand on it and the animator draws it, so what others shoot at is what they see.
//! The movement capsule, the camera and the reach of the blow do not know about it.
use glam::{vec3, Vec3};

/// A blow under way: the struck point relative to the feet (world axes), his velocity, and the seconds until the hit (0 afterwards).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow { pub to: Vec3, pub vel: Vec3, pub left: f32 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrikeStep { /// how far the body has moved, horizontal, metres
    pub by: Vec3, goal: Vec3, k: f32, rest: f32, /// how deep he has to bend for this blow, 0..1
    far: f32 }

impl StrikeStep {
    pub const MAX: f32 = 0.45;
    const OUT: f32 = 0.13;
    const BACK: f32 = 0.26;
    /// blows that follow each other are struck from the same stance: this long without one before he steps back
    const HOLD: f32 = 0.10;
    /// The whole state as numbers, to send or to store: by x z, goal x z, how far in, rest, how deep. `from_parts` gives exactly the same state back.
    pub fn parts(&self) -> [f32; 7] { [self.by.x, self.by.z, self.goal.x, self.goal.z, self.k, self.rest, self.far] }
    /// Whatever arrives, the step stays within what `tick` can make itself.
    pub fn from_parts(p: [f32; 7]) -> Self {
        if p.iter().any(|x| !x.is_finite()) { return Self::default() }
        StrikeStep { by: vec3(p[0], 0.0, p[1]).clamp_length_max(Self::MAX), goal: vec3(p[2], 0.0, p[3]).clamp_length_max(Self::MAX), k: p[4].clamp(0.0, 1.0), rest: p[5].clamp(0.0, 9.0), far: p[6].clamp(0.0, 1.0) }
    }
    /// Where this blow wants the body: towards the point when it is out of reach, a little back when it is too close. Cast along this once, when the swing starts.
    pub fn want(b: Blow) -> Vec3 {
        let run = vec3(b.vel.x, 0.0, b.vel.z); let still = run.length() < 1.2;
        let now = vec3(b.to.x, 0.0, b.to.z); let then = now - run.clamp_length_max(5.6) * b.left.clamp(0.0, 0.2);
        let near = now.length().min(0.60); let d = if then.length() < near || now.dot(then) < 0.0 { now.normalize_or_zero() * near } else { then };
        let far = d.length(); if !far.is_finite() || !b.to.y.is_finite() || far < 0.05 { return Vec3::ZERO }
        // what arms, tool and lean cover by themselves at this height
        let (arm, dy, back) = if still { (1.10f32, b.to.y - 1.32, 0.30) } else { (0.94, b.to.y - 1.16, 0.24) };
        let cover = (arm * arm - dy * dy).max(if still { 0.25 } else { 0.20 }).sqrt();
        d / far * (far - cover).clamp(-back, if still { Self::MAX } else { 0.30 }) // on the run a longer step brings the tool into his own legs
    }
    /// One tick. `blow` only while a swing has a target; `can` = on foot, on the ground, free to move; `room` = free metres along `want` (from the cast).
    pub fn tick(mut self, blow: Option<Blow>, can: bool, room: f32, dt: f32) -> Self {
        if !can { return Self::default() }
        match blow {
            Some(b) => { let g = Self::want(b).clamp_length_max(room.clamp(0.0, Self::MAX)); self.rest = 0.0;
                self.goal = if self.k <= 0.0 { g } else { self.goal + (g - self.goal) * (1.0 - (-26.0 * dt).exp()) }; self.k = (self.k + dt / Self::OUT).min(1.0) }
            None => { self.rest += dt; if self.rest > Self::HOLD { self.k -= dt / Self::BACK } if self.k <= 0.0 { return Self::default() } }
        }
        self.by = self.goal * (self.k * self.k * (3.0 - 2.0 * self.k));
        // never closer than 0.45 m to the struck surface, whatever the point did since the swing began
        if let Some(b) = blow { let to = vec3(b.to.x, 0.0, b.to.z); let far = to.length(); if far > 1e-3 { let on = to / far; let over = self.by.dot(on) - (far - 0.45).max(0.0); if over > 0.0 { self.by -= on * over } } }
        if let Some(b) = blow { let to = vec3(b.to.x, 0.0, b.to.z); let q = to - vec3(b.vel.x, 0.0, b.vel.z).clamp_length_max(5.6) * b.left.clamp(0.0, 0.2) - self.by; let sh = vec3((q.length() - 0.20).max(0.0), b.to.y - 1.32, 0.0).length();
            self.far = (((sh - 0.84) * 1.15).clamp(0.0, 0.42) / 0.42).max(((1.05 - b.to.y) / 0.8).clamp(0.0, 1.0) * 0.6) }
        self
    }
    /// How far a swing carries head and chest away from where they are when he stands: (head, chest), on top of `by`. `t` = 0..1 through the swing action, `fwd` = where he faces.
    /// Also right for a swing that hits nothing: on the move he bows less into the empty air than into a blow. Measured on the drawn body; the animator's tests hold the two together.
    pub fn lean(&self, t: f32, moving: bool, fwd: Vec3) -> (Vec3, Vec3) {
        const K: [(f32, f32); 10] = [(0.10, 0.0), (0.20, 0.45), (0.25, 0.80), (0.30, 0.96), (0.37, 1.0), (0.45, 0.95), (0.55, 0.75), (0.67, 0.38), (0.80, 0.08), (0.92, 0.0)];
        if !(t > K[0].0 && t < K[9].0) { return (Vec3::ZERO, Vec3::ZERO) }
        let n = K.iter().position(|k| k.0 >= t).unwrap_or(9).max(1); let (a, b) = (K[n - 1], K[n]); let w = a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0); let f = self.far;
        let (out, down) = if moving && self.k <= 0.0 { (0.22, 0.19) } else if moving { (0.27 + 0.19 * f, 0.31 + 0.19 * f) } else { (0.29 + 0.20 * f, 0.20 + 0.15 * f) };
        let head = (fwd * out - Vec3::Y * down) * w; (head, head * 0.5)
    }
}

#[cfg(test)] mod tests { use super::*; const DT: f32 = 1.0 / 60.0;
    /// Runs `n` ticks; gives the state, the longest step, and how far it ever went beyond 0.45 m short of the point (0 = never)
    fn swing(mut s: StrikeStep, mut to: Vec3, vel: Vec3, room: f32, n: i32) -> (StrikeStep, f32, f32) { let (mut most, mut past) = (0.0f32, 0.0f32);
        for k in 0..n { s = s.tick(Some(Blow { to, vel, left: (0.15 - k as f32 * DT).max(0.0) }), true, room, DT); most = most.max(s.by.length()); let flat = vec3(to.x, 0.0, to.z); past = past.max(s.by.dot(flat.normalize_or_zero()) - (flat.length() - 0.45).max(0.0)); to -= vel * DT } (s, most, past) }
    #[test] fn never_too_far_never_past_the_target() { for r in 1..=27 { let r = r as f32 * 0.1; for a in 0..12 { let a = a as f32 * 0.5236; for y in [-0.4, 0.3, 0.9, 1.4, 2.0, 2.9] { for v in [0.0, 2.5, 5.6, 7.8] { let dir = vec3(a.cos(), 0.0, a.sin());
        if r - v * 0.15 < 0.3 && v > 0.0 { continue } // he stands in it by then: movement stops him before
        let (s, most, past) = swing(Default::default(), dir * r + Vec3::Y * y, dir * v, 9.0, 9); assert!(most <= StrikeStep::MAX + 1e-5, "{most} m at {r} m"); assert!(past <= 1e-4, "{past} m past, {r} m, {y} up, {v} m/s"); assert!(s.by.y == 0.0) } } } } }
    #[test] fn ends_at_exactly_zero() { let (mut s, ..) = swing(Default::default(), vec3(0.0, 1.35, -2.1), Vec3::ZERO, 9.0, 30); assert!((s.by.length() - StrikeStep::MAX).abs() < 1e-4);
        for _ in 0..5 { s = s.tick(None, true, 9.0, DT); assert!(s.by.length() > 0.44) } for _ in 0..20 { s = s.tick(None, true, 9.0, DT) } assert_eq!(s, StrikeStep::default()) }
    #[test] fn a_wall_and_a_fall_stop_it() { let (s, most, _) = swing(Default::default(), vec3(0.0, 1.35, -2.1), Vec3::ZERO, 0.12, 30); assert!(most <= 0.12 + 1e-5); assert_eq!(s.tick(None, false, 9.0, DT), StrikeStep::default()) }
    #[test] fn the_lean_begins_and_ends_at_nothing() { let s = StrikeStep { far: 1.0, ..Default::default() }; let f = Vec3::NEG_Z; for t in [-1.0, 0.0, 0.1, 0.92, 1.0, f32::NAN] { assert_eq!(s.lean(t, false, f).0, Vec3::ZERO) } let mut was = Vec3::ZERO; for n in 0..=30 { let h = s.lean(n as f32 / 30.0, false, f).0; assert!(h.length() < 0.65 && h.distance(was) < 0.25); was = h } assert_eq!(was, Vec3::ZERO) }
    #[test] fn there_and_back_as_numbers() { let mut s = StrikeStep::default(); let b = Blow { to: vec3(0.3, 1.1, -1.8), vel: vec3(0.0, 0.0, -2.0), left: 0.1 };
        for n in 0..60 { s = s.tick((n < 25).then_some(b), true, 9.0, DT); let q = StrikeStep::from_parts(s.parts()); assert!(q.by.distance(s.by) < 1e-6 && q.goal.distance(s.goal) < 1e-6 && (q.k, q.rest, q.far) == (s.k, s.rest, s.far), "tick {n}") }
        assert_eq!(StrikeStep::from_parts([f32::NAN; 7]), StrikeStep::default()); assert!(StrikeStep::from_parts([1e9; 7]).by.length() <= StrikeStep::MAX + 1e-5) }
    #[test] fn bad_numbers_do_nothing() { assert_eq!(StrikeStep::want(Blow { to: Vec3::NAN, vel: Vec3::ZERO, left: 0.1 }), Vec3::ZERO) }
}
