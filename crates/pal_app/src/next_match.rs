//! The next match, built while the results of the last one are on screen, so that "Drop again" does not wait for it.
//!
//! `Game` asks [`NextMatch::due`] once per frame on the results page and hands over the settings of the match it would
//! start at that moment. Whatever changes in them (players, skill, mode, outfit) throws the prepared match away and
//! builds another. The seed is part of the settings, so a prepared match is the same match as one built on demand.
//! Automation never prepares anything: its matches start as they always did.
use crate::play::{Assets2, Match, MatchCfg};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::Instant;

/// Where a match arrives once it is built; an error is its message.
pub type Built = Receiver<Result<Match, String>>;

/// The page slides in and starts counting first; seconds.
const FIRST_LOOK: f32 = 1.0;
/// How often the settings are compared after that; seconds.
const LOOK_AGAIN: f32 = 0.5;
/// Building a match needs more stack than a thread gets by default.
const STACK: usize = 8 << 20;

struct Prepared {
    wanted: String,
    built: Built,
}

#[derive(Default)]
pub struct NextMatch {
    prepared: Option<Prepared>,
    waited: f32,
    looked: bool,
}

impl NextMatch {
    /// Once per frame on the results page. True when it is time to call [`NextMatch::prepare`].
    pub fn due(&mut self, dt: f32) -> bool {
        self.waited += dt;
        let due = self.waited >= if self.looked { LOOK_AGAIN } else { FIRST_LOOK };
        if due {
            self.waited = 0.0;
            self.looked = true;
        }
        due
    }

    /// Begin to build this match, unless it is already being built.
    pub fn prepare(&mut self, assets: Assets2, cfg: MatchCfg) {
        let wanted = key(&cfg);
        if self.prepared.as_ref().is_some_and(|p| p.wanted == wanted) {
            return;
        }
        self.discard();
        match spawn_builder(assets, cfg, true) {
            Ok(built) => self.prepared = Some(Prepared { wanted, built }),
            Err(e) => crate::warn!("match", "the next match is not prepared: {e}"),
        }
    }

    /// The prepared match if it is the one that is wanted now; it may still be in the making.
    pub fn take(&mut self, cfg: &MatchCfg) -> Option<Built> {
        let fits = self.prepared.as_ref().is_some_and(|p| p.wanted == key(cfg));
        let prepared = if fits { self.prepared.take() } else { None };
        self.forget();
        prepared.map(|p| p.built)
    }

    /// The player went elsewhere.
    pub fn forget(&mut self) {
        self.discard();
        self.waited = 0.0;
        self.looked = false;
    }

    /// Hundreds of thousands of small allocations: not on the frame thread.
    fn discard(&mut self) {
        if let Some(old) = self.prepared.take() {
            let _ = thread::Builder::new().name("match-drop".into()).spawn(move || drop(old));
        }
    }
}

/// Everything that makes one match differ from another.
fn key(cfg: &MatchCfg) -> String {
    format!("{cfg:?}")
}

/// Build a match on its own thread.
pub fn build(assets: Assets2, cfg: MatchCfg) -> Result<Built, String> {
    spawn_builder(assets, cfg, false)
}

fn spawn_builder(assets: Assets2, cfg: MatchCfg, background: bool) -> Result<Built, String> {
    let (done, built) = channel();
    let work = move || {
        let start = Instant::now();
        let result = catch_unwind(AssertUnwindSafe(|| {
            if !background { return Match::open(&assets, cfg) }
            crate::threads::yield_current_thread();
            let pool = rayon::ThreadPoolBuilder::new().num_threads(2).stack_size(STACK)
                .start_handler(|_| crate::threads::yield_current_thread())
                .build().map_err(|e| e.to_string())?;
            pool.install(|| Match::open(&assets, cfg))
        }));
        let result = result.unwrap_or_else(|e| Err(crate::crash::payload(&*e)));
        let (secs, memory) = (start.elapsed().as_secs_f32(), crate::threads::rss_mb());
        crate::info!("match", "built in {secs:.2} s, memory {memory:.0} MB");
        // nobody waits any more when the player went elsewhere: then it is dropped here
        let _ = done.send(result);
    };
    let thread = thread::Builder::new().name("match-builder".into()).stack_size(STACK).spawn(work);
    thread.map(|_| built).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Start;
    use crate::connect::teams::Lineup;
    use pal_core::{phys::HeightField, *};

    fn assets() -> Assets2 {
        let mut reg = MeshRegistry::new();
        reg.add("post", mesh::bbox(Vec3::ONE, 0.1, 1), vec![]);
        let poi = |i: usize| Poi {
            name: format!("P{i}"),
            pos: Vec2::from_angle(i as f32 * 1.3) * 300.0,
            radius: 70.0,
            named: true,
        };
        let hf = HeightField::flat(65, 32.0, 5.0);
        let world = WorldData {
            terrain: Terrain { hf, splat_a: vec![], splat_b: vec![], tint: vec![] },
            objects: vec![],
            loot: vec![],
            pois: (0..5).map(poi).collect(),
            water: vec![],
            map: Image::new(1, 1),
            lobby: vec3(0.0, 5.0, 0.0),
        };
        Assets2 { reg: reg.into(), world: world.into() }
    }

    fn cfg(seed: u64, bots: u32) -> MatchCfg {
        let (start, autoplay, realtime) = (Start::Ground, false, false);
        let lineup = Lineup { plan: TeamPlan::solo(bots as usize + 1), outfits: vec![] };
        let mode = MatchMode::default();
        MatchCfg { seed, lineup, mode, skill: 0.5, start, autoplay, outfit: 0, time_scale: 1.0, realtime, join: None }
    }

    fn actors(built: Option<Built>) -> Option<usize> {
        let made = built?.recv().expect("the builder answers").expect("a match");
        Some(made.sim.actors.len())
    }

    #[test]
    fn the_prepared_match_is_used_only_if_nothing_changed() {
        let (a, mut next) = (assets(), NextMatch::default());
        next.prepare(a.clone(), cfg(7, 3));
        assert_eq!(actors(next.take(&cfg(7, 3))), Some(4));
        assert!(next.take(&cfg(7, 3)).is_none(), "given out once");
        let no_build = MatchMode { build: false, ..Default::default() };
        for other in [cfg(8, 3), cfg(7, 4), MatchCfg { mode: no_build, ..cfg(7, 3) }, MatchCfg { skill: 0.9, ..cfg(7, 3) }, MatchCfg { outfit: 2, ..cfg(7, 3) }] {
            next.prepare(a.clone(), cfg(7, 3));
            assert!(next.take(&other).is_none(), "{other:?}");
        }
    }

    #[test]
    fn a_changed_wish_replaces_the_prepared_match_and_leaving_forgets_it() {
        let (a, mut next) = (assets(), NextMatch::default());
        next.prepare(a.clone(), cfg(7, 3));
        next.prepare(a.clone(), cfg(7, 5));
        assert_eq!(actors(next.take(&cfg(7, 5))), Some(6));
        next.prepare(a, cfg(7, 3));
        next.forget();
        assert!(next.take(&cfg(7, 3)).is_none());
    }

    #[test]
    fn the_page_comes_first() {
        let mut next = NextMatch::default();
        let looks = (1..=190).filter(|_| next.due(1.0 / 60.0)).count();
        assert_eq!(looks, 5, "after 1 s, then twice a second");
    }

    /// Two whole matches at once on the real island: how long the second takes and what it costs in memory.
    #[test]
    #[ignore]
    fn cost_on_the_real_island() {
        let (opts, paths) = (crate::cli::Opts::default(), crate::paths::Paths::resolve());
        let (a, _) = crate::assets::load(&opts, &paths, &Default::default()).expect("assets");
        let (empty, whole) = (crate::threads::rss_mb(), MatchCfg { start: Start::Transport, ..cfg(7, 49) });
        let mut first = Match::new(&Assets2::from(&a), whole.clone());
        (0..600).for_each(|_| first.sim.step(&vec![Default::default(); 50]));
        let (one, start) = (crate::threads::rss_mb(), Instant::now());
        let mut next = NextMatch::default();
        next.prepare(Assets2::from(&a), whole.clone());
        let second = next.take(&whole).expect("prepared").recv().expect("answer").expect("a match");
        let (secs, two) = (start.elapsed().as_secs_f32(), crate::threads::rss_mb());
        println!("assets {empty:.0} MB, one match {one:.0} MB, two {two:.0} MB; the second was built in {secs:.2} s");
        assert!(second.sim.actors.len() == 50 && two - one < 400.0);
    }
}
