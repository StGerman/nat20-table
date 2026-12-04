// The situation the human's seat is sent (AGT-36): made from the human's own state, and sent by the
// loop before each decision on the real engine. Needs `cargo build -p nat20-api-server`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import type { State } from "@nat20-table/engine-client";
import { TableLoop } from "../src/table/loop.ts";
import { ScriptedPlayer, ScriptedSeat, yardDm } from "../src/table/scripted.ts";
import { situationOf, type Situation } from "../src/table/situation.ts";
import type { TableEvent } from "../src/table/types.ts";
import type { LegalActionsResult } from "../src/view.ts";
import { testTable } from "./helpers.ts";

const at = { x_ft: 0, y_ft: 0, z_ft: 0 };
const other = (handle: string, name: string, side: "party" | "hostile" | "neutral", health: "unhurt" | "bloodied" | "down", distance_ft: number, conditions: string[] = []) => ({
  handle,
  name,
  side,
  position_ft: at,
  distance_ft,
  health,
  conditions,
});

/** Round 5 of the yard as Bren sees it: two goblins up, the rest dead, Maren down. */
function yard(): Extract<State, { view: "player" }> {
  return {
    view: "player",
    viewer: "bren",
    mode: "combat",
    scene_id: "m5_s3_yard",
    round: 5,
    initiative: ["goblin_4", "ilsa", "wolf_3", "goblin_3", "maren", "goblin_2", "torva", "bren", "goblin_1"],
    me: {
      handle: "bren",
      name: "Bren",
      side: "party",
      position_ft: at,
      hp: 12,
      hp_max: 20,
      temp_hp: 0,
      ac: 19,
      speed_ft: 30,
      conditions: ["prone"],
      exhaustion: 0,
      life_state: "conscious",
      health: "unhurt",
      effects: [{ id: "spell/bless", name: "Bless", source: "maren" }],
    },
    others: [
      other("torva", "Torva", "party", "unhurt", 10),
      other("goblin_4", "Goblin Warrior", "hostile", "unhurt", 24.2),
      other("goblin_3", "Goblin Warrior", "hostile", "bloodied", 5),
      other("maren", "Maren", "party", "down", 20, ["unconscious"]),
      other("ilsa", "Ilsa", "party", "unhurt", 30),
      other("goblin_1", "Goblin Warrior", "hostile", "down", 15),
      other("goblin_2", "Goblin Warrior", "hostile", "down", 40),
      other("wolf_3", "Wolf", "hostile", "down", 12),
    ],
    anchors: [],
  } as unknown as Extract<State, { view: "player" }>;
}

const listing = {
  cmd: "legal_actions",
  prompt_id: "p40",
  options: [{ targets: [{ handle: "goblin_3", in_range: true }, { handle: "goblin_4", in_range: false }] }],
  unavailable: [],
  can_end_turn: true,
  budget: { action: 0, bonus_action: 1, reaction: 1, movement_ft: 4, speed_ft: 60 },
} as unknown as LegalActionsResult;

test("the situation is the human's own view: turn order, who is up, the fallen, who is in reach", () => {
  const mine = situationOf(yard(), "bren", listing)!;
  assert.equal(mine.turn, "bren");
  assert.equal(mine.up_in, undefined);
  assert.deepEqual(mine.next, ["goblin_4", "ilsa", "goblin_3", "maren", "torva"]);
  // Foes by distance, then the party (a fallen ally keeps its row); dead foes are only handles.
  assert.deepEqual(
    mine.creatures.map((c) => [c.handle, c.in_reach]),
    [["goblin_3", true], ["goblin_4", false], ["torva", false], ["maren", false], ["ilsa", false]],
  );
  assert.deepEqual(mine.down, ["goblin_1", "goblin_2", "wolf_3"]);
  assert.equal(mine.creatures[1].distance_ft, 24);
  // On someone else's turn: how many turns until Bren's, and nobody is marked in reach.
  const theirs = situationOf(yard(), "goblin_4", listing)!;
  assert.equal(theirs.up_in, 5);
  assert.ok(theirs.creatures.every((c) => !c.in_reach));
  // It carries nothing a player may not see: no other creature's Hit Points or Armor Class.
  for (const c of theirs.creatures) assert.deepEqual(Object.keys(c).sort(), ["conditions", "distance_ft", "handle", "health", "in_reach", "name", "side"]);
  // Only a player's view makes one.
  assert.equal(situationOf({ ...yard(), view: "dm" } as unknown as State, "bren"), undefined);
});

class WatchingSeat extends ScriptedSeat {
  readonly situations: Situation[] = [];
  readonly waits: Array<string | undefined> = [];
  busy(on: string | undefined): void {
    this.waits.push(on);
  }
  override show(event: TableEvent): void {
    if (event.kind === "situation" && event.situation) this.situations.push(event.situation);
    super.show(event);
  }
}

test("with the panel on, the loop sends the human a situation before each decision, from the human's own view", async () => {
  const seat = new WatchingSeat("bren", [], ScriptedSeat.fight, ["torva", "maren", "ilsa"]);
  const t = await testTable({ seed: 23, seat });
  try {
    const players = ["torva", "maren", "ilsa"].map((h) => new ScriptedPlayer(h));
    const report = await new TableLoop({ table: t.table, dm: yardDm(), players, maxSteps: 500, situation: true }).run("m5_s3_yard");
    assert.equal(report.ended, "the adventure is over");
    assert.ok(seat.situations.length > 10, `${seat.situations.length} situations`);
    assert.ok(seat.situations.some((s) => s.turn === "bren" && s.creatures.some((c) => c.in_reach)), "Bren's turn marks who is in reach");
    assert.ok(seat.situations.some((s) => s.up_in !== undefined), "another's turn says when Bren is up");
    assert.ok(seat.situations.every((s) => s.me.handle === "bren" && s.creatures.every((c) => c.handle !== "bren")));
    // Every situation went to the human's inputs, where the leak scan reads it.
    const recorded = readFileSync(path.join(t.runDir, "inputs.jsonl"), "utf8").split("\n").filter((l) => l.includes('\\"kind\\":\\"situation\\"'));
    assert.equal(recorded.length, seat.situations.length);
    // The options came with the budget on Bren's turns.
    assert.ok(seat.shown.some((e) => e.kind === "options" && e.budget && e.budget.speed_ft >= 30));
    // The seat heard who the table waited on, and that nothing was left in flight; none of it was recorded.
    assert.ok(seat.waits.includes("The DM is thinking") && seat.waits.includes("torva is thinking"), JSON.stringify([...new Set(seat.waits)]));
    assert.equal(seat.waits.at(-1), undefined);
    assert.ok(!readFileSync(path.join(t.runDir, "inputs.jsonl"), "utf8").includes("is thinking"));
  } finally {
    t.close();
  }
});
