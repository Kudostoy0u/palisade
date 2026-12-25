//! With PALISADE_HOME pointing to a baked development cache, use --ignored.
use pal_app::{assets, cli::Opts, paths::Paths};
use pal_core::{phys::Owner, *};
use pal_sim::{Sim, SimConfig, Stack};

#[test]
#[ignore = "loads the full island and all character meshes"]
fn carillon_and_walkover_loot() {
    let (a, _) = assets::load(&Opts::default(), &Paths::resolve(), &assets::Progress::default()).unwrap();
    let mut sim = Sim::new(a.world.clone(), &a.reg, &SimConfig { seed: 7, bots: 1, ground_start: true });
    let named = |name: &str| a.world.objects.iter().enumerate()
        .filter(|(_, o)| a.reg.asset(o.mesh).name == name).collect::<Vec<_>>();
    let bases = named("city/stakes");
    assert_eq!(bases.len(), 4);
    let frame = bases[0].1;
    let shafts = named("city/shaft");
    assert!(!shafts.is_empty());
    for (id, floor) in named("city/stake_floor") {
        let ray = sim.phys.raycast(floor.pos + Vec3::Y, Vec3::NEG_Y,
            1.1, |owner| owner != Owner::Object(id as u32)).unwrap();
        assert!((ray.pos.y - floor.pos.y).abs() < 0.02);
    }
    for (root, pier) in bases {
        sim.harm_solid(Owner::Object(root as u32), 10000.0, pier.pos);
        assert!(!sim.objects[root].alive);
    }
    for _ in 0..120 { sim.step(&[InputFrame::default(); 2]); }
    let mut bells = 0;
    for (id, bell) in named("city/bell") {
        if (bell.pos.x - frame.pos.x).abs() < 0.1 {
            bells += 1;
            assert!(!sim.objects[id].alive && sim.objects[id].colliders.is_empty());
        } else {
            // The two foundry bells have their own supports.
            assert!(sim.objects[id].alive);
        }
    }
    assert_eq!(bells, 4);
    for (id, _) in shafts {
        assert!(!sim.objects[id].alive && sim.objects[id].colliders.is_empty());
    }
    let kit = |n| Stack::new(ItemKind::Medkit, Rarity::Uncommon, n);
    sim.actors[0].slots = [Some(kit(1)), None, None, None, None];
    let pos = sim.actors[0].mv.pos + Vec3::Y * 0.25;
    let id = sim.spawn_pickup(kit(3), pos, Vec3::NEG_Y);
    sim.step(&[InputFrame::default(); 2]);
    assert_eq!(sim.actors[0].slots[0].unwrap().count, 3);
    assert!(sim.actors[0].slots[1..].iter().all(Option::is_none));
    assert_eq!(sim.pickups.iter().find(|p| p.id == id).unwrap().stack.count, 1);
}

#[test]
fn beta_locker_allows_each_outfit_and_has_no_locked_shelf_items() {
    use pal_app::{config::Config, connect::lobby::Front};
    let mut front = Front::new();
    let mut config = Config::default();
    let mut profile = pal_profile::Profile::new(1);
    profile.enable_beta_cosmetics();
    front.act(&mut config, LobbyAct::Page(LobbyPage::Locker));
    for part in LockerPart::ALL {
        front.act(&mut config, LobbyAct::Locker(LockerAct::Part(part)));
        let mut page = front.view(&config, &front.home(&config));
        front.shelve(&profile, &config, &mut page);
        if part == LockerPart::Outfit {
            assert_eq!(page.locker.shelf.len(), 9);
        }
        for (place, item) in page.locker.shelf.iter().enumerate() {
            assert!(item.earn.is_none(), "still locked: {}", item.name);
            if part == LockerPart::Outfit {
                front.act(&mut config, LobbyAct::Locker(LockerAct::Choose(part, place as u8)));
                assert_eq!(pal_character::OUTFIT_NAMES[config.outfit as usize], item.name);
            }
        }
    }
}
