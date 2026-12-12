// Dina's narration check (decision 0110) on the planted fixture `m7_narration`: the questions file
// she reads, her answers read back through `FileJudge` into `narration-check.jsonl`, and the run
// end's digest-only stage. No model is called.
import assert from "node:assert/strict";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/paths.ts";
import { FileJudge, JUDGE_ANSWERS, JUDGE_BATCHES, writeRequests } from "../src/check/answers.ts";
import { NARRATION_DIGEST, readDigest } from "../src/check/digest.ts";
import { batches, JUDGE_PROMPT } from "../src/check/judge.ts";
import { narrationCheck, narrationDigest } from "../src/check/narration.ts";
import { NARRATION_CHECK } from "../src/play/verdict.ts";

const PACK = path.join(REPO, "scenarios/the_silent_mill");
const FIXTURES = path.join(REPO, "crates/nat20-duel/tests/fixtures");

function plantedRun(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "dina-"));
  for (const file of ["transcript.jsonl", "engine-log.jsonl"]) copyFileSync(path.join(FIXTURES, `m7_narration.${file}`), path.join(dir, file));
  return dir;
}

test("the run end writes the digest and no check; the verdict's row 3 waits for nobody (0110)", () => {
  const dir = plantedRun();
  const stage = narrationDigest(PACK, dir);
  assert.ok(stage.ok, stage.lines.join("\n"));
  assert.ok(existsSync(path.join(dir, NARRATION_DIGEST)));
  assert.ok(!existsSync(path.join(dir, NARRATION_CHECK)), "no judge at the table");
  assert.match(stage.lines[0], /\/dina check /);
});

test("--batches writes the rules and every batch under its key, as the judge always read them", async () => {
  const dir = plantedRun();
  const wrote = await writeRequests(PACK, dir);
  assert.ok(wrote.ok, wrote.line);
  const text = readFileSync(path.join(dir, JUDGE_BATCHES), "utf8");
  assert.ok(text.includes(JUDGE_PROMPT), "the rules are judge.ts's own text");
  const all = batches(readDigest(dir));
  assert.match(wrote.line, new RegExp(`${all.length} batches`));
  for (const [i, b] of all.entries()) assert.ok(text.includes(`## b${i + 1} (lines ${b.lines[0]} to ${b.lines.at(-1)})\n\n${b.text}`), `b${i + 1}`);
  assert.doesNotMatch(text, /story_space: a line that opens/, "a run with no campaign is not asked the story-space question");
});

test("Dina's answers become today's narration-check.jsonl; a missing batch stops the check", async () => {
  const dir = plantedRun();
  await writeRequests(PACK, dir);
  const run = readDigest(dir);
  const adjacent = run.digests.find((d) => d.text.includes("toe to toe"))!.line;
  const all = batches(run);
  const at = all.findIndex((b) => b.lines.includes(adjacent));
  const answers = { batches: Object.fromEntries(all.map((b, i) => [`b${i + 1}`, { flags: i === at ? [{ line: adjacent, claim: "Bren is next to a goblin", kind: "position", evidence_seq: [] }, { line: adjacent, claim: "a planned rest", kind: "story_space", evidence_seq: [] }] : [] }])) };
  writeFileSync(path.join(dir, JUDGE_ANSWERS), JSON.stringify(answers));
  const check = await narrationCheck(PACK, dir, FileJudge.of(dir));
  assert.ok(check.ok, check.lines.join("\n"));
  const written = readFileSync(path.join(dir, NARRATION_CHECK), "utf8").trim().split("\n").map((l) => JSON.parse(l));
  // The story-space kind is dropped outside a living-world run, as it always was.
  assert.deepEqual(written.map((f) => [f.id, f.kind]), [[`n${adjacent}-1`, "position"]]);

  delete (answers.batches as Record<string, unknown>)[`b${all.length}`];
  writeFileSync(path.join(dir, JUDGE_ANSWERS), JSON.stringify(answers));
  const short = await narrationCheck(PACK, dir, FileJudge.of(dir));
  assert.equal(short.ok, false);
  assert.match(short.lines[0], new RegExp(`has no valid b${all.length}`));
});

test("an unreadable answers file sets the old check aside like any failed judge; new questions drop old answers", async () => {
  const dir = plantedRun();
  await writeRequests(PACK, dir);
  const all = batches(readDigest(dir));
  writeFileSync(path.join(dir, JUDGE_ANSWERS), JSON.stringify({ batches: Object.fromEntries(all.map((_, i) => [`b${i + 1}`, { flags: [] }])) }));
  assert.ok((await narrationCheck(PACK, dir, FileJudge.of(dir))).ok);
  assert.ok(existsSync(path.join(dir, NARRATION_CHECK)));
  writeFileSync(path.join(dir, JUDGE_ANSWERS), "{ not json");
  const broken = await narrationCheck(PACK, dir, FileJudge.of(dir));
  assert.equal(broken.ok, false);
  assert.match(broken.lines[0], /is not JSON/);
  assert.ok(!existsSync(path.join(dir, NARRATION_CHECK)), "no stale check stays current");
  // Writing the questions again removes answers to the old ones.
  await writeRequests(PACK, dir);
  assert.ok(!existsSync(path.join(dir, JUDGE_ANSWERS)));
  assert.match((await narrationCheck(PACK, dir, FileJudge.of(dir))).lines[0], /run \/dina check first/);
});

