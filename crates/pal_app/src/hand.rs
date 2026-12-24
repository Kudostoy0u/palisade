//! The scripted player: what its hand looks at, and what became of its presses. The hand itself and the rules are in `pal_input`
//! (`hand`, `presses`); here they meet the running match. Commands `mouse`, `track` and `go` of autorun.rs.
use crate::{autorun::Args, game::Game, play::*};
use pal_core::{math, *};
use pal_input::{hand::{Hand, Sight}, presses::{Presses, Seen}, Act, Input};

/// Middle of the chest above the feet, standing and crouched.
const CHEST: (f32, f32) = (1.2, 0.8);
/// `go` ends this close to its point; nearer than `HOLD` the direction swings too much to follow it.
const THERE: f32 = 0.7; const HOLD: f32 = 1.2;
/// Walking along, a player looks slightly down.
const WALK_PITCH: f32 = -0.04;

#[derive(Clone, Copy)]
enum Eye { Bot(usize), Point(Vec2) }
pub struct Player { hand: Hand, eye: Option<Eye>, /// seconds left for `go`
    going: Option<f32>, presses: Presses, uses: u32, fired: (u32, u32) }
impl Default for Player { fn default() -> Self { Player { hand: Hand::new(0x9A11), eye: None, going: None, presses: Presses::default(), uses: 0, fired: (0, 0) } } }
impl Player {
    /// `mouse`, `track` and `go`.
    pub fn command(&mut self, g: &Game, a: &Args) -> Result<(), String> {
        match a.s(0) {
            "mouse" => self.hand.stroke(a.num(1)? as f64, a.num(2)? as f64, a.opt(3, 0.0)?),
            "track" => match a.s(1) {
                "off" => self.rest(),
                "bot" => { let i = a.num(2)? as usize; let m = g.m.as_ref().ok_or("needs a running match")?; if i == 0 || !m.sim.actors.get(i).is_some_and(|b| b.alive) { return Err("no such bot, or it is out".into()) } let s = a.num(3)?; self.look_at(Eye::Bot(i), s) }
                o => return Err(format!("cannot track '{o}': bot N S, or off")) },
            "go" => { let p = vec2(a.num(1)?, a.num(2)?); let s = a.opt(3, 30.0)?; g.m.as_ref().ok_or("needs a running match")?; self.look_at(Eye::Point(p), s + 1.0); self.going = Some(s) }
            o => return Err(format!("unknown command '{o}'")),
        }
        Ok(())
    }
    fn look_at(&mut self, e: Eye, secs: f32) { self.eye = Some(e); self.going = None; self.hand.follow(secs) }
    fn rest(&mut self) { self.eye = None; self.going = None; self.hand.rest() }
    pub fn going(&self) -> bool { self.going.is_some() }
    /// Is `go` over? None: no `go` is running. Err: time is up.
    pub fn arrived(&mut self, g: &Game, dt: f32) -> Option<Result<bool, String>> {
        let left = self.going.as_mut()?; *left -= dt; let left = *left; let Some(Eye::Point(p)) = self.eye else { self.rest(); return None };
        let Some(m) = &g.m else { self.rest(); return Some(Err("the match is gone".into())) };
        let (x, d) = (m.me().mv.pos, vec2(m.me().mv.pos.x, m.me().mv.pos.z).distance(p));
        if d <= THERE { self.rest(); Some(Ok(true)) } else if left > 0.0 { Some(Ok(false)) } else { self.rest(); Some(Err(format!("timed out {d:.1} m from the point, at {:.1} {:.1}", x.x, x.z))) }
    }
    /// What the player sees of the target now. None: there is nothing to look at any more.
    fn sight(&self, g: &Game) -> Option<Sight> {
        let m = g.m.as_ref()?; let me = m.me(); if !me.alive { return None }
        let target = match self.eye? {
            Eye::Bot(i) => { let b = m.sim.actors.get(i).filter(|b| b.alive)?; let p = b.mv.pos + Vec3::Y * if b.mv.crouch { CHEST.1 } else { CHEST.0 };
                // Behind a wall he is out of sight: the hand stays where it saw him last.
                m.sim.phys.line_clear(me.mv.eye(), p, |_| false).then(|| pal_sim::aim_angles_in(&me.mv, me.ads, p, &m.sim.phys).into()) }
            Eye::Point(p) => { let d = p - vec2(me.mv.pos.x, me.mv.pos.z); (d.length() > HOLD).then(|| vec2(math::dir_to_yaw_pitch(vec3(d.x, 0.0, d.y)).0, WALK_PITCH)) }
        };
        Some(Sight { view: vec2(m.yaw + me.recoil.y, m.pitch + me.recoil.x), target, cx: m.look_cx(1.0) })
    }
    /// Once per step, after the commands and before `Game::frame`: moves the mouse.
    pub fn steer(&mut self, g: &Game, input: &mut Input, dt: f32) {
        let sight = self.sight(g); if self.eye.is_some() && sight.is_none() { self.eye = None; self.hand.rest() } self.hand.step(dt, sight, input); if !self.hand.following() { self.eye = None }
    }

    /// A scripted button goes down at script time `t`.
    pub fn press(&mut self, g: &Game, a: Act, t: f32) { let s = self.seen(g); self.presses.press(a, t, s) }
    /// First thing in every step: what did the last frame change? One log line for every press that is decided.
    pub fn see(&mut self, g: &Game, dt: f32) {
        if let Some(m) = &g.m { self.uses += m.sim.used.iter().any(|u| u.actor == ME) as u32; self.fired = (m.me().shots, m.me().hits) }
        let s = self.seen(g); for j in self.presses.see(s, dt) { crate::info!("script", "{j}") }
    }
    fn seen(&self, g: &Game) -> Seen {
        let Some(m) = &g.m else { return Seen { screen: g.screen, ..Default::default() } }; let a = m.me();
        let mut items = 0u64; let mut add = |v: u64| items = items.wrapping_mul(0x100000001B3) ^ v; for s in &a.slots { add(s.as_ref().map_or(0, |s| (s.item as u64 + 1) << 32 | s.count as u64)) } for v in a.ammo.iter().chain(&a.res) { add(*v as u64) }
        Seen { screen: g.screen, mode: a.mv.mode, vel: a.mv.vel, yaw: a.mv.yaw, sprint: a.mv.sprinting, crouch: a.mv.crouch, ads: a.ads, action: a.action.kind, started: a.action.seq, shots: a.shots, hits: a.hits, slot: a.selected, items, piece: a.build_piece, rotation: a.build_rot, material: a.build_mat as u8, edit: a.edit.as_ref().map(|e| e.mask), use_t: a.interact_t, uses: self.uses }
    }
    /// For the summary: presses, trigger pulls and those that hit somebody.
    pub fn json(&self) -> String { format!("\"presses\":{},\"fired\":{},\"hits\":{}", self.presses.json(), self.fired.0, self.fired.1) }
}
