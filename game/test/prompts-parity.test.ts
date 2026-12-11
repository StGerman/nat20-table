// The Rust table reads the prompt files as the TS table does (CON-51): `cargo run -p xtask --
// prompts parts` prints each file's version, label and parts in order, as `nat20_table::prompts`
// reads them, and this test holds that against `parsePromptFile` and `promptParts`. The prompt
// text goes into every model request, so a part read differently would change what the model is
// told. `$NAT20_XTASK` names a built xtask; otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { PROMPT_NAMES, promptParts, readPromptFile } from "../src/agents/prompts.ts";
import { REPO } from "../src/paths.ts";

test("the Rust table reads every prompt file's version and parts as the TS table does", () => {
  const args = ["prompts", "parts"];
  const binary = process.env.NAT20_XTASK;
  const run = binary
    ? spawnSync(binary, args, { cwd: REPO, encoding: "utf8" })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", ...args], { cwd: REPO, encoding: "utf8" });
  assert.equal(run.status, 0, `xtask prompts parts failed: ${run.error?.message ?? run.stderr}`);
  const rust = JSON.parse(run.stdout) as Record<string, { version: number | null; label: string | null; parts: Array<[string, string]> }>;
  for (const name of PROMPT_NAMES) {
    const file = readPromptFile(name);
    assert.deepEqual(rust[name], { version: file.version ?? null, label: file.label ?? null, parts: [...promptParts(file.text)] }, name);
  }
});
