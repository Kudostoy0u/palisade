//! The drawing of down and revive: the fence of the last strength, the falling word, the ring, the lines
//! about the mates, and the strength on the tag over a mate's head. What changed and when: downed.rs.
use super::*;
use crate::{display::*, draw::*, icons::Icon, moments::land, motion::*, team::mate_colour};
use pal_core::options::LessonPart;
use std::f32::consts::{PI, TAU};

/// From one stake to the next, and its width, design units.
const STEP: f32 = 25.0;
const STAKE_W: f32 = 17.0;
/// What is left standing of a stake that fell.
const STUMP: f32 = 9.0;

const WOOD: Col = hex(0xF4E6C6);
const WOOD_DARK: Col = hex(0xB98F5C);
const EMBER: Col = hex(0xFF7A45);
const INK: Col = hex(0x10182C);

/// The fence stands this much higher while somebody else is being watched: the watching plate and the slots are below it.
const OVER_WATCHING: f32 = 110.0;
/// Middle of the newest line about a mate, share of the window's height; under "Your team plays on" while that stands.
const NOTICE_AT: f32 = 0.25;
const NOTICE_LATE: f32 = 0.36;
/// Nearer than this a mate can reach the player from where he is, metres.
const BESIDE: f32 = 1.5;

/// How long the line about crawling stands, after his first matches.
const CRAWL_LINE: f32 = 4.0;
/// Height of a key in that line.
const CRAWL_KEY: f32 = 21.0;
/// "Whole squad down" stands this long; the place comes right after it.
const TEAM_WORD: f32 = 1.5;

/// Seconds the whole last strength lasts the first, second and third time, as `pal_sim::down::BLEED_SECS`.
const LASTS: [f32; 3] = [60.0, 40.0, 20.0];

/// The last one of the team is down or out: a loss in a match of teams, with nobody left who plays on.
pub(super) fn team_ended(e: &Ending) -> bool {
    !e.won && e.teams > 0 && e.mates == 0
}

/// Seconds between the end of the player or his team and the line with the place.
pub(crate) fn place_after(e: &Ending) -> f32 {
    if team_ended(e) { TEAM_WORD } else { 1.0 }
}

impl News {
    fn style(self, cap: f32) -> Style {
        match self {
            News::Down => Style::coral(cap),
            News::BackUp | News::MeBackUp => Style::gold(cap),
            News::Out => Style::tint(cap, hex(0xAAB2C2)),
        }
    }
}

impl Ui {
    /// What happened to the fence and the ring since the last frame, for their sounds.
    pub fn take_down(&mut self) -> Vec<DownBeat> {
        self.dn.take_beats()
    }

    /// How far the fence has taken the place of vitals, slots and ammunition, 0 to 1.
    pub(crate) fn down_k(&self) -> f32 {
        ease(self.dn.shown)
    }
    /// He is down or still getting up: the name of the place he is in can wait.
    pub(crate) fn fallen(&self) -> bool {
        self.dn.me.is_some()
    }
    /// The player's hands are busy: no prompt, no crosshair.
    pub(crate) fn hands_full(&self) -> bool {
        self.dn.shown > 0.0 || self.dn.ring.as_ref().is_some_and(|r| r.ended.is_none())
    }

    pub(crate) fn downed(&mut self, cx: &mut Cx) {
        if let Some(me) = self.dn.me {
            self.dusk(cx, me);
            self.fence(cx, me);
            self.down_word(cx);
        }
        if let Some(ring) = &self.dn.ring {
            self.ring(cx, ring);
        }
        self.team_word(cx);
        if !self.dn.word_up() {
            for (row, n) in self.dn.notices.iter().rev().enumerate() {
                self.notice(cx, n, row as f32);
            }
        }
    }

    /// The picture darkens from the corners as the strength goes, red at the rim with a slow heartbeat;
    /// a helping hand pushes it back.
    fn dusk(&self, cx: &mut Cx, me: DownView) {
        let lost = 1.0 - me.left;
        let helped = me.reviver.map_or(0.0, |_| me.done);
        let beat = self.pulse(cx.h.time, 0.8 + 0.7 * lost);
        let a = ease(self.dn.shown) * (1.0 - 0.7 * helped);
        let middle = vec2(cx.w, cx.hh) * 0.5;
        let corner = middle.length() + 4.0;
        let clear = corner * (0.62 - 0.22 * lost);
        let night = fade(hex(0x1B0A16), cx.p.alpha * a * 0.80);
        cx.p.mask_ring(middle, clear, corner + 200.0, corner * 1.06 - clear, 64, night);
        cx.p.vignette(cx.w, cx.hh, 105.0 + 45.0 * lost, fade(hex(0xD8361F), a * (0.26 + 0.26 * lost * beat)));
    }

    /// Where the fence stands: left end and ground line.
    fn fence_at(&self, cx: &Cx) -> Vec2 {
        let lift = OVER_WATCHING * ease(self.an.spec_k);
        vec2(cx.w * 0.5 - STEP * STAKES as f32 * 0.5, cx.hh - 74.0 - lift - cx.s[3])
    }

    fn fence(&self, cx: &mut Cx, me: DownView) {
        let s = &self.dn;
        let still = self.still;
        let before = cx.p.alpha;
        cx.p.alpha = before * ease(s.shown);
        let ground = self.fence_at(cx);
        let painted = if still { 1.0 } else { ease(s.age.max(0.0) / 0.26) };
        let painted = if s.age < 0.0 { 1.0 } else { painted };
        let left = vec2(ground.x - 196.0, ground.y - 28.0);
        self.stroke(cx, left, STEP * STAKES as f32 + 470.0, 100.0, fade(INK, 0.92), painted, 33.0, 0.70);

        // the whole fence jumps when a blow lands, and when the word does
        let landed = s.age - WORD_HOLD - WORD_DROP;
        let shaken = |t: f32| if (0.0..0.24).contains(&t) { (t * 52.0).sin() * (1.0 - t / 0.24) } else { 0.0 };
        let jolt = if still { 0.0 } else { 5.0 * shaken(s.blow) + 3.0 * shaken(landed) };
        let foot = ground + vec2(jolt, 0.0);
        let helped = me.reviver.is_some();
        for i in 0..STAKES {
            self.stake_at(cx, foot, i, &me);
        }
        self.ropes(cx, foot, me.left);

        self.seconds(cx, foot, &me);
        if !helped && s.age >= 0.0 {
            self.nearest(cx, ground);
            self.crawl(cx, ground);
        }
        cx.p.alpha = before;
    }

    /// Two ropes tie the stakes that still stand whole; the loose end hangs down.
    fn ropes(&self, cx: &mut Cx, foot: Vec2, left: f32) {
        let whole = (left * STAKES as f32).floor();
        let s = &self.dn;
        let tied = if self.still || s.age < 0.0 { 1.0 } else { ease((s.age - 0.26) / 0.20) };
        if whole < 1.0 || tied <= 0.0 {
            return;
        }
        let end = STEP * whole - 2.0;
        for (up, sag) in [(15.0, 1.4), (30.0, -1.0)] {
            let steps = 4 * whole as usize;
            let mut points: Vec<Vec2> = (0..=steps)
                .map(|k| {
                    let x = k as f32 / steps as f32;
                    // over one stake, under the next
                    let wave = (x * whole * PI).cos() * 0.9 + sag * (x * PI).sin();
                    foot + vec2(1.0 + (x * end - 1.0) * tied, -up + wave)
                })
                .collect();
            let last = points[steps];
            points.extend([last + vec2(3.5, 3.0), last + vec2(4.5, 9.0)]);
            cx.p.strip(&points, 5.0, false, |_| fade(pal::DEEP, 0.92));
            cx.p.strip(&points, 2.4, false, |_| hex(0xE0B674));
        }
    }

    fn stake_at(&self, cx: &mut Cx, foot: Vec2, i: usize, me: &DownView) {
        let s = &self.dn;
        let helped = me.reviver.is_some();
        let full = 49.0 + 13.0 * grain(i, 5);
        let part = (me.left * STAKES as f32 - i as f32).clamp(0.0, 1.0);
        let rise = if self.still || s.age < 0.0 { 1.0 } else { land(s.age - 0.06 - 0.022 * i as f32, 0.16) };
        let base = foot + vec2(STEP * (i as f32 + 0.5), 0.0);
        let lean = (grain(i, 9) - 0.5) * 0.10;
        let low = me.left <= 0.3 && !helped;
        let (top, bottom) = if low { (hex(0xFFB489), hex(0xC4452A)) } else { (WOOD, WOOD_DARK) };

        if let Some(t) = s.fell[i] {
            stake(&mut cx.p, base, lean, STUMP, i, fade(mix(WOOD, INK, 0.52), 0.95), fade(mix(WOOD_DARK, INK, 0.55), 0.95));
            if t < FALL && !self.still {
                // it tips over the way a felled post does: slowly, then all at once
                let k = t / FALL;
                let a = 1.0 - ease((k - 0.55) / 0.45);
                let over = base + vec2(4.0, -STUMP + 14.0 * k * k);
                stake(&mut cx.p, over, lean + 1.5 * k * k, full * 0.82, i, fade(EMBER, a), fade(WOOD_DARK, a));
            }
            return;
        }
        let burning = part < 1.0;
        let height = (STUMP + (full - STUMP) * part) * rise;
        if burning {
            // how tall it was stays visible
            stake(&mut cx.p, base, lean, full * rise, i, fade(WOOD, 0.17), fade(WOOD, 0.10));
        }
        stake(&mut cx.p, base, lean, height, i, top, bottom);
        if burning && !helped && rise > 0.9 {
            let glow = 0.75 + 0.25 * self.pulse(cx.h.time, if low { 2.2 } else { 1.1 });
            let tip = base + vec2(lean * height, -height + 2.0);
            cx.p.disc(tip, 9.0, 0.0, 22.0, fade(EMBER, 0.42 * glow));
            let half = STAKE_W * 0.5 - 0.5;
            cx.p.line(tip - vec2(half, -1.5), tip + vec2(half, 1.5), 4.2, fade(EMBER, glow));
            cx.p.line(tip - vec2(half - 3.0, -0.5), tip + vec2(half - 3.0, 1.0), 1.7, fade(hex(0xFFF0C8), glow));
        }
    }

    /// Seconds left, to the right of the fence.
    fn seconds(&self, cx: &mut Cx, foot: Vec2, me: &DownView) {
        let s = &self.dn;
        let helped = me.reviver.is_some();
        let secs = seconds_left(me);
        let last = secs <= 10.0 && !helped;
        let a = if self.still || s.age < 0.0 { 1.0 } else { ease((s.age - 0.20) / 0.12) };
        let style = if last { Style::coral(44.0) } else { Style::cream(44.0) };
        // every second of the last ten is a beat
        let beat = if last && !self.still { 0.14 * (1.0 - land(secs.ceil() - secs, 0.22)) } else { 0.0 };
        let text = format!("{}", secs.ceil() as u32);
        let at = foot + vec2(STEP * STAKES as f32 + 20.0, -9.0);
        let pose = |_: usize| Pose { scale: Vec2::splat(1.0 + beat), ..Pose::REST };
        let w = line(&mut cx.p, style.wear(0.2).a(a), at.x, at.y, &text, pose);
        cx.p.textc(T::label(21.0).world().a(a), at.x + w + 7.0, at.y - 8.0, "s");
    }

    /// The mate who is on his way, else the closest one who can help: who, how far, which way.
    fn nearest(&self, cx: &mut Cx, ground: Vec2) {
        let h = cx.h;
        let standing = || h.team.iter().filter(|m| m.state == MateState::Up && m.pos.is_finite());
        let away = |m: &MateHud| m.pos.distance_squared(h.player_pos);
        let coming = standing().find(|m| h.down_help.coming == Some(m.actor));
        let Some(m) = coming.or_else(|| standing().min_by(|a, b| away(a).total_cmp(&away(b)))) else { return };
        let name = name_of(&h.team, m.actor);
        let beside = m.pos.distance(h.player_pos) <= BESIDE;
        let far = format!("{} m", metres(h, m.pos));
        // behind the arrow only when the words do not say it already
        let (text, behind) = match (beside, coming.is_some()) {
            (true, _) => (format!("{name} is beside you"), String::new()),
            (_, true) => (format!("{name} is coming"), far),
            _ => (format!("{name} is {far} away"), String::new()),
        };
        let t = T::label(18.0).world();
        let (w, more) = (cx.p.tw(t, &text), cx.p.tw(t, &behind));
        let y = ground.y - 88.0;
        let x = cx.w * 0.5 - (w + more) * 0.5 - 12.0;
        self.stroke(cx, vec2(x - 26.0, y), w + more + 128.0, 29.0, fade(INK, 0.88), 1.0, 61.0, 0.6);
        cx.p.textc(if coming.is_some() { t.col(hex(0xFFD98A)) } else { t }, x, y, &text);
        cx.p.icon_rot(Icon::Arrow, vec2(x + w + 18.0, y), 18.0, bearing(h, m.pos), pal::AMBER);
        cx.p.textc(t, x + w + 34.0, y, &behind);
    }

    /// What he can still do: his own keys and three words, below the fence.
    fn crawl(&self, cx: &mut Cx, ground: Vec2) {
        let help = &cx.h.down_help;
        let t = self.dn.age;
        let leaves = if help.stays { 0.0 } else { ease((t - CRAWL_LINE) / 0.3) };
        let a = if self.still { 1.0 } else { ease((t - 0.35) / 0.2) } * (1.0 - leaves);
        if help.crawl.is_empty() || a <= 0.0 {
            return;
        }
        let words = T::label(18.0).world();
        let text = "Crawl to cover";
        let part_w = |p: &Painter, part: &LessonPart| match part {
            LessonPart::Key(k) => key_w(p, CRAWL_KEY, k),
            LessonPart::Text(s) => p.tw(words, s),
        };
        let keys: f32 = help.crawl.iter().map(|part| part_w(&cx.p, part) + 5.0).sum::<f32>() + 5.0;
        let wide = keys + cx.p.tw(words, text);
        let (mut x, y) = (cx.w * 0.5 - wide * 0.5, ground.y + 35.0);
        let before = cx.p.alpha;
        cx.p.alpha = before * a;
        self.stroke(cx, vec2(x - 26.0, y), wide + 60.0, 31.0, fade(INK, 0.88), 1.0, 83.0, 0.6);
        for part in &help.crawl {
            let w = part_w(&cx.p, part);
            match part {
                LessonPart::Key(k) => {
                    cx.p.key(vec2(x + w * 0.5, y), CRAWL_KEY, k, 0.0);
                }
                LessonPart::Text(s) => {
                    cx.p.textc(words, x, y, s);
                }
            }
            x += w + 5.0;
        }
        cx.p.textc(words, x + 5.0, y, text);
        cx.p.alpha = before;
    }

    /// The last one of the team has gone down, and with him everybody is out: the word of the fence once more, for all of them.
    fn team_word(&self, cx: &mut Cx) {
        let h = cx.h;
        let Some(e) = h.ending.as_ref().filter(|e| team_ended(e)) else { return };
        let t = e.age - e.late;
        if !(0.0..TEAM_WORD).contains(&t) || h.team.is_empty() {
            return;
        }
        let text = if h.team.len() == 1 { "BOTH DOWN" } else { "WHOLE SQUAD DOWN" };
        let mut style = Style::coral(112.0).wear(0.3);
        // between the small map and its mirror image: the map is still there for a moment
        style.cap *= (cx.w * 0.58 / width(&cx.p, style, text)).clamp(0.3, 1.0);
        let (wide, cap) = (width(&cx.p, style, text), style.cap);
        let at = vec2((cx.w - wide) * 0.5, cx.hh * 0.40);
        let still = self.still;
        let gone = ((t - TEAM_WORD + 0.2) / 0.2).clamp(0.0, 1.0);
        let before = cx.p.alpha;
        cx.p.alpha = before * (1.0 - gone);
        let brush = if still { 1.0 } else { ease((t - 0.02) / 0.24) };
        self.stroke(cx, vec2(at.x - 46.0, at.y - cap * 0.41), wide + 150.0, cap * 0.79, fade(hex(0x5E1624), 0.92), brush, 12.0, 1.0);
        line(&mut cx.p, style, at.x, at.y, text, |i| {
            if still {
                return Pose { a: ease(t / SLOW), ..Pose::REST };
            }
            let own = t - 0.05 - 0.016 * i as f32;
            Pose { off: vec2(0.0, land(own, 0.13) - 1.0), a: ease(own / 0.05), ..Pose::REST }
        });
        cx.p.alpha = before;
    }

    /// "DOWN" stands over the middle for a moment, then drops onto the left end of the fence and stays there.
    fn down_word(&self, cx: &mut Cx) {
        let t = self.dn.age;
        let foot = self.fence_at(cx);
        let small = Style::coral(44.0).wear(0.3);
        let small_w = width(&cx.p, small, "DOWN");
        let rest = vec2(foot.x - small_w - 26.0, foot.y - 9.0);
        let before = cx.p.alpha;
        cx.p.alpha = before * ease(self.dn.shown);
        if self.still || t < 0.0 || t > WORD_HOLD + WORD_DROP {
            line(&mut cx.p, small, rest.x, rest.y, "DOWN", |_| Pose::REST);
        } else {
            let big_w = width(&cx.p, Style::coral(112.0), "DOWN");
            let high = vec2((cx.w - big_w) * 0.5, cx.hh * 0.40);
            let fall = ((t - WORD_HOLD) / WORD_DROP).clamp(0.0, 1.0);
            let paint = fade(hex(0x5E1624), 0.92 * (1.0 - ease(fall * 2.5)));
            let brush = ease((t - 0.02) / 0.20);
            self.stroke(cx, vec2(high.x - 78.0, high.y - 46.0), big_w + 190.0, 88.0, paint, brush, 12.0, 1.0);
            let k = fall * fall;
            let at = high.lerp(rest, k);
            let style = Style::coral(112.0 + (44.0 - 112.0) * k).wear(0.3);
            line(&mut cx.p, style, at.x, at.y, "DOWN", |i| {
                let own = t - 0.05 - 0.035 * i as f32;
                let drop = 1.0 - land(own, 0.13);
                Pose { off: vec2(0.0, -0.9 * drop), turn: 0.10 * fall * (1.0 - fall) * 4.0, a: ease(own / 0.05), ..Pose::REST }
            });
        }
        cx.p.alpha = before;
    }

    /// One stroke of paint that closes to a ring while somebody is helped up.
    fn ring(&self, cx: &mut Cx, ring: &Ring) {
        let still = self.still;
        let (out, up) = ring.ended.unwrap_or((0.0, false));
        // a finished ring shines for a moment before it goes
        let gone = (out / RING_OUT).clamp(0.0, 1.0).powi(2);
        let enter = if still { 1.0 } else { land(ring.age, 0.14) };
        let grow = if still { 1.0 } else if up { 1.0 + 0.38 * gone } else { 0.80 + 0.20 * enter };
        let shiver = if still || up || ring.ended.is_none() { 0.0 } else { (out * 60.0).sin() * 5.0 * (1.0 - gone) };
        let c = vec2(cx.w * 0.5 + shiver, cx.hh * 0.5 + 104.0);
        let before = cx.p.alpha;
        cx.p.alpha = before * (1.0 - gone) * if still { 1.0 } else { ease(ring.age / 0.08) };

        let rad = 50.0 * grow;
        // broken off: the paint runs back the way it came
        let k = if up { 1.0 } else { ring.done * (1.0 - gone) };
        let paint = match ring.ended {
            Some((_, true)) => hex(0xFFF3D2),
            Some((_, false)) => pal::CORAL,
            None => mix(pal::AMBER, hex(0xFFE7AE), 0.45 * ring.done * ring.done),
        };
        cx.p.disc(c, rad - 4.0, 0.0, 26.0, fade(pal::DEEP, 0.55));
        brush_ring(&mut cx.p, c + vec2(1.5, 2.5), rad, 13.0, 1.0, fade(INK, 0.92), 7.0);
        cx.p.arc(c, rad, 1.6, 0.0, TAU, 48, |_| fade(pal::TEXT, 0.26));
        if k > 0.004 {
            brush_ring(&mut cx.p, c, rad, 9.5, k, paint, 19.0);
        }
        cx.p.icon_w(Icon::Hand, c, 46.0 * if up { 1.0 + 0.2 * gone } else { 1.0 }, pal::TEXT);
        cx.p.alpha = before * (1.0 - gone);
        self.note(cx, c + vec2(0.0, 84.0), 19.0, &ring.caption, ring.age, 71.0);
        cx.p.alpha = before;
    }

    /// Name and what happened, in the moment face on a stroke of ink. `row` 0 is the newest.
    fn notice(&self, cx: &mut Cx, n: &Notice, row: f32) {
        let still = self.still;
        let out = ((n.age - n.news.hold()) / 0.25).clamp(0.0, 1.0);
        let me = n.news == News::MeBackUp;
        let name = n.name.to_uppercase();
        let own_face = can(&name);
        let mut cap = if me { 40.0 } else { 30.0 };
        let far = (n.news == News::Down).then(|| n.actor.and_then(|a| mate(&cx.h.team, a))).flatten();
        let far = far.filter(|m| m.pos.is_finite() && m.pos.distance(cx.h.player_pos) > BESIDE).map(|m| (format!("{} m", metres(cx.h, m.pos)), bearing(cx.h, m.pos)));

        // a long name makes the whole line smaller, never wider than the window
        let label = |cap: f32| T::label(cap * 1.06).world();
        let name_w = |p: &Painter, cap: f32| match (me, own_face) {
            (true, _) => 0.0,
            (_, true) => width(p, Style::cream(cap), &name) + cap * 0.45,
            (_, false) => p.tw(label(cap), &n.name) + cap * 0.45,
        };
        let marks = if me { 0.0 } else { 7.0 * (n.place.min(3) as f32 + 1.0) + 10.0 };
        let far_w = far.as_ref().map_or(0.0, |(d, _)| 40.0 + cx.p.tw(T::label(19.0), d));
        let total = |p: &Painter, cap: f32| marks + name_w(p, cap) + width(p, n.news.style(cap), n.news.words()) + far_w;
        let most = cx.w - 220.0;
        let wide = total(&cx.p, cap);
        if wide > most {
            cap *= ((most - marks - far_w) / (wide - marks - far_w)).clamp(0.3, 1.0);
        }
        let wide = total(&cx.p, cap);
        let mut x = (cx.w - wide) * 0.5;
        let at = if cx.h.ending.is_some() { NOTICE_LATE } else { NOTICE_AT };
        let y = cx.hh * at + cap * 0.5 + row * 50.0;

        let before = cx.p.alpha;
        cx.p.alpha = before * (1.0 - out) * (1.0 - 0.14 * row);
        let brush = if still { 1.0 } else { ease(n.age / 0.20) };
        let seed = 27.0 + 4.0 * n.place.min(3) as f32;
        self.stroke(cx, vec2(x - 44.0, y - cap * 0.46), wide + if far.is_some() { 190.0 } else { 120.0 }, cap * 1.62, fade(INK, 0.88), brush, seed, 0.85);
        if !me {
            let k = if still { 1.0 } else { land(n.age - 0.04, 0.14) };
            cx.p.stakes(x, y, n.place.min(3) as usize + 1, 4.4, 2.6, 21.0 * k, mate_colour(cx.h, n.place));
            x += marks;
            let slide = |i: usize| {
                let own = n.age - 0.05 - 0.014 * i as f32;
                let off = if still { 0.0 } else { (land(own, 0.12) - 1.0) * 0.8 + 1.2 * out * out };
                Pose { off: vec2(off, 0.0), a: if still { 1.0 } else { ease(own / 0.05) }, ..Pose::REST }
            };
            if own_face {
                line(&mut cx.p, Style::cream(cap).wear(0.25), x, y, &name, slide);
            } else {
                let a = if still { 1.0 } else { ease((n.age - 0.05) / 0.10) };
                cx.p.textc(label(cap).a(a), x, y - cap * 0.46, &n.name);
            }
            x += name_w(&cx.p, cap);
        }
        // "is down" comes down, "is back up" comes up
        let from = if n.news == News::Down || n.news == News::Out { -1.0 } else { 0.9 };
        let words = line(&mut cx.p, n.news.style(cap).wear(0.25), x, y, n.news.words(), |i| {
            let own = n.age - 0.16 - 0.018 * i as f32;
            let off = if still { 0.0 } else { from * (1.0 - land(own, 0.13)) };
            Pose { off: vec2(0.0, off), a: if still { 1.0 } else { ease(own / 0.05) }, ..Pose::REST }
        });
        if let Some((metres, turn)) = far {
            let a = if still { 1.0 } else { ease((n.age - 0.30) / 0.10) };
            let x = x + words + 24.0;
            cx.p.icon_rot(Icon::Arrow, vec2(x, y - cap * 0.46), 19.0, turn, fade(pal::AMBER, a));
            cx.p.textc(T::label(19.0).world().a(a), x + 14.0, y - cap * 0.46, &metres);
        }
        cx.p.alpha = before;
    }
}

/// On the tag over a mate's head (team.rs): the same fence in miniature along its top while he is down, a
/// rising bar while he is helped up. The tag is part of the display, so both show through walls.
pub(crate) fn strength_on_tag(p: &mut Painter, tag: R, state: MateState) {
    let (left, done) = match state {
        MateState::Down { left } => (unit(left) * STAKES as f32, None),
        MateState::Reviving { done } => (0.0, Some(unit(done))),
        _ => return,
    };
    if let Some(done) = done {
        let track = r(tag.x, tag.b() - 4.0, tag.w, 4.0);
        p.rect(track, 0.0, pal::DEEP);
        p.rect(r(track.x, track.y, track.w * done, track.h), 0.0, pal::AMBER);
        return;
    }
    // the clipped corner of the tag stays free
    let step = (tag.w - 14.0) / STAKES as f32;
    for i in 0..STAKES {
        let part = (left - i as f32).clamp(0.0, 1.0);
        let height = if part > 0.0 { 4.0 + (6.0 + 3.0 * grain(i, 5)) * part } else { 2.5 };
        let (x, width) = (tag.x + 3.0 + step * i as f32, step - 2.0);
        p.rect(r(x - 1.0, tag.y - height - 1.0, width + 2.0, height + 1.0), 0.0, fade(pal::DEEP, 0.85));
        let colour = if part > 0.0 { WOOD } else { mix(WOOD_DARK, INK, 0.5) };
        p.stake(x, tag.y, width, height, if i % 2 == 0 { 3.0 } else { -3.0 }, colour);
    }
}

fn metres(h: &HudState, to: Vec3) -> i32 {
    (to - h.player_pos).length().round().min(9999.0) as i32
}

/// Turn of an arrow that points up when `to` lies straight ahead.
fn bearing(h: &HudState, to: Vec3) -> f32 {
    let d = to - h.player_pos;
    d.x.atan2(-d.z) + h.yaw
}

/// One hewn stake: an ink edge, a light and a shaded face that meet at the point, one line of grain.
/// `lean` in radians, about its foot.
fn stake(p: &mut Painter, foot: Vec2, lean: f32, height: f32, i: usize, top: Col, bottom: Col) {
    if height < 1.0 {
        return;
    }
    let (sn, cs) = lean.sin_cos();
    let at = |x: f32, y: f32| foot + vec2(x * cs + y * sn, x * sn - y * cs);
    let half = STAKE_W * 0.5;
    // a short stump is broken off almost flat, a whole stake runs to a point off the middle
    let point = (6.0 + 9.0 * grain(i, 3)).min(height * 0.32);
    let tip = half * if i % 2 == 0 { -0.35 } else { 0.40 };
    let (l, r) = (height - point * (0.70 + 0.5 * grain(i, 11)), height - point);
    let edge = 2.0;
    let ink = fade(pal::DEEP, top[3] as f32 / 255.0);
    let around = [at(-half - edge, -edge), at(-half - edge, l + edge * 0.4), at(tip, height + edge * 1.5), at(half + edge, r + edge * 0.4), at(half + edge, -edge)];
    p.poly(&around, ink);
    let lit = |n: usize| if n == 0 || n == 4 { bottom } else { top };
    p.poly_c(&[at(-half, 0.0), at(-half, l), at(tip, height), at(half, r), at(half, 0.0)], lit);
    // the side away from the light
    let fold = half * (0.10 + 0.30 * grain(i, 7));
    let dark = |n: usize| mix(if n == 1 || n == 2 { top } else { bottom }, pal::DEEP, 0.30);
    p.poly_c(&[at(fold, 0.0), at(tip, height), at(half, r), at(half, 0.0)], dark);
    if height > 26.0 {
        let x = -half * (0.35 + 0.25 * grain(i, 13));
        let from = height * (0.30 + 0.2 * grain(i, 17));
        p.line(at(x, from), at(x + 1.0, l - 5.0), 1.1, mix(top, bottom, 0.85));
    }
}

/// The brush of [`Ui::stroke`], bent round a circle. Starts at the top, runs clockwise, overlaps its own beginning a little.
fn brush_ring(p: &mut Painter, c: Vec2, rad: f32, half: f32, k: f32, col: Col, seed: f32) {
    const SEGMENTS: usize = 60;
    const START: f32 = -0.14;
    const SPAN: f32 = TAU + 0.30;
    let color = fade(col, p.alpha);
    if color[3] == 0 || rad <= half {
        return;
    }
    let len = SPAN * rad / half;
    let u = p.u;
    let at = |n: usize, side: f32| {
        let t = n as f32 / SEGMENTS as f32;
        let a = START + SPAN * t;
        // a hand does not draw a perfect circle, and presses harder in the middle of the stroke
        let r = rad + (a * 2.0 + seed).sin() * rad * 0.018 + (t - 0.5) * half * 0.35;
        let w = half * (0.80 + 0.30 * (t * PI).sin());
        let q = (c + vec2(a.sin(), -a.cos()) * (r - side * w)) * u;
        let past = if k >= 1.0 { 9.0 } else { k * (len + 2.0) - t * len };
        UiVertex { pos: [q.x, q.y], uv: [0.0; 2], color, mode: 5, rect: [t * len, side, past, seed], extra: [len, 0.45, 0.95, 0.0] }
    };
    for n in 0..SEGMENTS {
        quad(p.out, [at(n, -1.0), at(n + 1, -1.0), at(n + 1, 1.0), at(n, 1.0)]);
    }
}

/// A different, always equal number from 0 to 1 for every stake.
fn grain(i: usize, salt: u32) -> f32 {
    let n = (i as u32 + 1).wrapping_mul(374_761_393) ^ salt.wrapping_mul(668_265_263);
    ((n ^ (n >> 13)).wrapping_mul(1_274_126_177) >> 16) as f32 / 65_535.0
}

/// Seconds until the last strength is gone. They stand still while somebody helps.
fn seconds_left(me: &DownView) -> f32 {
    let time = (me.times.max(1) as usize - 1).min(LASTS.len() - 1);
    me.left * LASTS[time]
}
