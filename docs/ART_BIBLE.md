# PALISADE art bible

Use with DESIGN.md. If they disagree, DESIGN.md wins on names, budgets and engineering; this file wins on look. Hex values are sRGB, final
on-screen albedo in neutral light (vertex tint x texture mean), +-6 per channel. "Must" = the review fails without it.

## 1. The idea in one line
**A sunny archipelago that was measured, numbered, painted and then left to the tide.** Everything man-made was once surveyed, so everything carries a
mark. Things are repaired, not ruined. Mood: first fine morning after a storm. Never grim, never zany, never military.

### Five signatures (every screenshot must show at least three)
1. **One clipped corner.** Man-made rectangles lose exactly ONE corner at 45 deg (18-25 % of the short side): HUD panels, signs, patches, lids, receivers.
   One, not two or four. On mirrored pairs it is the upper outer corner.
2. **Ranging band.** Coral / cream / ink bands in unequal lengths **3:1:1**, from surveyors' poles. On poles, barrels, straps, masts, bollards.
   Never equal stripes, never diagonal hazard stripes, never red-white candy stripes.
3. **Datum line.** Buildings within 6 m of sea level have a painted band 0.12 m high at 1.10 m with a stencilled level ("+4.2") and darker, slightly bleached
   paint below it. Inland buildings carry only the lot plate.
4. **Lot plate.** A coral 0.42 x 0.28 m enamel plate, one clipped corner, cream letter + number ("K 114") to the right of each front door.
5. **The Palisade mark.** Four upright stakes of heights 5:7:4:6, tops cut at alternating 45 deg, crossed by one rail at 40 % height. Flat, single colour.
   Never three stakes (reads as a sportswear mark), never a shield, crown, skull, star or letter.

## 2. Shape language
* **Family shape: the stout wedge.** Objects are ~10-15 % thicker than real, taper 4-8 % upward, and lean on one dominant diagonal. Heavy low, light high.
* Rhythm 70/25/5: one big mass, a few medium forms, tight detail clusters at joints and handles only. Leave calm painted areas.
* Straight runs meet a single large radius. Avoid all-over inflated roundness (toy) and all-over chamfers (sci-fi).
* Nothing perfectly parallel in wood, stone or cloth: 1-3 deg of lean, 2-4 % size variation. Metal and glass stay true.
* Nature is **wind-combed**: crowns, grass and bushes lean ~6-10 deg toward +X (prevailing wind from the west). A strong, cheap identity cue.
* Silhouette test: black fill at 64 px tall must identify the asset and its front.

### Bevels
| Size of object | Bevel | Segments |
|---|---|---|
| Weapon / hand prop | 2-4 mm | 2 on silhouette edges, else 1 |
| Furniture, crates | 10-18 mm | 1-2 |
| Doors, trim, vehicles | 15-40 mm | 2 |
| House corners, build pieces | 40-70 mm | 1-2 |
| Rock planes | 60-250 mm, irregular | 1 |

## 3. Material rules
* **Painted, then handled.** Base colour -> broad value drift (+-6 %, 0.5-2 m) -> 1 layer of brushed directional marks -> edge wear -> stain. Stop there.
* Edge wear lives on **convex edges people or tides touch**, covers <= 12 % of edge length, 3-8 mm wide (weapons 0.5-1.5 mm), broken into dashes.
  It is a lighter tint of the same paint first (+18 % value), undercoat second (cream #E9DDC3), bare metal last and only at grips/latches.
* No photo noise, no uniform speckle, no scratches over flat areas, no rust drips longer than 0.3 m. Rust hue #A9552F, never brown-black.
* AO tints to violet-blue (#3B3F5C), never black. Darkest albedo #1B2233, brightest #F4EEDF. No pure black, white or 100 % saturated primaries.
* Roughness: cloth .85-.95, paint .55-.65, enamel .30, worn metal .40, polymer .60, glass .08, wet band .25, skin .55.
* Texel scale: a brick, plank or stitch must be readable from the gameplay camera (3.4 m). If it vanishes, enlarge it 1.5x; do not add contrast.

| Material | Light | Base | Shade |
|---|---|---|---|
| Cream paint | #F4EBD3 | #E9DDC3 | #C2B49D |
| Coral enamel | #FF8A68 | #EE6345 | #B8432F |
| Ink navy | #3D4F73 | #26345A | #1B2440 |
| Sea-teal paint | #4FBDB4 | #2B9A98 | #1B6C75 |
| Amber/brass | #F5C15C | #D9993A | #9A6427 |
| Weathered timber | #C9A67A | #A67F54 | #6E5242 |
| Zinc / bare plate | #B9C4C6 | #8D9BA3 | #5D6877 |

## 4. World palette
Saturation ladder: terrain 35-50 %, props 45-60 %, players and loot 60-80 %. A player must beat the ground behind by >= 20 L* or 40 deg of hue.

| Biome | Ground | Secondary | Foliage lit / shade | Rock / accent |
|---|---|---|---|---|
| Home meadows | #7BB040 | meadow #C2B25A | #8DBB45 / #3F7340 | #8E8791 / poppy #E8604C |
| Broadleaf wood | #669B3A | leaf litter #9A7A48 | #76A83E / #2F6240 | #857E8B / maple #E08A34 |
| Pine upland | #5F8F4E | needle bed #8A6B4A | #4C8A5E / #21504C | #7F7F92 / lichen #B9C06A |
| Dunes and palms | #E3C98F | wet sand #B89A6C | #7DB04A / #3E7A4A | #C2A183 / shell #F6D9C4 |
| Snowfield | #E9F1F6 | shade #A9C4E2 | #4E8478 / #274F5C | #777C96 / coral marker poles |
| Farmland | #8A5C3C | stubble #D8B65C | #A9B24A / #66783A | - / barn oxblood #A8443A |

Water #1FA3A8 shallow -> #0E5F86 deep; foam #F2F7EE; 1.5 m of pale turquoise #6FD0C0 along sand. Paths are paler than grass (#CDAE7E), never mid-brown.

### Kinds of place (dominant 60 / secondary 30 / accent 10; roof). World lead picks the names; each place owns one accent found nowhere else nearby.
| Kind | 60 | 30 | 10 | Roof | Tell-tale landmark or detail |
|---|---|---|---|---|---|
| Hillside homes (suburb) | cream #EFE3C8 | dusty blue #7FA3BD, peach #EFB08C, mint #A9CDB0 | coral doors #EE6345 | slate-violet #5C5A78 | tide-gauge weathervanes, washing lines |
| Old quayside town (brick) | rose brick #B8674F | cream stone #E1D2B4 | teal shopfronts #2B9A98 | terracotta #C4623F | clock tower whose dial is a tide clock |
| Farm (barn) | oxblood #A8443A | straw #E3BE63 | cream trim #F4EBD3 | zinc #9AA8AD | windpump with clipped vanes |
| Survey HQ (modern) | warm white #F1ECE0 | timber #B58657 | amber #F0A93C | flat, planted | the surveyor statue, radio mast |
| Cannery & works (industrial) | sea-teal #4C9C9B | concrete #B9B2A6 | coral pipes #EE6345 | corrugated cream | 3 unequal chimneys with ranging bands |
| Container port | mixed: teal, mustard #D8A038, plum #7C4A6B, cream | asphalt #55565E | crane coral #E8593C | - | crane; containers numbered in 1 m stencils |
| Forest cabins (cabin) | honey log #B07A45 | moss stone #7E8472 | mustard cloth #E0A83A | shingle #6D5A52 | orange canvas trail flags |
| Snow station | off-white #E8EEF0 | navy #2F4168 | coral #EE6345 | zinc under snow | coral marker poles every 25 m |
| Lighthouse point | cream #F4EBD3 | ink #26345A | amber lamp #FFC861 | ink | ranging bands 3:1:1, never a red spiral |
| Quarry | rock #A79CA0 | dust #D9C6A6 | amber #F0A93C | corrugated | numbered bench levels painted on the cut faces |

A street uses at most 4 wall colours; adjacent houses never repeat; trim is always cream or ink.

## 5. Light and atmosphere
* Sun #FFF0D0, elevation 38-42 deg, azimuth ~35 deg off the main vista so faces show a lit and a shaded side. Sun : sky-fill = 3.2 : 1 (illuminance).
* Shadow colour on neutral grey reads #6D7C9B: cool, clearly coloured, >= 28 % of lit luminance. Any shadow under 15 % on screen is a bug, except interiors.
* Bounce: ground tint into downward normals at 0.25 strength. Foliage transmits #C6D84A, backlit x1.4.
* Mid-grey exposure target: sunlit grass L* 62-68, sunlit cream wall 88-92, sky zenith 58-62. Filmic toe light; no crushed blacks, no global bloom veil.
* Haze: none before 60 m; 12 % at 200 m; 35 % at 500 m; 60 % at 1000 m; tint #BFE0F2, warmed to #F3E3C4 within 25 deg of the sun. Distance also loses contrast.
* Clouds: long wind-combed bands with flat bases plus 2-3 tall heaps, lit #FFF6E4, shaded #A9BEDB. Soft cloud shadows on terrain (15 % dimmer, 200-400 m, 6 m/s).
* AO: contact darkening is visible under every object within 40 m. Nothing may float. Interiors: warm bounce, min L* 28, one amber practical per room.
* Bloom only on emissive > 1.0: locker seams, charge cells, muzzle, Squall arcs.

### The Squall
Slate wall #4A5670 -> #2C344C with coral lightning veins #FF6B4A and a cream hot core. Base is torn, fast rain-shelf; top leans inward. Inside: desaturate 35 %,
slate tint, sideways rain, coral flicker. **Never purple, violet or magenta** - that is another game's storm.

## 6. People: salvagers and surveyors
Practical, colourful workwear with evidence of a trade. Heads ~1/7 of height, hands and boots +12 %, strong calf/forearm taper, planted stance. Realistic
range of ages, builds, skin and hair; asymmetrical brows, defined noses. No identical-face syndrome, no vacant smiles, no glamour poses.
**The back is the hero view.** At 3.4 m the player sees it 95 % of the time. Each outfit must have: one large back shape breaking the shoulder line, one accent
block between the shoulder blades, one moving element (Back1-3), a value break at the belt, and no green as a main colour.
Also: 3-4 colours at 60/25/12/3; the Palisade mark once, <= 7 cm; no fur collars, capes to the floor, face-hiding hoods with scarf masks, or helmets with visors.
**Capes and layers:** allowed when asymmetric or short (hem at mid-thigh or higher) and in trade materials: waxed canvas, tarpaulin, net, leather. Never two of these together: raised hood, full cape below the knee, metal plate on
shoulder or arm, skirted tunic with border trim, green or steel as main colour, mask. That combination is a famous villain's. Folds 5-8 broad ones, edge 10-15 mm; figures in docs/ART_REVIEW.md.

| # | Name and trade | Silhouette | Colours | Back view |
|---|---|---|---|---|
| 0 | **Datum** - survey chief | Short boxy field coat under an asymmetric survey cape (left shoulder, hem at mid-thigh, one 45° corner), breeches, tall gaiters; bare head, cropped grey hair, 50s, clean-shaven | cape and gaiters ivory #EFE3CC, coat lifted ink #34466F, breeches driftwood #8A7458, coral #EE6345, brass #D9993A small | Folded tripod slung diagonally, feet above left shoulder with ranging bands, its strap pinning the cape; coral shoulder panel; cape hem and coat vent move |
| 1 | **Tidewright** - dock rigger | Broad; sleeveless oilskin with square sailor-width back flap, bare forearms, wide cropped trousers, rubber boots | teal #2B9A98, cream #F1E6CE, rust #B65434, tan leather | 45 cm coil of cream rope hung on a wooden peg-board; flap edge moves |
| 2 | **Kilnhand** - brick and foundry | Heavy upper body, knotted head-wrap, long split leather back-apron, rolled sleeves | plum #7A3F5E, ochre #D9993A, clay #C97D5B, charcoal #3A3B48 | Crossed wide ochre straps form an X; two long tongs in a holster; split tails swing |
| 3 | **Weatherglass** - forecaster | Tall and narrow; stand collar, short stiff shoulder cape to the elbow, knee breeches, long socks | cobalt #2F5FB3, lemon #F3D65B, off-white #EFEAE0, tan | Slim vertical barometer case, lemon dial at the shoulder blades, thin three-cup wind gauge above right shoulder (spins) |
| 4 | **Haywarden** - meadow ranger | Medium; soft cap with long neck-flap, bloused shirt, wrap-over kilted chaps, ankle boots | cranberry #A92F4B, oat #E6D3A8, walnut #6B4A3A, sky #8CC4DE | Wide horizontal striped bedroll at the waist, neck-flap in sky blue, row of numbered stakes standing in a quiver |
| 5 | **Switchline** - lineworker | Lean, long-limbed; off-white brimless helmet with a front-to-back comb, fitted jacket, climbing harness, spiked boots | lilac #A08BCB, marigold #F2A33A, graphite #3B4152, off-white | Marigold harness Y, two big ceramic insulator discs on the hips, looped cable tail moves |
| 6 | **Floe** - ice surveyor | Rounded quilted parka cut high at front and long at back, hood down as a big ribbed collar, chunky mitts | snow-mint #CFEBDD, ink #26345A, coral #EE6345, zinc | Upright 1 m sled-board with coral ranging bands, 25 cm above the head; ribbed collar |
| 7 | **Brightwork** - salvage racer | Athletic; padded one-piece with diagonal front closure, big knee pads, short jacket tied at the waist | tomato #D93F33, ink #1F2A48, cream #F1E6CE, turquoise #45C2C0 | Big cream lot number "7" with clipped corner on ink panel; round air float at the lower back; knotted sleeves move |

Avoid list for costumes: yellow raincoat or yellow hard-hat + goggles, brown aviator jacket + goggles, beige coverall + humming back-pack, blue/yellow vault-style
suit, fedora + satchel, red coat + wide hat, porter towers of stacked cases, hooded assassins, fur-hood ice scientist, animal or food suits.
Backpacks a/b/c: roll-top tide bag (teal), framed map-case (cream, coral plate), ribbed tin creel (amber). Glider: ribbed fabric leaf wing, cream with one coral panel.

## 7. Weapons: four invented makers
Names have had only a light web check for obvious clashes; get trademark clearance before any release. Makers are told apart by silhouette first, colour second.
| Maker | Story | Form language | Finish | Items |
|---|---|---|---|---|
| **Skerrow Instrument Co.** | Theodolite makers | Slim cast frame, round knurled dials, exposed sight rail held on two posts, clipped-corner stock | ivory enamel + ink polymer + brass dials | AR, pistol, sniper |
| **Brack & Daughters** | Boatyard smiths | Fat tube over a deep boat-hull timber fore-end, big rivets, curved keel stock | varnished #A8673A timber + teal steel | pump, tac |
| **Lumbry Electric** | Lamps and switches | Stubby, side coil fins, bakelite curves, ribbed cable, amber window | plum bakelite #6E3B55 + zinc | SMG, charge cells |
| **Hagstane Works** | Quarry plant | Cast lumps, hex nuts, hoop handles, hose clamps | mustard #D8A038 cast + charcoal | launcher, grenade, pickaxe |

* Proportions: receiver 20 % taller than real, barrel 25 % thicker, length 85-90 % of real, grips oversized. Three value groups, clearly separated at 3.4 m.
* No real-world silhouette (AR-15, AK, SCAR, MP5, P90, Desert Eagle, RPG-7, Barrett, SPAS) and no real calibre or maker marks.
  Break it with: AR magazine **raked forward 20 deg and side-windowed**, carrying dial behind the sight; pump loading gate on top; SMG magazine lies along the left side;
  sniper is a long theodolite with side eyepiece and a half-hoop bolt; launcher is a short mortar-like drum with 3 hoops, not a tube on a shoulder.
* Pickaxe: a **salvage maul-pick** - flat pry blade one side, blunt clipped hammer the other, ranging-band haft. No plain mining-pick crescent.
* Build item: a cream survey sheet on a board, ink plan lines, coral corner stake. Not blue paper, no pencil.
* Healing: bandage = cream roll in coral tin; medkit = cream enamel tin with a coral **knot** symbol (never a red cross: protected emblem; no green cross either).
* Charge cells: hexagon canisters lying in a zinc cradle, cyan #58D6E8 window with rising bars. Not bottles, jugs, flasks or liquid.
* Rarity: grey/green/blue/purple/gold are genre-common, so **shape carries it too**: 1-5 ink stakes in the tile's upper left corner, beside the item's name and over ground loot (docs/POLISH.md, "Slot row"). Weapons are not repainted by rarity;
  only a 2 cm enamel tag and the ground light change.

### Build pieces (seen constantly; must be ours)
* **Wood: a paling wall.** Vertical salvaged boards of 5 widths, tops clipped inside the cell, two horizontal rails, rope lashings at joints. #C08F56 / #8C6240.
  The texture holds wood only: no coral and no cream in it. Coral rail ends are **mesh**, at the two ends of a whole run of wall only, never at every 5 m panel.
* **Brick: kiln blocks.** Large 0.5 x 0.25 m blocks, clay #C9795A mixed 1 in 5 with fired cream about #DAB48E (decided by Materials, 23 Dec), thick cream mortar, cream stone quoins, one clipped capstone.
* **Metal: hull plate.** Overlapped plates with a riveted lap, worn teal over zinc, cream draught numerals, a visible diagonal rib. #4C8F95 / #8D9BA3.
* Silhouette and value differ per tier: warm mid, warm light, cool dark. Back faces show framing. Preview = chalk-white lines with aqua fill #6FE0D2 at 22 %; blocked = coral
  diagonal hatch; editing = tiles as chalk squares with a clipped corner, selected = amber. **No plain blue ghost and no blue edit grid.**

### Vehicles and big gear
Courier: cream belly, teal back, coral rotor tips, ink nose, long cargo spine with visible hoops; fat and slow. Locker: teal steel, clipped lid corner, amber seam, cream stencil
number, two brass latches; no gold, no glow rays, no wooden treasure chest. Supply chute: 8 gores cream/coral in 3:1:1 rhythm, square crate with ink corners. Town cars: boxy
1960s microvans with one round lamp cluster per side, no real grilles or badges.

## 8. Signs and invented brands
Lettering: wide, sturdy grotesque capitals with clipped corners; numbers in the same face; hand-brushed italic for market stalls only. English, short, dry and kind.
| Brand | Trade | Colours | Look |
|---|---|---|---|
| Shoals Survey Office | the authority | coral/cream | Palisade mark + lot number |
| Gannet & Oats | grocer, breakfast tins | mustard/ink | bowl shape with a wave rim |
| Halfpenny Tide | cafe chain | teal/cream | half-circle over a line |
| Oddfellow Paint | paint and hardware | plum/peach | brush stroke with one clipped end |
| Lantern Bay Motors | garage, pumps | amber/ink | lamp in a clipped plate |
| Pilchard Post | mail, parcels | coral/navy | folded envelope with a fin |
| Dunnock Seed Co. | farm supplies | oxblood/straw | seed row of 4 ovals |
Shape + one word, readable at 25 m, max 2 colours. No mascots, no pun on a real chain, no real script lettering, no llama/banana/burger/fish-head characters.

## 9. HUD
* Text #F7F0E1; secondary 70 % alpha; panel ink #131C33 at 62-70 %; no panel behind vitals or slots; one clipped corner (top-right, 14 px at 1080p); accent coral #FF6B4A; secondary amber #FFB547.
* Health = warm cream-to-leaf #9BD36A, low = coral pulse. Shield = cyan #58D6E8. They are **one plank split into 4 stakes of 25** above/below, not two plain full-width bars.
* Type: one condensed sturdy grotesque, 3 sizes only: 34 numerals, 20 labels, 15 captions (px at 1080p). Tabular figures. Sentence case for messages, caps <= 2 words.
  Text contrast >= 4.5:1.
  **Changed by the owner, 23 Dec 17:02 (replaces "never italic slanted capitals"):** moments (placement, eliminations, rank-up, place names, win) are set in our own heavy ITALIC
  display capitals with weight, layered shading, texture and motion. Quiet numbers and labels stay in the plain face. The face is drawn by us: no letterform is traced from another game.
* Layout (owner's decision, 23 Dec): vitals at the far bottom left; item slots at the far bottom right; materials and build pieces stacked above the slots; the middle stays clear.
  Slots are one bright, flat rarity field with a large rendered portrait; full rules in docs/POLISH.md, "Slot row". Map stays top-left with the bearing tape along its lower edge; survivors / knockouts /
  Squall clock in one strip under it; feed top-right. Arrangement may follow genre convention, so the drawing must be ours: clipped corners, datum ticks, stake and cell marks; plain face for quiet numbers and labels, our italic display face for moments.
* Crosshair: 4 short ticks + 1 px dot, cream with ink edge. Hit = 4 outer clips in cream, head = amber, shield = cyan, knockout = coral stake.
* Damage numbers: small, tabular, ink edge, rise 0.4 m, 0.6 s. Icons: solid 2-tone, 45 deg cuts, 3 px stroke at 48 px. Map: painted chart, cream land edge, sounding numbers in the sea.
* Motion: quiet HUD 120-180 ms ease-out slide + fade, no bounce. Moments arrive with weight: fast in, one small overshoot, a hold, then a clean exit. Celebration line is "Last one standing" with the four-stake mark; no crown, no "#1" and no royale wording.

## 10. VFX colour grammar (colour = meaning, everywhere)
| Meaning | Colour | Form |
|---|---|---|
| Danger, storm, invalid | coral #FF6B4A | jagged, clipped shards |
| Loot, interact, reward | amber #FFB547 | slow vertical motes, seam light |
| Shield, energy | cyan #58D6E8 | flat hex plates, short arcs |
| Healing | leaf #9BD36A + cream | small rising stakes |
| Building | chalk #F7F0E1 + aqua #6FE0D2 | drawn lines, then pieces slam with dust |
| Gunfire | cream core -> amber edge | short 3-point flash, 2 frames; tracer <= 1.5 px core |
Impacts take the surface colour: wood splinters #D2A26A, brick puffs #D08A6C, metal sparks amber, grass clippings #9CC34E, sand #E3C98F. Smoke is lit and warm grey with blue shade,
big soft lobes with a crisp top edge, never brown. Lifetimes: impact 0.35 s, dust 0.8 s, explosion 1.2 s. Effects may not hide a target for more than 0.25 s.

## 11. Sound and music tone
* Palette: wood knocks, taut rope, tin, bell buoys, wind over wire, accordion-like reed, plucked bass, brushed drums, muted low brass. No orchestral trailer hits or EDM drops.
* Signature motif: **four rising knocks in the rhythm long-short-short-long** (four stakes). Used in: menu theme, locker opening, victory. Must stay original.
* Menu: 92 BPM, major with a flat seventh, relaxed. Drop: 118 BPM, reeds over tom pulse. Tension: bass ostinato + bell buoy, thin. Victory: motif on brass + claps, <= 8 s.
* Weapons by maker: Skerrow = dry snap + ratchet click; Brack = deep wooden thump + brass clack; Lumbry = buzzing rattle + coil whine; Hagstane = cast-iron cough.
* Locker hum: soft two-note tin-whistle drone, audible 18 m. Squall: low surf, wire howl, dry crackle. Footsteps by surface must read over music at 20 m.

## 12. Review gate
Fail on any of: resembles a known title's asset, HUD set or sound; primitives visible; no secondary forms; untextured large plane; floating contact; pure black shadow; wrong
palette by > 10 per channel; over budget; unreadable at 3.4 m (characters, weapons) or 30 m (buildings, trees). Submit: gameplay-camera shot first, turnaround second, black
silhouette at 64 px third. Verdicts: **approve**, **revise** (fixes listed), **redo** (idea or silhouette wrong).
