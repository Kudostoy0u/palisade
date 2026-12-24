# The island, region by region

Every part of the island is meant to be its own place. This is the plan; how much of it stands in the game differs from region to region.

## The test
Drop a player anywhere with the HUD off. From one still picture they name the region. Within 10 seconds of walking they find something worth walking to.

## Regions
Metres, x east, z south. The areas are guides: agree borders with your neighbour, and let regions blend over 40-80 m. The names in capitals exist already.

| Key | Region | Area (x; z) | What it is built on |
|---|---|---|---|
| `city` | The city: CARILLON grown into a real one | 0..340; -170..170 | the only skyline: 5-8 storey blocks, tram street, arcade, rooftop routes, a cinema, bank vault, department store, print works, station hall. Every interior different |
| `lantern` | LANTERNMOUTH, the lantern quarter | 380..720; -200..60 | the dense harbour quarter: gates, tiled sweeping roofs, stacked balconies, covered market lanes, tea house, courtyard garden, lantern strings, noodle bar, roof-to-roof planks. Drawn from real architecture with respect, no cliches, no invented or fake writing on signs: use pictograms |
| `farm` | BARROWMEAD, the grain country | -480..0; 360..950 | wheat and maize tall enough to hide in, sunflowers, orchards, hay lofts, scarecrows, wheelbarrows, carts, irrigation, mill, farm stand, pig yard, maze |
| `plain` | WINDSOCK FIELD, the wind plains | -950..-480; 130..620 | **the air base** (z 280..393, the one place that reads as military; no nation, badge or flag), south of z 400 the travelling fair, Windflower wheel and Cloth Hall; kite hill, poppy and lavender strips, wind pumps, broken aircraft |
| `rig` | SOUNDINGS, the salvage rig | 60 m round (-880, 615), in the sea | four ranging poles in deep water, moon pool, helipad, crane with a wreck on its rope. Planned |
| `high` | ZENITH and THE SLIPWAY heights | -950..-230; -950..120 | snow, frozen tarn, cable car, storm bunkers cut into the mountain, avalanche galleries, old fort ruins, hot spring, KERFWOOD's logging camps and tree houses |
| `north` | EMBERSIDE, SLUICEGATE, GRITSTONE, QUILLHAVEN | -230..540; -950..-200 | charcoal and kiln country, the great pit with its machines, dam works, a village drowned by the reservoir, abbey ruins in old woods, warm coloured lake town |
| `east` | MERIDIAN and the lagoon | 540..1000; -600..-200 and the ring around the lagoon to z 330 | dish array, listening bunkers, terraced cliffs, wreck of a freighter, palm lagoon with huts, tide pools, lighthouse, smugglers' cave mouths |
| `south` | COPPERLEAF, GLASSWORT, PORT BALLAST | 220..950; 230..900 | red-leaf town with covered bridges and cider press, glasshouse jungle, salt pans, container port with ship you can board |
| `water` | STILTMERE, the river and delta | -200..220; 170..950 | reed maze, stilt houses, floating market, sunken temple-like pump hall, ferry, river islands, mangrove-like roots, fishing weirs |

## What each region delivers
1. **One look:** 3 dominant colours, one plant, one roof or silhouette and one ground surface that no other region has.
2. **One wonder** seen from 300 m, and one working or changing thing (it opens, turns, falls, rings, drains).
3. **At least 12 discoveries**, no two alike: a room, a hideout, a bunker, a scene that tells what happened. At least 3 pay loot, at least 1 is hard to find.
4. **At least 8 props of its own**. A region made only of props that other regions use has failed.
5. **No dead ground:** nowhere on dry land is more than 35 m from something with a purpose (cover, prop scene, path, crop, wall, water, find). Open views are
   welcome where they are designed: a field of wheat is open but not empty.
6. **It plays:** cover every 15-20 m on the routes between places, two ways out of every room, high ground that can be contested, bots can walk it.
7. **Edges are finished:** no surface simply stops. A road fades: broken edge, gravel, wheel ruts, grass between them. Crops end in headland, ditch, hedge or fence with a gate.

## Rules of the ground
- The terrain is a height field: it cannot have holes. A bunker is a **cut**: a `pad_y` lower than the ground with walls, and a roof slab level with the turf on top. It works, and it is honest cover.
- Trees never stand in a ploughed or planted field, on a road or in a doorway.
- Everything you can walk into has colliders with real gaps; everything breakable has harvest data; loot stands on a floor.
- Budgets: up to 25 new meshes and about 1,800 placed objects a region, repeats instanced, LODs down to under 100 triangles for small things.
  Crops are grass-like instances with a cull distance, never solid geometry. No region may push the worst view over the frame budget: measure, then optimise, never thin it out.
- Original. No place, prop, sign or layout from another game or film.

## Files
| What | Where |
|---|---|
| Layout of a region | `crates/pal_world/src/places/r_<key>.rs`, `pub fn region(p: &mut Plan, seed: u64)` |
| Its own props | `crates/pal_props/src/region_<key>.rs`, mesh names `<key>/...` |
| Small roadside props for everywhere | `crates/pal_props/src/clutter_wayside.rs` |
| Rebuilt layouts and which of them the game uses | `NEW` and `NEW_ON` in `crates/pal_world/src/places/mod.rs` |

## Who has which ground
| Key | Exact ground (x; z) added to the table above |
|---|---|
| `city` | plus 0..380; 170..230 as the city's southern edge |
| `lantern` | plus 340..380; -200..60 as a blend with the city |
| `farm` | plus -480..-200; 120..360, the high fields |
| `plain` | plus -950..-480; 620..950, the south-west lagoon, sand bar and islets, without the 60 m round the rig |
| `high` | as listed; KERFWOOD and THE SLIPWAY are two further looks inside it, not more of the same mountain |
| `north` | as listed; the reservoir is yours, the river below the dam is not |
| `east` | plus 340..620; 60..230, the lagoon's west shore, and 720..1000; -200..330 |
| `south` | plus 220..950; 900..1000 |
| `water` | plus the gorge: the river from the dam (z -300) to the sea, 60 m each side, bridges included |

## Looks, so that no two regions meet in the middle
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

## Identity cards
**city** Look: rose brick, cream stone and verdigris mansards above one ruled line at +44 m; setts, tram rails, clipped trees. Wonder: the Four Stakes, a bell tower of four piers and one rail, the tram running through it.
Working: ring all four bells and the bank vault opens. Nobody else: a city that can be crossed at one height, where the hill climbs and the roofs do not.
**lantern** Look: cream walls, dark timber arcades, lifted sea-green roofs, wet slate, bamboo, camellia; persimmon only above 3 m. Wonder: a 36 m mast in a basin, twelve lines fanning to twelve roofs.
Working: light a house's lantern and it travels to the masthead. Nobody else: a town you navigate by looking up.
**farm** Look: gold crop, pale cut rings, turned earth, oxblood barns. Wonder: the great mill on the brow. Working: Old Patience, a driverless harvester, cuts the great field ring by ring; a sluice floods the Wash.
Nobody else: a hiding place that is being eaten.
**plain** Look: lavender, poppy, white canvas, mown turf with chalk lines. Wonder: the Windflower, a fair wheel driven by canvas sails. Working: wheel brake, carousel, windsocks.
Nobody else: ground with a grain. Downwind you see lawn, upwind rows of walls.
**high** Look: blue-white snow, ink timber, coral poles. Wonder: two coral cabins over the crest. Working: cable car, storm doors, sluice. Nobody else: weather as architecture; every bunker is a covered stair uphill.
**north** Look: charcoal, kiln orange, birch white, cinder, numbered bricks. Wonder: the Stay-Lit, a bottle kiln tower burning in the reservoir. Working: the dam's gates uncover a street. Nobody else: one village twice, dry and drowned.
**east** Look: pale limestone, turquoise, shell pink, palm, agave, white domes. Wonders: a great dish aimed down at the sea; a freighter you walk through. Working: the dish turns and opens its vault.
Nobody else: a mystery solved by sightlines alone.
**south** Look: copper red, then glass green, then salt white, then all three on the ship. Wonder: the *Fair Measure*, aground at her own berth. Working: crane, ramp, cider press. Nobody else: the Long Barrel, a pipe you fight along from wood to ship.
**water** Look: silver timber, reed green, dusk-blue cloth, thatch, black mud. Wonder: the pump hall, five great wheels half under water. Working: rope ferry, weir baskets. Nobody else: the Low Road, a street a hand under the river.
**kerf** Look: larch gold, fresh-sawn cream, tar black. Wonder: the ribs of an unfinished hull with a log-shaped gap in the keel. Working: saw line, launch.
Nobody else: a forest you read as a calendar; each stand is one age, and each age is another fight.
**quill** Look: limewash, orange pantiles, glazed door surrounds; in the pit pale cut stone and amber machines. Wonder: the Promise, the bare birch outline of the drowned kiln tower, still unbuilt. Working: the Balance, two counterweighted wagons.
Nobody else: a town still being delivered; whatever wears the wrong house number leads to a find.
