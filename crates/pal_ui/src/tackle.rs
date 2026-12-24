//! Fishing, seen from the player: how far the cast goes, the bite, the pull on the line. Data: `pal_core::sandbox::FishHud`. Owner: UI.
//! The player watches the float, not the interface, so the strain stands round the crosshair, where the corner of the eye catches it:
//! two arcs climb from below and the line breaks when they meet at the top.
use crate::{display::{line, width, Pose, Style}, draw::*, motion::*, *};
use pal_core::sandbox::{FishHud, FishStage};
use std::f32::consts::TAU;

#[derive(Default)]
pub(crate) struct State { on: bool, k: f32, t: f32, strain: f32, done: f32, pull: f32, pull_t: f32, last: FishHud }
const RAD: f32 = 62.0; const BRASS: [Col; 3] = [hex(0xFFE9B0), hex(0xE0A94A), hex(0x8A5A1E)]; const RIM: Col = hex(0x18233F);
const CALM: Col = hex(0xF7F0E1); const WARM: Col = hex(0xFFB547); const HOT: Col = hex(0xFF5236);
/// Cream while the line is easy, amber from half load, coral near the end.
fn load(s: f32) -> Col { if s < 0.55 { mix(CALM, WARM, (s / 0.55).powi(2)) } else { mix(WARM, HOT, ((s - 0.55) / 0.27).min(1.0)) } }

/// What a catch does, in the player's words. By name: the kinds are appended by World systems and named by the app. Unknown: only the name shows.
fn does(name: &str) -> &'static str { match name { "Wireling" => "20% faster for 10 s", "Squall Char" => "Half Squall damage for 20 s", "Glass Perch" => "Shows closed salvage lockers nearby for 12 s", _ => "" } }

/// A word that has to be obeyed at once, in the moment face, letter after letter within a tenth of a second. `c` = middle of the capitals.
pub(crate) fn shout(p: &mut Painter, s: Style, c: Vec2, word: &str, t: f32, still: bool) {
    let s = Style { line: 0.075, shadow: 0.85, ..s.wear(0.12) }; let w = width(p, s, word);
    line(p, s, c.x - w * 0.5, c.y + s.cap * 0.5, word, |i| { let k = t - 0.012 * i as f32; if still { Pose::REST } else { Pose { off: vec2(0.35 * (1.0 - ease(k / 0.09)), 0.0), scale: Vec2::splat(1.0 + 0.30 * (1.0 - ease(k / 0.10))), a: ease(k / 0.04), ..Pose::REST } } });
}
/// The body all our rings share: a soft edge towards the world, an ink rim lit from above, two fine lines. `w` = width of the rim.
pub(crate) fn rim(p: &mut Painter, o: Vec2, rad: f32, w: f32) {
    let half = w * 0.5; let lit = |t: f32| 0.5 + 0.5 * (t * TAU).cos();
    p.disc(o + vec2(0.0, 1.5), rad + half + 4.0, w + 8.0, 9.0, fade(pal::DEEP, 0.50)); p.arc(o, rad, w, 0.0, TAU, 64, |t| fade(mix(RIM, hex(0x3A4C78), 0.55 * lit(t)), 0.90));
    p.arc(o, rad + half, 1.3, 0.0, TAU, 64, |t| fade(CALM, 0.30 + 0.55 * lit(t))); p.arc(o, rad - half, 1.0, 0.0, TAU, 64, |t| fade(CALM, 0.50 - 0.34 * lit(t)));
}
/// A clock in the body of the reel: the band runs empty towards the top, a tick for every second and a short one between, a brass pointer at its end. `share` = what is left of `secs`.
pub(crate) fn clock(p: &mut Painter, o: Vec2, rad: f32, share: f32, secs: f32, col: impl Fn(f32) -> Col) {
    rim(p, o, rad, 13.0); let dir = |a: f32| vec2(a.sin(), -a.cos()); let n = 40; for i in 0..n { let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); if a >= share { break } let b = (b + 0.003).min(share); p.arc(o, rad, 8.4, TAU * a, TAU * b, 2, |t| col(a + (b - a) * t)) }
    let n = (secs.clamp(1.0, 12.0) * 2.0).round() as i32; for i in 0..n { let v = i as f32 / n as f32; let d = dir(TAU * v); let long = i % 2 == 0; p.line(o + d * (rad + 5.4), o + d * (rad + if long { -1.0 } else { 2.4 }), if long { 1.6 } else { 1.1 }, if v < share { fade(pal::DEEP, 0.60) } else { fade(CALM, if long { 0.80 } else { 0.50 }) }) }
    pointer(p, o, rad, TAU * share);
}
/// Brass pointer that rides on a rim at angle `a`.
fn pointer(p: &mut Painter, o: Vec2, rad: f32, a: f32) {
    let (d, n) = (vec2(a.sin(), -a.cos()), vec2(a.cos(), a.sin())); let q = |r: f32, s: f32| o + d * r + n * s; let body = |g: f32| [q(rad + 12.0 + g, -4.2 - g), q(rad + 12.0 + g, 4.2 + g), q(rad + 2.0, 4.2 + g), q(rad - 9.0 - 1.6 * g, 0.0), q(rad + 2.0, -4.2 - g)];
    p.poly(&body(1.6), fade(pal::DEEP, 0.92)); p.poly_c(&body(0.0), |i| if i == 0 || i == 4 { BRASS[0] } else { BRASS[1] }); p.line(q(rad + 10.5, 0.0), q(rad - 5.0, 0.0), 1.1, fade(BRASS[2], 0.9));
}
/// The reel, seen from the side: load climbs both sides of the rim, wider and redder towards the top, where the line parts. Two brass pointers ride on it.
fn reel(p: &mut Painter, o: Vec2, strain: f32, hot: f32, beat: f32) {
    const H: f32 = TAU * 0.5; const GAP: f32 = 0.13; const N: usize = 26; rim(p, o, RAD, 13.0); let dir = |a: f32| vec2(a.sin(), -a.cos());
    for sg in [1.0f32, -1.0] { let at = |v: f32| sg * (H - GAP - (H - 2.0 * GAP) * v);
        p.arc(o, RAD, 10.6, at(0.80), at(1.0), 8, |_| fade(hex(0xA8281C), 0.62)); // where it gets dangerous
        for i in 0..N { let (a, b) = (i as f32 / N as f32, (i + 1) as f32 / N as f32); if a >= strain { break } let b1 = (b + 0.004).min(strain); let m = a.min(strain); let c = |v: f32| mix(load(v.max(strain * 0.55)), pal::WHITE, 0.40 * beat * hot); p.arc(o, RAD, 4.0 + 7.0 * m * m, at(a), at(b1), 2, |t| c(a + (b1 - a) * t)) }
        for i in 0..=20 { let v = i as f32 / 20.0; let d = dir(at(v)); let long = i % 5 == 0; p.line(o + d * (RAD + 5.4), o + d * (RAD + if long { -0.5 } else { 2.4 }), if long { 1.5 } else { 1.1 }, if v < strain { fade(pal::DEEP, 0.55) } else { fade(CALM, if long { 0.80 } else { 0.50 }) }) }
    }
    // the point where the line parts, and the seat the reel stands on
    let tip = o - vec2(0.0, RAD - 3.0); p.poly(&[tip + vec2(-7.0, -13.0), tip + vec2(7.0, -13.0), tip + vec2(0.0, 1.0)], fade(pal::DEEP, 0.85)); p.poly(&[tip + vec2(-4.6, -11.6), tip + vec2(4.6, -11.6), tip + vec2(0.0, -2.2)], mix(CALM, HOT, 0.35 + 0.65 * hot));
    let seat = r(o.x - 9.0, o.y + RAD - 7.5, 18.0, 15.0); p.shape(seat.grow(1.4), Bx { cut: 5.0, top: fade(pal::DEEP, 0.92), bot: fade(pal::DEEP, 0.92), ..Bx::S }); p.shape(seat, Bx { cut: 4.4, top: BRASS[1], bot: BRASS[2], ..Bx::S }); p.rect(r(seat.x, seat.y, seat.w - 4.4, 1.3), 0.0, BRASS[0]); p.disc(seat.c(), 2.6, 0.0, 0.0, fade(pal::DEEP, 0.75));
    for sg in [1.0f32, -1.0] { pointer(p, o, RAD, sg * (H - GAP - (H - 2.0 * GAP) * strain)) }
}

impl Ui {
    /// Effects that run: the fish itself with the time it has left, beside the health number. `x` = left edge, `by` = foot of the health bar.
    pub(crate) fn effects(&mut self, cx: &mut Cx, x: f32, by: f32) {
        let h = cx.h; let mut x = x; let e = 40.0;
        for (i, (kind, secs, left)) in h.sandbox.effects.iter().enumerate().filter_map(|(i, f)| f.map(|f| (i, f))).filter(|(_, f)| f.1.is_finite() && f.2.is_finite() && f.1 > 0.0) {
            let left = left.clamp(0.0, 1.0); let end = if secs < 3.0 && !self.still { 0.55 + 0.45 * (h.time * TAU * 1.6 + i as f32).cos().abs() } else { 1.0 }; let q = r(x, by - e - 5.0, e, e); let c = hex(0x33456C); let p = &mut cx.p;
            p.shadow_cut(q, 7.0, 0.34, 8.0, Cut::Tr); p.shape(q, Bx { cut: 8.0, top: mix(c, pal::WHITE, 0.10), bot: c, ..Bx::S }); p.item_in(kind, q.c(), e, 1.0, fade(pal::WHITE, end));
            p.rect(r(q.x, by - 4.0, e, 4.0), 0.0, fade(pal::DEEP, 0.80)); p.rect(r(q.x, by - 4.0, e * left, 4.0), 0.0, mix(pal::CORAL, hex(0x58D6E8), (secs / 3.0).min(1.0)));
            p.textc(T::label(12.0).mid().world(), q.cx(), q.y - 8.0, &format!("{}", secs.ceil() as i32)); x += e + 9.0;
        }
    }

    pub(crate) fn tackle(&mut self, cx: &mut Cx) {
        let h = cx.h; let dt = cx.dt; let still = self.still; let s = &mut self.tk; let now = h.sandbox.fish.filter(|f| f.power.is_finite() && f.strain.is_finite() && f.done.is_finite());
        if let Some(f) = now { if !s.on || f.stage != s.last.stage { s.t = 0.0; if f.stage == FishStage::Reel { s.strain = f.strain; s.done = f.done; s.pull = 0.0 } } else { s.t += dt } s.last = f } s.on = now.is_some();
        let live = s.on && (matches!(s.last.stage, FishStage::Charge | FishStage::Wait | FishStage::Bite | FishStage::Reel) || s.last.stage == FishStage::Show && s.last.caught.is_some()); step(&mut s.k, live, 0.10, dt); let k = ease(s.k); if k < 0.01 { return }
        let f = s.last; let mv = if still { 9.0 } else { dt }; glide(&mut s.strain, f.strain.clamp(0.0, 1.0), 0.06, mv); glide(&mut s.done, f.done.clamp(0.0, 1.0), 0.10, mv); if !(s.strain - f.strain).abs().is_finite() { s.strain = 0.0 } step(&mut s.pull, f.pull && f.stage == FishStage::Reel, 0.07, mv); s.pull_t = if s.pull > 0.5 { s.pull_t + dt } else { 0.0 };
        let (t, strain, done, pull) = (s.t, s.strain, s.done, ease(s.pull)); let c = vec2(cx.w, cx.hh) * 0.5; let sv = cx.p.alpha; cx.p.alpha = sv * k; let fire = self.keys.fire.clone(); let p = &mut cx.p;
        let below = c.y + RAD + 40.0;
        match f.stage {
            // the arc in the world shows where it lands; this is only the feel of winding up
            FishStage::Charge => { let q = r(c.x - 64.0, below - 14.0, 128.0, 5.0); let v = f.power.clamp(0.0, 1.0); p.shadow_cut(q, 6.0, 0.30, 0.0, Cut::Tr); p.rect(q, 0.0, fade(pal::DEEP, 0.72)); let c1 = mix(CALM, WARM, v * v); p.rect(r(q.x, q.y, q.w * v, q.h), 0.0, c1); p.rect(r(q.x + q.w * v - 1.3, q.y - 2.0, 2.6, q.h + 4.0), 0.0, pal::WHITE); }
            FishStage::Wait => { p.textc(T::label(15.0).mid().world().a(ease((t - 0.5) / 0.3)), c.x, below, "Wait for the float to go under"); }
            // 0.9 s to answer: the key itself, a rim that closes in, nothing else on the screen moves
            FishStage::Bite => {
                let left = (1.0 - t / 0.9).clamp(0.0, 1.0); let pop = if still { 1.0 } else { 0.6 + 0.4 * ease(t / 0.09) + 0.12 * settle(t / 0.24) }; let y = c.y + 86.0;
                let o = vec2(c.x, y); p.disc(o, 34.0, 0.0, 26.0, fade(pal::DEEP, 0.46)); clock(p, o, 36.0 * pop, left, 2.0, |_| mix(HOT, WARM, left)); if !still && t < 0.30 { let w = t / 0.30; p.disc(o, 38.0 + 40.0 * ease(w), 3.0, 1.5, fade(WARM, 0.9 * (1.0 - w))) }
                p.key(o, 32.0 * pop, &fire, 1.0); shout(p, Style::gold(23.0), o + vec2(0.0, 66.0), "BITE!", t, still);
            }
            FishStage::Reel => {
                let beat = if still { 0.5 } else { 0.5 + 0.5 * (h.time * TAU * 3.2).sin() }; let hot = ((strain - 0.62) / 0.3).clamp(0.0, 1.0).max(pull * 0.7); let shake = if still { Vec2::ZERO } else { vec2((h.time * 71.0).sin(), (h.time * 57.0).cos()) * 2.6 * ((strain - 0.74) / 0.26).clamp(0.0, 1.0) }; reel(p, c + shake, strain, hot, beat);
                // the haul: one bar, finished like the health bar. It steps back while the line is what matters
                let a = p.alpha; p.alpha = a * (1.0 - 0.5 * ((strain - 0.55) / 0.2).clamp(0.0, 1.0).max(pull)); let q = r(c.x - 92.0, below, 184.0, 13.0); rack::gauge(p, q, done, done, [hex(0xBDF3FA), hex(0x58D6E8), hex(0x2B8FA6)], 0.0); p.alpha = a;
                // one instruction at a time
                let y = q.b() + 22.0; if pull > 0.5 { shout(p, Style::coral(21.0), vec2(c.x, y + 5.0), "LET GO!", self.tk.pull_t, still); } else { let tt = T::label(15.0).world(); let kw = key_w(p, 21.0, &fire); let all = p.tw(tt, "Hold") + 8.0 + kw + 8.0 + p.tw(tt, "to reel in"); let mut x = c.x - all * 0.5; x += p.textc(tt, x, y, "Hold") + 8.0; p.key(vec2(x + kw * 0.5, y), 21.0, &fire, 0.0); p.textc(tt, x + kw + 8.0, y, "to reel in"); }
            }
            // held up for a second: what it is and what it is good for
            FishStage::Show => if let Some(i) = f.caught {
                let n = Self::name(h, i); let sub = does(&n); let y = c.y + 96.0;
                shout(p, Style::gold(27.0), vec2(c.x, y), &n.to_uppercase(), t, still); if !sub.is_empty() { p.textc(T::label(16.0).mid().world().col(hex(0xB4F2FC)).a(ease((t - 0.06) / 0.12)), c.x, y + 30.0, sub); }
            },
            _ => {}
        }
        cx.p.alpha = sv;
    }
}
