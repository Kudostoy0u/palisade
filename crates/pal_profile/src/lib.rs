//! The Survey Log: what a player's matches add up to. Marks, ranks, commissions, unlocks, lifetime numbers and the last 20 results. Local file only; no timers.
//! The shop is part of it (`chits.rs`, `stock.rs`, `front.rs`, and `claims.rs` for quest rewards): chits come from playing only, buy looks only, and no real money is anywhere near it. Pure logic: no clock, no system randomness, no allocation while a match runs, and nothing here panics on bad input.
//!
//! **Start with** [`Profile`] (what the player has), [`Store`] (its file, and the repair of a broken one), [`Unlock`] (one finish).
//!
//! **Not here:** how the pages are drawn (pal_ui), rules of a match (pal_sim), real money.
//!
//! # Wiring (app)
//! ```no_run
//! # use pal_profile::*; use pal_core::*; let (support, pois, events) = (std::path::Path::new("."), vec![], Vec::<GameEvent>::new()); let (dt, pos, mode, unix_now) = (0.016, Vec3::ZERO, MoveMode::Ground, 0);
//! // once, after the world is loaded
//! let Opened { mut store, mut profile, note, recovered } = Store::open(support, unix_now); profile.set_places(&pois);
//! // a match starts; not for autoplay, benchmarks, scripts or practice
//! profile.begin(MatchInfo { local: 0, players: 50, outfit: 0, when: unix_now, ground_start: false });
//! // every frame: all events in order, then one tick, then maybe a save
//! for e in &events { profile.event(e) }
//! profile.tick(&LocalTick { dt, pos, mode, circle: 0 /* sim.storm.phase */ });
//! # let mut hud = HudState::default();
//! profile.fill_earned(&mut hud.earned); // the quiet in-match line
//! if profile.take_dirty() { if let Err(e) = store.save_in_background(&profile) { eprintln!("{e}") } }
//! // the result is known, or the player leaves the match
//! if let Some(ledger) = profile.finish(&MatchEnd { place: 12, shots: 80, hits: 21, by: "Tansy", with: "Breakwater Pump" }) { for l in &ledger.lines { println!("{l} +{}", l.marks) } profile.fill_log(Some(&ledger), &mut hud.log); /* menu: fill_log(None, ..) */ }
//! // quitting the game
//! let _ = store.save(&profile);
//! ```
//! `event` listens to one actor, `MatchInfo::local`. While spectating keep passing the player's own values: once they are out, only shots already in the air still count.
//!
//! # Unlocks: who draws what
//! [`Loadout`] holds plain sRGB colours. Gear: `Glider` tints canvas (`main`) and panel (`accent`), `Pack` shell and trim, `Pick` handle wrap and head band.
//! Characters: `Outfit` recolours the outfit's main cloth and its accent, nothing else, so silhouettes and skin stay. UI and effects: `Stake` paints the bands of the
//! player's own map pin, the stake at a win and the one in the lobby. None is today's look. Bots keep standard issue.
mod card;
mod chits;
mod claims;
mod commissions;
mod file;
mod front;
mod log;
mod pieces;
mod quest_pool;
mod quests;
mod rarity;
mod rules;
pub mod stock;
mod store;
mod unlocks;
mod view;
pub use chits::{BuyError, ReturnError, MARKS_PER_CHIT, OLD_MARKS_CHITS};
pub use commissions::{Commission, POOL, SLOTS, STALE};
pub use file::VERSION;
pub use front::{day_number, week_number, DAILY};
pub use log::*;
pub use pieces::{earned_piece, Earn, Piece, PIECES};
pub use quest_pool::{DAILY as DAY_POOL, FIRST as FIRST_QUESTS, FIRST_STAND_IN};
pub use quest_pool::{story_canvas, Chapter, Quest, Story, CHAPTERS, STORIES, STORY, WEEKLY};
pub use quests::{CHAPTER_REWARD, DAY_QUESTS, DAY_REWARD, WEEK_QUESTS, WEEK_REWARD};
pub use rarity::rarity;
pub use rules::*;
pub use store::{Note, Opened, Store};
pub use unlocks::*;
