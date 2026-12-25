//! Sitting in a vehicle: speed, condition, fuel, seats, and the countdown before it blows up. Data: `pal_core::vehicle::VehicleHud`. Owner: UI.
//! It stands where the materials and build pieces stand on foot, since nobody builds from a seat.
use crate::{display::Style, draw::*, icons::Icon, motion::*, rack::gauge, tackle::{clock, shout}, *};
use pal_core::vehicle::{PilotHud, SeatRole, VehicleHud, VehicleKind};
use std::f32::consts::{PI, TAU};

#[derive(Default)]
pub(crate) struct State { last: Option<VehicleHud>, on: bool, pub k: f32, /// 1 while the player has the wheel: hands full, slots dimmed
    pub drive: f32, body: Bar, speed: f32, /// seconds since getting in, and since the fuse was lit
    since: f32, lit: f32, fuse_k: f32, fuse_max: f32 }
const GOOD: [Col; 3] = [hex(0xF7F0E1), hex(0xCFC6B2), hex(0x8E8673)]; const FUEL: [Col; 3] = [hex(0xFFDDA0), hex(0xFFB547), hex(0xB87420)]; const BAD: [Col; 3] = [hex(0xFFA88E), hex(0xFF6B4A), hex(0xC63F28)];

/// The vehicle from above, nose up, with its seats: yours is orange, taken ones are light, free ones are open. Each has its number. `foot` = middle of the lower edge.
fn plan(p: &mut Painter, foot: Vec2, v: &VehicleHud) {
    let ink = fade(hex(0x18233F), 0.88); let edge = fade(pal::TEXT, 0.85); let thin = fade(edge, 0.34); let glass = fade(hex(0x9FD8EA), 0.80); let (w, h) = match v.kind { VehicleKind::Truck => (42.0, 86.0), VehicleKind::Buggy => (40.0, 60.0), VehicleKind::Skiff => (40.0, 88.0), VehicleKind::Plane => (84.0, 74.0) };
    let q = r(foot.x - w * 0.5, foot.y - h, w, h); let (x, y, e, b, c) = (q.x, q.y, q.r(), q.b(), foot.x); p.shadow_cut(q.grow(-3.0), 12.0, 0.46, 6.0, Cut::Tr);
    let tyre = |p: &mut Painter, out: f32, tw: f32, th: f32, ys: [f32; 2]| for wy in ys { for sx in [x - out, e + out - tw] { p.rect(r(sx - 1.0, wy - 1.0, tw + 2.0, th + 2.0), 2.0, fade(edge, 0.45)); p.rect(r(sx, wy, tw, th), 1.5, hex(0x0D1322)) } };
    // where each seat stands: middle, in the order of the seat list
    let at: [Vec2; 4] = match v.kind {
        VehicleKind::Truck => { tyre(p, 3.5, 5.0, 14.0, [y + 12.0, b - 25.0]); let hull = [vec2(x + 7.0, y), vec2(e - 7.0, y), vec2(e, y + 9.0), vec2(e, b - 4.0), vec2(e - 4.0, b), vec2(x + 4.0, b), vec2(x, b - 4.0), vec2(x, y + 9.0)]; p.poly(&hull, ink); p.strip(&hull, 1.5, true, |_| edge);
            p.poly(&[vec2(x + 5.0, y + 17.0), vec2(e - 5.0, y + 17.0), vec2(e - 8.0, y + 24.0), vec2(x + 8.0, y + 24.0)], glass); for hx in [x + 13.0, e - 13.0] { p.line(vec2(hx, y + 5.0), vec2(hx, y + 12.0), 1.0, thin) }
            p.line(vec2(x + 3.0, y + 49.5), vec2(e - 3.0, y + 49.5), 1.4, fade(edge, 0.60)); for i in 0..5 { let sy = y + 54.5 + i as f32 * 6.4; p.line(vec2(x + 4.0, sy), vec2(e - 4.0, sy), 1.0, fade(edge, 0.20)) } [vec2(c - 9.5, y + 37.5), vec2(c + 9.5, y + 37.5), vec2(c - 9.5, y + 63.0), vec2(c + 9.5, y + 63.0)] }
        // open wheels on arms, a short nose, a cage round two seats
        VehicleKind::Buggy => { for wy in [y + 14.0, b - 12.0] { p.line(vec2(x, wy), vec2(e, wy), 3.0, fade(edge, 0.55)) } tyre(p, 4.0, 8.0, 15.0, [y + 6.0, b - 21.0]); let hull = [vec2(c - 7.0, y), vec2(c + 7.0, y), vec2(c + 12.0, y + 17.0), vec2(e - 1.5, y + 24.0), vec2(e - 1.5, y + 45.0), vec2(c + 11.0, b), vec2(c - 11.0, b), vec2(x + 1.5, y + 45.0), vec2(x + 1.5, y + 24.0), vec2(c - 12.0, y + 17.0)]; p.poly(&hull[..], ink); p.strip(&hull, 1.5, true, |_| edge);
            p.line(vec2(c, y + 4.0), vec2(c, y + 15.0), 1.0, thin); p.line(vec2(c - 13.0, y + 20.5), vec2(c + 13.0, y + 20.5), 2.6, glass); p.line(vec2(c - 8.0, b - 6.0), vec2(c + 8.0, b - 6.0), 2.4, thin); [vec2(c - 8.7, y + 34.5), vec2(c + 8.7, y + 34.5), foot, foot] }
        // wings with cut corners, a slim body, twin fins; the guns are the two short bars ahead of the wing
        VehicleKind::Plane => { for gx in [c - 13.0, c + 11.0] { p.rect(r(gx, y + 9.0, 2.0, 8.0), 0.8, edge) } p.rect(r(c - 14.0, b - 8.0, 28.0, 4.5), 1.0, fade(edge, 0.55)); for fx in [c - 15.0, c + 13.0] { p.rect(r(fx, b - 11.0, 2.0, 10.0), 0.8, edge) }
            let hull = [vec2(c - 4.0, y + 3.0), vec2(c + 4.0, y + 3.0), vec2(c + 7.0, y + 14.0), vec2(c + 9.0, y + 34.0), vec2(c + 9.0, y + 52.0), vec2(c + 2.0, b - 2.0), vec2(c - 2.0, b - 2.0), vec2(c - 9.0, y + 52.0), vec2(c - 9.0, y + 34.0), vec2(c - 7.0, y + 14.0)]; p.poly(&hull, ink); p.strip(&hull, 1.5, true, |_| edge); p.line(vec2(c - 9.0, y + 1.5), vec2(c + 9.0, y + 1.5), 1.6, thin);
            let wing = [vec2(x, y + 15.0), vec2(e, y + 15.0), vec2(e, y + 24.0), vec2(e - 5.0, y + 29.0), vec2(x + 5.0, y + 29.0), vec2(x, y + 24.0)]; p.poly(&wing, ink); p.strip(&wing, 1.5, true, |_| edge); [vec2(c, y + 37.0), vec2(c, y + 54.5), foot, foot] }
        // a bow, thwarts, the motor at the stern; whoever steers sits beside it
        VehicleKind::Skiff => { let bow: Vec<Vec2> = (0..=6).map(|i| { let t = i as f32 / 6.0; vec2(c - 20.0 * (t * PI * 0.5).sin(), y + 34.0 * (1.0 - (t * PI * 0.5).cos())) }).collect(); let mut hull: Vec<Vec2> = bow.iter().rev().copied().collect(); hull.extend(bow.iter().skip(1).map(|q| vec2(2.0 * c - q.x, q.y))); hull.extend([vec2(e - 3.0, b - 7.0), vec2(x + 3.0, b - 7.0)]); p.rect(r(c - 5.0, b - 8.0, 10.0, 9.0), 2.0, edge); p.rect(r(c - 3.4, b - 6.4, 6.8, 6.0), 1.4, hex(0x0D1322));
            p.poly(&hull, ink); p.strip(&hull, 1.8, true, |_| edge); for ty in [y + 29.0, y + 50.0] { p.line(vec2(x + 3.0, ty), vec2(e - 3.0, ty), 3.4, fade(edge, 0.26)) } p.line(vec2(c, y + 5.0), vec2(c, y + 16.0), 1.0, thin); [vec2(c - 9.2, y + 69.0), vec2(c + 9.2, y + 50.0), vec2(c, y + 29.0), vec2(c - 9.2, y + 50.0)] } };
    let n = (v.seat_count as usize).min(match v.kind { VehicleKind::Truck => 4, VehicleKind::Buggy => 2, VehicleKind::Skiff => 4, VehicleKind::Plane => 2 }); for (i, (s, m)) in v.seats.iter().zip(at).take(n).enumerate() { let c = r(m.x - 8.0, m.y - 8.0, 16.0, 16.0); let full = s.me || s.taken; let col = if s.me { pal::AMBER } else { pal::TEXT };
        p.shape(c.grow(1.2), Bx { cut: 4.6, top: hex(0x111A30), bot: hex(0x111A30), ..Bx::S }); if full { p.shape(c, Bx { cut: 4.0, top: mix(col, pal::WHITE, 0.18), bot: col, ..Bx::S }) } else { p.shape(c, Bx { cut: 4.0, border: 1.2, top: fade(edge, 0.60), bot: fade(edge, 0.60), ..Bx::S }) }
        p.textc(T::label(12.0).mid().col(if full { pal::DEEP } else { fade(pal::TEXT, 0.85) }), c.cx(), c.cy(), &(i + 1).to_string()); }
}

impl State {
    /// The vehicle he sits in, or has just left while its display fades, is a plane.
    pub fn in_plane(&self) -> bool {
        self.last.is_some_and(|vehicle| vehicle.kind == VehicleKind::Plane)
    }
}

impl Ui {
    /// Once a frame, before the bottom row is drawn.
    pub(crate) fn wheel_tick(&mut self, cx: &Cx) {
        let still = self.still; let (dt, s) = (cx.dt, &mut self.wh); let ok = |v: f32| if v.is_finite() { v } else { 0.0 };
        let now = cx.h.vehicle.map(|v| VehicleHud { speed: ok(v.speed).max(0.0), fuel: ok(v.fuel).clamp(0.0, 1.0), health: ok(v.health).clamp(0.0, 1.0), fuse: v.fuse.filter(|f| f.is_finite()).map(|f| f.max(0.0)), ..v });
        if let Some(v) = now { if !s.on { s.body.snap(v.health * 100.0); s.speed = v.speed; s.fuse_max = 0.0; s.since = 0.0 } s.since += dt; s.lit = if v.fuse.is_some() { s.lit + dt } else { 0.0 }; s.body.update(v.health * 100.0, dt); if still { s.body.rest() } glide(&mut s.speed, v.speed, 0.12, if still { 9.0 } else { dt }); if let Some(f) = v.fuse { s.fuse_max = s.fuse_max.max(f) } else if s.fuse_k <= 0.0 { s.fuse_max = 0.0 } s.last = Some(v) }
        s.on = now.is_some(); step(&mut s.k, s.on, 0.14, dt); let me = now.is_some_and(|v| v.seats.iter().any(|q| q.me && q.role == SeatRole::Driver)); step(&mut s.drive, me, 0.14, dt); step(&mut s.fuse_k, now.is_some_and(|v| v.fuse.is_some()), 0.10, dt);
    }

    /// `rr` right edge, `bot` foot of the block.
    pub(crate) fn wheel(&mut self, cx: &mut Cx, rr: f32, bot: f32) {
        let k = ease(self.wh.k); if k < 0.01 { return } let Some(v) = self.wh.last else { return }; let still = self.still; let fire = self.keys.fire.clone(); let s = &self.wh; let sv = cx.p.alpha; cx.p.alpha = sv * k; let p = &mut cx.p;
        let bot = bot - 4.0 + if still { 0.0 } else { 12.0 * (1.0 - k) }; let x = rr - 236.0; let pulse = if still { 0.6 } else { 0.5 + 0.5 * (cx.h.time * TAU / 1.15).sin() }; let bx = x + 27.0; let bw = if v.kind == VehicleKind::Plane { 128.0 } else { 146.0 }; let out = self.keys.use_.clone();
        // a fall of ink out of the right edge: as soft as it is high, so that on snow it is shade and not a cloud, and it ends above the slots
        p.shape(r(x - 70.0, bot - 156.0, 460.0, 176.0), Bx { rad: 88.0, soft: 170.0, top: fade(pal::DEEP, 0.24), bot: fade(pal::DEEP, 0.24), ..Bx::S });
        // speed, and right under it the two things that end the drive: pictures, because words cost time at the wheel
        match cx.h.pilot {
            Some(f) => pilot_bars(p, bot, bx, bw, &f, pulse),
            None => { let y = bot - 63.0; let nw = p.textc(T::disp(46.0).world(), x, y, &format!("{}", s.speed.round() as i32)); p.textc(T::label(16.0).world(), x + nw + 8.0, y + 9.0, "km/h"); }
        }
        let low = v.fuel < 0.15; let bad = v.stage >= 2; let red = |on: bool| if on { mix(hex(0xFF8F74), pal::CHALK, 0.5 * pulse) } else { pal::TEXT };
        let plane = v.kind == VehicleKind::Plane; if plane { bar_word(p, bx, bot - 28.0, "Hull", red(bad)) } else { p.icon_w(Icon::Wrench, vec2(x + 9.0, bot - 28.0), 18.0, red(bad)) } gauge(p, r(bx, bot - 34.5, bw, 13.0), s.body.v / 100.0, s.body.trail / 100.0, if bad { BAD } else { GOOD }, if bad { pulse } else { 0.0 });
        if plane { bar_word(p, bx, bot - 7.0, "Fuel", red(low)) } else { p.icon_w(Icon::Can, vec2(x + 9.0, bot - 7.0), 18.0, red(low)) } gauge(p, r(bx, bot - 12.0, bw, 10.0), v.fuel, v.fuel, if low { BAD } else { FUEL }, if low { pulse } else { 0.0 });
        plan(p, vec2(rr - 24.0, bot - 2.0), &v);
        if matches!(v.kind, VehicleKind::Truck | VehicleKind::Buggy) && v.fuse.is_none() && v.stage < 3 {
            let driver = v.seats[0].me;
            let title = match v.disc { 1 => "01  Shoals Radio", 2 => "02  Night Survey", 3 => "03  Salvage FM", _ => "Off" };
            let y = bot - 139.0;
            let accent = if v.boosting { hex(0xFFB145) } else { hex(0x82EDF8) };
            p.rect(r(x - 6.0, y - 14.0, 240.0, 28.0), 6.0, fade(hex(0x10213C), 0.90));
            let label = if driver { format!("[{}] CD {}", self.keys.reload, title) } else { format!("CD {}", title) };
            p.textc(T::label(15.0).col(accent), x + 2.0, y, &label);
            if driver {
                let boost = if v.boosting { "BOOST".to_string() } else { format!("[{}] Boost", self.keys.sprint) };
                p.textc(T::label(14.0).col(accent), x + 150.0, y, &boost);
            }
        }
        // one line above: what is wrong, else for the first seconds the two keys
        let y = bot - 100.0; let warn = if v.fuse.is_some() { "" } else if v.stage >= 4 { "Wrecked" } else if v.stage >= 3 { "On fire" } else if v.fuel <= 0.001 { "No fuel" } else if low { "Low fuel" } else { "" };
        if !warn.is_empty() { let t = T::label(17.0); let q = r(x - 2.0, y - 12.5, p.tw(t, warn) + 21.0, 25.0); p.shadow_cut(q, 7.0, 0.36, 7.0, Cut::Tr); p.shape(q, Bx { cut: 7.0, top: fade(hex(0x2A2438), 0.94), bot: fade(hex(0x1C1A2C), 0.94), ..Bx::S }); p.rect(r(q.x, q.y, 3.0, q.h), 0.0, pal::CORAL); p.textc(t.col(red(true)), q.x + 11.0, y, warn); } else if v.fuse.is_none() { let a = if still { (s.since < 6.0) as u8 as f32 } else { ease(s.since / 0.2).min(ease((6.0 - s.since) / 0.3)) }; if a > 0.01 { p.alpha = sv * k * a; let t = T::label(15.0).world(); let mut x = x; if v.seats.iter().any(|q| q.me && q.role == SeatRole::Driver) { let kw = key_w(p, 20.0, &fire); p.key(vec2(x + kw * 0.5, y), 20.0, &fire, 0.0); x += kw + 8.0; x += p.textc(t, x, y, if v.kind == VehicleKind::Plane { "Guns" } else { "Horn" }) + 16.0 } let kw = key_w(p, 20.0, &out); p.key(vec2(x + kw * 0.5, y), 20.0, &out, 0.0); p.textc(t, x + kw + 8.0, y, "Get out"); } }
        cx.p.alpha = sv;
    }

    /// The sight of a plane: it stands where both guns really hit, not in the middle of the picture. One bracket for each gun; they run down like a magazine while the guns get hot, and fill up again as they cool.
    pub(crate) fn gun_sight(&mut self, cx: &mut Cx) {
        let k = ease(self.wh.k); let (Some(f), true) = (cx.h.pilot, k > 0.01) else { return }; let Some(c) = sight_at(cx, &f) else { return };
        let heat = if f.heat.is_finite() { f.heat.clamp(0.0, 1.0) } else { 0.0 }; let spin = if f.spin.is_finite() { f.spin.clamp(0.0, 1.0) } else { 0.0 }; let beat = if self.still { 0.6 } else { 0.5 + 0.5 * (cx.h.time * TAU / 0.5).sin() }; let sv = cx.p.alpha; cx.p.alpha = sv * k; let p = &mut cx.p;
        let rad = 24.0 - 4.0 * ease(spin); let (a0, a1) = (-0.72f32, 0.72f32); let ready = 1.0 - heat; let hot = if f.hot { mix(pal::CORAL, pal::CHALK, 0.35 * beat) } else { mix(pal::TEXT, pal::CORAL, ((heat - 0.5) * 2.0).max(0.0)) };
        for (w, dim) in [(9.0, true), (4.2, false)] { for left in [false, true] { let at = |t: f32| if left { PI * 1.5 - t } else { PI * 0.5 + t }; p.arc(c, rad, w, at(a0), at(a1), 14, |_| if dim { fade(pal::DEEP, 0.85) } else { fade(pal::TEXT, 0.30) }); if !dim && ready > 0.02 { p.arc(c, rad, w + 0.6, at(a1), at(a1 - (a1 - a0) * ready), 12, |_| hot) } } }
        p.circle(c, 4.6, fade(pal::DEEP, 0.85)); p.circle(c, 2.4, if f.hot { hot } else { pal::TEXT }); if f.hot { let t = T::label(16.0).col(hot).world(); let w = p.tw(t, "Too hot"); p.textc(t, c.x - w * 0.5, c.y + 36.0, "Too hot"); }
        cx.p.alpha = sv;
    }

    /// What needs an answer now, near the middle: the countdown first, else how to get going again.
    pub(crate) fn wheel_alarm(&mut self, cx: &mut Cx) {
        let k = ease(self.wh.k); if k < 0.01 { return } let Some(v) = self.wh.last else { return }; let still = self.still; let c = vec2(cx.w * 0.5, cx.hh * 0.5); let sv = cx.p.alpha; let f = ease(self.wh.fuse_k); let over = cx.h.pilot.and_then(|f| sight_at(cx, &f)).map_or(c.y, |sight| sight.y.min(c.y)) - 84.0; /* a warning in flight stands above the sight: below it the pilot sits */ let over = over.max(60.0); let (jump, out) = (self.keys.jump.clone(), self.keys.use_.clone()); let p = &mut cx.p;
        if f > 0.01 {
            // one beat a second, on the second
            let left = v.fuse.unwrap_or(0.0); let share = (left / self.wh.fuse_max.max(0.1)).clamp(0.0, 1.0); let beat = if still { 0.5 } else { left.fract().powi(3) }; let o = vec2(c.x, c.y + 104.0); p.alpha = sv * k * f;
            p.disc(o, 34.0, 0.0, 24.0, fade(pal::DEEP, 0.52)); clock(p, o, 38.0, share, self.wh.fuse_max, |t| mix(mix(hex(0xF0402A), hex(0xFF9A5E), t), pal::CHALK, 0.45 * beat));
            p.textc(T::disp(38.0 * (1.0 + 0.10 * beat)).mid().world(), o.x, o.y, &format!("{}", left.ceil() as i32)); let st = Style::coral(22.0); let kw = key_w(p, 27.0, &out); let w = display::width(p, Style { line: 0.075, ..st }, "GET OUT!"); let x = o.x - (kw + 12.0 + w) * 0.5; let y = o.y + 70.0; p.key(vec2(x + kw * 0.5, y), 27.0, &out, 0.0); shout(p, st, vec2(x + kw + 12.0 + w * 0.5, y), "GET OUT!", self.wh.lit, still);
        } else if v.flipped { p.alpha = sv * k; notice(p, vec2(c.x, c.y + 104.0), Some(&jump), "Hold to right it", pal::TEXT) }
        else if v.flooded { p.alpha = sv * k; notice(p, vec2(c.x, c.y + 104.0), None, "The engine has drowned", hex(0xFFC9BA)) }
        else if let Some(w) = self.cockpit.warning() { p.alpha = sv * k; notice(p, vec2(c.x, over), None, w.text(), pal::AMBER) }
        cx.p.alpha = sv;
    }
}
/// Where both guns of the plane hit, in design units; None: outside the picture.
fn sight_at(cx: &Cx, f: &PilotHud) -> Option<Vec2> {
    let hit = cx.h.cam.project(f.aim, cx.h.size).filter(|_| f.aim.is_finite())?;
    let at = vec2(hit.x, hit.y) / cx.p.u;
    let inside = at.is_finite() && at.x > 20.0 && at.y > 20.0 && at.x < cx.w - 20.0 && at.y < cx.hh - 20.0;
    inside.then_some(at)
}
/// What a pilot has instead of a magazine: how long the guns and the boost still last before they are too hot. Full is good, like the two bars below.
/// `foot` = lower edge of the block, `x` and `w` = the bars.
fn pilot_bars(p: &mut Painter, foot: f32, x: f32, w: f32, f: &PilotHud, pulse: f32) {
    let left = |heat: f32| if heat.is_finite() { 1.0 - heat.clamp(0.0, 1.0) } else { 1.0 };
    for (word, up, h, v, hot) in [("Guns", 70.0, 13.0, left(f.heat), f.hot), ("Boost", 49.0, 10.0, left(f.boost), f.boost_hot)] {
        let col = if hot { mix(hex(0xFF8F74), pal::CHALK, 0.5 * pulse) } else { pal::TEXT };
        bar_word(p, x, foot - up, word, col);
        gauge(p, r(x, foot - up - h * 0.5, w, h), v, v, if hot { BAD } else { GOOD }, if hot { pulse } else { 0.0 });
    }
}
/// What a bar of the plane is about, right in front of it: four small signs were too alike in flight. `x` = left end of the bar.
fn bar_word(p: &mut Painter, x: f32, middle: f32, word: &str, col: Col) {
    p.textc(T::label(17.0).right().col(col).world(), x - 8.0, middle, word);
}
/// One line on the panel of the door prompt, centred on `m`: below it may be a dark underside, grass or snow.
fn notice(p: &mut Painter, m: Vec2, key: Option<&str>, text: &str, col: Col) {
    let t = T::label(21.0).col(col); let kw = key.map_or(0.0, |k| key_w(p, 28.0, k) + 13.0); let w = 15.0 + kw + p.tw(t, text) + 20.0; let q = r(m.x - w * 0.5, m.y - 22.0, w, 44.0);
    p.panel(q, 14.0, Cut::Tr, 1.12); if let Some(k) = key { p.key(vec2(q.x + 15.0 + (kw - 13.0) * 0.5, q.cy()), 28.0, k, 0.0); } p.textc(t, q.x + 15.0 + kw, q.cy(), text);
}
