//! Coat tails, scarf and hair that hang from him.
use super::*;

impl Animator {
    /// Coat tails / scarf / hair: springs chasing the direction of gravity plus airflow, evaluated in the frame they hang from.
    pub(super) fn dangles(&mut self, g: &mut [Quat; NJ], rig: &Rig, i: &AnimInput, dt: f32, detail: u8) {
        let gust = { let s = self.vz.length(); 0.10 + 0.13 * smoothstep(4.5, 8.0, s) * (1.0 - smoothstep(10.0, 18.0, s)) }; let wind = -self.vz * vec3(gust, 0.055, gust); let spd = self.vz.length(); let t = self.time; let fl = (t * 9.3).sin() * 0.5 + (t * 15.1 + 1.0).sin() * 0.3; let flut = fl * (spd * 0.012).min(0.16); let swing = (i.yaw_rate * 0.05).clamp(-0.4, 0.4); let hop = -self.hvel.y * 0.10;
        let b0 = nlerp(rig.cq, rig.hq, 0.45); let bases = [b0, rig.hq, rig.hq];
        // sliding, loose tails trail on the ground behind his seat instead of hanging into it
        let trail = (self.base == Base::Slide && self.slide.tails).then(|| self.slide.behind(i.slope)); let most = if trail.is_some() { 3.1 } else { 1.6 };
        let aim = |base: Quat, k: f32| { let f = base.conjugate() * (vec3(0.0, -1.0, 0.0) + wind * k); let f = f + vec3(0.0, -0.9, 0.1); let dn = (-f.y).max(0.25); ((f.z / dn).atan().clamp(-0.03, 1.35), (f.x / dn).atan().clamp(-0.7, 0.7)) };
        // far away one shared bend drives every chain
        if detail >= 2 { let (p, r) = aim(b0, 1.0); let k = 1.0 - (-9.0 * dt).exp(); let r = r - swing; let s = &mut self.back; let (p, r) = (s[0][0].x + (p - s[0][0].x) * k, s[0][1].x + (r - s[0][1].x) * k); for b in s.iter_mut() { b[0].x = p; b[1].x = r; b[0].v = 0.0; b[1].v = 0.0 } let (hp, hr) = (p.min(1.0) * 0.8, r * 0.8); self.hair[0].x = hp; self.hair[1].x = hr; self.hair[0].v = 0.0; self.hair[1].v = 0.0;
            let q = rz(r) * rx(-p); g[J::Back1 as usize] = b0 * q; let h = rig.hq * q; g[J::Back2 as usize] = h; g[J::Back3 as usize] = h; g[J::HairA as usize] = rig.hdq * rz(hr) * rx(-hp); return }
        for n in 0..3 { let fnn = n as f32; let (p, r) = match trail { Some(way) if n > 0 => { let f = bases[n].conjugate() * way; let p = f.z.atan2(-f.y); (if p < -1.6 { most } else { p.clamp(0.0, most) }, 0.0) } _ => aim(bases[n], 0.75 + 0.35 * fnn) }; let p = (p + flut * (0.5 + 0.5 * fnn) + hop * (1.0 + fnn)).max(-0.03); let r = r - swing * (0.5 + 0.4 * fnn) + flut * 0.3; let s = &mut self.back[n]; let most = if self.slide.tails { most.max(s[0].x) } else { most }; // getting up they swing back, they do not snap
            let f = 2.5 - 0.45 * fnn; let (p, r) = (s[0].update(p, f, 0.42, dt).clamp(-0.06, most), s[1].update(r, f, 0.40, dt).clamp(-0.9, 0.9)); g[J::Back1 as usize + n] = bases[n] * rz(r) * rx(-p); }
        let (p, r) = aim(rig.hdq, 0.9); let s = &mut self.hair; let (p, r) = (p * 0.75 + flut + hop * 1.2, r * 0.7 - swing * 0.8); let (p, r) = (s[0].update(p, 2.9, 0.38, dt).clamp(-0.12, 1.2), s[1].update(r, 2.9, 0.38, dt).clamp(-0.8, 0.8)); g[J::HairA as usize] = rig.hdq * rz(r) * rx(-p);
    }
}
