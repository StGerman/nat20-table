---
type: Task
id: MON-25
title: "Monster policy uses its block's own condition and Recharge actions (rule T1)"
pri: P1
dest: Ours
size: M
state: done
area: "3. Monsters (E2, E3)"
---

The server's `scripted_action` (MON-6) knows a weapon attack and Nimble Escape only, so 7 of the 20 rule-bound monsters and every Recharge action would never lay their condition at a table (design §2 item 1).

Done (design §5 T1): rule T1 as design §5 words it: per turn at most one action and one bonus action, each the first its block lists (actions, then bonus actions) that lays a §5 condition or carries Recharge, that the engine offers, and that has a fitting hostile in range; for a condition action a fitting hostile is not already under it, not held by this monster and not immune by its block (read server-side through the adapter); a Recharge action that lays no condition needs only a hostile in range; an area is aimed at the nearest fitting hostile; then attack with what the engine still offers; the policy counts no attacks and rolls nothing. Seeded fights as tests: a Constrictor Snake holds a hero; a Lion roars once, then rends a hero already Frightened; a Lion does not roar at a party-side block immune to Frightened; the Mill's and the road's fights play as before (Zoya's ask). Changes no request or response, and the PR says so (Rule 1).

Lowest layer (decision 0080): a test with no model (table): seeded fights; exit row 6.

## Status

done (2026-12-14, branch `table/srd-bestiary-mon-25-policy`, on main d2f7741 with core pin 5972772). Rule T1 is `Game::block_action` in `crates/nat20-api-server/src/adapter/game.rs`, called first in `scripted_action`: it walks the spawned block's `actions` (from `MonstersRegistry`, the scene file's stat block id now kept on each scene creature), the action-cost ones first and then the bonus-action ones, takes at most one of each a turn, and only one that lays Grappled, Frightened or Charmed or has a `recharge_X` cooldown, that the engine offers, and that has a fitting hostile already in range (the engine's own `action_usable_on_targets`, nearest first, an area aimed at the hostile's feet). A fitting hostile for a condition action is not under that condition, not held by this monster (`conditions::held_by`, the Grappled applier) and not immune by its block (`systems::effects::is_immune`), all read in the adapter, never through a view. Then the old policy attacks with what the engine still offers; nothing counts attacks or rolls. Seeded fights (adapter tests, scenes `snake_coil`, `lion_den`, `lion_knight`): a Constrictor Snake constricts once a turn until it holds Bren, then bites him; a Lion roars once at Bren, then rends him once he is Frightened; a Lion never roars at a party-side Knight (immune to Frightened) and rends it. Existing fights and fixtures unchanged. No request or response changes (Rule 1). Notes: in the pinned core no block yet has a Recharge action that aims at a creature (the Blink Dog's Teleport is aimed at a free point, so the policy never finds a hostile to aim it at, and the DM drives it in `blink_glade`); Hell Hound and Winter Wolf are not in the pin, so no breath test. A self-targeted Recharge action is skipped until a block brings one. The 24-hour immunity to one source (the Mummy's glare) is not recorded, as the design allows.

Filed 2026-12-12 from `docs/design/srd-bestiary-design.md` §12 PR 24, on main 9a53d9e (table #722: scope, design and decision 0132, merged after Stas's `/lgtm` 2026-12-12 18:01Z). Its "Stas's answers (2026-12-12)" section wins over the body. Priority P1: SRD tier 1 (KR B9) is needed for v1.0 (Stas, 2026-12-11 20:42Z). Waits on: CON-71. Size: Yan's, from the design's list; the design gives none.
