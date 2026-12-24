//! The Profile page between the saved Survey Log and the interface.
use pal_core::{ProfileAct, ProfileView};
use pal_profile::Profile;

/// `name`: what the player is called; empty while the build has no names.
pub fn view(profile: &Profile, name: &str) -> ProfileView {
    let mut view = ProfileView { name: name.into(), ..Default::default() };
    profile.fill_profile(&mut view);
    view
}

pub fn act(act: ProfileAct) {
    match act {}
}
