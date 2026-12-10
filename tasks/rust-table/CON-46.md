---
type: Task
id: CON-46
title: "B0: the TS table records every Responses call, and one all-AI Mill is recorded as the baseline"
pri: P1
dest: Ours
size: M
state: done
area: "8. Agents, game loop, interface (all new)"
---

A run can be replayed with no model only if every request body and every streamed answer is kept. Today the fake server (`game/test/responses-events.ts`) serves scripted answers only. Done: a `--record <dir>` option on the play commands writes each Responses request and its SSE answer, in call order, under the run; the fake server serves a recorded run back; one all-AI full *Silent Mill* on TS main on `DirectTransport`, recorded on Stas's Mac by Remote Control, is the port's baseline and its replay fixture (exit rows 1 and 4). Recordings carry no token. A recording is a run record and stays out of the repo (copies under the project's runs folder); the test fixture cut from it is one scene, scripted to stay small.

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B0), decision 0118. Price: about 400 lines of TS, 1 thread-day, 0.2 h review; the run takes one evening on Stas's Mac and about 15 to 25% of a Plus five-hour window.

2026-12-06: the recorder (`--record-calls`, `game/src/agents/responses/record.ts`: `RecordingTransport`, `readRecording`, `recordedAnswers` for `FakeTransport`), with a test. Left: the baseline run on Stas's Mac and the one-scene fixture cut from it.

2026-12-06: `--replay-calls <responses.jsonl>` plays a run again with no model (`ReplayTransport`): each call gets the recorded answer to the same body, so calls the table makes side by side may come in another order; a call the recorded run cut waits until the table cuts it again; the replay stops the run when it goes another way or past the recording's end. With `--record-calls` on top, a replay of one scene writes that scene's calls: the fixture's cut.

2026-12-07: done. The baseline is nat20-runs `runs/full-2026-12-06T23-39-11-351Z` (build c477e13, the recorder's branch with main's game code; seed 1787139730; profile unattended): PASS, 6 of 6 scenes in 19.9 min, 126 rolls all cited, 603 calls; its `responses.jsonl` (128 MB) is there as `responses.jsonl.gz` (36 MB, under GitHub's 100 MB limit), which `--replay-calls` reads as it is. Replayed with no model on Stas's Mac and on Linux: the same 6 scenes in 0.1 min, the transcript equal line for line (time dropped), the session log equal byte for byte; the engine log differs only in two read-only calls side by side that swapped places. A replay of scene 1 alone (`--scenes s1_village_green`) answers 101 calls and stops before s2. No fixture in the repository (Stas's card, 2026-12-07 20:45Z: the fixture comes with CON-54's harness): a call finds its answer by its body, so every edit of a prompt, of s1 or of a tool's description (about two a day since 2026-11-20) would break a CI test until a new model run on the Mac; CON-54's harness records its scene fixtures on the code of its day.
