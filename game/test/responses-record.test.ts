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
