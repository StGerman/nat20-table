// `RelayHub` and `RelayTransport` (CON-34, CON-36; nat20-app `docs/system-design.md` §4.3): the table's
// end of the relay wire. It owns the one relay socket and every call in flight. A relay that drops
// fails nothing: its calls wait, with no time limit, and go out again, same id and body, to the next
// relay that says a good `hello` (a locked phone is a pause, never an end). A cancelled call is never
// sent again.
import { randomBytes, timingSafeEqual } from "node:crypto";
import type { IncomingMessage } from "node:http";
import type { Duplex } from "node:stream";
import { WebSocketServer, type WebSocket } from "ws";
import { requestUrl } from "../play/listener.ts";
import { RESTART, type CallEnd, type ResponsesCall, type ResponsesTransport } from "../agents/responses/transport.ts";
import { CLOSE_RELAY_REFUSED, CLOSE_RELAY_REPLACED, DeviceMessageSchema, RELAY_HASH, RELAY_VERSION, type TableMessage } from "./schema.ts";

/** The largest frame a device may send: a completed response with its reasoning can be large. */
const MAX_PAYLOAD = 8 * 1024 * 1024;

/** A queue the call's reader takes payloads from as they come. */
class Sink {
  private readonly items: Array<string | typeof RESTART> = [];
  private wake: (() => void) | undefined;
  private ended = false;

  push(item: string | typeof RESTART): void {
    this.items.push(item);
    this.wake?.();
  }

  end(): void {
    this.ended = true;
    this.wake?.();
  }

  async *read(): AsyncGenerator<string | typeof RESTART> {
    for (;;) {
      const item = this.items.shift();
      if (item !== undefined) yield item;
      else if (this.ended) return;
      else await new Promise<void>((resolve) => (this.wake = resolve));
    }
  }
}

interface Call {
  body: object;
  sink: Sink;
  finish: (end: CallEnd) => void;
  /** Sent to a relay at least once: a resend restarts the reader. */
  sent: boolean;
}

/** `idle`: nothing waits on the phone, though none is here. */
export type RelayState = "waiting" | "ready" | "signed_out" | "idle";

export interface RelayHubOptions {
  /** Told when the table waits for the phone (`waiting`), and when it is back (`ready`) or signed out. */
  onState?: (state: RelayState) => void;
  /** How long a new relay has to say `hello`; 5 s by default. */
  helloMs?: number;
}

export class RelayHub {
  /** The relay's own credential, apart from the seat's: only the Swift app's link carries it. */
  readonly token = randomBytes(16).toString("hex");
  private readonly calls = new Map<string, Call>();
  private readonly server = new WebSocketServer({ noServer: true, maxPayload: MAX_PAYLOAD });
  private readonly options: RelayHubOptions;
  private relay: WebSocket | undefined;
  /** The relay is here but signed out of ChatGPT: calls are held until it says `hello` again. */
  private signedOut = false;
  private closed = false;
  private next = 0;
  /** The state the seat was last told. */
  private told: RelayState | undefined;
  /** Turns whose clocks stop while no relay is here (CON-36). */
  private readonly watchers = new Set<(held: boolean) => void>();

  constructor(options: RelayHubOptions = {}) {
    this.options = options;
  }

  /** The transport `ResponsesSession` posts through; calls are held while no relay is here. */
  transport(): ResponsesTransport {
    return {
      post: (body, signal) => this.call(body, signal),
      watch: (listener) => {
        this.watchers.add(listener);
        listener(!this.ready);
        return () => void this.watchers.delete(listener);
      },
    };
  }

  /** Whether a relay is here, signed in, and said a good `hello`. */
  get ready(): boolean {
    return this.relay !== undefined && !this.signedOut;
  }

  /** What the table waits on now, for a seat that starts listening late: nothing, the phone, or its sign-in. */
  get state(): RelayState | undefined {
    if (this.ready) return "ready";
    if (this.calls.size === 0) return undefined;
    return this.signedOut ? "signed_out" : "waiting";
  }

  /**
   * Takes an upgrade on `/relay` (Rule 3, structural): only with the relay token, and only from a
   * program that sends no `Origin` (every browser WebSocket sends one), so the page can never be a relay.
   */
  upgrade(req: IncomingMessage, socket: Duplex, head: Buffer): void {
    const given = requestUrl(req)?.searchParams.get("relay") ?? "";
    if (req.headers.origin !== undefined || !same(given, this.token)) {
      socket.end("HTTP/1.1 401 Unauthorized\r\nConnection: close\r\n\r\n");
      return;
    }
    this.server.handleUpgrade(req, socket, head, (ws) => this.connected(ws));
  }

  close(): void {
    this.closed = true;
    for (const call of this.calls.values()) call.finish({ status: 0 });
    this.calls.clear();
    this.relay?.close();
    this.server.close();
  }

  private call(body: object, signal: AbortSignal): ResponsesCall {
    this.next += 1;
    const id = `c${this.next}`;
    const sink = new Sink();
    let resolveDone!: (end: CallEnd) => void;
    const done = new Promise<CallEnd>((resolve) => (resolveDone = resolve));
    const finish = (end: CallEnd) => {
      if (!this.calls.delete(id)) return;
      sink.end();
      resolveDone(end);
      // The last call that waited for a phone ended without one: nothing waits now.
      // A signed-out phone keeps its line: it still needs a sign-in.
      if (this.calls.size === 0 && !this.ready && !this.signedOut && !this.closed) this.tell("idle");
    };
    const call: Call = { body, sink, sent: false, finish };
    const abort = () => {
      if (!this.calls.has(id)) return;
      // A signed-out phone already dropped the call: no cancel for an id it no longer holds.
      if (call.sent && !this.signedOut) this.send({ type: "cancel", id });
      call.finish({ status: 0 });
    };
    call.finish = (end) => {
      signal.removeEventListener("abort", abort);
      finish(end);
    };
    this.calls.set(id, call);
    signal.addEventListener("abort", abort, { once: true });
    // A closed hub takes no call: no relay can ever come.
    if (signal.aborted || this.closed) call.finish({ status: 0 });
    else if (this.ready) this.dispatch(id, call);
    else this.tell(this.signedOut ? "signed_out" : "waiting");
    return { events: sink.read(), done };
  }

  /** Sends a call to the relay; a call sent before restarts its reader (CON-36). */
  private dispatch(id: string, call: Call): void {
    if (call.sent) call.sink.push(RESTART);
    call.sent = true;
    this.send({ type: "call", id, body: call.body as Record<string, unknown> });
  }

  private connected(ws: WebSocket): void {
    const timer = setTimeout(() => ws.close(CLOSE_RELAY_REFUSED, "no hello"), this.options.helloMs ?? 5000);
    let welcomed = false;
    ws.on("message", (raw) => {
      const parsed = DeviceMessageSchema.safeParse(parse(String(raw)));
      if (!parsed.success) return void ws.close(CLOSE_RELAY_REFUSED, "not a relay message");
      const message = parsed.data;
      if (!welcomed) {
        clearTimeout(timer);
        if (message.type !== "hello" || message.wire !== RELAY_VERSION || message.hash !== RELAY_HASH) return void ws.close(CLOSE_RELAY_REFUSED, "wrong hello");
        welcomed = true;
        return this.welcome(ws);
      }
      if (ws !== this.relay) return;
      if (message.type === "event") this.calls.get(message.id)?.sink.push(message.data);
      else if (message.type === "done") this.calls.get(message.id)?.finish({ status: message.status, ...(message.code ? { code: message.code } : {}) });
      else if (message.type === "signed_out") this.signOut();
      // A `hello` again on the same socket: the phone signed in again, and the held calls go out.
      else if (message.type === "hello" && this.signedOut) {
        if (message.wire !== RELAY_VERSION || message.hash !== RELAY_HASH) return void ws.close(CLOSE_RELAY_REFUSED, "wrong hello");
        this.welcome(ws);
      }
    });
    ws.on("close", () => {
      clearTimeout(timer);
      if (ws !== this.relay) return;
      this.relay = undefined;
      this.signedOut = false;
      // Nothing fails and no timer runs out: the calls wait for the next relay.
      for (const watcher of this.watchers) watcher(true);
      if (this.calls.size > 0) this.tell("waiting");
    });
  }

  /**
   * The phone has no sign-in (CON-36): it dropped the calls it held and says `hello` again once signed
   * in. Until then the calls wait and the turns' clocks stand still, as for a phone away.
   */
  private signOut(): void {
    if (this.signedOut) return;
    this.signedOut = true;
    for (const watcher of this.watchers) watcher(true);
    this.tell("signed_out");
  }

  /** A good `hello`: this device is the relay, the one before it is replaced, and every call open goes out again. */
  private welcome(ws: WebSocket): void {
    const before = this.relay;
    this.relay = ws;
    this.signedOut = false;
    if (before !== ws) before?.close(CLOSE_RELAY_REPLACED, "another relay took this table");
    this.send({ type: "welcome" });
    this.tell("ready");
    for (const [id, call] of this.calls) this.dispatch(id, call);
    for (const watcher of this.watchers) watcher(false);
  }

  /** Tells the seat the state, once per change. */
  private tell(state: RelayState): void {
    if (state === this.told) return;
    this.told = state;
    this.options.onState?.(state);
  }

  private send(message: TableMessage): void {
    this.relay?.send(JSON.stringify(message));
  }
}

function parse(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

function same(given: string, token: string): boolean {
  const a = Buffer.from(given);
  const b = Buffer.from(token);
  return a.length === b.length && timingSafeEqual(a, b);
}
