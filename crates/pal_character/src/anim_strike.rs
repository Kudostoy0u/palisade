//! Where a blow with the pickaxe goes, and the step into it.
use super::*;

/// How far the drawn body may leave the simulated one during a blow (agreed with 3C: others shoot at what they see, and the shapes that can be hit do not move)
pub(super) const MAX_SHIFT: f32 = 0.30;
/// One swing of the pickaxe, seconds (pal_sim)
pub(super) const SWING_TIME: f32 = 0.5;

impl Animator {
    #[allow(clippy::too_many_arguments)]
    /// Where the blow goes, and the step into it. Blows that follow each other are struck from the same stance: the foot goes back only when he stops hitting.
    pub(super) fn strike(&mut self, i: &AnimInput, dt: f32, detail: u8) {
        let p = if i.action == ActionKind::Swing && i.hold == Hold::Pickaxe && detail < 2 { self.target } else { None }; self.calm = if p.is_some() { 0.0 } else { self.calm + dt };
        // on the move he aims at where the point will be at the hit, not at where it is now. A swing ends a sprint, so never faster than a run
        let p = p.map(|p| { let left = ((SWING_HIT_T - i.action_t) * SWING_TIME).max(0.0); let q = p + vec3(-i.vel_local.x, 0.0, i.vel_local.z).clamp_length_max(5.6) * left; let (a, b) = (vec2(p.x, p.z), vec2(q.x, q.z)); let near = a.length().min(0.60); let b = if b.length() < near || a.dot(b) < 0.0 { a.normalize_or_zero() * near } else { b }; vec3(b.x, p.y, b.y) });
        let still = i.grounded && self.base == Base::Ground && vec2(i.vel_local.x, i.vel_local.z).length() < 1.2;
        self.upper.strike.low = saturate(self.crouch.x); self.upper.strike.walk = smoothstep(0.8, 2.6, vec2(i.vel_local.x, i.vel_local.z).length());
        if let Some(p) = p { let d = vec2(p.x - 0.12, p.z); let far = d.length(); let dy = p.y - self.gnd - self.upper.strike.level(1.32, 0.0); let arm = (1.10f32 * 1.10 - dy * dy).max(0.25).sqrt() + 0.15 * self.upper.strike.low; let want = if still && far > 0.05 { d / far * (far - arm).clamp(-MAX_SHIFT, MAX_SHIFT) } else if !still && far > 0.05 { let dy = dy + 0.16; d / far * (far - (0.94f32 * 0.94 - dy * dy).max(0.2).sqrt() - 0.25 * self.upper.strike.low).clamp(-0.24, MAX_SHIFT) } else { Vec2::ZERO }; self.gait_lunge = !still; if i.action_t < SWING_HIT_T { self.upper.strike.hold = if still { 0.37 } else { 0.305 } }
            if self.step <= 0.0 { self.lunge = want } else { self.lunge += (want - self.lunge) * (1.0 - (-26.0 * dt).exp()) } }
        self.step = if p.is_some() && i.grounded && self.base == Base::Ground { (self.step + dt / 0.13).min(1.0) } else if self.calm > 0.10 || !i.grounded { (self.step - dt / 0.26).max(0.0) } else { self.step };
        if let Some(s) = self.given { self.lunge = s; self.step = if s == Vec2::ZERO { 0.0 } else { 1.0 } } let l = self.lunge * ease(self.step); self.upper.strike.led = self.given.is_some(); let (low, on) = if still { (0.0, 0.0) } else { let v = i.vel_local.length().min(5.6); (curve(&[(1.2, 0.05), (2.5, 0.08), (5.6, 0.18)], v), curve(&[(1.2, 0.02), (2.5, 0.035), (5.6, 0.09)], v) * i.vel_local.z.signum()) }; self.upper.strike.aim(p, vec3(l.x, self.gnd - low, l.y - on), dt, &{ use J::*; let j = |k: J| self.joints[k as usize].w_axis.truncate(); (j(Head) + Vec3::Y * 0.10, [(j(ThighL), j(ShinL)), (j(ShinL), j(FootL)), (j(ThighR), j(ShinR)), (j(ShinR), j(FootR))], if self.first { 0.0 } else { smoothstep(0.08, 0.22, i.action_t) }) });
    }
}
