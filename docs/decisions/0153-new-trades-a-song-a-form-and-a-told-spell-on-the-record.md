# 0153. New trades: a song, a form and a told spell on the record

- **Status:** Accepted
- **Date:** 2026-12-24
- **Decided by:** Stas, `/lgtm` on table #905 (2026-12-24 17:11Z), which merged the design with its recommended answers; he answered the scope's §9 in the thread (16:39Z) and picked figures by look on a card (16:43Z)

## Context

New trades (`docs/scope/new-trades-scope.md`, Proposed) brings the SRD 5.2.1's twelve classes to level 4, Weapon Mastery, Wild Shape, the "after the roll" features and 72 to 74 spells, 29 of them told by the Narrator. Five choices in its design (`docs/design/new-trades-design.md` §5, §7, §15) have real alternatives. Facts checked on main 9192f4c and fork `master` 94782d6:

- Core's reaction offer already answers a roll before it is logged (Tactical Mind, Shield). Out of a fight the table asks nobody: protocol §4.3 declines Tactical Mind there. Most checks at this table are rolled out of a fight.
- The SRD lets a hero with Weapon Mastery pick its weapon kinds freely and change them on a Long Rest, and says "you can" of every property. Bren carries one kind of weapon, Torva one, Kit two.
- A narrated cast reaches the table as its `action` event and a save's roll; the Narrator tells it from the spell's name (ENG-55's Status). A narrated payload can carry no effect, so a spell that lasts an hour leaves nothing in state.
- Hunter's Lore and Divine Sense reveal a creature's type and immunities, which Rule 3 keeps out of every player view and out of free text. Narration is public text.
- Four of the eight new trades wait on Things' first core PR; each new trade owed 26 drawn figures under decision 0150; since Stas's card of 2026-12-24 16:43Z figures go by look (design rule H0), so the eight new trades need four new looks, 104 figures, and Paladin, Sorcerer and Warlock none.

## Options

### 1. A held Bardic Inspiration die out of a fight
- A. The engine rolls it on the holder's first failed D20 Test and logs it with that test (rule A4). Pro: the song works where most rolls happen; no new prompt, command or wire type; the bard's choice (whom, before what) stays whole and comes back in a roll that names her. Con: the holder cannot save the die for a later roll.
- B. Nothing out of a fight, as Tactical Mind today. Pro: no change. Con: the bard's level 1 feature works only in fights.
- C. A prompt out of a fight after a failed roll. Pro: the SRD's choice in full, and it would serve Tactical Mind and Cutting Words too. Con: a change to how every check is asked and to the stake written before the roll (decision 0083); its place is Stake before the roll, in the backlog.

### 2. Who chooses a weapon's mastery
- A. The kinds follow the weapons equipped, then carried, set at the build and at each Long Rest; the six properties that are always to the hero's good, and Cleave at the nearest fitting foe, apply without asking; Push is chosen before the swing as a form of the attack (rules M2, M3). Pro: no prompt at the build, the rest or the hit; the pregens need no new answer in their builds on the day of the pin; an AI player makes no extra call per hit. Con: nobody masters a weapon they do not carry, Cleave picks its own second target, and Push is chosen before the roll, not after.
- B. The SRD's free pick, asked at the build and at each Long Rest, and each property offered after the hit. Pro: the rule as written. Con: three kinds of prompt whose answer is nearly always the same; every pregen build changes with the pin; one more model call for each hit by an AI fighter.

### 3. A narrated spell on the record
- A. The `action` event carries the spell's own short text, and a narrated spell that lasts leaves a named effect with no rule until it ends (rules N1 to N3). Pro: the Narrator is given the words it must keep to, Dina can check a telling against them, the seat has a line when the Narrator fails, and state says who is disguised three scenes later. Con: one small core PR and one optional field.
- B. As today: the name and the roll. Pro: no change. Con: the model invents what 29 spells do, and their duration is remembered only in a prompt.

### 4. What a feature reveals about another creature
- A. The engine resolves it and writes it on the knower's own sheet (`Sheet.revealed`), an owner-and-DM view; no observed view gains a field. Others learn it only if that hero says it. Pro: Rule 3 holds by structure; the visibility scan can check it. Con: one optional field; the Narrator may not say it for the hero.
- B. Narrated, as the count of 2026-12-11 tagged them. Pro: no wire change. Con: stat-block data in public free text, against Rule 3.
- C. Both features dropped with a note. Pro: nothing to build. Con: a Hunter's and a Paladin's level 3 are a line nothing reads.

### 5. When a new trade is offered
- A. When its own parts are at the content lock: its template and its look's figures (rule H0), its lines, prompt part, Russian name and seat in the party table (rule H1). The first four open before the last four. Pro: no trade waits on another's art or on Things; a missing figure hides one trade and fails nothing. Con: for a while the book offers eight trades, not twelve.
- B. All eight in one PR after everything lands. Pro: one moment. Con: eight trades wait on all 104 new figures and on Things' first core PR.

## Decision

Proposed: 1A, 2A, 3A, 4A, 5A (design §15 questions 2 to 7).

## Consequences

The contract gains additive fields and two events (design §7); nothing breaks within v1. Core gains two seeds under `core/tests/data/`, a narrated payload that may leave a named effect, and a mastery rule with no prompt. `docs/PROGRESS.md` notes each narrowing of the SRD: kinds follow the weapons, Cleave's target, Push before the roll, the die out of a fight. Cutting Words and Tactical Mind stay declined out of a fight until option 1C has a home. The arrivals book reads its trades from the templates present.

## Revisit when

A trace shows a player who wanted to keep a die, to master a weapon not in hand, or to cleave another foe; or Stake before the roll leaves the backlog (then 1C is designed with it); or a narrated spell is told beyond its words twice in one run (then it becomes data or is held).

## Sources

`docs/design/new-trades-design.md` §2, §4, §5, §7, §15; `docs/scope/new-trades-scope.md` §9, §10; `contract/protocol.md` §4.3; `tasks/own-hero/ENG-55.md`; the pull request that brings them.
