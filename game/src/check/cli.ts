// `npm run audit:narration -- <run-dir> [--pack DIR] [--batches | --judge answers|model|scripted]`:
// the narration check over a finished run folder (narration.ts), then the verdict again.
//   --batches         writes `narration-batches.md`, the questions Dina answers (`/dina check`), and stops;
//   --judge answers   (the default) reads her `judge-answers.json` and writes `narration-check.jsonl`;
//   --judge model     the Agent SDK judge on Claude, until it leaves the table (decision 0110);
//   --judge scripted  reports nothing and calls no model, for a test.
import { existsSync, rmSync } from "node:fs";
import path from "node:path";
import { parseArgs } from "node:util";
import { setTurnTracer } from "../agents/sdk-session.ts";
import { refuseApiKey } from "../play/run.ts";
import { tracerFromEnv } from "../tracing.ts";
import { packOfRun, tagsOfRun } from "../play/record.ts";
import { writeVerdict } from "../play/verdict.ts";
import { FileJudge, writeRequests } from "./answers.ts";
import { NARRATION_DIGEST } from "./digest.ts";
import { ScriptedJudge, type Judge } from "./judge.ts";
import { modelJudgeFor, narrationCheck } from "./narration.ts";

const JUDGES = ["answers", "model", "scripted"];
const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: { pack: { type: "string" }, judge: { type: "string", default: "answers" }, batches: { type: "boolean", default: false }, "new-digest": { type: "boolean", default: false } },
});
const dir = positionals[0];
if (!dir || !existsSync(dir) || !JUDGES.includes(values.judge!)) {
  console.error("usage: npm run audit:narration -- <run-dir> [--pack DIR] [--batches | --judge answers|model|scripted] [--new-digest]");
  process.exit(2);
}
const pack = values.pack ?? packOfRun(dir);
// A digest from an older build is replayed again only when asked: it is the engine's word for that run.
if (values["new-digest"]) rmSync(path.join(dir, NARRATION_DIGEST), { force: true });
if (values.batches) {
  const wrote = await writeRequests(pack, dir);
  console.log(wrote.line);
  process.exit(wrote.ok ? 0 : 1);
}
if (values.judge === "model") refuseApiKey();
// The model judge's turns join the run's Langfuse session when tracing is on (AGT-16).
const tracer = values.judge === "model" ? await tracerFromEnv({ sessionId: path.basename(path.resolve(dir)), tags: [...tagsOfRun(dir), "audit:narration"] }) : undefined;
setTurnTracer(tracer);
let judge: Judge;
try {
  judge = values.judge === "answers" ? FileJudge.of(dir) : values.judge === "scripted" ? new ScriptedJudge() : modelJudgeFor(dir);
} catch (error) {
  console.error((error as Error).message);
  process.exit(1);
}
const check = await narrationCheck(pack, dir, judge).finally(() => tracer?.flush());
for (const line of check.lines) console.log(line);
const verdict = writeVerdict(dir);
console.log(`Verdict: ${verdict.verdict}: ${verdict.why}`);
process.exit(check.ok ? 0 : 1);
