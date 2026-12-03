// What a run folder records about the run itself (M7 spec §4.1, design §3.1, TASKS.md AGT-14):
// `run.json`, written when the run starts and again when it ends, so a crash still leaves the run's
// identity behind. Run folders stay out of the repo (`runs/` is gitignored); they go to the runs repo.
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Handle } from "@nat20-table/engine-client";
import { REPO } from "../paths.ts";
import type { SceneTime } from "../table/loop.ts";
import type { StopKind } from "../table/types.ts";
import { benchPack } from "./bench.ts";
import type { RosterRecord } from "./roster.ts";
import type { Settings } from "./settings.ts";

/** The JSON lines of a run file, none when it is missing. */
export function readLines<T>(file: string): T[] {
  if (!existsSync(file)) return [];
  return readFileSync(file, "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => JSON.parse(line) as T);
}

/** The run folder's format: bumped when a file in it changes shape. */
export const RUN_FORMAT = 1;

export const RUN_JSON = "run.json";

/** `run.json`. */
export interface RunRecord {
  run_format: number;
  run_id: string;
  /** The npm script that started it: `play:full`, `play:scene` or `play:exit`. */
  command: string;
  profile: { name: string; sha256: string } | null;
  /** Every resolved setting, with where its value came from. */
  settings: Settings["provenance"];
  build: {
    /** The table's commit, and whether the checkout had changes to tracked files: such a run isn't eligible for acceptance. */
    table_commit: string;
    dirty: boolean;
    /** From the engine's own `hello`, so they name what actually ran. */
    engine_rev: string;
    contract: string;
    schema_sha256: string;
    node: string;
    os: string;
  };
  seed: number;
  /** Who played whom: the human's character (null for a table with no human) and the AI players'. */
  seats: { human: Handle | null; ai: Handle[] };
  /** The scenes the run set out to play, in order. */
  plan: string[];
  /** The pack's whole adventure, in order: a run whose plan is less can't count for acceptance. */
  adventure: string[];
  /** The stop after this many minutes from the first scene's load; 0 for none. */
  time_limit_min: number;
  /** Each scene played, with the pack's time target. */
  scenes: Array<SceneTime & { target_minutes: number | null }>;
  started_at: string;
  ended_at: string | null;
  /** Why the run ended, as the table said it. */
  ended: string | null;
  /** Which stop ended it early, or null when it ended in play. */
  stop: StopKind | null;
  /** The saved party the run played and saved (API-45), with its hash in and out; absent without --roster. */
  roster?: RosterRecord;
  /** A living-world run (M9): its first game day and its last, on the world clock (a next contract starts on the saved day, M11); absent for scenes in order. The verdict checks the Milestone 9 exit on it (AGT-81). */
  campaign?: { start_day: number; day_limit: number | null };
  /**
   * A card bench run (AGT-123): the card, the pack it was benched in, from the repo's root when it
   * is in the repo (`settings.pack` is the run's temporary copy of it, gone when the run ends), the
   * copy's cut route, the lines file, the lines it marks left out, and how many of its lines the
   * bench runs before this one typed (AGT-124). Absent for every other command.
   */
  bench?: { card: string; pack: string; route: string[]; lines_file: string | null; left_out: string[]; lines_before?: number; /** The fight a settled card started was played (AGT-131). */ fight?: boolean; /** Company entries put at the wagon (AGT-131). */ rides?: string[] };
}

/** The checkout a run comes from: its commit, and whether tracked files had changes. */
export function checkout(): { table_commit: string; dirty: boolean } {
  const git = (...args: string[]) => spawnSync("git", args, { cwd: REPO, encoding: "utf8" });
  const head = git("rev-parse", "HEAD");
  const status = git("status", "--porcelain", "--untracked-files=no");
  return { table_commit: head.status === 0 ? head.stdout.trim() : "unknown", dirty: status.status !== 0 || status.stdout.trim() !== "" };
}

export function writeRunRecord(runDir: string, record: RunRecord): void {
  writeFileSync(path.join(runDir, RUN_JSON), JSON.stringify(record, null, 2) + "\n");
}

export function readRunRecord(runDir: string): RunRecord {
  return JSON.parse(readFileSync(path.join(runDir, RUN_JSON), "utf8")) as RunRecord;
}

/**
 * The pack a run played, as its run.json recorded it, when that path is on this machine; a run from
 * the Mac read in a thread has a path only the Mac has, and the repo's own pack stands in for it.
 * A card bench run played a temporary copy cut to its card, gone when the command ended: the same
 * cut is made again from the pack it was cut from, in a temporary folder kept for that run, since
 * the engine log replays only against the cut decks (AGT-150 bench, 2026-12-03).
 */
export function packOfRun(dir: string): string {
  let recorded: string | undefined;
  let bench: RunRecord["bench"];
  try {
    const record = readRunRecord(dir);
    recorded = record.settings.pack?.value as string | undefined;
    bench = record.bench;
  } catch {
    recorded = undefined;
  }
  if (recorded && existsSync(recorded)) return recorded;
  const cutFrom = bench === undefined ? undefined : path.resolve(REPO, bench.pack);
  if (!bench || !cutFrom || !existsSync(cutFrom)) return path.join(REPO, "scenarios/the_silent_mill");
  const root = path.join(tmpdir(), "card-bench-replay", path.basename(path.resolve(dir)));
  const again = path.join(root, path.basename(cutFrom));
  if (existsSync(again)) return again;
  try {
    return benchPack(cutFrom, bench.card, root, bench.rides ?? []).dir;
  } catch {
    // The card is gone from the pack since the run: the whole pack stands in, as before.
    return cutFrom;
  }
}

/** A run's Langfuse tags (AGT-16), as run.json recorded them: profile, pack and roster; none without a run.json. */
export function tagsOfRun(dir: string): string[] {
  try {
    const record = readRunRecord(dir);
    const pack = record.settings.pack?.value as string | undefined;
    return [record.profile?.name ?? "no-profile", ...(pack ? [path.basename(path.resolve(pack))] : []), ...(record.roster ? [`roster:${record.roster.name}`] : [])];
  } catch {
    return [];
  }
}
