// The Responses items the session reads and keeps (AGT-149): the model's output, the tool results it
// gets back, and the SSE payloads that carry them. Only the fields the table uses are typed.

/** A function call the model made. */
export interface FunctionCallItem {
  type: "function_call";
  call_id: string;
  name: string;
  arguments: string;
}

/** Text the model wrote. */
export interface MessageItem {
  type: "message";
  role: "assistant";
  content: Array<{ type: string; text?: string }>;
}

/** The model's reasoning: kept only as its encrypted content, which `store: false` needs passed back. */
export interface ReasoningItem {
  type: "reasoning";
  id?: string;
  encrypted_content?: string;
  summary?: unknown[];
}

export type OutputItem = FunctionCallItem | MessageItem | ReasoningItem | { type: string; [key: string]: unknown };

/** The response's token counts, as `response.completed` reports them. */
export interface ResponseUsage {
  input_tokens: number;
  output_tokens: number;
  input_tokens_details?: { cached_tokens?: number };
}

export function isFunctionCall(item: OutputItem): item is FunctionCallItem {
  return item.type === "function_call";
}

/** The text of a message item, its parts joined. */
export function textOf(item: OutputItem): string {
  if (item.type !== "message") return "";
  return ((item as MessageItem).content ?? []).map((part) => part.text ?? "").join("");
}

/**
 * An output item as it goes back into the next call's input. With `store: false` nothing is kept on
 * OpenAI's side, so no item may point at a stored one: ids and statuses are dropped, except a
 * reasoning item's id, which travels with its encrypted content.
 */
export function forHistory(item: OutputItem): OutputItem {
  if (item.type === "reasoning") {
    const { id, encrypted_content, summary } = item as ReasoningItem;
    return { type: "reasoning", ...(id ? { id } : {}), ...(encrypted_content ? { encrypted_content } : {}), summary: summary ?? [] };
  }
  const { id: _id, status: _status, ...rest } = item as Record<string, unknown>;
  return rest as OutputItem;
}
