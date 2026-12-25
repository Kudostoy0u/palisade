//! The Profile page: name card, level road, the numbers of all matches and the last ten of them (docs/HOME.md).
//! It shows [`ProfileView`], which `pal_profile` fills from the saved log; nothing here is counted or guessed.
use super::quests::{colour, number, picture, shade};
use super::{heading, shortened, NARROW, SMALL};
use crate::draw::*;
use crate::icons::Icon;
use crate::motion::ease;
use crate::{Cx, Ui};
use pal_core::{vec2, PastMatch, ProfileView, RoadStep, TeamSize};

const PAGE: f32 = 768.0;
const GAP: f32 = 12.0;
const CARD: f32 = 116.0;
const ROAD: f32 = 144.0;
const NUMBERS: f32 = 122.0;
const HEAD: f32 = 34.0;
const ROW: f32 = 27.0;
/// The lowest a row gets so that all ten matches are seen.
const LEAST: f32 = 24.0;
/// Id of the bar to the next level, for its run when the page opens.
const LEVEL_ID: u32 = 9800;

impl Ui {
    pub(crate) fn page_profile(&mut self, cx: &mut Cx, area: R) {
        let view = &cx.h.lobby.profile;
        shade(cx);
        if view.level == 0 {
            return;
        }
        let part = |y: f32, h: f32| r(area.x, area.y + y, PAGE, h);
        self.profile_card(cx, part(0.0, CARD), view);
        let mut y = CARD + GAP;
        self.profile_road(cx, part(y, ROAD), view);
        y += ROAD + GAP;
        self.profile_numbers(cx, part(y, NUMBERS), view);
        y += NUMBERS + GAP;
        self.profile_matches(cx, part(y, area.h - y), &view.last);
    }

    /// Level, name, title and the way to the next level.
    fn profile_card(&mut self, cx: &mut Cx, card: R, view: &ProfileView) {
        cx.p.panel(card, 18.0, Cut::Tr, 1.05);
        let badge = r(card.x, card.y, 116.0, card.h);
        cx.p.shape(badge, Bx { cut: 0.0, top: hex(0xF9684A), bot: hex(0xD94E30), ..Bx::S });
        cx.p.hatch(badge, 13.0, 1.2, fade(pal::WHITE, 0.10));
        cx.p.textc(T::ui(SMALL).mid().col(pal::CHALK), badge.cx(), badge.y + 24.0, "Level");
        cx.p.textc(T::disp(62.0).mid().col(pal::CHALK).shade(0.6), badge.cx(), badge.y + 64.0, &view.level.to_string());
        if view.bars > 0 {
            let count = view.bars.min(8) as usize;
            let width = count as f32 * 9.0 - 3.0;
            cx.p.stakes(badge.cx() - width * 0.5, badge.b() - 10.0, count, 6.0, 3.0, 12.0, pal::CHALK);
        }

        let x = badge.r() + 22.0;
        let room = card.r() - 30.0 - x;
        let [visited, all] = view.places;
        if all > 0 {
            cx.p.textc(T::disp(27.0).right().col(pal::CHALK), card.r() - 30.0, card.y + 27.0, &format!("{visited} / {all}"));
            cx.p.textc(T::ui(SMALL).right().col(pal::DIM), card.r() - 30.0, card.y + 50.0, "Places on your map");
        }
        let (first, second) = if view.name.is_empty() { (&view.title, "") } else { (&view.name, view.title.as_str()) };
        let title = T::label(17.0).col(hex(0xF3D9A8));
        let beside = if second.is_empty() { 0.0 } else { cx.p.tw(title, second) + 14.0 };
        let (style, name) = shortened(&cx.p, T::disp(38.0).col(pal::CHALK), first, room - 160.0 - beside);
        cx.p.textc(style, x, card.y + 33.0, &name);
        if !second.is_empty() {
            // on the line of the name
            cx.p.textc(title, x + cx.p.tw(style, &name) + 14.0, card.y + 40.0, second);
        }
        let track = r(x, card.b() - 28.0, room, 10.0);
        cx.p.rect(track, 0.0, fade(pal::DEEP, 0.85));
        if view.need == 0 {
            return;
        }
        let part = self.profile_run(LEVEL_ID, (view.into as f32 / view.need as f32).min(1.0), cx.dt);
        let full = R { w: track.w * part, ..track };
        cx.p.hgrad(full, hex(0x7FD8D0), pal::AQUA); // the colour of the level in the bar above
        cx.p.rect(R { h: 1.6, ..full }, 0.0, fade(pal::WHITE, 0.4));
        let words = format!("{} of {} marks", number(view.into), number(view.need));
        cx.p.textc(T::ui(SMALL).col(pal::CHALK), track.x + 1.0, track.y - 12.0, &words);
        cx.p.textc(T::ui(SMALL).right().col(pal::CHALK), track.r(), track.y - 12.0, &format!("Level {}", view.level + 1));
    }

    /// A number runs up when the page opens.
    fn profile_run(&mut self, id: u32, value: f32, dt: f32) -> f32 {
        if self.still {
            return value;
        }
        let fresh = self.lobby.age <= dt;
        let now = &mut self.hot.entry(id).or_insert([0.0; 3])[0];
        if fresh {
            *now = 0.0;
        }
        *now += (value - *now) * (1.0 - (-6.0 * dt).exp());
        *now
    }

    /// What the next levels bring, as stops along a road.
    fn profile_road(&mut self, cx: &mut Cx, area: R, view: &ProfileView) {
        heading(self, cx, area.x, area.y + 17.0, 16.0, "LEVEL ROAD");
        let Some(next) = view.road.first() else {
            let words = "Every canvas of the road is yours. Each further level adds a service bar.";
            cx.p.textc(T::label(17.0).col(pal::CHALK).world(), area.x, area.y + 58.0, words);
            return;
        };
        let to_go = number(next.marks_to_go.min(u64::from(u32::MAX)) as u32);
        let words = format!("{to_go} marks to {}", next.name);
        cx.p.textc(T::label(NARROW).right().col(pal::CHALK).world(), area.r(), area.y + 9.0, &words);
        let count = view.road.len().max(1) as f32;
        let width = (area.w - (count - 1.0) * 8.0) / count;
        for (index, step) in view.road.iter().enumerate() {
            let x = area.x + index as f32 * (width + 8.0);
            let come = if self.still { 1.0 } else { ease((self.lobby.age - index as f32 * 0.04) * 4.0) };
            let stop = r(x, area.y + HEAD + 12.0 * (1.0 - come), width, area.h - HEAD);
            self.profile_stop(cx, stop, step, index == 0);
        }
    }

    fn profile_stop(&mut self, cx: &mut Cx, stop: R, step: &RoadStep, next: bool) {
        let ink = if next { hex(0x2B3557) } else { hex(0x18233F) };
        cx.p.shape(stop, Bx { cut: 12.0, top: fade(ink, 0.88), bot: fade(ink, 0.88), ..Bx::S });
        cx.p.rect(R { h: 3.0, w: stop.w - 12.0, ..stop }, 0.0, if next { pal::AMBER } else { pal::LINE });
        picture(cx, step.key, &step.name, vec2(stop.cx(), stop.y + 43.0), 84.0, step.colours.map(colour));
        let (style, name) = shortened(&cx.p, T::label(NARROW).mid().col(pal::CHALK), &step.name, stop.w - 12.0);
        cx.p.textc(style, stop.cx(), stop.b() - 27.0, &name);
        let tone = if next { pal::AMBER } else { pal::DIM };
        cx.p.textc(T::ui(SMALL).mid().col(tone), stop.cx(), stop.b() - 11.0, &format!("Level {}", step.level));
    }

    /// Six numbers, and the favourite gun.
    fn profile_numbers(&mut self, cx: &mut Cx, area: R, view: &ProfileView) {
        let known = |value: u32, words: String| if value == 0 { "-".to_string() } else { words };
        let cells = [
            ("Matches", number(view.matches)),
            ("Wins", number(view.wins)),
            ("Eliminations", number(view.eliminations.min(u64::from(u32::MAX)) as u32)),
            ("Best place alone", known(view.best_place, ordinal(view.best_place))),
            ("Farthest elimination", known(view.best_reach, format!("{} m", view.best_reach))),
            ("Time played", played(view.secs_played)),
        ];
        let gun = R { x: area.r() - 252.0, w: 252.0, ..area };
        let room = gun.x - 8.0 - area.x;
        let (w, h) = ((room - 16.0) / 3.0, (area.h - 8.0) * 0.5);
        for (index, (label, value)) in cells.iter().enumerate() {
            let cell = r(area.x + (index % 3) as f32 * (w + 8.0), area.y + (index / 3) as f32 * (h + 8.0), w, h);
            cx.p.shape(cell, Bx { cut: 9.0, top: fade(hex(0x18233F), 0.86), bot: fade(hex(0x18233F), 0.86), ..Bx::S });
            let (style, value) = shortened(&cx.p, T::disp(25.0).col(pal::CHALK), value, w - 24.0);
            cx.p.textc(style, cell.x + 12.0, cell.y + 21.0, &value);
            cx.p.textc(T::ui(SMALL).col(pal::DIM), cell.x + 12.0, cell.y + 43.0, label);
        }
        self.profile_gun(cx, gun, view);
    }

    fn profile_gun(&mut self, cx: &mut Cx, cell: R, view: &ProfileView) {
        cx.p.shape(cell, Bx { cut: 12.0, top: fade(hex(0x31507F), 0.94), bot: fade(hex(0x1B294A), 0.94), ..Bx::S });
        cx.p.textc(T::ui(SMALL).col(pal::DIM), cell.x + 14.0, cell.y + 17.0, "Favourite gun");
        let Some((item, count)) = view.favourite else {
            cx.p.textc(T::label(NARROW).col(pal::DIM), cell.x + 14.0, cell.cy(), "The first elimination decides");
            return;
        };
        // light behind it: most guns are dark steel
        cx.p.disc(vec2(cell.cx() + 8.0, cell.y + 56.0), 22.0, 0.0, 58.0, fade(hex(0xA9CBF2), 0.42));
        cx.p.profile(item, vec2(cell.cx() + 8.0, cell.y + 58.0), 172.0, pal::WHITE);
        let words = if count == 1 { "1 elimination".into() } else { format!("{} eliminations", number(count)) };
        cx.p.textc(T::ui(SMALL).right().col(pal::AMBER), cell.r() - 16.0, cell.y + 17.0, &words);
        let (style, name) = shortened(&cx.p, T::label(18.0).col(pal::CHALK), item.def().name, cell.w - 28.0);
        cx.p.textc(style, cell.x + 14.0, cell.b() - 17.0, &name);
    }

    fn profile_matches(&mut self, cx: &mut Cx, area: R, last: &[PastMatch]) {
        heading(self, cx, area.x, area.y + 17.0, 16.0, "LAST MATCHES");
        if last.is_empty() {
            let words = "No match yet. The first one opens this page of the log.";
            cx.p.textc(T::label(17.0).col(pal::CHALK).world(), area.x, area.y + 56.0, words);
            return;
        }
        let fits = ((area.h - HEAD) / LEAST).max(0.0) as usize;
        let height = ((area.h - HEAD) / last.len().min(10) as f32).clamp(LEAST, ROW + 3.0);
        for (index, played) in last.iter().take(fits.min(10).max(1)).enumerate() {
            let come = if self.still { 1.0 } else { ease((self.lobby.age - 0.08 - index as f32 * 0.02) * 5.0) };
            let row = r(area.x + 10.0 * (1.0 - come), area.y + HEAD + index as f32 * height, area.w, height - 3.0);
            past(cx, row, played);
        }
    }
}

/// Place, kind of match, eliminations, marks, and how it went.
fn past(cx: &mut Cx, row: R, played: &PastMatch) {
    let ink = if played.won { hex(0x7A4A12) } else { hex(0x18233F) };
    cx.p.shape(row, Bx { cut: 7.0, top: fade(ink, 0.84), bot: fade(ink, 0.84), ..Bx::S });
    cx.p.rect(R { w: 3.0, ..row }, 0.0, if played.won { pal::AMBER } else { pal::LINE });
    let y = row.cy();
    let place = if played.place == 0 { "-".into() } else { ordinal(played.place) };
    cx.p.textc(T::label(18.0).col(if played.won { hex(0xFFD98A) } else { pal::CHALK }), row.x + 14.0, y, &place);
    if played.of > 0 {
        cx.p.textc(T::ui(SMALL).col(pal::DIM), row.x + 62.0, y, &format!("of {}", played.of));
    }
    let team = if played.team == TeamSize::Solo { "Solo" } else { played.team.name() };
    cx.p.textc(T::ui(SMALL).col(pal::CHALK), row.x + 116.0, y, team);
    cx.p.icon(Icon::Elim, vec2(row.x + 184.0, y), 14.0, pal::DIM);
    cx.p.textc(T::label(NARROW).col(pal::CHALK), row.x + 197.0, y, &played.eliminations.to_string());
    let (style, line) = shortened(&cx.p, T::ui(SMALL).col(pal::CHALK), &played.line, row.w - 250.0 - 100.0);
    cx.p.textc(style, row.x + 236.0, y, &line);
    let width = cx.p.textc(T::ui(SMALL).right().col(pal::DIM), row.r() - 14.0, y, "marks");
    cx.p.textc(T::label(NARROW).right().col(hex(0xF3D9A8)), row.r() - 20.0 - width, y, &format!("+{}", number(played.marks)));
}

fn ordinal(value: u32) -> String {
    let end = match (value % 10, value % 100) {
        (1, rest) if rest != 11 => "st",
        (2, rest) if rest != 12 => "nd",
        (3, rest) if rest != 13 => "rd",
        _ => "th",
    };
    format!("{value}{end}")
}

/// "52 min", "3 h 05 min", "41 h".
fn played(secs: u64) -> String {
    let (hours, minutes) = (secs / 3600, secs / 60 % 60);
    match hours {
        0 => format!("{minutes} min"),
        1..=9 => format!("{hours} h {minutes:02} min"),
        _ => format!("{hours} h"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_and_times_read_well() {
        assert_eq!([1, 2, 3, 4, 11, 12, 13, 21, 42].map(ordinal).join(" "), "1st 2nd 3rd 4th 11th 12th 13th 21st 42nd");
        assert_eq!([90, 3900, 150_000].map(played), ["1 min", "1 h 05 min", "41 h"]);
    }
}
