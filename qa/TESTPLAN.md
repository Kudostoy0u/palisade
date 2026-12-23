# PALISADE test plan

Source of truth for numbers: docs/DESIGN.md. Criteria marked `*` are thresholds QA set because DESIGN gives none; owners may contest them.
"Tick" = 1/60 s. Results live in qa/REPORT.md, defects in qa/BUGS.md.

Method: **A** automated in `crates/pal_qa` (setup may write public Sim fields, all behaviour is then driven only by InputFrames),
**V** screenshot opened and critiqued, **P** measured from the running app, **M** needs a human at the keyboard/ears.

Run on the AWS build box, never on the laptop (docs/ORG.md "Where work runs"). One job at a time per lane:
`tools/remote.sh cargo test --release -p pal_qa -- --nocapture` (synthetic field, includes a short fuzz),
`tools/remote.sh cargo test --release -p pal_qa --test robust -- --ignored --nocapture` (long fuzz, 256 seeds x 15 min),
`tools/remote.sh cargo test --release -p pal_qa --features world --test matches -- --ignored --nocapture` (full matches; `--test roam` for walkers, placement),
`tools/remote.sh cargo run --release -p pal_qa --features world --bin balance -- 32` (AI match statistics).
Seeds run in parallel only on the box; anywhere else the harness forces one simulation at a time. Only pal_app playtests run locally, under the caps.
Box timings of ROB-04 and AI-01 are indicative; they and PRF-* are decided by the Director's quiet runs on the M4.

## Movement
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| MOV-01 | Run speed | 5.6 m/s +-2% steady | A |
| MOV-02 | Sprint | 7.8 +-2%, forward only* | A |
| MOV-03 | Crouch / backwards / ADS | 3.0; 0.9x; 0.75x, each +-3% | A |
| MOV-04 | Acceleration | 95% of run speed in <= 8 ticks (~0.10 s) | A |
| MOV-05 | Stop | < 5% speed in <= 7 ticks (~0.08 s) | A |
| MOV-06 | Jump apex | 1.35 m +-0.08, vertical velocity set on the press tick or the next | A |
| MOV-07 | Coyote / buffer | jump accepted 5 ticks after leaving a ledge, rejected at 12; press 6 ticks before landing fires, 12 before does not | A |
| MOV-08 | No bhop gain | 20 chained jumps never exceed sprint speed by > 3% | A |
| MOV-09 | Step-up / slope | climbs a 0.45 m step, not 0.8 m; walks a 45 deg slope, not 60 deg | A |
| MOV-10 | Fall damage | 0 from 9 m, > 0 from 14 m, monotonic with height | A |
| MOV-11 | Diagonal | no faster than straight (+1%) | A |
| MOV-12 | Walls | never penetrates > 0.05 m, slides along at > 50%* speed at 45 deg | A |
| MOV-13 | Air control | 180 deg reversal in air is possible and slower than on ground | A |

## Camera and aim
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| CAM-01 | Hip offsets | 4.5 m back, 0.72 right, 1.76 up, each +-0.1 m (Director accepted the new framing 23 Dec; was 3.4 / 0.62 / 1.62) | A |
| CAM-02 | ADS | 1.6 m back, FOV x0.78, 95% complete in <= 0.15 s | A |
| CAM-03 | Look latency | view angle changes in the same update, unsmoothed | A |
| CAM-04 | Collision | camera never behind a wall; pull-in in one frame, release eased over > 3 frames | A |
| CAM-05 | Crosshair truth | first still AR shot lands <= 0.06 deg from the picture centre on a surface at 2, 5, 20 and 100 m; hip and ADS, standing and crouched, in the open and with a wall at the right shoulder | A |
| CAM-06 | No clip | near plane never inside character or geometry in the playtest set | V |
| CAM-07 | No clipping, any distance | random play with the real rig in 1x1 builds, all doorways and all indoor loot spots: 0 frames with a wall between head and camera, near plane in geometry, or camera inside the drawn body | A |
| CAM-08 | Bots aim like players | `aim_angles` puts the player's crosshair within 5 cm of the target at 2 to 100 m, in the open and beside a wall | A |
| CAM-09 | Own body in a box | inside a closed 1x1: head and both shoulders in frame, not covered and not faded below 50 % at 16 yaws x pitch -0.4 to 0.2, in the middle and against walls, with and without build mode (Director) | A |

## Weapons
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| WPN-01 | AR | 30 dmg, 5.5/s, mag 30 (common) | A |
| WPN-02 | SMG | 17 dmg, 11/s, mag 30 | A |
| WPN-03 | Pistol | 24 dmg, 6/s | A |
| WPN-04 | Pump | 100 body at 3 m (Common), +3.5 % per rarity, each +-0.5 %; headshot below 200 at every rarity (Director's decision, replaces ~95) | A |
| WPN-05 | Tac shotgun | more pellet-DPS than pump, less per shot | A |
| WPN-06 | Sniper | >= 100 body, travels and drops | A |
| WPN-07 | Launcher | 100 +-10 direct splash, destroys wood builds in radius | A |
| WPN-08 | Grenade | bounces, explodes on fuse, hurts through no solid wall* | A |
| WPN-09 | First shot | exact when still; spread returns after moving | A |
| WPN-10 | Rate | measured shots/s within 3% of the table for all guns at 60 Hz | A |
| WPN-11 | Reload | magazine + reserve conserved; interrupted reload adds nothing; empty gun auto-reloads or dry-fires | A |
| WPN-12 | Rarity | damage non-decreasing, reload non-increasing with rarity | A |
| WPN-13 | TTK table | recorded per weapon x {5,15,30,60,100 m} x rarity vs 200 HP; no non-sniper TTK < 0.5 s* except shotguns < 8 m; AR beats SMG at 60 m, SMG beats AR at 5 m* | A |
| WPN-14 | No shoot-through | 0 damage across a full wall for every hitscan gun | A |
| WPN-15 | Pump consistency | at 5 m with aim error 0 to 3 deg, still and strafing: kills in 2, 3, 4+ shots recorded; exactly 2 with perfect aim, never 1; Common needs a third shot in 20 to 25 % of fights at 1 deg (ADS, still), and each rarity step needs it less often (Director) | A |
| WPN-16 | Tac against SMG | median TTK at 5, 8, 10, 15 m recorded with and without aim error; with every aim error the tac wins at least 50 % of fights at 5 m, and 40 to 65 %* at 8 m once aim is imperfect (Director: beat, then match); SMG ahead at 15 m* | A |

## Inventory
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| INV-01 | Pickup/drop/swap | item multiset (slots + pickups) conserved by drop, pickup and full-inventory swap | A |
| INV-02 | Stack limits | never exceeds the kind's cap; overflow stays in the world | A |
| INV-03 | Slots | select 0..5, wheel wraps, empty slot does not lock firing | A |
| INV-04 | Consumables | exact heal, caps 100/100, cancelled by switching without consuming | A |
| INV-05 | Death drop | everything carried appears as pickups once | A |

## Harvesting
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| HRV-01 | Yield | full destruction awards Harvest.yield_ +-10% (+crit bonus reported) | A |
| HRV-02 | Resource cap | never above cap (reported) and never negative | A |
| HRV-03 | Collider removal | destroyed object no longer blocks rays or walking | A |
| HRV-04 | Weak point | a hit on it counts 3x and only when aimed at: a 200 HP crate breaks in 2 swings instead of 4 (Combat, 23 Dec; was 2x) | A |

## Building and editing
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| BLD-01 | Latency | piece exists after the same step() as the press | A |
| BLD-02 | Cost / HP | 10 per piece; 150/300/450; spawns at 40-55%; full in 3.5/9/15 s +-10% | A |
| BLD-03 | Turbo | held place = a try every 0.05 s; 0 missed cells sprinting straight for 20 cells | A |
| BLD-04 | Ramp rush | sprint + ramp for 10 levels: no gaps, player never falls, >= 85%* of sprint plan speed | A |
| BLD-05 | Ramp + wall + floor rush | piece switching each tick group, 0 dropped presses in 10 levels | A |
| BLD-06 | 90-degree tower | ramp/wall/turn to 6 levels in <= 12 s*, player on top | A |
| BLD-07 | Box up | 4 walls + ramp or roof in <= 0.6 s* from press, player enclosed (rays in 8 directions blocked) | A |
| BLD-08 | Dropped inputs | 200 piece-key presses at 15/s: 100% produce the selected piece; affordable valid places = 100% | A |
| BLD-09 | Edit | wall window/door/half, floor, ramp, pyramid edits legal and walkable/shootable where open | A |
| BLD-10 | Edit then shoot | confirm to first Shot event <= 6 ticks* with a ready gun | A |
| BLD-11 | Double edit | two edits of different pieces in <= 1.0 s*, both applied | A |
| BLD-12 | Edit reset | resets to full, collider returns, no player trapped inside | A |
| BLD-13 | Support | removing the base collapses everything unsupported, in a cascade, and nothing supported | A |
| BLD-14 | Preview = result | placed key equals the preview key 100% | A |
| BLD-20 | One click, one piece | a click of 17 to 150 ms, standing still, places exactly one piece: every kind, 4 pitches, 3 headings, 4 ground heights in the build grid | A |

## Match flow
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| FLO-01 | Transport | crosses the island; jump works; nobody left aboard at the end | A |
| FLO-02 | Freefall | 28 m/s flat, 50 m/s dive, +-5% terminal | A |
| FLO-03 | Glider | auto-opens 70 +-5 m above ground, 7 m/s sink, 16 m/s forward, +-7%; closes on landing, no fall damage | A |
| FLO-04 | Loot | floor/chest/ammo at LootSpots; rarity share ordered Common > ... > Legendary | A |
| FLO-05 | Storm | 8 circles, first wait 60 s, each circle inside the last, dps non-decreasing 1 -> 10, wall moves continuously | A |
| FLO-06 | Storm damage | 1 Hz or continuous total = dps +-5%; 0 inside | A |
| FLO-07 | Victory | exactly one MatchWon; places are a permutation 1..N; Over reached | A |
| FLO-08 | Length | 14-20 min for 50 actors with real AI | A |
| FLO-09 | Determinism | same seed + inputs: identical state hash every 60 ticks, over 10 min | A |
| FLO-10 | Supply drop | spawns, lands on ground, opens once | A |
| FLO-11 | Loot works | every chest opens and every floor weapon or consumable can be picked up by a player standing beside it, island seeds 1 and 7, real props | A |

## AI
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| AI-01 | Budget | < 1.0 ms mean, < 3 ms* p99 for 49 bots | A |
| AI-02 | Behaviour | bots loot (>= 80%* armed 90 s after landing), harvest, build, edit, heal, rotate | A |
| AI-03 | Fairness | bot hit rate 10-40%* mid-range; no shots at unseen targets | A |
| AI-04 | Storm deaths | < 15%* of eliminations | A |
| AI-05 | Not stuck | no bot spends > 20 s* wanting to move but moving < 0.5 m | A |
| AI-06 | Pacing | alive curve: >= 60%* alive at 3 min, <= 10%* at 15 min | A |

## Robustness
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| ROB-01 | Fuzz | random inputs (incl. NaN-free extremes) for >= 60 simulated min: no panic, no NaN, no void, no slot/ammo/res underflow | A |
| ROB-02 | Bounds | actor never > 1 m below terrain, never outside the world | A |
| ROB-03 | Leaks | collider count returns to baseline after build/destroy x1000 | A |
| ROB-04 | Tick cost | Sim::step mean < 2 ms*, p99 < 5 ms* with 50 actors | A |

## Presentation
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| VIS-01 | Phase coverage | menu, settings, loading, courier, skydive, glide, land, loot, fight, build, edit, squall, map, inventory, defeat, victory each captured | V |
| VIS-02 | Readability | an enemy at 60 m is findable in < 1 s in the still; HUD text legible at 1:1 | V |
| VIS-03 | Geometry | 0 objects more than 5 cm above what they stand on (boats and docks over water excepted); 0 sunk or z-fighting objects in the set | A (floating), V |
| BAS-01 | Plants | 0 trees or bushes in crop fields, ploughed fields or on roads | A |
| BAS-02 | Road ends | every asphalt end meets asphalt, a bridge, an asphalt yard or a `road_fade` piece | A |
| BAS-03 | Tool in hand | pickaxe maul face within 73 degrees (cosine 0.3) of straight away from the chest idle, walking, running, sprinting, and within 90 at contact; real mesh 10 cm or more from head and legs in idle, walk, run, sprint, swing | A |
| BAS-04 | Drops and floor loot | at rest, footprints of 0 pairs overlap | A |
| VIS-04 | HUD | no overlap or cut-off at 2560x1664 and 1280x832 | V |
| VIS-05 | Originality | nothing breaks the DESIGN originality rules | V |
| VIS-06 | Motion | no foot slide, T-pose, or popping between consecutive captures | V |
| MEN-01 | Menus | every UiAction reachable and reversible; settings persist | V/M |
| AUD-01 | Audio | every GameEvent with a sound is audible and spatial | M |

## Performance
| ID | Requirement | Pass criterion | How |
|---|---|---|---|
| PRF-01 | Frame | <= 16.6 ms p95 sustained over 10 min at 2560x1664 | P |
| PRF-02 | GPU / CPU | GPU p95 <= 11 ms measured back to back (not at 60 Hz) / CPU <= 6 ms mean; missed frames < 0.5 % after 10 min | P |
| PRF-03 | Triangles | <= 3.5 M visible incl. shadows | P |
| PRF-04 | Startup | cached <= 5 s*, cold <= 40 s* | P |
| PRF-05 | Memory | RSS <= 3 GB*, growth < 5%* over a match | P |

## Cannot be covered by automation
Subjective feel with a real mouse, sound quality, input latency from hardware to photon, thermal throttling over long sessions, trackpad and
keyboard layouts. These need a person; QA states them as untested rather than passing them.

## Planned: vehicles and island features (docs/FEATURES.md)
Written before the crates exist. Numbers marked `*` are QA proposals; the owning leads may contest them until DESIGN sets them. Everything runs in the deterministic Sim through InputFrames.
Every feature also has to pass the common block. A feature that bots ignore, or that lacks its model, effect, sound or HUD prompt, is reported as not finished (FEATURES rule 2).

| ID | Area | Pass criteria | How |
|---|---|---|---|
| FEA-01 | Common: robustness | brawl fuzz 128 seeds x 20 min with the feature on the map: 0 panics, 0 invariant violations, replay identical | A |
| FEA-02 | Common: cost | sim step < 2 ms with all features active and 50 actors; final numbers on the M4 | P |
| FEA-03 | Common: data | new ItemKind, MoveMode, Owner and GameEvent values appended, old numeric values unchanged | A |
| FEA-04 | Common: bots | in 32 matches bots use each feature at least once per match on average*, and nobody gets stuck on it | A |
| FEA-05 | Common: complete | prompt, model, animation, effect and sound present in an in-engine capture | V |
| VEH-01 | Enter, leave, seats | each seat of truck, buggy and skiff fills once; leaving always ends in a free, reachable spot, also against a wall, on a slope, upside down and in water; full or wrecked vehicle refuses | A |
| VEH-02 | Driving | top speed, 0 to top, braking distance and turning circle within 5 % of DESIGN; stable at 60 Hz for 10 min of random steering | A |
| VEH-03 | Contact | never through terrain, walls or builds at top speed (8,000 random drives); rests still on slopes; a flipped vehicle can be righted | A |
| VEH-04 | Damage | impact damage rises with speed, none at walking pace*; passengers take fall and crash damage once; wreck explodes once and credits the right player | A |
| VEH-05 | Fuel | falls while driving only, stops at 0, never negative; refuelling conserves | A |
| VEH-06 | Shooting from seats | passengers shoot, driver does not*; crosshair truth as CAM-05 while moving; no hits on the own vehicle from inside | A |
| VEH-07 | Skiff | floats at water level, beaches without launching, cannot drive inland | A |
| VEH-08 | Builds and squall | ramming breaks builds by speed and material and support then collapses; squall damages occupants as on foot | A |
| VEH-09 | Camera | CAM-07 rules while driving through towns and under bridges | A |
| ZIP-01 | Cargo lines | grab from both ends and mid-line, ride both ways, jump off anywhere; no fall damage from the ride itself; never dropped inside geometry | A |
| ZIP-02 | Cargo lines | shoot while riding with crosshair truth; two riders in opposite directions do not lock; a build in the way dismounts safely | A |
| FUE-01 | Pump stops | refuel and spray work; explosion once per pump, chain reaches neighbours in a fixed order, cover blocks it as with grenades (WPN-08) | A |
| FUE-02 | Pump stops | burning ground ticks at a constant rate for its set time, credits the igniter, and ends | A |
| CHP-01 | Charge pools | shield rises only while in the pool, at the set rate, never above 100; no health gain unless DESIGN says so; drums break once | A |
| CHP-02 | Charge pools | nobody trapped in vats; shooting from a pool stays possible | A |
| FSH-01 | Fishing | cast, bite, reel and miss each end in a defined state; cancel by moving, damage or weapon swap; rod never lost or duplicated | A |
| FSH-02 | Fishing | catch rates over 100,000 casts* match the table within 2 %, ripples better than open water; catch goes to the inventory or the ground, never lost | A |
| FOD-01 | Food | each instantly gives its health or shield, respects the cap, is refused when full, disappears once; two players in the same tick: only one gets it | A |
| FIR-01 | Campfires (NEXT) | heals everyone in range at the set rate, needs its cost, burns out | A |
| BNC-01 | Bounce and updraft (NEXT) | repeatable height within 2 %; no fall damage after; glider reopens; never through a ceiling (see QA-006) | A |
| VND-01 | Barter machines and benches (NEXT) | price taken exactly once and goods given exactly once, also with a full inventory or when killed mid-trade | A |
