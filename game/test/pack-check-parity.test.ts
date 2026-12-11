// The Rust pack check finds what the TS one finds (CON-52, design rust-table-design.md §7.2):
// `cargo run -p xtask -- pack check --json` checks each pack with the engine in its own process,
// and this test holds its report against `checkPack`'s on every pack in `scenarios/`, on every
// mistake `pack-plants.ts` plants and on every text-scene mistake, problem for problem and in
// order. Two kinds of plant are held loosely, since the two readers word them differently: a
// skeleton field of the wrong shape (zod against serde) and a header field of the wrong shape.
// `$NAT20_XTASK` names a built xtask (CI's ts job has no Rust toolchain); otherwise cargo runs it.
// Needs `cargo build -p nat20-api-server` for the TS check's engine.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/paths.ts";
import { checkPack, repoPacks } from "../src/pack/check.ts";
import { buildTextYard } from "../src/play/text-yard-proof.ts";
import { campaignMill, PLANTS, planted, WEND } from "./pack-plants.ts";

interface Report {
  title?: string;
  loaded: string[];
  problems: string[];
  warnings: string[];
}

function rustCheck(packs: string[]): Report[] {
  const args = ["pack", "check", "--json", ...packs];
  const binary = process.env.NAT20_XTASK;
  const run = binary
    ? spawnSync(binary, args, { cwd: REPO, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", ...args], { cwd: REPO, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  assert.ok(run.status === 0 || run.status === 1, `xtask pack check failed: ${run.error?.message ?? run.stderr}`);
  const reports = JSON.parse(run.stdout) as Report[];
  // Exit 1 exactly when a pack has problems, as without --json.
  assert.equal(run.status, reports.some((r) => r.problems.length > 0) ? 1 : 0, "xtask pack check --json exit status");
  return reports;
}

/** The report without its pack path, which each side writes in its own form. */
const bare = ({ title, loaded, problems, warnings }: Report): Report => ({ ...(title === undefined ? {} : { title }), loaded, problems, warnings });

/** Plants whose problem each side words its own way: both must fail the pack at the same step. */
const LOOSE = new Set(["a field the schema doesn't have", "a header field of the wrong shape"]);

const YARD = readFileSync(path.join(REPO, "scenarios/the_silent_mill/scenes/s3_mill_yard.md"), "utf8");

/** The text-scene plants of `text-scene.test.ts`, as options of `buildTextYard`. */
const TEXT_PLANTS: Array<[string, Parameters<typeof buildTextYard>[1]]> = [
  ["a text scene that passes", {}],
  ["a header field of the wrong shape", { yard: YARD.replace("later: [snitt]", "later: snitt"), places: false }],
  ["a creature the list doesn't have", { yard: YARD.replace("(`wolf`)", "(`dire_wolf`)") }],
  ["an anchor the place doesn't have", { yard: YARD.replace("(`kennel`)", "(`dog_house`)") }],
  ["a scene the skeleton doesn't list", { yard: YARD.replace("`s4_captured_goblin`", "`s4_prisoner`") }],
  ["a person the skeleton doesn't list", { yard: YARD.replace("later: [snitt]", "later: [snit]") }],
  ["a deed nothing reads", { yard: YARD.replace("remember: yard_to_the_end", "remember: yard_cleared") }],
  [
    "a deed a typed check writes and nothing reads",
    { yard: YARD.replace("later: [snitt]", "later: [snitt]\nchecks:\n  - id: search_the_kennel\n    test: { kind: skill, skill: investigation }\n    dc: 12\n    on_success: [{ kind: remember, deed: kennel_searched }]") },
  ],
  ["a way in the place doesn't have", { yard: YARD.replace("later: [snitt]", "later: [snitt]\nenter: back_door"), places: false }],
  ["an engine file not generated", { places: false }],
  ["no list of creatures to stand it with", { edit: (s) => void (s.stat_blocks = []) }],
];

async function compare(cases: Array<[string, string]>): Promise<void> {
  const rust = rustCheck(cases.map(([, pack]) => pack));
  assert.equal(rust.length, cases.length);
  for (const [i, [name, pack]] of cases.entries()) {
    const ts = bare(await checkPack(pack));
    const rs = bare(rust[i]);
    if (LOOSE.has(name)) {
      assert.ok(ts.problems.length > 0 && rs.problems.length > 0, `${name}: both checks fail it (TS ${JSON.stringify(ts.problems)}, Rust ${JSON.stringify(rs.problems)})`);
      assert.deepEqual(rs.loaded, ts.loaded, `${name}: loaded`);
      continue;
    }
    assert.deepEqual(rs, ts, name);
  }
}

test("the Rust pack check reports what the TS one does on every pack in scenarios/", async () => {
  await compare(repoPacks().map((pack) => [pack, pack]));
});

test("the Rust pack check reports what the TS one does on every planted mistake", async () => {
  const plants = PLANTS.map(([name, edit]) => [name, planted(edit)] as const);
  try {
    await compare(plants.map(([name, p]) => [name, p.pack]));
  } finally {
    for (const [, p] of plants) p.close();
  }
});

test("the Rust pack check reports what the TS one does on a campaign: started, warned of its deck, refused", async () => {
  const noExits = (s: { scenes: Array<{ exits: unknown[] }> }) => {
    for (const scene of s.scenes) scene.exits = [];
  };
  const packs = [
    ["a campaign the engine starts", campaignMill(WEND, noExits)],
    // MAP-11: a route that stays in Wendford meets no fight, which the engine's deck warns of.
    ["a campaign with a deck warning", campaignMill({ ...WEND, route: ["wendford"] }, noExits)],
    ["a campaign the engine refuses", campaignMill({ ...WEND, start: "the_moon" })],
  ] as const;
  try {
    await compare(packs.map(([name, p]) => [name, p.pack]));
  } finally {
    for (const [, p] of packs) p.close();
  }
});

test("the Rust pack check reports what the TS one does on every planted text-scene mistake", async () => {
  const roots: string[] = [];
  try {
    const cases = TEXT_PLANTS.map(([name, options]): [string, string] => {
      const root = mkdtempSync(path.join(tmpdir(), "text-scene-parity-"));
      roots.push(root);
      return [name, buildTextYard(root, options)];
    });
    await compare(cases);
  } finally {
    for (const root of roots) rmSync(root, { recursive: true, force: true });
  }
});
