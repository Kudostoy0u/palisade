//! First step of a frame: the match goes on by as many ticks as fit, and everybody who listens to its events hears them: picture, effects, sound, vibration.
use super::*;

impl Game {
    pub(super) fn simulate(&mut self, input: &mut Input, f: FrameIn) -> bool {
        let gate = match self.screen { Screen::Playing => Gate::Full, Screen::Map | Screen::Inventory => Gate::MoveOnly, _ => Gate::None };
        let running = !matches!(self.screen, Screen::Paused | Screen::Loading) && !(self.screen == Screen::Settings && self.back == Screen::Paused) || self.m.as_ref().is_some_and(|m| m.net.is_some()); // nobody can pause a match with other people
        if self.next.is_none() { if let Some(e) = self.m.as_ref().filter(|m|m.playback.is_none()).and_then(|m| m.net.as_ref()).and_then(|n| n.lost()) { crate::warn!("online", "{e}"); self.error = Some(e); self.request(Next::Menu, input) } }
        let rate=self.m.as_ref().and_then(|m|m.playback.as_ref()).map_or(1.,|r|r.rate());
        let running=running&&rate>0.;
        if let Some(m) = &mut self.m {
            if self.screen == Screen::Playing { let slow = if m.live_view() && input.using().device() == Device::Pad && input.stick_turn() != Vec2::ZERO { let c = &self.last_cam; let (yaw, pitch) = math::dir_to_yaw_pitch(c.fwd());
                    let t: Vec<aim::Target> = m.sim.actors.iter().filter(|a| a.alive && a.id != ME && a.mv.mode != MoveMode::Transport && a.mv.pos.distance_squared(c.pos) < aim::RANGE * aim::RANGE).map(|a| aim::Target { feet: a.mv.pos, height: if a.mv.crouch { 1.25 } else { 1.8 }, radius: 0.4 }).collect();
                    aim::slowdown(&aim::AimView { eye: c.pos, yaw, pitch, fov_y: c.fov_y }, input.stick_turn(), &t, input.prefs().pad.aim_help, |a, b| m.sim.phys.line_clear(a, b, |_| false)) } else { 1.0 };
                let d = input.look(f.dt, &m.look_cx(slow)); if let Some(r)=&mut m.playback {if r.lens==2 {r.orbit+=d;r.orbit.y=r.orbit.y.clamp(-1.5,1.5)}}else{m.look(d)} } else { input.take_look(); }
            if running {
                m.advance(f.dt, input, gate, &self.cfg.prefs.base, &mut self.events); self.timing.ai_ms = m.cost.ai_ms; self.timing.sim_ms = m.cost.sim_ms; self.timing.ticks = m.cost.ticks;
                self.feel.tick(f.dt, m, &self.stage);
                let pad = input.using().device() == Device::Pad; let local = m.view_of; let cam = self.last_cam; let mut rays = 10; let hear = self.cfg.prefs.base.sound_ring || self.cfg.prefs.base.captions;
                // The squall reports each bite twice (StormDamage and an ownerless Damage); only the first makes a sound.
                let stormed: Vec<ActorId> = self.events.iter().filter_map(|e| if let GameEvent::StormDamage { actor } = e { Some(*actor) } else { None }).collect();
                for mut e in self.events.drain(..) { self.stage.refine(&mut e, &self.assets); if self.stage.owns_step(&e) { continue } self.stage.event(&e, &mut self.cmds); if let GameEvent::TransportStart = e { self.stage.depart(&m.sim, &mut self.cmds); self.fx.clear() } self.track.event(&e, m); if m.playback.is_none(){self.ending.event(&e, m); self.guide.event(&e, m.me().mv.pos);} if let GameEvent::Living(l) = &e { self.fx.living(l, &cam) } if pad { self.rumbles.extend(rumble_for(&e, local, m.viewed().mv.pos)) } self.feel.event(&e, m, &mut self.stage); if !matches!(e, GameEvent::ObjectDestroyed { .. }) && !crate::connect::watch::veiled(m, &e) { self.fx.event(&e, &cam, local) } if let (GameEvent::ChestOpened { pos }, Some(a)) = (&e, &mut self.audio) {
                        // What jumped out is lying (or still flying) right beside it: the best of it decides the sound.
                        if let Some(r) = m.sim.pickups.iter().filter(|p| p.pos.distance_squared(*pos) < 9.0 && !p.stack.item.is_ammo_or_res()).map(|p| p.stack.rarity).max_by_key(|r| *r as u8) { a.chest_rarity(*pos, r) }
                    }
                    let twice = matches!(e, GameEvent::Damage { target, by: None, .. } if stormed.contains(&target)); let occ = if rays > 0 && (hear || self.audio.is_some()) { source(&e, local).filter(|p| p.distance_squared(cam.pos) < 8100.0).map_or(0.0, |p| { rays -= 1; if m.sim.phys.line_clear(cam.pos, p + Vec3::Y * 0.3, |_| false) { 0.0 } else { 0.8 } }) } else { 0.0 }; if hear { self.options.heard(&e, local, cam.pos, occ) } if let Some(a) = self.audio.as_mut().filter(|_| !twice) { a.event_occluded(&e, local, occ) } }
                if let Some(a) = &mut self.audio { for (what, at) in crate::connect::gestures::sounds(&m.sim, m.cost.ticks, cam.pos) { a.emote(what, at) } }
                { let fx = &mut self.fx; crate::connect::gestures::dust(&m.sim, m.cost.ticks, &self.stage.actors, |at, away, small| fx.pat_dust(at, away, small));
                    crate::connect::gestures::steam(&m.sim, m.cost.ticks, &self.stage.actors, |rim| fx.steam(rim)); }
                if let Some(a) = &mut self.audio { self.feel.bodies(m, &mut |i, what, p| a.body(i, what, p, local)) }
                self.track.update(m, f.dt * (rate * m.cfg.time_scale).min(4.0));
                if m.playback.is_none(){self.guide.update(m, self.cfg.prefs.base.hints, f.dt); self.ending.update(m, f.dt, self.cfg.prefs.base.reduced_motion);}
            }
        }
        self.outcome(f.dt, input);
        running
    }
}
