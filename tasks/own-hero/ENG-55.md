---
type: Task
id: ENG-55
title: "The narrated-spell shell in core: a spell the engine records and the Narrator tells"
pri: P1
dest: Fork
size: S
state: done
---

`docs/roadmap.md` "SRD tier 1", the Own hero row: "the narrated-spell shell (core refuses an empty payload today)"; it carries the 60 narrated items of the count of 2026-12-11 ("the engine records the cast, the Narrator tells it"). The creation design does not name it. Checked on fork `master` 8e7a26e: `ActionPayload::new` returns `ActionPayloadError::EmptyPayload` when a phase has no payload component (`core/src/components/actions/action.rs`), and the registry loader unwraps it (`core/src/registry/serialize/action.rs`, `From<ActionPhaseDefinition>`), so an action with no damage, effect, healing, reaction, displacement, life state or condition to end does not load. `tasks/things/milestone.md` and `tasks/new-trades/milestone.md` both wait on this shell, and so does CHR-14, for every spell of its species that has no mechanical payload.

Done: a spell or item use whose effect is narrated loads, is cast through the engine and is recorded, with no mechanical payload, in core's own registry tree on `master` (Rule 6): registry JSON over code; a test in `core/tests/`; regenerated `assets/registries/.schemas`; its row in `docs/PROGRESS.md`; `cargo test --locked` green; then the table pin moved in its own `table:` PR (Rule 5). Lowest layer: a test with no model.

## Status

done 2026-12-12: core #105 (merged): a payload `"narrated": true` loads, is cast and recorded with any condition's outcome (`ActionResultComponent::Narrated`); Prestidigitation and Command (variants) are the first narrated spells; the table pin moved in table #730. The table shows a narrated cast as its Action event and the save's roll; the adapter drops the engine's `Narrated` component itself, so the Narrator tells what the spell did from the spell's name and the roll. Earlier note: todo. Written 2026-12-12 on Stas's go (08:21Z, «Ok for all recommendation», ask 1: write the tasks for the hero's core half, the spell shell among them) in the thread "Plan the road to v1.0". Size S is Yan's estimate; no source sizes it. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z, «B9 нужен к v1.0», `docs/roadmap.md` "Order now"), and the 60 narrated items of tier 1 land on it. Runs in the fork in parallel with the SRD bestiary, beside the cutover (Stas, 2026-12-12 07:45Z, «Оба паралельно»). Waits on nothing.
