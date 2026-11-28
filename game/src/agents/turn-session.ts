// What every agent session is (AGT-149, Stas 2026-11-28: the table plays on its own Responses loop
// only): the seat's tools, the session's config, a turn and its result, and the run's tracer. No
// provider's SDK is imported here; `ResponsesSession` implements `TurnSession`.
import type { z, ZodRawShape } from "zod";
import type { Role, TurnTracer } from "../tracing.ts";
import type { UsageLog, UsageRecord } from "../usage.ts";

/** Where every session's turns are traced (AGT-16): set only by a run command, so tests never trace. */
let tracer: TurnTracer | undefined;

/** The tracer a run command set, if any: `ResponsesSession` sends its turns there too. */
export function turnTracer(): TurnTracer | undefined {
  return tracer;
}

/** Sets the tracer the sessions opened from now on send their turns to; `undefined` turns it off. */
export function setTurnTracer(next: TurnTracer | undefined): void {
  tracer = next;
}

/** How hard a model thinks: the table's names, mapped to each provider's own. */
export type Effort = "low" | "medium" | "high" | "xhigh" | "max";

/** A model and effort for one agent. Config, not code (decision 0032). */
export interface ModelChoice {
  model: string;
  effort: Effort;
}

/** A tool of one seat: its name, what it does, its input's zod shape, and what runs it. Tools with different input shapes share one list. */
export interface SeatTool {
  name: string;
  description: string;
  inputSchema: ZodRawShape;
  // Widened once here, so tools with different shapes share one list under strict function types.
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  handler: (args: any, extra: unknown) => Promise<CallToolResult>;
}

/** Defines a seat tool, typed by its own input shape where it is written. */
export function seatTool<Shape extends ZodRawShape>(
  name: string,
  description: string,
  input: Shape,
  handler: (args: z.infer<z.ZodObject<Shape>>) => Promise<CallToolResult>,
): SeatTool {
  return { name, description, inputSchema: input, handler: handler as SeatTool["handler"] };
}

/**
 * A tool's answer: text for the model, flagged as an error when the call was refused. `_meta.settles_as`
 * names the tool a call counts as for `settleOn` (M10 S3: a `submit_decision` that also ended the turn
 * settles as `end_turn`).
 */
export type CallToolResult = { content: Array<{ type: "text"; text: string }>; isError?: boolean; _meta?: { settles_as?: string } };

/** A text answer for a tool call. */
export function reply(text: string, isError = false): CallToolResult {
  return isError ? { content: [{ type: "text", text }], isError } : { content: [{ type: "text", text }] };
}

export interface SessionConfig {
  /** The seat: `dm` or a character handle. */
  agent: string;
  /** What the seat is, for a trace's name (AGT-16): the seat's own name goes in as a value. */
  role?: Role;
  choice: ModelChoice;
  systemPrompt: string;
  tools: SeatTool[];
  /** Where usage records go. */
  usage?: UsageLog;
  /** A turn that runs longer is interrupted and fails with `TurnTimeout` (spec §6). */
  turnTimeoutMs?: number;
  /** A longer or shorter limit for turns of some purposes, in place of `turnTimeoutMs`. */
  turnTimeoutsMs?: Partial<Record<string, number>>;
  /**
   * Per wake purpose, the tools whose successful call ends the turn for the caller (M10 S2,
   * decision 0053): `turn()` resolves at once, and the SDK turn drains in the background, its
   * closing call never counted as a timeout. The usage record is written when the drain ends,
   * with every token.
   */
  settleOn?: Partial<Record<string, readonly string[]>>;
  /**
   * Told each growing fragment of a seat tool's input while the model writes it (M10 S4): the
   * tool's name and its input JSON so far, not yet valid. Turns on the SDK's partial messages;
   * nothing it hears is recorded.
   */
  onPartial?: (tool: string, json: string) => void;
  /**
   * Per wake purpose, the tools whose successful call also ends the model's loop with no further call
   * (AGT-137, AGT-149): only `ResponsesSession` reads it; the Claude loop always asks once more.
   */
  stopOn?: Partial<Record<string, readonly string[]>>;
}

/** What an agent needs from a session: `ResponsesSession`, or a stand-in in tests. */
export interface TurnSession {
  turn(message: string, purpose: string): Promise<TurnResult>;
  close(): Promise<void>;
  /** A settled turn still runs, so a tool call now is that turn's. */
  readonly settling?: boolean;
  /** Interrupts the turn in flight, if any, which fails with `TurnCancelled` (AGT-34). */
  cancel?(): void;
}

/** What a turn produced. */
export interface TurnResult {
  /** Everything the agent wrote in the turn, between tool calls included. */
  text: string;
  /** Its last message alone: the answer a declaration or a summary asks for. */
  final: string;
  usage: UsageRecord;
}

/** The session of an agent built with no `open`: only its prompt and tools are read (a dry run, a test); a turn is a bug. */
export function noSession(config: SessionConfig): TurnSession {
  return {
    turn: () => Promise.reject(new Error(`${config.agent}: no session was opened for this agent (the run passes one)`)),
    close: async () => undefined,
  };
}
