# What never worked at the table: seven mechanics: design

Status: Accepted (Stas, 2026-12-29, in the project thread: «Ок», every default of §15 taken). Lev Neiman, 2026-12-29, branch `table/what-never-worked-design`, main 3c8032e, core 6b64abf4, studio fa704a2. Decision: 0174 (Accepted). No scope document: the goals are Stas's six picks in the project thread on 2026-12-29 (1 A, 2 B, 3 A, 4 B, 5 half, 6 B), made after his game of *The Silent Mill* (`the_silent_mill-2026-12-28T19-46-29-542Z`, he played Bren, in Russian). The seventh, sparing a life (goal 7, rules K1 to K7), came from his game of *The Yellow Flag* the same night and is accepted by his answer on a card, «Да, по моим словам»: decision 0177. Author's read: this page carries no verdict on itself. Zoya's board check and Vera's read of §7 are in §16. Neither has read the K rows and lines L28 to L30 yet; Vera reads them with AGT-210.

Goals, from the ask:

1. A torch strikes, and oil that takes fire sets its wearer burning. What cannot be done is said, and the turn is not spent.
2. What a fallen foe carries is named and can be taken, in the Mill too.
3. What a hero declares before a fight happens before Initiative, once. A strike waits.
4. A foe that cannot reach the party comes for it. A posted guard stays.
5. Experience is paid by how each foe ended: in full, or half for one that left or still stands.
6. "Tied" is a fact in the engine, with who and with what. The party says what becomes of a captive.
7. Whoever says they mean to stop a creature, and not to kill it, does not kill it by accident.

## 1. Summary

What the party sets up before a fight, sets alight, takes off a body or ties to a post is done by the engine and shown, where it was told and then forgotten. Foes that stood out of reach now come, and a fight that ends with two rats still standing pays for the six that fell. Nothing here is a new system: each of the six is an option, a field or an event on something the engine already holds.

The retelling, from this run with pick 2 in place: "I threw Gritch one gold piece for the girl. When he was dead, I took it back off his belt."

The question each one puts to the player:

| | Question |
| --- | --- |
| Fire | You are burning, or he is: what is an action worth to you now? |
| Taking | None. It returns what the player did; I add no choice to it. |
| Before a fight | You have time for one thing. Which, and is it worth being heard? |
| Foes that come | None. It removes a stall. |
| Experience | Finish them, or let them go for half? |
| A captive | What becomes of the one who gave up? |
| Sparing | Do you want this one dead? |

Said early, three costs to the player. A rout pays half where it pays in full today. Fights get harder: the cellar's rats would have bitten. The beat before a fight gets longer by up to three AI players' deeds and one check.

## 2. What happened in the run

From `transcript.jsonl` (line numbers), main as above.

| Seen | Cause |
| --- | --- |
| Kit declared Bless at the signal (222). The fight began (227) and two goblins shot first (241, 245), though they were surprised (r35, r36 rolled with Disadvantage) | `start_combat` rolls Initiative at once. The table drops what was declared in that beat. The engine already lets a hero act out of a fight (protocol §4.8); nothing told the Narrator to use it here |
| "I light the chief with the torch" twice (1047, 1186): nothing to do it with | Core has only `light_torch`. Its PROGRESS row says "Attacking with a burning Torch is not implemented" |
| Bren searched the fallen: "nothing of value" (832). No engine fact stood behind the line | The Mill is format 1, so its Narrator has no `loot` (`GOODS_SINCE = 2`). No Mill creature has `carries` |
| Bren's own gold piece, on Gritch's belt, could not be taken back (1715: `give` refused, "boss is down") | Same: no `loot`. The engine held the coin on `boss` all along (`give` at 952, 954) |
| Two rats appeared in round 3 (1313) and ended every turn where they stood, to round 6 | `scripted_action` ends the turn when no attack is in reach or range and no target can be reached this turn (`choose_attack`) |
| A truce with the rats (1645) and no XP, with Gritch, three goblins and two wolves dead: 450 XP | `award_xp` pays only when the party is the winner; a truce has none (protocol §4.14) |
| Snitt "tied by one wrist to the post" (867) while the rope lay on the post (865) and nobody had touched it. At the end "Snitt stays tied to the post" (1717), and nobody was asked | The knot lives in the Narrator's `remember` and in a procedure in the scene's prose. Core's Rope and Manacles are narrated only |

## 3. Records

| Fact | Who writes it | When | Who reads it | Where the player sees it |
| --- | --- | --- | --- | --- |
| Burning (core effect, exists) | core | an oiled creature takes Fire damage (F3), or Alchemist's Fire | core each turn; the monster policy (F6) | the fire's roll each turn; `in_plain_sight` on the creature |
| Bound: by whom, with what (core effect, new) | core | a hero takes "Tie up" (C1) | every view; the leaving gate (C5); the judge (C7) | `in_plain_sight`; the seat's line |
| What a body carries (exists: scene `carries`, and what `give` moved in play) | the scene's author; the engine in play | | `search`, `loot` | the public `searched` event, then the ledger line |
| What a foe has paid in XP (new, session only) | engine | `combat_over` | engine, at that foe's next `combat_over` | `xp_awarded` names who paid half and who paid the rest |
| The noise check's roll (exists: a check with its roll id) | engine | before Initiative (P5) | the table, to start the fight with or without surprise | the roll, then the Initiative rolls with or without Disadvantage |
| A guard's post (`stays`, new scene data) | the scene's author | scene file | the monster policy (W3) | the foe does not come |
| Left behind (new event) | engine | `load_scene` | the table's opening wake in later scenes of the session; the judge | the seat's line at leaving; the closing scene's words |

Cut: the Narrator's `remember` of who tied whom, and the prose procedure that reads sheets to find the knot. An agent's notes are its voice, not the record (decision 0034).

## 4. Rules (each a test could check)

Core owns a rule on a creature (Rule 5, decision 0057). The table owns who is asked, when, and the monster policy.

**Fire**

| | Rule | Owner |
| --- | --- | --- |
| F1 | A creature carrying a lit Torch can strike with it as a Simple Melee weapon: a hit deals 1 Fire damage (SRD 5.2.1). It costs the action. Unlit, the option is listed unavailable with that reason. | core |
| F2 | Oil is unchanged: covered in it, the next Fire damage is 5 more, and the oil is gone (SRD). | core, exists |
| F3 | That creature also starts burning, whatever dealt the Fire damage: a torch, Fire Bolt, Burning Hands. Without oil none of them sets a creature burning. This is our rule over the SRD (Stas, 2026-12-29), labelled "oil catches" in core and on at every table by decision 0174. | core |
| F4 | Burning is 1d4 Fire at the start of each turn until put out. Drop and roll: an action, sure, the creature ends on the ground (SRD). | core, exists |
| F5 | A creature carrying a Waterskin, a Bucket or a Blanket can put out the fire on itself or on a creature within 5 feet: an action, sure, nobody falls, nothing is used up (SRD: "doused, submerged, or suffocated"). | core |
| F6 | A scripted creature that starts its turn burning drops and rolls before anything else. | table |
| F7 | On the human's turn, after the engine refused a `submit` or the option asked for is listed unavailable, `end_turn` in the same wake is refused once. The Narrator says what is missing. | table |
| F8 | Everyone sees that a creature is burning. No save each turn: none of the SRD, A5E or BG3 has one. | contract |

**Taking from the fallen**

| | Rule | Owner |
| --- | --- | --- |
| T1 | Every pack's Narrator has `search` and `loot`. `steal` stays with format 2. | table |
| T2 | `search` names every coin and pack item on a creature that is dead, at 0 Hit Points or surrendered, to the whole table. Nothing there is an answer, not an error. A caravan's owner is refused: the purse is the road card's to tell (`odda_falls`, `fenn_falls`). | engine |
| T3 | `loot` takes what is named, or everything when nothing is named. | engine |
| T4 | A body holds only what the engine holds: the scene's `carries` and what reached the creature in play. The Narrator adds nothing. | table |
| T5 | Worn and wielded gear never moves by `loot`. A weapon the engine put on the ground is picked up as any item. | engine, exists |

**A deed before a fight**

| | Rule | Owner |
| --- | --- | --- |
| P1 | The window opens only when the scene or the terms say the foes are about to be surprised, in the wake where the Narrator first calls `start_combat` or `start_fight`, and closes at Initiative. In it each hero may take one preparation: a walk no longer than their Speed, or one own option aimed at no enemy. With no surprise there is no window: a declared deed is that hero's first turn, and the Narrator says so. | table |
| P2 | An option aimed at an enemy out of a fight is refused (`wrong_mode`). A strike waits for Initiative. | engine, exists |
| P3 | If the window is open and a hero declared a deed in that beat and nothing was done for them, the first start call is refused once and names them. The second call starts the fight, and a deed still not done is put to that hero on their first turn. | table |
| P4 | A second preparation by the same hero is refused. | table |
| P5 | If the foes are about to be surprised and a hero has cast a spell with a Verbal component (core's flag), as a preparation or earlier in the scene since its last fight, one check is owed for the fight: Stealth by its caster, the DC the Narrator's from the ladder, the stake written before the roll (Rule 4, decision 0083). On a failure the fight starts with nobody surprised, even if a deed earned the surprise, and the Narrator says both: what earned it and what lost it. | table, engine |
| P6 | A preparation never makes a surprise. Surprise comes from the scene (D4) or a `start_fight`'s terms (decision 0115), and stays the 2024 rule. | engine, exists |

**Foes that come**

| | Rule | Owner |
| --- | --- | --- |
| W1 | A scripted creature with no attack in reach or range, and no target it can reach this turn, walks toward the nearest enemy it has a way to, by its Speed, takes Dash, walks again and ends its turn. | table |
| W2 | Where the way ends short, it goes as far as the way goes. With no way, it stays. | table |
| W3 | A creature the scene marks `stays` never takes W1. It attacks what comes into its reach or range. | table |
| W4 | Turned, charmed and Frightened come first, as now. Nothing here makes a creature flee or yield. | table, exists |

**Experience**

| | Rule | Owner |
| --- | --- | --- |
| X1 | When a fight ends by `side_down`, `surrender`, `fled` or `truce` and the party is not beaten, each hostile creature in it pays by how it ended. Dead, at 0 Hit Points or surrendered: its full worth. Left the scene, or standing at a truce: half its worth, rounded down. | engine |
| X2 | The engine keeps what such a foe has paid, for the session: under its `npc` id when it has one, else under its handle while it stays in the scene. | engine |
| X3 | When that foe falls or surrenders in a later fight, it pays the rest. A second flight or truce pays nothing. No foe pays more than its worth. | engine |
| X4 | The sum is split as now: evenly among the party's characters in the fight, rounded down. A lost fight pays nothing. | engine, exists |

This run under X1: 450 for the six dead, 12 for each rat, 474 in all, 118 a hero.

**A captive**

| | Rule | Owner |
| --- | --- | --- |
| C1 | A creature carrying a Rope or Manacles can tie up a creature within 5 feet that is not its enemy (one who surrendered), or that is Grappled, Incapacitated or Restrained (SRD). One who is not an enemy is tied with no roll. Rope: the bound creature is Restrained. | core |
| C2 | Anyone else within 5 feet unties it with an action. The bound creature slips a rope with an action and a DC 15 Dexterity (Acrobatics) check, or bursts it at DC 20 Strength (Athletics) (SRD). | core |
| C3 | A captive tries to get free only when the Narrator has it take that option. The engine rolls. | table |
| C4 | Everyone sees who is bound, by whom and with what. | contract |
| C5 | When `load_scene` would leave behind a living creature that surrendered and nobody has said what becomes of it, the first call is refused once. The Narrator asks the one who gave it a promise, else the human, and names the promise. "Take along" is offered only where the exit carries captives. A decision already made is not asked again. | table |
| C6 | Each surrendered creature not taken along is logged as left bound, left unbound or let go. One let go leaves the scene. Later scenes of the session open the Narrator's brief with that fact, and it is told only if someone there could know it. | engine, table |

**Sparing a life** (decision 0177)

In *The Yellow Flag* Stas wanted to stop a tigress and killed her: a monster at 0 Hit Points dies, and neither core nor the table had the SRD's other way, "Knocking Out a Creature".

| | Rule | Owner |
| --- | --- | --- |
| K1 | When a melee attack would bring a creature to 0 Hit Points and the attacker means to spare it, it is left at 1 Hit Point and Unconscious (SRD). No roll. An attack from a distance, or a spell that is no melee attack, cannot spare. | core |
| K2 | It stays Unconscious until it regains any Hit Points, until someone within 5 feet gives it first aid with an action and a DC 10 Wisdom (Medicine) check, or for an hour, the Short Rest it starts (SRD). Damage to it is damage as usual: a next blow can kill, or spare again. | core |
| K3 | It counts as down: a fight with nobody else standing is over, it pays its full worth (X1), it can be searched (T2) and tied (C1: it is Incapacitated). | engine |
| K4 | The wish is said in words, with a strike or before it: "I stop her", "I don't want to kill him", "take him alive". It holds for that hero and that foe until the hero says otherwise or the fight ends, for a tapped option too. Nobody is asked at the last blow. | table |
| K5 | A hero whose wish stands takes an attack that cannot spare against that foe: refused once, with the reason, before anything is spent. Taken again, it goes. | table |
| K6 | Words that only stop someone who is not fighting ("I bar her way", "I hold her") are a grapple or a check. They are not an attack, and by themselves they start no fight. | table |
| K7 | An AI player has the same choice on its own attack. It hears another hero's wish and decides for itself. | table |

## 5. What the player sees

- **Fire.** "Strike with the torch" among Bren's options while a torch burns. A foe on fire takes the fire's roll each turn in the open, and a scripted one throws itself down, where blades find it more easily.
- **Taking.** One line with what the body holds, to the whole table. Then the ledger's line for what was taken.
- **Before a fight.** Kit's Bless in the log before the first Initiative roll. When a spoken spell is heard, the goblins roll Initiative with one die, and the Narrator says they turned.
- **Foes.** The rats run at the party. No creature in the Mill is posted (Zoya, §16).
- **Experience.** The line says why it is less: half for those still standing.
- **A captive.** "Tied by Bren" on Snitt, for everyone. One question before the party walks away.
- **Sparing.** The blow that would have killed knocks out, and the line says the foe is alive.

Would Vera get through this alone? Yes for the fire, the bodies and the captive, by her own reads (§16). L12 made her a passenger for a moment, and the experience lines are bookkeeping to her: she reads them twice and goes on.

What it stands on (the thread's search, links opened by the calling thread):

| Source | Kind | What we take |
| --- | --- | --- |
| SRD 5.2.1: Torch, Oil, Burning, Rope, Manacles, Surprise | rule | F1, F2, F4, F5, C1, C2, P6 |
| A5E SRD (a5esrd.com), alchemist's fire and surprise | rule, another game's | Nothing: both meet an SRD 5.2.1 rule, and the SRD wins there (decision 0152). Question 1 |
| [BG3 wiki, Burning](https://bg3.wiki/wiki/Burning_(Condition)), [Experience](https://bg3.wiki/wiki/Experience) | example | 1d4 a turn, put out by water or a friend; a deal pays once |
| [The Angry GM, treasure](https://theangrygm.com/how-i-handle-treasure), [Solasta, loot](https://www.solasta-game.com/news/13-dev-diary-4-wheres-the-loot) | advice, example | Name what is there; ordinary weapons stay description |
| [The Alexandrian, starting combat](https://thealexandrian.net/creations/advanced-rules/starting-combat.html) | advice | The side that is aware prepares before combat |
| [Tabletop Builds, 2024 surprise](https://tabletopbuilds.com/rules-refresh-hiding-surprise-and-more-2024-edition/) | advice | A spell said aloud gives its caster away: P5 |
| [Solasta, AI basics](https://www.solasta-game.com/news/16-dev-diary-5-ai-basics) | example | A brute that reached nobody closes in: W1 |
| [EN World, XP for driving off](https://www.enworld.org/threads/xp-awards-for-driving-off-opponents.82808/) | advice | Half, the rest when finished. No source for a third |
| [arXiv 2409.06949](https://arxiv.org/html/2409.06949v1) | study | Records plus dice kept a model DM consistent, and it sometimes forgot to write the record: so the engine writes C1 and C6, not the Narrator |

## 6. At the table: what Stas would type

The first six are his lines from the run.

| He writes | Before | After |
| --- | --- | --- |
| «Поджигаю вожака факелом он должен быть в масле» | No such deed. The oil had missed (r406) | The Narrator says the oil missed and asks. A strike is 1 Fire damage. Had the oil taken, 5 more, and Gritch burns |
| «Всё еще поджигаю вожака факелом!» | "It gives light; you cannot set him alight with it" | The torch strike is an option. The turn stays his until he takes something the engine did |
| «Обыскиваю павших.» | "Nothing of value", with no fact behind it | `search` on each body: the same words, now the engine's |
| «Забираю кошель иду в деревню вместе со всеми» | "You cannot get the purse off his belt"; Snitt left tied, unasked | `loot` moves his gold piece back. Before the scene changes he is asked about Snitt, who is not tied |
| «Да» (to "Do you give the signal?") | Kit's Bless lost, two arrows first | Kit casts before Initiative. It is spoken, the goblins are about to be surprised, so one check decides whether they still are |
| «А теперь рывок и рубить сучат. Кричу по дороге за мной!!!!» | Initiative at once | The goblins see him, so there is no window. The run and the blow are his first turn, and the table says so before anyone else moves |
| «Останавливаю её, убивать не хочу» (The Yellow Flag, as he told it afterwards) | The tigress died of the blow | Before a fight: a grapple or a check. In one: his last melee blow leaves her at 1 Hit Point, out cold |
| "I tie Snitt to the post" (not typed in the run) | Told, with the rope still on the post | He has no rope: the line says where one lies. With it, the option ties Snitt, no roll, and the table sees "tied by Bren" |

## 7. The lines a player reads

For Vera: only this section. English, then Russian. Lines marked "sample" show the form; the Narrator's words are his own.

| | Where | English | Russian |
| --- | --- | --- | --- |
| L1 | option | Strike with the torch | Ударить факелом |
| L2 | its summary | Hit someone beside you with your burning torch. The burn is a small one, but anyone soaked in oil catches fire. | Ткни горящим факелом того, кто рядом. Ожог будет небольшой, но облитый маслом загорится весь. |
| L3 | refusal | Your torch is not lit. Light it first: it is quick, and you will still have time to strike. | Факел не горит. Сначала зажги его: это быстро, ударить ты ещё успеешь. |
| L4 | sample, before a wasted strike | The oil missed him, so the torch will only scorch. Strike anyway, or do something else? The turn is still yours. | Масло в него не попало, так что факел только обожжёт. Ударить всё равно или сделать что-то другое? Ход по-прежнему твой. |
| L5 | seat | Gritch is on fire. | Гритч горит. |
| L6 | seat, when the hero burns | You are on fire! Drop and roll: the flames go out for sure, but you will have to get up again. [Only when someone has it: Or use the water or the blanket, and you stay on your feet.] Or fight on and burn. | Ты горишь! Падай и катись: пламя погаснет наверняка, но потом придётся вставать. [Только если у кого-то это есть: Или потуши огонь водой или одеялом и устоишь на ногах.] Или дерись дальше и гори. |
| L7 | seat | Bren searches Gritch: a purse with one gold piece in it. | Брен обыскивает Гритча: кошель, а в нём один золотой. |
| L8 | seat | Bren searches the goblin and finds nothing worth taking. | Брен обыскивает гоблина и не находит ничего стоящего. |
| L9 | sample | What do you take? | Что берёшь? |
| L10 | sample, before a fight | The fight is about to start, and they have not noticed you yet. Each of you has time for one quick thing: find a better spot, cast a spell, drink a potion. A spell said aloud may be heard. What does Bren do? | Бой вот-вот начнётся, а вас ещё не заметили. Каждый успеет что-то одно: занять место поудобнее, прочесть заклинание, выпить зелье. Заклинание вслух могут услышать. Что делает Брен? |
| L11 | refusal | You will not manage everything at once. That one can wait for your turn. | Всё сразу не успеть. Начнёшь с этого, когда дойдёт очередь. |
| L12 | refusal | Raise your weapon and the fight is on: everyone goes for theirs. You strike when your turn comes. | Замахнёшься, и начнётся бой: за оружие схватятся все. А ударишь, когда дойдёт очередь. |
| L13 | sample, check failed | The goblins heard Kit speak. They are no longer caught off guard. | Гоблины услышали, как Кит говорит. Врасплох их уже не застать. |
| L14 | sample, check passed | Nobody in the yard heard a thing. | Во дворе никто ничего не услышал. |
| L15 | seat | You gain 118 experience. Two rats are still alive, so they bring only half of theirs. | Ты получаешь 118 опыта. Две крысы уцелели, за них только половина опыта. |
| L16 | seat | One goblin ran, so he brings only half of his experience. | Один гоблин сбежал, за него только половина опыта. |
| L17 | seat | You gain 6 more experience: this time the rats did not get away. | Ещё 6 опыта: на этот раз крысы не ушли. |
| L18 | option | Tie up | Связать |
| L19 | its summary | Tie someone who has given up, or who cannot resist, with your rope. | Свяжи верёвкой того, кто сдался или не может сопротивляться. |
| L20 | refusal | You have no rope. One lies by the post. | У тебя нет верёвки. Одна лежит у столба. |
| L21 | seat | Bren ties Snitt with a rope. | Брен связывает Снитта верёвкой. |
| L22 | on the person | Tied with a rope. Bren's knots. | Связан верёвкой. Узлы Брена. |
| L23 | question at leaving | Snitt is still here, and nobody has tied him. What do you do with him: take him along, tie him and leave him, or let him go? | Снитт всё ещё здесь, и никто его не связал. Что с ним делать: взять с собой, связать и оставить или отпустить? |
| L24 | seat | Snitt stays here, tied up. | Снитт остаётся здесь, связанный. |
| L25 | seat | Snitt stays here, untied. | Снитт остаётся здесь, не связанный. |
| L26 | seat, after the roll | Snitt slips the rope. / The rope holds. | Снитт выпутывается из верёвки. / Верёвка держит. |
| L27 | seat | You let Snitt go, and he runs. | Ты отпускаешь Снитта, и он убегает. |
| L28 | seat | You hold back the killing blow. The tigress is out cold, not dead. | Ты бьёшь не насмерть. Тигрица без сознания. |
| L29 | seat, refusal | You wanted the tigress alive, and an arrow can't be held back. Shoot all the same, or do something else? | Ты хочешь оставить тигрицу в живых, а стрелу не удержать. Всё равно стрелять или сделать иначе? |
| L30 | seat, after the roll | The tigress comes to. / The tigress does not come to. | Тигрица приходит в себя. / Тигрица не приходит в себя. |

## 8. Contract (engine wire, all additive)

Goals: what a searcher finds is public before it is taken; everyone sees a fire and a knot; the table, not the Narrator, takes a surprise away; nothing a player view carries holds a DC, a stat block or a scene's `carries` that nobody searched (Rule 3).

| Piece | Shape | View |
| --- | --- | --- |
| Command `search` | `actor`, `from`. Guards as `loot`: out of a fight, within 5 feet, `not_fallen` | DM only. Logs `searched{actor, from, coins, items}`: public, as picking up is |
| `loot.what` | optional `Goods`. Absent: everything, as now | as `loot` |
| Creature view `in_plain_sight` | a list of `{kind: "burning"}` and `{kind: "bound", by, with}`; left out when empty | DM, owner, others: yes. A creature on fire or in ropes is seen |
| `start_combat.alerted` | optional bool: the scene's surprise rule is not applied | DM only. The table sends it after a failed check of P5; the Narrator's tool has no such argument |
| Option `spell.verbal` | bool beside `concentration` | wherever the option shows; it is the spell's own rule |
| Scene creature `stays`, `place_creature.stays` | optional bool | scenario data: DM only |
| `xp_awarded.half_for`, `.rest_for` | optional lists of handles | owner and DM, as the event |
| Event `left_behind` | `handle`, `how`: `bound`, `unbound` or `released`, `bound?: {by, with}` | public |
| `submit.spare` | optional bool: the attack knocks out instead of killing (K1). On an option that is no melee attack: `rejected`, `cannot_spare`, nothing spent | the attacker or the DM, as `submit` |
| Life state `knocked_out` | a new value beside `stable`, for a creature at 1 Hit Point put out by such a blow | as the life state is now |
| `load_scene.released` | optional list of handles, each a creature that surrendered | DM only |

`protocol.md`: §4.4 (the start, `alerted`), §4.9 (`search`, `loot.what`), §4.14 (X1 to X4 replace "the XP of every hostile creature in it"), a row each in §5. The amounts on `fled` and `truce` change, so `fled.jsonl` and `truce.jsonl` are re-recorded with a CHANGELOG line. The new core options (torch strike, put out, tie, untie, slip) reach the wire as options already do. Seat wire: I did not check how it carries a new event kind; PR 10 says whether its hash changes. Whether `in_plain_sight` joins `SeatPositions` is an app PR, if Stas wants the chip on the map.

## 9. The Narrator and the table

- Tools: `search`; `loot` with `what`, for every pack. Nothing for `alerted`.
- Gates, each a refusal once with a reason, as the Short Rest reminder is today: the start of a fight (P3), a second preparation (P4), `end_turn` after a refused deed (F7), `load_scene` over a captive (C5).
- A hero's wish to spare (K4) is the table's to keep: the Narrator sets it from the words, on the attack or alone, and the table sends `spare` with every melee attack of that hero on that foe. AI players' attack tool takes it too.
- `prompts/dm-rules.md`: one line for stopping without killing (K4, K6), one line for the start of a fight (P1 to P5), one for fire (say what is missing before the action is spent), and `goods` reworded to "search, then take what they name". `coin` goes.
- The wake after a preparation that owes a check says so and names the caster.
- Proposed checks for the narration judge: a thing or coin "found" with no `searched` that lists it; "tied" or "bound" said of a creature with no `bound` in state (Wenna in the cellar is told as tied and is no creature in the engine: the exception).

**Failure.**

| When | What the party gets |
| --- | --- |
| The noise check fails | The preparation still happened. Nobody is surprised |
| The torch strike misses | The action is spent, nothing else |
| A captive's check to slip the rope fails | The rope holds, and the table saw the roll |
| The Narrator never asks the noise check | Reminded once; then the fight starts with its surprise. E14 counts it |
| The Narrator does not answer in the window | The fight starts as called. A deed not yet done is put to its hero on their first turn (P3), and the run's log says which |
| The Narrator never asks about the captive | The second `load_scene` passes. `left_behind` is the engine's, so the record is true anyway |

## 10. Carrier per owed row

From Zoya's board of `wend`, with this draft among her files:

| Owed row | Carrier here | State |
| --- | --- | --- |
| Who tied Snitt (Scene 4), "because you tied him at the mill" (Scene 6) | `bound{by, with}`, which stays on him when he is brought to the green | paid |
| Coin given to Gritch (Scene 5) | `search`, `loot` | paid |
| The rats in the chute (Scene 5), the wolves on the stair (Scene 4) | W1 | paid |
| Snitt's fate and `promised_snitt_his_freedom` | C5, C6, `left_behind` | half: it lasts one session. Past the Mill it needs a deed the engine writes (MAP-66) |
| `party_ambushes`; the wolves surprised after `fed_gwyns_dog` | the scene's or the card's surprise, then P5 | paid, at risk from P5 |
| A goblin who yields on the ridge; `killed_gritch` or Gritch spared (MAP-13); the Hollow King's name; `sent_the_dog_home` (MAP-81); "a Torch takes a hand"; the cellar lantern as a target for oil | none | owed |

## 11. Out

- Burning ground, poured oil, burning objects: core's zones.
- Water that is part of a place (the trough, the millrace): the Water milestone. Until then a Bucket the scene's text lays (`place_item`) is water at hand, and none of the built heroes carries one, a Waterskin or a Blanket.
- A general improvised action.
- Pockets the Narrator fills, and the worn piece (API-69, decision 0114). When they land, `search` shows them.
- Morale: no creature flees or yields by policy.
- Foes that prepare, and foes that heed an illusion in a fight (decision 0171, Out).
- The Hide action (the Hide and Stealth milestone). P5 is a ladder check.
- A deed for a captive let go, read by a later pack (MAP-66), and anyone reading `killed_osric_hale`.
- What a foe has paid, across sessions: the roster does not save it.
- One rope, one knot: the rope stays on the binder's sheet and could tie a second captive (decision 0154; item instances are v2).
- Binding in a fight beyond the SRD's three conditions; gags; a captive who gets free while nobody is there.
- The suggester offering the new options: Dina's `moves` will show whether it does.

## 12. PRs

1. `core:` the torch strike (F1).
2. `core:` putting out a fire with water or a blanket (F5).
3. `core:` oil that takes fire starts burning, labelled as our rule (F3).
4. `core:` Rope and Manacles bind: tie, untie, slip (C1, C2).
5. `table:` the core pin.
6. `table:` contract and engine: `search`, `loot.what`, fixtures on the Mill's real cellar (T2, T3).
7. `table:` contract and engine: XP by how each foe ended (X1 to X4), `fled.jsonl` and `truce.jsonl` re-recorded.
8. `table:` contract and engine: `in_plain_sight`, `left_behind`, `start_combat.alerted`, `spell.verbal`, `stays`. After 5.
9. `table:` the monster policy: W1 to W3 and F6. After 8.
10. `table:` the Narrator's tools, the four gates, the prompt lines, the seat's lines of §7. After 6 to 9.
11. `studio:` the Mill. `adventure.md` loses "Loot is not part of this adventure"; Scenes 3 to 6 and `snitt.md` lose the knot's bookkeeping and read the engine's; Scene 2 and Scene 3 get a clause for a surprise lost to noise; the bible's Consequence 5 example names the engine's knot. Zoya's list is in §16.
12. `table:` the content lock.
13. `core:` knocking out a creature (K1, K2), and its pin.
14. `table:` contract and engine: `submit.spare`, `knocked_out` (K1 to K3). After 13. The rest of K is in 10.

The rows are `tasks/what-never-worked/`.

## 13. Exit rows

| | Row | Lowest layer (decision 0080) |
| --- | --- | --- |
| E1 | A lit torch hits for 1 Fire; unlit, the option is unavailable with its reason | core test |
| E2 | Oil and Fire damage from a torch, and from a spell, give 5 more and burning. No oil: never burning | core test |
| E3 | A Waterskin puts out a friend's fire and nobody falls | core test |
| E4 | A scripted goblin that starts its turn burning drops and rolls | conformance fixture |
| E5 | On the Mill's real cellar: `give` 1 GP, the boss dies, `search` lists 1 GP, `loot` returns it, the ledger balances | server test, no model |
| E6 | A format 1 pack's Narrator has `search` and `loot`, and no `steal` | table test, no model |
| E7 | The seeded cellar: the rats reach a hero by their second turn; a `stays` creature never moves | conformance fixture |
| E8 | Six dead and two standing at a truce pay 118 each; the rats beaten later pay the rest; a second truce pays 0; no foe pays over its worth | conformance fixture |
| E9 | A surrendered goblin is tied with no roll; `in_plain_sight` is in all three views; slipping is the engine's DC 15 roll | core test, fixture, visibility scan |
| E10 | A scripted Narrator starts a fight over declared deeds: refused once with their names, then started; a second preparation refused; a strike `wrong_mode` | table test, no model |
| E11 | `start_combat{alerted}` rolls Initiative with no Disadvantage | conformance fixture |
| E12 | `load_scene` over an unasked captive is refused once; `left_behind` is logged either way | table test, fixture |
| E13 | `end_turn` after a refused `submit` is refused once | table test, no model |
| E14 | In 5 live yards where Kit declares Bless at the signal, its `action` is logged before the first Initiative roll in at least 4, and the check is asked in at least 4. The beat's time is reported beside today's | live run of one scene |
| E15 | In 5 live storerooms, no narration says "tied" without `bound`, and the captive is asked about before leaving, in at least 4 | live run of one scene |
| E17 | A sparing melee attack leaves a goblin at 1 Hit Point and Unconscious; without the wish it dies; a shot kills; first aid and healing wake it; an hour does | core test |
| E18 | The last foe spared: the fight is over, it pays in full, it can be searched and tied; `spare` on a bow is `cannot_spare` and spends nothing | conformance fixture |
| E19 | A scripted Narrator sets the wish once: the hero's next tapped melee attack carries it, a bow is refused once, and it is gone after the fight | table test, no model |
| E20 | In 5 live scenes where a hero says they stop a creature and don't want it dead, it is alive at the end in 5 | live run of one scene |
| E16 | Vera reads §7. Stas plays the Mill and says whether the purse, the torch and the blessing came back | a person |

## 14. Risks

- **The beat before a fight.** Up to three AI players' wakes and a check before the first blow, at a table whose Narrator is already slow. It is the part most likely to sink this. Cheapest test: E10, then E14 on the yard alone. If the time is too long, the table takes the AI players' preparations in one batch.
- **Harder fights.** W1 brings every foe to the party. The cellar's rats keep their mercy clause (`unless: any_party_bloodied`).
- **A wish misheard.** The Narrator may take "stop him" in the heat of a fight for mercy. The line L28 shows it at once, and the foe lies there: finishing it is one more blow. The other mistake can't be undone, so doubt goes to sparing.
- **A free half.** A fight with posted guards and no blow struck can end in a truce in round 2 and pay half for nothing. Question 3.
- **Less for a rout.** Today `fled` pays in full. X1 pays half for those who ran.
- **The other half in the Mill.** I don't know whether a format 1 pack can fight the same foes again after a truce: its Narrator has no `start_fight`, and I did not check `start_combat` on an encounter that has ended. If it cannot, X3 is out of reach there. PR 7 checks and says.

## 15. Questions for Stas, answered

Answered on 2026-12-29 in the thread: oil that takes fire sets its wearer burning, and surprise stays the 2024 rule, Disadvantage on Initiative. The six below were answered the same night with one «Ок»: each default stands.

1. **Beating a fire out while standing** (an action, Dexterity check DC 14, from A5E's alchemist's fire). It was told to you with the other two ways. I would leave it out: the SRD has its own rule for this, so it would be a second variant, for a choice a level 2 hero seldom meets. Default: not built. F4 and F5 are.
2. **A burning scripted foe drops and rolls at once** (F6). Default: yes. Otherwise fire is 1d4 a turn and nothing a player would retell.
3. **A challenge to pick 5.** The two rats struck nobody and nobody struck them. Half for them is pay for a fight that did not happen, and with W3 a fight against posted guards can end in a truce with no blow and pay half. Refinement: at a truce, a foe pays half only if it struck or was struck in that fight. Cost: one more thing for the XP line to explain; this run would pay 112 a hero, not 118. Default: your pick as given.
4. **Where the pick is silent.** A fight ended by `scenario` pays in full for the fallen and nothing for the standing. And the half is the table's reading of "defeated", as full for `fled` is today, not a variant rule under 0057. Default: both as stated.
5. **One preparation only when the party surprises the foes**, or before every fight the party is not surprised in? Default, on Zoya's advice: only when it surprises them. When the bows are already up, a free deed for each hero takes the threat out of the scene. The cost: a run declared in front of the enemy is a first turn, not a preparation.
6. **A failed noise check takes the surprise away even when a deed earned it.** Default: yes. The line before the choice shows the stake, and the Narrator says what earned the surprise and what lost it.

The Mill needs no answer: loot was out of the Demo Run's scope, which is closed (decision 0059), and 0174 records that the Mill gains taking. Zoya found nobody there who carries anything beyond what the party gave, and no creature that must hold a post.

## 16. Zoya's board check and Vera's read

> **Zoya Katz, board check, `wend`, with the draft among the files.**
>
> **Carried**
> - The knot on Snitt (Mill, Scene 4 to 6): `bound` names who tied him. Paid, and better than a rope read off a sheet.
> - Coin thrown to Gritch (Scene 5): `search` and `loot`. Paid.
> - The scratching in the chute (Scene 5): W1 brings the rats out to bite. Paid.
> - Snitt's fate, and `promised_snitt_his_freedom`: half. `left_behind` lasts one session, is no deed, and cannot tell "let go" from "left untied".
>
> **Threatened**
> - The scouted yard (`party_ambushes`) and the fed dog (`night_wolves`): a failed noise check takes back a surprise a deed earned. The table must hear why.
> - Odda's and Fenn's purses (`odda_falls`, `fenn_falls`): `search` may find nothing on a body whose card shows a purse.
>
> **No carrier**
> - How the party treated a goblin who yields on the ridge. `goblin_ambush` promises the valley will hear.
> - `killed_gritch`, or Gritch spared (MAP-13).
> - The Hollow King's name out of Scene 6 (Arachas).
> - `sent_the_dog_home` (MAP-81).
> - The torch that takes a hand (Scene 4), and the cellar lantern (Scene 5).
>
> **Opened by this design**
> - Osric's forty (Scene 6): `loot` reaches it if he falls, and nothing reads `killed_osric_hale`.
> - Water in the yard: the trough is full and puts out nothing.
>
> Fire and half experience pay no row. The page stays open: ten rows unpaid, three at risk.

She read the draft before these changes, all made on her notes: C5 no longer asks what is already decided and turns to whoever gave a promise; C6 tells a captive let go from one left untied; T2 leaves the caravan's owner to the road card; a deed not done in time becomes a first turn; the window opens only when the party surprises the foes; the lines call a goblin "him"; no Mill creature is posted. For PR 11 she also lists `prose/adventure.md` line 21, Scene 3 lines 26, 30, 33 and 37, Scene 2 line 20, Scene 5 lines 31 to 34, `npcs/snitt.md` lines 15 and 19, and `bible/examples.md` line 96.

**Vera, first read of §7** (the `vera` agent, only the lines). What she would do next, verbatim:

> "Next I would throw oil at Gritch, then hit him with the torch. I would tie Snitt up and take him along, because I wouldn't trust the rope."

She stumbled on the experience lines ("half of what?"). L11 sounded to her like "a schoolmistress with a watch", and L12 like "a slap on the wrist". Seventeen lines were rewritten on her notes, and L27 was added.

**Vera, second read,** a fresh reader on the rewritten lines, verbatim:

> "**1. What I understood** I am Bren, with a torch, a rope and goblins. Oil first, then fire. Before a fight each of us gets one quick thing. Afterwards I search the bodies and decide about Snitt. Next I would oil Gritch and strike, then tie Snitt."
>
> "**3. Where I became a passenger** L12. I raise my hand, everyone grabs weapons, and I wait. I would press whatever came next. I would not close the laptop."
>
> "**4. Where it got dull** Read twice: L11, L12, and L15-L17, which are bookkeeping. Smiled: "Bren's knots" / "Узлы Брена" and "Or fight on and burn.""
>
> "**5. Where I stopped believing** L12 "Strike now and the fight is on: everyone goes for their weapons": I pictured the blow landing while they were still reaching. L25 "Snitt stays here. Nobody tied him.": an untied captive, and he just sits there? I pictured him gone before the door closed."

L11 to L13, L15, L16, L25 and L27 were changed again after this read, on her wording, and she has not read them since. What the words can't fix is hers to say and Stas's to weigh: waiting for one's turn after raising a hand, and experience as a number at all.

