// The Rust table keeps the table's state as the TS table does (CON-53): `cargo run -p xtask --
// state` plays scripts on `nat20_table::state`, and this test plays the same scripts on
// `TableState` in `state.ts` and holds the two against each other as values (design §7.2: key order
// aside, a left-out field the same as `null`). A script sets up a table over a stand-in engine that
// hands out one conformance fixture's log as the script releases it, then runs a seeded random
// walk of the state's calls: narration, questions, speech and declarations (to the table, a
// companion, oneself, someone else present, said once), notes, memories, collecting and
// committing, talk rounds, flushes with a limit and a hold, retries and spent decisions, combat
// on and off, the seat's own events and the echo of a number, the run's end, raised hands and
// run lines. Compared: each call's answer, the transcript (its time left out), the input
// records (the seat's own as values), what the seat was shown, the mentions sent, and the state's
// fields at the end. `$NAT20_XTASK` names a built xtask; otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import type { Event } from "@nat20-table/engine-client";
import type { GameEngine } from "../src/engine.ts";
import type { CardRu } from "../src/pack/campaign.ts";
import { REPO } from "../src/paths.ts";
import { SeatNames } from "../src/table/seat-lines.ts";
import { TableState } from "../src/table/state.ts";
import { Transcript } from "../src/table/transcript.ts";
import type { PlayerIntent, Seat, TableEvent } from "../src/table/types.ts";
import { UI_WORDS } from "../src/table/words.ts";

type Step = Record<string, unknown> & { op: string };

interface Script {
  lang: "en" | "ru";
  human: string | null;
  seated: boolean;
  players: string[];
  max_retries: number | null;
  refuse_narration: string[];
  refuse_speech: string[];
  roster: Array<{ id: string; names: string[] }>;
  cards: Record<string, { text_ru: string | null; choices: Record<string, string | null> }>;
  events: Event[];
  steps: Step[];
}

/** Each fixture's log: its events by `seq`, once each, in order. */
function fixtureLogs(): Array<{ file: string; events: Event[] }> {
  const dir = path.join(REPO, "contract/fixtures");
  return readdirSync(dir)
    .sort()
    .map((file) => {
      const bySeq = new Map<number, Event>();
      const walk = (o: unknown): void => {
        if (Array.isArray(o)) return o.forEach(walk);
        if (!o || typeof o !== "object") return;
        const r = o as Record<string, unknown>;
        if ("seq" in r && "visibility" in r && "text" in r && "kind" in r) {
          if (!bySeq.has(r.seq as number)) bySeq.set(r.seq as number, r as unknown as Event);
          return;
        }
        Object.values(r).forEach(walk);
      };
      for (const line of readFileSync(path.join(dir, file), "utf8").split("\n")) {
        if (!line.trim()) continue;
        try {
          walk(JSON.parse(line));
        } catch {
          // A fixture's comment line.
        }
      }
      return { file, events: [...bySeq.values()].sort((a, b) => a.seq - b.seq) };
    })
    .filter((f) => f.events.length >= 8);
}

/** A seeded random number generator (mulberry32). */
function random(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function script(events: Event[], seed: number): Script {
  const rnd = random(seed);
  const pick = <T,>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]!;
  const lang = seed % 2 === 0 ? "en" : "ru";
  const actors = new Map<string, number>();
  for (const e of events) if (e.kind === "turn_start") actors.set(e.actor, (actors.get(e.actor) ?? 0) + 1);
  const ranked = [...actors.entries()].sort((a, b) => b[1] - a[1]).map(([a]) => a);
  const noHuman = seed % 7 === 3;
  const human = noHuman ? null : (ranked[0] ?? "bren");
  const players = [...ranked.slice(1, 3), "ilsa"].filter((p, i, all) => p !== human && all.indexOf(p) === i);
  const party = [...(human ? [human] : []), ...players];
  const rolls = events.flatMap((e) => (e.kind === "roll" ? [e.roll.id] : []));
  const cardIds = [...new Set(events.flatMap((e) => (e.kind === "card_shown" ? [e.card] : [])))];
  const choiceIds = [...new Set(events.flatMap((e) => (e.kind === "card_drawn" ? e.choices.map((c) => c.id) : [])))];
  const cards = Object.fromEntries(
    cardIds.map((id, i) => [
      id,
      { text_ru: i % 3 === 2 ? null : `Карта ${id}: мост и мытарь в тулупе.`, choices: Object.fromEntries(choiceIds.map((c, j) => [c, j % 2 ? null : `«${c}» по-русски`])) },
    ]),
  );
  const roll = () => (rolls.length > 0 && rnd() < 0.8 ? pick(rolls) : "r9999");
  const words = ["The lane is quiet", "Осрик кивает", "Xena waits by the door", "Osric counts the coins", "Her HP drops", "AC 17 holds", "Two lines\nand a second", "Ильса, твой ход", "Bren says nothing"];
  const line = () => `${pick(words)} [${roll()}]${rnd() < 0.3 ? ` and [${roll()}]` : ""}.`;
  const target = () => pick([undefined, undefined, ...party, " ilsa ", "", "odda_vell", "Old Tam"]);
  const speaker = () => pick([...party, ...party, "odda_vell"]);
  const seats = ["dm", ...party];
  const awaitings = [{ kind: "none" }, { kind: "action", prompt_id: "p1", actor: party[0] ?? "ilsa" }];
  const intents: PlayerIntent[] = [
    { kind: "option", number: 1 },
    { kind: "option", number: 2 },
    { kind: "option", number: 9 },
    { kind: "reaction", take: true },
    { kind: "reaction", take: false },
    { kind: "back" },
    { kind: "command", name: "sheet" },
    { kind: "text", text: "I wait." },
  ];
  const tableEvents: TableEvent[] = [
    { kind: "options", lines: ["1. Strike", "2. Dodge", "3. Wait"], choices: [] } as unknown as TableEvent,
    { kind: "reaction", summary: "The goblin runs past you.", options: ["Strike it", "Let it go"] },
    { kind: "question", text: "What do you do?" },
    { kind: "end", text: "The run is over." },
    { kind: "said", intent: { kind: "option", number: 1 }, text: "1. Strike" },
    { kind: "narration", speaker: "dm", text: "It falls [r1]." },
  ];
  const steps: Step[] = [];
  let released = 0;
  const n = 70 + Math.floor(rnd() * 50);
  const gate = "We hold the gate.";
  for (let i = 0; i < n; i++) {
    // The human's own words, which a later input record quotes, a line twice.
    if (i === 3 && human) steps.push({ op: "speak", from: human, text: `${gate}\n${gate}` });
    const r = rnd();
    if (r < 0.14) {
      released = Math.min(events.length, released + 1 + Math.floor(rnd() * 6));
      steps.push({ op: "release", n: released });
    } else if (r < 0.26) steps.push({ op: "narrate", text: line(), ...(rnd() < 0.3 ? { to: target() } : {}) });
    else if (r < 0.3) steps.push({ op: "ask", text: line() });
    else if (r < 0.42) steps.push({ op: "speak", from: speaker(), text: line(), ...(rnd() < 0.5 ? { to: target() } : {}), ...(rnd() < 0.2 ? { once: true } : {}) });
    else if (r < 0.47) steps.push({ op: "declare", from: speaker(), text: line() });
    else if (r < 0.51) steps.push({ op: "note", player: pick([...players, "nobody"]), kind: pick(["fact", "plan", "bond", "rumour"]), text: line() });
    else if (r < 0.53) steps.push({ op: "remember", text: line() });
    else if (r < 0.55) steps.push({ op: "collect" });
    else if (r < 0.58) steps.push({ op: "commit" });
    else if (r < 0.6) steps.push({ op: "begin_talk" });
    else if (r < 0.62) steps.push({ op: "talk" });
    else if (r < 0.63) steps.push({ op: "take_narrations" });
    else if (r < 0.64) steps.push({ op: "take_addresses" });
    else if (r < 0.7) steps.push({ op: "flush" });
    else if (r < 0.72) steps.push({ op: "flush_limit", seq: rnd() < 0.5 ? null : (events[Math.max(0, released - 2)]?.seq ?? null) });
    else if (r < 0.74) steps.push({ op: "hold", kind: rnd() < 0.5 ? null : pick(["roll", "turn_start", "attack", "damage", "card_drawn"]) });
    else if (r < 0.77) steps.push({ op: "retry", seat: pick(seats), why: "refused: try again" });
    else if (r < 0.78) steps.push({ op: "spend", seat: pick(seats) });
    else if (r < 0.8) steps.push({ op: "reset", seat: pick(seats) });
    else if (r < 0.81) steps.push({ op: "exhausted", seat: pick(seats) });
    else if (r < 0.84) steps.push({ op: "observe", awaiting: pick(awaitings) });
    else if (r < 0.87) steps.push({ op: "show", event: pick(tableEvents), ...(rnd() < 0.3 ? { typed: true } : {}) });
    else if (r < 0.89) steps.push({ op: "echo", intent: pick(intents) });
    else if (r < 0.9) steps.push({ op: "end", reason: pick(["the mill is quiet", "time is up"]), ...(rnd() < 0.5 ? { stop: pick(["time_limit", "operator", "crash"]) } : {}) });
    else if (r < 0.92) steps.push({ op: "hand", handle: speaker(), word: pick(["wait", "speak"]), said: pick(["", "I have a plan", "AC 17 here"]) });
    else if (r < 0.94)
      steps.push({
        op: "log",
        kind: pick(["fallback", "error", "system", "intent"]),
        text: line(),
        ...(rnd() < 0.6 ? { speaker: pick(["dm", "table", ...party]) } : {}),
        ...(rnd() < 0.5 ? { cause: pick(["retries", "timeout", "cut_after_narration", "unmapped"]) } : {}),
        ...(rnd() < 0.3 ? { decision: pick(["p3", "explore:2", ""]) } : {}),
        ...(rnd() < 0.3 ? { wake: pick(["narrate", "scene_open", "summary"]) } : {}),
        ...(rnd() < 0.3 ? { narrated: rnd() < 0.5 } : {}),
      });
    else if (r < 0.95) steps.push({ op: "drain", player: pick([...players, "nobody"]) });
    else if (r < 0.96) steps.push({ op: "drain_dm" });
    else if (r < 0.965) steps.push({ op: "tell_dm", line: line() });
    else if (r < 0.975) steps.push({ op: "fight_open", on: rnd() < 0.5 });
    else if (r < 0.985) steps.push({ op: "wake", wake: pick([null, "narrate", "table_turn"]) });
    else if (r < 0.993) steps.push({ op: "input", seat: pick(party.length ? party : ["ilsa"]), text: `${human ?? "bren"} says: ${gate}\n${gate}\n${gate}\nand more`, ...(rnd() < 0.3 ? { human: true } : {}) });
    else if (r < 0.997) steps.push({ op: "guarded", text: line() });
    else steps.push({ op: "narration_refused", text: line() });
  }
  steps.push({ op: "release", n: events.length }, { op: "flush_limit", seq: null }, { op: "hold", kind: null }, { op: "commit" }, { op: "flush" });
  return {
    lang,
    human,
    seated: seed % 11 !== 5,
    players,
    max_retries: seed % 5 === 1 ? 1 : null,
    refuse_narration: ["HP"],
    refuse_speech: ["AC", "17"],
    roster: [
      { id: "osric", names: ["Osric", "Осрик"] },
      { id: "xena", names: ["Xena"] },
    ],
    cards,
    events,
    steps,
  };
}

/** Plays a script on the TS table. */
async function playTs(s: Script, dir: string, k: number) {
  const cursors = new Map<string, number>();
  const mentions: string[][] = [];
  let released = 0;
  const engine = {
    get logHead() {
      return released;
    },
    async newEvents(_viewer: string, reader: string) {
      const from = cursors.get(reader) ?? 0;
      cursors.set(reader, released);
      return s.events.slice(Math.min(from, released), released);
    },
    async request(_viewer: string, command: { cmd: string; npcs: string[] }) {
      mentions.push(command.npcs);
      const refused = command.npcs.some((n) => n.startsWith("x"));
      return refused ? { ok: false, error: { code: "unknown_creature", message: "nobody by that name" }, events: [], awaiting: { kind: "none" }, log_head: released } : { ok: true, events: [], awaiting: { kind: "none" }, log_head: released };
    },
  };
  const seat: unknown[] = [];
  const seatObject: Seat = {
    handle: s.human ?? "",
    show: (event) => seat.push(JSON.parse(JSON.stringify(event))),
    ask: async () => ({ kind: "back" }),
    unnarrated: () => seat.push("unnarrated"),
  };
  const guard = (words: string[]) => (text: string) => {
    const w = words.find((w) => text.includes(w));
    return w === undefined ? undefined : `it names ${w}`;
  };
  const inputsFile = path.join(dir, `inputs-${k}.jsonl`);
  const cards = new Map<string, CardRu>(Object.entries(s.cards).map(([id, c]) => [id, { ...(c.text_ru !== null ? { text_ru: c.text_ru } : {}), choices: c.choices } as unknown as CardRu]));
  const state = new TableState({
    engine: engine as unknown as GameEngine,
    ...(s.human !== null ? { human: s.human } : {}),
    players: s.players,
    ...(s.seated ? { seat: seatObject } : {}),
    transcript: new Transcript(undefined, () => engine.logHead, () => ""),
    inputsFile,
    narrationGuard: guard(s.refuse_narration),
    speechGuard: guard(s.refuse_speech),
    ...(s.max_retries !== null ? { maxRetries: s.max_retries } : {}),
    names: new SeatNames(s.lang),
    cards,
  });
  state.roster = s.roster;
  const results: unknown[] = [];
  const str = (step: Step, key: string) => (step[key] as string | undefined) ?? "";
  const attempt = async (run: () => Promise<unknown>) => {
    try {
      return await run();
    } catch (e) {
      return { error: String(e) };
    }
  };
  for (const step of s.steps) {
    let result: unknown = null;
    switch (step.op) {
      case "release":
        released = Math.min(step.n as number, s.events.length);
        break;
      case "narrate":
        result = await attempt(() => state.narrate(str(step, "text"), step.to as string | undefined));
        break;
      case "ask":
        result = await attempt(() => state.askHuman(str(step, "text")));
        break;
      case "speak":
        result = await attempt(() => state.speak(str(step, "from"), str(step, "text"), step.to as string | undefined, (step.once as boolean | undefined) ?? false));
        break;
      case "declare":
        result = await attempt(() => state.declare(str(step, "from"), str(step, "text")));
        break;
      case "note":
        result = state.note(str(step, "player"), str(step, "kind") as never, str(step, "text"));
        break;
      case "remember":
        result = state.remember(str(step, "text"));
        break;
      case "collect":
        state.collect();
        break;
      case "commit":
        await state.commit();
        break;
      case "begin_talk":
        state.beginTalk();
        break;
      case "talk": {
        const t = state.talkSoFar();
        result = { spoke: t.spoke, declared: t.declared, shown: t.firstLineMs !== undefined };
        break;
      }
      case "take_narrations":
        result = state.takeNarrations();
        break;
      case "take_addresses":
        result = state.takeAddresses().map((a) => ({ from: a.from, to: a.to }));
        break;
      case "flush":
        await state.flush();
        break;
      case "flush_limit":
        state.flushLimit = (step.seq as number | null) ?? undefined;
        break;
      case "hold": {
        const kind = step.kind as string | null;
        state.hold = kind === null ? undefined : (e: Event) => e.kind === kind;
        break;
      }
      case "retry":
        state.retry(str(step, "seat"), str(step, "why"));
        break;
      case "spend":
        state.spend(str(step, "seat"));
        break;
      case "reset":
        state.resetRetries(str(step, "seat"));
        break;
      case "exhausted":
        result = state.exhausted(str(step, "seat"));
        break;
      case "observe":
        state.awaiting = step.awaiting as never;
        break;
      case "show":
        state.show(JSON.parse(JSON.stringify(step.event)) as TableEvent, (step.typed as boolean | undefined) ?? false);
        break;
      case "echo":
        result = state.echo(step.intent as PlayerIntent, UI_WORDS[s.lang]);
        break;
      case "end":
        state.end(str(step, "reason"), step.stop as never);
        break;
      case "hand":
        state.logHand(str(step, "handle"), str(step, "word"), str(step, "said"));
        break;
      case "log": {
        const about = Object.fromEntries(["cause", "decision", "wake", "narrated"].filter((k) => step[k] !== undefined).map((k) => [k, step[k]]));
        state.log(step.kind as never, str(step, "text"), (step.speaker as string | undefined) ?? "table", about);
        break;
      }
      case "drain":
        result = state.drainInbox(str(step, "player"));
        break;
      case "drain_dm":
        result = state.drainDmInbox();
        break;
      case "tell_dm":
        state.tellDm(str(step, "line"));
        break;
      case "fight_open":
        state.fightOpen = step.on as boolean;
        break;
      case "wake":
        state.dmWake = (step.wake as never) ?? undefined;
        break;
      case "input":
        state.recordInput(str(step, "seat"), str(step, "text"), (step.human as boolean | undefined) ?? false);
        break;
      case "guarded":
        result = state.guarded(str(step, "text")) ?? null;
        break;
      case "narration_refused":
        result = state.narrationRefused(str(step, "text")) ?? null;
        break;
      default:
        throw new Error(`unknown step ${step.op}`);
    }
    results.push(result ?? null);
  }
  const card = state.cardOnSeat;
  let inputs: unknown[] = [];
  try {
    inputs = readFileSync(inputsFile, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
  } catch {
    // Nothing was recorded.
  }
  return {
    results,
    transcript: state.transcript.records.map(({ at: _at, ...r }) => r),
    inputs,
    seat,
    mentions,
    state: {
      narrated_to: state.narratedTo,
      narrated_to_human: state.narratedToHuman,
      dm_to_human: state.dmToHuman,
      fight_lines: state.fightLines,
      heard: state.heard,
      recent: state.recent,
      card: card ? { id: card.id, target: card.target, text: card.text, choices: Object.fromEntries(card.choices), own_move: card.ownMove } : null,
      question: state.question,
      ended: state.ended,
      stop: state.stop,
      wake_narrated: state.wakeNarrated,
      dm_memory: state.dmMemory,
      notes: Object.fromEntries(state.notes),
      fight_narrations: state.fightNarrations,
    },
  };
}

/** A value with its keys sorted and its `null`s and `undefined`s left out (design §7.2); an input record's text that is JSON read as a value. */
function normal(value: unknown, inInput = false): unknown {
  if (Array.isArray(value)) return value.map((v) => (v === undefined ? null : normal(v, inInput)));
  if (value && typeof value === "object") {
    const out: Record<string, unknown> = {};
    for (const key of Object.keys(value).sort()) {
      let v = (value as Record<string, unknown>)[key];
      if (v === null || v === undefined) continue;
      if (inInput && key === "text" && typeof v === "string" && v.startsWith("{")) v = JSON.parse(v);
      out[key] = normal(v, false);
    }
    return out;
  }
  return value;
}

test("the Rust table keeps the table's state as the TS table does", async () => {
  const logs = fixtureLogs();
  const scripts: Script[] = [];
  for (let seed = 1; seed <= 160; seed++) scripts.push(script(logs[seed % logs.length]!.events, seed));
  const dir = mkdtempSync(path.join(tmpdir(), "state-parity-"));
  const ts: Array<Record<string, unknown>> = [];
  for (const [k, s] of scripts.entries()) ts.push(await playTs(s, dir, k));
  rmSync(dir, { recursive: true, force: true });

  const binary = process.env.NAT20_XTASK;
  const input = JSON.stringify(scripts);
  const run = binary
    ? spawnSync(binary, ["state"], { cwd: REPO, encoding: "utf8", input, maxBuffer: 1 << 28 })
    : spawnSync("cargo", ["run", "--quiet", "--locked", "-p", "xtask", "--", "state"], { cwd: REPO, encoding: "utf8", input, maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, `xtask state failed: ${run.error?.message ?? run.stderr}`);
  const rust = JSON.parse(run.stdout) as Array<Record<string, unknown>>;
  assert.equal(rust.length, scripts.length);
  let shown = 0;
  let lines = 0;
  scripts.forEach((s, k) => {
    const [r, t] = [rust[k]!, ts[k]! as Record<string, unknown>];
    const at = `script ${k + 1} (${s.lang}, human ${s.human}, ${s.events.length} events)`;
    for (const key of ["transcript", "seat", "mentions", "state"]) assert.deepEqual(normal(r[key]), normal(t[key]), `${at}: ${key}`);
    assert.deepEqual(normal(r.inputs, true), normal(t.inputs, true), `${at}: inputs`);
    (t.results as unknown[]).forEach((v, i) => assert.deepEqual(normal((r.results as unknown[])[i]), normal(v), `${at}: step ${i + 1} ${JSON.stringify(s.steps[i])}`));
    shown += (t.seat as unknown[]).length;
    lines += (t.transcript as unknown[]).length;
  });
  // The walk reaches the seat and the transcript, not only refusals.
  assert.ok(shown > 2000 && lines > 5000, `seat events ${shown}, transcript lines ${lines}`);
});
