//! Joining, leaving, coming back, and a match under attack.
use pal_core::*;
use pal_net::{bits::Reader, fields::Fields, *};
use pal_server::{door::Door, host::Host, island::{self, Island}, room::Room};
use std::sync::OnceLock;
fn isl() -> &'static Island { static I: OnceLock<Island> = OnceLock::new(); I.get_or_init(|| island::build(1)) }
fn room(actors: u32) -> Room { Room::new(Host::new(isl(), 5, actors, 0, 0.5, true), 77) }
fn hello(name: &str) -> Hello { Hello { protocol: PROTOCOL, build: 1, island: 1, key: 0, name: name.into(), outfit: 2 } }
fn input(first: u32, n: u32) -> Vec<u8> { let mut w = bits::Writer::new(); w.bits(Tag::Input as u32, 8); InputPacket { ack: 0, mask: 0, first, inputs: vec![NetInput::default(); n as usize] }.write(&mut w); w.finish() }
#[test]
fn joining_leaving_and_coming_back() {
    let mut r = room(4); assert!(matches!(r.join(&Hello { protocol: 99, ..hello("Ada") }), Err(Refusal::Version))); assert!(matches!(r.join(&hello("\u{7}")), Err(Refusal::Name)));
    let (a, w) = r.join(&hello("Ada")).unwrap(); assert_eq!(r.host.sim.actors[w.me as usize].name, "Ada"); assert!(!r.host.sim.actors[w.me as usize].bot);
    for n in ["Bo", "Cy", "Di"] { r.join(&hello(n)).unwrap(); } assert!(matches!(r.join(&hello("Ed")), Err(Refusal::Full)));
    r.leave(a); assert!(r.host.sim.actors[w.me as usize].bot); for _ in 0..120 { r.tick() } assert!(matches!(r.join(&Hello { key: w.key ^ 2, ..hello("Eve") }), Err(Refusal::Full)), "a wrong key gets nobody's place");
    let (b, x) = r.join(&Hello { key: w.key, ..hello("Ada") }).unwrap(); assert_eq!((a, w.me, w.key), (b, x.me, x.key)); assert!(!r.host.sim.actors[w.me as usize].bot);
    // silence counts as leaving, and a bot plays on
    // but whoever has said nothing yet is still loading and has 45 seconds
    for _ in 0..400 { r.tick() } assert!(r.seats[b].here); r.packet(b, &input(r.host.sim.tick as u32 + 1, 1));
    for _ in 0..400 { r.tick() } assert!(!r.seats[b].here); assert!(r.host.sim.actors[w.me as usize].bot);
}
#[test]
fn a_match_survives_an_attacker() {
    let mut r = room(12); let (k, _) = r.join(&hello("Mallory")).unwrap(); let (h, _) = r.join(&hello("Honest")).unwrap(); let mut g = math::Rng::new(3); let mut worst = 0.0f64;
    for t in 0..1800u32 { let now = r.host.sim.tick as u32; r.packet(h, &input(now + 1, 4));
        for _ in 0..200 { let mut p = match g.below(4) { 0 => (0..g.below(1400)).map(|_| g.u32() as u8).collect::<Vec<u8>>(), 1 => input(g.u32(), 31), 2 => input(now.wrapping_add(g.below(60) as u32), 30), _ => { let mut p = input(now + 1, 20); for _ in 0..8 { let i = g.below(p.len()); p[i] = g.u32() as u8 } p } }; if let Some(b) = p.first_mut() { if g.chance(0.9) { *b = Tag::Input as u8 } } r.packet(k, &p); r.packet(g.below(9000), &p) }
        let c = std::time::Instant::now(); r.tick(); worst = worst.max(c.elapsed().as_secs_f64()); assert!(r.out.iter().all(|p| p.1.len() <= MAX_PACKET), "packet too long at {t}"); assert!(r.host.sim.actors.iter().all(|a| a.mv.pos.is_finite())); r.host.sim.events.clear() }
    assert!(r.seats[h].here && r.seats[h].stat.missed == 0, "the honest player lost {} inputs", r.seats[h].stat.missed); println!("slowest tick {:.1} ms", worst * 1e3);
}
#[test]
fn through_a_real_socket() {
    let mut r = room(6); let mut d = Door::open(0, 1, 1).unwrap(); let to = |p: u16| std::net::SocketAddr::from(([127, 0, 0, 1], p)); assert!(udp::UdpLink::to(([192, 0, 2, 1], 7177).into()).is_err(), "never off this machine");
    let mut l = udp::UdpLink::to(to(d.port())).unwrap(); let mut bad = udp::UdpLink::to(to(d.port())).unwrap(); let (mut k, mut kb) = (udp::Knock::new(hello("Ada")), udp::Knock::new(Hello { island: 9, ..hello("Bo") })); let (mut got, mut no) = (None, None);
    for _ in 0..60 { d.listen(&mut r); if got.is_none() { if let udp::Answer::In(w) = k.tick(&mut l) { got = Some(w) } } if no.is_none() { if let udp::Answer::No(e) = kb.tick(&mut bad) { no = Some(e) } } std::thread::sleep(std::time::Duration::from_millis(1)) }
    let w = got.expect("an answer"); assert_eq!(no, Some(Refusal::Island)); let mut n = 0; for _ in 0..60 { l.send(&input(r.host.sim.tick as u32 + 1, 2)); std::thread::sleep(std::time::Duration::from_millis(1)); d.listen(&mut r); r.tick(); d.tell(&mut r); while let Some(p) = l.recv() { n += (Tag::of(&p) == Some(Tag::Snapshot)) as u32 } }
    assert!(n >= 28, "{n} snapshots"); assert!(r.seats[0].stat.up > 0 && r.seats[0].me == w.me); let _ = Reader::new(&[]);
}

/// Packets of one player, kept in memory.
#[derive(Default)]
struct Wire { out: Vec<Vec<u8>>, inn: std::collections::VecDeque<Vec<u8>> }
impl Link for Wire {
    fn send(&mut self, p: &[u8]) { self.out.push(p.to_vec()) }
    fn recv(&mut self) -> Option<Vec<u8>> { self.inn.pop_front() }
}

#[test]
fn a_team_shares_its_place_and_watches_only_mates() {
    let mode = MatchMode { team: TeamSize::Duo, build: true };
    let host = Host::with_teams(isl(), 5, 1, &TeamPlan::new(mode.team, 2, 8), mode, 0.5, true);
    let mut room = Room::new(host, 77);
    let (_, ada) = room.join(&hello("Ada")).unwrap();
    let (seat, bo) = room.join(&hello("Bo")).unwrap();
    assert_eq!((ada.me, bo.me, bo.own, bo.mode), (0, 1, 2, mode));
    assert_eq!(bo.plan(), *room.host.sim.plan());
    assert_eq!(Welcome::read(&bo.write()), Some(bo));

    let setup = pal_sim::SimConfig { seed: 0, bots: bo.actors - 1, ground_start: true };
    let mut sim = pal_sim::Sim::with_mode(isl().world.clone(), &isl().reg, &setup, &bo.plan(), bo.mode);
    let mut living = pal_living::Living::new(&sim, &isl().reg);
    let mut cars = pal_vehicle::Vehicles::new(&mut sim, &[]);
    let mut sandbox = known(&mut sim, bo.sites);
    // a hit means out here; the rule with people on the ground: a_winner_on_the_ground_gets_up_in_his_own_copy
    (room.host.sim.downs, sim.downs) = (false, false);
    let (mut client, mut wire) = (Client::new(&mut sim, bo), Wire::default());
    // runs the match and returns what Bo's own game was told
    let mut run = |room: &mut Room, watch: u8, ticks: u32| {
        let mut told = vec![];
        for _ in 0..ticks {
            let mut copy = client::Copy { sim: &mut sim, living: &mut living, cars: &mut cars, sandbox: &mut sandbox };
            client.tick(&mut copy, &InputFrame::default(), Some(pal_sim::net::Cmd::Watch(watch)), &mut wire);
            for packet in wire.out.drain(..) { room.packet(seat, &packet) }
            room.tick();
            room.host.sim.events.clear();
            wire.inn.extend(room.out.drain(..).filter(|p| p.0 == seat).map(|p| p.1));
            told.append(&mut sim.events);
        }
        (told, sim.actors[0].place)
    };
    let lost = |told: &[GameEvent]| told.iter().filter(|e| matches!(e, GameEvent::MatchLost { .. })).count();

    run(&mut room, 3, 60);
    assert!(room.host.sim.harm(1, None, 1000.0, Vec3::ZERO, None, true));
    let (told, place) = run(&mut room, 3, 40);
    assert_eq!((lost(&told), place), (0, 0), "Ada still plays, so nothing is decided for Bo");
    assert_eq!(room.eyes(seat).map(|a| a.id), Some(0), "he asked for a rival and sees Ada");

    assert!(room.host.sim.harm(0, None, 1000.0, Vec3::ZERO, None, true));
    let (told, place) = run(&mut room, 3, 40);
    assert_eq!((lost(&told), place), (1, room.host.sim.actors[1].place));
    assert!(place > 1 && place == room.host.sim.actors[0].place);
    assert!(told.iter().any(|e| matches!(e, GameEvent::TeamOut { team: 0, .. })));
    assert_eq!(room.eyes(seat).map(|a| a.id), Some(3), "the team is out: now he may look at anybody");
}

/// Bo lies on the ground when his mate wins the match: he sees with his own eyes all the time, and his own game shows him on his feet.
#[test]
fn a_winner_on_the_ground_gets_up_in_his_own_copy() {
    let mode = MatchMode { team: TeamSize::Duo, build: true };
    let mut room = Room::new(Host::with_teams(isl(), 5, 1, &TeamPlan::new(mode.team, 2, 4), mode, 0.5, true), 77);
    let (mut ada, mut bo) = (Mac::join(&mut room, "Ada"), Mac::join(&mut room, "Bo"));
    for sim in [&mut room.host.sim, &mut ada.sim, &mut bo.sim] { sim.downs = true }
    let idle = InputFrame::default();
    let mut run = |room: &mut Room, bo: &mut Mac, ticks: u32| for _ in 0..ticks { Mac::together(room, &mut [(&mut ada, &idle), (&mut *bo, &idle)]) };
    run(&mut room, &mut bo, 60);
    assert!(room.host.sim.harm(1, None, 1000.0, Vec3::ZERO, None, true));
    run(&mut room, &mut bo, 40);
    assert!(room.host.sim.actors[1].down.is_some() && bo.sim.actors[0].down.is_some() && bo.sim.actors[0].alive);
    assert_eq!(room.eyes(bo.seat).map(|a| a.id), Some(1), "down is not out: he sees with his own eyes");
    for id in 2..4 { room.host.sim.harm(id, Some(0), 1000.0, Vec3::ZERO, None, true); }
    run(&mut room, &mut bo, 40);
    assert_eq!(room.host.sim.phase, pal_sim::Phase::Over);
    assert!(room.host.sim.actors[1].stands() && bo.sim.actors[0].stands(), "up in the match and in his own copy");
}

/// The sandbox as a player's machine builds it: without the buried caches.
fn known(sim: &mut pal_sim::Sim, sites: u64) -> pal_sandbox::Sandbox {
    let sites = pal_sandbox::Sites::plan_for(&sim.world, &isl().reg, &sim.phys, sites, None);
    pal_sandbox::Sandbox::with_sites(sim, sites, 0)
}

/// One player's own copy of the match, on a line without delay.
struct Mac { sim: pal_sim::Sim, living: pal_living::Living, cars: pal_vehicle::Vehicles, sandbox: pal_sandbox::Sandbox, client: Client, wire: Wire, seat: usize }
impl Mac {
    fn join(room: &mut Room, name: &str) -> Mac { Mac::enter(room, name, true) }
    /// `ground`: as the match was made, starting on the ground or waiting for the departure.
    fn enter(room: &mut Room, name: &str, ground: bool) -> Mac {
        let (seat, welcome) = room.join(&hello(name)).unwrap();
        let setup = pal_sim::SimConfig { seed: 0, bots: welcome.actors - 1, ground_start: ground };
        let mut sim = pal_sim::Sim::with_mode(isl().world.clone(), &isl().reg, &setup, &welcome.plan(), welcome.mode);
        let living = pal_living::Living::new(&sim, &isl().reg);
        let sandbox = known(&mut sim, welcome.sites);
        let cars = pal_vehicle::Vehicles::new(&mut sim, &[]);
        let client = Client::new(&mut sim, welcome);
        Mac { sim, living, cars, sandbox, client, wire: Wire::default(), seat }
    }
    fn tick(&mut self, room: &mut Room, frame: &InputFrame) { Mac::together(room, &mut [(self, frame)]) }
    /// One tick for everybody in the room, each with his own keys.
    fn together(room: &mut Room, players: &mut [(&mut Mac, &InputFrame)]) {
        for (mac, frame) in players.iter_mut() {
            let mut copy = client::Copy { sim: &mut mac.sim, living: &mut mac.living, cars: &mut mac.cars, sandbox: &mut mac.sandbox };
            mac.client.tick(&mut copy, frame, None, &mut mac.wire);
            for packet in mac.wire.out.drain(..) { room.packet(mac.seat, &packet) }
        }
        room.tick();
        room.host.sim.events.clear();
        let packets = std::mem::take(&mut room.out);
        for (mac, _) in players.iter_mut() {
            mac.sim.events.clear();
            mac.wire.inn.extend(packets.iter().filter(|p| p.0 == mac.seat).map(|p| p.1.clone()));
        }
    }
}

/// Which lockers are bonded changes from match to match: nobody learns it from afar, and whoever stands there sees it before opening.
#[test]
fn a_bonded_locker_shows_itself_from_near() {
    let mut room = room(4);
    let mut mac = Mac::join(&mut room, "Bo");
    let me = room.seats[mac.seat].me as usize;
    assert!(mac.sim.chests.iter().all(|c| !c.bonded), "the copy knows of none");

    let (id, place) = room.host.sim.chests.iter().find(|c| c.bonded).map(|c| (c.id, c.pos)).expect("a bonded locker in this match");
    let mut known = |at: Vec3| {
        for _ in 0..60 {
            room.host.sim.actors[me].mv.pos = at;
            mac.tick(&mut room, &InputFrame::default());
        }
        mac.sim.chests.iter().filter(|c| c.bonded).map(|c| c.id).collect::<Vec<u32>>()
    };
    assert!(known(place + Vec3::Y * 400.0).is_empty());
    assert_eq!(known(place + Vec3::Y * 2.0), vec![id]);
}

/// A slide starts on the press, the server agrees with every tick of it, and others can see it.
#[test]
fn a_slide_is_the_same_on_both_sides() {
    let mut room = room(2);
    let mut mac = Mac::join(&mut room, "Bo");
    let me = room.seats[mac.seat].me as usize;
    for _ in 0..60 { mac.tick(&mut room, &InputFrame::default()) }
    // the first direction in which there is room to run
    let mut slid = 0;
    for turn in 0..8 {
        let mut frame = InputFrame { mv: Vec2::Y, sprint: true, yaw: turn as f32 * 0.785, ..Default::default() };
        for _ in 0..50 { mac.tick(&mut room, &frame) }
        frame.crouch_pressed = true;
        mac.tick(&mut room, &frame);
        frame.crouch_pressed = false;
        for _ in 0..90 {
            mac.tick(&mut room, &frame);
            let there = &room.host.sim.actors[me];
            if there.mv.slide > 0.0 && mac.sim.actors[0].mv.slide > 0.0 { slid += 1 }
            let seen = state::Body::unpack_for(&state::Body::of(there, 0).pack(), 9);
            assert_eq!(seen.slide > 0.0, there.mv.slide > 0.0);
            assert!((seen.slide - there.mv.slide).abs() < 0.06);
        }
    }
    assert!(slid > 40, "slid for {slid} ticks");
    assert_eq!(mac.client.stats.replays.get("slide"), None, "{:?}", mac.client.stats.replays);
}

/// Without building: the player sees his own buffer as the server counts it, and the build keys do nothing on either side.
#[test]
fn the_buffer_without_building_is_told() {
    let mode = MatchMode { team: TeamSize::Solo, build: false };
    let mut room = Room::new(Host::with_teams(isl(), 5, 1, &TeamPlan::solo(2), mode, 0.5, true), 77);
    let mut mac = Mac::join(&mut room, "Bo");
    let me = room.seats[mac.seat].me;
    let frame = InputFrame { build_piece: Some(PieceKind::Wall), ..Default::default() };
    for _ in 0..30 { mac.tick(&mut room, &frame) }
    let full = room.host.sim.buffer(me).unwrap().1;
    assert_eq!(mac.sim.actors[0].buffer, full);
    assert!(room.host.sim.harm(me, None, 20.0, Vec3::ZERO, None, false));
    for _ in 0..6 { mac.tick(&mut room, &frame) }
    let there = &room.host.sim.actors[me as usize];
    assert!(there.buffer < full && there.health == 100.0, "{} {}", there.buffer, there.health);
    assert_eq!(mac.sim.actors[0].buffer, there.buffer);
    assert!(mac.sim.actors[0].build_piece.is_none() && there.build_piece.is_none());
}

/// Free fall and glider carry a state of their own from tick to tick: after the first correction both sides fly the same way, down to the ground.
#[test]
fn a_flight_is_the_same_on_both_sides() {
    let mut room = room(2);
    let mut mac = Mac::join(&mut room, "Bo");
    let me = room.seats[mac.seat].me as usize;
    for _ in 0..60 { mac.tick(&mut room, &InputFrame::default()) }
    let start = room.host.sim.actors[me].mv.pos + Vec3::Y * 260.0;
    let mut there = pal_move::MoveState::spawn(start, 0.0, MoveMode::Skydive);
    there.vel = vec3(12.0, -6.0, 0.0);
    room.host.sim.actors[me].mv = there;
    for _ in 0..30 { mac.tick(&mut room, &InputFrame::default()) }
    let before = mac.client.stats.replays.values().sum::<u32>();

    let (mut fell, mut glided) = (0, 0);
    for tick in 0..2400 {
        let t = tick as f32 * pal_sim::DT;
        let frame = InputFrame { mv: vec2((t * 0.7).sin(), 1.0), yaw: (t * 0.5).sin(), pitch: -0.7 + 0.6 * (t * 0.9).sin(), ..Default::default() };
        mac.tick(&mut room, &frame);
        match mac.sim.actors[0].mv.mode {
            MoveMode::Skydive => fell += 1,
            MoveMode::Glide => glided += 1,
            _ => break,
        }
    }
    assert!(fell > 60 && glided > 120, "fell {fell}, glided {glided}");
    assert_eq!(mac.client.stats.replays.values().sum::<u32>(), before, "{:?}", mac.client.stats.replays);
}

/// What is broken while everybody waits stands again at departure, in the player's game as on the server, and can be broken again.
#[test]
fn what_the_wait_has_broken_comes_back_at_departure() {
    let mut room = Room::new(Host::new(isl(), 5, 6, 0, 0.5, false), 77);
    let (seat, w) = room.join(&hello("Ada")).unwrap();
    let setup = pal_sim::SimConfig { seed: 0, bots: w.actors - 1, ground_start: false };
    let mut sim = pal_sim::Sim::with_mode(isl().world.clone(), &isl().reg, &setup, &w.plan(), w.mode);
    let mut living = pal_living::Living::new(&sim, &isl().reg);
    let mut cars = pal_vehicle::Vehicles::new(&mut sim, &[]);
    let mut sandbox = known(&mut sim, w.sites);
    let (mut client, mut wire) = (Client::new(&mut sim, w), Wire::default());
    let door = living.door_ids()[3];
    let solid = |s: &pal_sim::Sim, o: &u32| s.objects[*o as usize].alive && !s.objects[*o as usize].colliders.is_empty();
    // a door and two hundred things from all over the island: trees, walls, furniture
    let all: Vec<u32> = (0..sim.objects.len() as u32).filter(|o| *o != door && solid(&sim, o)).collect();
    let things: Vec<u32> = std::iter::once(door).chain(all.iter().copied().step_by(all.len() / 200)).collect();
    let state = |s: &pal_sim::Sim| -> Vec<(bool, usize)> { things.iter().map(|o| &s.objects[*o as usize]).map(|o| (o.alive, o.colliders.len())).collect() };
    let before = state(&sim);
    // (object, its mesh, does it stand here, does it stand on the server)
    let other = |a: &pal_sim::Sim, b: &pal_sim::Sim| -> Vec<(usize, &str, bool, bool)> {
        let both = a.objects.iter().zip(&b.objects).enumerate().filter(|(_, (a, b))| a.alive != b.alive);
        both.map(|(i, (a, b))| (i, isl().reg.asset(isl().world.objects[i].mesh).name.as_str(), a.alive, b.alive)).collect()
    };
    let smash = |room: &mut Room| for &o in &things {
        assert!(room.host.sim.take_down(o));
        let at = isl().world.objects[o as usize].pos;
        room.host.sim.events.push(GameEvent::ObjectDestroyed { object: o, pos: at, half: Vec3::ONE, surface: Surface::Wood });
        room.ledger.object_gone(o, room.host.sim.tick as u32);
    };
    let mut shown = vec![];
    let mut run = |room: &mut Room, ticks: u32| {
        for _ in 0..ticks {
            let mut copy = client::Copy { sim: &mut sim, living: &mut living, cars: &mut cars, sandbox: &mut sandbox };
            client.tick(&mut copy, &InputFrame::default(), None, &mut wire);
            for packet in wire.out.drain(..) { room.packet(seat, &packet) }
            room.tick();
            room.host.sim.events.clear();
            sim.events.clear();
            wire.inn.extend(room.out.drain(..).filter(|p| p.0 == seat).map(|p| p.1));
            living.drain_visible(|o, v| shown.push((o, v)));
        }
        assert_eq!(other(&sim, &room.host.sim), [], "stands differently here and on the server, {:?}", sim.phase);
        (sim.phase, state(&sim), std::mem::take(&mut shown))
    };
    room.host.sim.lobby_t = 60.0;
    run(&mut room, 240);
    smash(&mut room);
    let (phase, now, _) = run(&mut room, 240);
    assert_eq!(phase, pal_sim::Phase::Lobby);
    assert!(now.iter().all(|t| *t == (false, 0)), "gone while waiting");
    room.host.sim.lobby_t = 0.2;
    let (phase, now, shown) = run(&mut room, 240);
    assert_eq!(phase, pal_sim::Phase::Transport);
    assert!(things.iter().all(|o| room.host.sim.objects[*o as usize].alive), "the server's own");
    assert_eq!(now, before, "stand again");
    assert!(things.iter().all(|o| shown.contains(&(*o, true))), "and are shown: {shown:?}");
    smash(&mut room);
    assert!(run(&mut room, 240).1.iter().all(|t| *t == (false, 0)), "broken for good");
    assert!(room.host.sim.build.keep_walls && sim.build.keep_walls, "walls keep their height after departure too");
}

/// A gesture starts on the press, the server agrees with every tick of it, a walking one too, and others see the same second of it.
#[test]
fn a_gesture_is_the_same_on_both_sides() {
    let mut room = room(2);
    let mut mac = Mac::join(&mut room, "Bo");
    let me = room.seats[mac.seat].me as usize;
    for _ in 0..60 { mac.tick(&mut room, &InputFrame::default()) }
    // all of them at this place: after so many steps the island may have a slope or water where he comes to
    let place = room.host.sim.actors[me].mv.clone();
    for emote in Emote::ALL.into_iter().filter(|e| e.ready()) {
        mac.tick(&mut room, &InputFrame { emote: Some(emote), ..Default::default() });
        assert_eq!(mac.sim.actors[0].gesture.now.map(|p| p.pose.emote), Some(emote), "shown at the press");
        let mut both = 0;
        for tick in 0..90u32 {
            mac.tick(&mut room, &InputFrame { yaw: tick as f32 * 0.01, ..Default::default() });
            let there = &room.host.sim.actors[me];
            let Some(now) = there.gesture.now else { continue };
            both += u32::from(mac.sim.actors[0].gesture.now.is_some());
            let mut seen = room.host.sim.actors[me].clone();
            state::Body::unpack_for(&state::Body::of(there, 70_000).pack(), 9).apply(&mut seen, 70_000.0);
            let seen = seen.gesture.now.expect("others see it");
            assert_eq!(seen.pose.emote, emote);
            assert!((seen.pose.t - now.pose.t).abs() < 0.02, "{emote:?}: {} and {}", seen.pose.t, now.pose.t);
        }
        assert!(both > 60, "{emote:?} ran {both} ticks");
        // a step ends it on both sides
        for _ in 0..40 { mac.tick(&mut room, &InputFrame { mv: Vec2::Y, ..Default::default() }) }
        assert!(mac.sim.actors[0].gesture.now.is_none() && room.host.sim.actors[me].gesture.now.is_none());
        room.host.sim.actors[me].mv = place.clone();
        for _ in 0..20 { mac.tick(&mut room, &InputFrame::default()) }
    }
    assert_eq!(mac.client.stats.replays.get("gesture"), None, "{:?}", mac.client.stats.replays);
}

/// Two mates and a gesture for two: whoever joins is the second half on both screens, and when one walks off the other stops too.
#[test]
fn two_do_a_gesture_together() {
    let plan = TeamPlan::new(TeamSize::Duo, 2, 4);
    let mode = MatchMode { team: TeamSize::Duo, build: true };
    let mut room = Room::new(Host::with_teams(isl(), 5, 0, &plan, mode, 0.5, true), 77);
    let (mut ada, mut bo) = (Mac::join(&mut room, "Ada"), Mac::join(&mut room, "Bo"));
    let (a, b) = (room.seats[ada.seat].me, room.seats[bo.seat].me);
    assert!(room.host.sim.mates(a, b));
    let at = room.host.sim.actors[a as usize].mv.pos;
    room.host.sim.actors[b as usize].mv.pos = at + vec3(1.4, 0.0, 0.0);
    let emote = Emote::ALL.into_iter().find(|e| e.ready() && e.def().pair).expect("there is one for two");
    let (idle, asks) = (InputFrame::default(), InputFrame { emote: Some(emote), ..Default::default() });
    let steps = [(&idle, &idle, 60), (&asks, &idle, 1), (&idle, &idle, 60), (&idle, &asks, 1), (&idle, &idle, 40)];
    for (x, y, ticks) in steps {
        for _ in 0..ticks { Mac::together(&mut room, &mut [(&mut ada, x), (&mut bo, y)]) }
    }
    let half = |mac: &Mac, who: u32| {
        let seen = mac.sim.actors[fields::swap(who, room.seats[mac.seat].me) as usize].gesture.now;
        seen.map(|p| (p.pose.emote, p.pose.second, p.mate.is_some()))
    };
    for mac in [&ada, &bo] {
        assert_eq!((half(mac, a), half(mac, b)), (Some((emote, false, true)), Some((emote, true, true))));
    }
    let walks = InputFrame { mv: Vec2::Y, ..Default::default() };
    for _ in 0..40 { Mac::together(&mut room, &mut [(&mut ada, &walks), (&mut bo, &idle)]) }
    for mac in [&ada, &bo] {
        assert!(mac.sim.actors.iter().take(4).all(|a| a.gesture.now.is_none()));
    }
}

/// Down, crawling and helped up in a match on a server: both players see it, the keys do what they do offline, and nothing is corrected once it is known.
#[test]
fn down_and_up_again_over_the_line() {
    let plan = TeamPlan::new(TeamSize::Duo, 2, 4);
    let mode = MatchMode { team: TeamSize::Duo, build: true };
    let mut room = Room::new(Host::with_teams(isl(), 5, 0, &plan, mode, 0.5, true), 77);
    room.host.sim.downs = true;
    let (mut ada, mut bo) = (Mac::join(&mut room, "Ada"), Mac::join(&mut room, "Bo"));
    ada.sim.downs = true;
    bo.sim.downs = true;
    let (a, b) = (room.seats[ada.seat].me as usize, room.seats[bo.seat].me as usize);
    assert!(room.host.sim.mates(a as u32, b as u32));
    let at = room.host.sim.actors[a].mv.pos;
    room.host.sim.actors[b].mv.pos = at + vec3(0.9, 0.0, 0.0);
    let idle = InputFrame::default();
    let mut both = |room: &mut Room, x: &InputFrame, y: &InputFrame, ticks: u32| {
        for _ in 0..ticks { Mac::together(room, &mut [(&mut ada, x), (&mut bo, y)]) }
        let view = |m: &Mac, who: usize| m.sim.down_view(fields::swap(who as u32, room.seats[m.seat].me));
        (view(&ada, b), view(&bo, b), bo.client.stats.jumps)
    };
    both(&mut room, &idle, &idle, 60);
    room.host.sim.harm(b as u32, None, 1000.0, Vec3::ZERO, None, true);
    let (mate, own, _) = both(&mut room, &idle, &idle, 40);
    let (mate, own) = (mate.expect("Ada sees that he is down"), own.expect("Bo knows it"));
    assert!((mate.left - own.left).abs() < 0.02 && own.left > 0.9 && own.times == 1);

    // somewhere with room to crawl to
    let from = room.host.sim.actors[b].mv.pos;
    let free = |yaw: &f32| room.host.sim.phys.raycast(from + Vec3::Y * 0.5, glam::Quat::from_rotation_y(*yaw) * Vec3::NEG_Z, 3.0, |_| false).is_none();
    let yaw = (0..16).map(|k| k as f32 * std::f32::consts::TAU / 16.0).find(free).expect("not walled in");
    let crawls = InputFrame { yaw, mv: glam::vec2(0.0, 1.0), sprint: true, fire: true, ..Default::default() };
    let (.., before) = both(&mut room, &idle, &InputFrame { yaw, ..idle }, 10);
    let (.., after) = both(&mut room, &idle, &crawls, 40);
    let far = room.host.sim.actors[b].mv.pos.distance(from);
    assert!(far > 0.3 && far < 1.0, "crawled {far} m");
    assert_eq!(after, before, "crawling is foretold exactly");
    // Ada has gone after him
    room.host.sim.actors[a].mv.pos = room.host.sim.actors[b].mv.pos - vec3(0.9, 0.0, 0.0);
    both(&mut room, &idle, &idle, 30);

    // Ada looks at him
    let way = room.host.sim.actors[b].mv.pos - room.host.sim.actors[a].mv.pos;
    let looks = InputFrame { yaw: (-way.x).atan2(-way.z), ..idle };
    both(&mut room, &looks, &idle, 20);
    let holds = InputFrame { use_held: true, use_pressed: true, ..looks };
    both(&mut room, &holds, &idle, 1);
    let holds = InputFrame { use_pressed: false, ..holds };
    let (mate, own, _) = both(&mut room, &holds, &idle, 180);
    assert!(mate.is_some_and(|d| d.done > 0.4) && own.is_some_and(|d| d.reviver.is_some()), "{mate:?} {own:?}");
    let (mate, own, _) = both(&mut room, &holds, &idle, 240);
    assert!(mate.is_none() && own.is_none(), "up again: {mate:?} {own:?}");
    assert_eq!(room.host.sim.actors[b].health, pal_sim::REVIVE_HEALTH);
}

/// What a bot left behind goes on the server when nobody is near for a while; the player's copy loses it too. (That no event tells of it: pal_sim tests/building.rs.)
#[test]
fn what_a_bot_left_behind_goes_on_both_sides() {
    use pal_build::{BuildWorld, Placement, SlotKey, cell_of};
    let mut room = room(1);
    let mut mac = Mac::join(&mut room, "Bo");
    let me = room.seats[mac.seat].me as usize;
    for _ in 0..60 { mac.tick(&mut room, &InputFrame::default()) }
    let feet = room.host.sim.actors[me].mv.pos;
    let sim = &mut room.host.sim;
    let key = (0..64).map(|k| feet + math::yaw_dir(k as f32 * 0.1) * 85.0)
        .find_map(|p| {
            let at = p.with_y(sim.phys.ground(p.x, p.z));
            if at.y < 1.0 { return None }
            let t = sim.build.target(at + Vec3::Y * 1.62, 0.0, 0.0, at, PieceKind::Wall, 0, &sim.phys);
            sim.build.place_as(&t, Resource::Wood, 0, true, &mut sim.phys).map(|_| t.key)
        }).expect("a place for a wall 85 m away");
    assert!(cell_of(feet) != key.cell);
    let here = |s: &pal_sim::Sim, k: &SlotKey| s.build.slots.contains_key(k);
    // Where the bots walk is not part of this test: for 70 s one of them stands by the wall, after that whoever comes within 90 m of it is put back there.
    let wall = BuildWorld::placement_xform(&Placement { key, rot: 0, valid: true }).w_axis.truncate();
    let bot = (0..room.host.sim.actors.len()).find(|i| *i != me).expect("a bot");
    let mut seen = false;
    for t in 0..60 * (70 + 64) {
        let sim = &mut room.host.sim;
        for i in (0..sim.actors.len()).filter(|i| *i != me) {
            let out = (sim.actors[i].mv.pos - wall).with_y(0.0);
            let far = if t < 60 * 70 && i == bot { 10.0 } else if out.length() < 90.0 { 90.0 } else { continue };
            let to = wall + out.normalize_or(Vec3::X) * far;
            sim.actors[i].mv.pos = to.with_y(sim.phys.ground(to.x, to.z));
        }
        mac.tick(&mut room, &InputFrame::default());
        seen |= here(&mac.sim, &key);
        if t == 60 * 70 { assert!(here(&room.host.sim, &key), "it went although somebody stood by it") }
    }
    assert!(seen, "the wall never reached the player's copy");
    assert!(!here(&room.host.sim, &key), "it still stands on the server");
    assert!(!here(&mac.sim, &key), "it still stands in the player's copy");
}

/// The same for two players in one match: Ada sees it break, Bo comes when it is broken already. At departure all three have the whole island again.
#[test]
fn both_players_have_the_whole_island_again_at_departure() {
    let mut room = Room::new(Host::new(isl(), 5, 6, 0, 0.5, false), 77);
    let mut ada = Mac::enter(&mut room, "Ada", false);
    room.host.sim.lobby_t = 60.0;
    let still = InputFrame::default();
    let state = |s: &pal_sim::Sim| s.objects.iter().map(|o| (o.alive, o.colliders.len())).collect::<Vec<_>>();
    let whole = state(&room.host.sim);
    assert_eq!(state(&ada.sim), whole);
    let standing: Vec<u32> = (0..whole.len() as u32).filter(|o| whole[*o as usize].0 && whole[*o as usize].1 > 0).collect();
    let broken: Vec<u32> = standing.iter().copied().step_by(standing.len() / 100).collect();
    for _ in 0..120 { ada.tick(&mut room, &still) }
    for &o in &broken {
        assert!(room.host.sim.take_down(o));
        room.ledger.object_gone(o, room.host.sim.tick as u32);
    }
    let mut bo = Mac::enter(&mut room, "Bo", false);
    for _ in 0..240 { Mac::together(&mut room, &mut [(&mut ada, &still), (&mut bo, &still)]) }
    assert_eq!(room.host.sim.phase, pal_sim::Phase::Lobby);
    for (name, s) in [("server", &room.host.sim), ("Ada", &ada.sim), ("Bo", &bo.sim)] {
        assert!(broken.iter().all(|o| !s.objects[*o as usize].alive), "{name}: broken while waiting");
    }
    room.host.sim.lobby_t = 0.2;
    for _ in 0..240 { Mac::together(&mut room, &mut [(&mut ada, &still), (&mut bo, &still)]) }
    for (name, s) in [("server", &room.host.sim), ("Ada", &ada.sim), ("Bo", &bo.sim)] {
        assert_eq!(s.phase, pal_sim::Phase::Transport, "{name}");
        let wrong = state(s).iter().zip(&whole).filter(|(a, b)| a != b).count();
        println!("{name}: {} things broken while waiting, {wrong} of {} differ at departure", broken.len(), whole.len());
        assert_eq!(wrong, 0, "{name}");
    }
}
