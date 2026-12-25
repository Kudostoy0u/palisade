//! Teams between the home screen and a running match: who comes along, what they wear, and whom somebody
//! watches who is out. The rules themselves (damage, places, the last team) are in `pal_sim`.
use pal_core::{ActorId, HomeView, MateHud, MateState, TeamPlan, TeamSize, Vec3, PLACES};
use pal_sim::Actor;

/// The start of a match as the home screen promised it.
#[derive(Clone, Debug, Default)]
pub struct Lineup {
    pub plan: TeamPlan,
    /// Outfits of the player's team by actor id, his own first.
    pub outfits: Vec<u8>,
}

impl Lineup {
    /// `players` = the wish from the settings or the command line, the player among them.
    pub fn new(home: &HomeView, players: u32) -> Lineup {
        let people = home.own_team();
        let plan = TeamPlan::new(home.mode.team, people, home.mode.players(players));
        let standing = home.places.iter().filter(|place| place.kind.stands());
        Lineup { plan, outfits: standing.map(|place| place.outfit).collect() }
    }

    /// Everybody but the player.
    pub fn bots(&self) -> u32 {
        (self.plan.actors() as u32).saturating_sub(1)
    }

    /// Dresses the mates as they stood on the home screen. Nothing to do for somebody who plays alone.
    pub fn dress(&self, actors: &mut [Actor]) {
        if self.plan.size == TeamSize::Solo {
            return;
        }
        for (actor, outfit) in actors.iter_mut().zip(&self.outfits) {
            actor.outfit = *outfit;
        }
    }

    /// May `watcher` look over the shoulder of `other`? As long as a mate lives: only mates.
    pub fn may_watch(&self, watcher: ActorId, other: ActorId, actors: &[Actor]) -> bool {
        self.plan.same(watcher, other) || self.living_mates(watcher, actors).next().is_none()
    }

    /// The living mate nearest to `from`; None when the team is gone or there never was one.
    pub fn nearest_mate(&self, watcher: ActorId, from: Vec3, actors: &[Actor]) -> Option<ActorId> {
        let distance = |actor: &&Actor| actor.mv.pos.distance_squared(from);
        let nearest = self.living_mates(watcher, actors).min_by(|a, b| distance(a).total_cmp(&distance(b)));
        nearest.map(|actor| actor.id)
    }

    /// What the display shows of the player's mates, in the order of their places. `feet` gives the position
    /// that is drawn in this frame, so that a mark over a head does not shake.
    pub fn mates(&self, of: ActorId, actors: &[Actor], feet: impl Fn(usize) -> Vec3) -> Vec<MateHud> {
        let team = self.plan.members(of).take(PLACES).enumerate();
        let others = team.filter(|(_, id)| *id != of);
        let shown = others.filter_map(|(place, id)| {
            let actor = actors.get(id as usize)?;
            Some(MateHud {
                actor: id,
                name: actor.name.clone(),
                place: place as u8,
                bot: actor.bot,
                health: actor.health,
                shield: actor.shield,
                state: state(actor),
                pos: feet(id as usize),
                marker: None,
            })
        });
        shown.collect()
    }

    fn living_mates<'a>(&'a self, of: ActorId, actors: &'a [Actor]) -> impl Iterator<Item = &'a Actor> {
        actors.iter().filter(move |actor| actor.alive && actor.id != of && self.plan.same(of, actor.id))
    }
}

fn state(actor: &Actor) -> MateState {
    match actor.down {
        _ if !actor.alive => MateState::Out,
        None => MateState::Up,
        Some(down) if down.helped > 0.0 => MateState::Reviving { done: down.helped },
        Some(down) => MateState::Down { left: down.left / pal_sim::LAST_STRENGTH },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::{mesh, vec3, Fill, Image, MatchMode, MeshRegistry, Poi, Terrain, Vec2};
    use pal_core::{phys::HeightField, WorldData};
    use pal_sim::{Sim, SimConfig};
    use std::sync::Arc;

    #[test]
    fn a_mate_who_is_down_shows_his_strength_and_the_help() {
        let lineup = Lineup::new(&home(TeamSize::Duo, [Fill::Bot; 3]), 4);
        let mut sim = flat_match(&lineup);
        sim.downs = true;
        let state = |sim: &Sim| lineup.mates(0, &sim.actors, |_| Vec3::ZERO)[0].state;
        assert_eq!(state(&sim), MateState::Up);
        let at = sim.actors[0].mv.pos;
        sim.actors[1].mv.pos = at + Vec3::X;
        sim.harm(1, Some(2), 1000.0, at, None, true);
        assert_eq!(state(&sim), MateState::Down { left: 1.0 });
        assert!(sim.down_view(1).is_some() && sim.down_view(0).is_none());
        if let Some(down) = &mut sim.actors[1].down {
            down.helped = 0.25;
        }
        assert_eq!(state(&sim), MateState::Reviving { done: 0.25 });
        sim.harm(0, Some(2), 1000.0, at, None, true);
        assert_eq!(state(&sim), MateState::Out, "the last one standing fell");
    }

    /// A flat island with nothing on it, and as many bots as the lineup wants.
    fn flat_match(lineup: &Lineup) -> Sim {
        let mut meshes = MeshRegistry::new();
        meshes.add("post", mesh::bbox(Vec3::ONE, 0.1, 1), vec![]);
        let place = |index: usize| Poi {
            name: format!("Place {index}"),
            pos: Vec2::from_angle(index as f32 * 1.3) * 300.0,
            radius: 70.0,
            named: true,
        };
        let ground = HeightField::flat(65, 32.0, 5.0);
        let world = WorldData {
            terrain: Terrain { hf: ground, splat_a: vec![], splat_b: vec![], tint: vec![] },
            objects: vec![],
            loot: vec![],
            pois: (0..5).map(place).collect(),
            water: vec![],
            map: Image::new(1, 1),
            lobby: vec3(0.0, 5.0, 0.0),
        };
        let setup = SimConfig { seed: 3, bots: lineup.bots(), ground_start: true };
        let mode = MatchMode { team: lineup.plan.size, build: true };
        Sim::with_mode(Arc::new(world), &meshes, &setup, &lineup.plan, mode)
    }

    fn home(team: TeamSize, fill: [Fill; 3]) -> HomeView {
        HomeView::offline(MatchMode { team, build: true }, fill, 50, 2, 4)
    }

    #[test]
    fn solo_brings_exactly_the_bots_of_old() {
        for players in [2, 17, 50, 100] {
            let lineup = Lineup::new(&home(TeamSize::Solo, [Fill::Bot; 3]), players);
            assert_eq!(lineup.bots(), players - 1);
            assert_eq!(lineup.plan, TeamPlan::solo(players as usize));
        }
    }

    #[test]
    fn the_match_has_as_many_teams_as_the_home_screen_says() {
        let view = home(TeamSize::Squad, [Fill::Bot, Fill::Empty, Fill::Bot]);
        let lineup = Lineup::new(&view, 50);
        assert_eq!(view.hint, format!("Be the last of {} teams", lineup.plan.teams()));
        assert_eq!(lineup.bots() + 1, 47, "one of the 48 places stays empty");
        assert_eq!(lineup.outfits, [2, 3, 1]);
        assert_eq!(lineup.plan.members(0).count(), 3);
    }

    #[test]
    fn mates_are_dressed_shown_and_watched_before_anybody_else() {
        let lineup = Lineup::new(&home(TeamSize::Trio, [Fill::Bot; 3]), 12);
        let mut sim = flat_match(&lineup);
        lineup.dress(&mut sim.actors);
        let worn: Vec<u8> = sim.actors.iter().take(3).map(|actor| actor.outfit).collect();
        assert_eq!(worn, lineup.outfits);

        sim.actors[1].mv.pos = vec3(90.0, 5.0, 0.0);
        sim.actors[2].mv.pos = vec3(60.0, 5.0, 0.0);
        let feet = |id: usize| sim.actors[id].mv.pos;
        let shown = lineup.mates(0, &sim.actors, feet);
        let places: Vec<(u32, u8)> = shown.iter().map(|mate| (mate.actor, mate.place)).collect();
        assert_eq!(places, [(1, 1), (2, 2)]);
        assert_eq!(lineup.nearest_mate(0, Vec3::ZERO, &sim.actors), Some(2));
        assert!(!lineup.may_watch(0, 5, &sim.actors), "an opponent while two mates live");

        sim.actors[2].alive = false;
        assert_eq!(lineup.nearest_mate(0, Vec3::ZERO, &sim.actors), Some(1));
        assert_eq!(lineup.mates(0, &sim.actors, |_| Vec3::ZERO)[1].state, MateState::Out);
        sim.actors[1].alive = false;
        assert_eq!(lineup.nearest_mate(0, Vec3::ZERO, &sim.actors), None);
        assert!(lineup.may_watch(0, 5, &sim.actors), "the whole team is out");
    }

    #[test]
    fn solo_shows_no_mates_and_changes_no_outfit() {
        let lineup = Lineup::new(&home(TeamSize::Solo, [Fill::Bot; 3]), 6);
        let mut sim = flat_match(&lineup);
        let before: Vec<u8> = sim.actors.iter().map(|actor| actor.outfit).collect();
        lineup.dress(&mut sim.actors);
        assert_eq!(before, sim.actors.iter().map(|actor| actor.outfit).collect::<Vec<_>>());
        assert!(lineup.mates(0, &sim.actors, |_| Vec3::ZERO).is_empty());
        assert!(lineup.may_watch(0, 3, &sim.actors));
    }

    /// Outfits that wait for their textures have a slot already. Neither the dice, the bots nor an edited settings file may put one on.
    #[test]
    fn nobody_wears_an_outfit_that_is_not_offered() {
        let offered = pal_character::OUTFITS_READY as u8;
        for slot in 0..=u8::MAX {
            let config = crate::config::Config::parse(format!("outfit = {slot}").as_bytes());
            assert_eq!(config.outfit, slot % offered, "the settings file says {slot}");
            let view = crate::connect::home::view(&crate::config::Config { mode: MatchMode { team: TeamSize::Squad, build: true }, ..config });
            let lineup = Lineup::new(&view, 50);
            assert!(lineup.outfits.iter().all(|worn| *worn < offered), "the figures on Home: {:?}", lineup.outfits);
        }
        let lineup = Lineup::new(&home(TeamSize::Solo, [Fill::Bot; 3]), 50);
        let mut sim = flat_match(&lineup);
        for seed in 0..200 {
            sim.dress(seed as u8, offered, seed);
            assert!(sim.actors.iter().all(|actor| actor.outfit < offered), "seed {seed}");
        }
    }

    /// Whoever adds a slot finds out here what else has to hold it.
    #[test]
    fn every_slot_has_room_in_the_colours_the_loadout_and_the_snapshot() {
        let slots = pal_character::OUTFITS;
        assert!(slots <= pal_core::colourway::OUTFITS);
        assert!(slots <= pal_profile::Loadout::default().outfit.len());
        assert!(slots <= 1 << 5, "pal_net sends an outfit in 5 bits (ent.rs, Player)");
    }
}
