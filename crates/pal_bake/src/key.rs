//! Which packs exist and the hash of the sources that produce each. std only: pal_app's build.rs includes this file with `#[path]`.
use std::path::{Path, PathBuf};
/// What Datum is made of, file by file: the other outfits (`body_set_*.rs`) may change without a new bake of him. `datum_needs_no_other_outfit` guards the list.
const DATUM: &[&str] = &["pal_character/src/body.rs", "pal_character/src/body_face.rs", "pal_character/src/body_fold.rs", "pal_character/src/body_form.rs", "pal_character/src/body_hair.rs", "pal_character/src/body_hero", "pal_character/src/body_rig.rs",
    "pal_character/src/body_sculpt.rs", "pal_character/src/body_shell.rs", "pal_character/src/body_wear.rs", "pal_core/src/skeleton.rs", "pal_bake/bake/outfit_0.rs", "pal_bake/bake/skin.rs"];
/// The salvagers Tidewright, Kilnhand and Weatherglass share their files, so they are baked together.
const CREW: &[&str] = &["pal_character/src/body.rs", "pal_character/src/body_face.rs", "pal_character/src/body_fold.rs", "pal_character/src/body_form.rs", "pal_character/src/body_hair.rs", "pal_character/src/body_heads.rs", "pal_character/src/body_hero_kit.rs",
    "pal_character/src/body_rig.rs", "pal_character/src/body_sculpt.rs", "pal_character/src/body_set_b.rs", "pal_character/src/body_shell.rs", "pal_character/src/body_wear.rs", "pal_core/src/skeleton.rs",
    "pal_bake/bake/crew.rs", "pal_bake/bake/skin.rs", "pal_bake/bake/outfits.rs"];
/// (asset, sources relative to `crates/`): a directory, a file, or a file-name prefix.
pub const PACKS: &[(&str, &[&str])] = &[
    ("outfit_0", DATUM),
    ("outfit_1", CREW),
    ("outfit_2", CREW),
    ("outfit_3", CREW),
    ("pickaxe_0", &["pal_gear/src/guns/pickaxe", "pal_gear/src/style.rs"]),
    ("ar_0", &["pal_gear/src/guns/assault_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/assault_rifle.rs"]),
    ("pistol_0", &["pal_gear/src/guns/service_pistol.rs", "pal_gear/src/guns/outline.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/service_pistol.rs"]),
    ("sniper_0", &["pal_gear/src/guns/sniper.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/bolt_sniper.rs"]),
    ("pump_0", &["pal_gear/src/guns/pump_shotgun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/pump_shotgun.rs"]),
    ("tac_0", &["pal_gear/src/guns/tactical_feed.rs", "pal_gear/src/guns/tactical_shotgun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/tactical_shotgun.rs"]),
    ("smg_0", &["pal_gear/src/guns/smg.rs", "pal_gear/src/guns/burst_rifle.rs", "pal_gear/src/guns/tactical_shotgun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/smg.rs"]),
    ("battle_rifle_0", &["pal_gear/src/guns/battle_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/battle_rifle.rs"]),
    ("glider_0", &["pal_gear/src/props.rs", "pal_gear/src/items.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/src/guns/mod.rs", "pal_gear/bake/guns.rs"]),
    ("cabbage_0", &["pal_gear/src/forage.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/forage.rs"]),
    ("tincap_0", &["pal_gear/src/forage.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/forage.rs"]),
    ("saltberry_bare_0", &["pal_gear/src/forage.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/forage.rs"]),
    ("saltberry_0", &["pal_gear/src/forage.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/forage.rs"]),
    ("apple_0", &["pal_gear/src/forage.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/forage.rs"]),
    ("supply_crate_0", &["pal_gear/src/props.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/containers.rs"]),
    ("ammo_box_0", &["pal_gear/src/props.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/containers.rs"]),
    ("bonded_open_0", &["pal_gear/src/props.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/containers.rs"]),
    ("bonded_closed_0", &["pal_gear/src/props.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/containers.rs"]),
    ("chest_open_0", &["pal_gear/src/props.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/containers.rs"]),
    ("chest_closed_0", &["pal_gear/src/props.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/containers.rs"]),
    ("grenade_0", &["pal_gear/src/stores.rs", "pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs", "pal_gear/bake/stores.rs"]),
    ("build_plan_0", &["pal_gear/src/stores.rs", "pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs", "pal_gear/bake/stores.rs"]),
    ("res_metal_0", &["pal_gear/src/stores.rs", "pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs", "pal_gear/bake/stores.rs"]),
    ("res_brick_0", &["pal_gear/src/stores.rs", "pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs", "pal_gear/bake/stores.rs"]),
    ("res_wood_0", &["pal_gear/src/stores.rs", "pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs", "pal_gear/bake/stores.rs"]),
    ("ammo_rockets_0", &["pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/rocket_launcher.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs"]),
    ("ammo_shells_0", &["pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs"]),
    ("ammo_heavy_0", &["pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs"]),
    ("ammo_medium_0", &["pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs"]),
    ("ammo_light_0", &["pal_gear/src/ammo.rs", "pal_gear/src/aid.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs", "pal_gear/bake/ammo.rs"]),
    ("shield_big_0", &["pal_gear/src/cells.rs", "pal_gear/src/aid.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/cells.rs"]),
    ("shield_small_0", &["pal_gear/src/cells.rs", "pal_gear/src/aid.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/cells.rs"]),
    ("bandage_0", &["pal_gear/src/aid.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs"]),
    ("medkit_0", &["pal_gear/src/aid.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/aid.rs"]),
    ("shockwave_0", &["pal_gear/src/shockwave.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/shockwave.rs"]),
    ("revolver_0", &["pal_gear/src/guns/revolver.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/revolver.rs"]),
    ("marksman_rifle_0", &["pal_gear/src/guns/marksman_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/bolt_sniper.rs", "pal_gear/bake/marksman_rifle.rs"]),
    ("pickaxe_kedge_0", &["pal_gear/src/wear/kedge.rs", "pal_gear/bake/kedge.rs", "pal_gear/src/wear/mod.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/wear.rs", "pal_gear/examples/bake_wear.rs"]),
    ("backpack_gauge_0", &["pal_gear/src/wear/gauge.rs", "pal_gear/bake/gauge.rs", "pal_gear/src/items.rs", "pal_gear/src/wear/mod.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/wear.rs", "pal_gear/examples/bake_wear.rs"]),
    ("back_birdbox_0", &["pal_gear/src/backs/birdbox.rs", "pal_gear/src/backs/mod.rs", "pal_gear/bake/backs/birdbox.rs", "pal_gear/bake/backs/mod.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/gliders/common.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_back.rs"]),
    ("back_lantern_0", &["pal_gear/src/backs/lantern.rs", "pal_gear/src/backs/mod.rs", "pal_gear/bake/backs/lantern.rs", "pal_gear/bake/backs/mod.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/gliders/common.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_back.rs"]),
    ("back_platecam_0", &["pal_gear/src/backs/platecam.rs", "pal_gear/src/backs/mod.rs", "pal_gear/bake/backs/platecam.rs", "pal_gear/bake/backs/mod.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/gliders/common.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_back.rs"]),
    ("back_boxkite_0", &["pal_gear/src/backs/boxkite.rs", "pal_gear/src/backs/mod.rs", "pal_gear/bake/backs/boxkite.rs", "pal_gear/bake/backs/mod.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/gliders/common.rs", "pal_gear/src/items.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_back.rs"]),
    ("glider_bellcanopy_0", &["pal_gear/src/gliders/bellcanopy.rs", "pal_gear/bake/gliders/bellcanopy.rs", "pal_gear/src/gliders/common.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_glider.rs"]),
    ("glider_glasshouse_0", &["pal_gear/src/gliders/glasshouse.rs", "pal_gear/bake/gliders/glasshouse.rs", "pal_gear/src/gliders/common.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_glider.rs"]),
    ("glider_keelwing_0", &["pal_gear/src/gliders/keelwing.rs", "pal_gear/bake/gliders/keelwing.rs", "pal_gear/src/gliders/common.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_glider.rs"]),
    ("glider_oddment_0", &["pal_gear/src/gliders/oddment.rs", "pal_gear/bake/gliders/oddment.rs", "pal_gear/src/gliders/common.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_glider.rs"]),
    ("glider_pleat_0", &["pal_gear/src/gliders/pleat.rs", "pal_gear/bake/gliders/pleat.rs", "pal_gear/src/gliders/common.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_glider.rs"]),
    ("glider_snowkite_0", &["pal_gear/src/gliders/snowkite.rs", "pal_gear/bake/gliders/snowkite.rs", "pal_gear/src/gliders/common.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_glider.rs"]),
    ("glider_tatter_0", &["pal_gear/src/gliders/tatter.rs", "pal_gear/bake/gliders/tatter.rs", "pal_gear/src/gliders/common.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_glider.rs"]),
    ("glider_vanewheel_0", &["pal_gear/src/gliders/vanewheel.rs", "pal_gear/bake/gliders/vanewheel.rs", "pal_gear/src/gliders/common.rs", "pal_gear/bake/gliders/layers.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/examples/bake_glider.rs"]),
    ("glider_eaves_0", &["pal_gear/src/wear/eaves.rs", "pal_gear/bake/eaves.rs", "pal_gear/src/items.rs", "pal_gear/src/wear/mod.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/wear.rs", "pal_gear/examples/bake_wear.rs"]),
    ("launch_pad_folded_0", &["pal_gear/src/launch_pad_folded.rs", "pal_gear/src/launch_pad.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/launch_pad_folded.rs"]),
    ("launch_pad_0", &["pal_gear/src/launch_pad.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs", "pal_gear/bake/launch_pad.rs"]),
    ("grapple_hook_0", &["pal_gear/src/guns/grappler.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs"]),
    ("grappler_0", &["pal_gear/src/guns/grappler.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/grappler.rs"]),
    ("heavy_sniper_0", &["pal_gear/src/guns/heavy_sniper.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/heavy_sniper.rs"]),
    ("burst_rifle_0", &["pal_gear/src/guns/burst_rifle.rs", "pal_gear/src/guns/tactical_shotgun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/burst_rifle.rs"]),
    ("heavy_pistol_0", &["pal_gear/src/guns/heavy_pistol.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/heavy_pistol.rs"]),
    ("light_machine_gun_0", &["pal_gear/src/guns/light_machine_gun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/light_machine_gun.rs"]),
    ("launcher_0", &["pal_gear/src/guns/rocket_launcher.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/rocket_launcher.rs"]),
    ("pickaxe_striker_0", &["pal_gear/src/picks/striker.rs", "pal_gear/src/picks/kit.rs", "pal_gear/src/tk.rs", "pal_gear/bake/picks.rs", "pal_gear/bake/picks/striker.rs"]),
    ("pickaxe_mattock_0", &["pal_gear/src/picks/mattock.rs", "pal_gear/src/picks/kit.rs", "pal_gear/src/tk.rs", "pal_gear/bake/picks.rs", "pal_gear/bake/picks/mattock.rs"]),
    ("pickaxe_adze_0", &["pal_gear/src/picks/adze.rs", "pal_gear/src/picks/kit.rs", "pal_gear/src/tk.rs", "pal_gear/bake/picks.rs", "pal_gear/bake/picks/adze.rs"]),
    ("pickaxe_icebeak_0", &["pal_gear/src/picks/icebeak.rs", "pal_gear/src/picks/kit.rs", "pal_gear/src/tk.rs", "pal_gear/bake/picks.rs", "pal_gear/bake/picks/icebeak.rs"]),
    ("pickaxe_conductor_0", &["pal_gear/src/picks/conductor.rs", "pal_gear/src/picks/kit.rs", "pal_gear/src/tk.rs", "pal_gear/bake/picks.rs", "pal_gear/bake/picks/conductor.rs"]),
    ("pickaxe_stakemaul_0", &["pal_gear/src/picks/stakemaul.rs", "pal_gear/src/picks/kit.rs", "pal_gear/src/tk.rs", "pal_gear/bake/picks.rs", "pal_gear/bake/picks/stakemaul.rs"]),
    ("pickaxe_gaff_0", &["pal_gear/src/picks/gaff.rs", "pal_gear/src/picks/kit.rs", "pal_gear/src/tk.rs", "pal_gear/bake/picks.rs", "pal_gear/bake/picks/gaff.rs"]),
    ("pickaxe_sieve_0", &["pal_gear/src/picks/sieve.rs", "pal_gear/src/picks/kit.rs", "pal_gear/src/tk.rs", "pal_gear/bake/picks.rs", "pal_gear/bake/picks/sieve.rs"]),
    ("minigun_0", &["pal_gear/src/guns/minigun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/minigun.rs"]),
    ("heavy_shotgun_0", &["pal_gear/src/guns/heavy_shotgun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/heavy_shotgun.rs"]),
    ("bullpup_rifle_0", &["pal_gear/src/guns/bullpup_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/bullpup_rifle.rs"]),
    ("combat_shotgun_0", &["pal_gear/src/guns/combat_shotgun.rs", "pal_gear/src/guns/tactical_shotgun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/combat_shotgun.rs"]),
    ("compact_smg_0", &["pal_gear/src/guns/compact_smg.rs", "pal_gear/src/guns/bullpup_rifle.rs", "pal_gear/bake/bullpup_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/compact_smg.rs"]),
];
/// Packs the game does not look for yet: the mesh is not registered, or the finish is not accepted. The baker makes them when asked by name.
/// Moving a line from here to PACKS changes no key.
pub const LATER: &[(&str, &[&str])] = &[
    ("outfit_clinker", &["pal_character/src/ward_clinker.rs", "pal_character/src/body_fold.rs", "pal_character/src/body_form.rs", "pal_character/src/body_rig.rs", "pal_character/src/body_sculpt.rs", "pal_character/src/body_wear.rs", "pal_core/src/skeleton.rs", "pal_bake/bake/clinker.rs", "pal_bake/examples/bake_ward.rs"]),
    ("cape_0", &["pal_cloth/src", "pal_character/src/body.rs", "pal_character/src/body_face.rs", "pal_character/src/body_fold.rs", "pal_character/src/body_form.rs", "pal_character/src/body_hair.rs", "pal_character/src/body_hero", "pal_character/src/body_rig.rs", "pal_character/src/body_sculpt.rs", "pal_character/src/body_shell.rs", "pal_character/src/body_wear.rs", "pal_core/src/skeleton.rs", "pal_bake/bake/outfit_0.rs", "pal_bake/bake/skin.rs"])];
const CORE: &[&str] = &["pal_bake/src", "pal_bake/examples/bake.rs", "pal_core/src/mesh.rs", "pal_core/src/asset.rs", "pal_core/src/hero.rs", "pal_core/src/math.rs", "pal_core/src/material.rs"];
fn walk(p: &Path, o: &mut Vec<PathBuf>) { if p.is_dir() { let mut v: Vec<_> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect(); v.sort(); for c in v { walk(&c, o) } } else if p.extension().is_some_and(|e| e == "rs") { o.push(p.into()) } }
/// Every source file of a pack, sorted. `crates` = the workspace's crates directory.
pub fn files(crates: &Path, asset: &str) -> Vec<PathBuf> {
    let own = PACKS.iter().chain(LATER).find(|p| p.0 == asset).map_or(&[][..], |p| p.1); let mut o = vec![];
    for part in CORE.iter().chain(own) { let p = crates.join(part); if p.exists() { walk(&p, &mut o); if p.is_file() { continue } } if let (Some(d), Some(s)) = (p.parent(), p.file_name()) { let s = s.to_string_lossy().into_owned(); if !p.is_dir() { let mut v: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|q| q.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&s))).collect(); v.sort(); for q in v { walk(&q, &mut o) } } } }
    // This list and the preview renderer change no texture: a new asset must not force every other pack to be baked again.
    o.retain(|f| !["key.rs", "preview.rs"].iter().any(|n| f.ends_with(Path::new("pal_bake/src").join(n)))); o.sort(); o.dedup(); o
}
/// FNV-1a over names and contents.
pub fn key(crates: &Path, asset: &str) -> u64 { let mut h = 0xcbf29ce484222325u64; let mut eat = |b: &[u8]| for x in b { h ^= *x as u64; h = h.wrapping_mul(0x100000001b3) }; for f in files(crates, asset) { eat(f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default().as_bytes()); eat(&std::fs::read(&f).unwrap_or_default()) } h }
pub fn file_name(asset: &str, key: u64) -> String { format!("hero_{asset}_{key:016x}.bin") }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn every_source_exists() { let c = Path::new(env!("CARGO_MANIFEST_DIR")).join(".."); for (a, own) in PACKS.iter().chain(LATER) { for p in CORE.iter().chain(own.iter()) { let q = c.join(p); let (d, s) = (q.parent().unwrap().to_path_buf(), q.file_name().unwrap().to_string_lossy().into_owned()); assert!(std::fs::read_dir(d).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with(&s)), "{a}: {p}"); } assert_eq!(key(&c, a), key(&c, a)); } }
    /// Datum's list names files. A body file left out of it must not be used by one that is in it, or a change there would leave an old pack in the game. `body.rs` only registers the outfits.
    #[test] fn datum_needs_no_other_outfit() {
        let c = Path::new(env!("CARGO_MANIFEST_DIR")).join(".."); let mine = files(&c, "outfit_0"); let name = |f: &Path| f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let mut all = vec![]; walk(&c.join("pal_character/src"), &mut all); let mut other = 0;
        for o in all.iter().filter(|f| name(f).starts_with("body_") && !mine.contains(f)) { other += 1; let m = name(o).replacen("body_", "", 1);
            for f in mine.iter().filter(|f| name(f) != "body") { assert!(!std::fs::read_to_string(f).unwrap().contains(&format!("{m}::")), "{} uses {m}: add body_{m}.rs to DATUM", f.display()) } }
        assert!(other > 0, "nothing is left out: the filter is wrong"); assert!(DATUM.iter().all(|d| LATER.iter().any(|(a, own)| *a == "cape_0" && own.contains(d))), "the cape hangs on Datum: same list");
    }
    /// The same for the outfits of `examples/bake_outfits.rs`. Of `body_hero_kit.rs` they use only the weights of a foot, so what Datum's kit itself uses does not count.
    #[test] fn outfits_name_their_files() {
        let c = Path::new(env!("CARGO_MANIFEST_DIR")).join(".."); let mut all = vec![]; walk(&c.join("pal_character/src"), &mut all);
        let stem = |f: &Path| f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        for asset in ["outfit_1", "outfit_5", "outfit_7"] {
            let mine = files(&c, asset);
            for o in all.iter().filter(|f| !mine.contains(f)) {
                let name = stem(o); let Some(m) = name.strip_prefix("body_").or(name.strip_prefix("ward_")) else { continue };
                for f in mine.iter().filter(|f| f.components().any(|c| c.as_os_str() == "pal_character") && !["body", "body_hero_kit"].contains(&stem(f).as_str())) {
                    let text = std::fs::read_to_string(f).unwrap(); let used = text.match_indices(&format!("{m}::")).any(|(i, _)| !text[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_'));
                    assert!(!used, "{asset}: {} uses {m}, add {name}.rs to its list", f.display());
                }
            }
        }
    }
}
