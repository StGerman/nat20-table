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
    const write = (end: CallEnd) => {
      const line: RecordedCall = { n, body: sent, events, restarts, ...(signal.aborted ? { aborted: true as const } : {}), end };
      const file = this.file();
      mkdirSync(path.dirname(file), { recursive: true });
      appendFileSync(file, JSON.stringify(line) + "\n");
    };
    async function* recorded(): AsyncGenerator<string | typeof RESTART> {
      for await (const event of call.events) {
        if (event === RESTART) {
          events.length = 0;
          restarts += 1;
        } else {
          events.push(event);
        }
        yield event;
      }
    }
    const done = call.done.then((end) => {
      write(end);
      return end;
    });
    return { events: recorded(), done };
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

/** Answers call `n` with the recording's call `n`, for `FakeTransport`; past the end it refuses. */
export function recordedAnswers(calls: RecordedCall[]): (body: Record<string, unknown>, n: number) => ScriptedAnswer {
  return (_body, n) => {
    const call = calls[n - 1];
    if (!call) return { events: [], status: 0, code: "recording_ended" };
    return { events: call.events, status: call.end.status, ...(call.end.code ? { code: call.end.code } : {}) };
  };
}
