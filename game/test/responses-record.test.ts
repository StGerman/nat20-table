// CON-46: a run's model calls are recorded and served back with no model (decision 0118, design §7.2).
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { readRecording, recordedAnswers, RecordingTransport } from "../src/agents/responses/record.ts";
import { FakeTransport, RESTART, type ResponsesTransport } from "../src/agents/responses/transport.ts";

async function drain(transport: ResponsesTransport, body: object): Promise<{ events: Array<string | typeof RESTART>; status: number }> {
  const call = transport.post(body, new AbortController().signal);
  const events: Array<string | typeof RESTART> = [];
  for await (const event of call.events) events.push(event);
  return { events, status: (await call.done).status };
}

test("every call is recorded with its body and its last attempt, and served back in order", async () => {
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
    assert.deepEqual(calls[0], { n: 1, body: { model: "gpt-6.1-terra", input: [{ role: "user", content: "Где мельник?" }] }, events: ["b1", "b2"], restarts: 1, end: { status: 200 } });
    assert.deepEqual(calls[1]!.end, { status: 429, code: "usage_limit_reached" });

    const replay = new FakeTransport(recordedAnswers(calls));
    assert.deepEqual(await drain(replay, {}), { events: ["b1", "b2"], status: 200 });
    assert.deepEqual(await drain(replay, {}), { events: ["c1"], status: 429 });
    assert.deepEqual(await drain(replay, {}), { events: [], status: 0 });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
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

test("an aborted call is written at once, the abort still reaches the reader, and replay keeps the numbers", async () => {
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

    // A recording with a gap (call 2 never written) and a limit with its reset time, served by number.
    const answers = recordedAnswers([
      aborted!,
      { n: 3, body: {}, events: [], restarts: 0, end: { status: 429, code: "usage_limit_reached", message: "limit", resetsAt: 1765000000 } },
    ]);
    assert.deepEqual(answers({}, 2), { events: [], status: 0, code: "aborted" });
    assert.deepEqual(answers({}, 3), { events: [], status: 429, code: "usage_limit_reached", message: "limit", resetsAt: 1765000000 });
    assert.deepEqual(answers({}, 4), { events: [], status: 0, code: "recording_ended" });
    const replay = new FakeTransport(answers);
    await drain(replay, {});
    await drain(replay, {});
    const limited = replay.post({}, new AbortController().signal);
    for await (const _ of limited.events) void _;
    assert.deepEqual(await limited.done, { status: 429, code: "usage_limit_reached", message: "limit", resetsAt: 1765000000 });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
