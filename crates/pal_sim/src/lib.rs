//! Authoritative 60 Hz match simulation. Every actor, human or AI, is driven only by an InputFrame.
//!
//! **Start with** [`Sim`] (the match; [`Sim::step`] is one tick), [`Actor`] (one body, human or bot), [`GunStats`] (what a gun does).
//!
//! **Not here:** decisions of bots (pal_ai), walking (pal_move), structures (pal_build), fuel, fishing, doors and vehicles (pal_sandbox, pal_living,
//! pal_vehicle), and anything one sees or hears. No clock, no order of a `HashMap`: same seed and same inputs, same match.
//!
//! Tick order: match flow -> movement of everyone -> actions of everyone (rotating start index, so no actor id has priority) -> projectiles
//! -> pickups/chests/supplies -> building -> storm. A click therefore acts on the tick it arrives, from the position of that same tick.
//! `events` is append-only: the caller must drain it. Edges are also derived from held buttons, so `fire`/`use_held` alone are enough.
use pal_build::BuildWorld;
use pal_core::{mode::{MatchMode, TeamPlan}, phys::*, vehicle::{SeatPose, SeatRole, VEHICLE_PROP}, *};
use pal_move::{MoveMods, MoveState};
mod building;
mod combat;
mod houses;
mod ladders;
mod emote_shapes;
mod crowd;
mod emotes; pub use emotes::Gesture;
mod fallen; pub use fallen::Fallen;
mod supply_marks; pub use supply_marks::{MARK_AFTER_OPEN, MOST_MARKS};
mod glint; pub use glint::{GLINT_ANGLE, GLINT_RANGE};
mod inventory; pub use inventory::roll_gun;
mod lobby;
mod matchflow;
mod outfits;
mod start_place;
mod teams;
mod down; pub use down::{downs_in, Down, Help, BLEED_SECS, CRAWL, DOWNS, DOWNS_ON, DOWN_SAFE, KNEEL, LAST_STRENGTH, REVIVE_HEALTH, REVIVE_REACH, REVIVE_SECS, RISE_FROM};
mod nobuild; pub use nobuild::{NoBuildRules, BUFFER, BUFFER_FILL, BUFFER_WAIT, WALL_FACTOR};
mod strike_step; pub use strike_step::StrikeStep;
pub mod net;
pub mod weapons;
pub use combat::{aim_angles, aim_angles_in, hit_shapes, HitShapes, PICK_REACH, SWING, SWING_HIT, THROW, THROW_RELEASE};
pub use matchflow::{STORM_PHASES, LOBBY_SECS};
pub use weapons::*;
pub const DT: f32 = 1.0 / 60.0;
/// Carry cap for every ammo type and every building material.
pub const BULK_CAP: u32 = 500;
/// Loose rounds one bag holds, by kind (light, medium, heavy, shells, rockets): about six magazines. Without it the last circles drowned in ammunition.
pub const AMMO_CAP: [u32; 5] = [320, 240, 40, 60, 8];
pub const CHEST_HOLD: f32 = 0.9;
pub const SUPPLY_HOLD: f32 = 1.2;
/// Bonded locker: two bolts and a seal.
pub const BONDED_HOLD: f32 = 1.6;
/// Collider owners: chest i = Owner::Prop(i), supply i = Owner::Prop(SUPPLY_PROP + i).
pub const SUPPLY_PROP: u32 = 1 << 20;

#[derive(Clone, Copy, Debug)]
pub struct Stack { pub item: ItemKind, pub rarity: Rarity, pub count: u32, /// rounds in magazine
    pub mag: u32 }
impl Stack {
    /// One full-magazine gun, or `count` of anything else.
    pub fn new(item: ItemKind, rarity: Rarity, count: u32) -> Stack { Stack { item, rarity, count, mag: gun(item, rarity).map_or(item.def().charges, |g| g.mag) } }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Action { pub kind: ActionKind, pub t: f32, pub dur: f32, pub seq: u32 }
#[derive(Clone, Debug)]
pub struct EditSession { pub piece: u32, pub mask: u16, pub drag: Option<bool>, pub hover: Option<u8> }
#[derive(Clone, Debug)]
pub struct Actor {
    pub id: ActorId, pub name: String, pub bot: bool, pub outfit: u8, /** what he wears besides the outfit */ pub wear: Wear, pub alive: bool, pub place: u32,
    pub mv: MoveState, pub mods: MoveMods, pub input: InputFrame,
    /// in front of the shield in a match without building, else 0; see `Sim::buffer`
    pub buffer: f32, /// last damage that the buffer could have taken: not the Squall, not a fall
    pub(crate) buffer_hit: f32, /// where he will lie, from the moment he is out
    pub fallen: Option<Fallen>, pub health: f32, pub shield: f32, /// slots[selected - 1] is the held item
    pub slots: [Option<Stack>; 5], /// 0 pickaxe, 1..=5
    pub selected: u8, /// light, medium, heavy, shells, rockets
    pub ammo: [u32; 5], pub res: [u32; 3],
    pub action: Action, pub bloom: f32, pub ads: f32, /// view kick pitch/yaw radians (applied to camera and aim)
    pub recoil: Vec2, pub fire_cd: f32,
    pub build_piece: Option<PieceKind>, pub build_rot: u8, pub build_mat: Resource, pub placement: Option<pal_build::Placement>, pub edit: Option<EditSession>,
    /// current interaction target (prompt) and 0..1 hold progress
    pub interact: Option<Interact>, /// share of the hold that is done, 0..1 (NOT seconds): show it as it is
    pub interact_t: f32,
    /// the offer behind `Interact::Other` as of this tick (title, verb, rarity, enabled, place), None for everything else
    pub offer: Option<UseOffer>,
    pub kills: u32, pub damage_dealt: f32, /// trigger pulls / trigger pulls that hit someone
    pub shots: u32, pub hits: u32, pub last_hit_by: Option<ActorId>, pub last_damage_time: f32, pub in_storm: bool, /// object id and world position of the current crit marker
    pub weak_point: Option<(u32, Vec3)>,
    // ---- additions ----
    /// current cone half-angle in radians (crosshair), refreshed every tick
    pub spread: f32,
    /// impact speed on the tick of landing, else 0
    pub land_impact: f32,
    pub yaw_rate: f32,
    /// 0 standing .. 1 crouched, eased like the visible pose; hit shapes follow it
    pub crouch_t: f32,
    pub last_hit_time: f32,
    pub(crate) prev: InputFrame, pub(crate) slot_cd: [f32; 6], pub(crate) fire_buf: f32, pub(crate) fire_lock: bool, pub(crate) reload_want: bool, pub(crate) rest_t: f32,
    /// seconds since the button went down in build mode, the slot that came up by itself after the last piece, and the view (yaw, pitch) that piece was built with
    pub(crate) press_t: f32, pub(crate) next_slot: Option<(pal_build::SlotKey, Vec2)>,
    pub(crate) place_cd: f32, pub(crate) swing_done: bool, pub(crate) thrown: bool, pub(crate) last_slot: u8, pub(crate) edit_look: Vec2, pub(crate) weak_age: f32,
    /// item of the heal that sent ConsumeStart and has not ended yet
    pub(crate) healing: Option<ItemKind>,
    /// an offered use completed and the key is still down / the Open action belongs to an offered use
    pub(crate) use_lock: bool, pub(crate) use_open: bool,
    /// for effects that feature crates give: they multiply the running speed and the damage of the Squall. 1 = no effect; set them before `step`
    pub ext_speed: f32, pub ext_storm: f32,
    /// own cover stopped the shot on the last tick, see `Sim::shot_path`
    pub(crate) shot_stopped: bool,
    /// how fast the barrels of a minigun turn, 0..1; it fires at 1
    pub spin: f32, /// eliminated: rarity of the gun that did it, for the kill feed; None: fall, storm, bare hands
    pub out_by: Option<Rarity>, pub(crate) spinning: bool, pub(crate) spin_item: Option<ItemKind>, /// rounds of the running burst still to come
    pub(crate) burst: u32, /// thrown by a shockwave: the next landing does not hurt, unless water comes first
    pub(crate) soft_landing: bool,
    /// hands are swimming: the held item is put away (see `Sim::afloat`)
    pub(crate) stowed: bool,
    /// Where the running pickaxe swing lands (position, normal): found anew each tick until the hit, then kept until the swing ends. None = it hits air or a player: at people the swing is the plain one, without step and aim
    pub strike: Option<(Vec3, Vec3)>,
    /// ticks since the last shot; the gun stays at the shoulder for a while, and so does the head behind it
    pub since_shot: u32,
    /// the last change of state (on foot, swimming, diving, gliding, an action cut short): the body eases into the new one, and so do its shapes
    pub change: pal_core::carried::Change,
    /// how far the body has stepped into a pickaxe blow: world axes, level, 0.45 m at most, exactly zero outside a blow. The body is drawn at `mv.pos + step` and
    /// `hit_shapes` stand there; movement, the camera and the reach of the blow do not know about it
    pub step: Vec3, pub stepping: StrikeStep,
    /// Hanging from a cargo line: which way he travels along it (unit vector) and how fast in m/s. pal_sandbox writes it on every tick of a ride and clears it on
    /// letting go; death clears it too. The body is drawn hanging and `hit_shapes` follow
    pub line: Option<(Vec3, f32)>,
    /// Seat in a vehicle. pal_vehicle writes it before every `step` together with `mv` (mode Vehicle, `mv.pos` = `SeatPose::pos`) and clears it on leaving.
    /// Own shots pass through that vehicle, a driver never fires, `can_fire` off holds fire, and hit shapes follow the pose.
    pub seat: Option<SeatPose>,
    /// on the ground but not out, see `down.rs`; `alive` stays true and `health` is 0 meanwhile
    pub down: Option<Down>, /// how often he went down in this match
    pub downs: u32, /// the mate he is helping up
    pub helps: Option<Help>,
    /// The gesture he performs, and how he comes out of the last one (emotes.rs). Default = none.
    pub gesture: Gesture,
}
impl Actor {
    /// Somebody new: full health, a pickaxe, empty pockets.
    pub(crate) fn fresh(id: ActorId, name: String, bot: bool, outfit: u8, buffer: f32) -> Actor {
        Actor { id, name, bot, outfit, wear: Wear::default(), alive: true, place: 0, mv: MoveState::default(), mods: MoveMods::default(), input: InputFrame::default(),
            buffer, buffer_hit: -100.0, fallen: None, health: 100.0, shield: 0.0, slots: [None; 5], selected: 0, ammo: [0; 5], res: [0; 3], action: Action::default(), bloom: 0.0, ads: 0.0, recoil: Vec2::ZERO, fire_cd: 0.0,
            out_by: None, build_piece: None, build_rot: 0, build_mat: Resource::Wood, placement: None, edit: None, interact: None, interact_t: 0.0, offer: None, kills: 0, damage_dealt: 0.0, shots: 0, hits: 0, last_hit_by: None,
            last_damage_time: -100.0, in_storm: false, weak_point: None, spread: 0.0, land_impact: 0.0, yaw_rate: 0.0, crouch_t: 0.0, last_hit_time: -100.0, prev: InputFrame::default(), slot_cd: [0.0; 6], fire_buf: 0.0,
            fire_lock: false, reload_want: false, rest_t: 10.0, press_t: 0.0, next_slot: None, place_cd: 0.0, swing_done: true, thrown: true, last_slot: 1, edit_look: Vec2::ZERO, weak_age: 0.0, healing: None, use_lock: false, use_open: false, ext_speed: 1.0, ext_storm: 1.0, shot_stopped: false, spin: 0.0, spinning: false, spin_item: None, burst: 0, soft_landing: false, stowed: false, strike: None, since_shot: 10_000, change: Default::default(), step: Vec3::ZERO, stepping: StrikeStep::default(), line: None, seat: None, down: None, downs: 0, helps: None, gesture: Gesture::default() }
    }
    pub fn seated(&self) -> bool { self.mv.mode == MoveMode::Vehicle }
    pub(crate) fn drives(&self) -> bool { self.seated() && self.seat.is_none_or(|s| s.role == SeatRole::Driver) }
    pub(crate) fn may_fire(&self) -> bool { !self.seated() || self.seat.is_some_and(|s| s.role != SeatRole::Driver && s.can_fire) }
    /// What this actor's own shots pass through.
    pub(crate) fn own_vehicle(&self) -> Option<Owner> { if self.seated() { self.seat.map(|s| Owner::Prop(VEHICLE_PROP + s.vehicle)) } else { None } }
    /// While seated: hips, the body's up and forward, and the point between the soles, in the world.
    pub(crate) fn seat_frame(&self) -> Option<[Vec3; 4]> {
        if !self.seated() { return None } let s = self.seat.unwrap_or(SeatPose { rot: Quat::from_rotation_y(self.mv.yaw), hip: vec3(0.0, 0.5, 0.0), feet: [vec3(0.0, 0.0, -0.5); 2], ..Default::default() });
        let p = self.mv.pos; Some([p + s.rot * s.hip, s.rot * Vec3::Y, s.rot * Vec3::NEG_Z, p + s.rot * ((s.feet[0] + s.feet[1]) * 0.5)])
    }
    /// Crouched on foot: the steadier aim is not for passengers, whose `mv.crouch` only sets the height of the view.
    pub(crate) fn steady(&self) -> bool { self.mv.crouch && self.mv.slide <= 0.0 && !self.seated() }
    /// Ground speed as far as aiming is concerned: a passenger feels only a share of the vehicle's.
    pub(crate) fn sway_speed(&self) -> f32 { vec2(self.mv.vel.x, self.mv.vel.z).length() * if self.seated() { 0.15 } else { 1.0 } }
    /// Item in hand ignoring build mode; None for an empty slot.
    pub fn held(&self) -> Option<ItemKind> { if self.selected == 0 { Some(ItemKind::Pickaxe) } else { self.held_stack().map(|s| s.item) } }
    pub fn held_stack(&self) -> Option<&Stack> { self.slots.get((self.selected as usize).wrapping_sub(1))?.as_ref() }
    pub fn gun(&self) -> Option<GunStats> { self.held_stack().and_then(|s| gun(s.item, s.rarity)) }
    /// View angles including recoil: what camera and bullets use.
    pub fn view(&self) -> (f32, f32) { (self.mv.yaw + self.recoil.y, (self.mv.pitch + self.recoil.x).clamp(-1.55, 1.55)) }
    pub fn center(&self) -> Vec3 { if self.down.is_some() { return self.mv.pos + Vec3::Y * 0.35 } if let Some([hip, up, ..]) = self.seat_frame() { return hip + up * 0.22 } self.mv.pos + Vec3::Y * math::lerp(1.0, 0.68, self.crouch_t) }
    pub fn reloading(&self) -> bool { matches!(self.action.kind, ActionKind::Reload | ActionKind::ReloadShell) }
    /// The hold is over or was let go. An offered hold can be long, so its Open action stops with it; a locker's short one plays out.
    pub(crate) fn stop_use(&mut self) { self.interact_t = 0.0; if std::mem::take(&mut self.use_open) && self.action.kind == ActionKind::Open { self.action.kind = ActionKind::None; self.action.t = 0.0; } }
    pub(crate) fn begin(&mut self, kind: ActionKind, dur: f32) { self.action = Action { kind, t: 0.0, dur, seq: self.action.seq.wrapping_add(1) } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Interact { Pickup(u32), Chest(u32), Supply(u32), /// something a feature crate offered; its texts are in `Actor::offer`
    Other(UseTarget) }
#[derive(Clone, Copy, Debug)]
pub struct Pickup { pub id: u32, pub stack: Stack, pub pos: Vec3, pub vel: Vec3, pub resting: bool }
/// id == index in Sim::chests.
/// Something struck a vehicle or sandbox prop. One entry per shot and prop: the pellets of a shotgun are added up.
#[derive(Clone, Copy, Debug)]
pub struct PropHit { /// the id in `Owner::Prop`
    pub prop: u32, /// None when nobody did it (`harm_solid` without a culprit)
    pub by: Option<ActorId>, /// what a body would have lost there
    pub dmg: f32, /// what a build piece would have lost
    pub structure: f32, /// on the surface; for explosions their centre, with `nrm` up
    pub pos: Vec3, pub nrm: Vec3 }
#[derive(Clone, Copy, Debug)]
pub struct Chest { pub id: u32, pub pos: Vec3, pub yaw: f32, pub ammo: bool, pub opened: bool, /// under customs seal: better odds, takes longer to open
    pub bonded: bool }
/// id == index in Sim::supplies. hp is the parachute: at 0 the crate drops fast.
#[derive(Clone, Copy, Debug)]
pub struct Supply { pub id: u32, pub pos: Vec3, pub ground_y: f32, pub landed: bool, pub opened: bool, pub hp: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Projectile { pub id: u32, pub item: ItemKind, pub rarity: Rarity, pub owner: ActorId, pub pos: Vec3, pub vel: Vec3, pub fuse: f32, pub age: f32, /// visual muzzle position at launch
    pub from: Vec3 }
/// `active` from the moment everyone has left the Courier. `timer` = seconds until the wall starts (waiting) or stops (shrinking).
#[derive(Clone, Copy, Debug)]
pub struct Storm { pub phase: u32, /// true while the wall is moving
    pub shrinking: bool, pub timer: f32, pub center: Vec2, pub radius: f32, pub next_center: Vec2, pub next_radius: f32, pub dps: f32, pub active: bool,
    pub from_center: Vec2, pub from_radius: f32, /// middle of the circle after `next_center`, drawn `FORESEEN` seconds before the wall stops; everybody else learns it when it does
    pub coming: Option<Vec2> }
#[derive(Clone, Copy, Debug)]
pub struct Transport { pub from: Vec3, pub to: Vec3, pub t: f32, pub dur: f32, pub active: bool }
impl Transport {
    pub fn pos(&self) -> Vec3 { self.from.lerp(self.to, self.t / self.dur.max(1e-3)) }
    pub fn yaw(&self) -> f32 { math::dir_to_yaw_pitch(self.to - self.from).0 }
    /// Jumping is possible once the doors are open over the island.
    pub fn can_jump(&self) -> bool { self.active && self.t > 2.0 }
}
/// Runtime state of a WorldData object.
#[derive(Clone, Debug)]
pub struct ObjState { pub hp: f32, pub alive: bool, pub colliders: Vec<ColliderId>, pub shake: f32 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase { Lobby, Transport, Playing, Over }
#[derive(Clone, Debug)]
pub struct SimConfig { pub seed: u64, pub bots: u32, /// skip transport: spawn everyone on the ground near a POI (tests)
    pub ground_start: bool }
pub struct Sim { /// meshes with a slippery floor
    slick: Vec<MeshId>,
    ladders: Vec<pal_move::Ladder>,
    pub time: f32, pub tick: u64, pub phase: Phase, pub actors: Vec<Actor>, pub phys: PhysWorld, pub build: BuildWorld, pub objects: Vec<ObjState>,
    pub pickups: Vec<Pickup>, pub chests: Vec<Chest>, pub supplies: Vec<Supply>, pub projectiles: Vec<Projectile>, pub storm: Storm, pub transport: Transport,
    pub(crate) thanked_driver: Vec<ActorId>,
    /// drained by the app each frame
    pub events: Vec<GameEvent>, /// whom the players who are out are watching: what these see is not cleared away before anything else. Set by whoever runs the match
    pub watched: Vec<ActorId>, pub winner: Option<ActorId>, pub world: std::sync::Arc<WorldData>, pub rng: math::Rng,
    /// seconds left in the lobby
    pub lobby_t: f32,
    /// what feature crates let actors use this tick (see pal_core::interact): fill it before `step`, which empties it
    pub offers: Vec<(ActorId, UseOffer)>,
    /// uses completed in the last step, in the order they were completed
    pub used: Vec<UseDone>,
    /// everything that struck a vehicle or sandbox prop (`Owner::Prop` from `VEHICLE_PROP` up) since the last step began
    pub prop_hits: Vec<PropHit>,
    /// with a gun in hand a player stands farther to the left in the picture, so that the gun shows (`MoveState::wide`)
    pub gun_aside: bool,
    /// the one switch of the new pickaxe blow: the body steps into it (`Actor::step`, and the hit shapes with it) and the reach against things is 2.1 m instead of 2.2.
    /// The drawing reads the same switch. Off until it follows: all or nothing
    pub blow_steps: bool,
    /// teams: whoever loses his health while a mate stands goes down instead of out. Set from `DOWNS` for the mode of the match; only tests and scripts set it by hand
    pub downs: bool,
    /// somebody runs the fishing rules, so lockers may hold a rod. Off until pal_sandbox sets it: without the rules a rod is a dead item
    pub fishing: bool,
    pub(crate) teams: teams::Teams,
    /// charges of the drum launcher in the air that have touched something
    bounced: Vec<u32>,
    /// objects broken while waiting for the Courier and whole again since `GameEvent::TransportStart`: whoever draws shows them again
    pub restored: Vec<u32>,
    wait: lobby::Wait,
    houses: houses::Houses,
    /// where the Courier hangs while everybody waits for it, and its heading
    hover: Option<(Vec3, f32)>,
    pub(crate) no_build: nobuild::NoBuild,
    /// what hangs on each kit wall (object, middle), sorted by wall
    hung: Vec<(u32, Vec<(u32, Vec3)>)>,
    /// where falling items are going to lie
    aims: Vec<inventory::Aim>,
    /// online play (see net.rs); at its default nothing changes
    pub net: net::Net,
    crate_marks: supply_marks::SupplyMarks,
    pub(crate) half: Vec<Vec3>, pub(crate) next_id: u32, pub(crate) shaking: Vec<u32>, pub(crate) chest_cols: Vec<Vec<ColliderId>>, pub(crate) falling: Vec<(u32, f32)>, pub(crate) supply_cols: Vec<Vec<ColliderId>>,
    pub(crate) chest_shapes: [Vec<Shape>; 3], pub(crate) storm_acc: f32, pub(crate) mev: Vec<pal_move::MoveEvent>,
}

const NAMES: [&str; 60] = ["Marlo", "Tansy", "Brightwater", "Okoro", "Pell", "Juniper", "Halyard", "Sable", "Quill", "Rook", "Ferro", "Linnet", "Dunmore", "Isolde", "Cask", "Wren", "Tamsin", "Bosun", "Kestrel", "Ilya",
    "Maren", "Sprocket", "Ode", "Larkin", "Vesper", "Cobble", "Anwen", "Drift", "Mica", "Ruddock", "Saffron", "Teal", "Yarrow", "Orrin", "Pike", "Bramble", "Nadia", "Gannet", "Solenne", "Tully",
    "Hatch", "Coraline", "Fathom", "Emeka", "Rivet", "Sorrel", "Beacon", "Ines", "Skerry", "Alder", "Noor", "Plumb", "Zephyr", "Marrow", "Dovetail", "Kit", "Osprey", "Hollis", "Lantern", "Ravi"];

impl Sim {
    /// Player is actor 0; bots follow.
    pub fn new(world: std::sync::Arc<WorldData>, reg: &MeshRegistry, cfg: &SimConfig) -> Sim {
        Sim::with_mode(world, reg, cfg, &TeamPlan::solo(cfg.bots as usize + 1), MatchMode::default())
    }
    /// A match in teams. `cfg.bots` + 1 is the number of actors; `plan` should name exactly those, and whoever it leaves out plays alone.
    pub fn with_mode(world: std::sync::Arc<WorldData>, reg: &MeshRegistry, cfg: &SimConfig, plan: &TeamPlan, mode: MatchMode) -> Sim {
        let mut rng = math::Rng::new(cfg.seed ^ 0x5041_4C49);
        // pal_build fills its shape and edit tables on first use: do that now, not on the tick of somebody's first wall
        for k in [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid] { for &m in pal_build::legal_masks(k) { pal_build::piece_shapes(k, m); } }
        let t = &world.terrain.hf;
        let mut phys = PhysWorld::new(HeightField { n: t.n, spacing: t.spacing, origin: t.origin, h: t.h.clone() });
        let mut ladders = vec![];
        let (mut objects, mut half) = (Vec::with_capacity(world.objects.len()), Vec::with_capacity(world.objects.len()));
        for (i, o) in world.objects.iter().enumerate() {
            let m = reg.meshes.get(o.mesh.0 as usize);
            if let Some(asset) = m { ladders::register(&mut ladders, i, o, &asset.name) }
            let colliders = match m { Some(m) if o.solid && !m.shapes.is_empty() => phys.add_all(&m.shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)), _ => vec![] };
            half.push(m.map_or(Vec3::splat(0.5), |m| (m.max - m.min) * 0.5 * o.scale));
            objects.push(ObjState { hp: o.harvest.map_or(f32::MAX, |h| h.hp.max(1.0)), alive: true, colliders, shake: 0.0 });
        }
        let shapes = |name: &str, size: Vec3| reg.get(name).map(|m| reg.asset(m).shapes.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| vec![Shape::boxy(Vec3::Y * size.y * 0.5, size)]);
        let chest_shapes = [shapes("gear/chest_closed", vec3(1.1, 0.75, 0.65)), shapes("gear/ammo_box", vec3(0.7, 0.4, 0.45)), shapes("gear/supply_crate", vec3(1.6, 1.4, 1.6))];
        let hung = hangings(&world, reg);
        let houses = houses::Houses::new(&world, reg);
        let mut actors: Vec<Actor> = Vec::with_capacity(cfg.bots as usize + 1);
        let shift = rng.below(NAMES.len());
        for i in 0..=cfg.bots {
            let n = NAMES[(shift + i as usize) % NAMES.len()];
            let name = if i == 0 { "Player".into() } else if i as usize > NAMES.len() { format!("{n} {}", 1 + i as usize / NAMES.len()) } else { n.to_string() };
            actors.push(Actor::fresh(i, name, i > 0, if i == 0 { 0 } else { rng.below(8) as u8 }, if mode.build { 0.0 } else { BUFFER }));
        }
        let big = STORM_START_RADIUS;
        let storm = Storm { phase: 0, shrinking: false, timer: STORM_PHASES[0].wait, center: Vec2::ZERO, radius: big, next_center: Vec2::ZERO, next_radius: STORM_PHASES[0].radius, dps: STORM_PHASES[0].dps, active: false, from_center: Vec2::ZERO, from_radius: big, coming: None };
        let teams = teams::Teams::new(plan, mode, actors.len());
        let no_build = nobuild::NoBuild::new(mode, reg);
        let slick = reg.meshes.iter().enumerate().filter(|m| pal_move::slippery(&m.1.name)).map(|m| MeshId(m.0 as u32)).collect();
        let mut s = Sim { slick, ladders, teams, bounced: vec![], no_build, blow_steps: false, downs: down::downs_in(plan.size, mode.build), time: 0.0, tick: 0, phase: Phase::Lobby, actors, phys, build: BuildWorld::new(reg), objects, pickups: Vec::with_capacity(1024), chests: vec![], supplies: vec![], projectiles: Vec::with_capacity(64), storm,
            transport: Transport { from: Vec3::ZERO, to: Vec3::X, t: 0.0, dur: 1.0, active: false }, events: Vec::with_capacity(512), thanked_driver: vec![], watched: vec![], winner: None, world, rng, lobby_t: LOBBY_SECS, half, next_id: 1, shaking: vec![],
            chest_cols: vec![], falling: vec![], supply_cols: vec![], chest_shapes, storm_acc: 0.0, mev: Vec::with_capacity(16), offers: Vec::with_capacity(256), used: Vec::with_capacity(64), prop_hits: Vec::with_capacity(64), gun_aside: false, hung, houses, aims: vec![], fishing: false, restored: vec![], wait: lobby::Wait::new(reg), hover: None, net: net::Net::default(), crate_marks: Default::default() };
        s.strengthen_walls();
        s.spawn_loot(cfg.seed);
        s.plan_match(cfg.ground_start);
        s
    }
    /// Let an actor use something this tick. Same as pushing to `offers`.
    pub fn offer(&mut self, actor: ActorId, o: UseOffer) { self.offers.push((actor, o)) }
    /// `inputs[i]` drives actors[i]. dt is always DT.
    pub fn step(&mut self, inputs: &[InputFrame]) {
        self.used.clear(); self.prop_hits.clear(); self.net.spans.clear();
        self.begin_wait();
        self.tick += 1;
        self.time = self.tick as f32 * DT;
        self.match_flow();
        self.begin_gestures(inputs);
        for i in 0..self.actors.len() { if self.actors[i].alive { let e = self.events.len(); self.move_actor(i, inputs.get(i)); self.span(i, e); } else { self.fall_body(i) } }
        self.keep_apart();
        let n = self.actors.len();
        for a in &mut self.actors { combat::follow_change(a, DT) } // after everybody has moved, before anybody shoots
        self.offer_help();
        for k in 0..n { let i = (self.tick as usize + k) % n; if self.actors[i].alive { let e = self.events.len(); self.act(i); self.span(i, e); } }
        for i in 0..n { self.step_in(i); combat::follow_change(&mut self.actors[i], 0.0) }
        self.step_projectiles();
        self.step_houses();
        self.step_pickups();
        self.step_props();
        self.step_supply_marks();
        if !self.build.pieces.is_empty() { let gone = self.build.tick(DT, &mut self.phys); self.on_pieces_destroyed(gone);
            // what bots left behind goes without a word: no event, so no sound and no splinters
            if !self.ghost() { let alive = self.actors.iter().filter(|a| a.alive).map(|a| (a.mv.eye(), !a.bot || self.watched.contains(&a.id))); for d in self.build.clear_up(alive, &mut self.phys) { self.wake(d.center, d.half) } } }
        let objs = &mut self.objects;
        self.shaking.retain(|&o| { let s = &mut objs[o as usize].shake; *s = (*s - DT / 0.18).max(0.0); *s > 0.0 });
        self.step_storm();
        self.step_downs();
        self.turn_barrels();
        // one place for every way to interrupt a heal: another action, a swap, a drop, elimination, the end of the match
        for i in 0..n { if self.actors[i].action.kind != ActionKind::Consume { self.heal_stopped(i) } }
        self.refill_buffers();
        self.follow_shot_path();
        self.end_gestures();
        self.offers.clear(); self.record_poses();
    }
    pub fn alive(&self) -> usize { self.actors.iter().filter(|a| a.alive).count() }
    pub fn anim_input(&self, id: ActorId) -> AnimInput {
        let Some(a) = self.actors.get(id as usize) else { return AnimInput::default() };
        let (yaw, pitch) = a.view();
        let (f, r) = (math::yaw_dir(yaw), math::yaw_right(yaw));
        let n = if a.mv.ground_nrm.y > 0.1 { a.mv.ground_nrm } else { Vec3::Y };
        let mut input = AnimInput { mode: a.mv.mode, vel_local: vec3(a.mv.vel.dot(r), a.mv.vel.y, a.mv.vel.dot(f)), yaw, aim_pitch: pitch, yaw_rate: a.yaw_rate, grounded: a.mv.grounded, crouch: a.mv.crouch, sprint: a.mv.sprinting,
            ads: a.ads, time_in_air: a.mv.air_time, land_impact: a.land_impact, down: self.down_pose(a), hold: if a.build_piece.is_some() || a.edit.is_some() { Hold::BuildPlan } else { a.held().map_or(Hold::Empty, hold_of) },
            action: a.action.kind, action_t: math::saturate(a.action.t / a.action.dur.max(1e-3)), action_seq: a.action.seq, slope: if a.mv.grounded { (-n.dot(f)).atan2(n.y) } else { 0.0 }, slide: a.mv.slide, drop: self.drop_below(a), ..Default::default() };
        a.gesture.show(a, &mut input);
        input
    }
    /// `AnimInput::drop`: only looked up while somebody falls faster than an ordinary jump does.
    fn drop_below(&self, a: &Actor) -> f32 {
        const FAST: f32 = 9.0; const FAR: f32 = 100.0; const KNEE: f32 = 0.5;
        if a.mv.mode != MoveMode::Ground || a.mv.grounded || a.mv.vel.y > -FAST { return 0.0 }
        let feet = a.mv.pos; let solid = self.phys.raycast(feet + Vec3::Y * KNEE, -Vec3::Y, FAR + KNEE, |_| false).map_or(FAR, |h| h.t - KNEE);
        let water = self.water_level(feet.x, feet.z).map_or(FAR, |y| feet.y - y); solid.min(water).clamp(0.0, FAR)
    }
    /// Water surface above this point, if any (ocean included).
    pub fn water_level(&self, x: f32, z: f32) -> Option<f32> {
        let g = self.phys.ground(x, z);
        self.world.water.iter().filter(|w| (x - w.center.x).abs() < w.half.x && (z - w.center.y).abs() < w.half.y).map(|w| w.level).chain(std::iter::once(0.0)).filter(|l| *l > g).reduce(f32::max)
    }
    pub fn surface_at(&self, o: Owner, p: Vec3) -> Surface {
        match o {
            Owner::Object(i) => self.world.objects.get(i as usize).map_or(Surface::Rock, |o| o.surface),
            Owner::Piece(id) => self.build.pieces.get(&id).map_or(Surface::Wood, |p| res_surface(p.res)),
            Owner::Prop(_) => Surface::Metal,
            Owner::Terrain => {
                if self.water_level(p.x, p.z).is_some_and(|l| p.y < l - 0.05) { return Surface::Water }
                let t = &self.world.terrain; let q = ((vec2(p.x, p.z) - t.hf.origin) / t.hf.spacing).round().clamp(Vec2::ZERO, Vec2::splat(t.hf.n as f32 - 1.0));
                let i = q.y as usize * t.hf.n + q.x as usize;
                let (Some(a), Some(b)) = (t.splat_a.get(i), t.splat_b.get(i)) else { return Surface::Grass };
                use Surface::*;
                [(a[0], Grass), (a[1], Grass), (a[2], Dirt), (a[3], Sand), (b[0], Rock), (b[1], Snow), (b[2], Concrete), (b[3], Dirt)].into_iter().max_by_key(|x| x.0).map_or(Grass, |x| x.1)
            }
        }
    }

    /// A knocked-out player falls to whatever is below, and again when that goes away. One at rest is looked at a few times a second.
    fn fall_body(&mut self, i: usize) {
        let a = &self.actors[i]; if a.mv.mode != MoveMode::Dead || a.mv.grounded && a.mv.vel.length_squared() < 0.01 && (self.tick + i as u64) % 8 != 0 { return }
        let p = a.mv.pos; let level = self.world.water.iter().filter(|w| (p.x - w.center.x).abs() < w.half.x && (p.z - w.center.y).abs() < w.half.y).map(|w| w.level).fold(0.0, f32::max);
        let mut ev = std::mem::take(&mut self.mev); let a = &mut self.actors[i]; a.mv.water_level = level;
        let inp = InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }; pal_move::step(&mut a.mv, &inp, &self.phys, &MoveMods::default(), DT, &mut ev); ev.clear(); self.mev = ev;
    }
    fn move_actor(&mut self, i: usize, inp: Option<&InputFrame>) {
        let a = &mut self.actors[i];
        let mut inp = inp.copied().unwrap_or(InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() });
        if !inp.yaw.is_finite() { inp.yaw = a.mv.yaw } if !inp.pitch.is_finite() { inp.pitch = a.mv.pitch }
        inp.mv = if inp.mv.is_finite() { inp.mv.clamp_length_max(1.0) } else { Vec2::ZERO };
        inp.pitch = inp.pitch.clamp(-1.55, 1.55);
        if a.down.is_some() { down::only_crawling(&mut inp) }
        if a.low() { inp.mv = self.help_steers(i, &inp) }
        let a = &mut self.actors[i];
        if a.low() { inp.jump = false; inp.jump_pressed = false; inp.sprint = false; inp.crouch_pressed = false; if !a.mv.swimming { a.mv.crouch = true; a.mv.auto_crouch = false } }
        if !self.teams.mode().build { nobuild::without_building(&mut inp) }
        if let Some(walk) = a.gesture.walk() { inp.mv = walk; inp.sprint = false }
        a.prev = a.input;
        inp.fire_pressed |= inp.fire && !a.prev.fire; inp.use_pressed |= inp.use_held && !a.prev.use_held; inp.jump_pressed |= inp.jump && !a.prev.jump;
        a.input = inp;
        a.land_impact = 0.0;
        a.yaw_rate = math::wrap_angle(inp.yaw - a.mv.yaw) / DT;
        a.mv.yaw = inp.yaw; a.mv.pitch = inp.pitch;
        if a.mv.mode == MoveMode::Transport { self.ride(i); return }
        if a.seated() { // place, speed and attitude come from pal_vehicle
            let aim = a.input.ads && a.may_fire() && a.gun().is_some() && !matches!(a.action.kind, ActionKind::Swap | ActionKind::Reload);
            a.ads += (aim as u32 as f32 - a.ads).clamp(-DT / 0.12, DT / 0.12); a.mods.ads = a.ads; a.crouch_t = (a.crouch_t - DT / 0.12).max(0.0);
            a.mv.sprinting = false; a.mv.swimming = false; return // `mv.crouch` stays as pal_vehicle set it: it is the height of the view
        }
        a.seat = None;
        // stance and speed modifiers
        let can_ads = a.mv.mode == MoveMode::Ground && !a.mv.swimming && a.build_piece.is_none() && a.edit.is_none() && a.gun().is_some() && !matches!(a.action.kind, ActionKind::Swap | ActionKind::Reload);
        let want = if can_ads && inp.ads { 1.0 } else { 0.0 };
        a.ads += (want - a.ads).clamp(-DT / 0.12, DT / 0.12);
        let p = a.mv.pos;
        let level = self.world.water.iter().filter(|w| (p.x - w.center.x).abs() < w.half.x && (p.z - w.center.y).abs() < w.half.y).map(|w| w.level).fold(0.0, f32::max);
        let a = &mut self.actors[i];
        let consuming = a.action.kind == ActionKind::Consume;
        a.mv.water_level = level;
        a.mv.armed = self.gun_aside && !a.bot && a.build_piece.is_none() && a.edit.is_none() && a.gun().is_some();
        a.mods.ads = a.ads;
        a.mods.ladder = if a.down.is_some() { None } else { self.ladders.iter().find(|l| l.near(p) && self.objects[l.object].alive).copied() };
        a.mods.slick = matches!(a.mv.on, Some(Owner::Object(k)) if self.world.objects.get(k as usize).is_some_and(|o| self.slick.contains(&o.mesh)));
        a.mods.speed_mul = if consuming { 0.6 } else { 1.0 } * if a.spin_item.is_some() { 0.72 } else { 1.0 } * if a.down.is_some() { CRAWL / pal_move::CROUCH } else { 1.0 } * ext_mul(a.ext_speed);
        a.mods.can_sprint = want == 0.0 && a.spin_item.is_none() && !consuming && a.rest_t > 0.25;
        let was = a.mv.mode;
        let mut ev = std::mem::take(&mut self.mev);
        ev.clear();
        pal_move::step(&mut a.mv, &inp, &self.phys, &a.mods, DT, &mut ev);
        a.crouch_t += (a.mv.crouch as u32 as f32 - a.crouch_t).clamp(-DT / 0.12, DT / 0.12);
        let pos = self.actors[i].mv.pos;
        for e in &ev {
            use pal_move::MoveEvent::*;
            let actor = i as u32;
            match *e {
                Jumped => self.events.push(GameEvent::Jump { actor, pos }),
                Footstep { loud } => { let on = self.actors[i].mv.on.unwrap_or(Owner::Terrain); let surface = self.surface_at(on, pos); self.events.push(GameEvent::Footstep { actor, pos, surface, loud }) }
                GliderOpened => self.events.push(GameEvent::GliderOpen { actor, pos }),
                GliderClosed => self.events.push(GameEvent::GliderClose { actor, pos }),
                SlideStart { .. } | SlideEnd => {} // sound and dust follow `mv.slide`
                Landed { speed, fall_height } => {
                    let on = self.actors[i].mv.on.unwrap_or(Owner::Terrain); let surface = self.surface_at(on, pos);
                    self.actors[i].land_impact = speed;
                    self.events.push(GameEvent::Land { actor, pos, speed, surface });
                    let dmg = if std::mem::take(&mut self.actors[i].soft_landing) { 0.0 } else { pal_move::fall_damage(fall_height) };
                    if was == MoveMode::Ground && dmg > 0.0 { self.hurt(i, None, dmg, false, pos, None, true); }
                }
            }
        }
        ev.clear();
        self.mev = ev;
        if self.actors[i].mv.swimming { self.actors[i].soft_landing = false } // the water caught this one: the next fall on land counts
        for e in self.actors[i].mv.water_events(i as u32).into_iter().flatten() { self.events.push(GameEvent::Water(e)) }
    }
}
/// An outside multiplier, made safe: nonsense means no effect.
pub(crate) fn ext_mul(k: f32) -> f32 { if k.is_finite() { k.clamp(0.0, 3.0) } else { 1.0 } }
/// Panels that carry things: pictures, curtains, lamps, window dressings.
const WALLS: [&str; 30] = ["wall", "wall_window", "wall_window2", "wall_door", "wall_wide", "wall_half", "wall_bay", "inner_wall", "inner_door",
    "shutter_front", "upper_a", "upper_b", "upper_c", "side_wall", "wall_step", "party_l", "party_r", "gable_l", "gable_r",
    "side_shut", "side_band", "side_pipe", "side_barrel", "side_scar_l", "side_scar_r", "side_plain", "shell_window", "shell_door", "shell_wide", "door_glazed"];
/// Solid parts that are fixed to one wall panel and set at its origin. What people stand on or walk through (balcony, porch, stairs) is not among them.
const FIXED: [&str; 6] = ["hood", "cooler", "sign_blank", "well_eave", "skirt_roof", "awning"];
/// For every kit wall the objects that hang on it: their middle lies in the wall's own mesh box, grown by 0.12 m and by 0.35 m on the outside (-Z), and
/// they are not solid or they are window dressing (`win_`). Solid parts of `FIXED` belong to the panel at their origin. Plants and ground of the wild stay. Walls and their lists in object order.
fn hangings(world: &WorldData, reg: &MeshRegistry) -> Vec<(u32, Vec<(u32, Vec3)>)> {
    #[derive(Clone, Copy, PartialEq)] enum Kind { Wall, Hangs, Fixed, Loose, Never }
    let kinds: Vec<Kind> = reg.meshes.iter().map(|m| { let part = m.name.strip_prefix("kit/").and_then(|n| n.split('/').nth(1)).map(|p| p.split('.').next().unwrap_or(p));
        match part { Some(p) if WALLS.contains(&p) => Kind::Wall, Some(p) if p.starts_with("win_") => Kind::Hangs, Some(p) if FIXED.contains(&p) || p.starts_with("awning") => Kind::Fixed, _ if m.name.starts_with("nature/") || m.name.starts_with("world/") => Kind::Never, _ => Kind::Loose } }).collect();
    let kind = |o: &WorldObject| kinds.get(o.mesh.0 as usize).copied().unwrap_or(Kind::Never); let cell = |v: f32| (v / 4.0).floor() as i32;
    let mut grid: std::collections::HashMap<(i32, i32), Vec<(u32, Vec3)>> = Default::default(); // only looked up, never walked through
    for (i, o) in world.objects.iter().enumerate() { let k = kind(o); if k == Kind::Hangs || k == Kind::Fixed || k == Kind::Loose && !o.solid { let m = reg.asset(o.mesh); let c = if k == Kind::Fixed { o.pos + Vec3::Y * 0.2 } else { o.pos + o.rot * ((m.min + m.max) * 0.5 * o.scale) }; grid.entry((cell(c.x), cell(c.z))).or_default().push((i as u32, c)); } }
    let mut out = vec![];
    for (i, o) in world.objects.iter().enumerate().filter(|(_, o)| kind(o) == Kind::Wall && o.harvest.is_some()) {
        let m = reg.asset(o.mesh); let s = o.scale.max(0.01); let (lo, hi) = (m.min - vec3(0.12, 0.12, 0.35) / s, m.max + Vec3::splat(0.12) / s); let inv = o.rot.inverse();
        let r = lo.abs().max(hi.abs()).length() * s; let mut v = vec![];
        for z in cell(o.pos.z - r)..=cell(o.pos.z + r) { for x in cell(o.pos.x - r)..=cell(o.pos.x + r) { for h in grid.get(&(x, z)).into_iter().flatten() { let p = inv * (h.1 - o.pos) / s; if p.cmpge(lo).all() && p.cmple(hi).all() { v.push(*h) } } } }
        if !v.is_empty() { v.sort_by_key(|h| h.0); out.push((i as u32, v)); }
    }
    let tower = |o: &WorldObject| reg.asset(o.mesh).name.as_str();
    // The mill is one mesh, but its furnished gallery is authored separately
    // in r_farm::great_mill. Include the rug and sacks as well as solid furniture.
    // Keep the ground-floor sacks, yard and carts when the building is removed.
    if let Some((id, mill)) = world.objects.iter().enumerate().find(|(_, o)| tower(o) == "farm/great_mill") {
        let mut gallery = Vec::new();
        for (j, part) in world.objects.iter().enumerate() {
            let d = part.pos - mill.pos;
            if (5.0..8.0).contains(&d.y) && d.x * d.x + d.z * d.z < 7.5 * 7.5 {
                let m = reg.asset(part.mesh);
                gallery.push((j as u32, part.pos + part.rot * ((m.min + m.max) * (0.5 * part.scale))));
            }
        }
        if !gallery.is_empty() { out.push((id as u32, gallery)) }
    }
    // A container stack is one column on the quay. Include all upper tiers,
    // since removing an attachment does not recursively visit its children.
    let cargo = |name: &str| matches!(name, "south/box_vinegar" | "south/box_glass" | "south/box_salt" | "south/box_open");
    let supports: Vec<_> = world.objects.iter().enumerate().filter(|(_, o)| cargo(tower(o)) ||
        matches!(tower(o), "south/wagon" | "south/quay_stones" | "rig/crew" | "rig/crew_kit"
            | "rig/pump" | "rig/pump_kit" | "north/stay_lit" | "north/stay_lit_rooms")).collect();
    for &(id, base) in &supports {
        let mut children = Vec::new();
        for &(j, part) in &supports {
            let d = part.pos - base.pos;
            let r2 = d.x * d.x + d.z * d.z;
            let carried = match (tower(base), tower(part)) {
                ("south/wagon", n) if cargo(n) || n == "south/quay_stones" => d.y > 1. && r2 < 4.,
                ("rig/crew", "rig/crew_kit") | ("rig/pump", "rig/pump_kit")
                | ("north/stay_lit", "north/stay_lit_rooms") => r2 < 0.25,
                (a, b) => cargo(a) && cargo(b) && d.y > 2. && r2 < 0.25,
            };
            if carried {
                let m = reg.asset(part.mesh);
                children.push((j as u32, part.pos + part.rot * ((m.min + m.max) * (0.5 * part.scale))));
            }
        }
        if !children.is_empty() { out.push((id as u32, children)) }
    }
    out.sort_by_key(|h| h.0);
    out
}
pub fn res_surface(r: Resource) -> Surface { [Surface::Wood, Surface::Brick, Surface::Metal][r as usize] }
use matchflow::STORM_START_RADIUS;
