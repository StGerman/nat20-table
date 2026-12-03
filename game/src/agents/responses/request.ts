// The body of every Responses call the table makes (AGT-149; brief §3, design §4.1): streamed, never
// stored, the whole history each time, and nothing Sign in with ChatGPT refuses (`previous_response_id`,
// `max_output_tokens`, `temperature`, `top_p`, hosted tools).
import type { EffortLevel } from "@anthropic-ai/claude-agent-sdk";
import type { OutputItem } from "./items.ts";
import type { FunctionTool } from "./tools.ts";

/** An item of the request's input: the history so far. */
export type InputItem = OutputItem | { role: "user"; content: string } | { type: "function_call_output"; call_id: string; output: string };

/** The table's effort names in OpenAI's: `max` has no higher step than `high`. */
export function reasoningEffort(effort: EffortLevel): "low" | "medium" | "high" {
  if (effort === "low") return "low";
  if (effort === "medium") return "medium";
  return "high";
}

export interface RequestParts {
  model: string;
  effort: EffortLevel;
  instructions: string;
  history: readonly InputItem[];
  tools: readonly FunctionTool[];
}

export function requestBody(parts: RequestParts): Record<string, unknown> {
  return {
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
  };
}
