// The Rust table loop plays a game as the TS loop does (CON-54): this test plays seeded games with
// scripted agents on `loop.ts` over a real engine, and `cargo run -p xtask -- table` plays the same
// setup on `nat20_table::table_loop` over the engine in process. The run files the game fixtures
// keep (the transcript, the seat inputs, the session log) must be equal byte for byte; so must
// every briefing and scene summary each agent was given, in order, and the run report (its clock
// readings aside). The scripted agents are the same on both sides, so any difference is the
// loop's. The games, each on several seeds: the yard fight with three AI players (both combat
// policies, the situation panel on and off); the Milestone 3 trail with the human alone; the
// whole party walked scene by scene (explore and talk rounds, then a fight), with and without
// the scripted players' hands and declarations; and the Silent Mill from Scene 1 to 6, with and
// without a human; and the living world (the test pack's road and Fair in Wend) with the caravan
// seat, a silent DM or the road DM. The committed fixtures `m5_yard`, `m3_trail`, `m7_adventure` and
// `m7_adventure_ai` are four of them. Barks race the loop on the Rust runtime, so a second test
// checks them on Rust alone. `$NAT20_XTASK` names a built xtask; otherwise cargo builds and runs
// it. Needs `cargo build -p nat20-api-server`.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO, SESSION_LOG, type GameEngine } from "../src/engine.ts";
import { readPack } from "../src/pack/read.ts";
import { castParty, guards } from "../src/play/run.ts";
import { TableLoop } from "../src/table/loop.ts";
import { caravanSeat, chainDm, chainScenes, rescueThenAttack, roadDm, ScriptedDm, ScriptedPlayer, ScriptedSeat, votesOwnMove, walkOnDm, type ScriptedPlayerPolicy } from "../src/table/scripted.ts";
import type { TableState } from "../src/table/state.ts";
import { send, type PlayerTools } from "../src/table/tools.ts";
import type { HumanPrompt, PlayerIntent } from "../src/table/types.ts";
import { testTable } from "./helpers.ts";
import { trailDm, yardDm } from "./scripts.ts";

const FILES = ["transcript.jsonl", "inputs.jsonl", SESSION_LOG];

/** A scripted player's talk, as data both tables turn into the same policy. */
interface Talker {
  /** Said between turns in a fight. */
  bark?: string;
  /** The answer to a hand wake. */
  hand?: string;
  /** With the floor: said first, then set out to do. */
  declare?: { say?: string; act?: string };
}

/** TS `ScriptedPlayerPolicy` for `p`, as `nat20_table::scripted::ScriptedPlayerPolicy` reads it. */
function policyOf(p: Setup["players"][number]): ScriptedPlayerPolicy {
  const { bark, hand, declare } = p;
  return {
    ...(p.combat ? { combat: rescueThenAttack } : {}),
    ...(p.votes_own_move ? { card: votesOwnMove } : {}),
    ...(bark !== undefined ? { bark: async (tools: PlayerTools) => void (await tools.say(bark)) } : {}),
    ...(hand !== undefined ? { hand: async () => hand } : {}),
    ...(declare
      ? {
          declare: async (tools: PlayerTools) => {
            if (declare.say !== undefined) await tools.say(declare.say);
            return declare.act;
          },
        }
      : {}),
  };
}

/**
 * A human who lists the options once, levels up when offered, asks for `/options` at the first
 * level-up choice, takes each recommended pick with Enter, then quits (as `level-up-table.test.ts`).
 */
function leveller(): (prompt: HumanPrompt, seat: ScriptedSeat) => PlayerIntent {
  let listed = false;
  let leveled = false;
  let relisted = false;
  return (prompt, seat) => {
    if (prompt.kind === "level_up") {
      if (!relisted) {
        relisted = true;
        return { kind: "command", name: "options" };
      }
      leveled = true;
      return { kind: "option", number: 1 };
    }
    if (prompt.kind !== "explore") return ScriptedSeat.pass(prompt, seat);
    if (leveled) return { kind: "command", name: "quit" };
    if (!listed) {
      listed = true;
      return { kind: "command", name: "options" };
    }
    listed = false;
    const up = seat.choices.find((c) => c.act?.kind === "level_up");
    return up ? { kind: "option", number: up.number } : { kind: "text", text: "I wait." };
  };
}

/** Types `lines` at road cards, one a prompt, then answers as `policy` does; a bare number is that choice's number. */
function typing(lines: string[], policy: (prompt: HumanPrompt, seat: ScriptedSeat) => PlayerIntent, roadLines: string[] = []): (prompt: HumanPrompt, seat: ScriptedSeat) => PlayerIntent {
  let [typed, road] = [0, 0];
  return (prompt, seat) => {
    const line = prompt.kind === "card" ? lines[typed] : prompt.kind === "road" ? roadLines[road] : undefined;
    if (line === undefined) return policy(prompt, seat);
    if (prompt.kind === "card") typed += 1;
    else road += 1;
    if (line === "/options") return { kind: "command", name: "options" };
    return /^\d+$/.test(line) ? { kind: "option", number: Number(line) } : { kind: "text", text: line };
  };
}

/**
 * `roadDm` that answers a player's words on a card as `benchDm` does: a question is only answered,
 * any other words become an own move, Persuasion at `dc`, the first choice on a success and the
 * second on a failure, or no failure at all with `falls` (decision 0079).
 */
function cardWordsDm(dc: number, falls: boolean): ScriptedDm {
  const road = roadDm();
  const dm = new ScriptedDm({});
  dm.wake = async (wake, briefing, tools) => {
    if (wake !== "card_words") return road.wake(wake, briefing, tools);
    const question = /says or does: ".*\?"$/m.test(briefing);
    const ids = [...(/^Its choices: (.*)$/m.exec(briefing)?.[1] ?? "").matchAll(/(?:^|\| )([a-z0-9_]+): /g)].map((m) => m[1]!);
    if (question || ids.length < 2 || briefing.includes("These words make no move")) return void (await tools.ownMoveOrAnswer("The road gives its answer."));
    await tools.ownMoveOrAnswer("The road hears the plan.", { ability: "charisma", skill: "persuasion", dc, success: ids[0]!, ...(falls ? {} : { failure: ids[1]! }) });
    tools.remember("The road heard a plan.");
  };
  return dm;
}

/** One game, as `xtask table` reads it. */
interface Setup {
  seed: number;
  scene: string;
  players: Array<Talker & { handle: string; combat?: "rescue_then_attack"; votes_own_move?: boolean }>;
  /** The human's character; bren by default. */
  human?: string;
  /** `card_lines`: typed at road cards, one a prompt, before the policy answers them. */
  seat: { policy: "fight" | "caravan" | "leveller"; card_lines?: string[]; road_lines?: string[] };
  dm: { kind: "yard" } | { kind: "trail" } | { kind: "walk_on"; order: string[]; fights: Record<string, string>; party: string[] } | { kind: "chain"; party: string[]; checker: string } | { kind: "road" } | { kind: "silent" } | { kind: "rout"; encounter: string; leaves_open?: string } | { kind: "card_words"; dc: number; falls?: boolean } | { kind: "propose"; steps: Array<"move_on" | "camp" | "inn"> };
  /** The living world's campaign (AGT-80), as `LoopOptions.campaign` takes it. */
  campaign?: { party: string[]; dayLimit?: number; keepsParty?: boolean; startDay?: number };
  /** A scenario pack from the repo root: its guards check the text and its cards name the party. */
  pack?: string;
  /** No human at the table: every character is an AI player (AGT-40). */
  no_human?: boolean;
  max_steps?: number;
  situation?: boolean;
}

function scripted(setup: Setup, table: TableState): ScriptedDm {
  const dm = setup.dm;
  if (dm.kind === "rout") {
    return new ScriptedDm({
      scene_open: async (tools) => {
        await tools.startCombat(dm.encounter);
        await tools.endCombat("fled");
        if (dm.leaves_open) await send(table, dm.leaves_open, { cmd: "level_up", actor: dm.leaves_open }, () => "open");
      },
    });
  }
  if (dm.kind === "road") return roadDm();
  if (dm.kind === "propose") {
    // The road DM that proposes the next of `steps` at each table turn, round and round.
    const road = roadDm();
    const proposing = new ScriptedDm({});
    let turns = 0;
    proposing.wake = async (wake, briefing, tools) => {
      if (wake === "table_turn" && dm.steps.length > 0) await tools.proposeRoad(dm.steps[turns++ % dm.steps.length]!);
      return road.wake(wake, briefing, tools);
    };
    return proposing;
  }
  if (dm.kind === "card_words") return cardWordsDm(dm.dc, dm.falls ?? false);
  if (dm.kind === "silent") return new ScriptedDm({});
  if (dm.kind === "chain") return chainDm(chainScenes(readPack(path.join(REPO, setup.pack!)).adventure.scenes), dm.party, dm.checker);
  return dm.kind === "yard" ? yardDm() : dm.kind === "trail" ? trailDm() : walkOnDm(dm.order, dm.fights, dm.party);
}

/** What each agent was told, by seat (`dm` or a player's handle), as `xtask table` writes it in `briefings.json`. */
type Heard = Record<string, Array<{ wake: string; briefing: string } | { scene: string }>>;

/** Plays `setup` on the TS loop, as `loop.test.ts` does: its run folder and what each agent was told. */
async function playTs(setup: Setup): Promise<{ runDir: string; heard: Heard; report: unknown; lists: Array<string | null> }> {
  const handles = setup.players.map((p) => p.handle);
  const pack = setup.pack ? path.join(REPO, setup.pack) : undefined;
  const seat = new ScriptedSeat(setup.human ?? "bren", [], typing(setup.seat.card_lines ?? [], setup.seat.policy === "caravan" ? caravanSeat() : setup.seat.policy === "leveller" ? leveller() : ScriptedSeat.fight, setup.seat.road_lines ?? []), handles);
  const t = await testTable({
    seed: setup.seed,
    pack,
    players: handles,
    noHuman: setup.no_human,
    human: setup.human ?? "bren",
    seat,
    ...(pack ? { guards: (engine: GameEngine) => guards(pack, engine) } : {}),
  });
  const heard: Heard = {};
  const note = (seat: string, entry: Heard[string][number]) => (heard[seat] ??= []).push(entry);
  const players = setup.players.map((p) => {
    const player = new ScriptedPlayer(p.handle, policyOf(p));
    const [wake, newScene] = [player.wake.bind(player), player.newScene.bind(player)];
    player.wake = (w, briefing, tools) => (note(p.handle, { wake: w, briefing }), wake(w, briefing, tools));
    player.newScene = (summary) => (note(p.handle, { scene: summary }), newScene(summary));
    return player;
  });
  const dm = scripted(setup, t.table);
  const dmWake = dm.wake.bind(dm);
  dm.wake = (w, briefing, tools) => (note("dm", { wake: w, briefing }), dmWake(w, briefing, tools));
  const names = pack ? castParty(pack, setup.no_human ? "none" : "default").names : undefined;
  const loop = new TableLoop({ table: t.table, dm, players, maxSteps: setup.max_steps ?? 400, situation: setup.situation, ...(names ? { names } : {}), ...(setup.campaign ? { campaign: setup.campaign } : {}) });
  try {
    const report = await loop.run(setup.scene);
    const lists = setup.no_human ? [] : seat.shown.flatMap((e) => (e.kind === "options" ? [e.title ?? null] : []));
    return { runDir: t.runDir, heard, report: JSON.parse(JSON.stringify(report)), lists };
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
const MILL = "scenarios/the_silent_mill";
const FAIR = "scenarios/fair_in_wend";
/** AI players who vote for an own move on a card when there is one. */
const VOTERS: Setup["players"] = ["torva", "maren", "ilsa"].map((handle) => ({ handle, votes_own_move: true }));
const TALKERS: Setup["players"] = [
  { handle: "torva", declare: { say: "I'll watch the road.", act: "watch the road" } },
  { handle: "maren", hand: "SPEAK", declare: { say: "Let me look at the cart." } },
  { handle: "ilsa", hand: "ACT: read the tracks" },
];

const GAMES: Setup[] = [
  // m5_yard and m3_trail, as the committed fixtures play them.
  { seed: 23, scene: "m5_s3_yard", players: party(), seat: { policy: "fight" }, dm: { kind: "yard" }, situation: true },
  { seed: 5, scene: "m3_s1_green", players: [], seat: { policy: "fight" }, dm: { kind: "trail" } },
  ...[1, 2, 3, 7].map((seed): Setup => ({ seed, scene: "m5_s3_yard", players: party(), seat: { policy: "fight" }, dm: { kind: "yard" }, situation: seed % 2 === 1 })),
  ...[4, 9].map((seed): Setup => ({ seed, scene: "m5_s3_yard", players: party("rescue_then_attack"), seat: { policy: "fight" }, dm: { kind: "yard" }, situation: true })),
  ...[1, 2, 8].map((seed): Setup => ({ seed, scene: "m3_s1_green", players: [], seat: { policy: "fight" }, dm: { kind: "trail" }, situation: seed === 8 })),
  // The whole party walked from the test scene `party` along the trail: explore and talk rounds, then the yard fight.
  ...[5, 6, 11].map((seed): Setup => ({ seed, scene: "party", players: party(seed === 6 ? "rescue_then_attack" : undefined), seat: { policy: "fight" }, dm: { kind: "walk_on", order: ["party", "m3_s2_road", "m3_s3_yard"], fights: { m3_s3_yard: "yard_fight" }, party: WALKERS }, situation: seed === 11 })),
  // Talk: hands and declarations on the walked trail.
  ...[5, 9].map((seed): Setup => ({ seed, scene: "party", players: TALKERS, seat: { policy: "fight" }, dm: { kind: "walk_on", order: ["party", "m3_s2_road", "m3_s3_yard"], fights: { m3_s3_yard: "yard_fight" }, party: WALKERS } })),
  // The Silent Mill from Scene 1 to 6 with the chain DM, as the m7 fixtures play it: with the human, and with every character an AI player.
  ...[350, 26].map((seed): Setup => ({ seed, pack: MILL, scene: "s1_village_green", players: party("rescue_then_attack"), seat: { policy: "fight" }, dm: { kind: "chain", party: WALKERS, checker: "bren" }, max_steps: 3000 })),
  ...[190, 11].map((seed): Setup => ({ seed, pack: MILL, no_human: true, scene: "s1_village_green", players: WALKERS.map((handle) => ({ handle, combat: "rescue_then_attack" as const })), seat: { policy: "fight" }, dm: { kind: "chain", party: WALKERS, checker: "bren" }, max_steps: 3000 })),
  // The living world: the test pack's road with a silent DM and with the road DM, then Fair in Wend's whole contract.
  ...[1, 2].map((seed): Setup => ({ seed, scene: "vale_town", players: [{ handle: "maren" }], seat: { policy: "caravan" }, dm: { kind: "silent" }, campaign: { party: ["bren", "maren"], dayLimit: 1 }, max_steps: 200 })),
  ...[1, 3, 5].map((seed): Setup => ({ seed, scene: "vale_town", players: [{ handle: "maren" }], seat: { policy: "caravan" }, dm: { kind: "road" }, campaign: { party: ["bren", "maren"], dayLimit: 2 }, max_steps: 400 })),
  // Own moves on Fair in Wend's cards: a question answered, words that become a move with a failure, or with none, so the move can fall.
  ...[3, 4].map((seed): Setup => ({ seed, pack: FAIR, scene: "fw_highsteads", players: VOTERS, seat: { policy: "caravan", card_lines: ["Who set you here?", "We talk them round.", "2", "I show them our contract.", "We bargain hard.", "We try a trick.", "1"] }, dm: { kind: "card_words", dc: 12 }, campaign: { party: WALKERS, dayLimit: 4, keepsParty: true }, max_steps: 1500 })),
  ...[3, 5, 6].map((seed): Setup => ({ seed, pack: FAIR, scene: "fw_highsteads", players: VOTERS, seat: { policy: "caravan", card_lines: ["We talk them round.", "We try again, louder.", "We bargain hard.", "Fine, one more go.", "We try a trick.", "We plead.", "1"] }, dm: { kind: "card_words", dc: 15, falls: true }, campaign: { party: WALKERS, dayLimit: 4, keepsParty: true }, max_steps: 1500 })),
  // The DM proposes the road: whoever drives takes it, the human with Enter or an AI player, with and without a human.
  ...[1, 2].map((seed): Setup => ({ seed, scene: "vale_town", players: [{ handle: "maren" }], seat: { policy: "fight" }, dm: { kind: "propose", steps: ["move_on", "camp"] }, campaign: { party: ["bren", "maren"], dayLimit: 2 }, max_steps: 300 })),
  // `/options` at the road question shows the road's own list again, and the number typed next picks from it (Copilot on table #688).
  { seed: 2, scene: "vale_town", players: [{ handle: "maren" }], seat: { policy: "fight", road_lines: ["/options", "2"] }, dm: { kind: "propose", steps: ["move_on", "camp"] }, campaign: { party: ["bren", "maren"], dayLimit: 2 }, max_steps: 300 },
  ...[1, 4].map((seed): Setup => ({ seed, no_human: true, scene: "vale_town", players: [{ handle: "maren" }], seat: { policy: "fight" }, dm: { kind: "propose", steps: ["move_on", "move_on", "camp"] }, campaign: { party: ["maren"], dayLimit: 2 }, max_steps: 300 })),
  ...[3].map((seed): Setup => ({ seed, pack: FAIR, no_human: true, scene: "fw_highsteads", players: WALKERS.map((handle) => ({ handle })), seat: { policy: "fight" }, dm: { kind: "propose", steps: ["move_on", "move_on", "camp"] }, campaign: { party: WALKERS, dayLimit: 4, keepsParty: true }, max_steps: 1500 })),
  // Level-ups: the human picks one choice at a time, and an AI player's open level-up takes the recommended.
  { seed: 3, human: "maren", scene: "level_up_yard", players: [{ handle: "torva" }], seat: { policy: "leveller" }, dm: { kind: "rout", encounter: "yard_rout", leaves_open: "torva" }, max_steps: 100 },
  ...[3, 4].map((seed): Setup => ({ seed, pack: FAIR, scene: "fw_highsteads", players: party(), seat: { policy: "caravan" }, dm: { kind: "road" }, campaign: { party: WALKERS, dayLimit: 4, keepsParty: true }, max_steps: 1500 })),
];

test("the Rust table loop writes the same transcript, seat inputs, session log, briefings and report as the TS loop (CON-54)", async () => {
  const dir = mkdtempSync(path.join(tmpdir(), "loop-parity-"));
  try {
    for (const [k, setup] of GAMES.entries()) {
      const name = `${setup.dm.kind}${setup.campaign ? ` ${setup.scene}` : ""} seed ${setup.seed}${setup.no_human ? " no human" : ""}${setup.players[0]?.combat ? " rescue" : ""}${setup.players.some((p) => p.declare || p.hand) ? " talk" : ""}${setup.situation ? " situation" : ""}`;
      const { runDir: tsDir, heard, report, lists } = await playTs(setup);
      const rustDir = path.join(dir, `rust-${k}`);
      const rustReport = playRust(setup, path.join(dir, `setup-${k}.json`), rustDir);
      for (const file of FILES) sameFile(`${name}: ${file}`, readFileSync(path.join(rustDir, file), "utf8"), readFileSync(path.join(tsDir, file), "utf8"));
      // The lists of options the human's seat was shown, by title.
      assert.deepEqual(JSON.parse(readFileSync(path.join(rustDir, "seat-lists.json"), "utf8")), lists, `${name}: the lists the seat was shown`);
      // `/options` at the road question shows the road's own list again (Copilot on table #688).
      if (setup.seat.road_lines?.[0] === "/options") assert.ok(lists.some((title, i) => title === "The road" && lists[i + 1] === "The road"), `${name}: the road list after /options`);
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

test("barks in the Rust table loop: the fight goes on to its end, a line is heard, and the run lets go of the game (CON-54)", () => {
  // Barks race the loop on the server's runtime (design §7.4), so where a line lands is not
  // compared with TS. The run still has to end, hear a bark, and let the writer end, which it
  // can only do once nothing holds the game any more (the reaction floor once held its barks'
  // cuts strongly: a cycle that kept every game alive).
  const dir = mkdtempSync(path.join(tmpdir(), "loop-barks-"));
  try {
    for (const seed of [23, 26]) {
      const barkers = ["torva", "maren", "ilsa"].map((handle, i) => ({ handle, bark: ["They yield!", "Mercy, then.", "Bind them."][i] }));
      const setup = { seed, scene: "m5_s3_yard", players: barkers, seat: { policy: "fight" }, dm: { kind: "yard" } } as Setup;
      const report = playRust(setup, path.join(dir, `setup-${seed}.json`), path.join(dir, `run-${seed}`)) as { ended: string; reactions: Array<{ spoke?: string }> };
      assert.equal(report.ended, "the adventure is over", `seed ${seed}`);
      assert.ok(report.reactions.some((r) => r.spoke), `seed ${seed}: a bark was heard`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
