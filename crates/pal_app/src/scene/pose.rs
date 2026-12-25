//! One figure's pose for this picture. Runs for many figures at the same time, so it changes nothing but his own `ActorVis`.
use super::*;

const HIT_FLASH_SECS: f32 = 0.033; // two frames; the arc, the marker and the numbers carry the hit

/// What all figures share while they are posed.
pub(super) struct Posing<'a> {
    pub m: &'a Match,
    pub a: &'a Assets,
    pub cam: &'a Camera,
    pub v: &'a View,
    pub dt: f32,
    pub frame: u32,
    pub try_glider: Option<u8>,
    pub canvas_chosen: bool,
}

impl Posing<'_> {
    pub fn pose(&self, i: usize, vis: &mut ActorVis) {
        let &Posing { m, a, cam, v, dt, frame, .. } = self;
        let sim = &m.sim;
        let ac = &sim.actors[i]; let mut p = m.pose(i); p.yaw = ac.gesture.body_yaw(p.yaw); vis.lag += dt; vis.flash = (vis.flash - dt / HIT_FLASH_SECS).max(0.0);
        let ladder = ac.mods.ladder.filter(|_| ac.mv.on_ladder && ac.alive && ac.action.kind == ActionKind::None && ac.ads < 0.05);
        if let Some(l) = ladder { p.yaw = (-l.inward.x).atan2(-l.inward.z) }
        if ac.alive { vis.dead_t = 0.0; vis.fall_t = 0.0 } else { vis.fall_t += dt; if ac.mv.grounded || vis.dead_t < 0.3 || ac.mv.swim.depth > 0.0 || vis.fall_t > 6.0 { vis.dead_t += dt } if i == crate::play::ME as usize && looks_at(cam, p.pos) { vis.dead_t = vis.dead_t.min(GONE_AT) } } // no fading in mid-air
        let hidden = ac.mv.mode == MoveMode::Transport || vis.dead_t >= GONE_AT + GONE_IN; let d = p.pos.distance(cam.pos); let me = i as u32 == m.view_of;
        let zoom = (cam.fov_y / 0.95).clamp(0.12, 1.0); let dd = d * zoom; // a scope brings far actors close again
        vis.visible = !hidden && dd < 420.0 && (me || v.sees(p.pos + Vec3::Y, 2.6) || d < 30.0) && (me || !m.rig_view || m.rig.shows(&sim.phys, &ac.mv));
        let gliding = ac.mv.mode == MoveMode::Glide; let framed = gliding && a.wings.of(crate::wings::Flier { choice: self.try_glider.filter(|_| me).or(ac.wear.glider), outfit: ac.outfit, bot: ac.bot.then_some(ac.id), canvas: me && self.canvas_chosen }).is_some(); vis.anim.set_glider_frame(framed); vis.anim.set_outfit(ac.outfit); if gliding && vis.canopy.is_none() && !framed { vis.canopy = a.wing.clone().map(|w| Box::new(Canopy::new(w))) }
        if let Some(c) = vis.canopy.as_mut().filter(|c| gliding || c.visible()) { let ai = sim.anim_input(i as u32); c.update(dt, gliding, ai.vel_local, ai.yaw_rate, !vis.visible || dd > 110.0) }
        if hidden { crate::connect::cape::off(&mut vis.cape); crate::connect::hair::off(&mut vis.hair); vis.stepping = false; vis.step = None; vis.prev_root = None; vis.fresh = false; vis.lag = 0.0; return }
        let (detail, every) = if me { (0, 1) } else if !vis.visible { (2, 6) } else if dd < 28.0 { (0, 1) } else if dd < 55.0 { (1, 1) } else if dd < 110.0 { (1, 2) } else if dd < 220.0 { (2, 3) } else { (2, 4) };
        vis.stepping = vis.visible && every == 1; vis.air = if ac.mv.grounded && ac.mv.mode == MoveMode::Ground { vis.air + dt } else { 0.0 };
        let seat = m.extra.vehicle.as_ref().and_then(|v| v.v.seat_pose(i as u32, p.yaw, m.alpha));
        vis.root = seat.map_or_else(|| Mat4::from_translation(p.vis) * Mat4::from_rotation_y(p.yaw), |s| Mat4::from_rotation_translation(s.rot, s.pos)); vis.detail = detail; vis.seated = seat.is_some();
        // Respawn or teleport: nobody runs this fast, so no motion vectors and no blending across the gap.
        if vis.prev_root.is_some_and(|r| r.w_axis.truncate().distance(p.vis) > 8.0 + ac.mv.vel.length() * dt * 3.0) { vis.fresh = false; vis.prev_root = None; vis.prev_item = None; vis.prev_pack = None; vis.prev_glider = None }
        let lag = vis.lag; if !vis.fresh { crate::connect::cape::off(&mut vis.cape); crate::connect::hair::off(&mut vis.hair); vis.anim.reset(); vis.cue = Default::default() }
        if !vis.fresh || (frame as usize + i) % every == 0 {
            let mut ai = sim.anim_input(i as u32); ai.yaw = p.yaw; ai.aim_pitch = p.pitch + p.recoil.x;
            // Under a cargo line the left hand holds the handle. Every frame, also with nothing, or he would hang for ever; the pickaxe is put away (`stowed` below), a gun stays in the right hand.
            let body = m.extra.sandbox.as_ref().map(|s| s.sb.pose(i as u32, p.yaw)).filter(|b| crate::connect::RIDE || !matches!(b, pal_core::sandbox::BodyPose::Ride { .. })); if matches!(body, Some(pal_core::sandbox::BodyPose::Ride { .. })) && ai.hold == Hold::Pickaxe { ai.hold = Hold::Empty }
            vis.anim.set_body_pose(body);
            vis.anim.set_ladder(ladder.map(|l| p.vis.y - l.bottom.y));
            if ladder.is_some() { ai.hold = Hold::Empty }
            // The folded pad hangs from a straight arm; thrown by a pad, he falls free with both hands empty.
            if ac.held() == Some(ItemKind::LaunchPad) { if ac.action.kind == ActionKind::None { ai.hold = Hold::Empty } if m.extra.sandbox.as_ref().is_some_and(|s| s.sb.thrown(sim, i as u32)) { ai.mode = MoveMode::Skydive } }
            // Impacts come from the event stream, so they are seen exactly once however ticks and frames line up.
            ai.land_impact = std::mem::take(&mut vis.land);
            let gun = if detail < 2 && ac.build_piece.is_none() && ac.edit.is_none() { ac.held().filter(|k| k.is_gun() || *k == ItemKind::Grappler) } else { None };
            vis.anim.set_gun(gun.map(|k| a.ids.guns[k as usize].as_ref().map_or_else(|| { let s = crate::assets::weapon_sockets(k); pal_character::GunRig { fore: pal_character::Fore::of(k.mesh_name()), left: s.left_hand, sight: s.sight.y, ..Default::default() } }, |g| g.rig))); vis.anim.set_back(a.ids.racks.backs.room(ac.outfit, &ac.wear)); vis.anim.set_loaded(ac.held_stack().is_none_or(|s| s.mag > 0)); vis.anim.set_spin(ac.spin); let inv = vis.root.inverse(); let root = vis.root;
            let ground = |x: f32, z: f32| crate::feel::ground_at(&sim.phys, root, inv, !ac.alive, x, z);
            vis.cue.drive(&mut vis.anim, p.yaw, ac.held()); if m.staged && (me || m.posed.iter().any(|p| p.0 == i as u32)) || m.won_for.is_some() && (me || sim.mates(m.view_of, i as u32)) { vis.anim.at_ease() } let inv = vis.root.inverse(); vis.anim.set_strike(ac.strike.filter(|_| sim.blow_steps).map(|(p, n)| (inv.transform_point3(p), inv.transform_vector3(n)))); vis.anim.set_emote_mate(ac.gesture.now.and_then(|g| g.mate).and_then(|n| sim.actors.get(n as usize)).map(|n| inv.transform_point3(n.mv.pos))); if sim.blow_steps { vis.anim.set_step(Some(inv.transform_vector3(ac.step))) } vis.anim.set_swim(crate::connect::swim::pose(&ac.mv));
            // whoever helps and whoever is helped reach for each other: the other one's place and yaw in this figure's frame
            let mate = sim.reviving(i as u32).or_else(|| sim.down_view(i as u32).and_then(|d| d.reviver)); vis.anim.set_mate(mate.map(|o| { let o = m.pose(o as usize); (inv.transform_point3(o.vis), math::wrap_angle(o.yaw - p.yaw)) }));
            if let Some(s) = &seat { if s.role == pal_core::vehicle::SeatRole::Driver { ai.aim_pitch = 0.05 } /* eyes on the way, not on the ground: the chase camera looks down */ vis.anim.update_seated(&ai, s, vis.lag.min(0.2), detail) } else { vis.anim.update(&ai, vis.lag.min(0.2), detail, &ground) } vis.lag = 0.0;
            vis.fresh = true;
        } else { vis.anim.freeze() }
        // people in seats may wear another mesh; there is no wind in the water
        let dist = (vis.visible && every == 1 && !vis.seated).then_some(if me { 0.0 } else { dd }); let wind = if ac.mv.swim.depth > 0.0 { pal_cloth::Wind::CALM } else { pal_cloth::Wind::default() };
        crate::connect::hair::comb(&mut vis.hair, a, ac.outfit, dist, &vis.anim.palette, vis.root, wind, lag);
        if let Some(w) = &a.cape {
            let ground = sim.phys.raycast(p.vis + Vec3::Y * 0.7, Vec3::NEG_Y, 2.2, |_| false).map(|h| (h.pos, h.nrm)); let dist = (vis.visible && every == 1 && !vis.seated && a.ids.racks.backs.worn(ac.outfit, &ac.wear).is_none()).then_some(if me { 0.0 } else { dd });
            let wearer = crate::connect::cape::Wearer { outfit: ac.outfit, dist, bones: &vis.anim.palette, root: vis.root, ground, water: (ac.mv.swim.depth > 0.0).then_some(ac.mv.swim.level) }; crate::connect::cape::dress(&mut vis.cape, Some(w), &wearer, sim.time, lag);
        }

    }
}

/// The player's own body stays whole as long as the camera looks at it.
fn looks_at(cam: &Camera, p: Vec3) -> bool { let to = p - cam.pos; let d = to.length(); d < 40.0 && to.dot(cam.fwd()) > 0.35 * d }
