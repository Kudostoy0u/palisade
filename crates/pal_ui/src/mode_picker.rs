//! The mode picker beside the play button: one field per team size, each with as many stakes as people,
//! and below it Build or No Build. The whole picker is one dark plank with one clipped corner; the chosen
//! field is lighter and stands on a coral foot, as the slot in hand does.
use crate::draw::*;
use crate::{Cx, Ui};
use pal_core::{HomeAct, TeamSize, UiAction};

/// Width and height in design units; the switch hangs below with a gap.
pub(crate) const WIDTH: f32 = 224.0;
pub(crate) const SWITCH_GAP: f32 = 8.0;
pub(crate) const SWITCH_HEIGHT: f32 = 34.0;

/// Controls, see `Ui::hit`: 40 to 43 are the sizes, 44 Build, 45 No Build.
const SIZE_ID: u32 = 40;
const BUILD_ID: u32 = 44;
const NO_BUILD_ID: u32 = 45;

const CLIPPED: f32 = 22.0;
const CHOSEN_FOOT: f32 = 4.0;
const STAKE_WIDTH: f32 = 6.0;
const STAKE_GAP: f32 = 4.0;
const STAKE_HEIGHT: f32 = 30.0;
const CHOSEN: Col = hex(0x435C8C);
const HOVERED: Col = hex(0x2C3E66);

/// How a field looks: chosen or not, and how far the pointer or the keys have lit it (0 to 1).
fn field_colour(chosen: bool, lit: f32) -> Col {
    if chosen {
        CHOSEN
    } else {
        mix(fade(pal::INK, 0.88), HOVERED, lit)
    }
}

impl Ui {
    /// The four team sizes in `area`, and the switch below it when there is something to choose.
    pub(crate) fn mode_picker(&mut self, cx: &mut Cx, area: R) {
        if !cx.h.home.team_choice {
            return;
        }
        cx.p.shadow_cut(area, 14.0, 0.28, CLIPPED, Cut::Tr);
        let width = area.w / TeamSize::ALL.len() as f32;
        for (index, size) in TeamSize::ALL.into_iter().enumerate() {
            let field = r(area.x + index as f32 * width, area.y, width, area.h);
            self.size_field(cx, size, field, index + 1 == TeamSize::ALL.len());
        }
        if cx.h.home.build_choice {
            let y = area.b() + SWITCH_GAP;
            let half = area.w * 0.5;
            self.build_field(cx, BUILD_ID, r(area.x, y, half, SWITCH_HEIGHT), true);
            self.build_field(cx, NO_BUILD_ID, r(area.x + half, y, half, SWITCH_HEIGHT), false);
        }
    }

    fn size_field(&mut self, cx: &mut Cx, size: TeamSize, field: R, last: bool) {
        let chosen = cx.h.home.mode.team == size;
        let (lit, pressed) = self.hit(cx, SIZE_ID + size as u32, field);
        if pressed && !chosen {
            cx.act.push(UiAction::Home(HomeAct::Team(size)));
        }
        let colour = field_colour(chosen, lit);
        let cut = if last { CLIPPED } else { 0.0 };
        cx.p.shape(field, Bx { cut, top: colour, bot: colour, ..Bx::S });
        if chosen {
            cx.p.rect(r(field.x, field.b() - CHOSEN_FOOT, field.w, CHOSEN_FOOT), 0.0, pal::CORAL);
        }
        let people = size.people();
        let row = people as f32 * (STAKE_WIDTH + STAKE_GAP) - STAKE_GAP;
        let ink = if chosen { pal::CORAL } else { fade(pal::TEXT, 0.72 + 0.28 * lit) };
        let foot = field.y + field.h * 0.52;
        cx.p.stakes(field.cx() - row * 0.5, foot, people, STAKE_WIDTH, STAKE_GAP, STAKE_HEIGHT, ink);
        let word = if chosen { pal::CHALK } else { fade(pal::TEXT, 0.80 + 0.20 * lit) };
        cx.p.textc(T::label(18.0).mid().col(word), field.cx(), field.y + field.h * 0.73, size.name());
    }

    fn build_field(&mut self, cx: &mut Cx, id: u32, field: R, build: bool) {
        let chosen = cx.h.home.mode.build == build;
        let (lit, pressed) = self.hit(cx, id, field);
        if pressed && !chosen {
            cx.act.push(UiAction::Home(HomeAct::Build(build)));
        }
        let colour = field_colour(chosen, lit);
        let cut = if build { 0.0 } else { SWITCH_HEIGHT * 0.26 };
        cx.p.shape(field, Bx { cut, top: colour, bot: colour, ..Bx::S });
        if chosen {
            cx.p.rect(r(field.x, field.b() - 3.0, field.w, 3.0), 0.0, pal::CORAL);
        }
        let word = if chosen { pal::CHALK } else { fade(pal::TEXT, 0.80 + 0.20 * lit) };
        let label = if build { "Build" } else { "No Build" };
        cx.p.textc(T::label(17.0).mid().col(word), field.cx(), field.cy(), label);
    }
}
