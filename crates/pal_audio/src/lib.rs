//! Fully synthesised audio: spatial mixer, SFX, ambience, original music.
//!
//! **Start with** [`Audio`] ([`Audio::event`] and [`Audio::update`]), [`Listener`] (where the ears are), [`Ambient`] (what surrounds them).
//!
//! **Not here:** reading the match: pal_app hands over events and distances. Noises that bots hear are in pal_ai (`sense.rs`).
//!
//! * `sfx` recipes + `music` score are rendered once on background threads into an immutable `bank`.
//! * `Audio` (game thread) turns `GameEvent`s and per-frame state into small `Copy` commands on a wait-free ring.
//! * `engine` mixes in the CoreAudio callback: 80 voices, HRTF-lite panning, distance/air/occlusion filtering, reverb, ducking, limiter.
//!
//! Extras beyond the basic API: [`Audio::event_occluded`] for walls between listener and source, [`Audio::offline`] for silent rendering.
use pal_core::*;
use std::sync::Arc;
use std::time::{Duration, Instant};
pub mod bank;
mod recordings;
pub mod dsp;
pub mod engine;
mod kernel;
pub mod music;
mod out;
pub mod reverb;
pub mod ring;
pub mod sfx;
mod guns;
mod warn;
mod mover;
mod body;
mod emotes;
mod tape;
mod sandbox;
mod distance;
mod air;
mod downs;
mod swim;
mod vehicles;
mod places;
mod lobby;
mod tuner;
pub use tuner::STATIONS;
pub use places::Place;
pub use swim::Swimmer;
pub use vehicles::vehicle_audible;
use dsp::{semis, smooth};
use distance::{across, carry, haze, travel};
use engine::*;
use music::Track;
use sfx::{Sfx, DEFS};
use guns::Kit;
pub use guns::GunVoice;
pub use body::BodySound;
pub use mover::{MoverSound, MoverVoice};

#[derive(Clone, Copy, Debug, Default)]
pub struct Listener { pub pos: Vec3, pub yaw: f32, pub vel: Vec3 }
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum MusicMood { #[default] None, Menu, Drop, Tension, Victory, Defeat }
#[derive(Clone, Debug, Default)]
pub struct Ambient { pub mode: MoveMode, pub altitude: f32, pub in_storm: bool, pub storm_dist: f32, pub transport: Option<Vec3>, pub chests: Vec<Vec3>, /// the one of `chests` that is a bonded locker: its hum lies a fourth lower and is a little stronger
    pub bonded: Option<Vec3>, pub near_water: f32, pub forest: f32, pub indoors: f32, pub low_health: bool }

/// Snapshot of mixer health for a perf overlay.
#[derive(Clone, Copy, Debug, Default)]
pub struct AudioStats { pub callbacks: u64, pub cpu: f32, pub worst_ms: f32, pub voices: u32, pub peak_voices: u32, pub stolen: u32, pub rejected: u32, pub overruns: u32, pub nan_resets: u32, pub dropped_cmds: u32, pub max_limit_db: f32, pub bank_ms: u32, pub music_ms: u32, pub bank_bytes: usize, pub device: bool }

/// Interface sounds for [`Audio::ui_sound`]. One material (dry wood and steel) in the key of the score.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSound { Hover, Press, Confirm, Back, Slot, Toggle, MapOpen, MapClose, Marker, Denied,
    /// End of a match: the place appears, who did it slides in, line `n` of the count lands (0, 1, 2.. rises slightly, the pole's ratchet is part of it),
    /// rank-up `n` within this count (0 = the full 1.2 s answer, 1 and 2 = shorter ones, each higher), the count is finished. All start at once and are short, so jumping to the end needs nothing cancelled.
    RecapPlace, RecapTag, RecapLine(u8), RankUp(u8), RecapDone,
    /// the words of the win land; the player walks into a named place
    WinLine, PlaceName,
    /// Knocked down: the word slams in; 0.96 s later it comes to rest against the fence; a burnt stake breaks (lies after 0.55 s) and so many still stand;
    /// the ring of helping is full, or was broken off; the helped one stands, its letters land within 0.4 s; a team mate goes down
    Down, DownLands, StakeFalls(u8), RingCloses, RingBreaks, BackUp, MateDown }

/// when the bolt goes home, as a share of the reload
const BOLT: f32 = 0.95;
mod ease;
mod steps;
/// how long a crate on the ground calls, seconds
const LANDED_CALLS: f64 = 90.0;
struct Beacon { pos: Vec3, floor: f32, next: f64, until: f64, landed: bool }
/// `secs` is learned from the last complete reload, because rarity changes it and the event does not say
struct Reload { actor: ActorId, item: ItemKind, start: f64, secs: f32, live: bool }
#[derive(Clone, Copy, Default)] struct Trail { pos: Vec3, vel: Vec3, seen: f64, on: bool, lob: bool }
pub struct Audio { cues15: [bool; 2],
    tx: ring::Producer<Cmd>, bank: Arc<bank::Bank>, stats: Arc<Stats>, offline: Option<Box<Engine>>, out: Option<out::Output>,
    rng: math::Rng, clock: f64, last: Instant, l: Listener, right: Vec3, fwd: Vec3, indoors: f32, dropped: u32, ambience: f32,
    last_var: Vec<u8>, burst: Vec<(f64, u8)>,
    mood: MusicMood, sent: [f32; Track::N], resend: f64, turnover: (f32, f32, f32), heat: f32, circles: u32, in_storm: bool,
    ladder: (usize, f64), hit_t: (f64, bool), hurt_t: f64, zap_t: f64, whiz_t: f64, dealt: Vec<(ActorId, f64)>, broke: Vec<(ActorId, f64)>,
    consume: Vec<(ActorId, f64)>, beacons: Vec<Beacon>, trails: [Trail; 6], lockers: [Option<Vec3>; 4], bird: f64, gull: f64, bolt: f64, ship: Option<(Vec3, f64)>, ship_vel: Vec3,
    fight: f32, hush: f32, hushed: bool, reloads: Vec<Reload>, run: (u32, f64), edit_n: usize, deny_t: f64, turn: (f32, f64), slider_t: f64, ui_last: (UiSound, f64), screen: Option<Screen>, reveal: Option<(Vec3, Rarity)>,
    ease: ease::Ease,
    /// whose feet were heard just now: where and when
    crowd: Vec<(Vec3, f64)>,
    /// the player's team: nobody to be afraid of
    friends: Vec<ActorId>,
    last_gun: Vec<(ActorId, ItemKind)>, /// who fired last from where, so that a hit is heard from there
    fired: Vec<(ActorId, Vec3, f64)>, tape: Option<tape::Tape>, stand: Vec<(ItemKind, GunVoice)>, spins: [Option<guns::Spin>; guns::SPINS], skids: [Option<body::Skid>; body::SKIDS], lobs: Vec<warn::Lob>, movers: [Option<mover::Mover>; mover::MOVERS], hoots: Vec<(u32, u16)>, me: ActorId, /// last long answer of the surroundings per shooter: a stream of shots shares them
    answered: Vec<(ActorId, f64)>, /// interface volume, and whether an interface sound is being started
    face: (f32, bool), /// what the player stood on last
    floor: Surface, struck: (Vec3, f64), feet: Option<Vec3>, fleet: vehicles::Fleet, pool: swim::Pool, spots: sandbox::Spots, around: distance::Around, map: places::Map, hall: lobby::Hall, gliders: Vec<(ActorId, u8)>, tuner: tuner::Tuner, /// the player's music setting, 0..1
    music_set: f32, air: air::Air, downs: downs::Downs, /// when somebody else last took a step close by
    prowler: f64, /// players left, if the app says so
    alive: u32, /// 0..1: only music is playing now
    solo: f32, /// furniture debris: since when, how many
    thrown: (f64, Vec3), broken: (f64, u8), /// the tree whose `ObjectDestroyed` comes next
    felled: Option<u32>, /// music for a moving circle even when the mood is quiet
    circle_t: f64, /// the landing cue is playing
    landed_t: f64,
    /// When set, every accepted one-shot is recorded here (tests, tuning).
    pub trace: Option<Vec<Sfx>>,
}
impl Default for Audio { fn default() -> Self { Self::new() } }

// loop slots
const L_WIND: u8 = 0; const L_RUSH: u8 = 1; const L_FLUT: u8 = 2; const L_ROTOR: u8 = 3; const L_SQUALL: u8 = 4; const L_STATIC: u8 = 5; const L_SEA: u8 = 6; const L_LEAF: u8 = 7; const L_BUG: u8 = 8; const L_ROOM: u8 = 9; const L_HEART: u8 = 10; const L_WASH: u8 = 11; const L_BELOW: u8 = 12; const L_LINES: u8 = 13;
const L_LOCKER: u8 = 128; const L_ROCKET: u8 = 140;
const CONSUME_TAG: u32 = 1 << 30; const GUN_TAG: u32 = 1 << 29; const UI_TAG: u32 = 1 << 28; const TREE_TAG: u32 = 1 << 27;
/// D E F# A B D E F# A above C5: the reward key, climbing
const LADDER: [f32; 9] = [2.0, 4.0, 6.0, 9.0, 11.0, 14.0, 16.0, 18.0, 21.0];
/// The storm closes this many times in a full match (pal_sim `STORM_PHASES`). Before the last one the music stops and the world holds its breath.
const FINAL_CIRCLE: u32 = 8;

impl Audio {
    /// Never fails: falls back to silence if there is no output device. Returns immediately; the bank renders on background threads.
    pub fn new() -> Audio {
        let mut a = Self::build(); a.bank.spawn();
        if let Some(e) = a.offline.take() { a.out = <out::Output as out::Speaker>::open(*e) } a
    }
    /// No device. Renders the whole bank before returning; pull samples with [`Audio::render`].
    pub fn offline() -> Audio { let a = Self::build(); a.bank.render_sfx(); a.bank.render_music(); a }
    /// As `offline` but without music (fast tests).
    pub fn offline_sfx() -> Audio { let a = Self::build(); a.bank.render_sfx(); a }
    /// As `offline` (or `offline_sfx` without `music`), but all of them in one process share the rendered clips: for tests that start many times from silence.
    pub fn offline_shared(music: bool) -> Audio {
        static BANK: [std::sync::OnceLock<Arc<bank::Bank>>; 2] = [const { std::sync::OnceLock::new() }; 2];
        Self::build_on(BANK[music as usize].get_or_init(|| { let b = bank::Bank::new(); b.render_sfx(); if music { b.render_music() } Arc::new(b) }).clone())
    }
    fn build() -> Audio { Self::build_on(Arc::new(bank::Bank::new())) }
    fn build_on(bank: Arc<bank::Bank>) -> Audio {
        let (tx, rx) = ring::ring(4096); let stats = Arc::new(Stats::default());
        Audio { cues15: [false;2], tx, offline: Some(Box::new(Engine::new(bank.clone(), rx, stats.clone()))), bank, stats, out: None, rng: math::Rng::new(0x50A1), clock: 0.0, last: Instant::now(), l: Listener::default(), right: Vec3::X, fwd: Vec3::NEG_Z, indoors: 0.0, dropped: 0, ambience: 1.0,
            last_var: vec![0; DEFS.len()], burst: vec![(-1.0, 0); DEFS.len()], mood: MusicMood::None, sent: [0.0; Track::N], resend: 0.0, turnover: (1.0, 1.0, 0.0), heat: 0.0, circles: 0, in_storm: false,
            ladder: (0, -9.0), thrown: (-9.0, Vec3::ZERO), ease: ease::Ease::new(), crowd: vec![], friends: vec![], hit_t: (-9.0, false), hurt_t: -9.0, zap_t: -9.0, whiz_t: -9.0, dealt: vec![], broke: vec![], consume: vec![], beacons: vec![], trails: [Trail::default(); 6], lockers: [None; 4], bird: 1.0, gull: 2.0, bolt: 3.0, ship: None, ship_vel: Vec3::ZERO, fight: 0.0, hush: 0.0, hushed: false, reloads: vec![], run: (0, -9.0), edit_n: 0, deny_t: -9.0, turn: (0.0, -9.0), slider_t: -9.0, ui_last: (UiSound::Hover, -9.0), screen: None, reveal: None, last_gun: vec![], fired: vec![], tape: None, stand: vec![], spins: [None; guns::SPINS], skids: [None; body::SKIDS], lobs: vec![], movers: [None; mover::MOVERS], hoots: vec![], me: 0, answered: vec![], face: (1.0, false), floor: Surface::Grass, struck: (Vec3::ZERO, -9.0), feet: None, fleet: Default::default(), pool: Default::default(), around: Default::default(), map: Default::default(), hall: Default::default(), gliders: vec![], tuner: Default::default(), music_set: 1.0, air: Default::default(), downs: Default::default(), prowler: -9.0, spots: Default::default(), alive: u32::MAX, solo: 0.0, broken: (-9.0, 0), felled: None, circle_t: -9.0, landed_t: -9.0, trace: None }
    }
    /// Offline only: mix interleaved stereo.
    pub fn render(&mut self, out: &mut [f32]) { match &mut self.offline { Some(e) => e.render(out), None => out.fill(0.0) } }
    pub fn bank(&self) -> &bank::Bank { &self.bank }
    pub fn ready(&self) -> bool { self.bank.sfx_ready.load(std::sync::atomic::Ordering::Acquire) }
    pub fn stats(&self) -> AudioStats {
        use std::sync::atomic::Ordering::Relaxed; let s = &self.stats; let fr = s.frames.load(Relaxed).max(1);
        AudioStats { callbacks: s.callbacks.load(Relaxed), cpu: s.ns.load(Relaxed) as f32 * 1e-9 / (fr as f32 / 48_000.0), worst_ms: s.max_ns.load(Relaxed) as f32 * 1e-6, voices: s.voices.load(Relaxed), peak_voices: s.peak_voices.load(Relaxed), stolen: s.stolen.load(Relaxed), rejected: s.rejected.load(Relaxed), overruns: s.overruns.load(Relaxed), nan_resets: s.nan_resets.load(Relaxed),
            dropped_cmds: self.dropped, max_limit_db: s.limited_db.load(Relaxed) as f32 * 0.01, bank_ms: self.bank.sfx_ms.load(Relaxed), music_ms: self.bank.music_ms.load(Relaxed), bank_bytes: self.bank.bytes(), device: self.out.is_some() }
    }
    /// Fade out everything (leaving a match).
    pub fn local_cues(&mut self, opening: bool, boosting: bool) {
        for (i, (active, id, rate)) in [(opening, Sfx::Latch15, 1.0), (boosting, Sfx::Jet15, 1.0)].into_iter().enumerate() {
            if active == self.cues15[i] { continue }
            self.cues15[i] = active;
            let tag = 0x3aff0010 + i as u32;
            if active { self.play(id, Play { tag, rate, ..Play::default() }) }
            else { self.send(Cmd::Stop { tag, secs:0.09 }) }
        }
    }
    pub fn stop_all(&mut self) { self.cues15 = [false;2]; self.send(Cmd::AllOff); self.downs = Default::default(); self.consume.clear(); self.beacons.clear(); self.trails = Default::default(); self.lockers = [None; 4]; self.sent = [0.0; Track::N]; self.mood = MusicMood::None; self.heat = 0.0; self.spins = [None; guns::SPINS]; self.skids = [None; body::SKIDS]; self.lobs.clear(); self.movers = [None; mover::MOVERS]; self.hoots.clear(); self.circles = 0; self.hushed = false; self.reloads.clear(); self.fleet.forget(); self.pool = Default::default(); self.spots = Default::default(); self.around.forget(); self.map.quiet(); self.alive = u32::MAX; self.circle_t = -9.0; self.landed_t = -9.0; }

    /// Level of wind/sea/wildlife beds, 0..1 (default 1).
    pub fn set_ambience(&mut self, k: f32) { self.ambience = if k.is_finite() { k.clamp(0.0, 1.0) } else { 1.0 } }
    fn send(&mut self, c: Cmd) { if !self.tx.push(c) { self.dropped += 1 } }
    /// Low-level trigger with culling, round-robin variation, jitter and burst thinning.
    pub fn play(&mut self, id: Sfx, mut p: Play) {
        let d = id.def(); let i = id as usize; if self.face.1 { if self.face.0 <= 0.0 { return } p.gain *= self.face.0 }
        if let Some(q) = p.pos { if !q.is_finite() { return } let dist = q.distance(self.l.pos); if dist >= d.far { return }
            // outdoor sources are dulled by the walls around an indoor listener
            if d.far > 60.0 && dist > 9.0 { p.occ = p.occ.max(0.38 * self.indoors) } }
        if p.threat == 0.0 { if let Some(q) = p.pos { p.threat = threat(id, q.distance(self.l.pos)) } }
        let b = &mut self.burst[i]; if self.clock - b.0 < 0.03 { b.1 += 1; if b.1 >= 4 { return } p.gain *= 0.82f32.powi(b.1 as i32); p.delay += 90 * b.1 as u32 } else { *b = (self.clock, 0) }
        let n = d.vars.max(1); let v = if n > 1 { (self.last_var[i] + 1 + self.rng.below(n as usize - 1) as u8) % n } else { 0 }; self.last_var[i] = v;
        p.id = id as u16; p.var = v; p.rate = (p.rate * (1.0 + self.rng.range(-d.jit, d.jit))).clamp(0.1, 3.9); p.occ = p.occ.clamp(0.0, 1.0); if !p.gain.is_finite() { return }
        if let Some(t) = &mut self.trace { t.push(id) } self.send(Cmd::Play(p));
    }
    fn at(&mut self, id: Sfx, pos: Vec3, gain: f32) { self.play(id, Play { pos: Some(pos), gain, ..Play::default() }) }
    fn ui(&mut self, id: Sfx, gain: f32) { self.play(id, Play { gain, ..Play::default() }) }
    /// head-locked for the local player, positioned for everyone else
    fn who(&mut self, id: Sfx, mine: bool, pos: Vec3, gain: f32, occ: f32) { self.play(id, Play { pos: (!mine).then_some(pos), gain, occ, ..Play::default() }) }

    /// Interface sound. A press that turns out to be something more specific in the same frame is replaced by it.
    pub fn ui_sound(&mut self, s: UiSound) { self.face.1 = true; self.ui_start(s); self.face.1 = false }
    /// Volume of everything [`Audio::ui_sound`] plays, 0..1 (default 1). Sounds of the fight that are played at the ear, such as hit marks, are not part of it.
    pub fn set_interface(&mut self, k: f32) { self.face.0 = if k.is_finite() { k.clamp(0.0, 1.0) } else { 1.0 } }
    fn ui_start(&mut self, s: UiSound) {
        // a button and the screen change it causes may both ask for the same sound
        if s != UiSound::Hover { if self.ui_last.0 == s && self.clock - self.ui_last.1 < 0.05 { return } self.ui_last = (s, self.clock) }
        if !matches!(s, UiSound::Hover | UiSound::Press) { self.send(Cmd::Stop { tag: UI_TAG, secs: 0.004 }) }
        match s {
            // up the D pentatonic, two lines to a step, so twelve lines stay within an octave
            UiSound::RecapLine(n) => return self.play(Sfx::RecapLine, Play { rate: semis([0.0, 2.0, 4.0, 7.0, 9.0, 12.0][(n as usize / 2).min(5)]), gain: 0.85 + 0.15 * (n as f32 / 11.0).min(1.0), ..Play::default() }),
            // the count holds its breath: music and world step back so the motif is the only tune
            UiSound::RankUp(n) => { self.send(Cmd::Dip { depth: 0.45, secs: if n == 0 { 1.1 } else { 0.7 } }); return self.ui([Sfx::RankUp, Sfx::RankUpAgain, Sfx::RankUpThird][(n as usize).min(2)], 1.0) }
            UiSound::RecapPlace => return self.ui(Sfx::RecapPlace, 1.0), UiSound::RecapTag => return self.ui(Sfx::RecapTag, 1.0), UiSound::RecapDone => return self.ui(Sfx::RecapDone, 1.0), UiSound::WinLine => return self.ui(Sfx::WinLine, 1.0), UiSound::PlaceName => return self.ui(Sfx::PlaceName, 1.0),
            UiSound::Down | UiSound::DownLands | UiSound::StakeFalls(_) | UiSound::RingCloses | UiSound::RingBreaks | UiSound::BackUp | UiSound::MateDown => return self.down_ui(s), _ => {} }
        let (id, delay, tag) = match s { UiSound::Hover => (Sfx::UiHover, 0, 0), UiSound::Press => (Sfx::UiClick, 96, UI_TAG), UiSound::Confirm => (Sfx::UiConfirm, 0, 0), UiSound::Back => (Sfx::UiBack, 0, 0), UiSound::Slot => (Sfx::UiSlot, 0, 0), UiSound::Toggle => (Sfx::UiToggle, 0, 0),
            UiSound::MapOpen => (Sfx::MapOpen, 0, 0), UiSound::MapClose => (Sfx::MapClose, 0, 0), UiSound::Marker => (Sfx::UiMarker, 0, 0), UiSound::Denied => (Sfx::BuildDenied, 0, 0), _ => return };
        self.play(id, Play { delay, tag, ..Play::default() })
    }
    /// The right sound for whatever the UI returned this frame: call it for every `UiAction` instead of sending UiClick / UiHover events.
    pub fn ui_action(&mut self, a: &UiAction) {
        use UiAction::*; match a { Hover => self.ui_sound(UiSound::Hover), Click => self.ui_sound(UiSound::Press), Play => if self.hall.on { self.hall_sound(Sfx::LobbyPlay, 1.0, 0.0) } else { self.ui_sound(UiSound::Confirm) }, Back | Resume | QuitToMenu | Quit => self.ui_sound(UiSound::Back), OpenSettings | FinishesSeen => {} Social(_) | Lobby(_) | Home(_) => self.lobby_action(a),
            Opt(_) | SwapCommission(_) | ToggleFinish(_) => if self.clock - self.slider_t > 0.09 { self.slider_t = self.clock; self.ui_sound(UiSound::Toggle) }
            SetMarker(_) => self.ui_sound(UiSound::Marker), SwapSlots(..) | DropSlot(_) => self.ui_sound(UiSound::Slot), NextOutfit(_) => self.ui_sound(UiSound::Toggle), SetSettings(_) => if self.clock - self.slider_t > 0.09 { self.slider_t = self.clock; self.ui_sound(UiSound::Toggle) } }
    }
    /// Call every frame with the current screen: unfolds and folds the map, the bag and the pause menu when it changes, however it was opened.
    pub fn screen(&mut self, s: Screen) {
        self.hall.loading = s == Screen::Loading; let Some(old) = self.screen.replace(s) else { return }; if old == s { return }
        match (old, s) { (_, Screen::Map) => self.ui_sound(UiSound::MapOpen), (Screen::Map, _) => self.ui_sound(UiSound::MapClose), (Screen::Playing, Screen::Inventory | Screen::Paused) => self.ui_sound(UiSound::Slot), (Screen::Inventory | Screen::Paused, Screen::Playing) => self.ui_sound(UiSound::Back), _ => {} }
    }
    /// How many players are left, every frame: the score changes for the last three. Without it the last circle decides.
    pub fn standing(&mut self, alive: u32) { self.alive = alive }
    /// Best rarity inside a locker or crate, told just before its `ChestOpened` event: picks the reveal chord.
    pub fn chest_rarity(&mut self, pos: Vec3, best: Rarity) { self.reveal = Some((pos, best)) }

    pub fn event(&mut self, e: &GameEvent, local: ActorId) { self.event_occluded(e, local, 0.0) }
    /// `occ` 0 = clear line, 1 = fully behind solid geometry.
    pub fn event_occluded(&mut self, e: &GameEvent, local: ActorId, occ: f32) { self.me = local;
        use GameEvent::*; let me = |a: ActorId| a == local;
        match *e {
            Shot { actor, item, muzzle, .. } => self.shot(item, me(actor), muzzle, occ, actor),
            Tracer { actor, from, to, item } => if !me(actor) && self.clock - self.whiz_t > 0.05 && item.is_gun() {
                let ab = to - from; let len = ab.length(); if len < 3.0 || !len.is_finite() { return }
                let t = ((self.l.pos - from).dot(ab) / (len * len)).clamp(0.0, 1.0); let q = from + ab * t; let d = q.distance(self.l.pos);
                if t * len > 8.0 && d < 5.0 && (len * (1.0 - t) > 1.0 || d > 1.5) { self.whiz_t = self.clock; self.heat = (self.heat + 0.08).min(1.2); self.at(Sfx::BulletWhiz, q, 1.0 - d * 0.12) }
            },
            Impact { pos, surface, .. } => { self.struck = (pos, self.clock); self.play(impact(surface), Play { pos: Some(pos), occ, ..Play::default() }) }
            Damage { target, by, amount, head, shield, .. } => {
                if me(target) {
                    if by.is_some() { self.heat = (self.heat + 0.25).min(1.2) }
                    if self.clock - self.hurt_t > 0.045 { self.hurt_t = self.clock; let g = (0.6 + amount / 70.0).clamp(0.5, 1.25) * if by.is_some() { 1.0 } else { 0.55 }; 
                        // from where the shot came: left or right by level, from behind duller
                        let c = self.clock; let from = by.and_then(|b| self.fired.iter().find(|f| f.0 == b && c - f.2 < 3.0)).map(|f| (f.1 - self.l.pos).with_y(0.0).normalize_or_zero()).unwrap_or(Vec3::ZERO);
                        let lp = if from.dot(self.fwd) < -0.35 { 2600.0 } else { 20_000.0 }; self.play(if shield { Sfx::HurtShield } else { Sfx::HurtFlesh }, Play { gain: g, pan: 0.75 * from.dot(self.right), lp, ..Play::default() }) }
                } else if by.is_some_and(me) {
                    self.heat = (self.heat + 0.12).min(1.2);
                    self.dealt.retain(|x| x.0 != target); self.dealt.push((target, self.clock)); if self.dealt.len() > 32 { self.dealt.remove(0); }
                    let fresh = self.clock - self.hit_t.0 > 0.05;
                    if fresh || (head && !self.hit_t.1) { self.hit_t = (self.clock, head); let g = (0.85 + amount / 250.0).min(1.2); self.ui(if head { Sfx::HitHead } else if shield { Sfx::HitShield } else { Sfx::HitBody }, g) }
                    let c = self.clock; if let Some(i) = self.broke.iter().position(|b| b.0 == target && c - b.1 < 0.1) { self.broke.swap_remove(i); self.ui(Sfx::ShieldBroke, 1.0) }
                }
            }
            ShieldBreak { actor, pos } => {
                let c = self.clock; self.broke.retain(|b| c - b.1 < 0.2);
                if me(actor) { self.ui(Sfx::ShieldLost, 1.0); self.send(Cmd::Dip { depth: 0.9, secs: 0.3 }) } else if self.dealt.iter().any(|d| d.0 == actor && c - d.1 < 0.1) { self.ui(Sfx::ShieldBroke, 1.0) }
                else { self.broke.push((actor, c)); self.play(Sfx::ImpactShield, Play { pos: Some(pos), gain: 1.3, rate: 0.7, occ, ..Play::default() }) }
            }
            Down { actor, by, pos, .. } => self.goes_down(actor, by, pos, local, occ), ReviveStarted { actor, by } => self.helps(actor, by), ReviveStopped { actor } => self.helped(actor), Revived { actor, by, pos } => self.stands_up(actor, by, pos, local, occ),
            Eliminated { actor, by, pos, .. } => {
                self.send(Cmd::Stop { tag: CONSUME_TAG | actor, secs: 0.05 }); self.send(Cmd::Stop { tag: GUN_TAG | actor, secs: 0.03 }); self.drop_gun(actor); self.out_of_it(actor);
                if me(actor) { self.ui(Sfx::SelfDown, 1.0); self.send(Cmd::Dip { depth: 1.0, secs: 1.6 }) } else { self.play(Sfx::OtherDown, Play { pos: Some(pos), occ, ..Play::default() }); if by.is_some_and(me) { self.ui(Sfx::ElimCue, 1.0) } }
            }
            Swing { actor, pos } => { self.end_consume(actor); self.who(Sfx::Swing, me(actor), pos, 1.0, occ) }
            HarvestHit { actor, pos, surface, res, crit, .. } => {
                let m = me(actor); let id = match res { Resource::Wood => Sfx::HarvestWood, Resource::Brick => Sfx::HarvestStone, Resource::Metal => Sfx::HarvestMetal };
                self.who(id, m, pos, if crit { 1.1 } else { 0.95 }, occ);
                if surface == Surface::Foliage || (res == Resource::Wood && surface != Surface::Wood) { self.who(Sfx::ImpactLeaf, m, pos, 1.0, occ) }
                if m { if crit {
                    let k = if self.clock - self.ladder.1 < 2.6 { let n = self.ladder.0 + 1; if n >= LADDER.len() { LADDER.len() - 2 } else { n } } else { 0 }; self.ladder = (k, self.clock);
                    let id = match res { Resource::Wood => Sfx::WeakWood, Resource::Brick => Sfx::WeakStone, Resource::Metal => Sfx::WeakMetal };
                    self.play(id, Play { rate: semis(LADDER[k]), gain: 0.9 + 0.03 * k as f32, delay: 480, ..Play::default() })
                } else if self.clock - self.ladder.1 > 1.2 { self.ladder = (0, -9.0) } }
            }
            // a tree that falls has its own four sounds
            ObjectDestroyed { object, .. } if self.felled == Some(object) => self.felled = None,
            ObjectDestroyed { object, pos, half, surface } => {
                self.map.destroyed(object);
                let big = (half.length() / 3.0).clamp(0.3, 2.0); use Surface::*;
                let id = match surface { Wood | Foliage | Grass if half.y > 2.0 => Sfx::BreakTree, Rock | Brick | Concrete => Sfx::BreakStone, Metal => Sfx::BreakMetal, Glass => Sfx::BreakGlass, _ => Sfx::BreakWood };
                self.play(id, Play { pos: Some(pos), gain: 0.75 + 0.2 * big, rate: 1.12 - 0.12 * big, occ, ..Play::default() })
            }
            PiecePlaced { actor, kind, res, pos, .. } => {
                self.end_consume(actor); let id = match res { Resource::Wood => Sfx::PlaceWood, Resource::Brick => Sfx::PlaceBrick, Resource::Metal => Sfx::PlaceMetal };
                let rate = match kind { PieceKind::Wall => 1.0, PieceKind::Floor => 0.93, PieceKind::Ramp => 1.07, PieceKind::Pyramid => 1.14 };
                // a fast run of pieces settles downwards, like planks landing on a growing stack
                let mut k = 1.0; let m = me(actor); if m { self.run = (if self.clock - self.run.1 < 0.3 { self.run.0 + 1 } else { 0 }, self.clock); k = 1.0 - 0.011 * self.run.0.min(9) as f32 }
                self.play(id, Play { pos: Some(pos), rate: rate * k, threat: if m { -1.0 } else { 0.0 }, occ, gain: if m { 1.0 } else { 0.78 }, ..Play::default() })
            }
            // bullets already made an Impact here this tick; blasts did not
            PieceHit { pos, res, .. } => if self.clock - self.struck.1 > 0.02 || self.struck.0.distance_squared(pos) > 0.1 { let id = match res { Resource::Wood => Sfx::ImpactWood, Resource::Brick => Sfx::ImpactBrick, Resource::Metal => Sfx::ImpactMetal }; self.play(id, Play { pos: Some(pos), gain: 1.1, rate: 0.8, occ, ..Play::default() }) }
            PieceDestroyed { res, pos, .. } => { let id = match res { Resource::Wood => Sfx::BreakWood, Resource::Brick => Sfx::BreakStone, Resource::Metal => Sfx::BreakMetal }; self.play(id, Play { pos: Some(pos), gain: 0.9, rate: 1.06, occ, ..Play::default() }) }
            EditStart { actor } => if me(actor) { self.edit_n = 0; self.ui(Sfx::EditStart, 1.0) },
            EditSelect { actor } => if me(actor) { let r = semis([0.0, 2.0, 4.0, 7.0, 9.0, 12.0][self.edit_n.min(5)]); self.edit_n += 1; self.play(Sfx::EditTick, Play { rate: r, ..Play::default() }) },
            EditConfirm { actor, pos } => self.who(Sfx::EditConfirm, me(actor), pos, 1.0, occ),
            BuildDenied { actor } => if me(actor) && self.clock - self.deny_t > 0.25 { self.deny_t = self.clock; self.ui(Sfx::BuildDenied, 1.0) },
            Footstep { actor, pos, surface, loud } => {
                if me(actor) { self.feet = Some(pos); self.floor = surface }
                if self.crawls(actor, pos, me(actor), occ) { return }
                let Some(id) = (if surface == Surface::Water { self.wade_step(actor) } else { Some(step(surface)) }) else { return }; let loud = loud.clamp(0.0, 1.5);
                if me(actor) { let pan = if self.rng.chance(0.5) { 0.08 } else { -0.08 }; let give_way = if self.clock - self.prowler < 0.6 { 0.5 } else { 1.0 }; self.play(id, Play { gain: own_step(loud) * give_way, pan, ..Play::default() }) } else if self.friends.contains(&actor) { self.friend_foot(id, pos, loud, occ) } else { if pos.distance(self.l.pos) < 35.0 { self.prowler = self.clock } self.foot(id, pos, loud, occ) }
            }
            Jump { actor, pos } => { let m = me(actor); if m { self.feet = Some(pos) } self.who(Sfx::JumpOff, m, pos, if m { 0.7 } else { 1.0 }, occ) }
            Land { actor, pos, speed, surface: Surface::Water } => { if me(actor) { self.feet = Some(pos) } self.fell_in(actor, me(actor), pos, speed, false, occ) }
            Land { actor, pos, speed, surface } => {
                let hard = smooth(6.0, 17.0, speed); let m = me(actor); if m { self.feet = Some(pos); self.floor = surface } let k = if m { 0.45 } else { 1.0 };
                if hard > 0.45 { self.who(Sfx::LandHard, m, pos, k * (0.6 + 0.5 * hard + 0.55 * smooth(17.0, 30.0, speed)), occ) } else if m { let down = if self.from_glide() { 1.6 } else { 1.0 }; self.ui(Sfx::LandSoft, k * (0.7 + hard) * down) } else if self.friends.contains(&actor) { self.friend_foot(Sfx::LandSoft, pos, 0.8 + hard, occ) } else { self.foot(Sfx::LandSoft, pos, 0.8 + hard, occ) }
                if m { self.ui(step(surface), 0.28) } else if self.friends.contains(&actor) { self.friend_foot(step(surface), pos, 1.0, occ) } else { self.foot(step(surface), pos, 1.0, occ) }
            }
            ReloadStart { actor, item, pos } => { self.end_consume(actor); let m = me(actor);
                if let Some((id, usual)) = self.kit(item).and_then(|k| k.mag) {
                    self.tagged(id[0], actor, m, pos, occ, 0, 1.0);
                    // three beats: out now, in at 85 % of the reload, bolt at 95 %, so that nothing is heard after the gun is ready
                    let c = self.clock; let i = self.reloads.iter().position(|r| r.actor == actor && r.item == item).unwrap_or_else(|| { if self.reloads.len() >= 64 { self.reloads.remove(0); } self.reloads.push(Reload { actor, item, start: c, secs: usual, live: true }); self.reloads.len() - 1 });
                    let r = &mut self.reloads[i]; r.start = c; r.live = true; let (at, bolt) = (((r.secs * 0.85 - 0.062).max(0.3) * 48_000.0) as u32, (r.secs * BOLT * 48_000.0) as u32);
                    self.tagged(id[1], actor, m, pos, occ, at, 1.0); self.tagged(id[2], actor, m, pos, occ, bolt, 1.0);
                    if let (true, Some(Kit { cases_wait: true, case: Some(c), .. })) = (m, self.kit(item)) { self.cases_fall(c) }
                } else { self.holds(actor, item); self.who(self.rounds(actor)[0], m, pos, 0.8, occ) } }
            ReloadShell { actor, pos } => self.tagged(self.rounds(actor)[1], actor, me(actor), pos, occ, 0, 1.0),
            ReloadEnd { actor, item, pos } => match self.kit(item).and_then(|k| k.mag) {
                Some((id, _)) => { let c = self.clock; let mut early = true; if let Some(r) = self.reloads.iter_mut().find(|r| r.actor == actor && r.item == item) { let d = (c - r.start) as f32; early = !r.live || d < r.secs * BOLT; if r.live && (0.7..4.0).contains(&d) { r.secs = d } r.live = false } if early { self.send(Cmd::Stop { tag: GUN_TAG | actor, secs: 0.02 }); self.tagged(id[2], actor, me(actor), pos, occ, 0, 1.0) } }
                None => self.tagged(self.kit(item).map_or(Sfx::PumpRack, |k| k.rounds[2]), actor, me(actor), pos, occ, 0, if item == ItemKind::TacShotgun { 1.18 } else { 1.0 }) },
            PumpAction { actor, pos } => if self.last_gun.contains(&(actor, ItemKind::Sniper)) { self.tagged(Sfx::BoltCycle, actor, me(actor), pos, occ, 0, 1.0) } else { self.tagged(Sfx::PumpRack, actor, me(actor), pos, occ, 0, 1.0); if me(actor) { self.play(Sfx::ShellHull, Play { delay: 24_000, pan: 0.35, ..Play::default() }) } }
            DryFire { actor } => if me(actor) { let id = self.last_gun.iter().find(|g| g.0 == actor).and_then(|g| self.kit(g.1)).map_or(Sfx::DryFire, |k| k.dry); self.ui(id, 1.0) },
            Swap { actor, item, pos } => {
                self.end_consume(actor); self.drop_gun(actor); self.send(Cmd::Stop { tag: GUN_TAG | actor, secs: 0.04 });
                for r in self.reloads.iter_mut().filter(|r| r.actor == actor) { r.live = false }
                let kit = self.kit(item); if kit.is_some() { self.holds(actor, item) } let id = match (item, kit) { (_, Some(k)) => k.draw, (ItemKind::Pickaxe, _) => Sfx::DrawPick, (ItemKind::BuildPlan, _) => Sfx::DrawPlan, _ => Sfx::SwapSoft };
                self.who(id, me(actor), pos, 1.0, occ)
            }
            Pickup { actor, item, rarity, pos } => {
                let id = if !me(actor) { Sfx::PickAmmo } else if matches!(item, ItemKind::Wood | ItemKind::Brick | ItemKind::Metal) { Sfx::PickRes } else if item.is_ammo_or_res() { Sfx::PickAmmo } else { [Sfx::PickCommon, Sfx::PickUncommon, Sfx::PickRare, Sfx::PickEpic, Sfx::PickLegendary][rarity as usize] };
                self.who(id, me(actor), pos, 1.0, occ)
            }
            Dropped { pos } => self.play(Sfx::Dropped, Play { pos: Some(pos), occ, ..Play::default() }),
            // something good lies in it: its tune is heard as the lid comes up, before it can be picked up
            Opened { actor, best, .. } if me(actor) && best >= Rarity::Rare => {
                let id = match best { Rarity::Legendary => Sfx::PickLegendary, Rarity::Epic => Sfx::PickEpic, _ => Sfx::PickRare };
                self.play(id, Play { gain: 0.7, rate: semis(-5.0), delay: 14_400, ..Play::default() });
            }
            ChestOpened { pos } => { self.beacons.retain(|b| b.pos.distance(pos) > 5.0); self.play(Sfx::LockerOpen, Play { pos: Some(pos), occ, ..Play::default() });
                let best = self.reveal.take().filter(|r| r.0.distance_squared(pos) < 1.0).map_or(1, |r| r.1 as usize); let id = [Sfx::RevealCommon, Sfx::RevealUncommon, Sfx::RevealRare, Sfx::RevealEpic, Sfx::RevealLegendary][best.min(4)];
                self.play(id, Play { pos: Some(pos), delay: 11_500, occ, ..Play::default() }) }
            SupplySpawned { pos } => { let g = 1.0; self.at(Sfx::SupplyCall, pos, g); if self.beacons.len() < 6 { self.beacons.push(Beacon { pos, floor: pos.y - 110.0, next: self.clock + 2.0, until: self.clock + 120.0, landed: false }) } }
            SupplyLanded { pos } => {
                self.at(Sfx::SupplyThud, pos, 1.0); let c = self.clock;
                let near = self.beacons.iter_mut().filter(|b| !b.landed).min_by(|a, b| a.pos.distance_squared(pos).total_cmp(&b.pos.distance_squared(pos)));
                if let Some(b) = near { *b = Beacon { pos, floor: pos.y, next: c + 1.5, until: c + LANDED_CALLS, landed: true } } else { self.beacons.push(Beacon { pos, floor: pos.y, next: c + 1.5, until: c + LANDED_CALLS, landed: true }) }
            }
            Explosion { pos, radius } => {
                let charge = self.lob_gone(pos);
                let d = pos.distance(self.l.pos); let delay = travel(d); if d < 40.0 { self.heat = (self.heat + 0.3).min(1.2) }
                let size = (radius / 5.0).clamp(0.6, 1.5); let rate = 1.08 - 0.08 * size; let nr = 1.0 - smooth(60.0, 200.0, d);
                if nr > 0.02 { self.play(if charge { Sfx::ChargeBurst } else { Sfx::Explosion }, Play { pos: Some(pos), gain: nr, rate, delay, occ: occ * 0.6, ..Play::default() }); self.play(Sfx::Debris, Play { pos: Some(pos), delay: delay + 16_000, occ, ..Play::default() }) }
                let fr = smooth(40.0, 150.0, d); let (fr, rate) = if charge { (fr * 0.63, rate * 1.12) } else { (fr, rate) }; if fr > 0.02 { self.play(Sfx::ExplosionFar, Play { pos: Some(pos), gain: fr, rate, delay, occ: occ * 0.5, ..Play::default() }) }
            }
            ProjectileTrail { pos, vel } => {
                // rockets fly fast and straight; anything slower is a lobbed grenade: no motor
                let slow = vel.length() < 34.0 || self.is_charge(pos); if slow { self.lob_seen(pos, vel) }
                let c = self.clock; let i = self.trails.iter().position(|t| t.on && (t.pos + t.vel * (c - t.seen) as f32).distance(pos) < 8.0).or_else(|| self.trails.iter().position(|t| !t.on));
                if let Some(i) = i { let t = self.trails[i]; let lob = if t.on { t.lob } else { slow };
                    self.trails[i] = Trail { pos, vel, seen: c, on: true, lob } }
            }
            GrenadeThrown { actor, pos, vel } => { self.who(Sfx::Throw, me(actor), pos, 1.0, occ); self.lob(actor, pos, vel) }
            ConsumeCancelled { actor, .. } => self.end_consume(actor),
            GrenadeBounce { pos } => { self.lob_seen(pos, Vec3::ZERO); if self.is_charge(pos) { self.charge_bounce(pos, Surface::Dirt, 8.0, occ) } else { self.play(Sfx::GrenadeBounce, Play { pos: Some(pos), occ, ..Play::default() }) } }
            ConsumeStart { actor, item, pos } => {
                self.end_consume(actor); let (id, rate) = match item { ItemKind::Medkit => (Sfx::LoopMedkit, 1.0), ItemKind::ShieldSmall => (Sfx::LoopCharge, 2.0), ItemKind::ShieldBig => (Sfx::LoopCharge, 0.8), _ => (Sfx::LoopWrap, 1.0) };
                self.play(id, Play { pos: (!me(actor)).then_some(pos), rate, occ, tag: CONSUME_TAG | actor, ..Play::default() }); self.consume.push((actor, self.clock + 14.0))
            }
            ConsumeEnd { actor, item, pos } => { self.end_consume(actor); let sh = matches!(item, ItemKind::ShieldSmall | ItemKind::ShieldBig); self.play(if sh { Sfx::ConsumeDoneSh } else { Sfx::ConsumeDoneHp }, Play { pos: (!me(actor)).then_some(pos), rate: if item == ItemKind::ShieldSmall { 1.12 } else { 1.0 }, gain: if me(actor) { 1.0 } else { 0.6 }, occ, ..Play::default() }) }
            TransportStart => { self.circle_t = -9.0; self.circles = 0; self.hushed = false; self.heat = 0.0; // The ship's cached position can still be on the Slipway at the switch.
                // Everyone hears this announcement from inside the cabin.
                self.play(Sfx::TransportHorn, Play::default()) }
            TransportJump { actor, pos } => self.who(Sfx::HatchJump, me(actor), pos, if me(actor) { 1.0 } else { 0.7 }, occ),
            GliderOpen { actor, .. } if me(actor) => self.canopy(actor), GliderOpen { actor, pos } => self.unfold(actor, Some(pos), 0.8, 0.65, 1.0, occ),
            GliderClose { actor, pos } => self.who(Sfx::GliderClose, me(actor), pos, 1.0, occ),
            StormWarning { secs } => { self.circle_t = self.clock + secs.clamp(0.0, 60.0) as f64 + 5.0; if self.circles + 1 >= FINAL_CIRCLE { self.hushed = true } self.ui(Sfx::StormWarn, 1.0) }
            StormMoving => { self.circle_t = self.clock + 32.0; self.circles += 1; self.hushed = false; self.ui(Sfx::StormMove, 1.0) }
            StormDamage { actor } => if me(actor) && self.clock - self.zap_t > 0.25 { self.zap_t = self.clock; self.ui(Sfx::StormZap, 1.0) },
            MatchWon { .. } | MatchLost { .. } => { self.beacons.clear(); self.heat = 0.0 } // stings come from MusicMood
            Living(LivingEvent::SearchStart { what, actor, pos, .. }) => { let m = me(actor); self.play(store(what)[0], Play { pos: Some(pos), gain: if m { 0.42 } else { 1.0 }, occ, tag: CONSUME_TAG | actor, threat: if m { -1.0 } else { 0.0 }, ..Play::default() }) }
            Living(LivingEvent::SearchDone { what, actor, pos, .. }) => { self.send(Cmd::Stop { tag: CONSUME_TAG | actor, secs: 0.05 }); let m = me(actor); self.play(store(what)[1], Play { pos: Some(pos), gain: if m { 0.85 } else { 1.0 }, occ, threat: if m { -1.0 } else { 0.0 }, ..Play::default() }) }
            Living(LivingEvent::TreeCrack { object, pos, height, .. }) => { self.felled = Some(object); self.play(Sfx::TreeCrack, Play { pos: Some(pos), rate: tall(height), occ, ..Play::default() }) }
            Living(LivingEvent::TreeFall { object, pos, height, .. }) => { self.play(Sfx::TreeFall, Play { pos: Some(pos), rate: tall(height), tag: TREE_TAG | (object & (TREE_TAG - 1)), occ: occ * 0.6, ..Play::default() }) }
            Living(LivingEvent::TreeDown { object, from, to, speed, surface, leaf, .. }) => { self.send(Cmd::Stop { tag: TREE_TAG | (object & (TREE_TAG - 1)), secs: 0.12 }); let (mid, g) = (from.lerp(to, 0.6), blow(speed)); let delay = travel(mid.distance(self.l.pos)); let rate = tall(from.distance(to));
                self.play(Sfx::TreeLand, Play { pos: Some(mid), delay, gain: g, rate: rate * if matches!(surface, Surface::Rock | Surface::Brick | Surface::Concrete | Surface::Wood | Surface::Metal) { 1.12 } else { 1.0 }, occ: occ * 0.7, ..Play::default() }); if surface == Surface::Water { self.play(Sfx::Plunge, Play { pos: Some(to), delay, gain: g, occ, ..Play::default() }) }
                if leaf.is_some() { self.play(Sfx::TreeCrown, Play { pos: Some(to), delay, gain: g, rate, occ, ..Play::default() }) } }
            Living(LivingEvent::TreeBreak { from, to, .. }) => self.play(Sfx::TreeLogs, Play { pos: Some(from.lerp(to, 0.4)), rate: tall(from.distance(to)), occ, ..Play::default() }),
            // one grenade empties a room in one tick: four kinds of debris are plenty, and the crack of each piece is there anyway
            Living(LivingEvent::Broke { what, pos, half, .. }) => { if self.clock - self.broken.0 > 0.10 { self.broken = (self.clock, 0) } if self.broken.1 < 4 && pos.distance(self.l.pos) < 60.0 { self.broken.1 += 1; let size = half.x.abs().max(half.y.abs()).max(half.z.abs()); let big = if size.is_finite() { size.clamp(0.2, 1.6) } else { 0.6 }; let delay = 1400 + 900 * self.broken.1 as u32; self.play(debris(what), Play { pos: Some(pos), delay, gain: 0.7 + 0.25 * big, rate: 1.12 - 0.13 * big, occ, ..Play::default() }) } }
            Living(LivingEvent::MoverStart { object, what, pos, .. }) => if pos.is_finite() { self.mover_start(object, what.into(), pos) },
            Living(LivingEvent::MoverHold { object, what, pos }) => if pos.is_finite() { self.mover_hold(object, what.into(), pos) },
            Living(LivingEvent::MoverRest { object, what, pos, .. }) => if pos.is_finite() { self.mover_rest(object, what.into(), pos) },
            Living(LivingEvent::BellRung { pos, count, .. }) => self.bell(pos, count),
            Living(LivingEvent::BirdsUp { pos, count, kind, .. }) => { if !pos.is_finite() || count == 0 { return } let g = (count as f32 / 6.0).clamp(0.4, 1.1).sqrt(); let (wing, call) = if kind == BirdKind::Sparrow { (Sfx::SmallWings, Sfx::SparrowChirp) } else { (Sfx::GullWings, Sfx::CrowCaw) };
                self.play(wing, Play { pos: Some(pos), gain: g * 0.8, occ, ..Play::default() }); for k in 0..2u32 { let p = pos + vec3(self.rng.range(-3.0, 3.0), 2.0, self.rng.range(-3.0, 3.0)); self.play(call, Play { pos: Some(p), delay: 3_000 + k * 21_000, gain: g, occ, ..Play::default() }) } }
            Living(LivingEvent::GullsUp { pos, count, .. }) => { if !pos.is_finite() || count == 0 { return } let g = (count as f32 / 7.0).clamp(0.35, 1.3).sqrt(); self.play(Sfx::GullWings, Play { pos: Some(pos), gain: g, occ, ..Play::default() }); for k in 0..count.div_ceil(3).min(3) as u32 { let p = pos + vec3(self.rng.range(-3.0, 3.0), 2.0, self.rng.range(-3.0, 3.0)); self.play(Sfx::GullCry, Play { pos: Some(p), delay: 5_000 + k * 14_000, gain: g, occ, ..Play::default() }) } }
            Living(LivingEvent::BirdHit { pos, .. }) => if pos.is_finite() { self.play(Sfx::FeatherPuff, Play { pos: Some(pos), occ, ..Play::default() }) },
            Living(e) if loose(&e).is_some() => if let Some((id, pos, gain)) = loose(&e) { if pos.is_finite() { if matches!(e, LivingEvent::LampOut { .. }) { self.map.mute(pos) } self.play(id, Play { pos: Some(pos), gain, occ, ..Play::default() }) } },
            Living(e) => if let Some((id, pos, actor, gain, rate)) = door(&e) { let m = actor == Some(local); self.play(id, Play { pos: Some(pos), gain: gain * if m { 0.75 } else { 1.0 }, rate, occ, threat: if m { -1.0 } else { 0.0 }, ..Play::default() }) },
            Spin { actor, pos, up, .. } => self.spin(actor, pos, up, local), Shockwave { pos, radius } => self.shockwave(pos, radius),
            Vehicle(v) => self.vehicle_event(v, local, occ), Sandbox(s) => self.sandbox_event(s, local, occ), Water(w) => self.water_event(&w, local, occ),
            UiClick => self.ui_sound(UiSound::Press), UiHover => self.ui_sound(UiSound::Hover),
            // new events may land in pal_core before this crate gives them a sound
            #[allow(unreachable_patterns)] _ => {}
        }
    }
    fn end_consume(&mut self, a: ActorId) { if let Some(i) = self.consume.iter().position(|c| c.0 == a) { self.consume.swap_remove(i); self.send(Cmd::Stop { tag: CONSUME_TAG | a, secs: 0.08 }) } }
    fn tagged(&mut self, id: Sfx, actor: ActorId, mine: bool, pos: Vec3, occ: f32, delay: u32, rate: f32) { self.play(id, Play { pos: (!mine).then_some(pos), occ, delay, rate, tag: GUN_TAG | actor, ..Play::default() }) }
    /// Other people's steps: floors above lose their weight, floors below lose their edge, so height reads at once.
    fn foot(&mut self, id: Sfx, pos: Vec3, loud: f32, occ: f32) {
        let d = pos.distance(self.l.pos); let sneak = sneak(loud, d); let room = self.crowding(pos, d); let gain = step_gain(loud) * steps::range(loud, d) * (1.0 + 0.30 * sneak) * room;
        // compare with the player's own feet; the listener is a camera that swings up and down
        let floor = self.feet.filter(|f| f.distance(self.l.pos) < 7.5).map_or(self.l.pos.y - 1.7, |f| f.y); let dy = pos.y - floor; let above = smooth(1.8, 3.6, dy); let below = smooth(1.8, 3.6, -dy);
        let lp = (20_000.0 * (850.0f32 / 20_000.0).powf(below)).min(steps::highs(d)); self.play(id, Play { pos: Some(pos), gain: gain * steps::reach(d) * (1.0 + 0.35 * above + 0.5 * below), hp: 520.0 * above, lp, occ: occ * STEP_WALL, threat: threat(id, d) * (1.0 + 2.2 * sneak) * room, ..Play::default() })
    }
    /// Who is in the player's team, without the player. Every frame does no harm; without this call everybody is a stranger.
    pub fn mates(&mut self, team: impl IntoIterator<Item = ActorId>) {
        self.friends.clear();
        self.friends.extend(team.into_iter().take(8));
    }
    /// A friend's feet: there when he walks beside the player, and never to be taken for an enemy's.
    fn friend_foot(&mut self, id: Sfx, pos: Vec3, loud: f32, occ: f32) {
        self.play(id, Play { pos: Some(pos), gain: 0.55 * step_gain(loud), occ: occ * STEP_WALL, ..Play::default() });
    }
    /// The three nearest pairs of feet are always heard in full. Whoever walks behind them steps back, so that
    /// twenty people in the last circle are three enemies and a murmur, and not a drum roll.
    fn crowding(&mut self, pos: Vec3, d: f32) -> f32 {
        const ROOM: [f32; 8] = [1.0, 1.0, 1.0, 0.5, 0.32, 0.22, 0.14, 0.09];
        const MEMORY: f64 = 0.8;
        /// the same person one step later: a sprinter covers 2.7 m
        const STRIDE: f32 = 3.0;
        if !pos.is_finite() { return 1.0 }
        let now = self.clock;
        if let Some(i) = self.crowd.iter().enumerate().filter(|(_, c)| c.0.distance(pos) < STRIDE).min_by(|a, b| a.1.0.distance(pos).total_cmp(&b.1.0.distance(pos))).map(|(i, _)| i) { self.crowd.swap_remove(i); }
        self.crowd.retain(|c| now - c.1 < MEMORY);
        let nearer = self.crowd.iter().filter(|c| c.0.distance(self.l.pos) < d).count();
        if self.crowd.len() < 64 { self.crowd.push((pos, now)) }
        ROOM[nearer.min(ROOM.len() - 1)]
    }
    fn holds(&mut self, actor: ActorId, item: ItemKind) { match self.last_gun.iter_mut().find(|g| g.0 == actor) { Some(g) => g.1 = item, None => { if self.last_gun.len() >= 128 { self.last_gun.remove(0); } self.last_gun.push((actor, item)) } } }
    /// opening, one round, ready: for guns that are loaded one by one
    fn rounds(&self, actor: ActorId) -> [Sfx; 3] { self.last_gun.iter().find(|g| g.0 == actor).and_then(|g| self.kit(g.1)).map_or([Sfx::SwapSoft, Sfx::ShellInsert, Sfx::PumpRack], |k| k.rounds) }
    fn shot(&mut self, item: ItemKind, mine: bool, pos: Vec3, occ: f32, actor: ActorId) {
        let c = self.clock; match self.fired.iter_mut().find(|f| f.0 == actor) { Some(f) => *f = (actor, pos, c), None => { if self.fired.len() >= 128 { self.fired.remove(0); } self.fired.push((actor, pos, c)) } }
        self.end_consume(actor); self.holds(actor, item); let Some(Kit { near, tail, far, case, cases_wait, lobs, .. }) = self.kit(item) else { return }; if lobs { self.lob_charge(actor, pos, Vec3::ZERO) }
        // shooting ends a reload: its remaining beats must not play
        if let Some(r) = self.reloads.iter_mut().find(|r| r.actor == actor && r.live) { r.live = false; self.send(Cmd::Stop { tag: GUN_TAG | actor, secs: 0.03 }) }
        let mut out = 1.0 - 0.9 * self.indoors; for s in self.spins.iter_mut().flatten() { if s.actor == actor { s.pos = pos } }
        // 16 shots a second share their echoes and their brass
        let c = self.clock; let fresh = match self.answered.iter_mut().find(|a| a.0 == actor) { Some(a) if c - a.1 < 0.085 => false, Some(a) => { a.1 = c; true } None => { if self.answered.len() >= 128 { self.answered.remove(0); } self.answered.push((actor, c)); true } }; if !fresh { out = 0.0 }
        if mine {
            self.heat = (self.heat + 0.05).min(1.2); self.ui(near, 1.0);
            // two different tails left and right open the image around the player
            self.play(tail, Play { gain: 0.72 * out, pan: -0.75, ..Play::default() }); self.play(tail, Play { gain: 0.85 * out, pan: 0.75, ..Play::default() });
            // the case comes down where the player stands
            if let (Some(c), true, false) = (case, fresh, cases_wait) { let delay = 48 * self.rng.range(420.0, 560.0) as u32; let id = c[!self.hard_floor() as usize]; self.play(id, Play { delay, pan: 0.45, ..Play::default() }) }
        } else {
            let d = pos.distance(self.l.pos); if d < 30.0 { self.heat = (self.heat + 0.04).min(1.2) } let delay = travel(d);
            let (n, f) = near_far(d); if n > 0.02 { self.play(near, Play { pos: Some(pos), gain: n * across(d), delay, occ: occ * SHOT_WALL, ..Play::default() }) }
            if f > 0.02 { self.far_shot(far, pos, f, occ, actor) }
            self.play(tail, Play { pos: Some(pos), gain: 0.9 * out, delay: delay + 500, occ: occ * 0.4, lp: haze(d), ..Play::default() });
        }
    }

    /// Per frame: loops (wind by speed/altitude, glider, transport engine at pos, storm by distance, chest hum positions), volumes, music.
    pub fn update(&mut self, l: &Listener, s: &Settings, mood: MusicMood, amb: &Ambient) { if let Some(dt) = self.taped() { self.update_dt(dt, l, s, mood, amb); return self.roll() } let dt = self.last.elapsed().min(Duration::from_millis(250)).as_secs_f32(); self.last = Instant::now(); self.update_dt(dt, l, s, mood, amb) }
    /// Same with an explicit time step (deterministic tests).
    pub fn update_dt(&mut self, dt: f32, l: &Listener, s: &Settings, mood: MusicMood, amb: &Ambient) {
        let fin = |x: f32| if x.is_finite() { x } else { 0.0 };
        self.clock += dt as f64; let c = self.clock;
        if l.pos.is_finite() && l.yaw.is_finite() { self.l = Listener { pos: l.pos, yaw: l.yaw, vel: if l.vel.is_finite() { l.vel } else { Vec3::ZERO } } }
        let (sy, cy) = self.l.yaw.sin_cos(); self.right = vec3(cy, 0.0, -sy); self.fwd = vec3(-sy, 0.0, -cy);
        self.indoors = fin(amb.indoors).clamp(0.0, 1.0); self.in_storm = amb.in_storm;
        let vol = fin(s.volume).clamp(0.0, 1.0).powf(1.6) * 1.1; // menu, landing and the end of a match have the stage to themselves: at the usual low music setting they come forward, at full they stay as mixed
        let alone = matches!(self.mood, MusicMood::Menu | MusicMood::Victory | MusicMood::Defeat) || self.clock < self.landed_t; self.solo += (alone as u8 as f32 - self.solo) * (dt * 6.0).min(1.0); let set = fin(s.music).clamp(0.0, 1.0); self.music_set = set;
        let mus = set.powf(1.4) * 1.5 * vol * (1.0 + 0.45 * self.solo * (1.0 - smooth(0.5, 1.0, set)));
        let want = smooth(0.2, 0.7, self.heat); self.fight += (want - self.fight) * (dt * if want > self.fight { 2.5 } else { 0.5 }).min(1.0);
        self.hush += (self.hushed as u8 as f32 - self.hush) * (dt * if self.hushed { 0.9 } else { 4.0 }).min(1.0);
        // clothes rustle when the player whips round
        let turned = (self.l.yaw - self.turn.0 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; self.turn.0 = self.l.yaw;
        if dt > 1e-4 && amb.mode == MoveMode::Ground && mood != MusicMood::Menu && turned.abs() / dt > 7.0 && turned.abs() < 1.5 && c - self.turn.1 > 0.4 { self.turn.1 = c; let pan = 0.25 * -turned.signum(); self.play(Sfx::Rustle, Play { pan, ..Play::default() }) }
        self.send(Cmd::Frame { pos: self.l.pos, right: self.right, fwd: self.fwd, volume: vol, music: mus, indoors: self.indoors, fight: self.fight });
        self.turn_barrels(dt); self.run_downs(dt); self.skid_on(); self.run_movers(dt); let me = self.me; self.fuses(me); self.vehicles_lost(); self.radio_lost(); self.water_lost(); self.spots_lost(); self.loops(dt, amb, mood); self.places(dt, amb, mood); self.world(c, amb, mood); self.score(dt, mood);
        for i in (0..self.consume.len()).rev() { if self.consume[i].1 < c { let a = self.consume[i].0; self.end_consume(a) } }
    }
    fn bed(&mut self, slot: u8, id: Sfx, gain: f32, rate: f32, lp: f32) { self.send(Cmd::Loop(LoopSet { slot, id: id as u16, gain: gain.clamp(0.0, 1.5) * self.ambience * (1.0 - if self.in_storm && matches!(slot, L_SQUALL | L_STATIC) { 0.3 } else { 0.93 } * self.hush), rate, lp, pos: None, occ: 0.0, wide: true, threat: 0.0 })) }
    fn loops(&mut self, dt: f32, a: &Ambient, mood: MusicMood) {
        let sp = self.l.vel.length().min(90.0); let ind = self.indoors; let open = 1.0 - 0.75 * ind; let air = matches!(a.mode, MoveMode::Skydive | MoveMode::Glide); let alt = smooth(15.0, 180.0, a.altitude.max(self.l.pos.y * 0.4));
        let end = matches!(mood, MusicMood::Victory | MusicMood::Defeat) as u8 as f32; let calm = if mood == MusicMood::Menu { 0.45 } else { 1.0 - 0.4 * end };
        self.bed(L_WIND, Sfx::LoopWind, (0.13 + 0.5 * alt + if air { 0.2 } else { 0.0 }) * open * calm * (1.0 - 0.6 * self.map.here()), 0.92 + 0.2 * alt, 20_000.0 * (1.0 - 0.9 * ind));
        self.wind(dt, a.mode, sp);
        // courier: velocity from successive positions gives a gentle doppler
        let ship = a.transport.filter(|p| p.is_finite());
        if let Some(p) = ship {
            if let Some((q, _)) = self.ship { if dt > 1e-4 { let v = (p - q) / dt; if v.length() < 200.0 { self.ship_vel += (v - self.ship_vel) * (dt * 4.0).min(1.0) } } } self.ship = Some((p, self.clock));
            let to = (self.l.pos - p).normalize_or_zero(); let vr = (self.ship_vel - self.l.vel).dot(to).clamp(-60.0, 60.0); let aboard = a.mode == MoveMode::Transport; let rate = if aboard { 1.0 } else { 343.0 / (343.0 - vr) };
            self.send(Cmd::Loop(LoopSet { slot: L_ROTOR, id: Sfx::LoopRotor as u16, gain: if aboard { 0.36 } else { 1.0 }, rate, lp: if aboard { 3600.0 } else { 20_000.0 }, pos: if aboard { Some(self.l.pos + self.fwd * 3.0) } else { Some(p) }, occ: 0.3 * ind, wide: false, threat: 0.0 }));
        } else { self.ship = None; self.ship_vel = Vec3::ZERO; self.send(Cmd::Loop(LoopSet { slot: L_ROTOR, id: Sfx::LoopRotor as u16, gain: 0.0, rate: 1.0, lp: 20_000.0, pos: None, occ: 0.0, wide: false, threat: 0.0 })) }
        let d = if a.in_storm { 0.0 } else if a.storm_dist.is_finite() && (a.storm_dist > 0.0 || self.circles > 0) { a.storm_dist.max(0.0) } else { 1e4 }; let near = (1.0 - d / 280.0).clamp(0.0, 1.0);
        let used = self.ease.squall(near, dt);
        self.bed(L_SQUALL, Sfx::LoopSquall, used * if a.in_storm { 0.85 } else { 0.62 * near * near }, if a.in_storm { 1.04 } else { 0.95 }, if a.in_storm { 16_000.0 } else { 500.0 + 5000.0 * near.powi(3) } * (1.0 - 0.6 * ind));
        self.bed(L_STATIC, Sfx::LoopStatic, if a.in_storm { 0.6 } else { 0.4 * (1.0 - d / 45.0).clamp(0.0, 1.0) }, 1.0, 20_000.0);
        let low = 1.0 - 0.85 * smooth(20.0, 120.0, a.altitude); let quiet = if a.in_storm { 0.25 } else { 1.0 }; let (w, f) = (a.near_water.clamp(0.0, 1.0), a.forest.clamp(0.0, 1.0)); let grows = 1.0 - self.map.bare();
        self.bed(L_SEA, Sfx::LoopSea, 0.75 * w * open * low * calm, 1.0, 20_000.0 * (1.0 - 0.85 * ind));
        self.bed(L_LEAF, Sfx::LoopLeaves, (0.08 + 0.5 * f) * grows * open * low * calm, 1.0, 20_000.0 * (1.0 - 0.85 * ind)); self.bed(L_BUG, Sfx::LoopInsects, (0.12 + 0.5 * f) * grows * open * low * quiet * calm, 1.0, 20_000.0);
        self.bed(L_ROOM, Sfx::LoopRoom, ind, 1.0, 20_000.0);
        let heart = self.ease.heart(a.low_health && !matches!(a.mode, MoveMode::Dead) && end == 0.0, self.clock, self.hurt_t);
        self.send(Cmd::Loop(LoopSet { slot: L_HEART, id: Sfx::LoopHeart as u16, gain: heart, rate: 1.0, lp: 20_000.0, pos: None, occ: 0.0, wide: false, threat: 0.0 }));
        // lockers: keep each nearby one on a stable slot so its hum never jumps
        let far = Sfx::LoopLocker.def().far; let me = self.l.pos; let mut near: [Option<(f32, Vec3)>; 4] = [None; 4];
        for &p in a.chests.iter().filter(|p| p.is_finite()) { let mut x = (p.distance_squared(me), p); if x.0 > far * far { continue } for s in &mut near { match s { Some(o) if o.0 <= x.0 => {} Some(o) => std::mem::swap(o, &mut x), None => { *s = Some(x); break } } } }
        let same = |a: Vec3, b: Vec3| a.distance_squared(b) < 0.25;
        for s in &mut self.lockers { if let Some(p) = *s { if !near.iter().flatten().any(|n| same(n.1, p)) { *s = None } } }
        for n in near.iter().flatten() { if !self.lockers.iter().flatten().any(|p| same(*p, n.1)) { if let Some(s) = self.lockers.iter_mut().find(|s| s.is_none()) { *s = Some(n.1) } } }
        for i in 0..4 { let p = self.lockers[i]; let bond = p.zip(a.bonded).is_some_and(|(p, q)| same(p, q)); self.send(Cmd::Loop(LoopSet { slot: L_LOCKER + i as u8, id: Sfx::LoopLocker as u16, gain: match (p.is_some(), bond) { (true, true) => 1.25, (true, false) => 1.0, _ => 0.0 }, rate: if bond { 0.749 } else { 1.0 }, lp: 20_000.0, pos: p, occ: 0.0, wide: false, threat: 0.0 })) }
        for i in 0..self.trails.len() { let c = self.clock; let t = &mut self.trails[i]; if !t.on { continue } if c - t.seen > 0.12 { t.on = false } if t.lob { continue } let (on, p, v) = (t.on, t.pos, t.vel);
            let vr = v.dot((self.l.pos - p).normalize_or_zero()).clamp(-80.0, 80.0); self.send(Cmd::Loop(LoopSet { slot: L_ROCKET + i as u8, id: Sfx::LoopRocket as u16, gain: if on { 1.0 } else { 0.0 }, rate: 343.0 / (343.0 - vr), lp: 20_000.0, pos: Some(p), occ: 0.0, wide: false, threat: 0.0 })) }
    }
    /// Sparse one-shots: birds, gulls, thunder, supply beacons.
    fn world(&mut self, c: f64, a: &Ambient, mood: MusicMood) {
        let around = |s: &mut Self, r0: f32, r1: f32, h: f32| { let t = s.rng.f() * std::f32::consts::TAU; let r = s.rng.range(r0, r1); s.l.pos + vec3(t.cos() * r, h, t.sin() * r) };
        let day = !a.in_storm && a.altitude < 60.0 && !matches!(a.mode, MoveMode::Transport); let k = (1.0 - 0.7 * self.indoors) * if mood == MusicMood::Menu { 0.6 } else { 1.0 } * self.ambience * (1.0 - self.fight) * (1.0 - self.hush);
        if c > self.bird { let f = a.forest.clamp(0.0, 1.0); self.bird = c + (self.rng.range(1.2, 5.0) / (0.25 + 0.95 * f)) as f64; if day && k > 0.05 { let h = self.rng.range(4.0, 11.0); let p = around(self, 10.0, 38.0, h); let id = *self.rng.pick(&[Sfx::BirdA, Sfx::BirdA, Sfx::BirdB, Sfx::BirdC]); self.at(id, p, k) } }
        if c > self.gull { let w = a.near_water.clamp(0.0, 1.0); self.gull = c + self.rng.range(4.0, 14.0) as f64; if day && w > 0.15 && k > 0.05 { let p = around(self, 20.0, 60.0, 18.0); self.at(Sfx::Gull, p, w * k) } }
        if c > self.bolt { let near = a.in_storm || (a.storm_dist > 0.0 && a.storm_dist < 320.0); self.bolt = c + if a.in_storm { self.rng.range(2.5, 7.0) } else { self.rng.range(5.0, 14.0) } as f64; if near && mood != MusicMood::Menu && self.ease.thunder(a.in_storm, c) { let r = if a.in_storm { 60.0 } else { 120.0 + a.storm_dist }; let p = around(self, r, r * 1.6, 60.0); self.at(Sfx::Thunder, p, 1.0) } }
        for i in 0..self.beacons.len() { let b = &mut self.beacons[i]; if c >= b.next { b.next = c + if b.landed { ease::beacon_gap(c - (b.until - LANDED_CALLS)) } else { 1.1 }; let (p, g) = (b.pos, if b.landed { 1.0 } else { 0.8 }); if !b.landed { b.pos.y = (b.pos.y - 6.05).max(b.floor) } self.at(Sfx::SupplyBeep, p, g) } }
        self.beacons.retain(|b| b.until > c);
    }
    fn score(&mut self, dt: f32, mood: MusicMood) {
        self.heat = (self.heat - dt * 0.045).max(0.0); let mut g = [0.0f32; Track::N]; if self.mood == MusicMood::Drop && mood == MusicMood::None { self.landed_t = self.clock + 11.0 }
        match mood {
            MusicMood::None if self.clock < self.landed_t => g[Track::Landing as usize] = 1.0, MusicMood::None if self.clock >= self.circle_t => {} MusicMood::Menu => {
                self.hall.score(&mut g);
                if self.bank.lobby_choice.load(std::sync::atomic::Ordering::Relaxed) != 0 {
                    for t in [Track::Mate2, Track::Mate3, Track::Mate4] { g[t as usize] = 0.0; }
                }
            }, MusicMood::Drop => g[Track::Drop as usize] = 1.0, MusicMood::Victory => g[Track::Victory as usize] = 1.0, MusicMood::Defeat => g[Track::Defeat as usize] = 1.0,
            MusicMood::Tension | MusicMood::None if self.hushed => {} // silence before the last circle
            // a closing circle brings its own layers, more of them each time; danger and the last few players add the rest
            MusicMood::Tension | MusicMood::None => {
                // hysteresis keeps layers from flickering in and out during a fight
                let was = |t: Track| self.sent[t as usize] > 0.0; let late = self.circles as f32; let th = |on: bool, a: f32, b: f32| if on { b } else { a };
                g[Track::Tension1 as usize] = 0.85; if late >= 3.0 || self.heat > th(was(Track::Tension2), 0.4, 0.15) { g[Track::Tension2 as usize] = 0.85 } if late >= 6.0 || self.heat > th(was(Track::Tension3), 0.85, 0.35) || self.in_storm && late >= 3.0 { g[Track::Tension3 as usize] = 0.9 }
                if self.alive <= 3 || (self.alive == u32::MAX && self.circles >= FINAL_CIRCLE) { g[Track::Tension2 as usize] = 0.8; g[Track::Final as usize] = 0.95 }
                if mood == MusicMood::None { for x in &mut g { *x *= 0.75 } }
            }
        }
        if !matches!(mood, MusicMood::Menu | MusicMood::Victory | MusicMood::Defeat) { let k = self.tuner.score(); for x in &mut g { *x *= k } }
        let changed = mood != self.mood; if !changed && g == self.sent && self.clock < self.resend { return }
        let on = |t: usize| Track::ALL[t].layered(); let silent = self.sent.iter().all(|x| *x == 0.0); let layers = (0..Track::N).any(|i| on(i) && self.sent[i] > 0.0); let home = self.sent[Track::Menu as usize] > 0.0;
        let restart = (0..Track::N).filter(|&i| g[i] > 0.0 && self.sent[i] == 0.0 && !(on(i) && layers) && !(home && Track::ALL[i].lead() == Track::Menu)).fold(0u32, |m, i| m | 1 << i);
        // (fall, rise, bars to wait for). Layers come and go on a bar line over a bar; pieces hand over on one; a win answers within a beat.
        if changed || g != self.sent {
            let sting = matches!(mood, MusicMood::Victory | MusicMood::Defeat); let tense = (0..Track::N).any(|i| on(i) && g[i] > 0.0);
            self.turnover = if self.hushed { (2.4, 0.5, 0.0) } else if sting { (0.15, 0.006, 0.25) } else if g[Track::Landing as usize] > 0.0 { (0.45, 0.006, 0.5) } else if layers && tense { (2.4, 1.2, 1.0) } else if tense { (0.8, 0.35, if silent { 0.0 } else { 1.0 }) } else if silent { (0.6, 0.05, 0.0) } else if home && mood == MusicMood::Menu { self.hall.turnover() } else if mood == MusicMood::Menu { (0.8, 0.05, 0.25) } else if g.iter().all(|x| *x == 0.0) { (2.6, 0.5, 1.0) } else { (0.5, 0.02, 1.0) } }
        let (fall, rise, unit) = self.turnover;
        if mood == MusicMood::Menu && changed { // back at the menu: nothing from the match may linger
            while let Some(&(a, _)) = self.consume.first() { self.end_consume(a) } self.alive = u32::MAX; self.circle_t = -9.0; self.landed_t = -9.0; self.beacons.clear(); self.trails.iter_mut().for_each(|t| t.seen = -9.0); self.feet = None; self.crowd.clear(); self.last_gun.clear(); self.fired.clear(); self.answered.clear(); self.heat = 0.0; self.circles = 0 }
        self.mood = mood; self.sent = g; self.resend = self.clock + 1.0; self.send(Cmd::Cue { gains: g, fall, rise, restart, unit });
    }
}
/// How much a sound made by someone else matters to survival, at this distance. Multiplies its level in the side-chain.
fn threat(id: Sfx, d: f32) -> f32 {
    use Sfx::*; let (k, a, b) = match id {
        ShotAr | ShotPump | ShotTac | ShotSmg | ShotPistol | ShotSniper | ShotLauncher | ShotBattle | ShotRotary | ShotSpas | ShotBullpup | ShotCompact | ShotCombat | ShotHeavyPistol | ShotHeavySniper | ShotBurstRifle | ShotRevolver | ShotDouble | ShotLobber | FarDouble | FarLobber | FarRevolver | FarHeavyPistol | FarHeavySniper | FarBurstRifle | FarBattle | FarRotary | FarSpas | FarBullpup | FarCompact | FarCombat | FarLight | FarPistol | FarRifle | FarShotgun | FarTac | FarSniper | FarLauncher => (1.2, 60.0, 260.0), BulletWhiz => (1.5, 5.0, 40.0), Explosion | ChargeBurst => (1.0, 30.0, 150.0),
        StepGrass | StepDirt | StepSand | StepStone | StepSnow | StepWood | StepMetal | StepWater | WadeAnkle | WadeKnee | WadeWaist | LandSoft | LandHard | JumpOff => (3.0 + 5.0 * smooth(8.0, 28.0, d), 32.0, 56.0), PlaceWood | PlaceBrick | PlaceMetal | EditConfirm => (1.6, 15.0, 55.0),
        PumpRack | BoltCycle | MagOutLight | MagOutRifle | MagOutHeavy | MagInLight | MagInRifle | MagInHeavy | ChargeLight | ChargeRifle | ChargeHeavy | ShellInsert | OpenDouble | LoadDouble | ShutDouble | OpenLobber | LoadLobber | ShutLobber => (2.5, 10.0, 34.0), GrenadeBounce | ChargeGround | ChargeStone | ChargeWood | ChargeMetal | Throw => (2.5, 12.0, 40.0), GliderOpen | GliderSnap | GliderClose => (1.2, 20.0, 60.0), Swing => (1.5, 5.0, 20.0), DoorOpenWood | DoorOpenMetal | DoorBurstWood | DoorBurstMetal | DoorShutWood | DoorShutMetal | DoorKnockWood | DoorKnockMetal | DoorRattleWood | DoorRattleMetal => (2.0, 10.0, 36.0), SearchFridge | SearchTill | SearchToolBag | SearchCoolBox => (1.6, 7.0, 20.0), SwimCrawl | SwimStroke | SwimPlunge | SwimExit | SwimEnter => (2.2, 14.0, 45.0), StartTruck | StartBuggy | StartSkiff => (1.2, 20.0, 110.0), VehicleDoor | VehicleHop => (2.0, 12.0, 45.0), CrashHeavy => (0.8, 20.0, 90.0), HullSlap | WheelsDown => (0.8, 15.0, 60.0), _ => return 0.0 };
    k * (1.0 - smooth(a, b, d))
}
/// a tall tree is slower and deeper; 9 m is ordinary
fn tall(h: f32) -> f32 { if h.is_finite() { (h.max(1.0) / 9.0).powf(-0.25).clamp(0.8, 1.35) } else { 1.0 } }
/// how hard the trunk lands, by the speed of its tip
fn blow(v: f32) -> f32 { if v.is_finite() { (0.25 + v / 40.0).clamp(0.25, 1.15) } else { 0.8 } }
/// searching, and opening
fn store(k: StoreKind) -> [Sfx; 2] { use StoreKind::*; #[allow(unreachable_patterns)] match k { Fridge => [Sfx::SearchFridge, Sfx::OpenFridge], Till => [Sfx::SearchTill, Sfx::OpenTill], CoolBox => [Sfx::SearchCoolBox, Sfx::OpenCoolBox], ToolBag => [Sfx::SearchToolBag, Sfx::OpenToolBag], _ => [Sfx::SearchToolBag, Sfx::OpenToolBag] } }
fn debris(k: BreakKind) -> Sfx { use BreakKind::*; #[allow(unreachable_patterns)] match k { Timber => Sfx::BrokeTimber, Crockery => Sfx::BrokeCrockery, Books => Sfx::BrokeBooks, Goods => Sfx::BrokeGoods, Cushion => Sfx::BrokeCushion, Screen => Sfx::BrokeScreen, Plumbing => Sfx::BrokePlumbing, Appliance => Sfx::BrokeAppliance, Lamp => Sfx::BrokeLamp, Tin => Sfx::BrokeTin, Straw => Sfx::BrokeStraw, _ => Sfx::BrokeTimber } }
/// Small things that roll, tip and crumble: which sound, where, how loud. None = another kind of event.
fn loose(e: &LivingEvent) -> Option<(Sfx, Vec3, f32)> {
    let of = |k: LooseKind| match k { LooseKind::BeachBall => Sfx::BallAir, LooseKind::Football => Sfx::BallHard, LooseKind::Cone => Sfx::ConeKnock, LooseKind::Bucket => Sfx::PailKnock, LooseKind::Bottle => Sfx::BottleRing, LooseKind::Tin => Sfx::TinClank, LooseKind::Castle => Sfx::SandFall }; let g = |v: f32| if v.is_finite() { (0.25 + v / 11.0).clamp(0.0, 1.1) } else { 0.0 };
    match *e { LivingEvent::Knocked { what, pos, speed, .. } => Some((of(what), pos, g(speed))), LivingEvent::Bounced { what, pos, speed, .. } => Some((of(what), pos, g(speed) * 0.7)), LivingEvent::Crumbled { pos, .. } => Some((Sfx::SandFall, pos, 1.0)), LivingEvent::LampOut { pos, .. } => Some((Sfx::BrokeLamp, pos, 0.9)), LivingEvent::Goal { pos, .. } => Some((Sfx::FishBite, pos, 1.0)) /* a small brass bell */, _ => None }
}
/// sound, place, who did it, level and pitch of a door event
fn door(e: &LivingEvent) -> Option<(Sfx, Vec3, Option<ActorId>, f32, f32)> {
    use LivingEvent::*; let g = |loud: f32| if loud.is_finite() { loud.clamp(0.0, 1.2).powf(0.8) } else { 0.0 }; let of = |s: Surface, w: Sfx, m: Sfx| if s == Surface::Metal { m } else { w };
    #[allow(unreachable_patterns)] Some(match *e {
        DoorOpen { actor, pos, surface, burst: true, .. } => (of(surface, Sfx::DoorBurstWood, Sfx::DoorBurstMetal), pos, actor, 1.0, 1.0), DoorOpen { actor, pos, surface, loud, .. } => (of(surface, Sfx::DoorOpenWood, Sfx::DoorOpenMetal), pos, actor, g(loud), 1.0),
        DoorClose { actor, pos, surface, loud, .. } => (of(surface, Sfx::DoorCloseWood, Sfx::DoorCloseMetal), pos, actor, g(loud), 1.0), DoorShut { pos, surface, loud, .. } => (of(surface, Sfx::DoorShutWood, Sfx::DoorShutMetal), pos, None, g(loud), 1.06 - 0.10 * loud.clamp(0.0, 1.0)),
        DoorStop { pos, surface, loud, .. } => (of(surface, Sfx::DoorStopWood, Sfx::DoorStopMetal), pos, None, g(loud) * if loud > 0.9 { 1.25 } else { 0.7 }, if loud > 0.9 { 0.88 } else { 1.05 }),
        DoorKnock { actor, pos, surface, .. } => (of(surface, Sfx::DoorKnockWood, Sfx::DoorKnockMetal), pos, Some(actor), 0.7, 1.0), DoorRattle { actor, pos, surface, .. } => (of(surface, Sfx::DoorRattleWood, Sfx::DoorRattleMetal), pos, Some(actor), 0.7, 1.0), _ => return None })
}
/// near, tail and far layer of each gun
fn near_far(d: f32) -> (f32, f32) { (1.0 - smooth(35.0, 130.0, d), smooth(20.0, 110.0, d)) }
/// Level of a usual outdoor ambience bed at full volume, K-weighted dB. `tests/mix.rs` measures it.
const BED: f32 = -34.0;
/// How clearly the player hears an event made by someone else: 0 = not at all, 1 = 30 dB clear of the outdoor ambience. Pure, so a visual
/// sound indicator fed from it can never show what the mix does not play. `occlusion` is the value given to [`Audio::event_occluded`].
/// The player's own sounds and head-locked cues return 0: they have no direction. Ambience, music and other fights may still mask a faint sound.
pub fn audible(e: &GameEvent, listener: Vec3, local: ActorId, occlusion: f32) -> f32 {
    use GameEvent::*; let occ = if occlusion.is_finite() { occlusion.clamp(0.0, 1.0) } else { 0.0 };
    let through = |id: Sfx, pos: Vec3, gain: f32, occ: f32, lp: f32| -> f32 {
        let d = pos.distance(listener); if !d.is_finite() { return -99.0 } let f = id.def();
        f.loud + dsp::to_db(gain * attenuation(d, f.near, f.far) * (1.0 - 0.55 * occ)) - dull(id, lp * 2f32.powf(-3.6 * occ) / (1.0 + (d / 85.0).powf(1.15))) };
    let layer = |id: Sfx, pos: Vec3, gain: f32, occ: f32| through(id, pos, gain, occ, 20_000.0);
    let (top, who) = match *e {
        Shot { actor, item, muzzle, .. } => { let Some(Kit { near, tail, far, .. }) = guns::kit(item) else { return 0.0 }; let d = muzzle.distance(listener); let (n, f) = near_far(d); let l = [layer(near, muzzle, n * across(d), occ * SHOT_WALL), through(far, muzzle, f * carry(d), occ * 0.6, haze(d)), through(tail, muzzle, 0.9, occ * 0.4, haze(d))];
            // the small gun's three layers are equally faint behind a wall and only heard together
            (if item == ItemKind::Smg && occ > 0.3 { 10.0 * l.iter().map(|x| 10f32.powf(x / 10.0)).sum::<f32>().log10() } else { l[0].max(l[1]).max(l[2]) - 1.2 * occ }, actor) }
        Footstep { actor, pos, surface, loud } => ({ let d = pos.distance(listener); layer(step(surface), pos, step_gain(loud) * steps::range(loud, d) * (1.0 + 0.30 * sneak(loud, d)) * steps::reach(d), occ * STEP_WALL) - 1.5 * occ /* a wall takes the rustle first */ - steps::dulled(step(surface), d) }, actor),
        Land { actor, pos, speed, surface } => (layer(if speed > 11.0 { Sfx::LandHard } else { Sfx::LandSoft }, pos, 0.8, occ).max(layer(step(surface), pos, steps::reach(pos.distance(listener)), occ * STEP_WALL)), actor), Jump { actor, pos } => (layer(Sfx::JumpOff, pos, 1.0, occ), actor),
        PiecePlaced { actor, res, pos, .. } => (layer(match res { Resource::Wood => Sfx::PlaceWood, Resource::Brick => Sfx::PlaceBrick, Resource::Metal => Sfx::PlaceMetal }, pos, if actor == local { 1.0 } else { 0.78 }, occ), actor),
        GliderOpen { actor, pos } => (layer(Sfx::GliderOpen, pos, 0.65, occ), actor), GrenadeThrown { actor, pos, .. } => (layer(Sfx::Throw, pos, 1.0, occ), actor),
        HarvestHit { actor, pos, res, .. } => (layer(match res { Resource::Wood => Sfx::HarvestWood, Resource::Brick => Sfx::HarvestStone, Resource::Metal => Sfx::HarvestMetal }, pos, 0.95, occ), actor), EditConfirm { actor, pos } => (layer(Sfx::EditConfirm, pos, 1.0, occ), actor),
        Living(LivingEvent::TreeCrack { pos, .. }) => (layer(Sfx::TreeCrack, pos, 0.9, occ), !local), Living(LivingEvent::TreeDown { from, to, speed, .. }) => (layer(Sfx::TreeLand, from.lerp(to, 0.6), blow(speed), occ * 0.7), !local),
        Living(LivingEvent::SearchStart { what, actor, pos, .. }) => (layer(store(what)[0], pos, 0.8, occ), actor), Living(LivingEvent::SearchDone { what, actor, pos, .. }) => (layer(store(what)[1], pos, 0.8, occ), actor),
        Living(LivingEvent::BellRung { pos, count, .. }) => (layer(if count == 0 { Sfx::TankBell } else { Sfx::TowerBell }, pos, 1.0, occ * 0.5), !local),
        Living(LivingEvent::BirdsUp { pos, count, kind, .. }) => (layer(if kind == BirdKind::Sparrow { Sfx::SparrowChirp } else { Sfx::CrowCaw }, pos, (count as f32 / 6.0).clamp(0.4, 1.1).sqrt(), occ), !local),
        Living(LivingEvent::GullsUp { pos, count, .. }) => (layer(Sfx::GullWings, pos, (count as f32 / 7.0).clamp(0.35, 1.3).sqrt(), occ), !local),
        Living(LivingEvent::BirdHit { pos, .. }) => (layer(Sfx::FeatherPuff, pos, 1.0, occ), !local), Living(e) if loose(&e).is_some() => match loose(&e) { Some((id, pos, gain)) => (layer(id, pos, gain, occ), !local), None => return 0.0 },
        Living(e) => match door(&e) { Some((id, pos, who, gain, _)) => (layer(id, pos, gain, occ) - 2.0, /* a door is many small sounds, never all at once */ who.unwrap_or(!local)), None => return 0.0 },
        Down { actor, pos, .. } => (layer(Sfx::DownDrop, pos, 1.0, occ), actor), Revived { actor, pos, .. } => (layer(Sfx::UpAgain, pos, 1.0, occ), actor),
        ReloadStart { actor, item, pos } => (layer(guns::kit(item).and_then(|k| k.mag).map_or(Sfx::SwapSoft, |m| m.0[0]), pos, 1.0, occ), actor), PumpAction { actor, pos } => (layer(Sfx::PumpRack, pos, 1.0, occ), actor),
        Swap { actor, pos, .. } => (layer(Sfx::SwapSoft, pos, 1.0, occ), actor), ConsumeStart { actor, item, pos } => (layer(match item { ItemKind::Medkit => Sfx::LoopMedkit, ItemKind::ShieldSmall | ItemKind::ShieldBig => Sfx::LoopCharge, _ => Sfx::LoopWrap }, pos, 1.0, occ), actor),
        Spin { actor, pos, up, .. } => (layer(if up { Sfx::SpinOn } else { Sfx::SpinOff }, pos, 1.0, occ).max(if up { layer(Sfx::LoopSpin, pos, 0.9, occ) } else { -99.0 }), actor), Shockwave { pos, .. } => (layer(Sfx::AirPush, pos, 1.0, occ * 0.6), !local),
        Sandbox(pal_core::sandbox::SandboxEvent::HookShot { actor, pos, .. }) => (layer(Sfx::HookShot, pos, 1.0, occ), actor), Sandbox(pal_core::sandbox::SandboxEvent::Launched { actor, pos, pad, .. }) => (layer(if pad { Sfx::PadThrow } else { Sfx::Trampoline }, pos, 1.0, occ), actor),
        Sandbox(pal_core::sandbox::SandboxEvent::PadPlaced { actor, pos }) => (layer(Sfx::PadSet, pos, 0.9, occ), actor), Sandbox(pal_core::sandbox::SandboxEvent::Blowhole { pos, jet: true, .. }) => (layer(Sfx::HoleJet, pos, 0.9, occ), !local),
        Sandbox(pal_core::sandbox::SandboxEvent::CastOut { actor, pos, .. }) => (layer(Sfx::RodCast, pos, 0.95, occ) - 2.0, actor), Sandbox(pal_core::sandbox::SandboxEvent::FishLanded { actor, pos, .. }) => (layer(Sfx::FishLeap, pos, 0.95, occ) - 2.0, actor), Sandbox(pal_core::sandbox::SandboxEvent::LineSnap { pos, .. }) => (layer(Sfx::LineSnap, pos, 0.95, occ * 0.6), !local),
        Sandbox(pal_core::sandbox::SandboxEvent::RoofBreak { pos, .. }) => (layer(Sfx::RoofGroan, pos, 0.8, occ), !local), Sandbox(pal_core::sandbox::SandboxEvent::RoofDown { pos, .. }) => (layer(Sfx::RoofSlab, pos, 1.0, occ * 0.6), !local),
        Sandbox(pal_core::sandbox::SandboxEvent::FuelAlarm { pos, .. }) => (layer(Sfx::FuelBell, pos, 0.9, occ * 0.5) - 4.5, !local),
        // which vehicle it is, and who sits in it, is not in the event: the caller leaves out the player's own
        Vehicle(v) => { use VehicleEvent::*; let (id, pos, g, o) = match v { FireWarning { pos, .. } => (Sfx::VehicleAlarm, pos, 1.0, occ * 0.5), Horn { on: true, pos, .. } => (Sfx::HornTruck, pos, 0.9, occ), EngineStart { pos, .. } => (Sfx::StartTruck, pos, 0.85, occ), EngineStall { pos, .. } => (Sfx::EngineStall, pos, 1.0, occ),
            Impact { pos, speed, .. } if speed > 7.5 => (Sfx::CrashHeavy, pos, (0.55 + speed / 34.0).min(1.2), occ), Impact { pos, speed, .. } if speed > 1.5 => (Sfx::CrashLight, pos, (0.25 + speed / 9.0).min(1.0), occ), Smash { pos, speed, .. } => (Sfx::CrashLight, pos, (0.5 + speed / 25.0).min(1.1), occ),
            Land { pos, speed, air, .. } if speed + air * 4.0 > 1.6 => (Sfx::WheelsDown, pos, (0.25 + speed / 12.0 + air * 0.25).clamp(0.0, 1.1), occ), Splash { pos, speed, .. } => (Sfx::Plunge, pos, (0.35 + speed / 14.0).clamp(0.0, 1.1), occ), Ram { pos, speed, .. } => (Sfx::RamBody, pos, (0.5 + speed / 20.0).min(1.15), occ),
            Enter { pos, actor, .. } | Exit { pos, actor, .. } => if actor == local { return 0.0 } else { (Sfx::VehicleHop, pos, 0.9, occ) }, _ => return 0.0 }; (layer(id, pos, g, o) - if id == Sfx::VehicleAlarm { 4.5 } else { 1.5 }, !local) }
        GrenadeBounce { pos } => (layer(Sfx::GrenadeBounce, pos, 1.0, occ), !local), ChestOpened { pos } => (layer(Sfx::LockerOpen, pos, 1.0, occ), !local), SupplyLanded { pos } => (layer(Sfx::SupplyThud, pos, 1.0, 0.0), !local),
        Explosion { pos, .. } => { let d = pos.distance(listener); (layer(Sfx::Explosion, pos, 1.0 - smooth(60.0, 200.0, d), occ * 0.6).max(layer(Sfx::ExplosionFar, pos, smooth(40.0, 150.0, d), occ * 0.5)), !local) }
        _ => return 0.0 };
    if who == local { 0.0 } else { ((top - BED) / 30.0).clamp(0.0, 1.0) }
}
/// The steady hum of a closed locker at `pos`, on the same scale as [`audible`].
pub fn locker_audible(pos: Vec3, listener: Vec3) -> f32 { let d = pos.distance(listener); if !d.is_finite() { return 0.0 } let f = Sfx::LoopLocker.def(); ((f.loud + dsp::to_db(attenuation(d, f.near, f.far)) - BED) / 30.0).clamp(0.0, 1.0) }
/// dB lost when everything above `fc` is taken away: bright sounds lose most. Fitted to the mix, erring towards `inaudible`.
fn dull(id: Sfx, fc: f32) -> f32 {
    use Sfx::*; let k = match id { ShotCompact => 9.0, ShotPistol => 6.0, ShotSmg | ShotRotary => 4.0, FarLight | FarCompact | FarRotary => 4.0, ShotBattle | ShotBullpup | FarBattle | FarBullpup | ShotAr | FarRifle | FarPistol | ShotSniper | FarSniper | ShotBurstRifle | FarBurstRifle | ShotRevolver | FarRevolver => 2.5, StepGrass | StepSand | StepSnow | StepDirt | StepWater => 3.8, ShotPump | FarShotgun | ShotSpas | FarSpas | ShotCombat | FarCombat | ShotDouble | FarDouble | ShotLobber | FarLobber => 0.3, ShotLauncher | FarLauncher | ShotHeavySniper | FarHeavySniper | ShotHeavyPistol | FarHeavyPistol => 1.0, _ => 1.4 };
    1.4 + k * (5000.0 / fc.max(200.0)).log2().max(0.0)
}
/// The sim sends 1.0 for a sprint, 0.6 walking, 0.35 aiming or swimming, 0.15 crouched.
fn step_gain(loud: f32) -> f32 { if loud.is_finite() { loud.clamp(0.0, 1.5).sqrt() } else { 0.0 } }
/// Somebody crouched within about 5 m (1 = yes): music and wind step back for these soft steps as they do for loud ones, or they would be lost exactly where they decide a fight.
fn sneak(loud: f32, d: f32) -> f32 { if loud < 0.3 { 1.0 - smooth(9.5, 13.5, d) } else { 0.0 } }
/// Steps behind a wall stay readable: only this share of the usual muffling.
const STEP_WALL: f32 = 0.55;
/// The same for the near layer of a gunshot, which no garden wall can hide.
const SHOT_WALL: f32 = 0.6;
/// The player's own steps: always there, always below an enemy's at the same distance.
fn own_step(loud: f32) -> f32 { if loud.is_finite() && loud > 0.0 { 0.28 * loud.min(1.5).powf(0.36) } else { 0.0 } }
fn impact(s: Surface) -> Sfx { use Surface::*; match s { Grass | Dirt => Sfx::ImpactDirt, Sand => Sfx::ImpactSand, Snow => Sfx::ImpactSnow, Rock | Concrete => Sfx::ImpactRock, Brick => Sfx::ImpactBrick, Wood => Sfx::ImpactWood, Metal => Sfx::ImpactMetal, Glass => Sfx::ImpactGlass, Foliage => Sfx::ImpactLeaf, Fabric => Sfx::ImpactFabric, Water => Sfx::ImpactWater, Flesh => Sfx::ImpactFlesh, Shield => Sfx::ImpactShield } }
fn step(s: Surface) -> Sfx { use Surface::*; match s { Grass | Foliage => Sfx::StepGrass, Dirt | Fabric | Flesh => Sfx::StepDirt, Sand => Sfx::StepSand, Rock | Brick | Concrete | Glass | Shield => Sfx::StepStone, Snow => Sfx::StepSnow, Wood => Sfx::StepWood, Metal => Sfx::StepMetal, Water => Sfx::StepWater } }
