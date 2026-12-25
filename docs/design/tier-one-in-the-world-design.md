# Tier 1 in the world («Первый ярус в мире»): system design

Status: Accepted, 2026-12-25, Stas's `/lgtm` on table #906. Lev Neiman, 2026-12-24, branch `table/tier-one-in-the-world-scope` (table #906) at 40ca7366; nat20-studio at `content.lock` bd76b5a; contract 1.0.0-dev.90. Scope: `docs/scope/tier-one-in-the-world-scope.md` (same PR); Stas's three rounds of answers there are settled and not reopened here. Vehicle and counting: decision 0155. The compulsion rule: decision 0157. Author's read: this page carries no verdict on itself. Zoya's board check and Vera's read of §10 are not made yet (§17).

## 1. Summary

A player notices that Wend is fuller: a griffon over the high pasture, a devil notary at the caravanserai, fish-folk taking their toll in the Cork. One new thing happens to their own hero: a ghost, a bite or a spoken sentence takes the body, the Narrator plays that body as wildly as it can, and every turn opens with the player's own move, Resist. It never lasts past the fight.

The moment a player would retell: "The hanged man got into me and I went for our cleric with the axe. She hit me herself to give me another try, I threw him out, and there he stood between us." The question put to the party: what will you do to a friend to get them back?

Said early (question 3): Resist as the only button is a roll the player owns, not a choice. The choice with a cost sits with the friends, which is why I ask for the blow that gives one more try.

## 2. Where this page differs from the scope

1. **Compulsion is an engine rule**; the scope's Out says this box has none. It is core, contract and table work (PRs 6 to 8). Which box's rows carry it is Yan's. No piece that compels is placed before PR 8.
2. **A second table row** beside the coverage check, if Stas takes the looser counting: the scene variant block (§4.4).
3. **Wave 0 has two waits the scope does not name.** A drawn zone scene is a text file with a `draw` block (decisions 0109, 0124); that milestone is open and the studio's deck is still JSON. And no person in the world can cast today: a person record has a stat block and no spells, and monster spellcasting is ENG-64 (todo). Until then the 18 in-core spells get a caster only through a companion's or hireling's character build.
4. **A caster is a stat block.** Where a named caster's three spells are on no SRD block, that person needs an overlay block (`content/registries/`, registry JSON, a table PR). About 10 casters; Yan prices them.
5. The hold list opens with two rows, by Stas's word: Merfolk Skirmisher, Merrow.

## 3. Records

| Fact | Who writes | When | Who reads | Where the player sees it |
|---|---|---|---|---|
| The tier 1 list | a thread, from the recount | once; a row changes when its wave lands | the coverage check; Yan's sweep | nowhere: a build record |
| The hold list | Stas, by `/lgtm` | when he holds an entry | the coverage check | the entry is absent from Wend |
| Compelled: target, kind, `by` | the engine | a failed save in a fight | the seat, the Narrator's wake, AI seats, the run report | line 1 (§10), the Resist move |
| Each resist roll (`rN`) | the engine | each compelled turn's start; on damage | the seat; the roll audit | the hero's own roll |
| A driven turn | the engine | a failed resist | the seat; the run report's count per seat | line 4, the Narrator's telling |
| The end and its reason | the engine | resist, 0 HP, fight's end | the seat; a scene header's `on_end` | lines 3 and 5 |

Cut: a record of which variant stood (the engine's log already holds the creatures placed). Not written yet: a deed for "was compelled" (§8).

## 4. The scope's questions, by number

### 4.1 The list, and core's ids

One file in this repo, `crates/nat20-devkit/data/tier-one.csv`, beside the check that reads it: 437 rows (217 monsters, 141 spells, 79 items), five columns, `kind,id,name,needs_caster,waits_on`. The recount's other columns are dropped: nothing reads them. `id` is core's registry id; `waits_on` names the wave that will place the row, or is empty.

`nat20-dev` learns what is registered from one plain function in the server's adapter, beside `loaded_class_count()`: the registered ids of a kind, and a class's spell list, as strings. The devkit already depends on `nat20-api-server`, no core type leaves the adapter (Rule 5), and nothing crosses the wire.

### 4.2 Hold list, wait list, "places"

- **Hold list:** `docs/scope/tier-one-hold-list.csv`, columns `kind,id,name,reason,word`. The `stas-gate` holds that path, so a row exists only by his `/lgtm` (Yan's amendment 2).
- **Wait list:** not a file: the tier-list rows whose `waits_on` is not empty. The lock-bump PR that brings a wave's content clears them.

| Kind | Placed when |
|---|---|
| Monster | a creature entry with that stat block is named by a scene's `here`, `later` or a variant (§4.4); or a world person, hireling or mount record has it as `monster` and has a `place` |
| Magic item | it is in `carries` of such an entry or person, or in a stock or a find. Asked of Things: a stock and a find are data (item ids on a holder), not sentences |
| Spell | it is on the registered list of a class the arrivals book offers; a `needs_caster` row also needs a placed person whose block or build has it |
| Never | `heard`, lore, margin notes, prose, a rumour, an egg |

### 4.3 The beast ship

Wave 0. The hold is the first scene of «Жёлтый флаг», reached from the quay by boat as a scene change, with no Water rule. Its twelve beasts are caged creature entries, two a visit by §4.4. The eggs, the Mouther and the clerk's lenses come with Wings, the long tail and Things.

### 4.4 More kinds on the table than in a visit

A scene header may carry `stands`: up to three variants, each naming at most two creature entries that are not persons, with one "Who is here" block per variant. When the scene loads, the engine's world die picks one, and the table gives the Narrator only that block. The check counts every variant's kinds as placed.

Tried first: one "Who is here" listing all six, the Narrator choosing. Nothing then stops a third kind; a model given six will use six.

### 4.5 New player-facing lines

The check shows a player nothing. Compulsion adds seven seat lines (§10); they go to Vera alone.

## 5. Rules

Each is a test with no model.

**Coverage**

- K1. The check fails on a row with empty `waits_on` that is unregistered, or neither placed nor held.
- K2. It fails on a held row that is placed, and on a waiting row that is placed.
- K3. `nat20-dev coverage --exit` also fails on any waiting row: the v1.0 gate of scope §4.
- V1. No variant names more than two non-person kinds, no scene more than three variants; `pack load` fails otherwise.
- V2. The engine's die picks the variant, never the Narrator.

**Compulsion**

- C1. One effect, Compelled, with a kind (`possession`, `curse`, `word`), who laid it (`by`) and its save. Only a failed save the engine rolled lays it (Rule 4).
- C2. It is laid on a party member only in a fight. Outside one, no action that lays it is offered against the party.
- C3. Every turn of a compelled party member opens with exactly one option, Resist. The human presses it; the table presses it for an AI seat, with no model call. The engine rolls the save as the character's own roll; the DC is never shown (Rule 3).
- C4. Success ends the effect, and the whole turn is theirs.
- C5. Failure makes the turn driven: the owner has no options; the Narrator is woken with the body's options and picks among them until the turn ends. The engine resolves every attack, save and damage.
- C6. A driven body acts on its own sheet: movement, weapon and unarmed attacks, at-will actions. It spends no spell slot, limited-use feature or consumable, and drops or hands over nothing. Resources and inventory are the same after a driven turn as before.
- C7. A compelled creature that takes damage makes the resist save at once (question 3).
- C8. The effect ends on a successful resist, at 0 HP, by its own SRD ending, and when the fight ends (before `combat_over`). While a party member is compelled, the fight is not over for want of other foes.
- C9. A driven turn writes no deed in the character's name, makes no promise, pays nothing and settles no scene decision. What the body did is recorded with `by` (Story-space 20).
- C10. The Narrator tells the body, never the character's thoughts or feelings, and never speaks as the character: words out of that mouth are the source's. The antics are told on the hero's own body, with relish and detail: the hero scratches, sniffs and howls, and has no whiskers, tail or snout, because the sheet does not change (Stas, 2026-12-25).
- C11. The run report counts driven turns per seat and the attacks in them. Two signals: the human loses more than two turns in one fight (the Godmother's threshold), or a run's driven turns hold no attack (Suggestion's driven turns are counted apart, since its options hold no attack by the SRD).
- C12. Charmed alone (Charm Person, the lamia's touch, the Eyes, the Philter) forbids and never compels: not this effect, played as the SRD words it.

## 6. Our variants of the SRD, labelled

| Source | SRD 5.2.1 | Ours |
|---|---|---|
| Every kind | the GM controls the creature; no repeated save unless the text gives one; lasts hours or until cured | the Narrator picks from the engine's options for the body's own sheet; a resist every turn and on damage; ends with the fight |
| Ghost, Possession | ends at 0 HP or when the ghost leaves; the ghost acts with its own statistics | as SRD, plus the row above; the body uses its own sheet |
| Lycanthropes' curse | lasting; at 0 HP the target becomes the lycanthrope, under the GM's control, with 10 HP | lasts for the fight. At 0 HP the hero does not fall: they stand at 10 HP, Compelled, on their own sheet, once a fight. No stat block swap, no bite of their own |
| Suggestion | Charmed up to 8 hours, follows a course of 25 words | in a fight only; the course is written in the scene and kept in the effect; driven options hold no attack (the SRD's own limit) |
| Succubus, Charm | Dominate Person | the `word` kind, with the first row |

## 7. Contract

The coverage check changes nothing: it reads files and a Rust function.

Compulsion changes the engine wire. Goals: any viewer can tell who is compelled, of which kind, by whom (public, like a condition's `by`, CON-71); the owner is offered Resist first and nothing else until it is rolled; on a driven turn the owner's view has no options and the DM's has the body's, narrowed by C6; every end carries its reason; no DC or stat of the source reaches a player view.

Proposed, all additive under Rule 2:

| Addition | DM | Owner | Others |
|---|---|---|---|
| The effect in `effects`, with `kind`, `by` and, for Suggestion, `words`; `effect_ended` gains `reason` | yes | yes | yes |
| Option `resist` in `legal_actions`, the only one while pending | yes | yes | no (`not_visible`, as today) |
| Event `turn_driven {actor, by, kind}`; the turn's actions follow as ordinary events | yes | yes | yes |
| `legal_actions` on a driven turn, with `driven {by, kind}` | options | none | no |

The seat wire gains the Resist prompt and the lines of §10. The implementing thread makes both changes in Rule 1 order, after the core PR shows what core gives.

Core (fork, Rule 6) knows only an effect that hands a creature's decisions to another's side, a repeated save, an end with combat, and the rise at 0 HP; it has no word for the Narrator. The table owns the wake, the `drive` tool, the prompt brief, the seat and the counts.

## 8. Carriers, and gaps for Zoya

| Owed | Carrier |
|---|---|
| Guardrail 8, Story-space 1 | a changed line in each (PR 1): while the engine's record says a body is compelled, the Narrator moves and tells that body, and the hero's turn still opens with the player's own roll. Zoya words them |
| A deed for having been compelled | no carrier yet: no reader is named. The smallest one: the fight's end lists who was compelled and how it ended, and a header's `on_end` hangs a deed on it, as on surrender (0134) |
| **The four lycanthropes and the Green Hag** | Zoya's board page 4 proposes a home each; the people in them are ours, from Astra's first ideas (scope, round 5: Zack, Una, Pete, Lora, Yetta): Werewolf, a drover of Rufus's on the water meadows at night; Wererat, «Полный пансион», the Larder's drains; Wereboar, «Костры», a swineherd on the barrow path; Weretiger, «Жёлтый флаг», the beast ship's keeper; Green Hag, «Ягнятопад», the high pasture, calling with Gwyn's whistle. Each is met in a fight, shows its stake before the bite, and waits on New trades (shape change) and PR 8; the hag also on ENG-64 |
| The Ghost of «Плясуны», the Suggestion caster, the Succubus form | the Ghost and the Succubus may now target the party in a fight; the Suggestion caster's scene at «От заката» is a signing, not a fight, so C2 keeps it off the party. In «Плясуны» the scene's question comes first and the fight is its price (Zoya page 4) |

## 9. Failure

- **The check fails, or a variant names a missing entry:** the PR is red and lists the rows; no player is touched.
- **The Narrator is silent on a driven turn, or twice names an option not offered:** the body stands still and the turn ends; line 4 still shows. The engine never attacks for it.
- **The human does not press Resist:** the seat's usual timeout presses it. An AI seat's model is never waited on.

## 10. Player-facing lines (for Vera, alone)

Drafts, second version after Zoya's and Vera's reads (§17). `{Source}` is the scene's name for the ghost, the bite or the speaker. The name stays in the nominative: nothing records case forms for a name the player typed. The seat says ты. The Narrator tells what the body does on a lost turn; these lines only frame it.

1. Laid. "{Source} has taken {Name}'s body. On each of {his|her} turns {Name} can try to break free." / «{Источник}: тело больше не слушается. В каждый свой ход {Имя} может попробовать вырваться.»
2. The move. "Resist" / «Сопротивляться». Under it: "Try to break free. If you do, this turn is yours." / «Попробовать вырваться. Получится — этот ход твой.»
3. Broke free. "{Name} breaks free. This turn is yours." / «{Имя} вырывается. Этот ход твой.»
4. Not this turn. "It holds. This turn {Name} is not {his|her} own; next turn, another try." / «Держит. В этот ход {Имя} себе не хозяин; в следующий — новая попытка.»
5. The fight ends. "The fight is over, and {Name} is {his|her} own again." / «Бой окончен, и {Имя} снова в своём теле.»
6. A blow (only if question 3 is yes; the Narrator says whose). "The blow shakes {Name}: one more try." / «Удар, и {Имя} встряхивается: ещё одна попытка.»
7. The bite at 0 HP. "{Name} should have fallen. {He|She} gets up instead, and is not quite {himself|herself}." / «{Имя} {должен был|должна была} упасть. Но {он|она} встаёт, и это уже не совсем {он|она}.»

Line 4 says «себе не хозяин» for both genders; a feminine name takes «себе не хозяйка», the same {м|ж} pick as line 7.

## 11. Playable fish-folk: a balance read

A paper read, not a count.

- **Blood Frenzy** (Advantage against any creature below full HP). At a 60% hit chance Advantage gives 84%: about 40% more damage on the attacks it touches. It touches no first hit on a fresh foe and nearly every attack on a boss. It is broader than the hobgoblin's Pack Tactics (no ally needed, works at range), weaker in a first round, and gives a Barbarian free what Reckless Attack sells. Creation design §4.7 already accepts Pack Tactics as stronger than any of the nine species. **Recommendation: keep it as the block words it**, after one seeded count with no model: the Mill's two fights with a fish-folk, a hobgoblin and a human Fighter, rounds to win and HP left. Stas sees the three numbers first.
- **Fiend or Humanoid:** Humanoid, by overlay. Hold Person, Charm Person, Possession and the lycanthropes' curse name Humanoids only, so a Fiend hero would be immune to this box's whole danger. The gnoll line of §4.7 then needs refining: the gnoll stays out for want of a people, not for its type.
- **Darkvision:** the block says 120 feet, Zoya's draft 60. §4.7 takes traits as the SRD words them: 120 unless Stas says otherwise. Acid and Cold resistance come by the same rule: one more resistance than any of the nine has.
- **Swim 40** is inert until Water.
- **Where:** the Own hero box, one row after Water, species 13 to 14. This box only places the fish-folk of the Cork.

## 12. Out

- A lasting curse, a possession between fights, a compulsion in a social scene: Stas's rule 3, C2.
- A stat block swap for a bitten hero.
- A "was compelled" deed, until it has a reader.
- Rows, sizes and prices: Yan's. Homes, persons and names: Zoya's and Stas's. The fish-folk species: Own hero's page.

## 13. PRs

| # | PR | Lands | Waits on |
|---|---|---|---|
| 1 | studio: bible | Zoya's amendments 1 to 4; guardrail 8 and Story-space 1 for compulsion | her read; questions 1 to 3 |
| 2 | table: the coverage check | `nat20-dev coverage`, the tier list, the hold list, the adapter's listing, the CI step | this page and the scope merged |
| 3 | table: scene variants | `stands`, the die's pick, both formats read | question 4; the drawn text-scene reader |
| 4 | studio: Wave 0, several | zone sets (lowland, slopes, Highsteads, coast); the people pass; the Larder's first scenes; the ship's hold | 2, 3; ENG-64 for a caster who is no companion |
| 5 | table: lock bumps | `content.lock` moved, the wave's `waits_on` cleared | each studio merge |
| 6 | core: Compelled | the effect, the repeated save, the end with combat, Possession, the curse at 0 HP; a test per clause | ENG-65 (forced action) |
| 7 | table: contract and server | §7, in Rule 1 order | 6 |
| 8 | table: the driven turn | the wake and `drive`, the prompt brief, Resist and the lines, the AI seat, the counts | 7; Vera on §10; 1 |
| 9 | studio: a wave per box | Things, New trades (overlay caster blocks as a table data PR), Wings, Water, Summons, the long tail | its box on main; a compelling piece also 8 |
| 10 | studio: the nine quests | «Жёлтый флаг», «Полный пансион»: open in Wave 0. «Малая вода»: Water. «Пещеры дракона», «Ягнятопад»: Wings. «Дамба»: Wings, Summons, the long tail. «Плясуны»: the long tail, Wings, 8. «От заката»: ENG-64, Things, Summons, 8. «Костры»: the long tail, after the Godmother | as listed |
| 12 | studio: the persons wave | the five people for the four lycanthropes and the Green Hag, ours, from Astra's first ideas, in Zoya's slots (§8), read by Zoya and Vera, accepted by Stas as a wave of their own | Stas's yes on the pages; 6 to 8 and New trades (shape change) before any is placed |
| 11 | table: Dina's new check | flags narration that moves the human's hero on a turn the engine does not mark driven | 8 |

## 14. Risks

- **Most likely to sink it: placed is not met.** A kind in one of three variants of a scene itself drawn by chance can pass the check and meet no party. Cheapest test: at the v1.0 sweep, count tier rows no run's engine log ever placed (decision 0155's own reason to revisit).
- **A driven turn that is dull or toothless:** the Narrator may howl every turn and never swing. C11 counts it; exit row 11 shows it before a quest depends on it.
- **Open: is the drawn text-scene reader built?** I did not find it in the table's code. If not, Wave 0 opens with persons, the Larder and the ship, and the zone sets wait on Cards become scenes.

## 15. Exit rows

The scope's rows 1 to 7 stand. Refined or added:

| # | Row | Lowest layer |
|---|---|---|
| 1a | K1 to K3 on a fixture tree | a test with no model, in CI |
| 8 | V1, V2 on a seeded world | a test with no model |
| 9 | C1 to C9, clause by clause | a core test; a table test with scripted seats |
| 10 | Resist and a driven turn call no AI seat's model; a silent Narrator leaves the body standing | a table test, no model |
| 11 | One fight with the human seat's hero compelled: Resist on every turn, C11's counts, an antic told, no flag from PR 11 | a live run smaller than an exit run |
| 12 | Vera reads §10 and one driven turn's narration, alone | a person |
| 13 | The count of placed-never-met rows at v1.0: reported, not a gate | a person, reading full runs already played |

## 16. Questions for Stas

1. **Command.** The Godmother's forced turn is one word, one turn, played by the engine. Does the new rule replace it? **Recommendation: no.** Its save at the word is its resist, and there is nothing to drive. Cost: two kinds of lost turn at the seat. **Stas: no exceptions.** One mechanism for every forced action. Read here as: Command is Compelled for one turn; its save at the word is that turn's Resist, and on a failure the Narrator drives the one turn within the word's options (approach, drop, flee, grovel, halt). The Godmother's design §7.3 changes to match; that edit goes with its own box's rows.
2. **Companions.** Your rule softens for the hero; Zoya picked "NPCs only" for possession. **Recommendation: AI companions fall under the same rule.** A compelled companion is when the human chooses whether to strike a friend. Cost: a companion can go down by the party's own hand, and there is no resurrection.
3. **The blow that gives a resist (C7),** from Dominate Person's own clause. **Recommendation: yes.** Without it the player's part in their own compulsion is one button with one right answer.
4. **Looser counting with the variant block** (three variants of two kinds; a second table row), or strict (no code; about 45 more zone scenes, about 9 more studio PRs for you to merge, by the scope's arithmetic). **Recommendation: looser.**
5. **Playable fish-folk:** Humanoid by overlay, Blood Frenzy kept after the seeded count, in Own hero after Water (§11). **Recommendation: yes to all three.**

6. **Everyone else is down and the one standing is compelled** (Zoya): (A) the compelled hero does not count as standing, so the loss is written; (B) the effect ends and that hero fights on alone. **Recommendation (Zoya's): B.** A loss written while a hero stands contradicts the screen.
7. **What a driven body did** (Zoya): (A) nobody reads it, as §8 has it; (B) the fight's end writes `compelled_<kind>` with `by`, read only by a witness, never on the hero's own sheet. **Recommendation (Zoya's): B.** Deeds come back.
8. **The Incubus/Succubus at the Halfway inn**, which is the prologue's inn (0149) (Zoya): (A) move it to another house in Midwend; (B) keep it. **Recommendation (Zoya's): A.** The human's first inn keeps one uncanny lodger, not two.
9. **The five homes in §8** are new persons. **Recommendation: take them as proposed;** each pays deeds already owed.

**Stas's answers (2026-12-24, 18:02Z):** 1 no exceptions (above); 2 yes; 3 yes; 4 looser; 5 yes; 6 B; 7 B; 8 A; 9 no: the persons go to Astra and come as a wave of their own (PR 12). Zoya's five homes stay as the slots she writes into.

## 17. Zoya and Vera

**Zoya, board of Wend with this draft among her files** (page 4, `/mnt/project-files/srd-coverage/tier1-in-the-world/zoya-board-4-2026-12-24.md`), her bottom line verbatim:

> The design keeps the quests connected and adds no unpaid setup of its own. It does contradict the bible in four places Lev does not name: `players.md` line 3 (decision 0144), the Godmother's Command against today's guardrail 8, C11 against Suggestion, and the loss end when the only one standing is compelled. Five rows are owed and three choices go to Stas.

Folded in: C11 counts Suggestion apart; §8 has her homes and the Suggestion caster as social; §16 questions 6 to 8 are her three choices; her bible wording (guardrail 8, Story-space 1, `players.md` line 3, amendments 1 to 4) goes into studio PR 1 as she wrote it on page 4. Still owed as rows: a sample each for `examples.md` items 1 and 8 from exit row 11's run; the hatch scene stands each wyrmling.

**Vera, on the first version of §10** (shown with a hero named Ilya and "the miller's ghost"; she read nothing else), verbatim:

> 1. Что я поняла
> В Илью вселился призрак мельника. Пока он внутри, в мой ход у меня одна кнопка: «Сопротивляться». Если повезёт, ход мой. Если нет, ход пропадает, и в следующий я пробую снова. Когда Илью бьют, это его встряхивает, и я получаю лишнюю попытку тут же. Когда бой кончается, всё проходит само. Я бы жала «Сопротивляться», пока не выйдет.
>
> 2. Что я бы переспросила вслух
> - «это сбросить», «Илья сбрасывает это». Что «это»? Призрак мельника — «он», у него есть имя. «Это» звучит как одеяло или простуда. Я поняла так, что речь о призраке, но слово его обезличивает.
> - «этот ход ваш». Только что было «Илья», «его», а тут вдруг «ваш». Кто «вы», я? В строке 3 опять «Ход его». Так кому принадлежит ход, мне, Илье или призраку?
> - «Ход его» после «сбрасывает это». На слух «его» на секунду цепляется за то, что он сбросил, то есть за призрака. Перечитала, прежде чем поняла, что «его» значит Ильи.
> - «Получится». От чего это зависит? От везения, от силы Ильи? Мне не говорят, есть ли тут что-то от меня, кроме нажатия.
> - «Удар встряхивает Илью». Чей удар, врага или своих? Если удар помогает, может, мне стоит просить спутников меня ударить? Не понимаю, хорошо это или плохо.
> - «должен был упасть». Упасть — значит умереть или потерять сознание? Что с ним станет после боя? Строка 5 обещает, что тело «снова слушается», но про то, что он должен был упасть, там ничего нет.
> - «и не собой». По-русски так не говорят. Я поняла смысл («уже не он»), но споткнулась.
>
> 3. Где я стала пассажиром
> Сразу на строке 2. Кнопка одна, выбирать нечего, я просто жму. Пока сам захват короткий, это терпимо, даже честно: так ведь и выглядит, когда тело не твоё. Но после «Не вышло. В этот ход тело Ильи не слушается» я не знаю, что призрак делает моими руками. Если мне этого не покажут, я сижу и жду. После двух-трёх промахов подряд я бы налила чаю и смотрела в сторону.
>
> 4. Где стало скучно
> Глагол «слушается» стоит в строках 1, 4 и 5. Рядом в одном бою он звенит, третий раз я уже пробегала глазами. Строку 2 я перечитала из-за «ваш». Улыбнулась английскому «It holds.»: коротко, и в нём есть хватка. В русском «Не вышло» такой хватки нет.
>
> 5. Где я не поверила
> - «Илья сбрасывает это». Призрака сбрасывают с себя, как наездника или чужую руку на плече, а не «это». Я представила, как он стряхивает пыль, а не мертвеца.
> - «он встаёт, и не собой». Сама картинка верная: укушенный встаёт, а двигается не так, по-чужому. Её мне портит грамматика, а не тело.
> - «Удар встряхивает Илью: ещё одна попытка, сейчас». Телу я верю: от удара приходят в себя. Не верю этому «сейчас», оно звучит как правило, а не как толчок.
> Остальные движения меня из истории не выбили.

Folded in: «это» and «сбросить» gone (break free, «вырваться»); ты throughout; «слушается» once; «Держит.» for "It holds."; «сейчас» dropped; line 7 rewritten. Her passenger point is the rule's own: on a lost turn the Narrator tells what the body does, which C-rules already require, and exit row 11 checks an antic is told. Her open questions (what «должен был упасть» means after the fight; whether to ask a friend to strike) are the Narrator's to tell in the scene, and question 3 decides the second. The second version goes to her again with the seat PR.

## Sources

- Scope, decisions 0155 and 0157 (this PR); shared files `srd-coverage/tier1-in-the-world/` (the recount, Zoya's board pages 1 to 3, Vera's reads).
- Bible `commandments.md`: Story-space 1, 5, 20; guardrail 8. SRD 5.2.1 (CC-BY-4.0): Ghost, the four lycanthropes, Incubus, Succubus, Sahuagin Warrior; Suggestion, Charm Person, Dominate Person.
- Designs: the Godmother §7.3 and §11; SRD bestiary; creation and prologue §4.7; cards become scenes. Decisions 0080, 0083, 0109, 0124, 0134; tasks ENG-64, ENG-65.
