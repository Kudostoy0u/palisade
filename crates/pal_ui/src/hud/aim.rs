//! What stands around the crosshair and on the things in the world: crosshair, hits, damage numbers, strength of pieces, edit tiles, danger.
use super::*;

impl Ui {
    /// Edit tiles: chalk squares with a clipped corner, amber where they will be cut out.
    pub(super) fn edit_cells(&mut self, cx: &mut Cx) {
        let h = cx.h; let k = ease(self.an.edit_k); if k < 0.01 { return } let Some(e) = &self.an.edit else { return }; let u = cx.p.u;
        for (i, c) in e.cells.iter().enumerate() { let q: [Option<Vec3>; 4] = std::array::from_fn(|j| h.cam.project(c[j], h.size)); let [Some(a), Some(b), Some(d), Some(f)] = q else { continue }; let v = [a, b, d, f].map(|p| p.truncate() / u); let m = (v[0] + v[1] + v[2] + v[3]) * 0.25; let s = ease(self.an.cell_k.get(i).copied().unwrap_or(0.0)); let hov = e.hover == Some(i as u8) && h.edit.is_some(); let ins = v.map(|p| m + (p - m) * (0.92 - 0.05 * s));
            let l = |a: Vec2, b: Vec2, t: f32| a + (b - a) * t; let tile = [ins[0], l(ins[0], ins[1], 0.80), l(ins[1], ins[2], 0.20), ins[2], ins[3]]; cx.p.poly(&tile, fade(mix(pal::AQUA, pal::AMBER, s), k * (0.22 + 0.34 * s + if hov { 0.14 } else { 0.0 }))); let w = if hov { 3.4 } else { 1.8 }; cx.p.strip(&tile, w + 2.0, true, |_| fade(pal::DEEP, 0.40 * k)); cx.p.strip(&tile, w, true, |_| fade(mix(pal::CHALK, hex(0xFFE3B4), s), 0.96 * k));
            if s > 0.01 { let t = 0.16 * s; for (a, b) in [(l(m, ins[0], t), l(m, ins[2], t)), (l(m, ins[1], t), l(m, ins[3], t))] { cx.p.line(a, b, 5.0, fade(pal::DEEP, 0.45 * k * s)); cx.p.line(a, b, 2.8, fade(pal::CHALK, k * s)) } } }
    }

    /// Strength of the piece under the crosshair, and small bars on others that were just hit.
    pub(super) fn strengths(&mut self, cx: &mut Cx) {
        let h = cx.h; let u = cx.p.u; let part = |p: &mut Painter, q: R, v: f32, trail: f32, max: f32, a: f32| { p.rect(q.grow(1.4), 0.0, fade(pal::DEEP, 0.72 * a)); let low = v < 0.35 * max; if max < 1.0 { p.rect(r(q.x, q.y, q.w * max, q.h), 0.0, fade(pal::TEXT, 0.20 * a)) } else { p.rect(q, 0.0, fade(pal::TEXT, 0.20 * a)) } if trail > v { p.rect(r(q.x + q.w * v, q.y, q.w * (trail - v), q.h), 0.0, fade(hex(0xFF9378), a)) } p.rect(r(q.x, q.y, q.w * v, q.h), 0.0, fade(if low { pal::CORAL } else { pal::CHALK }, a)); for i in 1..4 { p.rect(r(q.x + q.w * 0.25 * i as f32 - 0.6, q.y, 1.2, q.h), 0.0, fade(pal::DEEP, 0.8 * a)) } };
        for s in h.strengths.iter().filter(|s| !s.aimed && s.max_hp > 0.0).take(4) { let Some(age) = s.hit_age.filter(|a| (0.0..1.5).contains(a)) else { continue }; let Some(p) = h.cam.project(s.center, h.size) else { continue }; let q = r(p.x / u - 28.0, p.y / u - 2.0, 56.0, 4.0); if q.r() < 0.0 || q.x > cx.w || q.b() < 0.0 || q.y > cx.hh { continue } let v = (s.hp / s.max_hp).clamp(0., 1.); part(&mut cx.p, q, v, v, 1.0, env(age, 1.36)) }
        let k = ease(self.an.str_k); if k < 0.01 { return } let Some(s) = self.an.str else { return }; /* while building the price has the place right below the crosshair */ let (w, y) = (104.0, cx.hh * 0.5 + 38.0 + if self.key_hints { 27.0 * ease(self.an.build_k) } else { 0.0 }); let q = r(cx.w * 0.5 - w * 0.5, y, w, 5.0); part(&mut cx.p, q, self.an.str_bar.v / 100.0, self.an.str_bar.trail / 100.0, s.built.clamp(0.0, 1.0).max(self.an.str_bar.v / 100.0), k);
        cx.p.icon_w(res_icon(s.res as usize), vec2(q.x - 13.0, q.cy()), 16.0, fade(pal::WHITE, k)); cx.p.textc(T::label(15.0).world().a(k), q.r() + 7.0, q.cy() + 0.5, &format!("{}", s.hp.ceil().max(0.0) as i32));
    }

    /// At most two numbers: the newest hit, and everything before it added up. They stand beside the target, not on it.
    pub(super) fn numbers(&mut self, cx: &mut Cx) {
        if self.moments { return self.hit_sum(cx) }
        let h = cx.h; let u = cx.p.u; const LIFE: f32 = 0.75; let mut live: Vec<&DamageNumber> = h.numbers.iter().filter(|n| (0.0..=LIFE).contains(&n.age) && n.amount.is_finite()).collect(); live.sort_by(|a, b| a.age.total_cmp(&b.age)); let Some(first) = live.first() else { return };
        // pellets of one shot count as one hit
        let split = live.iter().position(|n| n.age - first.age > 0.30 || n.shield != first.shield).unwrap_or(live.len()); let sum = |s: &[&DamageNumber]| s.iter().map(|n| n.amount).sum::<f32>(); let rest = &live[split..]; let Some(s) = h.cam.project(first.pos, h.size) else { return }; let near = (22.0 / s.z.max(1.0)).clamp(0.0, 1.0) * 0.2 + 0.84; let head = live[..split].iter().any(|n| n.head); let rise = |age: f32| if self.still { 8.0 } else { 18.0 * ease(age / LIFE) };
        let x = (s.x / u + 34.0 * near).min(cx.w - 60.0); let y = s.y / u - 26.0; let land = if self.still { 1.0 } else { 1.0 + 0.30 * (1.0 - ease(first.age / FAST)) }; let size = if head { 36.0 } else { 30.0 } * near; let col = if first.shield { pal::SHIELD } else if head { pal::AMBER } else { pal::TEXT }; let a = ease((LIFE - first.age) / BASE); let txt = format!("{}", sum(&live[..split]).round().max(0.0) as i32);
        let w = cx.p.textc(T::disp(size * land).col(col).world().a(a), x, y - rise(first.age), &txt); let tick = vec2(x + w + 11.0 * near, y - rise(first.age)); if head { cx.p.icon_w(Icon::Stake, tick, 20.0 * near, fade(pal::AMBER, a)) } else if first.shield { cx.p.icon_w(Icon::Shield, tick, 17.0 * near, fade(pal::SHIELD, a)) }
        if let Some(n) = rest.first() { cx.p.textc(T::label(20.0 * near).col(pal::DIM).world().a(ease((LIFE - n.age) / BASE)), x, y - rise(first.age) + size * 0.42 + 13.0, &format!("+{}", sum(rest).round().max(0.0) as i32)); }
    }

    pub(super) fn crosshair(&mut self, cx: &mut Cx) {
        let h = cx.h; let c = vec2(cx.w, cx.hh) * 0.5; let u = cx.p.u; let ow = pal::DEEP; let b = ease(self.an.build_k.max(self.an.edit_k)); let vis = h.crosshair && h.scope < 0.5 && self.wh.drive < 0.5; let col = if self.an.hint_k > 0.5 && self.an.hint.as_ref().is_some_and(|g| g.bad) { hex(0xFFB6A4) } else { pal::TEXT };
        if vis && b > 0.01 { for (w, k) in [(3.6, fade(ow, 0.6 * b)), (1.6, fade(col, b))] { let s = 7.0; cx.p.strip(&[c + vec2(-s, -s), c + vec2(s * 0.35, -s), c + vec2(s, -s * 0.35), c + vec2(s, s), c + vec2(-s, s)], w, true, |_| k) } cx.p.circle(c, 1.4, fade(col, b)) }
        let bar = h.shot_block.filter(|p| p.is_finite() && vis && b < 0.5); if let Some(p) = bar { self.barred(cx, p) }
        if vis && b < 0.99 && bar.is_none() { let to = if h.spread_px.is_finite() { (h.spread_px / u).clamp(3.0, 130.0) } else { 3.0 }; /* opens at once, closes gently */ if to >= self.an.gap { self.an.gap = to } else { glide(&mut self.an.gap, to, 0.12, cx.dt) } let g = self.an.gap + 6.0 * b; let al = (1.0 - 0.15 * h.ads) * (1.0 - b);
            if h.shotgun { let rad = g.max(14.0); for (w, k) in [(4.8, fade(ow, 0.66 * al)), (2.4, fade(col, al))] { for i in 0..4 { let m = i as f32 * PI * 0.5 + PI * 0.25; cx.p.arc(c, rad, w, m - 0.42, m + 0.42, 10, |_| k) } } }
            else { let len = 7.0 - 2.0 * h.ads; for (e, k) in [(1.2, fade(ow, 0.70 * al)), (0.0, fade(col, al))] { for (dx, dy) in [(1f32, 0f32), (-1., 0.), (0., 1.), (0., -1.)] { let d = vec2(dx, dy); cx.p.line(c + d * (g - e), c + d * (g + len + e), 2.2 + e * 2.0, k) } } }
            cx.p.circle(c, 2.4, fade(ow, 0.66 * al)); cx.p.circle(c, 1.2, fade(col, al)); self.hook(cx, c, g, al) }
        // hit confirmation: four outer clips; a knockout also drives a coral stake
        let life = if h.hit_kill { 0.55 } else { 0.18 }; if self.moments { self.hit_mark(cx) } else if h.hit_age >= 0.0 && h.hit_age < life { let t = h.hit_age / life; let a = ease((1.0 - t) * 2.2); let shield = h.numbers.iter().any(|n| n.shield && (n.age - h.hit_age).abs() < 0.03); let k = if h.hit_kill { pal::CORAL } else if h.hit_head { pal::AMBER } else if shield { pal::SHIELD } else { pal::TEXT }; let g = if self.still { 13.0 } else { 9.0 + 6.0 * ease(h.hit_age / FAST) } + if h.hit_kill { 4.0 } else { 0.0 }; let (l, w) = if h.hit_kill || h.hit_head { (8.0, 3.0) } else { (6.5, 2.4) };
            for (e, cc) in [(2.2, fade(ow, 0.66 * a)), (0.0, fade(k, a))] { for (sx, sy) in [(1f32, 1f32), (-1., 1.), (-1., -1.), (1., -1.)] { let o = c + vec2(sx, sy) * g; cx.p.strip(&[o + vec2(sx * l * 0.1, sy * l), o + vec2(sx * l * 0.55, sy * l), o + vec2(sx * l, sy * l * 0.55), o + vec2(sx * l, sy * l * 0.1)], w + e, false, |_| cc) } }
            if h.hit_kill { let d = if self.still { 0.0 } else { 10.0 * (1.0 - ease(h.hit_age / BASE)) }; cx.p.icon_w(Icon::Stake, vec2(c.x, c.y - 42.0 - d), 20.0, fade(pal::CORAL, a)) } }
    }

    /// Something close by is about to blow: a coral diamond on the thing itself, or on a ring round the view pointing to it. Its rim closes as time runs out.
    pub(super) fn danger(&mut self, cx: &mut Cx) {
        let h = cx.h; let Some((pos, t)) = h.sandbox.danger.filter(|d| d.0.is_finite() && d.1.is_finite()) else { return }; let t = t.clamp(0.0, 1.0); let u = cx.p.u; let c = vec2(cx.w, cx.hh) * 0.5; let on = h.cam.project(pos + vec3(0.0, 1.1, 0.0), h.size).map(|s| vec2(s.x, s.y) / u).filter(|s| s.x > 90.0 && s.x < cx.w - 90.0 && s.y > 90.0 && s.y < cx.hh - 210.0);
        let d = pos - h.player_pos; let f = vec2(-h.yaw.sin(), -h.yaw.cos()); let (fw, rt) = (d.x * f.x + d.z * f.y, d.x * -f.y + d.z * f.x); let dir = vec2(rt, -fw).normalize_or(vec2(0.0, 1.0)); let q = on.unwrap_or(c + dir * vec2(270.0, 205.0)); let beat = if self.still { 1.0 } else { 0.5 + 0.5 * (h.time * (9.0 + 14.0 * t)).sin() }; let e = 21.0 * if self.still { 1.0 } else { 1.0 + 0.10 * beat }; let di = |e: f32| [vec2(q.x, q.y - e), vec2(q.x + e, q.y), vec2(q.x, q.y + e), vec2(q.x - e, q.y)];
        cx.p.disc(q, 12.0, 0.0, 34.0, fade(pal::DEEP, 0.45)); if on.is_none() { let n = vec2(-dir.y, dir.x); let a = q + dir * 45.0; cx.p.poly(&[a, q + dir * 33.0 - n * 9.0, q + dir * 33.0 + n * 9.0], pal::CORAL) }
        cx.p.poly(&di(e), mix(pal::CORAL, pal::CHALK, 0.30 * beat * t)); cx.p.rect(r(q.x - 1.9, q.y - 10.0, 3.8, 11.5), 0.0, pal::CHALK); cx.p.rect(r(q.x - 1.9, q.y + 4.5, 3.8, 3.8), 0.0, pal::CHALK); cx.p.arc(q, 29.0, 3.4, 0.0, TAU * (1.0 - t), 40, |_| pal::CHALK);
        cx.p.textc(T::label(14.0).mid().world(), q.x, q.y + 42.0, &format!("{} m", d.length().round() as i32));
    }
}
