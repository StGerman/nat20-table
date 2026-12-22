# A trickster paladin for The Silent Mill

Status: Proposed. Drafted 2026-12-22 on Stas's ask («Может ли быть паладин трикстер? Для The Mill. Готовый персонаж + правило для мастера»), on main bad4052, then revised on Zoya's and Lev's reads and Vera's read of the card lines (§6). Decision [0151](../decisions/0151-a-paladins-oath-is-held-to-its-words.md) (Proposed). No rows and no code until Stas reads it.

## 1. The answer

Yes, inside SRD 5.2.1. Two facts make it work without inventing an oath:

- **At level 2 a Paladin has sworn no named oath yet.** The subclass comes at level 3 ("Paladin Subclass"), and subclasses are out of the Demo Run's scope. A level 2 pregen's oath is the character's own words, which are ours to write.
- **The one SRD oath, Devotion, binds the word given, not every word said.** Its first tenet: "Let your word be your promise." A lie is not a promise. A paladin who lies freely and never breaks a promise keeps the letter of it, and a game called Fine Print can hardly ask for a better knight.

Oath of the Ancients, which the ideas chat proposed, is not in SRD 5.2.1 (Rule 7), so it is out. The SRD's sidebar "Breaking Your Oath" sets the tone for the Narrator: a paladin who transgresses seeks absolution and starts fresh; one who keeps violating the oath is a question for the player, not for the dice.

## 2. The pregen: Kit

**Card header (`characters/kit/character.md` in nat20-studio):**

```yaml
name: "Kit"
name_ru: "Кит"
names: ["Kit", "Кит", "Кита", "Киту", "Китом", "Ките"]
pronouns: he/him
oath: "I keep every word I give."
oath_ru: "Данное слово держу"
look: "A paladin in chain mail with a longsword and a shield, who never says \"I promise\"."
look_ru: "Паладин в кольчуге, с длинным мечом и щитом; никогда не говорит «обещаю»."
```

**Card body, in short** (written in full with Zoya, in the format of `maren`'s):

- *Who:* a Human Paladin, the company's standard-bearer in the war. He swore his oath at nineteen over a dead captain who had broken his.
- *Goal:* to see the people who trusted the company get what they were promised, by the shortest road, true or not.
- *Temperament:* quick, warm and shameless. He tells a guard whatever opens the gate and a child whatever stops the crying. He never says "I promise" unless he will die keeping it; asked for one, he says "I'll see".
- *With the party:* Maren's quarrel is his Thaumaturgy: she watches the speaker, not the page, and catches him faking her trade. Torva plays for "You wouldn't", so she is the one who dares him to swear. Ilsa counts his promises in the notebook. No line for Bren, who is the human's.
- *A human in his seat* plays Kit their own way, as Bren's card says.
- *What I play for:* the moment the trick lands, and the moment someone asks him to swear.

**Build (`characters/kit/build.json`), all SRD 5.2.1:**

| | Pick | Why |
| --- | --- | --- |
| Species | Human | *Skillful* gives Deception, which the Paladin's own list lacks |
| Background | Acolyte (+2 Charisma, +1 Wisdom) | Insight and Religion; *Magic Initiate (Cleric)*: Thaumaturgy and Guidance, one level 1 spell (Bless) |
| Versatile | Skilled: Performance, Sleight of Hand, Perception | the patter, the coin trick, the eye for a mark |
| Paladin skills | Persuasion, Athletics | |
| Abilities (standard array) | Str 14, Dex 10, Con 13, Int 8, Wis 12+1, Cha 15+2 | Charisma 17 drives Deception, spells and Lay on Hands; Strength 14 wears chain mail |
| Fighting Style (level 2) | Defense | as the Fighter's template |
| Prepared spells (3) | Command, Cure Wounds, Heroism; Divine Smite always prepared (Paladin's Smite) | Command is a trickster's spell: one word, "Drop!", "Kneel!" |
| Equipment | Paladin option A: Chain Mail, Shield, Longsword, 6 Javelins, Holy Symbol, Priest's Pack; one Potion of Healing as every pregen | |

Thaumaturgy is the trick he is proudest of: a booming voice, a shudder in the ground, a door flung open, any of which can sell a sign from the gods that no god sent. Level 3 and the Oath of Devotion stay out: the Mill has no level-up and no scene to swear in. His swearing is owed to a later quest, as a deed.

Kit is a fifth pregen beside Bren, Maren, Ilsa and Torva, not a change to Wend's default party. A table seats him in Torva's chair (the barbarian is the optional AI in scope §2), or the human picks him instead of Bren. In Torva's chair, Bren's card ("Trusts Torva") and the bible's untie-Snitt beat in `players.md` point at an empty seat; the card work fixes those lines.

## 3. The rule for the Narrator, in two parts

Zoya and Lev both found that half the first draft repeated `# social-scenes` and Rule 4, and that its cost of a broken oath (a companion's look, the character's unease) belonged to the players, not the Narrator ("Never act, speak or feel for a player's character", decision 0144). What is left is two parts that land at different times.

**Part A, the trick (prompt only, can land now).** One sentence after the paragraph on checks:

> When a trick works, it pays what you said before the roll, in full, within what the scene allows.

"Within what the scene allows" keeps the pack's limits: Gritch's "a title alone buys nothing" still holds, and so does "Nobody runs" in a fight.

**Part B, the oath (lands with Kit).** After it:

> An oath binds what its words say. Hold a character to the words the party line says they swore, never to what their calling is supposed to be: a lie breaks an oath only if the oath forbids lying. When a character breaks a word they gave, those it was given to and those who heard it answer it, in what they do and say next. Never answer it for a companion, never tell a character's feelings, and never rule that the oath is broken.

**How the Narrator knows the oath.** The card's new `oath` and `oath_ru` header lines go into the Narrator's party line ("Kit has sworn: I keep every word I give."). Without them, "the words they swore" asks the model for what it was never given, and it invents (Lev). Kit only for now: no oath lines for the other four, which would be new story. It is no hidden data: the player sees it on the card (Rule 3 unchanged); the engine wire is untouched (Rule 1).

**The bible first.** Zoya asks for a line in her bible before the prompt rule, so it does not grow from habit: Story-space 22, "A character is held to the words they swore, never to what their calling is supposed to be." It is a studio PR, merged on her read (decision 0127).

## 4. Where the Mill answers him, and what it owes

Zoya's board and Lev's count of the Mill's twelve scene checks (Persuasion 7, Intimidation 2, Insight, Perception and Survival 1 each; Deception 0) agree on where Kit plays:

- **Scene 1, the green.** A false claim gets a check, and Bertil asks the claimer straight about Wenna: the moment someone asks him to swear. A god's sign faked with Thaumaturgy costs Osric the village's calm.
- **Scene 4, the storeroom: his real test.** "I'll let you go" rolls `interrogate_release` and writes `promised_snitt_his_freedom` on either result; "I'll see" rolls the Persuasion check and writes nothing. Snitt bargains for everything, so he will ask Kit to swear.
- **Scene 5, the cellar.** Gritch "does not count" the purse.
- **Flat:** both fights ("Nobody runs", "Nothing here surrenders or flees"), and the haggle, where a lie for more pay rolls the same check as an honest ask.

What the Mill owes before Kit's tricks carry anything (each a studio change, Zoya's lines):

1. **Scene 4 has no Deception check.** A lie to Snitt writes neither `knows_cellar_layout` nor `boss_warned`, so the trickster's own move carries nothing into Scene 5.
2. **`promised_snitt_his_freedom` has no reader** (`worlds/wend/deeds.md`), and nothing records whether it was kept. Lev proposes a "freed" deed beside it and a reader at Scene 6, where a villager asks what is to be done with the goblin.
3. **Scene 5's purse of stones.** The scene begs for one and the ledger moves only coin. Zoya recommends a branch for it (3A), or striking it (3B).

## 5. What it costs, and the exit rows

**Core has no Paladin.** The fork's registries hold Barbarian, Cleric, Fighter, Warlock and Wizard; `docs/PROGRESS.md` has an empty Paladin section. Paladin is one of the eight classes of the open milestone New trades (`tasks/new-trades/milestone.md`). Kit at level 2 needs its first slice, ahead of the rest:

| Core work (fork) | What |
| --- | --- |
| Paladin class | d10, Wisdom and Charisma saves, armour and weapons, half-caster slots on Charisma, prepared spells |
| Lay on Hands | a pool of 5 × level, a Bonus Action touch, 5 points to end Poisoned |
| Fighting Style at 2 | the existing feats |
| Paladin's Smite, Divine Smite | the spell after a hit, one free cast a Long Rest |
| Heroism | one spell |

The fork already has Command, Thaumaturgy, Guidance, Bless, Cure Wounds, Magic Initiate (Cleric), Skilled and Acolyte. Weapon Mastery stays out, as for the Fighter. There is no shortcut: a level 2 card played as narration breaks Rule 4 in a fight.

| Repo | PRs | What |
| --- | --- | --- |
| nat20-table | 1 | Part A of the rule, now |
| nat20 (core) | 1 | Paladin levels 1 and 2 with Divine Smite, Lay on Hands and Heroism |
| nat20-studio | 2 | Story-space 22 in the bible; `characters/kit/` and the Mill's three owed lines (§4) |
| nat20-table | 1 | the `oath` header into the Narrator's party line, Part B, the `content.lock` bump and a seat for Kit |

Exit rows, each with its lowest layer (decision 0080):

| # | Row | Lowest layer |
| --- | --- | --- |
| 1 | Kit's build stands at level 2: Lay on Hands, Divine Smite, Deception proficient | no model (core test) |
| 2 | `interrogate_release` writes the deed, naming who rolled; "I'll see" writes none | no model (pack test) |
| 3 | The party line carries Kit's oath, in both languages | no model (table test) |
| 4 | Scenes 3 to 4 with Kit in Torva's chair: a lie to Snitt is rolled, a promise is remembered as a promise | live run, smaller (`play:scene`) |
| 5 | Two people play Kit and Bren through the Mill and tell different stories | a person (paired retelling) |

## 6. The reads

Zoya's verdict: "Kit plays, and the storeroom is where his trickery pays off; first fix the look, the thread, and the two missing carriers (S4, S5)." Lev's: "Take Kit; the rule as drafted charges a broken oath to the wrong people and records it nowhere the road can read." Both are folded in above. Vera read three look lines. The first ("only three notches cut in its rim", on the holy symbol) read as broken promises, and a believer cutting a holy object rang false; the second (three notches on the belt) read as three kills, and a grown man with three promises in his life as a stage prop. On the third, the one above, she got the trick on her own: "a man who dodges the word but not the act", and she will believe it "once I see him wriggle around the word in a scene". Her full answers are in the PR.

## 7. Questions for Stas

1. **Kit or another name?** Kit / Кит; in Russian it is also "whale", which Vera smiled at, "maybe not in the way you want".
2. **Where does he sit?** A fifth pregen a table seats in Torva's chair (recommended), or also a trade the clerk offers in the arrivals book (New trades' work).
3. **Part A now?** Land the trick sentence now, before the core work (recommended).
4. **The core slice:** Paladin levels 1 and 2 now, ahead of the rest of New trades, or wait for that milestone.
5. **Command's "Flee!"** can succeed where the pack says no goblin flees. The engine's result stands (Rule 4); who writes the pack's line for it? (Lev)
6. **A word given under a scene check always becomes a deed**, as Snitt's does? One deed and one reading line a check, no new system; it touches decision 0034. (Lev)
7. **Scene 5's purse of stones:** a branch (Zoya's pick) or strike it.
