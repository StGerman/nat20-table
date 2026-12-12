# Writing for Fine Print

This page is for someone who writes scenes, people, places or lore for the game and does not write code. It says which files are yours, which rules they follow, and how a change gets in.

## What a writer touches

| Path | What it holds |
|---|---|
| `scenarios/<pack>/scenes/` | One file per scene. A text scene is `<id>.md`: a short header, then **Read aloud**, **What the characters can notice**, **Who is here** and **Running it** (decision 0115; `the_silent_mill/scenes/s3_mill_yard.md` is a worked example). Older scenes are `<id>.json` |
| `scenarios/<pack>/prose/` | What the Narrator reads for a scene, and one file per named person in `prose/npcs/` |
| `scenarios/<pack>/cards/` | Personality cards: one per party member an AI may play (`scenarios/README.md` lists the sections) |
| `scenarios/<pack>/adventure.json` or `campaign.json` | The pack's skeleton: scenes in order, exits, people |
| `worlds/wend/` | The shared world: its people (`npcs.json`), places (`places/`), customs, goods and map, with their pictures |
| `lore/` | The setting, in prose |
| `.claude/skills/zoya/references/` | The storytelling bible: Commandments, Examples, the compass of the current world, the reference narration |

The task list (`tasks/`), the designs (`docs/design/`) and the decision records (`docs/decisions/`) are the engineers' side. Read them when a rule sends you there; you do not have to edit them.

## The rules, in the order they win

1. **The storytelling bible**, `.claude/skills/zoya/references/commandments.md`: the thesis, how a people, a person and a story are built, the voice, and the lines no story crosses. Its last section, "Building with them", is a checklist for a person, a place and a story.
2. **[STYLE.md](STYLE.md)**: words, names and the form of address.
3. **The scene format**, `docs/design/text-scenes-design.md` §3, and the four rules below.
4. **Content and licences**, CLAUDE.md Rule 7: the rules and monsters come from the SRD 5.2.1; everything else is our own text. Never copy from a published adventure, a rulebook or another game.

## Writing a scene

A scene is one text file. Four rules, all prose:

1. **The stake is in Read aloud.** What the party came for, or what it loses by waiting, is heard before anything else. In a fight scene, before the fight starts.
2. **A fight scene opens Running it with two lines:** `**The fight asks:**`, one question the fight puts to the party every turn, and `**If the party falls:**`, one sentence on what a loss brings.
3. **What the characters can notice names at least two things of the place** that a character can use: cover, height, a door, water.
4. **Ends before middles.** Every way the scene can end is one `The scene ends when …` line in Running it, with the next scene's id, and it says what the party carries out: seen or unseen, hurt, warned, a prisoner. A loss is an end. An end that is the same whatever the player did makes their choices decoration.

And five things a scene never does:

- It never reads a choice out as a menu. The player's own words reach one of the written choices.
- It never orders a creature's target or move in a fight. The engine moves the creatures; the scene says how the Narrator tells what the engine did.
- It never rules a success, sets a number or says a roll happened. Only the engine rolls (CLAUDE.md Rule 4).
- It never puts a person's spoken line in their Voice. A line lives in Running it, under the moment it answers, and plays once. Voice says how a person talks, never what they say.
- It never counts a deed nothing reads. A deed matters only if the header writes it and a later scene reads it back.

Road cards are being turned into scenes (decisions 0109 and 0124): write a scene, not a new road card.

## Before you open a pull request

- **Play it on paper.** Give a reader the party, then Read aloud, and answer each of their moves only from your file's sentences. Where the file is silent you have found a hole. A scene is ready when the reader chooses for themselves in every turn.
- **Ask Zoya**, the dramaturg, for a read: `/zoya read <pack>` in Claude Code. She checks the scene against the bible and against the other quests, and her page goes in the pull request.
- **Ask Vera**, the first-time player, to read every line a player will see: `/vera <file or text>`. Give her only the text a player would see. Quote her answer in the pull request as she wrote it.

## How a change gets in

- One concern per pull request, titled `table: …` in plain English, described as Before / After / How (CLAUDE.md Rule 8).
- A pull request that changes only Markdown skips the code checks. Every pull request gets a Claude review, and merges by itself once that review is 🟢 and the checks are green.
- A change to the bible, or to anything under `.claude/`, `docs/design/`, `docs/decisions/` or `docs/scope/`, also waits for Stas to read it.

## Licence

Our adventure content is CC-BY-4.0, with the credit and the SRD notice in `NOTICE.md`.

## Where this is going

The writers' files are planned to move to a repository of their own, nat20-studio, together with the map generator (`tasks/rust-table/CON-56.md`). This page will become that repository's front page.
