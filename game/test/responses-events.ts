// Responses SSE payloads for tests with no model (AGT-149), shaped as Sign in with ChatGPT streams them
// (the 2026-11-21 spike; nat20-app `tests/responses/fake.mjs`), and a fake server that serves them over
// HTTP and refuses what Sign in with ChatGPT refuses.
import { createServer, type Server } from "node:http";
import type { ScriptedAnswer } from "../src/agents/responses/transport.ts";

let seq = 0;
const event = (type: string, data: Record<string, unknown>) => JSON.stringify({ type, sequence_number: seq++, ...data });

/** What one scripted response holds: function calls, text, a reasoning item. */
export type Part = { call: string; args: Record<string, unknown> } | { text: string } | { reasoning: string };

/** The payloads of one response, with its usage. */
export function response(parts: Part[], usage = { input: 100, cached: 60, output: 20 }, model = "gpt-6.1-terra"): string[] {
  const id = `resp_${seq}`;
  const out: string[] = [event("response.created", { response: { id, model, status: "in_progress", output: [] } })];
  const items = parts.map((part, i) => {
    if ("call" in part) {
      const args = JSON.stringify(part.args);
      const item = { type: "function_call", id: `fc_${seq}_${i}`, call_id: `call_${seq}_${i}`, name: part.call, arguments: args, status: "completed" };
      out.push(event("response.output_item.added", { output_index: i, item: { ...item, arguments: "", status: "in_progress" } }));
      out.push(event("response.function_call_arguments.delta", { output_index: i, item_id: item.id, delta: args.slice(0, 5) }));
      out.push(event("response.function_call_arguments.delta", { output_index: i, item_id: item.id, delta: args.slice(5) }));
      out.push(event("response.output_item.done", { output_index: i, item }));
      return item;
    }
    if ("reasoning" in part) {
      const item = { type: "reasoning", id: `rs_${seq}_${i}`, encrypted_content: part.reasoning, summary: [] };
      out.push(event("response.output_item.done", { output_index: i, item }));
      return item;
    }
    const item = { type: "message", id: `msg_${seq}_${i}`, role: "assistant", status: "completed", content: [{ type: "output_text", text: part.text, annotations: [] }] };
    out.push(event("response.output_item.done", { output_index: i, item }));
    return item;
  });
  const tokens = { input_tokens: usage.input, input_tokens_details: { cached_tokens: usage.cached }, output_tokens: usage.output, total_tokens: usage.input + usage.output };
  out.push(event("response.completed", { response: { id, model, status: "completed", output: items, usage: tokens } }));
  return out;
}

export function answer(parts: Part[]): ScriptedAnswer {
  return { events: response(parts) };
}

/** What Sign in with ChatGPT refuses in a request body (fake.mjs): store, streaming, server ids, limits. */
export function refusals(body: Record<string, unknown>): string[] {
  const refuse: string[] = [];
  if (body.store !== false) refuse.push(`store=${String(body.store)}`);
  if (body.stream !== true) refuse.push(`stream=${String(body.stream)}`);
  if (body.previous_response_id) refuse.push("previous_response_id");
  for (const key of ["max_output_tokens", "temperature", "top_p", "prompt_cache_retention"]) if (key in body) refuse.push(key);
  if (JSON.stringify(body.input ?? "").includes("item_reference")) refuse.push("item_reference in input");
  return refuse;
}

/** An HTTP fake of `POST /v1/responses` that streams what `script` answers and refuses as SIWC does. */
export function fakeServer(script: (body: Record<string, unknown>, n: number) => ScriptedAnswer): Promise<{ url: string; heard: Array<{ auth?: string; body: Record<string, unknown> }>; server: Server }> {
  const heard: Array<{ auth?: string; body: Record<string, unknown> }> = [];
  const server = createServer(async (req, res) => {
    let raw = "";
    for await (const chunk of req) raw += String(chunk);
    const body = (raw ? JSON.parse(raw) : {}) as Record<string, unknown>;
    heard.push({ ...(req.headers.authorization ? { auth: req.headers.authorization } : {}), body });
    const refuse = refusals(body);
    if (refuse.length > 0) {
      res.writeHead(400, { "content-type": "application/json" }).end(JSON.stringify({ error: { message: `SIWC refuses: ${refuse.join(", ")}`, type: "invalid_request_error" } }));
      return;
    }
    const scripted = script(body, heard.length);
    if ((scripted.status ?? 200) !== 200) {
      res.writeHead(scripted.status ?? 500, { "content-type": "application/json" }).end(JSON.stringify({ error: { code: scripted.code, message: "scripted" } }));
      return;
    }
    res.writeHead(200, { "content-type": "text/event-stream" });
    for (const payload of scripted.events) if (typeof payload === "string") res.write(`event: x\ndata: ${payload}\n\n`);
    res.end();
  });
  return new Promise((resolve) =>
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      resolve({ url: `http://127.0.0.1:${typeof address === "object" && address ? address.port : 0}/v1/responses`, heard, server });
    }),
  );
}
