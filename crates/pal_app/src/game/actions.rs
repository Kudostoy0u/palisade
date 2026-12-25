//! What the player asks for: keys that work on every screen, and what was pressed in the interface (`UiAction`). A new button of a menu acts here.
use super::*;

impl Game {
    pub(super) fn hotkeys(&mut self, dt: f32, input: &mut Input) {
        if self.theatre.open || self.m.as_ref().is_some_and(|m|m.playback.is_some()){return}
        input.configure(&self.cfg.prefs); input.gesture_slots = crate::connect::gestures::places(&self.cfg.prefs); crate::connect::gestures::remember(&mut self.cfg.prefs, input); input.in_menu = self.screen != Screen::Playing; input.gesture_home = self.gestures_at_home().then(|| pal_ui::emote_wheel_place(&self.hud)); let nav = input.menu(dt);
        if self.using != Some(input.using()) { self.using = Some(input.using()); self.ui.keys = keys(input) }
        self.ui.minimap_rotate = self.cfg.prefs.base.minimap_turns; self.ui.minimap_range = self.cfg.prefs.base.minimap_range;
        if self.vision != self.cfg.prefs.base.vision { self.vision = self.cfg.prefs.base.vision; self.ui.recolour = recolour(self.vision) }
        if let Some(e) = input.take_gesture() { match &mut self.hall { Some(hall) => hall.perform(e), None => self.lobby.perform(e) } }
        if input.hit(Act::Perf) { self.show_perf = !self.show_perf } if input.hit(Act::Fullscreen) { self.toggle_fullscreen = true } if input.hit(Act::Screenshot) { self.want_shot = true }
        let (menu, map, inv) = (input.hit(Act::Menu) || nav.back, input.hit(Act::Map), input.hit(Act::Inventory));
        match self.screen {
            Screen::Playing => { let dead = self.m.as_ref().is_some_and(|m| m.dead_for.is_some());
                if menu { self.go(Screen::Paused, input) } else if map { self.go(Screen::Map, input) } else if inv && !dead { self.go(Screen::Inventory, input) }
                else if dead { if let Some(m) = &mut self.m { if input.hit(Act::Fire) { m.cycle_spectate(1) } else if input.hit(Act::Ads) { m.cycle_spectate(-1) } } } }
            Screen::Paused => if menu { self.go(Screen::Playing, input) }, Screen::Map => if menu || map { self.go(Screen::Playing, input) }, Screen::Inventory => if menu || inv { self.go(Screen::Playing, input) },
            Screen::Settings => { self.options.listen(&mut self.cfg.prefs, input); self.options.update(dt, self.hud.fps, self.hud.gpu_ms, &mut self.cfg.prefs); if nav.tab != 0 { self.options.turn(nav.tab as i32, &mut self.cfg.prefs, input) }
                if nav.alt { if let Some((id, slot)) = self.ui.option_focus() { let a = if id >= 1000 { OptAction::Clear(id, slot) } else { OptAction::Reset(id) }; self.ui_action(UiAction::Opt(a), input) } }
                if menu && !self.options.close(&mut self.cfg.prefs, input) { self.leave_settings(input) } } Screen::Defeat => if menu { self.dismissed = true; self.go(Screen::Playing, input) },
            Screen::Menu if menu && self.ui.note.is_some() => self.ui.note = None,
            Screen::Menu if self.front.on => {
                // the panel of the party closes first; while a name is being written, letters turn no pages
                let page = if self.social.typing() || (menu && self.social.is_open()) { if menu { self.social.back(); } None } else if menu { self.ui.lobby_back() } else if nav.tab != 0 { self.ui.lobby_step(nav.tab.signum() as i8) } else { None };
                if let Some(act) = page { self.ui_action(act, input) }
                self.ui.shop_keys(nav.holding, input.stick_turn().x * dt * 3.0);
                if nav.alt { if let Some(act) = self.ui.shop_return(&self.hud.lobby.store) { self.ui_action(act, input) } }
            }
            Screen::Menu => if menu { self.social.back(); },
            _ => {}
        }
        if matches!(self.screen, Screen::Settings | Screen::Map) && nav.scroll != 0.0 { self.ui.scroll(nav.scroll * dt * 14.0) }
        if !matches!(self.screen, Screen::Playing | Screen::Loading) && input.capturing().is_none() { use pal_ui::Nav; for (on, n) in [(nav.nav.x < 0, Nav::Left), (nav.nav.x > 0, Nav::Right), (nav.nav.y < 0, Nav::Up), (nav.nav.y > 0, Nav::Down), (nav.accept, Nav::Accept)] { if on { self.ui.nav(n) } } }
    }

    pub fn ui_action(&mut self, a: UiAction, input: &mut Input) {
        match a {
            // from the last page of a match the way back leads to the party
            UiAction::Play => { use crate::connect::social::Go; if let Some(hall) = &mut self.hall { hall.pulse() } let party = self.social.value("party").is_some_and(|n| n > 1.0); if party && self.screen != Screen::Menu { self.request(Next::Menu, input) } else { match self.social.play() { Go::Solo => self.request(Next::Match, input), Go::To(j) => { self.going = Some(j); self.request(Next::Match, input) } Go::Wait => {} } } }
            UiAction::OpenSettings => { self.back = self.screen; self.go(Screen::Settings, input) }
            UiAction::Back => match self.screen { Screen::Settings => self.leave_settings(input), Screen::Defeat => { self.dismissed = true; self.go(Screen::Playing, input) } Screen::Map | Screen::Inventory | Screen::Paused => self.go(Screen::Playing, input), _ => {} },
            UiAction::Resume => { if self.screen == Screen::Defeat { self.dismissed = true } if self.m.is_some() { self.go(Screen::Playing, input) } }
            UiAction::QuitToMenu => self.request(Next::Menu, input), UiAction::Quit => { self.save(); self.guide.save(); self.ending.close(self.m.as_ref()); self.quit = true }
            UiAction::SetSettings(s) => self.cfg.prefs.set_base(s), UiAction::Opt(o) => { self.options.act(o, &mut self.cfg.prefs, input); if std::mem::take(&mut self.options.chose_opponents) { self.guide.first.choose() } } UiAction::SwapCommission(_) | UiAction::ToggleFinish(_) | UiAction::FinishesSeen => self.ending.log_action(a),
            UiAction::SetMarker(p) => {
                let same = self.track.marker.is_some_and(|marker| marker.distance(p) < 12.0);
                self.track.marker = (!same).then_some(p);
                // the mates land there and go there
                if let Some(m) = &mut self.m { m.set_wish(self.track.marker) }
            }
            UiAction::SwapSlots(a, b) => if let Some(m) = &mut self.m { m.swap_slots(a, b) }, UiAction::DropSlot(i) => if let Some(m) = &mut self.m { m.drop_slot(i) },
            UiAction::NextOutfit(d) => { let n = pal_character::OUTFITS_READY as i32; self.cfg.outfit = (self.cfg.outfit as i32 + d as i32).rem_euclid(n) as u8; self.ui.outfit = self.cfg.outfit as usize; self.lobby.celebrate(); if let Some(hall) = &mut self.hall { hall.celebrate() } self.save() }
            UiAction::Home(act) => if !self.social.home_act(act) { crate::connect::home::act(&mut self.cfg, act); self.save() }
            UiAction::Social(act) => if let Some(act) = self.front.social_act(act) { self.social.act(act) },
            UiAction::Lobby(LobbyAct::Turn(angle)) => if let Some(hall) = &mut self.hall { hall.turn(angle) },
            UiAction::Lobby(LobbyAct::Trade(act)) => {
                let sound = self.front.trade(self.ending.profile_mut(), &mut self.cfg, act);
                self.ui.outfit = self.cfg.outfit as usize;
                if let (Some(sound), Some(audio)) = (sound, &mut self.audio) { audio.ui_sound(sound) }
                if matches!(sound, Some(pal_audio::UiSound::Toggle | pal_audio::UiSound::Back)) { self.save() }
            }
            UiAction::Lobby(LobbyAct::Locker(LockerAct::Colour(place))) if self.front.on_canvas(&self.cfg) => {
                self.front.put_on_canvas(self.ending.profile_mut(), place)
            }
            UiAction::Lobby(LobbyAct::Quests(act)) => self.ending.quest(act),
            UiAction::Lobby(act) => {
                let worn = self.cfg.outfit;
                // what was put on the wheel is shown at once
                if let (LobbyAct::Locker(LockerAct::Wheel { gesture, .. }), Some(hall)) = (act, &mut self.hall) {
                    if let Some(gesture) = crate::connect::lobby::locker::gesture(&self.cfg, gesture) { hall.perform(gesture) }
                }
                if let Some(act) = self.front.act(&mut self.cfg, act) { self.social.act(act) }
                self.ui.outfit = self.cfg.outfit as usize;
                if let Some(hall) = self.hall.as_mut().filter(|_| worn != self.cfg.outfit) { hall.celebrate() }
                self.save()
            }
            UiAction::Click | UiAction::Hover => {} // sound only: see where the actions are drained
           
        }
    }
}
