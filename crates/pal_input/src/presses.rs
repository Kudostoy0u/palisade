//! Did a press do anything, and how soon could the player see it?
//!
//! The host gives the state of its own player before and after each frame; the rules here say which change belongs to which action. Judged is
//! the state that the picture of that frame is drawn from, not the picture itself: a refusal that only shows a sign counts as no effect,
//! and what the display adds is not in the time.
use crate::actions::Act;
use glam::*;
use pal_core::{ActionKind, MoveMode, PieceKind, Screen};

/// Pictures after which a press has had no effect.
pub const PATIENCE: u32 = 30;

/// What can be seen of the own player, after a frame.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Seen {
    pub screen: Screen, pub mode: MoveMode, /// m/s in the world, and the direction the player looks in
    pub vel: Vec3, pub yaw: f32,
    pub sprint: bool, pub crouch: bool, /// 0..1
    pub ads: f32, /// running action and how many have been started so far
    pub action: ActionKind, pub started: u32, pub shots: u32, pub hits: u32, /// 0 = pickaxe
    pub slot: u8, /// anything that changes when the slots or the ammunition do
    pub items: u64, pub piece: Option<PieceKind>, pub rotation: u8, pub material: u8, /// None = not editing, else the chosen cells
    pub edit: Option<u16>, /// 0..1 of a hold on "use", and uses completed so far
    pub use_t: f32, pub uses: u32,
}

/// Has the press of `a` shown by `now`? `at` is the state when the button went down, `last` the one a frame before `now`. None: an action
/// that is not judged, because its effect is not in `Seen`.
pub fn shows(a: Act, at: &Seen, last: &Seen, now: &Seen) -> Option<bool> {
    use ActionKind as K;
    let started = |k: &[ActionKind]| now.started != at.started && k.contains(&now.action);
    // Faster than before in the direction of the key, as the player stood when he pressed it.
    let pushed = |x: f32, z: f32| (now.vel - at.vel).dot(Quat::from_rotation_y(at.yaw) * vec3(x, 0.0, z)) > 0.15;
    let other_screen = now.screen != at.screen;
    Some(match a {
        Act::Forward => pushed(0.0, -1.0), Act::Back => pushed(0.0, 1.0), Act::Left => pushed(-1.0, 0.0), Act::Right => pushed(1.0, 0.0),
        // A landing also changes the speed upwards; only going up counts.
        Act::Jump => now.mode != at.mode || now.vel.y > 1.0 && now.vel.y > last.vel.y + 0.5,
        Act::Sprint => now.sprint != at.sprint, Act::Crouch => now.crouch != at.crouch,
        Act::Fire => now.shots != at.shots || now.edit != at.edit || now.started != at.started && !matches!(now.action, K::None | K::Swap | K::Open | K::Celebrate),
        Act::Ads => if at.ads > 0.99 { now.ads < 0.99 } else { now.ads > last.ads },
        Act::Reload => started(&[K::Reload, K::ReloadShell]),
        Act::Use => now.use_t > last.use_t || now.uses != at.uses || now.items != at.items || now.mode != at.mode || started(&[K::Open]),
        Act::Pickaxe | Act::Slot1 | Act::Slot2 | Act::Slot3 | Act::Slot4 | Act::Slot5 | Act::NextItem | Act::PrevItem => now.slot != at.slot || at.piece.is_some() && now.piece.is_none(),
        Act::Drop => now.items != at.items,
        Act::BuildMode | Act::Wall | Act::Floor | Act::Ramp | Act::Pyramid => now.piece != at.piece || started(&[K::PlacePiece]),
        // Outside build mode both are remembered, but nothing of it is drawn.
        Act::Rotate => now.piece.is_some() && now.rotation != at.rotation, Act::Material => now.piece.is_some() && now.material != at.material,
        Act::Edit => now.edit.is_some() != at.edit.is_some() || started(&[K::EditPiece]),
        Act::Map | Act::Inventory | Act::Menu => other_screen,
        _ => return None,
    })
}

struct Open { act: Act, t: f32, at: Seen, pictures: u32, ms: f32 }
/// One judged press.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Judged { pub act: Act, /// when the button went down, in the seconds of the host
    pub t: f32, /// pictures until it showed, 1 = the very next one; None = no effect
    pub effect: Option<u32>, /// the same as time
    pub ms: f32 }
impl std::fmt::Display for Judged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "PRESS {} t={:.2} effect=", self.act.name(), self.t)?; match self.effect { Some(n) => write!(f, "{n}"), None => write!(f, "none") } }
}

/// All presses of a run.
#[derive(Default)]
pub struct Presses { open: Vec<Open>, pub judged: Vec<Judged>, last: Option<Seen>, /// presses of actions that are not judged
    pub skipped: u32 }
impl Presses {
    /// A button goes down at `t`, before the frame is made.
    pub fn press(&mut self, act: Act, t: f32, now: Seen) {
        if shows(act, &now, &now, &now).is_none() { self.skipped += 1 } else { self.open.push(Open { act, t, at: now, pictures: 0, ms: 0.0 }) }
    }
    /// After every frame, with the state it was drawn from. Returns what has been decided now.
    pub fn see(&mut self, now: Seen, dt: f32) -> &[Judged] {
        let from = self.judged.len(); let last = self.last.unwrap_or(now); let done = &mut self.judged;
        self.open.retain_mut(|p| {
            p.pictures += 1; p.ms += dt * 1e3; let effect = if shows(p.act, &p.at, &last, &now) == Some(true) { Some(p.pictures) } else if p.pictures >= PATIENCE { None } else { return true };
            done.push(Judged { act: p.act, t: p.t, effect, ms: p.ms }); false
        });
        self.last = Some(now); self.judged.get(from..).unwrap_or_default()
    }
    /// For the summary of a run: how many, which ones did nothing, and the time to the first changed picture. `undecided`: the run ended first.
    pub fn json(&self) -> String {
        let none: Vec<String> = self.judged.iter().filter(|j| j.effect.is_none()).map(|j| format!("\"{} {:.2}\"", j.act.name(), j.t)).collect();
        let good = || self.judged.iter().filter(|j| j.effect.is_some()); let ms: Vec<f32> = good().map(|j| j.ms).collect(); let pictures: Vec<f32> = good().filter_map(|j| j.effect).map(|n| n as f32).collect();
        format!("{{\"judged\":{},\"no_effect\":{},\"no_effect_list\":[{}],\"undecided\":{},\"not_judged\":{},\"pictures\":{},\"ms\":{}}}", self.judged.len(), none.len(), none.join(","), self.open.len(), self.skipped, crate::latency::stat(&pictures), crate::latency::stat(&ms))
    }
}

#[cfg(test)]
mod t { use super::*; use crate::actions::{ACTS, Device};
    const DT: f32 = 1.0 / 60.0;
    fn run(a: Act, at: Seen, frames: &[Seen]) -> Vec<Judged> { let mut p = Presses::default(); p.see(at, DT); p.press(a, 1.0, at); for f in frames { p.see(*f, DT); } p.judged }

    #[test] fn effect_counts_pictures_and_time() {
        let s = Seen::default(); let c = Seen { crouch: true, ..s }; let v = run(Act::Crouch, s, &[s, c, c]); assert_eq!(v.len(), 1); assert_eq!(v[0].effect, Some(2)); assert!((v[0].ms - 33.33).abs() < 0.1);
        assert_eq!(v[0].to_string(), "PRESS Crouch t=1.00 effect=2");
        let v = run(Act::Slot1, s, &[s; 40]); assert_eq!((v.len(), v[0].effect), (1, None)); assert_eq!(v[0].to_string(), "PRESS Slot1 t=1.00 effect=none");
    }
    #[test] fn standing_still_no_action_shows() { let s = Seen { vel: vec3(3.0, 0.0, 1.0), ads: 0.5, use_t: 0.3, started: 4, action: ActionKind::Fire, ..Default::default() }; for a in ACTS { assert_ne!(shows(*a, &s, &s, &s), Some(true), "{a:?}") } }
    #[test] fn only_the_change_that_belongs_to_it() {
        let s = Seen::default(); let no = |a, f: Seen| assert_eq!(run(a, s, &[f]).len(), 0, "{a:?} {f:?}"); let yes = |a, f: Seen| assert_eq!(run(a, s, &[f]).first().and_then(|j| j.effect), Some(1), "{a:?} {f:?}");
        let begun = |action| Seen { action, started: 1, ..s };
        no(Act::Reload, begun(ActionKind::Fire)); yes(Act::Reload, begun(ActionKind::ReloadShell)); no(Act::Fire, begun(ActionKind::Swap)); yes(Act::Fire, begun(ActionKind::Swing)); yes(Act::Fire, begun(ActionKind::PlacePiece));
        no(Act::Jump, Seen { crouch: true, ..s }); yes(Act::Jump, Seen { vel: Vec3::Y * 6.0, ..s }); yes(Act::Wall, Seen { piece: Some(PieceKind::Wall), ..s }); yes(Act::Map, Seen { screen: Screen::Map, ..s });
        no(Act::Rotate, Seen { rotation: 1, ..s }); yes(Act::Rotate, Seen { rotation: 1, piece: Some(PieceKind::Ramp), ..s });
        // Looking along -Z: forward is -Z, right +X. After a quarter turn to the left forward is -X.
        yes(Act::Forward, Seen { vel: Vec3::NEG_Z, ..s }); no(Act::Forward, Seen { vel: Vec3::Z, ..s }); yes(Act::Right, Seen { vel: Vec3::X, ..s });
        let left = Seen { yaw: std::f32::consts::FRAC_PI_2, ..s }; assert_eq!(run(Act::Forward, left, &[Seen { vel: Vec3::NEG_X, ..left }]).len(), 1);
    }
    #[test] fn a_landing_is_not_a_jump_and_letting_go_is_not_aiming() {
        let fall = Seen { vel: Vec3::Y * -9.0, ..Default::default() }; let stand = Seen::default(); assert!(run(Act::Jump, fall, &[stand, stand]).is_empty());
        let s = |ads| Seen { ads, ..Default::default() }; assert_eq!(run(Act::Ads, s(0.6), &[s(0.5), s(0.4), s(0.45)])[0].effect, Some(3)); assert_eq!(run(Act::Ads, s(1.0), &[s(1.0), s(0.9)])[0].effect, Some(2));
    }
    #[test] fn every_action_of_play_is_judged() {
        let s = Seen::default(); let known = [Act::Fullscreen, Act::Perf, Act::Screenshot, Act::Gesture]; let mut p = Presses::default();
        for a in ACTS { let judged = shows(*a, &s, &s, &s).is_some(); assert_eq!(judged, a.layers(Device::Keys) & crate::layer::PLAY != 0 && !known.contains(a), "{a:?}"); p.press(*a, 0.0, s) }
        assert_eq!(p.open.len() + p.skipped as usize, ACTS.len());
    }
    #[test] fn summary_is_complete() {
        let s = Seen::default(); let mut p = Presses::default(); assert!(p.json().contains("\"judged\":0")); p.press(Act::Crouch, 0.5, s); p.press(Act::Slot2, 0.5, s); for _ in 0..PATIENCE { p.see(Seen { crouch: true, ..s }, DT); } p.press(Act::Jump, 1.0, s);
        let j = p.json(); assert!(j.contains("\"judged\":2,\"no_effect\":1,\"no_effect_list\":[\"Slot2 0.50\"],\"undecided\":1,\"not_judged\":0,\"pictures\":{\"n\":1,\"p50\":1.00,\"p95\":1.00"), "{j}");
    }
}
