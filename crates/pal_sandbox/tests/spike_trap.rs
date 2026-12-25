mod common;
use common::*;
use pal_core::{phys::Owner, *};
use pal_sandbox::*;

#[test]
fn wall_and_floor_fire_once_only_at_enemies() {
    for wall in [false, true] {
        let mut sim = arena(&[Vec3::ZERO, Vec3::X * 10.0]);
        let mut sb = Sandbox::with_sites(&mut sim, Sites::default(), 1);
        if wall {
            sim.phys.add(&Shape::boxy(Vec3::ZERO, vec3(4.0, 4.0, 0.2)), vec3(0.0, Y + 2.0, -3.0), Quat::IDENTITY, 1.0, Owner::Object(17));
        }
        arm(&mut sim, 0, ItemKind::SpikeTrap);
        let pitch = if wall { -0.1 } else { -0.55 };
        play(&mut sb, &mut sim, 10, |_, _, t, inputs| {
            inputs[0].pitch = pitch;
            inputs[0].fire = t == 5;
        });
        assert_eq!(sim.actors[0].slots[0].unwrap().count, 2);
        let mut plate = None;
        sb.draw(Vec3::ZERO, 20.0, |k, p, q, _| if k == models::TRAP { plate = Some((p, q)) });
        let (pos, rot) = plate.unwrap();
        assert!((rot * Vec3::Y).dot(if wall { Vec3::Z } else { Vec3::Y }) > 0.99);
        // Mirror placement, activation and despawn on another client.
        let mut peer = arena(&[Vec3::ZERO, Vec3::X * 10.0]);
        let mut copy = Sandbox::with_sites(&mut peer, Sites::default(), 1);
        let mut mirror = |sb: &Sandbox, plates: usize, spikes: usize| {
            for i in 0..sb.told_len() {
                copy.set_told(&mut peer, i, &sb.told(i).1, 0.);
            }
            let mut counts = (0, 0);
            copy.draw(Vec3::ZERO, 20., |k, p, q, _| {
                if k == models::TRAP {
                    assert!(p.distance(pos) < 0.001 && q.dot(rot).abs() > 0.999);
                    counts.0 += 1;
                }
                if k == models::SPIKE { counts.1 += 1; }
            });
            assert_eq!(counts, (plates, spikes));
        };
        mirror(&sb, 1, 0);
        let foot = vec3(pos.x, Y, pos.z + if wall { 0.8 } else { 0.0 });
        sim.actors[0].mv.pos = foot;
        play(&mut sb, &mut sim, 60, |_, _, _, _| {});
        assert_eq!(sim.actors[0].health, 100.0);
        sim.actors[0].mv.pos = Vec3::Y * Y;
        sim.actors[1].mv.pos = foot;
        play(&mut sb, &mut sim, 3, |_, _, _, _| {});
        let mut spikes = 0;
        sb.draw(Vec3::ZERO, 20.0, |k, _, _, _| spikes += usize::from(k == models::SPIKE));
        assert_eq!(spikes, 9);
        mirror(&sb, 1, 9);
        play(&mut sb, &mut sim, 50, |_, _, _, _| {});
        assert_eq!(sim.actors[1].health, 10.0);
        mirror(&sb, 0, 0);
        sb.draw(Vec3::ZERO, 20.0, |k, _, _, _| assert_ne!(k, models::TRAP));
    }
}

#[test]
fn invalid_mount_keeps_stack_and_lost_support_disarms() {
    let mut sim = arena(&[Vec3::ZERO, Vec3::X * 10.0]);
    let mut sb = Sandbox::with_sites(&mut sim, Sites::default(), 1);
    arm(&mut sim, 0, ItemKind::SpikeTrap);
    let mut place = |width| {
        let wall = sim.phys.add(&Shape::boxy(Vec3::ZERO, vec3(width, 4.0, 0.2)), vec3(0.0, Y + 2.0, -3.0), Quat::IDENTITY, 1.0, Owner::Object(17));
        let mut preview = vec![];
        sb.draw_own(&sim, 0, 0.0, 0.0, |k, _, _, _| preview.push(k));
        assert_eq!(preview, [if width < 1.0 { models::RING_NO } else { models::RING }, models::TRAP]);
        play(&mut sb, &mut sim, 8, |_, _, t, inputs| inputs[0].fire = t == 4);
        sim.phys.remove(wall);
        play(&mut sb, &mut sim, 2, |_, _, _, _| {});
        sb.draw(Vec3::ZERO, 20.0, |k, _, _, _| assert_ne!(k, models::TRAP));
        sim.actors[0].slots[0].unwrap().count
    };
    assert_eq!(place(0.5), 3);
    assert_eq!(place(4.0), 2);
}
