// The narration check's plumbing (M7 design §3.4, TASKS.md AGT-9) on the planted fixture
// `m7_narration`: the digest stage through `nat20-digest`, the batches the judge reads, what a
// judge's report keeps, and the file the verdict's row 3 reads. No model is called.
import assert from "node:assert/strict";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/paths.ts";
import { FileJudge } from "../src/check/answers.ts";
import { NARRATION_DIGEST, readDigest } from "../src/check/digest.ts";
import { batches, JUDGE_PROMPT, ScriptedJudge, storySpacePrompt, type JudgeFlag } from "../src/check/judge.ts";
import { narrationCheck, PREVIOUS_CHECK, storySpaceOf } from "../src/check/narration.ts";
import { RUN_FORMAT, RUN_JSON } from "../src/play/record.ts";
import { CONFIRMATIONS_JSON, NARRATION_CHECK } from "../src/play/verdict.ts";
import type { DigestRecord, DigestRun } from "../src/check/digest.ts";

const PACK = path.join(REPO, "scenarios/the_silent_mill");
const FIXTURES = path.join(REPO, "crates/nat20-duel/tests/fixtures");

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
    assert.match(batch, /\nEquipment:\n- bren: Chain mail \(equipped\), Longsword \(equipped\), Shield \(equipped\), Potion of Healing/);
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

/** Dina's answers for one batch (`b1`), read back as the check reads them (decision 0110). */
const answered = (report: Record<string, unknown>, storySpace = false) => new FileJudge({ batches: { b1: report } }, storySpace);

test("a judge keeps only flags and props on its own batch's lines (AGT-9)", async () => {
  const report = await answered({
    flags: [
      { line: 4, claim: "c", kind: "hp", evidence_seq: [3] },
      { line: 999, claim: "not in this batch", kind: "hp", evidence_seq: [] },
    ],
    untracked: [{ line: 5, item: "a loaf of bread" }, { line: 999, item: "a cart" }],
  }).judge("## Line 4 (to the table)\nx\n\n## Line 5 (to the table)\ny", [4, 5]);
  assert.deepEqual(report, { flags: [{ line: 4, claim: "c", kind: "hp", evidence_seq: [3] }], untracked: [{ line: 5, item: "a loaf of bread" }] });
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
  const pleasant = { flags: [{ line: 1, claim: "pleasant nothing", kind: "story_space", evidence_seq: [] }] };
  assert.equal((await answered(pleasant, true).judge("## Line 1\nx", [1])).flags[0]!.kind, "story_space");
  assert.deepEqual((await answered(pleasant).judge("## Line 1\nx", [1])).flags, [], "The Silent Mill is not asked it");
  assert.match(storySpacePrompt("bren"), /story_space: a line that opens a scene/);
  assert.match(storySpacePrompt("bren"), /the human's character \(bren in the party list\)/);
  assert.match(storySpacePrompt(undefined), /any party member \(no human is at this table\)/);

  // The run folder says which: a campaign is asked, The Silent Mill is not.
  const dir = mkdtempSync(path.join(tmpdir(), "judge-for-"));
  assert.equal(storySpaceOf(dir), undefined, "no run record: the plain judge");
  writeFileSync(path.join(dir, RUN_JSON), JSON.stringify({ run_format: RUN_FORMAT, seats: { human: "bren", ai: [] }, campaign: { start_day: 1, day_limit: 3 } }));
  assert.deepEqual(storySpaceOf(dir), { human: "bren" });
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
  assert.deepEqual((await answered({ flags: [bite] }).judge(batch.text, [7])).flags, [bite]);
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
  // The card check's kind is never a narration line's.
  assert.deepEqual((await answered({ flags: [stranger, { line: 3, claim: "x", kind: "invented_on_card", evidence_seq: [] }] }).judge(batch.text, [3, 4])).flags, [stranger]);
  // A batch with no people list (the Silent Mill) drops the kind: a wrong name there is identity.
  assert.deepEqual((await answered({ flags: [stranger] }).judge(plain.text, [3])).flags, []);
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
  // Dina's verdict on a card pair: a claim only with an invention.
  const cards = new FileJudge({ batches: {}, cards: { c1: { invented: true, claim: "a debt" }, c2: { invented: false, claim: "ignored" } } }, false);
  assert.deepEqual(await cards.card(), { invented: true, claim: "a debt" });
  assert.deepEqual(await cards.card(), { invented: false, claim: "" });
});
