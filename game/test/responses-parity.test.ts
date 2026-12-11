// The Rust Responses session against the TS one (CON-50, design rust-table-design §7.3): the TS
// session plays a made-up case over a scripted model and records every call; `cargo run -p xtask --
// responses replay` plays the same case on the Rust session over that recording. Every body Rust
// posts must find its recorded match by key (bodies are sent with their keys sorted on both tables),
// and both must come out with the same turns, usage records and tool calls. The case is synthetic
// (made-up instructions and tools, never a scene: Stas, 2026-12-07 and 2026-12-11) and the recording
// is made fresh on each run. `$NAT20_XTASK` names a built xtask; otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { z } from "zod";
import { RecordingTransport, readRecording } from "../src/agents/responses/record.ts";
import { ResponsesSession } from "../src/agents/responses/session.ts";
import { functionTool } from "../src/agents/responses/tools.ts";
import { FakeTransport, RESTART, type ScriptedAnswer } from "../src/agents/responses/transport.ts";
import { reply, seatTool, type CallToolResult } from "../src/agents/turn-session.ts";
import type { UsageLog, UsageRecord } from "../src/usage.ts";
import { REPO } from "../src/paths.ts";
import { response } from "./responses-events.ts";

interface Answer {
  text: string;
  isError?: boolean;
  settlesAs?: string;
}

/** What each tool answers, in order. */
const ANSWERS: Record<string, Answer[]> = {
  look: [{ text: "Мельница молчит." }, { text: "Тихо." }],
  say: [{ text: "said" }, { text: "said again" }, { text: "no one hears", isError: true }],
  narrate: [{ text: "told" }, { text: "told", settlesAs: "narrate" }],
  pick: [{ text: "picked", settlesAs: "narrate" }],
};

/** Made-up tools: a float bound, non-Latin text and nested fields in their schemas. */
const SHAPES = {
  // "ｚ" (U+FF5A) sorts before "𝑥" (U+1D465) by code point and after it by UTF-16 unit.
  look: { "где": z.string().describe("Место, по-русски."), far: z.number().min(0.5).max(2.25).optional(), "ｚ": z.string().optional(), "𝑥": z.string().optional() },
  say: { to: z.array(z.enum(["all", "bren"])), text: z.string(), loud: z.boolean().optional() },
  narrate: { text: z.string(), mood: z.object({ dark: z.number(), tone: z.string() }).optional() },
  pick: { card: z.string(), reason: z.string() },
};

const SYSTEM = "You are a made-up test seat. Ты — проверка.";
const SETTLE = { narrate: ["narrate"], drain: ["narrate"] };
const STOP = { narrate: ["narrate"] };
const TURNS = [
  { message: "Скажи что-нибудь.", purpose: "talk" },
  { message: "Look, then speak twice.", purpose: "act" },
  { message: "Tell it.", purpose: "narrate" },
  { message: "Try again.", purpose: "act" },
  { message: "Pick and go on.", purpose: "drain" },
  { message: "Ещё раз.", purpose: "talk" },
];

/** The model's script, by call number: every branch of the session's loop once. */
function script(_body: Record<string, unknown>, n: number): ScriptedAnswer {
  const steps: ScriptedAnswer[] = [
    // talk: text only.
    { events: response([{ text: "Здесь." }]) },
    // act: one tool with a float, then two calls side by side, then text.
    { events: response([{ reasoning: "enc-a" }, { call: "look", args: { "где": "у мельницы", far: 1.5 } }]) },
    { events: response([{ call: "say", args: { to: ["all"], text: "Эй!" } }, { call: "say", args: { to: ["bren"], text: "Тише.", loud: false } }]) },
    { events: response([{ text: "Done." }, { text: "  " }]) },
    // narrate: a settling, stopping call after a reasoning item.
    { events: response([{ reasoning: "enc-n" }, { call: "narrate", args: { text: "Ветер.", mood: { dark: 0.25, tone: "grey" } } }]) },
    // act again: a server error, tried again; a relay restart; an unknown tool, arguments that are
    // not JSON and a refused call; then text.
    { events: [], status: 500 },
    { events: [...response([{ text: "lost" }]).slice(0, 2), RESTART, ...response([{ call: "fly", args: {} }, { call: "say", args: { to: ["all"], text: "?" } }])] },
    { events: response([{ call: "look", args: { "где": "x" } }]).map((e) => e.replace('\\"x\\"', "nope")) },
    { events: response([{ text: "Ладно." }]) },
    // drain: a pick that settles as narrate, then the loop goes on to its end.
    { events: response([{ call: "pick", args: { card: "wolves", reason: "night" } }]) },
    { events: response([{ call: "narrate", args: { text: "Волки." } }]) },
    { events: response([{ text: "Конец." }]) },
    // talk, asked while the drain still runs: waits for it, then text.
    { events: response([{ text: "Снова." }]) },
  ];
  return steps[n - 1] ?? { events: response([{ text: "extra" }]) };
}

function tools(heard: unknown[]) {
  const queues = Object.fromEntries(Object.entries(ANSWERS).map(([name, list]) => [name, [...list]]));
  return Object.entries(SHAPES).map(([name, shape]) =>
    seatTool(name, `The made-up ${name} tool.`, shape, async (args) => {
      heard.push({ tool: name, args });
      const next = queues[name]!.shift();
      if (!next) return reply(`${name}: no answer left`, true);
      const result: CallToolResult = reply(next.text, next.isError === true);
      return next.settlesAs ? { ...result, _meta: { settles_as: next.settlesAs } } : result;
    }),
  );
}

/** A record without its times, which no two runs share. */
function untimed(record: UsageRecord): Record<string, unknown> {
  const { wall_ms: _w, ttft_ms: _t, tool_ms: _m, waited_ms: _x, at: _a, calls, ...rest } = record;
  return { ...rest, calls: (calls ?? []).map((call) => ({ n: call.n, tools: call.tools })) };
}

test("the Rust session posts the TS session's bodies and comes out with its turns, records and tool calls", async () => {
  const dir = mkdtempSync(path.join(tmpdir(), "responses-parity-"));
  const file = path.join(dir, "responses.jsonl");
  const heard: unknown[] = [];
  const records: UsageRecord[] = [];
  const session = new ResponsesSession({
    agent: "probe",
    choice: { model: "gpt-6.1-terra", effort: "medium" },
    systemPrompt: SYSTEM,
    tools: tools(heard),
    settleOn: SETTLE,
    stopOn: STOP,
    transport: new RecordingTransport(new FakeTransport(script), () => file),
    sleep: async () => undefined,
    usage: { add: (record: UsageRecord) => void records.push(record) } as unknown as UsageLog,
  });
  const results: unknown[] = [];
  for (const turn of TURNS) {
    try {
      const r = await session.turn(turn.message, turn.purpose);
      results.push({ text: r.text, final: r.final, outcome: r.usage.outcome });
    } catch (error) {
      results.push({ error: error instanceof Error ? error.message : String(error) });
    }
  }
  await session.close();
  const recorded = readRecording(file);
  assert.equal(recorded.length, 13, "every step of the script was called once");
  assert.ok(recorded.some((c) => c.restarts === 1) && recorded.some((c) => c.end.status === 500), "the case holds a restart and a retry");
  for (const call of recorded) assert.equal(JSON.stringify(call.body), JSON.stringify(sortedCopy(call.body)), `call ${call.n}: the body went out with its keys sorted by code point`);

  const casePath = path.join(dir, "case.json");
  const tools_ = Object.entries(SHAPES).map(([name, shape]) => functionTool(seatTool(name, `The made-up ${name} tool.`, shape, async () => reply(""))));
  writeFileSync(
    casePath,
    JSON.stringify({ agent: "probe", model: "gpt-6.1-terra", effort: "medium", systemPrompt: SYSTEM, settleOn: SETTLE, stopOn: STOP, tools: tools_, answers: ANSWERS, turns: TURNS }),
  );
  const binary = process.env.NAT20_XTASK;
  const args = ["responses", "replay", casePath, file];
  const run = binary
    ? spawnSync(binary, args, { cwd: REPO, encoding: "utf8" })
    : spawnSync("cargo", ["run", "--quiet", "--locked", "-p", "xtask", "--", ...args], { cwd: REPO, encoding: "utf8" });
  assert.equal(run.status, 0, `xtask responses replay failed: ${run.error?.message ?? run.stderr}`);
  const rust = JSON.parse(run.stdout) as { results: unknown[]; usage: UsageRecord[]; heard: unknown[]; report: Record<string, unknown>; stops: string[]; bodies: string[] };

  assert.deepEqual(rust.stops, [], "every Rust body found its recorded call");
  assert.deepEqual(rust.report, { answered: 13, cut: 0, unrecorded: 0, unused: 0 });
  // The key sorts, so it cannot see key order: the text each table sent is held side by side too.
  assert.deepEqual(rust.bodies, recorded.map((call) => JSON.stringify(call.body)), "Rust sends every body as the text TS sent");
  assert.deepEqual(rust.results, results);
  assert.deepEqual(rust.usage.map(untimed), records.map(untimed));
  assert.deepEqual(rust.heard, heard.map((h) => ({ tool: (h as { tool: string }).tool, args: (h as { args: unknown }).args })));

  // The oracle reads the same recording with no case at all: it splits it into chains, reads the
  // turns, stops and refusals from the recording's shape, and must find every body again.
  const oracleArgs = ["responses-oracle", file];
  const oracle = binary
    ? spawnSync(binary, oracleArgs, { cwd: REPO, encoding: "utf8" })
    : spawnSync("cargo", ["run", "--quiet", "--locked", "-p", "xtask", "--", ...oracleArgs], { cwd: REPO, encoding: "utf8" });
  assert.equal(oracle.status, 0, `xtask responses-oracle failed: ${oracle.stdout}${oracle.stderr}`);
  const read = JSON.parse(oracle.stdout) as { report: Record<string, unknown>; chains: Array<{ turns: number; calls: number }> };
  assert.deepEqual(read.report, { answered: 13, cut: 0, unrecorded: 0, unused: 0 });
  assert.deepEqual(read.chains.map((c) => [c.calls, c.turns]), [[13, TURNS.length]]);
});

/** A deep copy with keys sorted by code point, to hold the sent body against. */
function sortedCopy(value: unknown): unknown {
  return Array.isArray(value)
    ? value.map(sortedCopy)
    : value !== null && typeof value === "object"
      ? Object.fromEntries(Object.keys(value).sort(codePoints).map((key) => [key, sortedCopy((value as Record<string, unknown>)[key])]))
      : value;
}

/** Compares two strings code point by code point, written apart from the table's own sort. */
function codePoints(a: string, b: string): number {
  const x = [...a].map((c) => c.codePointAt(0)!);
  const y = [...b].map((c) => c.codePointAt(0)!);
  for (let i = 0; i < Math.min(x.length, y.length); i++) if (x[i] !== y[i]) return x[i]! - y[i]!;
  return x.length - y.length;
}
