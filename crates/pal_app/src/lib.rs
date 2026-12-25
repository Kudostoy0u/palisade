//! PALISADE application: window, asset pipeline, game loop, scene assembly, automation.
//!
//! **Start with** [`Game`](game::Game) (screens and one frame), [`Match`](play::Match) (one match and its ticks), [`Assets`](assets::Assets) (all
//! content). A feature crate is joined to the match by one file in `connect/`.
//!
//! **Not here:** rules, models, sounds, drawing: this crate only connects. If a function here would also make sense without a window and without a
//! match, it belongs further down.
//!
//! Layering (each only uses the ones above it):
//! `paths/log/crash/config` + pal_input -> `assets` -> `play` (one match) -> `game` (screens and flow, no window) -> `window` | `headless` hosts.
pub mod assets;
pub mod angler;
pub mod autorun;
pub mod baked_skin;
pub mod bench;
pub mod blows;
pub mod cheats;
pub mod cli;
pub mod config;
pub mod connect;
pub mod crash;
pub mod ending;
pub mod feel;
pub mod frames;
pub mod game;
pub mod gate;
pub mod gfx;
pub mod hand;
pub mod headless;
pub mod hud;
pub mod icon;
pub mod item_icons;
pub mod hall;
pub mod lobby;
pub mod lobby_places;
pub mod log;
pub mod pace;
pub mod next_match;
pub mod paths;
pub mod perf;
pub mod pictures;
mod place_title;
pub mod play;
mod reels;
pub mod scene;
pub mod soundscape;
pub mod stamp;
pub mod system;
pub mod threads;
pub mod transition;
pub mod version;
pub mod ware_pictures;
#[cfg(target_os = "macos")]
pub mod window;
pub mod wings;
pub mod world_cache;

#[cfg(target_os = "macos")]
fn windowed(o: cli::Opts, p: paths::Paths) -> i32 { window::run(o, p) }
#[cfg(not(target_os = "macos"))]
fn windowed(_: cli::Opts, _: paths::Paths) -> i32 { eprintln!("palisade: this platform only supports --bake, --headless and --script"); 2 }

#[cfg(target_os = "macos")]
fn pad_test() -> i32 { let r = pal_input::mac::self_test(); println!("{r:?}"); r.is_err() as i32 }
#[cfg(not(target_os = "macos"))]
fn pad_test() -> i32 { println!("no controllers on this system"); 2 }

/// Entry point. Returns the process exit code.
pub fn run(args: Vec<String>) -> i32 {
    let opts = match cli::parse(&args) {
        Ok(cli::Parsed::Run(o)) => *o,
        Ok(cli::Parsed::Text(t)) => { println!("{t}"); return 0 }
        Err(e) => { eprintln!("palisade: {e}\n\n{}", cli::USAGE); return 2 }
    };
    let paths = paths::Paths::resolve();
    log::init(&paths, opts.verbose);
    crash::install(&paths);
    threads::boost_current_thread();
    crate::info!("app", "PALISADE {} on {} starting, args {args:?}", version::line(), version::machine());
    // only a person's own game can end badly for somebody
    let person = opts.person();
    let home = paths.clone();
    if person { crash::begin(&home) }
    let code = if let Some(dir) = &opts.write_icon { icon::write_iconset(dir) }
        else if opts.content_list { for f in assets::content_files(opts.world_seed) { println!("{f}") } 0 }
        else if opts.island_number { connect::online::island_number(&opts, &paths) }
        else if opts.clear_cache { paths.clear_cache() }
        else if opts.pad_test { pad_test() } else if opts.bake { headless::bake(opts, paths) }
        else if opts.no_window { headless::run(opts, paths) }
        else { windowed(opts, paths) };
    if person { crash::end(&home) }
    crate::info!("app", "exit code {code}");
    log::flush();
    code
}
