# SRD bestiary («Бестиарий SRD»): scope

Status: Proposed. Drafted 2026-12-12 on main 5cecc6a at Stas's ask (2026-12-12, thread "Map dependencies between milestones": «Ok for all recommendation»); accepted when Stas writes `/lgtm` and this PR merges. The system design is Lev's, after this page. No number (decision 0085).
Inputs: `tasks/srd-bestiary/milestone.md`; `tasks/srd-bestiary/ENG-53.md`; `docs/roadmap.md` (table #714), sections "Order now" and "SRD tier 1"; the per-item list of 2026-12-11, `srd-coverage/tier1-classification-2026-12-11.csv` in the project's shared files (not in this repo); fork `StGerman/nat20` `master` at 8e7a26e.


## Stas's answers (2026-12-12)

Stas answered §9 in the thread, 11:44Z: «Что входит в коробку - Все да». So: (1) Recharge moves here; (2) Unconscious and Deafened go to New trades; (3) Petrified and the Basilisk are held until a box brings a way back from stone: his yes went to the thread's question 3, which recommended the design's §15 question 5 (hold) over this page's §9 question 2 (keep); (4) the box is stock. The box therefore carries Grappled with its escape, Frightened, Charmed, swarms, condition immunity and Recharge, and accounts for 120 monsters: 119 to land and the Basilisk held. Where the sections below still say 108 or list Unconscious, Petrified or Deafened, this section wins; the counts are redone when the rows are filed.

## 1. Goal

The SRD 5.2.1 monsters of danger rating (CR) 4 and under that need no rule outside this box are in core, pinned by the table, so a scene file can name any of them.

## 2. In

The count, recounted from the per-item list with Restrained in this box (ENG-53):

| | Monsters | Share of 206 |
|---|---|---|
| Data only | 88 | 43% |
| Need only this box's rules and Restrained | 20 | 10% |
| **This box lands** | **108** | **52%** |
| Would add if Recharge moved here (§9 question 1) | 12 | 6% |
| Wait on other boxes: Wings 54, the Godmother 7 (spellcasting) or 19 (if Recharge stays), Water 11, long tail 9, New trades 4, Summons 1 | 86 or 98 | 42% or 48% |

The roadmap's row says 24 rule-bound monsters land here. That counts a monster in the last box its rules need, in table order, with the Godmother's rules counted as already there. 4 of the 24 (Ankheg, Basilisk, Doppelganger, Sea Hag) also need Recharge, so on its own this box lands 20, not 24.

1. **Rules into core** (Rule 6, registry JSON over code, a test in `core/tests/` per clause, a `docs/PROGRESS.md` row): Grappled with its escape, Frightened, Charmed, swarms, condition immunity, Unconscious, Petrified, Deafened. On `master` 8e7a26e none of them is in `assets/registries/effects/conditions/`; it holds Exhaustion, Incapacitated, Paralyzed, Poisoned and Prone. Of the 20 rule-bound monsters, Grappled is needed by 13, Restrained by 4, swarms by 3, Frightened by 3 and Charmed by 1. Unconscious, Petrified and Deafened land no monster in this box (§9 question 2).
2. **108 stat blocks into core's own tree** (`assets/registries/monsters/`, core's ids), the way the 14 blocks on `master` are (`wolf.json`: SRD 5.2.1 wording in `_comment`, gear, effects). By CR: 0: 18, 1/8: 10, 1/4: 18, 1/2: 14, 1: 13, 2: 18, 3: 11, 4: 6. Sources per Rule 7: SRD 5.2.1 numbers, cross-checked once against 5e-bits; no Foundry fields in this box (design §6). The three monsters Rule 7 names for scrambled scores are not among the 108.
3. **Dropped with a note**, per block, until their rule exists: senses (108 of the 108), speeds other than walking (42), shape change (2), sunlight (3). Condition immunity is carried, not dropped, for the 18 landed blocks that have it.
4. **A landed list in the fork**: each landed monster, its rules and its dropped fields, so the count is checkable on `master` and no longer lives only in a shared file.
5. **The table pin** moved in its own `table:` PR (Rule 5). Scene files already name a core block by short id (`crates/nat20-api-server/src/adapter/monster.rs`), and the contract's `Condition` enum in `crates/nat20-api-contract/src/vocab.rs` lists 14 conditions, Exhaustion being a sheet level.
6. **Cultist and Giant Wolf Spider** are among the 88. The Godmother's scope §2 item 3 also names them. This box builds them; the Godmother's pass, already listed under Waiting on Stas in the roadmap, drops them from its list.

Delivery (KR B4): a content factory with auto-approval. In the fork the only design path is `.github/` (decision 0125), so stat-block and rule PRs merge on `ci-ok` and 🟢 with no `/lgtm`, unless a PR reaches its fifth 🟠 (decision 0125, as amended by 0126). The table pin PR is a code PR and merges the same way.

## 3. Out

- Monsters above CR 4, and the 98 at CR 4 and under that need Wings, Water, Summons, New trades, the long tail, or the Godmother's rules: Recharge and spellcasting, unless §9 question 1 moves Recharge here.
- Any table-side work: seat lines, the sheet, the Narrator's prompt. It waits for the cutover (roadmap, "SRD tier 1"; CON-55).
- Placing the new monsters in a pack or scene. That is story work (Zoya, Stas).
- Spells, items and features that use this box's conditions (Sleep, Charm Person, Turn Undead and 13 more in the list): their boxes cast them.
- Restrained: ENG-53, a dependency of this box, not its work.

## 4. Exit criterion

Each row names its lowest layer (decision 0080). No row needs Stas at the table or a live run.

1. Each rule in §2 item 1 has a core test per SRD 5.2.1 clause: core test, no model.
2. Each of the 108 blocks has its row in core's `stat_blocks_match_the_srd` test (AC, HP, speed, CR, XP, skills, saves), plus a test for each action or trait that lays a condition or uses a rule of this box: core test, no model.
3. The landed list (§2 item 4) has 108 names. A test fails if a name has no block, or if a block's note leaves out one of its dropped fields: core test, no model.
4. The table pins a core rev that holds all 108, and one test spawns each by its short id: table test, no model.
5. Each condition this box adds reaches its contract `Condition` value in the views that show conditions today: table test, no model.

Recommended, not an exit row: one small scripted fight against a grappler (Constrictor Snake) and a swarm after the pin; subscription only, no Stas hours.

## 5. Scope litmus

Phrases a player would type, if a scene put the monster in front of them:

1. "I break out of the snake's coils": better once a scene has a Constrictor Snake; not at this exit.
2. "I hit the rats, all of them": same, Swarm of Rats.
3. "I shake off the fear and charge the mummy": same.
4. "I pull my friend out of the crocodile's jaws": same.
5. "What is that thing?": no change; the Narrator already describes foes.

0 of 5 get better at this exit: the box is stock for later packs. Fewer than 3, so it goes to Stas (§9 question 3).

## 6. Questions for the system design (Lev)

1. How rules and blocks split into PRs, how many blocks per PR, and how often the table pin moves, so the hero's core half in the same fork does not conflict with them in `assets/registries/.schemas` and `docs/PROGRESS.md`.
2. The factory: what an agent is given to author a block, which test catches a wrong number before 🟢, and who checks a source is CC-BY-4.0.
3. Grappled's escape and swarms: does the table need a new command or event for them (Rule 1), or does the contract stay unchanged?
4. Condition immunity and swarms in views (Rule 3): which view shows them, if any.
5. The landed list: format and place in the fork, given `master` holds core and fork upkeep only (Rule 6).
6. Any new player-facing line. If there is one, Vera reads it.

## 7. Rows that would follow

After this spec and the design merge; ids from `npm run tasks -- next` on 2026-12-12, to be retaken when filed.

- ENG-54 to ENG-61: one per rule in §2 item 1 (Grappled, Frightened, Charmed, swarms, condition immunity, Unconscious, Petrified, Deafened).
- MON-13 to MON-20: stat blocks, one per CR band (0, 1/8, 1/4, 1/2, 1, 2, 3, 4), or as the design splits them.
- DAT-5: the landed list and its test.
- One `table:` pin row, or one per pin move, as the design says.
- Changes to `tasks/srd-bestiary/milestone.md` when the rows are filed: the exit criterion from §4; the count of 24 corrected to 20 (or 32 with Recharge); Recharge added to the rules if question 1 says so.

## 8. Cost

- Stas: 2 reads with `/lgtm` (this page, Lev's design), answers to the questions below, 0 table hours, 0 code reviews (decision 0125), plus a `/lgtm` for any PR that reaches its fifth 🟠.
- Subscription: one thread per PR with `/code-review high`; about 17 to 26 PRs (8 or 9 rules, about 8 block batches, 1 to 8 pin moves, the list). No live runs.
- Calendar: not priced; the roadmap holds no baseline for fork PR throughput.

## 9. Questions for Stas

1. Move Recharge from the Godmother into this box, as Restrained moved? Recommendation: yes. Price: 1 more core rule PR and no extra read for you. It lands 12 more monsters (108 to 120, 52% to 58%), Giant Spider among them, which leaves the Godmother's core monster work with Cultist Fanatic and spellcasting only. The Godmother's scope and design change in the pass already waiting on you. The other 18 monsters that need Recharge still wait on Wings or spellcasting.
2. Unconscious, Petrified and Deafened land no monster here: their takers are spells (Sleep, Blindness/Deafness, Silence) and monsters that also need flight or Recharge. Keep them here or move them to the box that casts the spells? Recommendation: keep Petrified if question 1 is yes (Basilisk then lands), move Unconscious and Deafened to New trades. Saves 2 PRs.
3. At this exit no player meets a new monster (§5, 0 of 5). Accept the box as stock for later packs? Recommendation: yes; no pack or scene is added here. The sweep lists any landed monster no run has used by the v1.0 exit.
