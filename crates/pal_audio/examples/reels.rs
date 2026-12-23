//! Short listening reels for people, through the real event path and mixer. Silent; writes shots/pal_audio/listen/*.wav + spectrograms.
use pal_audio::*; use pal_core::*; use std::path::Path; mod common; use common::*;
struct Reel { a: Audio, out: Vec<f32>, l: Listener, st: Settings, amb: Ambient, mood: MusicMood }
impl Reel {
    fn new(beds: f32) -> Reel { let mut a = Audio::offline(); a.set_ambience(beds); Reel { a, out: vec![], l: Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() }, st: Settings { volume: 0.8, music: 0.5, ..Settings::default() }, amb: Ambient { storm_dist: 9999.0, forest: 0.4, ..Ambient::default() }, mood: MusicMood::None } }
    fn go(&mut self, secs: f32) { let mut b = [0f32; 1600]; for _ in 0..(secs * 60.0) as usize { self.a.update_dt(1.0 / 60.0, &self.l, &self.st, self.mood, &self.amb); self.a.render(&mut b); self.out.extend_from_slice(&b) } }
    fn ev(&mut self, e: GameEvent, wait: f32) { self.a.event(&e, 0); self.go(wait) }
    fn save(self, name: &str) { let d = Path::new("shots/pal_audio/listen"); if let Err(e) = std::fs::create_dir_all(d) { eprintln!("{e}"); return } wav(&d.join(format!("{name}.wav")), 2, &self.out); let m: Vec<f32> = self.out.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect(); picture(&name.replace('_', " "), &m, 1500).save(&d.join(format!("{name}.png"))); println!("{name}: {:.1} s", m.len() as f32 / 48e3) }
}
fn main() {
    use GameEvent::*; let me = Vec3::new(0.0, 1.5, 0.0); let guns = [ItemKind::AssaultRifle, ItemKind::Smg, ItemKind::Pistol, ItemKind::PumpShotgun, ItemKind::TacShotgun, ItemKind::Sniper, ItemKind::Launcher];
    // carbine, SMG, sidearm, pump, scattergun, bolt rifle, launcher; each in hand, then at 10, 60 and 150 m
    let mut r = Reel::new(0.35); for g in guns { r.ev(Shot { actor: 0, item: g, muzzle: me, dir: Vec3::Z }, 1.4); for d in [10.0, 60.0, 150.0] { r.ev(Shot { actor: 7, item: g, muzzle: vec3(d * 0.5, 1.5, -d * 0.86), dir: Vec3::Z }, 1.5) } r.go(0.8) } r.save("1_guns_by_distance");
    let mut r = Reel::new(0.35); for inside in [0.0, 1.0] { r.amb.indoors = inside; r.go(1.0); for g in guns { r.ev(Shot { actor: 0, item: g, muzzle: me, dir: Vec3::Z }, 1.2) } } r.save("2_guns_outdoors_then_indoors");
    let mut r = Reel::new(0.2); let hit = |head, shield| Damage { target: 5, by: Some(0), amount: 30.0, head, shield, pos: vec3(0.0, 1.0, -12.0) };
    for _ in 0..3 { r.ev(hit(false, true), 0.25) } r.ev(ShieldBreak { actor: 5, pos: Vec3::ZERO }, 1.0); for _ in 0..2 { r.ev(hit(false, false), 0.25) } r.ev(hit(true, false), 0.5); r.ev(Eliminated { actor: 5, by: Some(0), item: None, pos: vec3(0.0, 1.0, -12.0) }, 2.0);
    for q in [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary] { let p = vec3(1.0, 1.0, -1.5); r.a.chest_rarity(p, q); r.ev(ChestOpened { pos: p }, 1.7); r.ev(Pickup { actor: 0, item: ItemKind::AssaultRifle, rarity: q, pos: me }, 1.3) } r.save("3_rewards_one_family");
    let mut r = Reel::new(0.0); r.amb.mode = MoveMode::Transport; for s in [UiSound::Hover, UiSound::Press, UiSound::Confirm, UiSound::Back, UiSound::Slot, UiSound::Toggle, UiSound::Marker, UiSound::Denied, UiSound::MapOpen, UiSound::MapClose] { for _ in 0..2 { r.a.ui_sound(s); r.go(0.55) } r.go(0.4) } r.save("4_interface");
    let mut r = Reel::new(1.0); r.mood = MusicMood::Tension; r.amb.storm_dist = 90.0; for _ in 0..7 { r.a.event(&StormMoving, 0) } r.a.update_dt(3.0, &r.l, &r.st, r.mood, &r.amb); r.go(6.0); r.out.clear(); r.go(5.0); r.ev(StormWarning { secs: 10.0 }, 6.0); for k in 0..10 { r.ev(Footstep { actor: 4, pos: vec3(9.0 - k as f32, 0.0, -9.0), surface: Surface::Wood, loud: 0.9 }, 0.36) } r.go(0.4); r.ev(StormMoving, 10.0); r.save("5_silence_before_the_last_circle");
}
