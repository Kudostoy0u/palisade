//! The two bottom corners. Left: health and shield. Right: item slots on one baseline, with ammo, materials and build pieces on the line above.
//! Restraint is the rule here (docs/POLISH.md, "Slot row"): one colour field per slot, the item is the picture, no outlines, no frames, no ticks.
use crate::{draw::*, hud::*, motion::*, *};
use std::f32::consts::TAU;

const LEAF_L: Col = hex(0xA6E05E); const LEAF: Col = hex(0x7CC93F); const LEAF_D: Col = hex(0x3F9434);
const CY_L: Col = hex(0xB4F2FC); const CY: Col = hex(0x52CFE8); const CY_D: Col = hex(0x2391B8);
const CO_L: Col = hex(0xFFA88E); const CO: Col = hex(0xFF6B4A); const CO_D: Col = hex(0xC63F28);
const PAPER: Col = hex(0xF7F1E3);
/// Slot edge, the one gap, how much larger the slot in hand is, how far it lifts, its foot, and the extra width for its ammo (layout 2).
const SLOT: f32 = 74.0; const GAP: f32 = 6.0; const HELD: f32 = 84.0; const LIFT: f32 = 6.0; const FOOT: f32 = 2.5; const WIDE: f32 = 66.0;
/// Which of the posts of `of` units each `v` reaches into: 0..1.
fn part(v: f32, i: usize, of: f32) -> f32 { ((v - i as f32 * of) / of).clamp(0., 1.) }
/// A material cannot be carried past this (pal_sim BULK_CAP).
const FULL: u32 = 500;
fn hexa(c: Vec2, s: f32) -> [Vec2; 6] { std::array::from_fn(|i| { let a = TAU * (i as f32 + 0.5) / 6.0; c + vec2(a.sin(), -a.cos()) * s }) }
/// The one colour of a slot (docs/POLISH.md, "Slot row", 4).
pub(crate) fn field(v: &SlotView) -> Col { match (v.item, v.rarity) { (Some(ItemKind::Pickaxe), _) => hex(0x8DB7C9), (_, Some(q)) => [hex(0xB4BEC0), hex(0x62C236), hex(0x3DAEEA), hex(0xAE5AE0), hex(0xF2A233)][q as usize], _ => hex(0x9AA9BD) } }

impl Ui {
    pub(crate) fn bottom(&mut self, cx: &mut Cx, end: f32, lost: bool) {
        let (l, rr) = (30.0 + cx.s[0], cx.w - 28.0 - cx.s[2]); let by = cx.hh - 26.0 - cx.s[3]; let (spec, air) = (ease(self.an.spec_k), ease(self.an.air_k)); let sv = cx.p.alpha; let gone = if lost { end } else { 0.0 }; let mv = if self.still { 0.0 } else { 1.0 };
        cx.p.alpha = sv * (1.0 - gone); self.vitals(cx, l, by); cx.p.alpha = sv;
        let show = (1.0 - spec) * (1.0 - air) * (1.0 - gone); if show < 0.01 { return } let by = by + (1.0 - show) * 26.0 * mv; let b = ease(self.an.build_k); let hints = self.key_hints; let up = by - HELD - LIFT - FOOT - if hints { 21.0 } else { 9.0 };
        // one wide fall of ink out of the corner keeps cream text readable on snow; it has no edge of its own
        cx.p.alpha = sv * show; cx.p.shape(r(rr - 380.0, by - 130.0, 640.0, 330.0), Bx { rad: 165.0, soft: 320.0, top: fade(pal::DEEP, 0.20), bot: fade(pal::DEEP, 0.27), ..Bx::S });
        let x0 = self.slots(cx, rr, by, hints); cx.p.alpha = sv * show * (1.0 - end); if end < 0.99 { self.materials(cx, rr, up) }
        if b < 0.99 { cx.p.alpha = sv * show * (1.0 - b); let y = if self.look == 1 { up - 9.0 } else { self.ammo(cx, x0, up); up - 48.0 }; self.held_name(cx, x0, y) } if b > 0.01 { cx.p.alpha = sv * show * b * (1.0 - end); self.pieces(cx, rr, up - 74.0 + (1.0 - b) * 14.0 * mv, hints) } cx.p.alpha = sv;
    }

    // ---------------------------------------------------------------- health and shield
    /// Four stakes of 25 with cut tops and a thinner row of glass above them, held by one ranging pole. The gaps are the scale.
    fn vitals(&mut self, cx: &mut Cx, x: f32, by: f32) {
        let low = self.an.low_k; let k = ease(low * 2.2); let pu = if low > 0.01 { self.pulse(cx.h.time, 1.15) * k } else { 0.0 }; let m = |a, b, w: f32| mix(mix(a, b, k), pal::CHALK, w * pu); let (hi, mid, lo) = (m(LEAF_L, CO_L, 0.4), m(LEAF, CO, 0.25), m(LEAF_D, CO_D, 0.0));
        let a = &self.an; let (ox, cw, gp) = (x + 17.0, 66.0, 3.0); let (hh, sh, cut, sc) = (28.0, 13.0, 9.0, 5.0); let hy = by - hh; let sy = hy - sh - 4.0; let has = a.sh.goal > 0.5; let full = 4.0 * cw + 3.0 * gp; let p = &mut cx.p;
        p.shape(r(x - 60.0, by - 58.0, 440.0, 110.0), Bx { rad: 55.0, soft: 110.0, top: fade(pal::DEEP, 0.16), bot: fade(pal::DEEP, 0.36), ..Bx::S });
        for i in 0..4 { let bx = ox + i as f32 * (cw + gp);
            for (q, c, bar, t, md, d) in [(r(bx, hy, cw, hh), cut, &a.hp, hi, mid, lo), (r(bx, sy, cw, sh), sc, &a.sh, CY_L, CY, CY_D)] {
                let glass = c == sc; let (v, tr, go) = (part(bar.v, i, 25.0), part(bar.trail, i, 25.0), part(bar.goal, i, 25.0)); let e = fade(pal::DEEP, 0.46); p.shape(q, Bx { cut: c, top: e, bot: e, ..Bx::S });
                let seg = |p: &mut Painter, v0: f32, v1: f32, top: Col, bot: Col| { if v1 - v0 < 0.004 { return } let k = if v1 > 1.0 - c / cw { c - cw * (1.0 - v1) } else { 0.0 }; p.shape(r(q.x + cw * v0, q.y, cw * (v1 - v0), q.h), Bx { cut: k, top, bot, ..Bx::S }) };
                // what was just lost stays dimmer than what is left; what is on its way shows as a promise
                let lost = if glass { CY_L } else { hex(0xFFC2AE) }; seg(p, v, tr, fade(lost, 0.42), fade(lost, 0.30)); seg(p, v, go, fade(md, 0.42), fade(md, 0.34)); if v < 0.004 { continue }
                let w = cw * v; let fl = bar.flash * 0.65; seg(p, 0.0, v, mix(mix(t, md, 0.10), pal::CHALK, fl), mix(mix(md, d, 0.58), pal::CHALK, fl));
                if glass { p.set_clip(Some((r(q.x, q.y, w.max(1.0), q.h), 0.0, if v > 0.995 { c } else { 0.0 }, Cut::Tr))); for j in 0..7 { p.strip(&hexa(vec2(q.x + 5.0 + j as f32 * 9.6, q.cy() + if j % 2 == 0 { -2.8 } else { 2.8 }), 5.6), 0.9, true, |_| fade(pal::CHALK, 0.30)) } let g = 1.0 - ease(a.cell_t[i] / 0.4); if g > 0.01 { p.rect(q, 0.0, fade(pal::CHALK, g)) } p.set_clip(None) }
                // light from above falls on the upper half and dies away
                let e = w.min(cw - c); p.vgrad(r(q.x, q.y, e, q.h * 0.42), fade(pal::WHITE, if glass { 0.50 } else { 0.40 }), fade(pal::WHITE, 0.02)); p.rect(r(q.x, q.y, e, 1.0), 0.0, fade(pal::WHITE, 0.55)); if v < 0.995 { p.rect(r(q.x + w - 1.8, q.y, 1.8, q.h), 0.0, fade(pal::CHALK, 0.92)) } }
            self.shards(p, vec2(bx + cw * 0.5, sy + sh * 0.5), cw, sh, a.crack_t[i], i) }
        self.sweep(p, r(ox, hy, full * a.hp.v / 100.0, hh), a.heal_t); self.pole(p, r(x, sy - 7.0, 7.0, by - sy + 7.0));
        let nx = ox + full + 11.0; a.hp_n.draw(p, T::disp(40.0).col(mix(pal::CHALK, hex(0xFFD3C6), k)).world(), nx, by - 14.5); a.sh_n.draw(p, T::disp(21.0).col(if has { CY_L } else { fade(pal::TEXT, 0.6) }).world(), nx, sy + sh * 0.5 - 4.0);
    }
    /// Light that runs along a bar after a gain, clipped to the filled part.
    fn sweep(&self, p: &mut Painter, q: R, t: f32) { if !(0.0..0.55).contains(&t) || q.w < 2.0 || self.still { return } let k = t / 0.55; let x = q.x - 40.0 + (q.w + 80.0) * ease(k); p.set_scissor(Some(q)); p.hgrad(r(x - 40.0, q.y, 40.0, q.h), fade(pal::CHALK, 0.0), fade(pal::CHALK, 0.70 * (1.0 - k * k))); p.hgrad(r(x, q.y, 12.0, q.h), fade(pal::CHALK, 0.70 * (1.0 - k * k)), fade(pal::CHALK, 0.0)); p.set_scissor(None) }
    /// Splinters of a shield cell that has just broken.
    fn shards(&self, p: &mut Painter, c: Vec2, w: f32, h: f32, t: f32, seed: usize) { const L: f32 = 0.42; if !(0.0..L).contains(&t) || self.still { return } let k = t / L; let a = 1.0 - k * k; p.disc(c, w * (0.3 + 0.5 * ease(k)), 0.0, w * 0.6, fade(CY_L, 0.45 * (1.0 - ease(k)))); for i in 0..7 { let s = ((seed * 7 + i) as f32 * 2.399).sin(); let o = vec2((i as f32 / 6.0 - 0.5) * w, s * h * 0.3); let v = vec2(o.x * 1.6 + s * 14.0, -34.0 - 26.0 * s.abs()); let q = c + o + v * k + vec2(0.0, 74.0 * k * k); let an = s * 9.0 * k + i as f32; let z = 3.2 + 2.6 * s.abs(); let d = |a: f32, m: f32| q + vec2(a.sin(), -a.cos()) * z * m; p.poly(&[d(an, 1.5), d(an + 2.2, 0.8), d(an + 4.0, 1.0)], fade(if i % 2 == 0 { CY_L } else { CY }, a)) } }
    /// A length of ranging pole, lit from the left.
    pub(crate) fn pole(&self, p: &mut Painter, b: R) { p.set_clip(Some((b, 0.0, b.w * 0.8, Cut::Tr))); for (t0, t1, c) in [(0.0, 0.42, CO), (0.42, 0.62, PAPER), (0.62, 0.76, pal::NAVY), (0.76, 1.0, CO)] { p.rect(r(b.x, b.y + b.h * t0, b.w, b.h * (t1 - t0)), 0.0, c) } p.hgrad(b, fade(pal::WHITE, 0.30), fade(pal::DEEP, 0.34)); p.set_clip(None) }

    // ---------------------------------------------------------------- slots
    /// One slot: a single flat colour and the item. `sel` lightens the field, `ia` eases a new item in, `gone` is the one that left.
    fn tile(p: &mut Painter, q: R, cut: f32, v: &SlotView, sel: f32, ia: f32, gone: Option<(ItemKind, f32)>) {
        let sz = q.h; let mid = vec2(q.x + sz * 0.5, q.cy()); if v.item.is_none() { let e = fade(hex(0x7E8BA3), 0.30); p.shape(q, Bx { cut, top: e, bot: e, ..Bx::S }) }
        else { let c = mix(mix(field(v), pal::WHITE, 0.14 * sel), pal::CHALK, 0.6 * (1.0 - ia)); p.shape(q, Bx { cut, top: c, bot: mix(c, pal::DEEP, 0.12), ..Bx::S }) }
        if let Some((g, t)) = gone { p.item(g, mid + vec2(0.0, sz * 0.20 * t), sz * (1.0 - 0.12 * t), fade(pal::WHITE, 1.0 - t)) } if let Some(i) = v.item { p.item(i, mid, sz * (0.80 + 0.20 * ia), if v.is_gun && v.count == 0 { [150, 150, 165, 255] } else { pal::WHITE }) }
    }
    /// What a slot has to say: rounds loaded, or how many. Nothing for a single thing.
    fn count(v: &SlotView) -> Option<u32> { (v.item.is_some_and(|i| i != ItemKind::Pickaxe) && (v.is_gun || v.count > 1)).then_some(v.count) }
    /// A slot with its number in the lower right. `num` fades the number. Also used by the field kit page.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn slot_box(&self, cx: &mut Cx, q: R, v: &SlotView, num: f32, sel: f32, ia: f32, gone: Option<(ItemKind, f32)>) {
        let p = &mut cx.p; let s = q.h / SLOT; let cut = 12.0 * s; if v.item.is_some() { p.shadow_cut(q, 10.0, 0.16, cut, Cut::Tr) } Self::tile(p, q, cut, v, sel, ia, gone);
        if let (Some(n), true) = (Self::count(v), num > 0.01) { p.textc(T::disp(22.0 * s).right().world().col(if n == 0 { hex(0xFFC4B2) } else { PAPER }).a(num), q.r() - 6.0 * s, q.b() - 12.5 * s, &n.to_string()); }
    }
    /// All six on one baseline, right-aligned. The one in hand is larger, lifted and stands on a coral foot. Returns the left end.
    fn slots(&mut self, cx: &mut Cx, rr: f32, by: f32, hints: bool) -> f32 {
        let h = cx.h; let pick = SlotView { item: Some(ItemKind::Pickaxe), rarity: None, count: 0, is_gun: false }; let swap = self.an.prompt_k > 0.0 && h.prompt.as_ref().is_some_and(swaps); let still = self.still; let wide = self.look == 1; let mut x = rr;
        for i in (0..6).rev() { let s = ease(self.an.raise[i]); let v = if i == 0 { &pick } else { &h.slots[i - 1] }; let e = SLOT + (HELD - SLOT) * s; let side = if wide && v.is_gun { WIDE * s } else { 0.0 }; x -= e + side; let q = r(x, by - e - (LIFT + FOOT) * s, e + side, e);
            let (ia, gone) = if i == 0 { (1.0, None) } else { let t = self.an.slot_t[i - 1]; (if still { ease(t / SLOW) } else { ease(t / 0.18) }, self.an.gone[i - 1].filter(|_| self.an.gone_t[i - 1] < BASE).map(|g| (g.0, ease(self.an.gone_t[i - 1] / BASE)))) };
            // the rounds of the gun in hand are written large elsewhere
            self.slot_box(cx, q, v, if v.is_gun { 1.0 - s } else { 1.0 }, s, ia, gone);
            if side > 1.0 && s > 0.4 { let a = ease((s - 0.4) / 0.6); let c = q.r() - 9.0; let low = v.item.is_some_and(|k| h.mag * 4 <= mag_hint(k)); let sv = cx.p.alpha; cx.p.alpha = sv * a; self.an.mag.draw(&mut cx.p, T::disp(40.0).right().world().col(if h.mag == 0 { hex(0xFFC4B2) } else if low { hex(0xFFE08A) } else { PAPER }), c, q.cy() - 1.0); self.an.reserve.draw(&mut cx.p, T::disp(19.0).right().world().col(PAPER), c, q.b() - 13.0); cx.p.alpha = sv }
            if s > 0.01 { let w = q.w * s; cx.p.rect(r(q.x, q.b(), w, FOOT), 0.0, fade(CO, s)) }
            if hints { let key = if i == 0 { &self.keys.pickaxe } else { &self.keys.slots[i - 1] }; cx.p.textc(T::label(12.5).track(0.0).world().col(fade(PAPER, 0.80)), q.x + 1.0, q.y - 8.5, key); }
            if swap && i == self.an.last_slot as usize { let c = fade(pal::AMBER, ease(self.an.prompt_k) * (0.65 + 0.35 * self.pulse(h.time, 1.4))); cx.p.rect(r(q.x, by + 4.0, q.w, FOOT), 0.0, c) }
            x -= GAP }
        x + GAP
    }

    // ---------------------------------------------------------------- the line above the slots
    /// Rounds loaded and carried, big and plain.
    fn ammo(&mut self, cx: &mut Cx, x: f32, bot: f32) {
        let h = cx.h; let v = (h.selected as usize).checked_sub(1).and_then(|i| h.slots.get(i)); let Some(kind) = v.and_then(|v| v.item).filter(|i| i.is_gun()) else { return }; let k = ease(self.an.sel_t / BASE); let sv = cx.p.alpha; cx.p.alpha = sv * k; let cy = bot - 16.0; let c = if h.mag == 0 { mix(CO_L, pal::CHALK, self.pulse(h.time, 1.6) * 0.5) } else if h.mag * 4 <= mag_hint(kind) { pal::AMBER } else { PAPER };
        let w = self.an.mag.draw(&mut cx.p, T::disp(44.0).world().col(c), x, cy); self.an.reserve.draw(&mut cx.p, T::disp(23.0).world().col(if h.reserve == 0 { CO_L } else { fade(PAPER, 0.88) }), x + w + 9.0, cy + 7.5); cx.p.alpha = sv
    }
    /// What has just been taken in hand: its name and one to five stakes for the rarity, then out of the way.
    fn held_name(&mut self, cx: &mut Cx, x: f32, cy: f32) {
        let k = env(self.an.sel_t, 1.7); if k < 0.01 { return } let h = cx.h; let v = (h.selected as usize).checked_sub(1).and_then(|i| h.slots.get(i)); let Some(kind) = (if h.selected == 0 { Some(ItemKind::Pickaxe) } else { v.and_then(|v| v.item) }) else { return }; let name = if h.item_name.is_empty() { Self::name(h, kind) } else { h.item_name.clone() }; let x = x - if self.still { 0.0 } else { 8.0 * (1.0 - k) };
        let w = cx.p.textc(T::label(21.0).world().col(PAPER).a(k), x, cy, &name); if let Some(rn) = h.item_rarity { let c = field(&SlotView { item: Some(kind), rarity: h.item_rarity, count: 0, is_gun: false }); for i in 0..=(rn as usize) { let sx = x + w + 10.0 + i as f32 * 6.5; cx.p.stake(sx + 0.6, cy + 8.4, 4.4, 14.0, 4.4, fade(pal::DEEP, 0.45 * k)); cx.p.stake(sx, cy + 7.2, 4.4, 14.0, 4.4, fade(c, k)) } }
    }
    /// Three lit objects with their amounts below, nothing behind them. The one in use while building stands on the coral foot.
    fn materials(&mut self, cx: &mut Cx, rr: f32, bot: f32) {
        let h = cx.h; let (w, gp) = (56.0, GAP); let shake = self.shake();
        for i in 0..3 { let on = ease(self.an.mat_k[i]); let t = self.an.res_t[i]; let up = self.an.res_d[i] > 0; let short = h.res[i] < 10; let full = h.res[i] >= FULL; let c = rr - (2 - i) as f32 * (w + gp) - w * 0.5 + if short { shake * on } else { 0.0 }; let pop = if up && t < 0.18 && !self.still { 0.12 * (1.0 - ease(t / 0.18)) } else { 0.0 }; let p = &mut cx.p; let e = 46.0 * (1.0 + 0.13 * on + pop);
            p.item([ItemKind::Wood, ItemKind::Brick, ItemKind::Metal][i], vec2(c, bot - 23.0 - e * 0.5 + 2.0 - 2.0 * on), e, if short { [255, 255, 255, 140] } else { pal::WHITE });
            self.an.res[i].draw(p, T::disp(21.0).mid().world().col(if full { pal::AMBER } else if short { if on > 0.5 { CO_L } else { fade(PAPER, 0.7) } } else { PAPER }), c, bot - 11.0); if on > 0.01 { let fw = w * on; p.rect(r(c - fw * 0.5, bot + 0.5, fw, FOOT), 0.0, fade(CO, on)) }
            let top = bot - 23.0 - e - 5.0; if t < 1.0 && up { let a = env(t, 0.8); p.textc(T::label(17.0).mid().col(hex(0xFFD98C)).world().a(a), c, top + if self.still { 0.0 } else { 6.0 * (1.0 - ease(t / BASE)) }, &format!("+{}", self.an.res_d[i])); } else if full { p.textc(T::label(13.0).mid().col(pal::AMBER).world(), c, top + 1.0, "Full"); } }
    }
    /// Four pieces in the material in use. The chosen one is larger and stands on the coral foot.
    fn pieces(&mut self, cx: &mut Cx, rr: f32, bot: f32, hints: bool) {
        let ks = self.keys.clone(); let m = self.an.mat as usize % 3; let short = cx.h.res[m] < 10; let deny = 1.0 - ease(self.an.deny_t / 0.45); let shake = self.shake(); let (w, gp) = (62.0, GAP); let x0 = rr - 4.0 * w - 3.0 * gp;
        for i in 0..4 { let s = ease(self.an.piece_k[i]); let c = x0 + w * 0.5 + i as f32 * (w + gp) + shake * s; let e = 54.0 + 8.0 * s; let p = &mut cx.p; let col = if short { [255, 160, 145, 170] } else { pal::WHITE }; let col = mix(col, CO, 0.7 * deny * s); p.build_piece([PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid][i], m, vec2(c, bot - e * 0.5 - 3.0 * s), e, fade(col, 0.82 + 0.18 * s)); if s > 0.01 { let fw = w * s; p.rect(r(c - fw * 0.5, bot + 0.5, fw, FOOT), 0.0, fade(CO, s)) }
            if hints { p.textc(T::label(12.5).track(0.0).world().col(fade(PAPER, if s > 0.5 { 1.0 } else { 0.80 })), c - w * 0.5 + 1.0, bot - 70.0, &ks.pieces[i]); } }
        if !hints { return } let y = bot - 92.0; let lt = T::ui(CAP + 0.5).world(); let mut hx = rr; for (k, l) in [(&ks.build, "Weapons"), (&ks.edit, "Edit"), (&ks.rotate, "Turn"), (&ks.material, "Material")] { let k = match k.as_str() { "RMB" => "Right click", "LMB" => "Left click", "MMB" => "Wheel", k => k }; hx -= cx.p.tw(lt, l); cx.p.textc(lt.col(fade(pal::TEXT, 0.80)), hx, y, l); let kt = T::label(14.0).track(0.0).world(); hx -= cx.p.tw(kt, k) + 5.0; cx.p.textc(kt, hx, y, k); hx -= 15.0 }
    }
}

