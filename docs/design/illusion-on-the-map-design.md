# An illusion on the map, and who heard it: design

Status: Proposed, 2026-12-29. Decision: 0171. Asked for by Stas while playing *The Silent Mill* (2026-12-29): he wants to see Kit's Minor Illusion on Who's where, and the wolves' reaction to it. The arrow on the token's rim is his pick, on a card the same evening. No task rows and no code until this is accepted.

## 1. Summary

A told illusion gets a place. The Narrator lays a **mark** in the scene, says who noticed it, and can walk a creature to it. The map draws the mark, an arrow on each token that noticed, and the way of anyone who ran there.

The retelling: "Kit made a hare squeal in the brambles. All three wolves turned their heads, then ran, and we went in through the gate behind them."

## 2. What happened in the yard

From the run's log, its Langfuse trace and main 5b2c8adc:

| Seen | Cause |
| --- | --- |
| The map showed no squeal | Minor Illusion is a told spell (decision 0153): the engine keeps the cast and an effect on Kit, no place. The bramble bush was only in the Narrator's words |
| The wolves pricked up their ears for three beats after Kit's successful check, and never ran | The `move` tool goes to an anchor or a creature. The bush is neither, and `prompts/dm-rules.md` rightly forbids telling a walk the engine did not make |
| Stas learned of the reaction only when he wrote that he was watching | The beat after the cast told the squeal alone |
| "He can run out, why don't they attack him?" had no answer on the screen | Who noticed is in no state, so no view can show it |

## 3. Rules (each a test could check)

| Rule | |
| --- | --- |
| K1 | A mark belongs to a lasting told spell. It can be laid only while its caster carries that spell's effect, one mark for each effect. |
| K2 | It lies within the spell's range of the caster when it is laid: 30 feet for Minor Illusion, 60 for Silent Image (SRD 5.2.1). Farther is refused, and the refusal names the range. |
| K3 | It stands near something: an anchor or a creature, or so many feet from it toward another. "10 feet from the kennel toward the gap in the hedge" is the bramble bush. Nobody writes coordinates. |
| K4 | It goes when the spell ends, is cast again, or the scene changes. |
| K5 | The Narrator says who noticed it, and takes back whoever lost interest or saw through it. The engine rolls nothing for this. Whether a trick *works* is still a check, with its stake written before the roll (Rule 4, decision 0083). |
| K6 | Out of a fight a creature can be moved to a mark. It walks the real route and stops within 5 feet, as it does beside a creature. With nowhere to stand there it is `no_path`, and it only looks. |
| K7 | When a fight starts, nobody is noticing any more. The mark stays while the spell lasts, with no arrows: scripted foes choose targets without it (§8). |
| K8 | Everyone in the scene sees the mark, its name and who noticed it. Only the DM's view says whose spell it is. So a foe's illusion reads as what it pretends to be, and the name is what is heard or seen, never "illusion". |

## 4. What the player sees

On Who's where (nat20-app `docs/picture-book-design.md` §7.3):

- **The mark.** A dashed circle in the map's ink with a small icon, sound waves or a picture, and its name under it: "a hare's squeal". The dashes tell it from a real thing.
- **Who noticed.** A filled arrow on the token's rim, in the ring's colour, pointing at the mark. The name moves to the side the arrow leaves free. A token without an arrow did not notice.
- **Who ran.** The token stands where the engine moved it, with a dashed line back to where it started. The line goes when that creature moves again or the mark goes.
- **Without sight or motion.** VoiceOver reads "Wolf 1, looking toward: a hare's squeal". Nothing is said by motion or colour alone. An arrow may turn into place, and with Reduce Motion it is simply there.

Would Vera get through this alone? I think so: an arrow toward a named spot needs no rule. She reads the VoiceOver line and three beats of narration before the app PR goes in.

What it stands on (Nina's search, links opened):

| Source | Kind | What we take |
| --- | --- | --- |
| [Apple HIG, Motion](https://developer.apple.com/design/human-interface-guidelines/motion) | rule | Motion is never the only way to say something important, so the arrow stands still |
| [Apple HIG, Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility) | rule | A shape beside the colour |
| [Target Direction Pointer, Foundry](https://foundryvtt.com/packages/target-direction-pointer) | example | Arrows on a token's border read at a table. There they mean a target, so ours point at a named mark and never at a hero |
| [arXiv 1907.03919](https://arxiv.org/abs/1907.03919) | study | A near case, trends in charts on phones: 96 people were faster with still pictures than with animation in 7 of 9 tasks. So the way run is a line, not a replay |

Nina found no rule or example for the dashed line. That part is our guess, to be judged on the phone.

## 5. At the table: what Stas would type

| He writes | Before | After |
| --- | --- | --- |
| "I sign to Kit that it's time to give voice" | A squeal nowhere | Kit casts. In the same beat the mark lies by the kennel and the wolves that heard it get arrows. If the aim is to draw them off, the check comes first, and success walks them there |
| "I sit and watch how the wolves and goblins react" | One more line about ears | The arrows show who noticed; the Narrator tells the same creatures |
| "He can run out, why don't they attack him?" | No answer | They are looking at the squeal, and the map says so |
| "Let's attack while they are distracted" | The wolves stand by the kennel | The fight starts from where they ran to. Surprise stays the scene's, as now |
| "I go and see what is squealing" | Nowhere to go | Bren walks to the mark |

## 6. Contract (engine wire, additive)

| Piece | Shape | Notes |
| --- | --- | --- |
| Command `lay_mark` | `by`, `effect`, `handle`, `name`, `kind: sound \| image`, `near`, `toward?`, `ft?` | DM only, like `place_item`. `near` and `toward` are an anchor or a creature. Result: the state |
| Command `notice_mark` | `mark`, `noticed: [handle]` | DM only. The whole list each time; empty clears it. `wrong_mode` in a fight |
| `move.to` | new kind `mark` | K6 |
| State `marks` | DM: `handle`, `name`, `kind`, `position_ft`, `noticed`, `by`, `effect`. Player: without `by` and `effect`, with `distance_ft` | Left out when empty. `noticed` in a player's view lists only creatures that player perceives |
| Events, public | `mark_laid`, `mark_noticed`, `mark_gone`; `moved` gains `mark?` | No event a player gets says `by` or `effect` |

`protocol.md` gets a section beside §4.19 and three rows in §5. The name is free text that reaches every view, so it passes the guard that a placed creature's name passes now.

**Core.** A spell's range for a told part is only in its description. Core gains it as a number on Minor Illusion and Silent Image, so K2 is checked against the rule's data and not a table of ours (Rule 5).

**Seat wire (additive).** `SeatPositions` gains `marks`: `handle`, `name`, `kind`, `position_ft`, `noticed`, and `came`, where each creature that walked to it started from. The table fills `came` from `moved`, so a phone that comes back sees the same picture. The seat's hash changes, so the table, the menu app and the phone are updated in one go, never during a game.

## 7. The Narrator

- Two tools: `lay_mark` and `notice_mark`. `move` takes a `mark`.
- After a cast that can carry a mark, the wake that tells it gains one line: the spell lasts and has no place yet; lay it, say who noticed, move whoever goes to look, then tell the sound and what they did in one beat.
- `get_state` shows the marks, so in the next beat the Narrator knows who is still listening.
- "Nobody walks unless the engine moved them" stays as it is. It now has a way to be obeyed.
- "When a trick works, it pays in full" gains its example: the ones who believed it go there.

The table names the chance; the Narrator decides who hears and who goes. No counter and no automatic reaction.

## 8. Out

- **Fights.** Scripted foes that chase or hit an illusion are a change to monster policy, with its own design if Stas wants it.
- **Seeing through it.** Study stays a check the Narrator calls. Nothing new tells the table that a foe saw through it: its arrow goes.
- **Other told spells** (Dancing Lights, Mage Hand, Thaumaturgy). A spell joins when core has its range and somebody misses it on the map.
- **Range rings, ears and ghosts.** [Mark of the Ninja](https://www.gamedeveloper.com/design/mark-of-the-ninja-s-five-stealth-design-rules) uses a ring for how far a sound carries. The SRD gives no such number, so a ring would promise a rule we don't have.

## 9. PRs, after acceptance

1. `core:` the range as a number on the two spells.
2. `table:` the core pin.
3. `table:` contract, engine and fixtures (K1 to K8).
4. `table:` the Narrator's tools and prompt lines, the seat's `marks`, goldens.
5. `app:` the drawing, its line in `picture-book-design.md` §7.3, and its page on the app's canvas.

Then the Mac and the iPhone are updated together, between games.

## 10. Exit rows

| | Row | Lowest layer (decision 0080) |
| --- | --- | --- |
| E1 | A mark is laid near an anchor, refused out of range, gone with the spell and with the scene | conformance fixture |
| E2 | Three wolves move to one mark and end on three free spots within reach of it, or stop where the way is taken | conformance fixture |
| E3 | No player view, event or text carries `by` or `effect` | visibility scan |
| E4 | After a cast that can carry a mark, the Narrator's wake has the line; after any other it has not | table test, no model |
| E5 | Arrow, name on the free side, line of the run, VoiceOver text, for a recorded yard | app test and a screenshot beside the canvas, light and dark |
| E6 | In 5 live yard scenes where Kit casts it, the mark is laid and the reaction told in the same beat in at least 4 | live run of one scene |
| E7 | Stas sees it in his own game and says whether it reads | a person |

## 11. Risks

- **The Narrator forgets the mark.** E6 measures it. If it fails, the table asks once more in the same wake; it never lays a mark itself.
- **One more thing to do in a beat that is already slow.** The calls go out together, in an answer the Narrator gives anyway. E6 reports the beat's time beside today's.
- **A crowded map.** Five creatures and a mark in one corner. Marks join the rule that places names now, and E5 has a crowded yard.
