//! In the air: the wind by speed, the canopy that opens, the lines that whistle.
use super::*;

/// The canopy opens in 0.6 s: a snap, then the wind dies while the cloth fills, then it comes back softly (3C's timing).
const FILL: (f32, f32) = (0.05, 0.28);
const BACK: (f32, f32) = (0.28, 0.95);
/// Seconds from the pull until one of the nine gliders stands open (`pal_gear` moves it).
const STANDS: f32 = 0.41;
/// How long after the last moment under the canopy a touch-down still counts as a glider landing (seconds).
const JUST_NOW: f64 = 0.35;

/// The mode says `Glide` when the key goes down, the pull (`GliderOpen`) follows 0.15 s later; if it never comes, this much later the glide sounds all the same.
const PULL: f64 = 0.4;

/// `key` when the glider was called for, `opened` when its canopy pulled, `glided` when it last carried the player; `turn` smoothed turning speed, rad/s.
pub(crate) struct Air { key: f64, opened: f64, glided: f64, turn: f32, yaw: f32 }
impl Default for Air { fn default() -> Self { Air { key: -9.0, opened: -9.0, glided: -9.0, turn: 0.0, yaw: 0.0 } } }

/// Free fall: a breath with hands off at 28 m/s, a roar in a dive at 50.
fn fall_rush(v: f32) -> f32 { 0.25 + 0.75 * smooth(15.0, 52.0, v) }
/// Under the canopy: hardly any wind at 8 m/s, a good deal at 24.
fn glide_rush(v: f32) -> f32 { 0.02 + 0.42 * smooth(9.0, 25.0, v).powf(1.3) }

/// Body and detail of a glider by its number in `pal_core::Wear::glider`; 0 and what nobody knows is the stock one.
fn made_of(worn: u8) -> (Sfx, Option<Sfx>) {
    match worn {
        1 => (Sfx::GliderRibs, None),
        2 => (Sfx::GliderOpen, Some(Sfx::GliderTatters)),
        3 => (Sfx::GliderRibs, Some(Sfx::GliderTiles)),
        4 => (Sfx::GliderOpen, Some(Sfx::GliderBell)),
        5 => (Sfx::GliderMetal, Some(Sfx::GliderWheels)),
        6 => (Sfx::GliderMetal, Some(Sfx::GliderPanes)),
        7 => (Sfx::GliderRibs, Some(Sfx::GliderChair)),
        8 => (Sfx::GliderOpen, Some(Sfx::GliderFrost)),
        9 => (Sfx::GliderRibs, Some(Sfx::GliderFan)),
        _ => (Sfx::GliderOpen, None),
    }
}

impl Audio {
    /// Which glider somebody wears (`pal_core::Wear::glider`). Call it whenever an outfit is known or changes; every frame does no harm.
    /// Who was never named opens the stock one.
    pub fn glider(&mut self, actor: ActorId, worn: u8) {
        match self.gliders.iter_mut().find(|g| g.0 == actor) {
            Some(g) => g.1 = worn,
            None => if self.gliders.len() < 256 { self.gliders.push((actor, worn)) },
        }
    }
    /// Snap, body and detail of an opening glider; `pos` None: the own one.
    pub(crate) fn unfold(&mut self, actor: ActorId, pos: Option<Vec3>, snap: f32, open: f32, rate: f32, occ: f32) {
        let worn = self.gliders.iter().find(|g| g.0 == actor).map_or(0, |g| g.1);
        let (body, detail) = made_of(worn);
        let delay = (FILL.0 * 48_000.0) as u32;
        // the stock one cracks open at once; the nine catch the wind, unfold, and snap when the shape stands
        let caught = if (1..=9).contains(&worn) { 0.5 } else { 1.0 };
        self.play(Sfx::GliderSnap, Play { pos, gain: snap * caught, rate, occ, ..Play::default() });
        if caught < 1.0 { self.play(Sfx::GliderSnap, Play { pos, gain: snap, rate, occ, delay: (STANDS * 48_000.0) as u32, ..Play::default() }) }
        for id in [Some(body), detail].into_iter().flatten() { self.play(id, Play { pos, gain: open, delay, occ, ..Play::default() }) }
    }
    /// The own glider: the faster the fall, the harder the snap.
    pub(crate) fn canopy(&mut self, me: ActorId) {
        let hard = smooth(20.0, 50.0, -self.l.vel.y); self.air.opened = self.clock;
        self.unfold(me, None, 0.6 + 0.6 * hard, 0.85 + 0.35 * hard, 1.06 - 0.12 * hard, 0.0);
    }
    /// True if the player is coming down from a glide right now.
    pub(crate) fn from_glide(&self) -> bool { self.clock - self.air.glided < JUST_NOW }
    pub(crate) fn wind(&mut self, dt: f32, mode: MoveMode, v: f32) {
        let called = mode == MoveMode::Glide; if called { if self.clock - self.air.glided > 0.3 { self.air.key = self.clock; self.play(Sfx::Rustle, Play { gain: 1.3, ..Play::default() }) } self.air.glided = self.clock }
        // between the key and the pull the player still falls
        let falling = called && self.air.opened < self.air.key - 0.1 && self.clock - self.air.key < PULL; let gliding = called && !falling; let mode = if falling { MoveMode::Skydive } else { mode };
        let by = (self.l.yaw - self.air.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; self.air.yaw = self.l.yaw;
        let rate = if dt > 1e-4 { (by.abs() / dt).min(6.0) } else { 0.0 }; self.air.turn += (rate - self.air.turn) * (dt * 6.0).min(1.0);
        let swish = smooth(0.35, 1.8, self.air.turn);
        let t = (self.clock - self.air.opened) as f32; let hush = if (0.0..BACK.1).contains(&t) { 1.0 - 0.94 * smooth(FILL.0 * 0.4, FILL.1 * 0.6, t) * (1.0 - smooth(BACK.0, BACK.1, t)) } else { 1.0 };
        let rush = match mode { MoveMode::Skydive => fall_rush(v), MoveMode::Glide => (if t < FILL.1 { fall_rush(v.max(28.0)) } else { glide_rush(v) }) + 0.22 * swish, MoveMode::Ground => 0.7 * smooth(12.0, 34.0, v), _ => 0.0 };
        self.bed(L_RUSH, Sfx::LoopRush, rush * hush, 0.78 + v / 130.0 + if gliding { 0.12 * swish } else { 0.0 }, 1500.0 + v * 260.0);
        self.bed(L_FLUT, Sfx::LoopFlutter, if gliding { (0.11 + 0.62 * smooth(8.0, 22.0, v) + 0.20 * swish) * hush } else { 0.0 }, 0.86 + v / 110.0, 20_000.0);
        self.bed(L_LINES, Sfx::LoopLines, if gliding { (smooth(13.0, 25.0, v).powi(2) + 0.25 * swish) * hush } else { 0.0 }, 0.80 + v / 90.0, 20_000.0);
    }
}
