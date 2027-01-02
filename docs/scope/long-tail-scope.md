# The long tail («Мелкие правила»): scope

Status: Accepted 2027-01-02 on Stas's answers to §9 (09:49Z). Drafted the same day on main 3e9ba2d at Stas's word (2027-01-01, 22:26Z: «Призыв и мелкие правила» first among the rule-bound boxes). The system design is `docs/design/long-tail-design.md`, with decision 0185, in the same PR. No number (decision 0085).
Inputs: `tasks/long-tail/milestone.md`; what core itself says it leaves out, `held` and `dropped` in `core/tests/data/` of the fork at 4eb1188; the SRD 5.2.1 pages of each entry; `tasks/backlog/ITM-15.md`; `tasks/tier-one-in-the-world/MAP-78.md`.

## 1. Goal

The last small rules of SRD tier 1 work in the engine, so that a slime splits under a sword, a rust monster eats the sword, and a hero can shrink a wolf, make ten berries or throw a card that becomes an ogre.

## 2. Half of the old list is already built

The box was listed on 2026-12-11. Checked against the fork today:

| On the old list | Today |
|---|---|
| Metamagic | Done: all ten options (ENG-85, New trades) |
| Possession | Done: the Compelled rule (ENG-93). Only the Ghost, which flies, is missing |
| Engulf | Half: a creature can be swallowed (Giant Toad, Giant Frog) and a charge can go through others (Centaur Trooper). Being carried along and pulled out is missing |
| Size change | Half: a form sets a size. Growing or shrinking by one step is missing |
| Illusion | Half: a told illusion has a place on the map (decision 0171). One that a single creature sees, and one from an item, are missing |
| Create item, split, item damage, incorporeal, ethereal | Missing |
| Climb and jump | Out: with the walls (Stas, 2027-01-01, 22:35Z) |

## 3. In

Twelve SRD entries that are in no other box, and the rules they need.

| Rule | What lands with it |
|---|---|
| **Worn gear.** A corroded weapon or armour loses 1 at a time and breaks at the end | Gray Ooze, Rust Monster; half of the Black Pudding; Mending starts to mend |
| **Split.** A slime cut by a sword becomes two | Ochre Jelly, Black Pudding |
| **Engulf.** The cube rolls over people, carries them, and a friend can pull them out; with it, suffocating | Gelatinous Cube; the Animated Rug's Smother, whose suffocating was left out |
| **The Ethereal Plane.** A creature steps out of the world and back | Phase Spider |
| **One size up or down** | Enlarge/Reduce, Potion of Growth |
| **Things made by magic**, which can also vanish | Goodberry, Robe of Useful Items |
| **A table the engine rolls on** | Robe of Useful Items, Deck of Illusions |
| **An illusion for one pair of eyes, and one from an item** | Phantasmal Force, Deck of Illusions |

And seven clauses that core left out of things already in the game:

- **Heroes:** a Druid changes one known form after a Long Rest; a Monk grapples and shoves with Dexterity; a Monk sends a deflected blow at someone other than the attacker; a Thief casts from a magic item as a Bonus Action.
- **Foes:** Parry for the Noble, Knight, Bandit Captain and Warrior Veteran; the Sahuagin Warrior's Blood Frenzy; the Rug's suffocating, above.

## 4. Out

- **Climb and jump**, and squeezing through a one-inch gap (Amorphous, Swarm): the walls. 8 stat-block clauses go with them.
- **Ghost, Specter, Will-o'-Wisp, and moving through bodies and walls:** Wings. All three fly, so the rule would wait here with nobody to use it. The Quasit's Shape-Shift (one shape is a bat) and the Priest's Spirit Guardians (a zone) go there too.
- **Creatures that are called:** Summons. Two patches of the Robe (a Riding Horse, two Mastiffs) come in through its kit in a second step; the Narrator tells them until then.
- **20 stat-block clauses that stay told by the Narrator.** They were marked `long-tail`; this page closes them as `none`: burrowing and tunnels (4), Magic Resistance against magic that is not a spell (4), three spells of the Lamia and one of the Priest above level 2, the Dryad's Tree Stride, the Mule's load, setting objects alight or sticking to them (3), the Basilisk's own reflection, the daily worsening of the Mummy's curse and the Death Dog's bite (2: no cure exists at these levels, so a hero would be dead on their feet with nothing to do about it).
- **Gear dropped or worn in a Beast's shape:** it merges with the body, as now. The SRD lets the Druid choose; core keeps one of its three answers.
- **Spells above level 2.**
- **The A5E leftovers:** after v1.0 (§9, answer 1).

## 5. What Stas would type

| He writes | Today | After |
|---|---|---|
| "I cut the jelly in half" | There is no jelly | Two jellies, each with half of what was left |
| "It is eating my sword. I put it away and use the torch" | The Narrator can only say so | The sword is worse by one, the sheet says so, the torch in your hand can be eaten next |
| "I grab Kit by the collar and pull him out" | No such move | An Athletics check: Kit is out if it succeeds, and your hands burn either way |
| "I make the wolf small" (a hero of level 3 with the spell) | No such spell | The wolf saves, or it is a small wolf that bites for less |
| "I throw a card at their feet" | The Narrator says what he likes | The engine draws: an ogre stands there, everyone sees it, and it can hurt nobody |

5 of 5 get an answer, so the box clears the litmus. Would Vera get through this alone? The two risky places are gear that wears out (she must be told in words, before it can break, what the slime does and what mends it) and a foe that disappears in the middle of a fight (the map must say it is gone, not lost). Her read of those lines is exit row 7.

## 6. Exit criterion

Each row names its lowest layer (decision 0080).

1. Each of the 12 entries is in core, every SRD clause tested or named in `dropped` with its reason; no `held` or `dropped` in core names the long tail any more: core test.
2. Each of the seven clauses of §3 has its test, Parry on all four stat blocks (three of them say `none` in core today), and the 31 that leave name their new box or `none`. The thrown Javelin of the Ogre and the Guard Captain, held here too, gets its test: throwing a weapon came in with Things: core test.
3. Worn gear survives being given, dropped, picked up, saved and carried into the next scene, nobody can wash it off by handing it round, and another hero's sword of the same kind stays whole: conformance fixture.
4. A player's view never shows where an ethereal creature is, or that a card's ogre is an illusion before the game has told it: visibility scan and fixture.
5. Two hundred seeded fights of a level 2 and a level 3 company against each of the six monsters, with and without the rule that is new, reported in the PR: test with no model.
6. Every new option, thing and condition has its line in English and Russian: table test.
7. Vera reads the new lines (worn gear, the cube, the vanished spider, the card): a person.
8. Two short all-AI scenes, one with the Gray Ooze and the Ochre Jelly, one with the card and the shrunken wolf: the Narrator contradicts the engine nowhere (Dina): a live run smaller than an exit run.
9. The app shows that a creature is enlarged or reduced, a worn thing and a creature that is away, next to the canvas, light and dark: app test and screenshots.

No full game and no hours of Stas at the table. Placing the twelve in Wend is MAP-78, MAP-79 and MAP-82, not this box. MAP-83 (the Ghost, the Specter) and MAP-85 (the Will-o'-Wisp) wait on Wings and no longer on this box.

## 7. With Summons

Agreed between the two threads on 2027-01-01 and 02:

- Summons brings whoever is called and directed, and the kit for a creature that enters a fight with an owner. Its first core PR also carries what Split needs: a creature that enters a running fight with no caller, at a named creature's place in the order, with given Hit Points and size, and one that leaves without dying. Split uses it and builds nothing of its own there.
- Each core PR is its own branch off `master`; nothing stacks across the boxes. One table pin PR is open at a time across both, and who opens it tells the other. Whoever merges second renumbers the contract version.
- The table the engine rolls on is one piece in core, built by whoever gets there first.
- Decision numbers: 0183 Summons, 0185 here.

## 8. Cost

- Stas: one read with `/lgtm` (this page and the design, one PR), the answers below, 0 hours at the table.
- Work: the design's PR list prices it.

## 9. Stas's answers

Asked 2027-01-01, answered 2027-01-02, 09:49Z. The questions stand as they were asked.

1. **The A5E leftovers: now or after v1.0?** Twelve items from the other rulebook wait here, such as the Seven-Sided Coin, the Hungry Quasit and a bottle of ether, with small parts of about ten more. Nearly each one needs a rule of its own. The gate for v1.0 is the SRD; A5E is not in it. Recommendation: after v1.0. If now, the box grows by about a half. **Stas: «Да»: after v1.0.**
2. **Can a hero's sword or armour be destroyed for good?** By the SRD yes: a plain weapon after five bites, chain mail after six touches, leather at the first touch, because it gives so little to begin with. Magic things are safe. Recommendation: yes, by the book, with the Narrator showing what the slime does before the first blow. **Stas: «Да, по SRD».**
3. **How does a company mend its gear?** The Mending cantrip does it, and no companion knows it today; only some of the templates for the player's own hero do. A smith who mends for coin would be the first shop in the game, built for three monsters. Recommendation: no smith until the merchant milestone; Ilsa learns Mending in place of Ray of Frost. She is the company's quartermaster, so its gear is her business, and two attack cantrips remain (Zoya's choice). A company that Ilsa has left mends nothing. **Stas: «Делаем кузнеца в v1»: against the recommendation, a smith comes in v1.** Ilsa's cantrips stay as they are. How the smith works has its own design, in the next PR; the rules on this page don't wait for it.
