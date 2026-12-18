---
type: Task
id: CON-98
title: "The agent runtime on the iPhone"
pri: P1
dest: Ours
size: L
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §1, §3, §7 and §9 step 4, in this repo and StGerman/nat20-app: the agent runtime split out of the table into its own crate (rig `AgentRun` per agent, briefings rendered from the pack, the model called with the player's ChatGPT sign-in), built for iOS through swift-bridge after a spike on cancellation, concurrent agents and memory ownership (UniFFI if the spike fails); the run's checkpoint kept on the phone across a killed app; full replay records (each model request and response) only for Stas's and developers' games or a stranger's opt-in, with every `Resume` and `SceneReset` logged at its place.

## Status

todo. Written 2026-12-15 from `docs/design/agents-on-device-design.md`, decision 0140 (accepted by Stas, 2026-12-14). Builds on CON-96 and CON-97.

Note 2026-12-17: the phone's iroh endpoint lives in this crate (decision 0142, CON-102).
