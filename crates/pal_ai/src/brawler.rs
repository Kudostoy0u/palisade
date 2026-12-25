//! A bot that stands in for a person who looks for fights (`AiDirector::fights_everybody`). The bots let most of the
//! people go whom they see in the middle of a match, a person seldom does. Only for measuring: no bot of a match is one.
use crate::bot::Bot;
use crate::loot::armed;
use crate::sense::Contact;
use crate::{AiDirector, World};
use pal_core::ActorId;
use pal_sim::Actor;

/// He takes on whoever he sees nearer than this (metres), with at least this much health.
const SEES: f32 = 60.0;
const HEALTHY: f32 = 70.0;

impl AiDirector {
    /// From now on bot `id` starts a fight with everybody he sees within 60 m while he is healthy and has a loaded gun.
    pub fn fights_everybody(&mut self, id: ActorId) {
        self.shared.brawler = Some(id);
    }
}

impl Bot {
    /// Does he take on `k`, who is `d` metres away, without asking himself?
    pub(crate) fn takes_on_everybody(&self, w: &World, a: &Actor, k: &Contact, d: f32) -> bool {
        w.sh.brawler == Some(self.id) && a.health >= HEALTHY && armed(a) && k.visible && d < SEES
    }
}
