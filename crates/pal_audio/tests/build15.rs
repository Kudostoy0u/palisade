use pal_audio::{bank::{Bank, render_clip},sfx::Sfx};
use std::sync::atomic::Ordering::Relaxed;

#[test]
fn media_choices_and_cues() {
    let bank = Bank::new();
    bank.render_music();
    let original = bank.stem(0).unwrap();
    bank.lobby_choice.store(1, Relaxed);
    let tide = bank.stem(0).unwrap();
    bank.lobby_choice.store(2, Relaxed);
    let polar = bank.stem(0).unwrap();
    assert_ne!(original.data.as_ptr(),tide.data.as_ptr());
    assert!(tide.data != polar.data && tide.looped && polar.looped);
    assert_eq!(tide.frames(),48*48000);
    for id in [Sfx::LoopCharge,Sfx::Latch15,Sfx::Jet15,Sfx::Rotor15,Sfx::LoopLocker] {
        let clip=render_clip(id,0);
        assert_eq!(clip.looped,matches!(id,Sfx::LoopLocker|Sfx::Rotor15));
        assert!(clip.data.iter().any(|&x| x != 0));
    }
}
