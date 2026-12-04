// The human's seat without a screen (M6 step 11, TASKS.md AGT-7): typed input to intents, events to
// lines, what the seat's record keeps and in what order, and the human's lists and sheet on the real
// engine. Needs `cargo build -p nat20-api-server`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { buildChoices } from "../src/table/choices.ts";
import { SeatRecord } from "../src/seat-wire/seat-record.ts";
import type { TableEvent } from "../src/table/types.ts";
import { readLine } from "../src/ui/input.ts";
import { eventLines, wrapText } from "../src/ui/lines.ts";
import type { Event } from "@nat20-table/engine-client";
import { formatSheet, noDeaths, tellable, type LegalActionsResult } from "../src/view.ts";
import { testTable } from "./helpers.ts";

test("typed lines become intents by what the table waits for", () => {
  const turn = { kind: "combat_turn" } as const;
  assert.deepEqual(readLine(" 3 ", turn), { kind: "intent", intent: { kind: "option", number: 3 } });
  assert.deepEqual(readLine("I swing at the goblin by the gate", turn), { kind: "intent", intent: { kind: "text", text: "I swing at the goblin by the gate" } });
  assert.deepEqual(readLine("/Sheet", turn), { kind: "intent", intent: { kind: "command", name: "sheet" } });
  assert.deepEqual(readLine("/help", turn), { kind: "help" });
  assert.deepEqual(readLine("/usage", turn), { kind: "intent", intent: { kind: "command", name: "usage" } });
  assert.match((readLine("/dance", turn) as { text: string }).text, /^There is no \/dance\. Commands: \/options \/sheet \/where \/map \/who \/log \/usage \/pause \/suggest \/panel \/mouse \/help \/quit$/);
  assert.deepEqual(readLine("/map", turn), { kind: "intent", intent: { kind: "command", name: "map" } });
  assert.deepEqual(readLine("   ", turn), { kind: "empty" });
  // A reaction: y or n, or a reaction's number; words don't answer it.
  assert.deepEqual(readLine("Y", { kind: "reaction" }), { kind: "intent", intent: { kind: "reaction", take: true } });
  assert.deepEqual(readLine("no", { kind: "reaction" }), { kind: "intent", intent: { kind: "reaction", take: false } });
  assert.deepEqual(readLine("2", { kind: "reaction" }), { kind: "intent", intent: { kind: "option", number: 2 } });
  assert.equal(readLine("maybe", { kind: "reaction" }).kind, "error");
  // The DM's question takes words, even a number; a follow-up pick takes a number or words.
  assert.deepEqual(readLine("3", { kind: "answer" }), { kind: "intent", intent: { kind: "text", text: "3" } });
  assert.deepEqual(readLine("2", { kind: "pick" }), { kind: "intent", intent: { kind: "option", number: 2 } });
  assert.deepEqual(readLine("never mind, I shove him", { kind: "pick" }), { kind: "intent", intent: { kind: "text", text: "never mind, I shove him" } });
  // Paused, or with the table busy, only commands go.
  assert.equal(readLine("I wait", { kind: "paused" }).kind, "error");
  assert.deepEqual(readLine("/pause", { kind: "paused" }), { kind: "intent", intent: { kind: "command", name: "pause" } });
  assert.equal(readLine("1", undefined).kind, "error");
  assert.deepEqual(readLine("/log", undefined), { kind: "intent", intent: { kind: "command", name: "log" } });
});

test("a reaction takes да and нет as well as y and n", () => {
  assert.deepEqual(readLine("да", { kind: "reaction" }), { kind: "intent", intent: { kind: "reaction", take: true } });
  assert.deepEqual(readLine("Нет", { kind: "reaction" }), { kind: "intent", intent: { kind: "reaction", take: false } });
});

test("each event reads as lines: rolls inline with their ids, options numbered, info indented", () => {
  assert.deepEqual(eventLines({ kind: "engine", text: "Bren attacks goblin_1 with Longsword: 17, hit.", roll: "r4", seq: 9 }), [
    { tone: "engine", text: "  Bren attacks goblin_1 with Longsword: 17, hit. [r4]" },
  ]);
  assert.deepEqual(eventLines({ kind: "narration", speaker: "dm", text: "The reeve frowns.", to: "bren" }), [{ tone: "dm", text: "DM (to you): The reeve frowns." }]);
  assert.deepEqual(eventLines({ kind: "speech", speaker: "maren", text: "Easy now." }), [{ tone: "speech", text: "Maren: Easy now." }]);
  assert.deepEqual(eventLines({ kind: "speech", speaker: "maren", text: "Hold still.", to: "bren" }, "bren"), [{ tone: "speech", text: "Maren to you: Hold still." }]);
  assert.deepEqual(eventLines({ kind: "speech", speaker: "maren", text: "Hold still.", to: "ilsa" }, "bren"), [{ tone: "speech", text: "Maren to Ilsa: Hold still." }]);
  assert.deepEqual(eventLines({ kind: "options", title: "Longsword", lines: ["1. goblin_1", "2. goblin_2"], choices: [] }), [
    { tone: "options", text: "Longsword:" },
    { tone: "options", text: "  1. goblin_1" },
    { tone: "options", text: "  2. goblin_2" },
  ]);
  assert.deepEqual(eventLines({ kind: "reaction", summary: "goblin_2 leaves your reach.", options: ["Opportunity Attack"] }), [
    { tone: "prompt", text: "Reaction: goblin_2 leaves your reach." },
    { tone: "options", text: "  1. Opportunity Attack" },
  ]);
  assert.deepEqual(eventLines({ kind: "info", title: "Where", text: "gate\nwell" }), [
    { tone: "info", text: "Where:" },
    { tone: "info", text: "  gate" },
    { tone: "info", text: "  well" },
  ]);
});

test("a message carries its speaker's label once: the lines that go on it carry none", () => {
  assert.deepEqual(eventLines({ kind: "narration", speaker: "dm", text: "The bow sings." }, "bren", true), [{ tone: "dm", text: "The bow sings." }]);
  assert.deepEqual(eventLines({ kind: "intent", speaker: "maren", text: "Maren kneels." }, "bren", true), [{ tone: "intent", text: "Maren kneels." }]);
  assert.deepEqual(eventLines({ kind: "question", text: "Which door?" }), [{ tone: "dm", text: "DM asks you: Which door?" }]);
});

/** Stas's paste from the exit run (AGT-37): Russian narration, and an engine line longer than a row. */
const NARRATION =
  "Торва, забыв про защиту, с бешеным рёвом обрушивает топор на гоблина в двери, но тот юркает ей под руку, и лезвие высекает искры из каменного порога. Теперь Торва раскрыта, и гоблины по обе стороны от неё скалят зелёные зубы.";
const LONG_ROLL = "    [r238] torva rolls an attack roll vs goblin_3: 2d20 (4, 2, kept 4) = 9, miss.";

test("text wraps at the width it is drawn at: whole words, no row starting with a stray space, held lines hang under their indent", () => {
  for (const width of [80, 60]) {
    const rows = wrapText(`DM: ${NARRATION}`, width).split("\n");
    assert.ok(rows.length > 1);
    for (const row of rows) {
      assert.ok([...row].length <= width, `${row.length} > ${width}: ${row}`);
      assert.doesNotMatch(row, /^ /);
    }
    assert.equal(rows.join(" "), `DM: ${NARRATION}`);
  }
  assert.deepEqual(wrapText(LONG_ROLL, 80, 2).split("\n"), ["    [r238] torva rolls an attack roll vs goblin_3: 2d20 (4, 2, kept 4) = 9,", "      miss."]);
  assert.equal(wrapText("a".repeat(25), 10), "aaaaaaaaaa\naaaaaaaaaa\naaaaa");
});

/** A goblin's turn as the human sees it. */
function goblinTurn(seat: SeatRecord): void {
  seat.show({ kind: "engine", text: "goblin_1's turn.", seq: 40 });
  seat.show({ kind: "engine", text: "goblin_1 rolls an attack roll vs torva: 1d20 (8) = 12, miss.", roll: "r234", seq: 41 });
}

const GOBLIN = "  goblin_1's turn.\n  goblin_1 rolls an attack roll vs torva: 1d20 (8) = 12, miss. [r234]";

test("the seat's record: others' engine lines wait for their narration and are left out; the human's own show at once", () => {
  const drawn: Array<{ kind: string; text: string }> = [];
  const seat = new SeatRecord("bren", { record: (d) => drawn.push(d) });
  seat.show({ kind: "narration", speaker: "dm", text: "The goblin snarls." });
  seat.show({ kind: "engine", text: "bren rolls an attack roll vs goblin_1: 1d20 (14) = 19, hit.", roll: "r50", seq: 60, own: true });
  goblinTurn(seat);
  seat.show({ kind: "narration", speaker: "dm", text: "The arrow misses Torva." });
  assert.deepEqual(drawn.map((d) => d.kind), ["narration", "engine", "narration"], "the narration tells the goblin's lines");
  // The DM's narration failed (a fallback): the lines show alone.
  goblinTurn(seat);
  seat.unnarrated();
  assert.deepEqual(drawn.at(-1), { kind: "engine", text: GOBLIN });
  // So does a decision, above it.
  for (const decide of [
    () => seat.show({ kind: "reaction", summary: "goblin_1 leaves your reach.", options: ["Opportunity Attack"] }),
    () => seat.ask({ kind: "explore" }),
    () => seat.show({ kind: "options", lines: ["1. Longsword: goblin_1"], choices: [] }),
  ]) {
    goblinTurn(seat);
    const before = drawn.length;
    decide();
    assert.deepEqual(drawn[before], { kind: "engine", text: GOBLIN });
  }
});

test("the seat's record: the same options again over a standing list are kept once, and a command's answer is drawn as command", () => {
  const drawn: Array<{ kind: string; text: string }> = [];
  const seat = new SeatRecord("bren", { record: (d) => drawn.push(d) });
  const options: TableEvent = { kind: "options", lines: ["1. Longsword: goblin_1"], choices: [], budget: { action: 1, bonus_action: 1, reaction: 1, movement_ft: 30, speed_ft: 30 } };
  seat.show(options);
  seat.show(options);
  assert.equal(drawn.filter((d) => d.kind === "options").length, 1);
  seat.answering(true);
  seat.show({ kind: "info", title: "Sheet", text: "Bren" });
  seat.answering(false);
  assert.equal(drawn.at(-1)?.kind, "command");
  // Another kind of ask ends the fight turn's list: the same list after it is drawn again.
  seat.ask({ kind: "explore" });
  seat.show(options);
  assert.equal(drawn.filter((d) => d.kind === "options").length, 2);
});

test("/sheet reads as a sheet, in words the leak scan doesn't take for a target number", async () => {
  const t = await testTable({ seed: 1 });
  try {
    t.table.observe(await t.engine.request("dm", { cmd: "load_scene", scene_id: "m5_s3_yard" }));
    const r = await t.engine.request("bren", { cmd: "get_sheet", actor: "bren" });
    assert.ok(r.result?.cmd === "get_sheet");
    const text = formatSheet(r.result.sheet);
    const lines = text.split("\n");
    assert.equal(lines[0], "Bren, level 2 human fighter");
    assert.match(lines[1], /^Hit Points 20 of 20 · Armor Class 19 · Speed 30 ft · Initiative \+2 · Proficiency Bonus \+2 · Passive Perception 12$/);
    assert.match(text, /^Abilities: STR 17 \(\+3; save \+5, proficient\) · DEX 14/m);
    assert.match(text, /^Skills you are trained in: Acrobatics \+4, Athletics \+5, /m);
    assert.match(text, /Sleight of Hand \+2/);
    assert.match(text, /^Limited uses: Action Surge 1 of 1 \(short rest\), Second Wind 2 of 2 \(long rest; a short rest gives back 1\)$/m);
    assert.match(text, /^Equipment: Chainmail \(equipped\), Longsword \(equipped\), Shield \(equipped\), Potion of Healing$/m);
    // crates/nat20-duel leak_scan: "AC 15" or "DC 12" in the human's stream reads as a leaked target number.
    assert.doesNotMatch(text, /(^|[^A-Za-z0-9])(AC|DC) \d/);
    assert.ok(!text.trimStart().startsWith("{"), "not JSON");
  } finally {
    t.close();
  }
});

test("an attack with no foe in reach this turn isn't offered as a list of friends", async () => {
  // The exit run (2026-10-27): with the goblins beyond reach, "Longsword attack…" opened torva,
  // maren and ilsa (TASKS.md AGT-28). The engine lists only targets reachable this turn.
  const t = await testTable({ seed: 1 });
  try {
    t.table.observe(await t.engine.request("dm", { cmd: "load_scene", scene_id: "m5_s3_yard" }));
    const listed = await t.engine.request("bren", { cmd: "legal_actions", actor: "bren" });
    assert.ok(listed.result?.cmd === "legal_actions");
    const result = structuredClone(listed.result) as LegalActionsResult;
    for (const option of result.options) option.targets = option.targets.filter((c) => c.side === "party");
    const labels = buildChoices(result, undefined, false).map((c) => c.label);
    assert.ok(!labels.some((l) => l.startsWith("Longsword attack")), labels.join("; "));
    assert.ok(labels.some((l) => l.startsWith("Potion of Healing")), "a potion still lists friends");
  } finally {
    t.close();
  }
});

test("a potion's quick picks are you and your allies, never a hostile", async () => {
  const t = await testTable({ seed: 1 });
  try {
    t.table.observe(await t.engine.request("dm", { cmd: "load_scene", scene_id: "m5_s3_yard" }));
    const listed = await t.engine.request("bren", { cmd: "legal_actions", actor: "bren" });
    assert.ok(listed.result?.cmd === "legal_actions");
    const choices = buildChoices(listed.result as LegalActionsResult, undefined, false);
    const potions = choices.filter((c) => c.label.startsWith("Potion of Healing"));
    const quick = potions.filter((c) => c.act);
    assert.ok(quick.length > 0, "a potion line to take at once");
    assert.ok(quick.every((c) => c.target?.side !== "hostile"), quick.map((c) => c.label).join("; "));
    assert.ok(quick.some((c) => c.target?.handle === "bren"), "you can drink it yourself");
    // Attacks, a fight's own list (out of a fight they stay off it), still offer hostiles first.
    assert.equal(choices.some((c) => c.label.startsWith("Longsword attack")), false);
    const attack = buildChoices(listed.result as LegalActionsResult, undefined, true).find((c) => c.label.startsWith("Longsword attack →"));
    assert.equal(attack?.target?.side, "hostile");
  } finally {
    t.close();
  }
});

test("on the road at full Hit Points the list has no Second Wind and one potion line that opens its targets (AGT-114 d)", async () => {
  const t = await testTable({ seed: 1 });
  try {
    t.table.observe(await t.engine.request("dm", { cmd: "load_scene", scene_id: "m5_s3_yard" }));
    const listed = await t.engine.request("bren", { cmd: "legal_actions", actor: "bren" });
    assert.ok(listed.result?.cmd === "legal_actions");
    const result = listed.result as LegalActionsResult;
    const hurt = buildChoices(result, undefined, false);
    assert.ok(hurt.some((c) => c.about?.id === "fighter/second_wind"), "hurt: Second Wind is offered");
    assert.ok(hurt.filter((c) => c.about?.id === "use/potion_of_healing").length > 1, "hurt: a potion line per quick target");
    const full = buildChoices(result, undefined, false, undefined, true);
    assert.equal(full.some((c) => c.about?.id === "fighter/second_wind"), false, full.map((c) => c.label).join("; "));
    const potion = full.filter((c) => c.about?.id === "use/potion_of_healing");
    assert.equal(potion.length, 1, potion.map((c) => c.label).join("; "));
    assert.equal(potion[0]!.act, undefined, "the line opens its targets");
    assert.ok(potion[0]!.next && potion[0]!.next.length > 0 && potion[0]!.next.every((c) => c.target?.side !== "hostile"));
    assert.ok(!full.some((c) => /another/i.test(c.label)), full.map((c) => c.label).join("; "));
    // In a fight nothing changes.
    assert.ok(buildChoices(result, undefined, true, undefined, true).some((c) => c.about?.id === "fighter/second_wind"));
  } finally {
    t.close();
  }
});

test("a dead creature's empty turns are told to nobody, and its turns before it died still are", () => {
  const at = (seq: number, kind: Event["kind"], rest: object): Event =>
    ({ seq, kind, text: `${seq}`, visibility: { scope: "public" }, ...rest }) as Event;
  const log = [
    at(1, "turn_start", { actor: "goblin_2" }),
    at(2, "turn_end", { actor: "goblin_2" }),
    at(3, "life_state", { target: "goblin_2", state: "dead" }),
    at(4, "turn_start", { actor: "goblin_2" }),
    at(5, "turn_end", { actor: "goblin_2" }),
    at(6, "turn_start", { actor: "bren" }),
  ];
  const deaths = noDeaths();
  // A reader that is told the death first, then another that reads the whole log afterwards.
  assert.deepEqual(tellable(log.slice(2), deaths).map((e) => e.seq), [3, 6]);
  assert.deepEqual(tellable(log, deaths).map((e) => e.seq), [1, 2, 3, 6]);
  // A later scene may place a new creature under the same handle: its turns are told again.
  const later = [
    at(7, "scene_loaded", { scene_id: "s5", mode: "explore" }),
    at(8, "turn_start", { actor: "goblin_2" }),
    at(9, "life_state", { target: "goblin_2", state: "dead" }),
    at(10, "turn_end", { actor: "goblin_2" }),
  ];
  assert.deepEqual(tellable(later, deaths).map((e) => e.seq), [7, 8, 9]);
  assert.deepEqual(tellable(log.slice(3, 5), deaths).map((e) => e.seq), [], "a reader behind still drops the first goblin_2's empty turns");
});
