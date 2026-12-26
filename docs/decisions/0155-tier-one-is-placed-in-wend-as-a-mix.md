# 0155. Tier 1 is placed in Wend as a mix, counted by what a party can meet

- **Status:** Accepted, 2026-12-25, Stas's `/lgtm` on table #906; superseded in part (the one coast quest at `wendmouth_spare`) by [0163](0163-each-of-the-nine-quests-has-its-own-place.md)
- **Date:** 2026-12-24
- **Decided by:** Stas, on this PR (scope `docs/scope/tier-one-in-the-world-scope.md`, §9 questions 1 and 3); drafted by Yan from Zoya's board page of 2026-12-24

## Context

On 2026-12-24 Stas made the whole SRD 5.2.1 tier 1 a v1.0 gate (07:22Z, card option «Весь первый ярус SRD») and asked for a content pack of NPCs, events and small things so that every tier 1 entry appears in the world at least once (07:25Z). The recount of that day (`srd-coverage/tier1-in-the-world/tier1-in-the-world-2026-12-24.csv`, shared files): of 217 monsters, 141 spells and 79 magic items, nat20-studio at `content.lock` bd76b5a places 9 monsters, 27 spells and no item. 208 monsters, 114 spells and 79 items need a place; 122 monsters and 18 spells are in core now, the rest land with Things, New trades, Wings, Water, Summons, the long tail, the Godmother and Own hero.

Two choices follow: which vehicle carries the entries, and what counts as "in the world". Zoya's caps (her board page, §1) keep a piece readable: a zone scene stands 1 kind that resists and 1 as weather, a person holds 1 item and casts up to 3 spells, a stock holds 3 to 5 items, a site quest meets 6 to 10 creature kinds. Under those caps the 208 monsters alone need over 100 pieces (her estimate). The Mill, *Fair in Wend* and *The Way Back* are exit-run contracts.

## Options

### Vehicle

#### A. A mix
One coast quest at the free slot `wendmouth_spare` for Water, most of Flight and part of the long tail; a zone set of drawn scenes for the in-core beasts and humanoids; a people-and-stock pass for items and casters; spells through the class lists.
- Pro: each entry gets a home that fits Wend's lore and pays owed deeds (Zoya names 7 owed deeds it reads).
- Pro: Wave 0 starts on the 122 in-core monsters and 18 spells with no box; each later wave lands when its box does.
- Pro: no exit-run pack changes.
- Con: about 75 to 140 pieces and about 18 to 31 studio PRs (Claude's estimate, scope §8), each needing Stas's merge.
- Con: an entry in a drawn scene may go unmet in any one run.

#### B. One big tier 1 pack
- Pro: one place to look; one pack to test.
- Con: far beyond a site quest's cap of 6 to 10 kinds; Zoya: "a third kind turns a problem into a zoo".
- Con: it waits on every box at once, so nothing ships until the last rule lands.

#### C. Additions to the existing packs
- Pro: no new places; players already go there.
- Con: changes the Mill, *Fair in Wend* and *The Way Back*, which are exit-run contracts; each change reopens what their exits proved.

#### D. A bestiary place outside the story (a menagerie or an arena)
- Pro: cheapest per entry; one scene can show many kinds; easy to count.
- Con: no deed, no reader, no story: against Zoya's rule that every new piece writes at least two deeds, each with its reader (board §5).
- Con: Vera's test: a catalogue is where she quits (Zoya's stock cap note).

### Counting rule

#### 1. A studio file names it
- Pro: a test with no model can check it from the files alone.
- Con: a name in a rumour or a list counts while no party can meet it.

#### 2. A scene, person or stock can put it in front of a party
- Pro: matches Stas's ask ("присутствовал в мире").
- Pro: still checkable from files: the coverage check reads creatures in scenes, items on persons and in stocks, spells on casters and on the clerk's class lists.
- Con: more pieces than rule 1.

## Decision

Proposed: vehicle A with counting rule 2. A is the only option that keeps the exit-run packs unchanged, stays under Zoya's caps and lets the in-core entries ship before the rule-bound boxes. Rule 2 counts what Stas asked for. Spells count through the clerk's class lists, plus a named caster for each of the about 25 that shape a scene (scope §9 question 2). Entries that break the tone go on a hold list Stas accepts one by one (scope §9 question 4).

## Consequences

- One table code row: a read-only coverage check in `nat20-dev` (scope §4 row 1). No contract change.
- Scene and pack text is nat20-studio work, one studio PR per batch, each with Zoya's board check and Vera's read; Stas merges studio PRs.
- No piece is added to the Mill, *Fair in Wend* or *The Way Back*.
- A hold list exists only as a file Stas accepted; the coverage check fails on anything neither placed nor held.

## Revisit when

- The first 3 Wave 0 studio PRs show a price per piece that puts the box over Stas's review hours for v1.0: then the looser counting of the scope §8 (draw tables of up to 6 kinds) or option D for the remainder is reopened.
- A v1.0 exit run's sweep shows placed entries no run met, and Stas wants met, not placeable.
- Stas adds a new map place (Zoya's question 10 B) or a later chapter takes the hold list.

## Sources

- Scope: `docs/scope/tier-one-in-the-world-scope.md` (this PR).
- Zoya's board page, `srd-coverage/tier1-in-the-world/zoya-board-2026-12-24.md` (shared files).
- The recount, `srd-coverage/tier1-in-the-world/tier1-in-the-world-2026-12-24.csv` (shared files).
- Roadmap and milestone: table #903 (`docs/roadmap.md`, "SRD tier 1"; `tasks/tier-one-in-the-world/milestone.md`).
