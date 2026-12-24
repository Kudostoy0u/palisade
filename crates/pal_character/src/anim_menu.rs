//! The main menu: somebody standing at ease with his pickaxe. Weight on one leg, breathing, and now and then a small gesture that a person who is waiting makes.
//! It works on the finished standing pose (`Animator::stand`): feet stay exactly where they were planted, the tool never leaves the hand, and the low carry is where every gesture starts and ends.
use super::anim_math::*;
use pal_core::math::*;
use pal_core::{skeleton::J, *};
use std::f32::consts::TAU;

/// What he can do on the menu. The order and the pauses are his own business (`Menu::update`); captures and tests can ask for one by name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuGesture { /// the weight goes over to the other leg
    ShiftWeight, /// head first, shoulders after, one side and then the other
    LookRound, /// lifts the pickaxe a little, looks at the head of it from both sides
    CheckTool, /// free hand to the collar, two short pulls
    Straighten, /// the outfit changed: squares the shoulders and nods
    React }
impl MenuGesture {
    pub const ALL: [MenuGesture; 5] = [MenuGesture::ShiftWeight, MenuGesture::LookRound, MenuGesture::CheckTool, MenuGesture::Straighten, MenuGesture::React];
    pub fn name(self) -> &'static str { ["shift_weight", "look_round", "check_tool", "straighten", "react"][self as usize] }
    pub fn seconds(self) -> f32 { [2.0, 5.8, 6.0, 4.2, 1.9][self as usize] }
    /// Seconds in which it dies away when it is interrupted: an arm that is up needs longer to come down.
    fn let_go(self) -> f32 { [0.7, 0.8, 1.5, 1.3, 0.7][self as usize] }
}

/// How he carries what he has in his hands while he stands on the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuCarry {
    /// the pickaxe beside his right thigh, head forward
    #[default]
    Low,
    /// the pickaxe over his right shoulder, blade up behind it
    Shoulder,
    /// nothing in his hands: the right fist on the hip, the left arm hangs
    FistOnHip,
    /// nothing in his hands: one hand holds the other behind him
    Behind,
    /// nothing in his hands: the arms folded before his chest
    Folded,
}

/// One frame of a gesture, as additions to the standing pose. All zero = just standing.
#[derive(Clone, Copy, Default)]
struct Add { /// head: yaw (+ left), pitch (+ up), roll
    head: Vec3, /// chest: yaw, forward lean, sideways lean
    chest: Vec3, /// both shoulders up
    shrug: f32, /// hips down, metres
    dip: f32, /// how far the weight comes back to the middle, 0..1
    mid: f32, /// pickaxe lifted for a look (0..1) and turned about its haft (rad)
    tool: f32, turn: f32, /// free hand at the collar (0..1) and the pull on it (0..1)
    collar: f32, pull: f32 }
impl Add {
    fn plus(self, o: Add, w: f32) -> Add { Add { head: self.head + o.head * w, chest: self.chest + o.chest * w, shrug: self.shrug + o.shrug * w, dip: self.dip + o.dip * w, mid: self.mid + o.mid * w, tool: self.tool + o.tool * w, turn: self.turn + o.turn * w, collar: self.collar + o.collar * w, pull: self.pull + o.pull * w } }
}
/// How often he does what by himself. The tool held up for a look and the hand at the collar only when they are asked for:
/// seen from the front the one shows the pickaxe the wrong way round, the other a hand inside the scarf (qa/BASICS.md 62, 75).
const OFTEN: [f32; 4] = [1.3, 1.0, 0.0, 0.0];
/// Pelvis and chest over the standing leg: hips sideways (m), hip roll, chest roll back, head roll back (rad).
const EASE: [f32; 4] = [0.066, 0.115, 0.075, 0.026];
/// The pickaxe held up for a look: hand from the right shoulder (m), then yaw, pitch, roll of the tool. The head points forward and out, the maul away from him. Found by a search over
/// 960 poses against the clothes of all four outfits: 17 cm clear while he turns it over, wrist bent 20 degrees. `BOW`: how far the hand swings out on the way, so that the pommel passes the hip.
const LOOK: [f32; 6] = [0.22, -0.36, -0.34, -0.45, -0.55, 0.10];
const BOW: Vec3 = Vec3::new(0.08, 0.0, 0.0);
/// Room between the low carry and his coat: hand further out (m), wrist turned so that the end of the haft swings away from the hip (rad), and more of that over the right leg.
const ROOM: [f32; 3] = [0.045, 0.08, 0.05];
/// How far the standing leg may straighten, of its full length: a knee bent by 14 degrees. More would lock it.
const STRAIGHT: f32 = 0.992;
/// The foot that is ahead at full stance: out and ahead (m), turned out (rad); how much the other one is turned out, how high the step is (m), how long it takes (s).
const STANCE: [f32; 6] = [0.030, 0.17, 0.32, 0.14, 0.05, 0.36];
/// The furthest he turns and lifts his head for something he is asked to look at (rad), and the share of the turn his chest takes over.
const NECK: Vec2 = Vec2::new(0.80, 0.30);
const FOLLOW: f32 = 0.20;
/// Wrist at the collar, from the chest joint, in the chest's frame. With the fingers tipped in towards him their ends sit 1 to 2 cm deep in the cloth of all four outfits: a grip, not a fist held in front of the chest.
const COLLAR: Vec3 = Vec3::new(-0.070, 0.150, -0.197);

#[derive(Clone, Debug, Default)]
pub struct Menu { on: bool, outfit: Option<u8>, asked: Option<MenuGesture>, /// running gesture, seconds into it, which way round
    cur: Option<(MenuGesture, f32, f32)>, /// those that were interrupted, and what is left of each
    old: Vec<(MenuGesture, f32, f32, f32)>, wait: f32, count: i32, last: [i32; 5], /// weight: from, to, where it is (-1 left leg .. +1 right leg)
    from: f32, to: f32, side: f32, /// seconds since the weight started to travel: it arrives even when the gesture is interrupted
    walk: f32, gaze: [Spring; 2], drag: Vec3, swing: Vec3, live: bool, /// where he was asked to look (yaw, pitch), his head on the way there, and how much he heeds it (0..1)
    look: Option<Vec2>, eye: [Spring; 2], heed: f32, /// which foot is ahead (+ left, - right) and how far (0..1), and how much of that step is done (0..1)
    stance: f32, step: f32, carry: MenuCarry }
impl Menu {
    pub fn set(&mut self, on: bool) { if on != self.on { *self = Menu { on, outfit: self.outfit, stance: self.stance, carry: self.carry, wait: 2.6, from: 1.0, to: 1.0, side: 1.0, walk: 9.0, last: [0, -1, -2, -3, 0], ..Default::default() } } }
    /// Which outfit he wears. The hand at the collar has something to hold only on Datum's sling, so nobody else does it by himself, nor somebody whose outfit is not known.
    pub fn wear(&mut self, outfit: u8) {
        self.outfit = Some(outfit); if !self.sling() { if let Some((g @ MenuGesture::Straighten, t, k)) = self.cur { self.old.push((g, t, k, 1.0)); self.cur = None; self.wait = 1.5 } }
    }
    fn sling(&self) -> bool { self.outfit == Some(0) }
    pub fn on(&self) -> bool { self.on }
    pub fn carry(&mut self, c: MenuCarry) { self.carry = c }
    pub fn stance(&mut self, s: f32) { self.stance = if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 } }
    pub fn look(&mut self, at: Option<Vec2>) { self.look = at.filter(|p| p.is_finite()).map(|p| vec2(p.x.clamp(-NECK.x, NECK.x), p.y.clamp(-NECK.y, NECK.y))) }
    pub fn play(&mut self, g: MenuGesture) { if self.on { self.asked = Some(g) } }
    pub fn current(&self) -> Option<MenuGesture> { self.cur.map(|c| c.0) }
    fn begin(&mut self, g: MenuGesture, seed: i32) {
        if let Some((o, t, k)) = self.cur.take() { if t < o.seconds() { self.old.push((o, t, k, 1.0)) } }
        self.count += 1; self.last[g as usize] = self.count; if g == MenuGesture::ShiftWeight { self.walk = 0.0; self.from = self.side; self.to = if self.to > 0.0 { -1.0 } else { 1.0 } }
        self.cur = Some((g, 0.0, if hash2(self.count, seed, 21) < 0.5 { -1.0 } else { 1.0 }));
    }
    /// What comes next: never the same twice, and whatever has not been seen for a while becomes likelier.
    fn choose(&self, seed: i32) -> MenuGesture {
        let w: [f32; 4] = std::array::from_fn(|n| { let ago = self.count - self.last[n]; if ago <= 0 && self.count > 0 || n == MenuGesture::Straighten as usize && !self.sling() { 0.0 } else { OFTEN[n] * ago.max(1) as f32 } });
        let mut x = hash2(self.count, seed, 22) * w.iter().sum::<f32>(); for (n, w) in w.iter().enumerate() { x -= w; if x < 0.0 { return MenuGesture::ALL[n] } } MenuGesture::LookRound
    }
    fn update(&mut self, seed: i32, dt: f32) {
        self.walk += dt; { let k = saturate((self.walk - 0.10) / 1.65); self.side = lerp(self.from, self.to, k * k * k * (k * (k * 6.0 - 15.0) + 10.0)) }
        for o in &mut self.old { o.1 += dt; o.3 -= dt / o.0.let_go() } self.old.retain(|o| o.3 > 0.0);
        if let Some(c) = &mut self.cur { c.1 += dt; if c.1 >= c.0.seconds() { self.cur = None; self.wait = 1.5 + 3.6 * hash2(self.count, seed, 23) } } else { self.wait -= dt }
        // somebody who clicks through the outfits gets one reaction after the other, not all of them at once
        let busy = matches!(self.cur, Some((MenuGesture::React, t, _)) if t < 1.2); if let Some(g) = if busy { None } else { self.asked.take() } { self.begin(g, seed) } else if self.cur.is_none() && self.wait <= 0.0 { let g = self.choose(seed); self.begin(g, seed) }
    }
    /// The curves. `t` seconds, `k` -1 or 1: which side first.
    fn at(g: MenuGesture, t: f32, k: f32) -> Add {
        let c = |k: &[(f32, f32)]| curve(k, t);
        match g {
            // knees give, the hips travel, the head stays quiet
            MenuGesture::ShiftWeight => Add { dip: 0.012 * c(&[(0.0, 0.0), (0.55, 1.0), (1.0, 0.7), (1.9, 0.0)]), head: vec3(0.05 * k * c(&[(0.2, 0.0), (0.9, 1.0), (2.0, 0.0)]), -0.03 * c(&[(0.0, 0.0), (0.6, 1.0), (1.6, 0.0)]), 0.0), ..Default::default() },
            MenuGesture::LookRound => { let yaw = c(&[(0.0, 0.0), (0.62, 0.60), (1.05, 0.64), (1.95, 0.60), (2.85, -0.44), (3.20, -0.48), (4.15, -0.45), (5.05, 0.0)]); let sh = c(&[(0.24, 0.0), (1.20, 0.21), (2.15, 0.21), (3.35, -0.15), (4.35, -0.15), (5.75, 0.0)]);
                // the look dips while the head travels and lifts to the distance when it arrives
                let p = c(&[(0.0, 0.0), (0.30, -0.06), (0.85, 0.05), (1.95, 0.04), (2.40, -0.08), (3.10, 0.03), (4.15, 0.02), (4.60, -0.05), (5.40, 0.0)]); Add { head: vec3(k * yaw, p, k * -0.05 * yaw), chest: vec3(k * sh, 0.0, k * -0.05 * sh), ..Default::default() } }
            MenuGesture::CheckTool => { let up = c(&[(0.12, 0.0), (1.30, 1.0), (4.45, 1.0), (5.85, 0.0)]); let eye = c(&[(0.0, 0.0), (0.75, 1.0), (4.15, 1.0), (4.95, 0.0)]);
                let turn = c(&[(1.15, 0.0), (1.95, 0.62), (2.65, 0.62), (3.50, -0.42), (4.05, -0.42), (4.85, 0.0)]); Add { tool: up, turn, head: vec3(-0.46 * eye - 0.03 * turn, -0.30 * eye, -0.07 * eye + 0.09 * turn), chest: vec3(-0.09 * up, 0.045 * eye, 0.0), ..Default::default() } }
            MenuGesture::Straighten => { let to = c(&[(0.0, 0.0), (0.95, 1.0), (2.75, 1.0), (3.95, 0.0)]); let pull = c(&[(1.05, 0.0), (1.32, 1.0), (1.66, 0.15), (1.98, 0.9), (2.45, 0.0)]); let chin = c(&[(0.35, 0.0), (1.05, 1.0), (2.45, 0.8), (3.30, 0.0)]);
                Add { collar: to, pull, head: vec3(-0.10 * chin, 0.09 * chin - 0.03 * pull, 0.05 * chin), chest: vec3(0.05 * to, -0.03 * chin + 0.015 * pull, 0.0), shrug: 0.10 * c(&[(0.9, 0.0), (1.20, 1.0), (1.9, 0.4), (2.55, 0.9), (3.4, 0.0)]), ..Default::default() } }
            MenuGesture::React => Add { mid: 0.55 * c(&[(0.0, 0.0), (0.55, 1.0), (1.0, 1.0), (1.9, 0.0)]), shrug: c(&[(0.0, 0.0), (0.34, 0.17), (0.78, -0.05), (1.5, 0.0)]), chest: vec3(0.0, c(&[(0.0, 0.0), (0.24, 0.02), (0.72, -0.060), (1.15, -0.045), (1.9, 0.0)]), 0.0), head: vec3(0.0, c(&[(0.22, 0.0), (0.42, 0.035), (0.76, -0.24), (1.14, 0.02), (1.50, 0.0)]), 0.0), ..Default::default() },
        }
    }
    /// Runs on the finished standing pose. `time` is the clock the standing pose breathes by.
    pub fn pose(&mut self, rig: &mut Rig, time: f32, seed: f32, dt: f32) {
        let sd = (seed * 1e4) as i32; if self.live { self.update(sd, dt) }
        let mut a = Add::default(); if let Some((g, t, k)) = self.cur { a = a.plus(Self::at(g, t, k), 1.0) } for &(g, t, k, w) in &self.old { a = a.plus(Self::at(g, t, k), ease(w)) } a.tool = saturate(a.tool); a.collar = saturate(a.collar);
        // --- small life that never stops: breath (in quicker than out) and a head that is never quite still
        let ph = time * TAU * 0.26; let br = (ph + 0.32 * ph.cos()).sin(); let late = (ph - 0.55 + 0.32 * (ph - 0.55).cos()).sin();
        let n = (time / 2.9 + seed * 3.0) as i32; let calm = 1.0 - saturate(a.tool + a.head.length() * 3.0); let g = vec2((hash2(n, sd, 31) * 2.0 - 1.0) * 0.13, (hash2(n, sd, 32) - 0.45) * 0.07) * calm; if !self.live { self.gaze = [Spring { x: g.x, v: 0.0 }, Spring { x: g.y, v: 0.0 }] } self.gaze[0].update(g.x, 0.75, 1.0, dt); self.gaze[1].update(g.y, 0.75, 1.0, dt);
        let hy = a.head.x + self.gaze[0].x + 0.012 * (time * 0.83 + 1.0).sin(); let hp = a.head.y + self.gaze[1].x + 0.008 * (time * 1.13).sin() - 0.010 * br;
        // --- one foot ahead: he takes that step when he comes to stand
        self.step = (self.step + dt / STANCE[5]).min(1.0); { let (w, far) = (ease(self.step), self.stance.abs()); let front = if self.stance > 0.0 { L } else { R };
            for (k, f) in rig.foot.iter_mut().enumerate() { let ahead = (k == front) as u8 as f32; let out = -sgn(k) * lerp(STANCE[3], STANCE[2], ahead) * far * w; f.q = (ry(out) * f.q).normalize(); f.pole = ry(out * 0.7) * f.pole;
                // both feet share the way, so that he stays over his place
                f.p += vec3(sgn(k) * STANCE[0] * ahead * w, STANCE[4] * ahead * (self.step * TAU * 0.5).sin(), STANCE[1] * (0.4 - ahead) * w) * far; } }
        // --- somebody moves the pointer: he looks at it, unless he is busy with his tool or collar
        self.heed = damp(self.heed, self.look.is_some() as u8 as f32 * (1.0 - a.tool.max(a.collar)), 3.5, dt);
        if let Some(p) = self.look { self.eye[0].update(p.x, 1.0, 1.0, dt); self.eye[1].update(p.y, 1.0, 1.0, dt); }
        let (hy, hp) = (lerp(hy, self.eye[0].x, self.heed), lerp(hp, self.eye[1].x, self.heed)); a.chest.x = lerp(a.chest.x, self.eye[0].x * FOLLOW, self.heed);
        // --- hips over the standing leg, chest and head bent back over it
        let s = self.side * (1.0 - a.mid) + 0.05 * (time * 0.47).sin(); let to0 = rig.torso(); rig.hp.x += EASE[0] * s; let cy = a.chest.x + 0.035 * s;
        let hq = ry(-0.055 * s + a.chest.x * 0.18) * rz(EASE[1] * s) * rig.hq; let cq = ry(cy) * rz(-EASE[2] * s + a.chest.z) * rig.cq * rx(-a.chest.y + 0.011 * br); let hd = ry(hy + cy * 0.35) * rz(-EASE[3] * s) * rig.hdq * rx(hp) * rz(a.head.z); rig.set_torso(hq, cq, hd);
        // as high as the standing leg allows; the other knee bends by what is left over
        let b = binds(); let top = [L, R].map(|k| { let f = &rig.foot[k]; let o = hq * (bp([J::ThighL, J::ThighR][k]) - bp(J::Hips)); let r = vec2(rig.hp.x + o.x - f.p.x, rig.hp.z + o.z - f.p.z).length(); let m = b.leg[k].reach() * STRAIGHT; f.p.y + (m * m - r * r).max(0.04).sqrt() - o.y });
        let e = 0.012f32; let d = top[0] - top[1]; rig.hp.y = (top[0] + top[1] - (d * d + e * e).sqrt()) * 0.5 - a.dip + 0.0015 * br;
        // the leg solver goes soft over its last 2 cm and would lift the foot by 3 mm: aim that much further so that the sole stays exactly where it stands
        let hj = [J::ThighL, J::ThighR].map(|j| rig.hp + hq * (bp(j) - bp(J::Hips))); for k in 0..2 { let f = &mut rig.foot[k]; let v = f.p - hj[k]; let l = v.length(); let soft = 0.02; let x = l - (b.leg[k].reach() - 0.0005 - soft); if x > 0.0 { f.p = hj[k] + v / l * (l - x - soft * (1.0 - (x / soft).min(0.95)).ln()) } }
        for (k, f) in rig.foot.iter_mut().enumerate() { let free = saturate(-s * sgn(k)); f.pole = ry(-sgn(k) * 0.16 * free) * f.pole; f.toe = 0.0; }
        // --- arms hang from the shoulders and follow a little late
        let to = rig.torso(); let turn = ry(cy); let go = to.chest - to0.chest; if !self.live { self.drag = go; self.swing = go } self.drag += (go - self.drag) * (1.0 - (-5.5 * dt).exp()); self.swing += (self.drag - self.swing) * (1.0 - (-5.5 * dt).exp()); let lag = (self.swing - go) * 0.45;
        let up = 0.10 * a.shrug + 0.0035 * late; for k in 0..2 { let h = &mut rig.hand[k]; h.p = to.sh[k] + turn * (h.p - to0.sh[k]) + lag + vec3(0.0, up, 0.0); h.q = turn * h.q; h.pole = turn * h.pole; rig.shrug[k].x += a.shrug + 0.022 * br; }
        // the hip that comes out must not reach the tool
        { let h = &mut rig.hand[R]; let o = h.p + h.q * rig.wt; h.q = (ry(ROOM[1] + ROOM[2] * s.max(0.0)) * h.q).normalize(); h.p = o - h.q * rig.wt; h.p.x += ROOM[0] + 0.040 * s.max(0.0); } rig.hand[L].p.x -= 0.018 * (-s).max(0.0);
        let yaw = { let f = rig.cq * Vec3::NEG_Z; (-f.x).atan2(-f.z) };
        carried(rig, self.carry, ease(self.step), yaw, lag + Vec3::Y * up);
        if a.tool > 0.0 && self.carry == MenuCarry::Low { let h = &mut rig.hand[R]; let (o, q) = (h.p + h.q * rig.wt, h.q * rig.wq); let fr = ry(yaw); let w = a.tool; let o1 = to.sh[R] + fr * vec3(LOOK[0], LOOK[1], LOOK[2]); let q1 = fr * ypr(LOOK[3], LOOK[4], LOOK[5]);
            let o = o.lerp(o1, w) + fr * BOW * (4.0 * w * (1.0 - w)); let q = nlerp(q, q1, w) * ry(a.turn * w); h.q = (q * rig.wq.conjugate()).normalize(); h.p = o - h.q * rig.wt; h.pole = h.pole.lerp(fr * vec3(0.62, -0.72, 0.42), w); }
        if a.collar > 0.0 { let w = a.collar; let c = rig.cq; let bow = 4.0 * w * (1.0 - w); // up over the belly: rest, forearm across, fingers tipped in to the cloth. Straight from rest to the grip would be half a turn, and half a turn can go either way
            let (via, q) = (hand_rot(L, c * vec3(0.88, 0.10, -0.30), c * vec3(0.28, -0.25, 0.90)), hand_rot(L, c * vec3(0.35, 0.75, 0.50), c * vec3(0.30, -0.45, 0.80))); let t = HandT { p: to.chest + c * (COLLAR + vec3(-0.006, -0.042, -0.008) * a.pull), q, pole: c * vec3(-0.72, -0.72, 0.05), curl: lerp(0.45, 0.85, ease(saturate(w * 2.5 - 1.5))) };
            let h = &mut rig.hand[L]; let q = nlerp(nlerp(h.q, via, w), nlerp(via, q, w), w); *h = h.mix(&t, w); h.q = q; h.p += c * vec3(-0.045, 0.0, -0.095) * bow; }
        self.live = true;
    }
}

/// The pickaxe over the right shoulder: the haft from the hand to the head of the tool, where the hand holds it from the right shoulder (m), how far the tool is pushed through the hand (m).
const OVER: (Vec3, Vec3, f32) = (Vec3::new(0.34, 0.27, 0.90), Vec3::new(-0.045, 0.030, -0.255), 0.06);

/// Hands and tool where `carry` wants them. `w` = how far he has come to stand; `yaw` of the chest; `sway` = how the arms lag behind the body (m).
fn carried(rig: &mut Rig, carry: MenuCarry, w: f32, yaw: f32, sway: Vec3) {
    let f = ry(yaw); let to = rig.torso();
    // a hand: wrist, where the fingers point, where the palm looks, where the elbow goes, how far it is closed. All in the chest's frame
    let hand = |side: usize, p: Vec3, fingers: Vec3, palm: Vec3, pole: Vec3, curl: f32| HandT { p, q: hand_rot(side, f * fingers, f * palm), pole: f * pole, curl };
    let hands = match carry {
        MenuCarry::Low => return,
        MenuCarry::Shoulder => {
            let haft = (f * OVER.0).normalize(); let at = to.sh[R] + sway + f * OVER.1;
            // the maul hangs down behind the shoulder, the blade stands up
            let maul = (-Vec3::Y + haft * haft.y).normalize_or(f * Vec3::X); let q = Quat::from_mat3(&Mat3::from_cols(haft.cross(maul), haft, maul)); rig.wfree = Some((at + haft * OVER.2, q, w));
            let palm = f * vec3(-1.0, 0.0, -0.10); let h = HandT { p: at, q: hand_rot(R, palm.cross(haft), palm), pole: f * vec3(0.55, -0.85, 0.05), curl: 1.0 }; [None, Some(HandT { p: at - h.q * rig.wt, ..h })]
        }
        MenuCarry::FistOnHip => [None, Some(hand(R, rig.hp + f * vec3(0.225, 0.085, -0.045), vec3(-0.55, -0.45, -0.70), vec3(-0.80, -0.10, 0.60), vec3(1.0, 0.05, 0.35), 0.9))],
        MenuCarry::Behind => [Some(hand(L, rig.hp + f * vec3(-0.075, 0.03, 0.205), vec3(0.75, -0.65, 0.10), vec3(0.10, 0.10, 1.0), vec3(-0.85, 0.0, 0.55), 0.35)),
            Some(hand(R, rig.hp + f * vec3(0.075, 0.05, 0.190), vec3(-0.75, -0.65, 0.10), vec3(-0.10, 0.10, 1.0), vec3(0.85, 0.0, 0.55), 0.7))],
        MenuCarry::Folded => [Some(hand(L, to.chest + f * vec3(0.085, -0.095, -0.235), vec3(1.0, 0.10, 0.25), vec3(0.20, 0.0, 1.0), vec3(-0.55, -0.80, -0.05), 0.35)),
            Some(hand(R, to.chest + f * vec3(-0.085, -0.045, -0.275), vec3(-1.0, 0.15, 0.25), vec3(-0.20, 0.0, 1.0), vec3(0.55, -0.80, -0.05), 0.25))],
    };
    for (k, h) in hands.iter().enumerate() { if let Some(h) = h { rig.hand[k] = rig.hand[k].mix(h, w) } }
}
