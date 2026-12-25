//! The house assembler places panels on a 5 m grid, one storey every 4 m.
//! A deck shares load through edge neighbours. A wall or furnishing on
//! that deck goes in the next wave, so damage travels up through the house.
mod stakes;
use crate::*;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Default)]
struct Links {
    below: Vec<u32>,
    beside: Vec<u32>,
    above: Vec<u32>,
}

#[derive(Default)]
pub(crate) struct Houses {
    links: HashMap<u32, Links>,
    pub(crate) checks: VecDeque<(u64, u32)>,
}

impl Houses {
    pub(crate) fn new(world: &WorldData, reg: &MeshRegistry) -> Self {
        let mut houses = Self::default();
        let mut grid = HashMap::<(i32, i32), Vec<u32>>::new();
        let mut decks = vec![];
        let mut walls = HashSet::new();
        let mut wall_order = Vec::new();
        let cell = |x: f32| (x / 5.).floor() as i32;
        for (i, o) in world.objects.iter().enumerate() {
            let id = i as u32;
            let name = reg.asset(o.mesh).name.as_str();
            if !name.starts_with("kit/") && !name.starts_with("clutter/") && !name.starts_with("room/") { continue }
            grid.entry((cell(o.pos.x), cell(o.pos.z))).or_default().push(id);
            if !name.starts_with("kit/") { continue }
            let part = name.rsplit('/').next().unwrap().split('.').next().unwrap();
            match part {
                "floor" | "floor_stairwell" | "roof_flat" | "roof_slope" | "gable_end_l" | "gable_end_r" => {
                    let y = o.pos.y + if part == "roof_flat" { 0.25 } else { 0. };
                    decks.push((id, o.pos.with_y(y)));
                }
                "gable_l" | "gable_r" | "wall_half" => (),
                p if WALLS.contains(&p) || p.starts_with("wall_") => { walls.insert(id); wall_order.push(id); }
                _ => (),
            }
        }
        let links = &mut houses.links;
        let mut elevated = HashSet::new();
        let mut frontier = vec![];
        let mut loads = vec![];
        let levels: HashMap<_, _> = decks.iter().copied().collect();
        for &(deck, p) in &decks {
            let node = links.entry(deck).or_default();
            for x in cell(p.x - 5.05)..=cell(p.x + 5.05) {
                for z in cell(p.z - 5.05)..=cell(p.z + 5.05) {
                    for &id in grid.get(&(x, z)).into_iter().flatten() {
                        if id == deck { continue }
                        if let Some(q) = levels.get(&id) {
                            let d = (*q - p).abs();
                            if d.y < 0.1 && d.x.min(d.z) < 0.1 && d.x.max(d.z) < 5.05 {
                                node.beside.push(id);
                            }
                            continue
                        }
                        let d = world.objects[id as usize].pos - p;
                        if d.x.abs().max(d.z.abs()) > 2.55 { continue }
                        if walls.contains(&id) && (d.y + 4.).abs() < 0.15 {
                            node.below.push(id);
                        } else if (-0.35..3.65).contains(&d.y) {
                            loads.push((deck, id));
                        }
                    }
                }
            }
            if !node.below.is_empty() { frontier.push(deck); }
        }
        // Only decks originally carried by walls can lose support. Leave
        // ground floors and independently authored platforms alone.
        while let Some(id) = frontier.pop() {
            if elevated.insert(id) { frontier.extend(&links[&id].beside); }
        }
        links.retain(|id, _| elevated.contains(id));
        for (deck, _) in decks {
            if !elevated.contains(&deck) { continue }
            for wall in links[&deck].below.clone() { links.entry(wall).or_default().above.push(deck); }
        }
        for (deck, load) in loads {
            if elevated.contains(&deck) {
                links.entry(load).or_default().below.push(deck);
                links.get_mut(&deck).unwrap().above.push(load);
            }
        }
        // Double-height rooms have stacked walls with no slab between.
        for wall in wall_order {
            if links.get(&wall).is_some_and(|node| !node.below.is_empty()) { continue }
            let p = world.objects[wall as usize].pos;
            for &id in grid.get(&(cell(p.x), cell(p.z))).into_iter().flatten() {
                if walls.contains(&id) && (world.objects[id as usize].pos + Vec3::Y * 4.).distance_squared(p) < 0.01 {
                    links.entry(id).or_default().above.push(wall);
                    links.entry(wall).or_default().below.push(id);
                }
            }
        }
        houses.link_stakes(world, reg);
        houses
    }

    pub(crate) fn removed(&mut self, id: u32, tick: u64) {
        if let Some(node) = self.links.get(&id) {
            self.checks.extend(node.above.iter().chain(&node.beside).map(|&child| (tick + 5, child)));
        }
    }

    fn supported(&self, id: u32, objects: &[ObjState]) -> bool {
        let alive = |i: &u32| objects[*i as usize].alive;
        if self.links[&id].below.iter().any(alive) { return true }
        let mut seen = HashSet::new();
        let mut stack = vec![id];
        while let Some(i) = stack.pop() {
            if !seen.insert(i) { continue }
            let node = &self.links[&i];
            if node.below.iter().any(alive) { return true }
            stack.extend(node.beside.iter().filter(|i| alive(i)));
        }
        false
    }
}

impl Sim {
    pub(crate) fn step_houses(&mut self) {
        if self.ghost() { return }
        while let Some(&(due, id)) = self.houses.checks.front() {
            if due > self.tick { break }
            self.houses.checks.pop_front();
            if !self.objects[id as usize].alive || self.houses.supported(id, &self.objects) { continue }
            let o = &self.world.objects[id as usize];
            let pos = o.pos + o.rot * Vec3::Y * self.half[id as usize].y;
            self.fall_with_wall(id, pos);
            for (j, at) in self.take_hangings(id) { self.fall_with_wall(j, at) }
        }
    }
}
