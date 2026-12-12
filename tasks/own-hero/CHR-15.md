---
type: Task
id: CHR-15
title: "Alert and Magic Initiate in core, so Criminal, Acolyte and Sage work (own hero, design §7 E5)"
pri: P1
dest: Fork
size: M
state: done
---

Design `docs/design/creation-and-prologue-design.md` §7 E5 and §4.8: Criminal, Acolyte and Sage need Alert and Magic Initiate in core, "a must"; nine of the twelve origins rest on them. On fork `master` 8e7a26e `assets/registries/backgrounds/` holds Acolyte, Criminal, Sage and Soldier; Acolyte, Criminal and Sage each carry `"_comment": "Placeholder feat"` and grant `feat.fighting_style.archery`, and `docs/PROGRESS.md` notes the placeholder in place of Magic Initiate (Acolyte, Sage) and Alert (Criminal). `assets/registries/feats/` has no Alert and no Magic Initiate.

Done: Alert and Magic Initiate as SRD 5.2.1 words them, and the three backgrounds granting them in place of the placeholder, in core's own registry tree on `master` (Rule 6): registry JSON over code, as `feats/savage_attacker.json` is; a test in `core/tests/` per feat, beside `origin_feats.rs`; regenerated `assets/registries/.schemas`; the backgrounds' rows in `docs/PROGRESS.md` without the placeholder note, and rows for the two feats; `cargo test --locked` green; then the table pin moved in its own `table:` PR (Rule 5). Lowest layer: a test with no model. It feeds the design's exit rows 1 and 10 (§7.1).

## Status

done 2026-12-12: core #106 (merged): Alert (Initiative Proficiency; Initiative Swap left out, the engine starts turn 1 at the roll) and Magic Initiate with the Cleric and Wizard lists (Mending, Thaumaturgy added), one free cast per Long Rest; the spellcasting ability is the highest of Intelligence, Wisdom and Charisma, not chosen. Earlier note: todo. Written 2026-12-12 on Stas's go (08:21Z, «Ok for all recommendation», ask 1: write the tasks for the hero's core half) in the thread "Plan the road to v1.0". Size M is the design's (§7 E5). Priority P1: own hero and prologue is Stas's priority 1 for v1.0 (2026-12-11 18:18Z, `docs/roadmap.md` "Order now"), and the design's exit rows 1 and 10 need it. Runs in the fork in parallel with the SRD bestiary, beside the cutover (Stas, 2026-12-12 07:45Z, «Оба паралельно»). Waits on nothing named in the design.
