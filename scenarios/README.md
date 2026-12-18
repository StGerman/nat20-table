# Scenario packs

An adventure is a scenario pack: a folder the game loads from any path (decision 0031, M6 spec §4). Each folder here is one pack; a pack can just as well live in its own repo or a private folder.

```
<pack>/
  adventure.json   the skeleton: format_version, scenes in order, exits, NPCs, check hints,
                   target times, the prose files it uses (schema: scenarios/adventure.schema.json)
  prose/           Markdown the DM reads as written; prose/npcs/ has one file per named NPC
  scenes/          the engine's scene files, one per scene (contract-typed, protocol §2.1)
  README.md        credits, licence, scene list
```

Shared setting text goes in `lore/` at the repo root; a pack names the lore it uses in its skeleton.

A pack lists no party: the world's `world.json` names its default table, who sits in seat order and whose seat is the human's, and each character is `characters/<id>/` at the repository root: `build.json` (what the engine builds) and `character.md`, a header everyone may see (`name`, `name_ru`, `names`, `pronouns`, `look`, `look_ru`) above the character's card (MAP-47, characters design §6).

A personality card is the only character text in an AI player's prompt besides its sheet. It is a `# Name` heading, a sentence on who the character is, and these `##` sections (`CARD_SECTIONS` in `crates/nat20-table/src/pack/adventure.rs`; the pack check refuses a card that lacks one):

- `## Goal`: what the character wants from the adventure.
- `## Temperament`: how it meets people and trouble.
- `## Quirk`: one habit the others notice.
- `## With the party`: its view of each companion at the start.
- `## Voice`: how it talks.
- `## What I play for`: the player's archetype, in the player's own voice (`bible/player-archetypes.md`); it says what they take up and when they would rather watch. A card with no archetype has `## Talk and silence` in its place: four lines, "Speaks when…", "Acts without a word when…", "Stays silent when…", "Turns to the others…" (party talk §4.5).

A card may add `## Voice in Russian`: how the character sounds in Russian, in our own Russian words, with a line or two of example speech and the words it never uses. The cards are English and a Russian run (`--lang ru`) otherwise translates the voice word for word ("my dears" becomes a grandmother's «мои дорогие»). Only a Russian run's prompt carries the section, after its language rule; an English prompt never sees it.

Any character may be played by an AI, so the human's character gets a card too. `characters/torva/character.md` is a worked example.

To make a pack, copy an existing one and change it. To check one, here or anywhere else:

```bash
cargo run --release --locked -p nat20-devkit -- pack check <pack folder>   # no folder: every pack in scenarios/
```

The skeleton's type is `crates/nat20-table/src/pack/adventure.rs`; `scenarios/adventure.schema.json` is the editors' copy, frozen since the TS table left, so a new field is in the type before it is in the schema. A change that old packs can't read bumps `format_version`, and the game keeps reading the old version until those packs are migrated.

## A scene that is text

A scene may be one text file instead of a hand-written scene file (MAP-45, decision 0115, `docs/design/text-scenes-design.md`). The skeleton then lists the scene by its id alone, `{ "id": "s3_mill_yard" }`, and `scenes/<id>.md` holds a short header and the prose the Narrator reads:

```markdown
---
place: mill_yard
title: The mill yard
title_ru: Двор мельницы
later: [snitt]
on_end:
  - when: surrender
    remember: snitt_yielded
  - when: won
    remember: yard_to_the_end
---

**Read aloud.** ...

**Who is here**

- Four goblin warriors (`goblin_warrior`): two at the woodpile (`woodpile`), two at the mill door (`mill_door`).
```

- The header holds only what the engine or another scene reads later. `place` and `title` are required. `here` lists the people who stand at the opening and `later` those who may come or whom a creature may come to be; `on_end` is what the world remembers of the scene's fight; `checks` holds a check a deed or coin hangs on, in the engine's scene-file type. Optional: `title_ru`, `beat`, `target_minutes`, `rest`, and `enter`, the place anchor the party comes in by (the place's first door or edge without it).
- Everything else is sentences: who stands where ("Who is here", with the creature-list entry and the anchor in backticks), how a fight starts and can end, where the scene leads (the next scene's id in backticks). The Narrator places the creatures and names each fight's terms; the engine writes every deed. A person of `here` stands under their own id as the creature's handle, as a scene creature that is a person does, so the seat's person card finds them.
- The pack needs `stat_blocks` (format 2), since every creature of the scene comes from that list.
- `nat20-dev pack places` writes `scenes/<id>.json`, the bare scene of the place (its anchors and the way in); never edit it. The pack check fails on a stale one, on a header that does not read, on an id in backticks that is no creature-list entry, anchor of the place, person, scene, check, flag or deed, and on a header deed that nothing reads.
- *The Silent Mill* carries `scenes/s3_mill_yard.md` beside its hand-written yard: the text of the proof (MAP-46). The Mill does not list it and plays its JSON yard; the TS table's proof that played a copy of the Mill with that yard left with the TS table (CON-56).

Format 2 adds `stat_blocks`: the creatures the DM may bring in beyond the scene files (API-33, AGT-24), each with an entry id, a stat block, a side, an optional name and what it carries. Only a pack that lists some gives the DM `place_creature` and `start_fight`; the DM names an entry, never a stat block or coin. The pack check places each entry beside the party in the last scene, so an unknown stat block, side or item is caught before play. A format 1 pack, such as *The Silent Mill*, lists none.

A pack committed to this repo carries only our own text or CC-BY text (Rule 7). A private pack built from a published adventure stays outside the repo.
