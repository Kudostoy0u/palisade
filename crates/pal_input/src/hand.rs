//! A scripted hand on the mouse, for films and tests that must feel like a player.
//!
//! Everything it does ends in [`Input::motion`], the call that real mouse events make, so sensitivity, aim, scope and build speeds and the
//! inverted axis act on it. It never touches the view. No clock and no system randomness: same seed and same frames, same movement.
use crate::input::{Input, LookCx};
use glam::*;
use pal_core::math::{self, Rng};
use std::collections::VecDeque;

/// What the hand's owner sees this frame. Angles are (yaw, pitch) in radians.
#[derive(Clone, Copy, Debug)]
pub struct Sight { /// where the crosshair points now, kick of the gun included
    pub view: Vec2, /// where it would have to point; None while the target cannot be seen
    pub target: Option<Vec2>, /// the same facts that the game gives to `Input::look` this frame
    pub cx: LookCx }

/// Reaction time in seconds, drawn once per target.
const REACTION: (f32, f32) = (0.2, 0.3);
/// The arm as a spring: how fast it is (rad/s), and damping below 1, which makes it run past the target by about a tenth and come back.
const SPEED: f32 = 13.0; const DAMPING: f32 = 0.6;
/// Share of a steady movement that a player foresees. The rest, and every change of direction, is seen late.
const FORESIGHT: f32 = 0.95;
/// Fastest turn of a hand, and the fastest target it can follow, rad/s.
const FASTEST: f32 = 14.0; const FASTEST_TARGET: f32 = 6.0;
/// Nobody holds the crosshair still: it wanders this far (rad, 0.004 = 8 cm at 20 m).
const WANDER: f32 = 0.004;
/// Seconds over which the speed of the target is judged.
const JUDGE: f32 = 0.1;

/// One movement of `mouse`: a number of counts, spread over time.
struct Stroke { counts: DVec2, sent: DVec2, t: f32, secs: f32 }
/// Following a target.
struct Follow { left: f32, t: f32, reaction: f32, /// when the target was seen where
    seen: VecDeque<(f32, Vec2)>, /// turning speed of the hand, rad/s
    speed: Vec2, wander: Vec2, wander_to: Vec2, wander_left: f32, /// share of a count that is still owed
    owed: DVec2 }

pub struct Hand { rng: Rng, strokes: Vec<Stroke>, follow: Option<Follow> }
impl Hand {
    pub fn new(seed: u64) -> Hand { Hand { rng: Rng::new(seed), strokes: vec![], follow: None } }
    /// Move by (dx, dy) counts, right and down positive, within `secs`: slow, fast, slow, like an arm. 0 s = all in the next frame. Several
    /// movements add up, also with `follow`.
    pub fn stroke(&mut self, dx: f64, dy: f64, secs: f32) {
        if dx.is_finite() && dy.is_finite() && secs.is_finite() { self.strokes.push(Stroke { counts: dvec2(dx, dy), sent: DVec2::ZERO, t: 0.0, secs }) }
    }
    /// Follow the target of `Sight` for `secs`: late by the reaction time, past it, back, never quite on it. Replaces an earlier target.
    pub fn follow(&mut self, secs: f32) {
        let reaction = self.rng.range(REACTION.0, REACTION.1);
        self.follow = Some(Follow { left: secs, t: 0.0, reaction, seen: VecDeque::new(), speed: Vec2::ZERO, wander: Vec2::ZERO, wander_to: Vec2::ZERO, wander_left: 0.0, owed: DVec2::ZERO });
    }
    /// Stop following. Movements of `stroke` go on.
    pub fn rest(&mut self) { self.follow = None }
    pub fn following(&self) -> bool { self.follow.is_some() }
    /// Once per rendered frame, before the game reads `Input::look`.
    pub fn step(&mut self, dt: f32, sight: Option<Sight>, input: &mut Input) {
        if !(dt > 0.0 && dt.is_finite()) { return }
        let mut counts = DVec2::ZERO; for s in &mut self.strokes { counts += s.step(dt) } self.strokes.retain(|s| s.t < s.secs);
        if let (Some(f), Some(s)) = (&mut self.follow, sight) { counts += f.step(dt, &s, input.count(&s.cx), &mut self.rng) }
        if let Some(f) = &mut self.follow { f.left -= dt; if f.left <= 1e-4 { self.follow = None } }
        if counts != DVec2::ZERO { input.motion(counts.x, counts.y) }
    }
}
impl Stroke {
    /// Counts of this frame. A mouse sends whole counts; the last frame brings whatever is missing, so the sum is exact at every frame rate.
    fn step(&mut self, dt: f32) -> DVec2 {
        self.t += dt; if self.t >= self.secs - 1e-4 { self.t = self.secs; return self.counts - self.sent }
        let u = (self.t / self.secs) as f64; let part = u * u * u * (10.0 + u * (6.0 * u - 15.0));
        let now = (self.counts * part).round(); let d = now - self.sent; self.sent = now; d
    }
}
impl Follow {
    /// Place and speed of the target as the player knows them: `reaction` seconds old. None before anything has got through.
    fn known(&self) -> Option<(Vec2, Vec2)> {
        let at = |t: f32| self.seen.iter().rev().find(|s| s.0 <= t + 1e-4); let now = self.t - self.reaction;
        let b = at(now)?; let a = at(now - JUDGE).or(self.seen.front())?;
        // Out of sight for a moment: the last place counts, not a guess where it may have gone.
        let gone = now - b.0 > 0.06; let speed = if gone || b.0 - a.0 < 0.02 { Vec2::ZERO } else { (b.1 - a.1) / (b.0 - a.0) };
        Some((b.1, speed.clamp_length_max(FASTEST_TARGET)))
    }
    /// Counts of this frame; `count` is the turn that one count gives.
    fn step(&mut self, dt: f32, s: &Sight, count: DVec2, rng: &mut Rng) -> DVec2 {
        self.t += dt;
        if let Some(p) = s.target.filter(|p| p.is_finite()) {
            // Yaw jumps at half a turn; kept without the jump the speed comes out right.
            let last = self.seen.back().map_or(s.view.x, |l| l.1.x); self.seen.push_back((self.t, vec2(last + math::wrap_angle(p.x - last), p.y)));
        }
        while self.seen.len() > 1 && self.seen.get(1).is_some_and(|n| n.0 < self.t - REACTION.1 - JUDGE) { self.seen.pop_front(); }
        self.wander_left -= dt; if self.wander_left <= 0.0 { self.wander_left = rng.range(0.25, 0.6); self.wander_to = rng.in_disc() * WANDER }
        self.wander += (self.wander_to - self.wander) * (1.0 - (-6.0 * dt).exp());
        let Some((place, speed)) = self.known() else { return DVec2::ZERO }; let lead = speed * FORESIGHT;
        let aim = place + lead * self.reaction + self.wander; let gap = vec2(math::wrap_angle(aim.x - s.view.x), aim.y - s.view.y);
        // Small steps, so that a slow frame does not make the spring swing.
        let n = (dt * 240.0).ceil().clamp(1.0, 64.0); let h = dt / n; let mut turn = Vec2::ZERO;
        for _ in 0..n as u32 { self.speed += ((gap - turn) * SPEED - (self.speed - lead) * (2.0 * DAMPING)) * SPEED * h; self.speed = self.speed.clamp_length_max(FASTEST); turn += self.speed * h }
        if count.x == 0.0 || count.y == 0.0 { return DVec2::ZERO }
        self.owed += turn.as_dvec2() / count; let whole = self.owed.round(); self.owed -= whole; whole
    }
}

#[cfg(test)]
mod t { use super::*; use crate::prefs::Prefs;
    /// The view of a player whose hand follows `target(t)`, frame by frame, through the real look path.
    fn run(seed: u64, fps: f32, secs: f32, cx: LookCx, target: impl Fn(f32) -> Option<Vec2>) -> Vec<(f32, Vec2)> {
        let mut input = Input::new(); let mut hand = Hand::new(seed); let (mut view, mut v, dt) = (Vec2::ZERO, vec![], 1.0 / fps); hand.follow(secs);
        for i in 0..(secs * fps) as u32 { let t = i as f32 * dt; hand.step(dt, Some(Sight { view, target: target(t), cx }), &mut input); view += input.look(dt, &cx); v.push((t + dt, view)) }
        v
    }
    fn situations() -> Vec<(Prefs, LookCx)> {
        let mut slow = Prefs::default(); slow.base.sens = 0.37; slow.base.ads_sens = 0.6; slow.base.scope_sens = 0.4; slow.base.build_sens = 1.4; slow.base.invert_y = true;
        let cx = LookCx::default(); let all = [cx, LookCx { ads: 1.0, zoom: 0.6, ..cx }, LookCx { ads: 0.4, zoom: 0.28, scoped: true, ..cx }, LookCx { building: true, ..cx }];
        [Prefs::default(), slow].into_iter().flat_map(|p| all.map(|c| (p.clone(), c))).collect()
    }

    #[test] fn a_stroke_turns_the_view_like_the_same_counts_from_a_real_mouse() {
        for (prefs, cx) in situations() { for fps in [30.0f32, 60.0, 144.0] { for (dx, dy, secs) in [(800.0, -120.0, 0.4), (-37.0, 5.0, 0.0), (3.0, 2000.0, 1.3), (12.5, -0.25, 0.2)] {
            let dt = 1.0 / fps; let turn = |i: &mut Input| i.look(dt, &cx).as_dvec2();
            // The mouse: what the window passes on from each `DeviceEvent::MouseMotion`, many small events and all of them in one frame.
            let mut mouse = Input::with(prefs.clone()); for _ in 0..50 { mouse.motion(dx / 50.0, dy / 50.0) } let real = turn(&mut mouse);
            let mut input = Input::with(prefs.clone()); let mut hand = Hand::new(1); hand.stroke(dx, dy, secs); let mut got = DVec2::ZERO; let mut frames = 0;
            while !hand.strokes.is_empty() { hand.step(dt, None, &mut input); got += turn(&mut input); frames += 1 }
            assert!((got - real).length() < 1e-5 * (1.0 + real.length()), "{got} {real} at {fps}"); assert!(real.length() > 0.0);
            assert!((frames as f32 - (secs * fps).ceil().max(1.0)).abs() <= 1.0, "{frames} frames for {secs} s at {fps}");
        } } }
    }
    #[test] fn a_stroke_is_whole_counts_with_a_slow_start_and_end() {
        let mut hand = Hand::new(1); let mut input = Input::new(); hand.stroke(300.0, 40.0, 0.5); let mut v = vec![];
        for _ in 0..30 { hand.step(1.0 / 60.0, None, &mut input); v.push(input.take_look()) }
        assert!(v.iter().all(|d| d.x.fract() == 0.0 && d.y.fract() == 0.0)); assert_eq!(v.iter().sum::<Vec2>(), vec2(300.0, 40.0));
        let fastest = v.iter().map(|d| d.x).fold(0.0, f32::max); assert!(v[0].x * 5.0 < fastest && v[29].x * 5.0 < fastest); assert!(hand.strokes.is_empty());
    }
    #[test] fn strokes_add_up() {
        let mut hand = Hand::new(1); let mut input = Input::new(); hand.stroke(100.0, 0.0, 0.3); hand.stroke(0.0, 60.0, 0.1); let mut sum = Vec2::ZERO;
        for _ in 0..18 { hand.step(1.0 / 60.0, None, &mut input); sum += input.take_look() } assert_eq!(sum, vec2(100.0, 60.0));
    }
    #[test] fn a_count_is_what_look_makes_of_it() {
        for (prefs, cx) in situations() { let mut i = Input::with(prefs); let c = i.count(&cx); i.motion(100.0, 100.0); let d = i.look(0.016, &cx).as_dvec2(); assert!((d - c * 100.0).length() < 1e-6, "{d} {c}") }
    }
    #[test] fn following_reacts_late_overshoots_and_settles() {
        for seed in 1..40 { for (_, cx) in situations().into_iter().take(4) {
            let goal = vec2(0.5, -0.1); let v = run(seed, 60.0, 2.0, cx, |_| Some(goal));
            let first = v.iter().find(|p| p.1.length() > 0.002).unwrap().0; assert!((0.2..=0.34).contains(&first), "reacted after {first}");
            let far = v.iter().map(|p| p.1.x).fold(0.0, f32::max); assert!((0.52..0.58).contains(&far), "ran to {far}");
            let late: Vec<f32> = v.iter().filter(|p| p.0 > 1.2).map(|p| p.1.distance(goal)).collect(); let worst = late.iter().copied().fold(0.0, f32::max);
            assert!(worst < 0.012, "still {worst} off"); assert!(late.iter().sum::<f32>() / late.len() as f32 > 0.0004, "perfect is not human");
        } }
    }
    #[test] fn a_turn_of_the_target_is_seen_late() {
        // Strafing at 5 m/s, 15 m away, turning round every 1.1 s, across the seam at half a turn.
        let path = |t: f32| { let k = (t / 1.1) % 2.0; std::f32::consts::PI + 0.18 - 0.36 * if k < 1.0 { k } else { 2.0 - k } };
        for seed in 1..20 {
            let v = run(seed, 60.0, 8.0, LookCx::default(), |t| Some(vec2(math::wrap_angle(path(t)), 0.0)));
            let off: Vec<(f32, f32)> = v.iter().filter(|p| p.0 > 1.2).map(|p| (p.0, math::wrap_angle(p.1.x - path(p.0)).abs())).collect();
            let mean = |f: &dyn Fn(f32) -> bool| { let s: Vec<f32> = off.iter().filter(|o| f(o.0 % 1.1)).map(|o| o.1).collect(); s.iter().sum::<f32>() / s.len() as f32 };
            let (after, steady) = (mean(&|t| (0.15..0.4).contains(&t)), mean(&|t| t > 0.8)); assert!(after > 0.03, "{after}"); assert!(steady < 0.02, "{steady}"); assert!(after > 2.0 * steady);
        }
    }
    #[test] fn same_seed_same_hand() {
        let go = |s| run(s, 60.0, 3.0, LookCx::default(), |t| Some(vec2(t.sin(), 0.1 * t.cos()))); assert_eq!(go(7), go(7)); assert_ne!(go(7), go(8));
    }
    #[test] fn frame_rate_changes_little() {
        let at = |fps| run(3, fps, 1.0, LookCx::default(), |_| Some(vec2(0.6, 0.0))).iter().map(|p| p.1.x).fold(0.0, f32::max); let (a, b) = (at(30.0), at(144.0)); assert!((a - b).abs() < 0.03, "{a} {b}")
    }
    #[test] fn a_hidden_target_holds_the_last_place_and_none_moves_nothing() {
        let v = run(2, 60.0, 3.0, LookCx::default(), |t| (t < 1.0).then_some(vec2(0.4 * t, 0.0))); let end = v.last().unwrap().1.x; assert!((0.36..0.45).contains(&end), "{end}");
        assert!(run(2, 60.0, 1.0, LookCx::default(), |_| None).iter().all(|p| p.1 == Vec2::ZERO));
    }
}
