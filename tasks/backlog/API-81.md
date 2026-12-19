---
type: Task
id: API-81
title: "Items on the ground: drop, place and pick up"
pri: P2
dest: Ours
size: M
state: partial
area: "1. API contract and server (E1 follow-ups)"
---

Items on the ground at the table, on core #161's world items (upstream's `WorldItem`, `pick_up`). Stas picked option B on 2026-12-18 (plan `engine/upstream/mill-world-items-plan-2026-12-18.md` in the project files): the Narrator drops, places and picks up items, and the human gets a "Pick up" move in the fight dock.

Status: the engine wire's `drop`, `place_item` and `pick_up` (out of combat), the three events and `ground_items` in the state are in (protocol §4.19, contract 1.0.0-dev.88), and so are the Narrator's tools `drop`, `place_item` and `pick_up`. Owed: the `pick_up` option in a fight (`legal_actions` with an item as its target) and the seat wire's move; the Fine Print app's move line, checked against the canvas. A lit torch, lamp or lantern dropped on the ground goes out today (core's `put_out_lights`); one that keeps burning there needs core to carry the light onto the world item (Copilot on table #854). The Mill's scenes that use it (Snitt's blade, the rope on the post) are their own task.
