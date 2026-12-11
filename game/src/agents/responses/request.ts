// The body of every Responses call the table makes (AGT-149; brief §3, design §4.1): streamed, never
// stored, the whole history each time, and nothing Sign in with ChatGPT refuses (`previous_response_id`,
// `max_output_tokens`, `temperature`, `top_p`, hosted tools).
import type { Effort } from "../turn-session.ts";
import type { OutputItem } from "./items.ts";
import type { FunctionTool } from "./tools.ts";

/** An item of the request's input: the history so far. */
export type InputItem = OutputItem | { role: "user"; content: string } | { type: "function_call_output"; call_id: string; output: string };

/** The table's effort names in OpenAI's: `max` has no higher step than `high`. */
function reasoningEffort(effort: Effort): "low" | "medium" | "high" {
  if (effort === "low") return "low";
  if (effort === "medium") return "medium";
  return "high";
}

interface RequestParts {
  model: string;
  effort: Effort;
  instructions: string;
  history: readonly InputItem[];
  tools: readonly FunctionTool[];
}

/**
 * A JSON value rebuilt with every object's keys sorted (Stas, 2026-12-11): a body goes out sorted on
 * this table, the Rust table and the phone, so a body equal as values is equal as text.
 */
export function sortedKeys(value: unknown): unknown {
  return Array.isArray(value)
    ? value.map(sortedKeys)
    : value !== null && typeof value === "object"
      ? Object.fromEntries(Object.keys(value).sort().map((key) => [key, sortedKeys((value as Record<string, unknown>)[key])]))
      : value;
}

/** The body, its keys sorted at every depth. */
export function requestBody(parts: RequestParts): Record<string, unknown> {
  return sortedKeys({
    model: parts.model,
    instructions: parts.instructions,
    input: parts.history,
    tools: parts.tools,
    tool_choice: "auto",
    parallel_tool_calls: true,
    reasoning: { effort: reasoningEffort(parts.effort) },
    // With `store: false` a reasoning item goes back only with its encrypted content.
    include: ["reasoning.encrypted_content"],
    stream: true,
    store: false,
  }) as Record<string, unknown>;
}
