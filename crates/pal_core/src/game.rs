//! Gameplay vocabulary shared by sim, AI, animation, FX, audio and UI.
use crate::world::*;
use glam::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum ItemKind { Pickaxe, AssaultRifle, PumpShotgun, TacShotgun, Smg, Pistol, Sniper, Launcher, Grenade, Bandage, Medkit, ShieldSmall, ShieldBig,
    AmmoLight, AmmoMedium, AmmoHeavy, AmmoShells, AmmoRockets, Wood, Brick, Metal, BuildPlan }
pub const ITEM_KINDS: usize = 22;
impl ItemKind {
    pub const ALL: [ItemKind; ITEM_KINDS] = { use ItemKind::*; [Pickaxe, AssaultRifle, PumpShotgun, TacShotgun, Smg, Pistol, Sniper, Launcher, Grenade, Bandage, Medkit, ShieldSmall, ShieldBig, AmmoLight, AmmoMedium, AmmoHeavy, AmmoShells, AmmoRockets, Wood, Brick, Metal, BuildPlan] };
    /// Mesh name registered by pal_gear (grip/hold origin at the right-hand palm, pointing -Z).
    pub fn mesh_name(self) -> &'static str { use ItemKind::*; match self { Pickaxe => "gear/pickaxe", AssaultRifle => "gear/ar", PumpShotgun => "gear/pump", TacShotgun => "gear/tac", Smg => "gear/smg", Pistol => "gear/pistol", Sniper => "gear/sniper", Launcher => "gear/launcher", Grenade => "gear/grenade", Bandage => "gear/bandage", Medkit => "gear/medkit", ShieldSmall => "gear/shield_small", ShieldBig => "gear/shield_big", AmmoLight => "gear/ammo_light", AmmoMedium => "gear/ammo_medium", AmmoHeavy => "gear/ammo_heavy", AmmoShells => "gear/ammo_shells", AmmoRockets => "gear/ammo_rockets", Wood => "gear/res_wood", Brick => "gear/res_brick", Metal => "gear/res_metal", BuildPlan => "gear/build_plan" } }
    pub fn is_gun(self) -> bool { (self as u8) >= 1 && (self as u8) <= 7 }
    pub fn is_consumable(self) -> bool { matches!(self, ItemKind::Bandage | ItemKind::Medkit | ItemKind::ShieldSmall | ItemKind::ShieldBig) }
    pub fn is_ammo_or_res(self) -> bool { (self as u8) >= 13 && (self as u8) <= 20 }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[repr(u8)]
pub enum Rarity { Common, Uncommon, Rare, Epic, Legendary }
impl Rarity { /// sRGB grey, green, blue, purple, gold
    pub fn color(self) -> [u8; 3] { [[158, 166, 173], [88, 184, 72], [58, 142, 230], [160, 86, 222], [240, 160, 48]][self as usize] } }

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
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MoveMode { #[default] Ground, Transport, Skydive, Glide, Dead, /// seated in a vehicle: pal_vehicle moves the body, not pal_move
    Vehicle }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Hold { #[default] Empty, Pickaxe, Rifle, Shotgun, Smg, Pistol, Sniper, Launcher, Throwable, Consumable, BuildPlan }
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
}

/// Things opened with the use key that spill loot. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Container { Locker, AmmoCase, SupplyCrate }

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
    TransportStart, TransportJump { actor: ActorId, pos: Vec3 }, GliderOpen { actor: ActorId, pos: Vec3 }, GliderClose { actor: ActorId, pos: Vec3 },
    StormWarning { secs: f32 }, StormMoving, StormDamage { actor: ActorId },
    MatchWon { actor: ActorId }, MatchLost { place: u32 }, UiClick, UiHover,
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
}

/// Why a build placement was refused, for the HUD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildRefusal { /// not enough of any material
    NoMaterial, /// the slot is taken, under ground or off the map
    Blocked, /// nothing there to stand on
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
pub struct KillFeed { pub killer: String, pub victim: String, pub item: Option<ItemKind>, pub age: f32, pub mine: bool }
#[derive(Clone, Copy, Debug)]
pub struct DamageNumber { pub pos: Vec3, pub amount: f32, pub head: bool, pub shield: bool, pub age: f32 }
#[derive(Clone, Debug)]
pub struct WorldPrompt { pub pos: Vec3, pub title: String, pub sub: String, pub rarity: Option<Rarity>, pub key: String, /// 0..1 hold progress
    pub progress: f32, pub item: Option<ItemKind> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Screen { #[default] Menu, Settings, Loading, Playing, Paused, Map, Inventory, Defeat, Victory }
#[derive(Clone, Debug)]
pub struct EditView { pub kind: PieceKind, /// cols*rows cells; true = selected (to be removed)
    pub cols: u8, pub rows: u8, pub selected: Vec<bool>, pub hover: Option<u8>, /// world corners of each cell quad for projected drawing
    pub cells: Vec<[Vec3; 4]> }
#[derive(Clone, Debug, Default)]
pub struct HudState {
    pub screen: Screen, pub size: Vec2, /// points->pixels scale
    pub scale: f32, pub time: f32, pub dt: f32, pub fps: f32, pub gpu_ms: f32, pub show_perf: bool,
    pub cam: crate::scene::Camera,
    pub health: f32, pub shield: f32, pub slots: [SlotView; 5], /// 0 pickaxe, 1..=5
    pub selected: u8, pub mag: u32, pub reserve: u32, pub item_name: String, pub item_rarity: Option<Rarity>,
    pub res: [u32; 3], pub build_mode: bool, pub build_piece: Option<PieceKind>, pub build_mat: Option<Resource>, pub edit: Option<EditView>,
    /// crosshair: spread half-angle in pixels, visible, shotgun ring, scoped
    pub spread_px: f32, pub crosshair: bool, pub shotgun: bool, pub scope: f32, pub ads: f32, /// time since last hit marker, <0 none
    pub hit_age: f32, pub hit_head: bool, pub hit_kill: bool,
    pub damage_dirs: Vec<(f32, f32)>, /// (relative yaw to attacker, age)
    pub numbers: Vec<DamageNumber>, pub feed: Vec<KillFeed>, pub prompt: Option<WorldPrompt>,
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
    pub sandbox: crate::sandbox::SandboxHud,
}
#[derive(Clone, Copy, Debug)]
pub struct Settings { pub sens: f32, pub ads_sens: f32, pub fov: f32, pub volume: f32, pub music: f32, pub render_scale: f32, pub dynamic_res: bool, pub invert_y: bool, pub turbo_build: bool, pub show_fps: bool, /// no sliding, shaking or pulsing in the interface; fades stay
    pub reduced_motion: bool, /// look speed through a scope, relative to `sens` like `ads_sens`
    pub scope_sens: f32, /// look speed while building or editing, relative to `sens`
    pub build_sens: f32, /// 0..1, scales every cosmetic camera response (docs/FEEL.md rule 7); recoil is not cosmetic
    pub shake: f32, /// 0.8..1.3, size of the whole interface
    pub ui_scale: f32, /// colours of enemy marks, rarities and the Squall: `pal_input::palette(vision)`
    pub vision: Vision, /// text for important sounds
    pub captions: bool, /// marks around the crosshair showing where shots, steps and lockers are
    pub sound_ring: bool }
impl Default for Settings { fn default() -> Self { Settings { sens: 1.0, ads_sens: 0.7, fov: 80.0, volume: 0.8, music: 0.5, render_scale: 0.67, dynamic_res: true, invert_y: false, turbo_build: true, show_fps: false, reduced_motion: false, scope_sens: 0.7, build_sens: 1.0, shake: 1.0, ui_scale: 1.0, vision: Vision::Normal, captions: false, sound_ring: false } } }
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
    pub watch_kills: u32 }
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
    pub can_swap: bool, /// sRGB of the chosen stake paint
    pub stake: Option<[u8; 3]> }
/// Returned by the UI each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UiAction { Play, OpenSettings, Back, Resume, QuitToMenu, Quit, SetSettings(Settings), SetMarker(Vec2), SwapSlots(u8, u8), DropSlot(u8), NextOutfit(i8), Click, Hover }
impl PartialEq for Settings { fn eq(&self, o: &Self) -> bool { format!("{self:?}") == format!("{o:?}") } }
