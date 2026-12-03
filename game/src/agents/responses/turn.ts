// One turn of a `ResponsesSession` as the table records it (AGT-149): what it wrote, its calls and
// tools in order, and the usage record and trace the Claude loop writes for a turn, in the same shape,
// so a run's report reads both loops alike.
import type { TracedTool, TurnTracer } from "../../tracing.ts";
import { apiEquivalentUsd, type UsageRecord } from "../../usage.ts";
import type { SessionConfig } from "../turn-session.ts";
import type { ReadResponse } from "./stream.ts";

interface Call {
  started: number;
  ended: number;
  firstAt: number | undefined;
  tools: string[];
  toolMs: number;
  toolsDone: number | undefined;
  tokens: { input: number; cacheRead: number; cacheWrite: number; output: number };
  content: unknown[];
}

export class TurnRun {
  readonly number: number;
  readonly purpose: string;
  readonly message: string;
  readonly sentAt = performance.now();
  readonly texts: string[] = [];
  readonly tools: string[] = [];
  readonly toolCalls: TracedTool[] = [];
  model: string;
  settledAt: number | undefined;
  private readonly calls: Call[] = [];

  constructor(number: number, purpose: string, message: string, model: string) {
    this.number = number;
    this.purpose = purpose;
    this.message = message;
    this.model = model;
  }

  /** When the next call goes out: the message, or the last call's last tool answer. */
  nextStart(): number {
    const last = this.calls.at(-1);
    return last ? (last.toolsDone ?? last.ended) : this.sentAt;
  }

  /** Counts one answered call. */
  addCall(started: number, response: ReadResponse, tracing: boolean): void {
    const usage = response.usage;
    const cached = usage?.input_tokens_details?.cached_tokens ?? 0;
    this.model = response.model ?? this.model;
    this.calls.push({
      started,
      ended: performance.now(),
      firstAt: response.firstAt,
      tools: [],
      toolMs: 0,
      toolsDone: undefined,
      // OpenAI counts cached tokens inside `input_tokens`; the table's record counts them apart.
      tokens: { input: (usage?.input_tokens ?? 0) - cached, cacheRead: cached, cacheWrite: 0, output: usage?.output_tokens ?? 0 },
      content: tracing ? response.output : [],
    });
  }

  /** Times one tool run toward the call that asked for it. */
  addTool(name: string, started: number, traced: Omit<TracedTool, "name" | "call" | "started" | "ended"> | undefined): void {
    const call = this.calls.at(-1);
    const now = performance.now();
    this.tools.push(name);
    if (call) {
      call.tools.push(name);
      call.toolMs += now - started;
      call.toolsDone = now;
    }
    if (traced) this.toolCalls.push({ name, call: this.calls.length - 1, started: epoch(started), ended: epoch(now), ...traced });
  }

  record(config: SessionConfig, outcome: UsageRecord["outcome"]): UsageRecord {
    const tokens = this.calls.reduce(
      (sum, call) => ({
        input: sum.input + call.tokens.input,
        cacheRead: sum.cacheRead + call.tokens.cacheRead,
        cacheWrite: 0,
        output: sum.output + call.tokens.output,
      }),
      { input: 0, cacheRead: 0, cacheWrite: 0, output: 0 },
    );
    const at = (t: number) => Math.round(t - this.sentAt);
    const first = this.calls[0]?.firstAt;
    return {
      agent: config.agent,
      model: this.model,
      effort: config.choice.effort,
      purpose: this.purpose,
      session_turn: this.number,
      outcome,
      input_tokens: tokens.input,
      cache_read_tokens: tokens.cacheRead,
      cache_write_tokens: 0,
      output_tokens: tokens.output,
      api_calls: this.calls.length,
      wall_ms: Math.round(performance.now() - this.sentAt),
      ttft_ms: first === undefined ? null : at(first),
      api_equivalent_usd: apiEquivalentUsd(this.model, tokens),
      tools: this.tools,
      calls: this.calls.map((call, i) => ({
        n: i + 1,
        started_ms: at(call.started),
        ...(i === 0 && first !== undefined ? { first_token_ms: at(first) } : {}),
        ended_ms: at(call.ended),
        tools: call.tools,
        tool_ms: Math.round(call.toolMs),
      })),
      tool_ms: Math.round(this.calls.reduce((sum, call) => sum + call.toolMs, 0)),
      ...(this.settledAt !== undefined ? { settled_early: true, waited_ms: Math.round(this.settledAt - this.sentAt) } : {}),
      at: new Date().toISOString(),
    };
  }

  /** Sends the turn to the tracer after the caller has its answer: tracing never adds to a turn's time. */
  trace(sink: TurnTracer, config: SessionConfig, usage: UsageRecord): void {
    setImmediate(() =>
      sink.turn({
        role: config.role,
        seat: config.agent,
        purpose: this.purpose,
        ...(this.number === 1 ? { systemPrompt: config.systemPrompt } : {}),
        message: this.message,
        final: this.texts.at(-1)?.trim() ?? "",
        started: epoch(this.sentAt),
        ended: epoch(this.sentAt + usage.wall_ms),
        usage,
        calls: this.calls.map((call) => ({
          model: this.model,
          started: epoch(call.started),
          ended: epoch(call.ended),
          ...(call.firstAt !== undefined ? { firstToken: epoch(call.firstAt) } : {}),
          ...call.tokens,
          usd: apiEquivalentUsd(this.model, call.tokens),
          content: call.content,
        })),
        tools: this.toolCalls,
      }),
    );
  }
}

/** A `performance.now()` time as epoch milliseconds. */
function epoch(t: number): number {
  return performance.timeOrigin + t;
}
