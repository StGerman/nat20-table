// A tape (CON-42; nat20-app system design §6.1): what a window was sent, as `WebSeat` writes it in
// `seat-wire.jsonl` (`{seq, seat, event}` and `{seat, message}` lines), with the page's own actions
// between them (`{action: "answered" | "settle" | "replaced", text?}`). Replayed through `reduce`, it
// gives the screen at every step; the golden screens the app is checked against are made this way.
// Pure: no file is read here.
import type { TableEvent } from "../table/types.ts";
import type { HostMessage } from "../seat-wire/messages.ts";
import { SeatLog } from "../seat-wire/seat-log.ts";
import { answered, reduce, replaced, settle, type PageView } from "./reduce.ts";

/** One line of a tape. */
export type TapeLine =
  | { seq: number; seat?: string; event: TableEvent }
  | { seat?: string; message: HostMessage }
  | { action: "answered" | "settle" }
  | { action: "replaced"; text: string };

/** The line as the reducer takes it: a host message or the page's own action. */
export function step(view: PageView, line: TapeLine): PageView {
  if ("action" in line) {
    if (line.action === "answered") return answered(view);
    if (line.action === "settle") return settle(view);
    return replaced(view, (line as { text: string }).text);
  }
  if ("event" in line) return reduce(view, { type: "event", seq: line.seq, event: line.event as unknown as Extract<HostMessage, { type: "event" }>["event"] });
  return reduce(view, line.message);
}

/**
 * The page's actions written into a recorded wire where the page takes them: `answered` before each
 * `said` (the human pressed), `settle` after each of the human's own rolls (the stage has shown it).
 * A wire that already holds actions is left as it is.
 */
export function withActions(lines: readonly TapeLine[], presses = true): TapeLine[] {
  if (lines.some((l) => "action" in l)) return [...lines];
  return lines.flatMap((l): TapeLine[] => {
    if (!("event" in l)) return [l];
    if (presses && l.event.kind === "said") return [{ action: "answered" }, l];
    if (l.event.kind === "engine" && l.event.own && l.event.roll) return [l, { action: "settle" }];
    return [l];
  });
}

/** The host's messages of a tape, in order, as a `SeatLog` keeps them: what a resume replays. */
export function logOf(lines: readonly TapeLine[]): SeatLog {
  const log = new SeatLog();
  for (const l of lines) {
    if ("event" in l) {
      log.event(l.event);
      if (l.event.kind === "said") log.closed();
    } else if ("message" in l) log.message(l.message);
  }
  return log;
}

/** What the window would draw coming back with every event up to `seq`, the table having sent the whole tape. */
export function resumed(view: PageView, hello: Extract<HostMessage, { type: "hello" }>, lines: readonly TapeLine[], seq: number): PageView {
  const host = logOf(lines).resume(seq);
  // The page settles its own rolls on a resume as it does live; nobody presses anything meanwhile.
  const replay = withActions(host.map((message): TapeLine => (message.type === "event" ? { seq: message.seq, event: message.event as unknown as TableEvent } : { message })), false);
  return replay.reduce(step, reduce(view, hello));
}

/** Canonical JSON (system design §6.1): keys sorted, `undefined` dropped, numbers as JSON writes them; Swift writes the same with `.sortedKeys`. */
export function canonical(value: unknown): string {
  return JSON.stringify(value, (_key, v: unknown) =>
    v && typeof v === "object" && !Array.isArray(v)
      ? Object.fromEntries(
          Object.keys(v)
            .sort()
            .filter((k) => (v as Record<string, unknown>)[k] !== undefined)
            .map((k) => [k, (v as Record<string, unknown>)[k]]),
        )
      : v,
  );
}
