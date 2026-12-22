# 0151. A trickster paladin: an SRD Paladin whose oath is held to its own words

- **Status:** Proposed
- **Date:** 2026-12-22
- **Decided by:** Proposed by the thread on Stas's ask (ideas chat, 2026-12-22: «Может ли быть паладин трикстер? Для The Mill. Готовый персонаж + правило для мастера»). Stas decides, by `/lgtm` on the PR that carries `docs/design/trickster-paladin-design.md`.

## Context

Stas asked for a trickster paladin for The Silent Mill: a ready character and a rule for the Narrator. Facts checked in SRD 5.2.1: a Paladin chooses the subclass at level 3, so a level 2 Paladin has sworn no named oath; the one SRD subclass is the Oath of Devotion, whose first tenet is "Let your word be your promise"; the Paladin's skill list has no Deception, which a Human's *Skillful* gives; the sidebar "Breaking Your Oath" asks for absolution, not lost powers. Subclasses are out of the Demo Run's scope. The fork has no Paladin class.

## Options

### A. Own oath at level 2, held to its words (recommended)
- Pro: all SRD; the oath is our text on the card; a lie and a promise stay apart, as the Narrator's memory already keeps them; the joke fits the game's name.
- Con: needs the Paladin's first two levels in core, and an `oath` line on the card read into the Narrator's party line.

### B. Oath of the Ancients, as the ideas chat sketched
- Pro: a known oath that does not frown on mischief.
- Con: not in SRD 5.2.1 (Rule 7); a subclass, out of scope.

### C. A homebrew oath subclass in our overlay
- Pro: tenets made for a trickster.
- Con: a subclass (out of scope); new rules to build and test in core for one character.

### D. A trickster in another class, paladin in name only
- Pro: no core work (a Fighter or Cleric reskinned).
- Con: not what Stas asked; "paladin" on the card would be a costume the engine does not know.

## Decision

Proposed: A. Kit, a Human Paladin at level 2 whose oath is "I keep every word I give". The Narrator holds a character to the words they swore, never to what their calling is supposed to be; a broken word is answered by those it was given to and those who heard it, never by a companion for them, never as the character's feelings. The trick sentence of the rule can land before Kit; the oath sentences land with him.

## When to revisit

When the New trades milestone brings the Paladin's level 3 and the Oath of Devotion, or a second character carries an oath line.
