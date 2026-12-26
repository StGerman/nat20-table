---
type: Task
id: ENG-97
title: "A Fighter may change their Fighting Style at a new Fighter level"
pri: P1
dest: Fork
size: S
state: done
---

SRD 5.2.1, Fighter level 1: "Whenever you gain a Fighter level, you can replace the feat you chose with a different Fighting Style feat." Core's level up has no prompt for it, so the style of level 1 stays for good. Only the Fighter's text says this: the Paladin's and the Ranger's change a cantrip of their own style's (ENG-92, done).

Done: at a Fighter level after the first, an optional prompt to give the Fighting Style feat for another; the old one's effect goes with it. The table offers it as it does a spell swap, with `keep` first and recommended.

Lowest layer (decision 0080): a test with no model (core); exit row 1.

## Status

done 2026-12-26: core #277 asks it, and asks a Sorcerer the same about their Metamagic options, which SRD 5.2.1 also lets change. The table puts both to the player (protocol §4.14, fixture `feat_swap.jsonl`). A Fighter has one style, so one step is enough. The Warlock's invocations are ENG-100. Filed 2026-12-26 from ENG-92 (core #272). Priority P1: all of SRD tier 1 gates v1.0 (Stas, 2026-12-24 07:22Z).
