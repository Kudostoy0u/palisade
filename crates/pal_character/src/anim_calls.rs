//! What the application tells an `Animator` before `update` and asks of it afterwards. No pose is made here.
use super::*;

impl Animator {
    /// Support-hand contact point in weapon space (surface the left palm touches). `None` = built-in default for the current hold.
    pub fn set_left_hand(&mut self, p: Option<Vec3>) { self.left = p; }

    /// Height of the sight line above the grip origin; aiming down sights brings exactly this line to the eye. `None` = default for the hold.
    pub fn set_sight_height(&mut self, h: Option<f32>) { self.sight = h; }

    /// Everything the hands must know about the gun that is held; None for other items and for people far away. Replaces the two calls above.
    pub fn set_gun(&mut self, g: Option<GunRig>) { self.left = g.map(|g| g.hold_at()); self.sight = g.map(|g| g.sight); if self.upper.gun.is_some() != g.is_some() { self.works = Works::default() } self.upper.gun = g; }

    /// The magazine he has just let go, exactly once per reload; a reload broken off before that yields nothing. Ask after every `update`.
    pub fn take_dropped(&mut self) -> Option<Dropped> { self.works.dropped.take() }

    /// False while the tube of a launcher is empty (nothing in the magazine).
    pub fn set_loaded(&mut self, on: bool) { self.works.loaded = on; }

    /// How fast the barrels of a minigun turn, 0..1 (`Actor::spin`).
    pub fn set_spin(&mut self, k: f32) { self.spin = saturate(k); }

    /// Where the moving parts are, in gun space, in the order of `GunRig::parts`. Draw the gun in parts with these, or whole when it is far away.
    pub fn gun_parts(&self) -> &[PartPose; PARTS] { &self.works.out }

    /// True while a part is away from its place at rest. Draw the gun in pieces only then: whole it looks the same and costs one instance.
    pub fn gun_apart(&self) -> bool { self.upper.gun.as_ref().is_some_and(|g| self.works.apart(g)) }

    /// What is in hand. `Hold` alone cannot tell a bandage from a medkit or a charge cell, nor one shotgun from the other. `None` = generic.
    pub fn set_item(&mut self, k: Option<ItemKind>) { self.upper.item = k; }

    /// In the water? Call before every `update`; `None` on dry land. The arms and legs follow `Swim::phase`.
    pub fn set_swim(&mut self, w: Option<Swim>) { self.water = w.map(Swim::clean); }

    /// The step into the blow as the simulation has it (`Actor.step`, actor space like `joints`): drawn as it is, so body and hit shapes stay together. `None` = a small step of his own.
    pub fn set_step(&mut self, s: Option<Vec3>) { self.given = s.filter(|s| s.is_finite()).map(|s| vec2(s.x, s.z).clamp_length_max(0.5)); }

    /// The mate who helps him up, or whom he helps: place (m) and yaw in this figure's own frame. Every frame before `update` while `AnimInput.down` is `Revived` or `Reviving`.
    pub fn set_mate(&mut self, mate: Option<(Vec3, f32)>) { self.downed.set_mate(mate) }

    /// The point the current swing is going to hit and the normal there, in model space (`pal_sim` publishes it from the first tick of a swing). Call before every `update`;
    /// `None` = nothing in reach. The maul face is on that point at `SWING_HIT_T`: the arm reaches, the chest leans and, standing, a foot steps in. The simulation does not move.
    pub fn set_strike(&mut self, s: Option<(Vec3, Vec3)>) { self.target = s.map(|s| s.0).filter(|p| p.is_finite() && p.length_squared() < 25.0); }

    /// The pickaxe connected (call once, on the frame the hit resolves): the upper body holds for `HIT_STOP` and catches up; legs and simulation time carry on.
    pub fn contact(&mut self, crit: bool) { if self.action == ActionKind::Swing || self.first { self.upper.contact(crit) } }

    /// Knocked by a shot or blast travelling along `dir` in actor space (x right, y up, z FORWARD, like `vel_local`); `strength` 0..1.
    /// Also remembered as the direction to fall in if this was the killing one.
    pub fn flinch(&mut self, dir: Vec3, strength: f32) { if !dir.is_finite() || !strength.is_finite() { return } self.upper.flinch(vec3(dir.x, dir.y, -dir.z), strength); self.power = saturate(strength); self.set_hit(dir) }

    /// The fight is over; call it every frame. A gun still held up after the last shot comes down now instead of after its usual pause, and as soon as he stands
    /// with nothing to do (after the cheer) he relaxes: weight on one leg, slow breath, eyes wandering, gun hanging from one hand. Stops when the calls stop.
    pub fn at_ease(&mut self) { self.upper.since_fire = 99.0; self.upper.eased = true; }
    /// He sets something flat on the ground (the launch pad); `at` is the spot, local to the actor (root between the feet, facing -Z).
    pub fn set_down(&mut self, at: Vec3) { self.lay.start(at) }

    /// What he is about to build, before `update`: which way he pulls the chalk line when the piece goes down.
    pub fn set_piece(&mut self, p: PieceKind) { self.snap.piece = Some(p) }
    /// The chalk line while he builds: reel, hand (model space) and how tight it is, 0..1.
    pub fn chalk_line(&self) -> Option<(Vec3, Vec3, f32)> { self.snap.line() }
    /// Direction the last hit was travelling (actor space, z FORWARD), used by an elimination within the next half second. No flinch.
    pub fn set_hit(&mut self, dir: Vec3) { if dir.is_finite() { self.hit = Some((vec3(dir.x, dir.y, -dir.z), 0.0)) } }

    /// Standing at ease on the main menu: weight on one leg, breath, and small gestures in his own time. Off in a match. Wants `Hold::Pickaxe`, no action, no movement.
    pub fn set_menu(&mut self, on: bool) { if on != self.menu.on() && !self.first { self.soften(0.12) } self.menu.set(on) }

    /// On the menu he looks there: yaw (+ left) and pitch (+ up) against his body, radians. `None` = wherever he likes.
    pub fn menu_look(&mut self, at: Option<Vec2>) { self.menu.look(at) }

    /// How he stands on the menu: the left (+) or the right (-) foot ahead, 0 to 1.
    pub fn menu_stance(&mut self, s: f32) { self.menu.stance(s) }

    /// How he carries his tool or gun on the menu.
    pub fn menu_carry(&mut self, c: MenuCarry) { self.menu.carry(c) }

    /// What he wears on his back: his free arm swings past it. None: nothing there, or what belongs to the outfit itself.
    pub fn set_back(&mut self, room: Option<BackRoom>) { self.upper.pack.room = room }

    /// What he wears: some outfits have no padding to sit on in a slide.
    pub fn set_outfit(&mut self, outfit: u8) { self.slide.seat = anim_slide::seat_drop(outfit); self.slide.tails = anim_slide::loose_tails(outfit) }

    /// While he slides: the front heel and, unless it is needed elsewhere, the dragging hand, both on the ground. Model space.
    pub fn slide_contacts(&self) -> Option<(Vec3, Option<Vec3>)> { self.slide.touch }

    /// Which outfit he wears on the menu: the collar gesture is only for Datum.
    pub fn set_menu_outfit(&mut self, outfit: u8) { self.menu.wear(outfit) }

    /// The outfit on the menu changed: he squares his shoulders and nods.
    pub fn menu_react(&mut self) { self.menu.play(MenuGesture::React) }

    /// Start one gesture now (captures, tests).
    pub fn menu_play(&mut self, g: MenuGesture) { self.menu.play(g) }

    /// The gesture that is running, if any.
    pub fn menu_gesture(&self) -> Option<MenuGesture> { self.menu.current() }

    /// Forget all history (respawn, teleport, camera cut): the next update snaps to its pose with zero motion vectors.
    pub fn reset(&mut self) { let menu = self.menu.on(); let (l, s, k, g) = (self.left, self.sight, self.upper.item, self.upper.gun); *self = Self::new(); self.left = l; self.sight = s; self.upper.gun = g; self.upper.item = k; self.menu.set(menu); }

    /// A gesture is being performed: nothing is in his hands, so the held item must not be drawn.
    pub fn performing(&self) -> bool { self.emote.on() }

    /// Where the mate of a gesture for two stands, in this body's own axes: the rope of Haul Line goes there. Set it before drawing.
    pub fn set_emote_mate(&mut self, at: Option<Vec3>) { self.emote.mate = at.filter(|p| p.is_finite()); }

    /// He stands on something only so thick (metres), like a disc of the hall: what goes into the ground must not come out below. None: the ground.
    pub fn set_emote_floor(&mut self, thick: Option<f32>) { self.emote.floor = thick.filter(|t| t.is_finite()).map(|t| t.max(0.0)); }

    /// Call on frames where `update` is skipped (distant LOD) so stale motion vectors are not reused.
    pub fn freeze(&mut self) { self.prev_palette.copy_from_slice(&self.palette); }

    /// Model-space transform for the held item (item meshes point -Z from their grip).
    pub fn weapon_xform(&self) -> Mat4 { self.joints[J::Weapon as usize] }

    /// A point of the held item (item space, metres from its grip) in model space, after `update`: the tip of a rod, say.
    pub fn held_point(&self, p: Vec3) -> Vec3 { self.weapon_xform().transform_point3(p) }

    /// The middle of the left palm in model space, after `update`: where a catch lies.
    pub fn left_palm(&self) -> Vec3 { let m = &self.joints[J::HandL as usize]; let b = binds(); m.transform_point3(b.h0[L] * 0.075 + b.p0[L] * 0.03) }

    /// Model-space transform for "gear/glider" while in `MoveMode::Glide` (glider origin = hand grip point).
    /// How far the glider is open, and how the air leans on it. Draw it while `open` is above 0: it folds away after he has landed.
    pub fn glide_air(&self) -> GliderAir { self.modes.sky.air() }

    /// Whether his glider has a frame (`pal_gear::gliders`) and not the stock cloth, before `update`: then it pulls a second time when it stands.
    pub fn set_glider_frame(&mut self, on: bool) { self.modes.sky.frame = on }

    pub fn glider_xform(&self) -> Mat4 { Mat4::from_rotation_translation(self.modes.sky.glider.1, self.modes.sky.glider.0) }

    /// Feet that touched down during the last update (left, right): exact footstep timing for dust and sound.
    pub fn foot_strikes(&self) -> [bool; 2] { [self.gait.feet[0].strike, self.gait.feet[1].strike] }

    /// What the body is busy with besides the ordinary actions (`pal_sandbox::Sandbox::pose`), every frame before `update`; `None` = nothing.
    pub fn set_body_pose(&mut self, p: Option<pal_core::sandbox::BodyPose>) { self.body = p }

    /// Seconds until a falling body meets the ground, every frame before `update`; `None` = not known. Shortly before he braces: legs together, knees bent, arms out.
    pub fn set_land_in(&mut self, s: Option<f32>) { self.plunge.land_in = s.filter(|s| s.is_finite()) }

    /// Which feet are locked to the ground.
    pub fn feet_planted(&self) -> [bool; 2] { let g = self.base == Base::Ground; [g && self.gait.feet[0].planted, g && self.gait.feet[1].planted] }

    /// The pickaxe is put away: until now the arms were drawn past all smoothing (the end of `solve`), so what comes next has to start from there.
    pub(super) fn lay_down_tool(&mut self) {
        for (s, arm) in [[7usize, 8, 9], [14, 15, 16]].into_iter().enumerate() { for (n, j) in arm.into_iter().enumerate() { self.out[j] = self.arms.3[s][n]; self.omega[j] = Vec3::ZERO } }
        self.slip = None; self.steered = false; self.shove = Vec3::ZERO; self.soften(0.09);
    }

    /// Joints of somebody far away (`detail` 2, over 110 m or out of the picture): `want` = where the pose has them, against their parents. One blend for the whole body instead of a spring
    /// per joint, and no search for the wrist's way while a gun comes up. Joints still turn no faster than they may, wrists and ankles stay within their limits.
    /// Returns whether a blend is running, and `pend`, the blend the caller has to begin: coming near in the middle of one, the springs take over what is left.
    pub(super) fn blend_far(&mut self, want: &[Quat; NJ], pend: Option<f32>, jump: f32, dt: f32, on: bool) -> (bool, Option<f32>) {
        if !on { return (false, match self.far.take() { Some((left, k)) if left > 0.0 => pend.or(Some(k * 2.0)), _ => pend }) }
        let begun = self.far.is_none();
        if begun { self.ofs = [Inert::ZERO; NJ]; self.omega = [Vec3::ZERO; NJ] }
        let jumps = || (1..NJ).any(|j| j != J::Weapon as usize && want[j].dot(self.tgt[j]).abs() < jump);
        // half of what a spring takes: both have then covered half the way at the same time
        let (mut left, k) = if let Some(k) = pend { (1.0, k * 0.5) } else if begun || jumps() { (1.0, 13.0) } else { self.far.unwrap_or((0.0, 13.0)) };
        let k = if self.upper.up { k.max(60.0) } else { k }; // a shot does not wait for the arms
        let keep = if left > 0.0 { (-k * dt).exp() } else { 0.0 }; left *= keep; if left < 0.01 { left = 0.0 }
        let (mut live, slew) = (keep > 0.0, (0.5 * MAX_SPIN * dt).min(1.57).cos());
        for j in 1..NJ {
            let limb = matches!(j, 9 | 16 | 22 | 26); let mut r = nlerp(want[j], self.out[j], keep);
            if limb || live && matches!(j, 8 | 15 | 21 | 25) { let c = guard(j, r); live |= c.dot(r).abs() < 0.999_99; r = c }
            let d = r.dot(self.out[j]).abs();
            if j != J::Weapon as usize && d < slew { live = true; let part = MAX_SPIN * dt / (2.0 * d.min(1.0).acos()); r = if limb { let (from, to) = (axis_angle(self.out[j]), axis_angle(r)); Quat::from_scaled_axis(from + (to - from).clamp_length_max(MAX_SPIN * dt)) } else { nlerp(self.out[j], r, part) } }
            self.out[j] = r;
        }
        self.tgt = *want; self.far = Some((left, k)); (live, pend)
    }
}
