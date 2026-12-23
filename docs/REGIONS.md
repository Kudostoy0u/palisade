# REGIONS: every part of the island is its own place (Director, 23 Dec 16:45)

The owner, looking at Barrowmead from the air: "that farmland looks like it has trees in it, the place looks depressingly empty, the road abruptly ends
into paved dirt without smooth transition, no wheelbarrows or any fun things in those large swaths of green nothingness." And: "I want the map looking unique
in every region, every part of the map should feel distinct ... loaded with things to discover." Picture: `shots/effectiveness/owner_1642_empty_farm.webp`.

## The test
Drop a player anywhere with the HUD off. From one still picture they name the region. Within 10 seconds of walking they find something worth walking to.

## Regions
Metres, x east, z south. The areas are guides: agree borders with your neighbour, and let regions blend over 40-80 m. The names in capitals exist already.

| Key | Region | Area (x; z) | Identity to build on (add your own ideas, these are a floor, not a list to tick) |
|---|---|---|---|
| `city` | The city: CARILLON grown into a real one | 0..340; -170..170 | the only skyline: 5-8 storey blocks, tram street, arcade, rooftop routes, a cinema, bank vault, department store, print works, station hall. Every interior different |
| `lantern` | LANTERNMOUTH, the lantern quarter | 380..720; -200..60 | the dense harbour quarter the owner called "a chinatown style thing": gates, tiled sweeping roofs, stacked balconies, covered market lanes, tea house, courtyard garden, lantern strings, noodle bar, roof-to-roof planks. Drawn from real architecture with respect, no cliches, no invented or fake writing on signs: use pictograms |
| `farm` | BARROWMEAD, the grain country | -480..0; 360..950 | wheat and maize tall enough to hide in, sunflowers, orchards, hay lofts, scarecrows, wheelbarrows, carts, irrigation, mill, farm stand, pig yard, maze |
| `plain` | WINDSOCK FIELD, the wind plains | -950..-480; 130..620 | airfield, broken aircraft, a travelling fair left standing, kite hill, poppy and lavender strips, wind pumps, balloon |
| `high` | ZENITH and THE SLIPWAY heights | -950..-230; -950..120 | snow, frozen tarn, cable car, storm bunkers cut into the mountain, avalanche galleries, old fort ruins, hot spring, KERFWOOD's logging camps and tree houses |
| `north` | EMBERSIDE, SLUICEGATE, GRITSTONE, QUILLHAVEN | -230..540; -950..-200 | charcoal and kiln country, the great pit with its machines, dam works, a village drowned by the reservoir, abbey ruins in old woods, warm coloured lake town |
| `east` | MERIDIAN and the lagoon | 540..1000; -600..-200 and the ring around the lagoon to z 330 | dish array, listening bunkers, terraced cliffs, wreck of a freighter, palm lagoon with huts, tide pools, lighthouse, smugglers' cave mouths |
| `south` | COPPERLEAF, GLASSWORT, PORT BALLAST | 220..950; 230..900 | red-leaf town with covered bridges and cider press, glasshouse jungle, salt pans, container port with ship you can board |
| `water` | STILTMERE, the river and delta | -200..220; 170..950 | reed maze, stilt houses, floating market, sunken temple-like pump hall, ferry, river islands, mangrove-like roots, fishing weirs |

## What each region delivers
1. **One look:** 3 dominant colours, one plant, one roof or silhouette and one ground surface that no other region has. Write them down first and post them here, below.
2. **One wonder** seen from 300 m, and one working or changing thing (it opens, turns, falls, rings, drains).
3. **At least 12 discoveries**, no two alike: a room, a hideout, a bunker, a scene that tells what happened. At least 3 pay loot, at least 1 is hard to find.
4. **At least 8 props of its own**, modelled to the bar in docs/POLISH.md. A region made only of props that other regions use has failed.
5. **No dead ground:** nowhere on dry land is more than 35 m from something with a purpose (cover, prop scene, path, crop, wall, water, find). Open views are
   welcome where they are designed: a field of wheat is open but not empty.
6. **It plays:** cover every 15-20 m on the routes between places, two ways out of every room, high ground that can be contested, bots can walk it.
7. **Edges are finished:** no surface simply stops. A road fades: broken edge, gravel, wheel ruts, grass between them. Crops end in headland, ditch, hedge or fence with a gate.

## Rules of the ground
- The terrain is a height field: it cannot have holes. A bunker is a **cut**: a `pad_y` lower than the ground with walls, and a roof slab level with the turf on top. It works, and it is honest cover.
- Trees never stand in a ploughed or planted field, on a road or in a doorway.
- Everything you can walk into has colliders with real gaps; everything breakable has harvest data; loot stands on a floor.
- Budgets: up to 25 new meshes and about 1,800 placed objects a region, meshes within CLAUDE.md, repeats instanced, LODs down to under 100 triangles for small things.
  Crops are grass-like instances with a cull distance, never solid geometry. No region may push the worst view over the frame budget: measure, then optimise, never thin it out.
- Original. No place, prop, sign or layout from another game or film.

## Files (nobody edits another region's file)
| What | Where |
|---|---|
| Layout of your region | `crates/pal_world/src/places/r_<key>.rs`, `pub fn region(p: &mut Plan, seed: u64)` |
| Your own props | `crates/pal_props/src/region_<key>.rs`, mesh names `<key>/...` |
| Hooks, terrain, biomes, roads, vegetation, crops in the ground and on the map, existing place functions | World lead. A designer who wants to rebuild an existing place agrees it with World, who then hands that function over |
| Small roadside props everybody may use (wheelbarrow, cart, scarecrow, well, stile, milestone, beehives, ...) | Props lead, `clutter_wayside.rs` |
| New wall and roof styles for the building kit | Architecture, on request with a palette and a sketch |

Previews are drawn on the build box. The Mac has one GPU slot for the whole studio: take it for a finished layout, not for every try.
World merges, runs the island tests and films one flight over all regions a day.

## Who has which ground (Island director, 23 Dec). Together these cover every dry metre; your ground includes the land between the places
| Key | Exact ground (x; z) added to the table above |
|---|---|
| `city` | plus 0..380; 170..230 as the city's southern edge |
| `lantern` | plus 340..380; -200..60 as a blend with the city |
| `farm` | plus -480..-200; 120..360, the high fields |
| `plain` | plus -950..-480; 620..950, the south-west lagoon, sand bar and islets |
| `high` | as listed; KERFWOOD and THE SLIPWAY are two further looks inside it, not more of the same mountain |
| `north` | as listed; the reservoir is yours, the river below the dam is not |
| `east` | plus 340..620; 60..230, the lagoon's west shore, and 720..1000; -200..330 |
| `south` | plus 220..950; 900..1000 |
| `water` | plus the gorge: the river from the dam (z -300) to the sea, 60 m each side, bridges included |

## Reserved, so that no two regions meet in the middle (change yours by asking, not by drifting)
| Key | Dominant colours | Plant | Roof or silhouette | Ground | Wonder, seen from 300 m | Working thing |
|---|---|---|---|---|---|---|
| `city` | rose brick, cream stone, verdigris | clipped street trees in iron grates | tall mansards, water tanks, fire stairs | granite setts with tram rails | the bell tower over the roofs | the bells; the vault |
| `lantern` | persimmon, glazed sea-green tile, dark timber | potted bamboo and camellia | stacked roofs with lifted eaves | wet dark slate slabs | the lantern mast at the harbour | drawbridge planks, lanterns that light |
| `farm` | wheat gold, oxblood, turned earth | sunflower | gambrel barns, silos, mill sails | furrow, straw, cart ruts | the great mill | sluice that floods a field, hay hoist |
| `plain` | lavender, poppy, white canvas | lavender | striped canvas, hangar arches | short mown turf with chalk lines | the fair's big wheel | carousel, windsocks, wind pumps |
| `high` | snow blue-white, ink, coral poles | snow pine, larch at Kerfwood | snow-laden steep roofs, galleries | packed snow, ice, sawdust below | cable car across the peak | cable car, storm doors, log flume |
| `north` | charcoal, kiln orange, birch white | silver birch and heather | bottle kilns, chimneys | cinder, ash, cut stone benches | the drowned tower in the reservoir | the dam's gates change the water |
| `east` | pale limestone, turquoise, shell pink | palm and agave | white domes and dishes | bleached shell sand, limestone pavement | the broken freighter, the great dish | the dish turns |
| `south` | copper red, glass green, salt white | red maple; glasswort on the pans | glass vaults, covered bridges, stacked boxes | red leaf litter, salt crust | the ship at the quay | crane, cider press, ship's ramp |
| `water` | silver timber, reed green, dusk blue | giant reed, stilt roots | reed thatch on stilts | boardwalk, black mud, lily water | the pump hall, half sunk | rope ferry, weirs |

## Brief for every designer
**Why:** the owner wants every region distinct, dense and full of things to find, at the standard of a big studio. Their words are at the top of this page and at the end of docs/OWNER.md.
**Read, in this order:** CLAUDE.md; this page; docs/POLISH.md (the bar); docs/ART_BIBLE.md; then crates/pal_world/src/ `plan.rs` (`Plan`, `Site`), `building.rs` (`Bld`, a 5 x 5 x 4 m kit),
`place.rs`, `out.rs`, `dress.rs`, `pois.rs` and the function of your places today; then crates/pal_props/src/ `clutter.rs` (contract of a `Prop`), `clutter_util.rs` (the `K` pen), `clutter_yard.rs` (examples).
**Look at:** shots/effectiveness/owner_1642_empty_farm.webp (convert with sips into your scratchpad) and shots/qa/match/19_map.png.
**Facts that save time**
- Works now: `region(p, seed)`, `info(name)` (harvest, surface, solid), `PROPS` in region_<key>.rs, `Bld.bare()` (no automatic furniture or loot), `Y::Floor(n)` (a prop on storey n).
- Types exist, effect follows (World is wiring them; check the source): `p.claim(key, lo, hi, wild)`, `p.crops` (`CropField`: convex polygon, kind, height, row yaw, gaps), `p.looks` (ground tint, grass density).
- Your stub calls the old place functions. Replace a call by your own code when you rebuild that place. Two buildings on one spot intersect, and the later pad wins: agree borders.
- Coming: examples/region.rs (previews into shots/regions/<key>/). New surfaces from Materials: RutTrack, EdgeAsphalt, Stubble, Setts, SlateSlab, LeafLitter, WetMud, SaltCrust, Cinder, Ice, ShellPavement. Until then use the nearest existing one.
- There are no placed lights yet: lamps must read as lit through an emissive material. Bot navigation keeps 8 floor levels per spot.
- Kit styles: suburb, brick, barn, modern, industrial, cabin. A new style comes from Architecture through the Island director: palette, list of parts with sizes, a sketch in words.
- Doors and searchable furniture: crates/pal_living. Zip lines, fuel, charge pools, fishing, food: crates/pal_sandbox. Swimming and drivable vehicles are not finished: do not depend on them.
- Moving things are built with the Living World lead. Describe pivot or path, states, trigger, and what happens to somebody in the way. They must look right standing still.
- Shared roadside props (wheelbarrow, hand cart, scarecrow, well, stile, milestone, beehives, milk churns, trough, log pile, washing line, bicycle) come from the Props lead. Use them, but do not count them as yours.
**Design stage:** idea before geometry, no region code. You may measure heights and slopes with the examples in crates/pal_world/examples (`probe`, `terrain_shots`, `shots`).
**Later stages:** props, layout, interiors, then three rounds on pictures you have opened yourself. Every stage ends with a report to the Island director, who judges in the engine.

## Before you build: one page to the Island director, and wait for the answer
1. Identity card, four lines. 2. The list of 12+ discoveries: name, what you see, what it means, what it pays, how you get in and the second way out.
3. A top-down plan in world coordinates (a table is fine): roads, buildings, crops, cover lines, height, loot, the wonder. 4. Your 8+ props with triangles.
5. The three pictures you will be judged by: camera position, direction and what is in them.

## Designer's rules of work
- Build by lane: `PAL_LANE=reg_<key> tools/remote.sh cargo ...`. One job at a time. Never cargo on this Mac, never start or stop the box. No subagents.
- Pictures go to `shots/regions/<key>/`. Preview on the box as often as you like; the Mac's GPU slot is the Island director's to give.
- Wishes for hooks go to the Island director, not to World. Meanwhile, work on what needs no hook: props first.
- Three rounds of "ten worst things, fix five" per picture. A player's eye height first, the bird's eye second.
- Other people compile your file too: never leave it broken for longer than one edit.

## Identity cards (each designer adds four lines, nothing more)
