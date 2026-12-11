// The Rust table says the seat's words as the TS table does (CON-53): `cargo run -p xtask --
// words` writes each line `nat20_table::words` makes for a list of calls, and this test holds
// every one against `words.ts` in both languages: each word of `SEAT_WORDS`, `UI_WORDS` (but the
// frozen page's own) and its panel, every value of each enum a line is keyed by (from the engine's
// schema), and each function with the arguments that reach its branches. A key with no sample here
// fails the test, so a new line can't skip it. `$NAT20_XTASK` names a built xtask; otherwise cargo
// builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { LANGUAGES } from "../src/agents/language.ts";
import { REPO } from "../src/paths.ts";
import { plural } from "../src/table/plural.ts";
import { CLOSED_WORDS, CONDITION_NAMES_RU, refusedLine, refusedRu, SEAT_WORDS, SKILLS_RU, UI_WORDS } from "../src/table/words.ts";
import { titled } from "../src/view.ts";
import type { StopKind } from "../src/table/types.ts";

/** Each enum's values as the engine's schema lists them. */
const schema = JSON.parse(readFileSync(path.join(REPO, "generated/nat20-api.schema.json"), "utf8")) as { $defs: Record<string, { oneOf?: Array<{ const?: string }>; enum?: string[] }> };
const values = (name: string): string[] => {
  const def = schema.$defs[name];
  const list = def?.enum ?? def?.oneOf?.map((v) => v.const).filter((v): v is string => v !== undefined) ?? [];
  assert.ok(list.length > 0, `the schema lists ${name}`);
  return list;
};
const ENUMS = {
  Side: values("Side"),
  Skill: values("Skill"),
  Condition: values("Condition"),
  HealthBand: values("HealthBand"),
  LifeState: values("LifeState"),
  RejectReason: values("RejectReason"),
  ErrorCode: values("ErrorCode"),
};
/** Every way a run stops: a `Record` over `StopKind`, so a new kind fails `tsc` until it is here. */
const STOP_KINDS: Record<StopKind, true> = { time_limit: true, stalled: true, usage_limit: true, login: true, offline: true, operator: true, crash: true };
const STOPS = Object.keys(STOP_KINDS);
const COUNTS = [0, 1, 2, 3, 5, 11, 12, 14, 21, 22, 25, 101, 111, 112, -1, -2];

/** Arguments for each function, by key: enough to reach every branch. */
const SAMPLES: Record<string, unknown[][]> = {
  ownMoveChoice: ENUMS.Skill.flatMap((skill) => [[true, "Ильза", "лезу «на» \"стену\"", skill], [false, "Ilsa", "climb", skill]]),
  stillWaits: COUNTS.map((n) => [n]),
  ownMoveFell: [[true], [false]],
  feet: COUNTS.map((n) => [n]),
  nextTo: [["Torva"]],
  toPlace: [["the mill door"]],
  stopsShort: COUNTS.map((n) => [n]),
  move: [["to the door", "30 ft"], ["Идти: дверь", "30 футов"]],
  dashMove: [["Идти: дверь", "60 футов"], ["Подойти: Ёж", "x"], ["", ""], ["to the door", "60 ft"]],
  aimAt: [["Burning Hands", "the yard", "goblin_1, wolf"]],
  takeRoad: COUNTS.map((n) => ["Вендфорд", n]),
  takeRoadFast: COUNTS.map((n) => ["Highsteads", n]),
  unexplored: COUNTS.map((n) => [n]),
  unexploredFast: COUNTS.map((n) => [n]),
  pushOn: [["Saltmouth"], [undefined]],
  recommended: [["Second Wind, Action Surge"]],
  passedOver: [["s2", "s3"]],
  lastTurn: [["Saltmouth"]],
  contractDone: [["Солтмут"]],
  earned: [["20 GP", 300], [undefined, 300], ["20 GP", undefined], ["20 GP", 0], ["", 300], [undefined, undefined]],
  moreXp: [[150]],
  levelTitle: [[3, "Fighting Style", 2], [3, "Feat", undefined], [2, "x", 0]],
  levelUpLine: [[3]],
  pickRange: COUNTS.map((n) => [n]),
  noSuchOnList: [[7]],
  movedShort: [[15, "goblin_1", true], [15, "", false], [1, "wolf", false], [22, "", true]],
  noSuchReactionText: [1, 2, 3, 5].flatMap((count) => [[9, count]]),
  acceptSurrender: [["goblin_1, goblin_2"]],
  pickOrEnter: COUNTS.map((n) => [n]),
  ended: [
    ...STOPS.map((stop) => ["The run stopped", stop]),
    ["usage limit; resets at 2026-12-11T09:30:00.000Z", "usage_limit"],
    ["resets at 2026-12-11T23:59Z", "usage_limit"],
    ["the escort contract is done", undefined],
    ["the adventure is over", undefined],
    ["the day limit came", undefined],
    ["the run stops before s3", undefined],
    ["something else", undefined],
  ],
  speechTo: [[undefined], ["Torva"]],
  minutes: COUNTS.map((n) => [n]),
  noCommand: [["foo", "/options /sheet"]],
  wait: [[undefined, undefined], ["Torva is thinking", undefined], [undefined, 0], ["Torva", 1], ["Torva", 12]],
  thinking: [["Torva"]],
  stoppingFor: [["the 30-minute time limit"]],
  timeLimit: COUNTS.map((n) => [n]),
  round: [[2]],
  turnOf: [["Torva"]],
  upIn: [[2]],
  next: [["Torva, Ilsa"]],
  more: [[3]],
  fallen: [["goblin_1"]],
  hp: [[7, 12]],
  temp: [[3]],
  concentrating: [["Bless"]],
  feetPanel: [[5], [30], [120], [-5]],
  left: [[2]],
  movementLeft: [[15, 30], [1, 30], [22, 30]],
  slot: [[1]],
};

/** The enum each record-shaped word is keyed by. */
const KEYED: Record<string, string[]> = { side: ENUMS.Side, sides: ENUMS.Side, health: ENUMS.HealthBand, condition: ENUMS.Condition, life: ENUMS.LifeState, commandHelp: Object.keys(UI_WORDS.en.commandHelp) };

interface Call {
  lang: string;
  of: "seat" | "ui" | "panel" | "line";
  name: string;
  args: unknown[];
}

/** Every call of one word: a value as it is, a function with each sample, a record by each key. */
function callsOf(lang: string, of: Call["of"], name: string, word: unknown, sample = name): Array<[Call, string]> {
  if (typeof word === "string") return [[{ lang, of, name, args: [] }, word]];
  if (typeof word === "function" && name in KEYED) return KEYED[name]!.map((key) => [{ lang, of, name, args: [key] }, (word as (k: string) => string)(key)]);
  if (typeof word === "function") {
    const samples = SAMPLES[sample];
    assert.ok(samples, `a sample for ${of}.${name}`);
    return samples.map((args) => [{ lang, of, name, args: args.map((a) => a ?? null) }, (word as (...a: unknown[]) => string)(...args)]);
  }
  const keys = KEYED[name];
  assert.ok(keys, `the keys of ${of}.${name}`);
  return keys.map((key) => [{ lang, of, name, args: [key] }, (word as Record<string, string>)[key]!]);
}

function allCalls(): Array<[Call, string]> {
  const calls: Array<[Call, string]> = [];
  for (const lang of LANGUAGES) {
    for (const [name, word] of Object.entries(SEAT_WORDS[lang])) calls.push(...callsOf(lang, "seat", name, word));
    for (const [name, word] of Object.entries(UI_WORDS[lang])) {
      // The frozen page's own labels stay in TS (design §5.5).
      if (name === "page" || name === "helpText") continue;
      if (name === "panel") continue;
      calls.push(...callsOf(lang, "ui", name, word));
    }
    for (const [name, word] of Object.entries(UI_WORDS[lang].panel)) calls.push(...callsOf(lang, "panel", name, word, name === "feet" ? "feetPanel" : name));
    for (const reason of ENUMS.RejectReason) calls.push([{ lang, of: "line", name: "refusedLine", args: [reason] }, refusedLine(lang, reason as never)]);
    calls.push([{ lang, of: "line", name: "usedUp", args: [] }, CLOSED_WORDS.usedUp[lang]], [{ lang, of: "line", name: "tooFar", args: [] }, CLOSED_WORDS.tooFar[lang]]);
  }
  const line = (name: string, args: unknown[], want: string): [Call, string] => [{ lang: "en", of: "line", name, args }, want];
  for (const reason of ENUMS.RejectReason) for (const code of [null, "rejected"]) calls.push(line("refusedRu", [code, reason], refusedRu((code ?? undefined) as never, reason as never)));
  for (const code of ENUMS.ErrorCode) calls.push(line("refusedRu", [code, null], refusedRu(code as never, undefined)));
  calls.push(line("refusedRu", [null, null], refusedRu(undefined, undefined)));
  for (const skill of ENUMS.Skill) calls.push(line("skillRu", [skill], SKILLS_RU[skill as keyof typeof SKILLS_RU]));
  for (const condition of ENUMS.Condition) calls.push(line("conditionRu", [condition], CONDITION_NAMES_RU[condition as keyof typeof CONDITION_NAMES_RU]));
  for (const n of COUNTS) calls.push(line("plural", [n, "день", "дня", "дней"], plural(n, "день", "дня", "дней")));
  for (const id of ["animal_handling", "potion_of_healing", "of_mice", "a.b__c", "", "ёж_of_x"]) calls.push(line("titled", [id], titled(id)));
  return calls;
}

test("the Rust table says every seat word as the TS table does", () => {
  // The reset time is said in this computer's zone: the one this process reads it in.
  const env = { ...process.env, TZ: Intl.DateTimeFormat().resolvedOptions().timeZone };
  const calls = allCalls();
  const input = JSON.stringify(calls.map(([call]) => call));
  const binary = process.env.NAT20_XTASK;
  const run = binary
    ? spawnSync(binary, ["words"], { cwd: REPO, encoding: "utf8", input, env })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", "words"], { cwd: REPO, encoding: "utf8", input, env });
  assert.equal(run.status, 0, `xtask words failed: ${run.error?.message ?? run.stderr}`);
  const rust = JSON.parse(run.stdout) as string[];
  assert.equal(rust.length, calls.length);
  calls.forEach(([call, want], i) => assert.equal(rust[i], want, JSON.stringify(call)));
});
