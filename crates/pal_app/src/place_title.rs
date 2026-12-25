//! The big title that names a place when somebody comes into it.
//!
//! It appears inside the place only, once for each visit, and goes as soon as he has left the place again: by car or plane
//! that can happen while the title still stands, and it would then name a place that is not here.

use pal_core::{Poi, Vec2};

/// Seconds between two looks for the place he is in.
const LOOK_EVERY: f32 = 0.4;
/// Seconds a title is kept, and the age at which pal_ui begins to fade it (HOLD of `place_name` in its moments.rs).
const KEPT: f32 = 4.0;
const FADES_FROM: f32 = 2.1;

#[derive(Default)]
pub struct PlaceTitle {
    /// The place named last (index); it is not named again before another one was.
    last: Option<usize>,
    /// Age of its title in seconds; None once it has gone.
    age: Option<f32>,
    until_look: f32,
}

impl PlaceTitle {
    /// `at`: where he is (x, z). `arrives`: on foot or under the glider; a title never begins in a vehicle or in free fall.
    pub fn update(&mut self, dt: f32, at: Vec2, arrives: bool, places: &[Poi]) {
        let inside = |place: &Poi| place.named && place.pos.distance(at) < place.radius;
        self.age = self.age.map(|age| age + dt).filter(|age| *age <= KEPT);
        if !self.last.and_then(|index| places.get(index)).is_some_and(inside) {
            self.age = self.age.map(|age| age.max(FADES_FROM));
        }
        self.until_look -= dt;
        if self.until_look > 0.0 {
            return;
        }
        self.until_look = LOOK_EVERY;
        let here = if arrives { places.iter().position(inside) } else { None };
        if here.is_some() && here != self.last {
            self.last = here;
            self.age = Some(0.0);
        }
    }

    /// Name and age of the title, for `HudState::location`.
    pub fn shown(&self, places: &[Poi]) -> Option<(String, f32)> {
        Some((places.get(self.last?)?.name.clone(), self.age?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::vec2;

    const DT: f32 = 1.0 / 60.0;

    fn places() -> Vec<Poi> {
        let place = |name: &str, x: f32, named| Poi { name: name.into(), pos: vec2(x, 0.0), radius: 95.0, named };
        vec![place("Dam", 0.0, true), place("Fuel station", 300.0, false), place("Town", 600.0, true)]
    }

    fn stay(title: &mut PlaceTitle, x: f32, secs: f32, arrives: bool) -> Option<(String, f32)> {
        for _ in 0..(secs / DT).round() as u32 {
            title.update(DT, vec2(x, 0.0), arrives, &places());
        }
        title.shown(&places())
    }

    #[test]
    fn the_title_goes_when_he_has_left_the_place() {
        let mut title = PlaceTitle::default();
        let (name, age) = stay(&mut title, 90.0, 1.0, true).expect("named inside the place");
        assert!(name == "Dam" && age < FADES_FROM);
        // the jump of the picture script: a second at the dam, then far away beside a place without a name of its own
        let (_, age) = stay(&mut title, 300.0, DT, true).expect("fades, does not blink away");
        assert!(age >= FADES_FROM);
        assert!(stay(&mut title, 300.0, 0.4, true).is_none_or(|shown| shown.1 > FADES_FROM + 0.3));
        assert!(stay(&mut title, 300.0, 2.0, true).is_none());
    }

    #[test]
    fn between_places_and_in_vehicles_no_title_begins() {
        let mut title = PlaceTitle::default();
        assert!(stay(&mut title, 96.0, 1.0, true).is_none());
        assert!(stay(&mut title, 0.0, 1.0, false).is_none());
        assert_eq!(stay(&mut title, 600.0, 1.0, true).map(|shown| shown.0), Some("Town".into()));
    }

    #[test]
    fn a_visit_is_named_once() {
        let mut title = PlaceTitle::default();
        assert!(stay(&mut title, 0.0, 1.0, true).is_some());
        assert!(stay(&mut title, 0.0, 10.0, true).is_none());
        stay(&mut title, 200.0, 1.0, true);
        assert!(stay(&mut title, 0.0, 1.0, true).is_none(), "stepping out and in again does not name it anew");
    }

    #[test]
    fn a_new_match_names_the_same_place_again() {
        let mut title = PlaceTitle::default();
        assert!(stay(&mut title, 0.0, 10.0, true).is_none());
        // Game starts every match with `HudTrack::default()`, and the title is part of it
        title = PlaceTitle::default();
        assert_eq!(stay(&mut title, 0.0, 1.0, true).map(|shown| shown.0), Some("Dam".into()));
    }
}
