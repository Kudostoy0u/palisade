# Engineering guide

Targets are in [DESIGN.md](DESIGN.md), the code standard in [CODE.md](CODE.md). This file explains how the pieces fit, how to add content, and how to
find out why something is slow or different. Doc comments in `pal_core` are the reference for every type named here.

## Architecture
```
pal_core      vocabulary and contracts: math+Rng, mesh toolkit, materials, MeshRegistry, PhysWorld, FrameScene, GameEvent, HudState, skeleton
  |- content  pal_textures  pal_gear  pal_props{nature,kit,clutter}  pal_character{body,anim}  pal_build(meshes)  -> pal_world
  |- rules    pal_move  ->  pal_build(BuildWorld)  ->  pal_sim  ->  pal_ai
  |- output   pal_render  pal_ui  pal_fx  pal_audio          (know pal_core only, never the sim)
  '- pal_app  the only crate that sees everything: assets, loop, scene assembly, window, automation
pal_preview   CPU rasteriser for looking at assets without the renderer.   pal_qa  behaviour tests over the sim.
```
Dependencies point up only. Output crates never import `pal_sim`: the app translates sim state into `FrameScene`, `HudState`, `GameEvent`.

**Startup:** every `register(&mut MeshRegistry)` runs in parallel -> registries are merged -> `pal_world::generate(seed, &reg)` -> `Renderer::new` uploads
meshes and BC7 arrays -> `set_world`. The app caches results on disk, keyed by a hash of the crate sources (`crates/pal_app/build.rs`).
If generation in crate A starts to depend on crate B, B's sources must be part of A's key.

**One frame:**
```
input -> InputFrame (player)  \
AiDirector::think -> inputs[]  } -> Sim::step at a fixed 60 Hz (0..n ticks per frame) -> Sim.events
                                                        |                                   |-> Fx::event, Audio::event, HUD feed
interpolate previous/current tick -> Animator::update -> FrameScene {instances, skinned, bones, particles, decals, lights, storm, ui}
CameraRig::update (every rendered frame, look is never smoothed)            Ui::frame(&HudState) -> UiDrawList + UiAction
                                                        '-> Renderer::render: cull, LOD, shadows, main, post, MetalFX upscale, UI
```
Humans and bots drive actors only through `InputFrame`, so they obey the same rules. Never give an actor an effect any other way.

**Collision:** `PhysWorld` = height field + boxes/cylinders/spheres in an 8 m hash grid. `Owner` says what a collider belongs to (terrain, world object,
player piece, prop). Render meshes are never used for collision, so a missing `Shape` is a hole and a missing gap is an invisible wall.

## Determinism
The same seed and the same inputs must give a bit-identical sim; replays, QA (FLO-09) and bug reports depend on it.
- State changes only inside `Sim::step`, with `DT`. No frame time, no `Instant`, no `SystemTime`, no global or thread-local state.
- Random numbers come from `Sim.rng` or an `Rng::new(seed ^ purpose)`. Visual-only randomness (FX, audio) uses its own Rng, never the sim's.
- `std::HashMap` iterates in a different order in every process. Look up freely; before iterating with an effect, collect and sort the ids, or use a
  `Vec`/`BTreeMap`. Also applies to float sums and to "first match" searches.
- rayon: `par_iter().map().collect()` keeps order and is fine. Parallel float `sum`/`reduce` is not. Give each item its own Rng derived from its index.
- Process actors in id order. If two could win (the same pickup, a trade kill), the rule must not depend on timing.
- Content generation follows the same rules. `tools/asset_audit.sh --world` generates the island twice in one process; to catch HashMap order run it
  twice and compare the object count and the images.
- To find a divergence: hash the state per tick in two runs, bisect to the first different tick, then hash per subsystem.

## Adding content
Order: DESIGN.md name -> code -> example PNG -> `tools/asset_audit.sh --only ...` -> `tools/check.sh --crate ...`. A new mesh name also goes
into `tools/mesh_manifest.txt` with its budget; the audit reports drift between that file and DESIGN.md. A new `GameEvent` or enum variant is a contract
addition in pal_core: announce it, then let the compiler list the `match`es to extend.

### A mesh in general
1. Build it from the `pal_core::mesh` toolkit; one `.paint` per primitive; bevel what catches light; finish with `bake_ao` (`ground = true` if it stands on terrain).
2. LODs: `reg.add` simplifies automatically. Use `add_lods` where the silhouette matters (trees, outfits): triangles fall, distances rise, the last distance is the cull range.
3. Colliders: few boxes and cylinders, inside the visible mesh, real gaps at openings. A player is a capsule, radius 0.38 m, height 1.82 m.
4. Tintable paint: `.flag(1)` for `tint`, `.flag(2)` for `tint2`. A mesh without flags is tinted completely.

### A weapon
1. pal_core `ItemKind` (contract): add the variant **and** update `ALL`, `ITEM_KINDS`, `mesh_name`, and the numeric ranges in `is_gun` / `is_ammo_or_res`. The UI item
   atlas is indexed by this number.
2. pal_gear: the mesh, origin in the right palm, muzzle towards -Z, 4-10k triangles, plus its sockets (muzzle, support hand, ejection).
3. pal_sim `weapons.rs`: `gun()` stats and `item_name()`; loot weights; ammunition type; projectile or hitscan.
4. pal_character: `Hold` mapping and reload/cycle poses. pal_ai: preferred range and when to pick it. pal_fx: flash, tracer, impact. pal_audio: shot, tail, reload.
5. QA: a row in the TTK table (WPN-13). Compare with the existing weapons at 5, 30 and 100 m before you call it balanced.

### A prop
1. pal_props: a builder in the family file, listed in the family's name list (`nature`, `clutter`), or once per style for `kit`.
2. pal_world: place it with the right `Surface` (footsteps, impacts), `Harvest` (what it yields), `solid`, and tint.
3. Walk into it, shoot past its edges, harvest it. Decoration under knee height should usually be `solid: false`.

### A place (POI)
1. Author it in the plan stage of pal_world (`pois.rs`: pads, roads, buildings, props). Terrain is shaped around the plan afterwards, so never patch heights later.
2. Every named place needs: a silhouette readable from the air, at least two approaches, cover between buildings, loot for the players who will land there,
   vertical play, and an original name and story that fit the Shoals.
3. Check: `tools/asset_audit.sh --world`, an aerial and a ground-level shot, and one autoplay match starting there (`--start poi=<name>`).

### An outfit
1. pal_character `body.rs`: raise `OUTFITS`, add an original name, build on `pal_core::skeleton` (bind pose is an A-pose facing -Z). 3-4 colours, clear value contrast against grass.
2. Weights: at most 4 joints, summing to 255. Look at the extremes: crouch, sprint, aim up, aim down, glide. LOD0 15-25k, LOD1 <= 5k, LOD2 <= 1.2k.
3. The app and UI use `OUTFITS`; a hard-coded 8 anywhere is a bug.

### An effect
1. Gameplay raises a `GameEvent`; pal_fx reacts in its event handler. The sim never knows about particles.
2. Sprites: a cell in the 8x8 atlas, straight alpha. Soft particles for smoke, `additive` for energy, `lit` for dust. Things that exist over time use emitters.
3. Keep overdraw low (a few large soft sprites cost more than many sparks). Test the worst case: a full squad fight inside the squall.

### A building piece, sound or screen
- Piece shapes come from the edit mask: any legal mask must have a mesh and matching colliders for all three materials.
- Sounds are synthesised in pal_audio from the event; vary pitch slightly per instance and keep simultaneous voices bounded.
- Screens: pal_ui draws from `HudState` only and answers with `UiAction`. It never keeps game state of its own.

### Switches of the living world
Falling trees and their stumps: `TREES_FALL` in `crates/pal_living/src/lib.rs`. `false` and a new build turn them off everywhere: a tree then vanishes at the
last blow. Nothing else needs changing, and wood is credited the same either way. Machines that move by themselves: `RUNNING` in `src/movers.rs`, empty = all parked.
Gulls: `ANIMALS` in `src/lib.rs`, off until pal_app draws them.

## Tooling reference
| Tool | Reads | Writes | Notes |
|---|---|---|---|
| `check.sh` | sources | `target/tools/check/*.json` | skips crates whose content hash already passed; stubs fail only for named crates or `--strict` |
| `static_checks.py` | sources, `api_baseline.json`, `ownership.txt` | `target/tools/ownership.json` | there is no git here, so changes are grouped by owner since the last full run, not by author |
| `asset_audit.sh` | `register()` of each crate, on the build box | `target/tools/assets.jsonl` | the probe (`tools/asset_audit/`) measures, `asset_audit.py` judges, `mesh_manifest.txt` holds budgets, allowed copies and switches |
| `manifest_check.py` | every Cargo.toml | nothing | runs in `check.sh` and, on the files being sent, in `remote.sh` |
| `sheet.sh`, `stamp.py` | the stamp inside each PNG | the sheet | refuses captures whose visible crates changed since the build |
| `crate_tests.sh` | tests of the verified copy | `~/Library/Caches/Palisade-dev/tests.json` | without pal_qa and pal_render |
| `picture.sh` | three game views and their masks | `~/Library/Caches/Palisade-dev/picture*` | exit 1 and 2 both stop a promotion |
| `sync.py` | live tree, verified copy | `target/tools/stage/<lane>/` | called by `remote.sh`; decides which version of each crate is sent |
| `bench.sh`, `perf_compare.py` | pal_app `--bench` JSON | `qa/perf/baseline/`, `history.jsonl` | median of 3; >8% worse and above a noise floor fails; max values are shown, not judged |
| `shots.sh`, `image_diff.py` | pal_app `--headless-shot` | `shots/regression/`, `qa/golden/` | limits per scene in `shots.txt`; mean, changed area and worst tile in OKLab |
| `soak.sh` | headless autoplay | `qa/perf/soak.json` | memory is the physical footprint, which includes Metal |

**Hero meshes.** Rows marked `hero` in `mesh_manifest.txt` (held items, packs, glider, outfits) FAIL below the minimum triangle count and when they have the shape of another
required mesh. A deliberate copy needs `alias <copy> = <original> owner=<department> until=<date>` and fails again after that date. `rule textures on` and `rule gate on` add: own
texture set, and a PASS in `qa/gate/records.jsonl` (format in `asset_audit.py::gate_records`). Both are off for now; `textures` also needs the probe to report
`texset`, which waits for pal_bake's API. A group nobody measured prints NOT MEASURED. A count only finds placeholders: the art gate judges quality.

**Capture stamps.** pal_app is to write a PNG text chunk `palisade-stamp` with build time and a source hash per crate, taken from the tree the binary was built from (contract in `stamp.py`). A
sheet needs the stamp of every picture to match the live source of all visible crates; `--visible pal_ui,pal_fx` narrows that when only those are judged. pal_app itself is not compared.

**Picture check.** `picture.sh` runs Rendering's `tests/draws.rs`, then captures town, world_quillhaven (trees) and lineup with the renderer's class mask (what every pixel is) and compares class areas with
the last passing build. It stops a promotion when a view is under its floor, when one class fills over 70 % of it (camera inside something), when a class nearly vanishes, or when it shrinks by a quarter with a large connected gap. Colours and light do
not matter. Tried on real renders of four views, good and with the APP-001 line removed: all four broken ones fail, a 60 px shift passes. For an intended rebuild, look at the sheet, then
`--accept "<reason>"`; a view under its floor cannot be accepted. Reference: `~/Library/Caches/Palisade-dev/picture`.

**GPU slot.** One lock for the whole Mac (`pallib.gpu_slot`, `gpu.sh`, and pal_app's `shots.sh` use the same one): one program at a time draws. A holder that died is noticed by its pid.

**Limits in tests.** Whoever widens a number a test checks against needs QA's yes and a line beside it: `// limit: why it had to change, QA yes`. `check.sh` names every change since the last promoted copy that lacks one,
also constants outside the test, tests that are gone and tests newly ignored; `python3 tools/test_limits.py` lists all.

**What `remote.sh` brings back.** Only what the job itself wrote: pictures, sound, video, and text up to 1 MB. Caches and .bin files stay on the box and are listed as "STAYED ON THE BOX".
`tools/remote.sh --back all ...` or `--back shots/x,shots/y ...` brings them too; later: `PAL_LANE=<lane> tools/remote.sh get shots/x`. A pal_app `--bake` brings its cache by itself.

Long jobs run at nice 10 on the box, so short checks go first.

**`mac.sh`** keeps one program per set of arguments in `target/mac/<id>/`, so different features do not replace each other. `target/mac/<name>` is the newest build of that name, whoever made it:
in scripts, use the path that `mac.sh build` prints.

**What `remote.sh` sends.** Your crates (`-p`, else the lane name) always come from the live tree. A crate whose manifest would stop cargo for everybody is replaced by its verified version
for the other teams, with a note. With `PAL_BASE=green` every crate except yours comes from the verified copy (`crates/pal_app/scripts/green.sh`), so half-finished edits elsewhere cannot
stop you; `PAL_LIVE=pal_core,pal_y` adds crates whose new code you need. The age of the copy is the price: test once without it before you report. Files are compared by content and get a
new time on the box, so changing between the two can never leave cargo with an old build.

**Named cameras.** `crates/pal_app/scripts/shots.sh <group or names>` captures fixed views in the real game: `world` (12 approaches to places), `drop` (4), `combat` (4),
`builds` (4), `rooms` (4), `menus` (8), `all`. Each is a one-line script in `crates/pal_app/src/autorun.rs` (`SCENARIOS`), so adding a camera is adding a line:
`view PLACE BEARING DIST HEIGHT [FOV]` for a fixed viewpoint, `orbit YAW PITCH DIST` around the player, `hud off`, `storm off`.

pal_app flags used by the tools are kept in `tools/app_cli.json`; if the command line changes, change it there. The tools give the app its own settings folder
(`PALISADE_HOME`), so a player's settings never influence a measurement.

**Accepting a new baseline or golden** is a decision, not a fix: say in the report what changed, why, and by how much.

## Profiling
Measure `--release`, on AC power, without compilers running, after a minute of warm-up (this Mac has no fan: the first minute flatters).
1. **CPU or GPU?** `tools/bench.sh --scenario ground`, or F3 in the game. The GPU at its budget with a low CPU time means shading or geometry; the reverse means main-thread work.
   `RenderStats.passes` splits the GPU time. Remember vsync: a p50 of 16.7 ms alone says nothing, look at the CPU and GPU times.
2. **CPU:** `sample <pid> 5 -file /tmp/pal.txt` gives a call tree without any setup. For timelines: `xcrun xctrace record --template 'Time Profiler' --attach <pid> --time-limit 10s --output /tmp/pal.trace`.
   For symbols set `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` for that build (it rebuilds everything, so only when nobody else needs cargo).
3. **GPU:** the `Metal System Trace` template of xctrace, or run with `MTL_HUD_ENABLED=1`. Wrong pictures or crashes: `MTL_DEBUG_LAYER=1 MTL_SHADER_VALIDATION=1` (slow, never measure with it).
   Cheap experiments: half the render scale (faster = fill-bound), shadows off, grass 0, look at the sky.
4. **Spikes** (p99 far above p50): allocation in the frame loop, first use of a pipeline state, collision rebuilds, a cascade of collapsing pieces, bots all replanning on one tick.
5. **Memory:** `footprint <pid>`; `leaks <pid>`; growth over time shows in `tools/soak.sh`.
6. **Startup:** `tools/asset_audit.sh` prints seconds per `register()`; the app log (`~/Library/Logs/Palisade`) has the loading stages.

Usual fixes, cheapest first: do less often (time-slice, cache, skip when far) -> do less (LOD, culling, instancing) -> parallelise with rayon -> micro-optimise. One change at a time, with numbers before and after.
