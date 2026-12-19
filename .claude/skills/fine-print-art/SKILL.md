---
name: fine-print-art
description: "Use when generating or fixing any Fine Print picture (person and creature portraits, scene and place plates, map doodles): models, prompt rules, text-first checks, Stas's review flow and the repo hand-off."
---

# Fine Print art

Content paths here (`worlds/`, `scenarios/`, `characters/`, `portraits/`, `bible/`) are in nat20-studio: `studio/` in a nat20-table checkout (`cargo run -p xtask -- studio`), the root in nat20-studio.

Rules for making pictures, collected from the generation threads of 2026-11-24 to 12-05. Each rule is something Stas rejected or confirmed, and Zoya read the whole page. The references are:
- `references/style.md`: the scene style;
- `references/models.md`: models and prices, dated;
- `references/<world>.md`: per world, the heights, the band, the skies and known traps;
- `scripts/gamut.py`: the colour check.

Working files live in `/mnt/project-files/assets/generations/`, one folder per set. A cloud session may not have it, so this skill names no file there that it depends on.

Names in this skill and its references (German, Disco, Zheleznova) are our shorthand. A prompt uses the descriptive words from `references/style.md`, never a name. Never feed the moodboard to a model (Rule 7).

**Mood** (Stas, 2026-12-10, mood only): a woodcut band of flowers with a small skull in the middle bloom, under the line "From my rotting body flowers shall grow", attributed to Edvard Munch. Things grow out of what fell, and the flower does not hide the skull. Draw toward that feeling and copy nothing: the band is someone else's work under an unknown licence, so it never goes to a model or into the app, and the line never goes on screen.

## 1. Text first
1. A picture never goes ahead of the world's text. There is no portrait without a `look` in `worlds/<world>/npcs.json`, and no plate without the place's record.
2. When the picture and the text disagree, the text wins. If the picture is better, the text change is a content PR for Stas with a Vera read, never a quiet edit.
3. Everything painted is a detail a player can ask about. If the place's text, a card or a person's `look` does not hold it, cut it. That covers a stray mill wheel, a chimney and an extra person.
4. A plate shows what the party would see, never what the scene hides. A clue appears only as strongly as the text plants it.
5. Never paint a side: no villain's under-light on a hostile person, no halo on a friendly one. The face holds both.
6. A plate is seen through the party's eyes, so the figure who stares, stares at the party. No party member stands in a plate unless Stas asks.
7. A hurt child may be shown, gated on its deed. Torture is never shown.
8. No plate shows the cause of the world's change or explains an anachronism: no pile of modern things, and no item as the subject. It shows the place's one problem at the door.

## 2. Money
- Show one sample, or the model pick, before any batch. Say the cost of each round.
- Never regenerate a good picture just to switch models. An edit that clearly improves a picture is fine.
- When Stas says «стоп», halt at once: no calls and no files.
- On a fal 403 "Exhausted balance", ask Stas once to top up and do not retry in a loop. fal is slow to see a top-up.

## 3. Edit or new draw
- An edit keeps the face, the identity and the brush. Use it for props, clothes and fixes, written as "Keep this exact painting... Change only this: ...", or "change nothing else" on a picked plate.
- Text-to-image loses likeness, so start a known person from their portrait.
- An edit cannot change a plate's brush. A new brush needs a new draw.
- References are our own pictures only. A person's portrait used as a reference pulls a scene toward realism. Pass the style reference named in `references/style.md` as the last image. For a band of monsters in a scene, the style plate is a better reference than their portrait.

## 4. Portraits (the drawn face, Stas 11-28)
- **Frame.** Head and shoulders, the face about half the frame, looking straight at the viewer. It must read as a small circle on a phone.
- **Face and clothes.** The face is pencil-drawn with academic precision under thin oil glazes, and only the eyes are fully sharp. Clothes are loose transparent washes.
- **Background.** No setting, only an abstract field of sky-like strokes, darker than the face, so the face separates by value.
- **Skin.** Write "warm living skin, ruddy, never grey, never ashen", and never pink: Seedream's washes drift pink and lighten clothes.
- **Dark garments.** A garment the text makes dark is "glazed dark", never bare paper.
- **Accent and anachronism.** The accent is the one saturated colour on a figure, taken from the `look`. The anachronism (§5) is muted and noticed on the second look. When both are one object, it stays faded and is never the loudest colour in the set.
- **Check the items.** Check each item against `look`, not against old prompts. Example: a jacket the text calls grey corduroy came out tan; the text wins.
- **Women.** A woman reads as a woman at first glance: longer neck, higher cheekbones, lighter jaw. Words like "heavy face", "deep nose-mouth lines" or "mid-forties" override that, so leave them out.
- **Kin.** Kin the text names share eyes, nose and hair, and any shared item the text gives them (example: two brothers' knits from one yarn).
- **Children.** Children get warm skin. A slate shows tally marks, never digits.
- **Party portraits.** They keep a steady, neutral face, never an emotion that decides what the character feels.
- **Persons and beasts.** A goblin or a bandit is a person and follows these rules: a face you could talk to. Beasts and monsters (a wolf, a rat) get a ragged brush, a flat dark ground, a grotesque form and no scene. Text-to-image gives "glossy nature magazine", so make them by edit from a style reference.
- **Same person everywhere.** A person looks the same in their portrait and in every plate they stand in: same item, same colour, same count. Check them side by side. A whole mitten is not a fingerless glove, and no item may read as another person's.

## 5. Anachronisms
- Every person carries the one everyday anachronism their `look` names. The picture draws that item as the `look` describes it, worn or new, and never another item.
- If a `look` has none, the picture waits:
  1. Zoya proposes an item;
  2. Stas picks;
  3. the item goes into `look`/`look_ru` in a content PR with a Vera read, before any portrait.
- The bible (World 6) sets the line: cheap, late twentieth century (1970s to 90s), worn or new, plain or stylish, no brand, no lettering, no technology, muted, noticed on the second look. Stas rejected the loud ones.
- **A band.** A band shares one look-family. Each member wears one item from the band's pool, and no two members in one picture wear the same item. Named members keep their own item. The pool is in `references/<world>.md`.

## 6. Scenes and places
Start from `references/style.md`. On top of it:
1. **Less is more.** Main characters only, one message and one feeling. First decide what the plate tells the player and what it should make them feel, then use the smallest cast.
2. **«Грязь» means squalor, not soil.** The ground is wet, trodden and worn but kept, never filth and never a swamp. Mud and water appear only where the place's text or a card puts them. A named person wears exactly what their `look` says, torn or barefoot included, with no extra wear. The rest of the poverty belongs to the place.
3. **Heights.** Give each figure's height in cm and build from the world's heights table, plus one scale check against another figure or an object. Put the figure close and at full height. Adult humans are about 7.5 heads tall with long legs, never squat or dwarfish: FLUX shrinks adults. Halflings, goblins and children keep their own proportions, and small never means squashed.
4. **Counts.** Write "exactly one crutch" and "one boy, the only child", because FLUX duplicates. Only one figure looks at the viewer, so check that the others don't.
5. **Foreground** (Stas 12-05). Calm and readable, in medium strokes. Big loose strokes belong to the sky and the middle distance.
6. **Colour.** Time of day sets the light, and the place sets its hue (`references/<world>.md`). Add one bright but natural accent from the place's own things. The accent is never an animal's coat or fleece: Stas rejected painted sheep. Run `scripts/gamut.py` on the new set next to the accepted picks. If the set is clearly colder or greyer, it will melt into the brown-green mix Stas rejected.
7. **Night.** "Deep night, dark blue-black sky, no glow on the horizon". The only light is the place's one fire, lantern or open door.
8. **Empty version.** "NO people anywhere". At most one animal or bird stares.
9. **Fix by edit.** Check every plate for each of these and fix it by edit:
   - an object the text does not hold;
   - a famous real monument where the text has a plain one;
   - a chimney on thatch ("remove every chimney... smoke seeps through the thatch");
   - a second crutch or person;
   - boots on bare feet;
   - anything modern;
   - smoke or flame where the text has none (a ring the text calls fire-blackened is painted blackened and cold).
10. **A friendly animal near its threat.** A dog where wolves run must carry a mark that tells them apart, or stay out of night plates.

## 7. Map doodles (the surveyor's working copy)
- Geography is drawn by code (nat20-studio's `tools/mapgen/`), with plain surveyor signs. The model draws only the margin doodles of the surveyor whose copy it is, by FLUX edit.
- No glow or halo under the pencil, even if the map reads worse.
- Each drawing takes one of a place's three entries. Gags are welcome, and they mock the institution harder than the person.
- A doodle is at least funny (Stas, 2026-12-19: «дудл как минимум должен быть забавным»), on the map and beside a made hero alike. One that only shows its subject is drawn again. The joke sits in the figure, which is serious about itself: an everyday thing worn in earnest, gear of the wrong size.
- A road never crosses text. A label sits by what it labels. Every note needs an in-world source: who wrote it and how they knew.
- Ink notes in the party's hand record only deeds the party did, as plain records, never an opinion or a feeling.

## 8. Review flow
1. **Inventory first.** Make a table of the slots: what exists and what is missing.
2. **Variants.** Draw 2 or 3 per slot. Make one numbered contact sheet with the old pick next to the new one, plus crops of faces where they matter.
3. **Zoya reads** three things:
   - the prompts, before a batch;
   - the finished set, against `npcs.json` and the place text;
   - the `shows` lines.
   In a cloud thread, use the `zoya` agent or a general-purpose agent given the body of `.claude/agents/zoya.md`, and say which one gave the verdict.
4. **`shows` / `shows_ru` are player-facing.**
   - They say what is visible, in the place's own words.
   - They carry no hint, no count the text does not count, no hidden value, and never what the viewer feels.
   - They describe a person and never name them, unless the picture's `when` guarantees that the party knows the person.
   - Both lines go to Vera.
5. **Stas picks.** Write every open question itself in a numbered list, and recommend one option. Unpicked pictures go to `rejected/`, and picks are never overwritten.
6. **Log.** Record each round in the set's `README.md`: the prompts as `<id>-<ver>-prompt.txt`, the script, the cost and what Stas said.

## 9. Into the repo (nat20-table)
- **Place pictures.** Files go in `worlds/<world>/places/pictures/<file>.jpg`, 1200x1600, at most 450 KB. Each gets an entry in `places/<id>.json` `pictures[]` with `file`, `time` (day|night|any), `when?`, `people[]`, `shows`, `shows_ru` and `focus{x,y}`. The pick is first-fit, so the version with people goes first. A new place needs its record before its picture.
- **`when` reads a deed.** Only some outcomes may write that deed, and the row goes on Zoya's board. A person's picture must not appear after a deed that removes them; check the pick order against such deeds.
- **Portraits.** Files go in `worlds/<world>/portraits/`, served first by `/art/portraits`. Page faces are 128px in `portraits/`, found by handle or by kind. If a kind gets a face, keep one foe kind with no face, so the app's initial for a faceless foe stays tested.
- **The PR.**
  - Branch `table/<...>`, title `table: ...`, Before/After/How.
  - A credit line in the folder's README.
  - The pick tests in `crates/nat20-table/src/pack/pick.rs` updated, and `cargo test --locked -p nat20-table` green.
  - A 🟢/🟠 Claude review comment. Stas merges.
