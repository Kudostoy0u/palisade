//! Samples the surroundings for ambience and picks the music mood.
use crate::{assets::Assets, play::*};
use pal_audio::{Ambient, MusicMood};
use pal_core::{phys::Owner, scene::Camera, *};
use pal_sim::Phase;

const CELL: f32 = 32.0; const N: usize = (WORLD_HALF * 2.0 / CELL) as usize;
pub struct Soundscape { trees: Vec<f32>, /// snow, meadow and autumn shares per cell for the ambient particles
    ground: Vec<[f32; 3]>, next: f32, amb: Ambient, target: (f32, f32, f32), chests: Vec<Vec3>, mood: MusicMood, mood_hold: f32 }
impl Soundscape {
    pub fn new(a: &Assets) -> Self {
        let mut trees = vec![0.0; N * N]; const T: [&str; 6] = ["oak", "maple", "birch", "pine", "palm", "bush"];
        let leafy: Vec<bool> = a.reg.meshes.iter().map(|m| m.name.strip_prefix("nature/").is_some_and(|n| T.iter().any(|t| n.starts_with(t)))).collect();
        for o in &a.world.objects { if leafy[o.mesh.0 as usize] { trees[cell(o.pos)] += 1.0 } } for t in &mut trees { *t = (*t / 14.0f32).min(1.0) }
        let autumn: Vec<bool> = a.reg.meshes.iter().map(|m| m.name == "nature/maple_b").collect(); let mut ground = vec![[0.0f32; 3]; N * N]; let mut n = vec![0u32; N * N]; let t = &a.world.terrain; let hf = &t.hf;
        for j in (0..hf.n).step_by(2) { for i in (0..hf.n).step_by(2) { let k = j * hf.n + i; let p = hf.origin + vec2(i as f32, j as f32) * hf.spacing; let c = cell(vec3(p.x, 0.0, p.y)); if let (Some(x), Some(y)) = (t.splat_a.get(k), t.splat_b.get(k)) { ground[c][0] += y[1] as f32 / 255.0; ground[c][1] += x[1] as f32 / 255.0; n[c] += 1 } } }
        for (g, n) in ground.iter_mut().zip(&n) { let k = 1.0 / (*n).max(1) as f32; g[0] *= k; g[1] *= k }
        for o in &a.world.objects { if autumn[o.mesh.0 as usize] { let g = &mut ground[cell(o.pos)][2]; *g = (*g + 0.2).min(1.0) } }
        Soundscape { trees, ground, next: 0.0, amb: Ambient::default(), target: (0.0, 0.0, 0.0), chests: vec![], mood: MusicMood::None, mood_hold: 0.0 }
    }
    pub fn biome(&self, p: Vec3) -> pal_fx::Biome { let c = cell(p); let g = self.ground[c]; pal_fx::Biome { forest: self.trees[c], meadow: g[1].min(1.0), snow: g[0].min(1.0), autumn: g[2] } }
    pub fn menu(&mut self) -> (MusicMood, &Ambient) { self.amb = Ambient { forest: 0.3, storm_dist: 9999.0, ..Default::default() }; self.mood = MusicMood::Menu; (self.mood, &self.amb) }
    pub fn sample(&mut self, m: &Match, a: &Assets, cam: &Camera, dt: f32) -> (MusicMood, &Ambient) {
        let ac = m.viewed(); let pos = if ac.mv.mode == MoveMode::Transport { cam.pos } else { ac.mv.pos }; self.next -= dt;
        if self.next <= 0.0 { // ten times a second is plenty, and keeps the rays off the frame budget
            self.next = 0.1; let hf = &m.sim.phys.hf; let mut wet = 0; for i in 0..12 { let an = i as f32 * 0.5236; for r in [8.0, 28.0] { let p = pos + vec3(an.cos(), 0., an.sin()) * r; if hf.height(p.x, p.z) < 0.1 { wet += 1 } } }
            let roof = m.sim.phys.raycast(pos + Vec3::Y * 1.5, Vec3::Y, 9.0, |o| o == Owner::Terrain).is_some(); let high = 1.0 - math::smoothstep(30.0, 120.0, pos.y - hf.height(pos.x, pos.z));
            self.target = (wet as f32 / 24.0 * high, self.trees[cell(pos)] * high, roof as i32 as f32);
            self.chests.clear(); self.chests.extend(m.sim.chests.iter().filter(|c| !c.opened && !c.ammo && c.pos.distance_squared(pos) < 24.0 * 24.0).map(|c| c.pos));
        }
        let s = &m.sim.storm; let k = 1.0 - (-4.0 * dt).exp(); let b = &mut self.amb; b.near_water += (self.target.0 - b.near_water) * k; b.forest += (self.target.1 - b.forest) * k; b.indoors += (self.target.2 - b.indoors) * k;
        b.mode = ac.mv.mode; b.altitude = (pos.y - m.sim.phys.ground(pos.x, pos.z).max(0.0)).max(0.0); b.in_storm = ac.in_storm; b.storm_dist = if s.active { s.radius - vec2(pos.x, pos.z).distance(s.center) } else { 9999.0 };
        b.transport = m.sim.transport.active.then(|| m.transport_pos()); b.low_health = ac.alive && ac.health < 30.0; b.chests.clone_from(&self.chests); b.bonded = m.sim.chests.iter().find(|c| c.bonded && !c.opened && c.pos.distance_squared(pos) < 24.0 * 24.0).map(|c| c.pos);
        let want = if m.won_for.is_some() { MusicMood::Victory } else if m.dead_for.is_some_and(|d| d > 1.0 && d < 24.0) { MusicMood::Defeat } else if m.sim.phase == Phase::Transport || matches!(ac.mv.mode, MoveMode::Transport | MoveMode::Skydive | MoveMode::Glide) { MusicMood::Drop } else if m.sim.alive() <= 10 && m.sim.phase == Phase::Playing || (ac.in_storm && ac.alive) { MusicMood::Tension } else { MusicMood::None };
        self.mood_hold -= dt; if want != self.mood && (self.mood_hold <= 0.0 || matches!(want, MusicMood::Victory | MusicMood::Defeat)) { self.mood = want; self.mood_hold = 6.0 }
        let _ = a; (self.mood, &self.amb)
    }
}
fn cell(p: Vec3) -> usize { let f = |v: f32| (((v + WORLD_HALF) / CELL) as usize).min(N - 1); f(p.z) * N + f(p.x) }
