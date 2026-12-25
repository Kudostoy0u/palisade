//! No gun goes into the loot without its baked surface (Head of look, 24 Dec): AUG and P90 types were findable for an hour while their packs still stood in `LATER`.
use pal_bake::key::{LATER, PACKS};
use pal_core::ItemKind;

/// The pack of a gear mesh: `gear/ar` is baked as `ar_0`.
fn pack(mesh: &str) -> Option<String> { mesh.strip_prefix("gear/").map(|m| format!("{m}_0")) }

#[test] fn what_players_find_has_its_finish() {
    let has = |list: &[(&str, &[&str])], name: &str| list.iter().any(|p| p.0 == name); let mut bad = vec![];
    for k in ItemKind::ALL.into_iter().filter(|k| k.def().ready) {
        let Some(name) = pack(k.mesh_name()) else { continue };
        if has(LATER, &name) { bad.push(format!("{k:?}: {name} still stands in LATER of pal_bake/src/key.rs")) }
        else if k.is_gun() && !has(PACKS, &name) { bad.push(format!("{k:?}: no pack {name} in pal_bake/src/key.rs")) }
    }
    assert!(bad.is_empty(), "findable without a finish:\n{}", bad.join("\n"));
}
