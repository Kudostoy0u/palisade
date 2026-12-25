//! Places you know with your eyes closed. Every named place has one bed, and what stands in it is heard from where it stands: the island is searched once for
//! the things in `THINGS` (by mesh name, so a place that is rebuilt keeps its sound), beaches come from the shore line itself.
//!
//! Rules: nothing here is ever a threat or resembles one; all of it steps back for steps and shots (`Bus::Ambience`); indoors the outside is dull and the room speaks.
use super::*;

/// One place, or one kind of land, with a sound of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place { Town, Rig, AirBase, LakeTown, Sawmill, Shipyard, Harbour, Heights, Dam }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] enum Room { Duct, Timber, Hall }
const N: usize = 9;
/// bed, its level, what its rooms sound like
const PLACES: [(Place, Sfx, f32, Room); N] = [
    (Place::Town, Sfx::BedTown, 1.0, Room::Duct), (Place::Rig, Sfx::BedRig, 1.0, Room::Hall), (Place::AirBase, Sfx::BedField, 1.0, Room::Hall), (Place::LakeTown, Sfx::BedLake, 1.0, Room::Timber),
    (Place::Sawmill, Sfx::BedLarch, 1.0, Room::Timber), (Place::Shipyard, Sfx::BedYard, 1.0, Room::Timber), (Place::Harbour, Sfx::BedPort, 1.0, Room::Duct), (Place::Heights, Sfx::BedHigh, 1.0, Room::Timber), (Place::Dam, Sfx::BedDam, 1.0, Room::Duct)];
/// name on the map, its place, and how far the sound reaches beyond the radius of the place
const NAMED: [(&str, Place, f32); 10] = [("Carillon", Place::Town, 1.35), ("Soundings", Place::Rig, 1.9), ("Windsock Field", Place::AirBase, 1.0), ("Quillhaven", Place::LakeTown, 1.15), ("Kerfwood", Place::Sawmill, 1.1), ("The Slipway", Place::Shipyard, 1.0), ("Port Ballast", Place::Harbour, 1.0), ("Zenith Station", Place::Heights, 1.2), ("High Camp", Place::Heights, 4.0), ("Sluicegate", Place::Dam, 1.1)];
/// ground above this height belongs to the heights, whatever it is called
const HIGH: (f32, f32) = (58.0, 82.0);

/// how a thing speaks: all the time, or now and then (seconds between two, over all things of its kind)
#[derive(Clone, Copy)] enum Way { Runs, Says(f32, f32) }
struct Thing { mesh: &'static str, id: Sfx, way: Way, gain: f32, /// where on the object, metres above its origin
    up: f32, /// things closer together than this are one
    apart: f32, /// stands in a room: outside it is only just heard
    inside: bool, /// only within this place (many meshes are used all over the island)
    only: Option<Place> }
const fn runs(mesh: &'static str, id: Sfx, gain: f32, up: f32, apart: f32) -> Thing { Thing { mesh, id, way: Way::Runs, gain, up, apart, inside: false, only: None } }
const fn says(mesh: &'static str, id: Sfx, gain: f32, up: f32, apart: f32, a: f32, b: f32) -> Thing { Thing { mesh, id, way: Way::Says(a, b), gain, up, apart, inside: false, only: None } }
const fn inside(t: Thing) -> Thing { Thing { inside: true, ..t } }
const fn only(t: Thing, p: Place) -> Thing { Thing { only: Some(p), ..t } }
const THINGS: &[Thing] = &[
    // Carillon
    says("city/tram", Sfx::TramBell, 1.0, 2.5, 5.0, 24.0, 55.0), says("city/clock", Sfx::Pigeon, 1.0, 3.0, 5.0, 7.0, 16.0), says("city/hall_window", Sfx::Pigeon, 1.0, 6.0, 12.0, 7.0, 16.0), says("city/pavilion", Sfx::Pigeon, 1.0, 0.0, 20.0, 7.0, 16.0),
    says("city/terrace", Sfx::PigeonOff, 1.0, 4.0, 20.0, 35.0, 80.0), runs("city/fire_stair", Sfx::LoopVent, 0.8, 4.0, 34.0), runs("city/flags", Sfx::LoopFlag, 0.5, 5.0, 26.0),
    // the salvage rig
    says("rig/deck_main", Sfx::Steel, 1.0, -3.0, 5.0, 9.0, 21.0), says("rig/crane_jib", Sfx::Chains, 1.0, 9.0, 5.0, 6.0, 15.0), runs("rig/leg", Sfx::LoopLegs, 1.0, 1.0, 5.0), runs("rig/pump", Sfx::LoopPump, 0.7, 1.0, 5.0),
    // the air station and the fair
    runs("plain/windsock", Sfx::LoopSock, 1.0, 6.0, 5.0), runs("plain/mast", Sfx::LoopHalyard, 1.0, 5.0, 5.0), runs("plain/radar", Sfx::LoopRadar, 0.9, 6.0, 5.0), says("plain/windflower_rotor", Sfx::Wheel, 1.0, 0.0, 5.0, 8.0, 19.0), runs("plain/pennants", Sfx::LoopFlag, 0.8, 4.0, 18.0),
    // Quillhaven: the clocks came along when the village moved
    inside(runs("quill/mantel_clock", Sfx::LoopClock, 1.0, 0.2, 3.0)), says("quill/boat_shed", Sfx::Loon, 1.0, 0.5, 5.0, 28.0, 70.0), says("quill/rope_line", Sfx::Rope, 1.0, 1.5, 5.0, 7.0, 18.0), says("quill/promise_tower", Sfx::Rope, 1.0, 5.0, 5.0, 7.0, 18.0),
    // Kerfwood
    runs("kerf/saw_line", Sfx::LoopSaw, 1.0, 1.2, 5.0), runs("kerf/dust_riser", Sfx::LoopDust, 1.0, 4.0, 5.0), says("kerf/larch_a", Sfx::Trunk, 1.0, 6.0, 45.0, 10.0, 26.0), says("kerf/larch_c", Sfx::Pecker, 1.0, 9.0, 60.0, 22.0, 60.0),
    // The Slipway
    says("kerf/hull_end", Sfx::Hull, 1.0, 2.0, 5.0, 8.0, 20.0), says("kerf/rib", Sfx::Hull, 1.0, 2.0, 9.0, 8.0, 20.0), only(says("clutter/crane", Sfx::Chains, 0.9, 9.0, 5.0, 9.0, 22.0), Place::Shipyard),
    // Port Ballast
    only(says("clutter/crane", Sfx::Steel, 0.8, 9.0, 5.0, 14.0, 34.0), Place::Harbour), only(says("clutter/shipping_container", Sfx::BoxBoom, 1.0, 1.3, 38.0, 16.0, 42.0), Place::Harbour),
    // the heights
    runs("high/cable_tower", Sfx::LoopCable, 1.0, 9.0, 5.0), runs("high/cable_dock", Sfx::LoopCable, 0.8, 4.0, 5.0), runs("high/flag_line", Sfx::LoopFlag, 1.0, 3.0, 5.0), says("high/ice_wall", Sfx::Ice, 1.0, 0.0, 25.0, 9.0, 24.0), says("high/roof_ropes", Sfx::Rope, 0.9, 2.0, 12.0, 9.0, 22.0),
    // the dam and what it drowned
    runs("world/dam_pier", Sfx::LoopSpill, 0.9, -14.0, 55.0), says("north/truss", Sfx::Drowned, 1.0, -4.0, 200.0, 30.0, 75.0),
    // the freighter aground in the east: louder in her than beside her
    says("east/wreck_fore", Sfx::ShipGroan, 1.0, 4.0, 5.0, 9.0, 22.0), says("east/wreck_aft", Sfx::ShipGroan, 1.0, 4.0, 5.0, 9.0, 22.0), says("east/wreck_plate", Sfx::LoosePlate, 1.0, 9.0, 5.0, 8.0, 19.0),
    inside(says("east/wreck_aft", Sfx::HoldDrip, 1.0, 1.0, 5.0, 2.0, 6.0)), inside(says("east/wreck_fore", Sfx::HoldDrip, 1.0, 1.0, 5.0, 2.0, 6.0)), inside(says("east/wreck_mess", Sfx::ShipGroan, 0.8, 1.5, 5.0, 11.0, 26.0)),
    // portable radios in the camps: the same stations as in the cars, on the same bar. Shot, they are silent (`mute`)
    runs("clutter/camp_radio", Sfx::RadioShoals, 0.8, 0.2, 5.0), runs("clutter/night_radio", Sfx::RadioNight, 0.8, 0.2, 5.0),
    // the great dish; the pump hall, whose five pumps never agree; the Low Road
    runs("east/dish_base", Sfx::LoopDish, 1.0, 6.0, 5.0), says("water/hall_bay", Sfx::PumpStroke, 1.0, 1.0, 5.0, 1.3, 2.7), runs("water/weir_post", Sfx::LoopRill, 1.0, 0.0, 14.0),
    // the Long Flue draws towards its open end; the beekeeper's hill
    runs("north/flue_crown", Sfx::LoopFlue, 1.0, 1.5, 5.0), runs("north/flue_open", Sfx::LoopFlue, 0.45, 1.5, 12.0), runs("farm/hive_cottage", Sfx::LoopBees, 1.0, 0.8, 9.0), says("farm/hive_tower", Sfx::TinyBell, 1.0, 2.0, 5.0, 16.0, 38.0),
    // all over the island
    runs("lantern/work_boat", Sfx::LoopMoored, 0.9, 0.3, 24.0), says("lantern/house_lantern", Sfx::Lamp, 1.0, 0.0, 28.0, 6.0, 17.0), runs("farm/great_mill", Sfx::LoopMill, 1.0, 9.0, 5.0), says("farm/hens", Sfx::Hen, 1.0, 0.3, 5.0, 4.0, 11.0), says("farm/ducks", Sfx::Duck, 1.0, 0.2, 5.0, 9.0, 24.0),
    runs("clutter/windpump", Sfx::LoopWindpump, 1.0, 6.0, 5.0), runs("clutter/radio_mast", Sfx::LoopLines, 0.35, 8.0, 5.0), says("clutter/swing_set", Sfx::Chains, 0.4, 2.0, 5.0, 12.0, 30.0), inside(runs("clutter/fridge", Sfx::LoopFridge, 1.0, 0.8, 4.0)),
];
/// Things that have no mesh: the buoys off the port. Only kept where there is deep water.
const AT_SEA: [(f32, f32, f32); 2] = [(676.0, 0.5, 822.0), (560.0, 0.5, 830.0)];

#[derive(Clone, Copy)] struct Spot { object: u32, pos: Vec3, /// row of `THINGS`, or beyond it: waves and buoys
    what: usize, gain: f32, size: f32 }
const WAVE: usize = THINGS.len(); const BUOY: usize = WAVE + 1; const KINDS: usize = BUOY + 1;
/// loops on real spots at a time, and their mixer slots
const RUN: usize = 6; const L_RUN: u8 = 244; const L_BED: u8 = 16; const L_ROOMS: u8 = 32;
pub(crate) struct Map { spots: Vec<Spot>, named: Vec<(Vec2, f32, Place)>, on: [Option<usize>; RUN], next: Vec<f64>, waves: Vec<(usize, f64)>, bed: [f32; N], room: [f32; 3], look: f64, near: Vec<(f32, usize)>, /// destroyed objects and silenced radios, by their row in `spots`
    mute: std::collections::HashSet<usize>, /// the lobby shows this place far away behind the player
    view: Option<Place> }
impl Default for Map { fn default() -> Self { Map { spots: vec![], named: vec![], on: [None; RUN], next: vec![0.0; KINDS], waves: vec![], bed: [0.0; N], room: [0.0; 3], look: 0.0, near: vec![], mute: Default::default(), view: None } } }
impl Map { /// how much of the common wind the sound of the place replaces
    pub(crate) fn here(&self) -> f32 { self.bed.iter().fold(0.0, |a: f32, b| a.max(*b)) }
    /// how little grows there: no crickets on a steel deck, no leaves in the snow
    pub(crate) fn bare(&self) -> f32 { const BARE: [f32; N] = [0.75, 1.0, 0.1, 0.4, 0.5, 0.6, 0.95, 1.0, 0.7]; self.bed.iter().zip(BARE).fold(0.0, |a: f32, (b, k)| a.max(b * k)) }
    pub(crate) fn quiet(&mut self) { self.on = [None; RUN]; self.waves.clear(); self.bed = [0.0; N]; self.room = [0.0; 3]; self.look = 0.0; self.mute.clear() }
    /// A radio whose dial is hit at `p` plays no more until the match begins anew.
    // Survey emits spots in object order, followed by waves and buoys. A
    // landmark can have multiple emitters and share an origin with its neighbours.
    pub(crate) fn destroyed(&mut self, object: u32) {
        if object == u32::MAX { return }
        let start = self.spots.partition_point(|s| s.object < object);
        for i in start..self.spots.len() {
            if self.spots[i].object != object { break }
            self.mute.insert(i);
            self.look = 0.0;
        }
    }
    pub(crate) fn mute(&mut self, p: Vec3) { for (i, s) in self.spots.iter().enumerate() { if s.what < WAVE && THINGS[s.what].id.radio() && s.pos.distance_squared(p) < 0.7 * 0.7 && !self.mute.contains(&i) { self.mute.insert(i); self.look = 0.0 } } } }

fn def_of(s: &Spot) -> &'static sfx::Def { match s.what { WAVE => Sfx::BreakerSea.def(), BUOY => Sfx::Buoy.def(), k => THINGS[k].id.def() } }

impl Audio {
    /// Finds everything on the island that makes a sound by itself. Once per world, before the first match; a new call replaces the old one.
    pub fn survey(&mut self, w: &WorldData, reg: &MeshRegistry) {
        let mut m = Map::default(); let hf = &w.terrain.hf;
        for p in &w.pois { for (name, place, k) in NAMED { if p.name == name && p.pos.is_finite() { m.named.push((p.pos, p.radius * k, place)) } } }
        let row: Vec<Vec<usize>> = reg.meshes.iter().map(|a| THINGS.iter().enumerate().filter(|(_, t)| t.mesh == a.name).map(|x| x.0).collect()).collect();
        for (object, o) in w.objects.iter().enumerate() { let Some(rows) = row.get(o.mesh.0 as usize) else { continue }; for &k in rows { let t = &THINGS[k]; if !o.pos.is_finite() { continue }
            // rig parts share one origin: the mesh says where the part really is
            let a = &reg.meshes[o.mesh.0 as usize]; let mid = (a.min + a.max) * 0.5; let at = o.pos + o.rot * vec3(mid.x, 0.0, mid.z) * o.scale; let pos = if t.mesh.starts_with("rig/leg") { at.with_y(t.up) } else if t.mesh.starts_with("rig/") { at.with_y(o.pos.y + a.max.y.min(30.0) * 0.6 + t.up * 0.2) } else { at + Vec3::Y * t.up };
            if t.only.is_some_and(|p| place_weight(&m.named, vec2(pos.x, pos.z), p) < 0.5) { continue } if m.spots.iter().any(|s| s.what == k && s.pos.distance_squared(pos) < t.apart * t.apart) { continue } m.spots.push(Spot { object: object as u32, pos, what: k, gain: t.gain, size: 0.0 }) } }
        for (x, y, z) in AT_SEA { if hf.height(x, z) < -1.0 { m.spots.push(Spot { object: u32::MAX, pos: vec3(x, y, z), what: BUOY, gain: 1.0, size: 0.0 }) } }
        // the shore line: flat sand or stones, and open water in front of it. The more open, the higher the waves
        let step = 24.0; let n = (WORLD_HALF * 2.0 / step) as i32;
        for j in 0..n { for i in 0..n { let p = vec2(i as f32 + 0.5, j as f32 + 0.5) * step - WORLD_HALF; let h = hf.height(p.x, p.y); if !(-3.0..3.0).contains(&h) { continue }
            let g = vec2(hf.height(p.x + 6.0, p.y) - hf.height(p.x - 6.0, p.y), hf.height(p.x, p.y + 6.0) - hf.height(p.x, p.y - 6.0)) / 12.0; let steep = g.length(); if !(0.015..0.32).contains(&steep) { continue }
            let out = -g / steep; let q = p + out * (h / steep).clamp(-20.0, 20.0); if hf.height(q.x, q.y).abs() > 1.2 { continue }
            let open = [30.0f32, 60.0, 110.0, 180.0, 280.0, 400.0].iter().filter(|d| { let s = q + out * **d; s.x.abs() > WORLD_HALF || s.y.abs() > WORLD_HALF || hf.height(s.x, s.y) < -0.6 }).count() as f32 / 6.0; if open < 0.5 { continue }
            let pos = vec3(q.x, 0.2, q.y); if m.spots.iter().any(|s| s.what == WAVE && s.pos.distance_squared(pos) < 34.0 * 34.0) { continue } m.spots.push(Spot { object: u32::MAX, pos, what: WAVE, gain: 1.0, size: ((open - 0.5) * 2.0).clamp(0.0, 1.0) }) } }
        self.map = m;
    }
    /// Every sounding spot of the island: what it plays (a row of the sound table) and where. For tests and debug views.
    pub fn sounding(&self) -> Vec<(Sfx, Vec3)> { self.map.spots.iter().map(|s| (match s.what { WAVE => if s.size > 0.5 { Sfx::BreakerSea } else { Sfx::BreakerBay }, BUOY => Sfx::Buoy, k => THINGS[k].id }, s.pos)).collect() }
    /// The lobby stands in front of this place: its bed is heard softly from far away. `None` = no backdrop with a sound.
    pub fn backdrop(&mut self, p: Option<Place>) { self.map.view = p }
    pub(crate) fn places(&mut self, dt: f32, a: &Ambient, mood: MusicMood) {
        let mut m = std::mem::take(&mut self.map); let c = self.clock; let me = self.l.pos; let ind = self.indoors; let menu = mood == MusicMood::Menu; let flat = vec2(me.x, me.z);
        let low = 1.0 - smooth(35.0, 130.0, a.altitude); let calm = if a.in_storm { 0.25 } else { 1.0 }; if matches!(a.mode, MoveMode::Transport) { m.mute.clear() } let all = if menu || matches!(a.mode, MoveMode::Transport) { 0.0 } else { low * calm };
        // ---- beds: the places round the player, and the height of the ground
        let mut want = [0.0f32; N]; for (k, w) in want.iter_mut().enumerate() { let p = PLACES[k].0; *w = place_weight(&m.named, flat, p); if p == Place::Heights { *w = w.max(smooth(HIGH.0, HIGH.1, me.y - a.altitude)) } *w *= all; if menu { *w = if m.view == Some(p) { 0.45 } else { 0.0 } } }
        let (mut room, mut best) = ([0.0f32; 3], 0.0f32); for (k, w) in want.iter().enumerate() { if *w > best { best = *w; room = [0.0; 3]; room[PLACES[k].3 as usize] = w * ind; } }
        for k in 0..N { let (_, id, g, _) = PLACES[k]; let was = m.bed[k]; m.bed[k] += (want[k] - was) * (dt * 1.2).min(1.0); if want[k] == 0.0 && m.bed[k] < 0.004 { m.bed[k] = 0.0 } if was > 0.0 || m.bed[k] > 0.0 { self.bed(L_BED + k as u8, id, g * m.bed[k] * (1.0 - 0.72 * ind), 1.0, 20_000.0 * (1.0 - 0.94 * ind)) } }
        for k in 0..3 { let was = m.room[k]; m.room[k] += (room[k] - was) * (dt * 2.5).min(1.0); if room[k] == 0.0 && m.room[k] < 0.004 { m.room[k] = 0.0 } if was > 0.0 || m.room[k] > 0.0 { self.bed(L_ROOMS + k as u8, [Sfx::RoomDuct, Sfx::RoomTimber, Sfx::RoomHall][k], m.room[k], 1.0, 20_000.0) } }
        // ---- which spots are near: five times a second is enough
        if c >= m.look { m.look = c + 0.2; m.near.clear(); if all > 0.02 { for (i, s) in m.spots.iter().enumerate() { if m.mute.contains(&i) { continue } let far = def_of(s).far; let d = s.pos.distance_squared(me); if d < far * far { m.near.push((d.sqrt() / far, i)) } } m.near.sort_by(|a, b| a.0.total_cmp(&b.0)) }
            let run = |i: &usize| m.spots[*i].what < WAVE && matches!(THINGS[m.spots[*i].what].way, Way::Runs); let mut keep: [Option<usize>; RUN] = [None; RUN]; let mut n = 0; let mut same: Vec<(usize, u8)> = Vec::new();
            // two of a kind at most, so that a street of fans does not push out the flag
            for (_, i) in m.near.iter().filter(|x| run(&x.1)) { if n == RUN { break } let w = m.spots[*i].what; let had = match same.iter_mut().find(|s| s.0 == w) { Some(s) => { s.1 += 1; s.1 } None => { same.push((w, 1)); 1 } }; if had > 2 { continue } keep[n] = Some(*i); n += 1 }
            for k in 0..RUN { if let Some(i) = m.on[k] { if !keep.contains(&Some(i)) { m.on[k] = None; self.send(Cmd::Stop { tag: LOOP_TAG | (L_RUN as u32 + k as u32), secs: 0.8 }) } } }
            for i in keep.into_iter().flatten() { if !m.on.contains(&Some(i)) { if let Some(s) = m.on.iter_mut().find(|s| s.is_none()) { *s = Some(i) } } } }
        let vol = self.ambience * all * (1.0 - self.hush);
        for k in 0..RUN { let Some(i) = m.on[k] else { continue }; let s = m.spots[i]; let t = &THINGS[s.what]; let (g, occ) = through(t.inside, ind); self.send(Cmd::Loop(LoopSet { slot: L_RUN + k as u8, id: t.id as u16, gain: s.gain * g * vol * if t.id.radio() { self.radio_level() } else { 1.0 }, rate: 1.0, lp: 20_000.0, pos: Some(s.pos), occ, wide: false, threat: 0.0 })) }
        // ---- now and then
        let talk = vol * (1.0 - self.fight); if talk > 0.05 { for i in 0..m.near.len().min(64) { let (u, i) = m.near[i]; let s = m.spots[i]; if s.what == WAVE { self.wave(&mut m, i, u, talk); continue } let (id, a, b, g, ins) = if s.what == BUOY { (Sfx::Buoy, 9.0, 17.0, 1.0, false) } else { let t = &THINGS[s.what]; let Way::Says(a, b) = t.way else { continue }; (t.id, a, b, t.gain, t.inside) };
            // kinds share a clock per sound, so three pigeon places are not three times as many pigeons
            let key = m.spots[i].what; let key = (0..key).find(|k| *k < WAVE && key < WAVE && THINGS[*k].id == THINGS[key].id && THINGS[*k].only == THINGS[key].only).unwrap_or(key);
            if m.next[key] <= 0.0 { m.next[key] = c + self.rng.range(0.15, 0.8) as f64 * a as f64; continue } if c < m.next[key] { continue }
            // not always the nearest one
            if self.rng.chance(0.35) { m.next[key] = c + 0.4; continue } m.next[key] = c + self.rng.range(a, b) as f64; let (k, occ) = through(ins, ind); self.play(id, Play { pos: Some(s.pos), gain: g * k * talk, occ, ..Play::default() }) } }
        self.map = m;
    }
    /// Waves come in sets, each stretch of shore in its own time; high ones take longer.
    fn wave(&mut self, m: &mut Map, i: usize, u: f32, vol: f32) {
        let c = self.clock; let s = m.spots[i]; if u > 0.9 { return } let k = match m.waves.iter().position(|w| w.0 == i) { Some(k) => k, None => { m.waves.retain(|w| c - w.1 < 1.0); if m.waves.len() >= 5 { return } m.waves.push((i, c + self.rng.range(0.2, 6.0) as f64)); return } };
        if c < m.waves[k].1 { return } m.waves[k].1 = c + (self.rng.range(5.0, 8.0) + 3.5 * s.size) as f64; let along = vec3(self.rng.range(-9.0, 9.0), 0.0, self.rng.range(-9.0, 9.0)); let set = self.rng.range(0.55, 1.0); self.play(if s.size > 0.5 { Sfx::BreakerSea } else { Sfx::BreakerBay }, Play { pos: Some(s.pos + along), gain: set * vol * (0.7 + 0.3 * s.size), occ: 0.45 * self.indoors, ..Play::default() })
    }
}
/// level and dullness between the player and a thing, one of them possibly in a room
fn through(inside: bool, ind: f32) -> (f32, f32) { if inside { (0.2 + 0.8 * ind, 0.6 * (1.0 - ind)) } else { (1.0 - 0.35 * ind, 0.5 * ind) } }
fn place_weight(named: &[(Vec2, f32, Place)], p: Vec2, which: Place) -> f32 { named.iter().filter(|n| n.2 == which).map(|n| 1.0 - smooth(n.1 * 0.85, n.1 * 1.25 + 12.0, p.distance(n.0))).fold(0.0, f32::max) }

#[test]
fn destroyed_landmark_silences_only_its_emitters() {
    let mut map = Map::default();
    for object in [1, 3, 3, 4, u32::MAX] {
        map.spots.push(Spot { object, pos: Vec3::ZERO, what: 0, gain: 1., size: 0. });
    }
    map.destroyed(3);
    map.destroyed(u32::MAX);
    assert_eq!(map.mute, [1, 2].into_iter().collect());
    map.quiet();
    assert!(map.mute.is_empty());
}
