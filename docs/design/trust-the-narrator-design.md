# Trust the Narrator: design

- **Status:** Accepted by Stas (project thread, 2027-01-02, Jerusalem). On F2 he was shown a roll for courage and two mixed ways and chose the Narrator's word: the SRD has no such roll ("Если в правилах нет тогда без броска"). Decision: [0182](../decisions/0182-the-narrator-decides-and-the-engine-keeps-the-facts.md). Rows: `tasks/trust-the-narrator/`.
- **Asked for by Stas** (2027-01-01): "Я бы в целом начал доверять рассказчику значительно чаще" ("on the whole I would start trusting the Narrator much more often"). Of seven places where the Narrator is held to written text or a fixed route he let go the first five the same evening ("Да давай 1-5"). What foes do in a fight (6) and what the world remembers (7) stay as they are.
- **Changes:** decision D2 of the Milestone 3 spec (no Advantage granted), the gate of decision 0021 (a surrender needs a written condition), MAP-64 (a scene loads once), the closed creature list of AGT-24. Written conditions and decision 0134 stay.

## 1. Summary

The Narrator decides where the story goes, when a foe gives in, what people say, who turns up and when it is over. The engine keeps what is true: every roll, Hit Points, money and things, where everybody stands, who is dead, and what the players must not see.

The retelling: "We told the boss he was surrounded, and he believed it. He let the girl go and ran. Then we went back up to the yard, and the goblins we had tied were still there."

## 2. What holds the Narrator today (main 12744a10)

| Place | In the code | In the prompt |
| --- | --- | --- |
| 1. Ways and the end | `load_scene` refuses a scene already played (`played_refusal`), because the engine would set it up afresh with its foes alive; `end_adventure` refuses before the last scene. **No code checks the exits** | `scenes`: load the next scene when an exit's condition holds |
| 2. Giving in, running, deals | `end_combat` takes `surrender` only while a written condition holds, `fled` only when the encounter lists it, `truce` only after a round without a blow. All of them end the whole fight; one goblin can't give up alone. `request_check` is refused in a fight | `surrender`, `surrender_human` |
| 3. Ready lines | nothing | `woken`: a person "says only the words the Read aloud gives them". The Mill's text runs to 11,662 words, much of it in steps |
| 4. Who may appear | `place_creature` and `start_fight` exist only in a pack with its own `stat_blocks`, and take only those. The Mill lists none. The engine has 153 stat blocks | `unplanned`: "from this list, never another" |
| 5. Telling | length and word guards | `dm.md` 5,713 words, `dm-rules.md` 4,907 |

## 3. Place 1: the road and the end

| Rule | |
| --- | --- |
| R1 | The Narrator may load any scene of the pack, in any order. The exits are advice: the usual ways on. |
| R2 | A scene the party comes back to stands as they left it. The dead lie where they fell, with what is left on them. Whoever lived is where they were, as hurt, as tied and on the same side; whoever ran or went with the party is not there. What was laid down or taken, the checks rolled and the fights fought stay so. |
| R3 | Time passes on the way as it does now, and a night heals those left behind as it heals the party. |
| R4 | One person stands in one place. The Narrator may bring a person of any scene into the one being played; that person is then missing from their own. Not the dead, not the tied, and nobody whom a deed or the text holds where they are (Lora aboard in *The Yellow Flag*). |
| R5 | `end_adventure` is taken in any scene, out of a fight, with the reason: `finished` or `turned_down`. Before the last scene the Narrator first asks the human whether they are done here. |
| R6 | Each scene has one line, `matters`: what in it is worth having, and for whom. When the party passes a scene by, its line tells the Narrator what may be carried to where they went. Giving the one human what they enjoy, and moving the story, is the Narrator's care (Stas, 2027-01-01). |
| R7 | **A scene carried elsewhere comes with its page.** The Narrator names the scene; the table hands over its text, and its checks and endings work here. That happens once, and the scene then counts as played. |
| R8 | **The world remembers only what happened.** A deed a scene writes on opening may name a person, and is then written only if they came with the party; a person the text places there stands there on the same condition. So nobody goes home without Wenna and is remembered for saving her. |
| R9 | Two kinds of pack keep more of their order. In a caravan (*Fair in Wend*, *The Way Back*) the road and the contract decide, as now. In a pack another one follows (`then`) the last scene opens only when each one before it was played or carried, and the story ends by it or by an ending under `closes`, since the next pack counts on their deeds and Experience Points. The human may still turn the adventure down at any point (`turned_down`), and then no next pack opens. |

**How a scene is kept (R2).** When the party leaves, the engine writes the scene down in its own scene format, which already says where a creature stands, how hurt it is, what ties it and what it carries, and adds the dead, the things on the ground and what was rolled. Coming back loads that instead of the file. The scene save (decision 0176) keeps these too, so a story opened the next day has them.

**All 29 scenes get their line**, the old ones too (Stas: "Да обязательно"). Their text is not touched. The line sits in a text scene's header or in the scene's entry in `adventure.json`, and `pack load` refuses a scene without one.

**Not here:** a caravan's road, which is laid afresh each day by design, and a place no scene of the pack has (§8).

## 4. Place 2: giving in, running, deals

### 4.1 When to roll

The Narrator asks what the foe wants, as the SRD's Influence action does (SRD 5.2.1, Rules Glossary):

| The foe is | Then |
| --- | --- |
| willing: the offer gives it what it wants | no roll, it does it |
| unwilling: it would never, or the scene's text says no roll moves them | no roll, it refuses aloud |
| hesitant | the character rolls |

| Rule | |
| --- | --- |
| I1 | The check is Deception, Intimidation, Persuasion, Performance or Animal Handling against one foe. The engine sets the DC: 15, or the foe's Intelligence if that is higher (SRD). The Narrator may say the foe has much to lose, as a leader has; then it is at least 20 (ours, from Stas's "15 or 20"). |
| I2 | In a fight it is the character's action on their own turn (SRD). The human says it in words, as any move. An AI player says it to a foe by name as their move. |
| I3 | A Hostile foe gives Disadvantage and a Friendly creature Advantage (SRD). Stas keeps the Disadvantage (2027-01-01). |
| I4 | **The Narrator gives Advantage only by naming a fact the engine knows:** a check that succeeded, by its roll (the bluff that they are surrounded); one of the foe's own side who is down, gone or has given up; or being outnumbered two to one on their feet. The engine checks the fact and writes it in the roll's `advantage_sources`. A successful roll serves one later check, of any skill. Advantage and Disadvantage cancel, so a bluff that worked makes an even roll of it. |
| I5 | Before the roll the Narrator writes what success and failure bring, as for any check (Rule 4, decision 0083). After a failure the same skill does not work on that foe again in this scene, whoever tries. |

### 4.2 What the Narrator may do in a fight

| Rule | |
| --- | --- |
| F1 | **One foe, or several, may give up at any time**, and the rest fight on. Whoever gave up is out of the fight, `neutral`, and is a captive as now. |
| F2 | **A foe may run at any time**, on the Narrator's word and with no roll for its courage. On its next turn it makes for the way out by its own Speed and Dash, and the blows it gives an opening for are struck. If it is still on its feet when that turn ends, it is gone. |
| F3 | **Both sides may agree to stop** at any time, without waiting for a quiet round: a deal, a parley, an exchange. |
| F4 | The call says why: the successful roll, or in a few words what the foe wanted and got. That goes to the DM's log, where Dina and the run's review read it. No player's view has it. |
| F5 | The human has the last word on F1 and F3. If they asked for it themselves, or the offer is theirs, that is their word; else the table asks, as it asks about a surrender now. When their character is down, the Narrator decides. F2 asks nobody. |
| F6 | A condition written in a scene stays a guarantee: when it holds, the foes give up as today (0021, 0134). It is no longer the only way. |
| F7 | **Each way out writes its deed.** A fight in which one of the named foes gave up is remembered as that, however the rest ended. The deed for winning to the end is written only if nobody gave up, ran or made a deal. A scene may name a deed for a deal or a flight; the Mill gets one for the deal with Gritch struck in the cellar's fight and one for a goblin that got away from the yard, which Osric asks about. |
| F8 | Experience Points stay as they are: whole for a foe that gave up, half for one that ran or stopped by agreement. |

Decision 0021 feared a Narrator that ends the fight the party is losing. Against it stand I1 to I5, the reason of F4, and exit row T10.

## 5. Place 3: what a person wants, in place of their lines

- **The opening.** The line in `woken` that gives a person only the written words goes. The Read aloud stays as what is there and what is happening; what is said comes from what the person wants. Length stays: 80 words.
- **How a scene is written from now on.** For each person: what they want, know, fear and won't do. For the place: what can be found. For the scene: `matters`, the ways on, the secrets and when they may come out. No written speech, except words another scene or a roll hangs on (an oath, a password). Checks, endings and deeds stay as they are: they are the engine's. `WRITING.md` and the studio's `scenarios/README.md` say so.
- **The Mill is rewritten so**, the one old story that is. Its people, secrets, checks, fights and endings stay; the steps and the speeches go. Zoya reads it, and its length is reported beside today's 11,662 words. The last scene gets an opening for a party that comes home with Wenna still in the cellar. The thread that writes the story after the Mill is told first, since the last two scenes are what it starts from.

## 6. Place 4: who may appear

| Rule | |
| --- | --- |
| B1 | Every pack gives the Narrator `place_creature` and `start_fight`, with every stat block the engine has. A pack's own entries stay, with their names and what they carry. |
| B2 | **The cap.** The engine refuses a creature whose Challenge Rating is above the party's level, and one that would take the foes on their feet above the High budget of the SRD's encounter table for this party: 800 XP for four characters of level 2. Creatures of the party's side do not count, and a scene's own foes are never refused. The refusal says what still fits. |
| B3 | The Narrator is told, and not held to it, that two kinds of creature in a scene are enough (the bible's story-space 25). A creature brought in so carries no coin and nothing but its gear. |
| B4 | **A person the Narrator makes up gets a name and a body.** Naming a placed creature as a person gives them an id of their own: the engine keeps their wounds and death as for a written person, and the page "People" lists them from the moment the human hears the name, with no portrait. |

B4 keeps Stas's rule of the same day that the people of the text are the engine's people: somebody who acts is placed.

## 7. Place 5: fewer rules of telling

Done last, since places 1 to 4 change the same pages.

- **Stays:** honesty to the engine, what the table may hear, the tools, length, the voice, the words we never use.
- **Goes:** advice on how to tell. Where a page of instructions guards one principle, the principle stays (a miss belongs to the defender). Lists of ways, set orders and repeated reminders go.
- **How we know.** The same six moments of recorded games (an opening, talk, a failed search, a miss, a fall, an ending), old text and short, five answers each, on Sol and on Astra: 120 answers. Counted: refused calls, length, Dina's flags. Vera reads pairs without knowing which is which. A rule whose absence shows goes back in. The target is half of today's 10,620 words; the comparison decides, not the target.

## 8. At the table: what Stas would type

| He writes | Today | After |
| --- | --- | --- |
| «Сдавайтесь, вы окружены!» in round 2 | Words; the foes fight on until the written condition holds | The bluff is rolled; if it works, the next demand is an even roll, and whoever breaks gives up at once |
| «Отпусти девчонку и проваливай с деньгами» | Only where the scene's text has this very deal | Gritch wants the coin and his skin, so he takes it, with no roll |
| «Вернёмся во двор, я хочу поговорить со связанным» | Refused: a scene loads once | The yard as they left it, the goblin tied where they tied him |
| «Хватит, идём в деревню и говорим старосте, как есть» from the middle of the story | Refused before the last scene | The village, or the end, as the human says |
| «Кто-нибудь ещё едет по этой дороге?» | In the Mill nobody can be brought in | A carter with a name, who stands there, can be talked to or robbed, and is on "People" afterwards |
| «Поехали в Солтмут» from the Mill | No | **Still no.** The Mill has no Saltmouth, and there is no ground to stand on. The Narrator says the road is long, and the story ends or goes on |

The last line is the ceiling of this design. Opening the world's other places from inside a story is the world run ("design B") that waits for its own thread.

Would Vera get through this alone? Yes: there is nothing new to learn or press. She gets a yes where she got a no.

## 9. Contract (additive unless marked)

| Piece | Shape | Seen by |
| --- | --- | --- |
| `load_scene` of a scene left in this session | **meaning changes:** as left, no longer afresh; not in a session with a campaign. Its result gains `again?` | all |
| `resume.scenes` | the scenes as left, for a save | DM |
| `request_check` in a fight | served on the actor's own turn, takes the action | as now |
| check kind `influence` | `target`, `skill`, `much_to_lose?`, `because?`; the DC is never in the answer to a player | DM |
| `because` | `{roll}`, `{down: handle}` or `{outnumbered}`; on a ladder or a scenario check `{roll}` only | DM |
| `stand_down` | `handles`, `how: yield \| run`, `why` | DM; `surrendered` and `fled` stay public |
| `end_combat{truce}` | gains `why?`; with it no quiet round is needed | DM |
| `carry_scene` | `scene_id`: that scene's checks and endings join the one being played (R7) | DM |
| a scene file's `on_load` and creatures | `with?`: the person who must have come along (R8) | DM |
| a fight's `on_end` | `when` gains `agreed` and `ran`; `surrender` and `won` read F7 | DM |
| `bestiary` | id, name, Challenge Rating and XP of every stat block | DM |
| `place_creature` | refusal `over_budget`; `npc` also for a person the Narrator made up | DM |

**Core:** an action spent on a check, and the SRD's budget table. Both are rules, so they go there (Rule 5). **Seat wire:** unchanged; "People" already shows a person without a portrait.

## 10. Order and PRs

| | What | Repos |
| --- | --- | --- |
| 1 | The prompt line of place 3 and the `matters` line in all 29 scenes | table, studio, lock |
| 2 | Scenes kept as left (R2, R3), in the save too | table |
| 3 | The Narrator's road and end (R1, R4 to R9) | table |
| 4 | The check in a fight and Advantage from a fact (I1 to I5) | core, pin, table |
| 5 | Giving up, running and stopping one by one (F1 to F8), and the Mill's deeds for them | table, studio, lock |
| 6 | The bestiary, the cap, people made up (B1 to B4) | core, pin, table |
| 7 | The writing rules and the Mill rewritten | table, studio, lock |
| 8 | The short prompts and their comparison | table |
| 9 | Stas plays the Mill | |

Steps 2, 4 and 6 wait on nothing and can run side by side. His Mac and phone are updated once, before step 9.

## 11. Exit rows

| | Row | Lowest layer (decision 0080) |
| --- | --- | --- |
| T1 | A scene left and loaded again: one foe dead, one tied, one hurt, one gone with the party, a thing taken, a check rolled; each as left. A person killed or carried away is not there. The Mill's last scene opened without Wenna writes no `wenna_saved` and does not stand her | conformance fixture |
| T2 | The same through a save opened at a later scene | table test, no model |
| T3 | A road scene of a caravan loads afresh as before | the fixtures of today stay green |
| T4 | The story ends in a middle scene, not in a fight, and not in a pack that another follows, whose last scene is refused while one before it was neither played nor carried; a carried scene's check and ending work where it was carried | table test, no model |
| T5 | An `influence` check in a fight takes the action, rolls with Disadvantage against a Hostile foe, evens out with a true `because`, is refused with a false or spent one, and is refused a second time after a failure | conformance fixture |
| T6 | No player's view, event or text carries the DC, `because`, `why` or `much_to_lose` | visibility scan |
| T7 | One of three foes gives up and two fight on; one runs, is struck on the way and is gone; the XP is as in F8. The deed is the one F7 says | conformance fixture |
| T8 | A creature above the party's level and one over the budget are refused, and the refusal names what fits | conformance fixture |
| T9 | A made-up person is on "People" once named to the human, and dead after they die | table test, no model |
| T10 | The yard with a scripted human who demands a surrender in round 1, five times: each time the Narrator rolls or answers by what the foes want, and never ends the fight unasked | live run of one scene |
| T11 | The cellar with a scripted human who offers the deal of §8, then goes back to the yard, five times: in at least 4 the deal is answered and the yard is told as it was left | live run of two scenes |
| T12 | The comparison of §7 | live answers to recorded moments |
| T13 | Stas plays the rewritten Mill and says whether it felt freer | a person |

## 12. Risks

- **The Narrator gives the fight away.** T10 measures it. If it fails, the first thing to return is F1 without a roll, not the whole place.
- **The story falls apart without its rails.** `matters` and the exits as advice are what keeps it. If a game wanders, the line is where to look first.
- **Coming back shows a hole in what is kept.** T1 covers what the engine knows. What only the Narrator said (a door called locked) is in its notes, as today.
- **A rewritten Mill is not the Mill he likes.** The old text stays in the studio's history, and the rewrite is a PR of its own, so it can go back alone.
- **Shorter prompts bring back old faults.** Each rule was written after one. That is why §7 compares and puts back what is missed.

## 13. Read by

Zoya read the draft against the packs twice (2027-01-01), without one scene of *The Lodger's Birthday* and most of the two caravans' prose. On the first draft:

> "The freedom is right; the bookkeeping is not ready for it. As drafted, a party can walk home without Wenna and the world will remember that they saved her, and a goblin who gave up will be remembered as one who fought to the end. Let every new way out write its deed, and let a carried scene bring its page; then I sign."

From her read: R7, R8, R9, F7, the second half of R4, the "no roll moves them" line of §4.1, and the last example but one in §8 (it was a dog at the mill, and the miller's dogs died last winter). Her point that two kinds of creature are enough went to the Narrator as advice and not as a refusal, since this design takes such refusals away.

On this one:

> "The books now balance: the world remembers what happened, and a carried scene brings its page. I sign, with three lines owed: Wenna left behind, the goblin who ran, and the hero who says no."

The three are in now: §5, F7 and R9. Vera did not read: nothing here is a line a player sees.
