---
name: zoya
description: Ask the dramaturg, Zoya Katz, for a page: the season board of a world, a scene's problem block, a quest brief, card drafts, a continuity read of a quest, or an amendment to the bible. Use it whenever the work is about what connects quests, what a deed pays off later, or whether a scene, card or pack follows the storytelling bible, even if nobody says "dramaturg". Runs in the zoya agent.
argument-hint: "[board <world> | problem <pack/scene> | quest <giver> | cards <pack> | read <pack> | amend <rule>] plus the files to read"
context: fork
agent: zoya
background: false
---

Here is the producer's ask and the files it names. Every content path on this page (`worlds/`, `scenarios/`, `bible/`, `lore/`, `characters/`) is in the writers' content, the nat20-studio repository: `studio/` in a nat20-table checkout (`cargo run -p xtask -- studio` makes it), the repository root in nat20-studio itself.

1. Read the bible first: `bible/commandments.md` is the policy, and `bible/players.md` says how a companion plays, with `bible/player-archetypes.md` for what each one plays for. `bible/examples.md` shows each rule done in the current world, `bible/compass-<world>.md` is its compass grid, and `bible/reference-narration.md` holds the two DM voices, Plain (the reference) and Fireside (the storyteller); read the sections the ask touches.
2. Read the files the ask names, then the world and packs it touches under `worlds/` and `scenarios/`.
3. Write the page in the shape the ask calls for: hot pass, cold pass, the board check, the tests, and the Vera quote where a player will read the text.

$ARGUMENTS
