// `ResponsesSession` (AGT-149, decision 0105; nat20-app `docs/system-design.md` §4.1): the table's own
// tool loop over a streamed `POST /v1/responses`, behind `TurnSession`. Every call carries the whole
// history with `store: false`; the transport decides where the call is made (the player's device,
// this Mac, or a script).
import { TurnCancelled, TurnTimeout, UsageLimitReached } from "../../errors.ts";
import type { UsageRecord } from "../../usage.ts";
import { turnTracer, type SessionConfig, type TurnResult, type TurnSession } from "../turn-session.ts";
import { TurnClock } from "./clock.ts";
import { errorOf, RETRY_DELAYS_MS, retryable } from "./errors.ts";
import { forHistory, isFunctionCall, textOf, type FunctionCallItem } from "./items.ts";
import { requestBody, type InputItem } from "./request.ts";
import { readResponse, type ReadResponse } from "./stream.ts";
import { functionTool, runTool, type FunctionTool } from "./tools.ts";
import type { ResponsesTransport } from "./transport.ts";
import { TurnRun } from "./turn.ts";

export interface ResponsesConfig extends SessionConfig {
  transport: ResponsesTransport;
  /** Waits before a try again; a test passes one that does not wait. */
  sleep?: (ms: number) => Promise<void>;
}

/** What the loop of one turn is told as it goes. */
interface Outcome {
  /** The caller's answer: called once, by a settling tool or by the turn's end. */
  answer: (result: TurnResult) => void;
}

/** What the model reads for a call its turn was cut before. */
export const NOT_RUN = "Not run: the turn was stopped first.";

export class ResponsesSession implements TurnSession {
  readonly config: ResponsesConfig;
  private readonly history: InputItem[] = [];
  private readonly tools: FunctionTool[];
  private turns = 0;
  /** The turn whose loop runs now, settled for its caller or not. */
  private running: { turn: TurnRun; controller: AbortController } | undefined;
  /** The latest turn asked for, running or still waiting behind a drain: the one `cancel` stops. */
  private latest: AbortController | undefined;
  /** Ends when the loop before it has ended, so the history grows in order. */
  private queue: Promise<void> = Promise.resolve();
  private closed = false;

  constructor(config: ResponsesConfig) {
    this.config = config;
    this.tools = config.tools.map(functionTool);
  }

  /** A settled turn's loop still runs (it drains), so a tool call now is that turn's. */
  get settling(): boolean {
    return this.running?.turn.settledAt !== undefined;
  }

  turn(message: string, purpose: string): Promise<TurnResult> {
    if (this.closed) return Promise.reject(new Error(`${this.config.agent}: the session is closed`));
    this.turns += 1;
    const turn = new TurnRun(this.turns, purpose, message, this.config.choice.model);
    const controller = new AbortController();
    this.latest = controller;
    const limit = this.config.turnTimeoutsMs?.[purpose] ?? this.config.turnTimeoutMs;
    const clock = new TurnClock(limit, () => controller.abort(new TurnTimeout(`${this.config.agent}: turn timed out after ${limit} ms, time without the phone not counted`)), this.config.transport);
    return new Promise<TurnResult>((resolve, reject) => {
      // Settled for the caller: by a settling tool, by the turn's end, or by a timeout or cancel.
      let answered = false;
      let cut = false;
      const answer = (result: TurnResult) => {
        answered = true;
        resolve(result);
      };
      // The caller hears a timeout or a cancel at once; the loop stops at its next step.
      controller.signal.addEventListener(
        "abort",
        () => {
          if (answered) return;
          cut = true;
          reject(controller.signal.reason);
        },
        { once: true },
      );
      const run = this.queue.then(async () => {
        this.running = { turn, controller };
        try {
          await this.loop(turn, controller.signal, { answer });
          this.finish(turn, answered ? "drained" : cut ? outcomeOf(controller.signal.reason as Error, false) : "ok", answered || cut ? undefined : answer);
        } catch (error) {
          const why = error instanceof Error ? error : new Error(String(error));
          this.finish(turn, outcomeOf(why, answered), undefined);
          if (!answered && !cut) reject(why);
        } finally {
          clock.stop();
          this.running = undefined;
        }
      });
      this.queue = run.catch(() => undefined);
    });
  }

  /** Interrupts the latest turn, which fails with `TurnCancelled` (AGT-34); a draining one just stops. */
  cancel(): void {
    this.latest?.abort(new TurnCancelled(`${this.config.agent}: turn cancelled`));
  }

  async close(): Promise<void> {
    this.closed = true;
    this.cancel();
    await this.queue;
  }

  /** The loop of one turn: call, run the tools it asked for, call again, until the model stops. */
  private async loop(turn: TurnRun, signal: AbortSignal, outcome: Outcome): Promise<void> {
    // A turn cancelled or timed out while it waited behind a drain never starts.
    if (signal.aborted) throw signal.reason;
    this.history.push({ role: "user", content: turn.message });
    for (;;) {
      const response = await this.call(turn, signal);
      this.history.push(...response.output.map(forHistory));
      const texts = response.output.map(textOf).filter((text) => text.trim() !== "");
      turn.texts.push(...texts);
      const calls = response.output.filter(isFunctionCall);
      if (calls.length === 0) return;
      if (await this.runCalls(turn, calls, outcome, signal)) return;
    }
  }

  /**
   * Runs the response's function calls in order and answers each. Returns true when a settling call
   * also ends the loop (`stopOn`: the Narrator's wakes in `DM_STOP_ON`, AGT-137). The rest of that
   * response's calls still run first.
   */
  private async runCalls(turn: TurnRun, calls: FunctionCallItem[], outcome: Outcome, signal: AbortSignal): Promise<boolean> {
    let stop = false;
    for (const [i, call] of calls.entries()) {
      // A turn cut by its limit or a cancel runs none of its remaining tools. Each still gets an
      // output in the history: a call with none makes the API refuse every later call.
      if (signal.aborted) {
        for (const left of calls.slice(i)) this.history.push({ type: "function_call_output", call_id: left.call_id, output: NOT_RUN });
        throw signal.reason;
      }
      const started = performance.now();
      const { input, result } = await runTool(this.config.tools, call.name, call.arguments);
      const output = result.content.map((c) => c.text).join("\n");
      this.history.push({ type: "function_call_output", call_id: call.call_id, output });
      turn.addTool(call.name, started, turnTracer() ? { input, output, refused: result.isError === true } : undefined);
      const settles = result._meta?.settles_as ?? call.name;
      if (result.isError) continue;
      if (this.config.stopOn?.[turn.purpose]?.includes(settles)) stop = true;
      if (turn.settledAt === undefined && this.config.settleOn?.[turn.purpose]?.includes(settles)) {
        turn.settledAt = performance.now();
        outcome.answer(this.result(turn, "ok"));
      }
    }
    return stop;
  }

  /** One call, tried again after a server error or no answer; a refused one fails the turn. */
  private async call(turn: TurnRun, signal: AbortSignal): Promise<ReadResponse> {
    const body = requestBody({
      model: this.config.choice.model,
      effort: this.config.choice.effort,
      instructions: this.config.systemPrompt,
      history: this.history,
      tools: this.tools,
    });
    const sleep = this.config.sleep ?? ((ms: number) => abortableSleep(ms, signal));
    for (let attempt = 0; ; attempt += 1) {
      const started = turn.nextStart();
      const onPartial = this.running?.turn.settledAt === undefined ? this.config.onPartial : undefined;
      const response = await readResponse(this.config.transport.post(body, signal), signal, onPartial);
      if (response.end.status === 200) {
        turn.addCall(started, response, turnTracer() !== undefined);
        return response;
      }
      if (!retryable(response.end) || attempt >= RETRY_DELAYS_MS.length) throw errorOf(this.config.agent, response.end, this.config.transport.signInFix);
      await sleep(RETRY_DELAYS_MS[attempt]!);
      if (signal.aborted) throw signal.reason;
    }
  }

  /** The turn's answer as it stands; its usage record waits for the end of its loop. */
  private result(turn: TurnRun, outcome: UsageRecord["outcome"]): TurnResult {
    const text = turn.texts.join("\n").trim();
    return { text, final: turn.texts.at(-1)?.trim() ?? "", usage: turn.record(this.config, outcome) };
  }

  /** The loop ended: the usage record and the trace, and the caller's answer if it has none yet. */
  private finish(turn: TurnRun, outcome: UsageRecord["outcome"], answer: ((result: TurnResult) => void) | undefined): void {
    const result = this.result(turn, outcome);
    this.config.usage?.add(result.usage);
    const sink = turnTracer();
    if (sink) turn.trace(sink, this.config, result.usage);
    answer?.(result);
  }
}

/** How a loop that threw is recorded: a settled turn's was a drain, whatever cut it. */
function outcomeOf(error: Error, answered: boolean): UsageRecord["outcome"] {
  if (answered) return "drained";
  if (error instanceof TurnCancelled) return "cancelled";
  if (error instanceof TurnTimeout) return "timeout";
  if (error instanceof UsageLimitReached) return "limit";
  return "failed";
}

/** Waits `ms`, or rejects with the signal's reason as soon as it aborts (a cancel during a retry's wait). */
function abortableSleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    if (signal.aborted) return reject(signal.reason);
    const timer = setTimeout(() => {
      signal.removeEventListener("abort", stop);
      resolve();
    }, ms);
    const stop = () => {
      clearTimeout(timer);
      reject(signal.reason);
    };
    signal.addEventListener("abort", stop, { once: true });
  });
}
