//! The Four Stakes share the house collapse queue. Each pier stands on
//! its own plinth. Only the bridge spans can carry each other across piers.
use super::*;

impl Houses {
    pub(super) fn link_stakes(&mut self, world: &WorldData, reg: &MeshRegistry) {
        let parts: Vec<_> = world.objects.iter().enumerate().filter_map(|(i, o)| {
            let n = reg.asset(o.mesh).name.strip_prefix("city/")?;
            (n.starts_with("stake") || matches!(n, "shaft" | "bell" | "lever")).then_some((i as u32, n, o.pos))
        }).collect();
        let wall = |n| matches!(n, "shaft" | "stake_end" | "stake_door" | "stake_window" | "stake_passage");
        let deck = |n| matches!(n, "stake_deck" | "stake_landing");
        let beam = |n| matches!(n, "stake_beam" | "stake_long_beam");
        for &(id, n, p) in &parts {
            for &(other, m, q) in &parts {
                if id == other { continue }
                let d = p - q;
                let r = d.x.hypot(d.z);
                // A wall shares load around one storey through its corners.
                if d.y.abs() < 0.01 && ((wall(n) && wall(m) && r < 3.3)
                    || (n == "stake_span" && m == "stake_span" && r < 2.51))
                {
                    self.links.entry(id).or_default().beside.push(other);
                    continue
                }
                let carried = match n {
                    "bell" => beam(m) && r < 0.01 && (d.y + 0.93).abs() < 0.01,
                    "stake_span" => deck(m) && r < 3.76,
                    "stake_beam" | "stake_long_beam" => m == "stake_end" && d.x.abs() < 0.01
                        && d.z.abs() < if n == "stake_beam" { 4.1 } else { 5.3 }
                        && (0.0..4.0).contains(&d.y),
                    "stake_flight" => wall(m) && r < 0.75 && (0.0..4.0).contains(&d.y),
                    "lever" => m == "stakes" && r < 1. && d.y.abs() < 0.01,
                    "stakes" => false,
                    _ => {
                        // Floors and caps sit on all walls in their pier.
                        // A panel has a direct load path through the panel beneath.
                        let rise = if m == "stake_passage" { 3.2 } else { 4. };
                        (wall(m) && (d.y - rise).abs() < 0.01 && r < 2.4)
                            || (m == "stakes" && wall(n) && d.y.abs() < 0.01 && r < 2.4)
                    }
                };
                if carried {
                    self.links.entry(id).or_default().below.push(other);
                    self.links.entry(other).or_default().above.push(id);
                }
            }
        }
    }
}
