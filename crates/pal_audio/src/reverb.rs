//! Eight-line feedback delay network, Householder mixing, one-pole damping. Used live (small) and offline for music.
const LENS: [usize; 8] = [1433, 1601, 1867, 2053, 2251, 2399, 2617, 2797];
const MASK: usize = 4095;
pub struct Fdn { buf: Box<[[f32; 8]]>, w: usize, lp: [f32; 8], gain: [f32; 8], damp: f32, hp: [f32; 2], pre: Box<[f32]>, pw: usize, pub predelay: usize }
impl Fdn {
    pub fn new() -> Fdn { let mut f = Fdn { buf: vec![[0.0; 8]; MASK + 1].into(), w: 0, lp: [0.0; 8], gain: [0.0; 8], damp: 0.4, hp: [0.0; 2], pre: vec![0.0; 4096].into(), pw: 0, predelay: 480 }; f.set(1.2, 4500.0); f }
    /// rt60 seconds, damping cutoff Hz
    pub fn set(&mut self, rt: f32, fc: f32) { for i in 0..8 { self.gain[i] = 10f32.powf(-3.0 * LENS[i] as f32 / 48_000.0 / rt.max(0.05)) } self.damp = 1.0 - (-std::f32::consts::TAU * fc / 48_000.0).exp(); }
    pub fn clear(&mut self) { self.buf.fill([0.0; 8]); self.lp = [0.0; 8]; self.hp = [0.0; 2]; self.pre.fill(0.0) }
    /// adds wet stereo to l/r; `early` adds the first bounces of a room (walls 1 to 6 m away), different for each ear
    pub fn run(&mut self, input: &[f32], l: &mut [f32], r: &mut [f32], wet: f32, early: f32) {
        if early > 0.01 {
            const T: [[(usize, f32); 5]; 2] = [[(151, 0.80), (367, -0.62), (598, 0.50), (941, 0.36), (1327, -0.25)], [(197, 0.76), (311, 0.60), (683, -0.47), (1069, 0.33), (1459, 0.22)]];
            // every tap is longer than the engine's 64-frame block, so the pre-delay line already holds what it reads
            for (o, t) in [&mut *l, &mut *r].into_iter().zip(&T) { for &(d, g) in t { let g = g * early; let s = self.pw.wrapping_sub(d); for (k, o) in o.iter_mut().enumerate() { *o += self.pre[s.wrapping_add(k) & 4095] * g } } }
        }
        let (gain, damp) = (self.gain, self.damp);
        for ((x, l), r) in input.iter().zip(l).zip(r) {
            self.pre[self.pw & 4095] = *x + 1e-20; let x = self.pre[(self.pw.wrapping_sub(self.predelay)) & 4095]; self.pw = self.pw.wrapping_add(1);
            let mut o = [0.0f32; 8];
            for i in 0..8 { o[i] = self.buf[(self.w.wrapping_sub(LENS[i])) & MASK][i] }
            for i in 0..8 { self.lp[i] += (o[i] - self.lp[i]) * damp; }
            let mut fb = [0.0f32; 8]; let mut sum = 0.0;
            for i in 0..8 { fb[i] = self.lp[i] * gain[i]; sum += fb[i] }
            sum *= 0.25; let row = &mut self.buf[self.w & MASK];
            for i in 0..8 { row[i] = fb[i] - sum + if i & 1 == 0 { x } else { -x } * 0.35 }
            self.w = self.w.wrapping_add(1);
            let a = fb[0] - fb[1] + fb[2] + fb[3] - fb[6]; let b = fb[4] + fb[5] - fb[7] - fb[2] + fb[1];
            // keep the tail out of the sub range
            self.hp[0] += (a - self.hp[0]) * 0.018; self.hp[1] += (b - self.hp[1]) * 0.018;
            *l += (a - self.hp[0]) * wet; *r += (b - self.hp[1]) * wet;
        }
    }
}
impl Default for Fdn { fn default() -> Self { Self::new() } }
