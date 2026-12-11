// The Rust table's agent tools answer as the TS tools do (CON-53): this test plays a seeded random
// walk of tool calls on `tools.ts` over a real engine, and `cargo run -p xtask -- tools` plays the
// same calls on `nat20_table::tools` over the engine in process, with the same pack and seed. The
// walk is adaptive on the TS side only (it reads the TS outcomes to choose the next call, such as an
// option `legal_actions` offered), and every call it makes is written down with its arguments, so
// the Rust side replays the list as written. The games: fights on the engine's test scenes (with
// and without a human), the road (legs, nights, cards, the scout, own moves, level-ups), and the
// Silent Mill with its yard as a text scene, in English and Russian. Both sides use the DM's
// tools, an AI player's tools in its own wake, in a hand wake and in a bark wake on a shared floor,
// and raw engine requests the loop would make. Compared as values (design §7.2: key order aside, a
// left-out field the same as `null`): each call's answer, the requests the engine got (their ids
// aside), the transcript (its time left out), the input records, what the seat was shown, and the
// table's and the DM tools' fields at the end. `$NAT20_XTASK` names a built xtask; otherwise cargo
// builds and runs it. Needs `cargo build -p nat20-api-server`.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import type { Command } from "@nat20-table/engine-client";
import { GameEngine } from "../src/engine.ts";
import type { StatBlockEntry } from "../src/pack/adventure.ts";
import { readPack } from "../src/pack/read.ts";
import { textSceneTerms } from "../src/pack/text-scene.ts";
import { REPO } from "../src/paths.ts";
import { buildTextYard } from "../src/play/text-yard-proof.ts";
import { SeatNames } from "../src/table/seat-lines.ts";
import { TableState } from "../src/table/state.ts";
import { BarkTools, DmTools, HandTools, PlayerTools, ReactionFloor, type ScenePasses } from "../src/table/tools.ts";
import { Transcript } from "../src/table/transcript.ts";
import type { Seat } from "../src/table/types.ts";

const TEST_PACK = path.join(REPO, "crates/nat20-api-server/data");
const MILL = path.join(REPO, "scenarios/the_silent_mill");

/** One call: the seat (`dm`, an AI player, `engine` for a raw request, `table` for a field the loop sets), its wake, the tool and its arguments. */
interface Op {
  /** In a script, what the TS table must answer: the script is wrong otherwise. */
  expect?: "ok" | "refused" | "any";
  seat: string;
  mode?: "play" | "hand" | "bark";
  floor?: number;
  tool: string;
  args: unknown[];
}

interface Passes {
  instead: Record<string, string>;
  finale: string | null;
  rests: string[];
  stat_blocks: StatBlockEntry[];
  text_scenes: Record<string, { here: string[]; later: string[]; on_end: unknown[]; names: Record<string, string> }>;
}

interface Game {
  name: string;
  pack: string;
  seed: number;
  lang: "en" | "ru";
  human: string | null;
  players: string[];
  passes: Passes | null;
  ops: Op[];
}

/** A seeded random number generator (mulberry32). */
function random(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A value through JSON text: what the other side reads. */
const json = (v: unknown): unknown => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

/** The tables of one game on the TS side: the engine, the state, and each seat's tools. */
class TsGame {
  readonly seat: unknown[] = [];
  readonly results: unknown[] = [];
  private readonly tools = new Map<string, PlayerTools>();
  private readonly floors = new Map<number, ReactionFloor>();
  readonly heard: string[] = [];
  readonly passedOver: string[][] = [];
  dm!: DmTools;
  table!: TableState;
  engine!: GameEngine;

  readonly game: Game;
  readonly dir: string;

  constructor(game: Game, dir: string) {
    this.game = game;
    this.dir = dir;
  }

  async start(): Promise<void> {
    const g = this.game;
    mkdirSync(this.dir, { recursive: true });
    this.engine = await GameEngine.start({ pack: g.pack, runDir: this.dir, seed: g.seed });
    const seat: Seat = {
      handle: g.human ?? "",
      show: (event) => this.seat.push(json(event)),
      ask: async () => ({ kind: "back" }),
      unnarrated: () => this.seat.push("unnarrated"),
    };
    this.table = new TableState({
      engine: this.engine,
      ...(g.human ? { human: g.human, seat } : {}),
      players: g.players,
      transcript: new Transcript(undefined, () => this.engine.logHead, () => ""),
      inputsFile: path.join(this.dir, "inputs.jsonl"),
      names: new SeatNames(g.lang),
    });
    const p = g.passes;
    const passes: ScenePasses | undefined = p
      ? {
          insteadOf: (id) => p.instead[id],
          passedOver: (id, next) => void this.passedOver.push([id, next]),
          ...(p.finale ? { finale: p.finale } : {}),
          rests: new Set(p.rests),
          statBlocks: p.stat_blocks,
          textScenes: new Map(Object.entries(p.text_scenes).map(([id, t]) => [id, { here: t.here, later: t.later, onEnd: t.on_end as never, names: t.names }])),
        }
      : undefined;
    this.dm = new DmTools(this.table, passes);
  }

  private player(op: Op): PlayerTools {
    const key = `${op.seat}/${op.mode ?? "play"}/${op.floor ?? 0}`;
    let tools = this.tools.get(key);
    if (!tools) {
      if (op.mode === "hand") tools = new HandTools(op.seat, this.table);
      else if (op.mode === "bark") {
        let floor = this.floors.get(op.floor ?? 0);
        if (!floor) this.floors.set(op.floor ?? 0, (floor = new ReactionFloor((speaker) => this.heard.push(speaker))));
        tools = new BarkTools(op.seat, this.table, floor);
      } else tools = new PlayerTools(op.seat, this.table);
      this.tools.set(key, tools);
    }
    return tools;
  }

  /** Plays one call and keeps its answer. */
  async play(op: Op): Promise<unknown> {
    let result: unknown;
    try {
      result = json(await this.call(op));
    } catch (e) {
      result = { error: e instanceof Error ? e.message : String(e) };
    }
    this.results.push(result);
    return result;
  }

  private async call(op: Op): Promise<unknown> {
    const a = op.args as never[];
    const opt = <T,>(v: T | null | undefined): T | undefined => (v === null ? undefined : v);
    if (op.seat === "engine") {
      const r = await this.engine.request(a[0], a[1] as Command);
      return { ok: r.ok };
    }
    if (op.seat === "table") {
      switch (op.tool) {
        case "scout_offered":
          this.table.scoutOffered = a[0];
          return null;
        case "reset":
          this.table.resetRetries(a[0]);
          return null;
        case "surrender_words":
          // The loop maps the human's typed answer to the offer.
          if (this.table.surrender) this.table.surrender.words = true;
          return null;
        case "fields":
          return {
            grants: [...this.table.grants].sort(),
            surrender: this.table.surrender ?? null,
            road: this.table.road ?? null,
            acted: this.table.acted,
            awaiting: this.table.awaiting,
            picked: this.dm.picked,
            last_line: this.dm.lastLine ?? null,
            own_move_made: this.dm.ownMoveMade,
            card_answer: this.dm.cardAnswer ?? null,
          };
      }
      throw new Error(`unknown table op ${op.tool}`);
    }
    const dm = this.dm;
    if (op.seat === "dm") {
      switch (op.tool) {
        case "get_state": return dm.getState();
        case "get_sheet": return dm.getSheet(a[0]);
        case "load_scene": return dm.loadScene(a[0], opt(a[1]));
        case "start_combat": return dm.startCombat(a[0]);
        case "end_combat": return dm.endCombat(a[0]);
        case "offer_surrender": return dm.offerSurrender(a[0]);
        case "place_creature": return dm.placeCreature(a[0], a[1], a[2], opt(a[3]), opt(a[4]));
        case "pass_time": return dm.passTime(a[0]);
        case "pick_card": return dm.pickCard(a[0], a[1]);
        case "give": return dm.give(a[0], a[1], a[2]);
        case "steal": return dm.steal(a[0], a[1], a[2]);
        case "loot": return dm.loot(a[0], a[1]);
        case "start_fight": return dm.startFight(a[0], a[1]);
        case "becomes": return dm.becomes(a[0], a[1]);
        case "spawn": return dm.spawn(a[0]);
        case "request_check": return dm.requestCheck(a[0], a[1]);
        case "help": return dm.help(a[0], a[1]);
        case "short_rest": return dm.shortRest(a[0], opt(a[1]));
        case "move": return dm.move(a[0], a[1]);
        case "legal_actions": return dm.legalActions();
        case "submit": return dm.submit(a[0]);
        case "end_turn": return dm.endTurn();
        case "propose_road": return dm.proposeRoad(a[0]);
        case "grant_action": return dm.grantAction(a[0]);
        case "own_move_or_answer": return dm.ownMoveOrAnswer(a[0], opt(a[1]));
        case "narrate": return dm.narrate(a[0], opt(a[1]));
        case "ask_human": return dm.askHuman(a[0]);
        case "remember": return dm.remember(a[0]);
        case "end_adventure": return dm.endAdventure(a[0]);
        case "start_wake": return dm.startWake();
        case "scene_heard": return dm.sceneHeard(a[0]);
        case "card_words": {
          const w = a[0] as { actor: string; words: string; answer_only: string | null } | null;
          dm.cardWords = w ? { actor: w.actor, words: w.words, ...(w.answer_only ? { answerOnly: w.answer_only } : {}) } : undefined;
          return null;
        }
      }
      throw new Error(`unknown DM tool ${op.tool}`);
    }
    const p = this.player(op);
    switch (op.tool) {
      case "my_sheet": return p.mySheet();
      case "look": return p.look();
      case "legal_actions": return p.legalActions();
      case "turn_state": return p.turnState();
      case "submit_decision": return p.submitDecision(a[0]);
      case "move": return p.move(a[0]);
      case "end_turn": return p.endTurn();
      case "react": return p.react(a[0]);
      case "say": return p.say(a[0], opt(a[1]));
      case "note": return p.note(a[0], a[1]);
      case "travel": return p.travel(a[0], opt(a[1]));
      case "rest_night": return p.restNight(a[0]);
      case "scout": return p.scout();
      case "choose_card": return p.chooseCard(a[0]);
      case "own_move": return p.ownMove(a[0]);
      case "take_own_move": return p.takeOwnMove() ?? null;
      case "level_up": return p.levelUp();
      case "answer_level_up": return p.answerLevelUp(a[0]);
      case "own_moves_fell":
        p.ownMovesFell = a[0];
        return null;
      case "end":
        (p as BarkTools).end();
        return null;
    }
    throw new Error(`unknown player tool ${op.tool}`);
  }

  /** What is compared at the end. */
  finish(): Record<string, unknown> {
    const requests = readFileSync(path.join(this.dir, "engine-log.jsonl"), "utf8")
      .trim()
      .split("\n")
      .map((line) => {
        const { v: _v, id: _id, ...request } = JSON.parse(line).request as Record<string, unknown>;
        return asRead(request);
      })
      .slice(1); // hello: the Rust engine runs in process
    let inputs: unknown[] = [];
    if (existsSync(path.join(this.dir, "inputs.jsonl"))) inputs = readFileSync(path.join(this.dir, "inputs.jsonl"), "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
    return {
      results: this.results,
      requests,
      transcript: this.table.transcript.records.map(({ at: _at, ...r }) => r),
      inputs,
      seat: this.seat,
      heard: this.heard,
      passed_over: this.passedOver,
    };
  }
}

/**
 * A request as the engine reads it, which is how the Rust table writes it: coins sent sparse are
 * the contract's whole purse, each left-out coin 0, and a `pick_card` sent without `fallback` is not one.
 */
function asRead(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(asRead);
  if (!value || typeof value !== "object") return value;
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(value)) out[k] = k === "coins" && v && typeof v === "object" ? { cp: 0, sp: 0, ep: 0, gp: 0, pp: 0, ...v } : asRead(v);
  if (out.cmd === "pick_card") out.fallback ??= false;
  return out;
}

/** The ids of a scene's encounters, anchors and checks, from its engine file. */
function sceneParts(pack: string, scene: string): { encounters: string[]; anchors: string[]; checks: string[]; spawns: string[] } {
  const file = path.join(pack, "scenes", `${scene}.json`);
  if (!existsSync(file)) return { encounters: [], anchors: [], checks: [], spawns: [] };
  const s = JSON.parse(readFileSync(file, "utf8")) as Record<string, Array<{ id: string }> | undefined>;
  const ids = (k: string) => (s[k] ?? []).map((x) => x.id);
  return { encounters: ids("encounters"), anchors: ids("anchors"), checks: ids("checks"), spawns: ids("spawns") };
}

const SKILLS = ["athletics", "perception", "insight", "persuasion", "stealth", "survival", "intimidation"];
const ABILITIES = ["strength", "dexterity", "wisdom", "charisma", "intelligence"];
const LINES = ["The lane is quiet [r1].", "Осрик кивает.", "Bren, it's your move.", "The goblin's HP drops", "AC 17 holds", "Two lines\nand a second", "The wolf circles the woodpile.", ""];

/**
 * Plays a seeded walk of `steps` calls on the TS side after `prelude`, choosing each call from what
 * the calls before it answered, and returns the game with every call written down.
 */
async function walk(base: Omit<Game, "ops">, scenes: string[], prelude: Op[], steps: number, dir: string): Promise<{ game: Game; ts: Record<string, unknown> }> {
  const game: Game = { ...base, ops: [] };
  const g = new TsGame(game, dir);
  await g.start();
  try {
    return await walkOn(g, scenes, prelude, steps);
  } finally {
    g.engine.close();
  }
}

async function walkOn(g: TsGame, scenes: string[], prelude: Op[], steps: number): Promise<{ game: Game; ts: Record<string, unknown> }> {
  const game = g.game;
  const base = game;
  const rnd = random(base.seed * 7919 + steps);
  const road = base.name.startsWith("road");
  const levelling = base.name.startsWith("level");
  const pick = <T,>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]!;
  const party = [...(base.human ? [base.human] : []), ...base.players];
  let scene = scenes[0]!;
  let handles = [...party];
  const options = new Map<string, Array<{ option_id: string; max_targets: number }>>();
  let levelUp: string[] = [];
  let cards: string[] = [];
  let choices: string[] = [];
  const play = async (op: Op): Promise<Record<string, unknown> | null> => {
    game.ops.push(op);
    const r = (await g.play(op)) as Record<string, unknown> | null;
    const data = (r && typeof r === "object" ? r.data : undefined) as Record<string, unknown> | undefined;
    const state = (data?.state ?? (op.tool === "look" ? data : undefined)) as Record<string, unknown> | undefined;
    const creatures = state?.creatures as Array<{ handle: string }> | undefined;
    if (creatures?.length) handles = [...new Set([...creatures.map((c) => c.handle), ...party])];
    const world = state?.world as { offered?: Array<{ id: string }>; card?: { choices: Array<{ id: string }> } } | undefined;
    if (world?.offered) cards = world.offered.map((c) => c.id);
    if (world?.card) choices = world.card.choices.map((c) => c.id);
    if (data?.options && Array.isArray(data.options)) options.set(op.seat, data.options as never);
    const choice = data?.choice as { options?: Array<{ id: string }> } | undefined;
    if (choice?.options) levelUp = choice.options.map((o) => o.id);
    if (op.tool === "load_scene" && r?.ok) scene = (game.passes?.instead[op.args[0] as string] ?? op.args[0]) as string;
    // A new wake gives the seat its retries back, as the loop does.
    if (typeof r?.text === "string" && r.text.startsWith("No retries left") && rnd() < 0.9) await play({ seat: "table", tool: "reset", args: [op.seat] });
    if (op.tool === "load_scene" && r?.ok && rnd() < 0.6) await play({ seat: "dm", tool: "start_wake", args: [] });
    return r;
  };
  for (const op of prelude) {
    const r = await play(op);
    const expect = op.expect ?? "ok";
    if (expect !== "any") assert.ok(r === null || r.ok === (expect === "ok"), `${base.name}: ${op.tool} ${JSON.stringify(op.args)}: ${JSON.stringify(r)}`);
  }
  let bark = 0;
  for (let i = 0; i < steps; i++) {
    const parts = sceneParts(base.pack, scene);
    const a = g.table.awaiting;
    const who = () => pick([...handles, pick(party), "nobody"]);
    const target = () =>
      pick<unknown>([
        ...parts.anchors.map((anchor) => ({ kind: "anchor", anchor })),
        { kind: "creature", handle: who() },
        { kind: "point", point: { x_ft: Math.round(rnd() * 60), y_ft: Math.round(rnd() * 60), z_ft: 0 } },
        { kind: "anchor", anchor: "nowhere" },
      ]);
    const decision = (seat: string) => {
      const listed = options.get(seat) ?? [];
      if (listed.length === 0 || rnd() < 0.1) return { option_id: pick(["dodge", "no_such_option", "attack/scimitar", "cast/bless/1"]) };
      const o = pick(listed);
      return { option_id: o.option_id, ...(o.max_targets > 0 ? { targets: [who()] } : {}) };
    };
    // The one whose decision the engine waits on, most of the time.
    if ((a.kind === "action" || a.kind === "reaction" || a.kind === "level_up") && rnd() < 0.7) {
      const actor = a.actor;
      const dmActs = actor === base.human;
      const seat = dmActs ? "dm" : actor;
      if (a.kind === "reaction") {
        await play({ seat: actor, tool: "react", args: [pick([null, 0, 1, 7])] });
      } else if (a.kind === "level_up") {
        await play({ seat: actor, tool: "answer_level_up", args: [levelUp.length && rnd() < 0.8 ? [pick(levelUp)] : ["no_such_pick"]] });
      } else {
        const r = rnd();
        if (r < 0.3) await play({ seat, tool: "legal_actions", args: [] });
        else if (r < 0.65) await play(dmActs ? { seat, tool: "submit", args: [decision(seat)] } : { seat, tool: "submit_decision", args: [decision(seat)] });
        else if (r < 0.8) await play(dmActs ? { seat, tool: "move", args: [actor, target()] } : { seat, tool: "move", args: [target()] });
        else await play({ seat, tool: "end_turn", args: [] });
      }
      continue;
    }
    const player = pick([...base.players, ...(base.human ? [base.human] : [])]);
    // On the road, the road's own calls most of the time, with arguments that can work.
    if (road && rnd() < 0.5) {
      const q = rnd();
      if (q < 0.2) await play({ seat: pick(party), tool: "travel", args: [pick(["normal", "fast", "slow"]), null] });
      else if (q < 0.4) await play({ seat: pick(party), tool: "choose_card", args: [choices.length ? pick(choices) : "clear"] });
      else if (q < 0.5) {
        await play({ seat: "dm", tool: "get_state", args: [] });
        await play({ seat: "dm", tool: "pick_card", args: [cards.length ? pick(cards) : "no_card", "the road turns"] });
      }
      else if (q < 0.6) await play({ seat: pick(party), tool: "rest_night", args: [pick(["camp", "camp", "inn"])] });
      else if (q < 0.65) await play({ seat: "dm", tool: "propose_road", args: [pick(["move_on", "camp", "inn"])] });
      else if (q < 0.7) await play({ seat: "dm", tool: "pass_time", args: [pick(["short_while", "hour"])] });
      else if (q < 0.8) await play({ seat: pick(party), tool: "look", args: [] });
      else if (q < 0.85) {
        await play({ seat: "table", tool: "scout_offered", args: [true] });
        await play({ seat: pick(base.players), tool: "scout", args: [] });
      } else if (q < 0.93) {
        const p = pick(base.players);
        await play({ seat: p, tool: "own_moves_fell", args: [0] });
        await play({ seat: p, tool: "own_move", args: ["I talk the toll-man down."] });
        await play({ seat: p, tool: "take_own_move", args: [] });
        await play({ seat: "dm", tool: "card_words", args: [{ actor: p, words: "I talk the toll-man down.", answer_only: null }] });
        const move = choices.length ? { ability: "charisma", skill: "persuasion", dc: 10, success: pick(choices) } : null;
        await play({ seat: "dm", tool: "own_move_or_answer", args: ["The toll-man squints at the coin.", move] });
      } else await play({ seat: pick(party), tool: "level_up", args: [] });
      continue;
    }
    const r = rnd();
    if (r < 0.04) await play({ seat: "dm", tool: "load_scene", args: [pick(scenes), rnd() < 0.6 ? party : null] });
    else if (r < 0.07) await play({ seat: "dm", tool: "start_combat", args: [pick([...parts.encounters, ...parts.encounters, "no_fight"])] });
    else if (r < 0.09) await play({ seat: "dm", tool: "end_combat", args: [pick(["scenario", "surrender", "fled"])] });
    else if (r < 0.11) await play({ seat: "dm", tool: "offer_surrender", args: [[who(), who()].slice(0, 1 + Math.floor(rnd() * 2))] });
    else if (r < 0.15) {
      const entry = pick([...(game.passes?.stat_blocks ?? []).map((s) => s.id), "dragon"]);
      const place = rnd() < 0.5 ? { place: pick([...parts.anchors, "nowhere"]) } : rnd() < 0.8 ? { near: who() } : {};
      const people = Object.values(game.passes?.text_scenes ?? {}).flatMap((t) => [...t.here, ...t.later]);
      const person = people.length && rnd() < 0.4 ? pick([...people, "stranger"]) : null;
      await play({ seat: "dm", tool: "place_creature", args: [entry, `${entry}_${i}`, place, rnd() < 0.3 ? pick(["Pickler", " Пиклер ", "Clerk, AC 10"]) : null, person] });
    } else if (r < 0.18) {
      const terms = pick<unknown>([{}, { flee: true }, { surprised: pick(["party", "foes"]) }, { surrender: { creatures: [who()], standing_at_most: 1 } }, { surrender: { creatures: [who()], hp_fraction_at_most: 50 } }, { surrender: { creatures: [who()], leader_down: who() } }]);
      await play({ seat: "dm", tool: "start_fight", args: [[...new Set([pick(party), who(), who()])], terms] });
    } else if (r < 0.2) {
      const people = Object.values(game.passes?.text_scenes ?? {}).flatMap((t) => t.later);
      await play({ seat: "dm", tool: "becomes", args: [who(), pick([...people, "stranger"])] });
    } else if (r < 0.21) await play({ seat: "dm", tool: "spawn", args: [pick([...parts.spawns, "no_spawn"])] });
    else if (r < 0.25) {
      const check = rnd() < 0.4 && parts.checks.length ? { kind: "scenario", check_id: pick(parts.checks) } : { kind: "ladder", ability: pick(ABILITIES), ...(rnd() < 0.9 ? { skill: pick(SKILLS) } : {}), dc: pick([5, 10, 10, 15, 20, 12]) };
      await play({ seat: "dm", tool: "request_check", args: [who(), check] });
    } else if (r < 0.27) await play({ seat: "dm", tool: "help", args: [who(), rnd() < 0.6 ? { kind: "assist_check", ally: pick([...party, who()]), skill: pick(SKILLS) } : { kind: "stabilize", target: who() }] });
    else if (r < 0.29) await play({ seat: "dm", tool: "short_rest", args: [[pick(party), pick(party)], rnd() < 0.4 ? [{ handle: pick(party), count: 1 }] : null] });
    else if (r < 0.31) await play({ seat: "dm", tool: "pass_time", args: [pick(["short_while", "hour", "watch"])] });
    else if (r < 0.33) await play({ seat: "dm", tool: pick(["give", "steal"]), args: [who(), who(), rnd() < 0.5 ? { kind: "coins", coins: { sp: 1 + Math.floor(rnd() * 3) } } : { kind: "item", item: pick(["potion_of_healing", "rope", "dagger"]) }] });
    else if (r < 0.34) await play({ seat: "dm", tool: "loot", args: [who(), who()] });
    else if (r < 0.37) await play({ seat: "dm", tool: "grant_action", args: [pick([...base.players, "nobody"])] });
    else if (r < 0.43) await play({ seat: "dm", tool: "narrate", args: [pick(LINES), rnd() < 0.3 ? pick(party) : null] });
    else if (r < 0.44) await play({ seat: "dm", tool: "ask_human", args: [pick(["What do you do?", ""])] });
    else if (r < 0.46) await play({ seat: "dm", tool: "remember", args: [pick(["The reeve owes us.", "", "Bren took the key."])] });
    else if (r < 0.48) await play({ seat: "dm", tool: pick(["get_state", "get_state", "get_sheet"]), args: [who()] });
    else if (r < 0.5) await play({ seat: "dm", tool: pick(["start_wake", "scene_heard"]), args: [scene] });
    else if (r < 0.52) await play({ seat: "dm", tool: "propose_road", args: [pick(["move_on", "camp", "inn"])] });
    else if (r < 0.54) await play({ seat: "dm", tool: "pick_card", args: [cards.length && rnd() < 0.8 ? pick(cards) : "no_card", pick(["the road is wet", " "])] });
    else if (r < 0.57) {
      await play({ seat: "dm", tool: "card_words", args: [rnd() < 0.8 ? { actor: pick(party), words: "I talk the toll-man down.", answer_only: rnd() < 0.3 ? "an own move is on the card" : null } : null] });
      const move = rnd() < 0.6 && choices.length ? { ability: pick(ABILITIES), skill: pick(SKILLS), dc: pick([10, 15]), success: pick(choices), ...(rnd() < 0.4 ? { failure: pick(choices) } : {}) } : null;
      await play({ seat: "dm", tool: "own_move_or_answer", args: [pick(LINES), move] });
    } else if (r < 0.58) await play({ seat: "dm", tool: "legal_actions", args: [] });
    else if (r < 0.62) await play({ seat: player, tool: pick(["my_sheet", "look", "legal_actions", "turn_state", "end_turn"]), args: [] });
    else if (r < 0.65) await play({ seat: player, tool: "submit_decision", args: [decision(player)] });
    else if (r < 0.66) await play({ seat: player, tool: "move", args: [target()] });
    else if (r < 0.67) await play({ seat: player, tool: "react", args: [null] });
    else if (r < 0.72) await play({ seat: player, tool: "say", args: [pick(LINES), rnd() < 0.3 ? pick(party) : null] });
    else if (r < 0.74) await play({ seat: player, tool: "note", args: [pick(["fact", "promise", "suspicion", "plan", "bond", "goal"]), pick(["Find the miller.", "", "Maren owes me a favour."])] });
    else if (r < 0.77) await play({ seat: player, tool: "travel", args: [pick(["slow", "normal", "fast"]), rnd() < 0.4 ? pick(["crossing_inn", "nowhere"]) : null] });
    else if (r < 0.79) await play({ seat: player, tool: "rest_night", args: [pick(["inn", "camp"])] });
    else if (r < 0.8) await play({ seat: "table", tool: "scout_offered", args: [rnd() < 0.7] });
    else if (r < 0.81) await play({ seat: player, tool: "scout", args: [] });
    else if (r < 0.84) await play({ seat: player, tool: "choose_card", args: [choices.length && rnd() < 0.8 ? pick(choices) : "no_choice"] });
    else if (r < 0.86) {
      await play({ seat: player, tool: "own_moves_fell", args: [pick([0, 0, 2])] });
      await play({ seat: player, tool: "own_move", args: [pick(["I pay the toll in apples.", "  "])] });
      await play({ seat: player, tool: "take_own_move", args: [] });
    } else if (r < 0.88) await play({ seat: player, tool: pick(["level_up", "answer_level_up"]), args: [[pick([...levelUp, "no_pick"])]] });
    else if (r < 0.91) {
      const p = pick(base.players.length ? base.players : party);
      await play({ seat: p, mode: "hand", tool: pick(["legal_actions", "submit_decision", "say", "travel", "choose_card", "level_up", "look"]), args: [{ option_id: "dodge" }, null] });
    } else if (r < 0.97) {
      // A bark round: the AI players react on one floor, and the wake ends.
      bark += 1;
      for (const p of base.players) {
        if (rnd() < 0.7) await play({ seat: p, mode: "bark", floor: bark, tool: rnd() < 0.8 ? "say" : pick(["look", "legal_actions", "travel"]), args: [pick(LINES), null] });
      }
      if (rnd() < 0.5) await play({ seat: pick(base.players.length ? base.players : party), mode: "bark", floor: bark, tool: "end", args: [] });
    } else if (r < 0.99) await play({ seat: "table", tool: "fields", args: [] });
    else await play({ seat: "dm", tool: "end_adventure", args: [pick(["The mill turns again.", ""])] });
  }
  await play({ seat: "table", tool: "fields", args: [] });
  return { game, ts: g.finish() };
}

/** A value with its keys sorted and its `null`s and `undefined`s left out (design §7.2); an input record's text that is JSON read as a value. */
function normal(value: unknown, inInput = false): unknown {
  if (Array.isArray(value)) return value.map((v) => (v === undefined ? null : normal(v, inInput)));
  if (value && typeof value === "object") {
    const out: Record<string, unknown> = {};
    for (const key of Object.keys(value).sort()) {
      let v = (value as Record<string, unknown>)[key];
      if (v === null || v === undefined) continue;
      if (inInput && key === "text" && typeof v === "string" && v.startsWith("{")) v = JSON.parse(v);
      out[key] = normal(v, false);
    }
    return out;
  }
  return value;
}

test("the Rust table's agent tools answer as the TS tools do, on a real engine", async () => {
  const dir = mkdtempSync(path.join(tmpdir(), "tools-parity-"));
  const textRoot = path.join(dir, "text-mill");
  const yard = readFileSync(path.join(MILL, "scenes/s3_mill_yard.md"), "utf8").replace("later: [snitt]", "here: [wenna_thorne]\nlater: [snitt]");
  const textPack = buildTextYard(textRoot, { yard });
  const wolf: StatBlockEntry = { id: "road_wolf", monster: "wolf", side: "hostile", name: "Grey wolf", carries: { coins: { sp: 2 } } } as StatBlockEntry;
  const townsfolk: StatBlockEntry = { id: "townsfolk", monster: "commoner", side: "neutral", name: "Townsfolk" } as StatBlockEntry;
  const testScenes = ["m5_s3_yard", "m5_s5_cellar", "m3_s3_yard", "m3_s2_road", "level_up_yard", "reaction_yard", "prone_yard", "help_yard", "terms_yard", "deeds_yard", "no_scene"];
  const testPasses: Passes = { instead: { m3_s2_road: "m3_s3_yard" }, finale: "m5_s5_cellar", rests: ["m5_s3_yard", "m3_s3_yard"], stat_blocks: [wolf, townsfolk], text_scenes: {} };
  const millPasses = (pack: string, lang: "en" | "ru"): Passes => {
    const read = readPack(pack);
    const terms = textSceneTerms(read, lang);
    return {
      instead: {},
      finale: "s6_wrap_up",
      rests: ["s3_mill_yard"],
      stat_blocks: read.adventure.stat_blocks ?? [],
      text_scenes: Object.fromEntries([...terms].map(([id, t]) => [id, { here: t.here, later: t.later, on_end: t.onEnd, names: t.names }])),
    };
  };
  const millScenes = ["s1_village_green", "s2_mill_road", "s3_mill_yard", "s4_captured_goblin", "s5_mill_cellar", "s6_wrap_up"];
  const party = ["bren", "torva", "maren", "ilsa"];
  const games: Array<() => Promise<{ game: Game; ts: Record<string, unknown> }>> = [];
  for (const seed of [27, 5, 9, 13, 21]) {
    const human = seed === 21 ? null : "bren";
    const base = { name: `fights ${seed}`, pack: TEST_PACK, seed, lang: (seed % 3 ? "ru" : "en") as "en" | "ru", human, players: human ? ["torva", "maren", "ilsa"] : party, passes: testPasses };
    games.push(() => walk(base, testScenes, [{ seat: "dm", tool: "load_scene", args: [seed === 13 ? "fled_yard" : "m5_s3_yard", null] }], 260, path.join(dir, `f${seed}`)));
  }
  for (const seed of [1, 2, 3, 4]) {
    const base = { name: `road ${seed}`, pack: TEST_PACK, seed, lang: "en" as const, human: "bren", players: ["maren"], passes: testPasses };
    const prelude: Op[] = [
      { seat: "engine", tool: "request", args: ["dm", { cmd: "load_scene", scene_id: "vale_town" }] },
      { seat: "engine", tool: "request", args: ["dm", { cmd: "start_campaign", party: ["bren", "maren"] }] },
      { seat: "bren", tool: "look", args: [] },
    ];
    games.push(() => walk(base, ["vale_town", "vale_road", "m5_s3_yard"], prelude, 200, path.join(dir, `r${seed}`)));
  }
  for (const seed of [3, 10]) {
    const base = { name: `level-up ${seed}`, pack: TEST_PACK, seed, lang: "en" as const, human: "maren", players: ["torva"], passes: testPasses };
    const prelude: Op[] = [
      { seat: "dm", tool: "load_scene", args: ["level_up_yard", null] },
      { seat: "dm", tool: "start_combat", args: ["yard_rout"] },
      { seat: "dm", tool: "end_combat", args: ["fled"] },
    ];
    games.push(() => walk(base, ["level_up_yard"], prelude, 120, path.join(dir, `l${seed}`)));
  }
  for (const [seed, lang] of [[27, "ru"], [8, "en"]] as const) {
    const base = { name: `text mill ${seed}`, pack: textPack, seed, lang, human: "bren", players: ["torva", "maren", "ilsa"], passes: millPasses(textPack, lang) };
    const prelude: Op[] = [
      { seat: "dm", tool: "load_scene", args: ["s1_village_green", null] },
      { seat: "dm", tool: "start_wake", args: [] },
      { seat: "dm", tool: "load_scene", args: ["s3_mill_yard", party] },
      { seat: "dm", tool: "start_wake", args: [] },
    ];
    games.push(() => walk(base, millScenes, prelude, 220, path.join(dir, `t${seed}`)));
  }
  {
    // A script first: a person stands and another is become, the loop hears the DM's own load (who
    // became whom stands), an accepted surrender, and a dropped own move logged once per wake.
    const base = { name: "text mill script", pack: textPack, seed: 27, lang: "ru" as const, human: "bren", players: ["torva", "maren", "ilsa"], passes: millPasses(textPack, "ru") };
    const words = { actor: "bren", words: "Я торгуюсь с мытарем.", answer_only: "an own move is on the card" };
    const move = { ability: "charisma", skill: "persuasion", dc: 10, success: "pay" };
    const prelude: Op[] = [
      { seat: "dm", tool: "load_scene", args: ["s1_village_green", null] },
      { seat: "dm", tool: "start_wake", args: [] },
      { seat: "dm", tool: "load_scene", args: ["s3_mill_yard", party] },
      { seat: "dm", tool: "start_wake", args: [] },
      { seat: "dm", tool: "place_creature", args: ["goblin_warrior", "wenna", { place: "mill_door" }, null, "wenna_thorne"] },
      { seat: "dm", tool: "place_creature", args: ["goblin_warrior", "g_a", { place: "woodpile" }, null, null] },
      { seat: "dm", tool: "becomes", args: ["g_a", "snitt"] },
      { seat: "dm", tool: "scene_heard", args: ["s3_mill_yard"] },
      { seat: "dm", tool: "place_creature", args: ["goblin_warrior", "g_b", { place: "woodpile" }, "Пиклер", null] },
      { expect: "refused", seat: "dm", tool: "becomes", args: ["g_b", "snitt"] },
      { seat: "dm", tool: "narrate", args: ["Двор мельницы пуст, только Пиклер чешет ухо."] },
      { seat: "dm", tool: "start_fight", args: [["bren", "torva", "maren", "ilsa", "g_a", "g_b"], { surrender: { creatures: ["g_a", "g_b"], standing_at_most: 2 } }] },
      { seat: "dm", tool: "get_state", args: [] },
      { seat: "dm", tool: "offer_surrender", args: [["g_a", "g_b"]] },
      { seat: "table", tool: "surrender_words", args: [] },
      { seat: "dm", tool: "end_combat", args: ["surrender"] },
      { expect: "any", seat: "table", tool: "fields", args: [] },
      { seat: "dm", tool: "card_words", args: [words] },
      { expect: "any", seat: "dm", tool: "own_move_or_answer", args: ["Мытарь щурится.", move] },
      { seat: "dm", tool: "card_words", args: [{ ...words }] },
      { expect: "any", seat: "dm", tool: "own_move_or_answer", args: ["Мытарь щурится снова.", move] },
    ];
    games.push(() => walk(base, millScenes, prelude, 80, path.join(dir, "ts")));
  }
  for (const seed of [11, 12]) {
    const base = { name: `mill ${seed}`, pack: MILL, seed, lang: "en" as const, human: "bren", players: ["torva", "maren", "ilsa"], passes: millPasses(MILL, "en") };
    games.push(() => walk(base, millScenes, [{ seat: "dm", tool: "load_scene", args: ["s1_village_green", null] }], 220, path.join(dir, `m${seed}`)));
  }
  const played = [];
  for (const g of games) played.push(await g());

  const binary = process.env.NAT20_XTASK;
  const input = JSON.stringify(played.map((p) => p.game));
  const run = binary
    ? spawnSync(binary, ["tools"], { cwd: REPO, encoding: "utf8", input, maxBuffer: 1 << 29 })
    : spawnSync("cargo", ["run", "--quiet", "--locked", "-p", "xtask", "--", "tools"], { cwd: REPO, encoding: "utf8", input, maxBuffer: 1 << 29 });
  rmSync(dir, { recursive: true, force: true });
  assert.equal(run.status, 0, `xtask tools failed: ${run.error?.message ?? run.stderr}`);
  const rust = JSON.parse(run.stdout) as Array<Record<string, unknown>>;
  assert.equal(rust.length, played.length);
  const reached = { ok: 0, requests: 0, transcript: 0, seat: 0 };
  const worked = new Set<string>();
  played.forEach(({ game, ts }, k) => {
    const r = rust[k]!;
    const ops = game.ops;
    // The first call whose answer differs names the divergence; everything after it follows from it.
    (ts.results as unknown[]).forEach((v, i) => assert.deepEqual(normal((r.results as unknown[])[i]), normal(v), `${game.name}: call ${i + 1} ${JSON.stringify(ops[i])}`));
    for (const key of ["requests", "transcript", "seat", "heard", "passed_over"]) assert.deepEqual(normal(r[key]), normal(ts[key]), `${game.name}: ${key}`);
    assert.deepEqual(normal(r.inputs, true), normal(ts.inputs, true), `${game.name}: inputs`);
    (ts.results as Array<{ ok?: boolean } | null>).forEach((v, i) => {
      if (v?.ok !== true) return;
      reached.ok += 1;
      worked.add(`${ops[i]!.mode === "bark" || ops[i]!.mode === "hand" ? `${ops[i]!.mode} ` : ops[i]!.seat === "dm" ? "dm " : ""}${ops[i]!.tool}`);
    });
    reached.requests += (ts.requests as unknown[]).length;
    reached.transcript += (ts.transcript as unknown[]).length;
    reached.seat += (ts.seat as unknown[]).length;
  });
  // The walk gets past refusals: tools that worked, the engine, the transcript and the seat.
  assert.ok(reached.ok > 900 && reached.requests > 2200 && reached.transcript > 4000 && reached.seat > 1400, JSON.stringify(reached));
  // Each of these worked at least once (loot, spawn and offer_surrender are only refused: the walk
  // seldom reaches a fallen foe, a scene's spawn or a surrender the engine offers).
  const expected =
    "answer_level_up, bark say, choose_card, dm ask_human, dm becomes, dm end_adventure, dm end_combat, dm end_turn, dm get_sheet, dm get_state, dm give, dm grant_action, dm help, dm legal_actions, dm load_scene, dm move, dm narrate, dm own_move_or_answer, dm pass_time, dm pick_card, dm place_creature, dm propose_road, dm remember, dm request_check, dm short_rest, dm start_combat, dm start_fight, dm steal, dm submit, end_turn, hand look, legal_actions, level_up, look, move, my_sheet, note, own_move, react, rest_night, say, scout, submit_decision, travel";
  const missing = expected.split(", ").filter((t) => !worked.has(t));
  assert.deepEqual(missing, [], "tools the walk no longer gets past a refusal");
});
