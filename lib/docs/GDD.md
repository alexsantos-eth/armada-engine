# Armada - Game Design Document

Nov 21, 2026 - @Alex

## Vision of the game

Armada is a game of exploration, survival and progression in which the player controls a space traveller who falls onto procedural planets, gathers resources, improves their tools, builds ships and conquers ever more hostile worlds.

The core loop is: **land with nothing -> gather with crude tools -> sell in villages -> buy upgrades -> gather faster -> build a ship -> travel to the next planet -> repeat with more difficulty**.

Each planet is a different procedural seed: its own biome, fauna and villages. \*\*Every resource of the game exists on every planet from the first one\*\* — exotic crystals, stellar cores and high technology components are there from day 1. The difference is how reachable they are: without the right tools, finding them is almost impossible. The player does not conquer easier planets as they advance; they become more able to extract what was always there. The challenge is the player, not the world.

**Genre:** exploration / survival / idle progression\
**Main reference:** No Man's Sky + Idle Miner\
**Target platform:** native macOS + web (WASM)

## Tool progression

The progression has 10 levels grouped into 4 eras. Each level multiplies the gathering speed of the previous one and opens access to new resources. The jumps between eras are gradual: each era has at least 2-3 intermediate levels.

### Era 1 — Primitive (planets 1-2)

| Level | Tools | Gathering mult. | Unlocks |
| --- | --- | --- | --- |
| 1 — Stone | Flint axe, stone pickaxe, fibre net | x1 | Wood, stone, small fauna |
| 2 — Bone | Bone axe, spear, vine trap | x2 | Medium fauna, roots |
| 3 — Copper | Copper pickaxe, knife, copper hook | x3.5 | Surface minerals, fish |

### Era 2 — Mechanical (planets 2-4)

| Level | Tools | Gathering mult. | Unlocks |
| --- | --- | --- | --- |
| 4 — Iron | Iron axe, iron pickaxe, steel trap | x6 | Iron veins, deep rocks |
| 5 — Steel | Hand saw, auger, steel net | x10 | Large trees, medium minerals |
| 6 — Gear | Hand-cranked feller, portable crusher | x18 | Composite resources, rare fauna |

### Era 3 — Electric (planets 4-6)

| Level | Tools | Gathering mult. | Unlocks |
| --- | --- | --- | --- |
| 7 — Basic | Electric saw, scout drone, resource scanner | x35 | Energy crystals, rare minerals |
| 8 — Advanced | Laser drill, plasma collector, quantum net | x60 | Fauna essence, exotic compounds |

### Era 4 — Automaton (planets 6+)

| Level | Tools | Gathering mult. | Unlocks |
| --- | --- | --- | --- |
| 9 — Basic | Gathering automaton (1 resource), fixed extractor | x100 | Passive gathering, stellar cores |
| 10 — Fleet | Fleet of automatons, mining ship, conquering AI | x500+ | Idle conquest, planets in parallel |

### Space gear (alongside the tools)

The traveller's suit and gear are upgraded at the same shop as the tools. Each suit level reduces the damage of hostile fauna and amplifies the jetpack's abilities.

| Suit level | Key upgrades |
| --- | --- |
| 1 — Travel clothes | No protection, jetpack x1 |
| 2 — Reinforced suit | -20% damage, jetpack x1.3, extra pockets |
| 3 — Light armour | -40% damage, jetpack x1.6, flora scanner |
| 4 — Mechanical armour | -60% damage, jetpack x2, resource radar |
| 5 — Exoskeleton | -80% damage, jetpack x3, automatic gathering from the ground |
| 6 — Assault suit | Immune to level 1-3 fauna, jetpack x5, energy shield |

The player unlocks tools in four eras. Each era multiplies the gathering speed and opens new resources out of reach in the previous one.

| Era | Example tools | Gathering multiplier |
| --- | --- | --- |
| Crude | Stone axe, wooden pickaxe, hand net | x1 (base) |
| Mechanical | Steel axe, iron pickaxe, spring trap | x5 |
| Electric | Electric saw, laser drill, gathering drone | x25 |
| Automatons | Harvesting machines, idle conquests, mining fleet | x100+ |

Tools are bought in the villages with the planet's currency or crafted by combining resources. Electric ones need a rare component that only appears on planets of level 3+. Automatons are programmed to gather specific resources and send them automatically to the player's inventory even while they explore another planet.

## Economy

Each planet has its own local currency and a catalog of resources the villages buy. The player sells what they gather in the villages to get currency and buy upgrades or ship parts.

**Resources:**

- Common (wood, stone, fibre): available from level 1, low price
- Rare (energy crystal, red mineral, fauna essence): appear on planets of level 2+, high price
- Exotic (stellar core, artefact fragment): only on planets of level 4+, needed for automatons and advanced ships

**Trade in villages:**

- Each village has a catalog that rotates every day/night cycle
- Tools, upgrades and ship parts are bought with the current planet's currency
- Automatons are paid for with exotic resources, not with currency

**Money between planets:** Currency does not disappear when travelling between planets, but its value changes: each planet has its own prices, so the same amount buys more or less depending on the new world. The player keeps tools, parts and automatons.

## Travel between planets

When the player gathers the necessary parts they can build a ship in any open area of the current planet. On taking off a new planet is generated (random seed) with difficulty scaled by the number of planets visited.

**Ship parts (progression):**

| Ship | Parts required | Reachable planets |
| --- | --- | --- |
| Escape pod | Crude engine + hull | Planets of level 1-2 |
| Light ship | Mechanical engine + generator + reinforced hull | Planets of level 1-3 |
| Assault ship | Electric engine + shield + navigation AI | Planets of level 1-5 |
| Mothership | Stellar core x3 + automaton pilot | Every level |

**Why travel to another planet:**

Every planet has the same base difficulty. The player does not travel because the world scales, but because each planet has a different seed with unique villages and biomes. Travelling gives access to different geographic distributions of the same resources, villages with fresh catalogs, and the feeling of conquest of exploring something new with more powerful gear. The challenge is always the player: a new planet with level 10 gear is crossed in minutes; with level 1 gear it takes hours. The same goes for enemies: from the first planet there are easy creatures (rabbits, crabs) and creatures that can kill the player without the right gear. The player learns to read the terrain and avoid what they cannot beat yet.

- More aggressive fauna
- Common resources scarcer, rare ones more frequent
- New biomes that block areas without the right tools
- Larger villages with better catalogs
- Some planets with valuable resources charge an entry fee on landing

**Seed:** the player can keep the seed of a favourite planet to go back to it with the ship.

## Combat and death

Every enemy exists on every planet from level 1. The difficulty felt depends on the player's gear, not on the seed.

| Kind of enemy | Behaviour | Danger without gear | Danger with a level 4+ suit |
| --- | --- | --- | --- |
| Rabbit, crab | Flees or ignores the player | None | None |
| Territorial beast | Attacks when the player gets close | High | Low |
| Fast predator | Actively chases the player | Lethal | Moderate |
| Colossus | Huge, defends areas of rare resources | Lethal x2 | High |
| Swarm | Many weak individuals that surround | Lethal | Low |

**Health and death:**

- The player has a health bar protected by their suit; without a suit, a few blows kill them.
- On dying, they fall where they died and leave a **backpack of resources** with everything they carried.
- The player reappears in the last visited village without resources, but keeps their equipped tools and suit.
- They can go back to the point of death to recover the backpack; if they die again before getting there, the previous backpack disappears.
- This mechanic creates real tension: going out to gather far from a village with valuable resources is a calculated risk.

## Development phases

Each phase delivers a complete playable loop before moving on to the next.

| Phase | What it delivers | Technical prerequisite |
| --- | --- | --- |
| 0. Deterministic foundation | The whole simulation (worldgen, NPCs, physics, combat) uses a deterministic seeded RNG; two clients with the same seed produce the same state. Needed as the base for multiplayer. | Prerequisite of everything else |
| 1. Inventory and gathering | The player can take items from the world (trees, rocks, fauna) and fill an inventory with slots | Collision with existing entities |
| 2. Basic economy | Villages with a selling NPC, currency, item catalog; the player sells and buys tools | Phase 1 |
| 3. Crude and mechanical tools | The first two eras working; the active tool speeds up gathering the right item | Phase 2 |
| 4. Ship and travel | A ship recipe in the inventory; completing it generates a new, harder planet | Phase 3 |
| 5. Electric tools and automatons | Eras 3 and 4; automatons are placed in the world and gather while idle | Phase 4 |
| 6. Polish: hostile fauna and scaling | Creatures with attacking AI; difficulty by number of the visited planet | Phase 5 |

**Immediate priority:** Phase 3 (crude and mechanical tools). Phases 0, 1 and 2 are done: the basic economy (currency, a market stall that buys and sells, a daily shelf) is in `iso::economy` and `src/shop`.
