//! Down and revive in the running game: the sounds of its display, and script commands to set it up. The
//! rule is `pal_sim::down`, the display `pal_ui/src/downed.rs`; the display's state is filled in
//! `Extra::hud` (the player on screen) and `teams::Lineup::mates` (his team).
use crate::{
    autorun::Args,
    play::{Match, ME},
};
use pal_audio::UiSound;
use pal_core::{down::DownHelp, options::LessonPart, ActorId, HudState, InputFrame, ItemKind, Vec3};
use pal_input::{Act, Device, Input};
use pal_sim::{Sim, LAST_STRENGTH};
use pal_ui::DownBeat;

/// In his first matches the line about crawling stays as long as he is down.
const FIRST_MATCHES: u32 = 3;

/// Who is coming, and how to crawl: for the player on screen, every frame. `matches` = how many he has finished.
pub fn help(m: &Match, input: &Input, matches: u32, h: &mut HudState) {
    h.down_help = DownHelp::default();
    if h.down.is_none() {
        return;
    }
    h.down_help.coming = m.ai.as_ref().and_then(|ai| ai.coming_to(m.view_of));
    // whoever watches a mate cannot crawl for him
    if m.view_of == ME {
        h.down_help.crawl = move_keys(input);
        h.down_help.stays = matches < FIRST_MATCHES;
    }
}

/// The player's own keys for moving; on a controller it is always the left stick.
fn move_keys(input: &Input) -> Vec<LessonPart> {
    if input.using().device() == Device::Pad {
        return vec![LessonPart::Key("Left stick".into())];
    }
    let keys = [Act::Forward, Act::Left, Act::Back, Act::Right].map(|a| crate::hud::label(input, a));
    keys.into_iter().filter(|k| k != "--").map(LessonPart::Key).collect()
}

/// What a beat of the display sounds like.
pub fn sound(beat: DownBeat) -> UiSound {
    match beat {
        DownBeat::Down => UiSound::Down,
        DownBeat::DownLands => UiSound::DownLands,
        DownBeat::StakeFalls(left) => UiSound::StakeFalls(left),
        DownBeat::RingCloses => UiSound::RingCloses,
        DownBeat::RingBreaks => UiSound::RingBreaks,
        DownBeat::BackUp => UiSound::BackUp,
        DownBeat::MateDown => UiSound::MateDown,
    }
}

/// Scripts only: who holds the use key and looks at the nearest mate on the ground, whatever he thinks himself.
#[derive(Default)]
pub struct Helpers(Vec<ActorId>);

impl Helpers {
    pub fn before(&self, sim: &Sim, inputs: &mut [InputFrame]) {
        for id in &self.0 {
            let Some(input) = inputs.get_mut(*id as usize) else { continue };
            let (yaw, pitch) = look_at_fallen(sim, *id).unwrap_or((input.yaw, input.pitch));
            *input = InputFrame { yaw, pitch, use_held: true, ..Default::default() };
        }
    }
}

/// Yaw and pitch from the eyes of `id` to the nearest one who is down.
fn look_at_fallen(sim: &Sim, id: ActorId) -> Option<(f32, f32)> {
    let me = sim.actors.get(id as usize)?;
    let away = |a: &&pal_sim::Actor| a.mv.pos.distance_squared(me.mv.pos);
    let fallen = sim.actors.iter().filter(|a| a.id != id && a.down.is_some());
    let nearest = fallen.min_by(|a, b| away(a).total_cmp(&away(b)))?;
    let way = nearest.mv.pos + Vec3::Y * 0.3 - (me.mv.pos + Vec3::Y * 1.5);
    Some(pal_core::math::dir_to_yaw_pitch(way.try_normalize()?))
}

/// `knock ...`, see the list in autorun.rs.
pub fn cheat(m: &mut Match, a: &Args) -> Result<(), String> {
    let who = |text: &str, m: &Match| -> Result<usize, String> {
        text.parse().ok().filter(|i| *i < m.sim.actors.len()).ok_or(format!("knock: nobody has the number '{text}'"))
    };
    match a.s(1) {
        "on" | "off" => m.sim.downs = a.on(1),
        "strength" => {
            let i = who(a.s(2), m)?;
            let down = m.sim.actors[i].down.as_mut().ok_or("knock strength: he is not down")?;
            down.left = (a.num(3)? * 0.01).clamp(0.0, 1.0) * LAST_STRENGTH;
        }
        "help" => {
            let id = who(a.s(2), m)? as ActorId;
            let helpers = &mut m.extra.downs.0;
            helpers.retain(|h| *h != id);
            if a.on(3) {
                helpers.push(id);
            }
        }
        name => {
            let i = who(name, m)?;
            let by = if a.s(2).is_empty() { None } else { Some(who(a.s(2), m)? as ActorId) };
            let chest = m.sim.actors[i].mv.pos + Vec3::Y * 1.2;
            m.sim.harm(i as ActorId, by, 1000.0, chest, by.map(|_| ItemKind::AssaultRifle), true);
        }
    }
    Ok(())
}
