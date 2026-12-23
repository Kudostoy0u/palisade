//! Setup commands for scripts: they place things, then ordinary input plays. Never reachable from the game itself.
use crate::{autorun::Args, game::Game, play::*};
use pal_core::{phys::*, scene::Camera, *};
use pal_move::MoveState;
use pal_sim::{gun, Stack};

pub fn run(g: &mut Game, a: &Args) -> Result<(), String> {
    let assets = &g.assets; let m = g.m.as_mut().ok_or("needs a running match")?;
    match a.s(0) {
        "face" => match a.s(1) {
            "bot" => { let i = a.num(2)? as usize; let t = m.sim.actors.get(i).ok_or("no such bot")?.mv.pos + Vec3::Y * 1.25; aim_at(m, t) }
            "centre" => { let p = m.me().mv.pos; m.yaw = math::dir_to_yaw_pitch(vec3(-p.x, 0.0, -p.z)).0; m.pitch = a.opt(2, 0.0)?.to_radians() }
            _ => { m.yaw = a.num(1)?.to_radians(); m.pitch = a.opt(2, 0.0)?.to_radians() }
        },
        "god" => m.god = a.on(1), "freeze" => m.frozen_ai = a.on(1),
        "auto" => return Err("choose --autoplay at start instead".into()),
        "hp" => { let me = &mut m.sim.actors[0]; me.health = a.num(1)?; me.shield = a.opt(2, 0.0)? }
        "res" => m.sim.actors[0].res = [a.num(1)? as u32; 3], "ammo" => m.sim.actors[0].ammo = [a.num(1)? as u32; 5],
        "give" => {
            let k = ItemKind::ALL.into_iter().find(|k| format!("{k:?}").eq_ignore_ascii_case(a.s(1))).ok_or("unknown item")?;
            let r = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary].into_iter().find(|r| format!("{r:?}").eq_ignore_ascii_case(a.s(2))).unwrap_or(Rarity::Common);
            let me = &mut m.sim.actors[0]; let i = match a.opt(3, 0.0)? as usize { 0 => me.slots.iter().position(|s| s.is_none()).unwrap_or(0), n => (n - 1).min(4) };
            me.slots[i] = Some(Stack::new(k, r, if k.is_gun() { 1 } else { 3 })); let _ = gun(k, r);
        }
        "tp" => m.teleport(vec2(a.num(1)?, a.num(2)?)),
        "poi" => { let p = find_poi(&m.sim.world, &a.0[1..].join(" ")).ok_or("no such place")?; m.teleport(p) }
        "spot" => spot(m, assets, a.s(1), a.opt(2, 0.0)? as usize)?,
        "near" => { let d = a.opt(2, 4.0)?; let me = m.me().mv.pos; let reg = &assets.reg;
            let (i, o) = assets.world.objects.iter().enumerate().filter(|(i, o)| m.sim.objects[*i].alive && reg.asset(o.mesh).name.starts_with(a.s(1))).min_by(|x, y| x.1.pos.distance_squared(me).total_cmp(&y.1.pos.distance_squared(me))).ok_or("no such object")?;
            let as_ = reg.asset(o.mesh); let _ = i; let c = o.pos + Vec3::Y * (as_.max.y * o.scale * 0.5).min(1.3); stand_before(m, o.pos, d); aim_at(m, c) }
        "locker" => { let me = m.me().mv.pos; let c = *m.sim.chests.iter().filter(|c| !c.ammo && !c.opened).min_by(|x, y| x.pos.distance_squared(me).total_cmp(&y.pos.distance_squared(me))).ok_or("no locker")?;
            let f = c.pos + math::yaw_dir(c.yaw) * a.opt(1, 2.2)?; put(m, 0, f); aim_at(m, c.pos + Vec3::Y * 0.3) }
        "bot" => { let i = a.num(1)? as usize; if i == 0 || i >= m.sim.actors.len() { return Err("no such bot".into()) }
            let p = m.me().mv.pos + math::yaw_dir(m.yaw + a.opt(3, 0.0)?.to_radians()) * a.num(2)?; let yaw = math::dir_to_yaw_pitch(m.me().mv.pos - p).0; let y = floor_at(&m.sim.phys, p); put(m, i, vec3(p.x, y, p.z));
            let b = &mut m.sim.actors[i]; b.mv.yaw = yaw; b.mv.pitch = 0.0; b.health = 100.0; b.shield = 50.0; if !a.s(4).is_empty() { b.outfit = a.num(4)? as u8 % pal_character::OUTFITS_READY as u8 } b.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1)); b.selected = 1; m.settle() }
        "storm" => { let me = m.me().mv.pos; let c = vec2(me.x, me.z); let f = math::yaw_dir(m.yaw); let s = &mut m.sim.storm; s.active = true; s.shrinking = false; s.timer = 60.0;
            match a.s(1) {
                "off" => { s.active = false; s.dps = 0.0 }
                "kill" => { s.center = c + Vec2::splat(900.0); s.radius = 20.0; s.dps = 60.0; let me = &mut m.sim.actors[0]; me.health = 1.0; me.shield = 0.0 }
                "win" => { s.center = c; s.radius = 25.0; s.dps = 500.0; for b in &mut m.sim.actors[1..] { b.shield = 0.0; b.health = 1.0; if vec2(b.mv.pos.x, b.mv.pos.z).distance(c) < 40.0 { b.mv.pos.x += 120.0 } } }
                _ => { let d = a.num(1)?; s.radius = 260.0; s.center = c - vec2(f.x, f.z) * (260.0 - d) }
            }
            s.next_center = s.center; s.next_radius = s.radius * 0.6; s.from_center = s.center; s.from_radius = s.radius }
        "supply" => { let p = m.me().mv.pos + math::yaw_dir(m.yaw) * a.num(1)?; let g = m.sim.phys.ground(p.x, p.z); let id = m.sim.spawn_supply(vec2(p.x, p.z)); if let Some(s) = m.sim.supplies.iter_mut().find(|s| s.id == id) { s.pos.y = g + 11.0 } m.settle(); aim_at(m, vec3(p.x, g + 11.5, p.z)) }
        "forts" => forts(m),
        "wearboard" => wear_board(m),
        "lineup" => { let me = m.me().mv.pos; let r = math::yaw_right(m.yaw); let guns = [ItemKind::AssaultRifle, ItemKind::PumpShotgun, ItemKind::Smg, ItemKind::Sniper, ItemKind::Pistol, ItemKind::Launcher, ItemKind::TacShotgun, ItemKind::Medkit];
            let n = pal_character::OUTFITS_READY.min(m.sim.actors.len()).min(guns.len()); for i in 0..n { let p = me + r * (i as f32 - (n as f32 - 1.0) * 0.5) * 1.25; let y = floor_at(&m.sim.phys, p); put(m, i, vec3(p.x, y, p.z)); let yaw = m.yaw + std::f32::consts::PI; let b = &mut m.sim.actors[i]; b.outfit = i as u8; b.mv.yaw = yaw; b.mv.pitch = 0.0; b.slots[0] = Some(Stack::new(guns[i], Rarity::Epic, 1)); b.selected = 1 }
            m.yaw += std::f32::consts::PI; m.settle() }
        _ => return crate::connect::cheat(m, a),
    }
    Ok(())
}
pub(crate) fn put(m: &mut Match, i: usize, p: Vec3) { let a = &mut m.sim.actors[i]; a.alive = true; a.mv = MoveState::spawn(p, a.mv.yaw, MoveMode::Ground); a.mv.grounded = true; m.settle() }
fn floor_at(p: &PhysWorld, at: Vec3) -> f32 { p.raycast(at + Vec3::Y * 2.5, Vec3::NEG_Y, 40.0, |_| false).map_or(p.ground(at.x, at.z), |h| h.pos.y) }
/// Point the view so the crosshair (not the head) is on the target, whatever the camera offset.
pub(crate) fn aim_at(m: &mut Match, t: Vec3) {
    (m.yaw, m.pitch) = math::dir_to_yaw_pitch(t - m.me().mv.eye());
    for _ in 0..6 { let mut s = m.me().mv.clone(); s.yaw = m.yaw; s.pitch = m.pitch; let (o, _, _) = pal_move::aim(&s, m.me().ads, &m.sim.phys, 500.0); (m.yaw, m.pitch) = math::dir_to_yaw_pitch(t - o) }
}
/// Stand `d` metres from `p` on the most open side.
pub(crate) fn stand_before(m: &mut Match, p: Vec3, d: f32) {
    let ph = &m.sim.phys; let mut c = vec![];
    let best = (0..16).map(|i| { let a = i as f32 * 0.3927; let q = p + vec3(a.cos(), 0.0, a.sin()) * d; let q = vec3(q.x, ph.ground(q.x, q.z), q.z); ph.capsule_contacts(q + Vec3::Y * 0.9, q + Vec3::Y * 1.5, 0.4, &mut c, |_| false); (c.len() as f32 * 10.0 + (q.y - p.y).abs(), q) }).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(p, |b| b.1);
    put(m, 0, best)
}
pub(crate) fn spot(m: &mut Match, a: &crate::assets::Assets, kind: &str, nth: usize) -> Result<(), String> {
    let w = &a.world; let hf = &w.terrain.hf; let n = hf.n; let at = |i: usize| hf.origin + vec2((i % n) as f32, (i / n) as f32) * hf.spacing;
    let count = |p: Vec2, r: f32, pre: &str| w.objects.iter().filter(|o| vec2(o.pos.x, o.pos.z).distance_squared(p) < r * r && a.reg.asset(o.mesh).name.starts_with(pre)).count();
    let far_ok = |p: Vec2| hf.height(p.x, p.y) > 0.6;
    // Candidates on a coarse lattice; score decides.
    let best = |score: &dyn Fn(Vec2) -> f32| -> Option<Vec2> { let mut b = (0.0, None); let step = (24.0 / hf.spacing).max(1.0) as usize; for j in (0..n).step_by(step) { for i in (0..n).step_by(step) { let p = at(j * n + i); if !far_ok(p) { continue } let s = score(p); if s > b.0 { b = (s, Some(p)) } } } b.1 };
    match kind {
        "town" => { let p = w.pois.iter().filter(|p| p.named).max_by_key(|p| count(p.pos, p.radius, "kit/")).ok_or("no places")?.pos; m.teleport(p + vec2(9.0, 14.0)); let e = m.me().mv.pos; let mut d = (p - vec2(e.x, e.z)).normalize_or(Vec2::NEG_Y); d = d.rotate(vec2(0.96, 0.28)); m.yaw = (-d.x).atan2(-d.y); m.pitch = 0.0 }
        "interior" => {
            let want = ["clutter/sofa", "clutter/bed", "clutter/armchair", "clutter/table", "clutter/counter", "clutter/desk"]; let mut c = vec![]; let mut seen: Vec<Vec3> = vec![];
            for o in w.objects.iter().filter(|o| want.contains(&a.reg.asset(o.mesh).name.as_str())) { for k in 0..12 {
                let q = o.pos + math::yaw_dir(k as f32 * 0.5236) * 2.4 + Vec3::Y * 0.3; let ph = &m.sim.phys; let Some(f) = ph.raycast(q + Vec3::Y * 0.8, Vec3::NEG_Y, 2.5, |_| false) else { continue }; if (f.pos.y - o.pos.y).abs() > 0.4 || ph.raycast(f.pos + Vec3::Y * 1.0, Vec3::Y, 6.0, |_| false).is_none() { continue }
                ph.capsule_contacts(f.pos + Vec3::Y * 0.6, f.pos + Vec3::Y * 1.6, 0.42, &mut c, |_| false); if !c.is_empty() || !ph.line_clear(f.pos + Vec3::Y * 1.5, o.pos + Vec3::Y * 1.4, |_| false) { continue }
                let (p, t) = (f.pos, o.pos); if seen.iter().any(|s| s.distance(p) < 45.0) { continue } seen.push(p); if seen.len() <= nth { continue } put(m, 0, p); m.yaw = math::dir_to_yaw_pitch(t - p).0; m.pitch = -0.12; return Ok(()) } }
            return Err("no furnished room found".into())
        }
        "forest" => { let p = best(&|p| { let k = count(p, 26.0, "nature/oak") + count(p, 26.0, "nature/pine") + count(p, 26.0, "nature/maple") + count(p, 26.0, "nature/birch"); k as f32 - count(p, 26.0, "kit/") as f32 }).ok_or("no forest")?; m.teleport(p); m.pitch = 0.05 }
        "snow" => { let p = best(&|p| { let c = ((p - hf.origin) / hf.spacing).round(); w.terrain.splat_b[c.y as usize * n + c.x as usize][1] as f32 / 255.0 * 10.0 - (hf.normal(p.x, p.y).y - 1.0).abs() * 20.0 + count(p, 30.0, "nature/pine_snow").min(8) as f32 * 0.3 }).ok_or("no snow")?; m.teleport(p) }
        "coast" => { let p = best(&|p| { let h = hf.height(p.x, p.y); if h > 3.0 { return 0.0 } let mut sea = 0.0f32; for k in 0..16 { let d = Vec2::from_angle(k as f32 * 0.3927); if hf.height(p.x + d.x * 30.0, p.y + d.y * 30.0) < -0.5 { sea += 1.0 } } 1.0 + 6.0 - (sea - 6.0).abs() + hf.normal(p.x, p.y).y }).ok_or("no coast")?; m.teleport(p);
            let e = m.me().mv.pos; let mut d = Vec2::ZERO; for k in 0..32 { let v = Vec2::from_angle(k as f32 * 0.19635); if hf.height(e.x + v.x * 40.0, e.z + v.y * 40.0) < -0.5 { d += v } } let d = d.rotate(vec2(0.86, 0.5)); if d.length() > 0.1 { m.yaw = (-d.x).atan2(-d.y) } m.pitch = -0.05 }
        "open" => { let p = best(&|p| { let k = count(p, 22.0, ""); let nr = hf.normal(p.x, p.y).y; if nr < 0.985 { return 0.0 } 50.0 - (k as f32).min(49.0) - p.length() * 0.01 }).ok_or("no open ground")?; m.teleport(p); m.pitch = 0.0 }
        o => return Err(format!("unknown spot '{o}'")),
    }
    m.settle(); Ok(())
}
/// A fixed camera that looks at a place: `view NAME BEARING DIST HEIGHT [FOV]`. Bearing is where the camera stands, degrees clockwise from north.
/// It turns a little if a wall would fill the picture, so the same command survives changes to the town.
pub fn viewpoint(m: &Match, a: &Args) -> Result<Camera, String> {
    let ph = &m.sim.phys; let c = if a.s(1) == "island" { Vec2::ZERO } else { find_poi(&m.sim.world, &a.s(1).replace('_', " ")).ok_or(format!("no place called '{}'", a.s(1)))? }; let (b, d, h) = (a.num(2)?, a.num(3)?, a.num(4)?);
    let t = vec3(c.x, ph.ground(c.x, c.y).max(0.0) + if d > 400.0 { 0.0 } else { 3.2 }, c.y); let fov = a.opt(5, 50.0)?.to_radians(); let mut best = (f32::MIN, Camera::default());
    for i in 0..13 { let turn = ((i + 1) / 2) as f32 * if i % 2 == 0 { 12.0 } else { -12.0 }; let r = (b + turn).to_radians(); let q = c + vec2(r.sin(), -r.cos()) * d; let p = vec3(q.x, ph.ground(q.x, q.y).max(0.0) + h, q.y);
        let dir = (t - p).normalize(); let free = ph.raycast(p, dir, d, |_| false).map_or(d, |r| r.t) / d; let score = free.min(0.45) - i as f32 * 0.004; if score > best.0 { let (y, x) = math::dir_to_yaw_pitch(dir); best = (score, Camera { pos: p, rot: math::look_rot(y, x), fov_y: fov, near: 0.08 }) } }
    Ok(best.1)
}
/// Nine finished walls 17.5 m ahead, outsides facing us: wood, brick, metal from the ground up; whole, worn, nearly gone from left to right.
fn wear_board(m: &mut Match) {
    use pal_build::*; let look = math::yaw_dir(m.yaw); let dir = (0..4u8).max_by(|x, y| look.dot(dir_step(*x).as_vec3()).total_cmp(&look.dot(dir_step(*y).as_vec3()))).unwrap_or(0); let right = dir_step((dir + 3) & 3);
    let c = cell_of(m.me().mv.pos + Vec3::Y * 0.4); m.teleport(vec2((c.x as f32 + 0.5) * GRID, (c.z as f32 + 0.5) * GRID)); let c0 = cell_of(m.me().mv.pos + Vec3::Y * 0.4); let sim = &mut m.sim;
    for (j, r) in [Resource::Wood, Resource::Brick, Resource::Metal].into_iter().enumerate() { for (i, hp) in [1.0f32, 0.5, 0.2].into_iter().enumerate() {
        let key = SlotKey::wall(c0 + dir_step(dir) * 3 + right * (i as i32 - 1) + IVec3::Y * j as i32, dir);
        if let Some(id) = sim.build.place(&Placement { key, rot: (dir + 2) & 3, valid: true }, r, 0, &mut sim.phys) { if let Some(p) = sim.build.pieces.get_mut(&id) { p.built = 1.0; p.hp = p.max_hp * hp } } } }
    m.yaw = math::dir_to_yaw_pitch(dir_step(dir).as_vec3()).0; m.pitch = 0.0; m.settle()
}
/// Two finished two-storey forts 20 m apart, one shooter on each ramp, a few pieces shot up.
fn forts(m: &mut Match) {
    use pal_build::*; let me = m.me().mv.pos; let look = math::yaw_dir(m.yaw); let dir = (0..4u8).max_by(|x, y| look.dot(dir_step(*x).as_vec3()).total_cmp(&look.dot(dir_step(*y).as_vec3()))).unwrap_or(0); let step = dir_step(dir);
    let sim = &mut m.sim; let c0 = cell_of(me + Vec3::Y * 0.4);
    for (who, cell, face, res) in [(0u32, c0, dir, [Resource::Brick, Resource::Wood]), (1, c0 + step * 4, (dir + 2) & 3, [Resource::Metal, Resource::Brick])] {
        let up = cell + IVec3::Y; let mut plan: Vec<(SlotKey, u8, Resource)> = (0..4).map(|k| (SlotKey::wall(cell, k), k, res[0])).collect();
        plan.push((SlotKey::flat(PieceKind::Floor, up), face, res[1])); plan.push((SlotKey::wall(up, face), face, res[1])); plan.push((SlotKey::wall(up, (face + 1) & 3), (face + 1) & 3, res[1])); plan.push((SlotKey::flat(PieceKind::Ramp, up), face, res[1]));
        for (i, (key, rot, r)) in plan.into_iter().enumerate() { if let Some(id) = sim.build.place(&Placement { key, rot, valid: true }, r, who, &mut sim.phys) { if let Some(p) = sim.build.pieces.get_mut(&id) { p.built = 1.0; p.hp = p.max_hp * if i == 5 { 0.4 } else if i == 2 { 0.7 } else { 1.0 } } } }
        let o = (up.as_vec3() + vec3(0.5, 0.0, 0.5)) * vec3(GRID, GRID_H, GRID) + dir_step(face).as_vec3() * 1.2; let y = floor_at(&sim.phys, o + Vec3::Y * 3.0); let a = &mut sim.actors[who as usize]; a.alive = true; a.mv = MoveState::spawn(vec3(o.x, y, o.z), math::dir_to_yaw_pitch(dir_step(face).as_vec3()).0, MoveMode::Ground); a.mv.grounded = true;
        if who > 0 { a.health = 100.0; a.shield = 50.0; a.outfit = 3; a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1)); a.selected = 1 }
    }
    m.yaw = math::dir_to_yaw_pitch(step.as_vec3()).0; m.pitch = 0.0; m.settle()
}
