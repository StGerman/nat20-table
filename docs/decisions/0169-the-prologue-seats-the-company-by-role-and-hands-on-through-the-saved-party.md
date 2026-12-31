# 0169. The prologue seats the company by role, scene by scene, and hands the table to the Mill through the saved party

- **Status:** Accepted; superseded in part by [0178](0178-a-prologue-the-server-cut-goes-on-from-its-save.md) (a prologue the server cut goes on from its save)
- **Date:** 2026-12-28 (drafted 2026-12-27)
- **Decided by:** Stas: the five questions of design §10 put to him as cards, answered on 2026-12-28; both parts of this record on his `/lgtm` of the PR that records those answers. Drafted by Lev; read by Zoya on 2026-12-27 (page linked in the PR), her must-fixes folded in; Vera reads the lines when they exist (decision 0069).

## Context

Design §6.1 and §6.2 (Accepted) say what the prologue does: the hero starts alone, one companion waits at the Saltmouth gate, the other two are at the Halfway, the one who shares the hero's trade has left and owns the show, and the Mill's Scene 1 has a party of four. Nothing says how the table does it, and MAP-58 cannot be a pack until something does. Facts checked on main 040239de:

- A pack that opens on a text scene gets the world's table of four in its first scene (`pack places`), and the table's players are fixed when it is cast (`live::cast_with`, `party_of`).
- The engine already spawns a party creature that a later scene's file defines, after those carried in (`Game::load`, `spawn_scene`). What it lacks is a join the file does not spell out: who waits at the gate depends on the hero's trade, and a scene file is the same for every hero.
- A party creature a load leaves out is gone for good (decision 0159's context).
- The Mill's scene files name the seats `bren`, `torva`, `kit`, `ilsa` in their fights, so the hero's creature has the handle of the one who left (CON-92).
- One engine session reads one pack folder and has one site. The Narrator's prompt holds the whole pack.
- `save_roster` keeps level, XP, level-up picks, equipment, purse and the world's memory with its deeds; it keeps no Hit Points, and the next session starts after a Long Rest (protocol §4.15). It saves a dead character like a living one.
- The book saves the hero at level 2 today (`made_hero::save_made`), and `TableSource::Adventure.hero` cannot come with a saved party.
- A phone that joined by a link cannot open a table: `/admin` is not served over iroh (protocol §10).
- `start_fight` takes a creature of any side, and a neutral participant turns hostile (protocol §4.4, API-60). A text scene has no other way to start a fight.
- `end_adventure` also ends a run when the human turns the adventure down (`refused`), and in any scene once the whole party is down.
- A scene deed is written only where there is a world: a campaign or a `site` (protocol §4.13). In a site session the DM's state has no `world`, and the table prints deeds only from it, so the Mill's Narrator is shown none today. The Mill's Scene 1 has no Edna, and no file outside `references/` reads a prologue deed.

## Options

### Part 1. Who stands in a scene

#### A. The scene header says who of the company stands; the engine takes a join (chosen)
The header's `company` lists the roles `saltmouth` and `halfway`; the table works out the people from `made_hero::party_by_role` and sends `load_scene.join` with each one's own build. A joiner is held as a companion who is away (decision 0159) until the Narrator introduces them. The one who left is one `npcs[]` entry with `role: left`, stood under its own id as a neutral, and the table's `start_fight` refuses a list that names them.
- Pro: the engine's record says what happened: one creature on the quay, two at the gate, four in the yard. The fact sits in the scene it is about. `pack load` walks all four routes with no model. A pack without `company` reads as today.
- Con: one additive field on the engine wire and four small additions to the pack format.

#### B. A table by role in the pack's skeleton
The same mechanism, with the scenes listed in `adventure.json` instead of each header.
- Pro: also reaches a hand-written JSON scene.
- Con: the fact about a scene lives away from the scene; the prologue is text scenes only.

#### C. Three packs, each with its own table, chained by the roster
- Pro: no join on the engine wire.
- Con: `pack places` still has to seat one or two instead of the world's four, by route, so it is not free. Each stop begins after a Long Rest and a day later, and the story sleeps only once before Midwend. The Narrator's notes end at each stop, and scenes 3 to 7 lean on them.

#### D. All four from the first scene; the table keeps the unmet `away` (decision 0159)
- Pro: no engine change at all.
- Con: the engine's record puts Kit on Cork Island. Dina's check and acceptance row 3 read that record. `away` was accepted for a companion who left by their own word.

### Part 2. How the table passes to the Mill

#### 1. One run over both packs
- Pro: Hit Points, the Narrator's notes and the players' notes go on.
- Con: the Mill's text is in the Narrator's prompt through the whole prologue, against §6.1's "no mill, no Hollow King". The engine would have to read two pack folders, and the Mill's Scene 1 defines seats that would arrive carried. What it saves is notes, which are no record (decision 0034).

#### 2. Two runs on one table, chained by the saved party, started by the table server (chosen)
The skeleton's `then` names the Mill. The server saves the party under the hero's id and starts the Mill on the same table, link and seat, only when the run ended in play, was not refused, the hero is alive, and it ended after its last scene or on a lost yard's written ending.
- Pro: the saving and loading commands exist. The Long Rest and the day's jump match the two days on the road. Each run has its own transcript and audit. What crosses is only what the world wrote down.
- Con: the deeds cross but have no reader yet: the DM's state of a site session must carry them (one additive field), the prologue needs a `site`, and Edna and her lines must be written into the Mill's Scene 1. Nothing said and not written as a deed crosses. The companions' players remember the evening only through their cards. One optional field on the seat wire.

#### 3. Two tables, the second opened by the launcher, as after the book (CON-106)
- Pro: nothing new in the server.
- Con: a phone on a link cannot open a table, so the sitting breaks unless a Mac is watching.

## Decision

A and 2. The record stays true at every scene, the story's facts stay in the scene files, and the only thing that crosses to the Mill is what the engine wrote. Detail, rules and tests: `docs/design/prologue-party-and-handoff-design.md`.

## Consequences

- Engine wire, additive (Rule 1): `load_scene.join`; a site session's deeds in the DM's state. Seat wire: an optional `then` on `end`. Admin wire: one sentence on `hero`.
- Pack format: header `company` and `closes`, `npcs[].role`, skeleton `then`, two card notes a route (until the green, and after).
- The prologue pack has a `site`; Edna becomes a person of the world, and her well lines sit in the Mill's Scene 1, keyed by deed.
- The table refuses a fight that lists the one who left; the engine's rule for neutrals is unchanged.
- The book saves the hero at level 1; level 2 is the engine's level-up. This changes what CON-92 built on 2026-12-17.
- The table, never the Narrator, decides who joins and who is carried in such a pack.
- Answered by Stas on cards, 2026-12-28 (design §10): between the two the phone shows the Mill's title page, which waits for a tap; a lost yard still pays up to level 2 through its `closes` endings; the unsigned hero is written beside the company's paper, with the same pay, and is never asked again; a companion who died in the prologue stays dead and the Mill opens with three, which narrows design §6.2's "One balanced party of four for the Mill, every time" in the PR that builds it; and a run the server ends mid-prologue starts the prologue again, clean, a named exception to Guardrail 7 for the first build.
- p7 has three endings of the same XP (`promised_edna_home`, `settled_ednas_rye`, `reached_the_green`), so a promise or a paid debt on the road is a record.

## Revisit when

A prologue run shows the Narrator acting on the hero's seat when he means the knight, or a player at the Mill asks why a companion remembers nothing of the yard.

## Sources

- `docs/design/prologue-party-and-handoff-design.md` (Accepted); `docs/design/creation-and-prologue-design.md` §6, §7.
- nat20-studio `references/prologue/` at 5b55fcd.
- Decisions 0034, 0144, 0149, 0156, 0159; protocol §4.14, §4.15, §10.
