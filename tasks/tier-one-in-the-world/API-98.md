---
type: Task
id: API-98
title: "A scene names up to three variants of who stands in it, and the engine's die picks one (`stands`)"
pri: P1
dest: Ours
size: M
state: done
---

A scene that lists six kinds lets the Narrator stand all six.

Done: design §4.4, rules V1 and V2: the header's `stands`, up to three variants of at most two non-person kinds, one "Who is here" block each; the engine's world die picks; the Narrator gets only that block; `pack load` refuses a fourth variant, a third kind or a missing entry; a scene without `stands` loads as today.

Lowest layer (decision 0080): a test with no model (a seeded world); exit row 8.

## Status

done 2026-12-25 (table #985). In a text scene's header:

```yaml
stands:
  wolves_at_home: [grey_wolf]
  goblins_moved_in: [hill_goblin, grey_wolf]
```

and in its prose one part per variant, headed `**Who is here: wolves_at_home**`, which ends at the next line that is all bold or a heading. A list may be empty: nobody is home.

- The pick crosses the engine wire (contract 1.0.0-dev.97, protocol §2.1): the generated scene file carries the variants' ids, the engine rolls a d6 on load and logs `scene_stands`, DM only.
- The Narrator's prompt says only that the scene can be met in more than one way. The part the die picked comes with the scene's opening, again after an opening that broke, and with a new session's first lines; no other part ever does.
- `pack load` also refuses a part with no variant, a creature entry a part names and its variant does not list, and an entry named outside the parts, which every visit would have. Persons are in the header's `here` and `later` and do not count.
- A drawn scene plays its variant only after ENG-52 and AGT-164. nat20-studio's `scenarios/README.md` gets the format in the first content PR that uses it.
