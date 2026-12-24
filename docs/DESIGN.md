# PALISADE — design & engineering contract

An ORIGINAL third-person build-and-shoot battle royale for macOS (Rust + Metal). The genre rules are familiar (drop, loot, harvest,
build, edit, fight, outrun the storm, last one standing). The name, characters, island, interface, sounds and music are ours. Guns are real gun types, modelled by us (docs/ART_BIBLE.md 7).

## Originality rules (hard)
* Never copy or imitate a recognisable character, outfit, another game's weapon model, vehicle, mascot, logo, place name, map layout, HUD layout, icon, sound
  or tune from any existing game or franchise. Do not look up assets to trace. No flying bus/balloon bus, no pinata llamas, no slurp branding.
* Setting: "the Shoals", a sunny abandoned survey-and-salvage archipelago. Competitors are salvagers/surveyors/rangers in practical, colourful
  workwear. Tone: optimistic adventure, not gimmicky. No fantasy creatures, no odd core mechanics.
* Transport = the "Courier", a chunky twin-rotor cargo tiltrotor. Glider = folding ribbed fabric wing. Chest = "salvage locker" (teal steel
  case, amber light seam). Supply drop = crate under a striped parachute. Shield items = "charge cells" (cyan canisters). Storm = "the Squall":
  a slate-and-coral electrical weather wall.
* HUD identity: warm off-white text, ink-navy translucent panels with one clipped corner, coral accent (#FF6B4A), amber secondary; health and shield at the far bottom left, item slots at the far bottom right, middle clear.

## Quality bar
Modern stylised AAA look: saturated painted materials, big readable shapes with bevels and secondary detail, layered leafy canopies with visible
branches, warm sun / cool sky-bounce shadows, soft aerial haze, crisp UI. No placeholder cubes, no untextured primitives, no lazy noise.
LOOK at every asset you make (render PNG, open it with the Read tool, critique, iterate at least 3 rounds). Judge harshly.

Colour script: grass #6FA83A..#8FC24A, meadow #C2B25A, rock warm grey-violet #8E8791, sand #E3C98F, road #55565E, sea teal #1FA3A8 -> #0E5F86,
sky #3E8FE0 zenith -> #BFE0F2 horizon, sun #FFF0D0. Characters: 3-4 colours each, clear silhouette, value contrast against grass.

## Hardware & budgets (MacBook Air M4: 4P+6E CPU, 10-core GPU, 16 GB, fanless, 2560x1664@60)
* Whole frame <= 16.6 ms sustained; GPU p95 <= 11 ms measured back to back, not at 60 Hz, CPU main thread <= 6 ms. Render internally ~0.6-0.75 scale, MetalFX temporal upscale.
* Visible tris <= ~3.5 M incl. shadows. Hero outfit 15-25k tris LOD0 / 5k / 1.2k. Weapon 4-10k. Tree 2-6k LOD0 / 1.5k / ~100-tri far card LOD.
  House kit panels 100-900 tris. Rocks 0.5-3k. Clutter 0.3-3k.
* The offline `metal` compiler is NOT installed: compile MSL at runtime from source strings. Do not install or download toolchains.

## Conventions
Metres, Y up, RH. Yaw 0 = -Z, positive yaw turns left. Everything with a front faces -Z. Vertex colour sRGB tint x material texture. See doc comments in
pal_core (math, mesh, material, asset, phys, scene, world, game, skeleton): READ THEM FIRST; use the toolkit (bbox, lathe, loft, tube, extrude, sdf_mesh, bake_ao...).
Primitives emit UVs in metres; `.paint(Mat, colour)` once per primitive rescales to texture tiles; cards use `.card_paint`.

## Team rules
* You own ONLY the files named in your brief. Need a change elsewhere? Do it only if it is a tiny additive bug fix in pal_core; otherwise report it.
  Never change public signatures given in the stubs (adding is fine). Never touch root Cargo.toml `[profile]`; add deps only to your crate, few and small.
* Build only your crate: `cargo build -p pal_x`, `cargo run -p pal_x --example y`. Shared target dir; builds queue behind a lock, be patient.
  Never `cargo clean`, never make another target dir, never run long busy loops. No git commits.
* PNGs go to shots/<crate>/. Deterministic output (seeded Rng). No unwrap on fallible runtime paths, no todo!() left behind.
* Measure: include a tiny timing print in examples. Startup generation: parallelise with rayon; each crate's `register` <= ~4 s, results are cached to disk by the app.
* Finish with a short report: what exists, measured numbers, known gaps. Be honest.

## Mesh names
### nature/ (pal_props::nature) origin at ground centre, extend slightly below y=0
oak_a oak_b oak_c maple_a maple_b(autumn gold/orange) birch_a birch_b pine_a pine_b pine_c pine_snow_a pine_snow_b oak_snow_a palm_a palm_b dead_tree
bush_a bush_b bush_c bush_snow fern_a flowers_a flowers_b(tintable) reeds_a grass_tuft_a mushroom_a
rock_s_a rock_s_b rock_m_a rock_m_b rock_l_a rock_l_b rock_snow_a cliff_a cliff_b cliff_c(10-18 m wide wall-like formations) arch_a sea_stack_a log_a stump_a
### kit/{style}/{part} (pal_props::kit) styles: suburb, brick, barn, modern, industrial, cabin
Grid 5 m x 4 m. Walls: origin bottom-centre, span x -2.5..2.5, y 0..4, thickness 0.25 centred on z=0, exterior faces -Z, interior finish on +Z.
wall wall_window wall_window2 wall_door(open doorway 1.3x2.5 with frame) wall_wide(3.2x3 garage/shop opening) wall_half(2.5 wide, x 0..2.5)
gable_l gable_r (triangular infill over a 5 m half-span: height 0 at the outer end rising to 2.5 at the ridge end; gable_l rises toward +X, gable_r toward -X)
inner_wall inner_door (interior both sides) corner(0.35 post, 4 tall) floor(5x5, origin centre, TOP at y=0, 0.25 thick) foundation(5x5x1.5 below y=0)
roof_flat(5x5, parapet-free, top at y=0.25) parapet(5 long, 0.9 high) roof_slope(5x5 plan, origin centre-bottom, low eave at -Z edge y=0 with 0.5 overhang, rises to y=2.5 at +Z edge)
roof_ridge(5 long cap along X at y=0) stairs(2.0 wide, starts at floor level at +Z side z=2.5, climbs to y=4 at z=-2.5; colliders: one sloped box) floor_stairwell(5x5 floor with a 2.4x4.6 hole for `stairs`)
porch(5x2.5 with posts & small roof, attaches at exterior: origin at wall line, extends to -Z) chimney awning(shopfront, tintable) door_panel sign_blank(3x0.8)
Primary paint uses flags bit0 so WorldObject.tint recolours it; trim uses bit1 or fixed colours.
### clutter/ (pal_props::clutter)
fence_wood(5 m) fence_picket(2.5) fence_chain(5) hedge(5) wall_stone(5) car_sedan car_pickup van tractor boat_small bench lamp_post power_pole mailbox dumpster trash_can
crate_wood crate_stack pallet barrel hay_bale hay_round water_tower silo windpump billboard gas_pump gas_canopy shipping_container container_open dock(5x5, top y=0) dock_post lighthouse
radio_mast crane greenhouse sofa armchair bed table chair fridge stove counter cabinet bookshelf tv_stand toilet sink bathtub floor_lamp rug desk shelf_store
picnic_table slide swing_set basketball_hoop tent campfire traffic_cone barrier_road bridge_segment(10 m long, 6 wide, deck top y=0) market_stall fountain statue_surveyor clock_tower planter sign_road antenna_dish solar_panel
### gear/ (pal_gear) see ItemKind::mesh_name, plus gear/chest_closed gear/chest_open gear/ammo_box gear/supply_crate gear/supply_chute gear/glider gear/courier gear/courier_rotor gear/rocket gear/backpack_a..c
### build/{wood,brick,metal}/{wall,floor,ramp,pyramid}/{mask} (pal_build)
### outfit/0..7 (pal_character)

## Gameplay tuning targets (feel: instant, forgiving, readable)
Tick 60 Hz. Health 100, shield 100. Run 5.6 m/s, sprint 7.8, crouch 3.0, backwards 0.9x, ADS 0.75x. Ground accel reaches full speed in ~0.10 s, stops in ~0.08 s;
jump apex ~1.35 m, gravity strong (~-24), full air control-ish (accel 60%), coyote 0.1 s, jump buffer 0.12 s; no auto-bhop speed gain. Step-up 0.5 m, slopes to 50 deg.
Fall damage starts at ~10 m drop. Freefall 28 m/s spread, 50 m/s dive; glider auto-opens ~70 m above ground, 7 m/s sink, 16 m/s forward.
Camera: over right shoulder, 3.4 m back, 0.62 right, pivot 1.62; ADS 1.6 m back, FOV x0.78 in 0.12 s; unsmoothed look; collision pull-in instant, release eased; building view pulls back slightly.
Build: piece appears same tick as click (cost 10, turbo-build repeat 0.05 s while held); final hp wood 150 / brick 300 / metal 450, spawn at ~40-55% and ramp in 3.5/9/15 s. Unsupported structures collapse in a rippling cascade.
Editing: edit key -> drag tiles -> confirm (or release), can shoot immediately after.
Guns: AR 30 dmg 5.5/s mag 30; tac shotgun fast pellet cone; pump one big hit (100 body (Common), +3.5 % per rarity; headshot stays under 200, 1.75x head cap); SMG 17 dmg 11/s mag 30; pistol 24 6/s; sniper 100+, projectile with drop; launcher 100 splash destroys builds.
First shot accurate when still. Loot: rarity-weighted. Squall phases: 8 circles, first wait 60 s in a ~17 min match, dps 1->10.

## Words the player reads
Names in code, ids and save keys stay as they are; this is only about visible text.
- **Eliminated**, never "knocked out". "Eliminated by Ode, Assault Rifle, 34 m away".
- **Rank 2**: the number only, no rank titles.
- **The Squall** for the storm, always; never "storm" beside it. A closed circle is a "circle of the Squall".
- **Salvage locker** for the chest on the island. **Locker** alone is the menu page with the outfits.
- **Points**, never "marks". **Task**, never "commission". **Match**, never "outing".
- Statistics: Circles survived, Pieces built, Edits made, Materials gathered, Longest elimination.
- Places are **visited**, never "charted". You **build**, never "raise".
- Files: **your progress**, never "survey log".
- Guns and tools by their plain name: Assault Rifle. The sheet in the hands while building is the **Building Plan**.
