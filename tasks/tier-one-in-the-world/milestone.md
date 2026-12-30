---
type: Milestone
title: "Tier 1 in the world («Первый ярус в мире»)"
description: "A content pack of people, events and small things that puts every SRD tier 1 entry into the world of Wend at least once, flight, water, summons and the long tail among them (KR B9); a v1.0 gate since 2026-12-24; no number until Stas gives one"
state: open
---

# Goal

A party in Wend can meet every SRD 5.2.1 tier 1 monster, spell and magic item at least once: a scene stands it, someone casts it, holds it or sells it. The other tier 1 boxes make each entry work in the engine; this one gives it a place to be met, as a mix of drawn scenes, people, stocks and nine quests (decision 0155). It also carries one engine rule: a compelled hero is driven by the Narrator, resists every turn and is free when the fight ends (decision 0157).

Count of 2026-12-24: of 217 monsters, 141 spells and 79 magic items, the writers' content places 9 monsters, 27 spells and no magic item. In core at the table's pin 70731ca (2026-12-25): 131, 52 and 51. Scope `docs/scope/tier-one-in-the-world-scope.md` (Stas's answer rounds win over its body), design `docs/design/tier-one-in-the-world-design.md` (its §16 answers win over its body). The recount, Zoya's four board pages and the five people are in the project's shared files, `srd-coverage/tier1-in-the-world/`, not in this repo.

# Exit criterion

Rows 1 to 7 are the scope's §4, rows 1a and 8 to 13 the design's §15. Each names its lowest layer (decision 0080).

1. `nat20-dev coverage --exit` is green on `content.lock`: every tier 1 entry is placed or on the hold list Stas accepted, and no row waits (DAT-14): test, no model, in table CI.
   - 1a. Rules K1 to K3 hold on a fixture tree (DAT-14): test, no model.
2. Every pack loads, in nat20-studio's CI on each studio PR and in table CI on the moved lock: test, no model.
3. No studio PR raises the count of deeds "owed a reader" (`nat20-dev pack deeds`): test, no model, for the count; a person (Zoya) reads it.
4. Each new piece has Zoya's board check quoted in its studio PR and Vera's read of its first player text: a person.
5. Each of the six waves (Things, New trades, Wings, Water, Summons, the long tail; MAP-73 to MAP-78) has one drawn scene where its mechanic is met, played all AI: a live run smaller than an exit run.
6. «Жёлтый флаг» is played once all AI, start to end (MAP-71), with Zoya's three pack tests read off its run: a live run smaller than an exit pair, no Stas half. The other eight quests have no run of their own (scope, round 6).
7. No full exit pair (Stas, 2026-12-24: «Нет проверяем коробки»).
8. Rules V1 and V2 on a seeded world (API-98): test, no model.
9. Rules C1 to C9, clause by clause (ENG-65, ENG-93, CON-124): core test; a table test with scripted seats.
10. Resist and a driven turn call no AI seat's model, and a silent Narrator leaves the body standing (CON-124, AGT-199): table test, no model.
11. One fight with the human seat's hero compelled: Resist on every turn, C11's counts, an antic told, no flag of Dina's new check (AGT-200): a live run smaller than an exit run.
12. Vera reads design §10's lines and one driven turn's narration, alone (AGT-199): a person.
13. The count of placed entries no run met, reported at v1.0, not a gate: a person, reading full runs already played.

# Tasks

One row per piece of design §13. Its PR 5, the lock bumps, has no row: a content row closes only when table main's `content.lock` holds it and its `waits_on` cells are cleared (scope §11 item 1).

- Check and scenes (table): DAT-14 the coverage check (PR 2), API-98 scene variants (PR 3).
- Compulsion, in order: ENG-64 and ENG-65 (`tasks/the-godmother/`), ENG-93 core (PR 6), API-99 the pin, CON-124 contract and server (PR 7), AGT-199 the driven turn (PR 8), AGT-200 Dina's check and the live fight (PR 11).
- Blocks: MON-28 the four lycanthropes (core), DAT-15 what the Godmother's rows left out (core), MON-27 the casters' overlay blocks (PR 9).
- Bible (studio): MAP-68 (PR 1).
- What a person remembers (table): API-107, a neighbour's death and what they were told; the people pass needs it.
- Wave 0 (studio): MAP-69 the zone sets, MAP-70 the people pass (PR 4); MAP-71 «Жёлтый флаг» and MAP-72 «Полный пансион» (PR 10, open in Wave 0).
- A wave per box (studio, PR 9): MAP-73 Things, MAP-74 New trades, MAP-75 Wings, MAP-76 Water, MAP-77 Summons, MAP-78 the long tail.
- The map (studio): MAP-87, the nine places; MAP-88, their drawing.
- The other quests (studio, PR 10): MAP-79 «Малая вода», MAP-80 «Пещеры дракона», MAP-81 «Ягнятопад», MAP-82 «Дамба», MAP-83 «Плясуны», MAP-84 «От заката», MAP-85 «Костры».
- The arc across them: API-104 a `certain` scene between contracts (table), MAP-89 the father, the son and the first ask (studio).
- The persons wave (studio, PR 12): MAP-86.
- In another box: CHR-32, the playable fish-folk (`tasks/own-hero/`, after Water). Command follows decision 0157 in `tasks/the-godmother/` (ENG-65, CON-83).

34 rows here: 13 done, 3 partial, 18 todo. Sizes are Yan's; the design gives none.

# Status

open, no number. 2026-12-25: scope, design and decisions 0155 and 0157 accepted on Stas's `/lgtm` (table #906, merged 22:30Z); rows filed the same day. DAT-14 is done (2026-12-26).

Open, found while filing:

- Closed 2026-12-25: each quest opens at its own place (decision 0163; MAP-87).
- Closed 2026-12-25: exit row 6 reads the ship's half-blind choice off MAP-71's run.
- Closed 2026-12-26: the arc across the nine quests is accepted (`docs/design/nine-quests-arc-design.md`); its rows are API-104 and MAP-89.
- Closed 2026-12-26: v1 has no winter and no spring coast (decision 0164).
- «От заката» as the night of the carters' key: asked of Stas on 2026-12-25 and not answered. He does not review this pack's quests since 2026-12-26, so its writer and Zoya settle it with MAP-84.
- A find as data, settled by MAP-73 (2026-12-26): a text scene's header lists `finds`, each `{ item, at }`, an item and an anchor of the scene's place. `pack load` refuses one the engine cannot lay, the coverage check counts it, and the Narrator lays it with `place_item` when somebody opens or uncovers what holds it. The engine does not lay it at load: what lies on the ground is public, and a shut chest would give itself away. A stock stands on a record's `carries.items`.

Stas on playing «Жёлтый флаг» (2026-12-29): «Я не смог его пройти с первого раза постоянно отвлекался. Мне кажется что вопервых я не люблю животных во вторых закрытые помещения и сиделть на одном месте. Может быть весь сюжет не для меня». What the seven unwritten quests take from it:

- The party is on the move: each scene is somewhere else, and at most one scene of a quest is shut in.
- Animals may be met, be ridden and be dangerous (the coverage check needs them placed), but looking after them is not what the evening is about.
- Danger comes to the party by itself at least once, and sitting it out costs something. None of the six recorded all-AI games of the first two quests had a fight.

The first two quests stay as they are until the pack is polished.

Opened 2026-12-24 at Stas's ask (07:25Z, in the Things thread): «запланировать просто контент пак в котором мы добавим NPC, евенты и просто небольшие вещи которые принесут Полет, Длинных хвост и прочии механики в наш v1 так что-бы мы покрыли весь первый ярус и он присутстовал в мири минимум 1 раз где-то». Place in the order: `docs/roadmap.md`, section "SRD tier 1".
