// The Rust table numbers the human's decisions as the TS table does (CON-53): `cargo run -p xtask
// -- choices` makes them with `nat20_table::choices`, and this test holds every list against
// `choices.ts` as values (design §7.2: key order aside, a left-out field the same as `null`). Each
// number becomes a command with no model call, so the lines, their numbers and the commands under
// them must match. The inputs are every `legal_actions` listing in the conformance fixtures, with
// the file's player states, in and out of a fight, rested or not; every player world, turned to
// reach the road's other lines; every road card in both views, with own moves and ties; every
// level-up choice; all at an English and a Russian seat. `$NAT20_XTASK` names a built xtask;
// otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import type { CardDm, CardPlayer, LevelUpChoice, State, WorldPlayer } from "@nat20-table/engine-client";
import { REPO } from "../src/paths.ts";
import { buildChoices, cardChoices, fightOnly, levelUpChoices, roadChoices, takesMove } from "../src/table/choices.ts";
import { SeatNames } from "../src/table/seat-lines.ts";
import { SEAT_WORDS } from "../src/table/words.ts";
import type { LegalActionsResult } from "../src/view.ts";

type Call = { fn: string; args: Record<string, unknown> };
type PlayerState = Extract<State, { view: "player" }>;

/** What the fixtures carry, file by file. */
function fixtures() {
  const dir = path.join(REPO, "contract/fixtures");
  return readdirSync(dir)
    .sort()
    .map((file) => {
      const found = { states: [] as PlayerState[], dmCards: [] as CardDm[], listings: [] as LegalActionsResult[], levelUps: [] as LevelUpChoice[] };
      const walk = (o: unknown): void => {
        if (Array.isArray(o)) return o.forEach(walk);
        if (!o || typeof o !== "object") return;
        const r = o as Record<string, unknown>;
        if (r.view === "player" && "mode" in r && "others" in r && "me" in r) found.states.push(r as unknown as PlayerState);
        if (r.view === "dm" && r.world && (r.world as { card?: CardDm }).card) found.dmCards.push((r.world as { card: CardDm }).card);
        if (r.cmd === "legal_actions" && "options" in r) found.listings.push(r as unknown as LegalActionsResult);
        if ("recommended" in r && "picks" in r && "options" in r) found.levelUps.push(r as unknown as LevelUpChoice);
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

type NamesJson = { language: "en" | "ru"; ru?: Record<string, string>; standing?: string[]; learn?: Array<[string, string]> };
const EN: NamesJson = { language: "en" };
const RU: NamesJson = {
  language: "ru",
  ru: { bren: "Брен", ilsa: "Ильза", maren: "Марен", wendmouth: "Солтмут", wendford: "Вендфорд", "npc:osric": "Осрик", "anchor:mill_door": "дверь мельницы" },
  standing: ["goblin_1", "goblin_2", "wolf_1", "giant_rat_3"],
  learn: [["goblin_boss_1", "Вожак"]],
};

function seatNames(n: NamesJson): SeatNames {
  const names = new SeatNames(n.language, new Map(Object.entries(n.ru ?? {})));
  names.seeing(n.standing ?? []);
  for (const [h, name] of n.learn ?? []) names.learn(h, name);
  return names;
}

const copy = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

/** A player world turned to reach the road's other lines. */
function worldTurns(world: WorldPlayer, me: string): WorldPlayer[] {
  const out: WorldPlayer[] = [];
  const place = world.places[0]?.id ?? "wendford";
  const roads = world.roads.map((r, i) => ({ ...r, max_pace: i % 2 ? "normal" : "fast" })) as WorldPlayer["roads"];
  const base = { ...copy(world), drives: true, card: null, roads } as WorldPlayer;
  const todays = [world.today, { slow: 0, normal: 0, fast: 0 }, { slow: 6, normal: 8, fast: 30 }, { slow: 2, normal: 3, fast: 4 }];
  for (const [t, today] of todays.entries()) {
    for (const owner of ["bren", "npc:osric", me]) {
      const at = t % 2 ? world.at : { kind: "at" as const, place };
      out.push({ ...copy(base), today, at, caravan: { ...copy(base.caravan), owner } } as WorldPlayer);
    }
    if (world.roads[0]) out.push({ ...copy(base), today, at: { kind: "on_road", road: world.roads[0].id, came_from: world.roads[0].from, miles_left: 5 + t * 3 } } as WorldPlayer);
    if (world.roads[0]) out.push({ ...copy(base), today, at: { kind: "on_road", road: world.roads[0].id, came_from: world.roads[0].to, miles_left: 20 } } as WorldPlayer);
  }
  out.push({ ...copy(base), at: { kind: "on_road", road: "nowhere", came_from: "x", miles_left: 10 }, today: { slow: 6, normal: 8, fast: 30 } } as WorldPlayer);
  out.push({ ...copy(base), scout: me }, { ...copy(world) }, { ...copy(base), drives: false });
  if (world.escort) out.push({ ...copy(base), escort: { ...copy(world.escort), done: true } }, { ...copy(base), escort: { ...copy(world.escort), blades: [...world.escort.blades, { ...world.escort.blades[0]!, handle: me }] } } as WorldPlayer);
  if (world.trip?.legs[0]) out.push({ ...copy(base), at: { kind: "at", place: "x" }, today: { slow: 1, normal: 2, fast: world.trip.legs[0].miles }, caravan: { ...copy(base.caravan), owner: "npc:osric" } } as WorldPlayer);
  out.push({ ...copy(base), places: base.places.map((p, i) => ({ ...p, ...(i % 2 ? { inn_cp: 0 } : {}) })) as WorldPlayer["places"] });
  return out;
}

/** A card turned to reach the own move's line and the others' choice. */
function cardTurns<T extends CardPlayer | CardDm>(card: T, me: string): T[] {
  const out = [card];
  const ids = card.choices.map((c) => c.id);
  const own = { ...copy(card.choices[0] ?? { id: "x", text: "x" }), id: "own_move", text: "I talk them down." };
  out.push({ ...copy(card), choices: [...copy(card.choices), own], own_move: { actor: me, ability: "charisma", skill: "persuasion", ...("zone" in card ? { dc: 12, success: "a" } : {}) } } as T);
  out.push({ ...copy(card), choices: [...copy(card.choices), own], own_move: { actor: "maren", ability: "wisdom", skill: "insight", ...("zone" in card ? { dc: 12, success: "a" } : {}) } } as T);
  out.push({ ...copy(card), choices: [...copy(card.choices), own], own_move: null } as T);
  if (ids.length > 1) {
    out.push({ ...copy(card), said: [{ actor: "maren", choice: ids[1]! }, { actor: "ilsa", choice: ids[0]! }] } as T);
    out.push({ ...copy(card), said: [{ actor: "maren", choice: ids[1]! }, { actor: "ilsa", choice: ids[0]! }, { actor: "torva", choice: ids[0]! }] } as T);
    out.push({ ...copy(card), said: [{ actor: "maren", choice: "gone" }] } as T);
  }
  return out;
}

/** A listing turned to reach the options' other branches: a non-healing item, a neutral friend for a potion, ties on distance, a variant with no id, an aim at a point. */
function listingTurn(result: LegalActionsResult): LegalActionsResult {
  const ties = ["wolf-1", "wolf_1", "Wolf", "wolf"].map((handle) => ({ handle, side: "hostile" as const, distance_ft: 5, in_range: true }));
  const options = result.options.map((o, i) => {
    const turned = copy(o);
    if (turned.item) {
      turned.targets = [...turned.targets, { handle: "reeve", side: "neutral", distance_ft: 7.5, in_range: true }];
      if (i % 2) turned.item = { ...turned.item, id: "alchemist_fire" };
    }
    if (turned.targeting === "single" && !turned.item) turned.targets = [...turned.targets, ...ties];
    if (turned.variants.length > 0) turned.variants = [{ variant: "", name: "Plain" }, ...turned.variants];
    if (turned.area) turned.area = { ...turned.area, aims: [...turned.area.aims, { aim: { kind: "point", point: { x_ft: 12.4, y_ft: -3.5, z_ft: 0 } }, catches: [] }] };
    return turned;
  });
  return { ...result, options } as LegalActionsResult;
}

const IDS = ["dash", "disengage", "melee_attack", "melee_attack/longsword", "melee_attackx", "ranged_attack/", "unarmed_attack", "opportunity_attack/x", "barbarian/reckless_attack", "barbarian/rage", "dragonborn/breath_weapon/fire", "help/stabilize", "help/assist_attack_roll", "cast/bless/1", "x/melee_attack", ""];

function calls(): Call[] {
  const out: Call[] = [];
  for (const file of fixtures()) {
    const state = file.states.find((s) => s.mode === "combat") ?? file.states[0];
    for (const [i, result] of [...file.listings, ...file.listings.map(listingTurn)].entries()) {
      for (const names of [EN, RU]) {
        for (const combat of [true, false]) {
          out.push({ fn: "buildChoices", args: { result, state, combat, names, rested: i % 2 === 0 } });
        }
        if (state && i % 3 === 0) {
          const dashed = { ...copy(state), me: { ...copy(state.me), speed_ft: 60, effects: [...state.me.effects, { id: "dash", name: "Dash", source: state.me.handle }] } };
          for (const movement_ft of [0, 5, 10, 25]) out.push({ fn: "buildChoices", args: { result: { ...result, budget: { action: 1, bonus_action: 1, reaction: 1, speed_ft: 30, ...result.budget, movement_ft } }, state: dashed, combat: true, names } });
          out.push({ fn: "buildChoices", args: { result: { ...result, budget: undefined }, state, combat: true, names } });
        }
      }
    }
    for (const s of file.states.slice(0, 12)) {
      if (!s.world) continue;
      for (const world of worldTurns(s.world, s.me.handle)) {
        for (const names of [EN, RU]) {
          out.push({ fn: "roadChoices", args: { world, first: 3, human: s.me.handle, names } });
          out.push({ fn: "roadChoices", args: { world, first: 1, names } });
        }
      }
      if (s.world.card) {
        for (const card of cardTurns(s.world.card, s.me.handle)) {
          for (const names of [EN, RU]) out.push({ fn: "cardChoices", args: { card, me: s.me.handle, names } }, { fn: "cardChoices", args: { card, names } });
          out.push({ fn: "takesMove", args: { ids: card.choices.map((c) => c.id), names: EN } });
        }
      }
    }
    for (const card of file.dmCards.slice(0, 6)) {
      for (const c of cardTurns(card, "bren")) for (const names of [EN, RU]) out.push({ fn: "cardChoices", args: { card: c, me: "bren", names } });
    }
    for (const choice of file.levelUps) {
      for (const names of [EN, RU]) {
        out.push({ fn: "levelUpChoices", args: { choice, names } });
        out.push({ fn: "levelUpChoices", args: { choice, picked: choice.options.slice(0, 1).map((o) => o.id), names } });
        out.push({ fn: "levelUpChoices", args: { choice: { ...choice, recommended: [...choice.recommended, "not_listed"], options: choice.options.map((o, i) => (i % 2 ? { ...o, summary: null } : o)) }, names } });
      }
    }
  }
  for (const id of IDS) out.push({ fn: "fightOnly", args: { id, names: EN } });
  return out;
}

/** The TS result of a call, as JSON carries it. */
function ts(call: Call): unknown {
  const a = call.args as Record<string, never>;
  const n = a.names as NamesJson;
  const names = seatNames(n);
  const talk = { words: SEAT_WORDS[n.language], names };
  const result = (() => {
    switch (call.fn) {
      case "buildChoices":
        return buildChoices(a.result, a.state, a.combat, talk, a.rested ?? false);
      case "roadChoices":
        return roadChoices(a.world, a.first, a.human, talk);
      case "cardChoices":
        return cardChoices(a.card, talk.words, a.me, names);
      case "takesMove":
        return takesMove({ choices: (a.ids as string[]).map((id) => ({ id })) });
      case "levelUpChoices":
        return levelUpChoices(a.choice, a.picked, talk);
      case "fightOnly":
        return fightOnly(a.id);
    }
    throw new Error(`no TS choices ${call.fn}`);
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
    ? spawnSync(xtask, ["choices"], { input, encoding: "utf8", maxBuffer: 1 << 29 })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", "choices"], { cwd: REPO, input, encoding: "utf8", maxBuffer: 1 << 29 });
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout) as unknown[];
}

test("the Rust table numbers the human's decisions as the TS table does", () => {
  const list = calls();
  const reached = new Set(list.map((c) => c.fn));
  assert.equal(reached.size, 6, [...reached].join(", "));
  const expected = list.map((c) => JSON.stringify(canon(ts(c))));
  const actual = rust(list).map((v) => JSON.stringify(canon(v)));
  assert.equal(actual.length, list.length);
  const differ = list.flatMap((call, i) => (actual[i] === expected[i] ? [] : [{ fn: call.fn, rust: actual[i], ts: expected[i] }]));
  assert.deepEqual(differ.slice(0, 2), [], `${differ.length} of ${list.length} calls differ`);
});
