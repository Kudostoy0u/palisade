//! An item without its own model, picture and sound (`ready: false` in pal_core::items) never reaches a bot's hands or bag.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
#[test] fn no_bot_ever_holds_an_unfinished_item() {
    let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = std::sync::Arc::new(pal_world::generate(1, &r)); let mut s = Sim::new(w, &r, &SimConfig { seed: 21, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, 21); ai.drive(&s, 0, true); let mut inp = vec![InputFrame::default(); s.actors.len()]; let mut seen = 0u32;
    while s.phase != Phase::Over && s.time < 900.0 { ai.think(&s, &mut inp); s.step(&inp); for e in &s.events { let k = match e { GameEvent::Shot { item, .. } | GameEvent::Pickup { item, .. } | GameEvent::Swap { item, .. } | GameEvent::ConsumeStart { item, .. } => *item, _ => continue }; assert!(k.def().ready, "{k:?} in {e:?}"); seen += 1 } s.events.clear();
        for a in &s.actors { if let Some(k) = a.held() { assert!(k.def().ready, "{k:?} in the hand of {}", a.id) } for q in a.slots.iter().flatten() { assert!(q.item.def().ready, "{:?} in the bag of {}", q.item, a.id); seen += 1 } } }
    assert!(seen > 10_000, "{seen}");
}
