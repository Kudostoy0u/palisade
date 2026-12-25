//! Gestures between the crates: the open wheel for the interface, the small sounds of everybody who performs near the camera, and the
//! dust that comes out of his clothes.
//!
//! The rules are in `pal_sim/src/emotes.rs`, the key in `pal_input/src/gesture.rs`, the wheel in `pal_ui/src/emote_wheel.rs`.
use crate::scene::ActorVis;
use pal_core::{skeleton::J, *};
use pal_input::{Input, Prefs, GESTURE_SLOTS};
use pal_sim::{Sim, DT};

/// Metres in front of the camera from which the figure on Home sounds: nearer than he stands, the noises are small.
const HOME_EAR: f32 = 1.5;

/// Where a cough comes out, metres from the head joint in the axes of the head: it goes down with him when he bows.
const MOUTH: Vec3 = Vec3::new(0.0, 0.02, -0.19);

/// Kettle's On: from when to when he has the hot cup before his chest (seconds of a round), a wisp of steam every so many seconds, and how
/// high the rim is over the foot of the cup, metres.
const HOT: std::ops::Range<f32> = 5.10..9.00;
/// Tilted further than this (cosine) he drinks, and no steam comes out of the cup.
const LEVEL: f32 = 0.93;
const WISP: f32 = 0.20;
const RIM: Vec3 = Vec3::new(0.0, 0.10, 0.0);

/// Key of the wheel's places in the settings file: names of the gestures, up first, then clockwise, `-` for an empty place.
const PLACES: &str = "gestures";
/// Key of the gesture performed last, which a tap repeats. None there: he has never started one.
const LAST: &str = "gesture_last";

/// What lies on the wheel: as the player has saved it, otherwise the eight that everybody has.
pub fn places(prefs: &Prefs) -> [Option<Emote>; GESTURE_SLOTS] {
    let Some(words) = prefs.extra(PLACES) else { return FIRST_WHEEL.map(Some) };
    let mut names = words.split(',');
    std::array::from_fn(|_| names.next().and_then(Emote::parse).filter(|emote| emote.ready()))
}

/// Puts a gesture on a place of the wheel, or empties it. It leaves the place where it was before.
pub fn put(prefs: &mut Prefs, place: usize, emote: Option<Emote>) {
    let mut now = places(prefs);
    if place >= now.len() {
        return;
    }
    now.iter_mut().filter(|slot| emote.is_some() && **slot == emote).for_each(|slot| *slot = None);
    now[place] = emote;
    let names: Vec<&str> = now.iter().map(|slot| slot.map_or("-", |emote| emote.def().id)).collect();
    prefs.set_extra(PLACES, &names.join(","));
}

/// Keeps the gesture performed last from one start of the game to the next.
pub fn remember(prefs: &mut Prefs, input: &mut Input) {
    let saved = prefs.extra(LAST).and_then(Emote::parse);
    match input.last_gesture {
        None => input.last_gesture = saved,
        Some(last) if saved != Some(last) => prefs.set_extra(LAST, last.def().id),
        Some(_) => {}
    }
}

/// The wheel as the interface draws it, while the gesture key is held.
pub fn wheel(input: &Input) -> Option<EmoteWheel> {
    let hint = input.last_gesture.is_none();
    input.gesture_wheel().map(|w| EmoteWheel { slots: input.gesture_slots, pick: w.pick, pointer: w.pointer, hint })
}

/// Sounds that fell into the last `ticks` ticks, with the places of their performers' feet. Heard no further than [`EMOTE_EARSHOT`] from `ear`.
pub fn sounds(sim: &Sim, ticks: u32, ear: Vec3) -> Vec<(EmoteSound, Vec3)> {
    let mut out = vec![];
    for a in &sim.actors {
        let Some(pose) = a.gesture.now.map(|p| p.pose) else { continue };
        if a.mv.pos.distance(ear) > EMOTE_EARSHOT {
            continue;
        }
        let before = pose.t - ticks as f32 * DT;
        out.extend(pose.emote.def().sounds_between(before, pose.t).map(|s| (s, a.mv.pos)));
    }
    out
}

/// Dust Off in the last `ticks` ticks: `puff(where, away from the body, a cough)` for every pat of his right hand and every cough. `drawn` are
/// the figures of `sim.actors`, in the same order.
pub fn dust(sim: &Sim, ticks: u32, drawn: &[ActorVis], mut puff: impl FnMut(Vec3, Vec3, bool)) {
    for (actor, vis) in sim.actors.iter().zip(drawn) {
        let Some(pose) = actor.gesture.now.map(|now| now.pose).filter(|pose| pose.emote == Emote::DustOff) else { continue };
        let yaw = actor.gesture.body_yaw(actor.mv.yaw);
        // he stands still while he performs, so the simulation knows where he is drawn
        let body = Mat4::from_translation(actor.mv.pos) * Mat4::from_rotation_y(yaw);
        let place = |joint: J, off: Vec3| vis.anim.joints.get(joint as usize).map(|m| body.transform_point3(m.transform_point3(off)));
        let (Some(hand), Some(chest), Some(mouth)) = (place(J::HandR, Vec3::ZERO), place(J::Chest, Vec3::ZERO), place(J::Head, MOUTH)) else { continue };
        let ahead = math::yaw_dir(yaw);
        for sound in pose.emote.def().sounds_between(pose.t - ticks as f32 * DT, pose.t) {
            match sound {
                EmoteSound::Pat => puff(hand, (hand - chest).with_y(0.0).normalize_or(ahead), false),
                EmoteSound::Cough => puff(mouth, ahead, true),
                _ => {}
            }
        }
    }
}

/// Steam over the cup of everybody who holds one, in the last `ticks` ticks: `wisp(middle of the rim)`. `drawn` as for [`dust`].
pub fn steam(sim: &Sim, ticks: u32, drawn: &[ActorVis], mut wisp: impl FnMut(Vec3)) {
    for (actor, vis) in sim.actors.iter().zip(drawn) {
        let Some(pose) = actor.gesture.now.map(|now| now.pose).filter(|pose| pose.emote == Emote::KettlesOn) else { continue };
        let before = pose.t - ticks as f32 * DT;
        let due = (pose.t / WISP).floor() > (before / WISP).floor();
        if !due || !HOT.contains(&pose.emote.def().phase(pose.t)) {
            continue;
        }
        let body = Mat4::from_translation(actor.mv.pos) * Mat4::from_rotation_y(actor.gesture.body_yaw(actor.mv.yaw));
        if let Some(cup) = vis.anim.emote_props().into_iter().find(|thing| thing.mesh == "emote/cup") {
            let cup = body * cup.at;
            if cup.y_axis.y > LEVEL * cup.y_axis.length() {
                wisp(cup.transform_point3(RIM));
            }
        }
    }
}

/// The sounds of the figure on Home between two pictures: gesture and second `before` and `now`, heard a step in front of the camera.
pub fn at_home(before: Option<(Emote, f32)>, now: Option<(Emote, f32)>, cam: &scene::Camera, mut play: impl FnMut(EmoteSound, Vec3)) {
    let Some((emote, t)) = now else { return };
    let since = before.filter(|(old, at)| *old == emote && *at <= t).map_or(0.0, |(_, at)| at);
    let place = cam.pos + cam.fwd() * HOME_EAR - Vec3::Y * 1.2;
    emote.def().sounds_between(since, t).for_each(|sound| play(sound, place));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_places_of_the_wheel_are_kept() {
        let mut prefs = Prefs::default();
        assert_eq!(places(&prefs), FIRST_WHEEL.map(Some));
        put(&mut prefs, 3, Some(Emote::BellBuoy));
        put(&mut prefs, 5, Some(Emote::BilgePump));
        put(&mut prefs, 7, None);
        put(&mut prefs, 99, Some(Emote::AllClear));
        let (again, _) = Prefs::parse_bytes(prefs.text().as_bytes());
        let now = places(&again);
        assert_eq!((now[0], now[3], now[5], now[7]), (None, Some(Emote::BellBuoy), Some(Emote::BilgePump), None));
        prefs.set_extra(PLACES, "nonsense,,all_clear");
        assert_eq!(places(&prefs)[..3], [None, None, Some(Emote::AllClear)]);
    }

    #[test]
    fn a_tap_repeats_the_last_gesture_of_yesterday() {
        let (mut prefs, mut input) = (Prefs::default(), Input::new());
        remember(&mut prefs, &mut input);
        assert_eq!(input.last_gesture, None);
        input.last_gesture = Some(Emote::BellBuoy);
        remember(&mut prefs, &mut input);
        let (mut again, _) = Prefs::parse_bytes(prefs.text().as_bytes());
        let mut tomorrow = Input::new();
        remember(&mut again, &mut tomorrow);
        assert_eq!(tomorrow.last_gesture, Some(Emote::BellBuoy));
    }
}
