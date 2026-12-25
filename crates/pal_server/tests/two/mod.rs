//! One match with two players in one process: Ada and Bo, each with a copy of the match as on his own machine, on a line without delay.
#![allow(dead_code)] // every test uses its own part of it
use glam::*;
use pal_core::*;
use pal_net::*;
use pal_sandbox::{Sandbox, Sites};
use pal_server::{host::Host, island::{self, Island}, room::Room};
use std::{collections::VecDeque, sync::OnceLock};

pub fn isl() -> &'static Island {
    static I: OnceLock<Island> = OnceLock::new();
    I.get_or_init(|| island::build(1))
}

#[derive(Default)]
pub struct Wire { out: Vec<Vec<u8>>, inn: VecDeque<Vec<u8>> }
impl Link for Wire {
    fn send(&mut self, p: &[u8]) { self.out.push(p.to_vec()) }
    fn recv(&mut self) -> Option<Vec<u8>> { self.inn.pop_front() }
}

/// One player's machine.
pub struct Mac { pub sim: pal_sim::Sim, pub living: pal_living::Living, pub cars: pal_vehicle::Vehicles, pub sandbox: Sandbox, pub client: Client, wire: Wire, pub seat: usize, /// everything that has happened there
    pub heard: Vec<GameEvent> }
impl Mac {
    fn join(room: &mut Room, name: &str) -> Mac {
        let hello = Hello { protocol: PROTOCOL, build: 1, island: 1, key: 0, name: name.into(), outfit: 2 };
        let (seat, w) = room.join(&hello).unwrap();
        let setup = pal_sim::SimConfig { seed: 0, bots: w.actors - 1, ground_start: true };
        let mut sim = pal_sim::Sim::with_mode(isl().world.clone(), &isl().reg, &setup, &w.plan(), w.mode);
        let sites = Sites::plan_for(&sim.world, &isl().reg, &sim.phys, w.sites, None);
        let sandbox = Sandbox::with_sites(&mut sim, sites, 0);
        let living = pal_living::Living::new(&sim, &isl().reg);
        let cars = pal_vehicle::Vehicles::new(&mut sim, &[]);
        let client = Client::new(&mut sim, w);
        Mac { sim, living, cars, sandbox, client, wire: Wire::default(), seat, heard: vec![] }
    }
}

pub struct Two { pub room: Room, pub ada: Mac, pub bo: Mac, /// their numbers on the server
    pub a: usize, pub b: usize }
impl Two {
    /// Both stand near `at`, Ada six metres aside. Everybody for himself.
    pub fn new(at: impl Fn(&Room) -> Vec3) -> Two { Two::on(Host::with_sites(isl(), 5, 9, 2, 0, 0.5, true), at) }
    /// The same, but Ada and Bo are mates; the two bots of the other team stay where they land and cannot be beaten, or the match would be over.
    pub fn mates(at: impl Fn(&Room) -> Vec3) -> Two {
        let mode = MatchMode { team: TeamSize::Duo, build: true };
        let mut host = Host::with_teams(isl(), 5, 9, &TeamPlan::new(TeamSize::Duo, 2, 4), mode, 0.5, true);
        for a in host.sim.actors.iter_mut().skip(2) { a.health = 1e6 }
        Two::on(host, at)
    }
    fn on(host: Host, at: impl Fn(&Room) -> Vec3) -> Two {
        let mut room = Room::new(host, 77);
        room.host.sim.storm.active = false;
        let (ada, bo) = (Mac::join(&mut room, "Ada"), Mac::join(&mut room, "Bo"));
        let (a, b) = (room.seats[ada.seat].me as usize, room.seats[bo.seat].me as usize);
        let p = at(&room);
        room.host.sim.actors[b].mv = pal_move::MoveState::spawn(p, 0.0, pal_core::MoveMode::Ground);
        room.host.sim.actors[a].mv = pal_move::MoveState::spawn(p + vec3(6.0, 0.5, 0.0), 0.0, pal_core::MoveMode::Ground);
        let mut two = Two { room, ada, bo, a, b };
        two.run(90, |_, _| InputFrame::default());
        two
    }
    /// Bo has these keys, Ada none.
    pub fn run(&mut self, ticks: u32, mut keys: impl FnMut(&Two, u32) -> InputFrame) { self.both(ticks, |two, t| [InputFrame::default(), keys(two, t)]) }
    /// The keys of both, Ada's first.
    pub fn both(&mut self, ticks: u32, mut keys: impl FnMut(&Two, u32) -> [InputFrame; 2]) {
        for t in 0..ticks {
            let [a, b] = keys(self, t);
            for (mac, frame) in [(&mut self.ada, &a), (&mut self.bo, &b)] {
                let mut copy = client::Copy { sim: &mut mac.sim, living: &mut mac.living, cars: &mut mac.cars, sandbox: &mut mac.sandbox };
                mac.client.tick(&mut copy, frame, None, &mut mac.wire);
                for packet in mac.wire.out.drain(..) { self.room.packet(mac.seat, &packet) }
            }
            self.room.tick();
            self.room.host.sim.events.clear();
            let packets = std::mem::take(&mut self.room.out);
            for mac in [&mut self.ada, &mut self.bo] {
                mac.heard.append(&mut mac.sim.events);
                mac.wire.inn.extend(packets.iter().filter(|p| p.0 == mac.seat).map(|p| p.1.clone()));
            }
        }
    }
    /// How often Ada and Bo have heard it.
    pub fn count(&self, what: impl Fn(&GameEvent) -> bool) -> [usize; 2] { [&self.ada, &self.bo].map(|m| m.heard.iter().filter(|e| what(e)).count()) }
    /// Bo's number on Ada's machine.
    pub fn bo_there(&self) -> u32 { fields::swap(self.b as u32, self.room.seats[self.ada.seat].me) }
    pub fn at(&self) -> Vec3 { self.room.host.sim.actors[self.b].mv.pos }
    /// Prints how often Bo's machine was put right since `before`, and gives the number.
    pub fn corrections(&self, before: u32) -> u32 {
        let s = &self.bo.client.stats;
        println!("corrections {}, largest {:.2} m: {:?}", s.jumps - before, s.jump_max, s.log);
        s.jumps - before
    }
    /// Everything near them is in the same state on all three machines.
    pub fn agree(&self) {
        let (sb, sim) = (&self.room.host.sandbox, &self.room.host.sim);
        for (name, mac) in [("Ada", &self.ada), ("Bo", &self.bo)] {
            assert_eq!(sb.told_len(), mac.sandbox.told_len());
            for k in (0..sb.told_len()).filter(|k| sb.told_person(*k).is_none()) {
                if sb.told_at(sim, k).is_some_and(|p| p.distance(self.at()) > 100.0) { continue }
                assert_eq!(sb.told(k).1.bits, mac.sandbox.told(k).1.bits, "{name}, record {k}");
            }
        }
    }
}
