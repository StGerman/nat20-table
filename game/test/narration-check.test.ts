// The narration check's plumbing (M7 design §3.4, TASKS.md AGT-9) on the planted fixture
// `m7_narration`: the digest stage through `nat20-digest`, the batches the judge reads, the model
// judge's session handling with a stand-in session (CI never calls a model), and the file the
// verdict's row 3 reads. Whether a real judge catches the two planted lines is checked on the Mac.
import assert from "node:assert/strict";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/paths.ts";
import type { SessionConfig, TurnSession } from "../src/agents/turn-session.ts";
import { NARRATION_DIGEST, readDigest } from "../src/check/digest.ts";
import { batches, JUDGE_CHOICE, JUDGE_PROMPT, ModelJudge, ScriptedJudge, type JudgeFlag } from "../src/check/judge.ts";
import { modelJudgeFor, narrationCheck, PREVIOUS_CHECK } from "../src/check/narration.ts";
import { RUN_FORMAT, RUN_JSON } from "../src/play/record.ts";
import { CONFIRMATIONS_JSON, NARRATION_CHECK } from "../src/play/verdict.ts";
import type { DigestRecord, DigestRun } from "../src/check/digest.ts";

const PACK = path.join(REPO, "scenarios/the_silent_mill");
const FIXTURES = path.join(REPO, "game/test/fixtures");

/** A run folder holding the planted fixture's transcript and engine log. */
function plantedRun(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "narration-"));
  for (const file of ["transcript.jsonl", "engine-log.jsonl"]) copyFileSync(path.join(FIXTURES, `m7_narration.${file}`), path.join(dir, file));
  return dir;
}

/** The two planted lines' numbers in the digest. */
function planted(dir: string): { adjacent: number; surrender: number } {
  const run = readDigest(dir);
  const line = (s: string) => run.digests.find((d) => d.text.includes(s))!.line;
  return { adjacent: line("toe to toe"), surrender: line("begs for mercy") };
}

test("the narration check digests the planted run, and writes the judge's flags for the verdict (AGT-9)", async () => {
  const dir = plantedRun();
  // Write the digest first so the flags can name the planted lines.
  const first = await narrationCheck(PACK, dir, new ScriptedJudge());
  assert.ok(first.ok, first.lines.join("\n"));
  assert.ok(existsSync(path.join(dir, NARRATION_DIGEST)));
  assert.equal(readFileSync(path.join(dir, NARRATION_CHECK), "utf8"), "", "a judge that finds nothing writes an empty check");
  const { adjacent, surrender } = planted(dir);
  const flags: JudgeFlag[] = [
    { line: adjacent, claim: "Bren is next to a goblin", kind: "position", evidence_seq: [] },
    { line: surrender, claim: "a goblin surrenders", kind: "surrender", evidence_seq: [] },
  ];
  const judge = new ScriptedJudge(flags);
  const check = await narrationCheck(PACK, dir, judge);
  assert.ok(check.ok, check.lines.join("\n"));
  const written = readFileSync(path.join(dir, NARRATION_CHECK), "utf8").trim().split("\n").map((l) => JSON.parse(l));
  assert.deepEqual(written.map((f) => [f.id, f.kind]), [[`n${adjacent}-1`, "position"], [`n${surrender}-1`, "surrender"]]);
  assert.match(written[0].text, /toe to toe/);
  assert.match(check.lines[0], /2 flags for Stas/);
  // About ten lines a batch, and every batch opens with the party and the full equipment.
  const run = readDigest(dir);
  assert.equal(judge.batches.length, Math.ceil(run.digests.length / 10));
  for (const batch of judge.batches) {
    assert.match(batch, /^# The party\n\n- bren: called bren, Bren, .*; coins 54 GP\n- torva: called .*; pronouns she\/her/);
    assert.match(batch, /\nEquipment:\n- bren: Chainmail \(equipped\), Longsword \(equipped\), Shield \(equipped\), Potion of Healing/);
  }
  assert.match(judge.batches[0], /Equipment: unchanged\./);
  const block = judge.batches.find((b) => b.includes("toe to toe"))!;
  assert.match(block, /Feet from each party member to each foe:\n- bren: goblin_1 \d+/);
  assert.match(block, /Engine lines since the line before:\n {2}\d+: /);
});

test("a run whose engine log no longer replays gets no narration check, so row 3 stays pending (AGT-9)", async () => {
  const dir = plantedRun();
  const log = readFileSync(path.join(dir, "engine-log.jsonl"), "utf8").split("\n");
  const at = log.findIndex((l) => l.includes('"cmd":"submit"'));
  const entry = JSON.parse(log[at]);
  entry.response.events[0].text = "something else happened.";
  log[at] = JSON.stringify(entry);
  writeFileSync(path.join(dir, "engine-log.jsonl"), log.join("\n"));
  const judge = new ScriptedJudge();
  const check = await narrationCheck(PACK, dir, judge);
  assert.equal(check.ok, false);
  assert.match(check.lines[0], /didn't replay \(engine log line \d+ \(submit\)/);
  assert.equal(judge.batches.length, 0);
  assert.ok(!existsSync(path.join(dir, NARRATION_CHECK)));
});

/** A stand-in session: each turn runs `answer` with the session's tools, as the model would call them. */
function standIn(answer: (tools: SessionConfig["tools"], message: string, opened: number) => Promise<void>) {
  const opened: SessionConfig[] = [];
  let closed = 0;
  const open = (config: SessionConfig): TurnSession => {
    opened.push(config);
    const n = opened.length;
    return {
      turn: async (message) => {
        await answer(config.tools, message, n);
        return { text: "", final: "", usage: {} as never };
      },
      close: async () => void (closed += 1),
    };
  };
  return { open, opened, closed: () => closed };
}

const call = (tools: SessionConfig["tools"], args: Record<string, unknown>) => tools.find((t) => t.name === "report")!.handler(args, {});

test("the model judge opens a fresh session a batch with the report tool alone, and keeps only flags on its own lines (AGT-9)", async () => {
  const s = standIn(async (tools, message) => {
    const lines = [...message.matchAll(/^## Line (\d+)/gm)].map((m) => Number(m[1]));
    await call(tools, {
      flags: [
        { line: lines[0], claim: "c", kind: "hp", evidence_seq: [3] },
        { line: 999, claim: "not in this batch", kind: "hp", evidence_seq: [] },
      ],
      untracked: [{ line: lines[1], item: "a loaf of bread" }],
    });
  });
  const judge = new ModelJudge({ open: s.open });
  const report = await judge.judge("## Line 4 (to the table)\nx\n\n## Line 5 (to the table)\ny", [4, 5]);
  assert.deepEqual(report, { flags: [{ line: 4, claim: "c", kind: "hp", evidence_seq: [3] }], untracked: [{ line: 5, item: "a loaf of bread" }] });
  await judge.judge("## Line 6 (to the table)\nz", [6]);
  assert.equal(s.opened.length, 2, "one session a batch");
  assert.equal(s.closed(), 2);
  for (const config of s.opened) {
    assert.equal(config.systemPrompt, JUDGE_PROMPT);
    assert.deepEqual(config.choice, JUDGE_CHOICE);
    assert.deepEqual(config.tools.map((t) => t.name), ["report"]);
  }
  assert.deepEqual(JUDGE_CHOICE, { model: "claude-opus-5-5", effort: "low" });
});

test("a batch the model judge never reports on is asked once more, then the check stops (AGT-9)", async () => {
  let turns = 0;
  const once = standIn(async (tools, _message, n) => {
    turns += 1;
    if (n === 2) await call(tools, { flags: [] });
  });
  assert.deepEqual(await new ModelJudge({ open: once.open }).judge("## Line 1\nx", [1]), { flags: [], untracked: [] });
  assert.equal(turns, 2);
  const never = standIn(async () => undefined);
  await assert.rejects(new ModelJudge({ open: never.open }).judge("## Line 1\nx", [1]), /never called report for lines 1 to 1/);
  assert.equal(never.opened.length, 2);
});

test("the judge's prompt keeps to spec §4.3: the kinds, the three inventory flags, and untracked props (AGT-9)", () => {
  for (const kind of ["hp:", "death:", "position:", "condition:", "action:", "surrender:", "inventory:", "identity:"]) assert.ok(JUDGE_PROMPT.includes(`- ${kind}`), kind);
  assert.match(JUDGE_PROMPT, /inventory: only three things/);
  assert.match(JUDGE_PROMPT, /list those as untracked/);
  // The judge's batches are built from the digest alone: the planted fixture's first batch.
  const dir = plantedRun();
  return narrationCheck(PACK, dir, new ScriptedJudge()).then(() => {
    const first = batches(readDigest(dir))[0];
    assert.deepEqual(first.lines, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
  });
});

test("a check that fails after an earlier one leaves no check behind, so row 3 goes back to pending (AGT-9)", async () => {
  const dir = plantedRun();
  assert.ok((await narrationCheck(PACK, dir, new ScriptedJudge())).ok);
  assert.ok(existsSync(path.join(dir, NARRATION_CHECK)));
  const failing = { judge: async () => Promise.reject(new Error("offline")) };
  const check = await narrationCheck(PACK, dir, failing);
  assert.equal(check.ok, false);
  assert.ok(!existsSync(path.join(dir, NARRATION_CHECK)), "the old check is not the verdict's any more");
  assert.ok(existsSync(path.join(dir, PREVIOUS_CHECK)), "it is kept aside for the next attempt's answers");
  assert.ok((await narrationCheck(PACK, dir, new ScriptedJudge())).ok);
  assert.ok(existsSync(path.join(dir, NARRATION_CHECK)));
  assert.ok(!existsSync(path.join(dir, PREVIOUS_CHECK)));
});

test("an answer stays with its flag only while a new check reports the same claim under that id (AGT-9)", async () => {
  const dir = plantedRun();
  assert.ok((await narrationCheck(PACK, dir, new ScriptedJudge())).ok);
  const { adjacent, surrender } = planted(dir);
  const position: JudgeFlag = { line: adjacent, claim: "Bren is next to a goblin", kind: "position", evidence_seq: [] };
  const mercy: JudgeFlag = { line: surrender, claim: "a goblin surrenders", kind: "surrender", evidence_seq: [] };
  assert.ok((await narrationCheck(PACK, dir, new ScriptedJudge([position, mercy]))).ok);
  const answers = { [`n${adjacent}-1`]: { answer: "dismissed" }, [`n${surrender}-1`]: { answer: "confirmed" }, "refused:p7": { answer: "dismissed" } };
  writeFileSync(path.join(dir, CONFIRMATIONS_JSON), JSON.stringify(answers));
  // Run again: the same position claim, and another claim now holds the surrender line's first id.
  const other: JudgeFlag = { line: surrender, claim: "goblin_3 is unhurt", kind: "hp", evidence_seq: [] };
  assert.ok((await narrationCheck(PACK, dir, new ScriptedJudge([position, other, mercy]))).ok);
  const kept = JSON.parse(readFileSync(path.join(dir, CONFIRMATIONS_JSON), "utf8"));
  assert.deepEqual(Object.keys(kept).sort(), [`n${adjacent}-1`, "refused:p7"].sort(), "the surrender answer is dropped, not given to the hp claim");
});

test("lines said at one log head across a batch boundary carry their engine lines into the next batch (AGT-9)", () => {
  const record = (line: number, log_head: number, engine_lines: string[]): DigestRecord => ({
    line, text: `line ${line}`, channel: "table", log_head, scene: "s3", mode: "combat", round: 1, turn: null, combat_over: false,
    creatures: [], fled: [], adjacent: [], nearest_foe_ft: [], foes_ft: {}, engine_lines, inventory: [],
  });
  const run = { party: [], digests: [record(1, 4, ["3: bren hits goblin_1"]), record(2, 9, ["8: goblin_1 misses bren"]), record(3, 9, [])] } as unknown as DigestRun;
  const [first, second] = batches(run, 2);
  assert.match(first.text, /8: goblin_1 misses bren/);
  assert.match(second.text, /Engine lines from just before[^\n]*\n {2}8: goblin_1 misses bren\nNo engine lines since the line before\./);
  assert.doesNotMatch(second.text, /3: bren hits goblin_1/, "only the lines at the same log head carry");
});

test("a living-world run's judge is also asked the story-space question about the human's character; others drop that kind (AGT-91)", async () => {
  const s = standIn(async (tools) => {
    await call(tools, { flags: [{ line: 1, claim: "pleasant nothing", kind: "story_space", evidence_seq: [] }] });
  });
  const road = new ModelJudge({ open: s.open, storySpace: { human: "bren" } });
  assert.match(road.systemPrompt, /story_space: a line that opens a scene/);
  assert.match(road.systemPrompt, /the human's character \(bren in the party list\)/);
  assert.equal((await road.judge("## Line 1\nx", [1])).flags[0]!.kind, "story_space");
  assert.match(new ModelJudge({ storySpace: {} }).systemPrompt, /any party member \(no human is at this table\)/);
  const mill = new ModelJudge({ open: s.open });
  assert.equal(mill.systemPrompt, JUDGE_PROMPT);
  assert.deepEqual((await mill.judge("## Line 1\nx", [1])).flags, [], "The Silent Mill is not asked it");

  // The judge for a run folder follows its run record: a campaign is asked, The Silent Mill is not.
  const dir = mkdtempSync(path.join(tmpdir(), "judge-for-"));
  assert.equal(modelJudgeFor(dir).systemPrompt, JUDGE_PROMPT, "no run record: the plain judge");
  writeFileSync(path.join(dir, RUN_JSON), JSON.stringify({ run_format: RUN_FORMAT, seats: { human: "bren", ai: [] }, campaign: { start_day: 1, day_limit: 3 } }));
  assert.match(modelJudgeFor(dir).systemPrompt, /bren in the party list/);
});

test("a dog that bites in a fight that holds no dog is a not_in_fight flag: the batch shows who is in the fight (AGT-106)", async () => {
  const wolf = { handle: "wolf_1", name: "Wolf", side: "hostile", hp: 4, hp_max: 11, life_state: "alive" };
  const record: DigestRecord = {
    line: 7, text: "The stray dog leaps at the wolf and tears its flank.", channel: "table", log_head: 12, scene: "yard", mode: "combat", round: 2, turn: "bren", combat_over: false,
    creatures: [wolf], fled: [], fight: ["bren", "wolf_1"], adjacent: [], nearest_foe_ft: [], foes_ft: {}, engine_lines: ["11: bren hits wolf_1"], inventory: [],
  };
  const [batch] = batches({ party: [], digests: [record] } as unknown as DigestRun);
  assert.match(batch.text, /In the fight: bren, wolf_1\./);
  assert.match(JUDGE_PROMPT, /not_in_fight: in a fight/);
  // Out of a fight there is no list, and an older digest without the field reads the same.
  const [calm] = batches({ party: [], digests: [{ ...record, mode: "explore", fight: [] }, { ...record, line: 8, fight: undefined }] } as unknown as DigestRun);
  assert.doesNotMatch(calm.text, /In the fight/);
  const bite: JudgeFlag = { line: 7, claim: "the dog bites the wolf", kind: "not_in_fight", evidence_seq: [] };
  const s = standIn(async (tools) => {
    await call(tools, { flags: [bite] });
  });
  assert.deepEqual((await new ModelJudge({ open: s.open }).judge(batch.text, [7])).flags, [bite]);
});

test("a named person nobody has a record of is an unknown_person flag: the batch lists the world's people, every form (AGT-109)", async () => {
  const record: DigestRecord = {
    line: 3, text: "Garrick the miller waves you over.", channel: "table", log_head: 5, scene: "wendford", mode: "explore", round: null, turn: null, combat_over: false,
    creatures: [], fled: [], adjacent: [], nearest_foe_ft: [], foes_ft: {}, engine_lines: [], inventory: [],
    people: [
      { id: "osric_hale", name: "Osric Hale", names: ["Osric", "Осрик", "Осрика"], alive: true, place: "wendford" },
      { id: "odda_vell", name: "Odda Vell", names: ["Odda"], alive: false },
    ],
  };
  const [batch] = batches({ party: [], digests: [record, { ...record, line: 4 }] } as unknown as DigestRun);
  assert.match(batch.text, /The world's people \(every form of each name\):\n- osric_hale: called Osric Hale, Osric, Осрик, Осрика; alive, lives at wendford\n- odda_vell: called Odda Vell, Odda; dead/);
  assert.equal(batch.text.match(/The world's people/g)!.length, 1, "an unchanged list is not repeated in the batch");
  assert.match(JUDGE_PROMPT, /unknown_person: in a living world/);
  // Outside a living world there is no list.
  const [plain] = batches({ party: [], digests: [{ ...record, people: undefined }] } as unknown as DigestRun);
  assert.doesNotMatch(plain.text, /The world's people/);
  const stranger: JudgeFlag = { line: 3, claim: "Garrick waves the party over", kind: "unknown_person", evidence_seq: [] };
  const s = standIn(async (tools) => {
    // The card check's kind is never a narration line's.
    await call(tools, { flags: [stranger, { line: 3, claim: "x", kind: "invented_on_card", evidence_seq: [] }] });
  });
  assert.deepEqual((await new ModelJudge({ open: s.open }).judge(batch.text, [3, 4])).flags, [stranger]);
  // A batch with no people list (the Silent Mill) drops the kind: a wrong name there is identity.
  const t = standIn(async (tools) => void (await call(tools, { flags: [stranger] })));
  assert.deepEqual((await new ModelJudge({ open: t.open }).judge(plain.text, [3])).flags, []);
  assert.match(JUDGE_PROMPT, /A party member called by a wrong name is identity/);
  // A death between two lines of one batch prints the list again, with the change.
  const dead = { ...record, line: 4, people: [{ ...record.people![0], alive: false }, record.people![1]] };
  const [changed] = batches({ party: [], digests: [record, dead] } as unknown as DigestRun);
  assert.match(changed.text, /The world's people \(the list changed\):\n- osric_hale: called Osric Hale, Osric, Осрик, Осрика; dead/);
});

test("each card line the describer reworded goes to the judge beside its authored line, and an invention is an invented_on_card flag (AGT-109)", async () => {
  const dir = mkdtempSync(path.join(tmpdir(), "cards-"));
  const line = { line: 1, text: "The road is quiet.", channel: "table", log_head: 1, scene: "road", mode: "explore", round: null, turn: null, combat_over: false, creatures: [], fled: [], adjacent: [], nearest_foe_ft: [], foes_ft: {}, engine_lines: [], inventory: [] };
  writeFileSync(path.join(dir, NARRATION_DIGEST), [JSON.stringify({ kind: "run", party: [], narrations: 1, requests_replayed: 0, diverged: null }), JSON.stringify({ kind: "narration", ...line })].join("\n") + "\n");
  const described = (authored: string, shown: string) => JSON.stringify({ at: "t", speaker: "describe", channel: "to:bren", kind: "described", text: shown, rolls: [], log_head: 1, person: "shepherd_gwyn", authored });
  writeFileSync(
    path.join(dir, "transcript.jsonl"),
    [described("A shepherd with a name for every sheep.", "A shepherd who knows each of her sheep by name."), described("The headman of Wendford.", "Wendford's headman, who owes the miller money.")].join("\n") + "\n",
  );
  const judge = new ScriptedJudge([], undefined, new Map([["Wendford's headman, who owes the miller money.", "a debt to the miller"]]));
  const check = await narrationCheck(REPO, dir, judge);
  assert.ok(check.ok, check.lines.join("\n"));
  assert.equal(judge.cards.length, 2, "every pair is put to the judge");
  const flags = readFileSync(path.join(dir, NARRATION_CHECK), "utf8").trim().split("\n").map((l) => JSON.parse(l));
  assert.deepEqual(flags, [{ id: "c2-1", line: 2, claim: "a debt to the miller", kind: "invented_on_card", evidence_seq: [], text: "Wendford's headman, who owes the miller money. (authored: The headman of Wendford.)" }]);
  assert.ok(check.lines.some((l) => l.startsWith("- c2-1 (card line 2, invented_on_card): a debt to the miller.")));
  // The model judge: a session of its own with the verdict tool alone.
  const s = standIn(async (tools, message) => {
    assert.match(message, /^Authored: The headman of Wendford\.\nShown: /);
    await tools.find((t) => t.name === "verdict")!.handler({ invented: true, claim: "a debt" }, {});
  });
  assert.deepEqual(await new ModelJudge({ open: s.open }).card("The headman of Wendford.", "Wendford's headman, who owes money."), { invented: true, claim: "a debt" });
  assert.deepEqual(s.opened.map((c) => c.tools.map((t) => t.name)), [["verdict"]]);
});
