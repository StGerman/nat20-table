---
type: Task
id: CON-89
title: "The description and the entry: two lines from the model, the third from the arms, saved as `look` (own hero, design §7 E15)"
pri: P1
dest: Ours
size: S
state: done
area: "8. Agents, game loop, interface (all new)"
---

Design §4.6 and §7 E15: the description's two lines come from the clerk, the third ("Carries") is written by code from the chosen arms set; the player's own words stand in place; the entry is saved as `look` in `characters/<id>/` and read by the Narrator and the companions; its lines shown on the book page (CON-88).

Done: exit row 4's parts on the entry (a struck observation is absent from `look`; the species word and the carried line cannot be changed by own words) and row 10's "Carries" line equals the inventory. Lowest layer: a test with no model (table).

## Status

done 2026-12-27. The entry, its strike and the fixed words were already in the visit (CON-90), the hero's folder keeps it as `look` (CON-92's `made_hero::save_made`) and the party's book hands it to the Narrator and the companions (`hero_at_the_mill`). What this row added is the carried line:

- The clerk chooses the hero's arms with the description: his `describe` tool takes `arms`, one of the trade's sets, which his message lists (`agents/clerk.rs`, `prompts/clerk.md`). A set the trade does not have, or none, takes the trade's first, as the clerk with no model does.
- Code writes the line from that set (`Visit::describe`, `arrivals::arms_of`): each thing once, by the name the seat calls it (`things/lines.json`) in small letters; more than one of a thing in the book's own words for that count (`carries_counted` in `arrivals/lines.json`: four handaxes, four javelins, two daggers), else the name with the count after it; empty hands are "Carries: nothing." / «При себе: ничего.».
- The build takes the same set whatever it names (`Visit::made`), and its message no longer offers arms, so the line is the inventory.
- Reopening the species, the trade or the description takes the arms out with it.

Tests with no model, `crates/nat20-table/tests/arrivals_visit.rs`: `the_carried_line_is_the_inventory_for_every_trade_and_set_of_arms` (every trade the content builds, every set, both languages: the line names the set and nothing else, and the fitted hero carries it, against a build that names another set or one the trade lacks), `own_words_cannot_change_the_species_word_or_what_is_carried`, `a_struck_observation_is_absent_from_the_entry`, `a_new_trade_takes_the_arms_out_with_the_description`, `a_count_with_no_line_of_its_own_follows_the_name`; and `arrivals_clerk.rs` for the model's clerk.

Left open, Vera's read of the line (in the PR): "Carries: leather armor" reads to her as armour held in the arms, and the archer's five things as a stock list. Both are the line's wording in design §4.6, so they wait for Stas; no row.
