// Reads one streamed response (AGT-149): the SSE payloads a transport hands over, verbatim, into the
// response's output items, its usage and how it ended. A `RESTART` drops everything read so far.
import type { OutputItem, ResponseUsage } from "./items.ts";
import { STOP_CODES } from "./errors.ts";
import { RESTART, type CallEnd, type ResponsesCall } from "./transport.ts";

export interface ReadResponse {
  output: OutputItem[];
  usage: ResponseUsage | undefined;
  /** The model whose answer it was, as the response named it. */
  model: string | undefined;
  /** When the first payload arrived (`performance.now()`), for the time to first token. */
  firstAt: number | undefined;
  end: CallEnd;
}

/** Told each growing fragment of a function call's arguments: the tool's name and the JSON so far. */
export type OnPartial = (tool: string, json: string) => void;

interface Reading {
  items: OutputItem[];
  completed: OutputItem[] | undefined;
  usage: ResponseUsage | undefined;
  model: string | undefined;
  failure: { message: string; code?: string } | undefined;
  /** Whether `response.completed` came: a stream cut short without it is no answer. */
  finished: boolean;
  /** Function calls streaming now, by item id: the tool's name and the arguments so far. */
  partial: Map<string, { name: string; json: string }>;
}

function fresh(): Reading {
  return { items: [], completed: undefined, usage: undefined, model: undefined, failure: undefined, finished: false, partial: new Map() };
}

/** Reads the call to its end. An abort of `signal` stops it with the signal's reason. */
export async function readResponse(call: ResponsesCall, signal: AbortSignal, onPartial?: OnPartial): Promise<ReadResponse> {
  let reading = fresh();
  let firstAt: number | undefined;
  for await (const payload of call.events) {
    if (signal.aborted) throw signal.reason;
    if (payload === RESTART) {
      reading = fresh();
      firstAt = undefined;
      continue;
    }
    firstAt ??= performance.now();
    take(reading, payload, onPartial);
  }
  if (signal.aborted) throw signal.reason;
  return { output: reading.completed ?? reading.items, usage: reading.usage, model: reading.model, firstAt, end: endOf(await call.done, reading) };
}

/**
 * How the call ended, from the stream's own word when the status says 200: a failure event keeps its
 * code (a usage limit mid-stream is still a usage limit), and a stream with no `response.completed`
 * was cut short, which is no answer (status 0) and is tried again.
 */
function endOf(end: CallEnd, reading: Reading): CallEnd {
  if (end.status !== 200) return end;
  if (reading.failure) {
    const { code, message } = reading.failure;
    return { status: (code && STOP_CODES[code]) || 500, ...(code ? { code } : {}), message };
  }
  return reading.finished ? end : { status: 0, message: "the stream ended before response.completed" };
}

/** Takes one SSE payload into the reading; a payload that is not JSON is skipped. */
function take(reading: Reading, payload: string, onPartial?: OnPartial): void {
  let event: Record<string, unknown>;
  try {
    event = JSON.parse(payload) as Record<string, unknown>;
  } catch {
    return;
  }
  const item = event.item as (OutputItem & { id?: string; name?: string }) | undefined;
  switch (event.type) {
    case "response.output_item.added":
      if (item?.type === "function_call" && item.id) reading.partial.set(item.id, { name: String(item.name ?? ""), json: "" });
      return;
    case "response.function_call_arguments.delta": {
      const call = reading.partial.get(String(event.item_id ?? ""));
      if (!call) return;
      call.json += String(event.delta ?? "");
      onPartial?.(call.name, call.json);
      return;
    }
    case "response.output_item.done":
      if (item) reading.items.push(item);
      return;
    // An incomplete response (an output limit, a filter) is an answer too: its output is what there is.
    case "response.incomplete":
    case "response.completed": {
      const response = event.response as { output?: OutputItem[]; usage?: ResponseUsage; model?: string } | undefined;
      if (response?.output && response.output.length > 0) reading.completed = response.output;
      reading.usage = response?.usage;
      reading.model = response?.model;
      reading.finished = true;
      return;
    }
    case "response.failed":
    case "error": {
      const error = (event.response as { error?: { message?: string; code?: string } } | undefined)?.error ?? (event as { message?: string; code?: string });
      reading.failure = { message: String(error?.message ?? "the response failed"), ...(error?.code ? { code: String(error.code) } : {}) };
      return;
    }
    default:
      return;
  }
}
