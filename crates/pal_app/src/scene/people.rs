//! All figures in the picture: who is posed, then who is shown, with everything that hangs on him: what he holds, glider, trail, dust, water.
//! Something new on a figure: when it changes his pose it goes into pose.rs, when it is drawn or sends an effect into `Showing::show` here.
use super::*;

/// A hit brightens the body a little and briefly: the body stays readable, the hit mark and the numbers do the talking.
const HIT_FLASH: f32 = 0.15;
/// Where the light comes out of him.
const BODY: [J; 9] = [J::Head, J::Chest, J::Hips, J::HandL, J::HandR, J::ShinL, J::ShinR, J::FootL, J::FootR];

impl Stage {
    pub(super) fn actors(&mut self, m: &Match, a: &Assets, cam: &Camera, v: &View, dt: f32, time: f32, fx_sys: &mut Fx, out: &mut FrameScene) {
        let t = std::time::Instant::now(); let frame = self.frame;
        // 1. pose every actor that needs it, in parallel; far and unseen ones update less often
        let posing = Posing { m, a, cam, v, dt, frame, try_glider: self.try_glider, canvas_chosen: self.canvas_chosen };
        let job = |(i, vis): (usize, &mut ActorVis)| posing.pose(i, vis);
        if self.actors.len() > 6 { threads::frame_pool().install(|| self.actors.par_iter_mut().enumerate().with_min_len(3).for_each(job)) } else { self.actors.iter_mut().enumerate().for_each(job) }
        self.anim_ms = t.elapsed().as_secs_f32() * 1e3; self.drawn_actors = 0; self.steps.clear(); self.posed = self.actors.iter().filter(|v| v.fresh && v.lag == 0.0).count() as u32;
        // The landing itself has its own thud, so feet stay quiet for a moment after it.
        for (i, v) in self.actors.iter().enumerate() { if let (true, true, Some((s, loud))) = (v.stepping, v.air > 0.12, v.step) { for (hit, j) in v.anim.foot_strikes().into_iter().zip([J::ToeL, J::ToeR]) { if hit { let p = v.root.transform_point3(v.anim.joints[j as usize].w_axis.truncate()); self.steps.push((i as u32, vec3(p.x, p.y - 0.03, p.z), s, loud)) } } } }
        // 2. submit
        let mut showing = Showing { m, a, cam, dt, time, fx: fx_sys, out, flown: &mut self.flown, drawn_actors: 0, try_glider: self.try_glider, canvas: self.canvas, canvas_chosen: self.canvas_chosen, trail: self.trail };
        for (i, vis) in self.actors.iter_mut().enumerate() {
            showing.show(i, vis);
        }
        self.drawn_actors = showing.drawn_actors;
        weak_point(m, cam, fx_sys);
    }

    /// Characters in the picture within 15, 40 and 100 m of the camera, and all of them.
    pub fn people(&self, cam: Vec3) -> [u32; 4] { let mut n = [0; 4]; for v in self.actors.iter().filter(|v| v.visible) { let d = v.root.w_axis.truncate().distance(cam); for (i, r) in [15.0, 40.0, 100.0, f32::MAX].iter().enumerate() { if d <= *r { n[i] += 1 } } } n }
}

/// What it takes to show one figure after the other.
struct Showing<'a> {
    m: &'a Match,
    a: &'a Assets,
    cam: &'a Camera,
    dt: f32,
    time: f32,
    fx: &'a mut Fx,
    out: &'a mut FrameScene,
    flown: &'a mut Vec<(ActorId, u8)>,
    drawn_actors: u32,
    try_glider: Option<u8>,
    canvas: [Vec4; 2],
    canvas_chosen: bool,
    trail: Option<usize>,
}

impl Showing<'_> {
    fn show(&mut self, i: usize, vis: &mut ActorVis) {
        let &mut Showing { m, a, cam, dt, time, .. } = self;
        let sim = &m.sim;
        let fx_sys = &mut *self.fx;
        let out = &mut *self.out;
        let ac = &sim.actors[i];
        let stowed = ac.mv.on_ladder && ac.action.kind == ActionKind::None && ac.ads < 0.05 || vis.anim.performing() || m.extra.sandbox.as_ref().is_some_and(|s| match ac.held() { Some(ItemKind::Pickaxe) => crate::connect::RIDE && s.sb.ride(i as u32).is_some(), Some(ItemKind::LaunchPad) => s.sb.thrown(sim, i as u32), _ => false });
        // Swimmers and people still dripping, in the picture or not: `pal_fx` keeps the wake, the ripples and the wet footprints itself, and forgets who is not sent.
        if ac.alive && ac.seat.is_none() && ac.mv.mode != MoveMode::Transport && m.viewed().mv.pos.distance_squared(ac.mv.pos) < 60.0 * 60.0 { let pos = if vis.visible { vis.root.w_axis.truncate() } else { ac.mv.pos }; fx_sys.swimmer(&pal_fx::Swimmer { actor: i as u32, pos, vel: ac.mv.vel, yaw: ac.mv.yaw, swim: ac.mv.swim, hands: None }) }
        // the empty magazine leaves the hand once per reload and falls as a mesh of its own
        if let (Some(d), true) = (vis.anim.take_dropped(), vis.visible) { if d.case { fx_sys.case_falls((vis.root * d.xf).w_axis.truncate()) } else if let Some(id) = ac.held().and_then(|k| a.ids.guns[k as usize].as_ref()).and_then(|g| g.parts.get(d.part).copied().flatten()) {
            let s = a.reg.asset(id); let mid = (s.min + s.max) * 0.5; let x = vis.root * d.xf; let pos = x.transform_point3(mid); let floor = sim.phys.raycast(pos, Vec3::NEG_Y, 3.0, |_| false).map(|h| h.pos.y);
            fx_sys.drop_mesh(pal_fx::Chunk { mesh: id, pos, rot: Quat::from_mat4(&x).normalize(), half: (s.max - s.min) * 0.5, mass: 1.0, tint: Vec4::ONE, tint2: Vec4::ONE }, mid, vis.root.transform_vector3(d.vel) + ac.mv.vel, vis.root.transform_vector3(d.spin), floor) } }
        if vis.visible && ac.alive && !stowed && ac.held() == Some(ItemKind::Pickaxe) { let h = (vis.root * vis.anim.weapon_xform()).transform_point3(vec3(0.0, 0.40, 0.0)); fx_sys.tool_head(i as u32, vis.root.w_axis.truncate(), h) }
        if vis.visible && ac.alive { if let Some(k) = ac.held().filter(|k| k.is_gun()) { let x = vis.root * vis.anim.weapon_xform(); let s = crate::assets::weapon_sockets(k); if ac.ads > 0.5 { fx_sys.glint(i as u32, x.transform_point3(s.sight + Vec3::NEG_Z * SCOPE_LONG), sim.glint(i as ActorId, m.view_of, cam.pos)) } fx_sys.gun(i as u32, x.transform_point3(s.muzzle), x.transform_vector3(Vec3::NEG_Z), (k != ItemKind::Launcher).then(|| x.transform_point3(s.eject))) } }
        if !vis.visible { vis.prev_root = if vis.fresh { Some(vis.root) } else { None }; vis.prev_item = None; vis.prev_pack = None; vis.prev_glider = None; return }
        self.drawn_actors += 1;
        let root = vis.root; let prev = vis.prev_root.unwrap_or(root); let me = i as u32 == m.view_of; let mut fx = vec4(1.0, 0.0, 0.0, vis.flash * HIT_FLASH);
        let gone = math::saturate((vis.dead_t - GONE_AT) / GONE_IN); if gone > 0.0 && vis.dead_t - dt <= GONE_AT { fx_sys.body_gone(&BODY.map(|j| root.transform_point3(vis.anim.joints[j as usize].w_axis.truncate()))) }
        // The camera may be squeezed against a wall: melt the body away instead of showing its inside, and drop it entirely when scoped.
        let head = root.transform_point3(vec3(0.0, if ac.mv.crouch { 1.0 } else { 1.45 }, 0.0)); let near = head.distance(cam.pos);
        let alpha = if m.rig_view { m.rig.char_alpha } else { math::remap(near, 0.32, 0.50, 0.0, 1.0) };
        if me && alpha < 0.03 { vis.prev_root = Some(root); vis.prev_item = None; vis.prev_pack = None; return }
        // a mate who runs between the lens and the player turns to glass; a rival never does
        if !me && m.rig_view && ac.alive && sim.mates(m.view_of, i as u32) { let d = head - cam.pos; let z = d.dot(cam.fwd()); let beside = (d - cam.fwd() * z + cam.rot * Vec3::X * 0.34).length(); fx.z = -0.7 * (1.0 - math::smoothstep(0.55, 1.0, beside)) * math::smoothstep(0.2, 0.8, m.rig.reach() - z) * math::smoothstep(-0.6, 0.0, z) }
        if me { fx.z = alpha.min(1.0) - 1.0 } if gone > 0.0 { fx.z = fx.z.min(-gone) } // below 0 = see-through, evenly over everything he wears: camera close, or a fallen player who goes. Never fx.x for people: that cuts along the height and leaves the legs lying there
        let open = m.extra.sandbox.as_ref().and_then(|s| s.open_gun(ac)); let was = vis.prev_item;
        let case = if !stowed && ac.held() == Some(ItemKind::LaunchPad) && ac.action.kind == ActionKind::None { held_mesh(a, ac) } else { None };
        vis.wear = ac.wear; vis.own_back = me.then(|| backs::Own::next(vis.own_back, ac, dt));
        // Only the skinned surfaces of other living players emit heat. The normal depth test handles cover.
        if out.thermal && !me && ac.alive { fx.x = 2.0 }
        submit_actor(vis, ac.outfit, if stowed || case.is_some() { None } else { held_mesh(a, ac).map(|k| open.map_or(k, |o| o.0[0])) }, a, root, prev, fx, out);
        // a case hangs straight down from the hand, its long side along the leg
        if let Some(k) = case { let hand = root.transform_point3(vis.anim.weapon_xform().w_axis.truncate()) + root.x_axis.truncate() * 0.03; let (_, q, _) = root.to_scale_rotation_translation(); let x = Mat4::from_rotation_translation(q * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), hand); let mut i = Instance::new(x); i.prev = was.filter(|w| w.0 == k).map_or(x, |w| w.1); i.fx.x = fx.x; i.fx.z = fx.z; vis.prev_item = Some((k, x)); out.instances.push((k, i)) }
        // its hook is out: the gun in its parts, and the drum turns with the line
        if let (Some((parts, turn)), Some((_, x))) = (open, vis.prev_item) { let was = was.map_or(x, |p| p.1); for (mesh, q) in [(parts[1], Mat4::IDENTITY), (parts[2], turn)] { let mut i = Instance::new(x * q); i.prev = was * q; i.fx.x = fx.x; i.fx.z = fx.z; out.instances.push((mesh, i)) } }
        let mut tips = None; let flown = a.wings.of(crate::wings::Flier { choice: self.try_glider.filter(|_| me).or(ac.wear.glider), outfit: ac.outfit, bot: ac.bot.then_some(ac.id), canvas: me && self.canvas_chosen }); if matches!(ac.mv.mode, MoveMode::Skydive | MoveMode::Glide) { self.flown.push((ac.id, flown.map_or(0, |w| w.number()))) } if let Some(w) = flown { let g = vis.anim.glide_air(); if g.open > 0.0 { let lean = if me { crate::wings::steep(cam.fwd()) } else { 0.0 }; tips = a.wings.submit(w, vis.detail == 0, root * vis.anim.glider_xform(), crate::wings::Air { open: g.open, bank: g.bank, brake: g.brake, speed: ac.mv.vel.with_y(0.0).length(), lean, time, dt }, &mut vis.wing, out) } else { vis.wing.end() } }
        else if let (Some(c), Some(g)) = (vis.canopy.as_ref().filter(|c| c.visible()), a.ids.sail) { let x = root * vis.anim.glider_xform(); let mut inst = Instance::new(x); inst.prev = vis.prev_glider.unwrap_or(x); vis.prev_glider = Some(x); (inst.tint, inst.tint2) = if i == 0 && self.canvas[0].w > 0.0 { (self.canvas[0], self.canvas[1]) } else { (tint_for(i as u32), lin(if i % 3 == 0 { [38, 52, 90] } else { [242, 230, 204] }).extend(1.0)) }; c.submit(g, inst, out) } else { vis.prev_glider = None }
        if ac.mv.mode == MoveMode::Glide { if let Some(t) = tips { fx_sys.glider_tips(key(5, i as u32), t) } fx_sys.emitter(key(5, i as u32), Emitter::Glider { vel: ac.mv.vel, yaw: ac.mv.yaw }, root.w_axis.truncate()) }
        if ac.alive && matches!(ac.mv.mode, MoveMode::Skydive | MoveMode::Glide) {
            // two of six bots fly without one
            let which = if i == 0 { self.trail } else { Some(i * 7 % 6) };
            if let Some(trail) = which.and_then(pal_fx::Trail::from_index) { fx_sys.flyer(&pal_fx::Flyer { actor: i as u32, pos: root.w_axis.truncate(), vel: ac.mv.vel, yaw: ac.mv.yaw, glide: ac.mv.mode == MoveMode::Glide, trail, tips }) }
        }
        if ac.alive && ac.mv.slide > 0.0 { slide_dust(fx_sys, m, i, &vis.anim, root, cam.pos) }
        if let Some(w) = m.sim.down_view(i as ActorId) { fx_sys.emitter(key(12, i as u32), Emitter::Downed { left: w.left, done: w.reviver.map(|_| w.done) }, root.w_axis.truncate()) }
        if ac.alive && ac.action.kind == ActionKind::Consume { fx_sys.emitter(key(6, i as u32), Emitter::Heal(matches!(ac.held(), Some(ItemKind::ShieldSmall | ItemKind::ShieldBig))), root.w_axis.truncate()) }
        vis.prev_root = Some(root);

    }
}

/// The X on the thing the player works on.
fn weak_point(m: &Match, cam: &Camera, fx_sys: &mut Fx) {
    if let Some((ob, p)) = m.viewed().weak_point {
        // how far the trunk reaches to both sides of the mark, so that the X stays on it: a birch is half as wide as the X on an oak
        let rt = cam.rot * Vec3::X; let far = p.distance(cam.pos) + 0.6;
        let reach = |side: f32| (1..=10).map(|i| i as f32 * 0.03).take_while(|x| { let to = p + rt * (side * x) - cam.pos; m.sim.phys.raycast(cam.pos, to.normalize_or(Vec3::NEG_Z), far, |o| o != pal_core::phys::Owner::Object(ob)).is_some_and(|h| h.owner == pal_core::phys::Owner::Object(ob)) }).last().unwrap_or(0.03);
        fx_sys.emitter(key(7, 0), Emitter::WeakPointOn { left: reach(-1.0), right: reach(1.0) }, p)

    }
}

/// From the eye's end of a rifle's scope to its front lens.
const SCOPE_LONG: f32 = 0.395;
/// Sends one sliding player to the dust. Heel and palm come from the drawn figure, the height from the ground under them; nothing rises from a foot that is still on its way down.
fn slide_dust(fx_sys: &mut Fx, m: &Match, i: usize, anim: &Animator, root: Mat4, eye: Vec3) {
    const FAR: f32 = 110.0; let Some(ac) = m.sim.actors.get(i) else { return }; if root.w_axis.truncate().distance_squared(eye) > FAR * FAR { return }
    let touch = |p: Vec3| { let y = m.sim.surface_y(p.x, p.z, p.y + 0.4); (p.y - y < 0.10).then_some(vec3(p.x, y, p.z)) };
    let heel = touch((root * anim.joints[J::FootR as usize]).transform_point3(vec3(0.0, -0.085, 0.05))); let hand = touch(root.transform_point3(anim.left_palm()));
    let surface = m.sim.surface_at(ac.mv.on.unwrap_or(pal_core::phys::Owner::Terrain), heel.unwrap_or(ac.mv.pos));
    fx_sys.slide(&pal_fx::Slide { actor: i as u32, heel, hand, vel: ac.mv.vel, nrm: ac.mv.ground_nrm, surface })
}

fn tint_for(i: u32) -> Vec4 { let c = [[255, 107, 74], [250, 180, 60], [70, 190, 180], [90, 140, 230], [240, 235, 220], [150, 200, 90], [200, 110, 200], [230, 90, 110]][i as usize % 8]; lin(c).extend(1.0) }
