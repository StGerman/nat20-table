# Summons («Призыв»): system design

Status: Accepted 2027-01-02 (Stas, 10:27Z: «Да согласен», yes to §16's five questions as recommended). Lev Neiman, 2027-01-01 (UTC; the scope's 2027-01-02 is Jerusalem time), branch `table/summons-scope-and-design` at main 12744a10; fork `StGerman/nat20` `master` at 4eb1188a; contract 1.0.0-dev.132. Scope: `docs/scope/summons-scope.md` (read it first, this page stands on it). The choice of who directs a called creature is decision 0183. Author's read: this page carries no verdict on itself. Zoya's board check and Vera's read of §10 are quoted in §18; Nina's references on choice 1 are in §17.

Added after acceptance, Proposed 2027-01-02: the order in words and Command's own word, [`summons-order-in-words-design.md`](summons-order-in-words-design.md) (section 19; decisions 0187 and 0188). Its 19.3 names the exceptions to O2, O6, exit row 5 and §12.

## 1. Summary

A player can call something to the table and see it there: an owl on the map with their own mark on it, a hammer of light beside the archer, a bear out of a bag. They direct it on their own turn, in the same list as their hero's moves or in the same typed words, and it then does that by the engine's rules until told otherwise. When it goes, the table says why, and nobody tells it again.

The moment a player would retell: "I set my owl on the goblin boss once and never mentioned it again. Two rounds later Torva's axe went in on the better of two dice, and the table said it was my owl's doing. Then the boss turned round and killed the owl."

The question a called creature puts to the player is: what is this one for, this round, and can you afford to lose it there? It is never free. A familiar has a Hit Point or two and takes an hour to call back. The bag's beast takes your Bonus Action for each turn you direct. The hammer takes your Bonus Action and your Concentration.

Nothing is remembered in a prompt. Who answers to whom, what it was last told, where a called thing is and why it went are engine records that state shows at any later round.

## 2. Where this page is narrower than the SRD or the scope

The scope was corrected after this page was drafted (the disk, Initiative, the leftover clauses), so the two agree. What is left to say:

1. **The bag's order is not a standing one.** The SRD sells it for a Bonus Action, for the creature's next turn only. Everything else that "obeys your commands" is ordered for nothing and the order stands (rule O3).
2. **Two defaults, not one.** The SRD gives "its nature" to the bag's creature alone. The python, the raven and the rats "defend themselves and take no other action" (rule O5).
3. **The Troll Limb is called by nobody at tier 1.** What severs it is the Troll, CR 5. It lands as a block.
4. **Spiritual Weapon is ENG-66.** Stas put it in The Godmother as "an effect with a position" on 2026-12-12, for the Cultist Fanatic, and nobody has built it. PR 2 builds it once, for the Fanatic and the Cleric, and closes ENG-66; if The Godmother gets there first, PR 2 takes the sphere alone.
5. **The seven A5E items are not read yet.** Their texts are in neither checkout. PR 7 reads them from the files published on a5esrd.com (Rule 7) and gives each its account clause by clause; one that needs a rule this page lacks comes back as a question.

## 3. Records

| Fact | Who writes it, when | Who reads it | Where the player sees it |
|---|---|---|---|
| Who answers to whom (`called` in state). **New** | The engine, at the call; removed at the end | The policy (whose enemies are its enemies), deeds (whose blow), the fight's end and XP (it is no hero), `load_scene` (it follows its caller), every view, the Narrator, the AI players, Dina, the map | The caller's mark on its token or its mark; a seat line at the call |
| The order it was last given. **New** | The engine, when the caller takes an order option; cleared by rule O3 | The engine, on the creature's turn; the caller's sheet; the DM view | The sheet's line "Now: …"; what it does on its turn |
| Its numbers (`Sheet.called`). **New** | The projection | The caller's player, human or AI; the DM | The caller's own sheet. Everyone else reads a health band |
| A called thing's place: a lasting effect with a place in core, a mark of kind `thing` on the wire. The mark exists (decision 0171) | The engine, at the cast and on each move | The engine (who is within 5 feet), every view, the map | A mark with its name; its line among the caster's moves |
| Why it went (`called_gone`). **New** | The engine, once, at the end | The Narrator (it stops telling it), Dina's new check, the seat | A seat line for the caller and one for the table |
| Whose blow it was: the deed's `by`. Exists | The engine, at the deed: the caller if it was ordered, else the creature | Cards through `if`; a person's `remembers` | The person's card remembers the caller for an ordered blow, the company for another |
| What outlasts a Long Rest (`RosterCharacter.called`). **New** | `save_roster` | The roster's load, so the scene save | The familiar is there when a story opens at its scene |
| Rider and mount (`riding`). **New** | The engine, on mounting and on a fall | Movement, every view, the map | One token for two; the seat line |
| The account of each entry's SRD clauses (`core/tests/data/`). Exists | The entry's author | The account test, Yan's sweep | An entry never does less than its note says |

Cut, each for want of a reader: the disk's place and load; a count of hours until a slain man rises (§6); a list at the table of who has what (`LoopState` gains no field, so the exact save needs nothing new); a called creature's own notes or memory (no agent plays it); its block as a monster record in any player view (Rule 3).

## 4. The three choices

### 4.1 Who decides a called creature's turn

| | The player gets | It costs |
|---|---|---|
| **A. A standing order, given as the caller's own option on the caller's turn; the engine carries it out** (recommended) | One list, one turn. The order is told in the same words or tap as the hero's move, and it keeps working while the player thinks about something else | Five orders, not a free turn: no "fly there, knock the lamp over, come back". A familiar acts on its own count, so the board may have changed when it does |
| B. A prompt of its own each round, answered by its caller | The whole turn, every round | One more wake a creature a round for an AI player; a second turn to play for the human, for a familiar mostly Dodge. A player's tools would submit as a second creature, which Rule 3 forbids as written ("an agent can never choose its viewer") |
| C. The Narrator plays it, as a compelled body (decision 0157) | A show | A Narrator wake a creature a turn; the player's own creature is told to them, not directed by them |

A, with three refinements the SRD asks for: two defaults (rule O5), the bag's one-turn order (rule O3), and no order at all for the hammer and the sphere, which have no turn: their caster moves them with a Bonus Action, as Heat Metal's second burn is taken today. The SRD itself words the Staff of the Python as A: "you can mentally command the snake … or you can issue it a general command". Full options: decision 0183.

### 4.2 Flying forms before Wings

| | The player gets | It costs |
|---|---|---|
| **A. Land them now: a flyer moves at its Fly Speed and is on the ground whenever it is not moving** (recommended, rule V1) | The owl, the raven, the hawk, the bat, four of the Chain's forms, the Silver Raven, and the rust bag whole (its table has an owl) | A familiar that lands can be reached by a sword. Said to the player at the call (§10) |
| B. They wait for Wings | Nothing false on the map | Six of the eleven named familiar forms are left, and three of the Chain's seven; scope litmus line 5 fails |

A, with a fence: V1 is true of any creature with a Fly Speed, but only the blocks this box lands use it. The 54 monsters held for Wings stay held. A foe that cannot stay above a sword's reach is weaker than its Challenge Rating says; a familiar loses little, since it cannot attack and one blow ends it anyway.

### 4.3 Riding

| | The player gets | It costs |
|---|---|---|
| **A. Mounted combat as the SRD writes it for a controlled mount, in the last PRs, which nothing waits on** (recommended, rules R1 to R5) | "I jump on the horse and ride through the gate" is the engine's | A second system in this box: three PRs. Its only reader at levels 1 to 4 is a Paladin with a scroll, or a horse a pack sells: both are MAP-77's to place |
| B. The steed walks beside you | Find Steed lands early | A horse the player cannot sit on: they type the sentence and the world says no. And the steed is built twice |
| C. Find Steed waits | This box is one system | No box owns riding; the spell, the saddle and the barding stay held with no taker, and v1.0 needs the spell |

A. Not B: it is a corridor with a horse's name. I was closest to C, because nobody at tier 1 has the slot; A wins only because riding is five rules and has no other home. v1.0 needs every tier 1 entry met in the world at least once (Stas, 2026-12-24), so MAP-77 must place a scroll or sell a horse in any case. §16 question 3.

### 4.4 The rest of what the ask told me to settle

| Question | Answer | Rule |
|---|---|---|
| The sphere and the weapon | An effect with a place, shown as a mark. A creature with no body would need every system that reads creatures to skip it | P1 to P4 |
| The disk | Told | P5 |
| A familiar's touch; its eyes | The spell's own option lists who the familiar can reach; the eyes are told | F4, F5 |
| Scenes, a night, travel | It goes where its caller goes, by the engine | C5 |
| A saved story | The exact save replays it; the scene save keeps a familiar and a steed, unhurt | T7 |
| Deeds and XP | An ordered blow is its caller's, an unordered one its own; it takes no share and keeps no fight going | C1, C6 |
| Its numbers | On its caller's own sheet | T2 |
| The caller falls or dies | No order stands and it follows its default; a thing ends with Concentration; the steed goes if its caller dies | O3, C4 |
| The others and the Narrator | `called` in every state, a public line at the call and at the end, a check of Dina's | T1, T6 |

## 5. Rules

Each is a statement a test with no model can check. Numbers are SRD 5.2.1's.

**The call (core).**

| Id | Rule |
|---|---|
| C1 | A called creature has one caller and one source. It is of its caller's side and a friend to its caller's friends. It is never a hero: it keeps no fight going, and takes no XP and no share (as allies, rules A5 and A6 of the allies design). |
| C2 | It appears in a free space where its entry says (§6), or the nearest free one; with none, the call is refused and spends nothing. |
| C3 | Its turn comes right after its caller's, with no roll, when its entry says so; a familiar rolls its own Initiative. Called in a fight, it acts from its next place in the order. |
| C4 | It ends at 0 Hit Points, when its time runs out, when its caller dismisses it at the entry's cost, and, only where its entry says so, when its caller calls anew (Find Steed; a familiar changes its form instead, rule F1) or dies. Up to three creatures from one bag stand at once. It leaves what it carried on the ground. Each end logs one `called_gone` with its reason. Nothing else removes it: not a scene change, not its caller falling. A creature that was there before the call and only obeyed (the pipes' rats) is let go instead: it stays on the map with its turns, its Hit Points and no caller, acts as its kind does, and its `called_gone` says `let_go`. |
| C5 | It goes where its caller goes: a `load_scene` that carries the caller carries it, named in `party` or not, and so do `travel` and a night. Its clocks run as its caller's do. |
| C6 | A blow it strikes on its caller's order is its caller's in every deed that blow writes. One it strikes by its default is its own, by its handle, so a person who remembers says "your company was there" and not "by your hand", as for an ally's blow (allies design, rule A7). A check it makes writes its deed by its caller. Its own death writes no deed, unless it is a person a scene placed (`npc`): that one writes `killed_<npc>` as today. |
| C7 | The same kit serves who has no caller: a creature can enter a running fight with no caller, at a named creature's place in the order, on a named creature's side, with Hit Points and a size it is given instead of its block's; and a creature can leave a fight without dying (no death, no loot, no deed). Split, in the long tail, needs all of it. |

**Orders (core decides, the adapter's policy carries out).**

| Id | Rule |
|---|---|
| O1 | An order is an option of the caller: offered on the caller's turn and out of a fight, while the caller is not Incapacitated and the creature is within its entry's range (100 feet for a familiar, 60 for the python). That range is for telling it what to do and never holds back `dismiss`, which is offered at any distance unless the entry asks for touch (the raven). It costs what the entry says: nothing, a Bonus Action (the bag), or the Attack action's one attack (the Chain's `strike`). |
| O2 | Five orders: `attack` (a named enemy, or any), `help` (against a named enemy), `go` (to a creature, an anchor or a spot, and wait there), `heel`, `dismiss`. A creature that cannot attack is not offered `attack`. |
| O3 | An order stands until its caller gives another, until its object is down or gone, or until its caller is Incapacitated or dead. The bag's creature keeps an order for its next turn only. |
| O4 | With an order, on its turn the creature walks as far as the order needs, takes the one action, and ends its turn. After `help`, if leaving provokes no Opportunity Attack (the owl's Flyby), it goes back toward its caller with the movement left. |
| O5 | With none it follows its entry's default. `nature`: the monster policy, against its caller's enemies. `guard`: it walks to its caller's side and stays; there it strikes back at an enemy in its reach that attacked it since its last turn, if it can attack, and otherwise takes Dodge. It never strikes first. Neither default strikes a creature that has yielded (allies design, rule A4). |
| O6 | A called creature's turn opens no prompt and asks no model. |
| O7 | A scripted caller gives no orders. |

**Things (core).**

| Id | Rule |
|---|---|
| P1 | Spiritual Weapon and Flaming Sphere are a lasting effect on their caster with a place within the spell's range. They have no Hit Points, no turn and no space of their own, and nothing targets them. |
| P2 | While one lasts its caster has one more Bonus Action option: move it (the weapon 20 feet, the sphere 30) and, for the weapon, make the melee spell attack against one creature within 5 feet of it: 1d8 and the caster's spellcasting modifier in Force damage, 1d8 more for each slot level above 2. The cast makes the weapon's first attack. |
| P3 | A creature that ends its turn within 5 feet of the sphere makes a Dexterity save against the caster's spell save DC: 2d6 Fire damage, half on a success, 1d6 more for each slot level above 2. Moved into a creature's space, the sphere stops for the turn and that creature saves at once. It sheds Bright Light for 20 feet and Dim Light for 20 more. What it sets alight is the Narrator's to tell. |
| P4 | It is gone with its Concentration or after a minute: the mark, the option and its `called` line go together, with one `called_gone`. |
| P5 | Floating Disk is told: its words on the cast and a named effect on the caster for an hour (New trades' rules N1 and N2), also as a Ritual. |

**Familiars (core).**

| Id | Rule |
|---|---|
| F1 | Find Familiar is cast out of a fight: the engine passes its hour as it passes a Short Rest's, and a Ritual's ten minutes stay the Narrator's. The form is the cast's variant: each Beast of CR 0 core has, but one that only swims. A caster has one familiar; a second cast changes its form. The incense worth 10+ GP is not asked for, as no spell's priced component is in core today. |
| F2 | A familiar is offered no attack and no `attack` order. |
| F3 | Wild Companion is a Magic action that spends a slot or a use of Wild Shape (two forms of one option), with no components; it ends when the druid finishes a Long Rest. Pact of the Chain is a Magic action with no slot, adds its own forms, and adds `strike`: the warlock gives the Attack action's attack to the familiar, which attacks with its Reaction. |
| F4 | While the familiar is within 100 feet with its Reaction unspent, a touch spell of its caster also lists each creature within 5 feet of the familiar, marked `through`. Taken so, it spends the familiar's Reaction and rolls on the caster's numbers. |
| F5 | Seeing through its eyes is a Bonus Action the engine records and the Narrator tells. Out of a fight a check the familiar makes is rolled on its own numbers (`request_check` already takes any creature as its `actor`), and its eyes open nothing by themselves: what a scene keeps behind a check or a price stays behind it, whoever looks. |
| F6 | `dismiss` puts it in its pocket (a Magic action); a second option brings it back within 30 feet (a Magic action). |

**Flyers and riding (core).**

| Id | Rule |
|---|---|
| V1 | Until Wings, a creature with a Fly Speed moves on its turn up to the larger of its Speed and its Fly Speed, and is on the ground whenever it is not moving. Both numbers stand in the block as the SRD prints them. |
| R1 | Mounting and dismounting are the rider's options during their move, each for half the rider's Speed, rounded down. The mount is within 5 feet, willing, at least one size larger, and trained (`trained_mount` on its block: the Otherworldly Steed here). |
| R2 | A mounted rider is in the mount's space and moves only with it: the rider's `move` moves both and spends the mount's movement. |
| R3 | A controlled mount acts on its rider's turn, at its rider's Initiative. Its own action is one of Dash, Disengage and Dodge, offered among the rider's options at no cost to the rider. It may move and act on the turn it is mounted. |
| R4 | When the mount is moved against its will, or rider or mount is knocked Prone, the rider makes a DC 10 Dexterity save or lands Prone in a free space within 5 feet of the mount. |
| R5 | Unridden, the steed is a called creature that acts right after its caller; its one power of the day is one more order. Its numbers read its caller's and the slot's level (the block of SRD page 130). It ends at 0 Hit Points and when its caller dies. While its caller is Incapacitated it protects them: its `guard` strikes back at whoever attacked its caller, too. |

**The table (table tests).**

- T1. Every called creature and thing in a scene has a line in `called` in every view, and none has one after its `called_gone`.
- T2. A viewer who is not the caller reads a health band. The caller reads its Hit Points, Armor Class and Speed on their own sheet's `called` lines and nowhere else. The leak scan covers both. No sheet carries its Challenge Rating, XP or hit dice.
- T3. A creature's orders are in its caller's `legal_actions` and in nobody else's.
- T4. On a seeded fight with a familiar and a bag's creature, the wakes of player agents and the mapping wakes in a round equal those of the same fight without them, with orders given and with none.
- T5. Typed words reach an order through the wake that maps the human's other words today. There is no new wake.
- T6. The Narrator's scene brief lists `called`. Dina flags a called creature or thing told as acting after its `called_gone` (unless it was let go), or doing what no event shows.
- T7. A roster keeps what Find Familiar (not Wild Companion) and Find Steed called, and loads it unhurt beside its caller. Everything else called is gone, or is its item again.

## 6. What each entry lands

"Right after" is rule C3's turn with no roll. An order costs nothing and stands unless the row says otherwise.

| Entry | Calls, and where | Acts | With no order | Ends (besides 0 Hit Points) |
|---|---|---|---|---|
| Find Familiar | a CR 0 Beast's form within 10 feet | own Initiative | guard | the pocket |
| Wild Companion, Pact of the Chain | the same (F3); the Chain adds Quasit, Skeleton, Venomous Snake and, with V1, Imp, Pseudodragon, Sphinx of Wonder, Sprite | own Initiative | guard | the end of a Long Rest (Wild Companion) |
| Bag of Tricks, three colours | a d8 on the bag's table, thrown up to 20 feet; three a dawn | right after; an order is a Bonus Action, for one turn | nature | the next dawn |
| Elemental Gem | its elemental, by the broken gem | right after | guard | an hour; a Bonus Action |
| Silver Raven | a Raven where it is thrown, up to 60 feet | right after | guard | 12 hours, or a Magic action beside it: a figurine again, for two days |
| Staff of the Python | a Giant Constrictor Snake within 10 feet | right after | guard | a Bonus Action: a staff again, whole, in an hour. At 0 Hit Points the staff is destroyed |
| Pipes of the Sewers | playing is a Magic action, and a Bonus Action then spends 1 to 3 charges, a Swarm of Rats for each, which the Narrator places when he judges rats are near (else the charge is wasted); each within 30 feet saves (Wisdom, DC 15) or answers to the piper | own Initiative | guard | never by the pipes: a round in which the piper does not play, or a turn it starts over 30 feet away, lets it go (rule C4); after the second, as after a save made, the pipes cannot sway it for a day |
| Find Steed | the Otherworldly Steed within 30 feet; its type is the cast's variant | right after; ridden, rule R3 | guard | its caller's death |
| Spiritual Weapon, Flaming Sphere | a thing within 60 feet (P1 to P4) | no turn | stays | Concentration |
| Floating Disk | told (P5) | | | an hour |
| Troll Limb | a block; nothing at tier 1 calls it | | nature | |

Leftover clauses. The wight's Zombie and the shadow's Shadow rise hours after the fight, so no turn is theirs: the death leaves a named effect on the corpse, the DM's state shows it, and the Narrator may place the risen one in a later scene with `called_by`. Nobody counts the hours. The Listening Quill's attacks are a thing that strikes once at the end of its owner's turn. The Unliving Rune and the Seeds' shrub and tree are calls like the rows above; their terms are read in PR 7. The Contract's specter goes to Wings with the Specter's own block, which flies and passes through things.

Dropped, each with a note in its account: the choice of a familiar's type (it is Fey; nothing but Divine Sense reads it); dismissing a familiar for good; the Octopus (Water); the sphere's way over a barrier or a pit (Walls); the Earth Elemental's Earth Glide (Walls); the Water Elemental's swimming and Whelm (Water); a mount that ignores its rider (no such block at tier 1).

## 7. Contract

Goals: (1) at any round state says who answers to whom and what it was told, so nobody remembers an event; (2) the caller directs through options they already know how to take, so no client learns a new command; (3) no number of a called creature reaches a view but its caller's own sheet; (4) additive within v1 (Rule 2), but for one enum that grows.

| Change | Type | View (Rule 3) |
|---|---|---|
| `called: Vec<Called>` in state; `Called { handle, by, kind: creature \| thing, name, source }` | new list and struct | public: everyone sees whose owl it is |
| `Sheet.called: Vec<CalledLine>`; `CalledLine { handle, name, hp, hp_max, temp_hp, ac, speed_ft, order?, default, until }`, left out when empty | new optional field and struct | the sheet's owner and the DM |
| Options `order/<handle>/<attack\|help\|go\|heel\|dismiss\|strike>`; `Option.directs: Option<Handle>`, the creature an option directs | new option ids; new optional field | as the option: its actor and the DM |
| `through: Option<Handle>` on an option's target (rule F4) | new optional field | as the option |
| `called { handle, by, source }` and `called_gone { handle, by, reason }`; `reason` is killed, dismissed, ran_out, concentration, replaced, caller_died, rest or let_go (it stays, and answers to nobody) | two new events | public |
| `MarkKind` gains `thing`; such a mark is laid and moved by the engine, and `mark_moved { mark, from, to }` logs a move | new enum value (listed by `check-breaking`); new event | public. Whose it is stands in `called`, so `MarkObserved` gains no field |
| `hit_points` of a called creature also reaches its caller's player (`also`) | wider visibility | DM and the caller |
| `riding: Option<Handle>` on every view of a rider; options `mount/<handle>`, `dismount`, `mount_action/<dash\|disengage\|dodge>`; `mounted { rider, mount }`, `dismounted { rider, mount, reason }` | new optional field, option ids, two events | public |
| `called_by: Option<Handle>` on a scene creature and on `place_creature`, for an NPC's creature | new optional field | no view carries it; `called` shows the result |
| `RosterCharacter.called`, left out when empty | new optional field | the roster is the DM's |

No change for: `Control` (a called creature is `scripted`); the human's typed words and the AI players' tools (an order is an option); the deeds' format (`by` is a handle, as today). `contract/protocol.md` changes in §2 (rule C5; a called creature is no hero), §4.4 (orders), §4.6 (a place right after its caller), §4.10 (`called_by`), §4.24 (a thing's mark), §5 and §6. The seat wire carries `called` and `directs` as it carries `marks`, so its hash changes and the table, the menu app and the phone move together. Fixtures: §15 row 3.

## 8. Carrier for each owed row

No board was given, and this box places nothing in Wend: who calls what, and where a bag or a scroll lies, is MAP-77. Two things touch the board and are not mine to answer: what a familiar is in Wend, and whether a town reacts to a warlock's imp. They go to Zoya with this draft.

## 9. Failure

| Roll or call | Failing it brings |
|---|---|
| An order whose enemy is down, or whose place cannot be reached | The order ends; the creature follows its default, and the caller's seat says so |
| A call with no free space | Refused; nothing is spent |
| The weapon's attack misses; the sphere's save is made | The Bonus Action is spent; no damage, or half |
| Concentration lost | The thing is gone, with its line |
| The rider's save when the mount is shoved | Prone beside the mount, on foot |
| A rat swarm's save made | It behaves as rats do, and the pipes cannot sway it for a day |
| An AI player gives no order | The creature follows its default, every round |
| The Narrator does not map typed words to an order | Back to the human with their options, as today |
| The Narrator does not tell a called creature's turn | The seat prints the events' own lines (§10) |

## 10. The seat's new lines (for Vera, alone)

English first, Russian after the slash. «Волшебник», «Жрец» and «Торва» stand for heroes.

Your wizard calls an owl. You read:

> An owl settles on your shoulder. It does as you say. If it is struck down it vanishes, and you can call it again. / Сова садится тебе на плечо. Она тебя слушается. Если её сразят, она исчезнет, но ты сможешь позвать её снова.
>
> Your owl flies, but between flights it sits low, where a sword can reach it. / Твоя сова летает, но между перелётами сидит низко, и мечом до неё можно достать.

The others read:

> The Wizard has called an owl. / Волшебник призвал сову.

In a fight, under your own moves, the owl has lines of its own. A beast on the ground gets under an enemy's feet instead of in his face:

> Owl: fly in an enemy's face, so a friend strikes surer / Сова: кинуться врагу в лицо, чтобы друг ударил вернее
>
> Owl: fly to a place and wait there / Сова: лететь на место и ждать там
>
> Owl: come back to me / Сова: вернуться ко мне
>
> Owl: hide it until I call it back / Сова: спрятать, пока снова не позову

You set the owl on the goblin boss. On the owl's turn, and then when Torva strikes:

> Your owl flies in the Goblin Boss's face. / Твоя сова кидается в лицо вожаку гоблинов.
>
> Torva hits, and your owl helped. / Торва попадает: помогла твоя сова.

The boss falls, and later the owl is struck:

> The Goblin Boss is down, and your owl comes back to you. / Вожак гоблинов повержен, и сова возвращается к тебе.
>
> Your owl is struck down and vanishes. You can call it again: that takes an hour of quiet. / Твою сову сразили, и она исчезла. Ты сможешь позвать её снова: на это нужен час покоя.

The others read:

> The Wizard's owl is struck down and vanishes. / Сову Волшебника сразили, и она исчезла.

You fall while the owl lives. You are told nothing of it; the others read:

> The Wizard's owl settles beside the Wizard and stays. / Сова Волшебника садится рядом с Волшебником и не улетает.

Your friend is hurt across the yard, and the owl is beside her. One of your lines reads:

> Cure Wounds: through the owl, for Torva / Лечение ран: через сову, для Торвы

On your sheet:

> With you: an owl. Now: flying at the Goblin Boss. / С тобой: сова. Сейчас: кидается на вожака гоблинов.

You throw something from the bag:

> You pull a ball of fur from the bag and throw it. It lands on four paws, a brown bear. Until dawn it is on your side. / Ты достаёшь из сумки пушистый комок и бросаешь. На землю он встаёт четырьмя лапами: это бурый медведь. До рассвета он на твоей стороне.
>
> Bear: set it on an enemy, once. After that it is its own bear again / Медведь: натравить на врага, один раз. Потом он снова сам себе медведь
>
> If you say nothing, the bear fights as a bear does. / Если ты ничего не скажешь, медведь дерётся так, как дерутся медведи.
>
> Dawn comes, and the bear is gone. / Наступает рассвет, и медведя больше нет.

Your cleric casts Spiritual Weapon:

> A hammer of pale light hangs in the air beside the archer. It is yours for a minute, unless a wound or another spell breaks your hold on it. / Рядом с лучником в воздухе повисает молот из бледного света. Он твой на минуту, если рана или другое заклинание не собьёт тебя раньше.
>
> Hammer: move it and strike / Молот: передвинуть и ударить
>
> You lose hold of the hammer, and it goes out. / Ты больше не удерживаешь молот, и он гаснет.

The others read:

> The Cleric's hammer goes out. / Молот Жреца гаснет.

Your wizard rolls a ball of fire:

> Fire: roll it at an enemy / Огонь: катить на врага
>
> The goblin stops too close to your fire, and the flames catch it. / Гоблин остановился слишком близко к твоему огню, и пламя его достало.

You have a steed:

> Get on the horse / Сесть на коня
>
> Get down / Спешиться
>
> You are in the saddle. Now you move as far as the horse can run. / Ты в седле. Теперь ты движешься так далеко, как может проскакать конь.
>
> Horse: gallop, twice its usual distance / Конь: в галоп, вдвое дальше обычного
>
> Your horse staggers, and you come off it onto the ground. / Конь шарахается, и ты вылетаешь из седла на землю.

## 11. What the dock and the map page show

No mockups here; the screens are drawn after this page is read.

- **The dock, on the caller's fight turn.** The hero's lines as today. Under them, one short group for each called creature, headed by its name and its health as the caller's sheet has it, with its order lines. The order that stands has a mark, so the player sees what it will do if they say nothing. The hammer's and the fire's line sits among the hero's own Bonus Action lines, since it spends one. A called creature's own turn puts nothing in the dock but who is acting, as a foe's turn does.
- **The dock, out of a fight.** The same group, with `go`, `heel` and `dismiss`.
- **Who's where.** A called creature is a token like any other in its side's ring, smaller, with its caller's ring colour in a notch on its rim, so "whose" is read without a word; it takes the stand-in figure the map uses today. A called thing is a mark, as a told sound is, with a solid rim instead of a dashed one and its name as the table reads it: "the Cleric's hammer". A rider and a mount are one token: the rider's portrait with the mount's name under it. VoiceOver reads "Owl, the Wizard's, 30 ft north" and "The Cleric's hammer, beside Goblin Archer".
- **The sheet.** One section, "With you", a line for each: the name, its health, what it is doing now, and when it goes.

## 12. Out

- A prompt for the creature's own turn, and the Narrator driving it: decision 0183, options B and C.
- A foe's or an NPC's orders: a scripted caller gives none (O7). MAP-77 may place an NPC's creature with `called_by`.
- Flight above the ground, and the 54 monsters held for it: Wings. The kit under rule P1, an effect with a place, is the one Wings' lasting areas need (Moonbeam is held there and is the sphere without the rolling); Wings takes it, and does not build a second.
- Mounting a creature nobody trained, and a mount that acts for itself: no block at tier 1; a `trained_mount` flag on the Riding Horse comes with the pack that sells one.
- The Octopus; the elementals' traits of other boxes (§6).
- A familiar's type; through its eyes as a change to what the caster may target: notes in `docs/PROGRESS.md`.
- Who in Wend calls what: MAP-77.

## 13. PRs

The rows are in `tasks/summons/` (ENG-66 in `tasks/the-godmother/`). Core PRs branch off `master`, merge with a merge commit, and do not stack across boxes (scope §7).

| PR | Row | Branch | Lands | Waits on |
|---|---|---|---|---|
| 1 | ENG-121 | `core/summons-eng-121-called` | C1 to C7, O1 to O7 as a kit on a bare creature that calls a Wolf; a place in the order right after a named creature. First commit: one test, a wolf told to attack the farther of two foes goes for that one | nothing. C7 with it: the long tail's Split waits on this |
| 2 | ENG-66 | `core/summons-eng-66-things` | P1 to P5: Spiritual Weapon (ENG-66, with the Fanatic's list), Flaming Sphere, Floating Disk, the Listening Quill's attacks | 1 |
| 3 | ENG-122 | `core/summons-eng-122-familiars` | F1 to F6: Find Familiar, Wild Companion, Pact of the Chain, on the forms core has | 1 |
| 4 | MON-31 | `core/summons-mon-31-flyers` | V1; Bat, Hawk, Owl, Raven | 3 |
| 5 | MON-32 | `core/summons-mon-32-chain-forms` | Imp, Pseudodragon, Sphinx of Wonder, Sprite, by the bestiary's rules | 4 |
| 6 | ITM-22 | `core/summons-itm-22-items` | The roll on a table, if the long tail has not landed it; the three bags, the Staff of the Python, the Silver Raven, the Pipes of the Sewers; the Troll Limb | 1, 4 |
| 7 | ITM-23 | `core/summons-itm-23-gem-a5e-clauses` | The Elemental Gem with its four elementals; the seven A5E items; the leftover clauses of §6; Shark Telepathy's seed line renamed to Water, the Contract's to Wings | 6 |
| 8 | ENG-123 | `core/summons-eng-123-riding` | R1 to R5, the Otherworldly Steed, Find Steed, the saddle and the barding | 1 |
| 9 | API-139 | `table/summons-api-139-pin-and-wire` | The pin after 1 to 3; §7's rows but riding, under Rule 1, with the familiar and the thing fixtures; the policy reads an order before its own; T1 to T3, T7 | 1 to 3 |
| 10 | AGT-228 | `table/summons-agt-228-seat-and-agents` | §10's lines with Vera's answer; the `dm` paragraph and the `player` part; Dina's check (T6); T4, T5; Russian names | 9 |
| 11 | API-140 | `table/summons-api-140-pin-items` | The pin after 4 to 7; the bag's fixture; exit row 1 | 4 to 7 |
| 12 | CON-165 | `app/called-on-the-map-and-dock` (nat20-app) | §11 but riding, against the canvas | 9; the screens drawn and accepted |
| 13 | AGT-229 | `table/summons-agt-229-live-scene` | Exit rows 9 and 10, in the body | 10, 11 |
| 14 | API-141 | `table/summons-api-141-pin-riding` | The pin after 8; `riding` and its options and events under Rule 1; the steed's fixture | 8, 9 |
| 15 | CON-166 | `app/rider-and-mount` (nat20-app) | One token for two; the mount's lines in the dock | 14 |

The pin in PRs 9, 11 and 14 goes first as a PR of its own (Rule 5), so 18 are opened in all. 15 pieces: 8 core, 5 table, 2 app, and none in the studio: MAP-77 places. PR 5 and PR 7 split by block if a review asks.

## 14. Risks

1. **Five orders may be too few, and only the human will feel it.** "Cat, knock the lamp over", typed in a fight, gets the options back; out of a fight the Narrator tells it freely. Cheapest test: exit row 10, sixteen typed phrases against a seeded fight, before the live scene.
2. **An AI player never gives an order,** and a familiar that sits by its wizard all fight is a system nobody feels. Cheapest test: the live scene's "at least one order"; if it fails, the `player` part changes, not the mechanism.
3. **The Narrator tells a creature that is gone.** The record is there; whether he reads it is what Dina's check and the live scene are for.
4. **Riding is a second system in a box that should have one.** It is last, and nothing waits on it.

Not checked: the A5E items' texts (§2 item 5).

## 15. Exit rows

The scope's eight, refined, and two more. Each names its lowest layer (decision 0080).

1. Every entry of §6 has an account of each SRD clause: carried, told, or dropped with its box. No `held` or `dropped` line in core's seeds names Summons: core test, no model.
2. Every rule in §5's core tables has its test: core test, no model.
3. Four fixtures replay: a familiar (called, told to help, its help spent in a friend's roll, killed); a bag's creature (rolled, a second one pulled while the first still stands, one ordered turn, one by its nature, a kill on the order whose deed names the caller, and one by its nature whose deed does not); a thing (cast, moved, lost with Concentration); a steed (mounted, moved, a fall): table test, no model.
4. T1 to T3 pass and the leak scan is clean with called creatures in it: table test, no model.
5. T4: no wake is added, with orders or without: table test, no model.
6. T7 and C5: a familiar crosses a scene change, a night and a scene save; a Spiritual Weapon does not cross a scene change: table test, no model.
7. The screens with a called creature match the canvas: app snapshot tests, then a person.
8. Vera has read §10, and the lines as merged carry her answer: a person.
9. One live scene, all AI, the party at level 3: a made Wizard calls a familiar before the fight, a Cleric casts Spiritual Weapon in it, against the Mill's goblins. Each gives at least one order or move to what they called and loses it; Dina flags nothing of the new rules, her new check included: a live run smaller than a full run.
10. The scope's six litmus phrases and ten more, typed at a seeded fight, reach the option they mean through the mapping wake; the count is in PR 13's body and Stas has read it: a live run smaller than the exit run, then a person.

Recommended, not a row: Stas plays one scene with a familiar of his own.

## 16. Decisions for Stas

Answered 2027-01-02: yes to all five as recommended (Stas: «Да согласен»). The questions stay as they were put.

1. **A called creature follows a standing order that its caller gives as one of their own options, and the engine carries it out (decision 0183)?** Recommendation: yes. The other answers: a prompt of its own (B) adds a wake a creature a round, a second turn for the human, and a change to Rule 3's "an agent never chooses its viewer"; the Narrator (C) adds a Narrator wake a creature a turn and takes the creature out of the player's hands. Either drops rules O1 to O6 and exit row 5.
2. **Flyers land now on rule V1, for the eight blocks of PRs 4 and 5 and the Air Elemental only?** Recommendation: yes. Cost: a familiar on the ground can be hit. The other answer: PRs 4 and 5 wait for Wings, the rust bag and the Silver Raven with them, and the litmus owl becomes a cat.
3. **Riding here, last, for a controlled mount only (rules R1 to R5)?** Recommendation: yes. The other answers: a steed that only walks beside you (B) lands sooner and is built again later; Find Steed waits (C), needs a box that does not exist, and makes this one 12 PRs instead of 15.
4. **A warlock's Imp, Quasit, Sprite, Pseudodragon or Sphinx obeys in a fight and has a voice outside it?** By the bible these are persons: they want something and have a name. Recommendation: it obeys every order, as the SRD says, and the Narrator speaks for it and may have it grumble, never refuse. Zoya would let it refuse an order, with the Narrator saying why. That costs a Narrator wake on each order and takes the creature out of the player's hands where the SRD gives it to them.
5. **Rules this page follows where CLAUDE.md and the SRD are silent; say no to any.** (a) A called creature's numbers go on its caller's own sheet and on no other view, as a form's do. (b) The engine carries a called creature with its caller; nobody has to name it. (c) A blow on the caller's order is the caller's in every deed; one it strikes unasked is its own, and people then say "your company was there" (Zoya's choice, with the allies' rule). (d) Where the SRD says "obeys your commands" and names no default, the default is `guard`. (e) The Narrator judges whether rats are near, what the sphere sets alight and what fits on the disk; nothing counts them. (f) The Floating Disk is told, like Unseen Servant, with no place on the map.

## 17. References on choice 1 (Nina)

Her question: how one player, choosing whole-line moves, directs a second creature: by an order (A), by its own turn (B), or by a switch between "me" and "it" in the same panel. Her finding: no platform rule on it, and no study that compares them; orders have clear precedents in games, and what an extra turn costs is opinion, not measurement. Opened by the thread too, but for Apple's page and Nielsen Norman Group's:

- Example, for A: [Minion, Pathfinder 2e](https://2e.aonprd.com/Traits.aspx?ID=109&NoRedirect=1). It acts on your turn when you command it; "If given no commands, minions use no actions except to defend themselves or to escape obvious harm." That is this page's `guard`. Theirs costs an action each round and does not stand.
- Study, for typed orders: [F.A.C.U.L.](https://arxiv.org/pdf/2511.13112), 24 players of a shooter, the authors' own system, "preliminary". Orders in the player's words were preferred to a wheel of fixed commands, which "consistently ranks lowest in most aspects". It speaks against A wherever a typed order finds none of the five: exit row 10 counts that.
- Example, against leaving it alone: [the makers of Dragon Quest I & II HD-2D](https://automaton-media.com/en/?p=53659): "For bosses and tough enemies, it might be better to take control." The player can change the order every round for nothing, which is this page's answer.
- Advice, for the dock: [Modes, Nielsen Norman Group](https://nngroup.com/articles/modes/): "at least two visual indicators" of who is being directed. §11 heads the group with the creature's name and health, and each line begins with its name.
- Rule, against the switch: [Segmented controls, Apple](https://developer.apple.com/design/human-interface-guidelines/segmented-controls): a switch shows a selection and should not hold the actions. The dock has no switch.

## 18. Zoya and Vera

**Zoya, the board of Wend with this draft among her files, 2027-01-01, verbatim:**

> **Board of Wend, read against the Summons draft. Zoya.**
>
> **1. The board.** It pays none of the nine owed deeds in `deeds.md`, and it strikes none.
> - Helps: Goran, "a horseman without a horse" (Midwend; his Host is MAP-82's). Riding gives that line its first possible pay-off.
> - Touches: Mother Sedge, who already has a crow that follows wagons for a mile. She could be MAP-77's caster, with no new person.
> - Strains: `sedge_charm`, `mercy_to_yielded`, and Gaspar's Imp (MAP-84). See 3.
>
> **2. Your two questions.**
> - **A familiar in Wend** is a beast somebody keeps. Sedge calls none of hers magic. Nobody explains why it vanishes when struck (World 2). That covers the beast forms only. Imp, Quasit and Sphinx of Wonder are a fiend or a celestial, so they are persons (World 8). Sprite and Pseudodragon can be spoken to, so I count them too (World 3). A person wants something, has a name, and can object to an order.
> - **A town and an imp:** no, a town does not react. Gaspar is a devil with a notary's practice, and people queue. Only whoever saw it reacts (Consequence 2), and only if a scene writes the deed. The draft writes none, so MAP-77 and MAP-84 owe it.
>
> **3. Rules that cheapen or block.**
> - **F5, cheap.** In `barrow_lights`, looking risks Exhaustion, and Sedge's charm is the safe way. An owl looks for nothing.
> - **C6, blocks.** "Its own death writes no deed." Kill Gaspar's Imp and nobody remembers, though `killed_benno` has a reader.
> - **C6, false.** A bag's bear with no order kills Col, and Lukas hears «погиб от твоей руки» ("died by your hand"). That is a fault the player never played (Guardrail 8).
> - **C6, silent.** A check's deed goes to whoever rolled it, so the owl gets the credit, not its caller.
> - **O3, O5, silent.** Nothing says a yielded creature is no target. Allies rule A4 does.
>
> **4. Change before Stas reads it.**
> 1. F5: what a scene puts behind a check or a price stays there, whoever's eyes look.
> 2. C6: a called person's death writes `killed_<id>`. A familiar's check is its caller's.
> 3. O5: copy A4's line on the yielded.
> 4. Ask Stas, a kill by an unordered beast: **A**, the caller's; **B**, the company's ("Col died, and your company was there"). I keep B: that line is already written, and it is true.
> 5. Ask Stas, Chain forms that are persons: **A**, they obey like beasts; **B**, they may refuse, and the Narrator says why. I keep B (World 3).

Taken: her points 1 to 3 (rules F5, C6, O5) and option B of point 4 (rule C6). Her point 5 goes to Stas with the other answer recommended (§16 question 4). What a familiar is in Wend, who reacts to the Imp and whether Mother Sedge calls one go to MAP-77 and MAP-84.

**Vera, §10 as first drafted, 2027-01-01, verbatim:**

> **1. What I understood (Что я поняла)**
>
> I am a wizard, and later a cleric, and I have helpers: an owl, a bear out of a bag, a hammer of light, a ball of fire, a horse. Each has a few orders I can pick. The owl distracts an enemy so that my friend hits more easily, or waits somewhere, or comes back. It can also carry my healing to a friend who is far off. If it is hit, it disappears and I can have it back later. The bear manages without me. The hammer needs my attention.
>
> Next I would send the owl at the boss, let Torva hit him, then call the owl back before someone reaches it with a sword.
>
> **2. What I would ask aloud (Что я бы переспросила вслух)**
>
> - "until it is killed or you send it away" / "пока её не убьют", and later "Your owl is struck and vanishes. You can call it again". So did it die or not? I thought killed meant gone for good.
> - "send it away for now" / "отпустить на время". Where does it go, and how do I get it back? The first line made sending it away sound like the end.
> - "when you have a quiet hour" / "когда выдастся спокойный час". A real hour, or just "later, when it's calm"? I took it as a figure of speech.
> - "The Wizard has called an owl." / "Волшебник призвал сову." I am the wizard. Who is being told this? I guessed the others at the table. Same with "The Wizard's owl vanishes" and "The Cleric's hammer goes out."
> - "You are down." / "Ты без сознания." These are two different things. In English I have fallen over; in Russian I am unconscious.
> - "for this turn" / "на этот ход". And next turn? I suppose it does as it likes again.
> - "The goblin ends its turn beside your fire" / "заканчивает ход рядом с твоим огнём". Does it burn only if it stops there, and not if it runs past? I think so, but I am guessing.
> - "cover twice the ground" / "вдвое дальше". Twice as far as what? As the horse usually goes, I suppose.
> - "while you keep your mind on it" / "пока ты удерживаешь на нём внимание". What would make me lose it? I thought I had to press something each time.
>
> **3. Where I became a passenger (Где я стала пассажиром)**
>
> I would not close the laptop. The nearest I came was at the horse: "The horse is thrown aside and you fall." Something happened to me, I don't know what did it, and there was nothing for me to choose. With the bear I would also stop choosing, since "If you say nothing, the bear fights as a bear does", and I would let it.
>
> **4. Where it got dull (Где стало скучно)**
>
> Skimmed: "Your owl harries the Goblin Boss: the next blow against him is surer." It repeats the order I have just read, "so a friend's next blow lands surer", and then comes "Torva's blow". Blow, blow, blow, and "surer" twice. In Russian it is "следующий удар", "следующий удар", "удар попал".
>
> Read twice:
> - "Your owl's help went into Torva's blow: a hit." Help poured into a blow, like milk into tea.
> - "удар попал". The ear waits for "попал куда?"
> - "you fall. You are on the ground beside it." / "ты падаешь. Ты лежишь на земле". I had already understood that I fell.
> - "The Wizard's owl vanishes", straight after "Your owl is struck and vanishes."
>
> Smiled: "If you say nothing, the bear fights as a bear does." / "медведь дерётся так, как дерутся медведи." Also "Dawn comes, and the bear is gone."
>
> **5. Where I stopped believing (Где я не поверила)**
>
> - "it comes down after every flight. On the ground a sword can reach it." / "после каждого перелёта садится. На земле до неё можно достать мечом." An owl goes to a beam, a branch, a wall. I pictured it standing on the floor among the boots like a hen.
> - "Your owl has nothing left to do and comes back to you." / "Сове больше нечего делать". That is a bored clerk at the end of a shift. I pictured the bird simply lifting off and coming back.
> - "Твою сову ударили". Somebody slapped her. In English "is struck" passes; in Russian I hear an offended person, not a bird under a sword.
> - "мешает вожаку гоблинов". The English owl goes for his face. The Russian one is underfoot in the kitchen.
> - "You are down. Your owl comes to your side and stays there." / "Ты без сознания. Сова подлетает". If I am unconscious, who sees the owl arrive? The Russian trips on this harder.
> - "Он падает на землю бурым медведем." I saw a bear dropped on the ground from a height, flat. In English "It lands as a brown bear" I saw it on its paws.
> - "The horse is thrown aside and you fall." / "Коня отбрасывает в сторону". Half a ton of horse, thrown by nobody, without a sound or a kick of the legs. A toy horse swept off a table.
> - "The goblin ends its turn beside your fire and is burned." / "получает ожог". A living thing flinches from fire. This one stands and waits for it, and in Russian the burn is then entered in a hospital record.
>
> The hammer I believed in both languages.

§10 above is rewritten on her answer: an owl that sits low instead of standing on the floor, no "struck" without a blow's end, one meaning for "down", the hour said as an hour, what breaks the hold on the hammer, a goblin that stopped too near, the horse's own stagger, and the lines the others read set apart. "For Torva" and "fights as a bear does" stand. She reads the lines again as they are merged (§15 row 8).

## Sources

- SRD 5.2.1 (CC-BY-4.0): the five spells and the Otherworldly Steed (page 130), Wild Companion, Pact of the Chain, Mounted Combat, the five items, the Troll Limb.
- Fork at 4eb1188a: `core/src/engine/encounter.rs`, `core/src/systems/{control,compelled,swarm}.rs`, `assets/registries/spells/heat_metal_again.json`, the seeds under `core/tests/data/`.
- This repo at 12744a10: `adapter/game.rs` (`advance`, `scripted_action`, `hold_action`), `adapter/game/{compelled,marks}.rs`, `table_loop/{human,keep}.rs`, `contract/protocol.md`.
- `allies-in-fights-system-design.md` (rules A4 to A6), `illusion-on-the-map-design.md`, `saves-design.md`, `new-trades-design.md` (rules N1, N2); decisions 0069, 0080, 0157, 0171, 0176.
