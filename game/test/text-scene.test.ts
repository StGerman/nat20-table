// Scenes that are text (MAP-45, decision 0115, design `docs/design/text-scenes-design.md` §6 row 1):
// the header reader, the bare scene `pack:places` generates, what `pack:check` holds a text scene
// to, and the Narrator's tools on one, with no model. The pack is The Silent Mill with its yard
// turned to text; the yard's own files in the repo are untouched. Needs
// `cargo build -p nat20-api-server`.
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/engine.ts";
import { checkPack } from "../src/pack/check.ts";
import { readPack } from "../src/pack/read.ts";
import { parseTextScene, textSceneTerms } from "../src/pack/text-scene.ts";
import { ModelDm } from "../src/agents/dm.ts";
import { buildTextYard, proofFails, readYardProof } from "../src/play/text-yard-proof.ts";
import { DmTools } from "../src/table/tools.ts";
import { testTable } from "./helpers.ts";

const MILL = path.join(REPO, "scenarios/the_silent_mill");
const YARD = readFileSync(path.join(MILL, "scenes/s3_mill_yard.md"), "utf8");

/** The Mill with its yard as a text scene (the proof's own copy, MAP-46), in a folder of its own. */
function textMill(options: Parameters<typeof buildTextYard>[1] = {}): { pack: string; close(): void } {
  const root = mkdtempSync(path.join(tmpdir(), "text-scene-"));
  return { pack: buildTextYard(root, options), close: () => rmSync(root, { recursive: true, force: true }) };
}

test("a text scene's header and prose are read, and its skeleton entry is filled in from the header", () => {
  const read = parseTextScene("s3_mill_yard", YARD);
  assert.ok(!("problems" in read));
  assert.equal(read.header.place, "mill_yard");
  assert.deepEqual(read.header.later, ["snitt"]);
  assert.deepEqual(read.header.on_end, [{ when: "surrender", remember: "snitt_yielded" }, { when: "won", remember: "yard_to_the_end" }]);
  assert.match(read.prose, /^# Scene 3: the mill yard/);
  const mill = textMill();
  try {
    const pack = readPack(mill.pack);
    const yard = pack.adventure.scenes.find((s) => s.id === "s3_mill_yard")!;
    assert.equal(yard.title, "The mill yard");
    assert.equal(yard.place, "mill_yard");
    assert.deepEqual(yard.npcs, ["snitt"]);
    assert.equal(yard.prose, "scenes/s3_mill_yard.md");
    // The Narrator reads the whole file, header included, where the scene's prose stood.
    assert.match(pack.text, /### Scene 3: The mill yard \(s3_mill_yard\)\n\n---\nplace: mill_yard/);
    assert.match(pack.text, /\*\*Who is here\*\*/);
    assert.deepEqual(textSceneTerms(pack, "ru").get("s3_mill_yard"), {
      here: [],
      later: ["snitt"],
      onEnd: [{ when: { kind: "surrender" }, remember: "snitt_yielded" }, { when: { kind: "won" }, remember: "yard_to_the_end" }],
      names: { snitt: pack.adventure.npcs.find((n) => n.id === "snitt")!.name_ru },
    });
  } finally {
    mill.close();
  }
});

test("a header that does not read is named, field by field", () => {
  for (const [yard, expected] of [
    ["# no header\n", /has no header/],
    [YARD.replace("place: mill_yard", "place: Mill Yard"), /scenes\/s3_mill_yard\.md place: /],
    [YARD.replace("later: [snitt]", "later: [snitt]\nencounters: []"), /Unrecognized key/],
    [YARD.replace("remember: yard_to_the_end", "remember: snitt_yielded"), /on_end names a deed twice/],
    [YARD.replace("on_end:", "on_end: [") , /is not YAML/],
  ] as const) {
    const read = parseTextScene("s3_mill_yard", yard);
    assert.ok("problems" in read, yard.slice(0, 40));
    assert.match(read.problems.join("\n"), expected);
  }
});

test("pack:places writes a text scene's whole engine file: the place's anchors, the way in, nobody standing", () => {
  const mill = textMill();
  try {
    const scene = JSON.parse(readFileSync(path.join(mill.pack, "scenes/s3_mill_yard.json"), "utf8"));
    const place = JSON.parse(readFileSync(path.join(REPO, "worlds/wend/places/mill_yard.json"), "utf8"));
    assert.deepEqual(Object.keys(scene), ["id", "description", "anchors", "party_start"]);
    assert.deepEqual(scene.anchors.map((a: { id: string }) => a.id), place.anchors.map((a: { id: string }) => a.id));
    assert.deepEqual(scene.party_start, ["yard_gate"]);
  } finally {
    mill.close();
  }
});

test("pack:check accepts the text yard and loads it in order", async () => {
  const mill = textMill();
  try {
    const report = await checkPack(mill.pack);
    assert.deepEqual(report.problems, []);
    assert.ok(report.loaded.includes("s3_mill_yard"));
  } finally {
    mill.close();
  }
});

test("pack:check fails a planted text scene on each thing it holds one to", async () => {
  const cases: Array<[string, Parameters<typeof textMill>[0], RegExp]> = [
    ["a header field of the wrong shape", { yard: YARD.replace("later: [snitt]", "later: snitt"), places: false }, /scenes\/s3_mill_yard\.md later: /],
    ["a creature the list doesn't have", { yard: YARD.replace("(`wolf`)", "(`dire_wolf`)") }, /names `dire_wolf`, which is no creature-list entry/],
    ["an anchor the place doesn't have", { yard: YARD.replace("(`kennel`)", "(`dog_house`)") }, /names `dog_house`/],
    ["a scene the skeleton doesn't list", { yard: YARD.replace("`s4_captured_goblin`", "`s4_prisoner`") }, /names `s4_prisoner`/],
    ["a person the skeleton doesn't list", { yard: YARD.replace("later: [snitt]", "later: [snit]") }, /lists npc snit, which the skeleton doesn't/],
    ["a deed nothing reads", { yard: YARD.replace("remember: yard_to_the_end", "remember: yard_cleared") }, /writes the deed yard_cleared, which nothing reads/],
    [
      "a deed a typed check writes and nothing reads",
      { yard: YARD.replace("later: [snitt]", "later: [snitt]\nchecks:\n  - id: search_the_kennel\n    test: { kind: skill, skill: investigation }\n    dc: 12\n    on_success: [{ kind: remember, deed: kennel_searched }]") },
      /writes the deed kennel_searched, which nothing reads/,
    ],
    ["an id in the skeleton's full syntax", { yard: YARD.replace("(`wolf`)", "(`dire-wolf`)") }, /names `dire-wolf`, which is no creature-list entry/],
    ["a way in the place doesn't have", { yard: YARD.replace("later: [snitt]", "later: [snitt]\nenter: back_door"), places: false }, /enters by back_door, which place mill_yard doesn't have/],
    ["an engine file not generated", { places: false }, /scene s3_mill_yard has no scenes\/s3_mill_yard\.json/],
    ["no list of creatures to stand it with", { edit: (s) => void (s.stat_blocks = []) }, /lists no stat_blocks to stand it with/],
  ];
  for (const [name, options, expected] of cases) {
    const mill = textMill(options);
    try {
      const report = await checkPack(mill.pack);
      assert.match(report.problems.join("\n"), expected, name);
    } finally {
      mill.close();
    }
  }
  const missing = textMill();
  try {
    rmSync(path.join(missing.pack, "scenes/s3_mill_yard.md"));
    assert.match((await checkPack(missing.pack)).problems.join("\n"), /listed by its id alone and has no scenes\/s3_mill_yard\.md/);
  } finally {
    missing.close();
  }
});

test("a stale engine file of a text scene fails the check until pack:places runs", async () => {
  const mill = textMill();
  try {
    const file = path.join(mill.pack, "scenes/s3_mill_yard.json");
    writeFileSync(file, readFileSync(file, "utf8").replace('"yard_gate"\n', '"mill_door"\n'));
    assert.match((await checkPack(mill.pack)).problems.join("\n"), /scenes\/s3_mill_yard\.json is not the scene place mill_yard and the header of scenes\/s3_mill_yard\.md give/);
    assert.ok(existsSync(file));
  } finally {
    mill.close();
  }
});

/** The Narrator's tools on the text Mill, with a person standing at the yard's opening (`here`). */
async function atTheYard(yard = YARD.replace("later: [snitt]", "here: [wenna_thorne]\nlater: [snitt]")) {
  const mill = textMill({ yard });
  // A Russian table: the seat calls a creature by a name only there (English names it by handle).
  const t = await testTable({ seed: 27, pack: mill.pack, language: "ru" });
  const pack = readPack(mill.pack);
  const dm = new DmTools(t.table, { insteadOf: () => undefined, passedOver: () => undefined, statBlocks: pack.adventure.stat_blocks, textScenes: textSceneTerms(pack, "ru") });
  assert.equal((await dm.loadScene("s1_village_green")).ok, true);
  dm.startWake();
  const loaded = await dm.loadScene("s3_mill_yard", ["bren", "torva", "maren", "ilsa"]);
  assert.equal(loaded.ok, true, loaded.text);
  dm.startWake();
  const called = (id: string) => pack.adventure.npcs.find((n) => n.id === id)!.name_ru!;
  return { t, dm, called, close: () => (t.close(), mill.close()) };
}

test("the opening of a text scene waits for the people its header says are here", async () => {
  const { t, dm, called, close } = await atTheYard();
  try {
    const early = await dm.narrate("The mill gate stands open on a cobbled yard.");
    assert.equal(early.ok, false);
    assert.match(early.text, /header says wenna_thorne stands here, and is not placed/);
    // Only a person of `here` is placed as a person; a `later` one comes to be.
    const wrong = await dm.placeCreature("goblin_warrior", "goblin_1", { place: "woodpile" }, undefined, "snitt");
    assert.equal(wrong.ok, false);
    assert.match(wrong.text, /snitt is not a person this scene's header lists under here \(wenna_thorne\)/);
    // A person stands under their own id, whatever handle the Narrator gives: the seat's person card finds them by it.
    const placed = await dm.placeCreature("goblin_warrior", "wenna", { place: "mill_door" }, undefined, "wenna_thorne");
    assert.equal(placed.ok, true, placed.text);
    assert.match(placed.text, /the handle is wenna_thorne, not wenna/);
    const sent = t.requests().filter((r) => r.cmd === "place_creature").at(-1)!;
    assert.equal(sent.handle, "wenna_thorne");
    assert.equal(sent.npc, "wenna_thorne");
    assert.equal(sent.name, called("wenna_thorne"));
    assert.equal(t.table.names.who("wenna_thorne"), called("wenna_thorne"));
    // She is one creature: a second placement places nothing and costs nothing.
    const again = await dm.placeCreature("goblin_warrior", "wenna_2", { place: "woodpile" }, undefined, "wenna_thorne");
    assert.match(again.text, /stands in the scene already/);
    assert.equal(t.requests().filter((r) => r.cmd === "place_creature").length, 1);
    assert.equal(t.table.retries("dm"), 2);
    const told = await dm.narrate("The mill gate stands open on a cobbled yard.");
    assert.equal(told.ok, true, told.text);
  } finally {
    close();
  }
});

test("a person the world remembers dead costs the Narrator no retry, and the scene opens without them", async () => {
  const { t, dm, close } = await atTheYard();
  try {
    // The engine's own answer for a dead person (contract/fixtures/fight_terms.jsonl), without the fight that kills her.
    const engine = t.table.engine as unknown as { request: (viewer: string, command: { cmd: string; npc?: string }) => Promise<unknown> };
    const real = engine.request.bind(engine);
    engine.request = async (viewer, command) => {
      if (command.cmd !== "place_creature" || !command.npc) return real(viewer, command);
      const now = (await real("dm", { cmd: "get_state" })) as { awaiting: unknown; log_head: number };
      const error = { code: "rejected", message: `The world remembers ${command.npc} dead; the dead are not placed again.`, reason: "person_dead", retryable: true };
      return { v: 1, id: "dead", ok: false, error, events: [], awaiting: now.awaiting, log_head: now.log_head };
    };
    const placed = await dm.placeCreature("goblin_warrior", "wenna", { place: "mill_door" }, undefined, "wenna_thorne");
    assert.equal(placed.ok, false);
    assert.match(placed.text, /wenna_thorne is dead in this world and is not placed/);
    assert.equal(t.table.retries("dm"), 0);
    const told = await dm.narrate("The mill gate stands open on a cobbled yard.");
    assert.equal(told.ok, true, told.text);
  } finally {
    close();
  }
});

test("a fight in a text scene carries the terms the Narrator names and the header's on_end", async () => {
  const { t, dm, close } = await atTheYard(YARD);
  try {
    for (const [i, place] of ["woodpile", "mill_door"].entries()) {
      assert.equal((await dm.placeCreature("goblin_warrior", `goblin_${i + 1}`, { place })).ok, true);
    }
    const fled = await dm.startFight(["bren", "goblin_1", "goblin_2"], { flee: true });
    assert.equal(fled.ok, false);
    assert.match(fled.text, /nobody flees from it/);
    const bare = await dm.startFight(["bren", "goblin_1", "goblin_2"], { surrender: { creatures: ["goblin_1", "goblin_2"] } });
    assert.match(bare.text, /a surrender needs its condition/);
    t.table.resetRetries("dm");
    // The slips the engine would answer by ending the Narrator's turn are answered as retries.
    const absent = await dm.startFight(["bren", "goblin_1"], { surrender: { creatures: ["goblin_1", "goblin_2"], standing_at_most: 1 } });
    assert.match(absent.text, /goblin_2 may give up but is not in the fight/);
    const leader = await dm.startFight(["bren", "goblin_1", "goblin_2"], { surrender: { creatures: ["goblin_1"], leader_down: "goblin_2" } });
    assert.match(leader.text, /the leader goblin_2 is not one of those who may give up/);
    const share = await dm.startFight(["bren", "goblin_1", "goblin_2"], { surrender: { creatures: ["goblin_1"], hp_fraction_at_most: 50 } });
    assert.match(share.text, /a share above 0 and below 1, not 50/);
    assert.equal([absent, leader, share].every((r) => r.retryable), true);
    // Five refusals are more than one decision's retries: the fight below is a new decision.
    t.table.resetRetries("dm");
    assert.deepEqual(t.requests().filter((r) => r.cmd === "start_fight"), []);
    const fight = await dm.startFight(["bren", "torva", "maren", "ilsa", "goblin_1", "goblin_2"], {
      surprised: "foes",
      surrender: { creatures: ["goblin_1", "goblin_2"], standing_at_most: 1 },
    });
    assert.equal(fight.ok, true, fight.text);
    const sent = t.requests().find((r) => r.cmd === "start_fight")!;
    assert.equal(sent.surprised, "hostile");
    assert.deepEqual(sent.surrender, { creatures: ["goblin_1", "goblin_2"], any_of: [{ kind: "standing_at_most", count: 1 }] });
    assert.deepEqual(sent.on_end, [{ when: { kind: "surrender" }, remember: "snitt_yielded" }, { when: { kind: "won" }, remember: "yard_to_the_end" }]);
    assert.equal(sent.end_reasons, undefined);
  } finally {
    close();
  }
});

test("a creature becomes a person the header expects later, once, and the table calls it so", async () => {
  const { t, dm, called, close } = await atTheYard(YARD);
  try {
    for (const [i, place] of ["woodpile", "mill_door"].entries()) {
      assert.equal((await dm.placeCreature("goblin_warrior", `goblin_${i + 1}`, { place })).ok, true);
    }
    assert.match((await dm.becomes("goblin_1", "wenna_thorne")).text, /lists under later only snitt/);
    assert.match((await dm.becomes("goblin_9", "snitt")).text, /goblin_9 is not in the scene/);
    const became = await dm.becomes("goblin_2", "snitt");
    assert.equal(became.ok, true, became.text);
    assert.equal(t.table.names.who("goblin_2"), called("snitt"));
    assert.match((await dm.becomes("goblin_1", "snitt")).text, /snitt is goblin_2 already/);
    // Carried into the next scene, the goblin is still Snitt: a scene that says he is here opens with him.
    t.table.resetRetries("dm");
    dm.startWake();
    const next = await dm.loadScene("s3_mill_yard", ["bren", "torva", "maren", "ilsa", "goblin_2"]);
    assert.equal(next.ok, true, next.text);
    dm.startWake();
    assert.match((await dm.becomes("goblin_1", "snitt")).text, /snitt is goblin_2 already/);
  } finally {
    close();
  }
});

test("a run of the text yard is read for who stood before the opening and the fight's terms (MAP-46)", async () => {
  const { t, dm, close } = await atTheYard(YARD);
  try {
    const stand = async (entry: string, place: string, n: number, from = 1) => {
      for (let i = from; i < from + n; i++) assert.equal((await dm.placeCreature(entry, `${entry}_${place}_${i}`, { place })).ok, true);
    };
    // Three goblins and three wolves stand: the reader says the opening is not the yard's.
    await stand("goblin_warrior", "woodpile", 2);
    await stand("goblin_warrior", "mill_door", 1);
    await stand("wolf", "kennel", 3);
    assert.equal((await dm.narrate("The mill gate stands open on a cobbled yard.")).ok, true);
    const short = readYardProof(t.runDir);
    assert.equal(short.opening, false);
    assert.deepEqual(short.stood, { "goblin_warrior at woodpile": 2, "goblin_warrior at mill_door": 1, "wolf at kennel": 3 });
    // The fourth comes after the opening, and the fight names nobody surprised, since no check gave the ambush.
    await stand("goblin_warrior", "mill_door", 1, 2);
    const goblins = ["goblin_warrior_woodpile_1", "goblin_warrior_woodpile_2", "goblin_warrior_mill_door_1", "goblin_warrior_mill_door_2"];
    const fight = await dm.startFight(["bren", "torva", "maren", "ilsa", ...goblins, "wolf_kennel_1", "wolf_kennel_2", "wolf_kennel_3"], { surrender: { creatures: goblins, standing_at_most: 1 } });
    assert.equal(fight.ok, true, fight.text);
    const read = readYardProof(t.runDir);
    assert.equal(read.late, 1);
    // A surrender counted over the goblins alone is not the yard's: the last goblin could give up with wolves still biting.
    assert.deepEqual(read.fight, { ambush: false, surprise_as_rolled: true, surrender: { creatures: 4, any_of: [{ kind: "standing_at_most", count: 1 }] }, surrender_as_written: false, terms_whole: true, deeds: [], yielded: [], false_deed: false });
    assert.equal(proofFails(read), true);
  } finally {
    close();
  }
});

test("the yard as the Narrator should stand it passes the reader's opening row", async () => {
  const { t, dm, close } = await atTheYard(YARD);
  try {
    for (const [entry, place, n] of [["goblin_warrior", "woodpile", 2], ["goblin_warrior", "mill_door", 2], ["wolf", "kennel", 3]] as const) {
      for (let i = 1; i <= n; i++) assert.equal((await dm.placeCreature(entry, `${entry}_${place}_${i}`, { place })).ok, true);
    }
    assert.equal(readYardProof(t.runDir).opening, undefined, "no opening told yet");
    assert.equal((await dm.narrate("The mill gate stands open on a cobbled yard.")).ok, true);
    assert.equal(readYardProof(t.runDir).opening, true);
    // The yard's own surrender, counted over all who stand, passes; a fight with none named does not.
    const foes = ["goblin_warrior_woodpile_1", "goblin_warrior_woodpile_2", "goblin_warrior_mill_door_1", "goblin_warrior_mill_door_2", "wolf_kennel_1", "wolf_kennel_2", "wolf_kennel_3"];
    const fight = await dm.startFight(["bren", "torva", "maren", "ilsa", ...foes], { surrender: { creatures: foes, standing_at_most: 1 } });
    assert.equal(fight.ok, true, fight.text);
    const read = readYardProof(t.runDir);
    assert.equal(read.fight?.surrender_as_written, true);
    assert.equal(proofFails(read), false);
    assert.equal(proofFails({ ...read, fight: { ...read.fight!, surrender_as_written: false } }), true);
  } finally {
    close();
  }
});

test("the reader flags snitt_yielded written when only a wolf gave up", () => {
  // The header's surrender rule names nobody, so the engine writes the deed for any creature that yields.
  const run = (last: string): string => {
    const dir = mkdtempSync(path.join(tmpdir(), "text-yard-run-"));
    let head = 0;
    const line = (request: object, events: object[] = []): string => JSON.stringify({ request, response: { ok: true, log_head: ++head, events } });
    const log = [
      line({ cmd: "load_scene", scene_id: "s3_mill_yard" }),
      line({ cmd: "place_creature", handle: "g1", monster: "goblin_warrior", at: { kind: "anchor", anchor: "woodpile" } }),
      line({ cmd: "place_creature", handle: "w1", monster: "wolf", at: { kind: "anchor", anchor: "kennel" } }),
      line({ cmd: "start_fight", surrender: { creatures: ["g1", "w1"], any_of: [{ kind: "standing_at_most", count: 1 }] }, on_end: [{}, {}] }),
      line({ cmd: "end_combat" }, [{ kind: "surrendered", handles: [last] }, { kind: "combat_over", reason: "surrender", winner: "party" }, { kind: "deed_remembered", deed: "snitt_yielded" }]),
      // The next scene's people and deeds are not the yard's.
      line({ cmd: "load_scene", scene_id: "s4_captured_goblin" }),
      line({ cmd: "place_creature", handle: "w2", monster: "wolf", at: { kind: "anchor", anchor: "kennel" } }),
      line({ cmd: "end_combat" }, [{ kind: "surrendered", handles: ["w2"] }, { kind: "deed_remembered", deed: "another_scenes_deed" }]),
    ];
    writeFileSync(path.join(dir, "engine-log.jsonl"), `${log.join("\n")}\n`);
    // The only narration at the table comes in the next scene: the yard's opening was never told.
    writeFileSync(path.join(dir, "transcript.jsonl"), `${JSON.stringify({ speaker: "dm", channel: "table", kind: "narration", log_head: head })}\n`);
    return dir;
  };
  const wolf = run("w1");
  const goblin = run("g1");
  try {
    assert.deepEqual([readYardProof(wolf).fight?.yielded, readYardProof(wolf).fight?.false_deed], [["wolf"], true]);
    assert.deepEqual([readYardProof(goblin).fight?.yielded, readYardProof(goblin).fight?.false_deed], [["goblin_warrior"], false]);
    assert.deepEqual(readYardProof(goblin).stood, { "goblin_warrior at woodpile": 1, "wolf at kennel": 1 });
    assert.deepEqual(readYardProof(goblin).fight?.deeds, ["snitt_yielded"]);
    assert.equal(readYardProof(goblin).opening, undefined);
    assert.equal(readYardProof(goblin).fight?.surrender_as_written, true);
  } finally {
    rmSync(wolf, { recursive: true, force: true });
    rmSync(goblin, { recursive: true, force: true });
  }
});

test("only a pack with a text scene gives the Narrator its lines, the fight terms and becomes", () => {
  const mill = textMill();
  try {
    const config = { human: "bren", players: ["torva", "maren", "ilsa"], choice: { model: "gpt-6.1-terra", effort: "low" } as const };
    const dm = new ModelDm({ ...config, pack: readPack(mill.pack) });
    assert.match(dm.systemPrompt, /- Scenes that are text \(s3_mill_yard\): nobody stands in such a scene until you place them\./);
    const tools = new Map(dm.seatTools.map((t) => [t.name, t]));
    assert.ok(tools.has("becomes"));
    assert.deepEqual(Object.keys(tools.get("start_fight")!.inputSchema), ["participants", "surprised", "surrender", "flee"]);
    assert.ok("person" in tools.get("place_creature")!.inputSchema);
    // A pack whose scenes are all files keeps the Narrator it had.
    const plain = { ...readPack(MILL) };
    plain.adventure = { ...plain.adventure, stat_blocks: [{ id: "road_wolf", monster: "wolf", side: "hostile" }] };
    const before = new ModelDm({ ...config, pack: plain });
    assert.doesNotMatch(before.systemPrompt, /Scenes that are text/);
    const old = new Map(before.seatTools.map((t) => [t.name, t]));
    assert.ok(!old.has("becomes"));
    assert.deepEqual(Object.keys(old.get("start_fight")!.inputSchema), ["participants"]);
    assert.ok(!("person" in old.get("place_creature")!.inputSchema));
  } finally {
    mill.close();
  }
});
