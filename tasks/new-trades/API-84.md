---
type: Task
id: API-84
title: "Level 4 at the table: the Ability Score Improvement through level_up"
pri: P1
dest: Ours
size: S
state: done
---

ENG-50's table half: the adapter refuses to pass core's improvement on (`adapter/choices.rs`).

Done: T5 and T6 (design §5): two level-up choices of one pick each over the six abilities, the improvement recommended; the AI player takes `recommended`; templates gain their level 4 lines. Vera's point: the page shows the score before and after.

Lowest layer (decision 0080): a test with no model (table); exit row 5.

## Status

done 2026-12-26. The improvement is asked as two choices (`choice.ability_first`, `choice.ability_second`), each option with the score before and after; it is recommended among the feats, and feats carry a line in English and Russian. Every hero in `contract/fixtures/characters` and in nat20-studio reaches level 4 on recommended picks and with every other feat they are offered: `crates/nat20-api-server/tests/level_four.rs`, no model. Fixture `level_four.jsonl`.

One difference from design T5, which gives the second point to Constitution only when the hero's own ability stands at 19: it also goes there when it would raise no roll on their own ability and would raise Constitution's. Kit gets Charisma 18 and Constitution 14 that way, as Stas decided for him on 2026-12-24.

The templates' spells and cantrips of level 4 came with nat20-studio #29 (`content.lock` 43dc591), and `hero_templates.rs` holds a hero to them at level 4 as at the levels below. The spell swap is API-100.

Earlier note:

todo. Filed 2026-12-24 from `docs/design/new-trades-design.md` §12 PR 28, on main 895cf6a (table #905: scope, design and decision 0153, merged on Stas's `/lgtm` 2026-12-24 17:11Z). The scope's and design's "Stas's answers" sections win over the body. Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z). Size: the thread's, from the design's list; the design gives none. Waits on: API-83.
