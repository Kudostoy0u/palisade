# PALISADE feature list (Director; owner's decisions of 23 Dec override docs/ADVISOR.md section E)
The owner wants the full breadth of the genre, not a slim version. Players' needs are the genre's; every name, model, sound, sign and mark is ours.
Status: HAVE (works in the simulation) | BUILD (staffed now) | NEXT (after the first full match runs) | IDEA (Advisor details it first)

| Feature | In our world | Status | Owner |
|---|---|---|---|
| Lockers, ammo boxes, supply crates by chute | salvage lockers, ammo tins, Courier drops | HAVE, polish: lid motion, staggered loot | Combat, Game feel |
| Drivable vehicles | flatbed truck, light buggy, skiff (boat); 2-4 seats, fuel, damage, wreck | BUILD | Vehicles (pal_vehicle) |
| Ziplines | cargo lines between towers, cliffs and cranes; ride both ways, shoot, jump off | BUILD | World systems (pal_sandbox) |
| Fuel stations that explode | pump stops: refuel, spray, chain explosions, burning ground | BUILD | World systems |
| Water that restores shield | charge pools at the Glasswort brine works: glowing vats and spill pools, drums to break | BUILD | World systems |
| Fishing | rod from racks and lockers; ripples mark good spots; fish heal or give a short effect; can hook items | BUILD | World systems |
| Food on the ground | apples under orchard trees, coastal berries, mushrooms, cabbages at farms: small instant health or shield | BUILD | World systems, Nature |
| Campfires | driftwood fires, heal those nearby | NEXT | World systems |
| Bounce, launch and updraft | tarpaulin trampolines, blowhole updrafts that reopen the glider | NEXT | World systems |
| Vending and upgrade benches | barter machines paid with materials | NEXT | Combat |
| Practice yard, Survey Log, controller, settings | see docs/POLISH.md | BUILD/NEXT | Progression, Input |
| Match endings: elimination camera, live spectating, recap, rank-up, unlocks, survey chart | docs/MATCH_END.md | BUILD | Match endings |
| Doors | swing, burst open at a sprint, shot apart; bots use them and leave them open | BUILD | Living world (pal_living) |
| Small searchable things | tool bags, cool boxes, fridges, tills | BUILD | Living world |
| Furniture that breaks its own way | crockery, chairs, shelves, screens | BUILD | Living world |
| Trees that lean, crack and fall | visual fall, clears the way, no crush damage | BUILD | Living world |
| Gulls, crabs, fish, moths that react | flocks lift when a player nears: also a tactical hint | BUILD, after the four above | Living world |
| Marking places, items, rivals | one key | NEXT | UI, Combat |
| Courier's pick, bonded locker, strongbox, first-aid cabinet | special loot, once or twice per match | NEXT | Combat |
| Thirty small unnamed sites; ladders on towers | see World's site list | NEXT | World |
| Kedge line (grapple), buried survey caches | the two story-makers chosen first | NEXT | World systems |
| More guns: transit rifle, signal revolver; gust charge; sail-spring | after the hero gate | NEXT | Gear, Combat |
| Moving back pieces, wraps, pick and canopy families | after the hero gate | NEXT | Gear, Cloth |
| Everything else in the genre | full catalogue with cost, value and our version | IDEA | Advisor |

## Rules for every feature
1. Runs in the deterministic simulation through InputFrame and GameEvent, so bots use it too. A feature bots ignore is not finished.
2. Complete or absent: rules, model, animation, effect, sound, HUD prompt, bot use, tests, tuning, in-engine capture. No half-features on the island.
3. New ItemKind, MoveMode, Owner and GameEvent values are appended at the end, announced to all users, never reordered.
4. Budgets still hold: simulation step < 2 ms with everything active, 60 FPS on the M4.
5. Built and tested in its own crate now; switched on in the app one at a time once a full match runs from drop to winner.
