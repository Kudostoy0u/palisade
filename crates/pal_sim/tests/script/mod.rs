use pal_core::*;
use pal_sim::*;

/// Trivial script: land, loot what is near, walk to the circle, shoot whoever is visible.
pub struct Script { rng: Vec<math::Rng>, goal: Vec<Vec2>, foe: Vec<Option<usize>>, jump: Vec<f32> }
impl Script {
    pub fn new(n: usize, seed: u64) -> Self { let mut r = math::Rng::new(seed); Script { jump: (0..n).map(|_| r.range(3.0, 28.0)).collect(), rng: (0..n).map(|i| math::Rng::new(seed + i as u64)).collect(), goal: vec![Vec2::splat(1e9); n], foe: vec![None; n] } }
    pub fn think(&mut self, s: &Sim, out: &mut [InputFrame]) {
        for i in 0..s.actors.len() {
            let a = &s.actors[i]; let r = &mut self.rng[i]; let o = &mut out[i]; *o = InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() };
            if !a.alive { continue }
            let pos = vec2(a.mv.pos.x, a.mv.pos.z);
            if a.mv.mode == MoveMode::Transport { o.jump_pressed = s.transport.t > self.jump[i]; continue }
            if (s.tick + i as u64) % 20 == 0 {
                self.foe[i] = (0..s.actors.len()).filter(|&j| j != i && s.actors[j].alive && s.actors[j].mv.pos.distance(a.mv.pos) < if a.slots.iter().flatten().any(|q| q.item.is_gun()) { 90.0 } else { 5.0 }).min_by(|&x, &y| s.actors[x].mv.pos.distance_squared(a.mv.pos).total_cmp(&s.actors[y].mv.pos.distance_squared(a.mv.pos))).filter(|&j| s.phys.line_clear(a.mv.eye(), s.actors[j].center(), |_| false));
                if pos.distance(self.goal[i]) < 3.0 || self.goal[i].x > 1e8 || r.chance(0.05) {
                    let near = s.pickups.iter().filter(|p| p.stack.item.is_gun() || p.stack.item.is_consumable()).map(|p| p.pos).chain(s.chests.iter().filter(|c| !c.opened && !c.ammo).map(|c| c.pos)).min_by(|x, y| x.distance_squared(a.mv.pos).total_cmp(&y.distance_squared(a.mv.pos)));
                    self.goal[i] = match near { Some(p) if a.slots.iter().flatten().count() < 3 && p.distance(a.mv.pos) < 120.0 => vec2(p.x, p.z), _ => s.storm.next_center + r.in_disc() * s.storm.next_radius.max(3.0) * 0.8 };
                }
            }
            let d = self.goal[i] - pos; let (yaw, _) = math::dir_to_yaw_pitch(vec3(d.x, 0.0, d.y)); o.yaw = yaw; o.pitch = -0.3; o.mv = Vec2::Y; o.sprint = true; o.jump = r.chance(0.02);
            if a.interact.is_some_and(|t| !matches!(t, Interact::Pickup(_)) || a.slots.iter().any(|s| s.is_none())) { o.use_held = true; if matches!(a.interact, Some(Interact::Chest(_))) { o.mv = Vec2::ZERO } o.use_pressed = r.chance(0.2) && a.slots.iter().any(|s| s.is_none()); }
            if a.selected == 0 || a.gun().is_none() { if let Some(k) = a.slots.iter().position(|s| s.is_some_and(|s| s.item.is_gun())) { o.select_slot = Some(k as u8 + 1) } }
            if let Some(f) = self.foe[i].filter(|f| s.actors[*f].alive) {
                let t = s.actors[f].center() + r.on_sphere() * 0.7; let (y, p) = aim_angles(&a.mv, a.ads, t); o.yaw = y - a.recoil.y; o.pitch = p - a.recoil.x; o.sprint = false; o.fire = a.gun().is_none_or(|g| g.auto) || s.tick % 12 < 6; o.ads = true; o.mv = vec2((s.time + i as f32).sin().signum(), if a.gun().is_some() { 0.1 } else { 1.0 });
                if r.chance(0.03) && a.res.iter().any(|r| *r >= 10) { o.build_piece = Some(PieceKind::Wall); o.fire = true; }
            }
            if a.build_piece.is_some() && o.build_piece.is_none() { o.build_toggle = true }
        }
    }
}
