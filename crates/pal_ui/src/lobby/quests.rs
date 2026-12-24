//! The Quests page: three of the day and seven of the week at the left, the Survey Log with one story for every
//! region at the right (docs/HOME.md). It shows [`QuestsView`] and asks for a reward; what is done and what is
//! paid is decided in `pal_profile`.
use super::{bar::chit, heading, shortened};
use crate::draw::*;
use crate::icons::Icon;
use crate::motion::ease;
use crate::{Cx, Ui};
use pal_core::{vec2, LobbyAct, QuestAct, QuestList, QuestRow, QuestState, StoryView, UiAction, Vec2};

/// Ids: 9500 + row for the day, 9520 + row for the week, 9540 + chapter, 9560 + region; 9600 on for fades.
const DAY_ID: u32 = 9500;
const WEEK_ID: u32 = 9520;
const CHAPTER_ID: u32 = 9540;
const REGION_ID: u32 = 9560;
const FILL_ID: u32 = 9600;

/// Both columns and the space between them; the player's figure stands to the right of them.
const PAGE: f32 = 768.0;
const GAP: f32 = 20.0;
const COLUMN: f32 = (PAGE - GAP) * 0.5;
const HEAD: f32 = 42.0;
const DAY_ROW: f32 = 68.0;
const WEEK_ROW: f32 = 54.0;
const CHIP: f32 = 34.0;
const CHIPS: usize = 3;
/// Seconds a reward is celebrated, how many slips of paper fly, and how many chits.
const PARTY: f32 = 1.7;
const SLIPS: usize = 64;
const CHITS: usize = 9;
/// The chits in the bar, counted from its right end: that is where they fly to.
const PURSE: Vec2 = vec2(300.0, 32.0);

/// What the page remembers between two frames.
#[derive(Default)]
pub(crate) struct State {
    /// The story in view; None until the player or the page chose one.
    story: Option<usize>,
    party: Option<Party>,
}

/// A reward that was just taken.
struct Party {
    row: R,
    from: Vec2,
    chits: u32,
    /// Name and colours of a canvas that came with it.
    canvas: Option<(&'static str, [[u8; 3]; 2])>,
    age: f32,
}

impl Ui {
    pub(crate) fn page_quests(&mut self, cx: &mut Cx, area: R) {
        let view = &cx.h.lobby.quests;
        let left = r(area.x, area.y, COLUMN, area.h);
        let right = r(left.r() + GAP, area.y, COLUMN, area.h);
        shade(cx);
        if view.day.is_empty() && view.week.is_empty() && view.stories.is_empty() {
            return;
        }
        let mut y = self.quest_list(cx, r(left.x, left.y, left.w, DAY_ROW), "TODAY", view.day_left, QuestList::Day, &view.day);
        y += 16.0;
        self.quest_list(cx, r(left.x, y, left.w, WEEK_ROW), "THIS WEEK", view.week_left, QuestList::Week, &view.week);
        self.survey_log(cx, right, &view.stories);
        self.quest_party(cx);
    }

    /// A heading with its clock and the quests under it, each in a row as large as `first`. Returns the lower end.
    fn quest_list(&mut self, cx: &mut Cx, first: R, title: &str, left: u32, list: QuestList, rows: &[QuestRow]) -> f32 {
        heading(self, cx, first.x, first.y + 20.0, 19.0, title);
        let clock = T::label(16.0).right().col(pal::CHALK).world();
        let width = cx.p.textc(clock, first.r(), first.y + 11.0, &format!("New in {}", time_left(left)));
        cx.p.icon(Icon::Clock, vec2(first.r() - width - 13.0, first.y + 11.0), 15.0, pal::AMBER);
        let base = if list == QuestList::Day { DAY_ID } else { WEEK_ID };
        let mut place = first.mv(0.0, HEAD);
        for (index, row) in rows.iter().enumerate().take(12) {
            let place_of_row = self.quest_slide(place, index as f32 * 0.03);
            self.quest_row(cx, base + index as u32, place_of_row, QuestAct::Claim(list, index as u8), row, None);
            place = place.mv(0.0, first.h);
        }
        place.y
    }

    /// Rows come in one after the other.
    fn quest_slide(&self, place: R, delay: f32) -> R {
        let come = if self.still { 1.0 } else { ease((self.lobby.age - delay) * 5.0) };
        place.mv(0.0, 14.0 * (1.0 - come))
    }

    /// One quest: what to do, how far it is, what it brings, and the button when it is done.
    fn quest_row(&mut self, cx: &mut Cx, id: u32, place: R, act: QuestAct, row: &QuestRow, canvas: Option<&StoryView>) {
        let sheet = r(place.x, place.y, place.w, place.h - 5.0);
        let ready = row.state == QuestState::Ready;
        let paid = row.state == QuestState::Paid;
        let ink = if ready { hex(0x2B3557) } else { hex(0x18233F) };
        let strength = if paid { 0.58 } else { 0.84 };
        cx.p.shape(sheet, Bx { cut: 10.0, top: fade(ink, strength), bot: fade(ink, strength), ..Bx::S });
        if ready {
            let beat = if self.still { 0.6 } else { 0.45 + 0.35 * self.pulse(cx.h.time, 0.5) };
            cx.p.hgrad(R { w: sheet.w * 0.7, ..sheet }, fade(pal::AMBER, 0.22 * beat), fade(pal::AMBER, 0.0));
        }
        let edge = if ready { pal::AMBER } else if paid { pal::HEALTH_D } else { pal::LINE };
        cx.p.rect(R { w: 3.0, ..sheet }, 0.0, edge);

        let bar = ready || !paid;
        let line = if bar { sheet.y + sheet.h * 0.34 } else { sheet.cy() };
        let end = self.quest_reward(cx, id, sheet, act, row, canvas);
        let room = end - sheet.x - 26.0;
        let tone = if paid { pal::DIM } else { pal::CHALK };
        let (style, text) = shortened(&cx.p, T::label(17.5).col(tone), &row.title, room);
        cx.p.textc(style, sheet.x + 14.0, line, &text);
        if !bar {
            return;
        }
        let goal = row.goal.max(1);
        let done = row.done.min(goal);
        let count = format!("{} / {}", number(done), number(goal));
        let style = T::ui(13.0).right().col(pal::CHALK);
        let foot = sheet.y + sheet.h * 0.73;
        let width = cx.p.tw(style, &count).max(58.0);
        cx.p.textc(style, end - 12.0, foot, &count);
        let track = r(sheet.x + 14.0, foot - 3.5, room - width - 10.0, 7.0);
        let full = self.quest_bar(id, done as f32 / goal as f32, cx.dt);
        let colour = if ready { pal::HEALTH } else { pal::AMBER };
        cx.p.rect(track, 0.0, fade(pal::DEEP, 0.75));
        if full > 0.0 {
            let part = R { w: (track.w * full).max(3.0), ..track };
            cx.p.hgrad(part, colour, mix(colour, pal::WHITE, 0.30));
            cx.p.rect(R { h: 1.4, ..part }, 0.0, fade(pal::WHITE, 0.35));
        }
    }

    /// The right end of a row. Returns where the words must stop.
    fn quest_reward(&mut self, cx: &mut Cx, id: u32, sheet: R, act: QuestAct, row: &QuestRow, canvas: Option<&StoryView>) -> f32 {
        let middle = sheet.cy();
        if row.state == QuestState::Paid {
            cx.p.icon(Icon::Check, vec2(sheet.r() - 20.0, middle), 17.0, pal::HEALTH);
            return sheet.r() - 34.0;
        }
        if row.state == QuestState::Ready {
            let height = (sheet.h - 14.0).min(34.0);
            let button = r(sheet.r() - 116.0, middle - height * 0.5 - 1.0, 106.0, height);
            let pressed = self.lobby_button(cx, id, button, &format!("Take {}", row.reward), true);
            if pressed {
                cx.act.push(UiAction::Lobby(LobbyAct::Quests(act)));
                let canvas = canvas.map(|story| (story.canvas, story.colours));
                self.lobby.quests.party = Some(Party { row: sheet, from: button.c(), chits: row.reward, canvas, age: 0.0 });
            }
            return button.x - 4.0;
        }
        let style = T::label(17.0).right().col(if row.state == QuestState::Later { pal::DIM } else { pal::CHALK });
        let width = cx.p.textc(style, sheet.r() - 14.0, middle, &row.reward.to_string());
        chit(cx, sheet.r() - 20.0 - width, middle, 16.0);
        sheet.r() - 76.0
    }

    /// A bar runs to its value when the page opens.
    fn quest_bar(&mut self, id: u32, value: f32, dt: f32) -> f32 {
        if self.still {
            return value;
        }
        let fresh = self.lobby.age <= dt;
        let now = &mut self.hot.entry(id + FILL_ID - DAY_ID).or_insert([0.0; 3])[0];
        if fresh {
            *now = 0.0;
        }
        *now += (value - *now) * (1.0 - (-7.0 * dt).exp());
        *now
    }

    /// One story for every region: eleven names, and the story of the chosen one.
    fn survey_log(&mut self, cx: &mut Cx, area: R, stories: &[StoryView]) {
        heading(self, cx, area.x, area.y + 20.0, 19.0, "SURVEY LOG");
        let done: usize = stories.iter().map(StoryView::done).sum();
        let all: usize = stories.iter().map(|story| story.chapters.len()).sum();
        let count = format!("{done} of {all} entries");
        cx.p.textc(T::label(16.0).right().col(pal::CHALK).world(), area.r(), area.y + 11.0, &count);
        let Some(chosen) = self.survey_chosen(stories) else { return };

        let gap = 6.0;
        let width = (area.w - gap * (CHIPS - 1) as f32) / CHIPS as f32;
        let mut foot = area.y + HEAD;
        for (index, story) in stories.iter().enumerate() {
            let (column, line) = ((index % CHIPS) as f32, (index / CHIPS) as f32);
            let chip = r(area.x + column * (width + gap), area.y + HEAD + line * (CHIP + gap), width, CHIP);
            foot = chip.b() + 10.0;
            if self.survey_region(cx, REGION_ID + index as u32, chip, story, index == chosen) {
                self.lobby.quests.story = Some(index);
            }
        }
        let Some(story) = stories.get(chosen) else { return };
        self.survey_story(cx, r(area.x, foot, area.w, area.b() - foot), chosen, story);
    }

    /// Where a reward waits, else where the most is done, else the first.
    fn survey_chosen(&mut self, stories: &[StoryView]) -> Option<usize> {
        if let Some(story) = self.lobby.quests.story.filter(|story| *story < stories.len()) {
            return Some(story);
        }
        let worth = |story: &StoryView| (story.waiting(), story.done(), story.chapters.iter().any(|row| row.done > 0));
        let best = (0..stories.len()).rev().max_by_key(|index| worth(&stories[*index]));
        self.lobby.quests.story = best;
        best
    }

    /// A region's name with five marks, one for each chapter.
    fn survey_region(&mut self, cx: &mut Cx, id: u32, chip: R, story: &StoryView, chosen: bool) -> bool {
        let (lit, clicked) = self.hit(cx, id, chip);
        let on = self.lobby_fade(id + FILL_ID - DAY_ID, chosen, cx.dt);
        let ink = mix(mix(hex(0x18233F), hex(0x2E4470), lit), hex(0x23727C), on);
        cx.p.shape(chip, Bx { cut: 8.0, top: fade(ink, 0.90), bot: fade(ink, 0.90), ..Bx::S });
        let (style, name) = shortened(&cx.p, T::label(15.5).col(mix(pal::DIM, pal::CHALK, lit.max(on))), story.name, chip.w - 20.0);
        cx.p.textc(style, chip.x + 9.0, chip.y + 12.5, &name);
        for (index, row) in story.chapters.iter().enumerate() {
            let mark = r(chip.x + 9.0 + index as f32 * 15.0, chip.b() - 9.5, 12.0, 4.0);
            let colour = match row.state {
                QuestState::Paid => pal::HEALTH,
                QuestState::Ready => pal::AMBER,
                QuestState::Open | QuestState::Later => fade(pal::CHALK, 0.22),
            };
            cx.p.rect(mark, 0.0, colour);
            if row.state == QuestState::Open && row.done > 0 {
                let part = row.done as f32 / row.goal.max(1) as f32;
                cx.p.rect(R { w: mark.w * part.min(1.0), ..mark }, 0.0, pal::AMBER);
            }
        }
        if story.waiting() {
            cx.p.circle(vec2(chip.r() - 11.0, chip.b() - 9.0), 4.0, pal::CORAL);
        }
        clicked
    }

    fn survey_story(&mut self, cx: &mut Cx, area: R, index: usize, story: &StoryView) {
        let [main, trim] = story.colours.map(colour);
        cx.p.panel(area, 16.0, Cut::Tr, 1.0);
        cx.p.rect(r(area.x, area.y, area.w - 16.0, 3.0), 0.0, main);
        cx.p.textc(T::sign(25.0).col(pal::CHALK), area.x + 14.0, area.y + 25.0, &story.name.to_uppercase());
        let foot = 82.0;
        let line = T::ui(13.5).col(pal::DIM);
        let mut y = cx.p.wrap(line, area.x + 14.0, area.y + 54.0, area.w - 28.0, 17.0, story.line);
        y = y.max(area.y + 66.0) + 6.0;
        let open = story.chapters.iter().position(|row| matches!(row.state, QuestState::Open | QuestState::Ready));
        let room = area.b() - foot - y;
        let style = T::ui(13.0).col(hex(0xF3D9A8));
        let words = |at: Option<usize>| at.and_then(|at| story.chapters.get(at)).map_or("", |row| row.note);
        let lines = if open.is_some() { cx.p.lines(style, area.w - 44.0, words(open)).len() } else { 0 };
        let note = if lines > 0 { lines as f32 * 16.0 + 9.0 } else { 0.0 };
        let height = ((room - note) / story.chapters.len().max(1) as f32).min(WEEK_ROW + 6.0);
        for (at, row) in story.chapters.iter().enumerate() {
            let place = r(area.x + 10.0, y, area.w - 20.0, height);
            let last = at + 1 == story.chapters.len();
            let act = QuestAct::Claim(QuestList::Story(index as u8), at as u8);
            if row.state == QuestState::Later {
                self.survey_later(cx, place, row);
            } else {
                self.quest_row(cx, CHAPTER_ID + at as u32, place, act, row, last.then_some(story));
            }
            y += height;
            if open == Some(at) {
                // the margin note belongs to the entry the player is working on
                cx.p.wrap(style, place.x + 14.0, y + 9.0, area.w - 44.0, 16.0, row.note);
                y += note;
            }
        }
        self.survey_canvas(cx, r(area.x + 10.0, area.b() - foot, area.w - 20.0, foot - 10.0), story, main, trim);
    }

    /// A chapter whose turn has not come.
    fn survey_later(&mut self, cx: &mut Cx, place: R, row: &QuestRow) {
        let sheet = r(place.x, place.y, place.w, place.h - 5.0);
        cx.p.shape(sheet, Bx { cut: 10.0, top: fade(pal::DEEP, 0.34), bot: fade(pal::DEEP, 0.34), ..Bx::S });
        let (style, text) = shortened(&cx.p, T::label(16.5).col(pal::DIM), &row.title, sheet.w - 96.0);
        cx.p.textc(style, sheet.x + 14.0, sheet.cy(), &text);
        let width = cx.p.textc(T::label(16.0).right().col(pal::DIM), sheet.r() - 14.0, sheet.cy(), &row.reward.to_string());
        let solid = cx.p.alpha;
        cx.p.alpha = solid * 0.6;
        chit(cx, sheet.r() - 20.0 - width, sheet.cy(), 15.0);
        cx.p.alpha = solid;
    }

    /// What the story ends with.
    fn survey_canvas(&mut self, cx: &mut Cx, place: R, story: &StoryView, main: Col, trim: Col) {
        cx.p.shape(place, Bx { cut: 12.0, top: fade(pal::DEEP, 0.55), bot: fade(pal::DEEP, 0.55), ..Bx::S });
        wing(cx, vec2(place.x + 62.0, place.cy()), 92.0, main, trim);
        let x = place.x + 124.0;
        cx.p.textc(T::ui(12.5).col(pal::DIM), x, place.y + 18.0, "Glider canvas at the end");
        cx.p.textc(T::label(20.0).col(pal::CHALK), x, place.y + 38.0, story.canvas);
        let words = match (story.have, story.chapters.len() - story.done().min(story.chapters.len())) {
            (true, _) => "Yours. Wear it in the Locker.".into(),
            (false, 0) => "Take the last reward and it is yours.".into(),
            (false, 1) => "One entry to go".into(),
            (false, left) => format!("{left} entries to go"),
        };
        let tone = if story.have { pal::HEALTH } else { pal::AMBER };
        cx.p.textc(T::ui(13.0).col(tone), x, place.y + 57.0, &words);
    }

    /// A reward was taken: its row lights up, the sum springs out where the button was, paper flies, and the
    /// chits go to the others in the bar.
    fn quest_party(&mut self, cx: &mut Cx) {
        let still = self.still;
        let Some(party) = &mut self.lobby.quests.party else { return };
        party.age += cx.dt;
        let (age, row, from, chits, canvas) = (party.age, party.row, party.from, party.chits, party.canvas);
        let long = if canvas.is_some() { PARTY * 2.2 } else { PARTY };
        if age > long {
            self.lobby.quests.party = None;
            return;
        }
        let solid = cx.p.alpha;
        let light = (1.0 - age / 0.9).max(0.0);
        cx.p.shape(row, Bx { cut: 10.0, top: fade(pal::AMBER, 0.55 * light * light), bot: fade(pal::CORAL, 0.40 * light * light), ..Bx::S });
        if !still {
            let sweep = row.x + (row.w + 60.0) * ease(age * 1.9);
            cx.p.set_scissor(Some(row));
            cx.p.hgrad(r(sweep - 110.0, row.y, 110.0, row.h), fade(pal::WHITE, 0.0), fade(pal::WHITE, 0.55 * light));
            cx.p.set_scissor(None);
            let ring = ease(age * 2.6);
            if ring < 1.0 {
                cx.p.disc(from, 16.0 + 74.0 * ring, 7.0 * (1.0 - ring) + 0.5, 2.0, fade(hex(0xFFE2A8), 1.0 - ring));
            }
            cx.p.alpha = solid * ((PARTY - age) / 0.5).clamp(0.0, 1.0);
            let plain = [pal::AMBER, pal::CORAL, pal::CHALK, pal::AQUA];
            let colours = canvas.map_or(plain, |(_, [main, trim])| [colour(main), colour(trim), pal::CHALK, colour(main)]);
            for slip in 0..SLIPS {
                paper(cx, from, age, slip, colours[slip % 4]);
            }
        }

        // the sum: springs a little too far, rests, and fades while its chits are on their way
        cx.p.alpha = solid * ((PARTY - age) / 0.35).clamp(0.0, 1.0);
        let spring = if still { 1.0 } else { 1.0 + 0.55 * (-7.0 * age).exp() * (1.0 + 4.0 * age) - 0.55 * (-14.0 * age).exp() };
        let words = format!("+{chits}");
        let style = T::disp(29.0 * spring).col(hex(0xFFE2A8)).world();
        let width = cx.p.tw(style, &words);
        cx.p.textc(style, from.x - width * 0.5 - 14.0, from.y, &words);
        chit(cx, from.x + width * 0.5 + 12.0, from.y, 23.0 * spring);

        if !still {
            let purse = vec2(cx.w - PURSE.x, PURSE.y);
            for index in 0..CHITS {
                let start = 0.30 + index as f32 * 0.055;
                let part = ((age - start) / 0.62).clamp(0.0, 1.0);
                if part <= 0.0 || part >= 1.0 {
                    continue;
                }
                let way = part * part * (3.0 - 2.0 * part);
                let side = (index as f32 * 2.4).sin();
                // over the top: first up, then across
                let bend = vec2(from.x + (purse.x - from.x) * 0.35 + 60.0 * side, purse.y.min(from.y) - 10.0 + 70.0 * side);
                let at = from.lerp(bend, way).lerp(bend.lerp(purse, way), way);
                cx.p.alpha = solid * (part * 8.0).min(1.0) * ((1.0 - part) * 7.0).min(1.0);
                chit(cx, at.x + 8.0, at.y, 21.0 - 5.0 * way);
            }
        }

        if let Some((name, [main, trim])) = canvas {
            cx.p.alpha = solid * (age * 5.0).min(1.0) * ((long - age) / 0.4).min(1.0);
            let sheet = r(row.x + 14.0, row.y - 122.0, row.w - 28.0, 108.0);
            cx.p.panel(sheet, 16.0, Cut::Tr, 1.15);
            cx.p.rect(R { h: 3.0, w: sheet.w - 16.0, ..sheet }, 0.0, pal::AMBER);
            wing(cx, vec2(sheet.x + 88.0, sheet.cy()), 138.0, colour(main), colour(trim));
            cx.p.textc(T::ui(13.0).col(pal::AMBER), sheet.x + 178.0, sheet.y + 34.0, "New glider canvas");
            let (style, name) = shortened(&cx.p, T::label(23.0).col(pal::CHALK), name, sheet.w - 196.0);
            cx.p.textc(style, sheet.x + 178.0, sheet.y + 62.0, &name);
        }
        cx.p.alpha = solid;
    }
}

/// One slip of paper: thrown up, turning, falling. Where it goes follows from its number alone.
fn paper(cx: &mut Cx, from: Vec2, age: f32, slip: usize, tone: Col) {
    let part = |step: f32| (slip as f32 * step + step).fract();
    let angle = -std::f32::consts::FRAC_PI_2 + (part(0.618_034) - 0.5) * 3.6;
    let speed = 90.0 + 480.0 * part(0.754_878) * part(0.754_878);
    let drag = 2.2 + 1.6 * part(0.569_840);
    let slow = (1.0 - (-drag * age).exp()) / drag;
    let flutter = (age * (3.0 + 3.0 * part(0.324_718)) + slip as f32).sin() * 9.0 * age.min(1.0);
    let fall = (60.0 + 90.0 * part(0.430_160)) * age * age;
    let at = from + vec2(angle.cos(), angle.sin()) * speed * slow + vec2(flutter, fall);
    let turn = (age * (5.0 + 8.0 * part(0.241_0)) + slip as f32 * 1.3).sin();
    let size = 4.0 + 3.5 * part(0.819_172);
    let (width, height) = ((0.25 + 0.75 * turn.abs()) * size, size * 1.35);
    let lean = vec2((slip as f32 * 1.7 + age * 3.0).sin(), (slip as f32 * 1.7 + age * 3.0).cos());
    let side = vec2(lean.y, -lean.x) * width * 0.5;
    let up = lean * height * 0.5;
    let tone = mix(tone, pal::DEEP, if turn > 0.0 { 0.0 } else { 0.24 });
    cx.p.poly(&[at - side - up, at + side - up, at + side + up, at - side + up], tone);
}

/// The glider from above, `width` wide: two panels of canvas, the trim along the front and the ribs.
pub(super) fn wing(cx: &mut Cx, middle: Vec2, width: f32, main: Col, trim: Col) {
    let point = |x: f32, y: f32| middle + vec2(x, y) * width;
    let dark = mix(main, pal::DEEP, 0.30);
    for side in [-1.0, 1.0] {
        let shade = if side < 0.0 { main } else { mix(main, pal::WHITE, 0.10) };
        let sheet = [point(0.0, -0.17), point(side * 0.50, -0.02), point(side * 0.44, 0.11), point(side * 0.24, 0.10), point(0.0, 0.17)];
        cx.p.poly(&sheet.map(|p| p + vec2(0.0, 3.0)), fade(pal::DEEP, 0.55));
        cx.p.poly_c(&sheet, |corner| if corner == 0 || corner == 4 { dark } else { shade });
        let edge = [point(0.0, -0.17), point(side * 0.50, -0.02), point(side * 0.49, 0.022), point(0.0, -0.115)];
        cx.p.poly(&edge, trim);
        for rib in [0.17, 0.33] {
            cx.p.line(point(side * rib, -0.115 + rib * 0.28), point(side * rib, 0.12 - rib * 0.06), 1.2, fade(pal::DEEP, 0.35));
        }
    }
    cx.p.line(point(0.0, -0.18), point(0.0, 0.18), 2.2, mix(trim, pal::DEEP, 0.35));
}

pub(super) fn colour([red, green, blue]: [u8; 3]) -> Col {
    [red, green, blue, 255]
}

/// "17 h 29 min", "4 d 17 h", "12 min".
fn time_left(secs: u32) -> String {
    let (days, hours, minutes) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60);
    match (days, hours) {
        (0, 0) => format!("{} min", minutes.max(1)),
        (0, _) => format!("{hours} h {minutes:02} min"),
        _ => format!("{days} d {hours} h"),
    }
}

/// With a comma between the thousands.
pub(super) fn number(value: u32) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// Darkens the picture behind both columns and runs out before the figure at the right.
pub(super) fn shade(cx: &mut Cx) {
    let ink = hex(0x0C1428);
    let (edge, out) = (PAGE + 40.0, 210.0);
    cx.p.hgrad(r(0.0, 0.0, edge, cx.hh), fade(ink, 0.66), fade(ink, 0.46));
    // in three steps that get flatter, so that no edge is seen
    cx.p.hgrad(r(edge, 0.0, out * 0.4, cx.hh), fade(ink, 0.46), fade(ink, 0.24));
    cx.p.hgrad(r(edge + out * 0.4, 0.0, out * 0.35, cx.hh), fade(ink, 0.24), fade(ink, 0.08));
    cx.p.hgrad(r(edge + out * 0.75, 0.0, out * 0.25, cx.hh), fade(ink, 0.08), fade(ink, 0.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clocks_and_numbers_read_well() {
        assert_eq!([30, 700, 62_940, 407_000].map(time_left), ["1 min", "11 min", "17 h 29 min", "4 d 17 h"]);
        assert_eq!([7, 999, 1000, 15_000].map(number), ["7", "999", "1,000", "15,000"]);
    }
}
