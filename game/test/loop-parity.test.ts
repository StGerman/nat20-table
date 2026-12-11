// The Rust table loop plays a game as the TS loop does (CON-54 PR 1): this test plays seeded games
// with scripted agents on `loop.ts` over a real engine, and `cargo run -p xtask -- table` plays the
// same setup on `nat20_table::table_loop` over the engine in process. The run files the game
// fixtures keep (the transcript, the seat inputs, the session log) must be equal byte for byte;
// so must every briefing and scene summary each agent was given, in order, and the run report
// (its clock readings aside). The scripted agents are the same on both sides, so any difference
// is the loop's. The games: the yard fight with three AI players (both combat policies, the
// situation panel on and off), the Milestone 3 trail with the human alone, and the whole party
// walked scene by scene (explore and talk rounds, then a fight), each on several seeds; the
// committed fixtures `m5_yard` and `m3_trail` are two of them. `$NAT20_XTASK` names a built
// xtask; otherwise cargo builds and runs it. Needs `cargo build -p nat20-api-server`.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO, SESSION_LOG } from "../src/engine.ts";
import { TableLoop } from "../src/table/loop.ts";
import { rescueThenAttack, ScriptedPlayer, ScriptedSeat, walkOnDm, type ScriptedDm } from "../src/table/scripted.ts";
import { testTable } from "./helpers.ts";
import { trailDm, yardDm } from "./scripts.ts";

const FILES = ["transcript.jsonl", "inputs.jsonl", SESSION_LOG];

/** One game, as `xtask table` reads it. */
interface Setup {
  seed: number;
  scene: string;
  players: Array<{ handle: string; combat?: "rescue_then_attack" }>;
  seat: { policy: "fight" };
  dm: { kind: "yard" } | { kind: "trail" } | { kind: "walk_on"; order: string[]; fights: Record<string, string>; party: string[] };
  situation?: boolean;
}

function scripted(setup: Setup): ScriptedDm {
  const dm = setup.dm;
  return dm.kind === "yard" ? yardDm() : dm.kind === "trail" ? trailDm() : walkOnDm(dm.order, dm.fights, dm.party);
}

/** What each agent was told, by seat (`dm` or a player's handle), as `xtask table` writes it in `briefings.json`. */
type Heard = Record<string, Array<{ wake: string; briefing: string } | { scene: string }>>;

/** Plays `setup` on the TS loop, as `loop.test.ts` does: its run folder and what each agent was told. */
async function playTs(setup: Setup): Promise<{ runDir: string; heard: Heard; report: unknown }> {
  const handles = setup.players.map((p) => p.handle);
  const t = await testTable({ seed: setup.seed, players: handles, seat: new ScriptedSeat("bren", [], ScriptedSeat.fight, handles) });
  const heard: Heard = {};
  const note = (seat: string, entry: Heard[string][number]) => (heard[seat] ??= []).push(entry);
  const players = setup.players.map((p) => {
    const player = new ScriptedPlayer(p.handle, p.combat ? { combat: rescueThenAttack } : {});
    const [wake, newScene] = [player.wake.bind(player), player.newScene.bind(player)];
    player.wake = (w, briefing, tools) => (note(p.handle, { wake: w, briefing }), wake(w, briefing, tools));
    player.newScene = (summary) => (note(p.handle, { scene: summary }), newScene(summary));
    return player;
  });
  const dm = scripted(setup);
  const dmWake = dm.wake.bind(dm);
  dm.wake = (w, briefing, tools) => (note("dm", { wake: w, briefing }), dmWake(w, briefing, tools));
  const loop = new TableLoop({ table: t.table, dm, players, maxSteps: 400, situation: setup.situation });
  try {
    const report = await loop.run(setup.scene);
    return { runDir: t.runDir, heard, report: JSON.parse(JSON.stringify(report)) };
  } finally {
    t.close();
  }
}

/** Plays `setup` on the Rust loop into `runDir`: its run report. */
function playRust(setup: Setup, file: string, runDir: string): unknown {
  writeFileSync(file, JSON.stringify(setup));
  const binary = process.env.NAT20_XTASK;
  const run = binary
    ? spawnSync(binary, ["table", file, runDir], { cwd: REPO, encoding: "utf8", maxBuffer: 1 << 28 })
    : spawnSync("cargo", ["run", "--quiet", "--locked", "-p", "xtask", "--", "table", file, runDir], { cwd: REPO, encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, `xtask table failed: ${run.error?.message ?? run.stderr}`);
  return JSON.parse(run.stdout);
}

/** A run report with its clock readings left out (`started_at`, `wall_ms`, a lift chance's `at`, ...). */
function untimed(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(untimed);
  if (value === null || typeof value !== "object") return value;
  return Object.fromEntries(Object.entries(value).filter(([k]) => !/(_ms|Ms|_at)$|^at$/.test(k)).map(([k, v]) => [k, untimed(v)]));
}

/** Names the first line that differs: a whole-file diff is cut short in the test output. */
function sameFile(name: string, rust: string, ts: string): void {
  if (rust === ts) return;
  const [r, t] = [rust.split("\n"), ts.split("\n")];
  const at = r.findIndex((line, i) => line !== t[i]);
  const line = at < 0 ? t.length : at;
  assert.fail(`${name} differs at line ${line + 1}\n  rust: ${r[line]?.slice(0, 600)}\n  ts:   ${t[line]?.slice(0, 600)}`);
}

const party = (combat?: "rescue_then_attack") => ["torva", "maren", "ilsa"].map((handle) => ({ handle, ...(combat ? { combat } : {}) }));

const WALKERS = ["bren", "torva", "maren", "ilsa"];

const GAMES: Setup[] = [
  // m5_yard and m3_trail, as the committed fixtures play them.
  { seed: 23, scene: "m5_s3_yard", players: party(), seat: { policy: "fight" }, dm: { kind: "yard" }, situation: true },
  { seed: 5, scene: "m3_s1_green", players: [], seat: { policy: "fight" }, dm: { kind: "trail" } },
  ...[1, 2, 3, 7].map((seed): Setup => ({ seed, scene: "m5_s3_yard", players: party(), seat: { policy: "fight" }, dm: { kind: "yard" }, situation: seed % 2 === 1 })),
  ...[4, 9].map((seed): Setup => ({ seed, scene: "m5_s3_yard", players: party("rescue_then_attack"), seat: { policy: "fight" }, dm: { kind: "yard" }, situation: true })),
  ...[1, 2, 8].map((seed): Setup => ({ seed, scene: "m3_s1_green", players: [], seat: { policy: "fight" }, dm: { kind: "trail" }, situation: seed === 8 })),
  // The whole party walked from the test scene `party` along the trail: explore and talk rounds, then the yard fight.
  ...[5, 6, 11].map((seed): Setup => ({ seed, scene: "party", players: party(seed === 6 ? "rescue_then_attack" : undefined), seat: { policy: "fight" }, dm: { kind: "walk_on", order: ["party", "m3_s2_road", "m3_s3_yard"], fights: { m3_s3_yard: "yard_fight" }, party: WALKERS }, situation: seed === 11 })),
];

test("the Rust table loop writes the same transcript, seat inputs, session log, briefings and report as the TS loop (CON-54)", async () => {
  const dir = mkdtempSync(path.join(tmpdir(), "loop-parity-"));
  try {
    for (const [k, setup] of GAMES.entries()) {
      const name = `${setup.dm.kind} seed ${setup.seed}${setup.players[0]?.combat ? " rescue" : ""}${setup.situation ? " situation" : ""}`;
      const { runDir: tsDir, heard, report } = await playTs(setup);
      const rustDir = path.join(dir, `rust-${k}`);
      const rustReport = playRust(setup, path.join(dir, `setup-${k}.json`), rustDir);
      for (const file of FILES) sameFile(`${name}: ${file}`, readFileSync(path.join(rustDir, file), "utf8"), readFileSync(path.join(tsDir, file), "utf8"));
      const told = JSON.parse(readFileSync(path.join(rustDir, "briefings.json"), "utf8")) as Heard;
      for (const seat of new Set([...Object.keys(heard), ...Object.keys(told)])) {
        (heard[seat] ?? []).forEach((entry, i) => assert.deepEqual(told[seat]?.[i], entry, `${name}: what ${seat} was told, entry ${i + 1}`));
        assert.equal(told[seat]?.length ?? 0, heard[seat]?.length ?? 0, `${name}: how often ${seat} was told something`);
      }
      assert.deepEqual(untimed(rustReport), untimed(report), `${name}: the run report`);
      rmSync(tsDir, { recursive: true, force: true });
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
