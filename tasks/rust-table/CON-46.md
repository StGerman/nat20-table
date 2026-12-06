---
type: Task
id: CON-46
title: "B0: the TS table records every Responses call, and one all-AI Mill is recorded as the baseline"
pri: P1
dest: Ours
size: M
state: partial
area: "8. Agents, game loop, interface (all new)"
---

A run can be replayed with no model only if every request body and every streamed answer is kept. Today the fake server (`game/test/responses-events.ts`) serves scripted answers only. Done: a `--record <dir>` option on the play commands writes each Responses request and its SSE answer, in call order, under the run; the fake server serves a recorded run back; one all-AI full *Silent Mill* on TS main on `DirectTransport`, recorded on Stas's Mac by Remote Control, is the port's baseline and its replay fixture (exit rows 1 and 4). Recordings carry no token. A recording is a run record and stays out of the repo (copies under the project's runs folder); the test fixture cut from it is one scene, scripted to stay small.

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B0), decision 0118. Price: about 400 lines of TS, 1 thread-day, 0.2 h review; the run takes one evening on Stas's Mac and about 15 to 25% of a Plus five-hour window.

2026-12-06: the recorder (`--record-calls`, `game/src/agents/responses/record.ts`: `RecordingTransport`, `readRecording`, `recordedAnswers` for `FakeTransport`), with a test. Left: the baseline run on Stas's Mac and the one-scene fixture cut from it.

2026-12-06: `--replay-calls <responses.jsonl>` plays a run again with no model (`ReplayTransport`): each call gets the recorded answer to the same body, so calls the table makes side by side may come in another order; a call the recorded run cut waits until the table cuts it again; the replay stops the run when it goes another way or past the recording's end. With `--record-calls` on top, a replay of one scene writes that scene's calls: the fixture's cut.
