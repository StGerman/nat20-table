// `ResponsesSession` (AGT-149; nat20-app `docs/system-design.md` §4.1, §6; scope §4 rows 2 and 3): the
// table's own tool loop over a scripted transport, with no model. The request is what Sign in with
// ChatGPT takes, the whole history goes each call, a settling `narrate` ends the Narrator's narrate
// wake with no further call, errors become the table's stops, and a restarted call is read afresh.
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { z } from "zod";
import { DirectTransport, expired, resetOf } from "../src/agents/responses/direct.ts";
import { NOT_RUN, ResponsesSession, type ResponsesConfig } from "../src/agents/responses/session.ts";
import { FakeTransport, RESTART, type ResponsesTransport, type ScriptedAnswer } from "../src/agents/responses/transport.ts";
import { reply, seatTool, type SessionConfig } from "../src/agents/turn-session.ts";
import { SEAT_WORDS } from "../src/table/words.ts";
import { ConnectionLost, LoginExpired, PlanNotEligible, TurnCancelled, TurnTimeout, UsageLimitReached } from "../src/errors.ts";
import { answer, fakeServer, refusals, response } from "./responses-events.ts";

function seat(heard: unknown[] = []) {
  return [
    seatTool("roll_check", "Ask the engine for a check.", { who: z.string(), skill: z.string() }, async (args) => {
      heard.push(args);
      return reply("r1: Athletics 14, success.");
    }),
    seatTool("narrate", "Tell the table what happens.", { text: z.string() }, async () => reply("told")),
  ];
}

function session(transport: ResponsesConfig["transport"], extra: Partial<SessionConfig> = {}): ResponsesSession {
  return new ResponsesSession({
    agent: "dm",
    choice: { model: "gpt-6.1-terra", effort: "medium" },
    systemPrompt: "You are the Narrator.",
    tools: seat(),
    settleOn: { narrate: ["narrate"], table_turn: ["narrate"] },
    stopOn: { narrate: ["narrate"] },
    transport,
    sleep: async () => undefined,
    ...extra,
  });
}

/** roll_check, then narrate, then text: the fake server's script. */
const scene = (_body: Record<string, unknown>, n: number): ScriptedAnswer =>
  n === 1 ? answer([{ reasoning: "enc1" }, { call: "roll_check", args: { who: "bren", skill: "athletics" } }]) : n === 2 ? answer([{ call: "narrate", args: { text: "Брен переваливается через ограду." } }]) : answer([{ text: "Готово." }]);

test("every request is one Sign in with ChatGPT takes: streamed, not stored, the whole history, nothing it refuses", async () => {
  const transport = new FakeTransport(scene);
  await session(transport).turn("Bren climbs the fence.", "summary");
  assert.equal(transport.bodies.length, 3, "a wake with no stop goes on after narrate until the model stops");
  for (const body of transport.bodies) {
    assert.deepEqual(refusals(body), []);
    assert.equal(body.model, "gpt-6.1-terra");
    assert.equal(body.instructions, "You are the Narrator.");
    assert.deepEqual(body.include, ["reasoning.encrypted_content"]);
    assert.deepEqual(body.reasoning, { effort: "medium" });
    assert.deepEqual((body.tools as Array<{ name: string }>).map((t) => t.name), ["roll_check", "narrate"]);
  }
  const second = transport.bodies[1]!.input as Array<Record<string, unknown>>;
  assert.deepEqual(second.map((i) => i.type ?? i.role), ["user", "reasoning", "function_call", "function_call_output"]);
  assert.equal(second[1]!.encrypted_content, "enc1", "reasoning goes back with its encrypted content");
  assert.equal(second[2]!.id, undefined, "no server id rides in the history");
  assert.equal(second[3]!.output, "r1: Athletics 14, success.");
  assert.equal((transport.bodies[2]!.input as unknown[]).length, 6);
});

test("the tools run with their parsed arguments, and the turn's text and usage come back", async () => {
  const heard: unknown[] = [];
  const turn = await session(new FakeTransport(scene), { tools: seat(heard) }).turn("Bren climbs.", "summary");
  assert.deepEqual(heard, [{ who: "bren", skill: "athletics" }]);
  assert.equal(turn.final, "Готово.");
  assert.equal(turn.usage.api_calls, 3);
  assert.equal(turn.usage.input_tokens, 120, "cached tokens are counted apart from input");
  assert.equal(turn.usage.cache_read_tokens, 180);
  assert.equal(turn.usage.output_tokens, 60);
  assert.deepEqual(turn.usage.tools, ["roll_check", "narrate"]);
});

test("a settling narrate ends the Narrator's narrate wake with no further call (AGT-137), and the next turn sees its result", async () => {
  const transport = new FakeTransport(scene);
  const dm = session(transport);
  const first = await dm.turn("Narrate the climb.", "narrate");
  assert.equal(transport.bodies.length, 2);
  assert.equal(first.usage.settled_early, true);
  await dm.turn("Next.", "summary");
  const input = transport.bodies[2]!.input as Array<Record<string, unknown>>;
  assert.equal(input.at(-2)!.output, "told", "the narrate result stays in the history");
  assert.deepEqual(input.at(-1), { role: "user", content: "Next." });
});

test("a call that comes in the same response as the settling one still runs before the loop ends (AGT-150)", async () => {
  const heard: unknown[] = [];
  // The settling narrate first, then a check in the same response: a stop never cuts the response short.
  const transport = new FakeTransport(() => answer([{ call: "narrate", args: { text: "Брен слушает." } }, { call: "roll_check", args: { who: "bren", skill: "insight" } }]));
  await session(transport, { tools: seat(heard) }).turn("Narrate.", "narrate");
  // The turn was answered when narrate settled it; the response's other call runs right after.
  await new Promise((r) => setTimeout(r, 20));
  assert.deepEqual(heard, [{ who: "bren", skill: "insight" }]);
  assert.equal(transport.bodies.length, 1, "no closing call");
});

test("a refused call is a tool error the model reads, and the turn goes on", async () => {
  const transport = new FakeTransport((_b, n) => (n === 1 ? answer([{ call: "roll_check", args: { who: 3 } }]) : answer([{ text: "ok" }])));
  await session(transport).turn("x", "summary");
  const output = (transport.bodies[1]!.input as Array<Record<string, unknown>>).at(-1)!;
  assert.match(String(output.output), /Invalid arguments for roll_check/);
});

test("errors become the table's stops; a server error is tried again, three times at most", async () => {
  const ends: Array<[ScriptedAnswer, new (...a: never[]) => Error]> = [
    [{ events: [], status: 401 }, LoginExpired],
    [{ events: [], status: 429, code: "subscription_sharing_usage_limit_exceeded" }, UsageLimitReached],
    [{ events: [], status: 403, code: "subscription_sharing_user_not_eligible" }, PlanNotEligible],
    [{ events: [], status: 503 }, ConnectionLost],
  ];
  for (const [end, kind] of ends) {
    const transport = new FakeTransport(() => end);
    await assert.rejects(session(transport).turn("x", "summary"), kind);
    assert.equal(transport.bodies.length, end.status === 503 ? 4 : 1);
  }
  const flaky = new FakeTransport((_b, n) => (n === 1 ? { events: [], status: 502 } : answer([{ text: "back" }])));
  assert.equal((await session(flaky).turn("x", "summary")).final, "back");
});

test("a restarted call drops what it streamed and is read afresh", async () => {
  const partials: string[] = [];
  const first = response([{ call: "narrate", args: { text: "half" } }]).slice(0, 3);
  const transport = new FakeTransport((_b, n) => (n === 1 ? { events: [...first, RESTART, ...response([{ text: "whole" }])] } : answer([{ text: "no" }])));
  const turn = await session(transport, { onPartial: (_tool, json) => partials.push(json) }).turn("x", "summary");
  assert.equal(turn.final, "whole");
  assert.equal(turn.usage.api_calls, 1);
  assert.ok(partials.length > 0, "the first attempt's preview was told");
});

test("a turn past its limit fails with TurnTimeout, a cancelled one with TurnCancelled, and the session goes on", async () => {
  // A call that never answers until it is aborted.
  const never: ResponsesTransport = {
    post: (_body, signal) => ({
      events: (async function* () {
        await new Promise((resolve) => signal.addEventListener("abort", resolve, { once: true }));
        yield "{}";
      })(),
      done: new Promise(() => undefined),
    }),
  };
  const slow = session(never, { turnTimeoutMs: 5 });
  await assert.rejects(slow.turn("x", "summary"), TurnTimeout);
  const cancelled = session(never);
  const pending = cancelled.turn("x", "summary");
  cancelled.cancel();
  await assert.rejects(pending, TurnCancelled);
  const after = await session(new FakeTransport(() => answer([{ text: "still here" }]))).turn("x", "summary");
  assert.equal(after.final, "still here");
});

test("DirectTransport posts over HTTP with the token from its file, and the fake server accepts every call", async () => {
  const fake = await fakeServer(scene);
  const file = path.join(mkdtempSync(path.join(tmpdir(), "nat20-token-")), "chatgpt.json");
  writeFileSync(file, JSON.stringify({ access_token: "test-token" }));
  try {
    const turn = await session(new DirectTransport({ file, url: fake.url })).turn("Bren climbs.", "summary");
    assert.equal(turn.final, "Готово.");
    assert.equal(fake.heard.length, 3);
    assert.ok(fake.heard.every((h) => h.auth === "Bearer test-token"));
  } finally {
    fake.server.close();
  }
});

test("a usage limit that comes mid-stream is a usage limit, not tried again; a stream cut short is tried again", async () => {
  const limited = new FakeTransport(() => ({ events: [JSON.stringify({ type: "error", code: "subscription_sharing_usage_limit_exceeded", message: "limit" })] }));
  await assert.rejects(session(limited).turn("x", "summary"), UsageLimitReached);
  assert.equal(limited.bodies.length, 1);
  const cut = new FakeTransport((_b, n) => (n === 1 ? { events: response([{ text: "half" }]).slice(0, -1) } : answer([{ text: "whole" }])));
  assert.equal((await session(cut).turn("x", "summary")).final, "whole");
  assert.equal(cut.bodies.length, 2);
});

test("a plan limit's 429 says when it resets, from the body or the headers, and the run's stop says it (AGT-169)", async () => {
  const file = path.join(mkdtempSync(path.join(tmpdir(), "nat20-token-")), "chatgpt.json");
  writeFileSync(file, JSON.stringify({ access_token: "test-token" }));
  const limited = (body: object, headers: Record<string, string> = {}) =>
    new DirectTransport({ file, fetch: async () => new Response(JSON.stringify(body), { status: 429, headers }) });
  const code = "subscription_sharing_usage_limit_exceeded";
  const error = await session(limited({ error: { code, message: "limit", resets_at: 1_765_000_000 } })).turn("x", "summary").catch((e: unknown) => e);
  assert.ok(error instanceof UsageLimitReached);
  assert.equal(error.resetsAt, 1_765_000_000);
  assert.match(error.message, /resets at 2025-12-06T05:46:40\.000Z/);
  // No reset time anywhere: the stop says only that the limit was reached.
  const bare = await session(limited({ error: { code } })).turn("x", "summary").catch((e: unknown) => e);
  assert.ok(bare instanceof UsageLimitReached);
  assert.equal(bare.resetsAt, undefined);
  // The Russian end line names the time in this Mac's clock; with none, it says what it said before.
  const ended = SEAT_WORDS.ru.ended;
  const local = new Date(1_765_000_000_000).toLocaleTimeString("ru-RU", { hour: "2-digit", minute: "2-digit" });
  assert.equal(ended(error.message, "usage_limit"), `кончился лимит подписки; он сбросится в ${local}`);
  assert.equal(ended(bare.message, "usage_limit"), "кончился лимит подписки");

  const now = 1_000_000_000_000;
  const h = (pairs: Record<string, string>) => new Headers(pairs);
  assert.equal(resetOf({ resets_in_seconds: 90 }, h({}), now), 1_000_000_090);
  // A spent window's reset wins over one that still has room; the later of two spent ones.
  assert.equal(resetOf(undefined, h({ "x-codex-primary-used-percent": "40", "x-codex-primary-reset-after-seconds": "60", "x-codex-secondary-used-percent": "100", "x-codex-secondary-reset-after-seconds": "3600" }), now), 1_000_003_600);
  assert.equal(resetOf(undefined, h({ "x-codex-primary-used-percent": "100", "x-codex-primary-reset-at": "1000000500" }), now), 1_000_000_500);
  assert.equal(resetOf(undefined, h({ "retry-after": "120" }), now), 1_000_000_120);
  assert.equal(resetOf(undefined, h({ "retry-after": "Sun, 09 Sep 2001 01:50:00 GMT" }), now), 1_000_000_200);
  assert.equal(resetOf({ resets_in_seconds: -5 }, h({ "retry-after": "soon" }), now), undefined);
});

test("a cancel during a retry's wait ends the turn at once", async () => {
  const down = new FakeTransport(() => ({ events: [], status: 503 }));
  const dm = new ResponsesSession({ agent: "dm", choice: { model: "gpt-6.1-terra", effort: "medium" }, systemPrompt: "x", tools: seat(), transport: down });
  const started = Date.now();
  const pending = dm.turn("x", "summary");
  setTimeout(() => dm.cancel(), 30);
  await assert.rejects(pending, TurnCancelled);
  assert.ok(Date.now() - started < 900, "not after the 1 s wait");
});

test("DirectTransport refreshes once for 401s that come together, and keeps the rotated token", async () => {
  const file = path.join(mkdtempSync(path.join(tmpdir(), "nat20-token-")), "chatgpt.json");
  writeFileSync(file, JSON.stringify({ access_token: "old", refresh_token: "R1", client_id: "oaiapp_1" }));
  let refreshes = 0;
  const fake: typeof fetch = async (url, init) => {
    if (String(url).includes("oauth/token")) {
      refreshes += 1;
      await new Promise((r) => setTimeout(r, 20));
      return new Response(JSON.stringify({ access_token: "new", refresh_token: "R2" }), { status: 200 });
    }
    const auth = new Headers(init?.headers).get("authorization");
    if (auth !== "Bearer new") return new Response("{}", { status: 401 });
    return new Response(response([{ text: "ok" }]).map((d) => `data: ${d}\n\n`).join(""), { status: 200 });
  };
  const transport = new DirectTransport({ file, url: "https://responses.test/v1/responses", fetch: fake });
  const turns = await Promise.all([session(transport).turn("a", "summary"), session(transport).turn("b", "summary"), session(transport).turn("c", "summary")]);
  assert.deepEqual(turns.map((t) => t.final), ["ok", "ok", "ok"]);
  assert.equal(refreshes, 1);
  assert.match(readFileSync(file, "utf8"), /"refresh_token":"R2"/);
});

test("DirectTransport refreshes a token past its expiry before the call, since the API answers it with a 400", async () => {
  const jwt = (exp: number) => `h.${Buffer.from(JSON.stringify({ exp })).toString("base64url")}.s`;
  const now = Math.floor(Date.now() / 1000);
  assert.equal(expired(jwt(now - 10)), true);
  assert.equal(expired(jwt(now + 3600)), false);
  assert.equal(expired("not-a-jwt"), false, "a token that is no JWT is left to the 401 path");
  const file = path.join(mkdtempSync(path.join(tmpdir(), "nat20-token-")), "chatgpt.json");
  writeFileSync(file, JSON.stringify({ access_token: jwt(now - 10), refresh_token: "R1", client_id: "oaiapp_1" }));
  const fresh = jwt(now + 3600);
  const fake: typeof fetch = async (url, init) => {
    if (String(url).includes("oauth/token")) return new Response(JSON.stringify({ access_token: fresh, refresh_token: "R2" }), { status: 200 });
    if (new Headers(init?.headers).get("authorization") !== `Bearer ${fresh}`) return new Response("{}", { status: 400 });
    return new Response(response([{ text: "ok" }]).map((d) => `data: ${d}\n\n`).join(""), { status: 200 });
  };
  const transport = new DirectTransport({ file, url: "https://responses.test/v1/responses", fetch: fake });
  assert.equal((await session(transport).turn("a", "summary")).final, "ok");
  assert.match(readFileSync(file, "utf8"), /"refresh_token":"R2"/);
});

test("an expired token whose refresh fails stops the turn as a sign-in and is never sent", async () => {
  const jwt = (exp: number) => `h.${Buffer.from(JSON.stringify({ exp })).toString("base64url")}.s`;
  const file = path.join(mkdtempSync(path.join(tmpdir(), "nat20-token-")), "chatgpt.json");
  writeFileSync(file, JSON.stringify({ access_token: jwt(Math.floor(Date.now() / 1000) - 10), refresh_token: "R1", client_id: "oaiapp_1" }));
  let posts = 0;
  const fake: typeof fetch = async (url) => {
    if (String(url).includes("oauth/token")) return new Response("{}", { status: 400 });
    posts += 1;
    return new Response("{}", { status: 400 });
  };
  const transport = new DirectTransport({ file, url: "https://responses.test/v1/responses", fetch: fake });
  await assert.rejects(session(transport).turn("a", "summary"), LoginExpired);
  assert.equal(posts, 0, "the stale token is never sent");
});

test("a coded server error mid-stream and a rate limit that is not the plan's are tried again; an incomplete response is an answer", async () => {
  const failed = JSON.stringify({ type: "response.failed", response: { error: { code: "server_error", message: "boom" } } });
  const flaky = new FakeTransport((_b, n) => (n === 1 ? { events: [failed] } : n === 2 ? { events: [], status: 429, code: "rate_limit_exceeded" } : answer([{ text: "back" }])));
  assert.equal((await session(flaky).turn("x", "summary")).final, "back");
  assert.equal(flaky.bodies.length, 3);
  const incomplete = response([{ text: "half a line" }]).map((p) => p.replace('"response.completed"', '"response.incomplete"'));
  const cut = new FakeTransport(() => ({ events: incomplete }));
  assert.equal((await session(cut).turn("x", "summary")).final, "half a line");
  assert.equal(cut.bodies.length, 1);
});

test("a turn cut while its tools run runs none of the rest, and the caller hears it at once", async () => {
  const ran: string[] = [];
  let toolDone = false;
  const slow = [
    seatTool("roll_check", "Check.", { who: z.string(), skill: z.string() }, async () => {
      ran.push("roll_check");
      await new Promise((r) => setTimeout(r, 200));
      toolDone = true;
      return reply("r1");
    }),
    seatTool("narrate", "Tell.", { text: z.string() }, async () => {
      ran.push("narrate");
      return reply("told");
    }),
  ];
  const both = new FakeTransport((_b, n) => (n === 1 ? answer([{ call: "roll_check", args: { who: "bren", skill: "x" } }, { call: "narrate", args: { text: "t" } }]) : answer([{ text: "again" }])));
  const cut = session(both, { tools: slow, turnTimeoutMs: 50 });
  await assert.rejects(cut.turn("x", "summary"), TurnTimeout);
  assert.equal(toolDone, false, "the caller did not wait for the tool");
  await new Promise((r) => setTimeout(r, 250));
  assert.deepEqual(ran, ["roll_check"]);
  // The next turn's history answers both calls, the one never run included, or the API refuses it.
  assert.equal((await cut.turn("y", "summary")).final, "again");
  const input = both.bodies[1]!.input as Array<Record<string, unknown>>;
  const calls = input.filter((i) => i.type === "function_call").map((i) => i.call_id);
  const outputs = input.filter((i) => i.type === "function_call_output");
  assert.deepEqual(outputs.map((o) => o.call_id), calls);
  assert.deepEqual(outputs.map((o) => o.output), ["r1", NOT_RUN]);
});
