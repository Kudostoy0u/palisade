//! On the ground: standing, running, crouching, stopping, sinking into the ground under him. From gait and signals to the targets in `Rig`.
use super::*;

/// How fast the hips may drop to let a far foot reach, m/s; the heel rolls up to cover the rest.
pub(super) const MAX_SINK: f32 = 1.4;

impl Animator {
    pub(super) fn stand(&mut self, rig: &mut Rig, i: &AnimInput, v: Vec2, v3: Vec3, dyaw: f32, dt: f32, detail: u8, ground: &dyn Fn(f32, f32) -> f32, crouch: f32, sq: f32, sprint: f32, grounded: bool) {
        self.emote.turned(dyaw); let d = def(i.hold); let speed = v.length(); let aimed = self.upper.aimed; let bladed = if d.gun { lerp(0.45, 1.0, aimed) } else if i.hold == Hold::Pickaxe { lerp(0.35, 0.95, self.upper.brace) } else if i.hold == Hold::Throwable { 0.8 * self.upper.brace } else { 0.0 };
        let blade = lerp(d.blade * 0.45, d.blade * 0.95, aimed) + self.upper.hip_yaw; let before = self.gait.shown(); let was = self.gait.moving;
        self.gait.haste = self.upper.brace; let st = self.gait.update(v, dyaw, dt, grounded, sprint, crouch, blade, bladed, i.yaw_rate); self.gait.settle(before, (was != self.gait.moving || self.gait.flip) && grounded, dt); self.gait.ground(if detail == 0 && grounded { Some(ground) } else { None }, dt);
        if self.gait.flip { self.soften(0.06) }
        // --- stopping: the hips sink back over the planted feet while the chest carries on, then both settle
        if was && !self.gait.moving && grounded { self.bdir = self.lag.normalize_or_zero(); self.brake.v += self.lag.length().min(8.0) * if self.modes.sky.alight > 0.0 { 0.12 } else { 0.50 }; } self.brake.update(0.0, 1.9, 0.62, dt); let brk = self.brake.x.clamp(-0.2, 0.35) * grounded as u8 as f32;
        // --- starting: the body loads over the standing foot and tips before the stride is up to speed
        if !was && self.gait.moving && grounded { self.fresh = 0.0; if self.squash.x < 0.05 { self.give = 2.7 } self.squash.v += lerp(2.6, 4.2, i.sprint as u8 as f32) } else { self.fresh += dt } self.rush = damp(self.rush, sprint * smoothstep(0.02, 0.16, self.fresh) * if i.action == ActionKind::Swing { 0.28 } else { 1.0 }, if i.action == ActionKind::Swing { 60.0 } else { 12.0 }, dt);
        // --- lean: into acceleration (lagged velocity), into speed, into turns, up slopes
        self.lag += (v - self.lag) * (1.0 - (-6.5 * dt).exp()); let slowing = v.length_squared() < self.lag.length_squared(); let acc = ((v - self.lag) * if slowing { 0.018 } else { 0.034 }).clamp_length_max(lerp(0.20, 0.12, sprint)); let dir = self.gait.dir; let ahead = st.fwd.max(0.0);
        // sideways and backwards he keeps the stoop of the run: over his toes, never tipped back the way he goes
        let stoop = curve(&[(1.0, 0.0), (3.0, 0.10), (5.6, 0.30)], self.gait.pose) * (1.0 - ahead) * (1.0 - crouch);
        // a run straight ahead bends him further within half a second; at once, the hit shape could not follow him out of a slide
        let (free, rate) = if self.upper.strike.on { (0.0, 12.0) } else { (1.0, 5.0) }; // in a blow his back belongs to the blow
        self.press = damp(self.press, free * smoothstep(0.5, 1.0, ahead) * smoothstep(3.0, 5.6, self.gait.pose), rate, dt);
        let steady = dir * (curve(&[(0.5, 0.0), (3.0, 0.05), (5.6, lerp(0.175, 0.246, ahead) + 0.094 * self.press), (7.8, lerp(0.195, 0.250, ahead))], self.gait.pose) + 0.590 * self.rush) * lerp(0.45, 1.0, saturate(st.fwd * 0.5 + 0.5)) * (1.0 - 0.9 * (-st.fwd).max(0.0) * (1.0 - crouch)) * lerp(1.0, 0.55, aimed) + vec2(0.0, -stoop * lerp(1.0, 0.75, aimed));
        self.bank = damp(self.bank, (i.yaw_rate * speed * 0.0145).clamp(-0.29, 0.29) * lerp(1.0, 0.45, aimed) * (1.0 - 0.8 * crouch), 9.0, dt); let fwdv = vec2(0.0, -1.0); let slope = i.slope.clamp(-0.7, 0.7) * 0.22 * st.mv * -dir.y.min(0.0);
        let air = !grounded as u8 as f32; let want = acc + self.bdir * brk + steady * lerp(1.0, 0.6 + 0.32 * self.upper.drive, air) + vec2(-self.bank, 0.0) + fwdv * (slope + air * 0.05); self.lean += (want - self.lean) * (1.0 - (-lerp(34.0, if i.action == ActionKind::Swing { 60.0 } else { 17.0 }, smoothstep(0.05, 0.20, self.fresh)) * dt).exp());
        // --- pelvis
        let t = self.time; let idle = (1.0 - st.mv) * (1.0 - air); self.shift = damp(self.shift, { let x = (t * 0.55).sin() + (t * 0.31 + 1.7).sin() * 0.7; lerp(x / (0.35 + x.abs()) * 1.2, -1.25 + 0.10 * (t * 0.42).sin(), self.upper.ease) } * lerp(1.0, 0.25, aimed.max(crouch)), 2.5, dt); let sh = self.shift * idle * (1.0 - self.upper.brace) * !self.menu.on() as u8 as f32; let br = (t * TAU * 0.26).sin();
        let base = lerp(lerp(lerp(0.018, 0.050, aimed.max(bladed * 0.4)), lerp(0.045, 0.085, st.run), st.mv), 0.080 + 0.045 * self.upper.drive, sprint);
        // Unfold the loaded knee at running speed. Leave the lower sneaking and aiming stances alone.
        let base = base - smoothstep(4.8, 5.6, self.gait.pose) * lerp(0.021, 0.025, sprint) * (1.0 - aimed); let drop = lerp(base, lerp(0.33, 0.218, st.mv), crouch) + sq * 0.31 * (1.0 - crouch * 0.6) + self.upper.drop + self.lay.bend(crouch).0 + brk.max(0.0) * 0.36;
        let (cy, lift) = if self.celebrate > 0.001 { let c = celebrate_body(self.celebrate_t); (c.0 * ease(self.celebrate), c.1 * ease(self.celebrate)) } else { (0.0, 0.0) };
        let mid = (self.gait.feet[L].ball + self.gait.feet[R].ball) * 0.5; let hyaw = self.gait.hip_yaw; let mut hp = vec3(st.sway * hyaw.cos() + sh * (0.040 + 0.022 * self.upper.ease), 0.98 - drop + st.bob + 0.0035 * br * idle + cy - sh.abs() * 0.010, 0.0); { let w = 1.0 - 0.65 * st.mv; hp.x += self.upper.shift.x * w; hp.z -= self.upper.shift.y * w; }
        // idle: stand over the feet. moving: hips sit slightly behind the leaning chest
        self.over += (vec2((mid.x * lerp(0.75, 0.15, crouch)).clamp(-0.12, 0.12), ((mid.y + 0.13) * 0.8).clamp(-0.14, 0.14)) * idle - self.over) * (1.0 - (-11.0 * dt).exp()); hp.x += self.over.x - self.bdir.x * brk * 0.30; hp.z += self.over.y - self.bdir.y * brk * 0.30 + lerp(0.13, lerp(0.13, 0.04, ahead), st.mv) * crouch + 0.05 * sq; { let back = lerp(0.22, 0.08, st.run.max(sprint) * st.fwd.max(0.0)); hp.x -= (self.lean.x + self.bank) * back; hp.z -= self.lean.y * back; hp.x -= self.bank * 0.36 * st.mv * (1.0 - air); { let f = 0.04 * self.upper.drive * st.mv * st.fwd.max(0.0) * (1.0 - air); hp.x += self.gait.dir.x * f; hp.z += self.gait.dir.y * f; } }
        if air > 0.0 { hp.y = 0.96 + smoothstep(-6.0, 6.0, v3.y) * 0.02 - crouch * 0.2; }
        // --- ground adaptation
        let g = if grounded { let (a, b) = (self.gait.feet[L].gy, self.gait.feet[R].gy); let lo = a.min(b); let hi = a.max(b); lo.max(hi - 0.42) } else { 0.0 }; self.gnd = damp(self.gnd, g, 16.0, dt); hp.y += self.gnd;
        let mut feet = if grounded { let mut f = [L, R].map(|s| { let g = &mut self.gait.feet[s]; if !g.planted { g.roll *= (if self.gait.moving { -13.0 } else { -40.0f32 } * dt).exp() } else { let h = if self.gait.moving { 0.0 } else if s == R { self.upper.heel.max(0.0) } else { (-self.upper.heel).max(0.0) }; g.roll = damp(g.roll, h, 30.0, dt) } let r = g.roll; self.gait.foot(s, r) }); for f in &mut f { f.p.y += lift.max(0.0); if lift > 0.0 { f.q = f.q * rx(-lift * 3.0); } } f } else { self.gait.air_feet(hp, v3.y, speed, self.base_t) };
        // lower the hips until every loaded leg reaches; this is what makes long strides and steps look weighted
        if grounded { let b = binds(); let mut need = 0.0f32; for s in 0..2 { let f = &self.gait.feet[s]; let w = if f.planted { 1.0 } else { 0.0 }; if w == 0.0 { continue } let hj = hp + ry(hyaw + st.pel_yaw) * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let r = vec2(hj.x - feet[s].p.x, hj.z - feet[s].p.z).length(); let m = b.leg[s].reach() * 0.985; let y = feet[s].p.y + (m * m - r * r).max(0.04).sqrt(); need = need.max(hj.y - y) }
            let need = need.clamp(0.0, if self.modes.sky.alight > 0.0 { (0.13 - sq.max(0.0) * 0.31).max(0.0) } else { lerp(0.40, 0.05, smoothstep(0.0, 0.6, crouch)) /* bent low he rolls onto the ball of the foot instead of sinking further */ }); { let next = damp(self.reach, need, if need > self.reach { 45.0 } else { 8.0 }, dt); self.reach = next.clamp(self.reach - 0.75 * MAX_SINK * dt, self.reach + MAX_SINK * dt); } hp.y -= self.reach;
            // whatever is still missing comes from rolling further onto the ball of the foot, never from dragging it
            for s in 0..2 { if !self.gait.feet[s].planted || lift > 0.0 { continue } let hj = hp + ry(hyaw + st.pel_yaw) * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let r = b.leg[s].reach() - 0.022; let mut x = self.gait.feet[s].roll; let top = (x + 24.0 * dt).min(0.8); for _ in 0..3 { let over = feet[s].p.distance(hj) - r; if over <= 0.0 { break } x = (x + over * 9.0).min(top); feet[s] = self.gait.foot(s, x); } self.gait.feet[s].roll = x; } } else { self.reach = damp(self.reach, 0.0, 12.0, dt) }
        for f in &mut feet { f.p.y = f.p.y.min(hp.y - 0.33) }
        // --- the step into a blow: the front foot goes with the hips, the other follows as far as the leg needs, and the hips sink between them
        if self.step > 0.0 && grounded { let w = ease(self.step); let l = self.lunge * w; let arc = (self.step * TAU * 0.5).sin() * saturate(self.lunge.length() * 4.0); hp.x += l.x; hp.z += l.y; let far = self.lunge.length(); let front = if feet[L].p.z <= feet[R].p.z { L } else { R };
            for s in 0..2 { let k = if self.gait_lunge { 1.0 } else if s == front { 1.0 + 0.25 * saturate(far * 2.0) } else { ((far - 0.26) / far.max(0.01)).clamp(0.0, 1.0) }; feet[s].p.x += l.x * k; feet[s].p.z += l.y * k; feet[s].p.y += if self.gait_lunge { 0.0 } else { arc } * 0.07 * saturate(k * far * 5.0); if s != front && !self.gait_lunge { feet[s].q = feet[s].q * rx(-0.45 * w * saturate(far * 2.5)); feet[s].p.y += 0.045 * w * saturate(far * 2.5) } }
            let b = binds(); let mut low = 0.0f32; for s in 0..2 { let hj = hp + ry(hyaw + st.pel_yaw) * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let r = vec2(hj.x - feet[s].p.x, hj.z - feet[s].p.z).length(); let m = b.leg[s].reach() * 0.985; low = low.max(hj.y - feet[s].p.y - (m * m - r * r).max(0.04).sqrt()) } hp.y -= low.clamp(0.0, 0.40); }
        rig.hp = hp; rig.foot = feet;
        let ctx = Ctx { i, st: &st, time: t, hip_yaw: hyaw, lean: self.lean + self.lay.bend(crouch).1, hip_roll: st.pel_roll - sh * (0.050 + 0.035 * self.upper.ease), left: self.left, sight: self.sight, air: air * smoothstep(0.0, 0.12, self.base_t), vy: v3.y, squash: sq.max(0.0) * (1.0 + 0.8 * self.heavy), lead: if self.gait.lead == L { 1.0 } else { -1.0 }, go: smoothstep(0.5, 4.0, speed) };
        self.upper.lobby = self.menu.on(); self.upper.pose(rig, &ctx); if grounded { self.lay.hands(rig, self.gnd, st.mv); self.slide.push(rig, i, aimed, ground, dt) }
        self.plunge.pose(rig, i, v3.y, !grounded, aimed, self.seed, dt);
        self.snap.pose(rig, i, dt);
        // --- a hard landing: the free hand goes down to catch the weight, the other keeps the item
        if self.heavy > 0.0 && grounded { let k = self.heavy * smoothstep(0.12, 0.55, sq) * (1.0 - self.plunge.on()) * (1.0 - saturate(aimed * 2.0)) * matches!(i.action, ActionKind::None) as u8 as f32; if k > 0.0 { let h = &mut rig.hand[L]; h.p = h.p.lerp(vec3(hp.x - 0.27, self.gnd + 0.10, hp.z - 0.36), k); h.q = nlerp(h.q, hand_rot(L, vec3(-0.25, -0.45, -0.85), vec3(0.0, -0.95, 0.30)), k); } else if self.base_t > 0.6 { self.heavy = 0.0 } }
        if self.celebrate > 0.001 { celebrate_arms(rig, self.celebrate_t, i.hold == Hold::Empty, ease(self.celebrate)) }
        if self.menu.on() && grounded { rig.foot = [L, R].map(|s| self.gait.foot(s, 0.0)); self.menu.pose(rig, t, self.seed, dt) }
    }
}
