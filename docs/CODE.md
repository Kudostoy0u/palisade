# How our code is written

This is the standard we are moving to. Much of the code does not meet it yet: many files are dense, long and full of short names, and `cargo fmt` is not used so far.

## 1. The standard
| Rule | Limit |
|---|---|
| Layout | rustfmt, default style, `max_width = 110`, run only through our tool. One statement per line |
| File | up to about 600 formatted lines, its own tests not counted |
| Function | up to about 80 lines |
| Exceptions | data tables and shader text. One line at the top of the file says why |
| Names | say what the thing is. One letter only for coordinates, short closures and loops of a few lines |
| Module header `//!` | what it does, what it owns, where to start reading |
| Doc comment `///` | on every public item, above it, with units (metres, seconds, radians) |
| Numbers | tuning values are named constants or rows of a table. No bare numbers in the middle of logic |
| Failure | no `unwrap`, `expect` or `panic!` in code that ships; no index that comes from outside without a check |
| One way | a helper that exists is used. The same code in a second crate moves to `pal_core` |

**A list with one entry per kind is one table, next to the enum.** Never `[4, 2, 3][kind as usize]` spread over crates: a new kind compiles and then crashes the game. Good example: `crates/pal_core/src/items.rs`.

**No silent fallback.** A `_ =>` arm that gives a new thing a default needs a test that names what is still missing, as `ItemDef::ready` does.

**Comments say why.** What the code does is said by names. A short comment never stands between two match arms on the same line (`/* .. */`): rustfmt breaks that.

## 2. I want to add ...
Counts are files that ship, new ones included, tests and lists not. Measured on 23 Dec by following the newest thing of each sort through the code.

### A gun: 15 files in 7 crates
1. `crates/pal_core/src/game.rs`: the variant in `ItemKind`, `ITEM_KINDS`, `ALL`. Append only: the order is saved data and the icon sheet.
2. `crates/pal_core/src/items.rs`: one row, `ready: false`. **Start here**, its header lists the steps.
3. `crates/pal_sim/src/weapons.rs`: `GunStats`. `inventory.rs`: `footprint`, a list of the long guns.
4. `crates/pal_gear/src/guns/<gun>.rs` and its line in `guns/parts.rs`; paint in `crates/pal_gear/bake/<gun>.rs` and `bake/list.rs`; its sources in `crates/pal_bake/src/key.rs`.
5. `crates/pal_audio/src/guns.rs` (the kit), `sfx.rs` (names), `sfx_guns.rs` (sound). `crates/pal_fx/src/events.rs`: `muzzle` and the tracer.
6. `crates/pal_app/src/item_icons.rs`: `arms`. `crates/pal_app/src/feel.rs`: camera kick.
7. `ready: true` last. Tests in audio and effects fail while the gun still borrows.

Hidden: a gun that is missing in step 3 (`footprint`) or 6 still compiles and quietly looks or feels like another one.

### A vehicle: 11 files in 6 crates
1. `crates/pal_core/src/vehicle.rs`: variant, `ALL`, `name`, `seats`.
2. `crates/pal_vehicle/src/`: `models/<name>.rs`, its `Rig` in `models/mod.rs`, its `Spec` in `tune.rs`, `COUNT` and the place rules in `spawn.rs`.
3. `crates/pal_audio/src/vehicles.rs`, `sfx.rs`, `sfx_vehicle.rs`. `crates/pal_fx/src/vehicles.rs`. `crates/pal_ui/src/wheel.rs`. `crates/pal_app/src/connect/vehicle.rs`.

Hidden, and dangerous: lists of exactly three values stand in four of these files (`vehicle.rs` in pal_core, `spawn.rs`, `vehicles.rs` in pal_audio, `connect/vehicle.rs`). A fourth vehicle compiles there and **crashes the game** when it is used. The names also exist twice (`Stevedore` in pal_core, `Truck` in pal_app).

### A region: 5 files in 3 crates
1. `crates/pal_props/src/region_<key>.rs` (its own things) and two places in `crates/pal_props/src/lib.rs`.
2. `crates/pal_world/src/places/r_<key>.rs` (the layout) and four places in `places/mod.rs`: `mod`, `REGIONS`, `info`, `AREAS`.
3. A camera in `crates/pal_app/src/autorun.rs`. Lists: `tools/ownership.txt`, docs/REGIONS.md.

Hidden: the order in `REGIONS` decides who wins where two overlap, and the first named place is also the lobby.

### Something on the HUD: 4 files in 3 crates
1. `crates/pal_core/src/game.rs`: a field in `HudState`, and again in its hand-written `Default`.
2. `crates/pal_app/src/hud.rs` (`fill`) or the matching file in `crates/pal_app/src/connect/`.
3. `crates/pal_ui/src/hud.rs`, or better a file of its own next to `rack.rs`, called from `Ui::hud`. A sample in `crates/pal_ui/examples/screens.rs`.

Hidden: no list says which part of the screen is taken; positions are numbers inside the drawing code.

### A setting: 3 files in 3 crates (graphics: 5)
1. `crates/pal_core/src/game.rs`: `Settings`, its `Default`, and the name in the test list `every!` (forgetting it does not compile).
2. `crates/pal_input/src/prefs.rs`: one row in `ITEMS` with page, label, help and limits. The page draws itself.
3. Where it acts, usually `crates/pal_app/src/game.rs`. Graphics: also `crates/pal_core/src/quality.rs` and, while its effect is missing, `WAITS` in `crates/pal_app/src/connect/options.rs`.

This is how the other four should feel.

### Where else
| I look for | Go to |
|---|---|
| One tick of the match | `crates/pal_sim/src/lib.rs`, `Sim::step` |
| One rendered frame, start to end | `crates/pal_app/src/game.rs`, `Game::frame` |
| What the simulation tells the outside | `GameEvent` in `crates/pal_core/src/game.rs` |
| Which crate may know which | docs/ENGINEERING.md, "Architecture" |
| Why a bake runs again | `crates/pal_bake/src/key.rs` (models), `crates/pal_app/build.rs` (the rest), `cache_key` in `crates/pal_textures/src/lib.rs`, `seed` in `crates/pal_app/src/item_icons.rs` |
