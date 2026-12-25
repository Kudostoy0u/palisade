//! In-match HUD.
use crate::{draw::*, icons::Icon, motion::*, *};
use std::f32::consts::{PI, TAU};

mod aim;
mod edges;
mod news;
mod prompts;
mod state;

pub(crate) fn clock(s: f32) -> String { let s = if s.is_finite() { s.max(0.0).ceil() as u32 } else { 0 }; format!("{}:{:02}", s / 60, s % 60) }
pub(crate) fn rar(r: Option<Rarity>) -> Col { r.map_or(hex(0x8A97A6), |r| { let c = r.color(); [c[0], c[1], c[2], 255] }) }
/// The same colour for words: a third nearer to the text's cream, so that every rarity reads on ink and navy (4.5 to 1 and more).
pub(crate) fn rar_word(r: Option<Rarity>) -> Col { mix(rar(r), pal::TEXT, WORD_CREAM) }
const WORD_CREAM: f32 = 0.30;
pub(crate) fn rar_name(r: Rarity) -> &'static str { ["Common", "Uncommon", "Rare", "Epic", "Legendary"][(r as usize).min(4)] }
pub(crate) fn res_icon(i: usize) -> Icon { [Icon::Wood, Icon::Brick, Icon::Metal][i.min(2)] }
/// Chart square, A1 (north-west) to H8.
pub(crate) fn grid_ref(p: Vec2) -> String { let f = |v: f32| (((v + WORLD_HALF) / (WORLD_HALF * 0.25)).floor().clamp(0.0, 7.0)) as u8; format!("{} {}", (b'A' + f(p.x)) as char, f(p.y) + 1) }
/// Short instruction under the crosshair.
#[derive(Clone, PartialEq, Debug)] pub(crate) struct Hint { pub key: String, pub text: String, pub bad: bool }
/// Left and right edges the HUD hangs from: ultrawide windows keep it within reach of the eye.
pub(crate) fn sides(cx: &Cx) -> (f32, f32) { let m = (cx.w - cx.w.min(cx.hh * 2.1)) * 0.5; ((m + 24.0).max(cx.s[0] + 16.0), (cx.w - m - 24.0).min(cx.w - cx.s[2] - 16.0)) }
pub(crate) fn swaps(p: &WorldPrompt) -> bool { p.item.is_some() && p.sub.to_ascii_lowercase().contains("swap") }

/// Where the progress plank stands: 72 % of the height, or just above the line of the captions when they are switched on.
fn progress_y(cx: &Cx) -> f32 { if cx.h.settings.captions { cx.hh * 0.68 } else { cx.hh * 0.72 } }

impl Ui {

    pub(crate) fn hud(&mut self, cx: &mut Cx) {
        let h = cx.h; let inv = h.screen == Screen::Inventory; let playing = h.screen == Screen::Playing; let k = if inv { 1.0 } else { ease(self.screen_t / SLOW) }; let sv = cx.p.alpha; let end = ease(self.an.end_k); let lost = h.ending.as_ref().is_some_and(|e| !e.won); let won = h.ending.as_ref().is_some_and(|e| e.won);
        self.vignettes(cx); if playing { self.edit_cells(cx); self.strengths(cx); let hits = cx.p.out.verts.len(); self.numbers(cx); if h.scope > 0.01 { crate::scope::hit_to_centre(cx, hits); self.scope(cx) } self.finds(cx); self.loot_mark(cx); self.tackle(cx); self.cockpit(cx); self.gun_sight(cx); self.wheel_alarm(cx); self.cost(cx); self.blows(cx); self.sound_marks(cx); self.captions(cx); if h.ending.is_none() { self.team_heads(cx) } let busy = self.hands_full(); if h.ending.is_none() && !busy { self.crosshair(cx) } if h.edit.is_none() && !won && !busy { self.prompt(cx) } self.progress(cx); if !busy { self.hint(cx); self.lesson(cx) } self.downed(cx); if !lost { self.danger(cx) } }
        // the instruments leave first when the match is decided
        if end < 0.99 { cx.p.alpha = sv * k * (1.0 - end); self.minimap(cx); self.team_list(cx) } cx.p.alpha = sv * k * if won { 1.0 - end } else { 1.0 }; self.feed(cx); cx.p.alpha = sv * k * (1.0 - self.down_k()); if !inv { self.bottom(cx, end, h.ending.is_some() && (h.spectating.is_none() || won)) } cx.p.alpha = sv * k; if !inv && !lost && !won { self.spectate(cx) } if playing { if h.ending.is_none() { self.banners(cx) } else if lost { self.ending_live(cx) } else { self.ending_won(cx) } self.altitude(cx); self.legend(cx); self.earned(cx) } cx.p.alpha = sv;
    }












}
/// What the big number says: a belt counts together with the bag that feeds it.
fn rounds(h: &HudState) -> u32 { let belt = (h.selected as usize).checked_sub(1).and_then(|i| h.slots.get(i)).and_then(|v| v.item).is_some_and(|i| i.def().belt); h.mag + if belt { h.reserve } else { 0 } }
pub(crate) fn squall_moving(h: &HudState) -> bool { h.storm_label.to_ascii_lowercase().contains("moving") }
/// Rarity as a count of little stakes, so it does not rest on colour alone. `bot` is their foot; returns the width.
pub(crate) fn pips(p: &mut Painter, x: f32, bot: f32, rr: Option<Rarity>) -> f32 { let Some(v) = rr else { return 0.0 }; let c = mix(rar(rr), pal::TEXT, 0.35); p.stakes(x, bot, v as usize + 1, 2.6, 2.4, 9.0, c); pips_w(rr) }
pub(crate) fn pips_w(r: Option<Rarity>) -> f32 { r.map_or(0.0, |v| (v as usize + 1) as f32 * 5.0) }
pub(crate) const PIECE_ICON: [Icon; 4] = [Icon::Wall, Icon::Floor, Icon::Ramp, Icon::Pyramid];
