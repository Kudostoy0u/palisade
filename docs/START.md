# The way into this code: 15 minutes

PALISADE is one program made of 24 crates. This page follows it once from the first line to a picture on the screen, then shows the four things people add
most often. Read it with the editor open and jump to each name in **bold** (search for the name, files are long). Everything here was followed in the source
on 24 December; the four additions at the end were really made in a copy, compiled, tested and started.

Two things to know first. Many files are dense: long lines, short names. And the simulation never draws, the drawing never decides. Whoever keeps that
second rule in mind finds nearly everything.

## 1. The map (2 minutes)
```
pal_core     words everybody shares: InputFrame, GameEvent, FrameScene, HudState, MeshRegistry, PhysWorld
   |-- rules     pal_move -> pal_build -> pal_sim -> pal_ai;   around the tick: pal_sandbox, pal_living, pal_vehicle
   |-- content   pal_props, pal_gear, pal_character, pal_cloth, pal_textures, pal_bake -> pal_world (puts it on the island)
   |-- output    pal_render, pal_ui, pal_fx, pal_audio        they know pal_core only
   |-- player    pal_input (keys, controller, options), pal_profile (what is kept between matches)
   '-- pal_app   the only crate that sees all of them and connects them
```
The first lines of each `crates/<crate>/src/lib.rs` name its most important types and what does not belong there.

## 2. From the start to the menu (3 minutes)
1. `crates/pal_app/src/main.rs` is one line: it calls **`run`** in `lib.rs`. There the command line is read (`cli.rs`), log and crash report are set up, and one of
   three ways is taken: `window::run` (the game), `headless::run` (tests and scripts, no window), `headless::bake` (make all content, then leave).
2. `window.rs`, **`resumed`**: opens the window, starts a tiny renderer for the loading screen and a thread called `loader`.
3. `assets.rs`, **`load`**, on that thread. The table **`GROUPS`** names every `register` function that makes meshes. They run side by side into one `MeshRegistry`;
   then `pal_world::generate` lays out the island and `pal_living::furnish` puts things in its rooms. Each result is kept on disk under a key made from the
   source files that produced it (`crates/pal_app/build.rs`), so the second start is fast and a changed file makes only its own group again.
4. `window.rs`, **`frame`**, first half (`Stage::Boot`): draws the loading screen until the thread delivers, then builds the **`Game`** (`game.rs`) and shows the menu.

## 3. One tick (4 minutes)
A match is a **`Match`** in `play.rs`. It moves in ticks of 1/60 s, however fast pictures are drawn.
1. **`Match::advance`** adds up the time that has passed and calls `tick` as often as it fits, at most four times for one picture. What is left becomes `alpha`: how far we are
   between two ticks.
2. **`Match::tick`** is the whole order of events on one page:

| Step | Call | What happens |
|---|---|---|
| 1 | `AiDirector::think` | every bot fills its own `InputFrame` |
| 2 | `Input::tick` | keys, mouse or controller become the player's `InputFrame` |
| 3 | `Extra::before` | vehicles, fuel, doors and the like, before the rules (`connect/mod.rs`) |
| 4 | **`Sim::step`** (`crates/pal_sim/src/lib.rs`) | the rules: everybody moves, everybody acts, shots, pickups, pieces, storm |
| 5 | `Extra::after` | falling trees, driving, what broke |
| 6 | `events.append` | everything that happened, as a list of `GameEvent` |

A bot can do nothing that is not in an `InputFrame`, and neither can you. The same seed and the same inputs give the same match, bit for bit. So nothing between 1 and 6 may
ask a clock, roll dice outside `Sim::rng`, or depend on the order in which a `HashMap` is walked.

## 4. One picture (3 minutes)
`window.rs`, **`frame`**, second half (`Stage::Run`) calls **`Game::frame`** in `game.rs`, then `Renderer::render`. `Game::frame` has four parts, marked in the source:
- **simulate**: turn the view with the mouse (at once, never smoothed), `Match::advance`, then hand each `GameEvent` to effects, sound, captions and statistics.
- **picture**: `Match::camera`, then **`Stage::build`** (`scene.rs`) writes people, things, pieces and lights into a `FrameScene`, each at its place between the last two ticks.
  Effects add their particles (`Fx::update_with`).
- **interface**: `HudTrack::fill` (`hud.rs`) writes a `HudState`; **`Ui::frame`** (pal_ui) turns it into triangles and returns what was clicked as `UiAction`; `Game::ui_action` acts on it.
- **sound**: where the ears are and what surrounds them.

`Renderer::render(&FrameScene)` (`crates/pal_render/src/lib.rs`) then draws: shadows, all surfaces, light, water, glass and particles, enlargement to the display, interface.

To see it move: `cargo run --release -p pal_app -- --help` lists scripts, single pictures and matches without a window.

## 5. Add something
From the easiest to the longest. "Compiles" is the first proof, the named test the second, seeing it the third.

### A setting: 3 files
1. `crates/pal_core/src/game.rs`: a field in `Settings`, its value in `impl Default`, its name in the list `every!` below (without it the test does not compile).
2. `crates/pal_input/src/prefs.rs`: one row in `items!`: name in the file, page, label, help, kind, limits, how to read and set it. Page, file and limits follow from it.
3. Use it. The interface has it as `cx.h.settings`, for instance in `Ui::hud` (`crates/pal_ui/src/hud.rs`); the application as `self.cfg.prefs.base` in `Game`. The simulation
   never sees settings.

Proof: `cargo test -p pal_core -p pal_input`, then the page in the menu.

### A place: 1 file
1. Find the region on the map in [REGIONS.md](REGIONS.md) and open `crates/pal_world/src/places/r_<region>.rs`.
2. Write a function and call it in `region_new` (in `region` if the file has only that):
```rust
fn sample_yard(p: &mut Plan, seed: u64) {
    // name, x (east) and z (south) in metres, height of the ground, radius, shown on the map, seed
    let mut s = Site::new(p, "Sample Yard", -880., 220., 12., 40., true, seed);
    s.pad(0., 0., 24., 24., 18.);                       // level ground, half sizes, metres of slope around it
    s.street(&[(0., 24.), (0., -4.)], 3.0, Cover::Gravel);
    s.bld(-10., -10., 2, Bld::new("industrial", Use::Warehouse, 3, 3, 1, Roof::Gable).hall(1)); // rooms, doors and furniture come with it
    s.stores(12., 6.);                                  // crates and barrels as cover
    s.loot(LootKind::Chest, 14., -8., 0.3);
}
```
3. A thing that does not exist yet is a function and a row in `PROPS` of `crates/pal_props/src/region_<region>.rs`; then `s.prop("<region>/<name>", x, z, yaw)`.

Proof: a picture without starting the game, `cargo run --release -p pal_world --features props --example region -- plain bird -880 220 70 30 NEW=plain`; then
the tests, which need the meshes of the day once: `cargo run --release -p pal_world --features props --example cache_props`, `cargo test -p pal_world`; then begin a match there: `cargo run --release -p pal_app -- --play --start "poi=Sample Yard"`.

### An outfit: 2 files
1. `crates/pal_character/src/ward_<name>.rs`: a function that returns a `Kit`. `ward_swim.rs` builds a body and clothes from fields, `ward_davit.rs` one from castings. `Kit::cloth`,
   `Kit::gear` and `Kit::bone` bind a part to the skeleton: by position, by position but stiff, or to a single bone.
2. `crates/pal_character/src/ward_table.rs`: its module, `OUTFITS`, its name in `OUTFIT_NAMES`, its row in `build`, and `BUILT`. When it is finished it moves into the first `FINISHED` rows:
   only those can be chosen (`PAL_PREVIEW=1` while compiling offers all that are built).

Two lists elsewhere have eight places and do not complain about a ninth outfit: `PACKS` in `crates/pal_app/src/scene.rs` (it would wear the first outfit's pack) and `outfit` in
`Loadout`, `crates/pal_profile/src/unlocks.rs` (no colours to unlock).

Proof: `cargo run --release -p pal_character --example body -- sheet <number>` draws it from all sides, `cargo test -p pal_character every_outfit` checks that it has its three versions for near, middle and far, and their triangles. Own baked textures are
a recipe in `crates/pal_bake/bake/` and a line in `crates/pal_bake/src/key.rs`.

### A gun: 3 files until it shoots, 16 until it is finished
The table in `crates/pal_core/src/items.rs` lets a new gun borrow what it does not have yet.
1. `crates/pal_core/src/game.rs`: the variant at the **end** of `ItemKind`, `ITEM_KINDS`, `ALL`. The order is saved in files.
2. `crates/pal_core/src/items.rs`: its magazine in `rounds` and its row, wrapped in `wip(.., K::Pistol)`: until it is finished it looks, sounds and kicks like a pistol and no locker hands it out.
3. `crates/pal_sim/src/weapons.rs`: its `GunStats` and a line in `gun`.

It can be fired now, and three tests already ask for the rest: sound (pal_audio) and flash (pal_fx) at once, its pose for the item picture (pal_app) as soon as you take `wip` away. So keep a gun
in your own copy until it has them. The remaining steps are in [CODE.md](CODE.md), "A gun": mesh, paint, sound, flash, picture, camera kick, one line of description. No test asks for the last two and
for `footprint`; check them yourself.

## 6. Where to go from here
| You want | Read |
|---|---|
| Other recipes (vehicle, region, something on the HUD) and how our code is written | [CODE.md](CODE.md) |
| Architecture, determinism, measuring, tools | [ENGINEERING.md](ENGINEERING.md) |
| Numbers and names of the design | [DESIGN.md](DESIGN.md) |
| How it should feel: every frequent action on five channels | [FEEL.md](FEEL.md) |
| What is broken | [BUGS.md](../qa/BUGS.md) |
