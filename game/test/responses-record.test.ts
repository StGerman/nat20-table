// CON-46: a run's model calls are recorded and served back with no model (decision 0118, design §7.2).
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { readRecording, RecordingTransport, ReplayTransport, requestKey, type RecordedCall } from "../src/agents/responses/record.ts";
import { FakeTransport, RESTART, type ResponsesTransport } from "../src/agents/responses/transport.ts";

async function drain(transport: ResponsesTransport, body: object, signal = new AbortController().signal): Promise<{ events: Array<string | typeof RESTART>; status: number }> {
  const call = transport.post(body, signal);
  const events: Array<string | typeof RESTART> = [];
  for await (const event of call.events) events.push(event);
  return { events, status: (await call.done).status };
}

test("every call is recorded with its body and its last attempt", async () => {
  const dir = mkdtempSync(path.join(tmpdir(), "record-"));
  try {
    const file = path.join(dir, "run", "responses.jsonl");
    const live = new FakeTransport((_body, n) =>
      n === 1 ? { events: ["a1", RESTART, "b1", "b2"] } : { events: ["c1"], status: 429, code: "usage_limit_reached" },
    );
    const recording = new RecordingTransport(live, () => file);
    const body = { model: "gpt-6.1-terra", input: [{ role: "user", content: "Где мельник?" }] };
    assert.deepEqual(await drain(recording, body), { events: ["a1", RESTART, "b1", "b2"], status: 200 });
    body.input.push({ role: "user", content: "later" });
    assert.deepEqual(await drain(recording, { model: "gpt-6.1-terra", input: [] }), { events: ["c1"], status: 429 });

    const calls = readRecording(file);
    assert.equal(calls.length, 2);
    writeFileSync(`${file}.gz`, gzipSync(readFileSync(file)));
    assert.deepEqual(readRecording(`${file}.gz`), calls);
    assert.deepEqual(calls[0], { n: 1, body: { model: "gpt-6.1-terra", input: [{ role: "user", content: "Где мельник?" }] }, events: ["b1", "b2"], restarts: 1, end: { status: 200 } });
    assert.deepEqual(calls[1]!.end, { status: 429, code: "usage_limit_reached" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

const call = (n: number, body: Record<string, unknown>, events: string[], more: Partial<RecordedCall> = {}): RecordedCall => ({ n, body, events, restarts: 0, end: { status: 200 }, ...more });

test("a replay answers each call by its body, in whatever order the calls come, and keeps a limit's end whole", async () => {
  const stops: string[] = [];
  const end = { status: 429, code: "usage_limit_reached", message: "limit", resetsAt: 1765000000 };
  const replay = new ReplayTransport(
    [call(1, { who: "dm", input: [1] }, ["d1"]), call(2, { input: [1], who: "rook" }, ["r1", "r2"]), call(3, { who: "dm", input: [1] }, ["d2"], { end })],
    { onStop: (why) => stops.push(why) },
  );
  assert.equal(requestKey({ a: 1, b: [{ c: 2, d: 3 }] }), requestKey({ b: [{ d: 3, c: 2 }], a: 1 }));
  assert.deepEqual(await drain(replay, { who: "rook", input: [1] }), { events: ["r1", "r2"], status: 200 });
  assert.deepEqual(await drain(replay, { who: "dm", input: [1] }), { events: ["d1"], status: 200 });
  // The same body again (a retry): the next recorded call with it.
  const limited = replay.post({ input: [1], who: "dm" }, new AbortController().signal);
  for await (const _ of limited.events) void _;
  assert.deepEqual(await limited.done, end);
  // Past the recording's end, the replay stops the run.
  assert.deepEqual(await drain(replay, { who: "dm", input: [1, 2] }), { events: [], status: 400 });
  assert.deepEqual(stops, ["call 4: the recording ends here"]);
  assert.deepEqual(replay.report(), { answered: 3, cut: 0, unrecorded: 0, unused: 0, stopped: "call 4: the recording ends here" });
});

test("a call the recorded run cut, or one an older recorder never wrote, waits for the table to cut it again", async () => {
  const stops: string[] = [];
  // Call 2 is a gap: an older recorder wrote no aborted call.
  const replay = new ReplayTransport([call(1, { who: "rook" }, ["half"], { aborted: true, end: { status: 0, code: "aborted" } }), call(3, { who: "dm" }, ["d1"])], {
    onStop: (why) => stops.push(why),
  });
  // Recorded as aborted: streams what it streamed, then waits until the table cuts it.
  const cut = new AbortController();
  const rook = replay.post({ who: "rook" }, cut.signal);
  const seen: string[] = [];
  const reading = (async () => {
    for await (const event of rook.events) if (typeof event === "string") seen.push(event);
  })();
  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.deepEqual(seen, ["half"]);
  cut.abort();
  await reading;
  assert.deepEqual(await rook.done, { status: 0, code: "aborted" });
  // Matches nothing, and the recording has one gap: held the same way.
  const lost = new AbortController();
  const missing = replay.post({ who: "pip" }, lost.signal);
  lost.abort();
  for await (const _ of missing.events) void _;
  assert.deepEqual(stops, []);
  // No gap left: the run went another way, and the replay stops it at once.
  assert.deepEqual(await drain(replay, { who: "nobody" }), { events: [], status: 400 });
  assert.deepEqual(stops, ["call 3 matches no recorded call: the run went another way"]);
  assert.deepEqual(await drain(replay, { who: "dm" }), { events: [], status: 400 });
  assert.deepEqual(replay.report(), { answered: 0, cut: 1, unrecorded: 1, unused: 1, stopped: stops[0] });
});

test("a gap is taken even after the last recorded call was answered: the cut call can come last", async () => {
  const stops: string[] = [];
  // Call 1 was aborted and an older recorder never wrote it; call 2 came back.
  const replay = new ReplayTransport([call(2, { who: "maren" }, ["m1"])], { onStop: (why) => stops.push(why) });
  assert.deepEqual(await drain(replay, { who: "maren" }), { events: ["m1"], status: 200 });
  const cut = new AbortController();
  const torva = replay.post({ who: "torva" }, cut.signal);
  cut.abort();
  for await (const _ of torva.events) void _;
  assert.deepEqual(await torva.done, { status: 0, code: "aborted" });
  assert.deepEqual(stops, []);
  // No gap left: past the recording's end.
  await drain(replay, { who: "dm" });
  assert.deepEqual(stops, ["call 3: the recording ends here"]);
  assert.deepEqual(replay.report(), { answered: 1, cut: 0, unrecorded: 1, unused: 0, stopped: stops[0] });
});

/** A transport whose `done` settles before its queued payloads are read, as the relay's can. */
function settlesEarly(events: string[]): ResponsesTransport {
  return {
    post: () => {
      async function* queued(): AsyncGenerator<string> {
        for (const event of events) {
          await new Promise((resolve) => setTimeout(resolve, 1));
          yield event;
        }
      }
      return { events: queued(), done: Promise.resolve({ status: 200 }) };
    },
  };
}

/** A transport that throws the abort reason and never settles `done`, as `DirectTransport` does. */
function throwsOnAbort(first: string): ResponsesTransport {
  return {
    post: (_body, signal) => {
      async function* stream(): AsyncGenerator<string> {
        yield first;
        await new Promise((resolve) => setTimeout(resolve, 5));
        if (signal.aborted) throw signal.reason;
        yield "never";
      }
      return { events: stream(), done: new Promise(() => undefined) };
    },
  };
}

test("a call is written after its last queued payload, even when done settled first", async () => {
  const dir = mkdtempSync(path.join(tmpdir(), "record-"));
  try {
    const file = path.join(dir, "responses.jsonl");
    const recording = new RecordingTransport(settlesEarly(["e1", "e2", "e3"]), () => file);
    assert.deepEqual((await drain(recording, { n: 1 })).events, ["e1", "e2", "e3"]);
    assert.deepEqual(readRecording(file)[0]!.events, ["e1", "e2", "e3"]);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("an aborted call is written at once, and the abort still reaches the reader", async () => {
  const dir = mkdtempSync(path.join(tmpdir(), "record-"));
  try {
    const file = path.join(dir, "responses.jsonl");
    const recording = new RecordingTransport(throwsOnAbort("half"), () => file);
    const controller = new AbortController();
    const call = recording.post({ n: 1 }, controller.signal);
    const seen: Array<string | typeof RESTART> = [];
    controller.abort(new Error("turn timed out"));
    await assert.rejects(async () => {
      for await (const event of call.events) seen.push(event);
    }, /turn timed out/);
    assert.deepEqual(seen, ["half"]);
    const [aborted] = readRecording(file);
    assert.deepEqual(aborted, { n: 1, body: { n: 1 }, events: ["half"], restarts: 0, aborted: true, end: { status: 0, code: "aborted" } });

  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
