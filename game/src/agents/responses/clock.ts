// A turn's clock (CON-36; nat20-app `docs/system-design.md` §4.3): the turn's limit, as the Claude loop
// has it, for the whole turn. While the phone that carries the calls is away or signed out the clock
// stands still, and when the calls go out again (resent) it starts over from that send, so a locked
// phone is a pause, never a timeout.
import type { ResponsesTransport } from "./transport.ts";

export class TurnClock {
  private timer: NodeJS.Timeout | undefined;
  private held = false;
  private stopped = false;
  private readonly unwatch: (() => void) | undefined;
  private readonly limit: number | undefined;
  private readonly expire: () => void;

  /** Starts counting `limit` ms, unless the transport holds its calls now; `expire` runs once it is out. */
  constructor(limit: number | undefined, expire: () => void, transport: ResponsesTransport) {
    this.limit = limit;
    this.expire = expire;
    this.unwatch = limit ? transport.watch?.((held) => this.hold(held)) : undefined;
    if (!this.held && !this.timer) this.restart();
  }

  stop(): void {
    this.stopped = true;
    if (this.timer) clearTimeout(this.timer);
    this.unwatch?.();
  }

  /** Stops the clock while held; starts it over only when it was held, so a relay that merely changes hands gives no new time. */
  private hold(held: boolean): void {
    const was = this.held;
    this.held = held;
    if (held && this.timer) clearTimeout(this.timer);
    else if (!held && was) this.restart();
  }

  private restart(): void {
    if (!this.limit || this.stopped) return;
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(this.expire, this.limit);
  }
}
