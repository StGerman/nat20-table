// The Rust table guards text as the TS table does (CON-53): `cargo run -p xtask -- guards` runs
// `nat20_table::guards`, and this test holds every refusal against `guards.ts` word for word. The
// guards keep a game statistic's number, a roll's modifiers, DM-only ids and Latin letters in a
// Russian run from reaching the other seats (Rule 3), so they must refuse the same lines with the
// same reason. The texts are every string `guards.test.ts` tries, the packs' own prose and
// strings, and lines built from each statistic's name beside numbers in digits and words, signs,
// dice and citations, at every reach and across clause ends, in both languages; each runs through
// both guards of every pack, in English and in Russian. `$NAT20_XTASK` names a built xtask;
// otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { REPO } from "../src/paths.ts";
import { hasNumber, narrationGuard, packIds, speechGuard } from "../src/table/guards.ts";

type Call = { fn: string; args: Record<string, unknown> };

/**
 * A pack built to reach what the real packs don't: an id with a digit and no `_`, a flag under a
 * consequence of another kind, a spawn's own flag and `unless`, an empty surprise flag, a stat
 * block id, and an id both hidden and shown.
 */
function plantedPack(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "guards-pack-"));
  mkdirSync(path.join(dir, "scenes"));
  const scene = {
    id: "p1_yard",
    anchors: [{ id: "well2" }, { id: "gate" }],
    creatures: [{ handle: "wolf2", monster: "srd:wolf" }, { handle: "brute_1", monster: "srd.monsters.ogre_1" }],
    checks: [{ id: "spot2", on_success: [{ kind: "flag", flag: "saw2" }, { kind: "item", flag: "loot_3" }], on_failure: [{ kind: "flag", flag: "" }, { kind: "flag" }] }],
    hazards: [{ id: "pit_trap", on_failure: [{ kind: "flag", flag: "fell_in" }] }],
    encounters: [{ id: "fight3", surprise: { when_flag: "saw2" } }, { id: "plain", surprise: { when_flag: "" } }, { id: "p1_yard" }],
    spawns: [{ id: "late4", when: { kind: "flag", flag: "door9", unless: "calm_5" }, creatures: [{ handle: "rat_7", monster: "giantrat9" }] }, { id: "early5", when: { kind: "round", flag: "never_6", unless: "" } }, { id: "odd6", when: { unless: "calm_6" }, creatures: null }],
  };
  writeFileSync(path.join(dir, "scenes", "p1.json"), JSON.stringify(scene));
  writeFileSync(path.join(dir, "scenes", "p2.json"), JSON.stringify({ id: "p2_lane", anchors: null, creatures: null, checks: [{ id: "p2_check", on_success: null, on_failure: [{ flag: "no_kind_1" }] }], hazards: null, encounters: null, spawns: null }));
  writeFileSync(path.join(dir, "scenes", "notes.md"), "not read");
  writeFileSync(path.join(dir, "adventure.json"), JSON.stringify({ stat_blocks: [{ id: "boss8", monster: "srd:goblin_boss" }, { id: "wolf2", monster: "a.b:c9" }] }));
  return dir;
}

const PLANTED = plantedPack();
after(() => rmSync(PLANTED, { recursive: true, force: true }));
const PACKS = ["scenarios/the_silent_mill", "scenarios/fair_in_wend", "scenarios/the_way_back", PLANTED];
const KNOWN = Array.from({ length: 40 }, (_, i) => `r${i + 1}`);

/** Every plain string literal of `guards.test.ts`: the lines the guards were written against. */
function testStrings(): string[] {
  const source = readFileSync(path.join(REPO, "game/test/guards.test.ts"), "utf8");
  const out: string[] = [];
  for (const m of source.matchAll(/"((?:[^"\\\n]|\\.)*)"/g)) {
    try {
      out.push(JSON.parse(`"${m[1]}"`) as string);
    } catch {
      // Not a JSON string.
    }
  }
  return out;
}

/** The packs' own text: every string in their JSON and every line of their prose. */
function packStrings(): string[] {
  const out = new Set<string>();
  const walk = (o: unknown): void => {
    if (typeof o === "string") {
      if (o.length > 3) out.add(o);
    } else if (Array.isArray(o)) o.forEach(walk);
    else if (o && typeof o === "object") Object.values(o).forEach(walk);
  };
  const visit = (dir: string): void => {
    for (const name of readdirSync(dir).sort()) {
      const file = path.join(dir, name);
      if (statSync(file).isDirectory()) visit(file);
      else if (name.endsWith(".json")) walk(JSON.parse(readFileSync(file, "utf8")));
      else if (name.endsWith(".md")) for (const line of readFileSync(file, "utf8").split("\n")) if (line.trim().length > 3) out.add(line);
    }
  };
  for (const pack of PACKS) visit(path.resolve(REPO, pack));
  return [...out];
}

const TERMS = [
  "AC", "ac", "ACs", "Ac", "armor class", "Armour Class", "ARMOR CLASS", "DC", "dcs", "difficulty class", "hit points", "Hit Point", "HP", "hps", "health", "Health",
  "saving throw bonus", "save bonus", "save bonuses", "attack bonus", "challenge rating", "CR", "CRs", "cr", "bonus", "bonuses", "Bonus", "to hit", "to-hit", "To Hit",
  "класс доспеха", "Класс Брони", "КД", "кд", "СЛ", "сл", "класс сложности", "хит", "хита", "хитами", "хитах", "хитрый", "хит-поинтов", "хитпоинт", "очков здоровья", "очки жизни",
  "здоровье", "Здоровья", "ОЗ", "оз", "бонус к атаке", "бонусы спасбросков", "показатель опасности", "уровень опасности", "бонусом", "Бонус", "к попаданию", "К попаданию",
  "XAC", "ACx", "hp3", "AC15", "kAC", "AC_1", "ſave bonus", "Kill", "dcX", "1DC", "ДКД", "КДа", "aCR", "xCR", "CRx", "ACſ", "hit pointſ", "bonuſ", "DCſ",
];
const NUMBERS = [
  "15", "fifteen", "Fifteen", "twenty-two", "one", "One", "+4", "−1", "-2", "+", "d20", "2d6", "D8", "к20", "r12", "7/10", "пятнадцать", "три", "двухсот", "одной", "сорок", "сорока",
  "(+4)", "15,", "one-eyed", "no-one", "twenty-", "тысячи", "сто", "двадцатью", "пятистах", "три‑пять", "seven‑", "ſeven", "Kill", "٣", "²", "x2",
];
const LEADS = ["no", "which", "the", "This", "every", "any", "brave", ""];

function builtLines(): string[] {
  const out: string[] = [];
  for (const [t, term] of TERMS.entries()) {
    for (const [n, num] of NUMBERS.entries()) {
      const lead = LEADS[(t + n) % LEADS.length]!;
      out.push(`${term} ${num}`, `${num} ${term}`, `${lead} ${num} ${term}`);
      if ((t + n) % 3 === 0) out.push(`The ${term} of the goblin standing by the door near the old well is ${num}.`, `${term}: ${num}`, `${term} — ${num}`, `Keep your ${term} up, ${num} more goblins come!`);
      if ((t + n) % 4 === 0) out.push(`${num}${term}`, `${term}${num}`, `(${term} ${num})`, `a ${term}; ${num}`, `один два три четыре пять шесть семь восемь девять десять одиннадцать ${term} ${num}`);
      if ((t + n) % 5 === 0) out.push(`${num} a b c d e f g h i j ${term}`, `${term} a b c d e f g h i ${num}`, `${lead} one ${term}`, `${term}\n${num}`, `«${term}» ${num}!`);
    }
  }
  return out;
}

const ROLLS = [
  "1d20 (14) +5 = 19", "14 + 5 = 19", "19 (14 + 5)", "1d20+5", "(3-4 days)", "(3–4 дня)", "19 (14 - 1)", "[r7]+5 and hits", "[r3] – 1, a miss", "[r3] + 2 more wolves come", "[r3] - 1\nnext",
  "[r3] − 2", "к20+3", "[r3] + 2", "[r3] +2)", "[r3] + 2 x", "[r3] + 2\rx", "[r3] + 2 —", "(14 − 2)", ") - 3 = 4", "2d6 − 1", "Д6+1", "[r1] then [r999]", "[r41] cited", "[r0]", "[r12][r13]",
  "x[r2]+1", "[r2] +1+1", "  1d4 + 1  ", "14 + 5 = 19", "14 +\u00855 = 19", "[r1] + 3 .", "[r1]+\u00851", "14 + ٥ = ١٩", "[r٣] cited", "1d٢٠+5", "AC 1\u00855", "AC 1\uFEFF5", "\uFEFFAC 15", "ab\u2160cж идёт",
];
const SCRIPTS = [
  "Смотритель Бранnок поднимает руку.", "Torva идёт к старосте.", "идёт first", "goblin_1 — бей его!", "SPEAK", "OK, Брен.", "Brannock raises a hand.", "ⅠⅡ идёт", "Ⅰab идёт", "aⅠ идёт", "ab_ идёт", "x:y идёт",
  "abc1 идёт", "Брен say", "Брен sayЖ", "Ꭺb идёт", "ǅx идёт", "Брен́x", "a҃b", "Ваша Ab", "odda_vell", "reeve_insight", "goblin_1", "bren", "Bren", "yard_fight", "s3_mill_yard и всё", "check:reeve_insight",
  "flag_set", ":goblin_1:", "BOTH ACT", "PASS", "abⅠcж идёт", "abⅠc5 идёт", "abⅠc_ идёт", "Бран[r1]nок", "Бран[r99]nок", "wolf2 и saw2", "boss8 идёт", "c9 тут", "speak", "ok", "", " ", "x", "Тихо.", "Ab", "aB c", "ſſ идёт", "Ǆa идёт", "ª идёт", "ªb идёт",
];

function texts(): string[] {
  return [...new Set([...testStrings(), ...ROLLS, ...SCRIPTS, ...builtLines(), ...packStrings()])];
}

function calls(): Call[] {
  const list = texts();
  const out: Call[] = [];
  for (const pack of PACKS) out.push({ fn: "packIds", args: { pack } });
  out.push({ fn: "hasNumber", args: { texts: list } });
  for (const [i, pack] of PACKS.entries()) {
    // Every text through the Mill's guards; a third of them through each other pack's.
    const these = i === 0 ? list : list.filter((_, k) => k % 3 === i % 3);
    for (const language of ["en", "ru"]) {
      out.push({ fn: "narrationGuard", args: { pack, language, known: KNOWN, texts: these } });
      out.push({ fn: "speechGuard", args: { pack, language, texts: these } });
    }
  }
  return out;
}

/** The TS result of a call, as JSON carries it. */
function ts(call: Call): unknown {
  const a = call.args as { pack?: string; language?: "en" | "ru"; known?: string[]; texts?: string[] };
  const ids = () => packIds(path.resolve(REPO, a.pack!));
  switch (call.fn) {
    case "packIds": {
      const { dmOnly, shown } = ids();
      return { dmOnly: [...dmOnly].sort(), shown: [...shown].sort() };
    }
    case "hasNumber":
      return a.texts!.map(hasNumber);
    case "narrationGuard": {
      const known = new Set(a.known);
      const guard = narrationGuard({ ids: ids(), knownRoll: (id) => known.has(id), language: a.language });
      return a.texts!.map((t) => guard(t) ?? null);
    }
    case "speechGuard": {
      const { shown, dmOnly } = ids();
      const guard = speechGuard({ shown, language: a.language, dmOnly });
      return a.texts!.map((t) => guard(t) ?? null);
    }
  }
  throw new Error(`no TS guard ${call.fn}`);
}

function rust(list: Call[]): unknown[] {
  const input = JSON.stringify(list);
  const xtask = process.env.NAT20_XTASK;
  const run = xtask
    ? spawnSync(xtask, ["guards"], { cwd: REPO, input, encoding: "utf8", maxBuffer: 1 << 28 })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", "guards"], { cwd: REPO, input, encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout) as unknown[];
}

test("the Rust table's guards refuse what the TS guards refuse, with the same reason", () => {
  const list = calls();
  const expected = list.map(ts);
  const actual = rust(list);
  assert.equal(actual.length, list.length);
  const differ: Array<{ fn: string; text?: string; rust: unknown; ts: unknown }> = [];
  for (const [i, call] of list.entries()) {
    const want = expected[i];
    const got = actual[i];
    if (Array.isArray(want) && Array.isArray(got) && Array.isArray(call.args.texts)) {
      const texts = call.args.texts as string[];
      for (const [k, w] of want.entries()) if (JSON.stringify(got[k]) !== JSON.stringify(w)) differ.push({ fn: `${call.fn} ${String(call.args.pack)} ${String(call.args.language)}`, text: texts[k], rust: got[k], ts: w });
    } else if (JSON.stringify(got) !== JSON.stringify(want)) differ.push({ fn: call.fn, rust: got, ts: want });
  }
  // Each guard refuses for every reason it has, so the texts reach every branch.
  const reasons = new Set((expected.flat() as unknown[]).filter((r): r is string => typeof r === "string").map((r) => r.replace(/\(.*\)/s, "()").replace(/\[r\d+\]/, "[r]").replace(/names \S+,/, "names X,")));
  assert.equal(reasons.size, 7, [...reasons].join("\n"));
  assert.deepEqual(differ.slice(0, 5), [], `${differ.length} texts differ`);
});
