---
type: Milestone
title: "Things («Вещи»)"
description: "The SRD 5.2.1 common and uncommon magic items a hero can find, carry and use, the SRD tier 1 slice for magic items (KR B9); no number until Stas gives one"
state: done
---

# Goal

A hero of levels 1 to 4 can carry, wear, use and lose every piece of SRD 5.2.1 equipment and every common and uncommon SRD 5.2.1 and A5E-only magic item, with the engine keeping the record and the Narrator telling it. Scope `docs/scope/things-scope.md`, system design `docs/design/things-design.md` (its "Stas's answers" section wins), decision 0154 (C for v1.0; item instances parked for v2); accepted with table #904 (Stas's `/lgtm`, 2026-12-24).

- **Lands here:** 58 of the 79 SRD magic items, all SRD gear and tools, the A5E-only items DAT-12 sorts as data or narrated, and the rules: tool proficiency and checks, Light and Heavy, thrown and used gear, magic weapon and shield bonus, attunement, charges, casting from an item, `equip` and `unequip`.
- **Lands with another box:** 21 SRD magic items (jump and climb 5, Summons 4, water 4, Wings' zones 3 and flight 2, size change, illusion, create item; the two that waited for Invisible and Suggestion landed with ITM-20), and the rule-bound A5E ones. They are in v1.0 (Stas, 2026-12-24: «Весь первый ярус SRD»).
- **Not here:** placing things in the world (the tier 1 content pack's own thread), shops and crafting, rare items, counting ammunition (Stas: «Стрел не считаем»).

# Exit criterion

Each row names its lowest layer (decision 0080).

1. Each rule of ENG-87 to ENG-91, ITM-8 and ITM-9 has a core test per SRD 5.2.1 clause: core test, no model.
2. Each landed thing has its registry file and a row in a test that checks it against the source (cost, weight, rarity, attunement, charges, properties), plus a test for each effect or action: core test, no model.
3. The landed list (DAT-13) names every landed thing and every held one with its box; a test fails on a name with no file or a file it leaves out: core test, no model.
4. The table pins a core rev that holds them all; every landed thing has a Russian and an English name, and every thing that does something its line and buttons; a test fails on one without (API-95): table test, no model.
5. Attunement and charges reach the owner's sheet and the DM's view and no other player's; `equip` and `unequip` wear and wield a found thing; attuning, an item's action and a scroll resolve (API-90, API-93, API-94): table test, fixture replay, no model.
6. The app shows a thing's state and its buttons from the seat (CON-118): app snapshot test, light and dark, against the canvas page Carry.
7. Vera reads every new sheet line and button word; her answer is quoted in the table PR (CON-116, API-95): a person.

Recommended, not an exit row: Stas tries a cloak, a wand and an unknown potion on the iPhone in a test scene (about 0.3 h).

# Tasks

Core rules, in order: ITM-7, ENG-87, ENG-88, ITM-8, ITM-9, ENG-89, ENG-90, ENG-91. Core items: ITM-10, ITM-11, ITM-12, ITM-13, ITM-14, ITM-20; A5E: DAT-12, ITM-16, ITM-17, ITM-18, ITM-19; the landed list: DAT-13. Table, studio and app: API-90, API-91, CON-116, CHR-30, API-92, API-93, API-94, CON-117, CON-118, API-106, API-95. Moved to `tasks/backlog/` at the close: ITM-15 (34 A5E items that wait for another box) and API-96 (unknown things, P2). Order of core PRs and pin moves agreed with New trades (one pin PR open at a time; ITM-7 first, since New trades' starting equipment waits on it).

# Status

done 2026-12-26, no number: Stas closed it on a decision card («Закрыть»), on core 9e7ee0c9 and table #1079. 58 of the 79 SRD magic items are at the table; what still waits is named per item in core's seeds (`held` in `core/tests/data/srd-5.2.1-magic-items.json`, `a5e-magic-items.json` and `a5e-equipment.json`), and each box's `milestone.md` names its own. The recorded fights changed through no item (API-95's Status). The Narrator's rule to ask which of a thing's two uses is meant has not been played live, and Vera has not read the last rewording of six lines (table #1079).

Opened 2026-12-11 at Stas's ask («Давай каждый из этих слайсов найдет свой домик в roadmap - новый или уже существующий milestone»; names approved: «Названия новых коробок - Ок»). Scope and design accepted 2026-12-24 (table #904); 27 rows filed the same day. Place in the order: `docs/roadmap.md`, section "SRD tier 1" (its update is the tier 1 content pack thread's).
