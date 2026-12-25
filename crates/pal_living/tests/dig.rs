//! Three blows beside a spade in the sand bring up what was buried there.
mod common;
use common::*;
use LivingEvent as L;

/// A spade, and somebody who stands `x` metres beside it and strikes at the ground there for so many ticks.
fn dig(x: f32, ticks: usize) -> Set {
    let mut t = set(world(vec![obj("clutter/spade", Vec3::ZERO, 0.0)]), &[vec3(x, 0.0, 1.3), vec3(30.0, 0.0, 30.0)]); assert_eq!(t.l.digs.all.len(), 1); t.run(ticks, |_, _, i| { i[0].yaw = 0.0; i[0].pitch = -0.75; i[0].fire = true }); t
}
fn finds(t: &Set) -> usize { t.s.pickups.len() }
#[test] fn three_blows_bring_up_one_find_and_no_more() {
    let mut t = dig(0.0, 0); let up = |t: &Set| t.count(|e| matches!(e, L::Crumbled { .. })); let mut first = 0;
    for k in 1..=600 {
        let n = finds(&t); let was = up(&t); t.run(1, |_, _, i| { i[0].yaw = 0.0; i[0].pitch = -0.75; i[0].fire = true });
        if up(&t) > was { first = k; assert_eq!(finds(&t), n + 1, "the find lies on the ground in the very tick of the third blow") } else { assert!(finds(&t) <= n, "a find without its third blow at tick {k}") }
    }
    println!("the find came up after {first} ticks: {:?}", t.s.pickups.last().map(|p| (p.stack.item, p.stack.count, p.pos))); assert!(first > 40, "one blow is not enough: {first}"); assert_eq!(up(&t), 1); assert_eq!(t.l.digs.all[0].1, 3);
    let p = t.s.pickups.last().expect("nobody can have picked it up: the digger looks at the ground and presses nothing"); assert!(p.pos.is_finite() && (p.pos.y - Y).abs() < 0.6, "it lies on the ground: {:?}", p.pos);
}
#[test] fn a_blow_elsewhere_and_a_bullet_bring_up_nothing() {
    let t = dig(4.0, 400); assert_eq!(t.l.digs.all[0].1, 0);
    let mut t = dig(0.0, 0); let p = t.s.world.objects[0].pos; for _ in 0..5 { let n = t.s.events.len(); t.s.events.push(GameEvent::Impact { pos: p, nrm: Vec3::Y, surface: Surface::Sand }); let mut h = vec![]; t.l.digs.step(&mut t.s, n, &mut h) } assert_eq!(t.l.digs.all[0].1, 0);
}
#[test] fn the_same_blows_give_the_same_find() { let (a, b) = (dig(0.0, 300), dig(0.0, 300)); assert_eq!(a.l.hash(), b.l.hash()); let f = |t: &Set| t.s.pickups.iter().map(|p| (p.stack.item, p.stack.count, p.pos.to_array().map(f32::to_bits))).collect::<Vec<_>>(); assert_eq!(f(&a), f(&b)) }
