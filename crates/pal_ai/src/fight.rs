//! Gunfights: weapon choice, aiming and trigger discipline, footwork, cover walls, pushes, grenades, breaking builds.
use crate::{aim::*, bot::*, build::*, loot::*, nav::*};
use pal_core::{math::*, *};
use pal_sim::*;

pub struct Fight { pub target: Option<ActorId>, /// first moment the finger may move
    ready: f32, slot: u8, slot_t: f32, burst: i32, shots: u32, rest: f32, strafe: f32, strafe_t: f32, check_t: f32, still: bool, jump_t: f32, wall_at: f32, wall_cd: f32, legs: u8, push_cd: f32, high: bool, crouch: bool, plan_t: f32, nade: f32, nade_cd: f32, /// throw it over the top instead of straight
    lob: bool, /// what I think of each of my guns in this fight, as a normal deviate
    taste: [f32; 5], safe: Vec2 }
impl Fight {
    pub fn new() -> Self { Fight { target: None, ready: 0.0, slot: 0, slot_t: 0.0, burst: 0, shots: 0, rest: 0.0, strafe: 1.0, strafe_t: 0.0, check_t: 0.0, still: false, jump_t: 0.0, wall_at: f32::MAX, wall_cd: 0.0, legs: 0, push_cd: 0.0, high: false, crouch: false, plan_t: 0.0, nade: 0.0, nade_cd: 0.0, lob: false, taste: [0.0; 5], safe: Vec2::ZERO } }
    pub fn engage(&mut self, id: ActorId, now: f32, react: f32, rng: &mut Rng) { self.target = Some(id); self.ready = now + react * rng.range(0.8, 1.4); self.slot_t = 0.0; self.burst = 0; self.legs = 0; self.plan_t = now + 0.4; self.high = rng.chance(0.3); self.taste = std::array::from_fn(|_| rng.range(-1.0, 1.0) + rng.range(-1.0, 1.0)); self.strafe = if rng.chance(0.5) { 1.0 } else { -1.0 } }
    /// Took a hit: a wall may follow after the reaction time.
    pub fn stung(&mut self, now: f32, react: f32, rng: &mut Rng) { if self.wall_at == f32::MAX && now > self.wall_cd { self.wall_at = now + react * rng.range(0.9, 1.6) } }
}
/// Look direction for a grenade: v = 24 m/s, g = 21, thrown a little above the look direction; aim short, it rolls on. `lob` = the high arc.
fn pitch_to(d: f32, up: f32, lob: bool) -> f32 { let r = (d * if lob { 0.98 } else { 0.92 } + up * 0.6).clamp(4.0, 26.0); let th = 0.5 * (21.0 * r / 576.0).min(1.0).asin(); if lob { std::f32::consts::FRAC_PI_2 - th - 0.155 } else { th - 0.155 } }
/// Does a grenade thrown like that come down within reach of `at`?
fn lands(phys: &phys::PhysWorld, from: Vec3, yaw: f32, pitch: f32, at: Vec3) -> bool {
    let th = pitch + 0.155; let f = yaw_dir(yaw); let mut v = (f * th.cos() + Vec3::Y * th.sin()) * 24.0; let mut p = from;
    for _ in 0..70 { let s = v * 0.05; if let Some(h) = phys.raycast(p, s.normalize_or(Vec3::Y), s.length(), |_| false) { return h.pos.distance(at) < 4.0 && phys.line_clear(h.pos + h.nrm * 0.3, at + Vec3::Y * 0.9, |_| false) } p += s; v.y -= 21.0 * 0.05 } false
}
fn ideal(k: ItemKind) -> f32 { k.def().bot.range }


/// Where to aim at somebody crouched, from his feet (metres): he is bent forward, so a fixed height above his feet would find his head.
/// `body` = his body can be seen, not only his head; `high` = the shooter aims high; the capsules are thick, so the upper end of the chest already lies on the head.
fn low_aim(o: &Actor, body: bool, high: bool) -> Vec3 {
    let shapes = hit_shapes(o);
    let (waist, chest, _) = shapes.body[0];
    let at = match (body, high) {
        (false, _) => shapes.head,
        (true, true) => waist.lerp(chest, 0.5),
        (true, false) => waist.lerp(chest, 0.1),
    };
    at - o.mv.pos
}

/// How far a bot believes its aim trails a runner, in half widths of him: decides between rifle and shotgun up close.
const TRAIL: f32 = 1.9;

impl Bot {
    pub fn fight_tick(&mut self, w: &World, paths: &mut PathService, a: &Actor, id: ActorId, c: &mut Cmd) {
        let now = w.sim.time; let Some(k) = self.senses.get(id).copied() else { self.act = Act::Hold; self.next_think = 0; return };
        if w.sh.arrivals.in_peace(id) && now - k.hurt_me > 6.0 { self.act = Act::Hold; self.next_think = 0; return }
        let est = k.at(now); let to = est - a.mv.pos; let flat = xz(to); let d = to.length().max(0.5); let dir = flat.normalize_or(Vec2::X); let (yaw, _) = dir_to_yaw_pitch(to); let ehp = a.health + a.shield + a.buffer; let m = mats(a);
        c.grip = Grip { freq: lerp(1.9, 3.9, self.t.aim), damp: lerp(0.62, 0.86, self.t.aim), max: lerp(6.0, 13.0, self.t.aim) };
        if self.build.tick(w.sim, a, &self.aim, self.t.build, c) { return }
        if self.advance(w, paths, a, &k, c) { return }
        // who has a gun for this distance keeps the distance: close in only on somebody hurt or reloading, or with nothing that reaches
        let reach = reach(a);
        let soft = k.dealt > lerp(70.0, 150.0, self.t.skill); let press = reach < 8.0 || soft || k.visible && w.sim.actors.get(id as usize).is_some_and(|o| o.reloading());
        let shelled = now - k.hurt_me < 5.0 && d > 14.0 && !soft;
        if reach < 8.0 && k.visible && a.mv.grounded && !a.mv.swimming && d > 14.0 && d < 60.0 && k.dealt < 45.0 && walled(w.sim, a, yaw).is_none() {
            if m >= 3 && d < 34.0 { if now > self.fight.push_cd { self.fight.push_cd = now + 6.0; self.fight.legs = 1 + (d > 22.0) as u8 } } else if now - k.hurt_me < 5.0 { self.act = Act::Flee(id); return } }
        // ---- building answers
        let shield_wall = walled(w.sim, a, yaw); let grounded = a.mv.grounded;
        if now >= self.fight.wall_at {
            self.fight.wall_at = f32::MAX;
            if m > 0 && d > 8.0 && grounded && shield_wall.is_none() && self.rng.chance(lerp(0.12, 0.95, self.t.build)) { self.fight.wall_cd = now + lerp(7.0, 2.2, self.t.build); if self.t.build > 0.5 && m > 3 && self.rng.chance(0.4) { self.build.wall_ramp(yaw) } else { self.build.wall(yaw) } return }
        }
        if self.fight.legs > 0 { if m >= 2 && d > 9.0 && a.mv.pos.y - est.y < 7.0 { self.fight.legs -= 1; self.build.push_leg(yaw); return } self.fight.legs = 0 }
        if now > self.fight.plan_t && grounded {
            self.fight.plan_t = now + self.rng.range(0.7, 1.5); let own = |p: u32| w.sim.build.pieces.get(&p).is_some_and(|p| w.squads.same(a.id, p.owner) && p.mask == 0);
            if let Some(p) = shield_wall.filter(|p| own(*p)) { // behind my own wall
                if ehp < 110.0 && best_heal(a, true).is_some() && !k.visible { self.act = Act::Heal; return }
                if boxed(w.sim, a) && self.t.build > 0.55 && m >= 6 && self.rng.chance(0.4) { self.build.tower(yaw); return }
                if self.t.build > 0.6 && !k.visible && self.rng.chance(0.45) { self.build.open(p, false); return }
                if self.t.build > 0.35 && m >= 2 && !k.visible && self.rng.chance(0.5) { self.build.ramp(yaw); return }
            }
            if self.t.build > 0.42 && m >= 7 && now > self.fight.push_cd && k.visible && press && d > 13.0 && d < 48.0 && self.rng.chance(self.t.aggro * 0.45) { self.fight.push_cd = now + 9.0; self.fight.legs = 1 + self.rng.below(3) as u8; return }
        }
        // ---- weapon in hand
        let err = self.steady() * 1.4; let cur = a.held_stack().copied();
        let nade_slot = a.slots.iter().position(|s| s.is_some_and(|s| s.item == ItemKind::Grenade)).map(|i| i as u8 + 1);
        if let (Some(ns), true) = (nade_slot, self.fight.nade > now) { self.throw(a, est, d, yaw, ns, c); return }
        if nade_slot.is_some() && (k.behind.is_some() || k.solid) && !k.visible && now - k.seen > 0.35 && now - k.seen < 4.0 && d > 9.0 && d < 25.0 && now > self.fight.nade_cd && !w.squads.close_to(w.sim, self.id, k.pos, 6.5) { self.fight.nade_cd = now + self.rng.range(5.0, 9.0);
            // straight if nothing is in the way, else over the top, else keep it
            if self.rng.chance(0.3 + 0.5 * self.t.skill) { let e = a.mv.eye(); let way = [false, true].into_iter().find(|lob| lands(&w.sim.phys, e, yaw, pitch_to(d, est.y - a.mv.pos.y, *lob), est)); if let Some(lob) = way { self.fight.lob = lob; self.fight.nade = now + 1.7 } } }
        if now > self.fight.slot_t || self.fight.slot == 0 {
            let pumped = cur.is_some_and(|s| s.item == ItemKind::PumpShotgun) && a.fire_cd > 0.3 && self.t.skill > 0.3;
            let skip = if pumped && d < 11.0 { a.selected } else { 0 }; // how far the aim trails somebody running past, which beginners do not realise, and a judgement that gets worse with less skill
            let (track, f) = (TRAIL * lerp(1.15, 0.5, self.t.aim) * 0.36 / d * lerp(0.1, 1.0, saturate(self.t.skill * 1.7)), lerp(0.42, 0.06, self.t.skill)); let t = self.fight.taste; let own = |i: usize| if a.slots[i].is_some_and(|s| !self.may_use(s.item)) { -1.0 } else { (t[i] * f).exp() };
            let b = best_gun_for(a, d, err, track, skip, own).filter(|b| skip == 0 || b.1 > 40.0).or_else(|| best_gun_for(a, d, err, track, 0, own));
            let s = b.map_or(0, |b| b.0); if s != self.fight.slot { self.fight.slot = s; self.fight.slot_t = now + if pumped { 0.75 } else { 0.55 } } else { self.fight.slot_t = now + 0.12 }
        }
        let slot = self.fight.slot; if a.selected != slot || a.build_piece.is_some() || a.edit.is_some() { c.select = Some(slot) }
        let item = if slot == 0 { ItemKind::Pickaxe } else { a.slots[slot as usize - 1].map_or(ItemKind::Pickaxe, |s| s.item) };
        let gun = a.gun().filter(|_| a.selected == slot); let shotgun = item.is_shotgun(); let (scoped, explosive) = (crate::heavy::scoped(item), crate::heavy::explosive(item));
        // ---- aim
        self.resight(k.visible); let on = self.aim.on; let first = self.first_look(w.tune.first, item, d); let high = self.fight.high && !first.no_head(); let sig = self.wobble(w, a, &k, d, &first);
        let low = k.crouch; let h = if explosive && !k.air { 0.15 } else if k.visible && !k.body { if low { 1.12 } else { 1.66 } } else if high && self.t.aim > 0.35 && d < 45.0 { if low { 1.05 } else { 1.58 } } else if low { 0.75 } else { 1.18 };
        let low_at = (low && k.visible && !explosive).then(|| w.sim.actors.get(id as usize)).flatten().map(|o| low_aim(o, k.body, high && self.t.aim > 0.35 && d < 45.0));
        let mut at = est + low_at.unwrap_or(Vec3::Y * if k.body { first.height(h) } else { h }); if let Some((v, g)) = gun.and_then(|g| g.projectile) { let t = (d / v).min(2.0); at += vec3(k.vel.x, 0.0, k.vel.z) * t * lerp(0.6, 1.0, self.t.aim) + Vec3::Y * 0.5 * g * t * t }
        let e = self.aim.error(sig, &mut self.rng, DT); let (ty, tp) = aim_angles_in(&a.mv, a.ads, at, &w.sim.phys); let comp = lerp(0.35, 0.92, self.t.aim);
        let look = (ty + e.x - a.recoil.y * comp, tp + e.y * 0.8 - a.recoil.x * comp); c.look = Some(look);
        c.ads = gun.is_some() && !shotgun && (d > 13.0 || scoped) && (k.visible || now - k.seen < 3.0) && !(scoped && d < 12.0);
        // ---- trigger
        let seen_enough = k.visible && self.sees_body(&k, &first) && now >= self.fight.ready.max(k.since + self.t.react * 0.8); let spread = a.spread; let off = self.aim.off(look.0, look.1);
        let wall_target = !k.visible && k.behind.is_some_and(|p| w.sim.build.pieces.get(&p).is_some_and(|p| !w.squads.same(a.id, p.owner))) && d < 32.0 && now - k.seen < 7.0 && a.slots.iter().flatten().any(|s| s.mag > 0) && !scoped && (self.t.aggro > 0.35 || d < 12.0);
        if let Some(g) = gun {
            if a.shots != self.fight.shots { self.fight.burst -= (a.shots - self.fight.shots) as i32; self.fight.shots = a.shots; if self.fight.burst <= 0 { self.fight.rest = now + if d > 20.0 { self.rng.range(0.16, 0.42) } else { self.rng.range(0.03, 0.12) }; self.fight.burst = if shotgun || !g.auto { 1 } else { (remap(d, 12.0, 75.0, 14.0, 3.0) * self.rng.range(0.7, 1.4)) as i32 } } }
            let tol = (if shotgun { 0.42 } else if scoped { 0.22 } else { 0.34 } / d).atan() + if scoped { 0.002 } else { spread * 0.6 + 0.006 };
            let range_ok = if shotgun { d < 20.0 } else { !explosive || d > crate::heavy::from(item) && crate::heavy::clear_of_me(&w.sim.phys, a.mv.eye(), look_dir(self.aim.yaw, self.aim.pitch), item) };
            let steady = !scoped || (a.ads > 0.97 && on > lerp(1.1, 0.45, self.t.aim));
            let go = (seen_enough || wall_target && now > self.fight.ready) && off < if wall_target { 0.12 } else { tol } && range_ok && steady && now > self.fight.rest && !a.reloading() && !w.squads.in_line(w.sim, self.id, a.mv.eye(), look_dir(self.aim.yaw, self.aim.pitch), d);
            if go { if g.auto { c.fire = true; if a.reloading() { c.press = true } } else if a.fire_cd <= 0.0 { c.fire = true; c.press = true; self.fight.rest = now + if d > 25.0 { self.rng.range(0.12, 0.3) } else { self.rng.range(0.03, 0.1) } } }
            // shells go in one at a time: stop loading as soon as someone shows up
            if a.action.kind == ActionKind::ReloadShell && seen_enough && off < tol && range_ok && cur.is_some_and(|s| s.mag >= 1) && d < 14.0 { c.fire = true; c.press = true }
            if let Some(s) = cur { let left = s.mag as f32 / g.mag as f32; if a.ammo[g.ammo] > 0 && !a.reloading() && (left < 0.6 && !k.visible && !wall_target && now - k.seen > 0.7) { c.reload = true } }
        } else if slot == 0 && a.selected == 0 && d < 3.4 && k.visible { c.fire = off < 0.5 }
        // ---- feet
        if scoped && k.visible && d > 35.0 && now - self.hit_at > 1.2 { c.crouch = self.fight.crouch; return }
        let want = ideal(item) * lerp(1.15, 0.7, self.t.aggro) * if ehp < 90.0 && !shotgun { 1.25 } else { 1.0 }; let want = if press { want } else { want.max(d.min(reach)) };
        if now > self.fight.strafe_t { let long = d > 30.0; self.fight.strafe_t = now + self.rng.range(0.32, if long { 1.5 } else { 0.95 }); self.fight.strafe = -self.fight.strafe * if self.rng.chance(0.2) { -1.0 } else { 1.0 }; self.fight.still = long && self.rng.chance(0.35); self.fight.crouch = self.fight.still && self.rng.chance(0.5); self.fight.check_t = 0.0; }
        if !k.visible && (now - k.seen > 0.9 || k.seen < 0.0) {
            // lost sight: go and look, or keep the angle
            let push = self.t.aggro > 0.42 || slot == 0 || d < 9.0; let wait = now - k.known < 1.6 && !push;
            if wall_target && d > 3.0 { c.dir = dir.perp() * self.fight.strafe * 0.5; self.guard_feet(w, a, now, c); return }
            if !wait && !a.reloading() && ehp > 45.0 { let hurry = d > 24.0 && k.err > 2.0; let keep = c.look; if !self.walk(w, paths, a, est, if press { 1.5 } else { reach * 0.85 }, c) { if hurry { c.ads = false } else { if c.select.is_none() && c.build.is_none() && a.selected == slot { c.look = keep } c.sprint = false } } else { self.look_scan(a, now, c) } return }
            if shelled { c.dir = dir.perp() * self.fight.strafe * 0.95; self.guard_feet(w, a, now, c); return }
            c.dir = Vec2::ZERO; c.crouch = d > 15.0; return
        }
        let gap = d - want; let mut v = dir.perp() * self.fight.strafe * if self.fight.still && !shelled { 0.0 } else { 0.95 };
        if gap > want * 0.35 + 1.0 && !shelled { v += dir * if d > 60.0 || shotgun || slot == 0 { 1.1 } else { 0.55 } } else if gap < -want * 0.4 { v -= dir * 0.7 }
        if self.urgency(w, a.mv.pos) > 0.95 { let z = w.sim.storm.next_center - xz(a.mv.pos); v += z.normalize_or_zero() * 1.3 }
        c.dir = v.normalize_or_zero() * v.length().min(1.0); c.sprint = press && (shotgun || slot == 0) && d > 11.0; c.crouch = self.fight.crouch && !shelled;
        if !self.guard_feet(w, a, now, c) && gap > 3.0 && !shelled && (shotgun || slot == 0 || d > want * 2.0) { let keep = c.look; self.walk(w, paths, a, est, 1.2, c); if a.selected == slot && c.select.is_none() { c.look = keep; c.sprint = false } }
        if now > self.fight.jump_t && grounded { self.fight.jump_t = now + self.rng.range(0.7, 2.6) / lerp(0.6, 1.3, self.t.skill); if d < 12.0 && self.rng.chance(0.6) || self.rng.chance(0.08) { c.jump = true } }
    }
    /// Replace a step that leads into a wall or off a ledge. False when no sideways step is possible.
    fn guard_feet(&mut self, w: &World, a: &Actor, now: f32, c: &mut Cmd) -> bool {
        if c.dir.length() < 0.1 { return true }
        if now > self.fight.check_t { self.fight.check_t = now + 0.16; let p = a.mv.pos; let ok = |d: Vec2| { let q = p + vec3(d.x, 0.0, d.y) * 1.9; let q = vec3(q.x, if a.mv.on.map_or(true, |o| o == phys::Owner::Terrain) { w.sim.phys.ground(q.x, q.z) } else { q.y }, q.z); w.nav.line_walk(&w.sim.phys, p, q) };
            let d = c.dir.normalize_or_zero(); self.fight.safe = if ok(d) { d } else { let mut r = Vec2::ZERO; for an in [0.8, -0.8, 1.6, -1.6, 2.6] { let e = Vec2::from_angle(an).rotate(d); if ok(e) { r = e; self.fight.strafe = -self.fight.strafe; break } } r } }
        c.dir = self.fight.safe * c.dir.length(); self.fight.safe != Vec2::ZERO
    }
    fn look_scan(&mut self, a: &Actor, now: f32, c: &mut Cmd) { let s = (now * 1.7 + self.id as f32).sin(); c.look = Some((a.mv.yaw + s * 0.03, -0.03)); c.ads = false; }
    fn throw(&mut self, a: &Actor, at: Vec3, d: f32, yaw: f32, slot: u8, c: &mut Cmd) {
        if a.selected != slot || a.build_piece.is_some() { c.select = Some(slot); return }
        if a.action.kind == ActionKind::Throw { if a.action.t > 0.12 { self.fight.nade = 0.0 } c.look = Some((yaw, self.aim.pitch)); return }
        // v = 24 m/s, g = 21, thrown a little above the look direction; aim short, it rolls on
        let p = pitch_to(d, at.y - a.mv.pos.y, self.fight.lob); c.look = Some((yaw, p)); if self.aim.off(yaw, p) < 0.06 { c.fire = true; c.press = true }
    }
}
