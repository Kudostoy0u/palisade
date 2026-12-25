//! People do not stand in one another: a soft push between two who are closer than `KEEP`.
//!
//! Only sideways and slower than a walk. It never lifts anybody, never takes him over an edge and never into anything solid. Bots give way to players, so a
//! player's own steps and aim are his alone. The order is that of the numbers, so every run gives the same result.
use crate::{controller::with_near, *};

/// The switch: `false` and everybody walks through everybody.
pub const APART: bool = true;
/// Distance two people keep, metres. A little more than the 0.8 m nobody may come under, so that the push has done its work before that.
pub const KEEP: f32 = 1.2;
/// Fastest push, m/s, and how it grows with every metre too near.
const PUSH: f32 = 1.5;
const STIFF: f32 = 6.0;
/// Feet farther apart than this in height are on two floors.
const LEVELS: f32 = 1.5;

/// One who takes part this tick. Next to a bot a `player` stays where he is.
#[derive(Clone, Copy, Debug)]
pub struct Stander { pub pos: Vec3, pub vel: Vec3, pub player: bool }

/// The way each of `who` is pushed this tick, metres. `None` takes no part.
pub fn apart(who: &[Option<Stander>], dt: f32, out: &mut Vec<Vec2>) {
    out.clear(); out.resize(who.len(), Vec2::ZERO); if !APART { return }
    for (i, a) in who.iter().enumerate() { let Some(a) = a else { continue };
        for (j, b) in who.iter().enumerate().skip(i + 1) { let Some(b) = b else { continue };
            let d = vec2(b.pos.x - a.pos.x, b.pos.z - a.pos.z); let l = d.length(); if l >= KEEP || (a.pos.y - b.pos.y).abs() > LEVELS { continue }
            // from a to b; two on the same spot part in a direction that follows from their numbers
            let way = if l > 1e-3 { d / l } else { Vec2::from_angle((i * 7 + j) as f32 * 2.4) }; let push = ((KEEP - l) * STIFF).min(PUSH) * dt;
            let (ga, gb) = match (a.player, b.player) { (true, false) => (0.0, 1.0), (false, true) => (1.0, 0.0), _ => (1.0, 1.0) };
            out[i] += aside(-way, b.vel) * (push * ga); out[j] += aside(way, a.vel) * (push * gb);
        } }
    for p in out { *p = p.clamp_length_max(PUSH * dt) }
}
/// Away from somebody who is running: out of his path rather than along in front of him.
fn aside(way: Vec2, vel: Vec3) -> Vec2 {
    let v = vec2(vel.x, vel.z); let speed = v.length(); if speed < 0.5 { return way } let run = v / speed; let side = way - run * way.dot(run);
    let side = if side.length() > 0.05 { side.normalize() } else { run.perp() }; (way + side * (speed / 3.0).min(2.0)).normalize_or(way)
}
/// Take a push on level ground. False when there is no room: a wall, an edge, a step.
pub fn nudge(s: &mut MoveState, by: Vec2, phys: &PhysWorld) -> bool {
    let l = by.length(); if !by.is_finite() || l < 1e-5 || !s.grounded || s.swimming || s.mode != MoveMode::Ground { return false }
    let to = s.pos + vec3(by.x, 0.0, by.y); let r = Vec3::splat(RADIUS + 0.1);
    with_near(phys, s.pos.min(to) - r - Vec3::Y * STEP_UP, s.pos.max(to) + r + Vec3::Y * s.height(), s.water_level, |w| {
        // as steep as he may walk, no steeper: an edge or a step ends the push
        let Some(floor) = w.column(to.x, to.z, s.pos.y + l * 1.3 + 0.01, s.pos.y - l * 1.3 - 0.01) else { return false }; if floor.swim || (floor.y - s.pos.y).abs() > l * 1.3 + 0.011 || !w.walkable(&floor, s.pos.y) { return false }
        let deep = |p: Vec3| w.deepest(p.x, p.z, p.y + STEP_UP, p.y + s.height(), 0.0, |_| true).map_or(0.0, |d| d.1);
        let shin = |p: Vec3| w.shins(p.x, p.z, p.y, RADIUS).map_or(0.0, |d| d.1);
        let to = to.with_y(floor.y); if deep(to) > deep(s.pos).max(0.002) || shin(to) > shin(s.pos).max(0.002) { return false }
        s.pos = to; true })
}
