//! The air a tool cuts: a thin trace of at most 0.42 m of the real path of its head, only where the head is fast. A hit stop or a slow wind-up leaves nothing.
use crate::*;
use pal_core::math::smoothstep;

pub(crate) struct Trace { actor: ActorId, pub(crate) feet: Vec3, head: Vec3, now: Option<(Vec3, Vec3)>, /// place, age, strength; oldest first
    pts: Vec<(Vec3, f32, f32)> }
const SECS: f32 = 0.08; const REACH: f32 = 12.0;
impl Fx {
    /// Every frame while a tool is held close to the camera: the actor's feet and the middle of the tool's head, both in the world and as drawn.
    pub fn tool_head(&mut self, actor: ActorId, feet: Vec3, head: Vec3) {
        if !(ok(feet) && ok(head)) || self.dist(head) > REACH { return }
        match self.traces.iter_mut().find(|t| t.actor == actor) { Some(t) => t.now = Some((feet, head)), None => if self.traces.len() < 16 { self.traces.push(Trace { actor, feet, head, now: Some((feet, head)), pts: vec![] }) } }
    }
    pub(crate) fn step_traces(&mut self, dt: f32) {
        if self.traces.is_empty() || dt <= 0.0 { return } let mut ts = std::mem::take(&mut self.traces);
        ts.retain_mut(|t| {
            for q in &mut t.pts { q.1 += dt } t.pts.retain(|q| q.1 < SECS);
            if let Some((feet, head)) = t.now.take() {
                // measured against the body, so running with the tool draws nothing; a jump of more than a metre is a cut, not a swing
                let o = head - feet; let v = o - (t.head - t.feet); let far = v.length() > 1.2; if far { t.pts.clear() } let dir = v.normalize_or_zero(); let out = vec2(o.x, o.z).length(); let was = t.head - t.feet; let was = vec3(was.x, 0.0, was.z); // judged from where the piece begins: the tool covers half a metre in a picture, so its end alone may already be in front
                // only the blow itself: not while the tool is lifted, and only what lies in front of him (cut below, where it is drawn). If nobody said which way he looks: what does not come towards the body
                let ahead = match self.facing.iter().find(|f| f.0 == t.actor) { Some(_) => 1.0, None => smoothstep(-0.1, 0.1, dir.dot(was / was.length().max(0.05))) };
                let blow = (1.0 - smoothstep(0.2, 0.5, dir.y)) * ahead * smoothstep(0.38, 0.55, out);
                let k = if far { 0.0 } else { smoothstep(6.5, 11.0, v.length() / dt) * blow }; if k > 0.0 || !t.pts.is_empty() { t.pts.push((head, 0.0, k)); if t.pts.len() > 24 { t.pts.remove(0); } } t.feet = feet; t.head = head;
            } else if t.pts.is_empty() { return false }
            // a curve through the points: one frame is up to half a metre of path, so it is cut finely where it comes round his side
            let fwd = self.facing.iter().find(|f| f.0 == t.actor).map(|f| math::yaw_dir(f.1)); let front = |q: Vec3| fwd.map_or(1.0, |f| smoothstep(0.66, 0.8, (q - t.feet).dot(f)));
            // he leans into the blow, so his feet do not tell where his face is: only the last piece of the way behind the tool is shown
            let tip = t.pts.last().map_or(Vec3::ZERO, |q| q.0); let at = |i: isize| t.pts[i.clamp(0, t.pts.len() as isize - 1) as usize]; for i in 1..t.pts.len() as isize { let (a, b, c, d) = (at(i - 2), at(i - 1), at(i), at(i + 1)); if b.2.min(c.2) <= 0.0 { continue } let mut last = b.0;
                for s in 1..=8 { let u = s as f32 / 8.0; let q = 0.5 * (2.0 * b.0 + (c.0 - a.0) * u + (2.0 * a.0 - 5.0 * b.0 + 4.0 * c.0 - d.0) * u * u + (3.0 * b.0 - a.0 - 3.0 * c.0 + d.0) * u * u * u); let v = q - last; let l = v.length(); let back = (q + last).distance(tip * 2.0) * 0.5; let open = front((q + last) * 0.5) * smoothstep(0.42, 0.24, back) * smoothstep(0.08, 0.16, back); if l > 0.004 && open > 0.0 {
                    let m = (q + last) * 0.5; let age = math::lerp(b.1, c.1, u - 0.0625) / SECS; let w = 0.05 * (1.0 - 0.6 * age) * (0.4 + 0.6 * open); let al = 0.42 * open * math::lerp(b.2, c.2, u - 0.0625) * (1.0 - age).max(0.0) * smoothstep(0.7, 1.6, self.dist(m)); self.thread(last, q, w, Vec3::ONE * 1.05, al, 0.15, 0.6); } last = q } }
            true
        }); self.traces = ts;
    }
}
