use pal_audio::{bank::Bank, sfx::Sfx};
use std::sync::atomic::Ordering::Relaxed;

#[test]
fn full_bank_and_new_recordings() {
    let bank = Bank::new();
    bank.render_sfx();
    bank.render_music();
    bank.lobby_choice.store(3, Relaxed);
    let lobby = bank.stem(0).unwrap();
    assert!(lobby.looped && lobby.frames() == 64 * 48000);
    for &id in Sfx::ALL.iter() {
        for var in 0..id.def().vars {
            let clip = bank.clip(id as u16, var).unwrap();
            assert!(!clip.data.is_empty() && clip.scale.is_finite(), "{id:?}");
            if id.radio() {
                assert!(clip.looped && clip.data.len() == 48 * 48000);
            }
        }
    }
    let cue = |id: Sfx| bank.clip(id as u16, 0).unwrap();
    assert!(cue(Sfx::LoopLocker).looped && cue(Sfx::LoopDrumFire).looped);
    assert!(cue(Sfx::LockerOpen).data.len() > 3 * 48000);
    assert!(cue(Sfx::Latch15).data.len() < 48000);
}
