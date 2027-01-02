# Things («Вещи»): scope

Status: Proposed. Drafted 2026-12-24 on main 9192f4c at Stas's ask (2026-12-24, project chat: «"Вещи" (снаряжение и магические предметы), потом "Новые ремёсла". А можем делать паралельно?»); accepted when Stas writes `/lgtm` and this PR merges. The system design is Lev's, `docs/design/things-design.md`, with decision 0154. No number (decision 0085).
Stas's answer of 2026-12-24 (card in the thread, 07:22Z): «Весь первый ярус SRD». v1.0 waits for all of SRD tier 1, so the 23 magic items of §4 that need another box's rule are in v1.0 and land with that box. Placing every tier 1 piece in the world at least once is a content pack of its own (Stas, 07:25Z), planned in the thread "Plan the tier 1 content pack", which also owns the roadmap's update; this page keeps the rules and the data.
Stas's answers to §8 of 2026-12-24 (16:48Z), which win over the sections below where they differ: identification as recommended; arrows are not counted; all gear and tools as data; items only in the A5E SRD are in this box now; charges stay per item id for v1.0 and item instances are parked for v2 (decision 0154, C); found weapons and shields can be taken in hand in a fight too, armour is changed only out of one; the made hero's pack is the SRD's whole pack; the pack's list of things only advises the Narrator, it does not limit him; the design's cuts (Loading, +1 armour, the Tinderbox) are accepted. Every thing's buttons and their words come from the table, not the app. The design's "Stas's answers" section says what each changes.
Inputs: `tasks/things/milestone.md`; `docs/roadmap.md`, section "SRD tier 1"; the per-item count of 2026-12-11 and its recount of 2026-12-24 against fork `master` 94782d6, `srd-coverage/things-magic-items-recount-2026-12-24.csv` in the project's shared files (not in this repo); the SRD 5.2.1 Equipment and Magic Items chapters; nat20-app `docs/inventory-design.md` (the bag, variant C); `tasks/own-hero/CON-58.md`, `CON-59.md`; `tasks/backlog/API-69.md`.

## 1. Goal

A hero of levels 1 to 4 can carry, use and lose every piece of SRD 5.2.1 equipment a hero starts with or finds on the road, and every common and uncommon magic item (each landing here or with the box that brings its rule), with the engine keeping the record and the Narrator telling it. "Things" is the milestone's name; Stas's two words for it are gear («снаряжение») and magic items («магические предметы»).

## 2. What is there today

Counted on fork `master` 94782d6 and table `main` 9192f4c.

| | In the SRD 5.2.1 | In core | Missing |
|---|---|---|---|
| Weapons | 38 | 19 (`crossbow` is the Light Crossbow) | 19: Greatclub, Light Hammer, Sickle, Dart, Sling, Battleaxe, Glaive, Halberd, Lance, Maul, Morningstar, Trident, Warhammer, War Pick, Whip, Blowgun, Hand Crossbow, Musket, Pistol |
| Armour and shield | 13 | 11 | Padded Armor, Ring Mail |
| Adventuring gear (packs, foci and ammunition among them) | 81 | 8 (Hooded Lantern, Lamp, Oil, Potion of Healing, Robe, Rope, Torch, Traveler's Clothes) | 73 |
| Tools | 26 kinds (17 artisan's, 9 others; the Gaming Set has 4 variants and the Musical Instrument 10, each its own item and proficiency) | 0, and no tool proficiency | all and the rule |
| Common and uncommon magic items | 79 (73 uncommon, 2 common, 4 families of +1, +2 or +3) | 0 (Potion of Healing counts as gear) | 79 |

Core already holds: worn items with effects (`kind: ring`, `boots`, used by upstream's own test items), a weapon's `Enchantment(+N)`, consumables that grant their action (`ConsumableItem`), the narrated shell (`"narrated": true`, ENG-55), Burning, lights, coin and the ledger, items on the ground, `give`, `steal`, `loot`, `drop`, `pick_up`. It lacks: attunement, charges on an item, casting a spell from an item, a magic bonus on armour or a shield, Ammunition and Loading (both `TODO` in `weapon.rs`), Heavy and Light in play, tool proficiency and tool checks.

At the table, the bag is on the sheet (CON-58, done 2026-12-14); the app's half of it is CON-59 (todo). Each thing's line is written in code (`crates/nat20-table/src/things.rs`, six own lines and a line per kind), its Russian name in `crates/nat20-table/src/ru/options.json`.

## 3. In

The recount of 2026-12-24 moves 7 magic items from "needs a rule" to "lands here", because the bestiary and the own hero brought Charmed, Frightened, Blinded, Grappled, Restrained and light since 2026-12-11.

1. **Gear, all of the Equipment chapter a hero carries:** the 19 weapons, the 2 armours, the 73 adventuring gear entries, the 26 tools, and the 7 equipment packs as bundles that unpack into their contents. Each with SRD 5.2.1 cost, weight and properties. Weapon Mastery's `mastery` field is New trades' (agreed between the threads, 2026-12-24): it writes that one field into every base weapon in one PR.
2. **Gear rules of this box:** wearing and wielding a found thing (`equip` and `unequip`, in a fight too, as the SRD times them: today a thing is equipped only when a pregen is built, so a found sword, shield or cloak stays in the pack for good; design §2 item 1), Light (the extra attack with a second Light weapon, without Nick, which is Mastery's), Heavy (Disadvantage under Strength or Dexterity 13), tool proficiency and the Utilize check with a tool (Advantage when the skill is also proficient), and the gear with a rule of its own whose pieces core has: Acid, Alchemist's Fire, Holy Water and Oil thrown; Antitoxin; Healer's Kit; Manacles and Net (Restrained); Basic Poison; Spell Scroll (with rule 4); Candle and the Bullseye Lantern (light, if core's light has a cone). Loading lands as a word on its weapons only: it binds a creature with several attacks, and no hero has Extra Attack before level 5. The Tinderbox lands as an item; lighting a Torch does not ask for one, since no pregen carries one.
3. **Magic items that land: 56 of 79.** 33 data, 16 narrated (the engine records the use, the Narrator tells it), 7 newly unblocked: Eyes of Charming, Gem of Brightness, Lantern of Revealing (without revealing the Invisible until that condition exists), Oil of Slipperiness, Philter of Love, Pipes of Haunting, Potion of Animal Friendship.
4. **Magic-item rules of this box:** attunement (21 of the 56; at most 3 attuned, during a Short Rest, ends at a rest the item is not carried through or by choice), charges and their regaining at dawn (7), casting a spell from an item with the item's or the wielder's numbers, a +1 on a weapon, a shield, ammunition and the Wand of the War Mage (armour +1 and every +2 and +3 are Rare, so out), and destruction on the last charge where the item says so. Magic weapons and armour name their base item instead of copying it, so a +1 Longsword keeps the Longsword's properties and mastery.
5. **Spells the 56 cast that core lacks:** seven items wait on New trades' spells (agreed 2026-12-24) and land last, in one PR after them: Eyes of Charming (Charm Person), Hat of Disguise (Disguise Self), Helm of Comprehending Languages, Medallion of Thoughts (Detect Thoughts), Potion of Animal Friendship, Oil of Slipperiness (Freedom of Movement, Grease), Sending Stones. New trades builds five of those spells (Charm Person, Disguise Self, Comprehend Languages, Detect Thoughts, Animal Friendship; its answer of 2026-12-24). Freedom of Movement (level 4) and Sending (level 3) are above its levels, and Grease waits on Wings' zones, so this box builds the two items' own effects with no spell file: Oil of Slipperiness's anointing as an item effect (its Grease pouring waits on zones), Sending Stones as a narrated action. Weapon of Warning, Potion of Poison, Dust of Sneezing and Choking and Brooch of Shielding name a spell and cast none (the recount's column followed links). Magic Missile, Lesser Restoration, Detect Magic, Scorching Ray and Lightning Bolt are on `master`.
6. **The table:** the pin moved in its own `table:` PR (Rule 5); every landed thing gets its name in Russian and English (about 190), and every thing that does something its line on the sheet in our own words (about 75; Rule 7), moved from code into a data file; a pack never shows on a sheet and gets neither; the seat and the app show what attunement and charges are, in words, to the owner only (Rule 3); the human can attune, use an item's action and read a scroll through their own words, as every bag button does today (inventory design §4).
7. **Items only in the A5E SRD** (decision 0152; Stas, 2026-12-24: «Сейчас»): 131 common and uncommon magic items and about 60 gear items, each rewritten to 2024 terms with the A5E notice line, sorted into data, narrated and needs-a-rule as the SRD's were; those needing another box's rule land with it. Not taken: A5E's weapon and armour property system, its cultural weapons, its extra firearms; where an item is in both, the SRD's text stands.
8. **The made hero's pack by the book:** each class template names its SRD equipment pack and each background its gear, in a nat20-studio PR, with the sentences that keeps the Mill and the road right (Snitt's rope beside a rope of the hero's own, whose rations a card spends).
9. **A landed list in the fork,** as the bestiary's: each landed thing, its rules and its dropped fields, checked by a test.

## 4. Out

- **23 magic items that wait on another box** (in v1.0 by Stas's answer, but built there): jump and climb 5 (Boots of Striding and Springing, Gloves of Swimming and Climbing, Potion of Climbing, Ring of Jumping, Slippers of Spider Climbing), Summons 4 (Bag of Tricks, Elemental Gem, Pipes of the Sewers, Staff of the Python), water 4 (Cloak of the Manta Ray, Ring of Swimming, Ring of Water Walking, Trident of Fish Command), Wings' zones 3 (Eversmoking Bottle, Wand of Web, Wind Fan) and flight 2 (Broom of Flying, Winged Boots), and one each: Dust of Disappearance (Invisible), Helm of Telepathy (forced action, the Godmother), Potion of Growth (size change), Deck of Illusions (illusion), Robe of Useful Items (create item). Each lands with its rule's box; the landed list names them as held.
- **Gear that waits on Wings' zones:** Ball Bearings, Caltrops, Hunting Trap (a patch of ground that acts on whoever enters). They land as items with a note; their effect comes with zones.
- **Rare and rarer items** (+1 armour, every +2 and +3 among them), cursed items, sentient items, artifacts.
- **Buying and selling, prices at a shop, crafting, brewing, scribing:** the player as a merchant (backlog milestone). Values are kept, so loot and the ledger stay right. One exception came first: the long tail's smith sells plain weapons and armor (decision 0186).
- **Mounts and vehicles, food, drink and lodging, hirelings, lifestyle:** the living world's or the merchant's.
- **Placing new things in a pack or a scene:** the tier 1 content pack (its own thread) and the writers' work in nat20-studio. This box adds none.
- **From the A5E SRD:** its rare and rarer items, its weapon and armour properties, cultural weapons and extra firearms.
- **API-69** (the Narrator's dressed pieces and pockets): stays in the backlog. A dressed piece has no effect, so it does not need this box, and this box does not need it.

## 5. Exit criterion

Each row names its lowest layer (decision 0080).

1. Each rule in §3 items 2 and 4 has a core test per SRD 5.2.1 clause: core test, no model.
2. Each landed thing has its registry file and a row in a test that checks it against the SRD (cost, weight, rarity, attunement, charges, properties), plus a test for each effect or action it has: core test, no model.
3. The landed list has every name of §3 items 1 and 3, and the 23 held with their box; a test fails on a name with no file, or on a file the list leaves out: core test, no model.
4. The table pins a core rev that holds them all; every landed thing has a Russian and an English name and a sheet line, and a test fails on one without: table test, no model.
5. Attunement and charges reach the owner's sheet and the DM's view and no other player's (Rule 3); `equip` and `unequip` wear and wield a found thing; attuning, an item's action and a scroll reach `legal_actions` or the rest and resolve: table test, fixture replay, no model.
6. The app shows them on the sheet and offers their buttons (CON-59's rows that open): app snapshot test, light and dark, against the canvas page Carry.
7. Vera reads every new sheet line and button word, as the bag's were read; her answer is quoted in the table PR: a person (Vera's fallback in a cloud thread).

Recommended, not an exit row: Stas opens a test scene on the iPhone where a cloak, a wand and an unknown potion lie on the ground, and tries them in his own words (about 0.3 h).

## 6. Scope litmus

Phrases Stas would type at the table, if a scene put the thing in reach:

1. «Надеваю плащ, который снял с гоблина»: answered (`equip`, then attunement at a rest, Cloak of Protection).
2. «Бросаю в волков флягу масла и поджигаю»: answered (Oil thrown, then Burning, rule 2).
3. «Что это за кольцо?»: answered either way §8 question 2 goes.
4. «Сколько у меня стрел?»: not answered; arrows are not counted (Stas, 2026-12-24).
5. «Продаю меч в Вендфорде»: not answered; the merchant milestone.

3 of 5 get better, at least 3, so the box is worth building. Like the bestiary, it is stock until the writers put things in packs (§4).

## 7. Questions for the system design (Lev)

1. How attunement, charges and casting from an item split into core PRs, and whether a charge is a new kind of resource or core's `daily` resource with a partial regain.
2. Whether the human's attune and use go through new engine commands and events (Rule 1) or through options core already gives (`legal_actions`), and where an item's charges stand in the views.
3. The sheet lines: the data file's shape and place, so the 200-odd lines are written once in Russian and English and a test can count them.
4. Identification (§8 question 2) in the views: if a found item is unknown, which name each view carries.
5. The order of PRs with New trades (gear they need first, the spells items cast, the one `mastery` PR) and with the upstream sync now in flight.

## 8. Questions for Stas

1. Answered 2026-12-24: all of tier 1 is in v1.0 («Весь первый ярус SRD»). The 23 of §4 land with their boxes.
2. When does a hero learn what a found magic item is? The SRD 5.2.1 rule: by handling it through a Short Rest, or by Identify; a potion by a sip. Or at once, when it is picked up. Recommendation (Lev's refinement, design §9): known when found, unless the pack lays it as unknown; then a rest reveals it. The SRD rule for every item would make each find wait two rests before it works, and an item's id is public on six surfaces today, so hiding it everywhere costs more than one rule.
3. Does the engine count arrows, bolts and sling stones? Recommendation: yes, as the SRD does. The sheet says the exact count in words («стрел: три»), stat-block creatures never run out, half the spent come back by themselves when the party holds the field, and the studio's fighter template gets arrows first (its bow set has none).
4. All 81 adventuring gear entries and every tool, or only what the classes' and backgrounds' starting equipment holds? Recommendation: all of them, as data in a PR of their own, with a name for each and a line only for those that do something.
5. May the Narrator lay a magic item anywhere, or only where the story puts one? Recommendation: only from a list the pack gives, as it lists `carries`; a common thing as he likes, as today.
6. Things that are only in the A5E SRD (allowed by decision 0152): in this box, or later? Recommendation: later. SRD tier 1 is the promise for v1.0; the A5E-only items are not sorted into data and rule yet, and its weapon and armour properties are a system of their own.

## 9. Rows that would follow

After this page and the design merge, as the design splits them; ids from `cargo run -p xtask -- tasks next` when filed. Roughly: one ENG row per rule of §3 items 2 and 4; ITM rows for the gear batches and the magic-item batches; DAT for the landed list; API for the pin moves and the contract change, if any; CON for the seat and the lines; one app row on top of CON-59. `tasks/things/milestone.md` gets §5 as its exit criterion.

## 10. Cost

- Stas: 2 reads with `/lgtm` (this page, Lev's design), the 5 open answers above (2 to 6) and the design's §17, 0.3 h at the table if he takes the recommended try, 0 code reviews (decision 0137).
- Subscription: about 24 PRs (13 core, 9 table, 1 studio with its lock bump, 1 app; design §14). No live runs.
- Calendar: not priced. It runs beside New trades, which needs this box's first gear PR before its classes' starting equipment.
