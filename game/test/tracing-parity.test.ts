// The Rust table traces a turn as the TS table does (CON-51): both send the same turns to a stand-in
// Langfuse here, the TS tracer with its own exporter and `cargo run -p xtask -- trace send` with
// `nat20_table::tracing`, and this test holds what arrives: the Langfuse headers, the resource and
// scope, and every span (name, times, parent, status, attributes in order) with the random ids
// renamed by first sight. Langfuse groups a run's turns and scores prompt versions by these
// attributes, so one read differently would split a run or lose a score. The TS exporter batches
// spans by count and time and the Rust one sends a turn a POST; the spans are compared in the
// order they arrive. `$NAT20_XTASK` names a built xtask; otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createServer, type IncomingHttpHeaders } from "node:http";
import type { AddressInfo } from "node:net";
import { test } from "node:test";
import { LangfuseSpanProcessor } from "@langfuse/otel";
import { promptLink, setPrompts } from "../src/agents/prompts.ts";
import { REPO } from "../src/paths.ts";
import { langfuseTracer, type TracedTurn } from "../src/tracing.ts";
import type { UsageRecord } from "../src/usage.ts";

const t0 = Date.parse("2026-11-12T20:00:00Z");

const usage = (over: Partial<UsageRecord>): UsageRecord => ({
  agent: "ilsa",
  model: "gpt-6.1-terra",
  effort: "low",
  purpose: "turn",
  session_turn: 1,
  outcome: "ok",
  input_tokens: 0,
  cache_read_tokens: 0,
  cache_write_tokens: 0,
  output_tokens: 0,
  api_calls: 0,
  wall_ms: 0,
  ttft_ms: null,
  api_equivalent_usd: 0,
  tools: [],
  at: "",
  ...over,
});

/** Turns that reach every branch of the trace: first turn, tools refused or not, outcomes, settled early, no calls, no role. */
const TURNS: TracedTurn[] = [
  {
    role: "player",
    seat: "ilsa",
    purpose: "turn",
    systemPrompt: "Ты — Ильза.\n«Решай».",
    message: "Что делаешь?",
    final: "Иду к мельнице.",
    started: t0,
    ended: t0 + 2_400,
    usage: usage({ session_turn: 1, input_tokens: 1_200, cache_read_tokens: 800, output_tokens: 60, api_calls: 2, wall_ms: 2_400, api_equivalent_usd: 0.0044, tools: ["say", "move"] }),
    calls: [
      { model: "gpt-6.1-terra", started: t0, ended: t0 + 900, firstToken: t0 + 410, input: 1_000, cacheRead: 800, cacheWrite: 0, output: 40, usd: 0.0044, content: [{ type: "function_call", name: "say", arguments: "{\"text\":\"hi\"}", id: "c1" }, { type: "function_call", name: "move", arguments: "{}" }] },
      { model: "gpt-6.1-terra", started: t0 + 1_100, ended: t0 + 2_400, input: 200, cacheRead: 0, cacheWrite: 3, output: 20, usd: 0, content: [{ type: "output_text", text: "Иду к мельнице.", annotations: [] }] },
    ],
    tools: [
      { name: "say", call: 0, started: t0 + 900, ended: t0 + 950, input: { text: "hi \"there\"", to: ["all"], loud: 1.5, n: 2 }, output: "said", refused: false },
      { name: "move", call: 0, started: t0 + 950, ended: t0 + 1_099, input: {}, output: "You can't go there.", refused: true },
    ],
  },
  {
    role: "dm",
    seat: "dm",
    purpose: "narration check",
    message: "r12: 17\n\tнаносит удар",
    final: "",
    started: t0 + 5_000,
    ended: t0 + 65_000,
    usage: usage({ agent: "dm", session_turn: 7, outcome: "timeout", settled_early: true, waited_ms: 1_200 }),
    calls: [{ model: "gpt-6.1-terra", started: t0 + 5_000, ended: t0 + 65_000, input: 0, cacheRead: 0, cacheWrite: 0, output: 0, usd: 1.25e-7, content: [] }],
    tools: [{ name: "narrate", call: 0, started: t0 + 6_000, ended: t0 + 6_001, input: "plain", output: "", refused: false }],
  },
  {
    role: "suggest",
    seat: "maren",
    purpose: "suggest",
    message: "go",
    final: "x",
    started: t0 + 70_000,
    ended: t0 + 70_001,
    usage: usage({ agent: "maren", outcome: "drained", settled_early: true }),
    calls: [],
    tools: [],
  },
  { role: undefined, seat: "bren", purpose: "turn", message: "", final: "", started: t0 + 80_000, ended: t0 + 80_000, usage: usage({ agent: "bren", outcome: "limit" }), calls: [], tools: [] },
  // Times as the table takes them (performance.timeOrigin + performance.now()): with a fraction.
  {
    role: "player",
    seat: "ilsa",
    purpose: "turn",
    message: "дальше",
    final: "Иду.",
    started: t0 + 90_000.75,
    ended: t0 + 91_999.999,
    usage: usage({ agent: "ilsa" }),
    calls: [{ model: "gpt-6.1-terra", started: t0 + 90_000.25, ended: t0 + 90_500.9, firstToken: t0 + 90_100.6, input: 10, cacheRead: 0, cacheWrite: 0, output: 2, usd: 0, content: [] }],
    tools: [{ name: "say", call: 0, started: t0 + 90_500.95, ended: t0 + 90_600.05, input: {}, output: "said", refused: false }],
  },
];

interface Post {
  headers: IncomingHttpHeaders;
  body: { resourceSpans: Array<{ resource: unknown; scopeSpans: Array<{ scope: unknown; spans: Array<Record<string, unknown>> }> }> };
}

/** A stand-in Langfuse that keeps every POST. */
async function standIn(): Promise<{ url: string; posts: Post[]; close: () => void }> {
  const posts: Post[] = [];
  const server = createServer((req, res) => {
    let body = "";
    req.setEncoding("utf8");
    req.on("data", (chunk: string) => (body += chunk));
    req.on("end", () => {
      assert.equal(req.method, "POST");
      assert.equal(req.url, "/api/public/otel/v1/traces");
      posts.push({ headers: req.headers, body: JSON.parse(body) as Post["body"] });
      res.writeHead(200, { "content-type": "application/json" }).end("{}");
    });
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  return { url: `http://127.0.0.1:${(server.address() as AddressInfo).port}`, posts, close: () => server.close() };
}

/** What a body carries, with ids renamed by first sight and the resource and scope apart. */
function flatten(posts: Post[]) {
  const names = new Map<string, string>();
  const rename = (id: unknown) => {
    if (typeof id !== "string") return id;
    if (!names.has(id)) names.set(id, `id${names.size}`);
    return names.get(id);
  };
  const wrappers = new Set<string>();
  const spans: unknown[] = [];
  for (const { body } of posts) {
    for (const rs of body.resourceSpans) {
      for (const ss of rs.scopeSpans) {
        wrappers.add(JSON.stringify([rs.resource, ss.scope]));
        for (const span of ss.spans) {
          const { traceId, spanId, parentSpanId, ...rest } = span;
          spans.push({ traceId: rename(traceId), spanId: rename(spanId), parentSpanId: rename(parentSpanId), ...rest });
        }
      }
    }
  }
  return { wrappers: [...wrappers], spans };
}

const LANGFUSE_HEADERS = ["authorization", "x-langfuse-sdk-name", "x-langfuse-sdk-version", "x-langfuse-public-key", "x-langfuse-ingestion-version", "content-type"];
const headersOf = (posts: Post[]) => [...new Set(posts.map((p) => JSON.stringify(LANGFUSE_HEADERS.map((h) => [h, p.headers[h]]))))];

function rustSend(env: NodeJS.ProcessEnv, input: unknown): Promise<void> {
  const binary = process.env.NAT20_XTASK;
  const [file, args] = binary ? [binary, ["trace", "send"]] : ["cargo", ["run", "--quiet", "-p", "xtask", "--", "trace", "send"]];
  return new Promise((resolve, reject) => {
    // Not spawnSync: the stand-in answers on this process's event loop.
    const child = execFile(file, args, { cwd: REPO, env: { ...process.env, ...env } }, (error, _out, stderr) =>
      error ? reject(new Error(`xtask trace send failed: ${error.message}\n${stderr}`)) : resolve(),
    );
    child.stdin!.end(JSON.stringify(input));
  });
}

test("the Rust table sends a turn's trace as the TS table does", async () => {
  const run = { sessionId: "full-2026-11-12T20-00-00-000Z", tags: ["cheap", "roster:m12"] };
  const keys = { LANGFUSE_PUBLIC_KEY: "pk-lf-test", LANGFUSE_SECRET_KEY: "sk-lf-test" };
  // The player prompt is played at version 3 and the Narrator's from files never pulled: only player generations link.
  setPrompts([
    { name: "player", text: "# model\n", version: 3, label: "staging" },
    { name: "dm", text: "# model\n" },
  ]);
  const ts = await standIn();
  const rust = await standIn();
  try {
    const processor = new LangfuseSpanProcessor({ publicKey: keys.LANGFUSE_PUBLIC_KEY, secretKey: keys.LANGFUSE_SECRET_KEY, baseUrl: ts.url, compression: "none", flushAt: 1_000, flushInterval: 600 });
    const tracer = await langfuseTracer(run, processor);
    for (const turn of TURNS) tracer.turn(turn);
    await tracer.flush(5_000);
    const links = TURNS.map((turn) => {
      const link = promptLink(turn.role);
      return link ? [link.name, link.version] : null;
    });
    assert.deepEqual(links, [["player", 3], null, null, null, ["player", 3]]);
    await rustSend({ ...keys, LANGFUSE_BASE_URL: rust.url }, { run, turns: TURNS.map((turn, i) => ({ turn, link: links[i] })) });
    assert.equal(rust.posts.length, TURNS.length, "one POST a turn");
    assert.deepEqual(headersOf(rust.posts), headersOf(ts.posts));
    const [want, got] = [flatten(ts.posts), flatten(rust.posts)];
    assert.equal(want.spans.length, 5 + 3 + 1 + 1 + 3, "a generation per call, a tool per tool call, an agent per turn");
    assert.deepEqual(got.wrappers, want.wrappers);
    want.spans.forEach((span, i) => assert.deepEqual(got.spans[i], span, `span ${i}`));
    assert.equal(got.spans.length, want.spans.length);
  } finally {
    setPrompts(undefined);
    ts.close();
    rust.close();
  }
});
