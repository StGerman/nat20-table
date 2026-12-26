---
type: Task
id: CON-98
title: "The agent runtime on the iPhone"
pri: P1
dest: Ours
size: L
state: partial
area: "8. Agents, game loop, interface (all new)"
---

Done: `docs/design/agents-on-device-design.md` §1, §3, §7 and §9 step 4, in this repo and StGerman/nat20-app: the agent runtime split out of the table into its own crate (rig `AgentRun` per agent, briefings rendered from the pack, the model called with the player's ChatGPT sign-in), built for iOS through swift-bridge after a spike on cancellation, concurrent agents and memory ownership (UniFFI if the spike fails); the run's checkpoint kept on the phone across a killed app; full replay records (each model request and response) only for Stas's and developers' games or a stranger's opt-in, with every `Resume` and `SceneReset` logged at its place.

## Status

partial, 2026-12-26: the crate is `crates/nat20-runtime`: an agent's session and turns, the Responses wire, retries, usage records and the trait a transport implements. It names no engine, no table and no HTTP client, and it type-checks for `aarch64-apple-ios`. The table runs its agents on it and keeps the transports only a table has (relay, developer's sign-in, recording and replay). `AgentRuntime` keeps one table's agents on a device: their sessions, the briefings from the templates, calls sent again after a lost connection. It opens every agent from the pack it fetched (CON-97). `crates/nat20-phone` is what the app links: one table reached over iroh, its seat, its pictures and its agents, behind swift-bridge, with the Swift glue generated into `generated/phone/`. The agents' model calls come to the app over the relay wire inside the phone, so no sign-in enters Rust. `phone-lib.yml` builds it on a Mac for the iPhone, its simulator and the Mac and releases it as `phone-<commit>`, which nat20-app pins by checksum. The app plays on it since app #132, and the first game on an iPhone went through to its end on 2026-12-26. An agent's last turn is kept in a file of the app's own as it stands between two steps (`crates/nat20-runtime/src/shelf.rs`), so after the system took the app away the runs go on, and each call is sent again under its own number. Left: the app gives the library the folder, the replay records.

The bridge spike, 2026-12-26, on Linux with Swift 6.2 and swift-bridge 0.1.59: passed. Four agents at once made 4,200 calls with 40 KB bodies, all whole, memory flat, the address sanitizer clean. An `async fn` across the bridge can't be cancelled (it ran 1.9 s past the cancel), so the bridge has plain calls and callbacks only. A Swift program then opened *The Silent Mill* at a real table through `nat20-phone` and went to the background and back 450 times with memory flat. UniFFI was not needed.

Written 2026-12-15 from `docs/design/agents-on-device-design.md`, decision 0140 (accepted by Stas, 2026-12-14). Builds on CON-96 and CON-97.

Note 2026-12-17: the phone's iroh endpoint lives in this crate (decision 0142, CON-102).
