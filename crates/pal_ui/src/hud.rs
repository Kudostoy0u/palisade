//! In-match HUD.
use crate::{draw::*, icons::Icon, motion::*, *};
use std::f32::consts::{PI, TAU};

pub(crate) fn clock(s: f32) -> String { let s = if s.is_finite() { s.max(0.0).ceil() as u32 } else { 0 }; format!("{}:{:02}", s / 60, s % 60) }
pub(crate) fn rar(r: Option<Rarity>) -> Col { r.map_or(hex(0x8A97A6), |r| { let c = r.color(); [c[0], c[1], c[2], 255] }) }
pub(crate) fn rar_name(r: Rarity) -> &'static str { ["Common", "Uncommon", "Rare", "Epic", "Legendary"][(r as usize).min(4)] }
pub(crate) fn ammo_icon(k: ItemKind) -> Option<Icon> { use ItemKind::*; Some(match k { Smg | Pistol => Icon::AmmoLight, AssaultRifle => Icon::AmmoMedium, Sniper => Icon::AmmoHeavy, PumpShotgun | TacShotgun => Icon::AmmoShells, Launcher => Icon::AmmoRockets, _ => return None }) }
/// The box of rounds a gun eats.
pub(crate) fn ammo_kind(k: ItemKind) -> Option<ItemKind> { use ItemKind::*; Some(match k { Smg | Pistol => AmmoLight, AssaultRifle => AmmoMedium, Sniper => AmmoHeavy, PumpShotgun | TacShotgun => AmmoShells, Launcher => AmmoRockets, _ => return None }) }
pub(crate) fn res_icon(i: usize) -> Icon { [Icon::Wood, Icon::Brick, Icon::Metal][i.min(2)] }
pub(crate) const RES: [&str; 3] = ["Timber", "Brick", "Metal"];
/// Chart square, A1 (north-west) to H8.
pub(crate) fn grid_ref(p: Vec2) -> String { let f = |v: f32| (((v + WORLD_HALF) / (WORLD_HALF * 0.25)).floor().clamp(0.0, 7.0)) as u8; format!("{} {}", (b'A' + f(p.x)) as char, f(p.y) + 1) }
/// Short instruction under the crosshair.
#[derive(Clone, PartialEq, Debug)] pub(crate) struct Hint { pub key: String, pub text: String, pub bad: bool }
/// Left and right edges the HUD hangs from: ultrawide windows keep it within reach of the eye.
pub(crate) fn sides(cx: &Cx) -> (f32, f32) { let m = (cx.w - cx.w.min(cx.hh * 2.1)) * 0.5; ((m + 24.0).max(cx.s[0] + 16.0), (cx.w - m - 24.0).min(cx.w - cx.s[2] - 16.0)) }
pub(crate) fn swaps(p: &WorldPrompt) -> bool { p.item.is_some() && p.sub.to_ascii_lowercase().contains("swap") }

impl Ui {
    /// Animation state that must advance on every screen.
    pub(crate) fn track(&mut self, cx: &mut Cx) {
        let (h, dt, st) = (cx.h, cx.dt, self.still); let a = &mut self.an; let (hp, sh) = (h.health.clamp(0., 100.), h.shield.clamp(0., 100.)); let up = |v: f32| v.ceil().max(0.0) as u32; let held = |i: usize| h.slots[i].item.map(|k| (k, h.slots[i].rarity)); let pk = |k: PieceKind| (k as usize).min(3);
        if !a.on { a.on = true; a.hp.snap(hp); a.sh.snap(sh); a.hp_n.snap(up(hp)); a.sh_n.snap(up(sh)); a.mag.snap(h.mag); a.reserve.snap(h.reserve); a.kills.snap(h.kills); a.alive.snap(h.alive); a.sel = h.selected; a.last_slot = h.selected.clamp(1, 5); a.sel_t = 9.0; a.build_k = h.build_mode as u8 as f32; a.air_k = h.altitude.is_some() as u8 as f32; a.kills_t = 9.0; a.deny_t = 9.0; a.spec_t = 9.0; a.cell_t = [9.0; 4]; a.crack_t = [9.0; 4]; a.heal_t = 9.0; a.res_t = [9.0; 3]; a.slot_t = [9.0; 5]; a.gone_t = [9.0; 5]; a.sink = 40.0;
            for i in 0..3 { a.res[i].snap(h.res[i]) } for i in 0..5 { a.had[i] = held(i) } for i in 0..6 { a.raise[i] = (h.selected as usize == i) as u8 as f32 } a.piece = h.build_piece; if let Some(k) = h.build_piece { a.piece_k[pk(k)] = 1.0 } a.mat = h.build_mat.map_or(0, |m| m as u8).min(2); a.mat_k[a.mat as usize] = 1.0 }
        // vitals; each shield cell that fills up flashes once
        for i in 0..4 { a.cell_t[i] += dt; a.crack_t[i] += dt; let (lo, full) = (i as f32 * 25.0, (i + 1) as f32 * 25.0); if a.sh.goal < full && sh >= full { a.cell_t[i] = 0.0 } if a.sh.goal > lo + 0.5 && sh <= lo + 0.01 { a.crack_t[i] = 0.0 } } a.heal_t += dt; if hp > a.hp.goal + 0.9 { a.heal_t = 0.0 } a.hp.update(hp, dt); a.sh.update(sh, dt); a.hp_n.set(up(hp), dt, st); a.sh_n.set(up(sh), dt, st);
        // what is in hand
        a.sel_t += dt; if a.sel != h.selected { a.sel = h.selected; a.sel_t = 0.0; a.mag.snap(h.mag); a.reserve.snap(h.reserve) } if (1..=5).contains(&h.selected) { a.last_slot = h.selected } a.mag.set(h.mag, dt, st); a.reserve.set(h.reserve, dt, st); for i in 0..6 { step(&mut a.raise[i], h.selected as usize == i && !h.build_mode, BASE, dt) }
        for i in 0..5 { a.slot_t[i] += dt; a.gone_t[i] += dt; if a.had[i] != held(i) { a.gone[i] = a.had[i]; a.gone_t[i] = 0.0; a.had[i] = held(i); if a.had[i].is_some() { a.slot_t[i] = 0.0 } } }
        for i in 0..3 { a.res_t[i] += dt; let d = h.res[i] as i64 - a.res[i].v as i64; if a.res[i].set(h.res[i], dt, st) { let d = d.clamp(-9999, 9999) as i32; a.res_d[i] = if a.res_t[i] < 0.9 && d.signum() == a.res_d[i].signum() { a.res_d[i] + d } else { d }; a.res_t[i] = 0.0 } }
        a.kills_t += dt; if a.kills.set(h.kills, dt, st) { a.kills_t = 0.0 } a.alive_t += dt; if a.alive.set(h.alive, dt, st) && h.alive == 5 { a.alive_t = 0.0 }
        // building
        step(&mut a.build_k, h.build_mode, BASE, dt); a.piece = h.build_piece.or(a.piece); for (i, k) in [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid].into_iter().enumerate() { step(&mut a.piece_k[i], h.build_piece == Some(k), 0.10, dt) } if let Some(m) = h.build_mat { a.mat = (m as u8).min(2) } for i in 0..3 { step(&mut a.mat_k[i], h.build_mode && a.mat as usize == i, 0.10, dt) }
        a.deny_t += dt; if h.build_denied > a.deny + 0.01 { a.deny_t = 0.0; a.deny_why = h.build_refusal } else if a.deny_t < 0.1 { a.deny_why = a.deny_why.or(h.build_refusal) } a.deny = h.build_denied; step(&mut a.edit_k, h.edit.is_some(), 0.10, dt); if h.edit.is_some() { a.edit.clone_from(&h.edit) } let n = a.edit.as_ref().map_or(0, |e| e.cells.len()); if a.cell_k.len() != n || a.edit_k == 0.0 { a.cell_k = vec![0.0; n] } if let Some(e) = &a.edit { for (i, k) in a.cell_k.iter_mut().enumerate() { step(k, e.selected.get(i).copied().unwrap_or(false), FAST, dt) } }
        let aim = h.strengths.iter().find(|s| s.aimed && s.max_hp > 0.0 && s.hp.is_finite()); step(&mut a.str_k, aim.is_some() && h.edit.is_none(), 0.12, dt); if let Some(s) = aim { let v = (s.hp / s.max_hp * 100.0).clamp(0., 100.); if a.str.map(|o| o.piece) != Some(s.piece) { a.str_bar.snap(v) } a.str = Some(*s); a.str_bar.update(v, dt) }
        // moods
        step(&mut a.storm_k, h.in_storm, SLOW, dt); step(&mut a.squall_k, squall_moving(h), SLOW, dt); glide(&mut a.low_k, if hp > 0.0 && hp <= 30.0 { 1.0 - hp / 45.0 } else { 0.0 }, 0.3, dt); step(&mut a.air_k, h.altitude.is_some() && h.spectating.is_none(), SLOW, dt); step(&mut a.end_k, h.ending.as_ref().is_some_and(|e| e.age > 0.4), SLOW, dt);
        // things that appear and leave keep their last content while they fade
        let same = matches!((&a.prompt, &h.prompt), (Some(x), Some(y)) if x.title == y.title && x.item == y.item && x.rarity == y.rarity); if h.prompt.is_some() { if !same { a.prompt_k = 0.0 } a.prompt.clone_from(&h.prompt) } step(&mut a.prompt_k, h.prompt.is_some(), 0.12, dt); if a.prompt_k == 0.0 && h.prompt.is_none() { a.prompt = None }
        if h.progress.is_some() { a.prog.clone_from(&h.progress) } else if let Some(p) = a.prog.as_mut().filter(|p| p.1 > 0.9) { p.1 = 1.0 } step(&mut a.prog_k, h.progress.is_some(), 0.10, dt);
        a.spec_t += dt; if let Some(n) = &h.spectating { if *n != a.spec { a.spec.clone_from(n); a.spec_t = 0.0 } } step(&mut a.spec_k, h.spectating.is_some(), SLOW, dt);
        let hint = self.want_hint(h); let a = &mut self.an; let on = hint.is_some() && (hint == a.hint || a.hint_k == 0.0); if on { a.hint = hint } step(&mut a.hint_k, on, 0.10, dt);
        let aboard = h.transport.is_some_and(|(p, q, t)| t < 1.0 && (p + (q - p) * t - vec2(h.player_pos.x, h.player_pos.z)).length() < 25.0 && a.sink < 6.0); let want = if h.edit.is_some() { 1 } else if aboard { 2 } else if h.altitude.is_some_and(|v| v > 80.0) && a.sink > 14.0 { 3 } else { 0 }; let on = want != 0 && (want == a.legend || a.legend_k == 0.0); if on { a.legend = want } step(&mut a.legend_k, on, BASE, dt);
        if let Some(v) = h.altitude { if dt > 0.0 { let s = (a.alt - v) / dt; if a.alt > 0.0 && s.abs() < 200.0 { glide(&mut a.sink, s, 0.5, dt) } a.alt = v } } else if a.air_k == 0.0 { a.alt = 0.0; a.sink = 40.0 }
        a.hist.0[a.hist_i] = h.dt * 1000.0; a.hist_i = (a.hist_i + 1) % 64;
    }
    /// The one thing worth telling the player right now.
    fn want_hint(&self, h: &HudState) -> Option<Hint> {
        if h.spectating.is_some() || h.ending.is_some() || h.screen != Screen::Playing || h.edit.is_some() { return None } let a = &self.an; let k = &self.keys; let mk = |key: &str, text: String, bad| Some(Hint { key: key.into(), text, bad }); let m = a.mat as usize % 3; let deny = a.deny_t < 0.9;
        if h.build_mode { if h.res[m] < 10 || deny && a.deny_why == Some(BuildRefusal::NoMaterial) { return if (0..3).any(|i| i != m && h.res[i] >= 10) { mk(&k.material, format!("Out of {}, switch", RES[m].to_lowercase()), true) } else { mk(&k.pickaxe, "No material left, harvest some".into(), true) } }
            return if !deny { None } else { mk("", if a.deny_why == Some(BuildRefusal::NoSupport) { "Nothing to stand on here" } else { "Blocked, something is in the way" }.into(), true) } }
        let v = (h.selected as usize).checked_sub(1).and_then(|i| h.slots.get(i)); if v.is_some_and(|s| s.is_gun) && h.mag == 0 && h.progress.is_none() { return if h.reserve > 0 { mk(&k.reload, "Reload".into(), false) } else { mk("", "Out of rounds".into(), true) } }
        // refused outside build mode: a cure that would do nothing
        if deny && v.is_some_and(|s| s.item.is_some() && !s.is_gun) { return mk("", "It would do nothing now".into(), true) } None
    }

    pub(crate) fn hud(&mut self, cx: &mut Cx) {
        let h = cx.h; let inv = h.screen == Screen::Inventory; let playing = h.screen == Screen::Playing; let k = if inv { 1.0 } else { ease(self.screen_t / SLOW) }; let sv = cx.p.alpha; let end = ease(self.an.end_k); let lost = h.ending.as_ref().is_some_and(|e| !e.won);
        self.vignettes(cx); if playing { self.edit_cells(cx); self.strengths(cx); self.numbers(cx); if h.scope > 0.01 { self.scope(cx) } self.damage_dirs(cx); if !lost { self.crosshair(cx) } if h.edit.is_none() { self.prompt(cx) } self.progress(cx); self.hint(cx) }
        // the instruments leave first when the match is decided
        if end < 0.99 { cx.p.alpha = sv * k * (1.0 - end); self.minimap(cx) } cx.p.alpha = sv * k; self.feed(cx); if !inv { self.bottom(cx, end, lost && h.spectating.is_none()); if !lost { self.spectate(cx) } } if playing { if h.ending.is_none() { self.banners(cx) } else if lost { self.ending_live(cx) } else { self.staged(cx) } self.altitude(cx); self.legend(cx); self.earned(cx) } cx.p.alpha = sv;
    }

    fn vignettes(&mut self, cx: &mut Cx) {
        let (w, hh, t) = (cx.w, cx.hh, cx.h.time); if self.an.low_k > 0.01 { let beat = if self.still { 0.4 } else { let q = (t * 1.15).fract(); (-(q * 9.0)).exp() + if q > 0.22 { 0.7 * (-((q - 0.22) * 9.0)).exp() } else { 0.0 } }; cx.p.vignette(w, hh, 230.0, fade(hex(0xE0432A), self.an.low_k * (0.55 + 0.35 * beat))) }
        // slate, as in the bible: the Squall is never violet
        if self.an.storm_k > 0.01 { let b = self.pulse(t, 0.33); cx.p.vignette(w, hh, 290.0, fade(hex(0x2C344C), ease(self.an.storm_k) * (0.62 + 0.12 * b))) }
    }

    /// Edit tiles: chalk squares with a clipped corner, amber where they will be cut out.
    fn edit_cells(&mut self, cx: &mut Cx) {
        let h = cx.h; let k = ease(self.an.edit_k); if k < 0.01 { return } let Some(e) = &self.an.edit else { return }; let u = cx.p.u;
        for (i, c) in e.cells.iter().enumerate() { let q: [Option<Vec3>; 4] = std::array::from_fn(|j| h.cam.project(c[j], h.size)); let [Some(a), Some(b), Some(d), Some(f)] = q else { continue }; let v = [a, b, d, f].map(|p| p.truncate() / u); let m = (v[0] + v[1] + v[2] + v[3]) * 0.25; let s = ease(self.an.cell_k.get(i).copied().unwrap_or(0.0)); let hov = e.hover == Some(i as u8) && h.edit.is_some(); let ins = v.map(|p| m + (p - m) * (0.92 - 0.05 * s));
            let l = |a: Vec2, b: Vec2, t: f32| a + (b - a) * t; let tile = [ins[0], l(ins[0], ins[1], 0.80), l(ins[1], ins[2], 0.20), ins[2], ins[3]]; cx.p.poly(&tile, fade(mix(pal::AQUA, pal::AMBER, s), k * (0.22 + 0.34 * s + if hov { 0.14 } else { 0.0 }))); let w = if hov { 3.4 } else { 1.8 }; cx.p.strip(&tile, w + 2.0, true, |_| fade(pal::DEEP, 0.40 * k)); cx.p.strip(&tile, w, true, |_| fade(mix(pal::CHALK, hex(0xFFE3B4), s), 0.96 * k));
            if s > 0.01 { let t = 0.16 * s; for (a, b) in [(l(m, ins[0], t), l(m, ins[2], t)), (l(m, ins[1], t), l(m, ins[3], t))] { cx.p.line(a, b, 5.0, fade(pal::DEEP, 0.45 * k * s)); cx.p.line(a, b, 2.8, fade(pal::CHALK, k * s)) } } }
    }
    /// Strength of the piece under the crosshair, and small bars on others that were just hit.
    fn strengths(&mut self, cx: &mut Cx) {
        let h = cx.h; let u = cx.p.u; let part = |p: &mut Painter, q: R, v: f32, trail: f32, max: f32, a: f32| { p.rect(q.grow(1.4), 0.0, fade(pal::DEEP, 0.72 * a)); let low = v < 0.35 * max; if max < 1.0 { p.rect(r(q.x, q.y, q.w * max, q.h), 0.0, fade(pal::TEXT, 0.20 * a)) } else { p.rect(q, 0.0, fade(pal::TEXT, 0.20 * a)) } if trail > v { p.rect(r(q.x + q.w * v, q.y, q.w * (trail - v), q.h), 0.0, fade(hex(0xFF9378), a)) } p.rect(r(q.x, q.y, q.w * v, q.h), 0.0, fade(if low { pal::CORAL } else { pal::CHALK }, a)); for i in 1..4 { p.rect(r(q.x + q.w * 0.25 * i as f32 - 0.6, q.y, 1.2, q.h), 0.0, fade(pal::DEEP, 0.8 * a)) } };
        for s in h.strengths.iter().filter(|s| !s.aimed && s.max_hp > 0.0).take(4) { let Some(age) = s.hit_age.filter(|a| (0.0..1.5).contains(a)) else { continue }; let Some(p) = h.cam.project(s.center, h.size) else { continue }; let q = r(p.x / u - 28.0, p.y / u - 2.0, 56.0, 4.0); if q.r() < 0.0 || q.x > cx.w || q.b() < 0.0 || q.y > cx.hh { continue } let v = (s.hp / s.max_hp).clamp(0., 1.); part(&mut cx.p, q, v, v, 1.0, env(age, 1.36)) }
        let k = ease(self.an.str_k); if k < 0.01 { return } let Some(s) = self.an.str else { return }; let (w, y) = (104.0, cx.hh * 0.5 + 38.0); let q = r(cx.w * 0.5 - w * 0.5, y, w, 5.0); part(&mut cx.p, q, self.an.str_bar.v / 100.0, self.an.str_bar.trail / 100.0, s.built.clamp(0.0, 1.0).max(self.an.str_bar.v / 100.0), k);
        cx.p.icon_w(res_icon(s.res as usize), vec2(q.x - 13.0, q.cy()), 16.0, fade(pal::WHITE, k)); cx.p.textc(T::label(15.0).world().a(k), q.r() + 7.0, q.cy() + 0.5, &format!("{}", s.hp.ceil().max(0.0) as i32));
    }
    /// One-line key legend above the bottom edge: editing, aboard the Courier, free fall.
    fn legend(&mut self, cx: &mut Cx) {
        let k = ease(self.an.legend_k); if k < 0.01 { return } let ks = self.keys.clone(); let kind = self.an.edit.as_ref().map_or("", |e| ["wall", "floor", "ramp", "pyramid"][(e.kind as usize).min(3)]);
        let (title, items): (String, Vec<(&str, &str)>) = match self.an.legend { 1 => (format!("Editing {kind}"), vec![(&ks.fire, "Mark"), (&ks.edit, "Cut"), ("RMB", "Reset")]), 2 => ("Aboard the Courier".into(), vec![(&ks.jump, "Jump")]), _ => ("Free fall".into(), vec![(&ks.forward, "Dive"), (&ks.jump, "Open glider")]) };
        let (t, l) = (T::label(LAB).col(pal::AMBER), T::ui(CAP + 0.5)); let mut w = cx.p.tw(t, &title) + 34.0; for (k, s) in &items { w += key_w(&cx.p, 20.0, k) + cx.p.tw(l, s) + 26.0 } let y = cx.hh - 118.0 + if self.still { 0.0 } else { 8.0 * (1.0 - k) }; let q = r(cx.w * 0.5 - w * 0.5, y - 18.0, w, 36.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 10.0, Cut::Tr, 1.0);
        let mut x = q.x + 17.0; x += cx.p.textc(t, x, y, &title) + 20.0; for (k, s) in &items { let kw = key_w(&cx.p, 20.0, k); cx.p.key(vec2(x + kw * 0.5, y), 20.0, k, 0.0); x += kw + 7.0; x += cx.p.textc(l, x, y, s) + 19.0 } cx.p.alpha = sv;
    }
    fn hint(&mut self, cx: &mut Cx) {
        let k = ease(self.an.hint_k); if k < 0.01 { return } let Some(g) = self.an.hint.clone() else { return }; let t = T::label(LAB).col(if g.bad { hex(0xFFC9BA) } else { pal::TEXT }); let kw = if g.key.is_empty() { 20.0 } else { key_w(&cx.p, 20.0, &g.key) }; let w = kw + 9.0 + cx.p.tw(t, &g.text) + 26.0; let c = vec2(cx.w * 0.5 + self.shake(), cx.hh * 0.5 + 68.0 + if self.still { 0.0 } else { 5.0 * (1.0 - k) });
        let q = r(c.x - w * 0.5, c.y - 16.0, w, 32.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 9.0, Cut::Tr, 1.0); if g.bad { cx.p.rect(r(q.x, q.y, 3.0, q.h), 0.0, pal::CORAL) } let x = q.x + 13.0; if g.key.is_empty() { cx.p.icon(Icon::Blocked, vec2(x + 9.0, c.y), 18.0, pal::CORAL) } else { cx.p.key(vec2(x + kw * 0.5, c.y), 20.0, &g.key, 0.0); } cx.p.textc(t, x + kw + 9.0, c.y, &g.text); cx.p.alpha = sv;
    }
    /// Sideways refusal shake, 200 ms.
    pub(crate) fn shake(&self) -> f32 { let t = self.an.deny_t; if t < 0.2 && !self.still { (t * 55.0).sin() * 4.0 * (1.0 - t / 0.2) } else { 0.0 } }

    /// At most two numbers: the newest hit, and everything before it added up. They stand beside the target, not on it.
    fn numbers(&mut self, cx: &mut Cx) {
        let h = cx.h; let u = cx.p.u; const LIFE: f32 = 0.75; let mut live: Vec<&DamageNumber> = h.numbers.iter().filter(|n| (0.0..=LIFE).contains(&n.age) && n.amount.is_finite()).collect(); live.sort_by(|a, b| a.age.total_cmp(&b.age)); let Some(first) = live.first() else { return };
        // pellets of one shot count as one hit
        let split = live.iter().position(|n| n.age - first.age > 0.30 || n.shield != first.shield).unwrap_or(live.len()); let sum = |s: &[&DamageNumber]| s.iter().map(|n| n.amount).sum::<f32>(); let rest = &live[split..]; let Some(s) = h.cam.project(first.pos, h.size) else { return }; let near = (22.0 / s.z.max(1.0)).clamp(0.0, 1.0) * 0.2 + 0.84; let head = live[..split].iter().any(|n| n.head); let rise = |age: f32| if self.still { 8.0 } else { 18.0 * ease(age / LIFE) };
        let x = (s.x / u + 34.0 * near).min(cx.w - 60.0); let y = s.y / u - 26.0; let land = if self.still { 1.0 } else { 1.0 + 0.30 * (1.0 - ease(first.age / FAST)) }; let size = if head { 36.0 } else { 30.0 } * near; let col = if first.shield { pal::SHIELD } else if head { pal::AMBER } else { pal::TEXT }; let a = ease((LIFE - first.age) / BASE); let txt = format!("{}", sum(&live[..split]).round().max(0.0) as i32);
        let w = cx.p.textc(T::disp(size * land).col(col).world().a(a), x, y - rise(first.age), &txt); let tick = vec2(x + w + 11.0 * near, y - rise(first.age)); if head { cx.p.icon_w(Icon::Stake, tick, 20.0 * near, fade(pal::AMBER, a)) } else if first.shield { cx.p.icon_w(Icon::Shield, tick, 17.0 * near, fade(pal::SHIELD, a)) }
        if let Some(n) = rest.first() { cx.p.textc(T::label(20.0 * near).col(pal::DIM).world().a(ease((LIFE - n.age) / BASE)), x, y - rise(first.age) + size * 0.42 + 13.0, &format!("+{}", sum(rest).round().max(0.0) as i32)); }
    }

    fn scope(&mut self, cx: &mut Cx) {
        let a = cx.h.scope.clamp(0., 1.); let c = vec2(cx.w, cx.hh) * 0.5; let rad = cx.hh * 0.38 * if self.still { 1.0 } else { 1.18 - 0.18 * ease(a) }; let far = (c.length() + 40.0).max(rad + 50.0); let ink = hex(0x05080D); let sv = cx.p.alpha; cx.p.alpha = sv * ease(a);
        cx.p.mask_ring(c, rad - 3.0, far, 3.0, 96, ink); cx.p.mask_ring(c, rad * 0.72, rad, rad * 0.26, 96, fade(ink, 0.50)); cx.p.arc(c, rad - 5.0, 2.0, 0., TAU, 96, |_| fade(pal::SHIELD, 0.22));
        let l = fade(hex(0x0A0F16), 0.92); let g = rad * 0.10; for (dx, dy) in [(1f32, 0f32), (-1., 0.), (0., 1.)] { let d = vec2(dx, dy); cx.p.line(c + d * g, c + d * rad * 0.99, 1.3, l); cx.p.line(c + d * rad * 0.62, c + d * rad * 0.99, 4.0, l) }
        // holdover marks: where a shot fired along the centre lands at 100..500 m, from the projectile's drop and the live zoom
        let per_rad = cx.hh * 0.5 / (cx.h.cam.fov_y * 0.5).tan().max(0.01); for i in 1..=5 { let y = c.y + self.scope_drop * i as f32 * 100.0 * per_rad; if y > c.y + 7.0 && y < c.y + rad * 0.9 { let hw = if i % 2 == 0 { 14.0 } else { 8.0 }; cx.p.line(vec2(c.x - hw, y), vec2(c.x + hw, y), 1.4, l); if i % 2 == 0 { cx.p.textc(T::ui(11.0).col(l).halo(fade(pal::WHITE, 0.35), 0.6, 1.2), c.x + 20.0, y, &format!("{}", i * 100)); } } for s in [-1.0f32, 1.0] { let x = c.x + s * (g + i as f32 * rad * 0.09); cx.p.line(vec2(x, c.y - 5.0), vec2(x, c.y + 5.0), 1.3, l) } }
        cx.p.circle(c, 3.2, fade(pal::WHITE, 0.6)); cx.p.circle(c, 2.2, pal::CORAL); cx.p.alpha = sv;
    }

    fn crosshair(&mut self, cx: &mut Cx) {
        let h = cx.h; let c = vec2(cx.w, cx.hh) * 0.5; let u = cx.p.u; let ow = pal::DEEP; let b = ease(self.an.build_k.max(self.an.edit_k)); let vis = h.crosshair && h.scope < 0.5; let col = if self.an.hint_k > 0.5 && self.an.hint.as_ref().is_some_and(|g| g.bad) { hex(0xFFB6A4) } else { pal::TEXT };
        if vis && b > 0.01 { for (w, k) in [(3.6, fade(ow, 0.6 * b)), (1.6, fade(col, b))] { let s = 7.0; cx.p.strip(&[c + vec2(-s, -s), c + vec2(s * 0.35, -s), c + vec2(s, -s * 0.35), c + vec2(s, s), c + vec2(-s, s)], w, true, |_| k) } cx.p.circle(c, 1.4, fade(col, b)) }
        if vis && b < 0.99 { let g = (h.spread_px / u).clamp(3.0, 130.0) + 6.0 * b; let al = (1.0 - 0.15 * h.ads) * (1.0 - b);
            if h.shotgun { let rad = g.max(14.0); for (w, k) in [(4.8, fade(ow, 0.66 * al)), (2.4, fade(col, al))] { for i in 0..4 { let m = i as f32 * PI * 0.5 + PI * 0.25; cx.p.arc(c, rad, w, m - 0.42, m + 0.42, 10, |_| k) } } }
            else { let len = 7.0 - 2.0 * h.ads; for (e, k) in [(1.2, fade(ow, 0.70 * al)), (0.0, fade(col, al))] { for (dx, dy) in [(1f32, 0f32), (-1., 0.), (0., 1.), (0., -1.)] { let d = vec2(dx, dy); cx.p.line(c + d * (g - e), c + d * (g + len + e), 2.2 + e * 2.0, k) } } }
            cx.p.circle(c, 2.4, fade(ow, 0.66 * al)); cx.p.circle(c, 1.2, fade(col, al)) }
        // hit confirmation: four outer clips; a knockout also drives a coral stake
        let life = if h.hit_kill { 0.55 } else { 0.18 }; if h.hit_age >= 0.0 && h.hit_age < life { let t = h.hit_age / life; let a = ease((1.0 - t) * 2.2); let shield = h.numbers.iter().any(|n| n.shield && (n.age - h.hit_age).abs() < 0.03); let k = if h.hit_kill { pal::CORAL } else if h.hit_head { pal::AMBER } else if shield { pal::SHIELD } else { pal::TEXT }; let g = if self.still { 13.0 } else { 9.0 + 6.0 * ease(h.hit_age / FAST) } + if h.hit_kill { 4.0 } else { 0.0 }; let (l, w) = if h.hit_kill || h.hit_head { (8.0, 3.0) } else { (6.5, 2.4) };
            for (e, cc) in [(2.2, fade(ow, 0.66 * a)), (0.0, fade(k, a))] { for (sx, sy) in [(1f32, 1f32), (-1., 1.), (-1., -1.), (1., -1.)] { let o = c + vec2(sx, sy) * g; cx.p.strip(&[o + vec2(sx * l * 0.1, sy * l), o + vec2(sx * l * 0.55, sy * l), o + vec2(sx * l, sy * l * 0.55), o + vec2(sx * l, sy * l * 0.1)], w + e, false, |_| cc) } }
            if h.hit_kill { let d = if self.still { 0.0 } else { 10.0 * (1.0 - ease(h.hit_age / BASE)) }; cx.p.icon_w(Icon::Stake, vec2(c.x, c.y - 42.0 - d), 20.0, fade(pal::CORAL, a)) } }
    }

    /// Where it came from: a jagged coral arc pointing at the attacker.
    fn damage_dirs(&mut self, cx: &mut Cx) {
        let c = vec2(cx.w, cx.hh) * 0.5; for &(yaw, age) in &cx.h.damage_dirs { const L: f32 = 1.5; if !(0.0..L).contains(&age) || !yaw.is_finite() { continue } let a = ease((L - age) / 0.35) * ease(age / 0.05 + 0.4); let m = -yaw; let rad = 132.0 + if self.still { 0.0 } else { 16.0 * (1.0 - ease(age / BASE)) }; const N: usize = 9;
            let edge = |j: usize, out: f32| { let t = j as f32 / (N - 1) as f32 * 2.0 - 1.0; let an = m + t * 0.40; let h = if j % 2 == 1 { 0.35 } else { 1.0 } * (6.0 + 15.0 * (1.0 - t.abs())); vec2(an.sin(), -an.cos()) * (rad + if out > 0.0 { h + out - 1.0 } else { out }) + c };
            for (g, k) in [(2.6, fade(pal::DEEP, 0.62 * a)), (0.0, fade(pal::CORAL, a))] { for j in 0..N - 1 { cx.p.quad4([edge(j, -g - 0.01), edge(j + 1, -g - 0.01), edge(j + 1, 1.0 + g), edge(j, 1.0 + g)], [k; 4]) } } }
    }

    /// Reloading, mending, charging: a plank in four parts that fills left to right.
    fn progress(&mut self, cx: &mut Cx) {
        let k = ease(self.an.prog_k); if k < 0.01 { return } let Some((label, t)) = self.an.prog.clone() else { return }; let t = t.clamp(0., 1.); let sv = cx.p.alpha; cx.p.alpha = sv * k; let (w, x, y) = (168.0, cx.w * 0.5 - 84.0, cx.hh * 0.5 + 100.0 + if self.still { 0.0 } else { 5.0 * (1.0 - k) }); let done = t >= 1.0; let q = r(x - 12.0, y - 24.0, w + 24.0, 44.0); cx.p.panel(q, 10.0, Cut::Tr, 1.0);
        cx.p.textc(T::label(LAB - 1.0), x, y - 9.0, &label); cx.p.textc(T::ui(CAP).col(pal::DIM).right(), x + w, y - 8.5, &format!("{}%", (t * 100.0) as i32)); let (g, cw) = (3.0, (w - 9.0) / 4.0); for i in 0..4 { let b = r(x + i as f32 * (cw + g), y + 5.0, cw, 7.0); cx.p.rect(b, 0.0, fade(pal::TEXT, 0.16)); let f = (t * 4.0 - i as f32).clamp(0., 1.); if f > 0.0 { cx.p.rect(r(b.x, b.y, b.w * f, b.h), 0.0, if done { pal::CHALK } else { pal::AMBER }) } } cx.p.alpha = sv;
    }

    fn prompt(&mut self, cx: &mut Cx) {
        let h = cx.h; let k = ease(self.an.prompt_k); if k < 0.01 { return } let Some(pr) = self.an.prompt.clone() else { return }; let u = cx.p.u; let Some(s) = h.cam.project(pr.pos, h.size) else { return }; let rc = rar(pr.rarity); let swap = swaps(&pr);
        // a full bag: say what will be left behind (the held slot, or the last one held when the pick is out)
        let out = if swap { h.slots.get(self.an.last_slot.max(1) as usize - 1).and_then(|v| v.item).map(|i| Self::name(h, i)) } else { None }; let sub = match &out { Some(n) => format!("Bag full, leaves {n}"), None if pr.sub == "Pick up" => String::new(), None => pr.sub.clone() };
        let (tt, st) = (T::label(21.0), T::ui(CAP).col(if swap { pal::AMBER } else { pal::DIM })); let kw = key_w(&cx.p, 28.0, &pr.key); let tx = 14.0 + kw + 13.0; let rn = pr.rarity.filter(|_| pr.item.is_some()).map(rar_name); let rw = rn.map_or(0.0, |n| cx.p.tw(T::ui(CAP), n) + pips_w(pr.rarity) + 14.0); let l2 = rn.is_some() || !sub.is_empty(); let icw = if swap { 18.0 } else { 0.0 };
        let has = pr.item.is_some(); let body = cx.p.tw(tt, &pr.title).max(rw + icw + cx.p.tw(st, &sub)); let w = tx + body + 20.0 + if has { 66.0 } else { 0.0 }; let hh = if l2 { 58.0 } else { 44.0 }; let (lo, hi) = (24.0, (cx.w - w - 24.0).max(24.0));
        let y = (s.y / u - hh - 18.0 + if self.still { 0.0 } else { 7.0 * (1.0 - k) }).clamp(96.0 + cx.s[1], (cx.hh - 230.0 - hh).max(97.0 + cx.s[1])); let mut q = r((s.x / u + 28.0).clamp(lo, hi), y, w, hh); if q.x < cx.w * 0.5 + 50.0 && q.r() > cx.w * 0.5 - 50.0 && q.y < cx.hh * 0.5 + 84.0 && q.b() > cx.hh * 0.5 - 50.0 { q.x = (cx.w * 0.5 + 54.0).min(hi) } let (ml, _) = sides(cx); if q.y < 330.0 && q.x < ml + 220.0 { q.x = (ml + 232.0).min(hi) }
        let sv = cx.p.alpha; cx.p.alpha = sv * k; let a = vec2(s.x / u, s.y / u); if (a - q.c()).length() < 280.0 { let e = vec2(q.x + 16.0, q.b()); let m = vec2(e.x, a.y.max(q.b() + 6.0)); if (m - a).length() > 3.0 { for (w, c) in [(3.6, fade(pal::DEEP, 0.5)), (1.6, pal::TEXT)] { cx.p.strip(&[e, m, a], w, false, |_| c) } } for (d, cut, c) in [(5.0, 3.4, fade(pal::DEEP, 0.7)), (3.4, 2.2, pal::TEXT)] { cx.p.shape(r(a.x - d, a.y - d, d * 2.0, d * 2.0), Bx { cut, top: c, bot: c, ..Bx::S }) } }
        cx.p.panel(q, 14.0, Cut::Tr, 1.12); if has { cx.p.shape(r(q.r() - 78.0, q.y, 78.0, q.h), Bx { top: fade(rc, 0.0), bot: fade(rc, 0.62), horiz: true, cut: 14.0, rad: 1.5, ..Bx::S }) } if pr.rarity.is_some() { cx.p.rect(r(q.x, q.y, 4.0, q.h), 0.0, rc) } else { cx.p.band(r(q.x, q.y, 4.0, q.h), true, 1.0) }
        cx.p.key(vec2(q.x + 15.0 + kw * 0.5, q.cy()), 28.0, &pr.key, if pr.progress > 0.0 { 1.0 } else { 0.0 }); let x = q.x + tx; if !l2 { cx.p.textc(tt, x, q.cy(), &pr.title); } else { cx.p.textc(tt, x, q.y + 20.0, &pr.title); let y = q.y + 41.0; let mut bx = x; if let Some(n) = rn { bx += pips(&mut cx.p, bx, y + 4.5, pr.rarity) + 4.0; bx += cx.p.textc(T::ui(CAP).col(mix(rc, pal::TEXT, 0.45)), bx, y, n) + 10.0 } if swap { cx.p.icon(Icon::Bag, vec2(bx + 6.0, y - 0.5), 14.0, pal::AMBER); bx += icw } cx.p.textc(st, bx, y, &sub); }
        if let Some(i) = pr.item { cx.p.item(i, vec2(q.r() - 39.0, q.cy()), 58.0, pal::WHITE) }
        if pr.progress > 0.0 { let b = r(q.x, q.b() + 4.0, q.w, 6.0); cx.p.rect(b.grow(1.0), 0.0, fade(pal::DEEP, 0.75)); cx.p.rect(r(b.x, b.y, b.w * pr.progress.min(1.0), b.h), 0.0, pal::AMBER) } cx.p.alpha = sv;
    }

    fn feed(&mut self, cx: &mut Cx) {
        let (_, rr) = sides(cx); let mut y = 24.0; for f in cx.h.feed.iter().filter(|f| f.age < 7.0).take(6) { let a = env(f.age, 6.7); if a <= 0.0 { continue } let nt = T::label(17.0); let slide = if self.still { 0.0 } else { 26.0 * (1.0 - ease(f.age / BASE)) }; let icw = if f.item.is_some() { 42.0 } else { 30.0 }; let (kw, vw) = (cx.p.tw(nt, &f.killer), cx.p.tw(nt, &f.victim)); let solo = f.killer.is_empty(); let w = 22.0 + vw + icw + if solo { 0.0 } else { kw }; let q = r(rr - w + slide, y, w, 27.0); let sv = cx.p.alpha; cx.p.alpha = sv * a;
            let k = if f.mine { fade(hex(0x4A2433), 0.88) } else { fade(pal::INK, 0.70) }; cx.p.shape(q, Bx { rad: 1.0, cut: 8.0, top: k, bot: k, ..Bx::S }); cx.p.clip_edge(q, 8.0, Cut::Tr, fade(pal::TEXT, 0.5), 1.2); if f.mine { cx.p.rect(r(q.x, q.y, 3.0, q.h), 0.0, pal::CORAL) }
            let mut x = q.x + 11.0; if !solo { x += cx.p.textc(nt.col(if f.mine { pal::AMBER } else { pal::TEXT }), x, q.cy(), &f.killer) } let ic = vec2(x + icw * 0.5, q.cy()); match f.item { Some(i) => cx.p.item(i, ic, 34.0, pal::WHITE), None => cx.p.icon(if solo { Icon::Squall } else { Icon::Elim }, ic, 18.0, if solo { pal::CORAL } else { pal::DIM }) } cx.p.textc(nt.col(if f.mine { pal::TEXT } else { pal::DIM }), x + icw, q.cy(), &f.victim); cx.p.alpha = sv; y += 31.0 * a.max(ease(f.age / BASE)).min(ease((7.0 - f.age) / BASE)) }
    }

    /// Watching someone else: whose eyes, and how to move on. Their vitals show in the usual place.
    fn spectate(&mut self, cx: &mut Cx) {
        let k = ease(self.an.spec_k); if k < 0.01 { return } let n = self.an.spec.clone(); let ks = self.keys.clone(); let t = T::disp(30.0); let nw = cx.p.tw(t, &n).max(130.0); let kf = key_w(&cx.p, 22.0, &ks.fire); let w = nw + 168.0; let tk = ease(self.an.spec_t / BASE); let ox = if self.still { 0.0 } else { 14.0 * (1.0 - tk) }; let q = r(cx.w * 0.5 - w * 0.5, cx.hh - 86.0 + if self.still { 0.0 } else { 16.0 * (1.0 - k) }, w, 62.0);
        let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 14.0, Cut::Tr, 1.0); cx.p.band(r(q.x, q.y, 4.0, q.h), true, 1.0); cx.p.key(vec2(q.x + 30.0, q.cy()), 22.0, "RMB", 0.0); cx.p.icon(Icon::ChevL, vec2(q.x + 53.0, q.cy()), 13.0, pal::DIM); cx.p.key(vec2(q.r() - 18.0 - kf * 0.5, q.cy()), 22.0, &ks.fire, 0.0); cx.p.icon(Icon::ChevR, vec2(q.r() - 29.0 - kf, q.cy()), 13.0, pal::DIM); cx.p.textc(T::ui(CAP).mid().col(pal::DIM), q.cx(), q.y + 15.0, "Watching"); cx.p.textc(t.mid().a(tk), q.cx() + ox, q.y + 39.0, &n); cx.p.alpha = sv;
    }
    fn banners(&mut self, cx: &mut Cx) {
        let h = cx.h; let c = cx.w * 0.5; let mut y = 24.0 + cx.s[1]; let mv = if self.still { 0.0 } else { 1.0 }; let st = ease(self.an.storm_k);
        if st > 0.01 { let me = vec2(h.player_pos.x, h.player_pos.z); let v = h.zone.0 - me; let d = (v.length() - h.zone.1).max(0.0); let s = format!("{} m to clear air", d.round() as i32); let (t1, t2) = (T::label(21.0).col(pal::CHALK), T::ui(13.0).col(pal::CHALK)); let w = 46.0 + cx.p.tw(t1, "In the Squall") + 16.0 + cx.p.tw(t2, &s) + 46.0; let q = r(c - w * 0.5, y - 8.0 * (1.0 - st) * mv, w, 38.0); let sv = cx.p.alpha; cx.p.alpha = sv * st; let k = mix(hex(0xE25638), hex(0xF56C4C), self.pulse(h.time, 0.8));
            cx.p.shadow_cut(q, 12.0, 0.4, 11.0, Cut::Tr); cx.p.shape(q, Bx { rad: 1.0, cut: 11.0, top: k, bot: k, ..Bx::S }); cx.p.shape(q.grow(-3.0), Bx { rad: 0.5, cut: 10.0, border: 1.0, top: fade(pal::TEXT, 0.6), bot: fade(pal::TEXT, 0.6), ..Bx::S }); cx.p.icon(Icon::Squall, vec2(q.x + 25.0, q.cy()), 22.0, pal::CHALK); let x = q.x + 44.0; let x = x + cx.p.textc(t1, x, q.cy(), "In the Squall") + 16.0; cx.p.textc(t2, x, q.cy(), &s); cx.p.icon_rot(Icon::Arrow, vec2(q.r() - 23.0, q.cy()), 17.0, v.x.atan2(-v.y) + h.yaw, pal::CHALK); cx.p.alpha = sv; y += 48.0 * st }
        if let Some((a, b, age)) = &h.banner { let k = env(*age, 3.4); if k > 0.0 { let (t1, t2) = (T::disp(NUM).mid(), T::ui(14.0).mid().col(pal::DIM)); let w = cx.p.tw(t1, a).max(cx.p.tw(t2, b)) + 56.0; let ww = w * (1.0 - 0.35 * (1.0 - k) * mv); let hh = if b.is_empty() { 48.0 } else { 70.0 }; let q = r(c - ww * 0.5, y, ww, hh); let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 15.0, Cut::Tr, 1.0); cx.p.band(r(q.x, q.y, 5.0, hh), true, ease((*age - 0.04) / BASE)); let tk = ease((*age - 0.05) / BASE); let dy = 6.0 * (1.0 - tk) * mv; cx.p.alpha = sv * k * tk; cx.p.set_scissor(Some(q)); cx.p.textc(t1, c, q.y + if b.is_empty() { 25.0 } else { 27.0 } + dy, a); if !b.is_empty() { cx.p.textc(t2, c, q.y + 53.0 + dy, b); } cx.p.set_scissor(None); cx.p.alpha = sv; y += (hh + 10.0) * k } }
        // arriving somewhere: small sign capitals over a datum line, high in the view, 1.8 s, with the chart square on a lot plate
        if let Some((n, age)) = &h.location { let k = env(*age, 1.66); if k > 0.0 { let name = n.to_uppercase(); let e = ease(*age / 0.24); let mut t = T::sign(27.0).shade(0.9); let g = grid_ref(vec2(h.player_pos.x, h.player_pos.z)); let pw = cx.p.tw(T::label(20.0 * 0.70), &g) + 20.0 * 0.72 + 10.0; let fit = (cx.w - 160.0) / cx.p.tw(t, &name).max(1.0); if fit < 1.0 { t.size *= fit } let nw = cx.p.tw(t, &name); let hw = (nw + pw) * 0.5; let base = (cx.hh * 0.155 + cx.s[1]).max(y + 26.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; let ty = base - 5.0 * (1.0 - k) * mv; cx.p.plate(c - hw, ty - 9.5, 20.0, 0.0, &g); cx.p.text(t, c - hw + pw, ty, &name); let l = if self.still { hw } else { hw * e }; let ly = base + 9.0; cx.p.rect(r(c - l, ly - 0.6, l * 2.0, 3.2), 0.0, fade(pal::DEEP, 0.5)); cx.p.rect(r(c - l, ly, l * 2.0, 1.8), 0.0, pal::TEXT); for i in 0..9 { let x = c - hw + hw * 0.25 * i as f32; if (x - c).abs() <= l + 0.5 { cx.p.rect(r(x - 0.7, ly, 1.4, if i % 4 == 0 { 8.0 } else { 4.5 }), 0.0, pal::TEXT) } } cx.p.alpha = sv } }
        if let Some((n, age)) = &h.elim_banner { /* the world effect owns the first quarter second */ let age = &(*age - 0.25); let k = if *age > 0.0 { env(*age, 2.25) } else { 0.0 }; if k > 0.0 { let (t1, t2) = (T::ui(CAP + 0.5).col(hex(0xFFC9BA)), T::disp(28.0)); let w = 58.0 + cx.p.tw(t1, "Knocked out").max(cx.p.tw(t2, n)) + 26.0; let y = cx.hh * 0.5 + 158.0; let q = r(c - w * 0.5 - 14.0 * (1.0 - k) * mv, y - 26.0, w, 52.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 13.0, Cut::Tr, 1.08); cx.p.rect(r(q.x, q.y, 46.0, q.h), 0.0, pal::CORAL); let f = if self.still { 1.0 } else { ease((*age - 0.03) / SLOW) };
            // the stake is struck: its top comes down as the banner lands
            cx.p.icon_rot(Icon::Elim, vec2(q.x + 23.0, q.cy() - 5.0 * (1.0 - f)), 31.0, -0.5 * (1.0 - f), pal::CHALK); let x = q.x + 58.0; cx.p.textc(t1, x, q.y + 14.0, "Knocked out"); cx.p.textc(t2, x, q.y + 35.0, n); cx.p.alpha = sv } }
    }
    /// One quiet line above the vitals: what was just earned. 1.2 s, one at a time.
    fn earned(&mut self, cx: &mut Cx) {
        let Some(e) = &cx.h.earned else { return }; let k = env(e.age, 1.06); if k <= 0.0 || e.text.is_empty() { return } let x = 26.0 + cx.s[0]; let y = cx.hh - 24.0 - cx.s[3] - 62.0 - 26.0 + if self.still { 0.0 } else { 6.0 * (1.0 - k) }; let t = T::label(17.0).world().a(k); cx.p.icon_w(Icon::Flag, vec2(x + 8.0, y), 16.0, fade(pal::AMBER, k)); let x = x + 22.0; let w = if e.marks > 0 { cx.p.textc(t.col(pal::AMBER), x, y, &format!("+{}", e.marks)) + 8.0 } else { 0.0 }; cx.p.textc(t, x + w, y, &e.text);
    }

    /// The end of the match over the live world: nothing for 0.4 s, instruments ease out, at 1 s the title rises in the upper third.
    fn staged(&mut self, cx: &mut Cx) {
        let Some(e) = &cx.h.ending else { return }; let mv = if self.still { 0.0 } else { 1.0 }; let start = if e.won { 1.0 } else { 0.8 }; let t = e.age - start; if t <= 0.0 { return } let k = ease(t / SLOW); let sv = cx.p.alpha; cx.p.alpha = sv * k; let c = cx.w * 0.5; let y = cx.hh * 0.20 + cx.s[1];
        let title = if e.won { "LAST ONE STANDING" } else { "KNOCKED OUT" }; let mut tt = T::sign(if e.won { 50.0 } else { 40.0 }).shade(0.95); let fit = (cx.w - 220.0) / cx.p.tw(tt, title).max(1.0); if fit < 1.0 { tt.size *= fit } let tw = cx.p.tw(tt, title); let mh = tt.size * 1.15; let mw = Painter::mark_w(mh); let full = mw + 22.0 + tw; let x = c - full * 0.5; let rise = std::array::from_fn(|i| if self.still { 1.0 } else { ease((t - 0.10 * i as f32) / 0.22) }); let rail = if self.still { 1.0 } else { ease((t - 0.45) / 0.2) }; let fell = (!e.won).then_some(2);
        cx.p.mark(x + 1.5, y + mh * 0.5 + 2.0, mh, rise, rail, fell, fade(pal::DEEP, 0.55)); cx.p.mark(x, y + mh * 0.5, mh, rise, rail, fell, if e.won { pal::AMBER } else { pal::CORAL }); cx.p.text(tt, x + mw + 22.0 + 12.0 * (1.0 - k) * mv, y + tt.size * 0.36, title); let lk = ease((t - 0.25) / SLOW); let ly = y + mh * 0.5 + 9.0; cx.p.rect(r(c - full * 0.5 * lk, ly - 0.6, full * lk, 3.4), 0.0, fade(pal::DEEP, 0.5)); cx.p.rect(r(c - full * 0.5 * lk, ly, full * lk, 2.0), 0.0, pal::TEXT);
        if !e.won && !e.by.is_empty() { let k2 = ease((t - 0.2) / SLOW); cx.p.alpha = sv * k * k2; let head = if e.by == "The Squall" { "Lost to the Squall".to_string() } else { format!("by {}", e.by) }; let y = ly + 30.0; let mut line = String::new(); if let Some(i) = e.item { line += &Self::name(cx.h, i) } if e.distance > 0.5 { if !line.is_empty() { line += ", " } line += &format!("{} m", e.distance.round() as i32) } let t1 = T::label(24.0).mid().world(); cx.p.textc(t1, c, y, &head); if !line.is_empty() { cx.p.textc(T::ui(15.0).mid().world(), c, y + 24.0, &line); } if e.health > 0.0 { let y = y + 48.0; let s = format!("{} health", e.health.ceil() as i32); let z = format!("{} shield", e.shield.ceil() as i32); let (a, b) = (T::label(18.0).col(pal::HEALTH).world(), T::label(18.0).col(pal::SHIELD).world()); let gone = "had left"; let g = T::ui(14.0).col(pal::DIM).world(); let w = cx.p.tw(a, &s) + 12.0 + if e.shield > 0.0 { cx.p.tw(b, &z) + 12.0 } else { 0.0 } + cx.p.tw(g, gone); let mut x = c - w * 0.5; x += cx.p.textc(a, x, y, &s) + 12.0; if e.shield > 0.0 { x += cx.p.textc(b, x, y, &z) + 12.0 } cx.p.textc(g, x, y, gone); } } cx.p.alpha = sv;
    }

    /// Height above ground on a survey staff that slides past a datum mark.
    fn altitude(&mut self, cx: &mut Cx) {
        let k = ease(self.an.air_k); if k < 0.01 { return } let a = cx.h.altitude.unwrap_or(self.an.alt); if !a.is_finite() { return } let (x, c, hh, ppm) = (cx.w * 0.5 + 262.0 + if self.still { 0.0 } else { 14.0 * (1.0 - k) }, cx.hh * 0.5, 240.0, 1.6); let sv = cx.p.alpha; cx.p.alpha = sv * k; let q = r(x, c - hh * 0.5, 16.0, hh); cx.p.shadow(q, 10.0, 0.4); cx.p.rect(q.grow(2.0), 0.0, fade(pal::DEEP, 0.85)); let (lo, hi) = (a - hh * 0.5 / ppm, a + hh * 0.5 / ppm);
        // the staff repeats every 25 m in the 3:1:1 rhythm
        let i0 = (lo / 25.0).floor() as i32; for i in i0..i0 + 8 { let b = i as f32 * 25.0; for (d0, d1, col) in [(0.0, 15.0, pal::CORAL), (15.0, 20.0, pal::TEXT), (20.0, 25.0, pal::INK)] { let (y1, y0) = ((c - (b + d0 - a) * ppm).min(q.b()), (c - (b + d1 - a) * ppm).max(q.y)); if y1 > y0 { cx.p.rect(r(q.x, y0, q.w, y1 - y0), 0.0, if b + d0 < 0.0 { pal::INK } else { col }) } } }
        for i in (lo / 50.0).ceil().max(0.0) as i32..=(hi / 50.0).floor().max(-1.0) as i32 { let m = i as f32 * 50.0; let y = c - (m - a) * ppm; if (y - c).abs() > 22.0 { let e = ease((hh * 0.5 - (y - c).abs()) / 26.0); cx.p.rect(r(q.r() + 4.0, y - 0.7, 7.0, 1.4), 0.0, fade(pal::TEXT, e)); cx.p.textc(T::ui(CAP).world().a(e), q.r() + 15.0, y, &format!("{}", m as i32)); } }
        cx.p.poly(&[vec2(q.x - 3.0, c), vec2(q.x - 13.0, c - 7.0), vec2(q.x - 13.0, c + 7.0)], pal::TEXT); cx.p.rect(r(q.x - 2.0, c - 1.0, q.w + 10.0, 2.0), 0.0, pal::DEEP); let t = T::disp(28.0); let s = format!("{}", a.max(0.0) as i32); let w = cx.p.tw(t, &s) + 34.0; let p = r(q.r() + 8.0, c - 17.0, w, 34.0); cx.p.panel(p, 9.0, Cut::Tr, 1.1); let tw = cx.p.textc(t, p.x + 10.0, p.cy() + 0.5, &s); cx.p.textc(T::ui(CAP).col(pal::DIM), p.x + 14.0 + tw, p.cy() + 4.0, "m"); cx.p.alpha = sv;
    }

    pub(crate) fn perf(&mut self, cx: &mut Cx) {
        let h = cx.h; if !h.show_perf && h.screen != Screen::Playing { return } let l = sides(cx).0 + 222.0; let q = if h.show_perf { r(l, 24.0, 176.0, 62.0) } else { r(l, 24.0, 72.0, 26.0) }; cx.p.panel(q, 8.0, Cut::Tr, 1.0); let c = if h.fps >= 57.0 { pal::HEALTH } else if h.fps >= 45.0 { pal::AMBER } else { pal::CORAL };
        let w = cx.p.textc(T::label(20.0).col(c), q.x + 10.0, q.y + 13.0, &format!("{}", h.fps.round() as i32)); cx.p.textc(T::ui(11.0).col(pal::DIM), q.x + 14.0 + w, q.y + 14.0, "fps"); if !h.show_perf { return }
        cx.p.textc(T::ui(11.0).col(pal::DIM).right(), q.r() - 13.0, q.y + 14.0, &format!("GPU {:.1} ms", h.gpu_ms)); let g = r(q.x + 10.0, q.y + 26.0, q.w - 20.0, 28.0); let bw = g.w / 64.0; for i in 0..64 { let v = self.an.hist.0[(self.an.hist_i + i) % 64]; let k = (v / 33.3).clamp(0.02, 1.0); cx.p.rect(r(g.x + i as f32 * bw, g.b() - g.h * k, bw, g.h * k), 0.0, fade(if v < 17.5 { pal::HEALTH } else if v < 22.0 { pal::AMBER } else { pal::CORAL }, 0.8)) } cx.p.line(vec2(g.x, g.b() - g.h * 0.5), vec2(g.r(), g.b() - g.h * 0.5), 1.0, fade(pal::WHITE, 0.35));
    }
}
pub(crate) fn squall_moving(h: &HudState) -> bool { h.storm_label.to_ascii_lowercase().contains("moving") }
/// Rarity as a count of little stakes, so it does not rest on colour alone. `bot` is their foot; returns the width.
pub(crate) fn pips(p: &mut Painter, x: f32, bot: f32, rr: Option<Rarity>) -> f32 { let Some(v) = rr else { return 0.0 }; let c = mix(rar(rr), pal::TEXT, 0.35); for i in 0..=(v as usize) { p.stake(x + i as f32 * 5.0, bot, 3.4, 9.0, 3.4, c) } pips_w(rr) }
pub(crate) fn pips_w(r: Option<Rarity>) -> f32 { r.map_or(0.0, |v| (v as usize + 1) as f32 * 5.0) }
pub(crate) const PIECE_ICON: [Icon; 4] = [Icon::Wall, Icon::Floor, Icon::Ramp, Icon::Pyramid];
/// Typical magazine size, only for the low-ammo tint.
pub(crate) fn mag_hint(k: ItemKind) -> u32 { use ItemKind::*; match k { AssaultRifle | Smg => 30, Pistol => 16, PumpShotgun | Sniper => 5, TacShotgun => 8, _ => 3 } }
