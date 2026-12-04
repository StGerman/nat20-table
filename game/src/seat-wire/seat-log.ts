// What a window is sent again when it comes back (`resume`, CON-42; nat20-app system design §5.2).
// Every event, and every `unnarrated` and `ask`, is kept in the order it was sent: both release held
// lines in the reducer, so leaving one out would tie a line the window saw released to a later
// narration. A resume replays them in place, then what stands now (busy, preview, answering, the
// open ask's suggestions). Pure: `WebSeat` feeds it as it sends, and a test feeds it a recorded
// `seat-wire.jsonl`, so a screen rebuilt from any `seq` can be checked against the one built live.
import type { TableEvent } from "../table/types.ts";
import type { HostMessage } from "./messages.ts";

type Placed = Extract<HostMessage, { type: "ask" } | { type: "unnarrated" }>;

/** One line of the log: an event with its number, or a message sent after `at` events. */
type Entry = { seq: number; event: TableEvent } | { at: number; message: Placed };

export class SeatLog {
  private readonly entries: Entry[] = [];
  private events = 0;
  /** The open ask, while it is open. */
  private open: Placed | undefined;
  private last: { busy?: string; preview?: string; answering?: boolean; suggest?: HostMessage } = {};

  /** The last event's number: 0 before the first. */
  get seq(): number {
    return this.events;
  }

  /** Numbers the event and keeps it; gives its `seq`. */
  event(event: TableEvent): number {
    const seq = ++this.events;
    this.entries.push({ seq, event });
    return seq;
  }

  /** Keeps a message other than an event as what a resume must say again. */
  message(message: HostMessage): void {
    switch (message.type) {
      case "ask":
        this.open = message;
        this.last.suggest = undefined;
        this.entries.push({ at: this.events, message });
        return;
      case "unnarrated":
        this.entries.push({ at: this.events, message });
        return;
      case "busy":
        this.last.busy = message.on;
        return;
      case "preview":
        this.last.preview = message.text;
        return;
      case "answering":
        this.last.answering = message.on;
        return;
      case "suggest":
        this.last.suggest = message;
        return;
      default:
        return;
    }
  }

  /** The open ask was answered, or ended by the host. */
  closed(): void {
    this.open = undefined;
  }

  /**
   * What a window that has every event up to `seq` is sent again: each later event, and each `ask`
   * and `unnarrated` sent since that event, in place; then what stands now. An `ask` or an
   * `unnarrated` sent right after event `seq` comes again, since the window may have lost it: the
   * reducer takes either twice as once. The open ask comes again even when it was sent before
   * `seq`: events sent while it stands open (a reaction's words) must not leave it behind.
   */
  resume(seq: number): HostMessage[] {
    const out: HostMessage[] = [];
    for (const e of this.entries) {
      if ("event" in e) {
        if (e.seq > seq) out.push({ type: "event", seq: e.seq, event: e.event as unknown as Extract<HostMessage, { type: "event" }>["event"] });
      } else if (e.at >= seq) out.push(e.message);
    }
    if (this.open && !out.includes(this.open)) out.push(this.open);
    if (this.last.busy !== undefined) out.push({ type: "busy", on: this.last.busy });
    if (this.last.preview !== undefined) out.push({ type: "preview", text: this.last.preview });
    if (this.last.answering) out.push({ type: "answering", on: true });
    if (this.open && this.last.suggest) out.push(this.last.suggest);
    return out;
  }
}
