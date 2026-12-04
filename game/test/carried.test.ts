// The carried card (AGT-104, design `docs/design/m13-system-design.md` §4.2 rule 9 and §8):
// outcome deeds and markers read from the shipped packs, the arrival card that read an earlier
// contract's outcome, its lines, and the question Dina is asked on them.
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/paths.ts";
import { FileJudge } from "../src/check/answers.ts";
import { NARRATION_DIGEST, type DigestRecord } from "../src/check/digest.ts";
import { CARRIED_QUESTION, ScriptedJudge } from "../src/check/judge.ts";
import { narrationCheck } from "../src/check/narration.ts";
import { SESSION_LOG } from "../src/engine.ts";
import { deedKinds, effectOutcomes, worldSources } from "../src/play/deeds.ts";
import { cardLines, carriedCard, JUDGE_QUESTION, sceneOutcomesOf } from "../src/check/carried.ts";
import { RUN_FORMAT, writeRunRecord, type RunRecord } from "../src/play/record.ts";
import { AUDIT_JSON, NARRATION_CHECK } from "../src/play/verdict.ts";

const MILL = path.join(REPO, "scenarios/the_silent_mill");
const FAIR = path.join(REPO, "scenarios/fair_in_wend");

test("rule 9: outcomes and markers are read from the packs on the Wend map", () => {
  const kinds = deedKinds(worldSources(FAIR));
  for (const d of ["crossed_millbeck", "wenna_saved", "killed_gritch"]) assert.ok(kinds.markers.has(d), `${d} is a marker`);
  for (const d of ["toll_men_spared", "toll_men_fought", "snitt_yielded", "yard_to_the_end"]) assert.ok(kinds.outcomes.has(d), `${d} is an outcome`);
  // The Mill reads the same world: its own scenes are among the sources either way.
  assert.deepEqual([...deedKinds(worldSources(MILL)).outcomes].sort(), [...kinds.outcomes].sort());
  // A check's branches are alternatives; a deed on every way through is no outcome of it.
  const ways = effectOutcomes([
    { do: "remember", deed: "a" },
    { do: "check", success: [{ do: "remember", deed: "b" }], failure: [{ do: "remember", deed: "c" }] },
  ]);
  assert.deepEqual(ways.map((w) => [...w].sort()), [["a", "b"], ["a", "c"]]);
  const one = deedKinds([{ source: "card x", outcomes: ways }, { source: "card y", outcomes: [new Set(["d"]), new Set()] }]);
  assert.deepEqual([...one.outcomes].sort(), ["b", "c"]);
  // A choice that writes nothing is no alternative: `d` stays a marker.
  assert.deepEqual([...one.markers].sort(), ["a", "d"]);
});

function runRecord(over: Partial<RunRecord> = {}): RunRecord {
  return {
    run_format: RUN_FORMAT,
    run_id: "m13-test",
    command: "play:unattended",
    profile: { name: "cheap", sha256: "0".repeat(64) },
    settings: { pack: { value: MILL, from: "flag" } } as never,
    build: { table_commit: "abc", dirty: false, engine_rev: "def", contract: "1.0.0-dev.75", schema_sha256: "0", node: "v26", os: "darwin arm64" },
    seed: 1,
    seats: { human: null, ai: ["bren", "torva", "maren", "ilsa"] },
    plan: ["s1"],
    adventure: ["s1"],
    time_limit_min: 120,
    scenes: [{ id: "s1", started_at: "2026-11-16T09:00:00.000Z", ended_at: "2026-11-16T09:30:00.000Z", rounds: 0, target_minutes: 10 }],
    started_at: "2026-11-16T09:00:00.000Z",
    ended_at: "2026-11-16T09:31:00.000Z",
    ended: "the adventure is over",
    stop: null,
    ...over,
  };
}

const withSeq = (events: Array<Record<string, unknown>>) => events.map((e, i) => ({ seq: i + 1, ...e }));

function folder(run: RunRecord, log: Array<Record<string, unknown>>, transcript: Array<Record<string, unknown>> = []): string {
  const dir = mkdtempSync(path.join(tmpdir(), "m13-"));
  writeRunRecord(dir, run);
  writeFileSync(path.join(dir, SESSION_LOG), withSeq(log).map((e) => JSON.stringify(e)).join("\n") + "\n");
  writeFileSync(path.join(dir, "transcript.jsonl"), transcript.map((r) => JSON.stringify({ at: "t", channel: "run", rolls: [], ...r })).join("\n") + "\n");
  writeFileSync(path.join(dir, AUDIT_JSON), JSON.stringify({ passed: true, output: "Audit: ok.\nLeak scan: 0 leaks." }));
  writeFileSync(path.join(dir, NARRATION_CHECK), "");
  return dir;
}

const ROSTER = { name: "undersigned", party: "new", loaded_sha256: null, chain: null, saved_sha256: "a".repeat(64), not_saved: null };

const MILL_LOG: Array<Record<string, unknown>> = [
  { kind: "scene_loaded", scene: "s3_mill_yard" },
  { kind: "combat_over", reason: "surrendered" },
  { kind: "deed_remembered", deed: "snitt_yielded", by: ["bren", "maren"], day: 1, contract: 1 },
  { kind: "scene_loaded", scene: "s5_mill_cellar" },
  { kind: "deed_remembered", deed: "killed_gritch", by: ["torva"], day: 1, contract: 1 },
  { kind: "combat_over", reason: "no_hostiles" },
  { kind: "deed_remembered", deed: "wenna_saved", by: ["bren", "torva", "maren"], day: 1, contract: 1 },
];

/** Run 2 at Wendford: the Mill card reads `snitt_yielded` from contract 1, the Blades decide it, its choice writes a deed. */
const WENDFORD: Array<Record<string, unknown>> = [
  { kind: "traveled", leg: { arrived: true, at: { kind: "at", place: "wendford" } } },
  { kind: "card_shown", card: "mill_goblin_taken_alive", zone: "wendford", when: "arrival", reads: [{ deed: "wenna_saved", by: ["bren"], day: 1, contract: 1 }, { deed: "snitt_yielded", by: ["bren", "maren"], day: 1, contract: 1 }] },
  { kind: "card_drawn", card: "mill_goblin_taken_alive", card_text: "Up the lane the mill wheel is turning again.", choices: [], target: "blades", visibility: { scope: "public" } },
  { kind: "card_advice", actor: "bren", choice: "own_name" },
  { kind: "card_advice", actor: "maren", choice: "own_name" },
  { kind: "card_resolved", choice: "own_name", decided: "majority" },
  { kind: "deed_remembered", deed: "named_self_for_the_goblin", by: ["bren", "maren"], day: 4, contract: 2 },
  { kind: "traveled", leg: { arrived: false, at: { kind: "road" } } },
];

const CONTINUE = { name: "undersigned", party: "continue", loaded_sha256: "b".repeat(64), chain: null, saved_sha256: null, not_saved: null };

function run2(log = WENDFORD, transcript: Array<Record<string, unknown>> = []): string {
  return folder(runRecord({ settings: { pack: { value: FAIR, from: "flag" } } as never, campaign: { start_day: 4, day_limit: 6 }, roster: CONTINUE as never, seats: { human: "bren", ai: ["torva", "maren", "ilsa"] } }), log, transcript);
}

const ANSWER = { question: CARRIED_QUESTION, card: "mill_goblin_taken_alive", lines: [7, 8], answer: "yes", line: 7, quote: "you let the one in the yard live" };

test("the carried card: an arrival card that read a scene's outcome from an earlier contract, with its decision and the deed its choice wrote", () => {
  const card = carriedCard(withSeq(WENDFORD) as never, sceneOutcomesOf(FAIR))!;
  // A card's outcome is not a scene's: a toll card on a roster that carries the bridge is no mill card.
  const toll = WENDFORD.map((e) => (e.kind === "card_shown" ? { ...e, card: "toll_man_stocks", reads: [{ deed: "toll_men_spared", by: ["bren"], day: 1, contract: 1 }] } : e));
  assert.equal(carriedCard(withSeq(toll) as never, sceneOutcomesOf(FAIR)), undefined);
  // `wenna_saved` is a marker: only the outcome counts as carried.
  assert.deepEqual(card.reads.map((d) => d.deed), ["snitt_yielded"]);
  assert.deepEqual(card.wrote, ["named_self_for_the_goblin"]);
  assert.equal(card.text, "Up the lane the mill wheel is turning again.");
});

const digest = (line: number, log_head: number, text: string): DigestRecord =>
  ({ line, text, channel: "table", log_head, scene: null, mode: null, round: null, turn: null, combat_over: false, creatures: [], fled: [], adjacent: [], nearest_foe_ft: [], foes_ft: {}, engine_lines: [], inventory: [] }) as DigestRecord;

const LINES = [digest(6, 1, "The wagon rolls into Wendford."), digest(7, 3, "Osric looks at you: you let the one in the yard live."), digest(8, 6, "Osric notches the tally."), digest(9, 8, "The road goes on.")];

test("the narration check asks the judge the carried question on the card's lines, and writes its answer", async () => {
  const dir = run2();
  writeFileSync(path.join(dir, NARRATION_DIGEST), [JSON.stringify({ kind: "run", party: [], narrations: 4, requests_replayed: 0, diverged: null }), ...LINES.map((d) => JSON.stringify({ kind: "narration", ...d }))].join("\n") + "\n");
  const judge = new ScriptedJudge([], { answer: "yes", line: 7, quote: "you let the one in the yard live" });
  const check = await narrationCheck(FAIR, dir, judge);
  assert.ok(check.ok, check.lines.join("\n"));
  assert.equal(judge.asked.length, 1);
  assert.match(judge.asked[0]!, /^Question: Does the DM name what the party did at the mill\?/);
  assert.match(judge.asked[0]!, /- snitt_yielded: by bren, maren, day 1, contract 1/);
  assert.match(judge.asked[0]!, /7\. Osric looks at you[\s\S]*8\. Osric notches the tally\.$/);
  assert.doesNotMatch(judge.asked[0]!, /The road goes on/);
  const written = JSON.parse(readFileSync(path.join(dir, JUDGE_QUESTION), "utf8"));
  assert.deepEqual(written, { question: CARRIED_QUESTION, card: "mill_goblin_taken_alive", lines: [7, 8], answer: "yes", line: 7, quote: "you let the one in the yard live" });
  assert.match(check.lines.at(-1)!, /Does the DM name what the party did at the mill\? yes \(card mill_goblin_taken_alive, line 7/);
  // A quote that is not on the line it names is not kept: the line itself is.
  const made = run2();
  writeFileSync(path.join(made, NARRATION_DIGEST), readFileSync(path.join(dir, NARRATION_DIGEST)));
  assert.ok((await narrationCheck(FAIR, made, new ScriptedJudge([], { answer: "yes", line: 8, quote: "you let the one in the yard live" }))).ok);
  assert.equal(JSON.parse(readFileSync(path.join(made, JUDGE_QUESTION), "utf8")).quote, "Osric notches the tally.");
  // A run not on a carried roster is never asked.
  const first = folder(runRecord({ roster: ROSTER as never }), MILL_LOG);
  writeFileSync(path.join(first, NARRATION_DIGEST), readFileSync(path.join(dir, NARRATION_DIGEST)));
  const quiet = new ScriptedJudge();
  assert.ok((await narrationCheck(MILL, first, quiet)).ok);
  assert.equal(quiet.asked.length, 0);
  assert.equal(existsSync(path.join(first, JUDGE_QUESTION)), false);
});

test("Dina's answer to the question keeps its line and words, and a line outside the card's is no", async () => {
  const yes = new FileJudge({ batches: {}, question: { answer: "yes", line: 7, quote: "you let him live" } }, false);
  assert.deepEqual(await yes.ask("q", [7, 8]), { answer: "yes", line: 7, quote: "you let him live" });
  const elsewhere = new FileJudge({ batches: {}, question: { answer: "yes", line: 99, quote: "elsewhere" } }, false);
  assert.deepEqual(await elsewhere.ask("q", [7, 8]), { answer: "no", line: null, quote: "" });
  await assert.rejects(new FileJudge({ batches: {} }, false).ask("q", [7]), /has no valid question/);
});

test("a card drawn in the request that settled the card before it starts its lines at its own framing, not that card's settling", () => {
  const card = carriedCard(withSeq(WENDFORD) as never, sceneOutcomesOf(FAIR))!;
  // Line 6 narrates the previous card's settling at a log head after this card was shown; line 7 is this card's framing.
  const transcript = [{ speaker: "dm", kind: "narration", wake: "card", text: LINES[1]!.text, log_head: 3 }] as never;
  const settled = [digest(6, 2, "The cloaks go on the salt sacks."), ...LINES.slice(1)];
  assert.deepEqual(cardLines(settled, card, transcript).map((d) => d.line), [7, 8]);
  // With no framing narration in the transcript, the window starts at the first line after the card.
  assert.deepEqual(cardLines(settled, card).map((d) => d.line), [6, 7, 8]);
});

test("a narration check that fails removes the last question's answer with the check", async () => {
  const dir = run2();
  writeFileSync(path.join(dir, NARRATION_DIGEST), [JSON.stringify({ kind: "run", party: [], narrations: 4, requests_replayed: 0, diverged: null }), ...LINES.map((d) => JSON.stringify({ kind: "narration", ...d }))].join("\n") + "\n");
  writeFileSync(path.join(dir, JUDGE_QUESTION), JSON.stringify({ ...ANSWER, answer: "no", line: null, quote: "" }));
  const broken = { judge: async () => { throw new Error("offline"); } };
  assert.equal((await narrationCheck(FAIR, dir, broken)).ok, false);
  assert.equal(existsSync(path.join(dir, JUDGE_QUESTION)), false);
});
