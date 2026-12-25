//! The big moments on the screen: being hit, hitting, eliminating, falling, winning, arriving. One language: the axe-cut face of `display.rs`, coral and brass over ink,
//! edges that tear instead of fade. Everything is a pure function of the ages the app hands over, so a paused game or a capture shows the same picture.
use std::f32::consts::PI;
use crate::{display::*, draw::*, icons::Icon, motion::*, *};

/// The full pole stands still this long before the plate falls.
const HOLD_BEFORE: f32 = 0.18;
/// How long a blow stays on the screen.
const BLOW: f32 = 1.15;
/// In at once, past the mark by a tenth, back, still: the weight of everything that lands.
pub(crate) fn land(t: f32, secs: f32) -> f32 { let x = (t / secs).max(0.0); if x >= 1.6 { 1.0 } else { 1.0 - (1.0 - x.min(1.0)).powi(3) + 0.10 * (x.min(1.6) / 1.6 * PI).sin() * (x / 1.6) } }

impl Ui {
    /// Hits taken. The arc stands where the attacker is, relative to the view, and turns with it; its length, thickness and heat follow the damage.
    pub(crate) fn blows(&mut self, cx: &mut Cx) {
        let h = cx.h; let old: Vec<Blow>; let list: &[Blow] = if h.blows.is_empty() { old = h.damage_dirs.iter().map(|&(y, age)| Blow { yaw: Some(y), age, amount: 28.0, kind: BlowKind::Health, seed: 0.0 }).collect(); &old } else { &h.blows };
        for b in list.iter().take(6) { if !(0.0..BLOW).contains(&b.age) || !b.amount.is_finite() { continue } self.blow(cx, b) }
    }
    fn blow(&mut self, cx: &mut Cx, b: &Blow) {
        let calm = self.still; let near = b.kind == BlowKind::NearMiss; let s = if near { 0.10 } else { (b.amount / 80.0).clamp(0.05, 1.0).powf(0.8) }; let life = if near { 0.45 } else { 0.70 + 0.45 * s }; let t = b.age / life; if t >= 1.0 { return }
        let (col, kind) = match b.kind { BlowKind::Health => (hex(0xF2452B), 0.0), BlowKind::Shield => (hex(0x58D6E8), 1.0), BlowKind::ShieldBroken => (hex(0x8FEDFA), 2.0), BlowKind::Squall => (hex(0xB23A4C), 3.0), BlowKind::NearMiss => (hex(0xE9DDC3), 4.0) };
        let c = vec2(cx.w, cx.hh) * 0.5; let squall = b.kind == BlowKind::Squall; let (rx, ry) = if squall { (cx.w * 0.47, cx.hh * 0.45) } else { (cx.hh * 0.35, cx.hh * 0.27) }; let punch = if calm { 0.0 } else { 0.10 * (1.0 - ease(b.age / 0.11)) - 0.018 * ((b.age / 0.24).clamp(0.0, 1.0) * PI).sin() };
        let (m, half) = match b.yaw { Some(y) if y.is_finite() => (-y, 0.36 + 0.36 * s), _ => (0.0, 40.0) }; let half = if near { half * 0.62 } else { half }; let thick = (0.040 + 0.085 * s) * if b.kind == BlowKind::Shield { 1.35 } else { 1.0 } * if near { 1.15 } else { 1.0 }; let a = if calm { 0.75 } else { 1.0 } * ease((1.0 - t) * 3.0);
        let seed = 3.0 + b.seed; let seg = 28usize; let u = cx.p.u; let (sn, cs) = m.sin_cos(); let (lo, hi) = (0.90, 1.0 + thick * 3.6); let span = half.min(PI); let seg = if squall { 64 } else { seg }; let color = fade(col, a * cx.p.alpha);
        // the ring lives in the ellipse's own space, so the arc keeps clear of the target on every side
        let at = |k: usize, r: f32| { let g = (k as f32 / seg as f32 * 2.0 - 1.0) * span; let q = vec2(g.sin(), g.cos()) * r; let d = vec2(q.x * cs + q.y * sn, q.x * sn - q.y * cs); let ry = if squall { ry } else { let k = d.y.clamp(0.0, 1.0); ry - cx.hh * 0.045 * k * k * (3.0 - 2.0 * k) }; let p = (c + d * vec2(rx, ry) * (1.0 + punch)) * u; UiVertex { pos: [p.x, p.y], uv: [0.0; 2], color, mode: 4, rect: [q.x, q.y, 0.55 + 0.6 * s, t], extra: [half, thick, seed, kind] } };
        for k in 0..seg { quad(cx.p.out, [at(k, lo), at(k + 1, lo), at(k + 1, hi), at(k, hi)]) }
    }

    // ------------------------------------------------ hitting ------------------------------------------------
    /// Four chisel cuts round the crosshair, thick outside, a hair inside. They snap in, spring out and fall apart; the one that drops somebody is bigger, coral, and turns.
    pub(crate) fn hit_mark(&mut self, cx: &mut Cx) {
        let h = cx.h; let t = h.hit_age; let life = if h.hit_kill { 0.50 } else if h.hit_head { 0.26 } else { 0.18 }; if !(0.0..life).contains(&t) { return }
        let shield = h.numbers.iter().any(|n| n.shield && (n.age - t).abs() < 0.03); let (hot, body) = if h.hit_kill { (hex(0xFFD9C2), pal::CORAL) } else if h.hit_head { (hex(0xFFF3C4), pal::AMBER) } else if shield { (pal::WHITE, pal::SHIELD) } else { (pal::WHITE, hex(0xF3E7CC)) };
        let k = t / life; let a = ease((1.0 - k) * 2.6); let c = vec2(cx.w, cx.hh) * 0.5; let big = if h.hit_kill { 1.55 } else if h.hit_head { 1.22 } else { 1.0 }; let pop = if self.still { 1.0 } else { land(t, 0.05) };
        let near = (6.5 + 3.5 * big * pop) + if self.still { 0.0 } else { 5.0 * ease(k * 1.2) * k }; let len = 11.0 * big * (1.25 - 0.25 * pop) * (1.0 - 0.45 * k * k); let fat = 2.7 * big * (1.0 - 0.5 * k); let turn = if h.hit_kill && !self.still { 0.30 * (1.0 - ease(t / 0.12)) } else { 0.0 };
        for (grow, shift, top, bot) in [(1.7, 0.9, fade(pal::DEEP, 0.72 * a), fade(pal::DEEP, 0.72 * a)), (0.0, 0.0, fade(hot, a), fade(body, a))] { for i in 0..4 {
            let m = PI * 0.25 + PI * 0.5 * i as f32 + turn; let d = vec2(m.cos(), m.sin()); let n = vec2(-d.y, d.x); let s = c + vec2(0.0, shift); let (p0, p1) = (near - grow, near + len + grow);
            // the outer end is cut like a stake, all four the same way round
            cx.p.quad4([s + d * p0 - n * (0.45 + grow * 0.6), s + d * p0 + n * (0.45 + grow * 0.6), s + d * p1 + n * (fat + grow), s + d * (p1 - 3.4 * big) - n * (fat + grow)], [top, top, bot, bot]);
        } }
        if h.hit_kill && !self.still { let e = ease(t / 0.30); let ring = 20.0 + 24.0 * e; let al = fade(hex(0xFFB08A), 0.75 * (1.0 - e)); for i in 0..4 { let m = PI * 0.5 * i as f32; cx.p.arc(c, ring, 3.2 * (1.0 - e) + 0.4, m - 0.34, m + 0.34, 8, |_| al) } }
    }
    /// What the shots at one target add up to, in the moment face, at the free side of the head. It grows with every hit and drops away in the end.
    pub(crate) fn hit_sum(&mut self, cx: &mut Cx) {
        const LIFE: f32 = 0.85; let h = cx.h; let mut live: Vec<&DamageNumber> = h.numbers.iter().filter(|n| n.age >= 0.0 && n.age.is_finite() && n.amount.is_finite()).collect(); live.sort_by(|a, b| a.age.total_cmp(&b.age)); let Some(first) = live.first().copied().filter(|n| n.age <= LIFE) else { return };
        // everything that landed without a pause is one sum, however long ago it began: it must not shrink while it is read
        let mut n = 1; while n < live.len() && live[n].age - live[n - 1].age <= DamageNumber::PAUSE { n += 1 } let sum = live[..n].iter().map(|n| n.amount).sum::<f32>().round().max(0.0) as i32; if sum == 0 { return }
        let u = cx.p.u; let Some(s) = h.cam.project(first.pos, h.size) else { return }; let near = (22.0 / s.z.max(1.0)).clamp(0.0, 1.0) * 0.22 + 0.80; let head = live[..n].iter().any(|n| n.head); let t = first.age; let out = ((t - 0.60) / (LIFE - 0.60)).clamp(0.0, 1.0);
        let cap = (if head { 33.0 } else { 26.0 } + (sum as f32 / 100.0).min(1.2) * 7.0) * near; let st = if head { Style::gold(cap) } else if first.shield { Style::tint(cap, pal::SHIELD) } else { Style::cream(cap) }.wear(0.0).a(1.0 - out * out); let txt = format!("{sum}"); let w = width(&cx.p, st, &txt);
        let mv = if self.still { 0.0 } else { 1.0 }; let x = (s.x / u + 34.0 * near).min(cx.w - w - 30.0); let y = s.y / u - 14.0 + mv * (16.0 * out * out - 9.0 * ease(t / 0.5)); let pop = 1.0 + mv * 0.42 * (1.0 - land(t, 0.10));
        line(&mut cx.p, st, x, y, &txt, |i| Pose { off: Vec2::ZERO, scale: Vec2::splat(pop), turn: mv * 0.10 * out * (i as f32 - 1.0), a: 1.0 });
        let tick = vec2(x + w + 13.0 * near, y - cap * 0.5); let a = 1.0 - out; if head { cx.p.icon_w(Icon::Stake, tick, 19.0 * near, fade(pal::AMBER, a)) } else if first.shield { cx.p.icon_w(Icon::Shield, tick, 16.0 * near, fade(pal::SHIELD, a)) }
    }
    /// Somebody is out, and it was you: one line under the body, on a stroke of paint, once the light in the world has had its first quarter second.
    pub(crate) fn elim_line(&mut self, cx: &mut Cx) {
        let Some((name, age)) = &cx.h.elim_banner else { return }; /* the last one: the picture belongs to the winner, who turns to the camera where this line would stand */ if cx.h.ending.as_ref().is_some_and(|e| e.won) { return } let t = *age - 0.12; const HOLD: f32 = 1.85; if t <= 0.0 || t > HOLD + 0.2 { return } let still = self.still; let out = ((t - HOLD) / 0.2).clamp(0.0, 1.0);
        let name = name.to_uppercase(); let (a, b) = (Style::coral(25.0).wear(0.25), Style::cream(25.0).wear(0.25)); let wa = width(&cx.p, a, "ELIMINATED"); let mine = can(&name); let tn = T::label(26.0).world(); let wb = if mine { width(&cx.p, b, &name) } else { cx.p.tw(tn, &name) }; let full = wa + 13.0 + wb; let x = cx.w * 0.5 - full * 0.5; let y = cx.hh * 0.5 + 224.0;
        self.stroke(cx, vec2(x - 34.0, y - 11.0), full + 84.0, 23.0, fade(hex(0x131C33), 0.86 * (1.0 - out)), if still { 1.0 } else { ease(t / 0.22) }, 5.0, 0.9);
        let pose = move |i: usize, from: f32| { let k = t - from - 0.018 * i as f32; if still { Pose { a: 1.0 - out, ..Pose::REST } } else { Pose { off: vec2((1.0 - land(k, 0.11)) * 0.9 + out * out * 1.2, 0.0), a: ease(k / 0.05) * (1.0 - out), ..Pose::REST } } };
        line(&mut cx.p, a, x, y, "ELIMINATED", |i| pose(i, 0.02)); if mine { line(&mut cx.p, b, x + wa + 13.0, y, &name, |i| pose(i, 0.12)); } else { cx.p.textc(tn.a(ease((t - 0.12) / BASE) * (1.0 - out)), x + wa + 13.0, y - 12.0, &name); }
    }
    /// A stroke of marking paint from `at` (its left end, on the middle line), `w` long and `hh` wide; `k` = how much of it is painted.
    pub(crate) fn stroke(&self, cx: &mut Cx, at: Vec2, w: f32, hh: f32, c: Col, k: f32, seed: f32, dry: f32) {
        let half = hh * 0.5; let len = w / half; let u = cx.p.u; let color = fade(c, cx.p.alpha); if color[3] == 0 || k <= 0.0 { return } let lean = 0.22 * half;
        let v = |a: f32, b: f32| { let p = (at + vec2(a * w - b * lean, b * half)) * u; UiVertex { pos: [p.x, p.y], uv: [0.0; 2], color, mode: 5, rect: [a * len, b, if k >= 1.0 { 9.0 } else { k * (len + 2.0) - a * len }, seed], extra: [len, dry, 0.93, 0.0] } }; quad(cx.p.out, [v(0.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(0.0, 1.0)]);
    }

    /// A small line that belongs to a big one. It never stands bare on the world: a dry stroke of ink runs in under it first. `c` = middle of the line.
    pub(crate) fn note(&self, cx: &mut Cx, c: Vec2, size: f32, s: &str, t: f32, seed: f32) {
        if s.is_empty() || (t <= 0.0 && !self.still) { return } let tt = T::label(size).mid().world().a(if self.still { 1.0 } else { ease((t - 0.07) / BASE) }); let w = cx.p.tw(tt, s); let hh = size * 1.55;
        self.stroke(cx, c - vec2(w * 0.5 + hh * 0.9, 0.0), w + hh * 1.9, hh, fade(hex(0x10182C), 0.86), if self.still { 1.0 } else { ease(t / 0.20) }, seed, 0.55); cx.p.textc(tt, c.x, c.y, s);
    }

    // ------------------------------------------------ the end ------------------------------------------------
    /// Your place, `t` seconds after it should appear. The figures drop in one after the other and hit the paint at 0.16 s; a line of your own follows.
    pub(crate) fn place_line(&mut self, cx: &mut Cx, t: f32, at: f32) {
        let h = cx.h; let Some(e) = &h.ending else { return }; if t <= 0.0 { return } let still = self.still; let s = crate::ending::ordinal(h.place.max(1)).to_uppercase(); let of = crate::ending::among(e, h.place).to_uppercase(); let near = crate::ending::close(e, h.place);
        let cap = 104.0; let st = if near { Style::gold(cap) } else { Style::cream(cap) }.shine(if still { -1.0 } else { (t - 0.34) / 0.55 }); let so = Style::cream(36.0).wear(0.3); let (w1, w2) = (width(&cx.p, st, &s), width(&cx.p, so, &of)); let full = w1 + 26.0 + w2; let x = cx.w * 0.5 - full * 0.5; let y = cx.hh * at + cx.s[1] + 52.0;
        let hit = t - 0.13; if hit > 0.0 || still { self.stroke(cx, vec2(x - 74.0, y - 8.0), full + 190.0, 62.0, fade(if near { hex(0x8E3B1E) } else { hex(0xC8402A) }, 0.95), if still { 1.0 } else { ease(hit / 0.26) }, 21.0, 1.0) }
        line(&mut cx.p, st, x, y, &s, |i| { let k = t - 0.035 * i as f32; if still { return Pose { a: ease(t / SLOW), ..Pose::REST } } let l = land(k, 0.15); Pose { off: vec2(0.12, -0.16) * (1.0 - l), scale: Vec2::splat(1.0 + 0.42 * (1.0 - l)), turn: -0.12 * (1.0 - l), a: ease(k / 0.06) } });
        line(&mut cx.p, so, x + w1 + 26.0, y, &of, |_| { let k = t - 0.20; if still { return Pose { a: ease(t / SLOW), ..Pose::REST } } Pose { off: vec2(1.6 * (1.0 - land(k, 0.16)), 0.0), a: ease(k / 0.08), ..Pose::REST } });
        // one line: a record if there is one, else who is left
        let k = ease((t - 0.42) / SLOW); if k > 0.0 { let sub = match &e.record { Some((a, n)) => format!("{a} {n}"), None => standing(e.teams > 0, h.place) }; self.note(cx, vec2(cx.w * 0.5, y + 49.0), 21.0, &sub, t - 0.42, 35.0); }
    }
    /// The player is out, the team is not: says so where the place would stand, then leaves the picture to the mate being watched. The words come in one after the other, as at a win, only smaller and cooler: nothing is decided yet.
    pub(crate) fn team_plays_on(&mut self, cx: &mut Cx, e: &Ending, at: f32) {
        let t = e.age - 1.0; let out = 1.0 - ease((t - 5.0) / 0.4); if t <= 0.0 || out <= 0.0 { return } let still = self.still; let sv = cx.p.alpha; cx.p.alpha = sv * out; let s = "YOUR TEAM PLAYS ON"; let mut st = Style::cream(62.0).wear(0.35); let w = width(&cx.p, st, s); let fit = ((cx.w - 160.0) / w.max(1.0)).min(1.0); st.cap *= fit;
        let full = w * fit; let x = cx.w * 0.5 - full * 0.5; let y = cx.hh * at + cx.s[1] + 34.0; self.stroke(cx, vec2(x - 60.0, y - 6.0), full + 150.0, 42.0, fade(hex(0xC8402A), 0.95), if still { 1.0 } else { ease((t - 0.08) / 0.34) }, 51.0, 1.0);
        line(&mut cx.p, st, x, y, s, |i| { let k = t - 0.018 * i as f32; if still { return Pose { a: ease(t / SLOW), ..Pose::REST } } let l = land(k, 0.15); Pose { off: vec2(0.0, -0.14 * (1.0 - l)), scale: Vec2::splat(1.0 + 0.36 * (1.0 - l)), a: ease(k / 0.06), ..Pose::REST } });
        let left = match e.teams_left { 1 => "1 team left".to_string(), n => format!("{n} teams left") }; if t > 0.5 || still { self.note(cx, vec2(cx.w * 0.5, y + 42.0), 23.0, &left, t - 0.5, 41.0) } cx.p.alpha = sv;
    }
    /// Who or what did it, at the foot: their weapon on a plate in its rarity colour, their name in the big face, how far away, how many they have. `out` 0..1 = leaving.
    pub(crate) fn culprit_strip(&mut self, cx: &mut Cx, t: f32, out: f32) {
        let h = cx.h; let Some(e) = &h.ending else { return }; if t <= 0.0 || out >= 1.0 { return } let still = self.still; let mv = if still { 0.0 } else { 1.0 }; let item = e.item.map_or(String::new(), |i| Self::name(h, i)); let rar = crate::rack::field(&SlotView { item: e.item, rarity: e.rarity, ..Default::default() });
        let (cap, head, sub, far) = match e.cause { EndCause::Rival => ("Eliminated by", e.by.clone(), item, true), EndCause::Squall => ("Caught by", "The Squall".into(), "Stay inside the white circle".into(), false), EndCause::Fall => ("Eliminated by", "A long way down".into(), "Land in water, or on a ramp".into(), false), EndCause::Own => ("Eliminated by", "Your own blast".into(), item, false) };
        let head = head.to_uppercase(); let mut sn = Style::cream(50.0).wear(0.45); let room = 430.0; let mine = can(&head); if mine { let w = width(&cx.p, sn, &head); if w > room { sn.cap *= (room / w).max(0.5) } } let wn = if mine { width(&cx.p, sn, &head) } else { cx.p.tw(T::disp(52.0), &head).min(room) };
        let who = format!("{} by {}", if e.by_kills == 1 { "elimination" } else { "eliminations" }, e.by); let mut ct = T::label(18.0); let ww = cx.p.tw(ct, &who); if ww > 230.0 { ct.size *= (230.0 / ww).max(0.66) } let cw = cx.p.tw(ct, &who);
        let pic = 168.0; let wide = pic + 26.0 + wn.max(330.0) + if far { 30.0 + cw } else { 0.0 }; let x = cx.w * 0.5 - wide * 0.5; let y = cx.hh - 120.0 - cx.s[3]; let sv = cx.p.alpha; cx.p.alpha = sv * (1.0 - out); let slide = mv * (-60.0 * out * out);
        // the ground: a broad stroke of ink, painted from the weapon towards the right
        self.stroke(cx, vec2(x - 56.0 + slide, y - 3.0), wide + if far { 330.0 } else { 300.0 }, 162.0, fade(hex(0x10182C), 0.95), if still { 1.0 } else { ease(t / 0.30) }, 33.0, 0.85);
        // weapon: a leaning plate with one cut corner; the side view arrives a moment later and always leaves at least 14 % of the plate free above and below
        let pk = if still { 1.0 } else { land(t - 0.06, 0.16) }; let pa = ease((t - 0.06) / 0.07); let (px, ph) = (x + pic * 0.5 + slide - 40.0 * (1.0 - pk) * mv, 104.0); let l = 0.22 * ph * 0.5; let (a, b, c0) = (px - pic * 0.5, px + pic * 0.5, 20.0);
        let plate = |g: f32, dy: f32| [vec2(a + l - g, y - ph * 0.5 - g + dy), vec2(b + l - c0 + g * 0.4, y - ph * 0.5 - g + dy), vec2(b + l - c0 * 0.22 + g, y - ph * 0.5 + c0 + dy), vec2(b - l + g, y + ph * 0.5 + g + dy), vec2(a - l - g, y + ph * 0.5 + g + dy)];
        cx.p.poly(&plate(2.0, 5.0), fade(pal::DEEP, 0.9 * pa)); let (hi, lo) = (mix(rar, pal::WHITE, 0.28), mix(rar, pal::DEEP, 0.38)); cx.p.poly(&plate(1.8, 0.0), fade(mix(rar, pal::WHITE, 0.62), pa)); cx.p.poly_c(&plate(0.0, 0.0), |i| fade(if i < 2 { hi } else if i == 2 { rar } else { lo }, pa));
        if let Some(i) = e.item { let k = if still { 1.0 } else { land(t - 0.06, 0.18) }; let ia = ease((t - 0.06) / 0.07); let c = vec2(px + 9.0 * (1.0 - k) * mv, y); let w = 2.0 * 0.71 * ph; cx.p.profile(i, c + vec2(3.0, 5.0), w, fade(pal::DEEP, 0.45 * ia)); cx.p.profile(i, c, w, fade(pal::WHITE, ia)) }
        else if let Some(i) = match e.cause { EndCause::Squall => Some(Icon::Squall), EndCause::Fall => Some(Icon::Drop), _ => None } { cx.p.icon(i, vec2(px, y), 74.0, fade(pal::CHALK, pa)) }
        let tx = x + pic + 26.0 + slide; let ta = ease((t - 0.06) / BASE); cx.p.textc(T::label(20.0).col(hex(0xFF8F74)).a(ta), tx + 10.0, y - 47.0, cap);
        if mine { line(&mut cx.p, sn, tx, y + 18.0, &head, |i| { let k = t - 0.06 - 0.016 * i as f32; if still { Pose { a: ta, ..Pose::REST } } else { Pose { off: vec2(0.8 * (1.0 - land(k, 0.14)), 0.0), a: ease(k / 0.06), ..Pose::REST } } }); } else { cx.p.textc(T::disp(52.0).a(ta), tx, y - 2.0, &head); }
        let sa = ease((t - 0.26) / BASE); let mut sx = tx - 4.0; let up = sub.to_uppercase(); if e.item.is_some() && can(&up) { sx += line(&mut cx.p, Style::tint(20.0, rar).wear(0.0).a(sa), sx, y + 50.0, &up, |_| Pose::REST) + 16.0 } else if !sub.is_empty() { sx += cx.p.textc(T::label(18.0).a(sa), sx, y + 41.0, &sub) + 16.0 }
        if far { cx.p.textc(T::label(18.0).a(sa), sx, y + 41.0, &format!("from {} m", e.distance.round().max(0.0) as i32));
            // their count, as heavy as the name
            let n = format!("{}", e.by_kills); let nx = tx + wn.max(330.0) + 34.0; let k = if still { 1.0 } else { land(t - 0.30, 0.14) }; let na = ease((t - 0.30) / 0.06); line(&mut cx.p, Style::coral(50.0).a(na), nx, y + 18.0, &n, |_| Pose { scale: Vec2::splat(1.0 + 0.6 * (1.0 - k)), ..Pose::REST }); cx.p.textc(ct.a(na), nx - 5.0, y + 41.0, &who); }
        cx.p.alpha = sv;
    }
    /// The win: three words in gold in the top quarter, each on its own beat, then light runs through them once. Two figures stand at the sides; the middle belongs to the winner.
    pub(crate) fn win_line(&mut self, cx: &mut Cx, t: f32, eliminated: u32, survived: f32) {
        if t <= 0.0 { return } let still = self.still; let h = cx.h; let st = Style::gold(84.0).shine(if still { -1.0 } else { (t - 0.62) / 0.70 }); let mut words = crate::ending::title(h.ending.as_ref()).split(' '); let words: [&str; 3] = std::array::from_fn(|_| words.next().unwrap_or("")); let gap = 32.0; let ws = words.map(|w| width(&cx.p, st, w)); let full = ws.iter().sum::<f32>() + gap * 2.0; let fit = ((cx.w - 160.0) / full).min(1.0); let st = Style { cap: st.cap * fit, ..st };
        let x0 = cx.w * 0.5 - full * fit * 0.5; let y = cx.hh * 0.115 + cx.s[1] + 42.0; self.stroke(cx, vec2(x0 - 90.0, y - 8.0), full * fit + 230.0, 62.0, fade(hex(0x9A3A1C), 0.95), if still { 1.0 } else { ease((t - 0.10) / 0.50) }, 61.0, 1.0);
        let mut x = x0; for (n, w) in words.iter().enumerate() { let from = 0.17 * n as f32; line(&mut cx.p, st, x, y, w, |i| { let k = t - from - 0.012 * i as f32; if still { return Pose { a: ease(t / SLOW), ..Pose::REST } } let l = land(k, 0.16); Pose { off: vec2(0.0, -0.12 * (1.0 - l)), scale: Vec2::splat(1.0 + 0.38 * (1.0 - l)), a: ease(k / 0.06), ..Pose::REST } }); x += (ws[n] + gap) * fit }
        let k = ease((t - 0.75) / SLOW); if k > 0.0 { let e = h.ending.as_ref(); let s = match e.and_then(|e| e.record.as_ref()) { Some((a, n)) => format!("{a} {n}"), None => format!("1st {}", e.map_or_else(|| "of 1".to_string(), |e| crate::ending::among(e, 1))) }; self.note(cx, vec2(cx.w * 0.5, y + 48.0), 25.0, &s, t - 0.75, 33.0); }
        let secs = if survived.is_finite() { survived.max(0.0) as u32 } else { 0 }; for (n, (big, small)) in [(format!("{eliminated}"), if eliminated == 1 { "elimination" } else { "eliminations" }), (format!("{}:{:02}", secs / 60, secs % 60), "survived")].iter().enumerate() {
            let q = t - 1.05 - 0.22 * n as f32; if q <= 0.0 && !still { continue } let st = Style::cream(76.0).wear(0.5); let w = width(&cx.p, st, big); let c = cx.w * if n == 0 { 0.17 } else { 0.83 }; let y = cx.hh * 0.56; let l = if still { 1.0 } else { land(q, 0.15) }; let a = if still { ease(t / SLOW) } else { ease(q / 0.06) };
            self.stroke(cx, vec2(c - w * 0.5 - 40.0, y - 6.0), w + 110.0, 40.0, fade(hex(0xC8402A), 0.95), if still { 1.0 } else { ease((q - 0.10) / 0.24) }, 71.0 + 9.0 * n as f32, 1.0); line(&mut cx.p, st, c - w * 0.5, y, big, |_| Pose { off: vec2(0.0, -0.4 * (1.0 - l)), scale: Vec2::splat(1.0 + 0.6 * (1.0 - l)), a, ..Pose::REST }); self.note(cx, vec2(c, y + 42.0), 25.0, small, q - 0.14, 37.0 + n as f32 * 5.0); }
    }

    // ------------------------------------------------ arriving, warnings ------------------------------------------------
    /// Arriving somewhere with a name: brushed on high in the view, over a stroke of marking paint; gone after two seconds.
    pub(crate) fn place_name(&mut self, cx: &mut Cx, name: &str, t: f32, y: f32, tag: &str) {
        const HOLD: f32 = 2.1; if t <= 0.0 || t > HOLD + 0.3 { return } let still = self.still; let out = ((t - HOLD) / 0.3).clamp(0.0, 1.0); let s = name.to_uppercase(); let mut st = Style::cream(46.0).wear(0.5); let w = width(&cx.p, st, &s); if w > cx.w * 0.6 { st.cap *= cx.w * 0.6 / w } let w = width(&cx.p, st, &s); let x = cx.w * 0.5 - w * 0.5; let sv = cx.p.alpha; cx.p.alpha = sv * (1.0 - out);
        self.stroke(cx, vec2(x - 44.0, y + 6.0), w + 130.0, 24.0, hex(0xC8402A), if still { 1.0 } else { ease((t - 0.04) / 0.40) }, name.len() as f32 * 3.0, 1.0); let k = if still { 1.0 } else { ease(t / 0.45) }; line(&mut cx.p, st.reveal(k).shine(if still { -1.0 } else { (t - 0.45) / 0.6 }), x, y, &s, |_| Pose { off: vec2(0.35 * out * out, 0.0), ..Pose::REST });
        if !tag.is_empty() { self.note(cx, vec2(cx.w * 0.5, y + 37.0), 18.0, &format!("Map square {tag}"), t - 0.28, 41.0); } cx.p.alpha = sv;
    }
    /// The Squall and other news for everybody: a painted band with the line in the big face. Returns the height it takes.
    pub(crate) fn news(&mut self, cx: &mut Cx, a: &str, b: &str, t: f32, y: f32) -> f32 {
        let k = env(t, 3.4); if k <= 0.0 { return 0.0 } let still = self.still; let squall = a.contains("Squall"); let s = a.to_uppercase(); let st = Style::cream(27.0).wear(0.25); let w = width(&cx.p, st, &s); let c = cx.w * 0.5; let x = c - w * 0.5 + 16.0; let sv = cx.p.alpha; cx.p.alpha = sv * k;
        self.stroke(cx, vec2(x - 82.0, y + 24.0), w + 160.0, 50.0, fade(if squall { hex(0xA8323F) } else { hex(0x17233F) }, 0.95), if still { 1.0 } else { ease(t / 0.28) }, 47.0, 0.9); let i = if still { 1.0 } else { land(t - 0.05, 0.14) }; cx.p.icon(if squall { Icon::Squall } else { Icon::Flag }, vec2(x - 32.0, y + 24.0), 26.0 * (1.0 + 0.5 * (1.0 - i)), pal::CHALK);
        line(&mut cx.p, st, x, y + 37.0, &s, |i| { let q = t - 0.08 - 0.010 * i as f32; if still { Pose::REST } else { Pose { off: vec2(0.7 * (1.0 - land(q, 0.12)), 0.0), a: ease(q / 0.05), ..Pose::REST } } }); self.note(cx, vec2(c, y + 66.0), 19.0, b, t - 0.22, 43.0); cx.p.alpha = sv; (if b.is_empty() { 60.0 } else { 100.0 }) * k
    }
    /// Light runs over the world once, `k` = 0 to 1 of its way: a narrow bright edge and a long warm wake, soft on every side.
    /// It is born at the edge of the panel and leaves on the right; what is read on the panel stays as it is.
    pub(crate) fn gleam(&self, cx: &mut Cx, k: f32) {
        // across, from the end of the wake to the front: distance from the edge in widths of the picture, strength, colour
        const ACROSS: [(f32, f32, u32); 8] = [(-0.34, 0.0, 0xE0603A), (-0.22, 0.07, 0xE0603A), (-0.12, 0.17, 0xF0A040), (-0.045, 0.30, 0xFFD27A), (-0.010, 0.52, 0xFFF3D2), (0.0, 0.62, 0xFFFBEE), (0.010, 0.20, 0xFFF3D2), (0.045, 0.0, 0xFFF3D2)];
        const ROWS: usize = 6;
        let (edge, lean) = (pal_core::math::lerp(0.42, 1.30, k) * cx.w, cx.hh * 0.45);
        let strength = (k * PI).sin();
        let corner = |(across, alpha, rgb): (f32, f32, u32), row: usize| {
            let down = row as f32 / ROWS as f32;
            let x = edge + across * cx.w + lean * (0.5 - down);
            let world = ((x / cx.w - 0.52) / 0.10).clamp(0.0, 1.0);
            // strongest at the height of the plate, never cut off at the top or the bottom
            let height = 1.0 - 0.75 * ((down - 0.6) / 0.6).powi(2);
            (vec2(x, down * cx.hh), fade(hex(rgb), alpha * strength * world * height))
        };
        for pair in ACROSS.windows(2) {
            for row in 0..ROWS {
                let [a, b, c, d] = [corner(pair[0], row), corner(pair[1], row), corner(pair[1], row + 1), corner(pair[0], row + 1)];
                cx.p.quad4([a.0, b.0, c.0, d.0], [a.1, b.1, c.1, d.1]);
            }
        }
    }
    /// The next rank, `t` seconds after the pole started its last bit; `secs` = how long the moment lasts. The plate comes down 0.37 s in, together with its sound; the ground above it stays free for the reward.
    /// `at` = middle of the plate's foot line, `room` = width it may use, paint included; everything scales to that.
    pub(crate) fn rank_up(&mut self, cx: &mut Cx, t: f32, secs: f32, rank: u32, title: &str, unlock: &str, at: Vec2, room: f32) {
        const HIT: f32 = 0.37; let still = self.still; let q = t - HOLD_BEFORE; if q <= 0.0 && !still { return } let out = ((t - secs + 0.22) / 0.22).clamp(0.0, 1.0); if out >= 1.0 { return } let sv = cx.p.alpha; cx.p.alpha = sv * (1.0 - out);
        let c = at; let s = format!("LEVEL {rank}"); let g = (room * 0.78 / width(&cx.p, Style::gold(82.0), &s).max(1.0)).clamp(0.35, 1.0); let st = Style::gold(82.0 * g).wear(0.5).shine(if still { -1.0 } else { (t - HIT - 0.10) / 0.6 }); let w = width(&cx.p, st, &s); let hit = t - HIT; let k = if still { 1.0 } else { (q / (HIT - HOLD_BEFORE)).clamp(0.0, 1.0) }; let fall = k * k;
        // struck: chips of paint fly from under the plate
        if hit > 0.0 && hit < 0.42 && !still { let e = ease(hit / 0.42); for i in 0..14 { let m = i as f32 * 2.399 + 0.4; let far = 0.75 + 0.45 * ((i * 7 % 5) as f32 / 4.0); let d = vec2(m.cos() * 1.9, m.sin() * 0.62); let p = c + (vec2(0.0, -34.0) + d * (62.0 + 95.0 * e * far)) * g; let n = d.normalize_or(Vec2::X); let l = 15.0 * g * far * (1.0 - e); let f = vec2(-n.y, n.x) * 3.4 * (1.0 - e); let col = fade(if i % 3 == 0 { pal::CHALK } else if i % 3 == 1 { pal::AMBER } else { hex(0xC8402A) }, 1.0 - e * e); cx.p.quad4([p - n * l - f * 0.2, p - n * l + f * 0.2, p + f, p + n * 5.0 * (1.0 - e) - f], [fade(col, 0.2), fade(col, 0.2), col, col]) } }
        // title and reward never stand bare on the world: they get ink under them
        let a = if still { 1.0 } else { ease((hit - 0.12) / BASE) }; let b = if still { 1.0 } else { ease((hit - 0.26) / BASE) }; let up = title.to_uppercase(); let ts = Style::cream(30.0 * g.max(0.72)).wear(0.2).a(a); let own = can(&up); let tt = T::label(30.0 * g.max(0.72)).world().a(a); let tw = if title.is_empty() { 0.0 } else if own { width(&cx.p, ts, &up) } else { cx.p.tw(tt, title) };
        let (t1, t2) = (T::label(21.0 * g.max(0.85)).world().col(pal::AMBER).a(b), T::label(21.0 * g.max(0.85)).world().a(b)); let w1 = cx.p.tw(t1, "Unlocked"); let uw = if unlock.is_empty() { 0.0 } else { w1 + 9.0 + cx.p.tw(t2, unlock) }; let (rows, broad) = (if uw > 0.0 && tw > 0.0 { 82.0 } else { 52.0 } * g.max(0.8), tw.max(uw)); let uy = c.y + if tw > 0.0 { 79.0 * g.max(0.8) } else { 14.0 * g + rows * 0.5 };
        if broad > 0.0 && (hit > 0.05 || still) { self.stroke(cx, vec2(c.x - broad * 0.5 - 46.0 * g, c.y + 14.0 * g + rows * 0.5), broad + 120.0 * g, rows, fade(hex(0x10182C), 0.94), if still { 1.0 } else { ease((hit - 0.05) / 0.26) }, 51.0, 0.85) }
        if hit > 0.0 || still { self.stroke(cx, vec2(c.x - w * 0.5 - 40.0 * g, c.y - 8.0 * g), w + 104.0 * g, 60.0 * g, hex(0x9A3A1C), if still { 1.0 } else { ease(hit / 0.24) }, 90.0 + (rank % 50) as f32, 1.0) }
        let give = (hit / 0.16).clamp(0.0, 1.0); let after = if still { 1.0 } else { 1.0 - 0.07 * (give * PI).sin() * (1.0 - give) }; let z = if still { 1.0 } else { (1.3 - 0.3 * fall) * after };
        // one plate, not single letters: every letter keeps its place in the line while it falls
        let mid = w * 0.5 / st.cap; let mut pen: Vec<f32> = vec![]; cx.p.font.disp.layout(&s, 0.0, |_, x| pen.push(x)); line(&mut cx.p, st, c.x - w * 0.5, c.y, &s, |i| { let d = pen.get(i).copied().unwrap_or(mid) + 0.3 - mid; Pose { off: vec2(d * (z - 1.0) + 0.5 * out * out, 0.55 * (1.0 - fall)), scale: Vec2::splat(z), turn: 0.0, a: ease(k / 0.5) } });
        if tw > 0.0 && a > 0.0 { if own { line(&mut cx.p, ts, c.x - tw * 0.5, c.y + 57.0 * g.max(0.8), &up, |_| Pose::REST); } else { cx.p.textc(tt, c.x - tw * 0.5, c.y + 43.0 * g.max(0.8), title); } }
        if uw > 0.0 && b > 0.0 { let x = c.x - uw * 0.5; cx.p.textc(t1, x, uy, "Unlocked"); cx.p.textc(t2, x + w1 + 9.0, uy, unlock); } cx.p.alpha = sv;
    }
    /// The same line once more on the page: settled, no entrance, 480 x 90 units from (x, y).
    pub(crate) fn place_head(&mut self, cx: &mut Cx, x: f32, y: f32, won: bool) {
        let h = cx.h; let base = y + 52.0; let (big, of, near, l) = if won { (crate::ending::title(h.ending.as_ref()).to_string(), String::new(), true, String::new()) } else {
            let Some(e) = &h.ending else { return }; let mut l = match e.cause { EndCause::Rival => format!("Eliminated by {}", e.by), EndCause::Squall => "Caught by the Squall".into(), EndCause::Fall => "Eliminated by a long way down".into(), EndCause::Own => "Eliminated by your own blast".into() };
            if e.cause == EndCause::Rival { if let Some(i) = e.item { l += ", "; l += &Self::name(h, i) } if e.distance.is_finite() { l += &format!(", from {} m", e.distance.round().max(0.0) as i32) } }
            (crate::ending::ordinal(h.place.max(1)).to_uppercase(), crate::ending::among(e, h.place).to_uppercase(), crate::ending::close(e, h.place), l) };
        let mut st = if near { Style::gold(50.0) } else { Style::cream(50.0) }; let w = width(&cx.p, st, &big); if w > 440.0 { st.cap *= 440.0 / w } let so = Style::cream(20.0).wear(0.0); let (w1, w2) = (width(&cx.p, st, &big), if of.is_empty() { 0.0 } else { width(&cx.p, so, &of) });
        self.stroke(cx, vec2(x - 26.0, base - 5.0), w1 + w2 + if won { 70.0 } else { 110.0 }, 30.0, fade(if near { hex(0x8E3B1E) } else { hex(0xC8402A) }, 0.95), 1.0, 21.0, 1.0); line(&mut cx.p, st, x, base, &big, |_| Pose::REST); if !of.is_empty() { line(&mut cx.p, so, x + w1 + 13.0, base, &of, |_| Pose::REST); }
        let mut t = T::label(18.0).world(); let w = cx.p.tw(t, &l); if w > 480.0 { t.size *= (480.0 / w).max(0.7) } cx.p.textc(t, x, y + 78.0, &l);
    }
    /// Your own cover stops this shot: the crosshair closes into a bit of leaning fence, and a chipped mark sits where the bullet would really land. Never on the player: behind the body only the dots are left. On and off at once: the answer itself is steady.
    pub(crate) fn barred(&self, cx: &mut Cx, hit: Vec3) {
        let c = vec2(cx.w, cx.hh) * 0.5; let u = cx.p.u; let (ink, lit, hot) = (fade(pal::DEEP, 0.85), pal::WHITE, hex(0xFF6A4D));
        if let Some(q) = cx.h.cam.project(hit, cx.h.size) { let q = vec2(q.x, q.y) / u; let d = q - c; let far = d.length();
            if far.is_finite() && far > 15.0 && far < cx.hh * 0.45 { let n = d / far; let a = c + n * 14.0; if far > 44.0 { for i in 0..3 { let m = a + n * (7.0 + 8.0 * i as f32); let w = 1.0 - 0.25 * i as f32; cx.p.circle(m, 2.2 * w + 0.4, fade(ink, 0.7)); cx.p.circle(m, 1.3 * w, lit) } }
                if !self.on_body(cx, q) { for (g, col) in [(1.7, ink), (0.0, hot)] { for i in 0..3 { let m = i as f32 * PI * 2.0 / 3.0 + 0.5; cx.p.arc(q, 7.5, 2.8 + g * 1.6, m - 0.78 - g * 0.10, m + 0.78 + g * 0.10, 10, |_| col) } cx.p.circle(q, 1.5 + g * 0.8, if g > 0.0 { ink } else { lit }) } } } }
        let post = |x: f32, e: f32| (c + vec2(x - 2.2, 9.0 + e), c + vec2(x + 2.2, -9.0 - e)); let (l, r) = (c + vec2(-15.0, 1.6), c + vec2(15.0, -1.6)); let e = vec2(1.6, -0.17);
        cx.p.line(l - e, r + e, 8.0, ink); for x in [-7.0f32, 7.0] { let (a, b) = post(x, 1.6); cx.p.line(a, b, 6.4, ink) } for x in [-7.0f32, 7.0] { let (a, b) = post(x, 0.0); cx.p.line(a, b, 3.2, lit) } cx.p.line(l, r, 4.8, hot);
    }
    /// Is this place on the screen covered by the player's own body?
    fn on_body(&self, cx: &Cx, q: Vec2) -> bool {
        let at = |y: f32| cx.h.cam.project(cx.h.player_pos + Vec3::Y * y, cx.h.size).map(|v| vec2(v.x, v.y) / cx.p.u); let (Some(a), Some(b)) = (at(0.1), at(1.75)) else { return false };
        let d = b - a; let k = ((q - a).dot(d) / d.length_squared().max(1.0)).clamp(0.0, 1.0); q.distance(a + d * k) < d.length() * 0.27 + 9.0
    }
    /// What the winner did, in three cells under the title: eliminations, time, and the gun they won with (left out with empty hands). `y` = top of the row, 64 high; `t` = seconds since the page opened.
    pub(crate) fn feats(&mut self, cx: &mut Cx, x: f32, y: f32, w: f32, gun: Option<ItemKind>, t: f32) {
        if !(w > 60.0) { return } let h = cx.h; let still = self.still; let s = if h.survived.is_finite() { h.survived.clamp(0.0, 35999.0) as u32 } else { 0 };
        let cells = [(format!("{}", h.kills), if h.kills == 1 { "elimination" } else { "eliminations" }.to_string()), (format!("{}:{:02}", s / 60, s % 60), "survived".to_string())]; let mut at = x; let step = w * 0.29;
        for (i, (big, small)) in cells.iter().enumerate() {
            let k = t - 0.10 - 0.08 * i as f32; let a = if still { 1.0 } else { ease(k / 0.07) }; let l = if still { 1.0 } else { land(k, 0.14) }; let mut st = Style::cream(36.0).a(a); let bw = width(&cx.p, st, big); if bw > step - 16.0 { st.cap *= (step - 16.0) / bw }
            line(&mut cx.p, st, at - 5.0, y + 38.0, big, |_| Pose { scale: Vec2::splat(1.0 + 0.5 * (1.0 - l)), ..Pose::REST }); let mut c = T::label(17.0).col(pal::DIM).a(a); let cw = cx.p.tw(c, small); if cw > step - 10.0 { c.size *= (step - 10.0) / cw } cx.p.textc(c, at, y + 56.0, small); at += step;
        }
        if let Some(g) = gun { let k = t - 0.26; let a = if still { 1.0 } else { ease(k / 0.07) }; let l = if still { 1.0 } else { land(k, 0.18) }; let room = (x + w - at).max(40.0); let c = vec2(at + 44.0 + 26.0 * (1.0 - l), y + 18.0);
            // a dab of paint behind the gun, so that a dark one stands off the dark page
            self.stroke(cx, vec2(at - 8.0, y + 21.0), 112.0, 30.0, fade(hex(0xC8402A), 0.9 * a), if still { 1.0 } else { ease(k / 0.16) }, 47.0, 0.8);
            cx.p.item(g, c + vec2(2.5, 4.5), 88.0, fade(pal::DEEP, 0.5 * a)); cx.p.item(g, c, 88.0, fade(pal::WHITE, a)); let n = Self::name(h, g); let mut c = T::label(17.0).col(pal::DIM).a(a); let nw = cx.p.tw(c, &n); if nw > room { c.size *= (room / nw).max(0.6) } cx.p.textc(c, at, y + 56.0, &n); }
    }
}
/// How many were left when the place was decided: always one less than the place. The live count goes on falling while the line is read, and
/// "50th of 50" over "1 still standing" looks like a mistake.
fn standing(teams: bool, place: u32) -> String {
    let left = place.saturating_sub(1).max(1);
    match (teams, left) {
        (true, 1) => "1 team still standing".into(),
        (true, n) => format!("{n} teams still standing"),
        (false, n) => format!("{n} still standing"),
    }
}
#[cfg(test)] mod numbers {
    use super::*;
    #[test] fn place_total_and_standing_agree() {
        for (teams, place, line) in [(false, 50, "49 still standing"), (false, 2, "1 still standing"), (true, 12, "11 teams still standing"), (true, 2, "1 team still standing")] {
            assert_eq!(standing(teams, place), line);
        }
    }
}
