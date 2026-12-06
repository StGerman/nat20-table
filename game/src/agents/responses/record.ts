// A run's model calls, kept so the run can be played again with no model (CON-46; decision 0118, the
// Rust table's oracle, `docs/design/rust-table-design.md` §7.2). `RecordingTransport` wraps the run's
// transport and appends one line per call to `responses.jsonl` in the run folder: the request body as
// sent and the SSE payloads of its last attempt. `ReplayTransport` serves those lines back, each to the
// call with the same body (`--replay-calls`). The body holds no token (`DirectTransport` sends it in a
// header, the phone keeps its own); it does hold the Narrator's hidden scene data, so a recording is a
// run record and stays out of the repository.
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { RESTART, type CallEnd, type ResponsesCall, type ResponsesTransport } from "./transport.ts";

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

/** The key a call is found by in a recording: the sha256 of its body as JSON with object keys sorted. */
export function requestKey(body: unknown): string {
  const sorted = (value: unknown): unknown =>
    Array.isArray(value)
      ? value.map(sorted)
      : value !== null && typeof value === "object"
        ? Object.fromEntries(Object.keys(value).sort().map((key) => [key, sorted((value as Record<string, unknown>)[key])]))
        : value;
  return createHash("sha256").update(JSON.stringify(sorted(body))).digest("hex");
}

/** What a replay served: answered calls, calls held until the table cut them, recorded calls never asked for. */
export interface ReplayReport {
  answered: number;
  held: number;
  unused: number;
  /** Why the replay stopped the run, when it did. */
  stopped?: string;
}

/** The run report's line on a replay. */
export function replayLine(r: ReplayReport): string {
  return `Replay: ${r.answered} calls answered from the recording, ${r.held} cut by the table as in the recorded run, ${r.unused} recorded calls not asked for${r.stopped ? `; stopped: ${r.stopped}` : ""}`;
}

/**
 * Plays a recording back (CON-46): each call is answered by the recorded call with the same body, so
 * calls the table makes side by side may come in another order than they were recorded. A call that was
 * aborted in the recorded run, or that the recording lacks while recorded calls remain unused (a
 * recorder before table #637's fixes kept no aborted call), streams what it streamed then and waits for
 * the table to cut it, as the table did then; if nothing cuts it within `holdMs`, the run went another
 * way and the replay stops it. A call past the recording's end stops the run too: `onStop` gets why.
 */
export class ReplayTransport implements ResponsesTransport {
  private readonly byKey = new Map<string, RecordedCall[]>();
  private readonly onStop: (why: string) => void;
  private readonly holdMs: number;
  private posted = 0;
  private readonly counts: ReplayReport;

  constructor(calls: readonly RecordedCall[], options: { onStop: (why: string) => void; holdMs?: number }) {
    for (const call of calls) {
      const key = requestKey(call.body);
      this.byKey.set(key, [...(this.byKey.get(key) ?? []), call]);
    }
    this.onStop = options.onStop;
    // Above every turn's own limit (a player's long wake, 45 s), so a call the recorded run timed out is cut by the table first.
    this.holdMs = options.holdMs ?? 60_000;
    this.counts = { answered: 0, held: 0, unused: calls.length };
  }

  report(): ReplayReport {
    return { ...this.counts };
  }

  post(body: object, signal: AbortSignal): ResponsesCall {
    const n = ++this.posted;
    if (this.counts.stopped) return ended({ status: 400, code: "replay_stopped" });
    const recorded = this.byKey.get(requestKey(body))?.shift();
    if (recorded) this.counts.unused -= 1;
    if (recorded && !recorded.aborted) {
      this.counts.answered += 1;
      return answered(recorded.events, recorded.end, signal);
    }
    if (!recorded && this.counts.unused === 0) {
      this.stop(`call ${n}: the recording ends here`);
      return ended({ status: 400, code: "recording_ended" });
    }
    this.counts.held += 1;
    return held(recorded?.events ?? [], signal, this.holdMs, () => this.stop(`call ${n} matches no recorded call and nothing cut it in ${this.holdMs / 1000} s: the run went another way`));
  }

  private stop(why: string): void {
    if (this.counts.stopped) return;
    this.counts.stopped = why;
    this.onStop(why);
  }
}

/** A call that ends at once, with no payload. */
function ended(end: CallEnd): ResponsesCall {
  return { events: (async function* () {})(), done: Promise.resolve(end) };
}

/** A recorded answer, payload by payload, then its end. */
function answered(events: readonly string[], end: CallEnd, signal: AbortSignal): ResponsesCall {
  let finish!: (end: CallEnd) => void;
  const done = new Promise<CallEnd>((resolve) => (finish = resolve));
  async function* stream(): AsyncGenerator<string> {
    for (const event of events) {
      if (signal.aborted) break;
      await Promise.resolve();
      yield event;
    }
    finish(signal.aborted ? { status: 0, code: "aborted" } : end);
  }
  return { events: stream(), done };
}

/** A call the recorded run cut: what it streamed, then nothing until `signal` aborts it, or `overdue` after `holdMs`. */
function held(events: readonly string[], signal: AbortSignal, holdMs: number, overdue: () => void): ResponsesCall {
  let finish!: (end: CallEnd) => void;
  const done = new Promise<CallEnd>((resolve) => (finish = resolve));
  async function* stream(): AsyncGenerator<string> {
    for (const event of events) {
      if (signal.aborted) break;
      await Promise.resolve();
      yield event;
    }
    if (!signal.aborted) {
      let timer: NodeJS.Timeout | undefined;
      await new Promise<void>((resolve) => {
        signal.addEventListener("abort", () => resolve(), { once: true });
        timer = setTimeout(() => {
          overdue();
          resolve();
        }, holdMs);
      });
      clearTimeout(timer);
    }
    finish({ status: 0, code: "aborted" });
  }
  return { events: stream(), done };
}
