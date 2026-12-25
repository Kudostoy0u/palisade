//! Aiming, hit shapes, guns, pickaxe, throwables, projectiles and explosions.
use crate::*;
use crate::strike_step::{Blow, StrikeStep};
use pal_core::carried::{Heal, Posture, Way};
use std::f32::consts::TAU;

const RANGE: f32 = 350.0;
/// Contact times, seconds after the action starts. Animation, effects and sound follow them: tell those departments before changing one.
/// Length of a pickaxe swing (`ActionKind::Swing`).
pub const SWING: f32 = 0.5;
/// The pickaxe hits on the first tick at or after this time.
pub const SWING_HIT: f32 = 0.15;
/// Length of a grenade throw (`ActionKind::Throw`).
pub const THROW: f32 = 0.45;
/// The grenade leaves the hand on the first tick at or after this time.
pub const THROW_RELEASE: f32 = 0.1;
/// How far the pickaxe reaches, metres from the shoulder to the hit point on the surface of an object or build. The pose has to cover it: ask Animation first.
pub const PICK_REACH: f32 = 2.2;
/// The same for players: unchanged until it is looked at by itself.
const PICK_REACH_PLAYER: f32 = 2.7;
/// The same when the body steps into the blow (`Sim::blow_steps`): what the drawn blade gets to.
const PICK_REACH_STEP: f32 = 2.1;
const PICK_PLAYER: f32 = 20.0;
const PICK_OBJECT: f32 = 50.0;
const PICK_PIECE: f32 = 50.0;
const FIRE_BUFFER: f32 = 0.16;
const WEAK_R: f32 = 0.27;
/// Half the width of the mark that effects draw: this much of the object has to be there on both sides.
const MARK: f32 = 0.2;
/// A hit on the weak point counts this often: whoever chases it needs about half the swings.
const WEAK_MUL: f32 = 3.0;

/// Volumes that receive hits: a head sphere plus two capsules that follow the drawn body (`pal_core::carried`, measured on the animator).
#[derive(Clone, Copy, Debug)]
pub struct HitShapes { pub head: Vec3, pub head_r: f32, pub body: [(Vec3, Vec3, f32); 2] }
/// How the body is held right now, as `pal_core::carried` wants to know it.
fn posture(a: &Actor) -> Posture {
    let gun = a.held().filter(|k| k.is_gun());
    let way = if let Some((dir, speed)) = a.line { Way::Ride(dir, speed) } else { match a.mv.mode { MoveMode::Skydive => Way::Dive, MoveMode::Glide => Way::Glide, _ if a.mv.swimming => Way::Swim(a.mv.water_level - a.mv.pos.y, a.mv.swim.effort), _ if a.mv.slide > 0.0 => Way::Slide, _ => Way::Foot } };
    // a gun stays at the shoulder for 1.8 s after a shot, sprinting for 0.35 s, and while its pump or bolt is worked
    let raised = gun.is_some() && (a.since_shot < if a.mv.sprinting { 21 } else { 108 } || matches!(a.action.kind, ActionKind::PumpCycle | ActionKind::BoltCycle));
    Posture { way, crouch: a.crouch_t, vel: a.mv.vel, fwd: math::yaw_dir(a.mv.yaw), pitch: a.mv.pitch, aim: if raised { 1.0 } else { a.ads }, pistol: gun.is_some_and(|k| hold_of(k) == Hold::Pistol),
        action: a.action.kind, t: math::saturate(a.action.t / a.action.dur.max(1e-3)), heal: Heal::of(a.healing) }
}
/// The drawn body eases from one state into the next; `Actor::change` remembers when the last one began.
pub(crate) fn follow_change(a: &mut Actor, dt: f32) { let p = posture(a); a.change = a.change.tick(p.way, p.vel, p.action, p.t, dt).crouched(a.mv.crouch, dt); }
pub fn hit_shapes(a: &Actor) -> HitShapes { match &a.down { Some(d) => down::shapes(a, d), None => upright_shapes(a) } }
/// Everybody who is not lying on the ground.
pub(crate) fn upright_shapes(a: &Actor) -> HitShapes {
    let p = a.mv.pos + a.step; let up = Vec3::Y;
    if let Some([hip, up, f, soles]) = a.seat_frame().filter(|_| a.mv.mode != MoveMode::Skydive) { // upright on a seat, tilting with the vehicle
        return HitShapes { head: hip + up * 0.70 + f * 0.05, head_r: 0.185, body: [(hip + up * 0.08, hip + up * 0.40, 0.25), (soles, hip + up * 0.02, 0.2)] };
    }
    let q = posture(a); let (way, fwd, c, t) = (q.way, q.fwd, a.change.low.map_or(a.gesture.crouch(a.crouch_t), |s| s.0.clamp(0.0, 1.0)), q.t); let l = math::lerp; let ankles = a.change.ankles(&q); let g = a.gesture.body(a.mv.yaw, a.change.carried(q)); let (head, top) = (g.head, g.chest);
    if let Some(ankles) = ankles {
        // in the air the legs are anywhere but below him: he turns round his hips in free fall and hangs in one line from the bar under the glider
        let hip = if way == Way::Dive { up * 0.98 } else { top + (ankles - top).clamp_length_max(0.28) };
        return HitShapes { head: p + head, head_r: 0.185, body: [(p + hip, p + top, 0.25), (p + ankles, p + hip, 0.2)] };
    }
    let bow = if way == Way::Foot && a.action.kind == ActionKind::Swing { a.stepping.lean(t, vec2(a.mv.vel.x, a.mv.vel.z).length() >= 1.2, fwd) } else { (Vec3::ZERO, Vec3::ZERO) }; let (head, top) = (head + bow.0, top + bow.1);
    HitShapes { head: p + head, head_r: 0.185, body: if way == Way::Slide { let (hip, foot) = pal_core::carried::slide_leg(&q); [(p + hip, p + top, 0.25), (p + foot, p + hip, 0.17)] }
        else { [(p + up * l(1.02, 0.55, c) + g.hips, p + top, 0.25), (p + up * 0.2 + g.feet, p + up * l(0.92, 0.5, c) + g.hips, l(0.19, 0.26, c))] } }
}
/// Ray vs capsule; 0 when starting inside.
pub(crate) fn ray_capsule(o: Vec3, d: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<f32> {
    let (ba, oa) = (b - a, o - a);
    let (baba, bard, baoa, rdoa, oaoa) = (ba.dot(ba), ba.dot(d), ba.dot(oa), d.dot(oa), oa.dot(oa));
    if (oa - ba * (baoa / baba.max(1e-9)).clamp(0.0, 1.0)).length_squared() <= r * r { return Some(0.0) }
    let ka = baba - bard * bard;
    let sphere = |c: Vec3| { let m = o - c; let b = m.dot(d); let h = b * b - m.length_squared() + r * r; if h < 0.0 { None } else { let t = -b - h.sqrt(); (t >= 0.0).then_some(t) } };
    if ka.abs() > 1e-7 {
        let kb = baba * rdoa - baoa * bard; let kc = baba * oaoa - baoa * baoa - r * r * baba; let h = kb * kb - ka * kc;
        if h < 0.0 { return None }
        let t = (-kb - h.sqrt()) / ka; let y = baoa + t * bard;
        if t >= 0.0 && y > 0.0 && y < baba { return Some(t) }
    }
    match (sphere(a), sphere(b)) { (Some(x), Some(y)) => Some(x.min(y)), (x, y) => x.or(y) }
}
impl HitShapes {
    /// (distance, is head). The head wins when both are entered within a hand's width.
    pub fn ray(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, bool)> {
        let h = ray_capsule(o, d, self.head, self.head + Vec3::Y * 0.01, self.head_r);
        let b = self.body.iter().filter_map(|c| ray_capsule(o, d, c.0, c.1, c.2)).reduce(f32::min);
        let r = match (h, b) { (Some(h), Some(b)) if h <= b + 0.12 => (h, true), (_, Some(b)) => (b, false), (Some(h), None) => (h, true), _ => return None };
        (r.0 <= max).then_some(r)
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum What { World(Owner), Actor(usize, bool) }
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hit { pub t: f32, pub pos: Vec3, pub nrm: Vec3, pub what: What }

/// View angles that put the crosshair onto `target`: the aim ray starts beside the shoulder, so looking straight from the eye misses close targets.
/// Matches `pal_move::aim` with nothing squeezing the shoulder: beside walls and inside builds use [`aim_angles_in`]. Subtract `Actor::recoil`
/// (y = yaw, x = pitch) to compensate kick.
pub fn aim_angles(mv: &MoveState, ads: f32, target: Vec3) -> (f32, f32) {
    let _ = ads; // hip and ADS share one shoulder point; the parameter stays for callers
    let (right, h) = (pal_move::shoulder_of(mv, 1.0).0, pal_move::shoulder_offset(mv.crouch).1); let c = mv.pos + Vec3::Y * h;
    let (mut yaw, mut pitch) = math::dir_to_yaw_pitch(target - c);
    for _ in 0..5 { (yaw, pitch) = math::dir_to_yaw_pitch(target - c - math::yaw_right(yaw) * right); }
    (yaw, pitch)
}
/// `aim_angles` that knows the world: a wall at the right shoulder pushes the camera in, and with it the line the shots follow. Costs one shoulder
/// sweep in the open, a few more where something is in the way. Where turning itself moves the shoulder, the closest solution found is returned.
pub fn aim_angles_in(mv: &MoveState, ads: f32, target: Vec3, phys: &PhysWorld) -> (f32, f32) {
    let start = aim_angles(mv, ads, target); let mut m = mv.clone(); (m.yaw, m.pitch) = start; let mut best = (f32::INFINITY, start);
    for k in 0..10 {
        let (o, d, _) = pal_move::aim(&m, ads, phys, 0.1); let v = target - o; let miss = (v - d * v.dot(d).max(0.0)).length();
        if miss < best.0 { best = (miss, (m.yaw, m.pitch)) } if miss < 0.004 { break }
        let (y, p) = math::dir_to_yaw_pitch(v); let step = if k < 4 { 1.0 } else { 0.5 }; // half steps settle where full ones jump between two shoulders
        m.yaw += math::wrap_angle(y - m.yaw) * step; m.pitch += (p - m.pitch) * step;
    }
    best.1
}

impl Sim {
    /// Nearest thing along a ray that is no actor: world, builds, vehicles other than his own.
    fn cast_world(&self, o: Vec3, d: Vec3, max: f32, who: usize) -> Option<Hit> {
        let own = self.actors.get(who).and_then(|a| a.own_vehicle());
        self.phys.raycast(o, d, max, |w| Some(w) == own).map(|h| Hit { t: h.t, pos: h.pos, nrm: h.nrm, what: What::World(h.owner) })
    }
    /// Nearest thing along a ray: world, builds or living actors other than `skip` and his mates.
    pub(crate) fn cast(&self, o: Vec3, d: Vec3, max: f32, skip: usize) -> Option<Hit> {
        const SHAPE_REACH: f32 = 1.9; // no shape is farther than this from the middle of the body, bowed into a blow and with the step of 0.45 m
        let own = self.actors.get(skip).and_then(|a| a.own_vehicle());
        let mut best = self.cast_world(o, d, max, skip);
        for (i, a) in self.actors.iter().enumerate() {
            if i == skip || !a.alive || a.mv.mode == MoveMode::Transport || own.is_some() && a.own_vehicle() == own || self.mates(skip as u32, i as u32) { continue } // nor whoever sits in the same vehicle
            let past = self.net.seen(skip, i); let m = past.map_or(a.mv.pos, |p| p.pos) + Vec3::Y * 0.95 - o; let along = m.dot(d); let far = best.map_or(max, |b| b.t);
            if along < -SHAPE_REACH || along > far + SHAPE_REACH || m.length_squared() - along * along > SHAPE_REACH * SHAPE_REACH { continue }
            // both as he stood when the shooter saw him: today's feet may already be round the corner
            let feet = past.map_or(a.mv.pos, |p| p.pos);
            if let Some((t, head)) = past.map_or_else(|| hit_shapes(a), |p| p.shapes).ray(o, d, far).filter(|h| self.on_his_side(a, feet, o + d * h.0)) { best = Some(Hit { t, pos: o + d * t, nrm: -d, what: What::Actor(i, head) }); }
        }
        best
    }
    /// A head bent forward can reach through the wall he stands at. What sticks out on the other side cannot be hit: nothing solid may lie between
    /// that point and the upright line through his feet, which is always free, because it is the middle of the body that collides.
    fn on_his_side(&self, a: &Actor, feet: Vec3, hit: Vec3) -> bool {
        if a.seated() { return true } // the vehicle round him is solid and his body does not collide
        let height = (hit.y - feet.y).clamp(0.2, a.mv.height() - 0.05);
        self.phys.line_clear(feet + Vec3::Y * height, hit, |_| false)
    }
    /// (crosshair ray origin moved up to the body, direction, shoulder point that shots really leave from)
    pub(crate) fn aim_ray(&self, i: usize) -> (Vec3, Vec3, Vec3) {
        let a = &self.actors[i]; let mut mv = a.mv.clone(); (mv.yaw, mv.pitch) = a.view();
        let (o, d, _) = pal_move::aim(&mv, a.ads, &self.phys, 0.1);
        let shoulder = a.seat_frame().map_or(mv.pos + Vec3::Y * math::lerp(1.45, 1.0, a.crouch_t), |[hip, up, ..]| hip + up * 0.45) + math::yaw_right(mv.yaw) * 0.2;
        // anything between the camera and the body is behind the shooter: never aim at it
        (o + d * (shoulder - o).dot(d).max(0.0), d, shoulder)
    }
    fn muzzle(&self, i: usize, shoulder: Vec3, d: Vec3) -> Vec3 { shoulder + d * if self.actors[i].mv.crouch { 0.75 } else { 0.85 } }
    /// Direction from the shoulder that converges with a crosshair ray, and the distance to that point.
    fn converge(&self, i: usize, o: Vec3, d: Vec3, shoulder: Vec3) -> (Vec3, f32) {
        let p = self.cast(o, d, RANGE, i).map_or(o + d * RANGE, |h| h.pos);
        let v = p - shoulder; let l = v.length();
        if l < 0.5 || v.dot(d) < l * 0.35 { (d, RANGE) } else { (v / l, l) }
    }
    /// What a shot of actor `i` without spread would do now: (the point under the crosshair, where the shot ends, whether something solid beside the shooter's
    /// line stops it well short of that). For somebody who holds a gun. A stopped shot counts as free again only with 3 cm of room on every side, so that a sign
    /// drawn from this does not flicker at an edge (followed for players only, not for bots).
    pub fn shot_path(&self, i: usize) -> Option<(Vec3, Vec3, bool)> {
        let a = self.actors.get(i)?; let (o, d, s) = self.aim_ray(i);
        // the whole aim, eye and shoulder, moved by `by`: (point under the crosshair, where something stops the shot short of it)
        let path = |by: Vec3| { let (bd, reach) = self.converge(i, o + by, d, s + by); let reach = reach.min(RANGE);
            (s + by + bd * reach, self.cast(s + by, bd, reach, i).map(|h| (h.pos, h.t < reach - 0.3 && matches!(h.what, What::World(_))))) };
        let (want, hit) = path(Vec3::ZERO); if let Some((p, true)) = hit { return Some((want, p, true)) }
        if a.shot_stopped { let r = d.cross(Vec3::Y).normalize_or(Vec3::X); let u = r.cross(d);
            if let Some(p) = [r, -r, u, -u].into_iter().find_map(|by| path(by * 0.03).1.filter(|h| h.1)) { return Some((want, p.0, true)) } }
        Some((want, hit.map_or(want, |h| h.0), false))
    }
    pub(crate) fn follow_shot_path(&mut self) {
        for i in 0..self.actors.len() { if !self.actors[i].bot { self.follow_shot_path_of(i) } }
    }
    pub(crate) fn follow_shot_path_of(&mut self, i: usize) { let a = &self.actors[i]; let on = a.alive && a.gun().is_some() && self.shot_path(i).is_some_and(|p| p.2); self.actors[i].shot_stopped = on }

    pub(crate) fn act(&mut self, i: usize) {
        let a = &mut self.actors[i];
        for c in &mut a.slot_cd { *c = (*c - DT).max(-DT) }
        a.fire_buf -= DT; a.place_cd -= DT; a.rest_t += DT; a.since_shot = a.since_shot.saturating_add(1); a.weak_age += DT;
        if a.input.fire_pressed { a.fire_lock = false; a.fire_buf = FIRE_BUFFER; } else if !a.input.fire { a.fire_lock = false; }
        let g = a.gun();
        if let Some(g) = &g { let k = if a.rest_t > 1.15 / g.rate + 0.03 { 6.0 } else { 1.0 }; a.bloom = (a.bloom - g.bloom_decay * k * DT).clamp(0.0, g.bloom_max); } else { a.bloom = 0.0 }
        a.recoil *= (-if a.rest_t > 0.22 { 11.0 } else { 6.5 } * DT).exp();
        if a.recoil.length_squared() < 1e-9 { a.recoil = Vec2::ZERO }
        if a.action.kind == ActionKind::EditPiece && a.edit.is_some() { a.action.t = a.action.t.min(a.action.dur * 0.5 - DT) } // the hand points for as long as the edit is open
        if a.action.kind != ActionKind::None {
            let was = a.action.t; a.action.t += DT;
            // the sound and the shell come when the drawn hand pulls back, not when the cycle starts
            let pull = a.action.dur * match a.action.kind { ActionKind::PumpCycle => 0.26, ActionKind::BoltCycle => 0.32, _ => f32::INFINITY };
            if was < pull && a.action.t >= pull { let pos = a.center(); self.events.push(GameEvent::PumpAction { actor: i as u32, pos }) }
            let a = &self.actors[i]; if a.action.t >= a.action.dur - 1e-4 { self.finish_action(i); }
        }
        if !self.actors[i].alive { return }
        if self.actors[i].down.is_some() || self.keeps_helping(i) { self.actors[i].fire_buf = 0.0 }
        else if matches!(self.actors[i].mv.mode, MoveMode::Ground | MoveMode::Vehicle) { if self.phase != Phase::Over || self.winner.is_none() { self.controls(i); } } else { self.actors[i].placement = None; }
        if !self.actors[i].alive { return }
        if !self.ghost() { self.interact(i); }
        let a = &mut self.actors[i];
        let sp = a.sway_speed();
        a.spread = a.gun().map_or(0.0, |g| g.spread(a.bloom, a.ads, sp, !a.mv.grounded, a.steady()));
        a.fire_cd = a.slot_cd[a.selected as usize].max(0.0);
        if a.action.kind != ActionKind::Swing { a.strike = None }
        if a.weak_point.is_some_and(|w| a.weak_age > 6.0 || w.1.distance(a.mv.pos) > 5.5) { a.weak_point = None }
    }
    /// Everything a standing actor's buttons do, ordered so that any combination arriving in one tick is honoured.
    fn controls(&mut self, i: usize) {
        if self.actors[i].mv.swimming || self.actors[i].drives() { self.afloat(i); return }
        if std::mem::take(&mut self.actors[i].stowed) { let s = self.actors[i].selected; self.equip(i, s, 0.5); }
        if self.actors[i].seated() { self.ride_along(i); return }
        if self.actors[i].edit.is_some() && self.actors[i].input.edit_pressed { self.edit_confirm(i); self.actors[i].input.edit_pressed = false; }
        self.select(i);
        self.build_buttons(i);
        let a = &self.actors[i];
        if a.input.edit_pressed && a.edit.is_none() && a.build_piece.is_none() { self.edit_start(i); }
        if self.actors[i].edit.is_some() { self.edit_update(i); self.actors[i].placement = None; return }
        if self.actors[i].build_piece.is_some() {
            self.build_update(i);
            if self.actors[i].input.edit_pressed { self.edit_start(i); }
            return
        }
        self.actors[i].placement = None;
        match self.actors[i].held() {
            Some(ItemKind::Pickaxe) => self.pickaxe(i),
            Some(k) if k.class() == ItemClass::Throwable => self.throwable(i),
            Some(k) if k.is_consumable() => self.consume(i, k),
            Some(k) if k.is_gun() => self.gun_logic(i),
            _ => {} // rod and gadgets: their own crates read the button
        }
    }

    /// A passenger shoots, reloads, heals, changes slot and drops. No building, editing, pickaxe or throwing.
    fn ride_along(&mut self, i: usize) {
        self.select(i); let a = &mut self.actors[i]; a.edit = None; a.build_piece = None; a.placement = None;
        if matches!(a.action.kind, ActionKind::Swing | ActionKind::Throw) { a.action.kind = ActionKind::None; a.action.t = 0.0; }
        match a.held() {
            None => a.fire_buf = 0.0,
            Some(k) if k.is_consumable() => self.consume(i, k),
            Some(k) if !k.is_gun() => a.fire_buf = 0.0,
            Some(_) => { if !a.may_fire() { a.input.fire = false; a.input.fire_pressed = false; a.fire_buf = 0.0; a.burst = 0; } self.gun_logic(i) }
        }
    }

    /// Swimming takes both hands, and so does driving: nothing is fired, aimed, reloaded, healed with, built or edited, and whatever was under way stops with nothing used up.
    /// The slot can still be changed and its item dropped; the item is drawn again on leaving the water.
    fn afloat(&mut self, i: usize) {
        let want = self.wanted_slot(i); let a = &mut self.actors[i];
        a.stowed = true; a.edit = None; a.build_piece = None; a.placement = None; a.reload_want = false; a.fire_buf = 0.0;
        if !matches!(a.action.kind, ActionKind::None | ActionKind::Open | ActionKind::Celebrate) { a.action.kind = ActionKind::None; a.action.t = 0.0; }
        if let Some(s) = want.filter(|s| *s != a.selected) { if s > 0 { a.last_slot = s } a.selected = s; a.bloom = 0.0; }
        if a.input.drop_pressed { let s = a.selected; self.drop_slot(i as u32, s); }
    }

    // ---------------- guns ----------------
    fn gun_logic(&mut self, i: usize) {
        let a = &mut self.actors[i];
        let Some(g) = a.gun() else { return }; let sel = a.selected as usize; let Some(st) = a.slots[sel - 1] else { return };
        let inp = a.input; let reserve = a.ammo[g.ammo]; let ready = a.slot_cd[sel] <= 1e-4;
        // a fresh click with rounds left breaks off a reload
        let blocked = match a.action.kind { ActionKind::Swap => true, ActionKind::Reload => st.mag == 0 || a.fire_buf <= 0.0, _ => false };
        if blocked && a.action.kind == ActionKind::Swap && a.fire_buf > 0.0 { a.fire_buf = a.action.dur - a.action.t + FIRE_BUFFER } // a click during equip fires when the gun is up
        if g.belt { if st.mag < g.mag && reserve > 0 { let n = (g.mag - st.mag).min(reserve); a.ammo[g.ammo] -= n; if let Some(s) = a.slots[sel - 1].as_mut() { s.mag += n } } } // the belt pulls the next rounds from the bag
        else if inp.reload_pressed && st.mag < g.mag && reserve > 0 { a.reload_want = true }
        if blocked || a.rest_t > 0.2 { a.burst = 0 } // a burst cut short by a swap or by building does not go on later
        a.spinning = g.spin > 0.0 && !blocked && (inp.fire && !a.fire_lock || inp.ads); let ready = ready && (g.spin <= 0.0 || a.spin >= 1.0);
        // a fresh press beats everything; a trigger merely held yields to a requested or running reload
        let press = a.fire_buf > 0.0; let held = g.auto && inp.fire && !a.fire_lock; let want = press || held;
        if st.mag > 0 && (a.burst > 0 || press || held && !a.reload_want && a.action.kind != ActionKind::ReloadShell) { if ready && !blocked { self.fire(i, &g); } return }
        if st.mag == 0 && want && reserve == 0 && inp.fire_pressed && !blocked { a.fire_buf = 0.0; self.events.push(GameEvent::DryFire { actor: i as u32 }); return }
        if (a.reload_want || st.mag == 0) && reserve > 0 && st.mag < g.mag && ready && matches!(a.action.kind, ActionKind::None | ActionKind::Fire) {
            a.reload_want = false;
            a.begin(if g.shell_reload { ActionKind::ReloadShell } else { ActionKind::Reload }, g.reload);
            self.events.push(GameEvent::ReloadStart { actor: i as u32, item: st.item, pos: self.actors[i].center() });
        }
    }
    fn fire(&mut self, i: usize, g: &GunStats) {
        let id = i as u32;
        let (o, d, shoulder) = self.aim_ray(i);
        let a = &mut self.actors[i]; let sel = a.selected as usize; let sp = a.sway_speed();
        let spread = g.spread(a.bloom, a.ads, sp, !a.mv.grounded, a.steady());
        let Some(st) = a.slots[sel - 1].as_mut() else { return };
        st.mag -= 1; let st = *st;
        a.shots += 1; a.since_shot = 0; if a.burst == 0 { a.fire_buf = 0.0 } a.rest_t = 0.0; a.reload_want = false;
        let (n, quick) = g.burst; a.slot_cd[sel] += if n > 1 && quick > 0.0 {
            a.burst = if a.burst == 0 { n - 1 } else { a.burst - 1 }.min(st.mag); if a.burst > 0 { 1.0 / quick } else { (n as f32 / g.rate - (n - 1) as f32 / quick).max(1.0 / quick) }
        } else { 1.0 / g.rate }; // the remainder carries over, so the average rate is exact
        a.begin(ActionKind::Fire, (0.7 / g.rate).min(0.14));
        let muzzle = self.muzzle(i, shoulder, d);
        self.events.push(GameEvent::Shot { actor: id, item: st.item, muzzle, dir: d });
        let roll = self.rng.f() * TAU;
        let (r, u) = (d.cross(Vec3::Y).normalize_or(Vec3::X), d.cross(Vec3::Y).normalize_or(Vec3::X).cross(d));
        let mut dmg: [(usize, f32, bool, Vec3); 12] = [(usize::MAX, 0.0, false, Vec3::ZERO); 12]; // per victim, so a shotgun blast is one number
        let mut solid: [(Option<Owner>, f32, Vec3, Vec3, f32); 12] = [(None, 0.0, Vec3::ZERO, Vec3::Y, 0.0); 12]; // owner, structure, pos, nrm, against a body
        for k in 0..g.pellets.min(12) {
            // shotguns: even spiral with jitter (consistent, readable cone); bullets: uniform disc
            let q = if g.pellets > 1 { let rr = ((k as f32 + 0.3 * self.rng.f()) / g.pellets as f32).sqrt(); let an = roll + k as f32 * 2.39996; vec2(an.cos(), an.sin()) * rr } else { self.rng.in_disc() };
            let dir = (d + (r * q.x + u * q.y) * spread.tan()).normalize();
            let (bd, reach) = self.converge(i, o, dir, shoulder);
            if let Some((speed, _)) = g.projectile {
                let pid = self.next_id; self.next_id += 1;
                // Holding over a distant target leaves nothing under the crosshair to converge on, so bullets with drop fly along the crosshair line itself.
                let (pos, bd) = if weapons::is_flying_round(st.item) && self.phys.line_clear(shoulder, o, |w| Some(w) == self.actors[i].own_vehicle()) { (o, dir) } else { (shoulder, bd) };
                self.projectiles.push(Projectile { id: pid, item: st.item, rarity: st.rarity, owner: id, pos, vel: bd * speed, fuse: if weapons::bounces(st.item) { weapons::CHARGE_FUSE } else { 6.0 }, age: 0.0, from: muzzle });
                continue
            }
            let hit = self.cast(shoulder, bd, RANGE.min(reach + 0.3), i);
            let to = hit.map_or(shoulder + bd * reach.min(RANGE), |h| h.pos);
            self.events.push(GameEvent::Tracer { actor: id, item: st.item, from: if hit.is_some_and(|h| h.t < 1.0) { shoulder } else { muzzle }, to });
            let Some(h) = hit else { continue };
            match h.what {
                What::Actor(v, head) => {
                    let surface = if nobuild::guarded(&self.actors[v]) { Surface::Shield } else { Surface::Flesh };
                    self.events.push(GameEvent::Impact { pos: h.pos, nrm: h.nrm, surface });
                    let x = g.damage * g.falloff_mul(h.t) * if head { g.head_mul } else { 1.0 };
                    if let Some(e) = dmg.iter_mut().find(|e| e.0 == v || e.0 == usize::MAX) { if e.0 == usize::MAX || (head && !e.2) { e.3 = h.pos } e.0 = v; e.1 += x; e.2 |= head; }
                }
                What::World(ow) => {
                    let surface = self.surface_at(ow, h.pos);
                    self.events.push(GameEvent::Impact { pos: h.pos, nrm: h.nrm, surface });
                    if let Some(e) = solid.iter_mut().find(|e| e.0 == Some(ow) || e.0.is_none()) { e.0 = Some(ow); e.1 += g.structure; e.2 = h.pos; e.3 = h.nrm; e.4 += g.damage * g.falloff_mul(h.t); }
                }
            }
        }
        for (ow, x, p, nrm, body) in solid { if let Some(ow) = ow { self.hit_solid(ow, x, p, nrm, body, Some(id)); } }
        let mut any = false;
        for (v, x, head, p) in dmg { if v != usize::MAX { any |= self.hurt(v, Some(i), x, head, p, Some(st.item), false); } }
        let kick = g.recoil; let side = if self.net.steady { net::Net::side(self.actors[i].shots) } else { self.rng.range(-1.0, 1.0) };
        let a = &mut self.actors[i];
        a.hits += any as u32;
        a.bloom = (a.bloom + g.bloom_per_shot).min(g.bloom_max);
        let m = math::lerp(1.0, 0.75, a.ads) * if a.steady() { 0.85 } else { 1.0 };
        a.recoil += vec2(kick.x, kick.y * side) * m;
    }
    /// One shot of a gun that is built into a vehicle: it does not use the shooter's hands, slots, spread or crosshair. `person`, `machine` and `wall` = damage to people, vehicles and builds or things.
    /// Nobody in the shooter's own vehicle is hit. Returns where the shot ends. Between steps only.
    pub fn mounted_shot(&mut self, by: ActorId, from: Vec3, dir: Vec3, range: f32, (person, machine, wall): (f32, f32, f32)) -> Vec3 {
        let i = by as usize; if i >= self.actors.len() || !from.is_finite() || !dir.is_normalized() { return from } let Some(h) = self.cast(from, dir, range, i) else { return from + dir * range };
        match h.what {
            What::Actor(v, _) => { let surface = if self.actors[v].shield > 0.0 { Surface::Shield } else { Surface::Flesh }; self.events.push(GameEvent::Impact { pos: h.pos, nrm: h.nrm, surface }); self.hurt(v, Some(i), person, false, h.pos, None, false); }
            What::World(o) => { let surface = self.surface_at(o, h.pos); self.events.push(GameEvent::Impact { pos: h.pos, nrm: h.nrm, surface }); self.hit_solid(o, wall, h.pos, h.nrm, machine, Some(by)) }
        } h.pos
    }
    /// Damage to whatever static thing was hit.
    pub(crate) fn hit_solid(&mut self, o: Owner, dmg: f32, pos: Vec3, nrm: Vec3, body: f32, by: Option<ActorId>) {
        if self.ghost() { return }
        match o {
            Owner::Prop(_) if self.waiting() => {} // parked cars, pumps and lockers are for the match
            Owner::Prop(prop) if prop >= VEHICLE_PROP => self.prop_hits.push(PropHit { prop, by, dmg: body, structure: dmg, pos, nrm }),
            _ if self.spares(by, o) => {}
            Owner::Piece(id) => self.damage_piece(id, dmg, pos),
            Owner::Object(i) => { self.damage_object(i, dmg, None); }
            Owner::Prop(p) if p >= SUPPLY_PROP => if let Some(s) = self.supplies.get_mut((p - SUPPLY_PROP) as usize) { if !s.landed { s.hp = (s.hp - dmg).max(0.0) } },
            _ => {}
        }
    }
    /// Damage a build piece, world object, supply parachute or prop from outside the sim. A prop from `VEHICLE_PROP` up gets a `PropHit` without a
    /// culprit, so fuel stops and vehicles can set each other off; it is cleared by the next `step`.
    pub fn harm_solid(&mut self, o: Owner, dmg: f32, pos: Vec3) { if dmg > 0.0 { self.hit_solid(o, dmg, pos, Vec3::Y, dmg, None) } }
    /// Returns the harvest share of this hit (0 unless `pick`).
    pub(crate) fn damage_object(&mut self, i: u32, dmg: f32, pick: Option<usize>) -> Option<(Resource, u32)> {
        let h = self.world.objects.get(i as usize)?.harvest?; let strength = self.wall_strength(i);
        if !self.objects.get(i as usize)?.alive { return None } self.note_object(i); let s = self.objects.get_mut(i as usize)?;
        let max = h.hp.max(1.0) * strength; let done = |hp: f32| (h.yield_ as f32 * (1.0 - hp / max)).floor() as u32;
        let before = done(s.hp); s.hp = (s.hp - dmg).max(0.0); let after = if s.hp <= 0.0 { h.yield_ as u32 } else { done(s.hp) };
        if s.shake == 0.0 { self.shaking.push(i) } s.shake = 1.0;
        if s.hp <= 0.0 {
            self.take_down(i);
            let w = &self.world.objects[i as usize]; let half = self.half[i as usize]; let pos = w.pos + w.rot * Vec3::Y * half.y;
            self.events.push(GameEvent::ObjectDestroyed { object: i, pos, half, surface: w.surface });
            self.wake(pos, half);
            for (j, at) in self.take_hangings(i) { self.fall_with_wall(j, at) }
        }
        pick.map(|_| (h.res, after - before))
    }

    /// Something that hung on a wall which is gone.
    pub(crate) fn fall_with_wall(&mut self, i: u32, pos: Vec3) {
        let Some(s) = self.objects.get(i as usize) else { return }; if !s.alive { return }
        let solid = !s.colliders.is_empty(); self.take_down(i);
        let half = self.half[i as usize]; let surface = self.world.objects[i as usize].surface; self.events.push(GameEvent::ObjectDestroyed { object: i, pos, half, surface });
        if solid { self.wake(pos, half) }
    }

    // ---------------- pickaxe ----------------
    fn begin_swing(&mut self, i: usize) {
        let a = &mut self.actors[i]; a.begin(ActionKind::Swing, SWING); a.swing_done = false; a.slot_cd[0] = SWING; a.fire_buf = 0.0; a.rest_t = 0.0;
        let pos = a.center() + math::yaw_dir(a.mv.yaw) * 0.8; self.events.push(GameEvent::Swing { actor: i as u32, pos });
    }
    fn pickaxe(&mut self, i: usize) {
        let a = &mut self.actors[i];
        if a.action.kind == ActionKind::Swap && a.fire_buf > 0.0 { a.fire_buf = a.action.dur - a.action.t + FIRE_BUFFER }
        let want = a.fire_buf > 0.0 || (a.input.fire && !a.fire_lock);
        if want && a.slot_cd[0] <= 1e-4 && a.action.kind != ActionKind::Swap { self.begin_swing(i); }
        let a = &mut self.actors[i];
        if a.action.kind == ActionKind::Swing && !a.swing_done {
            let hit = a.action.t >= SWING_HIT - 1e-4; a.swing_done = hit; let (o, d, h) = self.strike(i); self.actors[i].strike = h.as_ref().filter(|h| !matches!(h.what, What::Actor(..))).map(|h| (h.pos, h.nrm)); // at a player it is the plain swing: no step, no aimed blow
            if let Some(h) = h.filter(|_| hit) { self.swing_hit(i, o, d, h) }
        }
    }
    /// Reach of the pickaxe against everything but players. One switch for the step, its shapes, its drawing and this.
    pub fn pick_reach(&self) -> f32 { if self.blow_steps { PICK_REACH_STEP } else { PICK_REACH } }
    /// The body steps into a blow (see `StrikeStep`). It stops at the first thing in its way, looked at every tick: a runner passes posts within one blow.
    pub(crate) fn step_in(&mut self, i: usize) {
        let a = &self.actors[i]; let on = a.action.kind == ActionKind::Swing;
        if !on && a.stepping == StrikeStep::default() { if a.step != Vec3::ZERO { self.actors[i].step = Vec3::ZERO } return }
        let can = a.alive && a.mv.mode == MoveMode::Ground && !a.mv.swimming && (a.mv.grounded || a.mv.air_time < 0.1); let left = if a.swing_done { 0.0 } else { (SWING_HIT - a.action.t).max(0.0) };
        let blow = a.strike.filter(|_| on && self.blow_steps).map(|(p, _)| Blow { to: p - a.mv.pos, vel: a.mv.vel, left });
        let way = blow.map_or(a.stepping.by, StrikeStep::want); let room = if can && self.blow_steps { self.room(a.mv.pos, way) } else { 0.0 };
        let s = a.stepping.tick(blow, can, room, DT); let by = if s.by == Vec3::ZERO { s.by } else { s.by.clamp_length_max(self.room(a.mv.pos, s.by)) };
        let a = &mut self.actors[i]; a.stepping = s; a.step = by;
    }
    /// Free metres for a body at `p` that shifts along `way`: rays 11 cm apart across his width, at the shins and the chest, so that no post slips through.
    fn room(&self, p: Vec3, way: Vec3) -> f32 {
        const BODY: f32 = 0.26; let Some(d) = way.try_normalize() else { return StrikeStep::MAX }; let side = vec3(-d.z, 0.0, d.x) * 0.11; let mut free = StrikeStep::MAX;
        for y in [0.45, 1.25] { for k in -2..=2 { if let Some(h) = self.phys.raycast(p + Vec3::Y * y + side * k as f32, d, StrikeStep::MAX + BODY, |_| false) { free = free.min((h.t - BODY).max(0.0)) } } } free
    }
    /// What a swing would hit right now, with the crosshair ray it was found by.
    pub(crate) fn strike(&self, i: usize) -> (Vec3, Vec3, Option<Hit>) {
        let (o, d, shoulder) = self.aim_ray(i);
        let r = math::yaw_right(self.actors[i].mv.yaw);
        // crosshair first, then a forgiving fan; a player in the arc beats scenery. Not while everybody waits for the Courier: there nobody can be hurt
        // and people stand close, so a blow goes past them to whatever breaks
        let waiting = self.waiting();
        let rank = |h: &Hit| match h.what { What::World(Owner::Terrain) => 0, What::Actor(..) if waiting => 1, What::World(_) => 2, What::Actor(..) => 3 };
        let mut best: Option<Hit> = None;
        for (x, y) in [(0.0, 0.0), (0.0, -0.22), (-0.2, 0.0), (0.2, 0.0), (0.0, 0.2), (-0.38, -0.1), (0.38, -0.1)] {
            let dir = (d + r * x + Vec3::Y * y).normalize();
            for org in [o, shoulder] {
                let past = if waiting { self.cast_world(org, dir, PICK_REACH_PLAYER + 0.4, i).filter(|h| rank(h) == 2 && h.pos.distance(shoulder) <= self.pick_reach()) } else { None };
                let Some(h) = past.or_else(|| self.cast(org, dir, PICK_REACH_PLAYER + 0.4, i)) else { continue };
                if h.pos.distance(shoulder) > if matches!(h.what, What::Actor(..)) { PICK_REACH_PLAYER } else { self.pick_reach() } { continue }
                if best.as_ref().map_or(true, |b| rank(&h) > rank(b)) { best = Some(h) }
            }
        }
        // A close window opening can swallow every centre ray. Test the sill
        // and jambs from the shoulder, never extending reach against actors.
        if best.as_ref().is_none_or(|h| rank(h) < 2) {
            for offset in [-Vec3::Y * 0.62, -Vec3::Y * 0.92, r * 0.54, -r * 0.54, Vec3::Y * 0.55] {
                let ray = (d + offset).normalize_or_zero();
                if offset.y < -0.9 {
                    if let Some(hit) = self.cast_world(shoulder - Vec3::Y * 0.85, d, 0.95, i).filter(|h| rank(h)==2) {
                        best=Some(hit); break
                    }
                }
                if let Some(hit) = self.cast_world(shoulder, ray, self.pick_reach(), i).filter(|h| rank(h)==2) {
                    best=Some(hit); break
                }
            }
        }
        (o, d, best)
    }
    fn swing_hit(&mut self, i: usize, o: Vec3, d: Vec3, h: Hit) {
        let id = i as u32;
        match h.what {
            What::Actor(v, _) => { let s = if nobuild::guarded(&self.actors[v]) { Surface::Shield } else { Surface::Flesh }; self.events.push(GameEvent::Impact { pos: h.pos, nrm: h.nrm, surface: s }); self.hurt(v, Some(i), PICK_PLAYER, false, h.pos, Some(ItemKind::Pickaxe), false); }
            What::World(Owner::Object(ob)) if !self.ghost() && self.world.objects[ob as usize].harvest.is_some() => {
                let crit = self.actors[i].weak_point.is_some_and(|(w, p)| w == ob && { let v = p - o; (v - d * v.dot(d).max(0.0)).length() < WEAK_R });
                let surface = self.world.objects[ob as usize].surface; let nrm = h.nrm;
                let through = self.wall_strength(ob); // the pickaxe opens a wall as fast as with building: it is the only way out of a dead end, slow, loud and at arm's length
                let (res, n) = self.damage_object(ob, through * PICK_OBJECT * if crit { WEAK_MUL } else { 1.0 }, Some(i)).unwrap_or((Resource::Wood, 0));
                let build = self.mode().build; let a = &mut self.actors[i]; let slot = &mut a.res[res as usize]; let got = if build { n.min(BULK_CAP.saturating_sub(*slot)) } else { 0 }; *slot += got;
                self.events.push(GameEvent::HarvestHit { actor: id, pos: h.pos, nrm, surface, res, amount: got as u16, crit });
                self.actors[i].weak_point = if self.objects[ob as usize].alive { self.pick_weak(i, ob, h.pos, o, d).map(|p| (ob, p)) } else { None };
                self.actors[i].weak_age = 0.0;
            }
            What::World(ow) => { let surface = self.surface_at(ow, h.pos); self.events.push(GameEvent::Impact { pos: h.pos, nrm: h.nrm, surface }); self.hit_solid(ow, PICK_PIECE, h.pos, h.nrm, PICK_PLAYER, Some(id)); }
        }
    }
    /// Next crit marker: a reachable point on the same object, clearly away from the last hit and from the crosshair ray `o`, `d`: it has to be aimed for.
    fn pick_weak(&mut self, i: usize, ob: u32, from: Vec3, o: Vec3, d: Vec3) -> Option<Vec3> {
        let a = &self.actors[i]; let eye = a.mv.eye(); let feet = a.mv.pos.y;
        // everything as the camera sees it: close to a trunk it looks from far more to the side than the eyes do
        let cam = pal_move::ideal_camera(&a.mv, a.ads, 80.0, &self.phys).pos; let r = (from - cam).cross(Vec3::Y).normalize_or(math::yaw_right(a.mv.yaw));
        let mid = self.world.objects.get(ob as usize).map_or(0.0, |w| (w.pos - from).dot(r)).clamp(-0.75, 0.75);
        let shoulder = a.mv.pos + Vec3::Y * 1.45; let mut best = (f32::NEG_INFINITY, from);
        for k in 0..21 {
            // every third try goes above or below the crosshair on the middle line, where even a thin trunk has room
            let (x, y) = if k % 3 == 2 { (mid + self.rng.range(-0.02, 0.02), self.rng.range(0.38, 0.7) * if self.rng.chance(0.5) { 1.0 } else { -1.0 }) } else { (if k % 3 == 1 { mid + self.rng.range(-0.2, 0.2) } else { self.rng.range(-0.75, 0.75) }, self.rng.range(-0.55, 0.55)) };
            let q = from + r * x + Vec3::Y * y; if q.y < feet + 0.35 || q.y > feet + 2.3 { continue }
            let ray = |q: Vec3| self.phys.raycast(cam, (q - cam).normalize_or(Vec3::NEG_Z), PICK_REACH + 5.0, |w| w != Owner::Object(ob)).filter(|h| h.owner == Owner::Object(ob));
            let open = |p: Vec3| { let v = p - eye; let l = v.length(); self.phys.raycast(eye, v / l.max(1e-3), l - 0.05, |_| false).is_none() };
            let Some(h) = ray(q).filter(|h| h.pos.distance(from) > 0.15 && open(h.pos)) else { continue };
            let v = h.pos - o; let off = (v - d * v.dot(d).max(0.0)).length(); let clear = off > WEAK_R + 0.05 && h.pos.distance(shoulder) < self.pick_reach() - 0.15; // the next swing has to get there
            // on round bark only where it faces the camera, within 25 degrees seen from above: farther round it curves away under the mark
            let ends = [-MARK, MARK].map(|m| ray(h.pos + r * m).filter(|e| (e.t - h.t).abs() < 0.25).map(|e| e.nrm)); let flat = |v: Vec3| vec3(v.x, 0.0, v.z).normalize_or_zero();
            let faces = match ends { [Some(a), Some(b)] => a.dot(b) > 0.98 || flat(h.nrm).dot(flat(cam - h.pos)) > 0.93, _ => false };
            if clear && faces { return Some(h.pos) }
            // too thin for the mark: nearest to the middle; too close to the crosshair only when nothing else was found
            let score = if clear { 2.0 - ((h.pos - from).dot(r) - mid).abs() } else { off - 10.0 };
            if score > best.0 { best = (score, h.pos) }
        }
        Some(best.1)
    }

    // ---------------- throwables & consumables ----------------
    fn throwable(&mut self, i: usize) {
        let a = &mut self.actors[i]; let sel = a.selected as usize;
        if a.action.kind == ActionKind::Swap && a.fire_buf > 0.0 { a.fire_buf = a.action.dur - a.action.t + FIRE_BUFFER }
        if a.fire_buf > 0.0 && a.slot_cd[sel] <= 1e-4 && !matches!(a.action.kind, ActionKind::Swap | ActionKind::Throw) { a.begin(ActionKind::Throw, THROW); a.thrown = false; a.slot_cd[sel] = 0.7; a.fire_buf = 0.0; a.rest_t = 0.0; }
        if a.action.kind == ActionKind::Throw && !a.thrown && a.action.t >= THROW_RELEASE - 1e-4 {
            a.thrown = true;
            let Some(st) = a.slots[sel - 1] else { return };
            let (_, d, shoulder) = self.aim_ray(i);
            let v = (d + Vec3::Y * 0.16).normalize() * 24.0 + self.actors[i].mv.vel * 0.4; let pid = self.next_id; self.next_id += 1;
            self.projectiles.push(Projectile { id: pid, item: st.item, rarity: st.rarity, owner: i as u32, pos: shoulder, vel: v, fuse: 2.4, age: 0.0, from: shoulder });
            self.events.push(GameEvent::GrenadeThrown { actor: i as u32, pos: shoulder, vel: v });
            self.take_one(i);
        }
    }
    fn consume(&mut self, i: usize, k: ItemKind) {
        let Some(c) = consumable(k) else { return }; let a = &mut self.actors[i];
        if a.action.kind == ActionKind::Swap && a.fire_buf > 0.0 { a.fire_buf = a.action.dur - a.action.t + FIRE_BUFFER }
        if a.action.kind == ActionKind::Consume || a.action.kind == ActionKind::Swap || !(a.fire_buf > 0.0 || a.input.fire && !a.fire_lock) { return }
        let cur = if c.shield { a.shield } else { a.health }; let pressed = a.fire_buf > 0.0;
        a.fire_buf = 0.0;
        if cur >= c.cap - 0.01 && !has_effect(k) { if pressed { self.events.push(GameEvent::BuildDenied { actor: i as u32 }) } return }
        self.heal_stopped(i); // stopped and restarted within one tick
        let a = &mut self.actors[i]; a.begin(ActionKind::Consume, c.time); a.healing = Some(k);
        let pos = a.mv.pos; self.events.push(GameEvent::ConsumeStart { actor: i as u32, item: k, pos });
    }
    pub(crate) fn heal_stopped(&mut self, i: usize) {
        let a = &mut self.actors[i]; let pos = a.mv.pos;
        if let Some(item) = a.healing.take() { self.events.push(GameEvent::ConsumeCancelled { actor: i as u32, item, pos }) }
    }
    pub(crate) fn finish_action(&mut self, i: usize) {
        let id = i as u32; let a = &mut self.actors[i]; let sel = a.selected as usize; let kind = a.action.kind; let g = a.gun(); let pos = a.center();
        a.action.kind = ActionKind::None; a.action.t = 0.0;
        let st = if sel > 0 { a.slots[sel - 1].as_mut() } else { None };
        match (kind, st, g) {
            (ActionKind::Fire, Some(st), Some(g)) if st.item.is_shotgun() || weapons::is_flying_round(st.item) => {
                let left = a.slot_cd[sel]; if left > 0.05 && a.build_piece.is_none() { a.begin(if g.scoped { ActionKind::BoltCycle } else { ActionKind::PumpCycle }, left.min(0.8)); }
            }
            (ActionKind::Reload, Some(st), Some(g)) => { let n = (g.mag - st.mag.min(g.mag)).min(a.ammo[g.ammo]); st.mag += n; a.ammo[g.ammo] -= n; self.events.push(GameEvent::ReloadEnd { actor: id, item: st.item, pos }); }
            (ActionKind::ReloadShell, Some(st), Some(g)) => {
                if a.ammo[g.ammo] > 0 && st.mag < g.mag { st.mag += 1; a.ammo[g.ammo] -= 1; self.events.push(GameEvent::ReloadShell { actor: id, pos }); }
                let item = st.item; if st.mag < g.mag && a.ammo[g.ammo] > 0 { a.begin(ActionKind::ReloadShell, g.reload) } else { self.events.push(GameEvent::ReloadEnd { actor: id, item, pos }) }
            }
            (ActionKind::Consume, Some(st), _) => if let Some(c) = consumable(st.item) {
                let item = st.item; let pos = a.mv.pos; a.healing = None; let v = if c.shield { &mut a.shield } else { &mut a.health }; *v = v.max((*v + c.amount).min(c.cap));
                self.events.push(GameEvent::ConsumeEnd { actor: id, item, pos }); self.take_one(i);
            },
            _ => {}
        }
    }

    // ---------------- projectiles ----------------
    pub(crate) fn step_projectiles(&mut self) {
        let mut v = std::mem::take(&mut self.projectiles);
        // rockets and grenades meet the present; a rifle bullet meets people where its shooter sees them
        v.retain_mut(|p| { let i = p.owner as usize; let view = if weapons::is_flying_round(p.item) { None } else { self.net.view.get_mut(i).and_then(|v| v.take()) };
            let keep = self.step_projectile(p); if view.is_some() { if let Some(v) = self.net.view.get_mut(i) { *v = view } } keep });
        // nothing spawns projectiles from inside a projectile step, but never lose any if that changes
        v.append(&mut self.projectiles);
        self.projectiles = v;
        let left = &self.projectiles; self.bounced.retain(|id| left.iter().any(|p| p.id == *id));
    }
    /// One tick of a grenade's flight, without its end. True while it moves or lies.
    pub(crate) fn fly_grenade(&mut self, p: &mut Projectile) -> bool {
        // A stopped shockwave charge is pinned, including on walls and ceilings.
        if p.item == ItemKind::ShockwaveGrenade && p.vel == Vec3::ZERO { return p.fuse > 0.0 }
        p.vel.y -= weapons::fall(p.item) * DT;
        let mut left = DT;
        for _ in 0..3 {
            let sp = p.vel.length(); if sp < 1e-3 || left <= 0.0 { break }
            let d = p.vel / sp;
            let Some(h) = self.phys.raycast(p.pos, d, sp * left + 0.09, |_| false) else { p.pos += p.vel * left; break };
            let go = (h.t - 0.09).max(0.0); p.pos += d * go; left -= go / sp;
            if p.item == ItemKind::ShockwaveGrenade {
                p.pos = h.pos + h.nrm * 0.09;
                p.vel = Vec3::ZERO;
                p.fuse = p.fuse.min(0.24);
                break
            }
            let vn = p.vel.dot(h.nrm); let n = h.nrm * vn; p.vel = (p.vel - n) * 0.72 - n * 0.42;
            if vn < -1.6 { self.events.push(GameEvent::GrenadeBounce { pos: p.pos }) } else if h.nrm.y > 0.6 { p.vel *= 0.6; p.vel.y = p.vel.y.max(0.0); if p.vel.length() < 0.5 { p.vel = Vec3::ZERO } break }
        }
        p.fuse > 0.0
    }
    /// A charge of the drum launcher goes off on a person only in its first flight. Once it has touched something the fuse alone decides.
    fn charge_meets_somebody(&mut self, p: &Projectile) -> bool {
        if self.bounced.contains(&p.id) { return false }
        let step = (p.vel - Vec3::Y * weapons::fall(p.item) * DT) * DT; let len = step.length(); let d = step / len.max(1e-6);
        let Some(h) = self.cast(p.pos, d, len + 0.09, p.owner as usize) else { return false };
        if matches!(h.what, What::Actor(..)) { self.explode(h.pos - d * 0.05, p.item, p.rarity, p.owner as usize); return true }
        self.bounced.push(p.id); false
    }
    fn step_projectile(&mut self, p: &mut Projectile) -> bool {
        let owner = p.owner as usize; p.age += DT; p.fuse -= DT;
        if weapons::bounces(p.item) {
            if p.item == ItemKind::DrumLauncher && self.charge_meets_somebody(p) { return false }
            self.fly_grenade(p);
            if p.fuse <= 0.0 { self.explode(if p.item == ItemKind::ShockwaveGrenade { p.pos } else { p.pos + Vec3::Y * 0.1 }, p.item, p.rarity, owner); return false }
            if p.vel.length_squared() > 1.0 { self.events.push(GameEvent::ProjectileTrail { pos: p.pos, vel: p.vel }) }
            return true
        }
        let Some(g) = gun(p.item, p.rarity) else { return false };
        p.vel.y -= g.projectile.map_or(0.0, |x| x.1) * DT;
        let step = p.vel * DT; let len = step.length(); let d = step / len.max(1e-6);
        let hit = self.cast(p.pos, d, len, owner);
        let to = hit.map_or(p.pos + step, |h| h.pos);
        let from = if p.age <= DT * 1.5 && to.distance(p.pos) > 1.0 { p.from } else { p.pos };
        self.events.push(if weapons::is_flying_round(p.item) { GameEvent::Tracer { actor: p.owner, item: p.item, from, to } } else { GameEvent::ProjectileTrail { pos: to, vel: p.vel } });
        p.pos = to;
        let Some(h) = hit else {
            if p.fuse <= 0.0 && p.item == ItemKind::Launcher { self.explode(p.pos, p.item, p.rarity, owner); }
            return p.fuse > 0.0 && p.pos.y > -30.0 && p.pos.abs().max_element() < WORLD_HALF * 1.6
        };
        if p.item == ItemKind::Launcher {
            if matches!(h.what, What::Actor(..)) { self.explode(h.pos - d * 0.05, p.item, p.rarity, owner) } else { self.explode(h.pos + h.nrm * 0.12, p.item, p.rarity, owner) }
            return false
        }
        match h.what {
            What::Actor(v, head) => {
                let surface = if nobuild::guarded(&self.actors[v]) { Surface::Shield } else { Surface::Flesh };
                self.events.push(GameEvent::Impact { pos: h.pos, nrm: h.nrm, surface });
                if self.hurt(v, Some(owner), g.damage * if head { g.head_mul } else { 1.0 }, head, h.pos, Some(p.item), false) { self.actors[owner].hits += 1; }
            }
            What::World(ow) => { let surface = self.surface_at(ow, h.pos); self.events.push(GameEvent::Impact { pos: h.pos, nrm: h.nrm, surface }); self.hit_solid(ow, g.structure, h.pos, h.nrm, g.damage, Some(owner as u32)); }
        }
        false
    }
    /// Throws everybody in reach away and up, the thrower too. Nobody is hurt, not even by the landing.
    fn shove(&mut self, pos: Vec3, b: &Blast) {
        self.events.push(GameEvent::Shockwave { pos, radius: b.radius });
        for a in &mut self.actors {
            if !a.alive || a.mv.mode != MoveMode::Ground || a.seat_frame().is_some() { continue }
            let c = a.center(); let d = c.distance(pos); if d > b.radius || !self.phys.line_clear(pos, c, |_| false) { continue }
            let mut dir = (c - pos).normalize_or(Vec3::Y) + Vec3::Y * 0.8; dir.y = dir.y.max(0.5);
            a.mv.vel *= 0.3; a.mv.knock(dir.normalize() * b.push * math::remap(d, b.core, b.radius, 1.0, 0.6)); a.soft_landing = true;
        }
    }
    /// Once per tick for everybody: barrels run up and down, and say so when that changes, whatever the reason.
    pub(crate) fn turn_barrels(&mut self) { for i in 0..self.actors.len() { self.turn_barrel(i) } }
    pub(crate) fn turn_barrel(&mut self, i: usize) {
            let a = &mut self.actors[i]; let want = std::mem::take(&mut a.spinning) && a.alive; let g = a.gun().filter(|g| g.spin > 0.0 && a.alive);
            a.spin = match (&g, want) { (Some(g), true) => (a.spin + DT / g.spin).min(1.0), (Some(_), false) => (a.spin - DT / 1.2).max(0.0), _ => 0.0 };
            let now = if want { a.held() } else { None }; if now == a.spin_item { return }
            let was = std::mem::replace(&mut a.spin_item, now); let pos = a.center(); let actor = i as u32;
            if let Some(item) = was { self.events.push(GameEvent::Spin { actor, item, pos, up: false }) } if let Some(item) = now { self.events.push(GameEvent::Spin { actor, item, pos, up: true }) }
    }
    /// Actors are checked for cover before structures break, so a wall protects against the blast that destroys it.
    pub(crate) fn explode(&mut self, pos: Vec3, item: ItemKind, rarity: Rarity, owner: usize) {
        let Some(b) = blast(item, rarity) else { return };
        if b.damage <= 0.0 { self.shove(pos, &b); return }
        self.events.push(GameEvent::Explosion { pos, radius: b.radius });
        let mut any = false;
        for v in 0..self.actors.len() {
            let a = &self.actors[v];
            if !a.alive || a.mv.pos.distance_squared(pos) > (b.radius + 2.0).powi(2) { continue }
            let s = hit_shapes(a); let (c, legs) = (a.center(), s.body[1].0);
            let near = [s.head, c, legs].into_iter().map(|q| q.distance(pos)).fold(f32::MAX, f32::min) - 0.25;
            let dmg = b.at(near.max(0.0)); if dmg <= 0.0 { continue }
            if ![c, s.head, legs].into_iter().any(|q| self.phys.line_clear(pos, q, |_| false)) { continue }
            let own = v == owner;
            let hit = self.hurt(v, Some(owner), dmg * if own { 0.6 } else { 1.0 }, false, c, Some(item), false); any |= hit && !own;
            if hit && self.actors[v].alive && !self.actors[v].seated() { let push = (c - pos).normalize_or(Vec3::Y); self.actors[v].mv.knock((push + Vec3::Y * 0.5) * b.push * dmg / b.damage); }
        }
        if any { self.actors[owner].hits += 1 }
        let r = b.radius * 0.7;
        for o in self.phys.overlap_owners(pos - r, pos + r) { if !matches!(o, Owner::Terrain) { self.hit_solid(o, b.structure, pos, Vec3::Y, b.damage, Some(owner as u32)); } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn capsule_ray() {
        let (a, b) = (vec3(0., 0., 0.), vec3(0., 1., 0.));
        assert!((ray_capsule(vec3(0., 0.5, 5.), -Vec3::Z, a, b, 0.25).unwrap() - 4.75).abs() < 1e-4);
        assert!(ray_capsule(vec3(0.3, 0.5, 5.), -Vec3::Z, a, b, 0.25).is_none() && ray_capsule(vec3(0., 0.5, 5.), Vec3::Z, a, b, 0.25).is_none());
        assert!((ray_capsule(vec3(0., 5., 0.), -Vec3::Y, a, b, 0.25).unwrap() - 3.75).abs() < 1e-4);
        assert_eq!(ray_capsule(vec3(0.1, 0.5, 0.), Vec3::X, a, b, 0.25), Some(0.0));
    }
    #[test] fn aim_angles_put_the_crosshair_on_target() {
        let mut mv = MoveState::spawn(vec3(3., 1., 2.), 0.0, MoveMode::Ground);
        for t in [vec3(8., 2., -9.), vec3(-40., 12., 30.), vec3(3., 1.5, 5.)] {
            let (y, p) = aim_angles(&mv, 0.0, t); let phys = PhysWorld::new(HeightField::flat(33, 8.0, 0.0));
            let (o, d, _) = { (mv.yaw, mv.pitch) = (y, p); pal_move::aim(&mv, 0.0, &phys, 0.1) }; let v = t - o;
            assert!((v - d * v.dot(d)).length() < 0.03, "{t}");
        }
    }
}
