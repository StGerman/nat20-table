# Writing for Fine Print

This page is for someone who writes scenes, people, places or lore for the game and does not write code. It says which files are yours, which rules they follow, and how a change gets in. The files are in [nat20-studio](https://github.com/StGerman/nat20-studio), and the paths below are that repository's.

## What a writer touches

| Path | What it holds |
|---|---|
| `scenarios/<pack>/scenes/` | One file per scene. A text scene is `<id>.md`: a short header, then **Read aloud**, **What the characters can notice**, **Who is here** and **Running it** (decision 0115). `scenarios/the_silent_mill/scenes/s3_mill_yard.md` shows the header and the four parts; `scenarios/the_silent_mill/prose/` shows how a scene and its people are written by the rules below. Older scenes are `<id>.json` |
| `scenarios/<pack>/prose/` | What the Narrator reads for a scene, and one file per named person in `prose/npcs/` |
| `scenarios/<pack>/cards/` | Personality cards: one per party member an AI may play (`scenarios/README.md` lists the sections) |
| `scenarios/<pack>/adventure.json` or `campaign.json` | The pack's skeleton: scenes in order, exits, people |
| `worlds/wend/` | The shared world: its people (`npcs.json`), places (`places/`), customs, goods and map, with their pictures |
| `lore/` | The setting, in prose |
| `bible/` | The storytelling bible: Commandments, Examples, the compass of the current world, the reference narration |

The task list (`tasks/`), the designs (`docs/design/`) and the decision records (`docs/decisions/`) are the engineers' side. Read them when a rule sends you there. You rarely edit them. Two cases come from CLAUDE.md Rule 8: a pull request that closes, opens or changes a task edits that task's file, and one that makes or changes a decision adds or updates its record.

## The rules, in the order they win

CLAUDE.md wins over every page here. A writer meets four of its rules: how a pull request is made (Rule 8, below), only the engine rolls (Rule 4), hidden values never reach a player (Rule 3), and content and licences (Rule 7: the rules and monsters come from the SRD 5.2.1, everything else is our own text; never copy from a published adventure, a rulebook or another game). Under it, the writers' own pages, in order:

1. **The storytelling bible**, `bible/commandments.md`: the thesis, how a people, a person and a story are built, the voice, and the lines no story crosses. Its last section, "Building with them", is a checklist for a person, a place and a story.
2. **[STYLE.md](STYLE.md)**: words, names and the form of address.
3. **The scene format**, `docs/design/text-scenes-design.md` §3, and the four rules below.

## Writing a scene

A scene is one text file. Its header's `matters` says in one sentence what in the scene is worth having and for whom: the Narrator plays toward it, and carries it along when the party goes another way.

**Write what people want, not what they say** (decision 0182). The Narrator makes the words; you give it what the words come from.

- **For each person,** on their page in `prose/npcs/`: who they are, how they talk, what they want, know, fear and won't do. What a person knows stands there even when only one check brings it out.
- **For the place:** what can be found in it.
- **For the scene:** `matters`, the ways on, and its secrets with the moment each may come out.
- **Words of a person** stand in the file only where another scene or a roll hangs on them: an oath, a password, a promise. Words in Read aloud are an example of how they talk.
- **No order of steps.** Say what is true and what would change it. Steps stay only around a tool call that needs them, such as coin that has to pass through three hands.
- **A foe wants something too.** Say what would make them give up, run or come to terms. Never write that they will not.

Then four rules, all prose:

1. **The stake is in Read aloud.** What the party came for, or what it loses by waiting, is heard before anything else. In a fight scene, before the fight starts. Read aloud tells only what the party can see and hear: a fact nobody there could know by looking comes from a person's mouth. It is 80 words at most, so the player acts within half a phone screen: where they stand, who is there and what is happening now. How they came here is one clause; every other line and detail goes under the moment that calls for it, in What the characters can notice or Running it, and plays when somebody looks, asks or acts.
2. **A fight scene opens Running it with two lines:** `**The fight asks:**`, one question the fight puts to the party every turn, and `**If the party falls:**`, one sentence on what a loss brings.
3. **What the characters can notice names at least two things of the place** that a character can use: cover, height, a door, water.
4. **Ends before middles.** Every way the scene can end is one `The scene ends when …` line in Running it, with the next scene's id, or `no next scene` where the quest ends there, and it says what the party carries out: seen or unseen, hurt, warned, a prisoner. These are the ways you know of: the party may go elsewhere, and come back to the scene as they left it. A loss is an end. An end that is the same whatever the player did makes their choices decoration.

And four things a scene never does:

- It never orders a creature's target or move in a fight. The engine moves the creatures; the scene says how the Narrator tells what the engine did.
- It never rules a success or says a roll happened: only the engine rolls (CLAUDE.md Rule 4). How hard a check is and what a thing pays are yours to write in the file. A check written as a sentence runs on the SRD's ladder, so give it DC 5, 10, 15, 20, 25 or 30; only a check in the header's `checks` list, the kind a deed or coin hangs on, keeps another number, and a check on a choice of the header's `decision` is on the ladder too. For an act the file did not foresee, the Narrator picks the check from the SRD's ladder; no amount is worked out in play (bible, Guardrails 1).
- It never puts a person's spoken line in their Voice. Voice says how a person talks, never what they say.
- It never counts a deed nothing reads. A deed matters only if the engine writes it from the header, or the scene's sentence names it for a fact a player earns without a roll, and a later scene reads it back (bible, Consequence 2 and 5).

Road cards are being turned into scenes (decisions 0109 and 0124): write a scene, not a new road card. Such a scene's decision is shown with its choices, and the party votes: as a Hired Blade the human gives their word first; a human who owns the caravan makes the call last, after the Blades' advice (decision 0062).

## Before you open a pull request

- **Play it on paper.** Give a reader the party, then Read aloud, and answer each of their moves only from your file's sentences. Where the file is silent you have found a hole. A scene is ready when the reader chooses for themselves in every turn.
- **Ask Zoya**, the dramaturg, for a read: `/zoya read <pack>` in Claude Code. She checks the scene against the bible and against the other quests, and her page goes in the pull request.
- **Ask Vera**, the first-time player, to read every line a player will see: `/vera <file or text>`. Give her only the text a player would see. Quote her answer in the pull request as she wrote it.

## How a change gets in

- One concern per pull request to nat20-studio, on a branch named `studio/<short-description>`, titled `studio: …` in plain English, described as Before / After / How (CLAUDE.md Rule 8). Its CI loads every pack the way the table does (`pack load`); a pack that does not load does not merge. A studio pull request merges by merge commit, never squash.
- A change to the bible (`bible/`) needs Zoya's read of it in the pull request (`/zoya amend <rule>`, with the diff of your change), quoted there (decision 0127).
- The table plays your change once a pull request here moves `content.lock` to it; the thread that merged yours opens that one. A change of format lands here first, reading both formats, then in nat20-studio (design `docs/design/studio-content-root-design.md` §3).

## Licence

Our adventure content is CC BY-NC 4.0 in nat20-studio, with the credit and the SRD notice in its `NOTICE.md`; a contribution there follows its `CONTRIBUTING.md`.
