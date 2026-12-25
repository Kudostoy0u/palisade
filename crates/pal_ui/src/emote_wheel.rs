//! The gesture wheel: eight plates round the middle of the screen, on each the drawn body at the clearest moment of its gesture.
//!
//! It is open while the gesture key is held (`HudState::emote_wheel`, filled from `pal_input::Input::gesture_wheel`) and starts what it
//! points at when the key is let go. The same wheel in a match and on Home. The figures come from `emote_marks.rs`.
use crate::{draw::*, emote_marks, motion::*, Cx, Ui};
use pal_core::{glam::*, Emote, EmoteWheel, HudState, Screen};
use std::f32::consts::TAU;

/// From the middle of the wheel to the middle of a plate, in design units.
const RADIUS: f32 = 184.0;
/// Size of a plate, and its clipped corner.
const PLATE: Vec2 = Vec2::new(108.0, 100.0);
const CUT: f32 = 18.0;
/// Height of a standing figure on its plate.
const FIGURE: f32 = 79.0;
/// The chosen plate moves outwards by this much, grows by this much on every side, and has an edge this wide.
const OUT: f32 = 10.0;
const GROW: f32 = 7.0;
const EDGE: f32 = 3.5;
/// The ring the pointer runs on.
const RING: f32 = 106.0;

/// How much of the page is taken away behind the wheel on Home, and over how much width that fades out towards the figure.
const HOME_SHADE: f32 = 0.74;
const HOME_FADE: f32 = 150.0;
/// The full shade begins this far inside the wheel's left edge, so that it leaves the figure alone.
const HOME_INSIDE: f32 = 70.0;
/// Foot of Home's top bar: money, level and settings stay lit.
const BAR: f32 = 76.0;
/// Middle of the wheel above the middle of the screen: the lowest plate stays clear of the slots and the ammunition.
const RAISED: f32 = 62.0;
/// Middle of the wheel to the right of the middle of the screen, on Home and in a match: the figure that is going to perform stays in
/// sight. On Home it stands in the middle; in a match 120 further left.
const ASIDE: (f32, f32) = (350.0, 186.0);
/// What the wheel needs around its middle, upwards and sideways: a plate, moved out, and a little air.
const TALL: f32 = RADIUS + PLATE.y * 0.5 + OUT + GROW + EDGE + 6.0;
const WIDE: f32 = RADIUS + PLATE.x * 0.5 + OUT + GROW + EDGE + 6.0;
/// Size of the name in the middle, and the smallest it may shrink to so that it stays inside the ring.
const NAME: (f32, f32) = (34.0, 24.0);

/// Middle of the wheel on a screen of this size, in design units: nearer to the middle on a small one, where it would be cut off.
fn middle(size: Vec2, home: bool) -> Vec2 {
    let room = (size * 0.5 - vec2(WIDE, TALL)).max(Vec2::ZERO);
    let aside = if home { ASIDE.0 } else { ASIDE.1 };
    size * 0.5 + vec2(aside.min(room.x), -RAISED.min(room.y))
}

#[derive(Default)]
pub(crate) struct State {
    /// How open it is, 0..1.
    open: f32,
    last: Option<EmoteWheel>,
    /// How much each plate is chosen, 0..1.
    lit: [f32; 8],
}

/// Middle and radius of the wheel in pixels, for `pal_input::Input::gesture_home`.
pub fn emote_wheel_place(h: &HudState) -> (Vec2, f32) {
    let own = h.settings.ui_scale;
    let unit = Ui::unit(h.size, h.scale) * if own.is_finite() { own.clamp(0.8, 1.3) } else { 1.0 };
    (middle(h.size / unit, h.screen == Screen::Menu) * unit, RADIUS * unit)
}

/// The direction of a place: 0 up, then clockwise; y down.
fn towards(place: usize) -> Vec2 {
    let (s, c) = (place as f32 * TAU / 8.0).sin_cos();
    vec2(s, -c)
}

/// The clipped corner looks away from the middle.
fn corner(way: Vec2) -> Cut {
    match (way.x > -0.1, way.y < 0.1) {
        (true, true) => Cut::Tr,
        (true, false) => Cut::Br,
        (false, true) => Cut::Tl,
        (false, false) => Cut::Bl,
    }
}

/// The figure of a gesture, `middle` of its plate, `size` pixels for 1.8 m.
pub(crate) fn figure(p: &mut Painter, emote: Emote, middle: Vec2, size: f32, col: Col) {
    let Some(mark) = emote_marks::mark(emote) else { return };
    let (low, high) = mark.iter().fold((i16::MAX, i16::MIN), |(l, h), q| (l.min(q[0]), h.max(q[0])));
    let top = mark.iter().map(|q| q[1]).max().unwrap_or(180) as f32 + 10.0;
    // arms over the head make the figure smaller, so that it stays inside its plate
    let scale = size / (top * 0.94).max(180.0);
    let centre = vec2((low + high) as f32 * 0.5, top * 0.5);
    let at = |n: usize| {
        let q = vec2(mark[n][0] as f32, mark[n][1] as f32) - centre;
        middle + vec2(q.x, -q.y) * scale
    };
    let limb = |p: &mut Painter, from: usize, joints: usize, thick: [f32; 3], col: Col| {
        for n in 0..joints - 1 {
            let (a, b, w) = (at(from + n), at(from + n + 1), thick[n.min(2)] * scale);
            p.line(a, b, w, col);
            p.circle(b, w * 0.5, col);
        }
        p.circle(at(from), thick[0] * scale * 0.5, col);
    };
    // what is further away is a shade darker, so that crossed limbs stay readable
    let far = mix(col, pal::NAVY, 0.38);
    limb(p, 6, 4, [11.0, 9.5, 9.0], far);
    limb(p, 14, 4, [15.0, 12.0, 10.0], far);
    if emote == Emote::LevelBest {
        // the one figure that nobody understands without its tool: the level in both fists
        let (a, b) = (at(5), at(9));
        p.line(a.lerp(b, -0.75), a.lerp(b, 1.75), 9.0 * scale, mix(pal::AMBER, col, 0.15));
    }
    let (l, r, hl, hr) = (at(2), at(6), at(10), at(14));
    p.poly(&[l, r, hr, hl], col);
    for (a, b, w) in [(l, r, 13.0), (hl, hr, 17.0), (l, hl, 13.0), (r, hr, 13.0), (at(1), (l + r) * 0.5, 10.0)] {
        p.line(a, b, w * scale, col);
        p.circle(a, w * scale * 0.5, col);
        p.circle(b, w * scale * 0.5, col);
    }
    limb(p, 10, 4, [15.0, 12.0, 10.0], col);
    limb(p, 2, 4, [11.0, 9.5, 9.0], col);
    p.circle(at(0), 11.5 * scale, col);
}

impl Ui {
    /// Last of all, over everything else.
    pub(crate) fn emote_wheel(&mut self, cx: &mut Cx) {
        let still = self.still;
        let state = &mut self.ew;
        let open = cx.h.emote_wheel.is_some();
        step(&mut state.open, open, BASE, cx.dt);
        if open {
            state.last = cx.h.emote_wheel;
        }
        let k = ease(state.open);
        let Some(wheel) = state.last.filter(|_| k > 0.01) else { return };
        let picked = wheel.pick.filter(|n| wheel.slots.get(*n).is_some_and(Option::is_some));
        for (n, lit) in state.lit.iter_mut().enumerate() {
            step(lit, picked == Some(n), FAST, cx.dt);
        }
        let home = cx.h.screen == Screen::Menu;
        let middle = middle(vec2(cx.w, cx.hh), home);
        // on Home the figure stands on his disc: what needs more than that is shown, but not lit
        let lacks = |emote: Option<Emote>| emote.filter(|_| home).and_then(Emote::lacks_on_home);
        let p = &mut cx.p;
        let before = p.alpha;
        p.alpha = before * k;
        // on Home a whole page of words lies under it; in a match nothing may be hidden
        if home {
            let (from, dark) = (middle.x - WIDE + HOME_INSIDE, fade(pal::DEEP, HOME_SHADE));
            p.hgrad(r(from - HOME_FADE, BAR, HOME_FADE, cx.hh - BAR), fade(pal::DEEP, 0.0), dark);
            p.rect(r(from, BAR, cx.w - from, cx.hh - BAR), 0.0, dark);
        }
        // shade, not a cloud: soft to the edge
        p.disc(middle, RADIUS * 0.95, 0.0, RADIUS * 1.2, fade(pal::DEEP, 0.72));
        let spread = if still { 1.0 } else { 0.86 + 0.14 * k };
        for n in 0..8 {
            plate(p, middle, n, wheel.slots[n], ease(state.lit[n]), spread, lacks(wheel.slots[n]).is_some());
        }
        dial(p, middle, &wheel);
        let chosen = picked.and_then(|n| wheel.slots[n]);
        name(p, middle, chosen, lacks(chosen), wheel.hint);
        p.alpha = before;
    }
}

/// One place of the wheel; `dim`: not possible here.
fn plate(p: &mut Painter, middle: Vec2, place: usize, emote: Option<Emote>, lit: f32, spread: f32, dim: bool) {
    let lit = if dim { 0.0 } else { lit };
    let way = towards(place);
    let c = middle + way * (RADIUS * spread + OUT * lit);
    let q = r(c.x - PLATE.x * 0.5, c.y - PLATE.y * 0.5, PLATE.x, PLATE.y);
    let cut = corner(way);
    let Some(emote) = emote else {
        let k = fade(pal::INK, 0.42);
        p.shape(q.grow(-8.0), Bx { cut: CUT, corner: cut, top: k, bot: k, ..Bx::S });
        p.rect(r(c.x - 8.0, c.y - 1.5, 16.0, 3.0), 0.0, fade(pal::TEXT, 0.28));
        return;
    };
    let q = q.grow(GROW * lit);
    p.shadow_cut(q, 12.0 + 6.0 * lit, 0.26, CUT, cut);
    // a thin line one step lighter than the plate, a broad one in coral when it is chosen
    let (edge, wide) = (mix(hex(0x3B4F7E), pal::CORAL, lit), 1.25 + (EDGE - 1.25) * lit);
    p.shape(q.grow(wide), Bx { cut: CUT + wide * 0.6, corner: cut, top: edge, bot: edge, ..Bx::S });
    let ink = fade(hex(0x18233F), 0.92);
    let (top, bot) = (mix(ink, hex(0x37A3A8), lit), mix(ink, hex(0x1F7480), lit));
    p.shape(q, Bx { cut: CUT, corner: cut, top, bot, ..Bx::S });
    let col = mix(mix(pal::TEXT, pal::NAVY, if dim { 0.62 } else { 0.10 }), pal::CHALK, lit);
    figure(p, emote, c, FIGURE * (1.0 + 0.14 * lit), col);
    if emote.def().pair {
        // two studs: this one is for two
        for x in [0.0, 9.0] {
            p.circle(vec2(q.x + 12.0 + x, q.b() - 12.0), 3.0, pal::AMBER);
        }
    }
}

/// Ticks like those of a surveyor's circle, and the pointer on it.
fn dial(p: &mut Painter, middle: Vec2, wheel: &EmoteWheel) {
    for n in 0..40 {
        let (s, c) = (n as f32 * TAU / 40.0).sin_cos();
        let (way, long) = (vec2(s, -c), if n % 5 == 0 { 9.0 } else { 4.0 });
        p.line(middle + way * RING, middle + way * (RING - long), 1.6, fade(pal::TEXT, if n % 5 == 0 { 0.65 } else { 0.32 }));
    }
    let pointer = vec2(wheel.pointer.x, -wheel.pointer.y);
    let (far, way) = (pointer.length().min(1.0), pointer.normalize_or_zero());
    if far > 0.05 {
        let (tip, side) = (middle + way * (RING + 4.0), way.perp() * 7.0);
        let col = if wheel.pick.is_some() { pal::CORAL } else { fade(pal::TEXT, 0.5) };
        p.poly(&[tip, tip - way * 14.0 + side, tip - way * 14.0 - side], col);
    }
}

/// Name and line in the middle; `lacks`: why it is not possible here; `hint`: nobody has told him yet how it works.
fn name(p: &mut Painter, middle: Vec2, emote: Option<Emote>, lacks: Option<&str>, hint: bool) {
    let line = T::label(15.0).mid().world();
    let Some(emote) = emote else {
        if hint {
            p.textc(line.col(fade(pal::TEXT, 0.85)), middle.x, middle.y, "Point, then let go");
        }
        return;
    };
    let def = emote.def();
    let room = RING * 1.62;
    let size = (NAME.0 * room / p.tw(T::label(NAME.0).mid(), def.name).max(1.0)).clamp(NAME.1, NAME.0);
    p.textc(T::label(size).mid().world(), middle.x, middle.y - 13.0, def.name);
    for (n, words) in p.lines(line, RING * 1.55, lacks.unwrap_or(def.line)).iter().enumerate() {
        p.textc(line.col(if lacks.is_some() { pal::AMBER } else { fade(pal::TEXT, 0.88) }), middle.x, middle.y + 17.0 + n as f32 * 19.0, words);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_wheel_is_on_the_screen() {
        for (size, scale) in [(vec2(2560.0, 1664.0), 2.0), (vec2(1280.0, 832.0), 1.0), (vec2(1280.0, 720.0), 1.0), (vec2(1920.0, 1080.0), 1.0)] {
            for (own, screen) in [0.8, 1.0, 1.3].into_iter().flat_map(|own| [(own, Screen::Menu), (own, Screen::Playing)]) {
                let mut h = HudState { size, scale, screen, ..Default::default() };
                h.settings.ui_scale = own;
                let (middle, radius) = emote_wheel_place(&h);
                let half = (PLATE * 0.5 + RADIUS + OUT + GROW + EDGE) * radius / RADIUS;
                assert!((middle - half).min_element() >= 0.0 && (middle + half).cmple(size).all(), "{size} {scale} {own}");
            }
        }
    }

    /// Home's camera shows him 540 high in the middle of the usual window, his arms 105 to either side.
    #[test]
    fn the_figure_on_home_is_not_covered() {
        let middle = middle(vec2(1280.0, 832.0), true);
        assert!(middle.x - RADIUS - PLATE.x * 0.5 > 640.0 + 105.0);
    }

    #[test]
    fn every_name_fits_into_the_ring() {
        assert!(Emote::ALL.into_iter().filter(|e| e.ready()).all(|e| e.def().name.len() <= 16));
    }
}
