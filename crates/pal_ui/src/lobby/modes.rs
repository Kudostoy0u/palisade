//! The eight modes: four team sizes, with building and without. The same card stands small above the large
//! button of the page Play and large on the page where a mode is chosen.
use super::{heading, shortened, NARROW, SMALL};
use crate::display::{self, Pose, Style};
use crate::draw::*;
use crate::icons::Icon;
use crate::motion::ease;
use crate::{Cx, Ui};
use pal_core::scene::UiTex;
use pal_core::{vec2, HomeAct, ItemKind, LobbyPage, MatchMode, PieceKind, SocialAct, TeamSize, UiAction, Vec2};

const CARD_ID: u32 = 8200;
const BACK_ID: u32 = 8210;

const GAP: f32 = 16.0;
/// Height of the heading, and the tallest a card may be.
const HEAD: f32 = 70.0;
const TALLEST: f32 = 300.0;
/// Width of the part of the map behind a card, as a share of the island.
const CROP: f32 = 0.24;
/// The part of the island behind each mode, in the order of `MatchMode::ALL`.
const PLACES: [(f32, f32); 8] = [
    (0.36, 0.30),
    (0.62, 0.27),
    (0.66, 0.62),
    (0.40, 0.66),
    (0.30, 0.46),
    (0.70, 0.45),
    (0.52, 0.44),
    (0.50, 0.70),
];

fn sentence(mode: MatchMode) -> String {
    let players = mode.team.most_players();
    match mode.team {
        TeamSize::Solo => format!("{players} players, no teams"),
        size => format!("{players} players, teams of {}", size.people()),
    }
}

/// Why a mode cannot be chosen now; None: it can.
fn refusal(cx: &Cx, mode: MatchMode) -> Option<String> {
    let party = cx.h.social.party.as_ref()?;
    if party.playing {
        return Some("Your party is in a match".into());
    }
    if party.leader != party.you {
        let leader = party.mates.get(party.leader as usize).map_or("The leader", |mate| mate.name.as_str());
        return Some(format!("{leader} chooses the mode"));
    }
    (mode.team.people() < party.mates.len()).then(|| format!("{} in the party", party.mates.len()))
}

/// Tells whoever decides: the party when there is one, else the settings of this player.
fn choose(cx: &mut Cx, mode: MatchMode) {
    let acts = if cx.h.social.party.is_some() {
        [UiAction::Social(SocialAct::Mode(mode.team as u8)), UiAction::Social(SocialAct::Build(mode.build))]
    } else {
        [UiAction::Home(HomeAct::Team(mode.team)), UiAction::Home(HomeAct::Build(mode.build))]
    };
    cx.act.extend(acts);
}

impl Ui {
    /// Opens the page where a mode is chosen, for scripts that take a picture of it.
    pub fn open_modes(&mut self) {
        // the change of the page comes first, for it closes the choice
        self.lobby.follow(LobbyPage::Play, 0.0);
        self.lobby.modes = true;
    }

    /// All eight, building above and without building below. `k` = how far the page is open.
    pub(super) fn modes_page(&mut self, cx: &mut Cx, area: R, k: f32) {
        cx.p.vgrad(r(0.0, 0.0, cx.w, cx.hh), fade(hex(0x0C1428), 0.70), fade(hex(0x0C1428), 0.86));
        heading(self, cx, area.x, area.y + 40.0, 30.0, "CHOOSE A MODE");
        let back = r(area.r() - 110.0, area.y + 10.0, 110.0, 38.0);
        if self.lobby_button(cx, BACK_ID, back, "Back", false) {
            self.lobby.modes = false;
        }
        let columns = TeamSize::ALL.len() as f32;
        let wide = (area.w - GAP * (columns - 1.0)) / columns;
        let tall = ((area.h - HEAD - GAP) * 0.5).min(TALLEST);
        for (index, mode) in MatchMode::ALL.into_iter().enumerate() {
            let column = mode.team as usize as f32;
            let row = if mode.build { 0.0 } else { 1.0 };
            let late = if self.still { 0.0 } else { 26.0 * (1.0 - ease(k * 1.6 - 0.1 * column)) };
            let (x, y) = (column * (wide + GAP), HEAD + row * (tall + GAP) + late);
            let place = r(area.x + x, area.y + y, wide, tall);
            let refused = refusal(cx, mode);
            let id = CARD_ID + index as u32;
            // a locked card answers a press as well, with a sound and nothing else
            let (lit, pressed) = self.hit(cx, id, place);
            let clicked = pressed && refused.is_none();
            self.refused |= pressed && refused.is_some();
            let lit = if refused.is_none() { lit } else { 0.0 };
            let solid = cx.p.alpha;
            cx.p.alpha = solid * if refused.is_some() { 0.50 } else { 1.0 };
            let up = if self.still { 0.0 } else { 5.0 * lit - 2.0 * self.pressed(id) };
            card(self, cx, place.mv(0.0, -up), mode, lit, false);
            // the chosen card has its check mark there, a locked one its reason
            if !mode.build && refused.is_none() && cx.h.home.mode != mode {
                tag(cx, place.x + 16.0, place.y - up + 26.0, "New", pal::CHALK);
            }
            cx.p.alpha = solid;
            if let Some(words) = refused {
                let style = T::label(17.0).mid().col(pal::AMBER).world();
                let (style, text) = shortened(&cx.p, style, &words, wide - 24.0);
                cx.p.textc(style, place.cx(), place.y + 24.0, &text);
            }
            if clicked {
                if cx.h.home.mode != mode {
                    choose(cx, mode);
                }
                self.lobby.modes = false;
            }
        }
    }
}

/// One mode as a card: a piece of the island, what the mode is played with, its name and size.
/// `small` = the card above the large button.
pub(super) fn card(ui: &Ui, cx: &mut Cx, area: R, mode: MatchMode, lit: f32, small: bool) {
    let cut = if small { 20.0 } else { 30.0 };
    let index = MatchMode::ALL.iter().position(|other| *other == mode).unwrap_or(0);
    let (x, y) = PLACES[index % PLACES.len()];
    cx.p.shadow_cut(area, 20.0, 0.40, cut, Cut::Tr);
    let half = CROP * 0.5 * if ui.still { 1.0 } else { 1.0 - 0.07 * lit };
    let part = vec2(half, half * area.h / area.w);
    cx.p.image_rot(UiTex::Map, area, vec2(x, y), part, 0.0, pal::WHITE, 1.0, cut, Cut::Tr);
    cx.p.set_clip(Some((area, 1.0, cut, Cut::Tr)));
    let ink = hex(0x101A33);
    if small {
        cx.p.hgrad(area, fade(ink, 0.94), fade(ink, 0.30));
    } else {
        cx.p.vgrad(area, fade(ink, 0.10), fade(ink, 0.96));
        cx.p.vgrad(r(area.x, area.y + area.h * 0.45, area.w, area.h * 0.55), fade(ink, 0.0), fade(ink, 0.70));
    }
    let light = if mode.build { pal::AMBER } else { pal::AQUA };
    let thing = if small {
        vec2(area.r() - area.w * 0.19, area.cy() - 10.0)
    } else {
        vec2(area.cx(), area.y + area.h * 0.36)
    };
    let size = if small { 66.0 } else { area.h * 0.52 };
    // on the small card the rifle needs more room to be as large as the wood
    let (thing, size) = if small && !mode.build { (thing - vec2(area.w * 0.04, 0.0), size * 1.25) } else { (thing, size) };
    cx.p.disc(thing, size * 0.30, 0.0, size * 0.75, fade(light, 0.30 + 0.16 * lit));
    played_with(cx, mode.build, thing, size * if ui.still { 1.0 } else { 1.0 + 0.06 * lit });
    if small {
        // a dark foot for the word "Change"
        let foot = area.h * 0.42;
        cx.p.vgrad(r(area.x, area.b() - foot, area.w, foot), fade(ink, 0.0), fade(ink, 0.85));
    }
    cx.p.set_clip(None);
    cx.p.rect(r(area.x, area.y, area.w - cut, 1.4), 0.0, fade(pal::WHITE, 0.34 + 0.3 * lit));

    let left = area.x + if small { 16.0 } else { 20.0 };
    let cap = if small { 21.0 } else { 26.0 };
    let base = if small { area.y + 43.0 } else { area.b() - 58.0 };
    let name = mode.team.name().to_uppercase();
    let wide = display::line(&mut cx.p, Style::cream(cap).wear(0.25), left, base, &name, |_| Pose::REST);
    let people = mode.team.people();
    cx.p.stakes(left + wide + 16.0, base, people, cap * 0.20, cap * 0.14, cap, pal::CORAL);
    tag(cx, left, base + 24.0, if mode.build { "Build" } else { "No Build" }, light);
    if !small {
        let (style, text) = shortened(&cx.p, T::ui(SMALL).col(pal::DIM), &sentence(mode), area.w - 122.0);
        cx.p.textc(style.right(), area.r() - 18.0, base + 23.0, &text);
        let chosen = cx.h.home.mode == mode;
        let foot = if chosen { 1.0 } else { lit };
        cx.p.rect(r(area.x, area.b() - 5.0, area.w * foot, 5.0), 0.0, pal::CORAL);
        if chosen {
            let check = r(area.x + 14.0, area.y + 14.0, 28.0, 28.0);
            cx.p.shape(check, Bx { cut: 7.0, top: pal::CORAL, bot: pal::CORAL, ..Bx::S });
            cx.p.icon(Icon::Check, check.c(), 16.0, pal::WHITE);
        }
    }
}

/// The rifle is as dark as the map: it stands before a bright field, as in the slots. How bright, at the middle.
const FIELD: f32 = 0.80;

/// With building: a wall and a ramp of ours. Without: a rifle and nothing to hide behind.
fn played_with(cx: &mut Cx, build: bool, at: Vec2, size: f32) {
    if build {
        cx.p.build_piece(PieceKind::Ramp, 0, at + vec2(size * 0.24, size * 0.10), size * 0.86, pal::WHITE);
        cx.p.build_piece(PieceKind::Wall, 0, at - vec2(size * 0.24, 0.0), size * 0.90, pal::WHITE);
    } else {
        cx.p.disc(at, size * 0.52, 0.0, size * 0.62, fade(mix(pal::AQUA, pal::WHITE, 0.55), FIELD));
        cx.p.item(ItemKind::AssaultRifle, at, size * 1.35, pal::WHITE);
    }
}

/// A short word on a small clipped field in `colour`; `middle` = its height on the screen.
fn tag(cx: &mut Cx, x: f32, middle: f32, words: &str, colour: Col) {
    let style = T::label(NARROW).col(pal::INK);
    let field = r(x, middle - 10.0, cx.p.tw(style, words) + 20.0, 20.0);
    cx.p.shape(field, Bx { cut: 6.0, top: mix(colour, pal::WHITE, 0.20), bot: colour, ..Bx::S });
    cx.p.textc(style, field.x + 8.0, field.cy(), words);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_has_a_place_on_the_island() {
        assert_eq!(PLACES.len(), MatchMode::ALL.len());
        for (x, y) in PLACES {
            assert!(x > CROP * 0.5 && x < 1.0 - CROP * 0.5 && y > 0.15 && y < 0.85);
        }
    }

    #[test]
    fn a_card_says_how_many_play() {
        assert_eq!(sentence(MatchMode { team: TeamSize::Solo, build: true }), "50 players, no teams");
        let trio = MatchMode { team: TeamSize::Trio, build: false };
        assert_eq!(sentence(trio), "48 players, teams of 3");
    }
}
