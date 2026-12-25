//! The two bottom corners. Left: health and shield. Right: item slots on one baseline, with ammo, materials and build pieces on the line above.
//! Restraint is the rule here (docs/POLISH.md, "Slot row"): one colour field per slot, the item is the picture, no outlines, no frames, no ticks.
use crate::{icons::Icon, draw::*, hud::*, motion::*, *};
use std::f32::consts::TAU;

const LEAF_L: Col = hex(0xA6E05E); const LEAF: Col = hex(0x7CC93F); const LEAF_D: Col = hex(0x3F9434);
const CY_L: Col = hex(0xB4F2FC); const CY: Col = hex(0x52CFE8); const CY_D: Col = hex(0x2391B8);
const CO_L: Col = hex(0xFFA88E); const CO: Col = hex(0xFF6B4A); const CO_D: Col = hex(0xC63F28);
const PAPER: Col = hex(0xF7F1E3);
/// Slot edge, the one gap, how much larger the slot in hand is, how far it lifts, its foot.
const SLOT: f32 = 74.0; const GAP: f32 = 6.0; const HELD: f32 = 84.0; const LIFT: f32 = 6.0; const FOOT: f32 = 3.5;
/// Which of the posts of `of` units each `v` reaches into: 0..1.
fn part(v: f32, i: usize, of: f32) -> f32 { ((v - i as f32 * of) / of).clamp(0., 1.) }
/// A material cannot be carried past this (pal_sim BULK_CAP).
const FULL: u32 = 500;
fn hexa(c: Vec2, s: f32) -> [Vec2; 6] { std::array::from_fn(|i| { let a = TAU * (i as f32 + 0.5) / 6.0; c + vec2(a.sin(), -a.cos()) * s }) }
/// The one colour of a slot (docs/POLISH.md, "Slot row", 4).
pub(crate) fn field(v: &SlotView) -> Col { match (v.item, v.rarity) { (Some(ItemKind::Pickaxe), _) => crate::hud::rar(Some(Rarity::Common)), (_, Some(q)) => crate::hud::rar(Some(q)), _ => hex(0x9AA9BD) } }

/// Column widths of the six tiles. They always add up to five small ones and the held one, so the row's ends stay put while one tile shrinks and another grows.
fn columns(raise: &[f32; 6]) -> [f32; 6] { let sum: f32 = raise.iter().map(|v| ease(*v)).sum(); std::array::from_fn(|i| SLOT + (HELD - SLOT) * if sum > 1e-4 { ease(raise[i]) / sum } else { 1.0 / 6.0 }) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn the_next_piece_takes_what_the_game_takes() { assert_eq!(spends(&[10, 0, 50], 0), Some(0)); assert_eq!(spends(&[9, 0, 50], 0), Some(2)); assert_eq!(spends(&[10, 9, 0], 1), Some(0)); assert_eq!(spends(&[9; 3], 2), None) }
    #[test] fn the_price_is_one_number() {
        let c = || Cost { on: true, ..Default::default() }; let res = [15, 0, 0];
        let mut a = c(); assert_eq!(a.price(&res, 0, 10, 10, false, 0.016), (10, false)); assert_eq!(a.price(&res, 0, 10, 10, true, 0.016), (10, false), "a click"); assert_eq!(a.price(&res, 0, 10, 10, true, 0.17), (20, true), "the whole press, and it is too much");
        // the first wall stands and the preview has moved on: the sum of this press stays, also when the material is gone by then
        let mut a = c(); a.price(&[20, 0, 0], 0, 10, 10, false, 0.016); assert_eq!(a.price(&[10, 0, 0], 0, 10, 0, true, 0.2), (20, false)); assert_eq!(a.price(&[0; 3], 0, 10, 0, true, 0.7), (10, true));
        let mut a = Cost::default(); assert_eq!(a.price(&[50, 0, 0], 0, 10, 10, true, 0.2), (20, false), "key already down when the plan comes out");
        let mut a = c(); a.price(&[10, 10, 0], 0, 10, 10, false, 0.016); assert_eq!(a.price(&[10, 10, 0], 0, 10, 10, true, 0.2), (20, false), "the rest is taken from the next material");
    }
    #[test] fn the_row_keeps_its_ends_during_a_change() { let mut a = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0]; for f in 0..40 { for i in 0..6 { step(&mut a[i], i == if f < 5 { 4 } else { 2 }, 0.12, 1.0 / 60.0) } let w: f32 = columns(&a).iter().sum(); assert!((w - 5.0 * SLOT - HELD).abs() < 0.01, "frame {f}: {w}") } }
}
/// The material the next piece really takes: the chosen one, or the next of wood, brick, metal that has enough (pal_sim `next_mat`). None: nothing left to build with.
pub(crate) fn spends(res: &[u32; 3], cur: usize) -> Option<usize> { (0..3).map(|k| (cur + k) % 3).find(|&i| res[i] >= 10) }

/// A plain bar in the finish of the health bar: track, lost part, body with a lit lip and a dark foot, bright front edge. `cols` light, body, dark; `throb` 0..1 warms the empty track.
pub(crate) fn gauge(p: &mut Painter, q: R, v: f32, trail: f32, cols: [Col; 3], throb: f32) {
    let ck = (q.h * 0.42).min(9.0); let v = v.clamp(0.0, 1.0); let fw = q.w * v; let e = fade(mix(pal::DEEP, CO_D, 0.42 * throb), 0.80); p.shadow_cut(q, 7.0, 0.34, ck, Cut::Tr); p.shape(q, Bx { cut: ck, top: e, bot: e, ..Bx::S });
    p.set_clip(Some((q, 0.0, ck, Cut::Tr))); p.vgrad(r(q.x, q.y, q.w, q.h * 0.42), fade([0, 0, 0, 255], 0.50), fade([0, 0, 0, 255], 0.0)); if trail > v { p.rect(r(q.x + fw, q.y, q.w * (trail.min(1.0) - v), q.h), 0.0, fade(hex(0xFFD8C8), 0.82)) }
    p.vgrad(r(q.x, q.y, fw, q.h), mix(cols[0], cols[1], 0.35), cols[1]); let foot = q.h * 0.27; p.rect(r(q.x, q.b() - foot, fw, foot), 0.0, fade(cols[2], 0.55)); p.rect(r(q.x, q.y, fw, 1.4), 0.0, fade(mix(cols[0], pal::WHITE, 0.72), 0.95)); p.set_clip(None);
    if v > 0.004 && v < 0.996 { p.rect(r(q.x + fw - 1.3, q.y - 2.0, 2.6, q.h + 4.0), 0.8, pal::WHITE) }
}

/// One piece of anything.
const PIECE: u32 = 10;
/// A press this short is a click and builds one piece (pal_sim building.rs): the price must not jump for it.
const CLICK: f32 = 0.17;
/// The price below the crosshair: seconds the key is down, the sum and whether it was too much when it went down.
#[derive(Default)] pub(crate) struct Cost { on: bool, t: f32, sum: u32, lacks: bool, roll: Roll, /// what the first piece of this press is made of
    mat: usize }
impl Cost {
    /// What to show, and whether it is more than there is.
    fn price(&mut self, res: &[u32; 3], mat: usize, now: u32, held: u32, hold: bool, dt: f32) -> (u32, bool) {
        let lacks = |n: u32| -> bool { let mut left = *res; for _ in 0..n.div_ceil(PIECE).min(8) { match spends(&left, mat) { Some(i) => left[i] = left[i].saturating_sub(PIECE), None => return true } } false };
        let all = now.saturating_add(held); if hold { self.t += dt } else { self.t = 0.0 } if !hold || !self.on || self.t >= 0.6 { self.sum = all; self.lacks = lacks(all); self.mat = spends(res, mat).unwrap_or(mat).min(2) }
        if !hold || self.t < CLICK { (now, lacks(now) && !hold) } else if self.t < 0.6 { (self.sum, self.lacks) } else { (all, lacks(all)) }
    }
}

impl Ui {
    pub(crate) fn bottom(&mut self, cx: &mut Cx, end: f32, lost: bool) {
        self.wheel_tick(cx);
        let (l, rr) = (30.0 + cx.s[0], cx.w - 28.0 - cx.s[2]); let by = cx.hh - 26.0 - cx.s[3]; let (spec, air) = (ease(self.an.spec_k), ease(self.an.air_k)); let sv = cx.p.alpha; let gone = if lost { end } else { 0.0 }; let mv = if self.still { 0.0 } else { 1.0 };
        cx.p.alpha = sv * (1.0 - gone) * self.foot(cx.h); let from = cx.p.out.verts.len(); self.vitals(cx, l, by); self.bars = from..cx.p.out.verts.len(); self.effects(cx, l + 17.0 + 4.0 * 66.0 + 3.0 * 3.0 + 11.0 + 58.0, by); cx.p.alpha = sv;
        let show = (1.0 - spec) * (1.0 - air) * (1.0 - gone); if show < 0.01 { return } let by = by + (1.0 - show) * 26.0 * mv; let b = ease(self.an.build_k); let hints = self.key_hints; let up = by - HELD - LIFT - FOOT - if hints { 21.0 } else { 9.0 };
        // one wide fall of ink out of the corner keeps cream text readable on snow; it has no edge of its own
        cx.p.alpha = sv * show; cx.p.shape(r(rr - 380.0, by - 130.0, 640.0, 330.0), Bx { rad: 165.0, soft: 320.0, top: fade(pal::DEEP, 0.20), bot: fade(pal::DEEP, 0.27), ..Bx::S });
        let (seat, drive) = (ease(self.wh.k), ease(self.wh.drive)); // the pilot of a plane cannot use them, and they would lie over the tail; whoever drives a car sees them dimmed
        let hide = if self.wh.in_plane() { 1.0 } else { 0.30 };
        cx.p.alpha = sv * show * (1.0 - hide * drive); let x0 = self.slots(cx, rr, by, hints); cx.p.alpha = sv * show * (1.0 - end) * (1.0 - seat); if end < 0.99 && seat < 0.99 && !cx.h.build_off { self.materials(cx, rr, up) } if seat > 0.01 { cx.p.alpha = sv * show * (1.0 - end); self.wheel(cx, rr, up) }
        if b < 0.99 && drive < 0.99 { cx.p.alpha = sv * show * (1.0 - b) * (1.0 - drive); let raised = cx.h.scope; let x = crate::scope::beside_glass(vec2(cx.w, cx.hh), x0, up - 38.0, raised); self.ammo(cx, x, up); if raised < 0.5 { self.held_name(cx, x0, up - 48.0) } } if b > 0.01 && seat < 0.99 { cx.p.alpha = sv * show * b * (1.0 - end) * (1.0 - seat); self.pieces(cx, rr, up - 74.0 + (1.0 - b) * 14.0 * mv, hints) } cx.p.alpha = sv;
    }

    // ---------------------------------------------------------------- health and shield
    /// Four stakes of 25 with cut tops and a thinner row of glass above them, held by one ranging pole. The gaps are the scale.
    fn vitals(&mut self, cx: &mut Cx, x: f32, by: f32) {
        self.track_buffer(cx.h.buffer, cx.dt);
        let low = self.an.low_k; let k = ease(low * 2.2); let pu = if low > 0.01 { self.pulse(cx.h.time, crate::low_health::BEAT) * k } else { 0.0 }; let m = |a, b, w: f32| mix(mix(a, b, k), pal::CHALK, w * pu); let (hi, mid, lo) = (m(LEAF_L, CO_L, 0.4), m(LEAF, CO, 0.25), m(LEAF_D, CO_D, 0.0));
        let a = &self.an; let (ox, cw, gp) = (x + 17.0, 66.0, 3.0); let has = a.sh.goal > 0.5; let up = ease(a.sh.v.max(a.sh.trail).max(a.sh.goal) / 4.0); let (hh, sh, cut): (f32, f32, f32) = (28.0, 4.0 + 9.0 * up, 9.0); let sc = sh.min(5.0); let hy = by - hh; let sy = hy - sh - 4.0; let full = 4.0 * cw + 3.0 * gp; let p = &mut cx.p;
        p.shape(r(x - 60.0, by - 58.0, 440.0, 110.0), Bx { rad: 55.0, soft: 110.0, top: fade(pal::DEEP, 0.16), bot: fade(pal::DEEP, 0.36), ..Bx::S });
        for i in 0..4 { let bx = ox + i as f32 * (cw + gp);
            for (q, c, bar, t, md, d) in [(r(bx, hy, cw, hh), cut, &a.hp, hi, mid, lo), (r(bx, sy, cw, sh), sc, &a.sh, CY_L, CY, CY_D)] {
                let glass = c == sc; let (v, tr, go) = (part(bar.v, i, 25.0), part(bar.trail, i, 25.0), part(bar.goal, i, 25.0)); let ck = c.min(q.h * 0.5); let e = fade(if glass { pal::DEEP } else { mix(pal::DEEP, CO_D, (0.18 + 0.42 * pu) * k) }, 0.80);
                // the track is cut into the picture: dark under its upper lip, a line of light on the lower one
                p.shadow_cut(q, 7.0, 0.34, ck, Cut::Tr); p.shape(q, Bx { cut: ck, top: e, bot: e, ..Bx::S }); p.set_clip(Some((q, 0.0, ck, Cut::Tr))); p.vgrad(r(q.x, q.y, q.w, q.h * 0.42), fade([0, 0, 0, 255], 0.50), fade([0, 0, 0, 255], 0.0)); if q.h > 6.0 { p.rect(r(q.x, q.b() - 1.0, q.w, 1.0), 0.0, fade(pal::WHITE, 0.17)) } p.set_clip(None);
                let seg = |p: &mut Painter, v0: f32, v1: f32, top: Col, bot: Col| { if v1 - v0 < 0.004 { return } let k = if v1 > 1.0 - c / cw { c - cw * (1.0 - v1) } else { 0.0 }; p.shape(r(q.x + cw * v0, q.y, cw * (v1 - v0), q.h), Bx { cut: k, top, bot, ..Bx::S }) };
                // what was just lost stands there pale and bright, then drains; what is on its way shows as a promise
                let lost = if glass { hex(0xD6F8FF) } else { hex(0xFFD8C8) }; seg(p, v, tr, fade(lost, 0.86), fade(mix(lost, if glass { CY } else { CO }, 0.30), 0.74)); seg(p, v, go, fade(md, 0.42), fade(md, 0.34)); if v < 0.004 { continue }
                let w = cw * v; let fl = bar.flash * bar.flash * 0.34; seg(p, 0.0, v, mix(mix(t, md, 0.10), pal::CHALK, fl), mix(mix(md, d, 0.58), pal::CHALK, fl));
                if glass { p.set_clip(Some((r(q.x, q.y, w.max(1.0), q.h), 0.0, if v > 0.995 { c } else { 0.0 }, Cut::Tr))); for j in 0..7 { p.strip(&hexa(vec2(q.x + 5.0 + j as f32 * 9.6, q.cy() + if j % 2 == 0 { -2.8 } else { 2.8 }), 5.6), 0.9, true, |_| fade(pal::CHALK, 0.30)) } let g = 1.0 - ease(a.cell_t[i] / 0.4); if g > 0.01 { p.rect(q, 0.0, fade(pal::CHALK, g)) } p.set_clip(None) }
                // light from above falls on the upper half and dies away
                p.set_clip(Some((q, 0.0, c, Cut::Tr))); p.vgrad(r(q.x, q.y, w, q.h * 0.5), fade(pal::WHITE, if glass { 0.40 } else { 0.24 }), fade(pal::WHITE, 0.0));
                let foot = q.h * if glass { 0.24 } else { 0.27 }; p.rect(r(q.x, q.b() - foot, w, foot), 0.0, fade(d, if glass { 0.42 } else { 0.50 })); p.rect(r(q.x, q.b() - 1.0, w, 1.0), 0.0, fade(t, 0.55)); let lip = if glass { 1.1 } else { 1.7 }; p.rect(r(q.x, q.y, w, lip), 0.0, fade(mix(t, pal::WHITE, 0.72), 0.95)); if v > 0.995 { p.strip(&[vec2(q.r() - c, q.y), vec2(q.r(), q.y + c)], lip * 1.6, false, |_| fade(mix(t, pal::WHITE, 0.60), 0.80)) }
                // healing: the whole bar lights up once and dies down
                let hl = if glass { 0.0 } else { 1.0 - ease(a.heal_t / 0.45) }; if hl > 0.01 { p.rect(r(q.x, q.y, w, q.h), 0.0, fade(hex(0xE9FFC4), 0.45 * hl)) }
                if v < 0.995 { p.hgrad(r((q.x + w - 20.0).max(q.x), q.y, w.min(20.0), q.h), fade(t, 0.0), fade(mix(t, pal::WHITE, 0.55), 0.75)) } p.set_clip(None);
                // where the value ends: a bright edge that stands a little past the bar, with its own light on the empty track
                if v < 0.995 { let ex = q.x + w; let gl = 1.0 + 0.8 * bar.flash; p.hgrad(r(ex, q.y, (q.r() - ex).min(15.0), q.h), fade(t, (0.42 * gl).min(0.9)), fade(t, 0.0)); let o = if glass { 1.0 } else { 2.0 }; p.rect(r(ex - 2.6, q.y - o - 0.8, 4.2, q.h + 2.0 * o + 1.6), 1.0, fade(pal::DEEP, 0.55)); p.rect(r(ex - 1.8, q.y - o, 2.6, q.h + 2.0 * o), 0.8, pal::WHITE) } }
            self.shards(p, vec2(bx + cw * 0.5, sy + sh * 0.5), cw, sh, a.crack_t[i], i) }
        self.sweep(p, r(ox, hy, full * a.hp.v / 100.0, hh), a.heal_t); if cx.h.sandbox.warm { self.sweep(p, r(ox, hy, full * a.hp.v / 100.0, hh), (cx.h.time % 0.9) * 0.6); p.icon_w(Icon::Flame, vec2(x + 3.0, hy - 38.0), 21.0, pal::AMBER) } if cx.h.sandbox.charging { self.sweep(p, r(ox, sy, full * a.sh.v / 100.0, sh), (cx.h.time % 0.9) * 0.6) } let over = if a.buffer_full > 0.0 { 34.0 } else { 24.0 }; self.buffer(p, vec2(ox, sy), cw, gp); self.pole(p, r(x, hy - over, 7.0, hh + over));
        let nx = ox + full + 11.0; let heal = if self.still { 0.0 } else { 1.0 - ease(a.heal_t / 0.30) }; let hurt = if self.still { 0.0 } else { a.hp.flash }; let nc = mix(mix(mix(pal::CHALK, hex(0xFFB39E), k), hex(0xD9FFA8), 0.75 * heal), hex(0xFF8F74), 0.75 * hurt); a.hp_n.draw(p, T::disp(40.0 * (1.0 + 0.13 * heal.max(hurt) + 0.05 * pu)).col(nc).world(), nx, by - 14.5); let ny = hy - 4.0 - 10.5; p.icon_w(Icon::Shield, vec2(nx + 7.5, ny), 17.0, if has { CY_L } else { fade(PAPER, 0.75) }); if has { a.sh_n.draw(p, T::disp(21.0).col(CY_L).world(), nx + 19.0, ny); }
    }
    /// Light that runs along a bar after a gain, clipped to the filled part.
    fn sweep(&self, p: &mut Painter, q: R, t: f32) { if !(0.0..0.55).contains(&t) || q.w < 2.0 || self.still { return } let k = t / 0.55; let x = q.x - 40.0 + (q.w + 80.0) * ease(k); p.set_scissor(Some(q)); p.hgrad(r(x - 40.0, q.y, 40.0, q.h), fade(pal::CHALK, 0.0), fade(pal::CHALK, 0.70 * (1.0 - k * k))); p.hgrad(r(x, q.y, 12.0, q.h), fade(pal::CHALK, 0.70 * (1.0 - k * k)), fade(pal::CHALK, 0.0)); p.set_scissor(None) }
    /// Splinters of a shield cell that has just broken.
    fn shards(&self, p: &mut Painter, c: Vec2, w: f32, h: f32, t: f32, seed: usize) { const L: f32 = 0.42; if !(0.0..L).contains(&t) || self.still { return } let k = t / L; let a = 1.0 - k * k; p.disc(c, w * (0.3 + 0.5 * ease(k)), 0.0, w * 0.6, fade(CY_L, 0.45 * (1.0 - ease(k)))); for i in 0..7 { let s = ((seed * 7 + i) as f32 * 2.399).sin(); let o = vec2((i as f32 / 6.0 - 0.5) * w, s * h * 0.3); let v = vec2(o.x * 1.6 + s * 14.0, -34.0 - 26.0 * s.abs()); let q = c + o + v * k + vec2(0.0, 74.0 * k * k); let an = s * 9.0 * k + i as f32; let z = 3.2 + 2.6 * s.abs(); let d = |a: f32, m: f32| q + vec2(a.sin(), -a.cos()) * z * m; p.poly(&[d(an, 1.5), d(an + 2.2, 0.8), d(an + 4.0, 1.0)], fade(if i % 2 == 0 { CY_L } else { CY }, a)) } }
    /// A length of ranging pole, lit from the left.
    pub(crate) fn pole(&self, p: &mut Painter, b: R) { p.set_clip(Some((b, 0.0, b.w * 0.8, Cut::Tr))); for (t0, t1, c) in [(0.0, 0.42, CO), (0.42, 0.62, PAPER), (0.62, 0.76, pal::NAVY), (0.76, 1.0, CO)] { p.rect(r(b.x, b.y + b.h * t0, b.w, b.h * (t1 - t0)), 0.0, c) } p.hgrad(b, fade(pal::WHITE, 0.30), fade(pal::DEEP, 0.34)); p.set_clip(None) }

    // ---------------------------------------------------------------- slots
    /// One slot: a single flat colour and the item with clear room on all four sides, also in hand. `sel` lightens the field, `ia` eases a new item in, `gone` is the one that left.
    fn tile(p: &mut Painter, q: R, cut: f32, v: &SlotView, sel: f32, ia: f32, gone: Option<(ItemKind, f32)>) {
        let sz = q.h; let mid = vec2(q.x + sz * 0.5, q.cy()); if v.item.is_none() { let e = fade(hex(0x7E8BA3), 0.30); p.shape(q, Bx { cut, top: e, bot: e, ..Bx::S }); let e = fade(pal::DEEP, 0.34); p.shape(q, Bx { cut, border: 0.6, top: e, bot: e, ..Bx::S }) }
        else { let c = mix(mix(field(v), pal::WHITE, 0.17 * sel), pal::CHALK, 0.6 * (1.0 - ia)); p.shape(q, Bx { cut, top: mix(c, pal::WHITE, 0.10 * sel), bot: mix(c, pal::DEEP, 0.12 - 0.06 * sel), ..Bx::S });
            // the one in hand: a light edge all round
            if sel > 0.01 { let e = fade(mix(c, pal::WHITE, 0.80), 0.95 * sel); p.shape(q, Bx { cut, border: 1.7, top: e, bot: e, ..Bx::S }) } }
        if let Some((g, t)) = gone { p.item_in(g, mid + vec2(0.0, sz * 0.10 * t), sz, 1.0 - 0.12 * t, fade(pal::WHITE, 1.0 - t)) } if let Some(i) = v.item { p.item_in(i, mid, sz, 0.80 + 0.20 * ia, if v.is_gun && v.count == 0 { [150, 150, 165, 255] } else { pal::WHITE }) }
    }
    /// What a slot has to say: rounds loaded, uses left, or how many. Nothing for a single thing and for a belt.
    fn count(v: &SlotView) -> Option<u32> { let d = v.item?.def(); (d.kind != ItemKind::Pickaxe && !d.belt && (v.is_gun || d.charges > 0 || v.count > 1)).then_some(v.count) }
    /// A slot with its number in the lower right. `num` fades the number. Also used by the field kit page.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn slot_box(&self, cx: &mut Cx, q: R, v: &SlotView, num: f32, sel: f32, ia: f32, gone: Option<(ItemKind, f32)>) {
        let p = &mut cx.p; let s = q.h / SLOT; let cut = 12.0 * s; if v.item.is_some() { p.shadow_cut(q, 10.0, 0.16, cut, Cut::Tr) } Self::tile(p, q, cut, v, sel, ia, gone);
        if let (Some(k), Some(rr)) = (v.item, v.rarity) { if k != ItemKind::Pickaxe { let e = q.h; p.stakes(q.x + e * 0.05, q.y + e * 0.15, rr as usize + 1, e * 0.03, e * 0.03, e * 0.10, fade(hex(0x131C33), ia)); } }
        if let (Some(n), true) = (Self::count(v), num > 0.01) { p.textc(T::disp(22.0 * s).right().shade(0.62).col(if n == 0 { hex(0xFFC4B2) } else { PAPER }).a(num), q.r() - 6.0 * s, q.b() - 12.5 * s, &n.to_string()); }
    }
    /// All six on one baseline, right-aligned. The one in hand is larger, lifted and stands on a coral foot. Returns the left end.
    fn slots(&mut self, cx: &mut Cx, rr: f32, by: f32, hints: bool) -> f32 {
        let h = cx.h; let pick = SlotView { item: Some(ItemKind::Pickaxe), rarity: None, count: 0, is_gun: false }; let swap = self.an.prompt_k > 0.0 && h.prompt.as_ref().is_some_and(swaps); let still = self.still; let mut x = rr; let cols = columns(&self.an.raise);
        for i in (0..6).rev() { let s = ease(self.an.raise[i]); let v = if i == 0 { &pick } else { &h.slots[i - 1] }; let e = SLOT + (HELD - SLOT) * s; let foot = s * (1.0 - ease(self.an.build_k)); x -= cols[i]; let hop = if self.still || i != h.selected as usize || self.an.sel_t >= 0.22 { 0.0 } else { settle(self.an.sel_t / 0.22) * 3.5 }; let q = r(x + (cols[i] - e) * 0.5, by - e - (LIFT + FOOT) * s - hop, e, e);
            let (ia, gone) = if i == 0 { (1.0, None) } else { let t = self.an.slot_t[i - 1]; (if still { ease(t / SLOW) } else { ease(t / 0.18) }, self.an.gone[i - 1].filter(|_| self.an.gone_t[i - 1] < BASE).map(|g| (g.0, ease(self.an.gone_t[i - 1] / BASE)))) };
            // the rounds of the gun in hand are written large above the row, except while building
            self.slot_box(cx, q, v, if v.is_gun || v.item.is_some_and(|i| i.def().charges > 0) { 1.0 - s * (1.0 - ease(self.an.build_k)) } else { 1.0 }, s, ia, gone);
            if foot > 0.01 { cx.p.rect(r(q.x, q.b(), q.w * foot, FOOT), 0.0, fade(CO, foot)) }
            if hints { let key = if i == 0 { &self.keys.pickaxe } else { &self.keys.slots[i - 1] }; cx.p.textc(T::label(12.5).track(0.0).world().col(PAPER), q.x + 1.0, q.y - 8.5, key); }
            if swap && i == self.an.last_slot as usize { let c = fade(pal::AMBER, ease(self.an.prompt_k) * (0.65 + 0.35 * self.pulse(h.time, 1.4))); cx.p.rect(r(q.x, by + 4.0, q.w, FOOT), 0.0, c) }
            x -= GAP }
        x + GAP
    }

    // ---------------------------------------------------------------- the line above the slots
    /// Rounds loaded and carried, big and plain. A belt is fed from the bag, so both are one number. A gadget has only the uses left in it.
    fn ammo(&mut self, cx: &mut Cx, x: f32, bot: f32) {
        let h = cx.h; if h.emote_wheel.is_some() { return } /* the lowest plate of the wheel lies there */ let v = (h.selected as usize).checked_sub(1).and_then(|i| h.slots.get(i)); let Some(d) = v.and_then(|v| v.item).map(|i| i.def()).filter(|d| d.kind.is_gun() || d.charges > 0) else { return }; let (n, few) = if d.belt { (h.mag + h.reserve, 60) } else if d.charges > 0 { (h.mag, 2) } else { (h.mag, d.mag / 4) }; let k = ease(self.an.sel_t / BASE); let sv = cx.p.alpha; cx.p.alpha = sv * k; let cy = bot - 16.0; let c = if n == 0 { mix(CO_L, pal::CHALK, self.pulse(h.time, 1.6) * 0.5) } else if n <= few { pal::AMBER } else { PAPER };
        let w = self.an.mag.draw(&mut cx.p, T::disp(44.0).world().col(c), x, cy); if !d.belt && d.charges == 0 { self.an.reserve.draw(&mut cx.p, T::disp(23.0).world().col(if h.reserve == 0 { CO_L } else { PAPER }), x + w + 9.0, cy + 7.5); } cx.p.alpha = sv
    }
    /// What has just been taken in hand: its name and one to five stakes for the rarity, then out of the way.
    fn held_name(&mut self, cx: &mut Cx, x: f32, cy: f32) {
        let k = env(self.an.sel_t, 1.7); if k < 0.01 { return } let h = cx.h; let v = (h.selected as usize).checked_sub(1).and_then(|i| h.slots.get(i)); let Some(kind) = (if h.selected == 0 { Some(ItemKind::Pickaxe) } else { v.and_then(|v| v.item) }) else { return }; let name = if h.item_name.is_empty() { Self::name(h, kind) } else { h.item_name.clone() }; let x = x - if self.still { 0.0 } else { 8.0 * (1.0 - k) };
        let w = cx.p.textc(T { sh: 0.94, ..T::label(21.0) }.col(PAPER).a(k), x, cy, &name); /* no wide shade: under a long name it becomes a grey cloud on snow */ if let Some(rn) = h.item_rarity { let c = field(&SlotView { item: Some(kind), rarity: h.item_rarity, count: 0, is_gun: false }); let sx = x + w + 10.0; let n = rn as usize + 1; cx.p.stakes(sx + 0.6, cy + 8.4, n, 3.6, 3.6, 14.0, fade(pal::DEEP, 0.45 * k)); cx.p.stakes(sx, cy + 7.2, n, 3.6, 3.6, 14.0, fade(c, k)); }
    }
    /// What the previewed piece costs, at a fixed place right below the crosshair: the material and one number. While the key is held it is the price of
    /// the whole press, with the piece above; the preview has moved on by then, so the sum from before the press stands for a moment.
    pub(crate) fn cost(&mut self, cx: &mut Cx) {
        let h = cx.h; let Some((now, held)) = h.build_cost.filter(|_| h.build_mode && h.edit.is_none() && self.key_hints) else { self.an.cost = Default::default(); return }; let m = (self.an.mat as usize).min(2); let k = ease(self.an.build_k);
        let c = &mut self.an.cost; let (n, short) = c.price(&h.res, m, now, held, h.build_hold, cx.dt); let m = c.mat;
        if !c.on { c.on = true; c.roll.snap(n) } c.roll.set(n, cx.dt, self.still); let roll = c.roll; if k < 0.01 { return }
        let (x, y) = (cx.w * 0.5 + 34.0, cx.hh * 0.5 + 34.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; let x1 = x + 31.0 + self.shake(); let p = &mut cx.p; p.item([ItemKind::Wood, ItemKind::Brick, ItemKind::Metal][m], vec2(x + 13.0, y), 27.0, pal::WHITE);
        roll.draw(p, T::disp(23.0).world().col(if short { hex(0xFF8F74) } else { PAPER }), x1, y); cx.p.alpha = sv;
    }
    /// Three lit objects with their amounts below, nothing behind them. The one in use while building stands on the coral foot.
    fn materials(&mut self, cx: &mut Cx, rr: f32, bot: f32) {
        let h = cx.h; let (w, gp) = (SLOT, GAP); let shake = self.shake();
        for i in 0..3 { let on = ease(self.an.mat_k[i]); let t = self.an.res_t[i]; let up = self.an.res_d[i] > 0; let short = h.res[i] < 10; let full = h.res[i] >= FULL; let c = rr - (2 - i) as f32 * (w + gp) - w * 0.5 + if short { shake * on } else { 0.0 }; let pop = if up && t < 0.18 && !self.still { 0.12 * (1.0 - ease(t / 0.18)) } else { 0.0 }; let p = &mut cx.p; let e = 48.0 * (1.0 + 0.13 * on + pop);
            p.item([ItemKind::Wood, ItemKind::Brick, ItemKind::Metal][i], vec2(c, bot - 23.0 - e * 0.5 + 2.0 - 2.0 * on), e, if short { [205, 205, 215, 255] } else { pal::WHITE });
            let dip = if !up && t < 0.16 && !self.still { 3.0 * (t / 0.16 * std::f32::consts::PI).sin() } else { 0.0 }; self.an.res[i].draw(p, T::disp(21.0).mid().world().col(if full { pal::AMBER } else if short && on > 0.5 { hex(0xFFB9A4) } else { PAPER }), c, bot - 11.0 + dip); if on > 0.01 { let fw = (w - 14.0) * on; p.rect(r(c - fw * 0.5, bot + 0.5, fw, FOOT), 0.0, fade(CO, on)) }
            // What came in stands beside the count: above the icon it would lie on the build tiles, or on the icon itself.
            let nw = p.tw(T::disp(21.0), &h.res[i].to_string()); let x = c + nw * 0.5 + 5.0; if t < 1.0 && up { let a = env(t, 0.8); p.textc(T::label(15.0).col(hex(0xFFD98C)).world().a(a), x - if self.still { 0.0 } else { 6.0 * (1.0 - ease(t / BASE)) }, bot - 11.0, &format!("+{}", self.an.res_d[i])); } else if full { p.textc(T::label(14.5).col(pal::AMBER).world(), x, bot - 11.0, "Full"); } }
    }
    /// Four pieces in the material in use. The chosen one is larger and stands on the coral foot.
    fn pieces(&mut self, cx: &mut Cx, rr: f32, bot: f32, hints: bool) {
        let bot = bot - 7.0;
        let ks = self.keys.clone(); let m = self.an.mat as usize % 3; let short = spends(&cx.h.res, m).is_none(); let deny = 1.0 - ease(self.an.deny_t / 0.45); let shake = self.shake(); let (w, gp) = (SLOT, GAP); let x0 = rr - 4.0 * w - 3.0 * gp;
        for i in 0..4 { let s = ease(self.an.piece_k[i]); let c = x0 + w * 0.5 + i as f32 * (w + gp) + shake * s; let e = 58.0 + 8.0 * s; let p = &mut cx.p; let q = r(c - e * 0.5, bot - e - 3.0 * s, e, e); /* solid like an item tile, but in ink: a piece has no rarity */ let f = mix(mix(hex(0x33456C), hex(0x4C669B), s), CO, 0.55 * deny * s); p.shape(q, Bx { cut: e * 0.17, top: f, bot: mix(f, pal::DEEP, 0.14), ..Bx::S }); p.build_piece([PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid][i], m, q.c(), e * 0.92, if short { [150, 156, 176, 255] } else { pal::WHITE }); if s > 0.01 { let fw = e * s; p.rect(r(c - fw * 0.5, bot - 3.0 * s, fw, FOOT), 0.0, fade(CO, s)) }
            if hints { p.textc(T::label(12.5).track(0.0).world().col(PAPER), c - e * 0.5 + 1.0, bot - e - 3.0 * s - 9.0, &ks.pieces[i]); } }
        if !hints { return } let y = bot - 96.0; let lt = T::label(15.0).world(); let mut hx = rr; for (k, l) in [(&ks.build, "Weapons"), (&ks.edit, "Edit"), (&ks.rotate, "Turn"), (&ks.material, "Material")] { hx -= cx.p.tw(lt, l); cx.p.textc(lt, hx, y, l); let kw = key_w(&cx.p, 18.0, k); hx -= kw + 5.0; cx.p.key(vec2(hx + kw * 0.5, y), 18.0, k, 0.0); hx -= 12.0 }
    }
}

