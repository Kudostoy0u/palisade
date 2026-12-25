//! The player's mates during a match: the list under the small map, the marks over their heads, and their marks on
//! both maps, on the rose and on the tape. Everything comes from `HudState::team`; it is empty in Solo and then
//! nothing here draws.
//!
//! A mate is known by the number of stakes, one to four, and only then by a colour.
use crate::{draw::*, icons::Icon, rose::*, *};
use pal_core::{MateHud, MateState, PLACES};
use std::f32::consts::TAU;

/// Colour of place 1 to 4 in the team, the player who leads first.
pub(crate) const PLACE_COLOURS: [Col; PLACES] = [pal::AMBER, pal::SHIELD, hex(0xB79CFF), hex(0xF29CC3)];

/// One line of the list.
pub(crate) const ROW: f32 = 38.0;
const ROW_GAP: f32 = 4.0;
const LIST_WIDTH: f32 = 208.0;
/// Where the list starts below the small map: tape, counters and the line about the Squall stand between.
const LIST_TOP: f32 = 320.0;
/// Below this health the bar turns coral.
const WEAK: f32 = 30.0;

/// Metres from the soles to the mark over a head.
const OVER_HEAD: f32 = 2.2;
/// Nearer than this the mark says the name, farther away the distance.
const NAME_WITHIN: f32 = 30.0;
/// Marks this close to the middle of the picture fade, so that nobody has to aim through them.
const AIM_ROOM: f32 = 70.0;
/// A mate outside the picture has his mark on this ring around the middle: half its width and height. Inside
/// it lie neither the small map nor the slots.
const RING: Vec2 = vec2(340.0, 236.0);
/// Two marks on the ring keep this distance, radians.
const RING_GAP: f32 = 0.17;
/// Marks over heads are smaller from the first distance to the second, metres, down to this size.
const SHRINKS: [f32; 2] = [10.0, 90.0];
const SMALLEST: f32 = 0.70;

/// The colour of a mate: that of his place, or the one the player chose for all of them.
/// Colour vision comes later, for the whole interface (`Ui::recolour`).
pub(crate) fn mate_colour(h: &HudState, place: u8) -> Col {
    match h.settings.mate_colour {
        0 => PLACE_COLOURS[place as usize % PLACES],
        chosen => PLACE_COLOURS[(chosen as usize - 1) % PLACES],
    }
}

/// Out of the match for good; such a mate has no mark in the world and on the maps.
fn out(mate: &MateHud) -> bool {
    mate.state == MateState::Out
}

fn flat(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}

/// "84 m"
fn metres(from: Vec2, to: Vec2) -> String {
    format!("{} m", (to - from).length().round() as i32)
}

/// Size of the mark over a head `far` metres away; 1 close by.
fn size_at(far: f32) -> f32 {
    let [near, gone] = SHRINKS;
    let part = unit((far - near) / (gone - near));
    1.0 + (SMALLEST - 1.0) * part
}

/// Turns marks on the ring away from each other until none covers its neighbour. Each is an angle from straight
/// ahead and the number of a mate. The ring is cut open ahead: whoever is there is in the picture anyway.
fn apart(marks: &mut [(f32, usize)]) {
    for mark in marks.iter_mut() {
        mark.0 = if mark.0.is_finite() { mark.0.rem_euclid(TAU) } else { 0.0 };
    }
    marks.sort_by(|a, b| a.0.total_cmp(&b.0));
    for _ in 0..8 {
        for next in 1..marks.len() {
            let missing = RING_GAP - (marks[next].0 - marks[next - 1].0);
            if missing > 0.0 {
                marks[next - 1].0 -= missing * 0.5;
                marks[next].0 += missing * 0.5;
            }
        }
    }
}

/// What a mark over a head must keep clear of: small map, lines and list at the left edge, with half a mark of room
/// around them. A mate behind it has his mark on the ring. `left` = where the small map begins.
fn panel(left: f32, mates: usize) -> R {
    const HALF_A_MARK: f32 = 56.0;
    const MARK_ABOVE: f32 = 34.0;
    let foot = LIST_TOP + mates as f32 * (ROW + ROW_GAP);
    r(0.0, 0.0, left + LIST_WIDTH + HALF_A_MARK, foot + MARK_ABOVE)
}

/// What the list says beside the name.
fn words(mate: &MateHud, me: Vec2) -> String {
    match mate.state {
        MateState::Up => metres(me, flat(mate.pos)),
        MateState::Down { .. } => "Down".into(),
        MateState::Reviving { .. } => "Getting up".into(),
        MateState::Out => "Out".into(),
        MateState::Away => "Connection lost".into(),
    }
}

/// Makes `t` smaller until `text` fits into `room`, but never below 70 %.
fn fitted(p: &Painter, mut t: T, text: &str, room: f32) -> T {
    let wide = p.tw(t, text);
    if wide > room {
        t.size *= (room / wide).max(0.7);
    }
    t
}

/// Width of a stake and the gap to the next one, for a height.
fn stake_size(height: f32) -> (f32, f32) {
    (height * 0.23, height * 0.16)
}

/// The stakes of a place around the point `c`.
fn stakes(p: &mut Painter, c: Vec2, place: u8, height: f32, colour: Col) {
    let (width, gap) = stake_size(height);
    let count = place as usize % PLACES + 1;
    let all = count as f32 * (width + gap) - gap;
    p.stakes(c.x - all * 0.5, c.y + height * 0.5, count, width, gap, height, colour);
}

impl Ui {
    /// Moves the bars of the mates; once a frame, whatever screen is up.
    pub(crate) fn track_team(&mut self, cx: &Cx) {
        for mate in &cx.h.team {
            let bar = &mut self.mates[mate.place as usize % PLACES];
            // the first picture of a mate: his bar stands at once
            if bar.goal == 0.0 && bar.v == 0.0 {
                bar.snap(mate.health);
            }
            bar.update(mate.health, cx.dt);
            if self.still {
                bar.rest();
            }
        }
    }

    /// The list under the small map.
    pub(crate) fn team_list(&self, cx: &mut Cx) {
        let area = r(hud::sides(cx).0, LIST_TOP, LIST_WIDTH, ROW);
        for (i, mate) in cx.h.team.iter().enumerate() {
            let q = area.mv(0.0, i as f32 * (ROW + ROW_GAP));
            let field = fade(pal::INK, 0.66);
            cx.p.shape(q, Bx { cut: 9.0, top: field, bot: field, ..Bx::S });
            self.mate_row(cx, q, mate);
        }
    }

    /// One mate: stakes, name, how far or what is wrong, and his bars. Also used beside the big map.
    pub(crate) fn mate_row(&self, cx: &mut Cx, q: R, mate: &MateHud) {
        const BARS: f32 = 42.0;
        const STAKES: f32 = 17.0;
        let before = cx.p.alpha;
        if matches!(mate.state, MateState::Out | MateState::Away) {
            cx.p.alpha *= 0.55;
        }
        let me = flat(cx.h.player_pos);
        let (width, gap) = stake_size(STAKES);
        let count = mate.place as usize % PLACES + 1;
        cx.p.stakes(q.x + 11.0, q.cy() + STAKES * 0.5, count, width, gap, STAKES, mate_colour(cx.h, mate.place));
        let hurt = matches!(mate.state, MateState::Down { .. });
        let side = T::label(14.5).right().col(if hurt { hex(0xFF8A6C) } else { pal::DIM });
        let words = words(mate, me);
        let right = q.r() - 11.0;
        cx.p.textc(side, right, q.y + 13.0, &words);
        let room = right - cx.p.tw(side, &words) - 8.0 - (q.x + BARS);
        let name = fitted(&cx.p, T::label(17.0).col(pal::CHALK), &mate.name, room);
        cx.p.textc(name, q.x + BARS, q.y + 13.0, &mate.name);
        let bars = r(q.x + BARS, q.y + 24.0, right - q.x - BARS, 8.0);
        match mate.state {
            MateState::Up | MateState::Away => self.mate_bars(cx, bars, mate),
            MateState::Down { left } => bar(&mut cx.p, bars, left, pal::CORAL),
            MateState::Reviving { done } => bar(&mut cx.p, bars, done, pal::AMBER),
            MateState::Out => cx.p.rect(r(bars.x, bars.cy(), bars.w, 1.2), 0.0, fade(pal::TEXT, 0.3)),
        }
        cx.p.alpha = before;
    }

    /// Shield as a thin line above the health; what a hit took stays lit for a moment.
    fn mate_bars(&self, cx: &mut Cx, q: R, mate: &MateHud) {
        let health = &self.mates[mate.place as usize % PLACES];
        let low = r(q.x, q.y + 3.5, q.w, q.h - 3.5);
        cx.p.rect(low, 0.0, fade(pal::DEEP, 0.75));
        cx.p.rect(r(low.x, low.y, low.w * share(health.trail), low.h), 0.0, fade(pal::CHALK, 0.8));
        let colour = if health.goal < WEAK { pal::CORAL } else { pal::HEALTH };
        cx.p.rect(r(low.x, low.y, low.w * share(health.v), low.h), 0.0, colour);
        if mate.shield > 0.5 {
            cx.p.rect(r(q.x, q.y, q.w * share(mate.shield), 2.5), 0.0, pal::SHIELD);
        }
    }

    /// Marks over the heads, also through walls. Whoever is outside the picture has his mark on a ring around
    /// the middle, on the side where he is.
    pub(crate) fn team_heads(&mut self, cx: &mut Cx) {
        let h = cx.h;
        let middle = vec2(cx.w, cx.hh) * 0.5;
        let frame = r(0.0, 0.0, cx.w, cx.hh);
        let panel = panel(hud::sides(cx).0, h.team.len());
        let mut beside = [(0.0, 0); PLACES];
        let mut count = 0;
        let mut tags: Vec<Vec2> = Vec::with_capacity(PLACES);
        for (index, mate) in h.team.iter().take(PLACES).enumerate().filter(|(_, mate)| !out(mate)) {
            let seen = h.cam.project(mate.pos + Vec3::Y * OVER_HEAD, h.size).map(|p| vec2(p.x, p.y) / cx.p.u);
            let Some(at) = seen.filter(|p| frame.has(*p) && !panel.has(*p)) else {
                let turn = bearing(flat(h.player_pos), flat(mate.pos)) - heading(h.yaw);
                beside[count] = (turn, index);
                count += 1;
                continue;
            };
            let down = matches!(mate.state, MateState::Down { .. });
            // nothing may hide what the player aims at
            let clear = ((at - middle).length() / AIM_ROOM).clamp(0.25, 1.0);
            let at = above(&tags, at);
            tags.push(at);
            let before = cx.p.alpha;
            cx.p.alpha *= if down { 1.0 } else { clear * (1.0 - 0.8 * h.scope.clamp(0.0, 1.0)) };
            self.head_mark(cx, at, mate, down, true);
            cx.p.alpha = before;
        }
        let beside = &mut beside[..count];
        apart(beside);
        for (turn, index) in beside.iter() {
            self.ring_mark(cx, middle, *turn, &h.team[*index]);
        }
    }

    /// A mate outside the picture: a small disc with his stakes and an arrow towards him; in words when he is down.
    fn ring_mark(&self, cx: &mut Cx, middle: Vec2, turn: f32, mate: &MateHud) {
        let way = on_dial(turn);
        let at = middle + way * RING;
        if matches!(mate.state, MateState::Down { .. }) {
            self.head_mark(cx, at, mate, true, false);
            return;
        }
        let before = cx.p.alpha;
        cx.p.alpha *= 1.0 - cx.h.scope.clamp(0.0, 1.0);
        let across = vec2(-way.y, way.x);
        let tip = at + way * 21.0;
        let arrow = |grow: f32| {
            let foot = at + way * (12.0 - grow);
            [tip + way * grow * 1.4, foot + across * (7.0 + grow), foot - across * (7.0 + grow)]
        };
        cx.p.poly(&arrow(1.6), fade(pal::DEEP, 0.8));
        cx.p.poly(&arrow(0.0), mate_colour(cx.h, mate.place));
        self.mate_disc(cx, at, mate, 0.86);
        cx.p.alpha = before;
    }

    /// The tag with its point at `at`; `ahead` = false: it stands at the edge and has no point.
    fn head_mark(&self, cx: &mut Cx, at: Vec2, mate: &MateHud, down: bool, ahead: bool) {
        let h = cx.h;
        let far = (mate.pos - h.player_pos).length();
        let k = if ahead && !down { size_at(far) } else { 1.0 };
        let height = 23.0 * k;
        let text = match mate.state {
            MateState::Down { .. } => format!("Down, {}", metres(flat(h.player_pos), flat(mate.pos))),
            MateState::Reviving { .. } => "Getting up".into(),
            _ if far < NAME_WITHIN => mate.name.clone(),
            _ => metres(flat(h.player_pos), flat(mate.pos)),
        };
        let style = T::label(15.5 * k).col(pal::CHALK);
        let mark = (12.0 + 6.5 * (mate.place as f32 + 1.0)) * k;
        let width = mark + cx.p.tw(style, &text) + 17.0 * k;
        let q = r(at.x - width * 0.5, at.y - 7.0 - height, width, height);
        let colour = mate_colour(cx.h, mate.place);
        let field = if down { mix(hex(0x6A2433), pal::CORAL_D, self.pulse(h.time, 1.0)) } else { pal::INK };
        let field = fade(field, if down { 0.95 } else { 0.74 });
        cx.p.shape(q, Bx { cut: 7.0 * k, top: field, bot: field, ..Bx::S });
        cx.p.rect(r(q.x, q.b() - 2.0, q.w, 2.0), 0.0, colour);
        if ahead {
            cx.p.poly(&[vec2(at.x - 5.0, q.b()), vec2(at.x + 5.0, q.b()), vec2(at.x, q.b() + 6.0)], colour);
        }
        let ink = if down { pal::CHALK } else { colour };
        stakes(&mut cx.p, vec2(q.x + 6.0 * k + mark * 0.5, q.cy() - 1.0), mate.place, 13.0 * k, ink);
        cx.p.textc(style, q.x + mark + 6.0 * k, q.cy() - 1.0, &text);
        downed::strength_on_tag(&mut cx.p, q, mate.state);
    }

    /// A mate on a map: a disc with his stakes. `size` 1 is that of the big map.
    pub(crate) fn mate_disc(&self, cx: &mut Cx, at: Vec2, mate: &MateHud, size: f32) {
        let colour = mate_colour(cx.h, mate.place);
        if matches!(mate.state, MateState::Down { .. }) {
            let beat = self.pulse(cx.h.time, 1.0);
            cx.p.disc(at, (16.0 + 4.0 * beat) * size, 2.6 * size, 0.0, fade(pal::CORAL, 1.0 - 0.5 * beat));
        }
        cx.p.disc(at, 13.5 * size, 0.0, 5.0 * size, fade(pal::DEEP, 0.55));
        cx.p.disc(at, 12.0 * size, 0.0, 0.0, pal::INK);
        cx.p.disc(at, 12.0 * size, 2.0 * size, 0.0, colour);
        stakes(&mut cx.p, at, mate.place, 11.0 * size, colour);
    }

    /// Mates and the places they marked, on the big map. `to` turns metres into places on the screen.
    pub(crate) fn team_on_chart(&self, cx: &mut Cx, to: impl Fn(Vec2) -> Vec2) {
        let h = cx.h;
        for mate in h.team.iter().filter(|mate| !out(mate)) {
            if let Some(marker) = mate.marker {
                let p = to(marker);
                cx.p.disc(p, 6.0, 2.2, 0.0, mate_colour(cx.h, mate.place));
                cx.p.icon_w(Icon::Pin, p - vec2(0.0, 14.0), 31.0, mate_colour(cx.h, mate.place));
                stakes(&mut cx.p, p + vec2(18.0, -16.0), mate.place, 12.0, mate_colour(cx.h, mate.place));
            }
            self.mate_disc(cx, to(flat(mate.pos)), mate, 1.0);
        }
    }

    /// Mates on the small map around `middle`; whoever is farther than `reach` stands at its edge.
    pub(crate) fn team_on_minimap(&self, cx: &mut Cx, middle: Vec2, reach: f32, to: impl Fn(Vec2) -> Vec2) {
        let h = cx.h;
        for mate in h.team.iter().filter(|mate| !out(mate)) {
            let run = to(flat(mate.pos)) - middle;
            let far = run.abs().max_element() / reach;
            self.mate_disc(cx, middle + run / far.max(1.0), mate, if far > 1.0 { 0.62 } else { 0.72 });
        }
    }

    /// The team beside the big map, from `y` down. Draws nothing if it does not fit above `bottom`.
    pub(crate) fn team_notes(&self, cx: &mut Cx, x: f32, y: f32, width: f32, bottom: f32) {
        let team = &cx.h.team;
        if team.is_empty() || y + 26.0 + team.len() as f32 * (ROW + ROW_GAP) > bottom {
            return;
        }
        cx.p.textc(T::label(17.0).col(pal::TEXT), x, y, "Your team");
        for (i, mate) in team.iter().enumerate() {
            self.mate_row(cx, r(x - 11.0, y + 18.0 + i as f32 * (ROW + ROW_GAP), width + 22.0, ROW), mate);
        }
    }
}

/// Moves a tag up until it stands above those already there; the closer they are, the more, so nothing jumps.
fn above(tags: &[Vec2], at: Vec2) -> Vec2 {
    const WIDTH: f32 = 76.0;
    const HEIGHT: f32 = 27.0;
    const SOFT: f32 = 14.0;
    let mut at = at;
    for _ in tags {
        for tag in tags {
            let beside = unit((WIDTH - (tag.x - at.x).abs()) / SOFT);
            let over = HEIGHT - (tag.y - at.y);
            if beside > 0.0 && over > 0.0 && over < 2.0 * HEIGHT {
                at.y -= over * beside;
            }
        }
    }
    at
}

/// 0..100 as a part of a bar.
fn share(value: f32) -> f32 {
    unit(value / 100.0)
}

/// Into 0..1. Unlike `clamp`, it turns a value that is no number into 0.
#[allow(clippy::manual_clamp)]
fn unit(value: f32) -> f32 {
    value.max(0.0).min(1.0)
}

fn bar(p: &mut Painter, q: R, part: f32, colour: Col) {
    p.rect(q, 0.0, fade(pal::DEEP, 0.75));
    p.rect(r(q.x, q.y, q.w * unit(part), q.h), 0.0, colour);
}

/// Mates on the tape under the small map. `at` turns a bearing into a place on it, `tape` keeps them inside.
pub(crate) fn team_on_tape(cx: &mut Cx, tape: R, at: impl Fn(f32) -> f32) {
    /// room for the sign of the safe circle, which waits at the ends
    const BESIDE: f32 = 24.0;
    let h = cx.h;
    for mate in h.team.iter().filter(|mate| !out(mate)) {
        let run = flat(mate.pos) - flat(h.player_pos);
        if run.length() < 4.0 {
            continue;
        }
        let x = at(bearing(Vec2::ZERO, run));
        let inside = x.clamp(tape.x + BESIDE, tape.r() - BESIDE);
        // one who is down stays on the tape, the others leave it at its ends
        if x != inside && !matches!(mate.state, MateState::Down { .. }) {
            continue;
        }
        stakes(&mut cx.p, vec2(inside, tape.y + 7.0), mate.place, 10.0, mate_colour(cx.h, mate.place));
    }
}

/// Mates on the rim of the rose, smaller than the player's own marker.
pub(crate) fn team_on_rose(cx: &mut Cx, middle: Vec2) {
    let h = cx.h;
    for mate in h.team.iter().filter(|mate| !out(mate)) {
        let turn = bearing(flat(h.player_pos), flat(mate.pos));
        pointer(&mut cx.p, middle, turn, 0.72, mate_colour(cx.h, mate.place));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mate(place: u8, state: MateState, pos: Vec3) -> MateHud {
        MateHud { name: "Rook".into(), place, health: 80.0, shield: 50.0, state, pos, ..Default::default() }
    }

    #[test]
    fn far_mates_beside_each_other_keep_their_tags_apart() {
        let mut tags: Vec<Vec2> = vec![];
        for at in [vec2(1100.0, 310.0), vec2(1108.0, 322.0), vec2(1130.0, 330.0)] {
            tags.push(above(&tags, at));
        }
        for (i, a) in tags.iter().enumerate() {
            assert!(tags[..i].iter().all(|b| (a.y - b.y).abs() >= 26.9), "{tags:?}");
        }
        assert_eq!(above(&tags, vec2(700.0, 310.0)), vec2(700.0, 310.0), "far away nothing moves");
    }

    #[test]
    fn every_place_has_its_own_colour_and_strange_numbers_do_no_harm() {
        let own = HudState::default();
        for a in 0..PLACES as u8 {
            for b in 0..a {
                assert_ne!(mate_colour(&own, a), mate_colour(&own, b));
            }
        }
        assert_eq!(mate_colour(&own, 255), mate_colour(&own, 3));
    }

    #[test]
    fn one_colour_for_all_is_the_chosen_one() {
        for chosen in 1..=PLACES as u8 {
            let mut state = HudState::default();
            state.settings.mate_colour = chosen;
            for place in 0..PLACES as u8 {
                assert_eq!(mate_colour(&state, place), PLACE_COLOURS[chosen as usize - 1]);
            }
        }
    }

    #[test]
    fn the_list_says_what_is_wrong() {
        let at = |state| words(&mate(1, state, vec3(30.0, 5.0, 40.0)), Vec2::ZERO);
        assert_eq!(at(MateState::Up), "50 m");
        assert_eq!(at(MateState::Down { left: 0.4 }), "Down");
        assert_eq!(at(MateState::Out), "Out");
        assert_eq!(at(MateState::Away), "Connection lost");
    }

    /// Draws the match with this team and returns how many figures the picture needs.
    fn quads(team: Vec<MateHud>, screen: Screen) -> usize {
        let (mut ui, _) = Ui::new();
        let mut list = UiDrawList::default();
        let size = vec2(2560.0, 1664.0);
        let state = HudState { screen, size, scale: 2.0, dt: 1.0 / 60.0, health: 100.0, team, ..Default::default() };
        for _ in 0..30 {
            ui.frame(&state, &mut list);
        }
        assert!(list.verts.iter().all(|v| v.pos.iter().all(|c| c.is_finite())), "a place that is no number");
        list.verts.len()
    }

    #[test]
    fn mates_show_in_the_match_and_on_the_map_until_they_are_out() {
        let ahead = vec3(0.0, 0.0, -20.0);
        for screen in [Screen::Playing, Screen::Map] {
            let alone = quads(vec![], screen);
            let gone = quads(vec![mate(1, MateState::Out, ahead)], screen);
            let up = quads(vec![mate(1, MateState::Up, ahead)], screen);
            let down = quads(vec![mate(1, MateState::Down { left: 0.5 }, ahead)], screen);
            assert!(alone < gone && gone < up, "{screen:?}: {alone} {gone} {up}");
            assert!(down > gone, "{screen:?}: {down} {gone}");
        }
    }

    #[test]
    fn a_mate_behind_the_player_is_shown_on_the_ring() {
        let behind = vec3(0.0, 0.0, 60.0);
        let gone = quads(vec![mate(2, MateState::Out, behind)], Screen::Playing);
        let up = quads(vec![mate(2, MateState::Up, behind)], Screen::Playing);
        let down = quads(vec![mate(2, MateState::Down { left: 0.5 }, behind)], Screen::Playing);
        assert!(up > gone && down > gone, "{gone} {up} {down}");
        let turn = bearing(Vec2::ZERO, flat(behind)) - heading(0.0);
        assert!(on_dial(turn).y > 0.99, "behind is at the lower edge");
    }

    #[test]
    fn no_mark_slides_under_the_list() {
        let panel = panel(24.0, 3);
        assert!(panel.has(vec2(230.0, 400.0)) && panel.has(vec2(270.0, 300.0)));
        assert!(!panel.has(vec2(300.0, 400.0)) && !panel.has(vec2(230.0, 500.0)));
        // the ring itself never touches it, not even on the narrowest screen
        assert!(640.0 - RING.x - 20.0 > 24.0 + LIST_WIDTH);
    }

    #[test]
    fn marks_on_the_ring_never_cover_each_other() {
        // three close together straight behind, on both sides of the place where the angle jumps
        for start in [[3.10, -3.12, 3.13], [1.0, 1.0, 1.0], [-1.6, -1.5, 2.0]] {
            let mut marks = [(start[0], 0), (start[1], 1), (start[2], 2)];
            apart(&mut marks);
            for pair in marks.windows(2) {
                assert!(pair[1].0 - pair[0].0 > RING_GAP * 0.93, "{start:?}: {marks:?}");
            }
        }
    }

    #[test]
    fn far_marks_are_smaller_but_can_be_read() {
        assert_eq!((size_at(3.0), size_at(500.0)), (1.0, SMALLEST));
        assert!(size_at(30.0) < 1.0 && size_at(30.0) > size_at(60.0));
    }

    #[test]
    fn a_team_without_numbers_that_make_sense_does_no_harm() {
        let mut odd = mate(9, MateState::Down { left: f32::NAN }, vec3(0.0, 0.0, 0.0));
        odd.health = -5.0;
        odd.marker = Some(vec2(1e6, -1e6));
        quads(vec![odd], Screen::Playing);
    }
}
