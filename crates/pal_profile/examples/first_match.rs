//! A scripted new player: `cargo run -p pal_profile --example first_match`. Three first matches (out at once, out halfway, a win), as the page would show them.
use pal_core::*;
use pal_profile::*;
use GameEvent as E;

const PLACES: [(&str, f32, f32, f32); 5] = [("Port Ballast", 610., 640., 100.), ("Copperleaf", 365., 370., 90.), ("Stiltmere", -30., 270., 85.), ("Glasswort Co-op", 700., 430., 80.), ("Carillon", 70., -60., 105.)];
/// Open country, away from every place.
const OPEN: Vec3 = vec3(-400., 5., -400.);
struct Play { p: Profile, circle: u32, shown: String, t: f32 }
impl Play {
    fn new(seed: u64) -> Play {
        let mut p = Profile::new(seed); p.set_places(&PLACES.map(|(n, x, z, r)| Poi { name: n.into(), pos: vec2(x, z), radius: r, named: true })); p.begin(MatchInfo { local: 0, players: 50, outfit: 1, when: 0, ground_start: false });
        let mut s = Play { p, circle: 0, shown: String::new(), t: 0.0 }; s.ev(E::TransportStart); s.go(14.0, vec3(300., 300., 300.), MoveMode::Transport); s.ev(E::TransportJump { actor: 0, pos: Vec3::ZERO }); s.go(20.0, vec3(500., 90., 500.), MoveMode::Glide); s }
    fn ev(&mut self, e: GameEvent) { self.p.event(&e) }
    /// Spend time at a spot, printing the in-match lines as they appear.
    fn go(&mut self, secs: f32, pos: Vec3, mode: MoveMode) { for _ in 0..(secs * 60.0) as u32 { self.t += 1.0 / 60.0; self.p.tick(&LocalTick { dt: 1.0 / 60.0, pos, mode, circle: self.circle });
        let now = self.p.notice().map_or(String::new(), |n| format!("{} +{}", n.line, n.line.marks)); if now != self.shown { if !now.is_empty() { println!("    {:>2}:{:02}  {now}", self.t as u32 / 60, self.t as u32 % 60) } self.shown = now } } }
    fn at(&mut self, i: usize, secs: f32) { let (_, x, z, _) = PLACES[i]; self.go(secs, vec3(x, 5.0, z), MoveMode::Ground) }
    fn open(&mut self, f: Found) { self.p.opened(f); self.go(4.0, OPEN, MoveMode::Ground) }
    fn build(&mut self, n: u32) { for _ in 0..n { self.ev(E::PiecePlaced { actor: 0, piece: 1, kind: PieceKind::Ramp, res: Resource::Wood, pos: Vec3::ZERO }); self.go(0.2, OPEN, MoveMode::Ground) } }
    fn chop(&mut self, n: u32) { for i in 0..n { self.ev(E::HarvestHit { actor: 0, pos: Vec3::ZERO, nrm: Vec3::Y, surface: Surface::Wood, res: Resource::Wood, amount: 8, crit: i % 3 == 0 }); self.go(0.5, OPEN, MoveMode::Ground) } }
    fn out(&mut self, who: u32) { self.ev(E::Eliminated { actor: who, by: Some(0), item: Some(ItemKind::PumpShotgun), pos: OPEN + vec3(4., 0., 0.) }); self.go(2.0, OPEN, MoveMode::Ground) }
}
fn page(title: &str, l: &Ledger) {
    println!("\n  {title}"); for x in &l.lines { println!("    {:<44}{:>6}", x.to_string(), format!("+{}", x.marks)) } println!("    {:<44}{:>6}", "Survey marks", format!("+{}", l.earned));
    println!("    Rank {} {} -> rank {} {}, {} of {} to the next", l.before.rank, l.before.title, l.after.rank, l.after.title, l.after.into, l.after.need); for u in &l.unlocked { println!("    Unlocked: {} - {}", u.kind.label(), u.name) }
    for c in &l.commissions { println!("    [{}] {} {}/{}  \"{}\"", if c.done { 'x' } else { ' ' }, c.title, c.progress, c.target, c.note) } for c in &l.fresh { println!("    new: {} (+{})", c.title, c.marks) } for r in &l.records { println!("    {r}") } println!();
}
fn main() {
    println!("A. Out as soon as they land"); let mut a = Play::new(1); a.go(1.0, vec3(500., 5., 500.), MoveMode::Ground); a.ev(E::Eliminated { actor: 0, by: Some(9), item: Some(ItemKind::Pistol), pos: Vec3::ZERO });
    page("KNOCKED OUT", &a.p.finish(&MatchEnd { place: 49, shots: 0, hits: 0, by: "Okoro", with: "Tidemark Sidearm" }).expect("counted"));
    println!("B. A fair first try"); let mut b = Play::new(2); b.at(0, 20.0); b.open(Found::Locker); b.open(Found::AmmoCase); b.open(Found::Locker); b.chop(22); b.build(12); b.circle = 1; b.at(1, 90.0); b.open(Found::Locker); b.out(7); b.at(1, 60.0);
    b.ev(E::Eliminated { actor: 0, by: Some(9), item: Some(ItemKind::PumpShotgun), pos: Vec3::ZERO }); page("KNOCKED OUT", &b.p.finish(&MatchEnd { place: 27, shots: 40, hits: 9, by: "Tansy", with: "Breakwater Pump" }).expect("counted"));
    println!("C. Beginner's luck"); let mut c = Play::new(3); c.at(3, 20.0); for _ in 0..4 { c.open(Found::Locker) } c.chop(60); c.build(34); c.circle = 2; c.at(0, 120.0); c.out(3); c.open(Found::SupplyCrate); c.at(1, 120.0); c.circle = 5; c.at(2, 200.0); c.out(4); c.out(5); c.circle = 7; c.at(4, 200.0); c.out(6); c.ev(E::MatchWon { actor: 0 });
    page("LAST ONE STANDING", &c.p.finish(&MatchEnd { place: 1, shots: 120, hits: 38, by: "", with: "" }).expect("counted"));
}
