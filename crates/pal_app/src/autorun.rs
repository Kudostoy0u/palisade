//! Scripted play for tests and screenshots. Input goes through the same path as a real keyboard and mouse.
//!
//! One command per line, `#` starts a comment, `;` separates commands on a line. Actions use the names in pal_input::Act.
//! ```text
//! play [transport|ground|air|poi NAME]   start a match and wait for it        wait S
//! press ACT | down ACT | up ACT | hold ACT S (does not block)                 look DYAW DPITCH [S]  (degrees; + is left/up)
//! stick X Y S   left analogue stick, -1..1, +Y = forward: walking (0 0.5 3) has no key; prompts show controller labels until the next key press
//! face YAW PITCH | face bot N | face object                                   until COND TIMEOUT | expect COND
//! shot NAME                                                                   screen NAME (pins it) | screen auto
//! give ITEM [RARITY] [SLOT] | res N | ammo N | hp H S | god on|off            tp X Z | poi NAME | spot forest|coast|snow|town|open | near MESH_PREFIX [DIST] | locker [DIST]
//! bot N DIST ANGLE [OUTFIT] | freeze on|off | auto on|off                     storm DIST (negative: inside it) | storm off | storm kill | storm win
//! orbit YAW PITCH DIST [UP] [AHEAD] | orbit off | view PLACE|island BEARING DIST HEIGHT [FOV] | hud on|off | forts | wearboard                                   outfit N | lineup | supply DIST | ui ACTION | mark | log TEXT | quit
//! ```
//! Conditions compare a variable: `alive<=10`, `mode=glide`, `screen=Defeat`. See `value`.
use pal_input::{Act, Family, Input};
use crate::{cli::Start, game::Game, play::*};
use pal_core::{scene::Camera, *};
use pal_sim::Phase;

/// (name, what it shows, script). The final `shot` of each is written to --out.
pub const SCENARIOS: &[(&str, &str, &str)] = &[
    ("menu", "title screen with the live character", "wait 1.2; shot out"),
    ("settings", "settings screen", "wait 0.6; screen Settings; wait 0.6; shot out"),
    ("loading", "loading screen", "wait 0.3; screen Loading; wait 1.0; shot out"),
    ("courier", "aboard the Courier over the island", "play transport; until phase=transport 40; wait 9; look 25 -8; wait 0.4; shot out"),
    ("skydive", "freefall over the island", "play air; hold Forward 5; look 0 -22; wait 1.6; shot out"),
    ("glide", "under the glider", "play air; look 0 -55; hold Forward 30; until mode=glide 30; look 0 38; wait 1.6; shot out"),
    ("land", "just after landing", "play air; look 0 -70; hold Forward 40; until mode=ground 40; look 0 62; wait 0.6; shot out"),
    ("town", "street in a named place", "play ground; freeze on; spot town; wait 0.8; shot out"),
    ("interior", "inside a house", "play ground; freeze on; spot interior; wait 0.8; shot out"),
    ("forest", "among trees", "play ground; freeze on; spot forest; wait 0.8; shot out"),
    ("coast", "shoreline", "play ground; freeze on; spot coast; wait 0.8; shot out"),
    ("snow", "snow biome", "play ground; freeze on; spot snow; wait 0.8; shot out"),
    ("loot", "salvage locker and floor loot", "play ground; freeze on; locker 2.2; wait 0.6; hold Use 1.2; wait 2.0; look 0 -8; wait 0.2; shot out"),
    ("harvest", "chopping a tree", "play ground; freeze on; near nature/oak 1.9; wait 0.4; press Pickaxe; hold Fire 1.55; wait 1.5; shot out"),
    ("fight", "gunfight with muzzle flash and damage numbers", "play ground; freeze on; spot open; give AssaultRifle Epic 1; ammo 300; press Slot1; wait 1.0; bot 1 11 4 3; bot 2 24 -9 5; face bot 1; wait 0.3; hold Ads 3; wait 0.35; hold Fire 0.5; wait 0.42; shot out"),
    ("build", "building in three materials", "play ground; freeze on; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 0.4; press Ramp; hold Fire 0.1; hold Forward 1.0; wait 1.0; press Material; wait 0.1; look 88 0; press Wall; hold Fire 0.1; wait 0.4; press Material; wait 0.1; look 88 0; press Wall; hold Fire 0.1; wait 0.4; look -60 -6; press Floor; wait 0.5; orbit 40 -16 13; wait 0.3; shot out"),
    ("edit", "editing a wall", "play ground; freeze on; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 1.2; press Edit; wait 0.3; hold Fire 0.15; wait 0.5; shot out"),
    ("squall", "storm wall close by", "play ground; freeze on; spot open; storm 45; wait 1.5; shot out"),
    ("supply", "supply drop under its parachute", "play ground; freeze on; spot open; supply 22; wait 1.0; shot out"),
    ("map", "full map", "play ground; freeze on; spot town; wait 0.5; press Map; wait 0.8; shot out"),
    ("inventory", "inventory screen", "play ground; freeze on; spot town; give AssaultRifle Rare 1; give PumpShotgun Epic 2; give Medkit Uncommon 3; give ShieldSmall Uncommon 4; give Sniper Legendary 5; res 240; ammo 90; wait 0.5; press Inventory; wait 0.8; shot out"),
    ("scope", "sniper scope", "play ground; freeze on; spot open; give Sniper Legendary 1; ammo 30; press Slot1; wait 1.2; bot 1 70 0 2; face bot 1; hold Ads 4; wait 0.8; shot out"),
    ("lineup", "every finished outfit holding a weapon", "play ground; freeze on; spot open; lineup; wait 1.2; shot out"),
    ("paused", "pause menu", "play ground; freeze on; spot town; wait 0.6; press Menu; wait 0.6; shot out"),
    ("defeat", "defeat screen", "play ground; spot town; freeze on; wait 0.5; storm kill; until screen=Defeat 20; wait 1.2; shot out"),
    ("victory", "victory screen", "play ground; spot open; freeze on; god on; wait 0.5; storm win; until screen=Victory 20; wait 1.2; shot out"),
    ("world_zenith", "approach to Zenith Station", "play ground; freeze on; hud off; storm off; view Zenith_Station 150 62 9; wait 1.0; shot out"),
    ("world_emberside", "approach to Emberside", "play ground; freeze on; hud off; storm off; view Emberside 200 48 2.2; wait 1.0; shot out"),
    ("world_quillhaven", "approach to Quillhaven", "play ground; freeze on; hud off; storm off; view Quillhaven 240 55 4; wait 1.0; shot out"),
    ("world_meridian", "approach to Meridian Array", "play ground; freeze on; hud off; storm off; view Meridian_Array 250 60 3; wait 1.0; shot out"),
    ("world_gritstone", "approach to Gritstone Cut", "play ground; freeze on; hud off; storm off; view Gritstone_Cut 180 58 10; wait 1.0; shot out"),
    ("world_sluicegate", "approach to Sluicegate", "play ground; freeze on; hud off; storm off; view Sluicegate 30 55 5; wait 1.0; shot out"),
    ("world_lanternmouth", "approach to Lanternmouth", "play ground; freeze on; hud off; storm off; view Lanternmouth 300 52 2.2; wait 1.0; shot out"),
    ("world_carillon", "approach to Carillon", "play ground; freeze on; hud off; storm off; view Carillon 180 55 2.2; wait 1.0; shot out"),
    ("world_kerfwood", "approach to Kerfwood", "play ground; freeze on; hud off; storm off; view Kerfwood 60 46 2.2; wait 1.0; shot out"),
    ("world_stiltmere", "approach to Stiltmere", "play ground; freeze on; hud off; storm off; view Stiltmere 300 55 3; wait 1.0; shot out"),
    ("world_copperleaf", "approach to Copperleaf", "play ground; freeze on; hud off; storm off; view Copperleaf 20 55 2.2; wait 1.0; shot out"),
    ("world_ballast", "approach to Port Ballast", "play ground; freeze on; hud off; storm off; view Port_Ballast 160 58 8; wait 1.0; shot out"),
    ("drop_courier", "the Courier with the island below", "play transport; until phase=transport 40; hud off; wait 10; orbit 40 -30 46 4; wait 0.6; shot out"),
    ("drop_island", "the whole island from the air", "play ground; freeze on; hud off; storm off; view island 200 1150 620 46; wait 1.0; shot out"),
    ("drop_freefall", "freefall towards the middle of the island", "play air; storm off; face centre -28; hold Forward 5; wait 1.8; shot out"),
    ("drop_glider", "under the glider, land ahead", "play air; storm off; face centre -60; hold Forward 30; until mode=glide 30; face centre -16; wait 1.6; shot out"),
    ("combat_rifle", "aimed rifle fire at 11 m", "play ground; freeze on; spot open; give AssaultRifle Epic 1; ammo 300; press Slot1; wait 1.0; bot 1 11 4 3; bot 2 24 -9 5; face bot 1; wait 0.3; hold Ads 3; wait 0.35; hold Fire 0.5; wait 0.42; shot out"),
    ("combat_buildfight", "two forts trading fire", "play ground; freeze on; spot open; give AssaultRifle Epic 1; ammo 300; forts; press Slot1; wait 0.9; face bot 1; hold Fire 1.2; wait 0.35; orbit 68 -13 21 2.5 10; wait 0.1; shot out"),
    ("combat_wall_outside", "the squall wall seen from safe ground 160 m away", "play ground; freeze on; spot open; storm 160; wait 2.0; shot out"),
    ("combat_wall_inside", "caught in the squall, looking back to safety", "play ground; freeze on; god on; spot open; storm -45; wait 2.0; shot out"),
    ("build_three", "one of each material", "play ground; freeze on; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 0.4; press Ramp; hold Fire 0.1; hold Forward 1.0; wait 1.0; press Material; wait 0.1; look 88 0; press Wall; hold Fire 0.1; wait 0.4; press Material; wait 0.1; look 88 0; press Wall; hold Fire 0.1; wait 0.4; look -60 -6; press Floor; wait 0.5; orbit 40 -16 13; wait 0.3; shot out"),
    ("build_hologram", "placing a wall from the shoulder", "play ground; freeze on; spot open; res 500; press Wall; wait 0.6; shot out"),
    ("build_edit", "cutting a door", "play ground; freeze on; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 1.2; press Edit; wait 0.3; hold Fire 0.15; wait 0.5; shot out"),
    ("build_forts", "finished and damaged pieces, no HUD", "play ground; freeze on; hud off; spot open; forts; wait 0.6; orbit 52 -18 27 3 10; wait 0.3; shot out"),
    ("build_wear", "wood, brick and metal walls: whole, worn, nearly gone", "play ground; freeze on; hud off; spot open; wearboard; wait 0.8; orbit 14 -4 17 6 17.5; wait 0.3; shot out"),
    ("build_wear_back", "the same nine walls from the other side", "play ground; freeze on; hud off; spot open; wearboard; wait 0.8; orbit 164 -4 17 6 17.5; wait 0.3; shot out"),
    ("wallbreak", "a rocket takes a house wall out", "play ground; freeze on; god on; spot town; near kit/brick/wall 9; give Launcher Epic 1; ammo 30; press Slot1; wait 1.0; hold Fire 0.1; wait 0.62; shot out"),
    ("collapse", "a fort loses its base and comes down", "play ground; freeze on; god on; spot open; forts; give Launcher Epic 1; ammo 30; press Slot1; wait 0.9; face bot 1; look 0 -10; hold Fire 6; wait 5.2; orbit 60 -12 20 2.5 10; wait 0.2; shot out"),
    ("room_a", "furnished room, first building", "play ground; freeze on; spot interior 0; wait 0.8; shot out"),
    ("room_b", "furnished room, second building", "play ground; freeze on; spot interior 1; wait 0.8; shot out"),
    ("room_c", "furnished room, third building", "play ground; freeze on; spot interior 2; wait 0.8; shot out"),
    ("room_loot", "an opened locker indoors", "play ground; freeze on; locker 2.2; wait 0.6; hold Use 1.2; wait 2.0; look 0 -8; wait 0.2; shot out"),
    ("backs", "every finished outfit from behind", "play ground; freeze on; hud off; spot open; lineup; orbit 180 -4 5.4 1; wait 1.2; shot out"),
    ("sandbox_food", "a windfall apple in reach, with its prompt", "play ground; freeze on; storm off; hp 55 40; food apple 1.5; wait 0.8; shot out"),
    ("sandbox_eat", "halfway through eating it", "play ground; freeze on; storm off; hp 55 40; food apple 1.5; wait 0.6; press Use; wait 0.5; shot out"),
    ("sandbox_pump", "a fuel pump, holed and about to blow", "play ground; freeze on; storm off; god on; give AssaultRifle Epic 1; ammo 300; press Slot1; pump 13; wait 0.9; hold Fire 0.6; wait 1.6; shot out"),
    ("sandbox_blast", "the fuel stop goes up", "play ground; freeze on; storm off; god on; give AssaultRifle Epic 1; ammo 300; press Slot1; pump 13; wait 0.9; hold Fire 0.6; wait 3.1; shot out"),
    ("sandbox_fire", "burning ground after the blast", "play ground; freeze on; storm off; god on; give AssaultRifle Epic 1; ammo 300; press Slot1; pump 13; wait 0.9; hold Fire 0.6; wait 5.6; shot out"),
    ("strength_bar", "a damaged wood wall with its strength bar", "play ground; freeze on; storm off; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 3; press Pickaxe; wait 0.6; hold Fire 1.2; wait 1.35; shot out"),
    ("strength_refused", "a wall refused for want of material, with the reason", "play ground; freeze on; storm off; spot open; res 0; press Wall; wait 0.6; press Fire; wait 0.12; shot out"),
    ("swim_tread", "treading water, seen from behind", "play ground; freeze on; storm off; god on; swim 4; wait 2.5; shot out"),
    ("swim_stroke", "swimming towards the land", "play ground; freeze on; storm off; god on; swim 4; wait 1; hold Forward 3; wait 2.2; shot out"),
    ("door_closed", "a closed door in reach, with its prompt", "play ground; freeze on; storm off; tp 42.5 -74; door 1.9; wait 0.8; shot out"),
    ("door_half", "the door swinging open", "play ground; freeze on; storm off; tp 42.5 -74; door 1.9; wait 0.6; press Use; wait 0.22; shot out"),
    ("door_open", "the open door", "play ground; freeze on; storm off; tp 42.5 -74; door 1.9; wait 0.6; press Use; wait 1.6; shot out"),
    ("door_chopped", "an open door hit with the pickaxe: one leaf, not two", "play ground; freeze on; storm off; tp 42.5 -74; door 1.9; wait 0.6; press Use; wait 1.4; press Pickaxe; hold Fire 0.7; wait 0.55; shot out"),
    ("sandbox_brine", "the Glasswort brine works", "play ground; freeze on; storm off; brine 13; wait 0.8; shot out"),
];

const MENUS: &[&str] = &["menu", "settings", "loading", "paused", "map", "inventory", "defeat", "victory"];
/// Scenarios named by a comma list of names and groups. Groups: world, drop, combat, builds, rooms, menus, all.
pub fn select(spec: &str) -> Result<Vec<&'static (&'static str, &'static str, &'static str)>, String> {
    let mut v = vec![]; let exact = |w: &str| SCENARIOS.iter().any(|x| x.0 == w);
    for w in spec.split(',').filter(|w| !w.is_empty()) {
        let hits: Vec<_> = SCENARIOS.iter().filter(|s| if exact(w) { s.0 == w } else { match w { "all" => true, "menus" => MENUS.contains(&s.0), _ => s.0.strip_prefix(w.trim_end_matches('s')).is_some_and(|r| r.starts_with('_')) } }).collect();
        if hits.is_empty() { return Err(format!("unknown scenario '{w}'; try --headless-shot list")) } for h in hits { if !v.iter().any(|x: &&(&str, &str, &str)| x.0 == h.0) { v.push(h) } }
    }
    if v.is_empty() { Err("no scenario given".into()) } else { Ok(v) }
}
pub struct Runner { stick: Option<(Vec2, f32)>, cmds: Vec<(usize, Vec<String>)>, pc: usize, wait: f32, until: Option<(String, f32)>, turn: Option<(Vec2, f32)>, holds: Vec<(Act, f32)>, taps: Vec<Act>, orbit: Option<(f32, f32, f32, Vec3)>, view: Option<Camera>, gate: Option<crate::gate::GateCam>, mark: Vec3, t: f32, pub shot: Option<String>, pub failures: Vec<String>, pub done: bool, pub shots: Vec<String>, checks: u32 }
impl Runner {
    pub fn new(src: &str) -> Runner {
        let cmds = src.lines().enumerate().flat_map(|(n, l)| l.split('#').next().unwrap_or("").split(';').map(move |c| (n + 1, c.split_whitespace().map(String::from).collect::<Vec<_>>())).collect::<Vec<_>>()).filter(|c| !c.1.is_empty()).collect();
        Runner { stick: None, cmds, pc: 0, wait: 0.0, until: None, turn: None, holds: vec![], taps: vec![], orbit: None, view: None, gate: None, mark: Vec3::ZERO, t: 0.0, shot: None, failures: vec![], done: false, shots: vec![], checks: 0 }
    }
    pub fn needs_renderer(&self) -> bool { self.cmds.iter().any(|c| c.1[0] == "shot") }
    pub fn summary(&self) -> String { format!("{{\"commands\":{},\"checks\":{},\"failures\":[{}],\"shots\":[{}],\"seconds\":{:.2}}}", self.cmds.len(), self.checks, self.failures.iter().map(|f| format!("\"{}\"", crate::log::esc(f))).collect::<Vec<_>>().join(","), self.shots.iter().map(|f| format!("\"{}\"", crate::log::esc(f))).collect::<Vec<_>>().join(","), self.t) }
    fn fail(&mut self, line: usize, m: String) { let s = format!("line {line}: {m}"); crate::error!("script", "{s}"); self.failures.push(s) }

    /// Call before `Game::frame`. Runs commands until one needs time to pass.
    pub fn step(&mut self, g: &mut Game, input: &mut Input, dt: f32) {
        self.t += dt; for a in self.taps.drain(..) { input.release(a) }
        if let Some((v, left)) = &mut self.stick { *left -= dt; let v = if *left > 0.0 { *v } else { Vec2::ZERO }; input.sticks(v, Vec2::ZERO, Family::Letters); if v == Vec2::ZERO { self.stick = None } }
        self.holds.retain_mut(|h| { h.1 -= dt; if h.1 <= 0.0 { input.release(h.0); false } else { true } });
        if let Some((rate, left)) = &mut self.turn { let k = dt.min(*left); if let Some(m) = &mut g.m { m.yaw += rate.x * k; m.pitch = (m.pitch + rate.y * k).clamp(-1.5, 1.5) } *left -= dt; if *left <= 0.0 { self.turn = None } }
        if let Some((c, left)) = &mut self.until { *left -= dt; let (c, left) = (c.clone(), *left); match test(g, &c, self.mark) { Ok(true) => self.until = None, Ok(false) if left > 0.0 => return, Ok(false) => { let l = self.line(); self.fail(l, format!("timed out waiting for {c}; is {}", describe(g, &c, self.mark))); self.until = None } Err(e) => { let l = self.line(); self.fail(l, e); self.until = None } } }
        self.wait -= dt; if self.wait > 1e-4 { self.aim_camera(g); return }
        while self.wait <= 1e-4 && self.until.is_none() && self.shot.is_none() {
            let Some((line, c)) = self.cmds.get(self.pc).cloned() else { self.done = true; break }; self.pc += 1; self.wait = 0.0;
            if let Err(e) = self.exec(g, input, &c) { self.fail(line, format!("{}: {e}", c.join(" "))) }
            if self.done { break }
        }
        self.aim_camera(g);
    }
    fn line(&self) -> usize { self.cmds.get(self.pc.saturating_sub(1)).map_or(0, |c| c.0) }
    fn aim_camera(&self, g: &mut Game) {
        g.cam_override = self.gate.and_then(|c| c.camera(g)).or(self.view).or_else(|| { let (yaw, pitch, dist, off) = self.orbit?; let m = g.m.as_ref()?; let c = m.pose(0).vis + off; let d = math::look_dir(yaw, pitch); let free = m.sim.phys.raycast(c, -d, dist, |o| matches!(o, phys::Owner::Piece(_))).map_or(dist, |h| (h.t - 0.3).max(1.0)); Some(Camera { pos: c - d * free, rot: math::look_rot(yaw, pitch), fov_y: 0.85, near: 0.08 }) });
    }
    fn exec(&mut self, g: &mut Game, input: &mut Input, c: &[String]) -> Result<(), String> {
        let a = Args(c);
        match a.s(0) {
            "wait" => self.wait = a.num(1)?, "log" => crate::info!("script", "{}", c[1..].join(" ")), "quit" => self.done = true,
            "press" => { let k = a.act(1)?; input.press(k); self.taps.push(k) } "down" => input.press(a.act(1)?), "up" => input.release(a.act(1)?),
            "hold" => { let (k, t) = (a.act(1)?, a.num(2)?); input.press(k); self.holds.retain(|h| h.0 != k); self.holds.push((k, t)) }
            "stick" => self.stick = Some((vec2(a.num(1)?, a.num(2)?).clamp_length_max(1.0), a.num(3)?)),
            "look" => { let d = vec2(a.num(1)?.to_radians(), a.num(2)?.to_radians()); let t = a.opt(3, 0.0)?; let m = g.m.as_mut().ok_or("needs a running match")?; if t > 0.0 { self.turn = Some((d / t, t)) } else { m.yaw += d.x; m.pitch = (m.pitch + d.y).clamp(-1.5, 1.5) } }
            "until" => { let t = a.opt(2, 30.0)?; test(g, a.s(1), self.mark)?; self.until = Some((a.s(1).into(), t)) }
            "expect" => { self.checks += 1; if !test(g, a.s(1), self.mark)? { return Err(format!("is {}", describe(g, a.s(1), self.mark))) } }
            "mark" => self.mark = g.m.as_ref().ok_or("needs a running match")?.me().mv.pos,
            "orbit" => self.orbit = if a.s(1) == "off" { None } else { let y = g.m.as_ref().map_or(0.0, |m| m.yaw); Some((y + a.num(1)?.to_radians(), a.num(2)?.to_radians(), a.num(3)?, Vec3::Y * a.opt(4, 1.2)? + math::yaw_dir(y) * a.opt(5, 0.0)?)) },
            "view" => self.view = if a.s(1) == "off" { None } else { Some(crate::cheats::viewpoint(g.m.as_ref().ok_or("needs a running match")?, &a)?) }, "hud" => g.no_hud = !a.on(1),
            "gate" | "gatecam" | "gateface" => crate::gate::run(g, &a, &mut self.gate)?,
            "shot" => self.shot = Some(a.s(1).into()),
            "ui" => { let u = match a.s(1) { "play" => UiAction::Play, "menu" => UiAction::QuitToMenu, "resume" => UiAction::Resume, "back" => UiAction::Back, "settings" => UiAction::OpenSettings, "outfit" => UiAction::NextOutfit(1), "quit" => UiAction::Quit, "drop" => UiAction::DropSlot(a.num(2)? as u8), "swap" => UiAction::SwapSlots(a.num(2)? as u8, a.num(3)? as u8), o => return Err(format!("unknown ui action '{o}'")) }; g.ui_action(u, input); if a.s(1) == "play" { g.poll_start(true, input) } }
            "play" => {
                g.opts.start = match a.s(1) { "" | "transport" => Start::Transport, "ground" => Start::Ground, "air" => Start::Air, "poi" => Start::Poi(c[2..].join(" ")), o => return Err(format!("unknown start '{o}'")) };
                g.start_match(input); g.poll_start(true, input); if g.m.is_none() { return Err(g.error.clone().unwrap_or("match did not start".into())) }
            }
            "screen" => if a.s(1) == "auto" { g.pinned = false } else {
                const ALL: [Screen; 9] = [Screen::Menu, Screen::Settings, Screen::Loading, Screen::Playing, Screen::Paused, Screen::Map, Screen::Inventory, Screen::Defeat, Screen::Victory];
                g.pinned = true; let k = ALL.into_iter().find(|x| format!("{x:?}").eq_ignore_ascii_case(a.s(1))).ok_or("unknown screen")?; g.go(k, input) }
            "outfit" => { g.cfg.outfit = a.num(1)? as u8 % pal_character::OUTFITS_READY as u8; if let Some(m) = &mut g.m { m.sim.actors[0].outfit = g.cfg.outfit } }
            "lineup" => { let y = g.m.as_ref().ok_or("needs a running match")?.yaw; crate::cheats::run(g, &a)?; self.orbit = Some((y, -0.06, 8.6, Vec3::Y)) }
            _ => crate::cheats::run(g, &a)?,
        }
        Ok(())
    }
}
/// Positional arguments of one command.
pub struct Args<'a>(pub &'a [String]);
impl<'a> Args<'a> {
    pub fn s(&self, i: usize) -> &'a str { self.0.get(i).map(|s| s.as_str()).unwrap_or("") }
    pub fn num(&self, i: usize) -> Result<f32, String> { self.s(i).parse::<f32>().ok().filter(|v| v.is_finite()).ok_or(format!("argument {i} '{}' is not a number", self.s(i))) }
    pub fn opt(&self, i: usize, d: f32) -> Result<f32, String> { if self.s(i).is_empty() { Ok(d) } else { self.num(i) } }
    pub fn act(&self, i: usize) -> Result<Act, String> { Act::parse(self.s(i)).ok_or(format!("unknown action '{}'", self.s(i))) }
    pub fn on(&self, i: usize) -> bool { self.s(i) != "off" }
}
enum Val { N(f32), S(String) }
/// Everything a script can check.
fn value(g: &Game, name: &str, mark: Vec3) -> Option<Val> {
    use Val::*; if name == "screen" { return Some(S(format!("{:?}", g.screen))) } if name == "matches" { return Some(N(g.matches_played as f32)) } if name == "memory" { return Some(N(crate::threads::rss_mb())) }
    let m = g.m.as_ref()?; let a = m.me(); let flag = |b: bool| N(b as u32 as f32); let ph = |p: Phase| format!("{p:?}");
    Some(match name {
        "phase" => S(ph(m.sim.phase)), "mode" => S(format!("{:?}", a.mv.mode)), "held" => S(a.held().map_or("Nothing".into(), |k| format!("{k:?}"))), "action" => S(format!("{:?}", a.action.kind)), "piece" => S(a.build_piece.map_or("None".into(), |p| format!("{p:?}"))),
        "alive" => N(m.sim.alive() as f32), "living" => flag(a.alive), "won" => flag(m.won_for.is_some()), "kills" => N(a.kills as f32), "health" => N(a.health), "shield" => N(a.shield), "time" => N(m.sim.time), "pieces" => N(m.sim.build.pieces.len() as f32), "slot" => N(a.selected as f32),
        "wood" => N(a.res[0] as f32), "brick" => N(a.res[1] as f32), "metal" => N(a.res[2] as f32), "shots" => N(a.shots as f32), "hits" => N(a.hits as f32), "mag" => N(a.held_stack().map_or(0.0, |s| s.mag as f32)), "damage" => N(a.damage_dealt), "speed" => N(vec2(a.mv.vel.x, a.mv.vel.z).length()), "height" => N(a.mv.pos.y - m.sim.phys.ground(a.mv.pos.x, a.mv.pos.z)),
        "moved" => N(a.mv.pos.distance(mark)), "grounded" => flag(a.mv.grounded), "crouch" => flag(a.mv.crouch), "ads" => N(a.ads), "editing" => flag(a.edit.is_some()), "items" => N(a.slots.iter().flatten().count() as f32), "dropped" => N(m.dropped_ticks as f32), "storm" => N(m.sim.storm.phase as f32), "spectating" => flag(m.view_of != ME), "opened" => N(m.sim.chests.iter().filter(|c| c.opened).count() as f32), "pickups" => N(m.sim.pickups.len() as f32), "destroyed" => N(m.sim.objects.iter().filter(|o| !o.alive).count() as f32), "seed" => N(m.cfg.seed as f32),
        _ => return None })
}
fn split(c: &str) -> Option<(&str, &str, &str)> { for op in ["<=", ">=", "!=", "=", "<", ">"] { if let Some(i) = c.find(op) { return Some((&c[..i], op, &c[i + op.len()..])) } } None }
fn test(g: &Game, c: &str, mark: Vec3) -> Result<bool, String> {
    let (k, op, want) = split(c).unwrap_or((c, ">", "0")); let Some(v) = value(g, k, mark) else { return if g.m.is_none() { Ok(false) } else { Err(format!("unknown variable '{k}'")) } };
    match v {
        Val::S(s) => { let e = s.eq_ignore_ascii_case(want); match op { "=" => Ok(e), "!=" => Ok(!e), _ => Err(format!("'{k}' is text; use = or !=")) } }
        Val::N(n) => { let w: f32 = want.parse().map_err(|_| format!("'{want}' is not a number"))?; Ok(match op { "<=" => n <= w, ">=" => n >= w, "<" => n < w, ">" => n > w, "!=" => (n - w).abs() > 1e-3, _ => (n - w).abs() <= 1e-3 }) }
    }
}
fn describe(g: &Game, c: &str, mark: Vec3) -> String { match value(g, split(c).map_or(c, |s| s.0), mark) { Some(Val::N(n)) => format!("{n:.2}"), Some(Val::S(s)) => s, None => "no match".into() } }
#[cfg(test)]
mod t { use super::*;
    #[test] fn parsing() { let r = Runner::new("wait 1; press Jump # hi\n\n# note\nshot a"); assert_eq!(r.cmds.len(), 3); assert_eq!(r.cmds[2].0, 4); assert!(r.needs_renderer()); assert_eq!(split("alive<=10"), Some(("alive", "<=", "10"))); assert_eq!(split("mode=Glide"), Some(("mode", "=", "Glide"))) }
    #[test] fn groups() { let n = |s: &str| select(s).unwrap().len(); assert_eq!((n("world"), n("drop"), n("combat"), n("builds"), n("rooms"), n("build"), n("menu,menus")), (12, 4, 4, 6, 4, 1, 8)); assert!(select("nope").is_err()) }
    #[test] fn scenarios_are_well_formed() { let mut names = std::collections::HashSet::new(); for (n, d, s) in SCENARIOS { assert!(names.insert(n) && !d.is_empty()); let r = Runner::new(s); assert_eq!(r.cmds.last().unwrap().1, ["shot", "out"], "{n}"); for (_, c) in &r.cmds { if matches!(c[0].as_str(), "press" | "hold" | "down") { assert!(Act::parse(&c[1]).is_some(), "{n}: {}", c[1]) } } } } }
