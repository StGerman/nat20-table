// The Rust table makes the seat's data as the TS table does (CON-53): `cargo run -p xtask --
// seat-data` makes each with `nat20_table::situation`, `seat_data` and `seat_map`, and this test
// holds every one against `situation.ts`, `people.ts`, `seat-data.ts` and `seat-map.ts`. The app
// draws its screens from these values, so they must match as values (design §7.2: key order aside,
// a left-out field the same as `null`). The inputs are the engine's own answers from every
// conformance fixture (every player state, sheet, listing, event, world and road card) at an
// English and a Russian seat, the seat wire's events with their data fields, and Wend's baked map
// under a spread of margin notes, deeds told and places known. `$NAT20_XTASK` names a built xtask;
// otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import type { CardPlayer, Event, MarginNoteDm, Sheet, State, WorldPlayer } from "@nat20-table/engine-client";
import { REPO } from "../src/paths.ts";
import { peopleOf } from "../src/ui/people.ts";
import { cardData, eventNames, positionsOf, roadData, sheetData, textOnly, unavailableOf, usesOf, type SeatMap } from "../src/table/seat-data.ts";
import { SeatNames, lineKey } from "../src/table/seat-lines.ts";
import { mapArt, notesShown, readMapSource, sameMap, seatMapOf } from "../src/table/seat-map.ts";
import { situationOf } from "../src/table/situation.ts";
import type { TableEvent } from "../src/table/types.ts";
import type { LegalActionsResult } from "../src/view.ts";

type Call = { fn: string; args: Record<string, unknown> };
type PlayerState = Extract<State, { view: "player" }>;

/** What the fixtures carry, file by file. */
function fixtures() {
  const dir = path.join(REPO, "contract/fixtures");
  return readdirSync(dir)
    .sort()
    .map((file) => {
      const found = { events: [] as Event[], states: [] as PlayerState[], sheets: [] as Sheet[], listings: [] as LegalActionsResult[] };
      const walk = (o: unknown): void => {
        if (Array.isArray(o)) return o.forEach(walk);
        if (!o || typeof o !== "object") return;
        const r = o as Record<string, unknown>;
        if ("seq" in r && "visibility" in r && "kind" in r) found.events.push(r as unknown as Event);
        if (r.view === "player" && "mode" in r && "others" in r && "me" in r) found.states.push(r as unknown as PlayerState);
        if ("proficiency_bonus" in r && "death_saves" in r) found.sheets.push(r as unknown as Sheet);
        if (r.cmd === "legal_actions" && "options" in r) found.listings.push(r as unknown as LegalActionsResult);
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

type NamesJson = {
  language: "en" | "ru";
  ru?: Record<string, string>;
  lines?: Array<[string, string, string]>;
  party?: Array<{ handle: string; names: string[]; look?: string; look_ru?: string }>;
  npcs?: Array<{ id: string; names: string[] }>;
  standing?: string[];
  learn?: Array<[string, string]>;
};

const PARTY = [
  { handle: "bren", names: ["Bren", "Брен"], look: "A tall man.", look_ru: "Высокий." },
  { handle: "maren", names: ["Марен"] },
  { handle: "ilsa", names: [], look: "Small." },
];
const NPCS = [{ id: "old_tam", names: ["Tam"] }, { id: "reeve", names: ["Reeve", "староста"] }, { id: "osric", names: ["Osric"] }];

const EN: NamesJson = { language: "en", party: PARTY, npcs: NPCS };

/** The pack's forms for a state's world people: one form the world has too, one it has not. */
function packForms(state: PlayerState): Array<{ id: string; names: string[] }> {
  return (state.world?.npcs ?? []).map((n) => ({ id: n.id, names: [n.names?.[0] ?? n.name, "pack form"] }));
}
const RU: NamesJson = {
  language: "ru",
  ru: { bren: "Брен", ilsa: "Ильза", maren: "Марен", wendmouth: "Солтмут", wendford: "Вендфорд", "npc:osric": "Осрик", "anchor:mill_door": "дверь мельницы", bless: "Благословение", second_wind: "Второе дыхание" },
  party: PARTY,
  npcs: NPCS,
  standing: ["goblin_1", "goblin_2", "wolf_1", "giant_rat_3"],
  learn: [["goblin_boss_1", "Вожак"]],
};

/** Russian names with the people book's lines for every other line a state's world has. */
function ruFor(state: PlayerState): NamesJson {
  const lines: Array<[string, string, string]> = [];
  const add = (id: string, en: string | undefined) => {
    if (en && lines.length % 2 === 0) lines.push([id, en, `RU ${en}`]);
    else if (en) lines.push([`${id}_other`, en, "чужая"]);
  };
  for (const n of state.world?.npcs ?? []) {
    add(n.id, n.look ?? undefined);
    for (const r of n.remembers ?? []) add(n.id, r);
  }
  for (const n of state.world?.heard ?? []) add(n.id, n.heard ?? undefined);
  return { ...RU, lines, npcs: [...NPCS, ...packForms(state)] };
}

function seatNames(n: NamesJson): SeatNames {
  const lines = new Map((n.lines ?? []).map(([id, en, run]) => [lineKey(id, en), run]));
  const names = new SeatNames(n.language, new Map(Object.entries(n.ru ?? {})), { lines, party: n.party ?? [], npcs: n.npcs ?? [] });
  names.seeing(n.standing ?? []);
  for (const [h, name] of n.learn ?? []) names.learn(h, name);
  return names;
}

const copy = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

/** A sheet turned to reach `usesOf` and `unavailableOf`'s other branches. */
function sheetTurns(sheet: Sheet): Sheet[] {
  return [
    sheet,
    {
      ...copy(sheet),
      concentration: { spell: "shield_of_faith" },
      effects: [{ id: "bless", name: "Bless", source: "maren" }],
      resources: [{ id: "fighter.second_wind", name: "Second Wind", remaining: 0, max: 2, recharge: "short_rest", short_rest_regain: 1 }, { id: "cleric.channel_divinity", name: "Channel Divinity", remaining: 0, max: 1, recharge: "short_rest" }, { id: "x", name: "X", remaining: 1, max: 1, recharge: "never" }],
      spell_slots: [{ level: 1, remaining: 0, max: 2 }, { level: 2, remaining: 1, max: 1 }],
    } as Sheet,
  ];
}

/** A state turned so that its people stand otherwise: down, gone, and a pack NPC in the scene. */
function stateTurns(state: PlayerState): PlayerState[] {
  const out = [state];
  const others = state.others.map((c, i) => ({ ...c, health: (["down", "unhurt", "bloodied"] as const)[i % 3] }));
  const first = state.others[0];
  const extra = first ? [{ ...first, handle: "reeve", name: "Reeve", side: "neutral", health: "unhurt", distance_ft: 12.6 }] : [];
  out.push({ ...copy(state), others: [...others, ...extra] as PlayerState["others"] });
  // Ties at one side and distance, in handles that JS's `localeCompare` and byte order sort apart.
  if (first) out.push({ ...copy(state), others: ["wolf-1", "wolf_1", "Wolf", "wolf", "wolfA", "wolfa", "wolf10", "wolf2"].map((handle) => ({ ...first, handle, side: "hostile", health: "unhurt", distance_ft: 10 })) as PlayerState["others"] });
  // A round outside a fight.
  out.push({ ...copy(state), mode: "explore", round: 3 } as PlayerState);
  if (state.world) {
    const world = copy(state.world);
    world.npcs = (world.npcs ?? []).map((n, i) => ({ ...n, alive: i % 3 !== 1, last_seen: i % 2 ? (world.places[0]?.id ?? "wendford") : n.last_seen }));
    out.push({ ...copy(state), world, others: state.others.map((c) => ({ ...c, handle: world.npcs?.[0]?.id ?? c.handle })) });
    out.push({ ...copy(state), me: { ...copy(state.me), concentration: { spell: "made_up_spell" } } });
    out.push({ ...copy(state), world: { ...copy(state.world), scout: state.me.handle }, me: { ...copy(state.me), concentration: { spell: "bless" }, effects: [{ id: "bless", name: "Bless", source: "maren" }, { id: "fighter/action_surge", name: "Action Surge", source: "bren" }] } });
    out.push({ ...copy(state), world: { ...copy(state.world), scout: state.others[0]?.handle ?? "nobody", at: { kind: "on_road", road: state.world.roads[0]?.id ?? "r", came_from: "x", miles_left: 1 } } });
  }
  return out;
}

/** Wend's margin notes as the DM's state lists them, each showing or not. */
function wendNotes(shows: (i: number) => boolean): MarginNoteDm[] {
  const file = JSON.parse(readFileSync(path.join(REPO, "worlds/wend/margin-notes.json"), "utf8")) as { notes: Array<Record<string, unknown>> };
  return file.notes.map((n, i) => ({
    id: n.id as string,
    hand: n.hand as MarginNoteDm["hand"],
    sheet: n.sheet as MarginNoteDm["sheet"],
    drawing: false,
    lines: n.en as string[],
    ...(n.show ? { show: n.show as string } : {}),
    ...(n.when ? { when: n.when as string } : {}),
    ...(n.over ? { over: n.over as string } : {}),
    ...(n.check ? { check: n.check as string } : {}),
    shows: shows(i),
    struck: false,
  }));
}

const DEEDS = ["paid_the_toll", "toll_men_spared", "forded_the_millbeck", "asked_after_the_ridge_farm", "snitt_yielded", "yard_to_the_end", "saw_the_company_board", "left_col_in_the_stocks"];
const PLACES = ["barrow_oak", "highsteads", "midwend", "millbeck_bridge", "pells_mill", "wendford", "wendmouth"];

function mapCalls(): Call[] {
  const out: Call[] = [];
  const shows: Array<(i: number) => boolean> = [() => true, (i) => i % 2 === 0, (i) => i % 3 !== 0, () => false];
  const tolds = [[], DEEDS, DEEDS.filter((_, i) => i % 2 === 0), ["paid_the_toll", "saw_the_company_board"]];
  const knowns = [[], PLACES, PLACES.slice(0, 3), ["wendford", "pells_mill"]];
  const heres = [undefined, "", ...PLACES, "nowhere"];
  let last: SeatMap | undefined;
  for (const [s, show] of shows.entries()) {
    for (const [t, told] of tolds.entries()) {
      const notes = wendNotes(show);
      out.push({ fn: "notesShown", args: { notes, told } });
      const known = knowns[(s + t) % knowns.length]!;
      for (const language of ["en", "ru"] as const) {
        const here = heres[(s * 4 + t) % heres.length];
        const site = (s + t) % 3 === 0 ? "pells_mill" : undefined;
        const args = { world: "wend", site, language, notes, told, known, here, last };
        out.push({ fn: "seatMapOf", args });
        const map = ts({ fn: "seatMapOf", args }) as SeatMap;
        out.push({ fn: "mapArt", args: { map } }, { fn: "sameMap", args: { a: last, b: map } }, { fn: "sameMap", args: { a: map, b: { ...map, fresh: ["x"] } } }, { fn: "sameMap", args: { a: map, b: { ...map, open: map.open === "area" ? "region" : "area" } } });
        last = map;
      }
    }
  }
  return out;
}

/** The seat wire's own events, and each kind again with the data fields `textOnly` drops. */
function seatEvents(state: PlayerState | undefined, sheet: Sheet | undefined, card: CardPlayer | undefined, event: Event | undefined): TableEvent[] {
  const out: TableEvent[] = [];
  for (const file of ["replay.jsonl", "replay-tape.jsonl"]) {
    for (const line of readFileSync(path.join(REPO, "contract/seat", file), "utf8").split("\n")) {
      if (!line.trim()) continue;
      try {
        const o = JSON.parse(line) as { host?: { type?: string; event?: TableEvent } };
        if (o.host?.type === "event" && o.host.event) out.push(o.host.event);
      } catch {
        // Not a line of the wire.
      }
    }
  }
  const en = seatNames(EN);
  const seatCard = card ? cardData(card, "bren", en) : undefined;
  out.push(
    { kind: "narration", speaker: "dm", text: "The door gives.", rolls: ["r1", "r2"] },
    { kind: "engine", text: "Bren hits.", seq: 4, roll: "r3", own: true, ...(event ? { event, names: { bren: "Bren" } } : {}) },
    { kind: "options", lines: ["1. Attack"], choices: [], unavailable: [{ option: "dash", name: "Dash", message: "used up" }], uses: [], ...(seatCard ? { card: seatCard } : {}) },
    { kind: "info", title: "/sheet", text: "Bren", ...(sheet ? { sheet: sheetData(sheet, en) } : {}), ...(seatCard ? { card: seatCard } : {}) },
    { kind: "question", text: "Who goes first?" },
  );
  if (state) {
    const situation = situationOf(state, undefined, undefined, en)!;
    out.push({ kind: "situation", situation, positions: positionsOf(state, en), ...(state.world ? { road: roadData(state.world, en) } : {}), death_saves: { successes: 1, failures: 0 } } as TableEvent);
    out.push({ kind: "situation", situation } as TableEvent);
  }
  return out;
}

function calls(): Call[] {
  const out: Call[] = [];
  let anyState: PlayerState | undefined;
  let anySheet: Sheet | undefined;
  let anyCard: CardPlayer | undefined;
  let anyEvent: Event | undefined;
  for (const file of fixtures()) {
    const listing = file.listings[0];
    for (const base of file.states.slice(0, 20)) {
      anyState ??= base.world ? base : undefined;
      for (const state of stateTurns(base)) {
        const ru = ruFor(state);
        const turns = [undefined, state.me.handle, state.initiative[0], state.initiative[1], "nobody"];
        for (const [i, turn] of turns.entries()) {
          const names = i % 2 ? ru : { ...EN, npcs: [...NPCS, ...packForms(state)] };
          out.push({ fn: "situationOf", args: { state, turn, options: listing, names } });
        }
        out.push({ fn: "situationOf", args: { state, turn: state.me.handle, options: listing, names: ru } });
        for (const names of [EN, { ...EN, npcs: [...NPCS, ...packForms(state)] }, ru]) out.push({ fn: "peopleOf", args: { state, names } }, { fn: "positionsOf", args: { state, names } });
        if (state.world) {
          for (const names of [EN, ru]) out.push({ fn: "roadData", args: { world: state.world, names } });
          const card = state.world.card;
          if (card) {
            anyCard ??= card;
            const choices = card.choices.slice(0, 1).map((c) => [c.id, `«${c.text}»`]);
            for (const names of [EN, ru]) {
              out.push({ fn: "cardData", args: { card, decides: state.me.handle, names } });
              out.push({ fn: "cardData", args: { card, decides: "caravan", names, words: { text: "Карта.", choices, ownMove: "Сам." }, fell: "bren" } });
              out.push({ fn: "cardData", args: { card, decides: "", names, words: { text: "", ownMove: "" }, fell: "" } });
              out.push({ fn: "cardData", args: { card: { ...card, own_move: { actor: state.me.handle, ability: "charisma", skill: "persuasion" } }, decides: "blades", names, words: { choices: [] } } });
            }
          }
        }
      }
    }
    for (const base of file.sheets.slice(0, 6)) {
      anySheet ??= base;
      for (const sheet of sheetTurns(base)) {
        for (const names of [EN, RU]) out.push({ fn: "usesOf", args: { sheet, names } }, { fn: "sheetData", args: { sheet, names } });
      }
    }
    const closed = (option_id: string, reason: string, message = "The actor lacks the resources this option costs.") => ({ option_id, name: option_id, reason, message });
    const extra = file.listings[0] && {
      ...file.listings[0],
      unavailable: [
        closed("fighter/second_wind", "insufficient_resource"),
        closed("cleric/divine_spark", "insufficient_resource"),
        closed("cast/bless/1", "insufficient_resource"),
        closed("cast/aid/2", "insufficient_resource"),
        closed("move/to", "insufficient_resource", "Not enough movement left this turn to get there."),
        closed("dash", "action_already_used"),
        closed("melee_attack/longsword", "out_of_range"),
        closed("help/stabilize", "condition_prevents"),
        closed("x", "no_valid_target"),
      ],
    };
    for (const result of [...file.listings, ...(extra ? [extra] : [])]) {
      for (const names of [EN, RU]) {
        out.push({ fn: "unavailableOf", args: { result, names } });
        for (const sheet of file.sheets.slice(0, 1).flatMap(sheetTurns)) out.push({ fn: "unavailableOf", args: { result, names, sheet } });
        const budgets = [{ action: 0, bonus_action: 0, reaction: 1, movement_ft: 0, speed_ft: 30 }, { action: 1, bonus_action: 0, reaction: 0, movement_ft: 30, speed_ft: 30 }, { action: 0, bonus_action: 1, reaction: 0, movement_ft: 5, speed_ft: 25 }];
        for (const budget of budgets) {
          out.push({ fn: "unavailableOf", args: { result: { ...result, budget }, names } });
          for (const sheet of file.sheets.slice(0, 1).flatMap(sheetTurns)) out.push({ fn: "unavailableOf", args: { result: { ...result, budget }, names, sheet } });
        }
      }
    }
    for (const event of file.events) {
      anyEvent ??= event;
      for (const names of [EN, RU]) out.push({ fn: "eventNames", args: { event, names } });
    }
  }
  for (const event of seatEvents(anyState, anySheet, anyCard, anyEvent)) out.push({ fn: "textOnly", args: { event } });
  return [...out, ...mapCalls()];
}

/** The TS result of a call, as JSON carries it. */
function ts(call: Call): unknown {
  const a = call.args as Record<string, never>;
  const names = () => seatNames(a.names);
  const result = (() => {
    switch (call.fn) {
      case "situationOf":
        return situationOf(a.state, a.turn, a.options, names());
      case "peopleOf":
        return peopleOf(a.state, names());
      case "positionsOf":
        return positionsOf(a.state, names());
      case "eventNames":
        return eventNames(a.event, names());
      case "unavailableOf":
        return unavailableOf(a.result, names(), a.sheet);
      case "usesOf":
        return usesOf(a.sheet, names());
      case "sheetData":
        return sheetData(a.sheet, names());
      case "cardData": {
        const w = a.words as { text?: string; choices?: Array<[string, string]>; ownMove?: string } | undefined;
        const words = w ? { ...(w.text !== undefined ? { text: w.text } : {}), ...(w.choices ? { choices: new Map(w.choices) } : {}), ...(w.ownMove !== undefined ? { ownMove: w.ownMove } : {}) } : undefined;
        return cardData(a.card, a.decides, names(), words, a.fell);
      }
      case "roadData":
        return roadData(a.world as WorldPlayer, names());
      case "textOnly":
        return textOnly(a.event);
      case "notesShown":
        return [...notesShown(a.notes, (d) => (a.told as string[]).includes(d))].map(([id, s]) => [id, s.struck]).sort((x, y) => (x[0]! < y[0]! ? -1 : x[0]! > y[0]! ? 1 : 0));
      case "seatMapOf": {
        const source = readMapSource(path.join(REPO, "worlds", a.world), a.site)!;
        return seatMapOf({ source, language: a.language, notes: a.notes, told: (d) => (a.told as string[]).includes(d), known: new Set(a.known as string[]), ...(a.here !== undefined ? { here: a.here } : {}) }, a.last);
      }
      case "sameMap":
        return sameMap(a.a, a.b);
      case "mapArt":
        return mapArt(a.map);
    }
    throw new Error(`no TS seat data ${call.fn}`);
  })();
  return JSON.parse(JSON.stringify(result ?? null));
}

/** A value as the oracle compares it: object keys sorted, `null` the same as left out. */
function canon(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(canon);
  if (!value || typeof value !== "object") return value;
  const r = value as Record<string, unknown>;
  return Object.fromEntries(
    Object.keys(r)
      .filter((k) => r[k] !== null && r[k] !== undefined)
      .sort()
      .map((k) => [k, canon(r[k])]),
  );
}

function rust(list: Call[]): unknown[] {
  const input = JSON.stringify(list);
  const xtask = process.env.NAT20_XTASK;
  const run = xtask
    ? spawnSync(xtask, ["seat-data"], { cwd: REPO, input, encoding: "utf8", maxBuffer: 1 << 29 })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", "seat-data"], { cwd: REPO, input, encoding: "utf8", maxBuffer: 1 << 29 });
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout) as unknown[];
}

test("the Rust table's seat data is the TS table's, as values", () => {
  const list = calls();
  const reached = new Set(list.map((c) => c.fn));
  assert.equal(reached.size, 14, [...reached].join(", "));
  const expected = list.map((c) => JSON.stringify(canon(ts(c))));
  const actual = rust(list).map((v) => JSON.stringify(canon(v)));
  assert.equal(actual.length, list.length);
  const differ = list.flatMap((call, i) => (actual[i] === expected[i] ? [] : [{ fn: call.fn, rust: actual[i], ts: expected[i] }]));
  assert.deepEqual(differ.slice(0, 3), [], `${differ.length} of ${list.length} calls differ`);
});
