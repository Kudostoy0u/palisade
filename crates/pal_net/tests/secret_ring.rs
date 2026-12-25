//! What only the reader of the Squall Table may know never leaves the server in the part of a snapshot that everybody gets.
use glam::*;
use pal_net::{fields::*, state::*};
/// Middle of the circle after the next one: the same bits go out whether the server knows it or not, and nothing of it arrives.
#[test]
fn the_coming_circle_is_not_sent_to_everybody() {
    let mut open = Global::default(); open.storm.phase = 2; open.storm.active = true; open.storm.shrinking = true; open.storm.next_center = vec2(120.0, -40.0); open.storm.next_radius = 370.0; let mut secret = open.clone(); secret.storm.coming = Some(vec2(-333.0, 77.0));
    assert_eq!(open.pack(), secret.pack()); let heard = Global::unpack(&secret.pack()); assert!(heard.storm.coming.is_none()); assert_eq!(heard.storm.next_center, vec2(120.0, -40.0));
}
