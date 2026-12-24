//! Turns simulation state and the event stream into the HudState snapshot the UI draws.
use pal_input::{Act, Input};
use crate::{play::*};
use pal_core::{scene::Camera, *};
use pal_sim::{item_name, Interact, Phase};

#[derive(Default)]
pub struct HudTrack {
    pub blows: crate::blows::Blows,
    numbers: Vec<(ActorId, DamageNumber)>, broke: Option<(ActorId, Vec3)>, feed: Vec<KillFeed>, dirs: Vec<(Vec3, f32)>, hit: Option<(f32, bool, bool)>, banner: Option<(String, String, f32)>, elim: Option<(String, f32)>, place_name: Option<(String, f32)>, last_poi: Option<usize>, poi_t: f32,
    pub hurt: f32, pub heal: f32, pub denied: f32, last_hp: f32, pub marker: Option<Vec2>, survived: f32,
}
const BANNER_SECS: f32 = 4.0;
impl HudTrack {
    pub fn event(&mut self, e: &GameEvent, m: &Match) {
        let name = |a: ActorId| m.sim.actors.get(a as usize).map(|a| a.name.clone()).unwrap_or_default(); let v = m.view_of;
        self.blows.event(e, v, m.viewed().mv.pos, &|i| m.sim.actors.get(i as usize).map(|a| a.mv.pos));
        match *e {
            GameEvent::Damage { target, by, amount, head, shield, pos } => {
                if by == Some(v) && target != v {
                    // Pellets of one shot merge into one number.
                    let rest = !shield && self.broke == Some((target, pos)); // the part behind a broken shield belongs to the same hit
                    match self.numbers.iter_mut().find(|n| n.0 == target && n.1.age < 0.12 && (n.1.shield == shield || rest)) { Some(n) => { n.1.amount += amount; n.1.head |= head; n.1.pos = pos } None => { if self.numbers.len() > 24 { self.numbers.remove(0); } self.numbers.push((target, DamageNumber { pos, amount, head, shield, age: 0.0 })) } }
                    let keep = self.hit.filter(|h| h.0 < 0.05); self.hit = Some((0.0, head || keep.is_some_and(|h| h.1), keep.is_some_and(|h| h.2)));
                }
                if target == v { self.hurt = (self.hurt + 0.12 + amount / 90.0).min(1.0); if let Some(p) = by.filter(|b| *b != v).and_then(|b| m.sim.actors.get(b as usize)).map(|a| a.mv.pos) { self.dirs.retain(|d| d.0.distance_squared(p) > 9.0); self.dirs.push((p, 0.0)); if self.dirs.len() > 6 { self.dirs.remove(0); } } }
            }
            GameEvent::ShieldBreak { actor, .. } => self.broke = self.numbers.iter().rev().find(|n| n.0 == actor && n.1.shield && n.1.age < 0.02).map(|n| (actor, n.1.pos)),
            GameEvent::Eliminated { actor, by, item, .. } => {
                let victim = name(actor); let killer = by.map(name).unwrap_or_else(|| if m.sim.actors.get(actor as usize).is_some_and(|a| a.in_storm) { "The Squall".into() } else { String::new() });
                self.feed.insert(0, KillFeed { killer, victim: victim.clone(), item, rarity: m.sim.actors.get(actor as usize).and_then(|a| a.out_by), age: 0.0, mine: by == Some(ME) || actor == ME }); self.feed.truncate(4);
                if by == Some(v) && actor != v { self.elim = Some((victim, 0.0)); self.hit = Some((0.0, self.hit.is_some_and(|h| h.1 && h.0 < 0.05), true)) }
            }
            GameEvent::StormWarning { secs } => self.say("The Squall is coming", &if secs >= 1.0 { format!("Closing in {}", clock(secs)) } else { "Check your map".into() }),
            GameEvent::StormMoving => self.say("The Squall is moving", "Head for the marked circle"),
            GameEvent::SupplySpawned { .. } => self.say("Supply drop inbound", "Watch for the striped parachute"),
            GameEvent::ConsumeEnd { actor, .. } if actor == v => self.heal = 1.0,
            GameEvent::BuildDenied { actor } if actor == v => self.denied = 1.0,
            _ => {}
        }
    }
    fn say(&mut self, a: &str, b: &str) { self.banner = Some((a.into(), b.into(), 0.0)) }
    pub fn update(&mut self, m: &Match, dt: f32) {
        for n in &mut self.numbers { n.1.age += dt } self.numbers.retain(|n| n.1.age < 1.1); for f in &mut self.feed { f.age += dt } self.feed.retain(|f| f.age < 6.0);
        self.blows.update(dt); for d in &mut self.dirs { d.1 += dt } self.dirs.retain(|d| d.1 < 1.6);
        if let Some(h) = &mut self.hit { h.0 += dt; if h.0 > 0.8 { self.hit = None } } if let Some(b) = &mut self.banner { b.2 += dt; if b.2 > BANNER_SECS { self.banner = None } }
        if let Some(e) = &mut self.elim { e.1 += dt; if e.1 > 3.0 { self.elim = None } } if let Some(l) = &mut self.place_name { l.1 += dt; if l.1 > 4.0 { self.place_name = None } }
        self.hurt = (self.hurt - dt * 1.7).max(0.0); self.heal = (self.heal - dt * 1.4).max(0.0); self.denied = (self.denied - dt * 3.0).max(0.0);
        let a = m.viewed(); if a.health > self.last_hp + 0.5 && self.last_hp > 0.0 { self.heal = self.heal.max(0.5) } self.last_hp = a.health; if m.me().alive { self.survived = m.sim.time }
        self.poi_t -= dt;
        if self.poi_t <= 0.0 { self.poi_t = 0.4; let p = vec2(a.mv.pos.x, a.mv.pos.z); let here = if matches!(a.mv.mode, MoveMode::Ground | MoveMode::Glide) { m.sim.world.pois.iter().position(|q| q.named && q.pos.distance(p) < q.radius) } else { None };
            if here.is_some() && here != self.last_poi { self.place_name = here.map(|i| (m.sim.world.pois[i].name.clone(), 0.0)); self.last_poi = here } }
    }
    pub fn fill(&self, h: &mut HudState, m: &Match, cam: &Camera, input: &Input) {
        let a = m.viewed(); let sim = &m.sim; let g = current_gun(a);
        h.health = a.health; h.shield = a.shield; h.selected = a.selected;
        for (v, s) in h.slots.iter_mut().zip(&a.slots) { *v = s.map_or(SlotView::default(), |s| SlotView { item: Some(s.item), rarity: Some(s.rarity), count: if s.item.is_gun() || s.item.def().charges > 0 { s.mag } else { s.count }, is_gun: s.item.is_gun() }) }
        let st = a.held_stack(); h.item_name.clear(); h.item_name.push_str(match a.held() { Some(k) => item_name(k), None => "" }); h.item_rarity = st.map(|s| s.rarity);
        h.mag = st.map_or(0, |s| if s.item.is_gun() || s.item.def().charges > 0 { s.mag } else { s.count }); h.reserve = st.and_then(|s| pal_sim::gun(s.item, s.rarity)).map_or(0, |g| a.ammo[g.ammo.min(4)]); h.res = a.res;
        h.build_mode = a.build_piece.is_some(); h.build_piece = a.build_piece; h.build_mat = Some(a.build_mat);
        h.edit = a.edit.as_ref().and_then(|e| { let p = sim.build.pieces.get(&e.piece)?; let (cols, rows) = pal_build::BuildWorld::edit_dims(p.key.kind); Some(EditView { kind: p.key.kind, cols, rows, selected: (0..cols as u16 * rows as u16).map(|i| e.mask >> i & 1 == 1).collect(), hover: e.hover, cells: sim.build.edit_cells(e.piece) }) });
        let spread = if g.is_some() { a.spread } else { 0.004 }; h.spread_px = spread.tan() / (cam.fov_y * 0.5).tan() * h.size.y * 0.5; h.scope = m.rig.scope; h.ads = a.ads;
        h.crosshair = a.alive && matches!(a.mv.mode, MoveMode::Ground) && h.scope < 0.5; h.shotgun = g.is_some_and(|g| g.pellets > 1);
        (h.hit_age, h.hit_head, h.hit_kill) = self.hit.unwrap_or((-1.0, false, false));
        let yaw = if m.live_view() { m.yaw } else { a.mv.yaw }; let eye = a.mv.pos;
        self.blows.fill(&mut h.blows, eye, yaw); h.damage_dirs.clear(); h.damage_dirs.extend(self.dirs.iter().map(|(p, age)| (math::wrap_angle(math::dir_to_yaw_pitch(*p - eye).0 - yaw), *age)));
        h.numbers.clear(); h.numbers.extend(self.numbers.iter().map(|n| n.1)); h.feed.clone_from(&self.feed);
        h.prompt = a.interact.and_then(|i| self.prompt(i, m, a, input));
        h.progress = match a.action.kind {
            ActionKind::Reload | ActionKind::ReloadShell => Some(("Reloading".to_string(), math::saturate(a.action.t / a.action.dur.max(0.01)))),
            ActionKind::Consume => Some((a.held().map_or(String::new(), |k| item_name(k).to_string()), math::saturate(a.action.t / a.action.dur.max(0.01)))), _ => None };
        m.extra.hud(sim, m.view_of, h); h.build_denied = self.denied; crate::connect::build::hud(sim, a, cam, h);
        h.alive = sim.alive() as u32; h.kills = m.me().kills;
        let s = &sim.storm; h.storm_secs = s.timer.max(0.0);
        h.storm_label = match sim.phase { Phase::Lobby => { h.storm_secs = sim.lobby_t.max(0.0); "Courier departs" } Phase::Transport if a.mv.mode == MoveMode::Transport => { h.storm_secs = (sim.transport.dur - sim.transport.t).max(0.0); if sim.transport.can_jump() { "Jump window" } else { "Doors opening" } } _ if !s.active => "Squall gathering", _ if s.shrinking => "Squall moving", _ => "Squall holds" }.into();
        h.player_pos = if a.mv.mode == MoveMode::Transport { m.transport_pos() } else { m.pose(m.view_of as usize).pos }; h.yaw = yaw; h.zone = (s.center, s.radius); h.next_zone = s.active.then_some((s.next_center, s.next_radius));
        let t = &sim.transport; let xz = |p: Vec3| vec2(p.x, p.z); h.transport = t.active.then(|| (xz(t.from), xz(t.to), t.t / t.dur.max(1e-3))); h.marker = self.marker;
        h.in_storm = a.in_storm; h.altitude = matches!(a.mv.mode, MoveMode::Skydive | MoveMode::Glide).then(|| (h.player_pos.y - sim.phys.ground(h.player_pos.x, h.player_pos.z).max(0.0)).max(0.0));
        h.banner.clone_from(&self.banner); h.elim_banner.clone_from(&self.elim); h.location.clone_from(&self.place_name);
        let me = m.me(); h.place = if m.won_for.is_some() { 1 } else if me.place > 0 { me.place } else { h.alive }; h.damage_dealt = me.damage_dealt; h.accuracy = if me.shots > 0 { me.hits as f32 / me.shots as f32 } else { 0.0 }; h.survived = self.survived;
        h.spectating = (m.view_of != ME).then(|| a.name.clone());
        if a.mv.mode == MoveMode::Transport && sim.transport.can_jump() && h.prompt.is_none() { h.prompt = Some(WorldPrompt { pos: cam.pos + cam.fwd() * 12.0 - Vec3::Y * 2.0, title: "Jump".into(), sub: String::new(), rarity: None, key: label(input, Act::Jump), progress: 0.0, item: None }) }
    }
    fn prompt(&self, i: Interact, m: &Match, a: &pal_sim::Actor, b: &Input) -> Option<WorldPrompt> {
        let key = label(b, Act::Use); let mk = |pos, title: String, sub: String, rarity, item| Some(WorldPrompt { pos, title, sub, rarity, key: key.clone(), progress: a.interact_t, item });
        match i {
            Interact::Pickup(id) => { let p = m.sim.pickups.iter().find(|p| p.id == id)?; let full = !p.stack.item.is_ammo_or_res() && a.slots.iter().all(|s| s.is_some()); mk(p.pos + Vec3::Y * 0.75, item_name(p.stack.item).into(), if full { "Swap".into() } else if p.stack.count > 1 { format!("x{}", p.stack.count) } else { "Pick up".into() }, Some(p.stack.rarity), Some(p.stack.item)) }
            Interact::Chest(id) => { let c = m.sim.chests.get(id as usize)?; mk(c.pos + Vec3::Y * 1.0, if c.ammo { "Ammo case" } else if c.bonded { "Bonded locker" } else { "Salvage locker" }.into(), "Open".into(), None, None) }
            Interact::Supply(id) => { let s = m.sim.supplies.get(id as usize)?; mk(s.pos + Vec3::Y * 1.7, "Supply crate".into(), "Open".into(), Some(Rarity::Legendary), None) }
            Interact::Other(_) => { let o = a.offer?; let (title, pos) = m.extra.vehicle.as_ref().and_then(|v| v.sign(&o)).unwrap_or((o.title, o.pos)); Some(WorldPrompt { pos, title: title.into(), sub: o.verb.into(), rarity: o.rarity, key: if o.enabled { key } else { String::new() }, progress: if o.enabled && o.hold.is_finite() && o.hold > 0.0 { a.interact_t } else { 0.0 }, item: None }) }
        }
    }
}
pub fn clock(s: f32) -> String { let s = s.max(0.0) as u32; format!("{}:{:02}", s / 60, s % 60) }
/// What is printed on the button for an action, on the device in use.
fn label(i: &Input, a: Act) -> String { let u = i.using(); i.binds().label_on(a, u.device(), u.family()) }
/// Keycap labels for the UI from the live bindings.
pub fn keys(i: &Input) -> pal_ui::Keys { use Act::*; let l = |a| label(i, a); pal_ui::Keys { forward: l(Forward), pickaxe: l(Pickaxe), slots: [Slot1, Slot2, Slot3, Slot4, Slot5].map(l), pieces: [Wall, Floor, Ramp, Pyramid].map(l), build: l(BuildMode), edit: l(Edit), rotate: l(Rotate), material: l(Material), use_: l(Use), reload: l(Reload), map: l(Map), inventory: l(Inventory), jump: l(Jump), menu: l(Menu), fire: l(Fire), drop: l(Drop), aim: l(Ads), accept: if i.using().device() == pal_input::Device::Pad { l(MenuAccept) } else { "LMB".into() } } }
