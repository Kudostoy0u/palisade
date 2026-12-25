//! Places on houses that give something off all match long: smoking chimneys, light through windows.
use super::*;

/// Places on houses that give off something all match long. Found once per match.
pub(super) struct Sites { /// (object, rim of the stack)
    chimneys: Vec<(u32, Vec3)>, /// (object, middle of the opening, half width, sun reaches it: tested when first near)
    windows: Vec<(u32, Vec3, f32, Option<bool>)>, /// (object, middle of the fire bed on top of a tower)
    beacons: Vec<(u32, Vec3)> }

impl Sites {
    pub fn find(a: &Assets) -> Sites {
        let mut s = Sites { chimneys: vec![], windows: vec![], beacons: vec![] };
        for (i, o) in a.world.objects.iter().enumerate() {
            let m = a.reg.asset(o.mesh); if m.name == "north/stay_lit" { s.beacons.push((i as u32, o.pos + o.rot * Vec3::Y * 38.9 * o.scale)) } let Some(part) = m.name.strip_prefix("kit/").and_then(|n| n.split('/').nth(1)) else { continue };
            // Somebody is home in every other house.
            if part.starts_with("chimney") { if (i as u32).wrapping_mul(2_654_435_761) >> 31 == 0 { s.chimneys.push((i as u32, o.pos + o.rot * Vec3::Y * m.max.y * o.scale)) } }
            else if part.starts_with("wall_window") && (o.rot * Vec3::NEG_Z).dot(SUN) > 0.25 { s.windows.push((i as u32, o.pos + o.rot * vec3(0.0, 1.9, 0.0), if part.starts_with("wall_window2") { 1.5 } else { 0.8 }, None)) }
        }
        s
    }
    pub fn emit(&mut self, m: &Match, cam: &Camera, v: &View, fx: &mut Fx) {
        let up = |i: u32| m.sim.objects.get(i as usize).is_some_and(|o| o.alive);
        for &(i, p) in &self.chimneys { if p.distance_squared(cam.pos) < 260.0 * 260.0 && v.sees(p + Vec3::Y * 6.0, 14.0) && up(i) { fx.emitter(key(9, i), Emitter::Chimney, p) } }
        for &(i, p) in &self.beacons { if v.sees(p + Vec3::Y * 20.0, 34.0) && up(i) { fx.emitter(key(13, i), Emitter::Beacon, p) } }
        for (i, p, w, lit) in &mut self.windows {
            if p.distance_squared(cam.pos) > 16.0 * 16.0 || !up(*i) { continue }
            if !*lit.get_or_insert_with(|| m.sim.phys.raycast(*p + SUN * 0.5, SUN, 70.0, |_| false).is_none()) { continue }
            let c = *p - SUN * 1.45; if v.sees(c, 2.0) { fx.emitter(key(10, *i), Emitter::LightShaft { half: vec3(*w, 0.95, *w) }, c) }
        }
    }
}
