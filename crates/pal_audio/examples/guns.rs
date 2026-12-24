//! Pilot reels of the real gun types, through the real event path and mixer. Silent; writes shots/pal_audio/listen/gun_*.wav + spectrograms and prints numbers.
use pal_audio::*; use pal_core::*; use std::path::Path; mod common; use common::*;
struct Reel { a: Audio, out: Vec<f32>, l: Listener, amb: Ambient, marks: Vec<(String, usize)> }
impl Reel {
    fn new() -> Reel { let mut a = Audio::offline_sfx(); a.set_ambience(0.3); Reel { a, out: vec![], l: Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }, amb: Ambient { storm_dist: 9999.0, forest: 0.4, ..Ambient::default() }, marks: vec![] } }
    fn go(&mut self, secs: f32) { let mut b = [0f32; 1600]; let st = Settings { volume: 0.8, music: 0.0, ..Settings::default() }; for _ in 0..(secs * 60.0).round() as usize { self.a.update_dt(1.0 / 60.0, &self.l, &st, MusicMood::None, &self.amb); self.a.render(&mut b); self.out.extend_from_slice(&b) } }
    fn ev(&mut self, e: GameEvent, wait: f32) { self.a.event(&e, 0); self.go(wait) }
    fn mark(&mut self, n: &str) { self.marks.push((n.into(), self.out.len() / 2)) }
    fn save(self, name: &str) {
        let m: Vec<f32> = self.out.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect(); println!("\n{name}: {:.1} s\n{:<22}{:>6}{:>8}{:>8}   dB against pink noise at 63 125 250 500 1k 2k 4k 8k 14k", m.len() as f32 / 48e3, "", "at", "50 ms", "peak");
        for (i, (n, at)) in self.marks.iter().enumerate() { let to = self.marks.get(i + 1).map_or(m.len(), |x| x.1); let v = &m[*at..to.min(at + 48_000)]; let pk = self.out[at * 2..to * 2].iter().fold(0.0f32, |a, x| a.max(x.abs())); let b: Vec<f32> = [63.0f32, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 14000.0].iter().map(|f| { let x = dsp::S(v.to_vec()).bp(*f, 1.4).0; dsp::to_db((x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()) }).collect(); let mean = b.iter().sum::<f32>() / 9.0; println!("{n:<22}{:>5.1}s{:>8.1}{:>8.1}   {}", *at as f32 / 48e3, dsp::loudness(v, 0.05), dsp::to_db(pk), b.iter().map(|x| format!("{:>4.0}", x - mean)).collect::<String>()) }
        let d = Path::new("shots/pal_audio/listen"); if let Err(e) = std::fs::create_dir_all(d) { eprintln!("{e}"); return } wav(&d.join(format!("{name}.wav")), 2, &self.out); picture(&name.replace('_', " "), &m, 1500).save(&d.join(format!("{name}.png")));
    }
}
fn main() {
    use GameEvent::*; let me = vec3(0.0, 1.5, 0.0); let item = ItemKind::AssaultRifle; let shot = |actor, d: f32| Shot { actor, item, muzzle: if actor == 0 { me } else { vec3(d * 0.5, 1.5, -d * 0.866) }, dir: Vec3::Z };
    for (name, voice, rate, reload) in [("gun_1_battle_rifle", Some(GunVoice::BattleRifle), 5.5f32, 2.3f32)] {
        let mut r = Reel::new(); r.a.stand_in(item, voice); let floor = |r: &mut Reel, surface| r.ev(Footstep { actor: 0, pos: Vec3::ZERO, surface, loud: 0.1 }, 0.4); let gap = 1.0 / rate; r.go(0.5); floor(&mut r, Surface::Concrete);
        r.mark("equip"); r.ev(Swap { actor: 0, item, pos: me }, 1.0); r.mark("single shot"); r.ev(shot(0, 0.0), 2.0); r.mark("single shot"); r.ev(shot(0, 0.0), 2.0); r.mark("burst of ten"); for _ in 0..10 { r.ev(shot(0, 0.0), gap) } r.go(2.0);
        r.mark("empty"); r.ev(DryFire { actor: 0 }, 0.35); r.ev(DryFire { actor: 0 }, 0.8); r.mark("reload"); for _ in 0..2 { r.ev(ReloadStart { actor: 0, item, pos: me }, reload); r.ev(ReloadEnd { actor: 0, item, pos: me }, 0.8) }
        floor(&mut r, Surface::Grass); r.mark("single shot on grass"); r.ev(shot(0, 0.0), 2.0); for d in [25.0, 100.0, 300.0] { r.mark(&format!("single, {d} m")); r.ev(shot(7, d), 2.2); r.mark(&format!("burst, {d} m")); for _ in 0..10 { r.ev(shot(7, d), gap) } r.go(2.2) }
        r.amb.indoors = 1.0; r.go(0.6); r.mark("indoors"); r.ev(shot(0, 0.0), 1.6); r.mark("burst indoors"); for _ in 0..5 { r.ev(shot(0, 0.0), gap) } r.go(1.5); r.save(name)
    }
    // the minigun: spin up, stream, let go; the same from 30, 100 and 300 m
    let mut r = Reel::new(); r.a.stand_in(item, Some(GunVoice::Minigun)); r.go(0.5); r.ev(Footstep { actor: 0, pos: Vec3::ZERO, surface: Surface::Concrete, loud: 0.1 }, 0.4); r.mark("equip"); r.ev(Swap { actor: 0, item, pos: me }, 1.2);
    for (actor, d) in [(0, 0.0f32), (7, 30.0), (7, 100.0), (7, 300.0)] { let pos = if actor == 0 { me } else { vec3(d * 0.5, 1.5, -d * 0.866) }; r.mark(&format!("spin up, {d} m")); r.a.spin(actor, pos, true, 0); r.go(0.9); r.mark(&format!("stream, {d} m")); let mut due = 0.0f32; for _ in 0..150 { due += 16.0 / 60.0; if due >= 1.0 { due -= 1.0; r.a.event(&shot(actor, d), 0) } r.go(1.0 / 60.0) } r.mark(&format!("run down, {d} m")); r.a.spin(actor, pos, false, 0); r.go(2.4) }
    r.mark("empty"); r.ev(DryFire { actor: 0 }, 0.8); r.save("gun_2_minigun");
    // the rocket launcher: launch, flight past the player, blast; from afar; reload, equip, empty
    let item = ItemKind::Launcher; let mut r = Reel::new(); r.a.stand_in(item, Some(GunVoice::Rocket)); r.go(0.5); r.mark("equip"); r.ev(Swap { actor: 0, item, pos: me }, 1.2);
    let fly = |r: &mut Reel, from: Vec3, to: Vec3| { let v = (to - from).normalize() * 60.0; for f in 0..from.distance(to) as usize { r.ev(ProjectileTrail { pos: from + v * (f as f32 / 60.0), vel: v }, 1.0 / 60.0) } r.ev(Explosion { pos: to, radius: 6.0 }, 2.6) };
    for (n, actor, from, to) in [("own, blast at 70 m", 0, me, vec3(0.0, 0.5, -70.0)), ("own, blast at 25 m", 0, me, vec3(5.0, 0.5, -24.0)), ("past me from 60 m", 7, vec3(-60.0, 3.0, -6.0), vec3(50.0, 0.5, -5.0)), ("launch at 150 m", 7, vec3(90.0, 2.0, -120.0), vec3(20.0, 0.5, -140.0))] { r.mark(n); r.a.event(&Shot { actor, item, muzzle: from, dir: Vec3::Z }, 0); fly(&mut r, from, to) }
    r.mark("reload"); for _ in 0..2 { r.ev(ReloadStart { actor: 0, item, pos: me }, 2.8); r.ev(ReloadEnd { actor: 0, item, pos: me }, 0.8) } r.mark("empty"); r.ev(DryFire { actor: 0 }, 0.8); r.save("gun_3_rocket_launcher");
    // every shoulder gun one after the other: draw, one shot, its own rhythm for a second, 100 m away, reload
    use GunVoice::*; use ItemKind as I; let mut r = Reel::new(); r.go(0.5); r.ev(Footstep { actor: 0, pos: Vec3::ZERO, surface: Surface::Concrete, loud: 0.1 }, 0.4);
    for (n, item, voice, rate, burst, reload) in [("assault rifle", I::AssaultRifle, None, 5.5f32, 0usize, 2.1f32), ("battle rifle", I::AssaultRifle, Some(BattleRifle), 5.5, 0, 2.3), ("bullpup rifle", I::AssaultRifle, Some(BullpupRifle), 13.0, 3, 2.4), ("submachine gun", I::Smg, None, 12.0, 0, 1.6), ("compact smg", I::AssaultRifle, Some(CompactSmg), 11.5, 0, 2.5), ("pistol", I::Pistol, None, 5.0, 0, 1.6), ("pump shotgun", I::PumpShotgun, None, 0.9, 0, 0.0), ("tactical shotgun", I::TacShotgun, None, 1.5, 0, 0.0), ("heavy shotgun", I::TacShotgun, Some(HeavyShotgun), 1.15, 0, 0.0), ("combat shotgun", I::AssaultRifle, Some(CombatShotgun), 2.5, 0, 3.2), ("sniper rifle", I::Sniper, None, 0.6, 0, 2.6)] {
        r.a.stand_in(item, voice); let at = |d: f32| Shot { actor: if d > 0.0 { 7 } else { 0 }, item, muzzle: if d > 0.0 { vec3(d * 0.5, 1.5, -d * 0.866) } else { me }, dir: Vec3::Z }; let hand = matches!(n, "pump shotgun" | "sniper rifle");
        r.mark(&format!("{n}: draw")); r.ev(Swap { actor: 0, item, pos: me }, 0.7); r.mark("  one shot"); r.ev(at(0.0), 0.35); if hand { r.ev(PumpAction { actor: 0, pos: me }, 0.0) } r.go(1.1);
        r.mark("  its rhythm"); let shots = if burst > 0 { 6 } else { (rate * 1.2).ceil().max(2.0) as usize }; for i in 0..shots { r.ev(at(0.0), 1.0 / rate); if burst > 0 && i % burst == burst - 1 { r.go(1.0 / 1.8 - burst as f32 / rate) } } r.go(1.0); r.mark("  100 m away"); r.ev(at(100.0), 1.6);
        r.mark("  reload"); r.ev(ReloadStart { actor: 0, item, pos: me }, if reload > 0.0 { reload } else { 0.3 }); if reload == 0.0 { for _ in 0..3 { r.ev(ReloadShell { actor: 0, pos: me }, 0.58) } } r.ev(ReloadEnd { actor: 0, item, pos: me }, 0.7); r.mark("  empty"); r.ev(DryFire { actor: 0 }, 0.6); r.a.stand_in(item, None)
    }
    r.save("gun_4_all_guns_in_turn");
}
