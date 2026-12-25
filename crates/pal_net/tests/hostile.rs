//! Every decoder against ten million broken packets: pure noise, cut-off packets, and good packets with bits turned over.
use glam::*;
use pal_core::*;
use pal_net::{bits::*, ent::*, event, fields::*, input::*, snap::*, state::*, *};
struct Old;
impl Bases for Old { fn base(&self, what: u32, tick: u32) -> Option<Vec<u32>> { let mut r = math::Rng::new((what as u64) << 32 | tick as u64); if r.chance(0.2) { return None } Some((0..200).map(|_| r.u32()).collect()) } }
/// Work a program can do on one packet: nothing may panic, and what comes out must be usable numbers.
fn decode(p: &[u8]) -> usize {
    let mut n = 0; let _ = Tag::of(p); if let Some(h) = Hello::read(p) { n += 1; let _ = clean_name(&h.name); } if let Some(w) = Welcome::read(p) { n += 1; assert!(w.me < w.actors) }
    if p.len() > 1 { if let Some(m) = InputPacket::read(&mut Reader::new(&p[1..])) { n += 1; assert!(m.inputs.len() <= MAX_INPUTS); for i in &m.inputs { let f = &i.frame; assert!(f.mv.is_finite() && f.mv.abs().max_element() <= 1.0 && f.yaw.is_finite() && f.pitch.abs() < 1.6 && f.select_slot.is_none_or(|s| s <= 5)) } } }
    if let Some(s) = Snapshot::read(p, &Old, 7) { n += 1; let g = Global::unpack(&s.global.1); assert!(g.storm.next_radius.is_finite()); let o = Own::unpack(&s.own.1); assert!(o.pos.is_finite() && o.vel.is_finite() && o.health.is_finite()); for b in &s.bodies { assert!(Body::unpack(&b.2).pos.is_finite()) } }
    if let Some(e) = event::read(&mut Reader::new(p), 7) { n += 1; let _ = event::reach(&e); } for c in CLASSES { n += Thing::read(&mut Reader::new(p), c, 7).is_some() as usize } n
}
fn good(r: &mut math::Rng) -> Vec<Vec<u8>> {
    let mut v = vec![Hello { protocol: 1, build: 5, island: 6, key: 7, name: "Tester".into(), outfit: 3 }.write(), Welcome { me: 3, actors: 50, key: 9, tick: 100, sites: 5, mode: pal_core::MatchMode { team: pal_core::TeamSize::Trio, build: false }, own: 2 }.write()];
    let inputs = (0..12).map(|_| NetInput { frame: InputFrame { mv: vec2(r.range(-1.0, 1.0), 1.0), yaw: r.range(-3.0, 3.0), pitch: r.range(-1.0, 1.0), fire: r.chance(0.5), select_slot: Some(r.below(6) as u8), ..Default::default() }, cmd: None, behind: r.below(1024) as u16 }).collect();
    let mut w = Writer::new(); w.bits(Tag::Input as u32, 8); InputPacket { ack: 100, mask: !0, first: 101, inputs }.write(&mut w); v.push(w.finish());
    let mut w = Writer::new(); head(&mut w, 200, 210, 2, 200); delta(&mut w, &Global::widths(), 0, &[], &Global::default().pack()); delta(&mut w, &Own::widths(), 0, &[], &Own { pos: vec3(1.0, 2.0, 3.0), health: 100.0, ..Default::default() }.pack());
    for id in 0..6 { w.bit(true); w.bits(id, 8); delta(&mut w, &Body::widths(), 0, &[], &Body { pos: vec3(r.range(-900.0, 900.0), 20.0, 5.0), ..Default::default() }.pack()) } w.bit(false); w.bit(false); // people, then no vehicles
    for id in 0..5 { w.bit(true); w.bits(Class::Piece as u32, 4); w.var(id * 77); Thing::Piece(PieceState { hp: 90.0, ..Default::default() }).write(&mut w) } w.bit(false);
    w.bit(true); w.bits(900, 32); for k in 0..4 { w.bit(true); w.var(k); w.var(1); w.append(&event::write(&GameEvent::Jump { actor: k, pos: Vec3::ONE }).unwrap()) } w.bit(false); v.push(w.finish()); v
}
#[test]
fn ten_million_broken_packets() {
    let each = 10_000_000 / 16; let t: Vec<_> = (0..16u64).map(|k| std::thread::spawn(move || { let mut r = math::Rng::new(900 + k); let g = good(&mut r); let mut understood = 0usize;
        for i in 0..each { let p: Vec<u8> = if i % 2 == 0 { let n = r.below(if i % 64 == 0 { 1500 } else { 260 }); let mut p: Vec<u8> = (0..n).map(|_| r.u32() as u8).collect(); if let Some(b) = p.first_mut() { *b = 1 + (i / 2 % 6) as u8 } p } else { let mut p = g[r.below(g.len())].clone(); for _ in 0..r.below(6) { let k = r.below(p.len()); p[k] ^= 1 << r.below(8) } if r.chance(0.3) { p.truncate(r.below(p.len() + 1)) } p }; understood += (decode(&p) > 0) as usize } understood })).collect();
    let n: usize = t.into_iter().map(|t| t.join().expect("a decoder panicked")).sum(); println!("{n} of {} packets still made some sense", each * 16); assert!(n > 100_000);
}
#[test]
fn good_packets_survive() {
    let mut r = math::Rng::new(5); let g = good(&mut r); assert_eq!(Hello::read(&g[0]).unwrap().name, "Tester"); assert_eq!(Welcome::read(&g[1]).unwrap().tick, 100); assert_eq!(InputPacket::read(&mut Reader::new(&g[2][1..])).unwrap().inputs.len(), 12);
    let s = Snapshot::read(&g[3], &Old, 0).unwrap(); assert_eq!((s.tick, s.got, s.early, s.whole, s.bodies.len(), s.ents.len(), s.events.len()), (200, 210, 2, 200, 6, 5, 4)); assert_eq!(Own::unpack(&s.own.1).pos, vec3(1.0, 2.0, 3.0));
}
#[test]
fn rounding_an_input_twice_changes_nothing() { let mut r = math::Rng::new(6); for _ in 0..20_000 { let i = NetInput { frame: InputFrame { mv: vec2(r.range(-1.0, 1.0), r.range(-1.0, 1.0)), yaw: r.range(-9.0, 9.0), pitch: r.range(-1.6, 1.6), slot_delta: r.below(9) as i8 - 4, ..Default::default() }, cmd: None, behind: 77 }.rounded(); assert_eq!(i.pack(), i.rounded().pack()); assert_eq!(i.frame.yaw.to_bits(), i.rounded().frame.yaw.to_bits()) } }
#[test]
fn names() { assert_eq!(clean_name("  Ada \n\t Lee "), Some("Ada Lee".into())); assert_eq!(clean_name("\u{202e}\u{7}"), None); assert_eq!(clean_name("a"), None); assert_eq!(clean_name(&"x".repeat(900)).unwrap().len(), 16) }

/// Whatever a player can carry comes over the line as it is: the fields are as wide as the largest magazine, pile and pocket.
#[test]
fn everything_that_can_be_carried_fits() {
    let mut own = state::Own { build_mat: Some(Resource::Wood), ammo: pal_sim::AMMO_CAP, res: [pal_sim::BULK_CAP; 3], ..Default::default() };
    for kind in ItemKind::ALL {
        for rarity in Rarity::ALL {
            let full = pal_sim::Stack::new(kind, rarity, kind.def().stack);
            own.slots = [Some(full); 5];
            let there = state::Own::unpack(&own.pack());
            assert_eq!(there.differs(&own), None, "{kind:?} {rarity:?}: {full:?}");
        }
    }
}

#[test]
fn keys_at_rest_arrive_as_nothing() {
    let sent = |x: f32| NetInput { frame: InputFrame { mv: vec2(x, x), ..Default::default() }, ..Default::default() }.rounded().frame.mv;
    assert_eq!([sent(0.0), sent(1.0), sent(-1.0)], [Vec2::ZERO, Vec2::ONE, Vec2::NEG_ONE]);
}
