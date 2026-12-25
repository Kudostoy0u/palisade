//! Weaker opponents in a player's first three matches (docs/ORDERS.md, S1; the rule is Head of play's).
//!
//! A new profile meets `STEPS` instead of "Normal": measured over 240 landings, "Normal" ends 100 % of newcomers within four minutes.
//! Only matches in which the player stood on the ground count. A choice of his own under "Opponents" holds from then on, whatever it is.
//! Mates keep the strength of the setting (`keep_mates`). Automated runs and `--seed` never ask here, so measured figures stay comparable.
//! Kept in `first_matches.txt` beside the settings, apart from the hints: switching those off and on must not make anybody a newcomer again.
//! Owner: Settings.
use crate::play::{Match, ME};
use pal_core::*;
use std::path::{Path, PathBuf};

/// Off switch: false = everybody plays against the strength of the setting.
const ON: bool = true;
/// Strength of the opponents in the first, second and third match.
const STEPS: [f32; 3] = [0.2, 0.2, 0.3];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Kept { /// matches in which the player stood on the ground
    landed: u32, /// he has set "Opponents" himself
    chosen: bool }
impl Kept {
    fn read(text: &str) -> Kept {
        let mut k = Kept::default();
        for line in text.lines() {
            match line.split_once(' ') {
                Some(("landed", n)) => k.landed = n.trim().parse().unwrap_or(STEPS.len() as u32),
                None if line == "chosen" => k.chosen = true,
                _ => {}
            }
        }
        k
    }
    fn write(&self) -> String { format!("landed {}\n{}", self.landed, if self.chosen { "chosen\n" } else { "" }) }
}

#[derive(Default)]
pub struct FirstMatches { file: PathBuf, now: Kept, saved: Option<Kept>, /// a person plays, and what happens is kept
    live: bool, /// the player has stood on the ground in the match under way
    touched: bool }
impl FirstMatches {
    /// `before`: matches in the survey log, for profiles older than this file.
    pub fn new(support: &Path, live: bool, before: u32) -> FirstMatches {
        if !live { return FirstMatches::default() }
        let file = support.join("first_matches.txt");
        let saved = std::fs::read_to_string(&file).ok().map(|t| Kept::read(&t));
        FirstMatches { file, now: saved.unwrap_or(Kept { landed: before, chosen: false }), saved, live, touched: false }
    }
    /// Strength of the opponents in the next match; `own` is the setting.
    pub fn skill(&self, own: f32) -> f32 {
        if !ON || !self.live || self.now.chosen || own != Settings::default().skill { return own }
        STEPS.get(self.now.landed as usize + self.touched as usize).copied().unwrap_or(own)
    }
    /// The next match is easier than the setting says.
    pub fn easier(&self, own: f32) -> bool { self.skill(own) != own }
    /// The player has set "Opponents" himself.
    pub fn choose(&mut self) { self.now.chosen = true }
    pub fn touched(&self) -> bool { self.touched }
    pub fn touch(&mut self) { self.touched = true }
    /// The match is over or left.
    pub fn leave(&mut self) { self.now.landed = self.now.landed.saturating_add(self.touched as u32); self.touched = false }
    /// Writes what is new. Not during play.
    pub fn save(&mut self) {
        if !self.live || self.saved == Some(self.now) { return }
        match crate::paths::write_atomic(&self.file, self.now.write().as_bytes()) {
            Ok(()) => self.saved = Some(self.now),
            Err(e) => crate::warn!("first matches", "cannot write {}: {e}", self.file.display()),
        }
    }
}

/// The player's mates play as well as the setting says, also when the opponents are weaker. Before the first tick of the match.
pub fn keep_mates(m: &mut Match, own: f32) {
    if m.cfg.skill == own { return }
    let Some(ai) = &mut m.ai else { return };
    let team = &m.cfg.lineup.plan.team_of;
    let Some(mine) = team.first() else { return };
    for id in (1..team.len()).filter(|i| team[*i] == *mine).map(|i| i as ActorId).filter(|i| *i != ME) {
        if ai.bot(id).is_some() { ai.drive(&m.sim, id, false); ai.drive_skill(&m.sim, id, true, own) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NORMAL: f32 = 0.5;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("pal_first_matches_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let _ = std::fs::remove_file(d.join("first_matches.txt"));
        d
    }
    /// Strength in matches 1 to 4, with a restart of the game after each.
    fn four(name: &str, before: u32, own: f32, choose: bool) -> Vec<f32> {
        let d = folder(name);
        (0..4).map(|n| {
            let mut f = FirstMatches::new(&d, true, before);
            if choose && n == 0 { f.choose() }
            let s = f.skill(own); f.touch(); f.leave(); f.save(); s
        }).collect()
    }
    #[test] fn a_newcomer_meets_weaker_opponents_three_times() { assert_eq!(four("new", 0, NORMAL, false), [0.2, 0.2, 0.3, NORMAL]) }
    #[test] fn his_own_choice_holds_from_the_first_match() {
        assert_eq!(four("hard", 0, 0.75, false), [0.75; 4]);
        assert_eq!(four("normal", 0, NORMAL, true), [NORMAL; 4], "Normal chosen by hand is a choice too");
    }
    #[test] fn whoever_has_played_before_notices_nothing() {
        assert_eq!(four("old", 3, NORMAL, false), [NORMAL; 4]);
        assert_eq!(four("one", 1, NORMAL, false), [0.2, 0.3, NORMAL, NORMAL]);
    }
    #[test] fn only_a_match_on_the_ground_counts() {
        let mut f = FirstMatches::new(&folder("ground"), true, 0);
        for _ in 0..5 { f.leave() }
        assert_eq!(f.now.landed, 0);
        // the next match is prepared while the results of this one are still on screen
        f.touch(); f.leave(); f.touch(); assert_eq!(f.skill(NORMAL), 0.3); f.leave(); assert_eq!(f.skill(NORMAL), 0.3);
    }
    #[test] fn automated_runs_keep_the_setting_and_write_nothing() {
        let d = folder("auto"); let mut f = FirstMatches::new(&d, false, 0);
        assert_eq!(f.skill(NORMAL), NORMAL); f.touch(); f.leave(); f.save(); assert!(!d.join("first_matches.txt").exists());
    }
    #[test] fn mates_play_as_the_setting_says_and_opponents_are_weaker() {
        use crate::{cli::Start, connect::teams::Lineup, play::{Assets2, MatchCfg}};
        let mut reg = MeshRegistry::new(); reg.add("post", mesh::bbox(Vec3::ONE, 0.1, 1), vec![]);
        let pois = (0..5).map(|i| Poi { name: format!("P{i}"), pos: Vec2::from_angle(i as f32 * 1.3) * 300.0, radius: 70.0, named: true }).collect();
        let terrain = Terrain { hf: phys::HeightField::flat(65, 32.0, 5.0), splat_a: vec![], splat_b: vec![], tint: vec![] };
        let world = WorldData { terrain, objects: vec![], loot: vec![], pois, water: vec![], map: Image::new(1, 1), lobby: vec3(0.0, 5.0, 0.0) };
        let assets = Assets2 { reg: reg.into(), world: world.into() };
        let (team, players) = (TeamSize::Squad, 12);
        let of = |skill: f32| Match::new(&assets, MatchCfg { seed: 3, lineup: Lineup { plan: TeamPlan::new(team, 4, players), outfits: vec![] }, mode: MatchMode { team, build: true }, skill, start: Start::Transport, autoplay: false, outfit: 0, time_scale: 1.0, realtime: false, join: None });
        let (usual, mut easy) = (of(NORMAL), of(0.2)); keep_mates(&mut easy, NORMAL);
        let skill = |m: &Match, id: ActorId| m.ai.as_ref().and_then(|a| a.bot(id)).map(|b| (b.t.skill, b.t.aim)).unwrap();
        for id in 1..4 { assert_eq!(skill(&easy, id), skill(&usual, id), "mate {id}") }
        let all = usual.sim.actors.len() as ActorId; assert!(all > 4);
        for id in 4..all { assert!(skill(&easy, id).0 < skill(&usual, id).0, "opponent {id}") }
    }
    #[test] fn a_damaged_file_makes_nobody_a_newcomer() {
        assert_eq!(Kept::read("landed x\n").landed, 3); let k = Kept { landed: 2, chosen: true }; assert_eq!(Kept::read(&k.write()), k);
    }
}
