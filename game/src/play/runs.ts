// DEPRECATED(CON-56): port only `upload`, to `nat20-dev runs upload` (crate nat20-devkit); verdict, finish and seat go (F22, N14 narrowed to p95, N22; Stas, 2026-12-11).
// Post-run stages over a run folder, again (M7 design §3.3, TASKS.md AGT-14). Each reads the folder
// and writes its own file, so a run cut off in a stage is finished later without a replay:
//   npm run runs:verdict -- <run-dir>   recomputes verdict.json and the verdict block in report.md
//   npm run runs:finish -- <run-dir>    runs the stages whose files are missing (the audit, the
//                                       narration digest, the report), then the verdict
//   runs.ts upload [<run-dir>]          uploads the folder to the runs repo, or every folder in runs/,
//                                       recomputing the verdict there; Rust runs are left to
//                                       cargo run --release --locked -p nat20-devkit -- runs upload
//   npm run runs:seat -- <run-dir>      prints what a seat would have drawn in an all-AI run, from
//                                       the opening to its first own-move card (AGT-103: run 1's Vera read)
// The verdict needs nothing but the folder, so a thread can recompute it once Stas has answered the
// flags in confirmations.json.
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { REPO } from "../paths.ts";
import { NARRATION_DIGEST } from "../check/digest.ts";
import { narrationDigest } from "../check/narration.ts";
import { packOfRun, readRunRecord } from "./record.ts";
import { audit, timingLines } from "./run.ts";
import { UPLOAD_SETUP, uploadRun, uploadTarget } from "./upload.ts";
import { AUDIT_JSON, writeVerdict } from "./verdict.ts";
import { seatReplay } from "./seat-replay.ts";

const [stage, dir] = process.argv.slice(2);

function rustRun(run: string): boolean {
  try {
    return JSON.parse(readFileSync(path.join(run, "run.json"), "utf8"))?.build?.table === "rust";
  } catch {
    return false;
  }
}
if (stage === "upload") {
  const repo = uploadTarget({});
  if (!repo) {
    console.error(UPLOAD_SETUP);
    process.exit(2);
  }
  // Every run folder in runs/ when none is named: old runs go up, runs already there are skipped.
  // The Rust table's runs (build.table "rust" in run.json) have no verdict: `nat20-dev runs upload`
  // sends them, and a verdict written here would be one they never had.
  const out = path.join(REPO, "runs");
  const dirs = dir ? [dir] : existsSync(out) ? readdirSync(out, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => path.join(out, d.name)) : [];
  let failed = 0;
  for (const run of dirs) {
    if (rustRun(run)) {
      console.log(`${path.basename(run)}: skipped: the Rust table's run; cargo run --manifest-path ${path.join(REPO, "Cargo.toml")} --release --locked -p nat20-devkit -- runs upload ${run} sends it`);
      if (dir) failed += 1;
      continue;
    }
    const result = uploadRun(run, { repo });
    if (!result.ok && !result.skipped) failed += 1;
    console.log(`${path.basename(run)}: ${result.ok ? `${result.changed ? `commit ${result.commit}` : "up to date"}${result.pushed ? ", pushed" : ""}. ${result.where}` : result.why}`);
  }
  process.exit(failed === 0 ? 0 : 1);
}
if (stage === "seat" && dir && existsSync(dir)) {
  console.log(seatReplay(dir).join("\n"));
  process.exit(0);
}
if (!dir || !["verdict", "finish"].includes(stage) || !existsSync(dir)) {
  console.error("usage: npm run runs:verdict -- <run-dir>, npm run runs:finish -- <run-dir>, npm run runs:seat -- <run-dir>, or node --experimental-strip-types --no-warnings game/src/play/runs.ts upload [<run-dir>]");
  process.exit(2);
}
const pack = packOfRun(dir);
if (stage === "finish" && !existsSync(path.join(dir, AUDIT_JSON))) {
  console.log(`Running the audit and leak scan over ${dir}`);
  writeFileSync(path.join(dir, AUDIT_JSON), JSON.stringify(audit(pack, dir), null, 2) + "\n");
}
// The digest only: the narration check is Dina's, outside the table (decision 0110).
if (stage === "finish" && !existsSync(path.join(dir, NARRATION_DIGEST))) {
  console.log(`Writing the narration digest for ${dir}`);
  for (const line of narrationDigest(pack, dir).lines) console.log(line);
}
if (stage === "finish" && !existsSync(path.join(dir, "report.md"))) {
  // The run stopped before its report: the timing table from run.json stands in for it. The
  // in-play counts (talk rounds, reactions) were the process's own and are not in the folder.
  const run = readRunRecord(dir);
  console.log(`Writing ${path.join(dir, "report.md")} from ${path.join(dir, "run.json")}`);
  const lines = [`# Run ${run.run_id}`, "", `Written by runs:finish: the run stopped before its own report, so this one has only what run.json holds.`, "", ...timingLines(run)];
  writeFileSync(path.join(dir, "report.md"), lines.join("\n") + "\n");
}
const verdict = writeVerdict(dir);
console.log(`Verdict: ${verdict.verdict}: ${verdict.why}`);
for (const row of verdict.rows) console.log(`- ${row.row} ${row.title}: ${row.status} (${row.detail})`);
