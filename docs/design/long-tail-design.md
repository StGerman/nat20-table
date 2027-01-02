# The long tail («Мелкие правила»): design

Status: Accepted 2027-01-02 on Stas's answers to the scope's §9 (09:49Z). Drafted by Lev the same day on main 3e9ba2d and fork `master` 4eb1188. Scope: `docs/scope/long-tail-scope.md`. Decision: 0185. Zoya's board check and Vera's read are quoted in §5.

## 1. Summary

Three monsters change what a hero holds: a slime becomes two under a sword, another eats the sword, and a cube takes a friend. A foe can leave the world, and the map says it is away, not lost. A caster or a thing can make something from nothing: a small wolf, ten berries, an ogre that is not there.

The retelling: "Kit was inside the cube. I put my arms in to the elbows and got him out, and it nearly killed me."

## 2. What the world keeps

| Fact | Written by | Read by | The player sees |
| --- | --- | --- | --- |
| How worn a thing is | Core, when the blow lands, as the thing's own item id | Attack rolls, Armor Class, the roster | A line then, the sheet afterwards |
| Who is inside the cube | Core, on a failed save | The cube's move and acid, Escape, Pull out | "Inside the cube" on the token |
| That a creature is away | Core, on the jaunt | Targeting, areas, the turn order | The Away list; its turn still comes |
| A size step | Core, while the spell lasts | Strength rolls, weapon damage, size limits | "Enlarged" or "reduced" on the token |
| Uses left in a thing; when made things end | Core, by item id, as charges are (decision 0154); each cast of berries has its own id | The thing's options, the clock | The sheet; the berries leave the pack |

None of these writes a deed. This box places nothing in Wend. Zoya read the board (`worlds/wend/deeds.md` in nat20-studio): no row is broken, and none of the nine owed deeds is paid here.

## 3. The eight rules

Each row is something a test could check. Who sees what is in §6.

### 3.1 Worn gear

The question it puts: is this fight worth your sword?

| | |
| --- | --- |
| W1 | A worn thing is an item of its own: `longsword_worn_2` names the Longsword it was made from and its step. A generator writes the family, about 230 files, as it writes the 98 magic ones. Packs, slots, the ground and the roster carry it unchanged. Whatever asks whether someone holds a thing (a scene, a card, a deed) reads the item it was made from. |
| W2 | A step is added to a nonmagical weapon that damages a corroding creature in melee or thrown; to nonmagical armour on a creature a corroding attack hits; and, on a failed DC 11 Dexterity save against Antennae, to one metal armour or weapon its target wears or carries, which the monster chooses (the option lists each). Reflexive Antennae is the same touch and the same choice, as a Reaction to a hit; left to its script, it takes the metal weapon that hit it, and on its own turn the armour first. Never to a natural weapon, a magic thing or a Shield (it has no Armor Class of its own that could fall to 10). |
| W3 | A step takes 1 from the weapon's attack rolls or the armour's Armor Class. A weapon is destroyed at its fifth step, armour when it gives 10. It is then gone (`item_destroyed`) and cannot be mended. |
| W4 | Mending takes every step off one thing. It takes a minute, so it is offered out of a fight only. Today it costs an action, in a fight too. |
| W5 | The owner's event and sheet say in words the steps taken and left, and name Mending when someone in the company knows it. The smith Stas asked for adds his own line here (the smith's design, in the next PR). Others read that the thing is worn, with no count. |
| W6 | When a fight starts with a creature that wears gear down, the Narrator's wake says so, so that he tells what the slime does to the floor before the first blow. The Gelatinous Cube has the same wake line: a sign comes before a death that could be avoided (bible, commandment 3). |

In `dropped`: ammunition destroyed on a hit (arrows are not counted); eating through wood and metal, Destroy Metal, Iron Scent (told). Iron that a contract counts is taken by the card's `cargo` effect, never by the Narrator's word.

### 3.2 Split

The question: your best weapon makes more of them, so what else do you carry?

| | |
| --- | --- |
| S1 | It splits when it is Large or Medium, has 10 Hit Points or more and its Reaction, and becomes Bloodied or is dealt Slashing or Lightning damage, immune or not. |
| S2 | Two of the same stat block, one size smaller, stand on its spot and the nearest free one, each with half its Hit Points, rounded down, on its Initiative count with no roll. |
| S3 | The original leaves with no death event and no deed. What it carried goes to the first piece. Each piece is worth half its XP, rounded down, so the whole is paid once. |

### 3.3 Engulf and suffocating

The question: do you spend your action and half your blood to get a friend out now, or hit the cube and hope he lasts?

| | |
| --- | --- |
| G1 | Engulf is a move through the spaces of Large or smaller creatures with no Opportunity Attacks, on the charge core has, while the cube has room: one Large creature or four smaller. |
| G2 | Each creature entered, once a move, makes a DC 12 Dexterity save. Failed: 3d6 Acid, and it is inside. Passed: half, and it is put on a free spot within 5 feet; with none, it fails. |
| G3 | Inside, it is Restrained, casts nothing with words, takes 3d6 Acid at the start of each of the cube's turns, is suffocating, and has Total Cover against everything outside the cube, and everything outside has it against the one within, as with a swallowed creature. The cube itself is no cover from its captive: whoever is inside can strike it. It moves when the cube moves: that is new in core. |
| G4 | It gets out by Escape, its own action and a DC 12 Athletics check, or by Pull out: the action of a creature within 5 feet of the cube, the same check, and 3d6 Acid to the puller whether it works or not (SRD 5.1: "the creature making the attempt"; 5.2.1 is unclear). It lands on the nearest free spot. The cube's death frees everyone. |
| G5 | Suffocating is one Exhaustion level at the end of each of its turns; all of them go when the hold ends (SRD 5.2.1, Suffocation). The Rug's Smother takes the same flag. |

In `dropped`: walking into the cube (nobody enters a taken space in core); pulling out an object (told). Transparent is the scene's: the cube is a spawn behind a DC 15 Perception check and surprise.

### 3.4 The Ethereal Plane

The question: it will come back beside one of you, so where do you stand in the round it gave you?

| | |
| --- | --- |
| E1 | Ethereal Jaunt is a Bonus Action, there or back, and provokes nothing. |
| E2 | While it is away, nothing here can target, hit or block it, and it can do none of that here. It moves and keeps its turn, and comes back where it stands or on the nearest free spot. |
| E3 | A player's view lists it under `away`, a type with no position. Only the DM's view says where it is. |
| E4 | A Bite that brings its target to 0 Hit Points leaves it Stable, Poisoned for an hour and Paralyzed while Poisoned. |

### 3.5 One size up or down

| | |
| --- | --- |
| Z1 | An effect steps a creature one size from its true size. Enlarged: Advantage on Strength checks and saves, 1d4 more on weapon and Unarmed hits. Reduced: Disadvantage, 1d4 less, never below 1. Every limit by size reads the new one: Grapple, Shove, a swallow, the cube's room. |
| Z2 | An unwilling target makes a Constitution save. The spell is a minute of Concentration; the Potion of Growth ten minutes with none. On an object it is told. |
| Z3 | To grow, it needs free room of the new size around its spot. With none, the option says `no_room` and nothing is spent. |

### 3.6 Things made by magic, and the table the engine rolls on

| | |
| --- | --- |
| M1 | An action can make items into its actor's pack: Goodberry makes ten. Eating one is the eater's own Bonus Action: 1 Hit Point, and that night counts the creature as fed. |
| M2 | A made thing can have a lifetime. Each cast of Goodberry makes its own item, as W1 does: the registry holds sixteen, `goodberry_1` to `goodberry_16`, all named for the one berry, and a cast takes one that nobody holds (with none free, the spell is refused before its slot is spent). So every berry carries its cast through a give, a drop and the roster, with no new record but one end per item id: 24 hours after that cast. When the clock passes it, that item leaves every pack and the ground, and its id is free again. |
| M3 | An option of a thing can have a number of uses, and a thing can start with a rolled count, both by item id. The Robe: six named patches, twice each, and 4d4 unnamed ones. The Deck: 34 cards less 1d20 − 1. |
| T1 | A table is registry data: a die and its rows. The engine rolls once, with a roll id, and the action applies the row. |
| T2 | A row makes items or coin, or is told: the door, the pit, the window, the rowboat, the scroll of the wearer's choice, and the horse and mastiffs until Summons. |

### 3.7 An illusion for one pair of eyes, and one from an item

| | |
| --- | --- |
| I1 | Phantasmal Force is an Intelligence save. Failed, core keeps a 10-foot Cube where the target stands, for as long as the caster concentrates. The Cube does not move. Once on each of the caster's turns, as it is made and then at the start of each later turn, it deals 2d8 Psychic if the target is inside it or within 5 feet of it; a target that has walked away takes nothing. |
| I2 | The target's Study, an action, is Investigation against the caster's spell save DC; a success ends the spell. A scripted creature the phantasm has hurt studies it with its next action. |
| I3 | A phantasm has no mark: only its target perceives it, so no map shows it. The DM's view and the caster's own sheet say where it is. One that harms nobody, a wall or a bridge, is told. Until a mark for one viewer exists (0185, option 3B), no creature casts it at the party: the caster that MAP-78 brings for this spell uses it on a person of the scene. |
| I4 | A card from the Deck is a Magic action. The table is rolled, and the illusion waits in `unplaced_illusions` under the row's name. The Narrator lays its mark within 30 feet of the thrower (decision 0171); another name is refused. |
| I5 | One card stands for each thrower. A Magic action, by a thrower who sees it from within 120 feet, lets its mark be laid again within 30 feet of where the card fell. Whoever studies it and passes DC 15, or touches it, sees through it; that is kept for each creature, as 0171 keeps who noticed a mark, and the illusion stands for the rest. It ends when its card is moved, when it is dispelled, or when the scene changes, and that card is spent. |

## 4. The seven clauses

| Clause | Smallest shape in core |
| --- | --- |
| A Druid changes one known form after a Long Rest | One function, once a rest. On the wire, a second step of the morning's choice (`prepare_spells`, protocol §4.23) |
| A Monk grapples and shoves with Dexterity | The save DC of an Unarmed Strike's Grapple and Shove takes Dexterity |
| A Monk sends a deflected blow at another | The reaction's choices list each creature in range, the attacker first; `react` is unchanged |
| A Thief casts from a magic item as a Bonus Action | The Fast Hands script also pays for a spell an item casts. So a Thief throws a card as a Bonus Action |
| Parry | One reaction in data, shaped like Shield; four stat blocks |
| Blood Frenzy | Advantage on an attack roll against a creature below its Hit Point maximum |
| The Rug's suffocating | G5 |

## 5. What the player reads

The owner's lines, «ты» in Russian. A name takes its pronoun from the sheet.

| When | English | Russian |
| --- | --- | --- |
| A weapon is worn | The slime eats into your longsword. It strikes a little worse now. Four more blows at the slime, and the sword will be gone. | Слизь въедается в твой длинный меч. Теперь он бьёт чуть хуже. Ещё четыре удара по слизи, и меча не станет. |
| Armour is worn | The slime eats into your chain mail. It protects you a little less now. If the slime touches it five more times, the mail will be gone. | Слизь въедается в твою кольчугу. Теперь она защищает чуть хуже. Если слизь коснётся её ещё пять раз, кольчуги не станет. |
| A Rust Monster touches it | The creature's feelers brush your longsword, and rust runs down the blade. It strikes a little worse now. Four more touches, and the sword will be gone. | Усы твари касаются твоего длинного меча, и по клинку бежит ржавчина. Теперь он бьёт чуть хуже. Ещё четыре касания, и меча не станет. |
| Added to those three when someone in the company knows Mending | Maren can mend the damage with a spell after the fight. (The name is whoever knows it; no companion does today.) | После боя Марен сможет всё починить заклинанием. |
| It is mended | Your longsword is as good as before. | Твой длинный меч снова как прежде. |
| It breaks | Your longsword snaps, eaten through. It is past mending. | Твой длинный меч, изъеденный насквозь, ломается. Починить его уже нельзя. |
| You are inside the cube | You are inside the cube. There is no air, you can barely move, and it burns you again and again. You can try to tear yourself free. A friend beside the cube can try to pull you out. | Ты внутри куба. Дышать нечем, двигаться почти невозможно, и он жжёт тебя снова и снова. Ты можешь попробовать вырваться. Друг рядом с кубом может попробовать тебя вытащить. |
| The option to pull | Pull Kit out of the cube. Your hands will burn even if you fail. | Вытащить Кита из куба. Руки обожжёт, даже если не выйдет. |
| Pulled out | You drag Kit out of the cube, coughing and gasping for air. Your hands are burned. (If he is at 0 Hit Points: "You drag Kit out of the cube. He does not move.") | Ты вытаскиваешь Кита из куба, он кашляет и хватает ртом воздух. Руки обожжены. (If he is at 0 Hit Points: «Ты вытаскиваешь Кита из куба. Он не шевелится.») |
| The spider is away | The spider is gone: not dead, and not fled. You cannot see it or reach it, and it can come back beside any of you. | Паук исчез: он не убит и не сбежал. Его не видно и не достать, а вернуться он может рядом с любым из вас. |
| A card is thrown | You throw a card. It lands face up, and an ogre stands over it for everyone to see. It can hurt nobody: touch it, and your hand goes through. | Ты бросаешь карту. Она ложится картинкой вверх, и над ней встаёт огр, которого видят все. Навредить он не может: тронь его, и рука пройдёт насквозь. |
| The split | Your blade cuts the jelly apart. Now there are two, each smaller and with half the strength. Another cut may do the same to them. | Твой клинок разрубает студень. Теперь их два, каждый меньше, и сил у каждого вдвое меньше. Ещё один удар может разделить и их. |
| Berries | Ten berries lie in your hand. One is eaten in a moment: it closes a scratch and feeds you for a day. By this hour tomorrow the ones left will be gone. | У тебя в ладони десять ягод. Одну можно съесть за мгновение: она затянет царапину и накормит на день. Завтра к этому часу несъеденные исчезнут. |

**Vera**, second read, of these lines before the last change: "Slime and rust ruin my things, so I'd put the sword away and let Ilsa mend it later. If Kit is in the cube, I pull him out and burn my hands. The spider may return, so I'd stay near the others. The ogre is only a picture." Where she became a passenger: "Nowhere. I wouldn't close the laptop, but at 'it will be gone' I might have kept striking, for the wrong reason." Where she stopped believing: "He had no air and was burning. I pictured him coughing and gasping; this one lies there like luggage." After it the lines now name what will be gone and whose touch counts, Kit coughs, a blow replaced «порез», and the jelly is «студень», since she took it for the slime that ate the sword. She has not read those changes; they go to her with the real lines (scope, exit row 7).

**Zoya**, board check: "No board row is broken. None of the nine owed deeds [is paid off]. Lines: the tone holds." Her four fixes are in: the caster that does not aim at the party (I3), the sign before the cube (W6), counted iron taken by a card's effect (§3.1), and a worn thing read as its base (W1). Ilsa as the mender was hers; Stas chose a smith instead. Vera read the lines with Ilsa's name in them.

## 6. Contract

Goals: worn gear needs no new record; a player's type for a creature that is away cannot hold a place; no new command. The engine wire is additive, with three new kinds in `in_plain_sight`, as API-124 added its own.

| Piece | Shape | DM | Owner | Other players |
| --- | --- | --- | --- | --- |
| Sheet `equipment[].wear` | `{steps, left}` | yes | yes | no: the sheet is the owner's |
| Events `item_worn`, `item_mended` | `{actor, item}`, the item it was made from | yes | yes, the count in its text | yes, no count (a pitted blade is seen) |
| State `away` | `[{handle, name, side, health}]`; the DM's creature is as now, with `away: true` | with position | no position | no position |
| Events `went_away`, `came_back` | `{actor}`; `came_back` has `position_ft` | yes | yes | yes |
| `moved` while away | as now | yes | no | no |
| `in_plain_sight` | `engulfed{by}`, `enlarged`, `reduced` | yes | yes | yes: all three are seen |
| Option `pull_out`; Escape from the cube | targets whoever is inside a cube within 5 feet | yes | yes | no, as every option |
| Event `split` | `{from, into}`; the pieces are `<handle>_a`, `_b` | yes | yes | yes |
| Roll kinds `table`, `item_start` | the card or patch drawn; a starting count | full | `table` as any roll; `item_start` no | as the owner |
| Events `items_made`, `items_vanished` | `{actor, item, count}` | yes | yes | yes |
| The caster's sheet: `phantasm` | `{target, position_ft}` while it is held | yes | yes | no |
| `unplaced_illusions[].as`; roster `made` | the drawn name, and 0171's K1 takes a card's effect; `[{item, until}]` | yes | no | no |

No view gains a creature's size: the step is a word. A worn thing's id is seen wherever a whole thing's id is seen now.

**Seat wire (additive).** `SeatPositions` gains `away`, a list of handles. The hash changes, so the table, the menu app and the phone are updated together, between games.

## 7. An AI player, and a company without Mending

- **An AI player** does not remember why its sword is worse. W5 puts the cause, the count and the cure on its sheet, which it reads every turn, and it can change weapons on its own turn (AGT-203). Whether it does is counted in X3.
- **A company without Mending**, which today is every company of ours, goes to a smith (Stas, 2027-01-02). Whether it can also buy another sword is that design's question; until then buying is the merchant milestone's (`things-scope.md` §4).
- **The smith** has his own design and decision, in the next PR. Nothing on this page waits for him.

## 8. When a check fails, and when the model is silent

A failed save or check costs what its rule says, and no more. Nothing waits on the model but the card's mark and a told patch: the draw is in the record first, and an illusion with no mark stays in `unplaced_illusions` until it is laid, as in 0171.

## 9. Out

- **A phantasm on the map, or aimed at a hero.** No tier 1 stat block casts the spell, and MAP-78's caster does not aim it at the party (I3). A mark for one viewer waits for the first that must.
- **Foes that react to an illusion in a fight:** monster policy, as 0171 left it.
- **A second card standing for one thrower:** named in `dropped`.
- **Tokens drawn to size:** no view carries a size.
- **Item instances:** v2 (decision 0154).

## 10. PRs

Each core PR is its own branch off `master`. All run at once, but C2, C3 and C8.

| | PR | Size |
| --- | --- | --- |
| C1 | Worn gear: Gray Ooze, Rust Monster, Mending | L |
| C2 | Split: Ochre Jelly; after the first core PR of Summons, which carries how a creature enters a fight with a given place, Hit Points and size, and leaves it without dying | S |
| C3 | Black Pudding, after C1 and C2 | S |
| C4 | Engulf and suffocating: Gelatinous Cube, the Rug | L |
| C5 | The Ethereal Plane: Phase Spider | M |
| C6 | One size: Enlarge/Reduce, Potion of Growth | M |
| C7 | The table, unless Summons has built it | S |
| C8 | Made things and uses: Goodberry, the Robe, the Deck; after C7 | M |
| C9 | Phantasmal Force | S |
| C10 | The seven clauses, the Javelin's test, the 31 rows that leave | M |
| T1, T2 | Two pins of core, one open at a time across both boxes | S each |
| T3, T4 | Contract, engine and fixtures after each pin: worn gear, split and size; then the cube, away, made things and the card | L each |
| T5 | Lines in both languages, the Narrator's wake lines, the seat's `away`; beside T4 | M |
| T6 | The seeded fights; beside T3 | M |
| A1 | App: the Away tray, a worn thing on the sheet, three words on a token | M |

C1 leaves mending callable without the spell, for the smith. His own PRs are in his design. Rows and prices are Yan's.

## 11. Exit rows

These refine the scope's rows 3, 4, 8 and 5.

| | Row | Lowest layer |
| --- | --- | --- |
| X1 | Two fighters carry a Longsword each. One wears; the other is whole after a give, a drop, a save and a new scene | conformance fixture |
| X2 | No player state, event or text holds the place of a creature that is away; a phone that joins meanwhile lists it under Away | visibility scan and fixture |
| X3 | In the Gray Ooze scene: an AI hero's hits with a worn weapon while another lay in its pack, and whether the slime was told before the first blow | a live run smaller than an exit run |
| X4 | The seeds set a hero who keeps swinging beside one who changes weapon at the second step, and a company that cuts the jelly beside one that does not | test with no model |

## 12. Risks

- **The cube carries its captives.** Core has never moved a held creature. C4 starts with the cheapest test: a cube with two inside moves 15 feet, and all three are where they should be.
- **Four jellies at level 2.** Each bites as the first did. X4 says how often a company that cuts dies of it.
- **The AI hero swings until the sword breaks.** X3 counts it. If so, the option's own line says the sword is nearly gone.

## 13. Questions for Stas

Stas answered all three (scope, §9): the A5E leftovers come after v1.0, gear can be destroyed for good, and a smith mends it. One choice is made here and is easy to turn round: the Robe's unnamed patches are rolled when they are torn off, so each is a surprise (the SRD allows that or rolling them all when the Robe is found).
