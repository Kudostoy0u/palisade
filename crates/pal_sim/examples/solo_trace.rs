//! Fingerprints of whole solo matches, to prove that a change leaves solo alone:
//! run it in two trees and compare the files, `cargo run --release -p pal_sim --example solo_trace -- OUT.txt [SEEDS]`.
//!
//! Every tick is folded into one running hash per match, with everything that happened in it (events), so equal
//! lines mean equal matches up to that tick. A line is written every 10 s of a match and at its end.
#[path = "../tests/common/mod.rs"]
mod common;
#[path = "../tests/script/mod.rs"]
mod script;
use common::{reg, world};
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use script::Script;
use std::{fmt::Write, sync::Arc};

const MOST_TICKS: usize = 60 * 60 * 20;

struct Fold(u64);

impl Fold {
    fn add(&mut self, x: u64) {
        self.0 = (self.0 ^ x).wrapping_mul(0x0000_0100_0000_01B3).rotate_left(23);
    }
    fn vec(&mut self, v: Vec3) {
        for x in [v.x, v.y, v.z] {
            self.add(x.to_bits() as u64);
        }
    }
}

impl std::fmt::Write for Fold {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        s.bytes().for_each(|b| self.add(b as u64));
        Ok(())
    }
}

fn fold_actor(f: &mut Fold, a: &Actor) {
    f.vec(a.mv.pos);
    f.vec(a.mv.vel);
    for x in [a.mv.yaw, a.mv.pitch, a.health, a.shield, a.bloom, a.ads, a.recoil.x, a.recoil.y, a.fire_cd, a.damage_dealt, a.action.t, a.crouch_t] {
        f.add(x.to_bits() as u64);
    }
    for x in [a.alive as u32, a.place, a.kills, a.shots, a.hits, a.selected as u32, a.action.kind as u32, a.action.seq as u32, a.mv.mode as u32] {
        f.add(x as u64);
    }
    a.ammo.iter().chain(&a.res).for_each(|x| f.add(*x as u64));
    for s in a.slots.iter().flatten() {
        f.add(s.item as u64 | (s.rarity as u64) << 8 | (s.count as u64) << 16 | (s.mag as u64) << 40);
    }
    let shapes = hit_shapes(a);
    f.vec(shapes.head);
    f.vec(shapes.body[0].1);
}

fn fold_state(f: &mut Fold, s: &Sim) {
    s.actors.iter().for_each(|a| fold_actor(f, a));
    for p in &s.pickups {
        f.add(p.id as u64 | (p.stack.item as u64) << 32 | (p.stack.count as u64) << 40);
        f.vec(p.pos);
    }
    for p in &s.projectiles {
        f.add(p.id as u64);
        f.vec(p.pos);
    }
    let mut pieces: Vec<_> = s.build.pieces.values().collect();
    pieces.sort_unstable_by_key(|p| p.id);
    for p in pieces {
        f.add(p.id as u64 | (p.owner as u64) << 32 | (p.mask as u64) << 48);
        f.add(p.hp.to_bits() as u64);
    }
    s.objects.iter().for_each(|o| f.add(o.hp.to_bits() as u64));
    f.add(s.storm.radius.to_bits() as u64 | (s.storm.phase as u64) << 32);
    f.add(s.phase as u64 | s.winner.map_or(0, |w| w as u64 + 1) << 8);
    f.add(s.rng.clone().f().to_bits() as u64);
    let _ = write!(f, "{:?}", s.events);
}

fn trace(seed: u64) -> String {
    let r = reg();
    let cfg = SimConfig { seed, bots: 49, ground_start: seed % 4 == 0 };
    let mut s = Sim::new(Arc::new(world(&r, true)), &r, &cfg);
    let mut players = Script::new(s.actors.len(), seed);
    let mut inputs = vec![InputFrame::default(); s.actors.len()];
    let (mut fold, mut out) = (Fold(seed), String::new());
    let (mut built, mut hits, mut ticks) = (0, 0, 0);
    while s.phase != Phase::Over && ticks < MOST_TICKS {
        players.think(&s, &mut inputs);
        s.step(&inputs);
        ticks += 1;
        fold_state(&mut fold, &s);
        for e in s.events.drain(..) {
            built += matches!(e, GameEvent::PiecePlaced { .. }) as u32;
            hits += matches!(e, GameEvent::Damage { by: Some(_), .. }) as u32;
        }
        if ticks % 600 == 0 {
            let _ = writeln!(out, "{seed} {ticks} {:016x}", fold.0);
        }
    }
    let _ = writeln!(out, "{seed} end {ticks} {:016x} winner {:?} alive {} pieces built {built} hits {hits}", fold.0, s.winner, s.alive());
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let file = args.next().unwrap_or_else(|| "shots/pal_sim/solo_trace.txt".into());
    let seeds: u64 = args.next().and_then(|n| n.parse().ok()).unwrap_or(20);
    let matches: Vec<String> = (1..=seeds).into_par_iter().map(trace).collect();
    let text = matches.concat();
    text.lines().filter(|l| l.contains("end")).for_each(|l| println!("TRACE {l}"));
    if let Some(folder) = std::path::Path::new(&file).parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    if let Err(e) = std::fs::write(&file, text) {
        eprintln!("{file}: {e}");
        std::process::exit(1);
    }
}
