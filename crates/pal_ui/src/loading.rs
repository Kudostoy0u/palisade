//! The loading screen: large pictures of the island that drift and cross-fade, a tip that fits them, the progress bar.
//!
//! The interface decides which picture comes next, the app fetches it. Each frame the app asks
//! [`Ui::wanted_picture`], decodes that file on a thread of its own, uploads it to `UiTex::PictureA` or `PictureB`
//! and answers with [`Ui::picture_ready`] or [`Ui::picture_failed`]. Until the first one is there, the sea chart shows.
//!
//! A picture is one texture. Without figures it is the picture itself. With figures it is twice as high: the empty
//! place above, the figures with their transparency below. The two halves drift at different speeds, which gives depth.
use crate::{draw::*, icons::Icon, tips::TIPS, *};
use pal_core::math::Rng;

/// Seconds from one picture to the next, the cross-fade included.
const SHOW: f32 = 7.0;
/// Seconds of a cross-fade.
const FADE: f32 = 0.8;
/// Seconds the first picture takes to come up over the chart. Shorter than [`FADE`].
const FIRST_FADE: f32 = 0.5;
/// Magnification a picture starts with. It leaves the room for the drift.
const ZOOM: f32 = 1.03;
/// How much closer the camera comes during [`SHOW`].
const PUSH: f32 = 0.035;
/// Sideways drift during [`SHOW`], as a part of the picture.
const DRIFT: f32 = 0.012;
/// Figures move this much more than the place behind them.
const NEARER: f32 = 1.5;
/// Seconds an old tip takes to go and a new one to come.
const TIP_OUT: f32 = 0.16;
const TIP_IN: f32 = 0.28;
/// Seconds between field notes, including the short text transition.
const TIP_PERIOD: f32 = 3.5;
/// Space left and right of everything on this screen, in design units.
const SIDE: f32 = 72.0;

/// What we know about a picture: the name of its file without ending, the place it shows, and where it drifts to.
struct Picture {
    file: &'static str,
    place: &'static str,
    drift: Vec2,
}

const fn picture(file: &'static str, place: &'static str, drift: Vec2) -> Picture {
    Picture { file, place, drift }
}

/// In the order in which the pictures are made. A file that is not listed is shown without a place name.
const PICTURES: [Picture; 20] = [
    picture("jump", "Over the Shoals", vec2(0.3, 1.0)),
    picture("shortcut", "Sluicegate", vec2(-1.0, -0.3)),
    picture("drowned_street", "Drowned Underquill", vec2(1.0, 0.0)),
    picture("keeper", "Cape Light", vec2(-0.8, 0.5)),
    picture("pump", "Fuel stop", vec2(0.9, -0.4)),
    picture("last_wall", "Barrowmead", vec2(1.0, -0.3)),
    picture("glasshouses", "Glasswort Co-op", vec2(-1.0, 0.2)),
    picture("hold_on", "Kerfwood", vec2(1.0, 0.3)),
    picture("finders", "Copperleaf", vec2(-0.7, 0.7)),
    picture("white_silence", "Zenith Station", vec2(0.6, 0.8)),
    picture("roof_bridge", "Carillon", vec2(0.3, -1.0)),
    picture("tram_street", "Carillon", vec2(0.2, -1.0)),
    picture("salvage_rig", "Soundings", vec2(1.0, 0.2)),
    picture("house_eight", "Quillhaven", vec2(-1.0, 0.0)),
    picture("before_squall", "Cape Light", vec2(0.2, -0.8)),
    picture("over_the_shoals", "Over the Shoals", vec2(0.3, 1.0)),
    picture("low_pass", "The Slipway", vec2(0.8, -0.4)),
    picture("shore_road", "Lanternmouth", vec2(-1.0, 0.2)),
    picture("beach_day", "Lanternmouth", vec2(0.8, -0.2)),
    picture("ramp_fight", "Barrowmead", vec2(1.0, 0.1)),
];

#[derive(Clone, Debug, PartialEq)]
struct Shown {
    file: String,
    /// width by height of the picture, not of the texture
    aspect: f32,
    figures: bool,
    /// seconds since it began to show
    age: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
enum Slot {
    #[default]
    Empty,
    /// the app is fetching this file
    Asked(String),
    Ready(Shown),
}

/// State of the loading screen, part of [`Ui`].
#[derive(Default)]
pub(crate) struct Loading {
    files: Vec<String>,
    /// index into `files` of the picture to ask for next
    next: usize,
    slots: [Slot; 2],
    /// which slot is in front, and how far the other one has faded in over it (0..1)
    front: usize,
    fade: f32,
    /// tips in the order of this start; the first `used` have been shown
    order: Vec<usize>,
    used: usize,
    tip_before: Option<usize>,
    tip_age: f32,
}

impl Loading {
    /// Moves time on: starts and ends cross-fades, and changes the tip with the picture.
    fn step(&mut self, dt: f32) {
        self.tip_age += dt;
        if self.ready(self.front).is_none() && self.ready(1 - self.front).is_some() {
            self.front = 1 - self.front;
        }
        let back = 1 - self.front;
        if let Slot::Ready(shown) = &mut self.slots[self.front] {
            shown.age += dt;
        }
        let due = self.ready(self.front).is_some_and(|shown| shown.age >= SHOW - FADE);
        if self.tip_age >= TIP_PERIOD {
            self.change_tip(if due && self.ready(back).is_some() { back } else { self.front });
        }
        if !due || self.ready(back).is_none() {
            return;
        }
        self.fade += dt / FADE;
        if let Slot::Ready(shown) = &mut self.slots[back] {
            shown.age += dt;
        }
        if self.fade >= 1.0 {
            self.slots[self.front] = Slot::Empty;
            self.front = back;
            self.fade = 0.0;
        }
    }

    fn ready(&self, slot: usize) -> Option<&Shown> {
        match self.slots.get(slot) {
            Some(Slot::Ready(shown)) => Some(shown),
            _ => None,
        }
    }

    fn tip(&self) -> Option<usize> {
        self.used.checked_sub(1).and_then(|last| self.order.get(last)).copied()
    }

    /// Takes an unused tip: first one that belongs to the picture in `slot`, else one that belongs to none.
    fn change_tip(&mut self, slot: usize) {
        self.tip_before = self.tip();
        self.tip_age = 0.0;
        if self.used >= self.order.len() {
            self.used = 0;
        }
        let file = self.ready(slot).map_or("", |shown| shown.file.as_str());
        let left = &self.order[self.used..];
        let fitting = left.iter().position(|&i| TIPS[i].pictures.contains(&file));
        let general = left.iter().position(|&i| TIPS[i].pictures.is_empty());
        let take = self.used + fitting.or(general).unwrap_or(0);
        if take < self.order.len() {
            self.order[self.used..=take].rotate_right(1);
            self.used += 1;
        }
    }
}

impl Ui {
    /// Start of a loading screen. `files` are the names of the pictures that exist, without ending. `start` chooses
    /// the first picture and the order of the tips: a number that grows by one with every start of the game never
    /// shows the same picture first twice running.
    pub fn set_pictures(&mut self, files: Vec<String>, start: u32) {
        let mut order: Vec<usize> = (0..TIPS.len()).collect();
        let mut rng = Rng::new(start as u64);
        for i in (1..order.len()).rev() {
            order.swap(i, rng.below(i + 1));
        }
        let next = start as usize % files.len().max(1);
        self.load = Loading { files, next, order, ..Default::default() };
        self.load.change_tip(0);
    }

    /// The picture the app should fetch now: 0 for `UiTex::PictureA` or 1 for `PictureB`, and the name of the file.
    /// Each one is named once.
    pub fn wanted_picture(&mut self) -> Option<(usize, String)> {
        let load = &mut self.load;
        let slot = [load.front, 1 - load.front].into_iter().find(|&s| load.slots[s] == Slot::Empty)?;
        // a single picture stays, it never fades into itself
        if load.files.len() < 2 && slot != load.front {
            return None;
        }
        let file = load.files.get(load.next)?.clone();
        load.next = (load.next + 1) % load.files.len();
        load.slots[slot] = Slot::Asked(file.clone());
        Some((slot, file))
    }

    /// The wanted picture is in its texture. `size` is that of the picture; with `figures` the texture is twice as high.
    pub fn picture_ready(&mut self, slot: usize, size: (u32, u32), figures: bool) {
        let Some(Slot::Asked(file)) = self.load.slots.get(slot).cloned() else { return };
        if size.0 == 0 || size.1 == 0 {
            return self.picture_failed(slot);
        }
        let aspect = size.0 as f32 / size.1 as f32;
        self.load.slots[slot] = Slot::Ready(Shown { file, aspect, figures, age: 0.0 });
    }

    /// The wanted picture cannot be read. It is left out, and the next one is asked for instead.
    pub fn picture_failed(&mut self, slot: usize) {
        let load = &mut self.load;
        let Some(Slot::Asked(file)) = load.slots.get(slot).cloned() else { return };
        load.slots[slot] = Slot::Empty;
        if let Some(at) = load.files.iter().position(|f| *f == file) {
            load.files.remove(at);
            if load.next > at {
                load.next -= 1;
            }
            load.next %= load.files.len().max(1);
        }
    }

    pub(crate) fn loading(&mut self, cx: &mut Cx) {
        if self.load.order.is_empty() {
            self.set_pictures(vec![], 0);
        }
        self.load.step(cx.dt);
        self.pictures(cx);
        shades(cx);
        Self::wordmark(cx, SIDE - 4.0, 104.0 + cx.s[1], 82.0f32.min(cx.w * 0.064), 1.0);
        let bar = r(SIDE, cx.hh - 70.0, cx.w - 2.0 * SIDE, 10.0);
        progress(cx, bar);
        self.tip_block(cx, bar.y - 58.0);
    }

    fn pictures(&self, cx: &mut Cx) {
        let all = r(-2.0, -2.0, cx.w + 4.0, cx.hh + 4.0);
        cx.p.vgrad(all, hex(0x1A3358), hex(0x0A1424));
        self.chart(cx, 0.30, cx.w * 1.5);
        let load = &self.load;
        for slot in [load.front, 1 - load.front] {
            let Some(shown) = load.ready(slot) else { continue };
            // after a cross-fade the picture in front is older than FIRST_FADE
            let come = if slot == load.front { shown.age / FIRST_FADE } else { load.fade };
            let alpha = smooth(come);
            if alpha <= 0.0 {
                continue;
            }
            let tex = if slot == 0 { UiTex::PictureA } else { UiTex::PictureB };
            let drift = known(&shown.file).map_or(vec2(1.0, 0.0), |p| p.drift);
            let time = if self.still { 0.0 } else { (shown.age / SHOW).min(1.2) };
            let layers = if shown.figures { 2 } else { 1 };
            for layer in 0..layers {
                let nearer = if layer == 1 { NEARER } else { 1.0 };
                let [left, top, right, bottom] = window(cx.w / cx.hh, shown.aspect, time * nearer, drift);
                let in_layer = |v: f32| (v + layer as f32) / layers as f32;
                cx.p.image(tex, all, [left, in_layer(top), right, in_layer(bottom)], fade(pal::WHITE, alpha));
            }
        }
    }

    /// The tip with its foot at `bottom`; on the right the place in the picture.
    fn tip_block(&self, cx: &mut Cx, bottom: f32) {
        const LINE: f32 = 30.0;
        let load = &self.load;
        let leaving = load.tip_age < TIP_OUT && load.tip_before.is_some();
        let (tip, alpha) = if leaving {
            (load.tip_before, 1.0 - load.tip_age / TIP_OUT)
        } else {
            (load.tip(), smooth((load.tip_age - TIP_OUT) / TIP_IN))
        };
        let slide = if self.still || leaving { 0.0 } else { 10.0 * (1.0 - alpha) };
        let Some(tip) = tip.and_then(|i| TIPS.get(i)) else { return };
        let text = tip.text.replace("{edit}", &self.keys.edit).replace("{jump}", &self.keys.jump);
        let style = T::ui(22.0).col(pal::CHALK).shade(0.8).a(alpha);
        let lines = cx.p.lines(style, (cx.w * 0.60).min(860.0), &text);
        let top = bottom - LINE * (lines.len() as f32 - 1.0);
        for (i, line) in lines.iter().enumerate() {
            cx.p.text(style, SIDE + slide, top + LINE * i as f32, line);
        }
        cx.p.text(T::label(16.0).col(hex(0xFF8A6C)).shade(0.8), SIDE, top - 33.0, "Field note");

        let right = cx.w - SIDE;
        self.place_in_picture(cx, right, bottom - 7.0);
    }

    /// Name of the place in the picture. It changes in the middle of a cross-fade.
    fn place_in_picture(&self, cx: &mut Cx, right: f32, y: f32) {
        let load = &self.load;
        let slot = if load.fade > 0.5 { 1 - load.front } else { load.front };
        let Some(picture) = load.ready(slot).and_then(|shown| known(&shown.file)) else { return };
        let alpha = if load.fade > 0.0 { (load.fade - 0.5).abs() * 2.0 } else { 1.0 };
        let style = T::label(21.0).right().col(pal::CHALK).shade(0.85).a(alpha);
        let width = cx.p.tw(style, picture.place);
        cx.p.textc(style, right, y, picture.place);
        cx.p.icon_w(Icon::Pin, vec2(right - width - 16.0, y - 1.0), 20.0, fade(pal::AMBER, alpha));
    }
}

/// Dark ground below the tip and a little behind the wordmark, so any picture can lie there.
fn shades(cx: &mut Cx) {
    let (w, h) = (cx.w + 4.0, cx.hh);
    cx.p.vgrad(r(-2.0, h * 0.50, w, h * 0.26), fade(pal::INK, 0.0), fade(pal::INK, 0.62));
    cx.p.vgrad(r(-2.0, h * 0.76, w, h * 0.24 + 2.0), fade(pal::INK, 0.62), fade(pal::INK, 0.94));
    cx.p.vgrad(r(-2.0, -2.0, w, 190.0), fade(pal::INK, 0.46), fade(pal::INK, 0.0));
}

/// Part of the picture that fills a screen of aspect `screen`, as left, top, right, bottom in 0..1. `time` is 1 when
/// [`SHOW`] is over. The part never leaves the picture.
fn window(screen: f32, picture: f32, time: f32, drift: Vec2) -> [f32; 4] {
    let cover = if screen > picture { vec2(1.0, picture / screen) } else { vec2(screen / picture, 1.0) };
    let half = cover * 0.5 / (ZOOM + PUSH * time);
    let room = Vec2::splat(0.5) - half;
    let middle = Vec2::splat(0.5) + (drift * DRIFT * time).clamp(-room, room);
    [middle.x - half.x, middle.y - half.y, middle.x + half.x, middle.y + half.y]
}

fn known(file: &str) -> Option<&'static Picture> {
    PICTURES.iter().find(|p| p.file == file)
}

/// 0..1 with a soft start and end.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What is being loaded, how far it is, and the bar with a glint running along it.
fn progress(cx: &mut Cx, bar: R) {
    let h = cx.h;
    let share = h.loading.1.clamp(0.0, 1.0);
    cx.p.text(T::label(17.0).col(hex(0xC9D3DF)), bar.x, bar.y - 12.0, &h.loading.0);
    let percent = format!("{}%", (share * 100.0) as i32);
    cx.p.text(T::disp(25.0).right().col(pal::AMBER), bar.r(), bar.y - 11.0, &percent);
    let shape = Bx { rad: 3.0, skew: 0.3, ..Bx::S };
    cx.p.shape(bar, Bx { top: fade(pal::WHITE, 0.14), bot: fade(pal::WHITE, 0.22), ..shape });
    if share <= 0.002 {
        return;
    }
    let done = r(bar.x, bar.y, bar.w * share, bar.h);
    cx.p.shape(done, Bx { horiz: true, top: pal::CORAL_D, bot: hex(0xFF9A72), ..shape });
    if h.settings.reduced_motion {
        return;
    }
    let at = done.x + done.w * (h.time * 0.45).fract();
    let width = 70.0f32.min(done.w);
    let (none, light) = (fade(pal::WHITE, 0.0), fade(pal::WHITE, 0.40));
    cx.p.set_scissor(Some(done.grow(1.0)));
    cx.p.hgrad(r(at - width, done.y + 1.0, width, done.h - 2.0), none, light);
    cx.p.hgrad(r(at, done.y + 1.0, width * 0.4, done.h - 2.0), light, none);
    cx.p.set_scissor(None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_stays_inside_the_picture_and_fills_the_screen() {
        for screen in [1.2, 1.5, 1.6, 1.78, 2.4, 3.6] {
            for picture in [1.5, 1.78] {
                for time in [0.0, 0.5, 1.0, 1.8] {
                    for drift in PICTURES.iter().map(|p| p.drift) {
                        let [l, t, r, b] = window(screen, picture, time, drift);
                        assert!(l >= 0.0 && t >= 0.0 && r <= 1.0 && b <= 1.0, "{screen} {picture} {time} {drift}");
                        let shape = (r - l) / (b - t) * picture;
                        assert!((shape - screen).abs() < 1e-3, "stretched: {shape} for {screen}");
                    }
                }
            }
        }
    }

    #[test]
    fn tips_name_pictures_that_exist_and_say_where_they_were_checked() {
        for tip in &TIPS {
            assert!(tip.pictures.iter().all(|f| known(f).is_some()), "{}", tip.text);
            assert!(tip.source.starts_with("pal_") && tip.text.len() < 100, "{}", tip.text);
        }
    }

    #[test]
    fn no_tip_comes_twice_before_all_were_shown() {
        let (mut ui, _) = Ui::new();
        for start in 0..5 {
            ui.set_pictures(vec!["keeper".into()], start);
            let mut seen = vec![ui.load.tip().unwrap()];
            for _ in 1..TIPS.len() {
                ui.load.change_tip(0);
                seen.push(ui.load.tip().unwrap());
            }
            seen.sort();
            assert_eq!(seen, (0..TIPS.len()).collect::<Vec<_>>());
            ui.load.change_tip(0);
            assert!(ui.load.tip().is_some());
        }
    }

    /// Plays the app's part: every wanted picture is ready at once.
    fn run(ui: &mut Ui, seconds: f32) -> Vec<String> {
        let mut asked = vec![];
        for _ in 0..(seconds * 60.0) as usize {
            while let Some((slot, file)) = ui.wanted_picture() {
                asked.push(file);
                ui.picture_ready(slot, (2560, 1708), true);
            }
            ui.load.step(1.0 / 60.0);
        }
        asked
    }

    #[test]
    fn pictures_follow_one_another_with_a_tip_that_fits() {
        let (mut ui, _) = Ui::new();
        let files: Vec<String> = ["jump", "shortcut", "keeper"].map(String::from).to_vec();
        ui.set_pictures(files.clone(), 1);
        // the picture on show and the next one, then one more for each change
        assert_eq!(run(&mut ui, 1.0), ["shortcut", "keeper"]);
        assert_eq!(run(&mut ui, SHOW), ["jump"]);
        assert_eq!(ui.load.ready(ui.load.front).map(|s| s.file.as_str()), Some("keeper"));
        assert!(TIPS[ui.load.tip().unwrap()].pictures.contains(&"keeper"));
        ui.set_pictures(files, 2);
        assert_eq!(run(&mut ui, 0.1)[0], "keeper", "the next start begins with another picture");
    }

    #[test]
    fn tips_follow_their_own_clock() {
        let (mut ui, _) = Ui::new();
        ui.set_pictures(vec!["rescue".into(), "aurora".into()], 0);
        run(&mut ui, 3.4);
        assert_eq!(ui.load.used, 1);
        run(&mut ui, 0.2);
        assert_eq!(ui.load.used, 2);
        run(&mut ui, 3.1);
        assert_eq!(ui.load.used, 2);
        run(&mut ui, 0.5);
        assert_eq!(ui.load.used, 3);
    }

    #[test]
    fn missing_and_single_pictures_are_no_trouble() {
        let (mut ui, _) = Ui::new();
        ui.set_pictures(vec!["a".into(), "b".into()], 0);
        let (slot, _) = ui.wanted_picture().unwrap();
        ui.picture_failed(slot);
        assert_eq!(run(&mut ui, SHOW * 3.0), ["b"], "one picture stays and never fades into itself");
        ui.set_pictures(vec!["a".into()], 7);
        let (slot, _) = ui.wanted_picture().unwrap();
        ui.picture_ready(slot, (0, 0), false);
        assert!(run(&mut ui, SHOW * 2.0).is_empty());
        ui.set_pictures(vec![], 3);
        assert!(run(&mut ui, SHOW * 2.0).is_empty());
    }
}
