---
type: Task
id: MAP-58
title: "The prologue as a pack: seven text scenes, from the outer quay to Wendford green (own hero, design §7 E9, part 1 of 3; prologue party PR 6)"
pri: P1
dest: Ours
size: L
state: partial
area: "7. Maps and scenario (E7)"
---

Design §6.1 to §6.3 and §7 E9, and `docs/design/prologue-party-and-handoff-design.md` §4 and §8 PR 6: the seven scenes of nat20-studio `references/prologue/` become a pack the table plays, in nat20-studio, then the `content.lock` move here:
- the skeleton with its `site` on the Mill's map and `then: the_silent_mill`, its stat blocks and ledger holders, and each scene's anchors;
- `company` in every header, and `closes` with the experience of a lost yard: 250 by day, 200 at dusk (Decision 4);
- the owner of the show as one entry with `role: left`, listed where the knight stands, who pays the signed hands in the yard before a lost run closes; Bren's pronoun;
- two notes for each of the other three routes on each companion's card, with the papers in their readers' notes, and the scenes' sentences keyed on who left and on the hero's trade.

The road is told, never a `travel`. The limits of §6.1 hold. The last scene's endings and its last bullet are MAP-93's.

Done: exit row 6. Lowest layer: a test with no model (`pack load` walks the four routes and finds 300 XP on each way to the Mill); then the prologue's half of the party design's exit row g, a live run smaller than the exit run (scenes 2 to 4 on two routes, the fighter's and the cleric's), counting the Narrator's calls on the hero's seat in turns about the knight. Zoya's board check and Vera's read of a scene sample quoted in the PR.

## Status

partial. 2027-01-01: the prologue is a pack in the game. *The Lodger's Birthday* (`scenarios/the_lodgers_birthday/`, seven scenes, seated by role, `then: the_silent_mill`) and its five people merged as studio #77, which carries what was reviewed as studio #58 and studio #67 (Zoya's two reads and Vera's reads are quoted there), and `content.lock` names it. `pack load` walks the four routes and finds 300 XP on each way to the Mill. With the lock, the book saves the made hero at level 1 (`made_hero::save_made`, H1 of the hand-off design, taken literally: a hero made before this stays at level 2), `/admin/adventures` names no hero for a pack seated by role, and the tests that read the studio's cards set aside the route notes the cards now hold. Bren's card says `he/him`, since a pack seated by role needs a pronoun for each of the four (design O1), so the Narrator's brief names it at every table. Design rule S8 is narrowed to a paper written before the scene opens: the carters' paper is written at the table and is on no card. The wording of S8 is Stas's to confirm. Left: the prologue's half of exit row g, the live run of scenes 2 to 4 on two routes, which waits for a table free to play it. Not built, in the studio PRs for later: papers in the run's language (MAP-98), Hannah's stop in *The Way Back* (MAP-99), Vera's points on the openings.

Was: todo. Lane D. Waits on API-79 (story XP), CON-92 (the hero and the party seated), MAP-57 and MAP-59 (the paper and the companions). The longest content row; split by stop in the PR if it grows. Written 2026-12-14 (Yan) on Stas's go of 2026-12-14 21:01Z (quoted in `tasks/own-hero/milestone.md`), in the PR of the scope draft `docs/scope/your-own-hero-scope.md`, so it reaches main only with that scope on his `/lgtm`.

2026-12-14: API-79 built story XP as a scene's `endings[]` and the DM command `end_scene{ending}` (protocol §4.14). This row also adds `endings` to the text-scene header (`crates/nat20-table/src/pack/text_scene.rs`, expanded into the scene file) and the Narrator's `end_scene` tool (`agents/dm.rs`, `tools.rs`, the text-scene check's tool list).

2026-12-26: the text-scene header takes `endings` already, and the Narrator's `end_scene` tool with the deed index's count of `endings[].remember` landed with MAP-71 (The Yellow Flag needs both first). What is left here is the three stops themselves.

2026-12-27: the scenes are written (nat20-studio `references/prologue/`, seven scenes). They cannot be a pack yet: nothing seats one, then two, then four of the company, stands the one who left as a person, or passes the table to the Mill with what the hour earned. `docs/design/prologue-party-and-handoff-design.md` and decision 0169 (both Proposed) say how; the rows for its PRs come when Stas accepts it. Not waiting on it: the Halfway yard's place record and plans, and the prologue's people in `npcs.json`.

2026-12-28: Stas answered the design's five cards (the Mill's title page between the two; level 2 after a lost yard; the unsigned hero written beside the paper; a dead companion stays dead; a cut prologue starts again), and the design and decision 0169 are Accepted with them. The rows for the design's ten PRs are Yan's, next. The two places with their plans and the five people are written and wait in nat20-studio (studio #56, studio #58).

2026-12-30 (Yan): this row is PR 6 of the party design's §8, retitled, since the scenes are seven. What it waits on now: CON-153 (the format), CON-154 (the seating) and MAP-92; API-79 is done, and the paper is in the lore and the packs (studio #55). The live run needs CON-92's last part too, a made hero at an all-AI table, or a person at the phone. The Rust `nat20-dev play` plays a pack from its first scene and has no way to play chosen ones, as the old `play:scene` did, so scenes 2 to 4 are reached through scene 1.

Done and waiting in nat20-studio: the places `cork_outer_quay`, `wendmouth_quay_gate` and `halfway_yard` with their plans, the last two places by studio #56 (merged 2026-12-29, in `content.lock`); the five people in `worlds/wend/npcs.json` (the boatman, the watchman, Hannah, Edna, Jessa) in studio #58, still open.

2026-12-30: two things ride on this row's lock bump. H1 of the hand-off design: the book saves the made hero at level 1 (`made_hero::save_made` saves level 2 today), left out of CON-155 because until the prologue is a pack a level 1 hero would have nothing to play but the Mill, which is written for level 2. And API-123 before the yard fight is played: a party carried into a text scene stands on one point, and a scripted foe reaches only the first of it.
