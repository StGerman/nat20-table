# Kit, a trickster paladin for The Silent Mill

Status: Accepted (Stas, 2026-12-23, `/lgtm` on table #885). Drafted 2026-12-22 on Stas's ask («Может ли быть паладин трикстер? Для The Mill. Готовый персонаж + правило для мастера»), on main bad4052; rewritten 2026-12-23 for the Kit Stas accepted. Decision [0151](../decisions/0151-a-paladins-oath-is-held-to-its-words.md) (Accepted).

## 1. The answer

Yes. Kit is a vain young paladin who wants the capital named after him while he is alive. He gets there by giving people what they want in a way that also gets him what he wants, and he signs everything he does.

Three things hold him together, and each was tested against a Kit that failed (§8):

- **A trickster is not a liar.** The victim of a good trick says, "The rat. And yet, formally, he's right." Kit offers exactly what he says and lets the other side's greed or pride do the rest.
- **The motive is vanity.** It is never a wound, a rescue or a revenge.
- **The oath is the engine of his trouble.** "I'll put my name to everything I do. And I'll answer for everything I put my name to." The first half is his ambition, and the second is the bill.

He is played at the Mill at level 2, like the rest of the party. The own hero's scope has the Mill's end bring level 3, and that is where his oath gets its power (§3).

## 2. The pregen

**The card** (`characters/kit/character.md` in nat20-studio), its header:

```yaml
name: "Kit"
name_ru: "Кит"
names: ["Kit", "Кит", "Кита", "Киту", "Китом", "Ките"]
pronouns: he/him
oath: "I'll put my name to everything I do. And I'll answer for everything I put my name to."
oath_ru: "Подпишу всё, что сделаю. И отвечу за всё, на чём стоит моё имя."
look: "A slim young man in polished chain mail, dark hair combed back, with a big white lace collar and ink on his fingers."
look_ru: "Стройный молодой человек в начищенной кольчуге; тёмные волосы зачёсаны назад, пышный белый кружевной воротник, пальцы в чернилах."
```

Its body in short; the full text is written and goes into the studio PR:

- **Before.** A novice at a temple in Saltmouth, and a sincere believer. Sent to collect money for a courtyard, he put up a board of donors with the largest gift first, and brought in more than all the other novices together. A rich merchant paid for the gate and had his name carved over it. When trouble came and people ran for the temple, the merchant wanted the gate shut. "Your name's on the outside, sir," said Kit. "And if the others follow them in? Who answers for that?" "I will." He picked up the shield a guard had put down and went out.
- **Goal.** The capital is to be called Kitsgate (Китоград) in his lifetime. One day a stranger will ask, "Kit? As in Kitsgate?", and he will answer, "Other way round."
- **The door his oath has nailed shut.** He may leave a thing unsaid, choose his words, and let a man go on thinking what he already thought. He never denies a thing he did, never lets another be blamed for it, and never passes his own work off as a god's.
- **Quirk.** He loves healing people, because they usually ask him his name.
- **With the party.** Bren has ideas, and Kit asks how big they could get. Ilsa is his future biographer. Torva is his best accomplice, and the one who says no. He stakes his own pay, supper and name; before a scheme touches anyone else's, he tells them what it may cost and asks. Bren's answer belongs to whoever plays Bren.

**The build** (`characters/kit/build.json`), all SRD 5.2.1:

| | Pick |
| --- | --- |
| Species, background | Human, Acolyte (+2 Charisma, +1 Wisdom) |
| Abilities (standard array) | Str 14, Dex 8, Con 13, Int 10, Wis 13, Cha 17 |
| Skills | Insight, Religion (Acolyte); Persuasion, Intimidation (Paladin); Performance (the Human's *Skillful*), in place of the Deception first listed: a speech on the green, a toast, his own biography aloud. The SRD's Deception is "Tell a convincing lie", the one thing he does not do |
| Magic Initiate (Cleric), from Acolyte | Thaumaturgy, Guidance; Healing Word |
| Magic Initiate (Wizard), from the Human's *Versatile* | Prestidigitation, Minor Illusion; Unseen Servant |
| Fighting Style | Defense |
| Equipment | Chain Mail, Shield, Longsword, 6 Javelins, Holy Symbol, Priest's Pack, Calligrapher's Supplies, one Potion of Healing as every pregen |

| | Level 2, at the Mill | Level 3, after it |
| --- | --- | --- |
| HP, AC | 18, 19 | 25, 19 |
| Lay On Hands | 10 | 15 |
| Level 1 slots | 2 | 3 |
| Prepared | Bless, Command, Cure Wounds | Bless, Command, Cure Wounds, Purify Food and Drink |
| Always prepared | Divine Smite | Divine Smite, Protection from Evil and Good, Shield of Faith |
| Channel Divinity | none | 2 uses |

Strength 16 with Charisma 16 is not worth chasing: Charisma 16 and 17 both give +3, and Strength 16 adds about one point of damage a round.

## 3. The oath: Devotion, to his own name

Stas's idea (2026-12-23): «у нас есть клятва "Преданность", и пусть преданность собственному имени». Kit swears the SRD's Oath of Devotion exactly as written. The joke is only in what he is devoted to. His two sentences on the card are his own words for it, and the SRD's tenets read as if they were written about him:

| SRD 5.2.1 | On Kit |
| --- | --- |
| "Let your word be your promise." | Naturally: his name is under it. |
| "Protect the weak and never fear to act." | The temple gate. |
| "Let your honorable deeds be an example." | He means to have them written down. |
| **Sacred Weapon.** Channel Divinity, as part of the Attack action: for 10 minutes he adds Charisma to attack rolls with the longsword (+4 becomes +7), and it shines. | The light comes from his name, burning on the blade. Even at night everyone sees who has arrived. |
| **Oath spells.** Level 3: Protection from Evil and Good, Shield of Faith. Level 5: Aid, Zone of Truth. | He is glad to be asked under a Zone of Truth whether it was him. |
| **Aura of Devotion**, level 7: he and the allies near him can't be Charmed. | He is already in love. |

The name on the blade is how the Narrator tells it, and it has no rule effect. He prepares Command as an ordinary Paladin spell.

**What it replaces.** Lev had designed a power of our own, In My Name: Command without a slot on one creature, or Advantage on one Persuasion or Intimidation check. Without it, Kit's tricks run on his +5 Persuasion, Command and his cantrips, with no extra pull in a talk. In return there is no homebrew to build, balance or explain, and New trades needs Devotion for the clerk's paladins anyway.

**Licence.** All of it is SRD 5.2.1 (CC-BY-4.0, already attributed). It goes into core's own registry tree (Rule 6). The Narrator is given Kit's words and no subclass name, so it never holds him to what "devotion" is supposed to mean.

## 4. The rule for the Narrator, in two parts

**Part A, the trick** (prompt only, can land now). One sentence after the paragraph on checks:

> When a trick works, it pays what you said before the roll, in full, within what the scene allows.

"Within what the scene allows" keeps the pack's limits: Gritch's "a title alone buys nothing" still holds, and so does "Nothing here surrenders or flees" in the cellar.

**Part B, the oath** (lands with Kit). After it:

> Hold a character to the words the party line says they swore, never to what their calling is supposed to be. A character has put their name only to what they themselves did or promised. When one of those goes wrong, someone it cost, who knows their name, brings it to them. Never put a character's name to a thing for them, and never rule that the oath is broken.

The card's `oath` and `oath_ru` lines go into the Narrator's party line ("Kit has sworn: I'll put my name to everything I do…"). The prompt already says never to act, speak or feel for a player's character, so Part B doesn't repeat it. Without the oath lines the model is asked for words it was never given, and it invents (Lev). Only Kit has one for now. The player sees it on the card, so it is no hidden data (Rule 3), and the engine wire is untouched (Rule 1).

The bible comes first. Zoya asks for Story-space 22, "A character is held to the words they swore, never to what their calling is supposed to be", in a studio PR that merges on her read (decision 0127).

## 5. Where he sits, and where the Mill answers him

**The seat.** Kit takes Maren's place in the party (Stas, 2026-12-23): Bren, Torva, Ilsa, Kit. He is playable by the human and by an AI, like Bren. Bren stays the human's seat by default, and a table can name Kit instead. Maren stays in the studio, whole and in reserve. The change is more than the party list: the table seats only characters the adventure's first scene stands, so the Mill's scenes name Kit where they name her (below).

**The company's voice.** Stas wants Kit to take the talking. Plain SRD rules are enough for it. Against the storeroom's DC 13:

| Who persuades Snitt | Chance |
| --- | --- |
| Bren alone (+3) | 55% |
| Kit alone (+5) | 65% |
| Kit, with his own Guidance first | 78% |
| Kit, with Bren's Help | 88% |
| Kit, with both | 95% |

- *A human plays Kit:* the talks are theirs, and so is the haggle over pay.
- *An AI plays Kit:* he speaks first when nobody has, and the human could end up watching (decision 0144 forbids that). So his card has one line for the AI: when a companion has begun an answer, he lets them finish it, because a good line needs a witness. The haggle stays the human's by the scene's own rule.

| Most healing in a day | Kit | Maren |
| --- | --- | --- |
| Level 2 | 42 | 46 |
| Level 3 | 59 | 134 |

At the Mill he keeps up. From level 3 her Life Domain leaves him far behind, so a road built for her healing needs another look before he travels it. What the company loses is a person: the one who argues for a prisoner's life. Kit wants prisoners alive too, for his own reason: a dead goblin tells nobody who beat him.

**The bill already exists.** A scene check's deed records who rolled it. On the road, Wendford's card `mill_goblin_taken_alive` has the reeve ask for one name to put the goblin against, and its choice `own_name` writes `named_self_for_the_goblin`, which Osric remembers. That is Kit's oath, asked by the world before Kit existed. The card is the company's vote, so if Kit is outvoted the notch isn't his.

- **Scene 1, the green.** He can win the reeve over (`reeve_persuasion`). The haggle over pay is his only when a human plays him: an AI player who asks for more gets no roll.
- **Scene 3, the yard.** The last goblin can beg, and the party decides. Kit wants him alive, and Osric's card needs him alive.
- **Scene 4, the storeroom: his real test.** "I'll let you go" rolls `interrogate_release` and writes `promised_snitt_his_freedom` on either result. Now his name is on it.
- **Scene 5, the cellar.** Gritch sells Wenna for a thrown purse and does not count it. If Kit buys her, she tells the whole green in Scene 6: "They bought me. Gritch took the grain." The trick works, and the bill is read out in public.
- **Flat:** the cellar fight ("Nothing here surrenders or flees").

**What the content owes before he is played at the Mill:**

1. Scene 6's question about the goblin goes first to whoever promised, "because you gave him your word". Today it goes to whoever holds the rope or the blade, and only the closing line reads `promised_snitt_his_freedom`. A "freed" deed stands beside the promise.
2. Kit stands where `maren` does: Scenes 1, 3 and 5, `adventure.json` and Wend's default table. The cards of Bren, Ilsa and Torva name her too.
3. One sentence on Kit's card says how a temple boy came to be one of the seven who signed (§9, question 3). The lore's page on the seven follows, and so do his cell on the bible's compass and his column in its company table.
4. The missing boy in the Godmother prototype is also called Kit, and he gets a new name.

**What can wait for the road:** 14 notes in the road's decks name Maren. The worst is Bel at the gate in `wendmouth.json`, where Maren speaks first over a death.

## 6. What it costs, and the exit rows

**Core has no Paladin.** It is one of the eight classes of the open milestone New trades (`tasks/new-trades/milestone.md`). Kit needs its first slice ahead of the rest. There is no shortcut: a card played as narration breaks Rule 4 in a fight.

| Repo | PRs | What |
| --- | --- | --- |
| nat20-table | 1 | Part A of the rule, now |
| nat20 (core) | 1 | For the Mill: Paladin levels 1 and 2 with Lay On Hands and Divine Smite; Magic Initiate's level 1 spell cast with a slot (today only its one free cast works, and Kit's Healing Word needs slots); Unseen Servant, on the Wizard feat's list with Minor Illusion; that feat among the Human's *Versatile* picks (today only Savage Attacker and Skilled) |
| nat20 (core) | 1 | For level 3: Channel Divinity on a Paladin, the Oath of Devotion with Sacred Weapon, Protection from Evil and Good, Purify Food and Drink, Command's Drop and Halt enforced (today they are only told) |
| nat20-studio | 2 | Story-space 22; `characters/kit/`, his face, and §5's owed lines |
| nat20-table | 1 | The `oath` header into the party line, Part B, a seat for Kit, the `content.lock` move |
| nat20-table | 1 | The core pin and Kit's level 3 build |

Core already has Command, Thaumaturgy, Guidance, Bless, Cure Wounds, Healing Word, Shield of Faith, Prestidigitation, Minor Illusion, Aid, both Magic Initiate feats and Acolyte. Weapon Mastery stays out, as for the Fighter. Zone of Truth waits for level 5.

Exit rows, each with its lowest layer (decision 0080):

| # | Row | Lowest layer |
| --- | --- | --- |
| 1 | Kit's build stands at level 2: Lay On Hands, Divine Smite, Healing Word once free and again with a slot | no model (core test) |
| 2 | `interrogate_release` writes the deed and names who rolled | no model (pack test) |
| 3 | The party line carries Kit's oath in both languages | no model (table test) |
| 4 | A table seats the Mill's party with Kit as the human's character, and with Bren as the human's and Kit as an AI | no model (table test) |
| 5 | At level 3, Sacred Weapon spends one Channel Divinity and adds Charisma to the longsword's attack rolls for 10 minutes | no model (core test) |
| 6 | Scenes 3 to 5 with an AI Kit and a human Bren: the human still has the say in the talks, a trick that works pays in full, and the Narrator signs nothing for him | live run, smaller (`play:scene`) |
| 7 | The Mill to its end without Maren: nobody dies for want of her healing, and nobody speaks as if she were there | a full run |
| 8 | A person plays beside Kit and tells the story afterwards; Kit's name is in it, and so is theirs | a person |

## 7. The reads

All three read this Kit; Zoya's and Vera's full answers are in the PR.

- **Zoya** (this document): "Kit belongs at the Mill, and its best bill for him is the promise to Snitt." She found four wrong facts in §5 and two sentences to repair in Part B. All are folded in.
- **Lev** designed the power this version replaces, and turned down the Surety (§8). His reading still holds: "the world already asks, on Osric's tally stick, whose name goes on the bill."
- **Vera** (the card, and the power this version replaces): she would have him as her healer, because "He heals first and fishes for his name afterwards." She smiled at "Other way round." and at the night tied to a tree. That power lost her: at it "he turned from a person into a manual". That is one more reason to drop it. She doubts the lace collar over chain mail: "A portrait, not a man on the road."

## 8. Rejected on the way

Kept short, so nobody proposes them twice. All of them were Stas's calls, except the Surety, which was Lev's.

| Rejected | Why |
| --- | --- |
| Kit who never says "I promise" | A man who dodges one word; Stas took the vain Kit instead |
| The Inquisitor (A5E), who plays to win | A liar, not a trickster |
| The Green Knight's exchange of blows (A5E) | Too complicated |
| A captain's broken oath, and any revenge | Not his motive |
| A sign painter, and other funny trades | Invented to fit one detail; back to the Acolyte |
| "Where my name stands, so will I" | He did not like it; the older words stay |
| An oath where Kit takes the blow or the blame for another | It takes the consequence off the human and charges it to the only healer |
| In My Name, a power of our own (Lev) | Devotion as written, sworn to his own name, needs no homebrew |

## 9. Questions for Stas

Accepted with the design, each as recommended: Defense; Embra; before Ulf read it aloud; Part A now; the Paladin's first two levels now and level 3 after the Mill is played with him; the Russian words as written.

1. **Defense or Blessed Warrior?** Your own table had Blessed Warrior, with Thaumaturgy and Light. The sheet has Defense, because Kit already has four cantrips and the healer should be hard to hit.
2. **His god: nameless, or Embra?** Zoya recommends Embra, whose shrines already stand on the roads.
3. **When did he sign the lord's sheet: before Ulf read it aloud, or after?** The sheet also signed away the claims of those who hadn't signed. Zoya recommends before: his name already stands under something he must answer for.
4. **Part A of the rule now?** Recommended: it needs no Kit.
5. **The Paladin's first two levels now, or with New trades?** Recommended: now, and level 3 after the Mill is played with him.
6. **The Russian words:** «Подпишу всё, что сделаю. И отвечу за всё, на чём стоит моё имя» and «Китоград». Both are the thread's.
