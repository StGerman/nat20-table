// The Rust table runs the table's small rules as the TS table does (CON-53): `cargo run -p xtask --
// rules` runs each call with `nat20_table`'s `floor`, `mentions`, `reactions`, `fallen`,
// `fight_words` and `guide`, and this test holds every result against the TS functions. Hand
// answers and named lines are built from parts that reach each branch of their patterns (quotes,
// stars, JavaScript's white space, case, a word run on); the fight rules run on every conformance
// fixture's own events and action options, each fixture's events in batches, its rolls also as
// critical hits, and its options also as each kind of lift; the fight words on lines drawn from a
// seeded mix of words. `$NAT20_XTASK` names a built xtask; otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import type { ActionCost, ActionOption, Event, TurnBudget } from "@nat20-table/engine-client";
import { REPO } from "../src/paths.ts";
import { isFallen, lifts, liftsOn, turnOutcome } from "../src/table/fallen.ts";
import { repeatedWords, usedWordsLine } from "../src/table/fight-words.ts";
import { handAnswer, handOff, namedIn as floorNamedIn, speakingOrder, type Address, type Hand } from "../src/table/floor.ts";
import { cardText, costText } from "../src/table/guide.ts";
import { namedIn as mentionsNamedIn, type RosterNames } from "../src/table/mentions.ts";
import { doerAfter, mayReact, triggerIn } from "../src/table/reactions.ts";
import { UI_WORDS } from "../src/table/words.ts";

type Call = { fn: string; args: Record<string, unknown> };

/** A seeded generator, so a failure repeats. */
function seeded(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s * 1664525 + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}
const random = seeded(20261211);
const pick = <T>(list: readonly T[]): T => list[Math.floor(random() * list.length)];

/** What the fixtures carry, file by file: every event in order, every action option, every turn budget. */
function fixtures(): Array<{ events: Event[]; options: ActionOption[]; budgets: TurnBudget[] }> {
  const dir = path.join(REPO, "contract/fixtures");
  return readdirSync(dir)
    .sort()
    .map((file) => {
      const found = { events: [] as Event[], options: [] as ActionOption[], budgets: [] as TurnBudget[] };
      const walk = (o: unknown): void => {
        if (Array.isArray(o)) return o.forEach(walk);
        if (!o || typeof o !== "object") return;
        const r = o as Record<string, unknown>;
        if ("seq" in r && "visibility" in r && "kind" in r) found.events.push(r as unknown as Event);
        else if ("option_id" in r && "cost" in r && "targets" in r) found.options.push(r as unknown as ActionOption);
        else if ("movement_ft" in r && "speed_ft" in r && "action" in r) found.budgets.push(r as unknown as TurnBudget);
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
      return found;
    });
}

const PLAYERS = ["torva", "maren", "ilsa"];
const NAMES: Record<string, string[]> = {
  torva: ["torva", "Torva", "Торва", "Торвы", "Торве", "Торву", "Торвой"],
  maren: ["maren", "Maren", "Марен"],
  ilsa: ["ilsa", "Ilsa", "Ильса", "Ильсы", "Ильсе", "Ильсу", "Ильсой"],
};

function floorCalls(): Call[] {
  const calls: Call[] = [];
  const opens = ["", "  ", '"', "“", "**", " ", "﻿", "\u0085", "* “ "];
  const words = ["SPEAK", "speak", "Both", "ACT", "act", "pass", "ACTION", "PASSED", "ACT_", "SPEAK1", "ſpeak", "BOTH—"];
  const marks = ["", ":", " -", " —", ",", ".", "*:", '"', "” :", "–"];
  const tails = [
    "",
    " why",
    " Марен перевязывает Снитта. — Пусть будет должен.",
    " Torva waits!? then more",
    "\nline two\n\nthree",
    " a…  b",
    ' end"* ',
    " ...",
    " x.\u0085y",
    " Ильса молча записывает имя.\nэто важно",
    " Hi. there and﻿on",
    "**",
    "! Ильса ждёт.",
  ];
  for (const open of opens) for (const word of words) for (const mark of marks) for (const tail of tails) calls.push({ fn: "handAnswer", args: { text: `${open}${word}${mark}${tail}` } });

  const forms = [...Object.values(NAMES).flat(), "ТОРВА", "ильсу", "MAREN"];
  const before = ["", "— ", "«", "Скажи ", "Двор пуст. ", "у ", "Осрик кивает: «", "(", "Хм… ", "Брен, ", "x_", "\u0345"];
  const after = [", что ты видишь?", "!", " читает табличку.", ".", ", присев у двери, читает табличку.", "ович стоит.", "_x, ты?", "? ", ", ты видишь табличку.", "»", ", лишь кивает.", " и Марен, за мной!", "\u0345, ты?"];
  const texts = [
    ...Array.from({ length: 600 }, () => `${pick(before)}${pick(forms)}${pick(after)}`),
    "Староста хмурится. Что скажешь, Ильса.",
    "Что видишь, Ильса.",
    "Бертил берёт хлеб у Марен, долго молчит.",
    "У ворот стоят Торва, Марен, Ильса.",
    "Torva, Maren and Ilsa follow the reeve.",
    "Снитт оборачивается. Торва, ты слышишь?",
    "Ильсе он отвечает обстоятельно.",
    "Марен тоже подходит ближе, а Торва ждёт. Ильса, твой ход!",
  ];
  const names = [NAMES, {}, { torva: ["Торва", "Тор"], ilsa: [] as string[] }];
  for (const text of texts) {
    for (const addressOnly of [false, true, undefined]) {
      calls.push({ fn: "floorNamedIn", args: { lines: [{ text, addressOnly }], players: PLAYERS, names: pick(names) } });
    }
  }
  for (let i = 0; i < 300; i++) {
    const lines = Array.from({ length: 1 + Math.floor(random() * 3) }, () => ({ text: pick(texts), addressOnly: random() < 0.5 }));
    calls.push({ fn: "floorNamedIn", args: { lines, players: PLAYERS, names: NAMES } });
  }

  const handsOf: Hand[] = [{ kind: "speak", why: "" }, { kind: "both", why: "x" }, { kind: "act", intent: "a.", why: "" }, { kind: "pass", why: "" }, { kind: "unread", text: "?" }];
  const seats = ["torva", "maren", "ilsa", "bren"];
  for (let i = 0; i < 200; i++) {
    const hands = Object.fromEntries(seats.filter(() => random() < 0.8).map((h) => [h, pick(handsOf)]));
    calls.push({ fn: "speakingOrder", args: { hands, seats: seats.slice(0, Math.floor(random() * 5)), round: Math.floor(random() * 12) - 4 } });
  }
  const who = [...PLAYERS, "bren", "goblin_1"];
  for (let i = 0; i < 300; i++) {
    const addresses: Address[] = Array.from({ length: Math.floor(random() * 4) }, () => ({ from: pick(who), to: pick(who) }));
    const queue = PLAYERS.filter(() => random() < 0.5);
    calls.push({ fn: "handOff", args: { addresses, queue, players: PLAYERS, used: random() < 0.3 } });
  }
  return calls;
}

function mentionsCalls(): Call[] {
  const roster: RosterNames[] = [
    { id: "osric", names: ["Осрик", "Осрика", "Осрику"] },
    { id: "tobin", names: ["Old Tobin", "Tobin", ""] },
    { id: "odd", names: ["Bren (old)", "a.b", "Ёж"] },
    { id: "none", names: [] },
  ];
  const texts = ["Рядом стоит Осрик.", "Нет Осрика.", "Осрикович и осрик", "Old Tobin waves", "Tobin's cart", "Tobin2 here", "Bren (old) sits", "axb and a.b", "Ёжик", "Ёж!", "", "_Tobin_", "ОСРИК"];
  return texts.map((text) => ({ fn: "mentionsNamedIn", args: { text, roster } }));
}

/** A roll event's copy as a critical hit, so every roll reaches the critical branch. */
function critical(event: Event): Event {
  if (event.kind !== "roll") return event;
  return { ...event, roll: { ...event.roll, outcome: "critical_hit" } } as Event;
}

function reactionCalls(events: Event[]): Call[] {
  const calls: Call[] = [];
  const handles = [...new Set(events.flatMap((e) => ("actor" in e ? [e.actor] : "target" in e && typeof e.target === "string" ? [e.target] : [])))];
  const party = handles.filter((_, i) => i % 2 === 0);
  const players = party.slice(1);
  const doers = [undefined, ...handles.slice(0, 2)];
  for (const size of [3, 8]) {
    for (let at = 0; at < events.length; at += size) {
      for (const batch of [events.slice(at, at + size), events.slice(at, at + size).map(critical)]) {
        const doer = pick(doers);
        calls.push({ fn: "doerAfter", args: { events: batch, doer } });
        calls.push({ fn: "triggerIn", args: { events: batch, party, players, doer } });
        const trigger = triggerIn(batch, party, players, doer);
        if (trigger) {
          const conscious = players.filter(() => random() < 0.7);
          calls.push({ fn: "mayReact", args: { trigger, players, conscious, next: pick([undefined, ...players]) } });
        }
      }
    }
  }
  return calls;
}

/** An option's copies as each kind of lift, so each branch of `lifts` is reached. */
function asLifts(option: ActionOption): ActionOption[] {
  return [
    option,
    { ...option, option_id: "use/potion_of_healing_2" },
    { ...option, option_id: "cleric/divine_spark", variants: [{ variant: "divine_spark/heal", name: "Heal" }] },
    { ...option, option_id: "cleric/divine_spark", variants: [{ variant: "divine_spark/radiant", name: "Radiant" }] },
    { ...option, spell: { id: "cure_wounds", level: 1, concentration: false } },
    { ...option, spell: { id: "healing_word", level: 1, concentration: false }, range_ft: 60 },
    { ...option, spell: { id: "spare_the_dying", level: 0, concentration: false } },
    { ...option, range_ft: undefined, targets: option.targets.map((t) => ({ ...t, in_range: false, distance_ft: t.distance_ft + 0.5 })) },
  ];
}

function fallenCalls(file: { events: Event[]; options: ActionOption[]; budgets: TurnBudget[] }): Call[] {
  const calls: Call[] = [];
  const options = file.options.slice(0, 40).flatMap(asLifts);
  for (const option of options) calls.push({ fn: "lifts", args: { option } });
  const targets = [...new Set(options.flatMap((o) => o.targets.map((t) => t.handle)))];
  const budgets = [undefined, ...file.budgets.slice(0, 3), ...[0, 5, 25, 30].map((movement_ft) => ({ action: 1, bonus_action: 1, reaction: 1, movement_ft, speed_ft: 30 }))];
  for (let i = 0; i < 30 && options.length > 0; i++) {
    const fallen = targets.filter(() => random() < 0.5);
    calls.push({ fn: "liftsOn", args: { options: options.filter(() => random() < 0.5), fallen, budget: pick(budgets) } });
  }
  const actors = [...new Set(file.events.flatMap((e) => (e.kind === "action" || e.kind === "turn_start" ? [e.actor] : [])))];
  const healed = [...new Set(file.events.flatMap((e) => (e.kind === "healed" ? [e.target] : [])))];
  for (const handle of actors.slice(0, 6)) {
    for (let at = 0; at < file.events.length; at += 25) {
      calls.push({ fn: "turnOutcome", args: { events: file.events.slice(at, at + 60), handle, fallen: healed.filter(() => random() < 0.7) } });
    }
  }
  return calls;
}

function fightWordCalls(): Call[] {
  const words = [
    "Кровь", "кровью", "крови", "рана", "раны", "Клинок", "клинок", "перерубает", "перекатывается", "волк", "волка", "Волку", "крыса",
    "крысу", "падает", "замертво", "снова", "только", "рядом", "Торва", "Ильса", "the", "blood", "Blood", "blade", "blades", "wolf",
    "wolves", "through", "again", "back", "𝐀бвгд", "𝐀бвгде", "𐐀бвгд", "𐐨бвгд", "𐐀жжжж", "ёж", "Ёлка", "ёлки", "İstanbul", "ΣΟΦΙΑ", "σοφια", "ab", "abcd",
  ];
  const marks = ["", "", "", ".", ",", "!", "?", "…", ":", " «", "\"", " —", " .", "﻿."];
  const line = () => Array.from({ length: 3 + Math.floor(random() * 14) }, () => `${pick(words)}${pick(marks)}`).join(" ");
  const names = [[], ["волк"], ["Goblin Boss", "волк", "ab"], ["крыса", "Ильса"]];
  const calls: Call[] = [];
  for (let i = 0; i < 400; i++) {
    const lines = Array.from({ length: Math.floor(random() * 8) }, line);
    calls.push({ fn: "repeatedWords", args: { lines, names: pick(names), limit: pick([undefined, 1, 3, 15]) } });
    calls.push({ fn: "usedWordsLine", args: { lines, names: pick(names) } });
  }
  return calls;
}

function guideCalls(costs: ActionCost[]): Call[] {
  const calls: Call[] = [];
  for (const lang of ["en", "ru"] as const) {
    for (const id of ["move", "end_turn", "attack", ""]) for (const summary of [undefined, "", "Strike once."]) calls.push({ fn: "cardText", args: { id, summary, lang } });
    const more: ActionCost[] = [
      { action: 0, bonus_action: 0, reaction: 0, movement_ft: 0 },
      { action: 1, bonus_action: 1, reaction: 1, movement_ft: 0, spell_slot: 3 },
      { action: 0, bonus_action: 0, reaction: 0, movement_ft: 0, spell_slot: 0 },
    ];
    for (const cost of [undefined, ...costs, ...more]) calls.push({ fn: "costText", args: { cost, lang } });
  }
  return calls;
}

/** The TS result of a call, as JSON carries it. */
function ts(call: Call): unknown {
  const a = call.args as Record<string, never>;
  const result = (() => {
    switch (call.fn) {
      case "handAnswer":
        return handAnswer(a.text);
      case "floorNamedIn":
        return floorNamedIn(a.lines, a.players, new Map(Object.entries(a.names as Record<string, string[]>)));
      case "speakingOrder":
        return speakingOrder(new Map(Object.entries(a.hands as Record<string, Hand>)), a.seats, a.round);
      case "handOff":
        return handOff(a.addresses, a.queue, a.players, a.used);
      case "mentionsNamedIn":
        return mentionsNamedIn(a.text, a.roster);
      case "doerAfter":
        return doerAfter(a.events, a.doer);
      case "triggerIn":
        return triggerIn(a.events, a.party, a.players, a.doer);
      case "mayReact":
        return mayReact(a.trigger, a.players, new Set(a.conscious as string[]), a.next);
      case "lifts":
        return lifts(a.option);
      case "liftsOn":
        return liftsOn(a.options, a.fallen, a.budget);
      case "isFallen":
        return isFallen(a.life);
      case "turnOutcome":
        return turnOutcome(a.events, a.handle, a.fallen);
      case "repeatedWords":
        return repeatedWords(a.lines, a.names, a.limit);
      case "usedWordsLine":
        return usedWordsLine(a.lines, a.names);
      case "cardText":
        return cardText({ id: a.id, ...(a.summary !== undefined ? { summary: a.summary } : {}) }, UI_WORDS[a.lang as "en" | "ru"]);
      case "costText":
        return costText(a.cost, UI_WORDS[a.lang as "en" | "ru"]);
    }
    throw new Error(`no TS rule ${call.fn}`);
  })();
  return JSON.parse(JSON.stringify(result ?? null));
}

function rust(calls: Call[]): unknown[] {
  const input = JSON.stringify(calls);
  const xtask = process.env.NAT20_XTASK;
  const run = xtask
    ? spawnSync(xtask, ["rules"], { input, encoding: "utf8", maxBuffer: 1 << 28 })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", "rules"], { cwd: REPO, input, encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout) as unknown[];
}

test("the Rust table's small rules give what the TS rules give", () => {
  const files = fixtures();
  const calls = [
    ...floorCalls(),
    ...mentionsCalls(),
    ...files.flatMap((f) => reactionCalls(f.events)),
    ...files.flatMap(fallenCalls),
    ...(["conscious", "unconscious", "stable", "dead"] as const).map((life) => ({ fn: "isFallen", args: { life } })),
    ...fightWordCalls(),
    ...guideCalls(files.flatMap((f) => f.options.map((o) => o.cost)).slice(0, 200)),
  ];
  // Every function is reached, each branch's own cases among them.
  const reached = new Set(calls.map((c) => c.fn));
  assert.equal(reached.size, 16, [...reached].join(", "));
  const expected = calls.map(ts);
  const kinds = (fn: string, of: (r: unknown) => unknown) => new Set(calls.flatMap((c, i) => (c.fn === fn ? [of(expected[i])] : [])));
  assert.deepEqual([...kinds("handAnswer", (r) => (r as Hand).kind)].sort(), ["act", "both", "pass", "speak", "unread"]);
  assert.deepEqual([...kinds("triggerIn", (r) => (r as { kind?: string } | null)?.kind ?? null)].length, 7);
  assert.ok(kinds("liftsOn", (r) => (r as unknown[]).length > 0).has(true));
  assert.ok(kinds("turnOutcome", (r) => (r as { lifted: unknown[] }).lifted.length > 0).has(true));
  assert.ok(kinds("repeatedWords", (r) => (r as unknown[]).length > 1).has(true));

  const actual = rust(calls);
  assert.equal(actual.length, calls.length);
  const differ = calls.flatMap((call, i) => (JSON.stringify(sortKeys(actual[i])) === JSON.stringify(sortKeys(expected[i])) ? [] : [{ call, rust: actual[i], ts: expected[i] }]));
  assert.deepEqual(differ.slice(0, 5), [], `${differ.length} of ${calls.length} calls differ`);
});

/** A value with its objects' keys sorted, since `serde_json` writes them sorted. */
function sortKeys(v: unknown): unknown {
  if (Array.isArray(v)) return v.map(sortKeys);
  if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, x]) => [k, sortKeys(x)]));
  return v;
}
