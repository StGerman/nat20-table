# 0188. Command takes a word of the caster's own

- **Status:** Proposed
- **Date:** 2027-01-02
- **Decided by:** not yet. Stas asked in the project chat, 2027-01-02: «и заодно расширяем приказ как заклинание для остальных?». No detail is accepted. Drafted by Lev Neiman with `docs/design/summons-order-in-words-design.md` 19.8.

## Context

SRD 5.2.1 gives Command five words: Approach, Drop, Flee, Grovel, Halt. Core has them as five effects, each a one-turn hold with one save at the word (decision 0157; protocol §4.22). Rule 7 makes 2024 the ruleset, and 2014 data only fills gaps.

SRD 5.1 (CC-BY-4.0) let the caster issue another command: the GM decides how the target behaves, the spell ends if the target cannot follow it, and it does nothing if the command is directly harmful to the target. In its words: "You might issue a command other than one described here. If you do so, the GM determines how the target behaves. If the target can't follow your command, the spell ends."

So an own word is a house rule on top of 2024, with 5.1 as its precedent. It is its own record because it is a different rulebook question from 0187, it changes decision 0157's mechanism and not 0183's, and its details are open.

Facts checked on main 2e0a9b34 and fork `master` ca626936:

- Suggestion already holds a creature by words, with `movement: free` and `own_sheet: no_attacks`. Words are kept only on a hold that lasts from turn to turn (`set_words`).
- A hero under Command is followed by the table with no model call (`follow_word`). A scripted creature under a hold resists, does what core finds in its order, or stands still.
- Core refuses an ability check to a compelled body.
- A foe is scripted, and the policy picks its spells. Nothing lets a foe invent a word.

## Options

### A. Five words only (as landed)
- Pro: the 2024 text; nothing to build.
- Con: «Открой!» to a jailer is impossible, though the table now trusts the Narrator with more.

### B. An own word: one word, the save first, one turn, no attack, judged on the target's turn (proposed)
The Narrator plays the target's turn through `drive`, by the word. The body walks freely and does what is free and harmless. A word that cannot be followed, or would plainly harm the one who hears it, ends the spell on that turn; the slot stays spent.
- Pro: one more variant and one more effect in registry data; the played turn is 0187's.
- Pro: never stronger than Halt with a walk, so the five stay the safe choice and the own word is the risky one.
- Con: a house rule over SRD 5.2.1. A Narrator wake and its telling for each target that fails.
- Con: what the word made true (a gate opened) is told, and the engine does not hold it.

### C. An own word with the body's whole sheet
- Pro: «Убей!» works.
- Con: it becomes the one correct word at level 1, and the five die.

### D. An own word judged at the cast, with nothing spent when it is refused
- Pro: the player never loses a slot to a bad word.
- Con: a Narrator wake at every such cast, an AI player's too. An own word is then free to try, so it is tried every time.

## Decision

B is proposed. It waits for Stas's answers to questions 3 to 5 of the design's 19.17.

## Consequences

- Core: a sixth variant and its effect; words on a one-turn hold (design rules W1 to W5).
- The table: a one-turn hold that has a word is played by the Narrator; the five are followed as today (W6).
- A foe speaks only the five, so a hero's turn under a foe's Command is unchanged.
- Two pieces, 3 PRs with the pin, after the Summons row that builds the played turn. Recommended home: Trust the Narrator.
- A named person who fails the save remembers it: the deed `commanded_<npc>`, by the caster, for the five words too (W7, Zoya's condition). Its first reader is Wend's quarantine clerk.
- Out of a fight the Narrator tells at once what the word brings (W8).

## Revisit when

- A run shows own words let go more often than obeyed, or the five no longer chosen.
- A pack wants a foe to speak an own word.

## Sources

- `docs/design/summons-order-in-words-design.md` 19.8 to 19.13, 19.17.
- Decisions 0157, 0182, 0187; `docs/design/the-godmother-system-design.md` §7.3; protocol §4.22.
- Fork: `core/src/systems/compelled.rs`, `assets/registries/spells/command.json`, `assets/registries/effects/spell/suggestion.json`.
- SRD 5.2.1 (CC-BY-4.0), Command; SRD 5.1 (CC-BY-4.0), Command, as precedent.
