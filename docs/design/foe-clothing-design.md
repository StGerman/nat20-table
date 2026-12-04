# Foes dressed by the Narrator from the scene's text

Status: Proposed, for Stas's review (2026-12-04). Task: AGT-166. Decision: 0114 (Proposed). No task rows until he accepts (regulate first).

## 1. The problem

A fight with several creatures of one kind gives the table nothing to tell them apart by.

- Third live fight on terra, Mill yard (run `scene-2026-12-04T20-26-51-097Z` in nat20-runs): the Narrator named the four Goblin Warriors by place, «мельничная дверь» 17 times and «поленница» 13 times in 37 fight lines. The engine's lines never name a place. A fourth prompt rule would only move the repeat, as the three before it did.
- The same run's seat: the human's lists and the engine's lines say «гоблин 1» to «гоблин 4», the Narrator says «гоблин у мельничной двери». The player can't tell which of the list's four the prose means. One creature has two names and neither is a picture.
- What the rules give: SRD 5.2.1 "Parts of a Stat Block", Gear: a stat block lists the gear that can be taken (Goblin Warrior: Leather Armor, Scimitar, Shield, Shortbow), "a monster that wears clothes is assumed to be dressed appropriately, and those clothes aren't in this entry", and "you may equip monsters with additional gear however you like".
- What we have: core equips a stat block's `gear` on placement (the AC comes from it), and a DM's `get_sheet` shows it as `equipment`. `get_state` and a fight's events carry no equipment, so the Narrator sees a foe's gear only when it asks; in four bench runs on 2026-12-04 one asked, twice. Core has wearable kinds apart from armour (`EquipmentKind`: headwear, cloak, gloves, boots, amulet, ring), all empty on every creature today. Clothing-type armour (`travelers_clothes`, `robe`) takes the armour slot and would cost a goblin its leather.

## 2. What Stas decided (thread, 2026-12-04)

1. A foe is told apart by what it wears or carries; its mark or its place is said only when it first shows, after it moves, or when two of a kind could be confused.
2. Nobody adds things to a scene's creatures without his word.
3. Clothing is an item: do it.
4. The Narrator gets what a foe has now.
5. A look as its own field on a creature: no. Pockets from the Trinkets table: not now.
6. The Narrator dresses the foes, by the scene's recommendations; where the scene gives none, in whatever makes sense for the scene. A scene stays simple to write: text only. The Narrator's work is to tell the scene and fit the scene to the situation and the situation to the scene.

## 3. The design

### 3.1 The scene says it in words

A scene's prose (`prose/<scene>.md`, already in the Narrator's prompt for the whole run) may carry one line under "What the characters can notice" that says what its nameless creatures wear, as a recommendation and a pool, never a list of who wears what. The scene file (`scenes/<scene>.json`) gets no new field.

For the Mill yard the line would be the band's rule Stas gave for the pictures on 2026-11-27 (`assets/generations/scenes-v1/goblin-band.md`), so prose and plates are one world:

> The Nettle Tooth goblins each wear one cheap, worn piece of sportswear over their leather: a zip track top, a shell-suit jacket, a grey hoodie with slits cut for the ears, a puffer vest, a cap worn backwards, a terry bucket hat. No two the same.

The wording is his to change; it lands only with his yes (decision 2 above). A scene with no such line leaves it to the Narrator: it dresses a foe in whatever makes sense for the scene (Stas, 2026-12-04), from the scene's own text and place, in a clothing slot only.

### 3.2 The Narrator dresses a foe once, through the engine

A new DM command, `dress{handle, slot, name}`:

- `handle`: a creature of the scene that is not a party member.
- `slot`: `headwear`, `cloak`, `gloves` or `boots`. Amulets and rings are left out: they read as magic.
- `name`: what the piece is, a few words, passed through the narration guard as a `place_creature` name is (no game statistic in it).

The engine makes a worn piece with that name in that slot: no effect, no weight, no value. It refuses a taken slot, a party member and a fight's dead (`rejected`). It logs `dressed{handle, slot, name}`. Nothing is rolled (Rule 4 untouched). AC, attacks and the stat block do not change, so the fight's balance does not.

The Narrator calls it before it first names a nameless foe, one piece a foe, so that two of a kind in one scene differ.

### 3.3 One name everywhere

Once dressed, the piece is the creature's name at the table: `names.learn(handle, …)`, the way a `place_creature` name already is. The human's lists, the engine's lines on the seat and the Narrator's prose all say «гоблин в олимпийке». «Гоблин 3» is left for a creature nobody dressed.

### 3.4 What a foe has now

At a fight's start, and in each narrate wake of a fight, the table adds one line a foe: its name and its equipment as the engine has it then (the stat block's gear, worn pieces, nothing it only carries in a pack: that stays unseen until `loot`, protocol §5). Read with `get_sheet` as the DM; no contract change for this part. The Narrator tells a miss by the shield a goblin really has and never by one it hasn't; Dina checks a named piece against the same record.

### 3.5 The prompt

The `# fights` paragraph of table #597 ("as the scene's text gives it, never a thing you add") becomes: a foe is told apart by what its kit line gives; a foe with no mark gets one piece with `dress` before it is first named: from the scene's own line where there is one, otherwise whatever makes sense for the scene. Mark or place only when it first shows, after it moves, or when two could be confused; a place is never a name.

## 4. Rules this touches

| Rule | How |
|---|---|
| 1, contract first | `dress` and `dressed` go into the contract crate, `protocol.md`, a fixture and the changelog before any server code. Additive. |
| 3, visibility | `dressed` is public: clothes are what the characters see. The kit line shows the Narrator only what a DM's `get_sheet` already shows. A player view gains nothing hidden. |
| 4, the engine rolls | No roll, no number. |
| 5 and 6, core | The adapter needs a worn piece that is not a registry record. If core can't hold one, a core PR on `demo` adds it; if that is too dear, the pool becomes item records in our overlay and `name` an id. To be checked first in PR 2. |
| Decision 0035, protocol §4.10 | "The coin a creature carries is authored, never named by the DM" stays for coin and goods. 0114 adds the one exception: a worn piece with no effect and no value, by the scene's text. |
| Scope | Loot and shops stay out. A piece has no value, so no economy follows. |

## 5. Rejected

- **Text only, no item.** The Narrator invents the piece and remembers it. Cheapest, but the seat still says «гоблин 3», nothing is recorded for Dina, and a long fight relies on the model's memory. Stas chose the item.
- **The scene's author assigns each piece in the scene file.** Repeatable and matches a plate exactly, but a new field and a hand-written list in every scene; Stas chose text.
- **Pool items in a registry.** One record a piece, a world. More to write for each new world; kept only as the fallback in §4.
- **The Narrator re-equips weapons and armour.** Changes AC and to-hit: not this design.

## 6. Would it answer the table? (scope litmus)

Five things Stas might type in a fight:

1. «Бью того, что в олимпийке»: yes, the list names him so (§3.3).
2. «Кто из них стрелял?»: yes, the kit line and the name.
3. «Что на нём?»: yes, from the engine (§3.4).
4. «Срываю с него кепку»: no. Taking a worn piece in a fight is not in this design.
5. «Обыскиваю того, в толстовке»: only if question 1 below is a yes.

Three of five. Vera: she would get through this alone; in her read of a marked sample (2026-12-04) she said the marks «не мешают, а помогают».

## 7. How it lands

| PR | What | Lowest layer that tests it (decision 0080) |
|---|---|---|
| 1 | The kit line in a fight's wakes; no contract change | a test with no model |
| 2 | `dress`, `dressed`: contract, fixture, server, the DM's tool, the seat's name | a test with no model (fixture replay) |
| 3 | The yard's line in `prose/s3_mill_yard.md` (Zoya's read, Vera's read), the `# fights` paragraph | a live run smaller than an exit run: the yard on seeds 101 and 202, the place counted; then Vera |

AGT-166 closes when PR 3's live fight shows no place used as a name and Vera's read is quoted.

## 8. Questions for Stas

1. May a worn piece be taken from a fallen foe with `loot`? Recommended: yes. It costs nothing and makes the piece real; a player may end up owning a goblin's hoodie.
2. Is the yard's line in §3.1 the wording you want?

Answered (2026-12-04): with no line in the scene's text, the Narrator dresses a foe in whatever makes sense for the scene.
