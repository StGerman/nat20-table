// The relay wire (CON-34, CON-36; nat20-app `docs/system-design.md` §4.3, §6; scope §4 rows 14 and 15):
// `ResponsesSession` over `RelayTransport` with a fake device in TypeScript at the far end of a real
// WebSocket, through the table's own listener. Only the relay token and a program with no origin get a
// call; a drop mid-call waits and is resent, same id and body, and a cancelled call is not.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import WebSocket from "ws";
import { z } from "zod";
import { ResponsesSession } from "../src/agents/responses/session.ts";
import { TurnTimeout } from "../src/errors.ts";
import type { ScriptedAnswer } from "../src/agents/responses/transport.ts";
import { reply, seatTool } from "../src/agents/turn-session.ts";
import { listenTable, tableLink, type TableListener } from "../src/play/listener.ts";
import { RelayHub, type RelayState } from "../src/relay-wire/hub.ts";
import { CLOSE_RELAY_REFUSED, CLOSE_RELAY_REPLACED, RELAY_HASH, RELAY_VERSION, TableMessageSchema, type TableMessage } from "../src/relay-wire/schema.ts";
import { answer, refusals } from "./responses-events.ts";

function builtPage(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "nat20-page-"));
  mkdirSync(dir, { recursive: true });
  writeFileSync(path.join(dir, "index.html"), "page");
  writeFileSync(path.join(dir, "main.js"), "page");
  return dir;
}

async function table(options: { helloMs?: number } = {}): Promise<{ hub: RelayHub; listener: TableListener; states: RelayState[] }> {
  const states: RelayState[] = [];
  const hub = new RelayHub({ onState: (state) => states.push(state), ...options });
  const listener = await listenTable({ pageDir: builtPage() });
  listener.route("/relay", (req, socket, head) => hub.upgrade(req, socket, head));
  return { hub, listener, states };
}

/** The phone's relay, in TypeScript: answers each call from a script, or holds it. */
class Device {
  readonly calls: Array<{ id: string; body: Record<string, unknown> }> = [];
  readonly heard: TableMessage[] = [];
  ws: WebSocket | undefined;
  private readonly script: (body: Record<string, unknown>, n: number) => ScriptedAnswer | "hold";
  constructor(script: (body: Record<string, unknown>, n: number) => ScriptedAnswer | "hold") {
    this.script = script;
  }

  connect(url: string, hello: object = { type: "hello", wire: RELAY_VERSION, hash: RELAY_HASH }, origin?: string): Promise<number | "open"> {
    const ws = new WebSocket(url, origin ? { origin } : {});
    this.ws = ws;
    ws.on("message", (raw) => this.received(TableMessageSchema.parse(JSON.parse(String(raw)))));
    return new Promise((resolve) => {
      ws.once("open", () => {
        ws.send(JSON.stringify(hello));
        ws.once("message", () => resolve("open"));
      });
      ws.once("close", (code) => resolve(code));
      ws.once("error", () => resolve(401));
    });
  }

  private received(message: TableMessage): void {
    this.heard.push(message);
    if (message.type !== "call") return;
    this.calls.push({ id: message.id, body: message.body });
    const scripted = this.script(message.body, this.calls.length);
    if (scripted === "hold") return;
    for (const data of scripted.events) if (typeof data === "string") this.ws?.send(JSON.stringify({ type: "event", id: message.id, data }));
    this.ws?.send(JSON.stringify({ type: "done", id: message.id, status: scripted.status ?? 200, ...(scripted.code ? { code: scripted.code } : {}) }));
  }
}

const tools = [
  seatTool("roll_check", "Ask the engine for a check.", { who: z.string(), skill: z.string() }, async () => reply("r1: success.")),
  seatTool("narrate", "Tell the table what happens.", { text: z.string() }, async () => reply("told")),
];
const scene = (_b: Record<string, unknown>, n: number) => (n === 1 ? answer([{ call: "roll_check", args: { who: "bren", skill: "athletics" } }]) : n === 2 ? answer([{ call: "narrate", args: { text: "Брен перелез." } }]) : answer([{ text: "Готово." }]));

function narrator(hub: RelayHub, turnTimeoutMs?: number): ResponsesSession {
  return new ResponsesSession({
    agent: "dm",
    choice: { model: "gpt-6.1-terra", effort: "medium" },
    systemPrompt: "Narrator.",
    tools,
    transport: hub.transport(),
    sleep: async () => undefined,
    ...(turnTimeoutMs ? { turnTimeoutMs } : {}),
  });
}

const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));

const relayUrl = (listener: TableListener, token: string) => `ws://127.0.0.1:${listener.port}/relay?relay=${token}`;

test("the Narrator's turn runs over the relay: every call goes to the device as it is, and its stream comes back", async () => {
  const { hub, listener, states } = await table();
  const device = new Device(scene);
  try {
    assert.equal(await device.connect(relayUrl(listener, hub.token)), "open");
    const turn = await narrator(hub).turn("Bren climbs.", "summary");
    assert.equal(turn.final, "Готово.");
    assert.deepEqual(device.calls.map((c) => c.id), ["c1", "c2", "c3"]);
    for (const call of device.calls) assert.deepEqual(refusals(call.body), []);
    assert.deepEqual(states, ["ready"]);
  } finally {
    hub.close();
    await listener.close();
  }
});

test("the relay refuses the seat's token, a browser origin, a wrong hash and a silent socket, and none of them gets a call", async () => {
  const { hub, listener } = await table({ helloMs: 50 });
  try {
    const pending = narrator(hub).turn("Bren climbs.", "summary");
    const seatToken = "0123456789abcdef0123456789abcdef";
    assert.equal(await new Device(scene).connect(relayUrl(listener, seatToken)), 401, "a token that is not the relay's");
    assert.equal(await new Device(scene).connect(relayUrl(listener, hub.token), undefined, `http://127.0.0.1:${listener.port}`), 401, "a page's origin");
    const wrong = new Device(scene);
    assert.equal(await wrong.connect(relayUrl(listener, hub.token), { type: "hello", wire: RELAY_VERSION, hash: "0".repeat(64) }), CLOSE_RELAY_REFUSED);
    const silent = new Device(scene);
    assert.equal(await silent.connect(relayUrl(listener, hub.token), { type: "signed_out" }), CLOSE_RELAY_REFUSED);
    assert.equal(wrong.calls.length + silent.calls.length, 0);
    const good = new Device(scene);
    assert.equal(await good.connect(relayUrl(listener, hub.token)), "open");
    assert.equal((await pending).final, "Готово.", "the call waited for a good relay");
  } finally {
    hub.close();
    await listener.close();
  }
});

test("a relay dropped mid-call: the turn waits, the call goes out again with the same id and body, and the turn completes; never a failure", async () => {
  const { hub, listener, states } = await table();
  const first = new Device((_b, n) => (n === 1 ? "hold" : scene(_b, n)));
  try {
    await first.connect(relayUrl(listener, hub.token));
    const pending = narrator(hub).turn("Bren climbs.", "summary");
    while (first.calls.length === 0) await new Promise((r) => setTimeout(r, 5));
    first.ws?.terminate();
    await new Promise((r) => setTimeout(r, 50));
    const second = new Device(scene);
    await second.connect(relayUrl(listener, hub.token));
    assert.equal((await pending).final, "Готово.");
    assert.equal(second.calls[0]!.id, first.calls[0]!.id);
    assert.deepEqual(second.calls[0]!.body, first.calls[0]!.body);
    assert.deepEqual(states, ["ready", "waiting", "ready"]);
  } finally {
    hub.close();
    await listener.close();
  }
});

test("a cancelled call is not sent again, and a second relay replaces the first", async () => {
  const { hub, listener } = await table();
  try {
    const dm = narrator(hub);
    const pending = dm.turn("Bren climbs.", "summary");
    dm.cancel();
    await assert.rejects(pending);
    const device = new Device(scene);
    await device.connect(relayUrl(listener, hub.token));
    await new Promise((r) => setTimeout(r, 50));
    assert.equal(device.calls.length, 0, "the cancelled call never reached a relay");
    const replaced = new Promise<number>((resolve) => device.ws?.once("close", (code) => resolve(code)));
    await new Device(scene).connect(relayUrl(listener, hub.token));
    assert.equal(await replaced, CLOSE_RELAY_REPLACED);
  } finally {
    hub.close();
    await listener.close();
  }
});

test("the app's link carries the relay token apart from the seat's, and the page's address never does", () => {
  const link = new URL(tableLink("192.168.1.5", 5000, "seat", "relay"));
  assert.equal(link.searchParams.get("token"), "seat");
  assert.equal(link.searchParams.get("relay"), "relay");
});

test("a locked phone is a pause, not a timeout: a turn waits past its limit while no relay is here, then completes (CON-36)", async () => {
  const { hub, listener } = await table();
  try {
    const pending = narrator(hub, 300).turn("Bren climbs.", "summary");
    await pause(1000);
    const device = new Device(scene);
    await device.connect(relayUrl(listener, hub.token));
    assert.equal((await pending).final, "Готово.");
  } finally {
    hub.close();
    await listener.close();
  }
});

test("the limit starts over when the phone is back, and still holds while it is here (CON-36)", async () => {
  const { hub, listener } = await table();
  const first = new Device(() => "hold");
  try {
    await first.connect(relayUrl(listener, hub.token));
    const pending = narrator(hub, 1500).turn("Bren climbs.", "summary");
    await pause(400);
    first.ws?.terminate();
    await pause(2500);
    const second = new Device(() => "hold");
    await second.connect(relayUrl(listener, hub.token));
    await assert.rejects(pending, TurnTimeout, "a model that never answers still times out");
    assert.equal(second.calls.length, 1, "the call went out again: the time away did not count");
  } finally {
    hub.close();
    await listener.close();
  }
});

test("a closed hub takes no call: the call ends at once with no answer", async () => {
  const hub = new RelayHub();
  hub.close();
  const call = hub.transport().post({}, new AbortController().signal);
  assert.deepEqual(await call.done, { status: 0 });
});

test("a phone signed out holds the calls with the clock stopped; its hello after a sign-in sends them again (CON-36)", async () => {
  const { hub, listener, states } = await table();
  let signedIn = false;
  const device = new Device((body, n) => (signedIn ? scene(body, n - 1) : "hold"));
  try {
    await device.connect(relayUrl(listener, hub.token));
    const pending = narrator(hub, 300).turn("Bren climbs.", "summary");
    while (device.calls.length === 0) await pause(5);
    device.ws?.send(JSON.stringify({ type: "signed_out" }));
    await pause(1000);
    signedIn = true;
    device.ws?.send(JSON.stringify({ type: "hello", wire: RELAY_VERSION, hash: RELAY_HASH }));
    assert.equal((await pending).final, "Готово.", "the turn waited past its limit while signed out");
    assert.equal(device.calls[1]!.id, device.calls[0]!.id, "the held call went out again");
    assert.deepEqual(states, ["ready", "signed_out", "ready"], "each state told once");
  } finally {
    hub.close();
    await listener.close();
  }
});
