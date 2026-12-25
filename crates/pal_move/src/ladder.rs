//! Climb along the outside of a ladder, then cross the lip at deck height.
//! The path describes feet, with clearance for the capsule and any overhang.
use crate::*;
use crate::probe::Near3;

#[derive(Clone, Copy, Debug)]
pub struct Ladder {
    pub object: usize,
    pub bottom: Vec3,
    pub top: Vec3,
    pub inward: Vec3,
    pub exit: f32,
}

impl Ladder {
    fn at(self, y: f32) -> Vec3 {
        let t = ((y - self.bottom.y) / (self.top.y - self.bottom.y)).clamp(0., 1.);
        self.bottom.lerp(self.top, t).with_y(y)
    }
    pub fn near(self, p: Vec3) -> bool {
        if p.y < self.bottom.y - 0.85 || p.y > self.top.y + 0.1 { return false }
        let d = p - self.at(p.y);
        let along = d.dot(self.inward);
        let reach = if p.y >= self.top.y - 0.03 { self.exit + 0.15 } else { 0.42 };
        (-0.46..=reach).contains(&along) && d.dot(self.inward.cross(Vec3::Y)).abs() < 0.53
    }
}

pub(crate) fn climb(s: &mut MoveState, i: &InputFrame, w: &Near3, m: &MoveMods, dt: f32, ev: &mut Vec<MoveEvent>) -> bool {
    let held = std::mem::take(&mut s.on_ladder);
    s.ladder_rest = (s.ladder_rest - dt).max(0.);
    let Some(l) = m.ladder else { return false };
    if s.mode != MoveMode::Ground || s.carried || s.freeing.is_some() || !i.mv.is_finite() || !l.near(s.pos) || s.ladder_rest > 0. { return false }
    let up = i.mv.y.clamp(-1., 1.);
    let at_top = s.pos.y >= l.top.y - 0.001;
    if held {
        if i.jump_pressed || i.mv.x.abs() > 0.75 {
            s.ladder_rest = 0.35;
            s.coyote = COYOTE;
            s.vel = if i.jump_pressed { -l.inward * 4. } else { Vec3::ZERO };
            return false
        }
    } else if math::yaw_dir(s.yaw).dot(l.inward) < 0.55 || if at_top { up > -0.25 } else { up < 0.25 } {
        return false
    }
    // Back down by first clearing the platform. Forward at the last rung
    // finishes the step over the lip even if the player lets go.
    let floor = w.hf.height(s.pos.x, s.pos.z).max(s.water_level - SWIM_DEPTH).max(l.bottom.y - 0.85);
    if up < 0. && s.pos.y <= floor + 0.01 { return false }
    let crossing = at_top && up >= 0. && l.exit > 0.;
    let goal = if crossing { l.top + l.inward * l.exit }
        else if at_top && (s.pos - l.top).dot(l.inward) > 0.01 { l.top }
        else { l.at((s.pos.y + up * 3.4 * dt).max(floor).min(l.top.y)) };
    let mut next = s.pos + (goal - s.pos).clamp_length_max(4.6 * dt);
    // A build or low ceiling can block the route. Never tunnel through it.
    let blocked = |p: Vec3| p.y > m.max_y || w.deepest(p.x, p.z, p.y + 0.2, p.y + HEIGHT, 0.01, |_| true).is_some();
    if blocked(next) {
        if !held || blocked(s.pos) { return false }
        next = s.pos;
    }
    slide::end(s, ev);
    s.on_ladder = !crossing || next.distance_squared(goal) > 0.0001;
    s.vel = (next - s.pos) / dt;
    s.moved = next.distance(s.pos);
    s.pos = next;
    s.on = None;
    s.grounded = false;
    s.ground_nrm = Vec3::Y;
    s.swimming = false;
    s.wade = (s.water_level - next.y).max(0.);
    s.wet.hop = false;
    s.sliding = false;
    s.crouch = false;
    s.sprinting = false;
    s.fall_from = next.y;
    s.air_time = 0.;
    s.air.rest_for = 0.;
    s.wedged = 0.;
    s.caught = 0;
    s.coyote = 0.;
    s.jump_buf = 0.;
    s.step_offset *= 0.8;
    s.step_vel = 0.;
    true
}
