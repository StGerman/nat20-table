# 0174. Six mechanics that never worked at the table: fire by the rules, taking by name, one deed before a fight, foes that come, XP by how each foe ended, a knot on the record

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Stas, in his own messages in the project thread on 2026-12-29 (no cards): picks 1 A, 2 B, 3 A, 4 B, 5 half and 6 B; then, the same evening, that oil which takes fire sets its wearer burning, and that surprise follows the 2024 rules. The six questions left in the design's §15 he answered that night with «Ок»: every default stands.

## Context

In Stas's game of *The Silent Mill* (`the_silent_mill-2026-12-28T19-46-29-542Z`) six things were asked for and none worked. Checked on main 3c8032e, core 6b64abf4, studio fa704a2:

- Kit's Bless, declared at the signal, was dropped: `start_combat` rolls Initiative at once. Two surprised goblins shot first.
- A torch can only be lit. Core's PROGRESS says "Attacking with a burning Torch is not implemented". Oil and Burning are in core; putting a fire out with water is not.
- The Mill is format 1, and only a format 2 pack's Narrator has `loot` (`GOODS_SINCE`). Bren's own gold piece stayed on a dead goblin's belt.
- A scripted foe with nothing in reach ends its turn (`choose_attack`). Two rats did so for four rounds.
- `award_xp` pays only a fight the party won. A truce with those rats paid nothing for six dead foes worth 450 XP.
- Snitt was told as tied while the rope lay on the post. The knot lives in the Narrator's `remember` (decision 0034) and in the scene's prose; core's Rope and Manacles are narrated only.

Two accepted decisions bound the answers. Decision 0057 item 3 allows a rule of ours beyond the SRD only as a labelled variant, switched on per campaign in `campaign.json`; no variant rule exists in code yet, and the Mill has no `campaign.json`. Decision 0152 lets the A5E SRD in, and says SRD 5.2.1 wins where the two meet.

## Options

The letter beside a chosen option is Stas's own from the thread. The others are named, not lettered: the thread's cards are not in the repository.

### 1. Fire

#### Only what the rules have: a torch strikes, oil, fire (his 1 A)
- Pro: the SRD's own numbers, and core already holds oil and Burning. One new action.
- Con: by the SRD alone a torch on oil is 5 damage once and nothing burns.

#### A general improvised action, burning ground
- Pro: answers "I set it alight" for anything.
- Con: no rule to roll it by; the Narrator would rule the outcome (Rule 4). Burning ground needs core's zones.

#### Within 1 A: oil that takes fire starts burning (his answer, 2026-12-29)
- Pro: it is what the player meant by lighting someone covered in oil.
- Con: ours, not the SRD's. Decision 0057 item 3 has such a rule labelled and switched on per campaign. A rule met in one pack and not the next reads as a bug, so this one is on everywhere.

#### Within 1 A: how a fire is put out (the first, his «Ок»)
- Drop and roll (SRD, in core), and water or a blanket at hand (SRD's "doused, submerged, or suffocated"): no con but an action each.
- Beat it out standing on a DC 14 Dexterity check (A5E): a second variant, since the SRD has its own rule here.
- A save each turn: in none of the SRD, A5E or BG3.

### 2. Taking from the fallen

#### The Narrator names what is on the body; the player says what they take (his 2 B)
- Pro: what the player did comes back with its name on it. The purse works in the Mill with no pack change.
- Con: a scene's `carries` is DM-only until it moves, so naming needs a public `search` event (Rule 3).

#### Take everything, as `loot` does now
- Pro: no contract change.
- Con: the player never hears what was there before it is on a sheet.

#### The Narrator fills the pockets (API-69)
- Pro: every body holds something.
- Con: not built; and things the Narrator invents are not what the party did.

### 3. A deed before a fight

#### One preparation each before Initiative; a strike waits (his 3 A)
- Pro: what was declared is not lost. The engine already takes a hero's option out of a fight and refuses one aimed at an enemy.
- Con: the beat before a fight gets longer. A spoken spell needs a check, or a surprise costs nothing to keep.

#### Within his 3 A: only when the party surprises the foes (Zoya's advice, his «Ок»)
- Pro: under drawn bows a free deed for each hero would take the threat out of the scene.
- Con: a run declared in front of the enemy is a first turn, not a preparation.

#### Nothing before Initiative, as now
- Pro: fastest.
- Con: this run.

#### Surprise takes the whole first turn (A5E, BG3)
- Pro: surprise is felt.
- Con: it meets an SRD 5.2.1 rule, so Rule 7 and 0152 would need amending. Stas kept the 2024 rule.

### 4. A foe out of reach

#### It walks to the party at full speed, Dash included; a posted guard stays (his 4 B)
- Pro: no fight stalls on foes that stand and pass.
- Con: fights get harder. An author marks a guard in the scene file.

#### It ends its turn, as now
- Con: four rounds of rats, and a truce nobody chose.

#### Morale: it may run or yield
- Con: a second policy and its own design. Not here.

### 5. Experience

#### Full for the killed, the surrendered and the unconscious; half, once, for one that left or still stands; the rest if it comes back and loses (his "half")
- Pro: a truce no longer forfeits the fight. Letting them go is a choice with a price.
- Con: a rout pays less than today. One record a foe, kept for the session.

#### A third
- Con: no source found for it.

#### The same for a deal as for a fight (BG3)
- Con: letting go costs nothing, so it is no choice.

#### As now: full on `fled`, nothing on a truce
- Con: this run.

### 6. A captive

#### "Tied" is a record: who and with what; no roll for one who surrendered; the party is asked what becomes of them (his 6 B)
- Pro: the engine holds it, every view shows it, the judge can check it. Core's Net is the same shape already.
- Con: four core actions and one field. One rope can tie two captives until items have instances (0154).

#### The Narrator remembers it, as now
- Con: this run. The study cited in the design found a model DM sometimes forgets to write the record.

## Decision

Stas's six picks, carried as `docs/design/what-never-worked-design.md` has them: rules F, T, P, W, X and C. Each takes the smallest carrier: an option, a field or an event on what the engine already holds. Core owns every rule on a creature; the table owns who is asked and when, and the monster policy.

Oil that takes fire sets its wearer burning at every table. This record amends decision 0057 item 3 for it: a rule of ours beyond the SRD may be on for every table when the decision that accepts it says so. It keeps its label, and it lives in core because it acts on a creature.

By his «Ок» to the six defaults: no standing check to beat out a fire; a burning scripted foe drops and rolls at once; a foe that struck nobody still pays half; a fight the scenario ends pays in full for the fallen and nothing for the standing; one preparation only when the party surprises the foes; a failed noise check takes away even a surprise a deed earned.

## Consequences

- Core: a torch strike, a fire put out with water or a blanket, oil that sets its wearer burning, and binding with Rope and Manacles.
- Contract, additive: `search`, `loot.what`, `in_plain_sight` on a creature in every view, `start_combat.alerted`, `spell.verbal` on an option, `stays` on a scene creature, two lists on `xp_awarded`, the event `left_behind`. `protocol.md` §4.14 changes what `fled` and `truce` pay; two fixtures are re-recorded.
- The Narrator has `search` and `loot` in every pack. The table refuses, once each: a fight started over declared deeds, a second preparation, `end_turn` after a refused deed, a scene change over a captive nobody was asked about.
- The Mill gains taking from the fallen. The Demo Run's scope, frozen and closed by 0059, lists loot as out; its file stays as written.
- Decision 0057's "revisit when" has come true: a variant rule acts on a creature. It lives in core, labelled. No per-campaign switch is built for it.
- The SRD's DC 10 knot check is asked only of an unwilling creature. One who surrendered is tied with no roll: nothing rides on a knot that can be tied again.
- Scene 4 and Scene 6 of the Mill stop keeping the knot in prose.

## Revisit when

- E14 of the design shows the beat before a fight too slow, or the check skipped in more than one fight of five.
- A trace shows a truce taken for the half with no blow struck (the design's question 3).
- A player notices one rope on two captives, or items gain instances.
- The Water milestone gives a place its water: the trough and the millrace then put out a fire.
- A pack needs a foe that runs: morale gets its own design.

## Sources

`docs/design/what-never-worked-design.md`; the run `the_silent_mill-2026-12-28T19-46-29-542Z`; decisions 0034, 0057, 0059, 0080, 0083, 0115, 0152, 0154, 0158; `contract/protocol.md` §4.4, §4.8, §4.9, §4.14, §5; core `docs/PROGRESS.md` (Torch, Oil, Burning, Net); SRD 5.2.1 (Torch, Oil, Burning, Rope, Manacles, Surprise); the links in the design's §5.
