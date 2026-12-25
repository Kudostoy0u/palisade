//! Second step: the camera, and everything the renderer draws, in a match (`Stage::build`) or in the lobby (`Hall`).
use super::*;

impl Game {
    pub(super) fn picture(&mut self, input: &mut Input, f: FrameIn, running: bool) -> Camera {
        let t1 = std::time::Instant::now(); let s = &mut self.scene; let aspect = f.size.x / f.size.y.max(1.0);
        s.instances.clear(); s.skinned.clear(); s.bones.clear(); s.prev_bones.clear(); s.particles.clear(); s.decals.clear(); s.lights.clear(); s.hulls.clear(); s.movers.clear(); s.pushes.clear(); s.storm = None; s.time = self.time; s.dt = f.dt; s.hurt = 0.0; s.heal = 0.0; s.scope = 0.0; s.thermal = false; s.clear = 0.0; s.saturation_loss = 0.0; s.blow = [0.0; 4]; s.cut = std::mem::take(&mut self.cut);
        s.light = None; // the lobby's evening stays in the lobby; it sets its light anew in every frame
        let vdt = if running { f.dt*self.m.as_ref().and_then(|m|m.playback.as_ref()).map_or(1.,|r|r.rate().min(4.)) } else { 0.0 };
        if let Some(m) = &mut self.m {
            if std::mem::take(&mut m.cut) { s.cut = true; m.rig.snap() }
            let mut cam = m.camera(vdt, &self.cfg.prefs.base, &|eye, head| self.ending.clear(eye, head)); cam = self.ending.camera(cam, m, vdt); self.cmds.extend(self.ending.hide().map(|i| (i, false))); if let Some((feet, cam)) = self.ending.victory() { self.fx.victory(feet, cam) } s.cut |= m.rig.cut && !self.fly.active() && !self.ending.travelling(); s.cut |= self.ending.take_cut(); if self.fly.active() { cam = self.fly.apply(cam, f.dt) } m.rig_view = self.cam_override.is_none() && !self.fly.active() && !self.ending.travelling(); if let Some(r)=&m.playback{
                if r.lens!=0 {cam=r.camera(m,cam); m.rig_view=false;}
            }
            if let Some(c) = self.cam_override { cam = c }
            // a scripted camera that appears, ends or jumps: the renderer must drop its history, once
            let (on, l) = (self.cam_override.is_some(), &self.last_cam); s.cut |= on != self.scripted || on && (l.pos.distance(cam.pos) > 1.0 || l.rot.angle_between(cam.rot) > 0.35); self.scripted = on;
            s.thermal = m.rig_view && m.rig.scope > 0.0 && m.viewed().held() == Some(pal_core::ItemKind::Revolver);
            s.cam = cam; self.stage.canvas = self.ending.glider(); self.stage.canvas_chosen = self.ending.canvas_chosen(); self.stage.trail = crate::connect::lobby::locker::trail(&self.cfg); self.stage.build(m, &self.assets, &cam, aspect, vdt, self.time, &mut self.fx, s, &mut self.cmds); self.ending.dress(&self.assets, aspect, s); let body = m.rig_view.then(|| m.viewed().mv.pos); let own = m.live_view() && m.me().alive; if let Some(l) = &mut m.extra.sandbox { l.hands(&m.sim, &self.stage); if own { l.own(&m.sim, ME, m.yaw, m.pitch, s) } } m.extra.draw(&m.sim, &self.assets.world, &self.assets.reg, body, vdt, m.alpha, &cam, aspect, &self.stage.shaking, &mut self.fx, s, &mut self.cmds);
            let a = m.viewed(); s.hurt = self.track.hurt * 0.45; s.heal = self.track.heal; s.scope = m.rig.scope; s.clear = self.ending.reach(&cam, m).unwrap_or(m.rig.reach()); s.open = if m.rig.slim { m.rig.open() } else { 0.0 }; s.girth = 0.0; if let Some(w) = m.extra.vehicle.as_ref().and_then(|v| v.watched()) { (s.clear, s.open, s.girth) = w } s.holes = if m.rig_view { m.rig.holes() } else { Default::default() };
            if self.cam_override.is_some() || m.playback.as_ref().is_some_and(|r|r.lens!=0) { s.clear = 0.0;s.open=0.;s.scope=0.; } // a script's own camera: walls between it and the player stay whole
            s.saturation_loss = if !m.me().alive && m.view_of == ME { 0.0 } else { math::remap(a.health, 5.0, 35.0, 0.45, 0.0) };
            for (actor, worn) in self.stage.flown.drain(..) { if let Some(a) = &mut self.audio { a.glider(actor, worn) } }
            for (actor, pos, surface, loud) in self.stage.steps.drain(..) { let e = GameEvent::Footstep { actor, pos, surface, loud }; self.fx.event(&e, &cam, m.view_of); if self.cfg.prefs.base.sound_ring || self.cfg.prefs.base.captions { self.options.heard(&e, m.view_of, cam.pos, 0.0) } if let Some(a) = &mut self.audio { a.event(&e, m.view_of) } }
            self.fx.set_biome(Some(self.sound.biome(cam.pos))); let t2 = std::time::Instant::now(); let phys = &m.sim.phys; self.fx.update_with(vdt * m.cfg.time_scale.min(4.0), self.time, &|x, z| phys.ground(x, z), &|a, b| phys.line_clear(a, b, |_| false), s); s.close_holes(); self.timing.fx_ms = ms(t2);
        } else {
            let mouse = if f.size.x > 0.0 { (input.mouse / f.size * 2.0 - 1.0).clamp(Vec2::NEG_ONE, Vec2::ONE) } else { Vec2::ZERO }; let hf = &self.assets.world.terrain.hf;
            self.front.tick(f.dt);
            if let Some(hall) = &mut self.hall {
                let (guests, aspect) = (self.front.guests(), f.size.x / f.size.y.max(1.0));
                let (backdrop, part) = (self.hud.lobby.locker.backdrop, self.hud.lobby.locker.part);
                let sale = (self.front.page() == LobbyPage::Shop).then(|| crate::hall::Sale { store: &self.hud.lobby.store, shown: self.ui.shop_stand(), canvas: self.ending.glider(), wear: crate::connect::wardrobe::wear(&self.cfg), still: self.cfg.prefs.base.reduced_motion });
                let wish = crate::hall::Wish { sale, page: self.front.page(), part, outfit: self.cfg.outfit, backdrop, guests: &guests, pointer: mouse, aspect };
                let canvas = crate::hall::Canvas { colours: self.ending.glider(), chosen: self.ending.canvas_chosen() };
                hall.dress(crate::connect::wardrobe::wear(&self.cfg), canvas);
                let before = hall.performs();
                s.cam = hall.draw(&self.assets, &wish, f.dt, self.time, s);
                if matches!(wish.page, LobbyPage::Locker | LobbyPage::Shop) && self.ui.inspect_zoom > 0.0 {
                    let h = (s.cam.fov_y * 0.5).tan();
                    let focus = self.ui.inspect_anchor * (h * self.ui.inspect_zoom / (1.0 + self.ui.inspect_zoom));
                    let dir = vec3(focus.x * aspect, -focus.y, -1.0).normalize();
                    s.cam.rot *= Quat::from_rotation_arc(Vec3::NEG_Z, dir);
                    s.cam.fov_y = 2.0 * (h / (1.0 + self.ui.inspect_zoom)).atan();
                }
                if let Some(audio) = &mut self.audio {
                    crate::connect::gestures::at_home(before, hall.performs(), &s.cam, |what, at| audio.emote(what, at));
                }
            } else {
            self.lobby.wear = crate::connect::wardrobe::wear(&self.cfg); self.lobby.places.show(self.social.home(crate::connect::home::view(&self.cfg)).places); self.lobby.aside = if self.screen == Screen::Settings { ((2.3 - f.size.x / f.size.y.max(1.0)) / 0.7).clamp(0.0, 1.0) } else { 0.0 }; s.cam = self.lobby.build(&self.assets, self.cfg.outfit, mouse, f.dt, self.time, s);
            }
            self.fx.update(f.dt, self.time, &|x, z| hf.height(x, z), s);
        }
        let cam = s.cam; self.last_cam = cam; self.timing.anim_ms = self.stage.anim_ms; self.timing.posed = self.stage.posed; self.timing.scene_ms = ms(t1) - self.timing.fx_ms - self.timing.anim_ms;
        cam
    }
}
