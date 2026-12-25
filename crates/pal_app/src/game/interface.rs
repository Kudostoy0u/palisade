//! Third step: what the interface is told and what it answers. Fourth step: what is heard.
use super::*;

impl Game {
    pub(super) fn interface(&mut self, input: &mut Input, f: FrameIn, cam: Camera) {
        self.ui.reel=self.reel_overlay();let t3 = std::time::Instant::now(); let h = &mut self.hud; h.screen = self.screen; h.size = f.size; h.scale = f.scale; h.time = self.time; h.dt = f.dt; h.fps = f.fps; h.gpu_ms = f.gpu_ms; h.show_perf = self.show_perf; h.frames = self.pace.stats; h.cam = cam; h.settings = self.cfg.prefs.base; h.mouse = input.mouse; h.mouse_down = input.ui_down; h.mouse_clicked = input.ui_clicked;
        if self.screen == Screen::Playing { h.mouse_down = false; h.mouse_clicked = false }
        if self.screen == Screen::Loading { h.loading = ("Boarding the Courier".into(), (h.loading.1 + f.dt * 0.6).min(0.95)) } else { h.loading.1 = 0.0 }
        if let Some(m) = &self.m { self.track.fill(h, m, &cam, input); self.scene.blow = crate::blows::Blows::light(&h.blows) } self.options.hud(&self.cfg.prefs.base, &cam, f.dt, h); if self.screen == Screen::Settings { self.options.easier = self.guide.first.easier(self.cfg.prefs.base.skill); h.options = self.options.view(&self.cfg.prefs, input) }
        if let Some(m) = &self.m { crate::connect::downs::help(m, input, self.ending.matches(), h) }
        self.ending.fill(h, self.m.as_ref()); h.emote_wheel = crate::connect::gestures::wheel(input); if h.emote_wheel.is_some() { h.crosshair = false }
        (h.lesson, h.loot) = if self.m.is_some() { (self.guide.parts(input), self.guide.loot()) } else { (vec![], None) };
        h.team = self.m.as_ref().map_or_else(Vec::new, |m| m.cfg.lineup.mates(crate::play::ME, &m.sim.actors, |i| m.pose(i).pos));
        if let Some(a) = &mut self.audio { a.mates(h.team.iter().map(|mate| mate.actor)) }
        if self.m.is_none() { h.home = self.social.home(self.front.home(&self.cfg)); self.lobby.places.mark(&mut h.home.places) }
        h.social = if self.screen == Screen::Menu { self.front.social() } else { Default::default() };
        if let Some(hall) = self.hall.as_ref().filter(|_| self.m.is_none()) {
            h.lobby = self.front.view(&self.cfg, &h.home);
            self.ending.lobby(&mut h.lobby, &h.social.name, h.home.mode.build);
            self.front.shelve(self.ending.profile(), &self.cfg, &mut h.lobby);
            hall.mark(&self.front.guests(), &mut h.lobby.discs);
        }
        if let Some(g) = self.m.as_ref().and_then(crate::connect::scope::view) { self.ui.glass = g } if let Some(m) = &self.m { self.ui.scope_step = m.rig.scope_in }
        if self.m.is_none() { if let Some(a) = &mut self.audio { a.lobby(&h.lobby) } }
        let acts = self.ui.frame(h, &mut self.scene.ui); if let Some(f) = self.ui.show_file.take() { crate::version::show_in_finder(&f) } if self.no_hud || self.m.as_ref().and_then(|m|m.playback.as_ref()).is_some_and(|r|r.clean && !r.ended) { self.scene.ui.verts.clear(); self.scene.ui.cmds.clear() } self.veil.draw(f.size, &mut self.scene.ui); self.timing.ui_ms = ms(t3);
        self.ending.beats(self.ui.take_ending()); let sounds = self.ui_sounds.follow(&self.hud, self.ui.take_refused(), self.ending.sounds()); if let Some(a) = &mut self.audio { for x in sounds { a.ui_sound(x) } }
        if let Some(s) = &mut self.audio { s.screen(self.screen); for a in &acts { s.ui_action(a) } } for a in acts { self.ui_action(a, input) }
        let beats = self.ui.take_down(); if let Some(a) = &mut self.audio { beats.into_iter().map(crate::connect::downs::sound).for_each(|s| a.ui_sound(s)) }
    }

    pub(super) fn hear(&mut self, f: FrameIn, cam: Camera) {
        let hear = self.m.is_some() && (self.cfg.prefs.base.sound_ring || self.cfg.prefs.base.captions); let heard = (hear || self.audio.is_some()).then(|| match &self.m { Some(m) => self.sound.sample(m, &self.assets, &cam, f.dt), None => self.sound.menu() });
        if let (true, Some((_, amb))) = (hear, &heard) { self.options.hum(&amb.chests, cam.pos); if let Some((m, l)) = self.m.as_ref().and_then(|m| Some((m, m.extra.vehicle.as_ref()?))) { self.options.engines(&l.v.snapshots, l.v.aboard(m.view_of), cam.pos) } }
        if let (Some(audio), Some((mood, amb))) = (&mut self.audio, heard) {
            let (y, _) = math::dir_to_yaw_pitch(cam.fwd()); let vel = self.m.as_ref().map_or(Vec3::ZERO, |m| m.viewed().mv.vel); let mut st = self.cfg.prefs.base; let quiet = if self.m.as_ref().and_then(|m|m.playback.as_ref()).is_some_and(|r|r.rate()==0. || r.target>r.ticks){0.}else if self.focused { st.master } else { st.master * st.unfocused }; st.volume *= quiet; st.music *= quiet; if self.screen == Screen::Paused { st.volume *= 0.35 }
            if let Some(m) = &self.m { m.extra.sound(&m.sim, m.view_of, audio);
                // what stands around the player throws far shots back: one ray a frame
                let phys = &m.sim.phys; audio.look_around(|from, dir, max| phys.raycast(from, dir, max, |_| false).map(|h| (h.pos, !matches!(h.owner, pal_core::phys::Owner::Terrain)))) }
            audio.set_ambience(st.ambience); audio.set_interface(st.interface_volume); let ear = Listener { pos: cam.pos, yaw: y, vel }; if self.opts.sound.is_some() && self.opts.no_window { audio.update_dt(f.dt, &ear, &st, mood, amb) } else { audio.update(&ear, &st, mood, amb) } if hear { let o = &mut self.options; audio.ticking(|p, k| o.ticking(p, k)) }
        }
    }
}
