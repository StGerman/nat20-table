# 0143. The hero's face is drawn on our image key, not the player's ChatGPT plan

- **Status:** Accepted
- **Date:** 2026-12-17
- **Decided by:** Stas (thread "Spike portrait generation for own hero", decision card, 2026-12-17 22:04Z), after the spike below. Changes the drawing route of [0119](0119-your-own-hero-and-a-prologue.md)'s design, `docs/design/creation-and-prologue-design.md` §4.6 and E16.

## Context

§4.6 meant the boy's two drawings to come from the image model of the player's OpenAI subscription, through the sign-in the table already uses. The spike of 2026-12-17 tried that token on Stas's Mac (`NAT20_CHATGPT_TOKEN_FILE`): the Responses call with the `image_generation` tool got 400 `subscription_sharing_unsupported_capability` ("The tool 'image_generation' is not supported. Remove it or use an API key instead"), and `/v1/images/edits` got 401 `hardened_oauth_rule_missing`. The same spike drew four entries (halfling, goblin, kobold, satyr; a harder and a kinder sheet each) on Seedream 5.5 with three of our drawn faces as style references and a prompt built by code from the entry: the drawn style held on all four, about 30 s and $0.03 a sheet. Faults seen: the references leak (a face's nose, a shield, a headcloth), and a holy symbol came out a real-world cross.

## Options

### A. Seedream 5.5 on our fal key, drawn by the table server
- Pro: the face follows the player's own entry; the player does nothing; style shown on four peoples; about $0.06 a hero.
- Con: we pay per hero and hold a key on the server; the references' leak needs a fix before it ships.

### B. The player's own OpenAI API key
- Pro: costs us nothing.
- Con: a key and a developer console: Vera stops there.

### C. Ready drawn faces by people and he / she
- Pro: no cost per game, no key at the table.
- Con: the face is not drawn from the entry, which §4.6 is built on.

### D. Park it; the trade's outline stays
- Pro: nothing to build.
- Con: the gate scene of stop 2 never plays.

## Decision

A. The table server draws the two sheets on our fal key from the entry, in the background of the visit; the outline stays when a sheet is not ready or was refused, as §4.6 already says.

## Consequences

- CON-91 is rewritten for this route; its spike half is done. It stays P2 in the backlog.
- The key lives with the table server (the local Mac now, the cloud host later), never in the app or a run record.
- Before it ships: a reference set that does not leak (Seedream copies faces and items from its references), "a plain round tin disc" for a holy symbol (gods unnamed), and a bench on the thirteen peoples.

## Revisit when

OpenAI lets a ChatGPT sign-in make images, or the cost per hero passes about $0.25.

## Sources

Spike files and log: project files `assets/generations/own-hero-face-v1/` (README.md, seedream-sheet.jpg), not in the repo.
