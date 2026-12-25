//! Gameplay vocabulary shared by sim, AI, animation, FX, audio and UI.
use crate::world::*;
use glam::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum ItemKind { Pickaxe, AssaultRifle, PumpShotgun, TacShotgun, Smg, Pistol, Sniper, Launcher, Grenade, Bandage, Medkit, ShieldSmall, ShieldBig,
    AmmoLight, AmmoMedium, AmmoHeavy, AmmoShells, AmmoRockets, Wood, Brick, Metal, BuildPlan,
    /// fishing: only pal_sandbox hands these out, no loot table does. The rod is a tool: pal_sandbox reads `fire` while it is in hand
    TideRod, FishSprat, FishDab, FishBream, FishBrass, FishWireling, FishChar, FishPerch,
    /// real gun types and gadgets of docs/ART_BIBLE.md 7 (see items.rs)
    BattleRifle, Minigun, HeavyShotgun, BullpupRifle, CompactSmg, CombatShotgun, ShockwaveGrenade, Grappler, LaunchPad,
    HeavyPistol, HeavySniper, BurstRifle, Revolver, SawnOff, DrumLauncher, SpikeTrap }
pub const ITEM_KINDS: usize = 46;
impl ItemKind {
    pub const ALL: [ItemKind; ITEM_KINDS] = { use ItemKind::*; [Pickaxe, AssaultRifle, PumpShotgun, TacShotgun, Smg, Pistol, Sniper, Launcher, Grenade, Bandage, Medkit, ShieldSmall, ShieldBig, AmmoLight, AmmoMedium, AmmoHeavy, AmmoShells, AmmoRockets, Wood, Brick, Metal, BuildPlan, TideRod, FishSprat, FishDab, FishBream, FishBrass, FishWireling, FishChar, FishPerch, BattleRifle, Minigun, HeavyShotgun, BullpupRifle, CompactSmg, CombatShotgun, ShockwaveGrenade, Grappler, LaunchPad, HeavyPistol, HeavySniper, BurstRifle, Revolver, SawnOff, DrumLauncher, SpikeTrap] };
    /// Mesh name registered by pal_gear (grip/hold origin at the right-hand palm, pointing -Z).
    pub fn mesh_name(self) -> &'static str { self.def().mesh }
    pub fn is_gun(self) -> bool { self.class() == crate::ItemClass::Gun }
    pub fn is_consumable(self) -> bool { matches!(self.class(), crate::ItemClass::Heal | crate::ItemClass::Fish) }
    pub fn is_fish(self) -> bool { self.class() == crate::ItemClass::Fish }
    pub fn is_ammo_or_res(self) -> bool { matches!(self.class(), crate::ItemClass::Ammo | crate::ItemClass::Material) }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[repr(u8)]
pub enum Rarity { Common, Uncommon, Rare, Epic, Legendary }
impl Rarity { /// sRGB grey, green, blue, purple, gold
    pub fn color(self) -> [u8; 3] { [[0x7F, 0x8A, 0x94], [0x62, 0xC2, 0x36], [0x3D, 0xAE, 0xEA], [0xAE, 0x5A, 0xE0], [0xF2, 0xA2, 0x33]][self as usize] } }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum PieceKind { Wall, Floor, Ramp, Pyramid }

/// One tick of intent. Humans and AI both drive actors through this, so they obey identical rules.
/// "pressed" fields are edges (true for exactly one tick); others are held.
#[derive(Clone, Copy, Default, Debug)]
pub struct InputFrame {
    /// x right, y forward, length <= 1
    pub mv: Vec2,
    /// absolute view angles
    pub yaw: f32, pub pitch: f32,
    pub jump: bool, pub jump_pressed: bool, pub sprint: bool, pub crouch_pressed: bool,
    pub fire: bool, pub fire_pressed: bool, pub ads: bool,
    pub reload_pressed: bool, pub use_held: bool, pub use_pressed: bool,
    /// 0 = pickaxe, 1..=5 inventory slots
    pub select_slot: Option<u8>, pub slot_delta: i8, pub drop_pressed: bool,
    /// toggles build mode off/on, or picks a piece (entering build mode)
    pub build_toggle: bool, pub build_piece: Option<PieceKind>, pub rotate_pressed: bool, pub cycle_material: bool,
    /// edit key: enter edit on the targeted own piece / confirm. While editing, fire (held) drags tile selection, ads resets.
    pub edit_pressed: bool,
    /// start this gesture; the simulation decides whether it can
    pub emote: Option<crate::Emote>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MoveMode { #[default] Ground, Transport, Skydive, Glide, Dead, /// seated in a vehicle: pal_vehicle moves the body, not pal_move
    Vehicle }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Hold { #[default] Empty, Pickaxe, Rifle, Shotgun, Smg, Pistol, Sniper, Launcher, Throwable, Consumable, BuildPlan, /// both hands low at the right hip, never at the eye: minigun
    Hip }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ActionKind { #[default] None, Fire, PumpCycle, BoltCycle, Reload, ReloadShell, Swap, Swing, Throw, Consume, PlacePiece, EditPiece, Open, Celebrate }
/// Everything the animation system may look at.
#[derive(Clone, Copy, Default, Debug)]
pub struct AnimInput {
    pub mode: MoveMode,
    /// velocity in actor yaw space: x right, y up, z FORWARD, m/s
    pub vel_local: Vec3,
    pub yaw: f32, pub aim_pitch: f32, /// turn rate rad/s
    pub yaw_rate: f32,
    pub grounded: bool, pub crouch: bool, pub sprint: bool, /// 0..1
    pub ads: f32,
    pub time_in_air: f32, /// set on the tick of landing: impact speed m/s
    pub land_impact: f32,
    pub hold: Hold, pub action: ActionKind,
    /// 0..1 through the current action
    pub action_t: f32,
    /// increments each time an action (re)starts
    pub action_seq: u32,
    /// ground slope along forward direction, radians
    pub slope: f32,
    /// the gesture being performed: hands are empty and the whole body belongs to it
    pub emote: Option<crate::EmotePose>,
    /// seconds into the sprint slide, 0 when there is none (`MoveState::slide`)
    pub slide: f32,
    /// metres from the feet straight down to what a fast falling actor would land on (ground, floor, roof, water), at most 100; 0: not falling fast, or not known
    pub drop: f32,
    /// on the ground, or helping somebody who is; None: neither
    pub down: Option<crate::down::DownPose>,
}

/// Supply crates on everybody's map, and bots that know of a crate from its announcement on: one switch for both.
/// Whether a particular match shows them is said by `Sim::supply_on_map` (not in an online match whose server does not send them).
/// Exception (coordinator, 24 Dec): the bots' part follows (AI, copy after release 10); then again one switch for both.
pub const SUPPLY_ON_MAP: bool = true;

/// Things opened with the use key that spill loot. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Container { Locker, AmmoCase, SupplyCrate, /// a locker under customs seal: better odds than an ordinary one, below a supply crate
    Bonded }

pub type ActorId = u32;
#[derive(Clone, Copy, Debug)]
pub enum GameEvent {
    Shot { actor: ActorId, item: ItemKind, muzzle: Vec3, dir: Vec3 },
    /// one per pellet/bullet; tracer from->to
    Tracer { actor: ActorId, item: ItemKind, from: Vec3, to: Vec3 },
    Impact { pos: Vec3, nrm: Vec3, surface: Surface },
    /// damage number + hit marker source. `shield` = damage went to shield
    Damage { target: ActorId, by: Option<ActorId>, amount: f32, head: bool, shield: bool, pos: Vec3 },
    ShieldBreak { actor: ActorId, pos: Vec3 },
    Eliminated { actor: ActorId, by: Option<ActorId>, item: Option<ItemKind>, pos: Vec3 },
    Swing { actor: ActorId, pos: Vec3 },
    HarvestHit { actor: ActorId, pos: Vec3, nrm: Vec3, surface: Surface, res: Resource, amount: u16, crit: bool },
    /// weak point marker for the harvesting actor
    ObjectDestroyed { object: u32, pos: Vec3, half: Vec3, surface: Surface },
    PiecePlaced { actor: ActorId, piece: u32, kind: PieceKind, res: Resource, pos: Vec3 },
    PieceHit { piece: u32, pos: Vec3, res: Resource },
    PieceDestroyed { piece: u32, kind: PieceKind, res: Resource, pos: Vec3, half: Vec3 },
    EditStart { actor: ActorId }, EditSelect { actor: ActorId }, EditConfirm { actor: ActorId, pos: Vec3 },
    BuildDenied { actor: ActorId },
    Footstep { actor: ActorId, pos: Vec3, surface: Surface, loud: f32 },
    Jump { actor: ActorId, pos: Vec3 }, Land { actor: ActorId, pos: Vec3, speed: f32, surface: Surface },
    ReloadStart { actor: ActorId, item: ItemKind, pos: Vec3 }, ReloadShell { actor: ActorId, pos: Vec3 }, ReloadEnd { actor: ActorId, item: ItemKind, pos: Vec3 },
    PumpAction { actor: ActorId, pos: Vec3 }, DryFire { actor: ActorId }, Swap { actor: ActorId, item: ItemKind, pos: Vec3 },
    Pickup { actor: ActorId, item: ItemKind, rarity: Rarity, pos: Vec3 }, Dropped { pos: Vec3 },
    ChestOpened { pos: Vec3 }, SupplySpawned { pos: Vec3 }, SupplyLanded { pos: Vec3 },
    Explosion { pos: Vec3, radius: f32 }, ProjectileTrail { pos: Vec3, vel: Vec3 }, GrenadeBounce { pos: Vec3 },
    /// Once, on the tick the grenade leaves the hand, before its first ProjectileTrail. `pos` = release point at the shoulder
    GrenadeThrown { actor: ActorId, pos: Vec3, vel: Vec3 },
    ConsumeStart { actor: ActorId, item: ItemKind, pos: Vec3 }, ConsumeEnd { actor: ActorId, item: ItemKind, pos: Vec3 },
    /// A heal that sent ConsumeStart stopped before it finished; nothing was used up. `pos` = feet, like the other two
    ConsumeCancelled { actor: ActorId, item: ItemKind, pos: Vec3 },
    DriverThanks { actor: ActorId }, TransportStart, TransportJump { actor: ActorId, pos: Vec3 }, GliderOpen { actor: ActorId, pos: Vec3 }, GliderClose { actor: ActorId, pos: Vec3 },
    StormWarning { secs: f32 }, StormMoving, StormDamage { actor: ActorId },
    MatchWon { actor: ActorId }, MatchLost { place: u32 }, UiClick, UiHover,
    /// A gesture begins / is over or broken off. What it sounds like in between: `EmoteDef::sounds`
    EmoteStart { actor: ActorId, emote: crate::Emote, pos: Vec3 }, EmoteStop { actor: ActorId },
    /// The last member of a team is out. `place` = place of the whole team. Not sent in Solo.
    TeamOut { team: u32, place: u32 },
    /// everything a vehicle does once (see vehicle.rs); lasting states come from `VehicleSnapshot`
    Vehicle(crate::vehicle::VehicleEvent),
    /// food, fuel stops, charge pools, cargo lines, fishing (see sandbox.rs)
    Sandbox(crate::sandbox::SandboxEvent),
    /// doors and other things of the living world (see living.rs)
    Living(crate::living::LivingEvent),
    /// swimming: in, out and every stroke (see water.rs)
    Water(crate::water::WaterEvent),
    /// Who opened what, right after the `ChestOpened` of the same container (which stays the cue for sound and effects).
    /// `best` = highest rarity among what fell out; an ammo case is always Common. `pos` = the container
    Opened { actor: ActorId, what: Container, best: Rarity, pos: Vec3 },
    /// A dropped item touched the ground, once per contact: usually two, the fall and the little bounce after it. `id` = `Pickup::id`,
    /// `pos` = contact point, `nrm` = normal there, `speed` = into the surface, m/s
    ItemLanded { id: u32, item: ItemKind, pos: Vec3, nrm: Vec3, speed: f32, surface: Surface },
    /// The barrels of a minigun start turning (`up`) or are let go, once each. How fast they turn now is `Actor::spin`, 0..1
    Spin { actor: ActorId, item: ItemKind, pos: Vec3, up: bool },
    /// A shockwave grenade went off: throws everybody within `radius`, hurts nobody
    Shockwave { pos: Vec3, radius: f32 },
    /// Knocked down, not out (teams only). `by` and `item` as in `Eliminated`, which follows when he is out
    Down { actor: ActorId, by: Option<ActorId>, item: Option<ItemKind>, pos: Vec3 },
    /// `by` begins to help `actor` up / has stopped, or `actor` is out
    ReviveStarted { actor: ActorId, by: ActorId }, ReviveStopped { actor: ActorId },
    /// `actor` stands again
    Revived { actor: ActorId, by: ActorId, pos: Vec3 },
}

/// Why a build placement was refused, for the HUD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildRefusal { /// not enough of any material
    NoMaterial, /// the slot is taken, under ground or off the map
    Blocked, /// a floor or pyramid whose place in the grid lies under the ground, on open ground: a wall first, and mostly it goes then
    Underground, /// the same with a wall already standing there
    UnderGroundHere, /// nothing there to stand on
    NoSupport }
/// Strength of one build piece, for the HUD bar.
#[derive(Clone, Copy, Debug)]
pub struct PieceStrength { pub piece: u32, pub kind: PieceKind, pub res: Resource, /// strength now and when finished and whole
    pub hp: f32, pub max_hp: f32, /// construction progress 0..1
    pub built: f32, pub center: Vec3, /// the crosshair rests on it
    pub aimed: bool, /// seconds since it was last hit, None when that is long ago
    pub hit_age: Option<f32> }

// ---------------- HUD snapshot (built by the app from the sim every frame) ----------------
#[derive(Clone, Debug, Default)]
pub struct SlotView { pub item: Option<ItemKind>, pub rarity: Option<Rarity>, pub count: u32, pub is_gun: bool }
#[derive(Clone, Debug)]
pub struct KillFeed { pub killer: String, pub victim: String, pub item: Option<ItemKind>, /// of the gun that did it, for its colour; None: fall, storm, bare hands
    pub rarity: Option<Rarity>, pub age: f32, pub mine: bool, /// knocked down, not out
    pub down: bool }
/// One hit on the player being watched, for the arc on the screen. Hits from one side within a moment are merged by whoever fills this.
#[derive(Clone, Copy, Debug)]
pub struct Blow { /// towards the attacker, relative to the view, positive = left; None = from everywhere (the Squall, a fall)
    pub yaw: Option<f32>, pub age: f32, pub amount: f32, pub kind: BlowKind, /// stays the same while this blow lives: the pattern of its torn edge
    pub seed: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum BlowKind { #[default] Health, Shield, ShieldBroken, Squall, /// passed close by, no damage
    NearMiss }
#[derive(Clone, Copy, Debug)]
pub struct DamageNumber { pub pos: Vec3, pub amount: f32, pub head: bool, pub shield: bool, pub age: f32 }
impl DamageNumber {
    /// Hits that follow each other within this time are one burst and one sum, seconds.
    pub const PAUSE: f32 = 0.30;
}
#[derive(Clone, Debug)]
pub struct WorldPrompt { pub pos: Vec3, pub title: String, pub sub: String, pub rarity: Option<Rarity>, pub key: String, /// 0..1 hold progress
    pub progress: f32, pub item: Option<ItemKind> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Screen { #[default] Menu, Settings, Loading, Playing, Paused, Map, Inventory, Defeat, Victory }
#[derive(Clone, Debug)]
pub struct EditView { pub kind: PieceKind, /// cols*rows cells; true = selected (to be removed)
    pub cols: u8, pub rows: u8, pub selected: Vec<bool>, pub hover: Option<u8>, /// world corners of each cell quad for projected drawing
    pub cells: Vec<[Vec3; 4]> }
/// Frame rate over a stretch of play: pictures a second, the same for the slowest 1 % of frames, and frame times in ms.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameStats { pub average: f32, pub low1: f32, pub p95: f32, pub p99: f32 }
#[derive(Clone, Debug)]
pub struct HudState { /// pages, discs and head of the lobby
    pub lobby: crate::lobby::LobbyView, /// party and friends
    pub social: crate::social::SocialView, /// settings pages; `pages` empty = none
    pub options: crate::options::OptionsView, /// where sounds come from, strongest first
    pub sounds: Vec<crate::options::SoundMark>, /// what was heard, in words, with its age in seconds; oldest first
    pub captions: Vec<(String, f32)>, /// the hint for newcomers on show; empty = none
    pub lesson: Vec<crate::options::LessonPart>, /// where to find the first gun; None = nothing to draw
    pub loot: Option<crate::options::LootMark>,
    pub screen: Screen, pub size: Vec2, /// points->pixels scale
    pub scale: f32, pub time: f32, pub dt: f32, pub fps: f32, pub gpu_ms: f32, pub show_perf: bool, /// the last ten seconds, for the detailed counter
    pub frames: FrameStats,
    pub cam: crate::scene::Camera,
    pub health: f32, pub shield: f32, pub slots: [SlotView; 5], /// 0 pickaxe, 1..=5
    pub selected: u8, pub mag: u32, pub reserve: u32, pub item_name: String, pub item_rarity: Option<Rarity>,
    pub res: [u32; 3], pub build_mode: bool, pub build_piece: Option<PieceKind>, pub build_mat: Option<Resource>, pub edit: Option<EditView>,
    /// crosshair: spread half-angle in pixels, visible, shotgun ring, scoped
    /// your own cover stops the next shot: where it would really land; None = the line is free
    pub shot_block: Option<Vec3>,
    pub spread_px: f32, pub crosshair: bool, pub shotgun: bool, pub scope: f32, pub ads: f32, /// time since last hit marker, <0 none
    pub hit_age: f32, pub hit_head: bool, pub hit_kill: bool,
    /// (relative yaw to attacker, age)
    pub damage_dirs: Vec<(f32, f32)>,
    /// hits taken, with size and kind; when empty the UI falls back to `damage_dirs`
    pub blows: Vec<Blow>,
    pub numbers: Vec<DamageNumber>, pub feed: Vec<KillFeed>,
    /// Driver acknowledgments, newest first (name, age, local).
    pub driver_notes: Vec<(String, f32, bool)>, pub thank_key: Option<String>, pub prompt: Option<WorldPrompt>,
    /// centre progress (reload, heal): label, 0..1
    pub progress: Option<(String, f32)>,
    pub alive: u32, pub kills: u32, pub storm_label: String, pub storm_secs: f32,
    pub player_pos: Vec3, pub yaw: f32, pub zone: (Vec2, f32), pub next_zone: Option<(Vec2, f32)>, pub transport: Option<(Vec2, Vec2, f32)>, pub marker: Option<Vec2>,
    pub in_storm: bool, pub altitude: Option<f32>, pub banner: Option<(String, String, f32)>, pub elim_banner: Option<(String, f32)>, pub location: Option<(String, f32)>,
    pub place: u32, pub damage_dealt: f32, pub accuracy: f32, pub survived: f32, pub spectating: Option<String>,
    pub mouse: Vec2, pub mouse_down: bool, pub mouse_clicked: bool, pub settings: Settings, pub loading: (String, f32),
    /// display names indexed by `ItemKind as usize` (fill once from `pal_sim::item_name`); "" = the UI falls back to the variant name
    pub item_names: [&'static str; ITEM_KINDS],
    /// 1 on the frame a placement was refused, then fades to 0
    pub build_denied: f32,
    /// why, while `build_denied` > 0 (fill from `BuildWorld::refusal`)
    pub build_refusal: Option<BuildRefusal>,
    /// pieces that show a strength bar: the one under the crosshair first, then recently hit ones (fill from `BuildWorld::strengths`)
    pub strengths: Vec<PieceStrength>,
    /// set from the deciding hit on; keep `screen` on `Playing` for 6 s after a win and 3 s after a loss
    pub ending: Option<Ending>,
    /// the one quiet line now on show; the app queues them, 1.2 s each
    pub earned: Option<Earned>,
    pub log: LogView,
    pub route: RouteView,
    /// from the world systems: what is about to blow up nearby, and whether a pool is charging the shield
    pub sandbox: crate::sandbox::SandboxHud, /// seated in a vehicle; None on foot
    pub vehicle: Option<crate::vehicle::VehicleHud>, /// he flies a plane
    pub pilot: Option<crate::vehicle::PilotHud>, /// what the previewed piece costs: at once, and more if the key stays down (the upper wall, else 0). None: no preview
    pub build_cost: Option<(u32, u32)>,
    /// the build key is held down: the price shown is then that of the whole press, with the piece above
    pub build_hold: bool, /// a match without building: no materials, no build keys
    pub build_off: bool, /// the buffer in front of shield and health, now and when full; None in a match with building
    pub buffer: Option<(f32, f32)>,
    /// where supply crates stand on both maps, x and z in metres; empty while `SUPPLY_ON_MAP` is off
    pub supply_marks: Vec<Vec2>,
    /// the home screen: mode, places, what the large button says
    pub home: crate::team::HomeView,
    /// the mates in the match, without the player himself; empty in Solo
    pub team: Vec<crate::team::MateHud>, /// open while the gesture key is held
    pub emote_wheel: Option<crate::EmoteWheel>,
    /// the player being watched is down
    pub down: Option<crate::down::DownView>,
    /// what helps him while he is down
    pub down_help: crate::down::DownHelp,
}
// by hand: arrays longer than 32 have no Default
impl Default for HudState { fn default() -> Self { HudState { supply_marks: Vec::new(), down_help: Default::default(), build_off: false, buffer: None, pilot: Default::default(), lobby: Default::default(), social: Default::default(), home: Default::default(), team: Default::default(), emote_wheel: Default::default(), down: None, build_hold: Default::default(), options: Default::default(), sounds: Default::default(), captions: Default::default(), lesson: Default::default(), loot: Default::default(), screen: Default::default(), size: Default::default(), scale: Default::default(), time: Default::default(), dt: Default::default(), fps: Default::default(), gpu_ms: Default::default(), show_perf: Default::default(), frames: Default::default(), cam: Default::default(), health: Default::default(), shield: Default::default(), slots: Default::default(), selected: Default::default(), mag: Default::default(), reserve: Default::default(), item_name: Default::default(), item_rarity: Default::default(), res: Default::default(), build_mode: Default::default(), build_piece: Default::default(), build_mat: Default::default(), edit: Default::default(), shot_block: Default::default(), spread_px: Default::default(), crosshair: Default::default(), shotgun: Default::default(), scope: Default::default(), ads: Default::default(), hit_age: Default::default(), hit_head: Default::default(), hit_kill: Default::default(), damage_dirs: Default::default(), blows: Default::default(), numbers: Default::default(), feed: Default::default(), driver_notes: vec![], thank_key: None, prompt: Default::default(), progress: Default::default(), alive: Default::default(), kills: Default::default(), storm_label: Default::default(), storm_secs: Default::default(), player_pos: Default::default(), yaw: Default::default(), zone: Default::default(), next_zone: Default::default(), transport: Default::default(), marker: Default::default(), in_storm: Default::default(), altitude: Default::default(), banner: Default::default(), elim_banner: Default::default(), location: Default::default(), place: Default::default(), damage_dealt: Default::default(), accuracy: Default::default(), survived: Default::default(), spectating: Default::default(), mouse: Default::default(), mouse_down: Default::default(), mouse_clicked: Default::default(), settings: Default::default(), loading: Default::default(), item_names: [""; ITEM_KINDS], build_denied: Default::default(), build_refusal: Default::default(), strengths: Default::default(), ending: Default::default(), earned: Default::default(), log: Default::default(), route: Default::default(), sandbox: Default::default(), vehicle: Default::default(), build_cost: Default::default() } } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings { pub sens: f32, pub ads_sens: f32, pub fov: f32, pub volume: f32, pub music: f32, pub render_scale: f32, pub dynamic_res: bool, pub invert_y: bool, pub turbo_build: bool, pub show_fps: bool, /// with `show_fps`: average, lows and frame times too
    pub fps_detail: bool, /// no sliding, shaking or pulsing in the interface; fades stay
    pub reduced_motion: bool, /// look speed through a scope, relative to `sens` like `ads_sens`
    pub scope_sens: f32, /// look speed while building or editing, relative to `sens`
    pub build_sens: f32, /// 0..1, scales every cosmetic camera response (docs/FEEL.md rule 7); recoil is not cosmetic
    pub shake: f32, /// 0.8..1.3, size of the whole interface
    pub ui_scale: f32, /// the small map turns so that ahead is up
    pub minimap_turns: bool, /// metres from the centre of the small map to its edge. Taste, not an advantage: a hint at other
    /// players on that map (shots, steps, opened lockers) must use one fixed range for everybody, never this one
    pub minimap_range: f32, /// colours of enemy marks, rarities and the Squall: `pal_input::palette(vision)`
    pub vision: Vision, /// colour of the team mates: 0 = every place its own, else that of place 1 to 4 for all of them
    pub mate_colour: u8, /// text for important sounds
    pub captions: bool, /// marks around the crosshair showing where shots, steps and lockers are
    pub sound_ring: bool, /// hints for newcomers in the first matches
    pub hints: bool, /// graphics options, see [`crate::quality`]
    pub quality: crate::quality::Quality, /// wait for the display before showing a picture
    pub vsync: bool, /// pictures a second at most; 0 = as many as the display or the machine gives
    pub frame_limit: u16, /// fills the display instead of a window
    pub fullscreen: bool, /// 0 = the one the game was opened on, else the n-th
    pub display: u8, /// 0..1 over everything
    pub master: f32, /// buttons and menus
    pub interface_volume: f32, /// wind, sea, birds, rain
    pub ambience: f32, /// share of `master` left while another program is in front
    pub unfocused: f32, /// people in a match against the computer, the player among them
    pub players: u8, /// how well the opponents play, 0..1
    pub skill: f32 }
impl Default for Settings { fn default() -> Self { Settings { sens: 1.0, ads_sens: 0.7, fov: 80.0, volume: 0.8, music: 0.5, render_scale: 0.80, dynamic_res: true, invert_y: false, turbo_build: true, show_fps: false, fps_detail: false, reduced_motion: false, scope_sens: 0.7, build_sens: 1.0, shake: 1.0, ui_scale: 1.0, minimap_turns: false, minimap_range: 150.0, vision: Vision::Normal, mate_colour: 0, captions: false, sound_ring: false, hints: true, quality: Default::default(), vsync: true, frame_limit: 0, fullscreen: true, display: 0, master: 1.0, interface_volume: 1.0, ambience: 1.0, unfocused: 0.2, players: 50, skill: 0.5 } } }
/// Colour-vision setting: which colours the player cannot tell apart well.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
#[repr(u8)]
pub enum Vision { #[default] Normal, /// red-weak (protan)
    Red, /// green-weak (deutan)
    Green, /// blue-weak (tritan)
    Blue }
/// How the match ended for this player. The UI stages it over the live world while `screen` is still `Playing`.
#[derive(Clone, Debug, Default)]
pub struct Ending { pub won: bool, /// seconds since the deciding hit
    pub age: f32, /// loss only: who, with what, from how far, and what they had left
    pub by: String, pub item: Option<ItemKind>, pub distance: f32, pub health: f32, pub shield: f32,
    pub cause: EndCause, /// rarity of the item that did it, and the eliminations of whoever used it
    pub rarity: Option<Rarity>, pub by_kills: u32, /// one key press from now on opens the recap
    pub can_continue: bool, /// how many took part
    pub players: u32, /// eliminations of the player now being watched
    pub watch_kills: u32, /// one record or run worth a line under the place, with its number; known from 0.8 s on
    pub record: Option<(String, u32)>, /// teams in the match, 0 when everybody plays alone; then the next three stay 0. `HudState::place` is the team's place
    pub teams: u32, /// how often the results were leafed on (+1) or back (-1) by key, summed up; and the caps of these two keys
    pub leafed: i32, pub page_keys: [String; 2], /// teams with somebody still playing
    pub teams_left: u32, /// team mates still playing: while there are any, there is no place, no Continue and no recap
    pub mates: u32, /// seconds between the player's own elimination and the end of the team: `age - late` is how long the place has been known
    pub late: f32, /// a match without building: the results say so behind the place
    pub no_build: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EndCause { #[default] Rival, Squall, Fall, /// their own rocket or charge
    Own }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RouteStop { Landed, Fought, Charted, Fell, Won }
/// The player's way across the island this match, world (x, z), oldest first; for the chart on the recap.
#[derive(Clone, Debug, Default)]
pub struct RouteView { pub path: Vec<Vec2>, /// what, where, and the index into `path` at which it happened
    pub stops: Vec<(RouteStop, Vec2, u32)> }
/// One thing the player earned: "Charted Copper Landing", 20 marks.
#[derive(Clone, Debug, Default)]
pub struct Earned { pub text: String, pub marks: u32, /// seconds on show (in-match line only)
    pub age: f32 }
#[derive(Clone, Debug, Default)]
pub struct CommissionView { pub text: String, pub have: u32, pub need: u32 }
/// One stretch of a rank bar to animate; a match can fill several ranks.
#[derive(Clone, Debug, Default)]
pub struct RankStep { pub rank: u32, pub title: String, pub from: u32, pub to: u32, pub need: u32, /// what reaching the end of this rank unlocked, or ""
    pub unlock: String }
/// One finish (canvas, pack, pick, stake paint, outfit colours) on the Survey Log page.
#[derive(Clone, Debug, Default)]
pub struct FinishView { pub kind: String, pub name: String, pub rank: u32, /// sRGB: large areas, trim
    pub main: [u8; 3], pub accent: [u8; 3], pub have: bool, pub worn: bool, pub fresh: bool }
/// The Survey Log as the UI shows it (filled from pal_profile). Everything empty = nothing is drawn.
#[derive(Clone, Debug, Default)]
pub struct LogView { /// this match, summed by kind
    pub lines: Vec<Earned>, pub rank: String, pub next_rank: String, /// marks into this rank before the match, gained in it, and the size of the rank
    pub have: u32, pub gained: u32, pub need: u32, /// what this match unlocked, or ""
    pub unlock: String, pub commissions: Vec<CommissionView>, /// one sentence per commission, same order; may be shorter
    pub notes: Vec<String>, /// the same gain cut at rank borders; empty = use have, gained and need
    pub steps: Vec<RankStep>, /// personal bests of this match, and one line about the file if it was repaired
    pub records: Vec<String>, pub notice: String, /// Survey Log page: lifetime rows, last matches (place, players, marks, line of text), finishes in rank order
    pub stats: Vec<(String, String)>, pub recent: Vec<(u32, u32, u32, String)>, pub finishes: Vec<FinishView>, /// a commission may be swapped now
    pub can_swap: bool, /// quests the last match counted for, the finished ones first
    pub moved: Vec<crate::QuestMove>, /// in the match: this quest was finished just now
    pub quest_done: Option<crate::QuestDone>, /// sRGB of the chosen stake paint
    pub stake: Option<[u8; 3]> }
/// Returned by the UI each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UiAction { Play, OpenSettings, Back, Resume, QuitToMenu, Quit, SetSettings(Settings), SetMarker(Vec2), SwapSlots(u8, u8), DropSlot(u8), NextOutfit(i8), Click, Hover, /// settings pages, see [`crate::options`]
    Opt(crate::options::OptAction), /// survey log: another commission instead of this one
    SwapCommission(u8), /// put a finish on or take it off
    ToggleFinish(u8), /// the new finishes were looked at
    FinishesSeen, /// mode and places on the home screen
    Home(crate::team::HomeAct), /// party and friends, see [`crate::social`]
    Social(crate::social::SocialAct), /// pages of the lobby, see [`crate::lobby`]
    Lobby(crate::lobby::LobbyAct) }

#[cfg(test)]
mod settings_tests {
    use super::*;
    trait Other { fn other(self) -> Self; }
    impl Other for f32 { fn other(self) -> f32 { self + 0.125 } }
    impl Other for bool { fn other(self) -> bool { !self } }
    impl Other for u8 { fn other(self) -> u8 { self ^ 1 } }
    impl Other for u16 { fn other(self) -> u16 { self ^ 1 } }
    impl Other for Vision { fn other(self) -> Vision { if self == Vision::Red { Vision::Blue } else { Vision::Red } } }
    impl Other for crate::quality::Quality { fn other(self) -> Self { crate::quality::Quality { grass: self.grass ^ 1, ..self } } }
    /// A new field that is missing here does not compile (no `..` in the pattern); one that the comparison forgets fails.
    macro_rules! every { ($($f:ident)*) => { #[test] fn comparing_sees_every_field() { let d = Settings::default(); let Settings { $($f: _),* } = d; assert!(d == d.clone()); $( let mut a = d; a.$f = a.$f.other(); assert!(a != d, "{} is not compared", stringify!($f)); )* } } }
    every!(sens ads_sens fov volume music render_scale dynamic_res invert_y turbo_build show_fps fps_detail reduced_motion scope_sens build_sens shake ui_scale minimap_turns minimap_range vision mate_colour captions sound_ring hints quality vsync frame_limit fullscreen display master interface_volume ambience unfocused players skill);
}
