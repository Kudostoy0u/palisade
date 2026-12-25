//! Local replay browser and editor controls. Seeking rebuilds from the beginning
//! so that destroyed buildings, ammo, vehicles and bot decisions are restored.
use super::*;
use crate::reels::{self, Playback, RATES};
use std::path::PathBuf;
use winit::keyboard::KeyCode as K;

#[derive(Default)]
pub(super) struct Theatre {
    pub open: bool,
    files: Vec<PathBuf>,
    index: usize,
    pub pending: Option<Playback>,
}

impl Game {
    pub(super) fn should_record(&self) -> bool {
        (self.opts.person() || std::env::var_os("PALISADE_RECORD").is_some())
            && !self.opts.autoplay
            && !matches!(self.opts.start, Start::Poi(_))
            && self.opts.world_seed == 1
    }
    fn can_browse(&self) -> bool {
        self.screen == Screen::Menu
            && self.ui.note.is_none()
            && self.front.page() == LobbyPage::Play
            && !self.social.is_open()
            && !self.social.typing()
            && self.next.is_none()
            && self.starting.is_none()
            && self.m.is_none()
    }
    pub(super) fn reel_overlay(&self) -> pal_ui::ReelOverlay {
        use pal_ui::ReelOverlay::*;
        if let Some(r) = self.m.as_ref().and_then(|m| m.playback.as_ref()) {
            return Player((!r.clean || r.ended).then(|| r.title()));
        }
        if self.theatre.open {
            let t = &self.theatre;
            let start = t.index.saturating_sub(2).min(t.files.len().saturating_sub(5));
            return Library(
                t.files
                    .iter()
                    .enumerate()
                    .skip(start)
                    .take(5)
                    .map(|(i, p)| (i == t.index, format!("{:02}       {}", i + 1, reels::label(p))))
                    .collect(),
            );
        }
        if self.can_browse() {
            Hint
        } else {
            Off
        }
    }
    fn open_reel(&mut self, path: PathBuf, target: u32, input: &mut Input) -> Result<(), String> {
        let (mut cfg, mut r) = Playback::load(path, self.next_cfg())?;
        cfg.realtime = !self.opts.no_window;
        if let Some(last) = self.m.as_ref().and_then(|m| m.playback.as_ref()) {
            r.lens = last.lens;
            r.orbit = last.orbit;
            r.clean = last.clean;
            r.speed = last.speed;
            r.paused = last.paused && !last.ended;
        }
        r.target = target;
        let task = crate::next_match::build(Assets2::from(&self.assets), cfg).map_err(|e| e.to_string())?;
        self.upcoming.forget();
        self.retire_match();
        self.theatre.pending = Some(r);
        self.theatre.open = false;
        self.starting = Some(task);
        self.go(Screen::Loading, input);
        Ok(())
    }
    pub(crate) fn reel_key(&mut self, k: K, repeat: bool, input: &mut Input) -> bool {
        let mut start = None;
        if self.next.is_some() && self.m.as_ref().is_some_and(|m| m.playback.is_some()) {
            return true;
        }
        if let Some(m) = self.m.as_mut().filter(|m| m.playback.is_some()) {
            if repeat {
                return true;
            }
            let r = m.playback.as_mut().unwrap();
            match k {
                K::Escape => self.request(Next::Menu, input),
                K::KeyC => {
                    r.lens = (r.lens + 1) % 3;
                    r.orbit.x = m.yaw;
                    m.cut = true
                }
                K::KeyH => r.clean = !r.clean,
                K::Space if r.ended => start = Some((r.path.clone(), 0)),
                K::Space => {
                    r.target = 0;
                    r.paused = !r.paused
                }
                K::ArrowUp => r.speed = (r.speed + 1).min(RATES.len() - 1),
                K::ArrowDown => r.speed = r.speed.saturating_sub(1),
                K::ArrowLeft => start = Some((r.path.clone(), r.ticks.saturating_sub(600))),
                K::ArrowRight => r.target = r.ticks.saturating_add(600),
                K::Home | K::KeyR => start = Some((r.path.clone(), 0)),
                _ => {}
            }
        } else if self.theatre.open {
            if repeat {
                return true;
            }
            let t = &mut self.theatre;
            match k {
                K::Escape | K::KeyR => t.open = false,
                K::ArrowUp => t.index = t.index.saturating_sub(1),
                K::ArrowDown => t.index = (t.index + 1).min(t.files.len().saturating_sub(1)),
                K::Enter | K::Space => start = t.files.get(t.index).cloned().map(|p| (p, 0)),
                K::KeyF => {
                    if let Some(p) = t.files.get(t.index) {
                        crate::version::show_in_finder(&p.to_string_lossy())
                    }
                }
                _ => {}
            }
        } else if k == K::KeyR && !repeat && self.can_browse() {
            self.theatre = Theatre {
                open: true,
                files: reels::list(&reels::folder(&self.paths.support)),
                ..Default::default()
            };
            input.drop_edges();
        } else {
            return false;
        }
        if let Some((p, n)) = start {
            if let Err(e) = self.open_reel(p, n, input) {
                self.theatre.open = false;
                self.ui.note = Some(pal_ui::Note {
                    title: "COULD NOT OPEN REPLAY".into(),
                    text: e,
                    file: String::new(),
                })
            }
        }
        true
    }
}
