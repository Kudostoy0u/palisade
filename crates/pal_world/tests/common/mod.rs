//! Walks the player's capsule through placed colliders, for the building and island tests.
use pal_core::phys::{capsule_shape, Near, PhysWorld};
use pal_core::*;
/// Player capsule and mover limits.
const CR: f32 = 0.36; const CH: f32 = 1.8; const STEP: f32 = 0.5;
/// Levels a capsule can stand on, per lattice column, and which of them are connected to the outside.
pub struct Nav { lo: Vec2, n: (i32, i32), stand: Vec<Vec<f32>>, seen: Vec<Vec<bool>> }
const L: f32 = 0.25; const DY: f32 = 0.08;
impl Nav {
    pub fn new(p: &PhysWorld, lo: Vec2, hi: Vec2, top: f32) -> Nav { let (lo, hi) = (lo - 5.5, hi + 5.5); /* porches with steps reach 3.5 m out */ let n = (((hi.x - lo.x) / L) as i32, ((hi.y - lo.y) / L) as i32); let ny = (top / DY) as i32 + 8; let mut stand = Vec::with_capacity((n.0 * n.1) as usize); let mut free_col: Vec<Vec<bool>> = vec![]; let mut near: Vec<Near> = vec![];
        for j in 0..n.1 { for i in 0..n.0 { let c = lo + (vec2(i as f32, j as f32) + 0.5) * L; p.gather(vec3(c.x - CR, -1.0, c.y - CR), vec3(c.x + CR, top + 3.0, c.y + CR), &mut near); let free: Vec<bool> = (0..ny).map(|k| { let y = k as f32 * DY; let (a, b) = (vec3(c.x, y + CR + 0.02, c.y), vec3(c.x, y + CH - CR, c.y)); !near.iter().any(|q| q.lo.y < b.y + CR && q.hi.y > y && capsule_shape(&q.shape, a, b, CR).is_some_and(|h| h.1 > 0.01)) }).collect();
            stand.push((0..ny as usize).filter(|k| free[*k] && (*k == 0 || !free[*k - 1])).map(|k| k as f32 * DY).collect()); free_col.push(free) } }
        let mut seen: Vec<Vec<bool>> = stand.iter().map(|s: &Vec<f32>| vec![false; s.len()]).collect(); let mut st: Vec<(usize, usize)> = vec![]; for i in 0..stand.len() { let (x, z) = (i as i32 % n.0, i as i32 / n.0); if (x < 2 || z < 2 || x > n.0 - 3 || z > n.1 - 3) && stand[i].first() == Some(&0.0) { seen[i][0] = true; st.push((i, 0)) } }
        while let Some((i, k)) = st.pop() { let y = stand[i][k]; let (x, z) = (i as i32 % n.0, i as i32 / n.0); for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let (x2, z2) = (x + dx, z + dz); if x2 < 0 || z2 < 0 || x2 >= n.0 || z2 >= n.1 { continue } let j = (z2 * n.0 + x2) as usize; for m in 0..stand[j].len() { let y2 = stand[j][m]; if seen[j][m] || y2 - y > STEP || y - y2 > STEP { continue } let hi = (y.max(y2) / DY).round() as usize; if !free_col[i][hi] || !free_col[j][hi] { continue } seen[j][m] = true; st.push((j, m)) } } }
        Nav { lo, n, stand, seen } }
    /// Reached standing position within `r` of p in plan and 0.75 m in height.
    pub fn reached(&self, p: Vec3, r: f32) -> bool { let c = (vec2(p.x, p.z) - self.lo) / L; let k = (r / L).ceil() as i32; for j in c.y as i32 - k..=c.y as i32 + k { for i in c.x as i32 - k..=c.x as i32 + k { if i < 0 || j < 0 || i >= self.n.0 || j >= self.n.1 { continue } let q = self.lo + (vec2(i as f32, j as f32) + 0.5) * L; if q.distance(vec2(p.x, p.z)) > r { continue } let a = (j * self.n.0 + i) as usize; if (0..self.stand[a].len()).any(|m| self.seen[a][m] && (self.stand[a][m] - p.y).abs() < 0.75) { return true } } } false }
}
