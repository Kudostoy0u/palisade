//! Input, settings and accessibility: from keyboard, mouse and controller to one `InputFrame` per tick, and from the settings file to the
//! settings pages. No window, no drawing; the only platform code is `mac.rs` and `linux.rs`, everything else is tested on any system.
//!
//! **Start with** [`Input`] (events in, one `InputFrame` per tick out), [`Prefs`] (all options of the player), [`ITEMS`] (the table behind the
//! settings pages: a new option is one row).
//!
//! **Not here:** what an action does in the match (pal_sim) and how a page is drawn (pal_ui).
//!
//! | Module | What it does |
//! |---|---|
//! | `actions` | every action, its defaults, two slots per device, conflicts, reset |
//! | `keys` | buttons: file names, readable names, controller symbols per family |
//! | `input` | events in, `InputFrame`, look angles and `MenuFrame` out |
//! | `pads`, `mac`, `linux` | controllers: hot plug, several at once, vibration |
//! | `stick`, `aim` | dead zones, response curves, aim help (pure functions) |
//! | `prefs` | all options in one table: file, limits, texts, defaults |
//! | `latency` | input-to-picture time for the benchmark |
//! | `hand` | a scripted hand on the mouse: movements in counts, following a target like a player |
//! | `gesture` | the gesture button and its wheel of eight |
//! | `presses` | did a press do anything, and after how many pictures |
//! | `sound`, `palette`, `rumble` | sound directions and captions, colour sets, what vibrates |
//!
//! One rendered frame, in this order (the simulation runs zero or more ticks in the middle):
//! ```
//! use pal_input::*; use glam::*; use pal_core::GameEvent;
//! let (prefs, report) = Prefs::parse("sensitivity = 1.2\nbind.Jump = Space\nfullscreen = true");
//! assert!(report.problems.is_empty() && prefs.base.fullscreen);
//! let mut input = Input::with(prefs); let mut pads = Pads::with(Box::new(pads::NoPads)); let mut ring = SoundRing::new();
//! let (dt, mut yaw, mut pitch, eye, me) = (1.0 / 60.0, 0.0f32, 0.0f32, vec3(0.0, 1.6, 0.0), 0);
//! // Window events, any time before the frame. `Key::parse(&format!("{code:?}"))` converts winit's KeyCode.
//! if let Some(k) = Btn::key("Space") { input.button(k, true); input.button(k, false) } input.motion(12.0, -3.0);
//! // 1. controllers; pause the match if the pad in use went away
//! for n in pads.update(&mut input, dt) { if let PadNotice::Disconnected { in_use: true, .. } = n { /* pause */ } }
//! // 2. screens: true for every screen but the playing one, the map and the backpack included
//! input.in_menu = false; let _menu = input.menu(dt);
//! // 3. view, before the ticks. Targets: living opponents, never bots behind walls: `clear` is the physics line test.
//! let targets: Vec<aim::Target> = vec![]; let view = aim::AimView { eye, yaw, pitch, fov_y: 1.0 };
//! let slow = aim::slowdown(&view, input.stick_turn(), &targets, input.prefs().pad.aim_help, |_, _| true);
//! let d = input.look(dt, &LookCx { slow, ..Default::default() }); yaw += d.x; pitch = (pitch + d.y).clamp(-1.5, 1.5);
//! // 4. each tick, with the facts of that tick
//! let f = input.tick(yaw, pitch, Gate::Full, Context { turbo: true, ..Default::default() }); assert!(f.jump_pressed);
//! // 5. events of the ticks; `heard` comes from pal_audio::audible
//! ring.update(dt, eye, yaw); let events: Vec<GameEvent> = vec![];
//! for e in &events { ring.event(e, me, 0.0); if let Some(r) = rumble_for(e, me, eye) { pads.rumble(r, &input) } }
//! let (_marks, _captions) = (ring.marks(), ring.captions());
//! // 6. last
//! input.end_frame();
//! ```
//! Driving: with `Context::driving`, `mv.y` is throttle (+) and brake or reverse (-), `mv.x` steering, each -1..1 on its own; `jump` is
//! the handbrake and `use_pressed` leaves the seat.
#![allow(clippy::possible_missing_else, clippy::suspicious_else_formatting, clippy::excessive_precision, clippy::neg_cmp_op_on_partial_ord)] // dense layout: `if a { b } if c { d }` on one line is meant; published colour constants; `!(x > y)` refuses NaN on purpose
pub mod actions; pub mod aim; pub mod gesture; pub mod hand; pub mod input; pub mod keys; pub mod latency; #[cfg(target_os = "macos")] pub mod mac; #[cfg(target_os = "linux")] pub mod linux; pub mod pads; pub mod palette; pub mod prefs; pub mod presses; pub mod rumble; pub mod sound; pub mod stick;
#[cfg(test)] mod tests;
pub use {actions::*, gesture::{GestureWheel, GESTURE_SLOTS}, input::*, keys::*, pads::{PadInfo, PadNotice, Pads}, palette::{palette, Palette}, prefs::*, rumble::{rumble_for, Rumble}, sound::{Caption, Mark, SoundKind, SoundRing}};
