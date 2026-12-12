# 0132. SRD bestiary: a seeded factory, who laid a condition, and monsters that use their block

- **Status:** Proposed
- **Date:** 2026-12-12
- **Decided by:** Stas answered the design's §15 in the thread on 2026-12-12 11:44Z (yes to 1A, 2A, 3A); accepted by his `/lgtm` on the PR that brings it

## Context

The SRD bestiary (`docs/scope/srd-bestiary-scope.md`) brings 108 to 120 SRD 5.2.1 monsters of CR 4 and under into core through agent-written PRs that merge on a 🟢 review (decision 0125). Three choices in its design (§5, §6, §7, §15) have real alternatives.

## Options

### 1. Where a block's numbers come from
- A. A seed: a numbers-only excerpt scripted once from the SRD 5.2.1 export, checked once against 5e-bits, which block authors never edit; a test compares every block with it. Pro: a wrong number fails CI, with no human read; 5e-bits is only the one-time check, so its known bug (Rule 7) cannot enter. Con: one seed PR first; disagreements wait for someone to read the official page.
- B. Each author types numbers from the SRD per block, and the review checks them. Pro: no seed PR. Con: the review is the only guard against typing errors in 120 blocks written by agents.

### 2. Who laid a condition
- A. An additive `by` on `condition_added` and `condition_sources` in state, public, for Grappled, Frightened and Charmed. Pro: the record says who holds whom at any round, so the Narrator never has to remember it. Con: one contract PR under Rule 1.
- B. Nothing on the wire; the Narrator reads the event log. Pro: no contract change. Con: memory in a prompt; Escape and the refusals can't name the source.

### 3. Monster policy
- A. Rule T1: a scripted monster uses, at most once a turn each, a listed action and a listed bonus action that lays a §5 condition or carries Recharge, when a target fits (not already affected, not held by it, not immune), then attacks with what the engine still offers. Pro: grapplers grapple and roarers roar. Con: one server PR and its tests.
- B. Leave the policy as it is (weapon attacks only). Pro: no change. Con: 7 of the 20 rule-bound monsters and every Recharge action land and are never used.

## Decision

Proposed: 1A (design §6), 2A (design §7 and §15 question 6), 3A (design §5 rule T1 and §15 question 2).

## Consequences

The fork gains `core/tests/data/` with an attributed SRD excerpt and an account file per block under `core/tests/data/monsters/`; block files carry no extra field (Stas, 2026-12-12). The contract gains two additive fields (and a DM-only `recharge` roll if Recharge moves in). The server's `scripted_action` changes for every scripted monster, guarded by a test that existing fights play as before.

## Revisit when

A block that the seed calls right is wrong at the table; or vision lands in core and a source can be unseen (then `by` gets a view rule); or agent turns move monsters off the scripted policy.

## Sources

`docs/design/srd-bestiary-design.md` §5 to §7, §12, §15; `docs/scope/srd-bestiary-scope.md`; the pull request that brings them.
