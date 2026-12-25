//! The double-barrel shotgun and the six-shot launcher: every beat of a reload is there and belongs to that gun, a charge is not taken for a rocket or a hand grenade.
use pal_audio::{*, sfx::Sfx}; use pal_core::*;
fn rig(voice: GunVoice) -> Audio { let mut a = Audio::offline_shared(false); a.set_ambience(0.0); a.stand_in(ItemKind::TacShotgun, Some(voice)); go(&mut a, 0.2); a }
fn go(a: &mut Audio, secs: f32) -> Vec<f32> {
    let l = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }; let amb = Ambient { storm_dist: 9999.0, ..Ambient::default() }; let s = Settings { volume: 0.8, music: 0.0, ..Settings::default() };
    let (mut b, mut out) = ([0f32; 1600], vec![]); for _ in 0..(secs * 60.0).round() as usize { a.update_dt(1.0 / 60.0, &l, &s, MusicMood::None, &amb); a.render(&mut b); out.extend(b.chunks(2).map(|c| (c[0] + c[1]) * 0.5)) } out
}
/// Everything that starts to sound because of these events
fn heard(a: &mut Audio, ev: &[GameEvent]) -> Vec<Sfx> { a.trace = Some(vec![]); for e in ev { a.event(e, 0) } a.trace.take().unwrap_or_default() }
const GUN: ItemKind = ItemKind::TacShotgun; const ME: Vec3 = vec3(0.0, 1.5, 0.0);

#[test] fn the_double_barrel_drops_its_cases_when_it_is_opened() {
    let mut a = rig(GunVoice::DoubleBarrel); let fire = GameEvent::Shot { actor: 0, item: GUN, muzzle: ME, dir: Vec3::X }; let shot = heard(&mut a, &[fire]); assert!(shot.contains(&Sfx::ShotDouble) && !shot.contains(&Sfx::ShellHull) && !shot.contains(&Sfx::CaseSoft), "{shot:?}"); go(&mut a, 1.0);
    a.event(&GameEvent::Footstep { actor: 0, pos: Vec3::ZERO, surface: Surface::Concrete, loud: 0.1 }, 0); let open = heard(&mut a, &[GameEvent::ReloadStart { actor: 0, item: GUN, pos: ME }]);
    for (id, n) in [(Sfx::OpenDouble, 1), (Sfx::LoadDouble, 1), (Sfx::ShutDouble, 1), (Sfx::ShellHull, 2)] { assert_eq!(open.iter().filter(|x| **x == id).count(), n, "{id:?} in {open:?}") }
    // lever and hinge, first shell, second shell, shut: something sharp at each of these moments, and calm once the gun is ready
    let v = go(&mut a, 2.6); let peak = |a: f32, b: f32| v[(a * 48e3) as usize..(b * 48e3) as usize].iter().fold(0.0f32, |m, x| m.max(x.abs())); let beats = [peak(0.0, 0.35), peak(1.32, 1.5), peak(1.92, 2.1), peak(2.2, 2.34)]; println!("double: peaks of the four beats {beats:.3?}, between them {:.3}", peak(1.18, 1.32)); assert!(beats.iter().all(|b| *b > 3.0 * peak(1.18, 1.32)), "{beats:?}");
    let end = heard(&mut a, &[GameEvent::ReloadEnd { actor: 0, item: GUN, pos: ME }]); assert!(end.is_empty(), "the bolt was heard already: {end:?}");
    // an enemy's cases are not heard at the player's feet
    let other = heard(&mut a, &[GameEvent::ReloadStart { actor: 5, item: GUN, pos: vec3(9.0, 1.5, 0.0) }]); assert!(!other.contains(&Sfx::ShellHull) && other.contains(&Sfx::OpenDouble), "{other:?}");
}
#[test] fn the_launcher_is_loaded_charge_by_charge() {
    let mut a = rig(GunVoice::GrenadeLauncher); assert_eq!(heard(&mut a, &[GameEvent::ReloadStart { actor: 0, item: GUN, pos: ME }]), vec![Sfx::OpenLobber]); go(&mut a, 0.6);
    for _ in 0..6 { assert_eq!(heard(&mut a, &[GameEvent::ReloadShell { actor: 0, pos: ME }]), vec![Sfx::LoadLobber]); go(&mut a, 0.6); }
    assert_eq!(heard(&mut a, &[GameEvent::ReloadEnd { actor: 0, item: GUN, pos: ME }]), vec![Sfx::ShutLobber]);
    // other guns that are loaded one by one keep their own sounds
    a.stand_in(GUN, None); go(&mut a, 0.6); assert_eq!(heard(&mut a, &[GameEvent::ReloadStart { actor: 0, item: GUN, pos: ME }, GameEvent::ReloadShell { actor: 0, pos: ME }, GameEvent::ReloadEnd { actor: 0, item: GUN, pos: ME }]), vec![Sfx::SwapSoft, Sfx::ShellInsert, Sfx::PumpRack]);
}
/// Fast enough for a rocket, but no motor; it lands on what it lands on; it bursts, and a rocket still explodes.
#[test] fn a_charge_is_neither_rocket_nor_hand_grenade() {
    let mut a = rig(GunVoice::GrenadeLauncher); let v = vec3(40.0, 4.0, 0.0); let mut p = vec3(2.0, 1.5, -6.0); let mut all = heard(&mut a, &[GameEvent::Shot { actor: 5, item: GUN, muzzle: p, dir: Vec3::X }]); assert!(all.contains(&Sfx::ShotLobber));
    for _ in 0..12 { p += v / 60.0; all.extend(heard(&mut a, &[GameEvent::ProjectileTrail { pos: p, vel: v }])); a.trace = Some(vec![]); go(&mut a, 1.0 / 60.0); all.extend(a.trace.take().unwrap_or_default()) } assert!(!all.contains(&Sfx::LoopRocket), "{all:?}");
    assert_eq!(heard(&mut a, &[GameEvent::GrenadeBounce { pos: p }]), vec![Sfx::ChargeGround]);
    for (s, id) in [(Surface::Metal, Sfx::ChargeMetal), (Surface::Wood, Sfx::ChargeWood), (Surface::Brick, Sfx::ChargeStone), (Surface::Sand, Sfx::ChargeGround)] { a.trace = Some(vec![]); a.charge_bounce(p, s, 9.0, 0.0); assert_eq!(a.trace.take().unwrap_or_default(), vec![id]) }
    let burst = heard(&mut a, &[GameEvent::Explosion { pos: p, radius: 4.0 }]); assert!(burst.contains(&Sfx::ChargeBurst) && !burst.contains(&Sfx::Explosion), "{burst:?}"); let rocket = heard(&mut a, &[GameEvent::Explosion { pos: p, radius: 6.0 }]); assert!(rocket.contains(&Sfx::Explosion) && !rocket.contains(&Sfx::ChargeBurst), "{rocket:?}");
    a.charge_bounce(vec3(f32::NAN, 0.0, 0.0), Surface::Wood, 3.0, 0.0); a.charge_bounce(p, Surface::Wood, f32::INFINITY, 0.0);
}
/// It may go off on a person before it ever touched the ground: from then on nothing ticks, however much of its fuse is left.
#[test] fn the_warning_ends_with_the_blast() {
    let mut a = rig(GunVoice::GrenadeLauncher); let p = vec3(1.0, 1.0, -4.0); a.event(&GameEvent::Shot { actor: 5, item: GUN, muzzle: p, dir: Vec3::X }, 0); let mut n = 0; let mut all = vec![]; a.trace = Some(vec![]); go(&mut a, 0.6); all.extend(a.trace.take().unwrap_or_default()); a.ticking(|_, _| n += 1); assert!(all.contains(&Sfx::FuseTick) && n == 1, "{all:?} {n}");
    a.event(&GameEvent::Explosion { pos: p + vec3(0.5, 0.0, 0.3), radius: 4.0 }, 0); a.trace = Some(vec![]); go(&mut a, 1.6); let after = a.trace.take().unwrap_or_default(); n = 0; a.ticking(|_, _| n += 1); assert!(!after.contains(&Sfx::FuseTick) && n == 0, "{after:?} {n}");
}
/// Its blast is smaller than the rocket's, near and far, and the shot itself is a thump: less above 2 kHz than any other gun.
#[test] fn the_launcher_thumps_and_bursts_small() {
    let blast = |radius: f32, charge: bool, d: f32| { let mut a = rig(GunVoice::GrenadeLauncher); let p = vec3(0.0, 1.0, -d); if charge { a.event(&GameEvent::Shot { actor: 5, item: GUN, muzzle: p, dir: Vec3::X }, 0); a.event(&GameEvent::Swap { actor: 5, item: ItemKind::Wood, pos: p }, 0); go(&mut a, 1.8); } a.event(&GameEvent::Explosion { pos: p, radius }, 0); let v = go(&mut a, 1.8); (dsp::loudness(&v, 0.05), dsp::loudness(&v, 0.0)) };
    for d in [20.0f32, 120.0] { let (c, r) = (blast(4.0, true, d), blast(6.0, false, d)); println!("blast at {d} m, loudest 50 ms and whole: charge {:.1} {:.1}, rocket {:.1} {:.1} dB", c.0, c.1, r.0, r.1); assert!(c.0 < r.0 - 1.5 && c.1 < r.1 - 3.0, "{c:?} {r:?}") }
    let high = |id: Sfx| { let c = bank::render_clip(id, 0); let f: Vec<f32> = c.data.iter().map(|x| *x as f32 * c.scale).collect(); let e = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>(); 10.0 * (e(&dsp::S(f.clone()).hp(2000.0).0) / e(&f)).log10() };
    let l = high(Sfx::ShotLobber); for g in [Sfx::ShotDouble, Sfx::ShotPump, Sfx::ShotSpas, Sfx::ShotLauncher, Sfx::ShotAr, Sfx::ShotRevolver] { println!("share above 2 kHz: launcher {l:.1} dB, {g:?} {:.1}", high(g)); assert!(l < high(g) - 2.0, "{g:?}") }
}
/// Whoever reads the next circle off the Squall Table hears the sign; nobody learns that somebody else knows.
#[test] fn the_squall_table_answers_only_its_reader() {
    let mut a = rig(GunVoice::DoubleBarrel); let read = |actor| GameEvent::Sandbox(SandboxEvent::SquallSeen { actor, pos: vec3(1.0, 0.0, -1.0) });
    assert_eq!(heard(&mut a, &[read(0)]), vec![Sfx::SquallRead]); assert!(heard(&mut a, &[read(5)]).is_empty());
}
