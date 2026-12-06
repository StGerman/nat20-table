// What `ResponsesSession` posts through (AGT-149, decision 0105; nat20-app `docs/system-design.md`
// §4.2): the table composes every request body, and a transport carries it. `RelayTransport` hands it
// to the player's device (CON-34), `DirectTransport` posts it from this Mac with a developer's token,
// and `FakeTransport` answers from a script, for tests with no model.

/** Marks that what the call streamed so far is void (a relay dropped and resent it): read on afresh. */
export const RESTART: unique symbol = Symbol("restart");

/** How a call ended: the HTTP status (0 for no answer at all) and the error's `code` when it had one. */
export interface CallEnd {
  status: number;
  code?: string;
  /** The error body's message, for the trace; never shown to a player as it stands. */
  message?: string;
  /** When the plan's usage limit resets, in Unix seconds, when the answer said (AGT-169). */
  resetsAt?: number;
}

export interface ResponsesCall {
  /** Every SSE `data:` payload, verbatim, in order; `RESTART` when the call starts over. */
  events: AsyncIterable<string | typeof RESTART>;
  /** Resolves once the call has ended, after its last event. */
  done: Promise<CallEnd>;
}

export interface ResponsesTransport {
  /** POSTs one Responses request body as it is. `signal` aborts the call. */
  post(body: object, signal: AbortSignal): ResponsesCall;
  /**
   * Tells `listener` at once, and on every change, whether calls are held: the phone that carries them
   * is away (CON-36). A turn's clock stops while they are, and starts over when they go out again.
   * Returns the unsubscribe. A transport that never holds leaves it out.
   */
  watch?(listener: (held: boolean) => void): () => void;
  /** What to do when the sign-in is refused, if not the phone's (the default): `DirectTransport`'s token file. */
  readonly signInFix?: string;
}

/** One scripted answer: its SSE payloads, and how the call ends (200 by default). */
export interface ScriptedAnswer {
  events: Array<string | typeof RESTART>;
  status?: number;
  code?: string;
  /** The error body's message and a limit's reset time, as `CallEnd` carries them (a replayed recording). */
  message?: string;
  resetsAt?: number;
}

/**
 * Answers each request from a script, with no model and no network: `answer` gets the request body
 * and its number from 1. Every body is kept, so a test can check what the table sent.
 */
export class FakeTransport implements ResponsesTransport {
  readonly bodies: Array<Record<string, unknown>> = [];
  private readonly answer: (body: Record<string, unknown>, n: number) => ScriptedAnswer;

  constructor(answer: (body: Record<string, unknown>, n: number) => ScriptedAnswer) {
    this.answer = answer;
  }

  post(body: object, signal: AbortSignal): ResponsesCall {
    // A deep copy: the session's history grows after the call, and the test wants what was sent.
    const sent = JSON.parse(JSON.stringify(body)) as Record<string, unknown>;
    this.bodies.push(sent);
    const scripted = this.answer(sent, this.bodies.length);
    let finish: (end: CallEnd) => void = () => undefined;
    const done = new Promise<CallEnd>((resolve) => (finish = resolve));
    async function* events(): AsyncGenerator<string | typeof RESTART> {
      for (const event of scripted.events) {
        if (signal.aborted) break;
        await Promise.resolve();
        yield event;
      }
      finish({
        status: scripted.status ?? 200,
        ...(scripted.code ? { code: scripted.code } : {}),
        ...(scripted.message !== undefined ? { message: scripted.message } : {}),
        ...(scripted.resetsAt !== undefined ? { resetsAt: scripted.resetsAt } : {}),
      });
    }
    return { events: events(), done };
  }
}
