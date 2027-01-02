# Summons («Призыв»): scope

Status: Accepted 2027-01-02 (Stas, 10:27Z: «Да согласен», yes to the design's §16 as recommended). Drafted 2027-01-02 on main 12744a10 at Stas's word of 2027-01-02 00:26 (Jerusalem), which put «Призыв и мелкие правила» first among the rule-bound boxes. The system design is Lev's, `docs/design/summons-design.md`; the decision is 0183. No number (decision 0085); the rows are in `tasks/summons/`.

Inputs: `tasks/summons/milestone.md`; `docs/roadmap.md`, section "SRD tier 1"; fork `StGerman/nat20` `master` at 4eb1188a; contract 1.0.0-dev.132; the SRD 5.2.1 pages of the entries below; `core/tests/data/` in the fork, whose `held` and `dropped` lines name this box; the sorted list of A5E items of 2026-12-25 in the project's shared files.

Runs beside the long tail («Мелкие правила», `tasks/long-tail/`), which drafts its own scope at the same time: §7.

## 1. Goal

A creature or a thing that somebody calls stands on the map, does what its caller says under the engine's rules, and goes when its rule says it goes. The player directs it in words or with a tap, in the same place and the same turn in which they direct their hero.

## 2. What is there today

- Nobody in core can call a creature. The table places one for the Narrator only (`place_creature`, a scene's `spawns`), and the engine plays it by the scripted policy. A creature placed in a fight already joins it: it rolls Initiative and takes its place in the order. Most called creatures act right after their caller instead, which core cannot say yet.
- A creature's control is `client` (a hero: an agent or the human answers its prompts) or `scripted`. Nothing says that one creature answers to another.
- Every called thing is told, not played: Unseen Servant, Mage Hand and Dancing Lights are words for the Narrator, with no place on the map. A told illusion has a mark on the map since decision 0171.
- No walls and no heights yet: a walk is on flat ground. No creature in core flies or swims, and nobody rides.

## 3. In

| What | Entries | Count |
|---|---|---|
| Spells | Find Familiar (1), Flaming Sphere, Spiritual Weapon, Find Steed (2), Floating Disk (1) | 5 |
| Class features | the Druid's Wild Companion, the Warlock's Pact of the Chain | 2 |
| SRD items | Bag of Tricks (gray, rust, tan), Elemental Gem (four), Pipes of the Sewers, Staff of the Python, Figurine of Wondrous Power (Silver Raven) | 5 |
| A5E items (ITM-15) | the four True Names, the Archaic Creed, Death's Essence Pendant, the Faerie Love Letter; the saddle and barding, which wait for riding | 9 |
| Monsters | the Troll Limb (CR 1/2) | 1 |
| Clauses left out of entries already landed | the wight's Zombie, the shadow's Shadow, the Unliving Rune on a corpse, the Seeds of Necessity's shrub and tree, the Listening Quill's attacks | 5 |

And what these stand on:

1. **The rule itself, in core:** a creature with a caller; where it appears; when its turn comes; what it does with an order and without one; when it goes and what it leaves behind.
2. **The called thing that is no creature:** the sphere and the weapon have a place and a move, and no Hit Points and no turn. Spiritual Weapon is ENG-66 of The Godmother, still to do: it is built once, here or there. The disk follows its caster and is told.
3. **Riding** (SRD 5.2.1, Mounted Combat): question 3.
4. **Stat blocks the entries call and core lacks:** the Otherworldly Steed; the four elementals of the gem (CR 5, above tier 1: they come as the gem's own, not as monsters to place); the flying forms, by question 2.
5. **The table:** the wire (Rule 1), who may see what (Rule 3), the seat's options and lines, the words a player types, the AI players' tools, the Narrator's knowledge of who answers to whom, Russian names.
6. **The app:** the called creature on «Кто где» and in the dock.

## 4. Out

- Spells of level 3 and up (Conjure Animals, Animate Dead and the rest), a second familiar, class features of level 5 and up, rare figurines.
- Unseen Servant, Mage Hand and Dancing Lights stay told. They were counted as summons on 2026-12-11 and landed with New trades as words for the Narrator; nobody has missed a token for them.
- The Octopus as a familiar, and Shark Telepathy: Water. The specter a torn Contract of Indentured Service frees: Wings, with the Specter's block.
- Flight itself: a flyer that stays in the air, above a sword's reach, is Wings.
- Splitting jellies, the Deck of Illusions and the Robe of Useful Items: the long tail. Climbing and jumping: with the walls (Stas, 2027-01-02).
- Who in Wend calls what, and where a bag or a gem lies: MAP-77, the content pack's Summons wave. No companion gets a familiar here.

## 5. Exit criterion

Each row names its lowest layer (decision 0080).

1. Every entry of §3 is landed with an account of each SRD clause: carried, told, or dropped with the box that brings it. No `held` or `dropped` line in core's seeds names Summons: core test, no model.
2. Each rule of the design has its test in core: core test, no model.
3. A recorded fixture per kind of called thing: a familiar, a fighter from the bag, a thing without a body, a steed: table test, no model.
4. The leak scan passes with called creatures in it: a player who is not the caller reads a health band and never a number: table test, no model.
5. A called creature adds no model call to a round when its caller gives no order, counted on a seeded fight: table test, no model.
6. The screens with a called creature match the canvas: app snapshot tests, then a person.
7. Vera has read every new line: a person.
8. One small live scene, all AI, the party at level 3: a made wizard who called a familiar before the fight and a cleric with a Spiritual Weapon against the Mill's goblins. Each calls, directs and loses what it called, and Dina flags nothing about it: a live run smaller than a full run.

Recommended, not a row: Stas plays one scene with a familiar of his own.

## 6. Scope litmus

Phrases a player would type, against this exit:

| Phrase | Works |
|---|---|
| "I send the cat to the window to see who is inside" | yes |
| "My hammer hits the archer on the left" | yes |
| "I roll the fire at the two by the gate" | yes |
| "I pull something out of the bag and throw it at them" | yes |
| "Owl, distract the boss while Torva swings" | yes, with question 2 |
| "I jump on the horse and ride through the gate" | yes, with question 3 |

Four of six without any answer, six of six with both recommendations.

## 7. With the long tail

Agreed with the other thread on 2027-01-02:

- This box owns every creature or thing that is called and directed, and the kit under it: a creature that enters a running fight with a caller, a place in the order and an end. The long tail owns Split, the Deck of Illusions, size change, create item and the rest; its Split waits for this box's first core PR, which carries what Split needs (design rule C7). The robe lands there first; its horse and mastiffs are told until this kit places them.
- A roll on a table (the bag's d8, A5E's random tables) is one shared piece in core: a table in registry data, one engine roll with its own id, the row's result applied by the item's action. Whoever lands first builds it.
- Each core PR is its own branch off `master`, with no stacking across the boxes. One pin PR open at a time across both. Whoever merges second renumbers the contract version.

## 8. Cost

- Stas: one read of this page and the design (one PR), the answers to §9, no table hours required, one look at the screens.
- Subscription: the design's 15 PRs (12 without riding); one small live scene, all AI.
- No pictures are bought here: figures are on hold (Stas, 2027-01-01), so a called creature takes the stand-in the map uses for the rest.

## 9. Questions for Stas

See the design, §"Decisions for Stas": one list for both pages. Answered 2027-01-02: yes to all five as recommended.
