# Game feel specification
Owner: Game Feel lead (3C). This says what every frequent action must do on five channels and how fast. Numbers are targets; a lead who
disagrees changes the number here first, then the code. Row ids (`MOV-1`) are for bug reports and reviews.

Times are milliseconds after the simulation tick that causes the event. One tick or frame is 16.7 ms. "0" means the first picture drawn after
that tick. Camera numbers are at shake setting 100 %.

## Rules
1. **Answer at once.** Camera, animation, effect and sound start on frame 0. HUD starts by frame 2. Anticipation is only ever shown on the
   body; it never delays the gameplay result.
2. **The crosshair tells the truth.** Cosmetic camera motion is limited to moving along the view line, rolling about it, zooming, and small
   offsets that are re-aimed so the target stays centred. Only `Actor::recoil` moves aim, and the camera shows it exactly.
3. **Scale to importance.** Things that happen 10 times a second (shot, footstep, turbo-build) are small and dry. Things that happen a few
   times a match (elimination, supply drop) get the big answer. If everything shakes, nothing does.
4. **Fast in, slow out.** Attack 0-50 ms, settle 80-300 ms, one overshoot at most.
5. **Newest wins.** A new action interrupts the old one and blends over 60-100 ms. Nothing queues except the jump and fire buffers.
6. **Never the same twice.** Sounds heard more than once a second have at least 4 variations and +-4 % pitch. Effects vary in angle and size.
7. **Comfort.** Roll at most 1.5 degrees, camera push at most 0.12 m, zoom pulse at most 2 %, shake noise at or below 11 Hz. Other players'
   shots never move the camera. The shake setting (0-100 %) scales every cosmetic camera response including the landing dip; 0 turns them
   off. Recoil stays, because it is gameplay.
8. **Own actions are clear, danger is clearer.** Shots, hits, building and pickups: same sound, 4-6 dB louder and drier for the local player.
   Footsteps and landings are the opposite: the player's own are quieter than an enemy's at the same distance, always audible, and different by
   surface, because players must hear danger first (Director's decision).

Trauma: `shake = trauma^2`; trauma falls by 1.5 per second. Full shake is 1.4 degrees of roll and 3 cm of re-aimed offset.

## Movement
| Id | Action | Camera | Animation | Effect | Sound | HUD |
|---|---|---|---|---|---|---|
| MOV-1 | Sprint start | FOV +6 %, 95 % at 220. Camera trails up to 0.16 m, back in place by 350 | lean 8-12 deg forward in the first steps, settling to 15-18 deg at full sprint; stride matches ground speed (no foot slide over 3 cm) | dust puff at the push-off foot | first step within 100, sprint steps +4 dB | crosshair opens over 80 |
| MOV-2 | Sprint stop | FOV back at 220; camera catches up, at most 0.16 m closer | plant foot by 80, torso settles by 250 | small scuff | one heavier plant step | crosshair closes over 120 |
| MOV-3 | Strafe turn (left to right) | trails at most 0.09 m sideways | hips lead within 50, lean 5 deg into the turn | none | none | none |
| MOV-4 | Look | rotation exact on the same frame, no smoothing ever | chest and head follow at once; feet turn in place past 60 deg over 200 | none | cloth rustle on fast turns, -24 dB | none |
| MOV-5 | Jump | rises with the body, no bob, no shake | knees extend within 33, arms up by 100 | dust ring 0.4 m, life 250 | effort + cloth at 0, 3 variations | crosshair opens over 60 |
| MOV-6 | Land, under 2 m | dip 3 cm, lowest at 50, settled by 200 | knees bend 8 cm, lowest at 60, recovered by 200, movement not slowed | dust ring 0.5 m | landing step by surface | crosshair closes over 120 |
| MOV-7 | Land, 2-6 m | dip 3-7 cm, trauma 0-0.15 | knees bend 18 cm, recovered by 280 | ring 0.8 m + 4-6 chips by surface | heavier, low layer added | same |
| MOV-8 | Land, 6-10 m | dip 7-10 cm, trauma 0.15-0.35 | deep bend, one hand low, recovered by 400 | ring 1.2 m, chips, longer dust | thud + gear rattle | same |
| MOV-9 | Land, over 10 m (hurts) | dip 10-14 cm, trauma 0.35-0.6 | as MOV-8 with flinch | as MOV-8 | thud + hurt voice | damage response CMB-6 |
| MOV-10 | Crouch / stand | pivot drops 0.5 m, 95 % at 160, no overshoot | complete at 180 | none | cloth, quiet | crosshair tightens over 120 |
| MOV-11 | Ramp or stairs | vertical speed changes rounded over about 120, no lag on a steady slope | feet on the surface, body stays upright, short steps uphill | none | step surface follows the piece | none |
| MOV-12 | Slide on steep ground | none | arms out, feet skid | continuous dust and pebbles | looping scrape, pitch by speed | none |

### Swimming
Stroke timing comes from `MoveState::swim` and `pal_core::water`; animation, sound and splashes read the same phase, so hands and noise meet.

| Id | Action | Target |
|---|---|---|
| SWM-1 | Speed | near the shore 3.3 m/s, fast 4.5; deep water 2.4 / 3.3. Surges 10-15 % with each pull |
| SWM-2 | Stroke cycle | 2.60 s treading, 1.10 s swimming, 0.75 s fast; left hand enters at phase 0, right at 0.5 |
| SWM-3 | Start, stop | 80 % of the speed at 330; glides about 1.5 m after letting go |
| SWM-4 | Climbing out | a deck up to 1.3 m above the water, 600-730 after the jump |
| SWM-5 | Camera | at least 0.3 m above the surface: it comes closer along the view line, so the aim does not change |

### The camera on foot
At the hip 4.5 m back, 0.72 m right, 1.76 m up (1.24 crouched); aimed 1.7 m back from the same shoulder point, so aiming never moves the crosshair.
Under a low ceiling 3.5 m back. Why 4.5: the figure's share of the picture height, measured at 1600 x 1000 with the lower HUD starting at 893.

| | 3.4 m (old) | 5.0 m | **4.5 m** | 4.1 m |
|---|---|---|---|---|
| Standing | 53 %, feet hidden | 36 % | **40 %, feet at 879** | 44 %, feet touch the HUD |
| Sprinting | feet hidden | 32 % | **35 %** | 39 % |
| Crouched | 44 % | 30 % | **33 %** | 36 % |

With less than 1.6 m of room behind the player, the shoulder offset shrinks from 0.72 to 0.36 m so that the body stays in the picture in a 1x1. Shots start
from the same point, so they still go to the crosshair.

## Weapons
Recoil is gameplay (`GunStats::recoil`). Push, roll and zoom are cosmetic and return along a critically damped curve.

| Id | Weapon | Push back | Roll | Zoom pulse | 95 % settled | Weapon model kick | Muzzle effect | Sound character |
|---|---|---|---|---|---|---|---|---|
| WPN-1 | Ridgeline Carbine | 1.8 cm | 0.12 deg | 0.3 % | 150 | 4 cm back, 2 deg up | flash 40, light 60 | crack + short tail |
| WPN-2 | Sandpiper SMG | 1.0 cm | 0.07 deg | 0.15 % | 110 | 2 cm, 1 deg | flash 33 | tight tick, dry |
| WPN-3 | Tidemark Sidearm | 1.6 cm | 0.10 deg | 0.2 % | 150 | 3 cm, 5 deg | flash 33 | snap |
| WPN-4 | Rattlegate Scattergun | 4.5 cm | 0.35 deg | 0.8 % | 230 | 7 cm, 4 deg | wide flash 50, smoke 400 | bark + shell rattle |
| WPN-5 | Breakwater Pump | 8.5 cm | 0.70 deg | 1.4 % | 330 | 12 cm, 8 deg | wide flash 60, smoke 600 | boom + low end, then pump at 350 |
| WPN-6 | Longshore Bolt Rifle | 10 cm | 0.60 deg | 1.6 % | 380 | 12 cm, 7 deg | long flash 60, smoke ring | crack + echo by terrain |
| WPN-7 | Groundswell Launcher | 9 cm | 0.50 deg | 1.2 % | 380 | 10 cm, 5 deg | back-blast, smoke 900 | thump + whoosh |

Tracer: visible for at least 2 frames; first point at the muzzle, not at the camera. Shell casings leave within 33.

| Id | Action | Camera | Animation | Effect | Sound | HUD |
|---|---|---|---|---|---|---|
| WPN-8 | Aim in / out | 1.6 m back and gun zoom, 120 both ways, same curve | weapon at the shoulder by 120 | none | soft handling click | crosshair tightens over 120 |
| WPN-9 | Swap | none | old item down 80, new item up by its equip time | none | item-specific draw at 0 | slot grows 8 % over 80; name fades in 100, holds 1200 |
| WPN-10 | Reload | none | hand on the magazine by 100; in place at 85 % of the time | dropped magazine | 3 beats: out, in, bolt, on the matching pose | ring fills; ammo number ticks 120 at the end |
| WPN-11 | Dry fire | none | trigger pull 60 | none | dry click at 0 | ammo pulses coral 200 |

## Combat
| Id | Action | Camera | Animation | Effect | Sound | HUD |
|---|---|---|---|---|---|---|
| CMB-1 | Hit confirm, body | none | target flinches 120 | flecks at the hit point | short tick, frame 0, never culled | marker in 0, at 115 % size, gone by 180; damage number pops within 33, rises, gone by 700 |
| CMB-2 | Hit confirm, head | none | bigger flinch | brighter flecks | tick + higher ping | marker and number amber, 130 % |
| CMB-3 | Hit on shield | none | same | cyan sparks | glassy tick | number in shield colour |
| CMB-4 | Break an enemy shield | zoom in 0.6 % for 120 | stagger 200 | cyan shell bursts, 400 | crack + falling shards, over other hits | marker flashes cyan 150 |
| CMB-5 | Elimination | zoom in 1.2 %, back over 260 | target reacts at 0 | flare 600 | two-note sting, frame 0, ducks music 3 dB for 400 | marker 150 %, coral, 350; banner in 120, holds 2200; kill count rolls |
| CMB-6 | Damage taken | roll away from the source up to 0.8 deg, trauma 0.10-0.35 by damage | flinch from the source side, 150 | flecks or shield sparks | impact by shield/flesh, side of the attacker | bar drops at 0, ghost bar follows after 300; direction arc at 0, fades by 1200; edge tint |
| CMB-7 | Own shield breaks | push back 5 cm, trauma 0.60, zoom out 1.5 %, 300: clearly more than any harmless landing | stagger 200 | cyan shell bursts around the player | loud crack, ears dip 300 | shield bar shatters 250 |
| CMB-8 | Explosion | trauma 0.85 inside the radius, falling to 0 at six radii | knocked bodies tumble | flash 50, fireball 350, smoke 2500, debris | body + tail; delay by distance | none |
| CMB-9 | Harvest hit | push forward 1.5 cm, roll 0.15 deg, 140 | pick stops 50 on contact, then follows through | chips by surface, object shakes 180 | contact by surface, 5 variations | amount pops 80; stack number rolls |
| CMB-10 | Harvest weak point | push 2.5 cm, zoom in 0.4 % | same | brighter burst | rising note per hit in a row | marker moves within 1 frame, pulses |
| CMB-11 | Swing and miss | none | follow-through 250 | faint arc | whoosh at 60 | none |

| CMB-12 | You are knocked out | push back 4 cm, trauma 0.55, zoom out 1 %, 500, then the match ending takes over | falls away from the hit | as CMB-5 | see docs/MATCH_END.md | see docs/MATCH_END.md |
| CMB-13 | A tree falls nearby | push back up to 2.5 cm, zoom out 0.6 %, trauma up to 0.45, 0 beyond 14 m | none | hinge 0-900, dust at 900 | creak from 0, thud at 900 | none |

## Building
| Id | Action | Camera | Animation | Effect | Sound | HUD |
|---|---|---|---|---|---|---|
| BLD-1 | Enter build mode | 0.6 m further back, FOV +3 %, 95 % at 300 | plan in hand by 120 | hologram fades in 60 | paper + click | piece bar slides in 100 |
| BLD-2 | Place a piece | none, even at turbo rate | short hand sweep 120, does not interrupt running | piece visible at 0; assembles over its first 200; dust at the joint | knock by material, 5 variations, pitch falls slightly in a turbo run | count rolls down 100; slot dips 60 |
| BLD-3 | Build refused | none | none | hologram already red | dull tick, at most 4 a second | the missing number shakes 200, coral |
| BLD-4 | Edit select / confirm | none | hand points | tile lights within 1 frame | tile tick, rising per tile; confirm click | tiles ease 60 |
| BLD-5 | Piece damaged | none | none | cracks grow, flash 60 | chip by material | health bar on the piece |
| BLD-6 | Piece breaks nearby | trauma up to 0.18, 0 beyond 8 m | none | fragments by material, dust 900; collapse ripples 60-120 per piece | break by material, layered for a collapse | none |

## The match
| Id | Moment | Camera |
|---|---|---|
| SQL-1 | Squall is about to move | zoom out 0.8 %, trauma 0.20, 900 |
| END-1 | Last one standing | push in 2 cm, zoom in 1.5 %, 900, no shake |

## Items and the drop
| Id | Action | Camera | Animation | Effect | Sound | HUD |
|---|---|---|---|---|---|---|
| ITM-1 | Pickup | none | hand reach 150, does not interrupt running | item flies to the player 120, spark in rarity colour | rarity-pitched chime | slot pops 110 % over 120; count rolls |
| ITM-2 | Open a locker | none | crouch-reach, lid follows the hand | light seam flares, items arc out 450, land one after another | latch 0, lid 120, reveal chord by best rarity | hold ring 0-100 % |
| ITM-3 | Heal / charge done | none | arm drops | soft burst in health/shield colour | resolve note | bar fills over 250, not instantly |
| DRP-1 | Leave the Courier | FOV +4 %, trauma 0.15 | tumble to stable by 500 | wind streaks fade in 300 | door wind to open air 200 | altitude appears 120 |
| DRP-2 | Dive | FOV up to +16 % with speed | arms in by 300 | streaks by speed | wind pitch and level by speed | altitude |
| DRP-3 | Glider opens | trauma 0.25, zoom out 2 % settling over 500, camera rises onto its new frame in about 900 | jerk up at 0-100, hang by 300 | cloth unfolds 250, puff | crack of fabric + frame click | altitude |
| DRP-4 | Glider closes at landing | dip by speed as MOV-6 | step out of the landing, control at 0 | fabric folds 200 | fold + step | altitude fades 200 |

## Checking it
* Camera: `tools/remote.sh cargo run -p pal_move --example curves` plots every camera row to `shots/pal_move/feel/*.png`.
* Camera limits (rules 2 and 7) are asserted in `crates/pal_move/src/tests.rs`.
* Everything else: capture at 60 FPS in the app and step frame by frame. "Feels fine" is not a result.
