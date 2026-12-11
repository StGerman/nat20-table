// The Rust table writes the text views as the TS table does (CON-53): `cargo run -p xtask -- views`
// writes each with `nat20_table::view` and `nat20_table::seat_views`, and this test holds every one
// against `view.ts` and `seat-views.ts`. An agent reads these lines in every request, so they must
// match to the character (design §7.2). The inputs are the engine's own answers from every
// conformance fixture (every state in both views, every sheet, every `legal_actions` listing, every
// world), each world also turned to reach the map's other branches (on the road, a trip cut short,
// a contract done, roads with no reach) and each sheet to reach the sheet's. `$NAT20_XTASK` names a
// built xtask; otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import type { Event, OfferedCard, Sheet, State, WorldDm, WorldPlayer } from "@nat20-table/engine-client";
import { REPO } from "../src/paths.ts";
import { SeatNames } from "../src/table/seat-lines.ts";
import { mapLinesRu, sheetRu, stateRu } from "../src/table/seat-views.ts";
import { caravanAt, customsTag, dayLine, dmWorldLines, formatDmState, formatOptions, formatSheet, formatState, mapLines, noDeaths, offeredLine, reactingTo, tellable, type LegalActionsResult } from "../src/view.ts";

type Call = { fn: string; args: Record<string, unknown> };

/** What the fixtures carry, file by file. */
function fixtures() {
  const dir = path.join(REPO, "contract/fixtures");
  return readdirSync(dir)
    .sort()
    .map((file) => {
      const found = { events: [] as Event[], states: [] as State[], sheets: [] as Sheet[], listings: [] as LegalActionsResult[], summaries: [] as string[] };
      const walk = (o: unknown): void => {
        if (Array.isArray(o)) return o.forEach(walk);
        if (!o || typeof o !== "object") return;
        const r = o as Record<string, unknown>;
        if ("seq" in r && "visibility" in r && "kind" in r) found.events.push(r as unknown as Event);
        if ((r.view === "player" || r.view === "dm") && "mode" in r) found.states.push(r as unknown as State);
        if ("proficiency_bonus" in r && "death_saves" in r) found.sheets.push(r as unknown as Sheet);
        if (r.cmd === "legal_actions" && "options" in r) found.listings.push(r as unknown as LegalActionsResult);
        if (typeof r.summary === "string" && "event_seq" in r) found.summaries.push(r.summary);
        Object.values(r).forEach(walk);
      };
      for (const line of readFileSync(path.join(dir, file), "utf8").split("\n")) {
        if (!line.trim()) continue;
        try {
          walk(JSON.parse(line));
        } catch {
          // A fixture's comment line.
        }
      }
      return found;
    });
}

const copy = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

/** A player world turned to reach the map's other branches. */
function worldTurns(world: WorldPlayer): WorldPlayer[] {
  const out = [world];
  const road = world.roads[0];
  if (road) out.push({ ...copy(world), at: { kind: "on_road", road: road.id, came_from: road.from, miles_left: 3 } });
  if (road) out.push({ ...copy(world), at: { kind: "on_road", road: road.id, came_from: road.to, miles_left: 1 } });
  out.push({ ...copy(world), at: { kind: "on_road", road: "no_such_road", came_from: "x", miles_left: 2 } });
  if (world.trip) {
    out.push({ ...copy(world), trip: { ...copy(world.trip), complete: !world.trip.complete } });
    const legs = world.trip.legs.map((l, i) => ({ ...l, nights: i, minutes: [10, 45, 89, 91, 150, 600][i % 6]!, arrives: { ...l.arrives, day: world.clock.day + i } }));
    out.push({ ...copy(world), trip: { legs, complete: true } });
    out.push({ ...copy(world), trip: { legs: [], complete: false } });
  }
  if (world.escort) out.push({ ...copy(world), escort: { ...copy(world.escort), done: !world.escort.done } });
  out.push({
    ...copy(world),
    roads: world.roads.map((r, i) => (i % 2 ? { ...r, reach: null } : r)) as WorldPlayer["roads"],
    places: world.places.map((p, i) => ({ ...p, market: i % 2 === 0, ...(i % 3 === 0 ? { inn_cp: 0 } : {}) })),
    npcs: [{ id: "tam", name: "Tam", names: [], alive: false, place: world.places[0]?.id ?? "x" }, { id: "osric", name: "Osric", names: [], alive: true }] as WorldPlayer["npcs"],
  });
  return out;
}

/** A sheet turned to reach the sheet's other branches. */
function sheetTurns(sheet: Sheet): Sheet[] {
  return [
    sheet,
    {
      ...copy(sheet),
      level: 0,
      class: "srd.fighter",
      subclass: "champion",
      species: "Human",
      temp_hp: 4,
      life_state: "unconscious",
      death_saves: { successes: 1, failures: 2 },
      conditions: ["prone", "poisoned"],
      exhaustion: 2,
      concentration: { spell: "bless" },
      effects: [{ id: "bless", name: "Bless", source: "maren" }],
      xp: { points: 300, next_level: 900, can_level_up: false },
      purse: { coins: { cp: 3, sp: 0, ep: 1, gp: 12, pp: 1 }, total_cp: 1253 },
      equipment: [...sheet.equipment, { id: "rope", name: "Rope", quantity: 2, equipped: false }],
      resources: [{ id: "second_wind", name: "Second Wind", remaining: 1, max: 2, recharge: "short_rest", short_rest_regain: 1 }, { id: "x", name: "X", remaining: 0, max: 1, recharge: "never" }],
    } as Sheet,
    { ...copy(sheet), xp: { points: 900, can_level_up: true }, class: undefined, subclass: "", species: "goblin", purse: { coins: { cp: 0, sp: 0, ep: 0, gp: 0, pp: 0 }, total_cp: 0 }, life_state: "stable" } as Sheet,
  ];
}

const NAMES = {
  ru: { bren: "Брен", ilsa: "Ильза", maren: "Марен", wendmouth: "Солтмут", "anchor:mill_door": "дверь мельницы" },
  party: [{ handle: "bren", names: ["Bren", "Брен"] }, { handle: "maren", names: ["Марен"] }],
  npcs: [{ id: "old_tam", names: ["Tam"] }],
  standing: ["goblin_1", "goblin_2", "wolf_1", "giant_rat_3"],
  learn: [["goblin_boss_1", "Вожак"]] as Array<[string, string]>,
};

function seatNames(): SeatNames {
  const n = new SeatNames("ru", new Map(Object.entries(NAMES.ru)), { lines: new Map(), party: NAMES.party, npcs: NAMES.npcs });
  n.seeing(NAMES.standing);
  for (const [h, name] of NAMES.learn) n.learn(h, name);
  return n;
}

function calls(): Call[] {
  const out: Call[] = [];
  for (const file of fixtures()) {
    let described: string[] = [];
    for (const result of file.listings) {
      out.push({ fn: "formatOptions", args: { result } });
      out.push({ fn: "formatOptions", args: { result, described } });
      const set = new Set(described);
      formatOptions(result, set);
      described = [...set];
    }
    for (const state of file.states.slice(0, 30)) {
      out.push({ fn: "formatState", args: { state } }, { fn: "formatDmState", args: { state } }, { fn: "stateRu", args: { state, names: NAMES } });
      if (state.view === "dm" && state.world) {
        out.push({ fn: "dmWorldLines", args: { world: state.world } });
        for (const [i, card] of (state.world.offered ?? []).entries()) out.push({ fn: "offeredLine", args: { card, n: i + 1 } }, { fn: "offeredLine", args: { card: { ...card, note: "", reads: [] }, n: 0 } }, { fn: "offeredLine", args: { card: { ...card, note: "Mind the toll.", reads: [{ deed: "word_kept", by: ["bren"], day: 2, contract: 1, saw: [] }, { deed: "debt_paid", by: [], day: 3, contract: 2, saw: ["tam"] }] }, n: 2 } });
      }
      if (state.view === "player" && state.world) {
        for (const world of worldTurns(state.world)) {
          out.push({ fn: "dayLine", args: { world } }, { fn: "caravanAt", args: { world } });
          for (const form of [undefined, "wide", "pane"]) out.push({ fn: "mapLines", args: { world, form } }, { fn: "mapLinesRu", args: { world, names: NAMES, form } });
          out.push({ fn: "formatState", args: { state: { ...state, world } } }, { fn: "stateRu", args: { state: { ...state, world }, names: NAMES } });
        }
      }
    }
    for (const sheet of file.sheets.slice(0, 10)) {
      for (const s of sheetTurns(sheet)) out.push({ fn: "formatSheet", args: { sheet: s } }, { fn: "sheetRu", args: { sheet: s, names: NAMES } });
    }
    for (const summary of file.summaries) out.push({ fn: "reactingTo", args: { summary } });
    const batches: Event[][] = [];
    for (let at = 0; at < file.events.length; at += 13) batches.push(file.events.slice(at, at + 13));
    out.push({ fn: "tellable", args: { batches } }, { fn: "tellable", args: { batches: [...batches].reverse() } });
  }
  for (const summary of ["bren may react to torva.", "x\nbren may react to goblin-1.\ny", "may react to Torva_2.\r", "may react to торва.", "may react to a.b.", "nothing"]) out.push({ fn: "reactingTo", args: { summary } });
  for (const [keeps, breaks] of [[undefined, undefined], [[], []], [["word_kept"], undefined], [["a", "b"], ["debt_paid"]]]) out.push({ fn: "customsTag", args: { keeps, breaks } });
  return out;
}

/** The TS result of a call, as JSON carries it. */
function ts(call: Call): unknown {
  const a = call.args as Record<string, never>;
  const names = () => seatNames();
  const result = (() => {
    switch (call.fn) {
      case "formatOptions": {
        if (a.described === undefined) return { described: null, text: formatOptions(a.result) };
        const set = new Set<string>(a.described);
        const text = formatOptions(a.result, set);
        return { described: [...set].sort(), text };
      }
      case "formatState":
        return formatState(a.state);
      case "formatDmState":
        return formatDmState(a.state);
      case "formatSheet":
        return formatSheet(a.sheet);
      case "dmWorldLines":
        return dmWorldLines(a.world as WorldDm);
      case "dayLine":
        return dayLine(a.world);
      case "caravanAt":
        return caravanAt(a.world);
      case "mapLines":
        return mapLines(a.world, a.form);
      case "reactingTo":
        return reactingTo(a.summary);
      case "tellable": {
        const deaths = noDeaths();
        return (a.batches as Event[][]).map((b) => tellable(b, deaths).map((e) => e.seq));
      }
      case "customsTag":
        return customsTag({ ...(a.keeps ? { keeps: a.keeps } : {}), ...(a.breaks ? { breaks: a.breaks } : {}) });
      case "offeredLine":
        return offeredLine(a.card as OfferedCard, a.n);
      case "sheetRu":
        return sheetRu(a.sheet, names());
      case "stateRu":
        return stateRu(a.state, names());
      case "mapLinesRu":
        return mapLinesRu(a.world, names(), a.form);
    }
    throw new Error(`no TS view ${call.fn}`);
  })();
  return JSON.parse(JSON.stringify(result ?? null));
}

function rust(list: Call[]): unknown[] {
  const input = JSON.stringify(list);
  const xtask = process.env.NAT20_XTASK;
  const run = xtask
    ? spawnSync(xtask, ["views"], { input, encoding: "utf8", maxBuffer: 1 << 28 })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", "views"], { cwd: REPO, input, encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout) as unknown[];
}

test("the Rust table's text views are the TS views to the character", () => {
  const list = calls();
  const reached = new Set(list.map((c) => c.fn));
  assert.equal(reached.size, 15, [...reached].join(", "));
  const expected = list.map(ts);
  const actual = rust(list);
  assert.equal(actual.length, list.length);
  const differ = list.flatMap((call, i) => (JSON.stringify(actual[i]) === JSON.stringify(expected[i]) ? [] : [{ fn: call.fn, rust: actual[i], ts: expected[i] }]));
  assert.deepEqual(differ.slice(0, 3), [], `${differ.length} of ${list.length} calls differ`);
});
