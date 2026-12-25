//! What the display remembers between two pictures: every number that rolls, every sign that fades. `track` runs on every screen, before anything is drawn,
//! and is the only place that changes `self.an`; the other files here only read it.
use super::*;

impl Ui {
    /// Animation state that must advance on every screen.
    pub(crate) fn track(&mut self, cx: &mut Cx) {
        let (h, dt, st) = (cx.h, cx.dt, self.still); let a = &mut self.an; let (hp, sh) = (h.health.clamp(0., 100.), h.shield.clamp(0., 100.)); let up = |v: f32| v.ceil().max(0.0) as u32; let mv = if st { 9.0 } else { dt }; /* reduced motion: things are where they will stay, at once */ let held = |i: usize| h.slots[i].item.map(|k| (k, h.slots[i].rarity)); let pk = |k: PieceKind| (k as usize).min(3);
        if !a.on { a.on = true; a.hp.snap(hp); a.sh.snap(sh); a.hp_n.snap(up(hp)); a.sh_n.snap(up(sh)); a.mag.snap(rounds(h)); a.reserve.snap(h.reserve); a.kills.snap(h.kills); a.alive.snap(h.alive); a.sel = h.selected; a.last_slot = h.selected.clamp(1, 5); a.sel_t = 9.0; a.build_k = h.build_mode as u8 as f32; a.air_k = h.altitude.is_some() as u8 as f32; a.kills_t = 9.0; a.deny_t = 9.0; a.spec_t = 9.0; a.cell_t = [9.0; 4]; a.crack_t = [9.0; 4]; a.heal_t = 9.0; a.res_t = [9.0; 3]; a.slot_t = [9.0; 5]; a.gone_t = [9.0; 5]; a.sink = 40.0;
            for i in 0..3 { a.res[i].snap(h.res[i]) } for i in 0..5 { a.had[i] = held(i) } for i in 0..6 { a.raise[i] = (h.selected as usize == i) as u8 as f32 } a.piece = h.build_piece; if let Some(k) = h.build_piece { a.piece_k[pk(k)] = 1.0 } a.mat = h.build_mat.map_or(0, |m| m as u8).min(2); a.mat_k[a.mat as usize] = 1.0 }
        // vitals; each shield cell that fills up flashes once
        for i in 0..4 { a.cell_t[i] += dt; a.crack_t[i] += dt; let (lo, full) = (i as f32 * 25.0, (i + 1) as f32 * 25.0); if a.sh.goal < full && sh >= full { a.cell_t[i] = 0.0 } if a.sh.goal > lo + 0.5 && sh <= lo + 0.01 { a.crack_t[i] = 0.0 } } a.heal_t += dt; if hp > a.hp.goal + 0.9 { a.heal_t = 0.0 } a.hp.update(hp, dt); a.sh.update(sh, dt); if st { a.hp.rest(); a.sh.rest() } a.hp_n.set(up(hp), dt, st); a.sh_n.set(up(sh), dt, st);
        // what is in hand
        a.sel_t += dt; if a.sel != h.selected { a.sel = h.selected; a.sel_t = 0.0; a.mag.snap(rounds(h)); a.reserve.snap(h.reserve) } if (1..=5).contains(&h.selected) { a.last_slot = h.selected } a.mag.set(rounds(h), dt, st); a.reserve.set(h.reserve, dt, st); for i in 0..6 { step(&mut a.raise[i], h.selected as usize == i, 0.12, mv) }
        for i in 0..5 { a.slot_t[i] += dt; a.gone_t[i] += dt; if a.had[i] != held(i) { a.gone[i] = a.had[i]; a.gone_t[i] = 0.0; a.had[i] = held(i); if a.had[i].is_some() { a.slot_t[i] = 0.0 } } }
        for i in 0..3 { a.res_t[i] += dt; let d = h.res[i] as i64 - a.res[i].v as i64; if a.res[i].set(h.res[i], dt, st) { let d = d.clamp(-9999, 9999) as i32; a.res_d[i] = if a.res_t[i] < 0.9 && d.signum() == a.res_d[i].signum() { a.res_d[i] + d } else { d }; a.res_t[i] = 0.0 } }
        a.kills_t += dt; if a.kills.set(h.kills, dt, st) { a.kills_t = 0.0 } a.alive_t += dt; if a.alive.set(h.alive, dt, st) && h.alive == 5 { a.alive_t = 0.0 }
        // building
        step(&mut a.build_k, h.build_mode, BASE, mv); a.piece = h.build_piece.or(a.piece); for (i, k) in [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid].into_iter().enumerate() { step(&mut a.piece_k[i], h.build_piece == Some(k), 0.10, mv) } if let Some(m) = h.build_mat { let m = (m as usize).min(2); a.mat = rack::spends(&h.res, m).unwrap_or(m) as u8 } for i in 0..3 { step(&mut a.mat_k[i], h.build_mode && a.mat as usize == i, 0.10, mv) }
        a.deny_t += dt; if h.build_denied > a.deny + 0.01 { a.deny_t = 0.0; a.deny_why = h.build_refusal } else if a.deny_t < 0.1 { a.deny_why = a.deny_why.or(h.build_refusal) } a.deny = h.build_denied; step(&mut a.edit_k, h.edit.is_some(), 0.10, dt); if h.edit.is_some() { a.edit.clone_from(&h.edit) } let n = a.edit.as_ref().map_or(0, |e| e.cells.len()); if a.cell_k.len() != n || a.edit_k == 0.0 { a.cell_k = vec![0.0; n] } if let Some(e) = &a.edit { for (i, k) in a.cell_k.iter_mut().enumerate() { step(k, e.selected.get(i).copied().unwrap_or(false), FAST, dt) } }
        let aim = h.strengths.iter().find(|s| s.aimed && s.max_hp > 0.0 && s.hp.is_finite()); step(&mut a.str_k, aim.is_some() && h.edit.is_none(), 0.12, dt); if let Some(s) = aim { let v = (s.hp / s.max_hp * 100.0).clamp(0., 100.); if a.str.map(|o| o.piece) != Some(s.piece) { a.str_bar.snap(v) } a.str = Some(*s); a.str_bar.update(v, dt) }
        // moods
        step(&mut a.storm_k, h.in_storm, SLOW, dt); step(&mut a.squall_k, squall_moving(h), SLOW, dt); let won = h.ending.as_ref().is_some_and(|e| e.won); /* no danger any more */ glide(&mut a.low_k, if won { 0.0 } else { crate::low_health::strength(hp) }, 0.3, dt); step(&mut a.air_k, h.altitude.is_some() && h.spectating.is_none(), SLOW, dt); step(&mut a.end_k, h.ending.as_ref().is_some_and(|e| e.age > if e.won { 0.02 } else { 0.4 }), SLOW, dt);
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
    pub(super) fn want_hint(&self, h: &HudState) -> Option<Hint> {
        if h.spectating.is_some() || h.ending.is_some() || h.screen != Screen::Playing || h.edit.is_some() { return None } let a = &self.an; let k = &self.keys; let mk = |key: &str, text: String, bad| Some(Hint { key: key.into(), text, bad }); let m = a.mat as usize % 3; let deny = a.deny_t < 0.9;
        if h.build_mode { /* the game takes the next material by itself, so only empty pockets are news */ if rack::spends(&h.res, m).is_none() { return mk(&k.pickaxe, if h.res.iter().all(|n| *n == 0) { "No material left, harvest some" } else { "Not enough material, harvest some" }.into(), true) }
            return if !deny { None } else { mk("", if a.deny_why == Some(BuildRefusal::NoSupport) { "Nothing to stand on here" } else { "Blocked, something is in the way" }.into(), true) } }
        let v = (h.selected as usize).checked_sub(1).and_then(|i| h.slots.get(i)); if v.is_some_and(|s| s.is_gun) && rounds(h) == 0 && h.progress.is_none() { return if h.reserve > 0 { mk(&k.reload, "Reload".into(), false) } else { mk("", "Out of rounds".into(), true) } }
        // refused outside build mode: a cure that would do nothing
        if deny && v.is_some_and(|s| s.item.is_some() && !s.is_gun) { return mk("", "It would do nothing now".into(), true) } None
    }
}
