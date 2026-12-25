use pal_audio::{bank::render_clip, music::{self,Track}, sfx::Sfx};

#[test]
fn recorded_layers_share_a_clock() {
    for t in Track::ALL {
        let m = music::mix(t);
        let n = m.l.len();
        assert_eq!(m.r.len(), n);
        assert!(m.l.iter().any(|x| x.abs() > 0.001), "{t:?}");
        if t.layered() { assert_eq!(n, 38400 * 48, "{t:?}"); }
        if t.lead() == Track::Menu { assert_eq!(n, 48000 * 48); }
        assert_eq!(m.looped, !matches!(t,Track::Victory|Track::Defeat|Track::Landing));
    }
}

#[test]
fn horn_plays_to_the_end_and_steps_vary() {
    let horn = render_clip(Sfx::TransportHorn,0);
    assert!(!horn.looped && horn.data.len() == 3 * 48000);
    let fire = render_clip(Sfx::LoopDrumFire,0);
    assert!(fire.looped && fire.data.len() > 8 * 48000);
    for id in [Sfx::StepGrass, Sfx::StepStone, Sfx::StepSnow, Sfx::StepWood, Sfx::StepMetal, Sfx::StepDirt] {
        let a = render_clip(id,0);
        let b = render_clip(id,1);
        assert!(!a.looped && a.data != b.data && a.data.iter().any(|x| *x != 0), "{id:?}");
    }
}
