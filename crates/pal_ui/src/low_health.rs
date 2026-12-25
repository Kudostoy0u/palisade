//! Low health: a deep red edge that closes in from the sides, clear from 30 health and stronger with every point
//! lost. It lies under everything else on the screen; the middle 60 % across and 70 % down stay free.

use crate::{draw::*, *};

/// From here on down the edge is there, health points.
const FROM: f32 = 30.0;
/// From here on down it is a last warning, health points.
const URGENT: f32 = 20.0;
/// How strong it is at `FROM`, a first word only, and at `URGENT`; at 0 it would be 1.
const FIRST: f32 = 0.30;
const LATE: f32 = 0.70;
/// Beats per second; the health bar beats along.
pub(crate) const BEAT: f32 = 0.8;
/// How far the edge reaches in, as a share of the screen: from the left and right side, from top and bottom.
const FROM_SIDE: f32 = 0.20;
const FROM_TOP: f32 = 0.15;
/// How it gets dense from there to the side (a power): a narrow, dense rim at the first sight of it, closing in later.
/// Wide and thin instead, red over sky or snow turns into a violet haze.
const THIN: f32 = 5.8;
const CLOSED: f32 = 1.15;
/// Fields the screen is divided into.
const ACROSS: usize = 40;
const DOWN: usize = 32;
/// Densest at the very edge.
const DENSE: f32 = 0.98;
/// With reduced motion the edge stands still in the middle of a beat: as strong as the moving one.
const STILL_BEAT: f32 = 0.5;
const OUTER_RED: Col = hex(0x5C0006);
const INNER_RED: Col = hex(0x8C000A);

/// 0..1 for this health; 0 for somebody who is out.
pub(crate) fn strength(health: f32) -> f32 {
    if !(health > 0.0 && health <= FROM) {
        0.0
    } else if health > URGENT {
        LATE + (FIRST - LATE) * (health - URGENT) / (FROM - URGENT)
    } else {
        1.0 + (LATE - 1.0) * health / URGENT
    }
}

/// How dense the edge is at a point, 0..1; `at` runs from -1 to 1 across and down the screen.
fn density(at: Vec2, strength: f32) -> f32 {
    // 0 where the edge ends, 1 at the side of the screen; the free middle has round corners
    let near = |place: f32, reach: f32| ((place.abs() - 1.0) / (2.0 * reach) + 1.0).max(0.0);
    let away = vec2(near(at.x, FROM_SIDE), near(at.y, FROM_TOP)).length().min(1.0);
    let reach = away.powf(CLOSED + (THIN - CLOSED) * (1.0 - strength).powi(2));
    reach * (0.55 + 0.45 * strength)
}

impl Ui {
    /// `strength` as above, already smoothed.
    pub(crate) fn low_health(&self, cx: &mut Cx, strength: f32) {
        if strength < 0.01 {
            return;
        }
        let beat = if self.still { STILL_BEAT } else { self.pulse(cx.h.time, BEAT) };
        let alpha = (strength / FIRST).min(1.0) * (0.84 + 0.16 * beat);
        let glow = 0.35 * beat * strength;
        let size = vec2(cx.w, cx.hh);
        let corner = |x: usize, y: usize| {
            let at = vec2(x as f32 / ACROSS as f32, y as f32 / DOWN as f32);
            let dense = density(at * 2.0 - Vec2::ONE, strength);
            let red = mix(INNER_RED, OUTER_RED, (dense - glow).clamp(0.0, 1.0));
            (at * size, fade(red, DENSE * alpha * dense), dense)
        };
        for y in 0..DOWN {
            for x in 0..ACROSS {
                let field = [corner(x, y), corner(x + 1, y), corner(x + 1, y + 1), corner(x, y + 1)];
                if field.iter().any(|(_, _, dense)| *dense > 0.0) {
                    cx.p.quad4(field.map(|f| f.0), field.map(|f| f.1));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_clear_at_thirty_and_grows_plainly() {
        assert!(strength(31.0) == 0.0 && strength(0.0) == 0.0 && strength(f32::NAN) == 0.0);
        let side = vec2(0.8, 0.0);
        assert!(density(side, strength(10.0)) > density(side, strength(20.0)) + 0.08);
        assert!(strength(20.0) > strength(30.0) + 0.3 && strength(10.0) > strength(20.0) + 0.14);
    }

    #[test]
    fn the_middle_third_stays_free() {
        for i in 0..=10 {
            let side = i as f32 / 10.0 / 3.0;
            assert_eq!(density(vec2(1.0 / 3.0, side), 1.0), 0.0);
            assert_eq!(density(vec2(side, 1.0 / 3.0), 1.0), 0.0);
        }
        // last seen a fifth of the width from the side, and 15 % of the height from top and bottom
        assert!(density(vec2(0.59, 0.0), 1.0) == 0.0 && density(vec2(0.63, 0.0), 1.0) > 0.0);
        assert!(density(vec2(0.0, 0.69), 1.0) == 0.0 && density(vec2(0.0, -0.73), 1.0) > 0.0);
        assert!(density(vec2(1.0, 0.0), 1.0) >= 1.0 && density(vec2(0.0, -1.0), 1.0) >= 1.0);
    }
}
