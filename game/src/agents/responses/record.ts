// A run's model calls, kept so the run can be played again with no model (CON-46; decision 0118, the
// Rust table's oracle, `docs/design/rust-table-design.md` §7.2). `RecordingTransport` wraps the run's
// transport and appends one line per call to `responses.jsonl` in the run folder: the request body as
// sent and the SSE payloads of its last attempt. `recordedAnswers` serves those lines back through
// `FakeTransport`. The body holds no token (`DirectTransport` sends it in a header, the phone keeps its
// own); it does hold the Narrator's hidden scene data, so a recording is a run record and stays out of
// the repository.
import { appendFileSync, mkdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { RESTART, type CallEnd, type ResponsesCall, type ResponsesTransport, type ScriptedAnswer } from "./transport.ts";

/** One recorded call: what was posted and what came back. */
export interface RecordedCall {
  /** The call's number in the run, from 1, in the order the calls were posted. */
  n: number;
  /** The request body as the table sent it. */
  body: Record<string, unknown>;
  /** The SSE `data:` payloads of the call's last attempt, verbatim, in order. */
  events: string[];
  /** How many times the call started over (a relay dropped and resent it); the earlier attempts are not kept. */
  restarts: number;
  /** Set when the run aborted the call before it ended. */
  aborted?: true;
  end: CallEnd;
}

/** Wraps a transport and records every call it carries to `file()`, resolved at the first call. */
export class RecordingTransport implements ResponsesTransport {
  private readonly inner: ResponsesTransport;
  private readonly file: () => string;
  private posted = 0;

  constructor(inner: ResponsesTransport, file: () => string) {
    this.inner = inner;
    this.file = file;
    if (inner.watch) this.watch = (listener) => inner.watch!(listener);
  }

  watch?: (listener: (held: boolean) => void) => () => void;

  get signInFix(): string | undefined {
    return this.inner.signInFix;
  }

  post(body: object, signal: AbortSignal): ResponsesCall {
    const n = ++this.posted;
    // A deep copy: the session's history grows after the call.
    const sent = JSON.parse(JSON.stringify(body)) as Record<string, unknown>;
    const call = this.inner.post(body, signal);
    const events: string[] = [];
    let restarts = 0;
    let written = false;
    // Written once, when the reader is done with the call: after its last payload and its end on a
    // whole answer (a relay can end a call while payloads still wait in its queue), at once when the
    // call was aborted or broke off (a transport may then never settle `done`).
    const write = (end: CallEnd) => {
      if (written) return;
      written = true;
      const line: RecordedCall = { n, body: sent, events, restarts, ...(signal.aborted ? { aborted: true as const } : {}), end };
      const file = this.file();
      mkdirSync(path.dirname(file), { recursive: true });
      appendFileSync(file, JSON.stringify(line) + "\n");
    };
    async function* recorded(): AsyncGenerator<string | typeof RESTART> {
      let whole = false;
      try {
        for await (const event of call.events) {
          if (event === RESTART) {
            events.length = 0;
            restarts += 1;
          } else {
            events.push(event);
          }
          yield event;
        }
        whole = true;
      } finally {
        if (whole) write(await call.done);
        else write({ status: 0, code: signal.aborted ? "aborted" : "broken_off" });
      }
    }
    return { events: recorded(), done: call.done };
  }
}

/** The calls of a `responses.jsonl`, in call order. */
export function readRecording(file: string): RecordedCall[] {
  return readFileSync(file, "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => JSON.parse(line) as RecordedCall)
    .sort((a, b) => a.n - b.n);
}

/**
 * Answers call `n` with the recording's call `n`, for `FakeTransport`, its end whole. A number the
 * recording lacks (a call the run aborted before the recorder kept aborted calls) answers as aborted;
 * past the last call it refuses.
 */
export function recordedAnswers(calls: RecordedCall[]): (body: Record<string, unknown>, n: number) => ScriptedAnswer {
  const byNumber = new Map(calls.map((call) => [call.n, call]));
  const last = calls.reduce((most, call) => Math.max(most, call.n), 0);
  return (_body, n) => {
    const call = byNumber.get(n);
    if (!call) return { events: [], status: 0, code: n > last ? "recording_ended" : "aborted" };
    return { events: call.events, ...call.end };
  };
}
