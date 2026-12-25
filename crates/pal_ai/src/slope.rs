//! Down a steep slope to a mate. The map of the ways knows no ground too steep to stand on, so mates walked round a whole
//! mountainside while the person below waited. A player slides down there and takes no harm (pal_move gives no fall
//! damage for sliding), and so do they now, when the way round is much longer.
use crate::bot::{xz, Bot, Cmd};
use crate::World;
use pal_core::{vec3, Vec3};
use pal_sim::Actor;

/// So much lower the person has to be (metres).
const LOWER: f32 = 8.0;
/// Not further than this, seen from above, and not for a few steps (metres).
const REACH: (f32, f32) = (12.0, 90.0);
/// The slope is looked at every so many metres.
const STEP: f32 = 1.0;
/// It may rise no more than this per step, and drop no more than that (metres): steeper is a cliff.
const RISE: f32 = 0.45;
const DROP: f32 = 3.0;
/// Once on the way he keeps to it for this long (seconds).
const ON_IT: f32 = 6.0;
/// Looks for such a way this often (seconds).
const LOOK: f32 = 1.0;

/// A way straight down, and until when it counts (sim time); the time also says when to look again.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Descent {
    to: Option<Vec3>,
    until: f32,
}

/// Is it open ground from `from` down to `to` for somebody who slides?
fn slope(w: &World, from: Vec3, to: Vec3) -> bool {
    let phys = &w.sim.phys;
    let flat = xz(to - from);
    let n = (flat.length() / STEP).ceil() as usize;
    let at = |k: usize| {
        let p = xz(from) + flat * (k as f32 / n as f32);
        vec3(p.x, phys.ground(p.x, p.y), p.y)
    };
    let mut last = from;
    for k in 1..=n {
        let next = at(k);
        let down = last.y - next.y;
        if !(-RISE..DROP).contains(&down) || w.nav.deep_water(phys, next.x, next.z) {
            return false;
        }
        // nothing stands in the way at the height of his knees
        if !phys.line_clear(last + Vec3::Y * 0.6, next + Vec3::Y * 0.6, |_| false) {
            return false;
        }
        last = next;
    }
    true
}

impl Bot {
    /// Goes straight down to `goal` when that is possible and far shorter. True while he is on such a way.
    pub(crate) fn slide_down(&mut self, w: &World, a: &Actor, goal: Vec3, c: &mut Cmd) -> bool {
        let now = w.sim.time;
        let far = xz(goal - a.mv.pos).length();
        if now > self.descent.until {
            let fits = a.mv.pos.y - goal.y > LOWER && (REACH.0..REACH.1).contains(&far);
            let open = fits && !w.nav.line_walk(&w.sim.phys, a.mv.pos, goal) && slope(w, a.mv.pos, goal);
            self.descent = Descent { to: open.then_some(goal), until: now + if open { ON_IT } else { LOOK } };
        }
        let Some(to) = self.descent.to.filter(|to| xz(*to - a.mv.pos).length() > 3.0) else { return false };
        c.dir = xz(to - a.mv.pos).normalize_or_zero();
        c.sprint = true;
        self.look_along(w, a, c.dir, c);
        true
    }
}
