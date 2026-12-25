//! Quests: three for a day, seven for a week, and one long story for every region.
//!
//! What they ask for is data in [`crate::quest_pool`]. The counting is the same as for the ledger: a match
//! keeps one tally for the whole island and one for each region, and [`Profile::finish`] adds them up here.
//! So a quest can only count what really happened in a match, and a match the game never finished counts too.
//!
//! No Build: a quest of the day that is for builders has a stand-in, drawn for the same day, with its own progress and its own id. The two
//! share one place of the three. What is shown and counted is the quest for the chosen mode, until one of the two is done: that one then
//! holds the place in both modes until the day ends. So a place pays once, whatever is switched, and nothing done disappears.
//!
//! The rewards are claims (`claims.rs`) with the ids `day.<n>.<key>`, `week.<n>.<key>` and
//! `story.<region>.<chapter>`. Nothing done is ever lost: what was not taken when the day ends pays itself.
use crate::front::{change_in, day_number, first_day_of_week, week_number};
use crate::log::{Live, Profile};
use crate::pieces::story_piece;
use crate::quest_pool::{is_for_builders, needs_building, Quest, Story, CHAPTERS, DAILY, FIRST, FIRST_STAND_IN, STORIES, STORY, WEEKLY};
use crate::rules::{Line, Metric, Tally, METRICS};
use pal_core::math::Rng;
use pal_core::{QuestAct, QuestList, QuestMove, QuestRow, QuestState, QuestsView, StoryView, TodayQuest, Vec2};
use std::sync::Arc;

pub const DAY_QUESTS: usize = 3;
pub const WEEK_QUESTS: usize = 7;
/// Chits. A usual match earns about 90.
pub const DAY_REWARD: u32 = 40;
pub const WEEK_REWARD: u32 = 100;
pub const CHAPTER_REWARD: [u32; CHAPTERS] = [50, 75, 100, 125, 150];
/// Announcements in a match: every open quest once.
const TOLD: usize = DAY_QUESTS + WEEK_QUESTS + STORIES;

/// A quest of the day or the week that is open now.
#[derive(Clone, Debug)]
pub(crate) struct Open {
    pub quest: &'static Quest,
    pub done: u32,
    title: Arc<str>,
}

impl Open {
    pub(crate) fn new(quest: &'static Quest, done: u32) -> Open {
        Open { quest, done: done.min(quest.goal), title: quest.title.into() }
    }

    /// How far it is after a match with this tally.
    fn after(&self, tally: &Tally) -> u32 {
        let gained = tally[self.quest.metric as usize];
        match self.quest.one_match {
            true if gained >= self.quest.goal => self.quest.goal,
            true => self.done,
            false => self.done.saturating_add(gained).min(self.quest.goal),
        }
    }

    fn is_done(&self) -> bool {
        self.done >= self.quest.goal
    }
}

/// How far the story of a region is.
#[derive(Clone, Debug, Default)]
pub(crate) struct StoryState {
    /// The chapter that counts now; [`CHAPTERS`] = all are done.
    pub chapter: usize,
    pub done: u32,
    title: Option<Arc<str>>,
}

impl StoryState {
    pub(crate) fn new(story: &'static Story, chapter: usize, done: u32) -> StoryState {
        let chapter = chapter.min(CHAPTERS);
        let title = story.chapters.get(chapter).map(|open| open.title.into());
        StoryState { chapter, done, title }
    }
}

/// The quests' part of a [`Profile`].
#[derive(Clone, Debug)]
pub(crate) struct QuestLog {
    /// Numbers of the day and the week the open ones belong to; None: nothing drawn yet.
    pub day: Option<u64>,
    pub week: Option<u64>,
    pub daily: Vec<Open>,
    pub weekly: Vec<Open>,
    pub stories: Vec<StoryState>,
    /// For each quest of the day that is for builders, in their order: what stands in its place without building.
    pub stand_ins: Vec<Open>,
    no_build: bool,
    region_of: Option<fn(Vec2) -> &'static str>,
}

impl Default for QuestLog {
    fn default() -> QuestLog {
        let stories = STORY.iter().map(|story| StoryState::new(story, 0, 0)).collect();
        QuestLog { day: None, week: None, daily: vec![], weekly: vec![], stories, stand_ins: vec![], no_build: false, region_of: None }
    }
}

impl QuestLog {
    /// Which stand-in holds this place of the day; None: the quest that was drawn for it.
    fn stand_in(&self, place: usize, no_build: bool) -> Option<usize> {
        let for_builders = |open: &Open| is_for_builders(open.quest.metric);
        self.daily.get(place).filter(|open| for_builders(open) && !open.is_done())?;
        let index = self.daily[..place].iter().filter(|open| for_builders(open)).count();
        self.stand_ins.get(index).filter(|open| no_build || open.is_done()).map(|_| index)
    }

    /// The quest that is shown and counted in this place of the day.
    fn of_day(&self, place: usize, no_build: bool) -> Option<&Open> {
        match self.stand_in(place, no_build) {
            Some(index) => self.stand_ins.get(index),
            None => self.daily.get(place),
        }
    }

    fn of_day_mut(&mut self, place: usize, no_build: bool) -> Option<&mut Open> {
        match self.stand_in(place, no_build) {
            Some(index) => self.stand_ins.get_mut(index),
            None => self.daily.get_mut(place),
        }
    }

    /// Draws the stand-ins of the day if they are not there: the same ones for the whole day, and none that counts what another of the three
    /// counts. Progress from the file is kept.
    fn draw_stand_ins(&mut self, seed: u64) {
        let wanted = self.daily.iter().filter(|open| is_for_builders(open.quest.metric)).count();
        if self.stand_ins.len() == wanted {
            return;
        }
        let first = self.daily.iter().any(|open| FIRST.iter().any(|quest| quest.key == open.quest.key));
        let day = self.day.unwrap_or(0).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut rng = Rng::new(seed ^ day ^ 0x5354_414E_445F_494E);
        let mut order: Vec<&'static Quest> = DAILY.iter().collect();
        for end in (1..order.len()).rev() {
            order.swap(end, rng.below(end + 1));
        }
        let mut drawn: Vec<Open> = vec![];
        for quest in FIRST_STAND_IN.iter().filter(|_| first).chain(order) {
            let same = self.daily.iter().chain(&drawn).any(|other| other.quest.metric == quest.metric);
            if drawn.len() < wanted && !same && !is_for_builders(quest.metric) {
                let done = self.stand_ins.iter().find(|old| old.quest.key == quest.key).map_or(0, |old| old.done);
                drawn.push(Open::new(quest, done));
            }
        }
        self.stand_ins = drawn;
    }
}

/// What a match adds up for quests, beside its tally for the whole island.
#[derive(Clone, Debug)]
pub(crate) struct Regional {
    pub tally: [Tally; STORIES],
    pub secs: [f32; STORIES],
    here: Option<usize>,
    told: [bool; TOLD],
}

impl Default for Regional {
    fn default() -> Regional {
        Regional { tally: [[0; METRICS]; STORIES], secs: [0.0; STORIES], here: None, told: [false; TOLD] }
    }
}

impl Regional {
    pub(crate) fn add(&mut self, metric: Metric, count: u32) {
        if let Some(region) = self.here {
            let value = &mut self.tally[region][metric as usize];
            *value = value.saturating_add(count);
        }
    }

    /// Where the player is now, and for how long since the last call.
    pub(crate) fn stay(&mut self, region: Option<usize>, secs: f32) {
        self.here = region;
        if let Some(region) = region {
            self.secs[region] += secs;
            self.tally[region][Metric::Minutes as usize] = (self.secs[region] / 60.0).round() as u32;
        }
    }
}

pub(crate) fn story_index(region: &str) -> Option<usize> {
    STORY.iter().position(|story| story.region == region)
}

pub(crate) fn chapter_id(story: usize, chapter: usize) -> String {
    format!("story.{}.{}", STORY[story].region, chapter + 1)
}

/// `count` quests for the date `number`: no two that count the same thing, at most one that needs building,
/// and none of the ones that were `open` until now.
fn draw(pool: &'static [Quest], count: usize, seed: u64, number: u64, open: &[Open]) -> Vec<Open> {
    let mut rng = Rng::new(seed ^ number.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ pool.len() as u64);
    let mut order: Vec<&'static Quest> = pool.iter().collect();
    for end in (1..order.len()).rev() {
        order.swap(end, rng.below(end + 1));
    }
    // those of the last time only when nothing else is left
    order.sort_by_key(|quest| open.iter().any(|old| old.quest.key == quest.key));
    let mut drawn: Vec<&'static Quest> = Vec::with_capacity(count);
    for quest in order {
        let same = drawn.iter().any(|other| other.metric == quest.metric);
        let second_building = needs_building(quest.metric) && drawn.iter().any(|other| needs_building(other.metric));
        if drawn.len() < count && !same && !second_building {
            drawn.push(quest);
        }
    }
    drawn.into_iter().map(|quest| Open::new(quest, 0)).collect()
}

impl Profile {
    /// Tells the log which region a point belongs to: once, after loading the world. Without it no story counts.
    pub fn set_regions(&mut self, region_of: fn(Vec2) -> &'static str) {
        self.quests.region_of = Some(region_of);
    }

    /// Draws the quests of the day and the week if their time has come. `now`: seconds since 1970; the
    /// day ends when the shop's does. Cheap. Nothing happens during a match: it belongs to the day it began
    /// on. True if something changed: save then.
    pub fn turn_quests(&mut self, now: u64) -> bool {
        if self.live.is_some() {
            return false;
        }
        let (day, week) = (day_number(now), week_number(now));
        let learned = self.first_quests() && self.all_taken(QuestList::Day);
        let new_day = self.quests.day != Some(day) || learned;
        let new_week = self.quests.week != Some(week);
        if new_day {
            self.take_all(QuestList::Day);
            self.quests.daily = match self.matches() {
                0 => FIRST.iter().map(|quest| Open::new(quest, 0)).collect(),
                _ => draw(&DAILY, DAY_QUESTS, self.seed, day, &self.quests.daily),
            };
            self.quests.day = Some(day);
            self.quests.stand_ins.clear();
        }
        self.quests.draw_stand_ins(self.seed);
        if new_week {
            self.take_all(QuestList::Week);
            self.quests.weekly = draw(&WEEKLY, WEEK_QUESTS, self.seed, week, &self.quests.weekly);
            self.quests.week = Some(week);
        }
        let given = self.give_pieces();
        if new_day || new_week {
            self.touch();
        }
        new_day || new_week || given
    }

    /// The mode that is chosen: with `on` no quest of the day asks for building or for material, see the head of this file. Call it when the
    /// mode is known and when it changes. What a match counts depends on the mode it was begun with (`begin_mode`), not on this.
    pub fn without_building(&mut self, on: bool) {
        self.quests.no_build = on;
        self.quests.draw_stand_ins(self.seed);
    }

    /// Are the three of today those of a new player? They stay until all are taken, at most until the day ends.
    fn first_quests(&self) -> bool {
        let first = |open: &Open| FIRST.iter().any(|quest| quest.key == open.quest.key);
        !self.quests.daily.is_empty() && self.quests.daily.iter().all(first)
    }

    fn all_taken(&self, list: QuestList) -> bool {
        self.dated_rows(list).iter().all(|row| row.state == QuestState::Paid)
    }

    /// The day is over: what is done and was not taken pays itself.
    fn take_all(&mut self, list: QuestList) {
        for row in 0..self.open(list).len() {
            self.act_on_quest(QuestAct::Claim(list, row as u8));
        }
    }

    fn open(&self, list: QuestList) -> Vec<&Open> {
        let quests = &self.quests;
        match list {
            QuestList::Day => (0..quests.daily.len()).filter_map(|place| quests.of_day(place, quests.no_build)).collect(),
            QuestList::Week => quests.weekly.iter().collect(),
            QuestList::Story(_) => vec![],
        }
    }

    fn dated_id(&self, list: QuestList, quest: &Quest) -> Option<String> {
        match list {
            QuestList::Day => Some(format!("day.{}.{}", self.quests.day?, quest.key)),
            QuestList::Week => Some(format!("week.{}.{}", self.quests.week?, quest.key)),
            QuestList::Story(_) => None,
        }
    }

    /// A press on the page. True if a reward was paid: save then.
    pub fn act_on_quest(&mut self, act: QuestAct) -> bool {
        let QuestAct::Claim(list, row) = act;
        let row = usize::from(row);
        if let QuestList::Story(story) = list {
            let story = usize::from(story);
            let done = self.quests.stories.get(story).is_some_and(|state| row < state.chapter.min(CHAPTERS));
            let canvas = (row + 1 == CHAPTERS).then(|| STORY.get(story).map(|story| story.canvas.id)).flatten();
            let paid = done && self.claim(&chapter_id(story, row), CHAPTER_REWARD[row], canvas);
            if paid && canvas.is_some() {
                self.give_pieces();
            }
            return paid;
        }
        let Some(open) = self.open(list).get(row).copied().filter(|open| open.is_done()) else { return false };
        let reward = if list == QuestList::Day { DAY_REWARD } else { WEEK_REWARD };
        self.dated_id(list, open.quest).is_some_and(|id| self.claim(&id, reward, None))
    }

    /// Which story a point belongs to.
    pub(crate) fn story_at(&self, point: Vec2) -> Option<usize> {
        self.quests.region_of.and_then(|region_of| story_index(region_of(point)))
    }

    /// A match is over: adds it to every open quest. Returns what moved, the finished ones first.
    pub(crate) fn count_quests(&mut self, match_: &Live) -> Vec<QuestMove> {
        // a match that was cut short is counted while the file is being read, before anybody asked for the day
        self.quests.draw_stand_ins(self.seed);
        let mut moved: Vec<QuestMove> = vec![];
        let mut note = |title: &str, from: u32, to: u32, goal: u32, reward: u32| {
            if to > from {
                moved.push(QuestMove { title: title.into(), from, to: to.min(goal), goal, reward });
            }
        };
        let mut count = |open: &mut Open, reward: u32| {
            let to = open.after(&match_.n);
            note(open.quest.title, open.done, to, open.quest.goal, reward);
            open.done = to;
        };
        for place in 0..self.quests.daily.len() {
            if let Some(open) = self.quests.of_day_mut(place, match_.no_build) {
                count(open, DAY_REWARD);
            }
        }
        for open in &mut self.quests.weekly {
            count(open, WEEK_REWARD);
        }
        for (index, story) in STORY.iter().enumerate() {
            let state = &mut self.quests.stories[index];
            let Some(chapter) = story.chapters.get(state.chapter) else { continue };
            let done = state.done.saturating_add(match_.regional.tally[index][chapter.metric as usize]);
            note(chapter.title, state.done, done, chapter.goal, CHAPTER_REWARD[state.chapter]);
            // one chapter for a match: the next begins with the next match
            *state = match done >= chapter.goal {
                true => StoryState::new(story, state.chapter + 1, 0),
                false => StoryState::new(story, state.chapter, done),
            };
        }
        let part = |quest: &QuestMove| (quest.to as f32 / quest.goal.max(1) as f32 * 1000.0) as u32;
        moved.sort_by_key(|quest| std::cmp::Reverse(part(quest)));
        moved
    }

    /// During a match: says once that a quest is done. Never allocates.
    pub(crate) fn announce_quests(&mut self) {
        let Some(live) = &mut self.live else { return };
        let (quests, no_build) = (&self.quests, live.no_build);
        let dated = (0..quests.daily.len()).filter_map(|place| quests.of_day(place, no_build)).chain(&quests.weekly);
        for (index, (told, open)) in live.regional.told.iter_mut().zip(dated).enumerate() {
            if !*told && !open.is_done() && open.after(&live.n) >= open.quest.goal {
                *told = true;
                let chits = if index < self.quests.daily.len() { DAY_REWARD } else { WEEK_REWARD };
                self.notices.push(Line::quest(open.title.clone(), chits));
            }
        }
        let told = &mut live.regional.told[DAY_QUESTS + WEEK_QUESTS..];
        for (index, state) in self.quests.stories.iter().enumerate() {
            let (Some(chapter), Some(title)) = (STORY[index].chapters.get(state.chapter), &state.title) else { continue };
            let done = state.done.saturating_add(live.regional.tally[index][chapter.metric as usize]);
            if !told[index] && done >= chapter.goal {
                told[index] = true;
                self.notices.push(Line::quest(title.clone(), CHAPTER_REWARD[state.chapter]));
            }
        }
    }

    /// The Quests page. Call it when something changed and once a minute for the clock, not every frame.
    pub fn fill_quests(&self, now: u64, out: &mut QuestsView) {
        let day_left = change_in(now);
        let monday = first_day_of_week(week_number(now) + 1);
        let days_after = monday.saturating_sub(day_number(now)).saturating_sub(1) as u32;
        *out = QuestsView {
            day: self.dated_rows(QuestList::Day),
            week: self.dated_rows(QuestList::Week),
            day_left,
            week_left: day_left + days_after * 86_400,
            first: self.first_quests(),
            stories: (0..STORIES).map(|index| self.story_view(index)).collect(),
        };
    }

    /// The three of the day in one line each, for the Play page.
    pub fn today(&self) -> Vec<TodayQuest> {
        let line = |open: &Open| TodayQuest {
            text: open.quest.title.into(),
            done: open.done,
            goal: open.quest.goal,
            reward: DAY_REWARD,
        };
        self.open(QuestList::Day).into_iter().map(line).collect()
    }

    /// Is there a reward to take? For the mark beside the page's name.
    pub fn quest_waiting(&self) -> bool {
        let dated = [QuestList::Day, QuestList::Week].into_iter().flat_map(|list| self.dated_rows(list));
        let stories = (0..STORIES).flat_map(|index| self.story_view(index).chapters);
        dated.chain(stories).any(|row| row.state == QuestState::Ready)
    }

    fn dated_rows(&self, list: QuestList) -> Vec<QuestRow> {
        let row = |open: &Open| {
            let paid = self.dated_id(list, open.quest).is_some_and(|id| self.claimed(&id));
            QuestRow {
                title: open.quest.title.into(),
                note: "",
                done: open.done,
                goal: open.quest.goal,
                reward: if list == QuestList::Day { DAY_REWARD } else { WEEK_REWARD },
                one_match: open.quest.one_match,
                state: state(open.is_done(), paid),
            }
        };
        self.open(list).into_iter().map(row).collect()
    }

    fn story_view(&self, index: usize) -> StoryView {
        let (story, now) = (&STORY[index], &self.quests.stories[index]);
        let row = |(at, chapter): (usize, &crate::quest_pool::Chapter)| QuestRow {
            title: chapter.title.into(),
            note: chapter.note,
            done: if at < now.chapter { chapter.goal } else if at == now.chapter { now.done } else { 0 },
            goal: chapter.goal,
            reward: CHAPTER_REWARD[at],
            one_match: false,
            state: match at > now.chapter {
                true => QuestState::Later,
                false => state(at < now.chapter, self.claimed(&chapter_id(index, at))),
            },
        };
        // a piece is the better news; the canvas comes with it
        let piece = story_piece(story.region);
        let (key, kind, name) = piece.map_or((story.canvas.id, "Glider canvas", story.canvas.name), |piece| (piece.picture, piece.kind, piece.name));
        StoryView {
            region: story.region,
            name: story.name,
            line: story.line,
            chapters: story.chapters.iter().enumerate().map(row).collect(),
            key,
            kind,
            canvas: name,
            colours: [story.canvas.main, story.canvas.accent],
            have: self.has(piece.map_or(key, |piece| piece.key)),
        }
    }
}

fn state(done: bool, paid: bool) -> QuestState {
    match (done, paid) {
        (_, true) => QuestState::Paid,
        (true, false) => QuestState::Ready,
        (false, false) => QuestState::Open,
    }
}

// ---- the saved lines -------------------------------------------------------------------------------------

/// `<number>|<key>:<done>|...`
pub(crate) fn write_dated(number: u64, open: &[Open]) -> String {
    let rows: String = open.iter().map(|open| format!("|{}:{}", open.quest.key, open.done)).collect();
    format!("{number}{rows}")
}

/// A line of [`write_dated`]. A quest this version does not know is left out; its place stays free that day.
pub(crate) fn read_dated(line: &str, pools: &[&'static [Quest]], most: usize) -> Option<(u64, Vec<Open>)> {
    let mut fields = line.split('|');
    let number = fields.next()?.trim().parse().ok()?;
    let row = |field: &str| {
        let (key, done) = field.split_once(':')?;
        Some(Open::new(pools.iter().copied().flatten().find(|quest| quest.key == key.trim())?, done.trim().parse().ok()?))
    };
    let mut open: Vec<Open> = vec![];
    for one in fields.filter_map(row) {
        if open.len() < most && !open.iter().any(|other| other.quest.key == one.quest.key) {
            open.push(one);
        }
    }
    Some((number, open))
}

/// `<region>|<secs>|<metric>:<count>|...`: what the match under way has added up in a region.
pub(crate) fn write_regional(regional: &Regional, index: usize) -> Option<String> {
    let counted = |metric: &Metric| regional.tally[index][*metric as usize] > 0;
    let count = |metric: Metric| format!("|{}:{}", metric.key(), regional.tally[index][metric as usize]);
    let rows: String = Metric::ALL.into_iter().filter(counted).map(count).collect();
    let secs = regional.secs[index] as u32;
    (secs > 0 || !rows.is_empty()).then(|| format!("{}|{secs}{rows}", STORY[index].region))
}

pub(crate) fn read_regional(line: &str, regional: &mut Regional) -> Option<()> {
    /// More than a match can hold.
    const MOST: u32 = 100_000;
    let mut fields = line.split('|');
    let index = story_index(fields.next()?.trim())?;
    regional.secs[index] = fields.next()?.trim().parse::<u32>().ok()?.min(7200) as f32;
    for field in fields {
        let Some((key, count)) = field.split_once(':') else { continue };
        let metric = Metric::ALL.into_iter().find(|metric| metric.key() == key.trim());
        if let (Some(metric), Ok(count)) = (metric, count.trim().parse::<u32>()) {
            regional.tally[index][metric as usize] = count.min(MOST);
        }
    }
    Some(())
}
